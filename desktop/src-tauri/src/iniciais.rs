//! Arquivos e pastas que o sistema manda abrir: os caminhos passados ao
//! programa (`gandr-ide prova.alg`, "Abrir com" no Windows e no Linux) e os
//! que o macOS entrega depois que o app já abriu. E os links `gandr://abrir`,
//! que o botão Abrir no app do editor web usa para trazer o programa para cá.
//!
//! Um arquivo é lido uma vez e entra no projeto como texto; uma pasta passa a
//! ser permitida e abre como projeto, igual à escolhida na janela do sistema.
//! Um link só traz texto: qualquer página pode chamar um, então aqui ele é
//! conferido por inteiro, e a página abre o código sem rodar nada.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::pastas::{self, PastaAberta, Permitidas, MAIOR_ARQUIVO};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "lowercase")]
pub enum Inicial {
    Arquivo {
        nome: String,
        texto: String,
    },
    Pasta {
        pasta: PastaAberta,
    },
    /// O projeto comprimido de um link (`p=...`, o formato de web/compartilhar.js).
    Link {
        fragmento: String,
        assistir: bool,
    },
    Erro {
        caminho: String,
        mensagem: String,
    },
}

/// O que o sistema mandou abrir e a página ainda não pegou.
#[derive(Debug, Clone, PartialEq)]
pub enum Pedido {
    Caminho(PathBuf),
    Link(String),
}

/// O nome que o app registra no sistema (tauri.conf.json, `deep-link`).
pub const ESQUEMA: &str = "gandr:";
/// O maior link aceito. O projeto dentro dele ainda passa pelo limite de web/compartilhar.js.
const MAIOR_LINK: usize = 1 << 20;

fn e_link(a: &str) -> bool {
    a.get(..ESQUEMA.len())
        .is_some_and(|e| e.eq_ignore_ascii_case(ESQUEMA))
}

/// Lê `gandr://abrir?p=...&assistir=1`. O que não for exatamente isso é recusado.
pub fn ler_link(link: &str) -> Result<Inicial, String> {
    let recusa = || "o link não é de um programa do Gandr".to_string();
    if link.len() > MAIOR_LINK {
        return Err("o link é grande demais".into());
    }
    if !e_link(link) {
        return Err(recusa());
    }
    let (acao, dados) = link[ESQUEMA.len()..].split_once('?').ok_or_else(recusa)?;
    // o Windows põe uma barra depois do nome
    if !acao.trim_matches('/').eq_ignore_ascii_case("abrir") {
        return Err(recusa());
    }
    let mut projeto = None;
    let mut assistir = false;
    for parte in dados.split('&') {
        match parte.split_once('=') {
            Some(("p", v)) => projeto = Some(v),
            Some(("assistir", v)) => assistir = v == "1",
            _ => return Err(recusa()),
        }
    }
    let p = projeto.ok_or_else(recusa)?;
    let certo = p.len() > 1
        && matches!(p.as_bytes()[0], b'd' | b'l')
        && p.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !certo {
        return Err("o link está cortado ou corrompido".into());
    }
    Ok(Inicial::Link {
        fragmento: format!("p={p}"),
        assistir,
    })
}

/// O que veio na linha de comando (sem o próprio programa e sem opções). Os
/// caminhos relativos valem a partir de `pasta`, a de quem chamou.
pub fn pedidos_da_linha(args: impl IntoIterator<Item = String>, pasta: &Path) -> Vec<Pedido> {
    args.into_iter()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .map(|a| match e_link(&a) {
            true => Pedido::Link(a),
            false => Pedido::Caminho(pasta.join(a)),
        })
        .collect()
}

/// Texto de um arquivo em UTF-8 ou, se não for, em Windows-1252 (o VisuAlg
/// grava assim). Quebras de linha do Windows viram `\n`.
pub fn decodificar(bytes: &[u8]) -> String {
    let texto = match std::str::from_utf8(bytes) {
        Ok(t) => t.strip_prefix('\u{feff}').unwrap_or(t).to_string(),
        Err(_) => bytes.iter().map(|&b| windows_1252(b)).collect(),
    };
    texto.replace("\r\n", "\n").replace('\r', "\n")
}

fn windows_1252(b: u8) -> char {
    const ALTOS: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž',
        '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '\u{2013}', '\u{2014}', '˜', '™', 'š', '›',
        'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    match b {
        0x80..=0x9f => ALTOS[(b - 0x80) as usize],
        _ => b as char,
    }
}

fn ler_arquivo(caminho: &Path) -> Result<String, String> {
    let m = fs::metadata(caminho).map_err(|e| e.to_string())?;
    if m.len() > MAIOR_ARQUIVO {
        return Err("o arquivo passa de 1 MiB".into());
    }
    let bytes = fs::read(caminho).map_err(|e| e.to_string())?;
    if bytes.contains(&0) {
        return Err("não é um arquivo de texto".into());
    }
    Ok(decodificar(&bytes))
}

/// Lê cada pedido. Pastas ficam permitidas para o app gravar nelas; um link nunca permite nada.
pub fn abrir(pedidos: &[Pedido], permitidas: &mut Permitidas) -> Vec<Inicial> {
    pedidos
        .iter()
        .map(|p| {
            let c = match p {
                Pedido::Caminho(c) => c,
                Pedido::Link(l) => {
                    return ler_link(l).unwrap_or_else(|mensagem| Inicial::Erro {
                        caminho: "o link".into(),
                        mensagem,
                    })
                }
            };
            let erro = |mensagem: String| Inicial::Erro {
                caminho: c.to_string_lossy().into_owned(),
                mensagem,
            };
            let c = match c.canonicalize() {
                Ok(c) => c,
                Err(e) => return erro(e.to_string()),
            };
            if c.is_dir() {
                return match pastas::ler_pasta(&c) {
                    Ok(pasta) => {
                        permitidas.permitir(&c);
                        Inicial::Pasta { pasta }
                    }
                    Err(e) => erro(e),
                };
            }
            match ler_arquivo(&c) {
                Ok(texto) => Inicial::Arquivo {
                    nome: c
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "aberto.gandr".into()),
                    texto,
                },
                Err(e) => erro(e),
            }
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn so_caminhos_entram() {
        let a = ["gandr-ide", "--x", "prova.alg", "GANDR://abrir?p=dA"].map(String::from);
        assert_eq!(
            pedidos_da_linha(a, Path::new("aula")),
            vec![
                Pedido::Caminho(Path::new("aula").join("prova.alg")),
                Pedido::Link("GANDR://abrir?p=dA".into())
            ]
        );
    }

    #[test]
    fn le_o_link_do_editor_web() {
        let certo = |assistir| {
            Ok(Inicial::Link {
                fragmento: "p=dAb_9-".into(),
                assistir,
            })
        };
        assert_eq!(ler_link("gandr://abrir?p=dAb_9-&assistir=1"), certo(true));
        assert_eq!(ler_link("gandr://abrir/?p=dAb_9-"), certo(false));
        assert_eq!(ler_link("Gandr:abrir?assistir=0&p=dAb_9-"), certo(false));
    }

    #[test]
    fn recusa_link_que_nao_e_de_programa() {
        for l in [
            "",
            "gandr:",
            "gandr://abrir",
            "gandr://abrir?",
            "gandr://abrir?p=",
            "gandr://abrir?p=d",
            "gandr://abrir?p=xAAAA",
            "gandr://abrir?p=dAA AA",
            "gandr://abrir?p=dAA%20--prova",
            "gandr://abrir?p=dAA\" --prova",
            "gandr://abrir?p=dAAção",
            "gandr://apagar?p=dAAAA",
            "gandr://abrir?p=dAAAA&pasta=/etc",
            "gandr://abrir?p=dAAAA#x",
            "file:///etc/passwd",
            "çççççç",
        ] {
            assert!(ler_link(l).is_err(), "{l}");
        }
        assert!(ler_link(&format!("gandr://abrir?p=d{}", "A".repeat(MAIOR_LINK))).is_err());
        // um link estragado vira aviso e não mexe nas pastas permitidas
        let mut p = Permitidas::carregar(None);
        let r = abrir(&[Pedido::Link("gandr://abrir?p=x".into())], &mut p);
        assert!(matches!(&r[0], Inicial::Erro { caminho, .. } if caminho == "o link"));
    }

    #[test]
    fn le_utf8_e_windows_1252() {
        assert_eq!(decodificar("ação\r\nfim".as_bytes()), "ação\nfim");
        assert_eq!(decodificar(b"\xef\xbb\xbfoi"), "oi");
        assert_eq!(decodificar(b"a\xe7\xe3o \x93x\x94"), "ação “x”");
    }

    #[test]
    fn abre_arquivo_pasta_e_avisa_o_que_falta() {
        let dir = std::env::temp_dir().join(format!("gandr-iniciais-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("proj")).unwrap();
        fs::write(dir.join("proj/principal.gandr"), "escreva(1);\n").unwrap();
        fs::write(dir.join("conta.alg"), b"escreval(\"n\xe3o\")\r\n").unwrap();
        fs::write(dir.join("foto.png"), [137u8, 80, 0, 1]).unwrap();
        let mut p = Permitidas::carregar(None);
        let r = abrir(
            &[
                Pedido::Caminho(dir.join("conta.alg")),
                Pedido::Caminho(dir.join("proj")),
                Pedido::Caminho(dir.join("foto.png")),
                Pedido::Caminho(dir.join("sumiu.alg")),
            ],
            &mut p,
        );
        assert_eq!(
            r[0],
            Inicial::Arquivo {
                nome: "conta.alg".into(),
                texto: "escreval(\"não\")\n".into()
            }
        );
        match &r[1] {
            Inicial::Pasta { pasta } => {
                assert_eq!(pasta.arquivos.len(), 1);
                assert!(p.conferir(&pasta.raiz).is_ok());
            }
            outro => panic!("{outro:?}"),
        }
        assert!(matches!(&r[2], Inicial::Erro { mensagem, .. } if mensagem.contains("texto")));
        assert!(matches!(&r[3], Inicial::Erro { .. }));
        let _ = fs::remove_dir_all(&dir);
    }
}
