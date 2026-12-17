//! Peças comuns dos desenhos em SVG: cores, fonte, marcadores e medida de texto.

use crate::texto::xml;
use std::fmt::Write;

pub const TINTA: &str = "#161614";
pub const VERDE: &str = "#1f9e66";
pub const FUNDO: &str = "#f4f2ee";
pub const CAIXA: &str = "#ffffff";
pub const FONTE: &str = "Onest, sans-serif";
pub const TAMANHO: f64 = 13.0;

/// Largura aproximada de um texto, sem conhecer a fonte de verdade.
pub fn largura_texto(s: &str, tamanho: f64) -> f64 {
    let mut w = 0.0;
    for c in s.chars() {
        w += match c {
            'i' | 'l' | 'j' | '.' | ',' | ':' | ';' | '\'' | '!' | '|' | ' ' => 0.32,
            'f' | 't' | 'r' | '(' | ')' | '[' | ']' | '-' => 0.42,
            'm' | 'w' | 'M' | 'W' => 0.85,
            c if c.is_uppercase() => 0.68,
            _ => 0.57,
        };
    }
    w * tamanho
}

/// Começo do documento: cabeçalho, marcadores e fundo.
pub fn abrir(largura: f64, altura: f64) -> String {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.0}\" height=\"{h:.0}\" \
         viewBox=\"0 0 {w:.0} {h:.0}\" font-family=\"{FONTE}\" font-size=\"{TAMANHO}\" fill=\"{TINTA}\">",
        w = largura,
        h = altura
    );
    let _ = write!(
        s,
        "<defs>\n\
         <marker id=\"triangulo\" viewBox=\"0 0 14 14\" refX=\"14\" refY=\"7\" markerWidth=\"14\" markerHeight=\"14\" markerUnits=\"userSpaceOnUse\" orient=\"auto\">\
         <path d=\"M0,0 L14,7 L0,14 Z\" fill=\"{FUNDO}\" stroke=\"{TINTA}\" stroke-width=\"1.2\"/></marker>\n\
         <marker id=\"losango-cheio\" viewBox=\"0 0 18 10\" refX=\"0\" refY=\"5\" markerWidth=\"18\" markerHeight=\"10\" markerUnits=\"userSpaceOnUse\" orient=\"auto\">\
         <path d=\"M0,5 L9,0 L18,5 L9,10 Z\" fill=\"{TINTA}\" stroke=\"{TINTA}\" stroke-width=\"1\"/></marker>\n\
         <marker id=\"losango-vazio\" viewBox=\"0 0 18 10\" refX=\"0\" refY=\"5\" markerWidth=\"18\" markerHeight=\"10\" markerUnits=\"userSpaceOnUse\" orient=\"auto\">\
         <path d=\"M0,5 L9,0 L18,5 L9,10 Z\" fill=\"{FUNDO}\" stroke=\"{TINTA}\" stroke-width=\"1\"/></marker>\n\
         <marker id=\"contencao\" viewBox=\"0 0 14 14\" refX=\"0\" refY=\"7\" markerWidth=\"14\" markerHeight=\"14\" markerUnits=\"userSpaceOnUse\" orient=\"auto\">\
         <path d=\"M1,7 A6,6 0 1,1 13,7 A6,6 0 1,1 1,7 Z M7,1 L7,13 M1,7 L13,7\" fill=\"{FUNDO}\" stroke=\"{TINTA}\" stroke-width=\"1.2\"/></marker>\n\
         <marker id=\"seta-aberta\" viewBox=\"0 0 12 12\" refX=\"12\" refY=\"6\" markerWidth=\"12\" markerHeight=\"12\" markerUnits=\"userSpaceOnUse\" orient=\"auto\">\
         <path d=\"M0,0 L12,6 L0,12\" fill=\"none\" stroke=\"{TINTA}\" stroke-width=\"1.2\"/></marker>\n\
         <marker id=\"seta\" viewBox=\"0 0 10 10\" refX=\"10\" refY=\"5\" markerWidth=\"10\" markerHeight=\"10\" markerUnits=\"userSpaceOnUse\" orient=\"auto\">\
         <path d=\"M0,0 L10,5 L0,10 Z\" fill=\"{TINTA}\"/></marker>\n\
         </defs>\n"
    );
    let _ = writeln!(
        s,
        "<rect x=\"0\" y=\"0\" width=\"{largura:.0}\" height=\"{altura:.0}\" fill=\"{FUNDO}\"/>"
    );
    s
}

pub fn fechar(s: &mut String) {
    s.push_str("</svg>\n");
}

/// Um `<text>` com o conteúdo escapado.
pub fn texto(s: &mut String, x: f64, y: f64, conteudo: &str, extra: &str) {
    let _ = writeln!(
        s,
        "<text x=\"{x:.1}\" y=\"{y:.1}\"{}{extra}>{}</text>",
        if extra.is_empty() { "" } else { " " },
        xml(conteudo)
    );
}

/// Caminho de pontos ligados por retas.
pub fn caminho(pontos: &[(f64, f64)]) -> String {
    let mut d = String::new();
    for (i, (x, y)) in pontos.iter().enumerate() {
        let _ = write!(d, "{}{x:.1},{y:.1}", if i == 0 { "M" } else { " L" });
    }
    d
}
