//! O desenho disposto em pixels: uma lista de peças (caixas, círculos,
//! linhas e textos) que vira SVG aqui e JSON para o editor web, que desenha
//! as mesmas peças com as cores do tema dele.

use std::collections::HashMap;
use std::fmt::Write as _;

mod arvores;
mod grafos;
mod lineares;
mod tabelas;

use arvores::*;
use grafos::*;
use lineares::*;
use tabelas::*;

use super::disposicao::{camadas, circulo, dispor_arvore, dispor_com_folga};
use super::{cor, Aresta, Arvore, CorNo, Corpo, Desenho, Elemento, Passeio, Seta, Usado};
use crate::Txt;

// Cores do SVG solto (arquivo, `desenhar(v, formato: "svg")`), as do tema
// claro. Cada peça leva também uma classe (`d-caixa`, `d-ativo`...): no editor
// e no app, o CSS do tema troca essas cores pelas do tema claro ou escuro.
pub const TINTA: &str = "#161614";
pub const FUNDO: &str = "#f4f2ee";
pub const CAIXA: &str = "#fffefb";
pub const CINZA: &str = "#8a857b";
/// Contorno das células: fino e claro, como no site.
pub const CONTORNO: &str = "#d6d1c7";
/// Moldura da pilha e da fila.
pub const MOLDURA: &str = "#bdb7ab";
/// Ligações (setas e arestas).
pub const LIGACAO: &str = "#6b675f";
pub const VERDE: &str = "#1f9e66";
pub const ATIVO_FUNDO: &str = "#e4f3eb";
pub const ATIVO_BORDA: &str = "#86cbaa";
pub const FONTE: &str = "Onest, sans-serif";
pub const MONO: &str = "'JetBrains Mono', ui-monospace, Menlo, monospace";
const TAMANHO: f64 = 13.0;
const MARGEM: f64 = 16.0;
const ALTURA: f64 = 34.0;
/// Espaço entre as células da pilha, da fila e da fila circular.
const VAO: f64 = 6.0;
/// Espaço entre as células de vetores, matrizes e tabelas.
const VAO_VETOR: f64 = 4.0;
/// Espaço entre a parte do valor e a do ponteiro de um nó de lista.
const EMENDA: f64 = 3.0;
/// Folga entre a moldura e as células.
const FOLGA: f64 = 6.0;
/// Arredondamento das células.
const RAIO: f64 = 7.0;

/// Tipo de caixa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoCaixa {
    /// Célula com um valor.
    Valor,
    /// Parte da caixa de um nó que guarda o ponteiro (desenhada com um ponto).
    Ponteiro,
    /// Fundo de um texto pequeno sobre uma linha (peso de aresta).
    Etiqueta,
    /// Célula em evidência: o topo da pilha, a frente da fila.
    Ativo,
    /// Lugar livre (tracejado), como os vagos da fila circular.
    Livre,
}

impl TipoCaixa {
    pub fn nome(self) -> &'static str {
        match self {
            TipoCaixa::Valor => "valor",
            TipoCaixa::Ponteiro => "ponteiro",
            TipoCaixa::Etiqueta => "etiqueta",
            TipoCaixa::Ativo => "ativo",
            TipoCaixa::Livre => "livre",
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
        /// Tracejado: um nó que já aparece em outra parte do desenho.
        livre: bool,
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
        /// Rótulo em evidência (`← topo`, `frente`), na cor de destaque do tema.
        ativo: bool,
    },
    /// O recipiente da estrutura: `abertura` `"cima"` é o copo da pilha,
    /// `"lados"` o tubo da fila (só as linhas de cima e de baixo).
    Moldura {
        x: f64,
        y: f64,
        largura: f64,
        altura: f64,
        abertura: &'static str,
    },
}

/// O desenho em pixels.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cena {
    pub largura: f64,
    pub altura: f64,
    pub pecas: Vec<Peca>,
    /// Uma chave por peça, na mesma ordem, única na cena: a mesma coisa
    /// (o mesmo nó, a mesma ocorrência de um valor, a mesma seta) tem a
    /// mesma chave de um passo para o outro, para o editor animar a troca
    /// de lugar em vez de redesenhar.
    pub chaves: Vec<String>,
    /// O que o passo fez com cada peça, na mesma ordem.
    pub usos: Vec<Usado>,
    /// Que variável ou campo aponta para que peça: o nome e a chave dela.
    pub nomes: Vec<(String, String)>,
    /// As chaves dos nós que fazem parte da lista ou da árvore; os outros
    /// ainda não entraram ou já saíram.
    pub ordem: Vec<String>,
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

/// Largura de um valor: os das caixas e dos círculos saem na fonte do código, em que toda letra
/// ocupa o mesmo espaço, até o ponto e a vírgula. Emoji e ideogramas ocupam dois.
fn largura_valor(s: &str) -> f64 {
    let casas: usize = s
        .chars()
        .map(|c| if (c as u32) >= 0x1100 { 2 } else { 1 })
        .sum();
    casas as f64 * 0.6 * TAMANHO
}

fn largura_celula(textos: &[&str]) -> f64 {
    let maior = textos.iter().map(|t| largura_valor(t)).fold(0.0, f64::max);
    (maior + 18.0).max(36.0).round()
}

/// Construtor de cena: guarda as peças e a área ocupada.
#[derive(Default)]
struct Montagem {
    pecas: Vec<Peca>,
    chaves: Vec<String>,
    usos: Vec<Usado>,
    nomes: Vec<(String, String)>,
    ordem: Vec<String>,
    /// A chave da próxima peça (vazia: uma chave pela posição na lista).
    chave: String,
    /// O uso da próxima peça.
    uso: Usado,
    max_x: f64,
    max_y: f64,
}

/// Dá a cada valor sem número de objeto uma chave pela ordem em que ele
/// aparece: o segundo `5` de um vetor é `v5#1`, esteja onde estiver.
#[derive(Default)]
struct Ocorrencias(HashMap<String, usize>);

impl Ocorrencias {
    fn chave(&mut self, prefixo: &str, el: &Elemento) -> String {
        if let Some(id) = el.id {
            return format!("o{id}");
        }
        if el.resto {
            return format!("{prefixo}…");
        }
        let base = format!("{prefixo}v{}", el.texto);
        let n = self.0.entry(base.clone()).or_insert(0);
        *n += 1;
        format!("{base}#{}", *n - 1)
    }
}

impl Montagem {
    /// Põe a chave da próxima peça.
    fn k(&mut self, chave: impl Into<String>) -> &mut Self {
        self.chave = chave.into();
        self
    }

    /// Põe o uso da próxima peça.
    fn u(&mut self, uso: Usado) -> &mut Self {
        self.uso = uso;
        self
    }

    fn empurrar(&mut self, p: Peca) {
        self.usos.push(std::mem::take(&mut self.uso));
        let c = std::mem::take(&mut self.chave);
        self.chaves.push(if c.is_empty() {
            format!("p{}", self.pecas.len())
        } else {
            c
        });
        self.pecas.push(p);
    }

    fn ocupar(&mut self, x: f64, y: f64) {
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
    }

    fn caixa(&mut self, x: f64, y: f64, l: f64, a: f64, el: &Elemento) {
        self.caixa_tipo(x, y, l, a, el, TipoCaixa::Valor);
    }

    #[allow(clippy::too_many_arguments)]
    fn caixa_tipo(&mut self, x: f64, y: f64, l: f64, a: f64, el: &Elemento, tipo: TipoCaixa) {
        self.ocupar(x + l, y + a);
        self.uso = el.uso;
        self.empurrar(Peca::Caixa {
            x,
            y,
            largura: l,
            altura: a,
            texto: el.texto.clone(),
            marcas: el.marcas.clone(),
            tipo,
        });
    }

    fn moldura(&mut self, x: f64, y: f64, l: f64, a: f64, abertura: &'static str) {
        self.ocupar(x + l, y + a);
        self.empurrar(Peca::Moldura {
            x,
            y,
            largura: l,
            altura: a,
            abertura,
        });
    }

    fn ponteiro(&mut self, x: f64, y: f64, l: f64, a: f64) {
        self.ocupar(x + l, y + a);
        self.empurrar(Peca::Caixa {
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
        self.uso = el.uso;
        self.empurrar(Peca::Circulo {
            cx,
            cy,
            r,
            texto: el.texto.clone(),
            marcas: el.marcas.clone(),
            cor: el.cor,
            livre: el.livre,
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
        self.empurrar(Peca::Linha {
            pontos,
            seta,
            seta_inicio,
            marcas,
        });
    }

    fn texto(&mut self, x: f64, y: f64, t: &str, ancora: &'static str, pequeno: bool) {
        self.texto_de(x, y, t, ancora, pequeno, false);
    }

    /// Rótulo em evidência (`← topo`, `frente`).
    fn rotulo(&mut self, x: f64, y: f64, t: &str, ancora: &'static str) {
        self.texto_de(x, y, t, ancora, false, true);
    }

    fn texto_de(
        &mut self,
        x: f64,
        y: f64,
        t: &str,
        ancora: &'static str,
        pequeno: bool,
        ativo: bool,
    ) {
        let w = largura_texto(t, if pequeno { 11.0 } else { TAMANHO });
        let fim = match ancora {
            "middle" => x + w / 2.0,
            "end" => x,
            _ => x + w,
        };
        self.ocupar(fim, y + 4.0);
        self.empurrar(Peca::Texto {
            x,
            y,
            texto: t.to_string(),
            ancora,
            pequeno,
            ativo,
        });
    }
}

/// Monta a cena de um desenho.
pub fn montar(d: &Desenho) -> Cena {
    let mut m = Montagem::default();
    let (x, y) = (MARGEM, MARGEM);
    match &d.corpo {
        Corpo::Vetor { itens, indices } => {
            vetor(&mut m, x, y, itens, &chaves_de("", itens), *indices, "");
        }
        Corpo::Pilha(itens) if itens.iter().any(do_passo) => pilha_do_passo(&mut m, x, y, itens),
        Corpo::Pilha(itens) => pilha(&mut m, x, y, itens),
        Corpo::Fila { itens, .. } if itens.iter().any(do_passo) => {
            fila_do_passo(&mut m, x, y, itens);
        }
        Corpo::Fila { itens, deque } => fila(&mut m, x, y, itens, *deque),
        Corpo::Lugares { itens, circular } => lugares(&mut m, x, y, itens, *circular),
        Corpo::FilaCircular {
            itens,
            inicio,
            quantidade,
        } => fila_circular(&mut m, x, y, itens, *inicio, *quantidade),
        Corpo::Lista {
            nos,
            dupla,
            volta,
            inicio,
            fim,
            passeio,
        } => match passeio {
            Some(p) => lista_do_passo(&mut m, x, y, *dupla, p),
            None => lista(&mut m, x, y, nos, *dupla, *volta, inicio, fim.as_ref()),
        },
        Corpo::Arvore(a) => {
            let chaves = chaves_de("a", a.nos.iter().map(|n| &n.el));
            arvore(&mut m, x, y, a, &chaves, "árvore vazia");
        }
        Corpo::Heap(itens) if itens.iter().any(do_passo) => {
            let a = Arvore::de_heap(itens);
            let chaves = chaves_de("h", a.nos.iter().map(|n| &n.el));
            let h = arvore(&mut m, x, y, &a, &chaves, "heap vazio");
            vetor_do_heap(&mut m, x, y + h, itens);
        }
        Corpo::Heap(itens) => {
            let chaves = chaves_de("h", itens);
            let h = arvore(&mut m, x, y, &Arvore::de_heap(itens), &chaves, "heap vazio");
            let chaves = chaves_de("hv", itens);
            vetor(&mut m, x, y + h + 24.0, itens, &chaves, true, "hv");
        }
        Corpo::Hash(baldes) => hash(&mut m, x, y, baldes),
        Corpo::Grafo {
            vertices,
            arestas,
            dirigido,
        } => grafo(&mut m, x, y, vertices, arestas, *dirigido),
        Corpo::UniaoBusca { pai, itens } => {
            // Cada item tem seu lugar fixo: a chave é o índice.
            let chaves: Vec<String> = (0..pai.len()).map(|i| format!("u{i}")).collect();
            let h = arvore(&mut m, x, y, &Arvore::de_pais(pai, itens), &chaves, "vazio");
            let valores: Vec<Elemento> = pai
                .iter()
                .zip(itens)
                .map(|(p, e)| Elemento {
                    texto: p.to_string(),
                    marcas: e.marcas.clone(),
                    ..Default::default()
                })
                .collect();
            m.k("rotulo-pai")
                .texto(x, y + h + 30.0, "pai", "start", true);
            let chaves: Vec<String> = (0..valores.len()).map(|i| format!("up{i}")).collect();
            vetor(&mut m, x, y + h + 38.0, &valores, &chaves, true, "up");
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
            m.k(format!("leg{i}")).caixa(lx, ly - 11.0, 14.0, 14.0, &el);
            m.k(format!("leg{i}.t"))
                .texto(lx + 20.0, ly, r, "start", false);
            lx += 34.0 + largura_texto(r, TAMANHO);
            legenda.push((r.to_string(), cor(i)));
        }
    }
    let mut chaves = m.chaves;
    unicas(&mut chaves);
    Cena {
        largura: (m.max_x + MARGEM).ceil(),
        altura: (m.max_y + MARGEM).ceil(),
        pecas: m.pecas,
        chaves,
        usos: m.usos,
        nomes: m.nomes,
        ordem: m.ordem,
        legenda,
    }
}

/// O item veio do painel do passo a passo, com a posição ou os nomes dele?
fn do_passo(e: &Elemento) -> bool {
    e.indice.is_some() || !e.nomes.is_empty() || e.livre
}

/// As chaves dos elementos pela ordem em que aparecem (veja [`Ocorrencias`]).
fn chaves_de<'a>(prefixo: &str, itens: impl IntoIterator<Item = &'a Elemento>) -> Vec<String> {
    let mut o = Ocorrencias::default();
    itens.into_iter().map(|e| o.chave(prefixo, e)).collect()
}

/// Uma chave repetida (um nó desenhado duas vezes) ganha `~1`, `~2`...
fn unicas(chaves: &mut [String]) {
    let mut vistas: HashMap<String, usize> = HashMap::new();
    for c in chaves.iter_mut() {
        let n = vistas.entry(c.clone()).or_insert(0);
        if *n > 0 {
            c.push_str(&format!("~{n}"));
        }
        *n += 1;
    }
}

fn vazio(m: &mut Montagem, x: f64, y: f64, t: &str) {
    m.k("vazio")
        .texto(x, y + 20.0, &format!("({t})"), "start", false);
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

/// O caminho da moldura (`"cima"`: copo aberto em cima com o fundo
/// arredondado; `"lados"`: as linhas de cima e de baixo; outro: retângulo).
pub fn caminho_moldura(x: f64, y: f64, l: f64, a: f64, abertura: &str) -> String {
    let r = 12.0_f64.min(l / 2.0).min(a / 2.0);
    match abertura {
        "cima" => format!(
            "M{},{} L{},{} A{r},{r} 0 0 0 {},{} L{},{} A{r},{r} 0 0 0 {},{} L{},{}",
            n(x),
            n(y),
            n(x),
            n(y + a - r),
            n(x + r),
            n(y + a),
            n(x + l - r),
            n(y + a),
            n(x + l),
            n(y + a - r),
            n(x + l),
            n(y),
            r = n(r)
        ),
        "lados" => format!(
            "M{},{} L{},{} M{},{} L{},{}",
            n(x),
            n(y),
            n(x + l),
            n(y),
            n(x),
            n(y + a),
            n(x + l),
            n(y + a)
        ),
        _ => format!(
            "M{},{} L{},{} A{r},{r} 0 0 1 {},{} L{},{} A{r},{r} 0 0 1 {},{} L{},{} A{r},{r} 0 0 1 {},{} L{},{} A{r},{r} 0 0 1 {},{} Z",
            n(x + r),
            n(y),
            n(x + l - r),
            n(y),
            n(x + l),
            n(y + r),
            n(x + l),
            n(y + a - r),
            n(x + l - r),
            n(y + a),
            n(x + r),
            n(y + a),
            n(x),
            n(y + a - r),
            n(x),
            n(y + r),
            n(x + r),
            n(y),
            r = n(r)
        ),
    }
}

impl Cena {
    /// A cena em SVG (um documento completo). As cores são as do tema claro,
    /// para o arquivo solto; cada peça leva a classe que o editor e o app usam
    /// para pintar com as cores do tema (claro ou escuro).
    pub fn em_svg(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"desenho-svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" font-family=\"{FONTE}\" font-size=\"{t}\" fill=\"{TINTA}\">",
            w = n(self.largura),
            h = n(self.altura),
            t = n(TAMANHO)
        );
        let _ = writeln!(
            s,
            "<defs><marker id=\"ponta\" viewBox=\"0 0 10 10\" refX=\"10\" refY=\"5\" markerWidth=\"9\" markerHeight=\"9\" markerUnits=\"userSpaceOnUse\" orient=\"auto-start-reverse\"><path d=\"M0,0 L10,5 L0,10 Z\" class=\"d-ponta\" fill=\"{LIGACAO}\"/></marker></defs>"
        );
        let _ = writeln!(
            s,
            "<rect class=\"d-fundo\" x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" fill=\"{FUNDO}\"/>",
            n(self.largura),
            n(self.altura)
        );
        // Texto de um valor: monoespaçado e um pouco mais forte, como no site.
        let valor = |s: &mut String, cx: f64, cy: f64, t: &str, classe: &str, tinta: &str| {
            let _ = writeln!(
                s,
                "<text class=\"d-texto d-valor{classe}\" x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"{MONO}\" font-weight=\"600\" fill=\"{tinta}\">{}</text>",
                n(cx),
                n(cy + 4.5),
                xml(t)
            );
        };
        for p in &self.pecas {
            match p {
                Peca::Moldura {
                    x,
                    y,
                    largura,
                    altura,
                    abertura,
                } => {
                    let _ = writeln!(
                        s,
                        "<path class=\"d-moldura\" d=\"{}\" fill=\"none\" stroke=\"{MOLDURA}\" stroke-width=\"1.5\" stroke-linecap=\"round\"/>",
                        caminho_moldura(*x, *y, *largura, *altura, abertura)
                    );
                }
                Peca::Caixa {
                    x,
                    y,
                    largura,
                    altura,
                    texto,
                    marcas,
                    tipo,
                } => {
                    let (cx, cy) = (x + largura / 2.0, y + altura / 2.0);
                    let caixa = |s: &mut String,
                                 classe: &str,
                                 fundo: &str,
                                 borda: &str,
                                 extra: &str| {
                        let _ = writeln!(
                            s,
                            "<rect class=\"{classe}\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{fundo}\" stroke=\"{borda}\" stroke-width=\"1.2\"{extra}/>",
                            n(*x),
                            n(*y),
                            n(*largura),
                            n(*altura),
                            n(RAIO)
                        );
                    };
                    match (tipo, marcas.last()) {
                        (TipoCaixa::Etiqueta, _) => {
                            let _ = writeln!(
                                s,
                                "<rect class=\"d-etiqueta\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"4\" fill=\"{FUNDO}\"/>",
                                n(*x),
                                n(*y),
                                n(*largura),
                                n(*altura)
                            );
                            let _ = writeln!(
                                s,
                                "<text class=\"d-texto d-pequeno\" x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"11\" fill=\"{CINZA}\">{}</text>",
                                n(cx),
                                n(cy + 4.0),
                                xml(texto)
                            );
                        }
                        (TipoCaixa::Ponteiro, _) => {
                            caixa(&mut s, "d-caixa", CAIXA, CONTORNO, "");
                            let _ = writeln!(
                                s,
                                "<circle class=\"d-ponto\" cx=\"{}\" cy=\"{}\" r=\"3\" fill=\"{LIGACAO}\"/>",
                                n(cx),
                                n(cy)
                            );
                        }
                        (_, Some(&i)) => {
                            let (classe, borda) = if *tipo == TipoCaixa::Livre {
                                ("d-destaque d-livre", " stroke-dasharray=\"4 3\"")
                            } else {
                                ("d-destaque", "")
                            };
                            caixa(&mut s, classe, cor(i), CONTORNO, borda);
                            if !texto.is_empty() {
                                valor(&mut s, cx, cy, texto, " d-sobre-destaque", TINTA);
                            }
                        }
                        (TipoCaixa::Livre, None) => {
                            caixa(
                                &mut s,
                                "d-livre",
                                "none",
                                MOLDURA,
                                " stroke-dasharray=\"4 3\"",
                            );
                        }
                        (TipoCaixa::Ativo, None) => {
                            caixa(&mut s, "d-ativo", ATIVO_FUNDO, ATIVO_BORDA, "");
                            if !texto.is_empty() {
                                valor(&mut s, cx, cy, texto, "", TINTA);
                            }
                        }
                        (TipoCaixa::Valor, None) => {
                            caixa(&mut s, "d-caixa", CAIXA, CONTORNO, "");
                            if !texto.is_empty() {
                                valor(&mut s, cx, cy, texto, "", TINTA);
                            }
                        }
                    }
                }
                Peca::Circulo {
                    cx,
                    cy,
                    r,
                    texto,
                    marcas,
                    cor: c,
                    ..
                } => {
                    let destaque = marcas.last().map(|&i| cor(i));
                    let (classe, fundo, borda, largura) = match (c, destaque) {
                        (Some(CorNo::Vermelho), Some(d)) => {
                            ("d-no-vermelho d-com-destaque", "#c0392b", d, 3.5)
                        }
                        (Some(CorNo::Preto), Some(d)) => {
                            ("d-no-preto d-com-destaque", "#222222", d, 3.5)
                        }
                        (Some(CorNo::Vermelho), None) => {
                            ("d-no-vermelho", "#c0392b", CONTORNO, 1.2)
                        }
                        (Some(CorNo::Preto), None) => ("d-no-preto", "#222222", CONTORNO, 1.2),
                        (None, Some(d)) => ("d-destaque", d, CONTORNO, 1.2),
                        (None, None) => ("d-caixa", CAIXA, CONTORNO, 1.2),
                    };
                    let _ = writeln!(
                        s,
                        "<circle class=\"{classe}\" cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{fundo}\" stroke=\"{borda}\" stroke-width=\"{}\"/>",
                        n(*cx),
                        n(*cy),
                        n(*r),
                        n(largura)
                    );
                    let (extra, tinta) = match (c, destaque) {
                        (Some(_), _) => (" d-claro", "#ffffff"),
                        (None, Some(_)) => (" d-sobre-destaque", TINTA),
                        (None, None) => ("", TINTA),
                    };
                    valor(&mut s, *cx, *cy, texto, extra, tinta);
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
                        Some(&i) => format!(
                            "class=\"d-linha-destaque\" stroke=\"{}\" stroke-width=\"3\"",
                            cor(i)
                        ),
                        None => {
                            format!("class=\"d-linha\" stroke=\"{LIGACAO}\" stroke-width=\"1.3\"")
                        }
                    };
                    let _ = writeln!(
                        s,
                        "<path {traco} d=\"{}\" fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{}{}/>",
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
                    ativo,
                } => {
                    let (classe, extra) = if *ativo {
                        (
                            "d-texto d-rotulo",
                            format!(" font-family=\"{MONO}\" font-size=\"12\" font-weight=\"500\" fill=\"{VERDE}\""),
                        )
                    } else if *pequeno {
                        (
                            "d-texto d-pequeno",
                            format!(" font-size=\"11\" fill=\"{CINZA}\""),
                        )
                    } else {
                        ("d-texto", String::new())
                    };
                    let ancora = if *ancora == "start" {
                        String::new()
                    } else {
                        format!(" text-anchor=\"{ancora}\"")
                    };
                    let _ = writeln!(
                        s,
                        "<text class=\"{classe}\" x=\"{}\" y=\"{}\"{ancora}{extra}>{}</text>",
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
            inferida: false,
            corpo,
            legenda: Vec::new(),
            porque: String::new(),
            campos: Vec::new(),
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

    /// Toda peça do SVG leva a classe que o tema pinta, e o fundo claro fixo
    /// é só o do arquivo solto: na tela ele fica transparente (d-fundo).
    #[test]
    fn svg_segue_o_tema_por_classes() {
        let d = desenho(Corpo::Pilha(vec![Elemento::novo("1"), Elemento::novo("2")]));
        let svg = d.em_svg();
        assert!(svg.contains("class=\"desenho-svg\""), "{svg}");
        assert!(svg.contains("<rect class=\"d-fundo\""), "{svg}");
        for linha in svg.lines().filter(|l| {
            l.starts_with("<rect")
                || l.starts_with("<text")
                || l.starts_with("<path")
                || l.starts_with("<circle")
        }) {
            assert!(
                linha.contains(" class=\"d-"),
                "peça sem classe do tema: {linha}"
            );
        }
        assert_eq!(
            svg.matches("class=\"d-ativo\"").count(),
            1,
            "o topo em verde: {svg}"
        );
        assert!(
            svg.contains("class=\"d-moldura\""),
            "o copo da pilha: {svg}"
        );
        assert!(svg.contains("← topo"), "{svg}");
    }

    #[test]
    fn fila_circular_marca_lugares_livres_e_a_volta() {
        let d = desenho(Corpo::FilaCircular {
            itens: vec![Elemento::novo(""), Elemento::novo("7"), Elemento::novo("8")],
            inicio: 1,
            quantidade: 2,
        });
        let svg = d.em_svg();
        assert_eq!(svg.matches("class=\"d-livre\"").count(), 1, "{svg}");
        assert_eq!(svg.matches("class=\"d-ativo\"").count(), 1, "{svg}");
        assert!(
            svg.contains("volta ao 0") && svg.contains(">frente<") && svg.contains(">fim<"),
            "{svg}"
        );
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
            uso: Usado::Nao,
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

    fn chaves_e_posicoes(c: &Cena) -> Vec<(String, f64)> {
        c.pecas
            .iter()
            .zip(&c.chaves)
            .filter_map(|(p, k)| match p {
                Peca::Caixa { x, .. } => Some((k.clone(), *x)),
                Peca::Circulo { cx, .. } => Some((k.clone(), *cx)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_troca_num_vetor_mantem_as_chaves_e_muda_os_lugares() {
        let itens = |xs: &[&str]| xs.iter().map(|t| Elemento::novo(*t)).collect::<Vec<_>>();
        let antes = montar(&desenho(Corpo::Vetor {
            itens: itens(&["3", "1", "3"]),
            indices: true,
        }));
        let depois = montar(&desenho(Corpo::Vetor {
            itens: itens(&["1", "3", "3"]),
            indices: true,
        }));
        let a = chaves_e_posicoes(&antes);
        let d = chaves_e_posicoes(&depois);
        let lugar = |v: &[(String, f64)], k: &str| v.iter().find(|(c, _)| c == k).unwrap().1;
        // o 1 foi para a primeira casa, o primeiro 3 para a segunda
        assert_eq!(lugar(&d, "v1#0"), lugar(&a, "v3#0"));
        assert_eq!(lugar(&d, "v3#0"), lugar(&a, "v1#0"));
        assert_eq!(lugar(&d, "v3#1"), lugar(&a, "v3#1"));
        // os índices embaixo ficam onde estão
        assert!(antes.chaves.contains(&"i0".to_string()));
    }

    #[test]
    fn chaves_unicas_mesmo_com_no_repetido_e_nos_por_objeto() {
        let mut a = Elemento::novo("7");
        a.id = Some(12);
        let mut b = Elemento::novo("7");
        b.id = Some(12);
        let c = montar(&desenho(Corpo::Lista {
            nos: vec![a, b],
            dupla: false,
            volta: None,
            inicio: "início".into(),
            fim: None,
            passeio: None,
        }));
        assert!(c.chaves.contains(&"o12".to_string()));
        assert!(c.chaves.contains(&"o12~1".to_string()));
        let mut vistas = std::collections::HashSet::new();
        assert!(
            c.chaves.iter().all(|k| vistas.insert(k.clone())),
            "{:?}",
            c.chaves
        );
        assert_eq!(c.chaves.len(), c.pecas.len());
    }

    #[test]
    fn empilhar_nao_muda_a_chave_de_quem_esta_embaixo() {
        let p1 = montar(&desenho(Corpo::Pilha(vec![Elemento::novo("a")])));
        let p2 = montar(&desenho(Corpo::Pilha(vec![
            Elemento::novo("a"),
            Elemento::novo("b"),
        ])));
        assert!(p1.chaves.contains(&"va#0".to_string()));
        assert!(p2.chaves.contains(&"va#0".to_string()) && p2.chaves.contains(&"vb#0".to_string()));
    }

    #[test]
    fn xml_escapa() {
        assert_eq!(xml("<a & \"b\">"), "&lt;a &amp; &quot;b&quot;&gt;");
    }

    /// Um valor comprido faz um círculo grande: ele cabe inteiro no quadro e não encosta no de baixo.
    #[test]
    fn arvore_com_valor_comprido_cabe_no_quadro() {
        let no = |t: &str, filhos: Vec<Option<usize>>| crate::desenho::No {
            uso_ligacao: Usado::Nao,
            el: Elemento::novo(t),
            filhos,
        };
        let svg = desenho(Corpo::Arvore(Arvore {
            nos: vec![
                no("Maria Aparecida da Silva", vec![Some(1), None]),
                no("Maria Aparecida de Souza", vec![None, None]),
            ],
            raizes: vec![0],
            binaria: true,
            do_passo: false,
        }))
        .em_svg();
        let numero = |trecho: &str, nome: &str| -> f64 {
            let r = &trecho[trecho.find(&format!(" {nome}=\"")).unwrap() + nome.len() + 3..];
            r[..r.find('"').unwrap()].parse().unwrap()
        };
        let altura = numero(&svg, "height");
        let circulos: Vec<(f64, f64)> = svg
            .split("<circle")
            .skip(1)
            .map(|c| (numero(c, "cy"), numero(c, "r")))
            .collect();
        assert_eq!(circulos.len(), 2, "{svg}");
        for (cy, r) in &circulos {
            assert!(*r >= largura_valor("Maria Aparecida da Silva") / 2.0);
            assert!(cy - r >= 0.0 && cy + r <= altura, "{svg}");
        }
        assert!(circulos[1].0 - circulos[0].0 >= circulos[0].1 + circulos[1].1);
    }
}
