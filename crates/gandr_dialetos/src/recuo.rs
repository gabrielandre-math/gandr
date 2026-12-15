//! Blocos por indentação (Pituguês): transforma a lista de tokens do
//! analisador léxico comum numa lista com marcas de começo e fim de bloco
//! recuado, como o Python faz.
//!
//! Regras:
//!
//! - dentro de parênteses, colchetes e chaves, a quebra de linha não conta;
//! - uma linha mais recuada que a anterior abre um bloco (o analisador
//!   confere que a linha anterior terminou em `:`);
//! - uma linha menos recuada fecha os blocos até um recuo igual ao dela; se
//!   nenhum bloco aberto tem esse recuo, é o erro E1511;
//! - uma tabulação avança até a próxima coluna múltipla de 4.

use crate::lexico::{Tok, TokK, FIM_RECUO, RECUO};
use gandr_diagnosticos::{Diagnostico, Span};

/// Coluna (contando de 0) do começo do token, se ele é o primeiro da linha.
fn coluna(texto: &str, inicio: usize) -> Option<usize> {
    let antes = &texto[..inicio];
    let ini_linha = antes.rfind('\n').map_or(0, |i| i + 1);
    let mut col = 0;
    for c in antes[ini_linha..].chars() {
        match c {
            ' ' | '\u{feff}' => col += 1,
            '\t' => col = (col / 4 + 1) * 4,
            '\r' => {}
            _ => return None,
        }
    }
    Some(col)
}

fn marca(o: &'static str, span: Span, linha: u32) -> Tok {
    Tok {
        k: TokK::Op(o),
        span,
        linha,
    }
}

pub fn com_blocos(tokens: Vec<Tok>, texto: &str, diags: &mut Vec<Diagnostico>) -> Vec<Tok> {
    let mut saida: Vec<Tok> = Vec::with_capacity(tokens.len() + 16);
    // (coluna, se abriu bloco com a marca RECUO)
    let mut pilha: Vec<(usize, bool)> = vec![(0, true)];
    let mut profundidade: i32 = 0;
    let mut inicio_de_linha = true;
    for t in tokens {
        match &t.k {
            TokK::NovaLinha => {
                if profundidade > 0 {
                    continue;
                }
                if !inicio_de_linha {
                    saida.push(t);
                }
                inicio_de_linha = true;
                continue;
            }
            TokK::Fim => {
                if !inicio_de_linha {
                    saida.push(Tok {
                        k: TokK::NovaLinha,
                        span: t.span,
                        linha: t.linha,
                    });
                }
                while pilha.len() > 1 {
                    if let Some((_, true)) = pilha.pop() {
                        saida.push(marca(FIM_RECUO, t.span, t.linha));
                    }
                }
                saida.push(t);
                return saida;
            }
            _ => {}
        }
        if inicio_de_linha {
            inicio_de_linha = false;
            let col = coluna(texto, t.span.inicio as usize).unwrap_or(0);
            let atual = pilha.last().map_or(0, |p| p.0);
            if col > atual {
                // Sem `:` no fim da linha anterior, o bloco é inesperado; quem
                // avisa é o analisador, que sabe se faltou o `:` ou se o
                // recuo sobrou.
                pilha.push((col, true));
                saida.push(marca(RECUO, t.span, t.linha));
            } else if col < atual {
                while pilha.len() > 1 && pilha.last().map_or(0, |p| p.0) > col {
                    if let Some((_, true)) = pilha.pop() {
                        saida.push(marca(FIM_RECUO, t.span, t.linha));
                    }
                }
                if pilha.last().map_or(0, |p| p.0) != col {
                    diags.push(
                        Diagnostico::erro(
                            "E1511",
                            "o recuo desta linha não combina com nenhum bloco anterior",
                        )
                        .em(t.span, "recuo diferente dos blocos de fora")
                        .sugerindo(
                            "volte para o mesmo recuo da linha que abriu o bloco (use sempre o mesmo número de espaços)",
                        ),
                    );
                    // segue com este recuo, sem abrir bloco, para não repetir o erro
                    pilha.push((col, false));
                }
            }
        }
        match &t.k {
            TokK::Op("(" | "[" | "{") => profundidade += 1,
            TokK::Op(")" | "]" | "}") => profundidade = (profundidade - 1).max(0),
            _ => {}
        }
        saida.push(t);
    }
    saida
}
