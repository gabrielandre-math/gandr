//! Passa código escrito antes do `;` obrigatório para a forma atual: põe `;`
//! no fim de cada instrução simples, no lugar exato que o analisador aponta.
//! Só acrescenta caracteres; quebras de linha, comentários e espaços ficam
//! como estavam, então as linhas continuam com o mesmo número.

use crate::parser::{analisar, E_PONTO_E_VIRGULA};

/// Posições (em bytes, contadas do início do texto) onde falta `;`.
pub fn pontos_e_virgulas_faltando(fonte: &str) -> Vec<usize> {
    let r = analisar(fonte);
    let mut pos: Vec<usize> = r
        .diagnosticos
        .iter()
        .filter(|d| d.codigo == E_PONTO_E_VIRGULA)
        .filter_map(|d| d.span_principal())
        .map(|s| s.fim as usize)
        .filter(|&p| p <= fonte.len() && fonte.is_char_boundary(p))
        // Diretivas (`#nível sem-ordenar`) não são instruções.
        .filter(|&p| {
            let ini = fonte[..p].rfind('\n').map_or(0, |i| i + 1);
            !fonte[ini..p].trim_start().starts_with('#')
        })
        .collect();
    pos.sort_unstable();
    pos.dedup();
    pos
}

/// O texto com `;` em cada instrução que não tinha. Um texto que já está
/// na forma atual volta igual.
pub fn com_pontos_e_virgulas(fonte: &str) -> String {
    let pos = pontos_e_virgulas_faltando(fonte);
    if pos.is_empty() {
        return fonte.to_string();
    }
    let mut s = String::with_capacity(fonte.len() + pos.len());
    let mut de = 0;
    for p in pos {
        s.push_str(&fonte[de..p]);
        s.push(';');
        de = p;
    }
    s.push_str(&fonte[de..]);
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn poe_ponto_e_virgula_onde_falta_e_nada_mais() {
        let antes = "var x = 1\nse (x > 0) { escreva(x) }\nfuncao f() {\n    retorna 2 // dois\n}\nescreva(f())";
        let depois = com_pontos_e_virgulas(antes);
        assert_eq!(
            depois,
            "var x = 1;\nse (x > 0) { escreva(x); }\nfuncao f() {\n    retorna 2; // dois\n}\nescreva(f());"
        );
        assert_eq!(com_pontos_e_virgulas(&depois), depois);
        assert!(analisar(&depois).diagnosticos.is_empty());
    }
}
