//! O servidor de linguagem conversando por mensagens: cada teste monta a
//! sequência de mensagens do editor, roda o servidor no mesmo processo e
//! confere as respostas e notificações.

use gandr_cli::json::Json;
use gandr_cli::lsp::servir;
use gandr_cli::lsp::transporte::{escrever_mensagem, ler_mensagem, Lida};
use std::path::PathBuf;

/// Uma conversa com o servidor: as mensagens são enfileiradas e enviadas de uma vez.
struct Conversa {
    entrada: Vec<u8>,
    id: i64,
}

impl Conversa {
    fn nova(opcoes: Json) -> Conversa {
        let mut c = Conversa {
            entrada: Vec::new(),
            id: 0,
        };
        c.pedido(
            "initialize",
            Json::objeto()
                .com("processId", Json::Nulo)
                .com("capabilities", Json::objeto())
                .com("initializationOptions", opcoes),
        );
        c.aviso("initialized", Json::objeto());
        c
    }

    fn pedido(&mut self, metodo: &str, params: Json) -> i64 {
        self.id += 1;
        let m = Json::objeto()
            .com("jsonrpc", "2.0")
            .com("id", self.id)
            .com("method", metodo)
            .com("params", params);
        escrever_mensagem(&mut self.entrada, &m);
        self.id
    }

    fn aviso(&mut self, metodo: &str, params: Json) {
        let m = Json::objeto()
            .com("jsonrpc", "2.0")
            .com("method", metodo)
            .com("params", params);
        escrever_mensagem(&mut self.entrada, &m);
    }

    fn abrir(&mut self, uri: &str, texto: &str) {
        self.aviso(
            "textDocument/didOpen",
            Json::objeto().com(
                "textDocument",
                Json::objeto()
                    .com("uri", uri)
                    .com("languageId", "gandr")
                    .com("version", 1)
                    .com("text", texto),
            ),
        );
    }

    fn mudar(&mut self, uri: &str, versao: i64, texto: &str) {
        self.aviso(
            "textDocument/didChange",
            Json::objeto()
                .com(
                    "textDocument",
                    Json::objeto().com("uri", uri).com("version", versao),
                )
                .com(
                    "contentChanges",
                    Json::Lista(vec![Json::objeto().com("text", texto)]),
                ),
        );
    }

    fn em(&mut self, metodo: &str, uri: &str, linha: i64, coluna: i64) -> i64 {
        self.pedido(metodo, posicao(uri, linha, coluna))
    }

    /// Fecha a conversa (shutdown e exit) e devolve o código de saída e as mensagens.
    fn terminar(mut self) -> (i32, Respostas) {
        self.pedido("shutdown", Json::Nulo);
        self.aviso("exit", Json::Nulo);
        let mut saida = Vec::new();
        let codigo = servir(&mut std::io::Cursor::new(self.entrada), &mut saida);
        let mut c = std::io::Cursor::new(saida);
        let mut msgs = Vec::new();
        while let Lida::Mensagem(m) = ler_mensagem(&mut c) {
            msgs.push(m);
        }
        (codigo, Respostas(msgs))
    }
}

struct Respostas(Vec<Json>);

impl Respostas {
    fn resultado(&self, id: i64) -> &Json {
        let m = self
            .0
            .iter()
            .find(|m| {
                m.obter("id").and_then(Json::inteiro) == Some(id) && m.obter("method").is_none()
            })
            .unwrap_or_else(|| panic!("sem resposta para o pedido {id}"));
        if let Some(e) = m.obter("error") {
            panic!("o pedido {id} deu erro: {}", e.escrever());
        }
        m.obter("result").unwrap()
    }

    fn erro(&self, id: i64) -> i64 {
        self.0
            .iter()
            .find(|m| m.obter("id").and_then(Json::inteiro) == Some(id))
            .and_then(|m| m.obter("error"))
            .and_then(|e| e.obter("code"))
            .and_then(Json::inteiro)
            .expect("esperava um erro")
    }

    /// Os diagnósticos publicados por último para `uri`.
    fn diagnosticos(&self, uri: &str) -> Vec<Json> {
        self.0
            .iter()
            .filter(|m| {
                m.obter("method").and_then(Json::texto) == Some("textDocument/publishDiagnostics")
            })
            .filter_map(|m| m.obter("params"))
            .rfind(|p| p.obter("uri").and_then(Json::texto) == Some(uri))
            .and_then(|p| p.obter("diagnostics"))
            .and_then(Json::lista)
            .map(<[Json]>::to_vec)
            .unwrap_or_default()
    }
}

fn posicao(uri: &str, linha: i64, coluna: i64) -> Json {
    Json::objeto()
        .com("textDocument", Json::objeto().com("uri", uri))
        .com(
            "position",
            Json::objeto().com("line", linha).com("character", coluna),
        )
}

fn faixa(j: &Json) -> (i64, i64, i64, i64) {
    let p = |a: &str, b: &str| {
        j.obter(a)
            .and_then(|x| x.obter(b))
            .and_then(Json::inteiro)
            .unwrap()
    };
    let s = j.obter("start").unwrap();
    let e = j.obter("end").unwrap();
    let _ = p;
    let n = |o: &Json, k: &str| o.obter(k).and_then(Json::inteiro).unwrap();
    (
        n(s, "line"),
        n(s, "character"),
        n(e, "line"),
        n(e, "character"),
    )
}

fn texto_de(j: &Json, caminho: &[&str]) -> String {
    let mut v = j;
    for k in caminho {
        v = v
            .obter(k)
            .unwrap_or_else(|| panic!("faltou `{k}` em {}", j.escrever()));
    }
    v.texto().unwrap().to_string()
}

fn rotulos(j: &Json) -> Vec<String> {
    j.obter("items")
        .and_then(Json::lista)
        .unwrap()
        .iter()
        .map(|i| texto_de(i, &["label"]))
        .collect()
}

/// Pasta temporária com os arquivos de um projeto.
fn pasta(nome: &str, arquivos: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gandr-lsp-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (n, t) in arquivos {
        std::fs::write(dir.join(n), t).unwrap();
    }
    // o servidor responde com o caminho real: no macOS `/var` é um atalho para
    // `/private/var`, e no Windows a pasta temporária vem com o nome curto
    gandr_pacotes::caminho_real(&dir).unwrap()
}

fn uri_de(p: &std::path::Path) -> String {
    gandr_cli::lsp::texto::uri_do_caminho(p)
}

const UTIL: &str = "\
/** Soma dois números. */
exportar função somar(a: inteiro, b: inteiro): inteiro {
    retorna a + b;
}

exportar classe Ponto {
    x: inteiro;
    y: inteiro;

    construtor(x: inteiro, y: inteiro) {
        isto.x = x;
        isto.y = y;
    }

    // Distância ao quadrado até a origem.
    norma(): inteiro {
        retorna isto.x * isto.x + isto.y * isto.y;
    }
}
";

const PRINCIPAL: &str = "\
importar { somar, Ponto } de \"util\";

// Saudação do aluno.
var ação: texto = \"olá\";
var nota = somar(1, 2);
var p = novo Ponto(3, 4);
escreva(p.norma(), ação.maiúsculo(), nota);
var conta: inteiro = \"é texto\";
";

#[test]
fn inicializa_e_desliga() {
    let mut c = Conversa::nova(Json::objeto());
    let desconhecido = c.pedido("gandr/metodoQueNaoExiste", Json::objeto());
    let (codigo, r) = c.terminar();
    assert_eq!(codigo, 0);
    let cap = r.resultado(1).obter("capabilities").unwrap();
    for k in [
        "hoverProvider",
        "definitionProvider",
        "completionProvider",
        "signatureHelpProvider",
        "documentSymbolProvider",
        "documentFormattingProvider",
        "foldingRangeProvider",
        "referencesProvider",
        "renameProvider",
        "semanticTokensProvider",
    ] {
        assert!(cap.obter(k).is_some(), "faltou {k}");
    }
    assert_eq!(r.erro(desconhecido), -32601);
}

#[test]
fn sair_sem_desligar_da_codigo_1_e_pedido_antes_de_iniciar_da_erro() {
    let mut entrada = Vec::new();
    escrever_mensagem(
        &mut entrada,
        &Json::objeto()
            .com("jsonrpc", "2.0")
            .com("id", 7)
            .com("method", "textDocument/hover")
            .com("params", Json::objeto()),
    );
    escrever_mensagem(
        &mut entrada,
        &Json::objeto().com("jsonrpc", "2.0").com("method", "exit"),
    );
    let mut saida = Vec::new();
    let codigo = servir(&mut std::io::Cursor::new(entrada), &mut saida);
    assert_eq!(codigo, 1);
    let texto = String::from_utf8(saida).unwrap();
    assert!(texto.contains("-32002"), "{texto}");
}

#[test]
fn diagnosticos_com_acentos_em_utf16() {
    let dir = pasta(
        "diag",
        &[("util.gandr", UTIL), ("principal.gandr", PRINCIPAL)],
    );
    let uri = uri_de(&dir.join("principal.gandr"));
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(&uri, PRINCIPAL);
    // uma linha com acentos antes do erro: as colunas contam unidades UTF-16
    let texto2 = "var cão = \"ação\"; var x: inteiro = \"não\";\n";
    let uri2 = "untitled:Sem%20t%C3%ADtulo-1";
    c.abrir(uri2, texto2);
    let (_, r) = c.terminar();
    let d = r.diagnosticos(&uri);
    let erro = d
        .iter()
        .find(|x| x.obter("code").and_then(Json::texto) == Some("E2003"))
        .expect("faltou o erro de tipo");
    assert_eq!(erro.obter("severity").and_then(Json::inteiro), Some(1));
    // `"é texto"` começa na coluna 21 da linha 7
    assert_eq!(faixa(erro.obter("range").unwrap()), (7, 21, 7, 30));
    let msg = texto_de(erro, &["message"]);
    assert!(msg.contains("tipo incompatível"), "{msg}");
    assert!(msg.contains("gandr explicar E2003"), "{msg}");
    assert!(texto_de(erro, &["codeDescription", "href"]).starts_with("https://"));
    // nada de erro no `importar` nem no uso de métodos e acentos
    assert!(
        d.iter().all(|x| {
            let c = x.obter("code").and_then(Json::texto).unwrap_or("");
            !c.starts_with('E') || c == "E2003"
        }),
        "{:?}",
        d.iter().map(Json::escrever).collect::<Vec<_>>()
    );
    let d2 = r.diagnosticos(uri2);
    let e2 = d2
        .iter()
        .find(|x| x.obter("code").and_then(Json::texto) == Some("E2003"))
        .unwrap();
    let ini = texto2.find("\"não\"").unwrap();
    let col16 = texto2[..ini].encode_utf16().count() as i64;
    let fim16 = col16 + "\"não\"".encode_utf16().count() as i64;
    assert_eq!(faixa(e2.obter("range").unwrap()), (0, col16, 0, fim16));
}

#[test]
fn erro_em_modulo_importado_aparece_no_importar() {
    let ruim = "exportar função f(): inteiro {\n    retorna \"x\";\n}\n";
    let dir = pasta("modulo", &[("ruim.gandr", ruim)]);
    let uri = uri_de(&dir.join("principal.gandr"));
    let texto = "importar { f } de \"ruim\";\nescreva(f());\n";
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(&uri, texto);
    let (_, r) = c.terminar();
    let d = r.diagnosticos(&uri);
    assert_eq!(
        d.len(),
        1,
        "{:?}",
        d.iter().map(Json::escrever).collect::<Vec<_>>()
    );
    assert_eq!(faixa(d[0].obter("range").unwrap()).0, 0);
    assert!(texto_de(&d[0], &["message"]).contains("ruim.gandr"));
    let rel = d[0]
        .obter("relatedInformation")
        .and_then(Json::lista)
        .unwrap();
    assert!(texto_de(&rel[0], &["location", "uri"]).ends_with("ruim.gandr"));
}

#[test]
fn hover_de_variavel_funcao_metodo_e_nativa() {
    let dir = pasta("hover", &[("util.gandr", UTIL)]);
    let uri = uri_de(&dir.join("principal.gandr"));
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(&uri, PRINCIPAL);
    let var = c.em("textDocument/hover", &uri, 5, 4); // p
    let func = c.em("textDocument/hover", &uri, 4, 12); // somar
    let metodo = c.em("textDocument/hover", &uri, 6, 11); // norma
    let acento = c.em("textDocument/hover", &uri, 6, 20); // ação
    let nativa = c.em("textDocument/hover", &uri, 6, 2); // escreva
    let metodo_nativo = c.em("textDocument/hover", &uri, 6, 26); // maiúsculo
    let nada = c.em("textDocument/hover", &uri, 2, 0);
    let (_, r) = c.terminar();
    let valor = |id| texto_de(r.resultado(id), &["contents", "value"]);
    assert!(valor(var).contains("var p: Ponto"), "{}", valor(var));
    let f = valor(func);
    assert!(
        f.contains("função somar(a: inteiro, b: inteiro): inteiro"),
        "{f}"
    );
    assert!(f.contains("Soma dois números."), "{f}");
    let m = valor(metodo);
    assert!(
        m.contains("norma(): inteiro") && m.contains("Distância ao quadrado"),
        "{m}"
    );
    let a = valor(acento);
    assert!(
        a.contains("var ação: texto") && a.contains("Saudação do aluno."),
        "{a}"
    );
    assert!(valor(nativa).contains("função escreva("));
    assert!(valor(metodo_nativo).contains("maiusculo"));
    assert!(r.resultado(nada).eh_nulo());
}

#[test]
fn definicao_referencias_e_renomear() {
    let dir = pasta("def", &[("util.gandr", UTIL)]);
    let uri = uri_de(&dir.join("principal.gandr"));
    let uri_util = uri_de(&dir.join("util.gandr"));
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(&uri, PRINCIPAL);
    let local = c.em("textDocument/definition", &uri, 6, 21); // ação
    let outro = c.em("textDocument/definition", &uri, 4, 12); // somar em util
    let metodo = c.em("textDocument/definition", &uri, 6, 11); // norma em util
    let classe = c.em("textDocument/definition", &uri, 5, 14); // Ponto
    let mut p = posicao(&uri, 3, 5);
    p.inserir("context", Json::objeto().com("includeDeclaration", true));
    let refs = c.pedido("textDocument/references", p);
    let mut p = posicao(&uri, 3, 5);
    p.inserir("newName", "saudação");
    let ren = c.pedido("textDocument/rename", p);
    let mut p = posicao(&uri, 3, 5);
    p.inserir("newName", "se");
    let ren_ruim = c.pedido("textDocument/rename", p);
    let (_, r) = c.terminar();
    let l = r.resultado(local);
    assert_eq!(texto_de(l, &["uri"]), uri);
    assert_eq!(faixa(l.obter("range").unwrap()), (3, 4, 3, 8));
    let o = r.resultado(outro);
    assert_eq!(texto_de(o, &["uri"]), uri_util);
    assert_eq!(faixa(o.obter("range").unwrap()).0, 1);
    let m = r.resultado(metodo);
    assert_eq!(texto_de(m, &["uri"]), uri_util);
    assert_eq!(faixa(m.obter("range").unwrap()).0, 15);
    assert_eq!(faixa(r.resultado(classe).obter("range").unwrap()).0, 5);
    assert_eq!(r.resultado(refs).lista().unwrap().len(), 2);
    let mudancas = r.resultado(ren).obter("changes").unwrap();
    let edicoes = mudancas.obter(&uri).and_then(Json::lista).unwrap();
    assert_eq!(edicoes.len(), 2);
    assert_eq!(texto_de(&edicoes[0], &["newText"]), "saudação");
    assert_eq!(r.erro(ren_ruim), -32602);
}

#[test]
fn completar_so_mostra_membros_que_se_podem_usar() {
    let texto = "classe Conta {\n    privado saldo: real = 0;\n    protegido taxa: real = 0;\n    dona: texto = \"\";\n    privado conferir() {}\n    ver(outra: Conta) {\n        escreva(outra.dona);\n    }\n}\nclasse Poupanca herda Conta {\n    render() {\n        escreva(isto.dona);\n    }\n}\nvar c = novo Conta();\nescreva(c.dona);\n";
    let mut c = Conversa::nova(Json::objeto());
    let uri = "file:///conta.gandr";
    c.abrir(uri, texto);
    let dentro = c.em("textDocument/completion", uri, 6, 22);
    let filha = c.em("textDocument/completion", uri, 11, 21);
    let fora = c.em("textDocument/completion", uri, 15, 10);
    let (_, r) = c.terminar();
    let tem = |id: i64| {
        let v = rotulos(r.resultado(id));
        ["dona", "taxa", "saldo", "conferir"].map(|n| v.iter().any(|x| x == n))
    };
    assert_eq!(tem(dentro), [true, true, true, true]);
    assert_eq!(tem(filha), [true, true, false, false]);
    assert_eq!(tem(fora), [true, false, false, false]);
}

#[test]
fn completar_nomes_metodos_modulos_e_importacoes() {
    let dir = pasta("comp", &[("util.gandr", UTIL)]);
    let uri = uri_de(&dir.join("principal.gandr"));
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(&uri, PRINCIPAL);
    c.mudar(&uri, 2, &format!("{PRINCIPAL}p.\n"));
    let objeto = c.em("textDocument/completion", &uri, 8, 2);
    c.mudar(&uri, 3, &format!("{PRINCIPAL}ação.\n"));
    let texto = c.em("textDocument/completion", &uri, 8, 5);
    c.mudar(
        &uri,
        4,
        &format!("importar matemática\n{PRINCIPAL}matemática.r\n"),
    );
    let modulo = c.em("textDocument/completion", &uri, 9, 12);
    c.mudar(&uri, 5, &format!("{PRINCIPAL}so\n"));
    let nomes = c.em("textDocument/completion", &uri, 8, 2);
    c.mudar(&uri, 6, &format!("importar x de \n{PRINCIPAL}"));
    let importar = c.em("textDocument/completion", &uri, 0, 14);
    let (_, r) = c.terminar();
    let o = rotulos(r.resultado(objeto));
    assert!(
        o.contains(&"x".into()) && o.contains(&"norma".into()),
        "{o:?}"
    );
    let t = rotulos(r.resultado(texto));
    assert!(
        t.contains(&"maiusculo".into()) && t.contains(&"tamanho".into()),
        "{t:?}"
    );
    let m = rotulos(r.resultado(modulo));
    assert!(
        m.contains(&"raiz".into()) && m.contains(&"pi".into()),
        "{m:?}"
    );
    let n = rotulos(r.resultado(nomes));
    // só o que tem as letras digitadas, na ordem (funções, nativas, palavras)
    for esperado in ["somar", "seno", "senao", "isto"] {
        assert!(n.contains(&esperado.into()), "faltou {esperado} em {n:?}");
    }
    for fora in ["escreva", "enquanto", "ação"] {
        assert!(!n.contains(&fora.into()), "sobrou {fora} em {n:?}");
    }
    let i = rotulos(r.resultado(importar));
    assert!(
        i.contains(&"matematica".into()) && i.contains(&"util".into()),
        "{i:?}"
    );
}

#[test]
fn assinatura_simbolos_dobras_e_tokens() {
    let dir = pasta("sig", &[("util.gandr", UTIL)]);
    let uri = uri_de(&dir.join("util.gandr"));
    let uri_p = uri_de(&dir.join("principal.gandr"));
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(&uri, UTIL);
    c.abrir(
        &uri_p,
        "importar { somar } de \"util\"\nescreva(somar(1, \n",
    );
    let sig = c.em("textDocument/signatureHelp", &uri_p, 1, 17);
    let sig_nativa = c.em("textDocument/signatureHelp", &uri_p, 1, 8);
    let simb = c.pedido(
        "textDocument/documentSymbol",
        Json::objeto().com("textDocument", Json::objeto().com("uri", uri.as_str())),
    );
    let dobras = c.pedido(
        "textDocument/foldingRange",
        Json::objeto().com("textDocument", Json::objeto().com("uri", uri.as_str())),
    );
    let tokens = c.pedido(
        "textDocument/semanticTokens/full",
        Json::objeto().com("textDocument", Json::objeto().com("uri", uri.as_str())),
    );
    let (_, r) = c.terminar();
    let s = r.resultado(sig);
    let assin = &s.obter("signatures").and_then(Json::lista).unwrap()[0];
    assert_eq!(
        texto_de(assin, &["label"]),
        "somar(a: inteiro, b: inteiro): inteiro"
    );
    assert_eq!(s.obter("activeParameter").and_then(Json::inteiro), Some(1));
    let n = r.resultado(sig_nativa);
    assert!(texto_de(
        &n.obter("signatures").and_then(Json::lista).unwrap()[0],
        &["label"]
    )
    .starts_with("escreva("));
    let simbolos = r.resultado(simb).lista().unwrap();
    let nomes: Vec<String> = simbolos.iter().map(|s| texto_de(s, &["name"])).collect();
    assert_eq!(nomes, ["somar", "Ponto"]);
    let filhos: Vec<String> = simbolos[1]
        .obter("children")
        .and_then(Json::lista)
        .unwrap()
        .iter()
        .map(|s| texto_de(s, &["name"]))
        .collect();
    assert_eq!(filhos, ["x", "y", "construtor", "norma"]);
    let d = r.resultado(dobras).lista().unwrap();
    assert!(d.iter().any(|x| {
        x.obter("startLine").and_then(Json::inteiro) == Some(5)
            && x.obter("endLine").and_then(Json::inteiro) == Some(17)
    }));
    let t = r
        .resultado(tokens)
        .obter("data")
        .and_then(Json::lista)
        .unwrap();
    assert!(!t.is_empty() && t.len() % 5 == 0);
}

#[test]
fn formatar_e_documento_pela_metade() {
    let uri = "untitled:rascunho";
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(uri, "var   x=1;\nse x>0 {escreva( x );}\n");
    let fmt = c.pedido(
        "textDocument/formatting",
        Json::objeto()
            .com("textDocument", Json::objeto().com("uri", uri))
            .com(
                "options",
                Json::objeto().com("tabSize", 4).com("insertSpaces", true),
            ),
    );
    // documentos incompletos não derrubam o servidor
    let mut ids = Vec::new();
    for (k, t) in [
        "var x = ",
        "classe A {",
        "função f(a: inteiro",
        "importar { } de \"",
        "x.",
        "\"aberto",
        "para cada",
        "var ç = [1, 2,",
        "}}}}",
        "",
    ]
    .iter()
    .enumerate()
    {
        c.mudar(uri, k as i64 + 2, t);
        let col = t.encode_utf16().count() as i64;
        ids.push(c.em("textDocument/completion", uri, 0, col));
        ids.push(c.em("textDocument/hover", uri, 0, col / 2));
        ids.push(c.em("textDocument/signatureHelp", uri, 0, col));
        ids.push(c.em("textDocument/definition", uri, 0, col / 2));
    }
    let (codigo, r) = c.terminar();
    assert_eq!(codigo, 0);
    let e = r.resultado(fmt).lista().unwrap();
    assert!(texto_de(&e[0], &["newText"]).starts_with("var x = 1;\nse x > 0 {"));
    for id in ids {
        r.resultado(id);
    }
}

#[test]
fn nivel_e_dicas_vindos_do_editor() {
    let texto = "classe A {\n}\n";
    let uri = "untitled:nivel";
    let mut c = Conversa::nova(Json::objeto().com("nivel", "algoritmos1"));
    c.abrir(uri, texto);
    let (_, r) = c.terminar();
    let d = r.diagnosticos(uri);
    assert!(
        d.iter()
            .any(|x| x.obter("code").and_then(Json::texto) == Some("E2050")),
        "{:?}",
        d.iter().map(Json::escrever).collect::<Vec<_>>()
    );
    // o mesmo arquivo sem nível na configuração não tem erro
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(uri, texto);
    let (_, r) = c.terminar();
    assert!(r
        .diagnosticos(uri)
        .iter()
        .all(|x| x.obter("severity").and_then(Json::inteiro) != Some(1)));
}

#[test]
fn dialeto_visualg() {
    let uri = "file:///tmp/gandr-teste-lsp/exemplo.alg";
    let texto = "algoritmo \"teste\"\nvar\n  x: inteiro\ninicio\n  x <- \"não\"\n  escreval(x)\nfimalgoritmo\n";
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(uri, texto);
    let (_, r) = c.terminar();
    let d = r.diagnosticos(uri);
    assert_eq!(d.len(), 1);
    assert_eq!(faixa(d[0].obter("range").unwrap()).0, 4);
}

/// Uma conversa que abre uma pasta de trabalho.
fn conversa_na_pasta(dir: &std::path::Path) -> Conversa {
    let mut c = Conversa {
        entrada: Vec::new(),
        id: 0,
    };
    c.pedido(
        "initialize",
        Json::objeto()
            .com("processId", Json::Nulo)
            .com("rootUri", uri_de(dir))
            .com("capabilities", Json::objeto()),
    );
    c.aviso("initialized", Json::objeto());
    c
}

fn faixa_toda(uri: &str) -> Json {
    Json::objeto()
        .com("textDocument", Json::objeto().com("uri", uri))
        .com(
            "range",
            Json::objeto()
                .com("start", Json::objeto().com("line", 0).com("character", 0))
                .com("end", Json::objeto().com("line", 99).com("character", 0)),
        )
}

#[test]
fn acoes_dicas_lentes_e_simbolos() {
    let dir = pasta(
        "acoes",
        &[
            ("util.gandr", UTIL),
            (
                "contas.teste.gandr",
                "importar testes\n\ntestes.teste(\"soma\", função() {\n    afirme 1 + 1 == 2\n})\n",
            ),
        ],
    );
    let uri = uri_de(&dir.join("principal.gandr"));
    let uri_teste = uri_de(&dir.join("contas.teste.gandr"));
    let texto = format!("{PRINCIPAL}escreva(tamnho([1]));\n");
    let mut c = conversa_na_pasta(&dir);
    c.abrir(&uri, &texto);
    c.abrir(
        &uri_teste,
        &std::fs::read_to_string(dir.join("contas.teste.gandr")).unwrap(),
    );
    let acoes = c.pedido("textDocument/codeAction", faixa_toda(&uri));
    let dicas = c.pedido("textDocument/inlayHint", faixa_toda(&uri));
    let lentes = c.pedido(
        "textDocument/codeLens",
        Json::objeto().com("textDocument", Json::objeto().com("uri", uri.as_str())),
    );
    let lentes_teste = c.pedido(
        "textDocument/codeLens",
        Json::objeto().com(
            "textDocument",
            Json::objeto().com("uri", uri_teste.as_str()),
        ),
    );
    let simbolos = c.pedido("workspace/symbol", Json::objeto().com("query", "pont"));
    let (_, r) = c.terminar();
    let cap = r.resultado(1).obter("capabilities").unwrap();
    for k in [
        "codeActionProvider",
        "inlayHintProvider",
        "codeLensProvider",
        "workspaceSymbolProvider",
    ] {
        assert!(cap.obter(k).is_some(), "faltou {k}");
    }
    // A correção troca `tamnho` por `tamanho`.
    let acoes = r.resultado(acoes).lista().unwrap();
    let troca = acoes
        .iter()
        .find(|a| texto_de(a, &["title"]).contains("tamanho"))
        .expect("faltou a correção de tamnho");
    assert_eq!(texto_de(troca, &["kind"]), "quickfix");
    let edicoes = troca
        .obter("edit")
        .and_then(|e| e.obter("changes"))
        .and_then(|c| c.obter(&uri))
        .and_then(Json::lista)
        .unwrap();
    assert_eq!(texto_de(&edicoes[0], &["newText"]), "tamanho");
    assert_eq!(faixa(edicoes[0].obter("range").unwrap()), (8, 8, 8, 14));
    // Dicas: o tipo de `nota`; os nomes `a:`/`b:` em `somar(1, 2)` e
    // `x:`/`y:` em `novo Ponto(3, 4)`. O tipo de `p` já está no `novo Ponto`.
    let dicas: Vec<String> = r
        .resultado(dicas)
        .lista()
        .unwrap()
        .iter()
        .map(|d| texto_de(d, &["label"]))
        .collect();
    for d in [": inteiro", "a:", "b:", "x:", "y:"] {
        assert!(dicas.iter().any(|x| x == d), "faltou a dica {d}: {dicas:?}");
    }
    for d in [": texto", ": Ponto", "valores:"] {
        assert!(
            !dicas.iter().any(|x| x == d),
            "sobrou a dica {d}: {dicas:?}"
        );
    }
    // Lentes.
    let l = r.resultado(lentes).lista().unwrap();
    assert_eq!(texto_de(&l[0], &["command", "command"]), "gandr.executar");
    let l = r.resultado(lentes_teste).lista().unwrap();
    assert_eq!(l.len(), 2);
    assert_eq!(texto_de(&l[1], &["command", "command"]), "gandr.testar");
    let args = l[1]
        .obter("command")
        .and_then(|c| c.obter("arguments"))
        .unwrap();
    assert_eq!(args.lista().unwrap()[1].texto(), Some("soma"));
    assert_eq!(faixa(l[1].obter("range").unwrap()).0, 2);
    // Símbolos da pasta: `Ponto` está em util.gandr, que nem foi aberto.
    let s = r.resultado(simbolos).lista().unwrap();
    let ponto = s
        .iter()
        .find(|x| texto_de(x, &["name"]) == "Ponto")
        .expect("faltou Ponto");
    assert!(texto_de(ponto, &["location", "uri"]).ends_with("util.gandr"));
}

#[test]
fn renomear_arquivo_atualiza_os_imports() {
    let dir = pasta(
        "renomear",
        &[
            ("util.gandr", UTIL),
            ("principal.gandr", PRINCIPAL),
            (
                "outro.gandr",
                "importar util;\nescreva(util.somar(1, 2));\n",
            ),
        ],
    );
    std::fs::create_dir_all(dir.join("lib")).unwrap();
    let mut c = conversa_na_pasta(&dir);
    let ren = c.pedido(
        "workspace/willRenameFiles",
        Json::objeto().com(
            "files",
            Json::Lista(vec![Json::objeto()
                .com("oldUri", uri_de(&dir.join("util.gandr")))
                .com("newUri", uri_de(&dir.join("lib/util.gandr")))]),
        ),
    );
    let (_, r) = c.terminar();
    let cap = r.resultado(1).obter("capabilities").unwrap();
    assert!(cap
        .obter("workspace")
        .and_then(|w| w.obter("fileOperations"))
        .and_then(|f| f.obter("willRename"))
        .is_some());
    let mudancas = r.resultado(ren).obter("changes").unwrap();
    let principal = mudancas
        .obter(&uri_de(&dir.join("principal.gandr")))
        .and_then(Json::lista)
        .unwrap();
    assert_eq!(texto_de(&principal[0], &["newText"]), "\"lib/util\"");
    let outro = mudancas
        .obter(&uri_de(&dir.join("outro.gandr")))
        .and_then(Json::lista)
        .unwrap();
    assert_eq!(
        texto_de(&outro[0], &["newText"]),
        "tudo como util de \"lib/util\""
    );
}

#[test]
fn definicao_dentro_de_um_pacote_e_erro_de_pacote_nao_declarado() {
    let dir = pasta(
        "pacote",
        &[(
            "pacote.toml",
            "[pacote]\nnome = \"app\"\n\n[dependencias]\ncores = { caminho = \"cores\" }\n",
        )],
    );
    std::fs::create_dir_all(dir.join("cores")).unwrap();
    std::fs::write(
        dir.join("cores/pacote.toml"),
        "[pacote]\nnome = \"cores\"\nversao = \"1.0.0\"\n\n[dependencias]\nbase = { caminho = \"../base\" }\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("base")).unwrap();
    std::fs::write(dir.join("base/pacote.toml"), "[pacote]\nnome = \"base\"\n").unwrap();
    std::fs::write(dir.join("base/principal.gandr"), "exportar const x = 1;\n").unwrap();
    std::fs::write(
        dir.join("cores/principal.gandr"),
        "// Cores.\n\nexportar função vermelho(): texto {\n    retorna \"vermelho\";\n}\n",
    )
    .unwrap();
    let uri = uri_de(&dir.join("principal.gandr"));
    let uri_cores = uri_de(&dir.join("cores/principal.gandr"));
    let uri_ruim = uri_de(&dir.join("ruim.gandr"));
    let mut c = conversa_na_pasta(&dir);
    c.abrir(
        &uri,
        "importar { vermelho } de \"cores\";\nescreva(vermelho());\n",
    );
    // `base` é dependência de `cores`, não do projeto
    c.abrir(&uri_ruim, "importar { x } de \"base\";\nescreva(x);\n");
    let def = c.em("textDocument/definition", &uri, 1, 10);
    let (_, r) = c.terminar();
    assert!(
        r.diagnosticos(&uri).is_empty(),
        "{:?}",
        r.diagnosticos(&uri)
    );
    let d = r.resultado(def);
    assert_eq!(texto_de(d, &["uri"]), uri_cores);
    assert_eq!(faixa(d.obter("range").unwrap()).0, 2);
    let ruim = r.diagnosticos(&uri_ruim);
    assert_eq!(texto_de(&ruim[0], &["code"]), "E2170", "{ruim:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

const FORMAS: &str = "\
exportar interface Forma {
    area(): real;
}

exportar função dobro(x: real): real {
    retorna x * 2.0;
}
";

const QUADRADO: &str = "\
importar { Forma, dobro } de \"formas\";

exportar classe Quadrado implementa Forma {
    lado: real;

    construtor(lado: real) {
        isto.lado = lado;
    }

    area(): real {
        retorna dobro(isto.lado) * isto.lado / 2.0;
    }
}
";

const USA_FORMAS: &str = "\
importar { Forma, dobro } de \"formas\";
importar { Quadrado } de \"quadrado\";

função mostrar(f: Forma) {
    escreva(f.area());
}

mostrar(novo Quadrado(2.0));
escreva(dobro(3.0));
";

/// Item de hierarquia apontando para um nome de um arquivo da pasta.
fn item_de(dir: &std::path::Path, arquivo: &str, texto: &str, nome: &str) -> Json {
    let caminho = dir.join(arquivo);
    Json::objeto().com(
        "item",
        Json::objeto()
            .com("name", nome)
            .com("uri", uri_de(&caminho))
            .com(
                "data",
                Json::objeto()
                    .com("chave", caminho.to_string_lossy().as_ref())
                    .com("d", texto.find(nome).unwrap() as i64),
            ),
    )
}

fn uris(j: &Json) -> Vec<String> {
    let mut v: Vec<String> = j
        .lista()
        .unwrap()
        .iter()
        .map(|l| texto_de(l, &["uri"]))
        .map(|u| u.rsplit('/').next().unwrap().to_string())
        .collect();
    v.sort();
    v
}

#[test]
fn usos_renomear_e_hierarquias_no_projeto_inteiro() {
    let dir = pasta(
        "projeto",
        &[
            ("formas.gandr", FORMAS),
            ("quadrado.gandr", QUADRADO),
            ("principal.gandr", USA_FORMAS),
        ],
    );
    let uri = uri_de(&dir.join("principal.gandr"));
    let uri_formas = uri_de(&dir.join("formas.gandr"));
    let mut c = conversa_na_pasta(&dir);
    c.abrir(&uri, USA_FORMAS);
    c.abrir(&uri_formas, FORMAS);
    // `dobro` no fim do arquivo principal
    let refs = c.em("textDocument/references", &uri, 8, 9);
    let mut ren = posicao(&uri, 8, 9);
    ren.inserir("newName", Json::from("duplo"));
    let ren = c.pedido("textDocument/rename", ren);
    // `Forma` no parâmetro e `area` em `f.area()`
    let imp_classe = c.em("textDocument/implementation", &uri, 3, 18);
    let imp_metodo = c.em("textDocument/implementation", &uri, 4, 15);
    let prep_tipos = c.em("textDocument/prepareTypeHierarchy", &uri, 3, 18);
    let subtipos = c.pedido(
        "typeHierarchy/subtypes",
        item_de(&dir, "formas.gandr", FORMAS, "Forma"),
    );
    let supertipos = c.pedido(
        "typeHierarchy/supertypes",
        item_de(&dir, "quadrado.gandr", QUADRADO, "Quadrado"),
    );
    let prep_chamadas = c.em("textDocument/prepareCallHierarchy", &uri, 8, 9);
    let chegam = c.pedido(
        "callHierarchy/incomingCalls",
        item_de(&dir, "formas.gandr", FORMAS, "dobro"),
    );
    let saem = c.pedido(
        "callHierarchy/outgoingCalls",
        item_de(&dir, "quadrado.gandr", QUADRADO, "area"),
    );
    // mudar a assinatura de `dobro` mexeria nos outros dois arquivos
    let mut mudar = posicao(&uri_formas, 4, 18);
    mudar.inserir("parametros", Json::Lista(Vec::new()));
    let mudar = c.pedido("gandr/mudarAssinatura", mudar);
    let p = posicao(&uri_formas, 4, 18);
    let ponto = p.obter("position").cloned().unwrap();
    let acoes = c.pedido(
        "textDocument/codeAction",
        Json::objeto()
            .com(
                "textDocument",
                Json::objeto().com("uri", uri_formas.as_str()),
            )
            .com(
                "range",
                Json::objeto().com("start", ponto.clone()).com("end", ponto),
            ),
    );
    let (_, r) = c.terminar();

    let cap = r.resultado(1).obter("capabilities").unwrap();
    for k in [
        "implementationProvider",
        "typeHierarchyProvider",
        "callHierarchyProvider",
    ] {
        assert!(cap.obter(k).is_some(), "faltou {k}");
    }
    assert_eq!(
        uris(r.resultado(refs)),
        [
            "formas.gandr",
            "principal.gandr",
            "principal.gandr",
            "quadrado.gandr",
            "quadrado.gandr"
        ]
    );
    let mudancas = r.resultado(ren).obter("changes").unwrap();
    for arquivo in ["formas.gandr", "principal.gandr", "quadrado.gandr"] {
        assert!(
            mudancas.obter(&uri_de(&dir.join(arquivo))).is_some(),
            "renomear não mexeu em {arquivo}: {}",
            mudancas.escrever()
        );
    }
    assert_eq!(uris(r.resultado(imp_classe)), ["quadrado.gandr"]);
    let m = r.resultado(imp_metodo).lista().unwrap();
    assert_eq!(m.len(), 1);
    assert_eq!(faixa(m[0].obter("range").unwrap()).0, 9, "{m:?}");
    let t = r.resultado(prep_tipos).lista().unwrap();
    assert_eq!(texto_de(&t[0], &["name"]), "Forma");
    assert_eq!(texto_de(&t[0], &["detail"]), "formas.gandr");
    let sub = r.resultado(subtipos).lista().unwrap();
    assert_eq!(sub.len(), 1);
    assert_eq!(texto_de(&sub[0], &["name"]), "Quadrado");
    let sup = r.resultado(supertipos).lista().unwrap();
    assert_eq!(texto_de(&sup[0], &["name"]), "Forma");
    let ch = r.resultado(prep_chamadas).lista().unwrap();
    assert_eq!(texto_de(&ch[0], &["name"]), "dobro");
    let mut quem: Vec<String> = r
        .resultado(chegam)
        .lista()
        .unwrap()
        .iter()
        .map(|x| texto_de(x, &["from", "name"]))
        .collect();
    quem.sort();
    assert_eq!(quem, ["area", "principal.gandr"]);
    let para: Vec<String> = r
        .resultado(saem)
        .lista()
        .unwrap()
        .iter()
        .map(|x| texto_de(x, &["to", "name"]))
        .collect();
    assert_eq!(para, ["dobro"]);
    assert_eq!(r.erro(mudar), -32803);
    // apagar `dobro` com segurança quebraria os outros arquivos
    let apagar = r
        .resultado(acoes)
        .lista()
        .unwrap()
        .iter()
        .find(|a| texto_de(a, &["title"]).starts_with("Apagar `dobro`"))
        .expect("faltou a ação de apagar")
        .clone();
    assert!(apagar.obter("edit").is_none());
    let motivo = texto_de(&apagar, &["disabled", "reason"]);
    assert!(
        motivo.contains("principal.gandr") && motivo.contains("quadrado.gandr"),
        "{motivo}"
    );
}

#[test]
fn assinatura_mostra_todas_as_versoes() {
    let fonte = "classe Calc {\n    construtor() { }\n    construtor(x: inteiro) { }\n    soma(a: inteiro): inteiro { retorna a; }\n    soma(a: inteiro, b: inteiro): inteiro { retorna a + b; }\n}\nvar c = novo Calc(1);\nescreva(c.soma(1, 2));\nc.soma(2);\n";
    let dir = pasta("sobrecarga", &[("principal.gandr", fonte)]);
    let uri = uri_de(&dir.join("principal.gandr"));
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(&uri, fonte);
    let met = c.em("textDocument/signatureHelp", &uri, 7, 18);
    let cons = c.em("textDocument/signatureHelp", &uri, 6, 18);
    let comp = c.em("textDocument/completion", &uri, 8, 2);
    let def1 = c.em("textDocument/definition", &uri, 7, 11);
    let def2 = c.em("textDocument/definition", &uri, 8, 3);
    let (_, r) = c.terminar();
    let linha_def = |id| {
        let d = r.resultado(id);
        let d = d.lista().map(|l| l[0].clone()).unwrap_or_else(|| d.clone());
        d.obter("range")
            .and_then(|x| x.obter("start"))
            .and_then(|x| x.obter("line"))
            .and_then(Json::inteiro)
    };
    assert_eq!(
        linha_def(def1),
        Some(4),
        "soma(1, 2) vai à versão de dois parâmetros"
    );
    assert_eq!(
        linha_def(def2),
        Some(3),
        "soma(2) vai à versão de um parâmetro"
    );
    let itens = r.resultado(comp);
    let itens = itens
        .obter("items")
        .and_then(Json::lista)
        .or_else(|| itens.lista())
        .unwrap();
    let somas: Vec<&Json> = itens
        .iter()
        .filter(|i| texto_de(i, &["label"]) == "soma")
        .collect();
    assert_eq!(somas.len(), 1, "um item só para as duas versões");
    assert!(
        texto_de(somas[0], &["detail"]).contains("+1 versão"),
        "{:?}",
        somas[0]
    );
    let m = r.resultado(met);
    let rot: Vec<String> = m
        .obter("signatures")
        .and_then(Json::lista)
        .unwrap()
        .iter()
        .map(|s| texto_de(s, &["label"]))
        .collect();
    assert_eq!(
        rot,
        [
            "soma(a: inteiro): inteiro",
            "soma(a: inteiro, b: inteiro): inteiro"
        ]
    );
    assert_eq!(m.obter("activeSignature").and_then(Json::inteiro), Some(1));
    let k = r.resultado(cons);
    assert_eq!(
        k.obter("signatures").and_then(Json::lista).unwrap().len(),
        2,
        "{k:?}"
    );
}

#[test]
fn tipos_com_tamanho_no_hover_e_no_completar() {
    let dir = pasta("tamanho", &[]);
    let uri = uri_de(&dir.join("principal.gandr"));
    let texto = "var cor: byte = 200;\nvar media: float = 1.5;\nvar maior = int.máximo;\nescreva(cor, media, maior);\n";
    let mut c = Conversa::nova(Json::objeto());
    c.abrir(&uri, texto);
    let cor = c.em("textDocument/hover", &uri, 0, 5);
    let media = c.em("textDocument/hover", &uri, 1, 5);
    let limite = c.em("textDocument/hover", &uri, 2, 17);
    c.mudar(&uri, 2, &format!("{texto}var n: by\n"));
    let tipos = c.em("textDocument/completion", &uri, 4, 9);
    c.mudar(&uri, 3, &format!("{texto}cor.\n"));
    let metodos = c.em("textDocument/completion", &uri, 4, 4);
    let (_, r) = c.terminar();
    let valor = |id| texto_de(r.resultado(id), &["contents", "value"]);
    let h = valor(cor);
    assert!(
        h.contains("var cor: byte") && h.contains("0 a 255") && h.contains("E3026"),
        "{h}"
    );
    let h = valor(media);
    assert!(
        h.contains("var media: float") && h.contains("32 bits"),
        "{h}"
    );
    let h = valor(limite);
    assert!(h.contains("2147483647"), "{h}");
    let t = rotulos(r.resultado(tipos));
    assert!(t.contains(&"byte".into()), "{t:?}");
    let m = rotulos(r.resultado(metodos));
    assert!(m.contains(&"ePar".into()), "{m:?}");
}
