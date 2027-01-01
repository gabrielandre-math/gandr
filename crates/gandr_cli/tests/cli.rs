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
    let s = gandr(&["-c", "escreva(1 + 2);"]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert_eq!(texto(&s.stdout), "3\n");
    // os erros apontam para -c
    let s = gandr(&["-c", "escreva(x);"]);
    assert_eq!(s.status.code(), Some(1));
    assert!(
        texto(&s.stderr).contains("--> -c:1:9"),
        "{}",
        texto(&s.stderr)
    );
}

#[test]
fn programa_pela_entrada_padrao() {
    let s = gandr_com_entrada(&["-"], "var n = 6;\nescreva(n * 7);\n");
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert_eq!(texto(&s.stdout), "42\n");
}

/// O VisuAlg grava em Windows-1252: o `.alg` antigo abre sem converter nada.
#[test]
fn arquivo_em_windows_1252() {
    let pasta = std::env::temp_dir().join(format!("gandr-1252-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let alg = pasta.join("media.alg");
    std::fs::write(
        &alg,
        b"algoritmo \"m\xe9dia\"\r\ninicio\r\n  escreval(\"m\xe9dia: \", 7)\r\nfimalgoritmo\r\n",
    )
    .unwrap();
    let s = gandr(&["executar", alg.to_str().unwrap()]);
    assert_eq!(texto(&s.stdout), "média: 7\n", "{}", texto(&s.stderr));
    // o que não é texto continua recusado
    let binario = pasta.join("foto.gandr");
    std::fs::write(&binario, [0xff, 0xd8, 0x00, 0x10]).unwrap();
    let s = gandr(&["executar", binario.to_str().unwrap()]);
    assert_eq!(s.status.code(), Some(66));
    let _ = std::fs::remove_dir_all(&pasta);
}

#[test]
fn separador_de_argumentos() {
    let prog = "importar sistema;\nescreva(sistema.argumentos());";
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
        "var d = {\"a\": 1};\nescreva(d);",
    ]);
    assert_eq!(s.status.code(), Some(1));
    assert!(texto(&s.stderr).contains("E2050"), "{}", texto(&s.stderr));
    // o nível vale mesmo se o arquivo declarar outro
    let s = gandr(&[
        "--nivel",
        "algoritmos1",
        "-c",
        "#nível completo\nvar d = {\"a\": 1};\nescreva(d);",
    ]);
    assert_eq!(s.status.code(), Some(1));
    let s = gandr(&["--nível", "poo", "-c", "var d = {\"a\": 1};\nescreva(d);"]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    let s = gandr(&["--nível", "doutorado", "-c", "escreva(1);"]);
    assert_eq!(s.status.code(), Some(64));
    assert!(texto(&s.stderr).contains("nível desconhecido"));
}

#[test]
fn medicao_do_programa_inteiro() {
    let prog = "var v = [3, 1, 2];\nse v[0] > v[1] { v[0], v[1] = v[1], v[0]; }\nescreva(v);";
    let s = gandr(&["--medir", "-c", prog]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert_eq!(texto(&s.stdout), "[1, 3, 2]\n");
    let err = texto(&s.stderr);
    assert!(err.starts_with("Medição: 1 comparação, 1 troca,"), "{err}");
    assert!(err.trim_end().ends_with(" ms"), "{err}");
}

#[test]
fn semente_repete_a_sequencia() {
    let prog = "escreva(aleatório.inteiro(1, 1000000), aleatório.inteiro(1, 1000000));";
    let a = gandr(&["--semente", "42", "-c", prog]);
    let b = gandr(&["--semente", "42", "-c", prog]);
    let c = gandr(&["--semente", "43", "-c", prog]);
    assert!(a.status.success(), "{}", texto(&a.stderr));
    assert_eq!(a.stdout, b.stdout);
    assert_ne!(a.stdout, c.stdout);
    // a mesma sequência de aleatório.semente(42)
    let d = gandr(&["-c", &format!("aleatório.semente(42);\n{prog}")]);
    assert_eq!(a.stdout, d.stdout);
    let s = gandr(&["--semente", "x", "-c", prog]);
    assert_eq!(s.status.code(), Some(64));
}

#[test]
fn arquivo_inexistente_em_portugues() {
    let s = gandr(&["nao-existe.gandr"]);
    assert_eq!(s.status.code(), Some(66));
    assert!(texto(&s.stderr).contains("o arquivo ou a pasta não existe"));
}

#[test]
fn ajuda_lista_as_opcoes() {
    let s = gandr(&["--ajuda"]);
    let t = texto(&s.stdout);
    for o in ["-c <código>", "--nível", "--medir", "--semente", "gandr - "] {
        assert!(t.contains(o), "falta {o} na ajuda");
    }
}

/// `gandr <comando> --ajuda` responde em todo comando da ajuda geral.
#[test]
fn ajuda_de_cada_comando() {
    let geral = texto(&gandr(&["--ajuda"]).stdout);
    let mut comandos: Vec<&str> = geral
        .lines()
        .filter_map(|l| l.strip_prefix("  gandr ")?.split_whitespace().next())
        .filter(|c| c.chars().all(|x| x.is_ascii_lowercase() || x == '-') && !c.starts_with('-'))
        .collect();
    comandos.dedup();
    assert!(comandos.len() >= 25, "{comandos:?}");
    for c in comandos {
        for o in ["--ajuda", "--help", "-h"] {
            let s = gandr(&[c, o]);
            let t = texto(&s.stdout);
            assert_eq!(
                s.status.code(),
                Some(0),
                "gandr {c} {o}: {}",
                texto(&s.stderr)
            );
            assert!(t.contains(&format!("gandr {c}")), "gandr {c} {o}: {t}");
            assert!(t.lines().count() < geral.lines().count() / 2, "{c}: {t}");
        }
    }
    // depois do arquivo, a opção é do programa
    let s = gandr(&["nao-existe.gandr", "--ajuda"]);
    assert_eq!(s.status.code(), Some(66));
}

#[test]
fn versao_pelas_formas_comuns() {
    for o in ["--versão", "--versao", "--version", "-V", "-v"] {
        let s = gandr(&[o]);
        assert_eq!(s.status.code(), Some(0), "{o}");
        assert_eq!(
            texto(&s.stdout).trim(),
            format!("gandr {}", env!("CARGO_PKG_VERSION"))
        );
    }
}

/// O emoji logo depois de uma instrução sem `;` dava erro interno (E3099).
#[test]
fn formatar_mostra_o_erro_na_coluna_certa() {
    let p = std::env::temp_dir().join(format!("gandr-formatar-{}.gandr", std::process::id()));
    std::fs::write(&p, "escreva(1)\nescreva(2)😀\n").unwrap();
    let s = gandr(&["formatar", "--mostrar", p.to_str().unwrap()]);
    let _ = std::fs::remove_file(&p);
    let erro = texto(&s.stderr);
    assert_eq!(s.status.code(), Some(1), "{erro}");
    assert!(
        erro.contains("erro[E0001]") && erro.contains(":2:11"),
        "{erro}"
    );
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

const PROGRAMA_DEPURAR: &str = "função dobro(x: inteiro): inteiro {
    var r = x * 2;
    retorna r;
}
var a = 5;
var b = dobro(a);
escreva(b);
escreva(\"fim\");
";

fn pasta(nome: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("gandr-cli-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn depurar_em_texto_pela_entrada_padrao() {
    let p = pasta("depurar");
    std::fs::write(p.join("p.gandr"), PROGRAMA_DEPURAR).unwrap();
    let arquivo = p.join("p.gandr");
    let s = gandr_com_entrada(
        &["depurar", "--texto", arquivo.to_str().unwrap()],
        "ajuda\nparar em 3\npontos\ncontinuar\npilha\nvariáveis\navaliar x + 1\npasso\nc\nfim\n",
    );
    let out = texto(&s.stdout);
    assert!(s.status.success(), "{out}{}", texto(&s.stderr));
    let esperado = [
        "parado na linha 5, antes de começar: var a = 5",
        "ponto de parada na linha 3",
        "pontos de parada nas linhas 3",
        "parado na linha 3 em dobro, no ponto de parada: retorna r",
        "#0 dobro, linha 3\n#1 programa principal, linha 6",
        "  x = 5 (inteiro)\n  r = 10 (inteiro)",
        "  a = 5 (inteiro)",
        "x + 1 = 6",
        "parado na linha 6, depois do passo",
        "saída: 10\nsaída: fim\no programa terminou",
    ];
    let mut desde = 0;
    for e in esperado {
        let i = out[desde..]
            .find(e)
            .unwrap_or_else(|| panic!("faltou {e:?} depois da posição {desde} em:\n{out}"));
        desde += i + e.len();
    }
    assert!(out.contains("passo (p)"), "a ajuda lista os comandos");
}

#[test]
fn depurar_em_texto_volta_no_tempo_e_muda_variavel() {
    let p = pasta("depurar-volta");
    let arquivo = p.join("v.gandr");
    std::fs::write(
        &arquivo,
        "var soma = 0;\npara i em 1..6 {\n    soma += i;\n}\nescreva(soma);\n",
    )
    .unwrap();
    let s = gandr_com_entrada(
        &["depurar", "--texto", arquivo.to_str().unwrap()],
        "parar em 3\ncontinuar\ncontinuar\nvoltar\navaliar soma\nvoltar tudo\navaliar i\n\
         continuar\nmudar soma = 100\nexceções nenhuma\ntirar 3\ncontinuar\nfim\n",
    );
    let out = texto(&s.stdout);
    assert!(s.status.success(), "{out}{}", texto(&s.stderr));
    let esperado = [
        "parado na linha 2, depois do passo",
        "no passado",
        "soma = 1",
        "parado na linha 3, no ponto de parada",
        "i = 1",
        "soma agora vale 100",
        "saída: 112",
    ];
    let mut desde = 0;
    for e in esperado {
        let i = out[desde..]
            .find(e)
            .unwrap_or_else(|| panic!("faltou {e:?} depois da posição {desde} em:\n{out}"));
        desde += i + e.len();
    }
}

#[test]
fn depurar_por_tcp() {
    use std::io::{BufRead, BufReader, Read};
    let p = pasta("depurar-tcp");
    std::fs::write(p.join("p.gandr"), PROGRAMA_DEPURAR).unwrap();
    let arquivo = p.join("p.gandr");
    let mut filho = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .args([
            "depurar",
            "--texto",
            arquivo.to_str().unwrap(),
            "--porta",
            "0",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut err = BufReader::new(filho.stderr.take().unwrap());
    let mut linha = String::new();
    err.read_line(&mut linha).unwrap();
    let porta: u16 = linha
        .split("127.0.0.1:")
        .nth(1)
        .and_then(|r| r.split_whitespace().next())
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| panic!("sem porta em {linha:?}"));
    let mut c = std::net::TcpStream::connect(("127.0.0.1", porta)).unwrap();
    c.write_all(b"passo\nvariaveis\ncontinuar\nfim\n").unwrap();
    let mut out = String::new();
    c.read_to_string(&mut out).unwrap();
    filho.wait().unwrap();
    assert!(out.contains("parado na linha 6, depois do passo"), "{out}");
    assert!(out.contains("a = 5 (inteiro)"), "{out}");
    assert!(out.contains("saída: 10"), "{out}");
    assert!(out.contains("(depurar) "), "{out}");
}

#[test]
fn novo_projeto_e_nova_turma() {
    let p = pasta("novo");
    let proj = p.join("meu-projeto");
    let s = gandr(&["novo", "projeto", proj.to_str().unwrap()]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    let pac = std::fs::read_to_string(proj.join("pacote.toml")).unwrap();
    assert!(pac.contains("nome = \"meu-projeto\""), "{pac}");
    let s = gandr(&[proj.join("principal.gandr").to_str().unwrap()]);
    assert_eq!(texto(&s.stdout), "Olá, mundo!\n", "{}", texto(&s.stderr));
    let s = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .arg("testar")
        .current_dir(&proj)
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    assert!(
        s.status.success(),
        "{}{}",
        texto(&s.stdout),
        texto(&s.stderr)
    );
    // não sobrescreve
    let s = gandr(&["novo", "projeto", proj.to_str().unwrap()]);
    assert_eq!(s.status.code(), Some(73));

    let turma = p.join("turma");
    let s = gandr(&["novo", "turma", turma.to_str().unwrap()]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    let rodar =
        |rel: &str, entrada: &str| gandr_com_entrada(&[turma.join(rel).to_str().unwrap()], entrada);
    assert_eq!(
        texto(&rodar("exemplos/bolha.gandr", "").stdout),
        "[1, 2, 5, 7, 9]\n"
    );
    assert_eq!(texto(&rodar("exemplos/fatorial.gandr", "").stdout), "120\n");
    assert!(texto(&rodar("exemplos/ola.gandr", "Ana\n").stdout).ends_with("Olá, Ana!\n"));
    // o nível da turma recusa `ordenar` e o padrão é algoritmos1
    std::fs::write(
        turma.join("exemplos/atalho.gandr"),
        "#nível sem-ordenar\nvar v = [2, 1];\nv.ordenar();\nescreva(v);\n",
    )
    .unwrap();
    let s = rodar("exemplos/atalho.gandr", "");
    assert_eq!(s.status.code(), Some(1));
    assert!(texto(&s.stderr).contains("E2150"), "{}", texto(&s.stderr));
    std::fs::write(
        turma.join("exemplos/dic.gandr"),
        "var d = {\"a\": 1};\nescreva(d);\n",
    )
    .unwrap();
    let s = rodar("exemplos/dic.gandr", "");
    assert!(texto(&s.stderr).contains("E2050"), "{}", texto(&s.stderr));
    // --nível com um nível da turma
    let s = gandr(&[
        "--nível",
        "recursao",
        turma.join("exemplos/dic.gandr").to_str().unwrap(),
    ]);
    assert!(texto(&s.stderr).contains("E2050"));
    let s = gandr(&[
        "--nível",
        "nenhum",
        turma.join("exemplos/dic.gandr").to_str().unwrap(),
    ]);
    assert!(texto(&s.stderr).contains("ou um da turma: sem-ordenar, recursao"));
    // o exercício da turma corrige
    let ex = turma.join("exercicios/maior-de-dois");
    let s = gandr(&[
        "corrigir",
        ex.join("exercicio.toml").to_str().unwrap(),
        ex.join("respostas").to_str().unwrap(),
    ]);
    assert!(
        s.status.success(),
        "{}{}",
        texto(&s.stdout),
        texto(&s.stderr)
    );
}

#[test]
fn grafico_de_contar_operacoes_em_svg() {
    let dir = pasta("grafico");
    let programa = dir.join("conta.gandr");
    std::fs::write(
        &programa,
        "contar operações(n) para n em [10, 100] {\n    var s = 0;\n    para i de 1 até n { s = s + i; }\n}\n",
    )
    .unwrap();
    let destino = dir.join("g.svg");
    let s = gandr(&[
        "--grafico",
        destino.to_str().unwrap(),
        programa.to_str().unwrap(),
    ]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert!(texto(&s.stdout).contains("ordem de crescimento estimada"));
    assert!(texto(&s.stderr).contains("gráfico gravado em"));
    let svg = std::fs::read_to_string(&destino).unwrap();
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains("n = 100:"));
    assert!(svg.contains("O(n)"));

    // Sem `contar operações` só avisa.
    let sem = dir.join("sem.gandr");
    std::fs::write(&sem, "escreva(1);\n").unwrap();
    let s = gandr(&[
        "--grafico",
        dir.join("nada.svg").to_str().unwrap(),
        sem.to_str().unwrap(),
    ]);
    assert!(s.status.success());
    assert!(texto(&s.stderr).contains("nenhum gráfico gravado"));
    assert!(!dir.join("nada.svg").exists());
}

#[test]
fn ajuda_de_codigo_de_erro() {
    let s = gandr(&["ajuda", "E3007"]);
    assert!(s.status.success());
    assert!(texto(&s.stdout).starts_with("E3007: índice fora dos limites"));
    let s = gandr(&["ajuda", "e3012"]);
    assert!(texto(&s.stdout).starts_with("E3012:"));
    let s = gandr(&["ajuda", "E9999"]);
    assert_eq!(s.status.code(), Some(1));
    assert!(texto(&s.stderr).contains("Não há ajuda para `E9999`"));
}

#[test]
fn desenhar_grava_um_svg_por_mudanca() {
    let dir = std::env::temp_dir().join(format!("gandr-desenhar-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let arquivo = dir.join("pilha.gandr");
    std::fs::write(
        &arquivo,
        "@visualizar(como: \"pilha\")\nclasse Pilha {\n    itens: inteiro[] = [];\n}\nvar p = novo Pilha();\np.itens.adicionar(1);\np.itens.adicionar(2);\n",
    )
    .unwrap();
    let saida = dir.join("figuras");
    let s = gandr(&[
        "desenhar",
        arquivo.to_str().unwrap(),
        "--saida",
        saida.to_str().unwrap(),
    ]);
    assert!(s.status.success(), "{}", texto(&s.stderr));
    assert!(
        texto(&s.stdout).starts_with("gravei 3 desenhos"),
        "{}",
        texto(&s.stdout)
    );
    let mut nomes: Vec<String> = std::fs::read_dir(&saida)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    nomes.sort();
    assert_eq!(
        nomes,
        [
            "001-linha6-Pilha-1.svg",
            "002-linha7-Pilha-1.svg",
            "003-linha7-Pilha-1.svg"
        ]
    );
    let svg = std::fs::read_to_string(saida.join(&nomes[2])).unwrap();
    assert!(
        svg.starts_with("<svg") && svg.contains(">2</text>"),
        "{svg}"
    );
    // Em texto, na tela.
    let s = gandr(&["desenhar", arquivo.to_str().unwrap(), "--formato", "texto"]);
    assert!(s.status.success());
    assert!(
        texto(&s.stdout).contains("│ 2 │ ← topo"),
        "{}",
        texto(&s.stdout)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn traduzir_programa_com_pacote_por_caminho_relativo() {
    // o caminho relativo ao programa e o caminho absoluto dos pacotes não
    // podem separar os arquivos: os do pacote vão para `pacotes/<nome>/`
    let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let saida = std::env::temp_dir().join(format!("gandr_traduzir_pacote_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saida);
    let s = Command::new(env!("CARGO_BIN_EXE_gandr"))
        .current_dir(&raiz)
        .args([
            "traduzir",
            "conformidade/35_pacotes/importar_pacote.gandr",
            "--para",
            "python",
            "--saida",
        ])
        .arg(&saida)
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(
        s.status.success(),
        "{}{}",
        texto(&s.stdout),
        texto(&s.stderr)
    );
    assert!(saida.join("importar_pacote.py").is_file());
    assert!(saida.join("pacotes/cores/cores.py").is_file());
    assert!(saida.join("pacotes/base/principal.py").is_file());
    let _ = std::fs::remove_dir_all(&saida);
}

/// Um programa que enche a memória para com E3023, em português e na linha
/// certa, antes de o sistema matar o processo. A reserva pedida deixa só um
/// pedaço da memória livre para o programa, para o teste não encher a máquina.
#[test]
fn falta_de_memoria_vira_mensagem() {
    let Some(m) = gandr_vm::vigia::sistema::medir() else {
        return;
    };
    let livre = m.livre >> 20;
    if livre < 1500 {
        return; // máquina cheia: não dá para separar o programa do resto
    }
    let programas = [
        ("vetor", "var v = [1];\nenquanto verdadeiro { v.adicionar(1); }\n"),
        (
            "texto",
            "var s = \"a\";\nenquanto verdadeiro { s = s + s; }\n",
        ),
        (
            "objetos",
            "classe No { proximo: No? = nulo; }\nvar c: No? = nulo;\nenquanto verdadeiro { var n = novo No(); n.proximo = c; c = n; }\n",
        ),
        (
            "dicionario",
            "var d: dicionario<inteiro, inteiro> = {:};\nvar i = 0;\nenquanto verdadeiro { d[i] = i; i++; }\n",
        ),
    ];
    let pasta = std::env::temp_dir().join(format!("gandr-memoria-{}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    for (nome, codigo) in programas {
        let arquivo = pasta.join(format!("{nome}.gandr"));
        std::fs::write(&arquivo, codigo).unwrap();
        let s = Command::new(env!("CARGO_BIN_EXE_gandr"))
            .arg(&arquivo)
            .env("GANDR_RESERVA_MEMORIA", (livre - 600).to_string())
            .output()
            .unwrap();
        let erro = String::from_utf8_lossy(&s.stderr).to_string();
        assert!(!s.status.success(), "{nome} devia parar");
        assert!(erro.contains("erro[E3023]"), "{nome}: {erro}");
        assert!(erro.contains("memória do computador"), "{nome}: {erro}");
        assert!(erro.contains(&format!("{nome}.gandr:")), "{nome}: {erro}");
    }
    let _ = std::fs::remove_dir_all(&pasta);
}
