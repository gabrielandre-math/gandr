//! Analisador sintático do Mapler (`.mapler`), a linguagem de ensino da
//! UFMA: seção `variaveis` com `nome: tipo;`, programa entre `inicio` e
//! `fim`, `<-` para atribuir, `escrever` e `ler` sem parênteses e blocos
//! fechados por `fim se`, `fim enquanto` e `fim para`.
//!
//! Módulos (`nome: modulo;` na seção de variáveis) são procedimentos sem
//! parâmetros, definidos depois do programa com `modulo nome; inicio ... fim;`
//! e chamados só pelo nome. O Mapler não diferencia maiúsculas.

use crate::arvore::*;
use crate::classico::{self, instr, simples, Perfil};
use crate::cursor::{Cursor, Falha, R};
use crate::lexico::{self, Config, TokK};
use gandr_diagnosticos::Diagnostico;
use std::collections::HashSet;

const CONFIG: Config = Config {
    comentario_cerquilha: false,
    comentario_barras: true,
    comentario_chaves: false,
    comentario_bloco: true,
    escapes: true,
    aspas_simples_caractere: false,
    aspas_simples: true,
    texto_multilinha: false,
    operadores: &[
        "<-", "<=", ">=", "<>", "..", "←", "+", "-", "*", "/", "%", "^", "=", "<", ">", "(", ")",
        "[", "]", ",", ";", ":", ".",
    ],
};

const FINS: &[&str] = &["fim", "senao", "ate"];

const PERFIL: Perfil = Perfil {
    igual: &["="],
    diferente: &["<>"],
    logicos_c: false,
    reservadas: FINS,
    prefixo_chamada: None,
};

pub fn analisar(texto: &str) -> (Programa, Vec<Diagnostico>) {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let mut c = Cursor::new(lex.tokens, true);
    c.diags = lex.diagnosticos;
    let mut p = Programa::default();
    let mut modulos = HashSet::new();
    let _ = programa(&mut c, &mut p, &mut modulos);
    for f in &p.funcoes {
        modulos.insert(lexico::chave(&f.nome));
    }
    // módulos chamados só pelo nome (podem vir antes da definição)
    chamar_modulos(&mut p.principal, &modulos);
    for f in &mut p.funcoes {
        chamar_modulos(&mut f.corpo, &modulos);
    }
    (p, c.diags)
}

fn chamar_modulos(corpo: &mut [Instr], modulos: &HashSet<String>) {
    for i in corpo {
        match &mut i.k {
            InstrK::Expressao(e) => {
                if let ExprK::Nome(n) = &e.k {
                    if modulos.contains(&lexico::chave(n)) {
                        e.k = ExprK::Chamada(n.clone(), Vec::new());
                    }
                }
            }
            InstrK::Se(_, a, b) => {
                chamar_modulos(a, modulos);
                if let Some(b) = b {
                    chamar_modulos(b, modulos);
                }
            }
            InstrK::Enquanto(_, c) | InstrK::RepitaAte(c, _) | InstrK::ParaVg { corpo: c, .. } => {
                chamar_modulos(c, modulos)
            }
            _ => {}
        }
    }
}

fn expressao(c: &mut Cursor) -> R<Expr> {
    classico::expressao(c, &PERFIL)
}

/// Fim de instrução: `;`, quebra de linha ou fim do arquivo.
fn fim(c: &mut Cursor) -> R<()> {
    if c.aceitar_op(";") || c.eh_nl() || c.no_fim() {
        c.pular_nl();
        Ok(())
    } else {
        Err(c.esperava("`;`"))
    }
}

fn programa(c: &mut Cursor, p: &mut Programa, modulos: &mut HashSet<String>) -> R<()> {
    c.pular_nl();
    // `algoritmo nome;` opcional
    if c.aceitar("algoritmo") || c.aceitar("programa") {
        while !c.eh_nl() && !c.no_fim() && !c.op(";") {
            c.avancar();
        }
        fim(c)?;
    }
    if c.aceitar("variaveis") {
        c.pular_nl();
        declaracoes(c, &mut p.globais, modulos);
    }
    c.esperar("inicio", "inicio")?;
    c.pular_nl();
    p.principal = instrucoes(c);
    p.linha_fim = c.linha();
    c.esperar("fim", "fim")?;
    c.aceitar_op(".");
    c.aceitar_op(";");
    loop {
        c.pular_nl();
        if c.no_fim() {
            break;
        }
        if c.eh("modulo") || matches!(c.ver(1).k, TokK::Nome(ref n) if lexico::chave(n) == "modulo")
        {
            match modulo(c) {
                Ok(f) => p.funcoes.push(f),
                Err(_) => c.sincronizar(),
            }
        } else {
            let _ = c.esperava("um módulo (`modulo nome;`) ou o fim do arquivo");
            c.sincronizar();
        }
        if c.demais_erros() {
            return Err(Falha);
        }
    }
    Ok(())
}

fn declaracoes(c: &mut Cursor, saida: &mut Vec<DeclVar>, modulos: &mut HashSet<String>) {
    while !c.eh("inicio") && !c.no_fim() {
        if let Err(Falha) = declaracao(c, saida, modulos) {
            c.sincronizar();
        }
        c.pular_nl();
        if c.demais_erros() {
            return;
        }
    }
}

fn declaracao(c: &mut Cursor, saida: &mut Vec<DeclVar>, modulos: &mut HashSet<String>) -> R<()> {
    let linha = c.linha();
    let mut nomes = vec![c.nome()?];
    while c.aceitar_op(",") {
        nomes.push(c.nome()?);
    }
    c.esperar_op(":")?;
    if c.aceitar("modulo") {
        for (n, _) in nomes {
            modulos.insert(lexico::chave(&n));
        }
        return fim(c);
    }
    let (t, dims) = tipo(c)?;
    fim(c)?;
    for (n, s) in nomes {
        saida.push(DeclVar {
            nome: n,
            tipo: t.clone(),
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
    let (n, _) = c.nome()?;
    match classico::tipo_simples(&n) {
        Some(Tipo::Caractere) => Ok((Tipo::Texto, Vec::new())),
        Some(t) => Ok((t, Vec::new())),
        None => {
            c.i -= 1;
            Err(c.esperava("um tipo (`inteiro`, `real`, `cadeia`, `caractere` ou `logico`)"))
        }
    }
}

/// `modulo nome;` (ou `nome modulo`), `inicio`, instruções e `fim;`.
fn modulo(c: &mut Cursor) -> R<Funcao> {
    let linha = c.linha();
    let nome = if c.aceitar("modulo") {
        c.nome()?.0
    } else {
        let n = c.nome()?.0;
        c.esperar("modulo", "modulo")?;
        n
    };
    fim(c)?;
    let mut locais = Vec::new();
    if c.aceitar("variaveis") {
        c.pular_nl();
        let mut nada = HashSet::new();
        declaracoes(c, &mut locais, &mut nada);
    }
    c.esperar("inicio", "inicio")?;
    c.pular_nl();
    let corpo = instrucoes(c);
    let linha_fim = c.linha();
    c.esperar("fim", "fim")?;
    c.aceitar_op(";");
    Ok(Funcao {
        nome,
        params: Vec::new(),
        retorno: Tipo::Vazio,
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

/// `fim se`, `fim enquanto`, `fim para` (com o `;` opcional).
fn fechar(c: &mut Cursor, palavra: &str) -> R<()> {
    c.esperar("fim", &format!("fim {palavra}"))?;
    c.esperar(palavra, palavra)?;
    Ok(())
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
            fechar(c, "se")?;
            instr(InstrK::Se(cond, entao, senao), span, linha)
        }
        "enquanto" => {
            c.avancar();
            let cond = expressao(c)?;
            c.esperar("faca", "faca")?;
            let corpo = instrucoes(c);
            fechar(c, "enquanto")?;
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
            fechar(c, "para")?;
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
        "interrompa" => {
            c.avancar();
            instr(InstrK::Interrompa, span, linha)
        }
        _ => {
            let alvo = classico::posfixa(c, &PERFIL)?;
            if c.aceitar_op("<-") || c.aceitar_op("←") {
                let valor = expressao(c)?;
                instr(InstrK::Atrib(alvo, valor), span, linha)
            } else if matches!(alvo.k, ExprK::Chamada(..) | ExprK::Nome(_)) {
                instr(InstrK::Expressao(alvo), span, linha)
            } else {
                return Err(c.esperava("`<-`"));
            }
        }
    };
    fim(c)?;
    Ok(i)
}
