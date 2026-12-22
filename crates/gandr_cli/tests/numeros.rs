//! Os números que o README, o guia de recursos e o site mostram são contados
//! aqui. Quando um muda, o teste diz onde está o número velho;
//! `GANDR_ATUALIZAR=1 cargo test -p gandr_cli --test numeros` troca todos.

use std::path::{Path, PathBuf};

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Arquivos da pasta (e das de dentro) que passam no filtro.
fn contar(pasta: &Path, filtro: &dyn Fn(&Path) -> bool) -> usize {
    std::fs::read_dir(pasta)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .map(|p| {
            if p.is_dir() {
                contar(&p, filtro)
            } else {
                filtro(&p) as usize
            }
        })
        .sum()
}

fn extensao(p: &Path, e: &str) -> bool {
    p.extension().is_some_and(|x| x == e)
}

/// Troca o número entre `antes` e `depois`; devolve o que estava lá.
fn trocar(texto: &mut String, antes: &str, depois: &str, novo: usize) -> Option<String> {
    let mut de = 0;
    while let Some(i) = texto[de..].find(antes) {
        let ini = de + i + antes.len();
        let fim = ini
            + texto[ini..]
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(0);
        if fim > ini && texto[fim..].starts_with(depois) {
            let velho = texto[ini..fim].to_string();
            texto.replace_range(ini..fim, &novo.to_string());
            return Some(velho);
        }
        de = ini;
    }
    None
}

#[test]
fn numeros_publicados_estao_em_dia() {
    let raiz = raiz();
    let programas = contar(&raiz.join("conformidade"), &|p| extensao(p, "saida"));
    let codigos = gandr_diagnosticos::CODIGOS.len();
    let livro = raiz.join("docs/livro");
    let capitulos = contar(&livro, &|p| {
        p.file_name().is_some_and(|n| {
            n.to_string_lossy()
                .starts_with(|c: char| c.is_ascii_digit())
        })
    });
    let mut exemplos = 0;
    for e in std::fs::read_dir(&livro).unwrap().flatten() {
        let t = std::fs::read_to_string(e.path()).unwrap();
        exemplos += t.lines().filter(|l| l.starts_with("```gandr")).count();
    }
    let exercicios = contar(&raiz.join("exercicios"), &|p| {
        p.file_name().is_some_and(|n| n == "exercicio.toml")
    });

    let l = |antes: &str, depois: &str, n: usize| (antes.to_string(), depois.to_string(), n);
    let no_site = |chave: &str, n: usize| {
        let antes = format!("data-numero=\"{chave}\" data-contar=\"");
        [
            l(&antes, "\">", n),
            // o mesmo número no texto, para quem abre a página sem JavaScript
            l(&format!("{antes}{n}\">"), "<", n),
        ]
    };
    let lugares = [
        (
            "README.md",
            vec![
                l("conformidade-", "%20programas", programas),
                l("alt=\"", " programas de conformidade", programas),
                l("| **", "** | programas de conformidade", programas),
                l("(conformidade): ", " programas", programas),
                l("| **", "** | códigos de erro", codigos),
                l("| **", "** | capítulos", capitulos),
                l("livro-texto, com ", " exemplos testados", exemplos),
                l("| **", "** | exercícios", exercicios),
                l("(exercicios/LEIA-ME.md): ", " exercícios", exercicios),
            ],
        ),
        (
            "docs/recursos.md",
            vec![
                l("São ", " códigos catalogados", codigos),
                l("Hoje a suíte tem ", " programas", programas),
                l("o livro roda os seus ", " exemplos", exemplos),
            ],
        ),
        (
            "site/index.html",
            [
                no_site("programas", programas),
                no_site("codigos", codigos),
                no_site("capitulos", capitulos),
                no_site("exercicios", exercicios),
            ]
            .concat(),
        ),
    ];
    let atualizar = std::env::var_os("GANDR_ATUALIZAR").is_some();
    let mut falhas = Vec::new();
    for (arquivo, numeros) in lugares {
        let caminho = raiz.join(arquivo);
        let mut texto = std::fs::read_to_string(&caminho).unwrap();
        for (antes, depois, n) in numeros {
            match trocar(&mut texto, &antes, &depois, n) {
                Some(velho) if velho == n.to_string() => {}
                Some(velho) if !atualizar => {
                    falhas.push(format!("{arquivo}: `{antes}{velho}{depois}` agora é {n}"))
                }
                Some(_) => {}
                None => falhas.push(format!("{arquivo}: não achei `{antes}N{depois}`")),
            }
        }
        if atualizar {
            std::fs::write(&caminho, texto).unwrap();
        }
    }
    assert!(
        falhas.is_empty(),
        "números velhos (GANDR_ATUALIZAR=1 troca):\n{}",
        falhas.join("\n")
    );
}
