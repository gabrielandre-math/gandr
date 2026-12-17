//! Respostas disfarçadas e independentes de um mesmo exercício (ler as notas
//! da turma e escrever a média, a maior nota e quantos ficaram acima da
//! média), em `exemplos/exercicios/notas/respostas/`.

use super::*;

/// A resposta original.
const ORIGINAL: &str =
    include_str!("../../../../exemplos/exercicios/notas/respostas/01_ana_lima.gandr");

/// Só renomeou tudo, trocou os textos e pôs comentários e espaços.
const RENOMEADA: &str =
    include_str!("../../../../exemplos/exercicios/notas/respostas/02_bruno_reis.gandr");

/// Mudou as funções de ordem (e renomeou).
const REORDENADA: &str =
    include_str!("../../../../exemplos/exercicios/notas/respostas/03_carla_dias.gandr");

/// Trocou cada `para` por `enquanto` (e renomeou).
const COM_ENQUANTO: &str =
    include_str!("../../../../exemplos/exercicios/notas/respostas/04_davi_souza.gandr");

/// Outra solução, escrita de outro jeito: lê tudo num laço só, sem funções.
const INDEPENDENTE_1: &str =
    include_str!("../../../../exemplos/exercicios/notas/respostas/05_elisa_prado.gandr");

/// Outra solução independente, com a biblioteca e filtros.
const INDEPENDENTE_2: &str =
    include_str!("../../../../exemplos/exercicios/notas/respostas/06_felipe_costa.gandr");

fn resposta(aluno: &str, codigo: &str) -> Resposta {
    Resposta {
        aluno: aluno.into(),
        arquivo: format!("{}.gandr", aluno.to_lowercase()),
        codigo: codigo.into(),
    }
}

fn turma() -> Vec<Resposta> {
    vec![
        resposta("Ana", ORIGINAL),
        resposta("Bruno", RENOMEADA),
        resposta("Carla", REORDENADA),
        resposta("Davi", COM_ENQUANTO),
        resposta("Elisa", INDEPENDENTE_1),
        resposta("Felipe", INDEPENDENTE_2),
    ]
}

fn par(pares: &[Par], a: usize, b: usize) -> &Par {
    pares
        .iter()
        .find(|p| (p.a, p.b) == (a.min(b), a.max(b)))
        .unwrap_or_else(|| panic!("par ({a}, {b}) não apareceu: {pares:#?}"))
}

#[test]
fn todas_compilam() {
    for r in turma() {
        assert!(compila(&r.codigo), "{} não compila", r.aluno);
    }
}

#[test]
fn medidas_dos_disfarces_e_das_independentes() {
    let t = turma();
    let pares = comparar(&t, None, 0.0);
    for p in &pares {
        eprintln!(
            "{} x {}: {:.2} ({})",
            t[p.a].aluno,
            t[p.b].aluno,
            p.semelhanca,
            relatorio::medidas_em_texto(&p.medidas)
        );
    }
    // renomear e comentar não muda nada
    let renomeada = par(&pares, 0, 1);
    assert!(renomeada.medidas.tokens > 0.97, "{renomeada:?}");
    assert!((renomeada.medidas.estrutura.unwrap() - 1.0).abs() < 1e-9);
    assert!(renomeada.semelhanca > 0.95);
    // mudar as funções de ordem também não
    let reordenada = par(&pares, 0, 2);
    assert!(reordenada.semelhanca > 0.9, "{reordenada:?}");
    assert!((reordenada.medidas.estrutura.unwrap() - 1.0).abs() < 1e-9);
    // trocar para por enquanto: a estrutura continua igual
    let enquanto = par(&pares, 0, 3);
    assert!(enquanto.medidas.estrutura.unwrap() > 0.95, "{enquanto:?}");
    assert!(enquanto.semelhanca >= LIMIAR_PADRAO, "{enquanto:?}");
    // as independentes ficam longe do limiar, entre si e das outras
    for i in 0..6 {
        for j in [4, 5] {
            if i < j {
                let p = par(&pares, i, j);
                assert!(p.semelhanca < 0.5, "{} x {}: {p:?}", t[i].aluno, t[j].aluno);
            }
        }
    }
}

#[test]
fn limiar_e_ordem_dos_pares() {
    let t = turma();
    let pares = comparar(&t, None, LIMIAR_PADRAO);
    let nomes: Vec<(&str, &str)> = pares
        .iter()
        .map(|p| (t[p.a].aluno.as_str(), t[p.b].aluno.as_str()))
        .collect();
    // os quatro disfarces formam seis pares; nenhuma independente entra
    assert_eq!(pares.len(), 6, "{nomes:?}");
    assert!(nomes
        .iter()
        .all(|(a, b)| !["Elisa", "Felipe"].contains(a) && !["Elisa", "Felipe"].contains(b)));
    assert!(pares.windows(2).all(|w| w[0].semelhanca >= w[1].semelhanca));
}

#[test]
fn trechos_coincidentes_apontam_os_dois_codigos() {
    let t = turma();
    let pares = comparar(&t[..2], None, 0.0);
    let p = &pares[0];
    assert!(!p.trechos.is_empty());
    // o maior trecho começa numa função e cobre as três (o ladrilho segue
    // pelo código porque tudo coincide)
    let cobertos: usize = p.trechos.iter().map(|x| x.tokens).sum();
    assert!(cobertos > 150, "{cobertos}");
    for x in &p.trechos {
        assert!(x.fim_a > x.inicio_a && x.fim_b > x.inicio_b);
        assert!(t[0].codigo.is_char_boundary(x.inicio_a));
        assert!(t[1].codigo.is_char_boundary(x.fim_b));
    }
    let a = &t[0].codigo[p.trechos[0].inicio_a..p.trechos[0].fim_a];
    let b = &t[1].codigo[p.trechos[0].inicio_b..p.trechos[0].fim_b];
    assert!(a.starts_with("funcao media"), "{a}");
    assert!(b.starts_with("funcao calcularMedia"), "{b}");
}

#[test]
fn codigo_do_professor_e_descontado() {
    // o professor deu as três funções prontas; as respostas só mudam o fim
    let base = &ORIGINAL[..ORIGINAL.find("var n = leia").unwrap()];
    let resto_a = "var n = leia.inteiro();\nvar notas: real[] = [];\npara i de 1 até n { notas.adicionar(leia.real()); }\nescreva(média(notas));\n";
    let resto_b = "var quantos = leia.inteiro();\nvar v: real[] = [];\nenquanto tamanho(v) < quantos {\n    var x = leia.real();\n    se x >= 0 { v.adicionar(x); } senão { escreva(\"nota inválida\"); }\n}\nescreva(\"maior: ${maior(v)}\");\nescreva(\"acima: ${acimaDe(v, média(v))}\");\n";
    let t = vec![
        resposta("A", &format!("{base}{resto_a}")),
        resposta("B", &format!("{base}{resto_b}")),
    ];
    let sem_base = comparar(&t, None, 0.0);
    let com_base = comparar(&t, Some(base), 0.0);
    assert!(sem_base[0].semelhanca > 0.7, "{:?}", sem_base[0]);
    assert!(com_base[0].semelhanca < 0.45, "{:?}", com_base[0]);
    assert!(com_base[0].semelhanca < sem_base[0].semelhanca - 0.3);
    // e nenhum trecho do professor aparece como coincidência
    assert!(com_base[0]
        .trechos
        .iter()
        .all(|x| x.inicio_a >= base.len() && x.inicio_b >= base.len()));
}

#[test]
fn resposta_que_nao_compila_usa_so_os_tokens() {
    let quebrada = format!("{ORIGINAL}\nvar x = (\n");
    let t = vec![resposta("Ana", ORIGINAL), resposta("Bia", &quebrada)];
    let p = &comparar(&t, None, 0.0)[0];
    assert_eq!(p.medidas.estrutura, None);
    assert!(p.semelhanca > 0.9, "{p:?}");
}

#[test]
fn planilha_com_revisao_mantida_e_medidas() {
    let t = turma();
    let pares = comparar(&t[..2], None, 0.0);
    let csv1 = csv(&pares, &t[..2], None);
    let linhas: Vec<&str> = csv1.lines().collect();
    assert_eq!(
        linhas[0],
        "similaridade,aluno_a,arquivo_a,aluno_b,arquivo_b,revisao,tokens,winnowing,estrutura"
    );
    assert!(
        linhas[1].starts_with("1.00,Ana,ana.gandr,Bruno,bruno.gandr,,"),
        "{csv1}"
    );
    let anotada = csv1.replacen("bruno.gandr,,", "bruno.gandr,\"cópia, conversei\",", 1);
    let nova = csv(&pares, &t[..2], Some(&anotada));
    assert!(nova.contains(",\"cópia, conversei\","), "{nova}");
}

#[test]
fn relatorios_html_json_e_texto() {
    let t = turma();
    let pares = comparar(&t, None, LIMIAR_PADRAO);
    let h = relatorio::html(&pares, &t, LIMIAR_PADRAO, Some("modelo.gandr"));
    assert!(h.starts_with("<!DOCTYPE html>"));
    assert!(h.contains("não uma prova de cópia"));
    assert!(h.contains("<mark class=\"c0\">"));
    assert!(h.contains("id=\"par-6\""));
    assert!(!h.contains("<script"), "o relatório não tem scripts");
    assert!(
        !h.contains("http://") && !h.contains("https://"),
        "nem arquivos de fora"
    );
    assert!(!h.contains('\u{2014}'));
    let j = crate::json::Json::ler(&relatorio::json(&pares, &t, LIMIAR_PADRAO, None)).unwrap();
    assert_eq!(
        j.obter("formato").and_then(|f| f.texto()),
        Some("gandr-similaridade-1")
    );
    let lista = j.obter("pares").and_then(|p| p.lista()).unwrap();
    assert_eq!(lista.len(), 6);
    let primeiro = &lista[0];
    assert!(primeiro
        .obter("trechos")
        .and_then(|x| x.lista())
        .is_some_and(|x| !x.is_empty()));
    let txt = relatorio::texto(&pares, &t, LIMIAR_PADRAO);
    assert!(
        txt.starts_with("6 pares acima de 80% entre 6 respostas"),
        "{txt}"
    );
    assert!(txt.contains("trecho 1: linhas"));
    let md = relatorio_md(&pares, &t, LIMIAR_PADRAO);
    assert!(md.contains("## 1. "));
}

#[test]
fn limiar_em_fracao_ou_porcentagem() {
    assert_eq!(limiar_de("0.7"), Some(0.7));
    assert_eq!(limiar_de("70"), Some(0.7));
    assert_eq!(limiar_de("85%"), Some(0.85));
    assert_eq!(limiar_de("0,9"), Some(0.9));
    assert_eq!(limiar_de("abc"), None);
    assert_eq!(limiar_de("150"), None);
}
