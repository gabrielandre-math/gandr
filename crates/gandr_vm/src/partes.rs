//! A conta de uma linha por partes: o valor de cada pedaço de uma expressão,
//! na ordem em que a máquina calculou.
//!
//! Ligada só na reexecução do passo a passo ([`Vm::partes`]). Com ela, a
//! máquina anota o valor que cada instrução deixou no topo da pilha e o trecho
//! do código que a gerou. São os valores de verdade: uma chamada de função, um
//! `leia` ou um sorteio aparece com o que devolveu naquela execução, e o lado
//! direito de um `e` que não precisou ser calculado não aparece.

use crate::Valor;
use gandr_bytecode::{Op, Proto};
use gandr_diagnosticos::Span;
use std::cell::{Cell, RefCell};

/// Texto maior que isto aparece cortado.
const MAIOR_VALOR: usize = 60;

/// O que a máquina anotou da linha escolhida.
#[derive(Debug, Default)]
pub struct Partes {
    /// Fundo da pilha de chamadas da linha; 0 enquanto não está anotando.
    quadro: Cell<usize>,
    /// Posição da última instrução da linha, no quadro dela.
    ultima: Cell<usize>,
    valores: RefCell<Vec<(Span, String)>>,
}

impl Partes {
    /// Começa a anotar a instrução do programa que vai rodar no quadro `quadro`.
    pub fn comecar(&self, quadro: usize) {
        self.quadro.set(quadro);
        self.ultima.set(usize::MAX);
        self.valores.borrow_mut().clear();
    }

    /// Os valores anotados, na ordem em que ficaram prontos. O mesmo trecho
    /// pode aparecer mais de uma vez (o último é o valor final dele).
    pub fn valores(&self) -> Vec<(Span, String)> {
        self.valores.borrow().clone()
    }

    /// A linha escolhida começa na instrução `ip` (o observador só escolhe).
    pub(crate) fn primeira(&self, quadro: usize, ip: usize) {
        if self.quadro.get() == quadro && self.ultima.get() == usize::MAX {
            self.ultima.set(ip);
        }
    }

    /// A instrução `ip` do quadro `quadro` vai começar. Se a anterior do mesmo
    /// quadro acabou de deixar um valor em `topo`, anota.
    pub(crate) fn anotar(
        &self,
        quadro: usize,
        ip: usize,
        proto: &Proto,
        topo: Option<&Valor>,
        nativas: &[&str],
    ) {
        if self.quadro.get() != quadro {
            return;
        }
        let anterior = self.ultima.replace(ip);
        if anterior.wrapping_add(1) != ip || !deixa_valor(&proto.codigo[anterior]) {
            return;
        }
        let Some(v) = topo else { return };
        let mut t = v.exibir_literal(nativas);
        if t.chars().count() > MAIOR_VALOR {
            t = t.chars().take(MAIOR_VALOR - 3).collect::<String>() + "...";
        }
        self.valores.borrow_mut().push((proto.spans[anterior], t));
    }
}

/// A instrução deixa no topo da pilha o valor do trecho dela?
fn deixa_valor(op: &Op) -> bool {
    use Op::*;
    matches!(
        op,
        Const(_)
            | Nulo
            | Verdadeiro
            | Falso
            | CarregaLocal(_)
            | CarregaGlobal(_)
            | CarregaCelula(_)
            | CarregaCaptura(_)
            | Soma
            | Sub
            | Mul
            | Div
            | DivInt
            | Resto
            | Pot
            | BitE
            | BitOu
            | BitXou
            | DeslEsq
            | DeslDir
            | Neg
            | Nao
            | BitNao
            | Igual
            | Diferente
            | Menor
            | MenorIgual
            | Maior
            | MaiorIgual
            | Em
            | Contem
            | NovoVetor(_)
            | NovoDicionario(_)
            | NovaTupla(_)
            | NovoConjunto(_)
            | Indice
            | Fatia
            | CampoTupla(_)
            | CampoObjeto(_)
            | ObtemNome(_)
            | Chama(_)
            | ChamaMetodo(..)
            | ChamaMetodoNome(..)
            | ChamaSuper(..)
            | ChamaConstrutor(..)
            | Interpolar(_)
            | Formatar(_)
            | ParaReal
            | Desembrulhar
            | TipoDe
            | EhTipo(_)
    )
}
