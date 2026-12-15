//! Tradução para Python 3 (3.8 ou mais novo).

use crate::emissor::Emissor;
use crate::{ArquivoGerado, ModuloEntrada, Opcoes, Tradutor};
use gandr_diagnosticos::Diagnostico;

pub struct Python;

/// O módulo de apoio, com as funções da biblioteca do Gandr em Python.
pub const APOIO: &str = include_str!("apoio/gandr_apoio.py");

impl Tradutor for Python {
    fn nome(&self) -> &'static str {
        "Python"
    }

    fn extensao(&self) -> &'static str {
        "py"
    }

    fn apoio(&self) -> ArquivoGerado {
        ArquivoGerado {
            caminho: "gandr_apoio.py".into(),
            conteudo: APOIO.into(),
        }
    }

    fn traduzir_modulo(
        &self,
        modulo: &ModuloEntrada,
        todos: &[ModuloEntrada],
        _opcoes: &Opcoes,
        diags: &mut Vec<Diagnostico>,
    ) -> ArquivoGerado {
        let (texto, d) = Emissor::novo(true, modulo, todos).traduzir();
        diags.extend(d);
        ArquivoGerado {
            caminho: format!("{}.py", modulo.caminho),
            conteudo: texto,
        }
    }
}
