//! Quem aparece em cada passo do Assistir: a variável que a linha usou, o item
//! da vez de um `para cada` e os índices que apontam de verdade.

use gandr_cli::json::Json;

use crate::projeto::ProjetoWeb;
use crate::{viagem_cenas, viagem_gravar};

fn lista<'a>(j: &'a Json, campo: &str) -> &'a [Json] {
    j.obter(campo).and_then(Json::lista).unwrap_or(&[])
}

fn passos(codigo: &str) -> Vec<Json> {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let compilou = r.obter("compilou").and_then(Json::logico);
    assert_eq!(compilou, Some(true), "{}", r.escrever());
    lista(&viagem_cenas(0, 1000), "passos").to_vec()
}

fn linha(p: &Json) -> i64 {
    p.obter("linha").and_then(Json::inteiro).unwrap()
}

fn de<'a>(p: &'a Json, nome: &str) -> Option<&'a Json> {
    let chama = |d: &&Json| lista(d, "nomes").iter().any(|n| n.texto() == Some(nome));
    let texto = |d: &&Json| d.obter("nome").and_then(Json::texto) == Some(nome);
    let d = lista(p, "desenhos").iter().find(chama);
    d.or_else(|| lista(p, "letras").iter().find(texto))
}

/// O campo de uma estrutura em cada passo em que ele muda.
fn muda(codigo: &str, nome: &str, campo: &str) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for p in passos(codigo) {
        let agora = de(&p, nome)
            .and_then(|d| d.obter(campo))
            .map(Json::escrever);
        let agora = agora.unwrap_or_default();
        if v.last() != Some(&agora) {
            v.push(agora);
        }
    }
    v
}

/// `nome=valor` de quem aponta para a estrutura nos passos da linha `l`.
fn apontam(codigo: &str, nome: &str, l: i64) -> Vec<String> {
    let ps = passos(codigo);
    let ps = ps.iter().filter(|p| linha(p) == l);
    ps.filter_map(|p| {
        let nomes = lista(de(p, nome)?, "apontados").iter().map(|a| {
            let eixo = a.obter("eixo").and_then(Json::inteiro) == Some(1);
            let quem = a.obter("nome").and_then(Json::texto).unwrap();
            let valor = a.obter("valor").and_then(Json::inteiro).unwrap();
            let longe = a.obter("longe").is_some();
            format!(
                "{}{quem}={valor}{}",
                if eixo { "C:" } else { "" },
                if longe { " longe" } else { "" }
            )
        });
        Some(nomes.collect::<Vec<_>>().join(" "))
    })
    .collect()
}

#[test]
fn a_variavel_do_bloco_fica_ate_o_passo_seguinte() {
    let ps = passos(
        "var frutas = [4, 7, 10];
var pares = 0;
para i em 0..3 {
    var resto = frutas[i] % 2;
    se resto == 0 { pares += 1; }
}
escreva(pares);
",
    );
    let tem = |p: &Json, campo: &str| {
        let nomes = lista(p, campo).iter();
        nomes.filter_map(Json::texto).any(|n| n == "resto")
    };
    let saem: Vec<i64> = ps.iter().filter(|p| tem(p, "saindo")).map(linha).collect();
    // depois da última linha de cada volta, na volta do laço e na saída dele
    assert_eq!(saem.len(), 3, "{saem:?}");
    let vista = |p: &Json| {
        let qs = lista(p, "quadros")
            .iter()
            .flat_map(|q| lista(q, "variaveis"));
        let todas: Vec<&Json> = qs.chain(lista(p, "globais")).collect();
        todas
            .iter()
            .any(|v| v.obter("nome").and_then(Json::texto) == Some("resto"))
    };
    // quem está saindo ainda está na memória do passo; na última linha já não
    assert!(ps.iter().filter(|p| tem(p, "saindo")).all(vista));
    assert!(!vista(ps.iter().find(|p| linha(p) == 7).unwrap()) || saem.contains(&7));
}

#[test]
fn para_cada_marca_o_item_da_vez() {
    let dicionario = "var idade = {\"Bia\": 9, \"Leo\": 7, \"Gil\": 8};
var soma = 0;
para cada (quem, anos) em idade { soma += anos; }
";
    assert_eq!(muda(dicionario, "idade", "daVez"), ["", "0", "1", "2"]);
    let texto = "var frase = \"OLA\";
var vogais = 0;
para cada letra em frase.minusculo() {
    se letra == `o` ou letra == `a` { vogais += 1; }
}
";
    let mut letras = apontam(texto, "frase", 4);
    letras.dedup();
    assert_eq!(letras, ["letra=0", "letra=1", "letra=2"]);
    let juntas = "var ida = [1, 2];
var volta = [3, 4, 5];
var total = 0;
para cada passo_dado em ida.concatenar(volta) { total += passo_dado; }
";
    let passadas = |nome: &str| {
        let v = muda(juntas, nome, "marcas");
        let ultima = v.iter().rfind(|m| m.contains("passadas")).unwrap();
        ultima.split("\"passadas\":").nth(1).unwrap()[..7].to_string()
    };
    assert_eq!([passadas("ida"), passadas("volta")], ["[[0,1]]", "[[0,2]]"]);
    let ali = "var recado = \"sol chuva vento\";
para cada palavra em recado.dividir(\" \") {
    escreva(palavra);
}
";
    let onde = |p: &Json| {
        let l = lista(p, "listas").first()?;
        assert_eq!(lista(l, "itens").len(), 3);
        l.obter("onde").and_then(Json::inteiro)
    };
    let ps = passos(ali);
    let na_linha = ps.iter().filter(|p| linha(p) == 3);
    assert_eq!(na_linha.filter_map(onde).collect::<Vec<_>>(), [0, 1, 2]);
}

#[test]
fn quanto_se_salta_nao_e_posicao() {
    let h = "var v = [9, 4, 7, 1, 8, 2];
var salto = 3;
enquanto salto > 0 {
    para i em salto..6 {
        var j = i;
        enquanto j >= salto e v[j - salto] > v[j] {
            v[j - salto], v[j] = v[j], v[j - salto];
            j -= salto;
        }
    }
    salto = salto / 2;
}
";
    let em = apontam(h, "v", 6);
    assert_eq!(em[0], "i=3 j=3 j - salto=0");
    assert!(
        em.iter()
            .all(|p| !p.replace("- salto=", "").contains("salto=")),
        "{em:?}"
    );
}

#[test]
fn parametro_que_a_funcao_usa_como_indice_aponta() {
    let params = "funcao pinta(tela, l, c) {
    tela[l][c] = 1;
}
var tela = [[0, 0, 0], [0, 0, 0]];
pinta(tela, 1, 2);
pinta(tela, 0, 1);
";
    assert_eq!(apontam(params, "tela", 2), ["C:c=2 l=1", "C:c=1 l=0"]);
}

#[test]
fn casas_livres_do_vetor_que_da_a_volta() {
    let anel = "classe Roda {
    casas: inteiro[];
    comeco: inteiro = 0;
    ha: inteiro = 0;
    construtor(n: inteiro) { isto.casas = vetor(n, 0); }
    entra(x: inteiro) {
        isto.casas[(isto.comeco + isto.ha) % tamanho(isto.casas)] = x;
        isto.ha += 1;
    }
    sai(): inteiro {
        var x = isto.casas[isto.comeco];
        isto.comeco = (isto.comeco + 1) % tamanho(isto.casas);
        isto.ha -= 1;
        retorna x;
    }
}
var r = novo Roda(4);
r.entra(5);
r.entra(6);
r.sai();
r.entra(7);
";
    let ps = passos(anel);
    let livres = ps.iter().filter(|p| linha(p) > 17).map(|p| {
        let d = lista(p, "desenhos").iter().find_map(|d| d.obter("vagas"));
        d.map(Json::escrever).unwrap_or_default()
    });
    let livres: Vec<String> = livres.collect();
    assert_eq!(livres, ["[0,1,2,3]", "[1,2,3]", "[2,3]", "[0,2,3]"]);
}

#[test]
fn indice_de_fora_que_a_chamada_nao_usa_fica_de_longe() {
    let fora = "var lista = [4, 5, 6];
var i = 1;
funcao dobro(n) {
    var r = n * 2;
    retorna r;
}
escreva(dobro(lista[i]));
escreva(lista[i]);
";
    assert_eq!(apontam(fora, "lista", 4), ["i=1 longe"]);
    assert_eq!(apontam(fora, "lista", 7), ["i=1"]);
}

#[test]
fn a_mesma_execucao_da_sempre_os_mesmos_ponteiros() {
    // os limites passam por três contas antes de voltar para eles mesmos
    let codigo = "funcao acha(v, x, a, b) {
    se a > b { retorna -1; }
    var passo_dado = (b - a) / 3;
    var p = a + passo_dado;
    var q = b - passo_dado;
    se v[p] == x { retorna p; }
    se v[q] == x { retorna q; }
    se x < v[p] { retorna acha(v, x, a, p - 1); }
    se x > v[q] { retorna acha(v, x, q + 1, b); }
    retorna acha(v, x, p + 1, q - 1);
}
var alturas = [2, 5, 8, 11, 14, 17, 20, 23];
escreva(acha(alturas, 14, 0, tamanho(alturas) - 1));
";
    for _ in 0..12 {
        let em = apontam(codigo, "v", 2);
        assert!(em[0].contains("a=0") && em[0].contains("b=7"), "{em:?}");
    }
}
