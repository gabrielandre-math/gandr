//! `leia` interativo no editor web.
//!
//! O programa lê primeiro as linhas do campo de entrada (a "entrada prévia")
//! e depois as respostas já dadas pelo aluno. Quando as duas acabam, pede uma
//! linha à página pela função importada `gandr.pedir_linha`, mandando junto o
//! que o programa escreveu desde o último pedido. A página responde de um de
//! três jeitos:
//!
//! - com uma linha (o trabalhador ficou parado em `Atomics.wait` até o aluno
//!   responder, quando o navegador tem `SharedArrayBuffer`);
//! - com "fim da entrada" (o aluno encerrou a entrada: `leia` dá E3030);
//! - com "falta entrada" (modo de reexecução, sem `SharedArrayBuffer`): o
//!   programa para ali, a página mostra a saída e o campo de resposta e, com a
//!   resposta, roda tudo de novo com as respostas acumuladas, a mesma semente
//!   do aleatório e o mesmo relógio, até o próximo pedido.
//!
//! A resposta traz, além da saída, a transcrição em trechos (o que o programa
//! escreveu e o que o aluno respondeu, na ordem), para a página mostrar as
//! respostas no meio da saída como num terminal.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gandr_cli::json::Json;
use gandr_vm::Ambiente;

use crate::{compilar_web, contadores_json, diagnosticos_no_mapa, erro_json, Mapa, ProjetoWeb};

/// Maior linha que a página pode mandar de uma vez (bytes).
pub const MAIOR_LINHA: usize = 64 * 1024;

/// O que a página respondeu a um pedido de linha.
#[derive(Debug, Clone, PartialEq)]
pub enum Resposta {
    Linha(String),
    /// O aluno encerrou a entrada.
    Fim,
    /// Modo de reexecução: ainda não há resposta.
    Falta,
}

#[cfg(target_arch = "wasm32")]
fn pedir(novo: &str) -> Resposta {
    #[link(wasm_import_module = "gandr")]
    extern "C" {
        /// Devolve o tamanho da linha escrita em `buf`, -1 para fim da
        /// entrada ou -2 para falta de resposta (reexecução).
        fn pedir_linha(texto: *const u8, n: usize, buf: *mut u8, cap: usize) -> i32;
    }
    let mut buf = vec![0u8; MAIOR_LINHA];
    // SAFETY: `novo` e `buf` são válidos durante a chamada; a página escreve
    // no máximo `cap` bytes em `buf`.
    let n = unsafe { pedir_linha(novo.as_ptr(), novo.len(), buf.as_mut_ptr(), buf.len()) };
    match n {
        -1 => Resposta::Fim,
        n if n < 0 => Resposta::Falta,
        n => {
            buf.truncate((n as usize).min(MAIOR_LINHA));
            Resposta::Linha(String::from_utf8_lossy(&buf).into_owned())
        }
    }
}

/// Quem responde aos pedidos de linha fora do navegador (nos testes).
#[cfg(not(target_arch = "wasm32"))]
pub type Pagina = Box<dyn FnMut(&str) -> Resposta>;

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    /// Nos testes (fora do navegador), quem faz o papel da página.
    pub static PAGINA: RefCell<Option<Pagina>> = RefCell::new(None);
}

#[cfg(not(target_arch = "wasm32"))]
fn pedir(novo: &str) -> Resposta {
    PAGINA.with(|p| match p.borrow_mut().as_mut() {
        Some(f) => f(novo),
        None => Resposta::Fim,
    })
}

// ----- saída em fluxo ------------------------------------------------------------------------
//
// Com a transmissão ligada, o que o programa escreve vai para a página durante
// a execução, em lotes (até 256 KiB, ou o que estiver parado há mais de 33 ms),
// em vez de voltar todo de uma vez no fim. A página guarda e mostra; o núcleo
// não guarda a saída, então um programa que escreve milhões de linhas não
// dobra a memória. Tipos dos pedaços: 0 texto, 1 linha respondida pelo aluno
// (eco), 2 figura (JSON `{formato, conteudo, texto}`).

/// Tamanho do lote de texto mandado de uma vez (bytes).
pub const LOTE: usize = 256 * 1024;
/// Texto parado há mais que isto (milissegundos) vai sem esperar o lote encher.
pub const ESPERA_MS: f64 = 33.0;

pub const PEDACO_TEXTO: u32 = 0;
pub const PEDACO_ENTRADA: u32 = 1;
pub const PEDACO_FIGURA: u32 = 2;
/// Os arquivos que o programa mudou até aqui (a mesma lista do resultado).
pub const PEDACO_ARQUIVOS: u32 = 3;

thread_local! {
    static TRANSMITIR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Liga ou desliga a saída em fluxo das próximas execuções interativas.
pub fn definir_transmissao(ligada: bool) {
    TRANSMITIR.with(|t| t.set(ligada));
}

/// A saída em fluxo está ligada?
pub fn transmissao_ligada() -> bool {
    TRANSMITIR.with(|t| t.get())
}

#[cfg(target_arch = "wasm32")]
fn transmitir(tipo: u32, texto: &str) {
    #[link(wasm_import_module = "gandr")]
    extern "C" {
        fn transmitir(tipo: u32, texto: *const u8, n: usize);
    }
    // SAFETY: `texto` é válido durante a chamada; a página copia os bytes.
    unsafe { transmitir(tipo, texto.as_ptr(), texto.len()) }
}

#[cfg(target_arch = "wasm32")]
fn agora_ms() -> f64 {
    #[link(wasm_import_module = "gandr")]
    extern "C" {
        fn agora_ms() -> f64;
    }
    // SAFETY: função sem argumentos que só lê o relógio da página.
    unsafe { agora_ms() }
}

/// Quem recebe os pedaços da saída fora do navegador (o app de computador e os testes).
#[cfg(not(target_arch = "wasm32"))]
pub type Transmissor = Box<dyn FnMut(u32, &str)>;

#[cfg(not(target_arch = "wasm32"))]
thread_local! {
    /// Fora do navegador, quem recebe os pedaços quando a transmissão está ligada.
    pub static TRANSMISSOR: RefCell<Option<Transmissor>> = RefCell::new(None);
}

#[cfg(not(target_arch = "wasm32"))]
fn transmitir(tipo: u32, texto: &str) {
    TRANSMISSOR.with(|t| {
        if let Some(f) = t.borrow_mut().as_mut() {
            f(tipo, texto)
        }
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn agora_ms() -> f64 {
    thread_local! {
        static INICIO: std::time::Instant = std::time::Instant::now();
    }
    INICIO.with(|i| i.elapsed().as_secs_f64() * 1000.0)
}

/// Um pedaço da transcrição: o que o programa escreveu ou o que o aluno
/// respondeu, ou uma figura (o desenho de `desenhar` ou o `mostrar()` de um
/// gráfico ou imagem, com o texto dela).
#[derive(Debug, Clone, PartialEq)]
pub struct Trecho {
    pub entrada: bool,
    pub texto: String,
    /// `Some((formato, conteudo))` numa figura.
    pub figura: Option<(String, String)>,
}

#[derive(Default)]
struct Estado {
    saida: String,
    trechos: Vec<Trecho>,
    previa: VecDeque<String>,
    respostas: VecDeque<String>,
    /// Bytes da saída já mandados à página.
    enviado: usize,
    /// Pede linhas à página quando a entrada acaba?
    perguntar: bool,
    /// Faltou resposta (reexecução): tamanho da saída e dos trechos no pedido.
    faltou: Option<(usize, usize, usize)>,
    /// Texto de uma figura que vai ser escrito em seguida (já está no trecho
    /// da figura, então não entra de novo na transcrição).
    figura_pendente: Option<String>,
    /// Saída em fluxo: a saída vai para a página aos pedaços e não fica aqui.
    transmitir: bool,
    /// Texto escrito e ainda não mandado.
    fluxo: String,
    /// Quando o último lote foi mandado (milissegundos do relógio da página).
    ultimo_envio: f64,
}

impl Estado {
    /// Manda o texto parado.
    fn esvaziar(&mut self) {
        if !self.fluxo.is_empty() {
            transmitir(PEDACO_TEXTO, &self.fluxo);
            self.fluxo.clear();
        }
        self.ultimo_envio = agora_ms();
    }
}

impl Estado {
    fn acrescentar(&mut self, entrada: bool, texto: &str) {
        if self.transmitir {
            self.esvaziar();
            transmitir(
                if entrada {
                    PEDACO_ENTRADA
                } else {
                    PEDACO_TEXTO
                },
                texto,
            );
            return;
        }
        match self.trechos.last_mut() {
            Some(t) if t.entrada == entrada && !entrada && t.figura.is_none() => {
                t.texto.push_str(texto)
            }
            _ => self.trechos.push(Trecho {
                entrada,
                texto: texto.to_string(),
                figura: None,
            }),
        }
    }
}

/// Ambiente da máquina virtual com `leia` interativo.
struct AmbienteWeb(Rc<RefCell<Estado>>);

impl Ambiente for AmbienteWeb {
    /// O botão Executar usa todos os núcleos fora do navegador (no app);
    /// no WebAssembly a máquina já roda numa só.
    fn nucleos_permitidos(&self) -> bool {
        true
    }

    fn escrever(&mut self, texto: &str) {
        let mut e = self.0.borrow_mut();
        if e.transmitir {
            // depois de um pedido sem resposta (reexecução) nada mais aconteceu
            if e.faltou.is_some() {
                return;
            }
            if e.figura_pendente.as_deref() == Some(texto) {
                e.figura_pendente = None;
                return;
            }
            e.fluxo.push_str(texto);
            if e.fluxo.len() >= LOTE {
                e.esvaziar();
            }
            return;
        }
        e.saida.push_str(texto);
        if e.figura_pendente.as_deref() == Some(texto) {
            e.figura_pendente = None;
        } else {
            e.acrescentar(false, texto);
        }
    }

    fn escrever_erro(&mut self, texto: &str) {
        self.escrever(texto);
    }

    fn periodico(&mut self) {
        let mut e = self.0.borrow_mut();
        if e.transmitir && !e.fluxo.is_empty() && agora_ms() - e.ultimo_envio >= ESPERA_MS {
            e.esvaziar();
        }
    }

    fn descarregar(&mut self) {
        let mut e = self.0.borrow_mut();
        if e.transmitir {
            e.esvaziar();
        }
    }

    fn dormir(&mut self, ms: u64) {
        self.descarregar();
        gandr_vm::relogio::dormir(ms);
    }

    fn figura(&mut self, tipo: &str, conteudo: &dyn Fn() -> String, texto: &str) {
        let mut e = self.0.borrow_mut();
        if e.transmitir {
            if e.faltou.is_some() {
                return;
            }
            e.esvaziar();
            let j = Json::objeto()
                .com("formato", tipo)
                .com("conteudo", conteudo())
                .com("texto", texto);
            transmitir(PEDACO_FIGURA, &j.escrever());
            e.figura_pendente = Some(texto.to_string());
            return;
        }
        e.trechos.push(Trecho {
            entrada: false,
            texto: texto.to_string(),
            figura: Some((tipo.to_string(), conteudo())),
        });
        e.figura_pendente = Some(texto.to_string());
    }

    fn ler_linha(&mut self) -> Option<String> {
        let mut e = self.0.borrow_mut();
        if e.faltou.is_some() {
            return None;
        }
        if let Some(l) = e.previa.pop_front() {
            return Some(l);
        }
        if let Some(l) = e.respostas.pop_front() {
            e.acrescentar(true, &l);
            return Some(l);
        }
        if !e.perguntar {
            return None;
        }
        let novo = if e.transmitir {
            // o que foi escrito já está na página
            e.esvaziar();
            let mudancas = gandr_vm::ambiente::mudancas_da_pasta();
            if !mudancas.is_empty() {
                transmitir(PEDACO_ARQUIVOS, &mudancas_json(mudancas).escrever());
            }
            String::new()
        } else {
            e.saida[e.enviado..].to_string()
        };
        e.enviado = e.saida.len();
        // a página pode demorar (o aluno digitando): nada fica emprestado
        drop(e);
        let r = pedir(&novo);
        let mut e = self.0.borrow_mut();
        match r {
            Resposta::Linha(l) => {
                let l = l.trim_end_matches(['\n', '\r']).to_string();
                e.acrescentar(true, &l);
                Some(l)
            }
            Resposta::Fim => None,
            Resposta::Falta => {
                let n = (
                    e.saida.len(),
                    e.trechos.len(),
                    e.trechos.last().map_or(0, |t| t.texto.len()),
                );
                e.faltou = Some(n);
                None
            }
        }
    }
}

fn trechos_json(ts: &[Trecho]) -> Json {
    Json::Lista(
        ts.iter()
            .map(|t| match &t.figura {
                Some((formato, conteudo)) => Json::objeto()
                    .com("tipo", "figura")
                    .com("texto", t.texto.as_str())
                    .com("formato", formato.as_str())
                    .com("conteudo", conteudo.as_str()),
                None => Json::objeto()
                    .com("tipo", if t.entrada { "entrada" } else { "saida" })
                    .com("texto", t.texto.as_str()),
            })
            .collect(),
    )
}

/// Os arquivos que o programa gravou (`texto`) ou apagou (`texto` nulo).
fn mudancas_json(mudancas: Vec<(String, Option<String>)>) -> Json {
    Json::Lista(
        mudancas
            .into_iter()
            .map(|(nome, texto)| Json::objeto().com("nome", nome).com("texto", texto))
            .collect(),
    )
}

/// Executa o programa principal do projeto com `leia` interativo. `entrada` é
/// o campo de entrada (lido primeiro, sem eco); `respostas` são as linhas já
/// respondidas pelo aluno (lidas depois, com eco na transcrição); `perguntar`
/// diz se a página quer ser chamada quando as duas acabarem.
///
/// Resposta: os campos de [`crate::executar_projeto`] mais `trechos`
/// (`[{tipo: "saida"|"entrada", texto}]`, e `{tipo: "figura", texto,
/// formato, conteudo}` para cada figura, como o desenho de `desenhar`), `respostas_usadas` e
/// `falta_entrada` (o programa parou esperando uma resposta, no modo de
/// reexecução; aí `saida` e `trechos` vão até o pedido e não há erro).
/// Com a saída em fluxo ligada ([`definir_transmissao`]), o que o programa
/// escreve vai aos pedaços durante a execução, `saida` e `trechos` voltam
/// vazios e `transmitido` é verdadeiro. `arquivos` traz o que o programa
/// gravou ou apagou na pasta do projeto, e antes de cada pedido de linha as
/// mudanças até ali vão num pedaço, para não se perderem se o aluno parar.
pub fn executar_interativo(
    p: &ProjetoWeb,
    entrada: &str,
    respostas: &[String],
    perguntar: bool,
    limite: Option<u64>,
) -> Json {
    let proj = match compilar_web(p) {
        Ok(proj) => proj,
        Err((mapa, ds)) => {
            return Json::objeto()
                .com("saida", "")
                .com("erro", Json::Nulo)
                .com("compilou", false)
                .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
                .com("contadores", Json::Nulo)
                .com("trechos", Json::Lista(Vec::new()))
                .com("respostas_usadas", 0)
                .com("falta_entrada", false)
        }
    };
    let pasta = p.abrir_pasta();
    let mapa = Mapa::de_modulos(&proj.modulos);
    let estado = Rc::new(RefCell::new(Estado {
        previa: entrada.lines().map(String::from).collect(),
        respostas: respostas.iter().cloned().collect(),
        perguntar,
        transmitir: transmissao_ligada(),
        ultimo_envio: agora_ms(),
        ..Estado::default()
    }));
    let mut vm = gandr_cli::nova_vm(Box::new(AmbienteWeb(estado.clone())));
    crate::preparar_execucao(&mut vm, limite);
    let mut ds = proj.avisos.clone();
    let r = gandr_cli::executar_projeto(&mut vm, &proj);
    let contadores = vm.contadores;
    drop(vm);
    let mut e = estado.borrow_mut();
    if e.transmitir {
        e.esvaziar();
    }
    let falta = e.faltou.is_some();
    if let Some((n_saida, n_trechos, n_ultimo)) = e.faltou {
        // o que veio depois do pedido (um `tente` que pegou o E3030, por
        // exemplo) não aconteceu de verdade: vai até o pedido
        e.saida.truncate(n_saida);
        e.trechos.truncate(n_trechos);
        if let Some(t) = e.trechos.last_mut() {
            t.texto.truncate(n_ultimo);
        }
    }
    // E0000 é o fim pedido pelo próprio programa; na falta de resposta, o
    // erro de entrada acabada é só o sinal de parar
    let erro = r.err().filter(|er| er.codigo != "E0000" && !falta);
    if let Some(er) = &erro {
        ds.push(er.para_diagnostico());
    }
    let usadas = respostas.len() - e.respostas.len();
    Json::objeto()
        .com("saida", e.saida.as_str())
        .com("erro", erro.as_ref().map(|er| erro_json(&mapa, er)))
        .com("compilou", true)
        .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
        .com("contadores", contadores_json(&contadores))
        .com("trechos", trechos_json(&e.trechos))
        .com("respostas_usadas", usadas)
        .com("falta_entrada", falta)
        .com("transmitido", e.transmitir)
        .com("arquivos", mudancas_json(pasta.mudancas()))
}
