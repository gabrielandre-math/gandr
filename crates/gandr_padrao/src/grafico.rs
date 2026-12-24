//! Módulo `gráfico`: a tartaruga, a tela de desenho 2D e os gráficos de dados
//! (barras, linhas, dispersão, pizza e histograma).
//!
//! Os três montam a mesma lista de formas (`Desenho`, em pixels, com y
//! crescendo para baixo), e dela saem o SVG, a imagem (PNG pelo módulo
//! `imagens`) e o desenho em pontos braille para o terminal. Os gráficos de
//! dados têm ainda um texto próprio, com barras de blocos e eixos.

use crate::dados::valores_de;
use crate::imagens::{self, cor_arg, cor_de, hex_de, Img, Rgba, PRETO};
use crate::nativos::com;
use crate::{arg, real, texto, v_texto};
use gandr_semantica::Receptor;
use gandr_vm::nativo::Vista;
use gandr_vm::{ErroExec, FnNativa, Resultado, Valor, ValorNativo, Vm};
use std::any::Any;
use std::cell::RefCell;
use std::f64::consts::PI;
use std::fmt::Write as _;

type Ponto = (f64, f64);

// ----- formas e desenho ----------------------------------------------------------------

#[derive(Debug, Clone)]
enum Forma {
    /// Linha aberta por vários pontos.
    Linha {
        pts: Vec<Ponto>,
        cor: Rgba,
        esp: f64,
    },
    /// Polígono fechado, com contorno e preenchimento opcionais.
    Poligono {
        pts: Vec<Ponto>,
        traco: Option<Rgba>,
        esp: f64,
        fundo: Option<Rgba>,
    },
    Elipse {
        c: Ponto,
        rx: f64,
        ry: f64,
        traco: Option<Rgba>,
        esp: f64,
        fundo: Option<Rgba>,
    },
    Texto {
        p: Ponto,
        t: String,
        cor: Rgba,
        tam: f64,
        /// "start", "middle" ou "end".
        ancora: &'static str,
        vertical: bool,
        negrito: bool,
    },
}

#[derive(Debug, Clone)]
struct Desenho {
    l: f64,
    a: f64,
    fundo: Option<Rgba>,
    formas: Vec<Forma>,
}

/// Tira o ruído de ponto flutuante das contas com seno e cosseno (e o -0.0),
/// para que quatro lados de um quadrado voltem exatamente a (0, 0).
fn arredondar(v: f64) -> f64 {
    let r = (v * 1e9).round() / 1e9;
    if r == 0.0 {
        0.0
    } else {
        r
    }
}

fn erro_grafico(msg: impl Into<String>) -> ErroExec {
    ErroExec::novo("E3090", msg.into())
}

fn num(x: f64) -> String {
    let r = (x * 100.0).round() / 100.0;
    let s = format!("{r:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.to_string()
    }
}

fn escapar(t: &str) -> String {
    t.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn pintura(nome: &str, c: Option<Rgba>) -> String {
    match c {
        None => format!(" {nome}=\"none\""),
        Some(c) if c[3] == 255 => format!(" {nome}=\"{}\"", hex_de(c)),
        Some(c) => format!(
            " {nome}=\"{}\" {nome}-opacity=\"{}\"",
            hex_de(c),
            num(c[3] as f64 / 255.0)
        ),
    }
}

fn pontos_svg(pts: &[Ponto]) -> String {
    pts.iter()
        .map(|(x, y)| format!("{},{}", num(*x), num(*y)))
        .collect::<Vec<_>>()
        .join(" ")
}

fn elipse_pts(c: Ponto, rx: f64, ry: f64) -> Vec<Ponto> {
    let n = ((rx.max(ry) * 0.8) as usize).clamp(24, 180);
    (0..n)
        .map(|i| {
            let t = i as f64 / n as f64 * 2.0 * PI;
            (c.0 + rx * t.cos(), c.1 + ry * t.sin())
        })
        .collect()
}

impl Desenho {
    fn novo(l: f64, a: f64, fundo: Option<Rgba>) -> Desenho {
        Desenho {
            l,
            a,
            fundo,
            formas: Vec::new(),
        }
    }

    fn texto(&mut self, p: Ponto, t: &str, tam: f64, ancora: &'static str) {
        self.formas.push(Forma::Texto {
            p,
            t: t.to_string(),
            cor: [51, 51, 51, 255],
            tam,
            ancora,
            vertical: false,
            negrito: false,
        });
    }

    /// O desenho para o passo a passo.
    fn vista(&self) -> Vista {
        Vista::Imagem {
            endereco: format!(
                "data:image/svg+xml;base64,{}",
                crate::png::base64(self.svg().as_bytes())
            ),
            largura: self.l.round() as usize,
            altura: self.a.round() as usize,
        }
    }

    fn svg(&self) -> String {
        let (l, a) = (num(self.l), num(self.a));
        let mut s = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{l}\" height=\"{a}\" viewBox=\"0 0 {l} {a}\" font-family=\"sans-serif\">"
        );
        if let Some(f) = self.fundo {
            let _ = write!(
                s,
                "<rect width=\"{l}\" height=\"{a}\"{}/>",
                pintura("fill", Some(f))
            );
        }
        for f in &self.formas {
            match f {
                Forma::Linha { pts, cor, esp } => {
                    let _ = write!(
                        s,
                        "<polyline points=\"{}\" fill=\"none\"{} stroke-width=\"{}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                        pontos_svg(pts),
                        pintura("stroke", Some(*cor)),
                        num(*esp)
                    );
                }
                Forma::Poligono {
                    pts,
                    traco,
                    esp,
                    fundo,
                } => {
                    let _ = write!(
                        s,
                        "<polygon points=\"{}\"{}{}{}/>",
                        pontos_svg(pts),
                        pintura("fill", *fundo),
                        pintura("stroke", *traco),
                        if traco.is_some() {
                            format!(" stroke-width=\"{}\" stroke-linejoin=\"round\"", num(*esp))
                        } else {
                            String::new()
                        }
                    );
                }
                Forma::Elipse {
                    c,
                    rx,
                    ry,
                    traco,
                    esp,
                    fundo,
                } => {
                    let _ = write!(
                        s,
                        "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"{}{}{}/>",
                        num(c.0),
                        num(c.1),
                        num(*rx),
                        num(*ry),
                        pintura("fill", *fundo),
                        pintura("stroke", *traco),
                        if traco.is_some() {
                            format!(" stroke-width=\"{}\"", num(*esp))
                        } else {
                            String::new()
                        }
                    );
                }
                Forma::Texto {
                    p,
                    t,
                    cor,
                    tam,
                    ancora,
                    vertical,
                    negrito,
                } => {
                    let giro = if *vertical {
                        format!(" transform=\"rotate(-90 {} {})\"", num(p.0), num(p.1))
                    } else {
                        String::new()
                    };
                    let _ = write!(
                        s,
                        "<text x=\"{}\" y=\"{}\" font-size=\"{}\" text-anchor=\"{ancora}\"{}{}{giro}>{}</text>",
                        num(p.0),
                        num(p.1),
                        num(*tam),
                        pintura("fill", Some(*cor)),
                        if *negrito { " font-weight=\"bold\"" } else { "" },
                        escapar(t)
                    );
                }
            }
        }
        s.push_str("</svg>");
        s
    }

    /// A imagem do desenho (os textos ficam de fora).
    fn imagem(&self) -> Resultado<Img> {
        let (l, a) = (
            self.l.round().max(1.0) as usize,
            self.a.round().max(1.0) as usize,
        );
        let mut img = Img::nova(l, a, self.fundo.unwrap_or([255, 255, 255, 0]))?;
        img.formato = "png";
        let contorno = |img: &mut Img, pts: &[Ponto], fechar: bool, cor: Rgba, esp: f64| {
            let n = pts.len();
            let fim = if fechar { n } else { n.saturating_sub(1) };
            for i in 0..fim {
                img.linha_grossa(pts[i], pts[(i + 1) % n], esp, cor);
            }
            if esp > 2.0 {
                for p in pts {
                    img.disco(*p, esp / 2.0, cor);
                }
            }
        };
        for f in &self.formas {
            match f {
                Forma::Linha { pts, cor, esp } => contorno(&mut img, pts, false, *cor, *esp),
                Forma::Poligono {
                    pts,
                    traco,
                    esp,
                    fundo,
                } => {
                    if let Some(c) = fundo {
                        img.poligono(pts, *c);
                    }
                    if let Some(c) = traco {
                        contorno(&mut img, pts, true, *c, *esp);
                    }
                }
                Forma::Elipse {
                    c,
                    rx,
                    ry,
                    traco,
                    esp,
                    fundo,
                } => {
                    let pts = elipse_pts(*c, *rx, *ry);
                    if let Some(cor) = fundo {
                        img.poligono(&pts, *cor);
                    }
                    if let Some(cor) = traco {
                        contorno(&mut img, &pts, true, *cor, *esp);
                    }
                }
                Forma::Texto { .. } => {}
            }
        }
        Ok(img)
    }

    /// Os pontos de todas as formas (para recortar o desenho da tartaruga).
    fn limites(&self) -> Option<(Ponto, Ponto)> {
        let mut pts: Vec<Ponto> = Vec::new();
        for f in &self.formas {
            match f {
                Forma::Linha { pts: p, .. } | Forma::Poligono { pts: p, .. } => pts.extend(p),
                Forma::Elipse { c, rx, ry, .. } => {
                    pts.push((c.0 - rx, c.1 - ry));
                    pts.push((c.0 + rx, c.1 + ry));
                }
                Forma::Texto { p, t, tam, .. } => {
                    pts.push(*p);
                    pts.push((p.0 + t.chars().count() as f64 * tam * 0.6, p.1 - tam));
                }
            }
        }
        let mut it = pts.into_iter();
        let p0 = it.next()?;
        Some(it.fold((p0, p0), |(a, b), p| {
            ((a.0.min(p.0), a.1.min(p.1)), (b.0.max(p.0), b.1.max(p.1)))
        }))
    }

    /// O desenho em pontos braille, até `colunas` caracteres de largura.
    /// Com `recortar`, só a parte desenhada (a tartaruga), senão a tela toda.
    fn braille(&self, colunas: usize, recortar: bool) -> String {
        let (orig, tam) = match (recortar, self.limites()) {
            (true, Some((a, b))) => {
                let m = 2.0;
                (
                    (a.0 - m, a.1 - m),
                    ((b.0 - a.0) + 2.0 * m, (b.1 - a.1) + 2.0 * m),
                )
            }
            (true, None) => return String::new(),
            _ => ((0.0, 0.0), (self.l, self.a)),
        };
        let pontos_x = (colunas * 2) as f64;
        let escala = (pontos_x / tam.0.max(1.0))
            .min(1.0)
            .min(160.0 / tam.1.max(1.0));
        let w = ((tam.0 * escala).ceil() as usize).max(2);
        let h = ((tam.1 * escala).ceil() as usize).max(4);
        let mut b = Braille::novo(w, h);
        let p = |q: &Ponto| ((q.0 - orig.0) * escala, (q.1 - orig.1) * escala);
        let mut textos = Vec::new();
        for f in &self.formas {
            match f {
                Forma::Linha { pts, .. } => {
                    let q: Vec<Ponto> = pts.iter().map(p).collect();
                    b.caminho(&q, false);
                }
                Forma::Poligono { pts, fundo, .. } => {
                    let q: Vec<Ponto> = pts.iter().map(p).collect();
                    if fundo.is_some() {
                        b.encher(&q);
                    }
                    b.caminho(&q, true);
                }
                Forma::Elipse {
                    c, rx, ry, fundo, ..
                } => {
                    let q: Vec<Ponto> = elipse_pts(*c, *rx, *ry).iter().map(p).collect();
                    if fundo.is_some() {
                        b.encher(&q);
                    }
                    b.caminho(&q, true);
                }
                Forma::Texto { p: q, t, .. } => {
                    let (x, y) = p(q);
                    textos.push(((x / 2.0) as usize, (y / 4.0) as usize, t.clone()));
                }
            }
        }
        let mut linhas: Vec<Vec<char>> = b.linhas().iter().map(|l| l.chars().collect()).collect();
        for (cx, cy, t) in textos {
            if let Some(l) = linhas.get_mut(cy.min(b.h.div_ceil(4).saturating_sub(1))) {
                for (i, ch) in t.chars().enumerate() {
                    if let Some(c) = l.get_mut(cx + i) {
                        *c = ch;
                    }
                }
            }
        }
        linhas
            .into_iter()
            .map(|l| l.into_iter().collect::<String>().trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

// ----- pontos braille ------------------------------------------------------------------

struct Braille {
    w: usize,
    h: usize,
    pontos: Vec<bool>,
}

impl Braille {
    fn novo(w: usize, h: usize) -> Braille {
        Braille {
            w,
            h,
            pontos: vec![false; w * h],
        }
    }

    fn marcar(&mut self, x: f64, y: f64) {
        if x >= 0.0 && y >= 0.0 {
            let (x, y) = (x as usize, y as usize);
            if x < self.w && y < self.h {
                self.pontos[y * self.w + x] = true;
            }
        }
    }

    fn linha(&mut self, a: Ponto, b: Ponto) {
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as usize;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            self.marcar(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        }
    }

    fn caminho(&mut self, pts: &[Ponto], fechar: bool) {
        for par in pts.windows(2) {
            self.linha(par[0], par[1]);
        }
        if fechar && pts.len() > 2 {
            self.linha(pts[pts.len() - 1], pts[0]);
        }
        if pts.len() == 1 {
            self.marcar(pts[0].0, pts[0].1);
        }
    }

    fn encher(&mut self, pts: &[Ponto]) {
        if pts.len() < 3 {
            return;
        }
        for y in 0..self.h {
            let yc = y as f64 + 0.5;
            let mut xs = Vec::new();
            for i in 0..pts.len() {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                if (a.1 <= yc) != (b.1 <= yc) {
                    xs.push(a.0 + (yc - a.1) / (b.1 - a.1) * (b.0 - a.0));
                }
            }
            xs.sort_by(|a, b| a.total_cmp(b));
            for par in xs.as_chunks::<2>().0 {
                let mut x = par[0].round().max(0.0);
                while x < par[1] {
                    self.marcar(x, y as f64);
                    x += 1.0;
                }
            }
        }
    }

    fn linhas(&self) -> Vec<String> {
        const BITS: [[u32; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
        let mut r = Vec::new();
        for cy in 0..self.h.div_ceil(4) {
            let mut s = String::new();
            for cx in 0..self.w.div_ceil(2) {
                let mut bits = 0;
                for (dy, linha) in BITS.iter().enumerate() {
                    for (dx, bit) in linha.iter().enumerate() {
                        let (x, y) = (cx * 2 + dx, cy * 4 + dy);
                        if x < self.w && y < self.h && self.pontos[y * self.w + x] {
                            bits |= bit;
                        }
                    }
                }
                s.push(if bits == 0 {
                    ' '
                } else {
                    char::from_u32(0x2800 + bits).unwrap_or(' ')
                });
            }
            r.push(s);
        }
        r
    }
}

// ----- saídas comuns -------------------------------------------------------------------

fn salvar(
    vm: &mut Vm,
    caminho: &str,
    svg: impl FnOnce() -> String,
    img: impl FnOnce() -> Resultado<Img>,
) -> Resultado<Valor> {
    let ext = caminho
        .rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "svg" => vm.ambiente.gravar_arquivo(caminho, &svg(), false)?,
        "png" => vm.ambiente.gravar_bytes(caminho, &img()?.png())?,
        _ => {
            return Err(
                erro_grafico(format!("não sei gravar desenhos com a extensão \"{ext}\""))
                    .sugerindo("use .svg ou .png"),
            )
        }
    }
    Ok(Valor::Nulo)
}

fn mostrar(vm: &mut Vm, svg: String, texto: impl FnOnce() -> String) -> Resultado<Valor> {
    imagens::mostrar_figura(vm, &svg, || {
        let t = texto();
        if t.is_empty() {
            String::new()
        } else {
            format!("{t}\n")
        }
    });
    Ok(Valor::Nulo)
}

fn espessura(a: &[Valor], i: usize, padrao: f64) -> Resultado<f64> {
    Ok(arg(a, i)
        .map(|_| real(a, i))
        .transpose()?
        .unwrap_or(padrao)
        .max(0.1))
}

fn cor_opcional(a: &[Valor], i: usize) -> Resultado<Option<Rgba>> {
    arg(a, i).map(cor_de).transpose()
}

fn tamanho(a: &[Valor], i: usize, padrao: f64, o_que: &str) -> Resultado<f64> {
    let v = arg(a, i)
        .map(|_| crate::int(a, i))
        .transpose()?
        .unwrap_or(padrao as i64);
    if !(1..=4000).contains(&v) {
        return Err(erro_grafico(format!(
            "{o_que} precisa ficar entre 1 e 4000 (recebeu {v})"
        )));
    }
    Ok(v as f64)
}

// ----- tartaruga -------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct Tart {
    x: f64,
    y: f64,
    ang: f64,
    caneta: bool,
    cor: Rgba,
    esp: f64,
    des: Desenho,
    /// Onde o preenchimento começou: a cor, os pontos e a posição na lista.
    preench: Option<(Rgba, Vec<Ponto>, usize)>,
}

impl Tart {
    fn nova(l: f64, a: f64) -> Tart {
        Tart {
            x: 0.0,
            y: 0.0,
            ang: 0.0,
            caneta: true,
            cor: PRETO,
            esp: 1.0,
            des: Desenho::novo(l, a, Some([255, 255, 255, 255])),
            preench: None,
        }
    }

    /// Da coordenada da tartaruga (centro, y para cima) para a da tela.
    fn tela(&self, x: f64, y: f64) -> Ponto {
        (self.des.l / 2.0 + x, self.des.a / 2.0 - y)
    }

    fn ir(&mut self, x: f64, y: f64) {
        let (a, b) = (self.tela(self.x, self.y), self.tela(x, y));
        if self.caneta {
            let junta = match self.des.formas.last_mut() {
                Some(Forma::Linha { pts, cor, esp })
                    if *cor == self.cor && *esp == self.esp && pts.last() == Some(&a) =>
                {
                    pts.push(b);
                    true
                }
                _ => false,
            };
            if !junta {
                self.des.formas.push(Forma::Linha {
                    pts: vec![a, b],
                    cor: self.cor,
                    esp: self.esp,
                });
            }
        }
        if let Some((_, pts, _)) = &mut self.preench {
            pts.push(b);
        }
        self.x = x;
        self.y = y;
    }

    fn frente(&mut self, d: f64) {
        let r = self.ang.to_radians();
        let (x, y) = (self.x + d * r.cos(), self.y + d * r.sin());
        // evita -0.0000001 nas posições que deviam ser inteiras
        let limpar = |v: f64| {
            if (v - v.round()).abs() < 1e-9 {
                v.round()
            } else {
                v
            }
        };
        self.ir(limpar(x), limpar(y));
    }

    fn circulo(&mut self, raio: f64, extensao: f64) {
        if raio == 0.0 {
            return;
        }
        let normal = (self.ang + 90.0).to_radians();
        let c = (self.x + raio * normal.cos(), self.y + raio * normal.sin());
        let total = raio.signum() * extensao;
        let passos = ((extensao.abs() / 5.0).ceil() as usize).max(4);
        let inicio = self.ang;
        for i in 1..=passos {
            let ang = inicio + total * i as f64 / passos as f64;
            let r = (ang - 90.0).to_radians();
            self.ang = ang;
            self.ir(c.0 + raio * r.cos(), c.1 + raio * r.sin());
        }
        self.ang = (inicio + total).rem_euclid(360.0);
    }

    fn comecar_preenchimento(&mut self, cor: Rgba) {
        let p = self.tela(self.x, self.y);
        self.preench = Some((cor, vec![p], self.des.formas.len()));
    }

    fn terminar_preenchimento(&mut self) {
        if let Some((cor, pts, pos)) = self.preench.take() {
            if pts.len() >= 3 {
                self.des.formas.insert(
                    pos,
                    Forma::Poligono {
                        pts,
                        traco: None,
                        esp: 0.0,
                        fundo: Some(cor),
                    },
                );
            }
        }
    }
}

#[derive(Debug)]
pub struct TartarugaV(RefCell<Tart>);

impl ValorNativo for TartarugaV {
    fn receptor(&self) -> u8 {
        Receptor::Tartaruga as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "tartaruga"
    }
    fn exibir(&self) -> String {
        let t = self.0.borrow();
        format!(
            "<tartaruga em ({}, {}) virada para {} graus>",
            num(t.x),
            num(t.y),
            num(t.ang)
        )
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        Some(self.0.borrow().des.vista())
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

fn com_tart<R>(a: &[Valor], f: impl FnOnce(&mut Tart) -> Resultado<R>) -> Resultado<R> {
    com::<TartarugaV, _>(a, 0, "tartaruga", |t| f(&mut t.0.borrow_mut()))
}

fn tart_vazio(a: &[Valor], f: impl FnOnce(&mut Tart) -> Resultado<()>) -> Resultado<Valor> {
    com_tart(a, f).map(|_| Valor::Nulo)
}

fn metodo_tartaruga(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "frente" => |_, a| {
            let d = real(a, 1)?;
            tart_vazio(a, |t| {
                t.frente(d);
                Ok(())
            })
        },
        "tras" => |_, a| {
            let d = real(a, 1)?;
            tart_vazio(a, |t| {
                t.frente(-d);
                Ok(())
            })
        },
        "esquerda" => |_, a| {
            let g = real(a, 1)?;
            tart_vazio(a, |t| {
                t.ang = (t.ang + g).rem_euclid(360.0);
                Ok(())
            })
        },
        "direita" => |_, a| {
            let g = real(a, 1)?;
            tart_vazio(a, |t| {
                t.ang = (t.ang - g).rem_euclid(360.0);
                Ok(())
            })
        },
        "levantar" => |_, a| {
            tart_vazio(a, |t| {
                t.caneta = false;
                Ok(())
            })
        },
        "abaixar" => |_, a| {
            tart_vazio(a, |t| {
                t.caneta = true;
                Ok(())
            })
        },
        "cor" => |_, a| {
            let c = cor_de(a.get(1).unwrap_or(&Valor::Nulo))?;
            tart_vazio(a, |t| {
                t.cor = c;
                Ok(())
            })
        },
        "espessura" => |_, a| {
            let e = espessura(a, 1, 1.0)?;
            tart_vazio(a, |t| {
                t.esp = e;
                Ok(())
            })
        },
        "irPara" => |_, a| {
            let (x, y) = (real(a, 1)?, real(a, 2)?);
            tart_vazio(a, |t| {
                t.ir(x, y);
                Ok(())
            })
        },
        "apontar" => |_, a| {
            let g = real(a, 1)?;
            tart_vazio(a, |t| {
                t.ang = g.rem_euclid(360.0);
                Ok(())
            })
        },
        "casa" => |_, a| {
            tart_vazio(a, |t| {
                t.ir(0.0, 0.0);
                t.ang = 0.0;
                Ok(())
            })
        },
        "circulo" => |_, a| {
            let r = real(a, 1)?;
            let ext = arg(a, 2).map(|_| real(a, 2)).transpose()?.unwrap_or(360.0);
            tart_vazio(a, |t| {
                t.circulo(r, ext);
                Ok(())
            })
        },
        "comecarPreenchimento" => |_, a| {
            let c = cor_opcional(a, 1)?;
            tart_vazio(a, |t| {
                let c = c.unwrap_or(t.cor);
                t.comecar_preenchimento(c);
                Ok(())
            })
        },
        "terminarPreenchimento" => |_, a| {
            tart_vazio(a, |t| {
                t.terminar_preenchimento();
                Ok(())
            })
        },
        "preencher" => |vm, a| {
            let c = cor_de(a.get(1).unwrap_or(&Valor::Nulo))?;
            let f = a.get(2).cloned().unwrap_or(Valor::Nulo);
            com_tart(a, |t| {
                t.comecar_preenchimento(c);
                Ok(())
            })?;
            vm.chamar(&f, &[])?;
            tart_vazio(a, |t| {
                t.terminar_preenchimento();
                Ok(())
            })
        },
        "escrever" => |_, a| {
            let s = texto(a, 1)?;
            let tam = arg(a, 2).map(|_| real(a, 2)).transpose()?.unwrap_or(14.0);
            tart_vazio(a, |t| {
                let p = t.tela(t.x, t.y);
                t.des.formas.push(Forma::Texto {
                    p,
                    t: s.to_string(),
                    cor: t.cor,
                    tam,
                    ancora: "start",
                    vertical: false,
                    negrito: false,
                });
                Ok(())
            })
        },
        "ponto" => |_, a| {
            let d = arg(a, 1).map(|_| real(a, 1)).transpose()?;
            let c = cor_opcional(a, 2)?;
            tart_vazio(a, |t| {
                let d = d.unwrap_or((t.esp + 4.0).max(t.esp * 2.0));
                let c = c.unwrap_or(t.cor);
                let p = t.tela(t.x, t.y);
                t.des.formas.push(Forma::Elipse {
                    c: p,
                    rx: d / 2.0,
                    ry: d / 2.0,
                    traco: None,
                    esp: 0.0,
                    fundo: Some(c),
                });
                Ok(())
            })
        },
        "posicao" => |_, a| {
            com_tart(a, |t| {
                Ok(Valor::tupla(vec![
                    Valor::Real(arredondar(t.x)),
                    Valor::Real(arredondar(t.y)),
                ]))
            })
        },
        "direcao" => |_, a| com_tart(a, |t| Ok(Valor::Real(arredondar(t.ang)))),
        "velocidade" => |_, _| Ok(Valor::Nulo),
        "fundo" => |_, a| {
            let c = cor_de(a.get(1).unwrap_or(&Valor::Nulo))?;
            tart_vazio(a, |t| {
                t.des.fundo = Some(c);
                Ok(())
            })
        },
        "limpar" => |_, a| {
            tart_vazio(a, |t| {
                t.des.formas.clear();
                t.preench = None;
                Ok(())
            })
        },
        "paraSvg" => |_, a| com_tart(a, |t| Ok(v_texto(t.des.svg()))),
        "paraTexto" => |_, a| com_tart(a, |t| Ok(v_texto(t.des.braille(60, true)))),
        "paraImagem" => |_, a| com_tart(a, |t| t.des.imagem()).map(imagens::valor_imagem),
        "salvar" => |vm, a| {
            let c = texto(a, 1)?;
            let d = com_tart(a, |t| Ok(t.des.clone()))?;
            salvar(vm, &c, || d.svg(), || d.imagem())
        },
        "mostrar" => |vm, a| {
            let d = com_tart(a, |t| Ok(t.des.clone()))?;
            mostrar(vm, d.svg(), || d.braille(60, true))
        },
        _ => return None,
    })
}

// ----- tela ------------------------------------------------------------------------------

#[derive(Debug)]
pub struct TelaV(RefCell<Desenho>);

impl ValorNativo for TelaV {
    fn receptor(&self) -> u8 {
        Receptor::Tela as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "tela"
    }
    fn exibir(&self) -> String {
        let d = self.0.borrow();
        format!(
            "<tela {}x{} com {} forma{}>",
            num(d.l),
            num(d.a),
            d.formas.len(),
            if d.formas.len() == 1 { "" } else { "s" }
        )
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        Some(self.0.borrow().vista())
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

fn com_tela<R>(a: &[Valor], f: impl FnOnce(&mut Desenho) -> Resultado<R>) -> Resultado<R> {
    com::<TelaV, _>(a, 0, "tela", |t| f(&mut t.0.borrow_mut()))
}

fn por_forma(a: &[Valor], f: Forma) -> Resultado<Valor> {
    com_tela(a, |d| {
        d.formas.push(f);
        Ok(Valor::Nulo)
    })
}

fn pontos_de(v: &Valor) -> Resultado<Vec<Ponto>> {
    let ruim = || {
        erro_grafico("os pontos do polígono são um vetor de pares (x, y)")
            .sugerindo("por exemplo [(10, 10), (50, 10), (30, 40)]")
    };
    let lista = valores_de(v).ok_or_else(ruim)?;
    lista
        .iter()
        .map(|p| {
            let par = valores_de(p).ok_or_else(ruim)?;
            match par.as_slice() {
                [x, y] => Ok((
                    x.como_real().ok_or_else(ruim)?,
                    y.como_real().ok_or_else(ruim)?,
                )),
                _ => Err(ruim()),
            }
        })
        .collect()
}

fn metodo_tela(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "linha" => |_, a| {
            let p = (real(a, 1)?, real(a, 2)?);
            let q = (real(a, 3)?, real(a, 4)?);
            let cor = cor_arg(a, 5, PRETO)?;
            let esp = espessura(a, 6, 1.0)?;
            por_forma(
                a,
                Forma::Linha {
                    pts: vec![p, q],
                    cor,
                    esp,
                },
            )
        },
        "retangulo" => |_, a| {
            let (x, y, l, h) = (real(a, 1)?, real(a, 2)?, real(a, 3)?, real(a, 4)?);
            let traco = cor_arg(a, 5, PRETO)?;
            let fundo = cor_opcional(a, 6)?;
            por_forma(
                a,
                Forma::Poligono {
                    pts: vec![(x, y), (x + l, y), (x + l, y + h), (x, y + h)],
                    traco: Some(traco),
                    esp: 1.0,
                    fundo,
                },
            )
        },
        "circulo" => |_, a| {
            let (cx, cy, r) = (real(a, 1)?, real(a, 2)?, real(a, 3)?);
            let traco = cor_arg(a, 4, PRETO)?;
            let fundo = cor_opcional(a, 5)?;
            por_forma(
                a,
                Forma::Elipse {
                    c: (cx, cy),
                    rx: r.abs(),
                    ry: r.abs(),
                    traco: Some(traco),
                    esp: 1.0,
                    fundo,
                },
            )
        },
        "elipse" => |_, a| {
            let (cx, cy, rx, ry) = (real(a, 1)?, real(a, 2)?, real(a, 3)?, real(a, 4)?);
            let traco = cor_arg(a, 5, PRETO)?;
            let fundo = cor_opcional(a, 6)?;
            por_forma(
                a,
                Forma::Elipse {
                    c: (cx, cy),
                    rx: rx.abs(),
                    ry: ry.abs(),
                    traco: Some(traco),
                    esp: 1.0,
                    fundo,
                },
            )
        },
        "poligono" => |_, a| {
            let pts = pontos_de(a.get(1).unwrap_or(&Valor::Nulo))?;
            let traco = cor_arg(a, 2, PRETO)?;
            let fundo = cor_opcional(a, 3)?;
            por_forma(
                a,
                Forma::Poligono {
                    pts,
                    traco: Some(traco),
                    esp: 1.0,
                    fundo,
                },
            )
        },
        "texto" => |_, a| {
            let p = (real(a, 1)?, real(a, 2)?);
            let t = texto(a, 3)?.to_string();
            let cor = cor_arg(a, 4, PRETO)?;
            let tam = arg(a, 5).map(|_| real(a, 5)).transpose()?.unwrap_or(14.0);
            por_forma(
                a,
                Forma::Texto {
                    p,
                    t,
                    cor,
                    tam,
                    ancora: "start",
                    vertical: false,
                    negrito: false,
                },
            )
        },
        "ponto" => |_, a| {
            let p = (real(a, 1)?, real(a, 2)?);
            let cor = cor_arg(a, 3, PRETO)?;
            por_forma(
                a,
                Forma::Elipse {
                    c: p,
                    rx: 1.5,
                    ry: 1.5,
                    traco: None,
                    esp: 0.0,
                    fundo: Some(cor),
                },
            )
        },
        "fundo" => |_, a| {
            let c = cor_de(a.get(1).unwrap_or(&Valor::Nulo))?;
            com_tela(a, |d| {
                d.fundo = Some(c);
                Ok(Valor::Nulo)
            })
        },
        "limpar" => |_, a| {
            com_tela(a, |d| {
                d.formas.clear();
                Ok(Valor::Nulo)
            })
        },
        "largura" => |_, a| com_tela(a, |d| Ok(Valor::Inteiro(d.l as i64))),
        "altura" => |_, a| com_tela(a, |d| Ok(Valor::Inteiro(d.a as i64))),
        "paraSvg" => |_, a| com_tela(a, |d| Ok(v_texto(d.svg()))),
        "paraTexto" => |_, a| com_tela(a, |d| Ok(v_texto(d.braille(60, false)))),
        "paraImagem" => |_, a| com_tela(a, |d| d.imagem()).map(imagens::valor_imagem),
        "salvar" => |vm, a| {
            let c = texto(a, 1)?;
            let d = com_tela(a, |d| Ok(d.clone()))?;
            salvar(vm, &c, || d.svg(), || d.imagem())
        },
        "mostrar" => |vm, a| {
            let d = com_tela(a, |d| Ok(d.clone()))?;
            mostrar(vm, d.svg(), || d.braille(60, false))
        },
        _ => return None,
    })
}

// ----- gráficos de dados -------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tipo {
    Barras,
    Linhas,
    Dispersao,
    Pizza,
    Histograma,
}

#[derive(Debug, Clone)]
struct SerieG {
    nome: String,
    x: Vec<f64>,
    y: Vec<f64>,
}

#[derive(Debug, Clone)]
struct Fig {
    tipo: Tipo,
    /// Categorias (barras, pizza) ou bordas das faixas (histograma).
    rotulos: Vec<String>,
    bordas: Vec<f64>,
    series: Vec<SerieG>,
    titulo: String,
    eixo_x: String,
    eixo_y: String,
    legenda: Option<bool>,
    cores: Vec<Rgba>,
    l: f64,
    a: f64,
}

const PALETA: [Rgba; 8] = [
    [0x42, 0x69, 0xd0, 255],
    [0xef, 0xb1, 0x18, 255],
    [0xff, 0x72, 0x5c, 255],
    [0x6c, 0xc5, 0xb0, 255],
    [0x3c, 0xa9, 0x51, 255],
    [0xff, 0x8a, 0xb7, 255],
    [0xa4, 0x63, 0xf2, 255],
    [0x97, 0xbb, 0xf5, 255],
];

impl Fig {
    fn nova(tipo: Tipo) -> Fig {
        Fig {
            tipo,
            rotulos: Vec::new(),
            bordas: Vec::new(),
            series: Vec::new(),
            titulo: String::new(),
            eixo_x: String::new(),
            eixo_y: String::new(),
            legenda: None,
            cores: Vec::new(),
            l: 640.0,
            a: 400.0,
        }
    }

    fn cor(&self, i: usize) -> Rgba {
        self.cores
            .get(i % self.cores.len().max(1))
            .copied()
            .unwrap_or(PALETA[i % PALETA.len()])
    }

    fn mostra_legenda(&self) -> bool {
        self.legenda
            .unwrap_or(self.series.len() > 1 || self.tipo == Tipo::Pizza)
    }

    fn nome_tipo(&self) -> &'static str {
        match self.tipo {
            Tipo::Barras => "barras",
            Tipo::Linhas => "linhas",
            Tipo::Dispersao => "dispersão",
            Tipo::Pizza => "pizza",
            Tipo::Histograma => "histograma",
        }
    }
}

/// Marcas "redondas" de um eixo (1, 2 ou 5 vezes uma potência de 10).
fn marcas(min: f64, max: f64, quantas: usize) -> (f64, f64, f64) {
    let (min, max) = if (max - min).abs() < 1e-12 {
        if min == 0.0 {
            (0.0, 1.0)
        } else {
            (min - min.abs() * 0.5, max + max.abs() * 0.5)
        }
    } else {
        (min, max)
    };
    let bruto = (max - min) / quantas.max(1) as f64;
    let pot = 10f64.powf(bruto.log10().floor());
    let passo = [1.0, 2.0, 5.0, 10.0]
        .iter()
        .map(|m| m * pot)
        .find(|p| *p >= bruto * 0.999)
        .unwrap_or(10.0 * pot);
    (
        (min / passo).floor() * passo,
        (max / passo).ceil() * passo,
        passo,
    )
}

fn rotulo_marca(v: f64, passo: f64) -> String {
    let p = format!("{passo:.6}");
    let casas = p
        .trim_end_matches('0')
        .split('.')
        .nth(1)
        .map_or(0, str::len);
    let s = format!("{v:.casas$}");
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_string()
    } else {
        s
    }
}

fn largura_texto(t: &str, tam: f64) -> f64 {
    t.chars().count() as f64 * tam * 0.6
}

fn figura_desenho(f: &Fig) -> Desenho {
    let mut d = Desenho::novo(f.l, f.a, Some([255, 255, 255, 255]));
    let topo = if f.titulo.is_empty() { 20.0 } else { 44.0 };
    if !f.titulo.is_empty() {
        d.formas.push(Forma::Texto {
            p: (f.l / 2.0, 28.0),
            t: f.titulo.clone(),
            cor: [34, 34, 34, 255],
            tam: 18.0,
            ancora: "middle",
            vertical: false,
            negrito: true,
        });
    }
    let nomes_legenda: Vec<String> = if f.tipo == Tipo::Pizza {
        let total: f64 = f.series.first().map_or(0.0, |s| s.y.iter().sum());
        f.rotulos
            .iter()
            .zip(f.series.first().map_or(&[][..], |s| &s.y))
            .map(|(r, v)| format!("{r} ({}%)", num(v / total * 100.0)))
            .collect()
    } else {
        f.series.iter().map(|s| s.nome.clone()).collect()
    };
    let largura_legenda = if f.mostra_legenda() {
        nomes_legenda
            .iter()
            .map(|n| largura_texto(n, 12.0))
            .fold(0.0, f64::max)
            + 40.0
    } else {
        0.0
    };
    // a legenda fica à direita
    if f.mostra_legenda() {
        let x = f.l - largura_legenda + 10.0;
        for (i, n) in nomes_legenda.iter().enumerate() {
            let y = topo + 10.0 + i as f64 * 20.0;
            d.formas.push(Forma::Poligono {
                pts: vec![(x, y), (x + 12.0, y), (x + 12.0, y + 12.0), (x, y + 12.0)],
                traco: None,
                esp: 0.0,
                fundo: Some(f.cor(i)),
            });
            d.texto((x + 18.0, y + 10.5), n, 12.0, "start");
        }
    }
    let direita = f.l - largura_legenda - 20.0;
    if f.tipo == Tipo::Pizza {
        pizza_desenho(f, &mut d, topo, direita);
        return d;
    }
    let base = f.a - if f.eixo_x.is_empty() { 36.0 } else { 56.0 };
    // limites dos dados
    let todos_y: Vec<f64> = f.series.iter().flat_map(|s| s.y.iter().copied()).collect();
    let (mut ymin, mut ymax) = todos_y
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| {
            (a.min(v), b.max(v))
        });
    if todos_y.is_empty() {
        (ymin, ymax) = (0.0, 1.0);
    }
    if matches!(f.tipo, Tipo::Barras | Tipo::Histograma) {
        ymin = ymin.min(0.0);
        ymax = ymax.max(0.0);
    }
    let (y0, y1, py) = marcas(ymin, ymax, 5);
    let rotulos_y: Vec<String> = {
        let mut v = Vec::new();
        let mut t = y0;
        while t <= y1 + py * 0.5 {
            v.push((t, rotulo_marca(t, py)));
            t += py;
        }
        v.into_iter().map(|(_, s)| s).collect()
    };
    let esquerda = rotulos_y
        .iter()
        .map(|s| largura_texto(s, 12.0))
        .fold(0.0, f64::max)
        + if f.eixo_y.is_empty() { 18.0 } else { 38.0 };
    let (largura, altura) = ((direita - esquerda).max(10.0), (base - topo).max(10.0));
    let vy = |v: f64| base - (v - y0) / (y1 - y0) * altura;
    // grade e marcas de y
    for (i, r) in rotulos_y.iter().enumerate() {
        let v = y0 + i as f64 * py;
        let y = vy(v);
        d.formas.push(Forma::Linha {
            pts: vec![(esquerda, y), (esquerda + largura, y)],
            cor: [224, 224, 224, 255],
            esp: 1.0,
        });
        d.texto((esquerda - 6.0, y + 4.0), r, 12.0, "end");
    }
    // eixo x: categorias ou números
    let (x0, x1, px, categorias) = match f.tipo {
        Tipo::Barras => (0.0, f.rotulos.len().max(1) as f64, 1.0, true),
        Tipo::Histograma => {
            let (a, b) = (
                f.bordas.first().copied().unwrap_or(0.0),
                f.bordas.last().copied().unwrap_or(1.0),
            );
            let (_, _, p) = marcas(a, b, 6);
            (a, if b > a { b } else { a + 1.0 }, p, false)
        }
        _ => {
            let todos_x: Vec<f64> = f.series.iter().flat_map(|s| s.x.iter().copied()).collect();
            let (a, b) = todos_x
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| {
                    (a.min(v), b.max(v))
                });
            let (a, b) = if todos_x.is_empty() {
                (0.0, 1.0)
            } else {
                (a, b)
            };
            let (a, b, p) = marcas(a, b, 6);
            (a, b, p, false)
        }
    };
    let vx = |v: f64| esquerda + (v - x0) / (x1 - x0) * largura;
    if categorias {
        let banda = largura / f.rotulos.len().max(1) as f64;
        for (i, r) in f.rotulos.iter().enumerate() {
            d.texto(
                (esquerda + banda * (i as f64 + 0.5), base + 18.0),
                r,
                12.0,
                "middle",
            );
        }
    } else {
        let mut t = (x0 / px).ceil() * px;
        while t <= x1 + px * 1e-9 {
            let x = vx(t);
            if f.tipo != Tipo::Histograma {
                d.formas.push(Forma::Linha {
                    pts: vec![(x, topo), (x, base)],
                    cor: [240, 240, 240, 255],
                    esp: 1.0,
                });
            }
            d.formas.push(Forma::Linha {
                pts: vec![(x, base), (x, base + 5.0)],
                cor: [51, 51, 51, 255],
                esp: 1.0,
            });
            d.texto((x, base + 18.0), &rotulo_marca(t, px), 12.0, "middle");
            t += px;
        }
    }
    // os dados
    match f.tipo {
        Tipo::Barras => {
            let banda = largura / f.rotulos.len().max(1) as f64;
            let ns = f.series.len().max(1) as f64;
            let larg = banda * 0.8 / ns;
            for (k, s) in f.series.iter().enumerate() {
                for (i, v) in s.y.iter().enumerate() {
                    let x = esquerda + banda * i as f64 + banda * 0.1 + larg * k as f64;
                    let (ya, yb) = (vy(0.0), vy(*v));
                    let (topo_b, baixo) = (ya.min(yb), ya.max(yb));
                    d.formas.push(Forma::Poligono {
                        pts: vec![
                            (x, topo_b),
                            (x + larg, topo_b),
                            (x + larg, baixo),
                            (x, baixo),
                        ],
                        traco: None,
                        esp: 0.0,
                        fundo: Some(f.cor(k)),
                    });
                }
            }
        }
        Tipo::Histograma => {
            if let Some(s) = f.series.first() {
                for (i, v) in s.y.iter().enumerate() {
                    let (xa, xb) = (vx(f.bordas[i]), vx(f.bordas[i + 1]));
                    let (ya, yb) = (vy(0.0), vy(*v));
                    d.formas.push(Forma::Poligono {
                        pts: vec![(xa, yb), (xb, yb), (xb, ya), (xa, ya)],
                        traco: Some([255, 255, 255, 255]),
                        esp: 1.0,
                        fundo: Some(f.cor(0)),
                    });
                }
            }
        }
        Tipo::Linhas | Tipo::Dispersao => {
            for (k, s) in f.series.iter().enumerate() {
                let pts: Vec<Ponto> =
                    s.x.iter()
                        .zip(&s.y)
                        .map(|(x, y)| (vx(*x), vy(*y)))
                        .collect();
                if f.tipo == Tipo::Linhas && pts.len() > 1 {
                    d.formas.push(Forma::Linha {
                        pts: pts.clone(),
                        cor: f.cor(k),
                        esp: 2.0,
                    });
                }
                let (r, alfa) = if f.tipo == Tipo::Linhas {
                    (3.0, 255)
                } else {
                    (4.0, 210)
                };
                let mut c = f.cor(k);
                c[3] = alfa;
                for p in pts {
                    d.formas.push(Forma::Elipse {
                        c: p,
                        rx: r,
                        ry: r,
                        traco: None,
                        esp: 0.0,
                        fundo: Some(c),
                    });
                }
            }
        }
        Tipo::Pizza => {}
    }
    // eixos
    d.formas.push(Forma::Linha {
        pts: vec![
            (esquerda, topo),
            (esquerda, base),
            (esquerda + largura, base),
        ],
        cor: [51, 51, 51, 255],
        esp: 1.0,
    });
    if !f.eixo_x.is_empty() {
        d.texto(
            (esquerda + largura / 2.0, f.a - 12.0),
            &f.eixo_x,
            13.0,
            "middle",
        );
    }
    if !f.eixo_y.is_empty() {
        d.formas.push(Forma::Texto {
            p: (16.0, topo + altura / 2.0),
            t: f.eixo_y.clone(),
            cor: [51, 51, 51, 255],
            tam: 13.0,
            ancora: "middle",
            vertical: true,
            negrito: false,
        });
    }
    d
}

fn pizza_desenho(f: &Fig, d: &mut Desenho, topo: f64, direita: f64) {
    let Some(s) = f.series.first() else { return };
    let total: f64 = s.y.iter().sum();
    let r = ((direita - 20.0) / 2.0)
        .min((f.a - topo - 20.0) / 2.0)
        .max(10.0);
    let c = (20.0 + (direita - 20.0) / 2.0, topo + (f.a - topo) / 2.0);
    let mut ang = -90.0f64;
    for (i, v) in s.y.iter().enumerate() {
        let fatia = v / total * 360.0;
        if fatia <= 0.0 {
            continue;
        }
        let passos = ((fatia / 2.0).ceil() as usize).max(2);
        let mut pts = vec![c];
        for k in 0..=passos {
            let t = (ang + fatia * k as f64 / passos as f64).to_radians();
            pts.push((c.0 + r * t.cos(), c.1 + r * t.sin()));
        }
        if fatia >= 359.999 {
            pts.remove(0);
        }
        d.formas.push(Forma::Poligono {
            pts,
            traco: Some([255, 255, 255, 255]),
            esp: 1.5,
            fundo: Some(f.cor(i)),
        });
        if fatia >= 18.0 {
            let meio = (ang + fatia / 2.0).to_radians();
            d.formas.push(Forma::Texto {
                p: (
                    c.0 + r * 0.65 * meio.cos(),
                    c.1 + r * 0.65 * meio.sin() + 4.0,
                ),
                t: format!("{}%", num(v / total * 100.0)),
                cor: [255, 255, 255, 255],
                tam: 12.0,
                ancora: "middle",
                vertical: false,
                negrito: true,
            });
        }
        ang += fatia;
    }
}

// ----- gráficos em texto -----------------------------------------------------------------

const OITAVOS: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];

fn barra(v: f64, max: f64, largura: usize) -> String {
    if max <= 0.0 || v <= 0.0 {
        return String::new();
    }
    let oitavos = (v / max * largura as f64 * 8.0).round() as usize;
    let mut s = "█".repeat(oitavos / 8);
    if !oitavos.is_multiple_of(8) {
        s.push(OITAVOS[oitavos % 8]);
    }
    s
}

fn texto_barras(rotulos: &[String], series: &[SerieG]) -> String {
    let max = series
        .iter()
        .flat_map(|s| s.y.iter().map(|v| v.abs()))
        .fold(0.0, f64::max);
    let lr = rotulos.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let varias = series.len() > 1;
    let ln = if varias {
        series
            .iter()
            .map(|s| s.nome.chars().count())
            .max()
            .unwrap_or(0)
    } else {
        0
    };
    let mut linhas = Vec::new();
    for (i, r) in rotulos.iter().enumerate() {
        for (k, s) in series.iter().enumerate() {
            let v = s.y.get(i).copied().unwrap_or(0.0);
            let rot = if k == 0 { r.as_str() } else { "" };
            let mut l = format!("{rot}{}", " ".repeat(lr - rot.chars().count()));
            if varias {
                l.push_str(&format!(
                    " {}{}",
                    s.nome,
                    " ".repeat(ln - s.nome.chars().count())
                ));
            }
            l.push_str(&format!(" │{} {}", barra(v.abs(), max, 40), num(v)));
            linhas.push(l);
        }
    }
    linhas.join("\n")
}

fn texto_xy(f: &Fig) -> String {
    let (w, h) = (50usize, 12usize);
    let todos: Vec<(f64, f64)> = f
        .series
        .iter()
        .flat_map(|s| s.x.iter().copied().zip(s.y.iter().copied()))
        .collect();
    if todos.is_empty() {
        return "(sem dados)".into();
    }
    let fold = |sel: fn(&(f64, f64)) -> f64| {
        todos
            .iter()
            .map(sel)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| {
                (a.min(v), b.max(v))
            })
    };
    let (xmin, xmax) = fold(|p| p.0);
    let (ymin, ymax) = fold(|p| p.1);
    let (y0, y1, _) = marcas(ymin, ymax, 4);
    let (x0, x1) = if xmax > xmin {
        (xmin, xmax)
    } else {
        (xmin - 1.0, xmax + 1.0)
    };
    let mut b = Braille::novo(w * 2, h * 4);
    let px = |x: f64| (x - x0) / (x1 - x0) * (w * 2 - 1) as f64;
    let py = |y: f64| (h * 4 - 1) as f64 - (y - y0) / (y1 - y0) * (h * 4 - 1) as f64;
    for s in &f.series {
        let pts: Vec<Ponto> =
            s.x.iter()
                .zip(&s.y)
                .map(|(x, y)| (px(*x), py(*y)))
                .collect();
        if f.tipo == Tipo::Linhas {
            b.caminho(&pts, false);
        } else {
            // um ponto braille só some; cada ponto vira um quadradinho 2 x 2
            for p in pts {
                for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                    b.marcar(p.0 + dx, p.1 + dy);
                }
            }
        }
    }
    let linhas = b.linhas();
    let rot = |v: f64| num(v);
    let rotulos = [
        (0, rot(y1)),
        (h / 2, rot((y0 + y1) / 2.0)),
        (h - 1, rot(y0)),
    ];
    let lr = rotulos
        .iter()
        .map(|r| r.1.chars().count())
        .max()
        .unwrap_or(0);
    let mut s = Vec::new();
    for (i, l) in linhas.iter().enumerate() {
        let r = rotulos
            .iter()
            .find(|r| r.0 == i)
            .map_or("", |r| r.1.as_str());
        let marca = if r.is_empty() { '│' } else { '┤' };
        s.push(
            format!("{}{r} {marca}{}", " ".repeat(lr - r.chars().count()), l)
                .trim_end()
                .to_string(),
        );
    }
    s.push(format!("{} └{}", " ".repeat(lr), "─".repeat(w)));
    let (a, b2) = (num(x0), num(x1));
    let espaco = (w + 1)
        .saturating_sub(a.chars().count() + b2.chars().count())
        .max(1);
    s.push(format!("{}  {a}{}{b2}", " ".repeat(lr), " ".repeat(espaco)));
    s.join("\n")
}

fn texto_pizza(f: &Fig) -> String {
    let Some(s) = f.series.first() else {
        return String::new();
    };
    let total: f64 = s.y.iter().sum();
    let lr = f
        .rotulos
        .iter()
        .map(|r| r.chars().count())
        .max()
        .unwrap_or(0);
    f.rotulos
        .iter()
        .zip(&s.y)
        .map(|(r, v)| {
            let p = v / total * 100.0;
            format!(
                "{r}{} │{} {}% ({})",
                " ".repeat(lr - r.chars().count()),
                barra(p, 100.0, 30),
                num(p),
                num(*v)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn figura_texto(f: &Fig) -> String {
    let mut partes = Vec::new();
    if !f.titulo.is_empty() {
        partes.push(f.titulo.clone());
    }
    if !f.eixo_y.is_empty() && matches!(f.tipo, Tipo::Linhas | Tipo::Dispersao) {
        partes.push(format!("↑ {}", f.eixo_y));
    }
    partes.push(match f.tipo {
        Tipo::Barras => texto_barras(&f.rotulos, &f.series),
        Tipo::Histograma => {
            let rot: Vec<String> = f
                .bordas
                .windows(2)
                .enumerate()
                .map(|(i, b)| {
                    let fecha = if i + 2 == f.bordas.len() { "]" } else { ")" };
                    format!("[{}, {}{fecha}", num(b[0]), num(b[1]))
                })
                .collect();
            texto_barras(&rot, &f.series)
        }
        Tipo::Pizza => texto_pizza(f),
        Tipo::Linhas | Tipo::Dispersao => texto_xy(f),
    });
    if !f.eixo_x.is_empty() && matches!(f.tipo, Tipo::Linhas | Tipo::Dispersao | Tipo::Histograma) {
        partes.push(format!("→ {}", f.eixo_x));
    }
    if f.mostra_legenda() && matches!(f.tipo, Tipo::Linhas | Tipo::Dispersao) {
        partes.push(format!(
            "séries: {}",
            f.series
                .iter()
                .map(|s| s.nome.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    partes.join("\n")
}

// ----- valores do Gandr: figura ------------------------------------------------------------

#[derive(Debug)]
pub struct FiguraV(RefCell<Fig>);

impl ValorNativo for FiguraV {
    fn receptor(&self) -> u8 {
        Receptor::Figura as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "figura"
    }
    fn exibir(&self) -> String {
        let f = self.0.borrow();
        let titulo = if f.titulo.is_empty() {
            String::new()
        } else {
            format!(" \"{}\"", f.titulo)
        };
        format!("<gráfico de {}{titulo}>", f.nome_tipo())
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        Some(figura_desenho(&self.0.borrow()).vista())
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

fn valor_fig(f: Fig) -> Valor {
    Valor::nativo(FiguraV(RefCell::new(f)))
}

fn numeros(v: Option<&Valor>, o_que: &str) -> Resultado<Vec<f64>> {
    let v = v.ok_or_else(|| erro_grafico(format!("faltam {o_que}")))?;
    let vals = valores_de(v).ok_or_else(|| {
        erro_grafico(format!(
            "{o_que} precisam ser um vetor de números, mas recebeu {}",
            v.nome_tipo()
        ))
    })?;
    vals.iter()
        .enumerate()
        .map(|(i, x)| match x.como_real() {
            Some(r) if r.is_finite() => Ok(r),
            _ => Err(erro_grafico(format!(
                "{o_que}: a posição {i} tem {}, que não é um número",
                x.exibir_literal(&[])
            ))),
        })
        .collect()
}

fn mesmo_tamanho(a: usize, b: usize, o_que: &str) -> Resultado<()> {
    if a != b {
        return Err(
            erro_grafico(format!("{o_que} têm tamanhos diferentes: {a} e {b}"))
                .sugerindo("dê um valor para cada rótulo (ou um y para cada x)"),
        );
    }
    Ok(())
}

/// Rótulos e valores de barras e pizza: dois vetores ou um dicionário.
fn rotulos_valores(a: &[Valor]) -> Resultado<(Vec<String>, Vec<f64>)> {
    let nome = |v: &Valor| match v {
        Valor::Texto(t) => t.to_string(),
        v => v.exibir(&[]),
    };
    match (a.first(), arg(a, 1)) {
        (Some(Valor::Dicionario(d)), None) => {
            let d = d.borrow();
            let rot = d.entradas.iter().map(|(k, _)| nome(k)).collect();
            let vals = Valor::vetor(d.entradas.iter().map(|(_, v)| v.clone()).collect());
            Ok((rot, numeros(Some(&vals), "os valores")?))
        }
        (Some(r), Some(_)) => {
            let rot: Vec<String> = valores_de(r)
                .ok_or_else(|| erro_grafico("os rótulos precisam ser um vetor"))?
                .iter()
                .map(nome)
                .collect();
            let vals = numeros(arg(a, 1), "os valores")?;
            mesmo_tamanho(rot.len(), vals.len(), "os rótulos e os valores")?;
            Ok((rot, vals))
        }
        _ => Err(erro_grafico("o gráfico precisa dos rótulos e dos valores")
            .sugerindo("use dois vetores, ou um dicionário rótulo: valor")),
    }
}

fn histograma(vals: &[f64], faixas: usize) -> (Vec<f64>, Vec<f64>) {
    let (min, max) = vals
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| {
            (a.min(v), b.max(v))
        });
    let (min, max) = if vals.is_empty() {
        (0.0, 1.0)
    } else if max > min {
        (min, max)
    } else {
        (min - 0.5, max + 0.5)
    };
    let passo = (max - min) / faixas as f64;
    let bordas: Vec<f64> = (0..=faixas).map(|i| min + passo * i as f64).collect();
    let mut cont = vec![0.0; faixas];
    for &v in vals {
        let i = (((v - min) / passo) as usize).min(faixas - 1);
        cont[i] += 1.0;
    }
    (bordas, cont)
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "grafico.Tartaruga" => |_, a| {
            let l = tamanho(a, 0, 400.0, "a largura")?;
            let h = tamanho(a, 1, 400.0, "a altura")?;
            Ok(Valor::nativo(TartarugaV(RefCell::new(Tart::nova(l, h)))))
        },
        "grafico.Tela" => |_, a| {
            let l = tamanho(a, 0, 400.0, "a largura")?;
            let h = tamanho(a, 1, 300.0, "a altura")?;
            let fundo = cor_arg(a, 2, [255, 255, 255, 255])?;
            Ok(Valor::nativo(TelaV(RefCell::new(Desenho::novo(
                l,
                h,
                Some(fundo),
            )))))
        },
        "grafico.barras" => |_, a| {
            let (rot, vals) = rotulos_valores(a)?;
            let mut f = Fig::nova(Tipo::Barras);
            f.series.push(SerieG {
                nome: "valores".into(),
                x: (0..vals.len()).map(|i| i as f64).collect(),
                y: vals,
            });
            f.rotulos = rot;
            Ok(valor_fig(f))
        },
        "grafico.pizza" => |_, a| {
            let (rot, vals) = rotulos_valores(a)?;
            if vals.iter().any(|v| *v < 0.0) || vals.iter().sum::<f64>() <= 0.0 {
                return Err(erro_grafico(
                    "as fatias da pizza precisam de valores positivos (e a soma maior que zero)",
                ));
            }
            let mut f = Fig::nova(Tipo::Pizza);
            f.series.push(SerieG {
                nome: "valores".into(),
                x: Vec::new(),
                y: vals,
            });
            f.rotulos = rot;
            Ok(valor_fig(f))
        },
        "grafico.linhas" => |_, a| {
            let (x, y) = match arg(a, 1) {
                Some(_) => (
                    numeros(arg(a, 0), "os valores de x")?,
                    numeros(arg(a, 1), "os valores de y")?,
                ),
                None => {
                    let y = numeros(arg(a, 0), "os valores")?;
                    ((0..y.len()).map(|i| i as f64).collect(), y)
                }
            };
            mesmo_tamanho(x.len(), y.len(), "x e y")?;
            let mut f = Fig::nova(Tipo::Linhas);
            f.series.push(SerieG {
                nome: "y".into(),
                x,
                y,
            });
            Ok(valor_fig(f))
        },
        "grafico.dispersao" => |_, a| {
            let x = numeros(arg(a, 0), "os valores de x")?;
            let y = numeros(arg(a, 1), "os valores de y")?;
            mesmo_tamanho(x.len(), y.len(), "x e y")?;
            let mut f = Fig::nova(Tipo::Dispersao);
            f.series.push(SerieG {
                nome: "y".into(),
                x,
                y,
            });
            Ok(valor_fig(f))
        },
        "grafico.histograma" => |_, a| {
            let vals = numeros(arg(a, 0), "os valores")?;
            if vals.is_empty() {
                return Err(erro_grafico("o histograma precisa de pelo menos um valor"));
            }
            let faixas = arg(a, 1)
                .map(|_| crate::int(a, 1))
                .transpose()?
                .unwrap_or(10);
            if !(1..=1000).contains(&faixas) {
                return Err(erro_grafico(format!(
                    "o número de faixas precisa ficar entre 1 e 1000 (recebeu {faixas})"
                )));
            }
            let (bordas, cont) = histograma(&vals, faixas as usize);
            let mut f = Fig::nova(Tipo::Histograma);
            f.series.push(SerieG {
                nome: "contagem".into(),
                x: Vec::new(),
                y: cont,
            });
            f.bordas = bordas;
            Ok(valor_fig(f))
        },
        _ => return None,
    })
}

fn com_fig<R>(a: &[Valor], f: impl FnOnce(&mut Fig) -> Resultado<R>) -> Resultado<R> {
    com::<FiguraV, _>(a, 0, "grafico", |g| f(&mut g.0.borrow_mut()))
}

/// Muda a figura e devolve ela mesma (para encadear).
fn encadear(a: &[Valor], f: impl FnOnce(&mut Fig) -> Resultado<()>) -> Resultado<Valor> {
    com_fig(a, f)?;
    Ok(a[0].clone())
}

fn metodo_figura(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "titulo" => |_, a| {
            let t = texto(a, 1)?;
            encadear(a, |f| {
                f.titulo = t.to_string();
                Ok(())
            })
        },
        "eixos" => |_, a| {
            let x = texto(a, 1)?;
            let y = arg(a, 2).map(|_| texto(a, 2)).transpose()?;
            encadear(a, |f| {
                f.eixo_x = x.to_string();
                if let Some(y) = y {
                    f.eixo_y = y.to_string();
                }
                Ok(())
            })
        },
        "legenda" => |_, a| {
            let v = arg(a, 1).cloned();
            encadear(a, |f| {
                match v {
                    None => f.legenda = Some(true),
                    Some(Valor::Logico(b)) => f.legenda = Some(b),
                    Some(v) => {
                        let nomes = valores_de(&v).ok_or_else(|| {
                            erro_grafico(
                                "legenda recebe um lógico ou um vetor com os nomes das séries",
                            )
                        })?;
                        for (s, n) in f.series.iter_mut().zip(nomes) {
                            s.nome = match n {
                                Valor::Texto(t) => t.to_string(),
                                n => n.exibir(&[]),
                            };
                        }
                        f.legenda = Some(true);
                    }
                }
                Ok(())
            })
        },
        "serie" => |_, a| {
            let nome = texto(a, 1)?.to_string();
            let (va, vb) = (arg(a, 2).cloned(), arg(a, 3).cloned());
            encadear(a, |f| {
                let s = match f.tipo {
                    Tipo::Barras => {
                        let y = numeros(va.as_ref(), "os valores")?;
                        mesmo_tamanho(f.rotulos.len(), y.len(), "os rótulos e os valores")?;
                        SerieG {
                            nome,
                            x: (0..y.len()).map(|i| i as f64).collect(),
                            y,
                        }
                    }
                    Tipo::Linhas | Tipo::Dispersao => {
                        let (x, y) = match &vb {
                            Some(_) => (
                                numeros(va.as_ref(), "os valores de x")?,
                                numeros(vb.as_ref(), "os valores de y")?,
                            ),
                            None if f.tipo == Tipo::Linhas => {
                                let y = numeros(va.as_ref(), "os valores")?;
                                let x = f
                                    .series
                                    .first()
                                    .filter(|s| s.x.len() == y.len())
                                    .map(|s| s.x.clone())
                                    .unwrap_or_else(|| (0..y.len()).map(|i| i as f64).collect());
                                (x, y)
                            }
                            None => {
                                return Err(erro_grafico(
                                    "a série da dispersão precisa de x e de y",
                                ))
                            }
                        };
                        mesmo_tamanho(x.len(), y.len(), "x e y")?;
                        SerieG { nome, x, y }
                    }
                    Tipo::Pizza | Tipo::Histograma => {
                        return Err(erro_grafico(format!(
                            "o gráfico de {} tem uma série só",
                            f.nome_tipo()
                        )))
                    }
                };
                // a primeira série ainda tem o nome provisório
                if f.series.len() == 1 && matches!(f.series[0].nome.as_str(), "y" | "valores") {
                    f.series[0].nome = "série 1".into();
                }
                f.series.push(s);
                Ok(())
            })
        },
        "cores" => |_, a| {
            let v = a.get(1).cloned().unwrap_or(Valor::Nulo);
            encadear(a, |f| {
                let lista =
                    valores_de(&v).ok_or_else(|| erro_grafico("cores recebe um vetor de cores"))?;
                f.cores = lista.iter().map(cor_de).collect::<Resultado<_>>()?;
                Ok(())
            })
        },
        "tamanho" => |_, a| {
            let l = tamanho(a, 1, 640.0, "a largura")?;
            let h = tamanho(a, 2, 400.0, "a altura")?;
            encadear(a, |f| {
                f.l = l;
                f.a = h;
                Ok(())
            })
        },
        "paraSvg" => |_, a| com_fig(a, |f| Ok(v_texto(figura_desenho(f).svg()))),
        "paraTexto" => |_, a| com_fig(a, |f| Ok(v_texto(figura_texto(f)))),
        "paraImagem" => {
            |_, a| com_fig(a, |f| figura_desenho(f).imagem()).map(imagens::valor_imagem)
        }
        "salvar" => |vm, a| {
            let c = texto(a, 1)?;
            let d = com_fig(a, |f| Ok(figura_desenho(f)))?;
            salvar(vm, &c, || d.svg(), || d.imagem())
        },
        "mostrar" => |vm, a| {
            let f = com_fig(a, |f| Ok(f.clone()))?;
            mostrar(vm, figura_desenho(&f).svg(), || figura_texto(&f))
        },
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    match rec {
        Receptor::Tartaruga => metodo_tartaruga(nome),
        Receptor::Tela => metodo_tela(nome),
        Receptor::Figura => metodo_figura(nome),
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn marcas_redondas() {
        assert_eq!(marcas(0.0, 12.0, 5), (0.0, 15.0, 5.0));
        assert_eq!(marcas(0.3, 9.7, 5), (0.0, 10.0, 2.0));
        assert_eq!(rotulo_marca(0.5, 0.25), "0.50");
    }

    #[test]
    fn tartaruga_faz_um_quadrado() {
        let mut t = Tart::nova(100.0, 100.0);
        for _ in 0..4 {
            t.frente(20.0);
            t.ang = (t.ang + 90.0).rem_euclid(360.0);
        }
        assert_eq!((t.x, t.y), (0.0, 0.0));
        match &t.des.formas[..] {
            [Forma::Linha { pts, .. }] => assert_eq!(pts.len(), 5),
            f => panic!("esperava uma linha só: {f:?}"),
        }
        assert!(t
            .des
            .svg()
            .contains("polyline points=\"50,50 70,50 70,30 50,30 50,50\""));
    }

    #[test]
    fn histograma_conta() {
        let (b, c) = histograma(&[1.0, 2.0, 2.0, 3.0, 4.0], 3);
        assert_eq!(b.len(), 4);
        assert_eq!(c, vec![1.0, 2.0, 2.0]);
    }

    #[test]
    fn braille_de_um_traco() {
        let mut b = Braille::novo(4, 4);
        b.linha((0.0, 0.0), (3.0, 0.0));
        assert_eq!(b.linhas(), vec!["⠉⠉".to_string()]);
    }
}
