//! A linha de comando de ponta a ponta: `-c`, `-`, `--`, `--nível`,
//! `--medir` e `--semente`.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn gandr(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(args)
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn gandr_com_entrada(args: &[&str], entrada: &str) -> Output {
    let mut filho = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(args)
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    filho
        .stdin
        .take()
        .unwrap()
        .write_all(entrada.as_bytes())
        .unwrap();
    filho.wait_with_output().unwrap()
}

fn texto(v: &[u8]) -> String {
    String::from_utf8_lossy(v).to_string()
}

#[test]
fn codigo_na_linha_de_comando() {
    let s = gandr(&["-c", "escreva(1 + 2)"]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert_eq!(texto(&s.stdout), "3\n");
    // os erros apontam para -c
    let s = gandr(&["-c", "escreva(x)"]);
    assert_eq!(s.status.code(), Some(1));
    assert!(
        texto(&s.stderr).contains("--> -c:1:9"),
        "{}",
        texto(&s.stderr)
    );
}

#[test]
fn programa_pela_entrada_padrao() {
    let s = gandr_com_entrada(&["-"], "var n = 6\nescreva(n * 7)\n");
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert_eq!(texto(&s.stdout), "42\n");
}

#[test]
fn separador_de_argumentos() {
    let prog = "importar sistema\nescreva(sistema.argumentos())";
    let s = gandr(&["-c", prog, "a", "--", "b"]);
    assert_eq!(texto(&s.stdout), "[\"a\", \"b\"]\n");
    // depois de --, até as opções do gandr vão para o programa
    let s = gandr(&["-c", prog, "--", "--medir", "-c"]);
    assert_eq!(texto(&s.stdout), "[\"--medir\", \"-c\"]\n");
    assert!(texto(&s.stderr).is_empty(), "{}", texto(&s.stderr));
}

#[test]
fn nivel_imposto() {
    let s = gandr(&[
        "--nível",
        "algoritmos1",
        "-c",
        "var d = {\"a\": 1}\nescreva(d)",
    ]);
    assert_eq!(s.status.code(), Some(1));
    assert!(texto(&s.stderr).contains("E2050"), "{}", texto(&s.stderr));
    // o nível vale mesmo se o arquivo declarar outro
    let s = gandr(&[
        "--nivel",
        "algoritmos1",
        "-c",
        "#nível completo\nvar d = {\"a\": 1}\nescreva(d)",
    ]);
    assert_eq!(s.status.code(), Some(1));
    let s = gandr(&["--nível", "poo", "-c", "var d = {\"a\": 1}\nescreva(d)"]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    let s = gandr(&["--nível", "doutorado", "-c", "escreva(1)"]);
    assert_eq!(s.status.code(), Some(64));
    assert!(texto(&s.stderr).contains("nível desconhecido"));
}

#[test]
fn medicao_do_programa_inteiro() {
    let prog = "var v = [3, 1, 2]\nse v[0] > v[1] { v[0], v[1] = v[1], v[0] }\nescreva(v)";
    let s = gandr(&["--medir", "-c", prog]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert_eq!(texto(&s.stdout), "[1, 3, 2]\n");
    let err = texto(&s.stderr);
    assert!(err.starts_with("Medição: 1 comparação, 1 troca,"), "{err}");
    assert!(err.trim_end().ends_with(" ms"), "{err}");
}

#[test]
fn semente_repete_a_sequencia() {
    let prog = "escreva(aleatório.inteiro(1, 1000000), aleatório.inteiro(1, 1000000))";
    let a = gandr(&["--semente", "42", "-c", prog]);
    let b = gandr(&["--semente", "42", "-c", prog]);
    let c = gandr(&["--semente", "43", "-c", prog]);
    assert!(a.status.success(), "{}", texto(&a.stderr));
    assert_eq!(a.stdout, b.stdout);
    assert_ne!(a.stdout, c.stdout);
    // a mesma sequência de aleatório.semente(42)
    let d = gandr(&["-c", &format!("aleatório.semente(42)\n{prog}")]);
    assert_eq!(a.stdout, d.stdout);
    let s = gandr(&["--semente", "x", "-c", prog]);
    assert_eq!(s.status.code(), Some(64));
}

#[test]
fn arquivo_inexistente_em_portugues() {
    let s = gandr(&["nao-existe.gandr"]);
    assert_eq!(s.status.code(), Some(66));
    assert!(texto(&s.stderr).contains("o arquivo não existe"));
}

#[test]
fn ajuda_lista_as_opcoes() {
    let s = gandr(&["--ajuda"]);
    let t = texto(&s.stdout);
    for o in ["-c <código>", "--nível", "--medir", "--semente", "gandr - "] {
        assert!(t.contains(o), "falta {o} na ajuda");
    }
}

#[test]
fn modo_interativo_com_comandos_e_historico() {
    let hist = std::env::temp_dir().join(format!("gandr-hist-{}", std::process::id()));
    let _ = std::fs::remove_file(&hist);
    let mut filho = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg("repl")
        .env("NO_COLOR", "1")
        .env("GANDR_HISTORICO", &hist)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    filho
        .stdin
        .take()
        .unwrap()
        .write_all(
            b"var a = [1, 2]\n:tipo a[0] + 0.5\n10 / 0\n:erro\n:memoria\n\"oi\"\n:limpar\n:tipo a\n:sair\n",
        )
        .unwrap();
    let s = filho.wait_with_output().unwrap();
    let out = texto(&s.stdout);
    let err = texto(&s.stderr);
    assert!(out.contains(">> real\n"), "{out}");
    // :erro explica o último erro: código, mensagem e explicação longa
    assert!(out.contains("E3002: divisão por zero"), "{out}");
    assert!(out.contains("Verifique o divisor"), "{out}");
    assert!(
        out.contains("a = → #1") && out.contains("#1 vetor [1, 2]"),
        "{out}"
    );
    // sem terminal, sem cores
    assert!(
        out.contains(">> \"oi\"\n") && !out.contains("\x1b["),
        "{out}"
    );
    assert!(out.contains("(tudo esquecido)"));
    assert!(err.contains("`a` não foi definido"), "{err}");
    let h = std::fs::read_to_string(&hist).unwrap();
    assert!(h.starts_with("var a = [1, 2]\n:tipo a[0] + 0.5\n"), "{h}");
    let _ = std::fs::remove_file(&hist);
}
