//! A entrada com a conta do ChatGPT, para usar o plano da pessoa na ajuda da
//! IA. É o fluxo "Sign in with ChatGPT" para apps locais e de código aberto
//! (developers.openai.com/siwc/token-sharing-open-source, lido em
//! 2026-12-16): OAuth com PKCE e sem segredo de cliente. Na primeira vez o
//! app se registra com `client_id=dynamic_agent_client`, e a volta traz o
//! cliente emitido, que fica guardado para as entradas seguintes. A volta do
//! navegador chega a um ouvinte em 127.0.0.1, numa porta livre.
//!
//! O cofre do sistema guarda só o identificador deste computador, o cliente,
//! a conta e o token de renovação. O token de acesso fica na memória e se
//! renova quando faltam dois minutos para vencer. O ID token chega direto do
//! endpoint de tokens, por TLS, em troca do código e do verificador do PKCE;
//! o app confere emissor, público, validade, nonce e assunto (OpenID Connect
//! Core, 3.1.3.7).

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use gandr_cli::ia::ErroDaIa;
use gandr_cli::json::Json;
use sha2::{Digest, Sha256};

use crate::ia::{erro, recusa_da_prova, Cofre, Prova};

pub const EMISSOR: &str = "https://auth.openai.com";
pub const RECURSO: &str = "https://api.openai.com/v1";
pub const CLIENTE_DE_REGISTRO: &str = "dynamic_agent_client";
pub const ESCOPO_DO_PLANO: &str = "chatgpt.tokens.use.direct";
const ESCOPOS: &str =
    "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct";
/// A página de uso nas configurações do ChatGPT, para o link Gerenciar uso.
pub const GERENCIAR_USO: &str = "https://chatgpt.com/settings/usage";
const NOME_DO_APP: &str = "gandr";
const ENTRADA_CONTA: &str = "chatgpt-conta";
const ENTRADA_HOSPEDEIRO: &str = "chatgpt-hospedeiro";
const ESPERA: Duration = Duration::from_secs(600);
/// Erros do token de renovação que pedem uma entrada nova.
const INUTEIS: &[&str] = &[
    "invalid_grant",
    "invalid_refresh_token",
    "token_expired",
    "refresh_token_expired",
    "refresh_token_invalidated",
    "refresh_token_reused",
];

/// A conta guardada no cofre.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Conta {
    pub cliente: String,
    pub sujeito: String,
    pub email: String,
    pub renovacao: String,
    pub plano: bool,
}

impl Conta {
    fn ler(t: &str) -> Option<Conta> {
        let j = Json::ler(t).ok()?;
        let campo = |k: &str| j.obter(k).and_then(Json::texto).unwrap_or("").to_string();
        let c = Conta {
            cliente: campo("cliente"),
            sujeito: campo("sujeito"),
            email: campo("email"),
            renovacao: campo("renovacao"),
            plano: j.obter("plano").and_then(Json::logico) == Some(true),
        };
        (!c.cliente.is_empty()).then_some(c)
    }

    fn escrever(&self) -> String {
        Json::objeto()
            .com("cliente", self.cliente.as_str())
            .com("sujeito", self.sujeito.as_str())
            .com("email", self.email.as_str())
            .com("renovacao", self.renovacao.as_str())
            .com("plano", self.plano)
            .escrever()
    }
}

/// O que o navegador abre: a função muda nos testes.
pub type Abrir = Box<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

/// O estado da entrada com o ChatGPT no app.
pub struct ChatGpt {
    emissor: String,
    recurso: String,
    abrir: Abrir,
    acesso: Mutex<Option<(String, Instant)>>,
    renovando: tauri::async_runtime::Mutex<()>,
    cancelar: AtomicBool,
}

/// Os tokens que voltaram da troca do código ou da renovação.
struct Tokens {
    acesso: String,
    renovacao: String,
    id: String,
    validade: u64,
    escopos: Vec<String>,
}

impl ChatGpt {
    pub fn novo(emissor: &str, recurso: &str, abrir: Abrir) -> ChatGpt {
        ChatGpt {
            emissor: emissor.trim_end_matches('/').to_string(),
            recurso: recurso.trim_end_matches('/').to_string(),
            abrir,
            acesso: Mutex::new(None),
            renovando: tauri::async_runtime::Mutex::new(()),
            cancelar: AtomicBool::new(false),
        }
    }

    /// O da OpenAI, abrindo o navegador do sistema.
    pub fn da_openai() -> ChatGpt {
        ChatGpt::novo(EMISSOR, RECURSO, Box::new(abrir_no_navegador))
    }

    pub fn recurso(&self) -> &str {
        &self.recurso
    }

    /// `{"conectado", "email", "plano", "gerenciar"}`, sem rede.
    pub fn estado(&self, cofre: &dyn Cofre) -> String {
        let conta = conta_de(cofre);
        let conectado = conta.as_ref().is_some_and(|c| !c.renovacao.is_empty());
        Json::objeto()
            .com("conectado", conectado)
            .com(
                "email",
                conta.as_ref().map(|c| c.email.clone()).unwrap_or_default(),
            )
            .com("plano", conta.is_some_and(|c| c.plano))
            .com("gerenciar", GERENCIAR_USO)
            .escrever()
    }

    /// Para a espera da volta do navegador.
    pub fn cancelar(&self) {
        self.cancelar.store(true, Ordering::SeqCst);
    }

    /// Entra com a conta. Responde `{"resultado", "email"}`; o resultado é
    /// `ok`, `sem-plano`, `recusado`, `cancelado`, `expirado`, `outra-conta`,
    /// `incompleto` ou `erro`, ou `{"erro"}` quando nem começou.
    pub async fn entrar(&self, prova: &Prova, cofre: &dyn Cofre, outra: bool) -> String {
        match self.entrar_em(prova, cofre, outra).await {
            Ok((resultado, email)) => Json::objeto()
                .com("resultado", resultado)
                .com("email", email)
                .escrever(),
            Err(e) => e.json().escrever(),
        }
    }

    async fn entrar_em(
        &self,
        prova: &Prova,
        cofre: &dyn Cofre,
        outra: bool,
    ) -> Result<(&'static str, String), ErroDaIa> {
        if prova.ativa() {
            return Err(recusa_da_prova());
        }
        self.cancelar.store(false, Ordering::SeqCst);
        let hospedeiro = hospedeiro(cofre)?;
        let guardada = if outra { None } else { conta_de(cofre) };
        let ouvinte = TcpListener::bind("127.0.0.1:0").map_err(|e| {
            erro(
                "desconectado",
                format!("Não foi possível receber a resposta do login: {e}"),
            )
        })?;
        let porta = ouvinte.local_addr().map(|a| a.port()).unwrap_or(0);
        let volta = format!("http://127.0.0.1:{porta}/auth/callback");
        let estado = aleatorio();
        let nonce = aleatorio();
        let verificador = aleatorio();
        let cliente = guardada
            .as_ref()
            .map(|c| c.cliente.clone())
            .unwrap_or_else(|| CLIENTE_DE_REGISTRO.to_string());
        let mut parametros = vec![
            ("response_type", "code".to_string()),
            ("client_id", cliente.clone()),
            ("redirect_uri", volta.clone()),
            ("scope", ESCOPOS.to_string()),
            ("resource", RECURSO.to_string()),
            ("state", estado.clone()),
            ("nonce", nonce.clone()),
            ("code_challenge", desafio(&verificador)),
            ("code_challenge_method", "S256".to_string()),
            ("ext_agent_host_id", hospedeiro),
        ];
        match &guardada {
            None => parametros.push(("agent_name_hint", NOME_DO_APP.to_string())),
            Some(c) if !c.email.is_empty() => parametros.push(("login_hint", c.email.clone())),
            Some(_) => {}
        }
        let endereco = format!(
            "{}/api/accounts/authorize?{}",
            self.emissor,
            formulario(&parametros)
        );
        (self.abrir)(&endereco).map_err(|e| {
            erro(
                "desconectado",
                format!("Não foi possível abrir o navegador: {e}"),
            )
        })?;

        let cancelar = &self.cancelar;
        let Some(pedido) = esperar_volta(&ouvinte, cancelar) else {
            return Ok((
                if cancelar.load(Ordering::SeqCst) {
                    "cancelado"
                } else {
                    "expirado"
                },
                String::new(),
            ));
        };
        if pedido.get("state") != Some(&estado) {
            return Ok(("expirado", String::new()));
        }
        if let Some(e) = pedido.get("error") {
            return Ok((
                if e == "access_denied" {
                    "recusado"
                } else {
                    "erro"
                },
                String::new(),
            ));
        }
        let Some(codigo) = pedido.get("code").filter(|c| !c.is_empty()) else {
            return Ok(("erro", String::new()));
        };
        let registro = guardada.is_none();
        let devolvido = pedido.get("client_id").cloned().unwrap_or_default();
        let cliente = if registro {
            // o registro só termina com o cliente emitido
            if devolvido.is_empty() || devolvido == CLIENTE_DE_REGISTRO {
                return Ok(("incompleto", String::new()));
            }
            devolvido
        } else {
            if !devolvido.is_empty() && devolvido != cliente {
                return Ok(("erro", String::new()));
            }
            cliente
        };
        if prova.ativa() {
            return Err(recusa_da_prova());
        }
        let tokens = match self
            .pedir_tokens(&[
                ("grant_type", "authorization_code".into()),
                ("client_id", cliente.clone()),
                ("code", codigo.clone()),
                ("code_verifier", verificador),
                ("redirect_uri", volta),
                ("resource", RECURSO.into()),
            ])
            .await
        {
            Ok(t) => t,
            Err(Falha::Recusa(c)) if c == "invalid_grant" => {
                return Ok(("expirado", String::new()))
            }
            Err(Falha::Recusa(_)) => return Ok(("erro", String::new())),
            Err(Falha::Rede(e)) => return Err(e),
        };
        let Some((sujeito, email)) =
            conferir_id(&tokens.id, &self.emissor, &cliente, &nonce, agora())
        else {
            return Ok(("erro", String::new()));
        };
        if let Some(c) = &guardada {
            if !c.sujeito.is_empty() && c.sujeito != sujeito {
                return Ok(("outra-conta", String::new()));
            }
        }
        let plano = tokens.escopos.iter().any(|e| e == ESCOPO_DO_PLANO);
        let conta = Conta {
            cliente,
            sujeito,
            email: email.clone(),
            renovacao: tokens.renovacao.clone(),
            plano,
        };
        guardar(cofre, &conta)?;
        self.guardar_acesso(&tokens);
        Ok((if plano { "ok" } else { "sem-plano" }, email))
    }

    fn guardar_acesso(&self, t: &Tokens) {
        let vence = Instant::now() + Duration::from_secs(t.validade.max(60));
        *self.acesso.lock().unwrap() = Some((t.acesso.clone(), vence));
    }

    /// Um acesso que ainda vale, renovando quando faltam dois minutos.
    pub async fn acesso(&self, prova: &Prova, cofre: &dyn Cofre) -> Result<String, ErroDaIa> {
        if prova.ativa() {
            return Err(recusa_da_prova());
        }
        let valido = || {
            self.acesso
                .lock()
                .unwrap()
                .as_ref()
                .filter(|(_, vence)| *vence > Instant::now() + Duration::from_secs(120))
                .map(|(a, _)| a.clone())
        };
        if let Some(a) = valido() {
            return Ok(a);
        }
        // duas renovações nunca correm juntas: o token de renovação muda a cada uso
        let _vez = self.renovando.lock().await;
        if let Some(a) = valido() {
            return Ok(a);
        }
        let mut conta = conta_de(cofre)
            .filter(|c| !c.renovacao.is_empty())
            .ok_or_else(entrar_primeiro)?;
        match self
            .pedir_tokens(&[
                ("grant_type", "refresh_token".into()),
                ("client_id", conta.cliente.clone()),
                ("refresh_token", conta.renovacao.clone()),
                ("resource", RECURSO.into()),
            ])
            .await
        {
            Ok(t) => {
                if !t.renovacao.is_empty() {
                    conta.renovacao = t.renovacao.clone();
                }
                if !t.escopos.is_empty() {
                    conta.plano = t.escopos.iter().any(|e| e == ESCOPO_DO_PLANO);
                }
                guardar(cofre, &conta)?;
                self.guardar_acesso(&t);
                if !conta.plano {
                    return Err(sem_plano());
                }
                Ok(t.acesso)
            }
            Err(Falha::Recusa(c)) if INUTEIS.contains(&c.as_str()) || c == "invalid_client" => {
                conta.renovacao.clear();
                guardar(cofre, &conta)?;
                Err(entrar_de_novo())
            }
            Err(Falha::Recusa(c)) => Err(erro(
                "provedor_recusou",
                format!("O ChatGPT não renovou o login ({c})."),
            )),
            Err(Falha::Rede(e)) => Err(e),
        }
    }

    /// Sai da conta: revoga o token de renovação e apaga a conta do cofre.
    pub async fn sair(&self, prova: &Prova, cofre: &dyn Cofre) -> Result<(), String> {
        if prova.ativa() {
            return Err(recusa_da_prova().mensagem);
        }
        *self.acesso.lock().unwrap() = None;
        if let Some(c) = conta_de(cofre).filter(|c| !c.renovacao.is_empty()) {
            if let Ok(endereco) = self.revogacao().await {
                let corpo = formulario(&[
                    ("token", c.renovacao.clone()),
                    ("token_type_hint", "refresh_token".into()),
                    ("client_id", c.cliente.clone()),
                ]);
                if let Ok(cliente) = cliente_http() {
                    let _ = cliente
                        .post(endereco)
                        .header("content-type", "application/x-www-form-urlencoded")
                        .body(corpo)
                        .send()
                        .await;
                }
            }
        }
        cofre.apagar(ENTRADA_CONTA)
    }

    async fn revogacao(&self) -> Result<String, ()> {
        let cliente = cliente_http().map_err(|_| ())?;
        let r = cliente
            .get(format!("{}/.well-known/openid-configuration", self.emissor))
            .send()
            .await
            .map_err(|_| ())?;
        let j = Json::ler(&r.text().await.map_err(|_| ())?).map_err(|_| ())?;
        j.obter("revocation_endpoint")
            .and_then(Json::texto)
            .filter(|e| e.starts_with("https://") || e.starts_with("http://127.0.0.1"))
            .map(str::to_string)
            .ok_or(())
    }

    async fn pedir_tokens(&self, campos: &[(&str, String)]) -> Result<Tokens, Falha> {
        let rede = |e: reqwest::Error| {
            Falha::Rede(erro(
                if e.is_timeout() { "demorou" } else { "desconectado" },
                "Não foi possível conectar à OpenAI (auth.openai.com). Confira a internet e tente de novo.",
            ))
        };
        let cliente = cliente_http().map_err(Falha::Rede)?;
        let r = cliente
            .post(format!("{}/api/accounts/oauth/token", self.emissor))
            .header("content-type", "application/x-www-form-urlencoded")
            .body(formulario(campos))
            .send()
            .await
            .map_err(rede)?;
        let status = r.status();
        let corpo = r.text().await.map_err(rede)?;
        let j = Json::ler(&corpo).unwrap_or(Json::Nulo);
        if !status.is_success() {
            let codigo = match j.obter("error") {
                Some(Json::Texto(t)) => t.clone(),
                Some(e) => e
                    .obter("code")
                    .and_then(Json::texto)
                    .unwrap_or("")
                    .to_string(),
                None => String::new(),
            };
            if status.is_server_error() {
                return Err(Falha::Rede(erro(
                    "provedor_falhou",
                    format!("A OpenAI está com problemas agora (resposta {status}). Tente de novo em alguns minutos."),
                )));
            }
            return Err(Falha::Recusa(if codigo.is_empty() {
                format!("http_{}", status.as_u16())
            } else {
                codigo
            }));
        }
        let texto = |k: &str| j.obter(k).and_then(Json::texto).unwrap_or("").to_string();
        let acesso = texto("access_token");
        if acesso.is_empty() {
            return Err(Falha::Recusa("sem_token".into()));
        }
        Ok(Tokens {
            acesso,
            renovacao: texto("refresh_token"),
            id: texto("id_token"),
            validade: j
                .obter("expires_in")
                .and_then(Json::numero)
                .filter(|n| *n > 0.0)
                .map(|n| n as u64)
                .unwrap_or(3600),
            escopos: texto("scope")
                .split_whitespace()
                .map(str::to_string)
                .collect(),
        })
    }
}

enum Falha {
    /// A OpenAI respondeu com um código de erro.
    Recusa(String),
    /// Nem chegou a responder direito.
    Rede(ErroDaIa),
}

fn entrar_primeiro() -> ErroDaIa {
    erro(
        "sem_conta",
        "Entre com a sua conta do ChatGPT em Preferências, na parte Ajuda da IA.",
    )
}

fn entrar_de_novo() -> ErroDaIa {
    erro(
        "entrar_de_novo",
        "O ChatGPT pediu um novo login. Em Preferências, na parte Ajuda da IA, use Continuar com o ChatGPT.",
    )
}

fn sem_plano() -> ErroDaIa {
    erro(
        "sem_plano",
        "O login funcionou, mas o uso do plano não foi autorizado. Em Preferências, entre de novo e aceite o uso do plano.",
    )
}

fn cliente_http() -> Result<reqwest::Client, ErroDaIa> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .user_agent(concat!("gandr-ide/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| erro("desconectado", e.to_string()))
}

fn guardar(cofre: &dyn Cofre, conta: &Conta) -> Result<(), ErroDaIa> {
    cofre.gravar(ENTRADA_CONTA, &conta.escrever()).map_err(|e| {
        erro(
            "cofre",
            format!("Não foi possível gravar no cofre do sistema: {e}"),
        )
    })
}

fn conta_de(cofre: &dyn Cofre) -> Option<Conta> {
    cofre
        .ler(ENTRADA_CONTA)
        .ok()
        .flatten()
        .and_then(|t| Conta::ler(&t))
}

/// O identificador opaco deste computador, criado uma vez e guardado.
fn hospedeiro(cofre: &dyn Cofre) -> Result<String, ErroDaIa> {
    let ler = |e: String| {
        erro(
            "cofre",
            format!("Não foi possível ler o cofre do sistema: {e}"),
        )
    };
    if let Some(h) = cofre.ler(ENTRADA_HOSPEDEIRO).map_err(ler)? {
        if h.starts_with("urn:uuid:") {
            return Ok(h);
        }
    }
    let mut b = bytes_aleatorios::<16>();
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let x: String = b.iter().map(|v| format!("{v:02x}")).collect();
    let h = format!(
        "urn:uuid:{}-{}-{}-{}-{}",
        &x[..8],
        &x[8..12],
        &x[12..16],
        &x[16..20],
        &x[20..]
    );
    cofre.gravar(ENTRADA_HOSPEDEIRO, &h).map_err(ler)?;
    Ok(h)
}

fn bytes_aleatorios<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("o sistema não deu números aleatórios");
    b
}

pub(crate) fn aleatorio() -> String {
    base64url(&bytes_aleatorios::<32>())
}

/// O desafio do PKCE: o SHA-256 do verificador em base64url sem preenchimento
/// (RFC 7636, seção 4.2).
pub fn desafio(verificador: &str) -> String {
    base64url(&Sha256::digest(verificador.as_bytes()))
}

const ALFABETO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64url(dados: &[u8]) -> String {
    let mut s = String::new();
    for bloco in dados.chunks(3) {
        let n = bloco
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..=bloco.len() {
            s.push(ALFABETO[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    s
}

fn de_base64url(t: &str) -> Option<Vec<u8>> {
    let mut bits = 0u32;
    let mut quantos = 0;
    let mut saida = Vec::new();
    for c in t.trim_end_matches('=').bytes() {
        let c = if c == b'+' {
            b'-'
        } else if c == b'/' {
            b'_'
        } else {
            c
        };
        let v = ALFABETO.iter().position(|a| *a == c)? as u32;
        bits = (bits << 6) | v;
        quantos += 6;
        if quantos >= 8 {
            quantos -= 8;
            saida.push((bits >> quantos) as u8);
            bits &= (1 << quantos) - 1;
        }
    }
    Some(saida)
}

fn agora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Confere o ID token e devolve o assunto e o e-mail.
pub fn conferir_id(
    token: &str,
    emissor: &str,
    cliente: &str,
    nonce: &str,
    agora: u64,
) -> Option<(String, String)> {
    let carga = token.split('.').nth(1)?;
    let j = Json::ler(std::str::from_utf8(&de_base64url(carga)?).ok()?).ok()?;
    let texto = |k: &str| j.obter(k).and_then(Json::texto).unwrap_or("").to_string();
    if texto("iss").trim_end_matches('/') != emissor || texto("nonce") != nonce {
        return None;
    }
    let publico = match j.obter("aud")? {
        Json::Texto(a) => a == cliente,
        Json::Lista(l) => l.iter().any(|a| a.texto() == Some(cliente)),
        _ => false,
    };
    let vence = j.obter("exp").and_then(Json::numero).unwrap_or(0.0) as u64;
    let sujeito = texto("sub");
    if !publico || vence + 120 < agora || sujeito.is_empty() {
        return None;
    }
    Some((sujeito, texto("email")))
}

fn codificar(t: &str) -> String {
    t.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn decodificar(t: &str) -> String {
    let b = t.as_bytes();
    let mut saida = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => saida.push(b' '),
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or(""), 16) {
                    Ok(v) => {
                        saida.push(v);
                        i += 2;
                    }
                    Err(_) => saida.push(b'%'),
                }
            }
            c => saida.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&saida).to_string()
}

fn formulario(campos: &[(&str, String)]) -> String {
    campos
        .iter()
        .map(|(k, v)| format!("{}={}", codificar(k), codificar(v)))
        .collect::<Vec<_>>()
        .join("&")
}

const PAGINA_DA_VOLTA: &str = "<!doctype html><html lang=\"pt-BR\"><meta charset=\"utf-8\"><title>gandr.</title><body style=\"font:16px system-ui,sans-serif;margin:4rem auto;max-width:28rem;color:#161614\"><p><strong>gandr.</strong></p><p>Pronto. Pode fechar esta aba e voltar para o Gandr.</p></body></html>";

/// Espera a volta do navegador em `/auth/callback` e devolve os parâmetros.
fn esperar_volta(ouvinte: &TcpListener, cancelar: &AtomicBool) -> Option<HashMap<String, String>> {
    ouvinte.set_nonblocking(true).ok()?;
    let fim = Instant::now() + ESPERA;
    while Instant::now() < fim && !cancelar.load(Ordering::SeqCst) {
        let Ok((mut s, _)) = ouvinte.accept() else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        let _ = s.set_nonblocking(false);
        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
        let mut buf = [0u8; 8192];
        let n = s.read(&mut buf).unwrap_or(0);
        let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
        let caminho = pedido
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("GET "))
            .and_then(|l| l.split_whitespace().next())
            .unwrap_or("");
        let Some(consulta) = caminho.strip_prefix("/auth/callback") else {
            let _ = s.write_all(
                b"HTTP/1.1 404 Not Found\r\ncontent-length: 0\r\nconnection: close\r\n\r\n",
            );
            continue;
        };
        let _ = write!(
            s,
            "HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
            PAGINA_DA_VOLTA.len(),
            PAGINA_DA_VOLTA
        );
        return Some(
            consulta
                .trim_start_matches('?')
                .split('&')
                .filter_map(|par| par.split_once('='))
                .map(|(k, v)| (decodificar(k), decodificar(v)))
                .collect(),
        );
    }
    None
}

/// Abre um endereço https no navegador do sistema.
pub fn abrir_no_navegador(endereco: &str) -> Result<(), String> {
    if !endereco.starts_with("https://") {
        return Err("endereço recusado".into());
    }
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(endereco).spawn();
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", endereco])
        .spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open").arg(endereco).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ia::CofreEmMemoria;
    use std::sync::Arc;

    #[test]
    fn desafio_do_pkce_pela_rfc() {
        // RFC 7636, apêndice B
        assert_eq!(
            desafio("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        assert_eq!(de_base64url(&base64url(b"gandr!?")).unwrap(), b"gandr!?");
        assert_eq!(decodificar("a%20b+c%2Fd"), "a b c/d");
        assert_eq!(codificar("a b/c"), "a%20b%2Fc");
    }

    fn id_token(emissor: &str, cliente: &str, nonce: &str, sub: &str) -> String {
        let carga = Json::objeto()
            .com("iss", emissor)
            .com("aud", vec![Json::from(cliente)])
            .com("nonce", nonce)
            .com("sub", sub)
            .com("email", "aluno@gandr.dev")
            .com("exp", (agora() + 3600) as f64)
            .escrever();
        format!("e30.{}.assinatura", base64url(carga.as_bytes()))
    }

    #[test]
    fn o_id_token_confere_emissor_publico_nonce_e_validade() {
        let t = id_token(EMISSOR, "cli", "n1", "user-1");
        let (s, e) = conferir_id(&t, EMISSOR, "cli", "n1", agora()).unwrap();
        assert_eq!((s.as_str(), e.as_str()), ("user-1", "aluno@gandr.dev"));
        assert!(conferir_id(&t, EMISSOR, "outro", "n1", agora()).is_none());
        assert!(conferir_id(&t, EMISSOR, "cli", "n2", agora()).is_none());
        assert!(conferir_id(&t, "https://falso", "cli", "n1", agora()).is_none());
        assert!(conferir_id(&t, EMISSOR, "cli", "n1", agora() + 9000).is_none());
    }

    /// Um emissor falso: guarda o nonce do endereço de autorização, faz a
    /// volta como o navegador faria e responde ao endpoint de tokens.
    fn emissor_falso(escopo: &'static str) -> (ChatGpt, Arc<Mutex<Vec<String>>>) {
        let ouvinte = TcpListener::bind("127.0.0.1:0").unwrap();
        let emissor = format!("http://127.0.0.1:{}", ouvinte.local_addr().unwrap().port());
        let nonce = Arc::new(Mutex::new(String::new()));
        let pedidos = Arc::new(Mutex::new(Vec::<String>::new()));
        let (n, p, e) = (nonce.clone(), pedidos.clone(), emissor.clone());
        std::thread::spawn(move || {
            for conexao in ouvinte.incoming() {
                let Ok(mut s) = conexao else { break };
                let mut buf = [0u8; 16384];
                let mut lido = 0;
                // o corpo pode chegar num segundo pacote
                while lido == 0 || !String::from_utf8_lossy(&buf[..lido]).contains("grant_type") {
                    let k = s.read(&mut buf[lido..]).unwrap_or(0);
                    if k == 0 {
                        break;
                    }
                    lido += k;
                }
                let texto = String::from_utf8_lossy(&buf[..lido]).to_string();
                p.lock().unwrap().push(texto.clone());
                let corpo = Json::objeto()
                    .com("access_token", "acesso-1")
                    .com("refresh_token", "renova-1")
                    .com(
                        "id_token",
                        id_token(&e, "cli-emitido", &n.lock().unwrap(), "user-1"),
                    )
                    .com("expires_in", 3600)
                    .com("scope", escopo)
                    .escrever();
                let _ = write!(
                    s,
                    "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corpo}",
                    corpo.len()
                );
            }
        });
        let abrir: Abrir = Box::new(move |endereco: &str| {
            let consulta: HashMap<String, String> = endereco
                .split_once('?')
                .unwrap()
                .1
                .split('&')
                .filter_map(|par| par.split_once('='))
                .map(|(k, v)| (decodificar(k), decodificar(v)))
                .collect();
            assert_eq!(consulta["client_id"], CLIENTE_DE_REGISTRO);
            assert_eq!(consulta["code_challenge_method"], "S256");
            assert!(consulta["scope"].contains(ESCOPO_DO_PLANO));
            assert!(consulta["ext_agent_host_id"].starts_with("urn:uuid:"));
            assert_eq!(consulta["agent_name_hint"], "gandr");
            *nonce.lock().unwrap() = consulta["nonce"].clone();
            let volta = format!(
                "{}?code=c1&state={}&client_id=cli-emitido",
                consulta["redirect_uri"], consulta["state"]
            );
            std::thread::spawn(move || {
                let resto = volta.strip_prefix("http://").unwrap();
                let (hospedeiro, caminho) = resto.split_once('/').unwrap();
                let mut s = std::net::TcpStream::connect(hospedeiro).unwrap();
                write!(s, "GET /{caminho} HTTP/1.1\r\nhost: {hospedeiro}\r\n\r\n").unwrap();
                let mut r = String::new();
                let _ = s.read_to_string(&mut r);
                assert!(r.contains("Pode fechar esta aba"));
            });
            Ok(())
        });
        (
            ChatGpt::novo(&emissor, "http://127.0.0.1:9/v1", abrir),
            pedidos,
        )
    }

    #[test]
    fn entra_registra_o_cliente_e_guarda_so_a_renovacao() {
        let (c, pedidos) = emissor_falso("openid email chatgpt.tokens.use.direct");
        let cofre = CofreEmMemoria::default();
        let prova = Prova::nova(false, None);
        let r = tauri::async_runtime::block_on(c.entrar(&prova, &cofre, false));
        assert!(r.contains("\"ok\"") && r.contains("aluno@gandr.dev"), "{r}");
        let guardada = cofre.ler(ENTRADA_CONTA).unwrap().unwrap();
        assert!(guardada.contains("cli-emitido") && guardada.contains("renova-1"));
        assert!(!guardada.contains("acesso-1"));
        let troca = pedidos.lock().unwrap()[0].clone();
        assert!(
            troca.contains("grant_type=authorization_code") && troca.contains("code_verifier=")
        );
        assert_eq!(
            tauri::async_runtime::block_on(c.acesso(&prova, &cofre)).unwrap(),
            "acesso-1"
        );
        assert!(c.estado(&cofre).contains("\"conectado\":true"));
    }

    #[test]
    fn sem_o_escopo_do_plano_a_conta_entra_mas_nao_usa() {
        let (c, _) = emissor_falso("openid email");
        let cofre = CofreEmMemoria::default();
        let prova = Prova::nova(false, None);
        let r = tauri::async_runtime::block_on(c.entrar(&prova, &cofre, false));
        assert!(r.contains("\"sem-plano\""), "{r}");
    }

    #[test]
    fn no_modo_prova_nao_abre_o_navegador_nem_a_rede() {
        let abriu = Arc::new(AtomicBool::new(false));
        let a = abriu.clone();
        let c = ChatGpt::novo(
            "http://127.0.0.1:9",
            "http://127.0.0.1:9/v1",
            Box::new(move |_| {
                a.store(true, Ordering::SeqCst);
                Ok(())
            }),
        );
        let cofre = CofreEmMemoria::default();
        cofre
            .gravar(
                ENTRADA_CONTA,
                &Conta {
                    cliente: "c".into(),
                    renovacao: "r".into(),
                    plano: true,
                    ..Conta::default()
                }
                .escrever(),
            )
            .unwrap();
        let prova = Prova::nova(false, None);
        prova.ligar("exercicio-1");
        let r = tauri::async_runtime::block_on(c.entrar(&prova, &cofre, false));
        assert!(r.contains("\"modo_prova\""), "{r}");
        let e = tauri::async_runtime::block_on(c.acesso(&prova, &cofre)).unwrap_err();
        assert_eq!(e.codigo, "modo_prova");
        assert!(tauri::async_runtime::block_on(c.sair(&prova, &cofre)).is_err());
        assert!(!abriu.load(Ordering::SeqCst));
    }
}
