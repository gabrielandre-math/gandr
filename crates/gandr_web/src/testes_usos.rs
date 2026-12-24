//! Testes do painel de estruturas: o que é desenhado sem `@visualizar` e que
//! casa acende em cada passo.

use gandr_cli::json::Json;

use crate::projeto::ProjetoWeb;
use crate::viagem_web::{viagem_gravar, viagem_passos};

/// Os passos de um programa, todos.
fn passos(codigo: &str) -> Vec<Json> {
    let g = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    assert_eq!(
        g.obter("compilou").and_then(Json::logico),
        Some(true),
        "{}",
        g.escrever()
    );
    let total = g.obter("total").and_then(Json::inteiro).unwrap() as usize;
    let mut v = Vec::new();
    while v.len() < total {
        let r = viagem_passos(v.len(), 64);
        v.extend(r.obter("passos").and_then(Json::lista).unwrap().to_vec());
    }
    v
}

fn lista<'a>(j: &'a Json, chave: &str) -> &'a [Json] {
    j.obter(chave).and_then(Json::lista).unwrap_or(&[])
}

fn linha(p: &Json) -> i64 {
    p.obter("linha").and_then(Json::inteiro).unwrap()
}

/// O desenho da estrutura chamada `nome` no passo.
fn de<'a>(p: &'a Json, nome: &str) -> Option<&'a Json> {
    lista(p, "desenhos")
        .iter()
        .find(|d| lista(d, "nomes").iter().any(|n| n.texto() == Some(nome)))
}

fn marcas(p: &Json, nome: &str, qual: &str) -> String {
    de(p, nome)
        .and_then(|d| d.obter("marcas"))
        .and_then(|m| m.obter(qual))
        .map(|x| x.escrever())
        .unwrap_or_default()
}

/// `i=2 j=0`, com `L` ou `C` do eixo.
fn indices(p: &Json, nome: &str) -> String {
    let Some(d) = de(p, nome) else {
        return String::new();
    };
    lista(d, "apontados")
        .iter()
        .map(|a| {
            format!(
                "{}{}={}",
                if a.obter("eixo").and_then(Json::inteiro) == Some(1) {
                    "C:"
                } else {
                    ""
                },
                a.obter("nome").and_then(Json::texto).unwrap(),
                a.obter("valor").and_then(Json::inteiro).unwrap()
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

const DIAGONAL: &str = "var m = [
    [3, 8, 1],
    [7, 5, 9],
    [2, 6, 4]
];
var soma = 0;
para i de 0 ate 2 {
    para j de 0 ate 2 {
        se i == j { soma += m[i][j]; }
    }
}
escreva(soma);
";

#[test]
fn diagonal_acende_so_a_casa_lida_e_guarda_as_que_entraram() {
    let ps = passos(DIAGONAL);
    let d = de(ps.last().unwrap(), "m").expect("a matriz é desenhada sem marcar nada");
    assert_eq!(d.obter("forma").and_then(Json::texto), Some("matriz"));
    // cada casa lida, na ordem, e as que já tinham entrado
    let lidas: Vec<(String, String, String)> = ps
        .iter()
        .filter(|p| !matches!(marcas(p, "m", "lidas").as_str(), "" | "[]"))
        .map(|p| {
            (
                marcas(p, "m", "lidas"),
                marcas(p, "m", "passadas"),
                indices(p, "m"),
            )
        })
        .collect();
    assert_eq!(
        lidas,
        [
            ("[[0,0,0]]", "[[0,0,0]]", "i=0 C:j=0"),
            ("[[1,1,1]]", "[[0,0,0],[1,1,1]]", "i=1 C:j=1"),
            ("[[2,2,2]]", "[[0,0,0],[1,1,1],[2,2,2]]", "i=2 C:j=2"),
        ]
        .map(|(a, b, c)| (a.to_string(), b.to_string(), c.to_string()))
    );
    // fora da diagonal nada acende, e os índices continuam na borda
    let fora = ps
        .iter()
        .find(|p| linha(p) == 9 && indices(p, "m") == "i=0 C:j=2")
        .unwrap();
    assert_eq!(marcas(fora, "m", "lidas"), "[]");
    assert_eq!(marcas(fora, "m", "passadas"), "[[0,0,0]]");
    // depois do laço, nem índice nem rastro
    let fim = ps.last().unwrap();
    assert_eq!(linha(fim), 12);
    assert_eq!(indices(fim, "m"), "");
}

#[test]
fn as_linhas_da_matriz_nao_aparecem_de_novo_na_memoria() {
    let ps = passos(DIAGONAL);
    let fim = ps.last().unwrap();
    assert_eq!(lista(fim, "desenhos").len(), 1);
    assert_eq!(lista(fim, "cobertas").len(), 4);
}

#[test]
fn ordenacao_por_troca_mostra_o_par_comparado_e_a_troca() {
    let ps = passos(
        "var v = [3, 1, 2];
para i de 0 ate 1 {
    para j de 0 ate 1 - i {
        se v[j] > v[j + 1] {
            v[j], v[j + 1] = v[j + 1], v[j];
        }
    }
}
escreva(v);
",
    );
    let troca = ps.iter().find(|p| linha(p) == 5).unwrap();
    assert_eq!(marcas(troca, "v", "lidas"), "[[0,1]]");
    assert_eq!(troca.obter("comparou").and_then(Json::logico), Some(true));
    assert_eq!(indices(troca, "v"), "j=0");
    let depois = &ps[ps.iter().position(|p| linha(p) == 5).unwrap() + 1];
    assert_eq!(marcas(depois, "v", "escritas"), "[[0,1]]");
    assert_eq!(depois.obter("comparou").and_then(Json::logico), None);
}

#[test]
fn busca_binaria_mostra_o_intervalo_e_o_que_ja_olhou() {
    let codigo = "funcao busca(v: inteiro[], x: inteiro): inteiro {
    var inicio = 0;
    var fim = v.tamanho() - 1;
    enquanto inicio <= fim {
        var meio = (inicio + fim) \\ 2;
        se v[meio] == x { retorna meio; }
        se v[meio] < x { inicio = meio + 1; } senao { fim = meio - 1; }
    }
    retorna -1;
}
var dados = [2, 5, 8, 12, 16, 23, 38];
escreva(busca(dados, 38));
";
    let ps = passos(codigo);
    // a estrutura tem os dois nomes: o do parâmetro e o de fora
    let p = ps.iter().find(|p| linha(p) == 7).unwrap();
    assert!(de(p, "dados").is_some() && de(p, "v").is_some());
    let mut vistas: Vec<String> = ps
        .iter()
        .filter(|p| linha(p) == 7)
        .map(|p| format!("{} {}", indices(p, "v"), marcas(p, "v", "passadas")))
        .collect();
    vistas.dedup();
    assert_eq!(
        vistas,
        [
            "meio=3 fim=6 inicio=0 [[3,3]]",
            "meio=5 fim=6 inicio=4 [[3,3],[5,5]]",
        ]
    );
}

#[test]
fn percorrer_a_matriz_por_linhas_acende_a_casa_de_cada_valor() {
    let ps = passos(
        "var m = [[1, 2], [3, 4]];
var s = 0;
para linha em m {
    para x em linha {
        s += x;
    }
}
escreva(s);
",
    );
    let lidas: Vec<String> = ps
        .iter()
        .filter(|p| linha(p) == 5)
        .map(|p| format!("{} {}", marcas(p, "m", "lidas"), indices(p, "m")))
        .collect();
    assert_eq!(
        lidas,
        [
            "[[0,0,0]] linha=0",
            "[[0,1,1]] linha=0",
            "[[1,0,0]] linha=1",
            "[[1,1,1]] linha=1"
        ]
    );
}

#[test]
fn dicionario_acende_a_chave_usada() {
    let ps = passos(
        "var idade = {\"ana\": 20, \"bia\": 31};
idade[\"bia\"] = 32;
escreva(idade[\"ana\"]);
escreva(\"fim\");
",
    );
    let na = |l: i64| ps.iter().find(|p| linha(p) == l).unwrap();
    assert_eq!(marcas(na(3), "idade", "escritas"), "[[1,1]]");
    assert_eq!(marcas(na(4), "idade", "lidas"), "[[0,0]]");
}

#[test]
fn recursao_guarda_as_casas_desde_a_primeira_chamada() {
    let ps = passos(
        "funcao busca(v: inteiro[], x: inteiro, a: inteiro, b: inteiro): inteiro {
    se a > b { retorna -1; }
    var meio = (a + b) \\ 2;
    se v[meio] == x { retorna meio; }
    se v[meio] < x { retorna busca(v, x, meio + 1, b); }
    retorna busca(v, x, a, meio - 1);
}
escreva(busca([1, 3, 5, 7, 9, 11, 13], 13, 0, 6));
escreva(\"fim\");
",
    );
    let ultima = ps.iter().rfind(|p| linha(p) == 5).unwrap();
    assert_eq!(marcas(ultima, "v", "passadas"), "[[3,3],[5,5]]");
}

#[test]
fn texto_percorrido_acende_a_letra_em_uso() {
    let ps = passos(
        "funcao palindromo(t: texto): logico {
    var i = 0;
    var j = t.tamanho() - 1;
    enquanto i < j {
        se t[i] != t[j] { retorna falso; }
        i += 1;
        j -= 1;
    }
    retorna verdadeiro;
}
escreva(palindromo(\"arara\"));
var nome = \"Ana\";
para letra em nome { escreva(letra); }
",
    );
    // depois da primeira comparação, as duas pontas
    let p = ps
        .iter()
        .find(|p| marcas(p, "t", "lidas") == "[[0,0],[4,4]]")
        .expect("as duas pontas acendem");
    assert_eq!(indices(p, "t"), "i=0 j=4");
    // `para letra em nome`: uma letra por volta, e as que já passaram
    let p = ps
        .iter()
        .rfind(|p| marcas(p, "nome", "passadas") == "[[0,1]]")
        .expect("as letras já lidas continuam marcadas");
    assert_eq!(marcas(p, "nome", "lidas"), "[]");
    // parado, o nome é um valor só
    assert!(ps.iter().any(|p| linha(p) == 11 && de(p, "nome").is_none()));
}

#[test]
fn vetor_de_objetos_vira_tabela_com_a_celula_em_uso() {
    let ps = passos(
        "#nivel poo
classe Aluno {
    nome: texto;
    nota: inteiro;
    construtor(nome: texto, nota: inteiro) { isto.nome = nome; isto.nota = nota; }
}
var turma = [novo Aluno(\"Ana\", 7), novo Aluno(\"Bia\", 9)];
turma[1].nota = 10;
escreva(turma[0].nome);
",
    );
    let celulas = |p: &Json| {
        de(p, "turma")
            .and_then(|d| d.obter("tabela"))
            .and_then(|t| t.obter("celulas"))
            .map(|c| c.escrever())
            .unwrap_or_default()
    };
    let p = ps.iter().find(|p| celulas(p) == "[[1,1,true]]");
    assert!(
        p.is_some(),
        "a célula escrita: {:?}",
        ps.iter().map(celulas).collect::<Vec<_>>()
    );
    // cada objeto aparece uma vez: a tabela cobre todos
    assert_eq!(lista(p.unwrap(), "desenhos").len(), 1);
}

#[test]
fn objetos_em_ciclo_dao_um_cartao_cada() {
    let ps = passos(
        "#nivel poo
classe Pessoa { nome: texto; idade: inteiro = 1; amiga: Pessoa? = nulo; construtor(n: texto) { isto.nome = n; } }
var ana = novo Pessoa(\"Ana\");
var bia = novo Pessoa(\"Bia\");
var tambem = ana;
ana.amiga = bia;
bia.amiga = ana;
escreva(tambem.nome);
",
    );
    let fim = ps.last().unwrap();
    assert_eq!(lista(fim, "desenhos").len(), 1);
    let cena = lista(fim, "desenhos")[0].obter("cena").unwrap();
    let com = |fim: &str| {
        lista(cena, "pecas")
            .iter()
            .filter(|p| {
                p.obter("chave")
                    .and_then(Json::texto)
                    .is_some_and(|c| c.ends_with(fim))
            })
            .count()
    };
    assert_eq!(com(".titulo"), 2);
    // os dois nomes de Ana estão no mesmo cartão
    assert_eq!(
        (com("nome:ana"), com("nome:tambem"), com("nome:bia")),
        (1, 1, 1)
    );
}
