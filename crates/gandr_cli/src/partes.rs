//! Monta a conta de uma linha por partes a partir dos valores que a máquina
//! anotou (veja `gandr_vm::partes`).
//!
//! A árvore diz quais trechos são operações e o que há dentro de cada uma;
//! os valores são os da execução. `media = (a + dobro(b)) / 2.0` vira:
//!
//! | pedaço | com os valores | valor |
//! |---|---|---|
//! | `dobro(b)` | `dobro(4)` | 8 |
//! | `a + dobro(b)` | `3 + 8` | 11 |
//! | `(a + dobro(b)) / 2.0` | `11 / 2.0` | 5.5 |

use std::collections::HashMap;

use gandr_diagnosticos::Span;
use gandr_sintaxe::ast::{Expr, ExprK, InstrK, OpLogico};

use crate::lsp::acoes::{percorrer, No};
use crate::lsp::refatorar::filhos;
use crate::viagem::Parte;
use crate::Projeto;

/// Valor maior que isto não entra no lugar do nome (a linha ficaria ilegível).
const MAIOR_TROCA: usize = 24;

pub(crate) struct Montagem<'a> {
    texto: &'a str,
    base: u32,
    /// O último valor de cada trecho e quando ele ficou pronto.
    valores: HashMap<(u32, u32), (usize, &'a str)>,
    /// O valor de cada expressão já montada.
    prontos: HashMap<(u32, u32), String>,
    pub(crate) partes: Vec<Parte>,
    /// Quantas comparações a linha fez: as que o `e` e o `ou` pularam não contam.
    pub(crate) comparacoes: usize,
    /// Quantas delas usaram um valor guardado em cada tipo de estrutura.
    pub(crate) dos_dados: Vec<(&'static str, usize)>,
}

/// As partes da instrução em `trecho`, na ordem em que foram calculadas.
pub(crate) fn montar(p: &Projeto, trecho: Span, valores: &[(Span, String)]) -> Vec<Parte> {
    montagem(p, trecho, valores).map_or_else(Vec::new, |m| m.partes)
}

/// Como [`montar`], com o valor de cada pedaço à mão.
pub(crate) fn montagem<'a>(
    p: &'a Projeto,
    trecho: Span,
    valores: &'a [(Span, String)],
) -> Option<Montagem<'a>> {
    let m = p.modulos.iter().rfind(|m| m.base <= trecho.inicio)?;
    // em `soma += v[i]`, a máquina anota a soma no trecho de `v[i]`, depois do
    // valor dele: o último não é o de `v[i]`
    let mut composta = None;
    crate::lsp::refatorar::visitar(&m.arvore.instrucoes, &mut |pilha| {
        if let Some(crate::lsp::refatorar::No::I(i)) = pilha.last() {
            if let InstrK::Atribuicao {
                op: Some(_), valor, ..
            } = &i.tipo
            {
                if i.span == trecho {
                    let s = valor.span;
                    composta = valores
                        .iter()
                        .rposition(|(x, _)| (x.inicio, x.fim) == (s.inicio, s.fim));
                }
            }
        }
    });
    let mut mapa = HashMap::new();
    for (i, (s, v)) in valores.iter().enumerate() {
        if composta == Some(i) {
            continue;
        }
        mapa.insert((s.inicio, s.fim), (i, v.as_str()));
    }
    let mut montagem = Montagem {
        texto: &m.fonte.texto,
        base: m.base,
        valores: mapa,
        prontos: HashMap::new(),
        partes: Vec::new(),
        comparacoes: 0,
        dos_dados: Vec::new(),
    };
    // as expressões de fora da instrução: as de dentro vêm por elas
    let mut fim = trecho.inicio;
    let mut raizes: Vec<&Expr> = Vec::new();
    percorrer(&m.arvore.instrucoes, &mut |no| {
        if let No::Expr(e) = no {
            let dentro = e.span.inicio >= trecho.inicio && e.span.fim <= trecho.fim;
            if dentro && e.span.inicio >= fim {
                fim = e.span.fim;
                raizes.push(e);
            }
        }
    });
    for e in raizes {
        montagem.expr(e);
    }
    Some(montagem)
}

impl<'a> Montagem<'a> {
    /// O valor de um pedaço, se ele foi calculado.
    pub(crate) fn valor(&self, e: &Expr) -> Option<&str> {
        self.prontos
            .get(&(e.span.inicio, e.span.fim))
            .map(String::as_str)
    }

    /// O pedaço como está no código, numa linha só e sem os parênteses de fora.
    pub(crate) fn codigo(&self, s: Span) -> String {
        sem_parenteses(uma_linha(self.trecho(s)))
    }

    fn trecho(&self, s: Span) -> &'a str {
        let i = (s.inicio.saturating_sub(self.base)) as usize;
        let f = (s.fim.saturating_sub(self.base)) as usize;
        self.texto.get(i..f).unwrap_or("")
    }

    pub(crate) fn anotado(&self, s: Span) -> Option<&'a str> {
        self.valores.get(&(s.inicio, s.fim)).map(|(_, v)| *v)
    }

    /// Junta as partes de `e` (as de dentro primeiro) e devolve o valor dele.
    fn expr(&mut self, e: &Expr) -> Option<String> {
        let mut dentro = Vec::new();
        filhos(e, &mut dentro);
        dentro.sort_by_key(|x| x.span.inicio);
        // o nome da função não é um valor da conta; o objeto de `v.metodo()` é
        if let ExprK::Chamada { funcao, .. } = &e.tipo {
            dentro.retain(|x| !std::ptr::eq(*x, &**funcao));
            if let ExprK::Membro { objeto, .. } = &funcao.tipo {
                dentro.insert(0, objeto);
            }
        }
        let mut trocas: Vec<(Span, String)> = Vec::new();
        let mut valores = Vec::new();
        for x in dentro {
            // `m[i][j]` com os índices no lugar é `m[2][3]`: o vetor inteiro
            // no lugar do nome esconderia a posição
            if matches!(&e.tipo, ExprK::Indice(o, _) if std::ptr::eq(&**o, x)) {
                let ja = self.partes.len();
                let v = self.expr(x);
                if let Some(t) = self.com_indices(x) {
                    trocas.push((x.span, t));
                    if matches!(x.tipo, ExprK::Indice(..)) {
                        self.partes.truncate(ja);
                    }
                }
                valores.push(v);
                continue;
            }
            let v = self.expr(x);
            if let Some(v) = &v {
                let modulo = v.starts_with("<") || v.starts_with("função");
                if v.chars().count() <= MAIOR_TROCA && !modulo {
                    trocas.push((x.span, v.clone()));
                }
            }
            valores.push(v);
        }
        let valor = match &e.tipo {
            ExprK::Logica(op, ..) => logica(*op, &valores),
            ExprK::Comparacao(a, cadeia) => {
                let mut esq = &**a;
                for (_, dir, s) in cadeia {
                    if self.anotado(*s).is_none() {
                        break;
                    }
                    let nulo = [esq, dir].iter().any(|x| matches!(x.tipo, ExprK::Nulo));
                    let tipo = self.de_estrutura(esq).or_else(|| self.de_estrutura(dir));
                    if let Some(t) = tipo.filter(|_| !nulo) {
                        match self.dos_dados.iter_mut().find(|(x, _)| *x == t) {
                            Some((_, n)) => *n += 1,
                            None => self.dos_dados.push((t, 1)),
                        }
                    }
                    esq = dir;
                }
                let passos: Vec<&str> = cadeia
                    .iter()
                    .filter_map(|(_, _, s)| self.anotado(*s))
                    .collect();
                self.comparacoes += passos.len();
                match passos.iter().find(|v| **v == "falso") {
                    Some(v) => Some(v.to_string()),
                    None => passos.last().map(|v| v.to_string()),
                }
            }
            ExprK::Ternario(..) | ExprK::Coalescencia(..) => {
                valores.iter().rev().flatten().next().cloned()
            }
            _ => self.anotado(e.span).map(String::from),
        }?;
        self.prontos
            .insert((e.span.inicio, e.span.fim), valor.clone());
        if operacao(e) && valor != "nulo" {
            let texto = sem_parenteses(uma_linha(self.trecho(e.span)));
            let com = sem_parenteses(uma_linha(&self.trocar(e.span, &trocas)));
            self.partes.push(Parte {
                com: Some(com).filter(|c| *c != texto && *c != valor),
                texto,
                valor: valor.clone(),
            });
        }
        Some(valor)
    }

    /// De que tipo de estrutura sai o valor comparado: `v[i]`, `p.idade`. O
    /// índice, `i`, e um campo do próprio objeto, `isto.topo`, são só contadores.
    fn de_estrutura(&self, e: &Expr) -> Option<&'static str> {
        match &e.tipo {
            ExprK::Indice(o, _) => Some(match self.valor(o)?.chars().next() {
                Some('"') => "texto",
                Some('{') => "dicionario",
                _ => "vetor",
            }),
            // `Cor.Verde` é um valor da enumeração, e não o campo de um objeto
            ExprK::Membro { nome, .. }
                if self
                    .valor(e)
                    .is_some_and(|v| v.rsplit('.').next() == Some(nome.as_str())) =>
            {
                None
            }
            ExprK::Membro { objeto, .. } if !matches!(&objeto.tipo, ExprK::Nome(n) if n == "isto") => {
                Some("objeto")
            }
            ExprK::Binaria(_, a, b) => self.de_estrutura(a).or_else(|| self.de_estrutura(b)),
            ExprK::Unaria(_, x) | ExprK::Desembrulhar(x) => self.de_estrutura(x),
            _ => None,
        }
    }

    /// `v`, `isto.itens` ou `m[2]`: o nome da estrutura com os valores nos
    /// índices, se ela tem um.
    pub(crate) fn com_indices(&self, e: &Expr) -> Option<String> {
        match &e.tipo {
            ExprK::Nome(_) => Some(self.trecho(e.span).to_string()),
            ExprK::Membro { objeto, .. } => {
                self.com_indices(objeto)?;
                Some(uma_linha(self.trecho(e.span)))
            }
            ExprK::Indice(o, i) => {
                let i = self.anotado(i.span)?;
                Some(format!("{}[{i}]", self.com_indices(o)?))
            }
            _ => None,
        }
    }

    /// O texto de `s` com cada trecho de `trocas` no lugar do que ele valia.
    fn trocar(&self, s: Span, trocas: &[(Span, String)]) -> String {
        let mut r = String::new();
        let mut de = s.inicio;
        for (t, v) in trocas {
            if t.inicio < de || t.fim > s.fim {
                continue;
            }
            r += self.trecho(Span {
                inicio: de,
                fim: t.inicio,
            });
            r += v;
            de = t.fim;
        }
        r += self.trecho(Span {
            inicio: de,
            fim: s.fim,
        });
        r
    }
}

/// `(a + b)` vira `a + b`; `(a + b) * (c + d)` fica como está.
fn sem_parenteses(t: String) -> String {
    if !t.starts_with('(') || !t.ends_with(')') {
        return t;
    }
    let mut fundo = 0;
    for (i, c) in t.char_indices() {
        match c {
            '(' => fundo += 1,
            ')' => fundo -= 1,
            _ => {}
        }
        if fundo == 0 && i + 1 < t.len() {
            return t;
        }
    }
    t[1..t.len() - 1].to_string()
}

fn uma_linha(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// O valor de `a e b` e `a ou b`. O lado direito pode não ter sido calculado.
fn logica(op: OpLogico, lados: &[Option<String>]) -> Option<String> {
    let a = lados.first()?.clone()?;
    let decide = match op {
        OpLogico::E => "falso",
        OpLogico::Ou => "verdadeiro",
    };
    if a == decide {
        return Some(a);
    }
    lados.get(1)?.clone()
}

/// Só as operações viram uma linha da conta: um número ou um nome sozinho não.
fn operacao(e: &Expr) -> bool {
    match &e.tipo {
        ExprK::Unaria(_, x) => !matches!(x.tipo, ExprK::Inteiro(_) | ExprK::Real(_)),
        ExprK::Interpolacao(_)
        | ExprK::Binaria(..)
        | ExprK::Comparacao(..)
        | ExprK::Logica(..)
        | ExprK::Ternario(..)
        | ExprK::Coalescencia(..)
        | ExprK::Chamada { .. }
        | ExprK::Indice(..)
        | ExprK::Fatia { .. }
        | ExprK::CampoTupla(..)
        | ExprK::Membro { .. } => true,
        _ => false,
    }
}
