//! A promessa da linguagem: programa que roda na 1.0 roda em toda 1.x, e escreve
//! a mesma coisa (docs/compatibilidade.md).
//!
//! `compatibilidade/1.0` guarda uma cópia parada de programas que rodavam na 1.0,
//! com a saída de cada um. A suíte de conformidade acompanha a linguagem e pode
//! mudar; estes arquivos não. O arquivo `LACRE` tem a soma de todos eles, e o
//! teste acusa qualquer arquivo editado, tirado ou acrescentado.
//!
//! Avisos novos podem aparecer. Um erro, ou uma saída diferente, quebra a promessa,
//! a não ser nas `EXCECOES`.
//!
//! O conjunto só se refaz antes de a versão ser lançada:
//! `cargo test -p gandr_cli --test compatibilidade -- --ignored congelar`

use std::fs;
use std::path::{Path, PathBuf};

/// O que uma 1.x mudou de propósito na saída de um programa guardado: a versão, o
/// programa, o que ele escrevia e o que escreve agora. A razão de cada uma está em
/// docs/compatibilidade.md e nas notas da versão.
const EXCECOES: &[(&str, &str, &str, &str)] = &[(
    "1.0.1",
    "1.0/11_classes/classes_e_ponteiros.gandr",
    "retângulo (6,2)",
    "retângulo (6,3)",
)];

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn arquivos(dir: &Path, lista: &mut Vec<PathBuf>) {
    let mut entradas: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            arquivos(&p, lista);
        } else {
            lista.push(p);
        }
    }
}

fn ler(p: &Path) -> Option<String> {
    fs::read_to_string(p).ok().map(|t| t.replace("\r\n", "\n"))
}

fn relativo(p: &Path, base: &Path) -> String {
    p.strip_prefix(base)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/")
}

/// FNV-1a de 64 bits dos nomes e dos conteúdos, na ordem dos nomes.
fn lacre(pasta: &Path) -> String {
    let mut lista = Vec::new();
    arquivos(pasta, &mut lista);
    lista.retain(|p| p.file_name().is_some_and(|n| n != "LACRE"));
    let mut nomes: Vec<(String, PathBuf)> = lista
        .into_iter()
        .map(|p| (relativo(&p, pasta), p))
        .collect();
    nomes.sort();
    let mut soma: u64 = 0xcbf2_9ce4_8422_2325;
    for (nome, p) in &nomes {
        let texto = ler(p).unwrap_or_else(|| panic!("{nome} não é texto"));
        for b in nome.bytes().chain([0]).chain(texto.bytes()).chain([0]) {
            soma = (soma ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{} arquivos, {soma:016x}\n", nomes.len())
}

/// Módulo importado por outro programa: não roda sozinho.
fn modulo(p: &Path, base: &Path) -> bool {
    relativo(p, base).split('/').any(|n| n.starts_with('_'))
}

fn rodar(p: &Path) -> gandr_cli::RodadaProjeto {
    let entrada = ler(&p.with_extension("entrada")).unwrap_or_default();
    gandr_cli::rodar_arquivo(p, &entrada, Some(200_000_000))
}

#[test]
fn programas_da_1_0_continuam_iguais() {
    let base = raiz().join("compatibilidade");
    let mut versoes: Vec<_> = fs::read_dir(&base)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_dir())
        .collect();
    versoes.sort();
    assert!(!versoes.is_empty());
    for versao in versoes {
        let nome = relativo(&versao, &base);
        assert_eq!(
            Some(lacre(&versao)),
            ler(&versao.join("LACRE")),
            "um arquivo de compatibilidade/{nome} mudou. Eles são a promessa da {nome}: o que muda é a linguagem, não o programa"
        );
        let mut lista = Vec::new();
        arquivos(&versao, &mut lista);
        lista.retain(|p| p.extension().is_some_and(|e| e == "gandr") && !modulo(p, &versao));
        let mut falhas = Vec::new();
        for p in &lista {
            let r = rodar(p);
            let mut esperado = ler(&p.with_extension("saida")).unwrap();
            let rel = relativo(p, &versao);
            for (quando, qual, antes, agora) in EXCECOES {
                if *qual == format!("{nome}/{rel}") {
                    assert!(
                        esperado.contains(antes),
                        "a exceção da {quando} não vale mais: {qual} não escrevia {antes}"
                    );
                    esperado = esperado.replace(antes, agora);
                }
            }
            if !r.ok() {
                falhas.push(format!(
                    "{rel} não roda mais:\n{}",
                    r.renderizar(gandr_diagnosticos::Estilo::Simples)
                ));
            } else if r.saida != esperado {
                falhas.push(format!(
                    "{rel} escreve outra coisa\n--- na {nome} ---\n{esperado}\n--- agora ---\n{}",
                    r.saida
                ));
            }
        }
        assert!(
            falhas.is_empty(),
            "{} de {} programas da {nome} quebraram:\n\n{}",
            falhas.len(),
            lista.len(),
            falhas.join("\n\n")
        );
    }
}

/// Copia da conformidade os programas que rodam sem nenhum diagnóstico.
#[test]
#[ignore = "só para montar o conjunto antes de lançar uma versão"]
fn congelar() {
    let origem = raiz().join("conformidade");
    let versao = raiz().join("compatibilidade/1.0");
    let _ = fs::remove_dir_all(&versao);
    let mut lista = Vec::new();
    arquivos(&origem, &mut lista);
    let copiar = |p: &Path| {
        let destino = versao.join(p.strip_prefix(&origem).unwrap());
        fs::create_dir_all(destino.parent().unwrap()).unwrap();
        fs::write(destino, ler(p).unwrap()).unwrap();
    };
    for p in &lista {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if modulo(p, &origem) || ext == "toml" {
            copiar(p);
        } else if ext == "gandr" && !p.with_extension("erros").exists() {
            copiar(p);
            for e in ["saida", "entrada"] {
                if p.with_extension(e).exists() {
                    copiar(&p.with_extension(e));
                }
            }
        }
    }
    // Um programa que depende de algo fora da pasta (um pacote do repositório)
    // não serve: o conjunto precisa se bastar.
    let mut copiados = Vec::new();
    arquivos(&versao, &mut copiados);
    for p in copiados {
        if p.extension().is_some_and(|e| e == "gandr") && !modulo(&p, &versao) {
            let r = rodar(&p);
            if !r.ok() || Some(&r.saida) != ler(&p.with_extension("saida")).as_ref() {
                println!("fora: {}", relativo(&p, &versao));
                for e in ["gandr", "saida", "entrada"] {
                    let _ = fs::remove_file(p.with_extension(e));
                }
            }
        }
    }
    fs::write(versao.join("LACRE"), lacre(&versao)).unwrap();
}
