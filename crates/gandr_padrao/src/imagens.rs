//! Módulo `imagens`: a imagem como matriz de pixels, cores RGBA com nomes em
//! português, leitura e escrita de Netpbm (PBM, PGM e PPM, em texto e em
//! binário) e de PNG (`crate::png`), operações didáticas (tons de cinza,
//! negativo, brilho, contraste, limiar, espelhos, giro, recorte,
//! redimensionamento, convolução, Sobel, histograma), desenho (linha,
//! retângulo, círculo, balde de tinta) e a imagem no terminal em blocos
//! coloridos.
//!
//! O módulo `gráfico` usa daqui a rasterização (polígonos e linhas grossas
//! com transparência) para gravar PNG.

use crate::nativos::{com, como};
use crate::{arg, int, real, texto, v_texto};
use gandr_semantica::Receptor;
use gandr_vm::nativo::Vista;
use gandr_vm::{ErroExec, FnNativa, Resultado, Valor, ValorNativo, Vm};
use std::any::Any;
use std::cell::RefCell;
use std::collections::VecDeque;

// ----- cores -------------------------------------------------------------------------

pub(crate) type Rgba = [u8; 4];

pub(crate) const PRETO: Rgba = [0, 0, 0, 255];
pub(crate) const BRANCO: Rgba = [255, 255, 255, 255];

/// Cores com nome (o nome é comparado sem acentos, maiúsculas nem espaços).
pub(crate) const CORES: &[(&str, Rgba)] = &[
    ("preto", [0, 0, 0, 255]),
    ("branco", [255, 255, 255, 255]),
    ("vermelho", [255, 0, 0, 255]),
    ("verde", [0, 255, 0, 255]),
    ("azul", [0, 0, 255, 255]),
    ("amarelo", [255, 255, 0, 255]),
    ("ciano", [0, 255, 255, 255]),
    ("magenta", [255, 0, 255, 255]),
    ("laranja", [255, 165, 0, 255]),
    ("roxo", [128, 0, 128, 255]),
    ("rosa", [255, 192, 203, 255]),
    ("marrom", [139, 69, 19, 255]),
    ("cinza", [128, 128, 128, 255]),
    ("cinzaClaro", [211, 211, 211, 255]),
    ("cinzaEscuro", [64, 64, 64, 255]),
    ("verdeEscuro", [0, 100, 0, 255]),
    ("verdeClaro", [144, 238, 144, 255]),
    ("vermelhoEscuro", [139, 0, 0, 255]),
    ("azulEscuro", [0, 0, 139, 255]),
    ("azulClaro", [173, 216, 230, 255]),
    ("azulMarinho", [0, 0, 128, 255]),
    ("violeta", [238, 130, 238, 255]),
    ("anil", [75, 0, 130, 255]),
    ("lilás", [200, 162, 200, 255]),
    ("turquesa", [64, 224, 208, 255]),
    ("dourado", [255, 215, 0, 255]),
    ("prata", [192, 192, 192, 255]),
    ("bege", [245, 245, 220, 255]),
    ("creme", [255, 253, 208, 255]),
    ("vinho", [128, 0, 32, 255]),
    ("oliva", [128, 128, 0, 255]),
    ("salmão", [250, 128, 114, 255]),
    ("transparente", [0, 0, 0, 0]),
];

fn normalizar_nome(n: &str) -> String {
    gandr_diagnosticos::sem_acentos(n)
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_' && *c != '-')
        .flat_map(|c| c.to_lowercase())
        .collect()
}

pub(crate) fn cor_por_nome(n: &str) -> Option<Rgba> {
    let alvo = normalizar_nome(n);
    CORES
        .iter()
        .find(|(nome, _)| normalizar_nome(nome) == alvo)
        .map(|c| c.1)
}

fn hex(t: &str) -> Option<Rgba> {
    let h = t.strip_prefix('#')?;
    let d = |i: usize, n: usize| u8::from_str_radix(h.get(i..i + n)?, 16).ok();
    match h.len() {
        3 => Some([d(0, 1)? * 17, d(1, 1)? * 17, d(2, 1)? * 17, 255]),
        6 => Some([d(0, 2)?, d(2, 2)?, d(4, 2)?, 255]),
        8 => Some([d(0, 2)?, d(2, 2)?, d(4, 2)?, d(6, 2)?]),
        _ => None,
    }
}

fn canal(v: &Valor) -> Option<u8> {
    match v {
        Valor::Inteiro(n) => Some((*n).clamp(0, 255) as u8),
        Valor::Real(r) if r.is_finite() => Some(r.round().clamp(0.0, 255.0) as u8),
        _ => None,
    }
}

fn erro_cor(v: &Valor) -> ErroExec {
    let mut e = ErroExec::new_tipo(format!("{} não é uma cor", v.exibir_literal(&[])));
    if let Valor::Texto(t) = v {
        let nomes: Vec<&str> = CORES.iter().map(|c| c.0).collect();
        if let Some(s) = gandr_diagnosticos::mais_parecido(t, nomes.iter().copied()) {
            return e.sugerindo(format!("você quis dizer \"{s}\"?"));
        }
        e = e.sugerindo(
            "use um nome (\"azul\"), \"#rrggbb\", uma tupla (r, g, b) ou imagens.cor(r, g, b)",
        );
    }
    e
}

/// Lê uma cor de um valor: nome, "#rrggbb", tupla ou vetor (r, g, b[, a]),
/// inteiro (cinza) ou cor de `imagens.cor`.
pub(crate) fn cor_de(v: &Valor) -> Resultado<Rgba> {
    match v {
        Valor::Texto(t) => cor_por_nome(t)
            .or_else(|| hex(t))
            .ok_or_else(|| erro_cor(v)),
        Valor::Inteiro(_) | Valor::Real(_) => {
            let g = canal(v).ok_or_else(|| erro_cor(v))?;
            Ok([g, g, g, 255])
        }
        Valor::Tupla(t) => canais(t, v),
        Valor::Vetor(x) => {
            let itens = x.borrow().clone();
            canais(&itens, v)
        }
        v => como::<CorV>(v).map(|c| c.0).ok_or_else(|| erro_cor(v)),
    }
}

fn canais(itens: &[Valor], v: &Valor) -> Resultado<Rgba> {
    if itens.len() != 3 && itens.len() != 4 {
        return Err(erro_cor(v));
    }
    let mut c = [0, 0, 0, 255];
    for (i, x) in itens.iter().enumerate() {
        c[i] = canal(x).ok_or_else(|| erro_cor(v))?;
    }
    Ok(c)
}

/// A cor do argumento `i`, ou `padrao` se ele faltar.
pub(crate) fn cor_arg(a: &[Valor], i: usize, padrao: Rgba) -> Resultado<Rgba> {
    match arg(a, i) {
        Some(v) => cor_de(v),
        None => Ok(padrao),
    }
}

/// Uma cor de `imagens.cor`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CorV(pub Rgba);

impl ValorNativo for CorV {
    fn receptor(&self) -> u8 {
        Receptor::Cor as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "cor"
    }
    fn exibir(&self) -> String {
        let [r, g, b, a] = self.0;
        if a == 255 {
            format!("rgb({r}, {g}, {b})")
        } else {
            format!("rgba({r}, {g}, {b}, {a})")
        }
    }
    fn igual(&self, outro: &dyn ValorNativo) -> bool {
        outro
            .como_any()
            .downcast_ref::<CorV>()
            .is_some_and(|o| o.0 == self.0)
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

pub(crate) fn valor_cor(c: Rgba) -> Valor {
    Valor::nativo(CorV(c))
}

/// Luminância (0,299 R + 0,587 G + 0,114 B), de 0 a 255.
pub(crate) fn luminancia(c: Rgba) -> u8 {
    (0.299 * c[0] as f64 + 0.587 * c[1] as f64 + 0.114 * c[2] as f64).round() as u8
}

fn misturar(a: Rgba, b: Rgba, t: f64) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2]), m(a[3], b[3])]
}

/// `topo` sobre `fundo`, pela transparência de `topo` (composição "sobre").
pub(crate) fn compor(fundo: Rgba, topo: Rgba) -> Rgba {
    if topo[3] == 255 {
        return topo;
    }
    if topo[3] == 0 {
        return fundo;
    }
    let at = topo[3] as f64 / 255.0;
    let af = fundo[3] as f64 / 255.0;
    let ar = at + af * (1.0 - at);
    let c = |t: u8, f: u8| ((t as f64 * at + f as f64 * af * (1.0 - at)) / ar).round() as u8;
    [
        c(topo[0], fundo[0]),
        c(topo[1], fundo[1]),
        c(topo[2], fundo[2]),
        (ar * 255.0).round() as u8,
    ]
}

/// A cor no formato "#rrggbb" (SVG).
pub(crate) fn hex_de(c: Rgba) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

// ----- a imagem ----------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub struct Img {
    pub l: usize,
    pub a: usize,
    pub px: Vec<Rgba>,
    /// De onde veio: "pbm", "pgm", "ppm", "png" ou "nova".
    pub formato: &'static str,
    /// Maior valor de canal do Netpbm lido (255 nas outras).
    pub maximo: u32,
}

/// Maior imagem que o programa pode criar (em pixels).
const MAIOR_IMAGEM: usize = 1 << 26;

pub(crate) fn erro_imagem(msg: impl Into<String>) -> ErroExec {
    ErroExec::novo("E3088", msg.into())
}

impl Img {
    pub fn nova(l: usize, a: usize, cor: Rgba) -> Resultado<Img> {
        if l == 0 || a == 0 || l.saturating_mul(a) > MAIOR_IMAGEM {
            return Err(erro_imagem(format!(
                "tamanho de imagem impossível: {l} x {a} (os dois lados precisam ser maiores que zero)"
            )));
        }
        Ok(Img {
            l,
            a,
            px: vec![cor; l * a],
            formato: "nova",
            maximo: 255,
        })
    }

    fn com_pixels(&self, l: usize, a: usize, px: Vec<Rgba>) -> Img {
        Img {
            l,
            a,
            px,
            formato: self.formato,
            maximo: self.maximo,
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Rgba {
        self.px[y * self.l + x]
    }

    fn dentro(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.l && (y as usize) < self.a
    }

    /// Pinta o pixel se ele estiver dentro da imagem (o desenho é cortado nas bordas).
    pub fn pintar(&mut self, x: i64, y: i64, c: Rgba) {
        if self.dentro(x, y) {
            let i = y as usize * self.l + x as usize;
            self.px[i] = c;
        }
    }

    /// Como `pintar`, compondo pela transparência da cor.
    pub fn misturar(&mut self, x: i64, y: i64, c: Rgba) {
        if self.dentro(x, y) {
            let i = y as usize * self.l + x as usize;
            self.px[i] = compor(self.px[i], c);
        }
    }

    fn mapear(&self, f: impl Fn(Rgba) -> Rgba) -> Img {
        self.com_pixels(self.l, self.a, self.px.iter().map(|&c| f(c)).collect())
    }

    /// O pixel mais próximo dentro da imagem (as bordas se repetem).
    fn borda(&self, x: i64, y: i64) -> Rgba {
        let x = x.clamp(0, self.l as i64 - 1) as usize;
        let y = y.clamp(0, self.a as i64 - 1) as usize;
        self.get(x, y)
    }

    fn convoluir(&self, k: &[Vec<f64>]) -> Img {
        let (kh, kw) = (k.len() as i64, k[0].len() as i64);
        let mut px = Vec::with_capacity(self.px.len());
        for y in 0..self.a as i64 {
            for x in 0..self.l as i64 {
                let mut s = [0.0f64; 3];
                for (j, linha) in k.iter().enumerate() {
                    for (i, &peso) in linha.iter().enumerate() {
                        let c = self.borda(x + i as i64 - kw / 2, y + j as i64 - kh / 2);
                        for (canal, soma) in s.iter_mut().enumerate() {
                            *soma += peso * c[canal] as f64;
                        }
                    }
                }
                let a = self.get(x as usize, y as usize)[3];
                let f = |v: f64| v.round().clamp(0.0, 255.0) as u8;
                px.push([f(s[0]), f(s[1]), f(s[2]), a]);
            }
        }
        self.com_pixels(self.l, self.a, px)
    }

    fn sobel(&self) -> Img {
        let lum: Vec<f64> = self.px.iter().map(|&c| luminancia(c) as f64).collect();
        let g = |x: i64, y: i64| {
            let x = x.clamp(0, self.l as i64 - 1) as usize;
            let y = y.clamp(0, self.a as i64 - 1) as usize;
            lum[y * self.l + x]
        };
        let mut px = Vec::with_capacity(self.px.len());
        for y in 0..self.a as i64 {
            for x in 0..self.l as i64 {
                let gx = -g(x - 1, y - 1) - 2.0 * g(x - 1, y) - g(x - 1, y + 1)
                    + g(x + 1, y - 1)
                    + 2.0 * g(x + 1, y)
                    + g(x + 1, y + 1);
                let gy = -g(x - 1, y - 1) - 2.0 * g(x, y - 1) - g(x + 1, y - 1)
                    + g(x - 1, y + 1)
                    + 2.0 * g(x, y + 1)
                    + g(x + 1, y + 1);
                let v = (gx * gx + gy * gy).sqrt().round().clamp(0.0, 255.0) as u8;
                px.push([v, v, v, 255]);
            }
        }
        self.com_pixels(self.l, self.a, px)
    }

    fn redimensionar(&self, l: usize, a: usize, bilinear: bool) -> Resultado<Img> {
        let mut r = Img::nova(l, a, PRETO)?;
        r.formato = self.formato;
        r.maximo = self.maximo;
        let (fx, fy) = (self.l as f64 / l as f64, self.a as f64 / a as f64);
        for y in 0..a {
            for x in 0..l {
                let c = if bilinear {
                    let sx = ((x as f64 + 0.5) * fx - 0.5).max(0.0);
                    let sy = ((y as f64 + 0.5) * fy - 0.5).max(0.0);
                    let (x0, y0) = (sx.floor() as i64, sy.floor() as i64);
                    let (tx, ty) = (sx - x0 as f64, sy - y0 as f64);
                    let p = |dx: i64, dy: i64| self.borda(x0 + dx, y0 + dy);
                    let mut c = [0u8; 4];
                    for (k, item) in c.iter_mut().enumerate() {
                        let v = p(0, 0)[k] as f64 * (1.0 - tx) * (1.0 - ty)
                            + p(1, 0)[k] as f64 * tx * (1.0 - ty)
                            + p(0, 1)[k] as f64 * (1.0 - tx) * ty
                            + p(1, 1)[k] as f64 * tx * ty;
                        *item = v.round().clamp(0.0, 255.0) as u8;
                    }
                    c
                } else {
                    let sx = (((x as f64 + 0.5) * fx) as usize).min(self.l - 1);
                    let sy = (((y as f64 + 0.5) * fy) as usize).min(self.a - 1);
                    self.get(sx, sy)
                };
                r.px[y * l + x] = c;
            }
        }
        Ok(r)
    }

    /// Segmento de reta pelo algoritmo de Bresenham.
    pub fn linha(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, c: Rgba) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        let (sx, sy) = (if x0 < x1 { 1 } else { -1 }, if y0 < y1 { 1 } else { -1 });
        let (mut x, mut y, mut erro) = (x0, y0, dx + dy);
        loop {
            self.pintar(x, y, c);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * erro;
            if e2 >= dy {
                erro += dy;
                x += sx;
            }
            if e2 <= dx {
                erro += dx;
                y += sy;
            }
        }
    }

    /// Círculo pelo algoritmo do ponto médio (cheio: linhas horizontais).
    fn circulo(&mut self, cx: i64, cy: i64, r: i64, c: Rgba, cheio: bool) {
        if r < 0 {
            return;
        }
        let (mut x, mut y, mut d) = (r, 0i64, 1 - r);
        while x >= y {
            if cheio {
                for (a, b) in [(x, y), (y, x)] {
                    for xx in cx - a..=cx + a {
                        self.pintar(xx, cy + b, c);
                        self.pintar(xx, cy - b, c);
                    }
                }
            } else {
                for (a, b) in [(x, y), (y, x)] {
                    self.pintar(cx + a, cy + b, c);
                    self.pintar(cx - a, cy + b, c);
                    self.pintar(cx + a, cy - b, c);
                    self.pintar(cx - a, cy - b, c);
                }
            }
            y += 1;
            if d < 0 {
                d += 2 * y + 1;
            } else {
                x -= 1;
                d += 2 * (y - x) + 1;
            }
        }
    }

    /// Balde de tinta: busca em largura pelos vizinhos da mesma cor.
    fn balde(&mut self, x: i64, y: i64, c: Rgba) {
        if !self.dentro(x, y) {
            return;
        }
        let alvo = self.get(x as usize, y as usize);
        if alvo == c {
            return;
        }
        let mut fila = VecDeque::from([(x as usize, y as usize)]);
        self.px[y as usize * self.l + x as usize] = c;
        while let Some((x, y)) = fila.pop_front() {
            let vizinhos = [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ];
            for (nx, ny) in vizinhos {
                if nx < self.l && ny < self.a && self.px[ny * self.l + nx] == alvo {
                    self.px[ny * self.l + nx] = c;
                    fila.push_back((nx, ny));
                }
            }
        }
    }

    /// Preenche um polígono (regra par-ímpar, amostra no centro do pixel),
    /// compondo pela transparência.
    pub fn poligono(&mut self, pts: &[(f64, f64)], c: Rgba) {
        if pts.len() < 3 {
            return;
        }
        let ymin = pts
            .iter()
            .map(|p| p.1)
            .fold(f64::INFINITY, f64::min)
            .floor()
            .max(0.0) as i64;
        let ymax = pts
            .iter()
            .map(|p| p.1)
            .fold(f64::NEG_INFINITY, f64::max)
            .ceil()
            .min(self.a as f64) as i64;
        let mut xs = Vec::new();
        for y in ymin..ymax {
            let yc = y as f64 + 0.5;
            xs.clear();
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                if (a.1 <= yc) != (b.1 <= yc) {
                    xs.push(a.0 + (yc - a.1) / (b.1 - a.1) * (b.0 - a.0));
                }
            }
            xs.sort_by(|a, b| a.total_cmp(b));
            for par in xs.as_chunks::<2>().0 {
                let ini = (par[0] - 0.5).ceil().max(0.0) as i64;
                let fim = (par[1] - 0.5).floor().min(self.l as f64 - 1.0) as i64;
                for x in ini..=fim {
                    self.misturar(x, y, c);
                }
            }
        }
    }

    /// Segmento com espessura (um retângulo girado, mais as pontas redondas).
    pub fn linha_grossa(&mut self, a: (f64, f64), b: (f64, f64), largura: f64, c: Rgba) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = (dx * dx + dy * dy).sqrt();
        let m = (largura / 2.0).max(0.5);
        if n < 1e-9 {
            self.disco(a, m, c);
            return;
        }
        let (px, py) = (-dy / n * m, dx / n * m);
        self.poligono(
            &[
                (a.0 + px, a.1 + py),
                (b.0 + px, b.1 + py),
                (b.0 - px, b.1 - py),
                (a.0 - px, a.1 - py),
            ],
            c,
        );
    }

    /// Disco cheio de centro e raio reais.
    pub fn disco(&mut self, centro: (f64, f64), r: f64, c: Rgba) {
        let pts: Vec<(f64, f64)> = (0..32)
            .map(|i| {
                let t = i as f64 / 32.0 * std::f64::consts::TAU;
                (centro.0 + r * t.cos(), centro.1 + r * t.sin())
            })
            .collect();
        self.poligono(&pts, c);
    }

    /// Bytes RGBA de todos os pixels (para o PNG).
    pub fn rgba(&self) -> Vec<u8> {
        self.px.iter().flatten().copied().collect()
    }

    pub fn png(&self) -> Vec<u8> {
        crate::png::codificar(self.l, self.a, &self.rgba())
    }

    /// A imagem como figura SVG com o PNG dentro, ampliada se for pequena.
    pub fn svg(&self) -> String {
        let escala = (256 / self.l.max(self.a)).clamp(1, 16);
        let (l, a) = (self.l * escala, self.a * escala);
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{l}\" height=\"{a}\" viewBox=\"0 0 {l} {a}\"><image width=\"{l}\" height=\"{a}\" style=\"image-rendering:pixelated\" href=\"data:image/png;base64,{}\"/></svg>",
            crate::png::base64(&self.png())
        )
    }
}

// ----- Netpbm --------------------------------------------------------------------------

struct LeitorPbm<'a> {
    b: &'a [u8],
    pos: usize,
}

impl LeitorPbm<'_> {
    fn espacos(&mut self) {
        while self.pos < self.b.len() {
            match self.b[self.pos] {
                b'#' => {
                    while self.pos < self.b.len() && self.b[self.pos] != b'\n' {
                        self.pos += 1;
                    }
                }
                c if c.is_ascii_whitespace() => self.pos += 1,
                _ => break,
            }
        }
    }

    fn numero(&mut self, o_que: &str) -> Result<u32, String> {
        self.espacos();
        let ini = self.pos;
        while self.pos < self.b.len() && self.b[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if ini == self.pos {
            return Err(if self.pos >= self.b.len() {
                format!("o texto acabou antes de {o_que}")
            } else {
                format!(
                    "esperava um número ({o_que}), mas achou \"{}\"",
                    self.b[self.pos] as char
                )
            });
        }
        std::str::from_utf8(&self.b[ini..self.pos])
            .ok()
            .and_then(|t| t.parse().ok())
            .ok_or_else(|| format!("número grande demais ({o_que})"))
    }

    /// Um bit do P1 (os dígitos podem vir grudados).
    fn bit(&mut self) -> Result<u32, String> {
        self.espacos();
        match self.b.get(self.pos) {
            Some(b'0') => {
                self.pos += 1;
                Ok(0)
            }
            Some(b'1') => {
                self.pos += 1;
                Ok(1)
            }
            Some(&c) => Err(format!("esperava 0 ou 1, mas achou \"{}\"", c as char)),
            None => Err("faltam pixels: o texto acabou antes".into()),
        }
    }
}

/// Lê uma imagem Netpbm (P1 a P6).
pub(crate) fn ler_netpbm(b: &[u8]) -> Result<Img, String> {
    if b.len() < 2 || b[0] != b'P' || !(b'1'..=b'6').contains(&b[1]) {
        return Err("o começo não é P1, P2, P3, P4, P5 nem P6 (nem a assinatura do PNG)".into());
    }
    let tipo = b[1] - b'0';
    let mut r = LeitorPbm { b, pos: 2 };
    let l = r.numero("a largura")? as usize;
    let a = r.numero("a altura")? as usize;
    let maximo = if tipo == 1 || tipo == 4 {
        1
    } else {
        r.numero("o valor máximo")?
    };
    if maximo == 0 || maximo > 65_535 {
        return Err(format!("valor máximo {maximo} fora de 1 a 65535"));
    }
    if l == 0 || a == 0 || l.saturating_mul(a) > MAIOR_IMAGEM {
        return Err(format!("tamanho de imagem impossível: {l} x {a}"));
    }
    let formato = match tipo {
        1 | 4 => "pbm",
        2 | 5 => "pgm",
        _ => "ppm",
    };
    let canais = if tipo == 3 || tipo == 6 { 3 } else { 1 };
    let escala = |v: u32| -> Result<u8, String> {
        if v > maximo {
            return Err(format!("valor {v} passa do máximo {maximo}"));
        }
        Ok(((v as u64 * 255 + maximo as u64 / 2) / maximo as u64) as u8)
    };
    let mut px = Vec::with_capacity(l * a);
    if tipo <= 3 {
        for _ in 0..l * a {
            let c = match tipo {
                1 => {
                    if r.bit()? == 1 {
                        PRETO
                    } else {
                        BRANCO
                    }
                }
                2 => {
                    let g = escala(r.numero("um pixel")?)?;
                    [g, g, g, 255]
                }
                _ => [
                    escala(r.numero("um pixel")?)?,
                    escala(r.numero("um pixel")?)?,
                    escala(r.numero("um pixel")?)?,
                    255,
                ],
            };
            px.push(c);
        }
    } else {
        // um único espaço separa o cabeçalho dos bytes
        if !r.b.get(r.pos).is_some_and(|c| c.is_ascii_whitespace()) {
            return Err("falta o espaço entre o cabeçalho e os pixels".into());
        }
        let dados = &b[r.pos + 1..];
        if tipo == 4 {
            let por_linha = l.div_ceil(8);
            if dados.len() < por_linha * a {
                return Err("faltam pixels: o arquivo acabou antes".into());
            }
            for y in 0..a {
                for x in 0..l {
                    let byte = dados[y * por_linha + x / 8];
                    px.push(if byte & (0x80 >> (x % 8)) != 0 {
                        PRETO
                    } else {
                        BRANCO
                    });
                }
            }
        } else {
            let largo = if maximo > 255 { 2 } else { 1 };
            let n = l * a * canais * largo;
            if dados.len() < n {
                return Err("faltam pixels: o arquivo acabou antes".into());
            }
            let amostra = |i: usize| -> u32 {
                if largo == 2 {
                    u16::from_be_bytes([dados[2 * i], dados[2 * i + 1]]) as u32
                } else {
                    dados[i] as u32
                }
            };
            for p in 0..l * a {
                let c = if canais == 1 {
                    let g = escala(amostra(p))?;
                    [g, g, g, 255]
                } else {
                    [
                        escala(amostra(3 * p))?,
                        escala(amostra(3 * p + 1))?,
                        escala(amostra(3 * p + 2))?,
                        255,
                    ]
                };
                px.push(c);
            }
        }
    }
    Ok(Img {
        l,
        a,
        px,
        formato,
        maximo,
    })
}

/// Junta os valores em linhas de no máximo 70 caracteres (o limite do Netpbm).
fn linhas_de_70(valores: impl Iterator<Item = String>, s: &mut String) {
    let mut linha = String::new();
    for v in valores {
        if !linha.is_empty() && linha.len() + 1 + v.len() > 70 {
            s.push_str(&linha);
            s.push('\n');
            linha.clear();
        }
        if !linha.is_empty() {
            linha.push(' ');
        }
        linha.push_str(&v);
    }
    if !linha.is_empty() {
        s.push_str(&linha);
        s.push('\n');
    }
}

/// A imagem em Netpbm de texto (P1, P2 ou P3), uma linha da imagem por vez.
pub(crate) fn netpbm_texto(img: &Img, formato: &str) -> String {
    let (magico, max) = match formato {
        "pbm" => ("P1", ""),
        "pgm" => ("P2", "\n255"),
        _ => ("P3", "\n255"),
    };
    let mut s = format!("{magico}\n{} {}{max}\n", img.l, img.a);
    for y in 0..img.a {
        let linha = (0..img.l).flat_map(|x| {
            let c = img.get(x, y);
            match formato {
                "pbm" => vec![if luminancia(c) < 128 { "1" } else { "0" }.to_string()],
                "pgm" => vec![luminancia(c).to_string()],
                _ => vec![c[0].to_string(), c[1].to_string(), c[2].to_string()],
            }
        });
        linhas_de_70(linha, &mut s);
    }
    s
}

/// A imagem em Netpbm binário (P4, P5 ou P6).
pub(crate) fn netpbm_binario(img: &Img, formato: &str) -> Vec<u8> {
    let magico = match formato {
        "pbm" => "P4",
        "pgm" => "P5",
        _ => "P6",
    };
    let mut s = format!("{magico}\n{} {}\n", img.l, img.a);
    if formato != "pbm" {
        s.push_str("255\n");
    }
    let mut b = s.into_bytes();
    for y in 0..img.a {
        match formato {
            "pbm" => {
                for pedaco in (0..img.l).collect::<Vec<_>>().chunks(8) {
                    let mut byte = 0u8;
                    for (i, &x) in pedaco.iter().enumerate() {
                        if luminancia(img.get(x, y)) < 128 {
                            byte |= 0x80 >> i;
                        }
                    }
                    b.push(byte);
                }
            }
            "pgm" => b.extend((0..img.l).map(|x| luminancia(img.get(x, y)))),
            _ => {
                for x in 0..img.l {
                    let c = img.get(x, y);
                    b.extend_from_slice(&c[..3]);
                }
            }
        }
    }
    b
}

/// Lê bytes de PNG ou Netpbm, pela assinatura.
pub(crate) fn ler_bytes_imagem(b: &[u8]) -> Resultado<Img> {
    if b.starts_with(&crate::png::ASSINATURA) {
        let p =
            crate::png::decodificar(b).map_err(|e| erro_imagem(format!("PNG inválido: {e}")))?;
        let px = p
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect();
        return Ok(Img {
            l: p.largura,
            a: p.altura,
            px,
            formato: "png",
            maximo: 255,
        });
    }
    if b.first() != Some(&b'P') {
        return Err(
            erro_imagem("o conteúdo não é uma imagem PNG nem Netpbm (PBM, PGM ou PPM)").sugerindo(
                "confira o caminho do arquivo; o módulo imagens lê .png, .pbm, .pgm e .ppm",
            ),
        );
    }
    ler_netpbm(b).map_err(|e| {
        erro_imagem(format!("Netpbm inválido: {e}")).sugerindo(
            "o arquivo começa com P1 a P6, a largura, a altura, o valor máximo (menos no P1 e no P4) e então um valor por pixel",
        )
    })
}

/// Grava a imagem no formato da extensão do caminho.
pub(crate) fn salvar(vm: &mut Vm, img: &Img, caminho: &str, binario: bool) -> Resultado<()> {
    let ext = caminho
        .rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "png" => vm.ambiente.gravar_bytes(caminho, &img.png()),
        "ppm" | "pgm" | "pbm" if binario => vm
            .ambiente
            .gravar_bytes(caminho, &netpbm_binario(img, &ext)),
        "ppm" | "pgm" | "pbm" => {
            vm.ambiente
                .gravar_arquivo(caminho, &netpbm_texto(img, &ext), false)
        }
        _ => Err(
            erro_imagem(format!("não sei gravar imagens com a extensão \"{ext}\""))
                .sugerindo("use .png, .ppm, .pgm ou .pbm"),
        ),
    }
}

/// A imagem no terminal: blocos "▀" com a cor de cima na frente e a de baixo
/// no fundo (cores ANSI de 24 bits), reduzida para caber em `colunas`.
pub(crate) fn texto_terminal(img: &Img, colunas: usize) -> String {
    let l = img.l.min(colunas.max(1));
    let a = ((img.a as f64 * l as f64 / img.l as f64).round() as usize).max(1);
    let r = img
        .redimensionar(l, a, false)
        .unwrap_or_else(|_| img.clone());
    let sobre_branco = |c: Rgba| compor(BRANCO, c);
    let mut s = String::new();
    for y in (0..r.a).step_by(2) {
        let mut anterior: Option<(Rgba, Rgba)> = None;
        for x in 0..r.l {
            let cima = sobre_branco(r.get(x, y));
            let baixo = if y + 1 < r.a {
                sobre_branco(r.get(x, y + 1))
            } else {
                BRANCO
            };
            if anterior != Some((cima, baixo)) {
                s.push_str(&format!(
                    "\x1b[38;2;{};{};{}m\x1b[48;2;{};{};{}m",
                    cima[0], cima[1], cima[2], baixo[0], baixo[1], baixo[2]
                ));
                anterior = Some((cima, baixo));
            }
            s.push('▀');
        }
        s.push_str("\x1b[0m\n");
    }
    s
}

/// Escreve a versão em texto de uma figura SVG e avisa o ambiente de que
/// esse trecho da saída também existe como figura (o mesmo caminho do
/// `desenhar`): o terminal mostra o texto e o editor web troca o trecho
/// pela figura.
pub(crate) fn mostrar_figura(vm: &mut Vm, svg: &str, alternativa: impl FnOnce() -> String) {
    let t = alternativa();
    let conteudo = || svg.to_string();
    vm.ambiente.figura("svg", &conteudo, &t);
    if !t.is_empty() {
        vm.escrever(&t);
    }
}

// ----- valores do Gandr ----------------------------------------------------------------

#[derive(Debug)]
pub struct ImagemV(pub RefCell<Img>);

impl ValorNativo for ImagemV {
    fn receptor(&self) -> u8 {
        Receptor::Imagem as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "imagem"
    }
    fn exibir(&self) -> String {
        let i = self.0.borrow();
        format!("<imagem {}x{}>", i.l, i.a)
    }
    fn igual(&self, outro: &dyn ValorNativo) -> bool {
        outro.como_any().downcast_ref::<ImagemV>().is_some_and(|o| {
            let (a, b) = (self.0.borrow(), o.0.borrow());
            a.l == b.l && a.a == b.a && a.px == b.px
        })
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        /// O lado maior da miniatura.
        const LADO: usize = 192;
        let i = self.0.borrow();
        let passo = i.l.max(i.a).div_ceil(LADO).max(1);
        let (l, a) = (i.l.div_ceil(passo), i.a.div_ceil(passo));
        let mut px = Vec::with_capacity(l * a * 4);
        for y in 0..a {
            for x in 0..l {
                px.extend_from_slice(&i.px[y * passo * i.l + x * passo]);
            }
        }
        Some(Vista::Imagem {
            endereco: format!(
                "data:image/png;base64,{}",
                crate::png::base64(&crate::png::codificar(l, a, &px))
            ),
            largura: i.l,
            altura: i.a,
        })
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

pub(crate) fn valor_imagem(img: Img) -> Valor {
    Valor::nativo(ImagemV(RefCell::new(img)))
}

fn com_img<R>(a: &[Valor], f: impl FnOnce(&Img) -> Resultado<R>) -> Resultado<R> {
    com::<ImagemV, _>(a, 0, "imagem", |i| f(&i.0.borrow()))
}

fn com_img_mut<R>(a: &[Valor], f: impl FnOnce(&mut Img) -> Resultado<R>) -> Resultado<R> {
    com::<ImagemV, _>(a, 0, "imagem", |i| f(&mut i.0.borrow_mut()))
}

fn nova_de(a: &[Valor], f: impl FnOnce(&Img) -> Resultado<Img>) -> Resultado<Valor> {
    com_img(a, f).map(valor_imagem)
}

fn tamanho_arg(a: &[Valor], i: usize, o_que: &str) -> Resultado<usize> {
    let n = int(a, i)?;
    if n <= 0 {
        return Err(erro_imagem(format!(
            "{o_que} precisa ser maior que zero (recebeu {n})"
        )));
    }
    Ok(n as usize)
}

fn pixel(img: &Img, a: &[Valor], i: usize) -> Resultado<(usize, usize)> {
    let (x, y) = (int(a, i)?, int(a, i + 1)?);
    if !img.dentro(x, y) {
        return Err(ErroExec::novo(
            "E3007",
            format!(
                "o pixel ({x}, {y}) está fora da imagem de {} x {} (x de 0 a {}, y de 0 a {})",
                img.l,
                img.a,
                img.l - 1,
                img.a - 1
            ),
        ));
    }
    Ok((x as usize, y as usize))
}

fn logico_arg(a: &[Valor], i: usize) -> bool {
    matches!(arg(a, i), Some(Valor::Logico(true)))
}

/// Lê os vértices de um polígono: um vetor de pares (x, y) de inteiros.
fn pontos_poligono(v: &Valor) -> Resultado<Vec<(i64, i64)>> {
    let ruim = || {
        erro_imagem("os pontos do polígono são um vetor de pares (x, y)")
            .sugerindo("por exemplo [(10, 10), (50, 10), (30, 40)]")
    };
    let itens = |v: &Valor| match v {
        Valor::Tupla(t) => Some(t.to_vec()),
        Valor::Vetor(x) => Some(x.borrow().to_vec()),
        _ => None,
    };
    let lista = itens(v).ok_or_else(ruim)?;
    if lista.len() < 2 {
        return Err(ruim());
    }
    lista
        .iter()
        .map(|p| match itens(p).as_deref() {
            Some([Valor::Inteiro(x), Valor::Inteiro(y)]) => Ok((*x, *y)),
            _ => Err(ruim()),
        })
        .collect()
}

/// Lê uma matriz de números (o núcleo de uma convolução).
fn nucleo_de(v: &Valor) -> Resultado<Vec<Vec<f64>>> {
    let ruim = || {
        erro_imagem(
            "o núcleo precisa ser uma matriz de números com lados ímpares (3 x 3, 5 x 5...)",
        )
        .sugerindo("veja os prontos em imagens.nucleo(\"desfoque\")")
    };
    let Valor::Vetor(linhas) = v else {
        return Err(ruim());
    };
    let mut k = Vec::new();
    for l in linhas.borrow().iter() {
        let Valor::Vetor(l) = l else {
            return Err(ruim());
        };
        let linha: Option<Vec<f64>> = l.borrow().iter().map(|x| x.como_real()).collect();
        k.push(linha.ok_or_else(ruim)?);
    }
    let w = k.first().map_or(0, |l| l.len());
    if k.len() % 2 == 0 || w % 2 == 0 || k.iter().any(|l| l.len() != w) {
        return Err(ruim());
    }
    Ok(k)
}

fn nucleo(nome: &str) -> Option<Vec<Vec<f64>>> {
    let m = |v: &[[f64; 3]; 3], f: f64| {
        v.iter()
            .map(|l| l.iter().map(|x| x * f).collect())
            .collect()
    };
    Some(match normalizar_nome(nome).as_str() {
        "desfoque" => m(&[[1.0; 3]; 3], 1.0 / 9.0),
        "gaussiano" => m(
            &[[1.0, 2.0, 1.0], [2.0, 4.0, 2.0], [1.0, 2.0, 1.0]],
            1.0 / 16.0,
        ),
        "nitidez" => m(
            &[[0.0, -1.0, 0.0], [-1.0, 5.0, -1.0], [0.0, -1.0, 0.0]],
            1.0,
        ),
        "bordas" => m(
            &[[-1.0, -1.0, -1.0], [-1.0, 8.0, -1.0], [-1.0, -1.0, -1.0]],
            1.0,
        ),
        "sobelx" => m(&[[-1.0, 0.0, 1.0], [-2.0, 0.0, 2.0], [-1.0, 0.0, 1.0]], 1.0),
        "sobely" => m(&[[-1.0, -2.0, -1.0], [0.0, 0.0, 0.0], [1.0, 2.0, 1.0]], 1.0),
        "relevo" => m(&[[-2.0, -1.0, 0.0], [-1.0, 1.0, 1.0], [0.0, 1.0, 2.0]], 1.0),
        _ => return None,
    })
}

fn matriz_reais(k: &[Vec<f64>]) -> Valor {
    Valor::vetor(
        k.iter()
            .map(|l| Valor::vetor(l.iter().map(|&x| Valor::Real(x)).collect()))
            .collect(),
    )
}

fn de_matriz(v: &Valor) -> Resultado<Img> {
    let Valor::Vetor(linhas) = v else {
        return Err(erro_imagem("imagens.deMatriz recebe um vetor de linhas"));
    };
    let linhas = linhas.borrow().clone();
    let mut px = Vec::new();
    let mut l = None;
    for (y, linha) in linhas.iter().enumerate() {
        let Valor::Vetor(linha) = linha else {
            return Err(erro_imagem(format!("a linha {y} da matriz não é um vetor")));
        };
        let linha = linha.borrow();
        if *l.get_or_insert(linha.len()) != linha.len() {
            return Err(erro_imagem(format!(
                "a linha {y} da matriz tem {} elementos, mas a primeira tem {}",
                linha.len(),
                l.unwrap_or(0)
            )));
        }
        for x in linha.iter() {
            px.push(cor_de(x)?);
        }
    }
    let l = l.unwrap_or(0);
    let mut img = Img::nova(l, linhas.len(), PRETO)?;
    img.px = px;
    Ok(img)
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "imagens.Imagem" => |_, a| {
            let l = tamanho_arg(a, 0, "a largura")?;
            let h = tamanho_arg(a, 1, "a altura")?;
            Img::nova(l, h, cor_arg(a, 2, PRETO)?).map(valor_imagem)
        },
        "imagens.ler" => |vm, a| {
            let c = texto(a, 0)?;
            let b = vm.ambiente.ler_bytes(&c)?;
            ler_bytes_imagem(&b).map(valor_imagem)
        },
        "imagens.deTexto" => |_, a| ler_bytes_imagem(texto(a, 0)?.as_bytes()).map(valor_imagem),
        "imagens.deMatriz" => |_, a| de_matriz(a.first().unwrap_or(&Valor::Nulo)).map(valor_imagem),
        "imagens.cor" => |_, a| {
            if arg(a, 1).is_none() {
                return cor_de(arg(a, 0).unwrap_or(&Valor::Nulo)).map(valor_cor);
            }
            let c = |i: usize| -> Resultado<u8> {
                let v = int(a, i)?;
                if !(0..=255).contains(&v) {
                    return Err(erro_imagem(format!(
                        "os canais de uma cor vão de 0 a 255 (recebeu {v})"
                    )));
                }
                Ok(v as u8)
            };
            let alfa = if arg(a, 3).is_some() { c(3)? } else { 255 };
            Ok(valor_cor([c(0)?, c(1)?, c(2)?, alfa]))
        },
        "imagens.cores" => |_, _| Ok(Valor::vetor(CORES.iter().map(|c| v_texto(c.0)).collect())),
        "imagens.nucleo" => |_, a| {
            let n = texto(a, 0)?;
            nucleo(&n).map(|k| matriz_reais(&k)).ok_or_else(|| {
                erro_imagem(format!("não conheço o núcleo \"{n}\"")).sugerindo(
                    "os prontos são desfoque, gaussiano, nitidez, bordas, sobelX, sobelY e relevo",
                )
            })
        },
        _ => return None,
    })
}

fn metodo_imagem(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "largura" => |_, a| com_img(a, |i| Ok(Valor::Inteiro(i.l as i64))),
        "altura" => |_, a| com_img(a, |i| Ok(Valor::Inteiro(i.a as i64))),
        "formato" => |_, a| com_img(a, |i| Ok(v_texto(i.formato))),
        "valorMaximo" => |_, a| com_img(a, |i| Ok(Valor::Inteiro(i.maximo as i64))),
        "obter" => |_, a| {
            com_img(a, |i| {
                let (x, y) = pixel(i, a, 1)?;
                Ok(valor_cor(i.get(x, y)))
            })
        },
        "definir" => |_, a| {
            let c = cor_de(a.get(3).unwrap_or(&Valor::Nulo))?;
            com_img_mut(a, |i| {
                let (x, y) = pixel(i, a, 1)?;
                i.px[y * i.l + x] = c;
                Ok(Valor::Nulo)
            })
        },
        "pixels" => |_, a| {
            com_img(a, |i| {
                Ok(Valor::vetor(
                    (0..i.a)
                        .map(|y| Valor::vetor((0..i.l).map(|x| valor_cor(i.get(x, y))).collect()))
                        .collect(),
                ))
            })
        },
        "cinzas" => |_, a| {
            com_img(a, |i| {
                Ok(Valor::vetor(
                    (0..i.a)
                        .map(|y| {
                            Valor::vetor(
                                (0..i.l)
                                    .map(|x| Valor::Inteiro(luminancia(i.get(x, y)) as i64))
                                    .collect(),
                            )
                        })
                        .collect(),
                ))
            })
        },
        "copiar" => |_, a| nova_de(a, |i| Ok(i.clone())),
        "tonsDeCinza" => |_, a| {
            nova_de(a, |i| {
                Ok(i.mapear(|c| {
                    let g = luminancia(c);
                    [g, g, g, c[3]]
                }))
            })
        },
        "negativo" => |_, a| {
            nova_de(a, |i| {
                Ok(i.mapear(|c| [255 - c[0], 255 - c[1], 255 - c[2], c[3]]))
            })
        },
        "brilho" => |_, a| {
            let d = int(a, 1)?;
            nova_de(a, |i| {
                let f = |v: u8| (v as i64 + d).clamp(0, 255) as u8;
                Ok(i.mapear(|c| [f(c[0]), f(c[1]), f(c[2]), c[3]]))
            })
        },
        "contraste" => |_, a| {
            let k = real(a, 1)?;
            nova_de(a, |i| {
                let f = |v: u8| ((v as f64 - 128.0) * k + 128.0).round().clamp(0.0, 255.0) as u8;
                Ok(i.mapear(|c| [f(c[0]), f(c[1]), f(c[2]), c[3]]))
            })
        },
        "limiarizar" => |_, a| {
            let lim = arg(a, 1).map(|_| int(a, 1)).transpose()?.unwrap_or(128);
            nova_de(a, |i| {
                Ok(i.mapear(|c| {
                    if luminancia(c) as i64 > lim {
                        BRANCO
                    } else {
                        PRETO
                    }
                }))
            })
        },
        "espelharHorizontal" => |_, a| {
            nova_de(a, |i| {
                let px = (0..i.a)
                    .flat_map(|y| (0..i.l).rev().map(move |x| (x, y)))
                    .map(|(x, y)| i.get(x, y))
                    .collect();
                Ok(i.com_pixels(i.l, i.a, px))
            })
        },
        "espelharVertical" => |_, a| {
            nova_de(a, |i| {
                let px = (0..i.a)
                    .rev()
                    .flat_map(|y| (0..i.l).map(move |x| (x, y)))
                    .map(|(x, y)| i.get(x, y))
                    .collect();
                Ok(i.com_pixels(i.l, i.a, px))
            })
        },
        "girar90" => |_, a| {
            let vezes = arg(a, 1).map(|_| int(a, 1)).transpose()?.unwrap_or(1);
            nova_de(a, |i| {
                let mut r = i.clone();
                for _ in 0..vezes.rem_euclid(4) {
                    // horário: o pixel (x, y) vai para (altura - 1 - y, x)
                    let mut px = vec![PRETO; r.px.len()];
                    let nl = r.a;
                    for y in 0..r.a {
                        for x in 0..r.l {
                            px[x * nl + (r.a - 1 - y)] = r.get(x, y);
                        }
                    }
                    r = r.com_pixels(r.a, r.l, px);
                }
                Ok(r)
            })
        },
        "recortar" => |_, a| {
            let (x, y) = (int(a, 1)?, int(a, 2)?);
            let (l, h) = (
                tamanho_arg(a, 3, "a largura")?,
                tamanho_arg(a, 4, "a altura")?,
            );
            nova_de(a, |i| {
                let x0 = x.max(0) as usize;
                let y0 = y.max(0) as usize;
                let x1 = ((x + l as i64).max(0) as usize).min(i.l);
                let y1 = ((y + h as i64).max(0) as usize).min(i.a);
                if x0 >= x1 || y0 >= y1 {
                    return Err(ErroExec::novo(
                        "E3007",
                        format!(
                            "o recorte começando em ({x}, {y}) fica fora da imagem de {} x {}",
                            i.l, i.a
                        ),
                    ));
                }
                let px = (y0..y1)
                    .flat_map(|yy| (x0..x1).map(move |xx| (xx, yy)))
                    .map(|(xx, yy)| i.get(xx, yy))
                    .collect();
                Ok(i.com_pixels(x1 - x0, y1 - y0, px))
            })
        },
        "redimensionar" => |_, a| {
            let (l, h) = (
                tamanho_arg(a, 1, "a largura")?,
                tamanho_arg(a, 2, "a altura")?,
            );
            let bilinear = match arg(a, 3) {
                None => false,
                Some(_) => match normalizar_nome(&texto(a, 3)?).as_str() {
                    "vizinho" | "vizinhomaisproximo" => false,
                    "bilinear" => true,
                    m => {
                        return Err(erro_imagem(format!(
                            "modo de redimensionar desconhecido: \"{m}\""
                        ))
                        .sugerindo("use \"vizinho\" ou \"bilinear\""))
                    }
                },
            };
            nova_de(a, |i| i.redimensionar(l, h, bilinear))
        },
        "convoluir" => |_, a| {
            let k = nucleo_de(a.get(1).unwrap_or(&Valor::Nulo))?;
            nova_de(a, |i| Ok(i.convoluir(&k)))
        },
        "desfocar" => |_, a| {
            nova_de(a, |i| {
                Ok(i.convoluir(&nucleo("gaussiano").unwrap_or_default()))
            })
        },
        "nitidez" => |_, a| {
            nova_de(a, |i| {
                Ok(i.convoluir(&nucleo("nitidez").unwrap_or_default()))
            })
        },
        "bordas" => |_, a| nova_de(a, |i| Ok(i.sobel())),
        "histograma" => |_, a| {
            let canal = match arg(a, 1) {
                None => 3,
                Some(_) => match normalizar_nome(&texto(a, 1)?).as_str() {
                    "cinza" => 3,
                    "vermelho" | "r" => 0,
                    "verde" | "g" => 1,
                    "azul" | "b" => 2,
                    c => {
                        return Err(erro_imagem(format!("canal desconhecido: \"{c}\""))
                            .sugerindo("use \"cinza\", \"vermelho\", \"verde\" ou \"azul\""))
                    }
                },
            };
            com_img(a, |i| {
                let mut h = [0i64; 256];
                for &c in &i.px {
                    let v = if canal == 3 { luminancia(c) } else { c[canal] };
                    h[v as usize] += 1;
                }
                Ok(Valor::vetor(h.iter().map(|&n| Valor::Inteiro(n)).collect()))
            })
        },
        "linha" => |_, a| {
            let p: Vec<i64> = (1..5).map(|k| int(a, k)).collect::<Resultado<_>>()?;
            let c = cor_de(a.get(5).unwrap_or(&Valor::Nulo))?;
            let esp = arg(a, 6).map(|_| int(a, 6)).transpose()?.unwrap_or(1);
            com_img_mut(a, |i| {
                if esp > 1 {
                    let f = |k: usize| p[k] as f64 + 0.5;
                    i.linha_grossa((f(0), f(1)), (f(2), f(3)), esp as f64, c);
                } else {
                    i.linha(p[0], p[1], p[2], p[3], c);
                }
                Ok(Valor::Nulo)
            })
        },
        "poligono" => |_, a| {
            let pts = pontos_poligono(a.get(1).unwrap_or(&Valor::Nulo))?;
            let c = cor_de(a.get(2).unwrap_or(&Valor::Nulo))?;
            let cheio = logico_arg(a, 3);
            com_img_mut(a, |i| {
                // a máscara junta o interior e o contorno, para que cada
                // pixel seja pintado uma vez só (cores com transparência)
                let mut m = Img::nova(i.l, i.a, [0, 0, 0, 0])?;
                let marca = [255, 255, 255, 255];
                if cheio {
                    let centros: Vec<(f64, f64)> = pts
                        .iter()
                        .map(|&(x, y)| (x as f64 + 0.5, y as f64 + 0.5))
                        .collect();
                    m.poligono(&centros, marca);
                }
                for k in 0..pts.len() {
                    let (p, q) = (pts[k], pts[(k + 1) % pts.len()]);
                    m.linha(p.0, p.1, q.0, q.1, marca);
                }
                for (px, mk) in i.px.iter_mut().zip(&m.px) {
                    if mk[3] > 0 {
                        *px = compor(*px, c);
                    }
                }
                Ok(Valor::Nulo)
            })
        },
        "retangulo" => |_, a| {
            let (x, y, l, h) = (int(a, 1)?, int(a, 2)?, int(a, 3)?, int(a, 4)?);
            let c = cor_de(a.get(5).unwrap_or(&Valor::Nulo))?;
            let cheio = logico_arg(a, 6);
            com_img_mut(a, |i| {
                if l > 0 && h > 0 {
                    if cheio {
                        for yy in y..y + h {
                            for xx in x..x + l {
                                i.pintar(xx, yy, c);
                            }
                        }
                    } else {
                        let (x1, y1) = (x + l - 1, y + h - 1);
                        i.linha(x, y, x1, y, c);
                        i.linha(x, y1, x1, y1, c);
                        i.linha(x, y, x, y1, c);
                        i.linha(x1, y, x1, y1, c);
                    }
                }
                Ok(Valor::Nulo)
            })
        },
        "circulo" => |_, a| {
            let (cx, cy, r) = (int(a, 1)?, int(a, 2)?, int(a, 3)?);
            let c = cor_de(a.get(4).unwrap_or(&Valor::Nulo))?;
            let cheio = logico_arg(a, 5);
            com_img_mut(a, |i| {
                i.circulo(cx, cy, r, c, cheio);
                Ok(Valor::Nulo)
            })
        },
        "preencher" => |_, a| {
            let (x, y) = (int(a, 1)?, int(a, 2)?);
            let c = cor_de(a.get(3).unwrap_or(&Valor::Nulo))?;
            com_img_mut(a, |i| {
                i.balde(x, y, c);
                Ok(Valor::Nulo)
            })
        },
        "salvar" => |vm, a| {
            let caminho = texto(a, 1)?;
            let binario = logico_arg(a, 2);
            let img = com_img(a, |i| Ok(i.clone()))?;
            salvar(vm, &img, &caminho, binario)?;
            Ok(Valor::Nulo)
        },
        "paraTexto" => |_, a| {
            let f = match arg(a, 1) {
                None => "ppm".to_string(),
                Some(_) => texto(a, 1)?.to_lowercase(),
            };
            if !matches!(f.as_str(), "ppm" | "pgm" | "pbm") {
                return Err(erro_imagem(format!("formato Netpbm desconhecido: \"{f}\""))
                    .sugerindo("use \"ppm\", \"pgm\" ou \"pbm\""));
            }
            com_img(a, |i| Ok(v_texto(netpbm_texto(i, &f))))
        },
        "paraSvg" => |_, a| com_img(a, |i| Ok(v_texto(i.svg()))),
        "mostrar" => |vm, a| {
            let colunas = arg(a, 1)
                .map(|_| int(a, 1))
                .transpose()?
                .unwrap_or(64)
                .max(1) as usize;
            let img = com_img(a, |i| Ok(i.clone()))?;
            mostrar_figura(vm, &img.svg(), || texto_terminal(&img, colunas));
            Ok(Valor::Nulo)
        },
        _ => return None,
    })
}

fn com_cor<R>(a: &[Valor], f: impl FnOnce(Rgba) -> Resultado<R>) -> Resultado<R> {
    com::<CorV, _>(a, 0, "cor", |c| f(c.0))
}

fn fator(a: &[Valor], i: usize, padrao: f64) -> Resultado<f64> {
    Ok(arg(a, i).map(|_| real(a, i)).transpose()?.unwrap_or(padrao))
}

fn metodo_cor(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "vermelho" => |_, a| com_cor(a, |c| Ok(Valor::Inteiro(c[0] as i64))),
        "verde" => |_, a| com_cor(a, |c| Ok(Valor::Inteiro(c[1] as i64))),
        "azul" => |_, a| com_cor(a, |c| Ok(Valor::Inteiro(c[2] as i64))),
        "alfa" => |_, a| com_cor(a, |c| Ok(Valor::Inteiro(c[3] as i64))),
        "cinza" => |_, a| com_cor(a, |c| Ok(Valor::Inteiro(luminancia(c) as i64))),
        "paraHex" => |_, a| {
            com_cor(a, |c| {
                let mut s = hex_de(c);
                if c[3] != 255 {
                    s.push_str(&format!("{:02x}", c[3]));
                }
                Ok(v_texto(s))
            })
        },
        "paraTupla" => |_, a| {
            com_cor(a, |c| {
                Ok(Valor::tupla(
                    c.iter().map(|&v| Valor::Inteiro(v as i64)).collect(),
                ))
            })
        },
        "nome" => |_, a| {
            com_cor(a, |c| {
                Ok(CORES
                    .iter()
                    .find(|(_, v)| *v == c)
                    .map_or(Valor::Nulo, |(n, _)| v_texto(n)))
            })
        },
        "misturar" => |_, a| {
            let outra = cor_de(a.get(1).unwrap_or(&Valor::Nulo))?;
            let t = fator(a, 2, 0.5)?;
            com_cor(a, |c| Ok(valor_cor(misturar(c, outra, t))))
        },
        "clarear" => |_, a| {
            let t = fator(a, 1, 0.2)?;
            com_cor(a, |c| Ok(valor_cor(misturar(c, [255, 255, 255, c[3]], t))))
        },
        "escurecer" => |_, a| {
            let t = fator(a, 1, 0.2)?;
            com_cor(a, |c| Ok(valor_cor(misturar(c, [0, 0, 0, c[3]], t))))
        },
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    match rec {
        Receptor::Imagem => metodo_imagem(nome),
        Receptor::Cor => metodo_cor(nome),
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn netpbm_ida_e_volta() {
        let mut img = Img::nova(10, 3, BRANCO).unwrap();
        img.pintar(1, 1, [10, 200, 30, 255]);
        img.pintar(9, 2, PRETO);
        for f in ["ppm", "pgm", "pbm"] {
            let t = netpbm_texto(&img, f);
            let lido = ler_netpbm(t.as_bytes()).unwrap();
            let b = netpbm_binario(&img, f);
            let lido_b = ler_netpbm(&b).unwrap();
            assert_eq!(lido.px, lido_b.px, "{f}");
            assert_eq!((lido.l, lido.a), (10, 3));
        }
        let t = netpbm_texto(&img, "ppm");
        assert_eq!(ler_netpbm(t.as_bytes()).unwrap().px, img.px);
    }

    #[test]
    fn netpbm_com_comentarios_e_maximo_diferente() {
        let t = "P2 # comentário\n# outro\n3 1\n15\n0 15 7\n";
        let i = ler_netpbm(t.as_bytes()).unwrap();
        assert_eq!(i.maximo, 15);
        assert_eq!(i.px[1], BRANCO);
        assert_eq!(i.px[2][0], 119);
        assert!(ler_netpbm(b"P1 2 2 0 1 0").is_err());
        assert_eq!(ler_netpbm(b"P1 3 1 010").unwrap().px[1], PRETO);
    }

    #[test]
    fn giro_e_espelho() {
        let mut img = Img::nova(3, 2, BRANCO).unwrap();
        img.pintar(0, 0, PRETO);
        let mut r = img.clone();
        let mut px = vec![PRETO; 6];
        for y in 0..r.a {
            for x in 0..r.l {
                px[x * r.a + (r.a - 1 - y)] = r.get(x, y);
            }
        }
        r = r.com_pixels(2, 3, px);
        assert_eq!(r.get(1, 0), PRETO);
    }

    #[test]
    fn cores_por_nome_e_hex() {
        assert_eq!(cor_por_nome("Cinza Claro"), Some([211, 211, 211, 255]));
        assert_eq!(cor_por_nome("salmao"), Some([250, 128, 114, 255]));
        assert_eq!(hex("#f80"), Some([255, 136, 0, 255]));
        assert_eq!(compor(BRANCO, [0, 0, 0, 128]), [127, 127, 127, 255]);
    }
}
