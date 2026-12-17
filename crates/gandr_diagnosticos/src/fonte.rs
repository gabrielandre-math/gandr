/// Intervalo de bytes no código-fonte, `[inicio, fim)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Span {
    pub inicio: u32,
    pub fim: u32,
}

impl Span {
    pub fn new(inicio: usize, fim: usize) -> Self {
        Span {
            inicio: inicio as u32,
            fim: fim as u32,
        }
    }

    /// O menor intervalo que contém os dois.
    pub fn juntar(self, outro: Span) -> Span {
        Span {
            inicio: self.inicio.min(outro.inicio),
            fim: self.fim.max(outro.fim),
        }
    }

    pub fn deslocar(self, base: u32) -> Span {
        Span {
            inicio: self.inicio + base,
            fim: self.fim + base,
        }
    }
}

/// Linha e coluna, ambas começando em 1. A coluna conta caracteres, não bytes,
/// para que acentos não desloquem o sublinhado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Posicao {
    pub linha: usize,
    pub coluna: usize,
}

/// Um arquivo de código-fonte com o mapa de linhas.
#[derive(Debug, Clone)]
pub struct Fonte {
    pub nome: String,
    pub texto: String,
    inicios: Vec<usize>,
}

impl Fonte {
    pub fn new(nome: impl Into<String>, texto: impl Into<String>) -> Self {
        let texto = texto.into();
        let mut inicios = vec![0];
        for (i, b) in texto.bytes().enumerate() {
            if b == b'\n' {
                inicios.push(i + 1);
            }
        }
        Fonte {
            nome: nome.into(),
            texto,
            inicios,
        }
    }

    /// Índice (a partir de 0) da linha que contém o byte `deslocamento`.
    pub fn linha_de(&self, deslocamento: usize) -> usize {
        match self.inicios.binary_search(&deslocamento) {
            Ok(i) => i,
            Err(i) => i - 1,
        }
    }

    pub fn posicao(&self, deslocamento: u32) -> Posicao {
        let deslocamento = (deslocamento as usize).min(self.texto.len());
        let linha = self.linha_de(deslocamento);
        let inicio = self.inicios[linha];
        let coluna = self.texto[inicio..deslocamento].chars().count() + 1;
        Posicao {
            linha: linha + 1,
            coluna,
        }
    }

    /// Texto da linha `numero` (a partir de 1), sem a quebra de linha.
    pub fn linha(&self, numero: usize) -> &str {
        let i = numero - 1;
        let inicio = self.inicios[i];
        let fim = self.inicios.get(i + 1).copied().unwrap_or(self.texto.len());
        self.texto[inicio..fim].trim_end_matches(['\n', '\r'])
    }

    pub fn total_linhas(&self) -> usize {
        self.inicios.len()
    }

    pub fn trecho(&self, span: Span) -> &str {
        let fim = (span.fim as usize).min(self.texto.len());
        let inicio = (span.inicio as usize).min(fim);
        &self.texto[inicio..fim]
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn colunas_contam_caracteres() {
        let f = Fonte::new("t", "var ação = 1;\nescreva(ação);\n");
        let pos = f.posicao(f.texto.find('=').unwrap() as u32);
        assert_eq!(
            pos,
            Posicao {
                linha: 1,
                coluna: 10
            }
        );
        let pos = f.posicao(f.texto.find("escreva").unwrap() as u32);
        assert_eq!(
            pos,
            Posicao {
                linha: 2,
                coluna: 1
            }
        );
        assert_eq!(f.linha(2), "escreva(ação);");
    }
}
