//! Robustez da máquina: limites de memória e de tempo, pilha do Rust,
//! liberação de estruturas longas e o coletor de ciclos.

use gandr_cli::{compilar, executar, nova_vm};
use gandr_vm::{Captura, ErroExec, Vm};
use std::time::{Duration, Instant};

/// Compila `texto` e devolve a máquina pronta, a saída e o programa.
fn preparar(
    texto: &str,
) -> (
    Vm,
    std::rc::Rc<std::cell::RefCell<String>>,
    gandr_cli::Compilado,
) {
    let c = compilar(texto).unwrap_or_else(|d| panic!("não compilou: {d:?}"));
    let cap = Captura::default();
    let saida = cap.saida.clone();
    (nova_vm(Box::new(cap)), saida, c)
}

fn rodar_com(texto: &str, ajustar: impl FnOnce(&mut Vm)) -> (String, Result<(), ErroExec>) {
    let (mut vm, saida, c) = preparar(texto);
    ajustar(&mut vm);
    let r = executar(&mut vm, &c).map(|_| ());
    drop(vm);
    let s = saida.borrow().clone();
    (s, r)
}

#[test]
fn limite_de_memoria_para_o_programa() {
    let prog =
        "var v: texto[] = [];\nenquanto verdadeiro { v.adicionar(\"abcdefghij\".repetir(10)); }\n";
    let (_, r) = rodar_com(prog, |vm| vm.limite_memoria = Some(8 * 1024 * 1024));
    let e = r.expect_err("devia parar no limite de memória");
    assert_eq!(e.codigo, "E3023", "{}", e.mensagem);
    assert!(
        e.mensagem.contains("limite de memória (8,0 MiB"),
        "{}",
        e.mensagem
    );
}

#[test]
fn memoria_liberada_nao_conta_para_o_limite() {
    // Cada volta cria e solta um vetor de 1000 textos: o uso não cresce.
    let prog = "para i em 1..=2000 {\n    var v: texto[] = [];\n    para j em 1..=1000 { v.adicionar(\"x\".repetir(20)); }\n}\nescreva(\"fim\");\n";
    let (s, r) = rodar_com(prog, |vm| vm.limite_memoria = Some(4 * 1024 * 1024));
    assert!(r.is_ok(), "{:?}", r.err().map(|e| e.mensagem));
    assert_eq!(s, "fim\n");
}

#[test]
fn limite_de_tempo_para_laco_infinito() {
    let inicio = Instant::now();
    let (_, r) = rodar_com("var i = 0;\nenquanto verdadeiro { i += 1; }\n", |vm| {
        vm.limite_tempo = Some(Duration::from_millis(200))
    });
    let e = r.expect_err("devia parar no limite de tempo");
    assert_eq!(e.codigo, "E3024");
    assert!(e.mensagem.contains("200 ms"), "{}", e.mensagem);
    assert!(inicio.elapsed() < Duration::from_secs(5));
}

#[test]
fn dormir_respeita_o_limite_de_tempo() {
    let inicio = Instant::now();
    let (s, r) = rodar_com(
        "importar tempo;\nescreva(\"antes\");\ntempo.dormir(100000);\nescreva(\"depois\");\n",
        |vm| vm.limite_tempo = Some(Duration::from_millis(300)),
    );
    assert_eq!(r.expect_err("devia parar").codigo, "E3024");
    assert_eq!(s, "antes\n");
    assert!(
        inicio.elapsed() < Duration::from_secs(3),
        "dormir esperou {:?}",
        inicio.elapsed()
    );
}

#[test]
fn limites_nao_sao_tratados_por_tente() {
    let prog = "tente {\n    var i = 0;\n    enquanto verdadeiro { i += 1; }\n} pegue (erro: Erro) {\n    escreva(\"tratado\");\n}\n";
    let (s, r) = rodar_com(prog, |vm| {
        vm.limite_tempo = Some(Duration::from_millis(100))
    });
    assert_eq!(r.expect_err("devia parar").codigo, "E3024");
    assert_eq!(s, "");
}

#[test]
fn recursao_pela_biblioteca_nao_estoura_a_pilha_do_rust() {
    // f chama mapear, que chama f: cada nível usa a pilha do Rust.
    let prog = "função f(n: inteiro): inteiro {\n    se n == 0 { retorna 0; }\n    retorna [n].mapear(função(x: inteiro): inteiro { retorna f(x - 1) + 1; })[0];\n}\nescreva(f(100000));\n";
    let (_, r) = rodar_com(prog, |_| {});
    let e = r.expect_err("devia dar estouro de pilha");
    assert_eq!(e.codigo, "E3020", "{}", e.mensagem);
}

#[test]
fn paratexto_recursivo_nao_estoura_a_pilha_do_rust() {
    let prog = "classe Eco {\n    paraTexto(): texto { retorna \"eco \" + texto(isto); }\n}\nescreva(novo Eco());\n";
    let (_, r) = rodar_com(prog, |_| {});
    assert_eq!(r.expect_err("devia dar estouro de pilha").codigo, "E3020");
}

#[test]
fn lista_ligada_longa_e_liberada_sem_estourar() {
    let prog = "classe No {\n    valor: inteiro;\n    prox: No?;\n    construtor(v: inteiro, p: No?) { isto.valor = v; isto.prox = p; }\n}\nvar l: No? = nulo;\npara i em 1..=300000 { l = novo No(i, l); }\nescreva(l!.valor);\nl = nulo;\nescreva(\"liberou\");\n";
    let (s, r) = rodar_com(prog, |_| {});
    assert!(r.is_ok(), "{:?}", r.err().map(|e| e.mensagem));
    assert_eq!(s, "300000\nliberou\n");
    // E sem soltar: a máquina libera no fim.
    let prog2 = prog.replace("l = nulo\n", "");
    let (s, r) = rodar_com(&prog2, |_| {});
    assert!(r.is_ok());
    assert_eq!(s, "300000\nliberou\n");
}

#[test]
fn vetores_aninhados_fundos_sao_liberados() {
    let prog = "var v: qualquer = [];\npara i em 1..=200000 { v = [v]; }\nescreva(\"ok\");\n";
    let (s, r) = rodar_com(prog, |_| {});
    assert!(r.is_ok());
    assert_eq!(s, "ok\n");
}

#[test]
fn vetor_enorme_e_recusado_antes_de_alocar() {
    let (_, r) = rodar_com(
        "var v = vetor(50000000, 0);\nescreva(v.tamanho());\n",
        |vm| vm.limite_memoria = Some(64 * 1024 * 1024),
    );
    assert_eq!(r.expect_err("devia recusar").codigo, "E3023");
}

const PARES: &str = "classe No {\n    outro: No? = nulo;\n    valor: inteiro = 0;\n}\nvar i = 0;\nenquanto i < 300000 {\n    var a = novo No();\n    var b = novo No();\n    a.outro = b;\n    LIGAR;\n    i += 1;\n}\nescreva(\"fim\");\n";

/// Roda os 300 mil pares e devolve o pico de memória visto pela máquina.
fn pico_dos_pares(ligar: &str) -> usize {
    let prog = PARES.replace("LIGAR", ligar);
    let (mut vm, saida, c) = preparar(&prog);
    vm.limite_memoria = Some(64 * 1024 * 1024);
    let r = executar(&mut vm, &c);
    assert!(r.is_ok(), "{:?}", r.err().map(|e| e.mensagem));
    assert_eq!(*saida.borrow(), "fim\n");
    vm.pico_memoria
}

#[test]
fn trezentos_mil_pares_ciclicos_nao_fazem_a_memoria_crescer() {
    let com_ciclo = pico_dos_pares("b.outro = a");
    let sem_ciclo = pico_dos_pares("b.valor = 1");
    // Sem coletor, 600 mil objetos presos passariam de 50 MiB.
    assert!(
        com_ciclo < sem_ciclo + 4 * 1024 * 1024,
        "com ciclos: {com_ciclo} bytes; sem ciclos: {sem_ciclo} bytes"
    );
}

#[test]
fn coletor_avisa_o_observador() {
    use gandr_vm::{Coleta, Controle, Observador};
    use std::cell::RefCell;
    use std::rc::Rc;
    struct Conta(Rc<RefCell<Vec<usize>>>);
    impl Observador for Conta {
        fn passo(&mut self, _vm: &Vm, _t: gandr_diagnosticos::Span) -> Controle {
            Controle::Continuar
        }
        fn coleta(&mut self, _vm: &Vm, c: &Coleta) {
            self.0.borrow_mut().push(c.liberados);
        }
    }
    let vistos = Rc::new(RefCell::new(Vec::new()));
    let prog = "classe No {\n    outro: No? = nulo;\n}\nfunção par() {\n    var a = novo No();\n    var b = novo No();\n    a.outro = b;\n    b.outro = a;\n}\npar();\nescreva(coletarCiclos());\n";
    let v = vistos.clone();
    let (s, r) = rodar_com(prog, move |vm| vm.observador = Some(Box::new(Conta(v))));
    assert!(r.is_ok());
    assert_eq!(s, "2\n");
    assert_eq!(*vistos.borrow(), vec![2]);
}

#[test]
fn defeito_interno_aparece_em_portugues() {
    let saida = std::process::Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg("--interno-defeito")
        .env_remove("GANDR_DETALHES")
        .output()
        .expect("rodar o gandr");
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert_eq!(saida.status.code(), Some(70), "{erro}");
    assert!(
        erro.contains("erro[E3099]: erro interno do Gandr"),
        "{erro}"
    );
    assert!(
        erro.contains("defeito do Gandr, não do seu programa"),
        "{erro}"
    );
    assert!(!erro.contains("panicked"), "{erro}");
    assert!(!erro.contains("defeito provocado"), "{erro}");
}

#[test]
fn erro_do_sistema_aparece_em_portugues() {
    let saida = std::process::Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg("/caminho/que/nao/existe.gandr")
        .output()
        .expect("rodar o gandr");
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(erro.contains("não existe"), "{erro}");
    assert!(!erro.contains("No such file"), "{erro}");
}

/// Roda `texto` num ambiente isolado (o do corretor quando `sem_arquivos`).
fn rodar_isolado(texto: &str, sem_arquivos: bool) -> (String, Result<(), ErroExec>, Duration) {
    let c = compilar(texto).unwrap_or_else(|d| panic!("não compilou: {d:?}"));
    let cap = Captura::default();
    let saida = cap.saida.clone();
    let amb = if sem_arquivos {
        gandr_vm::Isolado::sem_arquivos(cap)
    } else {
        gandr_vm::Isolado::novo(cap)
    };
    let mut vm = nova_vm(Box::new(amb));
    vm.limite_tempo = Some(Duration::from_millis(500));
    let inicio = Instant::now();
    let r = executar(&mut vm, &c).map(|_| ());
    let dt = inicio.elapsed();
    drop(vm);
    let s = saida.borrow().clone();
    (s, r, dt)
}

#[test]
fn ambiente_isolado_guarda_arquivos_em_memoria() {
    let prog = "importar arquivos;\narquivos.escrever(\"gandr_isolado_nao_deve_existir.txt\", \"oi\");\nescreva(arquivos.ler(\"gandr_isolado_nao_deve_existir.txt\"));\n";
    let (s, r, _) = rodar_isolado(prog, false);
    assert!(r.is_ok(), "{:?}", r.err().map(|e| e.mensagem));
    assert_eq!(s, "oi\n");
    assert!(!std::path::Path::new("gandr_isolado_nao_deve_existir.txt").exists());
}

#[test]
fn ambiente_do_corretor_recusa_arquivos_e_variaveis() {
    let (_, r, _) = rodar_isolado(
        "importar arquivos;\nescreva(arquivos.existe(\"x\"));\n",
        true,
    );
    assert_eq!(r.expect_err("devia recusar").codigo, "E3064");
    let (s, r, _) = rodar_isolado(
        "importar sistema;\nescreva(sistema.variável(\"PATH\"));\n",
        true,
    );
    assert!(r.is_ok());
    assert_eq!(s, "nulo\n");
}

#[test]
fn ambiente_isolado_nao_dorme_de_verdade_e_respeita_o_limite() {
    let (s, r, dt) = rodar_isolado(
        "importar tempo;\ntempo.dormir(200);\nescreva(\"acordou\");\ntempo.dormir(100000);\nescreva(\"nunca\");\n",
        true,
    );
    assert_eq!(s, "acordou\n");
    assert_eq!(r.expect_err("devia parar no limite").codigo, "E3024");
    assert!(dt < Duration::from_millis(400), "esperou {dt:?}");
}

#[test]
fn ambiente_isolado_sorteia_sempre_a_mesma_sequencia() {
    let prog = "importar aleatório;\nescreva(aleatório.inteiro(1, 1000000));\n";
    let (a, _, _) = rodar_isolado(prog, true);
    let (b, _, _) = rodar_isolado(prog, true);
    assert_eq!(a, b);
}

const CLASSE_COLIDE: &str = "#nível poo
classe Chave {
    n: inteiro;
    construtor(n: inteiro) { isto.n = n; }
    operador ==(o: Chave): lógico { retorna isto.n == o.n; }
    dispersão(): inteiro { retorna isto.n % 3; }
}
";

#[test]
fn dispersao_com_colisoes_remove_e_acha_todos() {
    // 300 objetos em só 3 dispersões; remove os pares e confere o resto.
    let prog = format!(
        "{CLASSE_COLIDE};
var c = conjunto([novo Chave(0)]);
para i em 0..300 {{ c.adicionar(novo Chave(i)); }}
para i em 0..300 {{ c.adicionar(novo Chave(i)); }}
escreva(c.tamanho());
para i em 0..300 {{ se i % 2 == 0 {{ c.remover(novo Chave(i)); }} }}
var achados = 0;
para i em 0..300 {{ se novo Chave(i) em c {{ achados = achados + 1; }} }}
escreva(c.tamanho(), achados, novo Chave(299) em c, novo Chave(298) em c);
var d: dicionário<Chave, inteiro> = {{}};
para i em 0..90 {{ d[novo Chave(i)] = i; }}
para i em 0..90 {{ d[novo Chave(i)] = d[novo Chave(i)] * 2; }}
d.remover(novo Chave(0));
escreva(d.tamanho(), d[novo Chave(89)], d.obter(novo Chave(0), -1));
"
    );
    let (s, r) = rodar_com(&prog, |_| {});
    r.expect("devia rodar");
    assert_eq!(s, "300\n150 150 verdadeiro falso\n89 178 -1\n");
}

/// Duas máquinas na mesma linha (o terminal e o programa no editor web):
/// a coleta de uma passa pelos objetos da outra que alguém segura, e isso
/// não pode deixá-los marcados para a coleta da dona.
#[test]
fn coleta_de_outra_maquina_nao_vale_para_a_dona() {
    let prog = "classe Caixa { v: inteiro; construtor(v: inteiro) { isto.v = v; } }
classe Par { c: Caixa; construtor(c: Caixa) { isto.c = c; } }
var p = novo Par(novo Caixa(7));
funcao ler(): inteiro {
    p.c = novo Caixa(8);
    var s = 0;
    para i de 1 ate 5000 { var g = novo Caixa(-1); s = s + g.v; }
    retorna p.c.v + s + 5000;
}
";
    let (mut a, _, c) = preparar(prog);
    executar(&mut a, &c).unwrap();
    let global = |vm: &Vm, nome: &str| {
        let i = vm
            .nomes_globais
            .iter()
            .position(|n| n.as_deref() == Some(nome))
            .unwrap();
        vm.globais[i].clone()
    };
    let p = global(&a, "p");
    let ler = global(&a, "ler");
    gandr_vm::monte::coletar_sempre(true);
    {
        let _segura = gandr_vm::monte::Segura::novo(vec![p]);
        let (s, r) = rodar_com(
            "classe L { n: inteiro; construtor(n: inteiro) { isto.n = n; } }
var s = 0;
para i de 1 ate 3000 { var l = novo L(i); s = s + l.n; }
escreva(s);",
            |_| {},
        );
        r.unwrap();
        assert_eq!(s, "4501500\n");
    }
    let v = a.chamar(&ler, &[]);
    gandr_vm::monte::coletar_sempre(false);
    assert!(matches!(v, Ok(gandr_vm::Valor::Inteiro(8))), "{v:?}");
}

/// Funções do programa chamadas por nativas num laço longo (mapear,
/// reduzir, paraCada, agruparPor, ordenarPor, o paralelo na própria máquina)
/// criam muito lixo: o monte coleta no meio, e a memória fica limitada.
#[test]
fn lixo_dentro_das_nativas_e_coletado() {
    let classe = "classe Caixa { v: inteiro; prox: Caixa? = nulo; construtor(v: inteiro) { isto.v = v; } }
funcao lixo(x: inteiro): inteiro {
    var t = 0;
    para j de 1 ate 40 { var g = novo Caixa(j); g.prox = novo Caixa(x); g.prox!.prox = g; t = t + g.v; }
    retorna t - 820;
}
var nums: inteiro[] = [];
para i de 1 ate 6000 { nums.adicionar(i); }
";
    let casos = [
        (
            "var cs = nums.mapear(funcao(x: inteiro): Caixa { retorna novo Caixa(x + lixo(x)); });\nvar s = 0;\npara cada c em cs { s = s + c.v; }\nescreva(s);",
            "18003000\n",
        ),
        (
            "var c = nums.reduzir(funcao(a: Caixa, x: inteiro): Caixa { retorna novo Caixa(a.v + x + lixo(x)); }, novo Caixa(0));\nescreva(c.v);",
            "18003000\n",
        ),
        (
            "var s = 0;\nnums.paraCada(funcao(x: inteiro) { s = s + x + lixo(x); });\nescreva(s);",
            "18003000\n",
        ),
        (
            "var g = nums.agruparPor(funcao(x: inteiro): inteiro { retorna (x + lixo(x)) % 3; });\nescreva(tamanho(g[0]), tamanho(g[1]));",
            "2000 2000\n",
        ),
        (
            "nums.ordenarPor(funcao(x: inteiro): inteiro { retorna -x + lixo(x); });\nescreva(nums[0], nums[5999]);",
            "6000 1\n",
        ),
        (
            "paralelo para cada x em nums { se lixo(x) != 0 { escreva(\"errado\"); } }\nescreva(\"fim\");",
            "fim\n",
        ),
    ];
    for (corpo, esperado) in casos {
        let prog = format!("{classe}{corpo}\n");
        // 6000 voltas criam 480 mil objetos: sem coletar, passa de 16 MiB
        let (s, r) = rodar_com(&prog, |vm| vm.limite_memoria = Some(16 * 1024 * 1024));
        if let Err(e) = r {
            panic!("{} {}\n{prog}", e.codigo, e.mensagem);
        }
        assert_eq!(s, esperado, "{prog}");
    }
}
