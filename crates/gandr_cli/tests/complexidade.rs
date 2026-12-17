//! A aba Big O da IDE: as quatro funções de `exemplos/complexidade/` têm de dar a
//! ordem certa nos três casos (aleatória, já ordenada, invertida), inclusive a
//! inserção num vetor já ordenado, que é O(n). O palpite pela leitura dos laços
//! também tem de acertar.

use gandr_cli::complexidade::{self, Caso, Entrada, Parada};
use std::fs;
use std::path::Path;

fn projeto(texto: &str) -> gandr_cli::Projeto {
    let ler = |_: &Path| None;
    gandr_cli::compilar_projeto(Path::new("prog.gandr"), "prog.gandr", texto, &ler)
        .unwrap_or_else(|(_, d)| panic!("{d:?}"))
}

fn exemplo() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../exemplos/complexidade/buscas_e_ordenacoes.gandr"),
    )
    .unwrap()
}

const CASOS: [Caso; 3] = [Caso::Aleatoria, Caso::Ordenada, Caso::Invertida];

fn ordem(texto: &str, funcao: &str, caso: Caso) -> String {
    let p = projeto(texto);
    let m = complexidade::medir(&p, texto, funcao, caso, complexidade::ORCAMENTO_PASSOS)
        .unwrap_or_else(|e| panic!("{funcao}: {e}"));
    let pontos: Vec<(i64, u64)> = m.pontos.iter().map(|p| (p.n, p.operacoes())).collect();
    let a = m
        .ajuste
        .unwrap_or_else(|| panic!("{funcao} {caso:?} sem ajuste: {pontos:?}"));
    eprintln!(
        "{funcao} {caso:?}: {} erro {:.3} parou {:?} {pontos:?}",
        a.ordem.notacao, a.erro, m.parada
    );
    a.ordem.notacao.to_string()
}

#[test]
fn busca_linear_e_linear_nos_tres_casos() {
    let t = exemplo();
    for c in CASOS {
        assert_eq!(ordem(&t, "buscaLinear", c), "O(n)", "{c:?}");
    }
}

#[test]
fn busca_binaria_e_logaritmica_nos_tres_casos() {
    let t = exemplo();
    for c in CASOS {
        assert_eq!(ordem(&t, "buscaBinaria", c), "O(log n)", "{c:?}");
    }
}

#[test]
fn insercao_e_linear_no_vetor_ordenado_e_quadratica_nos_outros() {
    let t = exemplo();
    assert_eq!(ordem(&t, "ordenarPorInsercao", Caso::Aleatoria), "O(n²)");
    assert_eq!(ordem(&t, "ordenarPorInsercao", Caso::Ordenada), "O(n)");
    assert_eq!(ordem(&t, "ordenarPorInsercao", Caso::Invertida), "O(n²)");
}

#[test]
fn merge_sort_e_n_log_n_nos_tres_casos() {
    let t = exemplo();
    for c in CASOS {
        assert_eq!(
            ordem(&t, "ordenarPorIntercalacao", c),
            "O(n log n)",
            "{c:?}"
        );
    }
}

#[test]
fn palpite_pela_leitura_dos_lacos() {
    let t = exemplo();
    let fs = complexidade::funcoes(&t);
    let palpite = |nome: &str| {
        fs.iter()
            .find(|f| f.nome == nome)
            .unwrap_or_else(|| panic!("sem {nome}"))
            .palpite
            .clone()
    };
    assert_eq!(palpite("buscaLinear").notacao, "O(n)");
    assert_eq!(palpite("buscaBinaria").notacao, "O(log n)");
    assert_eq!(palpite("buscaBinaria").motivo, "laço que corta pela metade");
    let ins = palpite("ordenarPorInsercao");
    assert_eq!(ins.notacao, "O(n²)");
    assert_eq!(ins.motivo, "um laço dentro de outro");
    assert_eq!(ins.linhas, vec![33, 36]);
    assert_eq!(palpite("intercalar").notacao, "O(n)");
    let ms = palpite("ordenarPorIntercalacao");
    assert_eq!(ms.notacao, "O(n log n)", "{ms:?}");
}

#[test]
fn entradas_geradas_pelo_tipo_e_pelo_nome() {
    let t = exemplo();
    let fs = complexidade::funcoes(&t);
    let f = |nome: &str| fs.iter().find(|f| f.nome == nome).unwrap();
    let bl = f("buscaLinear");
    assert_eq!(bl.parametros[0].2, Some(Entrada::Vetor));
    assert_eq!(bl.parametros[1].2, Some(Entrada::Ausente));
    assert_eq!(bl.casos, CASOS.to_vec());
    // dois vetores: o aluno escreve o gerador
    assert!(f("intercalar").casos.is_empty());
    assert!(f("intercalar")
        .motivo
        .as_deref()
        .unwrap()
        .contains("entradaIntercalar"));
    assert_eq!(
        f("ordenarPorIntercalacao").biblioteca,
        vec!["vetor()".to_string()]
    );
}

#[test]
fn vetores_dos_casos() {
    assert_eq!(
        complexidade::vetor_do_caso(4, Caso::Ordenada),
        vec![0, 2, 4, 6]
    );
    assert_eq!(
        complexidade::vetor_do_caso(4, Caso::Invertida),
        vec![6, 4, 2, 0]
    );
    let mut a = complexidade::vetor_do_caso(1000, Caso::Aleatoria);
    assert_ne!(a, complexidade::vetor_do_caso(1000, Caso::Ordenada));
    assert_eq!(a, complexidade::vetor_do_caso(1000, Caso::Aleatoria));
    a.sort();
    assert_eq!(a, complexidade::vetor_do_caso(1000, Caso::Ordenada));
}

#[test]
fn so_inteiros_e_exponencial_com_n_pequeno() {
    let t = "função fib(n: inteiro): inteiro {\n    se n < 2 { retorna n; }\n    retorna fib(n - 1) + fib(n - 2);\n}\n\nfunção soma(n: inteiro): inteiro {\n    var s = 0;\n    para i de 1 até n { s += i; }\n    retorna s;\n}\n";
    let fs = complexidade::funcoes(t);
    let fib = fs.iter().find(|f| f.nome == "fib").unwrap();
    assert_eq!(fib.casos, vec![Caso::Unico]);
    assert_eq!(fib.palpite.notacao, "O(2ⁿ)");
    assert_eq!(ordem(t, "fib", Caso::Unico), "O(2ⁿ)");
    let p = projeto(t);
    let m = complexidade::medir(&p, t, "fib", Caso::Unico, complexidade::ORCAMENTO_PASSOS).unwrap();
    assert!(
        matches!(m.parada, Some(Parada::Orcamento { .. })),
        "{:?}",
        m.parada
    );
    assert_eq!(ordem(t, "soma", Caso::Unico), "O(n)");
}

#[test]
fn gerador_escrito_pelo_aluno() {
    let t = "classe Pilha {\n    itens: inteiro[] = [];\n}\n\nfunção somaPilha(p: Pilha): inteiro {\n    var s = 0;\n    para x em p.itens { s += x; }\n    retorna s;\n}\n\nfunção entradaSomaPilha(n: inteiro, ordem: texto): Pilha {\n    var p = novo Pilha();\n    para i de 1 até n { p.itens.adicionar(i); }\n    retorna p;\n}\n";
    let fs = complexidade::funcoes(t);
    assert_eq!(fs.len(), 1, "o gerador não aparece sozinho");
    assert_eq!(fs[0].gerador.as_deref(), Some("entradaSomaPilha"));
    assert_eq!(fs[0].casos, CASOS.to_vec());
    assert_eq!(ordem(t, "somaPilha", Caso::Ordenada), "O(n)");
}

#[test]
fn erro_na_funcao_diz_o_tamanho() {
    let t = "função primeiro(v: inteiro[]): inteiro {\n    retorna v[tamanho(v) * 0 + 50];\n}\n";
    let p = projeto(t);
    let m = complexidade::medir(
        &p,
        t,
        "primeiro",
        Caso::Ordenada,
        complexidade::ORCAMENTO_PASSOS,
    )
    .unwrap();
    match m.parada {
        Some(Parada::Erro { n, .. }) => assert_eq!(n, 10),
        outro => panic!("{outro:?}"),
    }
}
