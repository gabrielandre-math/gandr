//! As atividades da plataforma pelo servidor de verdade (sem rede, pelo
//! `atender`): o professor publica um exercício ou uma prova, o aluno abre no
//! editor com `?atividade=ID`, entrega e a nota fica guardada com as regras da
//! atividade (tentativas, prazo, atraso com desconto). O professor abre como
//! aluno sem guardar nada, o painel entra pela sessão da conta e quem não está
//! na turma fica de fora. O livro de notas pesa as atividades, aceita nota à
//! mão com motivo, sai em CSV, `.xlsx`, PDF e backup, e o aluno vê as notas,
//! as entregas e as dicas dele.

use gandr_turmas::banco::Banco;
use gandr_turmas::http::{Pedido, Resposta};
use gandr_turmas::json::Json;
use gandr_turmas::{contas, tempo, Config, Exercicios, InfoExercicio, Nota, Servidor};
use std::path::PathBuf;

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
    let p = std::env::temp_dir().join(format!("gandr-turmas-ativ-{nome}-{}", std::process::id()));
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

fn numero(j: &Json, caminho: &[&str]) -> f64 {
    valor(j, caminho).numero().unwrap_or(-1.0)
}

/// O servidor, a professora com uma turma e um aluno já matriculado.
struct Cena {
    s: Servidor,
    ana: Navegador,
    bruno: Navegador,
    turma: String,
}

fn cena(nome: &str) -> Cena {
    let pasta = pasta(nome);
    let toml = format!(
        "[servidor]\nendereco = \"{ENDERECO}\"\neditor = \"editor\"\nentregas = \"entregas\"\ndados = \"dados\"\ncorretores = 2\n"
    );
    let config = Config::de_texto(&toml, &pasta).unwrap();
    let link = {
        let b = Banco::abrir_dados(&config.dados).unwrap();
        contas::criar_professor(&b, ENDERECO, "Ana Lima", "ana@escola.br", tempo::agora()).unwrap()
    };
    let codigo = link.rsplit_once('=').unwrap().1.to_string();
    let s = Servidor::novo(config, Box::new(DoisExercicios)).silencioso();

    let mut ana = Navegador::novo();
    let (st, _) = ana.conta(
        &s,
        "POST",
        "senha/link",
        Some(obj(&[
            ("codigo", &codigo),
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

    let mut bruno = Navegador::novo();
    let (st, j) = bruno.conta(
        &s,
        "POST",
        "turma/criar-conta",
        Some(
            obj(&[
                ("codigo", &entrada),
                ("nome", "Bruno Rocha"),
                ("email", "bruno@aluno.br"),
                ("senha", "senha do bruno 123"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    Cena {
        s,
        ana,
        bruno,
        turma,
    }
}

impl Cena {
    fn publicar(&mut self, corpo: Json) -> (u16, Json) {
        let rota = format!("turmas/{}/atividades", self.turma);
        self.ana.conta(&self.s, "POST", &rota, Some(corpo))
    }

    fn publicar_ok(&mut self, corpo: Json) -> i64 {
        let (st, j) = self.publicar(corpo);
        assert_eq!(st, 200, "{}", j.escrever());
        inteiro(&j, &["id"])
    }
}

#[test]
fn exercicio_com_tentativas_guarda_a_melhor_nota() {
    let mut c = cena("tentativas");

    // o catálogo é só do professor
    let rota = format!("turmas/{}/catalogo", c.turma);
    let (st, j) = c.ana.conta(&c.s, "GET", &rota, None);
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(
        j.obter("exercicios").and_then(Json::lista).unwrap().len(),
        2
    );
    let (st, _) = c.bruno.conta(&c.s, "GET", &rota, None);
    assert_eq!(st, 403);

    // exercício fora do banco não vira atividade
    let (st, _) = c.publicar(obj(&[("tipo", "exercicio"), ("exercicio", "nao-existe")]));
    assert_eq!(st, 400);

    let id = c.publicar_ok(
        Json::objeto()
            .com("tipo", "exercicio")
            .com("exercicio", "soma")
            .com("nota_maxima", 10.0)
            .com("tentativas", 2),
    );

    // o aluno vê a atividade na turma, com o título do exercício
    let (st, t) = c
        .bruno
        .conta(&c.s, "GET", &format!("turmas/{}", c.turma), None);
    assert_eq!(st, 200);
    let lista = t.obter("atividades").and_then(Json::lista).unwrap();
    assert_eq!(lista.len(), 1);
    assert_eq!(texto(&lista[0], &["titulo"]), "Soma de dois números");
    assert_eq!(inteiro(&lista[0], &["restantes"]), 2);

    let (st, info) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/info?atividade={id}"),
        None,
    );
    assert_eq!(st, 200, "{}", info.escrever());
    assert_eq!(texto(&info, &["papel"]), "aluno");
    assert_eq!(texto(&info, &["momento"]), "no_prazo");
    assert_eq!(texto(&info, &["turma", "titulo"]), "Algoritmos 1");
    assert_eq!(inteiro(&info, &["restantes"]), 2);

    let (st, ex) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/exercicio?atividade={id}"),
        None,
    );
    assert_eq!(st, 200);
    assert_eq!(texto(&ex, &["id"]), "soma");

    // sem o token da sessão, a entrega não passa
    let csrf = c.bruno.csrf.take();
    let (st, _) = c.bruno.entregar(&c.s, id, "", "escreva(1);");
    assert_eq!(st, 403);
    c.bruno.csrf = csrf;

    // primeira tentativa: um de quatro casos
    let (st, j) = c.bruno.entregar(&c.s, id, "", "escreva(1);");
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(j.obter("guardada").and_then(Json::logico), Some(true));
    assert_eq!(numero(&j, &["nota"]), 2.5);
    assert_eq!(numero(&j, &["maximo"]), 10.0);
    assert_eq!(numero(&j, &["correcao", "nota"]), 1.0);
    assert_eq!(inteiro(&j, &["restantes"]), 1);
    assert_eq!(texto(&j, &["mensagem"]), "nota guardada");
    // os ocultos aparecem só na contagem
    assert_eq!(j.obter("casos").and_then(Json::lista).unwrap().len(), 2);
    assert_eq!(inteiro(&j, &["ocultos", "total"]), 2);
    assert_eq!(inteiro(&j, &["ocultos", "passaram"]), 0);

    // segunda: tudo certo; vale a melhor
    let (st, j) = c.bruno.entregar(&c.s, id, "", "// certo\nescreva(5);");
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(numero(&j, &["nota"]), 10.0);
    assert_eq!(numero(&j, &["melhor"]), 10.0);
    assert_eq!(inteiro(&j, &["restantes"]), 0);

    // acabaram as tentativas
    let (st, j) = c.bruno.entregar(&c.s, id, "", "// certo");
    assert_eq!(st, 403);
    assert!(
        texto(&j, &["erro"]).contains("2 tentativas"),
        "{}",
        j.escrever()
    );
    assert_eq!(texto(&j, &["codigo"]), "E2203");

    // a turma mostra a nota ao aluno
    let (_, t) = c
        .bruno
        .conta(&c.s, "GET", &format!("turmas/{}", c.turma), None);
    let a = &t.obter("atividades").and_then(Json::lista).unwrap()[0];
    assert_eq!(numero(a, &["situacao", "nota"]), 10.0);
    assert_eq!(inteiro(a, &["situacao", "tentativas"]), 2);

    // a professora abre como aluno: corrige, mas não guarda nem gasta tentativa
    let (st, info) = c.ana.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/info?atividade={id}"),
        None,
    );
    assert_eq!(st, 200);
    assert_eq!(texto(&info, &["papel"]), "professor");
    for _ in 0..3 {
        let (st, j) = c.ana.entregar(&c.s, id, "", "escreva(1);");
        assert_eq!(st, 200, "{}", j.escrever());
        assert_eq!(j.obter("guardada").and_then(Json::logico), Some(false));
        assert!(texto(&j, &["mensagem"]).contains("professor"));
    }

    // o painel pela sessão da conta mostra o aluno com a nota
    let (st, j) = c.ana.bruto(
        &c.s,
        "GET",
        &format!("painel/api/turma?turma={}", c.turma),
        None,
    );
    assert_eq!(st, 200, "{}", j.escrever());
    let texto_painel = j.escrever();
    assert!(texto_painel.contains("Bruno Rocha"), "{texto_painel}");
    assert!(
        !texto_painel.contains("Ana Lima\",\"tentativas"),
        "{texto_painel}"
    );
    let (st, _) = c.ana.bruto(&c.s, "GET", "painel/api/turma", None);
    assert!(st == 400 || st == 403, "sem turma: {st}");
    let (st, _) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("painel/api/turma?turma={}", c.turma),
        None,
    );
    assert_eq!(st, 403);
    let (st, _) = Navegador::novo().bruto(
        &c.s,
        "GET",
        &format!("painel/api/turma?turma={}", c.turma),
        None,
    );
    assert_eq!(st, 401);

    // a professora apaga a atividade
    let rota = format!("turmas/{}/atividades/{id}/apagar", c.turma);
    let (st, j) = c.ana.conta(&c.s, "POST", &rota, Some(Json::objeto()));
    assert_eq!(st, 200, "{}", j.escrever());
    let (st, _) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/info?atividade={id}"),
        None,
    );
    assert_eq!(st, 404);
}

#[test]
fn prazo_atraso_e_quem_nao_esta_na_turma() {
    let mut c = cena("prazo");
    let agora = tempo::agora();

    let atrasada = c.publicar_ok(
        Json::objeto()
            .com("exercicio", "soma")
            .com("titulo", "Lista 1")
            .com("abre", agora - 7200)
            .com("prazo", agora - 3600)
            .com("aceita_atraso", true)
            .com("desconto", 20),
    );
    let fechada = c.publicar_ok(
        Json::objeto()
            .com("exercicio", "dobro")
            .com("abre", agora - 7200)
            .com("prazo", agora - 3600),
    );
    let futura = c.publicar_ok(
        Json::objeto()
            .com("exercicio", "dobro")
            .com("titulo", "Lista 2")
            .com("abre", agora + 86_400),
    );

    // prazo passou, mas aceita atraso com 20% de desconto
    let (st, info) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/info?atividade={atrasada}"),
        None,
    );
    assert_eq!(st, 200);
    assert_eq!(texto(&info, &["momento"]), "atrasada");
    let (st, j) = c.bruno.entregar(&c.s, atrasada, "", "// certo");
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(numero(&j, &["nota"]), 8.0);
    assert_eq!(j.obter("atrasada").and_then(Json::logico), Some(true));
    assert_eq!(inteiro(&j, &["desconto"]), 20);
    assert_eq!(
        texto(&j, &["mensagem"]),
        "nota guardada, com 20% de desconto pelo atraso"
    );
    assert_eq!(j.obter("restantes"), Some(&Json::Nulo), "sem limite");

    // prazo passou e não aceita atraso
    let (_, info) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/info?atividade={fechada}"),
        None,
    );
    assert_eq!(texto(&info, &["momento"]), "encerrada");
    let (st, j) = c.bruno.entregar(&c.s, fechada, "", "// certo");
    assert_eq!(st, 403);
    assert!(texto(&j, &["erro"]).contains("prazo acabou"));

    // ainda não abriu: nem o exercício nem a entrega
    let (_, info) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/info?atividade={futura}"),
        None,
    );
    assert_eq!(texto(&info, &["momento"]), "antes");
    let (st, _) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/exercicio?atividade={futura}"),
        None,
    );
    assert_eq!(st, 403);
    let (st, _) = c.bruno.entregar(&c.s, futura, "", "// certo");
    assert_eq!(st, 403);
    // a professora abre antes, para testar
    let (st, _) = c.ana.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/exercicio?atividade={futura}"),
        None,
    );
    assert_eq!(st, 200);

    // a professora muda o prazo: a atividade fechada reabre
    let rota = format!("turmas/{}/atividades/{fechada}/editar", c.turma);
    let (st, j) = c.ana.conta(
        &c.s,
        "POST",
        &rota,
        Some(Json::objeto().com("prazo", agora + 3600)),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    let (st, j) = c.bruno.entregar(&c.s, fechada, "", "// certo");
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(numero(&j, &["nota"]), 10.0);

    // prazo antes da abertura não vale
    let (st, _) = c.ana.conta(
        &c.s,
        "POST",
        &rota,
        Some(Json::objeto().com("prazo", agora - 86_400)),
    );
    assert_eq!(st, 400);

    // o aluno não publica atividade
    let (st, _) = c.bruno.conta(
        &c.s,
        "POST",
        &format!("turmas/{}/atividades", c.turma),
        Some(obj(&[("exercicio", "soma")])),
    );
    assert_eq!(st, 403);

    // quem é de outra turma não abre a atividade
    let (st, j) = c
        .ana
        .conta(&c.s, "POST", "turmas", Some(obj(&[("titulo", "Outra")])));
    assert_eq!(st, 200);
    let outra = texto(&j, &["id"]);
    let (_, t) = c.ana.conta(&c.s, "GET", &format!("turmas/{outra}"), None);
    let entrada = texto(&t, &["codigo", "codigo"]);
    let mut carla = Navegador::novo();
    let (st, _) = carla.conta(
        &c.s,
        "POST",
        "turma/criar-conta",
        Some(
            obj(&[
                ("codigo", &entrada),
                ("nome", "Carla Dias"),
                ("email", "carla@aluno.br"),
                ("senha", "senha da carla 123"),
            ])
            .com("aceito", true),
        ),
    );
    assert_eq!(st, 200);
    let (st, _) = carla.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/info?atividade={atrasada}"),
        None,
    );
    assert_eq!(st, 403);
    let (st, _) = carla.entregar(&c.s, atrasada, "", "// certo");
    assert_eq!(st, 403);
    let (st, _) = carla.conta(&c.s, "GET", &format!("turmas/{}/atividades", c.turma), None);
    assert_eq!(st, 404, "a turma dos outros nem aparece");

    // sem sessão nada abre
    let (st, _) = Navegador::novo().bruto(
        &c.s,
        "GET",
        &format!("atividade/api/info?atividade={atrasada}"),
        None,
    );
    assert_eq!(st, 401);

    // turma arquivada: a entrega não é aceita
    let (st, _) = c.ana.conta(
        &c.s,
        "POST",
        &format!("turmas/{}/arquivar", c.turma),
        Some(Json::objeto().com("arquivada", true)),
    );
    assert_eq!(st, 200);
    let (st, _) = c.bruno.entregar(&c.s, fechada, "", "// certo");
    assert_eq!(st, 409);
}

#[test]
fn prova_vale_a_ultima_entrega_de_cada_questao() {
    let mut c = cena("prova");
    let agora = tempo::agora();
    let prova = |questoes: &[&str]| {
        Json::objeto()
            .com("tipo", "prova")
            .com("titulo", "Prova 1")
            .com("nota_maxima", 10.0)
            .com("inicio", agora - 60)
            .com("fim", agora + 3600)
            .com(
                "questoes",
                Json::Lista(questoes.iter().map(|q| Json::from(*q)).collect()),
            )
    };

    // questão fora do banco da turma não entra
    let (st, j) = c.publicar(prova(&["soma", "nao-existe"]));
    assert_eq!(st, 400);
    assert!(texto(&j, &["erro"]).contains("nao-existe"));
    let (st, _) = c.publicar(prova(&[]));
    assert_eq!(st, 400);

    let id = c.publicar_ok(prova(&["soma", "dobro"]));

    let (st, j) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/prova?atividade={id}"),
        None,
    );
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(j.obter("aberta").and_then(Json::logico), Some(true));
    assert_eq!(j.obter("ia").and_then(Json::logico), Some(false));
    let questoes = j.obter("questoes").and_then(Json::lista).unwrap();
    assert_eq!(questoes.len(), 2);
    // a ordem sorteada fica a mesma na volta
    let (_, j2) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/prova?atividade={id}"),
        None,
    );
    assert_eq!(j.obter("questoes"), j2.obter("questoes"));

    let (st, ex) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/exercicio?atividade={id}&questao=dobro"),
        None,
    );
    assert_eq!(st, 200);
    assert_eq!(texto(&ex, &["id"]), "dobro");
    let (st, _) = c
        .bruno
        .entregar(&c.s, id, "&questao=nao-existe", "// certo");
    assert_eq!(st, 404);

    // vale a última entrega, não a melhor
    let (st, j) = c.bruno.entregar(&c.s, id, "&questao=soma", "// certo");
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(numero(&j, &["total"]), 5.0);
    let (st, j) = c.bruno.entregar(&c.s, id, "&questao=soma", "errado");
    assert_eq!(st, 200);
    assert_eq!(numero(&j, &["total"]), 1.25);
    let (st, j) = c.bruno.entregar(&c.s, id, "&questao=dobro", "// certo");
    assert_eq!(st, 200);
    assert_eq!(numero(&j, &["total"]), 6.25);
    assert_eq!(numero(&j, &["total_maximo"]), 10.0);
    assert_eq!(inteiro(&j, &["questoes_entregues"]), 2);
    assert_eq!(inteiro(&j, &["questoes"]), 2);
    assert_eq!(
        texto(&j, &["mensagem"]),
        "resposta guardada; vale a última entrega de cada questão"
    );

    // colar durante a prova fica marcado
    let (st, _) = c.bruno.bruto(
        &c.s,
        "POST",
        &format!("atividade/api/evento?atividade={id}&questao=soma"),
        Some(("application/json", br#"{"tipo":"colagem"}"#.to_vec())),
    );
    assert_eq!(st, 200);

    // terminou: não entrega mais
    let (st, _) = c.bruno.bruto(
        &c.s,
        "POST",
        &format!("atividade/api/prova/terminar?atividade={id}"),
        Some(("application/json", b"{}".to_vec())),
    );
    assert_eq!(st, 200);
    let (st, j) = c.bruno.entregar(&c.s, id, "&questao=soma", "// certo");
    assert_eq!(st, 403);
    assert!(texto(&j, &["erro"]).contains("já terminou"));
    let (_, j) = c.bruno.bruto(
        &c.s,
        "GET",
        &format!("atividade/api/prova?atividade={id}"),
        None,
    );
    assert_eq!(j.obter("terminou").and_then(Json::logico), Some(true));
    assert_eq!(j.obter("aberta").and_then(Json::logico), Some(false));

    // a professora muda o fim da prova: as datas da atividade acompanham
    let rota = format!("turmas/{}/atividades/{id}/editar", c.turma);
    let (st, j) = c.ana.conta(
        &c.s,
        "POST",
        &rota,
        Some(Json::objeto().com("fim", agora + 7200)),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    assert_eq!(inteiro(&j, &["prazo"]), agora + 7200);
    assert_eq!(inteiro(&j, &["abre"]), agora - 60);

    // e o painel lista a prova com o título da atividade
    let (st, j) = c.ana.bruto(
        &c.s,
        "GET",
        &format!("painel/api/provas?turma={}", c.turma),
        None,
    );
    assert_eq!(st, 200, "{}", j.escrever());
    assert!(j.escrever().contains("Prova 1"));

    // na aba Turma, as questões que só foram de prova vêm marcadas: a nota
    // delas fica na aba Provas, e sem a marca apareciam como "sem entrega"
    let so_prova = |c: &mut Cena| {
        let (_, j) = c.ana.bruto(
            &c.s,
            "GET",
            &format!("painel/api/turma?turma={}", c.turma),
            None,
        );
        let ex = j.obter("exercicios").and_then(Json::lista).unwrap();
        let dobro = ex.iter().find(|e| texto(e, &["id"]) == "dobro").unwrap();
        dobro.obter("so_prova").and_then(Json::logico).unwrap()
    };
    assert!(so_prova(&mut c));
    c.publicar_ok(
        Json::objeto()
            .com("tipo", "exercicio")
            .com("exercicio", "dobro")
            .com("nota_maxima", 10.0),
    );
    assert!(!so_prova(&mut c));

    // o registro traz os nomes do que cita por número
    let (_, j) = c.ana.bruto(
        &c.s,
        "GET",
        &format!("painel/api/registro?turma={}", c.turma),
        None,
    );
    assert_eq!(
        texto(&j, &["atividades", &id.to_string()]),
        "Prova 1",
        "{}",
        j.escrever()
    );
    assert!(j.obter("pessoas").unwrap().escrever().contains("Bruno"));
}

fn contem(bytes: &[u8], trecho: &str) -> bool {
    bytes.windows(trecho.len()).any(|w| w == trecho.as_bytes())
}

#[test]
fn livro_de_notas_com_peso_nota_a_mao_e_area_do_aluno() {
    let mut c = cena("livro");
    let soma = c.publicar_ok(
        Json::objeto()
            .com("tipo", "exercicio")
            .com("exercicio", "soma")
            .com("nota_maxima", 10.0)
            .com("peso", 2.0),
    );
    let dobro = c.publicar_ok(
        Json::objeto()
            .com("tipo", "exercicio")
            .com("exercicio", "dobro")
            .com("nota_maxima", 10.0),
    );
    // peso fora do intervalo não passa
    let (st, _) = c.publicar(
        Json::objeto()
            .com("tipo", "exercicio")
            .com("exercicio", "dobro")
            .com("peso", 500.0),
    );
    assert_eq!(st, 400);

    let (st, _) = c.bruno.entregar(&c.s, soma, "", "escreva(1); // errado");
    assert_eq!(st, 200);
    let (st, e) = c.bruno.entregar(&c.s, soma, "", "certo");
    assert_eq!(st, 200, "{}", e.escrever());
    let (st, _) = c.bruno.entregar(&c.s, dobro, "", "quase");
    assert_eq!(st, 200);

    let painel = |r: &str| format!("painel/api/{r}?turma={}", c.turma);
    let (st, livro) = c.ana.bruto(&c.s, "GET", &painel("notas"), None);
    assert_eq!(st, 200, "{}", livro.escrever());
    let alunos = livro.obter("alunos").and_then(Json::lista).unwrap();
    assert_eq!(alunos.len(), 1);
    let bruno = inteiro(&alunos[0], &["conta"]);
    // soma 10 com peso 2, dobro 2,5 com peso 1: (2 x 1 + 1 x 0,25) / 3 x 10
    assert_eq!(numero(&alunos[0], &["media"]), 7.5);
    let linha = livro.obter("celulas").and_then(Json::lista).unwrap()[0]
        .lista()
        .unwrap()
        .to_vec();
    assert_eq!(numero(&linha[0], &["nota"]), 10.0);
    assert_eq!(inteiro(&linha[0], &["tentativas"]), 2);
    let melhor = inteiro(&linha[0], &["entrega"]);
    assert_eq!(numero(&linha[1], &["nota"]), 2.5);
    let ativs = livro.obter("atividades").and_then(Json::lista).unwrap();
    assert_eq!(numero(&ativs[0], &["peso"]), 2.0);
    assert_eq!(numero(&livro, &["media"]), 7.5);

    // a melhor entrega abre com o código (para o teste de mesa)
    let (st, e) = c.ana.bruto(
        &c.s,
        "GET",
        &format!("painel/api/entrega?turma={}&id={melhor}", c.turma),
        None,
    );
    assert_eq!(st, 200);
    assert_eq!(texto(&e, &["codigo"]), "certo");

    // nota à mão: o motivo é obrigatório, a nota fica entre 0 e a máxima
    let nota = |n: Json, motivo: &str| {
        Json::objeto()
            .com("atividade", dobro)
            .com("conta", bruno)
            .com("nota", n)
            .com("motivo", motivo)
    };
    let (st, _) = c
        .ana
        .bruto_json(&c.s, "POST", &painel("nota"), nota(Json::from(6.0), ""));
    assert_eq!(st, 400);
    let (st, _) = c.ana.bruto_json(
        &c.s,
        "POST",
        &painel("nota"),
        nota(Json::from(11.0), "revisão"),
    );
    assert_eq!(st, 400);
    let (st, _) = c.bruno.bruto_json(
        &c.s,
        "POST",
        &painel("nota"),
        nota(Json::from(10.0), "eu mesmo"),
    );
    assert_eq!(st, 403);
    let (st, livro) = c.ana.bruto_json(
        &c.s,
        "POST",
        &painel("nota"),
        nota(Json::from(6.0), "explicou o código na revisão"),
    );
    assert_eq!(st, 200, "{}", livro.escrever());
    let alunos = livro.obter("alunos").and_then(Json::lista).unwrap();
    assert_eq!(numero(&alunos[0], &["media"]), 8.67);
    let h = livro.obter("alteracoes").and_then(Json::lista).unwrap();
    assert_eq!(h.len(), 1);
    assert_eq!(numero(&h[0], &["antes"]), 2.5);
    assert_eq!(numero(&h[0], &["depois"]), 6.0);
    assert_eq!(texto(&h[0], &["autor"]), "Ana Lima");

    // exportação
    let r = c.ana.baixar(&c.s, &painel("notas.csv"));
    assert_eq!(r.status, 200);
    assert!(r.cabecalho("Content-Type").unwrap().starts_with("text/csv"));
    assert!(r
        .cabecalho("Content-Disposition")
        .unwrap()
        .contains("notas-algoritmos-1.csv"));
    let csv = r.corpo_texto();
    assert!(
        csv.contains("Bruno Rocha;bruno@aluno.br;;10;6;8,67"),
        "{csv}"
    );
    let r = c.ana.baixar(&c.s, &painel("notas.xlsx"));
    assert_eq!(r.status, 200);
    assert!(r.corpo.starts_with(b"PK"));
    assert!(contem(&r.corpo, "xl/worksheets/sheet1.xml"));
    let r = c.ana.baixar(&c.s, &painel("notas.pdf"));
    assert_eq!(r.status, 200);
    assert!(r.corpo.starts_with(b"%PDF-1.4"));
    assert!(contem(&r.corpo, "/MediaBox [0 0 842 595]"));
    assert!(contem(&r.corpo, "6*"));
    let r = c.ana.baixar(&c.s, &painel("backup"));
    assert_eq!(r.status, 200);
    assert!(r.corpo.starts_with(b"PK"));
    for nome in ["turma.json", "entregas.json", "notas.xlsx", "LEIA-ME.txt"] {
        assert!(contem(&r.corpo, nome), "falta {nome} no backup");
    }
    assert!(contem(&r.corpo, "explicou o c"));
    // o aluno não exporta
    assert_eq!(c.bruno.baixar(&c.s, &painel("notas.csv")).status, 403);
    assert_eq!(c.bruno.baixar(&c.s, &painel("backup")).status, 403);

    // as atividades e os alunos também pelo painel
    let (st, j) = c.ana.bruto(&c.s, "GET", &painel("atividades"), None);
    assert_eq!(st, 200);
    assert_eq!(
        j.obter("atividades").and_then(Json::lista).unwrap().len(),
        2
    );
    let (st, j) = c.ana.bruto_json(
        &c.s,
        "POST",
        &format!("painel/api/atividades/{dobro}/editar?turma={}", c.turma),
        Json::objeto().com("peso", 0.0),
    );
    assert_eq!(st, 200, "{}", j.escrever());
    let (_, livro) = c.ana.bruto(&c.s, "GET", &painel("notas"), None);
    let alunos = livro.obter("alunos").and_then(Json::lista).unwrap();
    assert_eq!(numero(&alunos[0], &["media"]), 10.0);
    let (st, j) = c.ana.bruto(&c.s, "GET", &painel("detalhes"), None);
    assert_eq!(st, 200);
    assert_eq!(j.obter("membros").and_then(Json::lista).unwrap().len(), 2);
    let (st, _) = c.ana.bruto_json(
        &c.s,
        "POST",
        &painel("alunos/matricula"),
        Json::objeto()
            .com("conta", bruno)
            .com("matricula", "2026A11"),
    );
    assert_eq!(st, 200);

    // dica para o aluno
    let (st, j) = c.ana.bruto_json(
        &c.s,
        "POST",
        &painel("dica"),
        Json::objeto()
            .com("exercicio", "dobro")
            .com("texto", "Leia a entrada antes de multiplicar.")
            .com(
                "usuarios",
                Json::Lista(vec![Json::from(format!("conta:{bruno}"))]),
            ),
    );
    assert_eq!(st, 200, "{}", j.escrever());

    // a área do aluno
    let (st, m) = c
        .bruno
        .conta(&c.s, "GET", &format!("turmas/{}/minhas", c.turma), None);
    assert_eq!(st, 200, "{}", m.escrever());
    assert_eq!(numero(&m, &["media"]), 10.0);
    let notas = m.obter("notas").and_then(Json::lista).unwrap();
    assert_eq!(notas.len(), 2);
    assert_eq!(numero(&notas[1], &["nota"]), 6.0);
    assert_eq!(
        texto(&notas[1], &["motivo"]),
        "explicou o código na revisão"
    );
    assert_eq!(valor(&notas[1], &["na_media"]).logico(), Some(false));
    let entregas = m.obter("entregas").and_then(Json::lista).unwrap();
    assert_eq!(entregas.len(), 3);
    assert!(entregas[0].obter("codigo").is_none());
    assert_eq!(texto(&entregas[0], &["titulo_do_exercicio"]), "Dobro");
    let dicas = m.obter("dicas").and_then(Json::lista).unwrap();
    assert_eq!(dicas.len(), 1);
    assert_eq!(
        texto(&dicas[0], &["texto"]),
        "Leia a entrada antes de multiplicar."
    );
    let (st, e) = c.bruno.conta(
        &c.s,
        "GET",
        &format!("turmas/{}/entregas/{melhor}", c.turma),
        None,
    );
    assert_eq!(st, 200);
    assert_eq!(texto(&e, &["codigo"]), "certo");
    // a entrega de outro não abre: a professora não tem entregas
    let (st, _) = c.ana.conta(
        &c.s,
        "GET",
        &format!("turmas/{}/entregas/{melhor}", c.turma),
        None,
    );
    assert_eq!(st, 404);
    let (st, p) = c.bruno.conta(&c.s, "GET", "prazos", None);
    assert_eq!(st, 200);
    let prazos = p.obter("prazos").and_then(Json::lista).unwrap();
    assert_eq!(prazos.len(), 2);
    assert_eq!(texto(&prazos[0], &["turma_titulo"]), "Algoritmos 1");
    assert_eq!(texto(&prazos[0], &["turma"]), c.turma);
    // a professora não tem prazos de aluno
    let (_, p) = c.ana.conta(&c.s, "GET", "prazos", None);
    assert_eq!(p.obter("prazos").and_then(Json::lista).unwrap().len(), 0);

    // apagar a atividade apaga as notas à mão dela
    let (st, _) = c.ana.conta(
        &c.s,
        "POST",
        &format!("turmas/{}/atividades/{dobro}/apagar", c.turma),
        Some(Json::objeto()),
    );
    assert_eq!(st, 200);
    let (_, livro) = c.ana.bruto(&c.s, "GET", &painel("notas"), None);
    assert_eq!(
        livro
            .obter("alteracoes")
            .and_then(Json::lista)
            .unwrap()
            .len(),
        0
    );
}
