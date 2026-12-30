//! O módulo `rede` de verdade: cliente HTTP, TCP e servidor HTTP contra
//! servidores locais em outras threads (127.0.0.1, porta escolhida pelo
//! sistema). Nada aqui depende da internet. A suíte de conformidade roda
//! isolada e só vê a rede recusada, por isso estes casos ficam aqui.

use gandr_cli::{compilar, executar, nova_vm};
use gandr_vm::Captura;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

fn rodar(texto: &str) -> String {
    let c = compilar(texto).unwrap_or_else(|d| panic!("não compilou: {d:?}"));
    let cap = Captura::default();
    let saida = cap.saida.clone();
    let mut vm = nova_vm(Box::new(cap));
    if let Err(e) = executar(&mut vm, &c) {
        panic!("erro na execução: {} ({})", e.mensagem, e.codigo);
    }
    drop(vm);
    let s = saida.borrow().clone();
    s
}

/// Lê uma requisição: (linha, cabeçalhos em minúsculas, corpo).
fn ler_req(s: &mut TcpStream) -> (String, Vec<(String, String)>, String) {
    let mut r = BufReader::new(s.try_clone().unwrap());
    let mut linha = String::new();
    r.read_line(&mut linha).unwrap();
    let mut cabecalhos = Vec::new();
    loop {
        let mut l = String::new();
        r.read_line(&mut l).unwrap();
        let l = l.trim_end().to_string();
        if l.is_empty() {
            break;
        }
        let (k, v) = l.split_once(':').unwrap();
        cabecalhos.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
    }
    let n: usize = cabecalhos
        .iter()
        .find(|(k, _)| k == "content-length")
        .map(|(_, v)| v.parse().unwrap())
        .unwrap_or(0);
    let mut corpo = vec![0u8; n];
    r.read_exact(&mut corpo).unwrap();
    (
        linha.trim_end().to_string(),
        cabecalhos,
        String::from_utf8(corpo).unwrap(),
    )
}

fn responder(s: &mut TcpStream, estado: &str, extras: &str, corpo: &str) {
    let r = format!(
        "HTTP/1.1 {estado}\r\nContent-Length: {}\r\nConnection: close\r\n{extras}\r\n{corpo}",
        corpo.len()
    );
    let _ = s.write_all(r.as_bytes());
}

/// Um servidor HTTP de teste, com algumas rotas.
fn servidor_http() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = l.local_addr().unwrap().port();
    thread::spawn(move || {
        for s in l.incoming() {
            let Ok(mut s) = s else { continue };
            thread::spawn(move || {
                let (linha, cabs, corpo) = ler_req(&mut s);
                let mut partes = linha.split(' ');
                let metodo = partes.next().unwrap().to_string();
                let alvo = partes.next().unwrap().to_string();
                let cab = |n: &str| {
                    cabs.iter()
                        .find(|(k, _)| k == n)
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default()
                };
                match alvo.as_str() {
                    "/ola" => responder(
                        &mut s,
                        "200 OK",
                        "Content-Type: text/plain; charset=utf-8\r\nX-Teste: sim\r\n",
                        "olá, Gandr",
                    ),
                    "/eco" => {
                        let j = format!(
                            "{{\"metodo\": \"{metodo}\", \"tipo\": \"{}\", \"corpo\": {:?}}}",
                            cab("content-type"),
                            corpo
                        );
                        responder(
                            &mut s,
                            "201 Created",
                            "Content-Type: application/json\r\n",
                            &j,
                        )
                    }
                    "/metodo" => responder(&mut s, "200 OK", "", &metodo),
                    "/cab" => responder(&mut s, "200 OK", "", &cab("x-token")),
                    "/host" => responder(&mut s, "200 OK", "", &cab("host")),
                    "/redir" => responder(&mut s, "302 Found", "Location: /ola\r\n", ""),
                    "/redir303" => responder(&mut s, "303 See Other", "Location: metodo\r\n", ""),
                    "/ciclo" => responder(&mut s, "302 Found", "Location: /ciclo\r\n", ""),
                    "/pedacos" => {
                        let _ = s.write_all(
                            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nGand\r\n9\r\nr em peda\r\n4\r\n\xc3\xa7os\r\n0\r\n\r\n",
                        );
                    }
                    "/lento" => {
                        thread::sleep(Duration::from_millis(1500));
                        responder(&mut s, "200 OK", "", "tarde")
                    }
                    "/consulta?q=a%20b&n=2" => responder(&mut s, "200 OK", "", "consulta ok"),
                    _ => responder(&mut s, "404 Not Found", "", "nada aqui"),
                }
            });
        }
    });
    porta
}

#[test]
fn cliente_http() {
    let porta = servidor_http();
    let prog = format!(
        r#"importar rede;
var base = "http://127.0.0.1:{porta}";
var r = rede.obter(base + "/ola");
escreva(r.estado, r.ok, r.mensagem, r.texto());
escreva(r.cabeçalho("x-teste"), r.cabeçalhos["content-type"], r.url == base + "/ola");
escreva(r);
var dados: dicionário<texto, qualquer> = {{"nome": "Ana", "nota": 9.5}};
var env = rede.enviar(base + "/eco", dados);
escreva(env.estado, env.json()["metodo"], env.json()["tipo"], env.json()["corpo"]);
escreva(rede.enviar(base + "/eco", "texto puro").json()["tipo"]);
escreva(rede.atualizar(base + "/metodo", "x").texto(), rede.modificar(base + "/metodo").texto(), rede.remover(base + "/metodo").texto());
escreva(rede.requisição("options", base + "/metodo").texto());
escreva(rede.obter(base + "/cab", {{"X-Token": "abc123"}}).texto());
escreva(rede.obter(base + "/host").texto() == "127.0.0.1:{porta}");
var d = rede.obter(base + "/redir");
escreva(d.estado, d.texto(), d.url == base + "/ola");
escreva(rede.obter(base + "/redir", redirecionamentos: 0).estado);
escreva(rede.enviar(base + "/redir303", "dados").texto());
escreva(rede.obter(base + "/pedacos").texto());
escreva(rede.obter(base + "/nada").estado, rede.obter(base + "/nada").ok);
escreva(rede.obter(base + "/consulta?q=a%20b&n=2").texto());
tente {{
    rede.obter(base + "/lento", tempoLimite: 200);
}} pegue (erro: Erro) {{
    escreva(erro.mensagem contém "tempo limite de 200 ms");
}}
tente {{
    rede.obter(base + "/ciclo");
}} pegue (erro: Erro) {{
    escreva(erro.mensagem contém "redirecionamentos demais");
}}
var c = rede.cliente(base, {{"X-Token": "do-cliente"}});
escreva(c.obter("/cab").texto(), c.obter("ola").texto());
c.cabeçalho("X-Token", "trocado");
escreva(c.obter("/cab").texto(), c.enviar("/eco", [1, 2]).json()["corpo"]);
escreva(rede.disponível());
"#
    );
    assert_eq!(
        rodar(&prog),
        "200 verdadeiro ok olá, Gandr\n\
         sim text/plain; charset=utf-8 verdadeiro\n\
         <resposta 200 (ok)>\n\
         201 POST application/json {\"nome\": \"Ana\", \"nota\": 9.5}\n\
         text/plain; charset=utf-8\n\
         PUT PATCH DELETE\n\
         OPTIONS\n\
         abc123\n\
         verdadeiro\n\
         200 olá, Gandr verdadeiro\n\
         302\n\
         GET\n\
         Gandr em pedaços\n\
         404 falso\n\
         consulta ok\n\
         verdadeiro\n\
         verdadeiro\n\
         do-cliente olá, Gandr\n\
         trocado [1, 2]\n\
         verdadeiro\n"
    );
}

#[test]
fn conexao_recusada_da_erro_claro() {
    // uma porta que acabou de ser liberada: ninguém ouve nela
    let porta = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let prog = format!(
        r#"importar rede;
tente {{
    rede.obter("http://127.0.0.1:{porta}/");
}} pegue (erro: Erro) {{
    escreva(erro.mensagem);
}}
tente {{
    rede.obter("ftp://exemplo.com");
}} pegue (erro: Erro) {{
    escreva(erro.mensagem);
}}
"#
    );
    assert_eq!(
        rodar(&prog),
        format!(
            "não consegui conectar a 127.0.0.1:{porta}: a conexão foi recusada (não há servidor ouvindo nessa porta)\n\
             a URL \"ftp://exemplo.com\" não é válida: o esquema \"ftp\" não é suportado (só http e https)\n"
        )
    );
}

#[test]
fn tcp_cliente() {
    // servidor de eco por linha, em maiúsculas
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let porta = l.local_addr().unwrap().port();
    thread::spawn(move || {
        let (s, _) = l.accept().unwrap();
        let mut w = s.try_clone().unwrap();
        for linha in BufReader::new(s).lines() {
            let linha = linha.unwrap();
            if linha == "fim" {
                let _ = w.write_all("tchau\nsem quebra".as_bytes());
                break;
            }
            let _ = w.write_all(format!("{}\n", linha.to_uppercase()).as_bytes());
        }
    });
    let prog = format!(
        r#"importar rede;
tendo rede.conectar("127.0.0.1", {porta}, tempoLimite: 5000) como c {{
    c.escreverLinha("olá");
    escreva(c.lerLinha());
    c.escrever("mundo\n");
    escreva(c.lerLinha());
    c.escreverLinha("fim");
    escreva(c.lerTudo());
    escreva(c.lerLinha(), c.fechada(), c.remoto() == "127.0.0.1:{porta}");
}}
"#
    );
    assert_eq!(
        rodar(&prog),
        "OLÁ\nMUNDO\ntchau\nsem quebra\nnulo falso verdadeiro\n"
    );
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

/// Conecta, tentando de novo enquanto o programa Gandr ainda não abriu a porta.
fn conectar_com_espera(porta: u16) -> TcpStream {
    for _ in 0..200 {
        if let Ok(s) = TcpStream::connect(("127.0.0.1", porta)) {
            return s;
        }
        thread::sleep(Duration::from_millis(20));
    }
    panic!("o programa não abriu a porta {porta}");
}

#[test]
fn tcp_servidor() {
    let porta = porta_livre();
    let cliente = thread::spawn(move || {
        let mut s = conectar_com_espera(porta);
        s.write_all(b"ping\n").unwrap();
        let mut resposta = String::new();
        s.read_to_string(&mut resposta).unwrap();
        resposta
    });
    let prog = format!(
        r#"importar rede;
tendo rede.ouvir({porta}) como srv {{
    escreva(srv.porta());
    var c = srv.aceitar();
    var pedido = c.lerLinha();
    c.escreverLinha("recebi " + (pedido ?? ""));
    c.fechar();
    escreva(pedido, c.fechada());
}}
"#
    );
    assert_eq!(rodar(&prog), format!("{porta}\nping verdadeiro\n"));
    assert_eq!(cliente.join().unwrap(), "recebi ping\n");
}

fn requisicao_crua(porta: u16, pedido: &str) -> String {
    let mut s = conectar_com_espera(porta);
    s.write_all(pedido.as_bytes()).unwrap();
    let mut r = String::new();
    s.read_to_string(&mut r).unwrap();
    r
}

#[test]
fn servidor_http_didatico() {
    let porta = porta_livre();
    let cliente = thread::spawn(move || {
        let a = requisicao_crua(
            porta,
            "GET /ola?nome=Ana%20Maria HTTP/1.1\r\nHost: x\r\n\r\n",
        );
        let b = requisicao_crua(
            porta,
            "POST /dados HTTP/1.1\r\nHost: x\r\nContent-Length: 5\r\n\r\n12345",
        );
        let c = requisicao_crua(porta, "GET /falta HTTP/1.1\r\nHost: x\r\n\r\n");
        (a, b, c)
    });
    let prog = format!(
        r#"importar rede;
função tratar(req: dicionário<texto, qualquer>): qualquer {{
    se req["caminho"] == "/ola" {{
        retorna "olá, " + req["parâmetros"]["nome"];
    }}
    se req["método"] == "POST" {{
        var r: dicionário<texto, qualquer> = {{"recebi": req["corpo"], "tamanho": req["corpo"].tamanho()}};
        retorna r;
    }}
    var resposta: dicionário<texto, qualquer> = {{"estado": 404, "cabeçalhos": {{"X-Gandr": "sim"}}, "corpo": "não achei " + req["caminho"]}};
    retorna resposta;
}}
escreva(rede.servirHttp({porta}, tratar, 3));
"#
    );
    assert_eq!(rodar(&prog), "3\n");
    let (a, b, c) = cliente.join().unwrap();
    assert!(a.starts_with("HTTP/1.1 200 OK\r\n"), "{a}");
    assert!(
        a.contains("Content-Type: text/plain; charset=utf-8\r\n"),
        "{a}"
    );
    assert!(a.ends_with("\r\n\r\nolá, Ana Maria"), "{a}");
    assert!(b.contains("Content-Type: application/json\r\n"), "{b}");
    assert!(
        b.ends_with("{\"recebi\": \"12345\", \"tamanho\": 5}"),
        "{b}"
    );
    assert!(c.starts_with("HTTP/1.1 404 Not Found\r\n"), "{c}");
    assert!(c.contains("X-Gandr: sim\r\n"), "{c}");
    assert!(c.ends_with("não achei /falta"), "{c}");
}

#[test]
fn servidor_http_atende_o_proprio_cliente() {
    // o servidor numa thread com a sua máquina, o cliente noutra
    let porta = porta_livre();
    let servidor = thread::spawn(move || {
        rodar(&format!(
            r#"importar rede;
função eco(req: dicionário<texto, qualquer>): qualquer {{
    retorna {{"eco": req["corpo"], "método": req["método"]}};
}}
escreva(rede.servirHttp({porta}, eco, 1));
"#
        ))
    });
    // espera o servidor abrir a porta sem consumir a requisição
    for _ in 0..200 {
        thread::sleep(Duration::from_millis(20));
        if TcpListener::bind(("127.0.0.1", porta)).is_err() {
            break;
        }
    }
    let saida = rodar(&format!(
        r#"importar rede;
var r = rede.enviar("http://127.0.0.1:{porta}/", {{"a": 1}});
escreva(r.estado, r.json()["método"], r.json()["eco"]);
"#
    ));
    assert_eq!(saida, "200 POST {\"a\": 1}\n");
    assert_eq!(servidor.join().unwrap(), "1\n");
}
