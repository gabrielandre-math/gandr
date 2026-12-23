//! A fase de hospedar pelo servidor de verdade (sem rede, pelo `atender`):
//! e-mails em arquivo pela fila (convite, senha nova, aviso de prazo), o
//! pedido de senha nova pelo e-mail, `/saude`, os termos de uso no cadastro,
//! baixar e excluir os próprios dados, instituições separadas, o registro das
//! ações do professor e a cópia de segurança diária.

use gandr_turmas::banco::Banco;
use gandr_turmas::http::{Pedido, Resposta};
use gandr_turmas::json::Json;
use gandr_turmas::{contas, tempo, Config, Exercicios, InfoExercicio, Nota, Servidor};
use std::path::{Path, PathBuf};

const ENDERECO: &str = "https://turmas.exemplo.br";

/// Dois exercícios de mentira: a resposta com `certo` passa nos quatro casos
/// (dois públicos e dois ocultos); qualquer outra passa só no primeiro.
struct DoisExercicios;

impl Exercicios for DoisExercicios {
    fn listar(&self) -> Vec<InfoExercicio> {
        vec![
            InfoExercicio {
                id: "soma".into(),
                titulo: "Soma de dois números".into(),
            },
            InfoExercicio {
                id: "dobro".into(),
                titulo: "Dobro".into(),
            },
        ]
    }
    fn json_publico(&self, id: &str) -> Option<String> {
        self.listar().iter().find(|x| x.id == id).map(|x| {
            Json::objeto()
                .com("formato", "gandr-exercicio-1")
                .com("id", x.id.as_str())
                .com("titulo", x.titulo.as_str())
                .escrever()
        })
    }
    fn corrigir(&self, id: &str, codigo: &str, aluno: &str) -> Result<Nota, String> {
        self.corrigir_detalhado(id, codigo, aluno).map(|(n, _)| n)
    }
    fn corrigir_detalhado(
        &self,
        _id: &str,
        codigo: &str,
        _aluno: &str,
    ) -> Result<(Nota, Json), String> {
        let certo = codigo.contains("certo");
        let caso = |nome: &str, oculto: bool, passou: bool| {
            Json::objeto()
                .com("nome", nome)
                .com("oculto", oculto)
                .com("passou", passou)
                .com("entrada", "2 3")
                .com("esperado", "5")
                .com("obtido", if passou { "5" } else { "6" })
        };
        let detalhes = Json::objeto().com(
            "casos",
            Json::Lista(vec![
                caso("exemplo 1", false, true),
                caso("exemplo 2", false, certo),
                caso("oculto 1", true, certo),
                caso("oculto 2", true, certo),
            ]),
        );
        let nota = if certo { 4.0 } else { 1.0 };
        Ok((
            Nota {
                nota,
                maximo: 4.0,
                resumo: format!("{nota} de 4 casos"),
            },
            detalhes,
        ))
    }
}

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("gandr-turmas-hosp-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(p.join("editor")).unwrap();
    p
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

    /// Um pedido com o corpo em bytes e o tipo dado.
    fn bruto(
        &mut self,
        s: &Servidor,
        metodo: &str,
        rota: &str,
        corpo: Option<(&str, Vec<u8>)>,
    ) -> (u16, Json) {
        let (caminho, consulta) = rota.split_once('?').unwrap_or((rota, ""));
        let mut cabecalhos = vec![("origin".to_string(), ENDERECO.to_string())];
        let mut bytes = Vec::new();
        if let Some((tipo, b)) = corpo {
            cabecalhos.push(("content-type".into(), tipo.into()));
            bytes = b;
        }
        if let Some(c) = &self.cookie {
            cabecalhos.push(("cookie".into(), c.clone()));
        }
        if let Some(t) = &self.csrf {
            cabecalhos.push(("x-gandr-csrf".into(), t.clone()));
        }
        let p = Pedido {
            metodo: metodo.into(),
            caminho: format!("/{caminho}"),
            consulta: consulta.into(),
            cabecalhos,
            corpo: bytes,
            remoto: Some("203.0.113.7".into()),
        };
        let r = s.atender(&p);
        self.guardar(&r);
        (r.status, Json::ler(&r.corpo_texto()).unwrap_or(Json::Nulo))
    }

    /// Um pedido à API das contas.
    fn conta(
        &mut self,
        s: &Servidor,
        metodo: &str,
        rota: &str,
        corpo: Option<Json>,
    ) -> (u16, Json) {
        let corpo = corpo.map(|j| ("application/json", j.escrever().into_bytes()));
        self.bruto(s, metodo, &format!("conta/api/{rota}"), corpo)
    }

    /// Um pedido com corpo JSON a qualquer rota.
    fn bruto_json(&mut self, s: &Servidor, metodo: &str, rota: &str, corpo: Json) -> (u16, Json) {
        let corpo = Some(("application/json", corpo.escrever().into_bytes()));
        self.bruto(s, metodo, rota, corpo)
    }

    /// Entrega um código na atividade (`questao` na prova).
    fn entregar(&mut self, s: &Servidor, atividade: i64, extra: &str, codigo: &str) -> (u16, Json) {
        self.bruto(
            s,
            "POST",
            &format!("atividade/api/entregar?atividade={atividade}{extra}"),
            Some(("text/plain; charset=utf-8", codigo.as_bytes().to_vec())),
        )
    }

    /// Um `GET` que devolve a resposta inteira (para os arquivos).
    fn baixar(&mut self, s: &Servidor, rota: &str) -> Resposta {
        let (caminho, consulta) = rota.split_once('?').unwrap_or((rota, ""));
        let mut cabecalhos = vec![("origin".to_string(), ENDERECO.to_string())];
        if let Some(c) = &self.cookie {
            cabecalhos.push(("cookie".into(), c.clone()));
        }
        s.atender(&Pedido {
            metodo: "GET".into(),
            caminho: format!("/{caminho}"),
            consulta: consulta.into(),
            cabecalhos,
            corpo: Vec::new(),
            remoto: Some("203.0.113.7".into()),
        })
    }

    fn guardar(&mut self, r: &Resposta) {
        if let Some(c) = r.cabecalho("Set-Cookie") {
            let par = c.split(';').next().unwrap().to_string();
            self.cookie = (!par.ends_with('=')).then_some(par);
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

fn valor<'a>(j: &'a Json, caminho: &[&str]) -> &'a Json {
    caminho
        .iter()
        .fold(j, |x, k| x.obter(k).unwrap_or(&Json::Nulo))
}

fn texto(j: &Json, caminho: &[&str]) -> String {
    valor(j, caminho).texto().unwrap_or_default().to_string()
}

fn inteiro(j: &Json, caminho: &[&str]) -> i64 {
    valor(j, caminho).inteiro().unwrap_or(-1)
}

fn codigo_do_link(link: &str) -> String {
    link.rsplit_once('=').unwrap().1.to_string()
}

/// O corpo em base64 do e-mail, de volta em texto.
fn base64(t: &str) -> String {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut bits, mut n, mut saida) = (0u32, 0, Vec::new());
    for c in t.bytes() {
        let Some(v) = A.iter().position(|&x| x == c) else {
            continue;
        };
        bits = (bits << 6) | v as u32;
        n += 6;
        if n >= 8 {
            n -= 8;
            saida.push((bits >> n) as u8);
        }
    }
    String::from_utf8(saida).unwrap().replace("\r\n", "\n")
}

/// Os e-mails gravados em `pasta` (modo arquivo): os cabeçalhos e o corpo
/// já em texto.
fn emails(pasta: &Path) -> Vec<String> {
    let Ok(d) = std::fs::read_dir(pasta) else {
        return Vec::new();
    };
    let mut v: Vec<String> = d
        .flatten()
        .map(|e| {
            let t = std::fs::read_to_string(e.path())
                .unwrap()
                .replace("\r\n", "\n");
            let (cabecalhos, corpo) = t.split_once("\n\n").unwrap();
            format!("{cabecalhos}\n\n{}", base64(corpo))
        })
        .collect();
    v.sort();
    v
}

fn link_no_email(texto: &str) -> String {
    texto
        .lines()
        .find(|l| l.starts_with(ENDERECO) && l.contains('#'))
        .unwrap_or_else(|| panic!("sem link no e-mail:\n{texto}"))
        .trim()
        .to_string()
}

/// O servidor com e-mail em arquivo e backup, a professora Ana com uma turma.
struct Cena {
    s: Servidor,
    pasta: PathBuf,
    ana: Navegador,
    turma: String,
    entrada: String,
}

fn cena(nome: &str, extra: &str) -> Cena {
    let pasta = pasta(nome);
    let toml = format!(
        "[servidor]\nendereco = \"{ENDERECO}\"\nnome = \"Turmas da Escola\"\neditor = \"editor\"\nentregas = \"entregas\"\ndados = \"dados\"\n\n[email]\nmodo = \"arquivo\"\npasta = \"saida\"\nremetente = \"Turmas <turmas@exemplo.br>\"\naviso_de_prazo_horas = 24\n\n[backup]\npasta = \"copias\"\nhora_utc = 0\nmanter = 3\n{extra}"
    );
    let config = Config::de_texto(&toml, &pasta).unwrap();
    let link = {
        let b = Banco::abrir_dados(&config.dados).unwrap();
        contas::criar_professor(&b, ENDERECO, "Ana Lima", "ana@escola.br", tempo::agora()).unwrap()
    };
    let s = Servidor::novo(config, Box::new(DoisExercicios)).silencioso();
    let mut ana = Navegador::novo();
    let (st, _) = ana.conta(
        &s,
        "POST",
        "senha/link",
        Some(obj(&[
            ("codigo", &codigo_do_link(&link)),
            ("senha", "uma senha longa da ana"),
        ])),
    );
    assert_eq!(st, 200);
    let (st, j) = ana.conta(
        &s,
        "POST",
        "turmas",
        Some(obj(&[("titulo", "Algoritmos 1")])),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    let turma = texto(&j, &["id"]);
    let (_, t) = ana.conta(&s, "GET", &format!("turmas/{turma}"), None);
    let entrada = texto(&t, &["codigo", "codigo"]);
    Cena {
        s,
        pasta,
        ana,
        turma,
        entrada,
    }
}

impl Cena {
    fn saida(&self) -> PathBuf {
        self.pasta.join("saida")
    }

    /// Roda as tarefas de fundo uma vez (avisos, fila de e-mails, backup).
    fn trabalhar(&self) -> Json {
        self.s.trabalhar(tempo::agora())
    }

    fn aluno(&self, nome: &str, email: &str, aceito: bool) -> (Navegador, u16, Json) {
        let mut n = Navegador::novo();
        let mut corpo = obj(&[
            ("codigo", &self.entrada),
            ("nome", nome),
            ("email", email),
            ("senha", "senha comprida do aluno 9"),
        ]);
        if aceito {
            corpo = corpo.com("aceito", true);
        }
        let (st, j) = n.conta(&self.s, "POST", "turma/criar-conta", Some(corpo));
        (n, st, j)
    }
}

#[test]
fn termos_no_cadastro_dados_e_exclusao() {
    let mut c = cena("termos", "");
    let (_, st, j) = c.aluno("Bruno Rocha", "bruno@aluno.br", false);
    assert_eq!(st, 400, "{}", j.escrever());
    assert!(texto(&j, &["erro"]).contains("termos"), "{}", j.escrever());

    let (mut bruno, st, j) = c.aluno("Bruno Rocha", "bruno@aluno.br", true);
    assert_eq!(st, 200, "{}", j.escrever());
    let (_, eu) = bruno.conta(&c.s, "GET", "eu", None);
    assert_eq!(valor(&eu, &["termos_pendentes"]).logico(), Some(false));
    assert_eq!(texto(&eu, &["instituicao"]), "Turmas da Escola");

    // os textos e o servidor
    let (st, t) = bruno.conta(&c.s, "GET", "termos", None);
    assert_eq!(st, 200);
    assert!(texto(&t, &["termos"]).len() > 200);
    assert!(texto(&t, &["politica"]).contains("dados"));
    let (_, sv) = bruno.conta(&c.s, "GET", "servidor", None);
    assert_eq!(valor(&sv, &["email"]).logico(), Some(true));

    // uma entrega, depois baixar os dados
    let agora = tempo::agora();
    let rota = format!("turmas/{}/atividades", c.turma);
    let (st, a) = c.ana.conta(
        &c.s,
        "POST",
        &rota,
        Some(
            Json::objeto()
                .com("exercicio", "soma")
                .com("titulo", "Lista 1")
                .com("abre", agora - 60)
                .com("prazo", agora + 7 * 86400),
        ),
    );
    assert_eq!(st, 200, "{}", a.escrever());
    let atividade = inteiro(&a, &["id"]);
    let (st, _) = bruno.entregar(&c.s, atividade, "", "certo");
    assert_eq!(st, 200);
    let guardadas = |pasta: &Path| -> usize {
        fn contar(p: &Path) -> usize {
            std::fs::read_dir(p).map_or(0, |d| {
                d.flatten()
                    .map(|e| {
                        if e.path().is_dir() {
                            contar(&e.path())
                        } else {
                            1
                        }
                    })
                    .sum()
            })
        }
        contar(pasta)
    };
    assert_eq!(guardadas(&c.pasta.join("entregas")), 1);

    let r = bruno.baixar(&c.s, "conta/api/dados");
    assert_eq!(r.status, 200);
    assert!(r
        .cabecalho("Content-Disposition")
        .unwrap()
        .contains("meus-dados.json"));
    let d = Json::ler(&r.corpo_texto()).unwrap();
    assert_eq!(texto(&d, &["dados", "conta", "email"]), "bruno@aluno.br");
    assert_eq!(valor(&d, &["dados", "entregas"]).lista().unwrap().len(), 1);
    for parte in [
        "turmas",
        "notas_do_professor",
        "aberturas",
        "eventos",
        "dicas",
    ] {
        assert!(valor(&d, &["dados", parte]).lista().is_some(), "{parte}");
    }
    assert!(
        !r.corpo_texto().contains("argon2"),
        "a senha não sai nos dados"
    );

    // excluir: a professora não exclui pela tela, o aluno sim, com a senha
    let (st, _) = c.ana.conta(
        &c.s,
        "POST",
        "excluir",
        Some(obj(&[("senha", "uma senha longa da ana")])),
    );
    assert_eq!(st, 403);
    let (st, _) = bruno.conta(&c.s, "POST", "excluir", Some(obj(&[("senha", "errada")])));
    assert_eq!(st, 400);
    let (st, _) = bruno.conta(
        &c.s,
        "POST",
        "excluir",
        Some(obj(&[("senha", "senha comprida do aluno 9")])),
    );
    assert_eq!(st, 200);
    assert_eq!(
        guardadas(&c.pasta.join("entregas")),
        0,
        "a resposta guardada sai junto"
    );
    let (st, _) = bruno.conta(&c.s, "GET", "eu", None);
    assert_eq!(st, 401);
    let mut de_novo = Navegador::novo();
    let (st, _) = de_novo.conta(
        &c.s,
        "POST",
        "entrar",
        Some(obj(&[
            ("email", "bruno@aluno.br"),
            ("senha", "senha comprida do aluno 9"),
        ])),
    );
    assert_eq!(st, 401);
    let (_, turma) = c
        .ana
        .conta(&c.s, "GET", &format!("turmas/{}", c.turma), None);
    assert!(!turma.escrever().contains("Bruno"), "{}", turma.escrever());
}

#[test]
fn termos_novos_ficam_pendentes() {
    let c = cena("versao", "");
    let (mut bruno, st, _) = c.aluno("Bruno Rocha", "bruno@aluno.br", true);
    assert_eq!(st, 200);
    // o mesmo banco com a versão 2 dos termos
    let toml = format!(
        "[servidor]\nendereco = \"{ENDERECO}\"\neditor = \"editor\"\nentregas = \"entregas\"\ndados = \"dados\"\n\n[privacidade]\nversao = \"2\"\ncontato = \"dpo@exemplo.br\"\n"
    );
    let s2 = Servidor::novo(
        Config::de_texto(&toml, &c.pasta).unwrap(),
        Box::new(DoisExercicios),
    )
    .silencioso();
    let (_, eu) = bruno.conta(&s2, "GET", "eu", None);
    // já aceitou uma versão antes: o aviso diz que os termos mudaram
    assert_eq!(valor(&eu, &["termos_nunca"]).logico(), Some(false));
    assert_eq!(
        valor(&eu, &["termos_pendentes"]).logico(),
        Some(true),
        "{}",
        eu.escrever()
    );
    let (st, _) = bruno.conta(&s2, "POST", "termos/aceitar", Some(Json::objeto()));
    assert_eq!(st, 400);
    let (st, _) = bruno.conta(
        &s2,
        "POST",
        "termos/aceitar",
        Some(Json::objeto().com("aceito", true)),
    );
    assert_eq!(st, 200);
    let (_, eu) = bruno.conta(&s2, "GET", "eu", None);
    assert_eq!(valor(&eu, &["termos_pendentes"]).logico(), Some(false));
    let (_, sv) = bruno.conta(&s2, "GET", "servidor", None);
    assert_eq!(valor(&sv, &["email"]).logico(), Some(false));
    assert_eq!(texto(&sv, &["contato"]), "dpo@exemplo.br");
    // sem e-mail, não há "esqueci a senha"
    let (st, _) = Navegador::novo().conta(
        &s2,
        "POST",
        "senha/esqueci",
        Some(obj(&[("email", "bruno@aluno.br")])),
    );
    assert_eq!(st, 503);
}

#[test]
fn emails_de_senha_convite_e_prazo() {
    let mut c = cena("emails", "");
    let (_bruno, st, _) = c.aluno("Bruno Rocha", "bruno@aluno.br", true);
    assert_eq!(st, 200);

    // esqueci a senha: responde igual para e-mail com e sem conta
    let mut alguem = Navegador::novo();
    let (st, j) = alguem.conta(
        &c.s,
        "POST",
        "senha/esqueci",
        Some(obj(&[("email", "Bruno@Aluno.br")])),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    let (st, _) = alguem.conta(
        &c.s,
        "POST",
        "senha/esqueci",
        Some(obj(&[("email", "ninguem@aluno.br")])),
    );
    assert_eq!(st, 200);
    assert!(
        emails(&c.saida()).is_empty(),
        "o e-mail sai pela fila, não na hora"
    );
    let feito = c.trabalhar();
    assert_eq!(inteiro(&feito, &["enviados"]), 1, "{}", feito.escrever());
    let lista = emails(&c.saida());
    assert_eq!(lista.len(), 1);
    let m = &lista[0];
    assert!(m.contains("To: bruno@aluno.br"), "{m}");
    assert!(m.contains("Subject: Senha nova"), "{m}");
    assert!(
        m.contains("Turmas da Escola"),
        "a assinatura leva o nome do servidor"
    );
    let link = link_no_email(m);
    let (st, _) = alguem.conta(
        &c.s,
        "POST",
        "senha/link",
        Some(obj(&[
            ("codigo", &codigo_do_link(&link)),
            ("senha", "outra senha bem longa 7"),
        ])),
    );
    assert_eq!(st, 200);
    // o limite por e-mail
    for _ in 0..2 {
        alguem.conta(
            &c.s,
            "POST",
            "senha/esqueci",
            Some(obj(&[("email", "bruno@aluno.br")])),
        );
    }
    let (st, _) = alguem.conta(
        &c.s,
        "POST",
        "senha/esqueci",
        Some(obj(&[("email", "bruno@aluno.br")])),
    );
    assert_eq!(st, 429);

    // convite de professor e lista de alunos por e-mail
    let (st, j) = c.ana.conta(
        &c.s,
        "POST",
        &format!("turmas/{}/convite-professor", c.turma),
        Some(obj(&[("email", "caio@escola.br")])),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(valor(&j, &["enviado"]).logico(), Some(true));
    let csv = "nome;email\nCarla Souza;carla@aluno.br\nBruno Rocha;bruno@aluno.br\n";
    let (st, j) = c.ana.conta(
        &c.s,
        "POST",
        &format!("turmas/{}/alunos/importar", c.turma),
        Some(obj(&[("csv", csv)]).com("enviar", true)),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    let pessoas = j.obter("pessoas").and_then(Json::lista).unwrap();
    assert_eq!(texto(&pessoas[0], &["situacao"]), "convite");
    assert_eq!(valor(&pessoas[0], &["enviado"]).logico(), Some(true));
    assert_eq!(
        valor(&pessoas[1], &["enviado"]).logico(),
        Some(false),
        "Bruno já estava"
    );
    c.trabalhar();
    let lista = emails(&c.saida());
    assert_eq!(
        lista.len(),
        5,
        "a senha nova 3 vezes, o convite do Caio e o da Carla"
    );
    let carla = lista
        .iter()
        .find(|m| m.contains("To: carla@aluno.br"))
        .unwrap();
    assert!(carla.contains("Algoritmos 1"));
    assert!(link_no_email(carla).contains("#convite="));
    let caio = lista
        .iter()
        .find(|m| m.contains("To: caio@escola.br"))
        .unwrap();
    assert!(caio.contains("professor"));

    // aviso de prazo: só para quem ainda não entregou, uma vez
    let agora = tempo::agora();
    let (st, _) = c.ana.conta(
        &c.s,
        "POST",
        &format!("turmas/{}/atividades", c.turma),
        Some(
            Json::objeto()
                .com("exercicio", "soma")
                .com("titulo", "Lista de vetores")
                .com("abre", agora - 60)
                .com("prazo", agora + 3 * 3600),
        ),
    );
    assert_eq!(st, 200);
    let feito = c.trabalhar();
    assert_eq!(
        inteiro(&feito, &["avisos"]),
        -1,
        "os avisos esperam 10 minutos da última vez"
    );
    let feito = c.s.trabalhar(agora + 601);
    assert_eq!(inteiro(&feito, &["avisos"]), 1, "{}", feito.escrever());
    let feito = c.s.trabalhar(agora + 1300);
    assert_eq!(inteiro(&feito, &["avisos"]), 0, "não avisa duas vezes");
    let aviso = emails(&c.saida())
        .into_iter()
        .find(|m| m.contains("Lista de vetores"))
        .unwrap();
    assert!(aviso.contains("To: bruno@aluno.br"), "{aviso}");
}

#[test]
fn saude_registro_instituicoes_e_backup() {
    let mut c = cena("saude", "");
    let r = c.ana.baixar(&c.s, "saude");
    assert_eq!(r.status, 200);
    let j = Json::ler(&r.corpo_texto()).unwrap();
    assert_eq!(valor(&j, &["ok"]).logico(), Some(true));
    assert_eq!(valor(&j, &["banco"]).logico(), Some(true));
    assert!(
        valor(&j, &["emails"]).obter("pendentes").is_some(),
        "{}",
        j.escrever()
    );

    // backup: a primeira volta do dia faz a cópia, a segunda não repete
    let feito = c.trabalhar();
    let copia = PathBuf::from(texto(&feito, &["backup"]));
    assert!(
        copia.starts_with(c.pasta.join("copias")),
        "{}",
        feito.escrever()
    );
    let b = Banco::abrir(&copia.join("turmas.sqlite")).unwrap();
    assert!(
        b.conta_por_email("ana@escola.br").is_some(),
        "a cópia abre e tem a conta"
    );
    assert!(valor(&c.trabalhar(), &["backup"]).texto().is_none());
    let j = Json::ler(&c.ana.baixar(&c.s, "saude").corpo_texto()).unwrap();
    assert_eq!(inteiro(&j, &["backup", "copias"]), 1, "{}", j.escrever());

    // registro: as ações da professora na turma, sem segredos
    let (st, _) = c.ana.conta(
        &c.s,
        "POST",
        &format!("turmas/{}/alunos/importar", c.turma),
        Some(obj(&[("csv", "nome;email\nCarla Souza;carla@aluno.br\n")])),
    );
    assert_eq!(st, 200);
    let (st, j) = c.ana.bruto_json(
        &c.s,
        "POST",
        &format!("painel/api/chave-app?turma={}", c.turma),
        Json::objeto(),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    let chave = j.escrever();
    let r = c
        .ana
        .baixar(&c.s, &format!("painel/api/registro?turma={}", c.turma));
    assert_eq!(r.status, 200, "{}", r.corpo_texto());
    let j = Json::ler(&r.corpo_texto()).unwrap();
    assert!(j.escrever().contains("chave-app"), "{}", j.escrever());
    assert!(
        !j.escrever().contains(&chave),
        "a chave não vai para o registro"
    );
    let acoes = j.obter("acoes").and_then(Json::lista).unwrap();
    let importar = acoes
        .iter()
        .find(|a| texto(a, &["acao"]).contains("alunos/importar"))
        .unwrap_or_else(|| panic!("{}", j.escrever()));
    assert_eq!(texto(importar, &["nome"]), "Ana Lima");
    assert!(
        !texto(importar, &["detalhe"]).contains("carla@aluno.br"),
        "o csv não vai para o registro"
    );

    // instituições: a conta e a turma ficam com a do professor
    let dados = c.pasta.join("dados");
    let b = Banco::abrir_dados(&dados).unwrap();
    let uerj = b.criar_instituicao("UERJ", tempo::agora()).unwrap();
    let ufrj = b.criar_instituicao("UFRJ", tempo::agora()).unwrap();
    let ana = b.conta_por_email("ana@escola.br").unwrap().0;
    b.por_conta_na_instituicao(ana.id, Some(uerj)).unwrap();
    let (_, eu) = c.ana.conta(&c.s, "GET", "eu", None);
    assert_eq!(texto(&eu, &["instituicao"]), "UERJ");
    let (_, t) = c.ana.conta(
        &c.s,
        "POST",
        "turmas",
        Some(obj(&[("titulo", "Estruturas")])),
    );
    let nova = texto(&t, &["id"]);
    assert_eq!(b.instituicao_da_turma(&nova), Some(uerj));

    let link = contas::criar_professor(&b, ENDERECO, "Caio Neves", "caio@ufrj.br", tempo::agora())
        .unwrap();
    let caio_id = b.conta_por_email("caio@ufrj.br").unwrap().0.id;
    b.por_conta_na_instituicao(caio_id, Some(ufrj)).unwrap();
    let mut caio = Navegador::novo();
    caio.conta(
        &c.s,
        "POST",
        "senha/link",
        Some(obj(&[
            ("codigo", &codigo_do_link(&link)),
            ("senha", "senha longa do caio 1"),
        ])),
    );
    let (_, j) = c.ana.conta(
        &c.s,
        "POST",
        &format!("turmas/{nova}/convite-professor"),
        Some(Json::objeto()),
    );
    let convite = codigo_do_link(&texto(&j, &["link"]));
    let (st, j) = caio.conta(
        &c.s,
        "POST",
        "convite/usar",
        Some(obj(&[("codigo", &convite)])),
    );
    assert_eq!(st, 409, "{}", j.escrever());
    assert!(texto(&j, &["erro"]).contains("outra instituição"));

    // a aluna que entra pela turma da UERJ fica na UERJ
    let (_, t) = c.ana.conta(&c.s, "GET", &format!("turmas/{nova}"), None);
    let codigo = texto(&t, &["codigo", "codigo"]);
    let mut eva = Navegador::novo();
    let (st, _) = eva.conta(
        &c.s,
        "POST",
        "turma/criar-conta",
        Some(
            obj(&[
                ("codigo", &codigo),
                ("nome", "Eva Prado"),
                ("email", "eva@aluno.br"),
                ("senha", "senha comprida da eva 3"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 200);
    let eva_id = b.conta_por_email("eva@aluno.br").unwrap().0.id;
    assert_eq!(b.instituicao_da_conta(eva_id), Some(uerj));
}
