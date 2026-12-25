//! A ajuda da IA no app: guarda a chave no cofre do sistema e envia o pedido
//! que o núcleo monta (`gandr_cli::ia`). A página nunca vê a chave: ela só
//! recebe os últimos quatro caracteres, para mostrar qual está guardada.
//!
//! O modo prova desliga tudo isto. Ele liga quando a página abre um exercício
//! com `modo_prova = true`, quando o app começa com `--prova` ou com
//! `GANDR_PROVA=1` (para a turma inteira, num laboratório), e não desliga mais
//! até o app fechar. Com ele ligado, [`enviar`], o único caminho para a rede,
//! recusa antes de abrir qualquer conexão; cada vez que liga, uma linha vai
//! para o `prova.log` da pasta de dados do app.

use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use gandr_cli::ia::{self, ErroDaIa, Pedido, Protocolo, Requisicao};

use crate::chatgpt::ChatGpt;
use crate::claude_code;
use gandr_cli::json::Json;

/// Nome do serviço no cofre do sistema.
pub const SERVICO: &str = "gandr-ide";

/// Cabeçalho do registro do modo prova.
pub const CABECALHO_DO_REGISTRO: &str = "horario\tevento\texercicio\n";

/// O modo prova do app.
pub struct Prova {
    ativa: AtomicBool,
    registro: Option<PathBuf>,
}

impl Prova {
    pub fn nova(ativa: bool, registro: Option<PathBuf>) -> Prova {
        Prova {
            ativa: AtomicBool::new(ativa),
            registro,
        }
    }

    /// Liga pelo começo do app: `--prova` na linha de comando ou `GANDR_PROVA=1`.
    pub fn pela_linha<I: IntoIterator<Item = String>>(
        args: I,
        ambiente: Option<String>,
        registro: Option<PathBuf>,
    ) -> Prova {
        let pela_linha = args.into_iter().any(|a| a == "--prova");
        let pelo_ambiente = matches!(ambiente.as_deref(), Some("1" | "sim" | "true"));
        let p = Prova::nova(false, registro);
        if pela_linha || pelo_ambiente {
            p.ligar("(app aberto no modo prova)");
        }
        p
    }

    pub fn ativa(&self) -> bool {
        self.ativa.load(Ordering::SeqCst)
    }

    /// Liga o modo prova (não há como desligar) e registra no `prova.log`.
    pub fn ligar(&self, exercicio: &str) {
        self.ativa.store(true, Ordering::SeqCst);
        let Some(caminho) = &self.registro else {
            return;
        };
        if let Some(pasta) = caminho.parent() {
            let _ = std::fs::create_dir_all(pasta);
        }
        let novo = !caminho.exists();
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(caminho) {
            if novo {
                let _ = f.write_all(CABECALHO_DO_REGISTRO.as_bytes());
            }
            let limpo = exercicio.replace(['\t', '\n', '\r'], " ");
            let _ = writeln!(
                f,
                "{}\tia desligada (modo prova)\t{}",
                gandr_cli::prova::horario_utc(gandr_cli::prova::agora()),
                limpo
            );
        }
    }
}

/// Onde as chaves ficam.
pub trait Cofre: Send + Sync {
    fn ler(&self, provedor: &str) -> Result<Option<String>, String>;
    fn gravar(&self, provedor: &str, chave: &str) -> Result<(), String>;
    fn apagar(&self, provedor: &str) -> Result<(), String>;
}

/// O cofre do sistema operacional.
pub struct CofreDoSistema;

impl Cofre for CofreDoSistema {
    fn ler(&self, provedor: &str) -> Result<Option<String>, String> {
        let e = keyring::Entry::new(SERVICO, provedor).map_err(|e| e.to_string())?;
        match e.get_password() {
            Ok(c) => Ok(Some(c)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e.to_string()),
        }
    }

    fn gravar(&self, provedor: &str, chave: &str) -> Result<(), String> {
        keyring::Entry::new(SERVICO, provedor)
            .and_then(|e| e.set_password(chave))
            .map_err(|e| e.to_string())
    }

    fn apagar(&self, provedor: &str) -> Result<(), String> {
        let e = keyring::Entry::new(SERVICO, provedor).map_err(|e| e.to_string())?;
        match e.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}

/// Um cofre em memória, para os testes.
#[derive(Default)]
pub struct CofreEmMemoria(Mutex<HashMap<String, String>>);

impl Cofre for CofreEmMemoria {
    fn ler(&self, provedor: &str) -> Result<Option<String>, String> {
        Ok(self.0.lock().unwrap().get(provedor).cloned())
    }
    fn gravar(&self, provedor: &str, chave: &str) -> Result<(), String> {
        self.0
            .lock()
            .unwrap()
            .insert(provedor.to_string(), chave.to_string());
        Ok(())
    }
    fn apagar(&self, provedor: &str) -> Result<(), String> {
        self.0.lock().unwrap().remove(provedor);
        Ok(())
    }
}

/// O estado da IA no app.
pub struct Ia {
    pub prova: Prova,
    pub cofre: Box<dyn Cofre>,
    pub chatgpt: ChatGpt,
}

pub(crate) fn erro(codigo: &'static str, mensagem: impl Into<String>) -> ErroDaIa {
    ErroDaIa {
        codigo,
        mensagem: mensagem.into(),
    }
}

pub(crate) fn recusa_da_prova() -> ErroDaIa {
    erro("modo_prova", "A IA fica desligada no modo prova.")
}

/// Os últimos quatro caracteres da chave (o que a tela mostra).
pub fn final_da_chave(chave: &str) -> String {
    let c: Vec<char> = chave.chars().collect();
    c[c.len().saturating_sub(4)..].iter().collect()
}

/// Confere a chave antes de gravar: sem espaços no meio e de tamanho razoável.
pub fn chave_valida(chave: &str) -> Result<String, String> {
    let c = chave.trim();
    if c.is_empty() {
        return Err("Cole a chave.".into());
    }
    if c.chars().any(char::is_whitespace) || c.len() > 512 || !c.is_ascii() {
        return Err("A chave não pode ter espaços nem acentos.".into());
    }
    Ok(c.to_string())
}

/// O único caminho do app para a rede. Com o modo prova ligado, recusa antes
/// de abrir qualquer conexão.
pub async fn enviar(
    prova: &Prova,
    r: &Requisicao,
    chave: Option<&str>,
    provedor: &str,
    endereco: &str,
) -> Result<(u16, String), ErroDaIa> {
    if prova.ativa() {
        return Err(recusa_da_prova());
    }
    let mut construtor = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(if r.local { 300 } else { 120 }))
        .user_agent(concat!("gandr-ide/", env!("CARGO_PKG_VERSION")));
    if r.local {
        // o serviço está neste computador: nada de proxy no caminho
        construtor = construtor.no_proxy();
    }
    let cliente = construtor
        .build()
        .map_err(|e| erro("desconectado", e.to_string()))?;
    let mut pedido = match r.metodo {
        "GET" => cliente.get(&r.url),
        _ => cliente.post(&r.url).body(r.corpo.clone()),
    };
    for (k, v) in &r.cabecalhos {
        pedido = pedido.header(k.as_str(), v.as_str());
    }
    if let (Some(cabecalho), Some(chave)) = (r.chave_cabecalho, chave) {
        pedido = pedido.header(cabecalho, format!("{}{chave}", r.chave_prefixo));
    }
    let resposta = pedido
        .send()
        .await
        .map_err(|e| ia::sem_conexao(provedor, endereco, e.is_timeout()))?;
    let status = resposta.status().as_u16();
    let corpo = resposta
        .text()
        .await
        .map_err(|e| ia::sem_conexao(provedor, endereco, e.is_timeout()))?;
    Ok((status, corpo))
}

/// A chave do provedor, ou o erro de quando ela falta.
fn chave_para(
    cofre: &dyn Cofre,
    provedor: &str,
    r: &Requisicao,
) -> Result<Option<String>, ErroDaIa> {
    if r.chave_cabecalho.is_none() {
        return Ok(None);
    }
    let guardada = cofre.ler(provedor).map_err(|e| {
        erro(
            "cofre",
            format!("Não foi possível ler o cofre do sistema: {e}"),
        )
    })?;
    let precisa = ia::provedor(provedor).is_some_and(|p| p.chave);
    match guardada {
        None if precisa => {
            let nome = ia::provedor(provedor).map(|p| p.nome).unwrap_or(provedor);
            Err(erro(
                "sem_chave",
                format!("Guarde a chave do {nome} em Preferências, na parte Ajuda da IA."),
            ))
        }
        c => Ok(c),
    }
}

/// Pede a explicação. Responde `{"texto"}` ou `{"erro": {"codigo", "mensagem"}}`.
pub async fn pedir(prova: &Prova, cofre: &dyn Cofre, chatgpt: &ChatGpt, pedido: &str) -> String {
    match pedir_em(prova, cofre, chatgpt, pedido).await {
        Ok(texto) => Json::objeto().com("texto", texto).escrever(),
        Err(e) => e.json().escrever(),
    }
}

/// O acesso que vai no lugar da chave: a do cofre, o token da conta do
/// ChatGPT ou nada.
async fn credencial(
    prova: &Prova,
    cofre: &dyn Cofre,
    chatgpt: &ChatGpt,
    provedor: &str,
    r: &Requisicao,
) -> Result<Option<String>, ErroDaIa> {
    if ia::provedor(provedor).is_some_and(|p| p.protocolo == Protocolo::ChatGpt) {
        return chatgpt.acesso(prova, cofre).await.map(Some);
    }
    chave_para(cofre, provedor, r)
}

/// Uma volta do pedido: o corpo e o status da resposta.
async fn uma_volta(
    prova: &Prova,
    cofre: &dyn Cofre,
    chatgpt: &ChatGpt,
    p: &Pedido,
) -> Result<(u16, String), ErroDaIa> {
    if ia::provedor(&p.provedor).is_some_and(|x| x.protocolo == Protocolo::ClaudeCode) {
        return claude_code::pedir(prova, p).await.map(|saida| (200, saida));
    }
    let r = ia::requisicao(p)?;
    let chave = credencial(prova, cofre, chatgpt, &p.provedor, &r).await?;
    enviar(prova, &r, chave.as_deref(), &p.provedor, &p.endereco).await
}

async fn pedir_em(
    prova: &Prova,
    cofre: &dyn Cofre,
    chatgpt: &ChatGpt,
    pedido: &str,
) -> Result<String, ErroDaIa> {
    if prova.ativa() {
        return Err(recusa_da_prova());
    }
    let mut p = Pedido::ler(pedido)?;
    let (status, corpo) = uma_volta(prova, cofre, chatgpt, &p).await?;
    let resposta = ia::ler_resposta(&p.provedor, status, &corpo, p.nivel, false)?;
    if !resposta.insistir {
        return Ok(resposta.texto);
    }
    // veio em outra língua: uma segunda vez, pedindo português
    p.insistir = true;
    let (status, corpo) = uma_volta(prova, cofre, chatgpt, &p).await?;
    Ok(ia::ler_resposta(&p.provedor, status, &corpo, p.nivel, true)?.texto)
}

/// A lista de modelos do provedor: `{"modelos", "sugerido"}` ou `{"erro"}`.
pub async fn modelos(
    prova: &Prova,
    cofre: &dyn Cofre,
    chatgpt: &ChatGpt,
    provedor: &str,
    endereco: &str,
) -> String {
    if prova.ativa() {
        return recusa_da_prova().json().escrever();
    }
    if ia::provedor(provedor).is_some_and(|p| p.protocolo == Protocolo::ClaudeCode) {
        return ia::modelos_do_claude_code_json();
    }
    let r = match ia::requisicao_modelos(provedor, endereco) {
        Ok(r) => r,
        Err(e) => return e.json().escrever(),
    };
    let chave = match credencial(prova, cofre, chatgpt, provedor, &r).await {
        Ok(c) => c,
        Err(e) => return e.json().escrever(),
    };
    match enviar(prova, &r, chave.as_deref(), provedor, endereco).await {
        Ok((status, corpo)) => ia::modelos_json(provedor, &corpo, f64::from(status)),
        Err(e) => e.json().escrever(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;
    use std::sync::atomic::AtomicUsize;
    use std::sync::Arc;

    /// Um servidor falso no formato da OpenAI que conta as conexões.
    fn servidor_falso(resposta: &'static str) -> (String, Arc<AtomicUsize>) {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = format!(
            "http://127.0.0.1:{}/v1",
            ouvinte.local_addr().unwrap().port()
        );
        let contagem = Arc::new(AtomicUsize::new(0));
        let c = contagem.clone();
        std::thread::spawn(move || {
            for conexao in ouvinte.incoming() {
                let Ok(mut s) = conexao else { break };
                c.fetch_add(1, Ordering::SeqCst);
                let mut lido = Vec::new();
                let mut buf = [0u8; 8192];
                // lê o cabeçalho e o corpo (content-length)
                loop {
                    let n = s.read(&mut buf).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    lido.extend_from_slice(&buf[..n]);
                    let texto = String::from_utf8_lossy(&lido).to_string();
                    if let Some(fim) = texto.find("\r\n\r\n") {
                        let tamanho = texto
                            .lines()
                            .find_map(|l| {
                                l.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .map(|v| v.trim().parse::<usize>().unwrap_or(0))
                            })
                            .unwrap_or(0);
                        if lido.len() >= fim + 4 + tamanho {
                            break;
                        }
                    }
                }
                let _ = write!(
                    s,
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
                    resposta.len(),
                    resposta
                );
            }
        });
        (endereco, contagem)
    }

    fn pedido(endereco: &str) -> String {
        Json::objeto()
            .com("tipo", "erro")
            .com("nivel", "medio")
            .com("provedor", "compativel")
            .com("endereco", endereco)
            .com("modelo", "modelo-local")
            .com("codigo", "escreva(y);\n")
            .com(
                "erro",
                Json::objeto()
                    .com("codigo", "E2001")
                    .com("mensagem", "nome `y` não declarado")
                    .com("linha", 1),
            )
            .escrever()
    }

    fn sem_conta() -> ChatGpt {
        ChatGpt::novo(
            "http://127.0.0.1:9",
            "http://127.0.0.1:9/v1",
            Box::new(|_| Err("sem navegador nos testes".into())),
        )
    }

    const RESPOSTA: &str = r#"{"choices":[{"message":{"content":"A variável y não foi declarada antes da linha 1. Declare com var antes de usar."}}]}"#;

    #[test]
    fn com_modo_prova_nenhuma_conexao_sai_do_app() {
        let (endereco, conexoes) = servidor_falso(RESPOSTA);
        let cofre = CofreEmMemoria::default();
        let prova = Prova::nova(false, None);
        prova.ligar("exercicio-1");
        let r =
            tauri::async_runtime::block_on(pedir(&prova, &cofre, &sem_conta(), &pedido(&endereco)));
        assert!(r.contains("\"modo_prova\""), "{r}");
        let m = tauri::async_runtime::block_on(modelos(
            &prova,
            &cofre,
            &sem_conta(),
            "compativel",
            &endereco,
        ));
        assert!(m.contains("\"modo_prova\""), "{m}");
        // nem as contas dos planos: o ChatGPT e o Claude Code
        for provedor in ["chatgpt", "claude-plano"] {
            let p = pedido(&endereco).replace("compativel", provedor);
            let r = tauri::async_runtime::block_on(pedir(&prova, &cofre, &sem_conta(), &p));
            assert!(r.contains("\"modo_prova\""), "{r}");
            let m =
                tauri::async_runtime::block_on(modelos(&prova, &cofre, &sem_conta(), provedor, ""));
            assert!(m.contains("\"modo_prova\""), "{m}");
        }
        let e = tauri::async_runtime::block_on(claude_code::estado(&prova));
        assert!(e.contains("\"modo_prova\""), "{e}");
        // nem o caminho direto para a rede abre conexão
        let req = ia::requisicao_modelos("compativel", &endereco).unwrap();
        let e = tauri::async_runtime::block_on(enviar(&prova, &req, None, "compativel", &endereco));
        assert_eq!(e.unwrap_err().codigo, "modo_prova");
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(conexoes.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn sem_modo_prova_o_pedido_vai_e_volta() {
        let (endereco, conexoes) = servidor_falso(RESPOSTA);
        let cofre = CofreEmMemoria::default();
        let prova = Prova::nova(false, None);
        let r =
            tauri::async_runtime::block_on(pedir(&prova, &cofre, &sem_conta(), &pedido(&endereco)));
        let j = Json::ler(&r).unwrap();
        assert!(
            j.obter("texto")
                .and_then(Json::texto)
                .unwrap()
                .starts_with("A variável y"),
            "{r}"
        );
        assert_eq!(conexoes.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn modo_prova_pela_linha_e_pelo_ambiente_com_registro() {
        let pasta = std::env::temp_dir().join(format!("gandr-prova-{}", std::process::id()));
        let registro = pasta.join("prova.log");
        let _ = std::fs::remove_file(&registro);
        let p = Prova::pela_linha(
            ["gandr-ide".to_string(), "--prova".to_string()],
            None,
            Some(registro.clone()),
        );
        assert!(p.ativa());
        p.ligar("soma\tde vetores");
        let log = std::fs::read_to_string(&registro).unwrap();
        assert!(log.starts_with(CABECALHO_DO_REGISTRO));
        assert_eq!(log.lines().count(), 3);
        assert!(log.contains("\tia desligada (modo prova)\tsoma de vetores"));
        assert!(Prova::pela_linha(Vec::<String>::new(), Some("1".into()), None).ativa());
        assert!(!Prova::pela_linha(Vec::<String>::new(), Some("0".into()), None).ativa());
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn falta_de_chave_e_chave_guardada() {
        let cofre = CofreEmMemoria::default();
        let prova = Prova::nova(false, None);
        let p = pedido("").replace("compativel", "anthropic");
        let r = tauri::async_runtime::block_on(pedir(&prova, &cofre, &sem_conta(), &p));
        assert!(r.contains("\"sem_chave\"") && r.contains("Claude"), "{r}");
        cofre.gravar("anthropic", "sk-ant-123456abcd").unwrap();
        assert_eq!(
            final_da_chave(&cofre.ler("anthropic").unwrap().unwrap()),
            "abcd"
        );
        assert!(chave_valida("  sk-abc  ").unwrap() == "sk-abc");
        assert!(chave_valida("sk abc").is_err());
        assert!(chave_valida("").is_err());
    }

    #[test]
    fn a_pagina_do_app_nao_fala_com_a_rede() {
        // a política de conteúdo só deixa a página falar com o próprio app
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let csp = conf["app"]["security"]["csp"].as_str().unwrap();
        let conecta = csp
            .split(';')
            .find(|d| d.trim().starts_with("connect-src"))
            .unwrap();
        for fonte in conecta.split_whitespace().skip(1) {
            assert!(
                matches!(fonte, "'self'" | "ipc:" | "http://ipc.localhost"),
                "a página poderia falar com {fonte}"
            );
        }
    }
}
