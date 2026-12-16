//! Geração de código com o Cranelift a partir da análise de tipos.
//!
//! Cada valor da pilha de operandos e cada variável vira uma variável do
//! Cranelift, uma para cada tipo que ela assume; o construtor do Cranelift
//! monta o SSA. Os contadores (passos, comparações, atribuições, chamadas)
//! ficam em registradores e só vão para o [`Ctx`](crate::Ctx) na volta ou
//! numa saída. Qualquer erro (estouro, divisão por zero, chamadas demais,
//! pedido de parada) marca `ctx.erro` e volta: quem chamou descarta tudo e o
//! interpretador refaz o trecho.

use crate::analise::{custo, Analise, Estado, T};
use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
use cranelift_codegen::ir::{
    types, Block, FuncRef, Function, InstBuilder, MemFlagsData, Type, Value,
};
use cranelift_codegen::isa::TargetFrontendConfig;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use gandr_bytecode::{Constante, Op, Proto};
use std::collections::{BTreeMap, HashMap};

/// Posições dos campos do [`Ctx`](crate::Ctx) (em bytes).
pub const OFS_PASSOS: i32 = 0;
pub const OFS_COMPARACOES: i32 = 8;
pub const OFS_ATRIBUICOES: i32 = 16;
pub const OFS_CHAMADAS: i32 = 24;
pub const OFS_PROF: i32 = 32;
pub const OFS_LIMITE: i32 = 40;
pub const OFS_PARADA: i32 = 48;
pub const OFS_ERRO: i32 = 56;

/// Tipo do Cranelift que guarda um valor do tipo `t`.
pub fn tipo_cl(t: T) -> Type {
    match t {
        T::Int => types::I64,
        T::Real => types::F64,
        _ => types::I8,
    }
}

/// O que se gera.
#[derive(Clone, Copy)]
pub enum Modo {
    /// Função inteira: `(ctx, argumentos...) -> resultado`.
    Funcao { retorno: T },
    /// Laço: `(ctx, buf) -> número da saída`, com as variáveis em `buf`.
    Regiao,
}

/// Uma saída de uma região: onde o interpretador continua, as variáveis
/// que o código nativo escreveu (com o tipo) e os valores da pilha.
#[derive(Debug, Clone)]
pub struct Saida {
    pub ip: usize,
    pub vars: Vec<(usize, T)>,
    pub pilha: Vec<T>,
}

struct Gerador<'a, 'b> {
    b: FunctionBuilder<'b>,
    proto: &'a Proto,
    an: &'a Analise,
    modo: Modo,
    ctx: Value,
    buf: Option<Value>,
    prof: Option<Value>,
    blocos: HashMap<usize, Block>,
    erro: Block,
    vars: HashMap<(usize, T), Variable>,
    pilha: HashMap<(usize, T), Variable>,
    cont: [Variable; 4],
    pend: [i64; 3],
    chamadas: &'a HashMap<usize, FuncRef>,
    saidas: Vec<Saida>,
    nvars: usize,
    flags: MemFlagsData,
}

/// Gera a função no `func` (já com a assinatura certa).
#[allow(clippy::too_many_arguments)]
pub fn gerar(
    func: &mut Function,
    fbc: &mut FunctionBuilderContext,
    cfg: TargetFrontendConfig,
    proto: &Proto,
    an: &Analise,
    modo: Modo,
    inicio: usize,
    chamadas: &HashMap<usize, FuncRef>,
) -> Vec<Saida> {
    let mut b = FunctionBuilder::new(func, fbc);
    let entrada = b.create_block();
    b.append_block_params_for_function_params(entrada);
    b.switch_to_block(entrada);
    let params = b.block_params(entrada).to_vec();
    let ctx = params[0];
    let flags = MemFlagsData::trusted();
    let erro = b.create_block();
    let mut blocos = HashMap::new();
    for &ip in &an.inicios {
        if an.estados[ip].is_some() {
            blocos.insert(ip, b.create_block());
        }
    }
    let cont = [
        b.declare_var(types::I64),
        b.declare_var(types::I64),
        b.declare_var(types::I64),
        b.declare_var(types::I64),
    ];
    let mut g = Gerador {
        b,
        proto,
        an,
        modo,
        ctx,
        buf: None,
        prof: None,
        blocos,
        erro,
        vars: HashMap::new(),
        pilha: HashMap::new(),
        cont,
        pend: [0; 3],
        chamadas,
        saidas: Vec::new(),
        nvars: an.entrada.len(),
        flags,
    };
    g.declarar_variaveis();
    let zero = g.b.ins().iconst(types::I64, 0);
    for (k, v) in g.cont.iter().enumerate() {
        if k == 3 && matches!(modo, Modo::Funcao { .. }) {
            let um = g.b.ins().iconst(types::I64, 1);
            g.b.def_var(*v, um);
        } else {
            g.b.def_var(*v, zero);
        }
    }
    match modo {
        Modo::Funcao { .. } => {
            // chamadas demais?
            let prof = g.b.ins().load(types::I64, flags, ctx, OFS_PROF);
            let lim = g.b.ins().load(types::I64, flags, ctx, OFS_LIMITE);
            let passou = g.b.ins().icmp(IntCC::SignedGreaterThanOrEqual, prof, lim);
            g.se_erro(passou);
            let mais = g.b.ins().iadd_imm_s(prof, 1);
            g.b.ins().store(flags, mais, ctx, OFS_PROF);
            g.prof = Some(prof);
            g.conferir_parada();
            for (i, &v) in params[1..].iter().enumerate() {
                let t = an.entrada[i];
                if t.guardavel() {
                    let var = g.vars[&(i, t)];
                    g.b.def_var(var, v);
                }
            }
        }
        Modo::Regiao => {
            let buf = params[1];
            g.buf = Some(buf);
            for i in 0..g.nvars {
                let t = an.entrada[i];
                if matches!(t, T::Int | T::Real | T::Bool) {
                    let v = g.b.ins().load(tipo_cl(t), flags, buf, (8 * i) as i32);
                    let var = g.vars[&(i, t)];
                    g.b.def_var(var, v);
                }
            }
        }
    }
    let alvo = g.blocos[&inicio];
    g.b.ins().jump(alvo, &[]);

    let mut aberto = false;
    for ip in 0..proto.codigo.len() {
        let Some(est) = an.estados[ip].as_ref() else {
            continue;
        };
        if let Some(&bl) = g.blocos.get(&ip) {
            if aberto {
                g.descarregar();
                g.b.ins().jump(bl, &[]);
            }
            g.b.switch_to_block(bl);
            aberto = true;
        }
        debug_assert!(aberto, "posição {ip} sem bloco");
        if !aberto {
            continue;
        }
        if an.saidas.contains(&ip) {
            g.saida(ip, est);
            aberto = false;
            continue;
        }
        aberto = g.instrucao(ip, est);
    }

    // bloco de erro: a marca já pode estar posta (por uma chamada interna)
    g.b.switch_to_block(erro);
    let um = g.b.ins().iconst(types::I64, 1);
    g.b.ins().store(flags, um, ctx, OFS_ERRO);
    match modo {
        Modo::Funcao { retorno } => {
            let z = g.zero(retorno);
            g.b.ins().return_(&[z]);
        }
        Modo::Regiao => {
            let m = g.b.ins().iconst(types::I32, -1);
            g.b.ins().return_(&[m]);
        }
    }
    g.b.seal_all_blocks();
    let saidas = std::mem::take(&mut g.saidas);
    g.b.finalize(cfg);
    saidas
}

impl Gerador<'_, '_> {
    fn declarar_variaveis(&mut self) {
        let mut vars: BTreeMap<(usize, T), ()> = BTreeMap::new();
        let mut pilha: BTreeMap<(usize, T), ()> = BTreeMap::new();
        for (i, &t) in self.an.entrada.iter().enumerate() {
            if t.guardavel() {
                vars.insert((i, t), ());
            }
        }
        for e in self.an.estados.iter().flatten() {
            for (i, &(t, _)) in e.vars.iter().enumerate() {
                if t.guardavel() {
                    vars.insert((i, t), ());
                }
            }
            for (d, &t) in e.pilha.iter().enumerate() {
                pilha.insert((d, t), ());
            }
        }
        // valores que só aparecem depois de uma instrução (resultado de uma
        // conta guardado logo em seguida já está no estado seguinte)
        for (k, _) in vars {
            let v = self.b.declare_var(tipo_cl(k.1));
            let z = self.zero(k.1);
            self.b.def_var(v, z);
            self.vars.insert(k, v);
        }
        for (k, _) in pilha {
            let v = self.b.declare_var(tipo_cl(k.1));
            let z = self.zero(k.1);
            self.b.def_var(v, z);
            self.pilha.insert(k, v);
        }
    }

    fn zero(&mut self, t: T) -> Value {
        match t {
            T::Real => self.b.ins().f64const(0.0),
            T::Int => self.b.ins().iconst(types::I64, 0),
            _ => self.b.ins().iconst(types::I8, 0),
        }
    }

    /// Desvia para o bloco de erro quando `cond` é verdadeira.
    fn se_erro(&mut self, cond: Value) {
        let segue = self.b.create_block();
        self.b.ins().brif(cond, self.erro, &[], segue, &[]);
        self.b.switch_to_block(segue);
    }

    fn conferir_parada(&mut self) {
        let p = self
            .b
            .ins()
            .load(types::I64, self.flags, self.ctx, OFS_PARADA);
        let f = self.b.ins().uload8(types::I32, self.flags, p, 0);
        self.se_erro(f);
    }

    /// Passa os contadores pendentes desta sequência para as variáveis.
    fn descarregar(&mut self) {
        for k in 0..3 {
            if self.pend[k] != 0 {
                let v = self.b.use_var(self.cont[k]);
                let n = self.b.ins().iadd_imm_s(v, self.pend[k]);
                self.b.def_var(self.cont[k], n);
                self.pend[k] = 0;
            }
        }
    }

    /// Soma os contadores no `ctx` (na volta ou numa saída).
    fn gravar_contadores(&mut self) {
        self.descarregar();
        let ofs = [OFS_PASSOS, OFS_COMPARACOES, OFS_ATRIBUICOES, OFS_CHAMADAS];
        for (k, &o) in ofs.iter().enumerate() {
            let v = self.b.use_var(self.cont[k]);
            let velho = self.b.ins().load(types::I64, self.flags, self.ctx, o);
            let n = self.b.ins().iadd(velho, v);
            self.b.ins().store(self.flags, n, self.ctx, o);
        }
    }

    fn tipo_var(&self, e: &Estado, i: usize) -> T {
        e.vars.get(i).map(|v| v.0).unwrap_or(self.an.entrada[i])
    }

    fn ler_var(&mut self, e: &Estado, i: usize) -> (Value, T) {
        let t = self.tipo_var(e, i);
        let v = self.b.use_var(self.vars[&(i, t)]);
        (v, t)
    }

    fn por_var(&mut self, i: usize, t: T, v: Value) {
        if t.guardavel() {
            let var = self.vars[&(i, t)];
            self.b.def_var(var, v);
        }
    }

    fn ler(&mut self, e: &Estado, d: usize) -> (Value, T) {
        let t = e.pilha[d];
        match t {
            T::Int | T::Real | T::Bool => {
                let v = self.b.use_var(self.pilha[&(d, t)]);
                (v, t)
            }
            _ => (self.b.ins().iconst(types::I8, 0), t),
        }
    }

    fn por(&mut self, d: usize, t: T, v: Value) {
        if let Some(&var) = self.pilha.get(&(d, t)) {
            self.b.def_var(var, v);
        }
    }

    fn real(&mut self, v: Value, t: T) -> Value {
        if t == T::Int {
            self.b.ins().fcvt_from_sint(types::F64, v)
        } else {
            v
        }
    }

    fn saida(&mut self, ip: usize, e: &Estado) {
        let buf = self.buf.expect("saída fora de uma região");
        self.gravar_contadores();
        let mut vars = Vec::new();
        for i in 0..self.nvars {
            let (t, sujo) = e
                .vars
                .get(i)
                .copied()
                .unwrap_or((self.an.entrada[i], false));
            if !sujo {
                continue;
            }
            vars.push((i, t));
            if matches!(t, T::Int | T::Real | T::Bool) {
                let (v, _) = self.ler_var(e, i);
                self.b.ins().store(self.flags, v, buf, (8 * i) as i32);
            }
        }
        for d in 0..e.pilha.len() {
            let t = e.pilha[d];
            if matches!(t, T::Int | T::Real | T::Bool) {
                let (v, _) = self.ler(e, d);
                self.b
                    .ins()
                    .store(self.flags, v, buf, (8 * (self.nvars + d)) as i32);
            }
        }
        let k = self.saidas.len() as i64;
        self.saidas.push(Saida {
            ip,
            vars,
            pilha: e.pilha.clone(),
        });
        let r = self.b.ins().iconst(types::I32, k);
        self.b.ins().return_(&[r]);
    }

    fn salto(&mut self, ip: usize, d: usize) {
        if d <= ip {
            self.conferir_parada();
        }
    }

    /// Emite uma instrução. Devolve se o bloco continua aberto.
    fn instrucao(&mut self, ip: usize, e: &Estado) -> bool {
        let op = self.proto.codigo[ip];
        let (p, c, a) = custo(&op);
        self.pend[0] += p as i64;
        self.pend[1] += c as i64;
        self.pend[2] += a as i64;
        let h = e.pilha.len();
        let prox = ip + 1;
        match op {
            Op::Const(k) => {
                let v = match self.proto.constantes[k as usize] {
                    Constante::Inteiro(n) => (self.b.ins().iconst(types::I64, n), T::Int),
                    Constante::Real(x) => (self.b.ins().f64const(x), T::Real),
                    _ => unreachable!(),
                };
                self.por(h, v.1, v.0);
            }
            Op::Verdadeiro | Op::Falso => {
                let v = self
                    .b
                    .ins()
                    .iconst(types::I8, (op == Op::Verdadeiro) as i64);
                self.por(h, T::Bool, v);
            }
            Op::Nulo => {}
            Op::CarregaLocal(i) => {
                let (v, t) = self.ler_var(e, i as usize);
                self.por(h, t, v);
            }
            Op::GuardaLocal(i) => {
                let (v, t) = self.ler(e, h - 1);
                self.por_var(i as usize, t, v);
            }
            Op::CarregaGlobal(g) => {
                if let T::Func(_) = self.an.estados[prox]
                    .as_ref()
                    .map(|s| s.pilha[h])
                    .unwrap_or(T::Indef)
                {
                    // a função fica só como marca na pilha
                } else {
                    let i = self.indice_global(g);
                    let (v, t) = self.ler_var(e, i);
                    self.por(h, t, v);
                }
            }
            Op::GuardaGlobal(g) => {
                let (v, t) = self.ler(e, h - 1);
                let i = self.indice_global(g);
                self.por_var(i, t, v);
            }
            Op::Pop => {}
            Op::Dup => {
                let (v, t) = self.ler(e, h - 1);
                self.por(h, t, v);
            }
            Op::Soma | Op::Sub | Op::Mul => {
                let (x, tx) = self.ler(e, h - 2);
                let (y, ty) = self.ler(e, h - 1);
                if (tx, ty) == (T::Int, T::Int) {
                    let (r, estouro) = match op {
                        Op::Soma => self.b.ins().sadd_overflow(x, y),
                        Op::Sub => self.b.ins().ssub_overflow(x, y),
                        _ => self.b.ins().smul_overflow(x, y),
                    };
                    self.se_erro(estouro);
                    self.por(h - 2, T::Int, r);
                } else {
                    let x = self.real(x, tx);
                    let y = self.real(y, ty);
                    let r = match op {
                        Op::Soma => self.b.ins().fadd(x, y),
                        Op::Sub => self.b.ins().fsub(x, y),
                        _ => self.b.ins().fmul(x, y),
                    };
                    self.por(h - 2, T::Real, r);
                }
            }
            Op::Div => {
                let (x, tx) = self.ler(e, h - 2);
                let (y, ty) = self.ler(e, h - 1);
                let x = self.real(x, tx);
                let y = self.real(y, ty);
                let z = self.b.ins().f64const(0.0);
                let ezero = self.b.ins().fcmp(FloatCC::Equal, y, z);
                self.se_erro(ezero);
                let r = self.b.ins().fdiv(x, y);
                self.por(h - 2, T::Real, r);
            }
            Op::DivInt | Op::Resto => {
                let (x, _) = self.ler(e, h - 2);
                let (y, _) = self.ler(e, h - 1);
                let ezero = self.b.ins().icmp_imm_s(IntCC::Equal, y, 0);
                self.se_erro(ezero);
                let menos1 = self.b.ins().icmp_imm_s(IntCC::Equal, y, -1);
                let r = if op == Op::DivInt {
                    let minimo = self.b.ins().icmp_imm_s(IntCC::Equal, x, i64::MIN);
                    let estouro = self.b.ins().band(minimo, menos1);
                    self.se_erro(estouro);
                    self.b.ins().sdiv(x, y)
                } else {
                    let um = self.b.ins().iconst(types::I64, 1);
                    let d = self.b.ins().select(menos1, um, y);
                    self.b.ins().srem(x, d)
                };
                self.por(h - 2, T::Int, r);
            }
            Op::BitE | Op::BitOu | Op::BitXou => {
                let (x, _) = self.ler(e, h - 2);
                let (y, _) = self.ler(e, h - 1);
                let r = match op {
                    Op::BitE => self.b.ins().band(x, y),
                    Op::BitOu => self.b.ins().bor(x, y),
                    _ => self.b.ins().bxor(x, y),
                };
                self.por(h - 2, T::Int, r);
            }
            Op::Neg => {
                let (x, t) = self.ler(e, h - 1);
                let r = if t == T::Int {
                    let minimo = self.b.ins().icmp_imm_s(IntCC::Equal, x, i64::MIN);
                    self.se_erro(minimo);
                    self.b.ins().ineg(x)
                } else {
                    self.b.ins().fneg(x)
                };
                self.por(h - 1, t, r);
            }
            Op::Nao => {
                let (x, _) = self.ler(e, h - 1);
                let r = self.b.ins().bxor_imm_u(x, 1);
                self.por(h - 1, T::Bool, r);
            }
            Op::Igual | Op::Diferente => {
                let (x, tx) = self.ler(e, h - 2);
                let (y, ty) = self.ler(e, h - 1);
                let igual = op == Op::Igual;
                let r = if (tx == T::Int && ty == T::Int) || (tx == T::Bool && ty == T::Bool) {
                    let cc = if igual { IntCC::Equal } else { IntCC::NotEqual };
                    self.b.ins().icmp(cc, x, y)
                } else {
                    let x = self.real(x, tx);
                    let y = self.real(y, ty);
                    let cc = if igual {
                        FloatCC::Equal
                    } else {
                        FloatCC::NotEqual
                    };
                    self.b.ins().fcmp(cc, x, y)
                };
                self.por(h - 2, T::Bool, r);
            }
            Op::Menor | Op::MenorIgual | Op::Maior | Op::MaiorIgual => {
                let (x, tx) = self.ler(e, h - 2);
                let (y, ty) = self.ler(e, h - 1);
                let r = if (tx, ty) == (T::Int, T::Int) {
                    let cc = match op {
                        Op::Menor => IntCC::SignedLessThan,
                        Op::MenorIgual => IntCC::SignedLessThanOrEqual,
                        Op::Maior => IntCC::SignedGreaterThan,
                        _ => IntCC::SignedGreaterThanOrEqual,
                    };
                    self.b.ins().icmp(cc, x, y)
                } else {
                    let x = self.real(x, tx);
                    let y = self.real(y, ty);
                    let cc = match op {
                        Op::Menor => FloatCC::LessThan,
                        Op::MenorIgual => FloatCC::LessThanOrEqual,
                        Op::Maior => FloatCC::GreaterThan,
                        _ => FloatCC::GreaterThanOrEqual,
                    };
                    self.b.ins().fcmp(cc, x, y)
                };
                self.por(h - 2, T::Bool, r);
            }
            Op::Pulo(d) => {
                let d = d as usize;
                self.salto(ip, d);
                self.descarregar();
                let bl = self.blocos[&d];
                self.b.ins().jump(bl, &[]);
                return false;
            }
            Op::PuloSeFalso(d)
            | Op::PuloSeVerdadeiro(d)
            | Op::PuloSeFalsoMantem(d)
            | Op::PuloSeVerdadeiroMantem(d) => {
                let d = d as usize;
                let (cond, _) = self.ler(e, h - 1);
                self.salto(ip, d);
                self.descarregar();
                let (bd, bp) = (self.blocos[&d], self.blocos[&prox]);
                if matches!(op, Op::PuloSeFalso(_) | Op::PuloSeFalsoMantem(_)) {
                    self.b.ins().brif(cond, bp, &[], bd, &[]);
                } else {
                    self.b.ins().brif(cond, bd, &[], bp, &[]);
                }
                return false;
            }
            Op::Chama(n) => {
                let n = n as usize;
                let (_, _, r) = self.an.chamadas[&ip].clone();
                let mut args = vec![self.ctx];
                for d in h - n..h {
                    let (v, _) = self.ler(e, d);
                    args.push(v);
                }
                let f = self.chamadas[&ip];
                let inst = self.b.ins().call(f, &args);
                let res = self.b.inst_results(inst)[0];
                let marca = self
                    .b
                    .ins()
                    .load(types::I64, self.flags, self.ctx, OFS_ERRO);
                self.se_erro(marca);
                self.por(h - n - 1, r, res);
            }
            Op::Retorna | Op::RetornaNulo => {
                let Modo::Funcao { retorno } = self.modo else {
                    unreachable!()
                };
                let v = if op == Op::Retorna && matches!(retorno, T::Int | T::Real | T::Bool) {
                    self.ler(e, h - 1).0
                } else {
                    self.zero(retorno)
                };
                self.gravar_contadores();
                let prof = self.prof.expect("função sem profundidade");
                self.b.ins().store(self.flags, prof, self.ctx, OFS_PROF);
                self.b.ins().return_(&[v]);
                return false;
            }
            Op::SePadrao(_, d) => {
                let d = d as usize;
                self.salto(ip, d);
                self.descarregar();
                let bl = self.blocos[&d];
                self.b.ins().jump(bl, &[]);
                return false;
            }
            Op::ParaInicio(s, _) => {
                let (passo, _) = self.ler_var(e, s as usize + 2);
                let zero = self.b.ins().icmp_imm_s(IntCC::Equal, passo, 0);
                self.se_erro(zero);
            }
            Op::ParaTesta(s, d) => {
                let s = s as usize;
                let d = d as usize;
                let (c, _) = self.ler_var(e, s);
                let (f, _) = self.ler_var(e, s + 1);
                let (p, _) = self.ler_var(e, s + 2);
                let maior = self.b.ins().icmp(IntCC::SignedGreaterThan, c, f);
                let menor = self.b.ins().icmp(IntCC::SignedLessThan, c, f);
                let positivo = self.b.ins().icmp_imm_s(IntCC::SignedGreaterThan, p, 0);
                let acabou = self.b.ins().select(positivo, maior, menor);
                self.salto(ip, d);
                self.descarregar();
                let (bd, bp) = (self.blocos[&d], self.blocos[&prox]);
                self.b.ins().brif(acabou, bd, &[], bp, &[]);
                return false;
            }
            Op::ParaIncr(s) => {
                let s = s as usize;
                let (c, _) = self.ler_var(e, s);
                let (p, _) = self.ler_var(e, s + 2);
                let (r, estouro) = self.b.ins().sadd_overflow(c, p);
                self.se_erro(estouro);
                self.por_var(s, T::Int, r);
            }
            Op::ParaReal => {
                let (x, t) = self.ler(e, h - 1);
                if t == T::Int {
                    let r = self.b.ins().fcvt_from_sint(types::F64, x);
                    self.por(h - 1, T::Real, r);
                }
            }
            _ => unreachable!("instrução sem código nativo: {op:?}"),
        }
        true
    }

    fn indice_global(&self, g: u32) -> usize {
        let k = self
            .an
            .globais
            .iter()
            .position(|&x| x == g)
            .expect("global fora da análise");
        self.nvars - self.an.globais.len() + k
    }
}

/// Gera a porta de entrada de uma função para o Rust:
/// `(ctx, buf) -> 0 ou u32::MAX`, com os argumentos em `buf` e o resultado
/// em `buf[0]`.
pub fn gerar_porta(
    func: &mut Function,
    fbc: &mut FunctionBuilderContext,
    cfg: TargetFrontendConfig,
    args: &[T],
    alvo: FuncRef,
) {
    let mut b = FunctionBuilder::new(func, fbc);
    let entrada = b.create_block();
    b.append_block_params_for_function_params(entrada);
    b.switch_to_block(entrada);
    let ctx = b.block_params(entrada)[0];
    let buf = b.block_params(entrada)[1];
    let flags = MemFlagsData::trusted();
    let mut vals = vec![ctx];
    for (i, &t) in args.iter().enumerate() {
        vals.push(b.ins().load(tipo_cl(t), flags, buf, (8 * i) as i32));
    }
    let inst = b.ins().call(alvo, &vals);
    let r = b.inst_results(inst)[0];
    let marca = b.ins().load(types::I64, flags, ctx, OFS_ERRO);
    let ok = b.create_block();
    let falha = b.create_block();
    b.ins().brif(marca, falha, &[], ok, &[]);
    b.switch_to_block(ok);
    b.ins().store(flags, r, buf, 0);
    let z = b.ins().iconst(types::I32, 0);
    b.ins().return_(&[z]);
    b.switch_to_block(falha);
    let m = b.ins().iconst(types::I32, -1);
    b.ins().return_(&[m]);
    b.seal_all_blocks();
    b.finalize(cfg);
}
