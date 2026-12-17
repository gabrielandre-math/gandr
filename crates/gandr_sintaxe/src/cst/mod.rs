//! Árvore sintática concreta (CST), sem perdas, no estilo do rowan.
//!
//! A AST (`crate::ast`) guarda o significado do programa e descarta espaços e
//! comentários. A CST guarda o texto inteiro: cada token, cada espaço, cada
//! quebra de linha e cada comentário, agrupados em nós tipados (declarações,
//! classes, funções, parâmetros, blocos, comandos e expressões). É ela que o
//! formatador e o servidor de linguagem usam quando precisam do texto como foi
//! escrito.
//!
//! Garantia: `analisar_cst(fonte).0.texto() == fonte` para qualquer entrada,
//! inclusive com erros de sintaxe.
//!
//! São duas árvores, como no rowan:
//!
//! - a **verde** (`verde`): imutável, sem posições nem pais, só tipo, largura e
//!   filhos; pode ser compartilhada;
//! - a **vermelha** (`vermelho`): uma vista da verde com posições absolutas e
//!   pais, criada sob demanda durante a navegação.
//!
//! ```
//! use gandr_sintaxe::cst::{analisar_cst, TipoSintaxe};
//!
//! let fonte = "var x = 1; // um\n";
//! let (cst, diags) = analisar_cst(fonte);
//! assert!(diags.is_empty());
//! assert_eq!(cst.texto(), fonte);
//! let decl = cst.raiz().filhos()[0].clone();
//! assert_eq!(decl.tipo(), TipoSintaxe::DeclVar);
//! let um = cst.token_em(8).unwrap();
//! assert_eq!(um.texto(), "1");
//! let fim = cst.token_em(9).unwrap();
//! assert_eq!(fim.texto(), ";");
//! assert_eq!(fim.trivia_depois()[1].texto(), "// um");
//! ```

pub(crate) mod construtor;
mod tipo;
mod verde;
mod vermelho;

pub use tipo::TipoSintaxe;
pub use verde::{ElementoVerde, NoVerde, TokenVerde};
pub use vermelho::{ElementoSintaxe, NoSintaxe, TokenSintaxe};

use crate::lexer::tokenizar_com_trivia;
use crate::parser::{analisar_com_marcas, Resultado};
use gandr_diagnosticos::Diagnostico;
use std::fmt::Write;

/// Uma árvore concreta: a raiz (`Arquivo`) cobre o arquivo inteiro.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cst {
    raiz: NoSintaxe,
}

/// Analisa o arquivo e devolve a árvore concreta e os diagnósticos (os mesmos
/// de `analisar`).
pub fn analisar_cst(fonte: &str) -> (Cst, Vec<Diagnostico>) {
    let (r, cst) = analisar_com_cst(fonte);
    (cst, r.diagnosticos)
}

/// Analisa o arquivo uma vez e devolve a AST (igual à de `analisar`) e a CST.
pub fn analisar_com_cst(fonte: &str) -> (Resultado, Cst) {
    let (tokens, trivia, diags) = tokenizar_com_trivia(fonte, 0);
    let (r, marcas) = analisar_com_marcas(fonte, tokens.clone(), diags);
    let raiz = construtor::construir(fonte, &tokens, &trivia, &marcas);
    (r, Cst { raiz })
}

impl Cst {
    pub fn raiz(&self) -> NoSintaxe {
        self.raiz.clone()
    }

    /// O texto da árvore: sempre igual à fonte analisada.
    pub fn texto(&self) -> String {
        self.raiz.texto()
    }

    /// Todos os tokens em ordem, inclusive a trivia.
    pub fn tokens(&self) -> Vec<TokenSintaxe> {
        self.raiz.tokens()
    }

    /// O token na posição (em bytes). Numa fronteira fica o da direita.
    pub fn token_em(&self, pos: u32) -> Option<TokenSintaxe> {
        self.raiz.token_em(pos)
    }

    /// O token significativo sob o cursor: na fronteira entre um token e a
    /// trivia (cursor logo depois de um nome, por exemplo) fica o token.
    pub fn token_sob_cursor(&self, pos: u32) -> Option<TokenSintaxe> {
        let t = self.token_em(pos)?;
        if !t.eh_trivia() && t.intervalo().inicio <= pos && pos < t.intervalo().fim {
            return Some(t);
        }
        match t.token_anterior() {
            Some(a) if !a.eh_trivia() && a.intervalo().fim == pos => Some(a),
            _ => Some(t),
        }
    }

    /// O nó mais interno que contém a posição.
    pub fn no_em(&self, pos: u32) -> NoSintaxe {
        match self.token_sob_cursor(pos) {
            Some(t) => t.pai(),
            None => self.raiz(),
        }
    }

    /// O menor nó que cobre o trecho inteiro.
    pub fn no_que_cobre(&self, inicio: u32, fim: u32) -> NoSintaxe {
        self.raiz.no_que_cobre(inicio, fim)
    }

    /// A árvore em texto, um elemento por linha, para depuração:
    ///
    /// ```text
    /// Arquivo@0..10
    ///   DeclVar@0..9
    ///     PalavraVar@0..3 "var"
    ///     Espaco@3..4 " "
    /// ```
    pub fn despejar(&self) -> String {
        let mut s = String::new();
        despejar_no(&self.raiz, 0, &mut s);
        s
    }
}

fn despejar_no(no: &NoSintaxe, nivel: usize, s: &mut String) {
    let _ = writeln!(s, "{}{:?}", "  ".repeat(nivel), no);
    for e in no.filhos_e_tokens() {
        match e {
            ElementoSintaxe::No(n) => despejar_no(&n, nivel + 1, s),
            ElementoSintaxe::Token(t) => {
                let _ = writeln!(s, "{}{:?}", "  ".repeat(nivel + 1), t);
            }
        }
    }
}

#[cfg(test)]
mod testes;
