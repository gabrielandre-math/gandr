//! O registro dos links `gandr://` para quem usa o AppImage. O .deb e o .rpm
//! já registram ao instalar (o tauri.conf.json põe o esquema no atalho deles);
//! o AppImage não instala nada, então o app escreve um atalho escondido na
//! conta da pessoa, com o caminho de onde está. Se o arquivo mudar de pasta, o
//! atalho se corrige na próxima vez que o app abrir.

use std::path::{Path, PathBuf};
use std::process::Command;

const ATALHO: &str = "gandr-links.desktop";

/// O texto do atalho, ou `None` se o caminho não cabe com segurança na linha `Exec`.
fn atalho(app: &Path) -> Option<String> {
    let c = app.to_str()?;
    if c.chars()
        .any(|x| x.is_control() || matches!(x, '"' | '`' | '$' | '\\' | '%'))
    {
        return None;
    }
    Some(format!(
        "[Desktop Entry]\nType=Application\nName=Gandr\nExec=\"{c}\" %u\nNoDisplay=true\nTerminal=false\nMimeType=x-scheme-handler/gandr;\n"
    ))
}

fn pasta_dos_atalhos() -> Option<PathBuf> {
    let dados = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".local/share")))?;
    Some(dados.join("applications"))
}

/// Só faz algo quando o app roda de um AppImage. Sem dar certo, o resto do app segue igual.
pub fn registrar() {
    let Some(app) = std::env::var_os("APPIMAGE").map(PathBuf::from) else {
        return;
    };
    let (Some(texto), Some(pasta)) = (atalho(&app), pasta_dos_atalhos()) else {
        return;
    };
    let arquivo = pasta.join(ATALHO);
    if std::fs::read_to_string(&arquivo).is_ok_and(|t| t == texto) {
        return;
    }
    if std::fs::create_dir_all(&pasta).is_err() || std::fs::write(&arquivo, texto).is_err() {
        return;
    }
    let _ = Command::new("update-desktop-database").arg(&pasta).status();
    let _ = Command::new("xdg-mime")
        .args(["default", ATALHO, "x-scheme-handler/gandr"])
        .status();
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn atalho_so_com_caminho_seguro() {
        let t = atalho(Path::new("/home/ana/Meus programas/Gandr.AppImage")).unwrap();
        assert!(t.contains("Exec=\"/home/ana/Meus programas/Gandr.AppImage\" %u\n"));
        assert!(t.contains("MimeType=x-scheme-handler/gandr;"));
        for ruim in [
            "/a/\"b",
            "/a/$(x)",
            "/a\nExec=x",
            "/a/`x`",
            "/a/%f",
            "/a\\b",
        ] {
            assert!(atalho(Path::new(ruim)).is_none(), "{ruim}");
        }
    }
}
