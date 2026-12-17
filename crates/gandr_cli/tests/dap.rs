//! O depurador conversando com um editor de mentira: o executável `gandr dap`
//! roda num processo filho e o teste manda pedidos e espera respostas e
//! eventos, como o VS Code faria.

use gandr_cli::json::Json;
use gandr_cli::lsp::transporte::{escrever_mensagem, ler_mensagem, Lida};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

struct Editor {
    filho: Child,
    escrita: ChildStdin,
    leitura: Receiver<Json>,
    seq: i64,
    guardadas: Vec<Json>,
}

impl Editor {
    fn novo() -> Editor {
        let mut filho = Command::new(env!("CARGO_BIN_EXE_gandr"))
            .arg("dap")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("não consegui rodar gandr dap");
        let escrita = filho.stdin.take().unwrap();
        let saida = filho.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut r = BufReader::new(saida);
            while let Lida::Mensagem(m) = ler_mensagem(&mut r) {
                if tx.send(m).is_err() {
                    break;
                }
            }
        });
        Editor {
            filho,
            escrita,
            leitura: rx,
            seq: 0,
            guardadas: Vec::new(),
        }
    }

    fn proxima(&mut self) -> Json {
        self.leitura
            .recv_timeout(Duration::from_secs(20))
            .expect("o depurador não respondeu a tempo")
    }

    fn pedir(&mut self, comando: &str, args: Json) -> Json {
        self.seq += 1;
        let m = Json::objeto()
            .com("seq", self.seq)
            .com("type", "request")
            .com("command", comando)
            .com("arguments", args);
        escrever_mensagem(&mut self.escrita, &m);
        loop {
            let r = self.proxima();
            if r.obter("type").and_then(Json::texto) == Some("response")
                && r.obter("request_seq").and_then(Json::inteiro) == Some(self.seq)
            {
                return r;
            }
            self.guardadas.push(r);
        }
    }

    fn corpo(&mut self, comando: &str, args: Json) -> Json {
        let r = self.pedir(comando, args);
        assert_eq!(
            r.obter("success").and_then(Json::logico),
            Some(true),
            "{comando} falhou: {}",
            r.escrever()
        );
        r.obter("body").cloned().unwrap_or(Json::Nulo)
    }

    fn evento(&mut self, nome: &str) -> Json {
        if let Some(i) = self
            .guardadas
            .iter()
            .position(|m| m.obter("event").and_then(Json::texto) == Some(nome))
        {
            return self.guardadas.remove(i).obter("body").cloned().unwrap();
        }
        loop {
            let m = self.proxima();
            if m.obter("event").and_then(Json::texto) == Some(nome) {
                return m.obter("body").cloned().unwrap();
            }
            self.guardadas.push(m);
        }
    }

    fn saidas(&self, categoria: &str) -> String {
        self.guardadas
            .iter()
            .filter(|m| m.obter("event").and_then(Json::texto) == Some("output"))
            .filter_map(|m| m.obter("body"))
            .filter(|b| b.obter("category").and_then(Json::texto) == Some(categoria))
            .filter_map(|b| b.obter("output").and_then(Json::texto))
            .collect()
    }

    /// (nome, linha) de cada quadro, do mais interno para fora.
    fn pilha(&mut self) -> Vec<(String, i64)> {
        let b = self.corpo("stackTrace", Json::objeto().com("threadId", 1));
        b.obter("stackFrames")
            .and_then(Json::lista)
            .unwrap()
            .iter()
            .map(|f| {
                (
                    f.obter("name").and_then(Json::texto).unwrap().to_string(),
                    f.obter("line").and_then(Json::inteiro).unwrap(),
                )
            })
            .collect()
    }

    fn variaveis(&mut self, referencia: i64) -> Vec<(String, String, i64)> {
        let b = self.corpo(
            "variables",
            Json::objeto().com("variablesReference", referencia),
        );
        b.obter("variables")
            .and_then(Json::lista)
            .unwrap()
            .iter()
            .map(|v| {
                (
                    v.obter("name").and_then(Json::texto).unwrap().to_string(),
                    v.obter("value").and_then(Json::texto).unwrap().to_string(),
                    v.obter("variablesReference")
                        .and_then(Json::inteiro)
                        .unwrap(),
                )
            })
            .collect()
    }

    fn iniciar(&mut self, programa: &Path, extras: Json) {
        let b = self.corpo(
            "initialize",
            Json::objeto()
                .com("adapterID", "gandr")
                .com("linesStartAt1", true)
                .com("columnsStartAt1", true),
        );
        assert_eq!(
            b.obter("supportsConfigurationDoneRequest")
                .and_then(Json::logico),
            Some(true)
        );
        self.evento("initialized");
        let mut args = Json::objeto().com("program", programa.to_string_lossy().to_string());
        if let Json::Objeto(pares) = extras {
            for (k, v) in pares {
                args.inserir(&k, v);
            }
        }
        self.corpo("launch", args);
    }

    fn fim(mut self) {
        let _ = self.pedir("disconnect", Json::objeto());
        let status = self.filho.wait().unwrap();
        assert!(status.success());
    }
}

fn programa(nome: &str, texto: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("gandr-dap-{nome}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join(format!("{nome}.gandr"));
    std::fs::write(&p, texto).unwrap();
    p
}

fn pontos(caminho: &Path, linhas: &[Json]) -> Json {
    Json::objeto()
        .com(
            "source",
            Json::objeto().com("path", caminho.to_string_lossy().to_string()),
        )
        .com("breakpoints", Json::Lista(linhas.to_vec()))
}

fn linha(n: i64) -> Json {
    Json::objeto().com("line", n)
}

const FATORIAL: &str = "\
função fatorial(n: inteiro): inteiro {
    se n <= 1 {
        retorna 1;
    }
    retorna n * fatorial(n - 1);
}

var nomes = [\"Ana\", \"Bruno\"];
var idade = leia.inteiro();
var total = 0;
para i em 1..4 {
    total += i;
}
escreva(\"olá\", idade, total);
var f = fatorial(3);
escreva(f);
";

#[test]
fn sessao_com_pontos_de_parada_passos_e_variaveis() {
    let p = programa("fatorial", FATORIAL);
    let mut e = Editor::novo();
    e.iniciar(&p, Json::objeto().com("entrada", "20\n"));
    let b = e.corpo(
        "setBreakpoints",
        pontos(&p, &[linha(7), linha(12), linha(3)]),
    );
    let bps = b.obter("breakpoints").and_then(Json::lista).unwrap();
    // a linha 7 está em branco: o ponto vai para a 8
    assert_eq!(bps[0].obter("line").and_then(Json::inteiro), Some(8));
    assert!(bps
        .iter()
        .all(|b| b.obter("verified").and_then(Json::logico) == Some(true)));
    e.corpo("configurationDone", Json::objeto());

    let s = e.evento("stopped");
    assert_eq!(s.obter("reason").and_then(Json::texto), Some("breakpoint"));
    assert_eq!(e.pilha(), [("programa principal".to_string(), 8)]);
    let threads = e.corpo("threads", Json::objeto());
    assert_eq!(
        threads
            .obter("threads")
            .and_then(Json::lista)
            .unwrap()
            .len(),
        1
    );

    // next: linha 9, depois 10
    e.corpo("next", Json::objeto().com("threadId", 1));
    e.evento("stopped");
    assert_eq!(e.pilha()[0].1, 9);
    e.corpo("next", Json::objeto().com("threadId", 1));
    e.evento("stopped");
    assert_eq!(e.pilha()[0].1, 10);

    // continue: para dentro do laço, na linha 12
    e.corpo("continue", Json::objeto().com("threadId", 1));
    e.evento("stopped");
    assert_eq!(e.pilha()[0].1, 12);
    let escopos = e.corpo("scopes", Json::objeto().com("frameId", 1));
    let nomes: Vec<&str> = escopos
        .obter("scopes")
        .and_then(Json::lista)
        .unwrap()
        .iter()
        .map(|s| s.obter("name").and_then(Json::texto).unwrap())
        .collect();
    assert_eq!(nomes, ["Locais", "Globais"]);
    let globais = e.variaveis(1);
    assert!(
        globais.contains(&("idade".into(), "20".into(), 0)),
        "{globais:?}"
    );
    let (_, valor, referencia) = globais.iter().find(|v| v.0 == "nomes").unwrap().clone();
    assert_eq!(valor, "[\"Ana\", \"Bruno\"]");
    assert!(referencia > 0);
    let elementos = e.variaveis(referencia);
    assert_eq!(elementos[1], ("[1]".into(), "\"Bruno\"".into(), 0));
    let locais = e.variaveis(2);
    assert_eq!(locais, [("i".to_string(), "1".to_string(), 0)]);
    let av = e.corpo(
        "evaluate",
        Json::objeto()
            .com("expression", "total + i * 10")
            .com("frameId", 1),
    );
    assert_eq!(av.obter("result").and_then(Json::texto), Some("10"));
    let ruim = e.pedir("evaluate", Json::objeto().com("expression", "naoexiste"));
    assert_eq!(ruim.obter("success").and_then(Json::logico), Some(false));

    // tira o ponto do laço e continua até dentro de fatorial
    e.corpo("setBreakpoints", pontos(&p, &[linha(3)]));
    e.corpo("continue", Json::objeto().com("threadId", 1));
    e.evento("stopped");
    let pilha = e.pilha();
    assert_eq!(pilha.len(), 4, "{pilha:?}");
    assert_eq!(pilha[0], ("fatorial".to_string(), 3));
    assert_eq!(pilha[3], ("programa principal".to_string(), 15));
    let n = e.variaveis(2);
    assert_eq!(n, [("n".to_string(), "1".to_string(), 0)]);

    // stepOut volta para quem chamou
    e.corpo("stepOut", Json::objeto().com("threadId", 1));
    e.evento("stopped");
    let pilha = e.pilha();
    assert_eq!(pilha.len(), 3);
    assert_eq!(pilha[0], ("fatorial".to_string(), 5));

    // continue até o fim
    e.corpo("setBreakpoints", pontos(&p, &[]));
    e.corpo("continue", Json::objeto().com("threadId", 1));
    let fim = e.evento("exited");
    assert_eq!(fim.obter("exitCode").and_then(Json::inteiro), Some(0));
    e.evento("terminated");
    assert_eq!(e.saidas("stdout"), "olá 20 6\n6\n");
    e.fim();
}

#[test]
fn erro_de_execucao_para_com_excecao() {
    let p = programa(
        "erro",
        "var v = [1, 2, 3];\nvar i = 5;\nescreva(\"antes\");\nescreva(v[i]);\n",
    );
    let mut e = Editor::novo();
    e.iniciar(&p, Json::objeto().com("stopOnEntry", true));
    e.corpo("configurationDone", Json::objeto());
    let s = e.evento("stopped");
    assert_eq!(s.obter("reason").and_then(Json::texto), Some("entry"));
    assert_eq!(e.pilha()[0].1, 1);
    e.corpo("continue", Json::objeto());
    let s = e.evento("stopped");
    assert_eq!(s.obter("reason").and_then(Json::texto), Some("exception"));
    assert!(s
        .obter("text")
        .and_then(Json::texto)
        .unwrap()
        .contains("fora dos limites"));
    assert_eq!(e.pilha()[0].1, 4);
    let globais = e.variaveis(1);
    assert!(
        globais.contains(&("i".into(), "5".into(), 0)),
        "{globais:?}"
    );
    let info = e.corpo("exceptionInfo", Json::objeto().com("threadId", 1));
    assert_eq!(
        info.obter("exceptionId").and_then(Json::texto),
        Some("E3007")
    );
    e.corpo("continue", Json::objeto());
    let fim = e.evento("exited");
    assert_eq!(fim.obter("exitCode").and_then(Json::inteiro), Some(1));
    assert_eq!(e.saidas("stdout"), "antes\n");
    assert!(e.saidas("stderr").contains("erro[E3007]"));
    e.fim();
}

#[test]
fn condicao_contagem_e_registro() {
    let p = programa(
        "laco",
        "var soma = 0;\npara i em 0..10 {\n    soma += i;\n}\nescreva(soma);\n",
    );
    let mut e = Editor::novo();
    e.iniciar(&p, Json::objeto());
    e.corpo(
        "setBreakpoints",
        pontos(
            &p,
            &[
                linha(3).com("logMessage", "i = {i}"),
                linha(3)
                    .com("condition", "i % 2 == 1")
                    .com("hitCondition", "3"),
            ],
        ),
    );
    e.corpo("configurationDone", Json::objeto());
    e.evento("stopped");
    // terceira vez que `i` é ímpar: i = 5
    let av = e.corpo("evaluate", Json::objeto().com("expression", "i"));
    assert_eq!(av.obter("result").and_then(Json::texto), Some("5"));
    e.corpo("setBreakpoints", pontos(&p, &[]));
    e.corpo("continue", Json::objeto());
    e.evento("terminated");
    assert_eq!(
        e.saidas("console"),
        "i = 0\ni = 1\ni = 2\ni = 3\ni = 4\ni = 5\n"
    );
    assert_eq!(e.saidas("stdout"), "45\n");
    e.fim();
}

#[test]
fn erro_de_compilacao_e_pausa() {
    let p = programa("ruim", "var x: inteiro = \"texto\";\n");
    let mut e = Editor::novo();
    e.corpo("initialize", Json::objeto());
    let r = e.pedir(
        "launch",
        Json::objeto().com("program", p.to_string_lossy().to_string()),
    );
    assert_eq!(r.obter("success").and_then(Json::logico), Some(false));
    e.evento("terminated");
    assert!(e.saidas("stderr").contains("E2003"));
    e.fim();

    // um laço longo, pausado pelo editor
    let p = programa(
        "longo",
        "var n = 0;\nenquanto verdadeiro {\n    n += 1;\n}\n",
    );
    let mut e = Editor::novo();
    e.iniciar(&p, Json::objeto());
    e.corpo("configurationDone", Json::objeto());
    std::thread::sleep(Duration::from_millis(50));
    e.corpo("pause", Json::objeto().com("threadId", 1));
    let s = e.evento("stopped");
    assert_eq!(s.obter("reason").and_then(Json::texto), Some("pause"));
    let l = e.pilha()[0].1;
    assert!(l == 2 || l == 3, "{l}");
    e.corpo("terminate", Json::objeto());
    e.evento("terminated");
    e.fim();
}

fn avaliar(e: &mut Editor, expressao: &str) -> String {
    let b = e.corpo("evaluate", Json::objeto().com("expression", expressao));
    b.obter("result").and_then(Json::texto).unwrap().to_string()
}

fn razao(s: &Json) -> String {
    s.obter("reason").and_then(Json::texto).unwrap().to_string()
}

#[test]
fn voltar_no_tempo_e_mudar_variavel() {
    let p = programa(
        "volta",
        "var soma = 0;\npara i em 1..6 {\n    soma += i;\n}\nescreva(soma);\n",
    );
    let mut e = Editor::novo();
    let cap = e.corpo("initialize", Json::objeto().com("adapterID", "gandr"));
    assert_eq!(
        cap.obter("supportsStepBack").and_then(Json::logico),
        Some(true)
    );
    assert_eq!(
        cap.obter("supportsSetVariable").and_then(Json::logico),
        Some(true)
    );
    e.evento("initialized");
    e.corpo(
        "launch",
        Json::objeto()
            .com("program", p.to_string_lossy().to_string())
            .com("semente", 7),
    );
    e.corpo("setBreakpoints", pontos(&p, &[linha(3)]));
    e.corpo("configurationDone", Json::objeto());
    assert_eq!(razao(&e.evento("stopped")), "breakpoint");
    assert_eq!(avaliar(&mut e, "i"), "1");
    e.corpo("continue", Json::objeto());
    e.evento("stopped");
    assert_eq!(
        (avaliar(&mut e, "i"), avaliar(&mut e, "soma")),
        ("2".into(), "1".into())
    );
    // Um passo para trás: o teste do laço, depois de somar 1.
    e.corpo("stepBack", Json::objeto());
    let s = e.evento("stopped");
    assert!(s
        .obter("description")
        .and_then(Json::texto)
        .unwrap()
        .contains("no passado"));
    assert_eq!(e.pilha()[0].1, 2);
    assert_eq!(avaliar(&mut e, "soma"), "1");
    // Mudar variável no passado não pode.
    let r = e.pedir(
        "setVariable",
        Json::objeto()
            .com("variablesReference", 1)
            .com("name", "soma")
            .com("value", "50"),
    );
    assert_eq!(r.obter("success").and_then(Json::logico), Some(false));
    // Para trás até o ponto de parada anterior: i = 1.
    e.corpo("reverseContinue", Json::objeto());
    assert_eq!(razao(&e.evento("stopped")), "breakpoint");
    assert_eq!(
        (avaliar(&mut e, "i"), avaliar(&mut e, "soma")),
        ("1".into(), "0".into())
    );
    // Andar para a frente no passado: um passo, depois `continue` até o presente.
    e.corpo("stepIn", Json::objeto());
    e.evento("stopped");
    assert_eq!(avaliar(&mut e, "soma"), "1");
    e.corpo("continue", Json::objeto());
    e.evento("stopped");
    assert_eq!(avaliar(&mut e, "i"), "3");
    // Mudar `soma` de verdade (com o tipo errado não pode).
    let r = e.pedir(
        "setVariable",
        Json::objeto()
            .com("variablesReference", 1)
            .com("name", "soma")
            .com("value", "\"cem\""),
    );
    assert_eq!(r.obter("success").and_then(Json::logico), Some(false));
    assert!(r
        .obter("message")
        .and_then(Json::texto)
        .unwrap()
        .contains("inteiro"));
    let b = e.corpo(
        "setVariable",
        Json::objeto()
            .com("variablesReference", 1)
            .com("name", "soma")
            .com("value", "soma * 0 + 100"),
    );
    assert_eq!(b.obter("value").and_then(Json::texto), Some("100"));
    assert_eq!(avaliar(&mut e, "soma"), "100");
    e.corpo("continue", Json::objeto());
    e.evento("stopped");
    assert_eq!(
        (avaliar(&mut e, "i"), avaliar(&mut e, "soma")),
        ("4".into(), "103".into())
    );
    // A reexecução repete a mudança: um passo antes, soma já é 103.
    e.corpo("stepBack", Json::objeto());
    e.evento("stopped");
    assert_eq!(avaliar(&mut e, "soma"), "103");
    e.corpo("setBreakpoints", pontos(&p, &[]));
    e.corpo("continue", Json::objeto());
    e.evento("terminated");
    assert_eq!(e.saidas("stdout"), "112\n");
    e.fim();
}

const ERROS: &str = "\
função dividir(a: inteiro, b: inteiro): inteiro {
    falhar Erro(\"divisão por zero\");
}
tente {
    escreva(dividir(1, 0));
} pegue (falha) {
    escreva(\"pegou\");
}
var v = [1];
escreva(v[3]);
";

#[test]
fn filtros_de_excecao() {
    let p = programa("filtros", ERROS);
    // Todos os erros: para no que o pegue trata e no que encerra o programa.
    let mut e = Editor::novo();
    e.iniciar(&p, Json::objeto());
    e.corpo(
        "setExceptionBreakpoints",
        Json::objeto().com("filters", Json::Lista(vec!["todas".into()])),
    );
    e.corpo("configurationDone", Json::objeto());
    let s = e.evento("stopped");
    assert_eq!(razao(&s), "exception");
    assert!(s
        .obter("text")
        .and_then(Json::texto)
        .unwrap()
        .contains("divisão por zero"));
    let pilha = e.pilha();
    assert_eq!(pilha[0], ("dividir".to_string(), 2));
    let info = e.corpo("exceptionInfo", Json::objeto().com("threadId", 1));
    assert_eq!(
        info.obter("breakMode").and_then(Json::texto),
        Some("always")
    );
    e.corpo("continue", Json::objeto());
    let s = e.evento("stopped");
    assert_eq!(razao(&s), "exception");
    assert_eq!(e.pilha()[0].1, 10);
    let info = e.corpo("exceptionInfo", Json::objeto().com("threadId", 1));
    assert_eq!(
        info.obter("breakMode").and_then(Json::texto),
        Some("unhandled")
    );
    e.corpo("continue", Json::objeto());
    assert_eq!(
        e.evento("exited").obter("exitCode").and_then(Json::inteiro),
        Some(1)
    );
    assert_eq!(e.saidas("stdout"), "pegou\n");
    e.fim();

    // Nenhum filtro: o programa roda até o fim e o erro só aparece no console.
    let mut e = Editor::novo();
    e.iniciar(&p, Json::objeto());
    e.corpo(
        "setExceptionBreakpoints",
        Json::objeto().com("filters", Json::Lista(Vec::new())),
    );
    e.corpo("configurationDone", Json::objeto());
    assert_eq!(
        e.evento("exited").obter("exitCode").and_then(Json::inteiro),
        Some(1)
    );
    assert!(!e
        .guardadas
        .iter()
        .any(|m| m.obter("event").and_then(Json::texto) == Some("stopped")));
    assert!(e.saidas("stderr").contains("erro[E3007]"));
    e.fim();
}

#[test]
fn objeto_com_visualizar_tem_a_variavel_desenho() {
    let p = programa(
        "desenho",
        "@visualizar(como: \"pilha\")
classe Pilha {
    itens: inteiro[] = [];
}
var p = novo Pilha();
p.itens.adicionar(7);
escreva(\"fim\");
",
    );
    let mut e = Editor::novo();
    e.iniciar(&p, Json::objeto());
    e.corpo("setBreakpoints", pontos(&p, &[linha(7)]));
    e.corpo("configurationDone", Json::objeto());
    e.evento("stopped");
    let globais = e.variaveis(1);
    let (_, _, referencia) = globais.iter().find(|v| v.0 == "p").unwrap().clone();
    let campos = e.variaveis(referencia);
    assert_eq!(campos[0].0, "desenho", "{campos:?}");
    assert!(campos[0].1.contains("│ 7 │ ← topo"), "{campos:?}");
    assert_eq!(campos[1].0, "itens");
    e.corpo("setBreakpoints", pontos(&p, &[]));
    e.corpo("continue", Json::objeto().com("threadId", 1));
    e.evento("exited");
    e.evento("terminated");
    e.fim();
}
