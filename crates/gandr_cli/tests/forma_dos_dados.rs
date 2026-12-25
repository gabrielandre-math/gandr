//! A forma que os dados do aluno têm no Assistir, tirada do jeito que o
//! programa mexe neles: o grafo guardado em dicionário ou em três vetores, a
//! lista e a árvore em vetores paralelos, o heap que começa na posição 1.

use std::path::Path;

use gandr_cli::desenhos::painel_da_cena_json;
use gandr_cli::json::Json;
use gandr_cli::viagem::{self, OpcoesViagem};

/// Os desenhos do último passo de um programa.
fn no_fim(codigo: &str) -> Vec<Json> {
    let ler = |_: &Path| None;
    let p = gandr_cli::compilar_projeto(Path::new("p.gandr"), "p.gandr", codigo, &ler)
        .unwrap_or_else(|(_, d)| panic!("{d:?}"));
    let opcoes = OpcoesViagem {
        semente: Some(7),
        ..OpcoesViagem::default()
    };
    let v = viagem::gravar(Box::new(p), "", &opcoes);
    let r = v
        .retrato_com_usos(v.marcos.len() - 1)
        .expect("o último passo");
    match painel_da_cena_json(&r).0 {
        Json::Lista(ds) => ds,
        _ => Vec::new(),
    }
}

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

fn pecas(d: &Json) -> Vec<&Json> {
    let cena = d.obter("cena").and_then(|c| c.obter("pecas"));
    cena.and_then(Json::lista).unwrap_or(&[]).iter().collect()
}

/// Quantas ligações um desenho tem e tudo o que está escrito nele.
fn resumo(d: &Json) -> (usize, Vec<String>) {
    let ps = pecas(d);
    let liga = |p: &&&Json| texto(p, "tipo") == "linha" && texto(p, "chave").contains('>');
    let escritos = ps.iter().map(|p| texto(p, "texto").to_string());
    (
        ps.iter().filter(liga).count(),
        escritos.filter(|t| !t.is_empty()).collect(),
    )
}

/// Se cada um destes está escrito em algum lugar.
fn tem(escritos: &[String], quais: &[&str]) -> bool {
    let em = |q: &&str| escritos.iter().any(|t| t.contains(q));
    quais.iter().all(em)
}

/// O desenho com esta forma, sozinho ou junto de uma tabela.
fn com_forma(ds: &[Json], forma: &str) -> Json {
    let todos = ds.iter().flat_map(|d| [Some(d), d.obter("rede")]).flatten();
    let achado = todos
        .into_iter()
        .find(|d| texto(d, "forma") == forma && !pecas(d).is_empty());
    achado.cloned().unwrap_or_else(|| {
        let ha: Vec<_> = ds
            .iter()
            .map(|d| {
                (
                    texto(d, "forma"),
                    d.obter("rede").map(|r| texto(r, "forma")),
                )
            })
            .collect();
        panic!("nenhum desenho com a forma {forma}: {ha:?}")
    })
}

#[test]
fn dicionario_de_listas_e_um_grafo_com_todos_os_vertices() {
    let ds = no_fim(
        r#"var amigos: dicionario<texto, texto[]> = {"ana": ["rui", "eva"], "rui": ["ana"], "eva": [], "ivo": []};
var vistos = conjunto(["ana"]);
var fila = ["ana"];
enquanto tamanho(fila) > 0 {
    var quem = fila.removerPrimeiro();
    para cada outro em amigos[quem] {
        se nao vistos.contem(outro) {
            vistos.adicionar(outro);
            fila.adicionar(outro);
        }
    }
}
escreva(tamanho(vistos));
"#,
    );
    let (_, escritos) = resumo(&com_forma(&ds, "grafo"));
    // o ivo não tem amigos e também aparece
    assert!(
        tem(&escritos, &["ana", "rui", "eva", "ivo"]),
        "{escritos:?}"
    );
}

#[test]
fn tres_vetores_de_pontas_sao_um_grafo() {
    let ds = no_fim(
        "var sai = [0, 0, 1, 2];
var chega = [1, 2, 3, 3];
var km = [4, 1, 2, 7];
var perto = vetor(4, 999);
perto[0] = 0;
para volta em 0..3 {
    para k em 0..4 {
        se perto[sai[k]] + km[k] < perto[chega[k]] {
            perto[chega[k]] = perto[sai[k]] + km[k];
        }
    }
}
escreva(perto);
",
    );
    let (ligas, escritos) = resumo(&com_forma(&ds, "grafo"));
    assert_eq!(ligas, 4, "{escritos:?}");
    assert!(tem(&escritos, &["0", "1", "2", "3", "7"]), "{escritos:?}");
}

#[test]
fn lista_em_vetores_nao_desenha_o_indice_que_quer_dizer_ninguem() {
    let ds = no_fim(
        r#"var nome = ["pao", "leite", "cafe"];
var seguinte = [2, -1, 1];
var primeiro = 0;
// tira o cafe do meio
var antes = primeiro;
var sai = seguinte[antes];
seguinte[antes] = seguinte[sai];
var agora = primeiro;
enquanto agora != -1 {
    escreva(nome[agora]);
    agora = seguinte[agora];
}
"#,
    );
    let (_, escritos) = resumo(&com_forma(&ds, "lista"));
    assert!(tem(&escritos, &["pao", "leite"]), "{escritos:?}");
    assert!(!escritos.iter().any(|t| t == "-1"), "{escritos:?}");
}

#[test]
fn arvore_em_vetores_com_zero_para_ninguem() {
    let ds = no_fim(
        "var valor = [0, 50, 30, 70];
var esq = [0, 2, 0, 0];
var dir = [0, 3, 0, 0];
funcao soma(no: inteiro): inteiro {
    se no == 0 { retorna 0; }
    retorna valor[no] + soma(esq[no]) + soma(dir[no]);
}
escreva(soma(1));
",
    );
    let (ligas, escritos) = resumo(&com_forma(&ds, "árvore"));
    assert_eq!(ligas, 2, "{escritos:?}");
    assert!(tem(&escritos, &["50", "30", "70"]), "{escritos:?}");
}

#[test]
fn heap_que_comeca_na_posicao_um_deixa_o_zero_de_fora() {
    let ds = no_fim(
        "var h = [-1, 9, 7, 8, 3, 5];
funcao desce(p: inteiro, n: inteiro) {
    var pai = p;
    enquanto 2 * pai <= n {
        var filho = 2 * pai;
        se filho < n e h[filho + 1] > h[filho] { filho += 1; }
        se h[pai] >= h[filho] { sustar; }
        h[pai], h[filho] = h[filho], h[pai];
        pai = filho;
    }
}
h[1] = 2;
desce(1, 5);
escreva(h);
",
    );
    let (ligas, escritos) = resumo(&com_forma(&ds, "árvore"));
    assert_eq!(ligas, 4, "{escritos:?}");
    assert!(tem(&escritos, &["2", "7", "8", "3", "5"]), "{escritos:?}");
    assert!(!escritos.iter().any(|t| t == "-1"), "{escritos:?}");
}

#[test]
fn lista_dupla_segue_o_campo_que_o_programa_percorre() {
    let ds = no_fim(
        r#"classe Vagao {
    carga: texto;
    atras: Vagao? = nulo;
    puxa: Vagao? = nulo;
    construtor(carga: texto) { isto.carga = carga; }
}
var a = novo Vagao("soja");
var b = novo Vagao("milho");
var c = novo Vagao("cafe");
a.puxa = b;
b.atras = a;
b.puxa = c;
c.atras = b;
var frente: Vagao? = a;
var x = frente;
enquanto x != nulo {
    escreva(x!.carga);
    x = x!.puxa;
}
"#,
    );
    let ordem: Vec<String> = pecas(&com_forma(&ds, "lista_dupla"))
        .iter()
        .filter(|p| texto(p, "tipo") == "caixa" || texto(p, "tipo") == "texto")
        .map(|p| texto(p, "texto").trim_matches('"').to_string())
        .filter(|t| ["soja", "milho", "cafe"].contains(&t.as_str()))
        .collect();
    assert_eq!(ordem, ["soja", "milho", "cafe"]);
}
