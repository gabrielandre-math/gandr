//! Sintaxe do Gandr: tokens, analisador léxico, árvore sintática e parser.

pub mod ast;
pub mod estrangeiras;
pub mod lexer;
pub mod parser;
pub mod token;

pub use lexer::tokenizar;
pub use parser::{analisar, analisar_a_partir, analisar_modulo, Resultado};
