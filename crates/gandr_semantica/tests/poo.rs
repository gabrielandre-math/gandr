use gandr_semantica::{verificar, Contexto};

fn diags(fonte: &str) -> Vec<(String, String)> {
    let r = gandr_sintaxe::analisar(fonte);
    assert!(
        r.diagnosticos.is_empty(),
        "erro de sintaxe: {:?}",
        r.diagnosticos
    );
    let mut ctx = Contexto::new();
    let a = verificar(&r.programa, &mut ctx);
    a.diagnosticos
        .iter()
        .map(|d| (d.codigo.to_string(), d.mensagem.to_string()))
        .collect()
}

fn sem_erros(fonte: &str) {
    let c = diags(fonte);
    assert!(
        c.is_empty(),
        "esperava nenhum diagnóstico, veio {c:?}\n{fonte}"
    );
}

fn tem(fonte: &str, codigo: &str) {
    let c = diags(fonte);
    assert!(
        c.iter().any(|x| x.0 == codigo),
        "esperava {codigo}, veio {c:?}\n{fonte}"
    );
}

#[test]
fn classes_e_heranca() {
    sem_erros(
        r#"
classe abstrata Animal {
    protegido nome: texto;
    construtor(nome: texto) { isto.nome = nome; }
    abstrato som(): texto;
    falar(): texto { retorna isto.nome + " faz " + isto.som(); }
}
classe Cachorro herda Animal {
    construtor(nome: texto) { super.construtor(nome); }
    @sobrescreve
    som(): texto { retorna "au"; }
}
var c: Animal = novo Cachorro("Rex");
escreva(c.falar());
se c é Cachorro { escreva(c.som()); }
"#,
    );
}

#[test]
fn erros_de_classe() {
    tem(
        "classe A { f(): inteiro { retorna 1; } }\nclasse B herda A { f(): inteiro { retorna 2; } }",
        "E2034",
    );
    tem(
        "classe abstrata A { abstrato f(): inteiro; }\nclasse B herda A { }",
        "E2033",
    );
    tem(
        "classe A { privado x: inteiro = 1; }\nvar a = novo A();\nescreva(a.x);",
        "E2031",
    );
    tem("classe A { }\nvar a = A();", "E2035");
    tem("interface I { f(): inteiro; }\nvar a = novo I();", "E2035");
    tem(
        "classe A { construtor(x: inteiro) { } }\nclasse B herda A { construtor() { } }",
        "E2036",
    );
}

#[test]
fn registros_enumeracoes() {
    sem_erros(
        r#"
registro Ponto { x: real, y: real; }
var p = Ponto(x: 1, y: 2);
var q = p.com(y: 5);
escreva(q.x);
enumeração Forma {
    Círculo(raio: real)
    Quadrado(lado: real)
    Vazia
}
função area(f: Forma): real {
    escolha f {
        caso Círculo(r): retorna 3.14 * r * r;
        caso Quadrado(l): retorna l * l;
        caso Vazia: retorna 0.0;
    }
}
escreva(area(Forma.Círculo(2.0)));
escreva(area(Quadrado(3.0)));
escreva(area(Forma.Vazia));
"#,
    );
    tem(
        "registro P { x: inteiro; }\nvar p = P(x: 1);\np.x = 2;",
        "E2008",
    );
}

#[test]
fn excecoes() {
    sem_erros(
        r#"
classe SaldoInsuficiente herda Erro { }
função sacar(v: real) {
    se v > 10 { falhar SaldoInsuficiente("sem saldo"); }
}
tente {
    sacar(20);
} pegue (ex: SaldoInsuficiente) {
    escreva(ex.mensagem);
} pegue (ex) {
    escreva(ex);
} finalmente {
    escreva("fim");
}
"#,
    );
}

#[test]
fn genericos() {
    sem_erros(
        r#"
classe Caixa<T> {
    valor: T;
    construtor(valor: T) { isto.valor = valor; }
    obter(): T { retorna isto.valor; }
}
var c = novo Caixa<inteiro>(5);
var n: inteiro = c.obter();
função maior<T: Comparável>(a: T, b: T): T {
    se a > b { retorna a; }
    retorna b;
}
escreva(maior(3, 4) + n);
"#,
    );
}

#[test]
fn pegue_quando_filtra_e_nao_cobre_os_de_baixo() {
    // com filtro, o `pegue` pode deixar o erro passar: o de baixo segue alcançável
    sem_erros(
        "tente { falhar novo ErroDeValor(\"x\"); } pegue (erro: Erro) quando erro.mensagem == \"y\" { escreva(1); } pegue (erro: ErroDeValor) { escreva(2); }",
    );
    // o filtro vê o erro já com o tipo do `pegue`
    sem_erros(
        "classe E herda Erro { c: inteiro; construtor(c: inteiro) { super.construtor(\"e\"); isto.c = c; } } tente { falhar novo E(3); } pegue (erro: E) quando erro.c > 2 { escreva(erro.c); }",
    );
    tem("tente { } pegue (erro) quando 5 { }", "E2010");
    tem("tente { } pegue (erro) quando naoExiste { }", "E2101");
}

#[test]
fn espalhar_em_construtor_metodo_e_sobrecarga() {
    sem_erros(
        "classe C { v: inteiro[]; construtor(...v: inteiro[]) { isto.v = v; } m(...x: inteiro[]): inteiro { retorna x.tamanho() + isto.v.tamanho(); } }\nvar c = novo C(...[1, 2]);\nescreva(c.m(...c.v));",
    );
    // a sobrecarga variádica aceita a lista espalhada; a de texto não
    sem_erros(
        "classe C { n: inteiro = 0; f(a: texto): inteiro { retorna isto.n; } f(...v: inteiro[]): inteiro { retorna isto.n + 2; } }\nvar c = novo C();\nescreva(c.f(...[1, 2]));",
    );
    tem(
        "classe C { construtor(a: inteiro) { } }\nvar c = novo C(...[1]);",
        "E2007",
    );
}
