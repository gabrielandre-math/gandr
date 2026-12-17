//! `gandr documentar`: gera páginas de referência a partir dos comentários de
//! documentação dos arquivos .gandr.

use gandr_cli::documentar::{gerar, pagina, Formato};
use gandr_diagnosticos::Fonte;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Arquivos .gandr de uma pasta (sem pastas ocultas, `target` e `node_modules`).
fn coletar(raiz: &Path, p: &Path, fora: &Path, saida: &mut Vec<(PathBuf, String)>) {
    if p.is_dir() {
        if p == fora {
            return;
        }
        let mut filhos: Vec<_> = std::fs::read_dir(p)
            .map(|r| r.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        filhos.sort();
        for f in filhos {
            let nome = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if nome.starts_with('.') || nome == "target" || nome == "node_modules" {
                continue;
            }
            if f.is_dir() || f.extension().is_some_and(|e| e == "gandr") {
                coletar(raiz, &f, fora, saida);
            }
        }
    } else {
        let rel = p.strip_prefix(raiz).unwrap_or(p);
        let rel = if rel.as_os_str().is_empty() {
            p.file_name().map(PathBuf::from).unwrap_or_default()
        } else {
            rel.to_path_buf()
        };
        let nome = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join("/");
        saida.push((p.to_path_buf(), nome));
    }
}

const USO: &str = "uso: gandr documentar [arquivos ou pastas] [--saida pasta] [--formato html|markdown] [--titulo texto] [--privados]";

pub fn cmd_documentar(args: &[String]) -> ExitCode {
    let mut alvos: Vec<&str> = Vec::new();
    let mut saida = PathBuf::from("docs-gandr");
    let mut formato = Formato::Html;
    let mut titulo = String::from("Documentação");
    let mut privados = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--saida" | "-o" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("erro: --saida precisa de uma pasta\n{USO}");
                    return ExitCode::from(64);
                };
                saida = PathBuf::from(v);
                i += 1;
            }
            "--formato" => {
                formato = match args.get(i + 1).map(String::as_str) {
                    Some("html") => Formato::Html,
                    Some("markdown" | "md") => Formato::Markdown,
                    _ => {
                        eprintln!("erro: --formato aceita html ou markdown\n{USO}");
                        return ExitCode::from(64);
                    }
                };
                i += 1;
            }
            "--titulo" => {
                let Some(v) = args.get(i + 1) else {
                    eprintln!("erro: --titulo precisa de um texto\n{USO}");
                    return ExitCode::from(64);
                };
                titulo = v.clone();
                i += 1;
            }
            "--privados" => privados = true,
            "-h" | "--ajuda" => {
                println!("{USO}\n\nGera uma página por arquivo com as funções, classes e membros públicos e o que os comentários /// e /** */ dizem deles (@parametro, @retorna, @lança, @exemplo, @veja, @complexidade, @obsoleto).");
                return ExitCode::SUCCESS;
            }
            a if a.starts_with('-') => {
                eprintln!("erro: opção desconhecida {a}\n{USO}");
                return ExitCode::from(64);
            }
            a => alvos.push(a),
        }
        i += 1;
    }
    if alvos.is_empty() {
        alvos.push(".");
    }
    let fora = saida.canonicalize().unwrap_or_else(|_| saida.clone());
    let mut arquivos = Vec::new();
    for a in &alvos {
        let p = Path::new(a);
        if !p.exists() {
            eprintln!("erro: não achei {a:?}");
            return ExitCode::from(66);
        }
        let raiz = if p.is_dir() {
            p
        } else {
            p.parent().unwrap_or(p)
        };
        let canon = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        let raiz_canon = raiz.canonicalize().unwrap_or_else(|_| raiz.to_path_buf());
        coletar(&raiz_canon, &canon, &fora, &mut arquivos);
    }
    if arquivos.is_empty() {
        eprintln!("erro: nenhum arquivo .gandr em {}", alvos.join(", "));
        return ExitCode::from(66);
    }
    let mut paginas = Vec::new();
    let mut com_erro = 0;
    for (caminho, nome) in &arquivos {
        let Ok(texto) = std::fs::read_to_string(caminho) else {
            eprintln!("erro: não consegui ler {}", caminho.display());
            return ExitCode::from(66);
        };
        match pagina(nome, &texto, privados) {
            Ok(p) => paginas.push(p),
            Err(diags) => {
                com_erro += 1;
                crate::mostrar(
                    &diags,
                    &Fonte::new(caminho.to_string_lossy().to_string(), texto.clone()),
                );
            }
        }
    }
    for (destino, conteudo) in gerar(&paginas, formato, &titulo) {
        let alvo = saida.join(&destino);
        if let Some(pai) = alvo.parent() {
            if std::fs::create_dir_all(pai).is_err() {
                eprintln!("erro: não consegui criar {}", pai.display());
                return ExitCode::from(73);
            }
        }
        if std::fs::write(&alvo, conteudo).is_err() {
            eprintln!("erro: não consegui gravar {}", alvo.display());
            return ExitCode::from(73);
        }
    }
    let declaracoes: usize = paginas.iter().map(|p| p.itens.len()).sum();
    println!(
        "documentação de {} arquivos ({declaracoes} declarações) em {}",
        paginas.len(),
        saida
            .join(format!("index.{}", formato.extensao()))
            .display()
    );
    if com_erro > 0 {
        eprintln!("{com_erro} arquivos com erro de sintaxe ficaram de fora");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
