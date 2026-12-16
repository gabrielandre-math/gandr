//! Caminhos rápidos da máquina virtual.
//!
//! Funções pequenas, sempre expandidas no laço de execução, para os casos
//! mais comuns (inteiros, reais, lógicos). Cada uma devolve `None` quando o
//! caso não é o simples, e a máquina segue pelo caminho geral, que dá o
//! mesmo resultado (inclusive as mesmas mensagens de erro).

use crate::valor::Valor;
use gandr_bytecode::rapido::Bin;
use gandr_bytecode::Op;

/// Cópia de um valor: os simples saem sem passar pelo `clone` geral.
#[inline(always)]
pub(crate) fn copia(v: &Valor) -> Valor {
    match v {
        Valor::Inteiro(n) => Valor::Inteiro(*n),
        Valor::Real(r) => Valor::Real(*r),
        Valor::Logico(b) => Valor::Logico(*b),
        Valor::Nulo => Valor::Nulo,
        _ => v.clone(),
    }
}

/// O valor não segura nada no montão (soltá-lo não faz nada).
#[inline(always)]
pub(crate) fn simples(v: &Valor) -> bool {
    matches!(
        v,
        Valor::Nulo
            | Valor::Ausente
            | Valor::Logico(_)
            | Valor::Inteiro(_)
            | Valor::Real(_)
            | Valor::Caractere(_)
            | Valor::Nativa(_)
            | Valor::Intervalo(..)
    )
}

/// Solta um valor que saiu da pilha ou de uma variável: os simples somem
/// sem passar pelo destrutor geral; os outros vão para
/// [`crate::memoria::soltar`], como antes.
#[inline(always)]
pub(crate) fn largar(v: Valor) {
    if simples(&v) {
        // nada a liberar: os valores simples não têm destrutor
        std::mem::forget(v);
    } else {
        crate::memoria::soltar(v);
    }
}

/// Descarta um valor temporário (operando já usado): os simples somem sem o
/// destrutor geral; os outros saem pelo destrutor normal, como antes.
#[inline(always)]
pub(crate) fn descartar(v: Valor) {
    if simples(&v) {
        std::mem::forget(v);
    } else {
        drop(v);
    }
}

/// Conta entre inteiros que não falha (sem estouro, sem divisão por zero).
/// `None`: o caminho geral decide (erro ou outro tipo de resultado).
#[inline(always)]
pub(crate) fn conta_inteiros(op: Op, x: i64, y: i64) -> Option<i64> {
    match op {
        Op::Soma => x.checked_add(y),
        Op::Sub => x.checked_sub(y),
        Op::Mul => x.checked_mul(y),
        Op::Resto if y != 0 => Some(x.checked_rem(y).unwrap_or(0)),
        // `/` entre inteiros é a divisão inteira, como em C# e Java
        Op::Div | Op::DivInt if y != 0 => x.checked_div(y),
        Op::BitE => Some(x & y),
        Op::BitOu => Some(x | y),
        Op::BitXou => Some(x ^ y),
        _ => None,
    }
}

/// Conta entre reais (ou real e inteiro) que não falha.
#[inline(always)]
pub(crate) fn conta_reais(op: Op, x: f64, y: f64) -> Option<f64> {
    match op {
        Op::Soma => Some(x + y),
        Op::Sub => Some(x - y),
        Op::Mul => Some(x * y),
        Op::Div if y != 0.0 => Some(x / y),
        _ => None,
    }
}

/// Conta de uma superinstrução entre dois valores, quando é o caso simples
/// (inteiros sem estouro nem divisão por zero, ou reais).
#[inline(always)]
pub(crate) fn conta_bin(o: Bin, a: &Valor, b: &Valor) -> Option<Valor> {
    match (a, b) {
        (Valor::Inteiro(x), Valor::Inteiro(y)) => {
            let (x, y) = (*x, *y);
            match o {
                Bin::Soma => x.checked_add(y),
                Bin::Sub => x.checked_sub(y),
                Bin::Mul => x.checked_mul(y),
                Bin::Resto if y != 0 => Some(x.checked_rem(y).unwrap_or(0)),
                Bin::Div | Bin::DivInt if y != 0 => x.checked_div(y),
                Bin::BitE => Some(x & y),
                Bin::BitOu => Some(x | y),
                Bin::BitXou => Some(x ^ y),
                _ => None,
            }
            .map(Valor::Inteiro)
        }
        _ => {
            let (x, y) = reais(a, b)?;
            match o {
                Bin::Soma => Some(x + y),
                Bin::Sub => Some(x - y),
                Bin::Mul => Some(x * y),
                Bin::Div if y != 0.0 => Some(x / y),
                _ => None,
            }
            .map(Valor::Real)
        }
    }
}

/// Conta de uma superinstrução com uma constante inteira à direita.
#[inline(always)]
pub(crate) fn conta_bin_k(o: Bin, a: &Valor, y: i64) -> Option<Valor> {
    conta_bin(o, a, &Valor::Inteiro(y))
}

/// Os dois números como reais, se ao menos um for real (a conta entre dois
/// inteiros tem o seu próprio caminho).
#[inline(always)]
pub(crate) fn reais(a: &Valor, b: &Valor) -> Option<(f64, f64)> {
    match (a, b) {
        (Valor::Real(x), Valor::Real(y)) => Some((*x, *y)),
        (Valor::Inteiro(x), Valor::Real(y)) => Some((*x as f64, *y)),
        (Valor::Real(x), Valor::Inteiro(y)) => Some((*x, *y as f64)),
        _ => None,
    }
}

/// Comparação de ordem entre inteiros.
#[inline(always)]
pub(crate) fn ordem_inteiros(op: Op, x: i64, y: i64) -> bool {
    match op {
        Op::Menor => x < y,
        Op::MenorIgual => x <= y,
        Op::Maior => x > y,
        _ => x >= y,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contas_que_falhariam_ficam_para_o_caminho_geral() {
        assert_eq!(conta_inteiros(Op::Soma, i64::MAX, 1), None);
        assert_eq!(conta_inteiros(Op::Resto, 5, 0), None);
        assert_eq!(conta_inteiros(Op::DivInt, 5, 0), None);
        assert_eq!(conta_inteiros(Op::DivInt, i64::MIN, -1), None);
        assert_eq!(conta_inteiros(Op::Resto, i64::MIN, -1), Some(0));
        assert_eq!(conta_inteiros(Op::Resto, -7, 3), Some(-1));
        assert_eq!(conta_inteiros(Op::Pot, 2, 3), None);
        assert_eq!(conta_inteiros(Op::Div, 6, 3), Some(2));
        assert_eq!(conta_inteiros(Op::Div, 7, 2), Some(3));
        assert_eq!(conta_inteiros(Op::Div, -7, 2), Some(-3));
        assert_eq!(conta_inteiros(Op::Div, 5, 0), None);
        assert_eq!(conta_reais(Op::Div, 1.0, 0.0), None);
        assert_eq!(conta_reais(Op::Resto, 1.0, 2.0), None);
        assert_eq!(conta_reais(Op::Div, 1.0, 4.0), Some(0.25));
    }

    #[test]
    fn copia_e_simples() {
        assert!(matches!(copia(&Valor::Inteiro(3)), Valor::Inteiro(3)));
        assert!(simples(&Valor::Intervalo(1, 2, true)));
        assert!(!simples(&Valor::texto("a")));
        let t = Valor::texto("oi");
        assert!(matches!(copia(&t), Valor::Texto(ref s) if &**s == "oi"));
    }
}
