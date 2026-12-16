//! Sintaxe do Gandr: tokens, analisador léxico, árvore sintática e parser.

pub mod ast;
pub mod canonico;
pub mod cst;
pub mod estrangeiras;
pub mod lexer;
pub mod nfc;
pub mod parser;
pub mod token;

pub use cst::{analisar_com_cst, analisar_cst, Cst};
pub use lexer::tokenizar;
pub use parser::{analisar, analisar_a_partir, analisar_modulo, Resultado};
