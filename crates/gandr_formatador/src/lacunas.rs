//! O que fica entre dois tokens: espaços, quebras de linha e comentários. O
//! lexador normal descarta tudo isso; o formatador lê da árvore sintática
//! concreta (`gandr_sintaxe::cst`), que guarda cada pedaço de trivia.

use gandr_sintaxe::cst::{Cst, TipoSintaxe};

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

/// As lacunas do arquivo, a partir da trivia da CST: a lacuna `k` é a que vem
/// antes do `k`-ésimo token significativo, e a última é a do fim do arquivo.
/// Há sempre um item a mais que o número de tokens significativos.
pub(crate) fn lacunas(cst: &Cst) -> Vec<Vec<ItemLacuna>> {
    let mut todas = Vec::new();
    let mut atual = Vec::new();
    let mut espacos = 0usize;
    for t in cst.tokens() {
        match t.tipo() {
            TipoSintaxe::QuebraLinha => {
                atual.push(ItemLacuna::Quebra);
                espacos = 0;
            }
            // `\r` e a marca de ordem de bytes não contam como espaço
            TipoSintaxe::Espaco => {
                espacos += t
                    .texto()
                    .chars()
                    .filter(|c| matches!(c, ' ' | '\t'))
                    .count();
            }
            TipoSintaxe::ComentarioLinha => {
                atual.push(ItemLacuna::Comentario(Comentario {
                    texto: t.texto().trim_end().to_string(),
                    de_linha: true,
                    espacos_antes: espacos,
                }));
                espacos = 0;
            }
            TipoSintaxe::ComentarioBloco => {
                let texto = t
                    .texto()
                    .split('\n')
                    .map(str::trim_end)
                    .collect::<Vec<_>>()
                    .join("\n");
                atual.push(ItemLacuna::Comentario(Comentario {
                    texto,
                    de_linha: false,
                    espacos_antes: espacos,
                }));
                espacos = 0;
            }
            _ => {
                todas.push(std::mem::take(&mut atual));
                espacos = 0;
            }
        }
    }
    todas.push(atual);
    todas
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn comentarios_e_quebras() {
        let (cst, _) = gandr_sintaxe::analisar_cst("x  // oi  \r\n\n /* a /* b */ c */ y");
        let l = lacunas(&cst);
        assert_eq!(l.len(), 3);
        assert!(l[0].is_empty());
        let itens = &l[1];
        assert_eq!(itens.len(), 4);
        assert!(
            matches!(&itens[0], ItemLacuna::Comentario(c) if c.texto == "// oi" && c.de_linha && c.espacos_antes == 2)
        );
        assert_eq!(itens[1], ItemLacuna::Quebra);
        assert_eq!(itens[2], ItemLacuna::Quebra);
        assert!(
            matches!(&itens[3], ItemLacuna::Comentario(c) if c.texto == "/* a /* b */ c */" && !c.de_linha && c.espacos_antes == 1)
        );
        assert!(l[2].is_empty());
    }
}
