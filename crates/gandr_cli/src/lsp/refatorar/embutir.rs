//! Embutir variável e função (ou método) e apagar com segurança.

use std::collections::HashSet;

use gandr_diagnosticos::Span;
use gandr_semantica::FonteArg;
use gandr_sintaxe::ast::*;

use super::super::acoes::Troca;
use super::super::indice::Especie;
use super::arvore::visitar;
use super::extrair::{inicio_com_comentarios, visitar_expr};
use super::*;

// ----- variável -------------------------------------------------------------------------------

/// A instrução `var`/`const` que declara o nome em `p` (sem desestruturar).
fn declaracao<'a>(c: &Ctx<'a>, p: u32) -> Option<(&'a Instr, &'a Expr)> {
    let mut r = None;
    visitar(c.arvore, &mut |pilha| {
        if let Some(No::I(i)) = pilha.last() {
            if let InstrK::Var {
                alvo: gandr_sintaxe::ast::Alvo::Nome(d),
                valor: Some(v),
                ..
            } = &i.tipo
            {
                if d.span.inicio == p {
                    // Não pode estar dentro de um `exportar`.
                    let exportada = pilha.len() >= 2
                        && matches!(pilha[pilha.len() - 2], No::I(x) if matches!(x.tipo, InstrK::Exportar(_)));
                    if !exportada {
                        r = Some((*i, v));
                    }
                }
            }
        }
    });
    r
}

/// A expressão tem efeito (chamada, `novo`, aguardar)?
fn tem_efeito(e: &Expr) -> bool {
    let mut sim = false;
    visitar_expr(e, &mut |x| {
        if matches!(
            x.tipo,
            ExprK::Chamada { .. } | ExprK::Novo { .. } | ExprK::Aguardar(_) | ExprK::Tarefa(_)
        ) {
            sim = true;
        }
    });
    sim
}

/// Declarações dos nomes lidos numa expressão.
fn nomes_lidos(c: &Ctx, e: &Expr) -> Vec<u32> {
    let mut v = Vec::new();
    visitar_expr(e, &mut |x| {
        if let ExprK::Nome(_) = x.tipo {
            if let Some((p, _)) = c.decl_em(x.span.inicio) {
                v.push(p);
            }
        }
    });
    v
}

/// Substitui o uso `s` pelo texto `txt` (com parênteses se o lugar pedir).
fn troca_no_uso(c: &Ctx, s: Span, txt: &str, p: u8) -> Troca {
    let pilha = c.pilha_de(s);
    let pai = pilha
        .as_ref()
        .and_then(|p| p.len().checked_sub(2).map(|i| p[i]));
    Troca {
        ini: s.inicio as usize,
        fim: s.fim as usize,
        novo: no_lugar(txt, p, pai.as_ref(), s),
    }
}

pub fn acoes(c: &Ctx, a: usize) -> Vec<Acao> {
    let mut v = Vec::new();
    v.extend(variavel(c, a));
    v.extend(funcao(c, a));
    v
}

fn variavel(c: &Ctx, a: usize) -> Option<Acao> {
    let (p, d) = c.decl_em(a as u32)?;
    if !matches!(d.especie, Especie::Variavel | Especie::Constante) || d.modulo != c.principal {
        return None;
    }
    let (instr, valor) = declaracao(c, p)?;
    let usos = c.usos(p);
    if usos.is_empty() {
        return None;
    }
    let escritas = c.escritas();
    if usos.iter().any(|u| {
        escritas.contains(&u.inicio) || c.local(u.inicio).map(|x| x.0) != Some(c.principal)
    }) {
        return None;
    }
    // O que o valor lê não pode mudar até o último uso.
    let ultimo = usos.iter().map(|u| u.fim).max()?;
    let lidos: HashSet<u32> = nomes_lidos(c, valor).into_iter().collect();
    let mut mudou = false;
    visitar(c.arvore, &mut |pilha| {
        if let Some(No::I(i)) = pilha.last() {
            if let InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } = &i.tipo {
                if i.span.inicio > instr.span.fim && i.span.inicio < ultimo {
                    if let Some((q, _)) = c.decl_em(alvo.span.inicio) {
                        if lidos.contains(&q) {
                            mudou = true;
                        }
                    }
                }
            }
        }
    });
    if mudou || (usos.len() > 1 && tem_efeito(valor)) {
        return None;
    }
    let txt = c.trecho(valor.span);
    let pv = prec(valor);
    let mut trocas = vec![apagar_linhas(
        c.texto,
        instr.span.inicio as usize,
        instr.span.fim as usize,
    )];
    for u in &usos {
        trocas.push(troca_no_uso(c, *u, txt, pv));
    }
    let titulo = if d.especie == Especie::Constante {
        format!("Embutir constante `{}`", d.nome)
    } else {
        format!("Embutir variável `{}`", d.nome)
    };
    Some(Acao::nova(titulo, "refactor.inline", c.principal, trocas))
}

// ----- função ---------------------------------------------------------------------------------

/// A função (ou método) declarada em `p`, com a instrução ou o membro que a contém.
fn funcao_em<'a>(c: &Ctx<'a>, p: u32) -> Option<(&'a Funcao, Span, Option<&'a Classe>)> {
    let mut r = None;
    visitar(c.arvore, &mut |pilha| {
        if r.is_some() {
            return;
        }
        if let Some(No::F(f)) = pilha.last() {
            if f.nome.as_ref().map(|d| d.span.inicio) == Some(p) {
                match pilha.len().checked_sub(2).map(|i| pilha[i]) {
                    Some(No::I(i)) => {
                        if pilha.len() == 1
                            || matches!(pilha[pilha.len() - 2], No::I(x) if matches!(x.tipo, InstrK::Funcao(_)))
                        {
                            r = Some((*f, i.span, None));
                        }
                    }
                    Some(No::C(cl)) => {
                        if let Some(m) = cl.membros.iter().find(|m| matches!(&m.k, MembroK::Metodo { funcao, .. } if funcao.span == f.span)) {
                            r = Some((*f, m.span, Some(cl)));
                        }
                    }
                    None => r = Some((*f, f.span, None)),
                    _ => {}
                }
            }
        }
    });
    r
}

/// A expressão que a função devolve, se o corpo for só isso.
fn corpo_simples(f: &Funcao) -> Option<&Expr> {
    match &f.corpo {
        CorpoFuncao::Expr(e) => Some(e),
        CorpoFuncao::Bloco(b) => match b.instrucoes.as_slice() {
            [Instr {
                tipo: InstrK::Retorna(Some(e)),
                ..
            }] => Some(e),
            _ => None,
        },
    }
}

/// A chamada cujo nome chamado começa em `pos`, e o objeto se for `obj.m(...)`.
fn chamada_em<'a>(c: &Ctx<'a>, pos: u32) -> Option<(&'a Expr, Option<&'a Expr>, Vec<No<'a>>)> {
    let mut r = None;
    visitar(c.arvore, &mut |pilha| {
        if r.is_some() {
            return;
        }
        if let Some(No::E(e)) = pilha.last() {
            if let ExprK::Chamada { funcao, .. } = &e.tipo {
                match &funcao.tipo {
                    ExprK::Nome(_) if funcao.span.inicio == pos => {
                        r = Some((*e, None, pilha.to_vec()))
                    }
                    ExprK::Membro {
                        objeto, span_nome, ..
                    } if span_nome.inicio == pos => r = Some((*e, Some(&**objeto), pilha.to_vec())),
                    _ => {}
                }
            }
        }
    });
    r
}

/// O texto da expressão do corpo com os parâmetros trocados pelos argumentos.
fn embutida(
    c: &Ctx,
    f: &Funcao,
    corpo: &Expr,
    chamada: &Expr,
    objeto: Option<&Expr>,
) -> Option<String> {
    let ExprK::Chamada { args, .. } = &chamada.tipo else {
        return None;
    };
    let vazio = Vec::new();
    let ordem = match c.analise?.args.get(&chamada.id) {
        Some(o) => o,
        None if parametros(f).is_empty() => &vazio,
        None => return None,
    };
    if parametros(f).iter().any(|p| p.variadico) || ordem.len() != parametros(f).len() {
        return None;
    }
    let mut trocas: Vec<Troca> = Vec::new();
    let base = corpo.span.inicio as usize;
    for (k, p) in parametros(f).iter().enumerate() {
        let (txt, pa, efeito) = match ordem[k] {
            FonteArg::Arg(i) => {
                let a = &args.get(i)?.valor;
                (c.trecho(a.span).to_string(), prec(a), tem_efeito(a))
            }
            FonteArg::Ausente => {
                let d = p.padrao.as_ref()?;
                (c.trecho(d.span).to_string(), prec(d), tem_efeito(d))
            }
        };
        let atom = pa == 15;
        let usos: Vec<Span> = c
            .usos(p.decl.span.inicio)
            .into_iter()
            .filter(|u| u.inicio >= corpo.span.inicio && u.fim <= corpo.span.fim)
            .collect();
        let simples = matches!(txt.trim().chars().next(), Some(ch) if ch.is_alphanumeric() || ch == '"' || ch == '_')
            && atom
            && !efeito;
        if usos.len() > 1 && !simples || usos.is_empty() && efeito {
            return None;
        }
        for u in usos {
            let pilha = c.pilha_de(u);
            let pai = pilha
                .as_ref()
                .and_then(|p| p.len().checked_sub(2).map(|i| p[i]));
            trocas.push(Troca {
                ini: u.inicio as usize - base,
                fim: u.fim as usize - base,
                novo: no_lugar(&txt, pa, pai.as_ref(), u),
            });
        }
    }
    // `isto` no corpo vira o objeto da chamada.
    let mut isto = Vec::new();
    visitar_expr(corpo, &mut |x| {
        if matches!(&x.tipo, ExprK::Nome(n) if n == "isto") || matches!(x.tipo, ExprK::Super { .. })
        {
            isto.push(x);
        }
    });
    if !isto.is_empty() {
        let obj = objeto?;
        if isto.iter().any(|x| matches!(x.tipo, ExprK::Super { .. })) {
            return None;
        }
        let otxt = c.trecho(obj.span).to_string();
        if isto.len() > 1 && !atomica(obj) || tem_efeito(obj) && isto.len() > 1 {
            return None;
        }
        for x in isto {
            trocas.push(Troca {
                ini: x.span.inicio as usize - base,
                fim: x.span.fim as usize - base,
                novo: if atomica(obj) {
                    otxt.clone()
                } else {
                    format!("({otxt})")
                },
            });
        }
    }
    Some(aplicar(c.trecho(corpo.span), &trocas))
}

fn funcao(c: &Ctx, a: usize) -> Vec<Acao> {
    let Some((p, d)) = c.decl_em(a as u32) else {
        return Vec::new();
    };
    if !matches!(d.especie, Especie::Funcao | Especie::Metodo) || d.modulo != c.principal {
        return Vec::new();
    }
    let Some((f, inteiro, classe)) = funcao_em(c, p) else {
        return Vec::new();
    };
    let Some(corpo) = corpo_simples(f) else {
        return Vec::new();
    };
    let usos = c.usos(p);
    // Cada uso tem de ser uma chamada neste arquivo.
    let mut chamadas = Vec::new();
    for u in &usos {
        let Some((ch, obj, pilha)) = chamada_em(c, u.inicio) else {
            return Vec::new();
        };
        // Método chamado de fora da classe com `isto` no corpo pode perder o acesso.
        if let Some(cl) = classe {
            let dentro = ch.span.inicio >= cl.span.inicio && ch.span.fim <= cl.span.fim;
            let usa_isto = c.trecho(corpo.span).contains("isto");
            if usa_isto && !dentro {
                return Vec::new();
            }
            if obj.is_none() {
                return Vec::new();
            }
        }
        let Some(txt) = embutida(c, f, corpo, ch, obj) else {
            return Vec::new();
        };
        let pai = pilha.len().checked_sub(2).map(|i| pilha[i]);
        chamadas.push(Troca {
            ini: ch.span.inicio as usize,
            fim: ch.span.fim as usize,
            novo: no_lugar(&txt, prec(corpo), pai.as_ref(), ch.span),
        });
    }
    if chamadas.is_empty() {
        return Vec::new();
    }
    let especie = if classe.is_some() {
        "método"
    } else {
        "função"
    };
    let mut v = Vec::new();
    // Só esta chamada (o cursor está numa delas).
    if let Some(k) = usos
        .iter()
        .position(|u| (u.inicio as usize) <= a && a <= u.fim as usize)
    {
        v.push(Acao::nova(
            format!("Embutir {especie} `{}` nesta chamada", d.nome),
            "refactor.inline",
            c.principal,
            vec![chamadas[k].clone()],
        ));
    }
    let ini = inicio_com_comentarios(c, inteiro.inicio as usize);
    let mut todas = chamadas;
    todas.push(apagar_linhas(c.texto, ini, inteiro.fim as usize));
    v.push(Acao::nova(
        format!(
            "Embutir {especie} `{}` em todas as chamadas e apagar",
            d.nome
        ),
        "refactor.inline",
        c.principal,
        todas,
    ));
    v
}

// ----- apagar com segurança -------------------------------------------------------------------

/// Métodos que a linguagem chama sozinha (não podem sumir só por não terem uso escrito).
const ESPECIAIS: &[&str] = &[
    "paraTexto",
    "comparar",
    "iterador",
    "temProximo",
    "proximo",
    "finalizar",
    "dispersao",
    "igual",
    "principal",
    "main",
];

pub fn apagar(c: &Ctx, a: usize) -> Vec<Acao> {
    let Some((p, d)) = c.decl_em(a as u32) else {
        return Vec::new();
    };
    if d.modulo != c.principal || !c.usos(p).is_empty() {
        return Vec::new();
    }
    // Só no nome da declaração.
    if !(d.span.inicio as usize <= a && a <= d.span.fim as usize) {
        return Vec::new();
    }
    let mut trocas: Vec<(usize, Vec<Troca>)> = Vec::new();
    match d.especie {
        Especie::Variavel | Especie::Constante => {
            let mut achou = None;
            visitar(c.arvore, &mut |pilha| {
                if let Some(No::I(i)) = pilha.last() {
                    if let InstrK::Var {
                        alvo: gandr_sintaxe::ast::Alvo::Nome(n),
                        valor,
                        ..
                    } = &i.tipo
                    {
                        if n.span.inicio == p && !pilha.is_empty() {
                            let dentro_exportar = pilha.len() >= 2
                                && matches!(pilha[pilha.len() - 2], No::I(x) if matches!(x.tipo, InstrK::Exportar(_)));
                            if !dentro_exportar {
                                achou = Some((*i, valor.as_ref()));
                            }
                        }
                    }
                }
            });
            let Some((i, valor)) = achou else {
                return Vec::new();
            };
            let t = match valor {
                Some(v) if tem_efeito(v) => Troca {
                    ini: i.span.inicio as usize,
                    fim: i.span.fim as usize,
                    novo: c.trecho(v.span).to_string(),
                },
                _ => apagar_linhas(c.texto, i.span.inicio as usize, i.span.fim as usize),
            };
            trocas.push((c.principal, vec![t]));
        }
        Especie::Funcao | Especie::Metodo => {
            if ESPECIAIS.contains(&d.nome.as_str()) {
                return Vec::new();
            }
            let Some((f, inteiro, classe)) = funcao_em(c, p) else {
                return Vec::new();
            };
            if !f.decoradores.is_empty() {
                return Vec::new();
            }
            // Um método com o mesmo nome noutra classe pode ser uma sobrescrita.
            if classe.is_some()
                && c.est
                    .indice
                    .decls
                    .values()
                    .filter(|x| x.especie == Especie::Metodo && x.nome == d.nome)
                    .count()
                    > 1
            {
                return Vec::new();
            }
            let ini = inicio_com_comentarios(c, inteiro.inicio as usize);
            trocas.push((
                c.principal,
                vec![apagar_linhas(c.texto, ini, inteiro.fim as usize)],
            ));
        }
        Especie::Classe(_) => {
            let mut achou = None;
            visitar(c.arvore, &mut |pilha| {
                if let (1, Some(No::I(i))) = (pilha.len(), pilha.last()) {
                    if let InstrK::Classe(cl) = &i.tipo {
                        if cl.nome.span.inicio == p {
                            achou = Some(i.span);
                        }
                    }
                }
            });
            let Some(s) = achou else {
                return Vec::new();
            };
            let ini = inicio_com_comentarios(c, s.inicio as usize);
            trocas.push((
                c.principal,
                vec![apagar_linhas(c.texto, ini, s.fim as usize)],
            ));
        }
        Especie::Campo => {
            let mut achou = None;
            visitar(c.arvore, &mut |pilha| {
                if let Some(No::C(cl)) = pilha.last() {
                    for m in &cl.membros {
                        if let MembroK::Campo { decl, .. } = &m.k {
                            if decl.span.inicio == p {
                                achou = Some(m.span);
                            }
                        }
                    }
                }
            });
            let Some(s) = achou else {
                return Vec::new();
            };
            trocas.push((
                c.principal,
                vec![apagar_linhas(c.texto, s.inicio as usize, s.fim as usize)],
            ));
        }
        Especie::Parametro => {
            let Some(t) = parametro(c, p) else {
                return Vec::new();
            };
            trocas = t;
        }
        _ => return Vec::new(),
    }
    let mut acao = Acao::nova(
        format!("Apagar `{}` com segurança", d.nome),
        "refactor.rewrite",
        c.principal,
        Vec::new(),
    );
    acao.trocas = trocas;
    vec![acao]
}

/// Troca que tira o item `k` de uma lista separada por vírgulas (com a vírgula).
pub fn tirar_da_lista(texto: &str, spans: &[Span], k: usize) -> Troca {
    let s = spans[k];
    if spans.len() == 1 {
        return Troca {
            ini: s.inicio as usize,
            fim: s.fim as usize,
            novo: String::new(),
        };
    }
    if k + 1 < spans.len() {
        Troca {
            ini: s.inicio as usize,
            fim: spans[k + 1].inicio as usize,
            novo: String::new(),
        }
    } else {
        let _ = texto;
        Troca {
            ini: spans[k - 1].fim as usize,
            fim: s.fim as usize,
            novo: String::new(),
        }
    }
}

/// Trecho inteiro de um parâmetro (do nome ao fim do valor padrão ou do tipo).
pub fn trecho_do_parametro(c: &Ctx, p: &Param) -> Span {
    let mut fim = p.decl.span.fim;
    if let Some(t) = &p.tipo {
        fim = fim.max(t.span().fim);
    }
    if let Some(d) = &p.padrao {
        fim = fim.max(d.span.fim);
    }
    let mut ini = p.decl.span.inicio;
    // `...nome`
    let antes = &c.texto[..ini as usize];
    if p.variadico && antes.ends_with("...") {
        ini -= 3;
    }
    Span { inicio: ini, fim }
}

/// Tira um parâmetro sem uso e o argumento dele em cada chamada.
fn parametro(c: &Ctx, p: u32) -> Option<Vec<(usize, Vec<Troca>)>> {
    let mut achou = None;
    visitar(c.arvore, &mut |pilha| {
        if let Some(No::F(f)) = pilha.last() {
            if let Some(k) = parametros(f).iter().position(|x| x.decl.span.inicio == p) {
                achou = Some((*f, k));
            }
        }
    });
    let (f, k) = achou?;
    let nome_f = f.nome.as_ref()?;
    if parametros(f)[k].variadico {
        return None;
    }
    let spans: Vec<Span> = parametros(f)
        .iter()
        .map(|x| trecho_do_parametro(c, x))
        .collect();
    let mut por_modulo: Vec<(usize, Vec<Troca>)> =
        vec![(c.principal, vec![tirar_da_lista(c.texto, &spans, k)])];
    for (m, t) in remover_argumento_nas_chamadas(c, nome_f.span.inicio, k)? {
        match por_modulo.iter_mut().find(|x| x.0 == m) {
            Some(x) => x.1.push(t),
            None => por_modulo.push((m, vec![t])),
        }
    }
    Some(por_modulo)
}

/// Em cada chamada da função `decl`, tira o argumento do parâmetro `k` (todas no arquivo aberto).
fn remover_argumento_nas_chamadas(c: &Ctx, decl: u32, k: usize) -> Option<Vec<(usize, Troca)>> {
    let mut v = Vec::new();
    for u in c.usos(decl) {
        if c.local(u.inicio).map(|x| x.0) != Some(c.principal) {
            return None;
        }
        let (ch, _, _) = chamada_em(c, u.inicio)?;
        let ExprK::Chamada { args, .. } = &ch.tipo else {
            return None;
        };
        let ordem = c.analise?.args.get(&ch.id)?;
        if let Some(FonteArg::Arg(i)) = ordem.get(k) {
            let a = args.get(*i)?;
            if tem_efeito(&a.valor) {
                return None;
            }
            let spans: Vec<Span> = args
                .iter()
                .map(|x| Span {
                    inicio: x
                        .nome
                        .as_ref()
                        .map(|n| n.1.inicio)
                        .unwrap_or(x.valor.span.inicio),
                    fim: x.valor.span.fim,
                })
                .collect();
            v.push((c.principal, tirar_da_lista(c.texto, &spans, *i)));
        }
    }
    Some(v)
}
