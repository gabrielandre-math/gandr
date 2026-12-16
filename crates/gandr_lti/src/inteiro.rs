//! Inteiros naturais grandes, só com o que o RSA precisa: soma, subtração,
//! multiplicação, divisão com resto, potência modular (multiplicação de
//! Montgomery com janela de 4 bits) e inverso modular.
//!
//! Os números ficam em palavras de 64 bits, da menos significativa para a
//! mais, sem zeros sobrando no fim. Nada aqui tenta ser de tempo constante:
//! a ferramenta assina tokens e notas, não guarda segredos de terceiros.

use std::cmp::Ordering;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Natural {
    p: Vec<u64>,
}

impl Natural {
    pub fn zero() -> Natural {
        Natural { p: Vec::new() }
    }

    pub fn de(n: u64) -> Natural {
        let mut x = Natural { p: vec![n] };
        x.normalizar();
        x
    }

    fn normalizar(&mut self) {
        while self.p.last() == Some(&0) {
            self.p.pop();
        }
    }

    pub fn eh_zero(&self) -> bool {
        self.p.is_empty()
    }

    pub fn eh_par(&self) -> bool {
        self.p.first().is_none_or(|x| x & 1 == 0)
    }

    /// Lê bytes em ordem big-endian.
    pub fn de_bytes(b: &[u8]) -> Natural {
        let mut p = Vec::with_capacity(b.len().div_ceil(8));
        for bloco in b.rchunks(8) {
            let mut x = 0u64;
            for &y in bloco {
                x = (x << 8) | y as u64;
            }
            p.push(x);
        }
        let mut n = Natural { p };
        n.normalizar();
        n
    }

    /// Bytes em ordem big-endian, sem zeros à esquerda.
    pub fn bytes(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(self.p.len() * 8);
        for x in self.p.iter().rev() {
            v.extend_from_slice(&x.to_be_bytes());
        }
        let zeros = v.iter().take_while(|b| **b == 0).count();
        v.drain(..zeros);
        v
    }

    /// Bytes em ordem big-endian com exatamente `n` bytes (zeros à esquerda);
    /// `None` se não cabe.
    pub fn bytes_com(&self, n: usize) -> Option<Vec<u8>> {
        let b = self.bytes();
        if b.len() > n {
            return None;
        }
        let mut v = vec![0u8; n - b.len()];
        v.extend_from_slice(&b);
        Some(v)
    }

    /// Quantos bits são necessários para escrever o número.
    pub fn bits(&self) -> usize {
        match self.p.last() {
            None => 0,
            Some(x) => (self.p.len() - 1) * 64 + (64 - x.leading_zeros() as usize),
        }
    }

    pub fn bit(&self, i: usize) -> bool {
        self.p.get(i / 64).is_some_and(|x| x >> (i % 64) & 1 == 1)
    }

    pub fn ligar_bit(&mut self, i: usize) {
        if self.p.len() <= i / 64 {
            self.p.resize(i / 64 + 1, 0);
        }
        self.p[i / 64] |= 1 << (i % 64);
    }

    pub fn somar(&self, o: &Natural) -> Natural {
        let n = self.p.len().max(o.p.len());
        let mut r = Vec::with_capacity(n + 1);
        let mut vai = 0u64;
        for i in 0..n {
            let (s1, c1) = self.p.get(i).copied().unwrap_or(0).overflowing_add(vai);
            let (s2, c2) = s1.overflowing_add(o.p.get(i).copied().unwrap_or(0));
            r.push(s2);
            vai = (c1 as u64) + (c2 as u64);
        }
        if vai > 0 {
            r.push(vai);
        }
        let mut x = Natural { p: r };
        x.normalizar();
        x
    }

    /// `self - o`; precisa de `self >= o`.
    pub fn subtrair(&self, o: &Natural) -> Natural {
        debug_assert!(*self >= *o);
        let mut r = self.p.clone();
        let mut emprestimo = 0u64;
        for (i, x) in r.iter_mut().enumerate() {
            let y = o.p.get(i).copied().unwrap_or(0);
            let (d1, b1) = x.overflowing_sub(y);
            let (d2, b2) = d1.overflowing_sub(emprestimo);
            *x = d2;
            emprestimo = (b1 || b2) as u64;
        }
        let mut x = Natural { p: r };
        x.normalizar();
        x
    }

    pub fn multiplicar(&self, o: &Natural) -> Natural {
        if self.eh_zero() || o.eh_zero() {
            return Natural::zero();
        }
        let mut r = vec![0u64; self.p.len() + o.p.len()];
        for (i, &a) in self.p.iter().enumerate() {
            let mut vai: u128 = 0;
            for (j, &b) in o.p.iter().enumerate() {
                let t = r[i + j] as u128 + (a as u128) * (b as u128) + vai;
                r[i + j] = t as u64;
                vai = t >> 64;
            }
            r[i + o.p.len()] = vai as u64;
        }
        let mut x = Natural { p: r };
        x.normalizar();
        x
    }

    pub fn deslocar_esq(&self, n: usize) -> Natural {
        if self.eh_zero() {
            return Natural::zero();
        }
        let (palavras, bits) = (n / 64, n % 64);
        let mut r = vec![0u64; palavras];
        if bits == 0 {
            r.extend_from_slice(&self.p);
        } else {
            let mut vai = 0u64;
            for &x in &self.p {
                r.push((x << bits) | vai);
                vai = x >> (64 - bits);
            }
            r.push(vai);
        }
        let mut x = Natural { p: r };
        x.normalizar();
        x
    }

    /// Desloca um bit para a direita, no lugar.
    fn metade(&mut self) {
        let mut vai = 0u64;
        for x in self.p.iter_mut().rev() {
            let novo = (*x >> 1) | (vai << 63);
            vai = *x & 1;
            *x = novo;
        }
        self.normalizar();
    }

    /// Quociente e resto (divisão longa bit a bit, alinhando o divisor ao
    /// dividendo). `o` não pode ser zero.
    pub fn dividir(&self, o: &Natural) -> (Natural, Natural) {
        assert!(!o.eh_zero(), "divisão por zero");
        if *self < *o {
            return (Natural::zero(), self.clone());
        }
        let deslocamento = self.bits() - o.bits();
        let mut d = o.deslocar_esq(deslocamento);
        let mut r = self.clone();
        let mut q = Natural::zero();
        for i in (0..=deslocamento).rev() {
            if r >= d {
                r = r.subtrair(&d);
                q.ligar_bit(i);
            }
            d.metade();
        }
        q.normalizar();
        (q, r)
    }

    pub fn resto(&self, o: &Natural) -> Natural {
        self.dividir(o).1
    }

    /// Resto da divisão por um número pequeno.
    pub fn resto_u64(&self, m: u64) -> u64 {
        let mut r: u128 = 0;
        for &x in self.p.iter().rev() {
            r = ((r << 64) | x as u128) % m as u128;
        }
        r as u64
    }

    /// `self^e mod m`. Com `m` ímpar usa Montgomery; com `m` par, a conta
    /// direta (só aparece em testes).
    pub fn potencia_mod(&self, e: &Natural, m: &Natural) -> Natural {
        if m.eh_par() {
            let mut r = Natural::de(1).resto(m);
            let b = self.resto(m);
            for i in (0..e.bits()).rev() {
                r = r.multiplicar(&r).resto(m);
                if e.bit(i) {
                    r = r.multiplicar(&b).resto(m);
                }
            }
            return r;
        }
        Montgomery::novo(m).potencia(self, e)
    }

    /// Inverso de `self` módulo `m` (`None` se não existe).
    pub fn inverso_mod(&self, m: &Natural) -> Option<Natural> {
        // Euclides estendido com coeficientes (sinal, módulo)
        let (mut r0, mut r1) = (m.clone(), self.resto(m));
        let (mut s0, mut s1) = ((false, Natural::zero()), (false, Natural::de(1)));
        while !r1.eh_zero() {
            let (q, r) = r0.dividir(&r1);
            r0 = std::mem::replace(&mut r1, r);
            let qs = (s1.0, q.multiplicar(&s1.1));
            let novo = subtrair_com_sinal(&s0, &qs);
            s0 = std::mem::replace(&mut s1, novo);
        }
        if r0 != Natural::de(1) {
            return None;
        }
        let (negativo, v) = s0;
        let v = v.resto(m);
        Some(if negativo && !v.eh_zero() {
            m.subtrair(&v)
        } else {
            v
        })
    }

    pub fn mdc(&self, o: &Natural) -> Natural {
        let (mut a, mut b) = (self.clone(), o.clone());
        while !b.eh_zero() {
            let r = a.resto(&b);
            a = std::mem::replace(&mut b, r);
        }
        a
    }
}

/// `a - b` com sinais (`true` é negativo).
fn subtrair_com_sinal(a: &(bool, Natural), b: &(bool, Natural)) -> (bool, Natural) {
    match (a.0, b.0) {
        // a - b com os dois do mesmo sinal
        (sa, sb) if sa == sb => {
            if a.1 >= b.1 {
                (sa, a.1.subtrair(&b.1))
            } else {
                (!sa, b.1.subtrair(&a.1))
            }
        }
        // sinais diferentes: os módulos se somam, com o sinal de a
        (sa, _) => (sa, a.1.somar(&b.1)),
    }
}

impl PartialOrd for Natural {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Natural {
    fn cmp(&self, o: &Self) -> Ordering {
        self.p
            .len()
            .cmp(&o.p.len())
            .then_with(|| self.p.iter().rev().cmp(o.p.iter().rev()))
    }
}

/// Contexto da multiplicação de Montgomery para um módulo ímpar.
struct Montgomery {
    m: Vec<u64>,
    /// `-m⁻¹ mod 2⁶⁴`
    m_linha: u64,
    /// `R² mod m`, com `R = 2^(64 k)`
    r2: Natural,
    modulo: Natural,
}

impl Montgomery {
    fn novo(m: &Natural) -> Montgomery {
        let k = m.p.len();
        // inverso de m[0] módulo 2⁶⁴ pelo método de Newton
        let m0 = m.p[0];
        let mut inv: u64 = 1;
        for _ in 0..6 {
            inv = inv.wrapping_mul(2u64.wrapping_sub(m0.wrapping_mul(inv)));
        }
        let r2 = Natural::de(1).deslocar_esq(128 * k).resto(m);
        Montgomery {
            m: m.p.clone(),
            m_linha: inv.wrapping_neg(),
            r2,
            modulo: m.clone(),
        }
    }

    fn palavras(&self, x: &Natural) -> Vec<u64> {
        let mut v = x.p.clone();
        v.resize(self.m.len(), 0);
        v
    }

    /// `a b R⁻¹ mod m` (CIOS), com `a, b < m` em `k` palavras.
    fn mult(&self, a: &[u64], b: &[u64]) -> Vec<u64> {
        let k = self.m.len();
        let mut t = vec![0u64; k + 2];
        for &ai in a.iter().take(k) {
            let mut c: u128 = 0;
            for j in 0..k {
                let s = t[j] as u128 + (ai as u128) * (b[j] as u128) + c;
                t[j] = s as u64;
                c = s >> 64;
            }
            let s = t[k] as u128 + c;
            t[k] = s as u64;
            t[k + 1] = (s >> 64) as u64;
            let mm = t[0].wrapping_mul(self.m_linha);
            let s = t[0] as u128 + (mm as u128) * (self.m[0] as u128);
            let mut c = s >> 64;
            for j in 1..k {
                let s = t[j] as u128 + (mm as u128) * (self.m[j] as u128) + c;
                t[j - 1] = s as u64;
                c = s >> 64;
            }
            let s = t[k] as u128 + c;
            t[k - 1] = s as u64;
            t[k] = t[k + 1] + (s >> 64) as u64;
        }
        // t < 2m: subtrai m uma vez se precisar
        let maior_ou_igual = t[k] != 0 || {
            let mut r = Ordering::Equal;
            for j in (0..k).rev() {
                r = t[j].cmp(&self.m[j]);
                if r != Ordering::Equal {
                    break;
                }
            }
            r != Ordering::Less
        };
        let mut r = t[..k].to_vec();
        if maior_ou_igual {
            let mut emp = 0u64;
            for (rj, mj) in r.iter_mut().zip(&self.m[..k]) {
                let (d1, b1) = rj.overflowing_sub(*mj);
                let (d2, b2) = d1.overflowing_sub(emp);
                *rj = d2;
                emp = (b1 || b2) as u64;
            }
        }
        r
    }

    fn potencia(&self, base: &Natural, e: &Natural) -> Natural {
        let b = base.resto(&self.modulo);
        let b_m = self.mult(&self.palavras(&b), &self.palavras(&self.r2));
        let um_m = self.mult(&self.palavras(&Natural::de(1)), &self.palavras(&self.r2));
        // tabela b^0 .. b^15 em forma de Montgomery
        let mut tabela = vec![um_m.clone(), b_m.clone()];
        for i in 2..16 {
            let prox = self.mult(&tabela[i - 1], &b_m);
            tabela.push(prox);
        }
        let mut x = um_m;
        let n = e.bits();
        let janelas = n.div_ceil(4);
        for w in (0..janelas).rev() {
            for _ in 0..4 {
                x = self.mult(&x, &x);
            }
            let mut d = 0usize;
            for i in 0..4 {
                if e.bit(w * 4 + i) {
                    d |= 1 << i;
                }
            }
            if d != 0 {
                x = self.mult(&x, &tabela[d]);
            }
        }
        let mut um = vec![0u64; self.m.len()];
        um[0] = 1;
        let r = self.mult(&x, &um);
        let mut n = Natural { p: r };
        n.normalizar();
        n
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn n(s: &str) -> Natural {
        // decimal, para os testes
        let mut x = Natural::zero();
        for c in s.bytes() {
            x = x
                .multiplicar(&Natural::de(10))
                .somar(&Natural::de((c - b'0') as u64));
        }
        x
    }

    #[test]
    fn contas_basicas() {
        let a = n("123456789012345678901234567890123456789");
        let b = n("987654321098765432109876543210");
        let p = a.multiplicar(&b);
        let (q, r) = p.somar(&Natural::de(17)).dividir(&b);
        assert_eq!(q, a);
        assert_eq!(r, Natural::de(17));
        assert_eq!(p.subtrair(&p), Natural::zero());
        assert_eq!(Natural::de_bytes(&p.bytes()), p);
        assert_eq!(a.resto_u64(97), a.resto(&Natural::de(97)).p[0]);
        assert_eq!(Natural::de(255).bytes_com(3), Some(vec![0, 0, 255]));
        assert_eq!(Natural::de(256).bits(), 9);
    }

    #[test]
    fn potencia_e_inverso() {
        // 4^13 mod 497 = 445
        assert_eq!(
            Natural::de(4).potencia_mod(&Natural::de(13), &Natural::de(497)),
            Natural::de(445)
        );
        let m = n("170141183460469231731687303715884105727"); // primo de Mersenne 2^127 - 1
        let a = n("12345678901234567890");
        // Fermat: a^(m-1) = 1
        let e = m.subtrair(&Natural::de(1));
        assert_eq!(a.potencia_mod(&e, &m), Natural::de(1));
        let inv = a.inverso_mod(&m).unwrap();
        assert_eq!(a.multiplicar(&inv).resto(&m), Natural::de(1));
        assert_eq!(Natural::de(6).inverso_mod(&Natural::de(9)), None);
        assert_eq!(Natural::de(48).mdc(&Natural::de(180)), Natural::de(12));
        // módulo par (sem Montgomery)
        assert_eq!(
            Natural::de(3).potencia_mod(&Natural::de(5), &Natural::de(100)),
            Natural::de(43)
        );
    }

    #[test]
    fn montgomery_bate_com_a_conta_direta() {
        let m = n("340282366920938463463374607431768211507"); // ímpar, 2 palavras
        let b = n("98765432109876543210987654321");
        let e = n("1234567");
        let mut direto = Natural::de(1);
        let bb = b.resto(&m);
        for i in (0..e.bits()).rev() {
            direto = direto.multiplicar(&direto).resto(&m);
            if e.bit(i) {
                direto = direto.multiplicar(&bb).resto(&m);
            }
        }
        assert_eq!(b.potencia_mod(&e, &m), direto);
    }
}
