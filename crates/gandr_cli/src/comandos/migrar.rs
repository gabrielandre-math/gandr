//! `gandr migrar`: passa arquivos escritos antes do `;` obrigatório para a forma
//! atual. Mexe em arquivos `.gandr` e nos blocos ```gandr de arquivos Markdown;
//! arquivos de outros dialetos (VisuAlg, Portugol...) seguem as regras deles e
//! ficam como estão. Com `--sem-acento`, em vez do `;`, as palavras reservadas e
//! os nomes do código passam para a forma oficial, sem acento e sem cedilha.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gandr_sintaxe::com_pontos_e_virgulas;

/// Os blocos ```gandr de um texto Markdown migrados, o resto igual.
pub fn migrar_markdown(texto: &str, sem_acento: bool) -> String {
    let mut saida = String::with_capacity(texto.len());
    let mut bloco: Option<String> = None;
    for linha in texto.split_inclusive('\n') {
        let limpa = linha.trim();
        match &mut bloco {
            None => {
                saida.push_str(linha);
                let lingua = limpa.strip_prefix("```").map(str::trim);
                if lingua.is_some_and(|l| l == "gandr" || l.starts_with("gandr ")) {
                    bloco = Some(String::new());
                }
            }
            Some(b) => {
                if limpa.starts_with("```") {
                    saida.push_str(&migrar_texto(b, sem_acento));
                    saida.push_str(linha);
                    bloco = None;
                } else {
                    b.push_str(linha);
                }
            }
        }
    }
    if let Some(b) = bloco {
        saida.push_str(&b);
    }
    saida
}

/// Um programa Gandr migrado; código de outro dialeto volta igual.
pub fn migrar_texto(texto: &str, sem_acento: bool) -> String {
    if gandr_dialetos::dialeto_da_diretiva(texto).is_some() {
        return texto.to_string();
    }
    if sem_acento {
        gandr_sintaxe::sem_acento(texto)
    } else {
        com_pontos_e_virgulas(texto)
    }
}

fn coletar(p: &Path, saida: &mut Vec<PathBuf>) {
    if p.is_dir() {
        let mut filhos: Vec<_> = std::fs::read_dir(p)
            .map(|r| r.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        filhos.sort();
        for f in filhos {
            let nome = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if nome.starts_with('.') || nome == "target" || nome == "node_modules" {
                continue;
            }
            if f.is_dir() || f.extension().is_some_and(|e| e == "gandr" || e == "md") {
                coletar(&f, saida);
            }
        }
    } else {
        saida.push(p.to_path_buf());
    }
}

pub fn cmd_migrar(args: &[String]) -> ExitCode {
    let verificar = args.iter().any(|a| a == "--verificar");
    let mostrar = args.iter().any(|a| a == "--mostrar" || a == "-");
    let sem_acento = args.iter().any(|a| a == "--sem-acento");
    let alvos: Vec<&String> = args.iter().filter(|a| !a.starts_with('-')).collect();
    if alvos.is_empty() {
        eprintln!(
            "erro: diga quais arquivos ou pastas migrar, por exemplo: gandr migrar .\n\
             O comando põe `;` no fim de cada instrução dos arquivos .gandr e dos blocos ```gandr dos .md.\n\
             Com --sem-acento, em vez disso escreve as palavras e os nomes sem acento e sem cedilha (funcao, senao)."
        );
        return ExitCode::from(64);
    }
    let mut lista = Vec::new();
    for a in alvos {
        coletar(Path::new(a), &mut lista);
    }
    let mut mudaram = 0;
    for caminho in &lista {
        let nome = caminho.to_string_lossy().to_string();
        let Ok(texto) = std::fs::read_to_string(caminho) else {
            eprintln!("erro: não consegui ler {nome:?}");
            return ExitCode::from(66);
        };
        let markdown = caminho.extension().is_some_and(|e| e == "md");
        if !markdown && gandr_dialetos::dialeto_do_arquivo(&nome, &texto).is_some() {
            continue;
        }
        let novo = if markdown {
            migrar_markdown(&texto, sem_acento)
        } else {
            migrar_texto(&texto, sem_acento)
        };
        if mostrar {
            print!("{novo}");
            continue;
        }
        if novo == texto {
            continue;
        }
        mudaram += 1;
        if verificar {
            println!("precisa migrar: {nome}");
        } else if let Err(e) = std::fs::write(caminho, &novo) {
            eprintln!(
                "erro: não consegui gravar {nome:?}: {}",
                gandr_diagnosticos::erro_sistema(&e)
            );
            return ExitCode::from(73);
        } else {
            println!("migrado: {nome}");
        }
    }
    if verificar && mudaram > 0 {
        println!(
            "{mudaram} arquivo{} precisa{} de `;` (rode gandr migrar sem --verificar)",
            if mudaram == 1 { "" } else { "s" },
            if mudaram == 1 { "" } else { "m" }
        );
        return ExitCode::from(1);
    }
    if !verificar && !mostrar {
        println!(
            "{mudaram} arquivo{} migrado{}",
            if mudaram == 1 { "" } else { "s" },
            if mudaram == 1 { "" } else { "s" }
        );
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn migra_so_os_blocos_gandr_do_markdown() {
        let md = "# Título\n\n```gandr\nvar x = 1\nescreva(x)\n```\n\n```python\nx = 1\n```\n";
        assert_eq!(
            migrar_markdown(md, false),
            "# Título\n\n```gandr\nvar x = 1;\nescreva(x);\n```\n\n```python\nx = 1\n```\n"
        );
    }

    #[test]
    fn deixa_outros_dialetos_como_estao() {
        let t = "#dialeto visualg\nalgoritmo \"a\"\ninicio\nescreval(1)\nfimalgoritmo\n";
        assert_eq!(migrar_texto(t, true), t);
    }
}
