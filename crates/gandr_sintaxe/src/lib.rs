//! Sintaxe do Gandr: tokens, analisador léxico, árvore sintática e parser.

pub mod ast;
pub mod canonico;
pub mod cst;
pub mod estrangeiras;
pub mod lexer;
pub mod migrar;
pub mod nfc;
pub mod parser;
pub mod token;

pub use cst::{analisar_com_cst, analisar_cst, Cst};
pub use lexer::tokenizar;
pub use migrar::{
    com_pontos_e_virgulas, pontos_e_virgulas_faltando, por_pontos_e_virgulas, sem_acento,
};
pub use parser::{analisar, analisar_a_partir, analisar_modulo, Resultado, E_PONTO_E_VIRGULA};
