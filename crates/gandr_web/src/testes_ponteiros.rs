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

/// Os nomes que apontam para `nome` enquanto a linha `linha` está para rodar.
fn apontam(codigo: &str, nome: &str, linha: i64) -> Vec<String> {
    let v = vistas(codigo, nome);
    let nela = v.iter().filter(|(l, _)| *l == linha);
    nela.map(|(_, d)| ponteiros(d)).collect()
}

#[test]
fn indice_em_conta_aponta_com_a_conta_e_nao_com_o_nome() {
    let codigo = "var chuva = [30, 12, 8, 21];
para dia de 1 ate 4 {
    escreva(dia, chuva[dia - 1]);
}
";
    let ps = apontam(codigo, "chuva", 3);
    assert_eq!(ps, ["dia - 1=0", "dia - 1=1", "dia - 1=2", "dia - 1=3"]);
}

#[test]
fn a_vizinha_de_quem_ja_aponta_nao_ganha_outro_nome() {
    let codigo = "var pesos = [4, 1, 3];
para p em 0..2 {
    se pesos[p] > pesos[p + 1] { escreva(p); }
}
";
    let mut ps = apontam(codigo, "pesos", 3);
    ps.dedup();
    assert_eq!(ps, ["p=0", "p=1"]);
}

#[test]
fn numa_tabela_em_fileira_a_coluna_sozinha_nao_aponta() {
    let codigo = "var mapa = vetor(12, 0);
para lin em 0..3 {
    para col em 0..4 {
        mapa[lin * 4 + col] = lin;
    }
}
";
    let v = vistas(codigo, "mapa");
    let na = |l: i64| v.iter().filter(move |(x, _)| *x == l);
    let ps: Vec<String> = na(4).map(|(_, d)| ponteiros(d)).collect();
    assert_eq!(ps[5], "lin * 4 + col=5");
    assert!(ps.iter().all(|p| p.starts_with("lin * 4 + col=")));
    assert!(na(4).all(|(_, d)| d.obter("dobra").and_then(Json::inteiro) == Some(4)));
}

#[test]
fn numero_de_voltas_e_distancia_nao_apontam() {
    let codigo = "funcao quantas(n: inteiro): inteiro { retorna n / 2; }
var fila = [5, 6, 7, 8];
var voltas = quantas(4);
para k em 0..voltas { fila[k] += 1; }
";
    let v = vistas(codigo, "fila");
    assert!(v.iter().all(|(_, d)| !ponteiros(d).contains("voltas")));
    // `h` é quanto se anda, e nada fica apagado por causa dele
    let codigo = "var ondas = [9, 4, 7, 1, 8, 2];
var h = 3;
enquanto h > 0 {
    para m em h..6 {
        var x = ondas[m];
        var q = m;
        enquanto q >= h e ondas[q - h] > x {
            ondas[q] = ondas[q - h];
            q = q - h;
        }
        ondas[q] = x;
    }
    h = h / 2;
}
";
    let v = vistas(codigo, "ondas");
    assert!(v.iter().all(|(_, d)| trecho(d).is_empty()));
    assert!(v.iter().any(|(_, d)| ponteiros(d).contains("q - h=")));
    let sozinho = |p: String| p.replace("q - h", "").contains("h=");
    assert!(v.iter().all(|(_, d)| !sozinho(ponteiros(d))));
}

#[test]
fn trecho_e_dos_limites_e_nao_de_quem_anda_entre_eles() {
    let codigo = "var copas = [3, 1, 4, 1, 5];
var esq = 1;
var dir = 4;
enquanto esq < dir {
    para (var k = esq; k < dir; k++) { copas[k] += 1; }
    dir--;
    esq++;
}
";
    let v = vistas(codigo, "copas");
    let ts: Vec<String> = v.iter().map(|(_, d)| trecho(d)).collect();
    assert!(ts.contains(&"[1,4]".to_string()), "{ts:?}");
    assert!(ts.contains(&"[2,3]".to_string()), "{ts:?}");
    assert!(!ts.contains(&"[2,4]".to_string()), "{ts:?}");
}

#[test]
fn par_tirado_de_uma_pilha_limita_o_vetor() {
    let codigo = "var notas = [4, 2, 9, 1];
var falta = [(0, 3)];
enquanto tamanho(falta) > 0 {
    var (p, u) = falta.removerUltimo();
    var a = p;
    var b = u;
    enquanto a < b {
        notas[a] += notas[b];
        a++;
        b--;
    }
    se p < u { falta.adicionar((p, b)); }
}
";
    let v = vistas(codigo, "notas");
    let na: Vec<&Json> = v.iter().filter(|(l, _)| *l == 8).map(|(_, d)| d).collect();
    assert!(ponteiros(na[0]).contains("p=0") && ponteiros(na[0]).contains("u=3"));
    assert!(v.iter().any(|(_, d)| trecho(d) == "[0,1]"));
}

#[test]
fn quem_guarda_a_melhor_posicao_nao_segura_o_trecho() {
    let codigo = "var alt = [2, 7, 5, 9];
var topo = 0;
para i em 0..4 {
    se alt[i] > alt[topo] { topo = i; }
}
var onde = 0;
para i em 0..4 { se alt[i] == 5 { onde = i; } }
escreva(alt[topo], onde);
";
    let v = vistas(codigo, "alt");
    let guarda = |nome: &str| {
        let ds = v.iter().flat_map(|(_, d)| lista(d, "apontados"));
        ds.filter(|a| a.obter("nome").and_then(Json::texto) == Some(nome))
            .any(|a| a.obter("guarda").is_some())
    };
    assert!(guarda("onde"));
    assert!(!guarda("topo"));
}

#[test]
fn posicao_do_caso_base_so_aponta_na_chamada_que_chega_nele() {
    let codigo = "var pontas = [4, 8, 1, 6];
funcao soma(galho: inteiro, alto: inteiro): inteiro {
    se alto == 0 {
        retorna pontas[galho];
    }
    retorna soma(galho * 2, alto - 1) + soma(galho * 2 + 1, alto - 1);
}
escreva(soma(0, 2));
";
    assert_eq!(
        apontam(codigo, "pontas", 4),
        ["galho=0", "galho=1", "galho=2", "galho=3"]
    );
    assert!(apontam(codigo, "pontas", 6).iter().all(|p| p.is_empty()));
}

#[test]
fn mapa_de_textos_vira_quadro_de_letras() {
    let codigo = "var planta = [\"#..\", \"..#\"];
var livres = 0;
para l em 0..2 {
    para c em 0..3 {
        se planta[l][c] == `.` { livres += 1; }
    }
}
var nomes = [\"ana\", \"bia\"];
escreva(nomes[1]);
";
    let v = vistas(codigo, "planta");
    let lidas: Vec<String> = v
        .iter()
        .filter_map(|(_, d)| d.obter("letreiro"))
        .map(|l| l.obter("lidas").unwrap().escrever())
        .collect();
    assert!(lidas.contains(&"[[1,2,2]]".to_string()), "{lidas:?}");
    assert!(v.iter().any(|(_, d)| ponteiros(d) == "C:c=2 l=1"));
    // uma lista de nomes do mesmo tamanho continua uma lista
    assert!(vistas(codigo, "nomes")
        .iter()
        .all(|(_, d)| d.obter("letreiro").is_none()));
}

/// O que os passos trazem no campo `campo`, um por passo que o tem.
fn campos(codigo: &str, campo: &str) -> Vec<Json> {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    assert_eq!(r.obter("compilou").and_then(Json::logico), Some(true));
    let j = viagem_cenas(0, 1000);
    let ps = lista(&j, "passos").iter();
    ps.filter_map(|p| p.obter(campo)).cloned().collect()
}

#[test]
fn lista_escrita_no_laco_diz_onde_esta() {
    let codigo = "var total = 0;
para cada moeda em [50, 25, 10] {
    total += moeda;
}
var caixa = [1, 2];
para cada x em caixa { total += x; }
";
    let ls = campos(codigo, "listas");
    let onde = |j: &Json| {
        j.lista().unwrap()[0]
            .obter("onde")
            .and_then(Json::inteiro)
            .unwrap()
    };
    let mut ks: Vec<i64> = ls.iter().map(onde).collect();
    ks.dedup();
    assert_eq!(ks, [0, 1, 2]);
    // a de `caixa` já aparece com o nome dela
    assert!(ls.iter().all(|j| j.lista().unwrap().len() == 1));
}

#[test]
fn busca_pela_metade_sem_vetor_tem_a_reta() {
    let raiz = "var lo = 0.0;
var hi = 9.0;
var centro = 0.0;
enquanto hi - lo > 1 {
    centro = (lo + hi) / 2;
    se centro * centro > 9 { hi = centro; } senao { lo = centro; }
}
";
    let r = campos(raiz, "reta");
    assert_eq!(
        r[0].obter("nomes").unwrap().escrever(),
        "[\"lo\",\"hi\",\"centro\"]"
    );
    // uma média, e o meio de um vetor, não são isso
    let media = "var a = 3; var b = 9; var m = (a + b) / 2; escreva(m);";
    assert!(campos(media, "reta").is_empty());
    assert!(campos(PROCURAR, "reta").is_empty());
}

#[test]
fn rotulo_do_campo_segue_o_vetor_que_a_linha_le() {
    let codigo = "classe Roda {
    lugares: inteiro[];
    ini: inteiro;
    construtor() { isto.lugares = [1, 2, 3]; isto.ini = 2; }
    primeiro(): inteiro { retorna isto.lugares[isto.ini]; }
    estica() {
        var antigos = isto.lugares;
        isto.lugares = vetor(6, 0);
        para k em 0..3 {
            isto.lugares[k] = antigos[(isto.ini + k) % 3];
        }
        isto.ini = 0;
    }
}
var r = novo Roda();
escreva(r.primeiro());
r.estica();
escreva(r.primeiro());
";
    let nela = apontam(codigo, "isto.lugares", 10);
    assert!(
        !nela.is_empty() && nela.iter().all(|p| !p.contains("ini")),
        "{nela:?}"
    );
    assert_eq!(apontam(codigo, "antigos", 10)[1], "(ini + k) % 3=0");
}

#[test]
fn a_volta_de_fora_apaga_o_que_a_de_antes_percorreu() {
    let codigo = "var notas = [5, 3, 8, 1];
para p em 0..2 {
    var menor = notas[p];
    var k = 3;
    enquanto k > p {
        se notas[k] < menor { menor = notas[k]; }
        k--;
    }
    escreva(menor);
}
";
    let v = vistas(codigo, "notas");
    let em = |linha: i64| -> Vec<String> {
        let da_linha = v.iter().filter(|(l, _)| *l == linha);
        da_linha.map(|(_, d)| marca(d, "passadas")).collect()
    };
    // no `para`, a segunda volta começa limpa; depois do laço de dentro, o que
    // ele olhou continua à vista
    assert!(em(3).iter().all(|m| m == "[]"), "{:?}", em(3));
    assert_eq!(em(9), ["[[1,3]]", "[[2,3]]"]);
}

#[test]
fn indice_que_so_anda_para_a_frente_nao_recomeca_a_passada() {
    let codigo = "var fila = [1, 2, 9, 3, 9, 4];
var i = 0;
var grupos = 0;
enquanto i < 6 {
    enquanto i < 6 e fila[i] < 9 { i++; }
    grupos++;
    i++;
}
";
    let v = vistas(codigo, "fila");
    let ultima = v.iter().rfind(|(l, _)| *l == 6).unwrap();
    assert_eq!(marca(&ultima.1, "passadas"), "[[0,5]]");
    let mut antes = 0;
    for (_, d) in &v[..v.len() - 1] {
        let agora = marca(d, "passadas").len();
        assert!(agora >= antes, "o verde sumiu no meio: {}", d.escrever());
        antes = agora.min(7);
    }
}

/// Os passos de um programa pequeno, como a cena os recebe.
fn passos(codigo: &str) -> Vec<Json> {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let compilou = r.obter("compilou").and_then(Json::logico);
    assert_eq!(compilou, Some(true), "{}", r.escrever());
    lista(&viagem_cenas(0, 1000), "passos").to_vec()
}

fn na_linha(ps: &[Json], linha: i64) -> Vec<&Json> {
    let dela = |p: &&Json| p.obter("linha").and_then(Json::inteiro) == Some(linha);
    ps.iter().filter(dela).collect()
}

#[test]
fn gerador_que_so_o_laco_segura_aparece_parado() {
    let ps = passos(
        "funcao degraus(topo: inteiro): Iteravel<inteiro> {
    var pe = 1;
    enquanto pe <= topo {
        produzir pe;
        pe += 2;
    }
}
var alto = 0;
para cada d em degraus(3) {
    alto += d;
}
escreva(alto);
",
    );
    let corpo = na_linha(&ps, 10);
    assert_eq!(corpo.len(), 2);
    for p in corpo {
        let montao = p.obter("montao").unwrap().escrever();
        assert!(montao.contains("degraus()"), "{montao}");
        assert!(montao.contains("\"pe\""), "{montao}");
    }
    // depois do laço ele já entregou tudo
    let fim = na_linha(&ps, 12)[0].obter("montao").unwrap().escrever();
    assert!(!fim.contains("degraus()"), "{fim}");
}

#[test]
fn objeto_ja_calculado_espera_a_outra_chamada_no_montao() {
    let ps = passos(
        "classe Peso {
    kg: inteiro;
    construtor(kg: inteiro) { isto.kg = kg; }
}
funcao faz(n: inteiro): Peso {
    var p = novo Peso(n);
    retorna p;
}
funcao soma(a: Peso, b: Peso): inteiro { retorna a.kg + b.kg; }
escreva(soma(faz(41), faz(52)));
",
    );
    // na segunda chamada, o primeiro Peso só existe na conta que espera
    let segunda = na_linha(&ps, 7);
    let montao = segunda[1].obter("montao").unwrap().escrever();
    assert!(
        montao.contains("\"41\"") && montao.contains("\"52\""),
        "{montao}"
    );
}

#[test]
fn a_lista_de_uma_soma_diz_onde_a_volta_esta() {
    let codigo = "var marcos = [4, 9];
para cada m em marcos + [20] {
    escreva(m);
}
";
    let ls = campos(codigo, "listas");
    let itens = |j: &Json| lista(&j.lista().unwrap()[0], "itens").len();
    assert!(!ls.is_empty() && ls.iter().all(|j| itens(j) == 3));
}

#[test]
fn a_funcao_de_dentro_aponta_para_o_vetor_da_de_fora() {
    let codigo = "funcao contar(pesos: inteiro[]): inteiro {
    var pares = 0;
    funcao olha(i: inteiro) {
        se i == tamanho(pesos) { retorna; }
        se pesos[i] % 2 == 0 { pares++; }
        olha(i + 1);
    }
    olha(0);
    retorna pares;
}
escreva(contar([3, 8]));
";
    let v = vistas(codigo, "pesos");
    let dentro = v.iter().filter(|(l, _)| (4..=6).contains(l));
    let dentro: Vec<_> = dentro.map(|(_, d)| d).collect();
    assert!(dentro.iter().all(|d| d.obter("espera").is_none()));
    assert!(dentro.iter().any(|d| ponteiros(d) == "i=1"));
}
