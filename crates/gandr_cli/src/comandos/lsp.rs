//! `gandr lsp`: o servidor de linguagem, falando pela entrada e saída padrão.

use std::process::ExitCode;

pub fn cmd_lsp(args: &[String]) -> ExitCode {
    // `--stdio` é o que muitos editores passam por padrão; é o único modo
    if let Some(a) = args.iter().find(|a| a.as_str() != "--stdio") {
        eprintln!(
            "erro: opção desconhecida {a:?} (o servidor só fala pela entrada e saída padrão)"
        );
        return ExitCode::from(64);
    }
    let entrada = std::io::stdin();
    let mut entrada = entrada.lock();
    let mut saida = std::io::stdout();
    let codigo = gandr_cli::lsp::servir(&mut entrada, &mut saida);
    ExitCode::from(codigo as u8)
}
