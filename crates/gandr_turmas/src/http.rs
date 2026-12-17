//! HTTP/1.1 mínimo sobre a biblioteca padrão: leitura de pedidos e escrita
//! de respostas para o servidor das turmas, e um cliente para a IA do
//! servidor (o `[ia]` do turmas.toml) criar exercícios.
//!
//! O cliente fala `http://` direto pelo TCP e manda os endereços `https://`
//! ao programa `curl` do sistema, como o módulo `rede` faz (o Gandr não tem
//! TLS próprio). O cliente do módulo `rede` não serve aqui porque vive dentro
//! da máquina virtual (passa pelo ambiente que o corretor e os testes podem
//! recusar), e o servidor HTTP didático dele atende programas Gandr, um
//! pedido de cada vez.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

/// Maior cabeçalho aceito (64 KiB) e maior corpo (4 MiB).
const MAIOR_CABECALHO: usize = 64 * 1024;
const MAIOR_CORPO: usize = 4 * 1024 * 1024;
/// Tempo limite das conexões, nos dois sentidos.
pub const TEMPO_LIMITE: Duration = Duration::from_secs(30);

/// Um pedido HTTP recebido. Os nomes dos cabeçalhos ficam em minúsculas.
#[derive(Debug, Clone, Default)]
pub struct Pedido {
    pub metodo: String,
    pub caminho: String,
    pub consulta: String,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: Vec<u8>,
    /// O endereço de rede de quem pediu (o servidor preenche).
    pub remoto: Option<String>,
}

impl Pedido {
    pub fn cabecalho(&self, nome: &str) -> Option<&str> {
        self.cabecalhos
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(nome))
            .map(|(_, v)| v.as_str())
    }

    /// Os parâmetros da consulta (`?a=1&b=2`).
    pub fn consulta(&self) -> Vec<(String, String)> {
        ler_formulario(&self.consulta)
    }

    /// Os campos de um formulário (`application/x-www-form-urlencoded`).
    pub fn formulario(&self) -> Vec<(String, String)> {
        let tipo = self.cabecalho("content-type").unwrap_or_default();
        if !tipo.starts_with("application/x-www-form-urlencoded") {
            return Vec::new();
        }
        ler_formulario(&String::from_utf8_lossy(&self.corpo))
    }

    /// Um parâmetro da consulta ou, se não houver, do formulário.
    pub fn parametro(&self, nome: &str) -> Option<String> {
        self.consulta()
            .into_iter()
            .chain(self.formulario())
            .find(|(k, _)| k == nome)
            .map(|(_, v)| v)
    }

    /// Um cookie do cabeçalho `Cookie`.
    pub fn cookie(&self, nome: &str) -> Option<String> {
        self.cabecalho("cookie")?.split(';').find_map(|par| {
            let (k, v) = par.trim().split_once('=')?;
            (k == nome).then(|| v.to_string())
        })
    }
}

/// Uma resposta HTTP (do servidor ou recebida pelo cliente).
#[derive(Debug, Clone, Default)]
pub struct Resposta {
    pub status: u16,
    pub cabecalhos: Vec<(String, String)>,
    pub corpo: Vec<u8>,
}

impl Resposta {
    pub fn nova(status: u16, tipo: &str, corpo: impl Into<Vec<u8>>) -> Resposta {
        Resposta {
            status,
            cabecalhos: vec![("Content-Type".into(), tipo.into())],
            corpo: corpo.into(),
        }
    }

    pub fn html(status: u16, texto: impl Into<String>) -> Resposta {
        Resposta::nova(status, "text/html; charset=utf-8", texto.into())
    }

    pub fn json(status: u16, texto: impl Into<String>) -> Resposta {
        Resposta::nova(status, "application/json; charset=utf-8", texto.into())
    }

    pub fn texto(status: u16, texto: impl Into<String>) -> Resposta {
        Resposta::nova(status, "text/plain; charset=utf-8", texto.into())
    }

    pub fn redirecionar(status: u16, local: &str) -> Resposta {
        let mut r = Resposta::texto(status, format!("Redirecionando para {local}\n"));
        r.cabecalhos.push(("Location".into(), local.into()));
        r
    }

    pub fn com(mut self, nome: &str, valor: &str) -> Resposta {
        self.cabecalhos.push((nome.into(), valor.into()));
        self
    }

    pub fn cabecalho(&self, nome: &str) -> Option<&str> {
        self.cabecalhos
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(nome))
            .map(|(_, v)| v.as_str())
    }

    pub fn corpo_texto(&self) -> String {
        String::from_utf8_lossy(&self.corpo).to_string()
    }
}

fn razao(status: u16) -> &'static str {
    match status {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        302 => "Found",
        303 => "See Other",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        413 => "Payload Too Large",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        _ => "Status",
    }
}

/// Lê um pedido da conexão (cabeçalhos e corpo pelo `Content-Length`).
pub fn ler_pedido(conexao: &mut TcpStream) -> Result<Pedido, String> {
    let _ = conexao.set_read_timeout(Some(TEMPO_LIMITE));
    let mut leitor = BufReader::new(conexao);
    let mut linha = String::new();
    let mut lidos = 0;
    leitor
        .read_line(&mut linha)
        .map_err(|e| format!("conexão interrompida: {e}"))?;
    lidos += linha.len();
    let mut partes = linha.split_whitespace();
    let metodo = partes.next().ok_or("pedido vazio")?.to_string();
    let alvo = partes.next().ok_or("pedido sem caminho")?.to_string();
    let mut cabecalhos = Vec::new();
    loop {
        let mut l = String::new();
        let n = leitor
            .read_line(&mut l)
            .map_err(|e| format!("conexão interrompida: {e}"))?;
        lidos += n;
        if lidos > MAIOR_CABECALHO {
            return Err("cabeçalho grande demais".into());
        }
        let l = l.trim_end_matches(['\r', '\n']);
        if n == 0 || l.is_empty() {
            break;
        }
        if let Some((k, v)) = l.split_once(':') {
            cabecalhos.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let tamanho: usize = cabecalhos
        .iter()
        .find(|(k, _)| k == "content-length")
        .and_then(|(_, v)| v.parse().ok())
        .unwrap_or(0);
    if tamanho > MAIOR_CORPO {
        return Err("corpo grande demais".into());
    }
    let mut corpo = vec![0u8; tamanho];
    leitor
        .read_exact(&mut corpo)
        .map_err(|e| format!("corpo incompleto: {e}"))?;
    let (caminho, consulta) = match alvo.split_once('?') {
        Some((c, q)) => (c.to_string(), q.to_string()),
        None => (alvo, String::new()),
    };
    Ok(Pedido {
        metodo,
        caminho: decodificar(&caminho),
        consulta,
        cabecalhos,
        corpo,
        remoto: None,
    })
}

/// Escreve a resposta e fecha a conversa (`Connection: close`).
pub fn escrever_resposta(conexao: &mut TcpStream, r: &Resposta) -> std::io::Result<()> {
    let mut s = format!("HTTP/1.1 {} {}\r\n", r.status, razao(r.status));
    for (k, v) in &r.cabecalhos {
        s.push_str(&format!("{k}: {v}\r\n"));
    }
    s.push_str(&format!(
        "Content-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        r.corpo.len()
    ));
    conexao.write_all(s.as_bytes())?;
    conexao.write_all(&r.corpo)?;
    conexao.flush()
}

/// Decodifica `%XX` (e `+` como espaço) num texto.
pub fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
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
    String::from_utf8_lossy(&v).to_string()
}

/// Codifica um texto para ir numa URL ou num formulário.
pub fn codificar(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            r.push(b as char);
        } else {
            r.push_str(&format!("%{b:02X}"));
        }
    }
    r
}

/// Lê `a=1&b=2` (consulta ou formulário).
pub fn ler_formulario(s: &str) -> Vec<(String, String)> {
    s.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| match p.split_once('=') {
            Some((k, v)) => (decodificar(k), decodificar(v)),
            None => (decodificar(p), String::new()),
        })
        .collect()
}

/// Monta `a=1&b=2`.
pub fn formulario(pares: &[(&str, &str)]) -> String {
    pares
        .iter()
        .map(|(k, v)| format!("{}={}", codificar(k), codificar(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Escapa um texto para HTML.
pub fn escapar(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            '\'' => s.push_str("&#39;"),
            c => s.push(c),
        }
    }
    s
}

// ----- cliente ----------------------------------------------------------------------

/// Faz um pedido HTTP. `https://` vai pelo `curl` do sistema.
pub fn requisitar(
    metodo: &str,
    url: &str,
    cabecalhos: &[(&str, &str)],
    corpo: &[u8],
) -> Result<Resposta, String> {
    requisitar_com_prazo(metodo, url, cabecalhos, corpo, TEMPO_LIMITE)
}

/// Como `requisitar`, com outro prazo (a IA pode levar minutos para responder).
pub fn requisitar_com_prazo(
    metodo: &str,
    url: &str,
    cabecalhos: &[(&str, &str)],
    corpo: &[u8],
    prazo: Duration,
) -> Result<Resposta, String> {
    if url.starts_with("https://") {
        return via_curl(metodo, url, cabecalhos, corpo, prazo);
    }
    let resto = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("endereço {url:?} não começa com http:// nem https://"))?;
    let (hospedeiro, alvo) = match resto.find('/') {
        Some(i) => (&resto[..i], &resto[i..]),
        None => (resto, "/"),
    };
    let endereco = if hospedeiro.contains(':') {
        hospedeiro.to_string()
    } else {
        format!("{hospedeiro}:80")
    };
    let mut c = TcpStream::connect(&endereco)
        .map_err(|e| format!("não consegui conectar a {endereco}: {e}"))?;
    let _ = c.set_read_timeout(Some(prazo));
    let _ = c.set_write_timeout(Some(prazo));
    let mut s = format!("{metodo} {alvo} HTTP/1.1\r\nHost: {hospedeiro}\r\nConnection: close\r\nUser-Agent: gandr-turmas\r\n");
    for (k, v) in cabecalhos {
        s.push_str(&format!("{k}: {v}\r\n"));
    }
    if !corpo.is_empty() || metodo == "POST" || metodo == "PUT" {
        s.push_str(&format!("Content-Length: {}\r\n", corpo.len()));
    }
    s.push_str("\r\n");
    c.write_all(s.as_bytes())
        .and_then(|_| c.write_all(corpo))
        .map_err(|e| format!("não consegui enviar o pedido a {endereco}: {e}"))?;
    let mut bruto = Vec::new();
    c.take(MAIOR_CORPO as u64 + MAIOR_CABECALHO as u64)
        .read_to_end(&mut bruto)
        .map_err(|e| format!("a resposta de {endereco} veio incompleta: {e}"))?;
    ler_resposta(&bruto)
}

/// Lê uma resposta HTTP inteira (com corpo de tamanho fixo, em pedaços ou
/// até o fim da conexão). Respostas `1xx` antes da final são puladas.
pub fn ler_resposta(mut bruto: &[u8]) -> Result<Resposta, String> {
    loop {
        let fim = bruto
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or("a resposta não tem o fim dos cabeçalhos")?;
        let cab = String::from_utf8_lossy(&bruto[..fim]).to_string();
        let mut linhas = cab.split("\r\n");
        let primeira = linhas.next().unwrap_or_default();
        let status: u16 = primeira
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| format!("linha de status inválida: {primeira:?}"))?;
        let cabecalhos: Vec<(String, String)> = linhas
            .filter_map(|l| l.split_once(':'))
            .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
            .collect();
        let resto = &bruto[fim + 4..];
        if (100..200).contains(&status) {
            bruto = resto;
            continue;
        }
        let r = Resposta {
            status,
            cabecalhos,
            corpo: Vec::new(),
        };
        let corpo = if r
            .cabecalho("transfer-encoding")
            .is_some_and(|t| t.eq_ignore_ascii_case("chunked"))
        {
            juntar_pedacos(resto)?
        } else if let Some(n) = r
            .cabecalho("content-length")
            .and_then(|v| v.parse::<usize>().ok())
        {
            resto[..n.min(resto.len())].to_vec()
        } else {
            resto.to_vec()
        };
        return Ok(Resposta { corpo, ..r });
    }
}

fn juntar_pedacos(mut b: &[u8]) -> Result<Vec<u8>, String> {
    let mut v = Vec::new();
    loop {
        let fim = b
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or("resposta em pedaços incompleta")?;
        let tam = String::from_utf8_lossy(&b[..fim]);
        let tam = tam.split(';').next().unwrap_or_default().trim();
        let n = usize::from_str_radix(tam, 16).map_err(|_| "tamanho de pedaço inválido")?;
        b = &b[fim + 2..];
        if n == 0 {
            return Ok(v);
        }
        if b.len() < n {
            return Err("resposta em pedaços incompleta".into());
        }
        v.extend_from_slice(&b[..n]);
        b = b.get(n + 2..).unwrap_or_default();
    }
}

fn via_curl(
    metodo: &str,
    url: &str,
    cabecalhos: &[(&str, &str)],
    corpo: &[u8],
    prazo: Duration,
) -> Result<Resposta, String> {
    use std::process::{Command, Stdio};
    let mut args: Vec<String> = vec![
        "-sS".into(),
        "-i".into(),
        "--max-time".into(),
        prazo.as_secs().to_string(),
        "-X".into(),
        metodo.into(),
        "-H".into(),
        "Expect:".into(),
        "-H".into(),
        "User-Agent: gandr-turmas".into(),
    ];
    // o token de acesso não vai na linha de comando (que outros usuários da
    // máquina veem no `ps`): vai num arquivo só do dono, apagado no fim
    let mut segredos = String::new();
    for (k, v) in cabecalhos {
        if k.eq_ignore_ascii_case("authorization") || k.eq_ignore_ascii_case("x-api-key") {
            segredos.push_str(&format!("{k}: {v}\n"));
        } else {
            args.push("-H".into());
            args.push(format!("{k}: {v}"));
        }
    }
    let _segredos = if segredos.is_empty() {
        ApagarAoSair(None)
    } else {
        let caminho = std::env::temp_dir().join(format!(
            "gandr-turmas-{}-{}.cab",
            std::process::id(),
            crate::aleatorio::identificador(12)?
        ));
        gravar_so_do_dono(&caminho, &segredos)
            .map_err(|e| format!("não consegui preparar o pedido: {e}"))?;
        args.push("-H".into());
        args.push(format!("@{}", caminho.display()));
        ApagarAoSair(Some(caminho))
    };
    if !corpo.is_empty() || metodo == "POST" {
        args.push("--data-binary".into());
        args.push("@-".into());
    }
    args.push(url.into());
    let mut filho = Command::new("curl")
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|_| {
            "endereços https:// precisam do programa curl, que não está instalado".to_string()
        })?;
    if let Some(mut entrada) = filho.stdin.take() {
        let _ = entrada.write_all(corpo);
    }
    let saida = filho
        .wait_with_output()
        .map_err(|e| format!("o curl falhou: {e}"))?;
    if !saida.status.success() {
        return Err(format!(
            "o curl não conseguiu falar com {url}: {}",
            String::from_utf8_lossy(&saida.stderr)
                .trim()
                .trim_start_matches("curl: ")
        ));
    }
    ler_resposta(&saida.stdout)
}

/// Apaga o arquivo quando sai de escopo (também nos retornos com erro).
struct ApagarAoSair(Option<std::path::PathBuf>);

impl Drop for ApagarAoSair {
    fn drop(&mut self) {
        if let Some(c) = &self.0 {
            let _ = std::fs::remove_file(c);
        }
    }
}

fn gravar_so_do_dono(caminho: &std::path::Path, texto: &str) -> std::io::Result<()> {
    let mut opcoes = std::fs::OpenOptions::new();
    opcoes.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opcoes.mode(0o600);
    }
    opcoes.open(caminho)?.write_all(texto.as_bytes())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn curl_leva_o_token_sem_por_na_linha_de_comando() {
        if std::process::Command::new("curl")
            .arg("--version")
            .output()
            .is_err()
        {
            return; // sem curl na máquina: nada a testar
        }
        let ouvinte = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = ouvinte.local_addr().unwrap().port();
        let servidor = std::thread::spawn(move || {
            let (mut c, _) = ouvinte.accept().unwrap();
            let p = ler_pedido(&mut c).unwrap();
            let r = Resposta::texto(201, "ok");
            escrever_resposta(&mut c, &r).unwrap();
            p
        });
        let r = via_curl(
            "POST",
            &format!("http://127.0.0.1:{porta}/scores?x=1"),
            &[
                ("Authorization", "Bearer segredo"),
                ("Content-Type", "text/plain"),
            ],
            b"corpo",
            TEMPO_LIMITE,
        )
        .unwrap();
        let p = servidor.join().unwrap();
        assert_eq!(r.status, 201);
        assert_eq!(p.cabecalho("authorization"), Some("Bearer segredo"));
        assert_eq!(p.cabecalho("content-type"), Some("text/plain"));
        assert_eq!(p.corpo, b"corpo");
        assert_eq!(p.consulta, "x=1");
        let sobrou = std::fs::read_dir(std::env::temp_dir())
            .unwrap()
            .flatten()
            .any(|e| {
                let n = e.file_name().to_string_lossy().to_string();
                n.starts_with(&format!("gandr-turmas-{}-", std::process::id()))
                    && n.ends_with(".cab")
            });
        assert!(!sobrou, "o arquivo com o token ficou no disco");
    }

    #[test]
    fn formularios_e_url() {
        assert_eq!(decodificar("a%20b+c%C3%A9"), "a b cé");
        assert_eq!(decodificar("100%"), "100%");
        assert_eq!(codificar("a b/é"), "a%20b%2F%C3%A9");
        let f = formulario(&[("id_token", "x.y.z"), ("state", "a b")]);
        assert_eq!(f, "id_token=x.y.z&state=a%20b");
        assert_eq!(
            ler_formulario(&f),
            vec![
                ("id_token".to_string(), "x.y.z".to_string()),
                ("state".to_string(), "a b".to_string())
            ]
        );
        assert_eq!(escapar("<a href=\"x\">"), "&lt;a href=&quot;x&quot;&gt;");
    }

    #[test]
    fn respostas_em_pedacos_e_com_100() {
        let r = ler_resposta(b"HTTP/1.1 100 Continue\r\n\r\nHTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nGand\r\n1\r\nr\r\n0\r\n\r\n").unwrap();
        assert_eq!((r.status, r.corpo_texto().as_str()), (200, "Gandr"));
        let r = ler_resposta(b"HTTP/1.1 404 Not Found\r\nContent-Length: 3\r\n\r\nabcdef").unwrap();
        assert_eq!((r.status, r.corpo_texto().as_str()), (404, "abc"));
    }
}
