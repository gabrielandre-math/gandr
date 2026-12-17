//! `gandr compilar --para c`: os programas da conformidade que cabem no
//! subconjunto do back-end C são traduzidos, compilados pelo `cc` do sistema
//! e executados; a saída precisa ser a mesma de `NOME.saida`.
//!
//! Sem um compilador de C na máquina, a parte que compila é pulada com um
//! aviso (a tradução continua testada).

use gandr_cli::ler_do_disco;
use gandr_cli::traducao::gerar_c;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn programas(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut entradas: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    entradas.sort();
    for p in entradas {
        if p.is_dir() {
            if !p
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with('_'))
            {
                programas(&p, saida);
            }
        } else if p.extension().is_some_and(|e| e == "gandr") {
            saida.push(p);
        }
    }
}

fn compilador() -> Option<String> {
    let cc = std::env::var("CC")
        .ok()
        .filter(|c| !c.trim().is_empty())
        .unwrap_or_else(|| "cc".into());
    let ok = Command::new(&cc)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    ok.then_some(cc)
}

fn texto(v: &[u8]) -> String {
    String::from_utf8_lossy(v).to_string()
}

#[test]
fn conformidade_no_subconjunto_compila_e_roda_igual() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    let mut lista = Vec::new();
    programas(&raiz, &mut lista);
    let cc = compilador();
    if cc.is_none() {
        eprintln!("aviso: nenhum compilador de C encontrado (cc ou CC); só a tradução foi testada");
    }
    let pasta = std::env::temp_dir().join(format!("gandr_c_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let mut traduzidos = 0;
    let mut rodados = 0;
    let mut falhas = Vec::new();
    for p in &lista {
        // os que terminam em erro ficam com a máquina virtual
        if p.with_extension("erros").exists() {
            continue;
        }
        let nome = p.file_stem().unwrap().to_string_lossy().to_string();
        let r = gerar_c(p, &ler_do_disco);
        let Some(c) = r.c else {
            // fora do subconjunto: só códigos E41xx, nunca outra falha
            let outros: Vec<_> = r
                .diagnosticos
                .iter()
                .filter(|d| d.eh_erro() && !d.codigo.starts_with("E41"))
                .map(|d| format!("{} {}", d.codigo, d.mensagem))
                .collect();
            if !outros.is_empty() || r.diagnosticos.is_empty() {
                falhas.push(format!("{nome}: não traduziu: {outros:?}"));
            }
            continue;
        };
        traduzidos += 1;
        let Some(cc) = &cc else { continue };
        let arquivo_c = pasta.join(format!("{nome}.c"));
        let exe = pasta.join(&nome);
        std::fs::write(&arquivo_c, &c).unwrap();
        let s = Command::new(cc)
            .args(["-std=c99", "-O0", "-w", "-o"])
            .arg(&exe)
            .arg(&arquivo_c)
            .arg("-lm")
            .output()
            .unwrap();
        if !s.status.success() {
            falhas.push(format!("{nome}: o cc recusou:\n{}", texto(&s.stderr)));
            continue;
        }
        let entrada = ler_do_disco(&p.with_extension("entrada")).unwrap_or_default();
        let mut filho = Command::new(&exe)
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
        let saida = filho.wait_with_output().unwrap();
        let esperado = ler_do_disco(&p.with_extension("saida")).unwrap_or_default();
        if !saida.status.success() || texto(&saida.stdout) != esperado {
            falhas.push(format!(
                "{nome}: saída diferente\n--- esperado ---\n{esperado}\n--- obtido ---\n{}{}",
                texto(&saida.stdout),
                texto(&saida.stderr)
            ));
        }
        rodados += 1;
    }
    let _ = std::fs::remove_dir_all(&pasta);
    eprintln!("back-end C: {traduzidos} programas traduzidos, {rodados} compilados e executados");
    assert!(traduzidos >= 55, "só {traduzidos} programas traduziram");
    if cc.is_some() {
        assert_eq!(rodados, traduzidos);
    }
    assert!(falhas.is_empty(), "{}", falhas.join("\n\n"));
}

fn gandr(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn fora_do_subconjunto_da_diagnostico_com_codigo() {
    let pasta = std::env::temp_dir().join(format!("gandr_c_fora_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let prog = pasta.join("p.gandr");
    std::fs::write(
        &prog,
        "var d = {\"a\": 1};\nvar f = (x: inteiro) => x * 2;\nescreva(d, f(2));\n",
    )
    .unwrap();
    let s = gandr(&["compilar", "--para", "c", prog.to_str().unwrap()]);
    assert_eq!(s.status.code(), Some(1));
    let erro = texto(&s.stderr);
    assert!(erro.contains("erro[E4101]: dicionário"), "{erro}");
    assert!(erro.contains("erro[E4101]: função anônima"), "{erro}");
    assert!(erro.contains("p.gandr:1:9"), "{erro}");
    assert!(!pasta.join("p.c").exists());
    let s = gandr(&["explicar", "E4101"]);
    assert!(s.status.success());
    assert!(texto(&s.stdout).contains("back-end C"));
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn gera_c_legivel_e_constroi() {
    let pasta = std::env::temp_dir().join(format!("gandr_c_gera_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(&pasta).unwrap();
    let prog = pasta.join("conta.gandr");
    std::fs::write(
        &prog,
        "função fatorial(n: inteiro): inteiro {\n    se n <= 1 { retorna 1; }\n    retorna n * fatorial(n - 1);\n}\nescreva(fatorial(20));\nescreva(fatorial(21));\n",
    )
    .unwrap();
    let saida_c = pasta.join("conta.c");
    let s = gandr(&[
        "compilar",
        "--para",
        "c",
        prog.to_str().unwrap(),
        "-o",
        saida_c.to_str().unwrap(),
    ]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    let c = std::fs::read_to_string(&saida_c).unwrap();
    // uma função de C por função do Gandr, com a linha do fonte em comentário
    assert!(c.contains("static int64_t fatorial(int64_t n)"), "{c}");
    assert!(c.contains("/* 3: retorna n * fatorial(n - 1); */"), "{c}");
    assert!(c.contains("int main("), "{c}");
    if compilador().is_none() {
        eprintln!("aviso: nenhum compilador de C encontrado; --construir não foi testado");
        let _ = std::fs::remove_dir_all(&pasta);
        return;
    }
    let exe = pasta.join("conta");
    let s = gandr(&[
        "compilar",
        "--para",
        "c",
        "--construir",
        prog.to_str().unwrap(),
        "-o",
        exe.to_str().unwrap(),
    ]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    let s = Command::new(&exe).output().unwrap();
    // 21! estoura o inteiro: o mesmo erro da máquina virtual, com o lugar
    assert_eq!(texto(&s.stdout), "2432902008176640000\n");
    assert_eq!(s.status.code(), Some(2));
    let erro = texto(&s.stderr);
    assert!(erro.contains("erro[E3001]"), "{erro}");
    assert!(erro.contains("conta.gandr:3:"), "{erro}");
    let _ = std::fs::remove_dir_all(&pasta);
}

/// Os programas que param com E3026 (estouro de `byte`, `short`, `int`,
/// `float`...) param do mesmo jeito em C: a mesma saída até o erro, o
/// código E3026 e o mesmo texto do estouro.
#[test]
fn estouro_de_tipo_com_tamanho_para_igual_em_c() {
    let pasta =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade/41_tipos_com_tamanho");
    let mut lista = Vec::new();
    programas(&pasta, &mut lista);
    lista.retain(|p| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("estouro_"))
    });
    let Some(cc) = compilador() else {
        eprintln!("aviso: nenhum compilador de C encontrado; o teste de estouro foi pulado");
        return;
    };
    let dir = std::env::temp_dir().join(format!("gandr_c_estouro_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut rodados = 0;
    for p in &lista {
        let nome = p.file_stem().unwrap().to_string_lossy().to_string();
        let r = gerar_c(p, &ler_do_disco);
        // classes ficam fora do back-end C
        let Some(c) = r.c else { continue };
        let arquivo_c = dir.join(format!("{nome}.c"));
        let exe = dir.join(&nome);
        std::fs::write(&arquivo_c, &c).unwrap();
        let s = Command::new(&cc)
            .args(["-std=c99", "-O0", "-w", "-o"])
            .arg(&exe)
            .arg(&arquivo_c)
            .arg("-lm")
            .output()
            .unwrap();
        assert!(s.status.success(), "{nome}: {}", texto(&s.stderr));
        let saida = Command::new(&exe).output().unwrap();
        assert_eq!(saida.status.code(), Some(2), "{nome}");
        let esperado = ler_do_disco(&p.with_extension("saida")).unwrap_or_default();
        assert_eq!(texto(&saida.stdout), esperado, "{nome}");
        let erro = texto(&saida.stderr);
        let erros_vm = ler_do_disco(&p.with_extension("erros")).unwrap_or_default();
        let primeira_vm = erros_vm.lines().next().unwrap_or_default();
        assert!(erro.starts_with("erro[E3026]: estouro: "), "{nome}: {erro}");
        if !nome.contains("float") {
            // o texto do estouro de inteiro é o mesmo da máquina
            assert_eq!(
                erro.lines().next().unwrap_or_default(),
                primeira_vm,
                "{nome}"
            );
        }
        rodados += 1;
    }
    assert!(
        rodados >= 6,
        "só {rodados} programas de estouro couberam no C"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
