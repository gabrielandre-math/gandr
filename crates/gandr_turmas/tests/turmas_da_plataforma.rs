//! As turmas da plataforma pelo servidor de verdade (sem rede, pelo
//! `atender`): criar a turma, entrar pelo código, importar a lista de alunos,
//! convites de aluno e de professor, matrícula, link de senha, arquivar, a
//! chave do app e as recusas.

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
    let p = std::env::temp_dir().join(format!("gandr-turmas-plat-{nome}-{}", std::process::id()));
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
    remoto: String,
}

impl Navegador {
    fn novo() -> Navegador {
        Navegador {
            cookie: None,
            csrf: None,
            remoto: "203.0.113.7".into(),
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
            remoto: Some(self.remoto.clone()),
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

fn inteiro(j: &Json, caminho: &[&str]) -> i64 {
    let mut x = j;
    for k in caminho {
        x = x.obter(k).unwrap_or(&Json::Nulo);
    }
    x.inteiro().unwrap_or(-1)
}

fn codigo_do_link(link: &str) -> String {
    link.rsplit_once('=').unwrap().1.to_string()
}

/// A professora entra pelo link de primeiro acesso e cria a turma.
fn professora_com_turma(nome: &str) -> (Servidor, Navegador, String) {
    let (s, codigo) = montar(nome);
    let mut ana = Navegador::novo();
    let (st, _) = ana.pedir(
        &s,
        "POST",
        "senha/link",
        Some(obj(&[
            ("codigo", &codigo),
            ("senha", "uma senha longa da ana"),
        ])),
    );
    assert_eq!(st, 200);
    let (st, j) = ana.pedir(
        &s,
        "POST",
        "turmas",
        Some(obj(&[
            ("titulo", "  Algoritmos   1 "),
            ("disciplina", "Algoritmos e Estruturas de Dados"),
            ("periodo", "2027.1"),
        ])),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(texto(&j, &["titulo"]), "Algoritmos 1");
    let id = texto(&j, &["id"]);
    (s, ana, id)
}

fn painel(s: &Servidor, chave: &str, rota: &str) -> (u16, Json) {
    let p = Pedido {
        metodo: "GET".into(),
        caminho: format!("/painel/api/{rota}"),
        consulta: String::new(),
        cabecalhos: vec![("authorization".into(), format!("Bearer {chave}"))],
        corpo: Vec::new(),
        remoto: Some("203.0.113.7".into()),
    };
    let r = s.atender(&p);
    (r.status, Json::ler(&r.corpo_texto()).unwrap_or(Json::Nulo))
}

#[test]
fn aluno_cria_a_conta_pelo_codigo_e_entra_na_turma() {
    let (s, mut ana, id) = professora_com_turma("codigo");
    let (st, t) = ana.pedir(&s, "GET", &format!("turmas/{id}"), None);
    assert_eq!(st, 200);
    assert_eq!(texto(&t, &["papel"]), "professor");
    let codigo = texto(&t, &["codigo", "codigo"]);
    assert_eq!(codigo.len(), 6);
    assert!(texto(&t, &["codigo", "link"]).ends_with(&format!("#turma={codigo}")));

    // a tela de entrada mostra a turma, mesmo sem sessão e com o código minúsculo
    let mut bruno = Navegador::novo();
    let minusculo = format!("{}-{}", &codigo[..3], &codigo[3..]).to_lowercase();
    let (st, j) = bruno.pedir(&s, "GET", &format!("turma/codigo?codigo={minusculo}"), None);
    assert_eq!(st, 200);
    assert_eq!(texto(&j, &["turma", "titulo"]), "Algoritmos 1");
    assert_eq!(texto(&j, &["professor"]), "Ana Lima");

    let (st, j) = bruno.pedir(
        &s,
        "POST",
        "turma/criar-conta",
        Some(
            obj(&[
                ("codigo", &codigo),
                ("nome", "Bruno Rocha"),
                ("email", "bruno@aluno.br"),
                ("senha", "senha do bruno 123"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(texto(&j, &["conta", "papel"]), "aluno");
    let (st, j) = bruno.pedir(&s, "GET", "turmas", None);
    assert_eq!(st, 200);
    let l = j.obter("turmas").and_then(Json::lista).unwrap();
    assert_eq!(l.len(), 1);
    assert_eq!(texto(&l[0], &["papel"]), "aluno");

    // o aluno vê a turma sem a lista de colegas nem o código
    let (st, j) = bruno.pedir(&s, "GET", &format!("turmas/{id}"), None);
    assert_eq!(st, 200);
    assert!(j.obter("membros").is_none() && j.obter("codigo").is_none());
    let professores = j.obter("professores").and_then(Json::lista).unwrap();
    assert_eq!(professores[0].texto(), Some("Ana Lima"));
    assert_eq!(inteiro(&j, &["alunos"]), 1);

    // e não mexe nela
    let (st, _) = bruno.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/codigo"),
        Some(Json::objeto()),
    );
    assert_eq!(st, 403);
    let (st, _) = bruno.pedir(&s, "POST", "turmas", Some(obj(&[("titulo", "Minha")])));
    assert_eq!(st, 403);

    // a mesma pessoa de novo pelo código: e-mail já tem conta
    let mut outro = Navegador::novo();
    let (st, _) = outro.pedir(
        &s,
        "POST",
        "turma/criar-conta",
        Some(
            obj(&[
                ("codigo", &codigo),
                ("nome", "Bruno Rocha"),
                ("email", "BRUNO@aluno.br"),
                ("senha", "outra senha qualquer"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 409);

    // professor não entra como aluno pelo código
    let (st, _) = ana.pedir(
        &s,
        "POST",
        "turma/entrar",
        Some(obj(&[("codigo", &codigo)])),
    );
    assert_eq!(st, 403);

    // código desligado, trocado ou turma arquivada: não vale
    let (st, _) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/codigo/ativo"),
        Some(Json::objeto().com("ativo", false)),
    );
    assert_eq!(st, 200);
    let (st, _) = outro.pedir(&s, "GET", &format!("turma/codigo?codigo={codigo}"), None);
    assert_eq!(st, 404);
    let (st, j) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/codigo"),
        Some(Json::objeto().com("dias", 999)),
    );
    assert_eq!(st, 200);
    let novo = texto(&j, &["codigo"]);
    assert_eq!(j.obter("ativo").and_then(Json::logico), Some(true));
    assert!(inteiro(&j, &["expira"]) <= tempo::agora() + 180 * 86_400);
    let (st, _) = outro.pedir(&s, "GET", &format!("turma/codigo?codigo={novo}"), None);
    assert_eq!(st, 200);
    let (st, _) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/arquivar"),
        Some(Json::objeto().com("arquivada", true)),
    );
    assert_eq!(st, 200);
    let (st, _) = outro.pedir(&s, "GET", &format!("turma/codigo?codigo={novo}"), None);
    assert_eq!(st, 404);
    let (st, _) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/codigo"),
        Some(Json::objeto()),
    );
    assert_eq!(st, 409);
    let (_, j) = ana.pedir(&s, "GET", "turmas", None);
    let l = j.obter("turmas").and_then(Json::lista).unwrap();
    assert!(l[0].obter("arquivada").and_then(Json::inteiro).is_some());
}

#[test]
fn lista_de_alunos_convites_matricula_e_senha() {
    let (s, mut ana, id) = professora_com_turma("lista");
    // Bruno já tem conta de aluno (de outra turma)
    let (_, t) = ana.pedir(&s, "GET", &format!("turmas/{id}"), None);
    let codigo = texto(&t, &["codigo", "codigo"]);
    let mut bruno = Navegador::novo();
    let (st, _) = bruno.pedir(
        &s,
        "POST",
        "turma/criar-conta",
        Some(
            obj(&[
                ("codigo", &codigo),
                ("nome", "Bruno Rocha"),
                ("email", "bruno@aluno.br"),
                ("senha", "senha do bruno 123"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 200);
    let (st, _) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/alunos/remover"),
        Some(Json::objeto().com("conta", 2)),
    );
    assert_eq!(st, 200);

    let csv = "nome;email;matricula\n\
               Bruno Rocha;bruno@aluno.br;2027001\n\
               \"Souza, Carla\";carla@aluno.br;2027002\n\
               Davi;sem-arroba;3\n\
               Ana Lima;ana@escola.br;\n";
    let (st, j) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/alunos/importar"),
        Some(obj(&[("csv", csv)])),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    let pessoas = j.obter("pessoas").and_then(Json::lista).unwrap();
    let erros = j.obter("erros").and_then(Json::lista).unwrap();
    assert_eq!(pessoas.len(), 2);
    assert_eq!(texto(&pessoas[0], &["situacao"]), "entrou");
    assert_eq!(texto(&pessoas[1], &["situacao"]), "convite");
    assert_eq!(erros.len(), 2, "{}", j.escrever());
    let link = texto(&pessoas[1], &["link"]);
    assert!(link.contains("#convite="));
    let convite = codigo_do_link(&link);

    // o convite é da turma e do e-mail da lista
    let mut carla = Navegador::novo();
    let (st, j) = carla.pedir(&s, "GET", &format!("convite?codigo={convite}"), None);
    assert_eq!(st, 200);
    assert_eq!(texto(&j, &["turma_titulo"]), "Algoritmos 1");
    assert_eq!(texto(&j, &["email"]), "carla@aluno.br");
    assert!(j.obter("matricula").is_none());
    let aceitar = |email: &str| {
        obj(&[
            ("codigo", &convite),
            ("nome", "Carla Souza"),
            ("email", email),
            ("senha", "senha da carla 456"),
        ])
        .com("aceito", true)
    };
    let (st, _) = carla.pedir(
        &s,
        "POST",
        "convite/aceitar",
        Some(aceitar("outra@aluno.br")),
    );
    assert_eq!(st, 409);
    let (st, _) = carla.pedir(
        &s,
        "POST",
        "convite/aceitar",
        Some(aceitar("carla@aluno.br")),
    );
    assert_eq!(st, 200);
    let (st, j) = carla.pedir(&s, "GET", &format!("turmas/{id}"), None);
    assert_eq!(st, 200);
    assert_eq!(texto(&j, &["papel"]), "aluno");
    assert_eq!(texto(&j, &["matricula"]), "2027002");
    // o convite não serve duas vezes
    let (st, _) = carla.pedir(
        &s,
        "POST",
        "convite/usar",
        Some(obj(&[("codigo", &convite)])),
    );
    assert_eq!(st, 409);

    // a lista do professor: Ana, Bruno e Carla, com as matrículas
    let (_, t) = ana.pedir(&s, "GET", &format!("turmas/{id}"), None);
    let membros = t.obter("membros").and_then(Json::lista).unwrap();
    assert_eq!(membros.len(), 3);
    assert_eq!(texto(&membros[0], &["papel"]), "professor");
    assert_eq!(texto(&membros[1], &["matricula"]), "2027001");
    let carla_id = inteiro(&membros[2], &["conta"]);

    let (st, _) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/alunos/matricula"),
        Some(
            Json::objeto()
                .com("conta", carla_id)
                .com("matricula", " 2027-099 "),
        ),
    );
    assert_eq!(st, 200);

    // link de senha nova para a aluna da turma; não para a professora
    let (st, j) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/alunos/senha"),
        Some(Json::objeto().com("conta", carla_id)),
    );
    assert_eq!(st, 200);
    assert!(texto(&j, &["link"]).contains("#senha="));
    let (st, _) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/alunos/senha"),
        Some(Json::objeto().com("conta", 1)),
    );
    assert_eq!(st, 404);
    let mut nova = Navegador::novo();
    let (st, _) = nova.pedir(
        &s,
        "POST",
        "senha/link",
        Some(obj(&[
            ("codigo", &codigo_do_link(&texto(&j, &["link"]))),
            ("senha", "a senha nova da carla"),
        ])),
    );
    assert_eq!(st, 200);
    let (st, j) = nova.pedir(&s, "GET", &format!("turmas/{id}"), None);
    assert_eq!(st, 200);
    assert_eq!(texto(&j, &["matricula"]), "2027-099");

    // quem não está na turma não a vê
    let mut fora = Navegador::novo();
    let (st, _) = fora.pedir(
        &s,
        "POST",
        "turma/criar-conta",
        Some(
            obj(&[
                ("codigo", &codigo),
                ("nome", "Eva Prado"),
                ("email", "eva@aluno.br"),
                ("senha", "senha da eva 789"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 200);
    let (_, t) = ana.pedir(&s, "GET", &format!("turmas/{id}"), None);
    let eva = t
        .obter("membros")
        .and_then(Json::lista)
        .unwrap()
        .iter()
        .find(|m| texto(m, &["nome"]) == "Eva Prado")
        .map(|m| inteiro(m, &["conta"]))
        .unwrap();
    let (st, _) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/alunos/remover"),
        Some(Json::objeto().com("conta", eva)),
    );
    assert_eq!(st, 200);
    let (st, _) = fora.pedir(&s, "GET", &format!("turmas/{id}"), None);
    assert_eq!(st, 404);
}

#[test]
fn segundo_professor_e_chave_do_app() {
    let (s, mut ana, id) = professora_com_turma("professor");
    let (st, j) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/convite-professor"),
        Some(Json::objeto()),
    );
    assert_eq!(st, 200);
    let convite = codigo_do_link(&texto(&j, &["link"]));

    let mut caio = Navegador::novo();
    let (st, j) = caio.pedir(
        &s,
        "POST",
        "convite/aceitar",
        Some(
            obj(&[
                ("codigo", &convite),
                ("nome", "Caio Neves"),
                ("email", "caio@escola.br"),
                ("senha", "senha do caio 321"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(texto(&j, &["conta", "papel"]), "professor");
    let (st, j) = caio.pedir(&s, "GET", &format!("turmas/{id}"), None);
    assert_eq!(st, 200);
    assert_eq!(texto(&j, &["papel"]), "professor");

    // um aluno não usa convite de professor
    let (_, t) = ana.pedir(&s, "GET", &format!("turmas/{id}"), None);
    let codigo = texto(&t, &["codigo", "codigo"]);
    let mut bruno = Navegador::novo();
    bruno.pedir(
        &s,
        "POST",
        "turma/criar-conta",
        Some(
            obj(&[
                ("codigo", &codigo),
                ("nome", "Bruno Rocha"),
                ("email", "bruno@aluno.br"),
                ("senha", "senha do bruno 123"),
            ])
            .com("aceito", true),
        ),
    );
    let (_, j) = ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/convite-professor"),
        Some(Json::objeto()),
    );
    let outro = codigo_do_link(&texto(&j, &["link"]));
    let (st, _) = bruno.pedir(&s, "POST", "convite/usar", Some(obj(&[("codigo", &outro)])));
    assert_eq!(st, 409);

    // a chave do app abre o painel desta turma
    let (st, j) = caio.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/chave-app"),
        Some(Json::objeto()),
    );
    assert_eq!(st, 200);
    let chave = texto(&j, &["chave"]);
    assert!(chave.starts_with("gandr_"));
    let (st, j) = painel(&s, &chave, "turma");
    assert_eq!(st, 200, "{}", j.escrever());
    let (_, t) = caio.pedir(&s, "GET", &format!("turmas/{id}"), None);
    let chaves = t.obter("chaves").and_then(Json::lista).unwrap();
    assert_eq!(chaves.len(), 1);
    let id_chave = texto(&chaves[0], &["id"]);
    assert_eq!(id_chave.len(), 12);

    // arquivada, a chave para de valer; desarquivada, volta
    ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/arquivar"),
        Some(Json::objeto().com("arquivada", true)),
    );
    let (st, _) = painel(&s, &chave, "turma");
    assert_eq!(st, 401);
    ana.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/arquivar"),
        Some(Json::objeto().com("arquivada", false)),
    );
    let (st, _) = painel(&s, &chave, "turma");
    assert_eq!(st, 200);

    // apagada, acabou
    let (st, _) = caio.pedir(
        &s,
        "POST",
        &format!("turmas/{id}/chave-app/apagar"),
        Some(obj(&[("id", &id_chave)])),
    );
    assert_eq!(st, 200);
    let (st, _) = painel(&s, &chave, "turma");
    assert_eq!(st, 401);
}

#[test]
fn codigo_errado_demais_bloqueia_a_rede() {
    let (s, _, _) = professora_com_turma("bloqueio");
    let mut nav = Navegador::novo();
    nav.remoto = "198.51.100.9".into();
    for _ in 0..30 {
        let (st, _) = nav.pedir(&s, "GET", "turma/codigo?codigo=ZZZZZZ", None);
        assert_eq!(st, 404);
    }
    let (st, _) = nav.pedir(&s, "GET", "turma/codigo?codigo=ZZZZZZ", None);
    assert_eq!(st, 429);
    // outra rede segue livre
    let mut outro = Navegador::novo();
    let (st, _) = outro.pedir(&s, "GET", "turma/codigo?codigo=ZZZZZZ", None);
    assert_eq!(st, 404);
}
