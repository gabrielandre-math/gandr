//! Conformidade dos dialetos de `conformidade/37_dialetos_restantes`.
//!
//! Cada programa fica com a extensão do próprio dialeto (`.pitu`, `.poti`,
//! `.calango`, ...) e é traduzido pelo dialeto que a extensão (ou a diretiva
//! `#dialeto` na primeira linha) indica. Ao lado dele:
//!
//! - `NOME.saida`: o que o programa traduzido escreve (obrigatório, pode ser vazio);
//! - `NOME.entrada`: o que o programa lê (opcional);
//! - `NOME.erros`: os erros, como o terminal os mostra sem cores, já no
//!   arquivo original (opcional; sem ele, o programa precisa rodar sem erro).
//!   Os avisos da tradução não entram, para o arquivo mostrar só o que importa.
//!
//! Para regravar os arquivos esperados depois de uma mudança intencional:
//! `GANDR_ATUALIZAR=1 cargo test -p gandr_dialetos --test dialetos_restantes`
//! (e revise o diff).

use gandr_cli::dialeto::Dialetal;
use gandr_diagnosticos::{renderizar_terminal, Estilo, Fonte};
use gandr_dialetos::{dialeto_do_arquivo, traduzir, Dialeto};
use std::path::{Path, PathBuf};

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade/37_dialetos_restantes")
}

fn ler(p: &Path) -> Option<String> {
    std::fs::read_to_string(p)
        .ok()
        .map(|t| t.replace("\r\n", "\n"))
}

const AUXILIARES: &[&str] = &["saida", "entrada", "erros", "md", "txt"];

fn programas(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    v.sort();
    for p in v {
        if p.is_dir() {
            programas(&p, saida);
        } else if p
            .extension()
            .is_some_and(|e| !AUXILIARES.contains(&e.to_string_lossy().as_ref()))
        {
            saida.push(p);
        }
    }
}

/// Traduz, roda e devolve `(saída, erros renderizados)`.
fn executar(p: &Path, texto: &str, entrada: &str) -> (Dialeto, String, String) {
    let nome = p.file_name().unwrap().to_string_lossy().to_string();
    let d = dialeto_do_arquivo(&nome, texto)
        .unwrap_or_else(|| panic!("{nome}: nenhum dialeto pela extensão nem pela diretiva"));
    let t = traduzir(d, &nome, texto);
    if t.tem_erros() {
        let fonte = Fonte::new(&nome, texto);
        let erros: String = t
            .diagnosticos
            .iter()
            .filter(|x| x.eh_erro())
            .map(|x| renderizar_terminal(x, &fonte, Estilo::Simples))
            .collect::<Vec<_>>()
            .join("\n");
        return (d, String::new(), erros);
    }
    let r = gandr_cli::rodar("traduzido.gandr", &t.codigo, entrada, Some(50_000_000));
    let dl = Dialetal::de(&nome, texto, &t);
    let erros: String = r
        .diagnosticos
        .iter()
        .filter(|x| x.eh_erro())
        .map(|x| dl.renderizar(x, Estilo::Simples))
        .collect::<Vec<_>>()
        .join("\n");
    (d, r.saida, erros)
}

#[test]
fn dialetos_restantes() {
    let mut lista = Vec::new();
    programas(&raiz(), &mut lista);
    let atualizar = std::env::var_os("GANDR_ATUALIZAR").is_some();
    let mut falhas = Vec::new();
    let mut vistos = std::collections::BTreeMap::<&str, usize>::new();
    for p in &lista {
        let texto = ler(p).unwrap();
        let entrada = ler(&p.with_extension("entrada")).unwrap_or_default();
        let (d, saida, erros) = executar(p, &texto, &entrada);
        *vistos.entry(d.chave()).or_default() += 1;
        let caminho_saida = p.with_extension("saida");
        let caminho_erros = p.with_extension("erros");
        if atualizar {
            std::fs::write(&caminho_saida, &saida).unwrap();
            if erros.is_empty() {
                let _ = std::fs::remove_file(&caminho_erros);
            } else {
                std::fs::write(&caminho_erros, &erros).unwrap();
            }
            continue;
        }
        let rel = p.strip_prefix(raiz()).unwrap_or(p).display().to_string();
        let esperado =
            ler(&caminho_saida).unwrap_or_else(|| panic!("falta {}", caminho_saida.display()));
        let erros_esperados = ler(&caminho_erros).unwrap_or_default();
        if saida != esperado {
            falhas.push(format!(
                "{rel}: saída diferente\n--- esperado ---\n{esperado}\n--- obtido ---\n{saida}"
            ));
        }
        if erros != erros_esperados {
            falhas.push(format!(
                "{rel}: erros diferentes\n--- esperado ---\n{erros_esperados}\n--- obtido ---\n{erros}"
            ));
        }
    }
    if !falhas.is_empty() {
        panic!(
            "{} de {} programas falharam:\n\n{}",
            falhas.len(),
            lista.len(),
            falhas.join("\n\n")
        );
    }
    // cada dialeto novo tem os seus programas
    for d in Dialeto::TODOS {
        if matches!(
            d,
            Dialeto::VisuAlg | Dialeto::PortugolStudio | Dialeto::Delegua
        ) {
            continue;
        }
        if !IMPLEMENTADOS.contains(&d) {
            continue;
        }
        let n = vistos.get(d.chave()).copied().unwrap_or(0);
        assert!(
            n >= 5,
            "o dialeto {} tem só {n} programas de conformidade",
            d.nome()
        );
    }
}

/// Dialetos que já têm tradutor (os outros ainda não têm programas).
const IMPLEMENTADOS: &[Dialeto] = &[
    Dialeto::Pitugues,
    Dialeto::Potigol,
    Dialeto::Calango,
    Dialeto::Mapler,
    Dialeto::PortugolIpt,
    Dialeto::Birl,
];
