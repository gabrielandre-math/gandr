//! [`Txt`]: texto imutável com contagem de referências num ponteiro de 8
//! bytes. O `Rc<str>` guarda o ponteiro e o tamanho (16 bytes); aqui o
//! tamanho mora junto com a contagem, no começo do bloco, e o `Valor` da
//! máquina cabe em 16 bytes em vez de 24.
//!
//! Igual ao `Rc<str>` em tudo o que se vê de fora: clonar só soma na
//! contagem, comparar e espalhar olham o texto, e o tipo não atravessa
//! threads.

use std::alloc::{alloc, dealloc, handle_alloc_error, realloc, Layout};
use std::borrow::Borrow;
use std::cell::Cell;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::NonNull;
use std::rc::Rc;

#[repr(C)]
struct Cabeca {
    contagem: Cell<usize>,
    tamanho: usize,
    /// Quantos bytes cabem no bloco (só cresce em [`Txt::acrescentar`]).
    capacidade: usize,
}

/// Texto imutável compartilhado, num ponteiro só.
pub struct Txt {
    p: NonNull<Cabeca>,
    // Como o `Rc`: nem `Send` nem `Sync`.
    _rc: PhantomData<Rc<str>>,
}

/// Onde os bytes começam e a forma do bloco para `n` bytes.
fn forma(n: usize) -> (Layout, usize) {
    let (l, inicio) = Layout::new::<Cabeca>()
        .extend(Layout::array::<u8>(n).expect("texto grande demais"))
        .expect("texto grande demais");
    (l.pad_to_align(), inicio)
}

impl Txt {
    /// Um texto novo com uma cópia de `s`.
    pub fn novo(s: &str) -> Txt {
        Txt::de_partes(&[s])
    }

    /// Um texto novo com as partes uma depois da outra, copiando cada uma
    /// uma vez só, direto para o bloco (sem `String` no meio).
    pub fn de_partes(partes: &[&str]) -> Txt {
        let n: usize = partes.iter().map(|p| p.len()).sum();
        let (l, inicio) = forma(n);
        // SAFETY: `l` tem tamanho maior que zero (a cabeça vem sempre); o
        // bloco tem a cabeça e depois `n` bytes, que recebem as partes, e
        // textos UTF-8 seguidos formam um texto UTF-8.
        unsafe {
            let p = alloc(l) as *mut Cabeca;
            if p.is_null() {
                handle_alloc_error(l);
            }
            p.write(Cabeca {
                contagem: Cell::new(1),
                tamanho: n,
                capacidade: n,
            });
            let mut d = (p as *mut u8).add(inicio);
            for parte in partes {
                std::ptr::copy_nonoverlapping(parte.as_ptr(), d, parte.len());
                d = d.add(parte.len());
            }
            Txt {
                p: NonNull::new_unchecked(p),
                _rc: PhantomData,
            }
        }
    }

    #[inline]
    fn cabeca(&self) -> &Cabeca {
        // SAFETY: o bloco vive enquanto houver um `Txt` apontando para ele.
        unsafe { self.p.as_ref() }
    }

    /// O texto.
    #[inline]
    pub fn as_str(&self) -> &str {
        let n = self.cabeca().tamanho;
        // Os bytes não pedem alinhamento: começam logo depois da cabeça.
        let inicio = std::mem::size_of::<Cabeca>();
        // SAFETY: os `n` bytes depois da cabeça foram copiados de um `&str`
        // e nunca mudam.
        unsafe {
            let b = (self.p.as_ptr() as *const u8).add(inicio);
            std::str::from_utf8_unchecked(std::slice::from_raw_parts(b, n))
        }
    }

    /// Os dois apontam para o mesmo bloco?
    #[inline]
    pub fn ptr_eq(a: &Txt, b: &Txt) -> bool {
        a.p == b.p
    }

    /// Um texto novo com os bytes de `s` (só ASCII) trocados por `f`, que
    /// leva ASCII em ASCII (`maiúsculo` e `minúsculo` de texto ASCII), numa
    /// cópia só.
    pub fn de_ascii(s: &str, f: fn(u8) -> u8) -> Txt {
        assert!(s.is_ascii());
        let t = Txt::novo(s);
        let inicio = std::mem::size_of::<Cabeca>();
        // SAFETY: o bloco é novo e só deste `Txt`; os bytes ASCII trocados
        // por ASCII continuam UTF-8 (conferido abaixo nos testes).
        unsafe {
            let b = std::slice::from_raw_parts_mut((t.p.as_ptr() as *mut u8).add(inicio), s.len());
            for x in b.iter_mut() {
                *x = f(*x);
            }
            debug_assert!(b.is_ascii());
        }
        t
    }

    /// Põe `s` no fim do texto sem copiar o que já estava, quando este é o
    /// único `Txt` do bloco (ninguém mais vê a mudança). O bloco cresce
    /// dobrando, como um `String`, e `s = s + x` num laço deixa de copiar o
    /// texto inteiro a cada volta. Devolve falso, sem mudar nada, quando o
    /// bloco é compartilhado.
    pub fn acrescentar(t: &mut Txt, s: &str) -> bool {
        let c = t.cabeca();
        if c.contagem.get() != 1 {
            return false;
        }
        let (n, cap) = (c.tamanho, c.capacidade);
        let total = n.checked_add(s.len()).expect("texto grande demais");
        if total > cap {
            // dobrar um texto já enorme pediria memória que talvez não exista
            let mais = if cap >= 64 << 20 { cap / 4 } else { cap };
            let nova = total.max(cap.saturating_add(mais)).max(16);
            let (velha, _) = forma(cap);
            let (l, _) = forma(nova);
            // SAFETY: o bloco veio de `alloc`/`realloc` com a forma `velha`
            // (mesmo alinhamento), e `l.size()` é maior que zero.
            let p = unsafe { realloc(t.p.as_ptr() as *mut u8, velha, l.size()) } as *mut Cabeca;
            if p.is_null() {
                handle_alloc_error(l);
            }
            // SAFETY: `realloc` manteve a cabeça e os bytes.
            unsafe {
                (*p).capacidade = nova;
                t.p = NonNull::new_unchecked(p);
            }
        }
        let inicio = std::mem::size_of::<Cabeca>();
        // SAFETY: o bloco é só deste `Txt`, cabem `total` bytes depois da
        // cabeça, e texto UTF-8 seguido de texto UTF-8 é UTF-8.
        unsafe {
            let p = t.p.as_ptr();
            let d = (p as *mut u8).add(inicio + n);
            std::ptr::copy_nonoverlapping(s.as_ptr(), d, s.len());
            (*p).tamanho = total;
        }
        true
    }

    /// Troca no lugar os bytes de um texto ASCII por `f` (que leva ASCII em
    /// ASCII), quando este é o único `Txt` do bloco. Devolve falso, sem
    /// mudar nada, quando o bloco é compartilhado ou o texto não é ASCII.
    pub fn ascii_no_lugar(t: &mut Txt, f: fn(u8) -> u8) -> bool {
        if t.cabeca().contagem.get() != 1 || !t.as_str().is_ascii() {
            return false;
        }
        let n = t.cabeca().tamanho;
        let inicio = std::mem::size_of::<Cabeca>();
        // SAFETY: o bloco é só deste `Txt`; ASCII trocado por ASCII segue
        // UTF-8.
        unsafe {
            let b = std::slice::from_raw_parts_mut((t.p.as_ptr() as *mut u8).add(inicio), n);
            for x in b.iter_mut() {
                *x = f(*x);
            }
        }
        true
    }

    /// Entrega o bloco como número, sem soltar: o dono passa a ser quem
    /// guarda o endereço (que volta a ser `Txt` por
    /// `ManuallyDrop::into_inner(Txt::emprestado(e))`).
    pub fn em_endereco(t: Txt) -> usize {
        Txt::endereco(&std::mem::ManuallyDrop::new(t))
    }

    /// Quantos `Txt` seguram este bloco.
    pub fn contagem(t: &Txt) -> usize {
        t.cabeca().contagem.get()
    }

    /// O endereço do bloco, como número (para o código nativo guardar o
    /// texto num registrador sem mexer na contagem).
    #[inline]
    pub fn endereco(t: &Txt) -> usize {
        t.p.as_ptr() as usize
    }

    /// O texto de um endereço dado por [`Txt::endereco`], sem contar mais
    /// uma referência (por isso não é solto no fim).
    ///
    /// # Safety
    ///
    /// `e` tem de ser o endereço de um `Txt` que continua vivo enquanto o
    /// emprestado é usado.
    #[inline]
    pub unsafe fn emprestado(e: usize) -> std::mem::ManuallyDrop<Txt> {
        std::mem::ManuallyDrop::new(Txt {
            // SAFETY: `e` veio de um `NonNull` (ver acima).
            p: unsafe { NonNull::new_unchecked(e as *mut Cabeca) },
            _rc: PhantomData,
        })
    }
}

impl Clone for Txt {
    #[inline]
    fn clone(&self) -> Txt {
        let c = &self.cabeca().contagem;
        let n = c.get();
        if n == usize::MAX {
            std::process::abort();
        }
        c.set(n + 1);
        Txt {
            p: self.p,
            _rc: PhantomData,
        }
    }
}

impl Drop for Txt {
    #[inline]
    fn drop(&mut self) {
        let c = &self.cabeca().contagem;
        let n = c.get() - 1;
        c.set(n);
        if n == 0 {
            let (l, _) = forma(self.cabeca().capacidade);
            // SAFETY: era a última referência; o bloco veio de `alloc(l)`.
            unsafe { dealloc(self.p.as_ptr() as *mut u8, l) }
        }
    }
}

impl Deref for Txt {
    type Target = str;
    #[inline]
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for Txt {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<std::ffi::OsStr> for Txt {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.as_str().as_ref()
    }
}

impl AsRef<std::path::Path> for Txt {
    fn as_ref(&self) -> &std::path::Path {
        self.as_str().as_ref()
    }
}

impl AsRef<[u8]> for Txt {
    fn as_ref(&self) -> &[u8] {
        self.as_str().as_bytes()
    }
}

impl Borrow<str> for Txt {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq for Txt {
    #[inline]
    fn eq(&self, outro: &Txt) -> bool {
        Txt::ptr_eq(self, outro) || self.as_str() == outro.as_str()
    }
}

impl Eq for Txt {}

impl PartialEq<str> for Txt {
    fn eq(&self, outro: &str) -> bool {
        self.as_str() == outro
    }
}

impl PartialEq<&str> for Txt {
    fn eq(&self, outro: &&str) -> bool {
        self.as_str() == *outro
    }
}

impl PartialEq<String> for Txt {
    fn eq(&self, outro: &String) -> bool {
        self.as_str() == outro.as_str()
    }
}

impl PartialOrd for Txt {
    fn partial_cmp(&self, outro: &Txt) -> Option<std::cmp::Ordering> {
        Some(self.cmp(outro))
    }
}

impl Ord for Txt {
    fn cmp(&self, outro: &Txt) -> std::cmp::Ordering {
        self.as_str().cmp(outro.as_str())
    }
}

impl Hash for Txt {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.as_str().hash(h)
    }
}

impl fmt::Debug for Txt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), f)
    }
}

impl fmt::Display for Txt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.as_str(), f)
    }
}

impl Default for Txt {
    fn default() -> Txt {
        Txt::novo("")
    }
}

impl From<&str> for Txt {
    fn from(s: &str) -> Txt {
        Txt::novo(s)
    }
}

impl From<&mut str> for Txt {
    fn from(s: &mut str) -> Txt {
        Txt::novo(s)
    }
}

impl From<String> for Txt {
    fn from(s: String) -> Txt {
        Txt::novo(&s)
    }
}

impl From<&String> for Txt {
    fn from(s: &String) -> Txt {
        Txt::novo(s)
    }
}

impl From<Box<str>> for Txt {
    fn from(s: Box<str>) -> Txt {
        Txt::novo(&s)
    }
}

impl From<Rc<str>> for Txt {
    fn from(s: Rc<str>) -> Txt {
        Txt::novo(&s)
    }
}

impl From<&Rc<str>> for Txt {
    fn from(s: &Rc<str>) -> Txt {
        Txt::novo(s)
    }
}

impl From<std::borrow::Cow<'_, str>> for Txt {
    fn from(s: std::borrow::Cow<'_, str>) -> Txt {
        Txt::novo(&s)
    }
}

impl From<char> for Txt {
    fn from(c: char) -> Txt {
        Txt::novo(c.encode_utf8(&mut [0; 4]))
    }
}

impl From<&Txt> for Txt {
    fn from(t: &Txt) -> Txt {
        t.clone()
    }
}

impl From<Txt> for String {
    fn from(t: Txt) -> String {
        t.as_str().to_string()
    }
}

impl From<&Txt> for String {
    fn from(t: &Txt) -> String {
        t.as_str().to_string()
    }
}

impl From<Txt> for Rc<str> {
    fn from(t: Txt) -> Rc<str> {
        Rc::from(t.as_str())
    }
}

impl FromIterator<char> for Txt {
    fn from_iter<I: IntoIterator<Item = char>>(it: I) -> Txt {
        Txt::novo(&it.into_iter().collect::<String>())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn os_bytes_comecam_logo_depois_da_cabeca() {
        for n in [0, 1, 7, 100] {
            assert_eq!(forma(n).1, std::mem::size_of::<Cabeca>());
        }
    }

    #[test]
    fn cabe_num_ponteiro() {
        assert_eq!(std::mem::size_of::<Txt>(), 8);
        assert_eq!(std::mem::size_of::<Option<Txt>>(), 8);
    }

    #[test]
    fn clona_compara_e_solta() {
        let a = Txt::from("olá, mundo");
        let b = a.clone();
        assert_eq!(Txt::contagem(&a), 2);
        assert!(Txt::ptr_eq(&a, &b));
        assert_eq!(&*b, "olá, mundo");
        drop(b);
        assert_eq!(Txt::contagem(&a), 1);
        let c = Txt::de_partes(&["olá, ", "mundo"]);
        assert_eq!(a, c);
        assert!(!Txt::ptr_eq(&a, &c));
        assert_eq!(Txt::default().len(), 0);
        let (a, b) = (Txt::from("a"), Txt::from("b"));
        assert!(a < b);
    }

    #[test]
    fn acrescenta_no_lugar_so_sem_outros_donos() {
        let mut a = Txt::from("ab");
        for i in 0..100 {
            assert!(Txt::acrescentar(&mut a, &i.to_string()));
        }
        let esperado: String = std::iter::once("ab".to_string())
            .chain((0..100).map(|i| i.to_string()))
            .collect();
        assert_eq!(&*a, esperado);
        let b = a.clone();
        assert!(!Txt::acrescentar(&mut a, "x"));
        assert_eq!(a, b);
    }

    #[test]
    fn procura_por_str_no_mapa() {
        let mut m: HashMap<Txt, i32> = HashMap::new();
        m.insert(Txt::from("chave"), 7);
        assert_eq!(m.get("chave"), Some(&7));
    }
}
