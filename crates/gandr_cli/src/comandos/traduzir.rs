//! `gandr traduzir arquivo.gandr --para python|javascript|java [--saida pasta] [--forçar]`.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gandr_cli::traducao::traduzir_arquivo;
use gandr_cli::{ler_do_disco, renderizar_no_projeto};
use gandr_tradutores::{tradutor, Opcoes};

use crate::estilo;

pub fn cmd_traduzir_para(args: &[String]) -> ExitCode {
    let mut arquivo = None;
    let mut alvo = None;
    let mut saida = None;
    let mut forcar = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--para" => {
                i += 1;
                alvo = args.get(i).cloned();
            }
            "--saida" | "--saída" => {
                i += 1;
                saida = args.get(i).cloned();
            }
            "--forçar" | "--forcar" => forcar = true,
            a if a.starts_with("--") => {
                eprintln!("erro: opção desconhecida {a:?}");
                return ExitCode::from(64);
            }
            a => arquivo = Some(a.to_string()),
        }
        i += 1;
    }
    let Some(arquivo) = arquivo else {
        eprintln!("erro: diga qual arquivo traduzir, por exemplo: gandr traduzir programa.gandr --para python");
        return ExitCode::from(64);
    };
    let Some(nome_alvo) = alvo else {
        eprintln!("erro: --para precisa da linguagem: python, javascript ou java");
        return ExitCode::from(64);
    };
    let Some(t) = tradutor(&nome_alvo) else {
        eprintln!(
            "erro: não sei traduzir para {nome_alvo:?}; as opções são python, javascript e java"
        );
        return ExitCode::from(64);
    };
    let caminho = Path::new(&arquivo);
    if !caminho.exists() {
        eprintln!("erro: não consegui abrir {arquivo:?}: o arquivo não existe");
        return ExitCode::from(66);
    }
    let r = traduzir_arquivo(caminho, t.as_ref(), &Opcoes { forcar }, &ler_do_disco);
    let e = estilo();
    for d in &r.traducao.diagnosticos {
        eprintln!("{}", renderizar_no_projeto(d, &r.modulos, e));
    }
    if r.traducao.tem_erros() || r.traducao.arquivos.is_empty() {
        if r.traducao
            .diagnosticos
            .iter()
            .any(|d| d.codigo.starts_with("E4"))
        {
            eprintln!(
                "o programa não foi traduzido para {}; use --forçar para traduzir assim mesmo, com comentários no lugar do que não tem tradução",
                t.nome()
            );
        }
        return ExitCode::from(1);
    }
    let Some(destino) = saida else {
        // sem pasta: mostra o arquivo principal na tela
        if let Some(p) = r.traducao.principal() {
            print!("{}", p.conteudo);
        }
        let apoio = r
            .traducao
            .arquivos
            .iter()
            .filter(|a| a.caminho.starts_with("gandr_apoio"));
        for a in apoio {
            eprintln!(
                "(o programa usa {}; com --saida <pasta> ele é gravado junto)",
                a.caminho
            );
        }
        return ExitCode::SUCCESS;
    };
    let pasta = PathBuf::from(&destino);
    for a in &r.traducao.arquivos {
        let p = pasta.join(&a.caminho);
        if let Some(pai) = p.parent() {
            if let Err(e) = std::fs::create_dir_all(pai) {
                eprintln!(
                    "erro: não consegui criar a pasta {:?}: {}",
                    pai,
                    gandr_diagnosticos::erro_sistema(&e)
                );
                return ExitCode::from(73);
            }
        }
        if let Err(e) = std::fs::write(&p, &a.conteudo) {
            eprintln!(
                "erro: não consegui gravar {:?}: {}",
                p,
                gandr_diagnosticos::erro_sistema(&e)
            );
            return ExitCode::from(73);
        }
    }
    let principal = r
        .traducao
        .principal()
        .map(|p| p.caminho.clone())
        .unwrap_or_default();
    eprintln!(
        "traduzido para {} em {destino} ({} arquivos; rode com: {})",
        t.nome(),
        r.traducao.arquivos.len(),
        como_rodar(t.extensao(), &principal)
    );
    ExitCode::SUCCESS
}

/// O comando que roda a tradução, dentro da pasta de saída.
fn como_rodar(extensao: &str, principal: &str) -> String {
    let classe = Path::new(principal)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    match extensao {
        "py" => format!("python3 {principal}"),
        "java" => format!("javac -encoding UTF-8 *.java && java {classe}"),
        "cs" => "dotnet run".to_string(),
        _ => format!("node {principal}"),
    }
}
