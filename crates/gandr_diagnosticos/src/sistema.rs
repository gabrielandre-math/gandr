//! Erros do sistema operacional (arquivo que não existe, falta de permissão)
//! descritos em português, no lugar da mensagem em inglês do Rust.

use std::io::{Error, ErrorKind};

/// O motivo de um erro de entrada e saída, em português.
pub fn erro_sistema(e: &Error) -> String {
    let motivo = match e.kind() {
        ErrorKind::NotFound => "o arquivo ou a pasta não existe",
        ErrorKind::PermissionDenied => "sem permissão",
        ErrorKind::AlreadyExists => "já existe",
        ErrorKind::IsADirectory => "é uma pasta, não um arquivo",
        ErrorKind::NotADirectory => "uma parte do caminho não é uma pasta",
        ErrorKind::DirectoryNotEmpty => "a pasta não está vazia",
        ErrorKind::ReadOnlyFilesystem => "o disco só permite leitura",
        ErrorKind::StorageFull => "o disco está cheio",
        ErrorKind::FileTooLarge => "o arquivo é grande demais",
        ErrorKind::InvalidData => "o conteúdo não é texto válido (UTF-8)",
        ErrorKind::InvalidInput | ErrorKind::InvalidFilename => "o caminho é inválido",
        ErrorKind::Interrupted => "a operação foi interrompida",
        ErrorKind::TimedOut => "o tempo acabou",
        ErrorKind::OutOfMemory => "faltou memória",
        ErrorKind::BrokenPipe => "a saída foi fechada",
        ErrorKind::WouldBlock | ErrorKind::ResourceBusy => "o recurso está ocupado",
        ErrorKind::ConnectionRefused => "a conexão foi recusada",
        ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted => "a conexão caiu",
        ErrorKind::NotConnected => "sem conexão",
        ErrorKind::AddrInUse => "o endereço já está em uso",
        ErrorKind::Unsupported => "não é possível neste sistema",
        ErrorKind::UnexpectedEof => "o arquivo terminou antes do esperado",
        _ => match e.raw_os_error() {
            Some(n) => return format!("erro do sistema operacional (código {n})"),
            None => "erro do sistema operacional",
        },
    };
    motivo.to_string()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn erros_comuns_em_portugues() {
        let e = std::fs::read_to_string("/caminho/que/nao/existe/mesmo").unwrap_err();
        assert_eq!(erro_sistema(&e), "o arquivo ou a pasta não existe");
        let e = Error::from(ErrorKind::PermissionDenied);
        assert_eq!(erro_sistema(&e), "sem permissão");
        let e = Error::from_raw_os_error(9999);
        assert!(erro_sistema(&e).starts_with("erro do sistema operacional"));
    }
}
