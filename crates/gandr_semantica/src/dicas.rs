//! Dicas pedagógicas (códigos `D0xxx`).
//!
//! Rodam depois da verificação, só em programas sem erros, e nunca impedem a
//! execução. Cada dica procura um padrão que costuma indicar um engano de quem
//! está aprendendo; na dúvida, a dica fica quieta (um programa correto não
//! deve receber dica falsa). O professor liga ou desliga cada código com
//! `#dicas desligar D0003` ou `#dicas ligar D0009` no topo do arquivo.

use crate::tipos::Tipo;
use crate::verificador::{Analise, Ref};
use gandr_diagnosticos::{Diagnostico, Span};
use gandr_sintaxe::ast::*;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub(crate) mod fluxo;
pub(crate) mod pura;

/// Dicas que só aparecem quando ligadas com `#dicas ligar CÓDIGO`.
pub const DESLIGADAS_POR_PADRAO: &[&str] = &["D0009"];

/// O diagnóstico `codigo` aparece com a configuração `#dicas` do programa?
pub fn ativa(config: &ConfigDicas, codigo: &str) -> bool {
    config.ativa(codigo, !DESLIGADAS_POR_PADRAO.contains(&codigo))
}

/// Procura as dicas no programa já verificado.
pub fn procurar(programa: &Programa, a: &Analise) -> Vec<Diagnostico> {
    let mut d = Dicas {
        a,
        saida: Vec::new(),
        campos: HashMap::new(),
        classe: None,
        so_devolvem: pura::so_devolvem(programa, a),
        inteiras: HashSet::new(),
        variaveis: HashSet::new(),
        usa_bits: false,
        mede: false,
        decorada: false,
    };
    d.programa(programa);
    d.saida
}

struct Dicas<'a> {
    a: &'a Analise,
    saida: Vec<Diagnostico>,
    /// Classe mãe e campos de cada classe do programa.
    campos: HashMap<String, (Option<String>, HashSet<String>)>,
    /// Classe cujos métodos estão sendo lidos.
    classe: Option<String>,
    /// Funções do topo sem efeito, que só devolvem um valor.
    so_devolvem: HashSet<u32>,
    /// Variáveis declaradas com `: inteiro`: ali a divisão inteira é de propósito.
    inteiras: HashSet<String>,
    /// Todas as variáveis criadas com `var` e os parâmetros das funções.
    variaveis: HashSet<String>,
    /// O programa usa outro operador de bits, então o `^` é de propósito.
    usa_bits: bool,
    /// O programa mede o custo de chamadas (`medir`, `contar operações`): lá o
    /// resultado não interessa.
    mede: bool,
    /// Lendo uma função com decorador (`@teste`) ou um `tente`, que chamam só
    /// para ver se dá erro.
    decorada: bool,
}

// ----- percursos ---------------------------------------------------------------------

/// Expressões filhas diretas.
fn filhas(e: &Expr) -> Vec<&Expr> {
    match &e.tipo {
        ExprK::Interpolacao(partes) => partes
            .iter()
            .filter_map(|p| match p {
                ParteInterp::Expr { expr, .. } => Some(expr),
                ParteInterp::Texto(_) => None,
            })
            .collect(),
        ExprK::Vetor(v) | ExprK::Tupla(v) | ExprK::Conjunto(v) => v.iter().collect(),
        ExprK::Dicionario(pares) => pares.iter().flat_map(|(a, b)| [a, b]).collect(),
        ExprK::Unaria(_, x)
        | ExprK::CampoTupla(x, _)
        | ExprK::Desembrulhar(x)
        | ExprK::TipoDe(x) => vec![x],
        ExprK::Membro { objeto, .. } => vec![objeto],
        ExprK::Eh { valor, .. } => vec![valor],
        ExprK::Binaria(_, x, y)
        | ExprK::Logica(_, x, y)
        | ExprK::Coalescencia(x, y)
        | ExprK::Indice(x, y) => vec![x, y],
        ExprK::Intervalo {
            inicio, fim, passo, ..
        } => {
            let mut v = vec![&**inicio, &**fim];
            v.extend(passo.as_deref());
            v
        }
        ExprK::Laco { senao, .. } => senao.iter().map(|s| &**s).collect(),
        ExprK::Compreensao(c) => {
            let mut v = vec![&c.elemento];
            v.extend(c.valor.as_ref());
            for cl in &c.clausulas {
                match cl {
                    Clausula::Para { iteravel, .. } => v.push(iteravel),
                    Clausula::Se(e) => v.push(e),
                }
            }
            v
        }
        ExprK::Fatia {
            objeto,
            inicio,
            fim,
            passo,
        } => {
            let mut v = vec![&**objeto];
            v.extend([inicio, fim, passo].into_iter().flatten().map(|b| &**b));
            v
        }
        ExprK::Comparacao(x, resto) => {
            let mut v = vec![&**x];
            v.extend(resto.iter().map(|(_, e, _)| e));
            v
        }
        ExprK::Ternario(c, x, y) => vec![c, x, y],
        ExprK::Chamada { funcao, args } => {
            let mut v = vec![&**funcao];
            v.extend(args.iter().map(|a| &a.valor));
            v
        }
        ExprK::Novo { args, .. } => args.iter().map(|a| &a.valor).collect(),
        ExprK::Seguro { objeto, corpo } => vec![objeto, corpo],
        _ => Vec::new(),
    }
}

/// Partes de uma instrução: expressões e blocos diretos (sem entrar em funções e classes).
fn bl(b: &Bloco) -> &[Instr] {
    &b.instrucoes
}

fn partes(i: &Instr) -> (Vec<&Expr>, Vec<&[Instr]>) {
    let b = bl;
    match &i.tipo {
        InstrK::Var { valor, .. } => (valor.iter().collect(), vec![]),
        InstrK::Expr(e) | InstrK::Falhar(e) => (vec![e], vec![]),
        InstrK::Atribuicao { alvo, valor, .. } => (vec![valor, alvo], vec![]),
        InstrK::Incremento { alvo, .. } => (vec![alvo], vec![]),
        InstrK::Se { cond, entao, senao } => {
            let mut bs = vec![b(entao)];
            if let Some(s) = senao {
                bs.push(std::slice::from_ref(&**s));
            }
            (vec![cond], bs)
        }
        InstrK::SeVar {
            padrao,
            valor,
            entao,
            senao,
        } => {
            let mut es = vec![valor];
            padrao.expressoes(&mut es);
            let mut bs = vec![b(entao)];
            if let Some(s) = senao {
                bs.push(std::slice::from_ref(&**s));
            }
            (es, bs)
        }
        InstrK::EnquantoVar {
            padrao,
            valor,
            corpo,
            ..
        } => {
            let mut es = vec![valor];
            padrao.expressoes(&mut es);
            (es, vec![b(corpo)])
        }
        InstrK::Enquanto { cond, corpo, .. }
        | InstrK::Fazer { corpo, cond, .. }
        | InstrK::Repita { corpo, cond, .. } => (vec![cond], vec![b(corpo)]),
        InstrK::ParaNumerico {
            inicio,
            fim,
            passo,
            corpo,
            ..
        } => {
            let mut es = vec![inicio, fim];
            es.extend(passo.iter());
            (es, vec![b(corpo)])
        }
        InstrK::ParaCada {
            iteravel, corpo, ..
        } => (vec![iteravel], vec![b(corpo)]),
        InstrK::ParaC {
            inicio,
            cond,
            passo,
            corpo,
            ..
        } => {
            let mut bs = Vec::new();
            if let Some(x) = inicio {
                bs.push(std::slice::from_ref(&**x));
            }
            bs.push(b(corpo));
            if let Some(x) = passo {
                bs.push(std::slice::from_ref(&**x));
            }
            (cond.iter().collect(), bs)
        }
        InstrK::Escolha {
            valor,
            casos,
            padrao,
        } => {
            let mut es = vec![valor];
            for c in casos {
                for p in &c.padroes {
                    match p {
                        PadraoCaso::Valor(e) => es.push(e),
                        PadraoCaso::Intervalo { inicio, fim, .. } => {
                            es.push(inicio);
                            es.push(fim);
                        }
                        PadraoCaso::Variante { .. } => {}
                        PadraoCaso::Completo(p) => p.expressoes(&mut es),
                    }
                }
                es.extend(c.guarda.iter());
            }
            let mut bs: Vec<&[Instr]> = casos.iter().map(|c| b(&c.corpo)).collect();
            bs.extend(padrao.iter().map(b));
            (es, bs)
        }
        InstrK::Retorna(e) => (e.iter().collect(), vec![]),
        InstrK::Produzir(e) => (vec![e], vec![]),
        InstrK::SustarValor { valor, .. } => (vec![valor], vec![]),
        InstrK::Assercao { cond, mensagem } => {
            let mut es = vec![cond];
            es.extend(mensagem.iter());
            (es, vec![])
        }
        InstrK::Bloco(x) => (vec![], vec![b(x)]),
        InstrK::Tente {
            corpo,
            pegues,
            senao,
            finalmente,
        } => {
            let mut bs = vec![b(corpo)];
            bs.extend(pegues.iter().map(|p| b(&p.corpo)));
            bs.extend(senao.iter().map(b));
            bs.extend(finalmente.iter().map(b));
            (
                pegues.iter().filter_map(|p| p.filtro.as_ref()).collect(),
                bs,
            )
        }
        InstrK::Tendo { valor, corpo, .. } => (vec![valor], vec![b(corpo)]),
        InstrK::Exportar(x) => (vec![], vec![std::slice::from_ref(&**x)]),
        _ => (vec![], vec![]),
    }
}

/// Visita cada expressão (pré-ordem). Com `funcoes`, entra nas funções anônimas.
fn cada_expr(e: &Expr, funcoes: bool, f: &mut dyn FnMut(&Expr)) {
    f(e);
    if let ExprK::Lambda(func) = &e.tipo {
        if funcoes {
            corpo_funcao(func, f);
        }
        return;
    }
    for x in filhas(e) {
        cada_expr(x, funcoes, f);
    }
}

fn corpo_funcao(func: &Funcao, f: &mut dyn FnMut(&Expr)) {
    for p in &func.params {
        if let Some(e) = &p.padrao {
            cada_expr(e, true, f);
        }
    }
    match &func.corpo {
        CorpoFuncao::Bloco(b) => {
            for i in &b.instrucoes {
                cada_expr_instr(i, true, f);
            }
        }
        CorpoFuncao::Expr(e) => cada_expr(e, true, f),
    }
}

/// Visita cada expressão da instrução e das instruções dentro dela.
fn cada_expr_instr(i: &Instr, funcoes: bool, f: &mut dyn FnMut(&Expr)) {
    match &i.tipo {
        InstrK::Funcao(func) => {
            if funcoes {
                corpo_funcao(func, f);
            }
            return;
        }
        InstrK::Classe(c) => {
            if funcoes {
                for m in &c.membros {
                    match &m.k {
                        MembroK::Campo { valor, .. } => {
                            if let Some(e) = valor {
                                cada_expr(e, true, f);
                            }
                        }
                        MembroK::Metodo { funcao, .. } => corpo_funcao(funcao, f),
                    }
                }
            }
            return;
        }
        _ => {}
    }
    let (es, bs) = partes(i);
    for e in es {
        cada_expr(e, funcoes, f);
    }
    for b in bs {
        for x in b {
            cada_expr_instr(x, funcoes, f);
        }
    }
}

/// Visita cada instrução (pré-ordem), sem entrar em funções nem classes.
fn cada_instr(b: &[Instr], f: &mut dyn FnMut(&Instr)) {
    for i in b {
        f(i);
        for sub in partes(i).1 {
            cada_instr(sub, f);
        }
    }
}

/// Verdadeiro quando o corpo da função (um bloco) não tem nenhum `retorna`
/// com valor. Laços usados como valor ficam de fora da busca, então, por
/// cautela, a presença de um deles também dá falso.
pub(crate) fn sem_retorno_com_valor(f: &Funcao) -> bool {
    let CorpoFuncao::Bloco(b) = &f.corpo else {
        return false;
    };
    let mut com_valor = false;
    cada_instr(&b.instrucoes, &mut |i| {
        if let InstrK::Retorna(Some(_)) = &i.tipo {
            com_valor = true;
        }
    });
    !com_valor
        && !algum_expr(&b.instrucoes, false, |e| {
            matches!(e.tipo, ExprK::Laco { .. })
        })
}

/// O corpo da função (sem contar as funções de dentro) tem `produzir`: a
/// função é um gerador.
pub fn tem_produzir(f: &Funcao) -> bool {
    let CorpoFuncao::Bloco(b) = &f.corpo else {
        return false;
    };
    let mut achou = false;
    cada_instr(&b.instrucoes, &mut |i| {
        achou |= matches!(i.tipo, InstrK::Produzir(_))
    });
    achou
}

fn algum_expr(b: &[Instr], funcoes: bool, mut p: impl FnMut(&Expr) -> bool) -> bool {
    let mut achou = false;
    for i in b {
        cada_expr_instr(i, funcoes, &mut |e| achou |= p(e));
    }
    achou
}

/// Nome-base de um alvo de atribuição: `v[i].x` dá `v`.
fn base(e: &Expr) -> Option<&str> {
    match &e.tipo {
        ExprK::Nome(n) => Some(n),
        ExprK::Indice(x, _) | ExprK::Membro { objeto: x, .. } | ExprK::CampoTupla(x, _) => base(x),
        _ => None,
    }
}

/// Nomes atribuídos (ou declarados) nas instruções, inclusive dentro de funções internas.
fn atribuidos(b: &[Instr]) -> HashSet<String> {
    let mut s = HashSet::new();
    fn visita(b: &[Instr], s: &mut HashSet<String>) {
        for i in b {
            match &i.tipo {
                InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } => {
                    alvos_expr(alvo, s);
                }
                InstrK::Var { alvo, .. } => nomes_alvo(alvo, s),
                InstrK::ParaNumerico { var, .. } => {
                    s.insert(var.nome.clone());
                }
                InstrK::ParaCada { alvo, .. } => nomes_alvo(alvo, s),
                InstrK::Funcao(f) => {
                    if let CorpoFuncao::Bloco(c) = &f.corpo {
                        visita(&c.instrucoes, s);
                    }
                }
                _ => {}
            }
            for sub in partes(i).1 {
                visita(sub, s);
            }
            // Funções anônimas dentro de expressões.
            let (es, _) = partes(i);
            for e in es {
                visita_lambdas(e, s);
            }
        }
    }
    // Uma vez só em cada função: entrar aqui e em `visita` ao mesmo tempo
    // dobraria o trabalho a cada função dentro de função.
    fn visita_lambdas(e: &Expr, s: &mut HashSet<String>) {
        cada_expr(e, false, &mut |x| {
            if let ExprK::Lambda(f) = &x.tipo {
                match &f.corpo {
                    CorpoFuncao::Bloco(c) => visita(&c.instrucoes, s),
                    CorpoFuncao::Expr(c) => visita_lambdas(c, s),
                }
            }
        });
    }
    fn alvos_expr(e: &Expr, s: &mut HashSet<String>) {
        match &e.tipo {
            ExprK::Tupla(v) => v.iter().for_each(|x| alvos_expr(x, s)),
            _ => {
                if let Some(n) = base(e) {
                    s.insert(n.to_string());
                }
            }
        }
    }
    fn nomes_alvo(a: &Alvo, s: &mut HashSet<String>) {
        match a {
            Alvo::Nome(d) => {
                s.insert(d.nome.clone());
            }
            Alvo::Tupla(..) | Alvo::Vetor { .. } | Alvo::Registro(..) => {
                for d in a.nomes() {
                    s.insert(d.nome.clone());
                }
            }
        }
    }
    visita(b, &mut s);
    s
}

/// O bloco tem alguma saída do laço que o contém (`sustar`, `retorna`, `falhar`)?
/// `sustar` sem rótulo dentro de um laço interno não conta.
fn tem_saida(b: &[Instr], em_laco_interno: bool) -> bool {
    b.iter().any(|i| match &i.tipo {
        InstrK::Sustar(r) | InstrK::SustarValor { rotulo: r, .. } => {
            r.is_some() || !em_laco_interno
        }
        InstrK::Retorna(_) | InstrK::Falhar(_) => true,
        InstrK::Enquanto { .. }
        | InstrK::Fazer { .. }
        | InstrK::Repita { .. }
        | InstrK::ParaNumerico { .. }
        | InstrK::ParaCada { .. }
        | InstrK::ParaC { .. } => partes(i).1.iter().any(|s| tem_saida(s, true)),
        _ => partes(i).1.iter().any(|s| tem_saida(s, em_laco_interno)),
    }) || algum_expr(b, false, |e| match &e.tipo {
        // `sistema.sair()` e afins também terminam o laço.
        ExprK::Chamada { funcao, .. } => matches!(
            &funcao.tipo,
            ExprK::Membro { objeto, nome, .. }
                if nome == "sair" && matches!(&objeto.tipo, ExprK::Nome(n) if n == "sistema")
        ),
        _ => false,
    })
}

fn corpo(f: &Funcao) -> &[Instr] {
    match &f.corpo {
        CorpoFuncao::Bloco(b) => &b.instrucoes,
        CorpoFuncao::Expr(_) => &[],
    }
}

// ----- as dicas ----------------------------------------------------------------------

impl Dicas<'_> {
    fn dica(&mut self, d: Diagnostico) {
        self.saida.push(d);
    }

    fn programa(&mut self, p: &Programa) {
        let classes: Vec<&Classe> = todas_classes(&p.instrucoes);
        let mut filhas: HashSet<String> = HashSet::new();
        for c in &classes {
            let pai = match &c.pai {
                Some(TipoAst::Nome { nome, .. }) => Some(nome.clone()),
                _ => None,
            };
            let campos = c.membros.iter().filter_map(|m| match &m.k {
                MembroK::Campo { decl, .. } if !m.estatico => Some(decl.nome.clone()),
                _ => None,
            });
            self.campos
                .insert(c.nome.nome.clone(), (pai, campos.collect()));
            for t in c.pai.iter().chain(&c.mesclas).chain(&c.interfaces) {
                if let TipoAst::Nome { nome, .. } = t {
                    filhas.insert(nome.clone());
                }
            }
        }
        // Nomes acessados com `objeto.nome` fora de `isto` (em qualquer lugar do programa).
        let mut acessos_externos: HashSet<String> = HashSet::new();
        for i in &p.instrucoes {
            cada_expr_instr(i, true, &mut |e| {
                if let ExprK::Membro { objeto, nome, .. } = &e.tipo {
                    if !matches!(&objeto.tipo, ExprK::Nome(n) if n == "isto") {
                        acessos_externos.insert(nome.clone());
                    }
                }
            });
        }
        let exportadas: HashSet<&str> = p
            .instrucoes
            .iter()
            .filter_map(|i| match &i.tipo {
                InstrK::Exportar(x) => match &x.tipo {
                    InstrK::Classe(c) => Some(c.nome.nome.as_str()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        for c in &classes {
            self.classe(
                c,
                filhas.contains(&c.nome.nome),
                &acessos_externos,
                &exportadas,
            );
        }
        self.juntar_intencoes(p);
        self.bloco(&p.instrucoes, None);
        self.leitura_antes(&p.instrucoes, &[]);
        for i in &p.instrucoes {
            // `exportar` guarda a declaração dentro dele
            let i = match &i.tipo {
                InstrK::Exportar(x) => x,
                _ => i,
            };
            cada_expr_instr(i, true, &mut |e| {
                self.divisao_cortada(e);
                self.potencia_com_chapeu(e);
                self.escreva_como_printf(e);
            });
        }
    }

    /// Dicas que olham uma sequência de instruções e o que há dentro dela.
    /// `funcao` é a função (com o nome) cujo corpo é este bloco, se houver.
    fn bloco(&mut self, b: &[Instr], funcao: Option<&Funcao>) {
        self.trocas(b);
        if let Some(f) = funcao {
            self.recursao(f);
        }
        for i in b {
            match &i.tipo {
                InstrK::Funcao(f) => {
                    let antes = std::mem::replace(&mut self.decorada, !f.decoradores.is_empty());
                    self.bloco(corpo(f), Some(f));
                    self.decorada = antes;
                    self.leitura_antes(corpo(f), &f.params);
                    continue;
                }
                InstrK::Classe(c) => {
                    let de_fora = self.classe.replace(c.nome.nome.clone());
                    for m in &c.membros {
                        if let MembroK::Metodo { funcao, .. } = &m.k {
                            self.bloco(corpo(funcao), Some(funcao));
                            self.leitura_antes(corpo(funcao), &funcao.params);
                        }
                    }
                    self.classe = de_fora;
                    continue;
                }
                InstrK::Exportar(x) => {
                    self.bloco(std::slice::from_ref(&**x), None);
                    continue;
                }
                InstrK::Var {
                    alvo,
                    anotacao,
                    valor,
                    ..
                } => {
                    self.uma_letra(alvo);
                    if let (Alvo::Nome(d), None, Some(v)) = (alvo, anotacao, valor) {
                        self.media_inteira(&d.nome, v);
                    }
                }
                InstrK::Atribuicao {
                    alvo,
                    op: None,
                    valor,
                    ..
                } => {
                    self.em_si_mesma(i, alvo, valor);
                    if let ExprK::Nome(n) = &alvo.tipo {
                        self.media_inteira(n, valor);
                    }
                }
                InstrK::Retorna(Some(v)) => {
                    if let Some(f) = funcao.filter(|f| f.retorno.is_none()) {
                        if let Some(d) = &f.nome {
                            self.media_inteira(&d.nome, v);
                        }
                    }
                }
                InstrK::Expr(e) => self.sem_efeito(i, e),
                InstrK::Enquanto { cond, corpo, .. } => self.laco(i, cond, &corpo.instrucoes, true),
                InstrK::Repita { cond, corpo, .. } => self.laco(i, cond, &corpo.instrucoes, false),
                InstrK::Fazer { cond, corpo, .. } => {
                    // `fazer { } enquanto falso` roda uma vez: é um idioma, não um engano.
                    if !matches!(cond.tipo, ExprK::Logico(false)) {
                        self.laco(i, cond, &corpo.instrucoes, true)
                    }
                }
                InstrK::Escolha {
                    valor,
                    casos,
                    padrao: None,
                } if !casos.is_empty() => self.escolha(valor, casos),
                _ => {}
            }
            let (es, bs) = partes(i);
            // no `tente`, a chamada pode estar ali só para falhar
            let antes = self.decorada;
            self.decorada |= matches!(i.tipo, InstrK::Tente { .. });
            for sub in bs {
                self.bloco(sub, None);
            }
            self.decorada = antes;
            for e in es {
                self.lambdas(e);
            }
        }
    }

    fn lambdas(&mut self, e: &Expr) {
        let mut fs = Vec::new();
        cada_expr(e, false, &mut |x| {
            if let ExprK::Lambda(f) = &x.tipo {
                fs.push(f.clone());
            }
        });
        for f in fs {
            match &f.corpo {
                CorpoFuncao::Bloco(b) => {
                    self.bloco(&b.instrucoes, None);
                    self.leitura_antes(&b.instrucoes, &f.params);
                }
                CorpoFuncao::Expr(x) => self.lambdas(x),
            }
        }
    }

    // D0002: leitura de uma variável declarada sem valor antes de qualquer atribuição.
    fn leitura_antes(&mut self, b: &[Instr], _params: &[Param]) {
        // Variáveis declaradas sem valor e ainda não atribuídas, pela chave de identidade.
        let mut pendentes: HashMap<Chave, (String, Span)> = HashMap::new();
        let mut avisadas: HashSet<Chave> = HashSet::new();
        // Funções internas (declaradas antes ou depois) podem dar valor a qualquer
        // hora: nomes que elas mencionam ficam de fora.
        let excluir = nomes_em_funcoes_internas(b);
        self.leitura_seq(b, &mut pendentes, &mut avisadas, &excluir);
    }

    fn chave_decl(&self, d: &Decl) -> Chave {
        match self.a.globais_decl.get(&d.id) {
            Some(g) => Chave::Global(*g),
            None => Chave::Local(d.id),
        }
    }

    fn chave_nome(&self, e: &Expr) -> Option<Chave> {
        match self.a.refs.get(&e.id)? {
            Ref::Local(id) => Some(Chave::Local(*id)),
            Ref::Global(g) => Some(Chave::Global(*g)),
            Ref::Nativa(_) => None,
        }
    }

    fn leitura_seq(
        &mut self,
        b: &[Instr],
        pend: &mut HashMap<Chave, (String, Span)>,
        avisadas: &mut HashSet<Chave>,
        excluir: &HashSet<String>,
    ) {
        for i in b {
            match &i.tipo {
                InstrK::Var {
                    alvo: Alvo::Nome(d),
                    anotacao: Some(TipoAst::Nome { nome, .. }),
                    valor: None,
                    ..
                } if PRIMITIVOS.contains(&nome.as_str()) && !excluir.contains(&d.nome) => {
                    let k = self.chave_decl(d);
                    pend.insert(k, (d.nome.clone(), d.span));
                    continue;
                }
                InstrK::Funcao(f) => {
                    // Funções internas podem ler ou escrever a variável a qualquer hora.
                    self.esquecer_mencionadas(corpo(f), pend);
                    continue;
                }
                InstrK::Classe(c) => {
                    for m in &c.membros {
                        if let MembroK::Metodo { funcao, .. } = &m.k {
                            self.esquecer_mencionadas(corpo(funcao), pend);
                        }
                    }
                    continue;
                }
                InstrK::Atribuicao {
                    alvo,
                    op: None,
                    valor,
                    ..
                } if matches!(alvo.tipo, ExprK::Nome(_)) => {
                    self.leituras_expr(valor, pend, avisadas);
                    if let Some(k) = self.chave_nome(alvo) {
                        pend.remove(&k);
                    }
                    continue;
                }
                _ => {}
            }
            let (es, bs) = partes(i);
            for e in es {
                self.leituras_expr(e, pend, avisadas);
            }
            for sub in bs {
                self.leitura_seq(sub, pend, avisadas, excluir);
            }
        }
    }

    fn esquecer_mencionadas(&self, b: &[Instr], pend: &mut HashMap<Chave, (String, Span)>) {
        let mut nomes = HashSet::new();
        for i in b {
            cada_expr_instr(i, true, &mut |e| {
                if let ExprK::Nome(n) = &e.tipo {
                    nomes.insert(n.clone());
                }
            });
        }
        nomes.extend(atribuidos(b));
        pend.retain(|_, (n, _)| !nomes.contains(n));
    }

    fn leituras_expr(
        &mut self,
        e: &Expr,
        pend: &mut HashMap<Chave, (String, Span)>,
        avisadas: &mut HashSet<Chave>,
    ) {
        let mut lidas: Vec<(Chave, Span)> = Vec::new();
        let mut internas: Vec<std::rc::Rc<Funcao>> = Vec::new();
        // O lado direito de `e`/`ou` pode nem ser avaliado (`se não lido ou x > maior`):
        // leituras ali não contam.
        fn visita<'e>(
            e: &'e Expr,
            nomes: &mut Vec<&'e Expr>,
            internas: &mut Vec<std::rc::Rc<Funcao>>,
        ) {
            match &e.tipo {
                ExprK::Nome(_) => nomes.push(e),
                ExprK::Lambda(f) => internas.push(f.clone()),
                ExprK::Logica(_, x, _) | ExprK::Coalescencia(x, _) => visita(x, nomes, internas),
                ExprK::Ternario(c, _, _) => visita(c, nomes, internas),
                _ => filhas(e)
                    .into_iter()
                    .for_each(|x| visita(x, nomes, internas)),
            }
        }
        let mut nomes = Vec::new();
        visita(e, &mut nomes, &mut internas);
        for x in nomes {
            if let Some(k) = self.chave_nome(x) {
                lidas.push((k, x.span));
            }
        }
        for f in internas {
            match &f.corpo {
                CorpoFuncao::Bloco(b) => self.esquecer_mencionadas(&b.instrucoes, pend),
                CorpoFuncao::Expr(x) => {
                    let mut nomes = HashSet::new();
                    cada_expr(x, true, &mut |y| {
                        if let ExprK::Nome(n) = &y.tipo {
                            nomes.insert(n.clone());
                        }
                    });
                    pend.retain(|_, (n, _)| !nomes.contains(n));
                }
            }
        }
        for (k, span) in lidas {
            if let Some((nome, decl)) = pend.remove(&k) {
                if avisadas.insert(k) {
                    let d = Diagnostico::dica(
                        "D0002",
                        format!("`{nome}` é lida antes de receber um valor"),
                    )
                    .em(span, "lida aqui")
                    .tambem(decl, "declarada sem valor")
                    .explicando(format!(
                        "`{nome}` começa com o valor padrão do tipo, mas o programa não diz qual valor espera; isso costuma esconder um esquecimento"
                    ))
                    .sugerindo(format!("dê um valor inicial na declaração: var {nome} = ..."));
                    self.dica(d);
                }
            }
        }
    }

    // W0115: `x = x`, quase sempre um campo com o mesmo nome do parâmetro.
    fn em_si_mesma(&mut self, i: &Instr, alvo: &Expr, valor: &Expr) {
        let (ExprK::Nome(n), ExprK::Nome(m)) = (&alvo.tipo, &valor.tipo) else {
            return;
        };
        if n != m {
            return;
        }
        let mut classe = self.classe.as_ref();
        let mut vistas = 0;
        let mut tem_campo = false;
        while let Some((pai, campos)) = classe.and_then(|c| self.campos.get(c)) {
            tem_campo |= campos.contains(n);
            vistas += 1;
            if tem_campo || vistas > self.campos.len() {
                break;
            }
            classe = pai.as_ref();
        }
        let d = Diagnostico::aviso("W0115", format!("`{n} = {n}` não muda nada"))
            .em(i.span, format!("os dois lados são a mesma variável `{n}`"));
        let d = if tem_campo {
            d.explicando(format!(
                "dentro do método, `{n}` sozinho é o parâmetro ou a variável local; o campo do objeto continua com o valor de antes"
            ))
            .sugerindo(format!("para guardar no campo, escreva `isto.{n} = {n}`"))
        } else {
            d.sugerindo("confira o nome de um dos lados, ou apague a linha")
        };
        self.dica(d);
    }

    /// A divisão entre inteiros, com resto possível, cujo resultado chega
    /// inteiro ao valor de `e`.
    fn divisao_inteira<'e>(&self, e: &'e Expr) -> Option<&'e Expr> {
        let inteiro = |x: &Expr| self.a.tipos.get(&x.id) == Some(&Tipo::Inteiro);
        match &e.tipo {
            ExprK::Binaria(OpBin::Div, x, y) if inteiro(x) && inteiro(y) => {
                match (&x.tipo, &y.tipo) {
                    (ExprK::Inteiro(a), ExprK::Inteiro(b)) if *b != 0 && a % b == 0 => None,
                    _ => Some(e),
                }
            }
            ExprK::Binaria(OpBin::Soma | OpBin::Sub | OpBin::Mul, x, y) => {
                self.divisao_inteira(x).or_else(|| self.divisao_inteira(y))
            }
            ExprK::Unaria(_, x) => self.divisao_inteira(x),
            ExprK::Ternario(_, x, y) => self.divisao_inteira(x).or_else(|| self.divisao_inteira(y)),
            _ => None,
        }
    }

    // W0116: a divisão inteira corta as casas de um valor que o programa quer real.
    fn divisao_cortada(&mut self, e: &Expr) {
        let real = |x: &Expr| self.a.tipos.get(&x.id) == Some(&Tipo::Real);
        let inteiro = |x: &Expr| self.a.tipos.get(&x.id) == Some(&Tipo::Inteiro);
        // valor inteiro guardado num lugar real (ou decimal)
        let mut suspeitas: Vec<&Expr> = Vec::new();
        if self.a.para_real.contains(&e.id) || self.a.para_decimal.contains(&e.id) {
            suspeitas.push(e);
        }
        match &e.tipo {
            // `a / b * 2.5`: o lado inteiro já perdeu as casas
            ExprK::Binaria(OpBin::Soma | OpBin::Sub | OpBin::Mul | OpBin::Div, x, y) => {
                if real(y) && inteiro(x) {
                    suspeitas.push(x);
                } else if real(x) && inteiro(y) {
                    suspeitas.push(y);
                } else if let ExprK::Binaria(OpBin::Mul, d, c) = &e.tipo {
                    // `acertos / total * 100`: as casas somem antes da
                    // multiplicação. `a / mdc(a, b) * b` e `n / 10 * 10` são
                    // de propósito.
                    if let ExprK::Binaria(OpBin::Div, a, b) = &d.tipo {
                        let sempre_zero = matches!((&a.tipo, &b.tipo),
                            (ExprK::Inteiro(a), ExprK::Inteiro(b)) if *a != 0 && *b != 0 && a / b == 0);
                        let porcento = matches!(c.tipo, ExprK::Inteiro(100)) && !b.mesma_forma(c);
                        if sempre_zero || porcento {
                            suspeitas.push(d);
                        }
                    }
                }
            }
            ExprK::Comparacao(x, resto) => {
                let lados = std::iter::once(&**x).chain(resto.iter().map(|(_, y, _)| y));
                let lados: Vec<&Expr> = lados.collect();
                if lados.iter().any(|l| real(l)) {
                    suspeitas.extend(lados.into_iter().filter(|l| inteiro(l)));
                }
            }
            _ => {}
        }
        for s in suspeitas {
            self.avisar_divisao(s);
        }
    }

    fn avisar_divisao(&mut self, s: &Expr) {
        let Some(d) = self.divisao_inteira(s) else {
            return;
        };
        let ExprK::Binaria(_, x, y) = &d.tipo else {
            return;
        };
        let conta = match (&x.tipo, &y.tipo) {
            (ExprK::Inteiro(a), ExprK::Inteiro(b)) if *b != 0 => {
                format!("{a} / {b} é {}", a / b)
            }
            _ => "7 / 2 é 3".to_string(),
        };
        let sugestao = match (&x.tipo, &y.tipo) {
            (ExprK::Inteiro(n), _) | (_, ExprK::Inteiro(n)) => {
                format!("escreva `{n}.0` no lugar de `{n}`, para a divisão ser real")
            }
            (ExprK::Nome(a), ExprK::Nome(b)) => {
                format!("converta um dos lados: `real({a}) / {b}`")
            }
            _ => "converta um dos lados com `real(...)` antes de dividir".to_string(),
        };
        let aviso = Diagnostico::aviso("W0116", "a divisão entre inteiros corta as casas decimais")
                .em(d.span, "os dois lados são inteiros")
                .explicando(format!(
                    "como em C# e Java, `/` entre inteiros dá inteiro ({conta}); a conversão para real só acontece depois, com as casas já perdidas"
                ))
                .sugerindo(sugestao);
        if !self
            .saida
            .iter()
            .any(|v| v.codigo == "W0116" && v.rotulos.first().map(|r| r.span) == Some(d.span))
        {
            self.dica(aviso);
        }
    }

    /// O que o programa mostra que é de propósito: variáveis `: inteiro` e
    /// contas com bits.
    fn juntar_intencoes(&mut self, p: &Programa) {
        let inteiro = |t: &TipoAst| matches!(t, TipoAst::Nome { nome, .. } if nome == "inteiro");
        cada_instr(&p.instrucoes, &mut |i| {
            if let InstrK::Var { alvo, .. } = &i.tipo {
                self.variaveis
                    .extend(alvo.nomes().iter().map(|d| d.nome.clone()));
            }
        });
        cada_instr(&p.instrucoes, &mut |i| match &i.tipo {
            InstrK::Var {
                alvo: Alvo::Nome(d),
                anotacao: Some(t),
                ..
            } if inteiro(t) => {
                self.inteiras.insert(d.nome.clone());
            }
            _ => {}
        });
        for i in &p.instrucoes {
            cada_expr_instr(i, true, &mut |e| {
                self.mede |= matches!(&e.tipo, ExprK::Nome(n)
                    if matches!(gandr_diagnosticos::sem_acentos(n).as_str(), "medir" | "contarOperacoes" | "teste"));
                self.usa_bits |= matches!(
                    &e.tipo,
                    ExprK::Unaria(OpUn::BitNao, _)
                        | ExprK::Binaria(
                            OpBin::BitE | OpBin::BitOu | OpBin::DeslEsq | OpBin::DeslDir,
                            ..
                        )
                );
            });
        }
    }

    // W0116 também em `var media = (a + b) / 2`: média e porcentagem quase
    // sempre querem as casas.
    fn media_inteira(&mut self, nome: &str, valor: &Expr) {
        let n = gandr_diagnosticos::sem_acentos(nome).to_lowercase();
        let quer_casas =
            (n.contains("media") && !n.contains("mediana") && !n.contains("intermedia"))
                || n.contains("percent")
                || n.contains("porcent");
        if quer_casas && !self.inteiras.contains(nome) {
            self.avisar_divisao(valor);
        }
    }

    /// `escreva((7 + 8) / 2)`: a soma de N valores dividida por N é uma média.
    fn media_escrita(&mut self, e: &Expr) {
        fn parcelas(e: &Expr, v: &mut Vec<Expr>) {
            match &e.tipo {
                ExprK::Binaria(OpBin::Soma, a, b) => {
                    parcelas(a, v);
                    parcelas(b, v);
                }
                _ => v.push(e.clone()),
            }
        }
        let ExprK::Binaria(OpBin::Div, x, y) = &e.tipo else {
            return;
        };
        let mut v = Vec::new();
        parcelas(x, &mut v);
        // o meio de um intervalo é uma posição, não uma média
        let posicao = v.iter().any(|p| match &p.tipo {
            ExprK::Nome(n) => {
                let n = gandr_diagnosticos::sem_acentos(n).to_lowercase();
                ["ini", "fim", "esq", "dir", "baixo", "alto", "min", "max"]
                    .iter()
                    .any(|p| n.starts_with(p))
            }
            _ => false,
        });
        let exata = v
            .iter()
            .map(|p| match p.tipo {
                ExprK::Inteiro(n) => Some(n),
                _ => None,
            })
            .sum::<Option<i64>>()
            .is_some_and(|s| s % (v.len() as i64) == 0);
        let divisor = matches!(y.tipo, ExprK::Inteiro(n) if n == v.len() as i64);
        if v.len() >= 2 && divisor && !posicao && !exata {
            self.avisar_divisao(e);
        }
    }

    // W0117: `x + 1;`, `oi;` e `soma(2, 3);` não fazem nada.
    fn sem_efeito(&mut self, i: &Instr, e: &Expr) {
        let texto = texto_curto(e);
        let inteira = !texto.contains("...");
        let (rotulo, sugestao) = match &e.tipo {
            ExprK::Nome(n) => match self.a.tipos.get(&e.id) {
                Some(Tipo::Funcao { .. }) => (
                    "o nome sozinho não chama a função",
                    format!("para chamar a função, ponha os parênteses: `{n}();`"),
                ),
                _ => (
                    "o valor não vai para lugar nenhum",
                    format!("para mostrar o valor, `escreva({n});`"),
                ),
            },
            ExprK::Texto(_) | ExprK::Interpolacao(_) => (
                "este texto não aparece na tela",
                "para mostrar o texto, use `escreva(...)`".to_string(),
            ),
            ExprK::Comparacao(a, c) if matches!(c.as_slice(), [(OpCmp::Igual, ..)]) => (
                "isto compara e joga fora a resposta",
                match (&a.tipo, texto_curto(&c[0].1)) {
                    (ExprK::Nome(n), v) if v != "..." => {
                        format!("para guardar o valor use um `=` só: `{n} = {v};`")
                    }
                    _ => "para guardar o valor use um `=` só".to_string(),
                },
            ),
            ExprK::Binaria(..)
            | ExprK::Comparacao(..)
            | ExprK::Logica(..)
            | ExprK::Unaria(..)
            | ExprK::Inteiro(_)
            | ExprK::Real(_) => {
                let guardar = match &e.tipo {
                    ExprK::Binaria(_, a, _) if inteira => match &a.tipo {
                        ExprK::Nome(n) => {
                            Some(format!("para guardar o resultado, `{n} = {texto};`; "))
                        }
                        _ => None,
                    },
                    _ => None,
                };
                let mostrar = if inteira { texto.as_str() } else { "..." };
                (
                    "o resultado não vai para lugar nenhum",
                    format!(
                        "{}para mostrar, `escreva({mostrar});`",
                        guardar.unwrap_or_default()
                    ),
                )
            }
            ExprK::Chamada { funcao, .. } => {
                let Some(Ref::Global(g)) = self.a.refs.get(&funcao.id) else {
                    return;
                };
                if !self.so_devolvem.contains(g) || self.mede || self.decorada {
                    return;
                }
                let nome = texto_curto(funcao);
                (
                    "a função só devolve um valor, e ele se perde aqui",
                    format!("guarde ou mostre o valor: `escreva({nome}(...));`"),
                )
            }
            _ => return,
        };
        // uma chamada no meio da conta pode fazer alguma coisa
        if !matches!(e.tipo, ExprK::Chamada { .. }) {
            let mut chama = false;
            cada_expr(e, false, &mut |x| {
                chama |= !matches!(
                    x.tipo,
                    ExprK::Nome(_)
                        | ExprK::Inteiro(_)
                        | ExprK::Real(_)
                        | ExprK::Texto(_)
                        | ExprK::Logico(_)
                        | ExprK::Interpolacao(_)
                        | ExprK::Binaria(..)
                        | ExprK::Comparacao(..)
                        | ExprK::Logica(..)
                        | ExprK::Unaria(..)
                );
            });
            if chama {
                return;
            }
        }
        self.dica(
            Diagnostico::aviso("W0117", "esta linha não faz nada")
                .em(i.span, rotulo)
                .sugerindo(sugestao),
        );
    }

    // W0118: `2 ^ 3` é a conta com bits, não a potência.
    fn potencia_com_chapeu(&mut self, e: &Expr) {
        let ExprK::Binaria(OpBin::BitXou, a, b) = &e.tipo else {
            return;
        };
        let parece =
            matches!(b.tipo, ExprK::Inteiro(2..=10)) || matches!(a.tipo, ExprK::Inteiro(2 | 10));
        if self.usa_bits || !parece {
            return;
        }
        let (x, y) = (texto_curto(a), texto_curto(b));
        let certo = if x.contains("...") || y.contains("...") {
            "x ** 2".to_string()
        } else {
            format!("{x} ** {y}")
        };
        self.dica(
            Diagnostico::aviso("W0118", "`^` não é a potência")
                .em(e.span, "isto compara os bits dos dois números")
                .sugerindo(format!("a potência é `**`: `{certo}`")),
        );
    }

    // W0122: `escreva("Oi {nome}")`, do Python e do C#.
    fn faltou_cifrao(&mut self, e: &Expr) {
        let ExprK::Texto(t) = &e.tipo else { return };
        let achado = t.match_indices('{').find_map(|(i, _)| {
            let resto = &t[i + 1..];
            let nome = &resto[..resto.find('}')?];
            self.variaveis.contains(nome).then(|| nome.to_string())
        });
        if let Some(n) = achado {
            self.dica(
                Diagnostico::aviso("W0122", "falta o `$` para mostrar a variável")
                    .em(
                        e.span,
                        format!("aqui sai `{{{n}}}`, e não o valor de `{n}`"),
                    )
                    .sugerindo(format!("escreva `${{{n}}}` dentro do texto")),
            );
        }
    }

    // W0121: `escreva("valor %d", x)`, do C. E a média dentro do `escreva`.
    fn escreva_como_printf(&mut self, e: &Expr) {
        let ExprK::Chamada { funcao, args } = &e.tipo else {
            return;
        };
        if !matches!(&funcao.tipo, ExprK::Nome(n) if n == "escreva") {
            return;
        }
        for a in args {
            self.media_escrita(&a.valor);
            self.faltou_cifrao(&a.valor);
            if let ExprK::Interpolacao(ps) = &a.valor.tipo {
                for p in ps {
                    if let ParteInterp::Expr { expr, .. } = p {
                        self.media_escrita(expr);
                    }
                }
            }
        }
        let [t, v, ..] = args.as_slice() else { return };
        let ExprK::Texto(texto) = &t.valor.tipo else {
            return;
        };
        let marca = texto.match_indices('%').find_map(|(i, _)| {
            let resto = &texto[i + 1..];
            let fim = resto.find(|c: char| !(c.is_ascii_digit() || c == '.'))?;
            let letra = resto[fim..].chars().next()?;
            matches!(letra, 'd' | 'i' | 'f' | 's' | 'c').then(|| texto[i..i + fim + 2].to_string())
        });
        if let (Some(m), None) = (marca, &v.nome) {
            let x = match &v.valor.tipo {
                ExprK::Nome(n) => n.as_str(),
                _ => "x",
            };
            self.dica(
                Diagnostico::aviso("W0121", format!("o `escreva` não troca `{m}` pelo valor"))
                    .em(t.valor.span, format!("o `{m}` aparece assim na tela"))
                    .sugerindo(format!(
                        "ponha o valor no meio do texto com `${{ }}`: `\"... ${{{x}}}\"`"
                    )),
            );
        }
    }

    // D0003: `a = b` seguido de `b = a` (a troca perde o valor de `a`).
    fn trocas(&mut self, b: &[Instr]) {
        for par in b.windows(2) {
            let (
                InstrK::Atribuicao {
                    alvo: a1,
                    op: None,
                    valor: v1,
                    ..
                },
                InstrK::Atribuicao {
                    alvo: a2,
                    op: None,
                    valor: v2,
                    ..
                },
            ) = (&par[0].tipo, &par[1].tipo)
            else {
                continue;
            };
            if a1.mesma_forma(v2) && v1.mesma_forma(a2) && !a1.mesma_forma(a2) {
                let (x, y) = (texto_curto(a1), texto_curto(a2));
                let d = Diagnostico::dica("D0003", "troca sem variável auxiliar")
                    .em(par[1].span, format!("aqui `{x}` já tem o valor de `{y}`"))
                    .tambem(par[0].span, format!("o valor antigo de `{x}` se perde aqui"))
                    .explicando(format!(
                        "depois da primeira atribuição, `{x}` e `{y}` têm o mesmo valor; a segunda não desfaz isso"
                    ))
                    .sugerindo(format!(
                        "use uma variável auxiliar (var aux = {x}; {x} = {y}; {y} = aux) ou a troca em tupla: {x}, {y} = {y}, {x}"
                    ));
                self.dica(d);
            }
        }
    }

    // D0004 e D0005: laços com condição constante ou que não muda.
    fn laco(&mut self, i: &Instr, cond: &Expr, corpo: &[Instr], enquanto: bool) {
        if let ExprK::Logico(v) = cond.tipo {
            // `enquanto` repete com verdadeiro; `repita ... até` repete com falso.
            let repete = v == enquanto;
            if repete && !tem_saida(corpo, false) {
                let d = Diagnostico::dica("D0004", "laço sem fim: a condição nunca muda")
                    .em(cond.span, format!("a condição é sempre {}", if v { "verdadeira" } else { "falsa" }))
                    .explicando("nada dentro do laço o termina: não há `sustar`, `retorna` nem `falhar`")
                    .sugerindo("use uma condição que mude dentro do laço, ou um `sustar` quando o trabalho acabar");
                self.dica(d);
            } else if !repete && matches!(i.tipo, InstrK::Enquanto { .. }) {
                let d = Diagnostico::dica("D0004", "o laço nunca executa: a condição é sempre falsa")
                    .em(cond.span, "sempre falsa")
                    .explicando("o `enquanto` testa a condição antes da primeira volta; com falso, o corpo nunca roda")
                    .sugerindo("confira a condição; se o laço não é mais necessário, apague-o");
                self.dica(d);
            }
            return;
        }
        let Some(nomes) = nomes_de_condicao_simples(cond) else {
            return;
        };
        if nomes.is_empty() || tem_saida(corpo, false) {
            return;
        }
        // Chamadas a funções do programa ou métodos podem mudar variáveis de fora.
        let chama_algo = algum_expr(corpo, true, |e| match &e.tipo {
            ExprK::Chamada { funcao, .. } => match &funcao.tipo {
                ExprK::Nome(_) => !matches!(self.a.refs.get(&funcao.id), Some(Ref::Nativa(_))),
                ExprK::Membro { .. } => !self.a.metodos.contains_key(&e.id),
                _ => true,
            },
            ExprK::Lambda(_) | ExprK::Novo { .. } | ExprK::Super { .. } => true,
            _ => false,
        });
        let globais = nomes
            .iter()
            .any(|(_, e)| matches!(self.a.refs.get(&e.id), Some(Ref::Global(_))));
        if chama_algo && globais {
            return;
        }
        let mudam = atribuidos(corpo);
        // Métodos como `v.adicionar(x)` mudam a coleção da condição.
        let mut metodos_em: HashSet<String> = HashSet::new();
        for x in corpo {
            cada_expr_instr(x, true, &mut |e| {
                if let ExprK::Chamada { funcao, .. } = &e.tipo {
                    if let ExprK::Membro { objeto, .. } = &funcao.tipo {
                        if let Some(n) = base(objeto) {
                            metodos_em.insert(n.to_string());
                        }
                    }
                }
            });
        }
        if nomes
            .iter()
            .any(|(n, _)| mudam.contains(n) || metodos_em.contains(n))
        {
            return;
        }
        let lista: Vec<String> = {
            let mut v: Vec<String> = nomes.iter().map(|(n, _)| format!("`{n}`")).collect();
            v.dedup();
            v
        };
        let d = Diagnostico::dica("D0005", "o laço não altera a variável da condição")
            .em(cond.span, format!("depende de {}", lista.join(", ")))
            .explicando("se a condição é verdadeira na primeira volta, continua verdadeira para sempre, porque nada no corpo muda o que ela testa")
            .sugerindo("atualize a variável dentro do laço (por exemplo, i += 1)");
        self.dica(d);
    }

    // D0006: função recursiva sem nenhum desvio (se, escolha, laço...) antes de se chamar.
    fn recursao(&mut self, f: &Funcao) {
        let Some(nome) = &f.nome else { return };
        let b = corpo(f);
        let mut chamada: Option<Span> = None;
        let eh_metodo = f.params.first().is_some_and(|p| p.decl.nome == "isto");
        // numa sobrecarga, a chamada de outra versão com o mesmo nome não é recursão
        let interno = self
            .a
            .metodos_internos
            .get(&f.id)
            .map(|s| s.as_str())
            .unwrap_or(nome.nome.as_str());
        for i in b {
            cada_expr_instr(i, false, &mut |e| {
                if let ExprK::Chamada { funcao, .. } = &e.tipo {
                    let outra_versao = self.a.sobrecargas.get(&e.id).is_some_and(|v| v != interno);
                    let propria = !outra_versao
                        && match &funcao.tipo {
                            ExprK::Nome(n) => !eh_metodo && n == &nome.nome,
                            ExprK::Membro {
                                objeto, nome: m, ..
                            } => {
                                eh_metodo
                                    && m == &nome.nome
                                    && matches!(&objeto.tipo, ExprK::Nome(n) if n == "isto")
                            }
                            _ => false,
                        };
                    if propria && chamada.is_none() {
                        chamada = Some(e.span);
                    }
                }
            });
        }
        let Some(span) = chamada else { return };
        let mut desvio = false;
        cada_instr(b, &mut |i| {
            desvio |= matches!(
                i.tipo,
                InstrK::Se { .. }
                    | InstrK::SeVar { .. }
                    | InstrK::Escolha { .. }
                    | InstrK::Enquanto { .. }
                    | InstrK::EnquantoVar { .. }
                    | InstrK::Fazer { .. }
                    | InstrK::Repita { .. }
                    | InstrK::ParaNumerico { .. }
                    | InstrK::ParaCada { .. }
                    | InstrK::ParaC { .. }
                    | InstrK::Tente { .. }
                    | InstrK::Falhar(_)
                    | InstrK::Assercao { .. }
            );
        });
        desvio |= algum_expr(b, false, |e| {
            matches!(
                e.tipo,
                ExprK::Ternario(..)
                    | ExprK::Logica(..)
                    | ExprK::Coalescencia(..)
                    | ExprK::Seguro { .. }
            )
        });
        if desvio {
            return;
        }
        let d = Diagnostico::dica(
            "D0006",
            format!("a recursão em `{}` não tem caso base", nome.nome),
        )
        .em(span, "chama a si mesma sempre")
        .tambem(nome.span, "não há `se` que pare a recursão")
        .explicando("toda chamada faz outra chamada, até a pilha estourar (E3020)")
        .sugerindo("comece com o caso base: se n <= 1 { retorna ... }");
        self.dica(d);
    }

    // D0007, D0008 e D0011: dicas de classes.
    fn classe(
        &mut self,
        c: &Classe,
        tem_filhas: bool,
        acessos: &HashSet<String>,
        exportadas: &HashSet<&str>,
    ) {
        if c.tipo != TipoClasse::Classe {
            return;
        }
        let simples = c.pai.is_none()
            && c.interfaces.is_empty()
            && c.mesclas.is_empty()
            && !c.abstrata
            && !tem_filhas
            && c.decoradores.is_empty();
        // D0007: só em classes com estado (campos de objeto); numa classe sem
        // campos, os métodos não têm o que usar e a dica seria só ruído.
        let tem_campos = c
            .membros
            .iter()
            .any(|m| !m.estatico && matches!(m.k, MembroK::Campo { .. }));
        if simples && tem_campos {
            for m in &c.membros {
                let MembroK::Metodo {
                    tipo: TipoMetodo::Normal,
                    funcao,
                    sem_corpo: false,
                } = &m.k
                else {
                    continue;
                };
                let nome = m.nome();
                if m.estatico
                    || m.abstrato
                    || !m.decoradores.is_empty()
                    || METODOS_ESPECIAIS.contains(&nome)
                    || corpo(funcao).is_empty()
                {
                    continue;
                }
                let usa = algum_expr(corpo(funcao), true, |e| match &e.tipo {
                    ExprK::Nome(n) => n == "isto",
                    ExprK::Super { .. } => true,
                    _ => false,
                });
                if !usa {
                    let span = funcao.nome.as_ref().map(|d| d.span).unwrap_or(m.span);
                    let d = Diagnostico::dica(
                        "D0007",
                        format!("o método `{nome}` não usa `isto`"),
                    )
                    .em(span, "não lê nem muda nada do objeto")
                    .explicando("um método que não usa o objeto não precisa de um objeto para ser chamado")
                    .sugerindo(format!(
                        "marque-o como `estatico` e chame com {}.{nome}(...), ou mova-o para uma função fora da classe",
                        c.nome.nome
                    ));
                    self.dica(d);
                }
            }
        }
        // D0008
        if simples && !exportadas.contains(c.nome.nome.as_str()) {
            let acessores: HashSet<&str> = c
                .membros
                .iter()
                .filter(|m| {
                    matches!(
                        m.k,
                        MembroK::Metodo {
                            tipo: TipoMetodo::Obter | TipoMetodo::Definir,
                            ..
                        }
                    )
                })
                .map(|m| m.nome())
                .collect();
            // Campos que algum método (fora do construtor) muda com `isto.campo = ...`.
            let mut mudados: HashSet<String> = HashSet::new();
            for m in &c.membros {
                if let MembroK::Metodo {
                    tipo: TipoMetodo::Normal | TipoMetodo::Definir | TipoMetodo::Operador,
                    funcao,
                    ..
                } = &m.k
                {
                    cada_instr(corpo(funcao), &mut |i| {
                        if let InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } =
                            &i.tipo
                        {
                            if let ExprK::Membro { objeto, nome, .. } = &alvo.tipo {
                                if matches!(&objeto.tipo, ExprK::Nome(n) if n == "isto") {
                                    mudados.insert(nome.clone());
                                }
                            }
                        }
                    });
                }
            }
            for m in &c.membros {
                let MembroK::Campo {
                    decl,
                    constante: false,
                    ..
                } = &m.k
                else {
                    continue;
                };
                if m.visibilidade == Visibilidade::Publico
                    && mudados.contains(&decl.nome)
                    && !m.estatico
                    && !acessos.contains(&decl.nome)
                    && !acessores.contains(decl.nome.as_str())
                    && !decl.nome.starts_with('_')
                {
                    let d = Diagnostico::dica(
                        "D0008",
                        format!("o campo `{}` poderia ser privado", decl.nome),
                    )
                    .em(decl.span, "público, muda nos métodos e só é usado dentro da classe")
                    .explicando("campos públicos podem ser mudados de qualquer lugar; deixar privado o que só a classe usa protege o objeto (encapsulamento)")
                    .sugerindo(format!("escreva `privado {}`", decl.nome));
                    self.dica(d);
                }
            }
        }
        // D0011
        let estaticos = c
            .membros
            .iter()
            .filter(|m| m.estatico && matches!(m.k, MembroK::Metodo { .. }))
            .count();
        let de_instancia = c.membros.iter().any(|m| {
            !m.estatico
                && !matches!(
                    m.k,
                    MembroK::Metodo {
                        tipo: TipoMetodo::Construtor,
                        ..
                    }
                )
        });
        if estaticos >= 3 && !de_instancia {
            let d = Diagnostico::dica(
                "D0011",
                format!("a classe `{}` só tem métodos estáticos", c.nome.nome),
            )
            .em(c.nome.span, format!("{estaticos} métodos estáticos e nada de cada objeto"))
            .explicando("uma classe sem estado de objeto é só um agrupamento de funções; objetos dela não servem para nada")
            .sugerindo("use funções soltas num arquivo próprio e importe-as (`importar { f } de \"util.gandr\"`)");
            self.dica(d);
        }
    }

    // D0009: variável de uma letra fora de laço (desligada por padrão).
    fn uma_letra(&mut self, alvo: &Alvo) {
        let Alvo::Nome(d) = alvo else { return };
        if d.nome.chars().count() == 1 && d.nome != "_" {
            let d = Diagnostico::dica(
                "D0009",
                format!("o nome `{}` não diz o que a variável guarda", d.nome),
            )
            .em(d.span, "nome de uma letra")
            .explicando("nomes de uma letra são comuns para contadores de laço (i, j); fora disso, um nome descritivo deixa o programa mais fácil de ler")
            .sugerindo("use um nome como `total`, `idade` ou `quantidade`");
            self.dica(d);
        }
    }

    // D0010: `escolha` sem `padrão` sobre inteiro, real, texto ou caractere.
    fn escolha(&mut self, valor: &Expr, casos: &[Caso]) {
        // um caso sem guarda que casa com tudo (`caso _:`, `caso n:`) já cobre o resto
        let cobre_tudo = casos.iter().any(|c| {
            c.guarda.is_none()
                && c.padroes.iter().any(|p| {
                    let p = crate::verificador::padrao_de_caso(p);
                    self.a
                        .padroes_completos
                        .get(&crate::verificador::chave_padrao(&p))
                        == Some(&crate::verificador::InfoPadrao::Sempre)
                })
        });
        if cobre_tudo {
            return;
        }
        let tipo = match self.a.tipos.get(&valor.id) {
            Some(Tipo::Inteiro) => "inteiro",
            Some(Tipo::Real) => "real",
            Some(Tipo::Texto) => "texto",
            Some(Tipo::Caractere) => "caractere",
            _ => return,
        };
        let d = Diagnostico::dica("D0010", "`escolha` sem `padrao`")
            .em(valor.span, format!("um {tipo} pode ter valores que nenhum caso cobre; para eles, nada acontece"))
            .explicando("com valores fora dos casos, o `escolha` não faz nada, e isso costuma passar despercebido")
            .sugerindo("acrescente `padrao: ...` para tratar (ou avisar sobre) os outros valores");
        self.dica(d);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Chave {
    Local(Id),
    Global(u32),
}

const PRIMITIVOS: &[&str] = &["inteiro", "real", "texto", "logico", "caractere"];

/// Métodos que a linguagem chama sozinha (não faz sentido torná-los estáticos).
const METODOS_ESPECIAIS: &[&str] = &[
    "paraTexto",
    "comparar",
    "iterador",
    "temProximo",
    "proximo",
    "finalizar",
    "igual",
    "hash",
];

/// Nomes mencionados dentro de funções, métodos e funções anônimas do bloco.
fn nomes_em_funcoes_internas(b: &[Instr]) -> HashSet<String> {
    let mut nomes = HashSet::new();
    let mut junta = |e: &Expr| {
        if let ExprK::Nome(n) = &e.tipo {
            nomes.insert(n.clone());
        }
    };
    let mut atrib = HashSet::new();
    cada_instr(b, &mut |i| match &i.tipo {
        InstrK::Funcao(_) | InstrK::Classe(_) => {
            cada_expr_instr(i, true, &mut junta);
            atrib.extend(atribuidos(std::slice::from_ref(i)));
        }
        _ => {
            for e in partes(i).0 {
                cada_expr(e, false, &mut |x| {
                    if let ExprK::Lambda(f) = &x.tipo {
                        corpo_funcao(f, &mut junta);
                        atrib.extend(atribuidos(corpo(f)));
                    }
                });
            }
        }
    });
    nomes.extend(atrib);
    nomes
}

fn todas_classes(b: &[Instr]) -> Vec<&Classe> {
    let mut v = Vec::new();
    for i in b {
        match &i.tipo {
            InstrK::Classe(c) => v.push(&**c),
            InstrK::Exportar(x) => {
                if let InstrK::Classe(c) = &x.tipo {
                    v.push(&**c);
                }
            }
            _ => {}
        }
    }
    v
}

/// Se a condição só usa nomes, literais e operadores, devolve os nomes (com a expressão).
fn nomes_de_condicao_simples(e: &Expr) -> Option<Vec<(String, &Expr)>> {
    let mut v = Vec::new();
    fn visita<'e>(e: &'e Expr, v: &mut Vec<(String, &'e Expr)>) -> bool {
        match &e.tipo {
            ExprK::Nome(n) => {
                v.push((n.clone(), e));
                true
            }
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Texto(_)
            | ExprK::Caractere(_)
            | ExprK::Logico(_)
            | ExprK::Nulo => true,
            ExprK::Unaria(_, x) => visita(x, v),
            ExprK::Binaria(_, x, y) | ExprK::Logica(_, x, y) => visita(x, v) && visita(y, v),
            ExprK::Comparacao(x, resto) => {
                visita(x, v) && resto.iter().all(|(_, y, _)| visita(y, v))
            }
            _ => false,
        }
    }
    visita(e, &mut v).then_some(v)
}

fn texto_curto(e: &Expr) -> String {
    match &e.tipo {
        ExprK::Nome(n) => n.clone(),
        ExprK::Indice(x, i) => format!("{}[{}]", texto_curto(x), texto_curto(i)),
        ExprK::Membro { objeto, nome, .. } => format!("{}.{nome}", texto_curto(objeto)),
        ExprK::Inteiro(n) => n.to_string(),
        ExprK::Binaria(op, x, y) => {
            format!("{} {} {}", texto_curto(x), op.simbolo(), texto_curto(y))
        }
        ExprK::Unaria(OpUn::Neg, x) => format!("-{}", texto_curto(x)),
        _ => "...".into(),
    }
}
