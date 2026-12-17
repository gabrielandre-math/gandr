//! Winnowing de k-gramas (Schleimer, Wilkerson e Aiken, 2003), o algoritmo
//! do MOSS.
//!
//! Cada sequência de `K` tokens normalizados seguidos (um k-grama) ganha um
//! resumo. Em cada janela de `W` resumos seguidos, o menor (o mais à direita,
//! em caso de empate) vira uma impressão digital. A garantia do algoritmo:
//! qualquer trecho igual de pelo menos `K + W - 1` tokens aparece em alguma
//! impressão das duas respostas, e o número de impressões fica bem menor que
//! o de tokens.

use super::tokens::Token;
use std::collections::HashSet;

/// Tokens em cada k-grama.
pub const K: usize = 5;
/// Resumos em cada janela.
pub const W: usize = 4;

/// As impressões digitais de uma resposta.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Impressoes {
    pub conjunto: HashSet<u64>,
}

impl Impressoes {
    pub fn tamanho(&self) -> usize {
        self.conjunto.len()
    }

    /// Tira as impressões que também estão em `base` (o código do professor).
    pub fn sem(&mut self, base: &Impressoes) {
        self.conjunto.retain(|h| !base.conjunto.contains(h));
    }
}

fn resumo_kgrama(s: &[Token]) -> u64 {
    // mistura de cada símbolo com a posição dentro do k-grama
    let mut h: u64 = 0x2545_F491_4F6C_DD1D;
    for t in s {
        h ^= t.simbolo;
        h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(27);
    }
    h
}

/// As impressões digitais de uma sequência de tokens.
pub fn impressoes(tokens: &[Token]) -> Impressoes {
    let mut conjunto = HashSet::new();
    if tokens.is_empty() {
        return Impressoes { conjunto };
    }
    if tokens.len() < K {
        conjunto.insert(resumo_kgrama(tokens));
        return Impressoes { conjunto };
    }
    let hs: Vec<u64> = tokens.windows(K).map(resumo_kgrama).collect();
    if hs.len() <= W {
        if let Some(m) = hs.iter().min() {
            conjunto.insert(*m);
        }
        return Impressoes { conjunto };
    }
    let mut ultimo: Option<usize> = None;
    for inicio in 0..=hs.len() - W {
        let janela = &hs[inicio..inicio + W];
        let mut m = 0;
        for (i, h) in janela.iter().enumerate() {
            if *h <= janela[m] {
                m = i;
            }
        }
        let pos = inicio + m;
        if ultimo != Some(pos) {
            conjunto.insert(hs[pos]);
            ultimo = Some(pos);
        }
    }
    Impressoes { conjunto }
}

/// Coeficiente de Dice entre as impressões: duas vezes as comuns sobre a
/// soma das duas, de 0 a 1.
pub fn semelhanca(a: &Impressoes, b: &Impressoes) -> f64 {
    if a.conjunto.is_empty() || b.conjunto.is_empty() {
        return 0.0;
    }
    let comuns = a.conjunto.intersection(&b.conjunto).count();
    (2 * comuns) as f64 / (a.tamanho() + b.tamanho()) as f64
}

#[cfg(test)]
mod testes {
    use super::super::tokens::tokens;
    use super::*;

    #[test]
    fn iguais_disfarcados_dao_um() {
        let a = impressoes(&tokens(
            "var s = 0;\npara i de 1 até 10 {\n    s += i;\n}\nescreva(s);\nescreva(s * 2);\n",
        ));
        let b = impressoes(&tokens(
            "var total = 0; // soma\npara k de 1 até 10 { total += k; }\nescreva(total);\nescreva(total * 3);\n",
        ));
        assert!(a.tamanho() > 0);
        assert!((semelhanca(&a, &b) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn sem_base_tira_o_comum() {
        let base = impressoes(&tokens("escreva(\"início\");\nescreva(\"meio\");\n"));
        let mut a = impressoes(&tokens(
            "escreva(\"início\");\nescreva(\"meio\");\nvar x = leia.inteiro();\nse x > 0 { escreva(x); }\n",
        ));
        let antes = a.tamanho();
        a.sem(&base);
        assert!(a.tamanho() < antes);
    }

    #[test]
    fn garantia_do_trecho_comum() {
        // um trecho igual de K + W - 1 tokens sempre dá impressão em comum
        let comum = "x = y + z * w - 1";
        let a = impressoes(&tokens(&format!("se a {{ b() }}\n{comum}\n")));
        let b = impressoes(&tokens(&format!(
            "enquanto q < r {{ t[0] = 1 }}\n{comum}\n"
        )));
        assert!(a.conjunto.intersection(&b.conjunto).count() > 0);
    }
}
