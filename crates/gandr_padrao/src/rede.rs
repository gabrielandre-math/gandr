//! Módulo `rede`: cliente HTTP/1.1 feito à mão sobre TCP (GET, POST, PUT,
//! PATCH, DELETE, cabeçalhos, corpo em texto ou JSON, redirecionamentos,
//! respostas com tamanho fixo ou em pedaços, tempo limite), HTTPS pelo
//! programa `curl` do sistema, conexões TCP de cliente e de servidor e um
//! servidor HTTP mínimo, para aprender.
//!
//! Nada aqui fala direto com o sistema operacional: as conexões saem do
//! [`Ambiente`](gandr_vm::Ambiente), que pode recusar a rede (o corretor, os
//! testes e o editor web recusam, com E3064).

use crate::nativos::{com, logico, valor};
use crate::{arg, int, texto, tipo_errado, v_texto};
use gandr_semantica::Receptor;
use gandr_vm::nativo::Vista;
use gandr_vm::rede::{erro_rede, motivo_rede, ConexaoTcp, ServidorTcp};
use gandr_vm::{Chave, Dic, ErroExec, FnNativa, Resultado, Valor, ValorNativo, Vm};
use std::any::Any;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

/// Tempo limite padrão das requisições, em milissegundos.
const TEMPO_PADRAO: u64 = 30_000;
/// Quantos redirecionamentos seguir, se não disserem.
const REDIRECIONAMENTOS_PADRAO: u32 = 5;
/// Pares de cabeçalho (nome, valor), na ordem em que vieram.
type Cabecalhos = Vec<(String, String)>;

/// Maior resposta aceita (64 MiB), para um servidor maluco não esgotar a memória.
const MAIOR_RESPOSTA: usize = 64 << 20;

// ----- URL -------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Url {
    esquema: String,
    host: String,
    porta: u16,
    caminho: String,
    consulta: String,
    fragmento: String,
}

impl Url {
    /// Caminho e consulta, como vão na linha da requisição.
    fn alvo(&self) -> String {
        if self.consulta.is_empty() {
            self.caminho.clone()
        } else {
            format!("{}?{}", self.caminho, self.consulta)
        }
    }

    fn porta_padrao(&self) -> bool {
        (self.esquema == "http" && self.porta == 80)
            || (self.esquema == "https" && self.porta == 443)
    }

    /// O cabeçalho Host: o nome e, se não for a porta padrão, a porta.
    fn host_cabecalho(&self) -> String {
        let h = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        if self.porta_padrao() {
            h
        } else {
            format!("{h}:{}", self.porta)
        }
    }
}

impl fmt::Display for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}://{}{}",
            self.esquema,
            self.host_cabecalho(),
            self.alvo()
        )
    }
}

fn erro_url(url: &str, motivo: &str) -> ErroExec {
    ErroExec::novo("E3085", format!("a URL {url:?} não é válida: {motivo}"))
        .sugerindo("escreva a URL completa, como \"http://localhost:8080/alunos\"")
}

fn analisar_url(t: &str) -> Resultado<Url> {
    let t = t.trim();
    let (esquema, resto) = t
        .split_once("://")
        .ok_or_else(|| erro_url(t, "falta o esquema (http:// ou https://)"))?;
    let esquema = esquema.to_ascii_lowercase();
    if esquema != "http" && esquema != "https" {
        return Err(erro_url(
            t,
            &format!("o esquema {esquema:?} não é suportado (só http e https)"),
        ));
    }
    let (resto, fragmento) = match resto.split_once('#') {
        Some((a, b)) => (a, b.to_string()),
        None => (resto, String::new()),
    };
    let fim_autoridade = resto.find(['/', '?']).unwrap_or(resto.len());
    let (autoridade, alvo) = resto.split_at(fim_autoridade);
    // usuário:senha@ não é suportado, mas não pode confundir o host
    let autoridade = autoridade.rsplit('@').next().unwrap_or("");
    let (host, porta) = if let Some(r) = autoridade.strip_prefix('[') {
        let (h, depois) = r
            .split_once(']')
            .ok_or_else(|| erro_url(t, "falta o ] do endereço IPv6"))?;
        (h.to_string(), depois.strip_prefix(':'))
    } else {
        match autoridade.rsplit_once(':') {
            Some((h, p)) => (h.to_string(), Some(p)),
            None => (autoridade.to_string(), None),
        }
    };
    if host.is_empty() {
        return Err(erro_url(t, "falta o nome do servidor"));
    }
    let porta = match porta {
        Some(p) if !p.is_empty() => p
            .parse::<u16>()
            .map_err(|_| erro_url(t, &format!("a porta {p:?} não é um número de 0 a 65535")))?,
        _ if esquema == "https" => 443,
        _ => 80,
    };
    let (caminho, consulta) = match alvo.split_once('?') {
        Some((c, q)) => (c, q.to_string()),
        None => (alvo, String::new()),
    };
    Ok(Url {
        esquema,
        host: host.to_ascii_lowercase(),
        porta,
        caminho: if caminho.is_empty() {
            "/".into()
        } else {
            caminho.into()
        },
        consulta,
        fragmento,
    })
}

/// Resolve o `Location` de um redirecionamento em relação à URL atual.
fn resolver(base: &Url, destino: &str) -> Resultado<Url> {
    if destino.contains("://") {
        return analisar_url(destino);
    }
    if let Some(r) = destino.strip_prefix("//") {
        return analisar_url(&format!("{}://{r}", base.esquema));
    }
    let mut u = base.clone();
    u.fragmento.clear();
    let (c, q) = match destino.split_once('?') {
        Some((c, q)) => (c, q.to_string()),
        None => (destino, String::new()),
    };
    if c.is_empty() {
        u.consulta = q;
        return Ok(u);
    }
    u.caminho = if c.starts_with('/') {
        c.to_string()
    } else {
        let pasta = match base.caminho.rfind('/') {
            Some(i) => &base.caminho[..=i],
            None => "/",
        };
        format!("{pasta}{c}")
    };
    u.consulta = q;
    Ok(u)
}

fn codificar(t: &str) -> String {
    let mut s = String::new();
    for b in t.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            s.push(b as char);
        } else {
            s.push_str(&format!("%{b:02X}"));
        }
    }
    s
}

fn decodificar(t: &str) -> String {
    let b = t.as_bytes();
    let mut v = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => v.push(b' '),
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz"), 16)
                {
                    Ok(x) => {
                        v.push(x);
                        i += 2;
                    }
                    Err(_) => v.push(b'%'),
                }
            }
            c => v.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&v).into_owned()
}

fn chave(k: &str) -> (Chave, Valor) {
    let v = v_texto(k);
    (Chave::de(&v).unwrap(), v)
}

fn novo_dic(pares: Vec<(String, Valor)>) -> Valor {
    let mut d = Dic::default();
    for (k, v) in pares {
        let (c, kv) = chave(&k);
        d.inserir(c, kv, v);
    }
    Valor::Dicionario(Rc::new(RefCell::new(d)))
}

fn parametros(consulta: &str) -> Valor {
    novo_dic(
        consulta
            .split('&')
            .filter(|p| !p.is_empty())
            .map(|p| {
                let (k, v) = p.split_once('=').unwrap_or((p, ""));
                (decodificar(k), v_texto(decodificar(v)))
            })
            .collect(),
    )
}

/// Texto de um valor para ir num cabeçalho ou formulário (texto sem aspas).
fn como_texto(v: &Valor) -> String {
    match v {
        Valor::Texto(t) => t.to_string(),
        v => v.exibir(&[]),
    }
}

fn cabecalhos_de(v: Option<&Valor>) -> Resultado<Vec<(String, String)>> {
    match v {
        None => Ok(Vec::new()),
        Some(Valor::Dicionario(d)) => Ok(d
            .borrow()
            .entradas
            .iter()
            .map(|(k, v)| (como_texto(k), como_texto(v)))
            .collect()),
        Some(v) => Err(tipo_errado(
            "os cabeçalhos vão num dicionário, como {\"Accept\": \"application/json\"}",
            v,
        )),
    }
}

/// O corpo e o tipo dele: texto vai como está, dicionário e vetor em JSON.
fn corpo_de(v: Option<&Valor>) -> Resultado<Option<(Vec<u8>, &'static str)>> {
    Ok(match v {
        None => None,
        Some(Valor::Texto(t)) => Some((t.as_bytes().to_vec(), "text/plain; charset=utf-8")),
        Some(v @ (Valor::Dicionario(_) | Valor::Vetor(_))) => {
            let mut s = String::new();
            crate::modulos::json(v, &mut s)?;
            Some((s.into_bytes(), "application/json"))
        }
        Some(v) => Some((v.exibir(&[]).into_bytes(), "text/plain; charset=utf-8")),
    })
}

// ----- mensagens de estado ---------------------------------------------------------

fn razao_ingles(c: i64) -> &'static str {
    match c {
        100 => "Continue",
        200 => "OK",
        201 => "Created",
        202 => "Accepted",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        303 => "See Other",
        304 => "Not Modified",
        307 => "Temporary Redirect",
        308 => "Permanent Redirect",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        410 => "Gone",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        418 => "I'm a teapot",
        422 => "Unprocessable Content",
        429 => "Too Many Requests",
        500 => "Internal Server Error",
        501 => "Not Implemented",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "Unknown",
    }
}

fn mensagem_do_estado(c: i64) -> &'static str {
    match c {
        100 => "continue",
        101 => "trocando de protocolo",
        200 => "ok",
        201 => "criado",
        202 => "aceito",
        204 => "sem conteúdo",
        206 => "conteúdo parcial",
        301 => "movido permanentemente",
        302 => "encontrado em outro lugar",
        303 => "veja outro endereço",
        304 => "não modificado",
        307 => "redirecionamento temporário",
        308 => "redirecionamento permanente",
        400 => "requisição inválida",
        401 => "não autenticado",
        403 => "proibido",
        404 => "não encontrado",
        405 => "método não permitido",
        406 => "formato não aceito",
        408 => "tempo da requisição esgotado",
        409 => "conflito",
        410 => "removido",
        411 => "falta o tamanho do corpo",
        413 => "corpo grande demais",
        414 => "URL grande demais",
        415 => "tipo de conteúdo não suportado",
        418 => "sou um bule de chá",
        422 => "conteúdo não processável",
        429 => "requisições demais",
        500 => "erro interno do servidor",
        501 => "não implementado",
        502 => "resposta inválida de outro servidor",
        503 => "serviço indisponível",
        504 => "tempo esgotado esperando outro servidor",
        c if (100..200).contains(&c) => "informativo",
        c if (200..300).contains(&c) => "sucesso",
        c if (300..400).contains(&c) => "redirecionamento",
        c if (400..500).contains(&c) => "erro do cliente",
        c if (500..600).contains(&c) => "erro do servidor",
        _ => "código desconhecido",
    }
}

// ----- resposta --------------------------------------------------------------------

#[derive(Debug)]
pub struct RespostaV {
    estado: i64,
    cabecalhos: Vec<(String, String)>,
    corpo: Vec<u8>,
    url: String,
}

impl RespostaV {
    fn cabecalho(&self, nome: &str) -> Option<&str> {
        self.cabecalhos
            .iter()
            .rev()
            .find(|(k, _)| k.eq_ignore_ascii_case(nome))
            .map(|(_, v)| v.as_str())
    }
    fn texto(&self) -> String {
        String::from_utf8_lossy(&self.corpo).into_owned()
    }
}

impl ValorNativo for RespostaV {
    fn receptor(&self) -> u8 {
        Receptor::Resposta as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "resposta"
    }
    fn exibir(&self) -> String {
        format!(
            "<resposta {} ({})>",
            self.estado,
            mensagem_do_estado(self.estado)
        )
    }
    fn campo(&self, nome: &str) -> Option<Valor> {
        Some(match nome {
            "estado" => Valor::Inteiro(self.estado),
            "mensagem" => v_texto(mensagem_do_estado(self.estado)),
            "ok" => Valor::Logico((200..300).contains(&self.estado)),
            "url" => v_texto(&self.url),
            "corpo" => v_texto(self.texto()),
            "cabecalhos" => novo_dic(
                self.cabecalhos
                    .iter()
                    .map(|(k, v)| (k.to_ascii_lowercase(), v_texto(v)))
                    .collect(),
            ),
            _ => return None,
        })
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        let corpo = self.texto();
        Some(Vista::Campos(vec![
            ("estado", self.estado.to_string()),
            ("mensagem", format!("{:?}", mensagem_do_estado(self.estado))),
            ("url", format!("{:?}", self.url)),
            (
                "corpo",
                format!("{:?}", corpo.chars().take(60).collect::<String>()),
            ),
        ]))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

// ----- cliente HTTP ----------------------------------------------------------------

struct Pedido {
    metodo: String,
    url: String,
    corpo: Option<(Vec<u8>, &'static str)>,
    cabecalhos: Vec<(String, String)>,
    tempo_ms: u64,
    redirecionamentos: u32,
}

fn tem_cabecalho(cs: &[(String, String)], nome: &str) -> bool {
    cs.iter().any(|(k, _)| k.eq_ignore_ascii_case(nome))
}

fn erro_io(url: &Url, tempo_ms: u64, e: &std::io::Error) -> ErroExec {
    use std::io::ErrorKind::*;
    let motivo = match e.kind() {
        TimedOut | WouldBlock => {
            format!("o tempo limite de {tempo_ms} ms acabou antes da resposta")
        }
        _ => motivo_rede(e),
    };
    erro_rede(&format!("a requisição para {url} falhou"), &motivo)
}

fn mal_formada(url: &Url, motivo: &str) -> ErroExec {
    erro_rede(&format!("a resposta de {url} não é HTTP válido"), motivo)
}

/// Separa a primeira linha e os cabeçalhos de um bloco "linha\r\nk: v\r\n...".
fn ler_cabecalhos(bloco: &str) -> (String, Vec<(String, String)>) {
    let mut linhas = bloco.split('\n').map(|l| l.trim_end_matches('\r'));
    let primeira = linhas.next().unwrap_or("").to_string();
    let cabecalhos = linhas
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect();
    (primeira, cabecalhos)
}

fn achar(dados: &[u8], alvo: &[u8]) -> Option<usize> {
    dados.windows(alvo.len()).position(|w| w == alvo)
}

/// Desfaz a codificação em pedaços; `None` se ainda falta chegar o fim.
fn desfazer_pedacos(dados: &[u8]) -> Option<Result<Vec<u8>, String>> {
    let mut corpo = Vec::new();
    let mut i = 0;
    loop {
        let fim = i + achar(&dados[i..], b"\r\n")?;
        let linha = String::from_utf8_lossy(&dados[i..fim]);
        let tamanho_txt = linha.split(';').next().unwrap_or("").trim();
        let tamanho = match usize::from_str_radix(tamanho_txt, 16) {
            Ok(t) => t,
            Err(_) => return Some(Err(format!("tamanho de pedaço inválido: {tamanho_txt:?}"))),
        };
        i = fim + 2;
        if tamanho == 0 {
            // os cabeçalhos finais (trailers) terminam com uma linha vazia
            return achar(&dados[i..], b"\r\n").map(|_| Ok(corpo));
        }
        if dados.len() < i + tamanho + 2 {
            return None;
        }
        corpo.extend_from_slice(&dados[i..i + tamanho]);
        i += tamanho + 2;
    }
}

/// Uma requisição HTTP (sem TLS), sem seguir redirecionamentos.
fn http_uma_vez(
    vm: &mut Vm,
    url: &Url,
    metodo: &str,
    corpo: Option<&(Vec<u8>, &'static str)>,
    cabecalhos: &[(String, String)],
    tempo_ms: u64,
) -> Resultado<RespostaV> {
    let mut con = vm
        .ambiente
        .conectar_tcp(&url.host, url.porta, Some(tempo_ms))?;
    con.tempo_limite(Some(tempo_ms))
        .map_err(|e| erro_io(url, tempo_ms, &e))?;
    let mut req = format!(
        "{metodo} {} HTTP/1.1\r\nHost: {}\r\n",
        url.alvo(),
        url.host_cabecalho()
    );
    if !tem_cabecalho(cabecalhos, "user-agent") {
        req.push_str("User-Agent: gandr\r\n");
    }
    if !tem_cabecalho(cabecalhos, "accept") {
        req.push_str("Accept: */*\r\n");
    }
    req.push_str("Connection: close\r\n");
    for (k, v) in cabecalhos {
        if k.contains(['\r', '\n', ':']) || v.contains(['\r', '\n']) {
            return Err(erro_rede(
                "cabeçalho inválido",
                &format!("{k:?} não pode ter quebra de linha nem dois-pontos no nome"),
            ));
        }
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    if let Some((c, tipo)) = corpo {
        if !tem_cabecalho(cabecalhos, "content-type") {
            req.push_str(&format!("Content-Type: {tipo}\r\n"));
        }
        req.push_str(&format!("Content-Length: {}\r\n", c.len()));
    } else if matches!(metodo, "POST" | "PUT" | "PATCH") {
        req.push_str("Content-Length: 0\r\n");
    }
    req.push_str("\r\n");
    let mut bytes = req.into_bytes();
    if let Some((c, _)) = corpo {
        bytes.extend_from_slice(c);
    }
    con.escrever(&bytes)
        .map_err(|e| erro_io(url, tempo_ms, &e))?;

    let mut dados: Vec<u8> = Vec::new();
    let mut buf = [0u8; 16 * 1024];
    let mut cabeca: Option<(usize, i64, Cabecalhos)> = None;
    let resposta = loop {
        let n = match con.ler(&mut buf) {
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(erro_io(url, tempo_ms, &e)),
        };
        dados.extend_from_slice(&buf[..n]);
        if dados.len() > MAIOR_RESPOSTA {
            return Err(erro_rede(
                &format!("a resposta de {url} é grande demais"),
                "passou de 64 MiB",
            ));
        }
        if cabeca.is_none() {
            if let Some(fim) = achar(&dados, b"\r\n\r\n") {
                let (linha, cs) = ler_cabecalhos(&String::from_utf8_lossy(&dados[..fim]));
                let mut partes = linha.split_whitespace();
                let versao = partes.next().unwrap_or("");
                if !versao.starts_with("HTTP/") {
                    return Err(mal_formada(url, &format!("a primeira linha é {linha:?}")));
                }
                let estado = partes
                    .next()
                    .and_then(|c| c.parse::<i64>().ok())
                    .ok_or_else(|| {
                        mal_formada(url, &format!("sem código de estado em {linha:?}"))
                    })?;
                if (100..200).contains(&estado) {
                    // "100 Continue" e outros informativos: a resposta de verdade vem depois
                    dados.drain(..fim + 4);
                    continue;
                }
                cabeca = Some((fim + 4, estado, cs));
            }
        }
        let fechou = n == 0;
        if let Some((inicio, estado, cs)) = &cabeca {
            let sem_corpo = metodo == "HEAD" || *estado == 204 || *estado == 304;
            let pedacos = cs.iter().any(|(k, v)| {
                k.eq_ignore_ascii_case("transfer-encoding")
                    && v.to_ascii_lowercase().contains("chunked")
            });
            let tamanho = cs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, v)| v.parse::<usize>().ok());
            let resto = &dados[*inicio..];
            let corpo = if sem_corpo {
                Some(Vec::new())
            } else if pedacos {
                match desfazer_pedacos(resto) {
                    Some(Ok(c)) => Some(c),
                    Some(Err(m)) => return Err(mal_formada(url, &m)),
                    None if fechou => {
                        return Err(mal_formada(url, "a conexão fechou no meio de um pedaço"))
                    }
                    None => None,
                }
            } else if let Some(t) = tamanho {
                if resto.len() >= t {
                    Some(resto[..t].to_vec())
                } else if fechou {
                    return Err(mal_formada(
                        url,
                        &format!("chegaram {} dos {t} bytes anunciados", resto.len()),
                    ));
                } else {
                    None
                }
            } else if fechou {
                Some(resto.to_vec())
            } else {
                None
            };
            if let Some(c) = corpo {
                break RespostaV {
                    estado: *estado,
                    cabecalhos: cs.clone(),
                    corpo: c,
                    url: url.to_string(),
                };
            }
        } else if fechou {
            return Err(mal_formada(
                url,
                "a conexão fechou antes do fim dos cabeçalhos",
            ));
        }
    };
    con.fechar();
    Ok(resposta)
}

/// HTTPS pelo `curl` do sistema (o Gandr não tem TLS próprio).
fn via_curl(vm: &mut Vm, p: &Pedido) -> Resultado<RespostaV> {
    let mut args: Vec<String> = vec![
        "-sS".into(),
        "-i".into(),
        "--max-time".into(),
        format!("{:.3}", p.tempo_ms as f64 / 1000.0),
        "-X".into(),
        p.metodo.clone(),
        "-H".into(),
        "Expect:".into(),
    ];
    if !tem_cabecalho(&p.cabecalhos, "user-agent") {
        args.extend(["-A".into(), "gandr".into()]);
    }
    for (k, v) in &p.cabecalhos {
        args.extend(["-H".into(), format!("{k}: {v}")]);
    }
    if let Some((c, tipo)) = &p.corpo {
        if !tem_cabecalho(&p.cabecalhos, "content-type") {
            args.extend(["-H".into(), format!("Content-Type: {tipo}")]);
        }
        args.extend(["--data-raw".into(), String::from_utf8_lossy(c).into_owned()]);
    }
    if p.redirecionamentos > 0 {
        args.extend([
            "-L".into(),
            "--max-redirs".into(),
            p.redirecionamentos.to_string(),
        ]);
        if p.metodo == "POST" {
            // como o cliente próprio: 301 e 302 viram GET, só o 303 também
            args.push("--post301".into());
            args.push("--post302".into());
        }
    }
    const MARCA: &str = "\n__gandr_url__:";
    args.extend([
        "-w".into(),
        format!("{MARCA}%{{url_effective}}"),
        p.url.clone(),
    ]);
    let (codigo, saida, erro) = vm.ambiente.executar_processo("curl", &args).map_err(|e| {
        if e.mensagem.contains("não foi encontrado") {
            erro_rede(
                &format!("não consegui acessar {}", p.url),
                "endereços https precisam do programa curl, que não está instalado",
            )
            .sugerindo("instale o curl ou use um endereço http://")
        } else {
            e
        }
    })?;
    if codigo != 0 {
        let motivo = match codigo {
            6 => "não encontrei o endereço do servidor".to_string(),
            7 => "a conexão foi recusada".to_string(),
            28 => format!(
                "o tempo limite de {} ms acabou antes da resposta",
                p.tempo_ms
            ),
            35 | 60 => "a conexão segura (TLS) falhou ou o certificado não é válido".to_string(),
            47 => "redirecionamentos demais".to_string(),
            _ => erro.trim().trim_start_matches("curl: ").to_string(),
        };
        return Err(erro_rede(
            &format!("a requisição para {} falhou", p.url),
            &motivo,
        ));
    }
    let (conteudo, url_final) = match saida.rfind(MARCA) {
        Some(i) => (&saida[..i], saida[i + MARCA.len()..].trim().to_string()),
        None => (saida.as_str(), p.url.clone()),
    };
    let mut resto = conteudo;
    loop {
        let fim = resto
            .find("\r\n\r\n")
            .ok_or_else(|| erro_rede("a resposta do curl veio incompleta", "sem cabeçalhos"))?;
        let (linha, cs) = ler_cabecalhos(&resto[..fim]);
        let corpo = &resto[fim + 4..];
        let estado = linha
            .split_whitespace()
            .nth(1)
            .and_then(|c| c.parse::<i64>().ok())
            .unwrap_or(0);
        // blocos intermediários: 100 Continue, o "200 Connection established"
        // de um proxy e os redirecionamentos seguidos
        if corpo.starts_with("HTTP/")
            && (estado < 200 || (300..400).contains(&estado) || cs.is_empty())
        {
            resto = corpo;
            continue;
        }
        return Ok(RespostaV {
            estado,
            cabecalhos: cs,
            corpo: corpo.as_bytes().to_vec(),
            url: url_final,
        });
    }
}

fn executar(vm: &mut Vm, mut p: Pedido) -> Resultado<Valor> {
    p.metodo = p.metodo.to_ascii_uppercase();
    if !p.metodo.chars().all(|c| c.is_ascii_alphabetic()) || p.metodo.is_empty() {
        return Err(erro_rede(
            "método HTTP inválido",
            &format!(
                "{:?} não é um método (use GET, POST, PUT, PATCH ou DELETE)",
                p.metodo
            ),
        ));
    }
    let mut url = analisar_url(&p.url)?;
    if !vm.ambiente.rede_permitida() {
        return Err(gandr_vm::ambiente::erro_bloqueado("a rede"));
    }
    if url.esquema == "https" {
        return via_curl(vm, &p).map(valor);
    }
    let mut seguidos = 0;
    loop {
        let r = http_uma_vez(
            vm,
            &url,
            &p.metodo,
            p.corpo.as_ref(),
            &p.cabecalhos,
            p.tempo_ms,
        )?;
        let destino = r.cabecalho("location").map(str::to_string);
        let redireciona = matches!(r.estado, 301 | 302 | 303 | 307 | 308) && destino.is_some();
        if !redireciona || p.redirecionamentos == 0 {
            return Ok(valor(r));
        }
        if seguidos >= p.redirecionamentos {
            return Err(erro_rede(
                &format!("a requisição para {} falhou", p.url),
                &format!("redirecionamentos demais (mais de {})", p.redirecionamentos),
            )
            .sugerindo(
                "aumente o parâmetro redirecionamentos ou confira se o servidor não está em ciclo",
            ));
        }
        seguidos += 1;
        let novo = resolver(&url, destino.as_deref().unwrap_or("/"))?;
        if r.estado == 303 || (matches!(r.estado, 301 | 302) && p.metodo == "POST") {
            p.metodo = "GET".into();
            p.corpo = None;
        }
        if novo.esquema == "https" {
            p.url = novo.to_string();
            p.redirecionamentos -= seguidos;
            return via_curl(vm, &p).map(valor);
        }
        url = novo;
    }
}

fn tempo_de(a: &[Valor], i: usize) -> Resultado<Option<u64>> {
    match arg(a, i) {
        None => Ok(None),
        Some(_) => {
            let n = int(a, i)?;
            if n <= 0 {
                return Err(ErroExec::novo(
                    "E3012",
                    format!("o tempo limite precisa ser positivo (em milissegundos), mas é {n}"),
                ));
            }
            Ok(Some(n as u64))
        }
    }
}

fn redirecionamentos_de(a: &[Valor], i: usize) -> Resultado<u32> {
    match arg(a, i) {
        None => Ok(REDIRECIONAMENTOS_PADRAO),
        Some(_) => {
            let n = int(a, i)?;
            if !(0..=50).contains(&n) {
                return Err(ErroExec::novo(
                    "E3012",
                    format!("redirecionamentos vai de 0 a 50, mas é {n}"),
                ));
            }
            Ok(n as u32)
        }
    }
}

/// `rede.obter(url, cabeçalhos, tempo, redir)` e parecidos: `com_corpo` diz se
/// o segundo argumento é o corpo.
fn requisicao(vm: &mut Vm, metodo: &str, a: &[Valor], com_corpo: bool) -> Resultado<Valor> {
    let url = texto(a, 0)?.to_string();
    let d = if com_corpo { 1 } else { 0 };
    let corpo = if com_corpo {
        corpo_de(arg(a, 1))?
    } else {
        None
    };
    let p = Pedido {
        metodo: metodo.into(),
        url,
        corpo,
        cabecalhos: cabecalhos_de(arg(a, 1 + d))?,
        tempo_ms: tempo_de(a, 2 + d)?.unwrap_or(TEMPO_PADRAO),
        redirecionamentos: redirecionamentos_de(a, 3 + d)?,
    };
    executar(vm, p)
}

/// Texto de uma URL, para outros módulos (o `brasil` consulta o ViaCEP).
pub(crate) fn obter_texto(vm: &mut Vm, url: &str) -> Resultado<(i64, String)> {
    let p = Pedido {
        metodo: "GET".into(),
        url: url.into(),
        corpo: None,
        cabecalhos: vec![("Accept".into(), "application/json".into())],
        tempo_ms: TEMPO_PADRAO,
        redirecionamentos: REDIRECIONAMENTOS_PADRAO,
    };
    let v = executar(vm, p)?;
    let r = crate::nativos::como::<RespostaV>(&v).expect("a requisição devolve uma resposta");
    Ok((r.estado, r.texto()))
}

fn curl_existe(vm: &mut Vm) -> bool {
    vm.ambiente.rede_permitida()
        && matches!(
            vm.ambiente
                .executar_processo("curl", &["--version".to_string()]),
            Ok((0, _, _))
        )
}

// ----- cliente com URL base --------------------------------------------------------

#[derive(Debug)]
pub struct ClienteV(RefCell<Cliente>);

#[derive(Debug)]
struct Cliente {
    base: String,
    cabecalhos: Vec<(String, String)>,
    tempo_ms: u64,
}

impl ValorNativo for ClienteV {
    fn receptor(&self) -> u8 {
        Receptor::ClienteHttp as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "clienteHttp"
    }
    fn exibir(&self) -> String {
        format!("<clienteHttp \"{}\">", self.0.borrow().base)
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        Some(Vista::Campos(vec![(
            "base",
            format!("{:?}", self.0.borrow().base),
        )]))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

fn juntar_url(base: &str, caminho: &str) -> String {
    if caminho.contains("://") || base.is_empty() {
        return caminho.to_string();
    }
    if caminho.is_empty() {
        return base.to_string();
    }
    match (base.ends_with('/'), caminho.starts_with('/')) {
        (true, true) => format!("{base}{}", &caminho[1..]),
        (false, false) => format!("{base}/{caminho}"),
        _ => format!("{base}{caminho}"),
    }
}

fn pelo_cliente(vm: &mut Vm, metodo: &str, a: &[Valor], com_corpo: bool) -> Resultado<Valor> {
    let caminho = match arg(a, 1) {
        None => String::new(),
        Some(_) => texto(a, 1)?.to_string(),
    };
    let d = if com_corpo { 1 } else { 0 };
    let corpo = if com_corpo {
        corpo_de(arg(a, 2))?
    } else {
        None
    };
    let extras = cabecalhos_de(arg(a, 2 + d))?;
    let p = com::<ClienteV, _>(a, 0, "um cliente HTTP", |c| {
        let c = c.0.borrow();
        // os cabeçalhos da chamada valem mais que os do cliente
        let mut cabecalhos: Cabecalhos = c
            .cabecalhos
            .iter()
            .filter(|(k, _)| !tem_cabecalho(&extras, k))
            .cloned()
            .collect();
        cabecalhos.extend(extras);
        Ok(Pedido {
            metodo: metodo.into(),
            url: juntar_url(&c.base, &caminho),
            corpo,
            cabecalhos,
            tempo_ms: c.tempo_ms,
            redirecionamentos: REDIRECIONAMENTOS_PADRAO,
        })
    })?;
    executar(vm, p)
}

// ----- conexão TCP -----------------------------------------------------------------

pub struct ConexaoV(RefCell<EstadoConexao>);

struct EstadoConexao {
    con: Option<Box<dyn ConexaoTcp>>,
    buffer: Vec<u8>,
    remoto: String,
    local: String,
    terminou: bool,
}

impl fmt::Debug for ConexaoV {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ConexaoV({})", self.0.borrow().remoto)
    }
}

impl ValorNativo for ConexaoV {
    fn receptor(&self) -> u8 {
        Receptor::Conexao as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "conexão"
    }
    fn exibir(&self) -> String {
        let e = self.0.borrow();
        format!(
            "<conexão com {}{}>",
            e.remoto,
            if e.con.is_some() { "" } else { " fechada" }
        )
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        let e = self.0.borrow();
        Some(Vista::Campos(vec![
            ("com", format!("{:?}", e.remoto.to_string())),
            ("aberta", logico(e.con.is_some())),
        ]))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

fn nova_conexao(con: Box<dyn ConexaoTcp>) -> Valor {
    let remoto = con.remoto();
    let local = con.local();
    valor(ConexaoV(RefCell::new(EstadoConexao {
        con: Some(con),
        buffer: Vec::new(),
        remoto,
        local,
        terminou: false,
    })))
}

fn erro_conexao(e: &EstadoConexao, o_que: &str, err: &std::io::Error) -> ErroExec {
    erro_rede(
        &format!("não consegui {o_que} (conexão com {})", e.remoto),
        &motivo_rede(err),
    )
}

fn com_conexao<R>(a: &[Valor], f: impl FnOnce(&mut EstadoConexao) -> Resultado<R>) -> Resultado<R> {
    com::<ConexaoV, _>(a, 0, "uma conexão", |c| f(&mut c.0.borrow_mut()))
}

fn aberta(e: &mut EstadoConexao) -> Resultado<&mut Box<dyn ConexaoTcp>> {
    let remoto = e.remoto.clone();
    e.con.as_mut().ok_or_else(|| {
        ErroExec::novo("E3012", format!("a conexão com {remoto} já foi fechada"))
            .sugerindo("abra outra com rede.conectar")
    })
}

/// Lê mais um pouco para o buffer; falso se o outro lado fechou.
fn encher(e: &mut EstadoConexao) -> Resultado<bool> {
    if e.terminou {
        return Ok(false);
    }
    let mut buf = [0u8; 8192];
    loop {
        let r = aberta(e)?.ler(&mut buf);
        match r {
            Ok(0) => {
                e.terminou = true;
                return Ok(false);
            }
            Ok(n) => {
                e.buffer.extend_from_slice(&buf[..n]);
                return Ok(true);
            }
            Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(erro_conexao(e, "ler", &err)),
        }
    }
}

/// Tira até `n` bytes do buffer, sem cortar um caractere UTF-8 ao meio
/// (a não ser que a conexão já tenha terminado).
fn tirar(e: &mut EstadoConexao, n: usize) -> String {
    let mut fim = n.min(e.buffer.len());
    if !e.terminou {
        if let Err(err) = std::str::from_utf8(&e.buffer[..fim]) {
            if err.error_len().is_none() && err.valid_up_to() > 0 {
                fim = err.valid_up_to();
            }
        }
    }
    let parte: Vec<u8> = e.buffer.drain(..fim).collect();
    String::from_utf8_lossy(&parte).into_owned()
}

fn escrever(a: &[Valor], quebra: bool) -> Resultado<Valor> {
    let mut t = match arg(a, 1) {
        None => String::new(),
        Some(v) => como_texto(v),
    };
    if quebra {
        t.push('\n');
    }
    com_conexao(a, |e| {
        let r = aberta(e)?.escrever(t.as_bytes());
        r.map_err(|err| erro_conexao(e, "escrever", &err))
    })?;
    Ok(Valor::Nulo)
}

// ----- servidor TCP ----------------------------------------------------------------

pub struct ServidorV(RefCell<Option<Box<dyn ServidorTcp>>>, u16);

impl fmt::Debug for ServidorV {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ServidorV({})", self.1)
    }
}

impl ValorNativo for ServidorV {
    fn receptor(&self) -> u8 {
        Receptor::Servidor as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "servidor"
    }
    fn exibir(&self) -> String {
        format!(
            "<servidor na porta {}{}>",
            self.1,
            if self.0.borrow().is_some() {
                ""
            } else {
                " fechado"
            }
        )
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        Some(Vista::Campos(vec![
            ("porta", self.1.to_string()),
            ("aberto", logico(self.0.borrow().is_some())),
        ]))
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

fn porta_de(n: i64) -> Resultado<u16> {
    u16::try_from(n)
        .map_err(|_| ErroExec::novo("E3012", format!("a porta vai de 0 a 65535, mas é {n}")))
}

fn aceitar(s: &ServidorV) -> Resultado<Box<dyn ConexaoTcp>> {
    match s.0.borrow_mut().as_mut() {
        Some(srv) => srv.aceitar(),
        None => Err(ErroExec::novo(
            "E3012",
            format!("o servidor da porta {} já foi fechado", s.1),
        )),
    }
}

// ----- servidor HTTP didático ------------------------------------------------------

/// Lê uma requisição HTTP inteira (cabeçalhos e corpo com Content-Length).
fn ler_requisicao(
    con: &mut Box<dyn ConexaoTcp>,
) -> std::io::Result<Option<(String, Cabecalhos, Vec<u8>)>> {
    let mut dados = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        if let Some(fim) = achar(&dados, b"\r\n\r\n") {
            let (linha, cs) = ler_cabecalhos(&String::from_utf8_lossy(&dados[..fim]));
            let tamanho = cs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("content-length"))
                .and_then(|(_, v)| v.parse::<usize>().ok())
                .unwrap_or(0)
                .min(MAIOR_RESPOSTA);
            while dados.len() < fim + 4 + tamanho {
                let n = con.ler(&mut buf)?;
                if n == 0 {
                    break;
                }
                dados.extend_from_slice(&buf[..n]);
            }
            let corpo = dados[fim + 4..].iter().take(tamanho).copied().collect();
            return Ok(Some((linha, cs, corpo)));
        }
        let n = con.ler(&mut buf)?;
        if n == 0 {
            return Ok(None);
        }
        dados.extend_from_slice(&buf[..n]);
        if dados.len() > MAIOR_RESPOSTA {
            return Ok(None);
        }
    }
}

fn obter_do_dic(d: &Dic, k: &str) -> Option<Valor> {
    d.obter(&chave(k).0).cloned()
}

/// A resposta HTTP para o que o tratador devolveu.
fn montar_resposta(v: &Valor) -> Resultado<Vec<u8>> {
    let mut estado = 200;
    let mut cabecalhos: Vec<(String, String)> = Vec::new();
    let mut corpo_v = v.clone();
    if let Valor::Dicionario(d) = v {
        let d = d.borrow();
        if obter_do_dic(&d, "estado").is_some() || obter_do_dic(&d, "corpo").is_some() {
            if let Some(e) = obter_do_dic(&d, "estado") {
                estado = match e {
                    Valor::Inteiro(n) if (100..1000).contains(&n) => n,
                    e => {
                        return Err(tipo_errado(
                            "o \"estado\" da resposta é um inteiro de 100 a 999",
                            &e,
                        ))
                    }
                };
            }
            cabecalhos = cabecalhos_de(
                obter_do_dic(&d, "cabeçalhos")
                    .or_else(|| obter_do_dic(&d, "cabecalhos"))
                    .as_ref()
                    .filter(|x| !matches!(x, Valor::Nulo)),
            )?;
            corpo_v = obter_do_dic(&d, "corpo").unwrap_or(Valor::Nulo);
        }
    }
    let corpo = match &corpo_v {
        Valor::Nulo if estado == 200 => {
            estado = 204;
            None
        }
        Valor::Nulo => None,
        v => corpo_de(Some(v))?,
    };
    let mut s = format!(
        "HTTP/1.1 {estado} {}\r\nServer: gandr\r\nConnection: close\r\n",
        razao_ingles(estado)
    );
    let (bytes, tipo) = corpo.unwrap_or((Vec::new(), ""));
    if !tipo.is_empty() && !tem_cabecalho(&cabecalhos, "content-type") {
        s.push_str(&format!("Content-Type: {tipo}\r\n"));
    }
    for (k, v) in &cabecalhos {
        if k.contains(['\r', '\n']) || v.contains(['\r', '\n']) {
            return Err(ErroExec::novo(
                "E3012",
                format!("o cabeçalho {k:?} da resposta tem quebra de linha"),
            ));
        }
        if !k.eq_ignore_ascii_case("content-length") && !k.eq_ignore_ascii_case("connection") {
            s.push_str(&format!("{k}: {v}\r\n"));
        }
    }
    s.push_str(&format!("Content-Length: {}\r\n\r\n", bytes.len()));
    let mut r = s.into_bytes();
    r.extend_from_slice(&bytes);
    Ok(r)
}

fn servir_http(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let tratador = a.get(1).cloned().unwrap_or(Valor::Nulo);
    let maximo = match arg(a, 2) {
        None => None,
        Some(_) => Some(int(a, 2)?.max(0)),
    };
    let proprio: Option<Rc<Box<dyn ValorNativo>>> = match arg(a, 0) {
        Some(Valor::Inteiro(p)) => {
            let porta = porta_de(*p)?;
            let endereco = match arg(a, 3) {
                None => "127.0.0.1".to_string(),
                Some(_) => texto(a, 3)?.to_string(),
            };
            let srv = vm.ambiente.ouvir_tcp(&endereco, porta)?;
            let porta = srv.porta();
            Some(Rc::new(Box::new(ServidorV(RefCell::new(Some(srv)), porta))))
        }
        _ => None,
    };
    let servidor: Rc<Box<dyn ValorNativo>> = match proprio {
        Some(s) => s,
        None => {
            crate::nativos::nativo::<ServidorV>(a, 0, "uma porta ou um servidor de rede.ouvir")?
        }
    };
    let servidor = servidor.como_any().downcast_ref::<ServidorV>().unwrap();
    let mut atendidas = 0i64;
    while maximo.is_none_or(|m| atendidas < m) {
        let mut con = aceitar(servidor)?;
        let _ = con.tempo_limite(Some(TEMPO_PADRAO));
        let remoto = con.remoto();
        let Ok(Some((linha, cs, corpo))) = ler_requisicao(&mut con) else {
            con.fechar();
            continue;
        };
        let mut partes = linha.split_whitespace();
        let metodo = partes.next().unwrap_or("").to_string();
        let alvo = partes.next().unwrap_or("/").to_string();
        let (caminho, consulta) = match alvo.split_once('?') {
            Some((c, q)) => (c.to_string(), q.to_string()),
            None => (alvo.clone(), String::new()),
        };
        let req = novo_dic(vec![
            ("método".into(), v_texto(&metodo)),
            ("caminho".into(), v_texto(decodificar_caminho(&caminho))),
            ("consulta".into(), v_texto(&consulta)),
            ("parâmetros".into(), parametros(&consulta)),
            (
                "cabeçalhos".into(),
                novo_dic(
                    cs.iter()
                        .map(|(k, v)| (k.to_ascii_lowercase(), v_texto(v)))
                        .collect(),
                ),
            ),
            ("corpo".into(), v_texto(String::from_utf8_lossy(&corpo))),
            ("remoto".into(), v_texto(&remoto)),
        ]);
        atendidas += 1;
        // o servidor roda até o fim do programa: o monte coleta entre os
        // pedidos (a guarda segura o tratador e a resposta)
        let laco = crate::Laco::novo(&[&tratador], &[]);
        let resposta = match laco.chamar(vm, &tratador, &[req]) {
            Ok(v) => montar_resposta(&v),
            Err(e) => Err(e),
        };
        match resposta {
            Ok(bytes) => {
                let _ = con.escrever(&bytes);
                con.fechar();
            }
            Err(e) => {
                let _ = con.escrever(
                    b"HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
                );
                con.fechar();
                return Err(e);
            }
        }
    }
    Ok(Valor::Inteiro(atendidas))
}

/// No caminho, só o %XX é decodificado (o + continua +).
fn decodificar_caminho(c: &str) -> String {
    decodificar(&c.replace('+', "%2B"))
}

// ----- tabela ----------------------------------------------------------------------

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "rede.obter" => |vm, a| requisicao(vm, "GET", a, false),
        "rede.enviar" => |vm, a| requisicao(vm, "POST", a, true),
        "rede.atualizar" => |vm, a| requisicao(vm, "PUT", a, true),
        "rede.modificar" => |vm, a| requisicao(vm, "PATCH", a, true),
        "rede.remover" => |vm, a| requisicao(vm, "DELETE", a, false),
        "rede.requisicao" => |vm, a| {
            let metodo = texto(a, 0)?.to_string();
            requisicao(vm, &metodo, &a[1.min(a.len())..], true)
        },
        "rede.cliente" => |_, a| {
            let base = match arg(a, 0) {
                None => String::new(),
                Some(_) => texto(a, 0)?.trim_end_matches('/').to_string(),
            };
            if !base.is_empty() {
                analisar_url(&base)?;
            }
            Ok(valor(ClienteV(RefCell::new(Cliente {
                base,
                cabecalhos: cabecalhos_de(arg(a, 1))?,
                tempo_ms: tempo_de(a, 2)?.unwrap_or(TEMPO_PADRAO),
            }))))
        },
        "rede.conectar" => |vm, a| {
            let host = texto(a, 0)?;
            let porta = porta_de(int(a, 1)?)?;
            let tempo = tempo_de(a, 2)?;
            let mut con =
                vm.ambiente
                    .conectar_tcp(&host, porta, Some(tempo.unwrap_or(TEMPO_PADRAO)))?;
            if let Some(t) = tempo {
                let _ = con.tempo_limite(Some(t));
            }
            Ok(nova_conexao(con))
        },
        "rede.ouvir" => |vm, a| {
            let porta = porta_de(int(a, 0)?)?;
            let endereco = match arg(a, 1) {
                None => "127.0.0.1".to_string(),
                Some(_) => texto(a, 1)?.to_string(),
            };
            let srv = vm.ambiente.ouvir_tcp(&endereco, porta)?;
            let porta = srv.porta();
            Ok(valor(ServidorV(RefCell::new(Some(srv)), porta)))
        },
        "rede.servirHttp" => servir_http,
        "rede.analisarUrl" => |_, a| {
            let u = analisar_url(&texto(a, 0)?)?;
            Ok(novo_dic(vec![
                ("esquema".into(), v_texto(&u.esquema)),
                ("host".into(), v_texto(&u.host)),
                ("porta".into(), Valor::Inteiro(u.porta as i64)),
                ("caminho".into(), v_texto(&u.caminho)),
                ("consulta".into(), v_texto(&u.consulta)),
                ("fragmento".into(), v_texto(&u.fragmento)),
                ("parâmetros".into(), parametros(&u.consulta)),
            ]))
        },
        "rede.codificarUrl" => |_, a| Ok(v_texto(codificar(&texto(a, 0)?))),
        "rede.decodificarUrl" => |_, a| Ok(v_texto(decodificar(&texto(a, 0)?))),
        "rede.codificarFormulario" => |_, a| {
            let d = crate::dic(a, 0)?;
            let partes: Vec<String> = d
                .borrow()
                .entradas
                .iter()
                .map(|(k, v)| {
                    format!(
                        "{}={}",
                        codificar(&como_texto(k)),
                        codificar(&como_texto(v))
                    )
                })
                .collect();
            Ok(v_texto(partes.join("&")))
        },
        "rede.mensagemDoEstado" => |_, a| Ok(v_texto(mensagem_do_estado(int(a, 0)?))),
        "rede.disponivel" => |vm, _| Ok(Valor::Logico(vm.ambiente.rede_permitida())),
        "rede.httpsDisponivel" => |vm, _| Ok(Valor::Logico(curl_existe(vm))),
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    Some(match (rec, nome) {
        (Receptor::Resposta, "texto") => {
            |_, a| com::<RespostaV, _>(a, 0, "uma resposta", |r| Ok(v_texto(r.texto())))
        }
        (Receptor::Resposta, "json") => |_, a| {
            let t = com::<RespostaV, _>(a, 0, "uma resposta", |r| Ok(r.texto()))?;
            Ok(crate::formatos::para_valor(crate::formatos::ler_json(&t)?))
        },
        (Receptor::Resposta, "cabecalho") => |_, a| {
            let nome = texto(a, 1)?;
            com::<RespostaV, _>(a, 0, "uma resposta", |r| {
                Ok(r.cabecalho(&nome).map(v_texto).unwrap_or(Valor::Nulo))
            })
        },
        (Receptor::Conexao, "escrever") => |_, a| escrever(a, false),
        (Receptor::Conexao, "escreverLinha") => |_, a| escrever(a, true),
        (Receptor::Conexao, "ler") => |_, a| {
            let maximo = match arg(a, 1) {
                None => 4096,
                Some(_) => int(a, 1)?.max(1) as usize,
            };
            com_conexao(a, |e| {
                if e.buffer.is_empty() {
                    encher(e)?;
                }
                Ok(v_texto(tirar(e, maximo)))
            })
        },
        (Receptor::Conexao, "lerLinha") => |_, a| {
            com_conexao(a, |e| loop {
                if let Some(i) = e.buffer.iter().position(|b| *b == b'\n') {
                    let linha: Vec<u8> = e.buffer.drain(..=i).collect();
                    let t = String::from_utf8_lossy(&linha[..i]).into_owned();
                    return Ok(v_texto(t.strip_suffix('\r').unwrap_or(&t)));
                }
                if !encher(e)? {
                    if e.buffer.is_empty() {
                        return Ok(Valor::Nulo);
                    }
                    let resto: Vec<u8> = std::mem::take(&mut e.buffer);
                    return Ok(v_texto(String::from_utf8_lossy(&resto)));
                }
            })
        },
        (Receptor::Conexao, "lerTudo") => |_, a| {
            com_conexao(a, |e| {
                while encher(e)? {
                    if e.buffer.len() > MAIOR_RESPOSTA {
                        return Err(erro_rede(
                            "a conexão mandou dados demais",
                            "passou de 64 MiB",
                        ));
                    }
                }
                let n = e.buffer.len();
                Ok(v_texto(tirar(e, n)))
            })
        },
        (Receptor::Conexao, "tempoLimite") => |_, a| {
            let t = tempo_de(a, 1)?;
            com_conexao(a, |e| {
                let r = aberta(e)?.tempo_limite(t);
                r.map_err(|err| erro_conexao(e, "mudar o tempo limite", &err))
            })?;
            Ok(Valor::Nulo)
        },
        (Receptor::Conexao, "remoto") => |_, a| com_conexao(a, |e| Ok(v_texto(&e.remoto))),
        (Receptor::Conexao, "local") => |_, a| com_conexao(a, |e| Ok(v_texto(&e.local))),
        (Receptor::Conexao, "fechar" | "finalizar") => |_, a| {
            com_conexao(a, |e| {
                if let Some(mut c) = e.con.take() {
                    c.fechar();
                }
                Ok(Valor::Nulo)
            })
        },
        (Receptor::Conexao, "fechada") => {
            |_, a| com_conexao(a, |e| Ok(Valor::Logico(e.con.is_none())))
        }
        (Receptor::Servidor, "aceitar") => |_, a| {
            let con = com::<ServidorV, _>(a, 0, "um servidor", aceitar)?;
            Ok(nova_conexao(con))
        },
        (Receptor::Servidor, "porta") => {
            |_, a| com::<ServidorV, _>(a, 0, "um servidor", |s| Ok(Valor::Inteiro(s.1 as i64)))
        }
        (Receptor::Servidor, "fechar" | "finalizar") => |_, a| {
            com::<ServidorV, _>(a, 0, "um servidor", |s| {
                s.0.borrow_mut().take();
                Ok(Valor::Nulo)
            })
        },
        (Receptor::ClienteHttp, "obter") => |vm, a| pelo_cliente(vm, "GET", a, false),
        (Receptor::ClienteHttp, "enviar") => |vm, a| pelo_cliente(vm, "POST", a, true),
        (Receptor::ClienteHttp, "atualizar") => |vm, a| pelo_cliente(vm, "PUT", a, true),
        (Receptor::ClienteHttp, "modificar") => |vm, a| pelo_cliente(vm, "PATCH", a, true),
        (Receptor::ClienteHttp, "remover") => |vm, a| pelo_cliente(vm, "DELETE", a, false),
        (Receptor::ClienteHttp, "cabecalho") => |_, a| {
            let k = texto(a, 1)?.to_string();
            let v = texto(a, 2)?.to_string();
            com::<ClienteV, _>(a, 0, "um cliente HTTP", |c| {
                let mut c = c.0.borrow_mut();
                c.cabecalhos.retain(|(x, _)| !x.eq_ignore_ascii_case(&k));
                c.cabecalhos.push((k, v));
                Ok(Valor::Nulo)
            })
        },
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn urls() {
        let u = analisar_url("http://Exemplo.com:8080/a/b?x=1#topo").unwrap();
        assert_eq!(
            (
                u.host.as_str(),
                u.porta,
                u.caminho.as_str(),
                u.consulta.as_str(),
                u.fragmento.as_str()
            ),
            ("exemplo.com", 8080, "/a/b", "x=1", "topo")
        );
        assert_eq!(u.to_string(), "http://exemplo.com:8080/a/b?x=1");
        let v6 = analisar_url("http://[::1]:9000").unwrap();
        assert_eq!(
            (v6.host.as_str(), v6.porta, v6.caminho.as_str()),
            ("::1", 9000, "/")
        );
        assert_eq!(analisar_url("https://a.b").unwrap().porta, 443);
        assert!(analisar_url("ftp://a").is_err());
        assert_eq!(resolver(&u, "c").unwrap().caminho, "/a/c");
        assert_eq!(
            resolver(&u, "/z?k=2").unwrap().to_string(),
            "http://exemplo.com:8080/z?k=2"
        );
    }

    #[test]
    fn codificacao_e_pedacos() {
        assert_eq!(codificar("a b&c/ç"), "a%20b%26c%2F%C3%A7");
        assert_eq!(decodificar("a%20b+c%C3%A7%zz%"), "a b cç%zz%");
        assert_eq!(
            desfazer_pedacos(b"4\r\nWiki\r\n5;x=1\r\npedia\r\n0\r\n\r\n")
                .unwrap()
                .unwrap(),
            b"Wikipedia"
        );
        assert!(desfazer_pedacos(b"4\r\nWi").is_none());
    }
}
