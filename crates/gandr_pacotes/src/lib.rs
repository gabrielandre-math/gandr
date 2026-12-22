//! Pacotes do Gandr: o manifesto `pacote.toml` (seções `[pacote]`,
//! `[dependencias]` e `[dependencias-dev]`), a trava `pacote.trava`, as
//! versões semânticas, a resolução de dependências com retrocesso, o
//! registro de pacotes (um índice em pasta ou em repositório Git) e o
//! formato de arquivo dos pacotes (`.tar.gz` escrito à mão).
//!
//! Nada aqui depende de outras bibliotecas: o TOML, o SHA-256, o tar e o
//! gzip são escritos do zero. O Git é o comando `git` do sistema, chamado
//! como processo só para dependências do GitHub e para registros remotos.

pub mod arquivo;
pub mod git;
pub mod manifesto;
pub mod projeto;
pub mod registro;
pub mod resolver;
pub mod soma;
pub mod toml;
pub mod trava;
pub mod versao;

/// O caminho completo de um arquivo que existe. No Windows, sem o começo
/// `\\?\` que `canonicalize` põe: os editores e os relatórios não o entendem.
pub fn caminho_real(p: &std::path::Path) -> std::io::Result<std::path::PathBuf> {
    let c = std::fs::canonicalize(p)?;
    if cfg!(windows) {
        if let Some(t) = c.to_str().and_then(sem_prefixo_do_windows) {
            return Ok(t.into());
        }
    }
    Ok(c)
}

/// `\\?\C:\pasta` vira `C:\pasta` e `\\?\UNC\servidor\x` vira `\\servidor\x`.
fn sem_prefixo_do_windows(c: &str) -> Option<String> {
    let resto = c.strip_prefix(r"\\?\")?;
    if let Some(rede) = resto.strip_prefix(r"UNC\") {
        return Some(format!(r"\\{rede}"));
    }
    (resto.as_bytes().get(1) == Some(&b':')).then(|| resto.to_string())
}

#[cfg(test)]
mod testes_do_caminho {
    use super::sem_prefixo_do_windows as sem;

    #[test]
    fn tira_o_prefixo_so_quando_da() {
        assert_eq!(sem(r"\\?\C:\a\b.gandr").as_deref(), Some(r"C:\a\b.gandr"));
        assert_eq!(sem(r"\\?\UNC\s\x").as_deref(), Some(r"\\s\x"));
        assert_eq!(sem(r"C:\a"), None);
        assert_eq!(sem("/tmp/a"), None);
    }
}
