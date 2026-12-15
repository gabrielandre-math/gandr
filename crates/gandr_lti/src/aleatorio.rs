//! Bytes aleatórios do sistema (`/dev/urandom`), para as chaves RSA, o
//! `state`, o `nonce` e as sessões.

use std::io::Read;

/// `n` bytes aleatórios do sistema.
pub fn bytes(n: usize) -> Result<Vec<u8>, String> {
    let mut v = vec![0u8; n];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut v))
        .map_err(|e| {
            format!("não consegui ler números aleatórios do sistema (/dev/urandom): {e}")
        })?;
    Ok(v)
}

/// Um identificador aleatório de `n` bytes, em Base64 de URL.
pub fn identificador(n: usize) -> Result<String, String> {
    bytes(n).map(|b| crate::base64::codificar_url(&b))
}
