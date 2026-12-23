//! Ctrl+. nos erros de quem está começando: a primeira correção oferecida na
//! linha do problema, aplicada, dá o programa certo.

use gandr_cli::json::Json;
use gandr_cli::lsp::sessao::{consultar, reiniciar};

fn byte(texto: &str, p: &Json) -> usize {
    let n = |c: &str| p.obter(c).and_then(Json::inteiro).unwrap() as usize;
    let ini = texto
        .split_inclusive('\n')
        .take(n("line"))
        .map(str::len)
        .sum::<usize>();
    let mut utf16 = 0;
    for (i, c) in texto[ini..].char_indices() {
        if utf16 >= n("character") {
            return ini + i;
        }
        utf16 += c.len_utf16();
    }
    texto.len()
}

/// O texto depois da primeira correção da última linha que tem alguma.
fn corrigido(texto: &str) -> String {
    let arquivos = vec![("p.gandr".to_string(), texto.to_string())];
    for linha in (0..texto.lines().count() as i64).rev() {
        reiniciar();
        let p = Json::objeto().com("line", linha).com("character", 0);
        let r = consultar(
            &arquivos,
            "p.gandr",
            "textDocument/codeAction",
            Json::objeto()
                .com(
                    "range",
                    Json::objeto().com("start", p.clone()).com("end", p),
                )
                .com(
                    "context",
                    Json::objeto().com("only", Json::Lista(vec!["quickfix".into()])),
                ),
        );
        let lista = r.obter("resultado").and_then(Json::lista).unwrap_or(&[]);
        let Some(trocas) = lista
            .first()
            .and_then(|a| a.obter("edit")?.obter("changes")?.obter("p.gandr")?.lista())
        else {
            continue;
        };
        let mut v: Vec<(usize, usize, &str)> = trocas
            .iter()
            .map(|t| {
                let r = t.obter("range").unwrap();
                (
                    byte(texto, r.obter("start").unwrap()),
                    byte(texto, r.obter("end").unwrap()),
                    t.obter("newText").and_then(Json::texto).unwrap(),
                )
            })
            .collect();
        v.sort_by_key(|t| std::cmp::Reverse(t.0));
        let mut novo = texto.to_string();
        for (a, b, t) in v {
            novo.replace_range(a..b, t);
        }
        return novo;
    }
    texto.to_string()
}

#[test]
fn erros_de_quem_esta_comecando() {
    let casos = [
        ("var x = 7 div 2;", "var x = 7 / 2;"),
        ("se 4 mod 2 == 0 { }", "se 4 % 2 == 0 { }"),
        ("escreva \"ola\";", "escreva(\"ola\");"),
        ("var a = 1,75;", "var a = 1.75;"),
        (
            "var x = 5;\nse (x > 7); { x = 1; }",
            "var x = 5;\nse (x > 7) { x = 1; }",
        ),
        ("int x = 5;", "var x: inteiro = 5;"),
        (
            "var x = 5;\nse x > 1 && x < 9 { }",
            "var x = 5;\nse x > 1 e x < 9 { }",
        ),
        ("escreva(“ola”);", "escreva(\"ola\");"),
        ("var x = 3;\nescreva(2x);", "var x = 3;\nescreva(2 * x);"),
        (
            "var i = 0;\nenquanto i < 3\n    i = i + 1;",
            "var i = 0;\nenquanto i < 3 {\n    i = i + 1;\n}",
        ),
        (
            "var x = 3;\nescreva(\"x = \" + x);",
            "var x = 3;\nescreva(\"x = ${x}\");",
        ),
        ("Console.WriteLine(\"ola\");", "escreva(\"ola\");"),
        ("var n = \"Ana;", "var n = \"Ana\";"),
        (
            "funcao f(n: inteiro) { retorna n * 2; }\nf(2);",
            "funcao f(n: inteiro) { retorna n * 2; }\nescreva(f(2));",
        ),
        ("var x = 2;\nx == 3;", "var x = 2;\nx = 3;"),
        (
            "var nome = \"Ana\";\nescreva(\"Oi {nome}\");",
            "var nome = \"Ana\";\nescreva(\"Oi ${nome}\");",
        ),
    ];
    for (antes, depois) in casos {
        assert_eq!(corrigido(antes), depois, "em {antes:?}");
    }
}
