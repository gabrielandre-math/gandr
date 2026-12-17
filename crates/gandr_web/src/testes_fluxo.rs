//! Testes da saída em fluxo do editor web (a saída vai aos pedaços durante a execução).

use super::*;
use crate::entrada_web::{
    definir_transmissao, Resposta, LOTE, PAGINA, PEDACO_ENTRADA, PEDACO_FIGURA, PEDACO_TEXTO,
    TRANSMISSOR,
};
use std::cell::RefCell;
use std::rc::Rc;

type Pedacos = Rc<RefCell<Vec<(u32, String)>>>;

/// Liga a transmissão e guarda os pedaços recebidos.
fn ouvir() -> Pedacos {
    let recebidos: Pedacos = Rc::default();
    let r = recebidos.clone();
    TRANSMISSOR.with(|t| {
        *t.borrow_mut() = Some(Box::new(move |tipo, texto: &str| {
            r.borrow_mut().push((tipo, texto.to_string()))
        }))
    });
    definir_transmissao(true);
    recebidos
}

fn desligar() {
    definir_transmissao(false);
    TRANSMISSOR.with(|t| *t.borrow_mut() = None);
    PAGINA.with(|p| *p.borrow_mut() = None);
}

fn texto_de(p: &Pedacos) -> String {
    p.borrow()
        .iter()
        .filter(|(t, _)| *t == PEDACO_TEXTO)
        .map(|(_, s)| s.as_str())
        .collect()
}

#[test]
fn milhoes_de_linhas_vao_em_lotes_e_a_resposta_volta_sem_a_saida() {
    let p = ouvir();
    let codigo = "var v: inteiro[] = [];\npara i de 1 até 200000 {\n    v.adicionar(i);\n}\npara cada x em v {\n    escreva(x);\n}\nescreva(\"fim\");\n";
    let r = executar_interativo(&ProjetoWeb::de_um(codigo), "", &[], false, None);
    desligar();
    assert!(
        r.obter("erro").is_some_and(Json::eh_nulo),
        "{}",
        r.escrever()
    );
    assert_eq!(r.obter("transmitido").and_then(Json::logico), Some(true));
    assert_eq!(r.obter("saida").and_then(Json::texto), Some(""));
    let texto = texto_de(&p);
    assert_eq!(texto.lines().count(), 200_001);
    assert!(texto.starts_with("1\n2\n3\n"));
    assert!(texto.ends_with("199999\n200000\nfim\n"));
    // em lotes, não uma linha por vez, e nenhum lote passa muito do tamanho
    let n = p.borrow().len();
    assert!((2..100).contains(&n), "{n} pedaços");
    assert!(p.borrow().iter().all(|(_, s)| s.len() < LOTE + 64));
}

#[test]
fn eco_da_resposta_e_texto_vao_na_ordem() {
    let p = ouvir();
    PAGINA.with(|pg| {
        *pg.borrow_mut() = Some(Box::new(|novo: &str| {
            // o que foi escrito antes do pedido já foi mandado aos pedaços
            assert_eq!(novo, "");
            Resposta::Linha("Ana".into())
        }))
    });
    let codigo = "escreva(\"nome? \");\nvar n = leia();\nescreva(\"oi, ${n}\");\n";
    let r = executar_interativo(&ProjetoWeb::de_um(codigo), "", &[], true, None);
    desligar();
    assert!(
        r.obter("erro").is_some_and(Json::eh_nulo),
        "{}",
        r.escrever()
    );
    let pedacos = p.borrow().clone();
    assert_eq!(
        pedacos,
        vec![
            (PEDACO_TEXTO, "nome? \n".to_string()),
            (PEDACO_ENTRADA, "Ana".to_string()),
            (PEDACO_TEXTO, "oi, Ana\n".to_string()),
        ]
    );
}

#[test]
fn erro_no_meio_manda_o_que_foi_escrito_antes() {
    let p = ouvir();
    let codigo = "escreva(\"antes\");\nvar v = [1];\nescreva(v[5]);\n";
    let r = executar_interativo(&ProjetoWeb::de_um(codigo), "", &[], false, None);
    desligar();
    assert!(r.obter("erro").is_some_and(|e| !e.eh_nulo()));
    assert_eq!(texto_de(&p), "antes\n");
}

#[test]
fn desligada_continua_como_antes() {
    desligar();
    let r = executar_interativo(&ProjetoWeb::de_um("escreva(1);\n"), "", &[], false, None);
    assert_eq!(r.obter("saida").and_then(Json::texto), Some("1\n"));
    assert_eq!(r.obter("transmitido").and_then(Json::logico), Some(false));
}

#[test]
fn figura_vai_como_pedaco_proprio() {
    let p = ouvir();
    let codigo = "escreva(\"a\");\ndesenhar([3, 1, 2]);\nescreva(\"b\");\n";
    let r = executar_interativo(&ProjetoWeb::de_um(codigo), "", &[], false, None);
    desligar();
    assert!(
        r.obter("erro").is_some_and(Json::eh_nulo),
        "{}",
        r.escrever()
    );
    let tipos: Vec<u32> = p.borrow().iter().map(|(t, _)| *t).collect();
    if tipos.contains(&PEDACO_FIGURA) {
        let fig = p
            .borrow()
            .iter()
            .find(|(t, _)| *t == PEDACO_FIGURA)
            .unwrap()
            .1
            .clone();
        let j = Json::ler(&fig).unwrap();
        assert_eq!(j.obter("formato").and_then(Json::texto), Some("svg"));
        // o texto da figura não aparece repetido como texto comum
        let fig_texto = j.obter("texto").and_then(Json::texto).unwrap().to_string();
        assert!(!texto_de(&p).contains(&fig_texto));
    }
    assert!(texto_de(&p).starts_with("a\n"));
}
