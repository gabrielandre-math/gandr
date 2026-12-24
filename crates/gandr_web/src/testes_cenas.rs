//! Os passos do modo de assistir: as mesmas contas do painel de memória, em
//! qualquer divisão da execução em pedaços, e as voltas da recursão.

use gandr_cli::json::Json;

use crate::projeto::ProjetoWeb;
use crate::{viagem_cenas, viagem_fechar, viagem_gravar, viagem_partes};

fn lista(j: &Json, campo: &str) -> Vec<Json> {
    let l = j.obter(campo).and_then(Json::lista);
    l.map(|l| l.to_vec()).unwrap_or_default()
}
fn numero(j: &Json, campo: &str) -> usize {
    j.obter(campo).and_then(Json::numero).unwrap_or(-1.0) as usize
}
fn partes(conta: &Json) -> (usize, String) {
    let t = |p: &Json, n: &str| {
        let t = p.obter(n).and_then(Json::texto);
        t.unwrap_or("-").to_string()
    };
    let ps = lista(conta, "partes");
    let ps = ps.iter();
    let ps = ps.map(|p| format!("{} | {} | {}", t(p, "texto"), t(p, "com"), t(p, "valor")));
    (numero(conta, "linha"), ps.collect::<Vec<_>>().join("; "))
}

/// Todos os passos, pedindo de `quantos` em `quantos`: `(passo, contas)`, com
/// o fim do programa como o último.
fn assistir(codigo: &str, quantos: usize) -> Vec<(usize, Vec<(usize, String)>)> {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let total = numero(&r, "total");
    let mut v = Vec::new();
    let mut de = 0;
    let mut resto: Vec<Json> = Vec::new();
    while de < total {
        let j = viagem_cenas(de, quantos);
        for p in lista(&j, "passos") {
            let mut c = std::mem::take(&mut resto);
            c.extend(lista(&p, "contas"));
            v.push((numero(&p, "passo"), c.iter().map(partes).collect()));
        }
        resto.extend(lista(&j, "resto"));
        de = numero(&j, "ate");
        if de >= total {
            resto.extend(lista(&j, "fim"));
        }
    }
    v.push((total, resto.iter().map(partes).collect()));
    v
}

const FATORIAL: &str = "funcao fatorial(n: inteiro): inteiro {
    se n <= 1 { retorna 1; }
    retorna n * fatorial(n - 1);
}
var r = 0;
r += fatorial(4) + fatorial(2);
escreva(r);
";

#[test]
fn as_contas_sao_as_do_painel_em_qualquer_divisao() {
    let programas = [
        FATORIAL,
        "var v = [4, 1, 3];\npara i de 0 ate 1 {\n    para j de 0 ate 1 - i {\n        \
         se v[j] > v[j + 1] { v[j], v[j + 1] = v[j + 1], v[j]; }\n    }\n}\nescreva(v);\n",
        "importar { Pilha } de estruturas;\nvar p = novo Pilha<inteiro>();\n\
         para i de 1 ate 3 { p.empilhar(i * 2); }\nescreva(p.desempilhar() + 1);\n",
    ];
    for codigo in programas {
        let inteira = assistir(codigo, 256);
        assert!(inteira.len() > 5);
        for quantos in [1, 3, 7] {
            assert_eq!(
                assistir(codigo, quantos),
                inteira,
                "de {quantos} em {quantos}"
            );
        }
        for (k, contas) in &inteira {
            for c in lista(&viagem_partes(*k), "contas") {
                let c = partes(&c);
                // a linha que acabou de chamar ainda não terminou: a conta
                // dela, com o que já foi calculado, vem quando ela volta
                let depois = || {
                    let mut contas = inteira.iter().filter(|(x, _)| x > k).flat_map(|(_, c)| c);
                    contas.any(|(linha, t)| *linha == c.0 && t.starts_with(&c.1))
                };
                assert!(
                    contas.contains(&c) || depois(),
                    "passo {k}: {c:?} em {contas:?}"
                );
            }
        }
    }
    viagem_fechar();
}

#[test]
fn a_volta_da_recursao_traz_a_conta_de_cada_chamada() {
    let v = assistir(FATORIAL, 256);
    let voltas = v.iter().find(|(_, c)| c.len() >= 3).unwrap();
    let contas: Vec<&str> = voltas.1.iter().map(|(_, t)| t.as_str()).collect();
    for esperada in [
        "n * fatorial(n - 1) | 2 * 1 | 2",
        "n * fatorial(n - 1) | 3 * 2 | 6",
        "n * fatorial(n - 1) | 4 * 6 | 24",
    ] {
        let achou = contas.iter().any(|c| c.contains(esperada));
        assert!(achou, "falta {esperada:?} em {contas:?}");
    }
    viagem_fechar();
}

#[test]
fn a_biblioteca_nao_entra_na_cena() {
    let codigo = "importar { Fila } de estruturas;\nvar f = novo Fila<inteiro>();\n\
                  f.enfileirar(5);\nescreva(f.desenfileirar());\n";
    viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let j = viagem_cenas(0, 256);
    let passos = lista(&j, "passos");
    assert!(passos.len() < 6, "{}", passos.len());
    assert!(passos.iter().all(|p| p.obter("biblioteca").is_none()));
    assert!(viagem_cenas(10_000, 5).obter("passos").is_some());
    viagem_fechar();
}
