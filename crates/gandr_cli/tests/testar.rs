//! `gandr testar`: arquivos `*.teste.gandr`, formatos de relatório e cobertura.

use gandr_cli::cobertura::Cobertura;
use gandr_cli::json::Json;
use gandr_cli::testes::{self, OpcoesTestes};
use gandr_padrao::testador::Situacao;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn exemplos() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/testes")
}

/// Pasta temporária com os arquivos dados.
fn pasta_com(nome: &str, arquivos: &[(&str, &str)]) -> PathBuf {
    let p = std::env::temp_dir().join(format!("gandr-testar-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    for (n, t) in arquivos {
        std::fs::write(p.join(n), t).unwrap();
    }
    p
}

const COM_FALHAS: &str = r#"importar { teste, grupo, afirmar } de testes;

teste("passa", função() { afirmar.igual(1 + 1, 2); });

grupo("vetores", função() {
    teste("estrutural", função() {
        escreva("olhando o vetor");
        afirmar.igual([1, 2, 3], [1, 2, 5]);
    });
    teste.pular("depois", função() { afirmar.erro("não roda"); });
});

teste("laço infinito", função() {
    var i = 0;
    enquanto i < 1 { i = i * 1; }
});

@teste
função anotada() {
    afirmar.falso(verdadeiro, "com mensagem");
}
"#;

#[test]
fn exemplos_passam() {
    let arquivos = testes::achar_arquivos(&[exemplos().to_string_lossy().to_string()]);
    assert_eq!(arquivos.len(), 2, "{arquivos:?}");
    let opcoes = OpcoesTestes::default();
    let mut total = 0;
    for a in &arquivos {
        let r = testes::testar_arquivo(a, &opcoes, None);
        assert!(r.erro.is_none(), "{}: {:?}", r.arquivo, r.erro);
        for t in &r.testes {
            assert_eq!(
                t.resultado.situacao,
                Situacao::Passou,
                "{}: {:?}",
                t.resultado.nome_completo(),
                t.resultado.mensagem
            );
        }
        total += r.testes.len();
    }
    // 11 da calculadora, 1 de afirmar.saída e 1 com @teste
    assert_eq!(total, 13);
}

#[test]
fn falhas_pulados_limite_e_anotacao() {
    let p = pasta_com("falhas", &[("a.teste.gandr", COM_FALHAS)]);
    let opcoes = OpcoesTestes {
        passos_por_teste: Some(50_000),
        ..Default::default()
    };
    let r = testes::testar_arquivo(&p.join("a.teste.gandr"), &opcoes, None);
    assert!(r.erro.is_none(), "{:?}", r.erro);
    let nomes: Vec<String> = r
        .testes
        .iter()
        .map(|t| t.resultado.nome_completo())
        .collect();
    assert_eq!(
        nomes,
        [
            "passa",
            "vetores > estrutural",
            "vetores > depois",
            "laço infinito",
            "anotada"
        ]
    );
    assert_eq!(r.contar(Situacao::Passou), 1);
    assert_eq!(r.contar(Situacao::Falhou), 3);
    assert_eq!(r.contar(Situacao::Pulado), 1);
    assert!(r.falhou());

    let estrutural = &r.testes[1];
    let m = estrutural.resultado.mensagem.as_deref().unwrap();
    assert!(m.starts_with("na posição 2: esperava 5, veio 3"), "{m}");
    assert_eq!(estrutural.resultado.saida, "olhando o vetor\n");
    assert_eq!(estrutural.local.as_ref().unwrap().1, 8);

    let laco = r.testes[3].resultado.mensagem.as_deref().unwrap();
    assert!(laco.contains("limite de 50.000 passos"), "{laco}");

    let anotada = r.testes[4].resultado.mensagem.as_deref().unwrap();
    assert_eq!(anotada, "com mensagem\nesperava falso, veio verdadeiro");

    // filtro pelo nome completo, sem diferença de acentos e maiúsculas
    let opcoes = OpcoesTestes {
        filtro: Some("VETORES".into()),
        ..Default::default()
    };
    let r = testes::testar_arquivo(&p.join("a.teste.gandr"), &opcoes, None);
    let rodados: Vec<&str> = r.testes.iter().map(|t| t.resultado.nome.as_str()).collect();
    assert_eq!(rodados, ["estrutural", "depois"]);
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn formatos_de_relatorio() {
    let p = pasta_com("formatos", &[("a.teste.gandr", COM_FALHAS)]);
    let opcoes = OpcoesTestes {
        passos_por_teste: Some(50_000),
        ..Default::default()
    };
    let r = vec![testes::testar_arquivo(
        &p.join("a.teste.gandr"),
        &opcoes,
        None,
    )];

    let texto = testes::formato_texto(&r, Duration::from_millis(3), testes::Cores(false));
    assert!(texto.contains("✓ passa"), "{texto}");
    assert!(texto.contains("✗ estrutural"));
    assert!(texto.contains("○ depois (pulado)"));
    assert!(texto.contains("5 testes, 1 passou, 3 falharam, 1 pulado"));
    assert!(texto.contains("o teste escreveu:"));

    let tap = testes::tap(&testes::suites(&r));
    assert!(tap.starts_with("TAP version 13\n1..5\n"), "{tap}");
    assert!(tap.contains("ok 1 - "));
    assert!(tap.contains("not ok 2 - "));
    assert!(tap.contains("# SKIP"));

    let junit = testes::junit(&testes::suites(&r));
    assert!(junit.starts_with("<?xml"));
    assert!(junit.contains("tests=\"5\" failures=\"3\""), "{junit}");
    assert!(junit.contains("<skipped"));

    let json = testes::formato_json(&r, Duration::from_millis(3));
    let j = Json::ler(&json).expect("JSON válido");
    let texto_j = format!("{j:?}");
    assert!(texto_j.contains("gandr-testes-1"));
    assert!(json.contains("\"falharam\":3"), "{json}");
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn arquivo_que_nao_compila() {
    let p = pasta_com(
        "erro",
        &[(
            "b.teste.gandr",
            "importar { teste } de testes;\nteste(\"x\", função() { var a: inteiro = \"t\"; });\n",
        )],
    );
    let r = testes::testar_arquivo(&p.join("b.teste.gandr"), &OpcoesTestes::default(), None);
    assert!(r.testes.is_empty());
    assert!(r.erro.as_deref().unwrap().contains("E2003"), "{:?}", r.erro);
    assert!(r.falhou());
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn cobertura_por_linha_e_lcov() {
    let p = pasta_com(
        "cobertura",
        &[
            (
                "conta.gandr",
                "exportar função sinal(n: inteiro): texto {\n    se n > 0 {\n        retorna \"positivo\";\n    }\n    retorna \"outro\";\n}\n",
            ),
            (
                "conta.teste.gandr",
                "importar { teste, afirmar } de testes;\nimportar { sinal } de \"conta\";\nteste(\"positivo\", função() { afirmar.igual(sinal(3), \"positivo\"); });\n",
            ),
        ],
    );
    let mut cob = Cobertura::default();
    let r = testes::testar_arquivo(
        &p.join("conta.teste.gandr"),
        &OpcoesTestes::default(),
        Some(&mut cob),
    );
    assert!(!r.falhou(), "{:?}", r.erro);
    let relatados = cob.relatados();
    assert_eq!(relatados.len(), 1, "só o módulo testado entra no relatório");
    let (nome, arq) = relatados[0];
    assert!(nome.ends_with("conta.gandr"));
    // a linha 5 (retorna "outro") nunca rodou
    assert_eq!(arq.linhas.get(&5), Some(&0));
    assert!(arq.linhas.get(&3).copied().unwrap_or(0) > 0);
    assert!(arq.executadas() < arq.executaveis());

    let lcov = cob.lcov(&|n: &str| n.to_string());
    assert!(lcov.starts_with("TN:\nSF:"), "{lcov}");
    assert!(lcov.contains("DA:5,0\n"));
    assert!(lcov.trim_end().ends_with("end_of_record"));
    let resumo = cob.resumo(&|n: &str| n.to_string());
    assert!(resumo.contains("Cobertura por linha:"));
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn comando_testar_codigo_de_saida() {
    let bin = env!("CARGO_BIN_EXE_gandr");
    let ok = std::process::Command::new(bin)
        .arg("testar")
        .arg(exemplos())
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "{}",
        String::from_utf8_lossy(&ok.stdout)
    );
    assert!(String::from_utf8_lossy(&ok.stdout).contains("13 testes, 13 passaram"));

    let p = pasta_com("saida", &[("a.teste.gandr", COM_FALHAS)]);
    let falha = std::process::Command::new(bin)
        .arg("testar")
        .arg(&p)
        .arg("--passos")
        .arg("50000")
        .arg("--formato")
        .arg("junit")
        .arg("--saida")
        .arg(p.join("relatorio.xml"))
        .output()
        .unwrap();
    assert_eq!(falha.status.code(), Some(1));
    assert!(std::fs::read_to_string(p.join("relatorio.xml"))
        .unwrap()
        .contains("<testsuites"));
    let _ = std::fs::remove_dir_all(&p);
}

const COM_EXEMPLOS: &str = r#"escreva("carregando");

/// Dobra um número.
/// @exemplo
/// escreva(dobro(4))
/// => 8
/// @exemplo
/// escreva(dobro(-1))
/// => -3
função dobro(n: inteiro): inteiro {
    retorna n * 2;
}

/**
 * Um ponto no plano.
 * @exemplo
 * var p = Ponto(x: 1, y: 2)
 * escreva(p.x + p.y)
 * escreva("fim")
 * => 3
 * => fim
 */
registro Ponto { x: inteiro, y: inteiro; }

/// Divide sem cuidado.
/// @exemplo
/// dividir(1.0, 0.0)
função dividir(a: real, b: real): real {
    retorna a / b;
}
"#;

#[test]
fn exemplos_da_documentacao() {
    let p = pasta_com(
        "doctest",
        &[
            ("lib.gandr", COM_EXEMPLOS),
            ("sem.gandr", "escreva(1);\n"),
            (
                "a.teste.gandr",
                "/// @exemplo\n/// escreva(1)\nvar x = 1;\n",
            ),
        ],
    );
    let achados = gandr_cli::doctest::achar_arquivos(&[p.to_string_lossy().to_string()]);
    assert_eq!(achados, vec![p.join("lib.gandr")]);
    let r = gandr_cli::doctest::testar_arquivo(&achados[0], &OpcoesTestes::default());
    assert!(r.erro.is_none(), "{:?}", r.erro);
    let nomes: Vec<String> = r
        .testes
        .iter()
        .map(|t| t.resultado.nome_completo())
        .collect();
    assert_eq!(
        nomes,
        [
            "exemplos > exemplo 1 de dobro",
            "exemplos > exemplo 2 de dobro",
            "exemplos > exemplo de Ponto",
            "exemplos > exemplo de dividir",
        ]
    );
    let s: Vec<Situacao> = r.testes.iter().map(|t| t.resultado.situacao).collect();
    assert_eq!(
        s,
        [
            Situacao::Passou,
            Situacao::Falhou,
            Situacao::Passou,
            Situacao::Falhou
        ]
    );
    let errada = &r.testes[1].resultado;
    assert_eq!(errada.codigo, Some("E3040"));
    assert!(
        errada
            .mensagem
            .as_deref()
            .unwrap()
            .contains("esperava \"-3\", veio \"-2\""),
        "{:?}",
        errada.mensagem
    );
    assert_eq!(r.testes[1].local.as_ref().map(|l| l.1), Some(10));
    assert_eq!(r.testes[3].resultado.codigo, Some("E3002"));
    // o filtro vale para os exemplos também
    let so = gandr_cli::doctest::testar_arquivo(
        &achados[0],
        &OpcoesTestes {
            filtro: Some("Ponto".into()),
            ..Default::default()
        },
    );
    assert_eq!(so.testes.len(), 1);
    // um arquivo que nem compila vira erro do arquivo
    let q = pasta_com(
        "doctest-erro",
        &[(
            "x.gandr",
            "/// @exemplo\n/// escreva(1)\nvar x: inteiro = \"a\";\n",
        )],
    );
    let r = gandr_cli::doctest::testar_arquivo(&q.join("x.gandr"), &OpcoesTestes::default());
    assert!(r.testes.is_empty());
    assert!(r.erro.as_deref().unwrap().contains("E2"), "{:?}", r.erro);
}

#[test]
fn limite_de_tempo() {
    let fonte = r#"função contar(n: inteiro): inteiro {
    var s = 0;
    para i de 1 até n {
        s += i % 7;
    }
    retorna s;
}

@teste
@limiteTempo("10s")
função folgado() {
    afirmar.igual(contar(10), 27);
}

@teste
@limiteTempo("1ms")
função apertado() {
    afirmar.verdadeiro(contar(200000) > 0);
}
"#;
    let p = pasta_com("limite", &[("a.teste.gandr", fonte)]);
    let r = testes::testar_arquivo(&p.join("a.teste.gandr"), &OpcoesTestes::default(), None);
    assert!(r.erro.is_none(), "{:?}", r.erro);
    assert_eq!(r.testes[0].resultado.situacao, Situacao::Passou);
    let apertado = &r.testes[1].resultado;
    assert_eq!(apertado.situacao, Situacao::Falhou);
    assert_eq!(apertado.codigo, Some("E3074"));
    let m = apertado.mensagem.as_deref().unwrap();
    assert!(m.contains("mais que o limite de 1 ms"), "{m}");
    let _ = std::fs::remove_dir_all(&p);
}

/// Os testes coletados seguram funções que capturam objetos: o coletor dos
/// objetos, rodando entre um teste e outro, precisa enxergá-los.
#[test]
fn testes_coletados_seguram_os_objetos_capturados() {
    let p = pasta_com(
        "monte",
        &[(
            "monte.teste.gandr",
            r#"importar { teste, grupo, afirmar } de testes;
classe Caixa {
    valor: inteiro;
    construtor(v: inteiro) { isto.valor = v; }
}
função montar() {
    var c = novo Caixa(42);
    var args = [novo Caixa(7)];
    grupo("capturas", função() {
        teste("cria lixo", função() {
            var s = 0;
            para i de 1 até 20000 {
                var x = novo Caixa(i);
                s = s + x.valor;
            }
            afirmar.igual(s, 200010000);
        });
        teste("usa a captura", função() {
            afirmar.igual(c.valor + args[0].valor, 49);
        });
    });
}
montar();
"#,
        )],
    );
    gandr_vm::monte::coletar_sempre(true);
    let r = testes::testar_arquivo(&p.join("monte.teste.gandr"), &OpcoesTestes::default(), None);
    gandr_vm::monte::coletar_sempre(false);
    assert!(r.erro.is_none(), "{:?}", r.erro);
    assert_eq!(r.testes.len(), 2);
    for t in &r.testes {
        assert_eq!(
            t.resultado.situacao,
            Situacao::Passou,
            "{}",
            t.resultado.nome
        );
    }
}

/// Os testes registrados guardam funções da máquina que os registrou; se ela
/// acaba antes de rodá-los, eles somem junto (outra máquina não os marca nem
/// os chama).
#[test]
fn testes_de_maquina_que_acabou_somem() {
    use gandr_padrao::testador::{self, Configuracao};
    let prog = "importar { teste, afirmar } de testes;
classe Caixa { v: inteiro; construtor(v: inteiro) { isto.v = v; } }
var c = novo Caixa(3);
teste(\"caixa\", funcao() { afirmar.igual(c.v, 3); });
";
    let c = gandr_cli::compilar(prog).unwrap_or_else(|d| panic!("{d:?}"));
    let mut a = gandr_cli::nova_vm(Box::new(gandr_vm::Captura::default()));
    testador::configurar(Configuracao {
        coletar: true,
        ..Default::default()
    });
    gandr_cli::executar(&mut a, &c).unwrap();
    drop(a);
    gandr_vm::monte::coletar_sempre(true);
    let mut b = gandr_cli::nova_vm(Box::new(gandr_vm::Captura::default()));
    let lixo = gandr_cli::compilar(
        "classe L { n: inteiro; construtor(n: inteiro) { isto.n = n; } }
var s = 0;
para i de 1 ate 3000 { var l = novo L(i); s = s + l.n; }",
    )
    .unwrap();
    gandr_cli::executar(&mut b, &lixo).unwrap();
    testador::executar_coletados(&mut b);
    gandr_vm::monte::coletar_sempre(false);
    assert!(testador::resultados().is_empty());
    testador::reiniciar();
}
