//! PNG escrito à mão, sem bibliotecas: a descompressão deflate (blocos
//! armazenados, Huffman fixo e Huffman dinâmico) dentro do envelope zlib, os
//! cinco filtros de linha, o entrelaçamento Adam7 e todos os tipos de cor; na
//! escrita, um deflate próprio (LZ77 com tabela de dispersão e Huffman fixo,
//! ou blocos armazenados quando ficam menores), com CRC-32 e Adler-32.
//!
//! As funções daqui só trabalham com bytes; o módulo `imagens` cuida dos
//! valores do Gandr.

/// Imagem decodificada: pixels RGBA de 8 bits, linha por linha.
#[derive(Debug, Clone, PartialEq)]
pub struct Png {
    pub largura: usize,
    pub altura: usize,
    pub rgba: Vec<u8>,
    /// Tipo de cor do arquivo: 0 cinza, 2 RGB, 3 paleta, 4 cinza com alfa, 6 RGBA.
    pub tipo_cor: u8,
}

pub const ASSINATURA: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// Maior imagem aceita (em pixels), para um arquivo malicioso não esgotar a memória.
const MAIOR_IMAGEM: usize = 1 << 26;

// ----- CRC-32 e Adler-32 ------------------------------------------------------------

fn tabela_crc() -> [u32; 256] {
    let mut t = [0u32; 256];
    for (n, item) in t.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *item = c;
    }
    t
}

/// CRC-32 (o polinômio do PNG e do zip).
pub fn crc32(dados: &[u8]) -> u32 {
    thread_local! {
        static TABELA: [u32; 256] = tabela_crc();
    }
    TABELA.with(|t| {
        let mut c = 0xFFFF_FFFFu32;
        for &b in dados {
            c = t[((c ^ b as u32) & 0xFF) as usize] ^ (c >> 8);
        }
        c ^ 0xFFFF_FFFF
    })
}

/// Adler-32 (a soma de conferência do zlib).
pub fn adler32(dados: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for pedaco in dados.chunks(5552) {
        for &x in pedaco {
            a += x as u32;
            b += a;
        }
        a %= 65_521;
        b %= 65_521;
    }
    (b << 16) | a
}

// ----- inflate ------------------------------------------------------------------------

struct Bits<'a> {
    d: &'a [u8],
    pos: usize,
    buf: u64,
    n: u32,
}

impl<'a> Bits<'a> {
    fn novo(d: &'a [u8]) -> Self {
        Bits {
            d,
            pos: 0,
            buf: 0,
            n: 0,
        }
    }

    /// Lê `n` bits (até 16), o primeiro bit lido é o menos significativo.
    fn ler(&mut self, n: u32) -> Result<u32, String> {
        while self.n < n {
            let Some(&b) = self.d.get(self.pos) else {
                return Err("os dados comprimidos acabaram antes do fim".into());
            };
            self.pos += 1;
            self.buf |= (b as u64) << self.n;
            self.n += 8;
        }
        let r = (self.buf & ((1u64 << n) - 1)) as u32;
        self.buf >>= n;
        self.n -= n;
        Ok(r)
    }

    /// Descarta os bits até o fim do byte atual (antes de um bloco armazenado).
    fn alinhar(&mut self) {
        let sobra = self.n % 8;
        self.buf >>= sobra;
        self.n -= sobra;
    }
}

/// Código de Huffman canônico: quantos códigos há de cada comprimento e os
/// símbolos em ordem de código (como no `puff.c` de Mark Adler).
struct Huffman {
    contagem: [u16; 16],
    simbolos: Vec<u16>,
}

impl Huffman {
    fn novo(comprimentos: &[u8]) -> Result<Huffman, String> {
        let mut contagem = [0u16; 16];
        for &c in comprimentos {
            contagem[c as usize] += 1;
        }
        // confere que o código não pede mais códigos do que cabem
        let mut sobra: i32 = 1;
        for &c in &contagem[1..] {
            sobra = (sobra << 1) - c as i32;
            if sobra < 0 {
                return Err("tabela de Huffman com códigos demais".into());
            }
        }
        let mut deslocamento = [0u16; 16];
        for i in 1..15 {
            deslocamento[i + 1] = deslocamento[i] + contagem[i];
        }
        let mut simbolos = vec![0u16; comprimentos.len()];
        for (s, &c) in comprimentos.iter().enumerate() {
            if c != 0 {
                simbolos[deslocamento[c as usize] as usize] = s as u16;
                deslocamento[c as usize] += 1;
            }
        }
        contagem[0] = 0;
        Ok(Huffman { contagem, simbolos })
    }

    fn decodificar(&self, b: &mut Bits) -> Result<u16, String> {
        let (mut codigo, mut primeiro, mut indice) = (0i32, 0i32, 0i32);
        for comp in 1..16 {
            codigo |= b.ler(1)? as i32;
            let n = self.contagem[comp] as i32;
            if codigo - n < primeiro {
                return self
                    .simbolos
                    .get((indice + codigo - primeiro) as usize)
                    .copied()
                    .ok_or_else(|| "código de Huffman inválido".to_string());
            }
            indice += n;
            primeiro += n;
            primeiro <<= 1;
            codigo <<= 1;
        }
        Err("código de Huffman inválido".into())
    }
}

const BASE_COMP: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const EXTRA_COMP: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const BASE_DIST: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const EXTRA_DIST: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];
/// Ordem em que os comprimentos do código dos comprimentos aparecem no bloco dinâmico.
const ORDEM_COMPRIMENTOS: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
];

fn comprimentos_fixos() -> (Vec<u8>, Vec<u8>) {
    let mut lit = vec![8u8; 288];
    for c in lit.iter_mut().take(256).skip(144) {
        *c = 9;
    }
    for c in lit.iter_mut().take(280).skip(256) {
        *c = 7;
    }
    (lit, vec![5u8; 30])
}

fn bloco_huffman(
    b: &mut Bits,
    saida: &mut Vec<u8>,
    lit: &Huffman,
    dist: &Huffman,
    limite: usize,
) -> Result<(), String> {
    loop {
        let s = lit.decodificar(b)? as usize;
        match s {
            0..=255 => saida.push(s as u8),
            256 => return Ok(()),
            _ => {
                let i = s - 257;
                if i >= 29 {
                    return Err("comprimento inválido".into());
                }
                let comp = BASE_COMP[i] as usize + b.ler(EXTRA_COMP[i] as u32)? as usize;
                let d = dist.decodificar(b)? as usize;
                if d >= 30 {
                    return Err("distância inválida".into());
                }
                let distancia = BASE_DIST[d] as usize + b.ler(EXTRA_DIST[d] as u32)? as usize;
                if distancia > saida.len() {
                    return Err("distância antes do começo dos dados".into());
                }
                let ini = saida.len() - distancia;
                for k in 0..comp {
                    let x = saida[ini + k];
                    saida.push(x);
                }
            }
        }
        if saida.len() > limite {
            return Err("os dados descomprimidos passam do tamanho esperado".into());
        }
    }
}

/// Descomprime um fluxo deflate puro (RFC 1951).
pub fn inflar(d: &[u8], limite: usize) -> Result<Vec<u8>, String> {
    let mut b = Bits::novo(d);
    let mut saida = Vec::new();
    loop {
        let fim = b.ler(1)? == 1;
        match b.ler(2)? {
            0 => {
                b.alinhar();
                let len = b.ler(16)? as usize;
                let nlen = b.ler(16)? as usize;
                if len != (!nlen & 0xFFFF) {
                    return Err("bloco armazenado com tamanho corrompido".into());
                }
                // depois de alinhar o acumulador está vazio: os bytes vêm direto
                let ini = b.pos;
                let pedaco =
                    b.d.get(ini..ini + len)
                        .ok_or("os dados comprimidos acabaram antes do fim")?;
                saida.extend_from_slice(pedaco);
                b.pos += len;
            }
            1 => {
                let (l, dd) = comprimentos_fixos();
                let lit = Huffman::novo(&l)?;
                let dist = Huffman::novo(&dd)?;
                bloco_huffman(&mut b, &mut saida, &lit, &dist, limite)?;
            }
            2 => {
                let nlit = b.ler(5)? as usize + 257;
                let ndist = b.ler(5)? as usize + 1;
                let ncod = b.ler(4)? as usize + 4;
                if nlit > 286 || ndist > 30 {
                    return Err("bloco dinâmico com códigos demais".into());
                }
                let mut comp_cod = [0u8; 19];
                for &i in ORDEM_COMPRIMENTOS.iter().take(ncod) {
                    comp_cod[i] = b.ler(3)? as u8;
                }
                let cod = Huffman::novo(&comp_cod)?;
                let mut comps = Vec::with_capacity(nlit + ndist);
                while comps.len() < nlit + ndist {
                    let s = cod.decodificar(&mut b)?;
                    match s {
                        0..=15 => comps.push(s as u8),
                        16 => {
                            let &ultimo =
                                comps.last().ok_or("repetição sem comprimento anterior")?;
                            for _ in 0..3 + b.ler(2)? {
                                comps.push(ultimo);
                            }
                        }
                        17 => {
                            let n = 3 + b.ler(3)? as usize;
                            comps.extend(std::iter::repeat_n(0, n));
                        }
                        _ => {
                            let n = 11 + b.ler(7)? as usize;
                            comps.extend(std::iter::repeat_n(0, n));
                        }
                    }
                }
                if comps.len() > nlit + ndist {
                    return Err("comprimentos demais no bloco dinâmico".into());
                }
                if comps[256] == 0 {
                    return Err("bloco dinâmico sem o código de fim".into());
                }
                let lit = Huffman::novo(&comps[..nlit])?;
                let dist = Huffman::novo(&comps[nlit..])?;
                bloco_huffman(&mut b, &mut saida, &lit, &dist, limite)?;
            }
            _ => return Err("tipo de bloco deflate inválido".into()),
        }
        if saida.len() > limite {
            return Err("os dados descomprimidos passam do tamanho esperado".into());
        }
        if fim {
            return Ok(saida);
        }
    }
}

/// Descomprime dados no envelope zlib (RFC 1950), conferindo o Adler-32.
pub fn inflar_zlib(d: &[u8], limite: usize) -> Result<Vec<u8>, String> {
    if d.len() < 6 {
        return Err("dados zlib curtos demais".into());
    }
    let (cmf, flg) = (d[0], d[1]);
    if cmf & 0x0F != 8 || cmf >> 4 > 7 {
        return Err("os dados não usam deflate".into());
    }
    if !((cmf as u16) << 8 | flg as u16).is_multiple_of(31) {
        return Err("cabeçalho zlib corrompido".into());
    }
    if flg & 0x20 != 0 {
        return Err("dicionário zlib predefinido não é aceito".into());
    }
    let saida = inflar(&d[2..], limite)?;
    let n = d.len();
    let esperado = u32::from_be_bytes([d[n - 4], d[n - 3], d[n - 2], d[n - 1]]);
    if adler32(&saida) != esperado {
        return Err("a soma Adler-32 não confere: os dados estão corrompidos".into());
    }
    Ok(saida)
}

// ----- deflate ----------------------------------------------------------------------

struct Escritor {
    saida: Vec<u8>,
    buf: u64,
    n: u32,
}

impl Escritor {
    fn novo() -> Self {
        Escritor {
            saida: Vec::new(),
            buf: 0,
            n: 0,
        }
    }

    /// Escreve `n` bits de `v`, o menos significativo primeiro.
    fn bits(&mut self, v: u32, n: u32) {
        self.buf |= (v as u64) << self.n;
        self.n += n;
        while self.n >= 8 {
            self.saida.push(self.buf as u8);
            self.buf >>= 8;
            self.n -= 8;
        }
    }

    /// Escreve um código de Huffman (que vai do bit mais significativo para o menos).
    fn codigo(&mut self, c: u32, n: u32) {
        let mut r = 0;
        for i in 0..n {
            r |= ((c >> i) & 1) << (n - 1 - i);
        }
        self.bits(r, n);
    }

    fn terminar(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.saida.push(self.buf as u8);
        }
        self.saida
    }
}

fn literal_fixo(e: &mut Escritor, s: u32) {
    match s {
        0..=143 => e.codigo(0x30 + s, 8),
        144..=255 => e.codigo(0x190 + s - 144, 9),
        256..=279 => e.codigo(s - 256, 7),
        _ => e.codigo(0xC0 + s - 280, 8),
    }
}

fn indice_base(base: &[u16], v: usize) -> usize {
    base.iter().rposition(|&b| b as usize <= v).unwrap_or(0)
}

/// Pares (comprimento, distância) ou literais achados pelo LZ77.
enum Pedaco {
    Literal(u8),
    Copia(usize, usize),
}

fn lz77(d: &[u8]) -> Vec<Pedaco> {
    const JANELA: usize = 32 * 1024;
    const BITS: u32 = 15;
    const CADEIA: usize = 64;
    let mut cabeca = vec![usize::MAX; 1 << BITS];
    let mut anterior = vec![usize::MAX; d.len()];
    let disp = |i: usize| -> usize {
        let v = (d[i] as u32) << 16 | (d[i + 1] as u32) << 8 | d[i + 2] as u32;
        (v.wrapping_mul(2_654_435_761) >> (32 - BITS)) as usize
    };
    let mut r = Vec::new();
    let mut i = 0;
    let inserir = |i: usize, cabeca: &mut Vec<usize>, anterior: &mut Vec<usize>| {
        if i + 2 < d.len() {
            let h = disp(i);
            anterior[i] = cabeca[h];
            cabeca[h] = i;
        }
    };
    while i < d.len() {
        let mut melhor = (0usize, 0usize);
        if i + 2 < d.len() {
            let mut cand = cabeca[disp(i)];
            let mut voltas = 0;
            while cand != usize::MAX && i - cand <= JANELA && voltas < CADEIA {
                let max = (d.len() - i).min(258);
                let mut n = 0;
                while n < max && d[cand + n] == d[i + n] {
                    n += 1;
                }
                if n > melhor.0 {
                    melhor = (n, i - cand);
                    if n == max {
                        break;
                    }
                }
                cand = anterior[cand];
                voltas += 1;
            }
        }
        if melhor.0 >= 3 {
            for k in 0..melhor.0 {
                inserir(i + k, &mut cabeca, &mut anterior);
            }
            r.push(Pedaco::Copia(melhor.0, melhor.1));
            i += melhor.0;
        } else {
            inserir(i, &mut cabeca, &mut anterior);
            r.push(Pedaco::Literal(d[i]));
            i += 1;
        }
    }
    r
}

fn deflate_fixo(d: &[u8]) -> Vec<u8> {
    let mut e = Escritor::novo();
    e.bits(1, 1); // último bloco
    e.bits(1, 2); // Huffman fixo
    for p in lz77(d) {
        match p {
            Pedaco::Literal(b) => literal_fixo(&mut e, b as u32),
            Pedaco::Copia(comp, dist) => {
                let i = indice_base(&BASE_COMP, comp);
                literal_fixo(&mut e, 257 + i as u32);
                e.bits((comp - BASE_COMP[i] as usize) as u32, EXTRA_COMP[i] as u32);
                let j = indice_base(&BASE_DIST, dist);
                e.codigo(j as u32, 5);
                e.bits((dist - BASE_DIST[j] as usize) as u32, EXTRA_DIST[j] as u32);
            }
        }
    }
    literal_fixo(&mut e, 256);
    e.terminar()
}

fn deflate_armazenado(d: &[u8]) -> Vec<u8> {
    let mut s = Vec::with_capacity(d.len() + d.len() / 65_535 * 5 + 5);
    let pedacos: Vec<&[u8]> = if d.is_empty() {
        vec![&[]]
    } else {
        d.chunks(65_535).collect()
    };
    let n = pedacos.len();
    for (i, p) in pedacos.into_iter().enumerate() {
        s.push(if i + 1 == n { 1 } else { 0 });
        let len = p.len() as u16;
        s.extend_from_slice(&len.to_le_bytes());
        s.extend_from_slice(&(!len).to_le_bytes());
        s.extend_from_slice(p);
    }
    s
}

/// Comprime em deflate: Huffman fixo com LZ77, ou blocos armazenados se
/// ficarem menores (dados que não se repetem).
pub fn deflate(d: &[u8]) -> Vec<u8> {
    let fixo = deflate_fixo(d);
    if fixo.len() <= d.len() + 5 {
        fixo
    } else {
        deflate_armazenado(d)
    }
}

/// Comprime no envelope zlib, com o Adler-32 no fim.
pub fn deflate_zlib(d: &[u8]) -> Vec<u8> {
    let mut s = vec![0x78, 0x01];
    s.extend(deflate(d));
    s.extend_from_slice(&adler32(d).to_be_bytes());
    s
}

// ----- PNG: leitura ------------------------------------------------------------------

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = a as i16 + b as i16 - c as i16;
    let (pa, pb, pc) = (
        (p - a as i16).abs(),
        (p - b as i16).abs(),
        (p - c as i16).abs(),
    );
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

/// Desfaz os filtros das linhas de uma imagem (ou passo do Adam7) de
/// `linhas` linhas com `bytes_linha` bytes cada e `bpp` bytes por pixel.
fn desfiltrar(
    dados: &[u8],
    linhas: usize,
    bytes_linha: usize,
    bpp: usize,
) -> Result<Vec<u8>, String> {
    let mut r = vec![0u8; linhas * bytes_linha];
    for y in 0..linhas {
        let ini = y * (bytes_linha + 1);
        let filtro = *dados.get(ini).ok_or("faltam linhas na imagem")?;
        let linha = dados
            .get(ini + 1..ini + 1 + bytes_linha)
            .ok_or("faltam bytes numa linha da imagem")?;
        for x in 0..bytes_linha {
            let a = if x >= bpp {
                r[y * bytes_linha + x - bpp]
            } else {
                0
            };
            let b = if y > 0 {
                r[(y - 1) * bytes_linha + x]
            } else {
                0
            };
            let c = if x >= bpp && y > 0 {
                r[(y - 1) * bytes_linha + x - bpp]
            } else {
                0
            };
            let v = linha[x];
            r[y * bytes_linha + x] = match filtro {
                0 => v,
                1 => v.wrapping_add(a),
                2 => v.wrapping_add(b),
                3 => v.wrapping_add(((a as u16 + b as u16) / 2) as u8),
                4 => v.wrapping_add(paeth(a, b, c)),
                f => return Err(format!("filtro de linha desconhecido ({f})")),
            };
        }
    }
    Ok(r)
}

struct Cabecalho {
    largura: usize,
    altura: usize,
    bits: u8,
    tipo: u8,
    entrelacado: bool,
}

impl Cabecalho {
    fn canais(&self) -> usize {
        match self.tipo {
            0 | 3 => 1,
            4 => 2,
            2 => 3,
            _ => 4,
        }
    }

    fn bytes_linha(&self, largura: usize) -> usize {
        (largura * self.canais() * self.bits as usize).div_ceil(8)
    }

    fn bpp(&self) -> usize {
        (self.canais() * self.bits as usize).div_ceil(8).max(1)
    }
}

/// Amostra `i` (de `bits` bits) de uma linha desfiltrada, em 0..=máximo.
fn amostra(linha: &[u8], i: usize, bits: u8) -> u16 {
    match bits {
        16 => u16::from_be_bytes([linha[2 * i], linha[2 * i + 1]]),
        8 => linha[i] as u16,
        b => {
            let por_byte = 8 / b as usize;
            let byte = linha[i / por_byte];
            let desl = 8 - b as usize * (i % por_byte + 1);
            ((byte >> desl) & ((1u8 << b) - 1)) as u16
        }
    }
}

struct Cores<'a> {
    cab: &'a Cabecalho,
    paleta: &'a [[u8; 3]],
    alfa_paleta: &'a [u8],
    transparente: Option<[u16; 3]>,
}

impl Cores<'_> {
    /// Converte a amostra para 8 bits.
    fn oito(&self, v: u16) -> u8 {
        match self.cab.bits {
            16 => (v >> 8) as u8,
            8 => v as u8,
            b => (v as u32 * 255 / ((1u32 << b) - 1)) as u8,
        }
    }

    fn pixel(&self, linha: &[u8], x: usize) -> Result<[u8; 4], String> {
        let b = self.cab.bits;
        let n = self.cab.canais();
        let s = |k: usize| amostra(linha, x * n + k, b);
        Ok(match self.cab.tipo {
            0 => {
                let v = s(0);
                let g = self.oito(v);
                let a = if self.transparente.is_some_and(|t| t[0] == v) {
                    0
                } else {
                    255
                };
                [g, g, g, a]
            }
            2 => {
                let (r, g, bb) = (s(0), s(1), s(2));
                let a = if self.transparente == Some([r, g, bb]) {
                    0
                } else {
                    255
                };
                [self.oito(r), self.oito(g), self.oito(bb), a]
            }
            3 => {
                let i = s(0) as usize;
                let c = self
                    .paleta
                    .get(i)
                    .ok_or_else(|| format!("índice {i} fora da paleta"))?;
                [
                    c[0],
                    c[1],
                    c[2],
                    self.alfa_paleta.get(i).copied().unwrap_or(255),
                ]
            }
            4 => {
                let g = self.oito(s(0));
                [g, g, g, self.oito(s(1))]
            }
            _ => [
                self.oito(s(0)),
                self.oito(s(1)),
                self.oito(s(2)),
                self.oito(s(3)),
            ],
        })
    }
}

/// Passos do entrelaçamento Adam7: (x inicial, y inicial, passo x, passo y).
const ADAM7: [(usize, usize, usize, usize); 7] = [
    (0, 0, 8, 8),
    (4, 0, 8, 8),
    (0, 4, 4, 8),
    (2, 0, 4, 4),
    (0, 2, 2, 4),
    (1, 0, 2, 2),
    (0, 1, 1, 2),
];

/// Lê um arquivo PNG.
pub fn decodificar(b: &[u8]) -> Result<Png, String> {
    if b.len() < 8 || b[..8] != ASSINATURA {
        return Err("o arquivo não começa com a assinatura do PNG".into());
    }
    let mut pos = 8;
    let mut cab: Option<Cabecalho> = None;
    let mut paleta: Vec<[u8; 3]> = Vec::new();
    let mut alfa_paleta: Vec<u8> = Vec::new();
    let mut transparente = None;
    let mut idat = Vec::new();
    let mut terminou = false;
    while pos + 12 <= b.len() {
        let len = u32::from_be_bytes([b[pos], b[pos + 1], b[pos + 2], b[pos + 3]]) as usize;
        let tipo = &b[pos + 4..pos + 8];
        let nome = String::from_utf8_lossy(tipo).into_owned();
        let fim = pos
            .checked_add(12 + len)
            .filter(|&f| f <= b.len())
            .ok_or_else(|| format!("o pedaço {nome} passa do fim do arquivo"))?;
        let dados = &b[pos + 8..pos + 8 + len];
        let crc = u32::from_be_bytes([b[fim - 4], b[fim - 3], b[fim - 2], b[fim - 1]]);
        if crc32(&b[pos + 4..pos + 8 + len]) != crc {
            return Err(format!(
                "o CRC do pedaço {nome} não confere: o arquivo está corrompido"
            ));
        }
        match tipo {
            b"IHDR" => {
                if len != 13 {
                    return Err("pedaço IHDR com tamanho errado".into());
                }
                let l = u32::from_be_bytes([dados[0], dados[1], dados[2], dados[3]]) as usize;
                let a = u32::from_be_bytes([dados[4], dados[5], dados[6], dados[7]]) as usize;
                let (bits, tipo_cor) = (dados[8], dados[9]);
                let valido = matches!(
                    (tipo_cor, bits),
                    (0, 1 | 2 | 4 | 8 | 16) | (3, 1 | 2 | 4 | 8) | (2 | 4 | 6, 8 | 16)
                );
                if !valido {
                    return Err(format!(
                        "combinação de tipo de cor {tipo_cor} e {bits} bits não existe no PNG"
                    ));
                }
                if dados[10] != 0 || dados[11] != 0 || dados[12] > 1 {
                    return Err(
                        "método de compressão, filtro ou entrelaçamento desconhecido".into(),
                    );
                }
                if l == 0 || a == 0 || l.saturating_mul(a) > MAIOR_IMAGEM {
                    return Err(format!("tamanho de imagem não aceito ({l} x {a})"));
                }
                cab = Some(Cabecalho {
                    largura: l,
                    altura: a,
                    bits,
                    tipo: tipo_cor,
                    entrelacado: dados[12] == 1,
                });
            }
            b"PLTE" => {
                paleta = dados
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .map(|c| [c[0], c[1], c[2]])
                    .collect();
            }
            b"tRNS" => {
                let c = cab.as_ref().ok_or("pedaço tRNS antes do IHDR")?;
                match c.tipo {
                    3 => alfa_paleta = dados.to_vec(),
                    0 if len >= 2 => {
                        transparente = Some([u16::from_be_bytes([dados[0], dados[1]]), 0, 0])
                    }
                    2 if len >= 6 => {
                        transparente = Some([
                            u16::from_be_bytes([dados[0], dados[1]]),
                            u16::from_be_bytes([dados[2], dados[3]]),
                            u16::from_be_bytes([dados[4], dados[5]]),
                        ])
                    }
                    _ => {}
                }
            }
            b"IDAT" => idat.extend_from_slice(dados),
            b"IEND" => {
                terminou = true;
                break;
            }
            t if t[0].is_ascii_uppercase() => {
                return Err(format!("pedaço obrigatório desconhecido: {nome}"));
            }
            _ => {}
        }
        pos = fim;
    }
    let cab = cab.ok_or("o arquivo não tem o pedaço IHDR")?;
    if !terminou {
        return Err("o arquivo acaba sem o pedaço IEND".into());
    }
    if cab.tipo == 3 && paleta.is_empty() {
        return Err("imagem com paleta sem o pedaço PLTE".into());
    }
    let passos: Vec<(usize, usize, usize, usize)> = if cab.entrelacado {
        ADAM7.to_vec()
    } else {
        vec![(0, 0, 1, 1)]
    };
    let tamanho_passo = |&(x0, y0, dx, dy): &(usize, usize, usize, usize)| {
        let l = (cab.largura + dx - 1 - x0) / dx;
        let a = (cab.altura + dy - 1 - y0) / dy;
        (l, a)
    };
    let esperado: usize = passos
        .iter()
        .map(|p| {
            let (l, a) = tamanho_passo(p);
            if l == 0 || a == 0 {
                0
            } else {
                a * (cab.bytes_linha(l) + 1)
            }
        })
        .sum();
    let bruto = inflar_zlib(&idat, esperado)?;
    if bruto.len() < esperado {
        return Err("faltam dados de pixels na imagem".into());
    }
    let cores = Cores {
        cab: &cab,
        paleta: &paleta,
        alfa_paleta: &alfa_paleta,
        transparente,
    };
    let mut rgba = vec![0u8; cab.largura * cab.altura * 4];
    let mut ini = 0;
    for p in &passos {
        let (l, a) = tamanho_passo(p);
        if l == 0 || a == 0 {
            continue;
        }
        let bl = cab.bytes_linha(l);
        let n = a * (bl + 1);
        let linhas = desfiltrar(&bruto[ini..ini + n], a, bl, cab.bpp())?;
        ini += n;
        for y in 0..a {
            let linha = &linhas[y * bl..(y + 1) * bl];
            for x in 0..l {
                let (px, py) = (p.0 + x * p.2, p.1 + y * p.3);
                let c = cores.pixel(linha, x)?;
                let k = (py * cab.largura + px) * 4;
                rgba[k..k + 4].copy_from_slice(&c);
            }
        }
    }
    Ok(Png {
        largura: cab.largura,
        altura: cab.altura,
        rgba,
        tipo_cor: cab.tipo,
    })
}

// ----- PNG: escrita ------------------------------------------------------------------

fn pedaco(s: &mut Vec<u8>, tipo: &[u8; 4], dados: &[u8]) {
    s.extend_from_slice(&(dados.len() as u32).to_be_bytes());
    let ini = s.len();
    s.extend_from_slice(tipo);
    s.extend_from_slice(dados);
    let crc = crc32(&s[ini..]);
    s.extend_from_slice(&crc.to_be_bytes());
}

/// Escolhe, para cada linha, o filtro que deixa os bytes mais perto de zero
/// (a heurística da soma dos valores absolutos, sugerida pela especificação).
fn filtrar(linhas: &[u8], altura: usize, bytes_linha: usize, bpp: usize) -> Vec<u8> {
    let mut r = Vec::with_capacity(altura * (bytes_linha + 1));
    let mut candidato = vec![0u8; bytes_linha];
    let mut melhor = vec![0u8; bytes_linha];
    for y in 0..altura {
        let linha = &linhas[y * bytes_linha..(y + 1) * bytes_linha];
        let anterior = (y > 0).then(|| &linhas[(y - 1) * bytes_linha..y * bytes_linha]);
        let mut melhor_filtro = 0u8;
        let mut melhor_soma = u64::MAX;
        for f in 0..5u8 {
            for x in 0..bytes_linha {
                let a = if x >= bpp { linha[x - bpp] } else { 0 };
                let b = anterior.map_or(0, |p| p[x]);
                let c = if x >= bpp {
                    anterior.map_or(0, |p| p[x - bpp])
                } else {
                    0
                };
                candidato[x] = match f {
                    0 => linha[x],
                    1 => linha[x].wrapping_sub(a),
                    2 => linha[x].wrapping_sub(b),
                    3 => linha[x].wrapping_sub(((a as u16 + b as u16) / 2) as u8),
                    _ => linha[x].wrapping_sub(paeth(a, b, c)),
                };
            }
            let soma: u64 = candidato
                .iter()
                .map(|&v| (v as i8).unsigned_abs() as u64)
                .sum();
            if soma < melhor_soma {
                melhor_soma = soma;
                melhor_filtro = f;
                melhor.copy_from_slice(&candidato);
            }
        }
        r.push(melhor_filtro);
        r.extend_from_slice(&melhor);
    }
    r
}

/// Grava pixels RGBA de 8 bits em PNG (RGB se todos forem opacos).
pub fn codificar(largura: usize, altura: usize, rgba: &[u8]) -> Vec<u8> {
    let opaca = rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255);
    let canais = if opaca { 3 } else { 4 };
    let linhas: Vec<u8> = if opaca {
        rgba.as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect()
    } else {
        rgba.to_vec()
    };
    let bytes_linha = largura * canais;
    let filtrado = filtrar(&linhas, altura, bytes_linha, canais);
    let mut s = ASSINATURA.to_vec();
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&(largura as u32).to_be_bytes());
    ihdr.extend_from_slice(&(altura as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, if opaca { 2 } else { 6 }, 0, 0, 0]);
    pedaco(&mut s, b"IHDR", &ihdr);
    pedaco(&mut s, b"IDAT", &deflate_zlib(&filtrado));
    pedaco(&mut s, b"IEND", &[]);
    s
}

/// Base64 (para pôr um PNG dentro de um SVG).
pub fn base64(d: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len().div_ceil(3) * 4);
    for c in d.chunks(3) {
        let n = (c[0] as u32) << 16
            | (c.get(1).copied().unwrap_or(0) as u32) << 8
            | c.get(2).copied().unwrap_or(0) as u32;
        s.push(A[(n >> 18) as usize & 63] as char);
        s.push(A[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 {
            A[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        s.push(if c.len() > 2 {
            A[n as usize & 63] as char
        } else {
            '='
        });
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn crc_e_adler_conhecidos() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        assert_eq!(crc32(b"IEND"), 0xAE42_6082);
    }

    #[test]
    fn deflate_ida_e_volta() {
        let textos: Vec<Vec<u8>> = vec![
            Vec::new(),
            b"a".to_vec(),
            b"abcabcabcabcabcabcabcabc".repeat(50),
            (0..70_000u32).map(|i| (i * 7919 % 251) as u8).collect(),
            vec![0u8; 100_000],
        ];
        for t in textos {
            let z = deflate_zlib(&t);
            assert_eq!(inflar_zlib(&z, usize::MAX).unwrap(), t);
        }
    }

    fn dados_teste(nome: &str) -> Vec<u8> {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("dados_teste/png")
            .join(nome);
        std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    }

    #[test]
    fn inflar_blocos_dinamicos_do_zlib() {
        // comprimido pelo zlib de referência (nível 9, blocos dinâmicos)
        let z = dados_teste("texto.z");
        assert_eq!(
            inflar_zlib(&z, usize::MAX).unwrap(),
            dados_teste("texto.txt")
        );
        let mut ruim = z.clone();
        let n = ruim.len();
        ruim[n - 1] ^= 1;
        assert!(inflar_zlib(&ruim, usize::MAX)
            .unwrap_err()
            .contains("Adler-32"));
    }

    #[test]
    fn png_de_referencia() {
        // gerados pelo Pillow, pelo ImageMagick e por um gerador próprio que
        // usa todos os filtros, todos os tipos de cor e profundidades, tRNS
        // e entrelaçamento Adam7; o .rgba ao lado tem os pixels esperados
        let pasta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("dados_teste/png");
        let mut nomes: Vec<String> = std::fs::read_dir(&pasta)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".png"))
            .collect();
        nomes.sort();
        assert!(nomes.len() >= 20);
        for n in nomes {
            let png = decodificar(&dados_teste(&n)).unwrap_or_else(|e| panic!("{n}: {e}"));
            let esperado = dados_teste(&n.replace(".png", ".rgba"));
            assert_eq!(png.rgba, esperado, "{n}");
        }
    }

    #[test]
    fn png_ida_e_volta() {
        for (l, a) in [(1, 1), (3, 2), (17, 9), (64, 33)] {
            let mut rgba = Vec::new();
            for y in 0..a {
                for x in 0..l {
                    rgba.extend_from_slice(&[
                        (x * 13) as u8,
                        (y * 29) as u8,
                        ((x + y) * 7) as u8,
                        if (x + y) % 5 == 0 { 128 } else { 255 },
                    ]);
                }
            }
            let png = codificar(l, a, &rgba);
            let d = decodificar(&png).unwrap();
            assert_eq!((d.largura, d.altura), (l, a));
            assert_eq!(d.rgba, rgba);
        }
    }

    #[test]
    fn png_corrompido_da_erro() {
        let mut png = codificar(4, 4, &[200u8; 64]);
        let n = png.len();
        png[n - 20] ^= 0x55;
        assert!(decodificar(&png).is_err());
        assert!(decodificar(b"nada").is_err());
    }
}
