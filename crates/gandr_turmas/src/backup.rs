//! A cópia diária: uma pasta por dia (`gandr-2026-12-17`) com o banco
//! inteiro (`turmas.sqlite`, feito com `VACUUM INTO`, que dá uma cópia
//! consistente sem parar o servidor) e os exercícios criados pelo painel
//! (`exercicios/`). As cópias mais velhas que `manter` saem.
//!
//! Para voltar uma cópia: pare o servidor, ponha o `turmas.sqlite` e a pasta
//! `exercicios` da cópia na pasta `dados` e suba o servidor de novo.

use crate::banco::{erro, Banco};
use crate::config::BackupConfig;
use crate::json::Json;
use crate::tempo;
use std::path::{Path, PathBuf};

const PREFIXO: &str = "gandr-";

impl Banco {
    /// Uma cópia consistente do banco num arquivo novo.
    pub fn copiar_para(&self, arquivo: &Path) -> Result<(), String> {
        let destino = arquivo
            .to_str()
            .ok_or("o caminho do backup precisa ser UTF-8")?;
        self.c()
            .execute("VACUUM INTO ?1", [destino])
            .map(|_| ())
            .map_err(erro)
    }

    /// Se o banco responde (para a página de saúde).
    pub fn responde(&self) -> bool {
        self.c()
            .query_row("SELECT 1", [], |r| r.get::<_, i64>(0))
            .is_ok()
    }
}

fn copiar_pasta(de: &Path, para: &Path) -> Result<u64, String> {
    let mut total = 0;
    std::fs::create_dir_all(para).map_err(|e| format!("{}: {e}", para.display()))?;
    for item in std::fs::read_dir(de).map_err(|e| format!("{}: {e}", de.display()))? {
        let item = item.map_err(|e| e.to_string())?;
        let tipo = item.file_type().map_err(|e| e.to_string())?;
        let alvo = para.join(item.file_name());
        if tipo.is_dir() {
            total += copiar_pasta(&item.path(), &alvo)?;
        } else if tipo.is_file() {
            total += std::fs::copy(item.path(), &alvo)
                .map_err(|e| format!("{}: {e}", item.path().display()))?;
        }
    }
    Ok(total)
}

fn tamanho(p: &Path) -> u64 {
    match std::fs::metadata(p) {
        Ok(m) if m.is_dir() => std::fs::read_dir(p)
            .map(|l| l.filter_map(Result::ok).map(|i| tamanho(&i.path())).sum())
            .unwrap_or(0),
        Ok(m) => m.len(),
        Err(_) => 0,
    }
}

/// As cópias prontas, da mais nova para a mais velha.
pub fn copias(pasta: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(pasta)
        .map(|l| {
            l.filter_map(Result::ok)
                .map(|i| i.path())
                .filter(|p| {
                    p.is_dir()
                        && p.file_name()
                            .and_then(|n| n.to_str())
                            .is_some_and(|n| n.starts_with(PREFIXO) && !n.ends_with(".parcial"))
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v.reverse();
    v
}

/// A pasta da cópia de um dia.
pub fn pasta_do_dia(c: &BackupConfig, agora: i64) -> PathBuf {
    c.pasta.join(format!("{PREFIXO}{}", tempo::dia(agora)))
}

/// Faz a cópia de hoje (substitui a de hoje, se já houver) e apaga as que
/// passam de `manter`. Devolve a pasta da cópia.
pub fn fazer(b: &Banco, dados: &Path, c: &BackupConfig, agora: i64) -> Result<PathBuf, String> {
    let final_ = pasta_do_dia(c, agora);
    let parcial = final_.with_extension("parcial");
    let _ = std::fs::remove_dir_all(&parcial);
    std::fs::create_dir_all(&parcial)
        .map_err(|e| format!("não consegui criar {}: {e}", parcial.display()))?;
    let feito = (|| {
        b.copiar_para(&parcial.join("turmas.sqlite"))?;
        let exercicios = dados.join("exercicios");
        if exercicios.is_dir() {
            copiar_pasta(&exercicios, &parcial.join("exercicios"))?;
        }
        Ok::<_, String>(())
    })();
    if let Err(e) = feito {
        let _ = std::fs::remove_dir_all(&parcial);
        return Err(e);
    }
    let _ = std::fs::remove_dir_all(&final_);
    std::fs::rename(&parcial, &final_)
        .map_err(|e| format!("não consegui renomear {}: {e}", parcial.display()))?;
    for velha in copias(&c.pasta).into_iter().skip(c.manter) {
        let _ = std::fs::remove_dir_all(velha);
    }
    Ok(final_)
}

/// Se já passou da hora e a cópia de hoje ainda não existe.
pub fn na_hora(c: &BackupConfig, agora: i64) -> bool {
    let hora = agora.rem_euclid(86_400) / 3600;
    hora >= c.hora_utc && !pasta_do_dia(c, agora).exists()
}

/// A última cópia, para a página de saúde.
pub fn ultima(c: &BackupConfig) -> Json {
    match copias(&c.pasta).first() {
        Some(p) => Json::objeto()
            .com(
                "nome",
                p.file_name().and_then(|n| n.to_str()).unwrap_or_default(),
            )
            .com("bytes", tamanho(p) as i64)
            .com("copias", copias(&c.pasta).len() as i64),
        None => Json::Nulo,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn copia_por_dia_e_apaga_as_velhas() {
        let raiz = std::env::temp_dir().join(format!(
            "gandr-backup-{}",
            crate::aleatorio::identificador(6).unwrap()
        ));
        let dados = raiz.join("dados");
        std::fs::create_dir_all(dados.join("exercicios/turma-1/soma")).unwrap();
        std::fs::write(dados.join("exercicios/turma-1/soma/exercicio.toml"), "x").unwrap();
        let b = Banco::abrir_dados(&dados).unwrap();
        b.criar_conta("Ana Lima", "ana@escola.br", "professor", None, 0)
            .unwrap();
        let c = BackupConfig {
            pasta: raiz.join("copias"),
            hora_utc: 6,
            manter: 2,
        };
        let dia = 86_400;
        assert!(!na_hora(&c, 5 * 3600));
        assert!(na_hora(&c, 6 * 3600));
        for d in 0..3 {
            fazer(&b, &dados, &c, d * dia + 7 * 3600).unwrap();
        }
        assert!(!na_hora(&c, 2 * dia + 8 * 3600));
        let v = copias(&c.pasta);
        assert_eq!(v.len(), 2);
        assert!(v[0].ends_with("gandr-1970-01-03"));
        assert!(v[0].join("exercicios/turma-1/soma/exercicio.toml").exists());
        let copia = Banco::abrir(&v[0].join("turmas.sqlite")).unwrap();
        assert!(copia.conta_por_email("ana@escola.br").is_some());
        let u = ultima(&c);
        assert_eq!(
            u.obter("nome").and_then(Json::texto),
            Some("gandr-1970-01-03")
        );
        assert_eq!(u.obter("copias").and_then(Json::inteiro), Some(2));
        let _ = std::fs::remove_dir_all(&raiz);
    }
}
