//! Servidor de linguagem do Gandr (`gandr lsp`), escrito do zero.
//!
//! Fala o protocolo LSP pela entrada e saída padrão, com mensagens JSON-RPC
//! enquadradas por cabeçalhos `Content-Length`. O servidor é síncrono: lê uma
//! mensagem, responde e passa à próxima. A cada mudança num documento ele
//! analisa o arquivo de novo (com os módulos que ele importa) e publica os
//! diagnósticos; as outras consultas usam a última análise.
//!
//! Recursos: diagnósticos (erros, avisos e dicas com código e link para a
//! explicação), hover, ir para a definição, referências, renomear,
//! autocompletar, ajuda de assinatura, símbolos do documento, formatação,
//! dobras, seleção por intervalo e tokens semânticos. Arquivos de dialeto (`.alg`, `.por`,
//! `.delegua`) recebem os diagnósticos da tradução.

pub mod acoes;
mod completar;
mod estrutura;
pub mod indice;
pub mod projeto;
mod recursos;
mod refatorar;
pub mod sessao;
pub mod texto;
pub mod transporte;

use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gandr_dialetos::{dialeto_da_extensao, Dialeto};
use gandr_sintaxe::ast::Nivel;

use crate::json::Json;
use indice::Indice;
use projeto::Analisado;
use texto::{caminho_da_uri, Linhas};
use transporte::{escrever_mensagem, ler_mensagem, Lida};

/// Endereço da explicação longa de um código (`{codigo}` vira `e2001`).
/// Pode ter `{codigo}` (minúsculo) ou `{CODIGO}`, trocados pelo código do diagnóstico.
pub const LINK_EXPLICACAO: &str =
    "https://github.com/gabrielandre-math/gandr/blob/main/docs/especificacao.md#10-erros-e-exceções";

/// Opções vindas do editor (`initializationOptions` ou a seção `gandr` da configuração).
#[derive(Debug, Clone)]
pub struct Opcoes {
    pub nivel: Option<Nivel>,
    pub dicas: bool,
    pub link: String,
    pub snippets: bool,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes {
            nivel: None,
            dicas: true,
            link: LINK_EXPLICACAO.to_string(),
            snippets: false,
        }
    }
}

impl Opcoes {
    /// Lê `{ "nivel": ..., "dicas": { "ativas": ... }, "linkExplicacao": ... }`.
    fn ler(&mut self, j: &Json) {
        if let Some(n) = j.obter("nivel").or_else(|| j.obter("nível")) {
            self.nivel = n.texto().and_then(Nivel::de_nome);
        }
        let dicas = j
            .obter("dicas")
            .and_then(|d| d.obter("ativas"))
            .or_else(|| j.obter("dicas.ativas"));
        if let Some(b) = dicas.and_then(Json::logico) {
            self.dicas = b;
        }
        if let Some(l) = j.obter("linkExplicacao").and_then(Json::texto) {
            self.link = l.to_string();
        }
    }
}

/// Uma análise pronta de um documento.
pub struct Estado {
    pub an: Analisado,
    pub indice: Indice,
}

/// Linguagem de um documento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idioma {
    Gandr,
    Dialeto(Dialeto),
}

pub struct Documento {
    pub uri: String,
    pub texto: String,
    pub versao: i64,
    pub linhas: Linhas,
    pub idioma: Idioma,
    pub estado: Option<Rc<Estado>>,
}

impl Documento {
    /// Caminho do arquivo (documentos sem título ficam na pasta atual).
    pub fn caminho(&self) -> PathBuf {
        caminho_da_uri(&self.uri).unwrap_or_else(|| {
            std::env::current_dir()
                .unwrap_or_default()
                .join("sem-titulo.gandr")
        })
    }

    pub fn nome(&self) -> String {
        self.caminho()
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "sem-titulo.gandr".into())
    }
}

/// Erros do JSON-RPC.
const ERRO_LEITURA: i64 = -32700;
const PEDIDO_INVALIDO: i64 = -32600;
const METODO_DESCONHECIDO: i64 = -32601;
const PARAMETROS_INVALIDOS: i64 = -32602;
const ERRO_INTERNO: i64 = -32603;
const NAO_INICIADO: i64 = -32002;

/// Uma resposta: resultado ou erro (código e mensagem).
pub type Resposta = Result<Json, (i64, String)>;

pub struct Servidor<'s> {
    saida: &'s mut dyn Write,
    pub docs: HashMap<String, Documento>,
    pub opcoes: Opcoes,
    iniciado: bool,
    desligando: bool,
    /// Pastas de trabalho que o editor abriu.
    pub raizes: Vec<PathBuf>,
}

/// Roda o servidor até a mensagem `exit` ou o fim da entrada. Devolve o código
/// de saída do processo (0 se o editor pediu `shutdown` antes de `exit`).
pub fn servir(entrada: &mut dyn BufRead, saida: &mut dyn Write) -> i32 {
    let mut s = Servidor {
        saida,
        docs: HashMap::new(),
        opcoes: Opcoes::default(),
        iniciado: false,
        desligando: false,
        raizes: Vec::new(),
    };
    loop {
        match ler_mensagem(entrada) {
            Lida::Fim => return if s.desligando { 0 } else { 1 },
            Lida::Invalida(e) => {
                s.erro(Json::Nulo, ERRO_LEITURA, &format!("mensagem inválida: {e}"))
            }
            Lida::Mensagem(m) => {
                if let Some(codigo) = s.tratar(&m) {
                    return codigo;
                }
            }
        }
    }
}

impl Servidor<'_> {
    fn enviar(&mut self, j: Json) {
        escrever_mensagem(self.saida, &j);
    }

    fn responder(&mut self, id: Json, r: Json) {
        self.enviar(
            Json::objeto()
                .com("jsonrpc", "2.0")
                .com("id", id)
                .com("result", r),
        );
    }

    fn erro(&mut self, id: Json, codigo: i64, mensagem: &str) {
        self.enviar(Json::objeto().com("jsonrpc", "2.0").com("id", id).com(
            "error",
            Json::objeto().com("code", codigo).com("message", mensagem),
        ));
    }

    fn notificar(&mut self, metodo: &str, params: Json) {
        self.enviar(
            Json::objeto()
                .com("jsonrpc", "2.0")
                .com("method", metodo)
                .com("params", params),
        );
    }

    /// Trata uma mensagem; devolve `Some(código)` quando é hora de sair.
    fn tratar(&mut self, m: &Json) -> Option<i32> {
        let id = m.obter("id").cloned();
        let Some(metodo) = m.obter("method").and_then(Json::texto) else {
            if let Some(id) = id {
                // resposta do editor a um pedido nosso (não fazemos pedidos) ou lixo
                if m.obter("result").is_none() && m.obter("error").is_none() {
                    self.erro(id, PEDIDO_INVALIDO, "mensagem sem `method`");
                }
            }
            return None;
        };
        let metodo = metodo.to_string();
        let params = m.obter("params").cloned().unwrap_or(Json::Nulo);
        if metodo == "exit" {
            return Some(if self.desligando { 0 } else { 1 });
        }
        if !self.iniciado && metodo != "initialize" {
            if let Some(id) = id {
                self.erro(
                    id,
                    NAO_INICIADO,
                    "o servidor ainda não recebeu `initialize`",
                );
            }
            return None;
        }
        if self.desligando {
            if let Some(id) = id {
                self.erro(id, PEDIDO_INVALIDO, "o servidor está desligando");
            }
            return None;
        }
        match id {
            Some(id) => {
                let r = catch_unwind(AssertUnwindSafe(|| self.pedido(&metodo, &params)));
                match r {
                    Ok(Ok(j)) => self.responder(id, j),
                    Ok(Err((c, msg))) => self.erro(id, c, &msg),
                    Err(_) => self.erro(
                        id,
                        ERRO_INTERNO,
                        &format!("erro interno do servidor ao tratar `{metodo}`"),
                    ),
                }
            }
            None => {
                let _ = catch_unwind(AssertUnwindSafe(|| self.notificacao(&metodo, &params)));
            }
        }
        None
    }

    fn pedido(&mut self, metodo: &str, p: &Json) -> Resposta {
        match metodo {
            "initialize" => Ok(self.inicializar(p)),
            "shutdown" => {
                self.desligando = true;
                Ok(Json::Nulo)
            }
            "textDocument/hover" => self.com_doc(p, recursos::hover),
            "textDocument/definition" => self.com_doc(p, recursos::definicao),
            "textDocument/references" => self.com_doc(p, recursos::referencias),
            "textDocument/prepareRename" => self.com_doc(p, recursos::preparar_renomear),
            "textDocument/rename" => self.com_doc(p, recursos::renomear),
            "textDocument/completion" => {
                let opcoes = self.opcoes.clone();
                let Some(uri) = uri_de(p) else {
                    return Err((PARAMETROS_INVALIDOS, "falta textDocument.uri".into()));
                };
                let Some(doc) = self.docs.get(&uri) else {
                    return Ok(Json::Nulo);
                };
                Ok(recursos::completar(self, doc, p, &opcoes))
            }
            "textDocument/signatureHelp" => self.com_doc(p, recursos::assinatura),
            "textDocument/documentSymbol" => self.com_doc(p, recursos::simbolos),
            "textDocument/formatting" => self.com_doc(p, recursos::formatar),
            "textDocument/foldingRange" => self.com_doc(p, estrutura::dobras),
            "textDocument/selectionRange" => self.com_doc(p, estrutura::selecao),
            "textDocument/semanticTokens/full" => self.com_doc(p, recursos::tokens_semanticos),
            "textDocument/codeAction" => self.com_doc(p, acoes::acoes),
            "gandr/assinatura" => self.com_doc(p, refatorar::assinatura_atual),
            "gandr/mudarAssinatura" => self.com_doc(p, refatorar::mudar_assinatura),
            "textDocument/inlayHint" => self.com_doc(p, acoes::dicas_no_texto),
            "textDocument/codeLens" => self.com_doc(p, acoes::lentes),
            "workspace/symbol" => acoes::simbolos_da_pasta(self, p),
            "workspace/willRenameFiles" => acoes::renomear_arquivos(self, p),
            _ => Err((
                METODO_DESCONHECIDO,
                format!("o servidor do Gandr não conhece o método `{metodo}`"),
            )),
        }
    }

    fn com_doc(&self, p: &Json, f: fn(&Servidor, &Documento, &Json) -> Resposta) -> Resposta {
        let Some(uri) = uri_de(p) else {
            return Err((PARAMETROS_INVALIDOS, "falta textDocument.uri".into()));
        };
        match self.docs.get(&uri) {
            Some(d) => f(self, d, p),
            None => Ok(Json::Nulo),
        }
    }

    fn inicializar(&mut self, p: &Json) -> Json {
        self.iniciado = true;
        if let Some(o) = p.obter("initializationOptions") {
            self.opcoes.ler(o);
        }
        self.opcoes.snippets = p
            .obter("capabilities")
            .and_then(|c| c.obter("textDocument"))
            .and_then(|c| c.obter("completion"))
            .and_then(|c| c.obter("completionItem"))
            .and_then(|c| c.obter("snippetSupport"))
            .and_then(Json::logico)
            .unwrap_or(false);
        self.raizes = raizes_de(p);
        let lista = |v: &[&str]| Json::Lista(v.iter().map(|s| Json::from(*s)).collect());
        let capacidades = Json::objeto()
            .com(
                "textDocumentSync",
                Json::objeto()
                    .com("openClose", true)
                    .com("change", 1)
                    .com("save", Json::objeto().com("includeText", false)),
            )
            .com("hoverProvider", true)
            .com("definitionProvider", true)
            .com("referencesProvider", true)
            .com(
                "renameProvider",
                Json::objeto().com("prepareProvider", true),
            )
            .com(
                "completionProvider",
                Json::objeto()
                    .com("triggerCharacters", lista(&[".", " ", "\""]))
                    .com("resolveProvider", false),
            )
            .com(
                "signatureHelpProvider",
                Json::objeto()
                    .com("triggerCharacters", lista(&["(", ","]))
                    .com("retriggerCharacters", lista(&[","])),
            )
            .com("documentSymbolProvider", true)
            .com("documentFormattingProvider", true)
            .com("foldingRangeProvider", true)
            .com("selectionRangeProvider", true)
            .com(
                "semanticTokensProvider",
                Json::objeto()
                    .com(
                        "legend",
                        Json::objeto()
                            .com("tokenTypes", lista(recursos::TIPOS_DE_TOKEN))
                            .com("tokenModifiers", lista(recursos::MODIFICADORES_DE_TOKEN)),
                    )
                    .com("full", true),
            )
            .com(
                "codeActionProvider",
                Json::objeto().com(
                    "codeActionKinds",
                    lista(&[
                        "quickfix",
                        "refactor",
                        "refactor.extract",
                        "refactor.inline",
                        "refactor.rewrite",
                        "refactor.surround",
                        "source.generate",
                    ]),
                ),
            )
            .com("inlayHintProvider", true)
            .com(
                "codeLensProvider",
                Json::objeto().com("resolveProvider", false),
            )
            .com("workspaceSymbolProvider", true)
            .com(
                "workspace",
                Json::objeto().com(
                    "fileOperations",
                    Json::objeto().com(
                        "willRename",
                        Json::objeto().com(
                            "filters",
                            Json::Lista(vec![
                                Json::objeto()
                                    .com("pattern", Json::objeto().com("glob", "**/*.gandr")),
                                Json::objeto().com(
                                    "pattern",
                                    Json::objeto().com("glob", "**").com("matches", "folder"),
                                ),
                            ]),
                        ),
                    ),
                ),
            );
        Json::objeto().com("capabilities", capacidades).com(
            "serverInfo",
            Json::objeto()
                .com("name", "gandr")
                .com("version", env!("CARGO_PKG_VERSION")),
        )
    }

    fn notificacao(&mut self, metodo: &str, p: &Json) {
        match metodo {
            "textDocument/didOpen" => {
                let Some(td) = p.obter("textDocument") else {
                    return;
                };
                let Some(uri) = td.obter("uri").and_then(Json::texto) else {
                    return;
                };
                let texto = td
                    .obter("text")
                    .and_then(Json::texto)
                    .unwrap_or("")
                    .to_string();
                let versao = td.obter("version").and_then(Json::inteiro).unwrap_or(0);
                let lingua = td.obter("languageId").and_then(Json::texto).unwrap_or("");
                let idioma = idioma_de(uri, lingua);
                self.abrir(uri.to_string(), texto, versao, idioma);
            }
            "textDocument/didChange" => {
                let Some(uri) = uri_de(p) else { return };
                let versao = p
                    .obter("textDocument")
                    .and_then(|t| t.obter("version"))
                    .and_then(Json::inteiro);
                let Some(doc) = self.docs.get_mut(&uri) else {
                    return;
                };
                for mudanca in p
                    .obter("contentChanges")
                    .and_then(Json::lista)
                    .unwrap_or(&[])
                {
                    let Some(novo) = mudanca.obter("text").and_then(Json::texto) else {
                        continue;
                    };
                    match mudanca.obter("range") {
                        Some(r) if !r.eh_nulo() => {
                            let a = texto::byte_de(&doc.texto, &doc.linhas, r.obter("start"));
                            let b = texto::byte_de(&doc.texto, &doc.linhas, r.obter("end"));
                            let (a, b) = (a.min(b), a.max(b));
                            doc.texto.replace_range(a..b, novo);
                        }
                        _ => doc.texto = novo.to_string(),
                    }
                    doc.linhas = Linhas::new(&doc.texto);
                }
                if let Some(v) = versao {
                    doc.versao = v;
                }
                self.analisar_e_publicar(&uri);
            }
            "textDocument/didClose" => {
                let Some(uri) = uri_de(p) else { return };
                self.docs.remove(&uri);
                self.publicar(&uri, Vec::new(), None);
            }
            "textDocument/didSave" => {
                // outros documentos abertos podem importar este
                let uris: Vec<String> = self.docs.keys().cloned().collect();
                for u in uris {
                    self.analisar_e_publicar(&u);
                }
            }
            "workspace/didChangeConfiguration" => {
                if let Some(g) = p.obter("settings").and_then(|s| s.obter("gandr")) {
                    self.opcoes.ler(g);
                    let uris: Vec<String> = self.docs.keys().cloned().collect();
                    for u in uris {
                        self.analisar_e_publicar(&u);
                    }
                }
            }
            _ => {}
        }
    }

    /// Abre (ou substitui) um documento e publica os diagnósticos dele.
    pub fn abrir(&mut self, uri: String, texto: String, versao: i64, idioma: Idioma) {
        let texto = texto.replace("\r\n", "\n");
        let linhas = Linhas::new(&texto);
        self.docs.insert(
            uri.clone(),
            Documento {
                uri: uri.clone(),
                texto,
                versao,
                linhas,
                idioma,
                estado: None,
            },
        );
        self.analisar_e_publicar(&uri);
    }

    /// Textos dos documentos abertos, pelo caminho (para os imports).
    fn abertos(&self) -> HashMap<PathBuf, String> {
        self.docs
            .values()
            .filter(|d| d.idioma == Idioma::Gandr)
            .filter_map(|d| {
                let p = caminho_da_uri(&d.uri)?;
                Some((crate::normalizar(&p), d.texto.clone()))
            })
            .collect()
    }

    /// Analisa um texto como se fosse o documento (com os imports).
    pub fn analisar_texto(&self, doc: &Documento, texto: &str) -> Estado {
        let abertos = self.abertos();
        let ler = |p: &Path| -> Option<String> {
            abertos
                .get(&crate::normalizar(p))
                .cloned()
                .or_else(|| crate::ler_do_disco(p))
        };
        let an = projeto::analisar(&doc.caminho(), &doc.nome(), texto, &ler, self.opcoes.nivel);
        let indice = indice::indexar(&an);
        Estado { an, indice }
    }

    fn analisar_e_publicar(&mut self, uri: &str) {
        let Some(doc) = self.docs.get(uri) else {
            return;
        };
        let versao = doc.versao;
        let diags = match doc.idioma {
            Idioma::Gandr => {
                let estado = Rc::new(self.analisar_texto(doc, &doc.texto.clone()));
                let d = recursos::diagnosticos(doc, &estado, &self.opcoes);
                if let Some(doc) = self.docs.get_mut(uri) {
                    doc.estado = Some(estado);
                }
                d
            }
            Idioma::Dialeto(dialeto) => recursos::diagnosticos_dialeto(doc, dialeto, &self.opcoes),
        };
        self.publicar(uri, diags, Some(versao));
    }

    fn publicar(&mut self, uri: &str, diags: Vec<Json>, versao: Option<i64>) {
        let mut p = Json::objeto().com("uri", uri);
        if let Some(v) = versao {
            p = p.com("version", v);
        }
        self.notificar(
            "textDocument/publishDiagnostics",
            p.com("diagnostics", Json::Lista(diags)),
        );
    }
}

/// As pastas de trabalho do `initialize` (`workspaceFolders`, `rootUri` ou `rootPath`).
fn raizes_de(p: &Json) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = p
        .obter("workspaceFolders")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .filter_map(|f| {
            f.obter("uri")
                .and_then(Json::texto)
                .and_then(caminho_da_uri)
        })
        .collect();
    if v.is_empty() {
        if let Some(r) = p
            .obter("rootUri")
            .and_then(Json::texto)
            .and_then(caminho_da_uri)
        {
            v.push(r);
        } else if let Some(r) = p.obter("rootPath").and_then(Json::texto) {
            v.push(PathBuf::from(r));
        }
    }
    v
}

fn uri_de(p: &Json) -> Option<String> {
    p.obter("textDocument")?
        .obter("uri")?
        .texto()
        .map(str::to_string)
}

fn idioma_de(uri: &str, lingua: &str) -> Idioma {
    if lingua != "gandr" {
        if let Some(d) = Dialeto::pelo_nome(lingua) {
            return Idioma::Dialeto(d);
        }
    }
    match dialeto_da_extensao(&texto::decodificar(uri)) {
        Some(d) => Idioma::Dialeto(d),
        None => Idioma::Gandr,
    }
}
