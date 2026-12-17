//! Testes dos desenhos no editor web: figuras na saída e desenhos no rastro.

use super::*;
use crate::entrada_web::executar_interativo;

const PILHA: &str = "@visualizar(como: \"pilha\")
classe Pilha {
    itens: inteiro[] = [];
}
var p = novo Pilha();
p.itens.adicionar(4);
escreva(\"antes é\");
desenhar(p);
escreva(\"depois\");
";

fn lista(j: &Json, chave: &str) -> Vec<Json> {
    j.obter(chave).and_then(Json::lista).unwrap_or(&[]).to_vec()
}

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

#[test]
fn executar_devolve_a_figura_no_lugar_do_texto() {
    let r = executar(PILHA, "", None);
    let saida = texto(&r, "saida").to_string();
    // A saída em texto continua igual à do terminal.
    assert!(saida.contains("│ 4 │ ← topo"), "{saida}");
    let figuras = lista(&r, "figuras");
    assert_eq!(figuras.len(), 1);
    let f = &figuras[0];
    assert_eq!(texto(f, "formato"), "svg");
    assert!(texto(f, "conteudo").starts_with("<svg"));
    // inicio e fim em unidades UTF-16: o trecho é exatamente o desenho.
    let unidades: Vec<u16> = saida.encode_utf16().collect();
    let ini = f.obter("inicio").and_then(Json::numero).unwrap() as usize;
    let fim = f.obter("fim").and_then(Json::numero).unwrap() as usize;
    let trecho = String::from_utf16(&unidades[ini..fim]).unwrap();
    assert!(
        trecho.starts_with('┌') && trecho.ends_with("┘\n"),
        "{trecho:?}"
    );
    assert_eq!(String::from_utf16(&unidades[..ini]).unwrap(), "antes é\n");
}

#[test]
fn interativo_poe_a_figura_na_transcricao() {
    let r = executar_interativo(&ProjetoWeb::de_um(PILHA), "", &[], false, None);
    let trechos = lista(&r, "trechos");
    let tipos: Vec<&str> = trechos.iter().map(|t| texto(t, "tipo")).collect();
    assert_eq!(tipos, ["saida", "figura", "saida"], "{}", r.escrever());
    assert_eq!(texto(&trechos[0], "texto"), "antes é\n");
    assert!(texto(&trechos[1], "texto").contains("← topo"));
    assert!(texto(&trechos[1], "conteudo").starts_with("<svg"));
    assert_eq!(texto(&trechos[2], "texto"), "depois\n");
}

#[test]
fn rastro_traz_os_desenhos_de_cada_passo() {
    let r = rastrear(PILHA, "", 0);
    let passos = lista(&r, "passos");
    let com_desenho: Vec<&Json> = passos
        .iter()
        .filter(|p| p.obter("desenhos").is_some())
        .collect();
    assert!(!com_desenho.is_empty());
    let d = &lista(com_desenho.last().unwrap(), "desenhos")[0];
    assert_eq!(texto(d, "forma"), "pilha");
    assert_eq!(texto(d, "titulo"), "Pilha #1");
    let cena = d.obter("cena").unwrap();
    assert!(lista(cena, "pecas")
        .iter()
        .any(|p| texto(p, "tipo") == "caixa" && texto(p, "texto") == "4"));
}
