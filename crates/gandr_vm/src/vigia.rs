//! A memória do computador (ou do navegador) como limite do programa.
//!
//! O Gandr não corta o programa num tamanho fixo: ele usa o que a máquina
//! tiver. Perto do fim, em vez de o sistema travar ou matar o processo sem
//! explicação, o programa para com E3023, na linha em que estava. Três peças:
//!
//! - **[`Vigia`]**: enquanto um programa roda, uma linha de execução olha de
//!   tempos em tempos quanto o sistema ainda tem livre e, abaixo da reserva,
//!   liga [`FALTA`], que a máquina e o código nativo conferem junto com o
//!   pedido de parada. O laço do programa não paga nada por isso.
//! - **[`ha_espaco`]**: antes de um pedido grande de uma vez (dobrar um vetor
//!   de 1 GiB, juntar dois textos enormes), pergunta se ele cabe.
//! - **WebAssembly**: não há outra linha para vigiar, então a máquina tenta um
//!   bloco de folga a cada 64 MiB que o programa cresce.

use std::sync::atomic::{AtomicBool, Ordering};

/// O sistema está quase sem memória. Quem trata (a máquina) desliga.
pub static FALTA: AtomicBool = AtomicBool::new(false);

/// Pedidos menores que isto não são conferidos um a um.
pub const PEDIDO_GRANDE: usize = 32 << 20;

/// Abaixo disto o programa não é o culpado pela falta de memória.
pub(crate) const USO_MINIMO: usize = 64 << 20;

/// Cabe mais um bloco de `bytes`? Pedidos pequenos sempre cabem; os grandes
/// são comparados com a memória livre e pedidos de verdade ao alocador.
pub fn ha_espaco(bytes: usize) -> bool {
    if bytes < PEDIDO_GRANDE {
        return true;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(m) = sistema::medir() {
        if (bytes as u64).saturating_add(m.reserva() / 2) > m.livre {
            return false;
        }
    }
    let mut prova: Vec<u8> = Vec::new();
    prova.try_reserve_exact(bytes).is_ok()
}

#[cfg(target_arch = "wasm32")]
mod folga {
    use std::cell::Cell;

    const PASSO: isize = 64 << 20;
    thread_local! {
        static PROXIMA: Cell<isize> = const { Cell::new(PASSO) };
    }

    /// A cada 64 MiB a mais em uso, tenta um bloco de folga; sem ele, falta
    /// memória e é hora de parar enquanto ainda dá para explicar.
    pub fn acabou() -> bool {
        let uso = crate::memoria::bytes_em_uso();
        PROXIMA.with(|p| {
            if uso < p.get() {
                if uso + 2 * PASSO < p.get() {
                    p.set(uso + PASSO);
                }
                return false;
            }
            p.set(uso + PASSO);
            !super::ha_espaco(super::PEDIDO_GRANDE)
        })
    }
}
#[cfg(target_arch = "wasm32")]
pub(crate) use folga::acabou;

#[cfg(not(target_arch = "wasm32"))]
pub use linha::Vigia;

#[cfg(not(target_arch = "wasm32"))]
mod linha {
    use super::{sistema, FALTA};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Condvar, Mutex};
    use std::time::Duration;

    const ESPERA: Duration = Duration::from_millis(40);
    const ESPERA_PERTO: Duration = Duration::from_millis(5);

    /// Vigia a memória livre do sistema enquanto existir.
    pub struct Vigia {
        fim: Arc<(Mutex<bool>, Condvar)>,
    }

    impl Vigia {
        /// Começa a vigiar. `parada` é o sinal que as máquinas desta linha
        /// conferem (o botão Parar do app); ele também é ligado na falta.
        pub fn nova() -> Vigia {
            Vigia::com_parada(crate::parada_da_linha())
        }

        pub fn com_parada(parada: Option<Arc<AtomicBool>>) -> Vigia {
            FALTA.store(false, Ordering::Relaxed);
            let fim = Arc::new((Mutex::new(false), Condvar::new()));
            let f = fim.clone();
            // sem linha para vigiar, o programa roda do mesmo jeito
            let _ = std::thread::Builder::new()
                .name("gandr-memoria".into())
                .stack_size(64 * 1024)
                .spawn(move || vigiar(&f, parada.as_deref()));
            Vigia { fim }
        }
    }

    impl Drop for Vigia {
        fn drop(&mut self) {
            if let Ok(mut acabou) = self.fim.0.lock() {
                *acabou = true;
            }
            self.fim.1.notify_all();
        }
    }

    fn vigiar(fim: &(Mutex<bool>, Condvar), parada: Option<&AtomicBool>) {
        let mut espera = ESPERA;
        loop {
            let Ok(acabou) = fim.0.lock() else { return };
            match fim.1.wait_timeout_while(acabou, espera, |a| !*a) {
                Ok((acabou, _)) if !*acabou => {}
                _ => return,
            }
            let Some(m) = sistema::medir() else { return };
            if m.livre < m.reserva() {
                FALTA.store(true, Ordering::Relaxed);
                if let Some(p) = parada {
                    p.store(true, Ordering::Relaxed);
                }
            }
            espera = if m.livre < 4 * m.reserva() {
                ESPERA_PERTO
            } else {
                ESPERA
            };
        }
    }
}

/// Quanta memória o sistema tem e quanta ainda pode dar ao programa.
#[cfg(not(target_arch = "wasm32"))]
pub mod sistema {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Memoria {
        pub total: u64,
        pub livre: u64,
    }

    impl Memoria {
        /// O que fica para o sistema e para a mensagem de erro: 5% da
        /// memória, entre 256 MiB e 1 GiB. `GANDR_RESERVA_MEMORIA` (em MiB)
        /// troca a conta: os testes usam para não encher a máquina.
        pub fn reserva(&self) -> u64 {
            static ESCOLHIDA: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
            ESCOLHIDA
                .get_or_init(|| {
                    let v = std::env::var("GANDR_RESERVA_MEMORIA").ok()?;
                    v.parse::<u64>().ok().map(|m| m << 20)
                })
                .unwrap_or_else(|| (self.total / 20).clamp(256 << 20, 1 << 30))
        }
    }

    /// `None` num sistema que não diz.
    pub fn medir() -> Option<Memoria> {
        imp::medir()
    }

    #[cfg(target_os = "linux")]
    mod imp {
        use super::Memoria;
        use std::path::{Path, PathBuf};
        use std::sync::OnceLock;

        pub fn medir() -> Option<Memoria> {
            let texto = std::fs::read_to_string("/proc/meminfo").ok()?;
            let m = de_meminfo(&texto)?;
            // dentro de um contêiner, o limite dele vale se for menor
            Some(match grupo() {
                Some(g) if g.livre < m.livre => g,
                _ => m,
            })
        }

        pub fn de_meminfo(texto: &str) -> Option<Memoria> {
            let campo = |nome: &str| {
                texto
                    .lines()
                    .find_map(|l| l.strip_prefix(nome))
                    .and_then(|r| r.trim().trim_end_matches(" kB").trim().parse::<u64>().ok())
                    .map(|k| k * 1024)
            };
            Some(Memoria {
                total: campo("MemTotal:")?,
                livre: campo("MemAvailable:")?,
            })
        }

        /// Um grupo de controle com limite de memória: os arquivos do limite,
        /// do uso e das estatísticas (cgroup v1 e v2).
        struct Grupo {
            total: u64,
            uso: PathBuf,
            estatisticas: PathBuf,
            /// O campo das páginas de arquivo que o núcleo solta quando precisa.
            solta: &'static str,
        }

        /// Os grupos deste processo que têm limite, do mais próximo à raiz.
        fn grupos() -> &'static [Grupo] {
            static GRUPOS: OnceLock<Vec<Grupo>> = OnceLock::new();
            GRUPOS.get_or_init(|| {
                let texto = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
                let mut v = Vec::new();
                for linha in texto.lines() {
                    let mut partes = linha.splitn(3, ':').skip(1);
                    let (Some(quais), Some(caminho)) = (partes.next(), partes.next()) else {
                        continue;
                    };
                    let (base, limite, uso, solta) = if quais.is_empty() {
                        let b = "/sys/fs/cgroup";
                        (b, "memory.max", "memory.current", "inactive_file ")
                    } else if quais.split(',').any(|q| q == "memory") {
                        (
                            "/sys/fs/cgroup/memory",
                            "memory.limit_in_bytes",
                            "memory.usage_in_bytes",
                            "total_inactive_file ",
                        )
                    } else {
                        continue;
                    };
                    for pasta in Path::new(caminho).ancestors() {
                        let resto = pasta.strip_prefix("/").unwrap_or(pasta);
                        let dir = Path::new(base).join(resto);
                        // sem limite, o v2 diz "max" e o v1 um número enorme
                        if let Some(total) = numero(&dir.join(limite)).filter(|t| *t < 1 << 60) {
                            v.push(Grupo {
                                total,
                                uso: dir.join(uso),
                                estatisticas: dir.join("memory.stat"),
                                solta,
                            });
                        }
                    }
                }
                v
            })
        }

        fn numero(p: &Path) -> Option<u64> {
            std::fs::read_to_string(p).ok()?.trim().parse().ok()
        }

        /// O grupo com menos memória livre.
        fn grupo() -> Option<Memoria> {
            grupos()
                .iter()
                .filter_map(|g| {
                    let solta = std::fs::read_to_string(&g.estatisticas)
                        .ok()
                        .and_then(|t| {
                            t.lines()
                                .find_map(|l| l.strip_prefix(g.solta)?.trim().parse().ok())
                        })
                        .unwrap_or(0);
                    let usada = numero(&g.uso)?.saturating_sub(solta);
                    Some(Memoria {
                        total: g.total,
                        livre: g.total.saturating_sub(usada),
                    })
                })
                .min_by_key(|m| m.livre)
        }
    }

    #[cfg(target_os = "macos")]
    mod imp {
        use super::Memoria;
        use std::ffi::{c_char, c_int, c_void, CStr};

        extern "C" {
            fn sysctlbyname(
                nome: *const c_char,
                valor: *mut c_void,
                tamanho: *mut usize,
                novo: *mut c_void,
                tamanho_novo: usize,
            ) -> c_int;
        }

        fn ler<T: Default>(nome: &CStr) -> Option<T> {
            let mut v = T::default();
            let mut n = std::mem::size_of::<T>();
            // SAFETY: `v` tem `n` bytes, e o `sysctlbyname` escreve no máximo
            // isso; não muda nada no sistema (sem valor novo).
            let r = unsafe {
                sysctlbyname(
                    nome.as_ptr(),
                    &mut v as *mut T as *mut c_void,
                    &mut n,
                    std::ptr::null_mut(),
                    0,
                )
            };
            (r == 0 && n == std::mem::size_of::<T>()).then_some(v)
        }

        pub fn medir() -> Option<Memoria> {
            let total: u64 = ler(c"hw.memsize")?;
            // a porcentagem livre que o próprio sistema usa para a pressão de
            // memória (conta o que ele pode soltar ou comprimir)
            let nivel: c_int = ler(c"kern.memorystatus_level")?;
            Some(Memoria {
                total,
                livre: total / 100 * nivel.clamp(0, 100) as u64,
            })
        }
    }

    #[cfg(windows)]
    mod imp {
        use super::Memoria;

        #[repr(C)]
        struct Situacao {
            tamanho: u32,
            carga: u32,
            total_fisica: u64,
            livre_fisica: u64,
            total_paginacao: u64,
            livre_paginacao: u64,
            total_virtual: u64,
            livre_virtual: u64,
            livre_estendida: u64,
        }

        #[link(name = "kernel32")]
        extern "system" {
            fn GlobalMemoryStatusEx(s: *mut Situacao) -> i32;
        }

        pub fn medir() -> Option<Memoria> {
            // SAFETY: a estrutura só tem números, então zerada é válida.
            let mut s: Situacao = unsafe { std::mem::zeroed() };
            s.tamanho = std::mem::size_of::<Situacao>() as u32;
            // SAFETY: `s` tem o formato do MEMORYSTATUSEX e o tamanho dela.
            if unsafe { GlobalMemoryStatusEx(&mut s) } == 0 {
                return None;
            }
            Some(Memoria {
                total: s.total_fisica,
                // o Windows recusa memória além do arquivo de paginação
                livre: s.livre_fisica.min(s.livre_paginacao),
            })
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    mod imp {
        pub fn medir() -> Option<super::Memoria> {
            None
        }
    }

    #[cfg(test)]
    mod testes {
        use super::*;

        #[test]
        fn o_sistema_diz_quanto_tem() {
            let m = medir().expect("este sistema informa a memória");
            assert!(m.total > 256 << 20, "{m:?}");
            assert!(m.livre > 0 && m.livre <= m.total, "{m:?}");
            assert!((256 << 20..=1 << 30).contains(&m.reserva()));
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn le_o_meminfo() {
            let m = imp::de_meminfo(
                "MemTotal:       16303428 kB\nMemFree:  1 kB\nMemAvailable:    8000 kB\n",
            );
            assert_eq!(
                m,
                Some(Memoria {
                    total: 16303428 * 1024,
                    livre: 8000 * 1024
                })
            );
        }
    }
}

/// Desliga [`FALTA`] e diz se estava ligada.
pub(crate) fn tomar_falta() -> bool {
    FALTA.load(Ordering::Relaxed) && FALTA.swap(false, Ordering::Relaxed)
}
