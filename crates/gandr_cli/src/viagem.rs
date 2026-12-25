//! Viagem no tempo: grava a execução inteira sem guardar a memória a cada
//! passo. Cada passo guarda só o trecho e quanto da saída já existia; a
//! memória completa (um retrato) fica guardada de N em N passos, com N
//! dobrando quando os retratos guardados passam do máximo. Para ver um passo
//! sem retrato, o programa é reexecutado do início, de forma determinística
//! (mesma entrada, mesma semente dos números aleatórios, mesmos argumentos),
//! até aquele passo, e os retratos de uma janela em volta dele ficam
//! guardados para andar para trás e para a frente sem reexecutar de novo.
//!
//! Serve ao passo a passo do terminal, ao `gandr rastrear` em texto e ao
//! voltar no tempo do depurador.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ops::Deref;
use std::rc::Rc;

use gandr_diagnosticos::Span;
use gandr_vm::{
    Alteracao, Captura, Contadores, Controle, ErroExec, Numeracao, Observador, Retrato, Vm,
};

use crate::leitura::{self, Leitura};
use crate::mesa::Biblioteca;
use crate::rastreio::{
    explicar_entre, fato_da_saida, fatos_entre, frase_da_linha, localizar, ColetaGravada, Instante,
};
use crate::usos::Acompanha;
use crate::{nova_vm, Projeto};
use gandr_vm::diario::{Diario, Registrado};
use gandr_vm::partes::{Aberta, Partes};

/// Quantas letras um valor pode ter dentro da frase do passo. O maior que isso
/// aparece só no desenho.
pub const VALOR_NA_FRASE: usize = 60;

/// Um passo da execução, sem a memória.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Marco {
    /// O trecho que ia executar.
    pub trecho: Span,
    /// Quantos bytes da saída já tinham sido escritos.
    pub saida: usize,
}

/// O que é preciso para repetir a execução exatamente igual.
#[derive(Debug, Clone, Default)]
pub struct Reexecucao {
    pub entrada: String,
    pub semente: u64,
    pub argumentos: Vec<String>,
    pub limite_instrucoes: Option<u64>,
    /// Variáveis mudadas pelo depurador: depois do passo `k` (contado de 0),
    /// a mudança é aplicada de novo.
    pub alteracoes: Vec<(usize, Alteracao)>,
    /// Respostas do disco e dos programas externos da primeira execução,
    /// repetidas nas seguintes (que assim não gravam os arquivos de novo).
    pub diario: Rc<RefCell<Diario>>,
}

impl Reexecucao {
    /// Uma máquina pronta para repetir a execução, com o observador dado.
    pub(crate) fn maquina(&self, p: &Projeto, saida: Rc<RefCell<String>>) -> Vm {
        let mut captura = Captura::com_entrada(&self.entrada);
        captura.saida = saida;
        let mut vm = nova_vm(Box::new(Registrado::novo(captura, self.diario.clone())));
        vm.aleatorio = self.semente | 1;
        vm.argumentos = self.argumentos.clone();
        vm.limite_passos = self.limite_instrucoes;
        vm.nomes_globais = p.nomes_globais.clone();
        crate::usos::ligar_vistas(&mut vm, p);
        vm
    }
}

/// Reexecuta o programa do início e devolve o trecho e o retrato de cada
/// passo de `de` até `ate` (inclusive). A execução para logo depois de `ate`.
pub fn retratos_entre(p: &Projeto, r: &Reexecucao, de: usize, ate: usize) -> Vec<(Span, Retrato)> {
    retratos_numerados(p, r, de, ate, Numeracao::default(), Vec::new()).0
}

/// As caixas iguais às do retrato anterior passam a ser as mesmas: uma janela
/// inteira de um vetor de dezenas de milhares de posições ocupa pouco mais
/// que um retrato só.
fn compartilhar(r: &mut Retrato, antes: &Retrato) {
    for (id, c) in &mut r.montao {
        if let Ok(i) = antes.montao.binary_search_by_key(id, |(x, _)| *x) {
            let velha = &antes.montao[i].1;
            if **velha == **c {
                *c = velha.clone();
            }
        }
    }
}

/// Passos antes da janela em que os índices dos laços já são lidos.
const ANTES_DA_JANELA: usize = 8;

/// Como [`retratos_entre`], continuando a numeração dos objetos de
/// `numeracao`; devolve também a numeração ao fim, para a próxima, e a
/// memória depois da última linha, quando o programa chegou ao fim. `iguais`
/// são retratos de passos na execução anterior, em ordem: de cada um em
/// diante, os valores que já existiam continuam com o número que tinham.
fn retratos_numerados(
    p: &Projeto,
    r: &Reexecucao,
    de: usize,
    ate: usize,
    numeracao: Numeracao,
    iguais: Vec<(usize, Retrato)>,
) -> (Vec<(Span, Retrato)>, Numeracao, Option<Retrato>) {
    struct Janela {
        k: usize,
        de: usize,
        ate: usize,
        numeracao: Rc<RefCell<Numeracao>>,
        iguais: std::iter::Peekable<std::vec::IntoIter<(usize, Retrato)>>,
        retratos: Rc<RefCell<Vec<(Span, Retrato)>>>,
        alteracoes: Vec<(usize, Alteracao)>,
        usos: Acompanha,
    }
    impl Observador for Janela {
        fn alteracoes(&mut self) -> Vec<Alteracao> {
            alteracoes_do_passo(&self.alteracoes, self.k)
        }
        fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle {
            let k = self.k;
            self.k += 1;
            if k > self.ate {
                return Controle::Parar;
            }
            if let Some((_, antes)) = self.iguais.next_if(|(i, _)| *i == k) {
                vm.renumerar(&antes, &mut self.numeracao.borrow_mut());
            }
            self.usos.passo(vm, trecho);
            // um pouco antes da janela, para o primeiro passo dela já saber
            // onde os índices estavam
            if k + ANTES_DA_JANELA >= self.de {
                self.usos.lembrar(vm);
            }
            if k >= self.de {
                let mut numeracao = self.numeracao.borrow_mut();
                let mut retrato = vm.retrato(&mut numeracao);
                retrato.classes = self.usos.classes();
                self.usos.saindo(vm, &mut retrato, &mut numeracao);
                retrato.usos = self.usos.vistos(vm, &retrato, &numeracao);
                let mut retratos = self.retratos.borrow_mut();
                if let Some((_, antes)) = retratos.last() {
                    compartilhar(&mut retrato, antes);
                }
                retratos.push((trecho, retrato));
            }
            self.usos.seguir(trecho);
            Controle::Continuar
        }
        fn chamada(&mut self, vm: &Vm, _: &gandr_bytecode::Proto, _: &[gandr_vm::Valor]) {
            self.usos.chamada(vm);
        }
    }
    let retratos = Rc::new(RefCell::new(Vec::new()));
    let numeracao = Rc::new(RefCell::new(numeracao));
    let mut vm = r.maquina(p, Rc::new(RefCell::new(String::new())));
    let usos = Acompanha::novo(p, &mut vm);
    let classes = usos.classes();
    vm.observador = Some(Box::new(Janela {
        k: 0,
        de,
        ate,
        numeracao: numeracao.clone(),
        iguais: iguais.into_iter().peekable(),
        retratos: retratos.clone(),
        alteracoes: r.alteracoes.clone(),
        usos,
    }));
    let acabou = crate::executar_projeto(&mut vm, p).is_ok();
    vm.observador = None;
    let fim = acabou.then(|| {
        let mut r = vm.retrato(&mut numeracao.borrow_mut());
        r.classes = classes;
        r
    });
    drop(vm);
    let retratos = Rc::try_unwrap(retratos)
        .map(RefCell::into_inner)
        .unwrap_or_else(|rc| rc.borrow().clone());
    let numeracao = numeracao.borrow().continuar();
    (retratos, numeracao, fim)
}

/// Um pedaço da conta de uma linha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parte {
    /// O pedaço como está no código: `(a + b) / 2`.
    pub texto: String,
    /// O mesmo com os valores no lugar do que já foi calculado: `7 / 2`.
    pub com: Option<String>,
    pub valor: String,
}

/// A conta da instrução que um passo executou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conta {
    pub trecho: Span,
    pub partes: Vec<Parte>,
}

/// Uma conta de [`Viagem::contas_entre`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContaFeita {
    /// O passo em que ela ficou pronta.
    pub passo: usize,
    /// O passo que começou a linha.
    pub comecou: usize,
    /// Em que altura da pilha de chamadas está a linha (1: programa principal).
    pub fundo: usize,
    pub conta: Conta,
    /// As perguntas e as contas abertas da linha.
    pub leitura: Leitura,
}

/// Os valores que a máquina deixou no caminho entre o passo `de` e o `ate`,
/// no quadro do passo `de`.
fn valores_entre(p: &Projeto, r: &Reexecucao, de: usize, ate: usize) -> Vec<(Span, String)> {
    struct Escolhido {
        k: usize,
        de: usize,
        ate: usize,
        partes: Rc<Partes>,
        alteracoes: Vec<(usize, Alteracao)>,
    }
    impl Observador for Escolhido {
        fn alteracoes(&mut self) -> Vec<Alteracao> {
            alteracoes_do_passo(&self.alteracoes, self.k)
        }
        fn passo(&mut self, vm: &Vm, _: Span) -> Controle {
            let k = self.k;
            self.k += 1;
            if k == self.de {
                self.partes.comecar(vm.profundidade());
            }
            if k >= self.ate {
                return Controle::Parar;
            }
            Controle::Continuar
        }
    }
    let partes = Rc::new(Partes::default());
    let mut vm = r.maquina(p, Rc::new(RefCell::new(String::new())));
    vm.partes = Some(partes.clone());
    vm.observador = Some(Box::new(Escolhido {
        k: 0,
        de,
        ate,
        partes: partes.clone(),
        alteracoes: r.alteracoes.clone(),
    }));
    let _ = crate::executar_projeto(&mut vm, p);
    vm.observador = None;
    partes.valores()
}

/// Uma linha que terminou: o passo que a começou, o que ficou pronto com o
/// fim dela, o fundo da pilha e os valores anotados.
struct Terminada {
    linha: Aberta,
    em: usize,
}

/// As linhas que terminaram entre os passos `de` e `ate` (o fim do programa
/// conta como o passo depois do último), numa reexecução só.
fn terminadas_entre(p: &Projeto, r: &Reexecucao, de: usize, ate: usize) -> Vec<Terminada> {
    struct Todas {
        k: usize,
        de: usize,
        ate: usize,
        partes: Rc<Partes>,
        prontas: Rc<RefCell<Vec<Terminada>>>,
        chegou: Rc<Cell<bool>>,
        alteracoes: Vec<(usize, Alteracao)>,
    }
    impl Observador for Todas {
        fn alteracoes(&mut self) -> Vec<Alteracao> {
            alteracoes_do_passo(&self.alteracoes, self.k)
        }
        fn passo(&mut self, vm: &Vm, _: Span) -> Controle {
            let em = self.k;
            self.k += 1;
            // a linha do passo anterior a `de` termina com ele
            let simples = em + 1 < self.de;
            let prontas = self.partes.passo(em, vm.profundidade(), simples);
            if em >= self.de {
                let prontas = prontas.into_iter().map(|linha| Terminada { linha, em });
                self.prontas.borrow_mut().extend(prontas);
            }
            if em >= self.ate {
                self.chegou.set(true);
                return Controle::Parar;
            }
            Controle::Continuar
        }
    }
    let partes = Rc::new(Partes::default());
    let chegou = Rc::new(Cell::new(false));
    let prontas = Rc::new(RefCell::new(Vec::new()));
    let mut vm = r.maquina(p, Rc::new(RefCell::new(String::new())));
    vm.partes = Some(partes.clone());
    vm.modo_referencia = true;
    vm.observador = Some(Box::new(Todas {
        k: 0,
        de,
        ate,
        partes: partes.clone(),
        prontas: prontas.clone(),
        chegou: chegou.clone(),
        alteracoes: r.alteracoes.clone(),
    }));
    let _ = crate::executar_projeto(&mut vm, p);
    vm.observador = None;
    let mut v = prontas.take();
    // o programa acabou antes de `ate`: o fim terminou o que estava aberto
    if !chegou.get() {
        let fim = partes.fim().into_iter();
        v.extend(fim.map(|linha| Terminada { linha, em: ate }));
    }
    v
}

/// O passo que fez a chamada de onde o programa acabou de voltar no passo `k`
/// (`None` se o passo anterior é do mesmo quadro ou de um mais de fora).
fn quem_chamou(p: &Projeto, r: &Reexecucao, k: usize) -> Option<usize> {
    struct Fundos {
        k: usize,
        ate: usize,
        alteracoes: Vec<(usize, Alteracao)>,
        /// O último passo de cada quadro aberto, do mais externo ao mais interno.
        abertos: Rc<RefCell<Vec<usize>>>,
        /// Quantos quadros havia no passo `ate` (1 no fim do programa).
        fundo: Rc<Cell<usize>>,
    }
    impl Observador for Fundos {
        fn alteracoes(&mut self) -> Vec<Alteracao> {
            alteracoes_do_passo(&self.alteracoes, self.k)
        }
        fn passo(&mut self, vm: &Vm, _: Span) -> Controle {
            let fundo = vm.profundidade();
            if self.k >= self.ate {
                self.fundo.set(fundo);
                return Controle::Parar;
            }
            let mut a = self.abertos.borrow_mut();
            // um quadro sem nenhum passo (uma função da biblioteca nativa que
            // chama uma do programa) fica com o passo de quem está fora dele
            let de_fora = a.last().copied().unwrap_or(self.k);
            a.resize(fundo, de_fora);
            a[fundo - 1] = self.k;
            self.k += 1;
            Controle::Continuar
        }
    }
    let abertos = Rc::new(RefCell::new(Vec::new()));
    let fundo = Rc::new(Cell::new(1));
    let mut vm = r.maquina(p, Rc::new(RefCell::new(String::new())));
    vm.observador = Some(Box::new(Fundos {
        k: 0,
        ate: k,
        alteracoes: r.alteracoes.clone(),
        abertos: abertos.clone(),
        fundo: fundo.clone(),
    }));
    let _ = crate::executar_projeto(&mut vm, p);
    vm.observador = None;
    let a = abertos.borrow();
    (fundo.get() < a.len()).then(|| a[fundo.get() - 1])
}

/// As mudanças do depurador a aplicar depois do passo que acabou de ser
/// contado (`k` já é o próximo).
fn alteracoes_do_passo(alteracoes: &[(usize, Alteracao)], k: usize) -> Vec<Alteracao> {
    alteracoes
        .iter()
        .filter(|(passo, _)| passo + 1 == k)
        .map(|(_, a)| a.clone())
        .collect()
}

/// Opções da gravação.
#[derive(Debug, Clone)]
pub struct OpcoesViagem {
    /// De quantos em quantos passos guardar a memória, no começo.
    pub retrato_cada: usize,
    /// Máximo de retratos guardados; passando disso, o intervalo dobra.
    pub maximo_retratos: usize,
    /// Quantos retratos cada reexecução deixa guardados em volta do passo.
    pub janela: usize,
    /// Máximo de passos gravados (o resto roda sem gravar). Bem acima de
    /// qualquer programa de aula: serve só para não esgotar a memória.
    pub maximo_passos: usize,
    /// Máximo de instruções da máquina (para laços infinitos).
    pub limite_instrucoes: Option<u64>,
    /// Semente dos números aleatórios (sem ela, uma nova a cada execução).
    pub semente: Option<u64>,
    pub argumentos: Vec<String>,
}

impl Default for OpcoesViagem {
    fn default() -> Self {
        OpcoesViagem {
            retrato_cada: 32,
            maximo_retratos: 512,
            janela: 64,
            maximo_passos: 20_000_000,
            limite_instrucoes: Some(200_000_000),
            semente: None,
            argumentos: Vec::new(),
        }
    }
}

/// Quantos retratos ficam para dar os mesmos números às reexecuções.
const ANCORAS: usize = 96;

/// Até quantos passos de biblioteca se volta para contar o efeito de uma chamada.
const LONGE: usize = 1000;

/// Uma execução gravada para andar no tempo. `P` segura o projeto: um
/// `&Projeto` no terminal, um `Rc<Projeto>` quando a viagem fica guardada
/// entre chamadas (o editor).
pub struct Viagem<P: Deref<Target = Projeto>> {
    projeto: P,
    reexecucao: Reexecucao,
    pub marcos: Vec<Marco>,
    pub saida: String,
    pub erro: Option<ErroExec>,
    /// Passou do máximo de passos gravados.
    pub truncado: bool,
    pub contadores: Contadores,
    /// O que o coletor de ciclos liberou, com o passo seguinte de cada coleta.
    pub coletas: Vec<ColetaGravada>,
    /// Os passos logo depois de cada `pausar()`, em ordem.
    pub pausas: Vec<usize>,
    /// Intervalo final entre os retratos guardados.
    pub retrato_cada: usize,
    retratos: BTreeMap<usize, Retrato>,
    janela: usize,
    /// Retratos da última reexecução: o primeiro passo e os retratos.
    recentes: RefCell<(usize, Vec<Retrato>)>,
    /// A memória no fim do programa, quando a última reexecução chegou lá.
    fim: RefCell<Option<Retrato>>,
    /// O último passo pedido (para saber se a pessoa anda para a frente).
    ultimo: Cell<Option<usize>>,
    /// Os números dos objetos dados até agora, para que cada reexecução
    /// mostre o mesmo objeto com o mesmo número (e o editor o anime).
    numeracao: RefCell<Numeracao>,
    /// Uns retratos de cada janela, com os números que os valores têm:
    /// a reexecução seguinte dá os mesmos números a partir dali.
    ancoras: RefCell<BTreeMap<usize, Retrato>>,
    /// Quantas vezes o programa foi reexecutado (para os testes).
    pub reexecucoes: Cell<usize>,
}

struct Gravacao {
    marcos: Vec<Marco>,
    retratos: BTreeMap<usize, Retrato>,
    /// Quantos valores os retratos guardam, somados.
    valores: usize,
    cada: usize,
    maximo_retratos: usize,
    maximo_passos: usize,
    truncado: bool,
    numeracao: Numeracao,
    coletas: Vec<ColetaGravada>,
    pausas: Vec<usize>,
}

/// Quantos valores os retratos da gravação guardam, no máximo. Com menos
/// retratos, chegar a um passo reexecuta um pedaço maior, e só.
const VALORES_GUARDADOS: usize = 2_000_000;

fn valores_do(r: &Retrato) -> usize {
    let casas = r.montao.iter().map(|(_, c)| 1 + c.casas()).sum::<usize>();
    casas
        + r.quadros
            .iter()
            .map(|q| 1 + q.variaveis.len())
            .sum::<usize>()
}

struct Gravador {
    dados: Rc<RefCell<Gravacao>>,
    saida: Rc<RefCell<String>>,
}

impl Observador for Gravador {
    fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle {
        let mut d = self.dados.borrow_mut();
        let d = &mut *d;
        let k = d.marcos.len();
        if k >= d.maximo_passos {
            d.truncado = true;
            return Controle::Continuar;
        }
        let saida = self.saida.borrow().len();
        d.marcos.push(Marco { trecho, saida });
        if k.is_multiple_of(d.cada) {
            let r = vm.retrato(&mut d.numeracao);
            d.valores += valores_do(&r);
            d.retratos.insert(k, r);
            // um programa que guarda cada vez mais não pode encher a memória com os retratos
            while d.retratos.len() > d.maximo_retratos
                || (d.valores > VALORES_GUARDADOS && d.retratos.len() > 1)
            {
                d.cada *= 2;
                let cada = d.cada;
                d.retratos.retain(|k, _| k.is_multiple_of(cada));
                d.valores = d.retratos.values().map(valores_do).sum();
            }
        }
        Controle::Continuar
    }

    fn pausa(&mut self, _vm: &Vm, _trecho: Span) -> Controle {
        let mut d = self.dados.borrow_mut();
        let k = d.marcos.len();
        if !d.truncado && d.pausas.last() != Some(&k) {
            d.pausas.push(k);
        }
        Controle::Continuar
    }

    fn coleta(&mut self, _vm: &Vm, c: &gandr_vm::Coleta) {
        let mut d = self.dados.borrow_mut();
        let valores = c
            .valores
            .iter()
            .map(|(nome, e)| match d.numeracao.numero(*e) {
                Some(n) => format!("{nome} #{n}"),
                None => nome.to_string(),
            })
            .collect();
        let passo = d.marcos.len();
        d.coletas.push(ColetaGravada {
            passo,
            liberados: c.liberados,
            valores,
        });
    }
}

/// Executa o projeto gravando os passos.
pub fn gravar<P: Deref<Target = Projeto>>(p: P, entrada: &str, opcoes: &OpcoesViagem) -> Viagem<P> {
    let reexecucao = Reexecucao {
        entrada: entrada.to_string(),
        semente: opcoes.semente.unwrap_or_else(gandr_vm::relogio::semente),
        argumentos: opcoes.argumentos.clone(),
        limite_instrucoes: opcoes.limite_instrucoes,
        alteracoes: Vec::new(),
        diario: Diario::novo(),
    };
    let saida = Rc::new(RefCell::new(String::new()));
    let dados = Rc::new(RefCell::new(Gravacao {
        marcos: Vec::new(),
        retratos: BTreeMap::new(),
        valores: 0,
        cada: opcoes.retrato_cada.max(1),
        maximo_retratos: opcoes.maximo_retratos.max(2),
        maximo_passos: opcoes.maximo_passos,
        truncado: false,
        numeracao: Numeracao::default(),
        coletas: Vec::new(),
        pausas: Vec::new(),
    }));
    let mut vm = reexecucao.maquina(&p, saida.clone());
    vm.observador = Some(Box::new(Gravador {
        dados: dados.clone(),
        saida: saida.clone(),
    }));
    let r = crate::executar_projeto(&mut vm, &p);
    let contadores = vm.contadores;
    vm.observador = None;
    drop(vm);
    let mut d = dados.borrow_mut();
    let texto = saida.borrow().clone();
    Viagem {
        projeto: p,
        reexecucao,
        marcos: std::mem::take(&mut d.marcos),
        saida: texto,
        erro: r.err().filter(|e| e.codigo != "E0000"),
        truncado: d.truncado,
        contadores,
        coletas: std::mem::take(&mut d.coletas),
        pausas: std::mem::take(&mut d.pausas),
        retrato_cada: d.cada,
        retratos: std::mem::take(&mut d.retratos),
        janela: opcoes.janela.max(2),
        recentes: RefCell::new((0, Vec::new())),
        fim: RefCell::new(None),
        ultimo: Cell::new(None),
        ancoras: RefCell::new(BTreeMap::new()),
        reexecucoes: Cell::new(0),
        numeracao: RefCell::new(d.numeracao.continuar()),
    }
}

impl<P: Deref<Target = Projeto>> Viagem<P> {
    /// O projeto gravado.
    pub fn projeto(&self) -> &Projeto {
        &self.projeto
    }

    /// Como repetir a execução (para o teste de mesa, [`crate::mesa`]).
    pub fn reexecucao(&self) -> &Reexecucao {
        &self.reexecucao
    }

    /// Quantos passos foram gravados.
    pub fn total(&self) -> usize {
        self.marcos.len()
    }

    /// Quantos retratos ficaram guardados da gravação.
    pub fn retratos_guardados(&self) -> usize {
        self.retratos.len()
    }

    /// Uns retratos da gravação, do começo ao fim da execução.
    pub fn amostra(&self, quantos: usize) -> Vec<Retrato> {
        let passo = self.retratos.len().div_ceil(quantos).max(1);
        let mut v: Vec<Retrato> = self
            .retratos
            .values()
            .rev()
            .step_by(passo)
            .cloned()
            .collect();
        v.reverse();
        v
    }

    /// A saída até o passo `k` (antes de ele executar).
    pub fn saida_ate(&self, k: usize) -> &str {
        let n = self.marcos.get(k).map(|m| m.saida).unwrap_or(0);
        self.saida.get(..n).unwrap_or("")
    }

    /// A memória no passo `k`: guardada na gravação, guardada da última
    /// reexecução, ou reexecutando o programa até ali.
    pub fn retrato(&self, k: usize) -> Option<Retrato> {
        if k >= self.marcos.len() {
            return None;
        }
        let ultimo = self.ultimo.replace(Some(k));
        if let Some(r) = self.da_janela(k) {
            return Some(r);
        }
        if let Some(r) = self.retratos.get(&k) {
            return Some(r.clone());
        }
        // Quem anda para a frente ganha a janela à frente; nos outros casos,
        // a janela tem mais passos para trás, porque quem volta no tempo
        // costuma continuar voltando.
        self.reexecutar(k.saturating_sub(self.passos_atras(ultimo, k)), k);
        self.da_janela(k)
    }

    /// Quem anda para a frente pula os passos de dentro da biblioteca. A janela
    /// começa no último passo pedido: quem compara os dois acha ambos nela.
    fn passos_atras(&self, ultimo: Option<usize>, k: usize) -> usize {
        match ultimo {
            Some(u) if u <= k && k - u <= self.janela / 2 => (k - u).max(1),
            _ => self.janela * 3 / 4,
        }
    }

    /// Como [`Viagem::retrato`], com o que o passo leu e escreveu nas
    /// estruturas ([`crate::usos`]). Só a reexecução anota isso, então um
    /// retrato guardado da gravação não serve.
    pub fn retrato_com_usos(&self, k: usize) -> Option<Retrato> {
        if !self.na_janela(k) && self.retratos.contains_key(&k) {
            let ultimo = self.ultimo.replace(Some(k));
            self.reexecutar(k.saturating_sub(self.passos_atras(ultimo, k)), k);
        }
        self.retrato(k)
    }

    /// A memória depois da última linha, quando o programa acabou sem erro.
    /// Cada passo mostra a memória antes da linha dele, então só aqui aparece
    /// o que a última linha mudou.
    pub fn retrato_do_fim(&self) -> Option<Retrato> {
        if self.truncado || self.erro.is_some() || self.marcos.is_empty() {
            return None;
        }
        let k = self.marcos.len() - 1;
        // junto com o último passo, na mesma execução, para o mesmo objeto
        // ter o mesmo número nos dois
        if !self.na_janela(k) {
            self.reexecutar(k.saturating_sub(self.janela * 3 / 4), k);
        }
        self.fim.borrow().clone()
    }

    /// As contas do que rodou até o passo `k`: a da instrução do passo
    /// anterior e, quando uma função acabou de voltar, a da linha que a
    /// chamou (que só agora ficou completa).
    pub fn contas(&self, b: &Biblioteca, k: usize) -> Vec<Conta> {
        let k = k.min(self.marcos.len());
        if k == 0 {
            return Vec::new();
        }
        let mut passos = vec![k - 1];
        passos.extend(quem_chamou(&self.projeto, &self.reexecucao, k));
        passos
            .into_iter()
            .filter(|j| !b.contem(self.marcos[*j].trecho))
            .filter_map(|j| self.conta_do_passo(j, k))
            .collect()
    }

    /// As contas das linhas do aluno que terminaram em cada passo de `de` a
    /// `ate`, da mais de dentro para a mais de fora: a da linha anterior e,
    /// quando uma função voltou, a de cada linha que esperava por ela. O fim
    /// do programa é o passo depois do último. Uma reexecução só, para a cena
    /// que mostra a execução inteira.
    pub fn contas_entre(&self, b: &Biblioteca, de: usize, ate: usize) -> Vec<ContaFeita> {
        let ate = ate.min(self.marcos.len());
        terminadas_entre(&self.projeto, &self.reexecucao, de, ate)
            .into_iter()
            .filter_map(|t| {
                let trecho = self.marcos.get(t.linha.passo)?.trecho;
                if b.contem(trecho) {
                    return None;
                }
                let m = crate::partes::montagem(&self.projeto, trecho, &t.linha.valores)?;
                let depois = self.marcos.get(t.em).map(|m| m.trecho);
                let leitura = leitura::ler(&self.projeto, trecho, &m, depois);
                let nada = m.partes.is_empty()
                    && leitura.perguntas.is_empty()
                    && leitura.caso.is_none()
                    && (leitura.papel != leitura::Papel::Retorna || leitura.deu.is_none());
                (!nada).then_some(ContaFeita {
                    passo: t.em,
                    comecou: t.linha.passo,
                    fundo: t.linha.quadro,
                    conta: Conta {
                        trecho,
                        partes: m.partes,
                    },
                    leitura,
                })
            })
            .collect()
    }

    /// O número que os retratos dão ao objeto de classe com este número de
    /// criação, o que a conta escreve em `<No #4>`.
    pub fn numero_do_objeto(&self, criacao: u64) -> Option<u64> {
        self.numeracao.borrow().do_objeto(criacao)
    }

    fn conta_do_passo(&self, j: usize, k: usize) -> Option<Conta> {
        let trecho = self.marcos[j].trecho;
        let valores = valores_entre(&self.projeto, &self.reexecucao, j, k);
        let partes = crate::partes::montar(&self.projeto, trecho, &valores);
        (!partes.is_empty()).then_some(Conta { trecho, partes })
    }

    fn na_janela(&self, k: usize) -> bool {
        let (de, rs) = &*self.recentes.borrow();
        k >= *de && k - de < rs.len()
    }

    /// O retrato do passo `k`, se a última reexecução o guardou.
    fn da_janela(&self, k: usize) -> Option<Retrato> {
        let (de, rs) = &*self.recentes.borrow();
        (k >= *de && k - de < rs.len()).then(|| rs[k - de].clone())
    }

    /// Reexecuta guardando a janela que começa em `de` e cobre `k`.
    fn reexecutar(&self, de: usize, k: usize) {
        let ate = (de + self.janela - 1).max(k).min(self.marcos.len() - 1);
        let numeracao = self.numeracao.borrow().continuar();
        // dali em diante, cada valor continua com o número que já tinha
        let iguais = {
            let velhos = self.ancoras.borrow();
            let antes = velhos.range(..=de).next_back();
            let resto = velhos.range(de + 1..=ate.max(de + 1));
            let v = antes.into_iter().chain(resto);
            v.map(|(k, r)| (*k, r.clone())).collect()
        };
        let (rs, numeracao, fim) =
            retratos_numerados(&self.projeto, &self.reexecucao, de, ate, numeracao, iguais);
        *self.numeracao.borrow_mut() = numeracao;
        *self.fim.borrow_mut() = fim;
        self.reexecucoes.set(self.reexecucoes.get() + 1);
        let rs: Vec<Retrato> = rs.into_iter().map(|(_, r)| r).collect();
        {
            let mut ancoras = self.ancoras.borrow_mut();
            let ultimo = rs.len().saturating_sub(1);
            for (k, r) in rs.iter().enumerate() {
                // numa pilha de milhares de chamadas, cada retrato pesa: ficam só as pontas
                if k == 0 || k == ultimo || (k.is_multiple_of(64) && r.quadros.len() < 200) {
                    ancoras.entry(de + k).or_insert_with(|| r.clone());
                }
            }
            while ancoras.len() > ANCORAS {
                // as do meio saem primeiro: o começo e o que foi visto por último ficam
                let k = ancoras.keys().nth(ANCORAS / 2).copied();
                ancoras.remove(&k.unwrap_or_default());
            }
        }
        *self.recentes.borrow_mut() = (de, rs);
    }

    /// Os retratos dos passos `k - 1` e `k` com a mesma numeração dos
    /// objetos (os números `#n` só se comparam dentro de uma mesma execução).
    fn par(&self, k: usize) -> Option<(Retrato, Retrato)> {
        if k == 0 || k >= self.marcos.len() {
            return None;
        }
        if let (Some(a), Some(b)) = (self.da_janela(k - 1), self.da_janela(k)) {
            self.ultimo.set(Some(k));
            return Some((a, b));
        }
        let _ = self.retrato(k);
        if !self.na_janela(k - 1) || !self.na_janela(k) {
            let atras = self.janela * 3 / 4;
            self.reexecutar(k.saturating_sub(atras.max(1)), k);
        }
        Some((self.da_janela(k - 1)?, self.da_janela(k)?))
    }

    /// O passo do código do aluno logo antes (ou logo depois) de `k`, sem os
    /// de dentro da biblioteca escrita em Gandr.
    pub fn vizinho_do_aluno(&self, b: &Biblioteca, k: usize, para_tras: bool) -> Option<usize> {
        if para_tras {
            (0..k.min(self.marcos.len()))
                .rev()
                .find(|&i| !b.contem(self.marcos[i].trecho))
        } else {
            (k + 1..self.marcos.len()).find(|&i| !b.contem(self.marcos[i].trecho))
        }
    }

    /// Como [`Viagem::explicar`], mas um passo do aluno que vem depois de uma
    /// chamada à biblioteca conta o efeito da chamada inteira.
    /// Dentro da biblioteca, a linha não é dita: o aluno não vê aquele código.
    /// `anterior` é o passo do aluno logo antes de `k`.
    pub fn explicar_ao_aluno(&self, b: &Biblioteca, k: usize, anterior: Option<usize>) -> String {
        let Some(m) = self.marcos.get(k) else {
            return String::new();
        };
        let veio_da_biblioteca = k > 0 && b.contem(self.marcos[k - 1].trecho);
        if !veio_da_biblioteca {
            return self.explicar(k);
        }
        if b.contem(m.trecho) {
            let t = self.explicar(k);
            let fatos = t.split_once(": ").map_or(&*t, |(_, f)| f);
            return format!("dentro da biblioteca: {fatos}");
        }
        let Some(a) = anterior else {
            let (_, linha, _) = localizar(&self.projeto, m.trecho);
            return format!("o programa começa na linha {linha}");
        };
        let (_, linha, _) = localizar(&self.projeto, self.marcos[a].trecho);
        let mut fatos = Vec::new();
        if k - a <= LONGE {
            if let (Some(ra), Some(rk)) = (self.retrato(a), self.retrato(k)) {
                fatos = b.mudou(&ra, &rk, VALOR_NA_FRASE);
            }
        } else {
            fatos.push("a chamada à biblioteca terminou".to_string());
        }
        let escrito = &self.saida[self.marcos[a].saida..self.marcos[k].saida];
        fatos.extend(fato_da_saida(escrito));
        frase_da_linha(linha, &fatos)
    }

    /// Explicação do que a linha do passo `k - 1` fez (como
    /// `rastreio::explicar`).
    pub fn explicar(&self, k: usize) -> String {
        let Some(m) = self.marcos.get(k).copied() else {
            return String::new();
        };
        if k == 0 {
            let vazio = Retrato::default();
            let atual = Instante {
                retrato: &vazio,
                trecho: m.trecho,
                saida: m.saida,
            };
            return explicar_entre(&self.projeto, None, &atual, &self.saida, VALOR_NA_FRASE);
        }
        let Some((ra, rd)) = self.par(k) else {
            return String::new();
        };
        let a = self.marcos[k - 1];
        let antes = Instante {
            retrato: &ra,
            trecho: a.trecho,
            saida: a.saida,
        };
        let atual = Instante {
            retrato: &rd,
            trecho: m.trecho,
            saida: m.saida,
        };
        explicar_entre(
            &self.projeto,
            Some(&antes),
            &atual,
            &self.saida,
            VALOR_NA_FRASE,
        )
    }

    /// A explicação de todos os passos, numa só reexecução (cada passo
    /// compara a memória com a do passo anterior, sem guardar as duas).
    pub fn explicar_todos(&self) -> Vec<String> {
        struct Explicador {
            numeracao: Numeracao,
            anterior: Option<(Marco, Retrato)>,
            marcos: Rc<Vec<Marco>>,
            k: usize,
            saida_completa: Rc<str>,
            fatos: Rc<RefCell<Vec<Vec<String>>>>,
        }
        impl Observador for Explicador {
            fn passo(&mut self, vm: &Vm, _trecho: Span) -> Controle {
                let k = self.k;
                self.k += 1;
                let Some(m) = self.marcos.get(k).copied() else {
                    return Controle::Parar;
                };
                let retrato = vm.retrato(&mut self.numeracao);
                if let Some((ma, ra)) = &self.anterior {
                    let antes = Instante {
                        retrato: ra,
                        trecho: ma.trecho,
                        saida: ma.saida,
                    };
                    let atual = Instante {
                        retrato: &retrato,
                        trecho: m.trecho,
                        saida: m.saida,
                    };
                    let f = fatos_entre(&antes, &atual, &self.saida_completa, VALOR_NA_FRASE);
                    self.fatos.borrow_mut().push(f);
                }
                self.anterior = Some((m, retrato));
                Controle::Continuar
            }
        }
        let fatos = Rc::new(RefCell::new(Vec::new()));
        let mut vm = self
            .reexecucao
            .maquina(&self.projeto, Rc::new(RefCell::new(String::new())));
        vm.observador = Some(Box::new(Explicador {
            numeracao: Numeracao::default(),
            anterior: None,
            marcos: Rc::new(self.marcos.clone()),
            k: 0,
            saida_completa: Rc::from(self.saida.as_str()),
            fatos: fatos.clone(),
        }));
        let _ = crate::executar_projeto(&mut vm, &self.projeto);
        vm.observador = None;
        drop(vm);
        self.reexecucoes.set(self.reexecucoes.get() + 1);
        let fatos = fatos.borrow();
        let mut frases = Vec::with_capacity(self.marcos.len());
        if let Some(m) = self.marcos.first() {
            let (_, linha, _) = localizar(&self.projeto, m.trecho);
            frases.push(format!("o programa começa na linha {linha}"));
        }
        for (k, f) in fatos.iter().enumerate() {
            let (_, linha, _) = localizar(&self.projeto, self.marcos[k].trecho);
            frases.push(frase_da_linha(linha, f));
        }
        frases
    }
}
