//! Testes do painel para grafos, tabelas hash, união e busca, dicionários e
//! conjuntos: o que cada valor do programa vira sem o aluno marcar nada e o
//! que acende em cada passo.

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

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

fn linha(p: &Json) -> i64 {
    p.obter("linha").and_then(Json::inteiro).unwrap()
}

/// O desenho da estrutura chamada `nome` no passo.
fn de<'a>(p: &'a Json, nome: &str) -> &'a Json {
    lista(p, "desenhos")
        .iter()
        .find(|d| lista(d, "nomes").iter().any(|n| n.texto() == Some(nome)))
        .unwrap_or_else(|| panic!("sem `{nome}`: {}", p.escrever()))
}

/// A forma de `nome` no último passo.
fn forma(codigo: &str, nome: &str) -> String {
    let ps = passos(codigo);
    texto(de(ps.last().unwrap(), nome), "forma").to_string()
}

fn pecas(d: &Json) -> &[Json] {
    lista(d.obter("cena").expect("tem cena"), "pecas")
}

/// Vértices como o programa os escreve: `gvA#0>gvB#0` vira `A>B`.
fn limpa(chave: &str) -> String {
    chave.replace("gv", "").replace("#0", "")
}

/// As peças com uso, em ordem: `A=lida A>B=passada`.
fn usos(d: &Json) -> String {
    let mut v: Vec<String> = pecas(d)
        .iter()
        .filter(|p| !texto(p, "uso").is_empty() && !texto(p, "chave").ends_with(".w"))
        .map(|p| format!("{}={}", limpa(texto(p, "chave")), texto(p, "uso")))
        .collect();
    v.sort();
    v.join(" ")
}

/// Que variável está em que peça: `atual:A vizinho:B`.
fn nomes(d: &Json) -> String {
    lista(d, "apontam")
        .iter()
        .map(|x| {
            let x = x.lista().unwrap();
            format!("{}:{}", x[0].texto().unwrap(), limpa(x[1].texto().unwrap()))
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn ligacoes(d: &Json) -> Vec<String> {
    pecas(d)
        .iter()
        .filter(|p| texto(p, "tipo") == "linha")
        .map(|p| limpa(texto(p, "chave")))
        .collect()
}

/// Os lugares dos vértices, para comparar um passo com outro.
fn lugares(d: &Json) -> Vec<(String, i64, i64)> {
    pecas(d)
        .iter()
        .filter(|p| texto(p, "tipo") == "circulo")
        .map(|p| {
            let n = |c: &str| p.obter(c).and_then(Json::numero).unwrap() as i64;
            (texto(p, "texto").to_string(), n("cx"), n("cy"))
        })
        .collect()
}

const LARGURA: &str =
    "var mapa = {\"A\": [\"B\", \"C\"], \"B\": [\"A\", \"D\"], \"C\": [\"A\"], \"D\": [\"B\"]};
var vistos = #{\"A\"};
var fila = [\"A\"];
enquanto nao fila.vazio() {
    var atual = fila.removerPrimeiro();
    para viz em mapa[atual] {
        se nao vistos.contem(viz) {
            vistos.adicionar(viz);
            fila.adicionar(viz);
        }
    }
}
escreva(vistos);
";

#[test]
fn busca_em_largura_acende_o_vertice_e_a_ligacao_olhada() {
    let ps = passos(LARGURA);
    let d = de(&ps[2], "mapa");
    assert_eq!(texto(d, "forma"), "grafo");
    assert_eq!(texto(d, "porque"), "cada vizinho também é uma chave");
    // cada volta do laço de dentro: o vértice aceso, a ligação e os nomes
    let mut vistos: Vec<(String, String)> = ps
        .iter()
        .filter(|p| linha(p) == 7)
        .map(|p| (usos(de(p, "mapa")), nomes(de(p, "mapa"))))
        .collect();
    vistos.dedup();
    let espera = [
        ("A=lida A>B=lida", "atual:A viz:B"),
        ("A=lida A>B=passada A>C=lida", "atual:A viz:C"),
        // a ligação sem direção é uma linha só, olhada agora pelo outro lado
        ("A=passada A>B=lida A>C=passada B=lida", "viz:A atual:B"),
        (
            "A=passada A>B=passada A>C=passada B=lida B>D=lida",
            "atual:B viz:D",
        ),
        (
            "A=passada A>B=passada A>C=lida B=passada B>D=passada C=lida",
            "viz:A atual:C",
        ),
        (
            "A=passada A>B=passada A>C=passada B=passada B>D=lida C=passada D=lida",
            "viz:B atual:D",
        ),
    ]
    .map(|(a, b)| (a.to_string(), b.to_string()));
    assert_eq!(vistos, espera);
    // dentro do laço a ligação continua acesa, mesmo na linha que não a lê
    let p = ps.iter().find(|p| linha(p) == 9).unwrap();
    assert_eq!(usos(de(p, "mapa")), "A=lida A>B=lida");
    // o grafo é o mesmo do começo ao fim: ninguém sai do lugar
    let primeiro = lugares(d);
    assert_eq!(primeiro.len(), 4);
    for p in &ps[2..] {
        assert_eq!(lugares(de(p, "mapa")), primeiro);
    }
}

#[test]
fn busca_em_profundidade_em_vetor_de_vizinhos() {
    let ps = passos(
        "var adj = [[1, 2], [0, 3], [0], [1]];
var visto = [falso, falso, falso, falso];
funcao visita(v: inteiro) {
    visto[v] = verdadeiro;
    para w em adj[v] {
        se nao visto[w] { visita(w); }
    }
}
visita(0);
",
    );
    let d = de(ps.last().unwrap(), "adj");
    assert_eq!(texto(d, "forma"), "grafo");
    assert_eq!(texto(d, "porque"), "a casa i guarda os vizinhos de i");
    assert_eq!(ligacoes(d), ["0>1", "0>2", "1>3"]);
    // na chamada de visita(3), os de cima já foram usados
    let p = ps
        .iter()
        .find(|p| linha(p) == 6 && nomes(de(p, "adj")).contains("v:3"))
        .unwrap();
    let d = de(p, "adj");
    assert_eq!(nomes(d), "w:1 v:3");
    assert_eq!(usos(d), "0=passada 0>1=passada 1=passada 1>3=lida 3=lida");
}

#[test]
fn dijkstra_com_pesos_em_pares_e_em_dicionario() {
    let corpo = "var dist = {\"s\": 0, \"t\": 99, \"x\": 99};
var abertos = [\"s\", \"t\", \"x\"];
enquanto nao abertos.vazio() {
    var u = abertos.removerPrimeiro();
    para (v, w) em ruas[u]ITENS {
        se dist[u] + w < dist[v] { dist[v] = dist[u] + w; }
    }
}
";
    for (ruas, itens) in [
        (
            "{\"s\": [(\"t\", 10), (\"x\", 5)], \"t\": [(\"x\", 1)], \"x\": [(\"t\", 3)]}",
            "",
        ),
        (
            "{\"s\": {\"t\": 10, \"x\": 5}, \"t\": {\"x\": 1}, \"x\": {\"t\": 3}}",
            ".itens()",
        ),
    ] {
        let ps = passos(&format!(
            "var ruas = {ruas};\n{}",
            corpo.replace("ITENS", itens)
        ));
        let d = de(ps.last().unwrap(), "ruas");
        assert_eq!(texto(d, "forma"), "grafo", "{ruas}");
        let pesos: Vec<&str> = pecas(d)
            .iter()
            .filter(|p| texto(p, "papel") == "etiqueta")
            .map(|p| texto(p, "texto"))
            .collect();
        assert_eq!(pesos, ["10", "5", "1", "3"]);
        // t e x se apontam: duas linhas, uma para cada lado
        assert_eq!(ligacoes(d), ["s>t", "s>x", "t>x", "x>t"]);
        let p = ps
            .iter()
            .filter(|p| linha(p) == 7)
            .find(|p| nomes(de(p, "ruas")) == "u:s v:x")
            .unwrap();
        assert!(usos(de(p, "ruas")).contains("s>x=lida"), "{ruas}");
        // o dicionário de distâncias diz em que chave cada variável está
        let dist = de(p, "dist");
        assert_eq!(texto(dist, "forma"), "dicionário");
        let onde: Vec<(&str, i64)> = lista(dist, "apontados")
            .iter()
            .map(|a| {
                (
                    texto(a, "nome"),
                    a.obter("valor").and_then(Json::inteiro).unwrap(),
                )
            })
            .collect();
        assert_eq!(onde, [("u", 0), ("v", 2)]);
    }
}

#[test]
fn na_duvida_continua_dicionario_vetor_ou_matriz() {
    for (codigo, nome, qual) in [
        // o vizinho não é chave e o nome não diz nada
        (
            "var turmas = {\"A\": [\"ana\"], \"B\": [\"bia\"]};",
            "turmas",
            "dicionário",
        ),
        (
            "var tabuada = {1: [1, 2, 3], 2: [2, 4, 6]};",
            "tabuada",
            "dicionário",
        ),
        // divisores: todo valor é chave, mas cada um aponta para si mesmo
        (
            "var divisores = {1: [1], 2: [1, 2], 3: [1, 3]};",
            "divisores",
            "dicionário",
        ),
        (
            "var paragrafos = {\"a\": [\"x\"], \"b\": [\"y\"]};",
            "paragrafos",
            "dicionário",
        ),
        // `adjetivos` começa com `adj`, e não é uma lista de adjacência
        (
            "var adjetivos = {\"bom\": [\"legal\"]};",
            "adjetivos",
            "dicionário",
        ),
        ("var m = [[1, 2], [0, 3]];", "m", "matriz"),
        ("var linhas = [[1, 2], [0], [1]];", "linhas", "matriz"),
        // um vizinho que não existe: o nome não basta
        ("var adj = [[1, 9], [0]];", "adj", "matriz"),
        // `tabela` de programação dinâmica não é tabela hash
        ("var tabela = [[1], [1, 1], [1, 2, 1]];", "tabela", "matriz"),
        ("var pai = [\"ana\", \"bia\"];", "pai", "vetor"),
        ("var pai = [0, 7];", "pai", "vetor"),
    ] {
        assert_eq!(
            forma(&format!("{codigo}\nescreva(\"fim\");\n"), nome),
            qual,
            "{codigo}"
        );
    }
    for (codigo, nome) in [
        (
            "var amigos = {\"ana\": #{\"bia\"}, \"bia\": #{\"ana\"}};",
            "amigos",
        ),
        // o nome diz: um vizinho sem chave própria também é vértice
        ("var grafo = {\"A\": [\"B\"]};", "grafo"),
        (
            "var listaDeAdjacencia = [[1], [0, 2], [1]];",
            "listaDeAdjacencia",
        ),
        ("var adj = [[(1, 5)], [(0, 5)]];", "adj"),
        // o peso antes do vizinho
        ("var g = {\"A\": [(4, \"B\")], \"B\": [(4, \"A\")]};", "g"),
        (
            "var pontos = {(0, 0): [(0, 1)], (0, 1): [(0, 0)]};",
            "pontos",
        ),
    ] {
        assert_eq!(
            forma(&format!("{codigo}\nescreva(\"fim\");\n"), nome),
            "grafo",
            "{codigo}"
        );
    }
}

#[test]
fn matriz_de_adjacencia_mostra_a_grade_e_o_grafo() {
    let ps = passos(
        "var adjacencia = [[0, 7, 0], [7, 0, 2], [0, 2, 0]];
var soma = 0;
para i de 0 ate 2 {
    para j de 0 ate 2 { soma += adjacencia[i][j]; }
}
",
    );
    let d = de(ps.last().unwrap(), "adjacencia");
    assert_eq!(texto(d, "forma"), "matriz");
    let rede = d.obter("rede").expect("o grafo ao lado da matriz");
    assert_eq!(ligacoes(rede), ["0>1", "1>2"]);
    let p = ps[1..]
        .iter()
        .find(|p| usos(de(p, "adjacencia").obter("rede").unwrap()).contains("1>2=lida"))
        .unwrap();
    let rede = de(p, "adjacencia").obter("rede").unwrap();
    assert!(usos(rede).contains("1=lida"));
    assert!(nomes(rede).contains("i:1"));
    // sem nome de grafo, só a matriz
    let ps = passos("var m = [[0, 1], [1, 0]];\nescreva(m);\n");
    assert!(de(ps.last().unwrap(), "m").obter("rede").is_none());
}

#[test]
fn grafo_matriz_da_biblioteca_tem_os_nomes_nas_bordas() {
    let ps = passos(
        "#nivel estruturas
importar { GrafoMatriz } de estruturas;
var g = novo GrafoMatriz([\"A\", \"B\", \"C\"]);
g.adicionarAresta(\"A\", \"C\", 4);
escreva(\"fim\");
",
    );
    let d = de(ps.last().unwrap(), "g");
    assert_eq!(texto(d, "forma"), "matriz");
    let rotulos: Vec<&str> = lista(d, "rotulos").iter().filter_map(Json::texto).collect();
    assert_eq!(rotulos, ["A", "B", "C"]);
    assert_eq!(ligacoes(d.obter("rede").unwrap()), ["A>C"]);
}

#[test]
fn grafo_da_biblioteca_acende_a_ligacao_do_laco() {
    let ps = passos(
        "#nivel estruturas
importar { Grafo } de estruturas;
var g = novo Grafo<texto>();
g.adicionarAresta(\"A\", \"B\");
g.adicionarAresta(\"A\", \"C\");
var n = 0;
para x em g.vizinhos(\"A\") {
    n += 1;
}
escreva(n);
",
    );
    let vistos: Vec<String> = ps
        .iter()
        .filter(|p| linha(p) == 8)
        .map(|p| usos(de(p, "g")))
        .collect();
    assert_eq!(vistos.len(), 2);
    assert!(vistos[0].contains("A>B=lida") && !vistos[0].contains("A>C=lida"));
    assert!(vistos[1].contains("A>C=lida") && !vistos[1].contains("A>B=lida"));
    // sem direção, a ligação de volta é a mesma linha
    assert_eq!(ligacoes(de(ps.last().unwrap(), "g")), ["A>B", "A>C"]);
}

#[test]
fn lista_de_arestas_mostra_as_casas_e_o_grafo_e_ordenar_nao_mexe_nele() {
    let ps = passos(
        "var arestas = [(\"A\", \"B\", 7), (\"B\", \"C\", 1), (\"A\", \"C\", 3)];
arestas.ordenarPor(a => a.2);
var total = 0;
para (u, v, p) em arestas {
    total += p;
}
escreva(total);
",
    );
    let rede = |p: &Json| de(p, "arestas").obter("rede").unwrap().clone();
    let com = |p: &&Json| {
        lista(p, "desenhos")
            .iter()
            .any(|d| d.obter("rede").is_some())
    };
    let antes = ps.iter().find(com).unwrap();
    let na_volta: Vec<&Json> = ps.iter().filter(|p| linha(p) == 5).collect();
    assert_eq!(usos(&rede(na_volta[0])), "B>C=lida");
    assert_eq!(nomes(&rede(na_volta[0])), "u:B v:C");
    assert_eq!(usos(&rede(na_volta[1])), "A>C=lida B>C=passada");
    assert_eq!(lugares(&rede(antes)), lugares(&rede(na_volta[0])));
}

/// As ligações do grafo de `nome` no último passo, em ordem.
fn ligadas(codigo: &str, nome: &str) -> Vec<String> {
    let ps = passos(codigo);
    let d = de(ps.last().unwrap(), nome);
    let mut v = ligacoes(d.obter("rede").expect("o grafo ao lado"));
    v.sort();
    v
}

#[test]
fn lista_de_ligacoes_quadrada_nao_e_lida_como_matriz() {
    // duas de dois números, três com peso
    let duas = "var conexoes = [[0, 1], [1, 2]];\nescreva(conexoes.tamanho());\n";
    assert_eq!(ligadas(duas, "conexoes"), ["0>1", "1>2"]);
    let tres = "var estradas = [[0, 3, 7], [1, 2, 4], [2, 3, 5]];\nescreva(estradas.tamanho());\n";
    assert_eq!(ligadas(tres, "estradas"), ["0>3", "1>2", "2>3"]);
    // a diagonal zerada é de matriz, e o grafo inteiro nunca é lista de pares
    let matriz =
        "var ligacoes = [[0, 1, 0], [0, 0, 1], [0, 0, 0]];\nescreva(ligacoes.tamanho());\n";
    assert_eq!(ligadas(matriz, "ligacoes"), ["0>1", "1>2"]);
    let lacos = "var ligacoes = [[1, 1], [0, 1]];\nescreva(ligacoes.tamanho());\n";
    assert_eq!(ligadas(lacos, "ligacoes"), ["0>0", "0>1", "1>1"]);
}

#[test]
fn vertices_em_objetos_com_vizinhos_ou_com_arestas() {
    let ps = passos(
        "#nivel estruturas
classe Cidade {
    nome: texto;
    vizinhas: Cidade[] = [];
    construtor(nome: texto) { isto.nome = nome; }
}
var recife = novo Cidade(\"Recife\");
var c = novo Cidade(\"Natal\");
recife.vizinhas.adicionar(c);
c.vizinhas.adicionar(recife);
var olinda = novo Cidade(\"Olinda\");
recife.vizinhas.adicionar(olinda);
var n = 0;
para x em recife.vizinhas {
    n += 1;
}
",
    );
    let grafo = |p: &Json| {
        lista(p, "desenhos")
            .iter()
            .find(|d| texto(d, "forma") == "grafo")
            .unwrap()
            .clone()
    };
    let na_volta: Vec<String> = ps
        .iter()
        .filter(|p| linha(p) == 15)
        .map(|p| usos(&grafo(p)))
        .collect();
    let acesas = |s: &str| {
        s.split(' ')
            .filter(|x| x.contains('>') && x.ends_with("lida"))
            .count()
    };
    assert_eq!(na_volta.len(), 2);
    assert_eq!(acesas(&na_volta[0]), 1, "{}", na_volta[0]);
    assert_eq!(acesas(&na_volta[1]), 1, "{}", na_volta[1]);
    assert_ne!(na_volta[0], na_volta[1]);
    // `recife` no vértice Recife não acrescenta nada; `c` no Natal, sim
    let nomes = nomes(&grafo(ps.last().unwrap()));
    assert!(nomes.contains("c:") && !nomes.contains("recife"), "{nomes}");

    let ps = passos(
        "#nivel estruturas
classe Trecho {
    chegada: Parada;
    custo: inteiro;
    construtor(chegada: Parada, custo: inteiro) { isto.chegada = chegada; isto.custo = custo; }
}
classe Parada {
    nome: texto;
    trechos: Trecho[] = [];
    construtor(nome: texto) { isto.nome = nome; }
}
var a = novo Parada(\"Lapa\");
var b = novo Parada(\"Gávea\");
a.trechos.adicionar(novo Trecho(b, 12));
para t em a.trechos {
    escreva(t.custo);
}
",
    );
    let d = grafo(ps.last().unwrap());
    assert_eq!(texto(&d, "porque"), "ligação por `trechos`");
    assert!(pecas(&d).iter().any(|p| texto(p, "texto") == "12"));
    let p = ps.iter().find(|p| linha(p) == 16).unwrap();
    assert_eq!(acesas(&usos(&grafo(p))), 1);
}

#[test]
fn grafo_grande_mostra_o_trecho_em_uso_e_diz_quantos_faltam() {
    let ps = passos(
        "var adj: inteiro[][] = [];
para i de 0 ate 99 { adj.adicionar(i < 99 ? [i + 1] : [0]); }
var x = adj[87][0];
escreva(x);
",
    );
    let d = de(ps.last().unwrap(), "adj");
    assert_eq!(lugares(d).len(), 40);
    assert!(texto(d, "porque").ends_with("40 dos 100 vértices"));
    let p = ps.iter().find(|p| linha(p) == 4).unwrap();
    assert!(lugares(de(p, "adj")).iter().any(|(t, ..)| t == "87"));
}

const HASH: &str = "#nivel estruturas
classe TabelaHash {
    baldes: inteiro[][] = [];
    construtor(n: inteiro) {
        para i de 1 ate n { isto.baldes.adicionar([]); }
    }
    inserir(x: inteiro) {
        var h = x % isto.baldes.tamanho();
        isto.baldes[h].adicionar(x);
    }
    contem(x: inteiro): logico {
        var h = x % isto.baldes.tamanho();
        para y em isto.baldes[h] {
            se y == x { retorna verdadeiro; }
        }
        retorna falso;
    }
}
var t = novo TabelaHash(5);
para x em [12, 8, 7, 17] { t.inserir(x); }
escreva(t.contem(7));
";

#[test]
fn tabela_hash_do_aluno_acende_o_balde_e_a_entrada() {
    let ps = passos(HASH);
    let d = de(ps.last().unwrap(), "t");
    assert_eq!(texto(d, "forma"), "tabela_hash");
    // 12, 7 e 17 no balde 2: a mesma linha do desenho
    let y = |chave: &str| {
        pecas(d)
            .iter()
            .find(|p| texto(p, "chave") == chave)
            .unwrap_or_else(|| panic!("sem {chave}"))
            .obter("y")
            .and_then(Json::numero)
    };
    for e in ["ev12#0", "ev7#0", "ev17#0"] {
        assert_eq!(y(e), y("b2"));
    }
    assert_eq!(y("ev8#0"), y("b3"));
    // a busca pelo 7: o balde calculado e as entradas comparadas
    let na_busca: Vec<String> = ps
        .iter()
        .filter(|p| linha(p) == 14)
        .map(|p| usos(de(p, "t")))
        .collect();
    assert!(
        na_busca[0].contains("b2=lida") && na_busca[0].contains("ev12=lida"),
        "{na_busca:?}"
    );
    assert!(
        na_busca[1].contains("ev12=passada") && na_busca[1].contains("ev7=lida"),
        "{na_busca:?}"
    );
    let p = ps.iter().find(|p| linha(p) == 13).unwrap();
    assert_eq!(nomes(de(p, "t")), "h:b2");
}

#[test]
fn tabela_hash_de_nos_poe_a_variavel_na_entrada() {
    let ps = passos(
        "#nivel estruturas
classe Par {
    chave: texto;
    valor: inteiro;
    prox: Par? = nulo;
    construtor(chave: texto, valor: inteiro) { isto.chave = chave; isto.valor = valor; }
}
classe MapaHash {
    tabela: (Par?)[] = [nulo, nulo, nulo];
    por(chave: texto, valor: inteiro) {
        var pos = chave.tamanho() % 3;
        var no = isto.tabela[pos];
        enquanto no != nulo {
            no = no!.prox;
        }
        var par = novo Par(chave, valor);
        par.prox = isto.tabela[pos];
        isto.tabela[pos] = par;
    }
}
var m = novo MapaHash();
m.por(\"oi\", 1);
m.por(\"eu\", 2);
m.por(\"tu\", 3);
escreva(\"fim\");
",
    );
    let fim = ps.last().unwrap();
    let d = de(fim, "m");
    assert_eq!(texto(d, "forma"), "tabela_hash");
    let entradas: Vec<&str> = pecas(d)
        .iter()
        .filter(|p| texto(p, "chave").starts_with('o') && texto(p, "tipo") == "caixa")
        .map(|p| texto(p, "texto"))
        .collect();
    assert_eq!(entradas, ["\"tu\": 3", "\"eu\": 2", "\"oi\": 1"]);
    // `no` andando pelo balde é um nome na entrada, e não outra lista
    let p = ps.iter().rfind(|p| linha(p) == 14).unwrap();
    assert_eq!(lista(p, "desenhos").len(), 1);
    assert!(nomes(de(p, "m")).contains("no:o"), "{}", nomes(de(p, "m")));
}

#[test]
fn enderecamento_aberto_mostra_a_sondagem_e_a_casa_apagada() {
    let ps = passos(
        "#nivel estruturas
importar { TabelaHashAberta } de estruturas;
var a = novo TabelaHashAberta<texto, inteiro>(9);
a[\"bia\"] = 7;
a[\"davi\"] = 9;
a[\"eva\"] = 8;
a.remover(\"davi\");
escreva(a.contem(\"eva\"));
escreva(\"fim\");
",
    );
    // `davi` e `eva` caem em casas ocupadas; `davi` sai e deixa a lápide
    let p = ps.iter().rfind(|p| linha(p) == 9).unwrap();
    let d = de(p, "a");
    assert_eq!(texto(d, "porque"), "uma entrada por casa");
    let notas: Vec<&str> = pecas(d)
        .iter()
        .filter(|p| texto(p, "chave").ends_with(".nota"))
        .map(|p| texto(p, "texto"))
        .collect();
    assert_eq!(notas, ["apagada, 1ª olhada", "2ª olhada"]);

    // a do aluno, com um vetor de valores e a sondagem no próprio código
    let ps = passos(
        "#nivel estruturas
classe HashLinear {
    slots: (inteiro?)[] = [nulo, nulo, nulo, nulo, nulo];
    guardar(x: inteiro) {
        var i = x % 5;
        enquanto isto.slots[i] != nulo {
            i = (i + 1) % 5;
        }
        isto.slots[i] = x;
    }
}
var h = novo HashLinear();
h.guardar(6);
h.guardar(11);
h.guardar(1);
",
    );
    let p = ps.iter().rfind(|p| linha(p) == 9).unwrap();
    let d = de(p, "h");
    assert_eq!(nomes(d), "i:b3");
    let u = usos(d);
    assert!(
        u.contains("ev6=passada") && u.contains("ev11=passada") && u.contains("b3=lida"),
        "{u}"
    );
}

#[test]
fn uniao_e_busca_acende_o_caminho_ate_a_raiz() {
    let ps = passos(
        "var pai = [0, 0, 1, 2];
funcao raizDe(x: inteiro): inteiro {
    var atual = x;
    enquanto pai[atual] != atual {
        atual = pai[atual];
    }
    retorna atual;
}
escreva(raizDe(3));
",
    );
    let d = de(ps.last().unwrap(), "pai");
    assert_eq!(texto(d, "forma"), "união_busca");
    let p = ps.iter().rfind(|p| linha(p) == 5).unwrap();
    let d = de(p, "pai");
    assert_eq!(nomes(d), "atual:u1");
    let u = usos(d);
    for x in [
        "u1=lida",
        "u1>pai=lida",
        "u2=passada",
        "u3>pai=passada",
        "up3=passada",
    ] {
        assert!(u.contains(x), "{x} em {u}");
    }
    // da biblioteca, com o vetor dos postos à parte
    let ps = passos(
        "#nivel estruturas
importar { UniaoBusca } de estruturas;
var g = novo UniaoBusca(4);
g.unir(0, 1);
escreva(g.encontrar(1));
",
    );
    let fim = ps.iter().find(|p| linha(p) == 5).unwrap();
    assert_eq!(texto(de(fim, "g"), "forma"), "união_busca");
    assert_eq!(texto(de(fim, "g.posto"), "forma"), "vetor");
}

#[test]
fn contagem_de_letras_diz_a_chave_e_a_que_falta() {
    let ps = passos(
        "var cont: dicionario<texto, inteiro> = {};
para l em [\"a\", \"b\", \"a\"] {
    se cont.contem(l) {
        cont[l] += 1;
    } senao {
        cont[l] = 1;
    }
}
escreva(cont);
",
    );
    // a primeira pergunta: `a` ainda não é chave
    let p = ps.iter().find(|p| linha(p) == 6).unwrap();
    let d = de(p, "cont");
    let faltam: Vec<&str> = lista(d, "faltam").iter().filter_map(Json::texto).collect();
    assert_eq!(faltam, ["\"a\""]);
    let a = &lista(d, "apontados")[0];
    assert_eq!((texto(a, "nome"), texto(a, "texto")), ("l", "\"a\""));
    assert_eq!(a.obter("valor").and_then(Json::inteiro), Some(-1));
    // na segunda vez ela existe, e é a casa que muda
    let k = ps.iter().position(|p| linha(p) == 4).unwrap();
    let d = de(&ps[k + 1], "cont");
    assert_eq!(
        d.obter("marcas")
            .unwrap()
            .obter("escritas")
            .unwrap()
            .escrever(),
        "[[0,0]]"
    );
}

#[test]
fn dicionario_de_vetores_acende_a_casa_de_dentro() {
    let ps = passos(
        "var turmas = {\"A\": [\"ana\", \"bia\"], \"B\": [\"caio\"]};
escreva(turmas[\"A\"][1]);
escreva(\"fim\");
",
    );
    let p = ps.iter().find(|p| linha(p) == 3).unwrap();
    let dentro = lista(de(p, "turmas"), "dentro");
    assert_eq!(dentro.len(), 1);
    let marcas = &dentro[0].lista().unwrap()[1];
    assert_eq!(marcas.obter("lidas").unwrap().escrever(), "[[1,1]]");
    // os vetores de dentro já aparecem ali: não vêm de novo no montão
    assert_eq!(lista(p, "cobertas").len(), 3);
}

#[test]
fn chave_que_e_tupla_acende_mesmo_criada_de_novo() {
    let ps = passos(
        "var custo = {(0, 0): 1, (0, 1): 5};
var i = 0;
escreva(custo[(i, 1)]);
escreva(\"fim\");
",
    );
    let p = ps.iter().find(|p| linha(p) == 4).unwrap();
    let marcas = de(p, "custo").obter("marcas").unwrap();
    assert_eq!(marcas.obter("lidas").unwrap().escrever(), "[[1,1]]");
}
