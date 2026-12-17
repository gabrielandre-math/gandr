//! O servidor das turmas do Gandr (e, até sair, da ferramenta LTI 1.3).
//!
//! Rotas:
//!
//! - `GET /`: leva às turmas (`/editor/turmas.html`);
//! - `/conta/api/...`: contas, sessões, convites e senhas (veja `conta.rs`);
//! - `GET /lti`: página com os endereços para cadastrar a ferramenta LTI;
//! - `GET /.well-known/jwks.json`: a chave pública da ferramenta;
//! - `GET|POST /lti/login`: início do login OIDC (a plataforma chama);
//! - `POST /lti/lancar`: o lançamento (id_token assinado pela plataforma);
//! - `GET /lti/exercicio?sessao=...`: o exercício do lançamento, em JSON;
//! - `POST /lti/entregar?sessao=...`: corrige a resposta e envia a nota;
//! - `POST /lti/escolher`: resposta do Deep Linking (o professor escolheu);
//! - `GET /lti/canvas.json`: configuração pronta para o Canvas;
//! - `POST /lti/evento?sessao=...`: execução, erro ou colagem no editor;
//! - `GET /lti/dicas?sessao=...`: dicas novas do professor para o aluno;
//! - `GET /lti/prova?sessao=...` e `POST /lti/prova/terminar`: a prova;
//! - `/painel/api/...`: o painel do professor (veja `painel.rs`);
//! - `GET /editor/...`: o editor web (arquivos de `web/dist`).
//!
//! Quem lança com papel de professor (Instructor, Administrator,
//! ContentDeveloper ou TeachingAssistant) cai no painel; o aluno, no editor.
//! Os dados do painel ficam num SQLite na pasta `dados` do servidor.

mod conta;
mod painel;

use crate::banco::{Banco, NovaEntrega, Prova};
use crate::config::{Config, Plataforma};
use crate::http::{self, escapar, Pedido, Resposta};
use crate::json::Json;
use crate::rsa::{ChavePrivada, ChavePublica};
use crate::{aleatorio, jwt, tempo};
use std::collections::HashMap;
use std::net::TcpListener;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Tolerância de relógio entre a plataforma e a ferramenta, em segundos.
pub const TOLERANCIA: i64 = 300;
const VALIDADE_LOGIN: i64 = 600;
const VALIDADE_SESSAO: i64 = 8 * 3600;
const VALIDADE_ESCOLHA: i64 = 2 * 3600;

const CLAIM: &str = "https://purl.imsglobal.org/spec/lti/claim/";
const CLAIM_AGS: &str = "https://purl.imsglobal.org/spec/lti-ags/claim/endpoint";
const CLAIM_DL: &str = "https://purl.imsglobal.org/spec/lti-dl/claim/";
pub const ESCOPO_NOTA: &str = "https://purl.imsglobal.org/spec/lti-ags/scope/score";

/// Um exercício oferecido pela ferramenta.
#[derive(Debug, Clone, PartialEq)]
pub struct InfoExercicio {
    pub id: String,
    pub titulo: String,
}

/// O resultado da correção de uma entrega.
#[derive(Debug, Clone, PartialEq)]
pub struct Nota {
    pub nota: f64,
    pub maximo: f64,
    /// Uma linha para o aluno e para o comentário no livro de notas.
    pub resumo: String,
}

/// Quem sabe ler e corrigir os exercícios (a linha de comando usa o
/// corretor do Gandr; os testes usam um corretor de mentira).
pub trait Exercicios: Send + Sync {
    fn listar(&self) -> Vec<InfoExercicio>;
    /// O exercício no formato `gandr-exercicio-1` que o editor web lê.
    fn json_publico(&self, id: &str) -> Option<String>;
    fn corrigir(&self, id: &str, codigo: &str, aluno: &str) -> Result<Nota, String>;
    /// A correção com os detalhes para o painel: cada caso (nome, oculto,
    /// passou, entrada, esperado, obtido, motivo) e os diagnósticos.
    fn corrigir_detalhado(
        &self,
        id: &str,
        codigo: &str,
        aluno: &str,
    ) -> Result<(Nota, Json), String> {
        self.corrigir(id, codigo, aluno).map(|n| (n, Json::Nulo))
    }
    /// O exercício inteiro para o professor editar (com os testes ocultos e o
    /// gabarito), no formato do rascunho do painel.
    fn fonte(&self, _id: &str) -> Option<Json> {
        None
    }
    /// Confere um rascunho do painel: lê o exercício e roda o gabarito nos
    /// testes. Responde `{ok, erro?, casos, nota, maximo}`.
    fn validar(&self, _rascunho: &Json) -> Json {
        Json::objeto()
            .com("ok", false)
            .com("erro", "este servidor não cria exercícios")
    }
    /// Grava o rascunho (já validado) na pasta `pasta` do banco de exercícios
    /// e devolve o id. Com `id`, substitui um exercício do banco.
    fn salvar(&self, _pasta: &str, _rascunho: &Json, _id: Option<&str>) -> Result<String, String> {
        Err("este servidor não cria exercícios".into())
    }
    /// Agrupa respostas parecidas: cada resposta é (usuário, nome, código).
    fn similaridade(&self, _id: &str, _respostas: &[(String, String, String)]) -> Json {
        Json::Lista(Vec::new())
    }
    /// A IA do servidor para criar exercícios (`{provedor, modelo, destino}`),
    /// quando o lti.toml tem `[ia]`.
    fn ia(&self) -> Option<Json> {
        None
    }
    /// Pede um rascunho à IA do servidor.
    fn ia_gerar(&self, _pedido: &Json) -> Result<Json, String> {
        Err("a IA não está ligada neste servidor (veja [ia] no lti.toml)".into())
    }
}

/// Quem lançou: professor (painel) ou aluno (editor).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Papel {
    Aluno,
    Professor,
}

impl Papel {
    fn nome(self) -> &'static str {
        match self {
            Papel::Aluno => "aluno",
            Papel::Professor => "professor",
        }
    }
}

/// O que uma atividade abre: um exercício ou uma prova da turma.
enum Alvo {
    Exercicio(String),
    Prova(i64),
}

#[derive(Debug, Clone)]
struct Login {
    nonce: String,
    emissor: String,
    cliente: String,
    expira: i64,
}

#[derive(Debug, Clone)]
enum Tipo {
    Recurso,
    EscolhaDeExercicio {
        retorno: String,
        dados: Option<Json>,
    },
}

#[derive(Debug, Clone)]
struct Sessao {
    tipo: Tipo,
    plataforma: usize,
    implantacao: String,
    exercicio: Option<String>,
    usuario: String,
    nome: String,
    linha_de_nota: Option<String>,
    escopos: Vec<String>,
    expira: i64,
    /// A turma (emissor e id do contexto), quando a plataforma mandou.
    turma: Option<String>,
    papel: Papel,
    /// A prova aberta por esta atividade (`exercicio = "prova:N"`).
    prova: Option<i64>,
}

#[derive(Default)]
struct Estado {
    logins: HashMap<String, Login>,
    nonces_usados: HashMap<String, i64>,
    sessoes: HashMap<String, Sessao>,
    /// Chaves públicas de cada plataforma (índice em `Config::plataformas`).
    chaves: HashMap<usize, Vec<ChavePublica>>,
    /// Token OAuth2 de cada plataforma e quando expira.
    tokens: HashMap<usize, (String, i64)>,
    /// Segundo da última nota mandada a cada coluna de cada aluno. O Moodle
    /// recusa (HTTP 409) uma nota com o mesmo segundo da anterior, então duas
    /// entregas no mesmo segundo vão com segundos seguidos.
    ultimas_notas: HashMap<(usize, String, String), i64>,
    /// Tentativas de entrar que falharam, por e-mail e por endereço de rede.
    tentativas: HashMap<String, Vec<i64>>,
}

impl Estado {
    fn limpar(&mut self, agora: i64) {
        self.logins.retain(|_, l| l.expira > agora);
        self.nonces_usados.retain(|_, e| *e > agora);
        self.sessoes.retain(|_, s| s.expira > agora);
        self.tokens.retain(|_, (_, e)| *e > agora);
        self.ultimas_notas.retain(|_, q| *q + 60 > agora);
        self.tentativas.retain(|_, v| {
            v.retain(|t| *t + conta::JANELA_DE_TENTATIVAS > agora);
            !v.is_empty()
        });
    }
}

struct Interno {
    config: Config,
    /// A chave da ferramenta LTI (só com alguma `[[plataforma]]`).
    chave: Option<ChavePrivada>,
    exercicios: Box<dyn Exercicios>,
    estado: Mutex<Estado>,
    registrar: bool,
    /// O banco do painel (`dados/painel.sqlite`); sem ele, sem painel.
    banco: Option<Banco>,
}

/// O servidor (barato de clonar: as cópias dividem o estado).
#[derive(Clone)]
pub struct Servidor {
    interno: Arc<Interno>,
}

/// Um erro mostrado como página (ou JSON) com código do catálogo.
struct Falha {
    status: u16,
    codigo: &'static str,
    mensagem: String,
}

fn recusa(mensagem: impl Into<String>) -> Falha {
    Falha {
        status: 401,
        codigo: "E2201",
        mensagem: mensagem.into(),
    }
}

fn texto_de<'a>(j: &'a Json, chave: &str) -> Option<&'a str> {
    j.obter(chave).and_then(|x| x.texto())
}

/// Professor é quem chega com papel de Instructor, Administrator,
/// ContentDeveloper ou TeachingAssistant (LIS v2, de contexto ou instituição).
fn papel_de(d: &Json) -> Papel {
    let professor = claim(d, "roles")
        .and_then(|r| r.lista())
        .unwrap_or_default()
        .iter()
        .filter_map(|r| r.texto())
        .any(|r| {
            let fim = r.rsplit(['#', '/']).next().unwrap_or(r);
            matches!(
                fim,
                "Instructor" | "Administrator" | "ContentDeveloper" | "TeachingAssistant"
            )
        });
    if professor {
        Papel::Professor
    } else {
        Papel::Aluno
    }
}

fn claim<'a>(j: &'a Json, nome: &str) -> Option<&'a Json> {
    j.obter(&format!("{CLAIM}{nome}"))
}

fn dl<'a>(j: &'a Json, nome: &str) -> Option<&'a Json> {
    j.obter(&format!("{CLAIM_DL}{nome}"))
}

impl Servidor {
    pub fn novo(
        config: Config,
        chave: Option<ChavePrivada>,
        exercicios: Box<dyn Exercicios>,
    ) -> Servidor {
        let banco = Banco::abrir_dados(&config.dados);
        let banco = match banco {
            Ok(b) => Some(b),
            Err(e) => {
                eprintln!(
                    "aviso: as contas e o painel ficam desligados, sem o banco em {}: {e}",
                    config.dados.display()
                );
                None
            }
        };
        Servidor {
            interno: Arc::new(Interno {
                config,
                chave,
                exercicios,
                estado: Mutex::new(Estado::default()),
                registrar: true,
                banco,
            }),
        }
    }

    /// Não escreve uma linha por lançamento e entrega na saída de erros.
    pub fn silencioso(self) -> Servidor {
        let mut i = Arc::try_unwrap(self.interno)
            .unwrap_or_else(|_| panic!("silencioso() precisa vir antes de clonar o servidor"));
        i.registrar = false;
        Servidor {
            interno: Arc::new(i),
        }
    }

    pub fn config(&self) -> &Config {
        &self.interno.config
    }

    fn registrar(&self, linha: &str) {
        if self.interno.registrar {
            use std::io::Write;
            let _ = writeln!(
                std::io::stderr(),
                "[{}] {linha}",
                tempo::iso8601(tempo::agora())
            );
        }
    }

    fn estado(&self) -> std::sync::MutexGuard<'_, Estado> {
        self.interno
            .estado
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// Atende as conexões, uma linha de execução por conexão (não volta).
    pub fn escutar(&self, ouvinte: TcpListener) {
        for conexao in ouvinte.incoming() {
            let Ok(mut c) = conexao else { continue };
            let s = self.clone();
            std::thread::spawn(move || {
                let r = match http::ler_pedido(&mut c) {
                    Ok(mut p) => {
                        p.remoto = c.peer_addr().ok().map(|a| a.ip().to_string());
                        s.atender(&p)
                    }
                    Err(e) => Resposta::texto(400, format!("pedido inválido: {e}\n")),
                };
                let _ = http::escrever_resposta(&mut c, &r);
            });
        }
    }

    /// Responde um pedido (sem rede: os testes chamam direto).
    pub fn atender(&self, p: &Pedido) -> Resposta {
        let rota = p.caminho.as_str();
        let r = match (p.metodo.as_str(), rota) {
            ("GET", "/") => Ok(Resposta::redirecionar(303, "/editor/turmas.html")),
            ("GET", "/lti") => Ok(self.inicio()),
            (_, r) if r.starts_with("/conta/api/") => return self.conta(p),
            ("GET", "/.well-known/jwks.json") => Ok(self.jwks()),
            ("GET" | "POST", "/lti/login") => self.login(p),
            ("POST", "/lti/lancar") => self.lancar(p),
            ("GET", "/lti/exercicio") => self.exercicio(p),
            ("POST", "/lti/entregar") => {
                return self.entregar(p).unwrap_or_else(|f| {
                    Resposta::json(
                        f.status,
                        Json::objeto()
                            .com("erro", format!("erro[{}]: {}", f.codigo, f.mensagem))
                            .escrever(),
                    )
                })
            }
            ("POST", "/lti/escolher") => self.escolher(p),
            ("GET", "/lti/escolha") => return self.reabrir_escolha(p),
            ("POST", "/lti/evento") => return self.em_json(self.evento(p)),
            ("GET", "/lti/dicas") => return self.em_json(self.dicas(p)),
            ("GET", "/lti/prova") => return self.em_json(self.prova_do_aluno(p)),
            ("POST", "/lti/prova/terminar") => return self.em_json(self.terminar_prova(p)),
            (_, r) if r.starts_with("/painel/api/") => return self.painel(p),
            ("GET", "/lti/canvas.json") => Ok(self.canvas()),
            ("GET", "/editor") => Ok(Resposta::redirecionar(301, "/editor/")),
            ("GET", _) if rota.starts_with("/editor/") => Ok(self.arquivo_do_editor(rota)),
            (_, "/lti/login" | "/lti/lancar" | "/lti/entregar" | "/lti/escolher") => {
                Ok(Resposta::texto(405, "método não permitido\n"))
            }
            _ => Ok(Resposta::texto(404, "página não encontrada\n")),
        };
        r.unwrap_or_else(|f| self.pagina_de_erro(&f))
    }

    /// Um resultado em JSON, com o erro no formato `{erro}`.
    fn em_json(&self, r: Result<Json, Falha>) -> Resposta {
        match r {
            Ok(j) => Resposta::json(200, j.escrever()),
            Err(f) => Resposta::json(
                f.status,
                Json::objeto()
                    .com("erro", format!("erro[{}]: {}", f.codigo, f.mensagem))
                    .escrever(),
            ),
        }
    }

    // ----- páginas ----------------------------------------------------------------------

    fn pagina(titulo: &str, corpo: &str) -> String {
        format!(
            "<!DOCTYPE html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>{t}</title><style>\
@font-face{{font-family:Onest;src:url(/editor/fontes/Onest-wght.ttf) format('truetype');font-weight:100 900}}\
:root{{--tinta:#161614;--suave:#5e5c57;--marca:#1f9e66;--fundo:#f1eee8;--superficie:#fffefb;--borda:#dedad2}}\
@media (prefers-color-scheme:dark){{:root{{--tinta:#f4f2ee;--suave:#a8a49c;--marca:#34c27f;--fundo:#141412;--superficie:#1c1c1a;--borda:#2e2d2a}}}}\
body{{font-family:Onest,system-ui,sans-serif;max-width:46rem;margin:3rem auto;padding:0 1.25rem;line-height:1.55;color:var(--tinta);background:var(--fundo)}}\
h1{{font-size:1.6rem;letter-spacing:-.02em;margin:0 0 .5rem}}h2{{font-size:.8rem;text-transform:uppercase;letter-spacing:.06em;color:var(--suave);margin:2rem 0 .5rem}}\
code,pre{{font-family:'JetBrains Mono',ui-monospace,monospace;font-size:.85em;background:var(--superficie);border:1px solid var(--borda);border-radius:6px;padding:.05rem .3rem}}\
pre{{padding:.7rem;overflow:auto;white-space:pre-wrap}}a{{color:var(--marca)}}\
ul{{list-style:none;padding:0;margin:0;border-top:1px solid var(--borda)}}li{{border-bottom:1px solid var(--borda);padding:.55rem 0;margin:0}}\
li form{{display:flex;align-items:baseline;gap:.75rem}}li code{{margin-left:auto;color:var(--suave)}}\
button{{-webkit-appearance:none;appearance:none;font:inherit;font-weight:550;color:var(--tinta);background:none;border:0;padding:0;cursor:pointer;text-align:left}}\
button:hover{{color:var(--marca)}}a.acao{{display:inline-block;-webkit-appearance:none;appearance:none;background:var(--tinta);color:var(--fundo);text-decoration:none;font-weight:550;padding:.5rem .9rem;border-radius:7px}}\
.erro h1{{color:#c0392b}}@media (prefers-color-scheme:dark){{.erro h1{{color:#ff7a6b}}}}\
</style></head><body>\n{corpo}\n</body></html>\n",
            t = escapar(titulo)
        )
    }

    fn pagina_de_erro(&self, f: &Falha) -> Resposta {
        let titulo = gandr_diagnosticos::titulo_do_codigo(f.codigo).unwrap_or("erro");
        let explicacao = gandr_diagnosticos::explicacao_longa(f.codigo).unwrap_or("");
        self.registrar(&format!("erro[{}]: {}", f.codigo, f.mensagem));
        let corpo = format!(
            "<div class=\"erro\"><h1>erro[{c}]: {t}</h1><p>{m}</p></div>\
<details><summary>O que fazer</summary><pre>{e}</pre></details>\
<p>Para o professor: <code>gandr explicar {c}</code> mostra esta explicação no terminal.</p>",
            c = f.codigo,
            t = escapar(titulo),
            m = escapar(&f.mensagem),
            e = escapar(explicacao)
        );
        Resposta::html(f.status, Self::pagina(titulo, &corpo))
    }

    fn inicio(&self) -> Resposta {
        let c = &self.interno.config;
        let e = escapar(&c.endereco);
        let exercicios: String = self
            .interno
            .exercicios
            .listar()
            .iter()
            .map(|x| {
                format!(
                    "<li><code>{}</code>: {}</li>",
                    escapar(&x.id),
                    escapar(&x.titulo)
                )
            })
            .collect();
        let plataformas: String = c
            .plataformas
            .iter()
            .map(|p| {
                format!(
                    "<li>{} (<code>{}</code>)</li>",
                    escapar(&p.nome),
                    escapar(&p.emissor)
                )
            })
            .collect();
        let corpo = format!(
            "<h1>{nome}: ferramenta LTI 1.3</h1>\
<p>Endereços para cadastrar a ferramenta na plataforma (guia em <code>docs/lti.md</code>):</p><ul>\
<li>URL da ferramenta e de redirecionamento: <code>{e}/lti/lancar</code></li>\
<li>URL de início do login: <code>{e}/lti/login</code></li>\
<li>Chaves públicas (JWKS): <code>{e}/.well-known/jwks.json</code></li>\
<li>Deep Linking: <code>{e}/lti/lancar</code></li>\
<li>Configuração para o Canvas: <code>{e}/lti/canvas.json</code></li></ul>\
<h2>Plataformas</h2><ul>{plataformas}</ul><h2>Exercícios</h2><ul>{exercicios}</ul>",
            nome = escapar(&c.nome)
        );
        Resposta::html(200, Self::pagina(&c.nome, &corpo))
    }

    fn jwks(&self) -> Resposta {
        let Some(chave) = &self.interno.chave else {
            return Resposta::texto(404, "este servidor não tem ferramenta LTI\n");
        };
        let j = Json::objeto().com("keys", vec![chave.publica.jwk()]);
        Resposta::json(200, j.escrever())
    }

    fn canvas(&self) -> Resposta {
        let c = &self.interno.config;
        let e = &c.endereco;
        let colocacao = |nome: &str| {
            Json::objeto()
                .com("placement", nome)
                .com("message_type", "LtiDeepLinkingRequest")
                .com("target_link_uri", format!("{e}/lti/lancar"))
        };
        let j = Json::objeto()
            .com("title", c.nome.as_str())
            .com(
                "description",
                "Editor e corretor de exercícios de programação em Gandr",
            )
            .com("oidc_initiation_url", format!("{e}/lti/login"))
            .com("target_link_uri", format!("{e}/lti/lancar"))
            .com("public_jwk_url", format!("{e}/.well-known/jwks.json"))
            .com(
                "scopes",
                vec![
                    Json::from("https://purl.imsglobal.org/spec/lti-ags/scope/lineitem"),
                    Json::from(ESCOPO_NOTA),
                ],
            )
            .com(
                "extensions",
                vec![Json::objeto()
                    .com("platform", "canvas.instructure.com")
                    .com("privacy_level", "name_only")
                    .com(
                        "settings",
                        Json::objeto().com(
                            "placements",
                            vec![
                                colocacao("assignment_selection"),
                                colocacao("link_selection"),
                            ],
                        ),
                    )],
            )
            .com("custom_fields", Json::objeto());
        Resposta::json(200, j.escrever())
    }

    // ----- login OIDC -------------------------------------------------------------------

    fn login(&self, p: &Pedido) -> Result<Resposta, Falha> {
        let c = &self.interno.config;
        let emissor = p
            .parametro("iss")
            .ok_or_else(|| recusa("o pedido de login não tem o emissor (`iss`)"))?;
        let cliente = p.parametro("client_id");
        let plataforma = c.plataforma(&emissor, cliente.as_deref()).ok_or_else(|| {
            recusa(format!(
                "a plataforma {emissor:?}{} não está registrada no lti.toml",
                cliente
                    .as_ref()
                    .map(|c| format!(" com o cliente {c:?}"))
                    .unwrap_or_default()
            ))
        })?;
        let dica = p
            .parametro("login_hint")
            .ok_or_else(|| recusa("o pedido de login não tem o `login_hint`"))?;
        let alvo = p
            .parametro("target_link_uri")
            .ok_or_else(|| recusa("o pedido de login não tem o `target_link_uri`"))?;
        if !alvo.starts_with(&format!("{}/", c.endereco)) {
            return Err(recusa(format!(
                "o lançamento aponta para {alvo:?}, que não é desta ferramenta ({})",
                c.endereco
            )));
        }
        if let Some(d) = p.parametro("lti_deployment_id") {
            conferir_implantacao(plataforma, &d)?;
        }
        let state = aleatorio::identificador(32).map_err(interno)?;
        let nonce = aleatorio::identificador(32).map_err(interno)?;
        let agora = tempo::agora();
        {
            let mut e = self.estado();
            e.limpar(agora);
            e.logins.insert(
                state.clone(),
                Login {
                    nonce: nonce.clone(),
                    emissor: plataforma.emissor.clone(),
                    cliente: plataforma.cliente.clone(),
                    expira: agora + VALIDADE_LOGIN,
                },
            );
        }
        let retorno = format!("{}/lti/lancar", c.endereco);
        let mut campos = vec![
            ("scope", "openid"),
            ("response_type", "id_token"),
            ("response_mode", "form_post"),
            ("prompt", "none"),
            ("client_id", plataforma.cliente.as_str()),
            ("redirect_uri", retorno.as_str()),
            ("login_hint", dica.as_str()),
            ("state", state.as_str()),
            ("nonce", nonce.as_str()),
        ];
        let mensagem = p.parametro("lti_message_hint");
        if let Some(m) = &mensagem {
            campos.push(("lti_message_hint", m.as_str()));
        }
        let sep = if plataforma.autorizacao.contains('?') {
            '&'
        } else {
            '?'
        };
        let destino = format!(
            "{}{sep}{}",
            plataforma.autorizacao,
            http::formulario(&campos)
        );
        Ok(Resposta::redirecionar(302, &destino).com(
            "Set-Cookie",
            &format!(
                "gandr_lti_state={state}; Path=/lti; Max-Age={VALIDADE_LOGIN}; HttpOnly; Secure; SameSite=None"
            ),
        ))
    }

    // ----- lançamento -------------------------------------------------------------------

    /// As chaves públicas da plataforma; busca o JWKS de novo se faltar o
    /// `kid` pedido (a plataforma pode ter trocado de chave).
    fn chaves(&self, indice: usize, kid: Option<&str>) -> Result<Vec<ChavePublica>, Falha> {
        let tem = |v: &Vec<ChavePublica>| {
            kid.is_none_or(|k| v.iter().any(|c| c.kid.as_deref() == Some(k)))
        };
        if let Some(v) = self.estado().chaves.get(&indice) {
            if tem(v) {
                return Ok(v.clone());
            }
        }
        let p = &self.interno.config.plataformas[indice];
        let v = if let Some(url) = &p.jwks {
            buscar_jwks(url).map_err(|e| {
                recusa(format!(
                    "não consegui as chaves públicas da plataforma em {url}: {e}"
                ))
            })?
        } else if let Some(arquivo) = &p.chave_publica {
            let t = std::fs::read_to_string(arquivo).map_err(|e| {
                recusa(format!(
                    "não consegui ler a chave pública {}: {e}",
                    arquivo.display()
                ))
            })?;
            vec![ChavePublica::de_pem(&t).map_err(recusa)?]
        } else {
            Vec::new()
        };
        self.estado().chaves.insert(indice, v.clone());
        Ok(v)
    }

    fn lancar(&self, p: &Pedido) -> Result<Resposta, Falha> {
        let c = &self.interno.config;
        if let Some(erro) = p.parametro("error") {
            return Err(recusa(format!(
                "a plataforma recusou o login: {erro} {}",
                p.parametro("error_description").unwrap_or_default()
            )));
        }
        let id_token = p
            .parametro("id_token")
            .ok_or_else(|| recusa("o lançamento não trouxe o `id_token`"))?;
        let state = p
            .parametro("state")
            .ok_or_else(|| recusa("o lançamento não trouxe o `state`"))?;
        let agora = tempo::agora();
        let login = {
            let mut e = self.estado();
            e.limpar(agora);
            e.logins.remove(&state)
        }
        .ok_or_else(|| {
            recusa("lançamento expirado ou já usado (o `state` não é de um login recente); abra a atividade de novo pela plataforma")
        })?;
        if let Some(cookie) = p.cookie("gandr_lti_state") {
            if cookie != state {
                return Err(recusa(
                    "o `state` do lançamento não é o deste navegador; abra a atividade de novo pela plataforma",
                ));
            }
        }
        let indice = c
            .plataformas
            .iter()
            .position(|x| x.emissor == login.emissor && x.cliente == login.cliente)
            .ok_or_else(|| recusa("a plataforma do login saiu do lti.toml"))?;
        let plataforma = &c.plataformas[indice];
        let cab = jwt::cabecalho(&id_token).map_err(recusa)?;
        let chaves = self.chaves(indice, texto_de(&cab, "kid"))?;
        let token = jwt::conferir(&id_token, &chaves).map_err(recusa)?;
        let d = &token.declaracoes;
        conferir_declaracoes(d, plataforma, &login.nonce, agora)?;
        {
            let mut e = self.estado();
            let expira = d.obter("exp").and_then(|x| x.inteiro()).unwrap_or(agora) + TOLERANCIA;
            if e.nonces_usados
                .insert(login.nonce.clone(), expira)
                .is_some()
            {
                return Err(recusa("este lançamento já foi usado (`nonce` repetido)"));
            }
        }
        let implantacao = claim(d, "deployment_id")
            .and_then(|x| x.texto())
            .ok_or_else(|| recusa("o id_token não tem o `deployment_id`"))?
            .to_string();
        conferir_implantacao(plataforma, &implantacao)?;
        let tipo = claim(d, "message_type")
            .and_then(|x| x.texto())
            .unwrap_or("");
        let usuario = texto_de(d, "sub").unwrap_or("").to_string();
        let nome = texto_de(d, "name")
            .map(str::to_string)
            .or_else(|| {
                let partes: Vec<&str> = ["given_name", "family_name"]
                    .iter()
                    .filter_map(|k| texto_de(d, k))
                    .collect();
                (!partes.is_empty()).then(|| partes.join(" "))
            })
            .unwrap_or_else(|| {
                if usuario.is_empty() {
                    "aluno".to_string()
                } else {
                    format!("usuário {usuario}")
                }
            });
        let sessao = aleatorio::identificador(32).map_err(interno)?;
        let papel = papel_de(d);
        let turma = claim(d, "context").and_then(|ctx| {
            let id = texto_de(ctx, "id")?;
            let titulo = texto_de(ctx, "title")
                .or_else(|| texto_de(ctx, "label"))
                .unwrap_or(id);
            Some((format!("{}|{id}", plataforma.emissor), titulo.to_string()))
        });
        match tipo {
            "LtiResourceLinkRequest" => {
                let alvo = self.exercicio_do_lancamento(d, turma.as_ref().map(|t| t.0.as_str()))?;
                let ags = d.obter(CLAIM_AGS);
                let linha_de_nota = ags
                    .and_then(|a| texto_de(a, "lineitem"))
                    .map(str::to_string);
                let escopos = ags
                    .and_then(|a| a.obter("scope"))
                    .and_then(|s| s.lista())
                    .unwrap_or_default()
                    .iter()
                    .filter_map(|s| s.texto().map(str::to_string))
                    .collect();
                let (exercicio, prova) = match alvo {
                    Alvo::Exercicio(id) => (Some(id), None),
                    Alvo::Prova(id) => (None, Some(id)),
                };
                let rotulo = exercicio
                    .clone()
                    .unwrap_or_else(|| format!("prova:{}", prova.unwrap_or_default()));
                self.registrar(&format!(
                    "lançamento: {nome} ({}) abriu {rotulo} ({})",
                    papel.nome(),
                    plataforma.nome
                ));
                if let (Some(b), Some((t, titulo))) = (&self.interno.banco, &turma) {
                    if let Err(e) = b.registrar_lancamento(
                        t,
                        &plataforma.emissor,
                        titulo,
                        &usuario,
                        &nome,
                        papel.nome(),
                        exercicio.as_deref().filter(|_| papel == Papel::Aluno),
                        agora,
                    ) {
                        self.registrar(&format!("aviso: o painel não registrou o lançamento: {e}"));
                    }
                }
                let painel = papel == Papel::Professor
                    && self.interno.banco.is_some()
                    && turma.is_some();
                self.estado().sessoes.insert(
                    sessao.clone(),
                    Sessao {
                        tipo: Tipo::Recurso,
                        plataforma: indice,
                        implantacao,
                        exercicio: exercicio.clone(),
                        usuario,
                        nome,
                        linha_de_nota,
                        escopos,
                        expira: agora + VALIDADE_SESSAO,
                        turma: turma.map(|t| t.0),
                        papel,
                        prova,
                    },
                );
                if painel {
                    return Ok(Resposta::redirecionar(
                        303,
                        &format!(
                            "{}/editor/painel.html?painel={sessao}&abrir={}",
                            c.endereco,
                            http::codificar(&rotulo)
                        ),
                    ));
                }
                if prova.is_some() {
                    let endereco = http::codificar(&format!("../lti/prova?sessao={sessao}"));
                    return Ok(Resposta::redirecionar(
                        303,
                        &format!("{}/editor/?prova={endereco}&lti={sessao}", c.endereco),
                    ));
                }
                let exercicio = http::codificar(&format!("../lti/exercicio?sessao={sessao}"));
                Ok(Resposta::redirecionar(
                    303,
                    &format!("{}/editor/?exercicio={exercicio}&lti={sessao}", c.endereco),
                ))
            }
            "LtiDeepLinkingRequest" => {
                let ajustes = dl(d, "deep_linking_settings")
                    .ok_or_else(|| recusa("o pedido de Deep Linking não tem `deep_linking_settings`"))?;
                let retorno = texto_de(ajustes, "deep_link_return_url")
                    .ok_or_else(|| recusa("o pedido de Deep Linking não tem `deep_link_return_url`"))?
                    .to_string();
                if let Some(tipos) = ajustes.obter("accept_types").and_then(|t| t.lista()) {
                    if !tipos.iter().any(|t| t.texto() == Some("ltiResourceLink")) {
                        return Err(recusa(
                            "a plataforma não aceita links de ferramenta (`ltiResourceLink`) neste Deep Linking",
                        ));
                    }
                }
                let dados = ajustes.obter("data").cloned();
                if let (Some(b), Some((t, titulo))) = (&self.interno.banco, &turma) {
                    let _ = b.registrar_lancamento(
                        t,
                        &plataforma.emissor,
                        titulo,
                        &usuario,
                        &nome,
                        papel.nome(),
                        None,
                        agora,
                    );
                }
                let turma = turma.map(|t| t.0);
                self.estado().sessoes.insert(
                    sessao.clone(),
                    Sessao {
                        tipo: Tipo::EscolhaDeExercicio { retorno, dados },
                        plataforma: indice,
                        implantacao,
                        exercicio: None,
                        usuario,
                        nome,
                        linha_de_nota: None,
                        escopos: Vec::new(),
                        // tempo para o professor criar um exercício antes de escolher
                        expira: agora + VALIDADE_ESCOLHA,
                        turma: turma.clone(),
                        papel,
                        prova: None,
                    },
                );
                Ok(self.pagina_de_escolha(&sessao, turma.as_deref()))
            }
            outro => Err(recusa(format!(
                "tipo de mensagem LTI {outro:?} não suportado (o Gandr atende LtiResourceLinkRequest e LtiDeepLinkingRequest)"
            ))),
        }
    }

    fn exercicio_do_lancamento(&self, d: &Json, turma: Option<&str>) -> Result<Alvo, Falha> {
        let c = &self.interno.config;
        let do_custom = claim(d, "custom")
            .and_then(|x| texto_de(x, "exercicio"))
            .map(str::to_string);
        let do_alvo = claim(d, "target_link_uri")
            .and_then(|x| x.texto())
            .and_then(|u| u.split_once('?'))
            .and_then(|(_, q)| {
                http::ler_formulario(q)
                    .into_iter()
                    .find(|(k, _)| k == "exercicio")
                    .map(|(_, v)| v)
            });
        let lista = self.interno.exercicios.listar();
        let id = do_custom
            .or(do_alvo)
            .or_else(|| c.exercicio_padrao.clone())
            .or_else(|| (lista.len() == 1).then(|| lista[0].id.clone()))
            .ok_or_else(|| Falha {
                status: 400,
                codigo: "E2201",
                mensagem: "esta atividade não diz qual exercício abrir: escolha o exercício pelo Deep Linking ou ponha o parâmetro personalizado exercicio=ID na atividade".into(),
            })?;
        if let Some(n) = id.strip_prefix("prova:") {
            let prova = n
                .trim()
                .parse::<i64>()
                .ok()
                .and_then(|n| self.interno.banco.as_ref()?.prova(n).ok().flatten())
                .filter(|p| Some(p.turma.as_str()) == turma)
                .ok_or_else(|| Falha {
                    status: 404,
                    codigo: "E2201",
                    mensagem: format!("a prova {id:?} não existe nesta turma"),
                })?;
            return Ok(Alvo::Prova(prova.id));
        }
        if !lista.iter().any(|x| x.id == id) {
            return Err(Falha {
                status: 404,
                codigo: "E2201",
                mensagem: format!(
                    "o exercício {id:?} não está no lti.toml nem no banco de exercícios"
                ),
            });
        }
        Ok(Alvo::Exercicio(id))
    }

    /// Os exercícios e provas que uma atividade desta turma pode abrir.
    fn opcoes_de_escolha(&self, turma: Option<&str>) -> Vec<InfoExercicio> {
        // os exercícios das outras turmas (pastas turma-...) ficam de fora
        let minha = turma.map(|t| format!("{}/", pasta_da_turma(t)));
        let mut v: Vec<InfoExercicio> = self
            .interno
            .exercicios
            .listar()
            .into_iter()
            .filter(|x| {
                !x.id.starts_with("turma-")
                    || minha.as_ref().is_some_and(|m| x.id.starts_with(m.as_str()))
            })
            .collect();
        if let (Some(b), Some(t)) = (&self.interno.banco, turma) {
            for p in b.provas(t).unwrap_or_default() {
                v.push(InfoExercicio {
                    id: format!("prova:{}", p.id),
                    titulo: format!("Prova: {}", p.titulo),
                });
            }
        }
        v
    }

    fn pagina_de_escolha(&self, sessao: &str, turma: Option<&str>) -> Resposta {
        let pasta = turma.map(pasta_da_turma);
        let (mut da_turma, mut gerais) = (String::new(), String::new());
        for x in self.opcoes_de_escolha(turma) {
            let item = format!(
                "<li><form method=\"post\" action=\"escolher\">\
<input type=\"hidden\" name=\"sessao\" value=\"{s}\">\
<input type=\"hidden\" name=\"exercicio\" value=\"{id}\">\
<button>{t}</button> <code>{id}</code></form></li>",
                s = escapar(sessao),
                id = escapar(&x.id),
                t = escapar(&x.titulo)
            );
            let desta = x.id.starts_with("prova:")
                || pasta
                    .as_ref()
                    .is_some_and(|p| x.id.starts_with(&format!("{p}/")));
            if desta {
                da_turma.push_str(&item);
            } else {
                gerais.push_str(&item);
            }
        }
        let criar = if self.interno.banco.is_some() && turma.is_some() {
            format!(
                "<p><a class=\"acao\" href=\"../editor/painel.html?escolha={}\">Criar um exercício ou uma prova</a></p>",
                escapar(sessao)
            )
        } else {
            String::new()
        };
        let mut corpo = String::from(
            "<h1>Escolha o exercício</h1><p>A atividade abre o editor do Gandr com o exercício escolhido, e a nota da correção vai para o livro de notas.</p>",
        );
        corpo.push_str(&criar);
        if !da_turma.is_empty() {
            corpo.push_str(&format!("<h2>Desta turma</h2><ul>{da_turma}</ul>"));
        }
        corpo.push_str(&format!(
            "<h2>{}</h2><ul>{gerais}</ul>",
            if da_turma.is_empty() {
                "Exercícios"
            } else {
                "Banco do servidor"
            }
        ));
        Resposta::html(200, Self::pagina("Escolha o exercício", &corpo))
    }

    /// Volta à página de escolha do Deep Linking (depois de criar um
    /// exercício ou uma prova no painel).
    fn reabrir_escolha(&self, p: &Pedido) -> Resposta {
        let token = p.parametro("sessao").unwrap_or_default();
        let s = self.estado().sessoes.get(&token).cloned();
        match s {
            Some(s)
                if matches!(s.tipo, Tipo::EscolhaDeExercicio { .. })
                    && s.expira > tempo::agora() =>
            {
                self.pagina_de_escolha(&token, s.turma.as_deref())
            }
            _ => self.pagina_de_erro(&recusa(
                "a escolha expirou; adicione a atividade de novo pela plataforma",
            )),
        }
    }

    fn escolher(&self, p: &Pedido) -> Result<Resposta, Falha> {
        let c = &self.interno.config;
        let token = p.parametro("sessao").unwrap_or_default();
        let id = p.parametro("exercicio").unwrap_or_default();
        let sessao =
            self.estado().sessoes.remove(&token).ok_or_else(|| {
                recusa("a escolha expirou; abra a seleção de novo pela plataforma")
            })?;
        let Tipo::EscolhaDeExercicio { retorno, dados } = &sessao.tipo else {
            return Err(recusa("esta sessão não é de escolha de exercício"));
        };
        let info = self
            .opcoes_de_escolha(sessao.turma.as_deref())
            .into_iter()
            .find(|x| x.id == id)
            .ok_or_else(|| Falha {
                status: 404,
                codigo: "E2201",
                mensagem: format!("o exercício {id:?} não está no lti.toml"),
            })?;
        let plataforma = &c.plataformas[sessao.plataforma];
        let agora = tempo::agora();
        let item = Json::objeto()
            .com("type", "ltiResourceLink")
            .com("title", info.titulo.as_str())
            .com("url", format!("{}/lti/lancar", c.endereco))
            .com("custom", Json::objeto().com("exercicio", info.id.as_str()))
            .com(
                "lineItem",
                Json::objeto()
                    .com("scoreMaximum", 10.0)
                    .com("label", info.titulo.as_str())
                    .com("resourceId", info.id.as_str()),
            );
        let mut d = Json::objeto()
            .com("iss", plataforma.cliente.as_str())
            .com("aud", plataforma.emissor.as_str())
            .com("iat", agora)
            .com("exp", agora + VALIDADE_LOGIN)
            .com("nonce", aleatorio::identificador(24).map_err(interno)?)
            .com(
                format!("{CLAIM}deployment_id").as_str(),
                sessao.implantacao.as_str(),
            )
            .com(
                format!("{CLAIM}message_type").as_str(),
                "LtiDeepLinkingResponse",
            )
            .com(format!("{CLAIM}version").as_str(), "1.3.0")
            .com(format!("{CLAIM_DL}content_items").as_str(), vec![item])
            .com(
                format!("{CLAIM_DL}msg").as_str(),
                format!("Exercício escolhido: {}", info.titulo),
            );
        if let Some(dados) = dados {
            d = d.com(format!("{CLAIM_DL}data").as_str(), dados.clone());
        }
        let chave = self
            .interno
            .chave
            .as_ref()
            .ok_or_else(|| interno("o servidor não tem a chave da ferramenta LTI".into()))?;
        let jwt = jwt::assinar(&d, chave);
        self.registrar(&format!(
            "deep linking: {} escolheu {}",
            sessao.nome, info.id
        ));
        let corpo = format!(
            "<form id=\"f\" method=\"post\" action=\"{r}\"><input type=\"hidden\" name=\"JWT\" value=\"{j}\">\
<p>Exercício escolhido: <strong>{t}</strong>.</p><button>Voltar para a plataforma</button></form>\
<script>document.getElementById('f').submit()</script>",
            r = escapar(retorno),
            j = escapar(&jwt),
            t = escapar(&info.titulo)
        );
        Ok(Resposta::html(
            200,
            Self::pagina("Exercício escolhido", &corpo),
        ))
    }

    // ----- exercício e entrega ----------------------------------------------------------

    fn sessao(&self, p: &Pedido) -> Result<Sessao, Falha> {
        let token = p.parametro("sessao").unwrap_or_default();
        let s = self.estado().sessoes.get(&token).cloned();
        match s {
            Some(s) if matches!(s.tipo, Tipo::Recurso) && s.expira > tempo::agora() => Ok(s),
            _ => Err(Falha {
                status: 401,
                codigo: "E2201",
                mensagem: "sessão expirada; abra a atividade de novo pela plataforma".into(),
            }),
        }
    }

    fn exercicio(&self, p: &Pedido) -> Result<Resposta, Falha> {
        let s = self.sessao(p)?;
        let (id, prova) = self.exercicio_do_pedido(&s, p)?;
        if let Some(pv) = &prova {
            if s.papel == Papel::Aluno && tempo::agora() < pv.inicio {
                return Err(Falha {
                    status: 403,
                    codigo: "E2201",
                    mensagem: "a prova ainda não começou".into(),
                });
            }
        }
        let j = self
            .interno
            .exercicios
            .json_publico(&id)
            .ok_or_else(|| Falha {
                status: 404,
                codigo: "E2201",
                mensagem: format!("o exercício {id:?} não pôde ser lido"),
            })?;
        Ok(Resposta::json(200, j))
    }

    /// O exercício que o pedido mexe: o da atividade ou, na prova, a questão
    /// pedida (que precisa ser da prova).
    fn exercicio_do_pedido(
        &self,
        s: &Sessao,
        p: &Pedido,
    ) -> Result<(String, Option<Prova>), Falha> {
        if let Some(id) = &s.exercicio {
            return Ok((id.clone(), None));
        }
        let prova = self.prova_da_sessao(s)?;
        let questao = p.parametro("questao").unwrap_or_default();
        if !prova.exercicios.contains(&questao) {
            return Err(Falha {
                status: 404,
                codigo: "E2201",
                mensagem: format!("a questão {questao:?} não é desta prova"),
            });
        }
        Ok((questao, Some(prova)))
    }

    fn prova_da_sessao(&self, s: &Sessao) -> Result<Prova, Falha> {
        let nenhuma = || Falha {
            status: 404,
            codigo: "E2201",
            mensagem: "esta atividade não abre uma prova".into(),
        };
        let id = s.prova.ok_or_else(nenhuma)?;
        let b = self.interno.banco.as_ref().ok_or_else(nenhuma)?;
        b.prova(id).map_err(interno)?.ok_or_else(nenhuma)
    }

    fn entregar(&self, p: &Pedido) -> Result<Resposta, Falha> {
        let s = self.sessao(p)?;
        let (id, prova) = self.exercicio_do_pedido(&s, p)?;
        let agora = tempo::agora();
        if let Some(pv) = &prova {
            if s.papel == Papel::Aluno {
                // um minuto de folga para a entrega automática do fim da prova
                if agora < pv.inicio || agora > pv.fim + 60 {
                    return Err(Falha {
                        status: 403,
                        codigo: "E2201",
                        mensagem: "a prova não está aberta agora; a resposta não foi aceita".into(),
                    });
                }
                if self
                    .interno
                    .banco
                    .as_ref()
                    .is_some_and(|b| b.terminou_prova(pv.id, &s.usuario))
                {
                    return Err(Falha {
                        status: 403,
                        codigo: "E2201",
                        mensagem: "você já terminou esta prova; a resposta não foi aceita".into(),
                    });
                }
            }
        }
        let codigo = String::from_utf8(p.corpo.clone()).map_err(|_| Falha {
            status: 400,
            codigo: "E2201",
            mensagem: "a resposta não é um texto UTF-8".into(),
        })?;
        let codigo = codigo
            .strip_prefix("// exercício: ")
            .and_then(|r| r.split_once('\n'))
            .map(|(_, r)| r)
            .and_then(|r| r.strip_prefix("// aluno: "))
            .and_then(|r| r.split_once('\n'))
            .map(|(_, r)| r.to_string())
            .unwrap_or(codigo);
        let (nota, detalhes) = self
            .interno
            .exercicios
            .corrigir_detalhado(&id, &codigo, &s.nome)
            .map_err(|e| Falha {
                status: 500,
                codigo: "E2201",
                mensagem: format!("não consegui corrigir a resposta: {e}"),
            })?;
        if s.papel == Papel::Professor {
            // o professor testando a atividade: corrige, mas não guarda nem manda nota
            self.registrar(&format!(
                "teste do professor: {} em {id}, nota {} de {}",
                s.nome, nota.nota, nota.maximo
            ));
            let j = Json::objeto()
                .com("nota", nota.nota)
                .com("maximo", nota.maximo)
                .com("resumo", nota.resumo.as_str())
                .com("enviada", false)
                .com(
                    "mensagem",
                    "você abriu como professor: a nota não vai ao livro de notas",
                );
            return Ok(Resposta::json(200, j.escrever()));
        }
        let guardada = self.guardar(&s, &id, &codigo);
        // na prova, o livro de notas recebe a média das questões (de 0 a 10)
        let mut para_enviar = nota.clone();
        let gravar = |enviada: bool| -> Result<(), String> {
            if let (Some(b), Some(t)) = (&self.interno.banco, &s.turma) {
                b.gravar_entrega(&NovaEntrega {
                    turma: t,
                    usuario: &s.usuario,
                    exercicio: &id,
                    quando: agora,
                    codigo: &codigo,
                    nota: nota.nota,
                    maximo: nota.maximo,
                    resumo: &nota.resumo,
                    detalhes: &detalhes,
                    enviada,
                    prova: prova.as_ref().map(|p| p.id),
                })?;
                // os erros da correção contam em "onde a turma trava"
                for e in detalhes
                    .obter("erros")
                    .and_then(|x| x.lista())
                    .unwrap_or_default()
                {
                    if let Some(c) = e.obter("codigo").and_then(|x| x.texto()) {
                        let linha = e.obter("linha").and_then(|x| x.inteiro());
                        b.gravar_evento(t, &s.usuario, &id, agora, "entrega", Some(c), linha)?;
                    }
                }
            }
            Ok(())
        };
        if let Some(pv) = &prova {
            if let Err(e) = gravar(false) {
                self.registrar(&format!("aviso: o painel não guardou a entrega: {e}"));
            }
            let feitas = self
                .interno
                .banco
                .as_ref()
                .map(|b| b.notas_da_prova(pv.id, &s.usuario))
                .transpose()
                .map_err(interno)?
                .unwrap_or_default();
            let soma: f64 = feitas
                .iter()
                .filter(|(e, _, _)| pv.exercicios.contains(e))
                .map(|(_, n, m)| if *m > 0.0 { n / m } else { 0.0 })
                .sum();
            let total = (soma / pv.exercicios.len().max(1) as f64 * 1000.0).round() / 100.0;
            para_enviar = Nota {
                nota: total,
                maximo: 10.0,
                resumo: format!(
                    "{}: {} de {} questões entregues",
                    pv.titulo,
                    feitas.len(),
                    pv.exercicios.len()
                ),
            };
        }
        let (enviada, mensagem) = if s.linha_de_nota.is_none() {
            (
                false,
                "a atividade não tem coluna de nota na plataforma; a nota não foi enviada"
                    .to_string(),
            )
        } else if !s.escopos.iter().any(|e| e == ESCOPO_NOTA) {
            (
                false,
                "a plataforma não liberou o envio de notas para esta ferramenta; a nota não foi enviada".to_string(),
            )
        } else {
            match self.enviar_nota(&s, &para_enviar) {
                Ok(()) => (true, "nota enviada ao livro de notas".to_string()),
                Err(e) => (
                    false,
                    format!("erro[E2202]: nota não enviada à plataforma: {e}"),
                ),
            }
        };
        if prova.is_none() {
            if let Err(e) = gravar(enviada) {
                self.registrar(&format!("aviso: o painel não guardou a entrega: {e}"));
            }
        }
        self.registrar(&format!(
            "entrega: {} em {id}, nota {} de {}; {mensagem}",
            s.nome, nota.nota, nota.maximo
        ));
        let mut j = Json::objeto()
            .com("nota", nota.nota)
            .com("maximo", nota.maximo)
            .com("resumo", nota.resumo.as_str())
            .com("enviada", enviada)
            .com("mensagem", mensagem);
        if let Err(e) = guardada {
            j = j.com(
                "aviso",
                format!("a cópia da resposta não foi guardada: {e}"),
            );
        }
        Ok(Resposta::json(200, j.escrever()))
    }

    /// Execução, erro, colagem ou saída da janela, mandados pelo editor.
    fn evento(&self, p: &Pedido) -> Result<Json, Falha> {
        let s = self.sessao(p)?;
        let (id, prova) = self.exercicio_do_pedido(&s, p)?;
        let corpo = Json::ler(&String::from_utf8_lossy(&p.corpo)).map_err(|e| Falha {
            status: 400,
            codigo: "E2201",
            mensagem: format!("evento inválido: {e}"),
        })?;
        let tipo = texto_de(&corpo, "tipo").unwrap_or("execucao");
        if !matches!(tipo, "execucao" | "teste" | "erro" | "colagem" | "saida") {
            return Err(Falha {
                status: 400,
                codigo: "E2201",
                mensagem: format!("tipo de evento desconhecido: {tipo:?}"),
            });
        }
        let (Some(b), Some(t)) = (&self.interno.banco, &s.turma) else {
            return Ok(Json::objeto().com("gravado", false));
        };
        if s.papel == Papel::Professor {
            return Ok(Json::objeto().com("gravado", false));
        }
        if matches!(tipo, "colagem" | "saida") {
            if let Some(pv) = &prova {
                b.marcar_prova(pv.id, &s.usuario, tipo).map_err(interno)?;
            }
        }
        let erro = texto_de(&corpo, "erro").filter(|e| {
            e.len() <= 8 && e.starts_with('E') && e[1..].chars().all(|c| c.is_ascii_digit())
        });
        let linha = corpo
            .obter("linha")
            .and_then(|x| x.inteiro())
            .filter(|l| *l > 0);
        b.gravar_evento(t, &s.usuario, &id, tempo::agora(), tipo, erro, linha)
            .map_err(interno)?;
        Ok(Json::objeto().com("gravado", true))
    }

    /// As dicas que o professor mandou e o aluno ainda não viu.
    fn dicas(&self, p: &Pedido) -> Result<Json, Falha> {
        let s = self.sessao(p)?;
        let (id, _) = self.exercicio_do_pedido(&s, p)?;
        let lista = match (&self.interno.banco, &s.turma) {
            (Some(b), Some(t)) if s.papel == Papel::Aluno => b
                .dicas_novas(t, &id, &s.usuario)
                .map_err(interno)?
                .into_iter()
                .map(|d| {
                    Json::objeto()
                        .com("texto", d.obter("texto").cloned().unwrap_or(Json::Nulo))
                        .com("autor", d.obter("autor").cloned().unwrap_or(Json::Nulo))
                        .com("quando", d.obter("quando").cloned().unwrap_or(Json::Nulo))
                })
                .collect(),
            _ => Vec::new(),
        };
        Ok(Json::objeto().com("dicas", Json::Lista(lista)))
    }

    /// A prova do aluno: janela, ordem das questões (sorteada na primeira
    /// vez) e se já terminou. Sem IA nem Aprender durante a prova.
    fn prova_do_aluno(&self, p: &Pedido) -> Result<Json, Falha> {
        let s = self.sessao(p)?;
        let pv = self.prova_da_sessao(&s)?;
        let b = self
            .interno
            .banco
            .as_ref()
            .ok_or_else(|| interno("sem banco".into()))?;
        let agora = tempo::agora();
        let titulos: HashMap<String, String> = self
            .interno
            .exercicios
            .listar()
            .into_iter()
            .map(|x| (x.id, x.titulo))
            .collect();
        let mut j = Json::objeto()
            .com("titulo", pv.titulo.as_str())
            .com("inicio", pv.inicio)
            .com("fim", pv.fim)
            .com("agora", agora)
            .com("bloquear_colar", pv.bloquear_colar)
            .com("ia", false)
            .com("aprender", false);
        if agora < pv.inicio {
            return Ok(j
                .com("aberta", false)
                .com("questoes", Json::Lista(Vec::new())));
        }
        let ordem = if s.papel == Papel::Aluno {
            let semente =
                gandr_pacotes::soma::sha256_bytes(format!("{}|{}", pv.id, s.usuario).as_bytes())
                    .iter()
                    .take(8)
                    .fold(0u64, |a, x| (a << 8) | *x as u64);
            let ordem = b
                .comecar_prova(&pv, &s.usuario, agora, semente)
                .map_err(interno)?;
            if let Some(t) = &s.turma {
                let titulo = b.titulo_da_turma(t).unwrap_or_default();
                for q in &ordem {
                    let emissor = &self.interno.config.plataformas[s.plataforma].emissor;
                    let _ = b.registrar_lancamento(
                        t,
                        emissor,
                        &titulo,
                        &s.usuario,
                        &s.nome,
                        "aluno",
                        Some(q),
                        agora,
                    );
                }
            }
            ordem
        } else {
            pv.exercicios.clone()
        };
        let questoes = ordem
            .iter()
            .map(|q| {
                Json::objeto().com("id", q.as_str()).com(
                    "titulo",
                    titulos.get(q).cloned().unwrap_or_else(|| q.clone()),
                )
            })
            .collect();
        let terminou = b.terminou_prova(pv.id, &s.usuario);
        j = j
            .com("aberta", agora <= pv.fim && !terminou)
            .com("terminou", terminou)
            .com("questoes", Json::Lista(questoes));
        Ok(j)
    }

    fn terminar_prova(&self, p: &Pedido) -> Result<Json, Falha> {
        let s = self.sessao(p)?;
        let pv = self.prova_da_sessao(&s)?;
        if let Some(b) = &self.interno.banco {
            if s.papel == Papel::Aluno {
                b.terminar_prova(pv.id, &s.usuario, tempo::agora())
                    .map_err(interno)?;
            }
        }
        self.registrar(&format!("prova: {} terminou {}", s.nome, pv.titulo));
        Ok(Json::objeto().com("terminou", true))
    }

    /// Guarda a resposta em `entregas/<exercício>/<aluno>.gandr`, com o
    /// cabeçalho que o `gandr corrigir` e o `gandr similaridade` entendem.
    fn guardar(&self, s: &Sessao, id: &str, codigo: &str) -> Result<(), String> {
        let Some(pasta) = &self.interno.config.entregas else {
            return Ok(());
        };
        let pasta = pasta.join(id);
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        let titulo = self
            .interno
            .exercicios
            .listar()
            .into_iter()
            .find(|x| x.id == id)
            .map(|x| x.titulo)
            .unwrap_or_else(|| id.to_string());
        let resumo = gandr_pacotes::soma::sha256_bytes(
            format!("{}\n{}", s.plataforma, s.usuario).as_bytes(),
        );
        let sufixo: String = resumo.iter().take(3).map(|b| format!("{b:02x}")).collect();
        let arquivo = pasta.join(format!("{}-{sufixo}.gandr", nome_de_arquivo(&s.nome)));
        let limpar = |t: &str| t.replace(['\r', '\n'], " ");
        let texto = format!(
            "// exercício: {}\n// aluno: {}\n{codigo}",
            limpar(&titulo),
            limpar(&s.nome)
        );
        std::fs::write(&arquivo, texto).map_err(|e| e.to_string())
    }

    fn token_de_acesso(&self, indice: usize) -> Result<String, String> {
        let agora = tempo::agora();
        if let Some((t, _)) = self
            .estado()
            .tokens
            .get(&indice)
            .filter(|(_, e)| *e > agora)
        {
            return Ok(t.clone());
        }
        let p = &self.interno.config.plataformas[indice];
        let chave = self
            .interno
            .chave
            .as_ref()
            .ok_or("o servidor não tem a chave da ferramenta LTI")?;
        let audiencia = p.audiencia_token.clone().unwrap_or_else(|| p.token.clone());
        let afirmacao = jwt::assinar(
            &Json::objeto()
                .com("iss", p.cliente.as_str())
                .com("sub", p.cliente.as_str())
                .com("aud", audiencia.as_str())
                .com("iat", agora)
                .com("exp", agora + 300)
                .com("jti", aleatorio::identificador(24)?),
            chave,
        );
        let corpo = http::formulario(&[
            ("grant_type", "client_credentials"),
            (
                "client_assertion_type",
                "urn:ietf:params:oauth:client-assertion-type:jwt-bearer",
            ),
            ("client_assertion", afirmacao.as_str()),
            ("scope", ESCOPO_NOTA),
        ]);
        let r = http::requisitar(
            "POST",
            &p.token,
            &[
                ("Content-Type", "application/x-www-form-urlencoded"),
                ("Accept", "application/json"),
            ],
            corpo.as_bytes(),
        )?;
        let texto = r.corpo_texto();
        if r.status != 200 {
            return Err(format!(
                "a plataforma recusou o pedido de token (HTTP {}): {}",
                r.status,
                resumir(&texto)
            ));
        }
        let j = Json::ler(&texto).map_err(|e| format!("resposta de token inválida: {e}"))?;
        let token = texto_de(&j, "access_token")
            .ok_or("a resposta de token não tem `access_token`")?
            .to_string();
        let validade = j
            .obter("expires_in")
            .and_then(|x| x.inteiro())
            .unwrap_or(3600);
        self.estado()
            .tokens
            .insert(indice, (token.clone(), agora + (validade - 60).max(30)));
        Ok(token)
    }

    fn enviar_nota(&self, s: &Sessao, nota: &Nota) -> Result<(), String> {
        let linha = s.linha_de_nota.as_deref().unwrap_or_default();
        let url = match linha.split_once('?') {
            Some((base, q)) => format!("{}/scores?{q}", base.trim_end_matches('/')),
            None => format!("{}/scores", linha.trim_end_matches('/')),
        };
        let chave = (s.plataforma, linha.to_string(), s.usuario.clone());
        let mut quando = {
            let st = self.estado();
            let anterior = st.ultimas_notas.get(&chave).copied().unwrap_or(0);
            tempo::agora().max(anterior + 1)
        };
        let mut tentativa = 0;
        let mut adiantou = 0;
        loop {
            let corpo = Json::objeto()
                .com("userId", s.usuario.as_str())
                .com("scoreGiven", nota.nota)
                .com("scoreMaximum", nota.maximo)
                .com("comment", nota.resumo.as_str())
                .com("activityProgress", "Completed")
                .com("gradingProgress", "FullyGraded")
                .com("timestamp", tempo::iso8601(quando))
                .escrever();
            let token = self.token_de_acesso(s.plataforma)?;
            let autorizacao = format!("Bearer {token}");
            let r = http::requisitar(
                "POST",
                &url,
                &[
                    ("Authorization", autorizacao.as_str()),
                    ("Content-Type", "application/vnd.ims.lis.v1.score+json"),
                ],
                corpo.as_bytes(),
            )?;
            match r.status {
                200..=299 => {
                    self.estado().ultimas_notas.insert(chave, quando);
                    return Ok(());
                }
                // a plataforma já tem uma nota deste segundo ou de depois
                // (outra entrega acabou de chegar, ou o servidor reiniciou)
                409 if adiantou < 3 => {
                    adiantou += 1;
                    quando += 1;
                }
                401 if tentativa == 0 => {
                    // token vencido antes da hora: pede outro uma vez
                    self.estado().tokens.remove(&s.plataforma);
                    tentativa += 1;
                }
                st => {
                    return Err(format!(
                        "a plataforma recusou a nota (HTTP {st}): {}",
                        resumir(&r.corpo_texto())
                    ))
                }
            }
        }
    }

    // ----- editor -----------------------------------------------------------------------

    fn arquivo_do_editor(&self, rota: &str) -> Resposta {
        let relativo = rota.trim_start_matches("/editor/");
        let caminho = Path::new(relativo);
        if caminho
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Resposta::texto(404, "página não encontrada\n");
        }
        let mut alvo: PathBuf = self.interno.config.editor.join(caminho);
        if relativo.is_empty() || alvo.is_dir() {
            alvo = alvo.join("index.html");
        }
        match std::fs::read(&alvo) {
            Ok(b) => Resposta::nova(200, tipo_de(&alvo), b),
            Err(_) if relativo.is_empty() => Resposta::texto(
                404,
                format!(
                    "o editor web não está em {}; monte-o com `sh web/montar.sh` e confira `editor` no lti.toml\n",
                    self.interno.config.editor.display()
                ),
            ),
            Err(_) => Resposta::texto(404, "página não encontrada\n"),
        }
    }
}

fn interno(e: String) -> Falha {
    Falha {
        status: 500,
        codigo: "E2201",
        mensagem: e,
    }
}

fn resumir(t: &str) -> String {
    let t = t.trim();
    if t.chars().count() > 300 {
        format!("{}...", t.chars().take(300).collect::<String>())
    } else {
        t.to_string()
    }
}

fn conferir_implantacao(p: &Plataforma, d: &str) -> Result<(), Falha> {
    if p.implantacoes.is_empty() || p.implantacoes.iter().any(|x| x == d) {
        Ok(())
    } else {
        Err(recusa(format!(
            "a implantação (`deployment_id`) {d:?} não está em `implantacoes` da plataforma {} no lti.toml",
            p.nome
        )))
    }
}

/// As conferências do id_token além da assinatura.
fn conferir_declaracoes(d: &Json, p: &Plataforma, nonce: &str, agora: i64) -> Result<(), Falha> {
    let iss = texto_de(d, "iss").unwrap_or("");
    if iss != p.emissor {
        return Err(recusa(format!(
            "o emissor do token (`iss` = {iss:?}) não é a plataforma {:?}",
            p.emissor
        )));
    }
    let auds: Vec<&str> = match d.obter("aud") {
        Some(Json::Texto(a)) => vec![a.as_str()],
        Some(Json::Lista(v)) => v.iter().filter_map(|x| x.texto()).collect(),
        _ => Vec::new(),
    };
    if !auds.contains(&p.cliente.as_str()) {
        return Err(recusa(format!(
            "o token não é para esta ferramenta (`aud` = {auds:?}, esperado o cliente {:?})",
            p.cliente
        )));
    }
    if let Some(azp) = texto_de(d, "azp") {
        if azp != p.cliente {
            return Err(recusa(format!(
                "o `azp` do token ({azp:?}) não é o cliente {:?}",
                p.cliente
            )));
        }
    }
    let exp = d
        .obter("exp")
        .and_then(|x| x.inteiro())
        .ok_or_else(|| recusa("o token não tem validade (`exp`)"))?;
    if exp + TOLERANCIA < agora {
        return Err(recusa(format!(
            "o token expirou ({}); se o relógio do servidor estiver certo, abra a atividade de novo",
            tempo::iso8601(exp)
        )));
    }
    if let Some(iat) = d.obter("iat").and_then(|x| x.inteiro()) {
        if iat > agora + TOLERANCIA {
            return Err(recusa(
                "o token foi emitido no futuro: confira o relógio do servidor",
            ));
        }
    }
    if texto_de(d, "nonce") != Some(nonce) {
        return Err(recusa("o `nonce` do token não é o do login"));
    }
    let versao = claim(d, "version").and_then(|x| x.texto()).unwrap_or("");
    if versao != "1.3.0" {
        return Err(recusa(format!(
            "versão LTI {versao:?} não suportada (o Gandr fala LTI 1.3.0)"
        )));
    }
    Ok(())
}

fn buscar_jwks(url: &str) -> Result<Vec<ChavePublica>, String> {
    let r = http::requisitar("GET", url, &[("Accept", "application/json")], &[])?;
    if r.status != 200 {
        return Err(format!("HTTP {}", r.status));
    }
    let j = Json::ler(&r.corpo_texto())?;
    let chaves: Vec<ChavePublica> = j
        .obter("keys")
        .and_then(|k| k.lista())
        .ok_or("a resposta não tem a lista `keys`")?
        .iter()
        .filter(|k| texto_de(k, "kty") == Some("RSA"))
        .filter_map(|k| ChavePublica::de_jwk(k).ok())
        .collect();
    if chaves.is_empty() {
        return Err("nenhuma chave RSA na lista".into());
    }
    Ok(chaves)
}

/// `Ana Lima` vira `ana-lima` (sem acentos, só letras, números e hífens).
/// A pasta da turma no banco de exercícios: `turma-` e 10 dígitos do resumo.
pub fn pasta_da_turma(turma: &str) -> String {
    let r = gandr_pacotes::soma::sha256_bytes(turma.as_bytes());
    let h: String = r.iter().take(5).map(|b| format!("{b:02x}")).collect();
    format!("turma-{h}")
}

pub fn nome_de_arquivo(nome: &str) -> String {
    let mut s = String::new();
    for c in gandr_diagnosticos::sem_acentos(nome).chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c.to_ascii_lowercase());
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    let s = s.trim_end_matches('-').chars().take(60).collect::<String>();
    if s.is_empty() {
        "aluno".into()
    } else {
        s
    }
}

fn tipo_de(p: &Path) -> &'static str {
    match p.extension().and_then(|e| e.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "gandr" | "txt" | "md" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_de_arquivo() {
        assert_eq!(nome_de_arquivo("Ana Lúcia  Lima"), "ana-lucia-lima");
        assert_eq!(nome_de_arquivo("../.."), "aluno");
        assert_eq!(nome_de_arquivo(""), "aluno");
    }
}
