//! Erros típicos de quem está começando, um programa para cada um, com a
//! resposta inteira do Gandr em `erros_de_iniciante.txt`.
//!
//! Para regravar depois de uma mudança intencional:
//! `GANDR_ATUALIZAR=1 cargo test -p gandr_cli --test erros_de_iniciante` (e
//! revise o diff).

use gandr_diagnosticos::Estilo;
use std::path::Path;

const MARCA: &str = "#### ";
const RESPOSTA: &str = "---- resposta";

/// Escritas de outra linguagem que o Gandr aceita: rodam sem erro nem aviso.
const CERTOS: &[&str] = &[
    "a07", "a15", "a25", "a29", "a78", "a79", "a88", "b05", "c21", "c22", "c23",
];

struct Caso {
    nome: String,
    programa: String,
    resposta: String,
}

fn casos(texto: &str) -> Vec<Caso> {
    texto
        .split(MARCA)
        .skip(1)
        .map(|c| {
            let (nome, resto) = c.split_once('\n').unwrap();
            let (programa, resposta) = resto.split_once(RESPOSTA).unwrap_or((resto, ""));
            Caso {
                nome: nome.trim().to_string(),
                programa: programa.trim_end().to_string(),
                resposta: resposta.trim().to_string(),
            }
        })
        .collect()
}

#[test]
fn cada_erro_mostra_a_forma_certa() {
    let caminho = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/erros_de_iniciante.txt");
    let texto = std::fs::read_to_string(&caminho)
        .unwrap()
        .replace("\r\n", "\n");
    let casos = casos(&texto);
    assert!(casos.len() >= 124, "sumiram casos: {}", casos.len());
    let pasta = std::env::temp_dir().join(format!("gandr-iniciante-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let arquivo = pasta.join("programa.gandr");
    let mut novo = String::new();
    let mut falhas = Vec::new();
    for c in &casos {
        std::fs::write(&arquivo, format!("{}\n", c.programa)).unwrap();
        let r = gandr_cli::rodar_arquivo(&arquivo, "5\n6\n", Some(20_000));
        let erros = r.renderizar(Estilo::Simples);
        let mut saida: Vec<&str> = r.saida.lines().take(4).collect();
        if r.saida.lines().count() > 4 {
            saida.push("(continua)");
        }
        let resposta = format!("{}\n{}", saida.join("\n"), erros)
            .trim()
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n");
        let certo = CERTOS.contains(&&c.nome[..3]);
        // as regras valem para todos, também ao regravar
        if erros.is_empty() != certo {
            falhas.push(format!("{}: devia avisar? {}", c.nome, !certo));
        }
        if erros.contains("separe as instruções com uma quebra de linha") {
            falhas.push(format!("{}: conselho geral de quebra de linha", c.nome));
        }
        if erros.contains("erro interno") {
            falhas.push(format!("{}: erro interno", c.nome));
        }
        if !certo
            && !["= sugestão:", "= nota:", "^ falta", "aberto aqui"]
                .iter()
                .any(|m| erros.contains(m))
        {
            falhas.push(format!("{}: não mostra a forma certa\n{erros}", c.nome));
        }
        if resposta != c.resposta {
            falhas.push(format!(
                "{}: resposta diferente\n--- esperada ---\n{}\n--- obtida ---\n{resposta}",
                c.nome, c.resposta
            ));
        }
        novo.push_str(&format!(
            "{MARCA}{}\n{}\n{RESPOSTA}\n{resposta}\n\n",
            c.nome, c.programa
        ));
    }
    let _ = std::fs::remove_dir_all(&pasta);
    if std::env::var_os("GANDR_ATUALIZAR").is_some() {
        std::fs::write(&caminho, novo).unwrap();
        falhas.retain(|f| !f.contains("resposta diferente"));
    }
    assert!(falhas.is_empty(), "{}", falhas.join("\n\n"));
}
