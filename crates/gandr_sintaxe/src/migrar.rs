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
    por_pontos_e_virgulas(fonte, &pontos_e_virgulas_faltando(fonte))
}

/// O texto com um `;` em cada posição de `pos` (em ordem crescente).
pub fn por_pontos_e_virgulas(fonte: &str, pos: &[usize]) -> String {
    let mut s = String::with_capacity(fonte.len() + pos.len());
    let mut de = 0;
    for &p in pos {
        s.push_str(&fonte[de..p]);
        s.push(';');
        de = p;
    }
    s.push_str(&fonte[de..]);
    s
}

/// O texto com as palavras reservadas e os nomes sem acento e sem cedilha
/// (`função média()` vira `funcao media()`), a forma oficial da linguagem.
/// Textos, caracteres, expressões regulares e comentários ficam como estão;
/// o código das interpolações (`"${média}"`) também é trocado. `é` fica,
/// porque sem acento seria o `e` lógico.
pub fn sem_acento(fonte: &str) -> String {
    let mut trocas = Vec::new();
    coletar_acentos(fonte, 0, fonte, &mut trocas);
    if trocas.is_empty() {
        return fonte.to_string();
    }
    trocas.sort_unstable();
    trocas.dedup();
    let mut s = String::with_capacity(fonte.len());
    let mut de = 0;
    for (a, b) in trocas {
        if a < de {
            continue;
        }
        s.push_str(&fonte[de..a]);
        s.push_str(&gandr_diagnosticos::sem_acentos(&fonte[a..b]));
        de = b;
    }
    s.push_str(&fonte[de..]);
    s
}

fn coletar_acentos(trecho: &str, base: u32, fonte: &str, trocas: &mut Vec<(usize, usize)>) {
    use crate::token::{ParteTexto, Tk};
    let (tokens, _) = crate::lexer::tokenizar(trecho, base);
    for t in tokens {
        match &t.tk {
            Tk::Texto(_) | Tk::Caractere(_) | Tk::Regex(..) => {}
            Tk::TextoInterpolado(partes) => {
                for p in partes {
                    if let ParteTexto::Codigo { texto, inicio, .. } = p {
                        coletar_acentos(texto, *inicio, fonte, trocas);
                    }
                }
            }
            _ => {
                let (a, b) = (t.span.inicio as usize, t.span.fim as usize);
                let Some(txt) = fonte.get(a..b) else { continue };
                if !txt.is_ascii() && txt != "é" && gandr_diagnosticos::sem_acentos(txt) != txt {
                    trocas.push((a, b));
                }
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sem_acento_troca_so_o_codigo() {
        let antes = "função média(n: lógico) { // média\n    escreva(\"média ${média(1)}\", 'ç')\n    se (x é Ponto) { }\n}";
        assert_eq!(
            sem_acento(antes),
            "funcao media(n: logico) { // média\n    escreva(\"média ${media(1)}\", 'ç')\n    se (x é Ponto) { }\n}"
        );
    }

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
