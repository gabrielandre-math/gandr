//! `gandr turmas` de ponta a ponta: exemplo, professor, senha e servir (as
//! rotas das contas são testadas em crates/gandr_turmas/tests/contas.rs).

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn gandr() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gandr"))
}

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("gandr-cli-turmas-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn texto(saida: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&saida.stdout),
        String::from_utf8_lossy(&saida.stderr)
    )
}

#[test]
fn exemplo_professor_senha_e_servidor() {
    let p = pasta("servir");
    let exemplo = gandr().args(["turmas", "exemplo"]).output().unwrap();
    let exemplo = String::from_utf8(exemplo.stdout).unwrap();
    assert!(exemplo.contains("[servidor]") && !exemplo.contains("[[plataforma]]"));
    let soma = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../exemplos/exercicios/soma/exercicio.toml");
    let toml = exemplo.replace(
        "exemplos/exercicios/soma/exercicio.toml",
        &soma.display().to_string().replace('\\', "/"),
    );
    let config = p.join("turmas.toml");
    std::fs::write(&config, toml).unwrap();

    let criar = gandr()
        .args(["turmas", "professor", "--config"])
        .arg(&config)
        .args(["--nome", "Ana Lima", "--email", "ana@escola.br"])
        .output()
        .unwrap();
    assert!(criar.status.success(), "{}", texto(&criar));
    assert!(texto(&criar).contains("https://gandr.escola.edu.br/editor/turmas.html#senha="));
    assert!(p.join("dados/turmas.sqlite").is_file());

    let repetido = gandr()
        .args(["turmas", "professor", "--config"])
        .arg(&config)
        .args(["--nome", "Ana Lima", "--email", "ANA@escola.br"])
        .output()
        .unwrap();
    assert!(!repetido.status.success());
    assert!(texto(&repetido).contains("já tem conta"));

    let senha = gandr()
        .args(["turmas", "senha", "--config"])
        .arg(&config)
        .args(["--email", "ana@escola.br"])
        .output()
        .unwrap();
    assert!(senha.status.success(), "{}", texto(&senha));
    assert!(texto(&senha).contains("#senha="));
    let ninguem = gandr()
        .args(["turmas", "senha", "--config"])
        .arg(&config)
        .args(["--email", "ninguem@escola.br"])
        .output()
        .unwrap();
    assert!(!ninguem.status.success());

    let mut filho = gandr()
        .args(["turmas", "servir", "--config"])
        .arg(&config)
        .args(["--escutar", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut leitor = BufReader::new(filho.stdout.take().unwrap());
    let mut linha = String::new();
    leitor.read_line(&mut linha).unwrap();
    std::thread::spawn(move || std::io::copy(&mut leitor, &mut std::io::sink()));
    let endereco = linha
        .split("http://")
        .nth(1)
        .and_then(|r| r.split_whitespace().next())
        .unwrap_or_else(|| panic!("saída inesperada: {linha:?}"))
        .to_string();
    let raiz = gandr_turmas::http::requisitar("GET", &format!("http://{endereco}/"), &[], &[]);
    let eu =
        gandr_turmas::http::requisitar("GET", &format!("http://{endereco}/conta/api/eu"), &[], &[]);
    let _ = filho.kill();
    let _ = filho.wait();
    let raiz = raiz.unwrap();
    assert_eq!(raiz.status, 303);
    assert_eq!(raiz.cabecalho("Location"), Some("/editor/turmas.html"));
    assert_eq!(eu.unwrap().status, 401);
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn corrigir_um_escreve_a_nota_em_json() {
    let p = pasta("corrigir-um");
    let soma = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../exemplos/exercicios/soma/exercicio.toml");
    let resposta = p.join("ana.gandr");
    std::fs::write(
        &resposta,
        "var n = leia.inteiro();\nvar soma = 0;\npara i de 1 até n {\n    soma += leia.inteiro();\n}\nescreva(soma);\n",
    )
    .unwrap();
    let saida = gandr()
        .args(["turmas", "corrigir-um"])
        .arg(&soma)
        .arg(&resposta)
        .output()
        .unwrap();
    assert!(saida.status.success(), "{}", texto(&saida));
    let j = gandr_turmas::json::Json::ler(String::from_utf8_lossy(&saida.stdout).trim()).unwrap();
    assert_eq!(j.obter("nota").and_then(|n| n.numero()), Some(10.0));
    assert!(j.obter("detalhes").and_then(|d| d.obter("casos")).is_some());
    let errado = gandr()
        .args(["turmas", "corrigir-um", "nao-existe.toml"])
        .arg(&resposta)
        .output()
        .unwrap();
    assert_eq!(errado.status.code(), Some(1));
    let uso = gandr().args(["turmas", "corrigir-um"]).output().unwrap();
    assert_eq!(uso.status.code(), Some(64));
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn instituicoes_e_exclusao_de_conta() {
    let p = pasta("instituicoes");
    let exemplo = gandr().args(["turmas", "exemplo"]).output().unwrap();
    let config = p.join("turmas.toml");
    std::fs::write(&config, exemplo.stdout).unwrap();
    let rodar = |args: &[&str]| {
        gandr()
            .arg("turmas")
            .args(&args[..2])
            .arg("--config")
            .arg(&config)
            .args(&args[2..])
            .output()
            .unwrap()
    };
    let r = rodar(&["instituicao", "listar"]);
    assert!(r.status.success(), "{}", texto(&r));
    assert!(texto(&r).contains("nenhuma instituição"));
    let r = rodar(&["instituicao", "criar", "--nome", "UERJ"]);
    assert!(
        texto(&r).contains("instituição 1 criada: UERJ"),
        "{}",
        texto(&r)
    );
    let r = rodar(&["instituicao", "criar", "--nome", "UERJ"]);
    assert!(!r.status.success());

    let r = gandr()
        .args(["turmas", "professor", "--config"])
        .arg(&config)
        .args([
            "--nome",
            "Ana Lima",
            "--email",
            "ana@escola.br",
            "--instituicao",
            "1",
        ])
        .output()
        .unwrap();
    assert!(r.status.success(), "{}", texto(&r));
    let r = gandr()
        .args(["turmas", "professor", "--config"])
        .arg(&config)
        .args(["--email", "ana@escola.br", "--instituicao", "7"])
        .output()
        .unwrap();
    assert!(
        texto(&r).contains("não existe instituição de número 7"),
        "{}",
        texto(&r)
    );
    let r = rodar(&["instituicao", "listar"]);
    assert!(
        texto(&r).contains("UERJ  (1 contas, 0 turmas)"),
        "{}",
        texto(&r)
    );

    let r = rodar(&["conta", "excluir", "--email", "ana@escola.br"]);
    assert!(r.status.success(), "{}", texto(&r));
    assert!(texto(&r).contains("conta de ana@escola.br excluída"));
    let r = rodar(&["conta", "excluir", "--email", "ana@escola.br"]);
    assert!(texto(&r).contains("não há conta"), "{}", texto(&r));
    let r = rodar(&["instituicao", "listar"]);
    assert!(
        texto(&r).contains("UERJ  (0 contas, 0 turmas)"),
        "{}",
        texto(&r)
    );
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn turmas_sem_comando_mostra_a_ajuda() {
    let saida = gandr().args(["turmas"]).output().unwrap();
    assert_eq!(saida.status.code(), Some(64));
    assert!(String::from_utf8_lossy(&saida.stderr).contains("gandr turmas professor"));
}

/// `exemplo --endereco http://localhost:PORTA` com o turmas.toml na raiz do
/// repositório sobe como está, com o exercício soma que vem no repositório.
#[cfg(unix)]
#[test]
fn exemplo_local_sobe_na_raiz_do_repositorio() {
    let p = pasta("local");
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::os::unix::fs::symlink(repo.join("exemplos"), p.join("exemplos")).unwrap();
    let exemplo = gandr()
        .args(["turmas", "exemplo", "--endereco", "http://localhost:8099/"])
        .output()
        .unwrap();
    assert!(exemplo.status.success(), "{}", texto(&exemplo));
    let toml = String::from_utf8(exemplo.stdout).unwrap();
    assert!(
        toml.contains("endereco = \"http://localhost:8099\""),
        "{toml}"
    );
    assert!(toml.contains("escutar = \"127.0.0.1:8099\""), "{toml}");
    let config = p.join("turmas.toml");
    std::fs::write(&config, toml).unwrap();

    let criar = gandr()
        .args(["turmas", "professor", "--config"])
        .arg(&config)
        .args(["--nome", "Gabriel André", "--email", "gab@teste.br"])
        .output()
        .unwrap();
    assert!(criar.status.success(), "{}", texto(&criar));
    assert!(
        texto(&criar).contains("http://localhost:8099/editor/turmas.html#senha="),
        "{}",
        texto(&criar)
    );

    let mut filho = gandr()
        .args(["turmas", "servir", "--config"])
        .arg(&config)
        .args(["--escutar", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut leitor = BufReader::new(filho.stdout.take().unwrap());
    let mut saida = String::new();
    for _ in 0..3 {
        leitor.read_line(&mut saida).unwrap();
    }
    let _ = filho.kill();
    let _ = filho.wait();
    assert!(saida.contains("escutando em http://127.0.0.1:"), "{saida}");
    assert!(saida.contains("1 exercício(s)"), "{saida}");

    let errado = gandr()
        .args(["turmas", "exemplo", "--endereco", "localhost:8080"])
        .output()
        .unwrap();
    assert!(!errado.status.success());
    assert!(texto(&errado).contains("http://"), "{}", texto(&errado));
    let _ = std::fs::remove_dir_all(&p);
}

/// `demonstracao` monta a turma cheia, roda de novo sem duplicar, deixa a
/// turma de verdade do professor como está, o aluno entra com a senha
/// impressa e `--apagar` limpa só o que é da demonstração.
#[test]
fn demonstracao_roda_de_novo_sem_duplicar_e_apaga() {
    use gandr_turmas::banco::Banco;
    let p = pasta("demonstracao");
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let exemplo = gandr()
        .args(["turmas", "exemplo", "--endereco", "http://localhost:8099"])
        .output()
        .unwrap();
    let exercicios = repo.join("exemplos/exercicios");
    let toml = String::from_utf8(exemplo.stdout).unwrap().replace(
        "exemplos/exercicios/soma/exercicio.toml",
        &exercicios
            .join("soma/exercicio.toml")
            .display()
            .to_string()
            .replace('\\', "/"),
    );
    let config = p.join("turmas.toml");
    std::fs::write(&config, toml).unwrap();
    let demonstracao = |extra: &[&str]| {
        gandr()
            .args(["turmas", "demonstracao", "--config"])
            .arg(&config)
            .arg("--exercicios")
            .arg(&exercicios)
            .args(extra)
            .output()
            .unwrap()
    };

    let sem_conta = demonstracao(&["--professor", "gab@teste.br"]);
    assert!(!sem_conta.status.success());
    assert!(
        texto(&sem_conta).contains("gandr turmas professor"),
        "{}",
        texto(&sem_conta)
    );
    let criar = gandr()
        .args(["turmas", "professor", "--config"])
        .arg(&config)
        .args(["--nome", "Gabriel André", "--email", "gab@teste.br"])
        .output()
        .unwrap();
    assert!(criar.status.success(), "{}", texto(&criar));

    // uma turma de verdade do professor, com um aluno de verdade
    let real = {
        let b = Banco::abrir_dados(&p.join("dados")).unwrap();
        let (prof, _) = b.conta_por_email("gab@teste.br").unwrap();
        let t = b
            .criar_turma("Estruturas de Dados", None, None, &prof, 1)
            .unwrap();
        let id = b
            .criar_conta("Paula Neri", "paula@escola.br", "aluno", None, 1)
            .unwrap();
        let paula = b.conta(id).unwrap();
        assert!(b.entrar_na_turma(&t.id, &paula, "aluno", None, 1).unwrap());
        t.id
    };

    let primeira = demonstracao(&["--professor", "gab@teste.br"]);
    assert!(primeira.status.success(), "{}", texto(&primeira));
    let saida = texto(&primeira);
    assert!(
        saida.contains("16 alunos, 3 atividades, 42 entregas"),
        "{saida}"
    );
    assert!(saida.contains("ana.souza@demonstracao.invalid"), "{saida}");
    let senha_velha = saida
        .split("senha dos alunos da demonstração: ")
        .nth(1)
        .and_then(|r| r.lines().next())
        .unwrap()
        .to_string();
    let segunda = demonstracao(&["--professor", "gab@teste.br"]);
    assert!(segunda.status.success(), "{}", texto(&segunda));
    let saida = texto(&segunda);
    assert!(
        saida.contains("a demonstração anterior foi apagada"),
        "{saida}"
    );
    let senha = saida
        .split("senha dos alunos da demonstração: ")
        .nth(1)
        .and_then(|r| r.lines().next())
        .unwrap()
        .to_string();
    assert_ne!(senha, senha_velha);
    {
        let b = Banco::abrir_dados(&p.join("dados")).unwrap();
        let demo = b.turmas_de_demonstracao().unwrap();
        assert_eq!(demo.len(), 1, "{demo:?}");
        assert_eq!(b.membros(&demo[0]).len(), 17);
        assert_eq!(b.membros(&real).len(), 2);
        let pastas: Vec<_> = std::fs::read_dir(p.join("dados/exercicios"))
            .unwrap()
            .flatten()
            .collect();
        assert_eq!(pastas.len(), 1);
    }

    // o aluno entra com a senha impressa
    let mut filho = gandr()
        .args(["turmas", "servir", "--config"])
        .arg(&config)
        .args(["--escutar", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut leitor = BufReader::new(filho.stdout.take().unwrap());
    let mut linha = String::new();
    leitor.read_line(&mut linha).unwrap();
    std::thread::spawn(move || std::io::copy(&mut leitor, &mut std::io::sink()));
    let endereco = linha
        .split("http://")
        .nth(1)
        .and_then(|r| r.split_whitespace().next())
        .unwrap_or_else(|| panic!("saída inesperada: {linha:?}"))
        .to_string();
    let entrar = |senha: &str| {
        gandr_turmas::http::requisitar(
            "POST",
            &format!("http://{endereco}/conta/api/entrar"),
            &[("content-type", "application/json")],
            format!(r#"{{"email":"isabela.costa@demonstracao.invalid","senha":"{senha}"}}"#)
                .as_bytes(),
        )
        .unwrap()
    };
    let velha = entrar(&senha_velha);
    let r = entrar(&senha);
    let cookie = r
        .cabecalho("Set-Cookie")
        .and_then(|c| c.split(';').next())
        .unwrap_or_default()
        .to_string();
    let turmas = gandr_turmas::http::requisitar(
        "GET",
        &format!("http://{endereco}/conta/api/turmas"),
        &[("cookie", &cookie)],
        &[],
    );
    let _ = filho.kill();
    let _ = filho.wait();
    assert_eq!(velha.status, 401);
    assert_eq!(r.status, 200, "{}", r.corpo_texto());
    let turmas = turmas.unwrap().corpo_texto();
    assert!(
        turmas.contains("Algoritmos I, turma A (demonstração)"),
        "{turmas}"
    );

    let apagar = demonstracao(&["--apagar"]);
    assert!(apagar.status.success(), "{}", texto(&apagar));
    assert!(
        texto(&apagar).contains("1 turma(s) e 16 conta(s)"),
        "{}",
        texto(&apagar)
    );
    let b = Banco::abrir_dados(&p.join("dados")).unwrap();
    assert!(b.turmas_de_demonstracao().unwrap().is_empty());
    assert!(b
        .conta_por_email("ana.souza@demonstracao.invalid")
        .is_none());
    assert_eq!(b.membros(&real).len(), 2);
    assert!(b.conta_por_email("gab@teste.br").is_some());
    assert_eq!(
        std::fs::read_dir(p.join("dados/exercicios"))
            .unwrap()
            .count(),
        0
    );
    drop(b);
    let _ = std::fs::remove_dir_all(&p);
}

/// O pacote de turmas: sem configuração escrita, a primeira vez cria tudo e a
/// segunda não pergunta nada.
#[test]
fn iniciar_sobe_o_pacote_sem_configurar() {
    let p = pasta("iniciar");
    std::fs::create_dir_all(p.join("editor")).unwrap();
    std::fs::write(p.join("editor/index.html"), "<html></html>").unwrap();
    let banco = p.join("exercicios/soma");
    std::fs::create_dir_all(&banco).unwrap();
    let soma = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../exemplos/exercicios/soma");
    for a in std::fs::read_dir(&soma).unwrap().flatten() {
        if a.path().is_file() {
            std::fs::copy(a.path(), banco.join(a.file_name())).unwrap();
        }
    }
    let porta = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
        .to_string();
    let iniciar = |extras: &[&str], entrada: &str| {
        use std::io::Write;
        let mut c = gandr()
            .args(["turmas", "iniciar", "--so-neste-computador", "--porta"])
            .args([&porta, "--pasta"])
            .arg(&p)
            .args(extras)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        c.stdin
            .take()
            .unwrap()
            .write_all(entrada.as_bytes())
            .unwrap();
        let mut tudo = String::new();
        for l in BufReader::new(c.stdout.take().unwrap()).lines() {
            let l = l.unwrap();
            tudo.push_str(&l);
            tudo.push('\n');
            if l.contains("Deixe esta janela aberta") {
                break;
            }
        }
        (c, tudo)
    };

    // responde as perguntas; o e-mail errado é perguntado de novo
    let (mut c, tela) = iniciar(&[], "Ana Lima\nana\nAna Lima\nana@escola.br\n");
    let aberta = std::net::TcpStream::connect(format!("127.0.0.1:{porta}")).is_ok();
    // com a porta ocupada, a segunda janela explica e sai
    let outra = gandr()
        .args(["turmas", "iniciar", "--so-neste-computador", "--porta"])
        .args([&porta, "--pasta"])
        .arg(&p)
        .output()
        .unwrap();
    let _ = c.kill();
    let _ = c.wait();
    assert!(aberta, "{tela}");
    assert!(tela.contains("Vamos de novo"), "{tela}");
    assert!(
        tela.contains(&format!(
            "Escolher a senha de Ana Lima: http://localhost:{porta}/editor/turmas.html#senha="
        )),
        "{tela}"
    );
    assert_eq!(outra.status.code(), Some(1));
    assert!(
        texto(&outra).contains("já está em uso"),
        "{}",
        texto(&outra)
    );
    assert!(p.join("dados/turmas.sqlite").is_file());

    let (mut c, tela) = iniciar(&[], "");
    let _ = c.kill();
    let _ = c.wait();
    assert!(!tela.contains("Primeira vez"), "{tela}");
    assert!(tela.contains("Escolher a senha de Ana Lima"), "{tela}");

    // fora da pasta do pacote, diz o que fazer
    let vazia = pasta("iniciar-vazia");
    let s = gandr()
        .args(["turmas", "iniciar", "--pasta"])
        .arg(&vazia)
        .output()
        .unwrap();
    assert_eq!(s.status.code(), Some(1));
    assert!(
        texto(&s).contains("sem tirar ele da pasta"),
        "{}",
        texto(&s)
    );
    let _ = std::fs::remove_dir_all(&p);
    let _ = std::fs::remove_dir_all(&vazia);
}
