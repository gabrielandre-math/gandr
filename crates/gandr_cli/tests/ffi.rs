//! Blocos `externo`: chamadas a bibliotecas nativas pela FFI da máquina.
//!
//! No Linux o teste chama funções da libc (`strlen`, `abs`, `getenv`) e da
//! libm (`cos`, `pow`, `fmax`, `ldexp`) pelo `gandr` de verdade, com e sem a
//! permissão, pelo `pacote.toml` e num executável gerado por `gandr
//! compilar`. A recusa no modo isolado fica na conformidade
//! (`37_externo`).

#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PROGRAMA: &str = r#"externo "c" {
    função strlen(s: texto): inteiro;
    função abs(x: inteiro32): inteiro32;
    função labs(x: inteiro): inteiro;
    função getenv(nome: texto): texto;
}

externo "m" {
    função cos(x: real): real;
    função pow(base: real, expoente: real): real;
    função fmax(a: real, b: real): real;
    função ldexp(x: real, e2: inteiro32): real;
}

// strlen conta bytes: o "á" ocupa dois em UTF-8
escreva(strlen("olá, mundo"));
escreva(abs(-42), labs(-5000000000));
escreva(cos(0.0), pow(2.0, 10.0), fmax(1.5, -3.0));
escreva(ldexp(0.75, 4));
escreva(getenv("GANDR_TESTE_FFI"));
escreva(strlen(getenv("GANDR_TESTE_FFI_NAO_EXISTE")));
"#;

const SAIDA: &str = "11\n42 5000000000\n1.0 1024.0 1.5\n12.0\nvalor de teste\n0\n";

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("gandr_ffi_{nome}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn gandr(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(args)
        .env("GANDR_TESTE_FFI", "valor de teste")
        .env("NO_COLOR", "1")
        .output()
        .unwrap()
}

fn texto(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn gravar(dir: &Path, nome: &str, conteudo: &str) -> PathBuf {
    let p = dir.join(nome);
    std::fs::write(&p, conteudo).unwrap();
    p
}

#[test]
fn chama_a_libc_e_a_libm_com_permissao() {
    let d = pasta("permitido");
    let p = gravar(&d, "prog.gandr", PROGRAMA);
    let s = gandr(&[
        "executar".as_ref(),
        "--permitir-ffi".as_ref(),
        p.as_os_str(),
    ]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert_eq!(texto(&s.stdout), SAIDA);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn sem_permissao_e_recusado() {
    let d = pasta("negado");
    let p = gravar(&d, "prog.gandr", PROGRAMA);
    let s = gandr(&[p.as_os_str()]);
    assert_eq!(s.status.code(), Some(2));
    let e = texto(&s.stderr);
    assert!(e.contains("E3120"), "{e}");
    assert!(e.contains("prog.gandr:1:1"), "{e}");
    assert!(e.contains("--permitir-ffi"), "{e}");
    assert_eq!(texto(&s.stdout), "");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn pacote_toml_da_a_permissao() {
    let d = pasta("pacote");
    gravar(
        &d,
        "pacote.toml",
        "[pacote]\nnome = \"ffi\"\nversão = \"0.1.0\"\n\n[permissões]\nffi = true\n",
    );
    let p = gravar(&d, "prog.gandr", PROGRAMA);
    let s = gandr(&[p.as_os_str()]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert_eq!(texto(&s.stdout), SAIDA);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn erros_da_biblioteca_apontam_para_o_bloco() {
    let d = pasta("erros");
    let p = gravar(
        &d,
        "prog.gandr",
        "escreva(\"antes\");\nexterno \"m\" {\n    função cosseno(x: real): real;\n}\nescreva(\"depois\");\n",
    );
    let s = gandr(&[
        "executar".as_ref(),
        "--permitir-ffi".as_ref(),
        p.as_os_str(),
    ]);
    assert_eq!(s.status.code(), Some(2));
    assert_eq!(texto(&s.stdout), "antes\n");
    let e = texto(&s.stderr);
    assert!(
        e.contains("E3121") && e.contains("cosseno") && e.contains("prog.gandr:2:1"),
        "{e}"
    );

    let p = gravar(
        &d,
        "prog2.gandr",
        "externo \"biblioteca_que_nao_existe\" {\n    função f(x: inteiro): inteiro;\n}\n",
    );
    let s = gandr(&[
        "executar".as_ref(),
        "--permitir-ffi".as_ref(),
        p.as_os_str(),
    ]);
    let e = texto(&s.stderr);
    assert!(
        e.contains("E3121") && e.contains("biblioteca_que_nao_existe"),
        "{e}"
    );

    let p = gravar(
        &d,
        "prog3.gandr",
        "externo \"c\" {\n    função abs(x: inteiro32): inteiro32;\n    função strlen(s: texto): inteiro;\n}\nescreva(strlen(\"a\\0b\"));\n",
    );
    let s = gandr(&[
        "executar".as_ref(),
        "--permitir-ffi".as_ref(),
        p.as_os_str(),
    ]);
    let e = texto(&s.stderr);
    assert!(e.contains("E3122") && e.contains("nulo"), "{e}");
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn executavel_compilado_leva_a_permissao() {
    let d = pasta("executavel");
    let p = gravar(&d, "prog.gandr", PROGRAMA);
    let sem = d.join("sem");
    let com = d.join("com");
    let s = gandr(&[
        "compilar".as_ref(),
        p.as_os_str(),
        "-o".as_ref(),
        sem.as_os_str(),
    ]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    let s = gandr(&[
        "compilar".as_ref(),
        "--permitir-ffi".as_ref(),
        p.as_os_str(),
        "-o".as_ref(),
        com.as_os_str(),
    ]);
    assert!(s.status.success(), "{}", texto(&s.stderr));

    let rodar = |exe: &Path| {
        Command::new(exe)
            .env("GANDR_TESTE_FFI", "valor de teste")
            .env("NO_COLOR", "1")
            .output()
            .unwrap()
    };
    let s = rodar(&com);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert_eq!(texto(&s.stdout), SAIDA);
    let s = rodar(&sem);
    assert_eq!(s.status.code(), Some(2));
    assert!(texto(&s.stderr).contains("E3120"));
    let _ = std::fs::remove_dir_all(&d);
}
