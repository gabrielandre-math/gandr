//! Analisador sintático do BIRL (`.birl`), a linguagem humorística feita
//! com bordões de academia: um C em que as palavras-chave são frases.
//!
//! | BIRL                          | C               |
//! |-------------------------------|-----------------|
//! | `HORA DO SHOW` ... `BIRL`     | `int main()`    |
//! | `CE QUER VER ESSA PORRA? (…)` | `printf(…)`     |
//! | `QUE QUE CE QUER MONSTRAO? (…)`| `scanf(…)`     |
//! | `ELE QUE A GENTE QUER? (…)`   | `if (…)`        |
//! | `QUE NAO VAI DAR O QUE? (…)`  | `else if (…)`   |
//! | `NAO VAI DAR NAO`             | `else`          |
//! | `NEGATIVA BAMBAM (…)`         | `while (…)`     |
//! | `MAIS QUERO MAIS (…; …; …)`   | `for (…; …; …)` |
//! | `OH O HOME AI PO (T f(…))`    | função          |
//! | `AJUDA O MALUCO TA DOENTE f`  | chamada         |
//! | `BORA CUMPADE x`              | `return x`      |
//! | `SAI FILHO` / `VAMO`          | `break` / `continue` |
//! | `MONSTRO`, `MONSTRINHO`, `MONSTRAO`, `BICEPS` | inteiros |
//! | `TRAPEZIO`, `TRAPEZIO DESCENDENTE` | reais      |
//! | `FRANGO`                      | caractere/texto |
//!
//! Antes da análise, cada frase vira um token só (o nome da frase), para o
//! analisador tratar a frase como uma palavra-chave. O formato do `printf`
//! (`%d`, `%5.2f`, `%s`...) é lido na tradução e vira as partes do
//! `escreva` do Gandr.

use crate::arvore::*;
use crate::classico::{self, instr, Perfil};
use crate::cursor::{Cursor, Falha, R};
use crate::lexico::{self, Config, Tok, TokK};
use gandr_diagnosticos::{Diagnostico, Span};
use std::collections::HashSet;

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
        "++", "--", "+=", "-=", "*=", "/=", "%=", "==", "!=", "<=", ">=", "&&", "||", "+", "-",
        "*", "/", "%", "=", "<", ">", "(", ")", "[", "]", "{", "}", ",", ";", ":", ".", "!", "?",
        "&",
    ],
};

/// As frases do BIRL; as que terminam em `?` levam o `?` junto.
const FRASES: &[(&[&str], bool)] = &[
    (&["hora", "do", "show"], false),
    (&["ce", "quer", "ver", "essa", "porra"], true),
    (&["que", "que", "ce", "quer", "monstrao"], true),
    (&["ele", "que", "a", "gente", "quer"], true),
    (&["que", "nao", "vai", "dar", "o", "que"], true),
    (&["nao", "vai", "dar", "nao"], false),
    (&["mais", "quero", "mais"], false),
    (&["negativa", "bambam"], false),
    (&["oh", "o", "home", "ai", "po"], false),
    (&["ajuda", "o", "maluco", "ta", "doente"], false),
    (&["bora", "cumpade"], false),
    (&["sai", "filho"], false),
    (&["trapezio", "descendente"], false),
];

const MOSTRAR: &str = "ce quer ver essa porra";
const LER: &str = "que que ce quer monstrao";
const SE: &str = "ele que a gente quer";
const SENAO_SE: &str = "que nao vai dar o que";
const SENAO: &str = "nao vai dar nao";
const PARA: &str = "mais quero mais";
const ENQUANTO: &str = "negativa bambam";
const FUNCAO: &str = "oh o home ai po";
const CHAMAR: &str = "ajuda o maluco ta doente";
const RETORNE: &str = "bora cumpade";
const PARE: &str = "sai filho";
const PRINCIPAL: &str = "hora do show";

const FINS: &[&str] = &["birl", SENAO_SE, SENAO];

const PERFIL: Perfil = Perfil {
    igual: &["=="],
    diferente: &["!="],
    logicos_c: true,
    reservadas: FINS,
    prefixo_chamada: Some(CHAMAR),
};

/// Junta cada frase num token só.
fn juntar_frases(toks: Vec<Tok>) -> Vec<Tok> {
    let mut saida = Vec::with_capacity(toks.len());
    let mut i = 0;
    'fora: while i < toks.len() {
        for (palavras, interrogacao) in FRASES {
            let n = palavras.len();
            let casa = (0..n).all(|k| {
                matches!(toks.get(i + k).map(|t| &t.k), Some(TokK::Nome(w)) if lexico::chave(w) == palavras[k])
            });
            if !casa {
                continue;
            }
            let mut fim = i + n;
            if *interrogacao && toks.get(fim).is_some_and(|t| t.eh_op("?")) {
                fim += 1;
            }
            // `BORA CUMPADE!!!` também vale
            while palavras[0] == "bora" && toks.get(fim).is_some_and(|t| t.eh_op("!")) {
                fim += 1;
            }
            let span = Span {
                inicio: toks[i].span.inicio,
                fim: toks[fim - 1].span.fim,
            };
            saida.push(Tok {
                k: TokK::Nome(palavras.join(" ")),
                span,
                linha: toks[i].linha,
            });
            i = fim;
            continue 'fora;
        }
        saida.push(toks[i].clone());
        i += 1;
    }
    saida
}

pub fn analisar(texto: &str) -> (Programa, Vec<Diagnostico>) {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let toks = juntar_frases(lex.tokens);
    let mut c = Cursor::new(toks, true);
    c.diags = lex.diagnosticos;
    let mut p = Programa::default();
    let _ = programa(&mut c, &mut p);
    let funcoes: HashSet<String> = p.funcoes.iter().map(|f| f.nome.clone()).collect();
    chamar_sem_parenteses(&mut p.principal, &funcoes);
    for f in &mut p.funcoes {
        chamar_sem_parenteses(&mut f.corpo, &funcoes);
    }
    (p, c.diags)
}

/// `AJUDA O MALUCO TA DOENTE NOME;` chama a função sem argumentos.
fn chamar_sem_parenteses(corpo: &mut [Instr], funcoes: &HashSet<String>) {
    for i in corpo {
        match &mut i.k {
            InstrK::Expressao(e) => {
                if let ExprK::Nome(n) = &e.k {
                    if funcoes.contains(n) {
                        e.k = ExprK::Chamada(n.clone(), Vec::new());
                    }
                }
            }
            InstrK::Se(_, a, b) => {
                chamar_sem_parenteses(a, funcoes);
                if let Some(b) = b {
                    chamar_sem_parenteses(b, funcoes);
                }
            }
            InstrK::Enquanto(_, c) | InstrK::ParaC { corpo: c, .. } => {
                chamar_sem_parenteses(c, funcoes)
            }
            _ => {}
        }
    }
}

fn expressao(c: &mut Cursor) -> R<Expr> {
    c.aceitar(CHAMAR);
    classico::expressao(c, &PERFIL)
}

fn fim(c: &mut Cursor) -> R<()> {
    if c.aceitar_op(";") || c.eh_nl() || c.no_fim() || c.eh_algum(FINS) {
        c.pular_nl();
        Ok(())
    } else {
        Err(c.esperava("`;`"))
    }
}

fn programa(c: &mut Cursor, p: &mut Programa) -> R<()> {
    let mut viu = false;
    loop {
        c.pular_nl();
        if c.no_fim() {
            break;
        }
        if c.eh(FUNCAO) {
            match funcao(c) {
                Ok(f) => p.funcoes.push(f),
                Err(_) => pular_bloco(c),
            }
        } else if c.aceitar(PRINCIPAL) {
            viu = true;
            let mut corpo = instrucoes(c);
            // `BORA CUMPADE 0;` no fim do programa só termina o programa
            if matches!(
                corpo.last(),
                Some(Instr {
                    k: InstrK::Retorne(_),
                    ..
                })
            ) {
                corpo.pop();
            }
            p.principal = corpo;
            p.linha_fim = c.linha();
            c.esperar("birl", "BIRL")?;
        } else {
            let _ = c.esperava("`HORA DO SHOW` ou `OH O HOME AI PO`");
            c.sincronizar();
        }
        if c.demais_erros() {
            return Err(Falha);
        }
    }
    if !viu {
        let _ = c.esperava("`HORA DO SHOW`");
    }
    Ok(())
}

fn pular_bloco(c: &mut Cursor) {
    while !c.no_fim() && !c.eh("birl") {
        c.avancar();
    }
    c.avancar();
}

fn tipo_birl(n: &str) -> Option<Tipo> {
    Some(match lexico::chave(n).as_str() {
        "monstro" | "monstrinho" | "monstrao" | "biceps" => Tipo::Inteiro,
        "trapezio" | "trapezio descendente" => Tipo::Real,
        "frango" => Tipo::Texto,
        _ => return None,
    })
}

fn eh_tipo(c: &Cursor) -> bool {
    matches!(&c.tok().k, TokK::Nome(n) if tipo_birl(n).is_some())
}

/// `MONSTRO X = 1, Y;` (sem o `;`, que fica para quem chama).
fn declaracao(c: &mut Cursor) -> R<Vec<DeclVar>> {
    let linha = c.linha();
    let (n, _) = c.nome()?;
    let t = tipo_birl(&n).unwrap_or(Tipo::Desconhecido);
    let mut v = Vec::new();
    loop {
        let (nome, span) = c.nome()?;
        let mut dims = Vec::new();
        while c.aceitar_op("[") {
            let tamanho = Some(expressao(c)?);
            c.esperar_op("]")?;
            // `FRANGO NOME[20]` é um texto
            if t != Tipo::Texto {
                dims.push(Dim {
                    base: None,
                    tamanho,
                });
            }
        }
        let valor = if c.aceitar_op("=") {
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
    Ok(v)
}

fn funcao(c: &mut Cursor) -> R<Funcao> {
    let linha = c.linha();
    c.avancar();
    c.esperar_op("(")?;
    let retorno = if eh_tipo(c) {
        let (n, _) = c.nome()?;
        tipo_birl(&n).unwrap_or(Tipo::Desconhecido)
    } else {
        Tipo::Vazio
    };
    let (nome, _) = c.nome()?;
    let mut params = Vec::new();
    if c.aceitar_op("(") {
        while !c.op(")") {
            if !eh_tipo(c) {
                return Err(c.esperava("o tipo do parâmetro (`MONSTRO`, `TRAPEZIO`, `FRANGO`...)"));
            }
            let (t, _) = c.nome()?;
            let (n, _) = c.nome()?;
            params.push(Param {
                nome: n,
                tipo: tipo_birl(&t).unwrap_or(Tipo::Desconhecido),
                por_ref: false,
            });
            if !c.aceitar_op(",") {
                break;
            }
        }
        c.esperar_op(")")?;
    }
    c.esperar_op(")")?;
    let corpo = instrucoes(c);
    let linha_fim = c.linha();
    c.esperar("birl", "BIRL")?;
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

fn condicao(c: &mut Cursor) -> R<Expr> {
    c.esperar_op("(")?;
    let e = expressao(c)?;
    c.esperar_op(")")?;
    Ok(e)
}

/// Atribuição, incremento ou chamada (sem o `;`).
fn simples(c: &mut Cursor) -> R<Instr> {
    let span = c.span();
    let linha = c.linha();
    if eh_tipo(c) {
        return Ok(instr(InstrK::Decl(declaracao(c)?), span, linha));
    }
    c.aceitar(CHAMAR);
    let alvo = classico::posfixa(c, &PERFIL)?;
    for (o, b) in [
        ("+=", Bin::Soma),
        ("-=", Bin::Sub),
        ("*=", Bin::Mul),
        ("/=", Bin::Div),
        ("%=", Bin::Resto),
    ] {
        if c.aceitar_op(o) {
            let v = expressao(c)?;
            return Ok(instr(InstrK::AtribOp(alvo, b, v), span, linha));
        }
    }
    if c.aceitar_op("++") {
        return Ok(instr(InstrK::Incremento(alvo, 1), span, linha));
    }
    if c.aceitar_op("--") {
        return Ok(instr(InstrK::Incremento(alvo, -1), span, linha));
    }
    if c.aceitar_op("=") {
        let v = expressao(c)?;
        return Ok(instr(InstrK::Atrib(alvo, v), span, linha));
    }
    if matches!(alvo.k, ExprK::Chamada(..) | ExprK::Nome(_)) {
        return Ok(instr(InstrK::Expressao(alvo), span, linha));
    }
    Err(c.esperava("`=`"))
}

fn instrucao(c: &mut Cursor) -> R<Instr> {
    let span = c.span();
    let linha = c.linha();
    let palavra = match &c.tok().k {
        TokK::Nome(n) => lexico::chave(n),
        _ => String::new(),
    };
    let i = match palavra.as_str() {
        MOSTRAR => {
            c.avancar();
            let (args, _) = classico::argumentos(c, &PERFIL)?;
            instr(
                InstrK::Escreva {
                    args: formatar(c, args)?,
                    quebra: false,
                },
                span,
                linha,
            )
        }
        LER => {
            c.avancar();
            c.esperar_op("(")?;
            // o formato (`"%d"`) não importa: o Gandr lê pelo tipo da variável
            if matches!(c.tok().k, TokK::Texto(_)) {
                c.avancar();
                c.esperar_op(",")?;
            }
            let mut alvos = Vec::new();
            loop {
                c.aceitar_op("&");
                alvos.push(classico::posfixa(c, &PERFIL)?);
                if !c.aceitar_op(",") {
                    break;
                }
            }
            c.esperar_op(")")?;
            instr(InstrK::Leia(alvos), span, linha)
        }
        SE => return se(c),
        ENQUANTO => {
            c.avancar();
            let cond = condicao(c)?;
            let corpo = instrucoes(c);
            c.esperar("birl", "BIRL")?;
            return Ok(instr(InstrK::Enquanto(cond, corpo), span, linha));
        }
        PARA => {
            c.avancar();
            c.esperar_op("(")?;
            let inicio = if c.op(";") {
                None
            } else {
                Some(Box::new(simples(c)?))
            };
            c.esperar_op(";")?;
            let condicao = if c.op(";") { None } else { Some(expressao(c)?) };
            c.esperar_op(";")?;
            let passo = if c.op(")") {
                None
            } else {
                Some(Box::new(simples(c)?))
            };
            c.esperar_op(")")?;
            let corpo = instrucoes(c);
            c.esperar("birl", "BIRL")?;
            return Ok(instr(
                InstrK::ParaC {
                    inicio,
                    condicao,
                    passo,
                    corpo,
                },
                span,
                linha,
            ));
        }
        RETORNE => {
            c.avancar();
            let v = if c.op(";") || c.eh_nl() || c.no_fim() {
                None
            } else {
                Some(expressao(c)?)
            };
            instr(InstrK::Retorne(v), span, linha)
        }
        PARE => {
            c.avancar();
            instr(InstrK::Interrompa, span, linha)
        }
        "vamo" => {
            c.avancar();
            let s = span;
            c.erro(
                "E1506",
                "`VAMO` (continuar o laço) ainda não é traduzido para Gandr",
                s,
                "recurso não suportado",
            );
            return Err(Falha);
        }
        _ => simples(c)?,
    };
    fim(c)?;
    Ok(i)
}

fn se(c: &mut Cursor) -> R<Instr> {
    let span = c.span();
    let linha = c.linha();
    c.avancar();
    let cond = condicao(c)?;
    let entao = instrucoes(c);
    let senao = if c.eh(SENAO_SE) {
        // o próximo ramo faz o papel de um `se` e divide o mesmo `BIRL`
        return Ok(instr(
            InstrK::Se(cond, entao, Some(vec![se(c)?])),
            span,
            linha,
        ));
    } else if c.aceitar(SENAO) {
        Some(instrucoes(c))
    } else {
        None
    };
    c.esperar("birl", "BIRL")?;
    Ok(instr(InstrK::Se(cond, entao, senao), span, linha))
}

/// Lê o formato do `printf` e devolve as partes do `escreva`.
fn formatar(c: &mut Cursor, args: Vec<Expr>) -> R<Vec<ArgEscreva>> {
    let mut args = args.into_iter();
    let Some(primeiro) = args.next() else {
        return Ok(Vec::new());
    };
    let ExprK::Texto(formato) = &primeiro.k else {
        // sem formato: escreve os valores como estão
        return Ok(classico::simples(
            std::iter::once(primeiro).chain(args).collect(),
        ));
    };
    let (span, linha) = (primeiro.span, primeiro.linha);
    let texto = |s: &str| ArgEscreva {
        valor: Expr::novo(ExprK::Texto(s.to_string()), span, linha),
        largura: None,
        casas: None,
    };
    let numero = |n: i64| Expr::novo(ExprK::Inteiro(n), span, linha);
    let mut partes = Vec::new();
    let mut atual = String::new();
    let cs: Vec<char> = formato.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] != '%' {
            atual.push(cs[i]);
            i += 1;
            continue;
        }
        if cs.get(i + 1) == Some(&'%') {
            atual.push('%');
            i += 2;
            continue;
        }
        i += 1;
        // opções, largura e precisão: `%-5.2f`
        while i < cs.len() && matches!(cs[i], '-' | '+' | ' ' | '0' | '#') {
            i += 1;
        }
        let mut largura = String::new();
        while i < cs.len() && cs[i].is_ascii_digit() {
            largura.push(cs[i]);
            i += 1;
        }
        let mut precisao = None;
        if i < cs.len() && cs[i] == '.' {
            i += 1;
            let mut p = String::new();
            while i < cs.len() && cs[i].is_ascii_digit() {
                p.push(cs[i]);
                i += 1;
            }
            precisao = Some(p.parse::<i64>().unwrap_or(0));
        }
        while i < cs.len() && matches!(cs[i], 'l' | 'h') {
            i += 1;
        }
        let conv = cs.get(i).copied().unwrap_or(' ');
        i += 1;
        if !matches!(conv, 'd' | 'i' | 'u' | 'f' | 'g' | 'c' | 's' | 'e') {
            c.erro(
                "E1506",
                format!("o formato `%{conv}` do printf ainda não é traduzido para Gandr"),
                span,
                "use %d, %f, %c ou %s",
            );
            return Err(Falha);
        }
        let Some(valor) = args.next() else {
            c.erro(
                "E1504",
                "o formato pede mais valores do que os que vêm depois dele",
                span,
                "falta um valor para este formato",
            );
            return Err(Falha);
        };
        if !atual.is_empty() {
            partes.push(texto(&atual));
            atual.clear();
        }
        let largura = largura.parse::<i64>().ok().map(numero);
        let casas = match conv {
            'f' | 'e' => Some(numero(precisao.unwrap_or(6))),
            _ => precisao.map(numero),
        };
        partes.push(ArgEscreva {
            valor,
            largura,
            casas,
        });
    }
    if !atual.is_empty() {
        partes.push(texto(&atual));
    }
    Ok(partes)
}
