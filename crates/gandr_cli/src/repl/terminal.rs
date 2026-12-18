//! Modo cru do terminal (sem eco e sem esperar o Enter), para o editor de
//! linha ler cada tecla.
//!
//! No Linux e no macOS usa `tcgetattr` e `tcsetattr` da biblioteca C, que o
//! próprio Rust já liga ao programa. Em outros sistemas Unix tenta o comando
//! `stty`. No Windows (ou se nada disso funcionar) o modo interativo cai na
//! leitura simples de linhas, sem setas nem histórico na tela.

use std::io::{Read, Write};

use super::editor::{ler_tecla, Acao, Editor};

/// O terminal fica em modo cru enquanto este valor existir.
pub struct ModoCru {
    anterior: Salvo,
}

enum Salvo {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    Termios(Box<termios::Buf>),
    #[cfg(unix)]
    #[allow(dead_code)]
    Stty(String),
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod termios {
    //! A estrutura `termios` tem formatos diferentes no Linux e no macOS;
    //! só os campos que mudamos são lidos, pelas posições de cada sistema.

    #[repr(C, align(8))]
    #[derive(Clone, Copy)]
    pub struct Buf(pub [u8; 256]);

    extern "C" {
        fn tcgetattr(fd: i32, t: *mut Buf) -> i32;
        fn tcsetattr(fd: i32, acao: i32, t: *const Buf) -> i32;
    }

    #[cfg(target_os = "linux")]
    mod formato {
        pub const LFLAG: usize = 12;
        pub const CC: usize = 17;
        pub const VTIME: usize = 5;
        pub const VMIN: usize = 6;
        pub const ICANON: u64 = 0o2;
        pub const ECHO: u64 = 0o10;
        pub const ISIG: u64 = 0o1;
        pub const IEXTEN: u64 = 0o100000;
        pub const LARGURA: usize = 4;
    }

    #[cfg(target_os = "macos")]
    mod formato {
        pub const LFLAG: usize = 24;
        pub const CC: usize = 32;
        pub const VTIME: usize = 17;
        pub const VMIN: usize = 16;
        pub const ICANON: u64 = 0x100;
        pub const ECHO: u64 = 0x8;
        pub const ISIG: u64 = 0x80;
        pub const IEXTEN: u64 = 0x400;
        pub const LARGURA: usize = 8;
    }

    use formato::*;

    fn ler_flag(b: &Buf) -> u64 {
        let mut v = [0u8; 8];
        v[..LARGURA].copy_from_slice(&b.0[LFLAG..LFLAG + LARGURA]);
        u64::from_ne_bytes(v)
    }

    fn gravar_flag(b: &mut Buf, x: u64) {
        let v = x.to_ne_bytes();
        b.0[LFLAG..LFLAG + LARGURA].copy_from_slice(&v[..LARGURA]);
    }

    pub fn obter() -> Option<Buf> {
        let mut b = Buf([0; 256]);
        // SAFETY: o buffer é maior que a `struct termios` dos dois sistemas.
        let r = unsafe { tcgetattr(0, &mut b) };
        (r == 0).then_some(b)
    }

    pub fn definir(b: &Buf) -> bool {
        // SAFETY: `b` veio de `tcgetattr` (com alguns campos mudados).
        unsafe { tcsetattr(0, 0, b) == 0 }
    }

    pub fn cru(original: &Buf) -> Buf {
        let mut b = *original;
        let f = ler_flag(&b) & !(ICANON | ECHO | ISIG | IEXTEN);
        gravar_flag(&mut b, f);
        b.0[CC + VMIN] = 1;
        b.0[CC + VTIME] = 0;
        b
    }
}

impl ModoCru {
    /// Liga o modo cru, se a entrada e a saída forem um terminal.
    pub fn ligar() -> Option<ModoCru> {
        use std::io::IsTerminal;
        if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
            return None;
        }
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        {
            if let Some(orig) = termios::obter() {
                if termios::definir(&termios::cru(&orig)) {
                    return Some(ModoCru {
                        anterior: Salvo::Termios(Box::new(orig)),
                    });
                }
            }
        }
        #[cfg(unix)]
        {
            let salvo = stty(&["-g"])?;
            stty(&["-icanon", "-echo", "-isig", "min", "1", "time", "0"])?;
            return Some(ModoCru {
                anterior: Salvo::Stty(salvo.trim().to_string()),
            });
        }
        #[allow(unreachable_code)]
        None
    }
}

#[cfg(unix)]
fn stty(args: &[&str]) -> Option<String> {
    let tty = std::fs::File::open("/dev/tty").ok()?;
    let saida = std::process::Command::new("stty")
        .args(args)
        .stdin(tty)
        .output()
        .ok()?;
    saida
        .status
        .success()
        .then(|| String::from_utf8_lossy(&saida.stdout).to_string())
}

impl Drop for ModoCru {
    fn drop(&mut self) {
        match &self.anterior {
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            Salvo::Termios(b) => {
                termios::definir(b);
            }
            #[cfg(unix)]
            Salvo::Stty(s) => {
                let _ = stty(&[s]);
            }
            // No Windows `Salvo` não tem variantes; `&Salvo` ainda exige um braço.
            #[cfg(not(unix))]
            _ => {}
        }
    }
}

/// Resultado de ler uma linha.
pub enum Lida {
    Linha(String),
    /// Ctrl+C: a linha (e o bloco que estava sendo escrito) foi descartada.
    Cancelada,
    Fim,
}

/// Lê uma linha com o editor (setas e histórico) em modo cru. `None` se o
/// terminal não aceitar o modo cru; aí quem chamou lê do jeito simples.
pub fn ler_linha_editada(editor: &mut Editor, prompt: &str) -> Option<Lida> {
    let modo = ModoCru::ligar()?;
    let mut saida = std::io::stdout();
    editor.nova_linha();
    let _ = write!(saida, "{}", editor.desenho(prompt));
    let _ = saida.flush();
    let mut entrada = std::io::stdin().lock();
    let mut proximo = || {
        let mut b = [0u8; 1];
        match entrada.read(&mut b) {
            Ok(1) => Some(b[0]),
            _ => None,
        }
    };
    let r = loop {
        let Some(t) = ler_tecla(&mut proximo) else {
            break Lida::Fim;
        };
        match editor.aplicar(t) {
            Acao::Continuar => {}
            Acao::Aceitar(l) => break Lida::Linha(l),
            Acao::Cancelar => {
                let _ = write!(saida, "^C");
                break Lida::Cancelada;
            }
            Acao::Fim => break Lida::Fim,
            Acao::LimparTela => {
                let _ = write!(saida, "\x1b[2J\x1b[H");
            }
        }
        let _ = write!(saida, "{}", editor.desenho(prompt));
        let _ = saida.flush();
    };
    drop(modo);
    let _ = write!(saida, "\r\n");
    let _ = saida.flush();
    Some(r)
}
