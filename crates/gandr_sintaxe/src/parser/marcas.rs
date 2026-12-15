//! Marcas de nó para a árvore concreta (CST).
//!
//! Quando o parser roda pela árvore concreta (`analisar_com_marcas`), cada regra
//! completada deixa uma marca: o tipo do nó e o trecho em bytes, do primeiro ao
//! último token significativo. No modo normal nada é guardado. O construtor da
//! CST (`cst/construtor.rs`) junta as marcas com os tokens e a trivia.
//!
//! Como marcar uma regra nova:
//!
//! - expressão criada por `self.expr(...)`: a marca já sai sozinha; um
//!   `ExprK` novo só precisa de uma linha em `TipoSintaxe::de_expressao`;
//! - instrução que passa por `declaracao`: idem, em `TipoSintaxe::de_instrucao`;
//! - qualquer outra regra: `let m = self.abrir();` antes do primeiro token e
//!   `self.fechar(m, TipoSintaxe::NovoTipo);` depois do último, ou
//!   `self.marcar(TipoSintaxe::NovoTipo, span)` quando a regra já tem o trecho
//!   exato. O tipo novo entra em `cst/tipo.rs`.
//!
//! Marcas repetidas, vazias ou que cruzam outras são descartadas ao montar a
//! árvore; um `fechar` esquecido num caminho de erro só deixa de criar o nó.

use super::Parser;
use crate::ast::{ExprK, Instr, InstrK};
use crate::cst::construtor::MarcaNo;
use crate::cst::TipoSintaxe;
use crate::token::Tk;
use gandr_diagnosticos::Span;

/// Onde uma regra começou (devolvido por `abrir`).
#[derive(Debug, Clone, Copy)]
pub(super) struct Marcador {
    inicio: u32,
}

impl Parser<'_> {
    /// Marca um nó com um trecho já conhecido.
    pub(super) fn marcar(&mut self, tipo: TipoSintaxe, span: Span) {
        let base = self.base;
        if let Some(v) = self.marcas.as_mut() {
            v.push(MarcaNo {
                tipo,
                inicio: span.inicio.saturating_sub(base),
                fim: span.fim.saturating_sub(base),
            });
        }
    }

    /// Marca o nó de uma expressão recém-criada.
    pub(super) fn marcar_expr(&mut self, tipo: &ExprK, span: Span) {
        if self.marcas.is_some() {
            if let Some(t) = TipoSintaxe::de_expressao(tipo) {
                self.marcar(t, span);
            }
        }
    }

    /// Começo de uma regra: o próximo token significativo.
    pub(super) fn abrir(&self) -> Marcador {
        if self.marcas.is_none() {
            return Marcador { inicio: 0 };
        }
        let mut i = self.pos.min(self.tokens.len() - 1);
        while i + 1 < self.tokens.len() && self.tokens[i].tk == Tk::NovaLinha {
            i += 1;
        }
        Marcador {
            inicio: self.tokens[i].span.inicio.saturating_sub(self.base),
        }
    }

    /// Fim de uma regra: vai até o último token significativo já consumido.
    pub(super) fn fechar(&mut self, m: Marcador, tipo: TipoSintaxe) {
        if self.marcas.is_none() {
            return;
        }
        let mut i = self.pos.min(self.tokens.len());
        let fim = loop {
            if i == 0 {
                break m.inicio;
            }
            i -= 1;
            if !matches!(self.tokens[i].tk, Tk::NovaLinha | Tk::Fim) {
                break self.tokens[i].span.fim.saturating_sub(self.base);
            }
        };
        if let Some(v) = self.marcas.as_mut() {
            v.push(MarcaNo {
                tipo,
                inicio: m.inicio,
                fim,
            });
        }
    }

    /// Fecha o nó de uma instrução (e o da declaração dentro de um `exportar`).
    pub(super) fn fechar_instrucao(&mut self, m: Marcador, i: &Instr) {
        if self.marcas.is_none() {
            return;
        }
        if let InstrK::Exportar(dentro) = &i.tipo {
            if let Some(t) = TipoSintaxe::de_instrucao(&dentro.tipo) {
                self.marcar(t, dentro.span);
            }
        }
        if let Some(t) = TipoSintaxe::de_instrucao(&i.tipo) {
            self.fechar(m, t);
        }
    }
}
