//! Quando números viram um grafo na cena e quando não viram: uma tabela de
//! placares e uma lista de lados de triângulos têm a mesma forma de uma matriz
//! de vizinhos e de uma lista de ligações. O que o programa faz com eles é que
//! diz qual é qual.

use std::path::Path;

use gandr_cli::desenhos::painel_da_cena_json;
use gandr_cli::json::Json;
use gandr_cli::viagem::{self, OpcoesViagem};

const NAO_SAO: &[(&str, &str)] = &[
    (
        "placar",
        r#"var jogos = [[0, 3, 1], [2, 0, 0], [1, 1, 0]];
var feitos = vetor(3, 0);
var sofridos = vetor(3, 0);
var zeros = 0;
para i em 0..3 {
    para j em 0..3 {
        se i == j { continua; }
        feitos[i] += jogos[i][j];
        sofridos[j] += jogos[i][j];
        se jogos[i][j] == 0 { zeros += 1; }
    }
}
escreva(feitos, sofridos, zeros);
"#,
    ),
    (
        "estrada",
        r#"var km = [[0, 40, 95], [40, 0, 60], [95, 60, 0]];
var rota = [0, 2, 1, 0];
var total = 0;
para k em 0..3 {
    total += km[rota[k]][rota[k + 1]];
}
var longe = 0;
para i em 0..3 {
    para j em 0..3 {
        se km[i][j] > longe { longe = km[i][j]; }
    }
}
escreva(total, longe);
"#,
    ),
    (
        "notas",
        r#"var notas = [[7, 5, 9], [6, 8, 4], [10, 9, 8]];
var soma = vetor(3, 0);
var porProva = vetor(3, 0);
para i em 0..3 {
    para j em 0..3 {
        soma[i] = soma[i] + notas[i][j];
        porProva[j] = porProva[j] + notas[i][j];
    }
}
var melhor = 0;
para i em 1..3 {
    se soma[i] > soma[melhor] { melhor = i; }
}
escreva("melhor", melhor, "com", notas[melhor][0]);
"#,
    ),
    (
        "triangulos",
        r#"var medidas = [(3, 4, 5), (6, 6, 6), (2, 9, 4)];
var iguais = 0;
para cada (p, q, r) em medidas {
    se p + q > r e p + r > q e q + r > p {
        se p == q e q == r { iguais += 1; }
    }
}
escreva(iguais);
"#,
    ),
    (
        "datas",
        r#"var datas = [(7, 9, 1822), (15, 11, 1889), (22, 4, 1500), (4, 4, 1949)];
var antiga = datas[0];
var iguais = 0;
para cada d em datas {
    var (dia, mes, ano) = d;
    var (da, ma, aa) = antiga;
    se ano < aa ou ano == aa e (mes < ma ou mes == ma e dia < da) { antiga = d; }
    se dia == mes { iguais += 1; }
}
escreva(antiga, iguais);
"#,
    ),
    (
        "caixas",
        r#"registro Caixa { largura: inteiro; altura: inteiro; fundo: inteiro; }
var caixas = [Caixa(largura: 3, altura: 3, fundo: 2), Caixa(largura: 4, altura: 5, fundo: 1)];
var cubos = 0;
var maior = 0;
para cada c em caixas {
    se c.largura == c.altura e c.altura == c.fundo { cubos += 1; }
    var volume = c.largura * c.altura * c.fundo;
    se volume > maior { maior = volume; }
}
escreva(cubos, maior);
"#,
    ),
    (
        "trechos",
        r#"var v = [4, 1, 7, 3, 2, 8];
var acum = vetor(7, 0);
para i em 0..6 { acum[i + 1] = acum[i] + v[i]; }
var perguntas = [(0, 2), (1, 4), (3, 5)];
para cada (l, r) em perguntas {
    escreva(l, r, acum[r + 1] - acum[l]);
}
"#,
    ),
    (
        "reunioes",
        r#"var reunioes = [(9, 10), (10, 12), (11, 13), (15, 16)];
var juntas = [reunioes[0]];
para k em 1..4 {
    var (ini, fim) = reunioes[k];
    var (a, b) = juntas.ultimo();
    se ini <= b {
        juntas.removerUltimo();
        juntas.adicionar((a, maximo(b, fim)));
    } senao {
        juntas.adicionar((ini, fim));
    }
    se ini == b { escreva("sem folga"); }
}
escreva(juntas);
"#,
    ),
    (
        "trocas",
        r#"var v = [5, 3, 8, 1];
var trocas = [(0, 3), (1, 2), (2, 3)];
para cada (i, j) em trocas {
    var guarda = v[i];
    v[i] = v[j];
    v[j] = guarda;
}
escreva(v);
"#,
    ),
    (
        "histograma",
        r#"var dados = [(1, 6), (3, 3), (5, 2), (6, 6)];
var vezes = vetor(7, 0);
var pares = 0;
para cada (a, b) em dados {
    vezes[a] += 1;
    vezes[b] += 1;
    se a == b { pares += 1; }
}
escreva(vezes, pares);
"#,
    ),
    (
        "calor",
        r#"var t = [[20, 22, 19], [25, 21, 18], [30, 28, 26]];
var frias = 0;
funcao doDia(d: inteiro): inteiro {
    var m = 0;
    para h em 0..3 { m += t[d][h]; }
    retorna m;
}
para d em 0..3 {
    se doDia(d) > 63 e t[d][d] > 20 { frias += 1; }
}
escreva(frias);
"#,
    ),
    (
        "codigos",
        r#"var nomes = ["pastel", "suco", "coxinha", "bolo"];
var preco = [7, 5, 6, 8];
var pedidos = [(0, 1), (2, 1), (3, 3)];
var vendidos = vetor(4, 0);
var caixa = 0;
para cada (comida, bebida) em pedidos {
    caixa += preco[comida] + preco[bebida];
    vendidos[comida] += 1;
    vendidos[bebida] += 1;
}
escreva("no caixa:", caixa);
para c em 0..4 { escreva(nomes[c], vendidos[c]); }
"#,
    ),
    (
        "circuito",
        r#"var linhas = [verdadeiro, falso, verdadeiro, falso, falso, falso];
var portas = [("e", 0, 1), ("ou", 1, 2), ("e", 3, 4)];
var nova = 3;
para cada (tipo, a, b) em portas {
    var sai = linhas[a] e linhas[b];
    se tipo == "ou" { sai = linhas[a] ou linhas[b]; }
    linhas[nova] = sai;
    nova += 1;
}
escreva("saida:", linhas[5]);

var estoque = [[4, 0, 2], [1, 5, 0], [3, 3, 1]];
var faltas = 0;
para loja em 0..3 {
    para item em 0..3 {
        se estoque[loja][item] == 0 { faltas += 1; }
    }
}
escreva("faltas:", faltas);
"#,
    ),
    (
        "giro-e-diagonal",
        r#"funcao gira(m: inteiro[][]): inteiro[][] {
    var r = [vetor(3, 0) para cada i em 0..3];
    para i em 0..3 { para j em 0..3 { r[j][2 - i] = m[i][j]; } }
    retorna r;
}
funcao pinta(m: inteiro[][], l: inteiro, c: inteiro) {
    se l >= 3 ou c >= 3 { retorna; }
    se m[l][c] == 9 { retorna; }
    m[l][c] = 9;
    pinta(m, l + 1, c);
    pinta(m, l, c + 1);
}
var m = gira([[4, 0, 2], [7, 1, 0], [3, 8, 5]]);
var soma = 0;
var fila = [(0, 0)];
enquanto nao fila.vazio() {
    var (l, c) = fila.removerPrimeiro();
    soma += m[l][c];
    se l + 1 < 3 e l == c { fila.adicionar((l + 1, c)); fila.adicionar((c, l + 1)); }
}
pinta(m, 0, 0);
escreva(soma, m);
"#,
    ),
    (
        "quem-esta-em-cada-equipe",
        r#"var equipes = [[0, 3], [1], [2, 4]];
var de = [0, 1, 2, 0, 2];
funcao junta(a: inteiro, b: inteiro) {
    para cada p em equipes[b] { equipes[a].adicionar(p); de[p] = a; }
    equipes[b] = [];
}
junta(0, 1);
junta(de[4], 0);
escreva(equipes, de);
"#,
    ),
];

const SAO: &[(&str, &str)] = &[
    (
        "visita",
        r#"var rua = [[falso, verdadeiro, falso], [verdadeiro, falso, verdadeiro], [falso, verdadeiro, falso]];
var fui = vetor(3, falso);
funcao ir(a: inteiro) {
    fui[a] = verdadeiro;
    para b em 0..3 { se rua[a][b] e nao fui[b] { ir(b); } }
}
ir(0);
escreva(fui);
"#,
    ),
    (
        "fila",
        r#"var custo = [[0, 5, 0], [0, 0, 7], [0, 0, 0]];
var chegou = vetor(3, -1);
chegou[0] = 0;
var fila = [0];
enquanto tamanho(fila) > 0 {
    var u = fila.removerPrimeiro();
    para v em 0..3 {
        se custo[u][v] > 0 e chegou[v] < 0 { chegou[v] = chegou[u] + custo[u][v]; fila.adicionar(v); }
    }
}
escreva(chegou);
"#,
    ),
    (
        "prim",
        r#"var fio = [[0, 4, 9], [4, 0, 2], [9, 2, 0]];
var dentro = vetor(3, falso);
dentro[0] = verdadeiro;
var total = 0;
para volta em 1..3 {
    var menor = 999;
    var qual = -1;
    para i em 0..3 { para j em 0..3 {
        se dentro[i] e nao dentro[j] e fio[i][j] < menor { menor = fio[i][j]; qual = j; }
    } }
    dentro[qual] = verdadeiro;
    total += menor;
}
escreva(total);
"#,
    ),
    (
        "vizinho-mais-perto",
        r#"var dist = [[0, 7, 3, 9], [7, 0, 5, 2], [3, 5, 0, 8], [9, 2, 8, 0]];
var ja = vetor(4, falso);
var aqui = 0;
ja[0] = verdadeiro;
var soma = 0;
para passo em 1..4 {
    var perto = -1;
    para c em 0..4 {
        se nao ja[c] e (perto == -1 ou dist[aqui][c] < dist[aqui][perto]) { perto = c; }
    }
    soma += dist[aqui][perto];
    ja[perto] = verdadeiro;
    aqui = perto;
}
escreva(soma);
"#,
    ),
    (
        "voos",
        r#"var voos = [(0, 1, 30), (1, 2, 20), (0, 2, 90), (2, 3, 10)];
var preco = vetor(4, 9999);
preco[0] = 0;
para k em 0..3 { para cada (a, b, p) em voos {
    se preco[a] + p < preco[b] { preco[b] = preco[a] + p; }
} }
escreva(preco);
"#,
    ),
    (
        "trilha",
        r#"var trens = [("Nova", "Bela"), ("Alta", "Nova"), ("Bela", "Mar")];
var onde = "Alta";
var andou = verdadeiro;
enquanto andou {
    andou = falso;
    para cada (sai, chega) em trens {
        se sai == onde { onde = chega; andou = verdadeiro; sustar; }
    }
}
escreva(onde);
"#,
    ),
    (
        "gargalo",
        r#"var sai = [0, 0, 1, 2];
var entra = [1, 2, 3, 3];
var limite = [5, 8, 6, 3];
var melhor = vetor(4, 0);
melhor[0] = 99;
var veio = vetor(4, -1);
para volta em 0..3 {
    para k em 0..4 {
        var a = sai[k];
        var b = entra[k];
        var passa = minimo(melhor[a], limite[k]);
        se passa > melhor[b] { melhor[b] = passa; veio[b] = a; }
    }
}
escreva(melhor, veio);
"#,
    ),
    (
        "pares-que-ligam",
        r#"var cabos = [(0, 1), (1, 2), (3, 4), (2, 0)];
var chefe = [0, 1, 2, 3, 4];
funcao chefeDe(x: inteiro): inteiro {
    var r = x;
    enquanto chefe[r] != r { r = chefe[r]; }
    retorna r;
}
para cada (a, b) em cabos {
    var ra = chefeDe(a);
    var rb = chefeDe(b);
    se ra == rb { escreva("ciclo", a, b); } senao { chefe[rb] = ra; }
}
"#,
    ),
    (
        "grupos-num-dicionario",
        r#"var grupo = {"Rio": 0, "Mage": 1, "Tere": 2};
var fibras = [("Rio", "Mage", 4), ("Mage", "Tere", 3), ("Rio", "Tere", 9)];
var custo = 0;
para cada (a, b, preco) em ordenado(fibras, chave: f => f.2) {
    se grupo[a] != grupo[b] {
        var velho = grupo[b];
        var novo_grupo = grupo[a];
        para cada (c, g) em grupo { se g == velho { grupo[c] = novo_grupo; } }
        custo += preco;
    }
}
escreva(custo);
"#,
    ),
    (
        "ordem-das-obras",
        r#"var antes = [("base", "topo"), ("base", "meio"), ("meio", "topo")];
var faltam = {"base": 0, "meio": 1, "topo": 2};
var prontas = ["base"];
enquanto tamanho(prontas) > 0 {
    var feita = prontas.removerPrimeiro();
    escreva(feita);
    para cada (de, para_onde) em antes {
        se de == feita {
            faltam[para_onde] -= 1;
            se faltam[para_onde] == 0 { prontas.adicionar(para_onde); }
        }
    }
}
"#,
    ),
    (
        "quantas-ligacoes",
        r#"var voos = [("Rio", "Natal"), ("Rio", "Belem"), ("Natal", "Belem")];
var grau = {"Rio": 0, "Natal": 0, "Belem": 0};
para cada (a, b) em voos {
    grau[a] += 1;
    grau[b] += 1;
}
escreva(grau);
"#,
    ),
    (
        "vizinho-num-registro",
        r#"registro Rua { para_: inteiro; minutos: inteiro; }
var ruas: Rua[][] = [[Rua(1, 4), Rua(2, 1)], [], [Rua(1, 2)]];
var tempo = vetor(3, 99);
tempo[0] = 0;
var pilha = [0];
enquanto nao pilha.vazio() {
    var u = pilha.removerUltimo();
    para cada r em ruas[u] {
        se tempo[u] + r.minutos < tempo[r.para_] {
            tempo[r.para_] = tempo[u] + r.minutos;
            pilha.adicionar(r.para_);
        }
    }
}
escreva(tempo);
"#,
    ),
    (
        "estado-e-letra",
        r#"registro Aperto { onde: texto; botao: texto; }
var regra: dicionario<Aperto, texto> = {
    Aperto("parada", "moeda"): "paga",
    Aperto("paga", "cafe"): "servindo",
    Aperto("servindo", "copo"): "parada"
};
var agora = "parada";
para cada b em ["moeda", "cafe", "copo"] {
    var a = Aperto(agora, b);
    se regra.contem(a) { agora = regra[a]; }
}
escreva(agora);
"#,
    ),
];

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

/// Os desenhos de todos os passos do programa.
fn desenhos(codigo: &str) -> Vec<Json> {
    let ler = |_: &Path| None;
    let p = gandr_cli::compilar_projeto(Path::new("p.gandr"), "p.gandr", codigo, &ler)
        .unwrap_or_else(|(_, d)| panic!("{d:?}"));
    let v = viagem::gravar(Box::new(p), "", &OpcoesViagem::default());
    let passos = (0..v.marcos.len()).filter_map(|k| v.retrato_com_usos(k));
    passos
        .flat_map(|r| match painel_da_cena_json(&r).0 {
            Json::Lista(ds) => ds,
            _ => Vec::new(),
        })
        .collect()
}

fn tem_grafo(ds: &[Json]) -> bool {
    let grafo = |d: &Json| texto(d, "forma") == "grafo";
    ds.iter()
        .any(|d| grafo(d) || d.obter("rede").is_some_and(grafo))
}

#[test]
fn quantidades_medidas_e_datas_nao_viram_grafo() {
    for (nome, codigo) in NAO_SAO {
        assert!(!tem_grafo(&desenhos(codigo)), "{nome} virou um grafo");
    }
}

#[test]
fn quem_anda_pelos_vertices_ganha_o_grafo() {
    for (nome, codigo) in SAO {
        assert!(tem_grafo(&desenhos(codigo)), "{nome} ficou sem o grafo");
    }
}

/// `unir(a, b)` não tem ida nem volta: a ligação sai sem ponta de seta.
#[test]
fn pares_que_se_juntam_nao_tem_direcao() {
    let (_, codigo) = SAO.iter().find(|(n, _)| *n == "pares-que-ligam").unwrap();
    let ds = desenhos(codigo);
    let redes: Vec<&Json> = ds.iter().filter_map(|d| d.obter("rede")).collect();
    let pecas = redes.last().and_then(|r| r.obter("cena")).unwrap();
    let pecas = pecas.obter("pecas").and_then(Json::lista).unwrap();
    let ligas = pecas
        .iter()
        .filter(|p| texto(p, "tipo") == "linha" && texto(p, "chave").contains('>'));
    for l in ligas {
        assert_ne!(l.obter("seta"), Some(&Json::Logico(true)), "{l:?}");
    }
}

/// Uma ponta ganha e a outra perde: a ligação sai de uma e chega na outra.
/// Com a mesma conta nas duas, ela não tem ida.
#[test]
fn ponta_que_ganha_e_ponta_que_perde_dao_direcao() {
    let com_seta = |segunda: &str| {
        let ds = desenhos(&format!(
            r#"var fretes = [(0, 2, 5), (1, 0, 7), (2, 3, 4), (3, 1, 6)];
var cidade = ["Ita", "Una", "Ibi", "Poa"];
var saldo = [0, 0, 0, 0];
para cada f em fretes {{
    saldo[f.0] += f.2;
    {segunda}
}}
para i em 0..4 {{ escreva(cidade[i], saldo[i]); }}
"#
        ));
        let redes: Vec<&Json> = ds.iter().filter_map(|d| d.obter("rede")).collect();
        let pecas = redes.last().and_then(|r| r.obter("cena")).unwrap();
        let pecas = pecas.obter("pecas").and_then(Json::lista).unwrap();
        let mut ligas = pecas.iter().filter(|p| texto(p, "tipo") == "linha");
        ligas.all(|l| l.obter("seta") == Some(&Json::Logico(true)))
    };
    assert!(com_seta("saldo[f.1] -= f.2;"));
    assert!(com_seta("saldo[f.1] = saldo[f.1] - f.2;"));
    assert!(!com_seta("saldo[f.1] += f.2;"));
}

/// O vetor de nomes lido na mesma posição diz quem é cada linha da tabela e
/// cada nó do grafo, também quando os nomes são letras.
#[test]
fn nomes_do_programa_vao_para_as_linhas_e_para_os_nos() {
    let ds = desenhos(
        r#"var letras: caractere[] = [];
para cada c em "sol" { letras.adicionar(c); }
var antes = vetor(3, vetor(3, 0));
antes[letras.indice(`s`)!][letras.indice(`o`)!] = 1;
antes[letras.indice(`o`)!][letras.indice(`l`)!] = 1;
var saiu = vetor(3, falso);
para volta em 0..3 {
    para c em 0..3 {
        var livre = nao saiu[c];
        para k em 0..3 {
            se nao saiu[k] e antes[k][c] == 1 { livre = falso; }
        }
        se livre { saiu[c] = verdadeiro; escreva(letras[c]); sustar; }
    }
}
"#,
    );
    let m = ds.iter().rfind(|d| texto(d, "forma") == "matriz").unwrap();
    let nomes = |chave| -> Vec<&str> {
        let ns = m.obter(chave).and_then(Json::lista).unwrap_or(&[]);
        ns.iter().filter_map(Json::texto).collect()
    };
    assert_eq!(nomes("nomesDasLinhas"), ["s", "o", "l"]);
    assert_eq!(nomes("nomesDasColunas"), ["s", "o", "l"]);
    let pecas = m.obter("rede").and_then(|r| r.obter("cena")).unwrap();
    let pecas = pecas.obter("pecas").and_then(Json::lista).unwrap();
    for l in ["s", "o", "l"] {
        assert!(pecas.iter().any(|p| texto(p, "texto") == l), "falta {l}");
    }
}
