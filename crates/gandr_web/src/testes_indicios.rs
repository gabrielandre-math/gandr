//! O que o modo de assistir desenha a partir do que o código faz com cada
//! estrutura: grafo ao lado da matriz, árvore ao lado do vetor, floresta,
//! lista de saltos, baldes. E o que não pode virar nada disso.

use gandr_cli::json::Json;

use crate::projeto::ProjetoWeb;
use crate::{viagem_cenas, viagem_gravar};

fn lista(j: &Json, campo: &str) -> Vec<Json> {
    let l = j.obter(campo).and_then(Json::lista);
    l.map(|l| l.to_vec()).unwrap_or_default()
}
fn texto(j: &Json, campo: &str) -> String {
    let t = j.obter(campo).and_then(Json::texto);
    t.unwrap_or("").to_string()
}

struct Desenho {
    nome: String,
    forma: String,
    titulo: String,
    /// A forma do que vai ao lado (`grafo`, `árvore`).
    ao_lado: String,
    /// Chave e texto de cada peça, do desenho e do que vai ao lado dele.
    pecas: Vec<(String, String)>,
    pintura: Option<Json>,
}

impl Desenho {
    fn textos(&self) -> Vec<&str> {
        let t = self.pecas.iter().map(|(_, t)| t.as_str());
        t.filter(|t| !t.is_empty()).collect()
    }
    fn tem(&self, chave: &str) -> bool {
        self.pecas.iter().any(|(c, _)| c == chave)
    }
    /// As ligações, com o texto dos nós no lugar das chaves.
    fn ligacoes(&self) -> Vec<String> {
        let nome = |c: &str| {
            let achado = self.pecas.iter().find(|(k, t)| k == c && !t.is_empty());
            achado.map(|(_, t)| t.clone())
        };
        let pares = self.pecas.iter().filter_map(|(c, _)| c.split_once('>'));
        pares
            .filter_map(|(a, b)| Some(format!("{}>{}", nome(a)?, nome(b)?)))
            .collect()
    }
}

fn desenho(d: &Json) -> Desenho {
    let rede = d.obter("rede").filter(|r| r.obter("cena").is_some());
    let da_cena = |x: &Json| {
        let cena = x.obter("cena");
        cena.map(|c| lista(c, "pecas")).unwrap_or_default()
    };
    let mut pecas = da_cena(d);
    pecas.extend(rede.map(da_cena).unwrap_or_default());
    let nomes = lista(d, "nomes");
    Desenho {
        nome: nomes
            .first()
            .and_then(Json::texto)
            .unwrap_or("")
            .to_string(),
        forma: texto(d, "forma"),
        titulo: texto(d, "titulo"),
        ao_lado: rede.map(|r| texto(r, "forma")).unwrap_or_default(),
        pecas: pecas
            .iter()
            .map(|q| (texto(q, "chave"), texto(q, "texto")))
            .collect(),
        pintura: rede.unwrap_or(d).obter("pintura").cloned(),
    }
}

/// Os desenhos de cada passo do programa.
fn passos(codigo: &str) -> Vec<Vec<Desenho>> {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let total = r.obter("total").and_then(Json::numero).unwrap_or(0.0) as usize;
    assert!(total > 0, "não rodou: {}", r.escrever());
    let j = viagem_cenas(0, total);
    lista(&j, "passos")
        .iter()
        .map(|p| lista(p, "desenhos").iter().map(desenho).collect())
        .collect()
}

/// O desenho de `nome` no último passo que o mostra.
fn no_fim(codigo: &str, nome: &str) -> Desenho {
    let mut todos = passos(codigo).into_iter().rev().flatten();
    let achado = todos.find(|d| d.nome == nome || d.titulo == nome);
    achado.unwrap_or_else(|| panic!("ninguém desenha {nome}"))
}

#[test]
fn matriz_que_decide_por_onde_ir_ganha_o_grafo() {
    let d = no_fim(
        "var tempo = [[0, 3, -1], [3, 0, 2], [-1, 2, 0]];
var passei = [falso, falso, falso];
var onde = 0;
passei[onde] = verdadeiro;
para lugar em 0..3 {
    se tempo[onde][lugar] > 0 e nao passei[lugar] {
        onde = lugar;
        passei[onde] = verdadeiro;
    }
}
escreva(onde);
",
        "tempo",
    );
    assert_eq!((&*d.forma, &*d.ao_lado), ("matriz", "grafo"));
    let ls = d.ligacoes();
    // o -1 é a falta de caminho, e não um peso
    assert_eq!(ls.len(), 2, "{ls:?}");
    let p = d.pintura.expect("tem pintura").escrever();
    assert!(p.contains("vistos"), "{p}");
}

#[test]
fn lista_de_indices_e_de_ligacoes_ganham_o_grafo() {
    let d = no_fim(
        "var perto = [[1, 2], [0], [0]];
var fila = [0];
var ja = conjunto([0]);
enquanto tamanho(fila) > 0 {
    var a = fila.removerPrimeiro();
    para cada b em perto[a] {
        se nao ja.contem(b) { ja.adicionar(b); fila.adicionar(b); }
    }
}
escreva(ja);
",
        "perto",
    );
    assert_eq!(d.ao_lado, "grafo");
    let d = no_fim(
        "classe Estrada {
    sai: inteiro;
    chega: inteiro;
    km: inteiro;
    construtor(sai: inteiro, chega: inteiro, km: inteiro) {
        isto.sai = sai;
        isto.chega = chega;
        isto.km = km;
    }
}
var mapa = [novo Estrada(0, 1, 4), novo Estrada(1, 2, 3)];
var longe = [0, 99, 99];
para cada e_ em mapa {
    se longe[e_.sai] + e_.km < longe[e_.chega] {
        longe[e_.chega] = longe[e_.sai] + e_.km;
    }
}
escreva(longe);
",
        "mapa",
    );
    assert_eq!(d.ao_lado, "grafo");
    assert_eq!(d.ligacoes(), ["0>1", "1>2"]);
}

#[test]
fn tabela_que_nao_e_vizinhanca_continua_tabela() {
    for (nome, codigo) in [
        (
            "notas",
            "var notas = [[7, 8], [5, 9]];
var soma = 0;
para i em 0..2 { para j em 0..2 { se notas[i][j] > 6 { soma += notas[i][j]; } } }
escreva(soma);
",
        ),
        (
            "cabe",
            "var peso = [1, 2, 3];
var cabe = [[0, 0, 0, 0, 0], [0, 0, 0, 0, 0], [0, 0, 0, 0, 0], [0, 0, 0, 0, 0]];
para i de 1 ate 3 {
    para c de 1 ate 4 {
        cabe[i][c] = cabe[i - 1][c];
        se peso[i - 1] <= c { cabe[i][c] = maximo(cabe[i][c], cabe[i - 1][c - peso[i - 1]] + 1); }
    }
}
escreva(cabe[3][4]);
",
        ),
        (
            "virada",
            "var foto = [[1, 0], [1, 1]];
var virada = [[0, 0], [0, 0]];
para i em 0..2 { para j em 0..2 { virada[j][i] = foto[i][j]; } }
escreva(virada);
",
        ),
        (
            "dist",
            "var dist = [[0, 4, 99], [4, 0, 1], [99, 1, 0]];
para k em 0..3 { para i em 0..3 { para j em 0..3 {
    se dist[i][k] + dist[k][j] < dist[i][j] { dist[i][j] = dist[i][k] + dist[k][j]; }
} } }
escreva(dist);
",
        ),
        (
            "faixas",
            "var faixas = [(0, 3)];
var v = [4, 2, 9, 1];
enquanto tamanho(faixas) > 0 {
    var (a, b) = faixas.removerUltimo();
    se a < b { var t = v[a]; v[a] = v[b]; v[b] = t; faixas.adicionar((a + 1, b - 1)); }
}
escreva(v);
",
        ),
    ] {
        for d in passos(codigo).iter().flatten().filter(|d| d.nome == nome) {
            assert_eq!(d.ao_lado, "", "{nome} não é um grafo");
        }
    }
}

#[test]
fn vetor_lido_em_dobro_ganha_a_arvore() {
    for (raiz, filhos) in [("0", "2 * i + 1"), ("1", "2 * i")] {
        let d = no_fim(
            &format!(
                "var senhas = [9, 7, 8, 3, 5];
var i = {raiz};
enquanto {filhos} < tamanho(senhas) {{
    var filho = {filhos};
    se filho + 1 < tamanho(senhas) e senhas[filho + 1] > senhas[filho] {{ filho += 1; }}
    se senhas[i] >= senhas[filho] {{ sustar; }}
    var t = senhas[i];
    senhas[i] = senhas[filho];
    senhas[filho] = t;
    i = filho;
}}
escreva(senhas);
"
            ),
            "senhas",
        );
        assert_eq!(d.ao_lado, "árvore", "raiz em {raiz}");
    }
}

#[test]
fn so_vira_floresta_o_vetor_em_que_o_programa_sobe() {
    let d = no_fim(
        "var lider = [0, 1, 2, 3];
funcao cabeca(x: inteiro): inteiro {
    enquanto lider[x] != x { x = lider[x]; }
    retorna x;
}
lider[cabeca(1)] = cabeca(0);
escreva(cabeca(1));
",
        "lider",
    );
    assert_eq!(d.forma, "união_busca");
    // de onde a busca veio é um vetor comum, tenha o nome que tiver
    let d = no_fim(
        "var perto = [[1, 2], [0], [0]];
var pai = [-1, -1, -1];
var fila = [0];
enquanto tamanho(fila) > 0 {
    var a = fila.removerPrimeiro();
    para cada b em perto[a] {
        se pai[b] < 0 e b != 0 { pai[b] = a; fila.adicionar(b); }
    }
}
escreva(pai);
",
        "pai",
    );
    assert_eq!(d.forma, "vetor");
}

const TREM: &str = "classe Vagao {
    carga: texto;
    lado1: Vagao? = nulo;
    lado2: Vagao? = nulo;
    construtor(carga: texto) { isto.carga = carga; }
}
classe Trem {
    primeiro: Vagao? = nulo;
    ultimo: Vagao? = nulo;
    atras(carga: texto) {
        var v = novo Vagao(carga);
        se isto.ultimo == nulo { isto.primeiro = v; isto.ultimo = v; }
        senao { v.lado1 = isto.ultimo; isto.ultimo!.lado2 = v; isto.ultimo = v; }
    }
    solta() {
        isto.primeiro = isto.primeiro!.lado2;
        se isto.primeiro == nulo { isto.ultimo = nulo; } senao { isto.primeiro!.lado1 = nulo; }
    }
}
var t = novo Trem();
t.atras(\"sal\");
t.atras(\"cal\");
t.atras(\"mel\");
";

#[test]
fn a_lista_de_duas_pontas_comeca_no_primeiro_campo() {
    let d = no_fim(&format!("{TREM}escreva(\"fim\");\n"), "t");
    assert_eq!(d.forma, "lista_dupla");
    let textos = d.textos();
    let onde = |t: &str| textos.iter().position(|x| x.contains(t)).unwrap();
    assert!(
        onde("sal") < onde("cal") && onde("cal") < onde("mel"),
        "{textos:?}"
    );
    // vazia, antes e depois, ela continua uma lista
    let codigo = format!("{TREM}t.solta();\nt.solta();\nt.solta();\nescreva(\"fim\");\n");
    for d in passos(&codigo).iter().flatten().filter(|d| d.nome == "t") {
        assert_eq!(d.forma, "lista_dupla");
    }
}

#[test]
fn lista_de_saltos_tem_um_andar_por_casa() {
    let d = no_fim(
        "classe Ponto {
    km: inteiro;
    vai: (Ponto?)[];
    construtor(km: inteiro, alto: inteiro) { isto.km = km; isto.vai = vetor(alto, nulo); }
}
var inicio = novo Ponto(0, 2);
funcao por(km: inteiro, alto: inteiro) {
    var novoPonto = novo Ponto(km, alto);
    var p = inicio;
    para a de 1 ate 0 passo -1 {
        enquanto p.vai[a] != nulo e p.vai[a]!.km < km { p = p.vai[a]!; }
        se a < alto { novoPonto.vai[a] = p.vai[a]; p.vai[a] = novoPonto; }
    }
}
por(30, 2);
por(10, 1);
por(20, 1);
escreva(\"fim\");
",
        "Ponto",
    );
    assert_eq!(d.forma, "lista");
    let nos: Vec<&(String, String)> = d
        .pecas
        .iter()
        .filter(|(c, _)| c.starts_with('o') && c[1..].chars().all(|l| l.is_ascii_digit()))
        .collect();
    let valores: Vec<&str> = nos.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(valores, ["0", "10", "20", "30"]);
    // o andar de cima pula do começo para o 30
    assert!(d.tem(&format!("{}>{}.1", nos[0].0, nos[3].0)));
}

#[test]
fn vetor_de_correntes_vira_baldes() {
    let codigo = "classe Ficha {
    nome: texto;
    fone: inteiro;
    outra: Ficha?;
    construtor(nome: texto, fone: inteiro, outra: Ficha?) {
        isto.nome = nome;
        isto.fone = fone;
        isto.outra = outra;
    }
}
var gavetas: (Ficha?)[] = vetor(3, nulo);
funcao guardar(nome: texto, fone: inteiro) {
    var g = fone % 3;
    gavetas[g] = novo Ficha(nome, fone, gavetas[g]);
}
guardar(\"Ana\", 4);
guardar(\"Bia\", 7);
guardar(\"Caio\", 5);
escreva(\"fim\");
";
    // desde o vetor de nulos, e as fichas não se repetem em outro desenho
    for ds in passos(codigo) {
        if let Some(d) = ds.iter().find(|d| d.nome == "gavetas") {
            assert_eq!(d.forma, "tabela_hash");
        }
        assert!(ds.iter().all(|d| d.titulo != "Ficha"));
    }
    let d = no_fim(codigo, "gavetas");
    let textos = d.textos().join(" ");
    assert!(
        textos.find("Bia").unwrap() < textos.find("Ana").unwrap(),
        "{textos}"
    );
}

#[test]
fn o_no_diz_quem_e_e_o_que_muda_nele() {
    let d = no_fim(
        "classe Sala {
    andar: inteiro;
    aberta: logico = falso;
    passos: inteiro = -1;
    portas: Sala[] = [];
    construtor(andar: inteiro) { isto.andar = andar; }
}
var a = novo Sala(10);
var b = novo Sala(20);
a.portas.adicionar(b);
b.portas.adicionar(a);
a.passos = 0;
a.aberta = verdadeiro;
para cada s em a.portas { s.passos = a.passos + 1; s.aberta = verdadeiro; }
escreva(b.passos);
",
        "Sala",
    );
    let textos = d.textos();
    for t in ["10", "20", "passos 0", "passos 1"] {
        assert!(textos.contains(&t), "falta {t} em {textos:?}");
    }
    assert!(!textos.contains(&"verdadeiro"));
}

#[test]
fn a_trie_mostra_as_letras_e_o_fim_da_palavra() {
    let d = no_fim(
        "classe Tecla {
    dali: dicionario<caractere, Tecla> = {};
    acaba: logico = falso;
}
var raizTecla = novo Tecla();
para cada palavra em [\"sol\", \"so\"] {
    var onde = raizTecla;
    para cada c em palavra {
        se nao onde.dali.contem(c) { onde.dali[c] = novo Tecla(); }
        onde = onde.dali[c];
    }
    onde.acaba = verdadeiro;
}
escreva(\"fim\");
",
        "Tecla",
    );
    let textos = d.textos();
    for t in ["s", "o", "l"] {
        assert!(textos.contains(&t), "falta {t} em {textos:?}");
    }
    assert_eq!(textos.iter().filter(|t| **t == "acaba").count(), 2);
    assert!(!textos.contains(&"falso"));
}

#[test]
fn o_filho_sem_ligacoes_e_um_no_da_mesma_arvore() {
    let codigo = "classe abstrata Parte { }
classe Peso herda Parte {
    kg: inteiro;
    construtor(kg: inteiro) { isto.kg = kg; }
}
classe Junta herda Parte {
    nome: texto;
    um: Parte;
    dois: Parte;
    construtor(nome: texto, um: Parte, dois: Parte) {
        isto.nome = nome;
        isto.um = um;
        isto.dois = dois;
    }
}
var solto = novo Peso(5);
var tudo = novo Junta(\"caixa\", solto, novo Peso(8));
escreva(\"fim\");
";
    let d = no_fim(codigo, "Parte");
    assert_eq!(d.forma, "árvore");
    assert_eq!(d.ligacoes(), ["caixa>5", "caixa>8"]);
}
