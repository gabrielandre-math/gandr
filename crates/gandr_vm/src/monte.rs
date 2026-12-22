//! Monte dos objetos: os objetos do programa não têm contagem de
//! referências. Cada máquina guarda os seus num monte e, nos pontos seguros
//! (entre instruções, sem função da biblioteca no meio da pilha do Rust),
//! um coletor marca o que as raízes da máquina alcançam e varre o resto.
//!
//! As coleções (vetores, dicionários, células, funções) continuam com
//! contagem de referências: o coletor só as atravessa para achar objetos.
//! Um objeto varrido solta os campos, e o que só ele segurava sai junto.

use crate::valor::{ClasseRt, Iterador, Molde, Objeto, Valor};
use crate::Txt;
use std::cell::Cell;
use std::collections::HashSet;
use std::ptr::NonNull;
use std::rc::Rc;

/// Referência a um objeto do monte. Copiar não custa nada; o objeto vive
/// enquanto alguma raiz da máquina o alcança.
pub struct Gc(NonNull<Objeto>);

impl Clone for Gc {
    #[inline]
    fn clone(&self) -> Self {
        Gc(self.0)
    }
}

impl std::ops::Deref for Gc {
    type Target = Objeto;
    #[inline]
    fn deref(&self) -> &Objeto {
        // SAFETY: o objeto está no monte enquanto alguma raiz o alcança, e
        // o monte só varre nos pontos seguros.
        unsafe { self.0.as_ref() }
    }
}

impl std::fmt::Debug for Gc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        (**self).fmt(f)
    }
}

impl Gc {
    #[inline]
    pub fn ptr_eq(a: &Gc, b: &Gc) -> bool {
        a.0 == b.0
    }

    #[inline]
    pub fn as_ptr(g: &Gc) -> *const Objeto {
        g.0.as_ptr()
    }

    /// # Safety
    /// `p` tem de ser o endereço de um objeto vivo de um monte.
    #[inline]
    pub unsafe fn de_ptr(p: *const Objeto) -> Gc {
        Gc(NonNull::new_unchecked(p as *mut Objeto))
    }
}

thread_local! {
    static RAIZES_EXTRAS: std::cell::RefCell<Vec<fn(&mut Marcador)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Para quem guarda valores do programa fora da máquina entre uma instrução
/// e outra (os testes registrados pelo testador, por exemplo): `f` marca
/// esses valores em toda coleta desta linha de execução.
pub fn registrar_raizes(f: fn(&mut Marcador)) {
    RAIZES_EXTRAS.with_borrow_mut(|r| {
        if !r.iter().any(|g| std::ptr::fn_addr_eq(*g, f)) {
            r.push(f);
        }
    });
}

pub(crate) fn marcar_extras(m: &mut Marcador) {
    let fs = RAIZES_EXTRAS.with_borrow(|r| r.clone());
    for f in fs {
        f(m);
    }
}

/// Objetos novos que disparam a primeira coleta.
pub const LIMITE_INICIAL: usize = 10_000;

/// Os objetos de uma máquina.
/// O código nativo cria objetos por um ponteiro compartilhado, então o
/// estado fica em células.
pub struct Monte {
    objetos: std::cell::RefCell<Vec<NonNull<Objeto>>>,
    /// Lugares de objetos varridos, para os próximos (a memória fica com o
    /// monte até a máquina acabar).
    livres: std::cell::RefCell<Vec<NonNull<Objeto>>>,
    /// Objetos criados desde a última coleta.
    novos: Cell<usize>,
    limite: Cell<usize>,
}

impl Default for Monte {
    fn default() -> Self {
        Monte {
            objetos: Default::default(),
            livres: Default::default(),
            novos: Cell::new(0),
            limite: Cell::new(LIMITE_INICIAL),
        }
    }
}

impl std::fmt::Debug for Monte {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<monte com {} objetos>", self.tamanho())
    }
}

/// Coletar a cada ponto seguro (para os testes acharem raízes esquecidas).
fn sempre() -> bool {
    use std::sync::OnceLock;
    static S: OnceLock<bool> = OnceLock::new();
    *S.get_or_init(|| std::env::var_os("GANDR_MONTE_SEMPRE").is_some())
}

impl Monte {
    #[inline]
    pub fn alocar(&self, o: Objeto) -> Gc {
        let p = match self.livres.borrow_mut().pop() {
            Some(p) => {
                // SAFETY: o lugar é de um objeto varrido (já desmontado),
                // com a memória de um `Box<Objeto>`.
                unsafe { p.as_ptr().write(o) };
                p
            }
            None => NonNull::from(Box::leak(Box::new(o))),
        };
        self.objetos.borrow_mut().push(p);
        self.novos.set(self.novos.get() + 1);
        Gc(p)
    }

    /// Já criou objetos novos demais desde a última coleta?
    #[inline]
    pub fn hora(&self) -> bool {
        let n = self.novos.get();
        n >= self.limite.get() || (n > 0 && sempre())
    }

    /// Objetos no monte.
    pub fn tamanho(&self) -> usize {
        self.objetos.borrow().len()
    }

    /// Solta os objetos que `marcador` não marcou e desmarca os outros.
    /// Devolve quantos saíram e, com `nomes`, a classe e o endereço de cada
    /// um (o painel de memória usa).
    pub fn varrer(&self, marcador: &Marcador, nomes: bool) -> (usize, Vec<(Txt, usize)>) {
        self.novos.set(0);
        let mut objetos = self.objetos.borrow_mut();
        if marcador.falhou {
            // alguém estava mudando uma coleção: nada sai desta vez
            for p in objetos.iter() {
                // SAFETY: todo ponteiro da lista é de um objeto vivo.
                unsafe { p.as_ref() }.marca.set(false);
            }
            return (0, Vec::new());
        }
        let mut lixo = Vec::new();
        let mut vivos = Vec::with_capacity(objetos.len());
        let mut lista = Vec::new();
        for &p in objetos.iter() {
            // SAFETY: todo ponteiro da lista é de um objeto vivo.
            let o = unsafe { p.as_ref() };
            if o.marca.replace(false) {
                vivos.push(p);
            } else {
                if nomes {
                    lista.push((o.classe.nome.clone(), p.as_ptr() as usize));
                }
                lixo.push(p);
            }
        }
        *objetos = vivos;
        let restam = objetos.len();
        drop(objetos);
        let n = lixo.len();
        for &p in &lixo {
            // SAFETY: o objeto saiu da lista e nenhuma raiz o alcança; os
            // outros lixos que apontam para ele não leem os campos ao sair.
            unsafe { std::ptr::drop_in_place(p.as_ptr()) };
        }
        self.livres.borrow_mut().extend(lixo);
        self.limite.set(LIMITE_INICIAL.max(restam));
        (n, lista)
    }
}

impl Drop for Monte {
    fn drop(&mut self) {
        for p in std::mem::take(self.objetos.get_mut()) {
            // SAFETY: a máquina acabou; o objeto era só deste monte.
            unsafe { drop(Box::from_raw(p.as_ptr())) };
        }
        for p in std::mem::take(self.livres.get_mut()) {
            // SAFETY: lugar já desmontado: só a memória volta.
            unsafe { std::alloc::dealloc(p.as_ptr().cast(), std::alloc::Layout::new::<Objeto>()) };
        }
    }
}

/// Marca os objetos alcançados a partir das raízes.
#[derive(Default)]
pub struct Marcador {
    pendentes: Vec<Valor>,
    vistos: HashSet<usize>,
    classes: Vec<Rc<ClasseRt>>,
    /// Uma coleção estava emprestada para escrita: a varredura não acontece.
    pub falhou: bool,
}

impl Marcador {
    /// Uma raiz (ou um valor alcançado).
    #[inline]
    pub fn valor(&mut self, v: &Valor) {
        match v {
            Valor::Objeto(g) => {
                if !g.marca.replace(true) {
                    self.pendentes.push(v.clone());
                }
            }
            Valor::Vetor(_)
            | Valor::Dicionario(_)
            | Valor::Conjunto(_)
            | Valor::Tupla(_)
            | Valor::Funcao(_)
            | Valor::Celula(_)
            | Valor::Iter(_)
            | Valor::Memo(_)
            | Valor::Nativo(_) => {
                let e = match v {
                    Valor::Nativo(n) => Some(Rc::as_ptr(n) as *const u8 as usize),
                    _ => v.endereco(),
                };
                if let Some(e) = e {
                    if self.vistos.insert(e) {
                        self.pendentes.push(v.clone());
                    }
                }
            }
            Valor::Classe(c) => self.classe(c),
            _ => {}
        }
    }

    pub fn classe(&mut self, c: &Rc<ClasseRt>) {
        if self.vistos.insert(Rc::as_ptr(c) as usize) {
            self.classes.push(c.clone());
        }
    }

    /// Percorre tudo o que as raízes alcançam.
    pub fn concluir(&mut self) {
        loop {
            if let Some(c) = self.classes.pop() {
                self.dentro_da_classe(&c);
                continue;
            }
            let Some(v) = self.pendentes.pop() else {
                break;
            };
            self.dentro(&v);
        }
    }

    fn dentro_da_classe(&mut self, c: &Rc<ClasseRt>) {
        if let Some(p) = &c.pai {
            self.classe(p);
        }
        let valores = c
            .iniciares
            .iter()
            .chain(c.metodos.values())
            .chain(c.obter.values())
            .chain(c.definir.values())
            .chain(c.metodos_estaticos.values())
            .chain(c.vtabela.iter());
        let todos: Vec<Valor> = valores.cloned().collect();
        for v in &todos {
            self.valor(v);
        }
        match c.estaticos.try_borrow() {
            Ok(e) => {
                let e: Vec<Valor> = e.values().cloned().collect();
                for v in &e {
                    self.valor(v);
                }
            }
            Err(_) => self.falhou = true,
        }
        match c.unitarias.try_borrow() {
            Ok(u) => {
                let u: Vec<Valor> = u.iter().flatten().cloned().collect();
                for v in &u {
                    self.valor(v);
                }
            }
            Err(_) => self.falhou = true,
        }
        match c.molde.try_borrow() {
            Ok(m) => {
                if let Molde::Pronto(m) = &*m {
                    let m = m.clone();
                    for v in &m.campos {
                        self.valor(v);
                    }
                }
            }
            Err(_) => self.falhou = true,
        }
        match c.simples.try_borrow() {
            Ok(s) => {
                if let Some(Some(s)) = &*s {
                    let s = s.clone();
                    for (f, _) in &s.guardas {
                        if let crate::valor::FonteCampo::Valor(v) = f {
                            self.valor(v);
                        }
                    }
                }
            }
            Err(_) => self.falhou = true,
        }
    }

    fn dentro(&mut self, v: &Valor) {
        match v {
            Valor::Objeto(g) => {
                self.classe(&g.classe);
                match g.campos.try_borrow() {
                    Ok(cs) => {
                        for x in cs.iter() {
                            self.valor(x);
                        }
                    }
                    Err(_) => self.falhou = true,
                }
            }
            Valor::Vetor(x) => match x.try_borrow() {
                Ok(b) => {
                    for e in b.iter() {
                        self.valor(e);
                    }
                }
                Err(_) => self.falhou = true,
            },
            Valor::Dicionario(x) | Valor::Conjunto(x) => match x.try_borrow() {
                Ok(b) => {
                    for (k, e) in &b.entradas {
                        self.valor(k);
                        self.valor(e);
                    }
                }
                Err(_) => self.falhou = true,
            },
            Valor::Tupla(t) => {
                for e in t.iter() {
                    self.valor(e);
                }
            }
            Valor::Funcao(f) => {
                for c in &f.capturas {
                    self.valor(&Valor::Celula(c.clone()));
                }
            }
            Valor::Celula(c) => match c.try_borrow() {
                Ok(b) => self.valor(&b),
                Err(_) => self.falhou = true,
            },
            Valor::Iter(it) => match it.try_borrow() {
                Ok(b) => match &*b {
                    Iterador::Vetor(x, _) => self.valor(&Valor::Vetor(x.clone())),
                    Iterador::Lista(xs, _) => {
                        for e in xs {
                            self.valor(e);
                        }
                    }
                    Iterador::Objeto(x) => self.valor(x),
                    Iterador::Intervalo(..) | Iterador::Passo(..) => {}
                },
                Err(_) => self.falhou = true,
            },
            Valor::Memo(m) => {
                self.valor(&m.funcao);
                match m.cache.try_borrow() {
                    Ok(b) => {
                        for e in b.values() {
                            self.valor(e);
                        }
                    }
                    Err(_) => self.falhou = true,
                }
            }
            Valor::Nativo(n) => {
                for e in n.valores() {
                    self.valor(&e);
                }
            }
            _ => {}
        }
    }
}
