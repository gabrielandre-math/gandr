//! Grafos guardados em dicionário, vetor, matriz ou lista de arestas, para o
//! painel do passo a passo: o editor reconhece a forma pelos valores (todo
//! vizinho também é chave) ou pelo nome da variável (`adj`, `grafo`), e a
//! frase ao lado do desenho diz como foi.
//!
//! O que acende vem de [`crate::UsosVistos`]: a chave lida do dicionário é o
//! vértice em uso, e a casa `k` do vetor de vizinhos de `A` é a aresta de `A`
//! para o vizinho `k`.

use std::collections::{HashMap, HashSet};

use gandr_diagnosticos::sem_acentos;

use super::extrair::{inteiro, sem_aspas, Ctx};
use super::reconhecer::TipoCampo;
use super::{Aresta, Corpo, Desenho, Elemento, Usado};
use crate::{Caixa, Txt, Visto};

/// Vértices desenhados de uma vez; num grafo maior, os do trecho em uso.
pub const MAXIMO_DE_VERTICES: usize = 40;

/// Mais letras do que isso não cabem em cima de uma ligação.
const NA_LIGACAO: usize = 18;

/// Começos de palavra que dizem que a variável guarda um grafo. Palavra
/// inteira: `paragrafos` e `adjetivos` não são grafos.
const DE_GRAFO: &[&str] = &[
    "adjacen", "grafo", "graph", "vizinh", "neighbo", "ligac", "conex", "aresta", "edges",
];
/// Começos de palavra de uma lista de arestas.
const DE_ARESTAS: &[&str] = &[
    "aresta", "edge", "ligac", "conex", "estrada", "mst", "geradora", "grafo",
];
/// Os que nunca chamam o grafo inteiro.
const SO_LIGACOES: &[&str] = &[
    "aresta", "edge", "ligac", "conex", "estrada", "mst", "geradora",
];
/// O campo de uma aresta que diz para onde ela vai.
const DESTINO: &[&str] = &[
    "destino",
    "para",
    "vizinho",
    "fim",
    "ate",
    "chegada",
    "alvo",
    "to",
    "dest",
    "target",
    "destination",
    "v",
    "b",
    "no",
    "vertice",
    "node",
];
/// O campo de uma aresta que diz de onde ela sai.
const ORIGEM: &[&str] = &[
    "origem", "de", "inicio", "saida", "partida", "from", "source", "src", "u", "a",
];
pub(super) const PESO: &[&str] = &[
    "peso",
    "custo",
    "distancia",
    "dist",
    "comprimento",
    "tempo",
    "valor",
    "weight",
    "cost",
    "w",
    "p",
    "km",
    "preco",
    "capacidade",
];
/// O campo com o nome dos vértices de uma matriz de adjacência.
const ROTULOS: &[&str] = &["rotulos", "nomes", "vertices", "cidades", "labels", "nos"];

pub(super) fn normal(s: &str) -> String {
    sem_acentos(s).to_lowercase().replace(['_', ' '], "")
}

/// Uma das palavras do último nome começa assim? `listaDeAdjacencia` e
/// `lista_adj` têm a palavra; `listaadj` também vale.
fn diz(nome: &str, comecos: &[&str]) -> bool {
    let ultimo = nome.rsplit('.').next().unwrap_or(nome);
    let mut palavras = String::new();
    for c in ultimo.chars() {
        if c.is_uppercase() || c == '_' {
            palavras.push(' ');
        }
        palavras.push(c);
    }
    let palavras = sem_acentos(&palavras.replace('_', " ")).to_lowercase();
    palavras.split_whitespace().any(|p| {
        comecos.iter().any(|c| p.starts_with(c))
            || comecos == DE_GRAFO && (p.ends_with("adj") || p == "rede" || p == "adjs")
    })
}

/// Uma variável que chega num vértice, ou a coleção que guarda vários.
#[derive(Debug, Clone)]
pub(super) struct Semente {
    pub colecao: Option<u64>,
    pub nome: String,
    pub espera: bool,
    pub vertices: Vec<u64>,
}

pub(super) struct RedeDeObjetos {
    pub id: u64,
    pub nomes: Vec<String>,
    pub espera: bool,
    pub desenho: Desenho,
    pub cobre: Vec<u64>,
}

/// O campo que dá nome a um vértice.
pub(super) const NOME_DO_VERTICE: &[&str] = &[
    "nome", "rotulo", "valor", "id", "chave", "dado", "cidade", "letra", "numero", "name", "label",
];

/// Um grafo lido dos valores do programa, antes de virar desenho.
#[derive(Default)]
pub(super) struct Rede {
    pub(super) vertices: Vec<Elemento>,
    /// O vértice de cada chave, pelo texto dela.
    pub(super) por_texto: HashMap<String, usize>,
    /// De, para, peso e o que o passo fez com cada uma.
    pub(super) arestas: Vec<(usize, usize, Option<String>, Usado)>,
    /// Os textos do objeto que faz a ligação (`leste`, `chave de ferro`),
    /// pelo vértice de onde ela sai e aquele em que chega.
    pub(super) escritos: HashMap<(usize, usize), Vec<String>>,
    /// De que vértice é cada coleção de vizinhos.
    pub(super) vizinhancas: HashMap<u64, usize>,
    /// O objeto que é uma ligação (a rua), e de onde ela sai e chega.
    pub(super) ligas: HashMap<u64, (usize, usize)>,
    /// O lugar do vizinho dentro do par `(vizinho, peso)`.
    pub(super) no_par: usize,
    /// Os vértices são os números de 0 a n - 1.
    pub(super) por_numero: bool,
    pub(super) porque: String,
    /// O código diz se cada ligação vai num sentido só.
    pub(super) dirigida: Option<bool>,
}

/// Uma aresta lida de um item: de onde sai (se o item diz), para onde e o peso.
type Lida<'a> = (Option<&'a Visto>, &'a Visto, Option<&'a Visto>);

impl<'a> Ctx<'a> {
    /// O texto que identifica um valor usado como chave: duas tuplas iguais
    /// são a mesma chave, mesmo sendo caixas diferentes.
    pub(super) fn texto_de_chave(&self, v: &Visto) -> String {
        match (v, self.caixa(v)) {
            (Visto::Simples { texto, .. }, _) => texto.clone(),
            (_, Some(Caixa::Tupla(xs))) => {
                let partes: Vec<String> = xs.iter().map(|x| self.texto_de_chave(x)).collect();
                format!("({})", partes.join(", "))
            }
            // dois registros com os mesmos valores também são a mesma chave
            (_, Some(Caixa::Objeto { classe, campos })) if self.classes.eh_registro(classe) => {
                let partes = campos.iter().map(|(_, x)| self.texto_de_chave(x));
                let partes: Vec<String> = partes.collect();
                format!("{classe}({})", partes.join(", "))
            }
            (Visto::Ref(id), _) => format!("#{id}"),
        }
    }

    /// O que o passo fez com a casa `k` do vetor `id`.
    pub(super) fn uso_da_casa(&self, id: u64, k: usize) -> Usado {
        let Some(m) = self.usos.and_then(|u| u.casas.get(&id)) else {
            return Usado::Nao;
        };
        if m.escritas.contains(&k) {
            Usado::Escrita
        } else if m.lidas.contains(&k) {
            Usado::Lida
        } else if m.passadas.contains(&k) {
            Usado::Passada
        } else {
            Usado::Nao
        }
    }

    /// O que o passo fez com cada chave do dicionário (ou valor do conjunto)
    /// `id`, pelo texto dela.
    pub(super) fn usos_das_chaves(&self, id: u64) -> HashMap<String, Usado> {
        let mut r: HashMap<String, Usado> = HashMap::new();
        let Some(m) = self.usos.and_then(|u| u.chaves.get(&id)) else {
            return r;
        };
        for (ks, uso) in [
            (&m.passadas, Usado::Passada),
            (&m.lidas, Usado::Lida),
            (&m.escritas, Usado::Escrita),
        ] {
            for k in ks {
                let e = r.entry(self.texto_de_chave(k)).or_default();
                *e = (*e).max(uso);
            }
        }
        r
    }

    pub(super) fn colecao(&self, v: &Visto) -> bool {
        matches!(
            self.caixa(v),
            Some(Caixa::Vetor(_) | Caixa::Conjunto(_) | Caixa::Dicionario(_))
        )
    }

    /// O grafo que o valor guarda, se guarda um. `nome` é como o programa o
    /// chama; `dona`, o objeto que o tem num campo.
    pub(super) fn grafo_de(&self, v: &Visto, nome: &str, dona: Option<u64>) -> Option<Desenho> {
        let Visto::Ref(id) = v else { return None };
        let sabido = diz(nome, DE_GRAFO) || self.de_classe_grafo(dona);
        let rede = match self.caixa(v)? {
            Caixa::Dicionario(xs) => self.rede_de_dicionario(*id, xs, sabido)?,
            // `arestas = [[0, 1], [0, 2]]`: cada linha é uma ligação
            Caixa::Vetor(xs) if diz(nome, &["aresta", "edge"]) && self.de_pares(xs) => return None,
            Caixa::Vetor(xs) if sabido && !xs.is_empty() && !self.quadrada(xs) => {
                self.rede_de_vetor(*id, xs)?
            }
            _ => return None,
        };
        Some(self.desenho_da_rede(*id, rede, dona))
    }

    /// O grafo de uma matriz de adjacência ou de uma lista de arestas, para
    /// mostrar junto com a grade.
    pub(super) fn grafo_da_grade(
        &self,
        v: &Visto,
        nome: &str,
        dona: Option<u64>,
    ) -> Option<Desenho> {
        let (Visto::Ref(id), Some(Caixa::Vetor(xs))) = (v, self.caixa(v)) else {
            return None;
        };
        let rede = if self.quadrada(xs) && !self.lista_quadrada(xs, nome) {
            if !self.de_classe_grafo(dona) && !diz(nome, DE_GRAFO) {
                return None;
            }
            self.rede_de_matriz(*id, xs, dona)?
        } else if diz(nome, DE_ARESTAS) {
            self.rede_de_arestas(*id, xs)?
        } else {
            return None;
        };
        let da_lista = rede.porque.starts_with("cada casa");
        let mut d = self.desenho_da_rede(*id, rede, dona);
        if let (true, Corpo::Grafo { vertices, .. }) = (self.cena && da_lista, &d.corpo) {
            d.pintura.chaves = super::cena::chaves_de("g", vertices);
            d.pintura.da_lista = true;
        }
        Some(d)
    }

    /// O objeto que guarda o campo é de uma classe `Grafo`?
    fn de_classe_grafo(&self, dona: Option<u64>) -> bool {
        match dona.and_then(|d| self.montao.get(&d)) {
            Some(Caixa::Objeto { classe, .. }) => {
                let c = normal(classe);
                c.starts_with("grafo") || c.contains("graph") || c.ends_with("grafo")
            }
            _ => false,
        }
    }

    /// Vetores ou tuplas de dois valores simples, todos.
    fn de_pares(&self, xs: &[Visto]) -> bool {
        xs.len() > 1
            && xs.iter().all(|x| match self.caixa(x) {
                Some(Caixa::Vetor(ys) | Caixa::Tupla(ys)) => {
                    ys.len() == 2 && ys.iter().all(|y| matches!(y, Visto::Simples { .. }))
                }
                _ => false,
            })
    }

    /// `n` vetores de `n` valores simples.
    pub(super) fn quadrada(&self, xs: &[Visto]) -> bool {
        xs.len() > 1
            && xs.iter().all(|x| match self.caixa(x) {
                Some(Caixa::Vetor(ys)) => {
                    ys.len() == xs.len() && ys.iter().all(|y| matches!(y, Visto::Simples { .. }))
                }
                _ => false,
            })
    }

    /// Duas ligações de dois números, ou três com o peso, têm tantas linhas
    /// quanto colunas, como uma matriz. Quem separa é o nome da variável, a
    /// diagonal da matriz, que é zero, e a ligação, que une dois vértices.
    fn lista_quadrada(&self, xs: &[Visto], nome: &str) -> bool {
        if !diz(nome, SO_LIGACOES) || !(2..=3).contains(&xs.len()) {
            return false;
        }
        let mut linhas: Vec<[i64; 3]> = Vec::new();
        for x in xs {
            let Some(Caixa::Vetor(ys)) = self.caixa(x) else {
                return false;
            };
            // vértice com nome: a lista não passa por matriz
            if matches!(ys[0], Visto::Simples { tipo: "texto", .. }) {
                return true;
            }
            // só o peso pode ser quebrado
            let (Some(a), Some(b)) = (inteiro(&ys[0]), inteiro(&ys[1])) else {
                return false;
            };
            linhas.push([a, b, ys.get(2).and_then(inteiro).unwrap_or(1)]);
        }
        if linhas.iter().any(|l| l[0] == l[1]) {
            return false;
        }
        let cheia = linhas.iter().enumerate().any(|(k, l)| l[k] != 0);
        let torta = xs.len() == 2 && linhas[0][1] != linhas[1][0];
        cheia || torta || diz(nome, &["aresta", "edge"])
    }

    /// Lê um item de uma lista de vizinhos ou de arestas.
    fn aresta_lida(&self, x: &'a Visto, no_par: usize) -> Option<Lida<'a>> {
        match self.caixa(x) {
            Some(Caixa::Tupla(p) | Caixa::Vetor(p)) => match p.as_slice() {
                [a, b] if no_par == 0 => Some((None, a, Some(b))),
                [a, b] => Some((None, b, Some(a))),
                [a, b, p] => Some((Some(a), b, Some(p))),
                _ => None,
            },
            Some(Caixa::Objeto { campos, .. }) => {
                let achar = |nomes: &[&str]| {
                    nomes
                        .iter()
                        .find_map(|n| campos.iter().find(|(c, _)| normal(c) == *n).map(|(_, v)| v))
                };
                Some((achar(ORIGEM), achar(DESTINO)?, achar(PESO)))
            }
            _ => Some((None, x, None)),
        }
    }

    // ----- leituras --------------------------------------------------------------------

    fn rede_de_dicionario(&self, id: u64, xs: &'a [(Visto, Visto)], sabido: bool) -> Option<Rede> {
        if xs.iter().any(|(_, v)| !self.colecao(v)) || xs.is_empty() && !sabido {
            return None;
        }
        let mut r = Rede::default();
        let usos = self.usos_das_chaves(id);
        for (k, _) in xs {
            let i = self.vertice_da_rede(k, &mut r);
            r.vertices[i].uso = usos
                .get(&self.texto_de_chave(k))
                .copied()
                .unwrap_or_default();
        }
        let chaves = r.vertices.len();
        r.no_par = self.lugar_no_par(xs.iter().map(|(_, v)| v), &|v| {
            r.por_texto.contains_key(&self.texto_de_chave(v))
        });
        for (k, vs) in xs {
            if self.cena && self.de_tres_nomes(k, vs, &r) {
                return None;
            }
            let de = r.por_texto[&self.texto_de_chave(k)];
            self.ler_vizinhos(de, vs, &mut r)?;
        }
        // na dúvida, continua sendo um dicionário
        let laco = r.arestas.iter().any(|(a, b, ..)| a == b);
        if !sabido && (r.vertices.len() > chaves || r.arestas.is_empty() || chaves < 2 || laco) {
            return None;
        }
        r.porque = if r.vertices.len() > chaves || r.arestas.is_empty() {
            "pelo nome da variável"
        } else {
            "cada vizinho também é uma chave"
        }
        .into();
        Some(r)
    }

    /// Uma lista de três valores só é uma ligação quando sai desta chave e tem
    /// um peso no fim: `["Iris", "Joca", "Kely"]` são três nomes em ordem.
    fn de_tres_nomes(&self, chave: &Visto, itens: &'a Visto, r: &Rede) -> bool {
        let Some(Caixa::Vetor(ys)) = self.caixa(itens) else {
            return false;
        };
        ys.iter().any(|y| match self.caixa(y) {
            Some(Caixa::Vetor(p) | Caixa::Tupla(p)) if p.len() == 3 => {
                let peso = self.texto_de_chave(&p[2]);
                self.texto_de_chave(&p[0]) != self.texto_de_chave(chave)
                    || r.por_texto.contains_key(&peso)
            }
            _ => false,
        })
    }

    fn rede_de_vetor(&self, id: u64, xs: &'a [Visto]) -> Option<Rede> {
        if xs.iter().any(|x| !self.colecao(x)) {
            return None;
        }
        let mut r = Rede {
            por_numero: true,
            porque: "a casa i guarda os vizinhos de i".into(),
            ..Default::default()
        };
        for i in 0..xs.len() {
            let v = Visto::Simples {
                texto: i.to_string(),
                tipo: "inteiro",
            };
            self.vertice_da_rede(&v, &mut r);
            r.vertices[i].uso = self.uso_da_casa(id, i);
        }
        r.no_par = self.lugar_no_par(xs.iter(), &|v| {
            r.por_texto.contains_key(&self.texto_de_chave(v))
        });
        for (de, vs) in xs.iter().enumerate() {
            self.ler_vizinhos(de, vs, &mut r)?;
        }
        (r.vertices.len() == xs.len()).then_some(r)
    }

    /// Nos pares, o vizinho vem primeiro ou o peso vem primeiro?
    fn lugar_no_par(
        &self,
        colecoes: impl Iterator<Item = &'a Visto>,
        vertice: &dyn Fn(&Visto) -> bool,
    ) -> usize {
        let mut votos = [0usize; 2];
        for c in colecoes {
            let Some(Caixa::Vetor(ys) | Caixa::Conjunto(ys)) = self.caixa(c) else {
                continue;
            };
            for y in ys {
                if let Some(Caixa::Tupla(p) | Caixa::Vetor(p)) = self.caixa(y) {
                    for (k, x) in p.iter().enumerate().take(2) {
                        votos[k] += usize::from(vertice(x));
                    }
                }
            }
        }
        usize::from(votos[1] > votos[0])
    }

    /// As arestas de `de` para cada vizinho da coleção; `None` se um item não
    /// pode ser um vizinho.
    fn ler_vizinhos(&self, de: usize, vs: &'a Visto, r: &mut Rede) -> Option<()> {
        let Visto::Ref(id) = vs else { return None };
        r.vizinhancas.insert(*id, de);
        match self.caixa(vs)? {
            Caixa::Vetor(ys) => {
                for (k, y) in ys.iter().enumerate() {
                    let (_, para, peso) = match self.caixa(y) {
                        // um vértice que é uma posição: `(linha, coluna)`
                        Some(Caixa::Tupla(_))
                            if r.por_texto.contains_key(&self.texto_de_chave(y)) =>
                        {
                            (None, y, None)
                        }
                        _ => self.aresta_lida(y, r.no_par)?,
                    };
                    self.por_aresta(de, para, peso, self.uso_da_casa(*id, k), r)?;
                }
            }
            Caixa::Conjunto(ys) => {
                let usos = self.usos_das_chaves(*id);
                for y in ys {
                    let uso = usos.get(&self.texto_de_chave(y)).copied();
                    self.por_aresta(de, y, None, uso.unwrap_or_default(), r)?;
                }
            }
            Caixa::Dicionario(ys) => {
                let usos = self.usos_das_chaves(*id);
                for (y, p) in ys {
                    if self.colecao(p) {
                        return None;
                    }
                    let uso = usos.get(&self.texto_de_chave(y)).copied();
                    self.por_aresta(de, y, Some(p), uso.unwrap_or_default(), r)?;
                }
            }
            _ => return None,
        }
        Some(())
    }

    fn por_aresta(
        &self,
        de: usize,
        para: &Visto,
        peso: Option<&Visto>,
        uso: Usado,
        r: &mut Rede,
    ) -> Option<()> {
        if self.colecao(para) || matches!(para, Visto::Simples { tipo, .. } if *tipo == "nulo") {
            return None;
        }
        if r.por_numero && !r.por_texto.contains_key(&self.texto_de_chave(para)) {
            return None;
        }
        let i = self.vertice_da_rede(para, r);
        r.arestas.push((de, i, peso.map(|p| self.resumo(p)), uso));
        Some(())
    }

    pub(super) fn vertice_da_rede(&self, v: &Visto, r: &mut Rede) -> usize {
        let t = self.texto_de_chave(v);
        if let Some(&i) = r.por_texto.get(&t) {
            return i;
        }
        let objeto = matches!(self.caixa(v), Some(Caixa::Objeto { .. }));
        r.vertices.push(Elemento {
            texto: sem_aspas(&self.resumo(v)),
            id: match v {
                Visto::Ref(id) if objeto => Some(*id),
                _ => None,
            },
            ..Default::default()
        });
        r.por_texto.insert(t, r.vertices.len() - 1);
        r.vertices.len() - 1
    }

    fn rede_de_matriz(&self, id: u64, xs: &'a [Visto], dona: Option<u64>) -> Option<Rede> {
        let mut r = Rede {
            por_numero: true,
            porque: "a casa da linha i e da coluna j liga i a j".into(),
            ..Default::default()
        };
        let rotulos = dona.and_then(|d| self.rotulos_de(d, xs.len()));
        for i in 0..xs.len() {
            let v = Visto::Simples {
                texto: i.to_string(),
                tipo: "inteiro",
            };
            self.vertice_da_rede(&v, &mut r);
            if let Some(t) = rotulos.as_ref().and_then(|r| r.get(i)) {
                r.vertices[i].texto = t.clone();
            }
            r.vertices[i].uso = self.uso_da_casa(id, i);
        }
        for (de, linha) in xs.iter().enumerate() {
            let (Visto::Ref(l), Some(Caixa::Vetor(ys))) = (linha, self.caixa(linha)) else {
                return None;
            };
            r.vizinhancas.insert(*l, de);
            for (para, y) in ys.iter().enumerate() {
                let Visto::Simples { texto, tipo } = y else {
                    return None;
                };
                if !matches!(*tipo, "inteiro" | "real" | "lógico" | "nulo") {
                    return None;
                }
                if !liga(texto) {
                    continue;
                }
                let peso = (*tipo != "lógico").then(|| texto.clone());
                r.arestas.push((de, para, peso, self.uso_da_casa(*l, para)));
            }
        }
        Some(r)
    }

    /// Os nomes dos `n` vértices, se o objeto os guarda num vetor de textos.
    pub(super) fn rotulos_de(&self, dona: u64, n: usize) -> Option<Vec<String>> {
        let Some(Caixa::Objeto { campos, .. }) = self.montao.get(&dona).copied() else {
            return None;
        };
        campos.iter().find_map(|(c, v)| match self.caixa(v) {
            Some(Caixa::Vetor(ys)) if ys.len() == n && ROTULOS.contains(&normal(c).as_str()) => ys
                .iter()
                .map(|y| match y {
                    Visto::Simples { texto, tipo } if *tipo == "texto" => Some(sem_aspas(texto)),
                    _ => None,
                })
                .collect(),
            _ => None,
        })
    }

    /// `[("A", "B", 4), ...]`, ou objetos com origem, destino e peso.
    fn rede_de_arestas(&self, id: u64, xs: &'a [Visto]) -> Option<Rede> {
        let mut lidas: Vec<(&Visto, &Visto, Option<&Visto>)> = Vec::new();
        for x in xs {
            lidas.push(match (self.caixa(x)?, self.aresta_lida(x, 0)?) {
                (Caixa::Tupla(_) | Caixa::Vetor(_), (None, a, Some(b))) => (a, b, None),
                (_, (Some(a), b, p)) => (a, b, p),
                _ => return None,
            });
        }
        if lidas.is_empty()
            || lidas
                .iter()
                .any(|(a, b, _)| self.colecao(a) || self.colecao(b))
        {
            return None;
        }
        let mut r = Rede {
            porque: "cada casa é uma aresta".into(),
            por_numero: lidas
                .iter()
                .all(|(a, _, _)| matches!(a, Visto::Simples { tipo, .. } if *tipo == "inteiro")),
            ..Default::default()
        };
        // em ordem de nome: ordenar a lista não muda o desenho de lugar
        let mut nomes: Vec<&Visto> = lidas.iter().flat_map(|(a, b, _)| [*a, *b]).collect();
        nomes.sort_by_cached_key(|v| {
            let t = self.texto_de_chave(v);
            (t.parse::<i64>().unwrap_or(0), t)
        });
        for v in nomes {
            self.vertice_da_rede(v, &mut r);
        }
        for (k, (a, b, p)) in lidas.into_iter().enumerate() {
            let de = self.vertice_da_rede(a, &mut r);
            let para = self.vertice_da_rede(b, &mut r);
            let peso = p.map(|p| self.resumo(p));
            r.arestas.push((de, para, peso, self.uso_da_casa(id, k)));
        }
        Some(r)
    }

    // ----- vértices que são objetos ------------------------------------------------------

    /// A classe declara um campo do tipo `outra` (o `destino` de uma aresta)?
    fn aponta_para(&self, classe: &str, outra: &str) -> bool {
        self.classes.campos_vazios(classe).iter().any(|(c, _)| {
            matches!(self.classes.tipo(classe, c), Some(TipoCampo::Classe(t)) if self.classes.aparentadas(outra, t))
        })
    }

    /// Os objetos da classe `item`, guardados numa lista de `vertice`, ligam um
    /// vértice a outro? `Livro` diz com que `Leitor` está, e o leitor guarda os
    /// livros dele: o livro volta para quem o guarda, não leva a outro leitor.
    fn liga_vertices(&self, vertice: &str, item: &str) -> bool {
        if !self.cena {
            return true;
        }
        let chave = (vertice.to_string(), item.to_string());
        if let Some(&r) = self.associacoes.borrow().get(&chave) {
            return r;
        }
        let (mut volta, mut segue) = (false, false);
        for (id, c) in &self.montao {
            let Caixa::Objeto { classe, campos } = c else {
                continue;
            };
            if **classe != *vertice {
                continue;
            }
            let itens = campos.iter().filter_map(|(_, v)| match self.caixa(v) {
                Some(Caixa::Vetor(ys)) => Some(ys),
                _ => None,
            });
            for y in itens.flatten() {
                let Some(Caixa::Objeto { classe: e, campos }) = self.caixa(y) else {
                    continue;
                };
                if **e != *item {
                    continue;
                }
                for (_, v) in campos {
                    let Visto::Ref(i) = v else { continue };
                    if matches!(self.caixa(v), Some(Caixa::Objeto { classe: k, .. }) if self.classes.aparentadas(vertice, k))
                    {
                        volta |= i == id;
                        segue |= i != id;
                    }
                }
            }
        }
        // com as listas ainda vazias, quem decide é a classe: uma ligação não
        // guarda uma lista nem um nome, e não troca de destino
        let de_ligacao = || {
            self.classes
                .campos_vazios(item)
                .iter()
                .all(|(c, _)| match self.classes.tipo(item, c) {
                    Some(TipoCampo::Vetor(_) | TipoCampo::Dicionario(_)) => false,
                    Some(TipoCampo::Classe(t)) if self.classes.aparentadas(vertice, t) => {
                        !self.classes.indicios.muda(item, c)
                    }
                    _ => {
                        !NOME_DO_VERTICE[..1].contains(&normal(c).as_str()) && normal(c) != "titulo"
                    }
                })
        };
        let r = segue || !volta && de_ligacao();
        self.associacoes.borrow_mut().insert(chave, r);
        r
    }

    /// O campo com as arestas do vértice `id`: uma lista de objetos que
    /// guardam outro vértice da mesma família.
    fn campo_das_arestas(&self, id: u64) -> Option<(&'a Txt, u64, &'a [Visto])> {
        let Some(Caixa::Objeto { classe, campos }) = self.montao.get(&id).copied() else {
            return None;
        };
        campos.iter().find_map(|(c, v)| {
            let (Visto::Ref(lista), Some(Caixa::Vetor(ys))) = (v, self.caixa(v)) else {
                return None;
            };
            let declarada = match self.classes.tipo(classe, c) {
                Some(TipoCampo::Vetor(t)) => match &**t {
                    TipoCampo::Classe(e) => {
                        !self.classes.aparentadas(classe, e)
                            && self.aponta_para(e, classe)
                            && self.liga_vertices(classe, e)
                    }
                    _ => false,
                },
                _ => false,
            };
            (declarada
                || !ys.is_empty()
                    && ys
                        .iter()
                        .all(|y| self.destino_do_objeto(y, classe).is_some()))
            .then_some((c, *lista, ys.as_slice()))
        })
    }

    /// Um vértice de grafo com as arestas em objetos próprios?
    pub(super) fn eh_vertice_com_arestas(&self, id: u64) -> bool {
        self.campo_das_arestas(id).is_some()
    }

    /// Para onde vai a aresta guardada no objeto, e o peso dela.
    fn destino_do_objeto(&self, x: &'a Visto, classe: &str) -> Option<(u64, Option<&'a Visto>)> {
        let Some(Caixa::Objeto { classe: e, campos }) = self.caixa(x) else {
            return None;
        };
        if self.classes.aparentadas(classe, e) || !self.liga_vertices(classe, e) {
            return None;
        }
        let vertices: Vec<(String, u64)> = campos
            .iter()
            .filter_map(|(c, v)| match (v, self.caixa(v)) {
                (Visto::Ref(i), Some(Caixa::Objeto { classe: k, .. }))
                    if self.classes.aparentadas(classe, k) =>
                {
                    Some((normal(c), *i))
                }
                _ => None,
            })
            .collect();
        let nomeado = DESTINO
            .iter()
            .find_map(|n| vertices.iter().find(|(c, _)| c == n));
        let destino = nomeado.or(vertices.last())?.1;
        let peso = PESO
            .iter()
            .find_map(|n| campos.iter().find(|(c, _)| normal(c) == *n))
            .or_else(|| {
                campos.iter().find(|(_, v)| {
                    matches!(v, Visto::Simples { tipo, .. } if matches!(*tipo, "inteiro" | "real"))
                })
            });
        Some((destino, peso.map(|(_, v)| v)))
    }

    /// O que o objeto no meio de dois vértices tem escrito, na ordem da
    /// classe: o lado de uma porta e a chave que ela pede.
    fn textos_da_ligacao(&self, x: &Visto) -> Vec<String> {
        let Some(Caixa::Objeto { campos, .. }) = self.caixa(x).filter(|_| self.cena) else {
            return Vec::new();
        };
        let curto = |t: &String| (1..=NA_LIGACAO).contains(&t.chars().count());
        campos
            .iter()
            .filter(|(_, v)| matches!(v, Visto::Simples { tipo: "texto", .. }))
            .map(|(_, v)| sem_aspas(&self.resumo(v)))
            .filter(curto)
            .collect()
    }

    /// A coleção guarda os vértices de um grafo? Pelo nome dela (`vertices`,
    /// `nos`) ou pela classe que a tem; uma `fila` de nós continua um vetor.
    pub(super) fn vertices_da_colecao(&self, v: &Visto, nome: &str, dona: Option<u64>) -> Vec<u64> {
        if !self.de_classe_grafo(dona)
            && !diz(nome, &["vertic", "nos", "nodos", "node", "grafo", "graph"])
        {
            return Vec::new();
        }
        let itens: Vec<&Visto> = match self.caixa(v) {
            Some(Caixa::Vetor(xs) | Caixa::Conjunto(xs)) => xs.iter().collect(),
            Some(Caixa::Dicionario(xs)) => xs.iter().map(|(_, x)| x).collect(),
            _ => return Vec::new(),
        };
        let ids: Option<Vec<u64>> = itens
            .iter()
            .map(|x| match (x, self.caixa(x)) {
                (Visto::Ref(i), Some(Caixa::Objeto { .. })) => Some(*i),
                _ => None,
            })
            .collect();
        ids.filter(|ids| {
            ids.iter().any(|&i| {
                self.eh_vertice_com_arestas(i)
                    || self.papeis_de(i).is_some_and(|p| {
                        p.filhos
                            .iter()
                            .any(|c| diz(c, DE_GRAFO) || normal(c) == "amigos")
                    })
            })
        })
        .unwrap_or_default()
    }

    /// Os grafos de vértices com arestas em objetos, a partir das coleções e
    /// das variáveis que chegam neles. Cada um vem com quem o guarda.
    pub(super) fn redes_de_objetos(&self, sementes: &[Semente]) -> Vec<RedeDeObjetos> {
        let mut saida: Vec<RedeDeObjetos> = Vec::new();
        let mut postos: HashSet<u64> = HashSet::new();
        // no modo de assistir, os vértices de uma classe ficam num desenho só,
        // desde que nascem soltos até o programa ligar um no outro
        let juntas = match self.cena {
            true => self.juntar_sementes(sementes),
            false => sementes.to_vec(),
        };
        // as coleções primeiro: elas dizem a ordem dos vértices
        let mut ordem: Vec<&Semente> = juntas.iter().collect();
        ordem.sort_by_key(|s| (s.colecao.is_none(), s.espera));
        for s in ordem {
            if s.vertices.iter().all(|v| postos.contains(v)) {
                continue;
            }
            let mut fila: Vec<u64> = s.vertices.clone();
            let mut k = 0;
            while k < fila.len() {
                let id = fila[k];
                k += 1;
                let Some(Caixa::Objeto { classe, .. }) = self.montao.get(&id).copied() else {
                    continue;
                };
                for y in self
                    .campo_das_arestas(id)
                    .into_iter()
                    .flat_map(|(_, _, ys)| ys)
                {
                    if let Some((d, _)) = self.destino_do_objeto(y, classe) {
                        if !fila.contains(&d) {
                            fila.push(d);
                        }
                    }
                }
            }
            postos.extend(&fila);
            let mut r = Rede::default();
            let mut cobre = fila.clone();
            for &id in &fila {
                let i = self.vertice_da_rede(&Visto::Ref(id), &mut r);
                r.vertices[i] = self.vertice_objeto(id);
            }
            let mut campo = None;
            for (de, &id) in fila.iter().enumerate() {
                let Some(Caixa::Objeto { classe, .. }) = self.montao.get(&id).copied() else {
                    continue;
                };
                let Some((c, lista, ys)) = self.campo_das_arestas(id) else {
                    continue;
                };
                campo = campo.or(Some(c));
                cobre.push(lista);
                r.vizinhancas.insert(lista, de);
                for (k, y) in ys.iter().enumerate() {
                    if let Visto::Ref(i) = y {
                        cobre.push(*i);
                    }
                    if let Some((d, peso)) = self.destino_do_objeto(y, classe) {
                        let para = r.por_texto[&format!("#{d}")];
                        let peso = peso.map(|p| self.resumo(p));
                        let ditos = self.textos_da_ligacao(y);
                        r.escritos.entry((de, para)).or_default().extend(ditos);
                        r.arestas.push((de, para, peso, self.uso_da_casa(lista, k)));
                    }
                }
            }
            r.porque = campo
                .map(|c| format!("ligação por `{c}`"))
                .unwrap_or_default();
            for s in sementes {
                if s.colecao.is_none() && !s.espera && s.nome != "isto" {
                    for v in &s.vertices {
                        if let Some(&i) = r.por_texto.get(&format!("#{v}")) {
                            r.vertices[i].nomes.push(Txt::from(s.nome.as_str()));
                        }
                    }
                }
            }
            let mut id = s.colecao.unwrap_or(fila[0]);
            if let (true, Some(Caixa::Objeto { classe, .. })) =
                (self.cena, self.montao.get(&fila[0]).copied())
            {
                let da_classe = super::ligados::numero_da_familia(classe);
                if !saida.iter().any(|x: &RedeDeObjetos| x.id == da_classe) {
                    id = da_classe;
                }
            }
            cobre.extend(s.colecao);
            let mut desenho = self.desenho_da_rede(id, r, None);
            if let Some(Caixa::Objeto { classe, .. }) = self.montao.get(&fila[0]).copied() {
                desenho.titulo = classe.to_string();
            }
            if self.cena {
                desenho.pintura = self.pintura_dos_nos(&desenho);
            }
            saida.push(RedeDeObjetos {
                id,
                nomes: s.colecao.map(|_| s.nome.clone()).into_iter().collect(),
                espera: s.espera,
                desenho,
                cobre,
            });
        }
        saida
    }

    /// Uma semente por classe de vértice, com a coleção que os guarda (se há)
    /// na frente.
    fn juntar_sementes(&self, sementes: &[Semente]) -> Vec<Semente> {
        let classe = |s: &Semente| match s.vertices.first().and_then(|v| self.montao.get(v)) {
            Some(Caixa::Objeto { classe, .. }) => Some(classe.clone()),
            _ => None,
        };
        let mut r: Vec<Semente> = Vec::new();
        let mut ordem: Vec<&Semente> = sementes.iter().collect();
        ordem.sort_by_key(|s| s.colecao.is_none());
        for s in ordem {
            let mesma = r.iter_mut().find(|x| {
                (s.colecao.is_none() || x.vertices.iter().any(|v| s.vertices.contains(v)))
                    && classe(x) == classe(s)
            });
            match mesma {
                Some(x) => {
                    for v in &s.vertices {
                        if !x.vertices.contains(v) {
                            x.vertices.push(*v);
                        }
                    }
                    x.espera &= s.espera;
                }
                None => r.push(s.clone()),
            }
        }
        // a ordem em que nasceram: o desenho não muda quando a coleção aparece
        for s in &mut r {
            s.vertices.sort_unstable();
        }
        r
    }

    pub(super) fn vertice_objeto(&self, id: u64) -> Elemento {
        let mut e = Elemento {
            id: Some(id),
            ..Default::default()
        };
        let Some(Caixa::Objeto { classe, campos }) = self.montao.get(&id).copied() else {
            return e;
        };
        let simples = |v: &Visto| matches!(v, Visto::Simples { tipo, .. } if !matches!(*tipo, "nulo" | "lógico"));
        let valor = NOME_DO_VERTICE
            .iter()
            .find_map(|n| campos.iter().find(|(c, v)| normal(c) == *n && simples(v)))
            .or_else(|| campos.iter().find(|(_, v)| simples(v)));
        e.texto = valor.map_or_else(|| classe.to_string(), |(_, v)| sem_aspas(&self.resumo(v)));
        if self.cena && self.classes.conhece(classe) {
            if let Some(c) = self.montao.get(&id) {
                let fora: Vec<&str> = valor.iter().map(|(c, _)| &**c).collect();
                self.etiquetar(&mut e, c, &fora, true);
            }
        }
        let Some(u) = self.usos else { return e };
        if u.objetos.passadas.contains(&id) {
            e.uso = Usado::Passada;
        }
        for (_, escrita) in u.campos.get(&id).into_iter().flatten() {
            e.uso = e.uso.max(if *escrita {
                Usado::Escrita
            } else {
                Usado::Lida
            });
        }
        e
    }

    // ----- do grafo lido ao desenho ----------------------------------------------------

    pub(super) fn desenho_da_rede(&self, id: u64, mut r: Rede, dona: Option<u64>) -> Desenho {
        let da_lista = r.porque.starts_with("cada casa");
        // o objeto diz se o grafo é dirigido
        let dirigido = dona.and_then(|d| {
            let c = self.montao.get(&d).copied()?;
            ["dirigido", "direcionado", "orientado", "directed"]
                .iter()
                .find_map(|n| self.campo(c, n))
                .and_then(|v| match v {
                    Visto::Simples { texto, .. } => match texto.as_str() {
                        "verdadeiro" => Some(true),
                        "falso" => Some(false),
                        _ => None,
                    },
                    _ => None,
                })
        });
        let um = |p: &Option<String>| matches!(p.as_deref(), None | Some("1" | "1.0"));
        if r.arestas.iter().all(|(_, _, p, _)| um(p)) {
            for a in &mut r.arestas {
                a.2 = None;
            }
        }
        for (_, _, p, _) in &mut r.arestas {
            // `4.0` numa matriz de reais é o peso 4
            if let Some(t) = p.as_mut().filter(|t| t.ends_with(".0")) {
                t.truncate(t.len() - 2);
            }
        }
        let ida: HashSet<(usize, usize, &Option<String>)> =
            r.arestas.iter().map(|(a, b, p, _)| (*a, *b, p)).collect();
        let simetrico = r
            .arestas
            .iter()
            .all(|(a, b, p, _)| ida.contains(&(*b, *a, p)));
        // numa lista de arestas cada uma aparece uma vez só: sem direção
        let dirigido = r.dirigida.or(dirigido).unwrap_or(!simetrico && !da_lista);
        self.o_que_a_volta_olha(id, dona, dirigido, &mut r);
        // olhar uma aresta é usar o vértice de onde ela sai
        if !da_lista {
            for (de, _, _, uso) in &r.arestas {
                if *uso == Usado::Lida {
                    r.vertices[*de].uso = r.vertices[*de].uso.max(Usado::Lida);
                }
            }
        }
        let nomes = self.nomes_da_rede(id, dona, &r);
        for (i, nome) in nomes {
            if !r.vertices[i].nomes.contains(&nome) {
                r.vertices[i].nomes.push(nome);
            }
        }
        let mut arestas: Vec<Aresta> = Vec::new();
        let mut postas: HashMap<(usize, usize), usize> = HashMap::new();
        for (de, para, peso, uso) in r.arestas {
            let par = if dirigido {
                (de, para)
            } else {
                (de.min(para), de.max(para))
            };
            if let Some(&i) = postas.get(&par) {
                let a = &mut arestas[i];
                a.dupla |= a.de != de;
                if uso > a.uso || uso == a.uso && uso == Usado::Lida {
                    // a chave da aresta não muda; quem olha é o vértice aceso
                    a.uso = uso;
                }
                if a.peso != peso {
                    if let (Some(p), Some(q)) = (a.peso.as_mut(), &peso) {
                        if !p.split(", ").any(|x| x == q) {
                            p.push_str(", ");
                            p.push_str(q);
                        }
                    }
                }
                continue;
            }
            postas.insert(par, arestas.len());
            arestas.push(Aresta {
                de,
                para,
                peso,
                pontas: Default::default(),
                marcas: Vec::new(),
                dupla: false,
                uso,
            });
        }
        // o texto igual dos dois lados é da ligação; o que muda é de quem sai
        for a in &mut arestas {
            let [ida, mut volta] = [(a.de, a.para), (a.para, a.de)].map(|par| {
                let ditos = r.escritos.get(&par).filter(|_| !dirigido || par.0 == a.de);
                ditos.cloned().unwrap_or_default()
            });
            let (seus, comuns): (Vec<_>, Vec<_>) = ida
                .into_iter()
                .partition(|t| !volta.is_empty() && !volta.contains(t));
            volta.retain(|t| !comuns.contains(t));
            a.pontas = [seus, volta].map(|xs| xs.join(", "));
            if !comuns.is_empty() {
                a.peso = Some(
                    comuns
                        .into_iter()
                        .chain(a.peso.take())
                        .collect::<Vec<_>>()
                        .join(", "),
                );
            }
        }
        let titulo = match dona.and_then(|d| self.montao.get(&d).copied()) {
            Some(Caixa::Objeto { classe, .. }) => classe.to_string(),
            _ => "grafo".into(),
        };
        if r.vertices.len() > MAXIMO_DE_VERTICES {
            r.porque = format!(
                "{}, {MAXIMO_DE_VERTICES} dos {} vértices",
                r.porque,
                r.vertices.len()
            );
        }
        for v in &mut r.vertices {
            tirar_repetidos(v);
        }
        let (vertices, arestas) = recortar(r.vertices, arestas);
        Desenho {
            forma: "grafo",
            titulo,
            id: Some(id),
            inferida: true,
            corpo: Corpo::Grafo {
                vertices,
                arestas,
                dirigido,
            },
            legenda: self.legenda.clone(),
            porque: r.porque,
            campos: Vec::new(),
            pintura: Default::default(),
        }
    }

    /// `para x em grafo[atual]` (ou em `g.vizinhos(atual)`): enquanto o laço
    /// está nesse `x`, a aresta de `atual` para `x` é a que o programa olha.
    fn o_que_a_volta_olha(&self, id: u64, dona: Option<u64>, dirigido: bool, r: &mut Rede) {
        for v in self.usos.into_iter().flat_map(|u| &u.voltas) {
            let Some(sobre) = v.sobre else { continue };
            let de = match (&v.chave, r.vizinhancas.get(&sobre)) {
                (Some(k), _) if sobre == id || Some(sobre) == dona => {
                    r.por_texto.get(&self.chave_da_rede(k, r)).copied()
                }
                (None, Some(i)) => Some(*i),
                _ => None,
            };
            let vizinho = v
                .nomes
                .iter()
                .find_map(|(k, _, x)| match (k, self.caixa(x)) {
                    (Some(k), _) => (*k == r.no_par).then_some(x),
                    (None, Some(Caixa::Tupla(p)))
                        if !r.por_texto.contains_key(&self.texto_de_chave(x)) =>
                    {
                        p.get(r.no_par)
                    }
                    (None, Some(Caixa::Objeto { .. })) => self.aresta_lida_do(x),
                    (None, _) => Some(x),
                });
            let para = vizinho.and_then(|x| r.por_texto.get(&self.chave_da_rede(x, r)).copied());
            let (Some(de), Some(para)) = (de, para) else {
                continue;
            };
            let achada = r
                .arestas
                .iter_mut()
                .find(|a| a.0 == de && a.1 == para)
                .map(|a| &mut a.3);
            let achada = match achada {
                Some(u) => Some(u),
                None if !dirigido => r
                    .arestas
                    .iter_mut()
                    .find(|a| a.0 == para && a.1 == de)
                    .map(|a| &mut a.3),
                None => None,
            };
            if let Some(uso) = achada {
                *uso = (*uso).max(Usado::Lida);
            }
        }
    }

    fn aresta_lida_do<'v>(&self, x: &'v Visto) -> Option<&'v Visto>
    where
        'a: 'v,
    {
        let Some(Caixa::Objeto { campos, .. }) = self.caixa(x) else {
            return None;
        };
        DESTINO
            .iter()
            .find_map(|n| campos.iter().find(|(c, _)| normal(c) == *n))
            .map(|(_, v)| v)
    }

    /// A chave de um valor nesta rede: numa matriz com rótulos, `"B"` também
    /// é o vértice 1.
    fn chave_da_rede(&self, v: &Visto, r: &Rede) -> String {
        let t = self.texto_de_chave(v);
        if r.por_numero && !r.por_texto.contains_key(&t) {
            let nome = sem_aspas(&t);
            if let Some(i) = r.vertices.iter().position(|e| e.texto == nome) {
                return i.to_string();
            }
        }
        t
    }

    /// As variáveis que guardam um vértice agora. Com vértices de texto, basta
    /// a variável servir de chave em algum lugar; com números, só vale a que
    /// indexa este grafo ou um vetor com uma casa por vértice.
    fn nomes_da_rede(&self, id: u64, dona: Option<u64>, r: &Rede) -> Vec<(usize, Txt)> {
        let Some(u) = self.usos else {
            return Vec::new();
        };
        let n = r.vertices.len();
        let mut v: Vec<(usize, Txt)> = Vec::new();
        let mut por = |x: &Visto, nome: &Txt| {
            if let Some(&i) = r.por_texto.get(&self.chave_da_rede(x, r)) {
                if !v.iter().any(|(_, y)| y == nome) {
                    v.push((i, nome.clone()));
                }
            }
        };
        let daqui = |e: u64| e == id || Some(e) == dona || r.vizinhancas.contains_key(&e);
        let de_ligacoes = r.porque.starts_with("cada casa");
        for x in &u.nomeadas {
            // a posição numa lista de ligações é o número de uma ligação
            if de_ligacoes && x.estrutura == Some(id) {
                continue;
            }
            let numero = matches!(&x.valor, Visto::Simples { tipo, .. } if *tipo == "inteiro");
            let serve = !numero
                || x.estrutura.is_some_and(|e| {
                    daqui(e)
                        || match self.montao.get(&e) {
                            Some(Caixa::Vetor(ys)) => ys.len() == n,
                            Some(Caixa::Dicionario(_) | Caixa::Conjunto(_)) => true,
                            _ => false,
                        }
                });
            if serve {
                por(&x.valor, &x.nome);
            }
        }
        for volta in &u.voltas {
            let Some(sobre) = volta.sobre.filter(|s| daqui(*s)) else {
                continue;
            };
            let da_lista =
                sobre == id && volta.chave.is_none() && !r.porque.starts_with("cada viz");
            for (k, nome, x) in &volta.nomes {
                let serve = match k {
                    Some(k) if da_lista => *k < 2,
                    Some(k) => *k == r.no_par,
                    None => !da_lista || !r.por_numero,
                };
                if serve {
                    por(x, nome);
                }
            }
        }
        v
    }
}

/// Um valor da matriz que quer dizer "há uma aresta".
pub(super) fn liga(texto: &str) -> bool {
    match texto {
        "falso" | "nulo" | "infinito" | "inf" => false,
        "verdadeiro" => true,
        t => t
            .replace('_', "")
            .parse::<f64>()
            .is_ok_and(|x| x != 0.0 && x != -1.0 && x.abs() < 1e8),
    }
}

/// `ana` em cima do vértice Ana não diz nada de novo.
pub(super) fn tirar_repetidos(e: &mut Elemento) {
    let texto = normal(&e.texto);
    e.nomes.retain(|n| normal(n) != texto);
}

/// Num grafo grande, só o trecho em que o passo está: os vértices de 40 em
/// 40, e no fim quantos ficaram de fora.
pub(super) fn recortar(
    vertices: Vec<Elemento>,
    arestas: Vec<Aresta>,
) -> (Vec<Elemento>, Vec<Aresta>) {
    let n = vertices.len();
    if n <= MAXIMO_DE_VERTICES {
        return (vertices, arestas);
    }
    let em_uso = |uso: Usado| vertices.iter().position(|v| v.uso == uso);
    let foco = em_uso(Usado::Lida)
        .or_else(|| em_uso(Usado::Escrita))
        .or_else(|| vertices.iter().position(|v| !v.nomes.is_empty()))
        .unwrap_or(0);
    // o último trecho também vem cheio
    let de = (foco / MAXIMO_DE_VERTICES * MAXIMO_DE_VERTICES).min(n - MAXIMO_DE_VERTICES);
    let ate = de + MAXIMO_DE_VERTICES;
    let mut v: Vec<Elemento> = vertices[de..ate].to_vec();
    v.push(Elemento {
        texto: format!(
            "vértices {} a {} de {n}: mais {} fora do desenho",
            de + 1,
            ate,
            n - MAXIMO_DE_VERTICES
        ),
        resto: true,
        ..Default::default()
    });
    let arestas = arestas
        .into_iter()
        .filter(|a| (de..ate).contains(&a.de) && (de..ate).contains(&a.para))
        .map(|mut a| {
            a.de -= de;
            a.para -= de;
            a
        })
        .collect();
    (v, arestas)
}
