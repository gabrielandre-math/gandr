//! Resumos criptográficos e codificações escritos à mão (o projeto não tem
//! dependências): MD5, SHA-1, SHA-256, SHA-512, HMAC, PBKDF2, Base64 e
//! hexadecimal. O módulo `cripto` da linguagem usa estas funções, e o modo
//! prova do corretor usa o SHA-256 daqui para registrar cada resposta.

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

const K512: [u64; 80] = [
    0x428a2f98d728ae22,
    0x7137449123ef65cd,
    0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc,
    0x3956c25bf348b538,
    0x59f111f1b605d019,
    0x923f82a4af194f9b,
    0xab1c5ed5da6d8118,
    0xd807aa98a3030242,
    0x12835b0145706fbe,
    0x243185be4ee4b28c,
    0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f,
    0x80deb1fe3b1696b1,
    0x9bdc06a725c71235,
    0xc19bf174cf692694,
    0xe49b69c19ef14ad2,
    0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5,
    0x240ca1cc77ac9c65,
    0x2de92c6f592b0275,
    0x4a7484aa6ea6e483,
    0x5cb0a9dcbd41fbd4,
    0x76f988da831153b5,
    0x983e5152ee66dfab,
    0xa831c66d2db43210,
    0xb00327c898fb213f,
    0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2,
    0xd5a79147930aa725,
    0x06ca6351e003826f,
    0x142929670a0e6e70,
    0x27b70a8546d22ffc,
    0x2e1b21385c26c926,
    0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df,
    0x650a73548baf63de,
    0x766a0abb3c77b2a8,
    0x81c2c92e47edaee6,
    0x92722c851482353b,
    0xa2bfe8a14cf10364,
    0xa81a664bbc423001,
    0xc24b8b70d0f89791,
    0xc76c51a30654be30,
    0xd192e819d6ef5218,
    0xd69906245565a910,
    0xf40e35855771202a,
    0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8,
    0x1e376c085141ab53,
    0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63,
    0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc,
    0x78a5636f43172f60,
    0x84c87814a1f0ab72,
    0x8cc702081a6439ec,
    0x90befffa23631e28,
    0xa4506cebde82bde9,
    0xbef9a3f7b2c67915,
    0xc67178f2e372532b,
    0xca273eceea26619c,
    0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e,
    0xf57d4f7fee6ed178,
    0x06f067aa72176fba,
    0x0a637dc5a2c898a6,
    0x113f9804bef90dae,
    0x1b710b35131c471b,
    0x28db77f523047d84,
    0x32caab7b40c72493,
    0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6,
    0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec,
    0x6c44198c4a475817,
];

/// A mensagem com o preenchimento de MD5, SHA-1 e SHA-256: 0x80, zeros e o
/// tamanho em bits (64 bits, em big ou little endian) num múltiplo de 64 bytes.
fn preencher64(dados: &[u8], big_endian: bool) -> Vec<u8> {
    let bits = (dados.len() as u64).wrapping_mul(8);
    let mut msg = dados.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    if big_endian {
        msg.extend_from_slice(&bits.to_be_bytes());
    } else {
        msg.extend_from_slice(&bits.to_le_bytes());
    }
    msg
}

/// SHA-256 de `dados`.
pub fn sha256(dados: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let msg = preencher64(dados, true);
    for bloco in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, p) in bloco.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*p);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K256[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut r = [0u8; 32];
    for (i, x) in h.iter().enumerate() {
        r[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    r
}

/// SHA-256 de `dados`, em hexadecimal minúsculo.
pub fn sha256_hex(dados: &[u8]) -> String {
    hex(&sha256(dados))
}

/// SHA-512 de `dados`.
pub fn sha512(dados: &[u8]) -> [u8; 64] {
    let mut h: [u64; 8] = [
        0x6a09e667f3bcc908,
        0xbb67ae8584caa73b,
        0x3c6ef372fe94f82b,
        0xa54ff53a5f1d36f1,
        0x510e527fade682d1,
        0x9b05688c2b3e6c1f,
        0x1f83d9abfb41bd6b,
        0x5be0cd19137e2179,
    ];
    let bits = (dados.len() as u128).wrapping_mul(8);
    let mut msg = dados.to_vec();
    msg.push(0x80);
    while msg.len() % 128 != 112 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    for bloco in msg.as_chunks::<128>().0 {
        let mut w = [0u64; 80];
        for (i, p) in bloco.as_chunks::<8>().0.iter().enumerate() {
            w[i] = u64::from_be_bytes(*p);
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..80 {
            let s1 = e.rotate_right(14) ^ e.rotate_right(18) ^ e.rotate_right(41);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K512[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(28) ^ a.rotate_right(34) ^ a.rotate_right(39);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut r = [0u8; 64];
    for (i, x) in h.iter().enumerate() {
        r[i * 8..i * 8 + 8].copy_from_slice(&x.to_be_bytes());
    }
    r
}

/// SHA-1 de `dados` (quebrado para assinaturas; fica para conferir arquivos e aprender).
pub fn sha1(dados: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let msg = preencher64(dados, true);
    for bloco in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 80];
        for (i, p) in bloco.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*p);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | (!b & d), 0x5A827999),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut r = [0u8; 20];
    for (i, x) in h.iter().enumerate() {
        r[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    r
}

/// MD5 de `dados` (quebrado: só para conferir arquivos e aprender).
pub fn md5(dados: &[u8]) -> [u8; 16] {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    // K[i] = parte inteira de |seno(i + 1)| * 2^32
    let k: Vec<u32> = (0..64)
        .map(|i| (((i + 1) as f64).sin().abs() * 4_294_967_296.0) as u32)
        .collect();
    let mut h: [u32; 4] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476];
    let msg = preencher64(dados, false);
    for bloco in msg.as_chunks::<64>().0 {
        let mut m = [0u32; 16];
        for (i, p) in bloco.as_chunks::<4>().0.iter().enumerate() {
            m[i] = u32::from_le_bytes(*p);
        }
        let [mut a, mut b, mut c, mut d] = h;
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | (!b & d), i),
                16..=31 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let f = f.wrapping_add(a).wrapping_add(k[i]).wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f.rotate_left(S[i]));
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d]) {
            *x = x.wrapping_add(y);
        }
    }
    let mut r = [0u8; 16];
    for (i, x) in h.iter().enumerate() {
        r[i * 4..i * 4 + 4].copy_from_slice(&x.to_le_bytes());
    }
    r
}

/// Os algoritmos de resumo conhecidos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Algoritmo {
    Md5,
    Sha1,
    Sha256,
    Sha512,
}

impl Algoritmo {
    /// Pelo nome, sem diferença de maiúsculas, hífen ou sublinhado: "SHA-256" é sha256.
    pub fn de_nome(nome: &str) -> Option<Algoritmo> {
        let n: String = nome
            .chars()
            .filter(|c| *c != '-' && *c != '_')
            .collect::<String>()
            .to_lowercase();
        Some(match n.as_str() {
            "md5" => Algoritmo::Md5,
            "sha1" => Algoritmo::Sha1,
            "sha256" => Algoritmo::Sha256,
            "sha512" => Algoritmo::Sha512,
            _ => return None,
        })
    }

    pub fn resumo(self, dados: &[u8]) -> Vec<u8> {
        match self {
            Algoritmo::Md5 => md5(dados).to_vec(),
            Algoritmo::Sha1 => sha1(dados).to_vec(),
            Algoritmo::Sha256 => sha256(dados).to_vec(),
            Algoritmo::Sha512 => sha512(dados).to_vec(),
        }
    }

    /// Tamanho do bloco interno, em bytes (para o HMAC).
    fn bloco(self) -> usize {
        match self {
            Algoritmo::Sha512 => 128,
            _ => 64,
        }
    }
}

/// HMAC (RFC 2104) com o algoritmo pedido.
pub fn hmac(alg: Algoritmo, chave: &[u8], mensagem: &[u8]) -> Vec<u8> {
    let b = alg.bloco();
    let mut k = if chave.len() > b {
        alg.resumo(chave)
    } else {
        chave.to_vec()
    };
    k.resize(b, 0);
    let mut dentro: Vec<u8> = k.iter().map(|x| x ^ 0x36).collect();
    dentro.extend_from_slice(mensagem);
    let mut fora: Vec<u8> = k.iter().map(|x| x ^ 0x5c).collect();
    fora.extend_from_slice(&alg.resumo(&dentro));
    alg.resumo(&fora)
}

/// PBKDF2 (RFC 8018) com HMAC do algoritmo pedido.
pub fn pbkdf2(alg: Algoritmo, senha: &[u8], sal: &[u8], iteracoes: u32, tamanho: usize) -> Vec<u8> {
    let mut r = Vec::with_capacity(tamanho);
    let mut bloco: u32 = 1;
    while r.len() < tamanho {
        let mut s = sal.to_vec();
        s.extend_from_slice(&bloco.to_be_bytes());
        let mut u = hmac(alg, senha, &s);
        let mut t = u.clone();
        for _ in 1..iteracoes {
            u = hmac(alg, senha, &u);
            for (x, y) in t.iter_mut().zip(&u) {
                *x ^= y;
            }
        }
        r.extend_from_slice(&t[..t.len().min(tamanho - r.len())]);
        bloco += 1;
    }
    r
}

/// Os bytes em hexadecimal minúsculo.
pub fn hex(dados: &[u8]) -> String {
    const D: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(dados.len() * 2);
    for b in dados {
        s.push(D[(b >> 4) as usize] as char);
        s.push(D[(b & 15) as usize] as char);
    }
    s
}

/// Lê hexadecimal (maiúsculas ou minúsculas; espaços são ignorados).
pub fn de_hex(t: &str) -> Option<Vec<u8>> {
    let d: Vec<u8> = t
        .bytes()
        .filter(|b| !b.is_ascii_whitespace())
        .map(|b| (b as char).to_digit(16).map(|x| x as u8))
        .collect::<Option<_>>()?;
    if !d.len().is_multiple_of(2) {
        return None;
    }
    Some(d.chunks(2).map(|p| p[0] << 4 | p[1]).collect())
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const B64URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64_com(dados: &[u8], alfabeto: &[u8; 64], preencher: bool) -> String {
    let mut s = String::with_capacity(dados.len().div_ceil(3) * 4);
    for p in dados.chunks(3) {
        let n = (p[0] as u32) << 16
            | (*p.get(1).unwrap_or(&0) as u32) << 8
            | *p.get(2).unwrap_or(&0) as u32;
        let quantos = p.len() + 1;
        for i in 0..4 {
            if i < quantos {
                s.push(alfabeto[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else if preencher {
                s.push('=');
            }
        }
    }
    s
}

/// Base64 padrão (RFC 4648), com `=` no fim.
pub fn base64(dados: &[u8]) -> String {
    base64_com(dados, B64, true)
}

/// Base64 de URL: `-` e `_` no lugar de `+` e `/`, sem `=`.
pub fn base64_url(dados: &[u8]) -> String {
    base64_com(dados, B64URL, false)
}

/// Lê Base64, padrão ou de URL, com ou sem `=` (espaços e quebras são ignorados).
pub fn de_base64(t: &str) -> Option<Vec<u8>> {
    let mut bits: u32 = 0;
    let mut n = 0;
    let mut r = Vec::new();
    let mut fim = false;
    for c in t.bytes() {
        if c.is_ascii_whitespace() {
            continue;
        }
        if c == b'=' {
            fim = true;
            continue;
        }
        if fim {
            return None;
        }
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        bits = bits << 6 | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            r.push((bits >> n) as u8);
            bits &= (1 << n) - 1;
        }
    }
    // sobra de 6 bits sozinha não forma um byte
    if n >= 6 {
        return None;
    }
    Some(r)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn vetores_conhecidos() {
        assert_eq!(hex(&md5(b"")), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(
            hex(&md5(b"The quick brown fox jumps over the lazy dog")),
            "9e107d9d372bb6826bd81d3542a419d6"
        );
        assert_eq!(
            hex(&sha1(b"abc")),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha512(b"abc")),
            "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f"
        );
        // RFC 4231, caso 2
        assert_eq!(
            hex(&hmac(
                Algoritmo::Sha256,
                b"Jefe",
                b"what do ya want for nothing?"
            )),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
        // RFC 6070 (PBKDF2-HMAC-SHA1), duas iterações
        assert_eq!(
            hex(&pbkdf2(Algoritmo::Sha1, b"password", b"salt", 2, 20)),
            "ea6c014dc72d6f8ccd1ed92ace1d41f0d8de8957"
        );
    }

    #[test]
    fn base64_ida_e_volta() {
        assert_eq!(base64(b"Gandr"), "R2FuZHI=");
        assert_eq!(base64(b"oi"), "b2k=");
        assert_eq!(base64_url(&[0xfb, 0xff]), "-_8");
        assert_eq!(de_base64("R2FuZHI=").unwrap(), b"Gandr");
        assert_eq!(de_base64("-_8").unwrap(), vec![0xfb, 0xff]);
        assert!(de_base64("a").is_none());
        assert!(de_base64("ab$c").is_none());
        assert_eq!(de_hex("6F69").unwrap(), b"oi");
        assert!(de_hex("abc").is_none());
    }
}
