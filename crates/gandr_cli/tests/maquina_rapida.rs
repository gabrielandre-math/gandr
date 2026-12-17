//! O código rápido da máquina (superinstruções e caches inline) dá
//! exatamente o mesmo resultado que o bytecode original executado instrução
//! por instrução (`Vm::modo_referencia`): a mesma saída, o mesmo erro no
//! mesmo trecho, os mesmos contadores de `--medir` e `contar operações`, e o
//! limite de passos parando no mesmo ponto.

use gandr_cli::{compilar, compilar_projeto, executar, executar_projeto, ler_do_disco, nova_vm};
use gandr_vm::{Captura, Contadores};
use std::path::{Path, PathBuf};

/// Código, mensagem e trecho (início, fim) de um erro.
type Erro = (String, String, Option<(u32, u32)>);

#[derive(Debug, PartialEq)]
struct Rodada {
    saida: String,
    erro: Option<Erro>,
    contadores: Contadores,
    passos: u64,
}

fn rodar(texto: &str, referencia: bool, limite: Option<u64>) -> Rodada {
    let c = compilar(texto).unwrap_or_else(|d| panic!("não compilou: {d:?}\n{texto}"));
    let cap = Captura::default();
    let saida = cap.saida.clone();
    let mut vm = nova_vm(Box::new(cap));
    vm.modo_referencia = referencia;
    vm.limite_passos = limite;
    let r = executar(&mut vm, &c);
    let erro = r.err().map(|e| {
        (
            e.codigo.to_string(),
            e.mensagem.clone(),
            e.span.map(|s| (s.inicio, s.fim)),
        )
    });
    let contadores = vm.contadores;
    let passos = vm.passos;
    drop(vm);
    let saida = sem_tempo(&saida.borrow());
    Rodada {
        saida,
        erro,
        contadores,
        passos,
    }
}

/// Tira o tempo das linhas de `medir`, que muda de uma execução para outra.
fn sem_tempo(texto: &str) -> String {
    texto
        .lines()
        .map(
            |l| match l.strip_prefix("Medição:").and_then(|r| r.rsplit_once(", ")) {
                Some((antes, _)) => format!("Medição:{antes}"),
                None => l.to_string(),
            },
        )
        .collect::<Vec<_>>()
        .join("\n")
}

/// Confere o programa sem limite e com o limite de passos em cada ponto
/// (ou numa amostra, se o programa for longo).
fn conferir(texto: &str) {
    let rapido = rodar(texto, false, None);
    let original = rodar(texto, true, None);
    assert_eq!(rapido, original, "\n{texto}");
    let total = original.contadores.passos;
    let passo = if total <= 3000 { 1 } else { total / 150 };
    let mut limite = 1;
    while limite <= total + 1 {
        let a = rodar(texto, false, Some(limite));
        let b = rodar(texto, true, Some(limite));
        assert_eq!(a, b, "limite {limite}\n{texto}");
        limite += passo;
    }
}

#[test]
fn contas_com_locais_e_constantes() {
    conferir(
        "função f(n: inteiro): inteiro {
            var a = 0;
            var b = 1;
            var i = 0;
            enquanto i < n {
                var t = a + b;
                a = b;
                b = t % 1000003;
                i += 1;
            }
            var x = n * 3 - 7;
            x = x / 2;
            x = x & 255 | 16 ^ 3;
            retorna a + b + x;
        }
        escreva(f(50), f(0), f(1));",
    );
}

#[test]
fn reais_e_mistos() {
    conferir(
        "função g(r: real, n: inteiro): real {
            var s = 0.0;
            var i = 0;
            enquanto i < n {
                s = s + r * 2;
                s = s - i;
                s = s / 1.5;
                i += 1;
            }
            retorna s;
        }
        escreva(g(1.25, 20));
        var h = 3.5;
        h = h * 2;
        escreva(h, 7 / 2, 1.0 / 3);",
    );
}

#[test]
fn estouro_e_divisao_por_zero_dentro_do_grupo() {
    conferir(
        "função f(a: inteiro, b: inteiro): inteiro {
            var c = a * b;
            retorna c;
        }
        escreva(f(3, 4));
        escreva(f(9223372036854775807, 2));",
    );
    conferir(
        "var z = 0;
        para i de 1 até 5 {
            escreva(10 % (z + i - 3));
        }",
    );
    conferir(
        "função f(): inteiro {
            var i = 9223372036854775806;
            enquanto verdadeiro { i += 1; }
            retorna i;
        }
        escreva(f());",
    );
    conferir(
        "var t = 0;
        tente {
            var x = 1;
            var y = 0;
            t = x / y;
        } pegue (erro: Erro) {
            escreva(\"pegou:\", erro.mensagem);
        }
        escreva(t);",
    );
}

#[test]
fn comparacoes_e_saltos_com_outros_tipos() {
    conferir(
        "função f(a: qualquer, b: qualquer): texto {
            se a < b { retorna \"menor\"; }
            se a == b { retorna \"igual\"; }
            retorna \"maior\";
        }
        escreva(f(1, 2), f(2, 2), f(3, 2), f(\"a\", \"b\"), f(1.5, 1), f(2, 2.0));
        var n = 0;
        para i de 1 até 30 {
            se i % 3 == 0 e i != 9 { n += i; }
            se i >= 25 { n -= 1; }
        }
        escreva(n);
        escreva(f(nulo, 1));",
    );
}

#[test]
fn indices_de_vetor() {
    conferir(
        "função soma(v: inteiro[]): inteiro {
            var s = 0;
            var i = 0;
            enquanto i <= tamanho(v) {
                s = s + v[i];
                i += 1;
            }
            retorna s;
        }
        escreva(soma([1, 2, 3]));",
    );
    conferir(
        "função f(v: qualquer, i: qualquer): qualquer {
            retorna v[i];
        }
        escreva(f([10, 20, 30], 1), f({\"a\": 1}, \"a\"), f(\"olá\", 2), f([1], -1));",
    );
}

#[test]
fn guardar_em_vetor_e_dicionario() {
    conferir(
        "função f(v: qualquer, i: qualquer, x: qualquer) {
            v[i] = x;
        }
        var v = [1, 2, 3];
        f(v, 0, [9]);
        f(v, 2, \"a\");
        var d: dicionário<texto, inteiro> = {};
        f(d, \"k\", 5);
        escreva(v, d);
        tente {
            f(v, -1, 0);
        } pegue (erro: Erro) {
            escreva(erro.mensagem);
        }
        f(v, 3, 0);",
    );
}

#[test]
fn lacos_numericos() {
    conferir(
        "var s = 0;
        para i de 1 até 100 { s = s + i; }
        para i de 10 até 1 passo -3 { s = s - i; }
        para i de 9223372036854775800 até 9223372036854775807 { s = s + 1; }
        para i de 1 até 0 { s = s + 1000; }
        escreva(s);",
    );
    conferir(
        "função f(n: inteiro): inteiro {
            var t = 0;
            para i de 0 até n {
                para j de i até n passo 2 { t = t + j - i; }
            }
            retorna t;
        }
        escreva(f(30));",
    );
}

#[test]
fn coletor_de_ciclos_no_mesmo_momento() {
    conferir(
        "#nível poo
        classe Nó {
            valor: inteiro;
            próximo: Nó? = nulo;
            construtor(v: inteiro) { isto.valor = v; }
        }
        var soma = 0;
        para i de 1 até 6000 {
            var a = novo Nó(i);
            var b = novo Nó(-i);
            a.próximo = b;
            b.próximo = a;
            soma = soma + a.valor;
        }
        escreva(soma, coletarCiclos());",
    );
}

#[test]
fn contar_operacoes_igual() {
    conferir(
        "função bolha(v: inteiro[]) {
            var n = tamanho(v);
            para i de 0 até n - 2 {
                para j de 0 até n - 2 - i {
                    se v[j] > v[j + 1] {
                        v[j], v[j + 1] = v[j + 1], v[j];
                    }
                }
            }
        }
        contar operações(n) para n em [4, 8, 12] {
            var v: inteiro[] = [];
            para k de 0 até n - 1 { v.adicionar((k * 7) % n); }
            bolha(v);
        }
        var m = medir { bolha([9, 3, 7, 1, 8, 2, 6, 4, 5, 0]); };
        escreva(m);",
    );
}

fn programas(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut entradas: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            if p.file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('_'))
            {
                continue;
            }
            programas(&p, saida);
        } else if p.extension().is_some_and(|e| e == "gandr") {
            saida.push(p);
        }
    }
}

/// Todos os programas de conformidade (e os de `benchmarks/`, menores
/// aqui) dão o mesmo resultado nas duas formas.
#[test]
fn conformidade_igual_no_codigo_rapido() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    let mut lista = Vec::new();
    programas(&raiz, &mut lista);
    let mut diferentes = Vec::new();
    for p in &lista {
        let texto = std::fs::read_to_string(p).unwrap().replace("\r\n", "\n");
        let passos = texto
            .lines()
            .next()
            .and_then(|l| l.trim().strip_prefix("// passos:"))
            .and_then(|n| n.trim().parse().ok())
            .unwrap_or(20_000_000);
        let entrada = std::fs::read_to_string(p.with_extension("entrada")).unwrap_or_default();
        let nome = p.to_string_lossy().to_string();
        let Ok(proj) = compilar_projeto(p, &nome, &texto, &ler_do_disco) else {
            continue;
        };
        let rodada = |referencia: bool| {
            let cap = Captura::com_entrada(&entrada);
            let saida = cap.saida.clone();
            let mut vm = nova_vm(Box::new(gandr_vm::Isolado::novo(cap)));
            vm.modo_referencia = referencia;
            vm.limite_passos = Some(passos);
            let r = executar_projeto(&mut vm, &proj);
            let erro = r.err().map(|e| (e.codigo, e.mensagem, e.span, e.pilha));
            let c = vm.contadores;
            drop(vm);
            let s = saida.borrow().clone();
            (s, erro, c)
        };
        let a = rodada(false);
        let b = rodada(true);
        if a != b {
            diferentes.push(format!(
                "{}:\n  rápido: {a:?}\n  original: {b:?}",
                p.display()
            ));
        }
    }
    assert!(diferentes.is_empty(), "{}", diferentes.join("\n"));
}

// ----- caches inline de campos e métodos -----------------------------------

#[test]
fn cache_de_campo_com_posicoes_diferentes_no_mesmo_ponto() {
    // `isto.nome` e `isto.vezes` dentro das mesclas veem quatro classes,
    // com os campos em posições diferentes: mais classes do que entradas
    // no cache, que vai sendo trocado
    conferir(
        "#nível poo
        mescla Nomeável {
            nome: texto = \"sem nome\";
            renomear(n: texto) { isto.nome = n; }
            lerNome(): texto { retorna isto.nome; }
        }
        mescla Contável {
            vezes: inteiro = 0;
            contar(): inteiro { isto.vezes += 1; retorna isto.vezes; }
        }
        classe Base { a: inteiro = 1;
                      b: inteiro = 2; }
        classe Item mescla Nomeável, Contável { }
        classe Peça herda Base mescla Contável, Nomeável { c: real = 0.5; }
        classe Caixa herda Base mescla Nomeável { }
        classe Pacote mescla Contável { }
        var item = novo Item();
        var peça = novo Peça();
        var caixa = novo Caixa();
        var pacote = novo Pacote();
        var t = 0;
        para i de 1 até 4 {
            item.renomear(\"item ${i}\");
            peça.renomear(\"peça ${i}\");
            caixa.renomear(\"caixa ${i}\");
            t = t + item.contar() + peça.contar() + pacote.contar();
            escreva(item.lerNome(), peça.lerNome(), caixa.lerNome(), peça.a, caixa.b);
        }
        escreva(t, item.nome, peça.vezes, pacote.vezes);",
    );
}

#[test]
fn cache_de_campo_com_heranca_e_campo_opcional() {
    conferir(
        "#nível poo
        classe Animal {
            nome: texto;
            dono: texto? = nulo;
            construtor(n: texto) { isto.nome = n; }
            falar(): texto { retorna isto.nome + \" faz barulho\"; }
        }
        classe Cão herda Animal {
            raça: texto = \"vira-lata\";
            construtor(n: texto) { super.construtor(n); }
            @sobrescreve
            falar(): texto { retorna isto.nome + \" late\"; }
        }
        classe Filhote herda Cão {
            construtor(n: texto) { super.construtor(n); }
            obter idade: inteiro { retorna 1; }
        }
        var bichos: Animal[] = [novo Animal(\"gato\"), novo Cão(\"rex\"), novo Filhote(\"bob\")];
        para volta de 1 até 3 {
            para b em bichos {
                escreva(b.falar(), b.nome, b.dono ?? \"sem dono\");
                b.dono = \"ana\";
                escreva(b.dono);
                b.dono = nulo;
                escreva(b.dono == nulo);
            }
        }
        var f: Filhote = novo Filhote(\"lili\");
        escreva(f.idade, f.raça);",
    );
}

#[test]
fn cache_nao_passa_por_cima_de_acessores_e_variantes() {
    conferir(
        "#nível poo
        classe Temperatura {
            privado _c: real = 0;
            obter celsius: real { retorna isto._c; }
            definir celsius(v: real) {
                se v < -273.15 { falhar novo ErroDeValor(\"abaixo do zero absoluto\"); }
                isto._c = v;
            }
        }
        // a filha troca o campo da mãe por acessores: o mesmo ponto vê
        // um campo e um acessor
        classe Base { v: inteiro = 1; }
        classe Sub herda Base {
            obter v: inteiro { retorna 100; }
            definir v(x: inteiro) { escreva(\"definir\", x); }
        }
        função ler(b: Base): inteiro { retorna b.v; }
        função pôr(b: Base, x: inteiro) { b.v = x; }
        para b em [novo Base(), novo Sub(), novo Base(), novo Sub()] {
            pôr(b, 5);
            escreva(ler(b));
        }
        função raio(f: Forma): real {
            se f é Círculo { retorna f.raio; }
            se f é Quadrado { retorna f.raio + f.lado; }
            retorna 0;
        }
        para f em [Forma.Quadrado(2, 3), Forma.Círculo(7), Forma.Ponto] { escreva(raio(f)); }
        var t = novo Temperatura();
        para i de 1 até 5 {
            t.celsius = i * 10;
            escreva(t.celsius);
        }
        enumeração Forma {
            Círculo(raio: real),
            Quadrado(lado: real, raio: real),
            Ponto
        }
        função descrever(f: Forma): texto {
            escolha f {
                caso Círculo(r): retorna \"círculo ${r}\";
                caso Quadrado(l, r): retorna \"quadrado ${l} ${r}\";
                caso Ponto: retorna \"ponto\";
            }
        }
        para f em [Forma.Círculo(2), Forma.Quadrado(9, 3), Forma.Ponto, Forma.Círculo(5)] {
            escreva(descrever(f));
        }
        t.celsius = -300;",
    );
}

#[test]
fn acessos_por_qualquer_continuam_iguais() {
    // pontos com tipo `qualquer` conferem a visibilidade e não têm cache;
    // o resultado é o mesmo, inclusive o erro do acessor e o do nulo
    conferir(
        "classe A { x: inteiro = 1; }
        classe B { y: inteiro = 5;
                   x: inteiro = 2; }
        classe C {
            privado _x: inteiro = 3;
            obter x: inteiro { retorna isto._x; }
            definir x(v: inteiro) {
                se v > 15 { falhar novo ErroDeValor(\"grande demais\"); }
                isto._x = v;
            }
        }
        função ler(p: qualquer): inteiro { retorna p.x; }
        função mudar(p: qualquer, v: inteiro) { p.x = v; }
        var s = 0;
        var ps: qualquer[] = [novo A(), novo B(), novo C(), novo A()];
        para i de 1 até 20 {
            para p em ps {
                mudar(p, i);
                s = s + ler(p);
            }
        }
        escreva(s);",
    );
}

#[test]
fn cache_de_metodo_polimorfico() {
    conferir(
        "#nível poo
        interface Forma { área(): real; }
        classe Q implementa Forma {
            l: real;
            construtor(l: real) { isto.l = l; }
            área(): real { retorna isto.l * isto.l; }
        }
        classe R implementa Forma {
            a: real;
            b: real;
            construtor(a: real, b: real) {
                isto.a = a;
                isto.b = b;
            }
            área(): real { retorna isto.a * isto.b; }
            dobro(): real { retorna 2 * isto.área(); }
        }
        classe T implementa Forma {
            área(): real { retorna 0.5; }
        }
        var fs: Forma[] = [novo Q(2), novo R(2, 3), novo T(), novo Q(1), novo R(1, 1)];
        var s = 0.0;
        para i de 1 até 10 {
            para f em fs { s = s + f.área(); }
        }
        escreva(s, (novo R(1, 5)).dobro());
        var nada: Q? = nulo;
        escreva(nada!.área());",
    );
}

#[test]
fn cache_de_metodo_com_erro_dentro() {
    conferir(
        "#nível poo
        classe Conta {
            saldo: inteiro = 0;
            depositar(v: inteiro) {
                se v <= 0 { falhar novo ErroDeValor(\"depósito inválido\"); }
                isto.saldo = isto.saldo + v;
            }
        }
        var c = novo Conta();
        para i de 1 até 50 { c.depositar(i); }
        escreva(c.saldo);
        tente {
            c.depositar(-1);
        } pegue (erro: Erro) {
            escreva(erro.mensagem);
        }
        c.depositar(0);",
    );
}

/// Os caches são mesmo usados nos pontos com tipo conhecido (e não nos de
/// tipo `qualquer`, que conferem a visibilidade).
#[test]
fn caches_preenchidos_nos_pontos_com_tipo() {
    let c = compilar(
        "#nível poo
        classe P {
            x: inteiro = 1;
            dobro(): inteiro { retorna 2 * isto.x; }
        }
        var p = novo P();
        p.x = 4;
        escreva(p.dobro());",
    )
    .unwrap();
    let mut vm = nova_vm(Box::new(Captura::default()));
    executar(&mut vm, &c).unwrap();
    let mut preenchidos = 0;
    let mut pilha = vec![c.principal.clone()];
    while let Some(p) = pilha.pop() {
        if let Some(r) = p.rapido.get() {
            for cache in r.caches.iter() {
                if cache.entradas.iter().any(|e| e.chave.get() != 0) {
                    preenchidos += 1;
                }
            }
        }
        pilha.extend(p.protos.iter().cloned());
    }
    // o valor inicial de `x`, `p.x = 4`, `p.dobro()` e `isto.x`
    assert_eq!(preenchidos, 4);
}

/// O mesmo código compilado roda de novo numa máquina nova: as classes são
/// criadas outra vez, com outros números de série, e os caches já
/// preenchidos na primeira execução não servem posições velhas.
#[test]
fn cache_com_classes_criadas_de_novo() {
    let texto = "#nível poo
        classe P {
            a: inteiro = 1;
            x: inteiro = 2;
            soma(): inteiro { retorna isto.a + isto.x; }
        }
        var p = novo P();
        para i de 1 até 5 { p.x = p.x + i; }
        escreva(p.soma(), p.x);";
    let c = compilar(texto).unwrap();
    let mut saidas = Vec::new();
    for referencia in [false, false, true] {
        let cap = Captura::default();
        let saida = cap.saida.clone();
        let mut vm = nova_vm(Box::new(cap));
        vm.modo_referencia = referencia;
        executar(&mut vm, &c).unwrap();
        let contadores = vm.contadores;
        drop(vm);
        let s = saida.borrow().clone();
        saidas.push((s, contadores));
    }
    assert_eq!(saidas[0], saidas[1]);
    assert_eq!(saidas[0], saidas[2]);
    assert_eq!(saidas[0].0, "18 17\n");
}

#[test]
fn molde_dos_campos_iniciais_igual_aos_iniciares() {
    // muitos objetos de classes com campos constantes (com herança e em
    // ciclo), passando por várias conferências do coletor, e uma classe com
    // um campo que não é constante (fica sem molde)
    conferir(
        "classe Base { a: inteiro = 3; t: texto = \"x\"; }
        classe Nó herda Base {
            v: inteiro;
            p: Nó? = nulo;
            ok: lógico = verdadeiro;
            construtor(v: inteiro) { isto.v = v; }
        }
        classe Lista { itens: inteiro[] = []; }
        var soma = 0;
        para r de 1 até 40 {
            var primeiro = novo Nó(0);
            var atual = primeiro;
            para i de 1 até 30 {
                var n = novo Nó(i);
                atual.p = n;
                atual = n;
                soma = soma + n.a + n.v;
            }
            atual.p = primeiro;
            var l = novo Lista();
            l.itens.adicionar(r);
            soma = soma + tamanho(l.itens);
        }
        escreva(soma, coletarCiclos());",
    );
}
