//! Instruções que começam com palavras de outras linguagens.

use super::*;

impl Parser<'_> {
    /// A instrução começou com uma palavra de outra linguagem (`while`,
    /// `return`, `quebrar`...) e não pôde ser lida: troca os erros dela por
    /// um só, que diz a palavra do Gandr.
    pub(super) fn palavra_de_outra_linguagem(&mut self, primeiro: usize, ndiags: usize) -> bool {
        let Tk::Nome(n) = &self.tokens[primeiro].tk else {
            return false;
        };
        let Some(e) = crate::estrangeiras::estrangeira(n) else {
            return false;
        };
        let Some(gandr) = e.gandr.filter(|_| e.controle) else {
            return false;
        };
        self.diags.truncate(ndiags);
        self.diags.push(
            Diagnostico::erro("E1024", format!("`{n}` não é palavra do Gandr"))
                .em(self.tokens[primeiro].span, format!("use `{gandr}`"))
                .sugerindo(e.sugestao),
        );
        true
    }
}

impl Parser<'_> {
    /// `substituir var tamanho = ...` ou `substituir função tamanho(...)` no
    /// topo do arquivo: a declaração redefine de propósito uma função da
    /// biblioteca. Devolve o id do nome declarado (dentro de `Some` quando
    /// havia `substituir`).
    pub(super) fn substituir(&mut self, instrucoes: &mut Vec<Instr>) -> Option<Option<Id>> {
        let eh = self.eh_palavra("substituir")
            && matches!(self.olhar_adiante(1), Tk::Var | Tk::Const | Tk::Funcao);
        if !eh {
            return None;
        }
        self.pular();
        let i = self.declaracao();
        let id = match &i.tipo {
            InstrK::Var {
                alvo: Alvo::Nome(d),
                ..
            } => Some(d.id),
            InstrK::Funcao(f) => f.nome.as_ref().map(|d| d.id),
            _ => None,
        };
        instrucoes.push(i);
        Some(id)
    }
}
