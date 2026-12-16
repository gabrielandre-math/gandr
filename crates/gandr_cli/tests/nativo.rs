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
            se n < 2 { retorna n }
            retorna fib(n - 1) + fib(n - 2)
        }
        escreva(fib(22))
        função media(a: real, b: inteiro): real {
            retorna (a + b) / 2
        }
        var s = 0.0
        para i de 1 até 200 { s = s + media(1.5, i) }
        escreva(s)",
    );
    assert!(r.contadores.chamadas > 20_000);
}

#[test]
fn lacos_com_globais_e_locais() {
    conferir(
        "var soma = 0
        para i de 1 até 5000 {
            se i % 3 == 0 ou i % 5 == 0 { soma = soma + i }
        }
        escreva(soma)
        função contar(n: inteiro): inteiro {
            var i = 0
            var k = 0
            enquanto i < n {
                k = k + (i \\ 7) - (i % 7)
                i += 1
            }
            retorna k
        }
        escreva(contar(10000))
        var x = 1.0
        var passos = 0
        enquanto x < 1000000.0 {
            x = x * 1.01 + 0.5
            passos += 1
        }
        escreva(x, passos)
        para j de 10 até 1 passo -3 { escreva(j) }",
    );
}

#[test]
fn saidas_no_meio_do_laco() {
    // escreva, vetores e textos voltam para o interpretador a cada volta
    conferir(
        "var v = [1, 2, 3]
        var total = 0
        para i de 1 até 300 {
            total = total + i * 2
            se i % 50 == 0 { escreva(\"volta \" + texto(i), total) }
            se i % 7 == 0 { v.adicionar(i) }
            total = total - 1
        }
        escreva(v.tamanho(), total)
        var t = 0
        para i de 0 até 100 {
            t = t + v.tamanho()
            var y = i * 2
            t = t + y
        }
        escreva(t)",
    );
}

#[test]
fn erros_iguais_ao_interpretador() {
    // estouro no meio de um laço nativo
    let r = conferir(
        "var x = 1
        para i de 1 até 100 { x = x * 3 }
        escreva(x)",
    );
    assert!(r.erro.is_some());
    // divisão por zero dentro de uma função nativa chamada num laço
    let r = conferir(
        "função f(a: inteiro, b: inteiro): inteiro { retorna a \\ b }
        var s = 0
        para i de 1 até 200 { s = s + f(i, 100 - i) }
        escreva(s)",
    );
    assert!(r.erro.is_some());
    let r = conferir(
        "função f(a: inteiro, b: inteiro): inteiro { retorna a % b }
        var s = 0
        para i de -100 até 100 { s = s + f(1000, i) }",
    );
    assert!(r.erro.is_some());
    let r = conferir(
        "var s = 0.0
        para i de -100 até 100 { s = s + 1 / i }",
    );
    assert!(r.erro.is_some());
    // recursão sem fim: o mesmo E3020 com a mesma pilha
    let r = conferir(
        "função f(n: inteiro): inteiro { retorna f(n + 1) + 1 }
        escreva(f(0))",
    );
    assert_eq!(r.erro.as_ref().map(|e| e.0.as_str()), Some("E3020"));
    // erro tratado: o laço continua depois do erro
    conferir(
        "função f(a: inteiro, b: inteiro): inteiro { retorna a \\ b }
        var s = 0
        para i de 1 até 300 {
            tente { s = s + f(i, i % 10) } pegue (erro: Erro) { s = s - 1 }
        }
        escreva(s)",
    );
    conferir(
        "var m = -9223372036854775807
        para i de 1 até 100 { m = m - 0 }
        escreva(m, -m)
        função neg(n: inteiro): inteiro { retorna -n }
        escreva(neg(5))
        escreva(neg(m - 1))",
    );
}

#[test]
fn reais_estranhos_e_logicos() {
    conferir(
        "var nan = 0.0
        var inf = 1.0e308 * 10
        nan = inf - inf
        var c = 0
        para i de 1 até 100 {
            se nan == nan { c += 1 }
            se nan != nan { c += 10 }
            se nan < 1.0 { c += 100 }
            se nan >= 1.0 { c += 1000 }
            se i == 50.0 { c += 7 }
        }
        escreva(c)
        função e_par(n: inteiro): lógico { retorna n % 2 == 0 }
        var pares = 0
        para i de 1 até 1000 { se e_par(i) e não (i == 10) { pares += 1 } }
        escreva(pares)
        var b = verdadeiro
        para i de 1 até 99 { b = não b }
        escreva(b)
        var z = -0.0
        escreva(1.0 / (z + 1))",
    );
}

#[test]
fn tipos_que_mudam_no_meio() {
    conferir(
        "var x: qualquer = 0
        para i de 1 até 300 {
            se i == 150 { x = 0.5 }
            x = x + 1
        }
        escreva(x)
        função f(a) { retorna a * 2 }
        var s = 0
        para i de 1 até 300 {
            se i < 100 { s = s + f(i) } senão { s = s + f(1.5) }
        }
        escreva(s)
        var g: qualquer = nulo
        para i de 1 até 100 { se i > 50 { g = i } }
        escreva(g)",
    );
}

#[test]
fn funcao_trocada_na_global() {
    conferir(
        "função dobro(n: inteiro): inteiro { retorna n * 2 }
        função triplo(n: inteiro): inteiro { retorna n * 3 }
        var op = dobro
        var s = 0
        para i de 1 até 400 {
            se i == 200 { op = triplo }
            s = s + op(i)
        }
        escreva(s)",
    );
}

#[test]
fn medir_com_nativo() {
    conferir(
        "medir {
            var s = 0
            para i de 1 até 10000 { se i % 2 == 0 { s += i } }
            escreva(s)
        }",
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
        for limiar in [1, 16] {
            let nativo = rodar_projeto(p, &texto, &entrada, Some(limiar)).unwrap();
            if nativo != original {
                diferentes.push(format!(
                    "{} (limiar {limiar}):\n  nativo: {nativo:?}\n  original: {original:?}",
                    p.display()
                ));
            }
        }
    }
    assert!(diferentes.is_empty(), "{}", diferentes.join("\n"));
}
