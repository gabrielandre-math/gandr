//! Seleção por intervalo e dobras do servidor de linguagem, calculadas pela
//! árvore sintática concreta.

use gandr_cli::json::Json;
use gandr_cli::lsp::servir;
use gandr_cli::lsp::transporte::{escrever_mensagem, ler_mensagem, Lida};

const URI: &str = "untitled:estrutura";

/// Abre um documento, faz um pedido e devolve o resultado.
fn pedir(texto: &str, metodo: &str, params: Json) -> Json {
    let mut entrada = Vec::new();
    let mensagem = |id: Option<i64>, metodo: &str, params: Json| {
        let mut m = Json::objeto()
            .com("jsonrpc", "2.0")
            .com("method", metodo)
            .com("params", params);
        if let Some(id) = id {
            m = m.com("id", id);
        }
        m
    };
    for m in [
        mensagem(
            Some(1),
            "initialize",
            Json::objeto().com("capabilities", Json::objeto()),
        ),
        mensagem(None, "initialized", Json::objeto()),
        mensagem(
            None,
            "textDocument/didOpen",
            Json::objeto().com(
                "textDocument",
                Json::objeto()
                    .com("uri", URI)
                    .com("languageId", "gandr")
                    .com("version", 1)
                    .com("text", texto),
            ),
        ),
        mensagem(
            Some(2),
            metodo,
            params.com("textDocument", Json::objeto().com("uri", URI)),
        ),
        mensagem(Some(3), "shutdown", Json::Nulo),
        mensagem(None, "exit", Json::Nulo),
    ] {
        escrever_mensagem(&mut entrada, &m);
    }
    let mut saida = Vec::new();
    servir(&mut std::io::Cursor::new(entrada), &mut saida);
    let mut c = std::io::Cursor::new(saida);
    while let Lida::Mensagem(m) = ler_mensagem(&mut c) {
        if m.obter("id").and_then(Json::inteiro) == Some(2) {
            if let Some(e) = m.obter("error") {
                panic!("erro: {}", e.escrever());
            }
            return m.obter("result").cloned().unwrap();
        }
    }
    panic!("sem resposta");
}

fn ponto(linha: i64, coluna: i64) -> Json {
    Json::objeto().com("line", linha).com("character", coluna)
}

/// `(linha, coluna, linha, coluna)` de um `range`.
fn faixa(j: &Json) -> (i64, i64, i64, i64) {
    let n = |o: &str, k: &str| {
        j.obter(o)
            .and_then(|x| x.obter(k))
            .and_then(Json::inteiro)
            .unwrap()
    };
    (
        n("start", "line"),
        n("start", "character"),
        n("end", "line"),
        n("end", "character"),
    )
}

/// A cadeia de trechos de uma resposta de seleção, de dentro para fora.
fn cadeia(sel: &Json) -> Vec<(i64, i64, i64, i64)> {
    let mut v = Vec::new();
    let mut atual = Some(sel);
    while let Some(s) = atual {
        v.push(faixa(s.obter("range").unwrap()));
        atual = s.obter("parent");
    }
    v
}

#[test]
fn selecao_cresce_do_nome_ao_arquivo() {
    let texto = "função f(a: inteiro) {\n    retorna a + 10;\n}\n";
    let r = pedir(
        texto,
        "textDocument/selectionRange",
        Json::objeto().com("positions", Json::Lista(vec![ponto(1, 17), ponto(0, 9)])),
    );
    let lista = r.lista().unwrap();
    assert_eq!(lista.len(), 2);
    assert_eq!(
        cadeia(&lista[0]),
        [
            (1, 16, 1, 18), // 10
            (1, 12, 1, 18), // a + 10
            (1, 4, 1, 19),  // retorna a + 10; (e o conteúdo do bloco, sem repetir)
            (0, 21, 2, 1),  // { ... }
            (0, 0, 2, 1),   // a função
            (0, 0, 3, 0),   // o arquivo
        ]
    );
    // dentro dos parâmetros: nome, parâmetro, conteúdo dos parênteses, lista
    let c = cadeia(&lista[1]);
    assert_eq!(
        &c[..4],
        [(0, 9, 0, 10), (0, 9, 0, 19), (0, 8, 0, 20), (0, 0, 2, 1)]
    );
}

#[test]
fn selecao_com_erro_de_sintaxe_nao_quebra() {
    let r = pedir(
        "var x = (1 +\nescreva(x)\n",
        "textDocument/selectionRange",
        Json::objeto().com("positions", Json::Lista(vec![ponto(0, 9)])),
    );
    let c = cadeia(&r.lista().unwrap()[0]);
    assert_eq!(c.first(), Some(&(0, 9, 0, 10)));
    assert_eq!(c.last(), Some(&(0, 0, 2, 0)));
}

#[test]
fn dobras_de_blocos_comentarios_regioes_e_importacoes() {
    let texto = "\
importar matemática;
importar util;
// região contas
/* um comentário
   de duas linhas */
// linha um
// linha dois
função f() {
    escreva(\"/* não é comentário\");
    retorna 1;
}
// fim região
";
    let r = pedir(texto, "textDocument/foldingRange", Json::objeto());
    let mut dobras: Vec<(i64, i64, String)> = r
        .lista()
        .unwrap()
        .iter()
        .map(|d| {
            (
                d.obter("startLine").and_then(Json::inteiro).unwrap(),
                d.obter("endLine").and_then(Json::inteiro).unwrap(),
                d.obter("kind")
                    .and_then(Json::texto)
                    .unwrap_or("")
                    .to_string(),
            )
        })
        .collect();
    dobras.sort();
    assert_eq!(
        dobras,
        [
            (0, 1, "imports".to_string()),
            (2, 11, "region".to_string()),
            (3, 4, "comment".to_string()),
            (5, 6, "comment".to_string()),
            (7, 9, String::new()),
        ]
    );
}
