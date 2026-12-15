//! O servidor da ferramenta LTI 1.3.
//!
//! Rotas:
//!
//! - `GET /`: página com os endereços para cadastrar a ferramenta;
//! - `GET /.well-known/jwks.json`: a chave pública da ferramenta;
//! - `GET|POST /lti/login`: início do login OIDC (a plataforma chama);
//! - `POST /lti/lancar`: o lançamento (id_token assinado pela plataforma);
//! - `GET /lti/exercicio?sessao=...`: o exercício do lançamento, em JSON;
//! - `POST /lti/entregar?sessao=...`: corrige a resposta e envia a nota;
//! - `POST /lti/escolher`: resposta do Deep Linking (o professor escolheu);
//! - `GET /lti/canvas.json`: configuração pronta para o Canvas;
//! - `GET /editor/...`: o editor web (arquivos de `web/dist`).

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
}

impl Estado {
    fn limpar(&mut self, agora: i64) {
        self.logins.retain(|_, l| l.expira > agora);
        self.nonces_usados.retain(|_, e| *e > agora);
        self.sessoes.retain(|_, s| s.expira > agora);
        self.tokens.retain(|_, (_, e)| *e > agora);
    }
}

struct Interno {
    config: Config,
    chave: ChavePrivada,
    exercicios: Box<dyn Exercicios>,
    estado: Mutex<Estado>,
    registrar: bool,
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

fn claim<'a>(j: &'a Json, nome: &str) -> Option<&'a Json> {
    j.obter(&format!("{CLAIM}{nome}"))
}

fn dl<'a>(j: &'a Json, nome: &str) -> Option<&'a Json> {
    j.obter(&format!("{CLAIM_DL}{nome}"))
}

impl Servidor {
    pub fn novo(config: Config, chave: ChavePrivada, exercicios: Box<dyn Exercicios>) -> Servidor {
        Servidor {
            interno: Arc::new(Interno {
                config,
                chave,
                exercicios,
                estado: Mutex::new(Estado::default()),
                registrar: true,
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
                    Ok(p) => s.atender(&p),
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
            ("GET", "/") => Ok(self.inicio()),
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

    // ----- páginas ----------------------------------------------------------------------

    fn pagina(titulo: &str, corpo: &str) -> String {
        format!(
            "<!DOCTYPE html>\n<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<title>{t}</title><style>\
body{{font-family:system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem;line-height:1.5;color:#1d2330;background:#fff}}\
code,pre{{background:#eef1f6;border-radius:4px;padding:.1rem .3rem}}pre{{padding:.6rem;overflow:auto;white-space:pre-wrap}}\
.erro{{border-left:4px solid #c0392b;padding-left:1rem}}button{{font:inherit;padding:.4rem .9rem;cursor:pointer}}\
li{{margin:.4rem 0}}@media (prefers-color-scheme:dark){{body{{background:#161a22;color:#e4e8f0}}code,pre{{background:#262c38}}}}\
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
        let j = Json::objeto().com("keys", vec![self.interno.chave.publica.jwk()]);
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
        match tipo {
            "LtiResourceLinkRequest" => {
                let exercicio = self.exercicio_do_lancamento(d)?;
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
                self.registrar(&format!(
                    "lançamento: {nome} abriu {exercicio} ({})",
                    plataforma.nome
                ));
                self.estado().sessoes.insert(
                    sessao.clone(),
                    Sessao {
                        tipo: Tipo::Recurso,
                        plataforma: indice,
                        implantacao,
                        exercicio: Some(exercicio),
                        usuario,
                        nome,
                        linha_de_nota,
                        escopos,
                        expira: agora + VALIDADE_SESSAO,
                    },
                );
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
                        expira: agora + VALIDADE_LOGIN,
                    },
                );
                Ok(self.pagina_de_escolha(&sessao))
            }
            outro => Err(recusa(format!(
                "tipo de mensagem LTI {outro:?} não suportado (o Gandr atende LtiResourceLinkRequest e LtiDeepLinkingRequest)"
            ))),
        }
    }

    fn exercicio_do_lancamento(&self, d: &Json) -> Result<String, Falha> {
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
        if !lista.iter().any(|x| x.id == id) {
            return Err(Falha {
                status: 404,
                codigo: "E2201",
                mensagem: format!("o exercício {id:?} não está no lti.toml"),
            });
        }
        Ok(id)
    }

    fn pagina_de_escolha(&self, sessao: &str) -> Resposta {
        let itens: String = self
            .interno
            .exercicios
            .listar()
            .iter()
            .map(|x| {
                format!(
                    "<li><form method=\"post\" action=\"escolher\">\
<input type=\"hidden\" name=\"sessao\" value=\"{s}\">\
<input type=\"hidden\" name=\"exercicio\" value=\"{id}\">\
<button>{t}</button> <code>{id}</code></form></li>",
                    s = escapar(sessao),
                    id = escapar(&x.id),
                    t = escapar(&x.titulo)
                )
            })
            .collect();
        let corpo = format!(
            "<h1>Escolha o exercício</h1><p>A atividade vai abrir o editor do Gandr com o exercício escolhido, e a nota da correção vai para o livro de notas.</p><ul>{itens}</ul>"
        );
        Resposta::html(200, Self::pagina("Escolha o exercício", &corpo))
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
            .interno
            .exercicios
            .listar()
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
        let jwt = jwt::assinar(&d, &self.interno.chave);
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
        let id = s.exercicio.unwrap_or_default();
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

    fn entregar(&self, p: &Pedido) -> Result<Resposta, Falha> {
        let s = self.sessao(p)?;
        let id = s.exercicio.clone().unwrap_or_default();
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
        let guardada = self.guardar(&s, &id, &codigo);
        let nota = self
            .interno
            .exercicios
            .corrigir(&id, &codigo, &s.nome)
            .map_err(|e| Falha {
                status: 500,
                codigo: "E2201",
                mensagem: format!("não consegui corrigir a resposta: {e}"),
            })?;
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
            match self.enviar_nota(&s, &nota) {
                Ok(()) => (true, "nota enviada ao livro de notas".to_string()),
                Err(e) => (
                    false,
                    format!("erro[E2202]: nota não enviada à plataforma: {e}"),
                ),
            }
        };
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
        let audiencia = p.audiencia_token.clone().unwrap_or_else(|| p.token.clone());
        let afirmacao = jwt::assinar(
            &Json::objeto()
                .com("iss", p.cliente.as_str())
                .com("sub", p.cliente.as_str())
                .com("aud", audiencia.as_str())
                .com("iat", agora)
                .com("exp", agora + 300)
                .com("jti", aleatorio::identificador(24)?),
            &self.interno.chave,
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
        let corpo = Json::objeto()
            .com("userId", s.usuario.as_str())
            .com("scoreGiven", nota.nota)
            .com("scoreMaximum", nota.maximo)
            .com("comment", nota.resumo.as_str())
            .com("activityProgress", "Completed")
            .com("gradingProgress", "FullyGraded")
            .com("timestamp", tempo::iso8601(tempo::agora()))
            .escrever();
        let mut tentativa = 0;
        loop {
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
                200..=299 => return Ok(()),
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
