//! [`Txt`]: texto imutável com contagem de referências num ponteiro de 8
//! bytes. O `Rc<str>` guarda o ponteiro e o tamanho (16 bytes); aqui o
//! tamanho mora junto com a contagem, no começo do bloco, e o `Valor` da
//! máquina cabe em 16 bytes em vez de 24.
//!
//! Igual ao `Rc<str>` em tudo o que se vê de fora: clonar só soma na
//! contagem, comparar e espalhar olham o texto, e o tipo não atravessa
//! threads.

use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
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
            let (l, _) = forma(self.cabeca().tamanho);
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
    fn procura_por_str_no_mapa() {
        let mut m: HashMap<Txt, i32> = HashMap::new();
        m.insert(Txt::from("chave"), 7);
        assert_eq!(m.get("chave"), Some(&7));
    }
}
