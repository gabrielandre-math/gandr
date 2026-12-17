//! Bytes aleatórios do sistema operacional (o `getrandom` de cada sistema),
//! para as sessões, os convites, os links de senha e as chaves.

use argon2::password_hash::rand_core::{OsRng, RngCore};

/// `n` bytes aleatórios do sistema.
pub fn bytes(n: usize) -> Result<Vec<u8>, String> {
    let mut v = vec![0u8; n];
    OsRng
        .try_fill_bytes(&mut v)
        .map_err(|e| format!("não consegui ler números aleatórios do sistema: {e}"))?;
    Ok(v)
}

/// Um identificador aleatório de `n` bytes, em Base64 de URL (sem `=`).
pub fn identificador(n: usize) -> Result<String, String> {
    bytes(n).map(|b| base64_url(&b))
}

const ALFABETO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64_url(dados: &[u8]) -> String {
    let mut s = String::with_capacity(dados.len().div_ceil(3) * 4);
    for bloco in dados.chunks(3) {
        let n = bloco
            .iter()
            .enumerate()
            .fold(0u32, |a, (i, b)| a | (*b as u32) << (16 - 8 * i));
        for i in 0..=bloco.len() {
            s.push(ALFABETO[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn base64_de_url() {
        assert_eq!(base64_url(b""), "");
        assert_eq!(base64_url(b"f"), "Zg");
        assert_eq!(base64_url(b"fo"), "Zm8");
        assert_eq!(base64_url(b"foo"), "Zm9v");
        assert_eq!(base64_url(&[0xfb, 0xff]), "-_8");
        assert_eq!(identificador(32).unwrap().len(), 43);
    }
}
