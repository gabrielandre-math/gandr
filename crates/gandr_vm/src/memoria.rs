//! Memória da máquina: quanto o programa ocupa, liberação sem recursão e o
//! orçamento da pilha do Rust.
//!
//! - **Contagem de bytes.** Esta crate instala um alocador global que
//!   conta os bytes em uso por linha de execução (um `Cell` local à linha,
//!   sem trava) e repassa o trabalho ao alocador do sistema, guardando os
//!   blocos pequenos soltos numa lista por linha para o próximo pedido. A máquina lê a
//!   contagem para aplicar o limite de memória (`Vm::limite_memoria`). Como os
//!   valores do Gandr usam `Rc` e nunca mudam de linha, a conta de uma linha é
//!   a memória dos programas que ela executa.
//! - **Liberação sem recursão.** Uma lista ligada de um milhão de objetos,
//!   liberada de uma vez, faria o `Drop` do Rust descer um milhão de níveis e
//!   estourar a pilha. Objetos (e as coleções que a máquina solta) passam os
//!   filhos para uma fila e são desmontados num laço.
//! - **Pilha do Rust.** Chamadas entre funções Gandr não usam a pilha do Rust,
//!   mas uma função da biblioteca que chama de volta uma função do programa
//!   (`mapear`, `ordenar`, `paraTexto`...) usa. A máquina mede quanto da pilha
//!   já usou e para com E3020 antes de estourar.

use crate::valor::Valor;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};

/// Alocador global que conta os bytes em uso em cada linha de execução.
pub struct Contador;

thread_local! {
    static EM_USO: Cell<isize> = const { Cell::new(0) };
}

#[inline]
fn somar(n: isize) {
    // `Cell<isize>` não tem destrutor: o acesso funciona até o fim da linha.
    let _ = EM_USO.try_with(|c| c.set(c.get().wrapping_add(n)));
}

// Blocos pequenos (até 520 bytes) guardados por linha de execução depois de
// soltos, um monte por tamanho de 16 em 16 bytes: criar e soltar objetos num
// laço passa a pegar e devolver blocos de uma lista local, sem ir ao
// alocador do sistema. Cada bloco vem do sistema com o tamanho cheio da
// classe (e alinhamento 16), então qualquer linha pode guardá-lo ou
// devolvê-lo ao sistema. Cada monte guarda no máximo 2 MB.
const CLASSES: usize = 8;
const GUARDA_BYTES: u32 = 2 << 20;

struct Monte {
    cabeca: Cell<*mut u8>,
    n: Cell<u32>,
}

thread_local! {
    static MONTES: [Monte; CLASSES] = const {
        [const { Monte { cabeca: Cell::new(std::ptr::null_mut()), n: Cell::new(0) } }; CLASSES]
    };
}

/// Tamanho dos blocos da classe `c`: 24, 40, 56... (o alocador do sistema
/// põe 8 bytes de cabeça e arredonda para 16, então esses tamanhos não
/// desperdiçam nada).
#[inline]
const fn tamanho_da_classe(c: usize) -> usize {
    24 + 16 * c
}

#[inline]
fn classe(layout: &Layout) -> Option<usize> {
    let n = layout.size();
    if n == 0 || n > tamanho_da_classe(CLASSES - 1) || layout.align() > 16 {
        return None;
    }
    Some(n.saturating_sub(9) >> 4)
}

#[inline]
fn layout_da_classe(c: usize) -> Layout {
    // alinhamento 16, que o sistema dá a qualquer bloco: sempre válido
    unsafe { Layout::from_size_align_unchecked(tamanho_da_classe(c), 16) }
}

#[inline(never)]
unsafe fn pegar(c: usize) -> *mut u8 {
    let p = MONTES
        .try_with(|m| {
            let m = &m[c];
            let p = m.cabeca.get();
            if !p.is_null() {
                m.cabeca.set(*(p as *mut *mut u8));
                m.n.set(m.n.get() - 1);
            }
            p
        })
        .unwrap_or(std::ptr::null_mut());
    if p.is_null() {
        System.alloc(layout_da_classe(c))
    } else {
        p
    }
}

#[inline(never)]
unsafe fn guardar(c: usize, p: *mut u8) {
    let guardou = MONTES
        .try_with(|m| {
            let m = &m[c];
            let n = m.n.get();
            if n >= GUARDA_BYTES / tamanho_da_classe(c) as u32 {
                return false;
            }
            *(p as *mut *mut u8) = m.cabeca.get();
            m.cabeca.set(p);
            m.n.set(n + 1);
            true
        })
        .unwrap_or(false);
    if !guardou {
        System.dealloc(p, layout_da_classe(c));
    }
}

unsafe impl GlobalAlloc for Contador {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let p = match classe(&layout) {
            Some(c) => pegar(c),
            None => System.alloc(layout),
        };
        if !p.is_null() {
            somar(layout.size() as isize);
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        let p = match classe(&layout) {
            Some(c) => {
                let p = pegar(c);
                if !p.is_null() {
                    std::ptr::write_bytes(p, 0, layout.size());
                }
                p
            }
            None => System.alloc_zeroed(layout),
        };
        if !p.is_null() {
            somar(layout.size() as isize);
        }
        p
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        match classe(&layout) {
            Some(c) => guardar(c, ptr),
            None => System.dealloc(ptr, layout),
        }
        somar(-(layout.size() as isize));
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, novo: usize) -> *mut u8 {
        // Um bloco pequeno é um bloco do sistema com o tamanho da classe:
        // o `realloc` do sistema serve, com os tamanhos arredondados (e
        // pode crescer o bloco no lugar).
        let velho = classe(&layout);
        let nova = Layout::from_size_align(novo, layout.align())
            .ok()
            .and_then(|l| classe(&l));
        let p = match (velho, nova) {
            (Some(a), Some(b)) if a == b => ptr,
            _ => {
                let de = velho.map_or(layout, layout_da_classe);
                let para = nova.map_or(novo, tamanho_da_classe);
                System.realloc(ptr, de, para)
            }
        };
        if !p.is_null() {
            somar(novo as isize - layout.size() as isize);
        }
        p
    }
}

#[global_allocator]
static CONTADOR: Contador = Contador;

/// Bytes alocados e ainda não liberados por esta linha de execução (pode ser
/// negativo quando a linha libera memória que outra alocou).
pub fn bytes_em_uso() -> isize {
    EM_USO.try_with(|c| c.get()).unwrap_or(0)
}

// ----- liberação sem recursão --------------------------------------------------

thread_local! {
    static FILA: RefCell<Vec<Valor>> = const { RefCell::new(Vec::new()) };
    static LIBERANDO: Cell<bool> = const { Cell::new(false) };
}

/// Solta valores sem recursão: se já há um laço de liberação nesta linha, os
/// valores entram na fila dele; senão, este passa a ser o laço.
/// Como [`soltar_todos`], mas deixa o vetor vazio com a memória dele, para
/// ser reaproveitado (os campos de um objeto que sai).
pub(crate) fn soltar_todos_de(valores: &mut Vec<Valor>) {
    let ativo = LIBERANDO.try_with(|l| l.get()).unwrap_or(true);
    if ativo {
        let na_fila = FILA
            .try_with(|f| match f.try_borrow_mut() {
                Ok(mut f) => {
                    f.extend(valores.drain(..));
                    true
                }
                Err(_) => false,
            })
            .unwrap_or(false);
        if !na_fila {
            valores.clear();
        }
        return;
    }
    soltar_todos(std::mem::take(valores));
}

pub(crate) fn soltar_todos(valores: Vec<Valor>) {
    if valores.is_empty() {
        return;
    }
    let ativo = LIBERANDO.try_with(|l| l.get()).unwrap_or(true);
    if ativo {
        let mut sobra = Some(valores);
        let _ = FILA.try_with(|f| {
            if let Ok(mut f) = f.try_borrow_mut() {
                f.extend(sobra.take().unwrap_or_default());
            }
        });
        // Fim da linha de execução (a fila já foi destruída): libera direto.
        drop(sobra);
        return;
    }
    LIBERANDO.with(|l| l.set(true));
    let mut atual = valores;
    loop {
        for v in atual.drain(..) {
            desmontar(v);
        }
        atual = FILA.with(|f| std::mem::take(&mut *f.borrow_mut()));
        if atual.is_empty() {
            break;
        }
    }
    LIBERANDO.with(|l| l.set(false));
}

/// Solta um valor que a máquina deixou de usar (uma variável sobrescrita, a
/// pilha no fim da execução) sem recursão. Valores simples saem direto.
/// Uma coleção que continua com outras referências vira candidata do
/// coletor de ciclos (a contagem caiu para um valor maior que zero).
#[inline]
pub fn soltar(v: Valor) {
    use std::rc::Rc;
    match &v {
        Valor::Vetor(x) if Rc::strong_count(x) == 1 => soltar_todos(vec![v]),
        Valor::Dicionario(x) | Valor::Conjunto(x) if Rc::strong_count(x) == 1 => {
            soltar_todos(vec![v])
        }
        Valor::Tupla(x) if crate::Fina::contagem(x) == 1 => soltar_todos(vec![v]),
        Valor::Celula(x) if Rc::strong_count(x) == 1 => soltar_todos(vec![v]),
        Valor::Vetor(_)
        | Valor::Dicionario(_)
        | Valor::Conjunto(_)
        | Valor::Objeto(_)
        | Valor::Celula(_)
        | Valor::Funcao(_)
        | Valor::Memo(_)
            if !unico(&v) =>
        {
            crate::coletor::candidato(&v);
        }
        _ => {}
    }
}

/// Só esta referência segura o valor?
fn unico(v: &Valor) -> bool {
    use std::rc::Rc;
    match v {
        Valor::Vetor(x) => Rc::strong_count(x) == 1,
        Valor::Dicionario(x) | Valor::Conjunto(x) => Rc::strong_count(x) == 1,
        // objetos ficam com o monte: nunca são soltos por aqui
        Valor::Objeto(_) => false,
        Valor::Celula(x) => Rc::strong_count(x) == 1,
        Valor::Funcao(x) => Rc::strong_count(x) == 1,
        Valor::Memo(x) => Rc::strong_count(x) == 1,
        Valor::Tupla(x) => crate::Fina::contagem(x) == 1,
        Valor::Iter(x) => Rc::strong_count(x) == 1,
        _ => true,
    }
}

/// Tira os filhos de um valor que só esta referência segura e os põe na
/// fila; o valor em si sai vazio, sem descer pela estrutura.
/// Valor que não segura outros: soltá-lo é só liberar a memória dele.
fn simples(v: &Valor) -> bool {
    matches!(
        v,
        Valor::Nulo
            | Valor::Ausente
            | Valor::Logico(_)
            | Valor::Inteiro(_)
            | Valor::Real(_)
            | Valor::Caractere(_)
            | Valor::Texto(_)
    )
}

fn desmontar(v: Valor) {
    use std::rc::Rc;
    if !unico(&v) {
        // Outra referência continua: a contagem cai para mais que zero.
        crate::coletor::candidato(&v);
        return;
    }
    let filhos: Vec<Valor> = match &v {
        Valor::Vetor(x) if Rc::strong_count(x) == 1 => match x.try_borrow_mut() {
            Ok(mut b) => {
                // números, textos e afins saem daqui mesmo, sem passar pela fila
                let mut itens = std::mem::take(&mut *b).into_vec();
                itens.retain(|x| !simples(x));
                itens
            }
            Err(_) => Vec::new(),
        },
        Valor::Dicionario(x) | Valor::Conjunto(x) if Rc::strong_count(x) == 1 => {
            match x.try_borrow_mut() {
                Ok(mut b) => {
                    let d = std::mem::take(&mut *b);
                    // como no vetor: o que é simples sai aqui mesmo
                    d.entradas
                        .into_iter()
                        .flat_map(|(k, v)| [k, v])
                        .filter(|x| !simples(x))
                        .collect()
                }
                Err(_) => Vec::new(),
            }
        }
        Valor::Celula(x) if Rc::strong_count(x) == 1 => match x.try_borrow_mut() {
            Ok(mut b) => vec![std::mem::replace(&mut *b, Valor::Nulo)],
            Err(_) => Vec::new(),
        },
        _ => Vec::new(),
    };
    let mut v = v;
    let mais: Vec<Valor> = match &mut v {
        Valor::Tupla(t) => match crate::Fina::get_mut(t) {
            Some(itens) => itens
                .iter_mut()
                .map(|x| std::mem::replace(x, Valor::Nulo))
                .collect(),
            None => Vec::new(),
        },
        Valor::Funcao(c) => match Rc::get_mut(c) {
            Some(c) => c.capturas.drain(..).map(Valor::Celula).collect(),
            None => Vec::new(),
        },
        _ => Vec::new(),
    };
    // Um objeto único, ao cair aqui, chama o `Drop` dele, que põe os campos
    // na fila (o laço já está ativo).
    drop(v);
    if !filhos.is_empty() || !mais.is_empty() {
        let _ = FILA.try_with(|f| {
            let mut f = f.borrow_mut();
            f.extend(filhos);
            f.extend(mais);
        });
    }
}

// ----- pilha do Rust ---------------------------------------------------------

/// Orçamento padrão da pilha do Rust para a máquina, por linha de execução.
/// Linhas criadas pelo Rust têm 2 MiB (a principal, 8 MiB no Linux e 1 MiB no
/// Windows, por isso a CLI executa numa linha própria); no navegador a
/// pilha inteira tem 1 MiB.
#[cfg(not(target_arch = "wasm32"))]
const ORCAMENTO_PADRAO: usize = 1536 * 1024;
#[cfg(target_arch = "wasm32")]
const ORCAMENTO_PADRAO: usize = 384 * 1024;

thread_local! {
    static ORCAMENTO: Cell<usize> = const { Cell::new(ORCAMENTO_PADRAO) };
}

/// Quanto da pilha do Rust as máquinas criadas nesta linha podem usar. Quem
/// cria uma linha com pilha grande (a CLI usa uma) aumenta o orçamento.
pub fn definir_orcamento_pilha(bytes: usize) {
    ORCAMENTO.with(|o| o.set(bytes));
}

pub(crate) fn orcamento_pilha() -> usize {
    ORCAMENTO.with(|o| o.get())
}

/// Endereço aproximado do topo da pilha do Rust agora.
#[inline(never)]
pub(crate) fn topo_pilha() -> usize {
    let marca = 0u8;
    std::hint::black_box(&marca) as *const u8 as usize
}

thread_local! {
    static BASE: Cell<usize> = const { Cell::new(0) };
}

/// Marca a base da pilha do Rust enquanto existir (só a primeira marca da
/// linha conta: execuções aninhadas medem a partir da mais externa).
pub(crate) struct MarcaPilha {
    dono: bool,
}

impl MarcaPilha {
    pub(crate) fn nova() -> MarcaPilha {
        let dono = BASE.with(|b| {
            if b.get() == 0 {
                b.set(topo_pilha());
                true
            } else {
                false
            }
        });
        MarcaPilha { dono }
    }
}

impl Drop for MarcaPilha {
    fn drop(&mut self) {
        if self.dono {
            BASE.with(|b| b.set(0));
        }
    }
}

/// Bytes da pilha do Rust usados desde a marca mais externa.
pub(crate) fn pilha_usada() -> usize {
    let base = BASE.with(|b| b.get());
    if base == 0 {
        return 0;
    }
    base.saturating_sub(topo_pilha())
}

/// Faz o malloc do glibc guardar a memória liberada em vez de devolvê-la ao
/// sistema a cada pico.
///
/// Um programa que cria e solta muitos objetos sobe e desce o topo do heap
/// sem parar; com os limites padrão (128 KiB) o glibc devolve as páginas ao
/// sistema e as pede de novo logo depois, e cada página pedida de novo é uma
/// falta de página no núcleo. Em `benchmarks/coletor.gandr` isso eram 38 mil
/// faltas e 60 ms de tempo de sistema; com estes limites, 3 mil e 4 ms. A
/// memória guardada fica para o próprio programa reaproveitar.
///
/// Só existe no Linux com glibc; nos outros sistemas não faz nada.
pub fn ajustar_alocador_do_sistema() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        extern "C" {
            fn mallopt(param: i32, valor: i32) -> i32;
        }
        const M_TRIM_THRESHOLD: i32 = -1;
        const M_MMAP_THRESHOLD: i32 = -3;
        // SAFETY: mallopt só muda dois parâmetros do glibc; é chamada uma vez,
        // no começo de `main`, antes de qualquer outra linha existir.
        unsafe {
            mallopt(M_TRIM_THRESHOLD, 64 * 1024 * 1024);
            mallopt(M_MMAP_THRESHOLD, 32 * 1024 * 1024);
        }
    }
}
