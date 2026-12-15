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

/// Código de um módulo da biblioteca escrito em Gandr (`estruturas`), ou de
/// uma declaração dele (`estruturas.Pilha`, `algoritmos.ordenarPorInserção`).
pub fn fonte(nome: &str) -> Result<String, String> {
    let (modulo, item) = match nome.split_once('.') {
        Some((m, i)) => (m, Some(i)),
        None => (nome, None),
    };
    let lista = || {
        gandr_padrao_gandr::MODULOS
            .iter()
            .map(|m| m.nome)
            .collect::<Vec<_>>()
            .join(", ")
    };
    let Some(m) = gandr_padrao_gandr::modulo(modulo) else {
        return Err(format!(
            "`{modulo}` não é um módulo da biblioteca escrito em Gandr (os que são: {}). Os outros módulos são nativos; veja o que eles têm com gandr ajuda {modulo}.",
            lista()
        ));
    };
    let codigo = gandr_cli::fonte_embutida(m);
    match item {
        None => Ok(codigo),
        Some(i) => gandr_padrao_gandr::trecho(&codigo, i).ok_or_else(|| {
            format!(
                "o módulo `{}` não declara `{i}`. Veja o conteúdo com gandr ajuda {}.",
                m.nome, m.nome
            )
        }),
    }
}

pub fn cmd_fonte(args: &[String]) -> ExitCode {
    let Some(nome) = args.first() else {
        eprintln!("uso: gandr fonte <módulo>[.<nome>], por exemplo: gandr fonte estruturas.Pilha");
        return ExitCode::from(64);
    };
    match fonte(nome) {
        Ok(t) => {
            print!("{t}");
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

    #[test]
    fn ajuda_e_fonte_dos_modulos_embutidos() {
        let t = texto("estruturas", None).unwrap();
        assert!(t.contains("módulo da biblioteca escrito em Gandr"), "{t}");
        assert!(t.contains("Pilha"), "{t}");
        let t = texto("estruturas.Pilha", None).unwrap();
        assert!(t.contains("classe do módulo estruturas"), "{t}");
        assert!(t.contains("Complexidade: O(1)"), "{t}");
        let t = texto("estruturas.Pilha.empilhar", None).unwrap();
        assert!(t.contains("método de Pilha"), "{t}");
        let f = fonte("estruturas.Pilha").unwrap();
        assert!(f.contains("classe Pilha<T>"), "{f}");
        assert!(fonte("matemática").is_err());
        assert!(fonte("estruturas.NãoExiste").is_err());
    }
}
