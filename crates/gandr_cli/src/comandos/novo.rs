//! `gandr novo projeto <pasta>` e `gandr novo turma <pasta>`: pastas prontas
//! a partir de modelos.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gandr_cli::exercicio::arquivos_de_exemplo;

/// Arquivos do modelo de projeto: caminho relativo e conteúdo.
pub fn modelo_projeto() -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "pacote.toml",
            include_str!("../modelos/projeto_pacote.toml"),
        ),
        (
            "principal.gandr",
            include_str!("../modelos/projeto_principal.gandr"),
        ),
        ("util.gandr", include_str!("../modelos/projeto_util.gandr")),
        (
            "util.teste.gandr",
            include_str!("../modelos/projeto_util.teste.gandr"),
        ),
    ]
}

/// Arquivos do modelo de turma (com um exercício para o corretor).
pub fn modelo_turma() -> Vec<(String, &'static str)> {
    let mut v: Vec<(String, &'static str)> = vec![
        (
            "pacote.toml".into(),
            include_str!("../modelos/turma_pacote.toml"),
        ),
        (
            "exemplos/ola.gandr".into(),
            include_str!("../modelos/turma_ola.gandr"),
        ),
        (
            "exemplos/bolha.gandr".into(),
            include_str!("../modelos/turma_bolha.gandr"),
        ),
        (
            "exemplos/fatorial.gandr".into(),
            include_str!("../modelos/turma_fatorial.gandr"),
        ),
    ];
    for (nome, texto) in arquivos_de_exemplo() {
        v.push((format!("exercicios/maior-de-dois/{nome}"), texto));
    }
    v
}

fn nome_da_pasta(p: &Path) -> String {
    gandr_pacotes::caminho_real(p)
        .ok()
        .as_deref()
        .unwrap_or(p)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "projeto".into())
}

fn criar(pasta: &Path, arquivos: &[(String, &str)]) -> Result<(), ExitCode> {
    if pasta.join("pacote.toml").exists() {
        eprintln!("erro: {} já tem um pacote.toml", pasta.display());
        return Err(ExitCode::from(73));
    }
    if let Err(e) = std::fs::create_dir_all(pasta) {
        eprintln!("erro: não consegui criar {}: {e}", pasta.display());
        return Err(ExitCode::from(73));
    }
    let nome = nome_da_pasta(pasta);
    for (rel, texto) in arquivos {
        let destino = pasta.join(rel);
        if destino.exists() {
            eprintln!(
                "aviso: {} já existe; mantive o que estava lá",
                destino.display()
            );
            continue;
        }
        if let Some(pai) = destino.parent() {
            let _ = std::fs::create_dir_all(pai);
        }
        let texto = texto.replace("<<nome>>", &nome);
        if let Err(e) = std::fs::write(&destino, texto) {
            eprintln!("erro: não consegui gravar {}: {e}", destino.display());
            return Err(ExitCode::from(73));
        }
        println!("  {}", destino.display());
    }
    Ok(())
}

pub fn cmd_novo(args: &[String]) -> ExitCode {
    const USO: &str =
        "uso: gandr novo projeto <pasta> | gandr novo turma <pasta> | gandr novo exercicio <pasta>";
    let (Some(tipo), Some(pasta)) = (args.first(), args.get(1)) else {
        eprintln!("{USO}");
        return ExitCode::from(64);
    };
    let pasta = PathBuf::from(pasta);
    match tipo.as_str() {
        "projeto" => {
            println!("projeto criado em {}:", pasta.display());
            let arqs: Vec<(String, &str)> = modelo_projeto()
                .into_iter()
                .map(|(n, t)| (n.to_string(), t))
                .collect();
            if let Err(c) = criar(&pasta, &arqs) {
                return c;
            }
            println!(
                "\nPara rodar: gandr {}\nPara testar: cd {} && gandr testar",
                pasta.join("principal.gandr").display(),
                pasta.display()
            );
            ExitCode::SUCCESS
        }
        "turma" => {
            println!("turma criada em {}:", pasta.display());
            if let Err(c) = criar(&pasta, &modelo_turma()) {
                return c;
            }
            println!(
                "\nOs níveis da turma ficam em {}: o nível padrão e níveis próprios,\ncom recursos permitidos e proibidos (por exemplo, proibir `ordenar`).\nPara corrigir o exercício: gandr corrigir {} {}",
                pasta.join("pacote.toml").display(),
                pasta.join("exercicios/maior-de-dois/exercicio.toml").display(),
                pasta.join("exercicios/maior-de-dois/respostas").display()
            );
            ExitCode::SUCCESS
        }
        "exercicio" | "exercício" => {
            let mut a = vec!["novo".to_string()];
            a.extend(args[1..].iter().cloned());
            super::cmd_exercicio(&a)
        }
        outro => {
            eprintln!("erro: não sei criar {outro:?}\n{USO}");
            ExitCode::from(64)
        }
    }
}
