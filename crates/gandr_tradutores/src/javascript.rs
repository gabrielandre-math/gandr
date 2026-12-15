//! Tradução para JavaScript (ES2020, módulos ES), para o Node e o navegador.

use crate::emissor::Emissor;
use crate::{ArquivoGerado, ModuloEntrada, Opcoes, Tradutor};
use gandr_diagnosticos::Diagnostico;

pub struct JavaScript;

/// O módulo de apoio, com as funções da biblioteca do Gandr em JavaScript.
pub const APOIO: &str = include_str!("apoio/gandr_apoio.js");

impl Tradutor for JavaScript {
    fn nome(&self) -> &'static str {
        "JavaScript"
    }

    fn extensao(&self) -> &'static str {
        "js"
    }

    fn apoio(&self) -> ArquivoGerado {
        ArquivoGerado {
            caminho: "gandr_apoio.js".into(),
            conteudo: APOIO.into(),
        }
    }

    fn extras(&self) -> Vec<ArquivoGerado> {
        // o Node lê `.js` como módulo ES com este arquivo na pasta
        vec![ArquivoGerado {
            caminho: "package.json".into(),
            conteudo: "{ \"type\": \"module\" }\n".into(),
        }]
    }

    fn traduzir_modulo(
        &self,
        modulo: &ModuloEntrada,
        todos: &[ModuloEntrada],
        _opcoes: &Opcoes,
        diags: &mut Vec<Diagnostico>,
    ) -> ArquivoGerado {
        let (texto, d) = Emissor::novo(false, modulo, todos).traduzir();
        diags.extend(d);
        ArquivoGerado {
            caminho: format!("{}.js", modulo.caminho),
            conteudo: texto,
        }
    }
}
