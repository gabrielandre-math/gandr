//! O pacote `web` (pacotes/web), escrito em Gandr sobre `rede.servirHttp`, e a
//! lista de tarefas de `exemplos/web`: os testes do pacote (`gandr testar`), o
//! servidor de verdade numa porta local (127.0.0.1, nada de internet) e o
//! empacotamento, numa cópia em pasta temporária para não sujar o repositório.

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn gandr() -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_gandr"));
    c.env("NO_COLOR", "1");
    c
}

/// Uma porta livre. Outro teste que abre um processo nessa hora fica por um
/// instante com uma cópia do ouvinte daqui, e quem se conecta nela cai logo
/// depois. Por isso a porta só sai quando ninguém mais atende.
fn porta_livre() -> u16 {
    let porta = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    #[cfg(unix)]
    while TcpStream::connect(("127.0.0.1", porta)).is_ok() {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    porta
}

/// Uma requisição crua; devolve (estado, cabeçalhos em minúsculas, corpo).
fn pedir(porta: u16, pedido: &str) -> (u16, Vec<(String, String)>, String) {
    let mut s = None;
    for _ in 0..250 {
        match TcpStream::connect(("127.0.0.1", porta)) {
            Ok(c) => {
                s = Some(c);
                break;
            }
            Err(_) => thread::sleep(Duration::from_millis(20)),
        }
    }
    let mut s = s.expect("o servidor não abriu a porta");
    s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    s.write_all(pedido.as_bytes()).unwrap();
    let mut bruto = Vec::new();
    s.read_to_end(&mut bruto).unwrap();
    let texto = String::from_utf8(bruto).unwrap();
    let (cabeca, corpo) = texto.split_once("\r\n\r\n").expect("resposta HTTP");
    let mut linhas = cabeca.split("\r\n");
    let estado: u16 = linhas
        .next()
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let cabecalhos = linhas
        .map(|l| {
            let (k, v) = l.split_once(':').unwrap();
            (k.trim().to_ascii_lowercase(), v.trim().to_string())
        })
        .collect();
    (estado, cabecalhos, corpo.to_string())
}

fn cabecalho<'a>(cs: &'a [(String, String)], nome: &str) -> &'a str {
    cs.iter()
        .find(|(k, _)| k == nome)
        .map(|(_, v)| v.as_str())
        .unwrap_or("")
}

fn get(porta: u16, caminho: &str, extras: &str) -> (u16, Vec<(String, String)>, String) {
    pedir(
        porta,
        &format!("GET {caminho} HTTP/1.1\r\nHost: teste\r\n{extras}\r\n"),
    )
}

fn post(
    porta: u16,
    caminho: &str,
    tipo: &str,
    corpo: &str,
) -> (u16, Vec<(String, String)>, String) {
    pedir(
        porta,
        &format!(
            "POST {caminho} HTTP/1.1\r\nHost: teste\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\n\r\n{corpo}",
            corpo.len()
        ),
    )
}

struct Servidor(Child);

impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn testes_do_pacote_passam() {
    let saida = gandr()
        .arg("testar")
        .current_dir(raiz().join("pacotes/web"))
        .output()
        .unwrap();
    let texto = String::from_utf8_lossy(&saida.stdout);
    assert!(
        saida.status.success(),
        "{texto}\n{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(texto.contains("17 testes, 17 passaram"), "{texto}");
}

#[test]
fn lista_de_tarefas_numa_porta_local() {
    let porta = porta_livre();
    let pedidos = 9;
    let filho = gandr()
        .arg("principal.gandr")
        .arg("--")
        .arg(format!("--porta={porta}"))
        .arg(format!("--maximo={pedidos}"))
        .current_dir(raiz().join("exemplos/web"))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut servidor = Servidor(filho);

    // 1. API em JSON
    let (e, cs, corpo) = get(porta, "/api/tarefas", "");
    assert_eq!(e, 200);
    assert_eq!(cabecalho(&cs, "content-type"), "application/json");
    assert_eq!(cabecalho(&cs, "x-requisicao"), "1", "o intermediário marca");
    assert!(
        corpo.contains("\"título\": \"estudar recursão\""),
        "{corpo}"
    );

    // 2. arquivo estático
    let (e, cs, corpo) = get(porta, "/estatico/estilo.css", "");
    assert_eq!(e, 200);
    assert_eq!(cabecalho(&cs, "content-type"), "text/css; charset=utf-8");
    assert!(corpo.contains("font-family"), "{corpo}");

    // 3. formulário: cria a tarefa, guarda o aviso na sessão e redireciona
    let (e, cs, _) = post(
        porta,
        "/tarefas",
        "application/x-www-form-urlencoded",
        "t%C3%ADtulo=comprar+caf%C3%A9",
    );
    assert_eq!(e, 303);
    assert_eq!(cabecalho(&cs, "location"), "/");
    let cookie = cabecalho(&cs, "set-cookie")
        .split(';')
        .next()
        .unwrap()
        .to_string();
    assert!(cookie.starts_with("gandr_sessao="), "{cookie}");

    // 4. a página inicial mostra o aviso uma vez só, para quem tem o cookie
    let (e, cs, corpo) = get(porta, "/", &format!("Cookie: {cookie}\r\n"));
    assert_eq!(e, 200);
    assert_eq!(cabecalho(&cs, "content-type"), "text/html; charset=utf-8");
    assert!(
        corpo.contains("Tarefa &quot;comprar café&quot; adicionada."),
        "{corpo}"
    );
    assert!(corpo.contains("3 pendente(s) de 3."), "{corpo}");
    let (_, _, corpo) = get(porta, "/", &format!("Cookie: {cookie}\r\n"));
    assert!(!corpo.contains("adicionada"), "o aviso é mostrado uma vez");

    // 5. JSON na ida
    let (e, _, corpo) = post(
        porta,
        "/api/tarefas",
        "application/json",
        "{\"título\": \"revisar\"}",
    );
    assert_eq!(e, 201);
    assert_eq!(
        corpo,
        "{\"id\": 4, \"título\": \"revisar\", \"feita\": false}"
    );

    // 6. parâmetro na rota e 404 em JSON
    let (e, _, corpo) = get(porta, "/api/tarefas/99", "");
    assert_eq!(e, 404);
    assert_eq!(corpo, "{\"erro\": \"tarefa não encontrada\"}");

    // 7. método errado e página que não existe
    let (e, _, _) = pedir(
        porta,
        "PUT /api/tarefas HTTP/1.1\r\nHost: teste\r\nContent-Length: 0\r\n\r\n",
    );
    assert_eq!(e, 405);
    let (e, _, corpo) = get(porta, "/nao-existe", "");
    assert_eq!(e, 404);
    assert!(corpo.contains("não há nada em /nao-existe"), "{corpo}");

    // o servidor para sozinho depois de `--maximo` requisições
    let saida = servidor.0.wait().unwrap();
    assert!(saida.success());
    let mut log = String::new();
    servidor
        .0
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut log)
        .unwrap();
    assert!(log.contains("GET /api/tarefas 200"), "{log}");
    assert!(log.contains("POST /tarefas 303"), "{log}");
    assert!(log.contains("PUT /api/tarefas 405"), "{log}");
    assert_eq!(log.lines().count(), 1 + pedidos, "{log}");
}

#[test]
fn exemplo_sem_porta_simula_as_requisicoes() {
    let saida = gandr()
        .arg("principal.gandr")
        .current_dir(raiz().join("exemplos/web"))
        .output()
        .unwrap();
    let texto = String::from_utf8_lossy(&saida.stdout);
    assert!(saida.status.success(), "{texto}");
    assert!(texto.contains("201 criado"), "{texto}");
    assert!(texto.contains("405 método não permitido"), "{texto}");
}

fn copiar_pasta(de: &Path, para: &Path) {
    fs::create_dir_all(para).unwrap();
    for e in fs::read_dir(de).unwrap() {
        let e = e.unwrap();
        let destino = para.join(e.file_name());
        if e.path().is_dir() {
            if e.file_name() != "alvo" {
                copiar_pasta(&e.path(), &destino);
            }
        } else {
            fs::copy(e.path(), destino).unwrap();
        }
    }
}

#[test]
fn pacote_empacota_sem_publicar() {
    let tmp = std::env::temp_dir().join(format!("gandr-web-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    copiar_pasta(&raiz().join("pacotes/web"), &tmp);
    let saida = gandr()
        .args(["pacote", "empacotar"])
        .current_dir(&tmp)
        .output()
        .unwrap();
    let texto = String::from_utf8_lossy(&saida.stdout);
    assert!(
        saida.status.success(),
        "{texto}{}",
        String::from_utf8_lossy(&saida.stderr)
    );
    assert!(texto.contains("empacotado web 0.1.0"), "{texto}");
    assert!(tmp.join("alvo/pacote/web-0.1.0.tar.gz").is_file());
    let indice = fs::read_to_string(tmp.join("alvo/pacote/web-0.1.0.indice.toml")).unwrap();
    assert!(indice.contains("versao = \"0.1.0\""), "{indice}");
    let _ = fs::remove_dir_all(&tmp);
}
