//! Recursos do servidor de linguagem que olham a estrutura do texto pela
//! árvore sintática concreta (`gandr_sintaxe::cst`): seleção por intervalo
//! (`textDocument/selectionRange`) e dobras (`textDocument/foldingRange`).

use gandr_diagnosticos::sem_acentos;
use gandr_sintaxe::cst::{Cst, NoSintaxe, TipoSintaxe, TokenSintaxe};

use super::texto::byte_de;
use super::{Documento, Resposta, Servidor};
use crate::json::Json;

/// Seleção por intervalo: para cada posição, a cadeia de trechos que crescem
/// do token sob o cursor até o arquivo inteiro, um por nó da CST.
pub fn selecao(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let (cst, _) = gandr_sintaxe::analisar_cst(&doc.texto);
    let posicoes = p.obter("positions").and_then(Json::lista).unwrap_or(&[]);
    let mut v = Vec::new();
    for pos in posicoes {
        let byte = byte_de(&doc.texto, &doc.linhas, Some(pos)) as u32;
        let trechos = trechos_sob(&cst, byte);
        let mut j: Option<Json> = None;
        for (ini, fim) in trechos.into_iter().rev() {
            let mut r = Json::objeto().com(
                "range",
                doc.linhas
                    .json_intervalo(&doc.texto, ini as usize, fim as usize),
            );
            if let Some(pai) = j.take() {
                r = r.com("parent", pai);
            }
            j = Some(r);
        }
        v.push(j.unwrap_or(Json::Nulo));
    }
    Ok(Json::Lista(v))
}

/// Trechos de dentro para fora, sem repetir: o token sob o cursor (se não for
/// espaço), o conteúdo entre chaves, parênteses ou colchetes, e cada nó acima.
pub(crate) fn trechos_sob(cst: &Cst, byte: u32) -> Vec<(u32, u32)> {
    let mut v: Vec<(u32, u32)> = Vec::new();
    let juntar = |v: &mut Vec<(u32, u32)>, t: (u32, u32)| {
        if v.last() != Some(&t) && t.1 >= t.0 {
            v.push(t);
        }
    };
    let Some(token) = cst.token_sob_cursor(byte) else {
        return v;
    };
    if !matches!(token.tipo(), TipoSintaxe::Espaco | TipoSintaxe::QuebraLinha) {
        let s = token.intervalo();
        juntar(&mut v, (s.inicio, s.fim));
    }
    for no in token.pai().ancestrais() {
        if let Some(dentro) = interior(&no) {
            if dentro.0 <= byte && byte <= dentro.1 {
                juntar(&mut v, dentro);
            }
        }
        let s = no.intervalo();
        juntar(&mut v, (s.inicio, s.fim));
    }
    v
}

/// O conteúdo de um nó delimitado (`{ ... }`, `( ... )`, `[ ... ]`), sem os
/// delimitadores e sem os espaços das pontas.
fn interior(no: &NoSintaxe) -> Option<(u32, u32)> {
    let tokens = no.tokens();
    let (primeiro, ultimo) = (tokens.first()?, tokens.last()?);
    let par = matches!(
        (primeiro.tipo(), ultimo.tipo()),
        (TipoSintaxe::AbreChave, TipoSintaxe::FechaChave)
            | (TipoSintaxe::AbreParen, TipoSintaxe::FechaParen)
            | (TipoSintaxe::AbreColchete, TipoSintaxe::FechaColchete)
    );
    if !par || tokens.len() < 3 {
        return None;
    }
    let meio = &tokens[1..tokens.len() - 1];
    let a = meio.iter().find(|t| !espaco(t))?;
    let b = meio.iter().rev().find(|t| !espaco(t))?;
    Some((a.intervalo().inicio, b.intervalo().fim))
}

fn espaco(t: &TokenSintaxe) -> bool {
    matches!(t.tipo(), TipoSintaxe::Espaco | TipoSintaxe::QuebraLinha)
}

fn dobra(ini: usize, fim: usize, tipo: Option<&str>) -> Json {
    let mut j = Json::objeto().com("startLine", ini).com("endLine", fim);
    if let Some(t) = tipo {
        j = j.com("kind", t);
    }
    j
}

/// O comentário é a primeira coisa da sua linha (só indentação antes)?
fn primeiro_da_linha(t: &TokenSintaxe) -> bool {
    match t.token_anterior() {
        None => true,
        Some(a) if a.tipo() == TipoSintaxe::QuebraLinha => true,
        Some(a) if a.tipo() == TipoSintaxe::Espaco => a
            .token_anterior()
            .is_none_or(|b| b.tipo() == TipoSintaxe::QuebraLinha),
        Some(_) => false,
    }
}

/// Dobras: pares de chaves, parênteses e colchetes em linhas diferentes,
/// comentários de várias linhas, linhas de `//` seguidas, regiões
/// (`// região` ... `// fim região`) e importações seguidas.
pub fn dobras(_s: &Servidor, doc: &Documento, _p: &Json) -> Resposta {
    let l = &doc.linhas;
    let linha = |byte: u32| l.linha_de(byte as usize);
    let (cst, _) = gandr_sintaxe::analisar_cst(&doc.texto);
    let tokens = cst.tokens();
    let mut v = Vec::new();

    let mut pilha: Vec<u32> = Vec::new();
    for t in tokens.iter().filter(|t| !t.eh_trivia()) {
        match t.tipo() {
            TipoSintaxe::AbreChave | TipoSintaxe::AbreColchete | TipoSintaxe::AbreParen => {
                pilha.push(t.intervalo().inicio)
            }
            TipoSintaxe::FechaChave | TipoSintaxe::FechaColchete | TipoSintaxe::FechaParen => {
                if let Some(a) = pilha.pop() {
                    let (la, lb) = (linha(a), linha(t.intervalo().inicio));
                    if lb > la + 1 || (lb == la + 1 && t.tipo() != TipoSintaxe::FechaChave) {
                        v.push(dobra(la, lb - 1, None));
                    }
                }
            }
            _ => {}
        }
    }

    // comentários e regiões, pela trivia
    let mut regioes: Vec<usize> = Vec::new();
    let mut sequencia: Option<(usize, usize)> = None;
    let fechar_sequencia = |v: &mut Vec<Json>, s: &mut Option<(usize, usize)>| {
        if let Some((a, b)) = s.take() {
            if b > a {
                v.push(dobra(a, b, Some("comment")));
            }
        }
    };
    for t in tokens.iter().filter(|t| t.tipo().eh_comentario()) {
        let s = t.intervalo();
        let (la, lb) = (linha(s.inicio), linha(s.fim));
        if t.tipo() == TipoSintaxe::ComentarioBloco {
            fechar_sequencia(&mut v, &mut sequencia);
            if lb > la {
                v.push(dobra(la, lb, Some("comment")));
            }
            continue;
        }
        if !primeiro_da_linha(t) {
            continue;
        }
        let sa = sem_acentos(t.texto());
        if sa.starts_with("// regiao") || sa.starts_with("//regiao") {
            regioes.push(la);
        } else if sa.starts_with("// fim regiao") || sa.starts_with("//fim regiao") {
            if let Some(a) = regioes.pop() {
                v.push(dobra(a, la, Some("region")));
            }
        }
        if sa.contains("regiao") {
            fechar_sequencia(&mut v, &mut sequencia);
            continue;
        }
        sequencia = match sequencia {
            Some((a, b)) if b + 1 == la => Some((a, la)),
            _ => {
                fechar_sequencia(&mut v, &mut sequencia);
                Some((la, la))
            }
        };
    }
    fechar_sequencia(&mut v, &mut sequencia);

    // importações seguidas no topo do arquivo
    let mut bloco: Option<(usize, usize)> = None;
    for no in cst.raiz().filhos() {
        if no.tipo() != TipoSintaxe::Importacao {
            continue;
        }
        let s = no.intervalo();
        let (la, lb) = (linha(s.inicio), linha(s.fim));
        bloco = match bloco {
            Some((a, b)) if b + 1 == la => Some((a, lb)),
            outro => {
                if let Some((a, b)) = outro.filter(|(a, b)| b > a) {
                    v.push(dobra(a, b, Some("imports")));
                }
                Some((la, lb))
            }
        };
    }
    if let Some((a, b)) = bloco.filter(|(a, b)| b > a) {
        v.push(dobra(a, b, Some("imports")));
    }
    Ok(Json::Lista(v))
}
