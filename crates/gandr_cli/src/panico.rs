//! Defeitos internos (um `panic` do Rust) aparecem para o aluno em
//! português, como o erro E3099, com o que fazer: nunca a mensagem em inglês
//! do Rust. Os detalhes técnicos só aparecem com `GANDR_DETALHES=1`.

use std::panic::PanicHookInfo;

/// Variável de ambiente que mostra os detalhes técnicos do defeito.
pub const VARIAVEL_DETALHES: &str = "GANDR_DETALHES";

/// Troca a mensagem padrão de `panic` pela do E3099.
pub fn instalar() {
    std::panic::set_hook(Box::new(|info| {
        // `gandr ... | head`: a saída foi fechada antes do fim. Não é defeito;
        // sai quieto, como os outros programas do terminal (128 + SIGPIPE).
        if saida_fechada(&conteudo(info)) {
            std::process::exit(141);
        }
        let detalhes = std::env::var_os(VARIAVEL_DETALHES).is_some_and(|v| v != "0");
        eprint!("{}", mensagem(info, detalhes));
    }));
}

fn saida_fechada(mensagem: &str) -> bool {
    mensagem.starts_with("failed printing to std") && mensagem.contains("os error 32")
}

fn conteudo(info: &PanicHookInfo<'_>) -> String {
    if let Some(s) = info.payload().downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = info.payload().downcast_ref::<String>() {
        s.clone()
    } else {
        String::new()
    }
}

fn mensagem(info: &PanicHookInfo<'_>, detalhes: bool) -> String {
    let onde = info
        .location()
        .map(|l| format!("{}:{}", l.file(), l.line()));
    let mut s = texto_do_defeito(onde.as_deref());
    if detalhes {
        s.push_str(&format!("  detalhes: {}\n", conteudo(info)));
        let rastro = std::backtrace::Backtrace::force_capture();
        s.push_str(&format!("{rastro}\n"));
    }
    s
}

/// O texto mostrado ao aluno (sem os detalhes técnicos).
pub fn texto_do_defeito(onde: Option<&str>) -> String {
    let mut s = String::from("erro[E3099]: erro interno do Gandr\n");
    s.push_str("  isto é um defeito do Gandr, não do seu programa.\n");
    if let Some(onde) = onde {
        s.push_str(&format!(
            "  onde: {onde} (gandr {})\n",
            env!("CARGO_PKG_VERSION")
        ));
    }
    s.push_str(
        "  por favor, relate em github.com/gabrielandre-math/gandr/issues com o programa que causou o\n  erro e o comando usado.\n",
    );
    s.push_str(&format!(
        "  para ver os detalhes técnicos, rode de novo com {VARIAVEL_DETALHES}=1.\n"
    ));
    s.push_str("  saiba mais: gandr explicar E3099\n");
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn defeito_em_portugues_sem_ingles() {
        let t = texto_do_defeito(Some("crates/gandr_vm/src/lib.rs:10"));
        assert!(t.starts_with("erro[E3099]: erro interno do Gandr"));
        assert!(t.contains("relate em github.com/gabrielandre-math/gandr/issues"));
        assert!(t.contains("GANDR_DETALHES=1"));
        assert!(!t.contains("panicked"));
    }

    #[test]
    fn saida_fechada_nao_e_defeito() {
        assert!(saida_fechada(
            "failed printing to stdout: Broken pipe (os error 32)"
        ));
        assert!(!saida_fechada("índice fora do vetor"));
    }
}
