//! `tarefa`, `aguardar` e `paralelo para cada`: o programa usando todos os
//! núcleos da máquina.
//!
//! Cada núcleo tem a sua própria máquina virtual, numa thread da fila
//! ([`fila`]). A função que vai para outro núcleo leva cópias dos valores que
//! usa ([`pacote`]): nada é compartilhado, então não há condição de corrida
//! nem trava no programa do aluno. A saída de cada núcleo fica guardada e é
//! escrita na ordem em que o programa sequencial a escreveria: `paralelo
//! para cada` escreve como o laço comum e uma tarefa escreve quando é
//! aguardada.
//!
//! Sem threads (no navegador, com limite de passos, memória ou tempo, no
//! rastreio, no depurador, num ambiente que não libera núcleos ou com
//! `GANDR_NUCLEOS=1`) tudo roda na própria máquina, sobre as mesmas cópias, e
//! o resultado é o mesmo.

mod pacote;

use crate::acelerador::Acelerador;
use crate::{Ambiente, DefMetodo, ErroExec, FnNativa, Resultado, Valor, ValorNativo, Vm};
use gandr_diagnosticos::Span;
use pacote::{decodificar, Caches, Codificador, Modo, Pacote};
use std::any::Any;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

/// Cria o acelerador (o código nativo) de uma máquina de núcleo.
pub type FabricaAcelerador = fn() -> Option<Box<dyn Acelerador>>;

/// O que uma máquina de núcleo copia da principal.
pub(crate) struct Config {
    nativas: Vec<(&'static str, FnNativa)>,
    metodos: Vec<DefMetodo>,
    permitir_ffi: bool,
    argumentos: Vec<String>,
    parada: Option<Arc<AtomicBool>>,
    limite_chamadas: usize,
    fabrica: Option<FabricaAcelerador>,
    limiar: u32,
    /// A caixa da thread principal estava fechada (o app): os núcleos
    /// fecham a deles também, para o programa não ganhar acesso ao disco,
    /// à rede nem a processos rodando em outra thread.
    caixa_fechada: bool,
    /// Os arquivos do projeto em memória, os mesmos da thread principal.
    pasta: Option<crate::ambiente::PastaDividida>,
}

/// Estado do paralelismo dentro de uma máquina.
#[derive(Default)]
pub(crate) struct Estado {
    caches: Caches,
    config: Option<Arc<Config>>,
    /// Tarefas criadas e ainda não aguardadas, na ordem de criação.
    /// As tarefas como o programa as vê (o `Valor::Nativo`), para comparar
    /// pela identidade em `aguardar`.
    pendentes: Vec<Rc<Box<dyn ValorNativo>>>,
    /// Esta máquina roda num núcleo da fila (tarefas dentro dela rodam nela mesma).
    trabalhador: bool,
    usar_nucleos: Option<bool>,
}

impl Estado {
    /// As tarefas ainda não aguardadas (o coletor dos objetos marca os
    /// resultados delas).
    pub(crate) fn pendentes(&self) -> &[Rc<Box<dyn ValorNativo>>] {
        &self.pendentes
    }
}

// ----- erros e saída ---------------------------------------------------------------

/// Erro que atravessa de um núcleo para outro.
struct ErroEnviado {
    codigo: String,
    mensagem: String,
    span: Option<Span>,
    explicacao: Option<String>,
    sugestao: Option<String>,
    pilha: Vec<(String, Span)>,
    valor: Option<Pacote>,
}

/// Códigos de erro recebidos de outro núcleo (os códigos são poucos e fixos).
fn codigo_estatico(c: &str) -> &'static str {
    static CODIGOS: OnceLock<Mutex<HashMap<String, &'static str>>> = OnceLock::new();
    let mut m = CODIGOS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(s) = m.get(c) {
        return s;
    }
    let s: &'static str = Box::leak(c.to_string().into_boxed_str());
    m.insert(c.to_string(), s);
    s
}

fn enviar_erro(vm: &Vm, caches: &mut Caches, e: ErroExec) -> ErroEnviado {
    let valor = e.valor.as_ref().and_then(|v| {
        Codificador::novo(vm, caches, false)
            .pacote(std::slice::from_ref(v))
            .ok()
    });
    ErroEnviado {
        codigo: e.codigo.to_string(),
        mensagem: e.mensagem,
        span: e.span,
        explicacao: e.explicacao,
        sugestao: e.sugestao,
        pilha: e.pilha,
        valor,
    }
}

fn receber_erro(vm: &mut Vm, caches: &mut Caches, e: ErroEnviado) -> ErroExec {
    let valor = e.valor.and_then(|p| {
        decodificar(vm, caches, &p, MODO_VOLTA)
            .ok()
            .and_then(|mut v| v.pop())
    });
    // a pilha de chamadas continua na máquina que esperou
    let mut pilha = e.pilha;
    pilha.extend(vm.pilha_de_chamadas());
    ErroExec {
        codigo: codigo_estatico(&e.codigo),
        mensagem: e.mensagem,
        span: e.span,
        explicacao: e.explicacao,
        sugestao: e.sugestao,
        pilha,
        valor,
    }
}

const MODO_IDA: Modo = Modo {
    aplicar_globais: true,
    reusar_classes: false,
    lembrar_origem: true,
};

const MODO_VOLTA: Modo = Modo {
    aplicar_globais: false,
    reusar_classes: true,
    lembrar_origem: false,
};

/// Trecho escrito por um núcleo: (saída de erro?, texto).
type Segmentos = Vec<(bool, String)>;

/// A saída de uma máquina de núcleo: fica guardada até a principal escrever.
struct Guardada {
    segmentos: Rc<RefCell<Segmentos>>,
}

impl Guardada {
    fn juntar(&self, erro: bool, texto: &str) {
        let mut s = self.segmentos.borrow_mut();
        match s.last_mut() {
            Some((e, t)) if *e == erro => t.push_str(texto),
            _ => s.push((erro, texto.to_string())),
        }
    }
}

impl Ambiente for Guardada {
    fn escrever(&mut self, texto: &str) {
        self.juntar(false, texto);
    }
    fn escrever_erro(&mut self, texto: &str) {
        self.juntar(true, texto);
    }
    fn ler_linha(&mut self) -> Option<String> {
        None
    }
}

fn escrever_segmentos(vm: &mut Vm, segmentos: Segmentos) {
    for (erro, t) in segmentos {
        if erro {
            vm.ambiente.escrever_erro(&t);
        } else {
            vm.ambiente.escrever(&t);
        }
    }
}

// ----- trabalhos -------------------------------------------------------------------

enum Fatia {
    /// Inteiros de `a` até antes de `b`.
    Faixa(i64, i64),
    /// Itens copiados (a raiz do pacote é um vetor).
    Lista(Pacote),
}

enum Trabalho {
    Tarefa {
        config: Arc<Config>,
        pacote: Pacote,
        nglobais: usize,
        semente: u64,
    },
    Pedaco {
        config: Arc<Config>,
        base: Arc<Pacote>,
        itens: Fatia,
        /// Posição do primeiro item no laço inteiro.
        inicio: usize,
        /// Menor posição em que algum pedaço parou (`sustar` ou erro).
        parada: Arc<AtomicUsize>,
        nglobais: usize,
        semente: u64,
    },
}

enum Fim {
    Valor(Pacote),
    Erro(ErroEnviado),
    /// Um pedaço que parou (no primeiro item que deu `sustar` ou erro).
    Parou(Result<Pacote, ErroEnviado>),
    /// Um pedaço que percorreu todos os itens.
    Seguiu,
    /// Um pedaço que nem precisou rodar (outro parou antes dele).
    Cancelado,
}

struct Saida {
    segmentos: Segmentos,
    fim: Fim,
}

enum EstadoJob {
    Pendente(Trabalho),
    Rodando,
    Pronto(Saida),
    Entregue,
}

pub(crate) struct Job {
    estado: Mutex<EstadoJob>,
    pronto: Condvar,
}

// Os valores do Gandr dentro de um trabalho estão todos copiados em
// `Pacote` (sem `Rc`), então o compilador aceita mandar o trabalho para
// outra thread sem nenhum `unsafe`.
const _: () = {
    const fn enviavel<T: Send + Sync>() {}
    enviavel::<Job>();
};

impl Job {
    fn novo(t: Trabalho) -> Arc<Job> {
        Arc::new(Job {
            estado: Mutex::new(EstadoJob::Pendente(t)),
            pronto: Condvar::new(),
        })
    }

    fn travar(&self) -> std::sync::MutexGuard<'_, EstadoJob> {
        self.estado.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Roda o trabalho se ninguém pegou ainda (na thread de quem chama).
    fn rodar_se_pendente(&self) {
        let t = {
            let mut e = self.travar();
            match std::mem::replace(&mut *e, EstadoJob::Rodando) {
                EstadoJob::Pendente(t) => t,
                outro => {
                    *e = outro;
                    return;
                }
            }
        };
        let s = executar_trabalho(t);
        *self.travar() = EstadoJob::Pronto(s);
        self.pronto.notify_all();
    }

    /// Espera o resultado (rodando aqui mesmo se ainda estiver na fila).
    fn esperar(&self) -> Option<Saida> {
        self.rodar_se_pendente();
        let mut e = self.travar();
        loop {
            match std::mem::replace(&mut *e, EstadoJob::Entregue) {
                EstadoJob::Pronto(s) => return Some(s),
                EstadoJob::Rodando => {
                    *e = EstadoJob::Rodando;
                    e = self.pronto.wait(e).unwrap_or_else(|x| x.into_inner());
                }
                EstadoJob::Entregue => return None,
                EstadoJob::Pendente(t) => {
                    *e = EstadoJob::Pendente(t);
                    drop(e);
                    self.rodar_se_pendente();
                    e = self.travar();
                }
            }
        }
    }

    /// Tira da fila um trabalho que ninguém começou.
    fn cancelar(&self) {
        let mut e = self.travar();
        if matches!(*e, EstadoJob::Pendente(_)) {
            *e = EstadoJob::Entregue;
        }
    }
}

// ----- a fila de núcleos -----------------------------------------------------------

struct Fila {
    trabalhos: Mutex<VecDeque<Arc<Job>>>,
    sinal: Condvar,
}

/// Pilha das threads da fila e quanto dela as chamadas podem usar.
const PILHA_NUCLEO: usize = 256 * 1024 * 1024;
const ORCAMENTO_NUCLEO: usize = 240 * 1024 * 1024;

/// Quantos núcleos usar: `GANDR_NUCLEOS` ou todos os da máquina.
pub fn nucleos() -> usize {
    static N: OnceLock<usize> = OnceLock::new();
    *N.get_or_init(|| {
        if cfg!(target_arch = "wasm32") {
            return 1;
        }
        let todos = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);
        std::env::var("GANDR_NUCLEOS")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .filter(|n| *n >= 1)
            .unwrap_or(todos)
    })
}

fn fila() -> &'static Fila {
    static FILA: OnceLock<Fila> = OnceLock::new();
    FILA.get_or_init(|| {
        // a thread que espera também trabalha, então uma a menos
        for i in 1..nucleos() {
            let _ = std::thread::Builder::new()
                .name(format!("gandr-nucleo-{i}"))
                .stack_size(PILHA_NUCLEO)
                .spawn(laco_do_nucleo);
        }
        Fila {
            trabalhos: Mutex::new(VecDeque::new()),
            sinal: Condvar::new(),
        }
    })
}

fn laco_do_nucleo() {
    crate::memoria::definir_orcamento_pilha(ORCAMENTO_NUCLEO);
    let f = fila();
    loop {
        let job = {
            let mut q = f.trabalhos.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if let Some(j) = q.pop_front() {
                    break j;
                }
                q = f.sinal.wait(q).unwrap_or_else(|e| e.into_inner());
            }
        };
        job.rodar_se_pendente();
    }
}

fn enfileirar(jobs: &[Arc<Job>]) {
    let f = fila();
    let mut q = f.trabalhos.lock().unwrap_or_else(|e| e.into_inner());
    q.extend(jobs.iter().cloned());
    drop(q);
    if jobs.len() == 1 {
        f.sinal.notify_one();
    } else {
        f.sinal.notify_all();
    }
}

// ----- a máquina de cada núcleo ----------------------------------------------------

struct Trabalhador {
    vm: Vm,
    config: Arc<Config>,
    caches: Caches,
    segmentos: Rc<RefCell<Segmentos>>,
    /// Última base de `paralelo para cada` recebida, já recriada.
    base: Option<(Arc<Pacote>, Valor)>,
}

impl Trabalhador {
    fn novo(config: Arc<Config>) -> Self {
        let segmentos: Rc<RefCell<Segmentos>> = Rc::default();
        let mut vm = Vm::new(
            config.nativas.clone(),
            config.metodos.clone(),
            Box::new(Guardada {
                segmentos: segmentos.clone(),
            }),
        );
        vm.permitir_ffi = config.permitir_ffi;
        vm.argumentos = config.argumentos.clone();
        vm.parada = config.parada.clone();
        vm.limite_chamadas = config.limite_chamadas;
        vm.acelerador = config.fabrica.and_then(|f| f());
        vm.fabrica_acelerador = config.fabrica;
        vm.limiar_acelerador = config.limiar;
        vm.paralelo = Some(Box::new(Estado {
            trabalhador: true,
            ..Estado::default()
        }));
        Trabalhador {
            vm,
            config,
            caches: Caches::default(),
            segmentos,
            base: None,
        }
    }

    fn preparar(&mut self, nglobais: usize, semente: u64) {
        let vm = &mut self.vm;
        vm.pilha.clear();
        vm.quadros.clear();
        vm.tratadores.clear();
        if vm.globais.len() < nglobais {
            vm.globais.resize(nglobais, Valor::Ausente);
        }
        vm.criar_embutidas();
        vm.iniciar_limites();
        vm.aleatorio = semente | 1;
        self.segmentos.borrow_mut().clear();
    }

    fn enviar(&mut self, v: &Valor) -> Result<Pacote, ErroEnviado> {
        match Codificador::novo(&self.vm, &mut self.caches, false).pacote(std::slice::from_ref(v)) {
            Ok(p) => Ok(p),
            Err(e) => Err(enviar_erro(&self.vm, &mut self.caches, e)),
        }
    }

    fn erro(&mut self, e: ErroExec) -> ErroEnviado {
        let e = self.vm.anotar_erro(e);
        enviar_erro(&self.vm, &mut self.caches, e)
    }

    fn rodar(&mut self, t: Trabalho) -> Saida {
        // as classes guardadas e a função do último pedaço ficam fora da
        // máquina: o coletor dos objetos precisa enxergá-las
        let mut seguros = self.caches.valores();
        if let Some((_, f)) = &self.base {
            seguros.push(f.clone());
        }
        let _segura = crate::monte::Segura::novo(seguros);
        let fim = match t {
            Trabalho::Tarefa {
                pacote,
                nglobais,
                semente,
                ..
            } => {
                self.preparar(nglobais.max(pacote.globais_necessarias()), semente);
                self.base = None;
                match decodificar(&mut self.vm, &mut self.caches, &pacote, MODO_IDA) {
                    Err(e) => Fim::Erro(self.erro(e)),
                    Ok(raizes) => {
                        let f = raizes.into_iter().next().unwrap_or(Valor::Nulo);
                        match self.vm.chamar_livre(&f, &[]) {
                            Ok(v) => match self.enviar(&v) {
                                Ok(p) => Fim::Valor(p),
                                Err(e) => Fim::Erro(e),
                            },
                            Err(e) => Fim::Erro(self.erro(e)),
                        }
                    }
                }
            }
            Trabalho::Pedaco {
                base,
                itens,
                inicio,
                parada,
                nglobais,
                semente,
                ..
            } => {
                if parada.load(Ordering::Relaxed) < inicio {
                    Fim::Cancelado
                } else {
                    self.preparar(nglobais.max(base.globais_necessarias()), semente);
                    self.pedaco(base, itens, inicio, &parada)
                }
            }
        };
        let segmentos = std::mem::take(&mut *self.segmentos.borrow_mut());
        Saida { segmentos, fim }
    }

    fn pedaco(
        &mut self,
        base: Arc<Pacote>,
        itens: Fatia,
        inicio: usize,
        parada: &AtomicUsize,
    ) -> Fim {
        let f = match &self.base {
            Some((b, f)) if Arc::ptr_eq(b, &base) => f.clone(),
            _ => match decodificar(&mut self.vm, &mut self.caches, &base, MODO_IDA) {
                Ok(r) => {
                    let f = r.into_iter().next().unwrap_or(Valor::Nulo);
                    self.base = Some((base.clone(), f.clone()));
                    f
                }
                Err(e) => return Fim::Parou(Err(self.erro(e))),
            },
        };
        let lista = match &itens {
            Fatia::Lista(p) => match decodificar(&mut self.vm, &mut self.caches, p, MODO_IDA) {
                Ok(mut r) => match r.pop() {
                    Some(Valor::Vetor(v)) => Some(v),
                    _ => Some(Rc::default()),
                },
                Err(e) => return Fim::Parou(Err(self.erro(e))),
            },
            Fatia::Faixa(..) => None,
        };
        // os itens ficam com o Rust enquanto cada um roda
        let _segura = crate::monte::Segura::novo(
            lista
                .iter()
                .map(|v| Valor::Vetor(v.clone()))
                .chain(std::iter::once(f.clone()))
                .chain(self.caches.valores())
                .collect(),
        );
        let total = match (&itens, &lista) {
            (Fatia::Faixa(a, b), _) => (*b - *a) as usize,
            (_, Some(v)) => v.borrow().len(),
            _ => 0,
        };
        for k in 0..total {
            let pos = inicio + k;
            if k % 64 == 0 && parada.load(Ordering::Relaxed) < pos {
                return Fim::Cancelado;
            }
            let x = match (&itens, &lista) {
                (Fatia::Faixa(a, _), _) => Valor::Inteiro(*a + k as i64),
                (_, Some(v)) => v.borrow()[k].clone(),
                _ => Valor::Nulo,
            };
            match self.vm.chamar_livre(&f, &[x]) {
                Ok(Valor::Nulo) => {}
                Ok(v) => {
                    parada.fetch_min(pos, Ordering::Relaxed);
                    return Fim::Parou(self.enviar(&v));
                }
                Err(e) => {
                    parada.fetch_min(pos, Ordering::Relaxed);
                    return Fim::Parou(Err(self.erro(e)));
                }
            }
        }
        Fim::Seguiu
    }
}

/// A máquina de núcleo desta thread. No fim da thread ela não é desmontada:
/// a desmontagem passaria por outras variáveis da thread (memória, coletor)
/// que já foram destruídas, e o sistema devolve tudo de qualquer jeito.
struct Vaga(RefCell<Option<Trabalhador>>);

impl Drop for Vaga {
    fn drop(&mut self) {
        if let Some(t) = self.0.get_mut().take() {
            std::mem::forget(t);
        }
    }
}

thread_local! {
    static TRABALHADOR: Vaga = const { Vaga(RefCell::new(None)) };
}

fn executar_trabalho(t: Trabalho) -> Saida {
    let config = match &t {
        Trabalho::Tarefa { config, .. } | Trabalho::Pedaco { config, .. } => config.clone(),
    };
    let caixa_antes = crate::ambiente::caixa_fechada();
    crate::ambiente::fechar_caixa(config.caixa_fechada);
    let pasta_antes = crate::ambiente::trocar_pasta(config.pasta.clone());
    let saida = TRABALHADOR.with(|c| {
        let Ok(mut slot) = c.0.try_borrow_mut() else {
            // não acontece: dentro de um núcleo, tarefas rodam na própria máquina
            return Trabalhador::novo(config).rodar(t);
        };
        if !slot
            .as_ref()
            .is_some_and(|w| Arc::ptr_eq(&w.config, &config))
        {
            *slot = Some(Trabalhador::novo(config));
        }
        slot.as_mut().expect("trabalhador").rodar(t)
    });
    crate::ambiente::fechar_caixa(caixa_antes);
    crate::ambiente::trocar_pasta(pasta_antes);
    saida
}

// ----- a tarefa como valor ---------------------------------------------------------

enum EstadoTarefa {
    Rodando(Arc<Job>),
    Pronta(Segmentos, Result<Valor, ErroExec>),
    Entregue(Result<Valor, ErroExec>),
}

/// O valor que `tarefa f(x)` devolve.
pub struct TarefaRt {
    estado: RefCell<EstadoTarefa>,
}

impl std::fmt::Debug for TarefaRt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<tarefa>")
    }
}

impl Drop for TarefaRt {
    fn drop(&mut self) {
        if let EstadoTarefa::Rodando(j) = &*self.estado.borrow() {
            j.cancelar();
        }
    }
}

impl ValorNativo for TarefaRt {
    fn receptor(&self) -> u8 {
        255
    }
    fn valores(&self) -> Vec<Valor> {
        let mut r = Vec::new();
        if let Ok(e) = self.estado.try_borrow() {
            let res = match &*e {
                EstadoTarefa::Rodando(_) => None,
                EstadoTarefa::Pronta(_, x) | EstadoTarefa::Entregue(x) => Some(x),
            };
            match res {
                Some(Ok(v)) => r.push(v.clone()),
                Some(Err(erro)) => r.extend(erro.valor.iter().cloned()),
                None => {}
            }
        }
        r
    }
    fn nome_tipo(&self) -> &'static str {
        "Tarefa"
    }
    fn exibir(&self) -> String {
        match &*self.estado.borrow() {
            EstadoTarefa::Entregue(_) => "<tarefa concluída>".into(),
            _ => "<tarefa>".into(),
        }
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

impl TarefaRt {
    /// Espera, escreve a saída guardada e devolve o resultado.
    fn concluir(&self, vm: &mut Vm) -> Result<Valor, ErroExec> {
        let atual = std::mem::replace(
            &mut *self.estado.borrow_mut(),
            EstadoTarefa::Entregue(Ok(Valor::Nulo)),
        );
        let r = match atual {
            EstadoTarefa::Entregue(r) => r,
            EstadoTarefa::Pronta(seg, r) => {
                escrever_segmentos(vm, seg);
                r
            }
            EstadoTarefa::Rodando(job) => match job.esperar() {
                None => Err(ErroExec::novo("E3130", "a tarefa foi cancelada")),
                Some(s) => {
                    escrever_segmentos(vm, s.segmentos);
                    vm.com_estado(|vm, est| match s.fim {
                        Fim::Valor(p) => decodificar(vm, &mut est.caches, &p, MODO_VOLTA)
                            .map(|mut v| v.pop().unwrap_or(Valor::Nulo)),
                        Fim::Erro(e) => Err(receber_erro(vm, &mut est.caches, e)),
                        _ => Ok(Valor::Nulo),
                    })
                }
            },
        };
        *self.estado.borrow_mut() = EstadoTarefa::Entregue(r.clone());
        r
    }
}

// ----- decisões da máquina principal -----------------------------------------------

impl Vm {
    /// Roda `f` com o estado do paralelismo desta máquina à parte (o
    /// codificador e o decodificador precisam da máquina e dos caches ao
    /// mesmo tempo).
    fn com_estado<T>(&mut self, f: impl FnOnce(&mut Vm, &mut Estado) -> T) -> T {
        let mut est = self.paralelo.take().unwrap_or_default();
        let r = f(self, &mut est);
        // algo chamado dentro de `f` pode ter criado tarefas num estado novo
        if let Some(novo) = self.paralelo.take() {
            est.pendentes.extend(novo.pendentes);
        }
        self.paralelo = Some(est);
        r
    }

    /// Pode usar threads? Só quando nada depende de a execução ser numa
    /// máquina só.
    fn usar_nucleos(&mut self) -> bool {
        if let Some(u) = self.paralelo.as_ref().and_then(|e| e.usar_nucleos) {
            return u;
        }
        let u = !cfg!(target_arch = "wasm32")
            && nucleos() > 1
            && !self.paralelo.as_ref().is_some_and(|e| e.trabalhador)
            && self.ambiente.nucleos_permitidos()
            && self.observador.is_none()
            && self.limite_passos.is_none()
            && self.limite_memoria.is_none()
            && self.limite_tempo.is_none()
            && !self.modo_referencia;
        self.paralelo
            .get_or_insert_with(Default::default)
            .usar_nucleos = Some(u);
        u
    }

    fn config_paralelo(&mut self) -> Arc<Config> {
        if let Some(c) = self.paralelo.as_ref().and_then(|e| e.config.clone()) {
            return c;
        }
        let c = Arc::new(Config {
            nativas: self
                .nomes_nativas
                .iter()
                .copied()
                .zip(self.nativas.iter().copied())
                .collect(),
            metodos: self.metodos.clone(),
            permitir_ffi: self.permitir_ffi,
            argumentos: self.argumentos.clone(),
            parada: self.parada.clone(),
            limite_chamadas: self.limite_chamadas,
            fabrica: self.fabrica_acelerador,
            limiar: self.limiar_acelerador,
            caixa_fechada: crate::ambiente::caixa_fechada(),
            pasta: crate::ambiente::pasta_da_linha(),
        });
        self.paralelo.get_or_insert_with(Default::default).config = Some(c.clone());
        c
    }

    /// Cópia dos valores com as globais que as funções leem.
    fn empacotar(&mut self, raizes: &[Valor]) -> Resultado<Pacote> {
        self.com_estado(|vm, est| Codificador::novo(vm, &mut est.caches, true).pacote(raizes))
    }

    /// Recria os valores na própria máquina, com as globais que eles leem
    /// copiadas no lugar das originais; devolve as globais originais.
    fn desempacotar_aqui(&mut self, p: &Pacote) -> Resultado<(Vec<Valor>, Vec<Valor>)> {
        let originais = self.globais.clone();
        let modo = Modo {
            aplicar_globais: true,
            reusar_classes: true,
            lembrar_origem: false,
        };
        match self.com_estado(|vm, est| decodificar(vm, &mut est.caches, p, modo)) {
            Ok(r) => Ok((r, originais)),
            Err(e) => {
                self.globais = originais;
                Err(e)
            }
        }
    }

    /// Erro com o lugar e a pilha de chamadas de agora (o que a máquina faz
    /// com um erro que sobe até o programa principal).
    fn anotar_erro(&self, mut e: ErroExec) -> ErroExec {
        if e.pilha.is_empty() {
            e.pilha = self.pilha_de_chamadas();
        }
        e
    }

    /// No fim do programa: espera as tarefas que ninguém aguardou e escreve
    /// a saída delas. O primeiro erro de uma delas vira o erro do programa.
    pub(crate) fn concluir_tarefas(&mut self) -> Resultado<()> {
        let mut primeiro = None;
        loop {
            let pendentes = match self.paralelo.as_mut() {
                Some(e) if !e.pendentes.is_empty() => std::mem::take(&mut e.pendentes),
                _ => break,
            };
            for n in pendentes {
                let Some(t) = n.como_any().downcast_ref::<TarefaRt>() else {
                    continue;
                };
                if let Err(e) = t.concluir(self) {
                    primeiro.get_or_insert(e);
                }
            }
        }
        match primeiro {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

// ----- as funções que o compilador chama -------------------------------------------

/// `tarefa f(x)`: o compilador passa uma função sem parâmetros que faz a chamada.
pub fn nativa_tarefa(vm: &mut Vm, args: &[Valor]) -> Resultado<Valor> {
    let f = args.first().cloned().unwrap_or(Valor::Nulo);
    let pacote = vm.empacotar(&[f])?;
    let semente = vm.proximo_aleatorio();
    let estado = if vm.usar_nucleos() {
        let config = vm.config_paralelo();
        let nglobais = vm.globais.len();
        let job = Job::novo(Trabalho::Tarefa {
            config,
            pacote,
            nglobais,
            semente,
        });
        enfileirar(std::slice::from_ref(&job));
        EstadoTarefa::Rodando(job)
    } else {
        // na própria máquina, agora, sobre as cópias e com a saída guardada
        let (raizes, originais) = vm.desempacotar_aqui(&pacote)?;
        // as globais de fora ficam com o Rust enquanto a tarefa roda
        let _segura =
            crate::monte::Segura::novo(originais.iter().chain(raizes.iter()).cloned().collect());
        let segmentos: Rc<RefCell<Segmentos>> = Rc::default();
        let ambiente = std::mem::replace(
            &mut vm.ambiente,
            Box::new(Guardada {
                segmentos: segmentos.clone(),
            }),
        );
        let aleatorio = std::mem::replace(&mut vm.aleatorio, semente | 1);
        let f = raizes.into_iter().next().unwrap_or(Valor::Nulo);
        let r = vm.chamar_livre(&f, &[]).map_err(|e| vm.anotar_erro(e));
        vm.ambiente = ambiente;
        vm.aleatorio = aleatorio;
        vm.globais = originais;
        let seg = std::mem::take(&mut *segmentos.borrow_mut());
        EstadoTarefa::Pronta(seg, r)
    };
    let t: Rc<Box<dyn ValorNativo>> = Rc::new(Box::new(TarefaRt {
        estado: RefCell::new(estado),
    }));
    vm.paralelo
        .get_or_insert_with(Default::default)
        .pendentes
        .push(t.clone());
    Ok(Valor::Nativo(t))
}

/// `aguardar t`.
pub fn nativa_aguardar(vm: &mut Vm, args: &[Valor]) -> Resultado<Valor> {
    let Some(Valor::Nativo(n)) = args.first() else {
        return Err(ErroExec::new_tipo(format!(
            "`aguardar` espera uma tarefa, mas recebeu {}",
            args.first().map_or("nada", |v| v.nome_tipo())
        )));
    };
    let Some(t) = n.como_any().downcast_ref::<TarefaRt>() else {
        return Err(ErroExec::new_tipo(format!(
            "`aguardar` espera uma tarefa, mas recebeu {}",
            n.nome_tipo()
        )));
    };
    if let Some(e) = vm.paralelo.as_mut() {
        e.pendentes.retain(|p| !Rc::ptr_eq(p, n));
    }
    t.concluir(vm)
}

/// Os itens de `paralelo para cada`.
enum Itens {
    Faixa(i64, i64),
    Lista(Vec<Valor>),
}

fn itens(vm: &mut Vm, colecao: &Valor) -> Resultado<Itens> {
    use crate::Iterador;
    let lista = match colecao {
        Valor::Intervalo(f) => {
            let (a, b, inclusivo) = **f;
            let fim = if inclusivo { b.saturating_add(1) } else { b };
            return Ok(Itens::Faixa(a, fim.max(a)));
        }
        Valor::Vetor(v) => v.borrow().to_vec(),
        Valor::Texto(t) => gandr_diagnosticos::grafemas::grafemas(t)
            .into_iter()
            .map(crate::valor_de_grafema)
            .collect(),
        Valor::Dicionario(d) => d
            .borrow()
            .entradas
            .iter()
            .map(|(k, v)| Valor::tupla(vec![k.clone(), v.clone()]))
            .collect(),
        Valor::Conjunto(d) => d.borrow().entradas.iter().map(|(k, _)| k.clone()).collect(),
        Valor::Tupla(t) => t.to_vec(),
        Valor::Extra(e) => match &**e {
            crate::extra::Extra::Passo(p) => {
                let mut it = Iterador::Passo(*p, 0);
                std::iter::from_fn(|| it.proximo()).collect()
            }
            _ => return Err(nao_percorre(colecao)),
        },
        Valor::Objeto(_) => match vm.iterador_objeto(colecao.clone())? {
            Iterador::Objeto(o) => {
                let mut v = Vec::new();
                while let Some(x) = vm.proximo_objeto(&o)? {
                    v.push(x);
                }
                v
            }
            mut it => std::iter::from_fn(|| it.proximo()).collect(),
        },
        Valor::Nativo(n) => n.itens().ok_or_else(|| nao_percorre(colecao))?,
        _ => return Err(nao_percorre(colecao)),
    };
    Ok(Itens::Lista(lista))
}

fn nao_percorre(v: &Valor) -> ErroExec {
    ErroExec::new_tipo(format!(
        "não dá para percorrer {} com `paralelo para cada`",
        v.nome_tipo()
    ))
}

/// `paralelo para cada x em colecao { corpo }`: `f` é o corpo como função de
/// `x`, que devolve nulo para seguir ou `[valor]` para parar com `sustar`.
pub fn nativa_paralelo(vm: &mut Vm, args: &[Valor]) -> Resultado<Valor> {
    let colecao = args.first().cloned().unwrap_or(Valor::Nulo);
    let f = args.get(1).cloned().unwrap_or(Valor::Nulo);
    let itens = itens(vm, &colecao)?;
    let total = match &itens {
        Itens::Faixa(a, b) => (*b as i128 - *a as i128).max(0) as usize,
        Itens::Lista(v) => v.len(),
    };
    if total == 0 {
        return Ok(Valor::Nulo);
    }
    if total < 2 || !vm.usar_nucleos() {
        return paralelo_aqui(vm, f, itens);
    }
    let config = vm.config_paralelo();
    let base = Arc::new(vm.empacotar(&[f])?);
    let nglobais = vm.globais.len();
    let parada = Arc::new(AtomicUsize::new(usize::MAX));
    let limites = pedacos(total, nucleos());
    let mut jobs = Vec::with_capacity(limites.len());
    let mut lista = match itens {
        Itens::Lista(v) => Some(v),
        Itens::Faixa(..) => None,
    };
    for (ini, fim) in limites {
        let fatia = match (&itens_faixa(&colecao), lista.as_mut()) {
            (Some(a), _) => Fatia::Faixa(a + ini as i64, a + fim as i64),
            (None, Some(v)) => {
                let parte: Vec<Valor> = v[ini..fim].to_vec();
                let p = vm.com_estado(|vm, est| {
                    Codificador::novo(vm, &mut est.caches, false).pacote(&[Valor::vetor(parte)])
                })?;
                Fatia::Lista(p)
            }
            _ => unreachable!(),
        };
        jobs.push(Job::novo(Trabalho::Pedaco {
            config: config.clone(),
            base: base.clone(),
            itens: fatia,
            inicio: ini,
            parada: parada.clone(),
            nglobais,
            semente: vm.proximo_aleatorio(),
        }));
    }
    drop(lista);
    enfileirar(&jobs);
    // espera na ordem, ajudando com o que ainda estiver na fila; a saída
    // sai como no laço comum, até o pedaço que parou
    let mut resultado = Ok(Valor::Nulo);
    let mut parou = false;
    for job in &jobs {
        if parou {
            job.cancelar();
            continue;
        }
        let Some(s) = job.esperar() else { continue };
        escrever_segmentos(vm, s.segmentos);
        match s.fim {
            Fim::Parou(r) => {
                parou = true;
                resultado = vm.com_estado(|vm, est| match r {
                    Ok(p) => decodificar(vm, &mut est.caches, &p, MODO_VOLTA)
                        .map(|mut v| v.pop().unwrap_or(Valor::Nulo)),
                    Err(e) => Err(receber_erro(vm, &mut est.caches, e)),
                });
            }
            Fim::Erro(e) => {
                parou = true;
                resultado = Err(vm.com_estado(|vm, est| receber_erro(vm, &mut est.caches, e)));
            }
            Fim::Valor(_) | Fim::Seguiu | Fim::Cancelado => {}
        }
    }
    resultado
}

/// Como dividir `total` voltas: os primeiros pedaços são pequenos e os
/// seguintes dobram até um máximo. Os núcleos pegam os pedaços na ordem,
/// então um `sustar` logo no começo não espera pedaços grandes terminarem, e
/// um laço que vai até o fim não paga o custo de muitos pedaços.
fn pedacos(total: usize, nucleos: usize) -> Vec<(usize, usize)> {
    let maximo = (total / (nucleos * 8)).max(1);
    let mut tamanho = maximo.min(64);
    let mut v = Vec::new();
    let mut ini = 0;
    while ini < total {
        for _ in 0..nucleos {
            if ini >= total {
                break;
            }
            let fim = (ini + tamanho).min(total);
            v.push((ini, fim));
            ini = fim;
        }
        tamanho = (tamanho * 2).min(maximo);
    }
    v
}

/// O começo do intervalo, quando a coleção é um intervalo de inteiros.
fn itens_faixa(colecao: &Valor) -> Option<i64> {
    match colecao {
        Valor::Intervalo(f) => Some(f.0),
        _ => None,
    }
}

/// `paralelo para cada` sem threads: o mesmo laço, sobre cópias.
fn paralelo_aqui(vm: &mut Vm, f: Valor, itens: Itens) -> Resultado<Valor> {
    let (lista, faixa) = match itens {
        Itens::Lista(v) => (Some(v), None),
        Itens::Faixa(a, b) => (None, Some((a, b))),
    };
    let raizes = match &lista {
        Some(v) => vec![f, Valor::vetor(v.clone())],
        None => vec![f],
    };
    drop(lista);
    let pacote = vm.empacotar(&raizes)?;
    let (copias, originais) = vm.desempacotar_aqui(&pacote)?;
    // as cópias dos itens e as globais de fora ficam com o Rust
    let _segura =
        crate::monte::Segura::novo(originais.iter().chain(copias.iter()).cloned().collect());
    let f = copias[0].clone();
    let r = (|| {
        match (faixa, copias.get(1)) {
            (Some((a, b)), _) => {
                let mut i = a;
                while i < b {
                    let v = vm.chamar_livre(&f, &[Valor::Inteiro(i)])?;
                    if !matches!(v, Valor::Nulo) {
                        return Ok(v);
                    }
                    i += 1;
                }
            }
            (None, Some(Valor::Vetor(v))) => {
                let n = v.borrow().len();
                for k in 0..n {
                    let x = v.borrow()[k].clone();
                    let r = vm.chamar_livre(&f, &[x])?;
                    if !matches!(r, Valor::Nulo) {
                        return Ok(r);
                    }
                }
            }
            _ => {}
        }
        Ok(Valor::Nulo)
    })();
    vm.globais = originais;
    r
}
