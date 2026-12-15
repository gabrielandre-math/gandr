//! Gera um diagrama de um arquivo: `cargo run --example gerar -- arquivo.gandr classes|fluxo svg|mermaid|plantuml [função]`.

use gandr_diagramas::{diagrama_classes, fluxograma, Formato};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("uso: gerar arquivo.gandr classes|fluxo svg|mermaid|plantuml [função]");
        std::process::exit(2);
    }
    let fonte = std::fs::read_to_string(&args[1]).expect("arquivo legível");
    let r = gandr_sintaxe::analisar(&fonte);
    let formato = Formato::de_nome(&args[3]).expect("formato conhecido");
    let saida = if args[2] == "classes" {
        diagrama_classes(&r.programa, formato)
    } else {
        match fluxograma(&r.programa, args.get(4).map(|s| s.as_str()), formato) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    };
    print!("{saida}");
}
