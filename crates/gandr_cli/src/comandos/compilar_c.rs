//! `gandr compilar --para c`: o programa traduzido para C legível.

use std::process::ExitCode;

use super::compilar::OpcoesCompilar;

pub fn cmd_compilar_c(_arquivo: &str, _o: &OpcoesCompilar) -> ExitCode {
    eprintln!("erro: o back-end C ainda não está pronto");
    ExitCode::from(64)
}
