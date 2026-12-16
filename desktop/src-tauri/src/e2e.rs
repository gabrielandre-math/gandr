//! Teste de ponta a ponta do app (só com a feature `e2e`).
//!
//! Com `GANDR_E2E_ROTEIRO=caminho.js`, o app roda esse roteiro na página
//! assim que ela carrega. O roteiro mexe na interface como o aluno faria e
//! chama `e2e_fim` com o relatório: o app escreve o relatório na saída e
//! fecha com código 0 (tudo certo) ou 1. Se o roteiro não terminar em
//! `GANDR_E2E_PRAZO` segundos (180 se não vier), o app fecha com código 3.

use std::time::Duration;

use tauri::webview::{PageLoadEvent, PageLoadPayload};
use tauri::{App, AppHandle, Webview};

fn roteiro() -> Option<String> {
    let caminho = std::env::var("GANDR_E2E_ROTEIRO").ok()?;
    match std::fs::read_to_string(&caminho) {
        Ok(t) => Some(t),
        Err(e) => {
            eprintln!("e2e: não li {caminho}: {e}");
            std::process::exit(2);
        }
    }
}

pub fn preparar(app: &App) {
    if roteiro().is_none() {
        return;
    }
    let prazo = std::env::var("GANDR_E2E_PRAZO")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(180u64);
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(prazo));
        eprintln!("e2e: o roteiro não terminou em {prazo} s");
        std::process::exit(3);
    });
    let _ = app;
}

pub fn ao_carregar(webview: &Webview, carga: &PageLoadPayload<'_>) {
    if carga.event() != PageLoadEvent::Finished {
        return;
    }
    if let Some(r) = roteiro() {
        if let Err(e) = webview.eval(&r) {
            eprintln!("e2e: o roteiro não rodou: {e}");
            std::process::exit(2);
        }
    }
}

/// Com `GANDR_E2E_CAPTURA=pasta`, grava a tela inteira em `pasta/nome.png`
/// (X11, com o `import` do ImageMagick). Sem a variável, não faz nada.
#[tauri::command]
pub async fn e2e_capturar(nome: String) -> Result<(), String> {
    let Ok(pasta) = std::env::var("GANDR_E2E_CAPTURA") else {
        return Ok(());
    };
    if nome.is_empty() || !nome.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(format!("nome de captura inválido: {nome}"));
    }
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    let destino = std::path::Path::new(&pasta).join(format!("{nome}.png"));
    let r = std::process::Command::new("import")
        .args(["-window", "root"])
        .arg(&destino)
        .status()
        .map_err(|e| format!("import: {e}"))?;
    if r.success() {
        Ok(())
    } else {
        Err(format!("import terminou com {r}"))
    }
}

#[tauri::command]
pub fn e2e_fim(app: AppHandle, ok: bool, relatorio: String) {
    println!("{relatorio}");
    app.exit(if ok { 0 } else { 1 });
}
