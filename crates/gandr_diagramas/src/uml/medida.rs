//! Medidas comuns: a altura das linhas e o tamanho das caixas com
//! compartimentos. O editor usa as mesmas constantes (`web/ui/src/uml/medida.ts`).

use super::Linha;

pub const TAMANHO: f64 = 13.0;
pub const ALTURA_LINHA: f64 = 18.0;
/// Altura da cabeça de uma linha de vida.
pub const CABECA_VIDA: f64 = 40.0;
const FOLGA_H: f64 = 14.0;

/// Largura aproximada de um texto em Onest 13.
pub fn largura_texto(s: &str, tamanho: f64) -> f64 {
    crate::svg::largura_texto(s, tamanho)
}

/// Altura da cabeça (estereótipo e nome) de uma caixa.
pub fn altura_cabeca(estereotipo: bool) -> f64 {
    if estereotipo {
        48.0
    } else {
        34.0
    }
}

/// Quantas letras de um membro cabem no desenho.
const LETRAS: usize = 52;

/// O membro como sai no desenho. Um comprido perde o fim dos parâmetros, e
/// não o nome nem o tipo devolvido: `pagar(valor: real, dataDo…): logico`.
/// O texto inteiro continua no diagrama, na dica e no inspetor.
pub fn membro_curto(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    if c.len() <= LETRAS {
        return t.to_string();
    }
    let fim = c
        .iter()
        .rposition(|&x| x == ')')
        .filter(|&p| c.len() - p < LETRAS / 2);
    let cauda = fim.map_or(String::new(), |p| c[p..].iter().collect::<String>());
    let cabe = LETRAS - 1 - cauda.chars().count();
    let cabeca: String = c[..cabe].iter().collect();
    format!("{}…{cauda}", cabeca.trim_end())
}

/// Largura de uma caixa com nome, estereótipo e compartimentos.
pub fn largura_caixa(nome: &str, estereotipo: Option<&str>, secoes: &[Vec<Linha>]) -> f64 {
    let mut w = largura_texto(nome, TAMANHO) + 8.0;
    if let Some(e) = estereotipo {
        w = w.max(largura_texto(&format!("«{e}»"), 11.0));
    }
    for s in secoes {
        for l in s {
            w = w.max(largura_texto(&membro_curto(&l.texto), TAMANHO));
        }
    }
    (w + 2.0 * FOLGA_H).max(96.0).ceil()
}

/// Altura de uma caixa com compartimentos.
pub fn altura_caixa(estereotipo: bool, secoes: &[Vec<Linha>]) -> f64 {
    let mut h = altura_cabeca(estereotipo);
    for s in secoes {
        h += if s.is_empty() {
            12.0
        } else {
            10.0 + s.len() as f64 * ALTURA_LINHA
        };
    }
    h
}
