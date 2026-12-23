//! Testes de [`crate::despachar`]: o caminho do app de computador precisa
//! responder o mesmo JSON que o `gandr.wasm`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use gandr_cli::json::Json;

use crate::despachar;

fn textos(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|x| x.to_string()).collect()
}

fn ler(s: &str) -> Json {
    Json::ler(s).expect("resposta em JSON")
}

#[test]
fn responde_o_mesmo_json_das_funcoes() {
    let codigo = "var x = 2;\nescreva(x * 3);\n";
    assert_eq!(
        despachar("verificar", &textos(&[codigo]), &[]),
        crate::verificar(codigo).escrever()
    );
    assert_eq!(
        despachar("formatar", &textos(&[codigo]), &[]),
        crate::formatar(codigo).escrever()
    );
    let r = ler(&despachar("executar", &textos(&[codigo, ""]), &[0.0]));
    assert_eq!(r.obter("saida").and_then(Json::texto), Some("6\n"));
    assert_eq!(despachar("versao", &[], &[]), crate::versao());
}

#[test]
fn projeto_e_entrada_interativa() {
    let p = r#"{"principal":"programa.gandr","arquivos":{"programa.gandr":"var n = leia();\nescreva(\"oi, ${n}\");\n"}}"#;
    let r = ler(&despachar(
        "executar_interativo",
        &textos(&[p, "", r#"["Ana"]"#]),
        &[0.0, 0.0],
    ));
    assert_eq!(r.obter("saida").and_then(Json::texto), Some("oi, Ana\n"));
    let ruim = ler(&despachar("verificar_projeto", &textos(&["{"]), &[]));
    assert!(ruim.obter("erro_interno").is_some());
}

#[test]
fn nome_desconhecido_vira_erro_interno() {
    let r = ler(&despachar("apagar_tudo", &[], &[]));
    let m = r.obter("erro_interno").and_then(Json::texto).unwrap();
    assert!(m.contains("apagar_tudo"), "{m}");
}

#[test]
fn visualg_aberto_no_app_aponta_a_linha_do_alg() {
    let alg = "algoritmo \"soma\"\nvar\n   a: inteiro\ninicio\n   a <- 2\n   escreval(a +)\nfimalgoritmo\n";
    let r = ler(&despachar("traduzir", &textos(&["visualg", alg]), &[]));
    let ds = r.obter("diagnosticos").and_then(Json::lista).unwrap();
    let linha = ds
        .iter()
        .find_map(|d| d.obter("linha").and_then(Json::inteiro))
        .unwrap_or_else(|| panic!("sem diagnóstico com linha: {}", r.escrever()));
    assert_eq!(linha, 6, "{}", r.escrever());
}

#[test]
fn parar_interrompe_um_laco_infinito() {
    let sinal = Arc::new(AtomicBool::new(false));
    let s = sinal.clone();
    let execucao = std::thread::spawn(move || {
        gandr_vm::definir_parada(Some(s));
        let inicio = Instant::now();
        let r = despachar(
            "executar",
            &textos(&["var i = 0;\nenquanto verdadeiro {\n    i = i + 1;\n}\n", ""]),
            &[1e15],
        );
        (r, inicio.elapsed())
    });
    std::thread::sleep(Duration::from_millis(150));
    sinal.store(true, Ordering::Relaxed);
    let (r, tempo) = execucao.join().unwrap();
    assert!(r.contains("E3022"), "{r}");
    assert!(tempo < Duration::from_secs(5), "{tempo:?}");
}

#[test]
fn parar_interrompe_um_dormir_longo() {
    let sinal = Arc::new(AtomicBool::new(false));
    let s = sinal.clone();
    let execucao = std::thread::spawn(move || {
        gandr_vm::definir_parada(Some(s));
        let inicio = Instant::now();
        let r = despachar(
            "executar",
            &textos(&[
                "importar tempo;\nescreva(\"vai\");\ntempo.dormir(600000);\nescreva(\"não\");\n",
                "",
            ]),
            &[1e15],
        );
        (r, inicio.elapsed())
    });
    std::thread::sleep(Duration::from_millis(200));
    sinal.store(true, Ordering::Relaxed);
    let (r, tempo) = execucao.join().unwrap();
    assert!(r.contains("E3022"), "{r}");
    assert!(r.contains("vai") && !r.contains("não"), "{r}");
    assert!(tempo < Duration::from_secs(2), "{tempo:?}");
}

#[test]
fn a_mesma_semente_da_os_mesmos_numeros() {
    let codigo = "escreva(aleatórioEntre(1, 1000000));\n";
    let rodar = || {
        let r = crate::despachar::com_semente(Some(12345.0), || {
            despachar("executar", &textos(&[codigo, ""]), &[0.0])
        });
        let saida = ler(&r)
            .obter("saida")
            .and_then(Json::texto)
            .map(String::from);
        saida.unwrap_or_else(|| panic!("sem saída: {r}"))
    };
    let a = rodar();
    assert!(!a.trim().is_empty());
    assert_eq!(a, rodar());
}

#[test]
fn no_app_a_caixa_fica_fechada_como_no_navegador() {
    use crate::despachar::{chamar, Chamada};
    let c = |codigo: &str| Chamada {
        nome: "executar".into(),
        textos: textos(&[codigo, ""]),
        ..Chamada::default()
    };
    let codigo_do_erro = |r: &str| {
        ler(r)
            .obter("erro")
            .and_then(|e| e.obter("codigo"))
            .and_then(Json::texto)
            .map(String::from)
    };
    let disco = chamar(
        &c("importar arquivos;\nescreva(arquivos.ler(\"Cargo.toml\"));\n"),
        None,
    );
    // os arquivos são os do projeto, nunca os do computador
    assert_eq!(codigo_do_erro(&disco).as_deref(), Some("E3060"), "{disco}");
    let rede = chamar(
        &c("importar rede;\nrede.obter(\"http://localhost:9/\");\n"),
        None,
    );
    assert_eq!(codigo_do_erro(&rede).as_deref(), Some("E3064"), "{rede}");
    let processo = chamar(
        &c("importar sistema;\nsistema.executar(\"ls\", []);\n"),
        None,
    );
    assert_eq!(
        codigo_do_erro(&processo).as_deref(),
        Some("E3064"),
        "{processo}"
    );
    // fora de chamar (a linha de comando), a caixa continua aberta
    assert!(!gandr_vm::ambiente::caixa_fechada());
}

#[test]
fn no_app_os_nucleos_tambem_ficam_com_a_caixa_fechada() {
    use crate::despachar::{chamar, Chamada};
    // o botão Executar: executar_interativo sem limite de passos, que liga os
    // núcleos
    let c = |codigo: &str| Chamada {
        nome: "executar_interativo".into(),
        textos: textos(&[
            &format!(
                "{{\"arquivos\":{{\"p.gandr\":{}}}}}",
                Json::from(codigo).escrever()
            ),
            "",
            "[]",
        ]),
        numeros: vec![0.0, crate::SEM_LIMITE as f64],
        semente: None,
    };
    let laco = chamar(
        &c("importar arquivos;\nparalelo para cada i em 0..8 {\n    escreva(arquivos.ler(\"Cargo.toml\"));\n}\n"),
        None,
    );
    assert!(laco.contains("E3060"), "{laco}");
    let tarefa = chamar(
        &c("importar sistema;\nvar t = tarefa sistema.executar(\"ls\", []);\nescreva(aguardar t);\n"),
        None,
    );
    assert!(tarefa.contains("E3064"), "{tarefa}");
    let soma = chamar(
        &c("paralelo para cada i em 0..1000 {\n    var x = i * 2;\n}\nescreva(\"ok\");\n"),
        None,
    );
    assert!(soma.contains("ok"), "{soma}");
    assert!(!gandr_vm::ambiente::caixa_fechada());
}

#[test]
fn panico_vira_erro_interno() {
    use crate::despachar::{chamar, Chamada};
    let c = Chamada {
        nome: "executar_interativo".into(),
        textos: textos(&[r#"{"arquivos":{"p.gandr":"var a = leia();\n"}}"#, "", "[]"]),
        numeros: vec![1.0, 0.0],
        semente: None,
    };
    let r = chamar(&c, Some(Box::new(|_: &str| panic!("a página caiu"))));
    let m = ler(&r)
        .obter("erro_interno")
        .and_then(Json::texto)
        .map(String::from);
    assert!(m.is_some_and(|m| m.contains("a página caiu")), "{r}");
}

#[test]
fn aba_big_o_lista_e_mede() {
    let codigo = "função buscaLinear(v: inteiro[], alvo: inteiro): inteiro {\n    para i de 0 até tamanho(v) - 1 {\n        se v[i] == alvo { retorna i; }\n    }\n    retorna -1;\n}\n";
    let p = Json::objeto()
        .com("principal", "p.gandr")
        .com("arquivos", Json::objeto().com("p.gandr", codigo))
        .escrever();
    let r = ler(&despachar("complexidade_funcoes", &textos(&[&p]), &[]));
    let f = &r.obter("funcoes").and_then(Json::lista).unwrap()[0];
    assert_eq!(f.obter("nome").and_then(Json::texto), Some("buscaLinear"));
    let palpite = f.obter("palpite").unwrap();
    assert_eq!(palpite.obter("notacao").and_then(Json::texto), Some("O(n)"));
    assert_eq!(f.obter("casos").and_then(Json::lista).unwrap().len(), 3);
    let m = ler(&despachar(
        "complexidade_medir",
        &textos(&[&p, "buscaLinear", "invertida"]),
        &[],
    ));
    assert_eq!(m.obter("erro"), Some(&Json::Nulo), "{}", m.escrever());
    let ajuste = m.obter("ajuste").unwrap();
    assert_eq!(ajuste.obter("notacao").and_then(Json::texto), Some("O(n)"));
    let pontos = m.obter("pontos").and_then(Json::lista).unwrap();
    assert_eq!(pontos.len(), 9);
    assert_eq!(pontos[8].obter("n").and_then(Json::numero), Some(100000.0));
    let ruim = ler(&despachar(
        "complexidade_medir",
        &textos(&[&p, "buscaLinear", "de lado"]),
        &[],
    ));
    assert!(ruim
        .obter("erro")
        .and_then(Json::texto)
        .unwrap()
        .contains("caso desconhecido"));
    assert_eq!(crate::complexidade_web::milhar(1234567), "1.234.567");
    assert_eq!(crate::complexidade_web::milhar(999), "999");
}

#[test]
fn uml_lista_os_14_e_gera_o_saque() {
    let tipos = ler(&despachar("uml_tipos", &[], &[]));
    let lista = tipos.obter("tipos").and_then(Json::lista).unwrap();
    assert_eq!(lista.len(), 14);
    let banco = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../exemplos/poo/banco.gandr"
    ))
    .unwrap();
    let p = Json::objeto()
        .com("principal", "banco.gandr")
        .com(
            "arquivos",
            Json::objeto().com("banco.gandr", banco.as_str()),
        )
        .escrever();
    let r = ler(&despachar(
        "uml_gerar",
        &textos(&[&p, "sequencia", "sacar", ""]),
        &[],
    ));
    assert_eq!(
        r.obter("compilou"),
        Some(&Json::Logico(true)),
        "{}",
        r.escrever()
    );
    let svg = r.obter("svg").and_then(Json::texto).unwrap();
    assert!(svg.starts_with("<svg") && svg.contains("sacar("));
    let d = ler(r.obter("diagrama").and_then(Json::texto).unwrap());
    assert_eq!(d.obter("origem").and_then(Json::texto), Some("execucao"));
    let ruim = ler(&despachar(
        "uml_gerar",
        &textos(&[&p, "naoExiste", "", ""]),
        &[],
    ));
    assert!(ruim.obter("erro").and_then(Json::texto).is_some());
}
