//! Projetos que moram numa pasta do computador.
//!
//! O app só lê e grava em pastas que o aluno escolheu na janela do sistema
//! (a lista fica em `pastas.json`, na pasta de dados do app). Lê os arquivos
//! de texto do projeto e, ao salvar, grava só o que mudou. Antes de gravar ou
//! de apagar, confere que o arquivo no disco ainda é o que o app leu: se outro
//! programa mexeu nele, o arquivo fica como está e volta como conflito.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Extensões lidas da pasta (o resto fica fora do projeto).
const EXTENSOES: &[&str] = &[
    "gandr", "alg", "por", "delegua", "egua", "txt", "md", "toml", "json", "csv", "entrada",
    "saida",
];
/// Pastas que nunca entram.
const PASTAS_IGNORADAS: &[&str] = &["target", "node_modules", "dist"];
pub const MAIS_ARQUIVOS: usize = 400;
pub const MAIOR_ARQUIVO: u64 = 1024 * 1024;
const MAIS_FUNDO: usize = 8;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ArquivoDaPasta {
    pub caminho: String,
    pub texto: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct PastaAberta {
    pub raiz: String,
    pub nome: String,
    pub arquivos: Vec<ArquivoDaPasta>,
    /// Arquivos deixados de fora (grandes demais, binários ou além do limite).
    pub ignorados: usize,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Gravar {
    pub caminho: String,
    pub texto: String,
    /// O texto que o app leu ou gravou da última vez (`None`: arquivo novo).
    pub anterior: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Remover {
    pub caminho: String,
    pub anterior: String,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Gravacao {
    /// Arquivos que agora estão no disco com o texto pedido.
    pub gravados: Vec<String>,
    pub removidos: Vec<String>,
    /// Arquivos que outro programa mudou depois que o app leu: não foram
    /// tocados.
    pub conflitos: Vec<String>,
    pub erros: Vec<String>,
}

/// O caminho relativo, conferido: só nomes comuns, sem `..`, sem raiz.
pub fn caminho_seguro(raiz: &Path, caminho: &str) -> Result<PathBuf, String> {
    let rel = Path::new(caminho);
    if caminho.is_empty() || rel.is_absolute() {
        return Err(format!("caminho inválido: {caminho}"));
    }
    for c in rel.components() {
        if !matches!(c, Component::Normal(_)) {
            return Err(format!("caminho inválido: {caminho}"));
        }
    }
    Ok(raiz.join(rel))
}

fn ler_texto(p: &Path) -> Option<String> {
    let m = fs::metadata(p).ok()?;
    if m.len() > MAIOR_ARQUIVO {
        return None;
    }
    let bytes = fs::read(p).ok()?;
    String::from_utf8(bytes)
        .ok()
        .map(|t| t.replace("\r\n", "\n"))
}

/// Lê os arquivos de texto do projeto na pasta `raiz`.
pub fn ler_pasta(raiz: &Path) -> Result<PastaAberta, String> {
    if !raiz.is_dir() {
        return Err(format!("{} não é uma pasta", raiz.display()));
    }
    let mut arquivos = Vec::new();
    let mut ignorados = 0;
    let mut fila = vec![(raiz.to_path_buf(), 0usize)];
    while let Some((dir, fundo)) = fila.pop() {
        let mut entradas: Vec<_> = match fs::read_dir(&dir) {
            Ok(e) => e.filter_map(Result::ok).collect(),
            Err(_) => continue,
        };
        entradas.sort_by_key(|e| e.file_name());
        for e in entradas {
            let nome = e.file_name().to_string_lossy().into_owned();
            if nome.starts_with('.') {
                continue;
            }
            let p = e.path();
            let Ok(tipo) = e.file_type() else { continue };
            if tipo.is_dir() {
                if fundo < MAIS_FUNDO && !PASTAS_IGNORADAS.contains(&nome.as_str()) {
                    fila.push((p, fundo + 1));
                }
                continue;
            }
            if !tipo.is_file() {
                continue;
            }
            let ext = p
                .extension()
                .map(|x| x.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if !EXTENSOES.contains(&ext.as_str()) {
                continue;
            }
            if arquivos.len() >= MAIS_ARQUIVOS {
                ignorados += 1;
                continue;
            }
            let Ok(rel) = p.strip_prefix(raiz) else {
                continue;
            };
            let caminho = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            match ler_texto(&p) {
                Some(texto) => arquivos.push(ArquivoDaPasta { caminho, texto }),
                None => ignorados += 1,
            }
        }
    }
    arquivos.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    let nome = raiz
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Projeto".into());
    Ok(PastaAberta {
        raiz: raiz.to_string_lossy().into_owned(),
        nome,
        arquivos,
        ignorados,
    })
}

/// O disco ainda tem o que o app leu? (`None`: o arquivo não deveria existir)
fn igual_ao_disco(p: &Path, anterior: Option<&str>) -> bool {
    match (anterior, p.exists()) {
        (None, existe) => !existe,
        (Some(_), false) => false,
        (Some(a), true) => ler_texto(p).as_deref() == Some(a),
    }
}

/// Grava e apaga na pasta `raiz`, conferindo cada arquivo antes.
pub fn gravar_pasta(raiz: &Path, gravar: &[Gravar], remover: &[Remover]) -> Gravacao {
    let mut g = Gravacao::default();
    for a in gravar {
        let p = match caminho_seguro(raiz, &a.caminho) {
            Ok(p) => p,
            Err(e) => {
                g.erros.push(e);
                continue;
            }
        };
        if ler_texto(&p).as_deref() == Some(a.texto.as_str()) {
            g.gravados.push(a.caminho.clone()); // já está assim no disco
            continue;
        }
        if !igual_ao_disco(&p, a.anterior.as_deref()) {
            g.conflitos.push(a.caminho.clone());
            continue;
        }
        let r = p
            .parent()
            .map(fs::create_dir_all)
            .unwrap_or(Ok(()))
            .and_then(|_| fs::write(&p, a.texto.as_bytes()));
        match r {
            Ok(()) => g.gravados.push(a.caminho.clone()),
            Err(e) => g.erros.push(format!("{}: {e}", a.caminho)),
        }
    }
    for a in remover {
        let p = match caminho_seguro(raiz, &a.caminho) {
            Ok(p) => p,
            Err(e) => {
                g.erros.push(e);
                continue;
            }
        };
        if !p.exists() {
            continue;
        }
        if !igual_ao_disco(&p, Some(&a.anterior)) {
            g.conflitos.push(a.caminho.clone());
            continue;
        }
        match fs::remove_file(&p) {
            Ok(()) => g.removidos.push(a.caminho.clone()),
            Err(e) => g.erros.push(format!("{}: {e}", a.caminho)),
        }
    }
    g
}

/// As pastas que o aluno escolheu na janela do sistema.
pub struct Permitidas {
    arquivo: Option<PathBuf>,
    pastas: BTreeSet<PathBuf>,
}

impl Permitidas {
    pub fn carregar(arquivo: Option<PathBuf>) -> Permitidas {
        let pastas = arquivo
            .as_ref()
            .and_then(|a| fs::read_to_string(a).ok())
            .and_then(|t| serde_json::from_str::<Vec<PathBuf>>(&t).ok())
            .unwrap_or_default()
            .into_iter()
            .collect();
        Permitidas { arquivo, pastas }
    }

    pub fn permitir(&mut self, pasta: &Path) {
        if self.pastas.insert(pasta.to_path_buf()) {
            if let Some(a) = &self.arquivo {
                if let Some(d) = a.parent() {
                    let _ = fs::create_dir_all(d);
                }
                let lista: Vec<_> = self.pastas.iter().collect();
                if let Ok(t) = serde_json::to_string_pretty(&lista) {
                    let _ = fs::write(a, t);
                }
            }
        }
    }

    pub fn conferir(&self, raiz: &str) -> Result<PathBuf, String> {
        let p = PathBuf::from(raiz);
        if self.pastas.contains(&p) {
            Ok(p)
        } else {
            Err("esta pasta não foi aberta pelo app; abra de novo em Abrir pasta".into())
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pasta_de_teste(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("gandr-desktop-{nome}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn le_so_os_textos_do_projeto() {
        let raiz = pasta_de_teste("ler");
        fs::create_dir_all(raiz.join("modelos")).unwrap();
        fs::create_dir_all(raiz.join(".git")).unwrap();
        fs::create_dir_all(raiz.join("target")).unwrap();
        fs::write(raiz.join("main.gandr"), "escreva(1);\r\n").unwrap();
        fs::write(raiz.join("modelos/conta.gandr"), "classe Conta {}\n").unwrap();
        fs::write(raiz.join("velho.alg"), "algoritmo \"a\"\n").unwrap();
        fs::write(raiz.join(".git/config"), "x").unwrap();
        fs::write(raiz.join("target/lixo.gandr"), "x").unwrap();
        fs::write(raiz.join("foto.png"), [0x89, 0x50]).unwrap();
        fs::write(raiz.join("binario.txt"), [0xff, 0xfe, 0x00]).unwrap();
        let p = ler_pasta(&raiz).unwrap();
        let nomes: Vec<_> = p.arquivos.iter().map(|a| a.caminho.as_str()).collect();
        assert_eq!(nomes, ["main.gandr", "modelos/conta.gandr", "velho.alg"]);
        assert_eq!(p.arquivos[0].texto, "escreva(1);\n");
        assert_eq!(p.ignorados, 1);
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn recusa_caminhos_fora_da_pasta() {
        let raiz = Path::new("/tmp/projeto");
        assert!(caminho_seguro(raiz, "a/b.gandr").is_ok());
        for ruim in ["../fora.gandr", "/etc/passwd", "a/../../b", "", "./a"] {
            assert!(caminho_seguro(raiz, ruim).is_err(), "{ruim}");
        }
    }

    #[test]
    fn grava_o_que_mudou_e_respeita_quem_mexeu_no_disco() {
        let raiz = pasta_de_teste("gravar");
        fs::write(raiz.join("a.gandr"), "um\n").unwrap();
        fs::write(raiz.join("b.gandr"), "mexido por fora\n").unwrap();
        fs::write(raiz.join("velho.gandr"), "velho\n").unwrap();
        let g = gravar_pasta(
            &raiz,
            &[
                Gravar {
                    caminho: "a.gandr".into(),
                    texto: "dois\n".into(),
                    anterior: Some("um\n".into()),
                },
                Gravar {
                    caminho: "b.gandr".into(),
                    texto: "meu\n".into(),
                    anterior: Some("original\n".into()),
                },
                Gravar {
                    caminho: "novo/c.gandr".into(),
                    texto: "c\n".into(),
                    anterior: None,
                },
                Gravar {
                    caminho: "../fora.gandr".into(),
                    texto: "x".into(),
                    anterior: None,
                },
            ],
            &[Remover {
                caminho: "velho.gandr".into(),
                anterior: "velho\n".into(),
            }],
        );
        assert_eq!(g.gravados, ["a.gandr", "novo/c.gandr"]);
        assert_eq!(g.conflitos, ["b.gandr"]);
        assert_eq!(g.removidos, ["velho.gandr"]);
        assert_eq!(g.erros.len(), 1);
        assert_eq!(fs::read_to_string(raiz.join("a.gandr")).unwrap(), "dois\n");
        assert_eq!(
            fs::read_to_string(raiz.join("b.gandr")).unwrap(),
            "mexido por fora\n"
        );
        assert!(!raiz.join("velho.gandr").exists());
        assert!(!raiz.parent().unwrap().join("fora.gandr").exists());
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn so_pastas_escolhidas_ficam_permitidas() {
        let dados = pasta_de_teste("dados");
        let arquivo = dados.join("pastas.json");
        let mut p = Permitidas::carregar(Some(arquivo.clone()));
        assert!(p.conferir("/tmp/qualquer").is_err());
        p.permitir(Path::new("/tmp/escolhida"));
        assert!(p.conferir("/tmp/escolhida").is_ok());
        // e continuam depois de fechar o app
        let de_novo = Permitidas::carregar(Some(arquivo));
        assert!(de_novo.conferir("/tmp/escolhida").is_ok());
        let _ = fs::remove_dir_all(&dados);
    }
}
