//! O livro-texto (`docs/livro/*.md`) nunca fica desatualizado: cada bloco
//! ```` ```gandr ```` roda com o binário `gandr` e a saída é comparada com o
//! bloco que vem logo abaixo.
//!
//! Formas de bloco reconhecidas:
//!
//! - ```` ```gandr ````: o programa precisa rodar sem erro;
//! - ```` ```gandr erro ````: o programa precisa falhar (na compilação ou na execução);
//! - ```` ```gandr arquivo=caminho ````: o bloco precisa ser igual ao arquivo do
//!   repositório (que roda nos testes dos exemplos), e não roda aqui;
//! - logo depois do programa, só com linhas em branco no meio, podem vir um
//!   ```` ```entrada ```` (o que o programa lê) e um ```` ```saida ```` (o que ele
//!   escreve) ou ```` ```erro ```` (o que ele escreve na saída de erro, sem cores).
//!
//! Cada programa roda numa pasta temporária, com o nome `programa.gandr` e a
//! semente 7 para o `aleatório`. A comparação ignora espaços no fim das linhas e
//! linhas em branco no fim.

use std::path::{Path, PathBuf};
use std::process::Command;

struct Bloco {
    linha: usize,
    info: String,
    texto: String,
}

fn blocos(md: &str) -> Vec<Bloco> {
    let mut r = Vec::new();
    let mut atual: Option<Bloco> = None;
    let mut cerca = String::new();
    for (i, l) in md.lines().enumerate() {
        match &mut atual {
            None => {
                let t = l.trim_start();
                if t.starts_with("```") {
                    let n = t.chars().take_while(|c| *c == '`').count();
                    cerca = "`".repeat(n);
                    atual = Some(Bloco {
                        linha: i + 1,
                        info: t[n..].trim().to_string(),
                        texto: String::new(),
                    });
                } else if !t.is_empty() {
                    // um parágrafo entre dois blocos os separa
                    r.push(Bloco {
                        linha: i + 1,
                        info: "\u{0}texto".into(),
                        texto: String::new(),
                    });
                }
            }
            Some(b) => {
                if l.trim() == cerca {
                    r.push(atual.take().unwrap());
                } else {
                    b.texto.push_str(l);
                    b.texto.push('\n');
                }
            }
        }
    }
    // tira os marcadores de parágrafo repetidos
    r.dedup_by(|a, b| a.info == "\u{0}texto" && b.info == "\u{0}texto");
    r
}

fn normalizar(t: &str) -> String {
    let linhas: Vec<&str> = t.lines().map(|l| l.trim_end()).collect();
    let mut s = linhas.join("\n");
    while s.ends_with('\n') {
        s.pop();
    }
    s
}

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

struct Caso<'a> {
    arquivo: String,
    programa: &'a Bloco,
    entrada: Option<&'a Bloco>,
    saida: Option<&'a Bloco>,
    erro: Option<&'a Bloco>,
}

fn casos<'a>(arquivo: &str, bs: &'a [Bloco]) -> Vec<Caso<'a>> {
    let mut r = Vec::new();
    let mut i = 0;
    while i < bs.len() {
        if bs[i].info.split_whitespace().next() != Some("gandr") {
            i += 1;
            continue;
        }
        let mut c = Caso {
            arquivo: arquivo.to_string(),
            programa: &bs[i],
            entrada: None,
            saida: None,
            erro: None,
        };
        i += 1;
        if i < bs.len() && bs[i].info == "entrada" {
            c.entrada = Some(&bs[i]);
            i += 1;
        }
        if i < bs.len() && bs[i].info == "saida" {
            c.saida = Some(&bs[i]);
            i += 1;
        }
        if i < bs.len() && bs[i].info == "erro" {
            c.erro = Some(&bs[i]);
            i += 1;
        }
        r.push(c);
    }
    r
}

/// Blocos de saída a regravar com `GANDR_ATUALIZAR=1`: arquivo, linha da cerca e texto novo.
static TROCAS: std::sync::Mutex<Vec<(String, usize, String)>> = std::sync::Mutex::new(Vec::new());

fn atualizar(arquivo: &str, linha: usize, novo: &str) -> bool {
    if std::env::var_os("GANDR_ATUALIZAR").is_none() {
        return false;
    }
    TROCAS
        .lock()
        .unwrap()
        .push((arquivo.to_string(), linha, normalizar(novo)));
    true
}

/// Regrava os blocos guardados em `TROCAS`, de baixo para cima em cada arquivo.
fn regravar(pasta: &Path) {
    let mut trocas = std::mem::take(&mut *TROCAS.lock().unwrap());
    trocas.sort_by(|a, b| (&a.0, std::cmp::Reverse(a.1)).cmp(&(&b.0, std::cmp::Reverse(b.1))));
    for (arquivo, linha, novo) in trocas {
        let caminho = pasta.join(&arquivo);
        let md = std::fs::read_to_string(&caminho).unwrap();
        let mut linhas: Vec<String> = md.lines().map(String::from).collect();
        let cerca = linhas[linha - 1].trim_start();
        let n = cerca.chars().take_while(|c| *c == '`').count();
        let cerca = "`".repeat(n);
        let fim = (linha..linhas.len())
            .find(|&i| linhas[i].trim() == cerca)
            .expect("bloco fechado");
        let novas: Vec<String> = if novo.is_empty() {
            Vec::new()
        } else {
            novo.lines().map(String::from).collect()
        };
        linhas.splice(linha..fim, novas);
        let mut texto = linhas.join("\n");
        if md.ends_with('\n') {
            texto.push('\n');
        }
        std::fs::write(&caminho, texto).unwrap();
    }
}

fn rodar(c: &Caso, pasta: &Path) -> Result<(), String> {
    let atributos: Vec<&str> = c.programa.info.split_whitespace().skip(1).collect();
    if let Some(caminho) = atributos.iter().find_map(|a| a.strip_prefix("arquivo=")) {
        let arquivo = std::fs::read_to_string(raiz().join(caminho))
            .map_err(|e| format!("não consegui ler {caminho}: {e}"))?;
        if normalizar(&arquivo) != normalizar(&c.programa.texto) {
            return Err(format!("o bloco não é igual a {caminho}"));
        }
        return Ok(());
    }
    let espera_erro = atributos.contains(&"erro");
    std::fs::write(pasta.join("programa.gandr"), &c.programa.texto).unwrap();
    std::fs::write(
        pasta.join("entrada.txt"),
        c.entrada.map(|b| b.texto.as_str()).unwrap_or(""),
    )
    .unwrap();
    let saida = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args([
            "executar",
            "programa.gandr",
            "--entrada",
            "entrada.txt",
            "--semente",
            "7",
            "--passos",
            "200000000",
        ])
        .current_dir(pasta)
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&saida.stdout).to_string();
    let err = String::from_utf8_lossy(&saida.stderr).to_string();
    if espera_erro == saida.status.success() {
        return Err(if espera_erro {
            format!("deveria falhar, mas rodou e escreveu:\n{out}")
        } else {
            format!("falhou:\n{err}\nsaída:\n{out}")
        });
    }
    if let Some(s) = c.saida {
        if normalizar(&s.texto) != normalizar(&out) && !atualizar(&c.arquivo, s.linha, &out) {
            return Err(format!(
                "a saída mudou.\n--- no livro (linha {}):\n{}\n--- agora:\n{}",
                s.linha, s.texto, out
            ));
        }
    }
    if let Some(e) = c.erro {
        if normalizar(&e.texto) != normalizar(&err) && !atualizar(&c.arquivo, e.linha, &err) {
            return Err(format!(
                "a mensagem de erro mudou.\n--- no livro (linha {}):\n{}\n--- agora:\n{}",
                e.linha, e.texto, err
            ));
        }
    }
    Ok(())
}

#[test]
fn todo_codigo_do_livro_roda() {
    let pasta_livro = raiz().join("docs/livro");
    let mut arquivos: Vec<PathBuf> = std::fs::read_dir(&pasta_livro)
        .expect("docs/livro existe")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    arquivos.sort();
    let tmp = std::env::temp_dir().join(format!("gandr-livro-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).unwrap();
    let mut total = 0;
    let mut com_saida = 0;
    let mut falhas = Vec::new();
    for a in &arquivos {
        let nome = a.file_name().unwrap().to_string_lossy().to_string();
        let md = std::fs::read_to_string(a).unwrap();
        let bs = blocos(&md);
        for c in casos(&nome, &bs) {
            total += 1;
            if c.saida.is_some() || c.erro.is_some() {
                com_saida += 1;
            }
            if let Err(e) = rodar(&c, &tmp) {
                falhas.push(format!("{}:{}: {}", c.arquivo, c.programa.linha, e));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    regravar(&pasta_livro);
    assert!(
        falhas.is_empty(),
        "{} de {total} blocos do livro falharam:\n\n{}",
        falhas.len(),
        falhas.join("\n\n")
    );
    assert!(
        total >= 300,
        "o livro tem só {total} blocos de código Gandr"
    );
    assert!(
        com_saida * 2 >= total,
        "{com_saida} de {total} blocos mostram a saída"
    );
    println!("{total} blocos de código conferidos, {com_saida} com a saída");
}

#[test]
fn indice_lista_todos_os_capitulos() {
    let pasta = raiz().join("docs/livro");
    let indice = std::fs::read_to_string(pasta.join("LEIA-ME.md")).unwrap();
    for e in std::fs::read_dir(&pasta).unwrap().flatten() {
        let nome = e.file_name().to_string_lossy().to_string();
        if nome.ends_with(".md") && nome != "LEIA-ME.md" {
            assert!(
                indice.contains(&format!("({nome})")),
                "o índice não aponta para {nome}"
            );
        }
    }
}

fn gandr_livro(args: &[&str]) -> (bool, String, String) {
    let s = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg("livro")
        .args(args)
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    (
        s.status.success(),
        String::from_utf8_lossy(&s.stdout).to_string(),
        String::from_utf8_lossy(&s.stderr).to_string(),
    )
}

#[test]
fn comando_livro_lista_mostra_e_busca() {
    let (ok, lista, _) = gandr_livro(&[]);
    assert!(ok);
    for parte in [
        "Parte I.",
        "Parte II.",
        "Parte III.",
        "Parte IV.",
        "Apêndices",
    ] {
        assert!(lista.contains(parte), "falta {parte} na lista:\n{lista}");
    }
    assert!(lista.contains("Capítulo 29. Grafos"), "{lista}");

    let capitulo = std::fs::read_to_string(raiz().join("docs/livro/11-recursao.md")).unwrap();
    for pedido in ["11", "recursao", "recursão"] {
        let (ok, texto, err) = gandr_livro(&[pedido]);
        assert!(ok, "gandr livro {pedido}: {err}");
        assert_eq!(
            normalizar(&texto),
            normalizar(&capitulo),
            "gandr livro {pedido}"
        );
    }
    let (ok, apendice, _) = gandr_livro(&["d"]);
    assert!(ok && apendice.starts_with("# Apêndice D."), "{apendice}");

    let (ok, achados, _) = gandr_livro(&["buscar", "heapsort"]);
    assert!(ok && achados.contains("Capítulo 27"), "{achados}");

    let (ok, _, err) = gandr_livro(&["99"]);
    assert!(!ok && err.contains("não achei"), "{err}");
}
