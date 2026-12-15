//! Analisador sintático do VisuAlg (`.alg`).
//!
//! O VisuAlg não diferencia maiúsculas de minúsculas nem acentos nas
//! palavras-chave (`fimalgoritmo`, `FimAlgoritmo`, `até`, `ate`).

use crate::arvore::*;
use crate::cursor::{Cursor, Falha, R};
use crate::lexico::{self, Config, TokK};
use gandr_diagnosticos::{Diagnostico, Span};

const CONFIG: Config = Config {
    comentario_cerquilha: false,
    comentario_barras: true,
    comentario_chaves: true,
    comentario_bloco: false,
    escapes: false,
    aspas_simples_caractere: false,
    aspas_simples: true,
    texto_multilinha: false,
    operadores: &[
        "<-", ":=", "<=", ">=", "<>", "..", "←", "+", "-", "*", "/", "\\", "%", "^", "=", "<", ">",
        "(", ")", "[", "]", ",", ":", ";", ".",
    ],
};

/// Palavras que terminam um bloco de instruções.
const FINS: &[&str] = &[
    "fimalgoritmo",
    "fimfuncao",
    "fimprocedimento",
    "fimse",
    "senao",
    "fimenquanto",
    "fimpara",
    "ate",
    "fimrepita",
    "caso",
    "outrocaso",
    "fimescolha",
];

pub fn analisar(texto: &str) -> (Programa, Vec<Diagnostico>) {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let mut c = Cursor::new(lex.tokens, true);
    c.diags = lex.diagnosticos;
    let mut p = Programa::default();
    let _ = programa(&mut c, &mut p);
    (p, c.diags)
}

fn programa(c: &mut Cursor, p: &mut Programa) -> R<()> {
    c.pular_nl();
    if c.aceitar("algoritmo") {
        // nome do algoritmo: texto ou palavras até o fim da linha
        while !c.eh_nl() && !c.no_fim() {
            c.avancar();
        }
    } else {
        let _ = c.esperava("`algoritmo`");
    }
    c.pular_nl();
    // seções antes de `inicio`
    loop {
        if c.no_fim() {
            return Err(c.esperava("`inicio`"));
        }
        if c.aceitar("var") {
            c.pular_nl();
            declaracoes(c, &mut p.globais);
        } else if c.eh("tipo") {
            if registro(c, p).is_err() {
                c.sincronizar();
            }
        } else if c.eh("funcao") || c.eh("procedimento") {
            match funcao(c) {
                Ok(f) => p.funcoes.push(f),
                Err(_) => pular_ate_fim_funcao(c),
            }
        } else if c.eh("inicio") {
            break;
        } else if eh_declaracao(c) {
            declaracoes(c, &mut p.globais);
        } else {
            let _ = c.esperava("`var`, `funcao`, `procedimento` ou `inicio`");
            c.sincronizar();
        }
        if c.demais_erros() {
            return Err(Falha);
        }
    }
    c.esperar("inicio", "inicio")?;
    c.pular_nl();
    p.principal = instrucoes(c);
    p.funcoes.append(&mut c.funcoes_internas);
    p.linha_fim = c.linha();
    if !c.aceitar("fimalgoritmo") {
        let _ = c.esperava("`fimalgoritmo`");
    }
    Ok(())
}

fn pular_ate_fim_funcao(c: &mut Cursor) {
    while !c.no_fim() && !c.eh("fimfuncao") && !c.eh("fimprocedimento") {
        c.avancar();
    }
    c.avancar();
    c.pular_nl();
}

/// Linha `a, b: tipo`.
fn eh_declaracao(c: &Cursor) -> bool {
    let mut k = 0;
    loop {
        if !matches!(c.ver(k).k, TokK::Nome(_)) {
            return false;
        }
        k += 1;
        if c.ver(k).eh_op(":") {
            return true;
        }
        if !c.ver(k).eh_op(",") {
            return false;
        }
        k += 1;
    }
}

fn declaracoes(c: &mut Cursor, saida: &mut Vec<DeclVar>) {
    while eh_declaracao(c) {
        if let Err(Falha) = declaracao(c, saida) {
            c.sincronizar();
        }
        if c.demais_erros() {
            return;
        }
    }
}

fn declaracao(c: &mut Cursor, saida: &mut Vec<DeclVar>) -> R<()> {
    let linha = c.linha();
    let mut nomes = vec![c.nome()?];
    while c.aceitar_op(",") {
        nomes.push(c.nome()?);
    }
    c.esperar_op(":")?;
    let (tipo, dims) = tipo(c)?;
    c.fim_instrucao()?;
    for (n, s) in nomes {
        saida.push(DeclVar {
            nome: n,
            tipo: tipo.clone(),
            dims: dims.clone(),
            valor: None,
            constante: false,
            span: s,
            linha,
        });
    }
    Ok(())
}

fn tipo(c: &mut Cursor) -> R<(Tipo, Vec<Dim>)> {
    if c.aceitar("vetor") {
        c.esperar_op("[")?;
        let mut dims = Vec::new();
        loop {
            let ini = expressao(c)?;
            c.esperar_op("..")?;
            let fim = expressao(c)?;
            dims.push(Dim {
                base: Some(ini),
                tamanho: Some(fim),
            });
            if !c.aceitar_op(",") {
                break;
            }
        }
        c.esperar_op("]")?;
        c.esperar("de", "de")?;
        let (t, _) = tipo(c)?;
        return Ok((t, dims));
    }
    let (n, s) = c.nome()?;
    let t = match lexico::chave(&n).as_str() {
        "inteiro" => Tipo::Inteiro,
        "real" | "numerico" => Tipo::Real,
        "caractere" | "caracter" | "caracteres" | "literal" => Tipo::Texto,
        "logico" => Tipo::Logico,
        _ => {
            let _ = s;
            Tipo::Registro(n)
        }
    };
    Ok((t, Vec::new()))
}

fn registro(c: &mut Cursor, p: &mut Programa) -> R<()> {
    let linha = c.linha();
    c.esperar("tipo", "tipo")?;
    let (nome, _) = c.nome()?;
    c.esperar_op("=")?;
    c.esperar("registro", "registro")?;
    c.pular_nl();
    let mut campos = Vec::new();
    while !c.eh("fimregistro") {
        if c.no_fim() {
            return Err(c.esperava("`fimregistro`"));
        }
        if declaracao(c, &mut campos).is_err() {
            c.sincronizar();
        }
    }
    c.avancar();
    c.fim_instrucao()?;
    p.registros.push(Registro {
        nome,
        campos,
        linha,
    });
    Ok(())
}

fn funcao(c: &mut Cursor) -> R<Funcao> {
    let linha = c.linha();
    let eh_funcao = c.eh("funcao");
    c.avancar();
    let (nome, _) = c.nome()?;
    let mut params = Vec::new();
    if c.aceitar_op("(") {
        while !c.op(")") {
            let por_ref = c.aceitar("var");
            let mut nomes = vec![c.nome()?];
            while c.aceitar_op(",") {
                nomes.push(c.nome()?);
            }
            c.esperar_op(":")?;
            let (t, dims) = tipo(c)?;
            let t = crate::emissor::tipo_com_dims(&t, dims.len());
            for (n, _) in nomes {
                params.push(Param {
                    nome: n,
                    tipo: t.clone(),
                    por_ref,
                });
            }
            if !c.aceitar_op(";") && !c.aceitar_op(",") {
                break;
            }
        }
        c.esperar_op(")")?;
    }
    let retorno = if eh_funcao {
        c.esperar_op(":")?;
        tipo(c)?.0
    } else {
        Tipo::Vazio
    };
    c.fim_instrucao()?;
    let mut locais = Vec::new();
    loop {
        if c.aceitar("var") {
            c.pular_nl();
            declaracoes(c, &mut locais);
        } else if eh_declaracao(c) {
            declaracoes(c, &mut locais);
        } else {
            break;
        }
    }
    c.esperar("inicio", "inicio")?;
    c.pular_nl();
    let corpo = instrucoes(c);
    let linha_fim = c.linha();
    let fim = if eh_funcao {
        "fimfuncao"
    } else {
        "fimprocedimento"
    };
    c.esperar(fim, fim)?;
    c.fim_instrucao()?;
    Ok(Funcao {
        nome,
        params,
        retorno,
        locais,
        corpo,
        linha,
        linha_fim,
    })
}

fn instrucoes(c: &mut Cursor) -> Vec<Instr> {
    let mut v = Vec::new();
    loop {
        c.pular_nl();
        if c.no_fim() || c.eh_algum(FINS) {
            break;
        }
        if c.eh("funcao") || c.eh("procedimento") {
            match funcao(c) {
                Ok(f) => c.funcoes_internas.push(f),
                Err(_) => pular_ate_fim_funcao(c),
            }
            continue;
        }
        match instrucao(c) {
            Ok(i) => v.push(i),
            Err(Falha) => c.sincronizar(),
        }
        if c.demais_erros() {
            break;
        }
    }
    v
}

fn instr(k: InstrK, span: Span, linha: u32) -> Instr {
    Instr { k, span, linha }
}

fn instrucao(c: &mut Cursor) -> R<Instr> {
    let span = c.span();
    let linha = c.linha();
    let palavra = match &c.tok().k {
        TokK::Nome(n) => lexico::chave(n),
        _ => String::new(),
    };
    let i = match palavra.as_str() {
        "escreva" | "escreval" => {
            c.avancar();
            let mut args = Vec::new();
            if c.aceitar_op("(") {
                if !c.op(")") {
                    loop {
                        let valor = expressao(c)?;
                        let mut largura = None;
                        let mut casas = None;
                        if c.aceitar_op(":") {
                            largura = Some(expressao(c)?);
                            if c.aceitar_op(":") {
                                casas = Some(expressao(c)?);
                            }
                        }
                        args.push(ArgEscreva {
                            valor,
                            largura,
                            casas,
                        });
                        if !c.aceitar_op(",") {
                            break;
                        }
                    }
                }
                c.esperar_op(")")?;
            }
            instr(
                InstrK::Escreva {
                    args,
                    quebra: palavra == "escreval",
                },
                span,
                linha,
            )
        }
        "leia" => {
            c.avancar();
            c.esperar_op("(")?;
            let mut alvos = vec![expressao(c)?];
            while c.aceitar_op(",") {
                alvos.push(expressao(c)?);
            }
            c.esperar_op(")")?;
            instr(InstrK::Leia(alvos), span, linha)
        }
        "se" => {
            c.avancar();
            let cond = expressao(c)?;
            c.esperar("entao", "entao")?;
            let entao = instrucoes(c);
            let senao = if c.aceitar("senao") {
                Some(instrucoes(c))
            } else {
                None
            };
            c.esperar("fimse", "fimse")?;
            instr(InstrK::Se(cond, entao, senao), span, linha)
        }
        "enquanto" => {
            c.avancar();
            let cond = expressao(c)?;
            c.esperar("faca", "faca")?;
            let corpo = instrucoes(c);
            c.esperar("fimenquanto", "fimenquanto")?;
            instr(InstrK::Enquanto(cond, corpo), span, linha)
        }
        "para" => {
            c.avancar();
            let var = posfixa(c)?;
            if !c.aceitar_op("<-") && !c.aceitar_op(":=") && !c.aceitar_op("←") {
                c.esperar("de", "de")?;
            }
            let inicio = expressao(c)?;
            c.esperar("ate", "ate")?;
            let fim = expressao(c)?;
            let passo = if c.aceitar("passo") {
                Some(expressao(c)?)
            } else {
                None
            };
            c.esperar("faca", "faca")?;
            let corpo = instrucoes(c);
            c.esperar("fimpara", "fimpara")?;
            instr(
                InstrK::ParaVg {
                    var,
                    inicio,
                    fim,
                    passo,
                    corpo,
                },
                span,
                linha,
            )
        }
        "repita" => {
            c.avancar();
            let corpo = instrucoes(c);
            if c.aceitar("fimrepita") {
                let verdade = Expr::novo(ExprK::Logico(false), span, linha);
                instr(InstrK::RepitaAte(corpo, verdade), span, linha)
            } else {
                c.esperar("ate", "ate")?;
                let cond = expressao(c)?;
                instr(InstrK::RepitaAte(corpo, cond), span, linha)
            }
        }
        "escolha" => {
            c.avancar();
            let valor = expressao(c)?;
            c.pular_nl();
            let mut casos = Vec::new();
            let mut padrao = None;
            loop {
                c.pular_nl();
                if c.eh("caso") {
                    let linha_caso = c.linha();
                    c.avancar();
                    let mut valores = Vec::new();
                    loop {
                        let a = expressao(c)?;
                        if c.aceitar("ate") || c.aceitar_op("..") {
                            let b = expressao(c)?;
                            valores.push(ValorCaso::Faixa(a, b));
                        } else {
                            valores.push(ValorCaso::Um(a));
                        }
                        if !c.aceitar_op(",") {
                            break;
                        }
                    }
                    let corpo = instrucoes(c);
                    casos.push(Caso {
                        valores,
                        corpo,
                        linha: linha_caso,
                    });
                } else if c.aceitar("outrocaso") {
                    padrao = Some(instrucoes(c));
                } else {
                    break;
                }
            }
            c.esperar("fimescolha", "fimescolha")?;
            instr(
                InstrK::Escolha {
                    valor,
                    casos,
                    padrao,
                },
                span,
                linha,
            )
        }
        "retorne" | "retorna" => {
            c.avancar();
            let v = if c.eh_nl() || c.op(";") || c.no_fim() {
                None
            } else {
                Some(expressao(c)?)
            };
            instr(InstrK::Retorne(v), span, linha)
        }
        "interrompa" => {
            c.avancar();
            instr(InstrK::Interrompa, span, linha)
        }
        "limpatela" => {
            c.avancar();
            instr(InstrK::Limpa, span, linha)
        }
        "aleatorio" => {
            c.avancar();
            let k = if c.aceitar("off") {
                None
            } else if c.aceitar("on") || c.eh_nl() || c.no_fim() {
                Some(None)
            } else {
                let a = expressao(c)?;
                let b = if c.aceitar_op(",") {
                    expressao(c)?
                } else {
                    a.clone()
                };
                Some(Some((a, b)))
            };
            instr(InstrK::Aleatorio(k), span, linha)
        }
        "timer" | "pausa" | "debug" | "eco" | "cronometro" | "arquivo" => {
            c.avancar();
            while !c.eh_nl() && !c.no_fim() && !c.op(";") {
                c.avancar();
            }
            if palavra == "arquivo" {
                c.diags.push(
                    Diagnostico::aviso("W0158", "o comando `arquivo` foi ignorado")
                        .em(span, "o Gandr lê os dados da entrada padrão")
                        .sugerindo("redirecione o arquivo para a entrada do programa"),
                );
            }
            instr(InstrK::Ignorado(palavra.clone()), span, linha)
        }
        _ => {
            let alvo = posfixa(c)?;
            if c.aceitar_op("<-") || c.aceitar_op(":=") || c.aceitar_op("←") {
                let valor = expressao(c)?;
                instr(InstrK::Atrib(alvo, valor), span, linha)
            } else if matches!(alvo.k, ExprK::Chamada(..) | ExprK::Nome(_)) {
                instr(InstrK::Expressao(alvo), span, linha)
            } else {
                return Err(c.esperava("`<-`"));
            }
        }
    };
    c.fim_instrucao()?;
    Ok(i)
}

// ----------------------------------------------------------------------
// Expressões
// ----------------------------------------------------------------------

fn bin(op: Bin, a: Expr, b: Expr) -> Expr {
    let span = Span {
        inicio: a.span.inicio,
        fim: b.span.fim,
    };
    let linha = a.linha;
    Expr::novo(ExprK::Binaria(op, Box::new(a), Box::new(b)), span, linha)
}

pub fn expressao(c: &mut Cursor) -> R<Expr> {
    let mut a = e_logico(c)?;
    loop {
        let op = if c.eh("ou") {
            Bin::Ou
        } else if c.eh("xou") {
            Bin::Xou
        } else {
            break;
        };
        c.avancar();
        let b = e_logico(c)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn e_logico(c: &mut Cursor) -> R<Expr> {
    let mut a = comparacao(c)?;
    while c.aceitar("e") {
        let b = comparacao(c)?;
        a = bin(Bin::E, a, b);
    }
    Ok(a)
}

fn comparacao(c: &mut Cursor) -> R<Expr> {
    let mut a = aditiva(c)?;
    loop {
        let op = if c.op("=") {
            Bin::Igual
        } else if c.op("<>") {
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
        let b = aditiva(c)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn aditiva(c: &mut Cursor) -> R<Expr> {
    let mut a = multiplicativa(c)?;
    loop {
        let op = if c.op("+") {
            Bin::Soma
        } else if c.op("-") {
            Bin::Sub
        } else {
            break;
        };
        c.avancar();
        let b = multiplicativa(c)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn multiplicativa(c: &mut Cursor) -> R<Expr> {
    let mut a = potencia(c)?;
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
        let b = potencia(c)?;
        a = bin(op, a, b);
    }
    Ok(a)
}

fn potencia(c: &mut Cursor) -> R<Expr> {
    let a = unaria(c)?;
    if c.aceitar_op("^") {
        let b = potencia(c)?;
        return Ok(bin(Bin::Pot, a, b));
    }
    Ok(a)
}

fn unaria(c: &mut Cursor) -> R<Expr> {
    let span = c.span();
    let linha = c.linha();
    let op = if c.op("-") {
        Un::Neg
    } else if c.op("+") {
        Un::Mais
    } else if c.eh("nao") {
        Un::Nao
    } else {
        return posfixa(c);
    };
    c.avancar();
    let a = unaria(c)?;
    let span = Span {
        inicio: span.inicio,
        fim: a.span.fim,
    };
    Ok(Expr::novo(ExprK::Unaria(op, Box::new(a)), span, linha))
}

fn posfixa(c: &mut Cursor) -> R<Expr> {
    let mut a = primaria(c)?;
    loop {
        if c.op("[") {
            c.avancar();
            let mut idx = vec![expressao(c)?];
            while c.aceitar_op(",") {
                idx.push(expressao(c)?);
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

fn primaria(c: &mut Cursor) -> R<Expr> {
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
        TokK::Texto(s) | TokK::Caractere(s) => {
            c.avancar();
            ExprK::Texto(s.clone())
        }
        TokK::Op("(") => {
            c.avancar();
            let e = expressao(c)?;
            c.esperar_op(")")?;
            return Ok(e);
        }
        TokK::Nome(n) => {
            let k = lexico::chave(n);
            if k == "verdadeiro" || k == "falso" {
                c.avancar();
                ExprK::Logico(k == "verdadeiro")
            } else if FINS.contains(&k.as_str())
                || matches!(k.as_str(), "entao" | "faca" | "de" | "passo" | "e" | "ou")
            {
                return Err(c.esperava("um valor"));
            } else {
                c.avancar();
                if c.op("(") {
                    c.avancar();
                    let mut args = Vec::new();
                    if !c.op(")") {
                        args.push(expressao(c)?);
                        while c.aceitar_op(",") {
                            args.push(expressao(c)?);
                        }
                    }
                    let fim = c.esperar_op(")")?;
                    return Ok(Expr::novo(
                        ExprK::Chamada(n.clone(), args),
                        Span {
                            inicio: span.inicio,
                            fim: fim.span.fim,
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
