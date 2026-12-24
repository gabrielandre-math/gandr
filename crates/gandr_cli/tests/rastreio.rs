//! O rastreio observa sem mudar o comportamento: todo programa de conformidade
//! escreve exatamente o mesmo com e sem observador. Também confere o retrato da
//! memória e a explicação dos passos num programa pequeno.

use gandr_cli::rastreio::{explicar, explicar_ate, rastrear, rastro_json, OpcoesRastreio};
use gandr_cli::viagem::VALOR_NA_FRASE;
use gandr_cli::{compilar_projeto, executar_projeto, ler_do_disco, nova_vm};
use gandr_vm::Captura;
use std::path::{Path, PathBuf};

fn programas(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut entradas: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            if !p
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('_'))
            {
                programas(&p, saida);
            }
        } else if p.extension().is_some_and(|e| e == "gandr") {
            saida.push(p);
        }
    }
}

/// Os testes que rodam a conformidade no disco de verdade, um de cada vez:
/// os programas de `arquivos` criam e apagam pastas com o mesmo nome.
static DISCO: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn observar_nao_muda_a_saida() {
    let _vez = DISCO.lock().unwrap_or_else(|e| e.into_inner());
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    let mut lista = Vec::new();
    programas(&raiz, &mut lista);
    let mut diferentes = Vec::new();
    for p in &lista {
        let texto = std::fs::read_to_string(p).unwrap().replace("\r\n", "\n");
        // Os programas da rede rodam isolados na conformidade; aqui conectariam de verdade.
        if texto.starts_with("// passos:") || texto.contains("importar rede") {
            continue;
        }
        let entrada = std::fs::read_to_string(p.with_extension("entrada")).unwrap_or_default();
        let nome = p.to_string_lossy().to_string();
        let Ok(proj) = compilar_projeto(p, &nome, &texto, &ler_do_disco) else {
            continue;
        };
        let cap = Captura::com_entrada(&entrada);
        let saida = cap.saida.clone();
        let mut vm = nova_vm(Box::new(cap));
        vm.limite_passos = Some(50_000_000);
        let r1 = executar_projeto(&mut vm, &proj);
        drop(vm);
        let esperado = saida.borrow().clone();
        let opcoes = OpcoesRastreio {
            maximo_passos: 300,
            ..Default::default()
        };
        let r = rastrear(&proj, &entrada, &opcoes);
        let erro1 = r1.err().map(|e| e.mensagem);
        let erro2 = r.erro.as_ref().map(|e| e.mensagem.clone());
        if r.saida != esperado || (erro1.is_some() != erro2.is_some()) {
            diferentes.push(format!("{nome}: {erro1:?} / {erro2:?}"));
        }
        // o JSON é sempre válido
        let j = rastro_json(&proj, &r).escrever();
        assert!(
            gandr_cli::json::Json::ler(&j).is_ok(),
            "{nome}: JSON inválido"
        );
    }
    assert!(
        diferentes.is_empty(),
        "saídas diferentes com observador:\n{}",
        diferentes.join("\n")
    );
}

#[test]
fn retrato_e_explicacao() {
    let codigo = "var v = [3, 1];\nvar i = 0;\ni = i + 1;\nv[0] = 9;\nescreva(v);\n";
    let proj = compilar_projeto(Path::new("t.gandr"), "t.gandr", codigo, &ler_do_disco)
        .ok()
        .unwrap();
    let r = rastrear(&proj, "", &OpcoesRastreio::default());
    assert_eq!(r.saida, "[9, 1]\n");
    assert_eq!(r.passos.len(), 5);
    assert_eq!(explicar(&proj, &r, 0), "o programa começa na linha 1");
    assert_eq!(
        explicar(&proj, &r, 1),
        "linha 1: criou a variável `v` com [3, 1]"
    );
    assert_eq!(
        explicar(&proj, &r, 3),
        "linha 3: a variável `i` passou de 0 para 1"
    );
    assert_eq!(
        explicar(&proj, &r, 4),
        "linha 4: a variável `v` passou de [3, 1] para [9, 1]"
    );
    let ultimo = &r.passos[4].retrato;
    assert_eq!(ultimo.montao.len(), 1);
    assert!(
        ultimo.em_texto().contains("v = → #1"),
        "{}",
        ultimo.em_texto()
    );
}

#[test]
fn locais_so_no_escopo_e_chamadas() {
    let codigo = "função dobro(n: inteiro): inteiro {\n    var r = n * 2;\n    retorna r;\n}\nvar x = dobro(4);\nescreva(x);\n";
    let proj = compilar_projeto(Path::new("t.gandr"), "t.gandr", codigo, &ler_do_disco)
        .ok()
        .unwrap();
    let r = rastrear(&proj, "", &OpcoesRastreio::default());
    let textos: Vec<String> = (0..r.passos.len())
        .map(|k| explicar(&proj, &r, k))
        .collect();
    assert!(
        textos
            .iter()
            .any(|t| t.contains("chamou `dobro` com n = 4")),
        "{textos:#?}"
    );
    assert!(
        textos.iter().any(|t| t.contains("`dobro` terminou")),
        "{textos:#?}"
    );
    // dentro de dobro, antes de `var r`, r não aparece
    let primeiro_em_dobro = r
        .passos
        .iter()
        .find(|p| p.retrato.quadros.len() == 2)
        .unwrap();
    let vars: Vec<&str> = primeiro_em_dobro.retrato.quadros[1]
        .variaveis
        .iter()
        .map(|(n, _)| &**n)
        .collect();
    assert_eq!(vars, vec!["n"]);
}

/// A viagem no tempo (retratos de N em N passos e reexecução) conta a mesma
/// história que o rastreio com retrato a cada passo.
#[test]
fn viagem_no_tempo_igual_ao_rastreio() {
    let _vez = DISCO.lock().unwrap_or_else(|e| e.into_inner());
    use gandr_cli::viagem::{gravar, OpcoesViagem};
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    let mut lista = Vec::new();
    programas(&raiz, &mut lista);
    let mut comparados = 0;
    for p in &lista {
        let texto = std::fs::read_to_string(p).unwrap().replace("\r\n", "\n");
        // Números aleatórios e relógio mudam de uma execução para outra.
        if texto.starts_with("// passos:")
            || texto.contains("importar rede")
            || texto.contains("aleat")
            || texto.contains("tempo.")
            || texto.contains("embaralh")
        {
            continue;
        }
        let entrada = std::fs::read_to_string(p.with_extension("entrada")).unwrap_or_default();
        let nome = p.to_string_lossy().to_string();
        let Ok(proj) = compilar_projeto(p, &nome, &texto, &ler_do_disco) else {
            continue;
        };
        let r = rastrear(
            &proj,
            &entrada,
            &OpcoesRastreio {
                maximo_passos: 400,
                ..Default::default()
            },
        );
        if r.truncado {
            continue;
        }
        let v = gravar(
            &proj,
            &entrada,
            &OpcoesViagem {
                retrato_cada: 7,
                maximo_retratos: 8,
                janela: 10,
                ..Default::default()
            },
        );
        assert_eq!(v.total(), r.passos.len(), "{nome}");
        assert_eq!(v.saida, r.saida, "{nome}");
        let todos = v.explicar_todos();
        assert_eq!(todos.len(), r.passos.len(), "{nome}");
        for (k, frase) in todos.iter().enumerate() {
            assert_eq!(v.marcos[k].trecho, r.passos[k].trecho, "{nome} passo {k}");
            // Os números `#n` vêm do endereço dos objetos, que muda de uma
            // execução para outra.
            let esperado = sem_numeros(&explicar_ate(&proj, &r, k, VALOR_NA_FRASE));
            assert_eq!(sem_numeros(frase), esperado, "{nome} passo {k}");
        }
        // Para trás, um passo de cada vez, como o depurador faz.
        for k in (0..r.passos.len()).rev().step_by(3) {
            assert_eq!(
                sem_numeros(&v.explicar(k)),
                sem_numeros(&explicar_ate(&proj, &r, k, VALOR_NA_FRASE)),
                "{nome} passo {k}"
            );
            let a = v.retrato(k).unwrap();
            let b = &r.passos[k].retrato;
            assert_eq!(a.quadros.len(), b.quadros.len(), "{nome} passo {k}");
            assert_eq!(a.montao.len(), b.montao.len(), "{nome} passo {k}");
        }
        comparados += 1;
    }
    assert!(comparados > 100, "só {comparados} programas comparados");
}

fn sem_numeros(t: &str) -> String {
    let mut s = String::new();
    let mut cs = t.chars().peekable();
    while let Some(c) = cs.next() {
        s.push(c);
        if c == '#' {
            while cs.peek().is_some_and(|d| d.is_ascii_digit()) {
                cs.next();
            }
        }
    }
    s
}

/// Sem teto de 10000 passos: um laço longo é gravado inteiro, com poucos
/// retratos guardados, e qualquer passo pode ser visto.
#[test]
fn viagem_sem_teto_de_passos() {
    use gandr_cli::viagem::{gravar, OpcoesViagem};
    let codigo = "var s = 0;\npara i de 1 até 30000 {\n    s = s + i;\n}\nescreva(s);\n";
    let proj = compilar_projeto(
        Path::new("longo.gandr"),
        "longo.gandr",
        codigo,
        &ler_do_disco,
    )
    .ok()
    .unwrap();
    let v = gravar(&proj, "", &OpcoesViagem::default());
    assert!(!v.truncado);
    assert!(v.total() > 60_000, "{}", v.total());
    assert!(v.retratos_guardados() <= 512);
    assert_eq!(v.saida, "450015000\n");
    let k = v.total() - 2;
    let antes = v.reexecucoes.get();
    let r = v.retrato(k).unwrap();
    assert!(r.em_texto().contains("s = "));
    // Voltando um passo, a janela já tem o retrato: não reexecuta.
    let _ = v.retrato(k - 1).unwrap();
    let _ = v.retrato(k - 2).unwrap();
    assert!(v.reexecucoes.get() <= antes + 1);
    assert!(v.explicar(k).contains("linha"));
}

/// A mesma semente dá a mesma execução, e a reexecução respeita a semente.
#[test]
fn viagem_repete_os_numeros_aleatorios() {
    use gandr_cli::viagem::{gravar, OpcoesViagem};
    let codigo =
        "var x = 0;\npara i de 1 até 50 {\n    x = aleatório.inteiro(1, 1000);\n}\nescreva(x);\n";
    let proj = compilar_projeto(Path::new("a.gandr"), "a.gandr", codigo, &ler_do_disco)
        .ok()
        .unwrap();
    let opcoes = OpcoesViagem {
        retrato_cada: 1000,
        semente: Some(7),
        ..Default::default()
    };
    let v = gravar(&proj, "", &opcoes);
    let ultimo = v.total() - 1;
    let r = v.retrato(ultimo).unwrap();
    let x = r
        .globais
        .iter()
        .find(|(n, _)| &**n == "x")
        .map(|(_, v)| format!("{v:?}"))
        .unwrap();
    assert!(x.contains(v.saida.trim()), "{x} / {}", v.saida);
    assert_eq!(gravar(&proj, "", &opcoes).saida, v.saida);
}

#[test]
fn rastro_json_leva_os_desenhos() {
    let codigo = String::from(
        "classe Nó {\n    valor: inteiro;\n    próximo: Nó? = nulo;\n    construtor(v: inteiro) { isto.valor = v; }\n}\n@visualizar(como: \"lista\")\nclasse Lista {\n    cabeça: Nó? = nulo;\n}\nvar l = novo Lista();\nl.cabeça = novo Nó(4);\ndestacar(l, \"atual\", l.cabeça);\nescreva(1);\n",
    );
    let proj = compilar_projeto(Path::new("t.gandr"), "t.gandr", &codigo, &ler_do_disco)
        .ok()
        .unwrap();
    let r = rastrear(&proj, "", &OpcoesRastreio::default());
    let j = rastro_json(&proj, &r);
    let passos = j.obter("passos").and_then(|p| p.lista()).unwrap();
    // Antes de criar a lista não há desenho; no fim, a lista com o nó destacado.
    assert!(passos[0].obter("desenhos").is_none());
    let ultimo = passos.last().unwrap();
    let ds = ultimo.obter("desenhos").and_then(|d| d.lista()).unwrap();
    assert_eq!(ds.len(), 1);
    let d = &ds[0];
    assert_eq!(d.obter("forma").and_then(|f| f.texto()), Some("lista"));
    assert_eq!(d.obter("titulo").and_then(|f| f.texto()), Some("Lista #1"));
    let texto = d.obter("texto").and_then(|f| f.texto()).unwrap();
    assert!(texto.contains("●4") && texto.contains("● atual"), "{texto}");
    let cena = d.obter("cena").unwrap();
    let pecas = cena.obter("pecas").and_then(|p| p.lista()).unwrap();
    assert!(pecas
        .iter()
        .any(|p| p.obter("destaque").and_then(|c| c.texto()).is_some()));
    let legenda = cena.obter("legenda").and_then(|p| p.lista()).unwrap();
    assert_eq!(
        legenda[0].obter("rotulo").and_then(|r| r.texto()),
        Some("atual")
    );
}

/// Voltar no tempo reexecuta o programa, mas não grava o disco de novo nem
/// lê o que a primeira execução deixou: o passo mostrado é o que aconteceu.
#[test]
fn voltar_no_tempo_nao_mexe_no_disco_de_novo() {
    use gandr_cli::viagem::{gravar, OpcoesViagem};
    let pasta = std::env::temp_dir().join(format!("gandr_viagem_disco_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let arq = pasta.join("contagem.txt");
    let c = arq.to_string_lossy().replace('\\', "/");
    let codigo = format!(
        "importar arquivos;\nvar antes = arquivos.existe(\"{c}\");\narquivos.acrescentar(\"{c}\", \"a\");\nvar lido = arquivos.ler(\"{c}\");\nescreva(antes, lido);\n"
    );
    let proj = compilar_projeto(
        Path::new("disco.gandr"),
        "disco.gandr",
        &codigo,
        &ler_do_disco,
    )
    .ok()
    .unwrap();
    let opcoes = OpcoesViagem {
        retrato_cada: 1000,
        ..Default::default()
    };
    let v = gravar(&proj, "", &opcoes);
    assert_eq!(v.saida, "falso a\n");
    let antes = v.reexecucoes.get();
    for k in (0..v.total()).rev() {
        let r = v.retrato(k).unwrap().em_texto();
        assert!(!r.contains("verdadeiro"), "passo {k}: {r}");
        assert!(!r.contains("\"aa\""), "passo {k}: {r}");
    }
    assert!(v.reexecucoes.get() > antes, "o teste precisa reexecutar");
    assert_eq!(std::fs::read_to_string(&arq).unwrap(), "a");
    let _ = std::fs::remove_dir_all(&pasta);
}

/// Um campo que muda dentro do objeto é uma mudança na memória, e a frase diz qual.
#[test]
fn a_explicacao_diz_o_campo_que_mudou() {
    let codigo = "classe Conta { publico saldo: inteiro = 100; }\nvar c = novo Conta();\nvar m = [[1, 2]];\nc.saldo = 80;\nm[0][1] = 5;\nescreva(c.saldo);\n";
    let proj = compilar_projeto(Path::new("t.gandr"), "t.gandr", codigo, &ler_do_disco)
        .ok()
        .unwrap();
    let r = rastrear(&proj, "", &OpcoesRastreio::default());
    let falas: Vec<String> = (1..r.passos.len())
        .map(|k| explicar(&proj, &r, k))
        .collect();
    assert!(
        falas.contains(&"linha 4: `saldo` de Conta passou de 100 para 80".to_string()),
        "{falas:?}"
    );
    assert!(!falas.iter().any(|f| f.contains("sem mudar")), "{falas:?}");
}
