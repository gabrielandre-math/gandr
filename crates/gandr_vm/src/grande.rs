//! Inteiros de precisão ilimitada (`inteiroGrande`, literal `10g`) e
//! decimais exatos de até 28 dígitos (`decimal`), escritos à mão.
//!
//! O inteiro grande guarda o módulo em "dígitos" de base 10^9, do menos
//! significativo para o mais significativo, e o sinal à parte. O decimal é um
//! inteiro grande (a mantissa) e a quantidade de casas depois da vírgula.

use std::cmp::Ordering;
use std::fmt;

const BASE: u64 = 1_000_000_000;

/// Inteiro de precisão ilimitada. O zero tem `d` vazio e nunca é negativo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grande {
    neg: bool,
    d: Vec<u32>,
}

impl Grande {
    pub fn zero() -> Grande {
        Grande {
            neg: false,
            d: Vec::new(),
        }
    }

    fn novo(neg: bool, mut d: Vec<u32>) -> Grande {
        while d.last() == Some(&0) {
            d.pop();
        }
        let neg = neg && !d.is_empty();
        Grande { neg, d }
    }

    pub fn de_i64(n: i64) -> Grande {
        let neg = n < 0;
        let mut m = n.unsigned_abs();
        let mut d = Vec::new();
        while m > 0 {
            d.push((m % BASE) as u32);
            m /= BASE;
        }
        Grande::novo(neg, d)
    }

    /// Lê um inteiro em base 10, com sinal opcional e `_` entre os dígitos.
    pub fn de_texto(texto: &str) -> Option<Grande> {
        let t = texto.trim();
        let (neg, resto) = match t.as_bytes().first()? {
            b'-' => (true, &t[1..]),
            b'+' => (false, &t[1..]),
            _ => (false, t),
        };
        let digitos: Vec<u8> = resto.bytes().filter(|&b| b != b'_').collect();
        if digitos.is_empty() || !digitos.iter().all(u8::is_ascii_digit) {
            return None;
        }
        let mut d = Vec::with_capacity(digitos.len() / 9 + 1);
        for pedaco in digitos.rchunks(9) {
            let mut v = 0u32;
            for b in pedaco {
                v = v * 10 + u32::from(b - b'0');
            }
            d.push(v);
        }
        Some(Grande::novo(neg, d))
    }

    pub fn eh_zero(&self) -> bool {
        self.d.is_empty()
    }

    pub fn negativo(&self) -> bool {
        self.neg
    }

    pub fn oposto(&self) -> Grande {
        Grande::novo(!self.neg, self.d.clone())
    }

    pub fn absoluto(&self) -> Grande {
        Grande::novo(false, self.d.clone())
    }

    /// O valor como `i64`, se couber.
    pub fn para_i64(&self) -> Option<i64> {
        if self.d.len() > 3 {
            return None;
        }
        let mut m: u128 = 0;
        for &x in self.d.iter().rev() {
            m = m * BASE as u128 + x as u128;
        }
        if self.neg {
            if m <= i64::MAX as u128 + 1 {
                Some((m as i128).wrapping_neg() as i64)
            } else {
                None
            }
        } else {
            i64::try_from(m).ok()
        }
    }

    /// O valor mais próximo em real (pode dar infinito).
    pub fn para_f64(&self) -> f64 {
        self.to_string().parse().unwrap_or(f64::NAN)
    }

    /// Quantidade de dígitos decimais do módulo (o zero tem 1).
    pub fn digitos(&self) -> u32 {
        match self.d.last() {
            None => 1,
            Some(&topo) => (self.d.len() as u32 - 1) * 9 + topo.to_string().len() as u32,
        }
    }

    pub fn soma(&self, o: &Grande) -> Grande {
        if self.neg == o.neg {
            Grande::novo(self.neg, soma_mod(&self.d, &o.d))
        } else {
            match cmp_mod(&self.d, &o.d) {
                Ordering::Less => Grande::novo(o.neg, sub_mod(&o.d, &self.d)),
                _ => Grande::novo(self.neg, sub_mod(&self.d, &o.d)),
            }
        }
    }

    pub fn sub(&self, o: &Grande) -> Grande {
        self.soma(&o.oposto())
    }

    pub fn mul(&self, o: &Grande) -> Grande {
        Grande::novo(self.neg != o.neg, mul_mod(&self.d, &o.d))
    }

    /// Divisão truncada em direção ao zero, como a dos inteiros: o resto tem o
    /// sinal do dividendo. `None` se o divisor for zero.
    pub fn div_resto(&self, o: &Grande) -> Option<(Grande, Grande)> {
        if o.eh_zero() {
            return None;
        }
        let (q, r) = div_mod(&self.d, &o.d);
        Some((
            Grande::novo(self.neg != o.neg, q),
            Grande::novo(self.neg, r),
        ))
    }

    pub fn pot(&self, mut e: u64) -> Grande {
        let mut base = self.clone();
        let mut r = Grande::de_i64(1);
        while e > 0 {
            if e & 1 == 1 {
                r = r.mul(&base);
            }
            e >>= 1;
            if e > 0 {
                base = base.mul(&base);
            }
        }
        r
    }

    /// 10 elevado a `n`.
    pub fn pot10(n: u32) -> Grande {
        let mut d = vec![0u32; (n / 9) as usize];
        d.push(10u32.pow(n % 9));
        Grande::novo(false, d)
    }

    /// Divide por 10^k arredondando para o par mais próximo. `resto_extra`
    /// diz se já havia dígitos diferentes de zero descartados antes.
    fn arredondar(&self, k: u32, resto_extra: bool) -> Grande {
        if k == 0 {
            return self.clone();
        }
        let (q, r) = self.div_resto(&Grande::pot10(k)).expect("divisor positivo");
        let r = r.absoluto();
        let metade = Grande::pot10(k)
            .mul(&Grande::de_i64(5))
            .div_resto(&Grande::de_i64(10));
        let metade = metade.expect("divisor positivo").0;
        let sobe = match cmp_mod(&r.d, &metade.d) {
            Ordering::Greater => true,
            Ordering::Less => false,
            Ordering::Equal => resto_extra || q.d.first().is_some_and(|x| x % 2 == 1),
        };
        if sobe {
            let um = Grande::de_i64(if self.neg { -1 } else { 1 });
            q.soma(&um)
        } else {
            q
        }
    }
}

impl PartialOrd for Grande {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Grande {
    fn cmp(&self, o: &Self) -> Ordering {
        match (self.neg, o.neg) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => cmp_mod(&self.d, &o.d),
            (true, true) => cmp_mod(&o.d, &self.d),
        }
    }
}

impl fmt::Display for Grande {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(topo) = self.d.last() else {
            return f.write_str("0");
        };
        let mut s = String::with_capacity(self.d.len() * 9 + 1);
        if self.neg {
            s.push('-');
        }
        s.push_str(&topo.to_string());
        for x in self.d.iter().rev().skip(1) {
            s.push_str(&format!("{x:09}"));
        }
        f.write_str(&s)
    }
}

fn cmp_mod(a: &[u32], b: &[u32]) -> Ordering {
    a.len()
        .cmp(&b.len())
        .then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

fn soma_mod(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut r = Vec::with_capacity(a.len().max(b.len()) + 1);
    let mut vai = 0u64;
    for i in 0..a.len().max(b.len()) {
        let s = *a.get(i).unwrap_or(&0) as u64 + *b.get(i).unwrap_or(&0) as u64 + vai;
        r.push((s % BASE) as u32);
        vai = s / BASE;
    }
    if vai > 0 {
        r.push(vai as u32);
    }
    r
}

/// `a - b`, com `a >= b`.
fn sub_mod(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut r = Vec::with_capacity(a.len());
    let mut emprestimo = 0i64;
    for (i, &x) in a.iter().enumerate() {
        let mut s = x as i64 - *b.get(i).unwrap_or(&0) as i64 - emprestimo;
        if s < 0 {
            s += BASE as i64;
            emprestimo = 1;
        } else {
            emprestimo = 0;
        }
        r.push(s as u32);
    }
    r
}

fn mul_mod(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut r = vec![0u64; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut vai = 0u64;
        for (j, &y) in b.iter().enumerate() {
            let t = r[i + j] + x as u64 * y as u64 + vai;
            r[i + j] = t % BASE;
            vai = t / BASE;
        }
        let mut k = i + b.len();
        while vai > 0 {
            let t = r[k] + vai;
            r[k] = t % BASE;
            vai = t / BASE;
            k += 1;
        }
    }
    r.into_iter().map(|x| x as u32).collect()
}

fn mul_pequeno(a: &[u32], m: u64) -> Vec<u32> {
    let mut r = Vec::with_capacity(a.len() + 1);
    let mut vai = 0u64;
    for &x in a {
        let t = x as u64 * m + vai;
        r.push((t % BASE) as u32);
        vai = t / BASE;
    }
    while vai > 0 {
        r.push((vai % BASE) as u32);
        vai /= BASE;
    }
    while r.last() == Some(&0) {
        r.pop();
    }
    r
}

/// Divisão longa dos módulos: cada dígito do quociente é achado por busca
/// binária entre 0 e 10^9 - 1.
fn div_mod(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
    if cmp_mod(a, b) == Ordering::Less {
        return (Vec::new(), a.to_vec());
    }
    if b.len() == 1 {
        let m = b[0] as u64;
        let mut q = vec![0u32; a.len()];
        let mut r = 0u64;
        for i in (0..a.len()).rev() {
            let t = r * BASE + a[i] as u64;
            q[i] = (t / m) as u32;
            r = t % m;
        }
        let r = if r == 0 { Vec::new() } else { vec![r as u32] };
        return (q, r);
    }
    let mut q = vec![0u32; a.len()];
    let mut resto: Vec<u32> = Vec::new();
    for i in (0..a.len()).rev() {
        // resto = resto * BASE + a[i]
        resto.insert(0, a[i]);
        while resto.last() == Some(&0) {
            resto.pop();
        }
        if cmp_mod(&resto, b) == Ordering::Less {
            continue;
        }
        let (mut lo, mut hi) = (1u64, BASE - 1);
        while lo < hi {
            let meio = (lo + hi).div_ceil(2);
            if cmp_mod(&mul_pequeno(b, meio), &resto) == Ordering::Greater {
                hi = meio - 1;
            } else {
                lo = meio;
            }
        }
        q[i] = lo as u32;
        resto = sub_mod(&resto, &mul_pequeno(b, lo));
        while resto.last() == Some(&0) {
            resto.pop();
        }
    }
    (q, resto)
}

/// Máximo de dígitos significativos de um `decimal`.
pub const DIGITOS_DECIMAL: u32 = 28;

/// Decimal exato: `mantissa / 10^casas`, com até 28 dígitos significativos.
#[derive(Debug, Clone)]
pub struct Decimal {
    m: Grande,
    casas: u32,
}

impl Decimal {
    /// Ajusta para caber em 28 dígitos, arredondando as casas para o par mais
    /// próximo. `None` se a parte inteira sozinha passar de 28 dígitos.
    fn novo(m: Grande, casas: u32, resto_extra: bool) -> Option<Decimal> {
        let excesso = m.digitos().saturating_sub(DIGITOS_DECIMAL);
        let corte = excesso.max(casas.saturating_sub(DIGITOS_DECIMAL));
        if corte > casas {
            return None;
        }
        let m = if corte > 0 || resto_extra {
            m.arredondar(corte, resto_extra)
        } else {
            m
        };
        let casas = casas - corte;
        if m.digitos() > DIGITOS_DECIMAL {
            // o arredondamento levou 99...9 para 100...0
            if casas == 0 {
                return None;
            }
            return Decimal::novo(m, casas, false);
        }
        Some(Decimal { m, casas })
    }

    pub fn de_grande(g: &Grande) -> Option<Decimal> {
        Decimal::novo(g.clone(), 0, false)
    }

    pub fn de_i64(n: i64) -> Decimal {
        Decimal {
            m: Grande::de_i64(n),
            casas: 0,
        }
    }

    /// Lê `12`, `-3.50`, `0,25` (aceita vírgula ou ponto). `Err(true)` se o
    /// número não couber em 28 dígitos; `Err(false)` se não for um número.
    pub fn de_texto(texto: &str) -> Result<Decimal, bool> {
        let t = texto.trim().replace(',', ".");
        let (int, frac) = match t.split_once('.') {
            Some((a, b)) => (a.to_string(), b.to_string()),
            None => (t.clone(), String::new()),
        };
        if !frac.bytes().all(|b| b.is_ascii_digit() || b == b'_') {
            return Err(false);
        }
        let sem_sinal = int.trim_start_matches(['-', '+']);
        if sem_sinal.is_empty() && frac.is_empty() {
            return Err(false);
        }
        let int = if sem_sinal.is_empty() {
            format!("{int}0")
        } else {
            int
        };
        let frac: String = frac.chars().filter(|&c| c != '_').collect();
        let m = Grande::de_texto(&format!("{int}{frac}")).ok_or(false)?;
        Decimal::novo(m, frac.len() as u32, false).ok_or(true)
    }

    /// Converte um real pelo texto mais curto que o representa: 0.1 vira 0.1.
    pub fn de_f64(r: f64) -> Result<Decimal, bool> {
        if !r.is_finite() {
            return Err(false);
        }
        Decimal::de_texto(&format!("{r}"))
    }

    pub fn eh_zero(&self) -> bool {
        self.m.eh_zero()
    }

    pub fn oposto(&self) -> Decimal {
        Decimal {
            m: self.m.oposto(),
            casas: self.casas,
        }
    }

    pub fn absoluto(&self) -> Decimal {
        Decimal {
            m: self.m.absoluto(),
            casas: self.casas,
        }
    }

    /// Parte inteira (truncada em direção ao zero).
    pub fn truncar(&self) -> Grande {
        self.m
            .div_resto(&Grande::pot10(self.casas))
            .expect("divisor positivo")
            .0
    }

    pub fn para_f64(&self) -> f64 {
        self.to_string().parse().unwrap_or(f64::NAN)
    }

    /// As mantissas dos dois com a mesma quantidade de casas.
    fn alinhar(&self, o: &Decimal) -> (Grande, Grande, u32) {
        let c = self.casas.max(o.casas);
        (
            self.m.mul(&Grande::pot10(c - self.casas)),
            o.m.mul(&Grande::pot10(c - o.casas)),
            c,
        )
    }

    pub fn soma(&self, o: &Decimal) -> Option<Decimal> {
        let (a, b, c) = self.alinhar(o);
        Decimal::novo(a.soma(&b), c, false)
    }

    pub fn sub(&self, o: &Decimal) -> Option<Decimal> {
        self.soma(&o.oposto())
    }

    pub fn mul(&self, o: &Decimal) -> Option<Decimal> {
        Decimal::novo(self.m.mul(&o.m), self.casas + o.casas, false)
    }

    /// Divisão com até 28 dígitos significativos, sem zeros à direita.
    /// `Some(None)` se estourar; `None` se o divisor for zero.
    pub fn div(&self, o: &Decimal) -> Option<Option<Decimal>> {
        if o.eh_zero() {
            return None;
        }
        if self.eh_zero() {
            return Some(Some(Decimal::de_i64(0)));
        }
        // quantas casas a mais no dividendo para o quociente ter 30 dígitos
        let mut k = (DIGITOS_DECIMAL + 2 + o.m.digitos()).saturating_sub(self.m.digitos());
        let casas = self.casas as i64 - o.casas as i64;
        if casas + (k as i64) < 0 {
            k = (-casas) as u32;
        }
        let (q, r) = self
            .m
            .mul(&Grande::pot10(k))
            .div_resto(&o.m)
            .expect("divisor diferente de zero");
        let casas = (casas + k as i64) as u32;
        let Some(d) = Decimal::novo(q, casas, !r.eh_zero()) else {
            return Some(None);
        };
        Some(Some(d.sem_zeros()))
    }

    /// Resto da divisão truncada, com o sinal do dividendo. `None` se o divisor for zero.
    pub fn resto(&self, o: &Decimal) -> Option<Decimal> {
        let (a, b, c) = self.alinhar(o);
        let (_, r) = a.div_resto(&b)?;
        Some(Decimal { m: r, casas: c })
    }

    /// Potência de expoente inteiro. `Some(None)` se estourar; `None` para
    /// expoente negativo com base zero.
    pub fn pot(&self, e: i64) -> Option<Option<Decimal>> {
        let mut r = Decimal::de_i64(1);
        let mut base = self.clone();
        let mut n = e.unsigned_abs();
        while n > 0 {
            if n & 1 == 1 {
                let Some(x) = r.mul(&base) else {
                    return Some(None);
                };
                r = x;
            }
            n >>= 1;
            if n > 0 {
                let Some(x) = base.mul(&base) else {
                    return Some(None);
                };
                base = x;
            }
        }
        if e < 0 {
            Decimal::de_i64(1).div(&r)
        } else {
            Some(Some(r))
        }
    }

    /// Arredonda para `casas` casas, com o par mais próximo no empate.
    pub fn arredondar(&self, casas: u32) -> Decimal {
        if casas >= self.casas {
            return self.clone();
        }
        Decimal {
            m: self.m.arredondar(self.casas - casas, false),
            casas,
        }
    }

    fn sem_zeros(mut self) -> Decimal {
        let dez = Grande::de_i64(10);
        while self.casas > 0 {
            let (q, r) = self.m.div_resto(&dez).expect("divisor positivo");
            if !r.eh_zero() {
                break;
            }
            self.m = q;
            self.casas -= 1;
        }
        self
    }
}

impl PartialEq for Decimal {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}

impl Eq for Decimal {}

impl PartialOrd for Decimal {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Decimal {
    fn cmp(&self, o: &Self) -> Ordering {
        let (a, b, _) = self.alinhar(o);
        a.cmp(&b)
    }
}

impl fmt::Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let digitos = self.m.absoluto().to_string();
        let c = self.casas as usize;
        let mut s = String::new();
        if self.m.negativo() {
            s.push('-');
        }
        if c == 0 {
            s.push_str(&digitos);
        } else if digitos.len() > c {
            let (a, b) = digitos.split_at(digitos.len() - c);
            s.push_str(a);
            s.push('.');
            s.push_str(b);
        } else {
            s.push_str("0.");
            s.push_str(&"0".repeat(c - digitos.len()));
            s.push_str(&digitos);
        }
        f.write_str(&s)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn g(s: &str) -> Grande {
        Grande::de_texto(s).unwrap()
    }

    fn d(s: &str) -> Decimal {
        Decimal::de_texto(s).unwrap()
    }

    #[test]
    fn contas_de_inteiro_grande() {
        let a = g("123456789012345678901234567890");
        let b = g("-987654321098765432109876543210");
        assert_eq!(a.soma(&b).to_string(), "-864197532086419753208641975320");
        assert_eq!(
            a.mul(&b).to_string(),
            "-121932631137021795226185032733622923332237463801111263526900"
        );
        let (q, r) = b.div_resto(&a).unwrap();
        assert_eq!(
            (q.to_string(), r.to_string()),
            ("-8".into(), "-9000000000900000000090".into())
        );
        assert_eq!(
            g("2").pot(100).to_string(),
            "1267650600228229401496703205376"
        );
        assert_eq!(g("-7").div_resto(&g("2")).unwrap().1.to_string(), "-1");
        assert_eq!(Grande::de_i64(i64::MIN).para_i64(), Some(i64::MIN));
        assert_eq!(g("9223372036854775808").para_i64(), None);
        assert_eq!(g("-0").to_string(), "0");
        let x = g("1000000000000000000000000000000000001");
        let y = g("1000000000000000001");
        let (q, r) = x.div_resto(&y).unwrap();
        assert_eq!(q.mul(&y).soma(&r), x);
    }

    #[test]
    fn contas_de_decimal() {
        assert_eq!(d("0.1").soma(&d("0.2")).unwrap().to_string(), "0.3");
        assert_eq!(d("1.10").soma(&d("2.20")).unwrap().to_string(), "3.30");
        assert_eq!(d("19.99").mul(&d("3")).unwrap().to_string(), "59.97");
        assert_eq!(
            d("1").div(&d("3")).unwrap().unwrap().to_string(),
            "0.3333333333333333333333333333"
        );
        assert_eq!(
            d("2").div(&d("3")).unwrap().unwrap().to_string(),
            "0.6666666666666666666666666667"
        );
        assert_eq!(d("10").div(&d("4")).unwrap().unwrap().to_string(), "2.5");
        assert_eq!(d("2.5").arredondar(0).to_string(), "2");
        assert_eq!(d("3.5").arredondar(0).to_string(), "4");
        assert_eq!(d("-1.25").arredondar(1).to_string(), "-1.2");
        assert!(d("9999999999999999999999999999").soma(&d("1")).is_none());
        assert_eq!(d("1.00"), d("1"));
        assert_eq!(Decimal::de_f64(0.1).unwrap().to_string(), "0.1");
        assert_eq!(d("-0,5").to_string(), "-0.5");
        assert_eq!(d("7.5").resto(&d("2")).unwrap().to_string(), "1.5");
        assert_eq!(d("1.1").pot(2).unwrap().unwrap().to_string(), "1.21");
    }
}
