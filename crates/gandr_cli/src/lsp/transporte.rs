//! Mensagens com cabeçalho `Content-Length`, o enquadramento usado tanto pelo
//! protocolo do servidor de linguagem (LSP) quanto pelo do depurador (DAP).

use std::io::{BufRead, Write};

use crate::json::Json;

/// Resultado da leitura de uma mensagem.
#[derive(Debug)]
pub enum Lida {
    Mensagem(Json),
    /// O corpo chegou, mas não é JSON válido (o texto diz o porquê).
    Invalida(String),
    /// A entrada acabou.
    Fim,
}

/// Lê uma mensagem: cabeçalhos até a linha em branco, depois `Content-Length` bytes.
pub fn ler_mensagem(entrada: &mut dyn BufRead) -> Lida {
    let mut tamanho: Option<usize> = None;
    let mut viu_algo = false;
    loop {
        let mut linha = String::new();
        match entrada.read_line(&mut linha) {
            Ok(0) => return Lida::Fim,
            Ok(_) => {}
            Err(_) => return Lida::Fim,
        }
        let l = linha.trim_end_matches(['\r', '\n']);
        if l.is_empty() {
            if viu_algo {
                break;
            }
            continue;
        }
        viu_algo = true;
        if let Some((nome, valor)) = l.split_once(':') {
            if nome.trim().eq_ignore_ascii_case("content-length") {
                tamanho = valor.trim().parse().ok();
            }
        }
    }
    let Some(n) = tamanho else {
        return Lida::Invalida("mensagem sem cabeçalho Content-Length".into());
    };
    let mut corpo = vec![0u8; n];
    if entrada.read_exact(&mut corpo).is_err() {
        return Lida::Fim;
    }
    match String::from_utf8(corpo) {
        Ok(t) => match Json::ler(&t) {
            Ok(j) => Lida::Mensagem(j),
            Err(e) => Lida::Invalida(e),
        },
        Err(_) => Lida::Invalida("a mensagem não está em UTF-8".into()),
    }
}

/// Escreve uma mensagem com o cabeçalho `Content-Length` (em bytes).
pub fn escrever_mensagem(saida: &mut dyn Write, j: &Json) {
    let corpo = j.escrever();
    let _ = write!(saida, "Content-Length: {}\r\n\r\n{corpo}", corpo.len());
    let _ = saida.flush();
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta() {
        let mut v = Vec::new();
        escrever_mensagem(&mut v, &Json::objeto().com("ação", "olá"));
        escrever_mensagem(&mut v, &Json::objeto().com("b", 2));
        let mut c = std::io::Cursor::new(v);
        match ler_mensagem(&mut c) {
            Lida::Mensagem(j) => assert_eq!(j.obter("ação").unwrap().texto(), Some("olá")),
            outro => panic!("{outro:?}"),
        }
        assert!(matches!(ler_mensagem(&mut c), Lida::Mensagem(_)));
        assert!(matches!(ler_mensagem(&mut c), Lida::Fim));
    }
}
