//! Testes dos projetos de vários arquivos do editor web.

use super::*;

fn texto_de<'a>(j: &'a Json, chave: &str) -> &'a str {
    j.obter(chave).and_then(Json::texto).unwrap_or_default()
}

fn numero_de(j: &Json, chave: &str) -> i64 {
    j.obter(chave).and_then(Json::inteiro).unwrap_or(-1)
}

fn projeto(principal: &str, arquivos: &[(&str, &str)]) -> ProjetoWeb {
    let mut j = Json::objeto();
    for (n, t) in arquivos {
        j.inserir(n, *t);
    }
    let texto = Json::objeto()
        .com("principal", principal)
        .com("arquivos", j)
        .escrever();
    ProjetoWeb::ler(&texto).expect("projeto válido")
}

const UTIL: &str = "exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n\nexportar função dividir(a: inteiro, b: inteiro): inteiro {\n    retorna a / b;\n}\n";

#[test]
fn le_projeto_em_objeto_ou_lista() {
    let p = ProjetoWeb::ler(r#"{"arquivos": {"./a.gandr": "x", "pasta\\b.gandr": "y"}}"#).unwrap();
    assert_eq!(p.principal, "a.gandr");
    assert_eq!(
        p.arquivos.get("pasta/b.gandr").map(String::as_str),
        Some("y")
    );
    let l = ProjetoWeb::ler(
        r#"{"principal": "b.gandr", "arquivos": [{"nome": "a.gandr", "texto": "1"}, {"nome": "b.gandr", "texto": "2"}]}"#,
    )
    .unwrap();
    assert_eq!(l.principal, "b.gandr");
    assert_eq!(l.texto_principal(), "2");
    assert!(ProjetoWeb::ler(r#"{"principal": "c.gandr", "arquivos": {"a.gandr": ""}}"#).is_err());
    assert!(ProjetoWeb::ler("não é json").is_err());
    assert!(ProjetoWeb::ler(r#"{"arquivos": {}}"#).is_err());
}

#[test]
fn normaliza_caminhos() {
    assert_eq!(projeto::normalizar_nome("./a/../b/c.gandr"), "b/c.gandr");
    assert_eq!(projeto::normalizar_nome("../x.gandr"), "../x.gandr");
    assert_eq!(projeto::normalizar_nome("a\\b.gandr"), "a/b.gandr");
}

#[test]
fn importar_entre_arquivos_do_projeto() {
    let p = projeto(
        "programa.gandr",
        &[
            (
                "programa.gandr",
                "importar { dobro } de \"util/contas\";\nescreva(dobro(21));\n",
            ),
            ("util/contas.gandr", UTIL),
        ],
    );
    assert!(verificar_projeto(&p).lista().unwrap().is_empty());
    let r = executar_projeto(&p, "", None);
    assert_eq!(texto_de(&r, "saida"), "42\n");
    assert!(r.obter("erro").unwrap().eh_nulo());
}

#[test]
fn erro_de_execucao_em_outro_arquivo_diz_o_arquivo() {
    let p = projeto(
        "programa.gandr",
        &[
            (
                "programa.gandr",
                "importar { dividir } de \"util\";\nescreva(\"antes\");\nescreva(dividir(1, 0));\n",
            ),
            ("util.gandr", UTIL),
        ],
    );
    let r = executar_projeto(&p, "", None);
    assert_eq!(texto_de(&r, "saida"), "antes\n");
    let e = r.obter("erro").unwrap();
    assert_eq!(texto_de(e, "arquivo"), "util.gandr");
    assert_eq!(numero_de(e, "linha"), 6);
    let d = r
        .obter("diagnosticos")
        .and_then(Json::lista)
        .unwrap()
        .iter()
        .find(|d| texto_de(d, "severidade") == "erro")
        .unwrap();
    assert_eq!(texto_de(d, "arquivo"), "util.gandr");
    let pilha = d.obter("pilha").and_then(Json::lista).unwrap();
    assert!(pilha
        .iter()
        .any(|q| texto_de(q, "arquivo") == "programa.gandr" && numero_de(q, "linha") == 3));
}

#[test]
fn erro_de_compilacao_em_arquivo_importado() {
    let p = projeto(
        "programa.gandr",
        &[
            (
                "programa.gandr",
                "importar { f } de \"lib\";\nescreva(f());\n",
            ),
            (
                "lib.gandr",
                "exportar função f(): inteiro {\n    retorna \"texto\";\n}\n",
            ),
        ],
    );
    let ds = verificar_projeto(&p);
    let d = &ds.lista().unwrap()[0];
    assert_eq!(texto_de(d, "codigo"), "E2004");
    assert_eq!(texto_de(d, "arquivo"), "lib.gandr");
    assert_eq!(numero_de(d, "linha"), 2);
    assert_eq!(numero_de(d, "coluna"), 13);
}

#[test]
fn modulo_que_nao_esta_no_projeto() {
    let p = projeto(
        "a.gandr",
        &[("a.gandr", "importar { x } de \"nao_tem\";\nescreva(x);\n")],
    );
    let ds = verificar_projeto(&p);
    let d = &ds.lista().unwrap()[0];
    assert_eq!(texto_de(d, "codigo"), "E2039");
    assert_eq!(texto_de(d, "arquivo"), "a.gandr");
}

#[test]
fn verificar_outro_arquivo_como_principal() {
    let p = projeto(
        "programa.gandr",
        &[
            ("programa.gandr", "escreva(1);\n"),
            (
                "util.gandr",
                "exportar função f(): inteiro {\n    retorna y;\n}\n",
            ),
        ],
    );
    assert!(verificar_projeto(&p).lista().unwrap().is_empty());
    let ds = verificar_projeto(&p.com_principal("util.gandr"));
    assert_eq!(texto_de(&ds.lista().unwrap()[0], "arquivo"), "util.gandr");
}

#[test]
fn rastro_passa_pelos_dois_arquivos() {
    let p = projeto(
        "programa.gandr",
        &[
            (
                "programa.gandr",
                "importar { dobro } de \"util\";\nvar n = dobro(3);\nescreva(n);\n",
            ),
            ("util.gandr", UTIL),
        ],
    );
    let r = rastrear_projeto(&p, "", 0);
    assert_eq!(texto_de(&r, "saida"), "6\n");
    let passos = r.obter("passos").and_then(Json::lista).unwrap();
    assert!(passos
        .iter()
        .any(|x| texto_de(x, "arquivo") == "util.gandr"));
    assert!(passos
        .iter()
        .any(|x| texto_de(x, "arquivo") == "programa.gandr"));
}

#[test]
fn abi_de_projeto() {
    let pj = r#"{"principal": "p.gandr", "arquivos": {"p.gandr": "escreva(7);"}}"#;
    let ruim = "{";
    unsafe {
        let ler = |r: *mut u8| {
            let n =
                u32::from_le_bytes(std::slice::from_raw_parts(r, 4).try_into().unwrap()) as usize;
            let t = std::str::from_utf8(std::slice::from_raw_parts(r.add(4), n))
                .unwrap()
                .to_string();
            abi::liberar(r, 4 + n);
            Json::ler(&t).unwrap()
        };
        let j = ler(abi::executar_projeto(
            pj.as_ptr(),
            pj.len(),
            "".as_ptr(),
            0,
            0.0,
        ));
        assert_eq!(texto_de(&j, "saida"), "7\n");
        let e = ler(abi::verificar_projeto(ruim.as_ptr(), ruim.len()));
        assert!(!texto_de(&e, "erro_interno").is_empty());
    }
}

#[test]
fn arvore_de_chamadas_em_svg() {
    let p = projeto(
        "fib.gandr",
        &[(
            "fib.gandr",
            "função fib(n: inteiro): inteiro {\n    se n < 2 { retorna n; }\n    retorna fib(n - 1) + fib(n - 2);\n}\nescreva(fib(4));\n",
        )],
    );
    let r = arvore_chamadas(&p, "", 0);
    assert!(texto_de(&r, "svg").starts_with("<svg"), "{}", r.escrever());
    assert!(texto_de(&r, "svg").contains("fib(4) = 3"));
    assert_eq!(numero_de(&r, "chamadas"), 9);
    assert_eq!(texto_de(&r, "saida"), "3\n");
    // poucas chamadas: o resto é contado como omitido
    let r = arvore_chamadas(&p, "", 3);
    assert!(numero_de(&r, "omitidas") > 0, "{}", r.escrever());
    // com erro de compilação não executa
    let ruim = projeto("a.gandr", &[("a.gandr", "var x: inteiro = \"a\";\n")]);
    let r = arvore_chamadas(&ruim, "", 0);
    assert!(r.obter("svg").is_some_and(Json::eh_nulo));
    assert!(!r
        .obter("diagnosticos")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .is_empty());
    // erro de execução
    let para = projeto("b.gandr", &[("b.gandr", "var v = [1];\nescreva(v[3]);\n")]);
    assert!(texto_de(&arvore_chamadas(&para, "", 0), "erro").contains("parou"));
}

#[test]
fn executar_projeto_emite_figuras_do_grafico_no_lugar_do_texto() {
    let codigo = "importar gráfico;\ngráfico.barras({\"a\": 2, \"b\": 1}).título(\"T\").mostrar();\nescreva(\"fim\");\n";
    let r = executar_projeto(&projeto("main.gandr", &[("main.gandr", codigo)]), "", None);
    // a saída continua em texto, como no terminal (conformidade e exercícios comparam isto)
    let saida = texto_de(&r, "saida");
    assert!(!saida.contains('\u{1b}'));
    assert!(saida.contains("a │"), "{saida}");
    assert!(saida.ends_with("fim\n"));
    // e a figura diz qual trecho da saída ela substitui
    let figuras = r.obter("figuras").and_then(Json::lista).unwrap_or(&[]);
    assert_eq!(figuras.len(), 1, "{r:?}");
    let f = &figuras[0];
    assert_eq!(texto_de(f, "formato"), "svg");
    assert!(texto_de(f, "conteudo").starts_with("<svg"));
    let pos = |c: &str| f.obter(c).and_then(Json::numero).unwrap_or(-1.0) as i64;
    assert_eq!(pos("inicio"), 0);
    assert_eq!(
        pos("fim"),
        saida.encode_utf16().count() as i64 - "fim\n".len() as i64
    );
}
