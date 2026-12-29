//! O mesmo objeto em duas estruturas: a peça que está na corrente de um balde
//! e na árvore por preço tem um campo de uma e dois da outra. Quem separa os
//! campos é por onde o programa anda: o que sai de `baldes[b]` segue por
//! `noBalde`, e o que sai de `isto.arvore`, por `barata` e `cara`.

use std::collections::{BTreeSet, HashMap};

use super::*;

/// Um lugar que guarda um objeto e de onde o programa parte para outro.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum Ponto {
    Var(usize),
    /// O campo, com a classe que o declara.
    Campo(String, String),
    /// Uma casa da coleção.
    Casa(usize),
}

/// Conjuntos de pontos que são o mesmo caminho.
#[derive(Default)]
struct Caminhos(HashMap<Ponto, Ponto>);

impl Caminhos {
    fn achar(&self, x: &Ponto) -> Ponto {
        let mut x = x.clone();
        while let Some(p) = self.0.get(&x).filter(|p| **p != x) {
            x = p.clone();
        }
        x
    }

    fn unir(&mut self, a: &Ponto, b: &Ponto) {
        let (a, b) = (self.achar(a), self.achar(b));
        if a != b {
            self.0.insert(a, b);
        }
    }
}

pub(super) fn eh_casa(e: &Expr) -> bool {
    matches!(sem_desembrulhar(e).tipo, ExprK::Indice(..))
}

impl<'a> Leitor<'a> {
    fn ponto(&mut self, e: &'a Expr) -> Option<Ponto> {
        match &sem_desembrulhar(e).tipo {
            ExprK::Nome(n) if n != "isto" => Some(Ponto::Var(self.achar_var(n))),
            ExprK::Membro { objeto, nome, .. } => {
                let o = self.ler(objeto).no;
                Some(Ponto::Campo(self.dona_de(o, nome)?, nome.clone()))
            }
            // (`m[a][b]` é uma casa de matriz: ler só `m[a]` diria que `a` anda por ela)
            ExprK::Indice(o, _) if !eh_casa(o) => Some(Ponto::Casa(self.ler(o).no)),
            _ => None,
        }
    }

    /// `x = e`, `f(e)`: quem está em `x` veio de `e`.
    pub(super) fn anotar_vinda(&mut self, x: usize, e: &'a Expr) {
        if let Some(p) = self.ponto(e) {
            self.vindas.push((Ponto::Var(x), p));
        }
    }

    /// `p.prox = baldes[b]`, `isto.raiz = x.dir`: os dois lados são do mesmo
    /// caminho. Guardar o que está numa variável só põe um objeto ali, a não
    /// ser no construtor, que recebe pronto quem vem depois.
    pub(super) fn anotar_guardada(&mut self, alvo: &'a Expr, valor: &'a Expr) {
        let solto = matches!(sem_desembrulhar(valor).tipo, ExprK::Nome(_));
        if solto && !self.no_construtor || matches!(alvo.tipo, ExprK::Nome(_)) {
            return;
        }
        if let (Some(a), Some(b)) = (self.ponto(alvo), self.ponto(valor)) {
            self.vindas.push((a, b));
        }
    }

    /// `isto.raiz.esq` e `x.prox.prox`: por onde se segue depois do primeiro.
    pub(super) fn anotar_seguida(&mut self, e: &'a Expr, objeto: &'a Expr) {
        let de = &sem_desembrulhar(objeto).tipo;
        if !matches!(de, ExprK::Membro { .. } | ExprK::Indice(..)) {
            return;
        }
        if let (Some(a), Some(b)) = (self.ponto(objeto), self.ponto(e)) {
            self.vindas.push((a, b));
        }
    }

    /// O campo guarda um objeto só desta classe?
    pub(super) fn liga_a(&self, dona: &str, campo: &str, classe: &str) -> bool {
        let membros = self.classes.get(dona).into_iter().flat_map(|c| &c.membros);
        let mut campos = membros.filter(|m| m.nome() == campo);
        campos.any(|m| {
            let MembroK::Campo { tipo: Some(t), .. } = &m.k else {
                return false;
            };
            let t = match t {
                TipoAst::Opcional(t, _) => t,
                t => t,
            };
            matches!(t, TipoAst::Nome { nome, .. } if nome == classe)
        })
    }

    /// As classes com um campo que é a corrente das casas de um vetor e outros
    /// que são de uma estrutura à parte: a classe, o campo e os vetores.
    pub(super) fn fios(&self) -> Vec<(String, String, BTreeSet<usize>)> {
        let mut juntos = Caminhos::default();
        for (a, b) in &self.vindas {
            juntos.unir(&self.na_raiz(a), &self.na_raiz(b));
        }
        for (f, dona, campo, x, y) in &self.apontadas {
            for (g, d, outro, z, w) in &self.apontadas {
                if g == f && d == dona && outro != campo && z == y && w == x {
                    let de = |c: &String| Ponto::Campo(dona.clone(), c.clone());
                    juntos.unir(&de(campo), &de(outro));
                }
            }
        }
        let mut pontos: BTreeSet<Ponto> = BTreeSet::new();
        for (a, b) in &self.vindas {
            pontos.extend([self.na_raiz(a), self.na_raiz(b)]);
        }
        let mut r = Vec::new();
        for (classe, c) in &self.classes {
            let ligas: Vec<Ponto> = c
                .membros
                .iter()
                .filter(|m| self.liga_a(classe, m.nome(), classe))
                .map(|m| Ponto::Campo(classe.clone(), m.nome().to_string()))
                .collect();
            if ligas.len() < 2 {
                continue;
            }
            let casas = |grupo: &Ponto| -> BTreeSet<usize> {
                let daqui = pontos.iter().filter(|p| juntos.achar(p) == *grupo);
                let vetores = daqui.filter_map(|p| match p {
                    Ponto::Casa(n) => Some(*n),
                    _ => None,
                });
                vetores.collect()
            };
            // a outra estrutura começa num campo de outra classe ou numa
            // variável de fora das funções
            let comeca = |grupo: &Ponto, solta: bool| {
                pontos
                    .iter()
                    .filter(|p| juntos.achar(p) == *grupo)
                    .any(|p| match p {
                        Ponto::Campo(d, g) => d != classe && self.liga_a(d, g, classe),
                        Ponto::Var(k) => solta && self.vars[*k].funcao == 0,
                        Ponto::Casa(_) => false,
                    })
            };
            for l in &ligas {
                let (Ponto::Campo(_, campo), daqui) = (l, juntos.achar(l)) else {
                    continue;
                };
                let vetores = casas(&daqui);
                let outras: Vec<Ponto> = ligas
                    .iter()
                    .filter(|x| *x != l)
                    .map(|x| juntos.achar(x))
                    .collect();
                if !vetores.is_empty()
                    && !comeca(&daqui, false)
                    && outras.iter().all(|g| *g != daqui && casas(g).is_empty())
                    && outras.iter().any(|g| comeca(g, true))
                {
                    r.push((classe.clone(), campo.clone(), vetores));
                    break;
                }
            }
        }
        r
    }

    fn na_raiz(&self, p: &Ponto) -> Ponto {
        match p {
            Ponto::Casa(n) => Ponto::Casa(self.achar(*n)),
            p => p.clone(),
        }
    }
}
