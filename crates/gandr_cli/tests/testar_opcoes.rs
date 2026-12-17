//! `gandr testar`: limite de tempo por teste, seção `[testes]` do
//! `pacote.toml`, modo observar e cobertura LCOV com funções e ramos.

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

fn pasta(nome: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("gandr-testar-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn gandr_em(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(args)
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .output()
        .unwrap()
}

fn texto(v: &[u8]) -> String {
    String::from_utf8_lossy(v).to_string()
}

const CALC: &str = r#"exportar função sinal(x: inteiro): texto {
    se x > 0 {
        retorna "positivo";
    } senão se x < 0 {
        retorna "negativo";
    }
    retorna "zero";
}

exportar função soma(n: inteiro): inteiro {
    var s = 0;
    para i de 1 até n {
        s = s + i;
    }
    var k = 0;
    enquanto k < 3 {
        k = k + 1;
    }
    retorna s;
}

exportar função nunca(): inteiro {
    retorna 1;
}

exportar função dia(d: inteiro): texto {
    escolha d {
        caso 1: retorna "dom";
        caso 2: retorna "seg";
        padrão: retorna "?";
    }
}
"#;

const TESTES: &str = r#"importar { sinal, soma, dia } de "calc";
importar testes;

testes.teste("sinal", função() {
    afirmar.igual(sinal(5), "positivo");
    afirmar.igual(sinal(0), "zero");
});
testes.teste("soma", função() {
    afirmar.igual(soma(3), 6);
});
testes.teste("dia", função() {
    afirmar.igual(dia(1), "dom");
});
"#;

const INFINITO: &str = r#"importar testes;

testes.teste("laço infinito", função() {
    var i = 0;
    enquanto verdadeiro { i = i + 1; }
});
testes.teste("depois do infinito", função() {
    afirmar.igual(1 + 1, 2);
});
"#;

#[test]
fn limite_de_tempo_por_teste() {
    let dir = pasta("tempo");
    std::fs::write(dir.join("infinito.teste.gandr"), INFINITO).unwrap();
    let inicio = Instant::now();
    let s = gandr_em(
        &dir,
        &["testar", "--limite-tempo", "200", "--passos", "1000000000"],
    );
    let saida = texto(&s.stdout);
    assert_eq!(s.status.code(), Some(1), "{saida}");
    assert!(
        saida.contains("passou do limite de tempo de 200 ms"),
        "{saida}"
    );
    // O teste seguinte roda normalmente.
    assert!(saida.contains("✓ depois do infinito"), "{saida}");
    assert!(inicio.elapsed() < Duration::from_secs(20));
}

#[test]
fn secao_testes_do_pacote() {
    let dir = pasta("pacote");
    std::fs::write(
        dir.join("pacote.toml"),
        "[pacote]\nnome = \"t\"\n\n[testes]\npastas = [\"testes\"]\nlimite_tempo_ms = 150\npassos = 1000000000\n",
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("testes")).unwrap();
    std::fs::create_dir_all(dir.join("outros")).unwrap();
    std::fs::write(dir.join("testes/infinito.teste.gandr"), INFINITO).unwrap();
    // Fora das pastas do pacote: não roda.
    std::fs::write(
        dir.join("outros/quebrado.teste.gandr"),
        "importar testes;\ntestes.teste(\"x\", função() { afirmar.igual(1, 2); });\n",
    )
    .unwrap();
    let s = gandr_em(&dir, &["testar"]);
    let saida = texto(&s.stdout);
    assert!(saida.contains("limite de tempo de 150 ms"), "{saida}");
    assert!(!saida.contains("quebrado"), "{saida}");
    // A linha de comando vence o pacote.
    let s = gandr_em(&dir, &["testar", "--limite-tempo", "120"]);
    assert!(texto(&s.stdout).contains("limite de tempo de 120 ms"));
    // pacote.toml com erro.
    std::fs::write(
        dir.join("pacote.toml"),
        "[testes]\nlimite_tempo_ms = \"x\"\n",
    )
    .unwrap();
    let s = gandr_em(&dir, &["testar"]);
    assert_eq!(s.status.code(), Some(65), "{}", texto(&s.stderr));
}

#[test]
fn lcov_com_funcoes_e_ramos() {
    let dir = pasta("lcov");
    std::fs::write(dir.join("calc.gandr"), CALC).unwrap();
    std::fs::write(dir.join("calc.teste.gandr"), TESTES).unwrap();
    let s = gandr_em(&dir, &["testar", "--lcov", "saida/c.lcov"]);
    assert!(s.status.success(), "{}", texto(&s.stdout));
    let lcov = std::fs::read_to_string(dir.join("saida/c.lcov")).unwrap();
    for linha in [
        "SF:calc.gandr",
        "FN:1,sinal",
        "FN:22,nunca",
        "FNDA:2,sinal",
        "FNDA:0,nunca",
        "FNDA:1,dia",
        "FNF:4",
        "FNH:3",
        // se/senão se: então 1 vez, senão 1 vez; o segundo se: 0 e 1.
        "BRDA:2,0,0,1",
        "BRDA:2,0,1,1",
        "BRDA:4,0,0,0",
        "BRDA:4,0,1,1",
        // para: 3 voltas, 1 saída; enquanto: 3 voltas, 1 saída.
        "BRDA:12,0,0,3",
        "BRDA:12,0,1,1",
        "BRDA:16,0,0,3",
        "BRDA:16,0,1,1",
        // escolha: caso 1, caso 2, padrão.
        "BRDA:27,0,0,1",
        "BRDA:27,0,1,0",
        "BRDA:27,0,2,0",
        "BRF:11",
        "BRH:8",
        "DA:23,0",
        "LF:17",
        "LH:13",
    ] {
        assert!(lcov.lines().any(|l| l == linha), "falta {linha}:\n{lcov}");
    }
    // Ordem das seções de um registro LCOV.
    let pos = |p: &str| lcov.find(p).unwrap();
    assert!(pos("FN:") < pos("FNDA:") && pos("FNH:") < pos("BRDA:") && pos("BRH:") < pos("\nDA:"));
}

#[test]
fn observar_roda_de_novo_quando_salva() {
    use std::io::Read;
    let dir = pasta("observar");
    std::fs::write(dir.join("calc.gandr"), CALC).unwrap();
    std::fs::write(dir.join("calc.teste.gandr"), TESTES).unwrap();
    let mut filho = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args(["testar", "--observar"])
        .current_dir(&dir)
        .env("NO_COLOR", "1")
        .env("GANDR_OBSERVAR_RODADAS", "2")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut erro = filho.stderr.take().unwrap();
    // Espera o aviso de que está observando.
    let mut lido = Vec::new();
    let limite = Instant::now() + Duration::from_secs(20);
    let mut buf = [0u8; 256];
    while !texto(&lido).contains("observando") {
        assert!(Instant::now() < limite, "não começou a observar");
        let n = erro.read(&mut buf).unwrap();
        assert!(n > 0, "terminou cedo: {}", texto(&lido));
        lido.extend_from_slice(&buf[..n]);
    }
    // Quebra um teste e salva.
    std::thread::sleep(Duration::from_millis(50));
    std::fs::write(
        dir.join("calc.gandr"),
        CALC.replace("retorna \"zero\"", "retorna \"nada\""),
    )
    .unwrap();
    let mut resto = String::new();
    erro.read_to_string(&mut resto).unwrap();
    let s = filho.wait_with_output().unwrap();
    let saida = texto(&s.stdout);
    assert!(resto.contains("mudou: calc.gandr"), "{resto}");
    assert_eq!(saida.matches("✓ soma").count(), 2, "{saida}");
    assert!(saida.contains("✗ sinal"), "{saida}");
    assert_eq!(s.status.code(), Some(1));
}
