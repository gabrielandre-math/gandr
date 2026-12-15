//! Rede e bytes aleatórios seguros, vistos pela máquina.
//!
//! O módulo `rede` da biblioteca (cliente HTTP, `rede.conectar`, `rede.ouvir`)
//! e o módulo `cripto` (números aleatórios seguros) pedem tudo ao
//! [`Ambiente`](crate::Ambiente), nunca direto ao sistema operacional. As
//! funções daqui são o comportamento padrão (a rede e o `/dev/urandom` de
//! verdade); o ambiente isolado do corretor e dos testes recusa a rede
//! (`rede_permitida` falso) e devolve bytes "aleatórios" fixos, tirados da
//! semente, para a mesma execução dar sempre o mesmo resultado.

use crate::{ErroExec, Resultado};
use std::io::{Read, Write};
use std::time::Duration;

/// Erro E3085: a operação de rede falhou.
pub fn erro_rede(o_que: &str, motivo: &str) -> ErroExec {
    ErroExec::novo("E3085", format!("{o_que}: {motivo}")).sugerindo(
        "confira o endereço e a porta, se o servidor está rodando e se há conexão com a rede",
    )
}

/// O motivo de um erro de entrada e saída, em português.
pub fn motivo_rede(e: &std::io::Error) -> String {
    use std::io::ErrorKind::*;
    match e.kind() {
        ConnectionRefused => "a conexão foi recusada (não há servidor ouvindo nessa porta)".into(),
        ConnectionReset => "o outro lado fechou a conexão de repente".into(),
        ConnectionAborted => "a conexão foi interrompida".into(),
        NotConnected => "a conexão não está aberta".into(),
        AddrInUse => "a porta já está em uso por outro programa".into(),
        AddrNotAvailable => "o endereço não existe nesta máquina".into(),
        TimedOut | WouldBlock => "o tempo limite acabou antes da resposta".into(),
        BrokenPipe => "o outro lado já fechou a conexão".into(),
        PermissionDenied => {
            "o sistema não deu permissão (portas abaixo de 1024 pedem administrador)".into()
        }
        Unsupported => "a rede não está disponível neste ambiente".into(),
        UnexpectedEof => "a conexão terminou antes do esperado".into(),
        _ => gandr_diagnosticos::erro_sistema(e),
    }
}

/// Uma conexão TCP aberta: ler, escrever, fechar.
pub trait ConexaoTcp {
    /// Lê até `buf.len()` bytes; 0 quer dizer que o outro lado fechou.
    fn ler(&mut self, buf: &mut [u8]) -> std::io::Result<usize>;
    fn escrever(&mut self, dados: &[u8]) -> std::io::Result<()>;
    /// Tempo máximo de espera em cada leitura e escrita (`None`: sem limite).
    fn tempo_limite(&mut self, ms: Option<u64>) -> std::io::Result<()>;
    /// Fecha os dois sentidos da conexão.
    fn fechar(&mut self);
    /// "endereço:porta" do outro lado.
    fn remoto(&self) -> String;
    /// "endereço:porta" deste lado.
    fn local(&self) -> String;
}

/// Um servidor TCP ouvindo uma porta.
pub trait ServidorTcp {
    /// Espera a próxima conexão.
    fn aceitar(&mut self) -> Resultado<Box<dyn ConexaoTcp>>;
    /// A porta ouvida (útil quando se pede a porta 0, que o sistema escolhe).
    fn porta(&self) -> u16;
}

struct TcpStd(std::net::TcpStream);

impl ConexaoTcp for TcpStd {
    fn ler(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.read(buf)
    }
    fn escrever(&mut self, dados: &[u8]) -> std::io::Result<()> {
        self.0.write_all(dados)?;
        self.0.flush()
    }
    fn tempo_limite(&mut self, ms: Option<u64>) -> std::io::Result<()> {
        let d = ms.map(|m| Duration::from_millis(m.max(1)));
        self.0.set_read_timeout(d)?;
        self.0.set_write_timeout(d)
    }
    fn fechar(&mut self) {
        let _ = self.0.shutdown(std::net::Shutdown::Both);
    }
    fn remoto(&self) -> String {
        self.0
            .peer_addr()
            .map(|a| a.to_string())
            .unwrap_or_default()
    }
    fn local(&self) -> String {
        self.0
            .local_addr()
            .map(|a| a.to_string())
            .unwrap_or_default()
    }
}

struct ServidorStd(std::net::TcpListener);

impl ServidorTcp for ServidorStd {
    fn aceitar(&mut self) -> Resultado<Box<dyn ConexaoTcp>> {
        let (s, _) = self
            .0
            .accept()
            .map_err(|e| erro_rede("não consegui aceitar a conexão", &motivo_rede(&e)))?;
        Ok(Box::new(TcpStd(s)))
    }
    fn porta(&self) -> u16 {
        self.0.local_addr().map(|a| a.port()).unwrap_or(0)
    }
}

/// Conecta a `host:porta` de verdade, com tempo limite para conectar.
pub fn conectar_no_sistema(
    host: &str,
    porta: u16,
    tempo_ms: Option<u64>,
) -> Resultado<Box<dyn ConexaoTcp>> {
    use std::net::ToSocketAddrs;
    let o_que = format!("não consegui conectar a {host}:{porta}");
    if cfg!(target_arch = "wasm32") {
        return Err(erro_rede(
            &o_que,
            "a rede não está disponível neste ambiente",
        ));
    }
    let enderecos: Vec<_> = (host, porta)
        .to_socket_addrs()
        .map_err(|_| {
            erro_rede(
                &o_que,
                &format!("não encontrei o endereço do servidor \"{host}\""),
            )
        })?
        .collect();
    let mut ultimo = None;
    for e in &enderecos {
        let r = match tempo_ms {
            Some(ms) => std::net::TcpStream::connect_timeout(e, Duration::from_millis(ms.max(1))),
            None => std::net::TcpStream::connect(e),
        };
        match r {
            Ok(s) => {
                let _ = s.set_nodelay(true);
                return Ok(Box::new(TcpStd(s)));
            }
            Err(e) => ultimo = Some(e),
        }
    }
    Err(match ultimo {
        Some(e) => erro_rede(&o_que, &motivo_rede(&e)),
        None => erro_rede(
            &o_que,
            &format!("não encontrei o endereço do servidor \"{host}\""),
        ),
    })
}

/// Abre um servidor de verdade em `endereco:porta`.
pub fn ouvir_no_sistema(endereco: &str, porta: u16) -> Resultado<Box<dyn ServidorTcp>> {
    let o_que = format!("não consegui ouvir a porta {porta}");
    if cfg!(target_arch = "wasm32") {
        return Err(erro_rede(
            &o_que,
            "a rede não está disponível neste ambiente",
        ));
    }
    let l = std::net::TcpListener::bind((endereco, porta))
        .map_err(|e| erro_rede(&o_que, &motivo_rede(&e)))?;
    Ok(Box::new(ServidorStd(l)))
}

/// `n` bytes do gerador seguro do sistema: `/dev/urandom` onde existir. Sem
/// ele, usa as chaves aleatórias que a biblioteca do Rust pede ao sistema
/// para as tabelas de dispersão (mais fraco, mas imprevisível).
pub fn bytes_do_sistema(n: usize) -> Vec<u8> {
    if !cfg!(target_arch = "wasm32") {
        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            let mut v = vec![0u8; n];
            if f.read_exact(&mut v).is_ok() {
                return v;
            }
        }
    }
    use std::hash::{BuildHasher, Hasher};
    let mut v = Vec::with_capacity(n + 8);
    let mut i: u64 = 0;
    while v.len() < n {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(i);
        h.write_u128(crate::relogio::semente() as u128);
        v.extend_from_slice(&h.finish().to_le_bytes());
        i += 1;
    }
    v.truncate(n);
    v
}

/// `n` bytes fixos tirados da semente (splitmix64): o ambiente isolado usa
/// estes no lugar dos seguros, para a execução ser reproduzível.
pub fn bytes_da_semente(semente: u64, contador: &mut u64, n: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(n + 8);
    while v.len() < n {
        *contador = contador.wrapping_add(1);
        let mut z = semente.wrapping_add(contador.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        v.extend_from_slice(&z.to_le_bytes());
    }
    v.truncate(n);
    v
}
