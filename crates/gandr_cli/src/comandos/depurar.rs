//! `gandr depurar --texto programa.gandr [--porta n] [--entrada arquivo]`.

use std::io::IsTerminal;
use std::path::Path;
use std::process::ExitCode;

use gandr_cli::depurar::{depurar_tcp, depurar_texto, OpcoesDepurar};

use super::{posicionais, valor_de};
use crate::ler_arquivo;

const USO: &str =
    "uso: gandr depurar --texto <arquivo> [--porta n] [--entrada arquivo] [-- args...]";

pub fn cmd_depurar(args: &[String]) -> ExitCode {
    let (antes, depois) = match args.iter().position(|a| a == "--") {
        Some(i) => (&args[..i], &args[i + 1..]),
        None => (args, &[][..]),
    };
    if !antes.iter().any(|a| a == "--texto") {
        eprintln!("erro: por enquanto o depurador da linha de comando é o de texto; use --texto\n{USO}\n(para editores, use gandr dap)");
        return ExitCode::from(64);
    }
    let com_valor = ["--porta", "--entrada"];
    let pos = posicionais(antes, &com_valor);
    let Some(arquivo) = pos.first() else {
        eprintln!("{USO}");
        return ExitCode::from(64);
    };
    if !Path::new(arquivo).exists() {
        eprintln!("erro: não consegui abrir {arquivo:?}: o arquivo não existe");
        return ExitCode::from(66);
    }
    let mut opcoes = OpcoesDepurar {
        argumentos: depois.to_vec(),
        ..Default::default()
    };
    if let Some(e) = valor_de(antes, &["--entrada"]) {
        match ler_arquivo(&e) {
            Ok(t) => opcoes.entrada = t,
            Err(c) => return c,
        }
    }
    let codigo = match valor_de(antes, &["--porta"]) {
        Some(p) => match p.parse::<u16>() {
            Ok(n) => depurar_tcp(Path::new(arquivo), &opcoes, n),
            Err(_) => {
                eprintln!("erro: --porta precisa de um número de 0 a 65535");
                return ExitCode::from(64);
            }
        },
        None => {
            let prompt = std::io::stdin().is_terminal();
            let mut entrada = std::io::stdin().lock();
            let mut saida = std::io::stdout();
            depurar_texto(
                Path::new(arquivo),
                &opcoes,
                &mut entrada,
                &mut saida,
                prompt,
            )
        }
    };
    ExitCode::from(codigo.clamp(0, 255) as u8)
}
