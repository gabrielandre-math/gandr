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

/// Um identificador aleatório de `n` bytes, em Base64 de URL.
pub fn identificador(n: usize) -> Result<String, String> {
    bytes(n).map(|b| crate::base64::codificar_url(&b))
}
