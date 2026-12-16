//! Os modelos Claude pelo plano da pessoa, por meio do Claude Code instalado
//! neste computador, rodado como a Anthropic o publica e com o login que a
//! pessoa fez nele. O app não lê, não guarda e não repassa token nenhum:
//! quem fala com a Anthropic é o próprio Claude Code. A regra da Anthropic
//! (code.claude.com/docs/en/legal-and-compliance, "Authentication and
//! credential use", lida em 2026-12-16) proíbe app de terceiro oferecer o
//! login do Claude.ai ou guardar o token dele, e não impede a pessoa de usar
//! o Claude Code original com o próprio plano.
//!
//! O programa roda numa pasta vazia, só do gandr, sem ferramentas, sem
//! servidores MCP, sem a configuração do usuário e sem guardar a sessão. As
//! variáveis de credencial da Anthropic ficam de fora, para valer o login
//! feito no programa e não uma chave solta.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use gandr_cli::ia::{self, ErroDaIa};

use crate::ia::{erro, recusa_da_prova, Prova};

const PRAZO: Duration = Duration::from_secs(300);

/// Onde está o programa: o PATH e os lugares onde o instalador oficial o põe
/// (o app pode ter aberto com um PATH mais curto que o do terminal).
pub fn programa() -> Option<PathBuf> {
    let nome = if cfg!(windows) {
        "claude.exe"
    } else {
        "claude"
    };
    let casa = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
        .unwrap_or_default();
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        .chain([
            casa.join(".local").join("bin"),
            casa.join(".claude").join("local"),
            PathBuf::from("/opt/homebrew/bin"),
            PathBuf::from("/usr/local/bin"),
        ])
        .map(|d| d.join(nome))
        .find(|c| c.is_file())
}

/// Uma execução: o código de saída, a saída e os erros, ou `None` se passou do prazo.
pub struct Execucao {
    pub sucesso: bool,
    pub saida: String,
    pub erros: String,
}

/// Roda o programa com os argumentos e o texto na entrada padrão.
pub fn rodar(
    programa: &Path,
    argumentos: &[String],
    entrada: &str,
    prazo: Duration,
) -> Result<Option<Execucao>, String> {
    let pasta = std::env::temp_dir().join("gandr-claude-code");
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    let mut comando = Command::new(programa);
    comando
        .args(argumentos)
        .current_dir(&pasta)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, _) in std::env::vars_os() {
        let k = k.to_string_lossy().to_string();
        if k == "CLAUDECODE"
            || (k.starts_with("CLAUDE_") && k != "CLAUDE_CONFIG_DIR")
            || k.starts_with("ANTHROPIC_")
        {
            comando.env_remove(&k);
        }
    }
    let mut filho = comando.spawn().map_err(|e| e.to_string())?;
    let mut saida = filho.stdout.take().unwrap();
    let mut erros = filho.stderr.take().unwrap();
    let lendo_saida = std::thread::spawn(move || {
        let mut t = String::new();
        let _ = saida.read_to_string(&mut t);
        t
    });
    let lendo_erros = std::thread::spawn(move || {
        let mut t = String::new();
        let _ = erros.read_to_string(&mut t);
        t
    });
    if let Some(mut e) = filho.stdin.take() {
        let _ = e.write_all(entrada.as_bytes());
    }
    let fim = Instant::now() + prazo;
    let status = loop {
        if let Some(s) = filho.try_wait().map_err(|e| e.to_string())? {
            break s;
        }
        if Instant::now() > fim {
            let _ = filho.kill();
            let _ = filho.wait();
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    Ok(Some(Execucao {
        sucesso: status.success(),
        saida: lendo_saida.join().unwrap_or_default(),
        erros: lendo_erros.join().unwrap_or_default(),
    }))
}

/// `{"instalado", "pronto", "nota"}`: como o Claude Code deste computador entrou.
pub async fn estado(prova: &Prova) -> String {
    if prova.ativa() {
        return recusa_da_prova().json().escrever();
    }
    let saida = tauri::async_runtime::spawn_blocking(|| {
        let p = programa()?;
        let argumentos: Vec<String> = ia::CLAUDE_CODE_LOGIN
            .iter()
            .map(|a| a.to_string())
            .collect();
        match rodar(&p, &argumentos, "", Duration::from_secs(20)) {
            Ok(Some(e)) => Some(e.saida),
            _ => Some(String::new()),
        }
    })
    .await
    .unwrap_or(None);
    ia::estado_do_claude_code(saida.as_deref()).escrever()
}

/// Pede a resposta ao Claude Code. Devolve o que ele escreveu na saída, para
/// o núcleo ler como resposta.
pub async fn pedir(prova: &Prova, p: &ia::Pedido) -> Result<String, ErroDaIa> {
    if prova.ativa() {
        return Err(recusa_da_prova());
    }
    let chamada = ia::chamada_do_claude_code(p)?;
    let programa = programa().ok_or_else(|| {
        erro(
            "sem_programa",
            "O Claude Code não está instalado neste computador. Instale e entre com a sua conta.",
        )
    })?;
    let r = tauri::async_runtime::spawn_blocking(move || {
        rodar(&programa, &chamada.argumentos, &chamada.entrada, PRAZO)
    })
    .await
    .map_err(|e| erro("desconectado", e.to_string()))?
    .map_err(|e| erro("desconectado", format!("O Claude Code não abriu: {e}")))?;
    let Some(e) = r else {
        return Err(erro(
            "demorou",
            "O Claude Code demorou demais para responder. Tente de novo.",
        ));
    };
    if e.saida.trim().is_empty() || (!e.sucesso && !e.saida.trim_start().starts_with('{')) {
        let dito = if e.erros.trim().is_empty() {
            &e.saida
        } else {
            &e.erros
        };
        return Err(ia::falha_do_claude_code(dito));
    }
    Ok(e.saida)
}
