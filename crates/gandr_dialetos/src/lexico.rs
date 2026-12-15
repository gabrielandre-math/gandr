//! Analisador léxico comum aos três dialetos.
//!
//! Cada dialeto tem as suas regras de comentário, de texto e de operadores,
//! descritas numa [`Config`]. O resultado é uma lista de tokens com a posição
//! no texto original, para que os erros apontem para o arquivo do aluno.

use gandr_diagnosticos::{Diagnostico, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum TokK {
    /// Identificador ou palavra-chave (os dialetos decidem o que é palavra-chave).
    Nome(String),
    /// Número inteiro, como escrito.
    Inteiro(String),
    /// Número real, como escrito (com ponto).
    Real(String),
    /// Texto entre aspas duplas (ou simples, nos dialetos que aceitam).
    Texto(String),
    /// Texto entre aspas simples, nos dialetos em que isso é um caractere.
    Caractere(String),
    /// Operador ou pontuação.
    Op(&'static str),
    NovaLinha,
    Fim,
}

#[derive(Debug, Clone)]
pub struct Tok {
    pub k: TokK,
    pub span: Span,
    /// Linha no arquivo original, começando em 1.
    pub linha: u32,
}

impl Tok {
    pub fn eh_op(&self, op: &str) -> bool {
        matches!(&self.k, TokK::Op(o) if *o == op)
    }

    /// Descrição curta para mensagens de erro.
    pub fn descrever(&self) -> String {
        match &self.k {
            TokK::Nome(n) => format!("`{n}`"),
            TokK::Inteiro(n) | TokK::Real(n) => format!("o número `{n}`"),
            TokK::Texto(_) => "um texto".into(),
            TokK::Caractere(_) => "um caractere".into(),
            TokK::Op(RECUO) => "um bloco recuado".into(),
            TokK::Op(FIM_RECUO) => "o fim do bloco recuado".into(),
            TokK::Op(o) => format!("`{o}`"),
            TokK::NovaLinha => "o fim da linha".into(),
            TokK::Fim => "o fim do arquivo".into(),
        }
    }
}

/// Marca de começo de bloco recuado (Pituguês), inserida depois da análise léxica.
pub const RECUO: &str = "<recuo>";
/// Marca de fim de bloco recuado (Pituguês).
pub const FIM_RECUO: &str = "<fim do recuo>";

pub struct Config {
    /// `{ ... }` é comentário (VisuAlg).
    pub comentario_chaves: bool,
    /// `# ...` é comentário até o fim da linha (Pituguês, Potigol).
    pub comentario_cerquilha: bool,
    /// `//` começa comentário (falso no Prisma, em que `--` é o comentário).
    pub comentario_barras: bool,
    /// `/* ... */` é comentário.
    pub comentario_bloco: bool,
    /// Texto aceita sequências de escape com barra invertida.
    pub escapes: bool,
    /// Aspas simples delimitam caractere (Portugol Studio); se falso, delimitam texto.
    pub aspas_simples_caractere: bool,
    /// Aspas simples são aceitas.
    pub aspas_simples: bool,
    /// Texto pode atravessar linhas.
    pub texto_multilinha: bool,
    /// Operadores e pontuação, do mais longo para o mais curto.
    pub operadores: &'static [&'static str],
}

pub struct Lexico {
    pub tokens: Vec<Tok>,
    pub diagnosticos: Vec<Diagnostico>,
}

pub fn tokenizar(texto: &str, cfg: &Config) -> Lexico {
    let chars: Vec<(usize, char)> = texto.char_indices().collect();
    let mut tokens = Vec::new();
    let mut diags = Vec::new();
    let mut i = 0;
    let mut linha: u32 = 1;
    let fim_txt = texto.len();
    let byte = |i: usize| chars.get(i).map(|c| c.0).unwrap_or(fim_txt);
    while i < chars.len() {
        let (b, c) = chars[i];
        let prox = chars.get(i + 1).map(|c| c.1);
        if c == '\n' {
            if !matches!(
                tokens.last(),
                Some(Tok {
                    k: TokK::NovaLinha,
                    ..
                })
            ) {
                tokens.push(Tok {
                    k: TokK::NovaLinha,
                    span: Span::new(b, b + 1),
                    linha,
                });
            }
            linha += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() || c == '\u{feff}' {
            i += 1;
            continue;
        }
        // comentários
        if (cfg.comentario_barras && c == '/' && prox == Some('/'))
            || (cfg.comentario_cerquilha && c == '#')
        {
            while i < chars.len() && chars[i].1 != '\n' {
                i += 1;
            }
            continue;
        }
        if cfg.comentario_bloco && c == '/' && prox == Some('*') {
            let inicio = i;
            let linha_ini = linha;
            i += 2;
            let mut fechou = false;
            while i < chars.len() {
                if chars[i].1 == '*' && chars.get(i + 1).map(|c| c.1) == Some('/') {
                    i += 2;
                    fechou = true;
                    break;
                }
                if chars[i].1 == '\n' {
                    linha += 1;
                }
                i += 1;
            }
            if !fechou {
                diags.push(
                    Diagnostico::erro("E1503", "comentário não foi fechado")
                        .em(
                            Span::new(byte(inicio), byte(inicio) + 2),
                            format!("o comentário começa aqui, na linha {linha_ini}"),
                        )
                        .sugerindo("feche o comentário com */"),
                );
            }
            continue;
        }
        if cfg.comentario_chaves && c == '{' {
            let inicio = i;
            i += 1;
            let mut fechou = false;
            while i < chars.len() {
                if chars[i].1 == '}' {
                    i += 1;
                    fechou = true;
                    break;
                }
                if chars[i].1 == '\n' {
                    linha += 1;
                }
                i += 1;
            }
            if !fechou {
                diags.push(
                    Diagnostico::erro("E1503", "comentário não foi fechado")
                        .em(
                            Span::new(byte(inicio), byte(inicio) + 1),
                            "o comentário começa aqui",
                        )
                        .sugerindo("feche o comentário com }"),
                );
            }
            continue;
        }
        // nomes
        if c.is_alphabetic() || c == '_' {
            let inicio = i;
            while i < chars.len() && (chars[i].1.is_alphanumeric() || chars[i].1 == '_') {
                i += 1;
            }
            let s: String = chars[inicio..i].iter().map(|c| c.1).collect();
            tokens.push(Tok {
                k: TokK::Nome(s),
                span: Span::new(b, byte(i)),
                linha,
            });
            continue;
        }
        // números
        if c.is_ascii_digit() {
            let inicio = i;
            while i < chars.len() && chars[i].1.is_ascii_digit() {
                i += 1;
            }
            let mut real = false;
            if i < chars.len()
                && chars[i].1 == '.'
                && chars.get(i + 1).is_some_and(|c| c.1.is_ascii_digit())
            {
                real = true;
                i += 1;
                while i < chars.len() && chars[i].1.is_ascii_digit() {
                    i += 1;
                }
            }
            if i < chars.len()
                && (chars[i].1 == 'e' || chars[i].1 == 'E')
                && (chars.get(i + 1).is_some_and(|c| c.1.is_ascii_digit())
                    || (chars.get(i + 1).is_some_and(|c| c.1 == '-' || c.1 == '+')
                        && chars.get(i + 2).is_some_and(|c| c.1.is_ascii_digit())))
            {
                real = true;
                i += 2;
                while i < chars.len() && chars[i].1.is_ascii_digit() {
                    i += 1;
                }
            }
            let s: String = chars[inicio..i].iter().map(|c| c.1).collect();
            tokens.push(Tok {
                k: if real {
                    TokK::Real(s)
                } else {
                    TokK::Inteiro(s)
                },
                span: Span::new(b, byte(i)),
                linha,
            });
            continue;
        }
        // textos
        if c == '"' || (c == '\'' && cfg.aspas_simples) {
            let inicio = i;
            let linha_ini = linha;
            i += 1;
            let mut s = String::new();
            let mut fechou = false;
            while i < chars.len() {
                let ch = chars[i].1;
                if ch == c {
                    i += 1;
                    fechou = true;
                    break;
                }
                if ch == '\n' {
                    if !cfg.texto_multilinha {
                        break;
                    }
                    linha += 1;
                }
                if ch == '\\' && cfg.escapes && i + 1 < chars.len() {
                    let e = chars[i + 1].1;
                    let traduzido = match e {
                        'n' => Some('\n'),
                        't' => Some('\t'),
                        'r' => Some('\r'),
                        '0' => Some('\0'),
                        '\\' => Some('\\'),
                        '"' => Some('"'),
                        '\'' => Some('\''),
                        _ => None,
                    };
                    match traduzido {
                        Some(t) => {
                            s.push(t);
                            i += 2;
                        }
                        None => {
                            s.push('\\');
                            i += 1;
                        }
                    }
                    continue;
                }
                s.push(ch);
                i += 1;
            }
            if !fechou {
                diags.push(
                    Diagnostico::erro("E1502", "texto não foi fechado")
                        .em(
                            Span::new(byte(inicio), byte(i)),
                            format!("o texto começa aqui, na linha {linha_ini}"),
                        )
                        .sugerindo(format!("feche o texto com {c} na mesma linha")),
                );
            }
            let k = if c == '\'' && cfg.aspas_simples_caractere {
                TokK::Caractere(s)
            } else {
                TokK::Texto(s)
            };
            tokens.push(Tok {
                k,
                span: Span::new(b, byte(i)),
                linha: linha_ini,
            });
            continue;
        }
        // operadores
        let resto = &texto[b..];
        if let Some(op) = cfg.operadores.iter().find(|op| resto.starts_with(**op)) {
            let n = op.chars().count();
            tokens.push(Tok {
                k: TokK::Op(op),
                span: Span::new(b, b + op.len()),
                linha,
            });
            i += n;
            continue;
        }
        diags.push(
            Diagnostico::erro("E1501", format!("caractere inesperado `{c}`"))
                .em(Span::new(b, b + c.len_utf8()), "não faz parte da linguagem"),
        );
        i += 1;
    }
    tokens.push(Tok {
        k: TokK::Fim,
        span: Span::new(fim_txt, fim_txt),
        linha,
    });
    Lexico {
        tokens,
        diagnosticos: diags,
    }
}

/// Forma de comparação de palavras-chave: minúsculas e sem acentos.
pub fn chave(s: &str) -> String {
    gandr_diagnosticos::sem_acentos(s).to_lowercase()
}
