//! Que variáveis dizem uma posição de que estrutura, vendo só o código: o `i`
//! de `v[i]`, o `inicio` e o `fim` que limitam a volta desse `i`, o parâmetro
//! que recebe um deles e o campo `topo` de uma pilha feita com vetor.
//!
//! Um contador, uma soma, um tamanho e um valor tirado da estrutura não dizem
//! posição, mesmo quando o número por acaso cabe nela. Só entra o que o código
//! mostra: quem indexa, e quem recebe, limita ou se compara com quem indexa.

use std::collections::{HashMap, HashSet};

use gandr_diagnosticos::Span;
use gandr_sintaxe::ast::{
    Alvo, Clausula, CorpoFuncao, Expr, ExprK, InstrK, MembroK, OpBin, OpCmp, OpUn,
};

use crate::lsp::refatorar::{visitar, No};
use crate::Projeto;

/// De quem é um nome.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Escopo {
    Global,
    /// Uma variável da função (pelo número dela nas leituras).
    Funcao(usize),
    /// Um campo, visto de dentro dos métodos da classe.
    Classe(String),
}

/// Uma variável, ou um campo a que se chega por ela.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lugar {
    pub escopo: Escopo,
    pub caminho: Vec<String>,
    /// O trecho do código em que a variável existe, quando é menor que a
    /// função: dois laços podem ter cada um o seu `i`.
    pub onde: Option<(u32, u32)>,
}

/// `var` diz uma posição de `base`: 0 para a posição (ou a linha), 1 para a coluna.
#[derive(Debug, Clone, PartialEq)]
pub struct Ponto {
    pub var: Lugar,
    pub base: Lugar,
    pub eixo: u8,
    /// O programa usa -1 nela para dizer que ainda não achou nada.
    pub sem_lugar: bool,
}

/// `de` e `ate` limitam o trecho de `base` em que a função trabalha.
#[derive(Debug, Clone, PartialEq)]
pub struct Trecho {
    pub funcao: usize,
    pub base: Lugar,
    /// 0: posições (ou linhas); 1: colunas.
    pub eixo: u8,
    pub de: Lugar,
    pub ate: Lugar,
    /// O trecho tem um tamanho em vez de outro limite: `v[ini + k]` (começa em
    /// `de` e tem `k` casas) ou `v[fim - k]` (acaba em `ate`).
    pub tamanho: Option<Lugar>,
    /// Vale só enquanto este laço está aberto (`None`: enquanto a função dura).
    pub laco: Option<usize>,
    /// A posição `ate` já fica de fora.
    pub aberto: bool,
}

#[derive(Debug, Default)]
pub struct Ponteiros {
    pub pontos: Vec<Ponto>,
    pub trechos: Vec<Trecho>,
}

/// O que se sabe de uma variável pelo que ela recebe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Tipo {
    /// Ainda não se sabe.
    Nada,
    /// Um número escrito no código.
    Fixo,
    /// Um tamanho, ou a distância entre duas posições.
    Tamanho,
    /// Um valor: saiu de dentro de uma estrutura, foi lido ou calculado.
    Dado,
    /// Pode ser uma posição: anda, ou recebe quem anda.
    Livre,
}

struct Funcao {
    params: Vec<String>,
    classe: Option<String>,
    principal: bool,
}

/// Uma função, ou um bloco dela: onde um nome é declarado.
type Bloco = (usize, Option<(u32, u32)>);

/// Um ponto do código: a função e os blocos em volta, do de dentro para o de
/// fora. As funções abaixo o recebem pelo número (`em`).
#[derive(PartialEq, Eq, Hash, Clone)]
struct Vista {
    blocos: Vec<Bloco>,
}

enum Def<'a> {
    Expr(&'a Expr, usize),
    /// `x += e` e `x -= e`.
    Soma(&'a Expr, usize),
    /// `x++`, ou a variável de um `para` de números.
    Anda,
    /// `x *= 2` e `x /= 2`: quanto se anda dobra ou cai pela metade.
    Escala,
    /// Um item, uma leitura, uma conta.
    Dado,
}

struct Indexado<'a> {
    base: Lugar,
    eixo: u8,
    expr: &'a Expr,
    em: usize,
    lacos: Vec<usize>,
}

struct Volta<'a> {
    em: usize,
    var: Lugar,
    inicio: &'a Expr,
    fim: &'a Expr,
    aberto: bool,
    desce: bool,
    laco: Option<usize>,
}

struct Comparada<'a> {
    em: usize,
    esq: &'a Expr,
    op: OpCmp,
    dir: &'a Expr,
    /// O laço que esta comparação segura.
    do_laco: Option<usize>,
}

struct Chamada<'a> {
    em: usize,
    /// Números de função que podem atender.
    alvos: Vec<usize>,
    objeto: Option<&'a Expr>,
    args: Vec<&'a Expr>,
    chave: *const Expr,
}

struct Par {
    em: usize,
    de: Lugar,
    ate: Lugar,
    tamanho: Option<Lugar>,
    laco: Option<usize>,
    aberto: bool,
}

type Fatos = Vec<(Lugar, u8)>;

struct Analise<'a> {
    funcoes: Vec<Funcao>,
    por_nome: HashMap<String, Vec<usize>>,
    vistas: Vec<Vista>,
    numero_da_vista: HashMap<Vista, usize>,
    /// Os nomes que cada bloco declara.
    locais: HashMap<Bloco, HashSet<String>>,
    /// As variáveis de fora das funções, de todos os arquivos.
    globais: HashSet<String>,
    /// O tipo do que cada função devolve.
    devolvem: Vec<Tipo>,
    defs: HashMap<Lugar, Vec<Def<'a>>>,
    /// As mudanças de cada variável: o laço mais de dentro de cada uma.
    mudam: HashMap<Lugar, Vec<Vec<usize>>>,
    constantes: HashSet<Lugar>,
    /// As que recebem -1 escrito assim.
    sem_lugar: HashSet<Lugar>,
    indices: Vec<Indexado<'a>>,
    voltas: Vec<Volta<'a>>,
    /// O `i` de `para i, x em v.enumerar()`, e o `v`.
    enumeram: Vec<(Lugar, Lugar)>,
    comparacoes: Vec<Comparada<'a>>,
    chamadas: Vec<Chamada<'a>>,
    retornos: HashMap<usize, Vec<(usize, &'a Expr)>>,
    /// `x = e` em que os dois lados são nomes de posição.
    atribuicoes: Vec<(usize, Lugar, &'a Expr, Vec<usize>)>,
    /// `b - a + 1`: quantas casas tem o trecho de `a` a `b`.
    contagens: Vec<(usize, &'a Expr, &'a Expr, Vec<usize>)>,
    meios: Vec<(usize, &'a Expr, &'a Expr, Vec<usize>)>,
    tipos: HashMap<Lugar, Tipo>,
    /// Quanto outra variável anda de cada vez: o `salto` de `limite += salto`.
    passos: HashSet<Lugar>,
    /// As que aparecem sozinhas entre colchetes.
    indexam: HashSet<Lugar>,
}

/// O que é preciso saber das leituras: o número de cada função e de cada laço
/// pelo trecho dele no código.
pub struct Numeros<'a> {
    pub principais: &'a [usize],
    pub funcoes: &'a HashMap<(u32, u32), usize>,
    pub lacos: &'a HashMap<(u32, u32), usize>,
    pub quantas: usize,
}

fn chave(s: Span) -> (u32, u32) {
    (s.inicio, s.fim)
}

fn nomes_do_alvo(a: &Alvo, f: &mut dyn FnMut(&str)) {
    match a {
        Alvo::Nome(d) => f(&d.nome),
        Alvo::Tupla(xs, _) => xs.iter().for_each(|x| nomes_do_alvo(x, f)),
        Alvo::Vetor { itens, resto, .. } => {
            itens.iter().for_each(|x| nomes_do_alvo(x, f));
            if let Some(d) = resto {
                f(&d.nome);
            }
        }
        Alvo::Registro(cs, _) => cs.iter().for_each(|c| nomes_do_alvo(&c.alvo, f)),
    }
}

fn sem_desembrulhar(e: &Expr) -> &Expr {
    match &e.tipo {
        ExprK::Desembrulhar(x) => sem_desembrulhar(x),
        _ => e,
    }
}

/// `v`, `isto.itens`, `p.topo`.
fn caminho(e: &Expr) -> Option<Vec<String>> {
    match &e.tipo {
        ExprK::Nome(n) => Some(vec![n.clone()]),
        ExprK::Membro { objeto, nome, .. } => {
            let mut c = caminho(objeto)?;
            c.push(nome.clone());
            Some(c)
        }
        ExprK::Desembrulhar(x) => caminho(x),
        _ => None,
    }
}

fn numero(e: &Expr) -> Option<i64> {
    match &sem_desembrulhar(e).tipo {
        ExprK::Inteiro(n) => Some(*n),
        ExprK::Unaria(OpUn::Neg, x) => numero(x).map(|n| -n),
        _ => None,
    }
}

/// `tamanho(v)` e `v.tamanho()`.
fn eh_tamanho(e: &Expr) -> bool {
    let ExprK::Chamada { funcao, args } = &e.tipo else {
        return false;
    };
    match &funcao.tipo {
        ExprK::Nome(n) => n == "tamanho" && args.len() == 1,
        ExprK::Membro { nome, .. } => nome == "tamanho" && args.is_empty(),
        _ => false,
    }
}

/// `(a + b) / 2`, `a + (b - a) / 2`: o meio entre `a` e `b`.
fn meio(e: &Expr) -> Option<(&Expr, &Expr)> {
    let metade = |e: &'_ Expr| -> bool {
        matches!(&e.tipo, ExprK::Binaria(OpBin::Div | OpBin::DivInt, _, d) if numero(d) == Some(2))
            || matches!(&e.tipo, ExprK::Binaria(OpBin::DeslDir, _, d) if numero(d) == Some(1))
    };
    let ExprK::Binaria(op, x, y) = &sem_desembrulhar(e).tipo else {
        // `inteiro((a + b) / 2)`, `((a + b) / 2).truncar()`
        let ExprK::Chamada { funcao, args } = &sem_desembrulhar(e).tipo else {
            return None;
        };
        return match (&funcao.tipo, args.as_slice()) {
            (ExprK::Nome(n), [a]) if n == "inteiro" || n == "piso" => meio(&a.valor),
            (ExprK::Membro { objeto, nome, .. }, [])
                if nome == "truncar" || nome == "arredondarParaBaixo" =>
            {
                meio(objeto)
            }
            _ => None,
        };
    };
    if metade(sem_desembrulhar(e)) {
        return match &sem_desembrulhar(x).tipo {
            ExprK::Binaria(OpBin::Soma, a, b) if numero(b).is_none() => Some((a, b)),
            _ => None,
        };
    }
    if *op == OpBin::Soma && metade(sem_desembrulhar(y)) {
        if let ExprK::Binaria(_, d, _) = &sem_desembrulhar(y).tipo {
            if let ExprK::Binaria(OpBin::Sub, b, a) = &sem_desembrulhar(d).tipo {
                if caminho(a).is_some() && caminho(a) == caminho(x) {
                    return Some((x, b));
                }
            }
        }
    }
    None
}

impl<'a> Analise<'a> {
    fn resolver(&self, em: usize, c: &[String]) -> Option<Lugar> {
        let raiz = c.first()?;
        if raiz == "isto" {
            let classe = self.classe_de(em)?;
            return (c.len() > 1).then(|| Lugar {
                escopo: Escopo::Classe(classe.to_string()),
                caminho: c[1..].to_vec(),
                onde: None,
            });
        }
        for b in &self.vistas[em].blocos {
            if self.locais.get(b).is_some_and(|ns| ns.contains(raiz)) {
                return Some(Lugar {
                    escopo: if self.funcoes[b.0].principal {
                        Escopo::Global
                    } else {
                        Escopo::Funcao(b.0)
                    },
                    caminho: c.to_vec(),
                    onde: b.1,
                });
            }
        }
        self.globais.contains(raiz).then(|| Lugar {
            escopo: Escopo::Global,
            caminho: c.to_vec(),
            onde: None,
        })
    }

    /// A função do ponto `em`.
    fn funcao(&self, em: usize) -> usize {
        self.vistas[em].blocos[0].0
    }

    /// O número do ponto do código que tem estes blocos em volta.
    fn vista(&mut self, v: Vista) -> usize {
        if let Some(&k) = self.numero_da_vista.get(&v) {
            return k;
        }
        self.vistas.push(v.clone());
        self.numero_da_vista.insert(v, self.vistas.len() - 1);
        self.vistas.len() - 1
    }

    fn lugar(&self, em: usize, e: &Expr) -> Option<Lugar> {
        self.resolver(em, &caminho(e)?)
    }

    fn tipo(&self, l: &Lugar) -> Tipo {
        self.tipos.get(l).copied().unwrap_or(Tipo::Dado)
    }

    fn eh_param(&self, l: &Lugar) -> bool {
        matches!(&l.escopo, Escopo::Funcao(f) if l.caminho.len() == 1 && l.onde.is_none()
            && self.funcoes[*f].params.contains(&l.caminho[0]))
    }

    /// As funções do programa que uma chamada pode rodar.
    fn atendem(&self, em: usize, f: &Expr) -> Vec<usize> {
        match &f.tipo {
            ExprK::Nome(n) => self
                .por_nome
                .get(n)
                .into_iter()
                .flatten()
                .copied()
                .filter(|&k| self.funcoes[k].classe.is_none())
                .collect(),
            ExprK::Membro { objeto, nome, .. } => {
                let da_classe = matches!(&objeto.tipo, ExprK::Nome(n) if n == "isto")
                    .then(|| self.classe_de(em))
                    .flatten();
                let ks: Vec<usize> = self
                    .por_nome
                    .get(nome)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|&k| self.funcoes[k].classe.is_some())
                    .collect();
                match da_classe {
                    Some(c) => {
                        let dela: Vec<usize> = ks
                            .iter()
                            .copied()
                            .filter(|&k| self.funcoes[k].classe.as_deref() == Some(c))
                            .collect();
                        if dela.is_empty() {
                            ks
                        } else {
                            dela
                        }
                    }
                    None => ks,
                }
            }
            _ => Vec::new(),
        }
    }

    fn classe_de(&self, em: usize) -> Option<&str> {
        let mut fs = self.vistas[em].blocos.iter();
        fs.find_map(|b| self.funcoes[b.0].classe.as_deref())
    }

    /// A chamada de uma função que só escolhe um dos argumentos (`minimo(a, b)`
    /// ou uma feita pelo aluno): os argumentos que ela pode devolver.
    fn escolhe(
        &self,
        em: usize,
        f: &Expr,
        args: &'a [gandr_sintaxe::ast::Arg],
    ) -> Option<Vec<&'a Expr>> {
        if let ExprK::Nome(n) = &f.tipo {
            if matches!(n.as_str(), "minimo" | "maximo" | "min" | "max")
                && args.len() > 1
                && !self.por_nome.contains_key(n)
            {
                return Some(args.iter().map(|a| &a.valor).collect());
            }
        }
        let alvos = self.atendem(em, f);
        let [k] = alvos.as_slice() else { return None };
        let params = &self.funcoes[*k].params;
        let mut saem = Vec::new();
        for (_, r) in self.retornos.get(k)? {
            let nomes = match &r.tipo {
                ExprK::Ternario(_, a, b) => vec![&**a, &**b],
                _ => vec![*r],
            };
            for n in nomes {
                let ExprK::Nome(n) = &n.tipo else { return None };
                let p = params.iter().position(|p| p == n)?;
                saem.push(&args.get(p)?.valor);
            }
        }
        (saem.len() > 1).then_some(saem)
    }

    /// O tipo do que a expressão dá, com o que já se sabe das variáveis.
    fn tipo_de(&self, em: usize, e: &'a Expr) -> Tipo {
        if numero(e).is_some() {
            return Tipo::Fixo;
        }
        if eh_tamanho(e) {
            return Tipo::Tamanho;
        }
        if let Some((a, b)) = meio(e) {
            let (a, b) = (self.tipo_de(em, a), self.tipo_de(em, b));
            return match a.min(b) {
                Tipo::Nada => a.max(b),
                _ if a == Tipo::Dado || b == Tipo::Dado => Tipo::Dado,
                _ => Tipo::Livre,
            };
        }
        match &e.tipo {
            ExprK::Nome(_) | ExprK::Membro { .. } => match self.lugar(em, e) {
                Some(l) => self.tipo(&l),
                None => Tipo::Dado,
            },
            ExprK::Desembrulhar(x) => self.tipo_de(em, x),
            ExprK::Binaria(OpBin::Soma, a, b) => {
                match (self.tipo_de(em, a), self.tipo_de(em, b)) {
                    (Tipo::Nada, x) | (x, Tipo::Nada) => x,
                    // `i + v[i]`: até onde se vai a partir de `i`
                    (x, y) => x.max(y),
                }
            }
            ExprK::Binaria(OpBin::Sub, a, b) => {
                match (self.tipo_de(em, a), self.tipo_de(em, b)) {
                    // a última posição
                    (Tipo::Tamanho, Tipo::Fixo) if numero(b).is_some() => Tipo::Livre,
                    (Tipo::Nada, x) | (x, Tipo::Nada) => x,
                    (Tipo::Livre | Tipo::Tamanho, Tipo::Livre | Tipo::Dado) => Tipo::Tamanho,
                    (x, _) => x,
                }
            }
            ExprK::Binaria(OpBin::Resto, ..) => Tipo::Livre,
            // o filho e o pai num heap: `2 * i + 1`, `(i - 1) / 2`
            ExprK::Binaria(OpBin::Mul, a, b) => {
                let x = if numero(a) == Some(2) {
                    b
                } else if numero(b) == Some(2) {
                    a
                } else {
                    return Tipo::Dado;
                };
                match self.tipo_de(em, x) {
                    Tipo::Fixo => Tipo::Tamanho,
                    t => t,
                }
            }
            ExprK::Binaria(OpBin::Div | OpBin::DivInt, a, d) => {
                let (a, d) = (sem_desembrulhar(a), numero(d));
                match self.tipo_de(em, a) {
                    Tipo::Livre if d == Some(2) => Tipo::Livre,
                    Tipo::Livre => Tipo::Dado,
                    t => t,
                }
            }
            ExprK::Ternario(_, a, b) | ExprK::Coalescencia(a, b) => {
                self.tipo_de(em, a).max(self.tipo_de(em, b))
            }
            ExprK::Chamada { funcao: f, args } => {
                if let Some(xs) = self.escolhe(em, f, args) {
                    return xs
                        .into_iter()
                        .map(|x| self.tipo_de(em, x))
                        .max()
                        .unwrap_or(Tipo::Dado);
                }
                if let (ExprK::Nome(n), [a]) = (&f.tipo, args.as_slice()) {
                    if n == "inteiro" || n == "piso" {
                        return self.tipo_de(em, &a.valor);
                    }
                }
                let ks = self.atendem(em, f);
                ks.iter()
                    .map(|&k| self.devolvem[k])
                    .max()
                    .unwrap_or(Tipo::Dado)
            }
            _ => Tipo::Dado,
        }
    }

    /// O tipo de cada variável, pelo que ela recebe no programa inteiro.
    fn descobrir_tipos(&mut self) {
        let mut passos: HashSet<Lugar> = HashSet::new();
        for (l, ds) in &self.defs {
            for d in ds {
                match d {
                    Def::Soma(e, f) => passos.extend(self.lugar(*f, e)),
                    Def::Expr(e, f) => {
                        if let ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b) = &e.tipo {
                            if self.lugar(*f, a).as_ref() == Some(l) {
                                passos.extend(self.lugar(*f, b));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        // quem indexa ou é a volta de um laço diz posição, mesmo se também é somado
        let sozinhas = self.indices.iter().filter_map(|x| self.lugar(x.em, x.expr));
        self.indexam = sozinhas.collect();
        passos.retain(|l| !self.indexam.contains(l));
        for v in &self.voltas {
            passos.remove(&v.var);
        }
        self.passos = passos;
        let lugares: Vec<Lugar> = self.defs.keys().cloned().collect();
        for l in &lugares {
            self.tipos.insert(l.clone(), Tipo::Nada);
        }
        for _ in 0..12 {
            let mut mudou = false;
            for l in &lugares {
                let novo = self.tipo_pelas_defs(l);
                if self.tipos.insert(l.clone(), novo) != Some(novo) {
                    mudou = true;
                }
            }
            for k in 0..self.funcoes.len() {
                let rs = self.retornos.get(&k).into_iter().flatten();
                let novo = rs.map(|(em, r)| self.tipo_de(*em, r)).max();
                let novo = novo.unwrap_or(Tipo::Dado);
                mudou |= std::mem::replace(&mut self.devolvem[k], novo) != novo;
            }
            if !mudou {
                break;
            }
        }
    }

    fn tipo_pelas_defs(&self, l: &Lugar) -> Tipo {
        let mut anda = false;
        let mut achado = Tipo::Nada;
        for d in &self.defs[l] {
            let t = match d {
                Def::Anda => {
                    anda = true;
                    continue;
                }
                Def::Dado => Tipo::Dado,
                Def::Escala if self.indexam.contains(l) => {
                    anda = true;
                    continue;
                }
                Def::Escala => Tipo::Tamanho,
                Def::Soma(e, f) => match self.tipo_de(*f, e) {
                    Tipo::Fixo | Tipo::Tamanho => {
                        anda = true;
                        continue;
                    }
                    Tipo::Nada => continue,
                    // somando valores: é uma soma, e não uma posição
                    _ => Tipo::Dado,
                },
                // `x = x * 2`: só é posição se indexa alguma coisa
                Def::Expr(e, f)
                    if matches!(&e.tipo, ExprK::Binaria(OpBin::Mul | OpBin::Div | OpBin::DivInt, a, _)
                        if self.lugar(*f, a).as_ref() == Some(l)) =>
                {
                    if self.indexam.contains(l) {
                        anda = true;
                        continue;
                    }
                    match &e.tipo {
                        ExprK::Binaria(_, _, b) if numero(b).is_some() => Tipo::Tamanho,
                        _ => Tipo::Dado,
                    }
                }
                Def::Expr(e, f) => {
                    // `x = x + 1`
                    if let ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b) = &e.tipo {
                        let ela = |e: &Expr| self.lugar(*f, e).as_ref() == Some(l);
                        if ela(a) || ela(b) {
                            match self.tipo_de(*f, if ela(a) { b } else { a }) {
                                Tipo::Fixo | Tipo::Tamanho => {
                                    anda = true;
                                    continue;
                                }
                                Tipo::Nada => continue,
                                _ => return Tipo::Dado,
                            }
                        }
                    }
                    self.tipo_de(*f, e)
                }
            };
            if t == Tipo::Dado {
                return Tipo::Dado;
            }
            achado = achado.max(t);
        }
        match achado {
            Tipo::Nada if !anda => Tipo::Nada,
            _ if self.passos.contains(l) => Tipo::Tamanho,
            _ if anda => Tipo::Livre,
            _ => achado,
        }
    }

    /// As variáveis que dizem, sozinhas ou com um tanto somado, a posição que
    /// a expressão dá.
    fn posicoes(&self, em: usize, e: &'a Expr) -> Vec<Lugar> {
        if let Some((a, b)) = meio(e) {
            let mut v = self.posicoes(em, a);
            v.extend(self.posicoes(em, b));
            return v;
        }
        match &e.tipo {
            ExprK::Nome(_) | ExprK::Membro { .. } => self.lugar(em, e).into_iter().collect(),
            ExprK::Desembrulhar(x) => self.posicoes(em, x),
            ExprK::Binaria(OpBin::Soma, a, b) => {
                let mut v = Vec::new();
                for x in [a, b] {
                    if self.tipo_de(em, x) == Tipo::Livre {
                        v.extend(self.posicoes(em, x));
                    }
                }
                if v.is_empty() && numero(b).is_some() {
                    return self.posicoes(em, a);
                }
                if v.is_empty() && numero(a).is_some() {
                    return self.posicoes(em, b);
                }
                v
            }
            ExprK::Binaria(OpBin::Sub, a, _) => self.posicoes(em, a),
            ExprK::Ternario(_, a, b) | ExprK::Coalescencia(a, b) => {
                let mut v = self.posicoes(em, a);
                v.extend(self.posicoes(em, b));
                v
            }
            ExprK::Chamada { funcao: f, args } => {
                if let Some(xs) = self.escolhe(em, f, args) {
                    return xs.into_iter().flat_map(|x| self.posicoes(em, x)).collect();
                }
                match (&f.tipo, args.as_slice()) {
                    (ExprK::Nome(n), [a]) if n == "inteiro" || n == "piso" => {
                        self.posicoes(em, &a.valor)
                    }
                    _ => Vec::new(),
                }
            }
            _ => Vec::new(),
        }
    }

    /// As posições da expressão que não são um tamanho nem um número fixo.
    fn que_andam(&self, em: usize, e: &'a Expr) -> Vec<Lugar> {
        if matches!(self.tipo_de(em, e), Tipo::Fixo | Tipo::Tamanho) {
            return Vec::new();
        }
        let mut v = self.posicoes(em, e);
        v.retain(|l| self.tipo(l) == Tipo::Livre);
        v
    }
}

/// Junta o que o código diz, sem tirar nenhuma conclusão.
fn coletar<'a>(p: &'a Projeto, n: &Numeros) -> Analise<'a> {
    let mut an = Analise {
        funcoes: (0..n.quantas)
            .map(|_| Funcao {
                params: Vec::new(),
                classe: None,
                principal: false,
            })
            .collect(),
        por_nome: HashMap::new(),
        vistas: Vec::new(),
        numero_da_vista: HashMap::new(),
        locais: HashMap::new(),
        globais: HashSet::new(),
        devolvem: vec![Tipo::Nada; n.quantas],
        defs: HashMap::new(),
        mudam: HashMap::new(),
        constantes: HashSet::new(),
        sem_lugar: HashSet::new(),
        indices: Vec::new(),
        voltas: Vec::new(),
        enumeram: Vec::new(),
        comparacoes: Vec::new(),
        chamadas: Vec::new(),
        retornos: HashMap::new(),
        atribuicoes: Vec::new(),
        contagens: Vec::new(),
        meios: Vec::new(),
        tipos: HashMap::new(),
        passos: HashSet::new(),
        indexam: HashSet::new(),
    };
    // primeiro, de quem é cada nome
    for (m, &principal) in p.modulos.iter().zip(n.principais) {
        an.funcoes[principal].principal = true;
        visitar(&m.arvore.instrucoes, &mut |pilha| {
            let antes = &pilha[..pilha.len() - 1];
            let vista = vista_de(antes, principal, n);
            let Some(no) = pilha.last() else { return };
            let mut declarar = |bloco: Bloco, a: &Alvo| {
                nomes_do_alvo(a, &mut |x| {
                    an.locais.entry(bloco).or_default().insert(x.to_string());
                })
            };
            match no {
                No::F(f) => {
                    let Some(&k) = n.funcoes.get(&chave(f.span)) else {
                        return;
                    };
                    let classe = antes.iter().rev().find_map(|x| match x {
                        No::C(c) => Some(Some(c.nome.nome.clone())),
                        No::F(_) => Some(None),
                        _ => None,
                    });
                    let g = &mut an.funcoes[k];
                    g.classe = classe.flatten();
                    g.params = f
                        .params
                        .iter()
                        .map(|q| q.decl.nome.clone())
                        .filter(|q| q != "isto")
                        .collect();
                    let params = g.params.iter().cloned();
                    an.locais.entry((k, None)).or_default().extend(params);
                    if let Some(d) = &f.nome {
                        an.por_nome.entry(d.nome.clone()).or_default().push(k);
                    }
                }
                No::I(i) => match &i.tipo {
                    InstrK::Var { alvo, .. } => declarar(vista.blocos[0], alvo),
                    InstrK::ParaCada { alvo, .. } => {
                        declarar((vista.blocos[0].0, Some(chave(i.span))), alvo)
                    }
                    InstrK::ParaNumerico { var, .. } => {
                        let bloco = (vista.blocos[0].0, Some(chave(i.span)));
                        let ns = an.locais.entry(bloco).or_default();
                        ns.insert(var.nome.clone());
                    }
                    _ => {}
                },
                No::E(e) => {
                    if let ExprK::Compreensao(c) = &e.tipo {
                        for x in &c.clausulas {
                            if let Clausula::Para { alvo, .. } = x {
                                declarar((vista.blocos[0].0, Some(chave(e.span))), alvo);
                            }
                        }
                    }
                }
                _ => {}
            }
        });
    }
    for &k in n.principais {
        let nomes = an.locais.get(&(k, None)).cloned();
        an.globais.extend(nomes.unwrap_or_default());
    }
    // depois, quem recebe, quem indexa e quem se compara
    for (m, &principal) in p.modulos.iter().zip(n.principais) {
        visitar(&m.arvore.instrucoes, &mut |pilha| {
            let antes = &pilha[..pilha.len() - 1];
            // um laço e uma compreensão já enxergam as variáveis que criam
            let em = an.vista(vista_de(pilha, principal, n));
            let mut lacos: Vec<usize> = Vec::new();
            for x in antes {
                match x {
                    No::F(_) => lacos.clear(),
                    No::I(i) => lacos.extend(n.lacos.get(&chave(i.span))),
                    _ => {}
                }
            }
            match pilha[pilha.len() - 1] {
                No::I(i) => an.instrucao(i, em, lacos, n),
                No::E(e) => an.expressao(e, antes.last(), em, lacos),
                No::F(f) => {
                    if let CorpoFuncao::Expr(e) = &f.corpo {
                        let k = an.funcao(em);
                        an.retornos.entry(k).or_default().push((em, e));
                    }
                }
                No::C(c) => {
                    for x in &c.membros {
                        let MembroK::Campo { decl, valor, .. } = &x.k else {
                            continue;
                        };
                        let l = Lugar {
                            escopo: Escopo::Classe(c.nome.nome.clone()),
                            caminho: vec![decl.nome.clone()],
                            onde: None,
                        };
                        let ds = an.defs.entry(l).or_default();
                        if let Some(v) = valor {
                            ds.push(Def::Expr(v, em));
                        }
                    }
                }
                _ => {}
            }
        });
    }
    // um parâmetro recebe o que cada chamada passa
    let mut passam: Vec<(Lugar, &'a Expr, usize)> = Vec::new();
    for c in &an.chamadas {
        for &k in &c.alvos {
            for (q, a) in an.funcoes[k].params.iter().zip(&c.args) {
                passam.push((do_param(k, q), a, c.em));
            }
        }
    }
    for (l, e, f) in passam {
        an.defs.entry(l).or_default().push(Def::Expr(e, f));
    }
    for k in 0..an.funcoes.len() {
        for q in an.funcoes[k].params.clone() {
            // ninguém chama por este nome: não se sabe o que chega
            let ds = an.defs.entry(do_param(k, &q)).or_default();
            if ds.is_empty() {
                ds.push(Def::Anda);
            }
        }
    }
    an
}

fn do_param(funcao: usize, nome: &str) -> Lugar {
    Lugar {
        escopo: Escopo::Funcao(funcao),
        caminho: vec![nome.to_string()],
        onde: None,
    }
}

/// Os blocos em volta do último nó da pilha, com ele, do de dentro para o de fora.
fn vista_de(pilha: &[No], principal: usize, n: &Numeros) -> Vista {
    let mut blocos: Vec<Bloco> = vec![(principal, None)];
    let mut funcao = principal;
    for (k, x) in pilha.iter().enumerate() {
        match x {
            No::F(f) => {
                if let Some(&k) = n.funcoes.get(&chave(f.span)) {
                    funcao = k;
                    blocos.push((k, None));
                }
            }
            // o corpo da função é a própria função
            // (nem o de `var a, b = 1, 2`, que não abre bloco nenhum)
            No::B(b)
                if b.span != Span::new(0, 0)
                    && !matches!(pilha.get(k.wrapping_sub(1)), Some(No::F(_))) =>
            {
                blocos.push((funcao, Some(chave(b.span))));
            }
            No::I(i)
                if matches!(
                    i.tipo,
                    InstrK::ParaNumerico { .. } | InstrK::ParaCada { .. } | InstrK::ParaC { .. }
                ) =>
            {
                blocos.push((funcao, Some(chave(i.span))));
            }
            No::E(e) if matches!(e.tipo, ExprK::Compreensao(_)) => {
                blocos.push((funcao, Some(chave(e.span))));
            }
            _ => {}
        }
    }
    blocos.reverse();
    Vista { blocos }
}

impl<'a> Analise<'a> {
    fn definir(&mut self, l: Option<Lugar>, d: Def<'a>, lacos: &[usize]) {
        let Some(l) = l else { return };
        if let Def::Expr(e, f) = &d {
            if numero(e) == Some(-1) {
                self.sem_lugar.insert(l.clone());
            }
            self.atribuicoes.push((*f, l.clone(), e, lacos.to_vec()));
        }
        self.mudam
            .entry(l.clone())
            .or_default()
            .push(lacos.to_vec());
        self.defs.entry(l).or_default().push(d);
    }

    fn do_nome(&self, em: usize, nome: &str) -> Option<Lugar> {
        self.resolver(em, &[nome.to_string()])
    }

    fn volta(
        &mut self,
        em: usize,
        nome: &str,
        (inicio, fim): (&'a Expr, &'a Expr),
        (aberto, desce): (bool, bool),
        lacos: &[usize],
        laco: Option<usize>,
    ) {
        let Some(var) = self.do_nome(em, nome) else {
            return;
        };
        self.definir(Some(var.clone()), Def::Anda, lacos);
        self.voltas.push(Volta {
            em,
            var,
            inicio,
            fim,
            aberto,
            desce,
            laco,
        });
    }

    /// `para x em ...`: um intervalo de números, os pares de `enumerar` ou os itens.
    fn para_cada(
        &mut self,
        alvo: &'a Alvo,
        iteravel: &'a Expr,
        em: usize,
        lacos: &[usize],
        laco: Option<usize>,
    ) {
        match (&sem_desembrulhar(iteravel).tipo, alvo) {
            (
                ExprK::Intervalo {
                    inicio,
                    fim,
                    inclusivo,
                    passo,
                },
                Alvo::Nome(d),
            ) => {
                let desce = passo.as_deref().and_then(numero).is_some_and(|x| x < 0);
                self.volta(em, &d.nome, (inicio, fim), (!inclusivo, desce), lacos, laco);
                return;
            }
            (ExprK::Chamada { funcao: f, args }, Alvo::Tupla(xs, _)) if args.is_empty() => {
                if let (ExprK::Membro { objeto, nome, .. }, [Alvo::Nome(i), item]) =
                    (&f.tipo, xs.as_slice())
                {
                    if nome == "enumerar" {
                        let l = self.do_nome(em, &i.nome);
                        if let (Some(l), Some(base)) = (&l, self.lugar(em, objeto)) {
                            self.enumeram.push((l.clone(), base));
                        }
                        self.definir(l, Def::Anda, lacos);
                        nomes_do_alvo(item, &mut |x| {
                            let l = self.do_nome(em, x);
                            self.definir(l, Def::Dado, lacos);
                        });
                        return;
                    }
                }
            }
            _ => {}
        }
        nomes_do_alvo(alvo, &mut |x| {
            let l = self.do_nome(em, x);
            self.definir(l, Def::Dado, lacos);
        });
    }

    fn instrucao(
        &mut self,
        i: &'a gandr_sintaxe::ast::Instr,
        em: usize,
        mut lacos: Vec<usize>,
        n: &Numeros,
    ) {
        let laco = n.lacos.get(&chave(i.span)).copied();
        lacos.extend(laco);
        match &i.tipo {
            InstrK::Var {
                alvo,
                valor: Some(v),
                constante,
                ..
            } => {
                let mut pares: Vec<(&'a Alvo, Option<&'a Expr>)> = Vec::new();
                match (alvo, &v.tipo) {
                    (Alvo::Tupla(xs, _), ExprK::Tupla(vs)) if xs.len() == vs.len() => {
                        pares.extend(xs.iter().zip(vs.iter().map(Some)))
                    }
                    (Alvo::Nome(_), _) => pares.push((alvo, Some(v))),
                    _ => pares.push((alvo, None)),
                }
                for (a, v) in pares {
                    match (a, v) {
                        (Alvo::Nome(d), Some(v)) => {
                            let l = self.do_nome(em, &d.nome);
                            if *constante {
                                self.constantes.extend(l.clone());
                            }
                            self.definir(l, Def::Expr(v, em), &lacos);
                        }
                        _ => nomes_do_alvo(a, &mut |x| {
                            let l = self.do_nome(em, x);
                            self.definir(l, Def::Dado, &lacos);
                        }),
                    }
                }
            }
            InstrK::Atribuicao {
                alvo, op, valor, ..
            } => {
                let pares: Vec<(&'a Expr, Option<&'a Expr>)> = match (&alvo.tipo, &valor.tipo) {
                    (ExprK::Tupla(xs), ExprK::Tupla(vs)) if xs.len() == vs.len() => {
                        xs.iter().zip(vs.iter().map(Some)).collect()
                    }
                    (ExprK::Tupla(xs), _) => xs.iter().map(|x| (x, None)).collect(),
                    _ => vec![(alvo, Some(valor))],
                };
                for (a, v) in pares {
                    let l = self.lugar(em, a);
                    let d = match (op, v) {
                        (None, Some(v)) => Def::Expr(v, em),
                        (Some(OpBin::Soma | OpBin::Sub), Some(v)) => Def::Soma(v, em),
                        (Some(OpBin::Mul | OpBin::Div | OpBin::DivInt), Some(v))
                            if numero(v).is_some() =>
                        {
                            Def::Escala
                        }
                        _ => Def::Dado,
                    };
                    self.definir(l, d, &lacos);
                }
            }
            InstrK::Incremento { alvo, .. } => {
                let l = self.lugar(em, alvo);
                self.definir(l, Def::Anda, &lacos);
            }
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                ..
            } => {
                let desce = passo.as_ref().and_then(numero).is_some_and(|x| x < 0);
                self.volta(em, &var.nome, (inicio, fim), (false, desce), &lacos, laco);
            }
            InstrK::ParaCada { alvo, iteravel, .. } => {
                self.para_cada(alvo, iteravel, em, &lacos, laco)
            }
            InstrK::Enquanto { cond, .. }
            | InstrK::Fazer { cond, .. }
            | InstrK::ParaC {
                cond: Some(cond), ..
            } => self.condicao(cond, em, laco),
            InstrK::Repita { cond, .. } => self.condicao(cond, em, None),
            InstrK::Retorna(Some(e)) => {
                let k = self.funcao(em);
                self.retornos.entry(k).or_default().push((em, e));
            }
            _ => {}
        }
    }

    /// As comparações da condição de um laço dizem até onde ele vai.
    fn condicao(&mut self, e: &'a Expr, em: usize, laco: Option<usize>) {
        match &e.tipo {
            ExprK::Logica(_, a, b) => {
                self.condicao(a, em, laco);
                self.condicao(b, em, laco);
            }
            ExprK::Comparacao(a, xs) => {
                let mut esq: &'a Expr = a;
                for (op, dir, _) in xs {
                    self.comparacoes.push(Comparada {
                        em,
                        esq,
                        op: *op,
                        dir,
                        do_laco: laco,
                    });
                    esq = dir;
                }
            }
            _ => {}
        }
    }

    fn expressao(&mut self, e: &'a Expr, pai: Option<&No<'a>>, em: usize, lacos: Vec<usize>) {
        match &e.tipo {
            ExprK::Indice(..) => {
                if let Some(No::E(p)) = pai {
                    if matches!(&p.tipo, ExprK::Indice(o, _) if std::ptr::eq(&**o, e)) {
                        return;
                    }
                }
                let mut is: Vec<&'a Expr> = Vec::new();
                let mut x = e;
                while let ExprK::Indice(o, i) = &sem_desembrulhar(x).tipo {
                    is.insert(0, i);
                    x = o;
                }
                let Some(base) = self.lugar(em, x) else {
                    return;
                };
                for (eixo, expr) in is.into_iter().enumerate().take(2) {
                    self.indices.push(Indexado {
                        base: base.clone(),
                        eixo: eixo as u8,
                        expr,
                        em,
                        lacos: lacos.clone(),
                    });
                }
            }
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                ..
            } => {
                let Some(base) = self.lugar(em, objeto) else {
                    return;
                };
                for expr in [inicio, fim].into_iter().flatten() {
                    self.indices.push(Indexado {
                        base: base.clone(),
                        eixo: 0,
                        expr,
                        em,
                        lacos: lacos.clone(),
                    });
                }
            }
            ExprK::Chamada { funcao: f, args } => {
                if let ExprK::Membro { objeto, nome, .. } = &f.tipo {
                    // os métodos do vetor e do texto que recebem posições
                    let quantos = match (nome.as_str(), args.len()) {
                        ("trocar", 2) | ("fatiar" | "subtexto", 1 | 2) => args.len(),
                        ("inserir", 2) => 1,
                        ("remover", 1) => 1,
                        _ => 0,
                    };
                    if quantos > 0 && !self.por_nome.contains_key(nome) {
                        if let Some(base) = self.lugar(em, objeto) {
                            for a in &args[..quantos] {
                                self.indices.push(Indexado {
                                    base: base.clone(),
                                    eixo: 0,
                                    expr: &a.valor,
                                    em,
                                    lacos: lacos.clone(),
                                });
                            }
                        }
                    }
                }
                let alvos = self.atendem(em, f);
                if !alvos.is_empty() {
                    self.chamadas.push(Chamada {
                        em,
                        alvos,
                        objeto: match &f.tipo {
                            ExprK::Membro { objeto, .. } => Some(objeto),
                            _ => None,
                        },
                        args: args.iter().map(|a| &a.valor).collect(),
                        chave: e,
                    });
                }
            }
            ExprK::Novo { classe, args, .. } => {
                let alvos: Vec<usize> = self
                    .por_nome
                    .get("construtor")
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|&k| self.funcoes[k].classe.as_deref() == Some(classe))
                    .collect();
                if !alvos.is_empty() {
                    self.chamadas.push(Chamada {
                        em,
                        alvos,
                        objeto: None,
                        args: args.iter().map(|a| &a.valor).collect(),
                        chave: e,
                    });
                }
            }
            ExprK::Comparacao(a, xs) => {
                let mut esq: &'a Expr = a;
                for (op, dir, _) in xs {
                    self.comparacoes.push(Comparada {
                        em,
                        esq,
                        op: *op,
                        dir,
                        do_laco: None,
                    });
                    esq = dir;
                }
            }
            ExprK::Compreensao(c) => {
                for x in &c.clausulas {
                    if let Clausula::Para { alvo, iteravel } = x {
                        self.para_cada(alvo, iteravel, em, &lacos, None);
                    }
                }
            }
            ExprK::Binaria(OpBin::Soma, a, b) if numero(b) == Some(1) => {
                if let ExprK::Binaria(OpBin::Sub, ate, de) = &sem_desembrulhar(a).tipo {
                    if caminho(ate).is_some() && caminho(de).is_some() {
                        self.contagens.push((em, de, ate, lacos.clone()));
                    }
                }
            }
            _ => {}
        }
        if let Some((a, b)) = meio(e) {
            self.meios.push((em, a, b, lacos));
        }
    }
}

/// O que se conclui, até não sair mais nada de novo.
struct Conclusoes {
    fatos: HashMap<Lugar, Fatos>,
    diretos: HashSet<Lugar>,
    mudou: bool,
}

impl Conclusoes {
    fn por(&mut self, l: &Lugar, base: &Lugar, eixo: u8) {
        let xs = self.fatos.entry(l.clone()).or_default();
        if l != base && xs.len() < 12 && !xs.iter().any(|(b, e)| b == base && *e == eixo) {
            xs.push((base.clone(), eixo));
            self.mudou = true;
        }
    }

    fn de(&self, l: &Lugar) -> Fatos {
        self.fatos.get(l).cloned().unwrap_or_default()
    }

    /// As estruturas (e o eixo) em que as duas dizem posição.
    fn mesma_base(&self, a: &Lugar, b: &Lugar) -> Fatos {
        let (x, y) = (self.de(a), self.de(b));
        x.into_iter().filter(|f| y.contains(f)).collect()
    }
}

/// O começo de `todo` é `parte`: o que sobra do caminho.
fn resto(todo: &Lugar, parte: &Lugar) -> Option<Vec<String>> {
    (todo.escopo == parte.escopo && todo.caminho.starts_with(&parte.caminho))
        .then(|| todo.caminho[parte.caminho.len()..].to_vec())
}

fn com(mut l: Lugar, resto: Vec<String>) -> Lugar {
    l.caminho.extend(resto);
    l
}

impl<'a> Analise<'a> {
    /// A estrutura que a função chamada vê como `base`, com o nome que ela
    /// tem para quem chamou.
    fn para_quem_chamou(&self, c: &Chamada<'a>, k: usize, base: &Lugar) -> Option<Lugar> {
        match &base.escopo {
            Escopo::Global => Some(base.clone()),
            Escopo::Classe(_) => match c.objeto {
                Some(o) if !matches!(&o.tipo, ExprK::Nome(n) if n == "isto") => {
                    Some(com(self.lugar(c.em, o)?, base.caminho.clone()))
                }
                _ => Some(base.clone()),
            },
            Escopo::Funcao(f) if *f == k => {
                let q = self.funcoes[k]
                    .params
                    .iter()
                    .position(|p| *p == base.caminho[0])?;
                let l = self.lugar(c.em, c.args.get(q)?)?;
                Some(com(l, base.caminho[1..].to_vec()))
            }
            Escopo::Funcao(_) => None,
        }
    }

    /// O contrário: o nome que `base`, de quem chamou, tem na função chamada.
    fn para_a_chamada(&self, c: &Chamada<'a>, k: usize, base: &Lugar) -> Option<Lugar> {
        for (q, a) in self.funcoes[k].params.iter().zip(&c.args) {
            if let Some(l) = self.lugar(c.em, a) {
                if let Some(r) = resto(base, &l) {
                    return Some(com(do_param(k, q), r));
                }
            }
        }
        let usa = || {
            self.indices
                .iter()
                .any(|i| self.funcao(i.em) == k && i.base == *base)
        };
        match (&base.escopo, c.objeto) {
            (Escopo::Classe(_), Some(o))
                if matches!(&o.tipo, ExprK::Nome(n) if n == "isto") && usa() =>
            {
                Some(base.clone())
            }
            (Escopo::Global, _) if usa() => Some(base.clone()),
            _ => None,
        }
    }

    /// Passa para `l` o que se sabe de `de`, se `l` pode ser uma posição.
    fn passar(&self, c: &mut Conclusoes, de: &Lugar, para: &Lugar, mesmo_fixo: bool) {
        if c.diretos.contains(para) {
            return;
        }
        match self.tipo(para) {
            Tipo::Livre => {}
            // um parâmetro que só recebe números: `intercala(v, 0, 3, 7)`
            Tipo::Fixo if mesmo_fixo && self.eh_param(para) => {}
            _ => return,
        }
        for (base, eixo) in c.de(de) {
            c.por(para, &base, eixo);
        }
    }

    fn ligar(&self, c: &mut Conclusoes, a: &Lugar, b: &Lugar, mesmo_fixo: bool) {
        self.passar(c, a, b, mesmo_fixo);
        self.passar(c, b, a, mesmo_fixo);
    }

    /// Quem indexa direto, `v[i]` e `v[i + 1]`, e quem é o começo numa soma
    /// de duas variáveis, `v[i + j]`.
    fn diretos(&self, c: &mut Conclusoes) {
        let mut duvidas: Vec<&Indexado<'a>> = Vec::new();
        for (l, base) in &self.enumeram {
            c.por(l, base, 0);
            c.diretos.insert(l.clone());
        }
        for x in &self.indices {
            let ls = if meio(x.expr).is_some() {
                self.que_andam(x.em, x.expr)
            } else if caminho(x.expr).is_some() {
                let mut v = self.posicoes(x.em, x.expr);
                v.retain(|l| !self.constantes.contains(l));
                v
            } else {
                let soma_de_dois = matches!(&sem_desembrulhar(x.expr).tipo,
                    ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b)
                        if numero(a).is_none() && numero(b).is_none());
                if soma_de_dois {
                    duvidas.push(x);
                    continue;
                }
                let mut v = self.posicoes(x.em, x.expr);
                v.retain(|l| matches!(self.tipo(l), Tipo::Livre | Tipo::Dado));
                v
            };
            for l in ls {
                c.por(&l, &x.base, x.eixo);
                if meio(x.expr).is_none() {
                    c.diretos.insert(l);
                }
            }
        }
        let certos = c.diretos.clone();
        for x in duvidas {
            let mut ls = self.posicoes(x.em, x.expr);
            ls.retain(|l| self.tipo(l) == Tipo::Livre);
            if ls
                .iter()
                .any(|l| c.de(l).contains(&(x.base.clone(), x.eixo)))
            {
                continue;
            }
            if ls.iter().any(|l| !certos.contains(l)) {
                ls.retain(|l| !certos.contains(l));
            }
            // a que muda no laço mais de fora diz onde começa; a outra, quanto andou
            let fundo = |l: &Lugar| {
                let ms = self.mudam.get(l);
                x.lacos
                    .iter()
                    .rposition(|k| ms.is_some_and(|ms| ms.iter().any(|m| m.contains(k))))
                    .map_or(0, |k| k + 1)
            };
            if let Some(l) = ls.into_iter().min_by_key(fundo) {
                c.por(&l, &x.base, x.eixo);
                c.diretos.insert(l);
            }
        }
    }

    /// Em `j = i + larg`, só o `i` diz posição: o que já indexa ou, sem
    /// nenhum, o primeiro da soma.
    fn quem_manda(&self, c: &Conclusoes, em: usize, e: &'a Expr) -> Vec<Lugar> {
        let mut ls = self.que_andam(em, e);
        // `i + larg - 1` também é a soma de dois
        let mut dentro = sem_desembrulhar(e);
        while let ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b) = &dentro.tipo {
            if numero(b).is_none() {
                break;
            }
            dentro = sem_desembrulhar(a);
        }
        let soma = matches!(&dentro.tipo, ExprK::Binaria(OpBin::Soma, ..));
        if soma && ls.len() > 1 && meio(e).is_none() {
            if ls.iter().any(|l| c.diretos.contains(l)) {
                ls.retain(|l| c.diretos.contains(l));
            } else {
                ls.truncate(1);
            }
        }
        ls
    }

    fn concluir(&self) -> Conclusoes {
        let mut c = Conclusoes {
            fatos: HashMap::new(),
            diretos: HashSet::new(),
            mudou: false,
        };
        self.diretos(&mut c);
        for _ in 0..10 {
            c.mudou = false;
            for (f, l, e, _) in &self.atribuicoes {
                if matches!(self.tipo_de(*f, e), Tipo::Fixo | Tipo::Tamanho) {
                    // `var i = ini`, com `ini` um parâmetro que só recebe números
                    if let Some(q) = self.lugar(*f, e) {
                        if self.eh_param(&q) {
                            self.passar(&mut c, l, &q, true);
                        }
                    }
                    continue;
                }
                for q in self.quem_manda(&c, *f, e) {
                    self.ligar(&mut c, l, &q, false);
                }
                self.pelo_retorno(&mut c, l, e);
            }
            // quem limita a volta de um índice; a volta de um contador não limita nada
            for v in &self.voltas {
                if !c.diretos.contains(&v.var) {
                    continue;
                }
                let comecos = self.posicoes(v.em, v.inicio);
                for q in &comecos {
                    self.passar(&mut c, &v.var, q, true);
                }
                for q in &self.posicoes(v.em, v.fim) {
                    self.passar(&mut c, &v.var, q, !comecos.is_empty());
                }
            }
            for x in &self.comparacoes {
                let (a, b) = (self.que_andam(x.em, x.esq), self.que_andam(x.em, x.dir));
                if let ([a], [b]) = (a.as_slice(), b.as_slice()) {
                    for (a, b) in [(a, b), (b, a)] {
                        if c.diretos.contains(a) {
                            self.passar(&mut c, a, b, false);
                        }
                    }
                }
            }
            for (f, a, b, _) in &self.meios {
                for x in self.que_andam(*f, a) {
                    for y in self.que_andam(*f, b) {
                        self.ligar(&mut c, &x, &y, false);
                    }
                }
            }
            for (f, de, ate, _) in &self.contagens {
                // `fim - de + 1`: mesmo que `de` tenha vindo de uma tabela de posições
                let (Some(de), Some(ate)) = (self.lugar(*f, de), self.lugar(*f, ate)) else {
                    continue;
                };
                if self.tipo(&de) >= Tipo::Dado
                    && !c.diretos.contains(&de)
                    && self.tipo(&ate) == Tipo::Livre
                {
                    for (base, eixo) in c.de(&ate) {
                        c.por(&de, &base, eixo);
                    }
                }
            }
            for x in &self.chamadas {
                self.pela_chamada(&mut c, x);
            }
            if !c.mudou {
                break;
            }
        }
        c
    }

    /// `pos = achar(v, x)`: a variável que a função devolve e a que recebe.
    fn pelo_retorno(&self, c: &mut Conclusoes, l: &Lugar, e: &'a Expr) {
        let e = match &sem_desembrulhar(e).tipo {
            ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b) if numero(b).is_some() => a,
            _ => sem_desembrulhar(e),
        };
        let Some(ch) = self.chamadas.iter().find(|x| std::ptr::eq(x.chave, e)) else {
            return;
        };
        for &k in &ch.alvos {
            for (em, r) in self.retornos.get(&k).into_iter().flatten() {
                for q in self.que_andam(*em, r) {
                    if !c.diretos.contains(l) && self.tipo(l) == Tipo::Livre {
                        for (base, eixo) in c.de(&q) {
                            if let Some(b) = self.para_quem_chamou(ch, k, &base) {
                                c.por(l, &b, eixo);
                            }
                        }
                    }
                    if !c.diretos.contains(&q) {
                        for (base, eixo) in c.de(l) {
                            if let Some(b) = self.para_a_chamada(ch, k, &base) {
                                c.por(&q, &b, eixo);
                            }
                        }
                    }
                }
            }
        }
    }

    fn pela_chamada(&self, c: &mut Conclusoes, x: &Chamada<'a>) {
        for &k in &x.alvos {
            for (p, a) in self.funcoes[k].params.iter().zip(&x.args) {
                let p = do_param(k, p);
                if self.tipo_de(x.em, a) != Tipo::Livre {
                    continue;
                }
                for q in self.que_andam(x.em, a) {
                    for (base, eixo) in c.de(&p) {
                        if let Some(b) = self.para_quem_chamou(x, k, &base) {
                            c.por(&q, &b, eixo);
                        }
                    }
                    if c.diretos.contains(&p) {
                        // dentro da função ela indexa
                        if !c.de(&q).is_empty() {
                            c.diretos.insert(q);
                        }
                        continue;
                    }
                    for (base, eixo) in c.de(&q) {
                        if let Some(b) = self.para_a_chamada(x, k, &base) {
                            c.por(&p, &b, eixo);
                        }
                    }
                }
            }
        }
    }

    /// Os pares de variáveis que limitam um trecho.
    fn pares(&self) -> Vec<Par> {
        let mut pares: Vec<Par> = Vec::new();
        let param = |l: &Lugar| self.eh_param(l);
        let ordem = |f: usize, l: &Lugar| {
            let ps = &self.funcoes[self.funcao(f)].params;
            ps.iter().position(|p| *p == l.caminho[0])
        };
        // o que não muda depois que a função começa vale do começo ao fim dela
        let quieto = |l: &Lugar| param(l) && !self.mudam.contains_key(l);
        let muda_em_laco = |l: &Lugar| {
            let ms = self.mudam.get(l);
            ms.is_some_and(|ms| ms.iter().any(|m| !m.is_empty()))
        };
        for v in &self.voltas {
            for a in self.posicoes(v.em, v.inicio) {
                for b in self.posicoes(v.em, v.fim) {
                    let (de, ate) = if v.desce {
                        (b, a.clone())
                    } else {
                        (a.clone(), b)
                    };
                    let simples = caminho(v.fim).is_some();
                    pares.push(Par {
                        em: v.em,
                        laco: if quieto(&de) && quieto(&ate) {
                            None
                        } else {
                            v.laco
                        },
                        de,
                        ate,
                        tamanho: None,
                        aberto: v.aberto && simples && !v.desce,
                    });
                }
            }
        }
        for (f, a, b, lacos) in &self.meios {
            for de in self.que_andam(*f, a) {
                for ate in self.que_andam(*f, b) {
                    pares.push(Par {
                        em: *f,
                        laco: if quieto(&de) && quieto(&ate) {
                            None
                        } else {
                            lacos.last().copied()
                        },
                        de: de.clone(),
                        ate,
                        tamanho: None,
                        aberto: false,
                    });
                }
            }
        }
        for (f, a, b, lacos) in &self.contagens {
            if let (Some(de), Some(ate)) = (self.lugar(*f, a), self.lugar(*f, b)) {
                pares.push(Par {
                    em: *f,
                    laco: lacos.last().copied(),
                    de,
                    ate,
                    tamanho: None,
                    aberto: false,
                });
            }
        }
        for x in &self.comparacoes {
            let (esq, dir) = (self.que_andam(x.em, x.esq), self.que_andam(x.em, x.dir));
            let ([esq], [dir]) = (esq.as_slice(), dir.as_slice()) else {
                continue;
            };
            let (de, ate) = match x.op {
                OpCmp::Menor | OpCmp::MenorIgual => (esq, dir),
                OpCmp::Maior | OpCmp::MaiorIgual => (dir, esq),
                OpCmp::Igual | OpCmp::Diferente => (esq, dir),
                _ => continue,
            };
            if quieto(de) && quieto(ate) {
                // `se ini >= fim { retorna }`: vale a ordem dos parâmetros
                let (de, ate) = if ordem(x.em, de) <= ordem(x.em, ate) {
                    (de, ate)
                } else {
                    (ate, de)
                };
                pares.push(Par {
                    em: x.em,
                    de: de.clone(),
                    ate: ate.clone(),
                    laco: None,
                    tamanho: None,
                    aberto: false,
                });
                continue;
            }
            if x.do_laco.is_none() || matches!(x.op, OpCmp::Igual | OpCmp::Diferente) {
                continue;
            }
            if muda_em_laco(de) && muda_em_laco(ate) {
                pares.push(Par {
                    em: x.em,
                    de: de.clone(),
                    ate: ate.clone(),
                    laco: x.do_laco,
                    tamanho: None,
                    aberto: false,
                });
            }
            // `var i = ini; enquanto i <= fim`: o trecho começa em `ini`
            for (f, l, e, _) in &self.atribuicoes {
                if self.funcao(*f) != self.funcao(x.em) || (l != de && l != ate) {
                    continue;
                }
                let outro = if l == de { ate } else { de };
                for q in self.posicoes(*f, e) {
                    if quieto(&q) && quieto(outro) && q != *outro {
                        let (de, ate) = if l == de { (&q, outro) } else { (outro, &q) };
                        pares.push(Par {
                            em: *f,
                            de: de.clone(),
                            ate: ate.clone(),
                            laco: None,
                            tamanho: None,
                            aberto: false,
                        });
                    }
                }
            }
        }
        self.janelas(&mut pares);
        // `separar(v, ini, fim)`: o trecho de quem chama é o de quem é chamado
        for _ in 0..3 {
            let mut novos: Vec<Par> = Vec::new();
            for x in &self.chamadas {
                for &k in &x.alvos {
                    let ps: Vec<(Lugar, Option<Lugar>)> = self.funcoes[k]
                        .params
                        .iter()
                        .zip(&x.args)
                        .map(|(p, a)| (do_param(k, p), self.lugar(x.em, a)))
                        .collect();
                    let recebe = |l: &Lugar| {
                        let p = ps.iter().find(|(p, a)| a.as_ref() == Some(l) && quieto(p));
                        p.map(|(p, _)| p.clone())
                    };
                    let Some(em) = self.vista_da_funcao(k) else {
                        continue;
                    };
                    // (o de um laço de lá não: `troca(v, i, j)` só mexe nas duas casas)
                    for par in pares
                        .iter()
                        .filter(|p| p.tamanho.is_none() && p.laco.is_none())
                    {
                        if self.funcao(par.em) != self.funcao(x.em) {
                            continue;
                        }
                        let (Some(de), Some(ate)) = (recebe(&par.de), recebe(&par.ate)) else {
                            continue;
                        };
                        let ja = |p: &Par| p.de == de && p.ate == ate;
                        if !pares.iter().chain(&novos).any(ja) {
                            novos.push(Par {
                                em,
                                de,
                                ate,
                                tamanho: None,
                                laco: None,
                                aberto: false,
                            });
                        }
                    }
                }
            }
            if novos.is_empty() {
                break;
            }
            pares.extend(novos);
        }
        pares
    }

    fn vista_da_funcao(&self, k: usize) -> Option<usize> {
        self.vistas.iter().position(|v| v.blocos[0] == (k, None))
    }

    /// Uma janela que anda: a mesma volta usa `v[d]` e `v[d - k]`, ou `v[ini]`
    /// e `v[ini + k]`, com `k` uma variável que guarda um tamanho.
    fn janelas(&self, pares: &mut Vec<Par>) {
        for x in &self.indices {
            let ExprK::Binaria(op @ (OpBin::Soma | OpBin::Sub), a, k) = &x.expr.tipo else {
                continue;
            };
            let (Some(a), Some(k)) = (self.lugar(x.em, a), self.lugar(x.em, k)) else {
                continue;
            };
            let tamanho = matches!(self.tipo(&k), Tipo::Fixo | Tipo::Tamanho);
            let sozinho = |y: &&Indexado| {
                y.base == x.base
                    && y.lacos == x.lacos
                    && self.lugar(y.em, y.expr).as_ref() == Some(&a)
            };
            if x.eixo != 0
                || !tamanho
                || x.lacos.is_empty()
                || !self.indices.iter().any(|y| sozinho(&y))
            {
                continue;
            }
            let (de, ate) = if *op == OpBin::Sub {
                (k.clone(), a)
            } else {
                (a, k.clone())
            };
            pares.push(Par {
                em: x.em,
                de,
                ate,
                tamanho: Some(k),
                laco: x.lacos.last().copied(),
                aberto: false,
            });
        }
    }

    /// `dims[ate + 1]`: a vizinha de fora também entra na conta, e apagar o que
    /// está fora do trecho seria mentira.
    fn passa_da_ponta(&self, par: &Par, base: &Lugar, eixo: u8) -> bool {
        self.indices.iter().any(|x| {
            if x.base != *base || x.eixo != eixo || self.funcao(x.em) != self.funcao(par.em) {
                return false;
            }
            let (ponta, v, k) = match &sem_desembrulhar(x.expr).tipo {
                ExprK::Binaria(OpBin::Soma, v, k) => (&par.ate, v, k),
                ExprK::Binaria(OpBin::Sub, v, k) => (&par.de, v, k),
                _ => return false,
            };
            numero(k).is_some_and(|k| k > 0) && self.lugar(x.em, v).as_ref() == Some(ponta)
        })
    }
}

/// Os ponteiros e os trechos do projeto.
pub fn analisar(p: &Projeto, n: &Numeros) -> Ponteiros {
    let mut an = coletar(p, n);
    an.descobrir_tipos();
    let c = an.concluir();
    let mut r = Ponteiros::default();
    for par in an.pares() {
        if par.de == par.ate {
            continue;
        }
        // de uma janela, só um dos lados é uma posição
        let bases = match &par.tamanho {
            Some(k) if par.de == *k => c.de(&par.ate),
            Some(_) => c.de(&par.de),
            None => c.mesma_base(&par.de, &par.ate),
        };
        for (base, eixo) in bases {
            if an.passa_da_ponta(&par, &base, eixo) {
                continue;
            }
            let t = Trecho {
                funcao: an.funcao(par.em),
                base,
                eixo,
                de: par.de.clone(),
                ate: par.ate.clone(),
                tamanho: par.tamanho.clone(),
                laco: par.laco,
                aberto: par.aberto,
            };
            if !r.trechos.contains(&t) {
                r.trechos.push(t);
            }
        }
    }
    for (var, fatos) in &c.fatos {
        for (base, eixo) in fatos {
            r.pontos.push(Ponto {
                var: var.clone(),
                base: base.clone(),
                eixo: *eixo,
                sem_lugar: an.sem_lugar.contains(var),
            });
        }
    }
    // a ordem em que saem é sempre a mesma: a dos nomes
    r.pontos.sort_by(|a, b| {
        (&a.var.caminho, &a.base.caminho, a.eixo).cmp(&(&b.var.caminho, &b.base.caminho, b.eixo))
    });
    r
}
