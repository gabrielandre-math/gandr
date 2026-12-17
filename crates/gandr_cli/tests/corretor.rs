//! O corretor automático com as 40 respostas de `exemplos/exercicios/soma/`.
//!
//! As respostas são de alunos fictícios: certas, erradas, que não compilam, com
//! laço infinito, com função proibida, com nível acima do exercício, com
//! importação recusada e em VisuAlg e Portugol Studio.

use gandr_cli::corretor::{self, Correcao};
use gandr_cli::exercicio::Exercicio;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn pasta_soma() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/exercicios/soma")
}

fn corrigir_soma() -> (Exercicio, Vec<Correcao>, Duration) {
    let pasta = pasta_soma();
    let ex = Exercicio::ler(&pasta.join("exercicio.toml")).expect("exercício válido");
    let respostas = corretor::respostas_da_pasta(&pasta.join("respostas")).unwrap();
    let inicio = Instant::now();
    let correcoes = corretor::corrigir_todas(&ex, &respostas);
    (ex, correcoes, inicio.elapsed())
}

fn nota_de<'a>(c: &'a [Correcao], arquivo: &str) -> &'a Correcao {
    c.iter()
        .find(|x| x.arquivo == arquivo)
        .unwrap_or_else(|| panic!("não achei a correção de {arquivo}"))
}

#[test]
fn quarenta_respostas_com_as_notas_certas() {
    let (_, c, duracao) = corrigir_soma();
    assert_eq!(c.len(), 40);
    let esperadas: &[(&str, f64, usize)] = &[
        ("01_ana_souza.gandr", 10.0, 6),
        ("02_bruno_lima.gandr", 10.0, 6),
        ("03_carla_dias.gandr", 10.0, 6),
        // fazer..enquanto lê um número a mais quando n = 0
        ("04_diego_alves.gandr", 8.57, 5),
        // recursão não faz parte de algoritmos1 (o nível do exercício)
        ("05_elisa_rocha.gandr", 0.0, 0),
        ("06_fabio_nunes.gandr", 0.0, 0),
        ("07_gabriela_melo.gandr", 0.0, 0),
        // espaço no fim da linha é tolerado
        ("08_heitor_reis.gandr", 10.0, 6),
        // laço infinito em cinco testes; só a lista vazia passa
        ("09_isabela_costa.gandr", 1.43, 1),
        // função proibida: os testes passam, mas a nota é zero
        ("10_joao_pedro.gandr", 0.0, 6),
        ("11_karina_alves.gandr", 0.0, 6),
        ("12_lucas_martins.gandr", 0.0, 0),
        ("13_mariana_freitas.gandr", 0.0, 0),
        ("14_nicolas_barros.gandr", 0.0, 0),
        ("15_olivia_ramos.gandr", 10.0, 6),
        ("16_pedro_henrique.gandr", 0.0, 0),
        ("17_rafaela_campos.gandr", 1.43, 1),
        ("18_samuel_teixeira.gandr", 0.0, 0),
        ("19_tatiane_moura.gandr", 10.0, 6),
        ("20_ulisses_prado.gandr", 1.43, 1),
        ("21_vanessa_lopes.gandr", 1.43, 1),
        ("22_wagner_silva.gandr", 10.0, 6),
        // a função `somar` é dela: não conta como a proibida
        ("23_xavier_gomes.gandr", 10.0, 6),
        ("24_yasmin_cardoso.alg", 10.0, 6),
        ("25_zeca_ferreira.por", 10.0, 6),
        ("26_amanda_ribeiro.gandr", 1.43, 1),
        // resto da divisão por zero quando n = 0
        ("27_breno_cavalcanti.gandr", 8.57, 5),
        ("28_camila_araujo.gandr", 10.0, 6),
        ("29_daniel_moreira.gandr", 1.43, 1),
        ("30_eduarda_pinto.gandr", 0.0, 0),
        // fim de linha do Windows
        ("31_felipe_rezende.gandr", 10.0, 6),
        ("32_giovana_batista.gandr", 0.0, 0),
        ("33_hugo_monteiro.gandr", 0.0, 0),
        // tabulação no fim da linha é tolerada
        ("34_ingrid_vasconcelos.gandr", 10.0, 6),
        ("35_julio_cesar.gandr", 10.0, 6),
        ("36_larissa_queiroz.gandr", 10.0, 6),
        // dicionário não faz parte de algoritmos1
        ("37_mateus_fonseca.gandr", 0.0, 0),
        // `somar` só no comentário
        ("38_natalia_guimaraes.gandr", 10.0, 6),
        ("39_otavio_sampaio.gandr", 2.86, 2),
        ("40_paula_xavier.gandr", 10.0, 6),
    ];
    assert_eq!(esperadas.len(), 40);
    for (arquivo, nota, passados) in esperadas {
        let x = nota_de(&c, arquivo);
        assert!(
            (x.nota - nota).abs() < 0.005,
            "{arquivo}: nota {} (esperava {nota}); observações: {:?}",
            x.nota,
            x.observacoes
        );
        assert_eq!(x.passados(), *passados, "{arquivo}: {:?}", x.observacoes);
        assert_eq!(x.total(), 6, "{arquivo}");
    }
    // rápido: as 40 respostas (240 execuções) em bem menos de um segundo numa
    // máquina comum; o limite folgado é para máquinas lentas de integração contínua
    assert!(
        duracao < Duration::from_secs(20),
        "a correção levou {duracao:?}"
    );
}

#[test]
fn nomes_observacoes_e_diagnosticos() {
    let (_, c, _) = corrigir_soma();
    // nome do aluno: comentário `// aluno:` ou o nome do arquivo
    assert_eq!(nota_de(&c, "01_ana_souza.gandr").aluno, "Ana Souza");
    assert_eq!(nota_de(&c, "24_yasmin_cardoso.alg").aluno, "Yasmin Cardoso");
    assert_eq!(
        nota_de(&c, "31_felipe_rezende.gandr").aluno,
        "31_felipe_rezende"
    );

    let joao = nota_de(&c, "10_joao_pedro.gandr");
    assert!(joao.observacoes[0].contains("usa função proibida: `somar` (linha 7)"));
    assert!(joao.diagnosticos.iter().any(|d| d.contains("E2130")));

    let karina = nota_de(&c, "11_karina_alves.gandr");
    assert!(
        karina.observacoes[0].contains("`somar`"),
        "o método também conta"
    );

    let lucas = nota_de(&c, "12_lucas_martins.gandr");
    assert!(lucas.observacoes[0].starts_with("não compilou (E2101 na linha 7"));
    assert!(lucas.diagnosticos[0].contains("erro[E2101]"));

    let nicolas = nota_de(&c, "14_nicolas_barros.gandr");
    assert!(nicolas.diagnosticos.iter().any(|d| d.contains("E2132")));

    let pedro = nota_de(&c, "16_pedro_henrique.gandr");
    assert!(pedro.diagnosticos.iter().any(|d| d.contains("E2131")));

    let giovana = nota_de(&c, "32_giovana_batista.gandr");
    assert!(giovana
        .observacoes
        .iter()
        .any(|o| o.contains("laço infinito")));
    assert!(giovana.casos[0]
        .motivo
        .as_deref()
        .unwrap()
        .contains("limite de 100.000 passos"));

    let breno = nota_de(&c, "27_breno_cavalcanti.gandr");
    assert!(breno
        .observacoes
        .iter()
        .any(|o| o == "erro de execução em 1 teste (E3002)"));

    let heitor = nota_de(&c, "08_heitor_reis.gandr");
    assert!(heitor.casos.iter().all(|x| x.passou && x.tolerado));
}

#[test]
fn planilha_e_relatorios() {
    let (ex, c, _) = corrigir_soma();
    let csv = corretor::csv(&c);
    let linhas: Vec<&str> = csv.lines().collect();
    assert_eq!(linhas.len(), 41);
    assert_eq!(
        linhas[0],
        "aluno,arquivo,nota,testes passados,total,observações"
    );
    assert_eq!(linhas[1], "Ana Souza,01_ana_souza.gandr,10.00,6,6,");
    assert!(csv.contains("Diego Alves,04_diego_alves.gandr,8.57,5,6,"));

    // os testes ocultos não mostram entrada nem saída esperada
    let r = corretor::relatorio(&ex, nota_de(&c, "17_rafaela_campos.gandr"));
    assert!(r.contains("# Correção: Soma de uma lista de números"));
    assert!(r.contains("- Nota: **1,4** de 10"));
    assert!(r.contains("### dois números (peso 1)"));
    assert!(r.contains("Saída esperada:\n\n```text\n7\n```"));
    assert!(r.contains("Teste oculto: a entrada e a saída esperada não são mostradas."));
    assert!(
        !r.contains("1000000000"),
        "a entrada de um teste oculto vazou"
    );

    let r = corretor::relatorio(&ex, nota_de(&c, "13_mariana_freitas.gandr"));
    assert!(r.contains("## Diagnósticos"));
    assert!(r.contains("Nenhum teste rodou"));

    let tabela = corretor::tabela(&c);
    assert!(tabela.starts_with("Aluno"));
    assert!(tabela.contains("Otávio Sampaio"));

    let nomes = corretor::nomes_de_relatorio(&c);
    assert_eq!(nomes[0], "01_ana_souza.md");

    let junit = gandr_cli::testes::junit(&corretor::suites(&c));
    assert!(junit.contains("<testsuites"));
    assert!(junit.contains("tests=\"240\""));
}

#[test]
fn comando_corrigir_grava_os_arquivos() {
    let destino = std::env::temp_dir().join(format!("gandr-correcao-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&destino);
    let pasta = pasta_soma();
    let saida = std::process::Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg("corrigir")
        .arg(pasta.join("exercicio.toml"))
        .arg(pasta.join("respostas"))
        .arg("--saida")
        .arg(&destino)
        .arg("--formato")
        .arg("tap")
        .output()
        .unwrap();
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let texto = String::from_utf8_lossy(&saida.stdout);
    assert!(texto.contains("40 respostas corrigidas"), "{texto}");
    assert!(destino.join("notas.csv").is_file());
    assert!(destino.join("correcao.tap").is_file());
    let relatorios = std::fs::read_dir(destino.join("relatorios"))
        .unwrap()
        .count();
    assert_eq!(relatorios, 40);
    let _ = std::fs::remove_dir_all(&destino);
}

#[test]
fn testes_em_gandr_com_a_resposta() {
    let pasta = std::env::temp_dir().join(format!("gandr-exercicio-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(pasta.join("respostas")).unwrap();
    std::fs::write(
        pasta.join("exercicio.toml"),
        r#"
titulo = "Maior"
nivel = "algoritmos1"
enunciado = "Escreva a função maior(a, b) e use-a para escrever o maior de dois números lidos."
testes_gandr = "testes_resposta.gandr"

[[teste]]
nome = "entrada e saída"
entrada = "4\n9\n"
saida = "9\n"
"#,
    )
    .unwrap();
    std::fs::write(
        pasta.join("testes_resposta.gandr"),
        r#"importar { teste, afirmar } de testes;
importar { maior } de "resposta.gandr";
teste("positivos", função() { afirmar.igual(maior(4, 9), 9); });
teste("negativos", função() { afirmar.igual(maior(-3, -8), -3); });
"#,
    )
    .unwrap();
    std::fs::write(
        pasta.join("respostas/certa.gandr"),
        "exportar função maior(a: inteiro, b: inteiro): inteiro {\n    se a > b { retorna a; }\n    retorna b;\n}\nescreva(maior(leia.inteiro(), leia.inteiro()));\n",
    )
    .unwrap();
    std::fs::write(
        pasta.join("respostas/errada.gandr"),
        "exportar função maior(a: inteiro, b: inteiro): inteiro {\n    retorna b;\n}\nescreva(maior(leia.inteiro(), leia.inteiro()));\n",
    )
    .unwrap();
    std::fs::write(pasta.join("respostas/sem_funcao.gandr"), "escreva(9);\n").unwrap();
    let ex = Exercicio::ler(&pasta.join("exercicio.toml")).unwrap();
    let respostas = corretor::respostas_da_pasta(&pasta.join("respostas")).unwrap();
    let c = corretor::corrigir_todas(&ex, &respostas);
    let certa = nota_de(&c, "certa.gandr");
    assert_eq!(certa.nota, 10.0, "{:?}", certa.casos);
    assert_eq!(certa.total(), 3);
    let errada = nota_de(&c, "errada.gandr");
    assert_eq!(errada.passados(), 2, "{:?}", errada.casos);
    assert!((errada.nota - 6.67).abs() < 0.005);
    let sem = nota_de(&c, "sem_funcao.gandr");
    assert_eq!(sem.passados(), 1);
    assert!(sem
        .observacoes
        .iter()
        .any(|o| o.contains("testes em Gandr não rodaram")));
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn erro_de_sintaxe_da_zero_com_o_diagnostico() {
    let pasta = std::env::temp_dir().join(format!("gandr-sintaxe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let arquivo = pasta.join("sem_chave.gandr");
    std::fs::write(
        &arquivo,
        "// aluno: Sem Chave\nvar n = leia.inteiro();\npara i de 1 até n {\n    escreva(i);\n",
    )
    .unwrap();
    let ex = Exercicio::ler(&pasta_soma().join("exercicio.toml")).unwrap();
    let c = corretor::corrigir_resposta(&ex, &arquivo);
    assert_eq!(c.nota, 0.0);
    assert_eq!(c.aluno, "Sem Chave");
    assert!(
        c.observacoes[0].starts_with("não compilou (E1002"),
        "{:?}",
        c.observacoes
    );
    assert!(c.diagnosticos[0].contains("erro[E1002]"));
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn desconto_em_vez_de_zero() {
    let texto = r#"
titulo = "Soma"
enunciado = "Some."
funcoes_proibidas = ["somar"]
desconto_funcao_proibida = 3

[[teste]]
nome = "um"
entrada = "2\n3\n4\n"
saida = "7\n"
"#;
    let pasta = pasta_soma();
    let ex = Exercicio::de_texto(texto, &pasta).unwrap();
    let c = corretor::corrigir_resposta(&ex, &pasta.join("respostas/10_joao_pedro.gandr"));
    assert_eq!(c.nota, 7.0, "{:?}", c.observacoes);
}

/// Pasta temporária com as respostas dadas (nome, texto).
fn pasta_com(nome: &str, respostas: &[(&str, &str)]) -> PathBuf {
    let pasta = std::env::temp_dir().join(format!("gandr-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    for (n, t) in respostas {
        std::fs::write(pasta.join(n), t).unwrap();
    }
    pasta
}

const SOMA_DOIS: &str = r#"
titulo = "Soma"
enunciado = "Leia dois números e escreva a soma."
limite_tempo_ms = 300
limite_memoria_mb = 16

[[teste]]
nome = "um"
entrada = "2\n3\n"
saida = "5\n"

[[teste]]
nome = "dois"
entrada = "10\n-4\n"
saida = "6\n"
"#;

#[test]
fn dormir_e_laco_infinito_nao_travam_a_turma() {
    let pasta = pasta_com(
        "limites",
        &[
            (
                "dorme.gandr",
                "importar tempo;\ntempo.dormir(100000);\nescreva(leia.inteiro() + leia.inteiro());\n",
            ),
            (
                "gulosa.gandr",
                "var v: texto[] = [];\nenquanto verdadeiro { v.adicionar(\"x\".repetir(1000)); }\n",
            ),
            (
                "certa.gandr",
                "importar tempo;\ntempo.dormir(50);\nescreva(leia.inteiro() + leia.inteiro());\n",
            ),
        ],
    );
    let ex = Exercicio::de_texto(SOMA_DOIS, &pasta).unwrap();
    let respostas = corretor::respostas_da_pasta(&pasta).unwrap();
    let inicio = Instant::now();
    let c = corretor::corrigir_todas(&ex, &respostas);
    assert!(
        inicio.elapsed() < Duration::from_secs(5),
        "{:?}",
        inicio.elapsed()
    );
    let dorme = nota_de(&c, "dorme.gandr");
    assert_eq!(dorme.nota, 0.0);
    let m = dorme.casos[0].motivo.as_deref().unwrap();
    assert!(m.contains("limite de tempo de 300 ms"), "{m}");
    let gulosa = nota_de(&c, "gulosa.gandr");
    let m = gulosa.casos[0].motivo.as_deref().unwrap();
    assert!(m.contains("limite de memória de 16 MiB"), "{m}");
    assert_eq!(nota_de(&c, "certa.gandr").nota, 10.0);
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn modulo_de_rede_ou_desconhecido_e_recusado() {
    let pasta = pasta_com("rede", &[("rede.gandr", "importar rede;\nescreva(5);\n")]);
    let ex = Exercicio::de_texto(SOMA_DOIS, &pasta).unwrap();
    let c = corretor::corrigir_resposta(&ex, &pasta.join("rede.gandr"));
    assert_eq!(c.nota, 0.0);
    assert!(c.diagnosticos[0].contains("E2131"), "{:?}", c.diagnosticos);
    let _ = std::fs::remove_dir_all(&pasta);
}

fn pasta_prova() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/exercicios/prova_maior")
}

#[test]
fn modo_prova_trava_o_nivel_e_restringe_modulos() {
    let pasta = pasta_prova();
    let ex = Exercicio::ler(&pasta.join("exercicio.toml")).unwrap();
    assert!(ex.modo_prova);
    let respostas = corretor::respostas_da_pasta(&pasta.join("respostas")).unwrap();
    let c = corretor::corrigir_todas(&ex, &respostas);
    let notas: Vec<(&str, f64)> = c.iter().map(|x| (x.arquivo.as_str(), x.nota)).collect();
    assert_eq!(
        notas,
        vec![
            // rubrica: o critério manual (peso 2 de 10) fica para o professor
            ("01_alice_nogueira.gandr", 8.0),
            ("02_bruno_tavares.gandr", 8.0),
            ("03_carla_menezes.gandr", 8.0),
            ("04_davi_prado.gandr", 0.0),
            ("05_elaine_rocha.gandr", 0.0),
            // falha só nos negativos
            ("06_fabio_lins.gandr", 6.0),
            // com o critério da função proibida, ela perde só esse critério
            ("07_gabriela_sa.gandr", 6.0),
            ("08_hugo_matos.gandr", 3.33),
        ]
    );
    let davi = nota_de(&c, "04_davi_prado.gandr");
    assert!(davi.diagnosticos[0].contains("na prova o nível é travado em algoritmos1"));
    let elaine = nota_de(&c, "05_elaine_rocha.gandr");
    assert!(elaine.diagnosticos[0].contains("o professor liberou só: `matemática`"));
    // o resumo é o SHA-256 do arquivo entregue
    let alice = nota_de(&c, "01_alice_nogueira.gandr");
    let bytes = std::fs::read(&alice.caminho).unwrap();
    assert_eq!(
        alice.hash.as_deref(),
        Some(gandr_cli::prova::sha256(&bytes).as_str())
    );
    assert!(corretor::relatorio(&ex, alice).contains("Modo prova, SHA-256 da resposta"));
}

#[test]
fn rubrica_aparece_no_relatorio() {
    let pasta = pasta_prova();
    let ex = Exercicio::ler(&pasta.join("exercicio.toml")).unwrap();
    assert_eq!(ex.criterios.len(), 4);
    let c = corretor::corrigir_resposta(&ex, &pasta.join("respostas/06_fabio_lins.gandr"));
    let r = corretor::relatorio(&ex, &c);
    assert!(r.contains("## Rubrica"), "{r}");
    assert!(
        r.contains("| Casos comuns | 4 | 3 de 3 testes | 4,0 de 4,0 |"),
        "{r}"
    );
    assert!(
        r.contains("| Números negativos | 2 | 0 de 1 teste | 0,0 de 2,0 |"),
        "{r}"
    );
    assert!(
        r.contains("| Legibilidade e nomes | 2 | a avaliar pelo professor | a avaliar (até 2,0) |"),
        "{r}"
    );
    assert!(c
        .observacoes
        .iter()
        .any(|o| o == "falta avaliar à mão: Legibilidade e nomes"));
}

#[test]
fn rubrica_invalida_e_explicada() {
    let base = "titulo = \"x\"\nenunciado = \"y\"\n[[teste]]\nnome = \"a\"\nsaida = \"1\"\n";
    let sem_forma = format!("{base}[[criterio]]\nnome = \"c\"\n");
    let e = Exercicio::de_texto(&sem_forma, Path::new(".")).unwrap_err();
    assert!(e.contains("diga como avaliar"), "{e}");
    let teste_errado = format!("{base}[[criterio]]\nnome = \"c\"\ntestes = [\"b\"]\n");
    let e = Exercicio::de_texto(&teste_errado, Path::new(".")).unwrap_err();
    assert!(e.contains("não há teste chamado `b`"), "{e}");
}

#[test]
fn modo_prova_registra_as_execucoes() {
    let destino = std::env::temp_dir().join(format!("gandr-prova-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&destino);
    let pasta = pasta_prova();
    for _ in 0..2 {
        let saida = std::process::Command::new(env!("CARGO_BIN_EXE_gandr"))
            .arg("corrigir")
            .arg(pasta.join("exercicio.toml"))
            .arg(pasta.join("respostas"))
            .arg("--saida")
            .arg(&destino)
            .output()
            .unwrap();
        assert!(saida.status.success());
    }
    let registro = std::fs::read_to_string(destino.join("prova.log")).unwrap();
    let linhas: Vec<&str> = registro.lines().collect();
    // cabeçalho uma vez, uma linha por resposta a cada correção
    assert_eq!(linhas.len(), 1 + 2 * 8, "{registro}");
    assert!(linhas[0].starts_with("horario\taluno"));
    let campos: Vec<&str> = linhas[1].split('\t').collect();
    assert_eq!(campos.len(), 6);
    assert!(campos[0].ends_with('Z') && campos[0].contains('T'));
    assert_eq!(campos[1], "Alice Nogueira");
    assert_eq!(campos[3].len(), 64);
    let _ = std::fs::remove_dir_all(&destino);
}

#[test]
fn modo_prova_exige_o_nivel() {
    let r = Exercicio::de_texto(
        "titulo = \"x\"\nenunciado = \"y\"\nmodo_prova = true\n[[teste]]\nsaida = \"1\"\n",
        Path::new("."),
    );
    assert!(r.unwrap_err().contains("nível é travado"));
}

#[test]
fn similaridade_lista_pares_e_mantem_a_revisao() {
    let destino = std::env::temp_dir().join(format!("gandr-similar-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&destino);
    let pasta = pasta_prova();
    let rodar = || {
        let saida = std::process::Command::new(env!("CARGO_BIN_EXE_gandr"))
            .arg("corrigir")
            .arg(pasta.join("exercicio.toml"))
            .arg(pasta.join("respostas"))
            .arg("--saida")
            .arg(&destino)
            .arg("--similaridade=90")
            .output()
            .unwrap();
        assert!(saida.status.success());
        String::from_utf8_lossy(&saida.stdout).to_string()
    };
    let texto = rodar();
    assert!(
        texto.contains("similaridade: 6 pares acima de 90%"),
        "{texto}"
    );
    let planilha = destino.join("similaridade.csv");
    let csv = std::fs::read_to_string(&planilha).unwrap();
    let linhas: Vec<&str> = csv.lines().collect();
    assert_eq!(
        linhas[0],
        "similaridade,aluno_a,arquivo_a,aluno_b,arquivo_b,revisao,tokens,winnowing,estrutura"
    );
    // Bruno só renomeou as variáveis e pôs comentários; Davi mudou o #nível;
    // Elaine copiou e acrescentou um `importar`
    assert_eq!(
        linhas[1],
        "1.00,Alice Nogueira,01_alice_nogueira.gandr,Bruno Tavares,02_bruno_tavares.gandr,,1.00,1.00,1.00"
    );
    assert!(csv.contains("Elaine Rocha"), "{csv}");
    assert!(!csv.contains("Carla"), "{csv}");
    let md = std::fs::read_to_string(destino.join("similaridade.md")).unwrap();
    assert!(
        md.contains("## 1. Alice Nogueira e Bruno Tavares (100%)"),
        "{md}"
    );
    let html = std::fs::read_to_string(destino.join("similaridade.html")).unwrap();
    assert!(html.contains("<mark class=\"c0\">"), "{html}");
    assert!(html.contains("não uma prova de cópia"));
    // o professor anota a revisão; uma nova correção mantém a anotação
    std::fs::write(
        &planilha,
        csv.replacen(
            "02_bruno_tavares.gandr,,",
            "02_bruno_tavares.gandr,cópia confirmada,",
            1,
        ),
    )
    .unwrap();
    rodar();
    let csv = std::fs::read_to_string(&planilha).unwrap();
    assert!(
        csv.lines()
            .nth(1)
            .unwrap()
            .contains(",cópia confirmada,1.00"),
        "{csv}"
    );
    let _ = std::fs::remove_dir_all(&destino);
}

/// Exercício com dois pacotes de caminho no `pacote.toml`, só um deles
/// liberado em `pacotes_permitidos`.
fn pasta_com_pacotes(nome: &str, permitidos: &str) -> PathBuf {
    let pasta = pasta_com(nome, &[]);
    let escrever = |rel: &str, texto: &str| {
        let p = pasta.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, texto).unwrap();
    };
    escrever(
        "pacote.toml",
        "[dependencias]\nsomador = { caminho = \"pacotes/somador\" }\noutro = { caminho = \"pacotes/outro\" }\n",
    );
    escrever(
        "pacotes/somador/pacote.toml",
        "[pacote]\nnome = \"somador\"\nversao = \"1.0.0\"\n",
    );
    escrever(
        "pacotes/somador/principal.gandr",
        "exportar função somar(a: inteiro, b: inteiro): inteiro {\n    retorna a + b;\n}\n",
    );
    escrever(
        "pacotes/outro/pacote.toml",
        "[pacote]\nnome = \"outro\"\nversao = \"1.0.0\"\n",
    );
    escrever(
        "pacotes/outro/principal.gandr",
        "exportar função dobro(a: inteiro): inteiro {\n    retorna 2 * a;\n}\n",
    );
    escrever(
        "respostas/usa_somador.gandr",
        "importar { somar } de \"somador\";\nescreva(somar(leia.inteiro(), leia.inteiro()));\n",
    );
    escrever(
        "respostas/usa_outro.gandr",
        "importar { dobro } de \"outro\";\nescreva(dobro(leia.inteiro()));\n",
    );
    escrever(
        "exercicio.toml",
        &format!(
            "{}pacotes_permitidos = {permitidos}\n{}",
            "titulo = \"Soma\"\nenunciado = \"Some.\"\n",
            &SOMA_DOIS[SOMA_DOIS.find("limite_tempo").unwrap()..]
        ),
    );
    pasta
}

#[test]
fn pacotes_so_entram_se_o_exercicio_permitir() {
    let pasta = pasta_com_pacotes("pacotes-sim", "[\"somador\"]");
    let ex = Exercicio::ler(&pasta.join("exercicio.toml")).unwrap();
    assert_eq!(ex.pacotes_permitidos, vec!["somador".to_string()]);
    let c = corretor::corrigir_resposta(&ex, &pasta.join("respostas/usa_somador.gandr"));
    assert_eq!(c.nota, 10.0, "{:?} {:?}", c.observacoes, c.diagnosticos);
    let c = corretor::corrigir_resposta(&ex, &pasta.join("respostas/usa_outro.gandr"));
    assert_eq!(c.nota, 0.0);
    assert!(
        c.diagnosticos[0].contains("E2131") && c.diagnosticos[0].contains("`outro`"),
        "{:?}",
        c.diagnosticos
    );
    let _ = std::fs::remove_dir_all(&pasta);

    // sem a lista, nenhum pacote entra
    let pasta = pasta_com_pacotes("pacotes-nao", "[]");
    let ex = Exercicio::ler(&pasta.join("exercicio.toml")).unwrap();
    let c = corretor::corrigir_resposta(&ex, &pasta.join("respostas/usa_somador.gandr"));
    assert_eq!(c.nota, 0.0);
    assert!(c.diagnosticos[0].contains("E2131"), "{:?}", c.diagnosticos);
    let _ = std::fs::remove_dir_all(&pasta);
}

fn pasta_notas() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/exercicios/notas")
}

#[test]
fn comando_similaridade_em_texto_html_e_json() {
    let pasta = pasta_notas();
    let gandr = |args: &[&str]| {
        let s = std::process::Command::new(env!("CARGO_BIN_EXE_gandr"))
            .arg("similaridade")
            .arg(pasta.join("respostas"))
            .args(args)
            .output()
            .unwrap();
        assert!(s.status.success(), "{}", String::from_utf8_lossy(&s.stderr));
        String::from_utf8_lossy(&s.stdout).to_string()
    };
    // texto na tela: os quatro disfarces (renomear, reordenar, trocar para
    // por enquanto) formam seis pares; as duas soluções independentes ficam de fora
    let texto = gandr(&["--base", pasta.join("modelo.gandr").to_str().unwrap()]);
    assert!(
        texto.starts_with("6 pares acima de 80% entre 6 respostas"),
        "{texto}"
    );
    assert!(
        texto.contains("1. Ana Lima (01_ana_lima.gandr) e Bruno Reis (02_bruno_reis.gandr): 100%"),
        "{texto}"
    );
    assert!(texto.contains("Davi Souza"), "{texto}");
    assert!(
        !texto.contains("Elisa") && !texto.contains("Felipe"),
        "{texto}"
    );
    assert!(texto.contains("não uma prova de cópia"));
    // limite mais baixo traz as independentes
    let baixo = gandr(&["--limite", "10"]);
    assert!(baixo.contains("Elisa Prado"), "{baixo}");
    // HTML e JSON em arquivos
    let destino = std::env::temp_dir().join(format!("gandr-sim-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&destino);
    let html = destino.join("relatório.html");
    let msg = gandr(&["--saida", html.to_str().unwrap()]);
    assert!(
        msg.contains("6 pares acima de 80% entre 6 respostas"),
        "{msg}"
    );
    let h = std::fs::read_to_string(&html).unwrap();
    assert!(
        h.contains("<mark class=\"c1\">") && h.contains("Trecho 1"),
        "{h}"
    );
    let json = destino.join("r.json");
    gandr(&["--saida", json.to_str().unwrap(), "--limite", "0.95"]);
    let j = std::fs::read_to_string(&json).unwrap();
    assert!(
        j.starts_with("{\"formato\":\"gandr-similaridade-1\""),
        "{j}"
    );
    assert!(j.contains("\"aluno_b\":\"Carla Dias\""), "{j}");
    assert!(!j.contains("\"aluno_b\":\"Davi Souza\""), "{j}");
    // json na tela
    assert!(gandr(&["--saida", "json"]).starts_with("{\"formato\""));
    let _ = std::fs::remove_dir_all(&destino);
}

#[test]
fn comando_similaridade_precisa_de_duas_respostas() {
    let pasta = pasta_com("sim-uma", &[("a.gandr", "escreva(1);\n")]);
    let s = std::process::Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(["similaridade"])
        .arg(&pasta)
        .output()
        .unwrap();
    assert!(!s.status.success());
    assert!(String::from_utf8_lossy(&s.stderr).contains("pelo menos duas respostas"));
    let _ = std::fs::remove_dir_all(&pasta);
}

/// Exercício de estruturas de dados que libera (ou não) o módulo `estruturas`.
fn pasta_estruturas(nome: &str, modulos: &str) -> PathBuf {
    let pasta = std::env::temp_dir().join(format!("gandr-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    std::fs::write(
        pasta.join("exercicio.toml"),
        format!(
            "titulo = \"Menor\"\nnivel = \"estruturas\"\nenunciado = \"O menor.\"\n\
             modulos_permitidos = {modulos}\n\n[[teste]]\nentrada = \"4 1 3\\n\"\nsaida = \"1\\n\"\n"
        ),
    )
    .unwrap();
    std::fs::write(
        pasta.join("resposta.gandr"),
        "importar { Heap } de estruturas;\n\
         var h = novo Heap<inteiro>(\"mínimo\");\n\
         h.construir(leia().dividir(\" \").mapear(x => inteiro(x)));\n\
         escreva(h.topo());\n",
    )
    .unwrap();
    pasta
}

#[test]
fn modulos_embutidos_em_gandr_entram_na_correcao() {
    let pasta = pasta_estruturas("estruturas-sim", "[\"estruturas\"]");
    let ex = Exercicio::ler(&pasta.join("exercicio.toml")).unwrap();
    let c = corretor::corrigir_resposta(&ex, &pasta.join("resposta.gandr"));
    assert_eq!(c.nota, 10.0, "{:?} {:?}", c.observacoes, c.diagnosticos);
    let _ = std::fs::remove_dir_all(&pasta);

    // fora da lista, o módulo é recusado como os nativos
    let pasta = pasta_estruturas("estruturas-nao", "[]");
    let ex = Exercicio::ler(&pasta.join("exercicio.toml")).unwrap();
    let c = corretor::corrigir_resposta(&ex, &pasta.join("resposta.gandr"));
    assert_eq!(c.nota, 0.0);
    assert!(
        c.diagnosticos[0].contains("E2131") && c.diagnosticos[0].contains("`estruturas`"),
        "{:?}",
        c.diagnosticos
    );
    let _ = std::fs::remove_dir_all(&pasta);
}
