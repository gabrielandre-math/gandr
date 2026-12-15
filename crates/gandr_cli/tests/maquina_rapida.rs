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
            var a = 0
            var b = 1
            var i = 0
            enquanto i < n {
                var t = a + b
                a = b
                b = t % 1000003
                i += 1
            }
            var x = n * 3 - 7
            x = x \\ 2
            x = x & 255 | 16 ^ 3
            retorna a + b + x
        }
        escreva(f(50), f(0), f(1))",
    );
}

#[test]
fn reais_e_mistos() {
    conferir(
        "função g(r: real, n: inteiro): real {
            var s = 0.0
            var i = 0
            enquanto i < n {
                s = s + r * 2
                s = s - i
                s = s / 1.5
                i += 1
            }
            retorna s
        }
        escreva(g(1.25, 20))
        var h = 3.5
        h = h * 2
        escreva(h, 7 / 2, 1.0 / 3)",
    );
}

#[test]
fn estouro_e_divisao_por_zero_dentro_do_grupo() {
    conferir(
        "função f(a: inteiro, b: inteiro): inteiro {
            var c = a * b
            retorna c
        }
        escreva(f(3, 4))
        escreva(f(9223372036854775807, 2))",
    );
    conferir(
        "var z = 0
        para i de 1 até 5 {
            escreva(10 % (z + i - 3))
        }",
    );
    conferir(
        "função f(): inteiro {
            var i = 9223372036854775806
            enquanto verdadeiro { i += 1 }
            retorna i
        }
        escreva(f())",
    );
    conferir(
        "var t = 0
        tente {
            var x = 1
            var y = 0
            t = x \\ y
        } pegue (erro: Erro) {
            escreva(\"pegou:\", erro.mensagem)
        }
        escreva(t)",
    );
}

#[test]
fn comparacoes_e_saltos_com_outros_tipos() {
    conferir(
        "função f(a: qualquer, b: qualquer): texto {
            se a < b { retorna \"menor\" }
            se a == b { retorna \"igual\" }
            retorna \"maior\"
        }
        escreva(f(1, 2), f(2, 2), f(3, 2), f(\"a\", \"b\"), f(1.5, 1), f(2, 2.0))
        var n = 0
        para i de 1 até 30 {
            se i % 3 == 0 e i != 9 { n += i }
            se i >= 25 { n -= 1 }
        }
        escreva(n)
        escreva(f(nulo, 1))",
    );
}

#[test]
fn indices_de_vetor() {
    conferir(
        "função soma(v: inteiro[]): inteiro {
            var s = 0
            var i = 0
            enquanto i <= tamanho(v) {
                s = s + v[i]
                i += 1
            }
            retorna s
        }
        escreva(soma([1, 2, 3]))",
    );
    conferir(
        "função f(v: qualquer, i: qualquer): qualquer {
            retorna v[i]
        }
        escreva(f([10, 20, 30], 1), f({\"a\": 1}, \"a\"), f(\"olá\", 2), f([1], -1))",
    );
}

#[test]
fn lacos_numericos() {
    conferir(
        "var s = 0
        para i de 1 até 100 { s = s + i }
        para i de 10 até 1 passo -3 { s = s - i }
        para i de 9223372036854775800 até 9223372036854775807 { s = s + 1 }
        para i de 1 até 0 { s = s + 1000 }
        escreva(s)",
    );
    conferir(
        "função f(n: inteiro): inteiro {
            var t = 0
            para i de 0 até n {
                para j de i até n passo 2 { t = t + j - i }
            }
            retorna t
        }
        escreva(f(30))",
    );
}

#[test]
fn coletor_de_ciclos_no_mesmo_momento() {
    conferir(
        "#nível poo
        classe Nó {
            valor: inteiro
            próximo: Nó? = nulo
            construtor(v: inteiro) { isto.valor = v }
        }
        var soma = 0
        para i de 1 até 6000 {
            var a = novo Nó(i)
            var b = novo Nó(-i)
            a.próximo = b
            b.próximo = a
            soma = soma + a.valor
        }
        escreva(soma, coletarCiclos())",
    );
}

#[test]
fn contar_operacoes_igual() {
    conferir(
        "função bolha(v: inteiro[]) {
            var n = tamanho(v)
            para i de 0 até n - 2 {
                para j de 0 até n - 2 - i {
                    se v[j] > v[j + 1] {
                        v[j], v[j + 1] = v[j + 1], v[j]
                    }
                }
            }
        }
        contar operações(n) para n em [4, 8, 12] {
            var v: inteiro[] = []
            para k de 0 até n - 1 { v.adicionar((k * 7) % n) }
            bolha(v)
        }
        var m = medir { bolha([9, 3, 7, 1, 8, 2, 6, 4, 5, 0]) }
        escreva(m)",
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
