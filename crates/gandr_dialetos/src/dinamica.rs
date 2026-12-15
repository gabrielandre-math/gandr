//! Expressões dos dialetos dinâmicos menores (Prisma, Tenda e Guarani),
//! que produzem a árvore da outra linguagem (`compat::Ex`) e usam o emissor dela.
//!
//! A precedência segue a da outra linguagem (lógicos, comparação, soma,
//! multiplicação, unários, potência). O que muda de um dialeto para outro
//! fica num [`Perfil`].

use crate::cursor::{Cursor, Falha, R};
use crate::compat::{ex, juntar, Ex, ExK, ParamD, St, StK};
use crate::lexico::TokK;

pub struct Perfil {
    /// `a .. b` junta dois valores como texto (Prisma).
    pub concatenacao: bool,
    /// `#x` é o tamanho de `x` (Prisma).
    pub tamanho: bool,
    /// `cond ? a ou b` é o valor condicional (Prisma).
    pub ternario_ou: bool,
    /// `lista tem x` pergunta se `x` está na lista (Tenda).
    pub tem: bool,
    /// Palavras que não podem começar um valor (fins de bloco e afins).
    pub reservadas: &'static [&'static str],
}

fn bin(op: &'static str, a: Ex, b: Ex) -> Ex {
    let s = juntar(a.span, b.span);
    ex(ExK::Binaria(op, Box::new(a), Box::new(b)), s)
}

fn nome(n: &str, a: &Ex) -> Ex {
    ex(ExK::Nome(n.into()), a.span)
}

/// `texto(x)`, a menos que `x` já seja um texto literal.
fn como_texto(a: Ex) -> Ex {
    if matches!(a.k, ExK::Texto(_)) {
        return a;
    }
    let f = nome("texto", &a);
    let s = a.span;
    ex(ExK::Chamada(Box::new(f), vec![a]), s)
}

pub fn expressao(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let a = ou(c, p)?;
    if p.ternario_ou && c.op("?") {
        c.avancar();
        let sim = e_logico(c, p)?;
        c.esperar("ou", "ou")?;
        let nao = expressao(c, p)?;
        let s = juntar(a.span, nao.span);
        return Ok(ex(
            ExK::Ternario(Box::new(a), Box::new(sim), Box::new(nao)),
            s,
        ));
    }
    Ok(a)
}

fn ou(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let mut a = e_logico(c, p)?;
    while c.aceitar("ou") || c.aceitar_op("||") {
        c.pular_nl();
        let b = e_logico(c, p)?;
        a = bin("ou", a, b);
    }
    Ok(a)
}

fn e_logico(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let mut a = nao(c, p)?;
    while c.aceitar("e") || c.aceitar_op("&&") {
        c.pular_nl();
        let b = nao(c, p)?;
        a = bin("e", a, b);
    }
    Ok(a)
}

fn nao(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let span = c.span();
    if c.aceitar("nao") || c.aceitar_op("!") {
        let a = nao(c, p)?;
        let s = juntar(span, a.span);
        return Ok(ex(ExK::Unaria("não", Box::new(a)), s));
    }
    comparacao(c, p)
}

fn comparacao(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let mut a = concatenacao(c, p)?;
    loop {
        let op = if c.op("==") {
            "=="
        } else if c.op("!=") || c.op("~=") {
            "!="
        } else if c.op("<=") {
            "<="
        } else if c.op(">=") {
            ">="
        } else if c.op("<") {
            "<"
        } else if c.op(">") {
            ">"
        } else if p.tem && c.eh("tem") {
            c.avancar();
            let b = concatenacao(c, p)?;
            // `lista tem x` é `x em lista`
            a = bin("em", b, a);
            continue;
        } else {
            break;
        };
        c.avancar();
        let b = concatenacao(c, p)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn concatenacao(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let a = aditiva(c, p)?;
    if p.concatenacao && c.op("..") {
        c.avancar();
        let b = concatenacao(c, p)?;
        return Ok(bin("+", como_texto(a), como_texto(b)));
    }
    Ok(a)
}

fn aditiva(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let mut a = multiplicativa(c, p)?;
    loop {
        let op = if c.op("+") {
            "+"
        } else if c.op("-") {
            "-"
        } else {
            break;
        };
        c.avancar();
        let b = multiplicativa(c, p)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn multiplicativa(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let mut a = unaria(c, p)?;
    loop {
        let op = if c.op("*") {
            "*"
        } else if c.op("/.") || c.op("\\") {
            "\\"
        } else if c.op("/") {
            "/"
        } else if c.op("%") {
            "%"
        } else {
            break;
        };
        c.avancar();
        let b = unaria(c, p)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn unaria(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let span = c.span();
    let op = if c.op("-") {
        "-"
    } else if c.op("+") {
        "+"
    } else if p.tamanho && c.op("#") {
        c.avancar();
        let a = unaria(c, p)?;
        let s = juntar(span, a.span);
        let f = ex(ExK::Nome("tamanho".into()), span);
        return Ok(ex(ExK::Chamada(Box::new(f), vec![a]), s));
    } else {
        return potencia(c, p);
    };
    c.avancar();
    let a = unaria(c, p)?;
    let s = juntar(span, a.span);
    Ok(ex(ExK::Unaria(op, Box::new(a)), s))
}

fn potencia(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let a = posfixa(c, p)?;
    if c.aceitar_op("^") || c.aceitar_op("**") {
        let b = unaria(c, p)?;
        return Ok(bin("**", a, b));
    }
    Ok(a)
}

pub fn argumentos(c: &mut Cursor, p: &Perfil) -> R<(Vec<Ex>, gandr_diagnosticos::Span)> {
    c.esperar_op("(")?;
    let mut args = Vec::new();
    c.pular_nl();
    if !c.op(")") {
        args.push(expressao(c, p)?);
        c.pular_nl();
        while c.aceitar_op(",") {
            c.pular_nl();
            args.push(expressao(c, p)?);
            c.pular_nl();
        }
    }
    let fim = c.esperar_op(")")?;
    Ok((args, fim.span))
}

pub fn posfixa(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let mut a = primaria(c, p)?;
    loop {
        if c.op("(") {
            let (args, fim) = argumentos(c, p)?;
            let s = juntar(a.span, fim);
            a = ex(ExK::Chamada(Box::new(a), args), s);
        } else if c.op("[") {
            c.avancar();
            let i = expressao(c, p)?;
            let fim = c.esperar_op("]")?;
            let s = juntar(a.span, fim.span);
            a = ex(ExK::Indice(Box::new(a), Box::new(i)), s);
        } else if c.op(".") && matches!(c.ver(1).k, TokK::Nome(_)) {
            c.avancar();
            let (n, sn) = c.nome()?;
            let s = juntar(a.span, sn);
            a = ex(ExK::Membro(Box::new(a), n), s);
        } else {
            break;
        }
    }
    Ok(a)
}

fn primaria(c: &mut Cursor, p: &Perfil) -> R<Ex> {
    let t = c.tok().clone();
    let span = t.span;
    match &t.k {
        TokK::Inteiro(n) | TokK::Real(n) => {
            c.avancar();
            Ok(ex(ExK::Numero(n.clone()), span))
        }
        TokK::Texto(s) | TokK::Caractere(s) => {
            c.avancar();
            Ok(ex(ExK::Texto(s.clone()), span))
        }
        TokK::Op("(") => {
            c.avancar();
            c.pular_nl();
            let e = expressao(c, p)?;
            c.pular_nl();
            c.esperar_op(")")?;
            Ok(e)
        }
        TokK::Op("[") => {
            c.avancar();
            let mut itens = Vec::new();
            c.pular_nl();
            while !c.op("]") {
                itens.push(expressao(c, p)?);
                c.pular_nl();
                if !c.aceitar_op(",") {
                    break;
                }
                c.pular_nl();
            }
            let fim = c.esperar_op("]")?;
            Ok(ex(ExK::Vetor(itens), juntar(span, fim.span)))
        }
        TokK::Op("{") => {
            c.avancar();
            let mut pares = Vec::new();
            c.pular_nl();
            while !c.op("}") {
                // `{nome: valor}` usa o nome como chave de texto
                let k = match &c.tok().k {
                    TokK::Nome(n) if c.ver(1).eh_op(":") => {
                        let k = ex(ExK::Texto(n.clone()), c.span());
                        c.avancar();
                        k
                    }
                    _ => expressao(c, p)?,
                };
                c.esperar_op(":")?;
                c.pular_nl();
                let v = expressao(c, p)?;
                pares.push((k, v));
                c.pular_nl();
                if !c.aceitar_op(",") {
                    break;
                }
                c.pular_nl();
            }
            let fim = c.esperar_op("}")?;
            Ok(ex(ExK::Dicionario(pares), juntar(span, fim.span)))
        }
        TokK::Nome(_) if c.eh_algum(p.reservadas) => Err(c.esperava("um valor")),
        TokK::Nome(n) => {
            let k = gandr_diagnosticos::sem_acentos(n).to_lowercase();
            let e = match k.as_str() {
                "verdadeiro" => ExK::Logico(true),
                "falso" => ExK::Logico(false),
                "nulo" | "nada" => ExK::Nulo,
                _ => ExK::Nome(n.clone()),
            };
            c.avancar();
            Ok(ex(e, span))
        }
        _ => Err(c.esperava("um valor")),
    }
}

/// Atribuição (`x = 1`, `x += 2`, `v[i] = 3`) ou expressão solta (`f(x)`).
pub fn simples(c: &mut Cursor, p: &Perfil) -> R<St> {
    let linha = c.linha();
    let span = c.span();
    let st = |k: StK| St { k, linha, span };
    let e = expressao(c, p)?;
    for (o, b) in [
        ("=", ""),
        ("+=", "+"),
        ("-=", "-"),
        ("*=", "*"),
        ("/=", "/"),
        ("%=", "%"),
    ] {
        if c.aceitar_op(o) {
            if !matches!(e.k, ExK::Nome(_) | ExK::Indice(..) | ExK::Membro(..)) {
                c.erro(
                    "E1504",
                    "não dá para atribuir a esta expressão",
                    e.span,
                    "alvo inválido",
                );
                return Err(Falha);
            }
            let v = expressao(c, p)?;
            return Ok(st(StK::Atrib(e, b, v)));
        }
    }
    if !matches!(e.k, ExK::Chamada(..)) {
        c.erro(
            "E1504",
            "este valor está sozinho na linha e não faz nada",
            e.span,
            "esperava uma atribuição ou uma chamada",
        );
        return Err(Falha);
    }
    Ok(st(StK::Expr(e)))
}

/// Parâmetros de uma função: `(a, b)`.
pub fn parametros(c: &mut Cursor) -> R<Vec<ParamD>> {
    c.esperar_op("(")?;
    let mut v = Vec::new();
    while !c.op(")") {
        let (nome, _) = c.nome()?;
        v.push(ParamD { nome, padrao: None });
        if !c.aceitar_op(",") {
            break;
        }
    }
    c.esperar_op(")")?;
    Ok(v)
}

/// Recurso do dialeto que o tradutor não leva para o Gandr.
pub fn nao_traduzido(c: &mut Cursor, o_que: &str) -> Falha {
    let s = c.span();
    c.erro(
        "E1506",
        format!("{o_que} ainda não é traduzido para Gandr"),
        s,
        "recurso não suportado",
    );
    Falha
}
