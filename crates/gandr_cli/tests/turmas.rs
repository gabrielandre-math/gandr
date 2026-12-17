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
        &soma.display().to_string(),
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
