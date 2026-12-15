//! Tradutor do Tenda (`.tenda`), a linguagem de Gabriel Bruno que a outra linguagem
//! oferece como dialeto.
//!
//! O tradutor monta a árvore da outra linguagem e usa o emissor dela. O que é
//! próprio do Tenda vira Gandr antes da emissão:
//!
//! - `seja x = 1` declara, `x = 2` atribui;
//! - `seja dobro(n) = n * 2` é uma função de uma linha e
//!   `seja f(n) = faça ... fim` uma função com bloco;
//! - `é` compara (`x é 2`), `não é` é a diferença e `lista tem x` pergunta
//!   se `x` está na lista;
//! - `se c então faça ... fim senão faça ... fim` (o `faça` é opcional);
//! - `para cada i em 1 até 3 faça ... fim` conta de 1 a 3, com o fim.

use crate::cursor::{Cursor, Falha, R};
use crate::compat::{emitir, ex, Ex, ExK, St, StK};
use crate::dinamica::{self, Perfil};
use crate::lexico::{self, Config, Tok, TokK};
use crate::pitugues::{declarar_implicitas, ordenar};
use crate::{Dialeto, Traducao};
use gandr_diagnosticos::{sem_acentos, Diagnostico, Span};

const CONFIG: Config = Config {
    comentario_chaves: false,
    comentario_cerquilha: false,
    comentario_barras: true,
    comentario_bloco: true,
    escapes: true,
    aspas_simples_caractere: false,
    aspas_simples: false,
    texto_multilinha: false,
    operadores: &[
        "==", "!=", "<=", ">=", "+", "-", "*", "/", "%", "^", "=", "<", ">", "(", ")", "[", "]",
        "{", "}", ",", ";", ":", ".",
    ],
};

/// Palavras que terminam um bloco.
const FIM_DE_BLOCO: &[&str] = &["fim", "senao"];

const PERFIL: Perfil = Perfil {
    concatenacao: false,
    tamanho: false,
    ternario_ou: false,
    tem: true,
    reservadas: &["fim", "senao", "entao", "faca", "ate"],
};

pub fn traduzir(nome: &str, texto: &str) -> Traducao {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let mut c = Cursor::new(comparacoes(lex.tokens), false);
    c.diags = lex.diagnosticos;
    let mut programa = instrucoes(&mut c, &[]);
    let mut diags = c.diags;
    bibliotecas(&mut programa, &mut diags);
    declarar_implicitas(&mut programa);
    ordenar(&mut diags);
    emitir(Dialeto::Tenda, nome, &programa, diags)
}

/// `é` vira `==` e `não é` vira `!=`. Precisa ser feito antes do cursor,
/// que compara as palavras sem acento (e `é` seria o `e` lógico).
fn comparacoes(toks: Vec<Tok>) -> Vec<Tok> {
    let mut saida: Vec<Tok> = Vec::with_capacity(toks.len());
    for t in toks {
        if matches!(&t.k, TokK::Nome(n) if n.to_lowercase() == "é") {
            let anterior_nao = matches!(
                saida.last(),
                Some(Tok { k: TokK::Nome(n), .. }) if sem_acentos(n).to_lowercase() == "nao"
            );
            if anterior_nao {
                let nao = saida.pop().map(|n| n.span).unwrap_or(t.span);
                saida.push(Tok {
                    k: TokK::Op("!="),
                    span: Span {
                        inicio: nao.inicio,
                        fim: t.span.fim,
                    },
                    linha: t.linha,
                });
            } else {
                saida.push(Tok {
                    k: TokK::Op("=="),
                    ..t
                });
            }
            continue;
        }
        saida.push(t);
    }
    saida
}

fn st(k: StK, linha: u32, span: Span) -> St {
    St { k, linha, span }
}

fn terminou(c: &Cursor, fim: &[&str]) -> bool {
    c.no_fim() || c.eh_algum(fim)
}

fn instrucoes(c: &mut Cursor, fim: &[&str]) -> Vec<St> {
    let mut v = Vec::new();
    loop {
        c.pular_nl();
        if terminou(c, fim) {
            break;
        }
        if fim.is_empty() && c.eh_algum(FIM_DE_BLOCO) {
            let s = c.span();
            let t = c.tok().descrever();
            c.erro(
                "E1504",
                format!("{t} sem um bloco aberto"),
                s,
                "não há bloco para terminar aqui",
            );
            c.sincronizar();
            continue;
        }
        match instrucao(c) {
            Ok(s) => v.push(s),
            Err(Falha) => {
                if c.demais_erros() {
                    break;
                }
                if !terminou(c, fim) {
                    c.sincronizar();
                }
            }
        }
    }
    v
}

fn fim(c: &mut Cursor) -> R<()> {
    if c.aceitar_op(";") || c.eh_nl() || terminou(c, FIM_DE_BLOCO) {
        Ok(())
    } else if c.eh("ate") {
        Err(dinamica::nao_traduzido(
            c,
            "o intervalo com `até` fora do `para cada`",
        ))
    } else {
        Err(c.esperava("o fim da linha"))
    }
}

fn esperar_fim(c: &mut Cursor) -> R<u32> {
    c.pular_nl();
    let linha = c.linha();
    c.esperar("fim", "fim")?;
    Ok(linha)
}

fn expressao(c: &mut Cursor) -> R<Ex> {
    dinamica::expressao(c, &PERFIL)
}

/// Corpo depois de `faça`, até `fim`.
fn bloco_faca(c: &mut Cursor) -> R<Vec<St>> {
    if !c.aceitar("faca") {
        let f = c.esperava("`faça`");
        // sem `faça` no fim da linha: o bloco segue mesmo assim, para não
        // acusar o `fim` dele como sobra
        if !c.eh_nl() {
            return Err(f);
        }
    }
    let corpo = instrucoes(c, &["fim"]);
    esperar_fim(c)?;
    Ok(corpo)
}

fn instrucao(c: &mut Cursor) -> R<St> {
    let linha = c.linha();
    let span = c.span();
    if c.aceitar("seja") {
        let (nome, _) = c.nome()?;
        if c.op("(") {
            let params = dinamica::parametros(c)?;
            c.esperar_op("=")?;
            if c.eh("faca") || c.eh_nl() {
                let corpo = if c.eh("faca") {
                    bloco_faca(c)?
                } else {
                    let corpo = instrucoes(c, &["fim"]);
                    esperar_fim(c)?;
                    corpo
                };
                let ultima = c.linha();
                return Ok(st(StK::Funcao(nome, params, corpo, ultima), linha, span));
            }
            let l = c.linha();
            let s = c.span();
            let v = expressao(c)?;
            fim(c)?;
            let corpo = vec![st(StK::Retorna(Some(v)), l, s)];
            return Ok(st(StK::Funcao(nome, params, corpo, l), linha, span));
        }
        c.esperar_op("=")?;
        let v = expressao(c)?;
        fim(c)?;
        return Ok(st(StK::Var(vec![(nome, Some(v))], false), linha, span));
    }
    if c.aceitar("exiba") {
        let (args, _) = dinamica::argumentos(c, &PERFIL)?;
        fim(c)?;
        return Ok(st(StK::Escreva(args, true), linha, span));
    }
    if c.eh("se") {
        return se(c);
    }
    if c.aceitar("enquanto") {
        let cond = expressao(c)?;
        let corpo = bloco_faca(c)?;
        return Ok(st(StK::Enquanto(cond, corpo), linha, span));
    }
    if c.aceitar("para") {
        c.esperar("cada", "cada")?;
        let (n, _) = c.nome()?;
        c.esperar("em", "em")?;
        let ini = expressao(c)?;
        if c.aceitar("ate") {
            let ate = expressao(c)?;
            let corpo = bloco_faca(c)?;
            return Ok(st(StK::ParaDe(n, ini, ate, None, corpo), linha, span));
        }
        let corpo = bloco_faca(c)?;
        return Ok(st(StK::ParaCada(n, ini, corpo), linha, span));
    }
    if c.aceitar("retorna") {
        if c.eh_nl() || c.no_fim() || c.op(";") || c.eh_algum(FIM_DE_BLOCO) {
            fim(c)?;
            return Ok(st(StK::Retorna(None), linha, span));
        }
        let v = expressao(c)?;
        fim(c)?;
        return Ok(st(StK::Retorna(Some(v)), linha, span));
    }
    let s = dinamica::simples(c, &PERFIL)?;
    fim(c)?;
    Ok(s)
}

/// `se c então [faça] ... [fim] senão [se ... | faça ... fim | ... fim]`.
fn se(c: &mut Cursor) -> R<St> {
    let linha = c.linha();
    let span = c.span();
    c.avancar();
    let cond = expressao(c)?;
    c.esperar("entao", "então")?;
    if c.eh("faca") {
        let corpo = bloco_faca(c)?;
        // o `senão` pode vir na mesma linha do `fim` ou na seguinte
        let mut k = 0;
        while matches!(c.ver(k).k, TokK::NovaLinha) {
            k += 1;
        }
        let senao = if c.eh_em(k, "senao") {
            c.pular_nl();
            c.avancar();
            Some(resto_senao(c)?)
        } else {
            None
        };
        return Ok(st(StK::Se(cond, corpo, senao), linha, span));
    }
    let corpo = instrucoes(c, &["senao", "fim"]);
    let senao = if c.aceitar("senao") {
        Some(resto_senao(c)?)
    } else {
        esperar_fim(c)?;
        None
    };
    Ok(st(StK::Se(cond, corpo, senao), linha, span))
}

/// O que vem depois de `senão`. Com `faça`, o bloco fecha com o próprio
/// `fim`; sem ele, o `fim` é o do `se` inteiro.
fn resto_senao(c: &mut Cursor) -> R<Vec<St>> {
    if c.eh("se") {
        return Ok(vec![se(c)?]);
    }
    if c.eh("faca") {
        return bloco_faca(c);
    }
    let corpo = instrucoes(c, &["fim"]);
    esperar_fim(c)?;
    Ok(corpo)
}

// ----------------------------------------------------------------------
// Bibliotecas (`Matemática.raiz(x)`, `Lista.tamanho(l)`)
// ----------------------------------------------------------------------

fn funcao_da_biblioteca(espaco: &str, nome: &str) -> Option<&'static str> {
    let espaco = sem_acentos(espaco).to_lowercase();
    let nome = sem_acentos(nome).to_lowercase();
    Some(match (espaco.as_str(), nome.as_str()) {
        ("matematica", "raiz") => "raiz",
        ("matematica", "potencia") => "potencia",
        ("matematica", "absoluto") | ("matematica", "abs") => "absoluto",
        ("matematica", "arredondar") => "arredondar",
        ("matematica", "minimo") => "minimo",
        ("matematica", "maximo") => "maximo",
        ("lista" | "texto", "tamanho") => "tamanho",
        _ => return None,
    })
}

const ESPACOS: &[&str] = &["matematica", "lista", "texto", "saida", "data"];

fn bibliotecas_ex(e: &mut Ex, diags: &mut Vec<Diagnostico>) {
    if let ExK::Chamada(f, args) = &mut e.k {
        for a in args.iter_mut() {
            bibliotecas_ex(a, diags);
        }
        if let ExK::Membro(alvo, metodo) = &f.k {
            if let ExK::Nome(espaco) = &alvo.k {
                if ESPACOS.contains(&sem_acentos(espaco).to_lowercase().as_str()) {
                    match funcao_da_biblioteca(espaco, metodo) {
                        Some(g) => {
                            let s = f.span;
                            **f = ex(ExK::Nome(g.into()), s);
                        }
                        None => diags.push(
                            Diagnostico::erro(
                                "E1506",
                                format!(
                                    "a função `{espaco}.{metodo}` do Tenda ainda não é traduzida para Gandr"
                                ),
                            )
                            .em(f.span, "recurso não suportado"),
                        ),
                    }
                    return;
                }
            }
        }
        bibliotecas_ex(f, diags);
        return;
    }
    match &mut e.k {
        ExK::Binaria(_, a, b) | ExK::Indice(a, b) => {
            bibliotecas_ex(a, diags);
            bibliotecas_ex(b, diags);
        }
        ExK::Unaria(_, a) | ExK::Membro(a, _) => bibliotecas_ex(a, diags),
        ExK::Vetor(v) => v.iter_mut().for_each(|x| bibliotecas_ex(x, diags)),
        ExK::Dicionario(p) => p.iter_mut().for_each(|(k, v)| {
            bibliotecas_ex(k, diags);
            bibliotecas_ex(v, diags);
        }),
        _ => {}
    }
}

fn bibliotecas(sts: &mut [St], diags: &mut Vec<Diagnostico>) {
    for s in sts {
        match &mut s.k {
            StK::Var(d, _) => d.iter_mut().for_each(|(_, v)| {
                if let Some(v) = v {
                    bibliotecas_ex(v, diags);
                }
            }),
            StK::Expr(e) | StK::Retorna(Some(e)) => bibliotecas_ex(e, diags),
            StK::Atrib(a, _, v) => {
                bibliotecas_ex(a, diags);
                bibliotecas_ex(v, diags);
            }
            StK::Escreva(args, _) => args.iter_mut().for_each(|a| bibliotecas_ex(a, diags)),
            StK::Se(cond, a, b) => {
                bibliotecas_ex(cond, diags);
                bibliotecas(a, diags);
                if let Some(b) = b {
                    bibliotecas(b, diags);
                }
            }
            StK::Enquanto(cond, corpo) | StK::ParaCada(_, cond, corpo) => {
                bibliotecas_ex(cond, diags);
                bibliotecas(corpo, diags);
            }
            StK::ParaDe(_, a, b, _, corpo) => {
                bibliotecas_ex(a, diags);
                bibliotecas_ex(b, diags);
                bibliotecas(corpo, diags);
            }
            StK::Funcao(_, _, corpo, _) => bibliotecas(corpo, diags),
            _ => {}
        }
    }
}
