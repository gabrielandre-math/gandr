//! Todo valor que a linguagem oferece aparece desenhado no passo a passo:
//! nunca vazio, nunca como texto cru. A lista do que há vem do código (as
//! variantes de `Valor`, os tipos da biblioteca, as classes de `estruturas`),
//! então um tipo novo sem desenho faz este arquivo não compilar ou falhar.

use std::collections::BTreeSet;
use std::path::Path;

use gandr_cli::viagem::{gravar, OpcoesViagem};
use gandr_cli::{compilar_projeto, ler_do_disco};
use gandr_vm::desenho::painel::{painel, Conteudo};
use gandr_vm::extra::Extra;
use gandr_vm::{Caixa, Retrato, Valor, Visto};

const O_QUE_FAZER: &str = "\
Um valor cujo texto já diz tudo numa casa (uma data) não precisa de nada. Para os outros:
  - tipo da biblioteca: implemente `tem_vista` e `vista` (crates/gandr_vm/src/nativo.rs);
  - caixa nova do montão: dê um desenho a ela em `Montador::visitar` (crates/gandr_vm/src/desenho/painel.rs);
  - classe de `estruturas`: marque com `@visualizar(como: \"...\")`.";

/// Roda o programa e devolve o retrato de cada passo, como o editor os vê.
fn passos(programa: &str) -> Vec<Retrato> {
    let p = compilar_projeto(Path::new("t.gandr"), "t.gandr", programa, &ler_do_disco)
        .unwrap_or_else(|(_, ds)| {
            let ds: Vec<String> = ds.iter().map(|d| d.mensagem.clone()).collect();
            panic!("não compilou: {}\n{programa}", ds.join("; "))
        });
    let v = gravar(std::rc::Rc::new(p), "", &OpcoesViagem::default());
    if let Some(e) = &v.erro {
        panic!("erro na execução: {}\n{programa}", e.mensagem);
    }
    (0..v.total())
        .map(|k| v.retrato_com_usos(k).expect("o passo existe"))
        .collect()
}

/// Um texto que só a máquina entende: `<iterador>`, `#12`, várias linhas.
fn cru(texto: &str, tipo: &str) -> bool {
    let de_texto = matches!(tipo, "texto" | "caractere");
    texto.is_empty()
        || (!de_texto && (texto.starts_with('<') || texto.starts_with('#') || texto.contains('\n')))
}

/// O que há de errado com o desenho do passo.
fn defeitos(r: &Retrato) -> Vec<String> {
    let p = painel(r);
    let mut v = Vec::new();
    let do_quadro = r.quadros.iter().flat_map(|q| &q.variaveis);
    for (nome, x) in do_quadro.chain(&r.globais) {
        match x {
            Visto::Simples { texto, tipo } if cru(texto, tipo) => {
                v.push(format!(
                    "`{nome}` ({tipo}) aparece como texto cru: {texto:?}"
                ));
            }
            Visto::Ref(id) if !p.cobertas.contains(id) => {
                v.push(format!("`{nome}` ficou sem desenho"));
            }
            _ => {}
        }
    }
    for (id, c) in &r.montao {
        if !p.cobertas.contains(id) {
            v.push(format!("a caixa #{id} ({}) ficou sem desenho", c.tipo()));
        }
    }
    for i in &p.itens {
        // o nó solto leva o nome da variável em cima dele, e a classe no título
        let titulo = matches!(&i.conteudo, Conteudo::Cena(d) if !d.titulo.is_empty());
        if i.nomes.iter().any(String::is_empty) || (i.nomes.is_empty() && !titulo) {
            v.push(format!("um desenho sem nome (#{})", i.id));
        }
        if let Conteudo::Cena(d) = &i.conteudo {
            let cena = gandr_vm::desenho::cena::montar(d);
            if cena.pecas.is_empty() {
                v.push(format!("o desenho de {:?} saiu vazio", i.nomes));
            }
        }
    }
    v
}

fn conferir(o_que: &str, programa: &str) -> Vec<Retrato> {
    let rs = passos(programa);
    for (k, r) in rs.iter().enumerate() {
        let d = defeitos(r);
        assert!(
            d.is_empty(),
            "{o_que}, no passo {k}: {}.\n{O_QUE_FAZER}\n\nO programa:\n{programa}",
            d.join("; ")
        );
    }
    rs
}

/// A forma do desenho que leva o nome (ou do único que há), no último passo.
fn forma(rs: &[Retrato], nome: &str) -> String {
    let p = painel(rs.last().unwrap());
    p.itens
        .iter()
        .find(|i| p.itens.len() == 1 || i.nomes.iter().any(|n| n == nome))
        .map(|i| match &i.conteudo {
            Conteudo::Grade(g) => g.forma.to_string(),
            Conteudo::Cena(d) => d.forma.to_string(),
            Conteudo::Tabela(_) => "tabela de objetos".to_string(),
            Conteudo::Texto(_) => "texto".to_string(),
            Conteudo::Nativo(n) => n.tipo.to_string(),
        })
        .unwrap_or_default()
}

/// O nome da variante. Sem curinga: uma variante nova de [`Valor`] não compila
/// aqui; dê a ela um programa em [`PROGRAMAS`].
fn variante(v: &Valor) -> &'static str {
    match v {
        Valor::Nulo => "Nulo",
        Valor::Ausente => "Ausente",
        Valor::Logico(_) => "Logico",
        Valor::Inteiro(_) => "Inteiro",
        Valor::Real(_) => "Real",
        Valor::Caractere(_) => "Caractere",
        Valor::Texto(_) => "Texto",
        Valor::Vetor(_) => "Vetor",
        Valor::Dicionario(_) => "Dicionario",
        Valor::Tupla(_) => "Tupla",
        Valor::Funcao(_) => "Funcao",
        Valor::Nativa(_) => "Nativa",
        Valor::Intervalo(_) => "Intervalo",
        Valor::Celula(_) => "Celula",
        Valor::Iter(_) => "Iter",
        Valor::Objeto(_) => "Objeto",
        Valor::Classe(_) => "Classe",
        Valor::Conjunto(_) => "Conjunto",
        Valor::Memo(_) => "Memo",
        Valor::Nativo(_) => "Nativo",
        Valor::Extra(e) => match &**e {
            Extra::Passo(_) | Extra::Grande(_) | Extra::Decimal(_) => "Extra",
        },
    }
}

/// Um programa que põe cada variante numa variável (vazio: ela só existe
/// dentro da máquina, e o comentário diz por quê).
const PROGRAMAS: &[(&str, &str)] = &[
    ("Nulo", "var x: inteiro? = nulo;"),
    // o argumento que faltou, só enquanto a função começa
    ("Ausente", ""),
    ("Logico", "var x = verdadeiro;"),
    ("Inteiro", "var x = 3;"),
    ("Real", "var x = 2.5;"),
    ("Caractere", "var x = `a`;"),
    (
        "Texto",
        "var x = \"oi\";\nvar vazio = \"\";\npara c em x { escreva(c); }",
    ),
    (
        "Vetor",
        "var x = [1, 2];
var y: inteiro[] = [];
var m = [[1, 2], [3]];
var c = [[[1, 2], [3, 4]], [[5, 6], [7, 8]]];
var s = [#{1}, #{2, 3}];",
    ),
    (
        "Dicionario",
        "var x = {\"a\": [1, 2], \"b\": [3]};
var y: dicionario<texto, inteiro> = {};
var fichas = [{\"nome\": \"Ana\"}, {\"nome\": \"Bia\"}];
var fundo = {\"a\": {\"b\": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]}};",
    ),
    (
        "Tupla",
        "var x = (1, \"a\");
var y = [(1, \"a\"), (2, \"b\")];
var z = (1, [1, 2, 3, 4, 5, 6, 7, 8, 9]);",
    ),
    (
        "Funcao",
        "funcao dobro(n: inteiro): inteiro { retorna n * 2; }
var x = dobro;
var y = (a: inteiro) => a + 1;
funcao contador() {
    var total = 0;
    var vistos: inteiro[] = [];
    retorna () => { total += 1; vistos.adicionar(total); retorna total; };
}
var conta = contador();
conta();
var varias = [dobro, y];",
    ),
    ("Nativa", "importar { raiz } de matematica;\nvar x = raiz;"),
    ("Intervalo", "var x = 1..10;"),
    // a variável que uma função guarda: o retrato mostra o que há dentro
    ("Celula", ""),
    // o andamento de um `para cada`, numa posição sem nome
    ("Iter", ""),
    (
        "Objeto",
        "classe Pessoa {
    nome: texto;
    amiga: Pessoa? = nulo;
    pet: Bicho? = nulo;
    construtor(nome: texto) { isto.nome = nome; }
}
classe Bicho { nome: texto = \"Rex\"; dona: Pessoa? = nulo; }
registro Ponto { x: inteiro, y: inteiro; }
enumeracao Naipe { Copas, Paus }
enumeracao Forma { Circulo(raio: real), Lado(a: real, b: real) }
enumeracao Conta { Num(n: inteiro), Soma(a: Conta, b: Conta) }
classe Filhote herda Bicho { meses: inteiro = 3; }
classe Vazia { }
var ana = novo Pessoa(\"Ana\");
ana.pet = novo Bicho();
ana.pet!.dona = ana;
var p = Ponto(x: 1, y: 2);
var pontos = [Ponto(x: 1, y: 2), Ponto(x: 3, y: 4)];
var n = Naipe.Copas;
var naipes = [Naipe.Copas, Naipe.Paus];
var f = Forma.Circulo(2);
var formas = [Forma.Circulo(2), Forma.Lado(1, 2)];
var c = Conta.Soma(Conta.Num(1), Conta.Num(2));
var v = novo Vazia();
var gente = {\"a\": novo Bicho(), \"b\": novo Bicho()};
var misto: dicionario<texto, Bicho> = {\"a\": novo Bicho(), \"b\": novo Filhote()};
var bichos: Bicho[] = [novo Bicho(), novo Filhote()];
tente { falhar novo Erro(\"ops\"); } pegue (erro) { escreva(erro.mensagem); }",
    ),
    ("Classe", "classe A { }\nvar x = A;"),
    (
        "Conjunto",
        "var x = #{1, 2};\nvar vazio: conjunto<inteiro> = #{};",
    ),
    (
        "Memo",
        "@memorizar
funcao fib(n: inteiro): inteiro { se n < 2 { retorna n; } retorna fib(n - 1) + fib(n - 2); }
var x = fib;
escreva(fib(5));",
    ),
    // um programa para cada tipo, em `cada_tipo_da_biblioteca`
    ("Nativo", ""),
    (
        "Extra",
        "var passo = 0..=10 passo 2;
var grande = inteiroGrande(\"123456789012345678901234567890\");
var exato = decimal(\"0.10\");",
    ),
];

#[test]
fn cada_variante_de_valor() {
    let fonte = include_str!("../../gandr_vm/src/valor.rs");
    let corpo = fonte.split("pub enum Valor {").nth(1).unwrap();
    let variantes: Vec<&str> = corpo
        .split("\n}")
        .next()
        .unwrap()
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with(char::is_uppercase))
        .map(|l| l.split(['(', ',']).next().unwrap())
        .collect();
    assert!(variantes.contains(&variante(&Valor::Nulo)), "{variantes:?}");
    for v in variantes {
        let (_, p) = PROGRAMAS
            .iter()
            .find(|(n, _)| *n == v)
            .unwrap_or_else(|| panic!("falta em PROGRAMAS um programa com `Valor::{v}`"));
        if !p.is_empty() {
            conferir(
                &format!("Valor::{v}"),
                &format!("#nivel poo\n{p}\nescreva(1);\n"),
            );
        }
    }
}

/// Um programa com cada tipo da biblioteca (o que `tipo de` responde).
const DA_BIBLIOTECA: &[(&str, &str)] = &[
    ("regex", "var x = regex(\"[a-z]+\");"),
    (
        "correspondência",
        "var x = \"ano 2026\".buscar(regex(\"([a-z]+) ([0-9]+)\"));",
    ),
    (
        "arquivo",
        "importar arquivos;
arquivos.escrever(\"CAMINHO\", \"a\\nb\\n\");
var x = arquivos.abrir(\"CAMINHO\");
x.lerLinha();
x.fechar();",
    ),
    (
        "data",
        "importar tempo;\nvar x = tempo.criarData(2026, 12, 24);",
    ),
    ("duração", "importar tempo;\nvar x = tempo.duracao(0, 2);"),
    (
        "cronômetro",
        "importar tempo;\nvar x = tempo.cronometro();\nx.parar();",
    ),
    (
        "fração",
        "importar matematica;\nvar x = matematica.fracao(3, 4);",
    ),
    (
        "resposta",
        "importar rede;\nvar x = rede.obter(\"http://127.0.0.1:PORTA/a\");",
    ),
    (
        "clienteHttp",
        "importar rede;\nvar x = rede.cliente(\"http://127.0.0.1:PORTA\");",
    ),
    (
        "conexão",
        "importar rede;\nvar x = rede.conectar(\"127.0.0.1\", PORTA);\nx.fechar();",
    ),
    (
        "servidor",
        "importar rede;\nvar x = rede.ouvir(0);\nx.fechar();",
    ),
    (
        "cor",
        "importar imagens;\nvar x = imagens.cor(31, 158, 102);",
    ),
    (
        "imagem",
        "importar imagens;\nvar x = imagens.Imagem(4, 3, \"azul\");",
    ),
    (
        "tartaruga",
        "importar grafico;\nvar x = grafico.Tartaruga(200, 200);\nx.frente(50);",
    ),
    (
        "tela",
        "importar grafico;\nvar x = grafico.Tela(200, 100);\nx.circulo(50, 50, 20);",
    ),
    (
        "figura",
        "importar grafico;\nvar x = grafico.barras([\"a\", \"b\"], [1, 2]);",
    ),
    (
        "tabela",
        "importar dados;\nvar x = dados.deCsv(\"nome,nota\\nAna,8\\nBia,9\\n\");",
    ),
    (
        "série",
        "importar dados;\nvar x = dados.serie([1, 2, 3], \"nota\");",
    ),
    (
        "agrupamento",
        "importar dados;\nvar x = dados.deCsv(\"turma,nota\\nA,8\\nB,9\\n\").agrupar(\"turma\");",
    ),
];

/// Os nomes que os `nome_tipo` da biblioteca devolvem, lidos do código dela.
fn tipos_da_biblioteca() -> BTreeSet<String> {
    let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../gandr_padrao/src");
    let mut tipos = BTreeSet::new();
    for a in std::fs::read_dir(pasta).unwrap() {
        let texto = std::fs::read_to_string(a.unwrap().path()).unwrap();
        for bloco in texto.split("impl ValorNativo for ").skip(1) {
            let f = bloco.split("fn nome_tipo(&self)").nth(1).unwrap();
            let nome = f.split('"').nth(1).unwrap();
            tipos.insert(nome.to_string());
        }
    }
    tipos
}

#[test]
fn cada_tipo_da_biblioteca() {
    // um servidor que responde sempre a mesma coisa, para `resposta` e `conexão`
    let escuta = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = escuta.local_addr().unwrap().port().to_string();
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        for s in escuta.incoming() {
            let Ok(mut s) = s else { return };
            let _ = s.read(&mut [0u8; 2048]);
            let _ =
                s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\noi");
        }
    });
    let arquivo = std::env::temp_dir().join(format!("gandr-desenho-{}.txt", std::process::id()));
    let caminho = arquivo.to_string_lossy().replace('\\', "/");
    let tipos = tipos_da_biblioteca();
    assert!(tipos.len() >= 19, "{tipos:?}");
    for t in tipos {
        let (_, p) = DA_BIBLIOTECA
            .iter()
            .find(|(n, _)| *n == t)
            .unwrap_or_else(|| {
                panic!("falta em DA_BIBLIOTECA um programa com o tipo `{t}`.\n{O_QUE_FAZER}")
            });
        let p = p.replace("PORTA", &porta).replace("CAMINHO", &caminho);
        let rs = conferir(&t, &format!("{p}\nescreva(1);\n"));
        // o valor passou mesmo por uma variável
        let r = rs.last().unwrap();
        let achou = r.globais.iter().any(|(n, x)| {
            &**n == "x"
                && match x {
                    Visto::Simples { tipo, .. } => **tipo == *t,
                    Visto::Ref(id) => r
                        .montao
                        .iter()
                        .any(|(i, c)| i == id && matches!(&**c, Caixa::Nativo(n) if n.tipo == t)),
                }
        });
        assert!(achou, "o programa de `{t}` não deixou um valor dele em `x`");
    }
    let _ = std::fs::remove_file(arquivo);
}

/// O que fazer com cada classe exportada de `estruturas`, para ela ter algo
/// dentro, e a forma que o painel precisa dar a ela.
const DE_ESTRUTURAS: &[(&str, &str, &str)] = &[
    (
        "IteradorDeVetor",
        "var x = novo IteradorDeVetor<inteiro>([1, 2]);",
        "objeto",
    ),
    (
        "Pilha",
        "var x = novo Pilha<inteiro>(); x.empilhar(1); x.empilhar(2);",
        "pilha",
    ),
    (
        "Fila",
        "var x = novo Fila<inteiro>(); x.enfileirar(1); x.enfileirar(2);",
        "fila",
    ),
    (
        "Deque",
        "var x = novo Deque<inteiro>(); x.inserirNoFim(1); x.inserirNoInicio(2);",
        "deque",
    ),
    (
        "FilaCircular",
        "var x = novo FilaCircular<inteiro>(4); x.enfileirar(1);",
        "fila_circular",
    ),
    ("NoDeLista", "var x = novo NoDeLista<inteiro>(1);", "lista"),
    (
        "IteradorDeLista",
        "var x = novo IteradorDeLista<inteiro>(novo NoDeLista<inteiro>(1), 1);",
        "lista",
    ),
    (
        "ListaLigada",
        "var x = novo ListaLigada<inteiro>(); x.adicionar(1); x.adicionar(2);",
        "lista",
    ),
    (
        "NoDuplo",
        "var x = novo NoDuplo<inteiro>(1);",
        "lista_dupla",
    ),
    (
        "ListaDuplamenteLigada",
        "var x = novo ListaDuplamenteLigada<inteiro>(); x.adicionar(1); x.adicionar(2);",
        "lista_dupla",
    ),
    (
        "ListaCircular",
        "var x = novo ListaCircular<inteiro>(); x.adicionar(1); x.adicionar(2);",
        "lista",
    ),
    (
        "Heap",
        "var x = novo Heap<inteiro>(); x.inserir(2); x.inserir(1);",
        "heap",
    ),
    (
        "FilaDePrioridade",
        "var x = novo FilaDePrioridade<texto>(); x.enfileirar(\"a\", 2); x.enfileirar(\"b\", 1);",
        "heap",
    ),
    ("NoBinario", "var x = novo NoBinario<inteiro>(1);", "árvore"),
    (
        "ArvoreBinaria",
        "var x = novo ArvoreBinaria<inteiro>(); x.inserir(1); x.inserir(2);",
        "árvore",
    ),
    (
        "ArvoreBinariaDeBusca",
        "var x = novo ArvoreBinariaDeBusca<inteiro>(); x.inserir(2); x.inserir(1);",
        "árvore",
    ),
    ("NoAVL", "var x = novo NoAVL<inteiro>(1);", "árvore"),
    (
        "ArvoreAVL",
        "var x = novo ArvoreAVL<inteiro>(); x.inserir(2); x.inserir(1);",
        "árvore",
    ),
    (
        "NoRubroNegro",
        "var x = novo NoRubroNegro<inteiro>(1);",
        "árvore",
    ),
    (
        "ArvoreRubroNegra",
        "var x = novo ArvoreRubroNegra<inteiro>(); x.inserir(2); x.inserir(1);",
        "árvore",
    ),
    ("NoB", "var x = novo NoB<inteiro>();", "árvore"),
    (
        "ArvoreB",
        "var x = novo ArvoreB<inteiro>(3); para i em 1..8 { x.inserir(i); }",
        "árvore",
    ),
    ("NoTrie", "var x = novo NoTrie(\"a\");", "árvore"),
    (
        "Trie",
        "var x = novo Trie(); x.inserir(\"oi\"); x.inserir(\"ola\");",
        "árvore",
    ),
    (
        "TabelaHash",
        "var x = novo TabelaHash<texto, inteiro>(); x.inserir(\"a\", 1);",
        "tabela_hash",
    ),
    (
        "TabelaHashAberta",
        "var x = novo TabelaHashAberta<texto, inteiro>(); x.inserir(\"a\", 1);",
        "tabela_hash",
    ),
    (
        "Grafo",
        "var x = novo Grafo<texto>(); x.adicionarAresta(\"a\", \"b\");",
        "grafo",
    ),
    (
        "GrafoMatriz",
        "var x = novo GrafoMatriz([\"a\", \"b\"]); x.adicionarAresta(\"a\", \"b\");",
        "matriz",
    ),
    (
        "UniaoBusca",
        "var x = novo UniaoBusca(4); x.unir(0, 1);",
        "união_busca",
    ),
    (
        "ConjuntoOrdenado",
        "var x = novo ConjuntoOrdenado<inteiro>(); x.adicionar(2); x.adicionar(1);",
        "árvore",
    ),
    (
        "ErroDeEstrutura",
        "var x = novo ErroDeEstrutura(\"vazia\", \"E1\", \"porque\", \"faça\");",
        "objeto",
    ),
];

#[test]
fn cada_classe_de_estruturas() {
    let fonte = include_str!("../../gandr_padrao_gandr/src/estruturas.gandr");
    let classes: Vec<&str> = fonte
        .lines()
        .filter_map(|l| l.strip_prefix("exportar classe "))
        .map(|l| l.split(['<', ' ']).next().unwrap())
        .collect();
    assert!(classes.len() >= 31, "{classes:?}");
    let mut erradas = Vec::new();
    conferir(
        "vetor de pilhas",
        "#nivel estruturas
importar { Pilha, Fila } de estruturas;
classe Tarefa { nome: texto = \"lavar\"; passos: texto[] = [\"sabão\"]; }
var torres = [novo Pilha<inteiro>(), novo Pilha<inteiro>()];
torres[0].empilhar(1);
var fila = novo Fila<Tarefa>();
fila.enfileirar(novo Tarefa());
escreva(1);
",
    );
    for c in classes {
        let (_, p, esperada) = DE_ESTRUTURAS.iter().find(|(n, ..)| *n == c).unwrap_or_else(|| {
            panic!("falta em DE_ESTRUTURAS um programa com a classe `{c}` e a forma dela.\n{O_QUE_FAZER}")
        });
        let usa = match c {
            "IteradorDeLista" => "IteradorDeLista, NoDeLista",
            c => c,
        };
        let rs = conferir(
            c,
            &format!("#nivel estruturas\nimportar {{ {usa} }} de estruturas;\n{p}\nescreva(1);\n"),
        );
        let saiu = forma(&rs, "x");
        if saiu != *esperada {
            erradas.push(format!(
                "`{c}` devia sair como {esperada} e saiu como {saiu:?}"
            ));
        }
    }
    assert!(erradas.is_empty(), "{}.\n{O_QUE_FAZER}", erradas.join("; "));
}
