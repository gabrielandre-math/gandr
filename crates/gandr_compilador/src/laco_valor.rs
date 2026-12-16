//! Laço usado como valor: `var x = para cada v em vs { se v > 10 { sustar v } } senão { -1 }`.
//! O valor fica numa posição local escondida. Um `sustar` que mira o laço
//! guarda ali o seu valor (ou nulo) e pula direto para o fim da expressão,
//! sem passar pelo `senão`; a saída normal do laço avalia o `senão`.

use super::*;

/// Laço usado como valor que ainda está sendo compilado.
pub(crate) struct LacoValor {
    /// Posição do laço em `EstadoFuncao::lacos`.
    indice: usize,
    slot: u16,
    pulos: Vec<usize>,
}

impl Compilador<'_> {
    pub(crate) fn laco_valor(&mut self, laco: &Instr, senao: Option<&Expr>, span: Span) {
        let slot = self.novo_slot("(laço)");
        let indice = self.f().lacos.len();
        self.f().lacos_valor.push(LacoValor {
            indice,
            slot,
            pulos: Vec::new(),
        });
        self.instrucao(laco);
        match senao {
            Some(e) => self.expr(e),
            None => {
                self.emitir(Op::Nulo, span);
            }
        }
        let fim = self.emitir(Op::Pulo(0), span);
        let lv = self.f().lacos_valor.pop().expect("laço usado como valor");
        for p in lv.pulos {
            self.remendar(p);
        }
        self.emitir(Op::CarregaLocal(lv.slot), span);
        let depois = self.aqui();
        self.f().proto.remendar(fim, depois);
    }

    /// Índice do laço que um `sustar` (com rótulo ou sem) mira.
    fn laco_alvo(&mut self, rotulo: Option<&Rotulo>) -> Option<usize> {
        let f = self.f();
        match rotulo {
            Some(r) => f
                .lacos
                .iter()
                .rposition(|l| l.rotulo.as_deref() == Some(r.nome.as_str())),
            None => f.lacos.len().checked_sub(1),
        }
    }

    fn laco_valor_de(&mut self, indice: usize) -> Option<usize> {
        self.f()
            .lacos_valor
            .iter()
            .rposition(|lv| lv.indice == indice)
    }

    /// `sustar valor`: guarda o valor do laço e sai da expressão.
    pub(crate) fn sustar_valor(&mut self, valor: &Expr, rotulo: Option<&Rotulo>, span: Span) {
        let Some(il) = self.laco_alvo(rotulo) else {
            return;
        };
        let Some(iv) = self.laco_valor_de(il) else {
            return;
        };
        self.expr(valor);
        self.sair_com_valor(il, iv, span);
    }

    /// `sustar` sem valor num laço usado como valor: o valor é nulo e o
    /// `senão` não roda. Devolve falso quando o laço não é usado como valor.
    pub(crate) fn sustar_laco_valor(&mut self, rotulo: Option<&Rotulo>, span: Span) -> bool {
        let Some(il) = self.laco_alvo(rotulo) else {
            return false;
        };
        let Some(iv) = self.laco_valor_de(il) else {
            return false;
        };
        self.emitir(Op::Nulo, span);
        self.sair_com_valor(il, iv, span);
        true
    }

    /// O valor está no topo da pilha.
    fn sair_com_valor(&mut self, il: usize, iv: usize, span: Span) {
        let slot = self.f().lacos_valor[iv].slot;
        self.emitir(Op::GuardaLocal(slot), span);
        let ate = self.f().lacos[il].protecoes;
        self.desfazer_protecoes(ate, span);
        let p = self.emitir(Op::Pulo(0), span);
        self.f().lacos_valor[iv].pulos.push(p);
    }
}

impl Compilador<'_> {
    /// Depois da chamada de `(paralelo)`: o topo é nulo, ou `[valor]` quando
    /// um `sustar` encerrou o laço. No laço usado como valor, `[valor]` vira o
    /// valor do laço e pula o `senão`; senão o resultado é descartado.
    pub(crate) fn resultado_paralelo(&mut self, span: Span) {
        let indice = self.f().lacos.len();
        let Some(iv) = self.laco_valor_de(indice) else {
            self.emitir(Op::Pop, span);
            return;
        };
        let achou = self.emitir(Op::PuloSeNaoNulo(0), span);
        let segue = self.emitir(Op::Pulo(0), span);
        self.remendar(achou);
        self.constante(Constante::Inteiro(0), span);
        self.emitir(Op::Indice, span);
        let slot = self.f().lacos_valor[iv].slot;
        self.emitir(Op::GuardaLocal(slot), span);
        let p = self.emitir(Op::Pulo(0), span);
        self.f().lacos_valor[iv].pulos.push(p);
        self.remendar(segue);
    }
}
