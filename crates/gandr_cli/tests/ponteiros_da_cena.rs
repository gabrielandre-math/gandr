//! Para qual vetor cada índice aponta no Assistir, linha por linha: só para o
//! que a volta de agora percorre com ele, mesmo quando o nome é reaproveitado.

use std::path::Path;

use gandr_cli::desenhos::{listas_da_cena_json, painel_da_cena_json};
use gandr_cli::json::Json;
use gandr_cli::viagem::{self, OpcoesViagem};
use gandr_vm::observar::Retrato;

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

/// O passo da última vez em que o programa passa pela linha.
fn na_linha<T>(codigo: &str, linha: u32, olhar: impl Fn(&Retrato) -> T) -> T {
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
    olhar(&r)
}

/// Os vetores apontados por `var` nesse passo.
fn apontados(codigo: &str, linha: u32, var: &str) -> Vec<String> {
    let ds = na_linha(codigo, linha, |r| painel_da_cena_json(r).0);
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

/// A lista que uma função devolve e o laço percorre aparece, com a posição em que ele está.
#[test]
fn a_lista_devolvida_por_uma_funcao_aparece_no_laco() {
    let codigo = "funcao sorteio(): inteiro[] {
    retorna [5, 9, 2];
}
var soma = 0;
para cada n em sorteio() {
    soma += n;
}
escreva(soma);
";
    let ls = na_linha(codigo, 6, |r| listas_da_cena_json(r).expect("a lista"));
    let ls = ls.lista().unwrap();
    assert_eq!(ls.len(), 1);
    assert_eq!(texto(&ls[0], "nome"), "n");
    assert_eq!(ls[0].obter("onde").and_then(Json::numero), Some(2.0));
    assert_eq!(ls[0].obter("itens").and_then(Json::lista).unwrap().len(), 3);
}

/// `n` guarda uma posição de `v` numa busca e uma quantidade noutro laço: na conta ela não aponta.
#[test]
fn quem_recomeca_em_outro_laco_nao_aponta_para_o_primeiro_vetor() {
    let codigo = "var v = [3, 8, 1];
var w = [2, 2, 6, 7];
var k = 0;
enquanto k < tamanho(v) {
    escreva(v[k]);
    k += 1;
}
k = 0;
enquanto k < tamanho(w) {
    escreva(w[k]);
    k += 1;
}
";
    assert_eq!(apontados(codigo, 5, "k"), ["v"]);
    assert_eq!(apontados(codigo, 10, "k"), ["w"]);
}

/// `maior` guarda o quanto, e não onde: `fim - maior + 1` faz a conta de uma
/// posição a partir dele.
#[test]
fn o_maior_valor_de_uma_tabela_nao_aponta_para_ela() {
    let codigo = "var lado = [[1, 0, 1], [1, 1, 2], [0, 1, 2]];
var maior = 0;
var fim = 0;
para l em 0..3 {
    para c em 0..3 {
        se lado[l][c] > maior { maior = lado[l][c]; fim = l; }
    }
}
para l em fim - maior + 1..=fim {
    escreva(lado[l]);
}
";
    assert_eq!(apontados(codigo, 6, "maior"), Vec::<String>::new());
    assert_eq!(apontados(codigo, 6, "c"), ["lado"]);
}
