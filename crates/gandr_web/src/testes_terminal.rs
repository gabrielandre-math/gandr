//! Testes do terminal interativo do editor web.

use super::*;

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

fn erros(j: &Json) -> Vec<&Json> {
    j.obter("diagnosticos")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .filter(|d| texto(d, "severidade") == "erro")
        .collect()
}

#[test]
fn declaracoes_continuam_valendo() {
    repl_reiniciar();
    let r = repl_avaliar("var x = 20;", None);
    assert!(
        r.obter("valor").is_some_and(Json::eh_nulo),
        "{}",
        r.escrever()
    );
    let r = repl_avaliar("x + 22", None);
    assert_eq!(texto(&r, "valor"), "42", "{}", r.escrever());
    let r = repl_avaliar(
        "função dobro(n: inteiro): inteiro {\n    retorna n * 2;\n}",
        None,
    );
    assert!(erros(&r).is_empty(), "{}", r.escrever());
    assert_eq!(texto(&repl_avaliar("dobro(x)", None), "valor"), "40");
    assert_eq!(texto(&repl_avaliar("\"oi\"", None), "valor"), "\"oi\"");
    let r = repl_avaliar("escreva(\"olá\");", None);
    assert_eq!(texto(&r, "saida"), "olá\n");
    assert!(r.obter("valor").is_some_and(Json::eh_nulo));
}

#[test]
fn bloco_aberto_pede_mais_linhas() {
    repl_reiniciar();
    let r = repl_avaliar("se verdadeiro {", None);
    assert_eq!(r.obter("incompleto").and_then(Json::logico), Some(true));
    assert_eq!(terminal::aberturas("escreva(\"{\"); // ("), 0);
    let r = repl_avaliar("se verdadeiro {\n    escreva(1);\n}", None);
    assert_eq!(texto(&r, "saida"), "1\n");
}

#[test]
fn erros_nao_perdem_a_sessao() {
    repl_reiniciar();
    repl_avaliar("var v = [1, 2];", None);
    let r = repl_avaliar("v[5]", None);
    let erro = r.obter("erro").expect("erro");
    assert_eq!(texto(erro, "arquivo"), "terminal");
    assert!(!erros(&r).is_empty());
    let r = repl_avaliar("var y: inteiro = \"a\";", None);
    assert!(!erros(&r).is_empty(), "{}", r.escrever());
    assert_eq!(texto(&repl_avaliar("v[1]", None), "valor"), "2");
    // laço infinito para pelo limite e a sessão continua
    let r = repl_avaliar("enquanto verdadeiro {}", Some(10_000));
    assert_eq!(texto(r.obter("erro").unwrap(), "codigo"), "E3021");
    assert_eq!(texto(&repl_avaliar("v[0]", Some(10_000)), "valor"), "1");
}

#[test]
fn limpar_esquece_tudo() {
    repl_reiniciar();
    repl_avaliar("var z = 1;", None);
    repl_reiniciar();
    let r = repl_avaliar("z", None);
    assert!(!erros(&r).is_empty(), "{}", r.escrever());
}
