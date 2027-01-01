//! O que mais de uma suíte usa.

use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU16, Ordering};

/// Uma porta livre, diferente a cada chamada e fora da faixa que o sistema
/// distribui para a porta 0. Nessa faixa, a porta que um teste acabou de soltar
/// ia para outro que rodava na mesma hora, e um se conectava no servidor do outro.
///
/// Um teste que abre um processo nessa hora fica por um instante com uma cópia
/// do ouvinte daqui, e quem se conecta nela cai logo depois. Por isso a porta só
/// sai quando ninguém mais atende.
pub fn porta_livre() -> u16 {
    static PROXIMA: AtomicU16 = AtomicU16::new(0);
    let base = 15000 + (std::process::id() % 15000) as u16;
    loop {
        let porta = base + PROXIMA.fetch_add(1, Ordering::Relaxed);
        if TcpListener::bind(("127.0.0.1", porta)).is_err() {
            continue;
        }
        #[cfg(unix)]
        while TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        return porta;
    }
}
