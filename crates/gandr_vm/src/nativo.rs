//! Valores opacos criados pela biblioteca padrão (expressão regular, arquivo
//! aberto, data, duração, cronômetro, fração...).
//!
//! A máquina só sabe exibir, comparar e despachar métodos deles: cada um diz o
//! código do seu receptor (a mesma numeração de `gandr_semantica::Receptor`), e
//! os métodos ficam na tabela de métodos nativos, como os de texto e vetor.

use std::any::Any;
use std::cmp::Ordering;
use std::fmt::Debug;

/// Um valor da biblioteca como o passo a passo o desenha: o conteúdo de
/// verdade (as linhas da tabela, os pontos da imagem) em vez do texto.
#[derive(Debug, Clone, PartialEq)]
pub enum Vista {
    /// Nome e valor de cada parte (`estado`, `corpo` de uma resposta).
    Campos(Vec<(&'static str, String)>),
    /// Uma tabela com cabeçalho: só o começo, e o tamanho inteiro à parte.
    Tabela {
        colunas: Vec<String>,
        linhas: Vec<Vec<String>>,
        total_linhas: usize,
        total_colunas: usize,
    },
    /// Valores em sequência, com o nome deles (a coluna de onde a série saiu).
    Valores {
        nome: String,
        itens: Vec<String>,
        total: usize,
    },
    /// Uma imagem pronta para a página (`data:`), com o tamanho em pontos.
    Imagem {
        endereco: String,
        largura: usize,
        altura: usize,
    },
}

/// Linhas e colunas de uma tabela, e valores de uma série, que uma [`Vista`] leva.
pub const VISTA_LINHAS: usize = 8;
pub const VISTA_COLUNAS: usize = 8;
pub const VISTA_VALORES: usize = 60;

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
    /// O valor tem desenho próprio no passo a passo? Sem ele, o texto de
    /// [`ValorNativo::exibir`] aparece numa casa (uma data, uma fração, uma cor).
    fn tem_vista(&self) -> bool {
        false
    }
    /// O desenho do valor, para quem respondeu sim a [`ValorNativo::tem_vista`].
    fn vista(&self) -> Option<Vista> {
        None
    }
    /// Os itens que `para cada` percorre (as linhas de uma tabela, por
    /// exemplo), ou `None` se o valor não pode ser percorrido.
    fn itens(&self) -> Option<Vec<crate::Valor>> {
        None
    }
    /// Os valores que este valor segura (o coletor dos objetos os
    /// atravessa); os tipos que guardam valores do programa devolvem os seus.
    fn valores(&self) -> Vec<crate::Valor> {
        Vec::new()
    }
    /// Acesso com `[ ]` (`tabela["coluna"]`), ou `None` se o valor não tem.
    fn indice(&self, _i: &crate::Valor) -> Option<crate::Resultado<crate::Valor>> {
        None
    }
    /// Atribuição com `[ ]` (`tabela["nova"] = valores`), ou `None` se o
    /// valor não aceita.
    fn guardar(&self, _i: &crate::Valor, _v: crate::Valor) -> Option<crate::Resultado<()>> {
        None
    }
}
