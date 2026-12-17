//! [`Fina`]: lista imutável com contagem de referências num ponteiro de 8
//! bytes. O `Rc<[T]>` guarda o ponteiro e o tamanho (16 bytes); aqui o
//! tamanho mora junto com a contagem, no começo do bloco. É o que deixa a
//! tupla do `Valor` caber em 16 bytes, como o [`crate::Txt`] faz com o texto.

use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
use std::cell::Cell;
use std::fmt;
use std::marker::PhantomData;
use std::ops::Deref;
use std::ptr::NonNull;
use std::rc::Rc;

#[repr(C)]
struct Cabeca {
    contagem: Cell<usize>,
    /// Referências fracas, mais uma que todas as fortes juntas seguram
    /// (como no `Rc`): o bloco só volta para o sistema quando chega a zero.
    fracas: Cell<usize>,
    tamanho: usize,
}

/// Lista imutável compartilhada, num ponteiro só.
pub struct Fina<T> {
    p: NonNull<Cabeca>,
    // Como o `Rc<[T]>`: dona dos itens, nem `Send` nem `Sync`.
    _rc: PhantomData<Rc<[T]>>,
}

impl<T> Fina<T> {
    /// A forma do bloco para `n` itens e onde o primeiro começa.
    fn forma(n: usize) -> (Layout, usize) {
        let (l, inicio) = Layout::new::<Cabeca>()
            .extend(Layout::array::<T>(n).expect("lista grande demais"))
            .expect("lista grande demais");
        (l.pad_to_align(), inicio)
    }

    #[inline]
    fn cabeca(&self) -> &Cabeca {
        // SAFETY: o bloco vive enquanto houver uma `Fina` apontando para ele.
        unsafe { self.p.as_ref() }
    }

    /// Onde o primeiro item começa: a cabeça arredondada para o alinhamento
    /// dos itens (o mesmo para qualquer tamanho).
    const INICIO: usize = {
        let c = std::mem::size_of::<Cabeca>();
        let a = std::mem::align_of::<T>();
        c.div_ceil(a) * a
    };

    #[inline]
    fn itens(&self) -> *mut T {
        let inicio = Self::INICIO;
        // SAFETY: `inicio` fica dentro do bloco.
        unsafe { (self.p.as_ptr() as *mut u8).add(inicio) as *mut T }
    }

    /// Só esta referência segura a lista? Então dá para mexer nos itens.
    pub fn get_mut(f: &mut Fina<T>) -> Option<&mut [T]> {
        if Fina::contagem(f) == 1 {
            let n = f.cabeca().tamanho;
            // SAFETY: ninguém mais vê o bloco, e `&mut f` impede outro
            // empréstimo enquanto este durar.
            Some(unsafe { std::slice::from_raw_parts_mut(f.itens(), n) })
        } else {
            None
        }
    }

    /// Os duas apontam para o mesmo bloco?
    pub fn ptr_eq(a: &Fina<T>, b: &Fina<T>) -> bool {
        a.p == b.p
    }

    /// O endereço do bloco (a identidade da lista).
    pub fn endereco(f: &Fina<T>) -> usize {
        f.p.as_ptr() as usize
    }

    /// Quantas `Fina` seguram este bloco.
    pub fn contagem(f: &Fina<T>) -> usize {
        f.cabeca().contagem.get()
    }

    /// Uma referência fraca: segura o bloco (o endereço não volta para
    /// outro valor) mas não os itens.
    pub fn rebaixar(f: &Fina<T>) -> FinaFraca<T> {
        let c = &f.cabeca().fracas;
        c.set(c.get() + 1);
        FinaFraca {
            p: f.p,
            _rc: PhantomData,
        }
    }
}

/// Referência fraca a uma [`Fina`] (como o `rc::Weak`).
pub struct FinaFraca<T> {
    p: NonNull<Cabeca>,
    _rc: PhantomData<std::rc::Weak<[T]>>,
}

/// Solta uma referência fraca; o bloco sai quando era a última.
///
/// # Safety
/// `p` aponta para um bloco vivo de uma `Fina<T>`, e a referência fraca
/// que se solta foi contada nele.
unsafe fn soltar_fraca<T>(p: NonNull<Cabeca>) {
    let c = p.as_ref();
    let n = c.fracas.get() - 1;
    c.fracas.set(n);
    if n == 0 {
        let (l, _) = Fina::<T>::forma(c.tamanho);
        dealloc(p.as_ptr() as *mut u8, l);
    }
}

impl<T> Drop for FinaFraca<T> {
    fn drop(&mut self) {
        // SAFETY: a referência fraca foi contada em `rebaixar`.
        unsafe { soltar_fraca::<T>(self.p) }
    }
}

impl<T> fmt::Debug for FinaFraca<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("(FinaFraca)")
    }
}

impl<T> From<Vec<T>> for Fina<T> {
    fn from(v: Vec<T>) -> Fina<T> {
        let n = v.len();
        let (l, inicio) = Self::forma(n);
        // SAFETY: `l` tem tamanho maior que zero (a cabeça vem sempre). Os
        // itens saem do vetor por cópia de bytes e o vetor esquece deles
        // (`set_len(0)`), então cada item passa a ter um dono só.
        unsafe {
            let p = alloc(l) as *mut Cabeca;
            if p.is_null() {
                handle_alloc_error(l);
            }
            p.write(Cabeca {
                contagem: Cell::new(1),
                fracas: Cell::new(1),
                tamanho: n,
            });
            let mut v = v;
            std::ptr::copy_nonoverlapping(v.as_ptr(), (p as *mut u8).add(inicio) as *mut T, n);
            v.set_len(0);
            Fina {
                p: NonNull::new_unchecked(p),
                _rc: PhantomData,
            }
        }
    }
}

impl<T: Clone> From<&[T]> for Fina<T> {
    fn from(s: &[T]) -> Fina<T> {
        Fina::from(s.to_vec())
    }
}

impl<T> FromIterator<T> for Fina<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Fina<T> {
        Fina::from(it.into_iter().collect::<Vec<T>>())
    }
}

impl<T> Clone for Fina<T> {
    #[inline]
    fn clone(&self) -> Fina<T> {
        let c = &self.cabeca().contagem;
        let n = c.get();
        if n == usize::MAX {
            std::process::abort();
        }
        c.set(n + 1);
        Fina {
            p: self.p,
            _rc: PhantomData,
        }
    }
}

impl<T> Drop for Fina<T> {
    fn drop(&mut self) {
        let c = &self.cabeca().contagem;
        let n = c.get() - 1;
        c.set(n);
        if n == 0 {
            let tamanho = self.cabeca().tamanho;
            // SAFETY: era a última referência forte: os itens são soltos uma
            // vez, e a fraca que as fortes seguravam juntas sai em seguida.
            unsafe {
                std::ptr::drop_in_place(std::ptr::slice_from_raw_parts_mut(self.itens(), tamanho));
                soltar_fraca::<T>(self.p);
            }
        }
    }
}

impl<T> Deref for Fina<T> {
    type Target = [T];
    #[inline]
    fn deref(&self) -> &[T] {
        // SAFETY: os itens foram escritos em `from` e só mudam por `get_mut`,
        // que exige referência única.
        unsafe { std::slice::from_raw_parts(self.itens(), self.cabeca().tamanho) }
    }
}

impl<T> AsRef<[T]> for Fina<T> {
    fn as_ref(&self) -> &[T] {
        self
    }
}

impl<T: PartialEq> PartialEq for Fina<T> {
    fn eq(&self, outro: &Fina<T>) -> bool {
        **self == **outro
    }
}

impl<T: fmt::Debug> fmt::Debug for Fina<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&**self, f)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cabe_num_ponteiro_e_solta_os_itens() {
        assert_eq!(std::mem::size_of::<Fina<String>>(), 8);
        let vivo = Rc::new(());
        let f: Fina<Rc<()>> = vec![vivo.clone(), vivo.clone()].into();
        assert_eq!(Rc::strong_count(&vivo), 3);
        let g = f.clone();
        assert!(Fina::ptr_eq(&f, &g));
        drop(f);
        assert_eq!(Rc::strong_count(&vivo), 3);
        drop(g);
        assert_eq!(Rc::strong_count(&vivo), 1);
    }

    #[test]
    fn a_fraca_segura_o_bloco_e_nao_os_itens() {
        let vivo = Rc::new(());
        let f: Fina<Rc<()>> = vec![vivo.clone()].into();
        let fraca = Fina::rebaixar(&f);
        drop(f);
        assert_eq!(Rc::strong_count(&vivo), 1);
        drop(fraca);
        let g: Fina<Rc<()>> = vec![vivo.clone()].into();
        drop(Fina::rebaixar(&g));
        assert_eq!(Rc::strong_count(&vivo), 2);
    }

    #[test]
    fn o_inicio_fixo_bate_com_a_forma() {
        for n in [0, 1, 5] {
            assert_eq!(Fina::<u8>::forma(n).1, Fina::<u8>::INICIO);
            assert_eq!(Fina::<String>::forma(n).1, Fina::<String>::INICIO);
            assert_eq!(Fina::<u128>::forma(n).1, Fina::<u128>::INICIO);
        }
    }

    #[test]
    fn mexe_so_quando_e_unica() {
        let mut f: Fina<i32> = vec![1, 2, 3].into();
        Fina::get_mut(&mut f).unwrap()[0] = 9;
        assert_eq!(&*f, &[9, 2, 3]);
        let g = f.clone();
        assert!(Fina::get_mut(&mut f).is_none());
        assert_eq!(g.len(), 3);
        let vazia: Fina<i32> = Vec::new().into();
        assert!(vazia.is_empty());
    }
}
