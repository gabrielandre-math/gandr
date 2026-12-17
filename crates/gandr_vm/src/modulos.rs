//! Módulos carregados pela importação dinâmica `importar("nome")`.
//!
//! O carregador já verificou e compilou cada módulo; aqui fica o que falta
//! para a execução: o código do topo, que roda na primeira importação (e não
//! no início do programa), e os nomes exportados, que viram os campos do
//! objeto devolvido.

use crate::poo::classe_vazia;
use crate::Txt;
use crate::{Closure, ErroExec, Proto, Resultado, Valor, Vm};
use std::rc::Rc;

/// Um módulo que pode ser pedido por `importar("nome")`.
pub struct ModuloDinamico {
    /// Nome mostrado ao exibir o objeto do módulo.
    pub nome: Txt,
    /// Código do topo do arquivo, ainda não executado. `None` quando ele
    /// já rodou (por um import estático ou por uma importação anterior).
    pub inicio: Option<Rc<Proto>>,
    /// Nome exportado e a global que guarda o valor.
    pub exportados: Vec<(Txt, u32)>,
    /// O objeto do módulo, criado na primeira importação.
    pub valor: Option<Valor>,
}

impl Vm {
    /// Deixa um módulo disponível para `importar("nome")`.
    pub fn registrar_modulo(&mut self, chave: Txt, m: ModuloDinamico) {
        self.modulos_dinamicos.insert(chave, m);
    }

    /// Executa o topo do módulo (só na primeira vez) e devolve um objeto com
    /// os nomes que ele exporta.
    pub(crate) fn importar_modulo(&mut self, chave: &str) -> Resultado<Valor> {
        let Some(m) = self.modulos_dinamicos.get_mut(chave) else {
            // a verificação só deixa passar módulos que o carregador achou
            return Err(ErroExec::novo(
                "E3099",
                format!("o módulo `{chave}` não foi carregado"),
            ));
        };
        if let Some(v) = &m.valor {
            return Ok(v.clone());
        }
        if let Some(p) = m.inicio.take() {
            let f = Valor::Funcao(Rc::new(Closure {
                proto: p,
                capturas: Vec::new(),
            }));
            self.chamar(&f, &[])?;
        }
        let m = &self.modulos_dinamicos[chave];
        let nome = m.nome.clone();
        let campos: Vec<Txt> = m.exportados.iter().map(|(n, _)| n.clone()).collect();
        let valores: Vec<Valor> = m
            .exportados
            .iter()
            .map(|(_, g)| {
                self.globais
                    .get(*g as usize)
                    .cloned()
                    .unwrap_or(Valor::Nulo)
            })
            .collect();
        let classe = Rc::new(classe_vazia(
            &nome,
            u32::MAX,
            0,
            None,
            Vec::new(),
            campos,
            false,
        ));
        let v = self.novo_objeto(&classe, None, valores);
        if let Some(m) = self.modulos_dinamicos.get_mut(chave) {
            m.valor = Some(v.clone());
        }
        Ok(v)
    }
}
