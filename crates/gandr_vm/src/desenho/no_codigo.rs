//! O desenho das estruturas que o código revela pelo uso (veja
//! [`indicios`](super::indicios)): o grafo guardado em matriz, em lista de
//! listas ou em lista de ligações, e a árvore guardada num vetor. Só o modo de
//! assistir usa; o painel do passo a passo segue os nomes, como sempre.

use std::collections::{HashMap, HashSet};

use super::cena::chaves_de;
use super::extrair::{sem_aspas, Ctx};
use super::indicios::{nome_da_funcao, Papel, Parte, RedeNoCodigo};
use super::redes::{liga, normal, Rede, NOME_DO_VERTICE, PESO};
use super::{Arvore, Corpo, Desenho, Elemento, No, Pintura, Usado};
use crate::{Caixa, Retrato, Txt, Visto};

/// Mais do que isto vira um novelo que ninguém segue.
const VERTICES: usize = 26;
const LIGACOES: usize = 70;
/// Nós da árvore de um vetor desenhados de uma vez: cinco andares.
const NOS: usize = 31;
/// Os nós de uma árvore em que os valores não andam têm um número próprio,
/// longe dos números dos objetos.
const DAS_CASAS: u64 = 1 << 42;

pub(super) type Papeis<'p> = HashMap<u64, Vec<&'p Papel>>;

/// As estruturas que falam dos mesmos vértices.
#[derive(Default)]
struct Companheiras {
    nomes: Option<Vec<String>>,
    /// Quem já foi visitado, pelo número ou pelo texto.
    vistos: Option<HashSet<String>>,
    /// De onde o programa chegou em cada vértice.
    pais: Option<Vec<(String, String)>>,
    /// Quantas casas elas têm.
    casas: usize,
}

fn inteiro(v: &Visto) -> Option<i64> {
    match v {
        Visto::Simples { texto, tipo } if *tipo == "inteiro" => texto.parse().ok(),
        _ => None,
    }
}

fn posicao(v: &Visto, n: usize) -> Option<usize> {
    inteiro(v)
        .and_then(|i| usize::try_from(i).ok())
        .filter(|i| *i < n)
}

fn eh_tipo(v: &Visto, qual: &str) -> bool {
    matches!(v, Visto::Simples { tipo, .. } if *tipo == qual)
}

fn numero(i: usize) -> Visto {
    Visto::Simples {
        texto: i.to_string(),
        tipo: "inteiro",
    }
}

impl<'a> Ctx<'a> {
    fn parte<'v>(&self, x: &'v Visto, p: &Parte) -> Option<&'v Visto>
    where
        'a: 'v,
    {
        match (p, self.caixa(x)) {
            (Parte::Inteiro, _) => Some(x),
            (Parte::Lugar(k), Some(Caixa::Tupla(xs) | Caixa::Vetor(xs))) => xs.get(*k),
            (Parte::Campo(n), Some(Caixa::Objeto { campos, .. })) => {
                campos.iter().find(|(c, _)| **c == **n).map(|(_, v)| v)
            }
            _ => None,
        }
    }

    /// O peso de um item que não é só um vértice.
    fn peso_do_item<'v>(&self, x: &'v Visto, pontas: &[&Parte]) -> Option<&'v Visto>
    where
        'a: 'v,
    {
        let conta = |v: &Visto| eh_tipo(v, "inteiro") || eh_tipo(v, "real");
        match self.caixa(x)? {
            Caixa::Tupla(xs) | Caixa::Vetor(xs) => xs
                .iter()
                .enumerate()
                .find(|(k, v)| !pontas.contains(&&Parte::Lugar(*k)) && conta(v))
                .map(|(_, v)| v),
            Caixa::Objeto { campos, .. } => {
                let livre = |c: &str| {
                    !pontas
                        .iter()
                        .any(|p| matches!(p, Parte::Campo(n) if n == c))
                };
                let de_peso = PESO.iter().find_map(|n| {
                    campos
                        .iter()
                        .find(|(c, v)| normal(c) == *n && livre(c) && conta(v))
                });
                de_peso
                    .or_else(|| campos.iter().find(|(c, v)| livre(c) && conta(v)))
                    .map(|(_, v)| v)
            }
            _ => None,
        }
    }

    fn companheiras(
        &self,
        id: u64,
        familias: &[usize],
        n: usize,
        todos: &Papeis<'_>,
    ) -> Companheiras {
        let mut r = Companheiras::default();
        let mut ids: Vec<&u64> = todos.keys().filter(|x| **x != id).collect();
        ids.sort_unstable();
        let daqui = |f: Option<usize>| f.is_some_and(|f| familias.contains(&f));
        for x in ids {
            let papeis = &todos[x];
            let por_posicao = papeis.iter().any(|p| daqui(p.posicoes));
            let por_valor = papeis.iter().any(|p| daqui(p.valores));
            if !por_posicao && !por_valor {
                continue;
            }
            match self.montao.get(x).copied() {
                Some(Caixa::Vetor(ys)) if por_posicao && !ys.is_empty() => {
                    r.casas = r.casas.max(ys.len());
                    if n > 0 && ys.len() != n {
                        continue;
                    }
                    if ys.iter().all(|y| eh_tipo(y, "texto")) {
                        let nomes: Vec<String> =
                            ys.iter().map(|y| sem_aspas(&self.resumo(y))).collect();
                        let sem_repetir: HashSet<&String> = nomes.iter().collect();
                        if sem_repetir.len() == nomes.len() {
                            r.nomes.get_or_insert(nomes);
                        }
                    } else if ys.iter().all(|y| eh_tipo(y, "lógico")) {
                        let vistos = r.vistos.get_or_insert_with(HashSet::new);
                        for (i, y) in ys.iter().enumerate() {
                            if matches!(y, Visto::Simples { texto, .. } if texto == "verdadeiro") {
                                vistos.insert(i.to_string());
                            }
                        }
                    } else if por_valor && papeis.iter().all(|p| p.rede.is_none()) {
                        let pais = ys.iter().enumerate().filter_map(|(i, y)| {
                            posicao(y, ys.len())
                                .filter(|p| *p != i)
                                .map(|p| (p.to_string(), i.to_string()))
                        });
                        r.pais.get_or_insert(pais.collect());
                    }
                }
                Some(Caixa::Conjunto(ys)) if por_valor => {
                    let vistos = r.vistos.get_or_insert_with(HashSet::new);
                    vistos.extend(ys.iter().map(|y| sem_aspas(&self.texto_de_chave(y))));
                }
                Some(Caixa::Dicionario(ys)) if por_posicao && !ys.is_empty() => {
                    let texto = |v: &Visto| sem_aspas(&self.texto_de_chave(v));
                    if ys.iter().all(|(_, v)| eh_tipo(v, "lógico")) {
                        let vistos = r.vistos.get_or_insert_with(HashSet::new);
                        vistos.extend(
                            ys.iter()
                                .filter(|(_, v)| texto(v) == "verdadeiro")
                                .map(|(k, _)| texto(k)),
                        );
                    } else if por_valor && papeis.iter().all(|p| p.rede.is_none()) {
                        let pais = ys.iter().map(|(k, v)| (texto(v), texto(k)));
                        r.pais.get_or_insert(pais.collect());
                    }
                }
                Some(Caixa::Vetor(ys))
                    if por_valor && papeis.iter().any(|p| p.consulta && !p.troca) =>
                {
                    let vistos = r.vistos.get_or_insert_with(HashSet::new);
                    vistos.extend(ys.iter().map(|y| sem_aspas(&self.texto_de_chave(y))));
                }
                _ => {}
            }
        }
        r
    }

    /// O grafo que o código diz que `id` guarda.
    pub(super) fn rede_do_papel(
        &self,
        r: &Retrato,
        id: u64,
        xs: &'a [Visto],
        todos: &Papeis<'_>,
    ) -> Option<Desenho> {
        let papeis = todos.get(&id)?;
        let papel = papeis.iter().find(|p| p.rede.is_some())?;
        let familias: Vec<usize> = papeis.iter().filter_map(|p| p.vertices).collect();
        let quantos = match papel.rede {
            Some(RedeNoCodigo::Arestas { .. }) => 0,
            _ => xs.len(),
        };
        let com = self.companheiras(id, &familias, quantos, todos);
        let mut rede = match papel.rede.as_ref()? {
            RedeNoCodigo::Matriz => self.rede_da_matriz(id, xs)?,
            RedeNoCodigo::Vizinhos(p) => self.rede_dos_vizinhos(id, xs, p)?,
            RedeNoCodigo::Arestas { de, para, dirigida } => {
                let mut rede = self.rede_das_ligacoes(r, id, xs, (de, para), com.casas)?;
                rede.dirigida = Some(*dirigida);
                rede
            }
        };
        if papel.duas_vias {
            rede.dirigida = Some(false);
        }
        if rede.vertices.len() > VERTICES || rede.arestas.len() > LIGACOES {
            return None;
        }
        if let (true, Some(nomes)) = (rede.por_numero, &com.nomes) {
            for (v, n) in rede.vertices.iter_mut().zip(nomes) {
                v.texto = n.clone();
            }
        }
        let pelo_numero = rede.por_numero;
        let mut d = self.desenho_da_rede(id, rede, None);
        d.pintura = self.pintar(r, &d, &com, &familias, pelo_numero);
        Some(d)
    }

    /// A pintura de um grafo que já tinha desenho próprio.
    pub(super) fn pintura_do_grafo(
        &self,
        r: &Retrato,
        id: u64,
        d: &Desenho,
        todos: &Papeis<'_>,
    ) -> Pintura {
        let familias: Vec<usize> = todos
            .get(&id)
            .into_iter()
            .flatten()
            .filter_map(|p| p.vertices)
            .collect();
        if familias.is_empty() {
            return Pintura::default();
        }
        let n = match self.montao.get(&id) {
            Some(Caixa::Vetor(xs)) => xs.len(),
            _ => 0,
        };
        let com = self.companheiras(id, &familias, n, todos);
        self.pintar(r, d, &com, &familias, false)
    }

    /// O que já foi visitado e por onde, com as chaves das peças. Com
    /// `pelo_numero`, o vértice é o número do lugar dele, e não o texto.
    fn pintar(
        &self,
        r: &Retrato,
        d: &Desenho,
        com: &Companheiras,
        familias: &[usize],
        pelo_numero: bool,
    ) -> Pintura {
        let Corpo::Grafo {
            vertices, arestas, ..
        } = &d.corpo
        else {
            return Pintura::default();
        };
        let chaves = chaves_de("g", vertices);
        let quem: Vec<String> = vertices
            .iter()
            .enumerate()
            .map(|(i, v)| match pelo_numero {
                true => i.to_string(),
                false => v.texto.clone(),
            })
            .collect();
        let vistos = com.vistos.as_ref().map(|vistos| {
            let mut v: Vec<String> = (0..quem.len())
                .filter(|i| vistos.contains(&quem[*i]))
                .map(|i| chaves[i].clone())
                .collect();
            v.sort();
            v
        });
        let escolhidas = com.pais.as_ref().map(|pais| {
            let onde = |t: &String| quem.iter().position(|q| q == t);
            let tem = |a: usize, b: usize| arestas.iter().any(|x| x.de == a && x.para == b);
            pais.iter()
                .filter_map(|(p, f)| {
                    let (p, f) = (onde(p)?, onde(f)?);
                    let (a, b) = if tem(p, f) {
                        (p, f)
                    } else if tem(f, p) {
                        (f, p)
                    } else {
                        return None;
                    };
                    Some(format!("{}>{}", chaves[a], chaves[b]))
                })
                .collect()
        });
        // as variáveis que dizem um vértice, na função que está rodando
        let indicios = &self.classes.indicios;
        let topo = r.quadros.len().saturating_sub(1);
        let funcao = match r.quadros.last() {
            Some(q) if topo > 0 => nome_da_funcao(&q.funcao),
            _ => "",
        };
        let do_quadro = r.quadros.last().into_iter().flat_map(|q| &q.variaveis);
        let mut ponteiros: Vec<Txt> = Vec::new();
        let mut andam: Vec<Txt> = Vec::new();
        let daqui = do_quadro.map(|(n, _)| (funcao, n));
        for (f, n) in daqui.chain(r.globais.iter().map(|(n, _)| ("", n))) {
            if indicios.eh_da_familia(f, n, familias) && !ponteiros.contains(n) {
                ponteiros.push(n.clone());
                if indicios.anda(f, n, familias) {
                    andam.push(n.clone());
                }
            }
        }
        Pintura {
            vistos,
            escolhidas,
            ponteiros,
            andam,
            chaves,
        }
    }

    fn numerados(&self, id: u64, n: usize, rede: &mut Rede) {
        rede.por_numero = true;
        for i in 0..n {
            self.vertice_da_rede(&numero(i), rede);
            rede.vertices[i].uso = self.uso_da_casa(id, i);
        }
    }

    fn rede_da_matriz(&self, id: u64, xs: &'a [Visto]) -> Option<Rede> {
        if !self.quadrada(xs) {
            return None;
        }
        let mut linhas: Vec<(u64, &'a [Visto])> = Vec::new();
        for x in xs {
            let (Visto::Ref(l), Some(Caixa::Vetor(ys))) = (x, self.caixa(x)) else {
                return None;
            };
            linhas.push((*l, ys));
        }
        let serve = |y: &Visto| matches!(y, Visto::Simples { tipo, .. } if matches!(*tipo, "inteiro" | "real" | "lógico" | "nulo"));
        if !linhas.iter().all(|(_, ys)| ys.iter().all(serve)) {
            return None;
        }
        let textos = || {
            linhas.iter().enumerate().flat_map(|(i, (_, ys))| {
                ys.iter().enumerate().filter_map(move |(j, y)| match y {
                    Visto::Simples { texto, .. } if i != j => Some(texto.as_str()),
                    _ => None,
                })
            })
        };
        let sem_caminho = sem_caminho(textos());
        // com outra marca para "não há ligação", o zero é um peso
        let zero_vale = sem_caminho.is_some() || textos().any(|t| !liga(t) && !eh_zero(t));
        let mut rede = Rede {
            porque: "a casa da linha i e da coluna j liga i a j".into(),
            ..Default::default()
        };
        self.numerados(id, xs.len(), &mut rede);
        for (de, (l, ys)) in linhas.iter().enumerate() {
            rede.vizinhancas.insert(*l, de);
            for (para, y) in ys.iter().enumerate() {
                let Visto::Simples { texto, tipo } = y else {
                    return None;
                };
                let zero = eh_zero(texto) && *tipo != "lógico";
                let ha = if zero {
                    zero_vale && de != para
                } else {
                    liga(texto) && sem_caminho != Some(texto.as_str())
                };
                if ha {
                    let peso = (*tipo != "lógico").then(|| texto.clone());
                    rede.arestas
                        .push((de, para, peso, self.uso_da_casa(*l, para)));
                }
            }
        }
        Some(rede)
    }

    fn rede_dos_vizinhos(&self, id: u64, xs: &'a [Visto], ponta: &Parte) -> Option<Rede> {
        let mut rede = Rede {
            porque: "a casa i guarda os vizinhos de i".into(),
            ..Default::default()
        };
        self.numerados(id, xs.len(), &mut rede);
        if let Parte::Lugar(k) = ponta {
            rede.no_par = *k;
        }
        for (de, x) in xs.iter().enumerate() {
            let (Visto::Ref(l), Some(Caixa::Vetor(ys) | Caixa::Conjunto(ys))) = (x, self.caixa(x))
            else {
                return None;
            };
            rede.vizinhancas.insert(*l, de);
            for (k, y) in ys.iter().enumerate() {
                let para = posicao(self.parte(y, ponta)?, xs.len())?;
                let peso = self.peso_do_item(y, &[ponta]).map(|p| self.resumo(p));
                rede.arestas.push((de, para, peso, self.uso_da_casa(*l, k)));
            }
        }
        Some(rede)
    }

    /// O grafo de uma lista de ligações. Ele é o do conjunto delas: trocar
    /// duas de lugar na lista não mexe no desenho, nem a que está na mão do
    /// programa no meio da troca some.
    fn rede_das_ligacoes(
        &self,
        r: &Retrato,
        id: u64,
        xs: &'a [Visto],
        (de, para): (&Parte, &Parte),
        casas: usize,
    ) -> Option<Rede> {
        let modelo = xs.first()?;
        let mesma_forma = |v: &Visto| match (self.caixa(modelo), self.caixa(v)) {
            (Some(Caixa::Tupla(a)), Some(Caixa::Tupla(b))) => a.len() == b.len(),
            (Some(Caixa::Objeto { classe: a, .. }), Some(Caixa::Objeto { classe: b, .. })) => {
                a == b
            }
            _ => false,
        };
        let do_quadro = r.quadros.last().into_iter().flat_map(|q| &q.variaveis);
        let na_mao: Vec<u64> = do_quadro
            .chain(&r.globais)
            .filter(|(_, v)| mesma_forma(v))
            .filter_map(|(_, v)| match v {
                Visto::Ref(i) => Some(*i),
                _ => None,
            })
            .collect();
        let mut itens: Vec<(u64, Usado)> = Vec::new();
        for (k, x) in xs.iter().enumerate() {
            let Visto::Ref(i) = x else { return None };
            let uso = self.uso_da_casa(id, k);
            match itens.iter_mut().find(|(j, _)| j == i) {
                Some((_, u)) => *u = (*u).max(uso),
                None => itens.push((*i, uso)),
            }
        }
        for i in &na_mao {
            match itens.iter_mut().find(|(j, _)| j == i) {
                Some((_, u)) => *u = Usado::Lida,
                None => itens.push((*i, Usado::Lida)),
            }
        }
        // `para (a, b) em ligacoes`: a da vez, pelas duas pontas
        let voltas = self.usos.into_iter().flat_map(|u| &u.voltas);
        let da_vez: Vec<(&Visto, &Visto)> = voltas
            .filter(|v| v.sobre == Some(id))
            .filter_map(|v| {
                let ponta = |p: &Parte| {
                    let achada = v.nomes.iter().find(|(k, ..)| match (k, p) {
                        (Some(k), Parte::Lugar(j)) => k == j,
                        _ => false,
                    });
                    achada.map(|(_, _, x)| x)
                };
                Some((ponta(de)?, ponta(para)?))
            })
            .collect();
        let mut lidas: Vec<(Visto, Visto, Option<String>, Usado)> = Vec::new();
        for (i, uso) in itens {
            let x = Visto::Ref(i);
            let (a, b) = (self.parte(&x, de)?.clone(), self.parte(&x, para)?.clone());
            if self.colecao(&a) || self.colecao(&b) || eh_tipo(&a, "nulo") || eh_tipo(&b, "nulo") {
                return None;
            }
            let peso = self.peso_do_item(&x, &[de, para]).map(|p| self.resumo(p));
            // a mesma ligação duas vezes: é uma lista de pedidos, não um grafo
            if lidas.iter().any(|(c, d, ..)| *c == a && *d == b) {
                return None;
            }
            let uso = if da_vez.contains(&(&a, &b)) {
                Usado::Lida
            } else {
                uso
            };
            lidas.push((a, b, peso, uso));
        }
        let numeros = lidas
            .iter()
            .all(|(a, b, ..)| inteiro(a).is_some() && inteiro(b).is_some());
        let mut rede = Rede {
            porque: "cada casa é uma ligação".into(),
            por_numero: numeros,
            ..Default::default()
        };
        if numeros {
            let maior = lidas
                .iter()
                .flat_map(|(a, b, ..)| [inteiro(a), inteiro(b)])
                .flatten()
                .max()?;
            let menor = lidas
                .iter()
                .flat_map(|(a, b, ..)| [inteiro(a), inteiro(b)])
                .flatten()
                .min()?;
            let n = (usize::try_from(maior).ok()? + 1).max(casas);
            if menor < 0 || n > VERTICES {
                return None;
            }
            // quem conta de 1 não tem o zero
            for i in 0..n {
                self.vertice_da_rede(&numero(i), &mut rede);
            }
        } else {
            let mut nomes: Vec<&Visto> = lidas.iter().flat_map(|(a, b, ..)| [a, b]).collect();
            nomes.sort_by_cached_key(|v| self.texto_de_chave(v));
            for v in nomes {
                self.vertice_da_rede(v, &mut rede);
            }
        }
        for (a, b, peso, uso) in lidas {
            let de = self.vertice_da_rede(&a, &mut rede);
            let para = self.vertice_da_rede(&b, &mut rede);
            rede.arestas.push((de, para, peso, uso));
        }
        rede.arestas.sort_by_key(|(a, b, ..)| (*a, *b));
        Some(rede)
    }

    // ----- a árvore de um vetor ---------------------------------------------------------

    /// A árvore que o vetor guarda: os filhos de `i` em `2i + 1` e `2i + 2`
    /// ou, com a raiz na casa 1, em `2i` e `2i + 1`.
    pub(super) fn arvore_do_papel(
        &self,
        id: u64,
        xs: &'a [Visto],
        base: usize,
        troca: bool,
    ) -> Option<Desenho> {
        if xs.len() <= base {
            return None;
        }
        let n = xs.len() - base;
        let mut itens = if n <= NOS || base == 1 {
            let mut v: Vec<Elemento> = xs
                .iter()
                .enumerate()
                .skip(base)
                .take(NOS)
                .map(|(i, x)| Elemento {
                    indice: Some(i),
                    ..self.item(i, x, true)
                })
                .collect();
            self.vestir_por_posicao(id, &mut v);
            v
        } else {
            self.itens_do_passo(id, xs, &[(0, 15)], &self.em_uso(id), NOS)
        };
        for e in itens.iter_mut().filter(|e| !e.resto) {
            let Some(i) = e.indice else { continue };
            e.texto = self.quem_e(&xs[i]);
            if !troca {
                e.id = Some(DAS_CASAS + id * 1024 + i as u64);
            }
            e.indice = Some(i - base);
        }
        let mut a = Arvore::de_heap(&itens);
        podar(&mut a, xs, base);
        Some(Desenho {
            forma: "árvore",
            titulo: "árvore no vetor".into(),
            id: Some(id),
            inferida: true,
            corpo: Corpo::Arvore(a),
            legenda: Vec::new(),
            porque: if base == 0 {
                "os filhos da casa i estão em 2i + 1 e 2i + 2"
            } else {
                "os filhos da casa i estão em 2i e 2i + 1"
            }
            .into(),
            campos: Vec::new(),
            pintura: Pintura::default(),
        })
    }

    /// Um valor em poucas letras; um objeto, pelo texto ou número que o
    /// identifica.
    pub(super) fn quem_e(&self, v: &Visto) -> String {
        let Some(Caixa::Objeto { campos, .. }) = self.caixa(v) else {
            return self.resumo(v);
        };
        let simples = |v: &Visto| matches!(v, Visto::Simples { tipo, .. } if !matches!(*tipo, "nulo" | "lógico"));
        NOME_DO_VERTICE
            .iter()
            .find_map(|n| campos.iter().find(|(c, v)| normal(c) == *n && simples(v)))
            .or_else(|| campos.iter().find(|(_, v)| eh_tipo(v, "texto")))
            .or_else(|| campos.iter().find(|(_, v)| simples(v)))
            .map_or_else(|| self.resumo(v), |(_, v)| sem_aspas(&self.resumo(v)))
    }
}

fn eh_zero(t: &str) -> bool {
    matches!(t, "0" | "0.0" | "-0.0")
}

/// O número que quer dizer "sem caminho" (`999`, `1000000`): o maior de todos,
/// repetido e longe dos outros.
fn sem_caminho<'t>(textos: impl Iterator<Item = &'t str>) -> Option<&'t str> {
    let mut v: Vec<(f64, &str)> = textos
        .filter_map(|t| Some((t.replace('_', "").parse::<f64>().ok()?, t)))
        .filter(|(x, _)| x.is_finite() && *x > 0.0)
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (maior, texto) = *v.first()?;
    let vezes = v.iter().filter(|(x, _)| *x == maior).count();
    let outro = v.iter().map(|x| x.0).find(|x| *x < maior)?;
    (vezes > 1 && maior >= 99.0 && maior >= outro * 9.0).then_some(texto)
}

/// Um vetor feito maior do que a árvore tem casas que ninguém preencheu: a
/// folha que ainda vale zero (ou nulo) só fica se a irmã dela tem valor.
fn podar(a: &mut Arvore, xs: &[Visto], base: usize) {
    let vazia = |v: &Visto| match v {
        Visto::Simples { texto, .. } => {
            eh_zero(texto) || matches!(texto.as_str(), "nulo" | "-1" | "\"\"")
        }
        _ => false,
    };
    // só quando sobra bastante no fim
    let sobra = xs.iter().rev().take_while(|v| vazia(v)).count();
    if sobra < 3 {
        return;
    }
    fn cheio(nos: &mut Vec<No>, i: usize, vazio: &dyn Fn(&Elemento) -> bool) -> bool {
        let filhos = nos[i].filhos.clone();
        let mut algum = false;
        for f in filhos.iter().flatten() {
            algum |= cheio(nos, *f, vazio);
        }
        if !algum {
            nos[i].filhos.iter_mut().for_each(|f| *f = None);
        }
        algum || !vazio(&nos[i].el)
    }
    let vazio =
        |e: &Elemento| e.resto || e.indice.is_none_or(|i| xs.get(i + base).is_none_or(vazia));
    if let Some(&r) = a.raizes.first() {
        cheio(&mut a.nos, r, &vazio);
    }
}
