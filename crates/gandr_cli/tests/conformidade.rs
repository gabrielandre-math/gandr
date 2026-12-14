//! Suíte de conformidade: cada `conformidade/**/NOME.gandr` roda e é comparado com
//!
//! - `NOME.saida`: o que o programa deve escrever (obrigatório, pode ser vazio);
//! - `NOME.entrada`: o que o programa lê (opcional);
//! - `NOME.erros`: os diagnósticos exatos, como o terminal os mostra sem cores (opcional;
//!   se não existir, o programa precisa rodar sem erro).
//!
//! Pastas que começam com `_` guardam módulos importados pelos programas e não rodam sozinhas.
//!
//! Uma primeira linha `// passos: N` limita a execução a N instruções.
//!
//! Para regravar os arquivos esperados depois de uma mudança intencional:
//! `GANDR_ATUALIZAR=1 cargo test -p gandr_cli --test conformidade` (e revise o diff).

use gandr_diagnosticos::Estilo;
use std::path::{Path, PathBuf};

fn programas(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut entradas: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            if p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('_'))
            {
                continue;
            }
            programas(&p, saida);
        } else if p.extension().is_some_and(|e| e == "gandr") {
            saida.push(p);
        }
    }
}

fn ler(p: &Path) -> Option<String> {
    std::fs::read_to_string(p)
        .ok()
        .map(|t| t.replace("\r\n", "\n"))
}

#[test]
fn conformidade() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    let mut lista = Vec::new();
    programas(&raiz, &mut lista);
    assert!(
        lista.len() >= 100,
        "a fase 2 pede pelo menos 300 programas de conformidade, há {}",
        lista.len()
    );
    let atualizar = std::env::var_os("GANDR_ATUALIZAR").is_some();
    let mut falhas = Vec::new();
    for p in &lista {
        let texto = ler(p).unwrap();
        let entrada = ler(&p.with_extension("entrada")).unwrap_or_default();
        // `// passos: N` na primeira linha limita a execução (para testar laços infinitos)
        let passos = texto
            .lines()
            .next()
            .and_then(|l| l.trim().strip_prefix("// passos:"))
            .and_then(|n| n.trim().parse().ok())
            .unwrap_or(200_000_000);
        let r = gandr_cli::rodar_arquivo(p, &entrada, Some(passos));
        let erros = r.renderizar(Estilo::Simples);
        let caminho_saida = p.with_extension("saida");
        let caminho_erros = p.with_extension("erros");
        if atualizar {
            std::fs::write(&caminho_saida, &r.saida).unwrap();
            if erros.is_empty() {
                let _ = std::fs::remove_file(&caminho_erros);
            } else {
                std::fs::write(&caminho_erros, &erros).unwrap();
            }
            continue;
        }
        let esperado =
            ler(&caminho_saida).unwrap_or_else(|| panic!("falta {}", caminho_saida.display()));
        let erros_esperados = ler(&caminho_erros).unwrap_or_default();
        let rel = p.strip_prefix(&raiz).unwrap_or(p).display().to_string();
        if r.saida != esperado {
            falhas.push(format!(
                "{rel}: saída diferente\n--- esperado ---\n{esperado}\n--- obtido ---\n{}",
                r.saida
            ));
        }
        if erros != erros_esperados {
            falhas.push(format!("{rel}: diagnósticos diferentes\n--- esperado ---\n{erros_esperados}\n--- obtido ---\n{erros}"));
        }
    }
    if !falhas.is_empty() {
        panic!(
            "{} de {} programas falharam:\n\n{}",
            falhas.len(),
            lista.len(),
            falhas.join("\n\n")
        );
    }
}
