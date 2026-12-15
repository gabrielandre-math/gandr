//! Módulo `cripto`: resumos (MD5, SHA-1, SHA-256, SHA-512), HMAC, PBKDF2,
//! Base64 e hexadecimal, cifras clássicas para aprender (César, Vigenère,
//! Atbash, transposição colunar, XOR, o "menino do Acre" da outra linguagem), RSA de
//! brinquedo com a aritmética modular que ele usa, AES-256-GCM no formato da
//! outra linguagem e números aleatórios seguros.
//!
//! Tudo é escrito à mão e serve para aprender: nada aqui foi auditado, e as
//! cifras clássicas e o RSA de brinquedo se quebram em segundos. Os bytes
//! aleatórios vêm do ambiente da máquina (`/dev/urandom` no terminal; fixos,
//! tirados da semente, no corretor e nos testes).

use crate::hashes::{self, Algoritmo};
use crate::{arg, int, texto, v_texto, vetor};
use gandr_vm::{Chave, Dic, ErroExec, FnNativa, Resultado, Valor, Vm};
use std::cell::RefCell;
use std::rc::Rc;

fn erro(msg: impl Into<String>) -> ErroExec {
    ErroExec::novo("E3086", msg).sugerindo("veja o que cada função espera com ajuda(\"cripto\")")
}

fn utf8(b: Vec<u8>, o_que: &str) -> Resultado<Valor> {
    String::from_utf8(b).map(v_texto).map_err(|_| {
        erro(format!(
            "{o_que}: os bytes decodificados não formam um texto (UTF-8)"
        ))
        .sugerindo("confira se o texto foi codificado a partir de um texto, com a mesma chave")
    })
}

fn algoritmo(a: &[Valor], i: usize) -> Resultado<Algoritmo> {
    match arg(a, i) {
        None => Ok(Algoritmo::Sha256),
        Some(_) => {
            let n = texto(a, i)?;
            Algoritmo::de_nome(&n).ok_or_else(|| {
                erro(format!("algoritmo de resumo desconhecido: {:?}", &*n))
                    .sugerindo("use \"md5\", \"sha1\", \"sha256\" ou \"sha512\"")
            })
        }
    }
}

fn opcional_int(a: &[Valor], i: usize, padrao: i64) -> Resultado<i64> {
    Ok(arg(a, i).map(|_| int(a, i)).transpose()?.unwrap_or(padrao))
}

// ----- cifras clássicas ------------------------------------------------------------

/// A letra sem acento (á vira a, Ç vira C), se for letra.
fn letra_base(c: char) -> Option<char> {
    let s = gandr_diagnosticos::sem_acentos(&c.to_string());
    let mut it = s.chars();
    match (it.next(), it.next()) {
        (Some(b), None) if b.is_ascii_alphabetic() => Some(b),
        _ => None,
    }
}

fn deslocar(c: char, k: i64) -> char {
    match letra_base(c) {
        Some(b) => {
            let base = if b.is_ascii_uppercase() { b'A' } else { b'a' };
            let i = (b as u8 - base) as i64;
            (base + (i + k).rem_euclid(26) as u8) as char
        }
        None => c,
    }
}

fn cesar(t: &str, k: i64) -> String {
    t.chars().map(|c| deslocar(c, k)).collect()
}

fn chave_vigenere(chave: &str) -> Resultado<Vec<i64>> {
    let k: Vec<i64> = chave
        .chars()
        .filter_map(letra_base)
        .map(|b| (b.to_ascii_lowercase() as u8 - b'a') as i64)
        .collect();
    if k.is_empty() {
        return Err(
            erro("a chave da cifra de Vigenère precisa ter pelo menos uma letra")
                .sugerindo("use uma palavra como chave: cripto.vigenère(t, \"limão\")"),
        );
    }
    Ok(k)
}

fn vigenere(t: &str, chave: &str, sinal: i64) -> Resultado<String> {
    let k = chave_vigenere(chave)?;
    let mut i = 0;
    Ok(t.chars()
        .map(|c| {
            if letra_base(c).is_some() {
                let r = deslocar(c, sinal * k[i % k.len()]);
                i += 1;
                r
            } else {
                c
            }
        })
        .collect())
}

fn atbash(t: &str) -> String {
    t.chars()
        .map(|c| match letra_base(c) {
            Some(b) => {
                let base = if b.is_ascii_uppercase() { b'A' } else { b'a' };
                (base + 25 - (b as u8 - base)) as char
            }
            None => c,
        })
        .collect()
}

/// A ordem de leitura das colunas: a posição de cada letra da chave em ordem
/// alfabética (estável para letras repetidas).
fn ordem_colunas(chave: &str) -> Resultado<Vec<usize>> {
    let letras: Vec<String> = chave
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| gandr_diagnosticos::sem_acentos(&c.to_lowercase().to_string()))
        .collect();
    if letras.is_empty() {
        return Err(erro("a chave da transposição não pode ser vazia")
            .sugerindo("use uma palavra como chave: cripto.transposição(t, \"zebra\")"));
    }
    let mut idx: Vec<usize> = (0..letras.len()).collect();
    idx.sort_by(|a, b| letras[*a].cmp(&letras[*b]));
    Ok(idx)
}

fn transpor(t: &str, chave: &str) -> Resultado<String> {
    let ordem = ordem_colunas(chave)?;
    let w = ordem.len();
    let cs: Vec<char> = t.chars().collect();
    let mut s = String::with_capacity(t.len());
    for col in ordem {
        let mut i = col;
        while i < cs.len() {
            s.push(cs[i]);
            i += w;
        }
    }
    Ok(s)
}

fn destranspor(t: &str, chave: &str) -> Resultado<String> {
    let ordem = ordem_colunas(chave)?;
    let w = ordem.len();
    let cs: Vec<char> = t.chars().collect();
    let n = cs.len();
    let mut r = vec![' '; n];
    let mut pos = 0;
    for col in ordem {
        // quantas letras cabem nesta coluna (as primeiras colunas ganham a sobra)
        let altura = n / w + usize::from(col < n % w);
        for linha in 0..altura {
            r[linha * w + col] = cs[pos];
            pos += 1;
        }
    }
    Ok(r.into_iter().collect())
}

fn xor_bytes(dados: &[u8], chave: &str) -> Resultado<Vec<u8>> {
    let k = chave.as_bytes();
    if k.is_empty() {
        return Err(erro("a chave do XOR não pode ser vazia"));
    }
    Ok(dados
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ k[i % k.len()])
        .collect())
}

const ALQUIMICO: [char; 26] = [
    '🜁', '🜂', '🜃', '🜄', '🜅', '🜆', '🜇', '🜈', '🜉', '🜊', '🜋', '🜌', '🜍', '🜎', '🜏', '🜐', '🜑', '🜒', '🜓',
    '🜔', '🜕', '🜖', '🜗', '🜘', '🜙', '🜚',
];

#[derive(Clone, Copy, PartialEq)]
enum Tema {
    Runico,
    Alquimico,
    Hibrido,
}

fn tema(a: &[Valor], i: usize) -> Resultado<Tema> {
    match arg(a, i) {
        None => Ok(Tema::Runico),
        Some(_) => {
            let t = texto(a, i)?;
            match gandr_diagnosticos::sem_acentos(&t.to_lowercase()).as_str() {
                "runico" => Ok(Tema::Runico),
                "alquimico" => Ok(Tema::Alquimico),
                "hibrido" => Ok(Tema::Hibrido),
                _ => Err(erro(format!("tema desconhecido: {:?}", &*t))
                    .sugerindo("use \"rúnico\", \"alquímico\" ou \"híbrido\"")),
            }
        }
    }
}

fn runa(i: u8) -> char {
    char::from_u32(0x16A0 + i as u32).unwrap_or('?')
}

fn menino_do_acre(t: &str, tema: Tema) -> String {
    t.chars()
        .map(|c| {
            let m = c.to_ascii_lowercase();
            if !m.is_ascii_lowercase() {
                return c;
            }
            let i = m as u8 - b'a';
            let vogal = "aeiou".contains(m);
            match tema {
                Tema::Runico => runa(i),
                Tema::Alquimico => ALQUIMICO[i as usize],
                Tema::Hibrido if vogal => runa(i),
                Tema::Hibrido => ALQUIMICO[i as usize],
            }
        })
        .collect()
}

fn de_menino_do_acre(t: &str, _tema: Tema) -> String {
    t.chars()
        .map(|c| {
            let r = c as u32;
            let de_runa = (0x16A0..0x16A0 + 26)
                .contains(&r)
                .then(|| (b'a' + (r - 0x16A0) as u8) as char);
            let de_alq = ALQUIMICO
                .iter()
                .position(|x| *x == c)
                .map(|i| (b'a' + i as u8) as char);
            // os dois alfabetos não se misturam: os símbolos de qualquer
            // tema voltam a ser letras (o tema só é conferido)
            de_runa.or(de_alq).unwrap_or(c)
        })
        .collect()
}

// ----- aritmética modular e RSA de brinquedo ---------------------------------------

fn mulmod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

fn powmod(mut b: u64, mut e: u64, m: u64) -> u64 {
    if m == 1 {
        return 0;
    }
    let mut r = 1u64;
    b %= m;
    while e > 0 {
        if e & 1 == 1 {
            r = mulmod(r, b, m);
        }
        b = mulmod(b, b, m);
        e >>= 1;
    }
    r
}

/// Miller-Rabin com as 12 primeiras bases primas: exato para qualquer u64.
pub(crate) fn miller_rabin(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    for p in BASES {
        if n.is_multiple_of(p) {
            return n == p;
        }
    }
    let mut d = n - 1;
    let mut s = 0;
    while d.is_multiple_of(2) {
        d /= 2;
        s += 1;
    }
    'base: for a in BASES {
        let mut x = powmod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mulmod(x, x, n);
            if x == n - 1 {
                continue 'base;
            }
        }
        return false;
    }
    true
}

/// Euclides estendido: (g, x, y) com a*x + b*y = g.
fn mdc_estendido(a: i128, b: i128) -> (i128, i128, i128) {
    let (mut r0, mut r1) = (a, b);
    let (mut s0, mut s1) = (1i128, 0i128);
    let (mut t0, mut t1) = (0i128, 1i128);
    while r1 != 0 {
        let q = r0.div_euclid(r1);
        (r0, r1) = (r1, r0 - q * r1);
        (s0, s1) = (s1, s0 - q * s1);
        (t0, t1) = (t1, t0 - q * t1);
    }
    if r0 < 0 {
        (-r0, -s0, -t0)
    } else {
        (r0, s0, t0)
    }
}

fn inverso(a: i64, m: i64) -> Resultado<i64> {
    if m <= 0 {
        return Err(erro(format!("o módulo precisa ser positivo, mas é {m}")));
    }
    let (g, x, _) = mdc_estendido(a as i128, m as i128);
    if g != 1 {
        return Err(erro(format!(
            "{a} não tem inverso módulo {m}: o mdc dos dois é {g}, não 1"
        ))
        .sugerindo("o inverso só existe quando os números são primos entre si"));
    }
    Ok(x.rem_euclid(m as i128) as i64)
}

fn potencia_modular(b: i64, e: i64, m: i64) -> Resultado<i64> {
    if m <= 0 {
        return Err(erro(format!("o módulo precisa ser positivo, mas é {m}")));
    }
    let base = b.rem_euclid(m) as u64;
    if e < 0 {
        let inv = inverso(base as i64, m)?;
        return Ok(powmod(inv as u64, e.unsigned_abs(), m as u64) as i64);
    }
    Ok(powmod(base, e as u64, m as u64) as i64)
}

fn modulo_rsa(m: i64, n: i64, o_que: &str) -> Resultado<()> {
    if n < 2 {
        return Err(erro(format!(
            "o módulo n do RSA precisa ser maior que 1, mas é {n}"
        )));
    }
    if m < 0 || m >= n {
        return Err(erro(format!(
            "{o_que} precisa estar entre 0 e n - 1 ({}), mas é {m}",
            n - 1
        ))
        .sugerindo(
            "gere chaves com mais bits ou cifre pedaços menores (rsaCifrarTexto cifra byte a byte)",
        ));
    }
    Ok(())
}

fn aleatorio_u64(vm: &mut Vm) -> u64 {
    let b = vm.ambiente.bytes_aleatorios(8);
    u64::from_le_bytes(b.try_into().unwrap_or([0; 8]))
}

fn primo_de_bits(vm: &mut Vm, bits: u32) -> u64 {
    loop {
        let mut p = aleatorio_u64(vm) & ((1u64 << bits) - 1);
        // os dois bits de cima ligados garantem que p*q tem o dobro de bits
        p |= 3u64 << (bits - 2);
        p |= 1;
        if miller_rabin(p) {
            return p;
        }
    }
}

fn gerar_chaves(vm: &mut Vm, bits: i64) -> Resultado<Valor> {
    if !(16..=62).contains(&bits) {
        return Err(erro(format!(
            "o RSA de brinquedo usa n de 16 a 62 bits, mas foram pedidos {bits}"
        ))
        .sugerindo("o RSA de verdade usa 2048 bits ou mais, com uma biblioteca auditada"));
    }
    let metade = (bits / 2) as u32;
    let outra = bits as u32 - metade;
    loop {
        let p = primo_de_bits(vm, metade);
        let q = primo_de_bits(vm, outra);
        if p == q {
            continue;
        }
        let n = p as u128 * q as u128;
        let phi = (p as u128 - 1) * (q as u128 - 1);
        let e = [65537u128, 257, 17, 5, 3]
            .into_iter()
            .find(|e| *e < phi && mdc_estendido(*e as i128, phi as i128).0 == 1);
        let Some(e) = e else { continue };
        let (_, x, _) = mdc_estendido(e as i128, phi as i128);
        let d = x.rem_euclid(phi as i128);
        let pares = [
            ("p", p as i64),
            ("q", q as i64),
            ("n", n as i64),
            ("phi", phi as i64),
            ("e", e as i64),
            ("d", d as i64),
        ];
        let mut dic = Dic::default();
        for (k, v) in pares {
            let k = v_texto(k);
            dic.inserir(Chave::de(&k).unwrap(), k, Valor::Inteiro(v));
        }
        return Ok(Valor::Dicionario(Rc::new(RefCell::new(dic))));
    }
}

// ----- AES-256-GCM -----------------------------------------------------------------

fn sbox() -> [u8; 256] {
    let mut s = [0u8; 256];
    let (mut p, mut q) = (1u8, 1u8);
    loop {
        // p percorre o grupo multiplicativo (vezes 3); q é o inverso de p (dividido por 3)
        p = p ^ (p << 1) ^ if p & 0x80 != 0 { 0x1B } else { 0 };
        q ^= q << 1;
        q ^= q << 2;
        q ^= q << 4;
        if q & 0x80 != 0 {
            q ^= 0x09;
        }
        let x = q ^ q.rotate_left(1) ^ q.rotate_left(2) ^ q.rotate_left(3) ^ q.rotate_left(4);
        s[p as usize] = x ^ 0x63;
        if p == 1 {
            break;
        }
    }
    s[0] = 0x63;
    s
}

struct Aes256 {
    rodadas: [[u8; 16]; 15],
    s: [u8; 256],
}

fn xtime(x: u8) -> u8 {
    (x << 1) ^ if x & 0x80 != 0 { 0x1B } else { 0 }
}

impl Aes256 {
    fn novo(chave: &[u8; 32]) -> Aes256 {
        let s = sbox();
        let mut w = [[0u8; 4]; 60];
        for (i, p) in chave.chunks(4).enumerate() {
            w[i].copy_from_slice(p);
        }
        let mut rcon = 1u8;
        for i in 8..60 {
            let mut t = w[i - 1];
            if i % 8 == 0 {
                t = [
                    s[t[1] as usize] ^ rcon,
                    s[t[2] as usize],
                    s[t[3] as usize],
                    s[t[0] as usize],
                ];
                rcon = xtime(rcon);
            } else if i % 8 == 4 {
                t = t.map(|b| s[b as usize]);
            }
            for j in 0..4 {
                w[i][j] = w[i - 8][j] ^ t[j];
            }
        }
        let mut rodadas = [[0u8; 16]; 15];
        for (r, k) in rodadas.iter_mut().enumerate() {
            for c in 0..4 {
                k[c * 4..c * 4 + 4].copy_from_slice(&w[r * 4 + c]);
            }
        }
        Aes256 { rodadas, s }
    }

    fn cifrar_bloco(&self, b: &[u8; 16]) -> [u8; 16] {
        let mut e = *b;
        let somar = |e: &mut [u8; 16], k: &[u8; 16]| {
            for (x, y) in e.iter_mut().zip(k) {
                *x ^= y;
            }
        };
        somar(&mut e, &self.rodadas[0]);
        for r in 1..15 {
            for x in e.iter_mut() {
                *x = self.s[*x as usize];
            }
            // deslocar as linhas (o estado é guardado coluna a coluna)
            let a = e;
            for c in 0..4 {
                for l in 0..4 {
                    e[c * 4 + l] = a[((c + l) % 4) * 4 + l];
                }
            }
            if r != 14 {
                for c in 0..4 {
                    let col = [e[c * 4], e[c * 4 + 1], e[c * 4 + 2], e[c * 4 + 3]];
                    let t = col[0] ^ col[1] ^ col[2] ^ col[3];
                    for l in 0..4 {
                        e[c * 4 + l] = col[l] ^ t ^ xtime(col[l] ^ col[(l + 1) % 4]);
                    }
                }
            }
            somar(&mut e, &self.rodadas[r]);
        }
        e
    }
}

/// Multiplicação no corpo do GHASH (bits na ordem do GCM).
fn gmul(x: u128, y: u128) -> u128 {
    let r: u128 = 0xE1 << 120;
    let mut z = 0u128;
    let mut v = y;
    for i in 0..128 {
        if (x >> (127 - i)) & 1 == 1 {
            z ^= v;
        }
        v = if v & 1 == 1 { (v >> 1) ^ r } else { v >> 1 };
    }
    z
}

fn ghash(h: u128, dados: &[u8]) -> u128 {
    let mut x = 0u128;
    for p in dados.chunks(16) {
        let mut b = [0u8; 16];
        b[..p.len()].copy_from_slice(p);
        x = gmul(x ^ u128::from_be_bytes(b), h);
    }
    let tamanhos = (dados.len() as u128 * 8) & u64::MAX as u128;
    gmul(x ^ tamanhos, h)
}

/// AES-256-GCM sem dados associados: devolve o texto cifrado e a etiqueta.
fn gcm(chave: &[u8; 32], nonce: &[u8; 12], dados: &[u8]) -> (Vec<u8>, [u8; 16]) {
    let aes = Aes256::novo(chave);
    let h = u128::from_be_bytes(aes.cifrar_bloco(&[0; 16]));
    let mut j0 = [0u8; 16];
    j0[..12].copy_from_slice(nonce);
    j0[15] = 1;
    let saida = ctr(&aes, &j0, dados);
    let s = ghash(h, &saida);
    let tag = (u128::from_be_bytes(aes.cifrar_bloco(&j0)) ^ s).to_be_bytes();
    (saida, tag)
}

fn ctr(aes: &Aes256, j0: &[u8; 16], dados: &[u8]) -> Vec<u8> {
    let mut contador = *j0;
    let mut saida = Vec::with_capacity(dados.len());
    for p in dados.chunks(16) {
        let n = u32::from_be_bytes([contador[12], contador[13], contador[14], contador[15]]);
        contador[12..].copy_from_slice(&n.wrapping_add(1).to_be_bytes());
        let ks = aes.cifrar_bloco(&contador);
        saida.extend(p.iter().zip(ks.iter()).map(|(a, b)| a ^ b));
    }
    saida
}

/// Chave (SHA-256 da chave) e nonce (12 primeiros bytes do MD5 do iv, ou
/// zeros), como a outra linguagem faz, para o que uma cifra a outra decifre.
fn chave_e_nonce(chave: &str, iv: Option<&str>) -> ([u8; 32], [u8; 12]) {
    let mut nonce = [0u8; 12];
    if let Some(iv) = iv.filter(|s| !s.is_empty()) {
        nonce.copy_from_slice(&hashes::md5(iv.as_bytes())[..12]);
    }
    (hashes::sha256(chave.as_bytes()), nonce)
}

fn aes_decifrar(hex: &str, chave: &str, iv: Option<&str>) -> Option<String> {
    let b = hashes::de_hex(hex)?;
    if b.len() < 16 {
        return None;
    }
    let (k, nonce) = chave_e_nonce(chave, iv);
    let (dados, tag) = b.split_at(b.len() - 16);
    let aes = Aes256::novo(&k);
    let h = u128::from_be_bytes(aes.cifrar_bloco(&[0; 16]));
    let mut j0 = [0u8; 16];
    j0[..12].copy_from_slice(&nonce);
    j0[15] = 1;
    let esperado = (u128::from_be_bytes(aes.cifrar_bloco(&j0)) ^ ghash(h, dados)).to_be_bytes();
    if !iguais(&esperado, tag) {
        return None;
    }
    String::from_utf8(ctr(&aes, &j0, dados)).ok()
}

/// Comparação em tempo constante: olha todos os bytes, com ou sem diferença.
fn iguais(a: &[u8], b: &[u8]) -> bool {
    let n = a.len().max(b.len());
    let mut dif = u8::from(a.len() != b.len());
    for i in 0..n {
        dif |= a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0);
    }
    std::hint::black_box(dif) == 0
}

fn bytes_validos(a: &[Valor], i: usize, padrao: i64) -> Resultado<usize> {
    let n = opcional_int(a, i, padrao)?;
    if !(1..=65_536).contains(&n) {
        return Err(erro(format!(
            "a quantidade de bytes precisa ficar entre 1 e 65536, mas é {n}"
        )));
    }
    Ok(n as usize)
}

fn uuid(vm: &mut Vm) -> String {
    let mut b = vm.ambiente.bytes_aleatorios(16);
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let h = hashes::hex(&b);
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
}

fn inteiro_aleatorio(vm: &mut Vm, min: i64, max: i64) -> Resultado<i64> {
    if min > max {
        return Err(erro(format!(
            "o mínimo ({min}) não pode ser maior que o máximo ({max})"
        )));
    }
    let faixa = (max as i128 - min as i128 + 1) as u128;
    // rejeita a sobra do fim para todos os números terem a mesma chance
    let limite = (u64::MAX as u128 + 1) / faixa * faixa;
    loop {
        let x = aleatorio_u64(vm) as u128;
        if x < limite {
            return Ok((min as i128 + (x % faixa) as i128) as i64);
        }
    }
}

fn hash_texto(alg: Algoritmo, t: &str) -> Valor {
    v_texto(hashes::hex(&alg.resumo(t.as_bytes())))
}

fn rsa_args(a: &[Valor]) -> Resultado<(i64, i64, i64)> {
    Ok((int(a, 0)?, int(a, 1)?, int(a, 2)?))
}

fn rsa_exp(m: i64, e: i64, n: i64, o_que: &str) -> Resultado<Valor> {
    modulo_rsa(m, n, o_que)?;
    if e < 0 {
        return Err(erro(format!(
            "o expoente do RSA não pode ser negativo ({e})"
        )));
    }
    Ok(Valor::Inteiro(powmod(m as u64, e as u64, n as u64) as i64))
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "cripto.md5" => |_, a| Ok(hash_texto(Algoritmo::Md5, &texto(a, 0)?)),
        "cripto.sha1" => |_, a| Ok(hash_texto(Algoritmo::Sha1, &texto(a, 0)?)),
        "cripto.sha256" => |_, a| Ok(hash_texto(Algoritmo::Sha256, &texto(a, 0)?)),
        "cripto.sha512" => |_, a| Ok(hash_texto(Algoritmo::Sha512, &texto(a, 0)?)),
        "cripto.hash" => |_, a| Ok(hash_texto(algoritmo(a, 1)?, &texto(a, 0)?)),
        "cripto.hmac" => |_, a| {
            let alg = algoritmo(a, 2)?;
            let r = hashes::hmac(alg, texto(a, 0)?.as_bytes(), texto(a, 1)?.as_bytes());
            Ok(v_texto(hashes::hex(&r)))
        },
        "cripto.hmacSha256" => |_, a| {
            let r = hashes::hmac(
                Algoritmo::Sha256,
                texto(a, 1)?.as_bytes(),
                texto(a, 0)?.as_bytes(),
            );
            Ok(v_texto(hashes::hex(&r)))
        },
        "cripto.hmacSha512" => |_, a| {
            let r = hashes::hmac(
                Algoritmo::Sha512,
                texto(a, 1)?.as_bytes(),
                texto(a, 0)?.as_bytes(),
            );
            Ok(v_texto(hashes::hex(&r)))
        },
        "cripto.pbkdf2" => |_, a| {
            let iter = opcional_int(a, 2, 100_000)?;
            let tam = opcional_int(a, 3, 32)?;
            if !(1..=10_000_000).contains(&iter) {
                return Err(erro(format!(
                    "as iterações do PBKDF2 precisam ficar entre 1 e 10000000, mas são {iter}"
                )));
            }
            if !(1..=1024).contains(&tam) {
                return Err(erro(format!(
                    "o tamanho da chave do PBKDF2 precisa ficar entre 1 e 1024 bytes, mas é {tam}"
                )));
            }
            let alg = algoritmo(a, 4)?;
            let r = hashes::pbkdf2(
                alg,
                texto(a, 0)?.as_bytes(),
                texto(a, 1)?.as_bytes(),
                iter as u32,
                tam as usize,
            );
            Ok(v_texto(hashes::hex(&r)))
        },
        "cripto.base64" => |_, a| Ok(v_texto(hashes::base64(texto(a, 0)?.as_bytes()))),
        "cripto.base64Url" => |_, a| Ok(v_texto(hashes::base64_url(texto(a, 0)?.as_bytes()))),
        "cripto.deBase64" | "cripto.deBase64Url" => |_, a| {
            let t = texto(a, 0)?;
            let b = hashes::de_base64(&t).ok_or_else(|| {
                erro(format!("{:?} não é Base64 válido", &*t)).sugerindo(
                    "Base64 só tem letras, algarismos, + e / (ou - e _) e talvez = no fim",
                )
            })?;
            utf8(b, "deBase64")
        },
        "cripto.hex" => |_, a| Ok(v_texto(hashes::hex(texto(a, 0)?.as_bytes()))),
        "cripto.deHex" => |_, a| {
            let t = texto(a, 0)?;
            let b = hashes::de_hex(&t).ok_or_else(|| {
                erro(format!("{:?} não é hexadecimal válido", &*t))
                    .sugerindo("hexadecimal tem só 0 a 9 e a a f, em pares (um par por byte)")
            })?;
            utf8(b, "deHex")
        },
        "cripto.césar" => |_, a| Ok(v_texto(cesar(&texto(a, 0)?, opcional_int(a, 1, 3)?))),
        "cripto.decifrarCésar" => {
            |_, a| Ok(v_texto(cesar(&texto(a, 0)?, -opcional_int(a, 1, 3)?)))
        }
        "cripto.rot13" => |_, a| Ok(v_texto(cesar(&texto(a, 0)?, 13))),
        "cripto.vigenère" => |_, a| vigenere(&texto(a, 0)?, &texto(a, 1)?, 1).map(v_texto),
        "cripto.decifrarVigenère" => {
            |_, a| vigenere(&texto(a, 0)?, &texto(a, 1)?, -1).map(v_texto)
        }
        "cripto.atbash" => |_, a| Ok(v_texto(atbash(&texto(a, 0)?))),
        "cripto.transposição" => |_, a| transpor(&texto(a, 0)?, &texto(a, 1)?).map(v_texto),
        "cripto.decifrarTransposição" => {
            |_, a| destranspor(&texto(a, 0)?, &texto(a, 1)?).map(v_texto)
        }
        "cripto.xor" => |_, a| {
            let r = xor_bytes(texto(a, 0)?.as_bytes(), &texto(a, 1)?)?;
            Ok(v_texto(hashes::hex(&r)))
        },
        "cripto.deXor" => |_, a| {
            let t = texto(a, 0)?;
            let b = hashes::de_hex(&t)
                .ok_or_else(|| erro(format!("{:?} não é hexadecimal válido", &*t)))?;
            utf8(xor_bytes(&b, &texto(a, 1)?)?, "deXor")
        },
        "cripto.meninoDoAcre" => |_, a| Ok(v_texto(menino_do_acre(&texto(a, 0)?, tema(a, 1)?))),
        "cripto.deMeninoDoAcre" => {
            |_, a| Ok(v_texto(de_menino_do_acre(&texto(a, 0)?, tema(a, 1)?)))
        }
        "cripto.aes256" => |_, a| {
            let iv = arg(a, 2).map(|_| texto(a, 2)).transpose()?;
            let (k, nonce) = chave_e_nonce(&texto(a, 1)?, iv.as_deref());
            let (mut c, tag) = gcm(&k, &nonce, texto(a, 0)?.as_bytes());
            c.extend_from_slice(&tag);
            Ok(v_texto(hashes::hex(&c)))
        },
        "cripto.deAes256" => |_, a| {
            let iv = arg(a, 2).map(|_| texto(a, 2)).transpose()?;
            Ok(aes_decifrar(&texto(a, 0)?, &texto(a, 1)?, iv.as_deref())
                .map(v_texto)
                .unwrap_or(Valor::Nulo))
        },
        "cripto.rsaGerarChaves" => |vm, a| {
            let bits = opcional_int(a, 0, 32)?;
            gerar_chaves(vm, bits)
        },
        "cripto.rsaCifrar" | "cripto.rsaDecifrar" | "cripto.rsaAssinar" => |_, a| {
            let (m, e, n) = rsa_args(a)?;
            rsa_exp(m, e, n, "o número")
        },
        "cripto.rsaVerificar" => |_, a| {
            let (m, s, e, n) = (int(a, 0)?, int(a, 1)?, int(a, 2)?, int(a, 3)?);
            modulo_rsa(m, n, "a mensagem")?;
            let v = rsa_exp(s, e, n, "a assinatura")?;
            Ok(Valor::Logico(matches!(v, Valor::Inteiro(x) if x == m)))
        },
        "cripto.rsaCifrarTexto" => |_, a| {
            let t = texto(a, 0)?;
            let (e, n) = (int(a, 1)?, int(a, 2)?);
            if n <= 255 {
                return Err(erro(format!(
                    "para cifrar bytes o módulo n precisa ser maior que 255, mas é {n}"
                )));
            }
            let mut r = Vec::with_capacity(t.len());
            for b in t.bytes() {
                r.push(rsa_exp(b as i64, e, n, "o byte")?);
            }
            Ok(Valor::vetor(r))
        },
        "cripto.rsaDecifrarTexto" => {
            |_, a| {
                let v = vetor(a, 0)?.borrow().clone();
                let (d, n) = (int(a, 1)?, int(a, 2)?);
                let mut bytes = Vec::with_capacity(v.len());
                for x in v {
                    let Valor::Inteiro(c) = x else {
                        return Err(crate::tipo_errado(
                            "o texto cifrado precisa ter só inteiros",
                            &x,
                        ));
                    };
                    match rsa_exp(c, d, n, "o número cifrado")? {
                        Valor::Inteiro(b) if (0..=255).contains(&b) => bytes.push(b as u8),
                        _ => return Err(erro(
                            "um número decifrado não é um byte: a chave não é a par da que cifrou",
                        )),
                    }
                }
                utf8(bytes, "rsaDecifrarTexto")
            }
        }
        "cripto.mdcEstendido" => |_, a| {
            let (g, x, y) = mdc_estendido(int(a, 0)? as i128, int(a, 1)? as i128);
            let caber = |n: i128| i64::try_from(n).map_err(|_| gandr_vm::estouro());
            Ok(Valor::Tupla(Rc::from(vec![
                Valor::Inteiro(caber(g)?),
                Valor::Inteiro(caber(x)?),
                Valor::Inteiro(caber(y)?),
            ])))
        },
        "cripto.inversoModular" => |_, a| inverso(int(a, 0)?, int(a, 1)?).map(Valor::Inteiro),
        "cripto.potênciaModular" => {
            |_, a| potencia_modular(int(a, 0)?, int(a, 1)?, int(a, 2)?).map(Valor::Inteiro)
        }
        "cripto.éPrimo" => |_, a| {
            let n = int(a, 0)?;
            Ok(Valor::Logico(n > 1 && miller_rabin(n as u64)))
        },
        "cripto.próximoPrimo" => |_, a| {
            let mut n = int(a, 0)?.max(1) as u64 + 1;
            while !miller_rabin(n) {
                n += 1;
                if n > i64::MAX as u64 {
                    return Err(gandr_vm::estouro());
                }
            }
            Ok(Valor::Inteiro(n as i64))
        },
        "cripto.bytesAleatórios" => |vm, a| {
            let n = bytes_validos(a, 0, 16)?;
            let b = vm.ambiente.bytes_aleatorios(n);
            Ok(Valor::vetor(
                b.into_iter().map(|x| Valor::Inteiro(x as i64)).collect(),
            ))
        },
        "cripto.textoAleatório" | "cripto.sal" => |vm, a| {
            let n = bytes_validos(a, 0, 16)?;
            let b = vm.ambiente.bytes_aleatorios(n);
            Ok(v_texto(hashes::hex(&b)))
        },
        "cripto.inteiroAleatório" => {
            |vm, a| inteiro_aleatorio(vm, int(a, 0)?, int(a, 1)?).map(Valor::Inteiro)
        }
        "cripto.uuid" => |vm, _| Ok(v_texto(uuid(vm))),
        "cripto.iguais" => |_, a| {
            Ok(Valor::Logico(iguais(
                texto(a, 0)?.as_bytes(),
                texto(a, 1)?.as_bytes(),
            )))
        },
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn aes_256_do_fips_197() {
        let k: [u8; 32] = core::array::from_fn(|i| i as u8);
        let p = hashes::de_hex("00112233445566778899aabbccddeeff").unwrap();
        let c = Aes256::novo(&k).cifrar_bloco(&p.try_into().unwrap());
        assert_eq!(hashes::hex(&c), "8ea2b7ca516745bfeafc49904b496089");
    }

    #[test]
    fn gcm_dos_vetores_do_nist() {
        // casos 13 e 14 do documento do GCM: chave e nonce zerados
        let (c, t) = gcm(&[0; 32], &[0; 12], b"");
        assert!(c.is_empty());
        assert_eq!(hashes::hex(&t), "530f8afbc74536b9a963b4f1c4cb738b");
        let (c, t) = gcm(&[0; 32], &[0; 12], &[0; 16]);
        assert_eq!(hashes::hex(&c), "cea7403d4d606b6e074ec5d3baf39d18");
        assert_eq!(hashes::hex(&t), "d0d1c8a799996bf0265b98b5d48ab919");
    }

    #[test]
    fn transposicao_ida_e_volta() {
        for t in ["atacar ao amanhecer", "abc", "", "123456789"] {
            for k in ["zebra", "a", "chave longa demais"] {
                let c = transpor(t, k).unwrap();
                assert_eq!(destranspor(&c, k).unwrap(), t);
            }
        }
        assert_eq!(
            transpor("WEAREDISCOVEREDFLEEATONCE", "ZEBRAS").unwrap(),
            "EVLNACDTESEAROFODEECWIREE"
        );
    }

    #[test]
    fn primos_e_inversos() {
        assert!(miller_rabin(2));
        assert!(miller_rabin(18_446_744_073_709_551_557));
        assert!(!miller_rabin(3_215_031_751)); // pseudoprimo forte para 2, 3, 5 e 7
        assert!(!miller_rabin(561));
        assert_eq!(inverso(3, 11).unwrap(), 4);
        assert!(inverso(4, 8).is_err());
        assert_eq!(potencia_modular(4, 13, 497).unwrap(), 445);
        assert_eq!(mdc_estendido(240, 46), (2, -9, 47));
        assert!(iguais(b"abc", b"abc"));
        assert!(!iguais(b"abc", b"abd"));
        assert!(!iguais(b"abc", b"abcd"));
    }
}
