//! A gramática formal (gramatica/gandr.ebnf, gerada por editores/gerar-ebnf.js)
//! cita todas as palavras reservadas do analisador léxico.

use gandr_sintaxe::token::palavra_reservada;
use std::collections::HashSet;

fn sem_acento(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Textos entre aspas duplas de um trecho (sem contar `'"'`).
fn literais(t: &str) -> Vec<&str> {
    let mut v = Vec::new();
    let mut resto = t;
    while let Some(i) = resto.find('"') {
        if resto[..i].ends_with('\'') {
            resto = &resto[i + 1..];
            continue;
        }
        let depois = &resto[i + 1..];
        let Some(j) = depois.find('"') else { break };
        v.push(&depois[..j]);
        resto = &depois[j + 1..];
    }
    v
}

#[test]
fn gramatica_cita_todas_as_palavras_reservadas() {
    let ebnf = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../gramatica/gandr.ebnf"
    ))
    .expect("gramatica/gandr.ebnf");
    let citadas: HashSet<String> = literais(&ebnf).into_iter().map(sem_acento).collect();
    let fonte = include_str!("../src/token.rs");
    let inicio = fonte.find("pub fn palavra_reservada").expect("função");
    let corpo = &fonte[inicio..];
    let corpo = &corpo[..corpo.find("\n}\n").expect("fim da função")];
    let mut conferidas = 0;
    let mut faltam = Vec::new();
    for w in literais(corpo) {
        if w.is_empty() || !w.chars().all(char::is_alphabetic) || palavra_reservada(w).is_none() {
            continue;
        }
        conferidas += 1;
        if !citadas.contains(&sem_acento(w)) {
            faltam.push(w);
        }
    }
    assert!(conferidas > 60, "só {conferidas} palavras conferidas");
    assert!(
        faltam.is_empty(),
        "palavras reservadas fora de gramatica/gandr.ebnf: {faltam:?} (mude grammar.js e rode node editores/gerar-ebnf.js)"
    );
}
