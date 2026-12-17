//! `gandr lti chaves`, `gandr lti exemplo` e `gandr lti servir` de ponta a
//! ponta (o fluxo LTI completo é testado em crates/gandr_turmas/tests).

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn gandr() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gandr"))
}

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("gandr-cli-lti-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn chaves_exemplo_e_servidor() {
    let p = pasta("servir");
    let saida = gandr()
        .args(["lti", "chaves", "--saida"])
        .arg(p.join("chaves"))
        .args(["--bits", "1024", "--teste"])
        .output()
        .unwrap();
    assert!(
        saida.status.success(),
        "{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    let privada = std::fs::read_to_string(p.join("chaves/ferramenta.json")).unwrap();
    assert!(privada.contains("\"d\":") && privada.contains("\"kid\":\"gandr-"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let modo = std::fs::metadata(p.join("chaves/ferramenta.json"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(
            modo & 0o077,
            0,
            "a chave privada não pode ser lida por outros"
        );
    }
    let jwks = std::fs::read_to_string(p.join("chaves/jwks.json")).unwrap();
    assert!(jwks.contains("\"keys\"") && !jwks.contains("\"d\":"));
    assert!(std::fs::read_to_string(p.join("chaves/ferramenta.pem"))
        .unwrap()
        .starts_with("-----BEGIN PUBLIC KEY-----"));
    // não troca a chave sem querer
    let de_novo = gandr()
        .args(["lti", "chaves", "--saida"])
        .arg(p.join("chaves"))
        .args(["--bits", "1024", "--teste"])
        .output()
        .unwrap();
    assert!(!de_novo.status.success());
    assert!(String::from_utf8_lossy(&de_novo.stderr).contains("--substituir"));
    // chave fraca recusada
    let fraca = gandr()
        .args(["lti", "chaves", "--bits", "1024"])
        .output()
        .unwrap();
    assert!(!fraca.status.success());

    // o exemplo, ajustado para a pasta do teste
    let exemplo = gandr().args(["lti", "exemplo"]).output().unwrap();
    let exemplo = String::from_utf8(exemplo.stdout).unwrap();
    assert!(exemplo.contains("[[plataforma]]"));
    let soma = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../exemplos/exercicios/soma/exercicio.toml");
    let toml = exemplo.replace(
        "exercicios/soma/exercicio.toml",
        &soma.display().to_string(),
    );
    std::fs::write(p.join("lti.toml"), toml).unwrap();
    let mut filho = gandr()
        .args(["lti", "servir", "--config"])
        .arg(p.join("lti.toml"))
        .args(["--escutar", "127.0.0.1:0"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut leitor = BufReader::new(filho.stdout.take().unwrap());
    let mut linha = String::new();
    leitor.read_line(&mut linha).unwrap();
    // o resto da saída é lido à parte, para o servidor nunca esbarrar num cano fechado
    std::thread::spawn(move || std::io::copy(&mut leitor, &mut std::io::sink()));
    let endereco = linha
        .split("http://")
        .nth(1)
        .and_then(|r| r.split_whitespace().next())
        .unwrap_or_else(|| panic!("saída inesperada: {linha:?}"))
        .to_string();
    let pagina = gandr_turmas::http::requisitar("GET", &format!("http://{endereco}/lti"), &[], &[]);
    let jwks_servido = gandr_turmas::http::requisitar(
        "GET",
        &format!("http://{endereco}/.well-known/jwks.json"),
        &[],
        &[],
    );
    let _ = filho.kill();
    let _ = filho.wait();
    let pagina = pagina.unwrap().corpo_texto();
    assert!(pagina.contains("Soma de uma lista de números"), "{pagina}");
    assert!(pagina.contains("https://gandr.escola.edu.br/lti/login"));
    let servido = jwks_servido.unwrap().corpo_texto();
    assert_eq!(format!("{servido}\n"), jwks);
    let _ = std::fs::remove_dir_all(&p);
}

#[test]
fn servir_com_lti_toml_errado() {
    let p = pasta("errado");
    std::fs::write(
        p.join("lti.toml"),
        "[ferramenta]\nchave = \"chaves/ferramenta.json\"\n",
    )
    .unwrap();
    let saida = gandr()
        .args(["lti", "servir", "--config"])
        .arg(p.join("lti.toml"))
        .output()
        .unwrap();
    assert!(!saida.status.success());
    let erro = String::from_utf8_lossy(&saida.stderr);
    assert!(
        erro.contains("erro[E2200]") && erro.contains("endereco"),
        "{erro}"
    );
    let saida = gandr().args(["lti"]).output().unwrap();
    assert_eq!(saida.status.code(), Some(64));
    let _ = std::fs::remove_dir_all(&p);
}
