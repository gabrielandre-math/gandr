//! O desenho disposto em pixels: uma lista de peças (caixas, círculos,
//! linhas e textos) que vira SVG aqui e JSON para o editor web, que desenha
//! as mesmas peças com as cores do tema dele.

use std::fmt::Write as _;

use super::disposicao::{camadas, circulo, dispor_arvore};
use super::{cor, Aresta, Arvore, CorNo, Corpo, Desenho, Elemento};

pub const TINTA: &str = "#161614";
pub const FUNDO: &str = "#f4f2ee";
pub const CAIXA: &str = "#ffffff";
pub const CINZA: &str = "#77746c";
pub const FONTE: &str = "Onest, sans-serif";
const TAMANHO: f64 = 13.0;
const MARGEM: f64 = 16.0;
const ALTURA: f64 = 32.0;

/// Tipo de caixa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoCaixa {
    /// Célula com um valor.
    Valor,
    /// Parte da caixa de um nó que guarda o ponteiro (desenhada com um ponto).
    Ponteiro,
    /// Fundo de um texto pequeno sobre uma linha (peso de aresta).
    Etiqueta,
}

impl TipoCaixa {
    pub fn nome(self) -> &'static str {
        match self {
            TipoCaixa::Valor => "valor",
            TipoCaixa::Ponteiro => "ponteiro",
            TipoCaixa::Etiqueta => "etiqueta",
        }
    }
}

/// Uma peça do desenho.
#[derive(Debug, Clone, PartialEq)]
pub enum Peca {
    Caixa {
        x: f64,
        y: f64,
        largura: f64,
        altura: f64,
        texto: String,
        marcas: Vec<usize>,
        tipo: TipoCaixa,
    },
    Circulo {
        cx: f64,
        cy: f64,
        r: f64,
        texto: String,
        marcas: Vec<usize>,
        cor: Option<CorNo>,
    },
    /// Linha por pontos; `seta` põe a ponta no fim e `seta_inicio` no começo.
    Linha {
        pontos: Vec<(f64, f64)>,
        seta: bool,
        seta_inicio: bool,
        marcas: Vec<usize>,
    },
    Texto {
        x: f64,
        y: f64,
        texto: String,
        /// `"start"`, `"middle"` ou `"end"`.
        ancora: &'static str,
        pequeno: bool,
    },
}

/// O desenho em pixels.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cena {
    pub largura: f64,
    pub altura: f64,
    pub pecas: Vec<Peca>,
    /// Rótulos de destaque com a cor de cada um.
    pub legenda: Vec<(String, &'static str)>,
}

/// Largura aproximada de um texto, sem conhecer a fonte de verdade.
pub fn largura_texto(s: &str, tamanho: f64) -> f64 {
    let mut w = 0.0;
    for c in s.chars() {
        w += match c {
            'i' | 'l' | 'j' | '.' | ',' | ':' | ';' | '\'' | '!' | '|' | ' ' => 0.32,
            'f' | 't' | 'r' | '(' | ')' | '[' | ']' | '-' => 0.42,
            'm' | 'w' | 'M' | 'W' => 0.85,
            c if c.is_uppercase() => 0.68,
            _ => 0.6,
        };
    }
    w * tamanho
}

fn largura_celula(textos: &[&str]) -> f64 {
    let maior = textos
        .iter()
        .map(|t| largura_texto(t, TAMANHO))
        .fold(0.0, f64::max);
    (maior + 18.0).max(36.0).round()
}

/// Construtor de cena: guarda as peças e a área ocupada.
#[derive(Default)]
struct Montagem {
    pecas: Vec<Peca>,
    max_x: f64,
    max_y: f64,
}

impl Montagem {
    fn ocupar(&mut self, x: f64, y: f64) {
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn caixa(&mut self, x: f64, y: f64, l: f64, a: f64, el: &Elemento) {
        self.ocupar(x + l, y + a);
        self.pecas.push(Peca::Caixa {
            x,
            y,
            largura: l,
            altura: a,
            texto: el.texto.clone(),
            marcas: el.marcas.clone(),
            tipo: TipoCaixa::Valor,
        });
    }

    fn ponteiro(&mut self, x: f64, y: f64, l: f64, a: f64) {
        self.ocupar(x + l, y + a);
        self.pecas.push(Peca::Caixa {
            x,
            y,
            largura: l,
            altura: a,
            texto: String::new(),
            marcas: Vec::new(),
            tipo: TipoCaixa::Ponteiro,
        });
    }

    fn circulo(&mut self, cx: f64, cy: f64, r: f64, el: &Elemento) {
        self.ocupar(cx + r, cy + r);
        self.pecas.push(Peca::Circulo {
            cx,
            cy,
            r,
            texto: el.texto.clone(),
            marcas: el.marcas.clone(),
            cor: el.cor,
        });
    }

    fn linha(
        &mut self,
        pontos: Vec<(f64, f64)>,
        seta: bool,
        seta_inicio: bool,
        marcas: Vec<usize>,
    ) {
        for &(x, y) in &pontos {
            self.ocupar(x, y);
        }
        self.pecas.push(Peca::Linha {
            pontos,
            seta,
            seta_inicio,
            marcas,
        });
    }

    fn texto(&mut self, x: f64, y: f64, t: &str, ancora: &'static str, pequeno: bool) {
        let w = largura_texto(t, if pequeno { 11.0 } else { TAMANHO });
        let fim = match ancora {
            "middle" => x + w / 2.0,
            "end" => x,
            _ => x + w,
        };
        self.ocupar(fim, y + 4.0);
        self.pecas.push(Peca::Texto {
            x,
            y,
            texto: t.to_string(),
            ancora,
            pequeno,
        });
    }
}

/// Monta a cena de um desenho.
pub fn montar(d: &Desenho) -> Cena {
    let mut m = Montagem::default();
    let (x, y) = (MARGEM, MARGEM);
    match &d.corpo {
        Corpo::Vetor { itens, indices } => {
            vetor(&mut m, x, y, itens, *indices);
        }
        Corpo::Pilha(itens) => pilha(&mut m, x, y, itens),
        Corpo::Fila { itens, deque } => fila(&mut m, x, y, itens, *deque),
        Corpo::Lista {
            nos,
            dupla,
            volta,
            inicio,
            fim,
        } => lista(&mut m, x, y, nos, *dupla, *volta, inicio, fim.as_ref()),
        Corpo::Arvore(a) => {
            arvore(&mut m, x, y, a, "árvore vazia");
        }
        Corpo::Heap(itens) => {
            let h = arvore(&mut m, x, y, &Arvore::de_heap(itens), "heap vazio");
            vetor(&mut m, x, y + h + 24.0, itens, true);
        }
        Corpo::Hash(baldes) => hash(&mut m, x, y, baldes),
        Corpo::Grafo {
            vertices,
            arestas,
            dirigido,
        } => grafo(&mut m, x, y, vertices, arestas, *dirigido),
        Corpo::UniaoBusca { pai, itens } => {
            let h = arvore(&mut m, x, y, &Arvore::de_pais(pai, itens), "vazio");
            let valores: Vec<Elemento> = pai
                .iter()
                .zip(itens)
                .map(|(p, e)| Elemento {
                    texto: p.to_string(),
                    marcas: e.marcas.clone(),
                    ..Default::default()
                })
                .collect();
            m.texto(x, y + h + 30.0, "pai", "start", true);
            vetor(&mut m, x, y + h + 38.0, &valores, true);
        }
        Corpo::Matriz(linhas) => matriz(&mut m, x, y, linhas),
        Corpo::Tabela(pares) => tabela(&mut m, x, y, pares),
    }
    let mut legenda = Vec::new();
    if !d.legenda.is_empty() {
        let ly = m.max_y + 24.0;
        let mut lx = x;
        for (i, r) in d.legenda.iter().enumerate() {
            let el = Elemento {
                texto: String::new(),
                marcas: vec![i],
                ..Default::default()
            };
            m.caixa(lx, ly - 11.0, 14.0, 14.0, &el);
            m.texto(lx + 20.0, ly, r, "start", false);
            lx += 34.0 + largura_texto(r, TAMANHO);
            legenda.push((r.to_string(), cor(i)));
        }
    }
    Cena {
        largura: (m.max_x + MARGEM).ceil(),
        altura: (m.max_y + MARGEM).ceil(),
        pecas: m.pecas,
        legenda,
    }
}

fn vazio(m: &mut Montagem, x: f64, y: f64, t: &str) {
    m.texto(x, y + 20.0, &format!("({t})"), "start", false);
}

/// Células lado a lado; devolve a altura usada.
fn vetor(m: &mut Montagem, x: f64, y: f64, itens: &[Elemento], indices: bool) -> f64 {
    if itens.is_empty() {
        vazio(m, x, y, "vazio");
        return ALTURA;
    }
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos);
    for (i, e) in itens.iter().enumerate() {
        let cx = x + i as f64 * w;
        m.caixa(cx, y, w, ALTURA, e);
        if indices && !e.resto {
            m.texto(
                cx + w / 2.0,
                y + ALTURA + 14.0,
                &i.to_string(),
                "middle",
                true,
            );
        }
    }
    ALTURA + if indices { 18.0 } else { 0.0 }
}

fn pilha(m: &mut Montagem, x: f64, y: f64, itens: &[Elemento]) {
    if itens.is_empty() {
        vazio(m, x, y, "pilha vazia");
        return;
    }
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos);
    for (k, e) in itens.iter().rev().enumerate() {
        m.caixa(x, y + k as f64 * ALTURA, w, ALTURA, e);
    }
    let meio = y + ALTURA / 2.0;
    m.linha(
        vec![(x + w + 40.0, meio), (x + w + 6.0, meio)],
        true,
        false,
        Vec::new(),
    );
    m.texto(x + w + 46.0, meio + 4.0, "topo", "start", false);
}

fn fila(m: &mut Montagem, x: f64, y: f64, itens: &[Elemento], deque: bool) {
    if itens.is_empty() {
        vazio(m, x, y, if deque { "deque vazia" } else { "fila vazia" });
        return;
    }
    vetor(m, x, y, itens, false);
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos);
    let (a, b) = if deque {
        ("início", "fim")
    } else {
        ("frente", "fim")
    };
    let base = y + ALTURA;
    let c0 = x + w / 2.0;
    let c1 = x + (itens.len() as f64 - 0.5) * w;
    m.linha(
        vec![(c0, base + 26.0), (c0, base + 4.0)],
        true,
        false,
        Vec::new(),
    );
    m.texto(c0, base + 40.0, a, "middle", false);
    if itens.len() > 1 {
        m.linha(
            vec![(c1, base + 26.0), (c1, base + 4.0)],
            true,
            false,
            Vec::new(),
        );
        m.texto(c1, base + 40.0, b, "middle", false);
    }
}

#[allow(clippy::too_many_arguments)]
fn lista(
    m: &mut Montagem,
    x: f64,
    y: f64,
    nos: &[Elemento],
    dupla: bool,
    volta: Option<usize>,
    inicio: &str,
    fim: Option<&(String, Option<usize>)>,
) {
    let topo = y + 40.0;
    if nos.is_empty() {
        m.texto(x, y + 20.0, &format!("{inicio} → nulo"), "start", false);
        return;
    }
    let ponteiro = 18.0;
    let vao = 40.0;
    let mut cx = x + if dupla { 50.0 } else { 0.0 };
    if dupla {
        m.texto(x, topo + ALTURA / 2.0 + 4.0, "nulo", "start", true);
        m.linha(
            vec![
                (cx + 4.0, topo + ALTURA / 2.0),
                (x + 30.0, topo + ALTURA / 2.0),
            ],
            true,
            false,
            Vec::new(),
        );
    }
    let mut caixas: Vec<(f64, f64)> = Vec::new();
    for e in nos {
        let w = largura_celula(&[&e.texto]);
        caixas.push((cx, w));
        cx += w + ponteiro + vao;
    }
    for (i, e) in nos.iter().enumerate() {
        let (bx, w) = caixas[i];
        m.caixa(bx, topo, w, ALTURA, e);
        m.ponteiro(bx + w, topo, ponteiro, ALTURA);
        let pc = bx + w + ponteiro / 2.0;
        let meio = topo + ALTURA / 2.0;
        if i + 1 < nos.len() {
            let alvo = caixas[i + 1].0;
            if dupla {
                m.linha(
                    vec![(pc, meio - 6.0), (alvo, meio - 6.0)],
                    true,
                    false,
                    Vec::new(),
                );
                m.linha(
                    vec![(alvo + 4.0, meio + 6.0), (bx + w + ponteiro, meio + 6.0)],
                    true,
                    false,
                    Vec::new(),
                );
            } else {
                m.linha(vec![(pc, meio), (alvo, meio)], true, false, Vec::new());
            }
        } else if let Some(a) = volta {
            let (ax, aw) = caixas[a];
            let baixo = topo + ALTURA + 22.0;
            m.linha(
                vec![
                    (pc, meio),
                    (pc + 24.0, meio),
                    (pc + 24.0, baixo),
                    (ax + aw / 2.0, baixo),
                    (ax + aw / 2.0, topo + ALTURA),
                ],
                true,
                false,
                Vec::new(),
            );
        } else {
            m.linha(vec![(pc, meio), (pc + 30.0, meio)], true, false, Vec::new());
            m.texto(pc + 34.0, meio + 4.0, "nulo", "start", true);
        }
        let mut nomes = Vec::new();
        if i == 0 {
            nomes.push(inicio.to_string());
        }
        if let Some((nome, Some(f))) = fim {
            if *f == i {
                nomes.push(nome.clone());
            }
        }
        if !nomes.is_empty() {
            let c = bx + w / 2.0;
            m.texto(c, y + 10.0, &nomes.join(", "), "middle", false);
            m.linha(
                vec![(c, y + 16.0), (c, topo - 2.0)],
                true,
                false,
                Vec::new(),
            );
        }
    }
}

/// Árvore (ou floresta) com círculos; devolve a altura usada.
fn arvore(m: &mut Montagem, x: f64, y: f64, a: &Arvore, vazia: &str) -> f64 {
    if a.raizes.is_empty() {
        vazio(m, x, y, vazia);
        return ALTURA;
    }
    let raio = |i: usize| -> f64 {
        (largura_texto(&a.nos[i].el.texto, TAMANHO) / 2.0 + 9.0)
            .max(16.0)
            .round()
    };
    let larg = |i: usize| (2.0 * raio(i)) as i64;
    let p = dispor_arvore(a, &larg, 14, 32);
    let nivel_y = |n: usize| y + 18.0 + n as f64 * 64.0;
    let alcancado: Vec<bool> = (0..a.nos.len())
        .map(|i| a.raizes.contains(&i) || p.pai[i].is_some())
        .collect();
    for i in (0..a.nos.len()).filter(|&i| alcancado[i]) {
        if let Some(pai) = p.pai[i] {
            let (x0, y0) = (x + p.x[pai] as f64, nivel_y(p.nivel[pai]));
            let (x1, y1) = (x + p.x[i] as f64, nivel_y(p.nivel[i]));
            let (a0, a1) = encurtar((x0, y0), (x1, y1), raio(pai), raio(i));
            m.linha(vec![a0, a1], false, false, Vec::new());
        }
    }
    for i in (0..a.nos.len()).filter(|&i| alcancado[i]) {
        let (cx, cy) = (x + p.x[i] as f64, nivel_y(p.nivel[i]));
        let r = raio(i);
        m.circulo(cx, cy, r, &a.nos[i].el);
        if a.nos[i].el.cor.is_none() {
            if let Some(rot) = &a.nos[i].el.rotulo {
                m.texto(cx + r * 0.75, cy - r * 0.75, rot, "start", true);
            }
        }
    }
    p.niveis as f64 * 64.0 - 64.0 + 36.0 + 18.0
}

/// Os pontos de uma linha entre dois círculos, sem entrar neles.
fn encurtar(a: (f64, f64), b: (f64, f64), ra: f64, rb: f64) -> ((f64, f64), (f64, f64)) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = (dx * dx + dy * dy).sqrt().max(0.001);
    let (ux, uy) = (dx / d, dy / d);
    (
        (a.0 + ux * ra, a.1 + uy * ra),
        (b.0 - ux * rb, b.1 - uy * rb),
    )
}

fn hash(m: &mut Montagem, x: f64, y: f64, baldes: &[(Elemento, Vec<Elemento>)]) {
    if baldes.is_empty() {
        vazio(m, x, y, "sem baldes");
        return;
    }
    let indices: Vec<&str> = baldes.iter().map(|(i, _)| i.texto.as_str()).collect();
    let wi = largura_celula(&indices);
    for (k, (i, entradas)) in baldes.iter().enumerate() {
        let by = y + k as f64 * (ALTURA + 8.0);
        m.caixa(x, by, wi, ALTURA, i);
        let meio = by + ALTURA / 2.0;
        if entradas.is_empty() {
            m.texto(x + wi + 12.0, meio + 4.0, "∅", "start", false);
            continue;
        }
        let mut cx = x + wi;
        for e in entradas {
            let w = largura_celula(&[&e.texto]);
            m.linha(vec![(cx, meio), (cx + 26.0, meio)], true, false, Vec::new());
            m.caixa(cx + 26.0, by, w, ALTURA, e);
            cx += 26.0 + w;
        }
    }
}

fn grafo(
    m: &mut Montagem,
    x: f64,
    y: f64,
    vertices: &[Elemento],
    arestas: &[Aresta],
    dirigido: bool,
) {
    if vertices.is_empty() {
        vazio(m, x, y, "grafo vazio");
        return;
    }
    let n = vertices.len();
    let raio = |i: usize| -> f64 {
        (largura_texto(&vertices[i].texto, TAMANHO) / 2.0 + 9.0)
            .max(18.0)
            .round()
    };
    let rmax = (0..n).map(raio).fold(0.0, f64::max);
    let ligacoes: Vec<(usize, usize)> = arestas.iter().map(|a| (a.de, a.para)).collect();
    let por_camadas = if dirigido {
        camadas(n, &ligacoes)
    } else {
        None
    };
    let posicoes: Vec<(f64, f64)> = match por_camadas {
        Some(c) if n > 1 => {
            let largura_camada = c.iter().map(|(_, p)| p + 1).max().unwrap_or(1);
            let passo = 2.0 * rmax + 40.0;
            let mut por: Vec<usize> = vec![0; c.iter().map(|(k, _)| k + 1).max().unwrap_or(1)];
            for (k, _) in &c {
                por[*k] += 1;
            }
            c.iter()
                .map(|(k, p)| {
                    let deslocar = (largura_camada - por[*k]) as f64 * passo / 2.0;
                    (
                        x + rmax + deslocar + *p as f64 * passo,
                        y + rmax + 6.0 + *k as f64 * (2.0 * rmax + 50.0),
                    )
                })
                .collect()
        }
        _ if n == 1 => vec![(x + rmax, y + rmax + 6.0)],
        _ => {
            let r = ((2.0 * rmax + 34.0) * n as f64 / (2.0 * std::f64::consts::PI)).max(60.0);
            circulo(n, x + r + rmax, y + r + rmax + 6.0, r)
        }
    };
    for a in arestas {
        let (pa, pb) = (posicoes[a.de], posicoes[a.para]);
        if a.de == a.para {
            let (cx, cy) = pa;
            let r = raio(a.de);
            m.linha(
                vec![
                    (cx - r * 0.5, cy - r * 0.85),
                    (cx - r * 0.7, cy - r - 22.0),
                    (cx + r * 0.7, cy - r - 22.0),
                    (cx + r * 0.5, cy - r * 0.85),
                ],
                dirigido,
                false,
                a.marcas.clone(),
            );
            if let Some(p) = &a.peso {
                etiqueta(m, cx, cy - r - 22.0, p);
            }
            continue;
        }
        // Duas arestas opostas num grafo dirigido não se sobrepõem.
        let oposta = dirigido && arestas.iter().any(|b| b.de == a.para && b.para == a.de);
        let (mut a0, mut a1) = encurtar(pa, pb, raio(a.de), raio(a.para));
        if oposta {
            let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
            let d = (dx * dx + dy * dy).sqrt().max(0.001);
            let (nx, ny) = (-dy / d * 5.0, dx / d * 5.0);
            a0 = (a0.0 + nx, a0.1 + ny);
            a1 = (a1.0 + nx, a1.1 + ny);
        }
        m.linha(vec![a0, a1], dirigido, false, a.marcas.clone());
        if let Some(p) = &a.peso {
            etiqueta(m, (a0.0 + a1.0) / 2.0, (a0.1 + a1.1) / 2.0, p);
        }
    }
    for (i, v) in vertices.iter().enumerate() {
        m.circulo(posicoes[i].0, posicoes[i].1, raio(i), v);
    }
}

fn etiqueta(m: &mut Montagem, cx: f64, cy: f64, t: &str) {
    let w = largura_texto(t, 11.0) + 8.0;
    m.pecas.push(Peca::Caixa {
        x: cx - w / 2.0,
        y: cy - 8.0,
        largura: w,
        altura: 16.0,
        texto: t.to_string(),
        marcas: Vec::new(),
        tipo: TipoCaixa::Etiqueta,
    });
}

fn matriz(m: &mut Montagem, x: f64, y: f64, linhas: &[Vec<Elemento>]) {
    if linhas.is_empty() {
        vazio(m, x, y, "matriz vazia");
        return;
    }
    let colunas = linhas.iter().map(|l| l.len()).max().unwrap_or(0);
    let textos: Vec<&str> = linhas.iter().flatten().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos);
    let x0 = x + 24.0;
    let y0 = y + 18.0;
    for j in 0..colunas {
        m.texto(
            x0 + j as f64 * w + w / 2.0,
            y + 10.0,
            &j.to_string(),
            "middle",
            true,
        );
    }
    for (i, l) in linhas.iter().enumerate() {
        let ly = y0 + i as f64 * ALTURA;
        m.texto(
            x + 16.0,
            ly + ALTURA / 2.0 + 4.0,
            &i.to_string(),
            "end",
            true,
        );
        for j in 0..colunas {
            let el = l.get(j).cloned().unwrap_or_default();
            m.caixa(x0 + j as f64 * w, ly, w, ALTURA, &el);
        }
    }
}

fn tabela(m: &mut Montagem, x: f64, y: f64, pares: &[(Elemento, Elemento)]) {
    if pares.is_empty() {
        vazio(m, x, y, "dicionário vazio");
        return;
    }
    let ks: Vec<&str> = pares.iter().map(|(k, _)| k.texto.as_str()).collect();
    let vs: Vec<&str> = pares.iter().map(|(_, v)| v.texto.as_str()).collect();
    let (wk, wv) = (largura_celula(&ks), largura_celula(&vs));
    for (i, (k, v)) in pares.iter().enumerate() {
        let ly = y + i as f64 * ALTURA;
        m.caixa(x, ly, wk, ALTURA, k);
        m.caixa(x + wk, ly, wv, ALTURA, v);
    }
}

// ----- SVG ----------------------------------------------------------------------------

fn n(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    if r == r.trunc() {
        format!("{}", r as i64)
    } else {
        format!("{r:.1}")
    }
}

/// Texto escapado para XML.
pub fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn preenchimento(marcas: &[usize]) -> &'static str {
    match marcas.last() {
        Some(&i) => cor(i),
        None => CAIXA,
    }
}

impl Cena {
    /// A cena em SVG (um documento completo).
    pub fn em_svg(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" font-family=\"{FONTE}\" font-size=\"{t}\" fill=\"{TINTA}\">",
            w = n(self.largura),
            h = n(self.altura),
            t = n(TAMANHO)
        );
        let _ = writeln!(
            s,
            "<defs><marker id=\"ponta\" viewBox=\"0 0 10 10\" refX=\"10\" refY=\"5\" markerWidth=\"9\" markerHeight=\"9\" markerUnits=\"userSpaceOnUse\" orient=\"auto-start-reverse\"><path d=\"M0,0 L10,5 L0,10 Z\" fill=\"{TINTA}\"/></marker></defs>"
        );
        let _ = writeln!(
            s,
            "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"{FUNDO}\"/>",
            n(self.largura),
            n(self.altura)
        );
        for p in &self.pecas {
            match p {
                Peca::Caixa {
                    x,
                    y,
                    largura,
                    altura,
                    texto,
                    marcas,
                    tipo,
                } => match tipo {
                    TipoCaixa::Etiqueta => {
                        let _ = writeln!(
                            s,
                            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"3\" fill=\"{FUNDO}\"/>",
                            n(*x),
                            n(*y),
                            n(*largura),
                            n(*altura)
                        );
                        let _ = writeln!(
                            s,
                            "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"11\">{}</text>",
                            n(x + largura / 2.0),
                            n(y + altura / 2.0 + 4.0),
                            xml(texto)
                        );
                    }
                    TipoCaixa::Ponteiro => {
                        let _ = writeln!(
                            s,
                            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{CAIXA}\" stroke=\"{TINTA}\" stroke-width=\"1.2\"/>",
                            n(*x),
                            n(*y),
                            n(*largura),
                            n(*altura)
                        );
                        let _ = writeln!(
                            s,
                            "<circle cx=\"{}\" cy=\"{}\" r=\"3\" fill=\"{TINTA}\"/>",
                            n(x + largura / 2.0),
                            n(y + altura / 2.0)
                        );
                    }
                    TipoCaixa::Valor => {
                        let _ = writeln!(
                            s,
                            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"2\" fill=\"{}\" stroke=\"{TINTA}\" stroke-width=\"1.2\"/>",
                            n(*x),
                            n(*y),
                            n(*largura),
                            n(*altura),
                            preenchimento(marcas)
                        );
                        if !texto.is_empty() {
                            let _ = writeln!(
                                s,
                                "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>",
                                n(x + largura / 2.0),
                                n(y + altura / 2.0 + 4.5),
                                xml(texto)
                            );
                        }
                    }
                },
                Peca::Circulo {
                    cx,
                    cy,
                    r,
                    texto,
                    marcas,
                    cor: c,
                } => {
                    let (fundo, tinta) = match c {
                        Some(CorNo::Vermelho) => ("#c0392b", "#ffffff"),
                        Some(CorNo::Preto) => ("#222222", "#ffffff"),
                        None => (preenchimento(marcas), TINTA),
                    };
                    let borda = if c.is_some() && !marcas.is_empty() {
                        format!(" stroke-width=\"3.5\" stroke=\"{}\"", preenchimento(marcas))
                    } else {
                        format!(" stroke-width=\"1.2\" stroke=\"{TINTA}\"")
                    };
                    let _ = writeln!(
                        s,
                        "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{fundo}\"{borda}/>",
                        n(*cx),
                        n(*cy),
                        n(*r)
                    );
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" fill=\"{tinta}\">{}</text>",
                        n(*cx),
                        n(cy + 4.5),
                        xml(texto)
                    );
                }
                Peca::Linha {
                    pontos,
                    seta,
                    seta_inicio,
                    marcas,
                } => {
                    let d: Vec<String> = pontos
                        .iter()
                        .enumerate()
                        .map(|(i, (x, y))| {
                            format!("{}{},{}", if i == 0 { "M" } else { "L" }, n(*x), n(*y))
                        })
                        .collect();
                    let traco = match marcas.last() {
                        Some(&i) => format!("stroke=\"{}\" stroke-width=\"3\"", cor(i)),
                        None => format!("stroke=\"{TINTA}\" stroke-width=\"1.3\""),
                    };
                    let _ = writeln!(
                        s,
                        "<path d=\"{}\" fill=\"none\" {traco}{}{}/>",
                        d.join(" "),
                        if *seta {
                            " marker-end=\"url(#ponta)\""
                        } else {
                            ""
                        },
                        if *seta_inicio {
                            " marker-start=\"url(#ponta)\""
                        } else {
                            ""
                        }
                    );
                }
                Peca::Texto {
                    x,
                    y,
                    texto,
                    ancora,
                    pequeno,
                } => {
                    let extra = if *pequeno {
                        format!(" font-size=\"11\" fill=\"{CINZA}\"")
                    } else {
                        String::new()
                    };
                    let ancora = if *ancora == "start" {
                        String::new()
                    } else {
                        format!(" text-anchor=\"{ancora}\"")
                    };
                    let _ = writeln!(
                        s,
                        "<text x=\"{}\" y=\"{}\"{ancora}{extra}>{}</text>",
                        n(*x),
                        n(*y),
                        xml(texto)
                    );
                }
            }
        }
        s.push_str("</svg>\n");
        s
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn desenho(corpo: Corpo) -> Desenho {
        Desenho {
            forma: "teste",
            titulo: String::new(),
            id: None,
            corpo,
            legenda: Vec::new(),
        }
    }

    #[test]
    fn vetor_em_svg_tem_uma_caixa_por_item() {
        let d = desenho(Corpo::Vetor {
            itens: vec![Elemento::novo("3"), Elemento::novo("1")],
            indices: true,
        });
        let svg = d.em_svg();
        assert!(svg.starts_with("<svg xmlns"));
        assert_eq!(svg.matches("<rect").count(), 3, "{svg}");
        assert!(svg.contains(">3</text>") && svg.contains(">1</text>"));
    }

    #[test]
    fn grafo_dirigido_sem_ciclo_vai_por_camadas() {
        let vs = vec![Elemento::novo("A"), Elemento::novo("B")];
        let a = vec![Aresta {
            de: 0,
            para: 1,
            peso: Some("4".into()),
            marcas: Vec::new(),
            dupla: false,
        }];
        let c = montar(&desenho(Corpo::Grafo {
            vertices: vs,
            arestas: a,
            dirigido: true,
        }));
        let ys: Vec<f64> = c
            .pecas
            .iter()
            .filter_map(|p| match p {
                Peca::Circulo { cy, .. } => Some(*cy),
                _ => None,
            })
            .collect();
        assert!(ys[1] > ys[0]);
        assert!(c.em_svg().contains("marker-end"));
    }

    #[test]
    fn xml_escapa() {
        assert_eq!(xml("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
    }
}
