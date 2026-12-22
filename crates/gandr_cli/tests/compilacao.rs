//! `gandr compilar`: a carga (o bytecode de todos os arquivos do programa)
//! vai e volta sem perder nada, e o executável gerado roda sozinho.
//!
//! O teste de ida e volta passa por toda a conformidade: cada programa é
//! compilado, gravado em bytes, lido de volta e executado a partir do que foi
//! lido. A saída e os erros (com linha e coluna) precisam ser os mesmos de
//! `NOME.saida` e `NOME.erros`.

use gandr_cli::executavel::{self, OpcoesCarga};
use gandr_cli::{compilar_projeto, executar_projeto, ler_do_disco, nova_vm, renderizar_no_projeto};
use gandr_diagnosticos::Estilo;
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

#[test]
fn ida_e_volta_em_toda_a_conformidade() {
    let raiz = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformidade");
    let mut lista = Vec::new();
    programas(&raiz, &mut lista);
    let mut falhas = Vec::new();
    let mut rodados = 0;
    for p in &lista {
        let texto = ler_do_disco(p).unwrap();
        let nome = p.file_name().unwrap().to_string_lossy().to_string();
        // os que não compilam não geram executável
        let Ok(projeto) = compilar_projeto(p, &nome, &texto, &ler_do_disco) else {
            continue;
        };
        let opcoes = OpcoesCarga::default();
        let bytes = executavel::empacotar(&projeto, &opcoes);
        let lido = match executavel::desempacotar(&bytes) {
            Ok(l) => l,
            Err(e) => {
                falhas.push(format!("{nome}: não leu de volta: {e}"));
                continue;
            }
        };
        if executavel::empacotar(&lido.projeto, &opcoes) != bytes {
            falhas.push(format!("{nome}: gravar de novo deu outros bytes"));
            continue;
        }
        let entrada = ler_do_disco(&p.with_extension("entrada")).unwrap_or_default();
        let passos = texto
            .lines()
            .next()
            .and_then(|l| l.trim().strip_prefix("// passos:"))
            .and_then(|n| n.trim().parse().ok())
            .unwrap_or(200_000_000u64);
        let captura = gandr_vm::Captura::com_entrada(&entrada);
        let saida = captura.saida.clone();
        let mut vm = nova_vm(Box::new(gandr_vm::Isolado::novo(captura)));
        vm.limite_passos = Some(passos);
        let r = executar_projeto(&mut vm, &lido.projeto);
        drop(vm);
        let mut erros: String = projeto
            .avisos
            .iter()
            .map(|d| renderizar_no_projeto(d, &projeto.modulos, Estilo::Simples) + "\n")
            .collect();
        if let Err(e) = r {
            if e.codigo != "E0000" {
                erros += &(renderizar_no_projeto(
                    &e.para_diagnostico(),
                    &lido.projeto.modulos,
                    Estilo::Simples,
                ) + "\n");
            }
        }
        let esperado = ler_do_disco(&p.with_extension("saida")).unwrap_or_default();
        let erros_esperados = ler_do_disco(&p.with_extension("erros")).unwrap_or_default();
        if *saida.borrow() != esperado {
            falhas.push(format!("{nome}: saída diferente:\n{}", saida.borrow()));
        }
        if erros != erros_esperados {
            falhas.push(format!(
                "{nome}: erros diferentes\n--- esperado ---\n{erros_esperados}\n--- obtido ---\n{erros}"
            ));
        }
        rodados += 1;
    }
    assert!(rodados >= 400, "só {rodados} programas rodaram");
    assert!(falhas.is_empty(), "{}", falhas.join("\n\n"));
}

fn texto(v: &[u8]) -> String {
    String::from_utf8_lossy(v).to_string()
}

#[test]
fn executavel_roda_sem_o_gandr() {
    let pasta = std::env::temp_dir().join(format!("gandr_compilar_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&pasta);
    std::fs::create_dir_all(pasta.join("lib")).unwrap();
    std::fs::write(
        pasta.join("lib/conta.gandr"),
        "exportar função triplo(n: inteiro): inteiro { retorna n * 3; }\n",
    )
    .unwrap();
    std::fs::write(
        pasta.join("prog.gandr"),
        "importar sistema;\nimportar { triplo } de \"lib/conta\";\nvar n = leia.inteiro();\nescreva(triplo(n), sistema.argumentos());\nvar v = [1];\nescreva(v[n]);\n",
    )
    .unwrap();
    let exe = pasta.join(if cfg!(windows) { "prog.exe" } else { "prog" });
    let s = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg("compilar")
        .arg(pasta.join("prog.gandr"))
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert!(texto(&s.stderr).contains("executável gravado"));
    // o executável vai para outra pasta, longe dos arquivos do programa
    let longe = pasta.join("outra");
    std::fs::create_dir_all(&longe).unwrap();
    let movido = longe.join(exe.file_name().unwrap());
    std::fs::rename(&exe, &movido).unwrap();
    std::fs::remove_dir_all(pasta.join("lib")).unwrap();
    std::fs::remove_file(pasta.join("prog.gandr")).unwrap();
    let mut filho = Command::new(&movido)
        .args(["um", "--dois"])
        .current_dir(&longe)
        .env("NO_COLOR", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    use std::io::Write;
    filho.stdin.take().unwrap().write_all(b"7\n").unwrap();
    let s = filho.wait_with_output().unwrap();
    assert_eq!(texto(&s.stdout), "21 [\"um\", \"--dois\"]\n");
    assert_eq!(s.status.code(), Some(2));
    let erro = texto(&s.stderr);
    assert!(erro.contains("E3007"), "{erro}");
    assert!(erro.contains("prog.gandr:6:9"), "{erro}");
    // um byte trocado na carga é percebido. A carga termina no trailer
    // `GANDREXE`, que no macOS fica antes da assinatura e não no fim do arquivo.
    let mut b = std::fs::read(&movido).unwrap();
    let trailer = b.windows(8).rposition(|j| j == b"GANDREXE").unwrap();
    b[trailer - 36] ^= 0x40;
    // num arquivo novo: o macOS guarda a assinatura do que já rodou
    let estragado = longe.join(format!("estragado{}", std::env::consts::EXE_SUFFIX));
    std::fs::copy(&movido, &estragado).unwrap();
    std::fs::write(&estragado, &b).unwrap();
    if cfg!(target_os = "macos") {
        // o sistema mata um executável alterado depois de assinado
        let s = Command::new("codesign")
            .args(["-s", "-", "-f"])
            .arg(&estragado)
            .output()
            .unwrap();
        assert!(s.status.success(), "{}", texto(&s.stderr));
    }
    let s = Command::new(&estragado)
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    assert_eq!(s.status.code(), Some(70));
    assert!(texto(&s.stderr).contains("E4110"), "{}", texto(&s.stderr));
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn alvo_desconhecido_e_recusado() {
    let s = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(["compilar", "x.gandr", "--alvo", "marte"])
        .output()
        .unwrap();
    assert_eq!(s.status.code(), Some(64));
    assert!(texto(&s.stderr).contains("--runtime"));
}
