//! Os elementos de um vetor do Gandr.
//!
//! Um `Vec` com uma folga no começo: tirar o primeiro elemento só anda o
//! começo uma casa, sem copiar os outros. As casas da folga guardam
//! `Valor::Nulo`, que não solta nada. Quando a folga passa da metade do
//! espaço, os elementos voltam para o começo numa cópia só, então tirar do
//! começo custa O(1) amortizado. Para o resto da máquina a lista se comporta
//! como uma fatia (`Deref<Target = [Valor]>`) com os métodos de `Vec` que a
//! biblioteca usa.

use std::ops::{Deref, DerefMut, RangeBounds};

use crate::valor::Valor;

/// Folga mínima antes de compactar: abaixo disso a cópia não compensa.
const FOLGA_MINIMA: usize = 16;

#[derive(Default)]
pub struct Lista {
    buf: Vec<Valor>,
    /// Quantas casas do começo de `buf` são folga (todas `Valor::Nulo`).
    ini: usize,
}

impl Lista {
    /// Onde ficam `buf` e `ini` dentro da lista, para o código nativo ler e
    /// escrever elementos sem passar pela máquina.
    pub const DISPOSICAO: (usize, usize) = (
        std::mem::offset_of!(Lista, buf),
        std::mem::offset_of!(Lista, ini),
    );

    pub const fn new() -> Lista {
        Lista {
            buf: Vec::new(),
            ini: 0,
        }
    }

    pub fn with_capacity(n: usize) -> Lista {
        Lista {
            buf: Vec::with_capacity(n),
            ini: 0,
        }
    }

    /// Junta os elementos no começo do espaço, sem folga.
    pub fn compactar(&mut self) {
        if self.ini > 0 {
            self.buf.drain(..self.ini);
            self.ini = 0;
        }
    }

    /// Os elementos num `Vec`, sem copiar quando não há folga.
    pub fn into_vec(mut self) -> Vec<Valor> {
        self.compactar();
        std::mem::take(&mut self.buf)
    }

    /// O `Vec` por baixo, já sem folga, para as operações que precisam dele.
    pub fn como_vec(&mut self) -> &mut Vec<Valor> {
        self.compactar();
        &mut self.buf
    }

    pub fn capacity(&self) -> usize {
        self.buf.capacity() - self.ini
    }

    pub fn reserve(&mut self, n: usize) {
        self.buf.reserve(n);
    }

    pub fn shrink_to_fit(&mut self) {
        self.compactar();
        self.buf.shrink_to_fit();
    }

    /// Garante lugar para mais `n` elementos. Devolve falso, sem mudar nada,
    /// quando o vetor já é grande e o pedaço que falta não cabe na memória;
    /// antes de desistir, tenta crescer menos que o dobro.
    #[inline]
    pub fn abrir_espaco(&mut self, n: usize) -> bool {
        self.buf.capacity() - self.buf.len() >= n || self.crescer(n)
    }

    #[cold]
    fn crescer(&mut self, n: usize) -> bool {
        const TAM: usize = std::mem::size_of::<Valor>();
        let cap = self.buf.capacity();
        if (cap.max(n)).saturating_mul(TAM) < crate::vigia::PEDIDO_GRANDE {
            return true; // o `Vec` cresce sozinho
        }
        let minimo = crate::vigia::PEDIDO_GRANDE / TAM;
        [cap, cap / 4, cap / 16, minimo].iter().any(|mais| {
            let mais = (*mais).max(n);
            crate::vigia::ha_espaco(mais.saturating_mul(TAM))
                && self.buf.try_reserve_exact(mais).is_ok()
        })
    }

    pub fn push(&mut self, x: Valor) {
        self.buf.push(x);
    }

    pub fn pop(&mut self) -> Option<Valor> {
        if self.ini == self.buf.len() {
            return None;
        }
        let x = self.buf.pop();
        if self.ini == self.buf.len() {
            self.buf.clear();
            self.ini = 0;
        }
        x
    }

    /// Tira e devolve o elemento `i`, como `Vec::remove` (pânico fora dos
    /// limites). O primeiro sai sem mexer nos outros.
    pub fn remove(&mut self, i: usize) -> Valor {
        let n = self.len();
        assert!(i < n, "remoção na posição {i} de uma lista com {n}");
        if i > 0 {
            return self.buf.remove(self.ini + i);
        }
        let x = std::mem::replace(&mut self.buf[self.ini], Valor::Nulo);
        self.ini += 1;
        if self.ini == self.buf.len() {
            self.buf.clear();
            self.ini = 0;
        } else if self.ini >= FOLGA_MINIMA && self.ini * 2 >= self.buf.len() {
            self.compactar();
        }
        x
    }

    /// Põe `x` na posição `i`, como `Vec::insert`. No começo usa a folga.
    pub fn insert(&mut self, i: usize, x: Valor) {
        let n = self.len();
        assert!(i <= n, "inserção na posição {i} de uma lista com {n}");
        if i == 0 && self.ini > 0 {
            self.ini -= 1;
            self.buf[self.ini] = x;
        } else {
            self.buf.insert(self.ini + i, x);
        }
    }

    pub fn swap_remove(&mut self, i: usize) -> Valor {
        let n = self.len();
        assert!(i < n, "remoção na posição {i} de uma lista com {n}");
        self.buf.swap_remove(self.ini + i)
    }

    pub fn clear(&mut self) {
        self.buf.clear();
        self.ini = 0;
    }

    pub fn truncate(&mut self, n: usize) {
        if n == 0 {
            self.clear();
        } else {
            self.buf.truncate(self.ini + n);
        }
    }

    pub fn resize(&mut self, n: usize, x: Valor) {
        self.buf.resize(self.ini + n, x);
    }

    pub fn extend_from_slice(&mut self, xs: &[Valor]) {
        self.buf.extend_from_slice(xs);
    }

    pub fn append(&mut self, outra: &mut Vec<Valor>) {
        self.buf.append(outra);
    }

    pub fn retain(&mut self, f: impl FnMut(&Valor) -> bool) {
        self.como_vec().retain(f);
    }

    pub fn retain_mut(&mut self, f: impl FnMut(&mut Valor) -> bool) {
        self.como_vec().retain_mut(f);
    }

    pub fn dedup_by(&mut self, f: impl FnMut(&mut Valor, &mut Valor) -> bool) {
        self.como_vec().dedup_by(f);
    }

    pub fn drain<R: RangeBounds<usize>>(&mut self, r: R) -> std::vec::Drain<'_, Valor> {
        self.como_vec().drain(r)
    }

    pub fn split_off(&mut self, i: usize) -> Lista {
        Lista::from(self.como_vec().split_off(i))
    }

    pub fn splice<R, I>(&mut self, r: R, xs: I) -> std::vec::Splice<'_, I::IntoIter>
    where
        R: RangeBounds<usize>,
        I: IntoIterator<Item = Valor>,
    {
        self.como_vec().splice(r, xs)
    }

    pub fn as_slice(&self) -> &[Valor] {
        self
    }

    pub fn as_mut_slice(&mut self) -> &mut [Valor] {
        self
    }

    pub fn to_vec(&self) -> Vec<Valor> {
        self.as_slice().to_vec()
    }
}

impl Deref for Lista {
    type Target = [Valor];
    #[inline]
    fn deref(&self) -> &[Valor] {
        &self.buf[self.ini..]
    }
}

impl DerefMut for Lista {
    #[inline]
    fn deref_mut(&mut self) -> &mut [Valor] {
        &mut self.buf[self.ini..]
    }
}

impl Clone for Lista {
    fn clone(&self) -> Lista {
        Lista::from(self.to_vec())
    }
}

impl std::fmt::Debug for Lista {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.as_slice().fmt(f)
    }
}

impl From<Vec<Valor>> for Lista {
    fn from(buf: Vec<Valor>) -> Lista {
        Lista { buf, ini: 0 }
    }
}

impl From<&[Valor]> for Lista {
    fn from(xs: &[Valor]) -> Lista {
        Lista::from(xs.to_vec())
    }
}

impl From<Lista> for Vec<Valor> {
    fn from(l: Lista) -> Vec<Valor> {
        l.into_vec()
    }
}

impl FromIterator<Valor> for Lista {
    fn from_iter<I: IntoIterator<Item = Valor>>(it: I) -> Lista {
        Lista::from(it.into_iter().collect::<Vec<_>>())
    }
}

impl Extend<Valor> for Lista {
    fn extend<I: IntoIterator<Item = Valor>>(&mut self, it: I) {
        self.buf.extend(it);
    }
}

impl<'a> Extend<&'a Valor> for Lista {
    fn extend<I: IntoIterator<Item = &'a Valor>>(&mut self, it: I) {
        self.buf.extend(it.into_iter().cloned());
    }
}

impl IntoIterator for Lista {
    type Item = Valor;
    type IntoIter = std::vec::IntoIter<Valor>;
    fn into_iter(self) -> Self::IntoIter {
        self.into_vec().into_iter()
    }
}

impl<'a> IntoIterator for &'a Lista {
    type Item = &'a Valor;
    type IntoIter = std::slice::Iter<'a, Valor>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a> IntoIterator for &'a mut Lista {
    type Item = &'a mut Valor;
    type IntoIter = std::slice::IterMut<'a, Valor>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ints(l: &Lista) -> Vec<i64> {
        l.iter()
            .map(|v| match v {
                Valor::Inteiro(n) => *n,
                _ => panic!("não é inteiro"),
            })
            .collect()
    }

    #[test]
    fn tirar_do_comeco_nao_copia_e_compacta_na_metade() {
        let mut l: Lista = (0..100).map(Valor::Inteiro).collect();
        for k in 0..60 {
            assert!(matches!(l.remove(0), Valor::Inteiro(n) if n == k));
            assert_eq!(l.len(), 99 - k as usize);
        }
        // A folga passou da metade em algum momento e foi compactada.
        assert!(l.ini < 50);
        assert_eq!(ints(&l), (60..100).collect::<Vec<_>>());
    }

    #[test]
    fn inserir_no_comeco_usa_a_folga() {
        let mut l: Lista = (0..40).map(Valor::Inteiro).collect();
        l.remove(0);
        l.remove(0);
        l.insert(0, Valor::Inteiro(-1));
        assert_eq!(l.ini, 1);
        assert_eq!(ints(&l)[..3], [-1, 2, 3]);
        l.insert(5, Valor::Inteiro(99));
        assert_eq!(ints(&l)[5], 99);
    }

    #[test]
    fn esvaziar_zera_a_folga() {
        let mut l: Lista = (0..3).map(Valor::Inteiro).collect();
        l.remove(0);
        l.pop();
        l.pop();
        assert!(l.is_empty());
        assert_eq!(l.ini, 0);
        assert!(l.pop().is_none());
        l.push(Valor::Inteiro(7));
        assert_eq!(ints(&l), [7]);
    }

    #[test]
    fn os_metodos_de_vec_contam_so_os_elementos() {
        let mut l: Lista = (0..30).map(Valor::Inteiro).collect();
        for _ in 0..5 {
            l.remove(0);
        }
        l.truncate(10);
        assert_eq!(ints(&l), (5..15).collect::<Vec<_>>());
        l.retain(|v| matches!(v, Valor::Inteiro(n) if n % 2 == 0));
        assert_eq!(ints(&l), [6, 8, 10, 12, 14]);
        let resto = l.split_off(2);
        assert_eq!(ints(&resto), [10, 12, 14]);
        assert_eq!(l.clone().into_vec().len(), 2);
    }
}
