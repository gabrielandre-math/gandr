//! Percorre a árvore do programa e mostra cada instrução, expressão e função
//! a quem pede, com o nível de funções em volta (0 no topo do programa).

use gandr_sintaxe::ast::*;

/// Um pedaço da árvore.
#[derive(Clone, Copy)]
pub(crate) enum No<'x> {
    Instr(&'x Instr),
    Expr(&'x Expr),
    /// Uma função (nomeada, anônima ou método); o corpo vem depois, um nível acima.
    Funcao(&'x Funcao),
}

pub(crate) fn instrs<'x>(v: &'x [Instr], nivel: usize, f: &mut dyn FnMut(No<'x>, usize)) {
    for i in v {
        instr(i, nivel, f);
    }
}

fn bloco<'x>(b: &'x Bloco, nivel: usize, f: &mut dyn FnMut(No<'x>, usize)) {
    instrs(&b.instrucoes, nivel, f);
}

pub(crate) fn funcao<'x>(func: &'x Funcao, nivel: usize, f: &mut dyn FnMut(No<'x>, usize)) {
    f(No::Funcao(func), nivel);
    for p in &func.params {
        if let Some(e) = &p.padrao {
            expr(e, nivel, f);
        }
    }
    match &func.corpo {
        CorpoFuncao::Bloco(b) => bloco(b, nivel + 1, f),
        CorpoFuncao::Expr(e) => expr(e, nivel + 1, f),
    }
}

fn alvo_exprs<'x>(_a: &'x Alvo, _nivel: usize, _f: &mut dyn FnMut(No<'x>, usize)) {}

pub(crate) fn instr<'x>(i: &'x Instr, nivel: usize, f: &mut dyn FnMut(No<'x>, usize)) {
    f(No::Instr(i), nivel);
    match &i.tipo {
        InstrK::Var { valor, alvo, .. } => {
            alvo_exprs(alvo, nivel, f);
            if let Some(v) = valor {
                expr(v, nivel, f);
            }
        }
        InstrK::Funcao(func) => funcao(func, nivel, f),
        InstrK::Expr(e) => expr(e, nivel, f),
        InstrK::Atribuicao { alvo, valor, .. } => {
            expr(alvo, nivel, f);
            expr(valor, nivel, f);
        }
        InstrK::Incremento { alvo, .. } => expr(alvo, nivel, f),
        InstrK::Se { cond, entao, senao } => {
            expr(cond, nivel, f);
            bloco(entao, nivel, f);
            if let Some(s) = senao {
                instr(s, nivel, f);
            }
        }
        InstrK::Enquanto { cond, corpo, .. } => {
            expr(cond, nivel, f);
            bloco(corpo, nivel, f);
        }
        InstrK::Fazer { corpo, cond, .. } | InstrK::Repita { corpo, cond, .. } => {
            bloco(corpo, nivel, f);
            expr(cond, nivel, f);
        }
        InstrK::ParaNumerico {
            inicio,
            fim,
            passo,
            corpo,
            ..
        } => {
            expr(inicio, nivel, f);
            expr(fim, nivel, f);
            if let Some(p) = passo {
                expr(p, nivel, f);
            }
            bloco(corpo, nivel, f);
        }
        InstrK::ParaCada {
            iteravel, corpo, ..
        } => {
            expr(iteravel, nivel, f);
            bloco(corpo, nivel, f);
        }
        InstrK::ParaC {
            inicio,
            cond,
            passo,
            corpo,
            ..
        } => {
            if let Some(x) = inicio {
                instr(x, nivel, f);
            }
            if let Some(c) = cond {
                expr(c, nivel, f);
            }
            if let Some(p) = passo {
                instr(p, nivel, f);
            }
            bloco(corpo, nivel, f);
        }
        InstrK::Escolha {
            valor,
            casos,
            padrao,
        } => {
            expr(valor, nivel, f);
            for c in casos {
                for p in &c.padroes {
                    padrao_caso(p, nivel, f);
                }
                if let Some(g) = &c.guarda {
                    expr(g, nivel, f);
                }
                bloco(&c.corpo, nivel, f);
            }
            if let Some(b) = padrao {
                bloco(b, nivel, f);
            }
        }
        InstrK::Retorna(Some(e)) | InstrK::Falhar(e) => expr(e, nivel, f),
        InstrK::SustarValor { valor, .. } => expr(valor, nivel, f),
        InstrK::Assercao { cond, mensagem } => {
            expr(cond, nivel, f);
            if let Some(m) = mensagem {
                expr(m, nivel, f);
            }
        }
        InstrK::Bloco(b) => bloco(b, nivel, f),
        InstrK::Classe(c) => {
            for m in &c.membros {
                match &m.k {
                    MembroK::Campo { valor: Some(v), .. } => expr(v, nivel + 1, f),
                    MembroK::Metodo { funcao: func, .. } => funcao(func, nivel, f),
                    _ => {}
                }
            }
        }
        InstrK::Tente {
            corpo,
            pegues,
            senao,
            finalmente,
        } => {
            bloco(corpo, nivel, f);
            for p in pegues {
                if let Some(x) = &p.filtro {
                    expr(x, nivel, f);
                }
                bloco(&p.corpo, nivel, f);
            }
            if let Some(b) = senao {
                bloco(b, nivel, f);
            }
            if let Some(b) = finalmente {
                bloco(b, nivel, f);
            }
        }
        InstrK::Tendo { valor, corpo, .. } => {
            expr(valor, nivel, f);
            bloco(corpo, nivel, f);
        }
        InstrK::Exportar(i) => instr(i, nivel, f),
        InstrK::SeVar {
            padrao: p,
            valor,
            entao,
            senao,
        } => {
            padrao_(p, nivel, f);
            expr(valor, nivel, f);
            bloco(entao, nivel, f);
            if let Some(s) = senao {
                instr(s, nivel, f);
            }
        }
        InstrK::EnquantoVar {
            padrao: p,
            valor,
            corpo,
            ..
        } => {
            padrao_(p, nivel, f);
            expr(valor, nivel, f);
            bloco(corpo, nivel, f);
        }
        InstrK::Externo(x) => {
            for func in &x.funcoes {
                funcao(func, nivel, f);
            }
        }
        _ => {}
    }
}

fn padrao_caso<'x>(p: &'x PadraoCaso, nivel: usize, f: &mut dyn FnMut(No<'x>, usize)) {
    match p {
        PadraoCaso::Valor(e) => expr(e, nivel, f),
        PadraoCaso::Intervalo { inicio, fim, .. } => {
            expr(inicio, nivel, f);
            expr(fim, nivel, f);
        }
        PadraoCaso::Completo(p) => padrao_(p, nivel, f),
        PadraoCaso::Variante { .. } => {}
    }
}

fn padrao_<'x>(p: &'x Padrao, nivel: usize, f: &mut dyn FnMut(No<'x>, usize)) {
    match p {
        Padrao::Valor(e) => expr(e, nivel, f),
        Padrao::Construtor { campos, .. } => {
            for c in campos {
                padrao_(&c.padrao, nivel, f);
            }
        }
        Padrao::Tupla(v, _) | Padrao::Alternativas(v, _) => {
            for x in v {
                padrao_(x, nivel, f);
            }
        }
        Padrao::Vetor { itens, .. } => {
            for x in itens {
                padrao_(x, nivel, f);
            }
        }
        Padrao::Intervalo { inicio, fim, .. } => {
            expr(inicio, nivel, f);
            expr(fim, nivel, f);
        }
        _ => {}
    }
}

pub(crate) fn expr<'x>(e: &'x Expr, nivel: usize, f: &mut dyn FnMut(No<'x>, usize)) {
    f(No::Expr(e), nivel);
    match &e.tipo {
        ExprK::Interpolacao(partes) => {
            for p in partes {
                if let ParteInterp::Expr { expr: x, .. } = p {
                    expr(x, nivel, f);
                }
            }
        }
        ExprK::Vetor(v) | ExprK::Tupla(v) | ExprK::Conjunto(v) => {
            for x in v {
                expr(x, nivel, f);
            }
        }
        ExprK::Dicionario(v) => {
            for (k, x) in v {
                expr(k, nivel, f);
                expr(x, nivel, f);
            }
        }
        ExprK::Unaria(_, x)
        | ExprK::CampoTupla(x, _)
        | ExprK::Desembrulhar(x)
        | ExprK::TipoDe(x)
        | ExprK::ImportarDinamico(x)
        | ExprK::Tarefa(x)
        | ExprK::Aguardar(x) => expr(x, nivel, f),
        ExprK::Binaria(_, a, b) | ExprK::Logica(_, a, b) | ExprK::Coalescencia(a, b) => {
            expr(a, nivel, f);
            expr(b, nivel, f);
        }
        ExprK::Indice(a, b) => {
            expr(a, nivel, f);
            expr(b, nivel, f);
        }
        ExprK::Comparacao(a, resto) => {
            expr(a, nivel, f);
            for (_, x, _) in resto {
                expr(x, nivel, f);
            }
        }
        ExprK::Ternario(a, b, c) => {
            expr(a, nivel, f);
            expr(b, nivel, f);
            expr(c, nivel, f);
        }
        ExprK::Chamada { funcao: g, args } => {
            expr(g, nivel, f);
            for a in args {
                expr(&a.valor, nivel, f);
            }
        }
        ExprK::Novo { args, .. } => {
            for a in args {
                expr(&a.valor, nivel, f);
            }
        }
        ExprK::Membro { objeto, .. } => expr(objeto, nivel, f),
        ExprK::Fatia {
            objeto,
            inicio,
            fim,
            passo,
        } => {
            expr(objeto, nivel, f);
            for x in [inicio, fim, passo].into_iter().flatten() {
                expr(x, nivel, f);
            }
        }
        ExprK::Seguro { objeto, corpo } => {
            expr(objeto, nivel, f);
            expr(corpo, nivel, f);
        }
        ExprK::Lambda(func) => funcao(func, nivel, f),
        ExprK::Intervalo {
            inicio, fim, passo, ..
        } => {
            expr(inicio, nivel, f);
            expr(fim, nivel, f);
            if let Some(p) = passo {
                expr(p, nivel, f);
            }
        }
        ExprK::Compreensao(c) => {
            // as cláusulas viram funções anônimas no Java e no C#
            for cl in &c.clausulas {
                match cl {
                    Clausula::Para { iteravel, .. } => expr(iteravel, nivel + 1, f),
                    Clausula::Se(x) => expr(x, nivel + 1, f),
                }
            }
            expr(&c.elemento, nivel + 1, f);
            if let Some(v) = &c.valor {
                expr(v, nivel + 1, f);
            }
        }
        ExprK::Laco { laco, senao } => {
            instr(laco, nivel + 1, f);
            if let Some(s) = senao {
                expr(s, nivel + 1, f);
            }
        }
        ExprK::Eh { valor, .. } => expr(valor, nivel, f),
        _ => {}
    }
}
