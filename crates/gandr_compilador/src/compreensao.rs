//! Compreensões: `[e para cada x em v se c]` vira laços dentro da própria
//! expressão, que acrescentam cada valor a uma coleção guardada numa posição
//! local escondida.

use super::*;
use gandr_semantica::Receptor;

impl Compilador<'_> {
    pub(crate) fn compreensao(&mut self, c: &Compreensao, span: Span) {
        let r = self.novo_slot("(compreensão)");
        let nova = match c.colecao {
            TipoColecao::Vetor => Op::NovoVetor(0),
            TipoColecao::Dicionario => Op::NovoDicionario(0),
            TipoColecao::Conjunto => Op::NovoConjunto(0),
        };
        self.emitir(nova, span);
        self.emitir(Op::GuardaLocal(r), span);
        // as variáveis dos `para` só existem dentro da compreensão
        let marca = self.f().abertos.len();
        self.clausulas(c, 0, r, span);
        self.morrer_desde(marca);
        self.emitir(Op::CarregaLocal(r), span);
    }

    fn clausulas(&mut self, c: &Compreensao, i: usize, r: u16, span: Span) {
        match c.clausulas.get(i) {
            None => self.acrescentar(c, r),
            Some(Clausula::Se(cond)) => {
                self.expr(cond);
                let p = self.emitir(Op::PuloSeFalso(0), cond.span);
                self.clausulas(c, i + 1, r, span);
                self.remendar(p);
            }
            Some(Clausula::Para { alvo, iteravel }) => {
                let it = self.novo_slot("(iterador)");
                self.expr(iteravel);
                if self.a.para_chaves.contains(&iteravel.id) {
                    let m = gandr_semantica::metodo_por_nome(Receptor::Dicionario, "chaves")
                        .expect("dicionario.chaves") as u32;
                    self.emitir(Op::ChamaMetodo(m, 0), iteravel.span);
                }
                self.emitir(Op::IterInicio(it), iteravel.span);
                let laco = self.aqui();
                let pfim = self.emitir(Op::IterProximo(it, 0), iteravel.span);
                self.declarar_alvo(alvo, true);
                self.clausulas(c, i + 1, r, span);
                self.emitir(Op::Pulo(laco as u32), span);
                self.remendar(pfim);
            }
        }
    }

    /// Põe o valor da vez na coleção.
    fn acrescentar(&mut self, c: &Compreensao, r: u16) {
        let s = c.elemento.span;
        self.emitir(Op::CarregaLocal(r), s);
        self.expr(&c.elemento);
        match (c.colecao, &c.valor) {
            (TipoColecao::Dicionario, Some(v)) => {
                self.expr(v);
                self.emitir(Op::GuardaIndice, s);
            }
            (colecao, _) => {
                let receptor = if colecao == TipoColecao::Conjunto {
                    Receptor::Conjunto
                } else {
                    Receptor::Vetor
                };
                let m = gandr_semantica::metodo_por_nome(receptor, "adicionar").expect("adicionar")
                    as u32;
                self.emitir(Op::ChamaMetodo(m, 1), s);
                self.emitir(Op::Pop, s);
            }
        }
    }
}
