//! Forma dos padrões regex: `r/padrão/opções` e `regex("padrão", "opções")`.
//!
//! Aqui fica só a conferência da escrita (parênteses e colchetes fechados,
//! quantificador com algo antes, opções conhecidas), usada pelo lexador e pela
//! função `regex`. Casar um texto com o padrão é trabalho do motor da
//! biblioteca padrão, que lê os campos `padrão` e `opções` do registro `Regex`.

/// Opções aceitas: `i` (ignora maiúsculas e minúsculas), `m` (`^` e `$` em
/// cada linha) e `s` (o ponto também pega a quebra de linha).
pub const OPCOES_REGEX: &str = "ims";

/// Campos do registro embutido `Regex`, nesta ordem.
pub const CAMPOS_REGEX: &[&str] = &["padrão", "opções"];

/// Confere a escrita de um padrão. O erro diz o que está errado.
pub fn validar_padrao(padrao: &str) -> Result<(), String> {
    let mut abertos = 0usize;
    let mut em_classe = false;
    // há algo antes que um quantificador possa repetir?
    let mut tem_alvo = false;
    let mut chars = padrao.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if chars.next().is_none() {
                return Err("o padrão termina com uma `\\` sozinha".into());
            }
            tem_alvo = true;
            continue;
        }
        if em_classe {
            if c == ']' {
                em_classe = false;
                tem_alvo = true;
            }
            continue;
        }
        match c {
            '[' => {
                em_classe = true;
                // `[]...]` e `[^]...]`: o primeiro `]` é um caractere da classe
                if chars.peek() == Some(&'^') {
                    chars.next();
                }
                if chars.peek() == Some(&']') {
                    chars.next();
                }
            }
            '(' => {
                abertos += 1;
                tem_alvo = false;
                // `(?:...)` e afins
                if chars.peek() == Some(&'?') {
                    chars.next();
                }
            }
            ')' => {
                if abertos == 0 {
                    return Err("há um `)` sem o `(` correspondente".into());
                }
                abertos -= 1;
                tem_alvo = true;
            }
            '|' => tem_alvo = false,
            '*' | '+' | '?' => {
                if !tem_alvo {
                    return Err(format!("o `{c}` não tem nada antes para repetir"));
                }
                // `*?`, `+?`: versão preguiçosa
                if chars.peek() == Some(&'?') {
                    chars.next();
                }
                tem_alvo = false;
            }
            '^' => tem_alvo = false,
            _ => tem_alvo = true,
        }
    }
    if em_classe {
        return Err("há um `[` sem o `]` correspondente".into());
    }
    if abertos > 0 {
        return Err("há um `(` sem o `)` correspondente".into());
    }
    Ok(())
}

/// Confere as opções: só as de `OPCOES_REGEX`, cada uma uma vez.
pub fn validar_opcoes(opcoes: &str) -> Result<(), String> {
    for (i, c) in opcoes.char_indices() {
        if !OPCOES_REGEX.contains(c) {
            return Err(format!(
                "`{c}` não é uma opção de regex (as opções são i, m e s)"
            ));
        }
        if opcoes[..i].contains(c) {
            return Err(format!("a opção `{c}` aparece duas vezes"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn padroes_bem_e_mal_escritos() {
        for ok in [
            "a+b",
            "\\d{3}-\\d{4}",
            "[a-z]+",
            "(?:ab)*",
            "[]a]",
            "a|b|",
            "^$",
            "x*?",
        ] {
            assert!(validar_padrao(ok).is_ok(), "{ok}");
        }
        for erro in ["(ab", "ab)", "[a-z", "*a", "a|+", "a\\", "(*)"] {
            assert!(validar_padrao(erro).is_err(), "{erro}");
        }
        assert!(validar_opcoes("is").is_ok());
        assert!(validar_opcoes("g").is_err());
        assert!(validar_opcoes("ii").is_err());
    }
}
