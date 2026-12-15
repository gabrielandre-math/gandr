//! O rastreio observa sem mudar o comportamento: todo programa de conformidade
//! escreve exatamente o mesmo com e sem observador. Também confere o retrato da
//! memória e a explicação dos passos num programa pequeno.

use gandr_cli::rastreio::{explicar, rastrear, rastro_json, OpcoesRastreio};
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

#[test]
fn observar_nao_muda_a_saida() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    let mut lista = Vec::new();
    programas(&raiz, &mut lista);
    let mut diferentes = Vec::new();
    for p in &lista {
        let texto = std::fs::read_to_string(p).unwrap().replace("\r\n", "\n");
        if texto.starts_with("// passos:") {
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
    let codigo = "var v = [3, 1]\nvar i = 0\ni = i + 1\nv[0] = 9\nescreva(v)\n";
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
    let codigo = "função dobro(n: inteiro): inteiro {\n    var r = n * 2\n    retorna r\n}\nvar x = dobro(4)\nescreva(x)\n";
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
