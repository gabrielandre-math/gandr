//! Uma plataforma LTI 1.3 falsa (no próprio teste, sem internet) conversa
//! com o servidor da ferramenta: login OIDC, lançamento com id_token
//! assinado, entrega com nota de volta pelo Assignment and Grade Services,
//! Deep Linking e as recusas (nonce, aud, exp, implantação, state, chave).

use gandr_turmas::http::{self, Pedido, Resposta};
use gandr_turmas::json::Json;
use gandr_turmas::rsa::{ChavePrivada, ChavePublica};
use gandr_turmas::{jwt, tempo, Config, Exercicios, InfoExercicio, Nota, Servidor};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

const CLIENTE: &str = "cliente-gandr";
const IMPLANTACAO: &str = "implantacao-1";
const CLAIM: &str = "https://purl.imsglobal.org/spec/lti/claim/";

/// O corretor de mentira: nota 10 se a resposta escreve "olá", senão 4.
struct Corretor;

impl Exercicios for Corretor {
    fn listar(&self) -> Vec<InfoExercicio> {
        vec![
            InfoExercicio {
                id: "ola".into(),
                titulo: "Olá, mundo".into(),
            },
            InfoExercicio {
                id: "soma".into(),
                titulo: "Soma de dois números".into(),
            },
        ]
    }
    fn json_publico(&self, id: &str) -> Option<String> {
        self.listar().iter().find(|x| x.id == id).map(|x| {
            Json::objeto()
                .com("formato", "gandr-exercicio-1")
                .com("titulo", x.titulo.as_str())
                .escrever()
        })
    }
    fn corrigir(&self, _id: &str, codigo: &str, _aluno: &str) -> Result<Nota, String> {
        let nota = if codigo.contains("olá") { 10.0 } else { 4.0 };
        Ok(Nota {
            nota,
            maximo: 10.0,
            resumo: format!("{nota} de 10"),
        })
    }
}

struct Plataforma {
    endereco: String,
    emissor: String,
    chave: ChavePrivada,
    /// Corpos recebidos em /scores.
    notas: Arc<Mutex<Vec<(String, String)>>>,
    ferramenta: String,
    pasta: PathBuf,
}

fn chaves() -> &'static (ChavePrivada, ChavePrivada, ChavePrivada) {
    static C: OnceLock<(ChavePrivada, ChavePrivada, ChavePrivada)> = OnceLock::new();
    C.get_or_init(|| {
        (
            ChavePrivada::gerar(1024, "plataforma-1").unwrap(),
            ChavePrivada::gerar(1024, "ferramenta-1").unwrap(),
            ChavePrivada::gerar(1024, "intrusa").unwrap(),
        )
    })
}

fn texto<'a>(j: &'a Json, k: &str) -> &'a str {
    j.obter(k).and_then(|x| x.texto()).unwrap_or("")
}

fn atender_plataforma(p: &Pedido, plat: &Arc<Mutex<Option<Arc<Plataforma>>>>) -> Resposta {
    let plat = plat.lock().unwrap().clone().unwrap();
    match (p.metodo.as_str(), p.caminho.as_str()) {
        ("GET", "/jwks") => Resposta::json(
            200,
            Json::objeto()
                .com("keys", vec![plat.chave.publica.jwk()])
                .escrever(),
        ),
        ("POST", "/token") => {
            // confere a afirmação da ferramenta com o JWKS publicado por ela
            let r = http::requisitar(
                "GET",
                &format!("{}/.well-known/jwks.json", plat.ferramenta),
                &[],
                &[],
            )
            .unwrap();
            let jwks = Json::ler(&r.corpo_texto()).unwrap();
            let chaves: Vec<ChavePublica> = jwks
                .obter("keys")
                .and_then(|k| k.lista())
                .unwrap()
                .iter()
                .map(|k| ChavePublica::de_jwk(k).unwrap())
                .collect();
            let afirmacao = p.parametro("client_assertion").unwrap_or_default();
            let ok = p.parametro("grant_type").as_deref() == Some("client_credentials")
                && p.parametro("client_assertion_type").as_deref()
                    == Some("urn:ietf:params:oauth:client-assertion-type:jwt-bearer")
                && p.parametro("scope").as_deref()
                    == Some("https://purl.imsglobal.org/spec/lti-ags/scope/score");
            match jwt::conferir(&afirmacao, &chaves) {
                Ok(t)
                    if ok
                        && texto(&t.declaracoes, "iss") == CLIENTE
                        && texto(&t.declaracoes, "sub") == CLIENTE
                        && texto(&t.declaracoes, "aud") == format!("{}/token", plat.endereco)
                        && !texto(&t.declaracoes, "jti").is_empty() =>
                {
                    Resposta::json(
                        200,
                        r#"{"access_token":"tok-123","token_type":"Bearer","expires_in":3600}"#,
                    )
                }
                _ => Resposta::json(400, r#"{"error":"invalid_client"}"#),
            }
        }
        ("POST", "/curso/7/linhas/3/scores") => {
            if p.cabecalho("authorization") != Some("Bearer tok-123")
                || p.cabecalho("content-type") != Some("application/vnd.ims.lis.v1.score+json")
            {
                return Resposta::texto(401, "sem token");
            }
            let corpo = String::from_utf8_lossy(&p.corpo).to_string();
            let mut notas = plat.notas.lock().unwrap();
            // como o Moodle: recusa uma nota com o segundo igual ou anterior ao
            // da última nota do mesmo aluno
            let campo = |c: &str, k: &str| {
                Json::ler(c)
                    .ok()
                    .and_then(|j| j.obter(k).and_then(|x| x.texto()).map(str::to_string))
                    .unwrap_or_default()
            };
            let (aluno, quando) = (campo(&corpo, "userId"), campo(&corpo, "timestamp"));
            if notas
                .iter()
                .any(|(_, c)| campo(c, "userId") == aluno && campo(c, "timestamp") >= quando)
            {
                return Resposta::texto(409, "Refusing score with an earlier timestamp");
            }
            notas.push((p.consulta.clone(), corpo));
            Resposta::json(200, "{}")
        }
        _ => Resposta::texto(404, "nada aqui"),
    }
}

fn servir(ouvinte: TcpListener, f: impl Fn(&Pedido) -> Resposta + Send + Sync + 'static) {
    let f = Arc::new(f);
    std::thread::spawn(move || {
        for c in ouvinte.incoming() {
            let Ok(mut c) = c else { continue };
            let f = f.clone();
            std::thread::spawn(move || {
                if let Ok(p) = http::ler_pedido(&mut c) {
                    let _ = http::escrever_resposta(&mut c, &f(&p));
                }
            });
        }
    });
}

/// Sobe a plataforma falsa e a ferramenta; `ajuste` muda o lti.toml.
fn montar(nome: &str, ajuste: &str) -> Arc<Plataforma> {
    let (chave_plat, chave_ferr, _) = chaves();
    let pasta = std::env::temp_dir().join(format!("gandr-lti-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(pasta.join("editor")).unwrap();
    std::fs::write(pasta.join("editor/index.html"), "<p>editor</p>").unwrap();
    std::fs::write(pasta.join("ferramenta.json"), chave_ferr.jwk().escrever()).unwrap();
    let ouvinte_plat = TcpListener::bind("127.0.0.1:0").unwrap();
    let ouvinte_ferr = TcpListener::bind("127.0.0.1:0").unwrap();
    let endereco = format!("http://{}", ouvinte_plat.local_addr().unwrap());
    let ferramenta = format!("http://{}", ouvinte_ferr.local_addr().unwrap());
    let toml = format!(
        r#"
[ferramenta]
endereco = "{ferramenta}"
chave = "ferramenta.json"
editor = "editor"
entregas = "entregas"

[[plataforma]]
nome = "Moodle falso"
emissor = "{endereco}"
cliente = "{CLIENTE}"
implantacoes = ["{IMPLANTACAO}"]
autorizacao = "{endereco}/autorizar"
token = "{endereco}/token"
jwks = "{endereco}/jwks"
{ajuste}
[[exercicio]]
id = "ola"
arquivo = "ola/exercicio.toml"

[[exercicio]]
id = "soma"
arquivo = "soma/exercicio.toml"
"#
    );
    let config = Config::de_texto(&toml, &pasta).unwrap();
    let arquivo = config.chave.clone().unwrap();
    let chave =
        ChavePrivada::de_jwk(&Json::ler(&std::fs::read_to_string(&arquivo).unwrap()).unwrap())
            .unwrap();
    let servidor = Servidor::novo(config, Some(chave), Box::new(Corretor)).silencioso();
    std::thread::spawn(move || servidor.escutar(ouvinte_ferr));
    let plat = Arc::new(Plataforma {
        endereco: endereco.clone(),
        emissor: endereco,
        chave: chave_plat.clone(),
        notas: Arc::new(Mutex::new(Vec::new())),
        ferramenta,
        pasta,
    });
    let celula = Arc::new(Mutex::new(Some(plat.clone())));
    servir(ouvinte_plat, move |p| atender_plataforma(p, &celula));
    plat
}

struct Login {
    state: String,
    nonce: String,
    cookie: String,
}

fn parametros_de(url: &str) -> Vec<(String, String)> {
    http::ler_formulario(url.split_once('?').map(|x| x.1).unwrap_or(""))
}

fn valor(pares: &[(String, String)], k: &str) -> String {
    pares
        .iter()
        .find(|(a, _)| a == k)
        .map(|(_, b)| b.clone())
        .unwrap_or_default()
}

fn login(plat: &Plataforma) -> Login {
    let consulta = http::formulario(&[
        ("iss", plat.emissor.as_str()),
        ("login_hint", "usuario-42"),
        (
            "target_link_uri",
            &format!("{}/lti/lancar", plat.ferramenta),
        ),
        ("lti_message_hint", "dica-7"),
        ("client_id", CLIENTE),
        ("lti_deployment_id", IMPLANTACAO),
    ]);
    let r = http::requisitar(
        "GET",
        &format!("{}/lti/login?{consulta}", plat.ferramenta),
        &[],
        &[],
    )
    .unwrap();
    assert_eq!(r.status, 302, "{}", r.corpo_texto());
    let destino = r.cabecalho("location").unwrap();
    assert!(destino.starts_with(&format!("{}/autorizar?", plat.endereco)));
    let p = parametros_de(destino);
    assert_eq!(valor(&p, "scope"), "openid");
    assert_eq!(valor(&p, "response_type"), "id_token");
    assert_eq!(valor(&p, "response_mode"), "form_post");
    assert_eq!(valor(&p, "prompt"), "none");
    assert_eq!(valor(&p, "client_id"), CLIENTE);
    assert_eq!(valor(&p, "login_hint"), "usuario-42");
    assert_eq!(valor(&p, "lti_message_hint"), "dica-7");
    assert_eq!(
        valor(&p, "redirect_uri"),
        format!("{}/lti/lancar", plat.ferramenta)
    );
    let state = valor(&p, "state");
    let cookie = r.cabecalho("set-cookie").unwrap().to_string();
    assert!(cookie.starts_with(&format!("gandr_lti_state={state};")));
    assert!(cookie.contains("SameSite=None") && cookie.contains("Secure"));
    Login {
        state,
        nonce: valor(&p, "nonce"),
        cookie: cookie.split(';').next().unwrap().to_string(),
    }
}

fn declaracoes(plat: &Plataforma, l: &Login, tipo: &str) -> Json {
    let agora = tempo::agora();
    let mut d = Json::objeto()
        .com("iss", plat.emissor.as_str())
        .com("aud", CLIENTE)
        .com("sub", "usuario-42")
        .com("iat", agora)
        .com("exp", agora + 300)
        .com("nonce", l.nonce.as_str())
        .com("name", "Ana Lima")
        .com(&format!("{CLAIM}deployment_id"), IMPLANTACAO)
        .com(&format!("{CLAIM}message_type"), tipo)
        .com(&format!("{CLAIM}version"), "1.3.0")
        .com(
            &format!("{CLAIM}target_link_uri"),
            format!("{}/lti/lancar", plat.ferramenta),
        );
    if tipo == "LtiResourceLinkRequest" {
        d = d
            .com(
                &format!("{CLAIM}resource_link"),
                Json::objeto().com("id", "atividade-1"),
            )
            .com(
                &format!("{CLAIM}custom"),
                Json::objeto().com("exercicio", "ola"),
            )
            .com(
                "https://purl.imsglobal.org/spec/lti-ags/claim/endpoint",
                Json::objeto()
                    .com(
                        "scope",
                        vec![Json::from(
                            "https://purl.imsglobal.org/spec/lti-ags/scope/score",
                        )],
                    )
                    .com(
                        "lineitem",
                        format!("{}/curso/7/linhas/3?type_id=1", plat.endereco),
                    ),
            );
    } else {
        d = d.com(
            "https://purl.imsglobal.org/spec/lti-dl/claim/deep_linking_settings",
            Json::objeto()
                .com(
                    "deep_link_return_url",
                    format!("{}/retorno-dl", plat.endereco),
                )
                .com("accept_types", vec![Json::from("ltiResourceLink")])
                .com("data", "contexto-opaco"),
        );
    }
    d
}

fn lancar(plat: &Plataforma, l: &Login, id_token: &str) -> Resposta {
    let corpo = http::formulario(&[("id_token", id_token), ("state", l.state.as_str())]);
    http::requisitar(
        "POST",
        &format!("{}/lti/lancar", plat.ferramenta),
        &[
            ("Content-Type", "application/x-www-form-urlencoded"),
            ("Cookie", l.cookie.as_str()),
        ],
        corpo.as_bytes(),
    )
    .unwrap()
}

#[test]
fn lancamento_entrega_e_nota_de_volta() {
    let plat = montar("lancamento", "");
    // a página inicial e o JWKS da ferramenta
    let r = http::requisitar("GET", &format!("{}/lti", plat.ferramenta), &[], &[]).unwrap();
    assert!(r.corpo_texto().contains("/lti/login"));
    let l = login(&plat);
    let token = jwt::assinar(
        &declaracoes(&plat, &l, "LtiResourceLinkRequest"),
        &plat.chave,
    );
    let r = lancar(&plat, &l, &token);
    assert_eq!(r.status, 303, "{}", r.corpo_texto());
    let destino = r.cabecalho("location").unwrap().to_string();
    assert!(destino.starts_with(&format!("{}/editor/?exercicio=", plat.ferramenta)));
    let p = parametros_de(&destino);
    let sessao = valor(&p, "lti");
    assert_eq!(
        valor(&p, "exercicio"),
        format!("../lti/exercicio?sessao={sessao}")
    );
    // o editor e o exercício do lançamento
    let r = http::requisitar("GET", &destino, &[], &[]).unwrap();
    assert_eq!(r.corpo_texto(), "<p>editor</p>");
    let r = http::requisitar(
        "GET",
        &format!("{}/lti/exercicio?sessao={sessao}", plat.ferramenta),
        &[],
        &[],
    )
    .unwrap();
    assert!(r.corpo_texto().contains("\"titulo\":\"Olá, mundo\""));
    // a entrega: nota corrigida e enviada ao livro de notas
    let r = http::requisitar(
        "POST",
        &format!("{}/lti/entregar?sessao={sessao}", plat.ferramenta),
        &[("Content-Type", "text/plain; charset=utf-8")],
        "// exercício: Olá, mundo\n// aluno: Ana Lima\nescreva(\"olá\")\n".as_bytes(),
    )
    .unwrap();
    let j = Json::ler(&r.corpo_texto()).unwrap();
    assert_eq!(j.obter("nota").and_then(|x| x.numero()), Some(10.0));
    assert_eq!(
        j.obter("enviada").and_then(|x| x.logico()),
        Some(true),
        "{j:?}"
    );
    let notas = plat.notas.lock().unwrap().clone();
    assert_eq!(notas.len(), 1);
    assert_eq!(notas[0].0, "type_id=1");
    let n = Json::ler(&notas[0].1).unwrap();
    assert_eq!(texto(&n, "userId"), "usuario-42");
    assert_eq!(n.obter("scoreGiven").and_then(|x| x.numero()), Some(10.0));
    assert_eq!(n.obter("scoreMaximum").and_then(|x| x.numero()), Some(10.0));
    assert_eq!(texto(&n, "activityProgress"), "Completed");
    assert_eq!(texto(&n, "gradingProgress"), "FullyGraded");
    assert!(texto(&n, "timestamp").ends_with('Z'));
    // a cópia guardada para o professor (cabeçalho trocado pelo do servidor)
    let pasta = plat.pasta.join("entregas/ola");
    let arquivos: Vec<_> = std::fs::read_dir(&pasta).unwrap().flatten().collect();
    assert_eq!(arquivos.len(), 1);
    let nome = arquivos[0].file_name().to_string_lossy().to_string();
    assert!(
        nome.starts_with("ana-lima-") && nome.ends_with(".gandr"),
        "{nome}"
    );
    let guardado = std::fs::read_to_string(arquivos[0].path()).unwrap();
    assert_eq!(
        guardado,
        "// exercício: Olá, mundo\n// aluno: Ana Lima\nescreva(\"olá\")\n"
    );
    // segunda entrega usa o token guardado e manda outra nota
    let r = http::requisitar(
        "POST",
        &format!("{}/lti/entregar?sessao={sessao}", plat.ferramenta),
        &[],
        b"escreva(1)\n",
    )
    .unwrap();
    assert!(r.corpo_texto().contains("\"nota\":4"));
    // chegou no mesmo segundo da primeira: a plataforma (como o Moodle) recusa
    // um `timestamp` repetido, então ela vai com o segundo seguinte
    assert!(r.corpo_texto().contains("\"enviada\":true"));
    let notas = plat.notas.lock().unwrap().clone();
    assert_eq!(notas.len(), 2);
    let segunda = Json::ler(&notas[1].1).unwrap();
    assert!(texto(&segunda, "timestamp") > texto(&n, "timestamp"));
    // sessão inventada não entra
    let r = http::requisitar(
        "POST",
        &format!("{}/lti/entregar?sessao=inventada", plat.ferramenta),
        &[],
        b"x",
    )
    .unwrap();
    assert_eq!(r.status, 401);
    assert!(r.corpo_texto().contains("E2201"));
    let _ = std::fs::remove_dir_all(&plat.pasta);
}

#[test]
fn deep_linking_devolve_o_exercicio_escolhido() {
    let plat = montar("deep", "");
    let l = login(&plat);
    let token = jwt::assinar(
        &declaracoes(&plat, &l, "LtiDeepLinkingRequest"),
        &plat.chave,
    );
    let r = lancar(&plat, &l, &token);
    assert_eq!(r.status, 200, "{}", r.corpo_texto());
    let html = r.corpo_texto();
    assert!(html.contains("Soma de dois números") && html.contains("Olá, mundo"));
    let i = html.find("name=\"sessao\" value=\"").unwrap() + 21;
    let sessao = &html[i..i + html[i..].find('"').unwrap()];
    let corpo = http::formulario(&[("sessao", sessao), ("exercicio", "soma")]);
    let r = http::requisitar(
        "POST",
        &format!("{}/lti/escolher", plat.ferramenta),
        &[("Content-Type", "application/x-www-form-urlencoded")],
        corpo.as_bytes(),
    )
    .unwrap();
    let html = r.corpo_texto();
    assert!(html.contains(&format!("action=\"{}/retorno-dl\"", plat.endereco)));
    let i = html.find("name=\"JWT\" value=\"").unwrap() + 18;
    let resposta = &html[i..i + html[i..].find('"').unwrap()];
    let ferramenta = chaves().1.publica.clone();
    let t = jwt::conferir(resposta, &[ferramenta]).unwrap();
    let d = &t.declaracoes;
    assert_eq!(texto(d, "iss"), CLIENTE);
    assert_eq!(texto(d, "aud"), plat.emissor);
    assert_eq!(
        texto(d, &format!("{CLAIM}message_type")),
        "LtiDeepLinkingResponse"
    );
    assert_eq!(texto(d, &format!("{CLAIM}deployment_id")), IMPLANTACAO);
    assert_eq!(
        texto(d, "https://purl.imsglobal.org/spec/lti-dl/claim/data"),
        "contexto-opaco"
    );
    let itens = d
        .obter("https://purl.imsglobal.org/spec/lti-dl/claim/content_items")
        .and_then(|x| x.lista())
        .unwrap();
    assert_eq!(itens.len(), 1);
    assert_eq!(texto(&itens[0], "type"), "ltiResourceLink");
    assert_eq!(
        texto(itens[0].obter("custom").unwrap(), "exercicio"),
        "soma"
    );
    assert_eq!(
        texto(&itens[0], "url"),
        format!("{}/lti/lancar", plat.ferramenta)
    );
    // a escolha só vale uma vez
    let r = http::requisitar(
        "POST",
        &format!("{}/lti/escolher", plat.ferramenta),
        &[("Content-Type", "application/x-www-form-urlencoded")],
        corpo.as_bytes(),
    )
    .unwrap();
    assert_eq!(r.status, 401);
    let _ = std::fs::remove_dir_all(&plat.pasta);
}

fn recusado(plat: &Plataforma, mudar: impl Fn(&mut Json, &Login), chave: &ChavePrivada) -> String {
    let l = login(plat);
    let mut d = declaracoes(plat, &l, "LtiResourceLinkRequest");
    mudar(&mut d, &l);
    let r = lancar(plat, &l, &jwt::assinar(&d, chave));
    assert_eq!(r.status, 401, "{}", r.corpo_texto());
    let t = r.corpo_texto();
    assert!(t.contains("erro[E2201]"), "{t}");
    t
}

#[test]
fn lancamentos_recusados() {
    let plat = montar("recusas", "");
    let (chave, _, intrusa) = chaves();
    assert!(recusado(&plat, |d, _| d.inserir("nonce", "outro"), chave).contains("nonce"));
    assert!(recusado(&plat, |d, _| d.inserir("aud", "outro-cliente"), chave).contains("aud"));
    assert!(
        recusado(&plat, |d, _| d.inserir("exp", tempo::agora() - 3600), chave).contains("expirou")
    );
    assert!(recusado(
        &plat,
        |d, _| d.inserir(&format!("{CLAIM}deployment_id"), "implantacao-9"),
        chave
    )
    .contains("implantacao-9"));
    assert!(
        recusado(&plat, |d, _| d.inserir("iss", "https://outra.edu"), chave).contains("emissor")
    );
    assert!(recusado(
        &plat,
        |d, _| d.inserir(&format!("{CLAIM}version"), "1.1"),
        chave
    )
    .contains("versão"));
    // assinado por outra chave com o kid da plataforma
    let falsa = ChavePrivada {
        publica: ChavePublica {
            kid: Some("plataforma-1".into()),
            ..intrusa.publica.clone()
        },
        ..intrusa.clone()
    };
    assert!(recusado(&plat, |_, _| {}, &falsa).contains("assinatura"));
    // state usado duas vezes
    let l = login(&plat);
    let token = jwt::assinar(&declaracoes(&plat, &l, "LtiResourceLinkRequest"), chave);
    assert_eq!(lancar(&plat, &l, &token).status, 303);
    let r = lancar(&plat, &l, &token);
    assert_eq!(r.status, 401);
    assert!(r.corpo_texto().contains("já usado"));
    // cookie de outro login
    let l = login(&plat);
    let token = jwt::assinar(&declaracoes(&plat, &l, "LtiResourceLinkRequest"), chave);
    let outro = Login {
        cookie: "gandr_lti_state=outro".into(),
        state: l.state.clone(),
        nonce: l.nonce.clone(),
    };
    assert!(lancar(&plat, &outro, &token)
        .corpo_texto()
        .contains("navegador"));
    // login de plataforma desconhecida e alvo de outra ferramenta
    let r = http::requisitar(
        "GET",
        &format!(
            "{}/lti/login?iss=https%3A%2F%2Fdesconhecida.edu&login_hint=x&target_link_uri=x",
            plat.ferramenta
        ),
        &[],
        &[],
    )
    .unwrap();
    assert_eq!(r.status, 401);
    assert!(r.corpo_texto().contains("não está registrada"));
    let consulta = http::formulario(&[
        ("iss", plat.emissor.as_str()),
        ("login_hint", "x"),
        ("target_link_uri", "https://malicioso.example/lti"),
    ]);
    let r = http::requisitar(
        "GET",
        &format!("{}/lti/login?{consulta}", plat.ferramenta),
        &[],
        &[],
    )
    .unwrap();
    assert!(r.corpo_texto().contains("não é desta ferramenta"));
    let _ = std::fs::remove_dir_all(&plat.pasta);
}

#[test]
fn sem_coluna_de_nota_corrige_mas_nao_envia() {
    let plat = montar("semnota", "");
    let l = login(&plat);
    let mut d = declaracoes(&plat, &l, "LtiResourceLinkRequest");
    d.inserir(
        "https://purl.imsglobal.org/spec/lti-ags/claim/endpoint",
        Json::objeto(),
    );
    let r = lancar(&plat, &l, &jwt::assinar(&d, &plat.chave));
    let sessao = valor(&parametros_de(r.cabecalho("location").unwrap()), "lti");
    let r = http::requisitar(
        "POST",
        &format!("{}/lti/entregar?sessao={sessao}", plat.ferramenta),
        &[],
        "escreva(\"olá\")".as_bytes(),
    )
    .unwrap();
    let j = Json::ler(&r.corpo_texto()).unwrap();
    assert_eq!(j.obter("nota").and_then(|x| x.numero()), Some(10.0));
    assert_eq!(j.obter("enviada").and_then(|x| x.logico()), Some(false));
    assert!(texto(&j, "mensagem").contains("coluna de nota"));
    assert!(plat.notas.lock().unwrap().is_empty());
    let _ = std::fs::remove_dir_all(&plat.pasta);
}

#[test]
fn token_recusado_vira_erro_e2192() {
    // a plataforma espera outra audiência no JWT do token: o pedido falha
    let plat = montar("e2192", "audiencia_token = \"https://outra.audiencia\"\n");
    let l = login(&plat);
    let d = declaracoes(&plat, &l, "LtiResourceLinkRequest");
    let r = lancar(&plat, &l, &jwt::assinar(&d, &plat.chave));
    let sessao = valor(&parametros_de(r.cabecalho("location").unwrap()), "lti");
    let r = http::requisitar(
        "POST",
        &format!("{}/lti/entregar?sessao={sessao}", plat.ferramenta),
        &[],
        b"x",
    )
    .unwrap();
    let j = Json::ler(&r.corpo_texto()).unwrap();
    assert_eq!(j.obter("enviada").and_then(|x| x.logico()), Some(false));
    assert!(texto(&j, "mensagem").contains("erro[E2202]"), "{j:?}");
    assert!(texto(&j, "mensagem").contains("invalid_client"));
    let _ = std::fs::remove_dir_all(&plat.pasta);
}

#[test]
fn editor_nao_sai_da_pasta_e_canvas_json() {
    let plat = montar("editor", "");
    for rota in [
        "/editor/../ferramenta.json",
        "/editor/%2e%2e/ferramenta.json",
    ] {
        let r = http::requisitar("GET", &format!("{}{rota}", plat.ferramenta), &[], &[]).unwrap();
        assert_eq!(r.status, 404, "{rota}");
        assert!(!r.corpo_texto().contains("\"d\""));
    }
    let r = http::requisitar(
        "GET",
        &format!("{}/lti/canvas.json", plat.ferramenta),
        &[],
        &[],
    )
    .unwrap();
    let j = Json::ler(&r.corpo_texto()).unwrap();
    assert_eq!(
        texto(&j, "oidc_initiation_url"),
        format!("{}/lti/login", plat.ferramenta)
    );
    let r = http::requisitar(
        "GET",
        &format!("{}/.well-known/jwks.json", plat.ferramenta),
        &[],
        &[],
    )
    .unwrap();
    let t = r.corpo_texto();
    assert!(t.contains("\"kid\":\"ferramenta-1\"") && !t.contains("\"d\":"));
    let _ = std::fs::remove_dir_all(&plat.pasta);
}

/// Muda as declarações para outra pessoa da turma "Algoritmos I".
fn na_turma(mut d: Json, sub: &str, nome: &str, papel: &str, exercicio: &str) -> Json {
    d.inserir("sub", sub);
    d.inserir("name", nome);
    d.inserir(
        &format!("{CLAIM}roles"),
        vec![Json::from(format!(
            "http://purl.imsglobal.org/vocab/lis/v2/membership#{papel}"
        ))],
    );
    d.inserir(
        &format!("{CLAIM}context"),
        Json::objeto()
            .com("id", "curso-7")
            .com("title", "Algoritmos I"),
    );
    d.inserir(
        &format!("{CLAIM}custom"),
        Json::objeto().com("exercicio", exercicio),
    );
    d
}

/// Lança e devolve o destino do redirecionamento.
fn entrar(plat: &Plataforma, sub: &str, nome: &str, papel: &str, exercicio: &str) -> String {
    let l = login(plat);
    let d = na_turma(
        declaracoes(plat, &l, "LtiResourceLinkRequest"),
        sub,
        nome,
        papel,
        exercicio,
    );
    let r = lancar(plat, &l, &jwt::assinar(&d, &plat.chave));
    assert_eq!(r.status, 303, "{}", r.corpo_texto());
    r.cabecalho("location").unwrap().to_string()
}

fn chamar(metodo: &str, url: &str, auth: Option<&str>, corpo: &str) -> (u16, Json) {
    let cab: Vec<(&str, &str)> = auth.map(|a| vec![("Authorization", a)]).unwrap_or_default();
    let r = http::requisitar(metodo, url, &cab, corpo.as_bytes()).unwrap();
    let j = Json::ler(&r.corpo_texto()).unwrap_or(Json::Nulo);
    (r.status, j)
}

#[test]
fn painel_do_professor_dicas_e_prova() {
    let plat = montar("painel", "");
    let f = plat.ferramenta.clone();
    // o aluno entrega e erra
    let destino = entrar(&plat, "aluno-1", "Bruno Souza", "Learner", "ola");
    let aluno = valor(&parametros_de(&destino), "lti");
    let (s, _) = chamar(
        "POST",
        &format!("{f}/lti/entregar?sessao={aluno}"),
        None,
        "escreva(1)\n",
    );
    assert_eq!(s, 200);
    let (s, _) = chamar(
        "POST",
        &format!("{f}/lti/evento?sessao={aluno}"),
        None,
        r#"{"tipo":"erro","erro":"E3007","linha":2}"#,
    );
    assert_eq!(s, 200);
    // o professor cai no painel
    let destino = entrar(&plat, "prof-1", "Helena Prado", "Instructor", "ola");
    assert!(
        destino.starts_with(&format!("{f}/editor/painel.html?painel=")),
        "{destino}"
    );
    let painel = format!("Painel {}", valor(&parametros_de(&destino), "painel"));
    let api = |m: &str, rota: &str, corpo: &str| {
        chamar(m, &format!("{f}/painel/api/{rota}"), Some(&painel), corpo)
    };
    let (s, j) = api("GET", "inicio", "");
    assert_eq!(s, 200, "{}", j.escrever());
    assert!(j.escrever().contains("Algoritmos I"), "{}", j.escrever());
    let (_, j) = api("GET", "turma", "");
    assert!(j.escrever().contains("Bruno Souza"), "{}", j.escrever());
    let (_, j) = api("GET", "travas?exercicio=ola", "");
    assert!(
        j.escrever().contains("\"codigo\":\"E3007\""),
        "{}",
        j.escrever()
    );
    // a dica chega ao aluno uma vez
    let (s, j) = api(
        "POST",
        "dica",
        r#"{"exercicio":"ola","usuarios":["aluno-1"],"texto":"Confira o limite do laço."}"#,
    );
    assert_eq!(s, 200, "{}", j.escrever());
    let (_, j) = chamar("GET", &format!("{f}/lti/dicas?sessao={aluno}"), None, "");
    assert!(
        j.escrever().contains("Confira o limite"),
        "{}",
        j.escrever()
    );
    let (_, j) = chamar("GET", &format!("{f}/lti/dicas?sessao={aluno}"), None, "");
    assert!(
        !j.escrever().contains("Confira o limite"),
        "{}",
        j.escrever()
    );
    // o aluno não abre o painel, nem com a própria sessão
    let (s, _) = chamar(
        "GET",
        &format!("{f}/painel/api/turma"),
        Some(&format!("Painel {aluno}")),
        "",
    );
    assert_eq!(s, 403);
    let (s, _) = chamar("GET", &format!("{f}/painel/api/turma"), None, "");
    assert_eq!(s, 401);
    // a prova: duas questões, aberta agora
    let agora = tempo::agora();
    let corpo = format!(
        r#"{{"titulo":"Prova 1","inicio":{},"fim":{},"exercicios":["ola","soma"],"aleatoria":true,"bloquear_colar":true}}"#,
        agora - 10,
        agora + 600
    );
    let (s, j) = api("POST", "prova", &corpo);
    assert_eq!(s, 200, "{}", j.escrever());
    let atividade = texto(&j, "atividade").to_string();
    assert!(atividade.starts_with("prova:"));
    let destino = entrar(&plat, "aluno-1", "Bruno Souza", "Learner", &atividade);
    assert!(destino.contains("prova="), "{destino}");
    let sessao = valor(&parametros_de(&destino), "lti");
    let (_, j) = chamar("GET", &format!("{f}/lti/prova?sessao={sessao}"), None, "");
    assert_eq!(j.obter("ia").and_then(|x| x.logico()), Some(false));
    assert_eq!(
        j.obter("questoes").and_then(|x| x.lista()).map(|l| l.len()),
        Some(2)
    );
    let (s, _) = chamar(
        "GET",
        &format!("{f}/lti/exercicio?sessao={sessao}&questao=soma"),
        None,
        "",
    );
    assert_eq!(s, 200);
    let (s, _) = chamar(
        "GET",
        &format!("{f}/lti/exercicio?sessao={sessao}&questao=outra"),
        None,
        "",
    );
    assert_eq!(s, 404);
    // uma questão certa de duas: 5 no livro de notas
    let antes = plat.notas.lock().unwrap().len();
    let (s, j) = chamar(
        "POST",
        &format!("{f}/lti/entregar?sessao={sessao}&questao=ola"),
        None,
        "escreva(\"olá\")\n",
    );
    assert_eq!(s, 200, "{}", j.escrever());
    let notas = plat.notas.lock().unwrap().clone();
    assert_eq!(notas.len(), antes + 1);
    let n = Json::ler(&notas.last().unwrap().1).unwrap();
    assert_eq!(n.obter("scoreGiven").and_then(|x| x.numero()), Some(5.0));
    let (s, _) = chamar(
        "POST",
        &format!("{f}/lti/evento?sessao={sessao}&questao=ola"),
        None,
        r#"{"tipo":"colagem"}"#,
    );
    assert_eq!(s, 200);
    let (s, _) = chamar(
        "POST",
        &format!("{f}/lti/prova/terminar?sessao={sessao}"),
        None,
        "",
    );
    assert_eq!(s, 200);
    let (s, _) = chamar(
        "POST",
        &format!("{f}/lti/entregar?sessao={sessao}&questao=soma"),
        None,
        "escreva(1)\n",
    );
    assert_eq!(s, 403);
    // o relatório da prova
    let id = atividade.trim_start_matches("prova:");
    let r = http::requisitar(
        "GET",
        &format!("{f}/painel/api/prova/relatorio.csv?id={id}"),
        &[("Authorization", &painel)],
        &[],
    )
    .unwrap();
    assert_eq!(r.status, 200);
    let csv = r.corpo_texto();
    assert!(csv.contains("Bruno Souza"), "{csv}");
    let (_, j) = api("GET", &format!("prova?id={id}"), "");
    assert!(
        j.escrever().contains("tentou colar texto de fora 1 vez"),
        "{}",
        j.escrever()
    );
    let _ = std::fs::remove_dir_all(&plat.pasta);
}
