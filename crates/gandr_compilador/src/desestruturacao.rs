//! Desestruturação de vetor (`var [a, b, ...resto] = v`) e de registro ou
//! objeto (`var {nome, idade} = pessoa`). O valor chega no topo da pilha.

use super::*;

impl Compilador<'_> {
    pub(crate) fn desestruturar_vetor(
        &mut self,
        itens: &[Alvo],
        resto: Option<&Decl>,
        span: Span,
        nova_celula: bool,
    ) {
        self.emitir(Op::Desestruturar(itens.len() as u32, resto.is_some()), span);
        // o primeiro elemento fica no topo, e o resto embaixo de todos
        for a in itens {
            self.declarar_alvo(a, nova_celula);
        }
        if let Some(r) = resto {
            self.declarar(r, nova_celula);
        }
    }

    pub(crate) fn desestruturar_registro(
        &mut self,
        campos: &[CampoAlvo],
        span: Span,
        nova_celula: bool,
    ) {
        let r = self.novo_slot("(registro)");
        self.emitir(Op::GuardaLocal(r), span);
        for c in campos {
            self.emitir(Op::CarregaLocal(r), c.span);
            self.obtem_nome(&c.campo, c.span);
            self.declarar_alvo(&c.alvo, nova_celula);
        }
    }
}
