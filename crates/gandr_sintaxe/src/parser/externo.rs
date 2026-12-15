//! Bloco `externo`: funções de uma biblioteca nativa chamadas pela FFI.
//!
//! ```text
//! externo "m" {
//!     função cos(x: real): real
//!     função pow(base: real, expoente: real): real
//! }
//! ```
//!
//! `externo` só é palavra de contexto: seguido de um texto começa o bloco;
//! em qualquer outro lugar continua sendo um nome comum (um rótulo
//! `externo:`, uma variável).

use super::{Parser, R};
use crate::ast::*;
use crate::cst::TipoSintaxe;
use crate::token::Tk;
use gandr_diagnosticos::Diagnostico;
use std::rc::Rc;

impl<'a> Parser<'a> {
    pub(super) fn externo(&mut self) -> R<Instr> {
        let inicio = self.avancar().span; // `externo`
        let t = self.avancar();
        let (biblioteca, span_biblioteca) = match t.tk {
            Tk::Texto(b) => (b, t.span),
            _ => unreachable!("o despacho só chama com um texto"),
        };
        let abre = self.esperar(Tk::AbreChave, "`{` com as funções da biblioteca")?;
        let mut funcoes = Vec::new();
        let mut fechou = false;
        loop {
            self.pular_nls();
            if self.eh(&Tk::FechaChave) || self.eh(&Tk::Fim) {
                break;
            }
            match self.funcao_externa() {
                Ok(f) => funcoes.push(f),
                Err(()) => {
                    // o erro já foi dado: pula até o `}` do bloco
                    fechou = self.pular_resto_do_bloco();
                    break;
                }
            }
        }
        if !fechou {
            self.esperar_fecha(Tk::FechaChave, abre)?;
        }
        let span = self.desde(inicio);
        self.pular_nls();
        Ok(Instr {
            tipo: InstrK::Externo(Externo {
                biblioteca,
                span_biblioteca,
                funcoes,
            }),
            span,
        })
    }

    /// Uma linha `função nome(params): retorno`, sem corpo.
    fn funcao_externa(&mut self) -> R<Rc<Funcao>> {
        if !self.eh(&Tk::Funcao) {
            let s = self.olhar_span();
            let achado = self.olhar().descricao();
            self.diags.push(
                Diagnostico::erro(
                    "E1001",
                    format!("esperava `função`, mas encontrei {achado}"),
                )
                .em(s, "dentro de `externo` só vão declarações de funções")
                .sugerindo("escreva uma função por linha, sem corpo: função cos(x: real): real"),
            );
            return Err(());
        }
        let m = self.abrir();
        let ini = self.avancar().span;
        let (nome, span_nome) = self.esperar_nome("o nome da função da biblioteca")?;
        let params = self.parametros()?;
        let retorno = if self.veio(&Tk::DoisPontos) {
            Some(self.tipo()?)
        } else {
            None
        };
        if self.eh(&Tk::AbreChave) {
            let s = self.olhar_span();
            self.diags.push(
                Diagnostico::erro("E1001", format!("a função externa `{nome}` não tem corpo"))
                    .em(s, "o corpo está na biblioteca")
                    .explicando("dentro de `externo` só se declara o nome, os parâmetros e o retorno da função escrita em C")
                    .sugerindo("tire o bloco `{ }`; para escrever a função em Gandr, declare-a fora do `externo`"),
            );
            return Err(());
        }
        let decl = Decl {
            id: self.novo_id(),
            nome,
            span: span_nome,
        };
        let span = self.desde(ini);
        self.fechar(m, TipoSintaxe::DeclFuncao);
        let f = Rc::new(Funcao {
            id: self.novo_id(),
            nome: Some(decl),
            params,
            retorno,
            corpo: CorpoFuncao::Bloco(Bloco {
                instrucoes: Vec::new(),
                span: self.anterior,
            }),
            span,
            decoradores: Vec::new(),
            genericos: Vec::new(),
        });
        self.fim_instrucao()?;
        Ok(f)
    }

    /// Depois de um erro dentro do bloco, pula até o `}` que o fecha (e o
    /// consome). Diz se achou.
    fn pular_resto_do_bloco(&mut self) -> bool {
        let mut nivel = 0i32;
        loop {
            match self.olhar() {
                Tk::Fim => return false,
                Tk::AbreChave => nivel += 1,
                Tk::FechaChave if nivel == 0 => {
                    self.avancar();
                    return true;
                }
                Tk::FechaChave => nivel -= 1,
                _ => {}
            }
            self.avancar();
        }
    }
}
