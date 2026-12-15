//! `gandr livro`: o livro-texto (docs/livro) embutido no binário.
//!
//! `gandr livro` lista os capítulos; `gandr livro 7`, `gandr livro vetores` ou
//! `gandr livro A` mostra um capítulo; `gandr livro buscar termo` lista os
//! capítulos que falam do termo.

use std::process::ExitCode;

/// (arquivo, texto) de cada capítulo, na ordem do índice.
macro_rules! capitulos {
    ($($nome:literal),* $(,)?) => {
        &[$(($nome, include_str!(concat!("../../../../docs/livro/", $nome)))),*]
    };
}

pub const CAPITULOS: &[(&str, &str)] = capitulos![
    "01-variaveis.md",
    "02-tipos-e-operadores.md",
    "03-entrada-e-saida.md",
    "04-condicionais.md",
    "05-lacos.md",
    "06-funcoes.md",
    "07-vetores.md",
    "08-matrizes.md",
    "09-textos.md",
    "10-dicionarios-conjuntos-e-tuplas.md",
    "11-recursao.md",
    "12-ordenacao-e-busca.md",
    "13-complexidade.md",
    "14-classes-e-objetos.md",
    "15-encapsulamento.md",
    "16-heranca.md",
    "17-polimorfismo.md",
    "18-interfaces.md",
    "19-genericos.md",
    "20-excecoes.md",
    "21-padroes-de-projeto.md",
    "22-solid.md",
    "23-diagramas.md",
    "24-listas-ligadas.md",
    "25-pilhas-e-filas.md",
    "26-arvores.md",
    "27-heaps.md",
    "28-tabelas-hash.md",
    "29-grafos.md",
    "A-instalacao.md",
    "B-editor-web.md",
    "C-vscode.md",
    "D-mensagens-de-erro.md",
    "E-niveis.md",
    "F-corretor.md",
    "G-traducao.md",
    "H-pacotes.md",
];

/// O título do capítulo: a primeira linha que começa com `# `.
pub fn titulo(texto: &str) -> &str {
    texto
        .lines()
        .find_map(|l| l.strip_prefix("# "))
        .unwrap_or("")
        .trim()
}

/// O identificador curto: "7" para 07-vetores.md, "A" para A-instalacao.md.
pub fn identificador(arquivo: &str) -> String {
    let prefixo = arquivo.split('-').next().unwrap_or("");
    prefixo.trim_start_matches('0').to_string()
}

fn sem_acentos(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// O capítulo pedido pelo número, pela letra do apêndice ou por parte do nome.
pub fn procurar(pedido: &str) -> Option<(&'static str, &'static str)> {
    let p = sem_acentos(pedido.trim());
    let p = p.trim_start_matches('0');
    CAPITULOS
        .iter()
        .copied()
        .find(|(a, _)| identificador(a).eq_ignore_ascii_case(p))
        .or_else(|| {
            CAPITULOS
                .iter()
                .copied()
                .find(|(a, t)| a.contains(p) || sem_acentos(titulo(t)).contains(p))
        })
}

fn listar() {
    println!(
        "Livro-texto do Gandr (docs/livro). Use `gandr livro <número>` para ler um capítulo.\n"
    );
    let partes = [
        ("1", "Parte I. Algoritmos 1"),
        ("7", "Parte II. Algoritmos 2"),
        ("14", "Parte III. Programação Orientada a Objetos"),
        ("24", "Parte IV. Estruturas de Dados"),
        ("A", "Apêndices"),
    ];
    for (a, t) in CAPITULOS {
        let id = identificador(a);
        if let Some((_, parte)) = partes.iter().find(|(p, _)| *p == id) {
            println!("{parte}");
        }
        println!("  {id:>2}  {}", titulo(t));
    }
}

pub fn cmd_livro(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        None | Some("--listar") | Some("listar") => {
            listar();
            ExitCode::SUCCESS
        }
        Some("buscar") => {
            let termo = args[1..].join(" ");
            if termo.trim().is_empty() {
                eprintln!("erro: diga o que buscar, por exemplo: gandr livro buscar recursão");
                return ExitCode::from(64);
            }
            let alvo = sem_acentos(&termo);
            let mut achou = false;
            for (a, t) in CAPITULOS {
                let n = sem_acentos(t).matches(&alvo).count();
                if n > 0 {
                    achou = true;
                    let vezes = if n == 1 { "vez" } else { "vezes" };
                    println!("  {:>2}  {} ({n} {vezes})", identificador(a), titulo(t));
                }
            }
            if !achou {
                println!("nenhum capítulo fala de \"{termo}\"");
            }
            ExitCode::SUCCESS
        }
        Some(pedido) => match procurar(pedido) {
            Some((_, texto)) => {
                print!("{texto}");
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("erro: não achei o capítulo \"{pedido}\". Veja a lista com: gandr livro");
                ExitCode::from(64)
            }
        },
    }
}
