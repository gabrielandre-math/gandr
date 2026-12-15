//! Todo programa de `exemplos/` (subpastas incluídas) precisa rodar, ou falhar de
//! propósito se o nome começar com `erro_`. Assim o README nunca mostra código quebrado.
//! Os módulos de um projeto (como `exemplos/poo/escola/`) também rodam sozinhos.
//! As pastas `respostas/` dos exercícios ficam de fora: são respostas de alunos
//! fictícios, várias erradas de propósito, para o corretor (`tests/corretor.rs`).

use std::fs;
use std::path::{Path, PathBuf};

fn programas(dir: &Path, saida: &mut Vec<PathBuf>) {
    for entrada in fs::read_dir(dir).expect("a pasta existe") {
        let p = entrada.unwrap().path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "respostas") {
                continue;
            }
            programas(&p, saida);
        } else if p.extension().and_then(|e| e.to_str()) == Some("gandr") {
            saida.push(p);
        }
    }
}

#[test]
fn exemplos_rodam() {
    let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos");
    let mut lista = Vec::new();
    programas(&pasta, &mut lista);
    lista.sort();
    for caminho in &lista {
        let nome = caminho.file_name().unwrap().to_string_lossy().to_string();
        let rodada = gandr_cli::rodar_arquivo(caminho, "3\n7\n8\n9\n", Some(50_000_000));
        if nome.starts_with("erro_") {
            assert!(!rodada.ok(), "{nome} deveria mostrar um erro");
        } else {
            assert!(
                rodada.ok(),
                "{} falhou:\n{}",
                caminho.display(),
                rodada.renderizar(gandr_diagnosticos::Estilo::Simples)
            );
        }
    }
    assert!(
        lista.len() >= 20,
        "esperava ao menos 20 exemplos, achei {}",
        lista.len()
    );
}
