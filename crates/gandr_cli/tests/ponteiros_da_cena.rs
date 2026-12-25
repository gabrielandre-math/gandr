//! Para qual vetor cada índice aponta no Assistir, linha por linha: só para o
//! que a volta de agora percorre com ele, mesmo quando o nome é reaproveitado.

use std::path::Path;

use gandr_cli::desenhos::painel_da_cena_json;
use gandr_cli::json::Json;
use gandr_cli::viagem::{self, OpcoesViagem};

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

/// Os vetores apontados por `var` na última vez em que o programa passa pela linha.
fn apontados(codigo: &str, linha: u32, var: &str) -> Vec<String> {
    let ler = |_: &Path| None;
    let p = gandr_cli::compilar_projeto(Path::new("p.gandr"), "p.gandr", codigo, &ler)
        .unwrap_or_else(|(_, d)| panic!("{d:?}"));
    let v = viagem::gravar(Box::new(p), "", &OpcoesViagem::default());
    let da_linha = |byte: u32| 1 + codigo[..byte as usize].matches('\n').count() as u32;
    let k = v
        .marcos
        .iter()
        .rposition(|m| da_linha(m.trecho.inicio) == linha);
    let r = v
        .retrato_com_usos(k.expect("a linha roda"))
        .expect("o passo");
    let ds = painel_da_cena_json(&r).0;
    let mut nomes: Vec<String> = Vec::new();
    for d in ds.lista().unwrap_or(&[]) {
        let ap = d.obter("apontados").and_then(Json::lista).unwrap_or(&[]);
        if !ap.iter().any(|a| texto(a, "nome") == var) {
            continue;
        }
        let donos = d.obter("nomes").and_then(Json::lista).unwrap_or(&[]);
        nomes.extend(donos.iter().filter_map(Json::texto).map(String::from));
    }
    nomes.sort();
    nomes
}

const JUNTA: &str = "var a = [1, 4, 6];
var b = [2, 3];
var c: inteiro[] = [];
var i = 0;
enquanto i < tamanho(a) {
    c.adicionar(a[i]);
    i += 1;
}
para i em 0..tamanho(c) {
    escreva(c[i]);
}
para (i = 0; i < tamanho(b); i += 1) {
    escreva(b[i]);
}
";

#[test]
fn o_indice_reaproveitado_troca_de_vetor() {
    assert_eq!(apontados(JUNTA, 6, "i"), ["a"]);
    assert_eq!(apontados(JUNTA, 10, "i"), ["c"]);
    assert_eq!(apontados(JUNTA, 13, "i"), ["b"]);
}
