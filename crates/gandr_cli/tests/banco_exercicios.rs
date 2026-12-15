//! O banco de exercícios de `exercicios/`: cada gabarito do professor tira 10
//! no corretor, e cada resposta errada de `professor/erradas/` é recusada pelo
//! motivo anotado na primeira linha (`// espera: trecho do relatório`).

use gandr_cli::corretor;
use gandr_cli::exercicio::Exercicio;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn exercicios(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut entradas: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n == "professor") {
                continue;
            }
            if p.join("exercicio.toml").is_file() {
                saida.push(p);
            } else {
                exercicios(&p, saida);
            }
        }
    }
}

fn todos() -> Vec<PathBuf> {
    let mut v = Vec::new();
    exercicios(&raiz().join("exercicios"), &mut v);
    v
}

#[test]
fn quantidades_por_disciplina() {
    let mut por: BTreeMap<String, usize> = BTreeMap::new();
    let base = raiz().join("exercicios");
    for p in todos() {
        let disciplina = p
            .strip_prefix(&base)
            .unwrap()
            .components()
            .next()
            .unwrap()
            .as_os_str()
            .to_string_lossy()
            .to_string();
        *por.entry(disciplina).or_default() += 1;
    }
    let minimos = [
        ("algoritmos1", 40),
        ("algoritmos2", 30),
        ("poo", 25),
        ("estruturas", 25),
    ];
    for (d, m) in minimos {
        let n = por.get(d).copied().unwrap_or(0);
        assert!(n >= m, "{d} tem {n} exercícios, o mínimo é {m}");
    }
    let total: usize = por.values().sum();
    assert!(total >= 120, "o banco tem {total} exercícios");
}

#[test]
fn cada_exercicio_tem_testes_publicos_e_ocultos_e_gabarito() {
    for p in todos() {
        let ex = Exercicio::ler(&p.join("exercicio.toml"))
            .unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        assert!(ex.nivel.is_some(), "{}: falta o nível", p.display());
        assert!(
            ex.testes.iter().any(|t| !t.oculto),
            "{}: nenhum teste público",
            p.display()
        );
        assert!(
            ex.testes.iter().any(|t| t.oculto),
            "{}: nenhum teste oculto",
            p.display()
        );
        assert!(
            p.join("professor/gabarito.gandr").is_file(),
            "{}: falta professor/gabarito.gandr",
            p.display()
        );
    }
}

#[test]
fn gabaritos_tiram_dez_e_erradas_sao_recusadas() {
    let mut falhas = Vec::new();
    let mut erradas = 0;
    let lista = todos();
    for p in &lista {
        let rel = p.strip_prefix(raiz()).unwrap().display().to_string();
        let ex = Exercicio::ler(&p.join("exercicio.toml")).unwrap();
        let c = corretor::corrigir_resposta(&ex, &p.join("professor/gabarito.gandr"));
        if c.nota < 10.0 {
            falhas.push(format!(
                "{rel}: o gabarito tirou {}\n{}",
                c.nota,
                corretor::relatorio(&ex, &c)
            ));
        }
        let dir = p.join("professor/erradas");
        let Ok(ler) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut arquivos: Vec<PathBuf> = ler.map(|e| e.unwrap().path()).collect();
        arquivos.sort();
        for a in arquivos {
            if a.extension().is_none_or(|e| e != "gandr") {
                continue;
            }
            erradas += 1;
            let texto = std::fs::read_to_string(&a).unwrap();
            let espera = texto
                .lines()
                .next()
                .and_then(|l| l.strip_prefix("// espera: "))
                .unwrap_or_else(|| panic!("{}: falta `// espera:` na linha 1", a.display()))
                .to_string();
            let c = corretor::corrigir_resposta(&ex, &a);
            let relatorio = corretor::relatorio(&ex, &c);
            let nome = a.file_name().unwrap().to_string_lossy();
            if c.nota >= 10.0 {
                falhas.push(format!("{rel}/{nome}: a resposta errada tirou 10"));
            } else if !relatorio.contains(&espera) {
                falhas.push(format!(
                    "{rel}/{nome}: o relatório não diz `{espera}`\n{relatorio}"
                ));
            }
        }
    }
    assert!(erradas >= 120, "só {erradas} respostas erradas");
    assert!(
        falhas.is_empty(),
        "{} problemas no banco:\n\n{}",
        falhas.len(),
        falhas.join("\n\n")
    );
}

#[test]
fn pastas_citadas_no_livro_existem() {
    let livro = raiz().join("docs/livro");
    let mut faltam = Vec::new();
    for e in std::fs::read_dir(&livro).unwrap() {
        let p = e.unwrap().path();
        if p.extension().is_none_or(|x| x != "md") {
            continue;
        }
        let texto = std::fs::read_to_string(&p).unwrap();
        for (i, _) in texto.match_indices("`exercicios/") {
            let resto = &texto[i + 1..];
            let fim = resto.find('`').unwrap();
            let caminho = resto[..fim].trim_end_matches('/');
            if !raiz().join(caminho).is_dir() {
                faltam.push(format!("{}: {caminho}", p.display()));
            }
        }
    }
    assert!(
        faltam.is_empty(),
        "pastas citadas e ausentes:\n{}",
        faltam.join("\n")
    );
}
