//! `gandr ajuda <nome> [arquivo.gandr]`: a mesma ajuda da função `ajuda()`,
//! na linha de comando. Com um arquivo, explica também as classes e funções
//! declaradas nele (com os comentários de documentação `///`).

use gandr_semantica::ajuda::{desconhecido, do_programa, explicar};
use gandr_semantica::{verificar, Contexto};
use std::process::ExitCode;

/// Texto da ajuda de `nome`; `Err` com a mensagem quando não há ajuda.
pub fn texto(nome: &str, fonte: Option<&str>) -> Result<String, String> {
    if let Some(fonte) = fonte {
        let r = gandr_sintaxe::analisar(fonte);
        let mut ctx = Contexto::new();
        let _ = verificar(&r.programa, &mut ctx);
        if let Some(t) = do_programa(nome, &ctx, &r.programa.documentacao) {
            return Ok(t);
        }
    }
    explicar(nome).map_err(|s| desconhecido(nome, s.as_deref()))
}

pub fn cmd_ajuda(args: &[String]) -> ExitCode {
    let nome = args.join(" ");
    let (nome, arquivo) = match args {
        [n, a] if a.ends_with(".gandr") => (n.clone(), Some(a.as_str())),
        _ => (nome, None),
    };
    let fonte = match arquivo {
        Some(a) => match std::fs::read_to_string(a) {
            Ok(t) => Some(t.replace("\r\n", "\n")),
            Err(e) => {
                eprintln!(
                    "erro: não consegui abrir {a:?}: {}",
                    gandr_diagnosticos::erro_sistema(&e)
                );
                return ExitCode::from(66);
            }
        },
        None => None,
    };
    match texto(&nome, fonte.as_deref()) {
        Ok(t) => {
            println!("{t}");
            ExitCode::SUCCESS
        }
        Err(m) => {
            eprintln!("{m}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn explica_nomes_e_classes_do_arquivo() {
        assert!(texto("texto.dividir", None)
            .unwrap()
            .contains("método de texto"));
        assert!(texto("contar operações", None)
            .unwrap()
            .contains("palavra-chave"));
        let erro = texto("enquato", None).unwrap_err();
        assert!(erro.contains("Você quis dizer `enquanto`?"));
        let fonte = "/// Uma conta bancária.\nclasse Conta {\n    privado saldo: real = 0\n    depositar(v: real) { isto.saldo += v }\n}\n";
        let t = texto("Conta", Some(fonte)).unwrap();
        assert!(t.contains("Uma conta bancária."), "{t}");
        assert!(t.contains("privado saldo: real"), "{t}");
        assert!(t.contains("depositar(v: real): vazio"), "{t}");
    }
}
