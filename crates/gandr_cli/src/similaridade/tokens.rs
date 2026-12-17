//! Tokens normalizados e o alinhamento por ladrilhos (Greedy String Tiling,
//! a técnica do JPlag).
//!
//! O código vira a sequência de tokens do analisador léxico com o que um
//! disfarce costuma mudar apagado: todo nome vira `N` (renomear não muda
//! nada), todo número vira `0`, todo texto vira `""`, `verdadeiro` e `falso`
//! viram `lógico`, as quatro palavras de laço (`para`, `enquanto`, `repita`,
//! `fazer`) viram `laço`, `i++` vira `+= 0` e comentários, espaços, quebras de
//! linha, `;` e a diretiva `#nível` somem. Cada token guarda onde estava no
//! arquivo, para o relatório realçar o trecho.
//!
//! O alinhamento procura, entre duas sequências, os maiores trechos iguais
//! que ainda não foram usados (os ladrilhos), do maior para o menor, até o
//! tamanho mínimo. Como cada trecho pode estar em qualquer lugar dos dois
//! arquivos, trocar funções de ordem não esconde nada.

use gandr_sintaxe::token::Tk;
use std::collections::HashMap;

/// Um token normalizado: o símbolo (já resumido em número) e o trecho do
/// arquivo de onde veio, em bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub simbolo: u64,
    pub inicio: usize,
    pub fim: usize,
}

/// FNV-1a de 64 bits.
pub fn resumo(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// O símbolo normalizado de um token (`None`: o token não conta).
fn normalizar(tk: &Tk) -> Option<String> {
    Some(match tk {
        Tk::Nome(_) => "N".into(),
        Tk::Inteiro(_) | Tk::Real(_) | Tk::Grande(_) => "0".into(),
        Tk::Texto(_) | Tk::TextoInterpolado(_) => "\"\"".into(),
        Tk::Caractere(_) => "'".into(),
        Tk::Regex(..) => "r//".into(),
        Tk::Verdadeiro | Tk::Falso => "lógico".into(),
        Tk::Para | Tk::Enquanto | Tk::Repita | Tk::Fazer => "laço".into(),
        Tk::Var | Tk::Const => "var".into(),
        Tk::Reservada(p) => gandr_diagnosticos::sem_acentos(p),
        Tk::NovaLinha | Tk::Fim | Tk::PontoEVirgula => return None,
        outro => outro.simbolo().to_string(),
    })
}

/// Os tokens normalizados de `codigo`. Erros léxicos não impedem: o que o
/// analisador conseguiu ler entra na comparação.
pub fn tokens(codigo: &str) -> Vec<Token> {
    let (brutos, _) = gandr_sintaxe::tokenizar(codigo, 0);
    let mut v = Vec::with_capacity(brutos.len());
    let mut inicio_de_linha = true;
    let mut i = 0;
    while i < brutos.len() {
        let t = &brutos[i];
        // `#nível ...` (e outras diretivas) no começo da linha: até o fim dela
        if inicio_de_linha && t.tk == Tk::Cerquilha {
            while i < brutos.len() && !matches!(brutos[i].tk, Tk::NovaLinha | Tk::Fim) {
                i += 1;
            }
            continue;
        }
        inicio_de_linha = matches!(t.tk, Tk::NovaLinha);
        let (a, b) = (t.span.inicio as usize, t.span.fim as usize);
        match &t.tk {
            Tk::MaisMais | Tk::MenosMenos => {
                let op = if t.tk == Tk::MaisMais { "+=" } else { "-=" };
                v.push(Token {
                    simbolo: resumo(op),
                    inicio: a,
                    fim: b,
                });
                v.push(Token {
                    simbolo: resumo("0"),
                    inicio: a,
                    fim: b,
                });
            }
            outro => {
                if let Some(s) = normalizar(outro) {
                    v.push(Token {
                        simbolo: resumo(&s),
                        inicio: a,
                        fim: b,
                    });
                }
            }
        }
        i += 1;
    }
    v
}

/// Um ladrilho: `tamanho` tokens iguais a partir de `a` na primeira sequência
/// e de `b` na segunda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ladrilho {
    pub a: usize,
    pub b: usize,
    pub tamanho: usize,
}

fn resumo_da_janela(s: &[Token]) -> u64 {
    s.iter().fold(0x9E37_79B9_7F4A_7C15u64, |h, t| {
        h.rotate_left(9) ^ t.simbolo.wrapping_mul(0x100_0000_01b3)
    })
}

/// Greedy String Tiling entre `a` e `b`. `usado_a` e `usado_b` marcam os
/// tokens que não podem entrar (os do código do professor, por exemplo) e
/// voltam com os ladrilhos marcados também. `minimo` é o menor ladrilho.
pub fn ladrilhos(
    a: &[Token],
    b: &[Token],
    usado_a: &mut [bool],
    usado_b: &mut [bool],
    minimo: usize,
) -> Vec<Ladrilho> {
    let minimo = minimo.max(1);
    let mut saida = Vec::new();
    if a.len() < minimo || b.len() < minimo {
        return saida;
    }
    loop {
        // janelas livres de `minimo` tokens de b, pelo resumo
        let mut indice: HashMap<u64, Vec<usize>> = HashMap::new();
        for t in 0..=b.len() - minimo {
            if usado_b[t..t + minimo].iter().all(|u| !u) {
                indice
                    .entry(resumo_da_janela(&b[t..t + minimo]))
                    .or_default()
                    .push(t);
            }
        }
        let mut maior = minimo;
        let mut achados: Vec<Ladrilho> = Vec::new();
        for p in 0..=a.len() - minimo {
            if usado_a[p..p + minimo].iter().any(|u| *u) {
                continue;
            }
            let Some(cands) = indice.get(&resumo_da_janela(&a[p..p + minimo])) else {
                continue;
            };
            for &t in cands {
                let mut j = 0;
                while p + j < a.len()
                    && t + j < b.len()
                    && !usado_a[p + j]
                    && !usado_b[t + j]
                    && a[p + j].simbolo == b[t + j].simbolo
                {
                    j += 1;
                }
                if j < minimo {
                    continue;
                }
                if j > maior {
                    maior = j;
                    achados.clear();
                }
                if j == maior {
                    achados.push(Ladrilho {
                        a: p,
                        b: t,
                        tamanho: j,
                    });
                }
            }
        }
        if achados.is_empty() {
            break;
        }
        for l in achados {
            let livre = usado_a[l.a..l.a + l.tamanho].iter().all(|u| !u)
                && usado_b[l.b..l.b + l.tamanho].iter().all(|u| !u);
            if livre {
                usado_a[l.a..l.a + l.tamanho].fill(true);
                usado_b[l.b..l.b + l.tamanho].fill(true);
                saida.push(l);
            }
        }
    }
    saida.sort_by_key(|l| (l.a, l.b));
    saida
}

/// Semelhança pelos ladrilhos: tokens cobertos nos dois lados sobre os
/// tokens que contam (os que não são do professor), de 0 a 1.
pub fn semelhanca(ladrilhos: &[Ladrilho], validos_a: usize, validos_b: usize) -> f64 {
    if validos_a + validos_b == 0 {
        return 0.0;
    }
    let cobertos: usize = ladrilhos.iter().map(|l| l.tamanho).sum();
    (2 * cobertos) as f64 / (validos_a + validos_b) as f64
}

#[cfg(test)]
mod testes {
    use super::*;

    fn simbolos(c: &str) -> Vec<u64> {
        tokens(c).iter().map(|t| t.simbolo).collect()
    }

    #[test]
    fn nomes_literais_comentarios_e_espacos_nao_contam() {
        let a = "#nível algoritmos1\nvar total = 0;\npara i de 1 até 10 {\n    total += i * 2;\n}\nescreva(\"soma: ${total}\");\n";
        let b = "// outra pessoa\nvar   acumulado = 7 ;\npara k de 3 até 99 { acumulado += k * 5; }   /* fim */\nescreva(\"resultado\");\n";
        assert_eq!(simbolos(a), simbolos(b));
    }

    #[test]
    fn incremento_e_laco_normalizados() {
        assert_eq!(simbolos("i++"), simbolos("i += 1"));
        assert_eq!(simbolos("enquanto x { }"), simbolos("para x { }"));
    }

    #[test]
    fn ladrilhos_acham_trechos_fora_de_ordem() {
        let f =
            "função f(a) {\n    var s = 0;\n    para i de 1 até a { s += i; }\n    retorna s;\n}\n";
        let g = "função g(v) {\n    se v > 0 { escreva(v * 2); } senão { escreva(-v); }\n}\n";
        let a = tokens(&format!("{f}{g}"));
        let b = tokens(&format!("{g}{f}"));
        let mut ua = vec![false; a.len()];
        let mut ub = vec![false; b.len()];
        let l = ladrilhos(&a, &b, &mut ua, &mut ub, 6);
        assert_eq!(l.len(), 2, "{l:?}");
        assert!((semelhanca(&l, a.len(), b.len()) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn marcados_ficam_de_fora() {
        let a = tokens("escreva(1);\nescreva(2);\nescreva(3);\n");
        let b = a.clone();
        let mut ua = vec![true; a.len()];
        let mut ub = vec![false; b.len()];
        assert!(ladrilhos(&a, &b, &mut ua, &mut ub, 3).is_empty());
    }
}
