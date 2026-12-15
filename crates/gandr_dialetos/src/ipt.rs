//! Analisador sintático do Portugol IPT (`.ipt`), o Portugol do Portugol
//! IDE de António Manso (Instituto Politécnico de Tomar): programa entre
//! `inicio` e `fim`, declarações `inteiro x <- 3`, `ler` e `escrever` sem
//! parênteses, `=/=` para diferente e blocos fechados por `fimse`,
//! `fimenquanto`, `proximo` e `fimescolhe`. Não tem funções.
//!
//! O Portugol IPT não diferencia maiúsculas.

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
        "=/=", "<-", "<=", ">=", "<>", "←", "+", "-", "*", "/", "%", "^", "=", "<", ">", "(", ")",
        "[", "]", ",", ";", ":", ".",
    ],
};

const FINS: &[&str] = &[
    "fim",
    "fimse",
    "senao",
    "fimenquanto",
    "proximo",
    "ate",
    "caso",
    "defeito",
    "fimescolhe",
];

const PERFIL: Perfil = Perfil {
    igual: &["="],
    diferente: &["=/=", "<>"],
    logicos_c: false,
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
    c.esperar("inicio", "inicio")?;
    p.principal = instrucoes(c);
    p.linha_fim = c.linha();
    c.esperar("fim", "fim")?;
    c.pular_nl();
    if !c.no_fim() {
        let _ = c.esperava("o fim do arquivo depois de `fim`");
    }
    Ok(())
}

fn eh_declaracao(c: &Cursor) -> bool {
    if c.eh("constante") || c.eh("variavel") {
        return true;
    }
    matches!(&c.tok().k, TokK::Nome(n) if classico::tipo_simples(n).is_some())
        && matches!(c.ver(1).k, TokK::Nome(_))
}

/// `[constante|variavel] inteiro a, b <- 2, v[10]`
fn declaracao(c: &mut Cursor) -> R<Vec<DeclVar>> {
    let linha = c.linha();
    let constante = c.aceitar("constante");
    c.aceitar("variavel");
    let (n, _) = c.nome()?;
    let Some(t) = classico::tipo_simples(&n) else {
        c.i -= 1;
        return Err(c.esperava("um tipo (`inteiro`, `real`, `caracter`, `texto` ou `logico`)"));
    };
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
            constante,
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

fn instrucoes(c: &mut Cursor) -> Vec<Instr> {
    let mut v = Vec::new();
    loop {
        c.pular_nl();
        if c.no_fim() || c.eh_algum(FINS) {
            break;
        }
        if eh_declaracao(c) {
            let span = c.span();
            let linha = c.linha();
            match declaracao(c) {
                Ok(d) => v.push(instr(InstrK::Decl(d), span, linha)),
                Err(Falha) => c.sincronizar(),
            }
            continue;
        }
        if c.eh("funcao") || c.eh("procedimento") {
            let s = c.span();
            c.erro(
                "E1506",
                "o Portugol IPT não tem funções",
                s,
                "recurso que o dialeto não oferece",
            );
            c.sincronizar();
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

fn lista(c: &mut Cursor) -> R<Vec<Expr>> {
    let mut v = vec![expressao(c)?];
    while c.aceitar_op(",") {
        v.push(expressao(c)?);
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
        "escrever" | "escreva" => {
            c.avancar();
            let args = simples(lista(c)?);
            instr(InstrK::Escreva { args, quebra: true }, span, linha)
        }
        "ler" | "leia" => {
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
            c.esperar("fimse", "fimse")?;
            instr(InstrK::Se(cond, entao, senao), span, linha)
        }
        "enquanto" => {
            c.avancar();
            let cond = expressao(c)?;
            c.esperar("faz", "faz")?;
            let corpo = instrucoes(c);
            c.esperar("fimenquanto", "fimenquanto")?;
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
            let corpo = instrucoes(c);
            c.esperar("proximo", "proximo")?;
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
        "repete" | "repita" => {
            c.avancar();
            let corpo = instrucoes(c);
            c.esperar("ate", "ate")?;
            let cond = expressao(c)?;
            instr(InstrK::RepitaAte(corpo, cond), span, linha)
        }
        "escolhe" | "escolha" => {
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
                    c.esperar_op(":")?;
                    let corpo = instrucoes(c);
                    casos.push(Caso {
                        valores,
                        corpo,
                        linha: linha_caso,
                    });
                } else if c.aceitar("defeito") {
                    c.esperar_op(":")?;
                    padrao = Some(instrucoes(c));
                } else {
                    break;
                }
            }
            c.esperar("fimescolhe", "fimescolhe")?;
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
        _ => {
            let alvo = classico::posfixa(c, &PERFIL)?;
            if c.aceitar_op("<-") || c.aceitar_op("←") {
                let valor = expressao(c)?;
                instr(InstrK::Atrib(alvo, valor), span, linha)
            } else {
                return Err(c.esperava("`<-`"));
            }
        }
    };
    c.fim_instrucao()?;
    Ok(i)
}
