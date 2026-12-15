//! Leitura do texto que fica entre dois tokens: espaços, quebras de linha e
//! comentários. O lexador descarta tudo isso; o formatador precisa dos
//! comentários e de saber onde havia quebras de linha.

/// Um comentário encontrado entre dois tokens, com o texto original.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Comentario {
    /// Texto do comentário, de `//` ou `/*` até o fim (sem a quebra de linha).
    pub texto: String,
    /// `true` para `// ...`, que vai até o fim da linha.
    pub de_linha: bool,
    /// Espaços que havia antes do comentário na mesma linha (para manter o
    /// alinhamento de comentários no fim de linhas).
    pub espacos_antes: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ItemLacuna {
    /// Uma quebra de linha fora de comentário de bloco.
    Quebra,
    Comentario(Comentario),
}

/// Separa a lacuna entre dois tokens em quebras de linha e comentários.
/// A lacuna só contém espaço em branco e comentários (o programa já passou pelo
/// lexador sem erros).
pub(crate) fn ler_lacuna(texto: &str) -> Vec<ItemLacuna> {
    let mut itens = Vec::new();
    let bytes = texto.as_bytes();
    let mut i = 0;
    let mut espacos = 0usize;
    while i < bytes.len() {
        match bytes[i] {
            b'\n' => {
                itens.push(ItemLacuna::Quebra);
                espacos = 0;
                i += 1;
            }
            b' ' | b'\t' => {
                espacos += 1;
                i += 1;
            }
            b'\r' => i += 1,
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                let fim = texto[i..].find('\n').map(|p| i + p).unwrap_or(texto.len());
                let conteudo = texto[i..fim].trim_end().to_string();
                itens.push(ItemLacuna::Comentario(Comentario {
                    texto: conteudo,
                    de_linha: true,
                    espacos_antes: espacos,
                }));
                espacos = 0;
                i = fim;
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                let fim = fim_comentario_bloco(texto, i);
                let conteudo = texto[i..fim]
                    .split('\n')
                    .map(|l| l.trim_end())
                    .collect::<Vec<_>>()
                    .join("\n");
                itens.push(ItemLacuna::Comentario(Comentario {
                    texto: conteudo,
                    de_linha: false,
                    espacos_antes: espacos,
                }));
                espacos = 0;
                i = fim;
            }
            _ => {
                // Outros brancos (como a marca de ordem de bytes) não importam.
                let c = texto[i..].chars().next().map(char::len_utf8).unwrap_or(1);
                i += c;
            }
        }
    }
    itens
}

/// Posição logo depois do `*/` que fecha o comentário de bloco iniciado em `inicio`
/// (comentários de bloco podem ser aninhados, como no lexador).
fn fim_comentario_bloco(texto: &str, inicio: usize) -> usize {
    let bytes = texto.as_bytes();
    let mut i = inicio + 2;
    let mut nivel = 1;
    while i < bytes.len() {
        if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
            nivel -= 1;
            i += 2;
            if nivel == 0 {
                return i;
            }
        } else if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
            nivel += 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    texto.len()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn comentarios_e_quebras() {
        let itens = ler_lacuna("  // oi  \r\n\n /* a /* b */ c */ ");
        assert_eq!(itens.len(), 4);
        assert!(
            matches!(&itens[0], ItemLacuna::Comentario(c) if c.texto == "// oi" && c.de_linha && c.espacos_antes == 2)
        );
        assert_eq!(itens[1], ItemLacuna::Quebra);
        assert_eq!(itens[2], ItemLacuna::Quebra);
        assert!(
            matches!(&itens[3], ItemLacuna::Comentario(c) if c.texto == "/* a /* b */ c */" && !c.de_linha)
        );
    }
}
