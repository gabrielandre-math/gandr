//! Dispersão rápida para as tabelas internas da máquina (índice dos
//! dicionários e conjuntos, memória das funções `@memo`, campos por nome).
//!
//! A ordem que o programa vê nunca vem destas tabelas: o dicionário guarda as
//! entradas num vetor, na ordem de inserção, e a tabela só aponta a posição.
//! Por isso a troca da SipHash por uma dispersão de multiplicar e somar não
//! muda nenhuma saída, só o tempo de achar a chave.

use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};

/// Constante ímpar de multiplicação (a mesma família da FxHash).
const K: u64 = 0xf135_7aea_2e62_a9c5;

/// Cria os [`HashRapido`] das tabelas.
#[derive(Default, Clone, Copy, Debug)]
pub struct Rapida;

impl BuildHasher for Rapida {
    type Hasher = HashRapido;

    #[inline]
    fn build_hasher(&self) -> HashRapido {
        HashRapido(0)
    }
}

/// Estado da dispersão: soma cada palavra e multiplica por [`K`].
#[derive(Default)]
pub struct HashRapido(u64);

impl HashRapido {
    #[inline]
    fn somar(&mut self, x: u64) {
        self.0 = self.0.wrapping_add(x).wrapping_mul(K);
    }
}

impl Hasher for HashRapido {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut pedacos = bytes.chunks_exact(8);
        for p in &mut pedacos {
            self.somar(u64::from_le_bytes(p.try_into().expect("8 bytes")));
        }
        let resto = pedacos.remainder();
        if !resto.is_empty() {
            let mut b = [0u8; 8];
            b[..resto.len()].copy_from_slice(resto);
            self.somar(u64::from_le_bytes(b) ^ ((resto.len() as u64) << 59));
        }
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.somar(n as u64);
    }

    #[inline]
    fn write_u16(&mut self, n: u16) {
        self.somar(n as u64);
    }

    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.somar(n as u64);
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.somar(n);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.somar(n as u64);
    }

    #[inline]
    fn write_i64(&mut self, n: i64) {
        self.somar(n as u64);
    }

    #[inline]
    fn finish(&self) -> u64 {
        // A tabela usa os bits de cima para o controle e os de baixo para a
        // posição: a rotação traz os bits bem misturados para baixo.
        self.0.rotate_left(26)
    }
}

/// `HashMap` com a dispersão rápida.
pub type MapaRapido<K, V> = HashMap<K, V, Rapida>;

#[cfg(test)]
mod testes {
    use super::*;
    use std::hash::Hash;

    fn disp<T: Hash>(x: T) -> u64 {
        Rapida.hash_one(x)
    }

    #[test]
    fn textos_parecidos_dispersam_diferente() {
        assert_ne!(disp("sol"), disp("sal"));
        assert_ne!(disp("abcdefgh"), disp("abcdefghi"));
        assert_ne!(disp(""), disp("\0"));
    }

    #[test]
    fn inteiros_seguidos_espalham_nos_bits_de_baixo() {
        let mut baldes = [0u32; 64];
        for i in 0..64_000i64 {
            baldes[(disp(i) & 63) as usize] += 1;
        }
        assert!(
            baldes.iter().all(|&n| (700..1300).contains(&n)),
            "{baldes:?}"
        );
    }

    #[test]
    fn mapa_acha_o_que_guardou() {
        let mut m: MapaRapido<String, usize> = MapaRapido::default();
        for i in 0..1000 {
            m.insert(format!("k{i}"), i);
        }
        assert!((0..1000).all(|i| m[&format!("k{i}")] == i));
    }
}
