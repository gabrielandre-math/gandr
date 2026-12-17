//! Correção num processo à parte, com limites que o sistema operacional
//! impõe, além da caixa de areia do próprio Gandr.
//!
//! No Linux e no macOS o processo sobe por `sh -c 'ulimit ...; exec ...'`:
//! `ulimit -t` limita o tempo de processador (o sistema manda SIGXCPU ao
//! passar) e `ulimit -v`, a memória (só o Linux aplica; no macOS fica de
//! fora sem erro). Em todo sistema, o servidor encerra o processo que passa
//! do tempo de relógio. No Windows só vale o tempo de relógio.

use crate::config::CorrecaoConfig;
use std::ffi::OsString;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Como terminou um processo isolado que não saiu bem.
#[derive(Debug, Clone, PartialEq)]
pub enum Parou {
    /// Passou do tempo de relógio e foi encerrado.
    Tempo(u64),
    /// Passou do tempo de processador.
    Processador(u64),
    /// Passou da memória.
    Memoria(u64),
    /// Saiu com erro (a saída de erros, cortada).
    Erro(String),
}

impl Parou {
    /// A frase para o aluno e para o painel.
    pub fn frase(&self) -> String {
        match self {
            Parou::Tempo(s) => format!(
                "a correção passou de {s} s e foi encerrada; confira se algum laço nunca termina"
            ),
            Parou::Processador(s) => format!(
                "a correção passou de {s} s de processador e foi encerrada; confira se algum laço nunca termina"
            ),
            Parou::Memoria(mb) => format!(
                "a correção passou de {mb} MB de memória e foi encerrada; confira se alguma lista cresce sem parar"
            ),
            Parou::Erro(e) => format!("a correção não terminou: {e}"),
        }
    }
}

/// O texto que o `sh` roda: os limites e depois o programa no lugar dele.
pub fn script(c: &CorrecaoConfig) -> String {
    format!(
        "ulimit -t {} 2>/dev/null; ulimit -v {} 2>/dev/null; exec \"$0\" \"$@\"",
        c.cpu_segundos,
        c.memoria_mb.saturating_mul(1024)
    )
}

/// Roda `programa args` com os limites e devolve a saída padrão.
pub fn rodar(programa: &Path, args: &[OsString], c: &CorrecaoConfig) -> Result<String, Parou> {
    let mut cmd = if cfg!(unix) {
        let mut k = Command::new("sh");
        k.arg("-c").arg(script(c)).arg(programa).args(args);
        k
    } else {
        let mut k = Command::new(programa);
        k.args(args);
        k
    };
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    let mut filho = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Parou::Erro(format!("não consegui abrir o processo da correção: {e}")))?;
    let mut saida = filho.stdout.take();
    let mut erros = filho.stderr.take();
    let leitor = std::thread::spawn(move || {
        let mut s = Vec::new();
        if let Some(o) = saida.as_mut() {
            let _ = o.read_to_end(&mut s);
        }
        s
    });
    let leitor_de_erros = std::thread::spawn(move || {
        let mut s = Vec::new();
        if let Some(o) = erros.as_mut() {
            let _ = o.take(64 * 1024).read_to_end(&mut s);
        }
        s
    });
    let prazo = Instant::now() + Duration::from_secs(c.tempo_segundos);
    let status = loop {
        match filho.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) if Instant::now() >= prazo => {
                encerrar(&mut filho);
                let _ = leitor.join();
                let _ = leitor_de_erros.join();
                return Err(Parou::Tempo(c.tempo_segundos));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(e) => return Err(Parou::Erro(e.to_string())),
        }
    };
    let saida = leitor.join().unwrap_or_default();
    let erros = String::from_utf8_lossy(&leitor_de_erros.join().unwrap_or_default()).into_owned();
    if status.success() {
        return Ok(String::from_utf8_lossy(&saida).into_owned());
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        match status.signal() {
            // SIGXCPU (24 no Linux e no macOS) e SIGKILL do limite rígido
            Some(24) => return Err(Parou::Processador(c.cpu_segundos)),
            Some(9) => return Err(Parou::Processador(c.cpu_segundos)),
            Some(6) if erros.contains("memory allocation") => {
                return Err(Parou::Memoria(c.memoria_mb))
            }
            _ => {}
        }
    }
    if erros.contains("memory allocation") || erros.contains("out of memory") {
        return Err(Parou::Memoria(c.memoria_mb));
    }
    let resumo: String = erros.trim().chars().take(400).collect();
    Err(Parou::Erro(if resumo.is_empty() {
        format!("o processo saiu com {status}")
    } else {
        resumo
    }))
}

/// Encerra o processo e o que ele abriu (no Unix, o grupo inteiro).
fn encerrar(filho: &mut std::process::Child) {
    #[cfg(unix)]
    {
        let _ = Command::new("kill")
            .args(["-KILL", "--", &format!("-{}", filho.id())])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let _ = filho.kill();
    let _ = filho.wait();
}

#[cfg(all(test, unix))]
mod testes {
    use super::*;

    fn limites(cpu: u64, tempo: u64) -> CorrecaoConfig {
        CorrecaoConfig {
            isolar: true,
            cpu_segundos: cpu,
            memoria_mb: 512,
            tempo_segundos: tempo,
        }
    }

    fn sh(script: &str, c: &CorrecaoConfig) -> Result<String, Parou> {
        rodar(Path::new("/bin/sh"), &["-c".into(), script.into()], c)
    }

    #[test]
    fn devolve_a_saida() {
        assert_eq!(sh("echo ok", &limites(5, 5)).unwrap(), "ok\n");
        match sh("echo ruim >&2; exit 3", &limites(5, 5)) {
            Err(Parou::Erro(e)) => assert_eq!(e, "ruim"),
            outro => panic!("{outro:?}"),
        }
    }

    #[test]
    fn encerra_quem_passa_do_relogio() {
        let inicio = Instant::now();
        assert_eq!(sh("sleep 30", &limites(5, 1)), Err(Parou::Tempo(1)));
        assert!(inicio.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn o_sistema_corta_o_processador() {
        let r = sh("while :; do :; done", &limites(1, 20));
        assert_eq!(r, Err(Parou::Processador(1)));
        assert!(Parou::Processador(1).frase().contains("1 s de processador"));
    }
}
