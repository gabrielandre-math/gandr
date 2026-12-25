//! As contas de IA deste computador para o editor aberto no navegador.
//!
//! Uma página não pode receber a volta do login do ChatGPT nem rodar o Claude
//! Code. O app já faz as duas coisas, então o editor web pede a ele: um
//! servidor pequeno em 127.0.0.1 faz o login, lista os modelos e envia o
//! pedido. Nenhum token vai para a página; ela só recebe o estado da conta e
//! a resposta.
//!
//! Qualquer site aberto no navegador alcança o 127.0.0.1, por isso:
//!
//! - o servidor só escuta nesta máquina e confere o `Host` (um domínio que
//!   aponte para 127.0.0.1 é recusado);
//! - só responde às origens de [`ORIGENS`]: o editor publicado e a cópia local;
//! - o primeiro uso pede permissão na janela do Gandr, com um código que
//!   aparece nos dois lados. A página recebe uma chave aleatória e o app guarda
//!   só o SHA-256 dela;
//! - só os provedores com conta passam, sempre no endereço oficial deles;
//! - no modo prova, tudo é recusado.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use gandr_cli::ia::{self, Protocolo};
use gandr_cli::json::Json;

use crate::chatgpt::{aleatorio, desafio as resumo};
use crate::ia::{erro, recusa_da_prova};

/// As portas que a página procura, nesta ordem (web/ui/src/ponte.ts).
pub const PORTAS: [u16; 3] = [47821, 47822, 47823];
/// De onde o editor pode chamar.
pub const ORIGENS: [&str; 3] = [
    "https://gabrielandre-math.github.io",
    "http://localhost:8000",
    "http://127.0.0.1:8000",
];
const MAIOR_CABECALHO: usize = 16 << 10;
const MAIOR_CORPO: usize = 2 << 20;
const MAIS_CONEXOES: usize = 16;
const MAIS_NAVEGADORES: usize = 8;
/// Quanto a pergunta fica na janela, e quanto cada espera da página dura.
const PRAZO_DA_PERGUNTA: Duration = Duration::from_secs(180);
const ESPERA: Duration = Duration::from_secs(20);

/// O que o servidor pede ao app (nos testes, um app de mentira).
pub trait App: Send + Sync + 'static {
    fn em_prova(&self) -> bool;
    /// Mostra a pergunta na janela. A resposta volta por [`Navegador::responder`].
    fn perguntar(&self, pergunta: &str, codigo: &str, origem: &str);
    /// A pergunta não vale mais: a página desistiu ou o prazo passou.
    fn desistir(&self, pergunta: &str);
    fn chatgpt(&self) -> String;
    fn chatgpt_entrar(&self, outra: bool) -> String;
    fn chatgpt_cancelar(&self);
    fn chatgpt_sair(&self) -> String;
    fn claude(&self) -> String;
    fn modelos(&self, provedor: &str) -> String;
    fn pedir(&self, pedido: &str) -> String;
}

#[derive(Debug, Clone, PartialEq)]
struct Ligado {
    origem: String,
    resumo: String,
}

#[derive(Debug, Clone, PartialEq)]
enum Decisao {
    Esperando,
    Sim(String),
    Nao,
}

struct Pergunta {
    id: String,
    origem: String,
    quando: Instant,
    decisao: Decisao,
}

/// Os navegadores que a pessoa permitiu e a pergunta que está na janela.
pub struct Navegador {
    arquivo: Option<PathBuf>,
    ligados: Mutex<Vec<Ligado>>,
    pergunta: Mutex<Option<Pergunta>>,
    decidiu: Condvar,
}

impl Navegador {
    pub fn carregar(arquivo: Option<PathBuf>) -> Navegador {
        let ligados = arquivo
            .as_deref()
            .and_then(|a| std::fs::read_to_string(a).ok())
            .and_then(|t| Json::ler(&t).ok())
            .and_then(|j| {
                Some(
                    j.lista()?
                        .iter()
                        .filter_map(|l| {
                            Some(Ligado {
                                origem: l.obter("origem")?.texto()?.to_string(),
                                resumo: l.obter("resumo")?.texto()?.to_string(),
                            })
                        })
                        .collect(),
                )
            })
            .unwrap_or_default();
        Navegador {
            arquivo,
            ligados: Mutex::new(ligados),
            pergunta: Mutex::new(None),
            decidiu: Condvar::new(),
        }
    }

    fn gravar(&self, ligados: &[Ligado]) {
        let Some(a) = &self.arquivo else { return };
        let lista = ligados
            .iter()
            .map(|l| {
                Json::objeto()
                    .com("origem", l.origem.as_str())
                    .com("resumo", l.resumo.as_str())
            })
            .collect();
        if let Err(e) = gravar_so_meu(a, &Json::Lista(lista).escrever()) {
            eprintln!("gandr: não foi possível guardar os navegadores ligados: {e}");
        }
    }

    /// Quantos navegadores a pessoa permitiu.
    pub fn quantos(&self) -> usize {
        self.ligados.lock().unwrap().len()
    }

    /// Tira a permissão de todos.
    pub fn desligar_todos(&self) {
        let mut l = self.ligados.lock().unwrap();
        l.clear();
        self.gravar(&l);
    }

    fn desligar(&self, chave: &str) {
        let r = resumo(chave);
        let mut l = self.ligados.lock().unwrap();
        l.retain(|x| x.resumo != r);
        self.gravar(&l);
    }

    fn vale(&self, chave: &str, origem: &str) -> bool {
        // compara resumos: o tempo da conta não diz nada sobre a chave
        let r = resumo(chave);
        self.ligados
            .lock()
            .unwrap()
            .iter()
            .any(|l| l.resumo == r && l.origem == origem)
    }

    /// Começa uma pergunta. Uma por vez: devolve `None` se já há outra na janela.
    fn comecar(&self, origem: &str) -> Option<(String, String)> {
        let mut p = self.pergunta.lock().unwrap();
        let ocupada = p.as_ref().is_some_and(|p| {
            p.decisao == Decisao::Esperando && p.quando.elapsed() < PRAZO_DA_PERGUNTA
        });
        if ocupada {
            return None;
        }
        let id = aleatorio();
        let codigo = codigo();
        *p = Some(Pergunta {
            id: id.clone(),
            origem: origem.to_string(),
            quando: Instant::now(),
            decisao: Decisao::Esperando,
        });
        Some((id, codigo))
    }

    /// A resposta da pessoa, vinda da janela do app.
    pub fn responder(&self, id: &str, permitir: bool) -> bool {
        let mut p = self.pergunta.lock().unwrap();
        let Some(p) = p
            .as_mut()
            .filter(|p| p.id == id && p.decisao == Decisao::Esperando)
            .filter(|p| p.quando.elapsed() < PRAZO_DA_PERGUNTA)
        else {
            return false;
        };
        p.decisao = if permitir {
            let chave = aleatorio();
            let mut l = self.ligados.lock().unwrap();
            l.push(Ligado {
                origem: p.origem.clone(),
                resumo: resumo(&chave),
            });
            let sobra = l.len().saturating_sub(MAIS_NAVEGADORES);
            l.drain(..sobra);
            self.gravar(&l);
            Decisao::Sim(chave)
        } else {
            Decisao::Nao
        };
        self.decidiu.notify_all();
        true
    }

    /// Espera a decisão um pouco. A chave sai uma vez só.
    fn esperar(&self, id: &str, origem: &str, quanto: Duration) -> Json {
        let fim = Instant::now() + quanto;
        let mut p = self.pergunta.lock().unwrap();
        loop {
            let Some(a) = p.as_ref().filter(|a| a.id == id && a.origem == origem) else {
                return Json::objeto().com("estado", "expirou");
            };
            match &a.decisao {
                Decisao::Sim(chave) => {
                    let r = Json::objeto()
                        .com("estado", "permitido")
                        .com("chave", chave.as_str());
                    *p = None;
                    return r;
                }
                Decisao::Nao => {
                    *p = None;
                    return Json::objeto().com("estado", "recusado");
                }
                Decisao::Esperando if a.quando.elapsed() >= PRAZO_DA_PERGUNTA => {
                    *p = None;
                    return Json::objeto().com("estado", "expirou");
                }
                Decisao::Esperando => {}
            }
            let falta = fim.saturating_duration_since(Instant::now());
            if falta.is_zero() {
                return Json::objeto().com("estado", "esperando");
            }
            p = self.decidiu.wait_timeout(p, falta).unwrap().0;
        }
    }

    fn cancelar(&self, id: &str) -> bool {
        let mut p = self.pergunta.lock().unwrap();
        let era = p
            .as_ref()
            .is_some_and(|a| a.id == id && a.decisao == Decisao::Esperando);
        if era {
            *p = None;
            self.decidiu.notify_all();
        }
        era
    }
}

/// Quatro algarismos, para a pessoa comparar a página com a janela.
fn codigo() -> String {
    let mut b = [0u8; 4];
    getrandom::fill(&mut b).expect("o sistema não deu números aleatórios");
    format!("{:04}", u32::from_le_bytes(b) % 10_000)
}

fn gravar_so_meu(arquivo: &Path, texto: &str) -> std::io::Result<()> {
    if let Some(p) = arquivo.parent() {
        std::fs::create_dir_all(p)?;
    }
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    o.open(arquivo)?.write_all(texto.as_bytes())
}

// ===== http ======================================================================================

struct Pedido {
    metodo: String,
    caminho: String,
    hospedeiro: String,
    origem: String,
    chave: String,
    corpo: String,
}

fn ler_pedido(s: &mut TcpStream) -> Option<Pedido> {
    let fim = Instant::now() + Duration::from_secs(15);
    let mut lido = Vec::new();
    let mut buf = [0u8; 8192];
    let cabecalho = loop {
        if let Some(i) = lido.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if lido.len() > MAIOR_CABECALHO || Instant::now() > fim {
            return None;
        }
        match s.read(&mut buf) {
            Ok(n) if n > 0 => lido.extend_from_slice(&buf[..n]),
            _ => return None,
        }
    };
    let texto = std::str::from_utf8(&lido[..cabecalho]).ok()?;
    let mut linhas = texto.split("\r\n");
    let mut primeira = linhas.next()?.split(' ');
    let (metodo, caminho) = (primeira.next()?.to_string(), primeira.next()?.to_string());
    let (mut hospedeiro, mut origem, mut chave) = (String::new(), String::new(), String::new());
    let mut tamanho = 0usize;
    for l in linhas {
        let (nome, valor) = l.split_once(':')?;
        let valor = valor.trim();
        match nome.to_ascii_lowercase().as_str() {
            "host" => hospedeiro = valor.to_string(),
            "origin" => origem = valor.to_string(),
            "authorization" => chave = valor.strip_prefix("Bearer ").unwrap_or("").to_string(),
            "content-length" => tamanho = valor.parse().ok()?,
            "transfer-encoding" => return None,
            _ => {}
        }
    }
    if tamanho > MAIOR_CORPO {
        return None;
    }
    let mut corpo = lido.split_off(cabecalho + 4);
    while corpo.len() < tamanho {
        if Instant::now() > fim {
            return None;
        }
        match s.read(&mut buf) {
            Ok(n) if n > 0 => corpo.extend_from_slice(&buf[..n]),
            _ => return None,
        }
    }
    corpo.truncate(tamanho);
    Some(Pedido {
        metodo,
        caminho,
        hospedeiro,
        origem,
        chave,
        corpo: String::from_utf8(corpo).ok()?,
    })
}

fn escrever(s: &mut TcpStream, status: &str, origem: Option<&str>, corpo: &str) {
    let cors = origem.map_or(String::new(), |o| {
        format!(
            "access-control-allow-origin: {o}\r\naccess-control-allow-methods: GET, POST\r\naccess-control-allow-headers: authorization, content-type\r\naccess-control-allow-private-network: true\r\naccess-control-max-age: 600\r\ncross-origin-resource-policy: cross-origin\r\n"
        )
    });
    let _ = write!(
        s,
        "HTTP/1.1 {status}\r\ncontent-type: application/json; charset=utf-8\r\ncontent-length: {}\r\nvary: origin\r\ncache-control: no-store\r\nx-content-type-options: nosniff\r\n{cors}connection: close\r\n\r\n{corpo}",
        corpo.len()
    );
}

/// O pedido da página, só para um provedor com conta e no endereço dele.
fn pedido_permitido(corpo: &str) -> Option<String> {
    let Json::Objeto(campos) = Json::ler(corpo).ok()? else {
        return None;
    };
    let limpo = Json::Objeto(
        campos
            .into_iter()
            .filter(|(k, _)| k != "endereco")
            .collect(),
    );
    com_conta(limpo.obter("provedor")?.texto()?).then(|| limpo.escrever())
}

fn com_conta(provedor: &str) -> bool {
    ia::provedor(provedor)
        .is_some_and(|p| matches!(p.protocolo, Protocolo::ChatGpt | Protocolo::ClaudeCode))
}

fn atender(mut s: TcpStream, porta: u16, nav: &Navegador, app: &dyn App) {
    let _ = s.set_nonblocking(false);
    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
    let _ = s.set_write_timeout(Some(Duration::from_secs(10)));
    let Some(p) = ler_pedido(&mut s) else {
        return escrever(&mut s, "400 Bad Request", None, "{}");
    };
    let certo = [format!("127.0.0.1:{porta}"), format!("localhost:{porta}")];
    if !certo.contains(&p.hospedeiro) || !ORIGENS.contains(&p.origem.as_str()) {
        return escrever(&mut s, "403 Forbidden", None, "{}");
    }
    let origem = Some(p.origem.as_str());
    if p.metodo == "OPTIONS" {
        return escrever(&mut s, "204 No Content", origem, "");
    }
    let (status, corpo) = responder(&p, nav, app);
    escrever(&mut s, status, origem, &corpo);
}

const CERTO: &str = "200 OK";

fn responder(p: &Pedido, nav: &Navegador, app: &dyn App) -> (&'static str, String) {
    if app.em_prova() {
        return ("403 Forbidden", recusa_da_prova().json().escrever());
    }
    let ligado = nav.vale(&p.chave, &p.origem);
    let rota = (p.metodo.as_str(), p.caminho.as_str());
    match rota {
        ("GET", "/gandr") => {
            let j = Json::objeto()
                .com("gandr", env!("CARGO_PKG_VERSION"))
                .com("ligado", ligado);
            return (CERTO, j.escrever());
        }
        ("POST", "/ligar") => {
            let Some((id, codigo)) = nav.comecar(&p.origem) else {
                let e = erro("ocupado", "O Gandr já está perguntando sobre outra página.");
                return ("409 Conflict", e.json().escrever());
            };
            app.perguntar(&id, &codigo, &p.origem);
            let j = Json::objeto().com("pergunta", id).com("codigo", codigo);
            return (CERTO, j.escrever());
        }
        ("GET", c) if c.starts_with("/ligar/") => {
            let id = &c["/ligar/".len()..];
            let r = nav.esperar(id, &p.origem, ESPERA);
            if r.obter("estado").and_then(Json::texto) == Some("expirou") {
                app.desistir(id);
            }
            return (CERTO, r.escrever());
        }
        ("POST", c) if c.starts_with("/ligar/") => {
            let id = &c["/ligar/".len()..];
            if nav.cancelar(id) {
                app.desistir(id);
            }
            return (CERTO, "{}".into());
        }
        _ => {}
    }
    if !ligado {
        let e = erro(
            "sem_permissao",
            "O Gandr pede permissão de novo. Clique em Conectar.",
        );
        return ("401 Unauthorized", e.json().escrever());
    }
    let campo = |nome: &str| {
        Json::ler(&p.corpo)
            .ok()
            .and_then(|j| j.obter(nome).cloned())
    };
    let r = match rota {
        ("GET", "/chatgpt") => app.chatgpt(),
        ("POST", "/chatgpt/entrar") => {
            app.chatgpt_entrar(campo("outra").and_then(|o| o.logico()) == Some(true))
        }
        ("POST", "/chatgpt/cancelar") => {
            app.chatgpt_cancelar();
            "{}".into()
        }
        ("POST", "/chatgpt/sair") => app.chatgpt_sair(),
        ("GET", "/claude") => app.claude(),
        ("POST", "/modelos") => match campo("provedor") {
            Some(Json::Texto(x)) if com_conta(&x) => app.modelos(&x),
            _ => return so_contas(),
        },
        ("POST", "/pedir") => match pedido_permitido(&p.corpo) {
            Some(x) => app.pedir(&x),
            None => return so_contas(),
        },
        ("POST", "/desligar") => {
            nav.desligar(&p.chave);
            "{}".into()
        }
        _ => return ("404 Not Found", "{}".into()),
    };
    (CERTO, r)
}

fn so_contas() -> (&'static str, String) {
    let e = erro(
        "sem_provedor",
        "Pelo navegador, o Gandr só usa a conta do ChatGPT e o Claude Code.",
    );
    ("400 Bad Request", e.json().escrever())
}

/// Escuta na primeira porta livre de `portas` até o app fechar. Devolve a porta.
pub fn servir(portas: &[u16], nav: Arc<Navegador>, app: Arc<dyn App>) -> Option<u16> {
    let ouvinte = portas
        .iter()
        .find_map(|p| TcpListener::bind(("127.0.0.1", *p)).ok())?;
    let porta = ouvinte.local_addr().ok()?.port();
    let abertas = Arc::new(AtomicUsize::new(0));
    std::thread::spawn(move || {
        for s in ouvinte.incoming() {
            let Ok(s) = s else {
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            if abertas.fetch_add(1, Ordering::SeqCst) >= MAIS_CONEXOES {
                abertas.fetch_sub(1, Ordering::SeqCst);
                continue;
            }
            let (nav, app, abertas) = (nav.clone(), app.clone(), abertas.clone());
            std::thread::spawn(move || {
                // solta a vaga mesmo se o atendimento cair no meio
                struct Vaga(Arc<AtomicUsize>);
                impl Drop for Vaga {
                    fn drop(&mut self) {
                        self.0.fetch_sub(1, Ordering::SeqCst);
                    }
                }
                let _vaga = Vaga(abertas);
                atender(s, porta, &nav, &*app);
            });
        }
    });
    Some(porta)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::AtomicBool;

    const EDITOR: &str = ORIGENS[0];

    #[derive(Default)]
    struct DeMentira {
        prova: AtomicBool,
        perguntas: Mutex<Vec<(String, String, String)>>,
        pedidos: Mutex<Vec<String>>,
    }

    impl App for DeMentira {
        fn em_prova(&self) -> bool {
            self.prova.load(Ordering::SeqCst)
        }
        fn perguntar(&self, p: &str, c: &str, o: &str) {
            self.perguntas
                .lock()
                .unwrap()
                .push((p.into(), c.into(), o.into()));
        }
        fn desistir(&self, _: &str) {}
        fn chatgpt(&self) -> String {
            r#"{"conectado":true}"#.into()
        }
        fn chatgpt_entrar(&self, outra: bool) -> String {
            format!(r#"{{"resultado":"ok","outra":{outra}}}"#)
        }
        fn chatgpt_cancelar(&self) {}
        fn chatgpt_sair(&self) -> String {
            "{}".into()
        }
        fn claude(&self) -> String {
            r#"{"pronto":false}"#.into()
        }
        fn modelos(&self, p: &str) -> String {
            format!(r#"{{"modelos":["{p}"]}}"#)
        }
        fn pedir(&self, p: &str) -> String {
            self.pedidos.lock().unwrap().push(p.into());
            r#"{"texto":"oi"}"#.into()
        }
    }

    struct Cena {
        porta: u16,
        nav: Arc<Navegador>,
        app: Arc<DeMentira>,
    }

    fn cena() -> Cena {
        let nav = Arc::new(Navegador::carregar(None));
        let app = Arc::new(DeMentira::default());
        let porta = servir(&[0], nav.clone(), app.clone()).unwrap();
        Cena { porta, nav, app }
    }

    impl Cena {
        fn cru(&self, texto: &str) -> String {
            let mut s = TcpStream::connect(("127.0.0.1", self.porta)).unwrap();
            s.write_all(texto.as_bytes()).unwrap();
            let mut r = String::new();
            let _ = s.read_to_string(&mut r);
            r
        }
        fn pedir(&self, rota: &str, origem: &str, chave: &str, corpo: &str) -> String {
            self.cru(&format!(
                "{rota} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nOrigin: {origem}\r\nAuthorization: Bearer {chave}\r\nContent-Length: {}\r\n\r\n{corpo}",
                self.porta,
                corpo.len()
            ))
        }
        /// Passa pela pergunta e devolve a chave.
        fn ligar(&self) -> String {
            let r = self.pedir("POST /ligar", EDITOR, "", "");
            let (id, codigo, origem) = self.app.perguntas.lock().unwrap().last().unwrap().clone();
            assert!(r.contains(&codigo) && r.contains(&id) && origem == EDITOR);
            assert!(self.nav.responder(&id, true));
            let r = self.pedir(&format!("GET /ligar/{id}"), EDITOR, "", "");
            let j = Json::ler(r.split("\r\n\r\n").nth(1).unwrap()).unwrap();
            j.obter("chave").unwrap().texto().unwrap().to_string()
        }
    }

    #[test]
    fn outro_site_e_outro_nome_sao_recusados() {
        let c = cena();
        let chave = c.ligar();
        for origem in [
            "https://site.example",
            "null",
            "",
            "https://gabrielandre-math.github.io.site.example",
            "http://localhost:3000",
        ] {
            let r = c.pedir("GET /gandr", origem, &chave, "");
            assert!(r.starts_with("HTTP/1.1 403"), "{origem}: {r}");
            assert!(!r.contains("access-control") && !r.contains("ligado"));
        }
        // um domínio que resolve para 127.0.0.1 chega com outro Host
        let r = c.cru(&format!(
            "GET /chatgpt HTTP/1.1\r\nHost: site.example:{}\r\nOrigin: {EDITOR}\r\nAuthorization: Bearer {chave}\r\n\r\n",
            c.porta
        ));
        assert!(r.starts_with("HTTP/1.1 403"), "{r}");
        // sem Origin, como um programa qualquer
        let r = c.cru(&format!(
            "GET /gandr HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n",
            c.porta
        ));
        assert!(r.starts_with("HTTP/1.1 403"), "{r}");
    }

    #[test]
    fn sem_permissao_nada_da_conta_sai() {
        let c = cena();
        for rota in [
            "GET /chatgpt",
            "GET /claude",
            "POST /pedir",
            "POST /modelos",
            "POST /chatgpt/entrar",
        ] {
            let r = c.pedir(rota, EDITOR, "inventada", r#"{"provedor":"chatgpt"}"#);
            assert!(r.starts_with("HTTP/1.1 401"), "{rota}: {r}");
        }
        assert!(c.app.pedidos.lock().unwrap().is_empty());
        assert!(c
            .pedir("GET /gandr", EDITOR, "", "")
            .contains(r#""ligado":false"#));
    }

    #[test]
    fn a_pessoa_permite_e_a_conta_responde() {
        let c = cena();
        let chave = c.ligar();
        assert!(c
            .pedir("GET /chatgpt", EDITOR, &chave, "")
            .contains("conectado"));
        assert!(c
            .pedir("GET /claude", EDITOR, &chave, "")
            .contains("pronto"));
        let r = c.pedir("POST /chatgpt/entrar", EDITOR, &chave, r#"{"outra":true}"#);
        assert!(r.contains(r#""outra":true"#));
        // a chave vale só para a origem que pediu
        let r = c.pedir("GET /chatgpt", ORIGENS[1], &chave, "");
        assert!(r.starts_with("HTTP/1.1 401"));
        c.pedir("POST /desligar", EDITOR, &chave, "");
        let r = c.pedir("GET /chatgpt", EDITOR, &chave, "");
        assert!(r.starts_with("HTTP/1.1 401"));
    }

    #[test]
    fn o_pedido_vai_so_para_as_contas_e_no_endereco_delas() {
        let c = cena();
        let chave = c.ligar();
        let r = c.pedir(
            "POST /pedir",
            EDITOR,
            &chave,
            r#"{"tipo":"passo","provedor":"chatgpt","endereco":"https://site.example/v1"}"#,
        );
        assert!(r.contains(r#""texto":"oi""#));
        let foi = c.app.pedidos.lock().unwrap()[0].clone();
        assert!(!foi.contains("site.example") && foi.contains("chatgpt"));
        for p in ["openai", "ollama", "compativel", "nada"] {
            let corpo = format!(r#"{{"tipo":"passo","provedor":"{p}"}}"#);
            for rota in ["POST /pedir", "POST /modelos"] {
                let r = c.pedir(rota, EDITOR, &chave, &corpo);
                assert!(r.starts_with("HTTP/1.1 400"), "{rota} {p}: {r}");
            }
        }
        assert_eq!(c.app.pedidos.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_pessoa_recusa_e_a_chave_sai_uma_vez_so() {
        let c = cena();
        c.pedir("POST /ligar", EDITOR, "", "");
        let id = c.app.perguntas.lock().unwrap()[0].0.clone();
        // uma pergunta por vez
        let r = c.pedir("POST /ligar", EDITOR, "", "");
        assert!(r.starts_with("HTTP/1.1 409"));
        assert!(!c.nav.responder("outra", true));
        assert!(c.nav.responder(&id, false));
        assert!(!c.nav.responder(&id, true));
        let rota = format!("GET /ligar/{id}");
        assert!(c.pedir(&rota, EDITOR, "", "").contains("recusado"));
        assert!(c.pedir(&rota, EDITOR, "", "").contains("expirou"));
        assert_eq!(c.nav.quantos(), 0);

        c.pedir("POST /ligar", EDITOR, "", "");
        let id = c.app.perguntas.lock().unwrap()[1].0.clone();
        c.nav.responder(&id, true);
        let rota = format!("GET /ligar/{id}");
        // outra origem não leva a chave
        assert!(!c.pedir(&rota, ORIGENS[1], "", "").contains("chave"));
        assert!(c.pedir(&rota, EDITOR, "", "").contains("chave"));
        assert!(!c.pedir(&rota, EDITOR, "", "").contains("chave"));
    }

    #[test]
    fn no_modo_prova_tudo_e_recusado() {
        let c = cena();
        let chave = c.ligar();
        c.app.prova.store(true, Ordering::SeqCst);
        for rota in ["GET /gandr", "POST /ligar", "POST /pedir", "GET /chatgpt"] {
            let r = c.pedir(rota, EDITOR, &chave, r#"{"provedor":"chatgpt"}"#);
            assert!(r.starts_with("HTTP/1.1 403") && r.contains("modo_prova"));
        }
        assert!(c.app.pedidos.lock().unwrap().is_empty());
    }

    #[test]
    fn pedido_grande_ou_torto_nao_derruba() {
        let c = cena();
        let grande = format!(
            "POST /pedir HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nOrigin: {EDITOR}\r\nContent-Length: 99999999\r\n\r\n",
            c.porta
        );
        assert!(c.cru(&grande).starts_with("HTTP/1.1 400"));
        assert!(c.cru("\r\n\r\n").starts_with("HTTP/1.1 400"));
        let previa = c.pedir("OPTIONS /pedir", EDITOR, "", "");
        assert!(previa.starts_with("HTTP/1.1 204") && previa.contains(EDITOR));
        assert!(c
            .pedir("GET /gandr", EDITOR, "", "")
            .starts_with("HTTP/1.1 200"));
    }

    #[test]
    fn o_arquivo_guarda_o_resumo_e_nao_a_chave() {
        let pasta = std::env::temp_dir().join(format!("gandr-navegador-{}", std::process::id()));
        let arquivo = pasta.join("navegadores.json");
        let _ = std::fs::remove_dir_all(&pasta);
        let nav = Navegador::carregar(Some(arquivo.clone()));
        let (id, codigo) = nav.comecar(EDITOR).unwrap();
        assert_eq!(codigo.len(), 4);
        nav.responder(&id, true);
        let r = nav.esperar(&id, EDITOR, Duration::ZERO);
        let chave = r.obter("chave").unwrap().texto().unwrap().to_string();
        assert!(!std::fs::read_to_string(&arquivo).unwrap().contains(&chave));
        let de_novo = Navegador::carregar(Some(arquivo.clone()));
        assert!(de_novo.vale(&chave, EDITOR) && !de_novo.vale("outra", EDITOR));
        de_novo.desligar_todos();
        assert_eq!(Navegador::carregar(Some(arquivo)).quantos(), 0);
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
