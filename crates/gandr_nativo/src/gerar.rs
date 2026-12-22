//! Geração de código com o Cranelift a partir da análise de tipos.
//!
//! Cada valor da pilha de operandos e cada variável vira uma variável do
//! Cranelift, uma para cada tipo que ela assume; o construtor do Cranelift
//! monta o SSA. Os contadores (passos, comparações, atribuições, chamadas)
//! ficam em registradores e só vão para o [`Ctx`](crate::Ctx) na volta ou
//! numa saída. Numa função, qualquer erro (estouro, divisão por zero,
//! chamadas demais, pedido de parada) marca `ctx.erro` e volta: quem chamou
//! descarta tudo e o interpretador refaz a chamada. Num laço, o erro é uma
//! saída logo antes da instrução que falhou: as variáveis, a pilha e os
//! contadores voltam ao interpretador como estavam ali, e ele executa a
//! instrução e dá o erro. Assim o laço pode escrever em vetores (uma escrita
//! já feita nunca é refeita).

use crate::analise::{custo, Analise, Elem, Estado, T};
use cranelift_codegen::ir::condcodes::{FloatCC, IntCC};
use cranelift_codegen::ir::{
    types, AbiParam, Block, FuncRef, Function, InstBuilder, MemFlagsData, SigRef, Signature,
    StackSlotData, StackSlotKind, Type, Value,
};
use cranelift_codegen::isa::CallConv;
use cranelift_codegen::isa::TargetFrontendConfig;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Variable};
use gandr_bytecode::{Constante, Op, Proto, Txt};
use gandr_diagnosticos::numeros::{Largura, FLOAT_MAXIMO};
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
pub const OFS_ACESSOS: i32 = 64;
pub const OFS_TMP: i32 = 72;
pub const OFS_EVENTOS: i32 = 80;
pub const OFS_TROCAS: i32 = 88;
pub const OFS_ALOCACOES: i32 = 96;
pub const OFS_IDS: i32 = 104;
pub const OFS_PAUSA: i32 = 120;
/// Bit do número de série que pede o campo pela função (a classe do campo é
/// uma enumeração, cujos objetos são variantes).
pub const SEM_ATALHO: u64 = 1 << 63;

/// Posição de cada contador no [`Ctx`](crate::Ctx), na ordem de
/// [`custo`]: passos, comparações, atribuições, chamadas, acessos.
const OFS_CONTADORES: [i32; 5] = [
    OFS_PASSOS,
    OFS_COMPARACOES,
    OFS_ATRIBUICOES,
    OFS_CHAMADAS,
    OFS_ACESSOS,
];

/// Tipo do Cranelift que guarda um valor do tipo `t`.
pub fn tipo_cl(t: T) -> Type {
    match t {
        T::Int => types::I64,
        T::Real => types::F64,
        T::Vet(..)
        | T::Obj(_)
        | T::ObjN(_)
        | T::Mix(_)
        | T::VetObj(..)
        | T::IterVet(_)
        | T::IterObj(_)
        | T::Dic(..)
        | T::VetTxt(_)
        | T::Txt
        | T::Car
        | T::TxtNovo
        | T::IterTxt
        | T::IterCar => types::I64,
        _ => types::I8,
    }
}

/// Variável do código para a variável `i` com tipo `t`: todos os objetos
/// (de qualquer classe) usam a mesma, e todos os iteradores também, para o
/// valor de entrada seguir valendo quando o tipo junta classes no caminho.
fn chave(t: T) -> T {
    if t.objeto() || matches!(t, T::ObjN(_)) {
        T::Obj(u32::MAX)
    } else if t.iterador() {
        T::IterObj(u32::MAX)
    } else {
        t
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
    cont: [Variable; 5],
    pend: [i64; 5],
    /// Instrução em geração e o que ela soma aos contadores (para sair
    /// logo antes dela num erro).
    atual: Option<(usize, [u64; 5])>,
    /// Num laço que grava em vetor, um erro sai logo antes da instrução que
    /// falhou (o interpretador não pode refazer o laço do começo, porque o
    /// vetor já mudou). Sem gravação, o erro desiste do laço inteiro, que
    /// custa menos no caminho quente.
    sai_no_erro: bool,
    /// Para cada variável mista: o tipo da última escrita (0 se não foi
    /// escrita, 1 inteiro, 2 real, 3 lógico) e o valor em 64 bits.
    mistas: HashMap<usize, (Variable, Variable)>,
    conv: CallConv,
    sig_ler: Option<SigRef>,
    sig_guardar: Option<SigRef>,
    sig_campo: Option<SigRef>,
    sig_evento: Option<SigRef>,
    /// `lugar_rapido` sem tipo de elemento procura um objeto, não um texto.
    quer_objeto: bool,
    chamadas: &'a HashMap<usize, Vec<FuncRef>>,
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
    chamadas: &HashMap<usize, Vec<FuncRef>>,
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
        pend: [0; 5],
        atual: None,
        sai_no_erro: matches!(modo, Modo::Regiao)
            && (proto.codigo.iter().enumerate().any(|(ip, op)| {
                matches!(
                    op,
                    Op::GuardaIndice | Op::GuardaNome(_) | Op::IterProximo(..) | Op::IterInicio(_)
                ) && an.estados[ip].is_some()
            }) || !an.adicoes.is_empty()
                || an.textos_novos
                || an.efeitos),
        mistas: HashMap::new(),
        conv: cfg.default_call_conv,
        sig_ler: None,
        sig_guardar: None,
        sig_campo: None,
        sig_evento: None,
        quer_objeto: false,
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
            if an.escreve {
                g.rust(crate::celulas_abrir as *const () as usize, &[], None, &[]);
            }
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
                if t.guardavel() || matches!(t, T::Obj(_) | T::ObjN(_) | T::Vet(..)) {
                    let var = g.vars[&(i, chave(t))];
                    g.b.def_var(var, v);
                }
            }
        }
        Modo::Regiao => {
            let buf = params[1];
            g.buf = Some(buf);
            for i in 0..g.nvars {
                let t = an.entrada[i];
                if matches!(
                    t,
                    T::Int
                        | T::Real
                        | T::Bool
                        | T::Vet(..)
                        | T::VetObj(..)
                        | T::Dic(..)
                        | T::VetTxt(_)
                        | T::Txt
                        | T::Car
                ) || t.objeto()
                    || t.iterador()
                {
                    let v = g.b.ins().load(tipo_cl(t), flags, buf, (8 * i) as i32);
                    let var = g.vars[&(i, chave(t))];
                    g.b.def_var(var, v);
                }
            }
        }
    }
    let alvo = g.blocos[&inicio];
    g.b.ins().jump(alvo, &[]);

    let mut aberto = false;
    // depois de uma saída, as posições seguintes até o próximo bloco só
    // seriam alcançadas passando pela saída: não viram código
    let mut depois_de_saida = false;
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
        debug_assert!(aberto || depois_de_saida, "posição {ip} sem bloco");
        if !aberto {
            continue;
        }
        depois_de_saida = false;
        if an.desistencias.contains(&ip) {
            // sem tradução: a função desiste e o interpretador refaz
            g.b.ins().jump(g.erro, &[]);
            aberto = false;
            depois_de_saida = true;
            continue;
        }
        if an.saidas.contains(&ip) {
            g.saida(ip, est);
            aberto = false;
            depois_de_saida = true;
            continue;
        }
        aberto = g.instrucao(ip, est);
    }

    // bloco de erro: a marca já pode estar posta (por uma chamada interna
    // ou por uma leitura de campo, que deixa o bit 2)
    g.b.switch_to_block(erro);
    let marca = g.b.ins().load(types::I64, flags, ctx, OFS_ERRO);
    let marca = g.b.ins().bor_imm_u(marca, 1);
    g.b.ins().store(flags, marca, ctx, OFS_ERRO);
    match modo {
        Modo::Funcao { retorno } => {
            if an.escreve {
                let um = g.b.ins().iconst(types::I64, 1);
                g.rust(
                    crate::celulas_fechar as *const () as usize,
                    &[types::I64],
                    None,
                    &[um],
                );
            }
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
            if t.legivel() || t.iterador() {
                vars.insert((i, chave(t)), ());
            }
        }
        for e in self.an.estados.iter().flatten() {
            for (i, &(t, _)) in e.vars.iter().enumerate() {
                if t.legivel() || t.iterador() {
                    vars.insert((i, chave(t)), ());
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
        for &i in &self.an.mistas {
            let tag = self.b.declare_var(types::I8);
            let z = self.b.ins().iconst(types::I8, 0);
            self.b.def_var(tag, z);
            let bits = self.b.declare_var(types::I64);
            let z = self.b.ins().iconst(types::I64, 0);
            self.b.def_var(bits, z);
            self.mistas.insert(i, (tag, bits));
        }
    }

    fn zero(&mut self, t: T) -> Value {
        match t {
            T::Real => self.b.ins().f64const(0.0),
            T::Bool | T::Nulo | T::Func(_) | T::Classe(_) | T::Indef => {
                self.b.ins().iconst(types::I8, 0)
            }
            _ => self.b.ins().iconst(types::I64, 0),
        }
    }

    /// O endereço do valor da captura usada em `ip`, depois de conferir que
    /// ele ainda tem o tipo de quando o código foi gerado (se não tem, a
    /// função falha como numa leitura de campo, com o bit 2).
    fn captura_conferida(&mut self, ip: usize) -> (T, Value) {
        let (t, end, etiqueta) = self.an.capturas[&ip];
        let end = self.b.ins().iconst(types::I64, end as i64);
        let tag = self.b.ins().load(types::I8, self.flags, end, 0);
        let mudou = self
            .b
            .ins()
            .icmp_imm_u(IntCC::NotEqual, tag, etiqueta as i64);
        let falha = self.b.create_block();
        let segue = self.b.create_block();
        self.b.ins().brif(mudou, falha, &[], segue, &[]);
        self.b.switch_to_block(falha);
        let marca = self
            .b
            .ins()
            .load(types::I64, self.flags, self.ctx, OFS_ERRO);
        let marca = self.b.ins().bor_imm_u(marca, 2);
        self.b.ins().store(self.flags, marca, self.ctx, OFS_ERRO);
        self.b.ins().jump(self.erro, &[]);
        self.b.switch_to_block(segue);
        (t, end)
    }

    /// Quando `cond` é verdadeira: numa função, desvia para o bloco de erro;
    /// num laço, sai logo antes da instrução em geração.
    fn se_erro(&mut self, cond: Value) {
        let segue = self.b.create_block();
        if self.sai_no_erro && self.atual.is_some() {
            let falha = self.b.create_block();
            self.b.ins().brif(cond, falha, &[], segue, &[]);
            self.b.switch_to_block(falha);
            self.sair_antes();
        } else {
            self.b.ins().brif(cond, self.erro, &[], segue, &[]);
        }
        self.b.switch_to_block(segue);
    }

    /// Fecha o bloco atual com uma saída para a instrução em geração, como
    /// se ela ainda não tivesse começado (sem os contadores dela).
    fn sair_antes(&mut self) {
        let (ip, c) = self
            .atual
            .expect("saída antes de uma instrução fora de uma");
        let pend = self.pend;
        for (p, c) in self.pend.iter_mut().zip(c) {
            *p -= c as i64;
        }
        let e = self.an.estados[ip].clone().expect("instrução sem estado");
        self.saida(ip, &e);
        self.pend = pend;
    }

    /// Chama uma função de [`crate`] que lê ou escreve um elemento de vetor
    /// (devolve um `u32`: zero se não deu).
    fn ajudante(&mut self, ler: bool, args: &[Value]) -> Value {
        let sig = match (ler, self.sig_ler, self.sig_guardar) {
            (true, Some(s), _) | (false, _, Some(s)) => s,
            _ => {
                let mut s = Signature::new(self.conv);
                for _ in 0..3 {
                    s.params.push(AbiParam::new(types::I64));
                }
                s.params.push(AbiParam::new(types::I32));
                s.returns.push(AbiParam::new(types::I32));
                let r = self.b.import_signature(s);
                if ler {
                    self.sig_ler = Some(r);
                } else {
                    self.sig_guardar = Some(r);
                }
                r
            }
        };
        let f = if ler {
            crate::ler_elemento as *const () as usize
        } else {
            crate::guardar_elemento as *const () as usize
        };
        let fp = self.b.ins().iconst(types::I64, f as i64);
        let inst = self.b.ins().call_indirect(sig, fp, args);
        self.b.inst_results(inst)[0]
    }

    /// Endereço do elemento `k` de um `Vec<Valor>` em `vec` (pulando `ini`
    /// casas, se houver) quando a posição existe e o valor tem a etiqueta do
    /// tipo `el`; senão desvia para `lento`.
    /// Os bits (64) de um inteiro, real ou lógico.
    fn bits(&mut self, v: Value, t: T) -> Value {
        match t {
            T::Real => self.b.ins().bitcast(types::I64, MemFlagsData::new(), v),
            T::Bool => self.b.ins().uextend(types::I64, v),
            _ => v,
        }
    }

    /// `d[k]` (ou `d.obter(k, padrao)`) pelo [`crate::dic_ler`]; quando não
    /// dá, sai antes da instrução.
    fn dic_ler(
        &mut self,
        dic: Value,
        k: Value,
        tk: T,
        el: Elem,
        padrao: Value,
        tem: bool,
    ) -> Value {
        let tc = self.b.ins().iconst(types::I32, (tk == T::Txt) as i64);
        let te = self.b.ins().iconst(types::I32, el as i64);
        let tp = self.b.ins().iconst(types::I32, tem as i64);
        let ok = self.rust(
            crate::dic_ler as *const () as usize,
            &[
                types::I64,
                types::I64,
                types::I64,
                types::I32,
                types::I32,
                types::I64,
                types::I32,
            ],
            Some(types::I32),
            &[self.ctx, dic, k, tc, te, padrao, tp],
        );
        let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
        self.se_erro(falhou);
        let bits = self.b.ins().load(types::I64, self.flags, self.ctx, OFS_TMP);
        match el {
            Elem::Int => bits,
            Elem::Real => self.b.ins().bitcast(types::F64, MemFlagsData::new(), bits),
            Elem::Bool => self.b.ins().ireduce(types::I8, bits),
        }
    }

    fn lugar_rapido(
        &mut self,
        vec: Value,
        ini: Option<Value>,
        k: Value,
        el: Option<Elem>,
        lento: Block,
    ) -> Value {
        let d = crate::disposicao();
        let fl = MemFlagsData::trusted();
        let len = self.b.ins().load(types::I64, fl, vec, d.vec_len);
        let (idx, lim) = match ini {
            Some(ini) => (self.b.ins().iadd(k, ini), self.b.ins().isub(len, ini)),
            None => (k, len),
        };
        let fora = self.b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, k, lim);
        let segue = self.b.create_block();
        self.b.ins().brif(fora, lento, &[], segue, &[]);
        self.b.switch_to_block(segue);
        let dados = self.b.ins().load(types::I64, fl, vec, d.vec_ptr);
        let desl = self.b.ins().ishl_imm_u(idx, 4);
        let lugar = self.b.ins().iadd(dados, desl);
        let etq = self.b.ins().load(types::I8, fl, lugar, 0);
        let quer = match el {
            Some(Elem::Int) => d.etiqueta_int,
            Some(Elem::Real) => d.etiqueta_real,
            Some(Elem::Bool) => d.etiqueta_bool,
            None if self.quer_objeto => d.etiqueta_obj,
            None => d.etiqueta_txt,
        };
        let outro = self.b.ins().icmp_imm_u(IntCC::NotEqual, etq, quer as i64);
        let certo = self.b.create_block();
        self.b.ins().brif(outro, lento, &[], certo, &[]);
        self.b.switch_to_block(certo);
        lugar
    }

    /// Bits do valor no endereço `lugar` (já conferido como do tipo `el`).
    fn ler_lugar(&mut self, lugar: Value, el: Elem) -> Value {
        let fl = MemFlagsData::trusted();
        match el {
            Elem::Bool => {
                let b = self.b.ins().load(types::I8, fl, lugar, 1);
                self.b.ins().uextend(types::I64, b)
            }
            _ => self.b.ins().load(types::I64, fl, lugar, 8),
        }
    }

    fn guardar_lugar(&mut self, lugar: Value, el: Elem, bits: Value) {
        let fl = MemFlagsData::trusted();
        match el {
            Elem::Bool => {
                let b = self.b.ins().ireduce(types::I8, bits);
                self.b.ins().store(fl, b, lugar, 1);
            }
            _ => {
                self.b.ins().store(fl, bits, lugar, 8);
            }
        }
    }

    /// Lê o campo `k` do objeto `obj` com [`crate::ler_campo`], que confere o
    /// tipo; num tipo diferente a função desiste (bit 2 da marca de erro).
    fn ler_campo(&mut self, obj: Value, k: u32, t: T, serial: u64) -> Value {
        let el = match t {
            T::Int => Some(Elem::Int),
            T::Real => Some(Elem::Real),
            T::Bool => Some(Elem::Bool),
            _ => None,
        };
        // números e lógicos: direto da memória, e pela função só se o campo
        // não tiver o tipo esperado
        let fim = el.map(|el| {
            let fim = self.b.create_block();
            self.b.append_block_param(fim, types::I64);
            let lento = self.b.create_block();
            let d = crate::disposicao();
            let vec = self.b.ins().iadd_imm_s(obj, d.obj_campos as i64);
            let k = self.b.ins().iconst(types::I64, k as i64);
            let lugar = self.lugar_rapido(vec, None, k, Some(el), lento);
            let bits = self.ler_lugar(lugar, el);
            self.b.ins().jump(fim, &[bits.into()]);
            self.b.switch_to_block(lento);
            fim
        });
        // objeto: direto da memória quando a classe confere (o número de
        // série de quem não é variante de enumeração)
        let fim = match (fim, t) {
            (None, T::Obj(_)) if serial & SEM_ATALHO == 0 => {
                let fim = self.b.create_block();
                self.b.append_block_param(fim, types::I64);
                let lento = self.b.create_block();
                let d = crate::disposicao();
                let fl = MemFlagsData::trusted();
                let vec = self.b.ins().iadd_imm_s(obj, d.obj_campos as i64);
                let kk = self.b.ins().iconst(types::I64, k as i64);
                self.quer_objeto = true;
                let lugar = self.lugar_rapido(vec, None, kk, None, lento);
                self.quer_objeto = false;
                let rc = self.b.ins().load(types::I64, fl, lugar, 8);
                let o = self.b.ins().iadd_imm_s(rc, d.rc_valor as i64);
                let cl = self.b.ins().load(types::I64, fl, o, d.obj_classe);
                let s = self.b.ins().load(types::I64, fl, cl, d.classe_serial);
                let outra = self.b.ins().icmp_imm_u(IntCC::NotEqual, s, serial as i64);
                let certo = self.b.create_block();
                self.b.ins().brif(outra, lento, &[], certo, &[]);
                self.b.switch_to_block(certo);
                self.b.ins().jump(fim, &[o.into()]);
                self.b.switch_to_block(lento);
                Some(fim)
            }
            (f, _) => f,
        };
        let bits = self.ler_campo_lento(obj, k, t, serial & !SEM_ATALHO);
        let bits = match fim {
            Some(fim) => {
                self.b.ins().jump(fim, &[bits.into()]);
                self.b.switch_to_block(fim);
                self.b.block_params(fim)[0]
            }
            None => bits,
        };
        match t {
            T::Real => self.b.ins().bitcast(types::F64, MemFlagsData::new(), bits),
            T::Bool => self.b.ins().ireduce(types::I8, bits),
            _ => bits,
        }
    }

    fn ler_campo_lento(&mut self, obj: Value, k: u32, t: T, serial: u64) -> Value {
        let sig = match self.sig_campo {
            Some(s) => s,
            None => {
                let mut s = Signature::new(self.conv);
                for _ in 0..3 {
                    s.params.push(AbiParam::new(types::I64));
                }
                s.params.push(AbiParam::new(types::I32));
                s.params.push(AbiParam::new(types::I64));
                s.returns.push(AbiParam::new(types::I32));
                let r = self.b.import_signature(s);
                self.sig_campo = Some(r);
                r
            }
        };
        let tipo = match t {
            T::Int => 0,
            T::Real => 1,
            T::Bool => 2,
            T::Vet(..) => 4,
            T::Txt => 5,
            T::Nulo => 6,
            T::ObjN(_) => 7,
            _ => 3,
        };
        let fp = self
            .b
            .ins()
            .iconst(types::I64, crate::ler_campo as *const () as usize as i64);
        let k = self.b.ins().iconst(types::I64, k as i64);
        let tipo = self.b.ins().iconst(types::I32, tipo);
        let serial = self.b.ins().iconst(types::I64, serial as i64);
        let inst = self
            .b
            .ins()
            .call_indirect(sig, fp, &[self.ctx, obj, k, tipo, serial]);
        let ok = self.b.inst_results(inst)[0];
        let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
        self.se_erro(falhou);
        self.b.ins().load(types::I64, self.flags, self.ctx, OFS_TMP)
    }

    /// Anota, para o coletor, o objeto que saiu de uma variável: quem já
    /// está na lista de candidatos só conta (sem chamar a função).
    fn anotar(&mut self, obj: Value) {
        let d = crate::disposicao();
        let fl = MemFlagsData::trusted();
        let marca = self.b.ins().load(types::I8, fl, obj, d.obj_na_lista);
        let lento = self.b.create_block();
        let conta = self.b.create_block();
        let fim = self.b.create_block();
        self.b.ins().brif(marca, conta, &[], lento, &[]);
        self.b.switch_to_block(conta);
        let n = self
            .b
            .ins()
            .load(types::I64, self.flags, self.ctx, OFS_EVENTOS);
        let n = self.b.ins().iadd_imm_s(n, 1);
        self.b.ins().store(self.flags, n, self.ctx, OFS_EVENTOS);
        self.b.ins().jump(fim, &[]);
        self.b.switch_to_block(lento);
        self.rust(
            crate::anotar_solto as *const () as usize,
            &[types::I64; 2],
            None,
            &[self.ctx, obj],
        );
        self.b.ins().jump(fim, &[]);
        self.b.switch_to_block(fim);
    }

    /// Anota, para o coletor, os objetos passados a uma função que voltou:
    /// no interpretador, o quadro dela os solta na volta.
    fn eventos(&mut self, e: &Estado, de: usize, ate: usize) {
        for d in de..ate {
            if !e.pilha[d].objeto() {
                continue;
            }
            let sig = match self.sig_evento {
                Some(s) => s,
                None => {
                    let mut s = Signature::new(self.conv);
                    s.params.push(AbiParam::new(types::I64));
                    s.params.push(AbiParam::new(types::I64));
                    let r = self.b.import_signature(s);
                    self.sig_evento = Some(r);
                    r
                }
            };
            let (obj, _) = self.ler(e, d);
            let fp = self
                .b
                .ins()
                .iconst(types::I64, crate::anotar_solto as *const () as usize as i64);
            self.b.ins().call_indirect(sig, fp, &[self.ctx, obj]);
        }
    }

    /// Chama uma função de [`crate`] pelo endereço, com parâmetros e
    /// resultado destes tipos.
    fn rust(&mut self, f: usize, params: &[Type], ret: Option<Type>, args: &[Value]) -> Value {
        let mut s = Signature::new(self.conv);
        for &p in params {
            s.params.push(AbiParam::new(p));
        }
        if let Some(r) = ret {
            s.returns.push(AbiParam::new(r));
        }
        let sig = self.b.import_signature(s);
        let fp = self.b.ins().iconst(types::I64, f as i64);
        let inst = self.b.ins().call_indirect(sig, fp, args);
        match ret {
            Some(_) => self.b.inst_results(inst)[0],
            None => fp,
        }
    }

    /// Chama uma função compilada. Num laço que não refaz do começo, se ela
    /// desistir, desfaz o que ela somou no `ctx` e sai antes da instrução.
    /// `tipos` são os dos argumentos depois do `ctx`: os vetores que a
    /// função recebe abrem um marco de escritas (ver [`crate::escritas_abrir`]).
    fn chamar_salvo(&mut self, f: FuncRef, args: &[Value], tipos: &[T]) -> Value {
        const OFS: [i32; 10] = [
            OFS_PASSOS,
            OFS_COMPARACOES,
            OFS_ATRIBUICOES,
            OFS_CHAMADAS,
            OFS_ACESSOS,
            OFS_PROF,
            OFS_TROCAS,
            OFS_ALOCACOES,
            OFS_IDS,
            OFS_EVENTOS,
        ];
        let salvo: Option<Vec<Value>> = self.sai_no_erro.then(|| {
            let mut v: Vec<Value> = OFS
                .iter()
                .map(|&o| self.b.ins().load(types::I64, self.flags, self.ctx, o))
                .collect();
            let n = self.rust(
                crate::quantos_soltos as *const () as usize,
                &[types::I64],
                Some(types::I64),
                &[self.ctx],
            );
            v.push(n);
            v
        });
        // de um laço, a chamada abre um marco de escritas (a função pode mudar
        // os vetores que recebe e os dos campos dos objetos que recebe)
        let regiao = !matches!(self.modo, Modo::Funcao { .. });
        let com_efeito = self
            .atual
            .is_some_and(|(ip, _)| self.an.chamadas_com_efeito.contains(&ip));
        let vets: Vec<Value> = if !regiao {
            Vec::new()
        } else {
            args[1..]
                .iter()
                .zip(tipos)
                .filter(|(_, t)| matches!(t, T::Vet(..)))
                .map(|(&v, _)| v)
                .collect()
        };
        let marco = regiao && (com_efeito || !vets.is_empty());
        if marco {
            self.rust(crate::escritas_abrir as *const () as usize, &[], None, &[]);
            for v in vets.iter().copied() {
                self.rust(
                    crate::escritas_vetor as *const () as usize,
                    &[types::I64],
                    None,
                    &[v],
                );
            }
        }
        let inst = self.b.ins().call(f, args);
        let res = self.b.inst_results(inst)[0];
        let marca = self
            .b
            .ins()
            .load(types::I64, self.flags, self.ctx, OFS_ERRO);
        if marco {
            self.rust(
                crate::escritas_fechar as *const () as usize,
                &[types::I64],
                None,
                &[marca],
            );
        }
        match salvo {
            Some(salvo) => {
                let segue = self.b.create_block();
                let falha = self.b.create_block();
                self.b.ins().brif(marca, falha, &[], segue, &[]);
                self.b.switch_to_block(falha);
                for (&v, &o) in salvo.iter().zip(&OFS[..9]) {
                    self.b.ins().store(self.flags, v, self.ctx, o);
                }
                let z = self.b.ins().iconst(types::I64, 0);
                self.b.ins().store(self.flags, z, self.ctx, OFS_ERRO);
                self.rust(
                    crate::voltar_eventos as *const () as usize,
                    &[types::I64; 3],
                    None,
                    &[self.ctx, salvo[9], salvo[10]],
                );
                self.sair_antes();
                self.b.switch_to_block(segue);
            }
            None => self.se_erro(marca),
        }
        res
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
        for k in 0..5 {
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
        for (k, &o) in OFS_CONTADORES.iter().enumerate() {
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
        let v = self.b.use_var(self.vars[&(i, chave(t))]);
        (v, t)
    }

    fn por_var(&mut self, i: usize, t: T, v: Value) {
        // sem a variável declarada, nenhum estado a lê com esse tipo (ela
        // vira Indef logo depois, ao juntar caminhos): só o tipo e os bits
        // de uma mista importam
        let guarda =
            t.guardavel() || t.objeto() || t.iterador() || t == T::Txt || matches!(t, T::ObjN(_));
        if let (true, Some(&var)) = (guarda, self.vars.get(&(i, chave(t)))) {
            self.b.def_var(var, v);
        }
        if let Some(&(tag, bits)) = self.mistas.get(&i) {
            let (codigo, b) = match t {
                T::Int => (1, v),
                T::Real => (2, self.b.ins().bitcast(types::I64, MemFlagsData::new(), v)),
                _ => (3, self.b.ins().uextend(types::I64, v)),
            };
            let c = self.b.ins().iconst(types::I8, codigo);
            self.b.def_var(tag, c);
            self.b.def_var(bits, b);
        }
    }

    fn ler(&mut self, e: &Estado, d: usize) -> (Value, T) {
        let t = e.pilha[d];
        match t {
            T::Int
            | T::Real
            | T::Bool
            | T::Vet(..)
            | T::Obj(_)
            | T::ObjN(_)
            | T::Mix(_)
            | T::VetObj(..)
            | T::Dic(..)
            | T::VetTxt(_)
            | T::Txt
            | T::TxtNovo
            | T::Car => {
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

    /// O objeto na pilha em `d`; se ele pode ser nulo, confere antes (nulo:
    /// a função desiste e o interpretador dá o erro).
    fn objeto_nao_nulo(&mut self, e: &Estado, d: usize) -> Value {
        let (v, t) = self.ler(e, d);
        if matches!(t, T::ObjN(_)) {
            let nulo = self.b.ins().icmp_imm_u(IntCC::Equal, v, 0);
            self.se_erro(nulo);
        }
        v
    }

    /// Um valor para as funções de [`crate::valor_com_tipo`]: o tipo e os bits.
    fn com_tipo(&mut self, v: Value, t: T) -> (i64, Value) {
        match t {
            T::Int => (0, v),
            T::Real => (1, self.b.ins().bitcast(types::I64, MemFlagsData::new(), v)),
            T::Bool => (2, self.b.ins().uextend(types::I64, v)),
            T::Obj(_) | T::ObjN(_) => (3, v),
            _ => (4, self.b.ins().iconst(types::I64, 0)),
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
            if matches!(t, T::Int | T::Real | T::Bool | T::Txt | T::Car)
                || t.objeto()
                || t.iterador()
            {
                let (v, _) = self.ler_var(e, i);
                self.b.ins().store(self.flags, v, buf, (8 * i) as i32);
            } else if let (T::Indef, Some(&(tag, bits))) = (t, self.mistas.get(&i)) {
                let v = self.b.use_var(bits);
                self.b.ins().store(self.flags, v, buf, (8 * i) as i32);
                let tg = self.b.use_var(tag);
                let tg = self.b.ins().uextend(types::I64, tg);
                let pos = self.nvars + self.an.altura + 1 + i;
                self.b.ins().store(self.flags, tg, buf, (8 * pos) as i32);
            }
        }
        for d in 0..e.pilha.len() {
            let t = e.pilha[d];
            if matches!(
                t,
                T::Int | T::Real | T::Bool | T::Txt | T::TxtNovo | T::Car | T::ObjN(_)
            ) || t.objeto()
            {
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
            // um laço que cria objetos sai de vez em quando para o coletor
            if matches!(self.modo, Modo::Regiao) && !self.an.novos.is_empty() {
                let p = self
                    .b
                    .ins()
                    .load(types::I64, self.flags, self.ctx, OFS_PAUSA);
                let sim = self.b.ins().icmp_imm_u(IntCC::NotEqual, p, 0);
                self.se_erro(sim);
            }
        }
    }

    /// Emite uma instrução. Devolve se o bloco continua aberto.
    fn instrucao(&mut self, ip: usize, e: &Estado) -> bool {
        let op = self.proto.codigo[ip];
        let c = custo(&op);
        for (p, c) in self.pend.iter_mut().zip(c) {
            *p += c as i64;
        }
        self.atual = Some((ip, c));
        let h = e.pilha.len();
        let prox = ip + 1;
        match op {
            Op::Const(k) => {
                let v = match self.proto.constantes[k as usize] {
                    Constante::Inteiro(n) => (self.b.ins().iconst(types::I64, n), T::Int),
                    Constante::Real(x) => (self.b.ins().f64const(x), T::Real),
                    // o texto mora nas constantes da função, vivas enquanto
                    // o código dela roda
                    Constante::Texto(ref t) => (
                        self.b.ins().iconst(types::I64, Txt::endereco(t) as i64),
                        T::Txt,
                    ),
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
            Op::CarregaCaptura(_) => {
                let (t, end) = self.captura_conferida(ip);
                let v = match t {
                    T::Bool => self.b.ins().load(types::I8, self.flags, end, 1),
                    _ => self.b.ins().load(tipo_cl(t), self.flags, end, 8),
                };
                self.por(h, t, v);
            }
            Op::GuardaCaptura(_) => {
                let (t, end) = self.captura_conferida(ip);
                let (v, _) = self.ler(e, h - 1);
                // os bits velhos, para desfazer se a função falhar
                let ofs = if t == T::Bool { 0 } else { 8 };
                let lugar = self.b.ins().iadd_imm_s(end, ofs);
                let velho = self.b.ins().load(types::I64, self.flags, lugar, 0);
                self.rust(
                    crate::celulas_anotar as *const () as usize,
                    &[types::I64; 2],
                    None,
                    &[lugar, velho],
                );
                let ofs = if t == T::Bool { 1 } else { 8 };
                self.b.ins().store(self.flags, v, end, ofs);
            }
            Op::CarregaLocal(i) => {
                let (v, t) = self.ler_var(e, i as usize);
                self.por(h, t, v);
            }
            Op::GuardaLocal(i) if matches!(self.modo, Modo::Funcao { .. }) => {
                let (v, t) = self.ler(e, h - 1);
                if t == T::Nulo {
                    // a variável de objeto (se houver) passa a valer nulo
                    if let Some(&var) = self.vars.get(&(i as usize, T::Obj(u32::MAX))) {
                        let z = self.b.ins().iconst(types::I64, 0);
                        self.b.def_var(var, z);
                    }
                }
                self.por_var(i as usize, t, v);
            }
            Op::GuardaLocal(i) => {
                let (v, t) = self.ler(e, h - 1);
                if t.objeto() {
                    // o objeto que sai da variável conta para o coletor
                    let (velho, _) = self.ler_var(e, i as usize);
                    self.anotar(velho);
                }
                self.por_var(i as usize, t, v);
            }
            Op::GuardaNome(_) if matches!(self.modo, Modo::Funcao { .. }) => {
                let obj = self.objeto_nao_nulo(e, h - 2);
                let (v, t) = self.ler(e, h - 1);
                let (k, _) = self.an.guardas[&ip];
                let (tipo, bits) = self.com_tipo(v, t);
                let k = self.b.ins().iconst(types::I64, k as i64);
                let tipo = self.b.ins().iconst(types::I32, tipo);
                let ok = self.rust(
                    crate::campo_guardar as *const () as usize,
                    &[types::I64, types::I64, types::I64, types::I32],
                    Some(types::I32),
                    &[obj, k, bits, tipo],
                );
                let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                self.se_erro(falhou);
            }
            Op::GuardaNome(_) if matches!(self.an.guardas.get(&ip), Some((_, t)) if t.objeto() || *t == T::Nulo) =>
            {
                // num laço: objeto ou nulo num campo, com o valor velho vivo
                // até o fim do laço
                let (obj, _) = self.ler(e, h - 2);
                let (v, t) = self.ler(e, h - 1);
                let (k, _) = self.an.guardas[&ip];
                let (tipo, bits) = self.com_tipo(v, t);
                let k = self.b.ins().iconst(types::I64, k as i64);
                let tipo = self.b.ins().iconst(types::I32, tipo);
                let ok = self.rust(
                    crate::campo_guardar_laco as *const () as usize,
                    &[types::I64, types::I64, types::I64, types::I64, types::I32],
                    Some(types::I32),
                    &[self.ctx, obj, k, bits, tipo],
                );
                let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                self.se_erro(falhou);
            }
            Op::GuardaNome(_) => {
                let (obj, _) = self.ler(e, h - 2);
                let (v, t) = self.ler(e, h - 1);
                let (k, _) = self.an.guardas[&ip];
                let (tipo, bits) = match t {
                    T::Int => (0, v),
                    T::Real => (1, self.b.ins().bitcast(types::I64, MemFlagsData::new(), v)),
                    _ => (2, self.b.ins().uextend(types::I64, v)),
                };
                let el = [Elem::Int, Elem::Real, Elem::Bool][tipo as usize];
                let k = self.b.ins().iconst(types::I64, k as i64);
                let fim = self.b.create_block();
                let lento = self.b.create_block();
                let d = crate::disposicao();
                let vec = self.b.ins().iadd_imm_s(obj, d.obj_campos as i64);
                let lugar = self.lugar_rapido(vec, None, k, Some(el), lento);
                self.guardar_lugar(lugar, el, bits);
                self.b.ins().jump(fim, &[]);
                self.b.switch_to_block(lento);
                let tipo = self.b.ins().iconst(types::I32, tipo);
                let ok = self.rust(
                    crate::guardar_campo as *const () as usize,
                    &[types::I64, types::I64, types::I32, types::I64],
                    Some(types::I32),
                    &[obj, k, tipo, bits],
                );
                let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                self.se_erro(falhou);
                self.b.ins().jump(fim, &[]);
                self.b.switch_to_block(fim);
            }
            Op::Interpolar(n) => {
                let n = n as usize;
                let area = self.b.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    (16 * n) as u32,
                    3,
                ));
                for k in 0..n {
                    let (v, t) = self.ler(e, h - n + k);
                    let tipo = match t {
                        T::Int => 0,
                        T::Txt => 1,
                        T::TxtNovo => 2,
                        _ => 3,
                    };
                    let tv = self.b.ins().iconst(types::I64, tipo);
                    self.b
                        .ins()
                        .stack_store(types::I64, v, area, (16 * k) as i32);
                    self.b
                        .ins()
                        .stack_store(types::I64, tv, area, (16 * k + 8) as i32);
                }
                let p = self.b.ins().stack_addr(types::I64, area, 0);
                let nv = self.b.ins().iconst(types::I64, n as i64);
                let r = self.rust(
                    crate::interpolar_nativo as *const () as usize,
                    &[types::I64, types::I64],
                    Some(types::I64),
                    &[p, nv],
                );
                self.por(h - n, T::TxtNovo, r);
            }
            Op::ChamaMetodo(_, 0) if self.an.metodos_texto.contains_key(&ip) => {
                let (t, tt) = self.ler(e, h - 1);
                let modo = self.an.metodos_texto[&ip];
                let dono = self.b.ins().iconst(types::I64, (tt == T::TxtNovo) as i64);
                let modo = self.b.ins().iconst(types::I64, modo as i64);
                let r = self.rust(
                    crate::texto_caixa as *const () as usize,
                    &[types::I64; 3],
                    Some(types::I64),
                    &[t, dono, modo],
                );
                self.por(h - 1, T::TxtNovo, r);
            }
            Op::ChamaMetodo(_, 1) if self.an.metodos_texto.contains_key(&ip) => {
                let (a, ta) = self.ler(e, h - 2);
                let (b, tb) = self.ler(e, h - 1);
                let modo = self.an.metodos_texto[&ip];
                let da = self.b.ins().iconst(types::I64, (ta == T::TxtNovo) as i64);
                let db = self.b.ins().iconst(types::I64, (tb == T::TxtNovo) as i64);
                let modo = self.b.ins().iconst(types::I64, modo as i64);
                let r = self.rust(
                    crate::texto_teste as *const () as usize,
                    &[types::I64; 5],
                    Some(types::I8),
                    &[a, da, b, db, modo],
                );
                self.por(h - 2, T::Bool, r);
            }
            Op::Em => {
                let (c, _) = self.ler(e, h - 2);
                let (t, _) = self.ler(e, h - 1);
                let r = self.rust(
                    crate::texto_tem_car as *const () as usize,
                    &[types::I64, types::I64],
                    Some(types::I8),
                    &[t, c],
                );
                self.por(h - 2, T::Bool, r);
            }
            Op::IterInicio(slot) => {
                let s = slot as usize;
                let (vet, _) = self.ler(e, h - 1);
                let velho = if self.tipo_var(e, s).iterador() {
                    self.ler_var(e, s).0
                } else {
                    self.b.ins().iconst(types::I64, 0)
                };
                let it = self.rust(
                    crate::iter_novo as *const () as usize,
                    &[types::I64; 3],
                    Some(types::I64),
                    &[self.ctx, vet, velho],
                );
                let novo = self.an.estados[prox]
                    .as_ref()
                    .and_then(|s2| s2.vars.get(s).map(|v| v.0))
                    .unwrap_or(T::IterObj(u32::MAX));
                self.por_var(s, novo, it);
            }
            Op::IterProximo(slot, d) => {
                let d = d as usize;
                let (it, _) = self.ler_var(e, slot as usize);
                let (tipo, tab) = &self.an.iters[&ip];
                let (tipo, n, tab) = (*tipo, tab.len() as i64, tab.as_ptr() as i64);
                let tipo_v = self.b.ins().iconst(types::I32, tipo as i64);
                let tab = self.b.ins().iconst(types::I64, tab);
                let n = self.b.ins().iconst(types::I64, n);
                let r = self.rust(
                    crate::proximo_iter as *const () as usize,
                    &[types::I64, types::I64, types::I32, types::I64, types::I64],
                    Some(types::I32),
                    &[self.ctx, it, tipo_v, tab, n],
                );
                let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, r, 0);
                self.se_erro(falhou);
                let el = self.an.estados[prox].as_ref().expect("sem estado").pilha[h];
                let bits = self.b.ins().load(types::I64, self.flags, self.ctx, OFS_TMP);
                let v = match el {
                    T::Real => self.b.ins().bitcast(types::F64, MemFlagsData::new(), bits),
                    T::Bool => self.b.ins().ireduce(types::I8, bits),
                    _ => bits,
                };
                self.por(h, el, v);
                let fim = self.b.ins().icmp_imm_s(IntCC::Equal, r, 2);
                self.salto(ip, d);
                self.descarregar();
                let (bd, bp) = (self.blocos[&d], self.blocos[&prox]);
                self.b.ins().brif(fim, bd, &[], bp, &[]);
                return false;
            }
            Op::CarregaGlobal(g) => {
                if let T::Func(_) | T::Classe(_) = self.an.estados[prox]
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
            Op::Dup2 => {
                let (a, ta) = self.ler(e, h - 2);
                let (b, tb) = self.ler(e, h - 1);
                self.por(h, ta, a);
                self.por(h + 1, tb, b);
            }
            Op::Indice if matches!(e.pilha[h - 2], T::Dic(..)) => {
                let (dic, tv) = self.ler(e, h - 2);
                let (k, tk) = self.ler(e, h - 1);
                let T::Dic(_, el) = tv else { unreachable!() };
                let zero = self.b.ins().iconst(types::I64, 0);
                let v = self.dic_ler(dic, k, tk, el, zero, false);
                self.por(h - 2, el.tipo(), v);
            }
            Op::ChamaMetodo(_, 2) if matches!(e.pilha[h - 3], T::Dic(..)) => {
                let (dic, tv) = self.ler(e, h - 3);
                let (k, tk) = self.ler(e, h - 2);
                let (p, tp) = self.ler(e, h - 1);
                let T::Dic(_, el) = tv else { unreachable!() };
                let padrao = self.bits(p, tp);
                let v = self.dic_ler(dic, k, tk, el, padrao, true);
                self.por(h - 3, el.tipo(), v);
            }
            Op::Indice if matches!(e.pilha[h - 2], T::VetTxt(_)) => {
                let (vet, _) = self.ler(e, h - 2);
                let (k, _) = self.ler(e, h - 1);
                let fim = self.b.create_block();
                self.b.append_block_param(fim, types::I64);
                let lento = self.b.create_block();
                let d = crate::disposicao();
                let fl = MemFlagsData::trusted();
                let vec = self.b.ins().iadd_imm_s(vet, d.vet_buf as i64);
                let ini = self.b.ins().load(types::I64, fl, vet, d.vet_ini);
                let lugar = self.lugar_rapido(vec, Some(ini), k, None, lento);
                let t = self.b.ins().load(types::I64, fl, lugar, d.ofs_txt);
                self.b.ins().jump(fim, &[t.into()]);
                // fora do vetor ou outra coisa: o interpretador refaz
                self.b.switch_to_block(lento);
                let sim = self.b.ins().iconst(types::I8, 1);
                self.se_erro(sim);
                let zero = self.b.ins().iconst(types::I64, 0);
                self.b.ins().jump(fim, &[zero.into()]);
                self.b.switch_to_block(fim);
                let t = self.b.block_params(fim)[0];
                self.por(h - 2, T::Txt, t);
            }
            Op::GuardaIndice if matches!(e.pilha[h - 3], T::Dic(..)) => {
                let (dic, _) = self.ler(e, h - 3);
                let (k, tk) = self.ler(e, h - 2);
                let (v, tv) = self.ler(e, h - 1);
                let el = Elem::de(tv).expect("valor que não cabe num registrador");
                let bits = self.bits(v, tv);
                let tc = self.b.ins().iconst(types::I32, (tk == T::Txt) as i64);
                let te = self.b.ins().iconst(types::I32, el as i64);
                let ok = self.rust(
                    crate::dic_guardar as *const () as usize,
                    &[types::I64, types::I64, types::I32, types::I64, types::I32],
                    Some(types::I32),
                    &[dic, k, tc, bits, te],
                );
                let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                self.se_erro(falhou);
            }
            Op::Indice => {
                let (vet, tv) = self.ler(e, h - 2);
                let (k, _) = self.ler(e, h - 1);
                let T::Vet(_, el) = tv else {
                    unreachable!("índice fora de um vetor")
                };
                let fim = self.b.create_block();
                self.b.append_block_param(fim, types::I64);
                let lento = self.b.create_block();
                let d = crate::disposicao();
                let fl = MemFlagsData::trusted();
                let vec = self.b.ins().iadd_imm_s(vet, d.vet_buf as i64);
                let ini = self.b.ins().load(types::I64, fl, vet, d.vet_ini);
                let lugar = self.lugar_rapido(vec, Some(ini), k, Some(el), lento);
                let bits = self.ler_lugar(lugar, el);
                self.b.ins().jump(fim, &[bits.into()]);
                self.b.switch_to_block(lento);
                let tipo = self.b.ins().iconst(types::I32, el as i64);
                let ok = self.ajudante(true, &[self.ctx, vet, k, tipo]);
                let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                self.se_erro(falhou);
                let bits = self.b.ins().load(types::I64, self.flags, self.ctx, OFS_TMP);
                self.b.ins().jump(fim, &[bits.into()]);
                self.b.switch_to_block(fim);
                let bits = self.b.block_params(fim)[0];
                let v = match el {
                    Elem::Int => bits,
                    Elem::Real => self.b.ins().bitcast(types::F64, MemFlagsData::new(), bits),
                    Elem::Bool => self.b.ins().ireduce(types::I8, bits),
                };
                self.por(h - 2, el.tipo(), v);
            }
            Op::GuardaIndice => {
                let (vet, _) = self.ler(e, h - 3);
                let (k, _) = self.ler(e, h - 2);
                let (v, tv) = self.ler(e, h - 1);
                let el = Elem::de(tv).expect("elemento que não cabe num registrador");
                let bits = match el {
                    Elem::Int => v,
                    Elem::Real => self.b.ins().bitcast(types::I64, MemFlagsData::new(), v),
                    Elem::Bool => self.b.ins().uextend(types::I64, v),
                };
                let fim = self.b.create_block();
                let lento = self.b.create_block();
                let d = crate::disposicao();
                let fl = MemFlagsData::trusted();
                let vec = self.b.ins().iadd_imm_s(vet, d.vet_buf as i64);
                let ini = self.b.ins().load(types::I64, fl, vet, d.vet_ini);
                // o valor velho do mesmo tipo: troca só os dados
                let lugar = self.lugar_rapido(vec, Some(ini), k, Some(el), lento);
                if matches!(self.modo, Modo::Funcao { .. }) {
                    // anota o que havia, para desfazer se a função desistir
                    let o = if el == Elem::Bool { 0 } else { 8 };
                    let end = self.b.ins().iadd_imm_s(lugar, o);
                    let velho = self.b.ins().load(types::I64, fl, end, 0);
                    let ofs = self.b.ins().iconst(types::I64, o);
                    let ok = self.rust(
                        crate::escritas_anotar as *const () as usize,
                        &[types::I64; 4],
                        Some(types::I32),
                        &[vet, k, ofs, velho],
                    );
                    let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                    self.se_erro(falhou);
                }
                self.guardar_lugar(lugar, el, bits);
                self.b.ins().jump(fim, &[]);
                self.b.switch_to_block(lento);
                if matches!(self.modo, Modo::Funcao { .. }) {
                    // fora do vetor ou com outro tipo: o interpretador refaz
                    self.b.ins().jump(self.erro, &[]);
                } else {
                    let tipo = self.b.ins().iconst(types::I32, el as i64);
                    let ok = self.ajudante(false, &[vet, k, bits, tipo]);
                    let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                    self.se_erro(falhou);
                    self.b.ins().jump(fim, &[]);
                }
                self.b.switch_to_block(fim);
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
            Op::Div if (e.pilha[h - 2], e.pilha[h - 1]) != (T::Int, T::Int) => {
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
            // `/` entre dois inteiros cai aqui: divisão inteira, como em C# e Java
            Op::Div | Op::DivInt | Op::Resto => {
                let (x, _) = self.ler(e, h - 2);
                let (y, _) = self.ler(e, h - 1);
                let ezero = self.b.ins().icmp_imm_s(IntCC::Equal, y, 0);
                self.se_erro(ezero);
                let menos1 = self.b.ins().icmp_imm_s(IntCC::Equal, y, -1);
                let r = if op != Op::Resto {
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
            Op::EhTipo(_) => {
                let v = match self.an.tipos_eh[&ip] {
                    Some(r) => self.b.ins().iconst(types::I8, r as i64),
                    None => {
                        let (p, _) = self.ler(e, h - 1);
                        self.b.ins().icmp_imm_u(IntCC::Equal, p, 0)
                    }
                };
                self.por(h - 1, T::Bool, v);
            }
            Op::Desembrulhar => {
                let obj = self.objeto_nao_nulo(e, h - 1);
                let k = e.pilha[h - 1].classe_ou_nulo().expect("objeto");
                self.por(h - 1, T::Obj(k), obj);
            }
            Op::ChamaMetodo(_, n) if self.an.metodos_vetor.contains_key(&ip) => {
                let n = n as usize;
                let codigo = self.an.metodos_vetor[&ip];
                let (vet, tv) = self.ler(e, h - n - 1);
                let T::Vet(_, el) = tv else { unreachable!() };
                let mut ab = [self.b.ins().iconst(types::I64, 0); 2];
                for (k, d) in (h - n..h).enumerate() {
                    let (v, t) = self.ler(e, d);
                    ab[k] = match t {
                        T::Real => self.b.ins().bitcast(types::I64, MemFlagsData::new(), v),
                        T::Bool => self.b.ins().uextend(types::I64, v),
                        _ => v,
                    };
                }
                let cod = self.b.ins().iconst(types::I32, codigo as i64);
                let tel = self.b.ins().iconst(types::I32, el as i64);
                let ok = self.rust(
                    crate::vetor_metodo as *const () as usize,
                    &[
                        types::I64,
                        types::I64,
                        types::I32,
                        types::I64,
                        types::I64,
                        types::I32,
                    ],
                    Some(types::I32),
                    &[self.ctx, vet, cod, ab[0], ab[1], tel],
                );
                let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                self.se_erro(falhou);
                let r = self.b.ins().load(types::I64, self.flags, self.ctx, OFS_TMP);
                match codigo {
                    1 => self.por(h - n - 1, T::Int, r),
                    2 => {
                        let b = self.b.ins().ireduce(types::I8, r);
                        self.por(h - n - 1, T::Bool, b)
                    }
                    3 => self.por(h - n - 1, tv, vet),
                    4 | 6 => {
                        let v = match el {
                            Elem::Int => r,
                            Elem::Real => self.b.ins().bitcast(types::F64, MemFlagsData::new(), r),
                            Elem::Bool => self.b.ins().ireduce(types::I8, r),
                        };
                        self.por(h - n - 1, el.tipo(), v)
                    }
                    _ => {}
                }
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
                let r = if tx == T::Txt && ty == T::Txt {
                    let zero = self.b.ins().iconst(types::I64, 0);
                    let modo = self.b.ins().iconst(types::I64, 6);
                    let r = self.rust(
                        crate::texto_teste as *const () as usize,
                        &[types::I64; 5],
                        Some(types::I8),
                        &[x, zero, y, zero, modo],
                    );
                    if igual {
                        r
                    } else {
                        self.b.ins().bxor_imm_u(r, 1)
                    }
                } else if matches!(tx, T::ObjN(_)) || matches!(ty, T::ObjN(_)) {
                    // objeto que pode ser nulo contra nulo: o endereço é zero?
                    let p = if matches!(tx, T::ObjN(_)) { x } else { y };
                    let cc = if igual { IntCC::Equal } else { IntCC::NotEqual };
                    self.b.ins().icmp_imm_u(cc, p, 0)
                } else if tx == T::Nulo || ty == T::Nulo {
                    self.b.ins().iconst(types::I8, (!igual) as i64)
                } else if (tx == T::Int && ty == T::Int) || (tx == T::Bool && ty == T::Bool) {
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
            Op::ObtemNome(_) => {
                let obj = self.objeto_nao_nulo(e, h - 1);
                let (k, t, serial) = self.an.campos[&ip];
                let v = self.ler_campo(obj, k, t, serial);
                if t != T::Nulo {
                    self.por(h - 1, t, v);
                }
            }
            Op::ChamaMetodoNome(..) | Op::ChamaMetodo(..)
                if self.an.adicoes.contains(&ip)
                    && matches!(e.pilha[h - 1], T::Txt | T::TxtNovo) =>
            {
                let (vet, tv) = self.ler(e, h - 2);
                let (v, tx) = self.ler(e, h - 1);
                let dono = self.b.ins().iconst(types::I64, (tx == T::TxtNovo) as i64);
                let ok = self.rust(
                    crate::adicionar_texto as *const () as usize,
                    &[types::I64; 3],
                    Some(types::I32),
                    &[vet, v, dono],
                );
                let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                self.se_erro(falhou);
                self.por(h - 2, tv, vet);
            }
            Op::ChamaMetodoNome(..) | Op::ChamaMetodo(..) if self.an.adicoes.contains(&ip) => {
                let (vet, tv) = self.ler(e, h - 2);
                let (v, tx) = self.ler(e, h - 1);
                let el = Elem::de(tx).expect("elemento que não cabe num registrador");
                let bits = match el {
                    Elem::Int => v,
                    Elem::Real => self.b.ins().bitcast(types::I64, MemFlagsData::new(), v),
                    Elem::Bool => self.b.ins().uextend(types::I64, v),
                };
                let zero = self.b.ins().iconst(types::I64, 0);
                let tipo = self.b.ins().iconst(types::I32, el as i64);
                let f = crate::adicionar_elemento as *const () as usize;
                let ok = self.rust(
                    f,
                    &[types::I64, types::I64, types::I64, types::I32],
                    Some(types::I32),
                    &[vet, zero, bits, tipo],
                );
                let falhou = self.b.ins().icmp_imm_s(IntCC::Equal, ok, 0);
                self.se_erro(falhou);
                self.por(h - 2, tv, vet);
            }
            Op::ChamaMetodoNome(_, n) if self.an.despachos.contains_key(&ip) => {
                // a versão da classe do receptor
                let n = n as usize + 1;
                let (alvos, r) = self.an.despachos[&ip].clone();
                let fs = self.chamadas[&ip].clone();
                let mut args = vec![self.ctx];
                for d in h - n..h {
                    let (v, _) = self.ler(e, d);
                    args.push(v);
                }
                let serial = self.rust(
                    crate::serial_de as *const () as usize,
                    &[types::I64],
                    Some(types::I64),
                    &[args[1]],
                );
                let junta = self.b.create_block();
                self.b.append_block_param(junta, tipo_cl(r));
                for ((s, _, tipos), &f) in alvos.iter().zip(&fs) {
                    let sim = self.b.create_block();
                    let outra = self.b.create_block();
                    let igual = self.b.ins().icmp_imm_u(IntCC::Equal, serial, *s as i64);
                    self.b.ins().brif(igual, sim, &[], outra, &[]);
                    self.b.switch_to_block(sim);
                    let res = self.chamar_salvo(f, &args, tipos);
                    self.b.ins().jump(junta, &[res.into()]);
                    self.b.switch_to_block(outra);
                }
                self.sair_antes();
                self.b.switch_to_block(junta);
                let res = self.b.block_params(junta)[0];
                self.eventos(e, h - n, h);
                self.por(h - n, r, res);
            }
            Op::ChamaMetodoNome(_, n) => {
                // como `CHAMA`, com o receptor no lugar da função
                let n = n as usize + 1;
                let (_, tipos, r) = self.an.metodos[&ip].clone();
                let mut args = vec![self.ctx];
                let receptor = self.objeto_nao_nulo(e, h - n);
                args.push(receptor);
                for d in h - n + 1..h {
                    let (v, _) = self.ler(e, d);
                    args.push(v);
                }
                let f = self.chamadas[&ip][0];
                let res = self.chamar_salvo(f, &args, &tipos);
                self.eventos(e, h - n, h);
                self.por(h - n, r, res);
            }
            Op::Chama(n) if self.an.novos.contains_key(&ip) => {
                let n = n as usize;
                let classe = self.an.novos[&ip].2;
                let area = self.b.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    (16 * n.max(1)) as u32,
                    3,
                ));
                for k in 0..n {
                    let (v, t) = self.ler(e, h - n + k);
                    let (tipo, bits) = self.com_tipo(v, t);
                    let tipo = self.b.ins().iconst(types::I64, tipo);
                    self.b
                        .ins()
                        .stack_store(types::I64, bits, area, (16 * k) as i32);
                    self.b
                        .ins()
                        .stack_store(types::I64, tipo, area, (16 * k + 8) as i32);
                }
                let end = self.b.ins().stack_addr(types::I64, area, 0);
                let c = self.b.ins().iconst(types::I64, classe as i64);
                let nn = self.b.ins().iconst(types::I64, n as i64);
                let laco = matches!(self.modo, Modo::Regiao) as i64;
                let laco = self.b.ins().iconst(types::I64, laco);
                let p = self.rust(
                    crate::novo_nativo as *const () as usize,
                    &[types::I64; 5],
                    Some(types::I64),
                    &[self.ctx, c, end, nn, laco],
                );
                let falhou = self.b.ins().icmp_imm_u(IntCC::Equal, p, 0);
                self.se_erro(falhou);
                let k = match self.an.estados[prox].as_ref().map(|s| s.pilha[h - n - 1]) {
                    Some(t) => t,
                    None => T::Indef,
                };
                self.por(h - n - 1, k, p);
            }
            Op::Chama(n) => {
                let n = n as usize;
                let (_, tipos, r) = self.an.chamadas[&ip].clone();
                let mut args = vec![self.ctx];
                for d in h - n..h {
                    let (v, _) = self.ler(e, d);
                    args.push(v);
                }
                let f = self.chamadas[&ip][0];
                let res = self.chamar_salvo(f, &args, &tipos);
                self.eventos(e, h - n, h);
                self.por(h - n - 1, r, res);
            }
            Op::Retorna | Op::RetornaNulo => {
                let Modo::Funcao { retorno } = self.modo else {
                    unreachable!()
                };
                let devolve = match retorno {
                    T::Int | T::Real | T::Bool => true,
                    T::ObjN(_) => e
                        .pilha
                        .get(h.wrapping_sub(1))
                        .is_some_and(|&t| t != T::Nulo),
                    _ => false,
                };
                let v = if op == Op::Retorna && devolve {
                    self.ler(e, h - 1).0
                } else {
                    self.zero(retorno)
                };
                self.gravar_contadores();
                if self.an.escreve {
                    let z = self.b.ins().iconst(types::I64, 0);
                    self.rust(
                        crate::celulas_fechar as *const () as usize,
                        &[types::I64],
                        None,
                        &[z],
                    );
                }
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
            Op::ConfereFaixa(l, _) => {
                // A análise só aceita um número solto do tipo certo; fora da
                // faixa, o interpretador refaz a instrução e dá o erro.
                let l = Largura::do_codigo(l).expect("largura conferida na análise");
                let (x, _) = self.ler(e, h - 1);
                let fora = match l.faixa() {
                    Some((a, b)) => {
                        let menor = self.b.ins().icmp_imm_s(IntCC::SignedLessThan, x, a);
                        let maior = self.b.ins().icmp_imm_s(IntCC::SignedGreaterThan, x, b);
                        self.b.ins().bor(menor, maior)
                    }
                    None => {
                        let abs = self.b.ins().fabs(x);
                        let max = self.b.ins().f64const(FLOAT_MAXIMO);
                        let inf = self.b.ins().f64const(f64::INFINITY);
                        let acima = self.b.ins().fcmp(FloatCC::GreaterThan, abs, max);
                        let finito = self.b.ins().fcmp(FloatCC::LessThan, abs, inf);
                        self.b.ins().band(acima, finito)
                    }
                };
                self.se_erro(fora);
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
