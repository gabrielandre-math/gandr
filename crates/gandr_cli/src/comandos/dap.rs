//! `gandr dap`: o depurador, falando pela entrada e saída padrão.

use std::process::ExitCode;

pub fn cmd_dap(args: &[String]) -> ExitCode {
    if let Some(a) = args.iter().find(|a| a.as_str() != "--stdio") {
        eprintln!(
            "erro: opção desconhecida {a:?} (o depurador só fala pela entrada e saída padrão)"
        );
        return ExitCode::from(64);
    }
    let codigo = gandr_cli::dap::servir(Box::new(std::io::stdin()), Box::new(std::io::stdout()));
    ExitCode::from(codigo as u8)
}
