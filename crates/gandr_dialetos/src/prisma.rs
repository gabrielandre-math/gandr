//! Tradutor do Prisma (`.prisma`), o Lua em português de Adalberto Amorim
//! Felipe que a outra linguagem oferece como dialeto.
//!
//! O tradutor monta a árvore da outra linguagem e usa o emissor dela. O que é
//! próprio do Prisma vira Gandr antes da emissão:
//!
//! - `local x = 1` declara; `x = 1` sem `local` também declara na primeira
//!   vez (como as globais do Lua);
//! - `a .. b` junta como texto, `#x` é o tamanho e `a /. b` é a divisão
//!   inteira;
//! - `cond ? a ou b` é o valor condicional;
//! - `para i = 1, 10, 2 faca ... fim` é o laço numérico (o fim entra) e
//!   `para cada x em lista inicio ... fim` percorre uma lista;
//! - `-- ...` e `--[[ ... ]]` são comentários.

use crate::cursor::{Cursor, Falha, R};
use crate::compat::{emitir, ex, Ex, ExK, St, StK};
use crate::dinamica::{self, Perfil};
use crate::lexico::{self, Config};
use crate::pitugues::{declarar_implicitas, ordenar};
use crate::{Dialeto, Traducao};
use gandr_diagnosticos::Span;

const CONFIG: Config = Config {
    comentario_chaves: false,
    comentario_cerquilha: false,
    comentario_barras: false,
    comentario_bloco: false,
    escapes: true,
    aspas_simples_caractere: false,
    aspas_simples: true,
    texto_multilinha: false,
    operadores: &[
        "==", "~=", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "..", "/.", "+", "-", "*", "/",
        "%", "^", "=", "<", ">", "(", ")", "[", "]", "{", "}", ",", ";", ":", ".", "#", "?",
    ],
};

/// Palavras que terminam um bloco.
const FIM_DE_BLOCO: &[&str] = &["fim", "senao", "senaose", "caso", "padrao", "ate"];

const PERFIL: Perfil = Perfil {
    concatenacao: true,
    tamanho: true,
    ternario_ou: true,
    tem: false,
    reservadas: FIM_DE_BLOCO,
};

pub fn traduzir(nome: &str, texto: &str) -> Traducao {
    let limpo = sem_comentarios(texto);
    let lex = lexico::tokenizar(&limpo, &CONFIG);
    let mut c = Cursor::new(lex.tokens, false);
    c.diags = lex.diagnosticos;
    let mut programa = instrucoes(&mut c, &[]);
    declarar_implicitas(&mut programa);
    let mut diags = c.diags;
    ordenar(&mut diags);
    emitir(Dialeto::Prisma, nome, &programa, diags)
}

/// Troca os comentários `--` e `--[[ ... ]]` por espaços, mantendo as
/// posições e as quebras de linha (o léxico comum não conhece `--`).
fn sem_comentarios(texto: &str) -> String {
    let cs: Vec<char> = texto.chars().collect();
    let mut saida = String::with_capacity(texto.len());
    let mut i = 0;
    let mut aspas: Option<char> = None;
    let apagar = |c: char, saida: &mut String| {
        if c == '\n' {
            saida.push('\n');
        } else {
            for _ in 0..c.len_utf8() {
                saida.push(' ');
            }
        }
    };
    while i < cs.len() {
        let c = cs[i];
        if let Some(q) = aspas {
            saida.push(c);
            if c == '\\' && i + 1 < cs.len() {
                saida.push(cs[i + 1]);
                i += 2;
                continue;
            }
            if c == q || c == '\n' {
                aspas = None;
            }
            i += 1;
            continue;
        }
        if c == '"' || c == '\'' {
            aspas = Some(c);
            saida.push(c);
            i += 1;
            continue;
        }
        if c == '-' && cs.get(i + 1) == Some(&'-') {
            let bloco = cs.get(i + 2) == Some(&'[') && cs.get(i + 3) == Some(&'[');
            while i < cs.len() {
                if bloco {
                    if cs[i] == ']' && cs.get(i + 1) == Some(&']') {
                        apagar(' ', &mut saida);
                        apagar(' ', &mut saida);
                        i += 2;
                        break;
                    }
                } else if cs[i] == '\n' {
                    break;
                }
                apagar(cs[i], &mut saida);
                i += 1;
            }
            continue;
        }
        saida.push(c);
        i += 1;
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
                // parado no fim do bloco: deixa o bloco de fora fechar-se
                if !terminou(c, fim) {
                    c.sincronizar();
                }
            }
        }
    }
    v
}

/// Fim de instrução: quebra de linha, `;`, o fim do arquivo ou uma palavra
/// que fecha o bloco, que pode vir na mesma linha.
fn fim(c: &mut Cursor) -> R<()> {
    if c.aceitar_op(";") || c.eh_nl() || terminou(c, FIM_DE_BLOCO) {
        Ok(())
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

/// Abertura do corpo de um laço: `faca` ou `inicio`.
fn abertura(c: &mut Cursor) -> R<()> {
    if c.aceitar("faca") || c.aceitar("inicio") {
        Ok(())
    } else {
        Err(c.esperava("`faca` ou `inicio`"))
    }
}

fn expressao(c: &mut Cursor) -> R<Ex> {
    dinamica::expressao(c, &PERFIL)
}

fn instrucao(c: &mut Cursor) -> R<St> {
    let linha = c.linha();
    let span = c.span();
    if c.aceitar("local") {
        if c.eh("funcao") {
            return funcao(c);
        }
        let mut nomes = vec![c.nome()?.0];
        while c.aceitar_op(",") {
            nomes.push(c.nome()?.0);
        }
        let mut valores = Vec::new();
        if c.aceitar_op("=") {
            valores.push(expressao(c)?);
            while c.aceitar_op(",") {
                valores.push(expressao(c)?);
            }
        }
        if valores.len() > nomes.len() {
            let s = valores[nomes.len()].span;
            c.erro(
                "E1504",
                "há mais valores do que nomes nesta declaração",
                s,
                "valor sem nome",
            );
            return Err(Falha);
        }
        fim(c)?;
        let mut valores = valores.into_iter();
        let decl = nomes.into_iter().map(|n| (n, valores.next())).collect();
        return Ok(st(StK::Var(decl, false), linha, span));
    }
    if c.eh("funcao") {
        return funcao(c);
    }
    if c.eh("imprima") || c.eh("escreva") {
        c.avancar();
        let (args, _) = dinamica::argumentos(c, &PERFIL)?;
        fim(c)?;
        return Ok(st(StK::Escreva(args, true), linha, span));
    }
    if c.eh("se") {
        return se(c);
    }
    if c.aceitar("enquanto") {
        let cond = expressao(c)?;
        abertura(c)?;
        let corpo = instrucoes(c, &["fim"]);
        esperar_fim(c)?;
        return Ok(st(StK::Enquanto(cond, corpo), linha, span));
    }
    if c.aceitar("para") {
        if c.aceitar("cada") {
            let (n, _) = c.nome()?;
            c.esperar("em", "em")?;
            let lista = expressao(c)?;
            abertura(c)?;
            let corpo = instrucoes(c, &["fim"]);
            esperar_fim(c)?;
            return Ok(st(StK::ParaCada(n, lista, corpo), linha, span));
        }
        let (n, _) = c.nome()?;
        c.esperar_op("=")?;
        let ini = expressao(c)?;
        c.esperar_op(",")?;
        let ate = expressao(c)?;
        let passo = if c.aceitar_op(",") {
            Some(expressao(c)?)
        } else {
            None
        };
        abertura(c)?;
        let corpo = instrucoes(c, &["fim"]);
        esperar_fim(c)?;
        return Ok(st(StK::ParaDe(n, ini, ate, passo, corpo), linha, span));
    }
    if c.aceitar("repita") {
        let corpo = instrucoes(c, &["ate"]);
        c.pular_nl();
        c.esperar("ate", "ate")?;
        let cond = expressao(c)?;
        fim(c)?;
        // `repita ... ate c` repete enquanto `c` for falso
        let s = cond.span;
        let nao = ex(ExK::Unaria("não", Box::new(cond)), s);
        return Ok(st(StK::Fazer(corpo, nao), linha, span));
    }
    if c.aceitar("retorne") || c.aceitar("retorna") {
        if c.eh_nl() || c.no_fim() || c.op(";") || c.eh_algum(FIM_DE_BLOCO) {
            fim(c)?;
            return Ok(st(StK::Retorna(None), linha, span));
        }
        let v = expressao(c)?;
        fim(c)?;
        return Ok(st(StK::Retorna(Some(v)), linha, span));
    }
    if c.aceitar("quebre") || c.aceitar("pare") {
        fim(c)?;
        return Ok(st(StK::Sustar, linha, span));
    }
    if c.aceitar("continue") {
        fim(c)?;
        return Ok(st(StK::Continua, linha, span));
    }
    if c.eh("escolha") {
        return escolha(c);
    }
    if c.eh("classe") {
        return Err(dinamica::nao_traduzido(c, "classe do Prisma"));
    }
    let s = dinamica::simples(c, &PERFIL)?;
    if c.op(",") {
        return Err(dinamica::nao_traduzido(
            c,
            "a atribuição múltipla sem `local`",
        ));
    }
    fim(c)?;
    Ok(s)
}

fn funcao(c: &mut Cursor) -> R<St> {
    let linha = c.linha();
    let span = c.span();
    c.esperar("funcao", "funcao")?;
    let (nome, _) = c.nome()?;
    let params = dinamica::parametros(c)?;
    c.aceitar("inicio");
    let corpo = instrucoes(c, &["fim"]);
    let fim = esperar_fim(c)?;
    Ok(st(StK::Funcao(nome, params, corpo, fim), linha, span))
}

/// `se c entao ... senaose c entao ... senao ... fim`.
fn se(c: &mut Cursor) -> R<St> {
    let linha = c.linha();
    let span = c.span();
    // `se`, `senaose` ou o `se` de `senao se`
    c.avancar();
    let cond = expressao(c)?;
    c.esperar("entao", "entao")?;
    let corpo = instrucoes(c, &["senao", "senaose", "fim"]);
    let senao = if c.eh("senaose") || (c.eh("senao") && c.eh_em(1, "se")) {
        if c.eh("senao") {
            c.avancar();
        }
        Some(vec![se(c)?])
    } else {
        let senao = if c.aceitar("senao") {
            Some(instrucoes(c, &["fim"]))
        } else {
            None
        };
        esperar_fim(c)?;
        senao
    };
    Ok(st(StK::Se(cond, corpo, senao), linha, span))
}

/// `escolha x caso 1 entao ... caso 2, 3 entao ... padrao entao ... fim`.
fn escolha(c: &mut Cursor) -> R<St> {
    let linha = c.linha();
    let span = c.span();
    c.avancar();
    let valor = expressao(c)?;
    let mut casos = Vec::new();
    let mut padrao = None;
    loop {
        c.pular_nl();
        let linha_caso = c.linha();
        if c.aceitar("caso") {
            let mut valores = vec![expressao(c)?];
            while c.aceitar_op(",") {
                valores.push(expressao(c)?);
            }
            c.esperar("entao", "entao")?;
            let corpo = instrucoes(c, &["caso", "padrao", "fim"]);
            casos.push((valores, corpo, linha_caso));
        } else if c.aceitar("padrao") {
            c.esperar("entao", "entao")?;
            padrao = Some(instrucoes(c, &["caso", "padrao", "fim"]));
        } else {
            break;
        }
    }
    esperar_fim(c)?;
    Ok(st(StK::Escolha(valor, casos, padrao), linha, span))
}
