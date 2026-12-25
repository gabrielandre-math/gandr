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
    /// As linhas em andamento, uma por quadro, quando a conta é de todos os
    /// passos ([`Partes::passo`]).
    abertas: RefCell<Vec<Aberta>>,
}

/// Uma linha que ainda não terminou, ou que acabou de terminar.
#[derive(Debug, Clone)]
pub struct Aberta {
    /// O passo que começou a linha.
    pub passo: usize,
    /// Fundo da pilha de chamadas da linha.
    pub quadro: usize,
    pub valores: Vec<(Span, String)>,
    ultima: usize,
    /// Só anota valores curtos: a linha começou antes do pedaço pedido.
    simples: bool,
}

impl Partes {
    /// Um passo começa no quadro `quadro`: devolve as linhas que terminaram
    /// com ele, da mais de dentro para a mais de fora, e começa a dele.
    pub fn passo(&self, passo: usize, quadro: usize, simples: bool) -> Vec<Aberta> {
        let mut abertas = self.abertas.borrow_mut();
        let mut prontas = Vec::new();
        while abertas.last().is_some_and(|a| a.quadro >= quadro) {
            prontas.extend(abertas.pop());
        }
        abertas.push(Aberta {
            passo,
            quadro,
            valores: Vec::new(),
            ultima: usize::MAX,
            simples,
        });
        prontas
    }

    /// As linhas que o fim do programa terminou.
    pub fn fim(&self) -> Vec<Aberta> {
        let mut a = std::mem::take(&mut *self.abertas.borrow_mut());
        a.reverse();
        a
    }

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
        if let Some(a) = self.abertas.borrow_mut().last_mut() {
            if a.quadro == quadro && a.ultima == usize::MAX {
                a.ultima = ip;
            }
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
        if let Some(a) = self
            .abertas
            .borrow_mut()
            .iter_mut()
            .rev()
            .find(|a| a.quadro == quadro)
        {
            let anterior = std::mem::replace(&mut a.ultima, ip);
            if anterior.wrapping_add(1) == ip && deixa_valor(&proto.codigo[anterior]) {
                if let Some(v) = topo.filter(|v| !a.simples || simples(v)) {
                    a.valores.push((proto.spans[anterior], mostrar(v, nativas)));
                }
            }
        }
        if self.quadro.get() != quadro {
            return;
        }
        let anterior = self.ultima.replace(ip);
        if anterior.wrapping_add(1) != ip || !deixa_valor(&proto.codigo[anterior]) {
            return;
        }
        let Some(v) = topo else { return };
        self.valores
            .borrow_mut()
            .push((proto.spans[anterior], mostrar(v, nativas)));
    }
}

fn mostrar(v: &Valor, nativas: &[&str]) -> String {
    let t = v.exibir_literal(nativas);
    if t.chars().count() > MAIOR_VALOR {
        return t.chars().take(MAIOR_VALOR - 3).collect::<String>() + "...";
    }
    t
}

/// Um valor que se mostra num instante, qualquer que seja o programa.
fn simples(v: &Valor) -> bool {
    match v {
        Valor::Texto(t) => t.len() <= MAIOR_VALOR,
        Valor::Inteiro(_)
        | Valor::Real(_)
        | Valor::Logico(_)
        | Valor::Caractere(_)
        | Valor::Nulo => true,
        _ => false,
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
            | Closure(_)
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
