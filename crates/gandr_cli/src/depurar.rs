//! `gandr depurar --texto`: um protocolo de depuração em texto, com comandos
//! em português, para usar direto no terminal, com leitor de tela, ou por uma
//! conexão TCP local (`--porta`).
//!
//! Por baixo é o mesmo depurador do `gandr dap`: cada comando de texto vira um
//! pedido DAP, e as respostas e eventos voltam como frases. Assim pontos de
//! parada, passos, pilha, variáveis e a volta no tempo funcionam igual no
//! editor e aqui.
//!
//! Comandos (um por linha):
//!
//! ```text
//! passo | p              executa a linha e para na próxima (sem entrar em funções)
//! entrar | e             entra na função chamada nesta linha
//! sair | s               termina a função atual e para em quem a chamou
//! continuar | c          roda até o próximo ponto de parada (ou o fim)
//! voltar | v             volta um passo no tempo
//! voltar tudo | vt       volta até o ponto de parada anterior (ou o começo)
//! parar em <linha>       põe um ponto de parada (também: parar <linha>, pp <linha>)
//! tirar <linha>          tira o ponto de parada da linha
//! pontos                 lista os pontos de parada
//! pilha | bt             mostra as funções em andamento
//! variáveis | vars       mostra as variáveis do quadro atual e as globais
//! avaliar <expr> | ? <expr>  calcula uma expressão com as variáveis de agora
//! mudar <nome> = <valor>  muda o valor de uma variável
//! exceções todas|não tratadas|nenhuma  quando parar em erros
//! ajuda                  esta lista
//! fim | q                encerra a depuração
//! ```

use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};

use crate::json::Json;
use crate::lsp::transporte::{escrever_mensagem, ler_mensagem, Lida};

pub const AJUDA: &str = "\
comandos:
  passo (p)              executa a linha e para na próxima, sem entrar em funções
  entrar (e)             entra na função chamada nesta linha
  sair (s)               termina a função atual e para em quem a chamou
  continuar (c)          roda até o próximo ponto de parada ou o fim
  voltar (v)             volta um passo no tempo
  voltar tudo (vt)       volta até o ponto de parada anterior ou o começo
  parar em <linha>       põe um ponto de parada (também: pp <linha>)
  tirar <linha>          tira o ponto de parada da linha
  pontos                 lista os pontos de parada
  pilha (bt)             mostra as funções em andamento
  variáveis (vars)       mostra as variáveis de agora
  avaliar <expr> (? <expr>)  calcula uma expressão com as variáveis de agora
  mudar <nome> = <valor> muda o valor de uma variável
  exceções todas|não tratadas|nenhuma  quando parar em erros
  ajuda                  esta lista
  fim (q)                encerra a depuração";

/// Lê bytes que chegam por um canal (a saída do depurador DAP).
struct LeitorDeCanal {
    rx: Receiver<Vec<u8>>,
    buf: Vec<u8>,
    pos: usize,
}

impl Read for LeitorDeCanal {
    fn read(&mut self, saida: &mut [u8]) -> std::io::Result<usize> {
        while self.pos >= self.buf.len() {
            match self.rx.recv() {
                Ok(b) => {
                    self.buf = b;
                    self.pos = 0;
                }
                Err(_) => return Ok(0),
            }
        }
        let n = saida.len().min(self.buf.len() - self.pos);
        saida[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
        self.pos += n;
        Ok(n)
    }
}

/// Escreve bytes num canal (a entrada do depurador DAP).
struct EscritorDeCanal(Sender<Vec<u8>>);

impl Write for EscritorDeCanal {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        let _ = self.0.send(b.to_vec());
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Opções da sessão.
#[derive(Debug, Default, Clone)]
pub struct OpcoesDepurar {
    /// O que o programa lê com `leia` (uma linha por leitura).
    pub entrada: String,
    pub argumentos: Vec<String>,
}

/// Uma sessão de depuração em texto, conversando com o depurador DAP.
struct Sessao<'a> {
    pedidos: EscritorDeCanal,
    respostas: BufReader<LeitorDeCanal>,
    saida: &'a mut dyn Write,
    seq: i64,
    caminho: PathBuf,
    linhas_do_arquivo: Vec<String>,
    pontos: BTreeSet<i64>,
    parado: bool,
    terminou: bool,
    /// Respostas que chegaram enquanto outro pedido esperava a dele.
    pendentes: std::collections::HashMap<i64, Json>,
}

impl Sessao<'_> {
    fn dizer(&mut self, texto: &str) {
        let _ = writeln!(self.saida, "{texto}");
        let _ = self.saida.flush();
    }

    fn receber(&mut self) -> Option<Json> {
        match ler_mensagem(&mut self.respostas) {
            Lida::Mensagem(j) => Some(j),
            _ => None,
        }
    }

    /// Mostra um evento; marca paradas e o fim.
    fn evento(&mut self, j: &Json) {
        let nome = j.obter("event").and_then(Json::texto).unwrap_or("");
        let corpo = j.obter("body").cloned().unwrap_or_else(Json::objeto);
        match nome {
            "output" => {
                let cat = corpo.obter("category").and_then(Json::texto).unwrap_or("");
                let t = corpo.obter("output").and_then(Json::texto).unwrap_or("");
                let prefixo = if cat == "stderr" {
                    "erro: "
                } else {
                    "saída: "
                };
                if cat == "stderr" && t.contains('\n') && t.trim_end().lines().count() > 1 {
                    // mensagens de erro inteiras, como no terminal
                    let t = t.trim_end().to_string();
                    self.dizer(&t);
                } else {
                    for l in t.lines() {
                        let s = format!("{prefixo}{l}");
                        self.dizer(&s);
                    }
                }
            }
            "stopped" => {
                self.parado = true;
                let razao = corpo.obter("reason").and_then(Json::texto).unwrap_or("");
                let texto = corpo
                    .obter("text")
                    .and_then(Json::texto)
                    .map(str::to_string);
                let descricao = corpo
                    .obter("description")
                    .and_then(Json::texto)
                    .unwrap_or("");
                self.mostrar_parada(razao, texto);
                if descricao.contains("no passado") || descricao.contains("presente") {
                    let d = descricao.to_string();
                    self.dizer(&format!("  ({d})"));
                }
            }
            "terminated" => {
                if !self.terminou {
                    self.terminou = true;
                    self.parado = false;
                    self.dizer("o programa terminou");
                }
            }
            "exited" => {
                let c = corpo.obter("exitCode").and_then(Json::inteiro).unwrap_or(0);
                if c != 0 {
                    let s = format!("(código de saída {c})");
                    self.dizer(&s);
                }
            }
            _ => {}
        }
    }

    /// Manda um pedido e espera a resposta, mostrando os eventos no caminho.
    fn pedir(&mut self, comando: &str, args: Json) -> Result<Json, String> {
        self.seq += 1;
        let seq = self.seq;
        let p = Json::objeto()
            .com("seq", seq)
            .com("type", "request")
            .com("command", comando)
            .com("arguments", args);
        escrever_mensagem(&mut self.pedidos, &p);
        let j = loop {
            if let Some(j) = self.pendentes.remove(&seq) {
                break j;
            }
            let Some(j) = self.receber() else {
                return Err("o depurador parou de responder".into());
            };
            match j.obter("type").and_then(Json::texto) {
                Some("event") => self.evento(&j),
                Some("response") => {
                    let r = j.obter("request_seq").and_then(Json::inteiro).unwrap_or(0);
                    if r == seq {
                        break j;
                    }
                    self.pendentes.insert(r, j);
                }
                _ => {}
            }
        };
        if j.obter("success").and_then(Json::logico) == Some(true) {
            return Ok(j.obter("body").cloned().unwrap_or_else(Json::objeto));
        }
        Err(j
            .obter("message")
            .and_then(Json::texto)
            .unwrap_or("pedido recusado")
            .to_string())
    }

    /// Depois de mandar o programa andar, espera ele parar ou terminar.
    fn esperar_parada(&mut self) {
        while !self.parado && !self.terminou {
            let Some(j) = self.receber() else {
                self.terminou = true;
                return;
            };
            if j.obter("type").and_then(Json::texto) == Some("event") {
                self.evento(&j);
            }
        }
    }

    fn quadros(&mut self) -> Vec<Json> {
        self.pedir(
            "stackTrace",
            Json::objeto().com("threadId", 1).com("startFrame", 0),
        )
        .ok()
        .and_then(|b| {
            b.obter("stackFrames")
                .and_then(Json::lista)
                .map(<[Json]>::to_vec)
        })
        .unwrap_or_default()
    }

    fn texto_da_linha(&self, quadro: &Json, linha: i64) -> Option<String> {
        let caminho = quadro
            .obter("source")
            .and_then(|s| s.obter("path"))
            .and_then(Json::texto)?;
        if Path::new(caminho) != self.caminho {
            return std::fs::read_to_string(caminho)
                .ok()?
                .lines()
                .nth((linha - 1).max(0) as usize)
                .map(|l| l.trim().to_string());
        }
        self.linhas_do_arquivo
            .get((linha - 1).max(0) as usize)
            .map(|l| l.trim().to_string())
    }

    fn mostrar_parada(&mut self, razao: &str, texto: Option<String>) {
        let q = self.quadros();
        let Some(topo) = q.first() else {
            self.dizer("parado");
            return;
        };
        let linha = topo.obter("line").and_then(Json::inteiro).unwrap_or(0);
        let funcao = topo
            .obter("name")
            .and_then(Json::texto)
            .unwrap_or("")
            .to_string();
        let motivo = match razao {
            "entry" => "antes de começar".to_string(),
            "breakpoint" => "no ponto de parada".to_string(),
            "step" => "depois do passo".to_string(),
            "exception" => format!(
                "por causa de um erro: {}",
                texto.clone().unwrap_or_default()
            ),
            "pause" => "a pedido (pausar)".to_string(),
            outro => outro.to_string(),
        };
        let onde = if q.len() > 1 {
            format!(" em {funcao}")
        } else {
            String::new()
        };
        let codigo = self
            .texto_da_linha(topo, linha)
            .map(|t| format!(": {t}"))
            .unwrap_or_default();
        let s = format!("parado na linha {linha}{onde}, {motivo}{codigo}");
        self.dizer(&s);
    }

    fn mandar_pontos(&mut self) {
        let lista: Vec<Json> = self
            .pontos
            .iter()
            .map(|l| Json::objeto().com("line", *l))
            .collect();
        let args = Json::objeto()
            .com(
                "source",
                Json::objeto().com("path", self.caminho.to_string_lossy().to_string()),
            )
            .com("breakpoints", Json::Lista(lista));
        match self.pedir("setBreakpoints", args) {
            Ok(b) => {
                let mut novos = BTreeSet::new();
                for (pedido, bp) in self
                    .pontos
                    .clone()
                    .iter()
                    .zip(b.obter("breakpoints").and_then(Json::lista).unwrap_or(&[]))
                {
                    let l = bp.obter("line").and_then(Json::inteiro).unwrap_or(*pedido);
                    if bp.obter("verified").and_then(Json::logico) == Some(false) {
                        let s = format!("a linha {pedido} não tem instrução; ponto ignorado");
                        self.dizer(&s);
                        continue;
                    }
                    if l != *pedido {
                        let s = format!(
                            "a linha {pedido} não tem instrução; o ponto foi para a linha {l}"
                        );
                        self.dizer(&s);
                    }
                    novos.insert(l);
                }
                self.pontos = novos;
            }
            Err(m) => self.dizer(&format!("erro: {m}")),
        }
    }

    fn andar(&mut self, comando: &str) {
        if self.terminou {
            self.dizer("o programa já terminou; use fim para sair");
            return;
        }
        self.parado = false;
        match self.pedir(comando, Json::objeto().com("threadId", 1)) {
            Ok(_) => self.esperar_parada(),
            Err(m) => self.dizer(&format!("não deu: {m}")),
        }
    }

    fn variaveis(&mut self, referencia: i64) -> Vec<Json> {
        self.pedir(
            "variables",
            Json::objeto().com("variablesReference", referencia),
        )
        .ok()
        .and_then(|b| {
            b.obter("variables")
                .and_then(Json::lista)
                .map(<[Json]>::to_vec)
        })
        .unwrap_or_default()
    }

    fn escopos(&mut self) -> Vec<(String, i64)> {
        let q = self.quadros();
        let Some(id) = q
            .first()
            .and_then(|f| f.obter("id"))
            .and_then(Json::inteiro)
        else {
            return Vec::new();
        };
        self.pedir("scopes", Json::objeto().com("frameId", id))
            .ok()
            .and_then(|b| {
                b.obter("scopes")
                    .and_then(Json::lista)
                    .map(<[Json]>::to_vec)
            })
            .unwrap_or_default()
            .iter()
            .map(|e| {
                (
                    e.obter("name")
                        .and_then(Json::texto)
                        .unwrap_or("")
                        .to_string(),
                    e.obter("variablesReference")
                        .and_then(Json::inteiro)
                        .unwrap_or(0),
                )
            })
            .collect()
    }

    fn mostrar_variaveis(&mut self) {
        let mut algo = false;
        for (nome, r) in self.escopos() {
            let vs = self.variaveis(r);
            if vs.is_empty() {
                continue;
            }
            algo = true;
            self.dizer(&format!("{nome}:"));
            for v in vs {
                let n = v.obter("name").and_then(Json::texto).unwrap_or("");
                let valor = v.obter("value").and_then(Json::texto).unwrap_or("");
                let tipo = v.obter("type").and_then(Json::texto).unwrap_or("");
                let s = if tipo.is_empty() {
                    format!("  {n} = {valor}")
                } else {
                    format!("  {n} = {valor} ({tipo})")
                };
                self.dizer(&s);
            }
        }
        if !algo {
            self.dizer("nenhuma variável ainda");
        }
    }

    fn mudar(&mut self, resto: &str) {
        let Some((nome, valor)) = resto.split_once('=') else {
            self.dizer("use: mudar <nome> = <valor>");
            return;
        };
        let (nome, valor) = (nome.trim(), valor.trim());
        for (_, r) in self.escopos() {
            let tem = self
                .variaveis(r)
                .iter()
                .any(|v| v.obter("name").and_then(Json::texto) == Some(nome));
            if !tem {
                continue;
            }
            let args = Json::objeto()
                .com("variablesReference", r)
                .com("name", nome)
                .com("value", valor);
            match self.pedir("setVariable", args) {
                Ok(b) => {
                    let v = b.obter("value").and_then(Json::texto).unwrap_or(valor);
                    self.dizer(&format!("{nome} agora vale {v}"));
                }
                Err(m) => self.dizer(&format!("não deu: {m}")),
            }
            return;
        }
        self.dizer(&format!("não há variável `{nome}` aqui"));
    }

    fn excecoes(&mut self, resto: &str) {
        let filtros: Vec<Json> = match gandr_diagnosticos::sem_acentos(resto).as_str() {
            "todas" => vec!["todas".into()],
            "nao tratadas" | "naotratadas" => vec!["naoTratadas".into()],
            "nenhuma" => vec![],
            _ => {
                self.dizer("use: exceções todas, exceções não tratadas ou exceções nenhuma");
                return;
            }
        };
        match self.pedir(
            "setExceptionBreakpoints",
            Json::objeto().com("filters", Json::Lista(filtros)),
        ) {
            Ok(_) => self.dizer("ok"),
            Err(m) => self.dizer(&format!("não deu: {m}")),
        }
    }

    /// Atende um comando. Devolve `false` para encerrar.
    fn comando(&mut self, linha: &str) -> bool {
        let linha = linha.trim();
        let (cmd, resto) = match linha.split_once(char::is_whitespace) {
            Some((c, r)) => (c, r.trim()),
            None => (linha, ""),
        };
        let cmd = gandr_diagnosticos::sem_acentos(cmd).to_lowercase();
        match (cmd.as_str(), resto) {
            ("", _) => {}
            ("fim" | "q" | "encerrar", _) => return false,
            ("ajuda" | "h" | "?", "") => self.dizer(AJUDA),
            ("passo" | "p" | "proximo", _) => self.andar("next"),
            ("entrar" | "e", _) => self.andar("stepIn"),
            ("sair" | "s", _) => self.andar("stepOut"),
            ("continuar" | "c", _) => self.andar("continue"),
            ("voltar" | "v", "") => self.andar("stepBack"),
            ("voltar", "tudo") | ("vt", _) => self.andar("reverseContinue"),
            ("parar" | "pp", r) => {
                let r = r.strip_prefix("em").map(str::trim).unwrap_or(r);
                match r.parse::<i64>() {
                    Ok(l) if l > 0 => {
                        self.pontos.insert(l);
                        self.mandar_pontos();
                        if self.pontos.contains(&l) {
                            self.dizer(&format!("ponto de parada na linha {l}"));
                        }
                    }
                    _ => self.dizer("use: parar em <número da linha>"),
                }
            }
            ("tirar", r) => match r.parse::<i64>() {
                Ok(l) if self.pontos.remove(&l) => {
                    self.mandar_pontos();
                    self.dizer(&format!("ponto da linha {l} tirado"));
                }
                _ => self.dizer("não há ponto de parada nessa linha"),
            },
            ("pontos", _) => {
                if self.pontos.is_empty() {
                    self.dizer("nenhum ponto de parada");
                } else {
                    let l: Vec<String> = self.pontos.iter().map(|l| l.to_string()).collect();
                    self.dizer(&format!("pontos de parada nas linhas {}", l.join(", ")));
                }
            }
            ("pilha" | "bt", _) => {
                let q = self.quadros();
                if q.is_empty() {
                    self.dizer("nada em andamento");
                }
                for (i, f) in q.iter().enumerate() {
                    let nome = f.obter("name").and_then(Json::texto).unwrap_or("");
                    let l = f.obter("line").and_then(Json::inteiro).unwrap_or(0);
                    self.dizer(&format!("#{i} {nome}, linha {l}"));
                }
            }
            ("variaveis" | "vars", _) => self.mostrar_variaveis(),
            ("avaliar" | "?", e) if !e.is_empty() => {
                let id = self
                    .quadros()
                    .first()
                    .and_then(|f| f.obter("id"))
                    .and_then(Json::inteiro)
                    .unwrap_or(0);
                let args = Json::objeto()
                    .com("expression", e)
                    .com("frameId", id)
                    .com("context", "repl");
                match self.pedir("evaluate", args) {
                    Ok(b) => {
                        let r = b.obter("result").and_then(Json::texto).unwrap_or("");
                        self.dizer(&format!("{e} = {r}"));
                    }
                    Err(m) => self.dizer(&format!("não deu: {m}")),
                }
            }
            ("mudar", r) => self.mudar(r),
            ("excecoes" | "excecao", r) => self.excecoes(r),
            _ => self.dizer(&format!(
                "comando desconhecido: {linha}; digite ajuda para ver os comandos"
            )),
        }
        true
    }
}

/// Roda uma sessão de depuração em texto do arquivo `programa`: lê comandos
/// de `comandos` e escreve as respostas em `saida`. Devolve o código de saída.
pub fn depurar_texto(
    programa: &Path,
    opcoes: &OpcoesDepurar,
    comandos: &mut dyn BufRead,
    saida: &mut dyn Write,
    prompt: bool,
) -> i32 {
    let (tx_pedidos, rx_pedidos) = mpsc::channel::<Vec<u8>>();
    let (tx_respostas, rx_respostas) = mpsc::channel::<Vec<u8>>();
    let servidor = std::thread::spawn(move || {
        crate::dap::servir(
            Box::new(LeitorDeCanal {
                rx: rx_pedidos,
                buf: Vec::new(),
                pos: 0,
            }),
            Box::new(EscritorDeCanal(tx_respostas)),
        )
    });
    let caminho = gandr_pacotes::caminho_real(programa).unwrap_or_else(|_| programa.to_path_buf());
    let linhas_do_arquivo = std::fs::read_to_string(&caminho)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
    let mut s = Sessao {
        pedidos: EscritorDeCanal(tx_pedidos),
        respostas: BufReader::new(LeitorDeCanal {
            rx: rx_respostas,
            buf: Vec::new(),
            pos: 0,
        }),
        saida,
        seq: 0,
        caminho: caminho.clone(),
        linhas_do_arquivo,
        pontos: BTreeSet::new(),
        parado: false,
        terminou: false,
        pendentes: Default::default(),
    };
    let codigo = sessao(&mut s, &caminho, opcoes, comandos, prompt);
    drop(s);
    let _ = servidor.join();
    codigo
}

fn sessao(
    s: &mut Sessao,
    caminho: &Path,
    opcoes: &OpcoesDepurar,
    comandos: &mut dyn BufRead,
    prompt: bool,
) -> i32 {
    if let Err(m) = s.pedir(
        "initialize",
        Json::objeto()
            .com("adapterID", "gandr")
            .com("linesStartAt1", true)
            .com("columnsStartAt1", true),
    ) {
        s.dizer(&format!("erro: {m}"));
        return 1;
    }
    let args = Json::objeto()
        .com("program", caminho.to_string_lossy().to_string())
        .com("stopOnEntry", true)
        .com("entrada", opcoes.entrada.as_str())
        .com(
            "args",
            Json::Lista(
                opcoes
                    .argumentos
                    .iter()
                    .map(|a| a.as_str().into())
                    .collect(),
            ),
        );
    if let Err(m) = s.pedir("launch", args) {
        s.dizer(&format!("erro: {m}"));
        let _ = s.pedir("disconnect", Json::objeto());
        return 1;
    }
    s.dizer("depurando; digite ajuda para ver os comandos");
    let _ = s.pedir("configurationDone", Json::objeto());
    s.esperar_parada();
    loop {
        if prompt {
            let _ = write!(s.saida, "(depurar) ");
            let _ = s.saida.flush();
        }
        let mut l = String::new();
        match comandos.read_line(&mut l) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
        if !s.comando(&l) {
            break;
        }
    }
    let _ = s.pedir("disconnect", Json::objeto());
    0
}

/// Serve uma sessão por TCP em 127.0.0.1:`porta` (uma conexão).
pub fn depurar_tcp(programa: &Path, opcoes: &OpcoesDepurar, porta: u16) -> i32 {
    let ouvinte = match std::net::TcpListener::bind(("127.0.0.1", porta)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("erro: não consegui abrir a porta {porta}: {e}");
            return 1;
        }
    };
    let porta_real = ouvinte.local_addr().map(|a| a.port()).unwrap_or(porta);
    eprintln!(
        "esperando conexão em 127.0.0.1:{porta_real} (por exemplo: nc 127.0.0.1 {porta_real})"
    );
    let (conexao, _) = match ouvinte.accept() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("erro: a conexão falhou: {e}");
            return 1;
        }
    };
    let Ok(leitura) = conexao.try_clone() else {
        return 1;
    };
    let mut leitor = BufReader::new(leitura);
    let mut escrita = conexao;
    depurar_texto(programa, opcoes, &mut leitor, &mut escrita, true)
}
