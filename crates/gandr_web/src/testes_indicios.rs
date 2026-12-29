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

/// Os textos e papéis das peças do que vai ao lado de `nome`, no último passo.
fn escrito(codigo: &str, nome: &str) -> String {
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let total = r.obter("total").and_then(Json::numero).unwrap_or(0.0) as usize;
    let j = viagem_cenas(0, total);
    let ps = lista(&j, "passos");
    let mut ds = ps.iter().rev().flat_map(|p| lista(p, "desenhos"));
    let dele = |d: &Json| lista(d, "nomes").iter().any(|n| n.texto() == Some(nome));
    ds.find(dele).map(|d| d.escrever()).unwrap_or_default()
}

#[test]
fn casas_que_dizem_a_proxima_viram_caminho() {
    let volta = "var passa = [2, 0, 1, -1];
var quem = 0;
para k em 0..3 { quem = passa[quem]; }
escreva(quem);
";
    let d = no_fim(volta, "passa");
    assert_eq!(d.ao_lado, "grafo");
    assert_eq!(d.ligacoes(), ["0>2", "1>0", "2>1"]);
    let d = no_fim(
        "var avisa = {\"Bia\": \"Leo\", \"Leo\": \"Nara\", \"Nara\": \"\"};
var x = \"Bia\";
enquanto x != \"\" { escreva(x); x = avisa[x]; }
",
        "avisa",
    );
    // o texto vazio é o fim, e não alguém
    assert_eq!(d.ligacoes(), ["Bia>Leo", "Leo>Nara"]);
    // a posição guardada noutro vetor não é um caminho dele
    let d = no_fim(
        "var lugar = [2, 0, 1];
var soma = 0;
para i em 0..3 { soma += lugar[i]; }
escreva(soma);
",
        "lugar",
    );
    assert_eq!(d.ao_lado, "");
}

#[test]
fn quem_sai_de_uma_casa_para_outra_da_lista_dela_anda_num_grafo() {
    let d = no_fim(
        "var saidas = [[1, 2], [2], [0, 1]];
var aqui = 0;
para k em 0..4 { aqui = saidas[aqui][k % tamanho(saidas[aqui])]; }
escreva(aqui);
",
        "saidas",
    );
    assert_eq!(d.ao_lado, "grafo");
    // com a chave escrita na ligação, quando a lista é um dicionário
    let d = no_fim(
        "var vai = [{\"a\": 1}, {\"a\": 1, \"b\": 2}, {\"b\": 0}];
var estado = 0;
para cada c em [\"a\", \"b\", \"b\"] { estado = vai[estado][c]; }
escreva(estado);
",
        "vai",
    );
    assert_eq!(d.ao_lado, "grafo");
    assert!(d.textos().contains(&"b"), "{:?}", d.textos());
}

#[test]
fn quem_fica_com_quem_tem_dois_lados() {
    let d = no_fim(
        "var gente = [\"Ivo\", \"Lu\"];
var podem = [[0, 1], [0, 2]];
var chave = [-1, -1, -1];
para pessoa em 0..2 {
    para cada sala em podem[pessoa] {
        se chave[sala] == -1 { chave[sala] = pessoa; sustar; }
    }
}
escreva(gente[chave[0]], chave);
",
        "podem",
    );
    assert_eq!(d.ao_lado, "grafo");
    assert_eq!(d.ligacoes(), ["Ivo>0", "Ivo>1", "Lu>0", "Lu>2"]);
    let p = d.pintura.expect("tem pintura");
    assert_eq!(lista(&p, "escolhidas").len(), 2, "{}", p.escrever());
}

#[test]
fn heap_de_tres_filhos_e_quem_ja_saiu_dele() {
    let descer = |filhos: &str| {
        format!(
            "funcao afunda(v: inteiro[], i: inteiro, fim: inteiro) {{
    var maior = i;
    {filhos}
    se maior != i {{ v[i], v[maior] = v[maior], v[i]; afunda(v, maior, fim); }}
}}
var tempos = [9, 8, 7, 1, 2];
v();
funcao v() {{
    para f de 4 ate 3 passo -1 {{
        tempos[0], tempos[f] = tempos[f], tempos[0];
        afunda(tempos, 0, f);
    }}
}}
escreva(tempos);
"
        )
    };
    let dois = descer(
        "var c = 2 * i + 1;
    var d = 2 * i + 2;
    se c < fim e v[c] > v[maior] { maior = c; }
    se d < fim e v[d] > v[maior] { maior = d; }",
    );
    let tres = descer(
        "para f de 3 * i + 1 ate 3 * i + 3 {
        se f < fim e v[f] > v[maior] { maior = f; }
    }",
    );
    for (codigo, ligacoes) in [(&dois, 4), (&tres, 4)] {
        assert_eq!(no_fim(codigo, "tempos").ao_lado, "árvore");
        assert_eq!(no_fim(codigo, "tempos").ligacoes().len(), ligacoes);
        // a volta de `f = 3` acabou: as casas 3 e 4 já não são do heap
        let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
        let total = r.obter("total").and_then(Json::numero).unwrap_or(0.0) as usize;
        let todos = viagem_cenas(0, total).escrever();
        assert!(todos.contains("\"fim\":3"), "o fim chega à cena");
        assert!(todos.contains("\"papel\":\"livre\""));
    }
}

#[test]
fn campo_da_classe_aparece_com_as_variaveis() {
    let codigo = "classe Fila {
    estatico criadas = 0;
    estatico constante MAXIMO = 9;
    nome: texto;
    construtor(nome: texto) { isto.nome = nome; Fila.criadas += 1; }
}
var a = novo Fila(\"pao\");
var b = novo Fila(\"queijo\");
escreva(Fila.criadas);
";
    let r = viagem_gravar(&ProjetoWeb::de_um(codigo), "", 0);
    let total = r.obter("total").and_then(Json::numero).unwrap_or(0.0) as usize;
    let j = viagem_cenas(0, total);
    let nomes = |p: &Json| -> Vec<String> {
        lista(p, "globais")
            .iter()
            .map(|g| texto(g, "nome"))
            .collect()
    };
    let fim = lista(&j, "passos").last().map(nomes).unwrap_or_default();
    assert!(fim.contains(&"Fila.criadas".into()), "{fim:?}");
    assert!(!fim.contains(&"Fila.MAXIMO".into()), "{fim:?}");
}

#[test]
fn vetor_que_da_a_volta_diz_que_da() {
    let redondo = "var turno = [\"Ana\", \"Caio\", \"Bia\"];
var vez = 0;
para k em 0..5 { escreva(turno[vez]); vez = (vez + 1) % tamanho(turno); }
";
    assert!(escrito(redondo, "turno").contains("\"circular\":true"));
    // o resto de um valor qualquer escolhe um balde: não é uma volta
    let baldes = "var baldes = [0, 0, 0];
para cada x em [14, 7, 31] { baldes[x % 3] += 1; }
escreva(baldes);
";
    assert!(!escrito(baldes, "baldes").contains("circular"));
    // o campo que só entra na conta também é uma casa do vetor
    let campo = "classe Roda {
    casas = [\"-\", \"-\", \"-\"];
    comeco = 0;
    cheias = 0;
    por(x: texto) {
        var onde = (isto.comeco + isto.cheias) % 3;
        isto.casas[onde] = x;
        se isto.cheias < 3 { isto.cheias += 1; } senao { isto.comeco = (isto.comeco + 1) % 3; }
    }
}
var r = novo Roda();
para cada x em [\"a\", \"b\", \"c\", \"d\"] { r.por(x); }
escreva(r.comeco);
";
    let d = escrito(campo, "r.casas");
    assert!(
        d.contains("{\"nome\":\"comeco\",\"eixo\":0,\"valor\":1,\"campo\":true}"),
        "{d}"
    );
    assert!(!d.contains("\"nome\":\"cheias\""), "{d}");
}

#[test]
fn o_numero_de_cada_vertice_vai_embaixo_dele() {
    let d = no_fim(
        "var perto = [[1, 2], [0], [0]];
var longe = [-1, -1, -1];
longe[0] = 0;
var fila = [0];
enquanto tamanho(fila) > 0 {
    var a = fila.removerPrimeiro();
    para cada b em perto[a] {
        se longe[b] == -1 { longe[b] = longe[a] + 1; fila.adicionar(b); }
    }
}
escreva(longe);
",
        "perto",
    );
    assert!(d.textos().contains(&"longe 1"), "{:?}", d.textos());
}

#[test]
fn classes_que_se_apontam_nao_viram_grafo() {
    let codigo = "classe Turma { nome: texto; alunos: Aluno[] = []; construtor(nome: texto) { isto.nome = nome; } }
classe Aluno {
    nome: texto;
    turma: Turma;
    construtor(nome: texto, turma: Turma) { isto.nome = nome; isto.turma = turma; turma.alunos.adicionar(isto); }
}
var t = novo Turma(\"3B\");
var a = novo Aluno(\"Davi\", t);
var b = novo Aluno(\"Sol\", t);
escreva(tamanho(t.alunos));
";
    assert!(passos(codigo).iter().flatten().all(|d| d.forma != "grafo"));
}

#[test]
fn o_no_que_volta_para_outro_aparece_uma_vez_so() {
    let d = no_fim(
        "classe Casa { valor: inteiro; esq: Casa?; dir: Casa?; construtor(valor: inteiro) { isto.valor = valor; } }
var topo = novo Casa(8);
topo.esq = novo Casa(3);
topo.dir = novo Casa(12);
topo.esq!.dir = topo.dir;
escreva(topo.valor);
",
        "Casa",
    );
    let doze = d.textos().iter().filter(|t| **t == "12").count();
    assert_eq!(doze, 1, "{:?}", d.textos());
}

const PARADAS: &str = "classe Parada {
    nome: texto;
    left: Parada? = nulo;
    right: Parada? = nulo;
    construtor(nome: texto) { isto.nome = nome; }
}
classe Linha {
    ponta: Parada? = nulo;
    fim: Parada? = nulo;
    abre(nome: texto) {
        var p = novo Parada(nome);
        se isto.fim == nulo { isto.ponta = p; } senao { p.left = isto.fim; isto.fim!.right = p; }
        isto.fim = p;
    }
    fecha() {
        isto.ponta = isto.ponta!.right;
        se isto.ponta == nulo { isto.fim = nulo; } senao { isto.ponta!.left = nulo; }
    }
}
var l = novo Linha();
l.abre(\"norte\");
";

#[test]
fn esquerda_e_direita_que_voltam_uma_na_outra_sao_uma_fila() {
    let codigo = format!("{PARADAS}l.abre(\"centro\");\nl.abre(\"sul\");\nescreva(\"fim\");\n");
    let d = no_fim(&codigo, "l");
    assert_eq!(d.forma, "lista_dupla");
    let textos = d.textos();
    let onde = |t: &str| textos.iter().position(|x| x.contains(t)).unwrap();
    assert!(onde("norte") < onde("centro") && onde("centro") < onde("sul"));
    // com um nó só, e vazia de novo, ela continua uma fila
    let codigo = format!("{PARADAS}l.fecha();\nescreva(\"fim\");\n");
    for d in passos(&codigo).iter().flatten().filter(|d| d.nome == "l") {
        assert_eq!(d.forma, "lista_dupla");
        assert!(!d.textos().iter().any(|t| t.contains("árvore")));
    }
}

#[test]
fn esquerda_e_direita_de_uma_arvore_que_gira_continuam_arvore() {
    let codigo = "classe Galho { v: inteiro; esq: Galho? = nulo; dir: Galho? = nulo; construtor(v: inteiro) { isto.v = v; } }
funcao gira(x: Galho): Galho { var y = x.esq!; y.dir = x; x.esq = nulo; retorna y; }
var r = novo Galho(8);
r.esq = novo Galho(4);
r.esq!.esq = novo Galho(2);
r = gira(r);
escreva(r.v);
";
    for d in passos(codigo).iter().flatten().filter(|d| d.nome == "r") {
        assert_eq!(d.forma, "árvore");
    }
}

#[test]
fn arvore_com_fio_para_o_proximo_continua_arvore() {
    let codigo = "classe Fio { k: inteiro; esq: Fio? = nulo; dir: Fio? = nulo; fio: logico = falso; construtor(k: inteiro) { isto.k = k; } }
var alto: Fio? = nulo;
funcao poe(k: inteiro) {
    var nv = novo Fio(k);
    se alto == nulo { alto = nv; retorna; }
    var a = alto!;
    enquanto verdadeiro {
        se k < a.k {
            se a.esq == nulo { a.esq = nv; nv.dir = a; nv.fio = verdadeiro; retorna; }
            a = a.esq!;
        } senao {
            se a.dir == nulo ou a.fio { nv.dir = a.dir; nv.fio = a.fio; a.dir = nv; a.fio = falso; retorna; }
            a = a.dir!;
        }
    }
}
para cada k em [50, 30, 70, 20, 40, 60] { poe(k); }
escreva(alto!.k);
";
    let fim = passos(codigo).pop().unwrap();
    assert!(
        fim.iter().any(|d| d.forma == "árvore"),
        "{:?}",
        fim.iter()
            .map(|d| (&d.nome, &d.titulo, &d.forma))
            .collect::<Vec<_>>()
    );
}

#[test]
fn o_caso_vazio_da_enumeracao_nao_junta_os_ramos() {
    let arvore = "enumeracao Mato { Nada, Pe(esq: Mato, val: inteiro, dir: Mato) }
funcao pe(v: inteiro): Mato { retorna Mato.Pe(Mato.Nada, v, Mato.Nada); }
var m = Mato.Pe(pe(3), 5, Mato.Pe(Mato.Nada, 8, pe(9)));
escreva(\"fim\");
";
    let d = no_fim(arvore, "Mato");
    assert_eq!(d.forma, "árvore");
    assert!(
        !d.textos().iter().any(|t| t.contains("Nada")),
        "{:?}",
        d.textos()
    );
    // `Um` e `Dois` são valores: cada um aparece
    let conta = "enumeracao Expr { Um, Dois, Soma(a: Expr, b: Expr) }
var x = Expr.Soma(Expr.Soma(Expr.Um, Expr.Dois), Expr.Um);
escreva(\"fim\");
";
    let d = no_fim(conta, "Expr");
    let textos = d.textos();
    assert!(
        ["Um", "Dois"].iter().all(|t| textos.iter().any(|x| x == t)),
        "{textos:?}"
    );
}

#[test]
fn o_mesmo_objeto_entra_na_tabela_e_na_lista() {
    let codigo = "classe Aluno {
    mat: inteiro;
    media: real;
    colide: Aluno? = nulo;
    atras: Aluno? = nulo;
    construtor(mat: inteiro, media: real) { isto.mat = mat; isto.media = media; }
}
var tab: (Aluno?)[] = vetor(3, nulo);
var primeiro: Aluno? = nulo;
funcao poe(a: Aluno) {
    var i = a.mat % 3;
    a.colide = tab[i];
    tab[i] = a;
    se primeiro == nulo ou primeiro.media < a.media {
        a.atras = primeiro;
        primeiro = a;
    } senao {
        var q = primeiro!;
        enquanto q.atras != nulo e q.atras!.media >= a.media { q = q.atras!; }
        a.atras = q.atras;
        q.atras = a;
    }
}
poe(novo Aluno(10, 7.5));
poe(novo Aluno(4, 9.0));
poe(novo Aluno(3, 6.0));
var x = primeiro;
enquanto x != nulo { escreva(x.mat); x = x.atras; }
escreva(\"fim\");
";
    let ultimo = passos(codigo).pop().unwrap();
    // a mesma chave nas duas é o mesmo objeto
    let cheios: Vec<&str> = ultimo
        .iter()
        .filter(|d| ["o1", "o2", "o4"].iter().all(|o| d.tem(o)))
        .map(|d| d.forma.as_str())
        .collect();
    assert_eq!(cheios, ["tabela_hash", "lista"]);
}

const CURSO: &str = "classe Materia {
    nome: texto;
    faltam: inteiro = 0;
    libera: inteiro[] = [];
    construtor(nome: texto) { isto.nome = nome; }
}
var curso = [novo Materia(\"Conta\"), novo Materia(\"Fisica\"), novo Materia(\"Redes\")];
funcao exige(antes: inteiro, depois: inteiro) {
    curso[antes].libera.adicionar(depois);
    curso[depois].faltam++;
}
exige(0, 1);
exige(1, 2);
exige(0, 2);
var prontas = [0];
enquanto prontas.tamanho() > 0 {
    var d = prontas.removerPrimeiro();
    para cada v em curso[d].libera {
        curso[v].faltam--;
        se curso[v].faltam == 0 { prontas.adicionar(v); }
    }
}
escreva(\"fim\");
";

#[test]
fn objetos_com_a_lista_de_quem_alcancam_viram_grafo() {
    let d = no_fim(CURSO, "curso");
    assert_eq!(d.forma, "grafo");
    assert_eq!(
        d.ligacoes(),
        ["Conta>Fisica", "Conta>Redes", "Fisica>Redes"]
    );
    // o 0 do primeiro é quanto falta, e não o número dele de novo
    let faltam = d.textos().iter().filter(|t| **t == "faltam 0").count();
    assert_eq!(faltam, 3, "{:?}", d.textos());

    let d = no_fim(
        "classe Comodo { visto: logico = falso; portas: dicionario<texto, texto> = {:}; }
var casa: dicionario<texto, Comodo> = {:};
para cada n em [\"sala\", \"copa\", \"porao\"] { casa[n] = novo Comodo(); }
casa[\"sala\"].portas[\"norte\"] = \"copa\";
casa[\"copa\"].portas[\"desce\"] = \"porao\";
var aqui = \"sala\";
para cada passo em [\"norte\", \"desce\"] {
    casa[aqui].visto = verdadeiro;
    aqui = casa[aqui].portas[passo];
}
escreva(aqui);
",
        "casa",
    );
    assert_eq!(d.forma, "grafo");
    assert_eq!(d.ligacoes(), ["sala>copa", "copa>porao"]);
    assert!(d.textos().contains(&"desce"));
}

#[test]
fn lista_de_dados_em_cada_objeto_nao_vira_grafo() {
    for codigo in [
        // as notas são menores do que o número de turmas, mas ninguém anda por elas
        "classe Turma { nome: texto; notas: inteiro[]; construtor(nome: texto, notas: inteiro[]) { isto.nome = nome; isto.notas = notas; } }
var turmas = [novo Turma(\"A\", [1, 2]), novo Turma(\"B\", [0, 2]), novo Turma(\"C\", [1])];
var soma = 0;
para cada t em turmas { para cada n em t.notas { soma += n; } }
escreva(soma);
",
        "classe Prato { nome: texto; leva: texto[]; construtor(nome: texto, leva: texto[]) { isto.nome = nome; isto.leva = leva; } }
var turmas = {\"a\": novo Prato(\"bolo\", [\"ovo\", \"leite\"]), \"b\": novo Prato(\"pao\", [\"sal\"])};
para cada (k, p) em turmas { para cada i em p.leva { escreva(k, i); } }
",
    ] {
        for d in passos(codigo).iter().flatten() {
            assert!(d.forma != "grafo" && d.ao_lado != "grafo", "{}: {}", d.nome, d.forma);
        }
    }
}

#[test]
fn a_vaga_do_filho_e_o_nome_dele_na_trie() {
    let d = no_fim(
        "classe Bit { vagas: (Bit?)[] = vetor(2, nulo); numero: inteiro = -1; }
var topo = novo Bit();
funcao guarda(n: inteiro) {
    var b = topo;
    para k de 1 ate 0 passo -1 {
        var d = (n >> k) & 1;
        se b.vagas[d] == nulo { b.vagas[d] = novo Bit(); }
        b = b.vagas[d]!;
    }
    b.numero = n;
}
guarda(2);
guarda(1);
escreva(\"fim\");
",
        "Bit",
    );
    let mut ls = d.ligacoes();
    ls.sort();
    assert_eq!(ls, ["0>1", "1>0"], "{:?}", d.pecas);
    assert!(d.textos().contains(&"numero 2") && d.textos().contains(&"numero 1"));
}

/// Um heap pelo campo `decide`, com os objetos que `itens` cria.
fn heap(classes: &str, tipo: &str, decide: &str, itens: &str) -> String {
    format!(
        "{classes}
var fila: {tipo}[] = [];
funcao entra(x: {tipo}) {{
    fila.adicionar(x);
    var i = fila.tamanho() - 1;
    enquanto i > 0 e fila[i].{decide} < fila[(i - 1) / 2].{decide} {{
        fila.trocar(i, (i - 1) / 2);
        i = (i - 1) / 2;
    }}
}}
{itens}
escreva(\"fim\");
"
    )
}

#[test]
fn o_no_do_heap_mostra_o_campo_comparado() {
    let d = no_fim(
        &heap(
            "classe Lugar { x: inteiro; y: inteiro; custo: inteiro; construtor(x: inteiro, y: inteiro, custo: inteiro) { isto.x = x; isto.y = y; isto.custo = custo; } }",
            "Lugar",
            "custo",
            "entra(novo Lugar(1, 2, 30)); entra(novo Lugar(0, 4, 12));",
        ),
        "fila",
    );
    assert_eq!(d.ligacoes(), ["12>30"]);
    assert!(d.textos().contains(&"x 1, y 2"), "{:?}", d.textos());
    // quem tem número de identificação continua sendo ele
    let d = no_fim(
        &heap(
            "classe Pedido { id: inteiro; prazo: inteiro; construtor(id: inteiro, prazo: inteiro) { isto.id = id; isto.prazo = prazo; } }",
            "Pedido",
            "prazo",
            "entra(novo Pedido(101, 30)); entra(novo Pedido(102, 12));",
        ),
        "fila",
    );
    assert_eq!(d.ligacoes(), ["102>101"]);
}

#[test]
fn o_objeto_usado_por_outro_fica_escrito_no_no_dele() {
    let livro = "classe Livro { titulo: texto; prox: Livro? = nulo; construtor(titulo: texto) { isto.titulo = titulo; } }
classe Saida { dia: inteiro; quem: texto; livro: Livro; construtor(dia: inteiro, quem: texto, livro: Livro) { isto.dia = dia; isto.quem = quem; isto.livro = livro; } }
var estante: Livro? = nulo;
para cada t em [\"Iracema\", \"Capitu\", \"Quincas\"] { var l = novo Livro(t); l.prox = estante; estante = l; }
funcao tira(): Livro { var l = estante!; estante = l.prox; l.prox = nulo; retorna l; }";
    let codigo = heap(
        livro,
        "Saida",
        "dia",
        "entra(novo Saida(9, \"Ana\", tira())); entra(novo Saida(4, \"Ana\", tira()));",
    );
    let ultimo = passos(&codigo).pop().unwrap();
    let fila = ultimo.iter().find(|d| d.nome == "fila").unwrap();
    assert!(
        fila.textos().iter().any(|t| t.contains("livro Capitu")),
        "{:?}",
        fila.textos()
    );
    assert!(ultimo.iter().all(|d| !d.nome.starts_with("fila[")));
    // a lista de que cada item é o dono continua desenhada
    let setor = "classe Tarefa { nome: texto; prox: Tarefa? = nulo; construtor(nome: texto) { isto.nome = nome; } }
classe Setor { prazo: inteiro; sigla: texto; primeira: Tarefa? = nulo; construtor(prazo: inteiro, sigla: texto) { isto.prazo = prazo; isto.sigla = sigla; } poe(t: texto) { var n = novo Tarefa(t); n.prox = isto.primeira; isto.primeira = n; } }";
    let codigo = heap(setor, "Setor", "prazo", "entra(novo Setor(8, \"RH\")); entra(novo Setor(3, \"TI\")); fila[0].poe(\"rede\"); fila[1].poe(\"folha\");");
    let ultimo = passos(&codigo).pop().unwrap();
    assert!(
        ultimo
            .iter()
            .any(|d| d.nome.starts_with("fila[") && d.forma == "lista"),
        "{:?}",
        ultimo
            .iter()
            .map(|d| (&d.nome, &d.forma))
            .collect::<Vec<_>>()
    );
}

#[test]
fn lista_dupla_com_qualquer_nome_mostra_os_dois_sentidos() {
    let ps = passos(
        "classe Placar { nome: texto; acima: Placar? = nulo; abaixo: Placar? = nulo; construtor(nome: texto) { isto.nome = nome; } }
var topo = novo Placar(\"Ana\");
var fim_ = topo;
para cada n em [\"Bia\", \"Caio\"] {
    var p = novo Placar(n);
    p.acima = fim_;
    fim_.abaixo = p;
    fim_ = p;
}
var p: Placar? = fim_;
enquanto p != nulo { escreva(p.nome); p = p.acima; }
",
    );
    let d = ps.last().and_then(|p| p.first()).unwrap();
    let setas = |s: char| {
        d.pecas
            .iter()
            .filter(|(c, _)| c.starts_with('o') && c.contains(s))
            .count()
    };
    assert!(
        setas('>') >= 2 && setas('<') >= 2,
        "{} {:?}",
        d.forma,
        d.pecas
    );
}

#[test]
fn listas_de_nomes_num_dicionario_nao_sao_ligacoes() {
    let ps = passos(
        "var urnas = {\"norte\": [[\"Iris\", \"Joca\", \"Kely\"], [\"Joca\", \"Iris\", \"Kely\"]], \"sul\": [[\"Kely\", \"Joca\", \"Iris\"]]};
var votos = {\"Iris\": 0, \"Joca\": 0, \"Kely\": 0};
para cada (u, cedulas) em urnas { para cada c em cedulas { votos[c[0]] += 1; } }
escreva(votos);
",
    );
    for d in ps.iter().flatten() {
        assert!(d.forma != "grafo" && d.ao_lado != "grafo", "{}", d.nome);
    }
}

#[test]
fn tabela_de_celulas_e_tabela_de_saltos_nao_ganham_grafo() {
    for codigo in [
        // virar a planilha usa a coluna da célula como linha: não é uma ligação
        "classe Casa { col: inteiro; v: inteiro; prox: Casa?; construtor(col: inteiro, v: inteiro, prox: Casa?) { isto.col = col; isto.v = v; isto.prox = prox; } }
var filas: (Casa?)[] = vetor(3, nulo);
filas[0] = novo Casa(1, 5, nulo);
filas[1] = novo Casa(2, 7, nulo);
filas[2] = novo Casa(0, 4, nulo);
var virada: (Casa?)[] = vetor(3, nulo);
para i em 0..3 {
    var c = filas[i];
    enquanto c != nulo {
        virada[c.col] = novo Casa(i, c.v, virada[c.col]);
        c = c.prox;
    }
}
filas = virada;
escreva(\"fim\");
",
        // o próximo da rota depende de onde se quer chegar
        "var km = [[0, 5, 99], [5, 0, 2], [99, 2, 0]];
var salto = [[j para cada j em 0..3] para cada i em 0..3];
para m em 0..3 { para a em 0..3 { para b em 0..3 {
    se km[a][m] + km[m][b] < km[a][b] {
        km[a][b] = km[a][m] + km[m][b];
        salto[a][b] = salto[a][m];
    }
} } }
var onde = 0;
enquanto onde != 2 { onde = salto[onde][2]; escreva(onde); }
",
    ] {
        for d in passos(codigo).iter().flatten() {
            let grafo = d.forma == "grafo" || d.ao_lado == "grafo";
            assert!(!grafo || d.nome == "km", "{}", d.nome);
        }
    }
}
