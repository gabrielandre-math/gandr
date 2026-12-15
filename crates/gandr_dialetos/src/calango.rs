//! Analisador sintático do Calango (`.calango`), a linguagem de ensino do
//! IFSC: programa entre `principal` e `fimPrincipal`, declarações no estilo
//! do C (`inteiro i;`), `<-` para atribuir e blocos fechados por `fimSe`,
//! `fimPara`, `fimEnquanto`...
//!
//! As palavras-chave não diferenciam maiúsculas (`fimPara`, `fimpara`), mas
//! os nomes de variáveis sim, como no Calango.

use crate::arvore::*;
use crate::classico::{self, instr, simples, Perfil};
use crate::cursor::{Cursor, Falha, R};
use crate::lexico::{self, Config, TokK};
use gandr_diagnosticos::Diagnostico;

const CONFIG: Config = Config {
    comentario_cerquilha: false,
    comentario_barras: true,
    comentario_chaves: false,
    comentario_bloco: true,
    escapes: true,
    aspas_simples_caractere: true,
    aspas_simples: true,
    texto_multilinha: false,
    operadores: &[
        "<-", "==", "!=", "<>", "<=", ">=", "&&", "||", "←", "+", "-", "*", "/", "%", "^", "=",
        "<", ">", "(", ")", "[", "]", ",", ";", ":", ".", "!",
    ],
};

const FINS: &[&str] = &[
    "fimprincipal",
    "fimfuncao",
    "fimprocedimento",
    "fimse",
    "senao",
    "fimenquanto",
    "fimpara",
    "ate",
    "caso",
    "outrocaso",
    "fimescolha",
];

const PERFIL: Perfil = Perfil {
    igual: &["==", "="],
    diferente: &["!=", "<>"],
    logicos_c: true,
    reservadas: FINS,
    prefixo_chamada: None,
};

pub fn analisar(texto: &str) -> (Programa, Vec<Diagnostico>) {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let mut c = Cursor::new(lex.tokens, true);
    c.diags = lex.diagnosticos;
    let mut p = Programa::default();
    let _ = programa(&mut c, &mut p);
    (p, c.diags)
}

fn expressao(c: &mut Cursor) -> R<Expr> {
    classico::expressao(c, &PERFIL)
}

fn programa(c: &mut Cursor, p: &mut Programa) -> R<()> {
    c.pular_nl();
    if c.aceitar("algoritmo") {
        while !c.eh_nl() && !c.no_fim() && !c.op(";") {
            c.avancar();
        }
        c.fim_instrucao()?;
    } else {
        let _ = c.esperava("`algoritmo`");
    }
    let mut viu_principal = false;
    loop {
        c.pular_nl();
        if c.no_fim() {
            break;
        }
        if c.eh("funcao") || c.eh("procedimento") {
            match funcao(c) {
                Ok(f) => p.funcoes.push(f),
                Err(_) => pular_ate(c, &["fimfuncao", "fimprocedimento"]),
            }
        } else if c.aceitar("principal") {
            viu_principal = true;
            p.principal = instrucoes(c);
            p.linha_fim = c.linha();
            if !c.aceitar("fimprincipal") {
                let _ = c.esperava("`fimPrincipal`");
                c.sincronizar();
            }
        } else if eh_tipo(c) {
            match declaracao(c) {
                Ok(d) => p.globais.extend(d),
                Err(_) => c.sincronizar(),
            }
        } else {
            let _ = c.esperava("`principal`, `funcao` ou `procedimento`");
            c.sincronizar();
        }
        if c.demais_erros() {
            return Err(Falha);
        }
    }
    if !viu_principal {
        let _ = c.esperava("`principal`");
    }
    Ok(())
}

fn pular_ate(c: &mut Cursor, fins: &[&str]) {
    while !c.no_fim() && !c.eh_algum(fins) {
        c.avancar();
    }
    c.avancar();
    c.pular_nl();
}

fn eh_tipo(c: &Cursor) -> bool {
    matches!(&c.tok().k, TokK::Nome(n) if classico::tipo_simples(n).is_some())
        && matches!(c.ver(1).k, TokK::Nome(_))
}

fn tipo(c: &mut Cursor) -> R<Tipo> {
    let (n, _) = c.nome()?;
    match classico::tipo_simples(&n) {
        Some(t) => Ok(t),
        None => {
            c.i -= 1;
            Err(c.esperava("um tipo (`inteiro`, `real`, `caractere`, `texto` ou `logico`)"))
        }
    }
}

/// `inteiro a, b <- 2, v[10];`
fn declaracao(c: &mut Cursor) -> R<Vec<DeclVar>> {
    let linha = c.linha();
    let t = tipo(c)?;
    let mut v = Vec::new();
    loop {
        let (nome, span) = c.nome()?;
        let mut dims = Vec::new();
        while c.aceitar_op("[") {
            let tamanho = Some(expressao(c)?);
            c.esperar_op("]")?;
            dims.push(Dim {
                base: None,
                tamanho,
            });
        }
        let valor = if c.aceitar_op("<-") || c.aceitar_op("←") || c.aceitar_op("=") {
            Some(expressao(c)?)
        } else {
            None
        };
        v.push(DeclVar {
            nome,
            tipo: t.clone(),
            dims,
            valor,
            constante: false,
            span,
            linha,
        });
        if !c.aceitar_op(",") {
            break;
        }
    }
    c.fim_instrucao()?;
    Ok(v)
}

fn funcao(c: &mut Cursor) -> R<Funcao> {
    let linha = c.linha();
    let eh_funcao = c.eh("funcao");
    c.avancar();
    let retorno = if eh_funcao && eh_tipo(c) {
        tipo(c)?
    } else if eh_funcao {
        Tipo::Desconhecido
    } else {
        Tipo::Vazio
    };
    let (nome, _) = c.nome()?;
    let mut params = Vec::new();
    c.esperar_op("(")?;
    while !c.op(")") {
        let t = tipo(c)?;
        let (n, _) = c.nome()?;
        let mut dims = 0;
        while c.aceitar_op("[") {
            c.esperar_op("]")?;
            dims += 1;
        }
        params.push(Param {
            nome: n,
            tipo: crate::emissor::tipo_com_dims(&t, dims),
            por_ref: false,
        });
        if !c.aceitar_op(",") {
            break;
        }
    }
    c.esperar_op(")")?;
    c.aceitar_op(";");
    let corpo = instrucoes(c);
    let linha_fim = c.linha();
    let fim = if eh_funcao {
        "fimfuncao"
    } else {
        "fimprocedimento"
    };
    c.esperar(
        fim,
        if eh_funcao {
            "fimFuncao"
        } else {
            "fimProcedimento"
        },
    )?;
    c.fim_instrucao()?;
    Ok(Funcao {
        nome,
        params,
        retorno,
        locais: Vec::new(),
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
        if eh_tipo(c) {
            let span = c.span();
            let linha = c.linha();
            match declaracao(c) {
                Ok(d) => v.push(instr(InstrK::Decl(d), span, linha)),
                Err(Falha) => c.sincronizar(),
            }
            continue;
        }
        match instrucao(c) {
            Ok(i) => v.push(i),
            // parado num fim de bloco: deixa o bloco de fora fechar-se
            // em vez de pular a linha e acusar outro erro em cascata
            Err(Falha) if c.eh_algum(FINS) => {}
            Err(Falha) => c.sincronizar(),
        }
        if c.demais_erros() {
            break;
        }
    }
    v
}

/// `(a, b)` ou `a, b` (os parênteses são opcionais em `leia` e `escreva`).
fn lista(c: &mut Cursor) -> R<Vec<Expr>> {
    let com_parenteses = c.aceitar_op("(");
    let mut v = Vec::new();
    if !(com_parenteses && c.op(")")) {
        v.push(expressao(c)?);
        while c.aceitar_op(",") {
            v.push(expressao(c)?);
        }
    }
    if com_parenteses {
        c.esperar_op(")")?;
    }
    Ok(v)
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
            let args = simples(lista(c)?);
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
            instr(InstrK::Leia(lista(c)?), span, linha)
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
            c.esperar("fimse", "fimSe")?;
            instr(InstrK::Se(cond, entao, senao), span, linha)
        }
        "enquanto" => {
            c.avancar();
            let cond = expressao(c)?;
            c.esperar("faca", "faca")?;
            let corpo = instrucoes(c);
            c.esperar("fimenquanto", "fimEnquanto")?;
            instr(InstrK::Enquanto(cond, corpo), span, linha)
        }
        "para" => {
            c.avancar();
            let var = classico::posfixa(c, &PERFIL)?;
            if !c.aceitar_op("<-") && !c.aceitar_op("←") {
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
            c.esperar("fimpara", "fimPara")?;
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
            c.esperar("ate", "ate")?;
            let cond = expressao(c)?;
            instr(InstrK::RepitaAte(corpo, cond), span, linha)
        }
        "escolha" => {
            c.avancar();
            let valor = expressao(c)?;
            let mut casos = Vec::new();
            let mut padrao = None;
            loop {
                c.pular_nl();
                if c.eh("caso") {
                    let linha_caso = c.linha();
                    c.avancar();
                    let mut valores = vec![ValorCaso::Um(expressao(c)?)];
                    while c.aceitar_op(",") {
                        valores.push(ValorCaso::Um(expressao(c)?));
                    }
                    c.aceitar_op(":");
                    let corpo = instrucoes(c);
                    casos.push(Caso {
                        valores,
                        corpo,
                        linha: linha_caso,
                    });
                } else if c.aceitar("outrocaso") {
                    c.aceitar_op(":");
                    padrao = Some(instrucoes(c));
                } else {
                    break;
                }
            }
            c.esperar("fimescolha", "fimEscolha")?;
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
        "retorna" | "retorne" => {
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
            if c.aceitar_op("(") {
                c.esperar_op(")")?;
            }
            instr(InstrK::Limpa, span, linha)
        }
        _ => {
            let alvo = classico::posfixa(c, &PERFIL)?;
            if c.aceitar_op("<-") || c.aceitar_op("←") || c.aceitar_op("=") {
                let valor = expressao(c)?;
                instr(InstrK::Atrib(alvo, valor), span, linha)
            } else if matches!(alvo.k, ExprK::Chamada(..)) {
                instr(InstrK::Expressao(alvo), span, linha)
            } else {
                return Err(c.esperava("`<-`"));
            }
        }
    };
    c.fim_instrucao()?;
    Ok(i)
}
