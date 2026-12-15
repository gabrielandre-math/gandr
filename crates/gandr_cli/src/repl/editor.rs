//! Editor de linha mínimo do modo interativo: setas, início e fim, apagar,
//! histórico com as setas para cima e para baixo.
//!
//! A parte que decide o que cada tecla faz não toca no terminal: recebe
//! teclas e devolve o estado, para poder ser testada. Quem desenha a linha e
//! liga o modo cru do terminal é [`super::terminal`].

/// Uma tecla já decodificada dos bytes do terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tecla {
    Caractere(char),
    Enter,
    Apagar,
    ApagarDepois,
    Esquerda,
    Direita,
    Cima,
    Baixo,
    Inicio,
    Fim,
    /// Ctrl+C: desiste da linha.
    Cancelar,
    /// Ctrl+D: fim da entrada (só numa linha vazia).
    FimDaEntrada,
    /// Ctrl+U: apaga do começo até o cursor.
    ApagarAteInicio,
    /// Ctrl+K: apaga do cursor até o fim.
    ApagarAteFim,
    /// Ctrl+L: limpa a tela.
    LimparTela,
    Tab,
    Desconhecida,
}

/// Lê uma tecla a partir dos bytes que o terminal manda. `None` quando a
/// entrada acabou.
pub fn ler_tecla(proximo: &mut dyn FnMut() -> Option<u8>) -> Option<Tecla> {
    let b = proximo()?;
    Some(match b {
        b'\r' | b'\n' => Tecla::Enter,
        0x7f | 0x08 => Tecla::Apagar,
        0x01 => Tecla::Inicio,
        0x05 => Tecla::Fim,
        0x02 => Tecla::Esquerda,
        0x06 => Tecla::Direita,
        0x10 => Tecla::Cima,
        0x0e => Tecla::Baixo,
        0x03 => Tecla::Cancelar,
        0x04 => Tecla::FimDaEntrada,
        0x15 => Tecla::ApagarAteInicio,
        0x0b => Tecla::ApagarAteFim,
        0x0c => Tecla::LimparTela,
        b'\t' => Tecla::Tab,
        0x1b => escape(proximo),
        b if b < 0x20 => Tecla::Desconhecida,
        b if b < 0x80 => Tecla::Caractere(b as char),
        b => {
            // UTF-8: o primeiro byte diz quantos vêm depois
            let extras = if b >= 0xf0 {
                3
            } else if b >= 0xe0 {
                2
            } else if b >= 0xc0 {
                1
            } else {
                return Some(Tecla::Desconhecida);
            };
            let mut bytes = vec![b];
            for _ in 0..extras {
                bytes.push(proximo()?);
            }
            match std::str::from_utf8(&bytes)
                .ok()
                .and_then(|s| s.chars().next())
            {
                Some(c) => Tecla::Caractere(c),
                None => Tecla::Desconhecida,
            }
        }
    })
}

/// Sequências de escape: `ESC [ A` (setas), `ESC [ 3 ~` (Delete), `ESC O H`...
fn escape(proximo: &mut dyn FnMut() -> Option<u8>) -> Tecla {
    let Some(b) = proximo() else {
        return Tecla::Desconhecida;
    };
    if b != b'[' && b != b'O' {
        return Tecla::Desconhecida;
    }
    let mut numero = String::new();
    loop {
        let Some(c) = proximo() else {
            return Tecla::Desconhecida;
        };
        match c {
            b'0'..=b'9' | b';' => numero.push(c as char),
            b'A' => return Tecla::Cima,
            b'B' => return Tecla::Baixo,
            b'C' => return Tecla::Direita,
            b'D' => return Tecla::Esquerda,
            b'H' => return Tecla::Inicio,
            b'F' => return Tecla::Fim,
            b'~' => {
                return match numero.split(';').next().unwrap_or("") {
                    "1" | "7" => Tecla::Inicio,
                    "4" | "8" => Tecla::Fim,
                    "3" => Tecla::ApagarDepois,
                    _ => Tecla::Desconhecida,
                }
            }
            0x40..=0x7e => return Tecla::Desconhecida,
            _ => {}
        }
    }
}

/// O que o editor fez com a tecla.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Acao {
    /// A linha mudou (ou não); continue lendo.
    Continuar,
    /// Enter: a linha pronta.
    Aceitar(String),
    /// Ctrl+C: a linha foi descartada.
    Cancelar,
    /// Ctrl+D numa linha vazia.
    Fim,
    LimparTela,
}

/// Uma linha sendo editada, com o histórico das anteriores.
#[derive(Debug, Default)]
pub struct Editor {
    pub linha: Vec<char>,
    /// Posição do cursor, em caracteres.
    pub cursor: usize,
    pub historico: Vec<String>,
    /// Posição no histórico enquanto o aluno sobe e desce (`historico.len()`
    /// é a linha nova).
    pos_historico: usize,
    /// O que estava sendo escrito antes de subir no histórico.
    rascunho: Vec<char>,
}

/// Quantas linhas o histórico guarda.
pub const MAXIMO_HISTORICO: usize = 1000;

impl Editor {
    pub fn com_historico(historico: Vec<String>) -> Editor {
        let pos_historico = historico.len();
        Editor {
            historico,
            pos_historico,
            ..Default::default()
        }
    }

    /// Começa uma linha nova (vazia, no fim do histórico).
    pub fn nova_linha(&mut self) {
        self.linha.clear();
        self.cursor = 0;
        self.pos_historico = self.historico.len();
        self.rascunho.clear();
    }

    pub fn texto(&self) -> String {
        self.linha.iter().collect()
    }

    /// Guarda uma linha aceita no histórico (sem repetir a anterior).
    pub fn lembrar(&mut self, linha: &str) {
        if linha.trim().is_empty() || self.historico.last().is_some_and(|l| l == linha) {
            return;
        }
        self.historico.push(linha.to_string());
        if self.historico.len() > MAXIMO_HISTORICO {
            let sobra = self.historico.len() - MAXIMO_HISTORICO;
            self.historico.drain(..sobra);
        }
    }

    fn trocar_por(&mut self, novo: Vec<char>) {
        self.linha = novo;
        self.cursor = self.linha.len();
    }

    pub fn aplicar(&mut self, t: Tecla) -> Acao {
        match t {
            Tecla::Caractere(c) => {
                self.linha.insert(self.cursor, c);
                self.cursor += 1;
            }
            Tecla::Tab => {
                for _ in 0..4 {
                    self.linha.insert(self.cursor, ' ');
                    self.cursor += 1;
                }
            }
            Tecla::Enter => {
                let l = self.texto();
                self.lembrar(&l);
                self.nova_linha();
                return Acao::Aceitar(l);
            }
            Tecla::Apagar => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                    self.linha.remove(self.cursor);
                }
            }
            Tecla::ApagarDepois => {
                if self.cursor < self.linha.len() {
                    self.linha.remove(self.cursor);
                }
            }
            Tecla::Esquerda => self.cursor = self.cursor.saturating_sub(1),
            Tecla::Direita => self.cursor = (self.cursor + 1).min(self.linha.len()),
            Tecla::Inicio => self.cursor = 0,
            Tecla::Fim => self.cursor = self.linha.len(),
            Tecla::Cima => {
                if self.pos_historico > 0 {
                    if self.pos_historico == self.historico.len() {
                        self.rascunho = self.linha.clone();
                    }
                    self.pos_historico -= 1;
                    let l = self.historico[self.pos_historico].chars().collect();
                    self.trocar_por(l);
                }
            }
            Tecla::Baixo => {
                if self.pos_historico < self.historico.len() {
                    self.pos_historico += 1;
                    let l = if self.pos_historico == self.historico.len() {
                        self.rascunho.clone()
                    } else {
                        self.historico[self.pos_historico].chars().collect()
                    };
                    self.trocar_por(l);
                }
            }
            Tecla::Cancelar => {
                self.nova_linha();
                return Acao::Cancelar;
            }
            Tecla::FimDaEntrada => {
                if self.linha.is_empty() {
                    return Acao::Fim;
                }
                // como o Delete, no meio da linha
                if self.cursor < self.linha.len() {
                    self.linha.remove(self.cursor);
                }
            }
            Tecla::ApagarAteInicio => {
                self.linha.drain(..self.cursor);
                self.cursor = 0;
            }
            Tecla::ApagarAteFim => self.linha.truncate(self.cursor),
            Tecla::LimparTela => return Acao::LimparTela,
            Tecla::Desconhecida => {}
        }
        Acao::Continuar
    }

    /// O que escrever no terminal para mostrar a linha: volta ao começo,
    /// escreve o prompt e a linha, apaga o resto e põe o cursor no lugar.
    pub fn desenho(&self, prompt: &str) -> String {
        let mut s = format!("\r{prompt}{}\x1b[K", self.texto());
        let atras = self.linha.len() - self.cursor;
        if atras > 0 {
            s.push_str(&format!("\x1b[{atras}D"));
        }
        s
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn teclas(bytes: &[u8]) -> Vec<Tecla> {
        let mut it = bytes.iter().copied();
        let mut prox = || it.next();
        let mut v = Vec::new();
        while let Some(t) = ler_tecla(&mut prox) {
            v.push(t);
        }
        v
    }

    fn digitar(e: &mut Editor, bytes: &[u8]) -> Vec<Acao> {
        teclas(bytes).into_iter().map(|t| e.aplicar(t)).collect()
    }

    #[test]
    fn decodifica_setas_acentos_e_controles() {
        assert_eq!(
            teclas(b"\x1b[A\x1b[B\x1b[C\x1b[D\x1b[H\x1b[F\x1b[3~\x1bOH\x1b[1~\x1b[4~"),
            vec![
                Tecla::Cima,
                Tecla::Baixo,
                Tecla::Direita,
                Tecla::Esquerda,
                Tecla::Inicio,
                Tecla::Fim,
                Tecla::ApagarDepois,
                Tecla::Inicio,
                Tecla::Inicio,
                Tecla::Fim
            ]
        );
        assert_eq!(
            teclas("é→".as_bytes()),
            vec![Tecla::Caractere('é'), Tecla::Caractere('→')]
        );
        assert_eq!(
            teclas(b"\x7f\x03\x04\r"),
            vec![
                Tecla::Apagar,
                Tecla::Cancelar,
                Tecla::FimDaEntrada,
                Tecla::Enter
            ]
        );
    }

    #[test]
    fn edita_no_meio_da_linha() {
        let mut e = Editor::default();
        digitar(&mut e, b"escrva(1)");
        // volta 5 caracteres e insere o e que faltou
        digitar(&mut e, b"\x1b[D\x1b[D\x1b[D\x1b[D\x1b[De");
        assert_eq!(e.texto(), "escreva(1)");
        assert_eq!(e.cursor, 5);
        assert_eq!(e.desenho(">> "), "\r>> escreva(1)\x1b[K\x1b[5D");
        digitar(&mut e, b"\x01\x1b[3~");
        assert_eq!(e.texto(), "screva(1)");
        digitar(&mut e, b"\x05\x7f\x7f2)");
        assert_eq!(e.texto(), "screva(2)");
        let acoes = digitar(&mut e, b"\x15x\r");
        assert_eq!(acoes.last(), Some(&Acao::Aceitar("x".into())));
        assert!(e.linha.is_empty());
    }

    #[test]
    fn historico_sobe_e_desce_guardando_o_rascunho() {
        let mut e = Editor::com_historico(vec!["var a = 1".into()]);
        digitar(&mut e, b"a + 1\r");
        digitar(&mut e, b"a + 1\r"); // repetida não entra duas vezes
        assert_eq!(e.historico, vec!["var a = 1", "a + 1"]);
        digitar(&mut e, b"rasc");
        digitar(&mut e, b"\x1b[A");
        assert_eq!(e.texto(), "a + 1");
        digitar(&mut e, b"\x1b[A\x1b[A");
        assert_eq!(e.texto(), "var a = 1");
        digitar(&mut e, b"\x1b[B\x1b[B");
        assert_eq!(e.texto(), "rasc");
    }

    #[test]
    fn ctrl_c_e_ctrl_d() {
        let mut e = Editor::default();
        assert_eq!(
            digitar(&mut e, b"abc\x03"),
            vec![
                Acao::Continuar,
                Acao::Continuar,
                Acao::Continuar,
                Acao::Cancelar
            ]
        );
        assert_eq!(digitar(&mut e, b"\x04"), vec![Acao::Fim]);
        digitar(&mut e, b"ab\x01\x04");
        assert_eq!(e.texto(), "b");
    }
}
