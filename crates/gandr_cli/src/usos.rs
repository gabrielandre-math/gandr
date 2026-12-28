//! O que cada passo usou nas estruturas de dados: a casa lida ou escrita, as
//! que o laço já percorreu e as variáveis que dizem a posição (`i` e `j` de
//! `m[i][j]`).
//!
//! As casas vêm da máquina ([`gandr_vm::usos`]), que anota cada leitura e
//! escrita da execução. Do código ([`Leituras`]) vem só o que a execução não
//! diz: que variável indexa que estrutura e qual laço a percorre, para saber
//! desde quando contar as casas já percorridas.

mod cena;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use gandr_diagnosticos::Span;
use gandr_sintaxe::ast::{
    Alvo, CorpoFuncao, Expr, ExprK, InstrK, MembroK, TipoAst, TipoClasse, TipoMetodo,
};
use gandr_vm::desenho::reconhecer::{Classes, TipoCampo};
use gandr_vm::usos::{Uso, Usos};
use gandr_vm::{
    Apontado, Caixa, Marcas, Nomeada, Numeracao, Retrato, TextoVisto, Txt, UsosVistos, Valor,
    Visto, Vm, Volta,
};

use crate::lsp::refatorar::{visitar, No};
use crate::mesa::Biblioteca;
use crate::ponteiros::{self, Ponteiros};
use crate::Projeto;

/// Casas já percorridas que um passo devolve; numa estrutura maior ficam as
/// mais próximas do começo do laço e o painel avisa.
const MAXIMO_PASSADAS: usize = 20_000;

/// Casas lidas em ordem que um passo devolve de cada vetor.
const MAXIMO_DA_SEQUENCIA: usize = 256;

/// `isto.itens`: o nome de uma variável e os campos a partir dela.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Caminho {
    raiz: String,
    campos: Vec<String>,
}

impl Caminho {
    fn de(e: &Expr) -> Option<Caminho> {
        match &e.tipo {
            ExprK::Nome(n) => Some(Caminho {
                raiz: n.clone(),
                campos: Vec::new(),
            }),
            ExprK::Membro { objeto, nome, .. } => {
                let mut c = Caminho::de(objeto)?;
                c.campos.push(nome.clone());
                Some(c)
            }
            ExprK::Desembrulhar(x) => Caminho::de(x),
            _ => None,
        }
    }

    fn nome(&self) -> String {
        std::iter::once(&self.raiz)
            .chain(&self.campos)
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(".")
    }

    /// O valor que o caminho dá agora na máquina.
    fn valor(&self, vm: &Vm) -> Option<gandr_vm::Valor> {
        let mut v = vm.valor_de(&self.raiz)?;
        for campo in &self.campos {
            let gandr_vm::Valor::Objeto(o) = &v else {
                return None;
            };
            let x = o.campo(campo)?;
            v = x;
        }
        Some(v)
    }

    /// O valor que o caminho dá na função que está rodando.
    fn seguir<'a>(&self, r: &'a Retrato, montao: &HashMap<u64, &'a Caixa>) -> Option<&'a Visto> {
        let mut v = variavel(r, &self.raiz)?;
        for campo in &self.campos {
            let Visto::Ref(id) = v else { return None };
            let Some(Caixa::Objeto { campos, .. }) = montao.get(id).copied() else {
                return None;
            };
            v = campos.iter().find(|(n, _)| **n == **campo).map(|x| &x.1)?;
        }
        Some(v)
    }
}

/// A variável `nome` da função que está rodando, ou a global.
fn variavel<'a>(r: &'a Retrato, nome: &str) -> Option<&'a Visto> {
    let do_quadro = r.quadros.last().and_then(|q| {
        // numa sombra, vale a mais recente
        q.variaveis.iter().rev().find(|(n, _)| &**n == nome)
    });
    do_quadro
        .or_else(|| r.globais.iter().find(|(n, _)| &**n == nome))
        .map(|(_, v)| v)
}

#[derive(Debug, Clone)]
enum Tipo {
    /// `v[i]`, `m[i][j]`: as variáveis de cada índice (`None`: uma conta).
    Indice(Vec<Option<String>>),
    /// `t[i:j]`: um pedaço dela.
    Fatia,
    /// `no.valor`: o campo lido de uma variável.
    Campo,
    /// `para x em v`.
    Volta,
    /// `g.vizinhos(x)`: um método que consulta os campos do objeto. Os que
    /// procuram num texto (`digitos.encontrar(c)`) abrem ele em letras.
    Metodo { procura: bool },
}

/// Uma variável usada como chave ou argumento, e de quê.
#[derive(Debug, Clone, PartialEq)]
struct Chaveada {
    funcao: usize,
    base: Option<Caminho>,
    nome: String,
}

/// Um `para cada` do código: as variáveis dele e o que ele percorre.
#[derive(Debug)]
struct VoltaLida {
    laco: usize,
    nomes: Vec<(Option<usize>, String)>,
    base: Option<Caminho>,
    /// O `k` de `d[k]` e de `g.f(k)`.
    chave: Option<Expr>,
    /// A lista ou o texto está escrito no próprio laço.
    escrita: bool,
    /// O laço percorre o que uma chamada devolveu: a lista pode não ter nome.
    de_chamada: bool,
    /// `.enumerar()`: cada item vem com o número dele na frente.
    enumerada: bool,
    /// De que estruturas à vista os itens saem, na ordem.
    fontes: Fontes,
}

/// De onde saem os itens de um `para cada`: a volta `n` é a posição `n` delas.
#[derive(Debug, Clone, PartialEq)]
enum Fontes {
    Nenhuma,
    /// `d`, `d.itens()`, `v.copiar()`, `t.minusculo()`.
    Uma(Caminho),
    /// `v.inverter()`.
    AoContrario(Caminho),
    /// `a.concatenar(b)`.
    Juntas(Vec<Caminho>),
}

fn fontes_da_volta(e: &Expr) -> Fontes {
    let e = sem_desembrulhar(e);
    if let Some(c) = Caminho::de(e) {
        return Fontes::Uma(c);
    }
    let juntar = |a: &Expr, b: &Expr| {
        let em_ordem = |f: Fontes| match f {
            Fontes::Uma(c) => Some(vec![c]),
            Fontes::Juntas(cs) => Some(cs),
            _ => None,
        };
        let ds = em_ordem(fontes_da_volta(a)).zip(em_ordem(fontes_da_volta(b)));
        ds.map_or(Fontes::Nenhuma, |(mut a, b)| {
            a.extend(b);
            Fontes::Juntas(a)
        })
    };
    match &e.tipo {
        ExprK::Chamada { funcao, args } => {
            let ExprK::Membro { objeto, nome, .. } = &funcao.tipo else {
                return Fontes::Nenhuma;
            };
            match (nome.as_str(), args.as_slice()) {
                (
                    "enumerar" | "itens" | "chaves" | "valores" | "copiar" | "minusculo"
                    | "maiusculo" | "caracteres" | "letras",
                    [],
                ) => fontes_da_volta(objeto),
                ("inverter" | "inverso" | "invertido", []) => match fontes_da_volta(objeto) {
                    Fontes::Uma(c) => Fontes::AoContrario(c),
                    _ => Fontes::Nenhuma,
                },
                ("concatenar", [b]) => juntar(objeto, &b.valor),
                _ => Fontes::Nenhuma,
            }
        }
        ExprK::Binaria(gandr_sintaxe::ast::OpBin::Soma, a, b) => juntar(a, b),
        _ => Fontes::Nenhuma,
    }
}

/// Um lugar do código que usa uma estrutura.
#[derive(Debug, Clone)]
struct Acesso {
    base: Caminho,
    tipo: Tipo,
    funcao: usize,
    /// Os laços em volta, do de fora para o de dentro.
    lacos: Vec<usize>,
    /// O laço que faz o índice andar.
    percorre: Option<usize>,
    /// O laço em que uma passada inteira pela estrutura acontece: o de dentro,
    /// quando ele sozinho move todos os índices.
    passada: Option<usize>,
}

#[derive(Debug)]
struct Laco {
    span: Span,
    funcao: usize,
    dentro_de: Vec<usize>,
    /// As variáveis que o próprio laço cria e faz andar.
    dele: Vec<String>,
    /// `enquanto`, `fazer` e `repita`: quem anda é o corpo.
    livre: bool,
    /// O que roda a cada volta: o resto é o cabeçalho.
    corpo: Span,
}

#[derive(Debug)]
struct FuncaoLida {
    span: Span,
    principal: bool,
    nome: Option<String>,
}

/// O que uma função muda numa estrutura, e onde.
struct Mexe {
    funcao: usize,
    base: Caminho,
    span: Span,
}

/// O que o código do projeto diz sobre quem percorre o quê.
#[derive(Debug, Default)]
pub struct Leituras {
    funcoes: Vec<FuncaoLida>,
    lacos: Vec<Laco>,
    acessos: Vec<Acesso>,
    /// Trechos de instruções cuja condição compara um valor de uma estrutura.
    compara: HashSet<(u32, u32)>,
    /// `inicio` e `fim` de `meio = (inicio + fim) // 2`, por função e índice.
    limites: HashMap<(usize, String), Vec<String>>,
    /// Os campos de cada classe, com o tipo.
    classes: Rc<Classes>,
    /// As variáveis que servem de índice em cada função, com os laços que as
    /// movem.
    indices: HashMap<usize, BTreeMap<String, Vec<usize>>>,
    chaveadas: Vec<Chaveada>,
    voltas: Vec<VoltaLida>,
    /// As variáveis de `chaveadas` e `voltas` em cada função, com os laços que
    /// as movem.
    nomeadas: HashMap<usize, BTreeMap<String, Vec<usize>>>,
    ponteiros: Ponteiros,
    /// Laços que continuam a passada de outros que vieram antes: `enquanto i <
    /// n` depois de `enquanto i < n e j < m`.
    continua: HashMap<usize, Vec<usize>>,
    /// As funções que chamam a si mesmas, mudam uma estrutura antes e desfazem
    /// depois; com cada uma, as estruturas.
    desfazem: HashMap<usize, Vec<Caminho>>,
    /// A classe acima de cada uma.
    acima: HashMap<String, String>,
}

fn dentro(s: Span, de: Span) -> bool {
    s.inicio >= de.inicio && s.fim <= de.fim
}

/// Os nomes de variáveis lidos numa expressão.
fn nomes_de(e: &Expr, saida: &mut BTreeSet<String>) {
    if let ExprK::Nome(n) = &e.tipo {
        saida.insert(n.clone());
    }
    let mut fs = Vec::new();
    crate::lsp::refatorar::filhos(e, &mut fs);
    for f in fs {
        nomes_de(f, saida);
    }
}

fn nomes_do_alvo(a: &Alvo, saida: &mut Vec<String>) {
    match a {
        Alvo::Nome(d) => saida.push(d.nome.clone()),
        Alvo::Tupla(xs, _) => xs.iter().for_each(|x| nomes_do_alvo(x, saida)),
        Alvo::Vetor { itens, resto, .. } => {
            itens.iter().for_each(|x| nomes_do_alvo(x, saida));
            saida.extend(resto.iter().map(|d| d.nome.clone()));
        }
        Alvo::Registro(cs, _) => cs.iter().for_each(|c| nomes_do_alvo(&c.alvo, saida)),
    }
}

/// As variáveis de um `para cada`, com o lugar de cada uma no item.
fn nomes_da_volta(a: &Alvo) -> Vec<(Option<usize>, String)> {
    match a {
        Alvo::Nome(d) => vec![(None, d.nome.clone())],
        Alvo::Tupla(xs, _) => xs
            .iter()
            .enumerate()
            .filter_map(|(i, x)| match x {
                Alvo::Nome(d) => Some((Some(i), d.nome.clone())),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// A lista que só o laço segura: escrita nele, `[3, 1, 2]`, ou feita ali de um
/// texto, `conta.dividir(" ")`, ou o que uma função devolveu: `divisores(n)`.
fn feita_ali(e: &Expr) -> bool {
    match &e.tipo {
        ExprK::Vetor(..) | ExprK::Texto(..) => true,
        // `postos + [fim]`: o vetor que a soma faz também não tem nome
        ExprK::Binaria(gandr_sintaxe::ast::OpBin::Soma, a, b) => [a, b]
            .iter()
            .any(|x| matches!(&sem_desembrulhar(x).tipo, ExprK::Vetor(..)) || feita_ali(x)),
        ExprK::Chamada { funcao, .. } => match &funcao.tipo {
            ExprK::Membro { nome, .. } => {
                matches!(nome.as_str(), "dividir" | "linhas" | "palavras")
            }
            ExprK::Nome(_) => true,
            _ => false,
        },
        _ => false,
    }
}

/// O que o `para cada` percorre: `v`, `d[k]`, `g.vizinhos(k)`, também com
/// `.enumerar()`, `.itens()` ou `.chaves()` no fim.
fn volta_lida(laco: usize, alvo: &Alvo, iteravel: &Expr) -> VoltaLida {
    let mut alvo = alvo;
    let mut e = sem_desembrulhar(iteravel);
    let mut v = VoltaLida {
        laco,
        nomes: Vec::new(),
        base: None,
        chave: None,
        escrita: feita_ali(e),
        de_chamada: false,
        enumerada: false,
        fontes: fontes_da_volta(iteravel),
    };
    loop {
        match &e.tipo {
            ExprK::Chamada { funcao, args } => {
                let ExprK::Membro { objeto, nome, .. } = &funcao.tipo else {
                    break;
                };
                match (nome.as_str(), args.as_slice()) {
                    ("enumerar", []) => {
                        v.enumerada = true;
                        if let Alvo::Tupla(xs, _) = alvo {
                            if let [_, item] = xs.as_slice() {
                                alvo = item;
                            }
                        }
                        e = sem_desembrulhar(objeto);
                        v.escrita = feita_ali(e);
                        continue;
                    }
                    ("itens" | "chaves" | "copiar" | "ordenado", []) => {
                        e = sem_desembrulhar(objeto);
                        continue;
                    }
                    // `d.obter(k, [])`: a segunda parte é só o que vale sem a chave
                    (_, [k]) | ("obter", [k, _]) => {
                        v.base = Caminho::de(objeto);
                        v.chave = Some(k.valor.clone());
                    }
                    _ => v.base = Caminho::de(objeto),
                }
            }
            ExprK::Indice(o, k) => {
                v.base = Caminho::de(o);
                v.chave = Some((**k).clone());
            }
            _ => v.base = Caminho::de(e),
        }
        break;
    }
    v.de_chamada =
        v.fontes == Fontes::Nenhuma && matches!(&sem_desembrulhar(e).tipo, ExprK::Chamada { .. });
    v.nomes = nomes_da_volta(alvo);
    v
}

/// Uma mudança de variável no código: quem muda, de que conta e onde.
struct Muda {
    funcao: usize,
    nome: String,
    lacos: Vec<usize>,
    de: BTreeSet<String>,
    onde: Span,
    /// `i++`, `i += 2`, `i = (i + 1) % n`: anda a partir de onde estava.
    passo: bool,
}

/// `i + 1`, `(i + 1) % n`: uma conta que parte do próprio `nome`, sem ler
/// nada de outro lugar.
fn parte_dele(nome: &str, e: &Expr) -> bool {
    match &sem_desembrulhar(e).tipo {
        ExprK::Nome(n) => n == nome,
        ExprK::Binaria(op, a, b) => {
            !matches!(
                op,
                gandr_sintaxe::ast::OpBin::Div | gandr_sintaxe::ast::OpBin::Mul
            ) && (parte_dele(nome, a) || parte_dele(nome, b))
        }
        _ => false,
    }
}

/// O tipo de um campo como o desenho o entende.
fn tipo_de_campo(t: &TipoAst) -> TipoCampo {
    match t {
        TipoAst::Opcional(t, _) => tipo_de_campo(t),
        TipoAst::Vetor(t, _) => TipoCampo::Vetor(Box::new(tipo_de_campo(t))),
        TipoAst::Nome {
            nome, argumentos, ..
        } => {
            let interno =
                |i: usize| Box::new(argumentos.get(i).map_or(TipoCampo::Outro, tipo_de_campo));
            match gandr_diagnosticos::sem_acentos(nome).as_str() {
                "vetor" | "lista" | "conjunto" => TipoCampo::Vetor(interno(0)),
                "dicionario" => TipoCampo::Dicionario(interno(1)),
                _ if nome.starts_with(char::is_uppercase) => TipoCampo::Classe(nome.clone()),
                _ => TipoCampo::Outro,
            }
        }
        TipoAst::Tupla(..) | TipoAst::Funcao(..) => TipoCampo::Outro,
    }
}

/// Os campos que a classe começa com 0: `topo: inteiro = 0`, ou `isto.topo = 0`
/// no construtor.
fn comecam_em_zero(c: &gandr_sintaxe::ast::Classe) -> Vec<String> {
    let zero = |e: &Expr| matches!(e.tipo, ExprK::Inteiro(0));
    let mut v = Vec::new();
    for m in &c.membros {
        match &m.k {
            MembroK::Campo { decl, valor, .. } if valor.as_ref().is_some_and(zero) => {
                v.push(decl.nome.clone())
            }
            MembroK::Metodo {
                tipo: TipoMetodo::Construtor,
                funcao,
                ..
            } => {
                let CorpoFuncao::Bloco(b) = &funcao.corpo else {
                    continue;
                };
                for i in &b.instrucoes {
                    let InstrK::Atribuicao {
                        alvo,
                        op: None,
                        valor,
                        ..
                    } = &i.tipo
                    else {
                        continue;
                    };
                    let Some(k) = Caminho::de(alvo).filter(|k| k.raiz == "isto") else {
                        continue;
                    };
                    if let ([campo], true) = (k.campos.as_slice(), zero(valor)) {
                        v.push(campo.clone());
                    }
                }
            }
            _ => {}
        }
    }
    v
}

/// O que cada classe, registro e enumeração do projeto declara.
fn classes_do_projeto(p: &Projeto) -> Classes {
    let mut r = Classes::default();
    let nome_de = |t: &TipoAst| match tipo_de_campo(t) {
        TipoCampo::Classe(n) => Some(n),
        _ => None,
    };
    for m in &p.modulos {
        visitar(&m.arvore.instrucoes, &mut |pilha| {
            let Some(No::I(i)) = pilha.last() else { return };
            let InstrK::Classe(c) = &i.tipo else { return };
            let acima = c.pai.iter().chain(&c.interfaces).chain(&c.mesclas);
            let campos = c
                .membros
                .iter()
                .filter(|m| !m.estatico)
                .filter_map(|m| match &m.k {
                    MembroK::Campo { decl, tipo, .. } => Some((
                        decl.nome.clone(),
                        tipo.as_ref().map_or(TipoCampo::Outro, tipo_de_campo),
                    )),
                    MembroK::Metodo { .. } => None,
                });
            r.declarar(
                &c.nome.nome,
                acima.filter_map(nome_de).collect(),
                campos.collect(),
            );
            for campo in comecam_em_zero(c) {
                r.marcar_zero(&c.nome.nome, &campo);
            }
            if c.tipo == TipoClasse::Registro {
                r.marcar_registro(&c.nome.nome);
            }
            for v in &c.variantes {
                r.marcar_variante(&format!("{}.{}", c.nome.nome, v.nome.nome));
                let campos = v
                    .campos
                    .iter()
                    .map(|(d, t)| (d.nome.clone(), tipo_de_campo(t)));
                r.declarar(
                    &format!("{}.{}", c.nome.nome, v.nome.nome),
                    vec![c.nome.nome.clone()],
                    campos.collect(),
                );
            }
        });
    }
    r
}

/// O retrato desta máquina leva o que o passo a passo desenha: os valores da
/// biblioteca com o conteúdo e as funções guardadas em variáveis.
pub fn ligar_vistas(vm: &mut Vm, p: &Projeto) {
    vm.vistas = true;
    vm.variaveis_globais = variaveis_globais(p);
}

/// Os nomes das variáveis de fora das funções, em todos os arquivos.
fn variaveis_globais(p: &Projeto) -> HashSet<Txt> {
    let mut nomes = Vec::new();
    for m in &p.modulos {
        for i in &m.arvore.instrucoes {
            let i = match &i.tipo {
                InstrK::Exportar(x) => x,
                _ => i,
            };
            if let InstrK::Var { alvo, .. } = &i.tipo {
                nomes_do_alvo(alvo, &mut nomes);
            }
        }
    }
    nomes.into_iter().map(Txt::from).collect()
}

impl Leituras {
    pub fn do_projeto(p: &Projeto) -> Leituras {
        let mut l = Leituras {
            classes: Rc::new({
                let mut c = classes_do_projeto(p);
                c.indicios = crate::indicios::do_projeto(p);
                c
            }),
            ..Default::default()
        };
        let mut muda: Vec<Muda> = Vec::new();
        // índices de cada acesso, para achar o laço que os move
        let mut nomes: Vec<Vec<BTreeSet<String>>> = Vec::new();
        let mut mexem: Vec<Mexe> = Vec::new();
        let mut a_si: Vec<(usize, Span)> = Vec::new();
        for m in &p.modulos {
            let principal = l.funcoes.len();
            l.funcoes.push(FuncaoLida {
                span: Span {
                    inicio: m.base,
                    fim: m.base + m.fonte.texto.len() as u32,
                },
                principal: true,
                nome: None,
            });
            let mut por_funcao: HashMap<(u32, u32), usize> = HashMap::new();
            let mut por_laco: HashMap<(u32, u32), usize> = HashMap::new();
            visitar(&m.arvore.instrucoes, &mut |pilha| {
                let no = pilha[pilha.len() - 1];
                if let No::F(f) = no {
                    por_funcao.insert((f.span.inicio, f.span.fim), l.funcoes.len());
                    l.funcoes.push(FuncaoLida {
                        span: f.span,
                        principal: false,
                        nome: f.nome.as_ref().map(|d| d.nome.clone()),
                    });
                    return;
                }
                // a função mais de dentro e os laços dela em volta deste nó
                let mut funcao = principal;
                let mut lacos: Vec<usize> = Vec::new();
                for n in &pilha[..pilha.len() - 1] {
                    match n {
                        No::F(f) => {
                            funcao = por_funcao[&(f.span.inicio, f.span.fim)];
                            lacos.clear();
                        }
                        No::I(i) => lacos.extend(por_laco.get(&(i.span.inicio, i.span.fim))),
                        _ => {}
                    }
                }
                let mut mudar = |nome: &str, lacos: &[usize], de: Option<&Expr>, passo: bool| {
                    let mut ns = BTreeSet::new();
                    if let Some(e) = de {
                        nomes_de(e, &mut ns);
                    }
                    muda.push(Muda {
                        funcao,
                        nome: nome.to_string(),
                        lacos: lacos.to_vec(),
                        de: ns,
                        onde: no.span(),
                        passo,
                    });
                };
                match no {
                    No::I(i) => {
                        let eh_laco = matches!(
                            i.tipo,
                            InstrK::Enquanto { .. }
                                | InstrK::Fazer { .. }
                                | InstrK::Repita { .. }
                                | InstrK::ParaNumerico { .. }
                                | InstrK::ParaCada { .. }
                                | InstrK::ParaC { .. }
                        );
                        if eh_laco {
                            let n = l.lacos.len();
                            por_laco.insert((i.span.inicio, i.span.fim), n);
                            l.lacos.push(Laco {
                                span: i.span,
                                funcao,
                                dentro_de: lacos.clone(),
                                dele: match &i.tipo {
                                    InstrK::ParaNumerico { var, .. } => vec![var.nome.clone()],
                                    InstrK::ParaCada { alvo, .. } => {
                                        let mut ns = Vec::new();
                                        nomes_do_alvo(alvo, &mut ns);
                                        ns
                                    }
                                    _ => Vec::new(),
                                },
                                livre: matches!(
                                    i.tipo,
                                    InstrK::Enquanto { .. }
                                        | InstrK::Fazer { .. }
                                        | InstrK::Repita { .. }
                                ),
                                corpo: match &i.tipo {
                                    InstrK::Enquanto { corpo, .. }
                                    | InstrK::Fazer { corpo, .. }
                                    | InstrK::Repita { corpo, .. }
                                    | InstrK::ParaNumerico { corpo, .. }
                                    | InstrK::ParaCada { corpo, .. }
                                    | InstrK::ParaC { corpo, .. } => corpo.span,
                                    _ => i.span,
                                },
                            });
                            lacos.push(n);
                        }
                        match &i.tipo {
                            InstrK::Var {
                                alvo,
                                valor: Some(v),
                                ..
                            } => {
                                let mut ns = Vec::new();
                                nomes_do_alvo(alvo, &mut ns);
                                for n in ns {
                                    mudar(&n, &lacos, Some(v), false);
                                }
                            }
                            InstrK::Atribuicao {
                                alvo, valor, op, ..
                            } => match &alvo.tipo {
                                ExprK::Nome(n) => {
                                    let passo = op.is_some() || parte_dele(n, valor);
                                    mudar(n, &lacos, Some(valor), passo);
                                }
                                ExprK::Tupla(xs) => {
                                    for x in xs {
                                        if let ExprK::Nome(n) = &x.tipo {
                                            mudar(n, &lacos, Some(valor), false);
                                        }
                                        mexem.extend(mexe(funcao, x, i.span));
                                    }
                                }
                                ExprK::Indice(..) => mexem.extend(mexe(funcao, alvo, i.span)),
                                _ => {}
                            },
                            InstrK::Incremento { alvo, .. } => {
                                if let ExprK::Nome(n) = &alvo.tipo {
                                    mudar(n, &lacos, None, true);
                                }
                            }
                            InstrK::ParaNumerico { var, .. } => {
                                mudar(&var.nome, &lacos, None, false);
                            }
                            InstrK::ParaCada { alvo, iteravel, .. } => {
                                let mut ns = Vec::new();
                                nomes_do_alvo(alvo, &mut ns);
                                for n in ns {
                                    mudar(&n, &lacos, None, false);
                                }
                                let laco = lacos.last().copied().unwrap_or(0);
                                l.voltas.push(volta_lida(laco, alvo, iteravel));
                                if let Some(base) = Caminho::de(iteravel) {
                                    l.acessos.push(Acesso {
                                        base,
                                        tipo: Tipo::Volta,
                                        funcao,
                                        percorre: lacos.last().copied(),
                                        passada: lacos.last().copied(),
                                        lacos: lacos.clone(),
                                    });
                                    nomes.push(Vec::new());
                                }
                            }
                            _ => {}
                        }
                        let cond = match &i.tipo {
                            InstrK::Se { cond, .. }
                            | InstrK::Enquanto { cond, .. }
                            | InstrK::Fazer { cond, .. }
                            | InstrK::Repita { cond, .. } => Some(cond),
                            InstrK::ParaC { cond, .. } => cond.as_ref(),
                            _ => None,
                        };
                        if let Some(c) = cond {
                            if compara_estrutura(c, false) {
                                l.compara.insert((i.span.inicio, i.span.fim));
                                l.compara.insert((c.span.inicio, c.span.fim));
                            }
                        }
                    }
                    No::E(e) => {
                        let pai = pilha.len().checked_sub(2).map(|k| pilha[k]);
                        let e_objeto = |x: &Expr| std::ptr::eq(x, e);
                        match &e.tipo {
                            ExprK::Indice(..) => {
                                if let Some(No::E(p)) = pai {
                                    if matches!(&p.tipo, ExprK::Indice(o, _) if e_objeto(o)) {
                                        return;
                                    }
                                }
                                let mut indices: Vec<&Expr> = Vec::new();
                                let mut x = e;
                                while let ExprK::Indice(o, i) = &x.tipo {
                                    indices.insert(0, i);
                                    x = o;
                                }
                                let Some(base) = Caminho::de(x) else { return };
                                for (k, i) in indices.iter().enumerate() {
                                    if let ExprK::Nome(n) = &sem_desembrulhar(i).tipo {
                                        l.chaveadas.push(Chaveada {
                                            funcao,
                                            base: (k == 0).then(|| base.clone()),
                                            nome: n.clone(),
                                        });
                                    }
                                }
                                let simples = indices
                                    .iter()
                                    .map(|i| match &i.tipo {
                                        ExprK::Nome(n) => Some(n.clone()),
                                        _ => None,
                                    })
                                    .collect();
                                nomes.push(
                                    indices
                                        .iter()
                                        .map(|i| {
                                            let mut ns = BTreeSet::new();
                                            nomes_de(i, &mut ns);
                                            ns
                                        })
                                        .collect(),
                                );
                                l.acessos.push(Acesso {
                                    base,
                                    tipo: Tipo::Indice(simples),
                                    funcao,
                                    lacos,
                                    percorre: None,
                                    passada: None,
                                });
                            }
                            ExprK::Fatia { objeto, .. } => {
                                let Some(base) = Caminho::de(objeto) else {
                                    return;
                                };
                                nomes.push(Vec::new());
                                l.acessos.push(Acesso {
                                    base,
                                    tipo: Tipo::Fatia,
                                    funcao,
                                    lacos,
                                    percorre: None,
                                    passada: None,
                                });
                            }
                            ExprK::Chamada { funcao: f, args } => {
                                let chamado = match &f.tipo {
                                    ExprK::Nome(n) => Some(n),
                                    ExprK::Membro { nome, .. } => Some(nome),
                                    _ => None,
                                };
                                if chamado.is_some() && chamado == l.funcoes[funcao].nome.as_ref() {
                                    a_si.push((funcao, e.span));
                                }
                                if let ExprK::Membro { objeto, nome, .. } = &f.tipo {
                                    let muda = matches!(
                                        nome.as_str(),
                                        "trocar" | "adicionar" | "removerUltimo" | "remover"
                                    );
                                    if let (true, Some(base)) = (muda, Caminho::de(objeto)) {
                                        mexem.push(Mexe {
                                            funcao,
                                            base,
                                            span: e.span,
                                        });
                                    }
                                }
                                let base = match &f.tipo {
                                    ExprK::Membro { objeto, .. } => Caminho::de(objeto),
                                    _ => None,
                                };
                                let mut ns = BTreeSet::new();
                                for a in args {
                                    nomes_de(&a.valor, &mut ns);
                                    if let ExprK::Nome(n) = &sem_desembrulhar(&a.valor).tipo {
                                        l.chaveadas.push(Chaveada {
                                            funcao,
                                            base: base.clone(),
                                            nome: n.clone(),
                                        });
                                    }
                                }
                                if let Some(base) = base {
                                    nomes.push(vec![ns]);
                                    let procura = chamado.is_some_and(|n| {
                                        ["encontrar", "encontrarUltimo", "contem", "inclui"]
                                            .contains(&n.as_str())
                                    });
                                    // `t.fatiar(i, j)`: um pedaço dele, como `t[i:j]`
                                    let procura = procura || chamado.is_some_and(|n| n == "fatiar");
                                    l.acessos.push(Acesso {
                                        base,
                                        tipo: Tipo::Metodo { procura },
                                        funcao,
                                        lacos,
                                        percorre: None,
                                        passada: None,
                                    });
                                }
                            }
                            ExprK::Membro { objeto, .. } => {
                                let ExprK::Nome(n) = &sem_desembrulhar(objeto).tipo else {
                                    return;
                                };
                                nomes.push(vec![BTreeSet::from([n.clone()])]);
                                l.acessos.push(Acesso {
                                    base: Caminho {
                                        raiz: n.clone(),
                                        campos: Vec::new(),
                                    },
                                    tipo: Tipo::Campo,
                                    funcao,
                                    lacos,
                                    percorre: None,
                                    passada: None,
                                });
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            });
        }
        // o laço que faz cada índice andar: o mais de dentro, entre os que
        // estão em volta, em que a variável muda; com dois índices, o de fora
        for (a, ns) in l.acessos.iter_mut().zip(&nomes) {
            if a.percorre.is_some() {
                continue;
            }
            let do_nome = |n: &String| {
                a.lacos.iter().rposition(|laco| {
                    muda.iter()
                        .any(|m| m.funcao == a.funcao && m.nome == *n && m.lacos.contains(laco))
                })
            };
            let fora = ns.iter().flatten().filter_map(do_nome).min();
            a.percorre = fora.map(|k| a.lacos[k]);
            // `enquanto v[i] < x { i++; }` dentro de um laço em que `i` só anda
            // para a frente: a passada é a do laço de fora
            let do_andar = |n: &String| {
                let mut k = do_nome(n)?;
                while k > 0 && l.lacos[a.lacos[k]].livre {
                    let (este, fora) = (l.lacos[a.lacos[k]].span, a.lacos[k - 1]);
                    let mut mudam = muda.iter().filter(|m| {
                        m.funcao == a.funcao && m.nome == *n && m.lacos.contains(&fora)
                    });
                    let mut dentro_dele = mudam.clone().filter(|m| dentro(m.onde, este));
                    if !dentro_dele.any(|m| m.passo)
                        || mudam.any(|m| !m.passo && !dentro(m.onde, este))
                    {
                        break;
                    }
                    k -= 1;
                }
                Some(k)
            };
            let passada = ns
                .iter()
                .filter_map(|eixo| eixo.iter().filter_map(do_andar).max())
                .min();
            a.passada = passada.map(|k| a.lacos[k]);
        }
        l.ligar_passadas(&muda, &nomes);
        for (funcao, chamada) in &a_si {
            let deles = |antes: bool| {
                mexem.iter().filter(move |m| {
                    m.funcao == *funcao
                        && if antes {
                            m.span.fim <= chamada.inicio
                        } else {
                            m.span.inicio >= chamada.fim
                        }
                })
            };
            for m in deles(true) {
                if deles(false).any(|x| x.base == m.base) {
                    let v = l.desfazem.entry(*funcao).or_default();
                    if !v.contains(&m.base) {
                        v.push(m.base.clone());
                    }
                }
            }
        }
        for m in &p.modulos {
            visitar(&m.arvore.instrucoes, &mut |pilha| {
                let Some(No::C(c)) = pilha.last() else { return };
                if let Some(TipoAst::Nome { nome, .. }) = &c.pai {
                    l.acima.insert(c.nome.nome.clone(), nome.clone());
                }
            });
        }
        let por_trecho = |s: Span| (s.inicio, s.fim);
        let principais: Vec<usize> = (0..l.funcoes.len())
            .filter(|&k| l.funcoes[k].principal)
            .collect();
        l.ponteiros = ponteiros::analisar(
            p,
            &ponteiros::Numeros {
                principais: &principais,
                funcoes: &l
                    .funcoes
                    .iter()
                    .enumerate()
                    .filter(|(_, f)| !f.principal)
                    .map(|(k, f)| (por_trecho(f.span), k))
                    .collect(),
                lacos: &l
                    .lacos
                    .iter()
                    .enumerate()
                    .map(|(k, x)| (por_trecho(x.span), k))
                    .collect(),
                quantas: l.funcoes.len(),
            },
        );
        // os limites da busca: `meio` sai de uma conta com `inicio` e `fim`,
        // e eles são refeitos a partir de `meio`
        for m in &muda {
            for n in &m.de {
                if *n == m.nome {
                    continue;
                }
                let volta = muda
                    .iter()
                    .any(|x| x.funcao == m.funcao && x.nome == *n && x.de.contains(&m.nome));
                if volta {
                    let v = l.limites.entry((m.funcao, m.nome.clone())).or_default();
                    if !v.contains(n) {
                        v.push(n.clone());
                    }
                }
            }
        }
        for a in &l.acessos {
            let Tipo::Indice(is) = &a.tipo else { continue };
            for n in is.iter().flatten() {
                let limites = l.limites.get(&(a.funcao, n.clone()));
                for n in std::iter::once(n).chain(limites.into_iter().flatten()) {
                    let da_funcao = l.indices.entry(a.funcao).or_default();
                    da_funcao.entry(n.clone()).or_insert_with(|| {
                        muda.iter()
                            .filter(|m| m.funcao == a.funcao && m.nome == *n)
                            .filter_map(|m| m.lacos.last().copied())
                            .collect()
                    });
                }
            }
        }
        let mut vistas: Vec<Chaveada> = Vec::new();
        for c in std::mem::take(&mut l.chaveadas) {
            if !vistas.contains(&c) {
                vistas.push(c);
            }
        }
        l.chaveadas = vistas;
        let das_chaves = l.chaveadas.iter().map(|c| (c.funcao, &c.nome));
        let das_voltas = l
            .voltas
            .iter()
            .flat_map(|v| v.nomes.iter().map(|(_, n)| (l.lacos[v.laco].funcao, n)));
        for (funcao, n) in das_chaves.chain(das_voltas) {
            l.nomeadas
                .entry(funcao)
                .or_default()
                .entry(n.clone())
                .or_insert_with(|| {
                    muda.iter()
                        .filter(|m| m.funcao == funcao && m.nome == *n)
                        .filter_map(|m| m.lacos.last().copied())
                        .collect()
                });
        }
        l
    }

    /// Que laços continuam a passada de um laço de antes, no mesmo lugar: o
    /// índice não volta ao começo entre um e outro.
    fn ligar_passadas(&mut self, muda: &[Muda], nomes: &[Vec<BTreeSet<String>>]) {
        for (a, ns) in self.acessos.iter().zip(nomes) {
            let Some(este) = a.passada.filter(|&k| self.lacos[k].livre) else {
                continue;
            };
            let l = &self.lacos[este];
            for (antes, x) in self.lacos.iter().enumerate() {
                if x.funcao != l.funcao
                    || x.dentro_de != l.dentro_de
                    || x.span.fim > l.span.inicio
                    || !x.livre
                {
                    continue;
                }
                let segue = ns.iter().flatten().any(|n| {
                    let mut dela = muda.iter().filter(|m| m.funcao == a.funcao && m.nome == *n);
                    let dentro = |s: Span, m: &Muda| dentro(m.onde, s);
                    dela.clone().any(|m| dentro(x.span, m))
                        && !dela.any(|m| m.onde.inicio >= x.span.fim && m.onde.fim <= l.span.inicio)
                });
                let v = self.continua.entry(este).or_default();
                if segue && !v.contains(&antes) {
                    v.push(antes);
                }
            }
        }
    }

    /// `classe` é `outra` ou vem dela.
    fn vem_de(&self, classe: &str, outra: &str) -> bool {
        let mut c = classe;
        for _ in 0..16 {
            if c == outra {
                return true;
            }
            match self.acima.get(c) {
                Some(x) => c = x,
                None => return false,
            }
        }
        false
    }

    /// A função mais de dentro em que o trecho está.
    fn funcao_de(&self, s: Span) -> usize {
        self.funcoes
            .iter()
            .enumerate()
            .filter(|(_, f)| dentro(s, f.span))
            .min_by_key(|(_, f)| f.span.fim - f.span.inicio)
            .map_or(0, |(i, _)| i)
    }

    /// Os laços da função em volta do trecho, do de fora para o de dentro.
    fn lacos_de(&self, funcao: usize, s: Span) -> Vec<usize> {
        let mais_fundo = self
            .lacos
            .iter()
            .enumerate()
            .filter(|(_, l)| l.funcao == funcao && dentro(s, l.span))
            .max_by_key(|(_, l)| l.dentro_de.len());
        mais_fundo.map_or_else(Vec::new, |(i, l)| {
            let mut v = l.dentro_de.clone();
            v.push(i);
            v
        })
    }

    /// Os acessos que valem para o laço de fora em que o programa está ou,
    /// fora de laços, para a função.
    fn acessos_de<'a>(
        &'a self,
        funcao: usize,
        lacos: &'a [usize],
    ) -> impl Iterator<Item = &'a Acesso> {
        self.acessos
            .iter()
            .filter(move |a| a.funcao == funcao && a.lacos.first() == lacos.first())
    }
}

/// `v[i] = x` e `m[i][j] = x`: a estrutura que a função `funcao` muda.
fn mexe(funcao: usize, alvo: &Expr, span: Span) -> Option<Mexe> {
    let mut x = alvo;
    while let ExprK::Indice(o, _) = &x.tipo {
        x = o;
    }
    matches!(alvo.tipo, ExprK::Indice(..)).then_some(())?;
    Some(Mexe {
        funcao,
        base: Caminho::de(x)?,
        span,
    })
}

/// Um valor que dá para lembrar sem segurar nada do montão.
fn guardavel(v: &Valor) -> bool {
    match v {
        Valor::Inteiro(_) | Valor::Texto(_) | Valor::Caractere(_) | Valor::Real(_) => true,
        Valor::Tupla(xs) => xs.iter().all(guardavel),
        _ => false,
    }
}

/// Um dicionário, ou uma matriz quadrada de números.
fn de_adjacencia(id: u64, montao: &HashMap<u64, &Caixa>) -> bool {
    match montao.get(&id) {
        Some(Caixa::Dicionario(_)) => true,
        Some(Caixa::Vetor(xs)) => {
            !xs.is_empty()
                && xs.iter().all(|x| match x {
                    Visto::Ref(l) => matches!(montao.get(l), Some(Caixa::Vetor(ys))
                        if ys.len() == xs.len() && ys.iter().all(|y| matches!(y, Visto::Simples { .. }))),
                    _ => false,
                })
        }
        _ => false,
    }
}

fn sem_desembrulhar(e: &Expr) -> &Expr {
    match &e.tipo {
        ExprK::Desembrulhar(x) => sem_desembrulhar(x),
        _ => e,
    }
}

/// Há, dentro de uma comparação, um `v[i]` ou um `no.valor`?
fn compara_estrutura(e: &Expr, comparando: bool) -> bool {
    match &e.tipo {
        ExprK::Lambda(_) => return false,
        ExprK::Indice(..) | ExprK::Membro { .. } if comparando => return true,
        _ => {}
    }
    let comparando = comparando || matches!(e.tipo, ExprK::Comparacao(..));
    let mut fs = Vec::new();
    crate::lsp::refatorar::filhos(e, &mut fs);
    fs.into_iter().any(|f| compara_estrutura(f, comparando))
}

/// Um quadro da pilha de chamadas, com os laços abertos nele.
struct Quadro {
    funcao: Option<usize>,
    /// O número do último uso antes de a função começar.
    desde: u32,
    lacos: Vec<(usize, u32)>,
    /// O último valor de cada índice. A variável de um `para` some por um
    /// passo entre uma volta e outra; o valor dela continua valendo.
    indices: HashMap<String, i64>,
    /// O último valor das variáveis que servem de chave, pelo mesmo motivo
    /// (só textos, números e pares deles).
    nomeadas: HashMap<String, Valor>,
    /// O valor da variável de cada `para` aberto, que some por um passo entre
    /// uma volta e outra.
    das_voltas: HashMap<usize, Vec<(String, i64)>>,
    /// Quando cada laço começou pela última vez, mesmo os que já fecharam.
    comecos: HashMap<usize, u32>,
    /// Quando começou a volta de agora de cada laço.
    voltas: HashMap<usize, u32>,
    /// A linha em que a chamada está, e a que ela rodou antes desta.
    linha: Option<Span>,
    antes: Option<Span>,
    /// A instrução em que ela está.
    instrucao: Option<u32>,
    /// As variáveis do bloco que a linha de antes fechou.
    saindo: Vec<(Txt, Valor)>,
}

/// A função e os laços em volta de um trecho.
type Lugar = (usize, Vec<usize>);

/// Acompanha a execução e monta os [`UsosVistos`] de cada passo.
pub struct Acompanha {
    leituras: Rc<Leituras>,
    biblioteca: Biblioteca,
    usos: Rc<Usos>,
    quadros: Vec<Quadro>,
    /// O último passo do aluno: a linha cujo efeito o próximo mostra.
    executou: Option<Span>,
    /// Função e laços de cada trecho já visto.
    lugares: HashMap<(u32, u32), Rc<Lugar>>,
}

impl Acompanha {
    pub fn novo(p: &Projeto, vm: &mut Vm) -> Acompanha {
        let leituras = Rc::new(Leituras::do_projeto(p));
        let usos = vm.anotar_usos();
        if !leituras.desfazem.is_empty() {
            usos.seguir_escolhas();
        }
        Acompanha {
            leituras,
            biblioteca: Biblioteca::do_projeto(p),
            usos,
            quadros: Vec::new(),
            executou: None,
            lugares: HashMap::new(),
        }
    }

    /// O que o código declara das classes do projeto.
    pub fn classes(&self) -> Rc<Classes> {
        self.leituras.classes.clone()
    }

    /// Uma função foi chamada: o quadro dela é o mais alto da pilha.
    pub fn chamada(&mut self, vm: &Vm) {
        self.quadros.truncate(vm.profundidade().saturating_sub(1));
        self.ate(vm.profundidade());
        self.usos.na_altura(vm.profundidade(), true);
    }

    fn ate(&mut self, fundo: usize) {
        self.quadros.truncate(fundo);
        while self.quadros.len() < fundo {
            self.quadros.push(Quadro {
                funcao: None,
                desde: self.usos.agora(),
                lacos: Vec::new(),
                indices: HashMap::new(),
                nomeadas: HashMap::new(),
                das_voltas: HashMap::new(),
                comecos: HashMap::new(),
                voltas: HashMap::new(),
                linha: None,
                antes: None,
                instrucao: None,
                saindo: Vec::new(),
            });
        }
    }

    /// Guarda o valor de agora dos índices da função (os que sumiram com o
    /// laço deles são esquecidos). Vale chamar um pouco antes dos passos que
    /// vão ser mostrados.
    pub fn lembrar(&mut self, vm: &Vm) {
        let Some(q) = self.quadros.last_mut() else {
            return;
        };
        let nomes = q.funcao.and_then(|f| self.leituras.indices.get(&f));
        for (n, lacos) in nomes.into_iter().flatten() {
            if let Some(x) = vm.inteiro_de(n) {
                q.indices.insert(n.clone(), x);
            } else if !lacos.iter().any(|l| q.lacos.iter().any(|(x, _)| x == l)) {
                q.indices.remove(n);
            }
        }
        for (l, _) in &q.lacos {
            let vs: Vec<(String, i64)> = self.leituras.lacos[*l]
                .dele
                .iter()
                .filter_map(|n| Some((n.clone(), vm.inteiro_de(n)?)))
                .collect();
            // em `para cada (k, i) em ...`, o `k` muda antes do `i`: até lá vale o de antes
            let antes = q.das_voltas.entry(*l).or_default();
            for (n, x) in vs {
                match antes.iter_mut().find(|(m, _)| *m == n) {
                    Some(y) => y.1 = x,
                    None => antes.push((n, x)),
                }
            }
        }
        let nomes = q.funcao.and_then(|f| self.leituras.nomeadas.get(&f));
        for (n, lacos) in nomes.into_iter().flatten() {
            if let Some(x) = vm.valor_de(n) {
                if guardavel(&x) {
                    q.nomeadas.insert(n.clone(), x);
                } else {
                    q.nomeadas.remove(n);
                }
            } else if !lacos.iter().any(|l| q.lacos.iter().any(|(x, _)| x == l)) {
                q.nomeadas.remove(n);
            }
        }
    }

    /// Um passo vai começar. Chame antes de tirar o retrato dele.
    pub fn passo(&mut self, vm: &Vm, trecho: Span) {
        self.ate(vm.profundidade());
        self.usos.na_altura(vm.profundidade(), false);
        let lugar = self.lugar(trecho);
        let agora = self.usos.agora();
        let Some(q) = self.quadros.last_mut() else {
            return;
        };
        if q.funcao.is_some_and(|f| f != lugar.0) {
            q.lacos.clear();
            q.indices.clear();
            q.nomeadas.clear();
            q.das_voltas.clear();
            q.comecos.clear();
            q.voltas.clear();
            q.desde = agora;
            q.instrucao = None;
        }
        let instrucao = vm.instrucao();
        q.saindo = q
            .instrucao
            .replace(instrucao)
            .map_or_else(Vec::new, |antes| vm.saindo(antes));
        q.funcao = Some(lugar.0);
        q.antes = q.linha.replace(trecho);
        let iguais = q
            .lacos
            .iter()
            .zip(&lugar.1)
            .take_while(|((a, _), b)| a == *b)
            .count();
        q.lacos.truncate(iguais);
        for &l in &lugar.1[iguais..] {
            q.lacos.push((l, agora));
            q.comecos.insert(l, agora);
            q.das_voltas.remove(&l);
        }
        if let Some(&l) = lugar.1.last() {
            if !dentro(trecho, self.leituras.lacos[l].corpo) || !q.voltas.contains_key(&l) {
                q.voltas.insert(l, agora);
            }
        }
    }

    /// Guarda no retrato as variáveis que saem com a linha de antes.
    pub fn saindo(&self, vm: &Vm, r: &mut Retrato, numeracao: &mut Numeracao) {
        if let Some(q) = self.quadros.last().filter(|q| !q.saindo.is_empty()) {
            vm.com_as_que_saem(&q.saindo, r, numeracao);
        }
    }

    /// Depois do retrato do passo: o que a linha que vai rodar usar começa
    /// uma lista nova. Dentro da biblioteca, tudo conta para a linha do aluno.
    pub fn seguir(&mut self, trecho: Span) {
        if !self.biblioteca.contem(trecho) {
            self.usos.novo_passo();
            self.executou = Some(trecho);
        }
    }

    fn lugar(&mut self, s: Span) -> Rc<Lugar> {
        let l = &self.leituras;
        self.lugares
            .entry((s.inicio, s.fim))
            .or_insert_with(|| {
                let f = l.funcao_de(s);
                Rc::new((f, l.lacos_de(f, s)))
            })
            .clone()
    }

    /// Desde que uso contar as casas já percorridas de uma estrutura usada
    /// pelos `acessos`: o começo do laço mais de dentro que a percorre ou,
    /// sem laço, a primeira chamada aberta desta função (a recursão).
    fn desde(&self, acessos: &[&Acesso]) -> Option<u32> {
        let q = self.quadros.last()?;
        let fundo = |l: usize| self.leituras.lacos[l].dentro_de.len();
        let do_laco = acessos
            .iter()
            .filter_map(|a| a.percorre)
            .max_by_key(|&l| fundo(l));
        if let Some(l) = do_laco {
            // dois laços um depois do outro têm a mesma fundura
            return acessos
                .iter()
                .filter_map(|a| a.percorre)
                .filter(|&x| fundo(x) == fundo(l))
                .find_map(|x| q.lacos.iter().find(|(y, _)| *y == x).map(|(_, v)| *v));
        }
        let f = q.funcao?;
        if self.leituras.funcoes[f].principal {
            return None;
        }
        self.quadros
            .iter()
            .find(|q| q.funcao == Some(f))
            .map(|q| q.desde)
    }

    /// Os usos do passo com os números do retrato `r`.
    pub fn vistos(&mut self, vm: &Vm, r: &Retrato, numeracao: &Numeracao) -> UsosVistos {
        let mut u = UsosVistos::default();
        let montao: HashMap<u64, &Caixa> = r.montao.iter().map(|(id, c)| (*id, &**c)).collect();
        self.do_passo(vm, numeracao, &montao, &mut u);
        let Some(q) = self.quadros.last() else {
            return u;
        };
        let Some(funcao) = q.funcao else { return u };
        let lacos: Vec<usize> = q.lacos.iter().map(|(l, _)| *l).collect();
        let leituras = self.leituras.clone();
        let mut por_estrutura: BTreeMap<u64, Vec<&Acesso>> = BTreeMap::new();
        let mut de_objetos: Vec<&Acesso> = Vec::new();
        for a in leituras.acessos_de(funcao, &lacos) {
            if matches!(a.tipo, Tipo::Campo | Tipo::Fatia) {
                if a.base.raiz != "isto" {
                    de_objetos.push(a);
                }
                continue;
            }
            if matches!(a.tipo, Tipo::Metodo { .. }) {
                // `g.vizinhos(x)` consulta o que o objeto guarda: valem os
                // campos que têm forma de adjacência
                if let Some(Visto::Ref(id)) = a.base.seguir(r, &montao) {
                    if let Some(Caixa::Objeto { campos, .. }) = montao.get(id) {
                        for (_, v) in campos {
                            if let Visto::Ref(c) = v {
                                if de_adjacencia(*c, &montao) {
                                    por_estrutura.entry(*c).or_default().push(a);
                                }
                            }
                        }
                    }
                }
                continue;
            }
            let Some(Visto::Ref(id)) = a.base.seguir(r, &montao) else {
                continue;
            };
            if !matches!(montao.get(id), Some(Caixa::Objeto { .. }) | None) {
                por_estrutura.entry(*id).or_default().push(a);
            }
            self.apontar(*id, a, &montao, &mut u);
        }
        for (id, acessos) in &por_estrutura {
            let Some(desde) = self.desde(acessos) else {
                continue;
            };
            self.passadas(vm, *id, desde, numeracao, &montao, &mut u);
        }
        self.textos(vm, &leituras, funcao, &lacos, &mut u);
        if !de_objetos.is_empty() {
            if let Some(desde) = self.desde(&de_objetos) {
                for (id, c) in &r.montao {
                    if matches!(**c, Caixa::Objeto { .. })
                        && numeracao
                            .lugar(*id)
                            .is_some_and(|o| self.usos.objeto_desde(o, desde))
                    {
                        u.objetos.passadas.push(*id);
                        // os vizinhos do nó já percorridos
                        if let Caixa::Objeto { campos, .. } = &**c {
                            for (_, v) in campos {
                                if let Visto::Ref(x) = v {
                                    self.casas_passadas(*x, desde, numeracao, &montao, &mut u);
                                }
                            }
                        }
                    }
                }
            }
        }
        self.nomear(vm, r, funcao, &lacos, numeracao, &montao, &mut u);
        if r.saindo.variaveis.is_empty() {
            self.da_cena(vm, r, numeracao, &montao, &mut u);
        } else {
            // a cena mostra o que a linha que acabou de rodar ainda via
            let mut com = r.clone();
            com.com_saindo();
            let montao = com.montao.iter().map(|(id, c)| (*id, &**c)).collect();
            self.da_cena(vm, &com, numeracao, &montao, &mut u);
        }
        u
    }

    /// As variáveis que servem de chave e os `para cada` abertos.
    #[allow(clippy::too_many_arguments)]
    fn nomear(
        &self,
        vm: &Vm,
        r: &Retrato,
        funcao: usize,
        lacos: &[usize],
        numeracao: &Numeracao,
        montao: &HashMap<u64, &Caixa>,
        u: &mut UsosVistos,
    ) {
        let lembradas = self.quadros.last().map(|q| &q.nomeadas);
        let valor = |nome: &str| -> Option<Visto> {
            variavel(r, nome).cloned().or_else(|| {
                let v = lembradas?.get(nome)?;
                Some(vm.visto_sem_seguir(v, numeracao))
            })
        };
        let id_de = |c: &Caminho| match c.seguir(r, montao) {
            Some(Visto::Ref(id)) => Some(*id),
            _ => None,
        };
        for c in self
            .leituras
            .chaveadas
            .iter()
            .filter(|c| c.funcao == funcao)
        {
            let Some(valor) = valor(&c.nome) else {
                continue;
            };
            let x = Nomeada {
                estrutura: c.base.as_ref().and_then(id_de),
                nome: Txt::from(c.nome.as_str()),
                valor,
            };
            if !u.nomeadas.contains(&x) {
                u.nomeadas.push(x);
            }
        }
        for v in &self.leituras.voltas {
            if !lacos.contains(&v.laco) {
                continue;
            }
            let nomes: Vec<(Option<usize>, Txt, Visto)> = v
                .nomes
                .iter()
                .filter_map(|(k, n)| Some((*k, Txt::from(n.as_str()), valor(n)?)))
                .collect();
            if nomes.is_empty() {
                continue;
            }
            let chave = v
                .chave
                .as_ref()
                .and_then(|e| match &sem_desembrulhar(e).tipo {
                    ExprK::Nome(n) => valor(n),
                    ExprK::Texto(t) => {
                        Some(vm.visto_sem_seguir(&Valor::Texto((**t).into()), numeracao))
                    }
                    ExprK::Inteiro(n) => Some(vm.visto_sem_seguir(&Valor::Inteiro(*n), numeracao)),
                    _ => None,
                });
            // `d[a + b]`: sem saber a chave, não há o que dizer
            if v.chave.is_some() && chave.is_none() {
                continue;
            }
            u.voltas.push(Volta {
                sobre: v.base.as_ref().and_then(id_de),
                chave,
                nomes,
            });
        }
    }

    /// As casas, chaves e objetos usados desde o passo anterior do aluno.
    fn do_passo(
        &self,
        vm: &Vm,
        numeracao: &Numeracao,
        montao: &HashMap<u64, &Caixa>,
        u: &mut UsosVistos,
    ) {
        let (usos, demais) = self.usos.do_passo();
        u.demais = demais;
        let mut casas: HashMap<u64, BTreeMap<usize, bool>> = HashMap::new();
        let mut objetos: BTreeMap<u64, bool> = BTreeMap::new();
        for x in &usos {
            match x {
                Uso::Casa {
                    vetor,
                    casa,
                    escrita,
                } => {
                    let Some(id) = numeracao.numero(*vetor) else {
                        continue;
                    };
                    let cabe =
                        matches!(montao.get(&id), Some(Caixa::Vetor(xs)) if *casa < xs.len());
                    if cabe {
                        if !escrita {
                            let s = u.sequencias.entry(id).or_default();
                            if !s.contains(casa) && s.len() < MAXIMO_DA_SEQUENCIA {
                                s.push(*casa);
                            }
                        }
                        *casas.entry(id).or_default().entry(*casa).or_default() |= escrita;
                    }
                }
                // os textos têm o próprio caminho (veja `textos`)
                Uso::Letra { .. } => {}
                Uso::Chave {
                    dicionario,
                    chave,
                    escrita,
                } => {
                    let Some(id) = numeracao.numero(*dicionario) else {
                        continue;
                    };
                    let k = vm.visto_sem_seguir(chave, numeracao);
                    let m: &mut Marcas<Visto> = u.chaves.entry(id).or_default();
                    m.lidas.retain(|y| *y != k || !escrita);
                    let lista = if *escrita {
                        &mut m.escritas
                    } else {
                        &mut m.lidas
                    };
                    if !lista.contains(&k) {
                        lista.push(k);
                    }
                }
                Uso::Campo {
                    objeto,
                    campo,
                    escrita,
                } => {
                    if let Some(id) = numeracao.do_objeto(*objeto) {
                        let campos = u.campos.entry(id).or_default();
                        match campos.iter_mut().find(|(c, _)| c == campo) {
                            Some((_, e)) => *e |= escrita,
                            None => campos.push((campo.clone(), *escrita)),
                        }
                        *objetos.entry(id).or_default() |= escrita;
                    }
                }
            }
        }
        u.sequencias.retain(|_, s| s.len() > 1);
        for (id, m) in casas {
            let marcas = u.casas.entry(id).or_default();
            for (casa, escrita) in m {
                if escrita {
                    marcas.escritas.push(casa);
                } else {
                    marcas.lidas.push(casa);
                }
            }
        }
        for (id, escrita) in objetos {
            if escrita {
                u.objetos.escritas.push(id);
            } else {
                u.objetos.lidas.push(id);
            }
        }
        u.comparou = self
            .executou
            .is_some_and(|s| self.leituras.compara.contains(&(s.inicio, s.fim)))
            && !usos.is_empty();
    }

    /// Os textos que a função percorre letra por letra (`t[i]`, `para letra
    /// em t`), estejam os laços deles rodando ou não: as letras ficam na tela
    /// enquanto a função dura.
    fn textos(
        &self,
        vm: &Vm,
        leituras: &Leituras,
        funcao: usize,
        lacos: &[usize],
        u: &mut UsosVistos,
    ) {
        let mut por_nome: Vec<(String, Txt, Vec<&Acesso>)> = Vec::new();
        for a in leituras.acessos.iter().filter(|a| a.funcao == funcao) {
            if matches!(a.tipo, Tipo::Campo | Tipo::Fatia | Tipo::Metodo { .. }) {
                continue;
            }
            let Some(gandr_vm::Valor::Texto(t)) = a.base.valor(vm) else {
                continue;
            };
            let nome = a.base.nome();
            match por_nome.iter_mut().find(|(n, ..)| *n == nome) {
                Some((.., xs)) => xs.push(a),
                None => por_nome.push((nome, t, vec![a])),
            }
        }
        let (usos, _) = self.usos.do_passo();
        for (nome, t, acessos) in por_nome {
            let letras: Vec<String> = gandr_diagnosticos::grafemas::grafemas(&t)
                .into_iter()
                .map(str::to_string)
                .collect();
            let mut lidas: Vec<usize> = usos
                .iter()
                .filter_map(|x| match x {
                    Uso::Letra { texto, casa } if *texto == Txt::endereco(&t) => Some(*casa),
                    _ => None,
                })
                .filter(|k| *k < letras.len())
                .collect();
            lidas.sort_unstable();
            lidas.dedup();
            let daqui: Vec<&Acesso> = acessos
                .into_iter()
                .filter(|a| a.lacos.first() == lacos.first())
                .collect();
            let mut passadas = self
                .desde(&daqui)
                .map(|desde| self.usos.letras_desde(&t, desde))
                .unwrap_or_default();
            passadas.truncate(MAXIMO_PASSADAS);
            let mut apontados: Vec<(Txt, i64)> = Vec::new();
            for a in &daqui {
                let Tipo::Indice(indices) = &a.tipo else {
                    continue;
                };
                let nome = indices.first().and_then(Option::as_ref);
                let valor = |n: &String| self.quadros.last()?.indices.get(n).copied();
                if let Some((n, v)) = nome.and_then(|n| Some((n, valor(n)?))) {
                    if !apontados.iter().any(|(x, _)| **x == **n) {
                        apontados.push((Txt::from(n.as_str()), v));
                    }
                }
            }
            u.textos.push(TextoVisto {
                nome,
                letras,
                marcas: Marcas {
                    lidas,
                    escritas: Vec::new(),
                    passadas,
                },
                apontados,
            });
        }
    }

    /// As variáveis dos índices do acesso, com o valor de agora.
    fn apontar(&self, id: u64, a: &Acesso, montao: &HashMap<u64, &Caixa>, u: &mut UsosVistos) {
        let Tipo::Indice(indices) = &a.tipo else {
            return;
        };
        let Some(Caixa::Vetor(itens)) = montao.get(&id) else {
            return;
        };
        for (eixo, nome) in indices.iter().enumerate().take(2) {
            if eixo == 1 {
                let linhas = |v: &Visto| match v {
                    Visto::Ref(x) => matches!(montao.get(x), Some(Caixa::Vetor(_))),
                    _ => false,
                };
                if !itens.first().is_some_and(linhas) {
                    return;
                }
            }
            let Some(nome) = nome else { continue };
            let limites = self
                .leituras
                .limites
                .get(&(a.funcao, nome.clone()))
                .into_iter()
                .flatten();
            for n in std::iter::once(nome).chain(limites) {
                let Some(valor) = self
                    .quadros
                    .last()
                    .and_then(|q| q.indices.get(n.as_str()))
                    .copied()
                else {
                    continue;
                };
                let x = Apontado {
                    estrutura: id,
                    eixo: eixo as u8,
                    nome: Txt::from(n.as_str()),
                    valor,
                };
                if !u.apontados.contains(&x) {
                    u.apontados.push(x);
                }
            }
        }
    }

    /// As casas do vetor `id` usadas desde a vez `desde`.
    fn casas_passadas(
        &self,
        id: u64,
        desde: u32,
        numeracao: &Numeracao,
        montao: &HashMap<u64, &Caixa>,
        u: &mut UsosVistos,
    ) {
        if !matches!(montao.get(&id), Some(Caixa::Vetor(_))) {
            return;
        }
        let Some(e) = numeracao.lugar(id) else { return };
        let mut casas = self.usos.casas_desde(e as usize, desde);
        casas.truncate(MAXIMO_PASSADAS);
        if !casas.is_empty() {
            u.casas.entry(id).or_default().passadas = casas;
        }
    }

    /// As casas da estrutura `id` já usadas desde a vez `desde` (numa matriz,
    /// as casas de cada linha).
    fn passadas(
        &self,
        vm: &Vm,
        id: u64,
        desde: u32,
        numeracao: &Numeracao,
        montao: &HashMap<u64, &Caixa>,
        u: &mut UsosVistos,
    ) {
        let endereco = |id: u64| numeracao.lugar(id).map(|e| e as usize);
        match montao.get(&id) {
            Some(Caixa::Vetor(itens)) => {
                let mut ids = vec![id];
                for x in itens {
                    if let Visto::Ref(i) = x {
                        if matches!(montao.get(i), Some(Caixa::Vetor(_))) {
                            ids.push(*i);
                        }
                    }
                }
                let mut sobra = MAXIMO_PASSADAS;
                for i in ids {
                    let Some(e) = endereco(i) else { continue };
                    let mut casas = self.usos.casas_desde(e, desde);
                    if casas.len() > sobra {
                        u.demais = true;
                        casas.truncate(sobra);
                    }
                    sobra -= casas.len();
                    if !casas.is_empty() {
                        u.casas.entry(i).or_default().passadas = casas;
                    }
                }
            }
            Some(c @ (Caixa::Dicionario(_) | Caixa::Conjunto(_))) => {
                // o que cada chave guarda: os vizinhos de um vértice
                if let Caixa::Dicionario(pares) = c {
                    for (_, v) in pares {
                        if let Visto::Ref(x) = v {
                            self.casas_passadas(*x, desde, numeracao, montao, u);
                        }
                    }
                }
                let Some(e) = endereco(id) else { return };
                let mut chaves: Vec<Visto> = Vec::new();
                for k in self.usos.chaves_desde(e, desde) {
                    let k = vm.visto_sem_seguir(&k, numeracao);
                    if !chaves.contains(&k) {
                        chaves.push(k);
                    }
                }
                if !chaves.is_empty() {
                    u.chaves.entry(id).or_default().passadas = chaves;
                }
            }
            _ => {}
        }
    }
}
