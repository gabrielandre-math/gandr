//! `tarefa`, `aguardar` e `paralelo para cada`: a mesma saída, os mesmos
//! erros e o mesmo código de saída com vários núcleos (o terminal, com
//! `GANDR_NUCLEOS=4`, mesmo numa máquina de um núcleo) e numa máquina só
//! (`GANDR_NUCLEOS=1` e o ambiente dos testes, que não libera threads).
#![cfg(not(target_arch = "wasm32"))]

use gandr_cli::{compilar_projeto, executar_projeto, ler_do_disco, nova_vm};
use gandr_vm::Captura;
use std::path::Path;
use std::process::{Command, Stdio};

/// (saída padrão, saída de erro, código de saída) do terminal.
fn terminal(prog: &str, nucleos: &str) -> (String, String, i32) {
    let s = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(["-c", prog])
        .env("NO_COLOR", "1")
        .env("GANDR_NUCLEOS", nucleos)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&s.stdout).into_owned(),
        String::from_utf8_lossy(&s.stderr).into_owned(),
        s.status.code().unwrap_or(-1),
    )
}

/// Saída e código do erro rodando na própria máquina, num ambiente de teste.
fn captura(prog: &str) -> (String, Option<String>) {
    let proj = compilar_projeto(Path::new("teste.gandr"), "teste.gandr", prog, &ler_do_disco)
        .unwrap_or_else(|_| panic!("não compilou:\n{prog}"));
    let cap = Captura::default();
    let saida = cap.saida.clone();
    let mut vm = nova_vm(Box::new(cap));
    let r = executar_projeto(&mut vm, &proj);
    drop(vm);
    let s = saida.borrow().clone();
    (s, r.err().map(|e| e.codigo.to_string()))
}

/// Roda com 4 núcleos, com 1 e na captura; confere que as três dão a mesma
/// saída e devolve a saída padrão.
fn igual_nos_tres(prog: &str) -> String {
    let varios = terminal(prog, "4");
    let um = terminal(prog, "1");
    assert_eq!(varios, um, "4 núcleos e 1 núcleo diferem em:\n{prog}");
    let (cap, _) = captura(prog);
    assert_eq!(cap, varios.0, "a captura difere em:\n{prog}");
    varios.0
}

const FIB: &str = "função fib(n: inteiro): inteiro {
    se n < 2 { retorna n; }
    retorna fib(n - 1) + fib(n - 2);
}
";

#[test]
fn tarefas_devolvem_o_resultado_da_funcao() {
    let prog = format!(
        "{FIB};
var a = tarefa fib(20);
var b = tarefa fib(21);
escreva(\"enquanto isso\");
escreva(aguardar a + aguardar b);
escreva(aguardar a);
"
    );
    assert_eq!(igual_nos_tres(&prog), "enquanto isso\n17711\n6765\n");
}

#[test]
fn paralelo_escreve_na_ordem_do_laco_comum() {
    let prog = format!(
        "{FIB};
paralelo para cada i em 1..=40 {{
    se i % 7 == 0 {{ continua; }}
    escreva(\"${{i}} ${{fib(i % 15)}}\");
}}
paralelo para cada p em [\"a\", \"b\", \"c\"] {{ escreva(p); }}
paralelo para cada c em \"olá\" {{ escreva(c); }}
paralelo para cada (k, v) em {{\"x\": 1, \"y\": 2}} {{ escreva(k, v); }}
paralelo para cada n em conjunto([3, 1, 2]) {{ escreva(n); }}
paralelo para cada i em 10..1 {{ escreva(\"nunca\"); }}
"
    );
    let esperado = {
        let fib = |n: u64| {
            let (mut a, mut b) = (0u64, 1u64);
            for _ in 0..n {
                (a, b) = (b, a + b);
            }
            a
        };
        let mut s = String::new();
        for i in 1..=40u64 {
            if i % 7 != 0 {
                s += &format!("{i} {}\n", fib(i % 15));
            }
        }
        s + "a\nb\nc\no\nl\ná\nx 1\ny 2\n3\n1\n2\n"
    };
    assert_eq!(igual_nos_tres(&prog), esperado);
}

#[test]
fn sustar_devolve_o_primeiro_item_na_ordem() {
    let prog = "var r = paralelo para cada i em 0..1000000 {
    se i * i > 50000 { sustar i; }
};
escreva(r);
var nada = paralelo para cada x em [1, 2, 3] {
    se x > 10 { sustar x; }
};
escreva(nada);
var rot = laço: paralelo para cada x em [4, 9, 16, 25] {
    escreva(\"olhando ${x}\");
    se x > 10 { sustar laço x * 2; }
};
escreva(rot);
";
    assert_eq!(
        igual_nos_tres(prog),
        "224\nnulo\nolhando 4\nolhando 9\nolhando 16\n32\n"
    );
}

#[test]
fn erros_sobem_do_nucleo_como_no_laco_comum() {
    let prog = "paralelo para cada i em 0..200 {
    se i == 13 { escreva(\"antes do erro\"); }
    se i >= 13 { falhar ErroDeValor(\"treze\"); }
}
";
    let (saida, erro, codigo) = terminal(prog, "4");
    assert_eq!(saida, "antes do erro\n");
    assert!(erro.contains("E3050") && erro.contains("treze"), "{erro}");
    assert_eq!(codigo, terminal(prog, "1").2);
    assert_eq!(
        captura(prog),
        ("antes do erro\n".into(), Some("E3050".into()))
    );

    let prog = "função falha(): inteiro {
    falhar ErroDeValor(\"deu ruim\");
}
tente {
    var r = aguardar tarefa falha();
    escreva(r);
} pegue (erro: ErroDeValor) {
    escreva(\"peguei: ${erro.mensagem}\");
}
";
    assert_eq!(igual_nos_tres(prog), "peguei: deu ruim\n");
}

#[test]
fn a_funcao_trabalha_sobre_copias() {
    let prog = "var dados = [1, 2, 3];
var contador = 0;
função mexe(v: inteiro[]): inteiro {
    v.adicionar(99);
    contador = contador + 1;
    retorna v.tamanho() + contador;
}
var t = tarefa mexe(dados);
dados.adicionar(4);
escreva(aguardar t);
escreva(dados, contador);
";
    assert_eq!(igual_nos_tres(prog), "5\n[1, 2, 3, 4] 0\n");
}

#[test]
fn classes_objetos_e_funcoes_atravessam() {
    let prog = "classe Ponto {
    x: inteiro;
    y: inteiro;
    construtor(x: inteiro, y: inteiro) { isto.x = x; isto.y = y; }
    soma(): inteiro { retorna isto.x + isto.y; }
    operador ==(o: Ponto): lógico { retorna isto.x == o.x e isto.y == o.y; }
    dispersão(): inteiro { retorna isto.x * 31 + isto.y; }
}
classe Ponto3 herda Ponto {
    z: inteiro = 7;
    @sobrescreve
    soma(): inteiro { retorna super.soma() + isto.z; }
}
const BASE = 100;
função criar(n: inteiro): Ponto {
    retorna novo Ponto3(n, BASE);
}
função somaTudo(c: conjunto<Ponto>, f: função(inteiro): inteiro): inteiro {
    var s = 0;
    para cada p em c { s = s + f(p.soma()); }
    retorna s;
}
var p = aguardar tarefa criar(5);
escreva(p.soma(), p é Ponto, p é Ponto3);
var c = conjunto([novo Ponto(1, 2), novo Ponto(1, 2), novo Ponto(3, 4)]);
var dobro = (x: inteiro) => x * 2;
escreva(aguardar tarefa somaTudo(c, dobro));
var d = aguardar tarefa criar(1);
var m: dicionário<Ponto, texto> = {};
m[novo Ponto3(1, 100)] = \"igual\";
escreva(m.contém(d));
";
    assert_eq!(
        igual_nos_tres(prog),
        "112 verdadeiro verdadeiro\n20\nverdadeiro\n"
    );
}

#[test]
fn tarefas_nao_aguardadas_escrevem_no_fim() {
    let prog = "função fala(n: inteiro): inteiro {
    escreva(\"tarefa ${n}\");
    retorna n;
}
var _a = tarefa fala(1);
var b = tarefa fala(2);
escreva(\"antes\");
escreva(aguardar b);
var _c = tarefa fala(3);
escreva(\"fim\");
";
    assert_eq!(
        igual_nos_tres(prog),
        "antes\ntarefa 2\n2\nfim\ntarefa 1\ntarefa 3\n"
    );
}

#[test]
fn tarefa_dentro_de_tarefa_e_estrutura_longa() {
    let prog = format!(
        "{FIB};
classe Nó {{
    valor: inteiro;
    próximo: Nó? = nulo;
    construtor(v: inteiro) {{ isto.valor = v; }}
}}
função dupla(n: inteiro): inteiro {{
    var t = tarefa fib(n);
    retorna aguardar t * 2;
}}
função contar(n: Nó?): inteiro {{
    var k = 0;
    var atual = n;
    enquanto atual != nulo {{
        k = k + 1;
        atual = atual.próximo;
    }}
    retorna k;
}}
escreva(aguardar tarefa dupla(15));
var cabeça: Nó? = nulo;
para i de 1 até 100000 {{
    var novo_nó = novo Nó(i);
    novo_nó.próximo = cabeça;
    cabeça = novo_nó;
}}
escreva(aguardar tarefa contar(cabeça));
"
    );
    assert_eq!(igual_nos_tres(&prog), "1220\n100000\n");
}

#[test]
fn valor_sem_copia_da_erro_claro() {
    let prog = format!(
        "{FIB};
função espera(t: Tarefa<inteiro>): inteiro {{
    retorna aguardar t;
}}
var t = tarefa fib(5);
var u = tarefa espera(t);
escreva(aguardar u);
"
    );
    let (_, erro, codigo) = terminal(&prog, "4");
    assert!(erro.contains("E3130"), "{erro}");
    assert_ne!(codigo, 0);
    assert_eq!(captura(&prog).1.as_deref(), Some("E3130"));
}

#[test]
fn o_compilador_recusa_o_que_nao_paraleliza() {
    for (prog, codigo) in [
        ("var soma = 0;\nparalelo para cada x em [1, 2] {\n    soma = soma + x;\n}\n", "E2210"),
        ("var v = [1];\nparalelo para cada x em [1, 2] {\n    v.adicionar(x);\n}\n", "E2210"),
        (
            "função f(): inteiro {\n    paralelo para cada x em [1, 2] {\n        retorna x;\n    }\n    retorna 0;\n}\nescreva(f());\n",
            "E2211",
        ),
        (
            "classe P {\n    x: inteiro = 0;\n}\nvar ps = [novo P()];\nparalelo para cada p em ps {\n    p.x = 1;\n}\n",
            "E2210",
        ),
        ("var m = [[1], [2]];\nparalelo para cada v em m {\n    v.adicionar(3);\n}\n", "E2210"),
        ("var t = tarefa 2 + 3;\n", "E2212"),
        ("var r = aguardar 10;\n", "E2212"),
    ] {
        let (_, erro, codigo_saida) = terminal(prog, "4");
        assert!(erro.contains(codigo), "{prog}\n{erro}");
        assert_ne!(codigo_saida, 0);
    }
}
