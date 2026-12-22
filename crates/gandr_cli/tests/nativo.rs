//! O acelerador nativo (Cranelift) dá exatamente o mesmo resultado que o
//! interpretador: a mesma saída, o mesmo erro no mesmo trecho e com a mesma
//! pilha de chamadas, e os mesmos contadores de `--medir`. Os testes compilam
//! cedo (limiar 1) para passar pelo código nativo o máximo possível.
#![cfg(not(target_arch = "wasm32"))]

use gandr_cli::{compilar_projeto, executar_projeto, ler_do_disco, ligar_nativo, nova_vm};
use gandr_vm::{Captura, Contadores};
use std::path::{Path, PathBuf};

type Erro = (String, String, Option<(u32, u32)>, Vec<String>);

#[derive(Debug, PartialEq)]
struct Rodada {
    saida: String,
    erro: Option<Erro>,
    contadores: Contadores,
}

fn rodar_projeto(
    caminho: &Path,
    texto: &str,
    entrada: &str,
    nativo: Option<u32>,
) -> Option<Rodada> {
    let nome = caminho.to_string_lossy().to_string();
    let proj = compilar_projeto(caminho, &nome, texto, &ler_do_disco).ok()?;
    let cap = Captura::com_entrada(entrada);
    let saida = cap.saida.clone();
    let mut vm = nova_vm(Box::new(gandr_vm::Isolado::novo(cap)));
    if let Some(limiar) = nativo {
        assert!(ligar_nativo(&mut vm), "o acelerador não ligou");
        vm.limiar_acelerador = limiar;
    }
    let r = executar_projeto(&mut vm, &proj);
    let erro = r.err().map(|e| {
        (
            e.codigo.to_string(),
            e.mensagem.clone(),
            e.span.map(|s| (s.inicio, s.fim)),
            e.pilha.iter().map(|q| format!("{q:?}")).collect(),
        )
    });
    let contadores = vm.contadores;
    drop(vm);
    let saida = sem_tempo(&saida.borrow());
    Some(Rodada {
        saida,
        erro,
        contadores,
    })
}

fn rodar(texto: &str, nativo: Option<u32>) -> Rodada {
    rodar_projeto(Path::new("teste.gandr"), texto, "", nativo)
        .unwrap_or_else(|| panic!("não compilou:\n{texto}"))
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

/// Confere com vários limiares: compilar logo, depois de algumas voltas e
/// com o limiar padrão.
fn conferir(texto: &str) -> Rodada {
    let original = rodar(texto, None);
    for limiar in [0, 1, 3, 64] {
        let nativo = rodar(texto, Some(limiar));
        assert_eq!(nativo, original, "limiar {limiar}\n{texto}");
    }
    original
}

#[test]
fn recursao_numerica() {
    let r = conferir(
        "função fib(n: inteiro): inteiro {
            se n < 2 { retorna n; }
            retorna fib(n - 1) + fib(n - 2);
        }
        escreva(fib(22));
        função media(a: real, b: inteiro): real {
            retorna (a + b) / 2;
        }
        var s = 0.0;
        para i de 1 até 200 { s = s + media(1.5, i); }
        escreva(s);",
    );
    assert!(r.contadores.chamadas > 20_000);
}

#[test]
fn lacos_com_globais_e_locais() {
    conferir(
        "var soma = 0;
        para i de 1 até 5000 {
            se i % 3 == 0 ou i % 5 == 0 { soma = soma + i; }
        }
        escreva(soma);
        função contar(n: inteiro): inteiro {
            var i = 0;
            var k = 0;
            enquanto i < n {
                k = k + (i / 7) - (i % 7);
                i += 1;
            }
            retorna k;
        }
        escreva(contar(10000));
        var x = 1.0;
        var passos = 0;
        enquanto x < 1000000.0 {
            x = x * 1.01 + 0.5;
            passos += 1;
        }
        escreva(x, passos);
        para j de 10 até 1 passo -3 { escreva(j); }",
    );
}

#[test]
fn saidas_no_meio_do_laco() {
    // escreva, vetores e textos voltam para o interpretador a cada volta
    conferir(
        "var v = [1, 2, 3];
        var total = 0;
        para i de 1 até 300 {
            total = total + i * 2;
            se i % 50 == 0 { escreva(\"volta \" + texto(i), total); }
            se i % 7 == 0 { v.adicionar(i); }
            total = total - 1;
        }
        escreva(v.tamanho(), total);
        var t = 0;
        para i de 0 até 100 {
            t = t + v.tamanho();
            var y = i * 2;
            t = t + y;
        }
        escreva(t);",
    );
}

#[test]
fn erros_iguais_ao_interpretador() {
    // estouro no meio de um laço nativo
    let r = conferir(
        "var x = 1;
        para i de 1 até 100 { x = x * 3; }
        escreva(x);",
    );
    assert!(r.erro.is_some());
    // divisão por zero dentro de uma função nativa chamada num laço
    let r = conferir(
        "função f(a: inteiro, b: inteiro): inteiro { retorna a / b; }
        var s = 0;
        para i de 1 até 200 { s = s + f(i, 100 - i); }
        escreva(s);",
    );
    assert!(r.erro.is_some());
    let r = conferir(
        "função f(a: inteiro, b: inteiro): inteiro { retorna a % b; }
        var s = 0;
        para i de -100 até 100 { s = s + f(1000, i); }",
    );
    assert!(r.erro.is_some());
    let r = conferir(
        "var s = 0.0;
        para i de -100 até 100 { s = s + 1 / i; }",
    );
    assert!(r.erro.is_some());
    // recursão sem fim: o mesmo E3020 com a mesma pilha
    let r = conferir(
        "função f(n: inteiro): inteiro { retorna f(n + 1) + 1; }
        escreva(f(0));",
    );
    assert_eq!(r.erro.as_ref().map(|e| e.0.as_str()), Some("E3020"));
    // erro tratado: o laço continua depois do erro
    conferir(
        "função f(a: inteiro, b: inteiro): inteiro { retorna a / b; }
        var s = 0;
        para i de 1 até 300 {
            tente { s = s + f(i, i % 10); } pegue (erro: Erro) { s = s - 1; }
        }
        escreva(s);",
    );
    conferir(
        "var m = -9223372036854775807;
        para i de 1 até 100 { m = m - 0; }
        escreva(m, -m);
        função neg(n: inteiro): inteiro { retorna -n; }
        escreva(neg(5));
        escreva(neg(m - 1));",
    );
}

#[test]
fn reais_estranhos_e_logicos() {
    conferir(
        "var nan = 0.0;
        var inf = 1.0e308 * 10;
        nan = inf - inf;
        var c = 0;
        para i de 1 até 100 {
            se nan == nan { c += 1; }
            se nan != nan { c += 10; }
            se nan < 1.0 { c += 100; }
            se nan >= 1.0 { c += 1000; }
            se i == 50.0 { c += 7; }
        }
        escreva(c);
        função e_par(n: inteiro): lógico { retorna n % 2 == 0; }
        var pares = 0;
        para i de 1 até 1000 { se e_par(i) e não (i == 10) { pares += 1; } }
        escreva(pares);
        var b = verdadeiro;
        para i de 1 até 99 { b = não b; }
        escreva(b);
        var z = -0.0;
        escreva(1.0 / (z + 1));",
    );
}

#[test]
fn tipos_que_mudam_no_meio() {
    conferir(
        "var x: qualquer = 0;
        para i de 1 até 300 {
            se i == 150 { x = 0.5; }
            x = x + 1;
        }
        escreva(x);
        função f(a) { retorna a * 2; }
        var s = 0;
        para i de 1 até 300 {
            se i < 100 { s = s + f(i); } senão { s = s + f(1.5); }
        }
        escreva(s);
        var g: qualquer = nulo;
        para i de 1 até 100 { se i > 50 { g = i; } }
        escreva(g);",
    );
}

#[test]
fn funcao_trocada_na_global() {
    conferir(
        "função dobro(n: inteiro): inteiro { retorna n * 2; }
        função triplo(n: inteiro): inteiro { retorna n * 3; }
        var op = dobro;
        var s = 0;
        para i de 1 até 400 {
            se i == 200 { op = triplo; }
            s = s + op(i);
        }
        escreva(s);",
    );
}

#[test]
fn medir_com_nativo() {
    conferir(
        "medir {
            var s = 0;
            para i de 1 até 10000 { se i % 2 == 0 { s += i; } }
            escreva(s);
        };",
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

/// Todos os programas de conformidade e de `benchmarks/` dão o mesmo
/// resultado com e sem o acelerador.
#[test]
fn conformidade_igual_com_nativo() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut lista = Vec::new();
    programas(&raiz.join("conformidade"), &mut lista);
    programas(&raiz.join("benchmarks"), &mut lista);
    let mut diferentes = Vec::new();
    for p in &lista {
        let texto = std::fs::read_to_string(p).unwrap().replace("\r\n", "\n");
        // com limite de passos o acelerador fica desligado
        if texto
            .lines()
            .next()
            .is_some_and(|l| l.contains("// passos:"))
        {
            continue;
        }
        let entrada = std::fs::read_to_string(p.with_extension("entrada")).unwrap_or_default();
        let Some(original) = rodar_projeto(p, &texto, &entrada, None) else {
            continue;
        };
        // no `coletor`, o número que a última coleta libera depende de quando
        // as coletas rodaram, e o laço nativo para para elas em outros pontos:
        // ali só os contadores e o erro precisam bater
        let so_contadores = p.ends_with("benchmarks/coletor.gandr");
        for limiar in [1, 16] {
            let nativo = rodar_projeto(p, &texto, &entrada, Some(limiar)).unwrap();
            let igual = if so_contadores {
                nativo.contadores == original.contadores && nativo.erro == original.erro
            } else {
                nativo == original
            };
            if !igual {
                diferentes.push(format!(
                    "{} (limiar {limiar}):\n  nativo: {nativo:?}\n  original: {original:?}",
                    p.display()
                ));
            }
        }
    }
    assert!(diferentes.is_empty(), "{}", diferentes.join("\n"));
}

#[test]
fn vetores_lidos_e_gravados_no_laco() {
    // bolha, soma de reais e marcação de lógicos, com --medir
    let r = conferir(
        "var v = [9, 3, 7, 1, 8, 2, 6, 4, 5, 0];
        para i de 0 até v.tamanho() - 2 {
            para j de 0 até v.tamanho() - 2 - i {
                se v[j] > v[j + 1] {
                    var t = v[j];
                    v[j] = v[j + 1];
                    v[j + 1] = t;
                }
            }
        }
        escreva(v);
        var r = [0.5, 1.5, 2.25];
        var s = 0.0;
        para k de 1 até 300 { s = s + r[k % 3]; r[k % 3] = r[k % 3] * 1.001; }
        escreva(s, r);
        var marcado = [falso, falso, falso, falso, falso, falso];
        para k de 0 até 5 passo 2 { marcado[k] = verdadeiro; }
        escreva(marcado);
        medir {
            var w = [5, 4, 3, 2, 1];
            para a de 0 até 3 {
                para b de 0 até 3 - a {
                    se w[b] > w[b + 1] { var t = w[b]; w[b] = w[b + 1]; w[b + 1] = t; }
                }
            }
            escreva(w);
        };",
    );
    assert!(r.contadores.acessos > 100);
    // o mesmo vetor em duas variáveis e um vetor passado a uma função
    conferir(
        "var a = [1, 2, 3, 4];
        var b = a;
        para i de 0 até 3 { b[i] = a[i] * 10; }
        escreva(a, b);
        função total(v: vetor<inteiro>): inteiro {
            var s = 0;
            para i de 0 até v.tamanho() - 1 { s = s + v[i]; }
            retorna s;
        }
        var t = 0;
        para k de 1 até 100 { t = t + total(a); }
        escreva(t);",
    );
}

#[test]
fn vetores_com_erro_ou_tipo_trocado_no_meio_do_laco() {
    // índice fora do vetor na volta 6: mesmo erro, mesmos contadores
    let r = conferir(
        "var v = [1, 2, 3, 4, 5];
        var s = 0;
        para i de 0 até 10 { s = s + v[i]; v[i] = s; }
        escreva(s);",
    );
    assert_eq!(r.erro.as_ref().map(|e| e.0.as_str()), Some("E3007"));
    // gravação fora do vetor
    let r = conferir(
        "var v = [1, 2, 3];
        para i de 0 até 5 { v[i] = i; }",
    );
    assert!(r.erro.is_some());
    // um texto aparece no vetor no meio do laço: volta para o interpretador
    conferir(
        "var v: qualquer[] = [1, 2, 3, 4, 5, 6];
        var s = 0;
        para i de 0 até 5 {
            se i == 3 { v[4] = \"x\"; }
            se i != 4 { s = s + v[i]; } senão { escreva(v[i]); }
        }
        escreva(s, v);",
    );
    // o vetor cresce e encolhe dentro do laço
    conferir(
        "var v = [1, 2, 3];
        var s = 0;
        para i de 0 até 50 {
            se i % 5 == 0 { v.adicionar(i); }
            s = s + v[i % v.tamanho()];
        }
        escreva(s, v.tamanho());",
    );
    // erro tratado no meio do laço com vetor
    conferir(
        "var v = [10, 20, 30];
        var s = 0;
        para i de 0 até 9 {
            tente { s = s + v[i]; } pegue (erro: Erro) { s = s - 1; }
        }
        escreva(s);",
    );
}

#[test]
fn ordenar_da_biblioteca_igual_com_e_sem_nativo() {
    conferir(
        "var v = [5, 3, 9, 1, 5, 7, 2];
        v.ordenar();
        escreva(v);
        var r = [2.5, -1.0, 3.25, 0.0];
        r.ordenar();
        escreva(r);
        var t = [\"pera\", \"Uva\", \"abacaxi\", \"uva\"];
        t.ordenar();
        escreva(t);
        var p = [(2, \"b\"), (1, \"z\"), (2, \"a\")];
        p.ordenar();
        escreva(p);
        medir { var w = [4, 2, 8, 6, 1]; w.ordenar(); escreva(w); };",
    );
}

#[test]
fn variavel_escrita_so_num_caminho() {
    // `t` só ganha valor dentro do `se`; `p` só quando o `para` dá volta
    conferir(
        "função ordenar_trocando(v: inteiro[]): vazio {
            var i = 0;
            enquanto i < v.tamanho() - 1 {
                se v[i] > v[i + 1] {
                    var t = v[i];
                    v[i] = v[i + 1];
                    v[i + 1] = t;
                    i = 0;
                } senão {
                    i += 1;
                }
            }
        }
        var v = [5, 1, 4, 2, 3, 9, 0, 7];
        ordenar_trocando(v);
        escreva(v);
        função copiar(de: inteiro[], para_: inteiro[], ini: inteiro, fim: inteiro) {
            var k = ini;
            enquanto k < fim { para_[k] = de[k]; k += 1; }
            para p de ini até fim - 1 { para_[p] = para_[p] * 2; }
        }
        var a = [1, 2, 3, 4, 5, 6];
        var b = [0, 0, 0, 0, 0, 0];
        para r de 0 até 40 { copiar(a, b, r % 6, r % 6) ; copiar(a, b, 0, r % 7); }
        escreva(b);",
    );
    // inteiro num caminho, real no outro, e lido depois do laço
    conferir(
        "var x: qualquer = nulo;
        var s = 0;
        para i de 1 até 200 {
            se i % 3 == 0 { x = i; } senão se i % 3 == 1 { x = i * 0.5; } senão { s = s + 1; }
            s = s + i;
        }
        escreva(x, s);
        var y: qualquer = nulo;
        para i de 1 até 100 {
            se i > 1000 { y = i; }
            s = s + i;
        }
        escreva(y, s);",
    );
    // erro depois de a variável mista mudar
    let r = conferir(
        "var v = [3, 2, 1];
        var t: qualquer = nulo;
        para i de 0 até 5 {
            se v[i] > 1 { t = v[i]; }
        }
        escreva(t);",
    );
    assert!(r.erro.is_some());
}

#[test]
fn funcoes_passadas_para_a_biblioteca() {
    // mapear, filtrar, reduzir e ordenar chamam a função do programa sem a
    // pilha do interpretador; o resultado, os erros e a contagem não mudam
    conferir(
        "var v: inteiro[] = [];
        para i de 1 até 300 { v.adicionar(i); }
        var dobrados = v.mapear((x: inteiro) => x * 2);
        var pares = dobrados.filtrar((x: inteiro) => x % 4 == 0);
        escreva(pares.reduzir((a: inteiro, b: inteiro) => a + b, 0));
        escreva(v.mapear((x: inteiro) => x / 2.0).reduzir((a: real, b: real) => a + b, 0.0));
        escreva(v.mapear((x: inteiro) => x > 150).filtrar((b: lógico) => b).tamanho());
        var base = 3;
        escreva(v.mapear((x: inteiro) => x * base).reduzir((a: inteiro, b: inteiro) => a + b, 0));
        função quadrado(x: inteiro): inteiro { retorna x * x; }
        escreva(v.mapear(quadrado).reduzir((a: inteiro, b: inteiro) => a + b, 0));
        var misto = [1, 2, 3.5, 4];
        escreva(misto.mapear((x) => x * 2));
        medir { escreva(v.mapear((x: inteiro) => x + 1).filtrar((x: inteiro) => x % 3 == 0).tamanho()); };
        escreva(v.mapear((x: inteiro) => 1000 / (200 - x)));",
    );
}

#[test]
fn metodos_e_campos_de_objetos() {
    // métodos próprios, herdados e sobrescritos, campos de objeto dentro de
    // objeto, argumentos objeto, receptor temporário e a contagem de medir
    conferir(
        "#nível poo
        classe Ponto {
            x: real;
            y: real;
            construtor(x: real, y: real) { isto.x = x; isto.y = y; }
            norma2(): real { retorna isto.x * isto.x + isto.y * isto.y; }
            dist2(p: Ponto): real {
                var dx = isto.x - p.x;
                var dy = isto.y - p.y;
                retorna dx * dx + dy * dy;
            }
        }
        classe Forma {
            centro: Ponto;
            construtor() { isto.centro = novo Ponto(1, 2); }
            área(): real { retorna 0.0; }
            dobro(): real { retorna 2 * isto.área() + isto.centro.norma2(); }
            longe(p: Ponto, k: inteiro): lógico { retorna isto.centro.dist2(p) > k; }
        }
        classe Retângulo herda Forma {
            l: real;
            a: real;
            construtor(l: real, a: real) { super.construtor(); isto.l = l; isto.a = a; }
            @sobrescreve
            área(): real { retorna isto.l * isto.a; }
        }
        classe Círculo herda Forma {
            r: real;
            construtor(r: real) { super.construtor(); isto.r = r; }
            @sobrescreve
            área(): real { retorna 3.0 * isto.r * isto.r; }
        }
        var formas: Forma[] = [novo Retângulo(2, 3), novo Círculo(1), novo Forma(), novo Círculo(2)];
        var total = 0.0;
        var longes = 0;
        var q = novo Ponto(5, 5);
        para i de 1 até 200 {
            para cada f em formas {
                total = total + f.dobro();
                se f.longe(q, i % 20) { longes = longes + 1; }
            }
        }
        escreva(total);
        escreva(longes);
        escreva(novo Ponto(3, 4).norma2());
        medir { para cada f em formas { total = total + f.dobro(); } };
        escreva(total);",
    );
}

#[test]
fn objetos_com_erro_ou_tipo_trocado_no_meio() {
    // campo que muda de tipo, divisão por zero e estouro dentro do método,
    // recursão sem fim por método: tudo igual ao interpretador
    conferir(
        "#nível completo
        classe Caixa {
            v: qualquer;
            construtor(v: qualquer) { isto.v = v; }
            dobro(): qualquer { retorna isto.v * 2; }
        }
        var c = novo Caixa(1);
        var s = 0.0;
        para i de 1 até 100 {
            se i == 50 { c.v = 1.5; }
            s = s + c.dobro();
        }
        escreva(s);",
    );
    let r = conferir(
        "#nível poo
        classe D {
            k: inteiro;
            construtor(k: inteiro) { isto.k = k; }
            div(n: inteiro): inteiro { retorna n % isto.k; }
        }
        var d = novo D(3);
        var s = 0;
        para i de 1 até 100 {
            se i == 60 { d.k = 0; }
            s = s + d.div(i);
        }
        escreva(s);",
    );
    assert!(r.erro.is_some());
    let r = conferir(
        "#nível poo
        classe G {
            m: inteiro;
            construtor(m: inteiro) { isto.m = m; }
            cresce(x: inteiro): inteiro { retorna x * isto.m; }
        }
        var g = novo G(1000);
        var x = 1;
        para i de 1 até 40 { x = g.cresce(x); }
        escreva(x);",
    );
    assert!(r.erro.is_some());
    let r = conferir(
        "#nível poo
        classe R {
            n: inteiro;
            construtor() { isto.n = 1; }
            sem_fim(k: inteiro): inteiro { retorna isto.sem_fim(k + isto.n); }
        }
        escreva(novo R().sem_fim(0));",
    );
    assert!(r.erro.is_some());
    // acessores e campos privados ficam no caminho geral
    conferir(
        "#nível poo
        classe T {
            privado _c: real = 0;
            obter c: real { retorna isto._c; }
            definir c(v: real) { isto._c = v; }
            f(): real { retorna isto.c * 9 / 5 + 32; }
        }
        var t = novo T();
        var s = 0.0;
        para i de 1 até 100 { t.c = i; s = s + t.f(); }
        escreva(s);",
    );
}

#[test]
fn funcoes_que_recebem_vetor_e_escrevem_nele() {
    // `adicionar` no laço e uma ordenação recursiva com o vetor de parâmetro
    conferir(
        "funcao gerar(n: inteiro): inteiro[] {
            var v: inteiro[] = [];
            var x = 7;
            para i de 1 ate n { x = (x * 1103515245 + 12345) % 2147483648; v.adicionar(x % 1000); }
            retorna v;
        }
        funcao rapida(v: inteiro[], ini: inteiro, fim: inteiro): vazio {
            var i = ini;
            var j = fim;
            var pivo = v[(ini + fim) / 2];
            enquanto i <= j {
                enquanto v[i] < pivo { i += 1; }
                enquanto v[j] > pivo { j -= 1; }
                se i <= j { var t = v[i]; v[i] = v[j]; v[j] = t; i += 1; j -= 1; }
            }
            se ini < j { rapida(v, ini, j); }
            se i < fim { rapida(v, i, fim); }
        }
        var a = gerar(3000);
        rapida(a, 0, 2999);
        escreva(a[0], a[1500], a[2999]);",
    );
    // a função desiste depois de escrever: o vetor volta ao que era e o
    // interpretador refaz a chamada (com poucas escritas e com muitas)
    let r = conferir(
        "funcao g(v: inteiro[], k: inteiro): inteiro {
            v[0] = v[0] + 1;
            retorna v[k];
        }
        funcao h(v: inteiro[], n: inteiro, k: inteiro): inteiro {
            para i de 0 ate n - 1 { v[i] = v[i] + 1; }
            retorna v[k];
        }
        var b = [1, 2, 3];
        var t = 0;
        var erros = 0;
        para k de 1 ate 300 {
            tente { t += g(b, k % 4); } pegue (falha) { erros += 1; }
        }
        escreva(t, erros, b);
        var a: inteiro[] = [];
        para i de 1 ate 80000 { a.adicionar(i); }
        para k de 1 ate 4 {
            tente { t += h(a, 70000, 80000 + k % 2); } pegue (falha) { erros += 1; }
        }
        escreva(t, erros, a[0], a[69999], a[70000]);",
    );
    assert!(r.erro.is_none());
}

#[test]
fn closures_que_capturam_variaveis() {
    // a closure lê e escreve nas variáveis capturadas; quando falha depois
    // de escrever, as células voltam ao que eram e o interpretador refaz a
    // chamada (também quando quem falha é a função que chamou a closure)
    let r = conferir(
        "funcao contador(): () => inteiro {
            var n = 0;
            retorna () => { n += 1; retorna n; };
        }
        var c = contador();
        var s = 0;
        para i de 1 ate 1000 { s += c(); }
        escreva(s, c());
        funcao criar(): (inteiro) => inteiro {
            var n = 0;
            var x = 1.5;
            var b = falso;
            retorna (k: inteiro) => {
                n += 1;
                x = x + 0.5;
                b = !b;
                se b { retorna n + 10 / (k % 3); }
                retorna n;
            };
        }
        var d = criar();
        funcao f(k: inteiro): inteiro {
            var r = d(k);
            retorna r + 100 / (k % 5);
        }
        var t = 0;
        var erros = 0;
        para k de 1 ate 300 {
            tente { t += d(k); } pegue (falha) { erros += 1; }
            tente { t += f(k); } pegue (falha) { erros += 1; }
        }
        escreva(t, erros, d(1), c());",
    );
    assert!(r.erro.is_none());
}

#[test]
fn dicionarios_nos_lacos() {
    // leitura, escrita e `obter` com chaves inteiras e de texto (vindas de
    // um vetor de textos); a chave ausente e o valor de outro tipo saem
    // para o interpretador no meio do laço
    let r = conferir(
        "var q: dicionario<inteiro, inteiro> = {};
        para i de 0 ate 3000 { q[i] = i * i; }
        var s = 0;
        para i de 0 ate 3000 { s = s + q[i] % 1000; }
        var m: dicionario<inteiro, real> = {};
        para i de 0 ate 500 { m[i % 50] = m.obter(i % 50, 0.5) + 1.25; }
        var c: dicionario<texto, inteiro> = {};
        var ps = [\"sol\", \"mar\", \"ceu\", \"rio\"];
        var p = \"\";
        para i de 0 ate 4000 {
            p = ps[(i * 7 + i / 3) % 4];
            c[p] = c.obter(p, 0) + 1;
        }
        var erros = 0;
        var t = 0;
        tente {
            para i de 0 ate 5000 { t = t + q[i]; }
        } pegue (falha) { erros += 1; }
        var x: dicionario<inteiro, qualquer> = {};
        para i de 0 ate 300 {
            se i == 200 { x[i] = \"texto\"; } senao { x[i] = i; }
        }
        escreva(s, tamanho(q), m[3], c[\"sol\"], c[\"rio\"], p, t, erros, tamanho(x), x[200]);",
    );
    assert!(r.erro.is_none());
}

#[test]
fn textos_nos_lacos() {
    // textos montados por interpolação vão para um vetor; maiúsculo,
    // minúsculo, começaCom, terminaCom e contém sobre textos emprestados e
    // novos; caracteres de um texto com `em`; e texto acentuado
    let r = conferir(
        "var vs: texto[] = [];
        para i de 1 ate 3000 { vs.adicionar(\"item ${i} ${'x'} ${\"fim\"}\"); }
        var a = 0;
        var b = 0;
        var c = 0;
        para cada p em vs {
            se p.maiusculo().comecaCom(\"ITEM 1\") { a += 1; }
            se \"n${p}\".minusculo().terminaCom(\"9 x fim\") { b += 1; }
            se p.contem(\"77\") { c += 1; }
        }
        var acento: texto[] = [\"ação\", \"pé\", \"não\"];
        var d = 0;
        para cada p em acento { se p.maiusculo().contem(\"Ã\") { d += 1; } }
        var vogais = 0;
        para cada ch em \"programacao em gandr\" { se ch em \"aeiou\" { vogais += 1; } }
        var s = \"\";
        para i de 0 ate 2000 { s = s + \"ab\"; }
        escreva(tamanho(vs), vs[41], a, b, c, d, vogais, tamanho(s));",
    );
    assert!(r.erro.is_none());
}

#[test]
fn objeto_comparado_com_nulo() {
    // um objeto no código nativo nunca é nulo; os objetos que saem deixam a
    // memória dos campos para os próximos
    let r = conferir(
        "classe P { x: inteiro; construtor(x: inteiro) { isto.x = x; } }
        var a: P? = novo P(1);
        var n = 0;
        var m = 0;
        para i de 0 ate 3000 {
            se a == nulo { n += 1; }
            se nulo != a { m += 1; }
        }
        var t = 0;
        para i de 0 ate 2000 { var q = novo P(i); t = t + q.x; }
        escreva(n, m, t);",
    );
    assert!(r.erro.is_none());
}
