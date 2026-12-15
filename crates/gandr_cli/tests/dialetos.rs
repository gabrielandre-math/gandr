//! Programas em VisuAlg, Portugol Studio e outra linguagem: os erros apontam para a
//! linha e o texto do arquivo original, não para o código traduzido.

use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn pasta(nome: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gandr-dialetos-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn gandr(dir: &PathBuf, args: &[&str]) -> Output {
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

const VISUALG: &str = "algoritmo \"desalinhado\"
// comentário
var
   a, b, c: inteiro
inicio

   a <- 1
   b <- 0
   escreval(\"antes\")
   c <- a \\ b
   escreval(c)
fimalgoritmo
";

const PORTUGOL: &str = "programa
{
\tfuncao inicio()
\t{
\t\tinteiro a = 1, b = 0

\t\tescreva(\"antes\\n\")
\t\tescreva(a / b)
\t}
}
";

const COMPAT: &str = "// primeiro
var a = 1


var b = 0
escreva(\"antes\")
escreva(a \\ b)
";

#[test]
fn erro_de_execucao_aponta_para_o_original() {
    let dir = pasta("execucao");
    for (arquivo, codigo, posicao, linha) in [
        ("c.alg", VISUALG, "c.alg:10:9", "c <- a \\ b"),
        ("d.por", PORTUGOL, "d.por:8:3", "escreva(a / b)"),
        ("e.compat", COMPAT, "e.compat:7:", "escreva(a \\ b)"),
    ] {
        std::fs::write(dir.join(arquivo), codigo).unwrap();
        let s = gandr(&dir, &[arquivo]);
        let erro = texto(&s.stderr);
        assert_eq!(s.status.code(), Some(2), "{erro}");
        assert_eq!(texto(&s.stdout), "antes\n", "{arquivo}");
        assert!(erro.contains("erro[E3002]"), "{erro}");
        assert!(
            erro.contains(&format!("--> {posicao}")),
            "{arquivo}:\n{erro}"
        );
        assert!(erro.contains(linha), "{arquivo}:\n{erro}");
    }
    // a linha traduzida difere da original: a nota mostra as duas
    let s = gandr(&dir, &["d.por"]);
    assert!(
        texto(&s.stderr).contains("no código traduzido para Gandr: `escreva(a \\ b, fim: \"\")`"),
        "{}",
        texto(&s.stderr)
    );
}

#[test]
fn erro_de_tipos_aponta_para_o_original() {
    let dir = pasta("tipos");
    let codigo = "algoritmo \"tipos\"\n\n\nvar\n   x, y: inteiro\ninicio\n   y <- 2\n   x <- \"texto\"\n   escreval(x + y)\nfimalgoritmo\n";
    std::fs::write(dir.join("t.alg"), codigo).unwrap();
    for args in [&["t.alg"][..], &["verificar", "t.alg"][..]] {
        let s = gandr(&dir, args);
        let erro = texto(&s.stderr) + &texto(&s.stdout);
        assert_eq!(s.status.code(), Some(1), "{erro}");
        assert!(erro.contains("erro[E2003]"), "{erro}");
        assert!(erro.contains("--> t.alg:8:9"), "{erro}");
        assert!(erro.contains("x <- \"texto\""), "{erro}");
        assert!(!erro.contains("x = \"texto\""), "{erro}");
    }
    // a saída para ferramentas usa a mesma posição
    let s = gandr(&dir, &["verificar", "--json", "t.alg"]);
    let saida = texto(&s.stdout);
    assert!(saida.contains("E2003"), "{saida}");
    assert!(
        saida.contains("\"linha\":8") || saida.contains("\"linha\": 8"),
        "{saida}"
    );
}
