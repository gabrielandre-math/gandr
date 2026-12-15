//! Base64 (RFC 4648): o alfabeto comum, para o PEM, e o de URL sem `=`,
//! para o JWT e o JWK.

const COMUM: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn codificar_com(dados: &[u8], alfabeto: &[u8; 64], preencher: bool) -> String {
    let mut s = String::with_capacity(dados.len().div_ceil(3) * 4);
    for bloco in dados.chunks(3) {
        let b = [
            bloco[0],
            *bloco.get(1).unwrap_or(&0),
            *bloco.get(2).unwrap_or(&0),
        ];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        let saida = bloco.len() + 1;
        for i in 0..4 {
            if i < saida {
                s.push(alfabeto[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else if preencher {
                s.push('=');
            }
        }
    }
    s
}

/// Base64 comum, com `=` no fim.
pub fn codificar(dados: &[u8]) -> String {
    codificar_com(dados, COMUM, true)
}

/// Base64 de URL, sem `=` (como no JWT).
pub fn codificar_url(dados: &[u8]) -> String {
    codificar_com(dados, URL, false)
}

/// Lê Base64 nos dois alfabetos, com ou sem `=`, ignorando espaços e
/// quebras de linha.
pub fn decodificar(texto: &str) -> Option<Vec<u8>> {
    let mut v = Vec::with_capacity(texto.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut bits = 0;
    for c in texto.bytes() {
        let x = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        };
        acc = (acc << 6) | x as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            v.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(v)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta() {
        assert_eq!(codificar(b"Gandr"), "R2FuZHI=");
        assert_eq!(codificar_url(&[0xfb, 0xff]), "-_8");
        assert_eq!(codificar(&[0xfb, 0xff]), "+/8=");
        for n in 0..40u8 {
            let d: Vec<u8> = (0..n).map(|i| i.wrapping_mul(37)).collect();
            assert_eq!(decodificar(&codificar(&d)).unwrap(), d);
            assert_eq!(decodificar(&codificar_url(&d)).unwrap(), d);
        }
        assert!(decodificar("a$b").is_none());
    }
}
