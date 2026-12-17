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
        "exercicios/soma/exercicio.toml",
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
fn turmas_sem_comando_mostra_a_ajuda() {
    let saida = gandr().args(["turmas"]).output().unwrap();
    assert_eq!(saida.status.code(), Some(64));
    assert!(String::from_utf8_lossy(&saida.stderr).contains("gandr turmas professor"));
}
