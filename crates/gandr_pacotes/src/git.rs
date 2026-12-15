//! O Git, pelo comando `git` do sistema: cópias espelho dos repositórios
//! em `~/.gandr/git/repos/` e o conteúdo de um commit pelo `git archive`.
//! Nada é enviado: só `clone`, `fetch`, `rev-parse` e `archive`.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::arquivo::{self, Arquivos};
use crate::manifesto::RefGit;

/// Roda o `git` e devolve a saída padrão.
fn rodar(args: &[&str]) -> Result<Vec<u8>, String> {
    let saida = Command::new("git")
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                "o comando `git` não foi encontrado; instale o Git para usar dependências do GitHub"
                    .to_string()
            } else {
                format!("não consegui rodar o git: {e}")
            }
        })?;
    if !saida.status.success() {
        let erro = String::from_utf8_lossy(&saida.stderr).trim().to_string();
        return Err(format!("o git falhou ({}): {erro}", args.join(" ")));
    }
    Ok(saida.stdout)
}

/// Repositórios espelho guardados na casa do Gandr.
pub struct Git {
    pub pasta: PathBuf,
}

impl Git {
    pub fn novo(casa: &Path) -> Git {
        Git {
            pasta: casa.join("git").join("repos"),
        }
    }

    fn espelho_de(&self, url: &str) -> PathBuf {
        let nome = url
            .trim_end_matches('/')
            .trim_end_matches(".git")
            .rsplit(['/', '\\', ':'])
            .next()
            .unwrap_or("repo")
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect::<String>();
        let soma = crate::soma::sha256(url.as_bytes());
        self.pasta.join(format!("{nome}-{}", &soma[..12]))
    }

    /// A cópia espelho de `url` (clona na primeira vez).
    pub fn espelho(&self, url: &str) -> Result<PathBuf, String> {
        let destino = self.espelho_de(url);
        if !destino.join("HEAD").exists() {
            std::fs::create_dir_all(&self.pasta)
                .map_err(|e| format!("não consegui criar {}: {e}", self.pasta.display()))?;
            let d = destino.to_string_lossy().to_string();
            rodar(&["clone", "--bare", "--quiet", url, &d])
                .map_err(|e| format!("não consegui baixar {url}: {e}"))?;
        }
        Ok(destino)
    }

    /// Busca as novidades do repositório de origem.
    pub fn buscar_novidades(&self, espelho: &Path) -> Result<(), String> {
        let d = espelho.to_string_lossy().to_string();
        rodar(&[
            "--git-dir",
            &d,
            "fetch",
            "--quiet",
            "--force",
            "--tags",
            "origin",
            "+refs/heads/*:refs/heads/*",
        ])
        .map(|_| ())
    }

    fn rev_parse(espelho: &Path, referencia: &str) -> Option<String> {
        let d = espelho.to_string_lossy().to_string();
        let alvo = format!("{referencia}^{{commit}}");
        rodar(&["--git-dir", &d, "rev-parse", "--verify", "--quiet", &alvo])
            .ok()
            .map(|b| String::from_utf8_lossy(&b).trim().to_string())
            .filter(|c| !c.is_empty())
    }

    /// O commit de uma referência; busca novidades se não achar (ou se
    /// `atualizar` e a referência não for um commit fixo).
    pub fn commit(
        &self,
        url: &str,
        referencia: &RefGit,
        atualizar: bool,
    ) -> Result<(PathBuf, String), String> {
        let espelho = self.espelho(url)?;
        let alvo = referencia.para_git();
        let fixo = matches!(referencia, RefGit::Commit(_));
        if !atualizar || fixo {
            if let Some(c) = Git::rev_parse(&espelho, &alvo) {
                return Ok((espelho, c));
            }
        }
        self.buscar_novidades(&espelho)
            .map_err(|e| format!("não consegui atualizar {url}: {e}"))?;
        Git::rev_parse(&espelho, &alvo)
            .map(|c| (espelho, c))
            .ok_or_else(|| format!("{url} não tem {}", referencia.descricao()))
    }

    /// Os arquivos de um commit (só os que entram num pacote).
    pub fn arquivos(&self, espelho: &Path, commit: &str) -> Result<Arquivos, String> {
        let d = espelho.to_string_lossy().to_string();
        let tar = rodar(&["--git-dir", &d, "archive", "--format=tar", commit])?;
        Ok(arquivo::filtrar(arquivo::ler_tar(&tar)?))
    }

    /// Os arquivos de um commit já guardado no espelho, sem buscar nada.
    pub fn commit_guardado(&self, url: &str, commit: &str) -> Option<PathBuf> {
        let espelho = self.espelho_de(url);
        Git::rev_parse(&espelho, commit).map(|_| espelho)
    }
}
