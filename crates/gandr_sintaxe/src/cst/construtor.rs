//! Monta a árvore concreta a partir de três coisas:
//!
//! 1. os tokens do lexador (os mesmos que o parser consome);
//! 2. a trivia que o lexador guardou no modo sem perdas (espaços, quebras de
//!    linha e comentários);
//! 3. as marcas de nó que o parser deixou ao completar cada regra (tipo e
//!    trecho em bytes; veja `parser/marcas.rs`).
//!
//! As marcas são ordenadas e aninhadas e depois intercaladas com os tokens,
//! formando a sequência de eventos `Inicio`, `Token` e `Fim` (como no
//! rust-analyzer) que alimenta a árvore verde. Como os tokens cobrem o arquivo
//! inteiro, sem buracos, o texto da árvore é sempre igual à fonte, mesmo com
//! erros de sintaxe: um trecho que o lexador não cobriu vira um token
//! `Desconhecido`, e uma marca que não se encaixa é descartada.

use super::tipo::TipoSintaxe;
use super::verde::ConstrutorVerde;
use super::vermelho::NoSintaxe;
use crate::lexer::{TipoTrivia, Trivia};
use crate::token::Token;

/// Um nó completado pelo parser: o trecho vai do início do primeiro token
/// significativo ao fim do último.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MarcaNo {
    pub tipo: TipoSintaxe,
    pub inicio: u32,
    pub fim: u32,
}

#[derive(Debug, Clone, Copy)]
struct Peca {
    tipo: TipoSintaxe,
    inicio: u32,
    fim: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Evento {
    Inicio(TipoSintaxe),
    Token(usize),
    Fim,
}

pub(crate) fn construir(
    fonte: &str,
    tokens: &[Token],
    trivia: &[Trivia],
    marcas: &[MarcaNo],
) -> NoSintaxe {
    let pecas = pecas(fonte, tokens, trivia);
    let aceitas = aninhar(&pecas, marcas);
    let eventos = eventos(&pecas, &aceitas);
    let mut v = ConstrutorVerde::default();
    for e in eventos {
        match e {
            Evento::Inicio(tipo) => v.iniciar_no(tipo),
            Evento::Token(i) => {
                let p = pecas[i];
                v.token(p.tipo, &fonte[p.inicio as usize..p.fim as usize]);
            }
            Evento::Fim => v.terminar_no(),
        }
    }
    NoSintaxe::raiz(v.concluir())
}

/// Tokens e trivia em ordem, cobrindo o arquivo de ponta a ponta.
fn pecas(fonte: &str, tokens: &[Token], trivia: &[Trivia]) -> Vec<Peca> {
    let mut todas: Vec<Peca> = tokens
        .iter()
        .filter(|t| t.span.fim > t.span.inicio)
        .filter_map(|t| {
            TipoSintaxe::de_token(&t.tk).map(|tipo| Peca {
                tipo,
                inicio: t.span.inicio,
                fim: t.span.fim,
            })
        })
        .chain(trivia.iter().map(|t| Peca {
            tipo: match t.tipo {
                TipoTrivia::Espaco => TipoSintaxe::Espaco,
                TipoTrivia::QuebraLinha => TipoSintaxe::QuebraLinha,
                TipoTrivia::ComentarioLinha => TipoSintaxe::ComentarioLinha,
                TipoTrivia::ComentarioBloco => TipoSintaxe::ComentarioBloco,
                TipoTrivia::Desconhecido => TipoSintaxe::Desconhecido,
            },
            inicio: t.span.inicio,
            fim: t.span.fim,
        }))
        .collect();
    todas.sort_by_key(|p| p.inicio);
    let total = fonte.len() as u32;
    let mut saida = Vec::with_capacity(todas.len());
    let mut pos = 0u32;
    let buraco = |saida: &mut Vec<Peca>, inicio: u32, fim: u32| {
        saida.push(Peca {
            tipo: TipoSintaxe::Desconhecido,
            inicio,
            fim,
        })
    };
    for p in todas {
        if p.fim <= pos || p.inicio >= total {
            continue;
        }
        if p.inicio > pos {
            buraco(&mut saida, pos, p.inicio);
        }
        if p.inicio < pos {
            // sobreposição (não deveria acontecer): o resto vira desconhecido
            buraco(&mut saida, pos, p.fim.min(total));
        } else {
            saida.push(Peca {
                fim: p.fim.min(total),
                ..p
            });
        }
        pos = p.fim.min(total);
    }
    if pos < total {
        buraco(&mut saida, pos, total);
    }
    saida
}

/// Filtra as marcas que caem em fronteiras de tokens significativos e as
/// ordena em pré-ordem, descartando as que cruzam outra (sobras de um retrocesso
/// do parser ou do código de uma interpolação, que fica dentro de um texto).
fn aninhar(pecas: &[Peca], marcas: &[MarcaNo]) -> Vec<MarcaNo> {
    let significativas = pecas.iter().filter(|p| !p.tipo.eh_trivia());
    let inicios: Vec<u32> = significativas.clone().map(|p| p.inicio).collect();
    let fins: Vec<u32> = significativas.map(|p| p.fim).collect();
    let mut validas: Vec<(usize, MarcaNo)> = marcas
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, m)| {
            m.inicio < m.fim
                && inicios.binary_search(&m.inicio).is_ok()
                && fins.binary_search(&m.fim).is_ok()
        })
        .collect();
    // Mesmo trecho: a marca completada depois é a de fora.
    validas.sort_by(|(ia, a), (ib, b)| {
        a.inicio
            .cmp(&b.inicio)
            .then(b.fim.cmp(&a.fim))
            .then(ib.cmp(ia))
    });
    validas.dedup_by(|(_, a), (_, b)| a == b);
    let mut aceitas = Vec::with_capacity(validas.len());
    let mut abertas: Vec<MarcaNo> = Vec::new();
    for (_, m) in validas {
        while abertas.last().is_some_and(|a| a.fim <= m.inicio) {
            abertas.pop();
        }
        if abertas.last().is_some_and(|a| m.fim > a.fim) {
            continue;
        }
        abertas.push(m);
        aceitas.push(m);
    }
    aceitas
}

/// Intercala as marcas (já em pré-ordem) com os tokens. A trivia entre dois
/// nós fica no pai; a de dentro de um nó (entre os seus tokens) fica nele.
fn eventos(pecas: &[Peca], marcas: &[MarcaNo]) -> Vec<Evento> {
    let mut ev = Vec::with_capacity(pecas.len() + 2 * marcas.len() + 2);
    ev.push(Evento::Inicio(TipoSintaxe::Arquivo));
    let mut abertas: Vec<u32> = Vec::new();
    let mut k = 0;
    for (i, p) in pecas.iter().enumerate() {
        while abertas.last().is_some_and(|&fim| fim <= p.inicio) {
            abertas.pop();
            ev.push(Evento::Fim);
        }
        if !p.tipo.eh_trivia() {
            while k < marcas.len() && marcas[k].inicio <= p.inicio {
                ev.push(Evento::Inicio(marcas[k].tipo));
                abertas.push(marcas[k].fim);
                k += 1;
            }
        }
        ev.push(Evento::Token(i));
    }
    for _ in abertas {
        ev.push(Evento::Fim);
    }
    ev.push(Evento::Fim);
    ev
}
