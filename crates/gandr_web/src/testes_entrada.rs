//! Testes do `leia` interativo do editor web.

use super::*;
use crate::entrada_web::{Resposta, PAGINA};
use std::cell::RefCell;
use std::rc::Rc;

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

fn trechos(j: &Json) -> Vec<(String, String)> {
    j.obter("trechos")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .map(|t| (texto(t, "tipo").to_string(), texto(t, "texto").to_string()))
        .collect()
}

/// Instala uma "página" que responde com as linhas dadas e guarda o que recebeu.
fn pagina(respostas: Vec<Resposta>) -> Rc<RefCell<Vec<String>>> {
    let recebido = Rc::new(RefCell::new(Vec::new()));
    let r = recebido.clone();
    let mut fila: std::collections::VecDeque<Resposta> = respostas.into();
    PAGINA.with(|p| {
        *p.borrow_mut() = Some(Box::new(move |novo: &str| {
            r.borrow_mut().push(novo.to_string());
            fila.pop_front().unwrap_or(Resposta::Fim)
        }))
    });
    recebido
}

const SOMA: &str =
    "var a = leia.inteiro(\"a? \");\nvar b = leia.inteiro(\"b? \");\nescreva(\"soma: ${a + b}\");\n";

fn projeto(codigo: &str) -> ProjetoWeb {
    ProjetoWeb::de_um(codigo)
}

#[test]
fn pede_a_pagina_depois_da_entrada_previa() {
    let recebido = pagina(vec![Resposta::Linha("5".into())]);
    let r = executar_interativo(&projeto(SOMA), "2\n", &[], true, None);
    assert_eq!(texto(&r, "saida"), "a? b? soma: 7\n", "{}", r.escrever());
    assert!(r.obter("erro").is_some_and(Json::eh_nulo));
    // a página recebeu o que foi escrito até o pedido
    assert_eq!(*recebido.borrow(), vec!["a? b? ".to_string()]);
    // só a resposta interativa aparece como entrada na transcrição
    assert_eq!(
        trechos(&r),
        vec![
            ("saida".into(), "a? b? ".into()),
            ("entrada".into(), "5".into()),
            ("saida".into(), "soma: 7\n".into()),
        ]
    );
}

#[test]
fn fim_da_entrada_da_o_erro_de_sempre() {
    pagina(vec![Resposta::Fim]);
    let r = executar_interativo(&projeto(SOMA), "", &[], true, None);
    assert_eq!(texto(r.obter("erro").unwrap(), "codigo"), "E3030");
    assert_eq!(r.obter("falta_entrada").and_then(Json::logico), Some(false));
}

#[test]
fn sem_perguntar_e_como_antes() {
    let recebido = pagina(vec![Resposta::Linha("9".into())]);
    let r = executar_interativo(&projeto(SOMA), "1\n", &[], false, None);
    assert_eq!(texto(r.obter("erro").unwrap(), "codigo"), "E3030");
    assert!(recebido.borrow().is_empty());
}

#[test]
fn reexecucao_com_respostas_acumuladas() {
    pagina(vec![Resposta::Falta, Resposta::Falta, Resposta::Falta]);
    let r = executar_interativo(&projeto(SOMA), "", &[], true, None);
    assert_eq!(r.obter("falta_entrada").and_then(Json::logico), Some(true));
    assert_eq!(texto(&r, "saida"), "a? ");
    assert!(
        r.obter("erro").is_some_and(Json::eh_nulo),
        "{}",
        r.escrever()
    );
    let r = executar_interativo(&projeto(SOMA), "", &["3".into()], true, None);
    assert_eq!(texto(&r, "saida"), "a? b? ");
    assert_eq!(r.obter("falta_entrada").and_then(Json::logico), Some(true));
    let r = executar_interativo(&projeto(SOMA), "", &["3".into(), "4".into()], true, None);
    assert_eq!(texto(&r, "saida"), "a? b? soma: 7\n");
    assert_eq!(r.obter("falta_entrada").and_then(Json::logico), Some(false));
    assert_eq!(r.obter("respostas_usadas").and_then(Json::inteiro), Some(2));
    assert_eq!(trechos(&r)[1], ("entrada".into(), "3".into()));
}

#[test]
fn reexecucao_nao_mostra_o_que_um_tente_fez_depois_do_pedido() {
    pagina(vec![Resposta::Falta]);
    let codigo = "escreva(\"nome?\");\ntente {\n    var n = leia();\n    escreva(n);\n} pegue (erro: Erro) {\n    escreva(\"pegou\");\n}\nescreva(\"fim\");\n";
    let r = executar_interativo(&projeto(codigo), "", &[], true, None);
    assert_eq!(r.obter("falta_entrada").and_then(Json::logico), Some(true));
    assert_eq!(texto(&r, "saida"), "nome?\n", "{}", r.escrever());
    assert_eq!(trechos(&r), vec![("saida".into(), "nome?\n".into())]);
}

#[test]
fn abi_de_executar_interativo() {
    pagina(vec![Resposta::Linha("10".into())]);
    let p = r#"{"arquivos": {"a.gandr": "escreva(leia.inteiro() * 2);\n"}}"#;
    let respostas = "[]";
    // SAFETY: os ponteiros apontam para textos válidos durante a chamada.
    let s = unsafe {
        let ptr = abi::executar_interativo(
            p.as_ptr(),
            p.len(),
            "".as_ptr(),
            0,
            respostas.as_ptr(),
            respostas.len(),
            1.0,
            0.0,
        );
        let n = u32::from_le_bytes(std::slice::from_raw_parts(ptr, 4).try_into().unwrap()) as usize;
        let s = String::from_utf8(std::slice::from_raw_parts(ptr.add(4), n).to_vec()).unwrap();
        abi::liberar(ptr, 4 + n);
        s
    };
    let j = Json::ler(&s).unwrap();
    assert_eq!(texto(&j, "saida"), "20\n", "{s}");
}

/// Projeto com o programa e mais arquivos.
fn com_arquivos(codigo: &str, outros: &[(&str, &str)]) -> ProjetoWeb {
    let mut p = projeto(codigo);
    for (nome, texto) in outros {
        p.arquivos.insert(nome.to_string(), texto.to_string());
    }
    p
}

/// `(nome, texto)` do que o programa mudou; apagado vira `None`.
fn mudancas(j: &Json) -> Vec<(String, Option<String>)> {
    j.obter("arquivos")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .map(|a| {
            (
                texto(a, "nome").to_string(),
                a.obter("texto").and_then(Json::texto).map(String::from),
            )
        })
        .collect()
}

#[test]
fn o_programa_le_e_grava_os_arquivos_do_projeto() {
    let p = com_arquivos(
        "importar arquivos;\n\
         escreva(arquivos.ler(\"./dados/nomes.txt\"));\n\
         arquivos.escrever(\"saida.txt\", \"um\\n\");\n\
         arquivos.acrescentar(\"saida.txt\", \"dois\\n\");\n\
         arquivos.apagar(\"velho.txt\");\n\
         escreva(arquivos.linhas(\"saida.txt\"), arquivos.listar());\n",
        &[("dados/nomes.txt", "Ana"), ("velho.txt", "x")],
    );
    let r = executar_interativo(&p, "", &[], false, None);
    assert_eq!(
        texto(&r, "saida"),
        "Ana\n[\"um\", \"dois\"] [\"dados\", \"programa.gandr\", \"saida.txt\"]\n",
        "{}",
        r.escrever()
    );
    assert_eq!(
        mudancas(&r),
        vec![
            ("saida.txt".into(), Some("um\ndois\n".into())),
            ("velho.txt".into(), None),
        ]
    );
    // o passo a passo lê os mesmos arquivos
    let passos = rastrear_projeto(&p, "", 0);
    assert!(passos.obter("erro").is_some_and(Json::eh_nulo));
}

#[test]
fn o_programa_nao_troca_o_codigo_do_projeto() {
    let r = executar_interativo(
        &projeto("importar arquivos;\narquivos.escrever(\"programa.gandr\", \"\");\n"),
        "",
        &[],
        false,
        None,
    );
    let erro = r.obter("erro").expect("erro");
    assert_eq!(texto(erro, "codigo"), "E3060", "{}", r.escrever());
    assert!(mudancas(&r).is_empty());
}
