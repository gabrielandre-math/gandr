//! `gandr similaridade pasta/`: pares de respostas parecidas de um exercício.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use gandr_cli::corretor;
use gandr_cli::similaridade::{self as sim, relatorio};

use super::{posicionais, valor_de};

const AJUDA: &str = "\
Uso: gandr similaridade <pasta de respostas> [opções]

Compara todas as respostas de um exercício (.gandr, e também .alg, .por e
.delegua) duas a duas e lista os pares mais parecidos, com os trechos
coincidentes lado a lado. Três medidas resistentes a disfarces:
  tokens       trechos iguais depois de trocar nomes, números e textos por
               marcas genéricas e apagar comentários e espaços (ladrilhos)
  winnowing    impressões digitais de sequências de tokens, como no MOSS
  estrutura    sequências de nós da árvore sintática por função, com para,
               enquanto e x = x + 1 / x += 1 igualados
A semelhança é a média das duas mais altas. É um indício para o professor olhar, não
uma prova de cópia.

  --limite <x>       semelhança mínima de um par (padrão 0.8; aceita 0.8 ou 80)
  --base <arquivo>   código dado pelo professor, descontado de todas as respostas
  --saida <destino>  relatório.html (autocontido, com realce), relatório.json
                     ou relatório.txt; html, json ou texto escrevem na tela
                     (padrão: texto na tela)
  --formato <f>      html, json ou texto (quando a extensão não diz)
";

/// `gandr similaridade pasta/ [--limite 0.8] [--saida relatório.html|json|texto] [--base modelo.gandr]`.
pub fn cmd_similaridade(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--ajuda" || a == "-h") {
        print!("{AJUDA}");
        return ExitCode::SUCCESS;
    }
    let com_valor = [
        "--limite",
        "--saida",
        "--saída",
        "--base",
        "--formato",
        "--limiar",
    ];
    let pos = posicionais(args, &com_valor);
    let Some(pasta) = pos.first() else {
        eprint!("{AJUDA}");
        return ExitCode::from(64);
    };
    let limiar = match valor_de(args, &["--limite", "--limiar"]) {
        None => sim::LIMIAR_PADRAO,
        Some(t) => match sim::limiar_de(&t) {
            Some(x) => x,
            None => {
                eprintln!("erro: --limite precisa de um número de 0 a 1 (ou de 0 a 100)");
                return ExitCode::from(64);
            }
        },
    };
    let saida = valor_de(args, &["--saida", "--saída"]);
    let formato = match escolher_formato(saida.as_deref(), valor_de(args, &["--formato"])) {
        Ok(f) => f,
        Err(m) => {
            eprintln!("erro: {m}");
            return ExitCode::from(64);
        }
    };
    let base = match valor_de(args, &["--base"]) {
        None => None,
        Some(b) => match std::fs::read_to_string(&b) {
            Ok(t) => Some((b, t.replace("\r\n", "\n"))),
            Err(e) => {
                eprintln!(
                    "erro: não consegui ler {}: {}",
                    b,
                    gandr_diagnosticos::erro_sistema(&e)
                );
                return ExitCode::from(66);
            }
        },
    };
    let arquivos = match corretor::respostas_da_pasta(Path::new(pasta)) {
        Ok(v) => v,
        Err(m) => {
            eprintln!("erro: {m}");
            return ExitCode::from(66);
        }
    };
    if arquivos.len() < 2 {
        eprintln!(
            "erro: a comparação precisa de pelo menos duas respostas (.gandr, .alg, .por ou .delegua) em {}",
            pasta
        );
        return ExitCode::from(1);
    }
    let respostas = ler_respostas(&arquivos);
    let pares = sim::comparar(&respostas, base.as_ref().map(|(_, t)| t.as_str()), limiar);
    let nome_base = base.as_ref().map(|(n, _)| n.as_str());
    let texto = match formato {
        Formato::Html => relatorio::html(&pares, &respostas, limiar, nome_base),
        Formato::Json => relatorio::json(&pares, &respostas, limiar, nome_base),
        Formato::Texto => relatorio::texto(&pares, &respostas, limiar),
    };
    match saida
        .as_deref()
        .filter(|s| !["html", "json", "texto"].contains(s))
    {
        Some(arquivo) => {
            let destino = PathBuf::from(arquivo);
            if let Some(pai) = destino.parent() {
                if !pai.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(pai);
                }
            }
            if let Err(e) = std::fs::write(&destino, &texto) {
                eprintln!(
                    "erro: não consegui gravar {}: {}",
                    destino.display(),
                    gandr_diagnosticos::erro_sistema(&e)
                );
                return ExitCode::from(73);
            }
            println!(
                "{} acima de {:.0}% entre {} respostas: {} (revise antes de concluir qualquer coisa)",
                match pares.len() {
                    0 => "nenhum par".to_string(),
                    1 => "1 par".to_string(),
                    n => format!("{n} pares"),
                },
                limiar * 100.0,
                respostas.len(),
                corretor::mostrar_caminho(&destino)
            );
        }
        None => print!("{texto}"),
    }
    ExitCode::SUCCESS
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Formato {
    Html,
    Json,
    Texto,
}

fn escolher_formato(saida: Option<&str>, formato: Option<String>) -> Result<Formato, String> {
    let de_nome = |t: &str| match t {
        "html" | "htm" => Some(Formato::Html),
        "json" => Some(Formato::Json),
        "texto" | "txt" | "text" => Some(Formato::Texto),
        _ => None,
    };
    if let Some(f) = formato {
        return de_nome(&f.to_lowercase())
            .ok_or_else(|| format!("formato {f:?} desconhecido (use html, json ou texto)"));
    }
    let Some(s) = saida else {
        return Ok(Formato::Texto);
    };
    if let Some(f) = de_nome(s) {
        return Ok(f);
    }
    let ext = Path::new(s)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    Ok(de_nome(&ext).unwrap_or(Formato::Texto))
}

/// Lê as respostas: o código Gandr (traduzido, se veio de um dialeto) e o
/// nome do aluno, da linha `// aluno:` ou do nome do arquivo.
fn ler_respostas(arquivos: &[PathBuf]) -> Vec<sim::Resposta> {
    arquivos
        .iter()
        .map(|p| {
            let original = std::fs::read_to_string(p).unwrap_or_default();
            sim::Resposta {
                aluno: corretor::nome_do_aluno(&original, p),
                arquivo: p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default(),
                codigo: corretor::codigo_gandr(p).unwrap_or_default(),
            }
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formato_pela_extensao_ou_pelo_nome() {
        assert_eq!(escolher_formato(None, None), Ok(Formato::Texto));
        assert_eq!(escolher_formato(Some("r.html"), None), Ok(Formato::Html));
        assert_eq!(
            escolher_formato(Some("saida/r.JSON"), None),
            Ok(Formato::Json)
        );
        assert_eq!(escolher_formato(Some("json"), None), Ok(Formato::Json));
        assert_eq!(escolher_formato(Some("texto"), None), Ok(Formato::Texto));
        assert_eq!(
            escolher_formato(Some("r.dat"), Some("html".into())),
            Ok(Formato::Html)
        );
        assert!(escolher_formato(None, Some("pdf".into())).is_err());
    }
}
