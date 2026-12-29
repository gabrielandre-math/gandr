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
    /// Só guarda uma posição por onde outra variável passou (`melhor = i`).
    pub guardada: bool,
    /// Não indexa nada: só limita quem indexa.
    pub fraca: bool,
    /// Os trechos do código em que ela indexa, quando são todos de um `se` que
    /// acaba em `retorna`: na chamada que não entra ali, ela não é posição.
    pub so_em: Vec<(u32, u32)>,
    /// O programa usa a mesma variável em mais de um laço, cada vez do começo.
    pub vida: Option<Vida>,
}

/// As vidas de uma variável que recomeça: em `para (i = 0; ...)` depois de
/// outro `para (i = 0; ...)`, o `i` do segundo não aponta para o vetor que só
/// o primeiro percorre.
#[derive(Debug, Clone, PartialEq)]
pub struct Vida {
    /// Os laços em que ela recomeça, na ordem do código.
    pub lacos: Vec<usize>,
    /// Desses, os que usam a estrutura com ela.
    pub com: Vec<usize>,
}

/// A posição que uma conta dá.
#[derive(Debug, Clone, PartialEq)]
pub enum Conta {
    Numero(i64),
    Var(Lugar),
    Tamanho(Lugar),
    /// `ordem[i]`: a posição está guardada em outro vetor.
    Casa(Lugar, Box<Conta>),
    Faz(OpBin, Box<Conta>, Box<Conta>),
}

/// Um vetor que o programa lê como uma tabela, com `larg` casas em cada linha.
#[derive(Debug, Clone, PartialEq)]
pub struct Dobra {
    pub funcao: usize,
    pub base: Lugar,
    pub larg: Conta,
    /// Quem diz isso são `p / larg` e `p % larg`, que também tiram os
    /// algarismos de um número: com duas linhas só, não dá para saber.
    pub partida: bool,
}

/// O índice escrito como conta: em `v[mes - 1]`, quem aponta é `mes - 1`, e
/// não `mes`.
#[derive(Debug, Clone, PartialEq)]
pub struct Rotulo {
    pub funcao: usize,
    pub base: Lugar,
    pub eixo: u8,
    pub texto: String,
    /// `None`: só a execução sabe quanto deu (`v[lugar(i, j)]`).
    pub conta: Option<Conta>,
    /// Os laços em volta.
    pub lacos: Vec<usize>,
    pub onde: Span,
    /// `i + j + 1`, com `i + j` já à vista: só aparece na linha que a usa.
    pub vizinha: bool,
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
    /// Onde a casa que sai da janela é descontada: `soma -= v[fim - k]`.
    pub desconta: Option<Span>,
}

/// Uma fila que dá a volta num vetor: `v[(inicio + quantos) % n]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Anel {
    pub base: Lugar,
    pub inicio: Lugar,
    pub quantos: Lugar,
    /// As funções que mudam algum deles: no meio delas a conta ainda não fecha.
    pub mudam: Vec<usize>,
}

#[derive(Debug, Default)]
pub struct Ponteiros {
    pub pontos: Vec<Ponto>,
    pub trechos: Vec<Trecho>,
    pub rotulos: Vec<Rotulo>,
    /// Os índices de cada estrutura (o número de cada variável ou conta): duas
    /// lidas com o mesmo índice são colunas da mesma tabela.
    pub indices: Vec<(Lugar, usize)>,
    /// `v[l * larg + c]`: o vetor guarda uma tabela com `larg` casas por linha.
    pub dobras: Vec<Dobra>,
    /// As buscas pela metade num intervalo de números, sem vetor nenhum.
    pub retas: Vec<Reta>,
    /// Funções em que um campo é posição de outra estrutura, e não da que
    /// costuma ser (`velhas[(isto.ini + i) % n]`, com o vetor novo já no lugar).
    pub fora: HashSet<(usize, Lugar)>,
    /// As estruturas lidas com linha e coluna.
    pub com_coluna: Vec<Lugar>,
    pub aneis: Vec<Anel>,
    /// As variáveis de fora que cada função lê.
    pub leem: HashSet<(usize, Lugar)>,
    /// De cada nome declarado dentro de um bloco, os trechos em que ele vale:
    /// ali, uma variável de fora com o mesmo nome fica escondida.
    pub de_dentro: HashMap<String, Vec<(u32, u32)>>,
}

/// `de` e `ate` fecham em volta do que se procura, sempre pelo `meio`.
#[derive(Debug, Clone, PartialEq)]
pub struct Reta {
    pub funcao: usize,
    pub de: Lugar,
    pub ate: Lugar,
    pub meio: Lugar,
}

/// As letras do rótulo mais comprido que cabe embaixo de uma casa.
const MAXIMO_DO_ROTULO: usize = 20;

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
    /// O bloco de um `se` que acaba em `retorna` e tem o acesso dentro.
    so_em: Option<(u32, u32)>,
    /// `t.fatiar(de, ate)`: o começo e o fim de um pedaço.
    fatia: bool,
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
    desconta: Option<Span>,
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
    /// As primeiras voltas da busca dos tipos: nem tudo o que cada variável
    /// recebe já foi visto.
    cedo: bool,
    /// Quanto outra variável anda de cada vez: o `salto` de `limite += salto`.
    passos: HashSet<Lugar>,
    /// As que aparecem sozinhas entre colchetes.
    indexam: HashSet<Lugar>,
    /// `x -= h`: quem anda e quanto.
    andam: HashSet<(Lugar, Lugar)>,
    /// Quantas vezes o código lê cada variável.
    vezes: HashMap<Lugar, usize>,
    /// As variáveis de fora que cada função lê.
    leem: HashSet<(usize, Lugar)>,
    /// Em que funções cada lugar muda.
    mudam_em: HashSet<(usize, Lugar)>,
    /// `p / n` e `p % n`, em que função: com os dois, `p` é a posição numa
    /// tabela de `n` colunas.
    quocientes: Vec<(usize, Lugar, Conta, bool)>,
    /// O que se tira de uma soma: o `v[d - k]` de `soma -= v[d - k]`.
    descontam: Vec<Span>,
    /// O bloco que acaba em `retorna` em volta do nó de agora.
    so_em: Option<(u32, u32)>,
    /// O trecho de cada laço e os laços em volta dele.
    trechos_dos_lacos: HashMap<usize, (Span, Vec<usize>)>,
    /// `x = e` com um valor que não depende de `x`: onde, e em que laços.
    recomecam: HashMap<Lugar, Vec<(Span, Vec<usize>)>>,
    /// O `i = 0` do cabeçalho de um `para`, e o laço.
    no_cabecalho: HashMap<(u32, u32), usize>,
}

/// O que é preciso saber das leituras: o número de cada função e de cada laço
/// pelo trecho dele no código.
pub struct Numeros<'a> {
    pub principais: &'a [usize],
    pub funcoes: &'a HashMap<(u32, u32), usize>,
    pub lacos: &'a HashMap<(u32, u32), usize>,
    pub quantas: usize,
}

fn dentro(s: Span, de: Span) -> bool {
    s.inicio >= de.inicio && s.fim <= de.fim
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

/// `r - l - 1`: a distância entre duas posições, com um tanto a mais ou a menos.
fn eh_distancia(e: &Expr) -> bool {
    match &sem_desembrulhar(e).tipo {
        ExprK::Binaria(OpBin::Sub, a, b) => {
            numero(b).is_none() && !eh_tamanho(sem_desembrulhar(a)) || eh_distancia(a)
        }
        ExprK::Binaria(OpBin::Soma, a, b) if numero(b).is_some() => eh_distancia(a),
        _ => false,
    }
}

/// As variáveis de uma conta.
fn variaveis_da<'c>(c: &'c Conta, saida: &mut Vec<&'c Lugar>) {
    match c {
        Conta::Var(l) => saida.push(l),
        Conta::Casa(_, i) => variaveis_da(i, saida),
        Conta::Faz(_, a, b) => {
            variaveis_da(a, saida);
            variaveis_da(b, saida);
        }
        Conta::Numero(_) | Conta::Tamanho(_) => {}
    }
}

/// O trecho do código como o aluno o escreveu, quando é curto.
fn escrito(p: &Projeto, e: &Expr) -> Option<String> {
    let (de, ate) = chave(e.span);
    let fim = |m: &crate::Modulo| m.base + m.fonte.texto.len() as u32;
    let m = p.modulos.iter().find(|m| de >= m.base && ate <= fim(m))?;
    let t = m
        .fonte
        .texto
        .get((de - m.base) as usize..(ate - m.base) as usize)?;
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let t = t.replace("isto.", "");
    (t.chars().count() <= MAXIMO_DO_ROTULO).then_some(t)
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

    /// A variável recebe mais coisas, que podem ainda não ter sido vistas.
    fn muda_ainda(&self, em: usize, e: &Expr) -> bool {
        let l = numero(e).is_none().then(|| self.lugar(em, e)).flatten();
        l.is_some_and(|l| self.defs.get(&l).is_some_and(|ds| ds.len() > 1))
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
                    (Tipo::Tamanho, Tipo::Fixo) if numero(b).is_some() && !eh_distancia(a) => {
                        Tipo::Livre
                    }
                    (Tipo::Nada, x) | (x, Tipo::Nada) => x,
                    (Tipo::Livre | Tipo::Tamanho, Tipo::Livre | Tipo::Dado) => Tipo::Tamanho,
                    // `ate - de` com `de` ainda só no 0 da primeira chamada
                    (Tipo::Livre, Tipo::Fixo) if self.cedo && self.muda_ainda(em, b) => Tipo::Nada,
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
        let mut andam: HashSet<(Lugar, Lugar)> = HashSet::new();
        for (l, ds) in &self.defs {
            for d in ds {
                let quanto = match d {
                    Def::Soma(e, f) => self.lugar(*f, e),
                    Def::Expr(e, f) => match &e.tipo {
                        ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b)
                            if self.lugar(*f, a).as_ref() == Some(l) =>
                        {
                            self.lugar(*f, b)
                        }
                        _ => None,
                    },
                    _ => None,
                };
                andam.extend(quanto.map(|q| (l.clone(), q)));
            }
        }
        let mut passos: HashSet<Lugar> = andam.iter().map(|(_, q)| q.clone()).collect();
        self.andam = andam;
        // quem indexa ou é a volta de um laço diz posição, mesmo se também é somado
        let sozinhas = self.indices.iter().filter_map(|x| self.lugar(x.em, x.expr));
        self.indexam = sozinhas.collect();
        passos.retain(|l| !self.indexam.contains(l));
        for v in &self.voltas {
            passos.remove(&v.var);
        }
        self.passos = passos;
        // sempre na mesma ordem: numa recursão, o que cada variável é depende
        // do que já se sabe das outras
        let mut lugares: Vec<Lugar> = self.defs.keys().cloned().collect();
        lugares.sort_by_cached_key(|l| format!("{l:?}"));
        for l in &lugares {
            self.tipos.insert(l.clone(), Tipo::Nada);
        }
        for volta in 0..24 {
            self.cedo = volta < 12;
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
            if !mudou && !self.cedo {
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
                // em `no * 3 + f`, o `f` só diz qual dos três
                let produto = |x: &Expr| {
                    matches!(&sem_desembrulhar(x).tipo, ExprK::Binaria(OpBin::Mul, p, q)
                        if numero(p).is_none() || numero(q).is_none())
                };
                if (produto(a) && numero(b).is_none()) || (produto(b) && numero(a).is_none()) {
                    return v;
                }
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
            // `(ini + k) % n`: numa roda, a conta também sai de `ini`
            ExprK::Binaria(OpBin::Resto, a, _)
                if matches!(&sem_desembrulhar(a).tipo, ExprK::Binaria(OpBin::Soma, _, k)
                    if numero(k).is_none()) =>
            {
                self.posicoes(em, a)
            }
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
        v.retain(|l| {
            self.tipo(l) == Tipo::Livre || self.tipo(l) == Tipo::Dado && self.indexam.contains(l)
        });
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
        cedo: false,
        passos: HashSet::new(),
        indexam: HashSet::new(),
        andam: HashSet::new(),
        vezes: HashMap::new(),
        leem: HashSet::new(),
        mudam_em: HashSet::new(),
        quocientes: Vec::new(),
        descontam: Vec::new(),
        so_em: None,
        trechos_dos_lacos: HashMap::new(),
        recomecam: HashMap::new(),
        no_cabecalho: HashMap::new(),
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
            an.so_em = que_retorna(antes);
            match pilha[pilha.len() - 1] {
                No::I(i) => an.instrucao(i, em, lacos, n),
                No::E(e) => {
                    if let Some(l) = matches!(e.tipo, ExprK::Nome(_))
                        .then(|| an.lugar(em, e))
                        .flatten()
                    {
                        if l.escopo == Escopo::Global {
                            let k = an.funcao(em);
                            an.leem.insert((k, l.clone()));
                        }
                        *an.vezes.entry(l).or_default() += 1;
                    }
                    if let ExprK::Binaria(op @ (OpBin::Div | OpBin::DivInt | OpBin::Resto), a, b) =
                        &e.tipo
                    {
                        if let (Some(l), Some(k)) = (an.lugar(em, a), an.conta(em, b)) {
                            let k = (an.funcao(em), l, k, matches!(op, OpBin::Resto));
                            if !an.quocientes.contains(&k) {
                                an.quocientes.push(k);
                            }
                        }
                    }
                    an.expressao(e, antes.last(), em, lacos)
                }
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

/// O bloco de um `se`, fora de laços, que acaba em `retorna` e tem o nó dentro.
fn que_retorna(antes: &[No]) -> Option<(u32, u32)> {
    let desde = antes.iter().rposition(|x| matches!(x, No::F(_)))? + 1;
    let laco = |x: &No| {
        matches!(x, No::I(i) if matches!(i.tipo, InstrK::Enquanto { .. } | InstrK::Fazer { .. }
            | InstrK::Repita { .. } | InstrK::ParaNumerico { .. } | InstrK::ParaCada { .. }
            | InstrK::ParaC { .. }))
    };
    if antes[desde..].iter().any(laco) {
        return None;
    }
    antes[desde..]
        .windows(2)
        .find_map(|x| match (&x[0], &x[1]) {
            (No::I(i), No::B(b)) if matches!(i.tipo, InstrK::Se { .. }) => {
                let ultima = b.instrucoes.last()?;
                matches!(ultima.tipo, InstrK::Retorna(_)).then(|| chave(b.span))
            }
            _ => None,
        })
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
            if !self.nomes_em(*f, e).contains(&l) {
                let xs = self.recomecam.entry(l.clone()).or_default();
                xs.push((e.span, lacos.to_vec()));
            }
        }
        self.mudam
            .entry(l.clone())
            .or_default()
            .push(lacos.to_vec());
        self.defs.entry(l).or_default().push(d);
    }

    fn mudou_em(&mut self, em: usize, l: &Option<Lugar>) {
        if let Some(l) = l {
            let k = self.funcao(em);
            self.mudam_em.insert((k, l.clone()));
        }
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
        if let Some(k) = laco {
            self.trechos_dos_lacos.insert(k, (i.span, lacos.clone()));
            if let InstrK::ParaC {
                inicio: Some(x), ..
            } = &i.tipo
            {
                self.no_cabecalho.insert(chave(x.span), k);
            }
        }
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
                            // a que nasce de novo a cada volta do laço muda como
                            // qualquer outra: `const meio = (a + b) / 2`
                            let muda =
                                meio(v).is_some() || !lacos.is_empty() && numero(v).is_none();
                            if *constante && !muda {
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
                match (op, &sem_desembrulhar(valor).tipo) {
                    (Some(OpBin::Sub), _) => self.descontam.push(valor.span),
                    (None, ExprK::Binaria(OpBin::Sub, _, b)) => self.descontam.push(b.span),
                    _ => {}
                }
                for (a, v) in pares {
                    let l = self.lugar(em, a);
                    self.mudou_em(em, &l);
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
                self.mudou_em(em, &l);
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
                        so_em: self.so_em,
                        fatia: false,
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
                        so_em: self.so_em,
                        fatia: true,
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
                                    so_em: self.so_em,
                                    fatia: matches!(nome.as_str(), "fatiar" | "subtexto"),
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

impl<'a> Analise<'a> {
    /// As variáveis que aparecem numa expressão.
    fn nomes_em(&self, em: usize, e: &Expr) -> HashSet<Lugar> {
        let mut v = HashSet::new();
        let mut fila = vec![e];
        while let Some(e) = fila.pop() {
            v.extend(self.lugar(em, e));
            if !matches!(e.tipo, ExprK::Lambda(_)) {
                crate::lsp::refatorar::filhos(e, &mut fila);
            }
        }
        v
    }

    /// Os laços em que a variável recomeça de um valor novo e anda, na ordem do código.
    fn vidas_de(&self, l: &Lugar) -> Vec<usize> {
        let (Some(rs), Some(ms)) = (self.recomecam.get(l), self.mudam.get(l)) else {
            return Vec::new();
        };
        let anda = |k: &usize| ms.iter().any(|m| m.contains(k));
        let mut v: Vec<usize> = self
            .trechos_dos_lacos
            .keys()
            .copied()
            .filter(anda)
            .collect();
        v.sort_by_key(|k| self.trechos_dos_lacos[k].0.inicio);
        let lado = v.clone();
        v.retain(|k| {
            let (s, fora) = &self.trechos_dos_lacos[k];
            rs.iter().any(|(r, lacos)| {
                // `para (i = 0; ...)`
                let abre = |(de, ate): &(u32, u32)| r.inicio >= *de && r.fim <= *ate;
                if self.no_cabecalho.iter().any(|(x, y)| y == k && abre(x)) {
                    return true;
                }
                // `i = 0;` logo antes do laço, sem outro que ande com ela no meio
                lacos == fora
                    && r.fim <= s.inicio
                    && !lado.iter().any(|x| {
                        let (t, _) = &self.trechos_dos_lacos[x];
                        t.inicio >= r.fim && t.fim <= s.inicio
                    })
            })
        });
        v
    }

    /// Em que vidas de `l` a estrutura é usada com ela, ou com quem sai dela.
    /// Nada quando não há o que separar.
    fn vida(&self, l: &Lugar, base: &Lugar, eixo: u8) -> Option<Vida> {
        let lacos = self.vidas_de(l);
        if lacos.len() < 2 {
            return None;
        }
        let desta =
            |ls: &[usize], k: usize| ls.iter().rev().find(|x| lacos.contains(x)) == Some(&k);
        let com: Vec<usize> = lacos
            .iter()
            .copied()
            .filter(|&k| {
                let mut dela = HashSet::from([l.clone()]);
                for _ in 0..4 {
                    let antes = dela.len();
                    let mut liga = |xs: HashSet<Lugar>| {
                        if !xs.is_disjoint(&dela) {
                            dela.extend(xs);
                        }
                    };
                    for (em, x, e, ls) in &self.atribuicoes {
                        if desta(ls, k) {
                            let mut xs = self.nomes_em(*em, e);
                            xs.insert(x.clone());
                            liga(xs);
                        }
                    }
                    for v in &self.voltas {
                        if v.laco.is_some_and(|x| self.dentro_do_laco(x, k)) {
                            let mut xs = self.nomes_em(v.em, v.inicio);
                            xs.extend(self.nomes_em(v.em, v.fim));
                            xs.insert(v.var.clone());
                            liga(xs);
                        }
                    }
                    for c in &self.comparacoes {
                        if self.trecho_no_laco(c.esq.span, k) {
                            let mut xs = self.nomes_em(c.em, c.esq);
                            xs.extend(self.nomes_em(c.em, c.dir));
                            // `i < n` não liga `i` a tudo o que se compara com `n`
                            xs.retain(|x| {
                                self.tipo(x) == Tipo::Livre && !self.constantes.contains(x)
                            });
                            liga(xs);
                        }
                    }
                    if dela.len() == antes {
                        break;
                    }
                }
                let indexa = self.indices.iter().any(|x| {
                    x.base == *base
                        && x.eixo == eixo
                        && desta(&x.lacos, k)
                        && !self.nomes_em(x.em, x.expr).is_disjoint(&dela)
                });
                // passada a uma função, quem indexa é ela
                let passa = || {
                    self.chamadas.iter().any(|c| {
                        c.args.iter().any(|a| {
                            self.trecho_no_laco(a.span, k)
                                && !self.nomes_em(c.em, a).is_disjoint(&dela)
                        })
                    })
                };
                indexa || passa()
            })
            .collect();
        (!com.is_empty() && com.len() < lacos.len()).then_some(Vida { lacos, com })
    }

    fn dentro_do_laco(&self, x: usize, k: usize) -> bool {
        x == k
            || self
                .trechos_dos_lacos
                .get(&x)
                .is_some_and(|(_, ls)| ls.contains(&k))
    }

    fn trecho_no_laco(&self, s: Span, k: usize) -> bool {
        self.trechos_dos_lacos
            .get(&k)
            .is_some_and(|(t, _)| dentro(s, *t))
    }

    /// O laço em que a variável recomeçou, para o que está nestes laços.
    fn vida_em(&self, l: &Lugar, lacos: &[usize]) -> Option<usize> {
        let vs = self.vidas_de(l);
        (vs.len() > 1)
            .then(|| lacos.iter().rev().find(|x| vs.contains(x)).copied())
            .flatten()
    }
}

/// O que se conclui, até não sair mais nada de novo.
struct Conclusoes {
    fatos: HashMap<Lugar, Fatos>,
    /// Limites de um trecho pedido, que não é o em que a chamada trabalha.
    pedidos: HashSet<Lugar>,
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
        // `vaga -= h`: o `h` é o tanto que se anda, e não uma posição
        if c.diretos.contains(para) || self.andam.iter().any(|(_, h)| h == para) {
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

    /// `se seguidas == juntas`, com `seguidas` um contador: `juntas` é quantos
    /// se quer, e em `p - juntas + 1` não é uma posição como `p`.
    fn eh_quantidade(&self, c: &Conclusoes, l: &Lugar) -> bool {
        let conta = |x: &Lugar| {
            let sobe = |d: &Def| match d {
                Def::Anda => true,
                Def::Soma(e, _) => numero(e).is_some(),
                _ => false,
            };
            c.de(x).is_empty()
                && self.defs.get(x).is_some_and(|ds| ds.iter().any(sobe))
                && !self.voltas.iter().any(|v| v.var == *x)
        };
        !c.diretos.contains(l)
            && self.comparacoes.iter().any(|x| {
                let (a, b) = (self.lugar(x.em, x.esq), self.lugar(x.em, x.dir));
                let outro = match (&a, &b) {
                    (Some(a), Some(b)) if a == l => b,
                    (Some(a), Some(b)) if b == l => a,
                    _ => return false,
                };
                conta(outro)
            })
    }

    /// `se lado[l][c] > maior { maior = lado[l][c]; }` e `maior = maximo(maior,
    /// lado[l][c])`: ela guarda o maior valor visto numa tabela. Em
    /// `fim - maior + 1` ela é um tamanho, e não o começo.
    /// (Em `i - inicio + 1`, com `i` andando pelo vetor, o começo da janela
    /// também sobe pelo que um vetor de posições diz.)
    fn eh_recorde(&self, c: &Conclusoes, l: &Lugar, fim: &Lugar) -> bool {
        let anda = c.diretos.contains(fim);
        // a tabela de onde o valor sai, direto ou por uma variável
        let raiz = |em: usize, e: &'a Expr| {
            let mut e = sem_desembrulhar(e);
            let mut fundo = 0;
            while let ExprK::Indice(o, _) = &e.tipo {
                (e, fundo) = (sem_desembrulhar(o), fundo + 1);
            }
            let q = self.lugar(em, e)?;
            let valor = fundo > usize::from(anda)
                || !anda && self.tipo(&q) == Tipo::Dado && c.de(&q).is_empty();
            valor.then_some(q)
        };
        if c.diretos.contains(l) {
            return false;
        }
        let eh_ela = |em: usize, e: &'a Expr| self.lugar(em, e).as_ref() == Some(l);
        self.atribuicoes.iter().any(|(f, alvo, e, _)| {
            if alvo != l {
                return false;
            }
            if let ExprK::Chamada { funcao, args } = &sem_desembrulhar(e).tipo {
                let extremo = matches!(&funcao.tipo, ExprK::Nome(n)
                    if matches!(n.as_str(), "maximo" | "máximo" | "minimo" | "mínimo"));
                return extremo
                    && args.iter().any(|a| eh_ela(*f, &a.valor))
                    && args
                        .iter()
                        .any(|a| raiz(*f, &a.valor).is_some_and(|q| q != *l));
            }
            let Some(de) = raiz(*f, e) else { return false };
            self.comparacoes.iter().any(|x| {
                let ordem = !matches!(x.op, OpCmp::Igual | OpCmp::Diferente);
                let com = |a, b| eh_ela(x.em, a) && raiz(x.em, b).as_ref() == Some(&de);
                ordem && (com(x.esq, x.dir) || com(x.dir, x.esq))
            })
        })
    }

    /// O mesmo, quando o código não deixa dúvida: `para` vale o que `de` vale,
    /// mesmo que tenha saído de dentro de uma estrutura.
    fn herdar(&self, c: &mut Conclusoes, de: &Lugar, para: &Lugar) {
        if self.tipo(para) != Tipo::Dado
            || c.diretos.contains(para)
            || self.constantes.contains(para)
            || self.andam.iter().any(|(_, h)| h == para)
        {
            return;
        }
        // o que já foi somado ou comparado como valor não vira posição
        let ds = self.defs.get(para).into_iter().flatten();
        if ds.clone().any(|d| matches!(d, Def::Soma(..) | Def::Escala)) {
            return;
        }
        for (base, eixo) in c.de(de) {
            c.por(para, &base, eixo);
        }
    }

    fn ligar(&self, c: &mut Conclusoes, a: &Lugar, b: &Lugar, mesmo_fixo: bool) {
        self.passar(c, a, b, mesmo_fixo);
        self.passar(c, b, a, mesmo_fixo);
    }

    /// Quem indexa direto, `v[i]`, e quem é o começo numa soma de duas
    /// variáveis, `v[i + j]`. Numa conta, o nome sozinho não aponta.
    fn diretos(&self, c: &mut Conclusoes) {
        for (l, base) in &self.enumeram {
            c.por(l, base, 0);
            c.diretos.insert(l.clone());
        }
        // `var p = v.indice(x)`: a resposta é uma posição de `v`
        for (f, l, e, _) in &self.atribuicoes {
            let ExprK::Chamada { funcao: func, .. } = &sem_desembrulhar(e).tipo else {
                continue;
            };
            let ExprK::Membro { objeto, nome, .. } = &func.tipo else {
                continue;
            };
            let acha = ["indice", "encontrar", "encontrarUltimo"].contains(&nome.as_str());
            if let Some(base) = self.lugar(*f, objeto).filter(|_| acha) {
                c.por(l, &base, 0);
                c.diretos.insert(l.clone());
            }
        }
        let mut somas: Vec<(&Indexado<'a>, Lugar, Lugar)> = Vec::new();
        for x in &self.indices {
            if meio(x.expr).is_some() {
                for l in self.que_andam(x.em, x.expr) {
                    c.por(&l, &x.base, x.eixo);
                }
            } else if caminho(x.expr).is_some() {
                let l = self.lugar(x.em, x.expr);
                let serve = |l: &Lugar| {
                    !self.constantes.contains(l) && !(x.fatia && self.tipo(l) == Tipo::Tamanho)
                };
                if let Some(l) = l.filter(serve) {
                    c.por(&l, &x.base, x.eixo);
                    c.diretos.insert(l);
                }
            } else if let Some((a, b)) = self.soma_de_dois(x.em, x.expr) {
                somas.push((x, a, b));
            }
        }
        let certos = c.diretos.clone();
        for (x, a, b) in somas {
            let onde = (x.base.clone(), x.eixo);
            if [&a, &b].iter().any(|l| c.de(l).contains(&onde)) {
                continue;
            }
            // a que muda no laço mais de fora diz onde começa; a outra, quanto andou
            let fundo = |l: &Lugar| {
                let ms = self.mudam.get(l);
                x.lacos
                    .iter()
                    .rposition(|k| ms.is_some_and(|ms| ms.iter().any(|m| m.contains(k))))
                    .map_or(0, |k| k + 1)
            };
            let l = match (certos.contains(&a), certos.contains(&b)) {
                // cada uma já é a posição de outra estrutura: aqui só vale a soma
                (true, true) => continue,
                (true, false) => b,
                (false, true) => a,
                (false, false) if fundo(&a) < fundo(&b) => a,
                (false, false) if fundo(&b) < fundo(&a) => b,
                _ => continue,
            };
            if self.tipo(&l) == Tipo::Livre || self.vai_ate_o_fim(&l, &x.base) {
                c.por(&l, &x.base, x.eixo);
                c.diretos.insert(l);
            }
        }
    }

    /// `enquanto p < tamanho(v)`: a variável anda pelas casas de `v`.
    fn vai_ate_o_fim(&self, l: &Lugar, base: &Lugar) -> bool {
        self.comparacoes.iter().any(|x| {
            [(x.esq, x.dir), (x.dir, x.esq)].iter().any(|(a, b)| {
                self.lugar(x.em, a).as_ref() == Some(l)
                    && matches!(self.conta(x.em, b), Some(Conta::Tamanho(v)) if v == *base)
            })
        })
    }

    /// As duas variáveis de `a + b`, `a + b + 1` e `(a + b) % n`.
    fn soma_de_dois(&self, em: usize, e: &'a Expr) -> Option<(Lugar, Lugar)> {
        match &sem_desembrulhar(e).tipo {
            ExprK::Binaria(OpBin::Resto, a, _) => self.soma_de_dois(em, a),
            ExprK::Binaria(OpBin::Soma | OpBin::Sub, a, b) if numero(b).is_some() => {
                self.soma_de_dois(em, a)
            }
            ExprK::Binaria(OpBin::Soma, a, b) => {
                let (a, b) = (self.lugar(em, a)?, self.lugar(em, b)?);
                (a != b && ![&a, &b].iter().any(|l| self.constantes.contains(l))).then_some((a, b))
            }
            _ => None,
        }
    }

    /// A conta de um índice, para fazer de novo com os valores de cada passo.
    fn conta(&self, em: usize, e: &'a Expr) -> Option<Conta> {
        let e = sem_desembrulhar(e);
        if let Some(n) = numero(e) {
            return Some(Conta::Numero(n));
        }
        if eh_tamanho(e) {
            let ExprK::Chamada { funcao: f, args } = &e.tipo else {
                return None;
            };
            let de = match (&f.tipo, args.as_slice()) {
                (ExprK::Membro { objeto, .. }, []) => &**objeto,
                (_, [a]) => &a.valor,
                _ => return None,
            };
            return Some(Conta::Tamanho(self.lugar(em, de)?));
        }
        match &e.tipo {
            ExprK::Nome(_) | ExprK::Membro { .. } => Some(Conta::Var(self.lugar(em, e)?)),
            ExprK::Indice(v, i) => Some(Conta::Casa(
                self.lugar(em, v)?,
                Box::new(self.conta(em, i)?),
            )),
            ExprK::Binaria(
                op @ (OpBin::Soma
                | OpBin::Sub
                | OpBin::Mul
                | OpBin::Div
                | OpBin::DivInt
                | OpBin::Resto
                | OpBin::DeslEsq
                | OpBin::DeslDir),
                a,
                b,
            ) => Some(Conta::Faz(
                *op,
                Box::new(self.conta(em, a)?),
                Box::new(self.conta(em, b)?),
            )),
            _ => None,
        }
    }

    /// Os índices escritos como conta. Quando todas as variáveis dela já
    /// apontam sozinhas para a estrutura (`v[i]` e `v[i + 1]`), a vizinha não
    /// precisa de outro nome.
    fn rotulos(&self, p: &Projeto) -> Vec<Rotulo> {
        let mut sozinhas: HashSet<(Lugar, &Lugar, u8)> = HashSet::new();
        for (l, base) in &self.enumeram {
            sozinhas.insert((l.clone(), base, 0));
        }
        for x in &self.indices {
            sozinhas.extend(self.lugar(x.em, x.expr).map(|l| (l, &x.base, x.eixo)));
        }
        let mut rs: Vec<Rotulo> = Vec::new();
        for x in &self.indices {
            if caminho(x.expr).is_some() || meio(x.expr).is_some() || numero(x.expr).is_some() {
                continue;
            }
            let conta = self.conta(x.em, x.expr);
            if let Some(c) = &conta {
                let mut vs = Vec::new();
                variaveis_da(c, &mut vs);
                vs.retain(|l| !self.constantes.contains(*l));
                let ja = |l: &&Lugar| sozinhas.contains(&((*l).clone(), &x.base, x.eixo));
                if vs.is_empty() || !matches!(c, Conta::Casa(..)) && vs.iter().all(ja) {
                    continue;
                }
            } else if !matches!(sem_desembrulhar(x.expr).tipo, ExprK::Chamada { .. }) {
                continue;
            }
            let Some(texto) = escrito(p, x.expr) else {
                continue;
            };
            rs.push(Rotulo {
                funcao: self.funcao(x.em),
                base: x.base.clone(),
                eixo: x.eixo,
                texto,
                conta,
                lacos: x.lacos.clone(),
                onde: x.expr.span,
                vizinha: false,
            });
        }
        // com `ini + f` à vista, `ini + f + 1` é a vizinha dela
        let base_de = |r: &Rotulo| match &r.conta {
            Some(Conta::Faz(OpBin::Soma | OpBin::Sub, a, b)) if matches!(**b, Conta::Numero(_)) => {
                Some((**a).clone())
            }
            _ => None,
        };
        let vizinha: Vec<bool> = rs
            .iter()
            .map(|r| {
                let Some(a) = base_de(r) else { return false };
                let mesma = |y: &&Rotulo| {
                    (y.funcao, &y.base, y.eixo) == (r.funcao, &r.base, r.eixo)
                        && r.lacos.starts_with(&y.lacos)
                };
                rs.iter()
                    .filter(mesma)
                    .any(|y| y.conta.as_ref() == Some(&a))
            })
            .collect();
        for (r, v) in rs.iter_mut().zip(vizinha) {
            r.vizinha = v;
        }
        rs
    }

    /// O número de cada índice, sozinho ou em conta, das estruturas lidas com ele.
    fn indices_de_cada(&self, rs: &[Rotulo]) -> Vec<(Lugar, usize)> {
        // o número da função ou o do laço em que a variável recomeçou
        type Quem = (usize, Option<Lugar>, String);
        let mut quem: HashMap<Quem, usize> = HashMap::new();
        let mut v: Vec<(Lugar, usize)> = Vec::new();
        let mut por = |base: &Lugar, k: Quem| {
            let n = quem.len();
            v.push((base.clone(), *quem.entry(k).or_insert(n)));
        };
        for (l, base) in &self.enumeram {
            por(base, (0, Some(l.clone()), String::new()));
        }
        for x in self.indices.iter().filter(|x| x.eixo == 0) {
            if let Some(l) = self.lugar(x.em, x.expr) {
                let vida = self.vida_em(&l, &x.lacos).map_or(0, |k| k + 1);
                por(&x.base, (vida, Some(l), String::new()));
            }
        }
        for r in rs.iter().filter(|r| r.eixo == 0) {
            por(&r.base, (r.funcao, None, r.texto.clone()));
        }
        v.sort_by(|a, b| (&a.0.caminho, a.1).cmp(&(&b.0.caminho, b.1)));
        v.dedup();
        v
    }

    /// Em `j = i + larg`, só o `i` diz posição: o que já indexa ou, sem
    /// nenhum, o primeiro da soma.
    fn quem_manda(&self, c: &Conclusoes, em: usize, e: &'a Expr) -> Vec<Lugar> {
        let mut ls = self.que_andam(em, e);
        // `i + larg - 1` também é a soma de dois
        let mut dentro = sem_desembrulhar(e);
        if let ExprK::Binaria(OpBin::Resto, a, _) = &dentro.tipo {
            dentro = sem_desembrulhar(a);
            // `(k + passos) % n`, com `passos` contando do zero: é o tanto que se
            // andou a partir de `k`, e a casa só sai da conta inteira
            if let ExprK::Binaria(OpBin::Soma, x, y) = &dentro.tipo {
                if numero(x).is_none() && numero(y).is_none() {
                    let do_zero = |l: &Lugar| {
                        let mut vs = self.voltas.iter().filter(|v| v.var == *l).peekable();
                        vs.peek().is_some() && vs.all(|v| numero(v.inicio) == Some(0))
                    };
                    ls.retain(|l| c.diretos.contains(l) || !do_zero(l));
                }
            }
        }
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
            pedidos: HashSet::new(),
            diretos: HashSet::new(),
            mudou: false,
        };
        self.diretos(&mut c);
        for _ in 0..10 {
            c.mudou = false;
            for (f, l, e, _) in &self.atribuicoes {
                // `var i = a`: quem dá o valor de um índice também é posição
                if c.diretos.contains(l) {
                    if let Some(q) = self.lugar(*f, e) {
                        self.herdar(&mut c, l, &q);
                    }
                }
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
                // `para i de a ate b`, com o par tirado de uma pilha
                if let (Some(a), Some(b)) = (self.lugar(v.em, v.inicio), self.lugar(v.em, v.fim)) {
                    self.herdar(&mut c, &v.var, &a);
                    self.herdar(&mut c, &v.var, &b);
                }
                // `0..ciclos`, com um número que não muda, é quantas voltas dar
                let parado = |l: &Lugar| self.mudam.get(l).is_none_or(|ms| ms.len() < 2);
                let conta_voltas = v.aberto && numero(v.inicio) == Some(0);
                // em `p..p + quantos`, o que se soma ao começo é um tamanho
                let fim = match &sem_desembrulhar(v.fim).tipo {
                    ExprK::Binaria(OpBin::Soma, a, _)
                        if self.lugar(v.em, a).is_some()
                            && self.lugar(v.em, a) == self.lugar(v.em, v.inicio) =>
                    {
                        a
                    }
                    _ => v.fim,
                };
                for q in &self.posicoes(v.em, fim) {
                    if conta_voltas && parado(q) {
                        continue;
                    }
                    self.passar(&mut c, &v.var, q, !comecos.is_empty());
                }
            }
            for x in &self.comparacoes {
                let (a, b) = (self.que_andam(x.em, x.esq), self.que_andam(x.em, x.dir));
                if let ([a], [b]) = (a.as_slice(), b.as_slice()) {
                    for (a, b) in [(a, b), (b, a)] {
                        // `se i == j`, com cada um na sua volta: um não anda por onde o outro anda
                        let igual = matches!(x.op, OpCmp::Igual | OpCmp::Diferente);
                        if igual && self.voltas.iter().any(|v| v.var == *b) {
                            continue;
                        }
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
                if self.eh_quantidade(&c, &de) || self.eh_recorde(&c, &de, &ate) {
                    continue;
                }
                if self.tipo(&de) >= Tipo::Dado
                    && !c.diretos.contains(&de)
                    && self.tipo(&ate) == Tipo::Livre
                {
                    for (base, eixo) in c.de(&ate) {
                        c.por(&de, &base, eixo);
                    }
                }
                self.herdar(&mut c, &de, &ate);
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
                    // `a = indiceDe(nomes, x)`: a posição é a mesma, mesmo que
                    // `a` também indexe outra estrutura
                    let a_mesma = caminho(r).is_some() && caminho(e).is_none();
                    if (a_mesma || !c.diretos.contains(l)) && self.tipo(l) == Tipo::Livre {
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
                // `mover(de, para)` dentro de uma função que os recebeu como números
                if self.tipo_de(x.em, a) == Tipo::Fixo && c.diretos.contains(&p) {
                    if let Some(q) = self.lugar(x.em, a).filter(|q| self.eh_param(q)) {
                        for (base, eixo) in c.de(&p) {
                            if let Some(b) = self.para_quem_chamou(x, k, &base) {
                                c.por(&q, &b, eixo);
                                c.diretos.insert(q.clone());
                            }
                        }
                    }
                }
                if self.tipo_de(x.em, a) != Tipo::Livre {
                    continue;
                }
                // em `buscar(v, i - 1)`, quem chega como posição é a conta
                let sozinho = caminho(a).is_some();
                for q in self.que_andam(x.em, a) {
                    for (base, eixo) in c.de(&p).into_iter().filter(|_| sozinho) {
                        if let Some(b) = self.para_quem_chamou(x, k, &base) {
                            c.por(&q, &b, eixo);
                        }
                    }
                    if c.diretos.contains(&p) {
                        // dentro da função ela indexa
                        if sozinho && !c.de(&q).is_empty() {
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

    /// As tabelas guardadas numa fileira só.
    fn dobras(&self, c: &Conclusoes) -> Vec<Dobra> {
        let mut v: Vec<Dobra> = Vec::new();
        for x in self.indices.iter().filter(|x| x.eixo == 0) {
            // também quando a conta foi guardada antes: `var pos = l * 5 + c`
            let guardada = self.lugar(x.em, x.expr).and_then(|l| {
                let da_funcao = |em: &usize| self.funcao(*em) == self.funcao(x.em);
                let mut ds = self.atribuicoes.iter();
                ds.find(|(em, m, e, _)| *m == l && da_funcao(em) && self.larga(*em, e).is_some())
                    .and_then(|(em, _, e, _)| self.larga(*em, e))
            });
            // e quando a linha e a coluna saem da posição: `p / 5` e `p % 5`
            let separada = || {
                let (f, l) = (self.funcao(x.em), self.lugar(x.em, x.expr)?);
                let dela = |resto: bool, k: Option<&Conta>| {
                    let mut qs = self.quocientes.iter();
                    qs.find(|q| q.0 == f && q.1 == l && q.3 == resto && k.is_none_or(|k| q.2 == *k))
                };
                let k = &dela(false, None)?.2;
                dela(true, Some(k)).map(|q| q.2.clone())
            };
            // a posição pode ter saído de uma função e se partir só em quem a
            // chamou: aí o `5` é um número escrito ou uma constante de todos
            let noutra = || {
                let vale = |k: &Conta| match k {
                    Conta::Numero(_) => true,
                    Conta::Var(l) => l.escopo == Escopo::Global && self.constantes.contains(l),
                    _ => false,
                };
                let onde = (x.base.clone(), 0);
                // `para k em p..p + n`: quem começa a volta também é posição
                let posicao = |l: &Lugar| {
                    c.de(l).contains(&onde)
                        || self.voltas.iter().any(|v| {
                            c.de(&v.var).contains(&onde)
                                && self.lugar(v.em, v.inicio).as_ref() == Some(l)
                        })
                };
                let dela = |resto: bool, k: Option<&Conta>| {
                    let mut qs = self.quocientes.iter();
                    qs.find(|q| {
                        q.3 == resto && k.is_none_or(|k| q.2 == *k) && vale(&q.2) && posicao(&q.1)
                    })
                };
                let k = &dela(false, None)?.2;
                dela(true, Some(k)).map(|q| q.2.clone())
            };
            let achada = self.larga(x.em, x.expr).or(guardada);
            let partida = achada.is_none();
            if let Some(k) = achada.or_else(separada).or_else(noutra) {
                let y = Dobra {
                    funcao: self.funcao(x.em),
                    base: x.base.clone(),
                    larg: k,
                    partida,
                };
                if !v.contains(&y) {
                    v.push(y);
                }
            }
        }
        v
    }

    /// O `larg` de `l * larg + c`: a linha é uma variável, e a coluna é outra.
    fn larga(&self, em: usize, e: &'a Expr) -> Option<Conta> {
        let ExprK::Binaria(OpBin::Soma, a, c) = &sem_desembrulhar(e).tipo else {
            return None;
        };
        let ExprK::Binaria(OpBin::Mul, p, q) = &sem_desembrulhar(a).tipo else {
            return None;
        };
        self.lugar(em, c)?;
        let anda = |e: &'a Expr| {
            let l = self.lugar(em, e);
            l.is_some_and(|l| !self.constantes.contains(&l) && self.tipo(&l) != Tipo::Tamanho)
        };
        let parada = |e: &'a Expr| {
            numero(e).is_some()
                || self.lugar(em, e).is_some_and(|l| {
                    self.constantes.contains(&l) || self.mudam.get(&l).is_none_or(|ms| ms.len() < 2)
                })
        };
        if anda(p) && parada(q) {
            self.conta(em, q)
        } else if anda(q) && parada(p) {
            self.conta(em, p)
        } else {
            None
        }
    }

    /// `meio = (a + b) / 2`, com um dos dois virando o `meio` (ou a função se
    /// chamando com ele), quando nem `a` nem `b` são posição de vetor.
    fn retas(&self, c: &Conclusoes) -> Vec<Reta> {
        let mut rs: Vec<Reta> = Vec::new();
        for (em, m, e, _) in &self.atribuicoes {
            let Some((a, b)) = meio(e) else { continue };
            let (Some(a), Some(b)) = (self.lugar(*em, a), self.lugar(*em, b)) else {
                continue;
            };
            let f = self.funcao(*em);
            if a == b || [&a, &b, m].iter().any(|l| !c.de(l).is_empty()) {
                continue;
            }
            let tem_o_meio = |em: usize, e: &'a Expr| {
                let mut e = sem_desembrulhar(e);
                while let ExprK::Binaria(OpBin::Soma | OpBin::Sub, x, _) = &e.tipo {
                    e = sem_desembrulhar(x);
                }
                self.lugar(em, e).as_ref() == Some(m)
            };
            let aperta = self
                .atribuicoes
                .iter()
                .any(|(em, l, e, _)| (*l == a || *l == b) && tem_o_meio(*em, e));
            let desce = self.chamadas.iter().any(|x| {
                self.funcao(x.em) == f
                    && x.alvos.contains(&f)
                    && x.args.iter().any(|a| tem_o_meio(x.em, a))
            });
            let r = Reta {
                funcao: f,
                de: a,
                ate: b,
                meio: m.clone(),
            };
            if (aperta || desce) && !rs.contains(&r) {
                rs.push(r);
            }
        }
        // o palpite de uma pessoa: `menor = palpite + 1` e `maior = palpite - 1`
        let pulos: Vec<(usize, &Lugar, Lugar, i64)> = self
            .atribuicoes
            .iter()
            .filter_map(|(em, l, e, _)| {
                let e = sem_desembrulhar(e);
                let (m, k) = match &e.tipo {
                    ExprK::Binaria(op @ (OpBin::Soma | OpBin::Sub), x, k) => {
                        let k = numero(k)?;
                        (x, if *op == OpBin::Soma { k } else { -k })
                    }
                    _ => return Some((self.funcao(*em), l, self.lugar(*em, e)?, 0)),
                };
                Some((self.funcao(*em), l, self.lugar(*em, m)?, k))
            })
            .collect();
        for (f, a, m, sobe) in &pulos {
            for (g, b, n, desce) in &pulos {
                let livres = [*a, *b, m].iter().all(|l| c.de(l).is_empty());
                let abre = sobe > desce && *sobe >= 0 && *desce <= 0;
                let ja = rs
                    .iter()
                    .any(|r| r.funcao == *f && (r.de == **a || r.ate == **b));
                if f == g && m == n && a != b && *a != m && *b != m && abre && livres && !ja {
                    rs.push(Reta {
                        funcao: *f,
                        de: (*a).clone(),
                        ate: (*b).clone(),
                        meio: m.clone(),
                    });
                }
            }
        }
        rs
    }

    /// Os campos que uma função só usa para ler uma estrutura que não é a deles.
    fn campos_de_outra(&self, c: &Conclusoes) -> HashSet<(usize, Lugar)> {
        let (mut em_outra, mut na_deles) = (HashSet::new(), HashSet::new());
        for x in &self.indices {
            let mut vs = Vec::new();
            let conta = self.conta(x.em, x.expr);
            conta.iter().for_each(|k| variaveis_da(k, &mut vs));
            for l in vs {
                if !matches!(l.escopo, Escopo::Classe(_)) || !c.fatos.contains_key(l) {
                    continue;
                }
                let k = (self.funcao(x.em), l.clone());
                // o vetor de uma variável daqui (`velhas`) não é do objeto
                let do_objeto = matches!(x.base.escopo, Escopo::Classe(_));
                if do_objeto && c.de(l).iter().any(|(b, _)| *b == x.base) {
                    na_deles.insert(k);
                } else {
                    em_outra.insert(k);
                }
            }
        }
        em_outra.retain(|k| !na_deles.contains(k));
        em_outra
    }

    /// `var l = a`: daí em diante quem anda é o `l`, e o `a` da função fica
    /// parado. (Um campo ou uma variável de fora, como o começo de uma lista,
    /// continua dizendo a posição.)
    fn so_da_o_valor(&self, a: &Lugar) -> bool {
        let Escopo::Funcao(f) = a.escopo else {
            return false;
        };
        let sozinha = |em: usize, e: &'a Expr| self.lugar(em, e).as_ref() == Some(a);
        let copiada = self
            .atribuicoes
            .iter()
            .any(|(em, l, e, _)| l != a && self.funcao(*em) == f && sozinha(*em, e));
        let comparada = self
            .comparacoes
            .iter()
            .any(|x| self.funcao(x.em) == f && (sozinha(x.em, x.esq) || sozinha(x.em, x.dir)));
        let limita = self
            .voltas
            .iter()
            .any(|v| self.funcao(v.em) == f && (sozinha(v.em, v.inicio) || sozinha(v.em, v.fim)));
        copiada && !comparada && !limita && !self.so_guarda_de(a)
    }

    /// Recebe a posição de outra variável no meio do caminho.
    fn so_guarda_de(&self, a: &Lugar) -> bool {
        self.mudam.contains_key(a)
    }

    /// `melhor = i`: a variável só guarda por onde outra passou.
    fn so_guarda(&self, c: &Conclusoes, limites: &HashSet<Lugar>, l: &Lugar) -> bool {
        // (um pedaço tirado no fim, `v.fatiar(melhor, melhor + k)`, não conta)
        let indexa = |x: &Indexado<'a>| !x.fatia && self.lugar(x.em, x.expr).as_ref() == Some(l);
        if self.indices.iter().any(indexa) || self.eh_param(l) {
            return false;
        }
        let ds = self.defs.get(l).map_or(&[][..], Vec::as_slice);
        ds.iter().all(|d| matches!(d, Def::Expr(..)))
            && ds.iter().any(|d| match d {
                Def::Expr(e, em) => {
                    let mut ls = self.posicoes(*em, e).into_iter();
                    ls.any(|q| c.diretos.contains(&q) || limites.contains(&q) && q != *l)
                }
                _ => false,
            })
    }

    /// `se altura == 0 { retorna folhas[no]; }`: os blocos em que `var` indexa
    /// `base`, quando ela não a indexa em mais lugar nenhum da função.
    fn so_em_quem_entra(&self, var: &Lugar, base: &Lugar, eixo: u8) -> Vec<(u32, u32)> {
        let mut v = Vec::new();
        for x in &self.indices {
            if x.base != *base || x.eixo != eixo {
                continue;
            }
            if self.lugar(x.em, x.expr).as_ref() != Some(var) {
                continue;
            }
            match x.so_em {
                Some(b) => v.push(b),
                None => return Vec::new(),
            }
        }
        v
    }

    /// Duas recursões que descem do mesmo jeito (`montar(no, a, b)` e
    /// `somar(no, a, b, ...)`, as duas por `arv[no]` e pelo meio de `a` e `b`)
    /// falam do mesmo trecho: o vetor que uma indexa vale para a outra.
    fn mesma_descida(&self, c: &mut Conclusoes) {
        let mut descem: Vec<(usize, Lugar, Lugar, HashSet<&Lugar>)> = Vec::new();
        for (em, a, b, _) in &self.meios {
            let f = self.funcao(*em);
            let (Some(a), Some(b)) = (self.lugar(*em, a), self.lugar(*em, b)) else {
                continue;
            };
            let chama_a_si = self
                .chamadas
                .iter()
                .any(|x| self.funcao(x.em) == f && x.alvos.contains(&f));
            if !self.eh_param(&a) || !self.eh_param(&b) || !chama_a_si {
                continue;
            }
            let por_no = self.indices.iter().filter(|x| {
                let no = self.lugar(x.em, x.expr);
                self.funcao(x.em) == f
                    && x.eixo == 0
                    && no.is_some_and(|l| self.eh_param(&l) && l != a && l != b)
            });
            descem.push((f, a.clone(), b.clone(), por_no.map(|x| &x.base).collect()));
        }
        for (f, a, b, bases) in &descem {
            for (g, x, y, outras) in &descem {
                if f == g || bases.is_disjoint(outras) {
                    continue;
                }
                for (de, para) in [(a, x), (b, y)] {
                    for (base, eixo) in c.de(de) {
                        if !matches!(base.escopo, Escopo::Funcao(_)) {
                            c.por(para, &base, eixo);
                        }
                    }
                }
                // `fim < a ou b < ini`: o trecho pedido se compara com o do nó
                for q in &self.comparacoes {
                    if self.funcao(q.em) != *g {
                        continue;
                    }
                    let (Some(e), Some(d)) = (self.lugar(q.em, q.esq), self.lugar(q.em, q.dir))
                    else {
                        continue;
                    };
                    for (de, para) in [(&e, &d), (&d, &e)] {
                        if (de == x || de == y) && self.eh_param(para) && para != x && para != y {
                            c.pedidos.insert(para.clone());
                            for (base, eixo) in c.de(de) {
                                if !matches!(base.escopo, Escopo::Funcao(_)) {
                                    c.por(para, &base, eixo);
                                }
                            }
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
        let muda_no = |l: &Lugar, laco: usize| {
            let ms = self.mudam.get(l);
            ms.is_some_and(|ms| ms.iter().any(|m| m.contains(&laco)))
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
                        desconta: None,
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
                        desconta: None,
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
                    desconta: None,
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
                // `fim < a`: um limite do trecho comparado com o de outro trecho
                let de_outro = pares.iter().any(|p| {
                    self.funcao(p.em) == self.funcao(x.em)
                        && p.laco.is_none()
                        && [&p.de, &p.ate].iter().any(|l| [de, ate].contains(l))
                        && (&p.de, &p.ate) != (de, ate)
                });
                if de_outro {
                    continue;
                }
                pares.push(Par {
                    em: x.em,
                    de: de.clone(),
                    ate: ate.clone(),
                    laco: None,
                    tamanho: None,
                    aberto: false,
                    desconta: None,
                });
                continue;
            }
            let Some(laco) = x.do_laco else { continue };
            if matches!(x.op, OpCmp::Igual | OpCmp::Diferente) {
                continue;
            }
            // os dois apertam o trecho no mesmo laço; quem só anda até um
            // limite parado não limita nada
            if muda_no(de, laco) && muda_no(ate, laco) {
                pares.push(Par {
                    em: x.em,
                    de: de.clone(),
                    ate: ate.clone(),
                    laco: x.do_laco,
                    tamanho: None,
                    aberto: false,
                    desconta: None,
                });
            }
            // `var i = ini; enquanto i <= fim`: o trecho começa em `ini`
            for (f, l, e, lacos) in &self.atribuicoes {
                if self.funcao(*f) != self.funcao(x.em)
                    || (l != de && l != ate)
                    || lacos.contains(&laco) && !self.abre_o_laco(l, laco, lacos)
                {
                    continue;
                }
                let outro = if l == de { ate } else { de };
                for q in self.posicoes(*f, e) {
                    // `var i = a; var j = b`: os dois andam, e o trecho é de `a` a `b`
                    let outro = if muda_no(outro, laco) {
                        // só quando o par ainda vale depois (`ordenar(v, a, j)`);
                        // num par que só começa a volta, quem aperta são os dois
                        let vale = |l: &Lugar| self.vezes.get(l).is_some_and(|n| *n > 1);
                        self.copia_de(outro, laco, lacos)
                            .filter(|b| vale(b) || vale(&q))
                    } else {
                        Some(outro.clone())
                    };
                    let Some(outro) = outro else { continue };
                    if muda_no(&q, laco) || q == outro {
                        continue;
                    }
                    let (de, ate) = if l == de { (&q, &outro) } else { (&outro, &q) };
                    let em_volta = lacos.iter().rev().find(|l| **l != laco);
                    pares.push(Par {
                        em: *f,
                        de: de.clone(),
                        ate: ate.clone(),
                        laco: if quieto(de) && quieto(ate) {
                            None
                        } else {
                            Some(em_volta.copied().unwrap_or(laco))
                        },
                        tamanho: None,
                        aberto: false,
                        desconta: None,
                    });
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
                                desconta: None,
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

    /// As filas que dão a volta num vetor do objeto: o campo do começo também
    /// indexa sozinho, ou volta ao começo por uma conta, e o outro só conta.
    fn aneis(&self) -> Vec<Anel> {
        let campo = |l: &Lugar| matches!(l.escopo, Escopo::Classe(_));
        let da_volta = |l: &Lugar| {
            let ds = self.defs.get(l).into_iter().flatten();
            let resto =
                |e: &Expr| matches!(sem_desembrulhar(e).tipo, ExprK::Binaria(OpBin::Resto, ..));
            ds.clone().any(|d| matches!(d, Def::Expr(e, _) if resto(e)))
        };
        let conta = |l: &Lugar| {
            let ds = self.defs.get(l).map_or(&[][..], Vec::as_slice);
            ds.iter().any(|d| matches!(d, Def::Soma(..) | Def::Anda)) && !da_volta(l)
        };
        let mut v: Vec<Anel> = Vec::new();
        for x in self
            .indices
            .iter()
            .filter(|x| x.eixo == 0 && campo(&x.base))
        {
            let ExprK::Binaria(OpBin::Resto, ..) = &sem_desembrulhar(x.expr).tipo else {
                continue;
            };
            let Some((a, b)) = self.soma_de_dois(x.em, x.expr) else {
                continue;
            };
            for (inicio, quantos) in [(&a, &b), (&b, &a)] {
                if !campo(inicio) || !campo(quantos) || !da_volta(inicio) || !conta(quantos) {
                    continue;
                }
                if v.iter().any(|y| y.base == x.base) {
                    continue;
                }
                let deles = [&x.base, inicio, quantos];
                let mudam = self.mudam_em.iter();
                let mut mudam: Vec<usize> = mudam
                    .filter(|(_, l)| deles.contains(&l))
                    .map(|(k, _)| *k)
                    .collect();
                mudam.sort_unstable();
                mudam.dedup();
                v.push(Anel {
                    base: x.base.clone(),
                    inicio: inicio.clone(),
                    quantos: quantos.clone(),
                    mudam,
                });
            }
        }
        v
    }

    /// `para (var i = ini; ...)`: o começo do laço, que não é uma mudança dele.
    fn abre_o_laco(&self, l: &Lugar, laco: usize, lacos: &[usize]) -> bool {
        lacos.last() == Some(&laco)
            && l.onde.is_some()
            && self.mudam.get(l).is_some_and(|ms| ms.len() > 1)
    }

    /// `var j = b`, antes do laço e nos mesmos laços de fora: o `b`.
    fn copia_de(&self, l: &Lugar, laco: usize, lacos: &[usize]) -> Option<Lugar> {
        let mut antes = self
            .atribuicoes
            .iter()
            .filter(|(_, x, _, ls)| x == l && ls == lacos && !ls.contains(&laco));
        let (em, _, e, _) = antes.next()?;
        self.lugar(*em, e)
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
            // `j -= h`: o tanto que se anda não é o tamanho de janela nenhuma
            let tamanho = matches!(self.tipo(&k), Tipo::Fixo | Tipo::Tamanho)
                && !self.andam.contains(&(a.clone(), k.clone()))
                // `v[i + salto]`, com o salto dobrando: são só duas casas
                && (*op == OpBin::Sub || self.mudam.get(&k).is_none_or(|ms| ms.len() < 2));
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
                desconta: (*op == OpBin::Sub)
                    .then(|| self.descontam.iter().find(|s| dentro(x.expr.span, **s)))
                    .flatten()
                    .copied(),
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
    let mut c = an.concluir();
    an.mesma_descida(&mut c);
    let mut r = Ponteiros::default();
    let pares = an.pares();
    // `const NADA = -1; var cabeca = NADA`
    let sem = an.atribuicoes.iter().filter(|(em, _, e, _)| {
        let c = an.lugar(*em, e).filter(|l| an.constantes.contains(l));
        c.is_some_and(|l| an.sem_lugar.contains(&l))
    });
    let sem: Vec<Lugar> = sem.map(|(_, l, ..)| l.clone()).collect();
    an.sem_lugar.extend(sem);
    let limita = |l: &Lugar| pares.iter().any(|p| p.de == *l || p.ate == *l);
    let mut limites: HashSet<Lugar> = HashSet::new();
    for l in c.fatos.keys() {
        if limita(l) {
            limites.insert(l.clone());
        }
    }
    for par in pares {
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
                desconta: par.desconta,
            };
            if !r.trechos.contains(&t) {
                r.trechos.push(t);
            }
        }
    }
    for (var, fatos) in &c.fatos {
        let direta = c.diretos.contains(var);
        if !direta && !limites.contains(var) && an.so_da_o_valor(var) {
            continue;
        }
        for (base, eixo) in fatos {
            r.pontos.push(Ponto {
                var: var.clone(),
                base: base.clone(),
                eixo: *eixo,
                sem_lugar: an.sem_lugar.contains(var),
                fraca: !direta && !limites.contains(var),
                guardada: c.pedidos.contains(var)
                    || !limites.contains(var) && an.so_guarda(&c, &limites, var),
                so_em: if limites.contains(var) {
                    Vec::new()
                } else {
                    an.so_em_quem_entra(var, base, *eixo)
                },
                vida: an.vida(var, base, *eixo),
            });
        }
    }
    r.rotulos = an.rotulos(p);
    r.indices = an.indices_de_cada(&r.rotulos);
    r.fora = an.campos_de_outra(&c);
    r.retas = an.retas(&c);
    r.dobras = an.dobras(&c);
    r.aneis = an.aneis();
    r.leem = std::mem::take(&mut an.leem);
    for ((_, trecho), nomes) in &an.locais {
        for n in trecho.iter().flat_map(|_| nomes) {
            r.de_dentro.entry(n.clone()).or_default().extend(*trecho);
        }
    }
    for x in an.indices.iter().filter(|x| x.eixo == 1) {
        if !r.com_coluna.contains(&x.base) {
            r.com_coluna.push(x.base.clone());
        }
    }
    // a ordem em que saem é sempre a mesma: a dos nomes e, com o mesmo nome,
    // a variável da função antes do campo
    r.pontos.sort_by_cached_key(|p| {
        let campo = matches!(p.var.escopo, Escopo::Classe(_));
        let nomes = (p.var.caminho.clone(), p.base.caminho.clone(), p.eixo, campo);
        (nomes, format!("{:?} {:?}", p.var, p.base))
    });
    r
}
