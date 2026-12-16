//! Relógio e semente do aleatório.
//!
//! No computador vêm do sistema operacional. No navegador
//! (`wasm32-unknown-unknown`) a biblioteca padrão do Rust não tem relógio e
//! entra em pânico ao pedir a hora, então o editor web informa a hora e a
//! semente antes de cada execução (`definir_agora_ms` e `definir_semente`).
//! Lá, `tempo.dormir` só adianta o relógio, sem esperar de verdade.

/// Momento de referência para medir o tempo decorrido.
#[cfg(not(target_arch = "wasm32"))]
pub type Instante = std::time::Instant;

/// Segundos desde 1970-01-01 (UTC).
#[cfg(not(target_arch = "wasm32"))]
pub fn agora_segundos() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

/// Espalha os bits de uma semente (splitmix64), para sementes vizinhas darem
/// sequências bem diferentes. O editor web e o app de computador misturam a
/// semente pedida do mesmo jeito, e por isso a mesma semente dá os mesmos
/// números nos dois.
pub fn misturar(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    static SEMENTE_FIXA: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// Fixa a semente das próximas máquinas criadas nesta thread (`None` volta
/// ao relógio do sistema). O app de computador usa isto para os testes de
/// exercício, que rodam com a semente 12345 como no navegador.
#[cfg(not(target_arch = "wasm32"))]
pub fn fixar_semente(semente: Option<u64>) {
    SEMENTE_FIXA.with(|s| s.set(semente.map(misturar)));
}

/// Semente inicial do gerador de números aleatórios.
#[cfg(not(target_arch = "wasm32"))]
pub fn semente() -> u64 {
    if let Some(s) = SEMENTE_FIXA.with(|s| s.get()) {
        return s;
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15)
}

/// Pausa a execução por `ms` milissegundos.
#[cfg(not(target_arch = "wasm32"))]
pub fn dormir(ms: u64) {
    std::thread::sleep(std::time::Duration::from_millis(ms));
}

#[cfg(target_arch = "wasm32")]
mod navegador {
    use std::sync::atomic::{AtomicU64, Ordering};

    /// Milissegundos desde 1970 (bits de um f64), informados pela página.
    static AGORA_MS: AtomicU64 = AtomicU64::new(0);
    static SEMENTE: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

    pub fn agora_ms() -> f64 {
        f64::from_bits(AGORA_MS.load(Ordering::Relaxed))
    }

    /// A página informa a hora (em milissegundos desde 1970).
    pub fn definir_agora_ms(ms: f64) {
        AGORA_MS.store(ms.to_bits(), Ordering::Relaxed);
    }

    /// A página informa a semente do aleatório da próxima máquina criada.
    pub fn definir_semente(s: u64) {
        SEMENTE.store(s, Ordering::Relaxed);
    }

    pub fn semente() -> u64 {
        SEMENTE.load(Ordering::Relaxed)
    }

    /// Momento de referência: a hora informada pela página.
    #[derive(Debug, Clone, Copy)]
    pub struct Instante(f64);

    impl Instante {
        pub fn now() -> Instante {
            Instante(agora_ms())
        }

        pub fn elapsed(&self) -> std::time::Duration {
            std::time::Duration::from_secs_f64(((agora_ms() - self.0) / 1000.0).max(0.0))
        }
    }

    pub fn agora_segundos() -> f64 {
        agora_ms() / 1000.0
    }

    /// Sem esperar: só adianta o relógio.
    pub fn dormir(ms: u64) {
        definir_agora_ms(agora_ms() + ms as f64);
    }
}

#[cfg(target_arch = "wasm32")]
pub use navegador::{agora_segundos, definir_agora_ms, definir_semente, dormir, semente, Instante};
