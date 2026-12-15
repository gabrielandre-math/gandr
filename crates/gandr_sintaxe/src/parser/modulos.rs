//! Módulos: reexportação (`exportar { a, b como c } de m`), a declaração
//! `módulo nome` e a importação dinâmica `importar("nome")`.

use super::{Parser, R};
use crate::ast::*;
use crate::token::Tk;
use gandr_diagnosticos::{Diagnostico, Span};

impl<'a> Parser<'a> {
    /// `{ a, b como c }`: nomes de um `importar` ou de um `exportar`.
    pub(super) fn nomes_importados(&mut self, o_que: &str) -> R<Vec<(String, Span, Decl)>> {
        let abre = self.avancar().span;
        self.ignora_nl += 1;
        let mut nomes = Vec::new();
        while !self.eh(&Tk::FechaChave) {
            let (n, s) = self.esperar_nome(o_que)?;
            let (apelido, sa) = if self.eh_palavra("como") {
                self.avancar();
                self.esperar_nome("o novo nome")?
            } else {
                (n.clone(), s)
            };
            let id = self.novo_id();
            nomes.push((
                n,
                s,
                Decl {
                    id,
                    nome: apelido,
                    span: sa,
                },
            ));
            if !self.veio(&Tk::Virgula) {
                break;
            }
        }
        self.esperar_fecha(Tk::FechaChave, abre)?;
        self.ignora_nl -= 1;
        Ok(nomes)
    }

    /// `exportar { a, b como c } de m` (reexporta nomes de outro módulo) ou
    /// `exportar { a, b como c }` (exporta nomes já declarados neste arquivo).
    /// A reexportação vira um `Importar` dentro do `Exportar`.
    pub(super) fn reexportar(&mut self, inicio: Span) -> R<Instr> {
        let nomes = self.nomes_importados("o nome a exportar")?;
        let dentro = if self.eh_palavra("de") {
            self.avancar();
            let (modulo, caminho, span_modulo) = self.nome_modulo()?;
            InstrK::Importar(Importacao {
                modulo,
                caminho,
                span_modulo,
                forma: FormaImportacao::Nomes(nomes),
            })
        } else {
            InstrK::Importar(Importacao {
                modulo: String::new(),
                caminho: false,
                span_modulo: inicio,
                forma: FormaImportacao::Nomes(nomes),
            })
        };
        self.fim_instrucao()?;
        let span = self.desde(inicio);
        Ok(Instr {
            tipo: InstrK::Exportar(Box::new(Instr { tipo: dentro, span })),
            span,
        })
    }

    /// `módulo nome`: dá o nome do módulo (precisa ser o nome do arquivo).
    pub(super) fn declaracao_modulo(&mut self) -> R<Instr> {
        let inicio = self.avancar().span;
        let (nome, span) = self.esperar_nome("o nome do módulo")?;
        self.fim_instrucao()?;
        let decl = Decl {
            id: self.novo_id(),
            nome,
            span,
        };
        Ok(Instr {
            tipo: InstrK::Modulo(decl),
            span: self.desde(inicio),
        })
    }

    /// `importar("nome")` como expressão: devolve o módulo carregado.
    pub(super) fn importar_dinamico(&mut self) -> R<Expr> {
        let inicio = self.avancar().span;
        if !self.eh(&Tk::AbreParen) {
            self.diags.push(
                Diagnostico::erro(
                    "E1003",
                    "`importar` só é um valor na forma `importar(\"nome\")`",
                )
                .em(inicio, "aqui era esperado um valor")
                .sugerindo(
                    "para importar no topo do arquivo, escreva `importar nome` numa linha própria",
                ),
            );
            return Err(());
        }
        let abre = self.avancar().span;
        self.ignora_nl += 1;
        let arg = self.expressao()?;
        self.esperar_fecha(Tk::FechaParen, abre)?;
        self.ignora_nl -= 1;
        let span = self.desde(inicio);
        Ok(self.expr(ExprK::ImportarDinamico(Box::new(arg)), span))
    }
}
