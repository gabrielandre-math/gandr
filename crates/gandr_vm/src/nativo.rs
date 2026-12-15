//! Valores opacos criados pela biblioteca padrão (expressão regular, arquivo
//! aberto, data, duração, cronômetro, fração...).
//!
//! A máquina só sabe exibir, comparar e despachar métodos deles: cada um diz o
//! código do seu receptor (a mesma numeração de `gandr_semantica::Receptor`), e
//! os métodos ficam na tabela de métodos nativos, como os de texto e vetor.

use std::any::Any;
use std::cmp::Ordering;
use std::fmt::Debug;

pub trait ValorNativo: Debug {
    /// Código do receptor dos métodos deste valor.
    fn receptor(&self) -> u8;
    /// Nome do tipo em mensagens e em `tipo de`.
    fn nome_tipo(&self) -> &'static str;
    /// Texto que `escreva` mostra.
    fn exibir(&self) -> String;
    /// Igualdade de valor (a identidade já é testada antes).
    fn igual(&self, _outro: &dyn ValorNativo) -> bool {
        false
    }
    /// Ordem, para os tipos que têm uma (datas, durações, frações).
    fn comparar(&self, _outro: &dyn ValorNativo) -> Option<Ordering> {
        None
    }
    /// Campo lido com `valor.nome`, sem parênteses (a resposta HTTP tem
    /// `estado` e `cabeçalhos`); `None` se não houver.
    fn campo(&self, _nome: &str) -> Option<crate::Valor> {
        None
    }
    fn como_any(&self) -> &dyn Any;
}
