//! Onde cada vértice de um grafo fica.
//!
//! Os vértices ocupam lugares de uma malha (linhas, com meia coluna de passo
//! para formar triângulos), como num grafo desenhado à mão no quadro. O lugar
//! de cada um sai de uma busca local que paga por cruzamento, por aresta em
//! cima de vértice e por aresta comprida. Não há sorteio, e o plano de um
//! grafo parte do plano do mesmo grafo sem o último vértice: a cada passo do
//! programa o desenho é o mesmo, e um vértice novo quase não mexe nos outros.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use super::super::disposicao::{camadas, circulo};

/// Vértices que a busca na malha aguenta; acima disso, o círculo.
const NA_MALHA: usize = 48;
/// Planos guardados: os passos seguidos de um programa repetem o grafo.
const GUARDADOS: usize = 400;

type Lugar = (i32, i32);
pub(super) type Ponto = (f64, f64);

/// O tamanho de um vértice: meia largura e meia altura.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Forma {
    pub rx: f64,
    pub ry: f64,
    pub redondo: bool,
}

/// As medidas da malha, em pixels.
#[derive(Clone, Copy)]
struct Malha {
    forma: Forma,
    /// Distância entre dois vértices vizinhos na linha e entre as linhas.
    coluna: f64,
    linha: f64,
    /// As arestas andam da esquerda para a direita (grafo dirigido sem ciclo).
    anda: bool,
}

impl Malha {
    fn ponto(&self, l: Lugar) -> Ponto {
        (l.0 as f64 * self.coluna / 2.0, l.1 as f64 * self.linha)
    }
}

#[derive(PartialEq, Eq, Hash, Clone)]
struct Chave {
    n: usize,
    ligacoes: Vec<(usize, usize)>,
    medidas: [i64; 4],
    anda: bool,
}

thread_local! {
    static PLANOS: RefCell<HashMap<Chave, Vec<Lugar>>> = RefCell::new(HashMap::new());
    static CIRCULOS: RefCell<HashMap<Chave, bool>> = RefCell::new(HashMap::new());
}

/// O centro de cada um dos `n` vértices, com o canto do desenho em (0, 0).
/// `folga` é o espaço a mais entre vizinhos (o que os pesos pedem).
pub(super) fn dispor(
    n: usize,
    ligacoes: &[(usize, usize)],
    dirigido: bool,
    forma: Forma,
    folga: f64,
) -> Vec<Ponto> {
    let mut pares: Vec<(usize, usize)> = ligacoes
        .iter()
        .filter(|(a, b)| a != b)
        .map(|&(a, b)| {
            if dirigido {
                (a, b)
            } else {
                (a.min(b), a.max(b))
            }
        })
        .collect();
    pares.sort_unstable();
    pares.dedup();
    let anda = dirigido && !pares.is_empty() && camadas(n, &pares).is_some();
    if let Some(k) = dois_lados(n, &pares).filter(|_| dirigido) {
        let altura = (n - k).max(k);
        return (0..n)
            .map(|v| {
                let (lado, i, quantos) = if v < k { (0, v, k) } else { (1, v - k, n - k) };
                let desce = (altura - quantos) as f64 / 2.0 + i as f64;
                (
                    forma.rx + lado as f64 * (2.0 * forma.rx + 110.0 + folga),
                    forma.ry + desce * (2.0 * forma.ry + 22.0),
                )
            })
            .collect();
    }
    let malha = Malha {
        forma,
        coluna: 2.0 * forma.rx + 46.0 + folga,
        linha: 2.0 * forma.ry + 46.0,
        anda,
    };
    let em_circulo = || {
        let passo = 2.0 * forma.rx.max(forma.ry) + 30.0 + folga / 2.0;
        let r = (passo / 2.0 / (std::f64::consts::PI / n.max(2) as f64).sin()).max(58.0);
        circulo(n, 0.0, 0.0, r)
    };
    let mut pontos = if n > NA_MALHA || pares.len() > 4 * n {
        em_circulo()
    } else {
        let chave = Chave {
            n,
            ligacoes: pares.clone(),
            medidas: [
                forma.rx as i64,
                forma.ry as i64,
                malha.coluna as i64,
                i64::from(forma.redondo),
            ],
            anda,
        };
        let lugares = plano(&chave, &malha);
        let mut na_malha: Vec<Ponto> = lugares.iter().map(|&l| malha.ponto(l)).collect();
        let confuso = confusao(&na_malha, &pares, forma);
        if anda && confuso >= POR_CIMA {
            // andar só para a direita apertou demais: sem essa regra cabe melhor?
            let livre = Malha {
                anda: false,
                ..malha
            };
            let chave = Chave {
                anda: false,
                ..chave.clone()
            };
            let outra = plano(&chave, &livre);
            let outra: Vec<Ponto> = outra.iter().map(|&l| malha.ponto(l)).collect();
            if confusao(&outra, &pares, forma) < confuso {
                na_malha = outra;
            }
        }
        // muitas arestas: num círculo nenhuma passa por cima de um vértice
        let denso = !anda && n >= 5 && pares.len() * 2 >= n * 4;
        let circular = denso && {
            let guardado = CIRCULOS.with(|c| c.borrow().get(&chave).copied());
            guardado.unwrap_or_else(|| {
                let x = confusao(&em_circulo(), &pares, forma) + 3.0
                    < confusao(&na_malha, &pares, forma);
                CIRCULOS.with(|c| {
                    let mut c = c.borrow_mut();
                    if c.len() > GUARDADOS {
                        c.clear();
                    }
                    c.insert(chave, x)
                });
                x
            })
        };
        if circular {
            em_circulo()
        } else {
            na_malha
        }
    };
    let x0 = pontos.iter().map(|p| p.0).fold(f64::INFINITY, f64::min) - forma.rx;
    let y0 = pontos.iter().map(|p| p.1).fold(f64::INFINITY, f64::min) - forma.ry;
    for p in &mut pontos {
        *p = (p.0 - x0, p.1 - y0);
    }
    pontos
}

/// Os primeiros `k` vértices só têm ligações que saem, e para os outros: de um
/// lado quem escolhe, do outro o que cada um pode ter. Com menos de duas saídas
/// de alguém, é uma árvore ou um caminho qualquer.
fn dois_lados(n: usize, pares: &[(usize, usize)]) -> Option<usize> {
    let k = pares.iter().map(|p| p.0).max()? + 1;
    let primeiro = pares.iter().map(|p| p.1).min()?;
    let todos = (0..k).all(|v| pares.iter().any(|p| p.0 == v));
    (primeiro >= k && k >= 2 && n - k >= 2 && todos && pares.len() > n - k).then_some(k)
}

/// O preço de uma aresta por cima de um vértice que não é dela.
const POR_CIMA: f64 = 12.0;

/// Quanto um desenho confunde: arestas por cima de vértices e cruzamentos.
fn confusao(p: &[Ponto], pares: &[(usize, usize)], forma: Forma) -> f64 {
    let mut c = 0.0;
    for (i, &(a, b)) in pares.iter().enumerate() {
        for v in (0..p.len()).filter(|v| *v != a && *v != b) {
            if encosta(p[a], p[b], p[v], forma, 5.0) {
                c += POR_CIMA;
            }
        }
        for &(x, y) in &pares[i + 1..] {
            if a != x && a != y && b != x && b != y && cruzam(p[a], p[b], p[x], p[y]) {
                c += 1.0;
            }
        }
    }
    c
}

fn plano(chave: &Chave, malha: &Malha) -> Vec<Lugar> {
    if let Some(p) = PLANOS.with(|p| p.borrow().get(chave).cloned()) {
        return p;
    }
    let n = chave.n;
    let lugares = if n == 1 {
        vec![(0, 0)]
    } else {
        // o grafo sem o último vértice, já no lugar
        let antes = Chave {
            n: n - 1,
            ligacoes: chave
                .ligacoes
                .iter()
                .copied()
                .filter(|(a, b)| *a < n - 1 && *b < n - 1)
                .collect(),
            ..chave.clone()
        };
        let mut lugares = plano(&antes, malha);
        let mut b = Busca::nova(malha, &chave.ligacoes, n);
        lugares.push(b.lugar_do_novo(&lugares));
        b.melhorar(&mut lugares);
        lugares
    };
    PLANOS.with(|p| {
        let mut p = p.borrow_mut();
        if p.len() > GUARDADOS {
            p.clear();
        }
        p.insert(chave.clone(), lugares.clone());
    });
    lugares
}

struct Busca<'a> {
    m: &'a Malha,
    pares: &'a [(usize, usize)],
    /// As arestas de cada vértice, pela posição em `pares`.
    de: Vec<Vec<usize>>,
    /// Uma aresta entre vizinhos tem esta distância.
    curta: f64,
}

const VIZINHOS: [Lugar; 6] = [(2, 0), (-2, 0), (1, 1), (-1, 1), (1, -1), (-1, -1)];

impl<'a> Busca<'a> {
    fn nova(m: &'a Malha, pares: &'a [(usize, usize)], n: usize) -> Busca<'a> {
        let mut de = vec![Vec::new(); n];
        for (i, &(a, b)) in pares.iter().enumerate() {
            de[a].push(i);
            de[b].push(i);
        }
        let curta = m.coluna.min(m.linha);
        Busca {
            m,
            pares,
            de,
            curta,
        }
    }

    fn livre(&self, ls: &[Lugar], v: usize, l: Lugar) -> bool {
        ls.iter()
            .enumerate()
            .all(|(i, &(x, y))| i == v || y != l.1 || (x - l.0).abs() >= 2)
    }

    /// O preço de `v` ficar em `l`, com os outros onde estão. Para com
    /// `f64::INFINITY` assim que passa de `teto`.
    fn preco(&self, ls: &[Lugar], v: usize, l: Lugar, teto: f64) -> f64 {
        let m = self.m;
        let em = |i: usize| m.ponto(if i == v { l } else { ls[i] });
        let p = em(v);
        let n = ls.len();
        // perto do meio, mais espalhado na largura do que na altura
        let (mut cx, mut cy) = (0.0, 0.0);
        for (i, &x) in ls.iter().enumerate() {
            if i != v {
                let q = m.ponto(x);
                cx += q.0;
                cy += q.1;
            }
        }
        let outros = (n - 1).max(1) as f64;
        let (dx, dy) = (
            (p.0 - cx / outros) / m.coluna,
            (p.1 - cy / outros) / m.linha,
        );
        let mut c = 0.035 * dx * dx + 0.09 * dy * dy;
        for &e in &self.de[v] {
            let (a, b) = self.pares[e];
            let (pa, pb) = (em(a), em(b));
            let d = ((pa.0 - pb.0).powi(2) + (pa.1 - pb.1).powi(2)).sqrt() / self.curta;
            c += 0.4 * d + 1.4 * (d - 1.15).max(0.0).powi(2).min(9.0);
            if m.anda {
                let passo = (if b == v { l } else { ls[b] }).0 - (if a == v { l } else { ls[a] }).0;
                c += match passo {
                    x if x <= 0 => 14.0 - x as f64,
                    1 => 2.5,
                    _ => 0.0,
                };
            }
            if c > teto {
                return f64::INFINITY;
            }
            for i in (0..n).filter(|i| *i != a && *i != b) {
                if encosta(pa, pb, em(i), m.forma, 7.0) {
                    c += 30.0;
                }
            }
            for (k, &(x, y)) in self.pares.iter().enumerate() {
                if k == e || x >= n || y >= n {
                    continue;
                }
                let comum = [a, b].iter().find(|i| **i == x || **i == y).copied();
                match comum {
                    // duas arestas do mesmo vértice quase uma em cima da outra
                    Some(i) => {
                        let (oa, ox) = (if i == a { b } else { a }, if i == x { y } else { x });
                        if oa != ox && angulo_estreito(em(i), em(oa), em(ox)) {
                            c += 3.0;
                        }
                    }
                    None => {
                        if cruzam(pa, pb, em(x), em(y)) {
                            c += 7.0;
                        }
                    }
                }
            }
            if c > teto {
                return f64::INFINITY;
            }
        }
        // as arestas dos outros não passam por cima dele
        for &(a, b) in self.pares {
            if a != v && b != v && a < n && b < n && encosta(em(a), em(b), p, m.forma, 7.0) {
                c += 30.0;
            }
        }
        c
    }

    /// Os lugares a experimentar para `v`: em volta dos vizinhos e na beirada
    /// do que já está posto.
    fn candidatos(&self, ls: &[Lugar], v: usize) -> Vec<Lugar> {
        let mut r: Vec<Lugar> = Vec::new();
        let mut vistos: HashSet<Lugar> = HashSet::new();
        let mut por = |l: Lugar| {
            if vistos.insert(l) {
                r.push(l);
            }
        };
        for &e in &self.de[v] {
            let (a, b) = self.pares[e];
            let o = if a == v { b } else { a };
            if let Some(&(x, y)) = ls.get(o).filter(|_| o != v) {
                for dy in -2i32..=2 {
                    for dx in -4..=4 {
                        por((x + dx, y + dy));
                    }
                }
            }
        }
        let postos: Vec<Lugar> = ls
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != v)
            .map(|(_, l)| *l)
            .collect();
        for (x, y) in postos {
            for (dx, dy) in VIZINHOS {
                por((x + dx, y + dy));
            }
            if self.de[v].is_empty() {
                por((x + 4, y));
            }
        }
        r
    }

    fn lugar_do_novo(&mut self, ls: &[Lugar]) -> Lugar {
        let v = ls.len();
        let mut com: Vec<Lugar> = ls.to_vec();
        com.push((0, 0));
        // só as arestas para quem já está posto contam
        let mut melhor = (f64::INFINITY, (0, 0));
        for l in self.candidatos(&com, v) {
            if !self.livre(&com, v, l) {
                continue;
            }
            let c = self.preco(&com, v, l, melhor.0);
            // no empate, à direita e na mesma linha: a ordem de leitura
            if c + 1e-6 < melhor.0 {
                melhor = (c, l);
            }
        }
        melhor.1
    }

    /// Muda um vértice por vez (ou troca dois) enquanto o desenho melhora de
    /// verdade; uma melhora pequena não vale tirar ninguém do lugar.
    fn melhorar(&mut self, ls: &mut [Lugar]) {
        const VALE: f64 = 0.35;
        let n = ls.len();
        for vez in 0..8 {
            let mut mudou = false;
            for v in 0..n {
                let agora = self.preco(ls, v, ls[v], f64::INFINITY);
                let mut melhor = (agora - VALE, ls[v]);
                for l in self.candidatos(ls, v) {
                    if l != ls[v] && self.livre(ls, v, l) {
                        let c = self.preco(ls, v, l, melhor.0);
                        if c + 1e-6 < melhor.0 {
                            melhor = (c, l);
                        }
                    }
                }
                if melhor.1 != ls[v] {
                    ls[v] = melhor.1;
                    mudou = true;
                    continue;
                }
                // presa: talvez trocar de lugar com outra resolva
                if agora < 6.0 || vez > 1 {
                    continue;
                }
                for o in (0..n).filter(|o| *o != v) {
                    let antes = agora + self.preco(ls, o, ls[o], f64::INFINITY);
                    ls.swap(v, o);
                    let depois = self.preco(ls, v, ls[v], antes);
                    let depois = depois + self.preco(ls, o, ls[o], antes);
                    if depois + 2.0 * VALE < antes {
                        mudou = true;
                        break;
                    }
                    ls.swap(v, o);
                }
            }
            if !mudou && !self.mudar_dois(ls) {
                break;
            }
        }
    }

    /// Num grafo pequeno, muda dois vizinhos de uma vez: é o que falta para um
    /// ciclo de quatro sair do triângulo e virar um quadrado.
    fn mudar_dois(&self, ls: &mut [Lugar]) -> bool {
        const PASSOS: [Lugar; 13] = [
            (0, 0),
            (2, 0),
            (-2, 0),
            (1, 1),
            (-1, 1),
            (1, -1),
            (-1, -1),
            (0, 1),
            (0, -1),
            (2, 1),
            (-2, 1),
            (2, -1),
            (-2, -1),
        ];
        let n = ls.len();
        if n > 14 {
            return false;
        }
        for v in 0..n {
            for o in v + 1..n {
                // o preço de um só depende do outro se há uma ligação por perto
                let perto = self.de[v].iter().any(|&e| {
                    let (a, b) = self.pares[e];
                    let w = if a == v { b } else { a };
                    w == o || self.pares.iter().any(|&p| p == (w, o) || p == (o, w))
                });
                if !perto {
                    continue;
                }
                let antes = self.preco(ls, v, ls[v], f64::INFINITY)
                    + self.preco(ls, o, ls[o], f64::INFINITY);
                let (lv, lo) = (ls[v], ls[o]);
                let mut melhor = (antes - 0.7, lv, lo);
                for a in PASSOS {
                    for b in PASSOS {
                        let (nv, no) = ((lv.0 + a.0, lv.1 + a.1), (lo.0 + b.0, lo.1 + b.1));
                        ls[v] = nv;
                        ls[o] = no;
                        if !self.livre(ls, v, nv) || !self.livre(ls, o, no) {
                            continue;
                        }
                        let c = self.preco(ls, v, nv, melhor.0);
                        if c < melhor.0 {
                            let c = c + self.preco(ls, o, no, melhor.0 - c);
                            if c + 1e-6 < melhor.0 {
                                melhor = (c, nv, no);
                            }
                        }
                    }
                }
                (ls[v], ls[o]) = (melhor.1, melhor.2);
                if (ls[v], ls[o]) != (lv, lo) {
                    return true;
                }
            }
        }
        false
    }
}

fn lado(a: Ponto, b: Ponto, c: Ponto) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// Os trechos `ab` e `cd` se cruzam?
pub(super) fn cruzam(a: Ponto, b: Ponto, c: Ponto, d: Ponto) -> bool {
    lado(a, b, c) * lado(a, b, d) < 0.0 && lado(c, d, a) * lado(c, d, b) < 0.0
}

/// A menor distância do ponto `p` ao trecho `ab`.
pub(super) fn distancia(a: Ponto, b: Ponto, p: Ponto) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let q = dx * dx + dy * dy;
    let t = if q > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / q).clamp(0.0, 1.0)
    } else {
        0.0
    };
    ((a.0 + t * dx - p.0).powi(2) + (a.1 + t * dy - p.1).powi(2)).sqrt()
}

/// O trecho `ab` passa pelo retângulo de centro `c` e meias medidas `rx`, `ry`?
pub(super) fn corta(a: Ponto, b: Ponto, c: Ponto, rx: f64, ry: f64) -> bool {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (de, para, meio, r) in [(a.0, b.0, c.0, rx), (a.1, b.1, c.1, ry)] {
        let d = para - de;
        let (e, s) = (meio - r - de, meio + r - de);
        if d.abs() < 1e-9 {
            if e > 0.0 || s < 0.0 {
                return false;
            }
            continue;
        }
        let (e, s) = (e / d, s / d);
        t0 = t0.max(e.min(s));
        t1 = t1.min(e.max(s));
    }
    t0 <= t1
}

/// O trecho `ab` encosta no vértice em `c`, com `folga` em volta dele?
pub(super) fn encosta(a: Ponto, b: Ponto, c: Ponto, f: Forma, folga: f64) -> bool {
    if f.redondo {
        distancia(a, b, c) < f.rx + folga
    } else {
        corta(a, b, c, f.rx + folga, f.ry + folga)
    }
}

/// O ângulo em `o` entre `oa` e `ob` é tão fechado que as linhas se confundem?
fn angulo_estreito(o: Ponto, a: Ponto, b: Ponto) -> bool {
    let (u, v) = ((a.0 - o.0, a.1 - o.1), (b.0 - o.0, b.1 - o.1));
    let mod_u = (u.0 * u.0 + u.1 * u.1).sqrt();
    let mod_v = (v.0 * v.0 + v.1 * v.1).sqrt();
    (u.0 * v.0 + u.1 * v.1) / (mod_u * mod_v).max(1e-9) > 0.94
}

#[cfg(test)]
mod testes {
    use super::super::super::{Aresta, Corpo, Desenho, Elemento, Usado};
    use super::super::{montar, Cena, Peca, TipoCaixa};
    use super::*;

    fn cena(n: usize, ligacoes: &[(usize, usize)], dirigido: bool, nome: &str, peso: bool) -> Cena {
        montar(&Desenho {
            forma: "grafo",
            titulo: String::new(),
            id: None,
            inferida: false,
            corpo: Corpo::Grafo {
                vertices: (0..n)
                    .map(|i| Elemento::novo(format!("{nome}{i}")))
                    .collect(),
                arestas: ligacoes
                    .iter()
                    .enumerate()
                    .map(|(i, &(de, para))| Aresta {
                        de,
                        para,
                        peso: peso.then(|| (i * 7 % 40).to_string()),
                        pontas: Default::default(),
                        marcas: Vec::new(),
                        dupla: false,
                        uso: Usado::Nao,
                    })
                    .collect(),
                dirigido,
            },
            legenda: Vec::new(),
            porque: String::new(),
            campos: Vec::new(),
            pintura: Default::default(),
        })
    }

    /// Os centros e as meias medidas dos vértices.
    fn vertices(c: &Cena) -> Vec<(Ponto, Forma)> {
        c.pecas
            .iter()
            .filter_map(|p| match p {
                Peca::Circulo { cx, cy, r, .. } => Some((
                    (*cx, *cy),
                    Forma {
                        rx: *r,
                        ry: *r,
                        redondo: true,
                    },
                )),
                Peca::Caixa {
                    x,
                    y,
                    largura,
                    altura,
                    tipo: TipoCaixa::Valor,
                    ..
                } => Some((
                    (x + largura / 2.0, y + altura / 2.0),
                    Forma {
                        rx: largura / 2.0,
                        ry: altura / 2.0,
                        redondo: false,
                    },
                )),
                _ => None,
            })
            .collect()
    }

    /// Nada em cima de nada: vértices, arestas por dentro de vértice e pesos.
    fn conferir(qual: &str, n: usize, ligacoes: &[(usize, usize)], dirigido: bool) {
        for (nome, peso) in [("", true), ("Cidade ", false)] {
            let c = cena(n, ligacoes, dirigido, nome, peso);
            let vs = vertices(&c);
            assert_eq!(vs.len(), n, "{qual}");
            for (i, (a, f)) in vs.iter().enumerate() {
                for (b, _) in &vs[i + 1..] {
                    let longe = (a.0 - b.0).abs() >= 2.0 * f.rx + 6.0
                        || (a.1 - b.1).abs() >= 2.0 * f.ry + 6.0
                        || f.redondo
                            && ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
                                >= 2.0 * f.rx + 6.0;
                    assert!(longe, "{qual}: vértices em cima um do outro, {a:?} e {b:?}");
                }
            }
            let linhas = c.pecas.iter().filter_map(|p| match p {
                Peca::Linha { pontos, .. } => Some(pontos),
                _ => None,
            });
            for ((de, para), pontos) in ligacoes.iter().zip(linhas) {
                for (v, (p, f)) in vs.iter().enumerate() {
                    if v != *de && v != *para {
                        for t in pontos.windows(2) {
                            assert!(
                                !encosta(t[0], t[1], *p, *f, 2.0),
                                "{qual}: a aresta {de} {para} passa pelo vértice {v}"
                            );
                        }
                    }
                }
            }
            let pesos: Vec<(f64, f64, f64)> = c
                .pecas
                .iter()
                .filter_map(|p| match p {
                    Peca::Caixa {
                        x,
                        y,
                        largura,
                        tipo: TipoCaixa::Etiqueta,
                        ..
                    } => Some((x + largura / 2.0, y + 8.0, largura / 2.0)),
                    _ => None,
                })
                .collect();
            for (i, a) in pesos.iter().enumerate() {
                for (p, f) in &vs {
                    assert!(
                        (a.0 - p.0).abs() >= a.2 + f.rx - 6.0
                            || (a.1 - p.1).abs() >= 8.0 + f.ry - 6.0,
                        "{qual}: peso em cima de um vértice"
                    );
                }
                for b in &pesos[i + 1..] {
                    assert!(
                        (a.0 - b.0).abs() >= a.2 + b.2 - 3.0 || (a.1 - b.1).abs() >= 13.0,
                        "{qual}: dois pesos no mesmo lugar"
                    );
                }
            }
        }
    }

    #[test]
    fn grafos_de_aula_sem_nada_em_cima_de_nada() {
        let ciclo = |n: usize| (0..n).map(|i| (i, (i + 1) % n)).collect::<Vec<_>>();
        let completo = |n: usize| {
            (0..n)
                .flat_map(|a| (a + 1..n).map(move |b| (a, b)))
                .collect::<Vec<_>>()
        };
        let grade = |l: usize, c: usize| {
            (0..l * c)
                .flat_map(|i| {
                    let mut v = Vec::new();
                    if i % c + 1 < c {
                        v.push((i, i + 1));
                    }
                    if i + c < l * c {
                        v.push((i, i + c));
                    }
                    v
                })
                .collect::<Vec<_>>()
        };
        for n in [2, 3, 4, 5, 6, 8, 12] {
            if n > 2 {
                conferir(&format!("ciclo de {n}"), n, &ciclo(n), false);
            }
            conferir(&format!("ciclo dirigido de {n}"), n, &ciclo(n), true);
        }
        for n in [3, 4, 5, 6] {
            conferir(&format!("completo de {n}"), n, &completo(n), false);
        }
        conferir("grade 5 por 6", 30, &grade(5, 6), false);
        conferir(
            "estrela",
            9,
            &(1..9).map(|i| (0, i)).collect::<Vec<_>>(),
            false,
        );
        conferir(
            "árvore",
            15,
            &(1..15).map(|i| ((i - 1) / 2, i)).collect::<Vec<_>>(),
            true,
        );
        conferir(
            "bipartido",
            6,
            &[
                (0, 3),
                (0, 4),
                (0, 5),
                (1, 3),
                (1, 4),
                (1, 5),
                (2, 3),
                (2, 4),
                (2, 5),
            ],
            false,
        );
        conferir(
            "ida e volta",
            4,
            &[(0, 1), (1, 0), (1, 2), (2, 1), (2, 3), (3, 0)],
            true,
        );
        conferir("sem arestas", 7, &[], false);
        // um grafo sem forma conhecida, com 30 vértices e 42 arestas
        let mut x = 7usize;
        let mut torto: Vec<(usize, usize)> = (1..30).map(|i| (i * 5 % i, i)).collect();
        while torto.len() < 42 {
            x = (x * 1103 + 12345) % 65536;
            let (a, b) = (x % 30, x / 30 % 30);
            if a < b && b - a < 9 && !torto.contains(&(a, b)) {
                torto.push((a, b));
            }
        }
        conferir("30 vértices", 30, &torto, false);
        conferir("30 vértices, dirigido", 30, &torto, true);
    }

    #[test]
    fn um_ciclo_de_quatro_vira_um_quadrado() {
        let p = dispor(
            4,
            &[(0, 1), (0, 2), (1, 3), (2, 3)],
            false,
            Forma {
                rx: 18.0,
                ry: 18.0,
                redondo: true,
            },
            0.0,
        );
        let mut xs: Vec<i64> = p.iter().map(|p| p.0 as i64).collect();
        let mut ys: Vec<i64> = p.iter().map(|p| p.1 as i64).collect();
        xs.sort_unstable();
        ys.sort_unstable();
        assert_eq!((xs[0], xs[2]), (xs[1], xs[3]), "{p:?}");
        assert_eq!((ys[0], ys[2]), (ys[1], ys[3]), "{p:?}");
    }

    /// Entrar um vértice não embaralha os outros.
    #[test]
    fn um_vertice_novo_quase_nao_mexe_nos_outros() {
        let todas = [
            (0, 1),
            (0, 2),
            (1, 3),
            (2, 3),
            (3, 4),
            (2, 4),
            (4, 5),
            (3, 5),
            (5, 6),
            (6, 7),
        ];
        let f = Forma {
            rx: 18.0,
            ry: 18.0,
            redondo: true,
        };
        let em = |n: usize| {
            let l: Vec<_> = todas
                .iter()
                .copied()
                .filter(|(a, b)| *a < n && *b < n)
                .collect();
            dispor(n, &l, false, f, 0.0)
        };
        let mut mexidos = 0;
        for n in 2..8 {
            let (a, b) = (em(n), em(n + 1));
            assert_eq!(b, em(n + 1), "o mesmo grafo, o mesmo desenho");
            // o quadro pode andar inteiro; vale o lugar de um em relação ao outro
            let d = (b[0].0 - a[0].0, b[0].1 - a[0].1);
            mexidos += (0..n)
                .filter(|&i| {
                    (b[i].0 - a[i].0 - d.0).abs() > 1.0 || (b[i].1 - a[i].1 - d.1).abs() > 1.0
                })
                .count();
        }
        assert!(mexidos <= 6, "{mexidos} vértices saíram do lugar");
    }
}
