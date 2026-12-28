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

/// Os desenhos de cada passo, do primeiro ao último.
fn em_cada_passo(codigo: &str) -> Vec<Vec<Json>> {
    let ler = |_: &Path| None;
    let p = gandr_cli::compilar_projeto(Path::new("p.gandr"), "p.gandr", codigo, &ler)
        .unwrap_or_else(|(_, d)| panic!("{d:?}"));
    let opcoes = OpcoesViagem {
        semente: Some(7),
        ..OpcoesViagem::default()
    };
    let v = viagem::gravar(Box::new(p), "", &opcoes);
    let passos = (0..v.marcos.len()).filter_map(|k| v.retrato_com_usos(k));
    let desenhos = passos.map(|r| match painel_da_cena_json(&r).0 {
        Json::Lista(ds) => ds,
        _ => Vec::new(),
    });
    desenhos.collect()
}

fn nomes(d: &Json) -> Vec<String> {
    let ns = d.obter("nomes").and_then(Json::lista).unwrap_or(&[]);
    ns.iter()
        .filter_map(Json::texto)
        .map(String::from)
        .collect()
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

/// O que cada nome aponta num vetor, no passo que `quando` escolhe.
fn aponta_no(codigo: &str, vetor: &str, quando: impl Fn(&Json) -> bool) -> Vec<(String, i64)> {
    for ds in em_cada_passo(codigo) {
        let Some(d) = ds.iter().find(|d| nomes(d).iter().any(|n| n == vetor)) else {
            continue;
        };
        if quando(d) {
            let xs = d.obter("apontados").and_then(Json::lista).unwrap_or(&[]);
            let um = |a: &Json| {
                let v = a.obter("valor").and_then(Json::numero).unwrap_or(-1.0);
                (texto(a, "nome").to_string(), v as i64)
            };
            return xs.iter().map(um).collect();
        }
    }
    Vec::new()
}

/// Uma casa de cada vez, com a fileira e a cadeira tiradas da posição que a função devolveu.
const FILEIRAS: &str = "const N = 3;
var xs = [0, 1, 0, 0, 0, 1, 0, 0, 0];
funcao acha(quer: inteiro): inteiro {
    var c = 0;
    para p em 0..tamanho(xs) {
        se xs[p] == 0 { c += 1; } senao { c = 0; }
        se c == quer { retorna p - quer + 1; }
    }
    retorna -1;
}
para cada g em [2, 3] {
    var q = acha(g);
    escreva(q / N, q % N);
    para k em q..q + g { xs[k] = 7; }
}
";

#[test]
fn quantos_se_quer_nao_e_uma_posicao() {
    for ds in em_cada_passo(FILEIRAS) {
        for d in ds.iter().filter(|d| nomes(d).iter().any(|n| n == "xs")) {
            let xs = d.obter("apontados").and_then(Json::lista).unwrap_or(&[]);
            let quais: Vec<&str> = xs.iter().map(|a| texto(a, "nome")).collect();
            assert!(
                !quais.contains(&"quer") && !quais.contains(&"g"),
                "{quais:?}"
            );
        }
    }
}

#[test]
fn posicao_partida_em_linha_e_coluna_dobra_o_vetor() {
    let dobra = |codigo: &str, vetor: &str| {
        let passos = em_cada_passo(codigo);
        let mut ds = passos.iter().flatten();
        ds.find(|d| nomes(d).iter().any(|n| n == vetor) && d.obter("dobra").is_some())
            .and_then(|d| d.obter("dobra").and_then(Json::numero))
    };
    assert_eq!(dobra(FILEIRAS, "xs"), Some(3.0));
    // com duas linhas só, `n / 10` e `n % 10` podem ser os algarismos de um número
    let digitos = "var nomes = [\"a\", \"b\", \"c\", \"d\"];
funcao diz(n: inteiro): texto { retorna nomes[n] + texto(n / 2) + texto(n % 2); }
escreva(diz(3));
";
    assert_eq!(dobra(digitos, "nomes"), None);
}

#[test]
fn meio_que_nasce_a_cada_volta_e_os_limites_apontam_o_vetor() {
    let codigo = "funcao onde(xs: inteiro[], alvo: inteiro): inteiro {
    var ini = 0;
    var fim = tamanho(xs);
    enquanto ini < fim {
        const meio = (ini + fim) / 2;
        se xs[meio] < alvo { ini = meio + 1; } senao { fim = meio; }
    }
    retorna ini;
}
const notas = [2, 4, 4, 7, 9];
escreva(onde(notas, 7));
";
    let tres = |d: &Json| {
        let xs = d.obter("apontados").and_then(Json::lista).unwrap_or(&[]);
        xs.len() == 3
    };
    let mut xs = aponta_no(codigo, "xs", tres);
    xs.sort();
    let espera = [("fim", 5), ("ini", 0), ("meio", 2)];
    assert_eq!(xs, espera.map(|(n, v)| (n.to_string(), v)));
}

#[test]
fn pedaco_do_vetor_marca_as_casas_lidas() {
    let ds = em_cada_passo("var xs = [5, 6, 7, 8, 9];\nvar ys = xs[1:4];\nescreva(ys);\n");
    let lidas = ds.iter().flatten().find_map(|d| {
        let m = d.obter("marcas")?.obter("lidas")?.lista()?;
        (nomes(d).contains(&"xs".to_string()) && !m.is_empty()).then(|| format!("{m:?}"))
    });
    let lidas = lidas.expect("a fatia lê o vetor");
    assert!(lidas.contains('1') && lidas.contains('3'), "{lidas}");
}

#[test]
fn estrutura_em_construcao_aparece_por_pedacos() {
    let codigo = "classe Galho {
    v: inteiro;
    esq: Galho?;
    dir: Galho?;
    construtor(v: inteiro, esq: Galho?, dir: Galho?) { isto.v = v; isto.esq = esq; isto.dir = dir; }
}
var t = novo Galho(8, novo Galho(3, nulo, nulo), novo Galho(9, nulo, nulo));
escreva(t.v);
";
    // antes de a variável existir, os filhos prontos já estão à vista
    let cedo = em_cada_passo(codigo).into_iter().any(|ds| {
        let mut arvores = ds.iter().filter(|d| !pecas(d).is_empty());
        arvores.any(|d| {
            let (_, escritos) = resumo(d);
            tem(&escritos, &["3", "9"]) && !tem(&escritos, &["8"])
        })
    });
    assert!(cedo, "os pedaços só aparecem no fim");
}

#[test]
fn no_mostra_a_chave_e_o_dado_que_decide() {
    let ds = no_fim(
        r#"classe Ficha {
    nome: texto;
    urgencia: inteiro;
    prox: Ficha? = nulo;
    construtor(nome: texto, urgencia: inteiro) { isto.nome = nome; isto.urgencia = urgencia; }
}
var frente: Ficha? = nulo;
funcao chega(nome: texto, urgencia: inteiro) {
    var nova = novo Ficha(nome, urgencia);
    se frente == nulo ou urgencia > frente!.urgencia { nova.prox = frente; frente = nova; retorna; }
    var a = frente!;
    enquanto a.prox != nulo e a.prox!.urgencia >= urgencia { a = a.prox!; }
    nova.prox = a.prox;
    a.prox = nova;
}
chega("gil", 2);
chega("bia", 5);
chega("leo", 3);
"#,
    );
    let (_, escritos) = resumo(ds.iter().find(|d| !pecas(d).is_empty()).expect("a lista"));
    assert!(tem(&escritos, &["gil", "bia", "2", "5"]), "{escritos:?}");
}

/// O desenho que traz este campo, em algum passo do programa.
fn que_tem(codigo: &str, campo: &str) -> Option<Json> {
    let mut todos = em_cada_passo(codigo).into_iter().flatten();
    todos.find(|d| d.obter(campo).is_some())
}

#[test]
fn primeiro_filho_e_proximo_irmao_e_uma_familia() {
    let no = "classe Pasta {
    nome: texto; dentro: Pasta? = nulo; aoLado: Pasta? = nulo;
    construtor(nome: texto) { isto.nome = nome; }
}
var casa = novo Pasta(\"casa\");
var fotos = novo Pasta(\"fotos\");
var notas = novo Pasta(\"notas\");
casa.dentro = fotos;
fotos.aoLado = notas;
";
    let a_mao = format!(
        "{no}funcao mostra(p: Pasta) {{
    escreva(p.nome);
    var f = p.dentro;
    enquanto f != nulo {{ mostra(f!); f = f!.aoLado; }}
}}
mostra(casa);
"
    );
    assert!(que_tem(&a_mao, "irmaos").is_some());
    let na_fila = format!(
        "{no}funcao guarda(mae: Pasta, nova: Pasta) {{
    nova.aoLado = mae.dentro;
    mae.dentro = nova;
}}
guarda(casa, novo Pasta(\"jogos\"));
"
    );
    assert!(que_tem(&na_fila, "irmaos").is_some());
    // dois filhos de verdade, percorridos do mesmo jeito, continuam árvore de dois lados
    let dois = "classe Galho {
    n: inteiro; esq: Galho? = nulo; dir: Galho? = nulo;
    construtor(n: inteiro) { isto.n = n; }
}
var raizDela = novo Galho(5);
raizDela.esq = novo Galho(2);
raizDela.dir = novo Galho(8);
funcao soma(g: Galho?): inteiro {
    se g == nulo { retorna 0; }
    retorna g!.n + soma(g!.esq) + soma(g!.dir);
}
escreva(soma(raizDela));
";
    assert!(que_tem(dois, "irmaos").is_none());
}

#[test]
fn altura_vezes_largura_pede_barras() {
    let codigo = "var predios = [2, 5, 4, 6, 1];
var melhor = 0;
para c em 0..5 {
    var menor = predios[c];
    para f em c..5 {
        se predios[f] < menor { menor = predios[f]; }
        var area = menor * (f - c + 1);
        se area > melhor { melhor = area; }
    }
}
escreva(melhor);
";
    assert!(que_tem(codigo, "barras").is_some());
    // preço vezes quantidade é conta, e não área
    let conta = "var preco = [7, 5, 6];
var levou = [1, 2, 4];
var total = 0;
para k em 0..3 { total += preco[k] * levou[k]; }
escreva(total);
";
    assert!(que_tem(conta, "barras").is_none());
}

#[test]
fn vetor_com_topo_e_uma_pilha() {
    let codigo = "var pratos = vetor(4, 0);
var topo = -1;
para x em [7, 3, 9] { topo += 1; pratos[topo] = x; }
enquanto topo >= 0 { escreva(pratos[topo]); topo -= 1; }
";
    assert!(que_tem(codigo, "topo").is_some());
    let conta = "var notas = vetor(4, 0);
var k = 0;
enquanto k < 4 { notas[k] = k * 2; k += 1; }
escreva(notas);
";
    assert!(que_tem(conta, "topo").is_none());
}

/// O nó que quer dizer "ninguém" (`x != isto.fim`) fica fora da árvore. Numa
/// lista circular, a cabeça também se compara, mas é dela que se sai.
#[test]
fn no_no_lugar_do_nulo_nao_e_um_no_da_arvore() {
    let ds = no_fim(
        r#"classe Pasta {
    rotulo: texto;
    menores: Pasta?;
    maiores: Pasta?;
    acima: Pasta?;
    construtor(rotulo: texto) { isto.rotulo = rotulo; }
}
classe Armario {
    fim: Pasta;
    topo: Pasta;
    construtor() {
        isto.fim = novo Pasta("");
        isto.topo = isto.fim;
    }
    guarda(rotulo: texto) {
        var nova = novo Pasta(rotulo);
        nova.menores = isto.fim;
        nova.maiores = isto.fim;
        var dona = isto.fim;
        var x = isto.topo;
        enquanto x != isto.fim {
            dona = x;
            se rotulo < x.rotulo { x = x.menores!; } senao { x = x.maiores!; }
        }
        nova.acima = dona;
        se dona == isto.fim { isto.topo = nova; }
        senao se rotulo < dona.rotulo { dona.menores = nova; }
        senao { dona.maiores = nova; }
    }
    mostra(x: Pasta) {
        se x == isto.fim { retorna; }
        isto.mostra(x.menores!);
        escreva(x.rotulo);
        isto.mostra(x.maiores!);
    }
}
var a = novo Armario();
para cada r em ["luz", "agua", "renda", "gas", "taxa"] { a.guarda(r); }
a.mostra(a.topo);
"#,
    );
    let (ligas, escritos) = resumo(&com_forma(&ds, "árvore"));
    assert_eq!(ligas, 4, "{escritos:?}");
    assert!(!escritos.iter().any(|t| t == "\"\""), "{escritos:?}");
    let ds = no_fim(
        r#"classe No {
    v: inteiro;
    prox: No?;
    construtor(v: inteiro) { isto.v = v; }
}
var guarda = novo No(0);
guarda.prox = guarda;
funcao poe(v: inteiro) {
    var n = novo No(v);
    n.prox = guarda.prox;
    guarda.prox = n;
}
poe(3); poe(7); poe(9);
var x = guarda.prox!;
enquanto x != guarda { escreva(x.v); x = x.prox!; }
"#,
    );
    let (_, escritos) = resumo(&com_forma(&ds, "lista"));
    assert!(tem(&escritos, &["0", "3", "7", "9"]), "{escritos:?}");
}

#[test]
fn a_cabeca_da_lista_pode_morar_num_dicionario() {
    let ds = no_fim(
        r#"var nome = vetor(7, "");
var seg = vetor(7, -1);
var inicio: dicionario<texto, inteiro> = {"cozinha": -1, "salao": -1};
var usados = 0;

funcao pede(onde: texto, prato: texto) {
    var k = usados;
    usados += 1;
    nome[k] = prato;
    seg[k] = inicio[onde];
    inicio[onde] = k;
}

funcao serve(onde: texto): texto {
    var k = inicio[onde];
    se k == -1 { retorna "ninguem"; }
    inicio[onde] = seg[k];
    seg[k] = -1;
    retorna nome[k];
}

pede("cozinha", "sopa");
pede("salao", "suco");
pede("cozinha", "arroz");
pede("cozinha", "peixe");
pede("salao", "cafe");
escreva(serve("cozinha"));
escreva(serve("salao"));
escreva(serve("salao"));
escreva(serve("salao"));
var k = inicio["cozinha"];
enquanto k != -1 { escreva("falta", nome[k]); k = seg[k]; }
"#,
    );
    let (_, escritos) = resumo(&com_forma(&ds, "lista"));
    assert!(tem(&escritos, &["cozinha", "sopa"]), "{escritos:?}");
}

/// Sem variável para cada um, o nome da lista é o da casa em que o dono mora.
#[test]
fn cada_lista_de_um_vetor_de_donos_tem_nome() {
    let ds = no_fim(
        r#"classe Senha { n: inteiro; prox: Senha? = nulo; construtor(n: inteiro) { isto.n = n; } }
classe Guiche {
    primeira: Senha? = nulo;
    chama(n: inteiro) {
        var s = novo Senha(n);
        s.prox = isto.primeira;
        isto.primeira = s;
    }
}
var guiches = [novo Guiche(), novo Guiche()];
guiches[0].chama(5);
guiches[1].chama(6);
guiches[0].chama(7);
var s = guiches[0].primeira;
enquanto s != nulo { escreva(s!.n); s = s!.prox; }
"#,
    );
    let listas: Vec<_> = ds.iter().filter(|d| texto(d, "forma") == "lista").collect();
    let ns: Vec<_> = listas.iter().flat_map(|d| nomes(d)).collect();
    assert_eq!(ns, ["guiches[0]", "guiches[1]"]);
}

/// A árvore guardada num vetor aparece quando ele tem o que mostrar, e não
/// como uma raiz sozinha com zero.
#[test]
fn arvore_num_vetor_espera_o_primeiro_valor() {
    let passos = em_cada_passo(
        r#"var n = 4;
var soma = vetor(2 * n, 0);
var v = [3, 1, 4, 2];
para i em 0..n { soma[n + i] = v[i]; }
para i de n - 1 ate 1 passo -1 { soma[i] = soma[2 * i] + soma[2 * i + 1]; }
escreva(soma[1]);
"#,
    );
    let arvore = |ds: &Vec<Json>| {
        ds.iter()
            .filter_map(|d| d.obter("rede"))
            .any(|r| texto(r, "forma") == "árvore")
    };
    assert!(!arvore(&passos[2]));
    assert!(arvore(passos.last().unwrap()));
}
