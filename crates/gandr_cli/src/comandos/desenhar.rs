//! `gandr desenhar`: desenha as estruturas marcadas com `@visualizar` ao
//! longo da execução, um arquivo por chamada de `desenhar` (ou, se o
//! programa não chama, por passo em que uma estrutura muda).

use std::path::Path;
use std::process::ExitCode;

use gandr_cli::desenhos::gravar_desenhos;

use super::{entrada_para_rastreio, maximo_passos, posicionais, valor_de};
use crate::carregar;

const USO: &str = "uso: gandr desenhar <arquivo.gandr> [--formato svg|texto] [--saida pasta] [--entrada arquivo] [--max-passos n]";

/// Nome de arquivo seguro a partir do título do desenho (`Pilha #3`).
fn nome_de_arquivo(titulo: &str) -> String {
    let mut s = String::new();
    for c in titulo.chars() {
        if c.is_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') {
            s.push('-');
        }
    }
    s.trim_matches('-').to_string()
}

pub fn cmd_desenhar(args: &[String]) -> ExitCode {
    let com_valor = ["--formato", "--saida", "--entrada", "--max-passos"];
    let pos = posicionais(args, &com_valor);
    let Some(arquivo) = pos.first() else {
        eprintln!("{USO}");
        return ExitCode::from(64);
    };
    let formato = valor_de(args, &["--formato"]).unwrap_or_else(|| "svg".into());
    if formato != "svg" && formato != "texto" {
        eprintln!("erro: formato desconhecido {formato:?} (use svg ou texto)");
        return ExitCode::from(64);
    }
    let saida = valor_de(args, &["--saida"]);
    let p = match carregar(arquivo) {
        Ok(p) => p,
        Err(c) => return c,
    };
    let entrada = match entrada_para_rastreio(args, &p, false) {
        Ok(t) => t,
        Err(c) => return c,
    };
    let maximo = match maximo_passos(args) {
        Ok(n) => n.unwrap_or(10_000),
        Err(c) => return c,
    };
    let d = gravar_desenhos(&p, &entrada, maximo, Some(50_000_000));
    let escolhidos = d.escolhidos();
    if formato == "texto" && saida.is_none() {
        for g in &escolhidos {
            println!(
                "── passo {} · linha {} · {}",
                g.passo, g.linha, g.desenho.titulo
            );
            print!("{}", g.desenho.em_texto());
        }
    } else {
        let pasta = saida.unwrap_or_else(|| "desenhos".into());
        let pasta = Path::new(&pasta);
        if let Err(e) = std::fs::create_dir_all(pasta) {
            eprintln!("erro: não consegui criar a pasta {}: {e}", pasta.display());
            return ExitCode::from(74);
        }
        let extensao = if formato == "svg" { "svg" } else { "txt" };
        for (i, g) in escolhidos.iter().enumerate() {
            let nome = format!(
                "{:03}-linha{}-{}.{extensao}",
                i + 1,
                g.linha,
                nome_de_arquivo(&g.desenho.titulo)
            );
            let conteudo = if formato == "svg" {
                g.desenho.em_svg()
            } else {
                g.desenho.em_texto()
            };
            if let Err(e) = std::fs::write(pasta.join(&nome), conteudo) {
                eprintln!("erro: não consegui gravar {nome}: {e}");
                return ExitCode::from(74);
            }
        }
        let plural = if escolhidos.len() == 1 {
            "desenho"
        } else {
            "desenhos"
        };
        println!(
            "gravei {} {plural} em {}",
            escolhidos.len(),
            pasta.display()
        );
    }
    if escolhidos.is_empty() {
        eprintln!(
            "nenhuma estrutura para desenhar: marque uma classe com @visualizar ou chame desenhar(valor)"
        );
    }
    if d.truncado {
        eprintln!("(parei de desenhar depois de {maximo} passos; o programa continuou até o fim)");
    }
    match d.erro {
        Some(e) => {
            eprintln!(
                "o programa parou com um erro: {} ({})",
                e.mensagem, e.codigo
            );
            ExitCode::from(2)
        }
        None => ExitCode::SUCCESS,
    }
}

#[cfg(test)]
mod testes {
    use super::nome_de_arquivo;

    #[test]
    fn nomes_seguros() {
        assert_eq!(nome_de_arquivo("Pilha #3"), "Pilha-3");
        assert_eq!(nome_de_arquivo("Árvore #12"), "Árvore-12");
        assert_eq!(nome_de_arquivo("vetor"), "vetor");
    }
}
