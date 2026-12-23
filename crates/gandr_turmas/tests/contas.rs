//! As contas da plataforma de turmas pelo servidor de verdade (sem rede, pelo
//! `atender`): primeiro acesso do professor, entrar, sair, trocar a senha,
//! convite, link de senha nova e as recusas (CSRF, origem, senha errada,
//! limite de tentativas).

use gandr_turmas::banco::Banco;
use gandr_turmas::http::{Pedido, Resposta};
use gandr_turmas::json::Json;
use gandr_turmas::{contas, tempo, Config, Exercicios, InfoExercicio, Nota, Servidor};
use std::path::PathBuf;

const ENDERECO: &str = "https://turmas.exemplo.br";

struct SemExercicios;

impl Exercicios for SemExercicios {
    fn listar(&self) -> Vec<InfoExercicio> {
        Vec::new()
    }
    fn json_publico(&self, _id: &str) -> Option<String> {
        None
    }
    fn corrigir(&self, _id: &str, _codigo: &str, _aluno: &str) -> Result<Nota, String> {
        Err("sem exercícios".into())
    }
}

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("gandr-contas-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(p.join("editor")).unwrap();
    p
}

/// Sobe o servidor com um professor criado pelo terminal; devolve o código
/// do link de primeiro acesso.
fn montar(nome: &str) -> (Servidor, String) {
    let pasta = pasta(nome);
    let toml = format!(
        "[servidor]\nendereco = \"{ENDERECO}\"\neditor = \"editor\"\nentregas = \"entregas\"\ndados = \"dados\"\n"
    );
    let config = Config::de_texto(&toml, &pasta).unwrap();
    let link = {
        let b = Banco::abrir_dados(&config.dados).unwrap();
        contas::criar_professor(&b, ENDERECO, "Ana Lima", "Ana@Escola.br", tempo::agora()).unwrap()
    };
    assert!(link.starts_with("https://turmas.exemplo.br/editor/turmas.html#senha="));
    let codigo = link.rsplit_once('=').unwrap().1.to_string();
    (
        Servidor::novo(config, Box::new(SemExercicios)).silencioso(),
        codigo,
    )
}

struct Navegador {
    cookie: Option<String>,
    csrf: Option<String>,
}

impl Navegador {
    fn novo() -> Navegador {
        Navegador {
            cookie: None,
            csrf: None,
        }
    }

    fn pedir(
        &mut self,
        s: &Servidor,
        metodo: &str,
        rota: &str,
        corpo: Option<Json>,
    ) -> (u16, Json) {
        let (caminho, consulta) = rota.split_once('?').unwrap_or((rota, ""));
        let mut cabecalhos = vec![("origin".to_string(), ENDERECO.to_string())];
        if corpo.is_some() {
            cabecalhos.push(("content-type".into(), "application/json".into()));
        }
        if let Some(c) = &self.cookie {
            cabecalhos.push(("cookie".into(), c.clone()));
        }
        if let Some(t) = &self.csrf {
            cabecalhos.push(("x-gandr-csrf".into(), t.clone()));
        }
        let p = Pedido {
            metodo: metodo.into(),
            caminho: format!("/conta/api/{caminho}"),
            consulta: consulta.into(),
            cabecalhos,
            corpo: corpo.map(|j| j.escrever().into_bytes()).unwrap_or_default(),
            remoto: Some("203.0.113.7".into()),
        };
        let r = s.atender(&p);
        self.guardar(&r);
        (r.status, Json::ler(&r.corpo_texto()).unwrap_or(Json::Nulo))
    }

    fn guardar(&mut self, r: &Resposta) {
        if let Some(c) = r.cabecalho("Set-Cookie") {
            assert!(c.contains("HttpOnly") && c.contains("SameSite=Lax") && c.contains("Secure"));
            assert!(c.starts_with("__Host-gandr="));
            let par = c.split(';').next().unwrap().to_string();
            self.cookie = (!par.ends_with('=')).then_some(par);
            if self.cookie.is_none() {
                self.csrf = None;
            }
        }
        if let Some(t) = Json::ler(&r.corpo_texto())
            .ok()
            .and_then(|j| j.obter("csrf").and_then(|x| x.texto()).map(String::from))
        {
            self.csrf = Some(t);
        }
    }
}

fn obj(pares: &[(&str, &str)]) -> Json {
    pares.iter().fold(Json::objeto(), |j, (k, v)| j.com(k, *v))
}

fn texto(j: &Json, caminho: &[&str]) -> String {
    let mut x = j;
    for k in caminho {
        x = x.obter(k).unwrap_or(&Json::Nulo);
    }
    x.texto().unwrap_or_default().to_string()
}

#[test]
fn primeiro_acesso_entrar_trocar_a_senha_e_sair() {
    let (s, codigo) = montar("primeiro");
    let mut nav = Navegador::novo();

    let (st, _) = nav.pedir(&s, "GET", "eu", None);
    assert_eq!(st, 401);

    let (st, j) = nav.pedir(&s, "GET", &format!("senha/link?codigo={codigo}"), None);
    assert_eq!(st, 200);
    assert_eq!(texto(&j, &["email"]), "ana@escola.br");
    assert_eq!(texto(&j, &["motivo"]), "primeiro");

    let (st, j) = nav.pedir(
        &s,
        "POST",
        "senha/link",
        Some(obj(&[("codigo", &codigo), ("senha", "curta")])),
    );
    assert_eq!(st, 400, "{}", j.escrever());

    let (st, j) = nav.pedir(
        &s,
        "POST",
        "senha/link",
        Some(obj(&[("codigo", &codigo), ("senha", "laranja azul 42")])),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(texto(&j, &["conta", "papel"]), "professor");
    assert!(nav.cookie.is_some());

    // o link vale uma vez
    let (st, _) = nav.pedir(
        &s,
        "POST",
        "senha/link",
        Some(obj(&[("codigo", &codigo), ("senha", "outra senha boa")])),
    );
    assert_eq!(st, 404);

    let (st, j) = nav.pedir(&s, "GET", "eu", None);
    assert_eq!(st, 200);
    assert_eq!(texto(&j, &["conta", "nome"]), "Ana Lima");

    let (st, j) = nav.pedir(&s, "GET", "turmas", None);
    assert_eq!(st, 200);
    assert_eq!(
        j.obter("turmas").and_then(|t| t.lista()).map(|l| l.len()),
        Some(0)
    );

    // sem o token anti-CSRF o POST com sessão é recusado
    let guardado = nav.csrf.take();
    let (st, _) = nav.pedir(
        &s,
        "POST",
        "senha",
        Some(obj(&[
            ("atual", "laranja azul 42"),
            ("nova", "pera verde 77"),
        ])),
    );
    assert_eq!(st, 403);
    nav.csrf = guardado;

    let (st, j) = nav.pedir(
        &s,
        "POST",
        "senha",
        Some(obj(&[
            ("atual", "errada errada"),
            ("nova", "pera verde 77"),
        ])),
    );
    assert_eq!(st, 400, "{}", j.escrever());
    let (st, _) = nav.pedir(
        &s,
        "POST",
        "senha",
        Some(obj(&[
            ("atual", "laranja azul 42"),
            ("nova", "pera verde 77"),
        ])),
    );
    assert_eq!(st, 200);
    // a sessão que trocou a senha continua aberta
    assert_eq!(nav.pedir(&s, "GET", "eu", None).0, 200);

    let (st, _) = nav.pedir(&s, "POST", "sair", Some(Json::objeto()));
    assert_eq!(st, 200);
    assert!(nav.cookie.is_none());
    assert_eq!(nav.pedir(&s, "GET", "eu", None).0, 401);

    let mut outro = Navegador::novo();
    let (st, j) = outro.pedir(
        &s,
        "POST",
        "entrar",
        Some(obj(&[
            ("email", "ana@escola.br"),
            ("senha", "laranja azul 42"),
        ])),
    );
    assert_eq!(st, 401);
    assert_eq!(texto(&j, &["erro"]), "E-mail ou senha incorretos.");
    let (st, _) = outro.pedir(
        &s,
        "POST",
        "entrar",
        Some(obj(&[
            ("email", " ANA@escola.br "),
            ("senha", "pera verde 77"),
        ])),
    );
    assert_eq!(st, 200);
}

#[test]
fn convite_cria_conta_e_vale_uma_vez() {
    let (s, codigo) = montar("convite");
    let mut prof = Navegador::novo();
    prof.pedir(
        &s,
        "POST",
        "senha/link",
        Some(obj(&[("codigo", &codigo), ("senha", "laranja azul 42")])),
    );
    let (st, j) = prof.pedir(&s, "POST", "convites", Some(obj(&[("papel", "professor")])));
    assert_eq!(st, 200, "{}", j.escrever());
    let link = texto(&j, &["link"]);
    assert!(link.starts_with("https://turmas.exemplo.br/editor/turmas.html#convite="));
    let convite = link.rsplit_once('=').unwrap().1.to_string();
    let (_, j) = prof.pedir(&s, "GET", "convites", None);
    assert_eq!(
        j.obter("convites").and_then(|c| c.lista()).map(|l| l.len()),
        Some(1)
    );

    let mut novo = Navegador::novo();
    let (st, j) = novo.pedir(&s, "GET", &format!("convite?codigo={convite}"), None);
    assert_eq!(st, 200);
    assert_eq!(texto(&j, &["convidado_por"]), "Ana Lima");

    // e-mail que já tem conta
    let (st, _) = novo.pedir(
        &s,
        "POST",
        "convite/aceitar",
        Some(
            obj(&[
                ("codigo", &convite),
                ("nome", "Bruno Reis"),
                ("email", "ana@escola.br"),
                ("senha", "melancia 2026"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 409);

    let (st, j) = novo.pedir(
        &s,
        "POST",
        "convite/aceitar",
        Some(
            obj(&[
                ("codigo", &convite),
                ("nome", "Bruno Reis"),
                ("email", "bruno@escola.br"),
                ("senha", "melancia 2026"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(texto(&j, &["conta", "email"]), "bruno@escola.br");

    let mut terceiro = Navegador::novo();
    let (st, _) = terceiro.pedir(&s, "GET", &format!("convite?codigo={convite}"), None);
    assert_eq!(st, 404);
}

#[test]
fn recusas_de_origem_tipo_e_tentativas() {
    let (s, codigo) = montar("recusas");
    let mut nav = Navegador::novo();
    nav.pedir(
        &s,
        "POST",
        "senha/link",
        Some(obj(&[("codigo", &codigo), ("senha", "laranja azul 42")])),
    );

    // outra origem
    let p = Pedido {
        metodo: "POST".into(),
        caminho: "/conta/api/entrar".into(),
        cabecalhos: vec![
            ("origin".into(), "https://outro.site".into()),
            ("content-type".into(), "application/json".into()),
        ],
        corpo: b"{}".to_vec(),
        ..Default::default()
    };
    assert_eq!(s.atender(&p).status, 403);
    // formulário em vez de JSON
    let p = Pedido {
        metodo: "POST".into(),
        caminho: "/conta/api/entrar".into(),
        cabecalhos: vec![(
            "content-type".into(),
            "application/x-www-form-urlencoded".into(),
        )],
        corpo: b"email=a&senha=b".to_vec(),
        ..Default::default()
    };
    let r = s.atender(&p);
    assert_eq!(r.status, 415);
    assert_eq!(r.cabecalho("X-Frame-Options"), Some("DENY"));

    let mut fora = Navegador::novo();
    for _ in 0..5 {
        let (st, _) = fora.pedir(
            &s,
            "POST",
            "entrar",
            Some(obj(&[
                ("email", "ana@escola.br"),
                ("senha", "chute errado"),
            ])),
        );
        assert_eq!(st, 401);
    }
    // a sexta, mesmo com a senha certa, espera
    let (st, _) = fora.pedir(
        &s,
        "POST",
        "entrar",
        Some(obj(&[
            ("email", "ana@escola.br"),
            ("senha", "laranja azul 42"),
        ])),
    );
    assert_eq!(st, 429);
    // e-mail sem conta dá o mesmo erro
    let (st, j) = fora.pedir(
        &s,
        "POST",
        "entrar",
        Some(obj(&[
            ("email", "ninguem@escola.br"),
            ("senha", "qualquer coisa"),
        ])),
    );
    assert_eq!(st, 401);
    assert_eq!(texto(&j, &["erro"]), "E-mail ou senha incorretos.");
}

#[test]
fn raiz_leva_para_a_tela_de_turmas() {
    let (s, _) = montar("raiz");
    let r = s.atender(&Pedido {
        metodo: "GET".into(),
        caminho: "/".into(),
        ..Default::default()
    });
    assert_eq!(r.status, 303);
    assert_eq!(r.cabecalho("Location"), Some("/editor/turmas.html"));
    let r = s.atender(&Pedido {
        metodo: "GET".into(),
        caminho: "/.well-known/jwks.json".into(),
        ..Default::default()
    });
    assert_eq!(r.status, 404, "o servidor não publica chave pública");
}

/// Na rede da sala (sem HTTPS), quem está no computador do servidor também
/// entra por `localhost`; com HTTPS, ou com outro `Host`, continua recusado.
#[test]
fn localhost_vale_so_no_servidor_sem_https() {
    let pedir = |endereco: &str, origem: &str, host: &str| {
        let toml = format!(
            "[servidor]\nendereco = \"{endereco}\"\neditor = \"editor\"\ndados = \"dados\"\n"
        );
        let config = Config::de_texto(&toml, &pasta("localhost")).unwrap();
        let s = Servidor::novo(config, Box::new(SemExercicios)).silencioso();
        s.atender(&Pedido {
            metodo: "POST".into(),
            caminho: "/conta/api/entrar".into(),
            cabecalhos: vec![
                ("origin".into(), origem.into()),
                ("host".into(), host.into()),
                ("content-type".into(), "application/json".into()),
            ],
            corpo: b"{}".to_vec(),
            ..Default::default()
        })
        .status
    };
    let rede = "http://192.168.0.7:8080";
    let local = "http://localhost:8080";
    assert_ne!(pedir(rede, rede, "192.168.0.7:8080"), 403);
    assert_ne!(pedir(rede, local, "localhost:8080"), 403);
    assert_eq!(pedir(rede, local, "192.168.0.7:8080"), 403);
    assert_eq!(pedir(rede, "http://localhost:3000", "localhost:8080"), 403);
    assert_eq!(pedir(rede, "http://outro.site", "outro.site"), 403);
    assert_eq!(
        pedir("https://turmas.exemplo.br", local, "localhost:8080"),
        403
    );
}
