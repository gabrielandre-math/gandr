//! O que a cena do Assistir recebe de cada estrutura: quem aponta para ela, o
//! trecho que ainda conta e as casas por onde a volta já passou.

use gandr_cli::json::Json;

use crate::projeto::ProjetoWeb;
use crate::{viagem_cenas, viagem_gravar};

fn lista<'a>(j: &'a Json, campo: &str) -> &'a [Json] {
    j.obter(campo).and_then(Json::lista).unwrap_or(&[])
}

fn ponteiros(j: &Json) -> String {
    let nomes = lista(j, "apontados").iter().map(|a| {
        let coluna = a.obter("eixo").and_then(Json::inteiro) == Some(1);
        let nome = a.obter("nome").and_then(Json::texto).unwrap();
        let valor = a.obter("valor").and_then(Json::inteiro).unwrap();
        format!("{}{nome}={valor}", if coluna { "C:" } else { "" })
    });
    nomes.collect::<Vec<_>>().join(" ")
}

fn marca(j: &Json, qual: &str) -> String {
    j.obter("marcas")
        .and_then(|m| m.obter(qual))
        .map(|x| x.escrever())
        .unwrap_or_default()
}

fn trecho(j: &Json) -> String {
    j.obter("trecho").map(|t| t.escrever()).unwrap_or_default()
}

/// `(linha, o que a cena recebe da estrutura ou do texto)` em cada passo em
/// que `nome` está na tela.
fn vistas(codigo: &str, nome: &str) -> Vec<(i64, Json)> {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let compilou = r.obter("compilou").and_then(Json::logico);
    assert_eq!(compilou, Some(true), "{}", r.escrever());
    let total = r.obter("total").and_then(Json::inteiro).unwrap();
    assert!(total < 1000, "um programa pequeno");
    let j = viagem_cenas(0, 1000);
    let mut v = Vec::new();
    for p in lista(&j, "passos") {
        let linha = p.obter("linha").and_then(Json::inteiro).unwrap();
        let chama = |d: &&Json| lista(d, "nomes").iter().any(|n| n.texto() == Some(nome));
        let texto = |d: &&Json| d.obter("nome").and_then(Json::texto) == Some(nome);
        let d = lista(p, "desenhos").iter().find(chama);
        if let Some(d) = d.or_else(|| lista(p, "letras").iter().find(texto)) {
            v.push((linha, d.clone()));
        }
    }
    v
}

const PROCURAR: &str = "funcao procurar(casas, chave) {
    var de, fora = 0, tamanho(casas);
    var voltas = 0;
    enquanto de < fora {
        var m = (de + fora) / 2;
        voltas += 1;
        se casas[m] < chave { de = m + 1; } senao { fora = m; }
    }
    retorna de;
}
var pomar = [3, 8, 12, 20, 31];
escreva(procurar(pomar, 25));
";

#[test]
fn limites_da_busca_apontam_do_comeco_ao_fim_da_funcao() {
    let v = vistas(PROCURAR, "casas");
    let nos = |l: i64| {
        v.iter()
            .filter(move |(x, _)| *x == l)
            .map(|(_, d)| ponteiros(d))
    };
    // antes de a primeira volta ler alguma casa os dois já apontam, e o que
    // fica fora do vetor vale uma casa além do fim
    assert_eq!(nos(4).next().unwrap(), "de=0 fora=5");
    assert!(nos(7).all(|p| p.contains("de=") && p.contains("fora=") && p.contains("m=")));
    assert_eq!(nos(9).next_back().unwrap(), "de=4 fora=4");
    // o contador não é posição de nada
    assert!(v.iter().all(|(_, d)| !ponteiros(d).contains("voltas")));
}

#[test]
fn trecho_da_busca_encolhe() {
    let v = vistas(PROCURAR, "casas");
    let mut ts: Vec<String> = v.iter().map(|(_, d)| trecho(d)).collect();
    ts.dedup();
    assert_eq!(&ts[..3], ["", "[3,4]", "[4,4]"]);
}

#[test]
fn valor_parecido_com_posicao_nao_aponta() {
    let v = vistas(
        "var notas = [2, 0, 1, 2];
var maior = 0;
var soma = 0;
var quantas = tamanho(notas);
para i em 0..quantas {
    soma += notas[i];
    se notas[i] > maior { maior = notas[i]; }
}
escreva(maior, soma);
",
        "notas",
    );
    let todos = v.iter().flat_map(|(_, d)| lista(d, "apontados"));
    assert!(todos
        .map(|a| a.obter("nome").and_then(Json::texto))
        .all(|n| n == Some("i")));
}

#[test]
fn indice_em_menos_um_continua_apontando() {
    let v = vistas(
        "var f = [5, 3];
var x = f[1];
var j = 0;
enquanto j >= 0 e f[j] > x {
    f[j + 1] = f[j];
    j -= 1;
}
f[j + 1] = x;
",
        "f",
    );
    assert_eq!(ponteiros(&v.last().unwrap().1), "j=-1");
}

#[test]
fn dois_lacos_com_o_mesmo_nome_nao_se_misturam() {
    let v = vistas(
        "var a = [1, 2];
var b = [3, 4, 5];
para i em 0..2 { a[i] += 1; }
para i em 0..3 { b[i] += 1; }
",
        "a",
    );
    let na = |l: i64| {
        v.iter()
            .filter(move |(x, _)| *x == l)
            .map(|(_, d)| ponteiros(d))
    };
    assert!(na(3).any(|p| p == "i=1"));
    assert!(na(4).all(|p| p.is_empty()));
}

#[test]
fn matriz_poe_linha_e_coluna_mesmo_com_o_indice_trocado() {
    let v = vistas(
        "var m = [[1, 2], [3, 4]];
para i em 0..2 {
    para j em i + 1..2 {
        m[i][j], m[j][i] = m[j][i], m[i][j];
    }
}
",
        "m",
    );
    let troca = v.iter().find(|(l, _)| *l == 4).unwrap();
    let ps = ponteiros(&troca.1);
    let mut ps: Vec<&str> = ps.split(' ').collect();
    ps.sort_unstable();
    assert_eq!(ps, ["C:i=0", "C:j=1", "i=0", "j=1"]);
}

#[test]
fn casas_percorridas_valem_a_volta_de_fora() {
    let v = vistas(
        "var pesos = [4, 9, 2];
var total = 0;
para rodada em 0..2 {
    para k em 0..3 {
        total += pesos[k];
    }
}
",
        "pesos",
    );
    let lidas: Vec<String> = v
        .iter()
        .filter(|(_, d)| marca(d, "lidas") != "[]")
        .map(|(_, d)| marca(d, "passadas"))
        .collect();
    let volta = ["[[0,0]]", "[[0,1]]", "[[0,2]]"];
    assert_eq!(lidas, [volta, volta].concat());
}

#[test]
fn retrocesso_mostra_so_o_escolhido_agora() {
    let v = vistas(
        "var dentro = [falso, falso];
funcao escolhe(i) {
    se i == 2 { retorna; }
    dentro[i] = verdadeiro;
    escolhe(i + 1);
    dentro[i] = falso;
    escolhe(i + 1);
}
escolhe(0);
",
        "dentro",
    );
    for (_, d) in &v {
        let ps = marca(d, "passadas");
        let ligados = d.escrever();
        assert!(ps.matches('[').count() <= 3, "{ps} em {ligados}");
    }
    assert!(v.iter().any(|(_, d)| marca(d, "passadas") == "[[0,1]]"));
    // desfeita a primeira, só a segunda continua escolhida
    assert!(v.iter().any(|(_, d)| marca(d, "passadas") == "[[1,1]]"));
    assert_eq!(marca(&v.last().unwrap().1, "passadas"), "[]");
}

#[test]
fn texto_abre_com_a_letra_da_volta_e_com_indice_em_conta() {
    let v = vistas(
        "var fruta = \"uva\";
var vogais = 0;
para cada letra em fruta {
    se letra == `u` ou letra == `a` { vogais += 1; }
}
",
        "fruta",
    );
    let mut ps: Vec<String> = v.iter().map(|(_, d)| ponteiros(d)).collect();
    ps.dedup();
    assert_eq!(ps, ["", "letra=0", "letra=1", "letra=2"]);

    let v = vistas(
        "var chave = \"sol\";
var s = \"\";
para k em 0..5 {
    s += texto(chave[k % 3]);
}
",
        "chave",
    );
    let mut lidas: Vec<String> = v.iter().map(|(_, d)| marca(d, "lidas")).collect();
    lidas.retain(|l| l != "[]");
    assert_eq!(
        lidas,
        ["[[0,0]]", "[[1,1]]", "[[2,2]]", "[[0,0]]", "[[1,1]]"]
    );
}

#[test]
fn topo_da_pilha_em_vetor_aponta_vazia_e_cheia() {
    let v = vistas(
        "classe Cesta {
    publico itens = [0, 0];
    publico topo = 0;
    publico por(x) { isto.itens[isto.topo] = x; isto.topo += 1; }
    publico tirar(): inteiro { isto.topo -= 1; retorna isto.itens[isto.topo]; }
}
var c = novo Cesta();
c.por(7);
c.por(8);
escreva(c.tirar());
",
        "c.itens",
    );
    let ps: Vec<String> = v.iter().map(|(_, d)| ponteiros(d)).collect();
    assert!(ps.iter().all(|p| p.contains("topo=")), "{ps:?}");
    assert!(ps.iter().any(|p| p.contains("topo=0")));
    assert!(ps.iter().any(|p| p.contains("topo=2")));
}

#[test]
fn painel_do_editor_nao_recebe_o_que_e_so_da_cena() {
    let r = viagem_gravar(&ProjetoWeb::de_um(PROCURAR), "", 0);
    assert!(r.obter("total").is_some());
    let j = crate::viagem_web::viagem_passos(0, 64);
    for p in lista(&j, "passos") {
        assert!(p.obter("letras").is_none());
        for d in lista(p, "desenhos") {
            assert!(d.obter("trecho").is_none());
            assert!(lista(d, "apontados")
                .iter()
                .all(|a| a.obter("campo").is_none()));
        }
    }
}

#[test]
fn quanto_se_anda_nao_aponta_e_a_vizinha_lida_nao_se_apaga() {
    let v = vistas(
        "var medidas = [4, 7, 1, 9, 3];
var soma = 0;
para passo em 2..4 {
    para de em 0..4 - passo {
        var ate1 = de + passo - 1;
        para k em de..ate1 {
            soma += medidas[k] * medidas[ate1 + 1] * medidas[de];
        }
    }
}
",
        "medidas",
    );
    assert!(v.iter().any(|(_, d)| ponteiros(d).contains("de=")));
    assert!(v.iter().any(|(_, d)| ponteiros(d).contains("ate1=")));
    assert!(v.iter().all(|(_, d)| !ponteiros(d).contains("passo=")));
    // `medidas[ate1 + 1]` entra na conta: nada fica fora do trecho
    assert!(v.iter().all(|(_, d)| trecho(d).is_empty()));
}

#[test]
fn auxiliar_chamada_no_laco_mantem_o_trecho_de_quem_chamou() {
    let v = vistas(
        "funcao mudar(copos: inteiro[], x: inteiro, y: inteiro) {
    copos[x] = copos[x] + copos[y];
}
funcao dobrar(copos: inteiro[], ini: inteiro, fim: inteiro) {
    var c = ini;
    var d = fim;
    enquanto c < d {
        mudar(copos, c, d);
        c += 1;
        d -= 1;
    }
}
var mesa = [1, 2, 3, 4, 5, 6];
dobrar(mesa, 1, 4);
",
        "mesa",
    );
    let na = |l: i64| {
        let ds = v.iter().filter(move |(x, _)| *x == l);
        ds.map(|(_, d)| trecho(d)).collect::<Vec<_>>()
    };
    assert_eq!(na(2), ["[1,4]", "[2,3]"]);
    // o mesmo da linha que chamou
    assert_eq!(na(2), na(8));
}
