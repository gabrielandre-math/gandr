//! Testes do painel para listas, árvores, pilhas, filas e heap: as peças, as
//! setas, os nomes e os usos de cada passo, com programas escritos como os
//! das aulas, em português, em inglês e com nomes inventados.

use gandr_cli::json::Json;

use crate::projeto::ProjetoWeb;
use crate::viagem_web::{viagem_gravar, viagem_passos};

/// Roda o programa e devolve quantos passos deu.
fn gravar(codigo: &str) -> usize {
    let g = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    assert_eq!(
        g.obter("compilou").and_then(Json::logico),
        Some(true),
        "{}",
        g.escrever()
    );
    g.obter("total").and_then(Json::inteiro).unwrap() as usize
}

/// Só o último passo, para as estruturas grandes.
fn ultimo(codigo: &str) -> Json {
    let total = gravar(codigo);
    let r = viagem_passos(total - 1, 1);
    r.obter("passos").and_then(Json::lista).unwrap()[0].clone()
}

/// Os passos do aluno, sem os de dentro da biblioteca.
fn passos(codigo: &str) -> Vec<Json> {
    let total = gravar(codigo);
    let mut v = Vec::new();
    while v.len() < total {
        let r = viagem_passos(v.len(), 64);
        v.extend(r.obter("passos").and_then(Json::lista).unwrap().to_vec());
    }
    let mut r = Vec::new();
    let mut k = 0;
    loop {
        let proximo = v[k].obter("proximo").and_then(Json::inteiro);
        r.push(v[k].clone());
        match proximo {
            Some(p) if p as usize > k && (p as usize) < v.len() => k = p as usize,
            _ => return r,
        }
    }
}

fn lista<'a>(j: &'a Json, chave: &str) -> &'a [Json] {
    j.obter(chave).and_then(Json::lista).unwrap_or(&[])
}

fn texto<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

fn numero(j: &Json, chave: &str) -> f64 {
    j.obter(chave).and_then(Json::numero).unwrap_or_default()
}

fn pecas(d: &Json) -> &[Json] {
    d.obter("cena").map_or(&[], |c| lista(c, "pecas"))
}

/// O primeiro desenho do passo com a forma pedida.
fn da_forma<'a>(p: &'a Json, forma: &str) -> Option<&'a Json> {
    lista(p, "desenhos")
        .iter()
        .find(|d| texto(d, "forma") == forma)
}

/// O texto do nó (ou da casa) de chave `chave`.
fn no<'a>(d: &'a Json, chave: &str) -> &'a str {
    pecas(d)
        .iter()
        .find(|p| texto(p, "chave") == chave)
        .map_or("?", |p| texto(p, "texto"))
}

/// As ligações do desenho, `3>5` ou, no `anterior`, `3<5`, com o uso depois.
fn ligas(d: &Json) -> Vec<String> {
    let mut v: Vec<String> = pecas(d)
        .iter()
        .filter(|p| texto(p, "tipo") == "linha")
        .filter_map(|p| {
            let c = texto(p, "chave");
            let sinal = if c.contains('>') { '>' } else { '<' };
            let (a, b) = c.split_once(sinal)?;
            let uso = texto(p, "uso");
            Some(format!(
                "{}{sinal}{}{}{uso}",
                no(d, a),
                no(d, b),
                if uso.is_empty() { "" } else { " " }
            ))
        })
        .collect();
    v.sort();
    v
}

/// Os nós de cima para baixo e da esquerda para a direita.
fn em_ordem(d: &Json) -> Vec<String> {
    let mut v: Vec<(i64, i64, String)> = pecas(d)
        .iter()
        .filter(|p| {
            matches!(texto(p, "tipo"), "caixa" | "circulo") && texto(p, "papel") != "ponteiro"
        })
        .map(|p| {
            let (x, y) = if texto(p, "tipo") == "circulo" {
                (numero(p, "cx"), numero(p, "cy"))
            } else {
                (numero(p, "x"), numero(p, "y"))
            };
            (y as i64, x as i64, texto(p, "texto").to_string())
        })
        .collect();
    v.sort();
    v.into_iter().map(|x| x.2).collect()
}

/// `atual=3 cabeca=5`: que nó cada variável aponta.
fn nomes(d: &Json) -> String {
    let mut v: Vec<String> = lista(d, "apontam")
        .iter()
        .filter_map(|x| {
            let x = x.lista()?;
            Some(format!("{}={}", x[0].texto()?, no(d, x[1].texto()?)))
        })
        .collect();
    v.sort();
    v.join(" ")
}

fn usados(d: &Json, uso: &str) -> Vec<String> {
    pecas(d)
        .iter()
        .filter(|p| texto(p, "uso") == uso && texto(p, "tipo") != "linha")
        .map(|p| texto(p, "texto").to_string())
        .collect()
}

/// Um retângulo ocupado por uma peça: esquerda, em cima, direita, embaixo.
type Area = (f64, f64, f64, f64);

fn area(p: &Json) -> Option<Area> {
    match texto(p, "tipo") {
        "caixa" if texto(p, "papel") != "etiqueta" => {
            let (x, y) = (numero(p, "x"), numero(p, "y"));
            Some((x, y, x + numero(p, "largura"), y + numero(p, "altura")))
        }
        "circulo" => {
            let (x, y, r) = (numero(p, "cx"), numero(p, "cy"), numero(p, "r"));
            Some((x - r, y - r, x + r, y + r))
        }
        "texto" => {
            let l = texto(p, "texto").chars().count() as f64 * 7.2;
            let x = match texto(p, "ancora") {
                "middle" => numero(p, "x") - l / 2.0,
                "end" => numero(p, "x") - l,
                _ => numero(p, "x"),
            };
            let y = numero(p, "y");
            Some((x, y - 9.0, x + l, y + 3.0))
        }
        _ => None,
    }
}

/// Nenhuma peça sai do quadro nem encosta em outra, e nenhuma ligação passa
/// por cima de um nome.
fn limpo(d: &Json, onde: &str) {
    let cena = d.obter("cena").unwrap();
    let (largura, altura) = (numero(cena, "largura"), numero(cena, "altura"));
    let areas: Vec<(&str, &str, Area)> = pecas(d)
        .iter()
        .filter_map(|p| Some((texto(p, "chave"), texto(p, "tipo"), area(p)?)))
        .filter(|(c, ..)| *c != "vazio")
        .collect();
    for (i, (c, _, a)) in areas.iter().enumerate() {
        assert!(
            a.0 >= 0.0 && a.1 >= 0.0 && a.2 <= largura + 0.5 && a.3 <= altura + 0.5,
            "{onde}: {c} sai do quadro"
        );
        for (k, _, b) in &areas[i + 1..] {
            let encosta = a.0 < b.2 - 0.5 && b.0 < a.2 - 0.5 && a.1 < b.3 - 0.5 && b.1 < a.3 - 0.5;
            assert!(!encosta, "{onde}: {c} em cima de {k}");
        }
    }
    for l in pecas(d).iter().filter(|p| texto(p, "tipo") == "linha") {
        let pontos: Vec<(f64, f64)> = lista(l, "pontos")
            .iter()
            .filter_map(|p| Some((p.lista()?[0].numero()?, p.lista()?[1].numero()?)))
            .collect();
        for w in pontos.windows(2) {
            for k in 0..=40 {
                let t = f64::from(k) / 40.0;
                let (x, y) = (
                    w[0].0 + (w[1].0 - w[0].0) * t,
                    w[0].1 + (w[1].1 - w[0].1) * t,
                );
                for (c, tipo, a) in &areas {
                    let dele = texto(l, "chave") == format!("{c}.l");
                    assert!(
                        *tipo != "texto" || dele || !(x > a.0 && x < a.2 && y > a.1 && y < a.3),
                        "{onde}: a ligação {} passa por {c}",
                        texto(l, "chave")
                    );
                }
            }
        }
    }
}

/// Os passos do programa, com o desenho de cada um conferido.
fn conferidos(nome: &str, codigo: &str) -> Vec<Json> {
    let ps = passos(codigo);
    for (i, p) in ps.iter().enumerate() {
        for d in lista(p, "desenhos")
            .iter()
            .filter(|d| d.obter("cena").is_some())
        {
            limpo(d, &format!("{nome}, passo {i}"));
        }
    }
    ps
}

const LISTA: &str = "#nivel estruturas
classe No {
    valor: inteiro;
    proximo: No? = nulo;
    construtor(valor: inteiro) { isto.valor = valor; }
}
classe Lista {
    cabeca: No? = nulo;
    naFrente(x: inteiro) {
        var novo_ = novo No(x);
        novo_.proximo = isto.cabeca;
        isto.cabeca = novo_;
    }
    depoisDe(de: inteiro, x: inteiro) {
        var atual = isto.cabeca!;
        enquanto atual.valor != de { atual = atual.proximo!; }
        var novo_ = novo No(x);
        novo_.proximo = atual.proximo;
        atual.proximo = novo_;
    }
    tirar(x: inteiro) {
        var anterior = isto.cabeca!;
        enquanto anterior.proximo!.valor != x { anterior = anterior.proximo!; }
        anterior.proximo = anterior.proximo!.proximo;
    }
    inverter() {
        var anterior: No? = nulo;
        var atual = isto.cabeca;
        enquanto atual != nulo {
            var seguinte = atual!.proximo;
            atual!.proximo = anterior;
            anterior = atual;
            atual = seguinte;
        }
        isto.cabeca = anterior;
    }
}
var l = novo Lista();
l.naFrente(9);
l.naFrente(5);
l.naFrente(3);
l.depoisDe(3, 4);
l.tirar(4);
l.inverter();
escreva(\"fim\");
";

#[test]
fn lista_o_no_novo_aponta_antes_de_entrar() {
    let ps = conferidos("lista", LISTA);
    // `novo_.proximo = atual.proximo`: o 4 ainda está fora e a seta dele é a
    // que acabou de ser escrita
    let p = ps
        .iter()
        .filter_map(|p| da_forma(p, "lista"))
        .find(|d| ligas(d).contains(&"4>5 escrita".to_string()))
        .expect("a seta do nó novo fica amarela");
    assert_eq!(em_ordem(p), ["3", "5", "9", "4"], "o 4 embaixo da lista");
    assert_eq!(nomes(p), "atual=3 cabeca=3 novo_=4");
    assert_eq!(lista(p, "ordem").len(), 3, "o 4 não faz parte da lista");
    let entrou = ps
        .iter()
        .filter_map(|p| da_forma(p, "lista"))
        .find(|d| ligas(d).contains(&"3>4 escrita".to_string()))
        .unwrap();
    assert_eq!(em_ordem(entrou), ["3", "4", "5", "9"]);
    assert_eq!(lista(entrou, "ordem").len(), 4);
}

#[test]
fn lista_invertida_sem_ninguem_sair_do_lugar() {
    let ps = conferidos("lista", LISTA);
    // no meio da inversão a parte pronta aponta para a esquerda
    let meio = ps
        .iter()
        .filter_map(|p| da_forma(p, "lista"))
        .find(|d| ligas(d).contains(&"5>3 escrita".to_string()))
        .expect("a ligação virou");
    assert_eq!(em_ordem(meio), ["3", "5", "9"], "a mesma ordem de antes");
    let seta = pecas(meio)
        .iter()
        .find(|p| texto(p, "uso") == "escrita" && texto(p, "tipo") == "linha")
        .unwrap();
    let xs: Vec<f64> = lista(seta, "pontos")
        .iter()
        .filter_map(|p| p.lista()?[0].numero())
        .collect();
    assert!(xs[0] > xs[xs.len() - 1], "a seta vai para a esquerda");
    let fim = da_forma(ps.last().unwrap(), "lista").unwrap();
    assert_eq!(ligas(fim), ["5>3", "9>5"]);
    assert_eq!(nomes(fim), "cabeca=9");
}

#[test]
fn lista_sem_classe_dona_e_um_desenho_so() {
    // nomes em inglês, a lista numa variável e a inversão recursiva
    let ps = conferidos(
        "node",
        "#nivel estruturas
classe Node { data: texto; next: Node? = nulo; construtor(data: texto) { isto.data = data; } }
funcao push(head: Node?, d: texto): Node { var n = novo Node(d); n.next = head; retorna n; }
funcao inverte(no: Node?): Node? {
    se no == nulo ou no!.next == nulo { retorna no; }
    var resto = inverte(no!.next);
    no!.next!.next = no;
    no!.next = nulo;
    retorna resto;
}
var head: Node? = nulo;
head = push(head, \"a\");
head = push(head, \"b\");
head = push(head, \"c\");
head = inverte(head);
escreva(\"fim\");
",
    );
    let mut ids = Vec::new();
    for p in &ps {
        let ds = lista(p, "desenhos");
        assert!(ds.len() <= 1, "os nós soltos ficam no mesmo desenho");
        ids.extend(ds.iter().map(|d| numero(d, "id") as i64));
    }
    ids.dedup();
    assert_eq!(ids.len(), 1, "o desenho é o mesmo do começo ao fim");
    let fim = da_forma(ps.last().unwrap(), "lista").unwrap();
    assert_eq!(ligas(fim), ["\"a\">\"b\"", "\"b\">\"c\""]);
}

#[test]
fn lista_dupla_mostra_o_anterior_como_esta_guardado() {
    let ps = conferidos(
        "dupla",
        "#nivel estruturas
classe NoD {
    dado: inteiro;
    anterior: NoD? = nulo;
    proximo: NoD? = nulo;
    construtor(dado: inteiro) { isto.dado = dado; }
}
classe ListaDupla { inicio: NoD? = nulo; fim: NoD? = nulo; }
var l = novo ListaDupla();
var a = novo NoD(1);
var b = novo NoD(2);
var c = novo NoD(3);
l.inicio = a;
a.proximo = b;
b.proximo = c;
c.anterior = a;
c.anterior = b;
escreva(\"fim\");
",
    );
    let com = |seta: &str| {
        ps.iter()
            .filter_map(|p| da_forma(p, "lista_dupla"))
            .find(|d| ligas(d).contains(&seta.to_string()))
            .unwrap_or_else(|| panic!("falta a seta {seta}"))
    };
    // o anterior esquecido e o errado aparecem, um como nulo e o outro para
    // onde ele aponta de verdade
    let errado = com("1<3 escrita");
    let nulos = pecas(errado)
        .iter()
        .filter(|p| texto(p, "texto") == "nulo" && texto(p, "chave").contains("ante"))
        .count();
    assert_eq!(nulos, 2, "o anterior do 1 e o do 2 são nulos");
    assert!(!ligas(com("2<3 escrita")).contains(&"1<3".to_string()));
}

#[test]
fn lista_circular_da_a_volta() {
    let ps = conferidos(
        "circular",
        "#nivel estruturas
classe Pessoa { nome: texto; seguinte: Pessoa? = nulo; construtor(nome: texto) { isto.nome = nome; } }
var a = novo Pessoa(\"Ana\");
var b = novo Pessoa(\"Beto\");
var c = novo Pessoa(\"Caio\");
a.seguinte = b;
b.seguinte = c;
c.seguinte = a;
var vez = a;
vez.seguinte = vez.seguinte!.seguinte;
escreva(\"fim\");
",
    );
    let roda = ps
        .iter()
        .filter_map(|p| da_forma(p, "lista"))
        .find(|d| ligas(d).contains(&"\"Caio\">\"Ana\" escrita".to_string()))
        .unwrap();
    assert!(!pecas(roda).iter().any(|p| texto(p, "texto") == "nulo"));
    let fim = da_forma(ps.last().unwrap(), "lista").unwrap();
    assert_eq!(lista(fim, "ordem").len(), 2, "o Beto ficou fora da roda");
}

#[test]
fn pilha_num_vetor_fixo_aponta_a_casa_do_topo() {
    let ps = conferidos(
        "pilha",
        "#nivel estruturas
classe PilhaFixa {
    dados: inteiro[] = [0, 0, 0];
    topo: inteiro = -1;
    empilhar(x: inteiro) { isto.topo += 1; isto.dados[isto.topo] = x; }
    desempilhar(): inteiro { isto.topo -= 1; retorna isto.dados[isto.topo + 1]; }
}
var p = novo PilhaFixa();
p.empilhar(7);
p.empilhar(9);
p.desempilhar();
escreva(\"fim\");
",
    );
    let topos: Vec<String> = ps
        .iter()
        .filter_map(|p| da_forma(p, "pilha"))
        .filter_map(|d| {
            let a = lista(d, "apontam").iter().filter_map(Json::lista);
            a.filter(|x| x[0].texto() == Some("topo"))
                .map(|x| x[1].texto().unwrap().to_string())
                .next()
        })
        .collect();
    let mut andou = topos.clone();
    andou.dedup();
    assert_eq!(andou, ["chao", "c0", "c1", "c0"]);
    let fim = da_forma(ps.last().unwrap(), "pilha").unwrap();
    let nove = pecas(fim)
        .iter()
        .find(|p| texto(p, "chave") == "c1")
        .unwrap();
    assert_eq!(texto(nove, "texto"), "9", "o valor continua guardado");
    assert_eq!(texto(nove, "papel"), "livre", "num lugar que está vago");
}

#[test]
fn estrutura_grande_mostra_a_parte_em_uso_e_conta_o_resto() {
    let ps = conferidos(
        "grandes",
        "#nivel estruturas
importar { Pilha, Fila, Heap } de estruturas;
var p = novo Pilha<inteiro>();
p.itens = [i para cada i em 1..=240];
var f = novo Fila<inteiro>();
f.itens = [i para cada i em 1..=240];
var h = novo Heap<inteiro>();
h.itens = [i para cada i em 1..=150];
p.empilhar(777);
f.enfileirar(888);
h.inserir(1);
escreva(\"fim\");
",
    );
    let fim = ps.last().unwrap();
    let conta = |d: &Json, so: &str| -> (usize, usize) {
        let casas = pecas(d)
            .iter()
            .filter(|p| texto(p, "tipo") == "caixa" && texto(p, "chave").starts_with(so));
        let (mut aparecem, mut faltam) = (0, 0);
        for c in casas {
            match texto(c, "texto").strip_prefix("mais ") {
                Some(n) => faltam += n.parse::<usize>().unwrap(),
                None => aparecem += 1,
            }
        }
        (aparecem, faltam)
    };
    let pilha = da_forma(fim, "pilha").unwrap();
    assert_eq!(em_ordem(pilha)[0], "777", "o topo está à vista");
    assert!(em_ordem(pilha).last().unwrap().starts_with("mais "));
    let (a, f) = conta(pilha, "");
    assert!(a < 20 && a + f == 241, "{a} e mais {f}");
    let fila = da_forma(fim, "fila").unwrap();
    let ordem = em_ordem(fila);
    assert_eq!((&*ordem[0], &**ordem.last().unwrap()), ("1", "888"));
    let (a, f) = conta(fila, "");
    assert!(a < 20 && a + f == 241, "{a} e mais {f}");
    let heap = da_forma(fim, "heap").unwrap();
    let (a, f) = conta(heap, "hv");
    assert!(a < 60 && a + f == 151, "{a} e mais {f}");
}

#[test]
fn lista_e_arvore_grandes_contam_o_que_falta() {
    let fim = &ultimo(
        "#nivel estruturas
classe No { v: inteiro; prox: No? = nulo; construtor(v: inteiro) { isto.v = v; } }
classe Galho { k: inteiro; esq: Galho? = nulo; dir: Galho? = nulo; construtor(k: inteiro) { isto.k = k; } }
funcao montar(a: inteiro, b: inteiro): Galho? {
    se a > b { retorna nulo; }
    var g = novo Galho((a + b) \\ 2);
    g.esq = montar(a, (a + b) \\ 2 - 1);
    g.dir = montar((a + b) \\ 2 + 1, b);
    retorna g;
}
var c: No? = nulo;
para i de 1 ate 300 { var n = novo No(i); n.prox = c; c = n; }
var g = montar(1, 300);
var p = c;
para i de 1 ate 150 { p = p!.prox; }
escreva(\"fim\");
",
    );
    let falta = |d: &Json| -> usize {
        em_ordem(d)
            .iter()
            .filter_map(|t| t.strip_prefix("mais ")?.parse::<usize>().ok())
            .sum()
    };
    let l = da_forma(fim, "lista").unwrap();
    limpo(l, "lista grande");
    let ordem = em_ordem(l);
    let aparecem = ordem.iter().filter(|t| !t.starts_with("mais ")).count();
    assert!(aparecem < 60 && aparecem + falta(l) == 300, "{ordem:?}");
    assert!(
        ordem.contains(&"150".to_string()),
        "o nó de `p` está à vista"
    );
    assert_eq!((&*ordem[0], &**ordem.last().unwrap()), ("300", "1"));
    let a = da_forma(fim, "árvore").unwrap();
    limpo(a, "árvore grande");
    let ordem = em_ordem(a);
    let aparecem = ordem.iter().filter(|t| !t.starts_with("mais ")).count();
    assert!(aparecem < 60 && aparecem + falta(a) == 300, "{ordem:?}");
}

#[test]
fn fila_circular_do_aluno_tem_as_pontas_no_lugar() {
    let ps = conferidos(
        "fila circular",
        "#nivel estruturas
classe FilaCircular {
    itens: inteiro[] = [0, 0, 0];
    inicio: inteiro = 0;
    fim: inteiro = 0;
    tamanho: inteiro = 0;
    entrar(x: inteiro) {
        isto.itens[isto.fim] = x;
        isto.fim = (isto.fim + 1) % 3;
        isto.tamanho += 1;
    }
    sair(): inteiro {
        var x = isto.itens[isto.inicio];
        isto.inicio = (isto.inicio + 1) % 3;
        isto.tamanho -= 1;
        retorna x;
    }
}
var f = novo FilaCircular();
f.entrar(3);
f.entrar(5);
f.sair();
f.entrar(8);
f.entrar(6);
escreva(\"fim\");
",
    );
    let fim = da_forma(ps.last().unwrap(), "fila").unwrap();
    let mut apontam: Vec<(&str, &str)> = lista(fim, "apontam")
        .iter()
        .filter_map(Json::lista)
        .map(|x| (x[0].texto().unwrap(), x[1].texto().unwrap()))
        .collect();
    apontam.sort_unstable();
    assert_eq!(apontam, [("fim", "c1"), ("inicio", "c1")], "deu a volta");
    assert!(pecas(fim).iter().any(|p| texto(p, "chave") == "volta"));
    let vagos = pecas(fim)
        .iter()
        .filter(|p| texto(p, "papel") == "livre")
        .count();
    assert_eq!(vagos, 0, "os três lugares estão ocupados");
}

const HEAP: &str = "#nivel estruturas
classe MinHeap {
    itens: inteiro[] = [];
    inserir(x: inteiro) {
        isto.itens.adicionar(x);
        var i = isto.itens.tamanho() - 1;
        enquanto i > 0 {
            var pai = (i - 1) \\ 2;
            se isto.itens[pai] <= isto.itens[i] { retorna; }
            isto.itens[pai], isto.itens[i] = isto.itens[i], isto.itens[pai];
            i = pai;
        }
    }
}
var h = novo MinHeap();
para x em [9, 4, 7, 2] { h.inserir(x); }
escreva(\"fim\");
";

#[test]
fn heap_compara_e_troca_na_arvore_e_no_vetor() {
    let ps = conferidos("heap", HEAP);
    let compara = ps
        .iter()
        .filter_map(|p| da_forma(p, "heap"))
        .find(|d| usados(d, "lida") == ["9", "2", "9", "2"])
        .expect("a comparação acende os dois nós e as duas casas");
    assert_eq!(nomes(compara), "i=2 pai=9");
    assert!(ligas(compara).contains(&"9>2 lida".to_string()));
    let troca = ps
        .iter()
        .filter_map(|p| da_forma(p, "heap"))
        .find(|d| usados(d, "escrita") == ["2", "9", "2", "9"])
        .expect("a troca aparece nos dois");
    assert!(ligas(troca).contains(&"2>9 escrita".to_string()));
}

const BUSCA: &str = "#nivel estruturas
classe Folha {
    chave: inteiro;
    esq: Folha? = nulo;
    dir: Folha? = nulo;
    construtor(chave: inteiro) { isto.chave = chave; }
}
funcao inserir(no: Folha?, x: inteiro): Folha {
    se no == nulo { retorna novo Folha(x); }
    se x < no!.chave { no!.esq = inserir(no!.esq, x); }
    senao { no!.dir = inserir(no!.dir, x); }
    retorna no!;
}
funcao emOrdem(no: Folha?) {
    se no == nulo { retorna; }
    emOrdem(no!.esq);
    escreva(no!.chave);
    emOrdem(no!.dir);
}
var arv: Folha? = nulo;
para x em [8, 3, 10, 1, 6] { arv = inserir(arv, x); }
emOrdem(arv);
escreva(\"fim\");
";

#[test]
fn arvore_recursiva_marca_o_caminho_das_chamadas() {
    let ps = conferidos("busca", BUSCA);
    // `escreva(no.chave)` no 6: as chamadas do 8 e do 3 esperam
    let visita = ps
        .iter()
        .filter_map(|p| da_forma(p, "árvore"))
        .find(|d| usados(d, "lida") == ["6"] && nomes(d).contains("no=6"))
        .expect("a visita ao 6");
    let l = ligas(visita);
    assert!(l.contains(&"8>3 passada".to_string()), "{l:?}");
    assert!(l.contains(&"3>6 passada".to_string()), "{l:?}");
    assert!(l.contains(&"8>10".to_string()), "{l:?}");
    assert!(usados(visita, "passada").contains(&"1".to_string()));
}

#[test]
fn arvore_nao_muda_de_largura_quando_o_ponteiro_anda() {
    let ps = passos(BUSCA);
    let mut ultimo: Option<(Vec<String>, String)> = None;
    let mut vistos = 0;
    for p in &ps {
        let Some(d) = da_forma(p, "árvore") else {
            continue;
        };
        // a mesma árvore: os mesmos nós com as mesmas ligações
        let mut nos: Vec<String> = ligas(d);
        for l in &mut nos {
            *l = l.split(' ').next().unwrap_or_default().to_string();
        }
        nos.extend(em_ordem(d));
        let lugares: Vec<String> = pecas(d)
            .iter()
            .filter(|p| texto(p, "tipo") == "circulo")
            .map(|p| format!("{},{}", numero(p, "cx"), numero(p, "cy")))
            .collect();
        let lugares = lugares.join(" ");
        if let Some((n, l)) = &ultimo {
            if *n == nos {
                assert_eq!(*l, lugares, "os nós saíram do lugar sem motivo");
                vistos += 1;
            }
        }
        ultimo = Some((nos, lugares));
    }
    assert!(vistos > 40);
}

#[test]
fn rotacao_mostra_o_no_que_dois_apontam() {
    let ps = conferidos(
        "rotação",
        "#nivel estruturas
classe NoAvl {
    chave: inteiro;
    altura: inteiro = 1;
    esquerda: NoAvl? = nulo;
    direita: NoAvl? = nulo;
    construtor(chave: inteiro) { isto.chave = chave; }
}
classe Arvore {
    raiz: NoAvl? = nulo;
    girar(x: NoAvl): NoAvl {
        var y = x.direita!;
        x.direita = y.esquerda;
        y.esquerda = x;
        x.altura = 1;
        retorna y;
    }
}
var a = novo Arvore();
var n1 = novo NoAvl(10);
n1.direita = novo NoAvl(20);
n1.direita!.direita = novo NoAvl(30);
a.raiz = n1;
a.raiz = a.girar(n1);
escreva(\"fim\");
",
    );
    // `y.esquerda = x` com a raiz ainda no 10: o desenho começa no 20
    let gira = ps
        .iter()
        .filter_map(|p| da_forma(p, "árvore"))
        .find(|d| ligas(d).contains(&"20>10 escrita".to_string()))
        .unwrap();
    assert_eq!(em_ordem(gira), ["20", "10", "30"]);
    assert!(nomes(gira).contains("raiz=10"));
    // a altura fica ao lado de cada nó
    let alturas = pecas(gira)
        .iter()
        .filter(|p| texto(p, "chave").ends_with(".r"))
        .count();
    assert_eq!(alturas, 3);
    assert!(texto(gira, "porque").contains("altura"));
}

#[test]
fn arvore_b_tem_uma_casa_por_chave() {
    let ps = conferidos(
        "árvore B",
        "#nivel estruturas
classe Pagina { chaves: inteiro[] = []; filhos: Pagina[] = []; }
funcao acha(p: Pagina, x: inteiro): logico {
    var i = 0;
    enquanto i < p.chaves.tamanho() e p.chaves[i] < x { i += 1; }
    se i < p.chaves.tamanho() e p.chaves[i] == x { retorna verdadeiro; }
    se p.filhos.vazio() { retorna falso; }
    retorna acha(p.filhos[i], x);
}
var a = novo Pagina(); a.chaves = [10, 20];
var b = novo Pagina(); b.chaves = [2, 5];
var c = novo Pagina(); c.chaves = [12];
var d = novo Pagina(); d.chaves = [25];
a.filhos = [b, c, d];
escreva(acha(a, 12));
",
    );
    let fim = da_forma(ps.last().unwrap(), "árvore").unwrap();
    assert_eq!(em_ordem(fim), ["10", "20", "2", "5", "12", "25"]);
    let le = ps
        .iter()
        .filter_map(|p| da_forma(p, "árvore"))
        .find(|d| usados(d, "lida") == ["20"])
        .expect("só a chave comparada acende");
    assert!(nomes(le).contains("i=20"));
}

#[test]
fn trie_e_arvore_de_muitos_filhos() {
    let ps = conferidos(
        "trie",
        "#nivel estruturas
classe NoLetra {
    letra: texto;
    filhos: dicionario<texto, NoLetra> = {};
    fim: logico = falso;
    construtor(letra: texto) { isto.letra = letra; }
}
classe Trie {
    raiz: NoLetra = novo NoLetra(\"\");
    inserir(palavra: texto) {
        var atual = isto.raiz;
        para c em palavra {
            var l = texto(c);
            se nao atual.filhos.contem(l) { atual.filhos[l] = novo NoLetra(l); }
            atual = atual.filhos[l];
        }
        atual.fim = verdadeiro;
    }
}
var t = novo Trie();
t.inserir(\"sol\");
t.inserir(\"som\");
t.inserir(\"lua\");
escreva(\"fim\");
",
    );
    let fim = da_forma(ps.last().unwrap(), "árvore").unwrap();
    assert_eq!(em_ordem(fim), ["", "s", "l", "o", "u", "l", "m", "a"]);
    let fins = pecas(fim)
        .iter()
        .filter(|p| texto(p, "tipo") == "texto" && texto(p, "texto") == "fim")
        .count();
    assert_eq!(fins, 3, "uma marca em cada última letra");
}

#[test]
fn rubro_negra_guarda_a_cor_do_no() {
    let ps = conferidos(
        "rubro-negra",
        "#nivel estruturas
importar { ArvoreRubroNegra } de estruturas;
var a = novo ArvoreRubroNegra<inteiro>();
para x em [10, 20, 30, 15] { a.inserir(x); }
escreva(\"fim\");
",
    );
    let fim = da_forma(ps.last().unwrap(), "árvore").unwrap();
    let cor = |t: &str| {
        let p = pecas(fim).iter().find(|p| texto(p, "texto") == t).unwrap();
        texto(p, "cor").to_string()
    };
    assert_eq!(
        [cor("20"), cor("10"), cor("30"), cor("15")],
        ["preto", "preto", "preto", "vermelho"]
    );
}

#[test]
fn biblioteca_inteira_aparece_sem_marcar_nada() {
    let ps = conferidos(
        "biblioteca",
        "#nivel estruturas
importar {
    Pilha, Fila, Deque, FilaCircular, ListaLigada, ListaDuplamenteLigada, ListaCircular,
    Heap, FilaDePrioridade, ArvoreBinaria, ArvoreBinariaDeBusca, ArvoreAVL, ArvoreB, Trie
} de estruturas;
var p = novo Pilha<inteiro>(); p.empilhar(1); p.empilhar(2);
var f = novo Fila<inteiro>(); f.enfileirar(1); f.enfileirar(2);
var d = novo Deque<inteiro>(); d.inserirNoInicio(1); d.inserirNoFim(2);
var c = novo FilaCircular<inteiro>(3); c.enfileirar(1); c.enfileirar(2); c.desenfileirar();
var l = novo ListaLigada<inteiro>(); l.adicionar(1); l.adicionar(2); l.inserirEm(1, 5); l.inverter();
var u = novo ListaDuplamenteLigada<inteiro>(); u.adicionar(1); u.adicionar(2); u.remover(1);
var r = novo ListaCircular<inteiro>(); r.adicionar(1); r.adicionar(2); r.girar();
var h = novo Heap<inteiro>(); h.inserir(5); h.inserir(1); h.removerTopo();
var q = novo FilaDePrioridade<texto>(); q.enfileirar(\"a\", 2.0); q.enfileirar(\"b\", 1.0);
var b = novo ArvoreBinaria<inteiro>(); b.inserir(1); b.inserir(2);
var s = novo ArvoreBinariaDeBusca<inteiro>(); s.inserir(2); s.inserir(1); s.contem(1);
var v = novo ArvoreAVL<inteiro>(); v.inserir(1); v.inserir(2); v.inserir(3);
var x = novo ArvoreB<inteiro>(3); x.inserir(1); x.inserir(2); x.inserir(3);
var t = novo Trie(); t.inserir(\"oi\");
escreva(\"fim\");
",
    );
    let fim = ps.last().unwrap();
    let formas: Vec<String> = lista(fim, "desenhos")
        .iter()
        .map(|d| {
            format!(
                "{}:{}:{}",
                lista(d, "nomes")[0].texto().unwrap(),
                texto(d, "forma"),
                em_ordem(d).join(",")
            )
        })
        .collect();
    let esperadas = [
        "p:pilha:2,1",
        "f:fila:1,2",
        "d:deque:1,2",
        "c:fila_circular:volta ao 0,,2,",
        "l:lista:2,5,1",
        "u:lista_dupla:2",
        "r:lista:2,1",
        "h:heap:5,5",
        "b:árvore:1,2",
        "s:árvore:2,1",
        "v:árvore:2,1,3",
        "x:árvore:2,1,3",
        "t:árvore:,o,i",
    ];
    for e in esperadas {
        assert!(formas.iter().any(|f| f == e), "falta {e} em {formas:#?}");
    }
    assert!(formas.iter().any(|f| f.starts_with("q:heap:")));
}
