//! Expressões dos dialetos imperativos clássicos (Calango, Mapler,
//! Portugol IPT e BIRL), que produzem a árvore comum de `arvore.rs`.
//!
//! Os quatro têm a mesma precedência (lógicos, comparação, soma,
//! multiplicação, potência, unários) e diferem só na grafia de alguns
//! operadores, descrita num [`Perfil`].

use crate::arvore::*;
use crate::cursor::{Cursor, R};
use crate::lexico::{self, TokK};
use gandr_diagnosticos::Span;

pub struct Perfil {
    /// Operadores de igualdade (`=`, `==`).
    pub igual: &'static [&'static str],
    /// Operadores de diferença (`<>`, `!=`, `=/=`).
    pub diferente: &'static [&'static str],
    /// Aceita `&&`, `||` e `!` além de `e`, `ou` e `não`.
    pub logicos_c: bool,
    /// Palavras que não podem começar um valor (fins de bloco e afins).
    pub reservadas: &'static [&'static str],
    /// Palavra que pode anteceder uma chamada de função dentro de um
    /// valor e é só pulada (a `AJUDA O MALUCO TA DOENTE` do BIRL).
    pub prefixo_chamada: Option<&'static str>,
}

fn bin(op: Bin, a: Expr, b: Expr) -> Expr {
    let span = Span {
        inicio: a.span.inicio,
        fim: b.span.fim,
    };
    let linha = a.linha;
    Expr::novo(ExprK::Binaria(op, Box::new(a), Box::new(b)), span, linha)
}

fn algum_op(c: &Cursor, ops: &[&str]) -> bool {
    ops.iter().any(|o| c.op(o))
}

pub fn expressao(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    let mut a = e_logico(c, p)?;
    loop {
        let op = if c.eh("ou") || (p.logicos_c && c.op("||")) {
            Bin::Ou
        } else if c.eh("xou") {
            Bin::Xou
        } else {
            break;
        };
        c.avancar();
        let b = e_logico(c, p)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn e_logico(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    let mut a = nao(c, p)?;
    while c.eh("e") || (p.logicos_c && c.op("&&")) {
        c.avancar();
        let b = nao(c, p)?;
        a = bin(Bin::E, a, b);
    }
    Ok(a)
}

fn nao(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    if c.eh("nao") || (p.logicos_c && c.op("!")) {
        let span = c.span();
        let linha = c.linha();
        c.avancar();
        let a = nao(c, p)?;
        let span = Span {
            inicio: span.inicio,
            fim: a.span.fim,
        };
        return Ok(Expr::novo(ExprK::Unaria(Un::Nao, Box::new(a)), span, linha));
    }
    comparacao(c, p)
}

fn comparacao(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    let mut a = aditiva(c, p)?;
    loop {
        let op = if algum_op(c, p.igual) {
            Bin::Igual
        } else if algum_op(c, p.diferente) {
            Bin::Dif
        } else if c.op("<=") {
            Bin::MenorIg
        } else if c.op(">=") {
            Bin::MaiorIg
        } else if c.op("<") {
            Bin::Menor
        } else if c.op(">") {
            Bin::Maior
        } else {
            break;
        };
        c.avancar();
        let b = aditiva(c, p)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn aditiva(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    let mut a = multiplicativa(c, p)?;
    loop {
        let op = if c.op("+") {
            Bin::Soma
        } else if c.op("-") {
            Bin::Sub
        } else {
            break;
        };
        c.avancar();
        let b = multiplicativa(c, p)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn multiplicativa(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    let mut a = potencia(c, p)?;
    loop {
        let op = if c.op("*") {
            Bin::Mul
        } else if c.op("/") {
            Bin::Div
        } else if c.op("\\") || c.eh("div") {
            Bin::DivInt
        } else if c.op("%") || c.eh("mod") {
            Bin::Resto
        } else {
            break;
        };
        c.avancar();
        let b = potencia(c, p)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn potencia(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    let a = unaria(c, p)?;
    if c.aceitar_op("^") || c.aceitar_op("**") {
        let b = potencia(c, p)?;
        return Ok(bin(Bin::Pot, a, b));
    }
    Ok(a)
}

fn unaria(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    let span = c.span();
    let linha = c.linha();
    let op = if c.op("-") {
        Un::Neg
    } else if c.op("+") {
        Un::Mais
    } else if c.eh("nao") || (p.logicos_c && c.op("!")) {
        Un::Nao
    } else {
        return posfixa(c, p);
    };
    c.avancar();
    let a = unaria(c, p)?;
    let span = Span {
        inicio: span.inicio,
        fim: a.span.fim,
    };
    Ok(Expr::novo(ExprK::Unaria(op, Box::new(a)), span, linha))
}

/// Valor com índices (`v[i]`, `m[i, j]`, `m[i][j]`) e campos (`r.nome`).
pub fn posfixa(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    if let Some(prefixo) = p.prefixo_chamada {
        c.aceitar(prefixo);
    }
    let mut a = primaria(c, p)?;
    loop {
        if c.op("[") {
            c.avancar();
            let mut idx = vec![expressao(c, p)?];
            while c.aceitar_op(",") {
                idx.push(expressao(c, p)?);
            }
            let fim = c.esperar_op("]")?;
            let span = Span {
                inicio: a.span.inicio,
                fim: fim.span.fim,
            };
            let linha = a.linha;
            a = Expr::novo(ExprK::Indice(Box::new(a), idx), span, linha);
        } else if c.op(".") && matches!(c.ver(1).k, TokK::Nome(_)) {
            c.avancar();
            let (n, s) = c.nome()?;
            let span = Span {
                inicio: a.span.inicio,
                fim: s.fim,
            };
            let linha = a.linha;
            a = Expr::novo(ExprK::Campo(Box::new(a), n), span, linha);
        } else {
            break;
        }
    }
    Ok(a)
}

pub fn argumentos(c: &mut Cursor, p: &Perfil) -> R<(Vec<Expr>, Span)> {
    c.esperar_op("(")?;
    let mut args = Vec::new();
    if !c.op(")") {
        args.push(expressao(c, p)?);
        while c.aceitar_op(",") {
            args.push(expressao(c, p)?);
        }
    }
    let fim = c.esperar_op(")")?;
    Ok((args, fim.span))
}

fn primaria(c: &mut Cursor, p: &Perfil) -> R<Expr> {
    let t = c.tok().clone();
    let span = t.span;
    let linha = t.linha;
    let k = match &t.k {
        TokK::Inteiro(n) => {
            c.avancar();
            match n.parse::<i64>() {
                Ok(v) => ExprK::Inteiro(v),
                Err(_) => {
                    c.erro(
                        "E1510",
                        "número grande demais",
                        span,
                        "não cabe num inteiro",
                    );
                    ExprK::Inteiro(0)
                }
            }
        }
        TokK::Real(n) => {
            c.avancar();
            ExprK::Real(n.clone())
        }
        TokK::Texto(s) => {
            c.avancar();
            ExprK::Texto(s.clone())
        }
        TokK::Caractere(s) => {
            c.avancar();
            match s.chars().count() {
                1 => ExprK::Caractere(s.chars().next().unwrap_or(' ')),
                _ => ExprK::Texto(s.clone()),
            }
        }
        TokK::Op("(") => {
            c.avancar();
            let e = expressao(c, p)?;
            c.esperar_op(")")?;
            return Ok(e);
        }
        TokK::Nome(n) => {
            let k = lexico::chave(n);
            if k == "verdadeiro" || k == "falso" {
                c.avancar();
                ExprK::Logico(k == "verdadeiro")
            } else if p.reservadas.contains(&k.as_str())
                || matches!(k.as_str(), "entao" | "faca" | "e" | "ou")
            {
                return Err(c.esperava("um valor"));
            } else {
                c.avancar();
                if c.op("(") {
                    let (args, fim) = argumentos(c, p)?;
                    return Ok(Expr::novo(
                        ExprK::Chamada(n.clone(), args),
                        Span {
                            inicio: span.inicio,
                            fim: fim.fim,
                        },
                        linha,
                    ));
                }
                ExprK::Nome(n.clone())
            }
        }
        _ => return Err(c.esperava("um valor")),
    };
    Ok(Expr::novo(k, span, linha))
}

/// Tipo pelo nome (comum aos dialetos clássicos).
pub fn tipo_simples(n: &str) -> Option<Tipo> {
    Some(match lexico::chave(n).as_str() {
        "inteiro" => Tipo::Inteiro,
        "real" | "numerico" => Tipo::Real,
        "caractere" | "caracter" => Tipo::Caractere,
        "texto" | "cadeia" | "literal" | "caracteres" => Tipo::Texto,
        "logico" | "booleano" => Tipo::Logico,
        _ => return None,
    })
}

pub fn instr(k: InstrK, span: Span, linha: u32) -> Instr {
    Instr { k, span, linha }
}

/// Os argumentos de um `escreva` sem formatação.
pub fn simples(valores: Vec<Expr>) -> Vec<ArgEscreva> {
    valores
        .into_iter()
        .map(|valor| ArgEscreva {
            valor,
            largura: None,
            casas: None,
        })
        .collect()
}
