//! Arquivos e pastas que o sistema manda abrir: os caminhos passados ao
//! programa (`gandr-ide prova.alg`, "Abrir com" no Windows e no Linux) e os
//! que o macOS entrega depois que o app já abriu.
//!
//! Um arquivo é lido uma vez e entra no projeto como texto; uma pasta passa a
//! ser permitida e abre como projeto, igual à escolhida na janela do sistema.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::pastas::{self, PastaAberta, Permitidas, MAIOR_ARQUIVO};

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "tipo", rename_all = "lowercase")]
pub enum Inicial {
    Arquivo { nome: String, texto: String },
    Pasta { pasta: PastaAberta },
    Erro { caminho: String, mensagem: String },
}

/// Os caminhos da linha de comando (sem o próprio programa e sem opções).
pub fn caminhos_da_linha(args: impl IntoIterator<Item = String>) -> Vec<PathBuf> {
    args.into_iter()
        .skip(1)
        .filter(|a| !a.starts_with('-'))
        .map(PathBuf::from)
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

/// Lê cada caminho. Pastas ficam permitidas para o app gravar nelas.
pub fn abrir(caminhos: &[PathBuf], permitidas: &mut Permitidas) -> Vec<Inicial> {
    caminhos
        .iter()
        .map(|c| {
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
        let a = ["gandr-ide", "--x", "prova.alg", "pasta"].map(String::from);
        assert_eq!(
            caminhos_da_linha(a),
            vec![PathBuf::from("prova.alg"), PathBuf::from("pasta")]
        );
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
                dir.join("conta.alg"),
                dir.join("proj"),
                dir.join("foto.png"),
                dir.join("sumiu.alg"),
            ],
            &mut p,
        );
        assert_eq!(
            r[0],
            Inicial::Arquivo {
                nome: "conta.alg".into(),
                texto: "escreval(\"não\");\n".into()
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
