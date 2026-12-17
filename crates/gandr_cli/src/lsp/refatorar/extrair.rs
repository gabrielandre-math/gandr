//! Extrair variável, constante e função (ou método).

use std::collections::{HashMap, HashSet};

use gandr_diagnosticos::Span;
use gandr_semantica::Tipo;
use gandr_sintaxe::ast::*;

use super::super::acoes::Troca;
use super::super::completar::sugestao_de_nome;
use super::super::indice::Especie;
use super::arvore::{instrucao_de_bloco, lista_de, visitar, No};
use super::*;

pub fn acoes(c: &Ctx, a: usize, b: usize) -> Vec<Acao> {
    let (a, b) = aparado(c.texto, a, b);
    if a >= b {
        return Vec::new();
    }
    let mut v = Vec::new();
    if let Some(pilha) = expressao_selecionada(c, a, b) {
        let e = match pilha.last() {
            Some(No::E(e)) => *e,
            _ => return v,
        };
        if pode_virar_valor(&pilha, e) {
            v.extend(variavel(c, &pilha, e));
            v.extend(constante(c, &pilha, e));
            v.extend(funcao_da_expressao(c, &pilha, e));
        }
    } else {
        v.extend(funcao_das_instrucoes(c, a, b));
    }
    v
}

/// A pilha da expressão cujo trecho é exatamente a seleção (ou a seleção sem parênteses).
fn expressao_selecionada<'a>(c: &Ctx<'a>, a: usize, b: usize) -> Option<Vec<No<'a>>> {
    let mut alvos = vec![(a, b)];
    let s = &c.texto[a..b];
    if s.starts_with('(') && s.ends_with(')') {
        alvos.push(aparado(c.texto, a + 1, b - 1));
    }
    let mut achada: Option<Vec<No<'a>>> = None;
    visitar(c.arvore, &mut |p| {
        if achada.is_some() {
            return;
        }
        if let Some(No::E(e)) = p.last() {
            let sp = (e.span.inicio as usize, e.span.fim as usize);
            if alvos.contains(&sp)
                && !matches!(e.tipo, ExprK::Invalida | ExprK::Alvo | ExprK::Super { .. })
            {
                achada = Some(p.to_vec());
            }
        }
    });
    achada
}

/// A expressão pode sair do lugar (não é o alvo de uma atribuição nem o nome chamado)?
fn pode_virar_valor(pilha: &[No], e: &Expr) -> bool {
    let pai = pilha.len().checked_sub(2).map(|i| &pilha[i]);
    match pai {
        Some(No::I(i)) => match &i.tipo {
            InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } => {
                alvo.span != e.span
            }
            InstrK::Escolha { valor, .. } => valor.span == e.span,
            _ => true,
        },
        Some(No::E(p)) => match &p.tipo {
            ExprK::Chamada { funcao, .. } => funcao.span != e.span,
            _ => true,
        },
        _ => true,
    }
}

/// Avaliar a expressão antes da instrução `k` dá no mesmo? (Não está numa
/// condição de laço, no lado direito de `e`/`ou`, num ramo do `se` valor...)
fn pode_subir(pilha: &[No], k: usize) -> bool {
    for j in k + 1..pilha.len() {
        if matches!(pilha[j], No::I(_) | No::F(_) | No::B(_)) {
            return false;
        }
        let filho = pilha[j].span();
        match pilha[j - 1] {
            No::I(i) => match &i.tipo {
                InstrK::Enquanto { .. }
                | InstrK::Fazer { .. }
                | InstrK::Repita { .. }
                | InstrK::EnquantoVar { .. }
                | InstrK::ParaC { .. } => return false,
                InstrK::Escolha { valor, .. } if valor.span != filho => return false,
                _ => {}
            },
            No::E(p) => match &p.tipo {
                ExprK::Logica(_, _, d) | ExprK::Coalescencia(_, d) if d.span == filho => {
                    return false
                }
                ExprK::Ternario(cond, _, _) if cond.span != filho => return false,
                ExprK::Seguro { corpo, .. } if corpo.span == filho => return false,
                ExprK::Compreensao(_) | ExprK::Laco { .. } => return false,
                _ => {}
            },
            _ => return false,
        }
    }
    true
}

/// Texto sem espaços repetidos (para comparar duas ocorrências).
fn normal(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Troca que põe `linha` antes da instrução que começa em `ini`.
fn antes_da_instrucao(c: &Ctx, ini: usize, linha: &str) -> (Troca, usize) {
    if comeca_linha(c.texto, ini) {
        let r = recuo(c.texto, ini);
        let at = inicio_da_linha(c.texto, ini);
        (
            Troca {
                ini: at,
                fim: at,
                novo: format!("{r}{linha}{FIM}\n"),
            },
            r.len(),
        )
    } else {
        (
            Troca {
                ini,
                fim: ini,
                novo: format!("{linha}; "),
            },
            0,
        )
    }
}

/// Nome sugerido para guardar a expressão: pela chamada, pelo membro ou pelo tipo.
pub(super) fn nome_para(e: &Expr, txt: &str, tipo: Option<&Tipo>) -> String {
    match &e.tipo {
        ExprK::Chamada { .. } | ExprK::Membro { .. } | ExprK::Novo { .. } | ExprK::Indice(..) => {
            let n = sugestao_de_nome(txt, tipo);
            if n != "valor" && !n.is_empty() {
                return n;
            }
        }
        _ => {}
    }
    match tipo {
        Some(Tipo::Logico) => "condicao".into(),
        Some(Tipo::Texto) => "mensagem".into(),
        Some(Tipo::Vetor(_)) => "lista".into(),
        Some(Tipo::Objeto(_)) => sugestao_de_nome("", tipo),
        _ => "valor".into(),
    }
}

// ----- variável --------------------------------------------------------------------------------

fn variavel(c: &Ctx, pilha: &[No], e: &Expr) -> Vec<Acao> {
    let Some(k) = instrucao_de_bloco(pilha) else {
        return Vec::new();
    };
    if !pode_subir(pilha, k) {
        return Vec::new();
    }
    let No::I(instr) = pilha[k] else {
        return Vec::new();
    };
    let txt = c.trecho(e.span);
    let base = nome_para(e, txt, c.tipo_de(e).as_ref());
    let nome = c.nome_livre(&base);
    let mut v = Vec::new();

    let (ins, desloc) = antes_da_instrucao(
        c,
        instr.span.inicio as usize,
        &format!("var {nome} = {txt}"),
    );
    let uma = vec![
        ins.clone(),
        Troca {
            ini: e.span.inicio as usize,
            fim: e.span.fim as usize,
            novo: nome.clone(),
        },
    ];
    v.push(
        Acao::nova("Extrair variável", "refactor.extract", c.principal, uma)
            .com_cursor(0, desloc + 4, nome.len())
            .renomeando(),
    );

    // Todas as ocorrências iguais nas instruções irmãs.
    let lista = lista_de(pilha, k, c.arvore);
    let alvo = normal(txt);
    let mut iguais: Vec<(usize, Span)> = Vec::new();
    let mut nomes_usados = HashSet::new();
    nomes_da_expressao(c, e, &mut nomes_usados);
    let mut mudados = false;
    for (idx, irma) in lista.iter().enumerate() {
        visitar(std::slice::from_ref(irma), &mut |p| {
            if let Some(No::E(x)) = p.last() {
                if normal(c.trecho(x.span)) == alvo
                    && pode_virar_valor(p, x)
                    && instrucao_de_bloco(p) == Some(0)
                    && pode_subir(p, 0)
                {
                    iguais.push((idx, x.span));
                }
            }
            if let Some(No::I(i)) = p.last() {
                if let InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } = &i.tipo {
                    if let ExprK::Nome(n) = &alvo.tipo {
                        if nomes_usados.contains(n.as_str()) {
                            mudados = true;
                        }
                    }
                }
            }
        });
    }
    if iguais.len() > 1 && !mudados {
        let primeira = iguais[0].0;
        let (ins, desloc) = antes_da_instrucao(
            c,
            lista[primeira].span.inicio as usize,
            &format!("var {nome} = {txt}"),
        );
        let mut trocas = vec![ins];
        for (_, s) in &iguais {
            trocas.push(Troca {
                ini: s.inicio as usize,
                fim: s.fim as usize,
                novo: nome.clone(),
            });
        }
        v.push(
            Acao::nova(
                format!("Extrair variável das {} ocorrências", iguais.len()),
                "refactor.extract",
                c.principal,
                trocas,
            )
            .com_cursor(0, desloc + 4, nome.len())
            .renomeando(),
        );
    }
    v
}

fn nomes_da_expressao<'a>(c: &Ctx<'a>, e: &'a Expr, v: &mut HashSet<&'a str>) {
    let _ = c;
    visitar_expr(e, &mut |x| {
        if let ExprK::Nome(n) = &x.tipo {
            v.insert(n.as_str());
        }
    });
}

/// Visita uma expressão e as de dentro dela (sem entrar em funções anônimas).
pub fn visitar_expr<'a>(e: &'a Expr, f: &mut dyn FnMut(&'a Expr)) {
    let mut pilha: Vec<&'a Expr> = vec![e];
    while let Some(x) = pilha.pop() {
        f(x);
        filhos(x, &mut pilha);
    }
}

/// Os filhos diretos de uma expressão (sem entrar em funções anônimas).
pub fn filhos<'a>(e: &'a Expr, v: &mut Vec<&'a Expr>) {
    match &e.tipo {
        ExprK::Interpolacao(partes) => {
            for p in partes {
                if let ParteInterp::Expr { expr, .. } = p {
                    v.push(expr);
                }
            }
        }
        ExprK::Vetor(xs) | ExprK::Tupla(xs) | ExprK::Conjunto(xs) => v.extend(xs.iter()),
        ExprK::Dicionario(pares) => {
            for (k, x) in pares {
                v.push(k);
                v.push(x);
            }
        }
        ExprK::Unaria(_, x)
        | ExprK::CampoTupla(x, _)
        | ExprK::Desembrulhar(x)
        | ExprK::TipoDe(x)
        | ExprK::Eh { valor: x, .. }
        | ExprK::ImportarDinamico(x)
        | ExprK::Tarefa(x)
        | ExprK::Aguardar(x)
        | ExprK::Membro { objeto: x, .. } => v.push(x),
        ExprK::Binaria(_, a, b)
        | ExprK::Logica(_, a, b)
        | ExprK::Coalescencia(a, b)
        | ExprK::Indice(a, b)
        | ExprK::Seguro {
            objeto: a,
            corpo: b,
        } => {
            v.push(a);
            v.push(b);
        }
        ExprK::Intervalo {
            inicio, fim, passo, ..
        } => {
            v.push(inicio);
            v.push(fim);
            if let Some(p) = passo {
                v.push(p);
            }
        }
        ExprK::Fatia {
            objeto,
            inicio,
            fim,
            passo,
        } => {
            v.push(objeto);
            for x in [inicio, fim, passo].into_iter().flatten() {
                v.push(x);
            }
        }
        ExprK::Comparacao(a, resto) => {
            v.push(a);
            for (_, x, _) in resto {
                v.push(x);
            }
        }
        ExprK::Ternario(a, b, x) => {
            v.push(a);
            v.push(b);
            v.push(x);
        }
        ExprK::Chamada { funcao, args } => {
            v.push(funcao);
            for a in args {
                v.push(&a.valor);
            }
        }
        ExprK::Novo { args, .. } => {
            for a in args {
                v.push(&a.valor);
            }
        }
        ExprK::Compreensao(cp) => {
            for cl in &cp.clausulas {
                match cl {
                    Clausula::Para { iteravel, .. } => v.push(iteravel),
                    Clausula::Se(x) => v.push(x),
                }
            }
            v.push(&cp.elemento);
            if let Some(x) = &cp.valor {
                v.push(x);
            }
        }
        _ => {}
    }
}

// ----- constante -------------------------------------------------------------------------------

fn eh_literal_simples(e: &Expr) -> bool {
    match &e.tipo {
        ExprK::Inteiro(_) | ExprK::Real(_) | ExprK::Texto(_) | ExprK::Caractere(_) => true,
        ExprK::Unaria(OpUn::Neg, x) => matches!(x.tipo, ExprK::Inteiro(_) | ExprK::Real(_)),
        _ => false,
    }
}

/// Nome em maiúsculas para a constante: `"Digite a nota"` vira `DIGITE_A_NOTA`.
fn nome_de_constante(e: &Expr) -> String {
    if let ExprK::Texto(t) = &e.tipo {
        let palavras: Vec<String> = t
            .split(|ch: char| !ch.is_alphanumeric())
            .filter(|p| !p.is_empty())
            .take(3)
            .map(|p| p.to_uppercase())
            .collect();
        if !palavras.is_empty() && !palavras[0].starts_with(|ch: char| ch.is_ascii_digit()) {
            return palavras.join("_");
        }
        return "TEXTO".into();
    }
    "VALOR".into()
}

/// Começo da instrução do topo, contando os comentários `///` e decoradores logo acima.
pub(super) fn inicio_com_comentarios(c: &Ctx, ini: usize) -> usize {
    let mut at = inicio_da_linha(c.texto, ini);
    while at > 0 {
        let ant = inicio_da_linha(c.texto, at - 1);
        let l = c.texto[ant..at].trim();
        if l.starts_with("///") || l.starts_with('@') {
            at = ant;
        } else {
            break;
        }
    }
    at
}

fn constante(c: &Ctx, pilha: &[No], e: &Expr) -> Vec<Acao> {
    if !eh_literal_simples(e) {
        return Vec::new();
    }
    // Já é o valor de uma constante.
    if let Some(No::I(i)) = pilha.len().checked_sub(2).map(|i| &pilha[i]) {
        if let InstrK::Var {
            constante: true, ..
        } = i.tipo
        {
            return Vec::new();
        }
    }
    let Some(No::I(topo)) = pilha.first() else {
        return Vec::new();
    };
    let txt = c.trecho(e.span);
    let nome = c.nome_livre(&nome_de_constante(e));
    let decl = format!("const {nome} = {txt}{FIM}\n\n");
    let mut v = Vec::new();
    let at = inicio_com_comentarios(c, topo.span.inicio as usize);
    v.push(
        Acao::nova(
            "Extrair constante",
            "refactor.extract",
            c.principal,
            vec![
                Troca {
                    ini: at,
                    fim: at,
                    novo: decl.clone(),
                },
                Troca {
                    ini: e.span.inicio as usize,
                    fim: e.span.fim as usize,
                    novo: nome.clone(),
                },
            ],
        )
        .com_cursor(0, 6, nome.len())
        .renomeando(),
    );
    // As mesmas ocorrências no arquivo inteiro (fora de casos do `escolha`).
    let mut iguais: Vec<(Span, u32)> = Vec::new();
    visitar(c.arvore, &mut |p| {
        if let Some(No::E(x)) = p.last() {
            if eh_literal_simples(x) && c.trecho(x.span) == txt {
                let em_caso = matches!(p.get(p.len().wrapping_sub(2)), Some(No::I(i)) if matches!(&i.tipo, InstrK::Escolha { valor, .. } if valor.span != x.span));
                let em_const = matches!(p.get(p.len().wrapping_sub(2)), Some(No::I(i)) if matches!(i.tipo, InstrK::Var { constante: true, .. }));
                if !em_caso && !em_const {
                    iguais.push((x.span, p[0].span().inicio));
                }
            }
        }
    });
    if iguais.len() > 1 {
        let primeiro = iguais.iter().map(|x| x.1).min().unwrap_or(topo.span.inicio);
        let at = inicio_com_comentarios(c, primeiro as usize);
        let mut trocas = vec![Troca {
            ini: at,
            fim: at,
            novo: decl,
        }];
        for (s, _) in &iguais {
            trocas.push(Troca {
                ini: s.inicio as usize,
                fim: s.fim as usize,
                novo: nome.clone(),
            });
        }
        v.push(
            Acao::nova(
                format!("Extrair constante das {} ocorrências", iguais.len()),
                "refactor.extract",
                c.principal,
                trocas,
            )
            .com_cursor(0, 6, nome.len())
            .renomeando(),
        );
    }
    v
}

// ----- função ---------------------------------------------------------------------------------

/// Onde a função nova mora: dentro da classe (como método) ou no topo.
struct Lugar<'a> {
    classe: Option<&'a Classe>,
    estatico: bool,
    /// Onde inserir e com que recuo.
    ins: usize,
    antes: bool,
    recuo: String,
}

/// Acha o lugar da função nova a partir da pilha de um nó selecionado.
fn lugar<'a>(c: &Ctx<'a>, pilha: &[No<'a>]) -> Option<Lugar<'a>> {
    // Método: a classe seguida da função dele.
    for j in (0..pilha.len().saturating_sub(1)).rev() {
        if let (No::C(cl), No::F(fu)) = (pilha[j], pilha[j + 1]) {
            let m = cl.membros.iter().find(
                |m| matches!(&m.k, MembroK::Metodo { funcao, .. } if funcao.span == fu.span),
            )?;
            let r = recuo(c.texto, m.span.inicio as usize).to_string();
            return Some(Lugar {
                classe: Some(cl),
                estatico: m.estatico,
                ins: m.span.fim.max(fu.span.fim) as usize,
                antes: false,
                recuo: r,
            });
        }
    }
    let No::I(topo) = pilha.first()? else {
        return None;
    };
    let eh_funcao = |i: &Instr| match &i.tipo {
        InstrK::Funcao(_) => true,
        InstrK::Exportar(d) => matches!(d.tipo, InstrK::Funcao(_)),
        _ => false,
    };
    if eh_funcao(topo) {
        Some(Lugar {
            classe: None,
            estatico: false,
            ins: topo.span.fim as usize,
            antes: false,
            recuo: String::new(),
        })
    } else {
        Some(Lugar {
            classe: None,
            estatico: false,
            ins: inicio_com_comentarios(c, topo.span.inicio as usize),
            antes: true,
            recuo: String::new(),
        })
    }
}

/// O que um trecho lê e escreve.
#[derive(Default)]
struct Fluxo {
    /// Locais declarados antes do trecho e lidos nele: posição da declaração, primeiro uso.
    entradas: Vec<(u32, u32)>,
    /// Locais (de antes) alterados no trecho.
    alterados: HashSet<u32>,
    /// Declarados dentro do trecho.
    declarados: HashSet<u32>,
    usa_isto: bool,
}

fn fluxo(c: &Ctx, ini: u32, fim: u32, globais: bool) -> Fluxo {
    let mut f = Fluxo::default();
    let dentro = |s: Span| s.inicio >= ini && s.fim <= fim;
    let mut vistos: HashMap<u32, u32> = HashMap::new();
    visitar(c.arvore, &mut |p| {
        let Some(n) = p.last() else { return };
        if !dentro(n.span()) {
            return;
        }
        match n {
            No::E(e) => match &e.tipo {
                ExprK::Nome(n) if n == "isto" => f.usa_isto = true,
                ExprK::Nome(_) => {
                    if let Some((p, d)) = c.decl_em(e.span.inicio) {
                        if eh_variavel(d) && p < ini && (c.eh_local(e) || globais && c.eh_global(e))
                        {
                            vistos.entry(p).or_insert(e.span.inicio);
                        }
                    }
                }
                ExprK::Super { .. } => f.usa_isto = true,
                _ => {}
            },
            No::I(i) => match &i.tipo {
                InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } => {
                    if let ExprK::Nome(_) = alvo.tipo {
                        if let Some((p, _)) = c.decl_em(alvo.span.inicio) {
                            if p < ini {
                                f.alterados.insert(p);
                            }
                        }
                    }
                }
                InstrK::Var { alvo, .. } => {
                    for d in alvo.nomes() {
                        f.declarados.insert(d.span.inicio);
                    }
                }
                _ => {}
            },
            _ => {}
        }
    });
    let mut ent: Vec<(u32, u32)> = vistos.into_iter().collect();
    ent.sort_by_key(|x| x.1);
    f.entradas = ent;
    f
}

/// Usos de uma declaração depois de `fim` (dentro do alcance dela).
fn usado_depois(c: &Ctx, decl: u32, fim: u32) -> bool {
    c.est
        .indice
        .do_alvo(&super::super::indice::Alvo::Decl(decl))
        .any(|o| !o.eh_decl && o.span.inicio >= fim)
}

/// Tem `retorna`, `sustar` ou `continua` que sairiam do trecho?
fn sai_do_trecho(c: &Ctx, ini: u32, fim: u32) -> bool {
    let mut sai = false;
    visitar(c.arvore, &mut |p| {
        let Some(No::I(i)) = p.last() else { return };
        if i.span.inicio < ini || i.span.fim > fim {
            return;
        }
        let dentro: Vec<&No> = p
            .iter()
            .filter(|n| n.span().inicio >= ini && n.span().fim <= fim)
            .collect();
        let em_funcao = dentro.iter().any(|n| matches!(n, No::F(_)));
        let em_laco = dentro.iter().any(|n| {
            matches!(n, No::I(x) if matches!(x.tipo, InstrK::Enquanto { .. } | InstrK::Fazer { .. } | InstrK::Repita { .. } | InstrK::ParaNumerico { .. } | InstrK::ParaCada { .. } | InstrK::ParaC { .. } | InstrK::EnquantoVar { .. }))
        });
        match &i.tipo {
            InstrK::Retorna(_) if !em_funcao => sai = true,
            InstrK::Sustar(r) | InstrK::Continua(r) if !em_funcao && (!em_laco || r.is_some()) => {
                sai = true
            }
            InstrK::SustarValor { .. } if !em_funcao => sai = true,
            _ => {}
        }
    });
    sai
}

struct Extracao {
    params: Vec<String>,
    args: Vec<String>,
}

fn parametros(c: &Ctx, entradas: &[(u32, u32)]) -> Extracao {
    let mut ex = Extracao {
        params: Vec::new(),
        args: Vec::new(),
    };
    for (p, _) in entradas {
        if let Some(d) = c.est.indice.decls.get(p) {
            ex.params
                .push(format!("{}: {}", d.nome, tipo_escrito(d.tipo.as_ref())));
            ex.args.push(d.nome.clone());
        }
    }
    ex
}

fn cabecalho(l: &Lugar, nome: &str, params: &[String], ret: Option<&Tipo>) -> String {
    let ret = match ret {
        Some(t) if mostravel(t) && !matches!(t, Tipo::Vazio) => format!(": {t}"),
        _ => String::new(),
    };
    let ps = params.join(", ");
    match l.classe {
        Some(_) if l.estatico => format!("estático {nome}({ps}){ret}"),
        Some(_) => format!("{nome}({ps}){ret}"),
        None => format!("função {nome}({ps}){ret}"),
    }
}

fn chamada(l: &Lugar, nome: &str, args: &[String]) -> (String, usize) {
    let pre = match l.classe {
        Some(cl) if l.estatico => format!("{}.", cl.nome.nome),
        Some(_) => "isto.".to_string(),
        None => String::new(),
    };
    (format!("{pre}{nome}({})", args.join(", ")), pre.len())
}

/// Troca que põe a função nova no lugar.
fn insercao(l: &Lugar, texto_funcao: &str) -> Troca {
    let corpo = texto_funcao.replace('\n', &format!("\n{}", l.recuo));
    let novo = if l.antes {
        format!("{corpo}\n\n")
    } else {
        format!("\n\n{}{corpo}", l.recuo)
    };
    Troca {
        ini: l.ins,
        fim: l.ins,
        novo,
    }
}

fn funcao_da_expressao(c: &Ctx, pilha: &[No], e: &Expr) -> Vec<Acao> {
    let Some(l) = lugar(c, pilha) else {
        return Vec::new();
    };
    let fl = fluxo(c, e.span.inicio, e.span.fim, l.antes);
    if fl.usa_isto && (l.classe.is_none() || l.estatico) {
        return Vec::new();
    }
    let ex = parametros(c, &fl.entradas);
    let base = if l.classe.is_some() {
        "novoMétodo"
    } else {
        "novaFunção"
    };
    let nome = c.nome_livre(base);
    let un = unidade(c.texto);
    let txt = reindentar(
        c.trecho(e.span),
        recuo(c.texto, e.span.inicio as usize),
        &un,
    );
    let txt = txt.trim_start();
    let f = format!(
        "{} {{\n{un}retorna {txt}{FIM}\n}}",
        cabecalho(&l, &nome, &ex.params, c.tipo_de(e).as_ref())
    );
    let (cham, pre) = chamada(&l, &nome, &ex.args);
    let titulo = if l.classe.is_some() {
        "Extrair método"
    } else {
        "Extrair função"
    };
    let trocas = vec![
        Troca {
            ini: e.span.inicio as usize,
            fim: e.span.fim as usize,
            novo: cham,
        },
        insercao(&l, &f),
    ];
    vec![Acao::nova(titulo, "refactor.extract", c.principal, trocas)
        .com_cursor(0, pre, nome.len())
        .renomeando()]
}

/// As instruções inteiras de um mesmo bloco que a seleção cobre: (pilha da primeira, índices).
pub(super) fn instrucoes_selecionadas<'a>(
    c: &Ctx<'a>,
    a: usize,
    b: usize,
) -> Option<(Vec<No<'a>>, Span)> {
    let la = inicio_da_linha(c.texto, a);
    let lb = fim_da_linha(c.texto, b.saturating_sub(1).max(a));
    let mut melhor: Option<(usize, Vec<No<'a>>, Span)> = None;
    visitar(c.arvore, &mut |p| {
        let Some(No::I(i)) = p.last() else { return };
        let k = p.len() - 1;
        if instrucao_de_bloco(p) != Some(k) {
            return;
        }
        let (ii, fi) = (i.span.inicio as usize, i.span.fim as usize);
        if ii < la || fi > lb.max(b) || ii >= b {
            return;
        }
        // A primeira instrução da lista que cabe na seleção, a mais rasa.
        let lista = lista_de(p, k, c.arvore);
        let pos = lista.iter().position(|x| x.span == i.span).unwrap_or(0);
        if pos > 0 {
            let ant = &lista[pos - 1];
            if ant.span.inicio as usize >= la && ant.span.fim as usize <= lb.max(b) {
                return; // não é a primeira
            }
        }
        let mut fim = i.span;
        for x in &lista[pos..] {
            if (x.span.fim as usize) <= lb.max(b) && (x.span.inicio as usize) < b {
                fim = x.span;
            } else {
                break;
            }
        }
        let total = Span {
            inicio: i.span.inicio,
            fim: fim.fim,
        };
        let prof = p.len();
        if melhor.as_ref().is_none_or(|m| prof < m.0) {
            melhor = Some((prof, p.to_vec(), total));
        }
    });
    let (_, p, mut total) = melhor?;
    total.fim = com_ponto_e_virgula(c.texto, total.fim as usize) as u32;
    // A seleção não pode ter nada além dessas instruções (comentários à parte).
    let (ai, bi) = aparado(c.texto, a, b);
    if (total.inicio as usize) > ai.max(la) && !c.texto[ai..total.inicio as usize].trim().is_empty()
    {
        return None;
    }
    if (total.fim as usize) < bi && !c.texto[total.fim as usize..bi].trim().is_empty() {
        let resto = c.texto[total.fim as usize..bi].trim();
        if !resto
            .lines()
            .all(|l| l.trim().is_empty() || l.trim().starts_with("//"))
        {
            return None;
        }
    }
    Some((p, total))
}

fn funcao_das_instrucoes(c: &Ctx, a: usize, b: usize) -> Vec<Acao> {
    let Some((pilha, sel)) = instrucoes_selecionadas(c, a, b) else {
        return Vec::new();
    };
    let Some(l) = lugar(c, &pilha) else {
        return Vec::new();
    };
    if sai_do_trecho(c, sel.inicio, sel.fim) {
        return Vec::new();
    }
    let fl = fluxo(c, sel.inicio, sel.fim, l.antes);
    if fl.usa_isto && (l.classe.is_none() || l.estatico) {
        return Vec::new();
    }
    // O que sai: declarado no trecho ou alterado nele, e usado depois.
    let mut saidas: Vec<(u32, bool)> = Vec::new();
    for p in &fl.declarados {
        if usado_depois(c, *p, sel.fim) {
            saidas.push((*p, true));
        }
    }
    for p in &fl.alterados {
        if usado_depois(c, *p, sel.fim) {
            saidas.push((*p, false));
        }
    }
    if saidas.len() > 1 {
        return Vec::new();
    }
    let saida = saidas.first().copied();
    let ex = parametros(c, &fl.entradas);
    let base = if l.classe.is_some() {
        "novoMétodo"
    } else {
        "novaFunção"
    };
    let nome = c.nome_livre(base);
    let un = unidade(c.texto);
    let (ini, fim) = (sel.inicio as usize, sel.fim as usize);
    let r0 = recuo(c.texto, ini).to_string();
    let bruto = if comeca_linha(c.texto, ini) {
        &c.texto[inicio_da_linha(c.texto, ini)..fim]
    } else {
        &c.texto[ini..fim]
    };
    let mut corpo = reindentar(bruto, &r0, &un);
    let mut ret_tipo = None;
    let mut decl_saida = None;
    if let Some((p, _)) = saida {
        if let Some(d) = c.est.indice.decls.get(&p) {
            corpo.push_str(&format!("\n{un}retorna {}{FIM}", d.nome));
            ret_tipo = d.tipo.clone();
            decl_saida = Some(d);
        }
    }
    let f = format!(
        "{} {{\n{corpo}\n}}",
        cabecalho(&l, &nome, &ex.params, ret_tipo.as_ref())
    );
    let (cham, pre) = chamada(&l, &nome, &ex.args);
    let (linha, desloc) = match (saida, decl_saida) {
        (Some((_, true)), Some(d)) => {
            let kw = if d.especie == Especie::Constante {
                "const"
            } else {
                "var"
            };
            let s = format!("{kw} {} = ", d.nome);
            let n = s.len();
            (format!("{s}{cham}"), n + pre)
        }
        (Some((_, false)), Some(d)) => {
            let s = format!("{} = ", d.nome);
            let n = s.len();
            (format!("{s}{cham}"), n + pre)
        }
        _ => (cham, pre),
    };
    let linha = format!("{linha}{FIM}");
    let titulo = if l.classe.is_some() {
        "Extrair método"
    } else {
        "Extrair função"
    };
    let trocas = vec![
        Troca {
            ini,
            fim,
            novo: linha,
        },
        insercao(&l, &f),
    ];
    vec![Acao::nova(titulo, "refactor.extract", c.principal, trocas)
        .com_cursor(0, desloc, nome.len())
        .renomeando()]
}
