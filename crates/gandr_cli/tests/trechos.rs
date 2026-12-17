//! Os trechos prontos (snippets) da extensão do VS Code ficam separados por
//! nível em `editores/vscode/snippets/<nível>.json`. Cada trecho, com o texto
//! padrão dos marcadores, precisa compilar no nível do arquivo e ser recusado
//! no nível de baixo (senão ele está no arquivo errado).

use gandr_cli::json::Json;
use std::path::{Path, PathBuf};
use std::process::Command;

const NIVEIS: [&str; 5] = [
    "algoritmos1",
    "algoritmos2",
    "poo",
    "estruturas",
    "completo",
];

fn pasta_dos_trechos() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../editores/vscode/snippets")
}

/// Troca os marcadores (`${1:padrão}`, `${2}`, `$0`, `${1|a,b|}`) pelo texto padrão.
fn expandir(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    expandir_ate(&cs, &mut i, false)
}

fn expandir_ate(cs: &[char], i: &mut usize, dentro: bool) -> String {
    let mut saida = String::new();
    while *i < cs.len() {
        let c = cs[*i];
        if dentro && c == '}' {
            *i += 1;
            return saida;
        }
        if c == '$' && *i + 1 < cs.len() {
            if cs[*i + 1].is_ascii_digit() {
                *i += 1;
                while *i < cs.len() && cs[*i].is_ascii_digit() {
                    *i += 1;
                }
                continue;
            }
            if cs[*i + 1] == '{' {
                *i += 2;
                while *i < cs.len() && cs[*i].is_ascii_digit() {
                    *i += 1;
                }
                match cs.get(*i) {
                    Some(':') => {
                        *i += 1;
                        saida.push_str(&expandir_ate(cs, i, true));
                    }
                    Some('|') => {
                        *i += 1;
                        let mut primeira = String::new();
                        while *i < cs.len() && cs[*i] != ',' && cs[*i] != '|' {
                            primeira.push(cs[*i]);
                            *i += 1;
                        }
                        while *i < cs.len() && cs[*i] != '}' {
                            *i += 1;
                        }
                        *i += 1;
                        saida.push_str(&primeira);
                    }
                    _ => *i += 1,
                }
                continue;
            }
        }
        if c == '\\' && *i + 1 < cs.len() {
            saida.push(cs[*i + 1]);
            *i += 2;
            continue;
        }
        saida.push(c);
        *i += 1;
    }
    saida
}

fn verifica(dir: &Path, nome: &str, nivel: &str, codigo: &str) -> (bool, String) {
    let arquivo = dir.join(format!("{nome}.gandr"));
    std::fs::write(&arquivo, format!("#nível {nivel}\n{codigo}")).unwrap();
    let s = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(["verificar", arquivo.to_str().unwrap()])
        .output()
        .unwrap();
    (
        s.status.success(),
        String::from_utf8_lossy(&s.stdout).to_string() + &String::from_utf8_lossy(&s.stderr),
    )
}

#[test]
fn expandir_marcadores() {
    assert_eq!(
        expandir("f(${1:x}) { ${0:retorna ${1:x}} }"),
        "f(x) { retorna x }"
    );
    assert_eq!(expandir("${1|a,b|} $0${2}"), "a ");
    assert_eq!(expandir("escreva(${1:\\\"oi\\\"})"), "escreva(\"oi\")");
}

#[test]
fn trechos_compilam_no_proprio_nivel() {
    let dir = std::env::temp_dir().join(format!("gandr-trechos-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut total = 0;
    let mut vistos = std::collections::HashSet::new();
    for (k, nivel) in NIVEIS.iter().enumerate() {
        let caminho = pasta_dos_trechos().join(format!("{nivel}.json"));
        let Ok(texto) = std::fs::read_to_string(&caminho) else {
            continue;
        };
        let Json::Objeto(trechos) = Json::ler(&texto).unwrap() else {
            panic!("{nivel}.json não é um objeto");
        };
        for (nome, t) in &trechos {
            assert!(vistos.insert(nome.clone()), "trecho repetido: {nome}");
            assert!(
                t.obter("description").and_then(Json::texto).is_some(),
                "{nome} sem descrição"
            );
            let corpo: Vec<&str> = t
                .obter("body")
                .and_then(Json::lista)
                .unwrap()
                .iter()
                .map(|l| l.texto().unwrap())
                .collect();
            let corpo = expandir(&corpo.join("\n"));
            if corpo.starts_with("#nível") {
                continue;
            }
            let contexto: Vec<&str> = t
                .obter("contexto")
                .and_then(Json::lista)
                .unwrap_or(&[])
                .iter()
                .map(|l| l.texto().unwrap())
                .collect();
            // `depois`: o que fecha o trecho, para um membro de classe
            let depois: Vec<&str> = t
                .obter("depois")
                .and_then(Json::lista)
                .unwrap_or(&[])
                .iter()
                .map(|l| l.texto().unwrap())
                .collect();
            let codigo = format!("{}\n{corpo}\n{}\n", contexto.join("\n"), depois.join("\n"));
            let arquivo = format!("t{total}");
            let (ok, saida) = verifica(&dir, &arquivo, nivel, &codigo);
            assert!(
                ok,
                "o trecho `{nome}` não compila em {nivel}:\n{codigo}\n{saida}"
            );
            if k > 0 {
                let abaixo = NIVEIS[k - 1];
                let (ok, saida) = verifica(&dir, &arquivo, abaixo, &codigo);
                assert!(
                    !ok && saida.contains("E2050"),
                    "o trecho `{nome}` já vale em {abaixo}; mude-o para {abaixo}.json:\n{saida}"
                );
            }
            total += 1;
        }
    }
    assert!(total >= 25, "só {total} trechos");
}
