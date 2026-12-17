//! O servidor de linguagem dentro do processo, para os editores do Gandr.
//!
//! O editor web (pelo `gandr.wasm`) e o app de computador (pelo núcleo
//! nativo) mandam o projeto inteiro e um pedido do protocolo: completar,
//! ajuda de assinatura, hover, ir para a definição, preparar e fazer a troca
//! de nome. A sessão guarda os documentos entre uma consulta e outra, troca
//! só os que mudaram e analisa de novo só o arquivo consultado. As respostas
//! são as mesmas do `gandr lsp`, com os endereços `file://` trocados pelos
//! nomes dos arquivos do projeto.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use super::texto::{decodificar, uri_do_caminho, Linhas};
use super::{idioma_de, Documento, Opcoes, Servidor};
use crate::json::Json;

/// Pasta de mentira onde ficam os arquivos do projeto do editor.
const PASTA: &str = "/projeto/";

thread_local! {
    static SESSAO: RefCell<Option<Servidor<'static>>> = const { RefCell::new(None) };
}

fn nova() -> Servidor<'static> {
    // os diagnósticos publicados não vão a lugar nenhum: o editor já os
    // pede com `verificar_projeto`
    let saida: &'static mut std::io::Sink = Box::leak(Box::new(std::io::sink()));
    Servidor {
        saida,
        docs: HashMap::new(),
        // os editores do Gandr aplicam trechos com campos
        opcoes: Opcoes {
            snippets: true,
            ..Opcoes::default()
        },
        iniciado: true,
        desligando: false,
        raizes: Vec::new(),
        sujos: Vec::new(),
        guardadas: Default::default(),
    }
}

/// Endereço `file://` de um arquivo do projeto.
pub fn uri_do_arquivo(nome: &str) -> String {
    uri_do_caminho(Path::new(&format!("{PASTA}{nome}")))
}

/// Nome do arquivo do projeto de um endereço (`None`: não é do projeto).
fn nome_da_uri(uri: &str) -> Option<String> {
    let resto = uri.strip_prefix("file://")?;
    decodificar(resto).strip_prefix(PASTA).map(str::to_string)
}

/// Troca, em textos e chaves, os endereços do projeto pelos nomes dos arquivos.
fn com_nomes(j: Json) -> Json {
    match j {
        Json::Texto(t) => Json::Texto(nome_da_uri(&t).unwrap_or(t)),
        Json::Lista(v) => Json::Lista(v.into_iter().map(com_nomes).collect()),
        Json::Objeto(v) => Json::Objeto(
            v.into_iter()
                .map(|(k, x)| (nome_da_uri(&k).unwrap_or(k), com_nomes(x)))
                .collect(),
        ),
        x => x,
    }
}

/// O caminho inverso de [`com_nomes`]: nos pedidos que trazem itens de volta
/// (hierarquias), o campo `uri` com o nome de um arquivo do projeto volta a
/// ser o endereço.
fn com_uris(j: Json, nomes: &HashSet<&str>) -> Json {
    match j {
        Json::Lista(v) => Json::Lista(v.into_iter().map(|x| com_uris(x, nomes)).collect()),
        Json::Objeto(v) => Json::Objeto(
            v.into_iter()
                .map(|(k, x)| match x {
                    Json::Texto(t) if k == "uri" && nomes.contains(t.as_str()) => {
                        let u = uri_do_arquivo(&t);
                        (k, Json::Texto(u))
                    }
                    x => (k, com_uris(x, nomes)),
                })
                .collect(),
        ),
        x => x,
    }
}

/// Deixa na sessão exatamente estes arquivos. Devolve se algum mudou.
fn sincronizar(s: &mut Servidor, arquivos: &[(String, String)]) -> bool {
    let uris: HashSet<String> = arquivos.iter().map(|(n, _)| uri_do_arquivo(n)).collect();
    let antes = s.docs.len();
    s.docs.retain(|u, _| uris.contains(u));
    let mut mudou = s.docs.len() != antes;
    for (nome, texto) in arquivos {
        let uri = uri_do_arquivo(nome);
        let texto = texto.replace("\r\n", "\n");
        let (versao, bom) = match s.docs.get(&uri) {
            Some(d) if d.texto == texto => continue,
            Some(d) => (d.versao + 1, d.bom.clone()),
            None => (1, None),
        };
        let linhas = Linhas::new(&texto);
        let idioma = idioma_de(&uri, "");
        s.docs.insert(
            uri.clone(),
            Documento {
                uri,
                texto,
                versao,
                linhas,
                idioma,
                estado: None,
                bom,
            },
        );
        mudou = true;
    }
    mudou
}

/// Responde a um pedido do protocolo sobre o arquivo `ativo` do projeto.
///
/// `params` é o do protocolo sem o `textDocument` (a sessão põe o do arquivo
/// ativo). A resposta é `{"resultado": ...}` ou `{"erro": mensagem}`; os
/// endereços nela viram os nomes dos arquivos do projeto.
pub fn consultar(arquivos: &[(String, String)], ativo: &str, metodo: &str, params: Json) -> Json {
    let uri = uri_do_arquivo(ativo);
    let nomes: HashSet<&str> = arquivos.iter().map(|(n, _)| n.as_str()).collect();
    let mut params = if matches!(params, Json::Objeto(_)) {
        com_uris(params, &nomes)
    } else {
        Json::objeto()
    };
    params.inserir("textDocument", Json::objeto().com("uri", uri.as_str()));
    let r = SESSAO.with(|c| {
        let mut c = c.borrow_mut();
        let s = c.get_or_insert_with(nova);
        let r = catch_unwind(AssertUnwindSafe(|| {
            let mudou = sincronizar(s, arquivos);
            let Some(doc) = s.docs.get(&uri) else {
                return Err(format!("o projeto não tem o arquivo `{ativo}`"));
            };
            if mudou || doc.estado.is_none() {
                s.analisar_e_publicar(&uri);
            }
            s.pedido(metodo, &params).map_err(|(_, m)| m)
        }));
        if r.is_err() {
            // um defeito interno pode ter deixado a sessão pela metade
            *c = None;
        }
        r
    });
    match r {
        Ok(Ok(j)) => Json::objeto().com("resultado", com_nomes(j)),
        Ok(Err(m)) => Json::objeto().com("erro", m),
        Err(_) => Json::objeto().com(
            "erro",
            format!("erro interno do servidor de linguagem ao tratar `{metodo}`"),
        ),
    }
}

/// Esquece os documentos guardados (os testes começam do zero).
pub fn reiniciar() {
    SESSAO.with(|c| *c.borrow_mut() = None);
}

#[cfg(test)]
mod testes {
    use super::*;

    fn projeto(pares: &[(&str, &str)]) -> Vec<(String, String)> {
        pares
            .iter()
            .map(|(n, t)| (n.to_string(), t.to_string()))
            .collect()
    }

    /// Linha e coluna (de 0, em UTF-16) do fim da primeira ocorrência de `marca`.
    fn depois_de(texto: &str, marca: &str) -> Json {
        let i = texto.find(marca).expect("marca no texto") + marca.len();
        let antes = &texto[..i];
        let linha = antes.matches('\n').count();
        let col = antes[antes.rfind('\n').map_or(0, |j| j + 1)..]
            .encode_utf16()
            .count();
        Json::objeto().com(
            "position",
            Json::objeto().com("line", linha).com("character", col),
        )
    }

    fn rotulos(r: &Json) -> Vec<String> {
        r.obter("resultado")
            .and_then(|r| r.obter("items"))
            .and_then(Json::lista)
            .unwrap_or(&[])
            .iter()
            .filter_map(|i| i.obter("label").and_then(Json::texto).map(String::from))
            .collect()
    }

    const CONTA: &str = "classe Conta {\n    saldo: real = 0.0;\n    depositar(valor: real) {\n        isto.saldo = isto.saldo + valor;\n    }\n    extrato(): texto {\n        retorna \"saldo\";\n    }\n}\n";

    #[test]
    fn completa_os_membros_de_uma_classe_do_programa_depois_do_ponto() {
        reiniciar();
        let texto = format!("{CONTA}var c = novo Conta();\nc.\n");
        let arqs = projeto(&[("p.gandr", &texto)]);
        let r = consultar(
            &arqs,
            "p.gandr",
            "textDocument/completion",
            depois_de(&texto, "\nc."),
        );
        let v = rotulos(&r);
        for m in ["saldo", "depositar", "extrato"] {
            assert!(v.contains(&m.to_string()), "{m} em {v:?}");
        }
        assert!(!v.contains(&"enquanto".to_string()), "{v:?}");
    }

    #[test]
    fn completa_os_metodos_do_texto_e_da_lista_pelo_tipo() {
        reiniciar();
        let texto = "var nome = \"ana\"\nnome.\nvar xs = [1, 2]\nxs.\n";
        let arqs = projeto(&[("p.gandr", texto)]);
        let r = consultar(
            &arqs,
            "p.gandr",
            "textDocument/completion",
            depois_de(texto, "nome."),
        );
        let v = rotulos(&r);
        assert!(v.contains(&"maiusculo".to_string()), "{v:?}");
        let r = consultar(
            &arqs,
            "p.gandr",
            "textDocument/completion",
            depois_de(texto, "xs."),
        );
        let v = rotulos(&r);
        assert!(v.contains(&"adicionar".to_string()), "{v:?}");
    }

    #[test]
    fn completa_o_que_um_modulo_do_projeto_exporta() {
        reiniciar();
        let util = "exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n";
        let p = "importar tudo como u de \"util\";\nu.\n";
        let arqs = projeto(&[("p.gandr", p), ("util.gandr", util)]);
        let r = consultar(
            &arqs,
            "p.gandr",
            "textDocument/completion",
            depois_de(p, "u."),
        );
        assert!(rotulos(&r).contains(&"dobro".to_string()), "{r:?}");
    }

    #[test]
    fn mostra_a_assinatura_o_hover_e_a_definicao_em_outro_arquivo() {
        reiniciar();
        let util = "exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n";
        let p = "importar { dobro } de \"util\";\nescreva(dobro(3));\n";
        let arqs = projeto(&[("p.gandr", p), ("util.gandr", util)]);
        let r = consultar(
            &arqs,
            "p.gandr",
            "textDocument/signatureHelp",
            depois_de(p, "dobro("),
        );
        let rotulo = r
            .obter("resultado")
            .and_then(|r| r.obter("signatures"))
            .and_then(Json::lista)
            .and_then(|s| s.first())
            .and_then(|s| s.obter("label"))
            .and_then(Json::texto)
            .unwrap_or_default()
            .to_string();
        assert!(rotulo.contains("x: inteiro"), "{r:?}");
        let r = consultar(
            &arqs,
            "p.gandr",
            "textDocument/hover",
            depois_de(p, "escreva(dob"),
        );
        assert!(r.escrever().contains("dobro"), "{r:?}");
        let r = consultar(
            &arqs,
            "p.gandr",
            "textDocument/definition",
            depois_de(p, "escreva(dob"),
        );
        let texto = r.escrever();
        assert!(texto.contains("\"util.gandr\""), "{texto}");
        assert!(!texto.contains("file://"), "{texto}");
    }

    #[test]
    fn renomeia_nos_dois_arquivos_com_os_nomes_do_projeto() {
        reiniciar();
        let util = "exportar função dobro(x: inteiro): inteiro {\n    retorna x * 2;\n}\n";
        let p = "importar { dobro } de \"util\";\nescreva(dobro(3));\n";
        let arqs = projeto(&[("p.gandr", p), ("util.gandr", util)]);
        let mut q = depois_de(p, "escreva(dob");
        q.inserir("newName", "triplo");
        let r = consultar(&arqs, "p.gandr", "textDocument/rename", q);
        let mudancas = r
            .obter("resultado")
            .and_then(|r| r.obter("changes"))
            .expect("changes");
        assert!(mudancas.obter("p.gandr").is_some(), "{r:?}");
        assert!(mudancas.obter("util.gandr").is_some(), "{r:?}");
    }

    #[test]
    fn so_analisa_de_novo_quando_o_projeto_muda_e_segue_depois_de_um_arquivo_sair() {
        reiniciar();
        let a = "var nome = \"ana\"\nnome.\n";
        let arqs = projeto(&[("p.gandr", a), ("b.gandr", "var z = 1;\n")]);
        consultar(
            &arqs,
            "p.gandr",
            "textDocument/completion",
            depois_de(a, "nome."),
        );
        let versao = SESSAO.with(|c| c.borrow().as_ref().map(|s| s.docs.len()));
        assert_eq!(versao, Some(2));
        let arqs = projeto(&[("p.gandr", a)]);
        let r = consultar(
            &arqs,
            "p.gandr",
            "textDocument/completion",
            depois_de(a, "nome."),
        );
        assert!(!rotulos(&r).is_empty());
        let n = SESSAO.with(|c| c.borrow().as_ref().map(|s| s.docs.len()));
        assert_eq!(n, Some(1));
        let r = consultar(&arqs, "falta.gandr", "textDocument/hover", Json::objeto());
        assert!(r.obter("erro").is_some(), "{r:?}");
    }

    #[test]
    fn hierarquia_de_tipos_vai_e_volta_com_os_nomes_dos_arquivos() {
        reiniciar();
        let formas = "exportar interface Forma {\n    area(): real;\n}\n";
        let quadrado = "importar { Forma } de \"formas\";\nexportar classe Quadrado implementa Forma {\n    area(): real {\n        retorna 1.0;\n    }\n}\n";
        let arqs = projeto(&[("formas.gandr", formas), ("quadrado.gandr", quadrado)]);
        let r = consultar(
            &arqs,
            "formas.gandr",
            "textDocument/prepareTypeHierarchy",
            depois_de(formas, "interface For"),
        );
        let item = r
            .obter("resultado")
            .and_then(Json::lista)
            .and_then(|v| v.first())
            .cloned()
            .expect("item");
        assert_eq!(
            item.obter("uri").and_then(Json::texto),
            Some("formas.gandr")
        );
        let q = Json::objeto().com("item", item);
        let r = consultar(&arqs, "formas.gandr", "typeHierarchy/subtypes", q);
        let texto = r.escrever();
        assert!(texto.contains("\"Quadrado\""), "{texto}");
        assert!(texto.contains("\"quadrado.gandr\""), "{texto}");
        assert!(!texto.contains("file://"), "{texto}");
    }
}
