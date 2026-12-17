//! Valores menos comuns, guardados atrás de um único ponteiro para não
//! aumentar o tamanho de `Valor`: intervalos com passo, inteiros grandes e
//! decimais.

use crate::valor::Valor;
use crate::{ErroExec, Resultado};
use std::rc::Rc;

/// O valor de `Valor::Extra`.
#[derive(Debug, Clone)]
pub enum Extra {
    /// `inicio..fim passo k` (ou `..=`), com passo diferente de 1.
    Passo(Passo),
    /// `inteiroGrande`: inteiro de precisão ilimitada.
    Grande(crate::grande::Grande),
    /// `decimal`: decimal exato de até 28 dígitos.
    Decimal(crate::grande::Decimal),
}

/// Intervalo com passo: `1..10 passo 2` dá 1, 3, 5, 7, 9; `10..1 passo -3` dá 10, 7, 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passo {
    pub inicio: i64,
    pub fim: i64,
    pub inclusivo: bool,
    /// Nunca zero.
    pub passo: i64,
}

impl Passo {
    /// Quantidade de números do intervalo.
    pub fn tamanho(&self) -> i64 {
        let (a, b, k) = (self.inicio as i128, self.fim as i128, self.passo as i128);
        // distância até o último número que ainda entra
        let dist = if k > 0 {
            if self.inclusivo {
                b - a
            } else {
                b - a - 1
            }
        } else if self.inclusivo {
            a - b
        } else {
            a - b - 1
        };
        if dist < 0 {
            return 0;
        }
        let n = dist / k.abs() + 1;
        n.min(i64::MAX as i128) as i64
    }

    /// O `i`-ésimo número (sem conferir se ainda está dentro).
    pub fn n_esimo(&self, i: i64) -> i64 {
        (self.inicio as i128 + i as i128 * self.passo as i128) as i64
    }

    pub fn contem(&self, n: i64) -> bool {
        let dentro = if self.passo > 0 {
            n >= self.inicio
                && if self.inclusivo {
                    n <= self.fim
                } else {
                    n < self.fim
                }
        } else {
            n <= self.inicio
                && if self.inclusivo {
                    n >= self.fim
                } else {
                    n > self.fim
                }
        };
        dentro && (n as i128 - self.inicio as i128) % self.passo as i128 == 0
    }

    pub fn exibir(&self) -> String {
        format!(
            "{}..{}{} passo {}",
            self.inicio,
            if self.inclusivo { "=" } else { "" },
            self.fim,
            self.passo
        )
    }
}

/// Monta `a..b passo k` (ou `..=`); passo 1 vira um intervalo comum.
pub fn novo_passo(a: Valor, b: Valor, inclusivo: bool, k: Valor) -> Resultado<Valor> {
    match (a, b, k) {
        (Valor::Inteiro(_), Valor::Inteiro(_), Valor::Inteiro(0)) => {
            Err(ErroExec::novo("E3006", "passo zero no intervalo")
                .explicando("com passo 0 o intervalo nunca sairia do lugar")
                .sugerindo(
                    "use um passo positivo para subir ou negativo para descer, como 10..1 passo -1",
                ))
        }
        (Valor::Inteiro(a), Valor::Inteiro(b), Valor::Inteiro(1)) => {
            Ok(Valor::intervalo(a, b, inclusivo))
        }
        (Valor::Inteiro(inicio), Valor::Inteiro(fim), Valor::Inteiro(passo)) => {
            Ok(Valor::Extra(Rc::new(Extra::Passo(Passo {
                inicio,
                fim,
                inclusivo,
                passo,
            }))))
        }
        (a, b, k) => Err(ErroExec::new_tipo(format!(
            "intervalos com passo são de inteiros, não de {}, {} e {}",
            a.nome_tipo(),
            b.nome_tipo(),
            k.nome_tipo()
        ))),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn p(inicio: i64, fim: i64, inclusivo: bool, passo: i64) -> Passo {
        Passo {
            inicio,
            fim,
            inclusivo,
            passo,
        }
    }

    #[test]
    fn tamanhos() {
        assert_eq!(p(1, 10, false, 2).tamanho(), 5);
        assert_eq!(p(1, 9, true, 2).tamanho(), 5);
        assert_eq!(p(1, 9, false, 2).tamanho(), 4);
        assert_eq!(p(10, 1, false, -1).tamanho(), 9);
        assert_eq!(p(10, 1, true, -3).tamanho(), 4);
        assert_eq!(p(1, 10, false, -1).tamanho(), 0);
        assert_eq!(p(5, 5, false, 1).tamanho(), 0);
        assert_eq!(p(5, 5, true, -1).tamanho(), 1);
        assert_eq!(p(i64::MIN, i64::MAX, true, i64::MAX).tamanho(), 3);
    }

    #[test]
    fn pertence() {
        assert!(p(1, 10, false, 3).contem(7));
        assert!(!p(1, 10, false, 3).contem(10));
        assert!(!p(1, 10, false, 3).contem(8));
        assert!(p(10, 1, true, -3).contem(1));
        assert!(!p(10, 1, false, -3).contem(1));
    }
}
