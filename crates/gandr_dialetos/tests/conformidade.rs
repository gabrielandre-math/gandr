//! Conformidade com os testes dos dialetos da outra linguagem (pasta `terceiros/compat/conformidade`).
//!
//! Cada `NOME.alg` (VisuAlg), `NOME.por` (Portugol Studio) ou `NOME.compat` (núcleo da outra linguagem)
//! é traduzido e rodado:
//!
//! - `NOME.saida`: o que o programa traduzido deve escrever;
//! - `NOME.entrada`: o que o programa lê (opcional);
//! - `NOME.falha`: o programa original é inválido; a tradução ou a execução precisa falhar
//!   (o arquivo guarda o código do erro que o Gandr dá hoje, só como referência).
//!
//! Os arquivos listados em `pendentes.txt` ainda não passam e são pulados.
//!
//! Programas que sorteiam números rodam com a semente fixa (`aleatório.semente`), para que a
//! saída seja sempre a mesma.
//!
//! Para regravar as saídas depois de uma mudança intencional:
//! `GANDR_ATUALIZAR=1 cargo test -p gandr_dialetos --test conformidade` (e revise o diff).

use gandr_dialetos::{dialeto_da_extensao, traduzir};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../terceiros/compat/conformidade")
}

fn ler(p: &Path) -> Option<String> {
    std::fs::read_to_string(p)
        .ok()
        .map(|t| t.replace("\r\n", "\n"))
}

fn pendentes() -> HashSet<String> {
    ler(&raiz().join("pendentes.txt"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('|').next().unwrap_or("").trim().to_string())
        .collect()
}

/// Fixa a semente do sorteio logo depois das importações.
fn com_semente(codigo: &str) -> String {
    if !codigo.contains("importar aleatório") {
        return codigo.to_string();
    }
    let linhas: Vec<&str> = codigo.lines().collect();
    let pos = linhas
        .iter()
        .rposition(|l| l.starts_with("importar "))
        .map_or(0, |i| i + 1);
    let mut s = String::new();
    for (i, l) in linhas.iter().enumerate() {
        if i == pos {
            s.push_str("aleatório.semente(2026);\n");
        }
        s.push_str(l);
        s.push('\n');
    }
    s
}

fn programas(pasta: &str, ext: &str) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(raiz().join(pasta))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == ext))
        .collect();
    v.sort();
    v
}

fn conferir(pasta: &str, ext: &str, minimo: usize) {
    let pend = pendentes();
    let lista = programas(pasta, ext);
    assert!(
        lista.len() >= minimo,
        "esperava pelo menos {minimo} programas em {pasta}, há {}",
        lista.len()
    );
    let atualizar = std::env::var_os("GANDR_ATUALIZAR").is_some();
    let mut falhas = Vec::new();
    let mut rodados = 0;
    for p in &lista {
        let nome = p.file_name().unwrap().to_string_lossy().to_string();
        let relativo = format!("{pasta}/{nome}");
        if pend.contains(&relativo) {
            continue;
        }
        rodados += 1;
        let texto = ler(p).unwrap();
        let dialeto = dialeto_da_extensao(&nome).unwrap();
        let mut t = traduzir(dialeto, &nome, &texto);
        t.codigo = com_semente(&t.codigo);
        let entrada = ler(&p.with_extension("entrada")).unwrap_or_default();
        if p.with_extension("falha").exists() {
            if t.tem_erros() {
                continue;
            }
            let r = gandr_cli::rodar(&nome, &t.codigo, &entrada, Some(1_000_000));
            if r.ok() {
                falhas.push(format!("{relativo}: devia falhar, mas rodou"));
            }
            continue;
        }
        if t.tem_erros() {
            let erros: Vec<String> = t
                .diagnosticos
                .iter()
                .filter(|d| d.eh_erro())
                .map(|d| format!("{} {}", d.codigo, d.mensagem))
                .collect();
            falhas.push(format!("{relativo}: a tradução falhou: {erros:?}"));
            continue;
        }
        let r = gandr_cli::rodar(&nome, &t.codigo, &entrada, Some(1_000_000));
        if !r.ok() {
            let erros: Vec<String> = r
                .diagnosticos
                .iter()
                .filter(|d| d.eh_erro())
                .map(|d| format!("{} {}", d.codigo, d.mensagem))
                .collect();
            falhas.push(format!(
                "{relativo}: o programa traduzido falhou: {erros:?}"
            ));
            continue;
        }
        let arquivo_saida = p.with_extension("saida");
        if atualizar {
            std::fs::write(&arquivo_saida, &r.saida).unwrap();
            continue;
        }
        match ler(&arquivo_saida) {
            Some(esperado) if esperado == r.saida => {}
            Some(esperado) => falhas.push(format!(
                "{relativo}: saída diferente\n--- esperado\n{esperado}\n--- obtido\n{}",
                r.saida
            )),
            None => falhas.push(format!("{relativo}: falta o arquivo .saida")),
        }
    }
    assert!(rodados > 0);
    assert!(
        falhas.is_empty(),
        "{} de {rodados} programas falharam:\n\n{}",
        falhas.len(),
        falhas.join("\n\n")
    );
}

#[test]
fn visualg() {
    conferir("visualg", "alg", 100);
}

#[test]
fn portugol_studio() {
    conferir("portugol-studio", "por", 130);
}

#[test]
fn compat() {
    conferir("compat", "compat", 70);
}

#[test]
fn pendentes_existem() {
    for p in pendentes() {
        assert!(raiz().join(&p).exists(), "pendente sem arquivo: {p}");
    }
}
