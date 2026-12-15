//! `gandr compilar --para c`: o programa traduzido para C legível pelo
//! back-end `gandr_c` e, com `--construir`, compilado pelo `cc` do sistema.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use gandr_cli::{ler_do_disco, renderizar_no_projeto};

use super::compilar::OpcoesCompilar;
use crate::estilo;

/// O compilador de C: a variável `CC`, se houver, senão `cc`.
pub fn compilador_c() -> String {
    std::env::var("CC")
        .ok()
        .filter(|c| !c.trim().is_empty())
        .unwrap_or_else(|| "cc".to_string())
}

pub fn cmd_compilar_c(arquivo: &str, o: &OpcoesCompilar) -> ExitCode {
    if o.runtime.is_some() || o.alvo.is_some() {
        eprintln!("erro: --runtime e --alvo valem para o executável; com --para c o C gerado compila em qualquer sistema com um compilador de C");
        return ExitCode::from(64);
    }
    let caminho = Path::new(arquivo);
    if !caminho.exists() {
        eprintln!("erro: não consegui abrir {arquivo:?}: o arquivo não existe");
        return ExitCode::from(66);
    }
    let r = gandr_cli::traducao::gerar_c(caminho, &ler_do_disco);
    let e = estilo();
    for d in &r.diagnosticos {
        eprintln!("{}", renderizar_no_projeto(d, &r.modulos, e));
    }
    let Some(c) = r.c else {
        if r.diagnosticos.iter().any(|d| d.codigo.starts_with("E41")) {
            eprintln!("o programa não foi traduzido para C: ele usa construções fora do subconjunto do back-end (veja docs/compilacao.md); gandr compilar sem --para c gera um executável com o programa inteiro");
        }
        return ExitCode::from(1);
    };
    let base = caminho
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "programa".to_string());
    // sem --construir, -o é o arquivo .c; com --construir, é o executável
    let (arquivo_c, executavel) = if o.construir {
        let exe = PathBuf::from(o.saida.clone().unwrap_or_else(|| base.clone()));
        let mut c = exe.clone().into_os_string();
        c.push(".c");
        (PathBuf::from(c), Some(exe))
    } else {
        let c = o.saida.clone().unwrap_or_else(|| format!("{base}.c"));
        (PathBuf::from(c), None)
    };
    if let Err(err) = std::fs::write(&arquivo_c, c) {
        eprintln!("erro: não consegui gravar {}: {err}", arquivo_c.display());
        return ExitCode::from(73);
    }
    eprintln!("C gravado em {}", arquivo_c.display());
    let Some(exe) = executavel else {
        return ExitCode::SUCCESS;
    };
    let cc = compilador_c();
    let saida = Command::new(&cc)
        .arg("-std=c99")
        .arg("-O2")
        .arg("-o")
        .arg(&exe)
        .arg(&arquivo_c)
        .arg("-lm")
        .output();
    match saida {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("erro: não encontrei o compilador de C ({cc}); instale o gcc ou o clang, ou diga qual usar na variável CC. O arquivo {} já está pronto para compilar.", arquivo_c.display());
            ExitCode::from(69)
        }
        Err(err) => {
            eprintln!("erro: não consegui rodar {cc}: {err}");
            ExitCode::from(69)
        }
        Ok(s) if !s.status.success() => {
            eprint!("{}", String::from_utf8_lossy(&s.stderr));
            eprintln!("erro: o compilador de C ({cc}) recusou o arquivo gerado; isso é um defeito do Gandr, por favor relate com o programa");
            ExitCode::from(70)
        }
        Ok(_) => {
            eprintln!("executável gravado em {}", exe.display());
            ExitCode::SUCCESS
        }
    }
}
