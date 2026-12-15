//! Depurador do Gandr pelo protocolo DAP (Debug Adapter Protocol), escrito do
//! zero sobre a biblioteca padrão.
//!
//! As mensagens chegam numa linha de execução que só lê (para o depurador
//! saber de um `pause` enquanto o programa roda) e são atendidas na linha
//! principal, onde a máquina virtual executa o programa com um
//! [`Observador`]. A cada instrução do programa o observador decide se para
//! (ponto de parada, passo, pausa); parado, ele fica respondendo aos pedidos
//! do editor (pilha, variáveis, avaliar) até um `continue`, `next`, `stepIn`
//! ou `stepOut`.

pub mod avaliar;

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Instant;

use gandr_diagnosticos::{Estilo, Fonte, Span};
use gandr_dialetos::{dialeto_da_extensao, traduzir};
use gandr_sintaxe::ast::Nivel;
use gandr_vm::{Ambiente, Caixa, Controle, ErroExec, Numeracao, Observador, Retrato, Visto, Vm};

use crate::json::Json;
use crate::lsp::transporte::{escrever_mensagem, ler_mensagem, Lida};
use crate::Projeto;
use avaliar::{avaliar, mostrar, verdade, Escopo, Val};

/// Referência das variáveis globais.
const REF_GLOBAIS: i64 = 1;
/// Referência das variáveis locais do quadro `k` (o mais interno é 0): `REF_LOCAIS + k`.
const REF_LOCAIS: i64 = 2;
/// Referência de um objeto do montão: `REF_MONTAO + id`.
const REF_MONTAO: i64 = 1_000_000;

// ----- saída ----------------------------------------------------------------------------

/// Quem escreve as mensagens para o editor (com o número de sequência).
struct Escritor {
    saida: Box<dyn Write + Send>,
    seq: i64,
    /// Saída do programa ainda sem quebra de linha.
    pendente: String,
}

type Saida = Rc<RefCell<Escritor>>;

/// Uma variável como aparece num retrato da memória: o nome e o valor.
type Variavel = (Rc<str>, Visto);

impl Escritor {
    fn enviar(&mut self, tipo: &str, resto: Json) {
        self.seq += 1;
        let mut j = Json::objeto().com("seq", self.seq).com("type", tipo);
        if let Json::Objeto(pares) = resto {
            for (k, v) in pares {
                j.inserir(&k, v);
            }
        }
        escrever_mensagem(&mut self.saida, &j);
    }

    fn evento(&mut self, nome: &str, corpo: Json) {
        self.enviar(
            "event",
            Json::objeto().com("event", nome).com("body", corpo),
        );
    }

    fn resposta(&mut self, pedido: &Json, r: Result<Json, String>) {
        let seq = pedido.obter("seq").and_then(Json::inteiro).unwrap_or(0);
        let comando = pedido.obter("command").and_then(Json::texto).unwrap_or("");
        let base = Json::objeto()
            .com("request_seq", seq)
            .com("command", comando);
        match r {
            Ok(corpo) => self.enviar("response", base.com("success", true).com("body", corpo)),
            Err(m) => self.enviar(
                "response",
                base.com("success", false).com("message", m.as_str()).com(
                    "body",
                    Json::objeto().com(
                        "error",
                        Json::objeto()
                            .com("id", 1)
                            .com("format", m.as_str())
                            .com("showUser", false),
                    ),
                ),
            ),
        }
    }

    fn saida(&mut self, categoria: &str, texto: &str) {
        self.evento(
            "output",
            Json::objeto()
                .com("category", categoria)
                .com("output", texto),
        );
    }

    /// Saída do programa: vai em pedaços de linhas inteiras.
    fn programa(&mut self, texto: &str) {
        self.pendente.push_str(texto);
        if let Some(i) = self.pendente.rfind('\n') {
            let pronto: String = self.pendente.drain(..=i).collect();
            self.saida("stdout", &pronto);
        }
    }

    fn descarregar(&mut self) {
        if !self.pendente.is_empty() {
            let resto = std::mem::take(&mut self.pendente);
            self.saida("stdout", &resto);
        }
    }
}

/// O ambiente do programa depurado: a saída vira eventos `output` e a entrada
/// vem do texto `entrada` da configuração.
struct AmbienteDap {
    esc: Saida,
    entrada: std::collections::VecDeque<String>,
}

impl Ambiente for AmbienteDap {
    fn escrever(&mut self, texto: &str) {
        self.esc.borrow_mut().programa(texto);
    }

    fn ler_linha(&mut self) -> Option<String> {
        let mut e = self.esc.borrow_mut();
        e.descarregar();
        let l = self.entrada.pop_front();
        if l.is_none() {
            e.saida(
                "console",
                "o programa pediu uma linha com leia(), mas a entrada acabou. No launch.json, \
                 escreva as linhas em \"entrada\" (por exemplo \"entrada\": \"5\\n7\") ou indique \
                 um arquivo em \"arquivoEntrada\".\n",
            );
        }
        l
    }

    fn descarregar(&mut self) {
        self.esc.borrow_mut().descarregar();
    }
}

// ----- arquivos e pontos de parada -------------------------------------------------------

/// Um arquivo do programa, com o que é preciso para achar linhas.
struct Arquivo {
    base: u32,
    caminho: PathBuf,
    nome: String,
    texto: String,
    /// Início (em bytes) de cada linha.
    inicios: Vec<u32>,
    /// Linhas (como o aluno vê, a partir de 1) onde começa alguma instrução.
    validas: BTreeSet<usize>,
    /// Arquivo de dialeto: linha do código traduzido (a partir de 0) para a
    /// linha original (a partir de 1).
    mapa: Option<Vec<u32>>,
}

impl Arquivo {
    /// Linha (a partir de 1, já no arquivo original) e coluna (a partir de 1, em UTF-16).
    fn local(&self, rel: u32) -> (usize, usize) {
        let l0 = self
            .inicios
            .partition_point(|s| *s <= rel)
            .saturating_sub(1);
        let ini = self.inicios.get(l0).copied().unwrap_or(0) as usize;
        let fim = (rel as usize).min(self.texto.len());
        let col = self
            .texto
            .get(ini..fim)
            .map(|s| s.chars().map(char::len_utf16).sum::<usize>())
            .unwrap_or(0)
            + 1;
        match &self.mapa {
            Some(m) => (m.get(l0).copied().unwrap_or(1).max(1) as usize, 1),
            None => (l0 + 1, col),
        }
    }
}

#[derive(Debug, Clone)]
struct Ponto {
    id: i64,
    /// Linha pedida e linha onde ele de fato fica.
    pedida: usize,
    linha: Option<usize>,
    condicao: Option<String>,
    contagem: Option<String>,
    registro: Option<String>,
    acertos: u64,
}

impl Ponto {
    fn json(&self, de_1: bool) -> Json {
        let mut j = Json::objeto()
            .com("id", self.id)
            .com("verified", self.linha.is_some())
            .com(
                "line",
                ajustar_linha(self.linha.unwrap_or(self.pedida), de_1),
            );
        if self.linha.is_none() {
            j = j.com(
                "message",
                "nenhuma instrução começa nesta linha ou depois dela neste arquivo",
            );
        }
        j
    }
}

fn ajustar_linha(l: usize, de_1: bool) -> i64 {
    if de_1 {
        l as i64
    } else {
        l as i64 - 1
    }
}

/// `n`, `>= n`, `> n`, `== n` ou `% n`: se a parada vale com `acertos` passagens.
fn contagem_vale(c: &str, acertos: u64) -> Result<bool, String> {
    let c = c.trim();
    let (op, n) = if let Some(r) = c.strip_prefix(">=") {
        (">=", r)
    } else if let Some(r) = c.strip_prefix("==") {
        ("==", r)
    } else if let Some(r) = c.strip_prefix('>') {
        (">", r)
    } else if let Some(r) = c.strip_prefix('=') {
        ("==", r)
    } else if let Some(r) = c.strip_prefix('%') {
        ("%", r)
    } else {
        (">=", c)
    };
    let n: u64 = n.trim().parse().map_err(|_| {
        format!("contagem de passagens inválida: `{c}` (use, por exemplo, 3, >= 3, == 3 ou % 2)")
    })?;
    Ok(match op {
        ">=" => acertos >= n,
        ">" => acertos > n,
        "==" => acertos == n,
        _ => n != 0 && acertos.is_multiple_of(n),
    })
}

fn canonico(p: &Path) -> PathBuf {
    std::fs::canonicalize(p).unwrap_or_else(|_| crate::normalizar(p))
}

// ----- parada ---------------------------------------------------------------------------

struct QuadroDap {
    nome: String,
    arquivo: Option<usize>,
    linha: usize,
    coluna: usize,
    locais: Vec<(Rc<str>, Visto)>,
}

/// O que o editor pode consultar enquanto o programa está parado.
struct Parada {
    /// Do mais interno ao mais externo.
    quadros: Vec<QuadroDap>,
    globais: Vec<(Rc<str>, Visto)>,
    montao: HashMap<u64, Caixa>,
    profundidade: usize,
    trecho: Span,
    erro: Option<ErroExec>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Modo {
    Continuar,
    Entrada,
    Pausar,
    Proximo { prof: usize, trecho: Span },
    Entrar { prof: usize, trecho: Span },
    Sair { prof: usize },
}

/// Estado da depuração, dividido entre a sessão e o observador.
struct Depuracao {
    rx: Receiver<Option<Json>>,
    esc: Saida,
    linhas_de_1: bool,
    colunas_de_1: bool,
    arquivos: Vec<Arquivo>,
    /// Pontos de parada por arquivo do programa.
    pontos: Vec<Vec<Ponto>>,
    /// Pontos pedidos antes de o programa ser carregado (por caminho).
    pendentes: HashMap<PathBuf, Vec<Ponto>>,
    proximo_id: i64,
    modo: Modo,
    /// Arquivo, linha e profundidade da instrução anterior.
    anterior: Option<(usize, usize, usize)>,
    numeracao: Numeracao,
    /// Último retrato da memória (para mostrar as variáveis num erro).
    retrato: Option<Retrato>,
    /// Retratos são tirados a cada `retrato_cada` instruções (programas grandes
    /// ficariam lentos com um retrato por instrução).
    retrato_cada: u64,
    passos: u64,
    passo_do_retrato: u64,
    tempo_retratos: std::time::Duration,
    fim_do_retrato: Instant,
    parada: Option<Parada>,
    encerrar: bool,
    /// O editor mandou `disconnect` (ou a entrada acabou): não há mais a quem responder.
    desconectado: bool,
    sem_depurar: bool,
}

/// Resultado de atender um pedido.
enum Acao {
    Nada,
    Seguir,
    Encerrar,
}

impl Depuracao {
    fn new(rx: Receiver<Option<Json>>, esc: Saida) -> Self {
        Depuracao {
            rx,
            esc,
            linhas_de_1: true,
            colunas_de_1: true,
            arquivos: Vec::new(),
            pontos: Vec::new(),
            pendentes: HashMap::new(),
            proximo_id: 0,
            modo: Modo::Continuar,
            anterior: None,
            numeracao: Numeracao::default(),
            retrato: None,
            retrato_cada: 1,
            passos: 0,
            passo_do_retrato: 0,
            tempo_retratos: std::time::Duration::ZERO,
            fim_do_retrato: Instant::now(),
            parada: None,
            encerrar: false,
            desconectado: false,
            sem_depurar: false,
        }
    }

    fn responder(&self, pedido: &Json, r: Result<Json, String>) {
        self.esc.borrow_mut().resposta(pedido, r);
    }

    fn arquivo_de(&self, pos: u32) -> Option<usize> {
        self.arquivos
            .iter()
            .enumerate()
            .filter(|(_, a)| a.base <= pos)
            .max_by_key(|(_, a)| a.base)
            .map(|(i, _)| i)
    }

    /// Arquivo, linha e coluna de uma posição do programa.
    fn local(&self, pos: u32) -> Option<(usize, usize, usize)> {
        let i = self.arquivo_de(pos)?;
        let a = &self.arquivos[i];
        let (l, c) = a.local(pos - a.base);
        Some((i, l, c))
    }

    // ----- pontos de parada -----

    fn novo_ponto(&mut self, b: &Json) -> Ponto {
        self.proximo_id += 1;
        let mut linha = b.obter("line").and_then(Json::inteiro).unwrap_or(1).max(0) as usize;
        if !self.linhas_de_1 {
            linha += 1;
        }
        let texto = |k: &str| {
            b.obter(k)
                .and_then(Json::texto)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
        };
        Ponto {
            id: self.proximo_id,
            pedida: linha,
            linha: Some(linha),
            condicao: texto("condition"),
            contagem: texto("hitCondition"),
            registro: texto("logMessage"),
            acertos: 0,
        }
    }

    /// Põe o ponto na primeira linha com instrução a partir da pedida.
    fn verificar(a: &Arquivo, p: &mut Ponto) {
        p.linha = a.validas.range(p.pedida..).next().copied();
    }

    fn definir_pontos(&mut self, args: &Json) -> Result<Json, String> {
        let Some(caminho) = args
            .obter("source")
            .and_then(|s| s.obter("path"))
            .and_then(Json::texto)
        else {
            return Err("o pedido não diz o caminho do arquivo".into());
        };
        let caminho = canonico(Path::new(caminho));
        let lista: Vec<Ponto> = args
            .obter("breakpoints")
            .and_then(Json::lista)
            .unwrap_or(&[])
            .iter()
            .map(|b| self.novo_ponto(b))
            .collect();
        let de_1 = self.linhas_de_1;
        let r = if self.arquivos.is_empty() {
            let v = lista.iter().map(|p| p.json(de_1)).collect::<Vec<_>>();
            self.pendentes.insert(caminho, lista);
            v
        } else if let Some(i) = self.arquivos.iter().position(|a| a.caminho == caminho) {
            let mut lista = lista;
            for p in &mut lista {
                Self::verificar(&self.arquivos[i], p);
            }
            let v = lista.iter().map(|p| p.json(de_1)).collect::<Vec<_>>();
            self.pontos[i] = lista;
            v
        } else {
            lista
                .iter()
                .map(|p| {
                    Json::objeto()
                        .com("id", p.id)
                        .com("verified", false)
                        .com("line", ajustar_linha(p.pedida, de_1))
                        .com(
                            "message",
                            "este arquivo não faz parte do programa que está rodando",
                        )
                })
                .collect()
        };
        Ok(Json::objeto().com("breakpoints", Json::Lista(r)))
    }

    /// Depois de carregar o programa: verifica os pontos pedidos antes.
    fn carregar(&mut self, arquivos: Vec<Arquivo>) {
        self.pontos = vec![Vec::new(); arquivos.len()];
        self.arquivos = arquivos;
        let pendentes = std::mem::take(&mut self.pendentes);
        for (caminho, mut lista) in pendentes {
            let i = self.arquivos.iter().position(|a| a.caminho == caminho);
            for p in &mut lista {
                match i {
                    Some(i) => Self::verificar(&self.arquivos[i], p),
                    None => p.linha = None,
                }
                if p.linha != Some(p.pedida) {
                    let mut j = p.json(self.linhas_de_1);
                    if i.is_none() {
                        j.inserir(
                            "message",
                            "este arquivo não faz parte do programa que está rodando",
                        );
                    }
                    self.esc.borrow_mut().evento(
                        "breakpoint",
                        Json::objeto().com("reason", "changed").com("breakpoint", j),
                    );
                }
            }
            if let Some(i) = i {
                self.pontos[i] = lista;
            }
        }
    }

    // ----- a cada instrução -----

    /// Tira um retrato da memória. Enquanto o total gasto com retratos é
    /// pequeno, tira um a cada instrução (as variáveis num erro ficam exatas);
    /// depois, espaça os retratos para gastar no máximo uma fração do tempo.
    fn tirar_retrato(&mut self, vm: &Vm) {
        let t = Instant::now();
        self.retrato = Some(vm.retrato(&mut self.numeracao));
        self.passo_do_retrato = self.passos;
        let custo = t.elapsed();
        self.tempo_retratos += custo;
        if self.tempo_retratos > std::time::Duration::from_millis(200) {
            let rodando = t.saturating_duration_since(self.fim_do_retrato);
            if custo * 4 > rodando {
                self.retrato_cada = (self.retrato_cada * 2).min(1 << 16);
            } else if custo * 20 < rodando && self.retrato_cada > 1 {
                self.retrato_cada /= 2;
            }
        }
        self.fim_do_retrato = Instant::now();
    }

    fn escopo_de(retrato: &Retrato) -> (&[Variavel], &[Variavel]) {
        let locais = retrato
            .quadros
            .last()
            .map(|q| q.variaveis.as_slice())
            .unwrap_or(&[]);
        (locais, retrato.globais.as_slice())
    }

    /// Se há um ponto de parada que vale nesta linha: `Some(descrição)` para parar.
    fn ponto_vale(&mut self, vm: &Vm, arq: usize, linha: usize) -> Option<Option<String>> {
        let tem = self
            .pontos
            .get(arq)
            .is_some_and(|l| l.iter().any(|p| p.linha == Some(linha)));
        if !tem {
            return None;
        }
        self.tirar_retrato(vm);
        let retrato = self.retrato.take().unwrap_or_default();
        let montao: HashMap<u64, Caixa> = retrato.montao.iter().cloned().collect();
        let (locais, globais) = Self::escopo_de(&retrato);
        let escopo = Escopo {
            locais,
            globais,
            montao: &montao,
        };
        let mut parar: Option<Option<String>> = None;
        let mut registros = Vec::new();
        for p in self.pontos[arq]
            .iter_mut()
            .filter(|p| p.linha == Some(linha))
        {
            if let Some(c) = &p.condicao {
                match avaliar(c, &escopo).and_then(|v| verdade(&v)) {
                    Ok(true) => {}
                    Ok(false) => continue,
                    Err(e) => {
                        parar = Some(Some(format!("erro na condição `{c}`: {e}")));
                        continue;
                    }
                }
            }
            p.acertos += 1;
            if let Some(c) = &p.contagem {
                match contagem_vale(c, p.acertos) {
                    Ok(true) => {}
                    Ok(false) => continue,
                    Err(e) => {
                        parar = Some(Some(e));
                        continue;
                    }
                }
            }
            match &p.registro {
                Some(m) => registros.push(interpolar(m, &escopo)),
                None => {
                    parar.get_or_insert(None);
                }
            }
        }
        if !registros.is_empty() {
            let mut e = self.esc.borrow_mut();
            e.descarregar();
            for r in registros {
                e.saida("console", &format!("{r}\n"));
            }
        }
        self.retrato = Some(retrato);
        parar
    }

    fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle {
        self.passos += 1;
        // pedidos que chegaram enquanto o programa rodava
        loop {
            match self.rx.try_recv() {
                Ok(Some(p)) => {
                    if let Acao::Encerrar = self.atender(&p, false) {
                        self.encerrar = true;
                    }
                }
                Ok(None) | Err(TryRecvError::Disconnected) => {
                    self.encerrar = true;
                    self.desconectado = true;
                    break;
                }
                Err(TryRecvError::Empty) => break,
            }
        }
        if self.encerrar {
            return Controle::Parar;
        }
        if self.sem_depurar {
            return Controle::Continuar;
        }
        let prof = vm.profundidade();
        let Some((arq, linha, _)) = self.local(trecho.inicio) else {
            return Controle::Continuar;
        };
        let nova_linha = self.anterior != Some((arq, linha, prof));
        self.anterior = Some((arq, linha, prof));
        let razao: Option<(&str, Option<String>)> = match self.modo {
            Modo::Entrada => Some(("entry", None)),
            Modo::Pausar => Some(("pause", None)),
            Modo::Proximo { prof: p, trecho: t } if prof < p || (prof == p && trecho != t) => {
                Some(("step", None))
            }
            Modo::Entrar { prof: p, trecho: t } if prof != p || trecho != t => Some(("step", None)),
            Modo::Sair { prof: p } if prof < p => Some(("step", None)),
            _ => None,
        };
        let razao = match razao {
            Some(r) => Some(r),
            None if nova_linha => self.ponto_vale(vm, arq, linha).map(|d| ("breakpoint", d)),
            None => None,
        };
        match razao {
            Some((r, d)) => self.parar(vm, Some(trecho), r, d),
            None => {
                if self.passos - self.passo_do_retrato >= self.retrato_cada {
                    self.tirar_retrato(vm);
                }
                Controle::Continuar
            }
        }
    }

    /// Para o programa: avisa o editor e atende pedidos até ele mandar seguir.
    fn parar(
        &mut self,
        vm: &Vm,
        trecho: Option<Span>,
        razao: &str,
        descricao: Option<String>,
    ) -> Controle {
        if trecho.is_none() || self.passo_do_retrato != self.passos || self.retrato.is_none() {
            self.tirar_retrato(vm);
        }
        let retrato = self.retrato.clone().unwrap_or_default();
        // sem trecho (na volta de uma função): onde o quadro de cima está agora
        let trecho = trecho
            .or_else(|| retrato.quadros.last().map(|q| q.trecho))
            .unwrap_or_default();
        if let Some((a, l, _)) = self.local(trecho.inicio) {
            self.anterior = Some((a, l, vm.profundidade()));
        }
        let n = retrato.quadros.len();
        let mut quadros = Vec::new();
        for (k, q) in retrato.quadros.iter().enumerate().rev() {
            let t = if k + 1 == n { trecho } else { q.trecho };
            quadros.push(self.quadro(&q.funcao, t, q.variaveis.clone(), k == 0));
        }
        self.parada = Some(Parada {
            quadros,
            globais: retrato.globais.clone(),
            montao: retrato.montao.iter().cloned().collect(),
            profundidade: vm.profundidade(),
            trecho,
            erro: None,
        });
        self.modo = Modo::Continuar;
        self.avisar_parada(razao, descricao, None);
        self.esperar()
    }

    fn quadro(
        &self,
        funcao: &str,
        t: Span,
        locais: Vec<(Rc<str>, Visto)>,
        externo: bool,
    ) -> QuadroDap {
        let (arquivo, linha, coluna) = match self.local(t.inicio) {
            Some((a, l, c)) => (Some(a), l, c),
            None => (None, 1, 1),
        };
        let nome = if externo || funcao == "principal" {
            match arquivo {
                Some(a) if self.arquivos.len() > 1 && self.arquivos[a].base != 0 => {
                    format!("programa principal de {}", self.arquivos[a].nome)
                }
                _ => "programa principal".to_string(),
            }
        } else {
            funcao.to_string()
        };
        QuadroDap {
            nome,
            arquivo,
            linha,
            coluna,
            locais,
        }
    }

    fn avisar_parada(&self, razao: &str, descricao: Option<String>, texto: Option<String>) {
        let mut e = self.esc.borrow_mut();
        e.descarregar();
        let mut corpo = Json::objeto()
            .com("reason", razao)
            .com("threadId", 1)
            .com("allThreadsStopped", true)
            .com("preserveFocusHint", false);
        if let Some(d) = descricao {
            corpo = corpo.com("description", d);
        }
        if let Some(t) = texto {
            corpo = corpo.com("text", t);
        }
        e.evento("stopped", corpo);
    }

    /// Atende pedidos até um comando de seguir (ou o fim da sessão).
    fn esperar(&mut self) -> Controle {
        loop {
            match self.rx.recv() {
                Ok(Some(p)) => match self.atender(&p, true) {
                    Acao::Nada => {}
                    Acao::Seguir => {
                        self.parada = None;
                        self.fim_do_retrato = Instant::now();
                        return Controle::Continuar;
                    }
                    Acao::Encerrar => {
                        self.parada = None;
                        self.encerrar = true;
                        return Controle::Parar;
                    }
                },
                Ok(None) | Err(_) => {
                    self.encerrar = true;
                    self.desconectado = true;
                    return Controle::Parar;
                }
            }
        }
    }

    /// Um erro de execução: mostra e para com o motivo "exception".
    fn erro(&mut self, e: ErroExec, mensagem: String) {
        {
            let mut esc = self.esc.borrow_mut();
            esc.descarregar();
            esc.saida("stderr", &mensagem);
            if !self.sem_depurar && self.passo_do_retrato != self.passos {
                esc.saida(
                    "console",
                    "(o programa é longo: as variáveis mostradas são de alguns passos antes do erro)\n",
                );
            }
        }
        if self.sem_depurar {
            return;
        }
        let retrato = self.retrato.clone().unwrap_or_default();
        let mut quadros = Vec::new();
        let n = e.pilha.len();
        for (k, (funcao, span)) in e.pilha.iter().enumerate() {
            let t = if k == 0 {
                e.span.unwrap_or(*span)
            } else {
                *span
            };
            // o retrato é da instrução que falhou: os quadros batem do mais interno para fora
            let locais = retrato
                .quadros
                .len()
                .checked_sub(k + 1)
                .and_then(|i| retrato.quadros.get(i))
                .filter(|q| *q.funcao == **funcao)
                .map(|q| q.variaveis.clone())
                .unwrap_or_default();
            quadros.push(self.quadro(funcao, t, locais, k + 1 == n));
        }
        let texto = e.mensagem.clone();
        self.parada = Some(Parada {
            quadros,
            globais: retrato.globais.clone(),
            montao: retrato.montao.iter().cloned().collect(),
            profundidade: 0,
            trecho: e.span.unwrap_or_default(),
            erro: Some(e),
        });
        self.avisar_parada("exception", Some("erro de execução".into()), Some(texto));
        self.esperar();
    }

    // ----- pedidos -----

    fn atender(&mut self, p: &Json, parado: bool) -> Acao {
        let comando = p.obter("command").and_then(Json::texto).unwrap_or("");
        let vazio = Json::objeto();
        let args = p.obter("arguments").unwrap_or(&vazio);
        let r: Result<Json, String> = match comando {
            "threads" => Ok(Json::objeto().com(
                "threads",
                Json::Lista(vec![Json::objeto().com("id", 1).com("name", "programa")]),
            )),
            "setBreakpoints" => self.definir_pontos(args),
            "setExceptionBreakpoints" => {
                Ok(Json::objeto().com("breakpoints", Json::Lista(Vec::new())))
            }
            "configurationDone" => Ok(Json::objeto()),
            "pause" => {
                if !parado {
                    self.modo = Modo::Pausar;
                }
                Ok(Json::objeto())
            }
            "disconnect" | "terminate" => {
                self.responder(p, Ok(Json::objeto()));
                if comando == "disconnect" {
                    self.desconectado = true;
                }
                return Acao::Encerrar;
            }
            "continue" | "next" | "stepIn" | "stepOut" if parado => {
                let (prof, trecho) = self
                    .parada
                    .as_ref()
                    .map(|q| (q.profundidade, q.trecho))
                    .unwrap_or((0, Span::default()));
                self.modo = match comando {
                    "next" => Modo::Proximo { prof, trecho },
                    "stepIn" => Modo::Entrar { prof, trecho },
                    "stepOut" => Modo::Sair { prof },
                    _ => Modo::Continuar,
                };
                let corpo = if comando == "continue" {
                    Json::objeto().com("allThreadsContinued", true)
                } else {
                    Json::objeto()
                };
                self.responder(p, Ok(corpo));
                return Acao::Seguir;
            }
            "stackTrace" | "scopes" | "variables" | "evaluate" | "exceptionInfo"
                if self.parada.is_some() =>
            {
                self.consultar(comando, args)
            }
            "continue" | "next" | "stepIn" | "stepOut" | "stackTrace" | "scopes" | "variables"
            | "evaluate" | "exceptionInfo" => Err(if parado {
                "não há informação deste ponto".into()
            } else {
                "o programa está rodando; pause ou ponha um ponto de parada para ver isso".into()
            }),
            "" => Err("pedido sem comando".into()),
            outro => Err(format!(
                "o depurador do Gandr não conhece o comando `{outro}`"
            )),
        };
        self.responder(p, r);
        Acao::Nada
    }

    fn consultar(&self, comando: &str, args: &Json) -> Result<Json, String> {
        let q = self.parada.as_ref().ok_or("o programa não está parado")?;
        match comando {
            "stackTrace" => {
                let ini = args
                    .obter("startFrame")
                    .and_then(Json::inteiro)
                    .unwrap_or(0)
                    .max(0) as usize;
                let niveis = args
                    .obter("levels")
                    .and_then(Json::inteiro)
                    .unwrap_or(0)
                    .max(0) as usize;
                let fim = if niveis == 0 {
                    q.quadros.len()
                } else {
                    (ini + niveis).min(q.quadros.len())
                };
                let quadros: Vec<Json> = q
                    .quadros
                    .iter()
                    .enumerate()
                    .skip(ini)
                    .take(fim.saturating_sub(ini))
                    .map(|(k, f)| {
                        let mut j = Json::objeto()
                            .com("id", k as i64 + 1)
                            .com("name", f.nome.as_str())
                            .com("line", ajustar_linha(f.linha, self.linhas_de_1))
                            .com("column", ajustar_linha(f.coluna, self.colunas_de_1));
                        if let Some(a) = f.arquivo {
                            let a = &self.arquivos[a];
                            j = j.com(
                                "source",
                                Json::objeto()
                                    .com("name", a.nome.as_str())
                                    .com("path", a.caminho.to_string_lossy().to_string()),
                            );
                        }
                        j
                    })
                    .collect();
                Ok(Json::objeto()
                    .com("stackFrames", Json::Lista(quadros))
                    .com("totalFrames", q.quadros.len()))
            }
            "scopes" => {
                let k = self.quadro_pedido(args, "frameId")?;
                Ok(Json::objeto().com(
                    "scopes",
                    Json::Lista(vec![
                        Json::objeto()
                            .com("name", "Locais")
                            .com("presentationHint", "locals")
                            .com("variablesReference", REF_LOCAIS + k as i64)
                            .com("namedVariables", q.quadros[k].locais.len())
                            .com("expensive", false),
                        Json::objeto()
                            .com("name", "Globais")
                            .com("variablesReference", REF_GLOBAIS)
                            .com("namedVariables", q.globais.len())
                            .com("expensive", false),
                    ]),
                ))
            }
            "variables" => {
                let r = args
                    .obter("variablesReference")
                    .and_then(Json::inteiro)
                    .unwrap_or(0);
                let vars = self.variaveis(q, r)?;
                Ok(Json::objeto().com("variables", Json::Lista(vars)))
            }
            "evaluate" => {
                let expr = args.obter("expression").and_then(Json::texto).unwrap_or("");
                let k = self.quadro_pedido(args, "frameId").unwrap_or(0);
                let locais = q.quadros.get(k).map(|f| f.locais.as_slice()).unwrap_or(&[]);
                let escopo = Escopo {
                    locais,
                    globais: &q.globais,
                    montao: &q.montao,
                };
                let v = avaliar(expr, &escopo)?;
                let (tipo, referencia) = match &v {
                    Val::Ref(id) => (
                        q.montao.get(id).map(tipo_da_caixa).unwrap_or_default(),
                        referencia_de(*id, &q.montao),
                    ),
                    outro => (tipo_do_valor(outro).to_string(), 0),
                };
                let texto = match &v {
                    Val::Texto(s) => format!("{s:?}"),
                    Val::Caractere(c) => format!("'{c}'"),
                    outro => mostrar(outro, &q.montao),
                };
                Ok(Json::objeto()
                    .com("result", texto)
                    .com("type", tipo)
                    .com("variablesReference", referencia))
            }
            "exceptionInfo" => {
                let Some(e) = &q.erro else {
                    return Err("o programa não parou por um erro".into());
                };
                let mut detalhe = e.mensagem.clone();
                if let Some(x) = &e.explicacao {
                    detalhe.push('\n');
                    detalhe.push_str(x);
                }
                if let Some(s) = &e.sugestao {
                    detalhe.push_str("\nsugestão: ");
                    detalhe.push_str(s);
                }
                Ok(Json::objeto()
                    .com("exceptionId", e.codigo)
                    .com("description", e.mensagem.as_str())
                    .com("breakMode", "always")
                    .com(
                        "details",
                        Json::objeto()
                            .com("message", detalhe)
                            .com("typeName", e.codigo),
                    ))
            }
            _ => Err("pedido desconhecido".into()),
        }
    }

    fn quadro_pedido(&self, args: &Json, chave: &str) -> Result<usize, String> {
        let q = self.parada.as_ref().ok_or("o programa não está parado")?;
        let id = args.obter(chave).and_then(Json::inteiro).unwrap_or(1);
        let k = (id - 1).max(0) as usize;
        if k < q.quadros.len() {
            Ok(k)
        } else {
            Err(format!("não há o quadro {id}"))
        }
    }

    fn variaveis(&self, q: &Parada, r: i64) -> Result<Vec<Json>, String> {
        let var = |nome: &str, v: &Visto| variavel(nome, v, &q.montao);
        if r == REF_GLOBAIS {
            return Ok(q.globais.iter().map(|(n, v)| var(n, v)).collect());
        }
        if (REF_LOCAIS..REF_MONTAO).contains(&r) {
            let k = (r - REF_LOCAIS) as usize;
            let f = q.quadros.get(k).ok_or("quadro desconhecido")?;
            return Ok(f.locais.iter().map(|(n, v)| var(n, v)).collect());
        }
        let id = (r - REF_MONTAO) as u64;
        let caixa = q
            .montao
            .get(&id)
            .ok_or("esse valor não está mais na memória")?;
        Ok(match caixa {
            Caixa::Vetor(x) | Caixa::Tupla(x) | Caixa::Conjunto(x) => x
                .iter()
                .enumerate()
                .map(|(i, v)| var(&format!("[{i}]"), v))
                .collect(),
            Caixa::Dicionario(pares) => pares
                .iter()
                .map(|(k, v)| var(&resumo(k, &q.montao, 0), v))
                .collect(),
            Caixa::Objeto { campos, .. } => campos.iter().map(|(n, v)| var(n, v)).collect(),
            Caixa::Funcao(_) => Vec::new(),
        })
    }
}

/// Troca cada `{expressão}` da mensagem de registro pelo valor dela.
fn interpolar(m: &str, e: &Escopo) -> String {
    let mut s = String::new();
    let mut resto = m;
    while let Some(a) = resto.find('{') {
        s.push_str(&resto[..a]);
        let depois = &resto[a + 1..];
        match depois.find('}') {
            Some(f) => {
                let expr = &depois[..f];
                match avaliar(expr, e) {
                    Ok(v) => s.push_str(&mostrar(&v, e.montao)),
                    Err(erro) => s.push_str(&format!("<{erro}>")),
                }
                resto = &depois[f + 1..];
            }
            None => {
                s.push_str(&resto[a..]);
                resto = "";
            }
        }
    }
    s.push_str(resto);
    s
}

fn tipo_do_valor(v: &Val) -> &'static str {
    match v {
        Val::Inteiro(_) => "inteiro",
        Val::Real(_) => "real",
        Val::Texto(_) => "texto",
        Val::Caractere(_) => "caractere",
        Val::Logico(_) => "lógico",
        Val::Nulo => "nulo",
        Val::Ref(_) | Val::Outro(..) => "",
    }
}

fn tipo_da_caixa(c: &Caixa) -> String {
    match c {
        Caixa::Objeto { classe, .. } => classe.to_string(),
        outro => outro.tipo().to_string(),
    }
}

fn referencia_de(id: u64, montao: &HashMap<u64, Caixa>) -> i64 {
    match montao.get(&id) {
        Some(Caixa::Funcao(_)) | None => 0,
        Some(_) => REF_MONTAO + id as i64,
    }
}

fn resumo(v: &Visto, montao: &HashMap<u64, Caixa>, nivel: usize) -> String {
    match v {
        Visto::Simples { texto, .. } => texto.clone(),
        Visto::Ref(id) => resumo_de_caixa(*id, montao, nivel),
    }
}

/// Texto curto de um objeto do montão (`[1, 2, 3]`, `Ponto { x: 1, y: 2 }`).
pub(crate) fn resumo_de_caixa(id: u64, montao: &HashMap<u64, Caixa>, nivel: usize) -> String {
    const MAXIMO: usize = 8;
    let Some(c) = montao.get(&id) else {
        return format!("#{id}");
    };
    let lista = |itens: &[Visto], abre: &str, fecha: &str| {
        if nivel == 0 {
            return format!("{abre}…{fecha} ({})", itens.len());
        }
        let mut partes: Vec<String> = itens
            .iter()
            .take(MAXIMO)
            .map(|v| resumo(v, montao, nivel - 1))
            .collect();
        if itens.len() > MAXIMO {
            partes.push(format!("… mais {}", itens.len() - MAXIMO));
        }
        format!("{abre}{}{fecha}", partes.join(", "))
    };
    match c {
        Caixa::Vetor(x) => lista(x, "[", "]"),
        Caixa::Tupla(x) => lista(x, "(", ")"),
        Caixa::Conjunto(x) => lista(x, "{", "}"),
        Caixa::Dicionario(pares) => {
            if nivel == 0 {
                return format!("{{…}} ({})", pares.len());
            }
            let mut partes: Vec<String> = pares
                .iter()
                .take(MAXIMO)
                .map(|(k, v)| format!("{}: {}", resumo(k, montao, 0), resumo(v, montao, nivel - 1)))
                .collect();
            if pares.len() > MAXIMO {
                partes.push(format!("… mais {}", pares.len() - MAXIMO));
            }
            format!("{{{}}}", partes.join(", "))
        }
        Caixa::Objeto { classe, campos } => {
            if nivel == 0 || campos.is_empty() {
                return classe.to_string();
            }
            let partes: Vec<String> = campos
                .iter()
                .take(MAXIMO)
                .map(|(n, v)| format!("{n}: {}", resumo(v, montao, nivel - 1)))
                .collect();
            format!("{classe} {{ {} }}", partes.join(", "))
        }
        Caixa::Funcao(nome) => format!("função {nome}"),
    }
}

fn variavel(nome: &str, v: &Visto, montao: &HashMap<u64, Caixa>) -> Json {
    match v {
        Visto::Simples { texto, tipo } => Json::objeto()
            .com("name", nome)
            .com("value", texto.as_str())
            .com("type", *tipo)
            .com("variablesReference", 0),
        Visto::Ref(id) => {
            let mut j = Json::objeto()
                .com("name", nome)
                .com("value", resumo_de_caixa(*id, montao, 1))
                .com(
                    "type",
                    montao.get(id).map(tipo_da_caixa).unwrap_or_default(),
                )
                .com("variablesReference", referencia_de(*id, montao));
            match montao.get(id) {
                Some(Caixa::Vetor(x) | Caixa::Tupla(x) | Caixa::Conjunto(x)) => {
                    j = j.com("indexedVariables", x.len());
                }
                Some(Caixa::Dicionario(p)) => j = j.com("namedVariables", p.len()),
                Some(Caixa::Objeto { campos, .. }) => j = j.com("namedVariables", campos.len()),
                _ => {}
            }
            j
        }
    }
}

// ----- observador ------------------------------------------------------------------------

struct Observa(Rc<RefCell<Depuracao>>);

impl Observador for Observa {
    fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle {
        self.0.borrow_mut().passo(vm, trecho)
    }

    fn pausa(&mut self, vm: &Vm, trecho: Span) -> Controle {
        let mut d = self.0.borrow_mut();
        if d.sem_depurar || d.encerrar {
            return if d.encerrar {
                Controle::Parar
            } else {
                Controle::Continuar
            };
        }
        d.parar(
            vm,
            Some(trecho),
            "pause",
            Some("o programa chamou pausar()".into()),
        )
    }

    fn retorno(&mut self, vm: &Vm, _valor: &gandr_vm::Valor) {
        let mut d = self.0.borrow_mut();
        if d.sem_depurar || d.encerrar {
            return;
        }
        // um passo que sai da função para logo na volta, no meio da
        // instrução de quem chamou (`retorna n * fatorial(n - 1)`)
        let prof = vm.profundidade();
        let volta = match d.modo {
            Modo::Proximo { prof: p, .. }
            | Modo::Entrar { prof: p, .. }
            | Modo::Sair { prof: p } => prof < p && prof > 0,
            _ => false,
        };
        if volta && d.parar(vm, None, "step", None) == Controle::Parar {
            // o retorno não pode interromper a máquina; o próximo passo para
            d.encerrar = true;
        }
    }
}

// ----- sessão ----------------------------------------------------------------------------

/// O que o `launch` pediu.
struct Lancamento {
    projeto: Projeto,
    entrada: String,
    argumentos: Vec<String>,
    parar_na_entrada: bool,
}

/// Serve o protocolo DAP: lê pedidos de `entrada` e escreve respostas e eventos em `saida`.
/// Devolve o código de saída do processo.
pub fn servir(entrada: Box<dyn Read + Send>, saida: Box<dyn Write + Send>) -> i32 {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut leitor = BufReader::new(entrada);
        loop {
            match ler_mensagem(&mut leitor) {
                Lida::Mensagem(j) => {
                    if tx.send(Some(j)).is_err() {
                        return;
                    }
                }
                Lida::Invalida(_) => continue,
                Lida::Fim => {
                    let _ = tx.send(None);
                    return;
                }
            }
        }
    });
    let esc: Saida = Rc::new(RefCell::new(Escritor {
        saida,
        seq: 0,
        pendente: String::new(),
    }));
    let d = Rc::new(RefCell::new(Depuracao::new(rx, esc.clone())));
    sessao(&d, &esc)
}

fn sessao(d: &Rc<RefCell<Depuracao>>, esc: &Saida) -> i32 {
    let mut lancamento: Option<Lancamento> = None;
    let mut configurado = false;
    // antes de rodar: configuração
    loop {
        if let (Some(_), true) = (&lancamento, configurado) {
            break;
        }
        let pedido = match d.borrow().rx.recv() {
            Ok(Some(p)) => p,
            _ => return 0,
        };
        let comando = pedido.obter("command").and_then(Json::texto).unwrap_or("");
        let vazio = Json::objeto();
        let args = pedido.obter("arguments").unwrap_or(&vazio).clone();
        match comando {
            "initialize" => {
                {
                    let mut dd = d.borrow_mut();
                    dd.linhas_de_1 = args.obter("linesStartAt1").and_then(Json::logico).unwrap_or(true);
                    dd.colunas_de_1 = args
                        .obter("columnsStartAt1")
                        .and_then(Json::logico)
                        .unwrap_or(true);
                }
                let mut e = esc.borrow_mut();
                e.resposta(&pedido, Ok(capacidades()));
                e.evento("initialized", Json::objeto());
            }
            "launch" => match lancar(&args, esc) {
                Ok((l, arquivos, sem_depurar)) => {
                    let mut dd = d.borrow_mut();
                    dd.sem_depurar = sem_depurar;
                    dd.carregar(arquivos);
                    esc.borrow_mut().resposta(&pedido, Ok(Json::objeto()));
                    lancamento = Some(l);
                }
                Err(m) => {
                    let mut e = esc.borrow_mut();
                    e.resposta(&pedido, Err(m));
                    e.evento("terminated", Json::objeto());
                }
            },
            "attach" => esc.borrow_mut().resposta(
                &pedido,
                Err("o depurador do Gandr não se conecta a um programa já rodando; use \"request\": \"launch\"".into()),
            ),
            "configurationDone" => {
                configurado = true;
                esc.borrow_mut().resposta(&pedido, Ok(Json::objeto()));
            }
            "disconnect" | "terminate" => {
                esc.borrow_mut().resposta(&pedido, Ok(Json::objeto()));
                return 0;
            }
            "setBreakpoints" | "setExceptionBreakpoints" | "threads" | "pause" => {
                d.borrow_mut().atender(&pedido, false);
            }
            "" => esc.borrow_mut().resposta(&pedido, Err("pedido sem comando".into())),
            outro => esc.borrow_mut().resposta(
                &pedido,
                Err(format!("o programa ainda não começou (`{outro}`)")),
            ),
        }
    }
    let l = lancamento.unwrap();
    let codigo = rodar(d, esc, &l);
    {
        let mut e = esc.borrow_mut();
        e.descarregar();
        e.evento("exited", Json::objeto().com("exitCode", codigo));
        e.evento("terminated", Json::objeto());
    }
    if d.borrow().desconectado {
        return 0;
    }
    // depois do fim: espera o editor desconectar
    loop {
        let pedido = match d.borrow().rx.recv() {
            Ok(Some(p)) => p,
            _ => return 0,
        };
        if let Acao::Encerrar = d.borrow_mut().atender(&pedido, false) {
            return 0;
        }
    }
}

fn rodar(d: &Rc<RefCell<Depuracao>>, esc: &Saida, l: &Lancamento) -> i32 {
    let ambiente = AmbienteDap {
        esc: esc.clone(),
        entrada: l.entrada.lines().map(String::from).collect(),
    };
    let mut vm = crate::nova_vm(Box::new(ambiente));
    vm.nomes_globais = l.projeto.nomes_globais.clone();
    vm.argumentos = l.argumentos.clone();
    if l.parar_na_entrada {
        d.borrow_mut().modo = Modo::Entrada;
    }
    vm.observador = Some(Box::new(Observa(d.clone())));
    let r = crate::executar_projeto(&mut vm, &l.projeto);
    vm.ambiente.descarregar();
    vm.observador = None;
    drop(vm);
    match r {
        Ok(()) => 0,
        Err(e) if e.codigo == "E0000" => 0,
        Err(_) if d.borrow().encerrar => 0,
        Err(e) => {
            let mut m = renderizar(&e, &l.projeto, &d.borrow().arquivos);
            if !m.ends_with('\n') {
                m.push('\n');
            }
            d.borrow_mut().erro(e, m);
            1
        }
    }
}

/// Mensagem de erro de execução como no terminal.
fn renderizar(e: &ErroExec, p: &Projeto, arquivos: &[Arquivo]) -> String {
    let diag = e.para_diagnostico();
    if arquivos.first().is_some_and(|a| a.mapa.is_some()) {
        // dialeto: a linha do erro no arquivo original
        let a = &arquivos[0];
        let (linha, _) = a.local(e.span.unwrap_or_default().inicio);
        let mut s = format!(
            "erro[{}]: {}\n  --> {}:{linha}\n",
            e.codigo, e.mensagem, a.nome
        );
        if let Some(x) = &e.explicacao {
            s.push_str(&format!("  = {x}\n"));
        }
        if let Some(x) = &e.sugestao {
            s.push_str(&format!("  = sugestão: {x}\n"));
        }
        return s;
    }
    crate::renderizar_no_projeto(&diag, &p.modulos, Estilo::Simples)
}

fn capacidades() -> Json {
    Json::objeto()
        .com("supportsConfigurationDoneRequest", true)
        .com("supportsConditionalBreakpoints", true)
        .com("supportsHitConditionalBreakpoints", true)
        .com("supportsLogPoints", true)
        .com("supportsEvaluateForHovers", true)
        .com("supportsExceptionInfoRequest", true)
        .com("supportsTerminateRequest", true)
        .com("supportTerminateDebuggee", true)
        .com("supportsDelayedStackTraceLoading", true)
        .com("exceptionBreakpointFilters", Json::Lista(Vec::new()))
}

/// Lê os argumentos do `launch` e compila o programa.
fn lancar(args: &Json, esc: &Saida) -> Result<(Lancamento, Vec<Arquivo>, bool), String> {
    let texto_arg = |k: &str| {
        args.obter(k)
            .and_then(Json::texto)
            .filter(|s| !s.is_empty())
    };
    let cwd = texto_arg("cwd").map(PathBuf::from);
    if let Some(c) = &cwd {
        if std::env::set_current_dir(c).is_err() {
            return Err(format!("a pasta \"cwd\" não existe: {}", c.display()));
        }
    }
    let Some(programa) = texto_arg("program") else {
        return Err("falta \"program\" na configuração (o arquivo .gandr a depurar)".into());
    };
    let caminho = canonico(Path::new(programa));
    let Some(texto) = crate::ler_do_disco(&caminho) else {
        return Err(format!("não consegui ler o arquivo {programa}"));
    };
    let nome = caminho
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| programa.to_string());
    let mut entrada = texto_arg("entrada").unwrap_or("").to_string();
    if let Some(arq) = texto_arg("arquivoEntrada") {
        match crate::ler_do_disco(Path::new(arq)) {
            Some(t) => {
                if !entrada.is_empty() && !entrada.ends_with('\n') {
                    entrada.push('\n');
                }
                entrada.push_str(&t);
            }
            None => return Err(format!("não consegui ler o arquivo de entrada {arq}")),
        }
    }
    let nivel = match texto_arg("nivel").or_else(|| texto_arg("nível")) {
        Some(n) => Some(Nivel::de_nome(n).ok_or_else(|| {
            format!("nível desconhecido: \"{n}\" (use algoritmos1, algoritmos2, poo, estruturas ou completo)")
        })?),
        None => None,
    };
    let argumentos: Vec<String> = args
        .obter("args")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .filter_map(|a| a.texto().map(String::from))
        .collect();
    let parar_na_entrada = args
        .obter("stopOnEntry")
        .and_then(Json::logico)
        .unwrap_or(false);
    let sem_depurar = args
        .obter("noDebug")
        .and_then(Json::logico)
        .unwrap_or(false);

    // dialetos: traduz e guarda o mapa de linhas
    let (codigo, mapa) = match dialeto_da_extensao(&nome) {
        Some(dialeto) => {
            let t = traduzir(dialeto, &nome, &texto);
            if t.tem_erros() || t.codigo.is_empty() {
                let fonte = Fonte::new(&nome, texto.as_str());
                let mut e = esc.borrow_mut();
                for d in &t.diagnosticos {
                    e.saida(
                        "stderr",
                        &format!(
                            "{}\n",
                            gandr_diagnosticos::renderizar_terminal(d, &fonte, Estilo::Simples)
                        ),
                    );
                }
                return Err("o programa tem erros; veja o console de depuração".into());
            }
            (t.codigo.clone(), Some(t.mapa_linhas.clone()))
        }
        None => (texto, None),
    };

    let ler = |p: &Path| crate::ler_do_disco(p);
    let an = crate::lsp::projeto::analisar(&caminho, &nome, &codigo, &ler, nivel);
    let projeto = match crate::lsp::projeto::compilar(an) {
        Ok(p) => p,
        Err((modulos, diags)) => {
            let mut e = esc.borrow_mut();
            for d in diags.iter().filter(|d| d.eh_erro()) {
                let texto = if mapa.is_some() {
                    format!(
                        "erro[{}]: {} (no código traduzido; use `gandr traduzir` para ver)\n",
                        d.codigo, d.mensagem
                    )
                } else {
                    format!(
                        "{}\n",
                        crate::renderizar_no_projeto(d, &modulos, Estilo::Simples)
                    )
                };
                e.saida("stderr", &texto);
            }
            return Err(
                "o programa tem erros e não pode ser depurado; veja o console de depuração".into(),
            );
        }
    };
    let arquivos = arquivos_do_projeto(&projeto, mapa);
    Ok((
        Lancamento {
            projeto,
            entrada,
            argumentos,
            parar_na_entrada,
        },
        arquivos,
        sem_depurar,
    ))
}

/// Os arquivos do projeto com as linhas onde começam instruções.
fn arquivos_do_projeto(p: &Projeto, mapa: Option<Vec<u32>>) -> Vec<Arquivo> {
    let mut mapa = mapa;
    let mut v: Vec<Arquivo> = p
        .modulos
        .iter()
        .map(|m| {
            let texto = m.fonte.texto.to_string();
            let mut inicios = vec![0u32];
            for (i, b) in texto.bytes().enumerate() {
                if b == b'\n' {
                    inicios.push(i as u32 + 1);
                }
            }
            let nome = Path::new(&*m.fonte.nome)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| m.fonte.nome.to_string());
            Arquivo {
                base: m.base,
                caminho: canonico(Path::new(&m.chave)),
                nome,
                texto,
                inicios,
                validas: BTreeSet::new(),
                mapa: if m.base == 0 { mapa.take() } else { None },
            }
        })
        .collect();
    fn marcas(p: &gandr_bytecode::Proto, saida: &mut Vec<u32>) {
        saida.extend(p.marcas.iter().flatten().map(|s| s.inicio));
        for f in &p.protos {
            marcas(f, saida);
        }
    }
    let mut posicoes = Vec::new();
    for proto in &p.protos {
        marcas(proto, &mut posicoes);
    }
    for pos in posicoes {
        if let Some(i) = v
            .iter()
            .enumerate()
            .filter(|(_, a)| a.base <= pos)
            .max_by_key(|(_, a)| a.base)
            .map(|(i, _)| i)
        {
            let (l, _) = v[i].local(pos - v[i].base);
            v[i].validas.insert(l);
        }
    }
    v
}
