//! Análise de tipos do bytecode: descobre, para cada posição alcançável a
//! partir da entrada, o tipo de cada valor da pilha e de cada variável.
//!
//! Só entram tipos que cabem num registrador: inteiro, real, lógico e nulo,
//! mais a função guardada numa global (só na pilha, para ser chamada). Uma
//! variável cujo tipo depende do caminho fica `Indef` e não pode ser lida.
//! Uma instrução que a compilação não cobre é uma **saída**: o código nativo
//! devolve o controle ao interpretador ali (num laço) ou a compilação desiste
//! (numa função, que precisa ser coberta inteira).

use gandr_bytecode::{Constante, Op, Proto};
use std::collections::{BTreeSet, HashMap};

/// Tipo de um valor no código nativo.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum T {
    Int,
    Real,
    Bool,
    Nulo,
    /// A função guardada na global (só na pilha, antes de `CHAMA`).
    Func(u32),
    /// Tipo desconhecido ou que depende do caminho: não pode ser lido.
    Indef,
}

impl T {
    pub fn numero(self) -> bool {
        matches!(self, T::Int | T::Real)
    }
    /// Pode ficar numa variável?
    pub fn guardavel(self) -> bool {
        matches!(self, T::Int | T::Real | T::Bool | T::Nulo)
    }
}

/// Tipos na entrada de uma posição: a pilha de operandos e as variáveis
/// (locais primeiro, depois as globais na ordem em que apareceram), cada uma
/// com a marca de que pode ter sido escrita no trecho nativo.
#[derive(Clone, PartialEq, Debug)]
pub struct Estado {
    pub pilha: Vec<T>,
    pub vars: Vec<(T, bool)>,
}

/// O que a análise precisa saber de fora (as globais e as funções chamadas).
pub trait Contexto {
    /// Tipo atual da global (para um laço) ou `None` se não existe.
    fn tipo_global(&self, g: u32) -> T;
    /// A global guarda uma função sem capturas? Devolve um identificador
    /// estável dela (o endereço da closure).
    fn funcao_global(&self, g: u32) -> Option<usize>;
    /// A global já existe (escrever nela não aumenta a lista de globais)?
    fn global_existe(&self, g: u32) -> bool;
    /// Compila a função da global `g` para estes tipos de argumentos;
    /// devolve o tipo do resultado.
    fn chamar(&mut self, g: u32, args: &[T]) -> Option<T>;
}

/// Resultado da análise.
#[derive(Debug, Default)]
pub struct Analise {
    pub estados: Vec<Option<Estado>>,
    pub saidas: BTreeSet<usize>,
    pub inicios: BTreeSet<usize>,
    /// Global de cada variável depois das locais.
    pub globais: Vec<u32>,
    /// Tipo de cada variável na entrada.
    pub entrada: Vec<T>,
    /// Para cada `CHAMA`: global da função, tipos dos argumentos e do resultado.
    pub chamadas: HashMap<usize, (u32, Vec<T>, T)>,
    /// Tipo devolvido (função).
    pub retorno: Option<T>,
    /// Maior altura da pilha de operandos.
    pub altura: usize,
}

pub struct Analisador<'a, C: Contexto> {
    pub proto: &'a Proto,
    pub ctx: &'a mut C,
    /// Função inteira (sem saídas) ou laço.
    pub funcao: bool,
    pub a: Analise,
    nlocais: usize,
    indice_global: HashMap<u32, usize>,
}

/// Só um tipo de cada lado, senão indefinido.
fn juntar_tipo(a: T, b: T) -> T {
    if a == b {
        a
    } else {
        T::Indef
    }
}

impl<'a, C: Contexto> Analisador<'a, C> {
    pub fn novo(proto: &'a Proto, ctx: &'a mut C, funcao: bool, locais: Vec<T>) -> Self {
        let nlocais = locais.len();
        Analisador {
            proto,
            ctx,
            funcao,
            a: Analise {
                estados: vec![None; proto.codigo.len()],
                entrada: locais,
                ..Default::default()
            },
            nlocais,
            indice_global: HashMap::new(),
        }
    }

    fn var_global(&mut self, g: u32) -> usize {
        if let Some(&i) = self.indice_global.get(&g) {
            return i;
        }
        let i = self.nlocais + self.a.globais.len();
        self.a.globais.push(g);
        self.a.entrada.push(self.ctx.tipo_global(g));
        self.indice_global.insert(g, i);
        i
    }

    fn var(&self, e: &Estado, i: usize) -> (T, bool) {
        e.vars.get(i).copied().unwrap_or((self.a.entrada[i], false))
    }

    fn por(&self, e: &mut Estado, i: usize, v: (T, bool)) {
        while e.vars.len() <= i {
            let k = e.vars.len();
            e.vars.push((self.a.entrada[k], false));
        }
        e.vars[i] = v;
    }

    /// Junta `novo` no estado da posição; devolve se mudou.
    fn juntar(&mut self, ip: usize, novo: Estado) -> Result<bool, ()> {
        let Some(slot) = self.a.estados.get(ip) else {
            return Err(());
        };
        match slot {
            None => {
                self.a.altura = self.a.altura.max(novo.pilha.len());
                self.a.estados[ip] = Some(novo);
                Ok(true)
            }
            Some(velho) => {
                if velho.pilha != novo.pilha {
                    return Err(());
                }
                let n = velho.vars.len().max(novo.vars.len());
                let mut vars = Vec::with_capacity(n);
                for i in 0..n {
                    let (t1, d1) = self.var(velho, i);
                    let (t2, d2) = self.var(&novo, i);
                    vars.push((juntar_tipo(t1, t2), d1 || d2));
                }
                let mudou = vars != velho.vars;
                if mudou {
                    self.a.estados[ip].as_mut().unwrap().vars = vars;
                }
                Ok(mudou)
            }
        }
    }

    /// Analisa a partir de `inicio`. `Err` quando a compilação desiste.
    /// `Err` quando algo no caminho não tem tradução (a região ou a função
    /// fica no interpretador).
    #[allow(clippy::result_unit_err)]
    pub fn analisar(&mut self, inicio: usize, retorno_suposto: Option<T>) -> Result<(), ()> {
        let vars = (0..self.nlocais)
            .map(|i| (self.a.entrada[i], false))
            .collect();
        self.juntar(
            inicio,
            Estado {
                pilha: vec![],
                vars,
            },
        )?;
        self.a.inicios.insert(inicio);
        let mut fila = vec![inicio];
        while let Some(ip) = fila.pop() {
            let e = self.a.estados[ip].clone().unwrap();
            match self.passo(ip, e, retorno_suposto)? {
                None => {
                    if self.funcao {
                        return Err(());
                    }
                    self.a.saidas.insert(ip);
                    self.a.inicios.insert(ip);
                }
                Some(sucessores) => {
                    let ramos = sucessores.len() > 1;
                    for (d, est) in sucessores {
                        if d != ip + 1 || ramos {
                            self.a.inicios.insert(d);
                        }
                        if self.juntar(d, est)? {
                            fila.push(d);
                        }
                    }
                }
            }
        }
        // posições que são alvo de um salto viram começo de bloco mesmo
        // quando também se chega a elas seguindo em frente
        for (ip, op) in self.proto.codigo.iter().enumerate() {
            if self.a.estados[ip].is_none() {
                continue;
            }
            if let Some(d) = alvo(op) {
                self.a.inicios.insert(d);
                self.a.inicios.insert(ip + 1);
            }
        }
        // uma variável escrita com tipo que depende do caminho não pode
        // voltar para o interpretador
        for &s in &self.a.saidas {
            let e = self.a.estados[s].as_ref().unwrap();
            for i in 0..self.a.entrada.len() {
                let (t, d) = self.var(e, i);
                if d && t == T::Indef {
                    return Err(());
                }
            }
        }
        if self.funcao && self.a.retorno.is_none() {
            return Err(());
        }
        Ok(())
    }

    /// Efeito de uma instrução: os sucessores com seus estados, `None` se a
    /// instrução não é coberta, `Err` se a compilação deve desistir.
    #[allow(clippy::type_complexity)]
    fn passo(
        &mut self,
        ip: usize,
        mut e: Estado,
        retorno_suposto: Option<T>,
    ) -> Result<Option<Vec<(usize, Estado)>>, ()> {
        let op = self.proto.codigo[ip];
        let prox = ip + 1;
        macro_rules! nao {
            () => {
                return Ok(None)
            };
        }
        macro_rules! segue {
            () => {
                return Ok(Some(vec![(prox, e)]))
            };
        }
        let topo = |e: &Estado, k: usize| -> T { e.pilha[e.pilha.len() - 1 - k] };
        match op {
            Op::Const(k) => {
                let t = match self.proto.constantes.get(k as usize) {
                    Some(Constante::Inteiro(_)) => T::Int,
                    Some(Constante::Real(_)) => T::Real,
                    _ => nao!(),
                };
                e.pilha.push(t);
                segue!()
            }
            Op::Verdadeiro | Op::Falso => {
                e.pilha.push(T::Bool);
                segue!()
            }
            Op::Nulo => {
                e.pilha.push(T::Nulo);
                segue!()
            }
            Op::CarregaLocal(i) => {
                let (t, _) = self.var(&e, i as usize);
                if !t.guardavel() {
                    nao!();
                }
                e.pilha.push(t);
                segue!()
            }
            Op::GuardaLocal(i) => {
                let t = topo(&e, 0);
                if !t.guardavel() || i as usize >= self.nlocais {
                    nao!();
                }
                e.pilha.pop();
                self.por(&mut e, i as usize, (t, true));
                segue!()
            }
            Op::CarregaGlobal(g) => {
                if self.ctx.funcao_global(g).is_some() {
                    e.pilha.push(T::Func(g));
                    segue!()
                }
                if self.funcao {
                    nao!();
                }
                let i = self.var_global(g);
                let (t, _) = self.var(&e, i);
                if !t.guardavel() {
                    nao!();
                }
                e.pilha.push(t);
                segue!()
            }
            Op::GuardaGlobal(g) => {
                let t = topo(&e, 0);
                if self.funcao || !t.guardavel() || self.ctx.funcao_global(g).is_some() {
                    nao!();
                }
                if !self.ctx.global_existe(g) {
                    nao!();
                }
                let i = self.var_global(g);
                e.pilha.pop();
                self.por(&mut e, i, (t, true));
                segue!()
            }
            Op::Pop => {
                e.pilha.pop();
                segue!()
            }
            Op::Dup => {
                let t = topo(&e, 0);
                e.pilha.push(t);
                segue!()
            }
            Op::Soma | Op::Sub | Op::Mul => {
                let (a, b) = (topo(&e, 1), topo(&e, 0));
                let r = match (a, b) {
                    (T::Int, T::Int) => T::Int,
                    (x, y) if x.numero() && y.numero() => T::Real,
                    _ => nao!(),
                };
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(r);
                segue!()
            }
            Op::Div => {
                let (a, b) = (topo(&e, 1), topo(&e, 0));
                if !(a.numero() && b.numero()) {
                    nao!();
                }
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(T::Real);
                segue!()
            }
            Op::DivInt | Op::Resto | Op::BitE | Op::BitOu | Op::BitXou => {
                if (topo(&e, 1), topo(&e, 0)) != (T::Int, T::Int) {
                    nao!();
                }
                e.pilha.pop();
                segue!()
            }
            Op::Neg => {
                if !topo(&e, 0).numero() {
                    nao!();
                }
                segue!()
            }
            Op::Nao => {
                if topo(&e, 0) != T::Bool {
                    nao!();
                }
                segue!()
            }
            Op::Igual | Op::Diferente => {
                let (a, b) = (topo(&e, 1), topo(&e, 0));
                let ok = (a.numero() && b.numero()) || (a == T::Bool && b == T::Bool);
                if !ok {
                    nao!();
                }
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(T::Bool);
                segue!()
            }
            Op::Menor | Op::MenorIgual | Op::Maior | Op::MaiorIgual => {
                let (a, b) = (topo(&e, 1), topo(&e, 0));
                if !(a.numero() && b.numero()) {
                    nao!();
                }
                e.pilha.truncate(e.pilha.len() - 2);
                e.pilha.push(T::Bool);
                segue!()
            }
            Op::Pulo(d) => Ok(Some(vec![(d as usize, e)])),
            Op::PuloSeFalso(d) | Op::PuloSeVerdadeiro(d) => {
                if topo(&e, 0) != T::Bool {
                    nao!();
                }
                e.pilha.pop();
                Ok(Some(vec![(d as usize, e.clone()), (prox, e)]))
            }
            Op::PuloSeFalsoMantem(d) | Op::PuloSeVerdadeiroMantem(d) => {
                if topo(&e, 0) != T::Bool {
                    nao!();
                }
                let salta = e.clone();
                e.pilha.pop();
                Ok(Some(vec![(d as usize, salta), (prox, e)]))
            }
            Op::Chama(n) => {
                let n = n as usize;
                if e.pilha.len() < n + 1 {
                    nao!();
                }
                let T::Func(g) = topo(&e, n) else { nao!() };
                let args: Vec<T> = e.pilha[e.pilha.len() - n..].to_vec();
                if !args.iter().all(|t| matches!(t, T::Int | T::Real | T::Bool)) {
                    nao!();
                }
                let Some(r) = self.ctx.chamar(g, &args) else {
                    nao!()
                };
                e.pilha.truncate(e.pilha.len() - n - 1);
                e.pilha.push(r);
                self.a.chamadas.insert(ip, (g, args, r));
                segue!()
            }
            Op::Retorna | Op::RetornaNulo => {
                if !self.funcao {
                    nao!();
                }
                let t = if op == Op::Retorna {
                    topo(&e, 0)
                } else {
                    T::Nulo
                };
                if !t.guardavel() || Some(t) != retorno_suposto {
                    return Err(());
                }
                self.a.retorno = Some(t);
                Ok(Some(vec![]))
            }
            Op::SePadrao(slot, d) => {
                // os argumentos sempre chegam: o padrão nunca é calculado
                let (t, _) = self.var(&e, slot as usize);
                if !t.guardavel() {
                    nao!();
                }
                Ok(Some(vec![(d as usize, e)]))
            }
            Op::ParaInicio(s, _) => {
                if self.var(&e, s as usize + 2).0 != T::Int {
                    nao!();
                }
                segue!()
            }
            Op::ParaTesta(s, d) => {
                let s = s as usize;
                if (0..3).any(|k| self.var(&e, s + k).0 != T::Int) {
                    nao!();
                }
                Ok(Some(vec![(d as usize, e.clone()), (prox, e)]))
            }
            Op::ParaIncr(s) => {
                let s = s as usize;
                if self.var(&e, s).0 != T::Int || self.var(&e, s + 2).0 != T::Int {
                    nao!();
                }
                self.por(&mut e, s, (T::Int, true));
                segue!()
            }
            Op::ParaReal => {
                match topo(&e, 0) {
                    T::Int => {
                        let n = e.pilha.len();
                        e.pilha[n - 1] = T::Real;
                    }
                    T::Real => {}
                    _ => nao!(),
                }
                segue!()
            }
            _ => nao!(),
        }
    }
}

/// Alvo de um salto (para marcar começos de bloco).
pub fn alvo(op: &Op) -> Option<usize> {
    match *op {
        Op::Pulo(d)
        | Op::PuloSeFalso(d)
        | Op::PuloSeVerdadeiro(d)
        | Op::PuloSeFalsoMantem(d)
        | Op::PuloSeVerdadeiroMantem(d)
        | Op::ParaTesta(_, d)
        | Op::SePadrao(_, d) => Some(d as usize),
        _ => None,
    }
}

/// Quanto cada instrução soma aos contadores (passos, comparações,
/// atribuições), exatamente como o interpretador.
pub fn custo(op: &Op) -> (u64, u64, u64) {
    match op {
        Op::Igual | Op::Diferente | Op::Menor | Op::MenorIgual | Op::Maior | Op::MaiorIgual => {
            (1, 1, 0)
        }
        Op::GuardaLocal(_) | Op::GuardaGlobal(_) => (1, 0, 1),
        _ => (1, 0, 0),
    }
}
