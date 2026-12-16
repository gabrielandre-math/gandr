//! Acelerador nativo do Gandr.
//!
//! Compila com o Cranelift, para código de máquina, as funções e os laços
//! que o interpretador executa muitas vezes, desde que só mexam com
//! inteiros, reais e lógicos (contas, comparações, variáveis locais e
//! globais, `para`, `enquanto`, `se` e chamadas a outras funções assim). O
//! resultado, as variáveis e os contadores de `medir` saem exatamente iguais
//! aos do interpretador: os erros (estouro, divisão por zero, chamadas
//! demais, pedido de parada) fazem o código nativo desistir sem mudar nada, e
//! o interpretador refaz o trecho e dá o erro com a mesma mensagem.
//!
//! Num laço, também os vetores guardados em variáveis que o laço não troca,
//! com elementos de um tipo só (inteiros, reais ou lógicos): `v[i]` e
//! `v[i] = x` viram chamadas curtas ao Rust, que conferem a posição e o tipo
//! do elemento. Qualquer coisa fora disso, ou um erro no meio do laço, é uma
//! saída logo antes da instrução: o interpretador continua dali com tudo
//! como estaria se tivesse executado o laço inteiro.
//!
//! O que fica no interpretador: textos, o resto dos vetores, dicionários, objetos,
//! closures com capturas, funções da biblioteca, `escreva` e qualquer outra
//! instrução fora da lista acima. Dentro de um laço, uma instrução assim é
//! uma saída: o código nativo devolve as variáveis ao interpretador, que
//! continua dali e volta ao código nativo no próximo giro.
//!
//! O contrato com a máquina está em [`gandr_vm::acelerador`].

pub mod analise;

/// Globais (índice, função) de que um código nativo depende.
type Deps = Vec<(u32, usize)>;
pub mod gerar;

use analise::{Analisador, Contexto, Elem, T};
use cranelift_codegen::ir::{AbiParam, Signature};
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncId, Linkage, Module};
use gandr_bytecode::Proto;
use gandr_vm::acelerador::{Acelerador, Resposta};
use gandr_vm::valor::{Closure, Valor};
use gandr_vm::Vm;
use gerar::{tipo_cl, Modo, Saida};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::Rc;

/// Espalhamento simples e rápido para chaves pequenas (endereços e números):
/// as consultas acontecem a cada chamada e a cada entrada num laço.
#[derive(Default, Clone, Copy)]
struct Espalha(u64);

impl Hasher for Espalha {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_u64(b as u64);
        }
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }
}

type Mapa<K, V> = HashMap<K, V, BuildHasherDefault<Espalha>>;

/// Tipos dos argumentos em 2 bits cada (até 16 argumentos).
fn tipos_dos_argumentos(args: &[Valor]) -> Option<u64> {
    if args.len() > 16 {
        return None;
    }
    let mut k = 0u64;
    for (i, v) in args.iter().enumerate() {
        let t = match v {
            Valor::Inteiro(_) => 1,
            Valor::Real(_) => 2,
            Valor::Logico(_) => 3,
            _ => return None,
        };
        k |= t << (2 * i);
    }
    Some(k)
}

/// Caminho curto de uma função já compilada para uns tipos de argumentos.
struct Atalho {
    codigo: Codigo,
    retorno: T,
    deps: Rc<[(u32, usize)]>,
}

/// O último atalho usado, para a mesma função chamada muitas vezes seguidas
/// (as funções passadas a `mapear`, `filtrar` e `reduzir`) não procurar no
/// mapa a cada chamada. Atalhos nunca saem do mapa, então a cópia vale.
type UltimoAtalho = Option<((usize, u64), Codigo, T, Rc<[(u32, usize)]>)>;

/// Estado que o código nativo lê e escreve (a ordem dos campos é a de
/// [`gerar`]: cada um ocupa 8 bytes).
#[repr(C)]
pub struct Ctx {
    pub passos: u64,
    pub comparacoes: u64,
    pub atribuicoes: u64,
    pub chamadas: u64,
    /// Chamadas aninhadas agora (os quadros do interpretador mais as
    /// funções nativas em andamento).
    pub prof: i64,
    /// Acima disto o código desiste (o interpretador dá o E3020).
    pub limite: i64,
    /// Byte do pedido de parada (zero: continue).
    pub parada: *const u8,
    /// Diferente de zero: o código desistiu.
    pub erro: u64,
    pub acessos: u64,
    /// Onde [`ler_elemento`] deixa o elemento lido.
    pub tmp: u64,
}

static SEM_PARADA: u8 = 0;

/// Funções nativas aninhadas além dos quadros do interpretador: protege a
/// pilha do Rust (o interpretador guarda os quadros no montão).
const PROFUNDIDADE_NATIVA: usize = 20_000;

impl Ctx {
    fn novo(vm: &Vm) -> Ctx {
        let prof = vm.profundidade();
        let limite = vm.limite_chamadas.min(prof + PROFUNDIDADE_NATIVA);
        let parada = match &vm.parada {
            Some(p) => p.as_ptr() as *const u8,
            None => &SEM_PARADA as *const u8,
        };
        Ctx {
            passos: 0,
            comparacoes: 0,
            atribuicoes: 0,
            chamadas: 0,
            prof: prof as i64,
            limite: limite as i64,
            parada,
            erro: 0,
            acessos: 0,
            tmp: 0,
        }
    }

    fn somar_em(&self, vm: &mut Vm) {
        vm.contadores.passos += self.passos;
        vm.contadores.comparacoes += self.comparacoes;
        vm.contadores.atribuicoes += self.atribuicoes;
        vm.contadores.chamadas += self.chamadas;
        vm.contadores.acessos += self.acessos;
    }
}

/// Lê `vet[k]` para o código nativo de um laço: devolve 1 e deixa o valor
/// em `ctx.tmp` quando a posição existe e o elemento é do tipo `tipo`
/// ([`Elem`]); senão devolve 0 e o laço sai para o interpretador.
pub(crate) extern "C" fn ler_elemento(
    ctx: *mut Ctx,
    vet: *const RefCell<Vec<Valor>>,
    k: i64,
    tipo: u32,
) -> u32 {
    // SAFETY: `vet` é o endereço do vetor de uma variável que o laço não
    // troca; a variável continua na pilha ou nas globais da máquina (e o
    // vetor vivo) enquanto o código nativo roda. `ctx` é o do laço.
    let (vet, ctx) = unsafe { (&*vet, &mut *ctx) };
    let Ok(v) = vet.try_borrow() else {
        return 0;
    };
    let Some(e) = usize::try_from(k).ok().and_then(|k| v.get(k)) else {
        return 0;
    };
    ctx.tmp = match (e, tipo) {
        (Valor::Inteiro(n), 0) => *n as u64,
        (Valor::Real(x), 1) => x.to_bits(),
        (Valor::Logico(b), 2) => *b as u64,
        _ => return 0,
    };
    1
}

/// Escreve `vet[k] = x` para o código nativo de um laço (`x` com os bits do
/// tipo `tipo`): devolve 1, ou 0 sem escrever nada se a posição não existe.
pub(crate) extern "C" fn guardar_elemento(
    vet: *const RefCell<Vec<Valor>>,
    k: i64,
    x: u64,
    tipo: u32,
) -> u32 {
    // SAFETY: como em `ler_elemento`.
    let vet = unsafe { &*vet };
    let Ok(mut v) = vet.try_borrow_mut() else {
        return 0;
    };
    let Some(lugar) = usize::try_from(k).ok().and_then(|k| v.get_mut(k)) else {
        return 0;
    };
    let novo = match tipo {
        0 => Valor::Inteiro(x as i64),
        1 => Valor::Real(f64::from_bits(x)),
        _ => Valor::Logico(x != 0),
    };
    let velho = std::mem::replace(lugar, novo);
    drop(v);
    drop(velho);
    1
}

type Codigo = extern "C" fn(*mut Ctx, *mut u64) -> u32;

/// Tipo de um valor da máquina no código nativo (sem vetores).
fn tipo_de(v: &Valor) -> T {
    match v {
        Valor::Inteiro(_) => T::Int,
        Valor::Real(_) => T::Real,
        Valor::Logico(_) => T::Bool,
        Valor::Nulo => T::Nulo,
        _ => T::Indef,
    }
}

/// Tipo da variável `i` de um laço: como [`tipo_de`], mais o vetor cujos
/// elementos são todos do mesmo tipo (o vazio conta como de inteiros).
fn tipo_de_variavel(v: &Valor, i: usize) -> T {
    let Valor::Vetor(vet) = v else {
        return tipo_de(v);
    };
    let Ok(itens) = vet.try_borrow() else {
        return T::Indef;
    };
    let el = match itens.first().map(tipo_de) {
        None => return T::Vet(i as u32, Elem::Int),
        Some(t) => match Elem::de(t) {
            Some(el) => el,
            None => return T::Indef,
        },
    };
    let t = el.tipo();
    if itens.iter().all(|x| tipo_de(x) == t) {
        T::Vet(i as u32, el)
    } else {
        T::Indef
    }
}

/// A variável ainda tem o tipo com que o laço foi compilado? Para um vetor,
/// só se confere que é vetor: o tipo dos elementos é conferido a cada
/// leitura.
fn confere(t: T, v: &Valor) -> bool {
    match t {
        T::Indef => true,
        T::Vet(..) => matches!(v, Valor::Vetor(_)),
        _ => t == tipo_de(v),
    }
}

fn codificar(v: &Valor) -> u64 {
    match v {
        Valor::Inteiro(n) => *n as u64,
        Valor::Real(x) => x.to_bits(),
        Valor::Logico(b) => *b as u64,
        Valor::Vetor(vet) => Rc::as_ptr(vet) as u64,
        _ => 0,
    }
}

fn decodificar(x: u64, t: T) -> Valor {
    match t {
        T::Int => Valor::Inteiro(x as i64),
        T::Real => Valor::Real(f64::from_bits(x)),
        T::Bool => Valor::Logico(x as u8 != 0),
        _ => Valor::Nulo,
    }
}

/// Identificador estável da função guardada na global (o endereço do
/// protótipo), se ela pode ser chamada pelo código nativo.
fn funcao_da_global(vm: &Vm, g: u32) -> Option<&Rc<Closure>> {
    match vm.globais.get(g as usize) {
        Some(Valor::Funcao(c)) if c.capturas.is_empty() && !c.proto.variadico => Some(c),
        _ => None,
    }
}

/// As globais de que um código depende ainda guardam as mesmas funções?
/// A mesma resposta, para quem devolve um valor com o `Feito`.
fn sem_valor<V>(r: Resposta<()>) -> Resposta<V> {
    match r {
        Resposta::Feito(()) | Resposta::Depois => Resposta::Depois,
        Resposta::Nunca => Resposta::Nunca,
    }
}

fn dependencias_valem(vm: &Vm, deps: &[(u32, usize)]) -> bool {
    deps.iter()
        .all(|&(g, p)| funcao_da_global(vm, g).is_some_and(|c| Rc::as_ptr(&c.proto) as usize == p))
}

struct Pronta {
    id: FuncId,
    retorno: T,
    deps: Vec<(u32, usize)>,
    porta: Option<FuncId>,
    codigo: Option<Codigo>,
}

enum EstadoFuncao {
    Compilando { id: FuncId, retorno: T },
    Pronta(Pronta),
    Falhou,
}

struct Regiao {
    entrada: Vec<T>,
    globais: Vec<u32>,
    nlocais: usize,
    altura: usize,
    /// Há variáveis mistas: o buffer leva o tipo de cada uma depois da pilha.
    mistas: bool,
    id: FuncId,
    codigo: Option<Codigo>,
    saidas: Vec<Saida>,
    deps: Vec<(u32, usize)>,
    entradas: u64,
    passos: u64,
    /// Sai cedo demais para compensar: não entra mais.
    desligada: bool,
}

impl Regiao {
    fn serve(&self, vm: &Vm, base: usize) -> bool {
        for i in 0..self.nlocais {
            if !confere(self.entrada[i], &vm.pilha[base + i]) {
                return false;
            }
        }
        for (k, &g) in self.globais.iter().enumerate() {
            let t = self.entrada[self.nlocais + k];
            match vm.globais.get(g as usize) {
                Some(v) if confere(t, v) => {}
                None if t == T::Indef => {}
                _ => return false,
            }
        }
        dependencias_valem(vm, &self.deps)
    }
}

/// O acelerador: um módulo do Cranelift com as funções e os laços já
/// compilados.
pub struct Nativo {
    modulo: JITModule,
    fbc: FunctionBuilderContext,
    funcoes: HashMap<(usize, Vec<T>), EstadoFuncao>,
    compilando: Vec<(usize, Vec<T>)>,
    regioes: Mapa<(usize, usize), Vec<Regiao>>,
    atalhos: Mapa<(usize, u64), Atalho>,
    ultimo: UltimoAtalho,
    falhas: Mapa<usize, u32>,
    /// Compilações de laço que não deram, por laço.
    falhas_laco: Mapa<(usize, usize), u32>,
    rascunho: Vec<u64>,
    vivos: Vec<Rc<Proto>>,
    pendente: bool,
    nomes: u64,
}

/// O que a análise vê do programa enquanto compila.
struct Sessao<'a> {
    vm: &'a Vm,
    nat: &'a mut Nativo,
    deps: Vec<(u32, usize)>,
    ids: HashMap<(u32, Vec<T>), FuncId>,
}

impl Contexto for Sessao<'_> {
    fn tipo_global(&self, g: u32) -> T {
        self.vm
            .globais
            .get(g as usize)
            .map(|v| tipo_de_variavel(v, 0))
            .unwrap_or(T::Indef)
    }
    fn funcao_global(&self, g: u32) -> Option<usize> {
        funcao_da_global(self.vm, g).map(|c| Rc::as_ptr(&c.proto) as usize)
    }
    fn global_existe(&self, g: u32) -> bool {
        (g as usize) < self.vm.globais.len()
    }
    fn chamar(&mut self, g: u32, args: &[T]) -> Option<T> {
        let proto = funcao_da_global(self.vm, g)?.proto.clone();
        let (id, r, deps) = self.nat.compilar_funcao(self.vm, &proto, args)?;
        self.deps.push((g, Rc::as_ptr(&proto) as usize));
        self.deps.extend(deps);
        self.ids.insert((g, args.to_vec()), id);
        Some(r)
    }
}

impl Nativo {
    /// Cria o acelerador; `None` se o Cranelift não gera código para esta
    /// máquina.
    pub fn novo() -> Option<Nativo> {
        let mut flags = settings::builder();
        flags.set("opt_level", "speed").ok()?;
        let isa = cranelift_native::builder()
            .ok()?
            .finish(settings::Flags::new(flags))
            .ok()?;
        let b = JITBuilder::with_isa(isa, cranelift_module::default_libcall_names());
        Some(Nativo {
            modulo: JITModule::new(b),
            fbc: FunctionBuilderContext::new(),
            funcoes: HashMap::new(),
            compilando: Vec::new(),
            regioes: Mapa::default(),
            atalhos: Mapa::default(),
            ultimo: None,
            falhas: Mapa::default(),
            falhas_laco: Mapa::default(),
            rascunho: Vec::new(),
            vivos: Vec::new(),
            pendente: false,
            nomes: 0,
        })
    }

    fn nome(&mut self) -> String {
        self.nomes += 1;
        format!("g{}", self.nomes)
    }

    fn finalizar(&mut self) -> bool {
        if self.pendente {
            if self.modulo.finalize_definitions().is_err() {
                return false;
            }
            self.pendente = false;
        }
        true
    }

    fn assinatura_funcao(&self, args: &[T], retorno: T) -> Signature {
        let mut s = self.modulo.make_signature();
        s.params
            .push(AbiParam::new(cranelift_codegen::ir::types::I64));
        for &t in args {
            s.params.push(AbiParam::new(tipo_cl(t)));
        }
        s.returns.push(AbiParam::new(tipo_cl(retorno)));
        s
    }

    fn assinatura_porta(&self) -> Signature {
        use cranelift_codegen::ir::types;
        let mut s = self.modulo.make_signature();
        s.params.push(AbiParam::new(types::I64));
        s.params.push(AbiParam::new(types::I64));
        s.returns.push(AbiParam::new(types::I32));
        s
    }

    /// Compila a função para estes tipos de argumentos. Devolve o código, o
    /// tipo do resultado e as globais de que ele depende.
    fn compilar_funcao(
        &mut self,
        vm: &Vm,
        proto: &Rc<Proto>,
        args: &[T],
    ) -> Option<(FuncId, T, Deps)> {
        let chave = (Rc::as_ptr(proto) as usize, args.to_vec());
        match self.funcoes.get(&chave) {
            Some(EstadoFuncao::Pronta(f)) => return Some((f.id, f.retorno, f.deps.clone())),
            Some(EstadoFuncao::Falhou) => return None,
            Some(EstadoFuncao::Compilando { id, retorno }) => {
                // só a recursão direta usa o tipo suposto
                return (self.compilando.last() == Some(&chave)).then_some((*id, *retorno, vec![]));
            }
            None => {}
        }
        if proto.variadico || args.len() != proto.aridade as usize || self.compilando.len() > 32 {
            return None;
        }
        let nlocais = (proto.nlocais as usize).max(args.len());
        let mut locais = args.to_vec();
        locais.resize(nlocais, T::Nulo);
        self.compilando.push(chave.clone());
        let mut feito = None;
        for retorno in [T::Int, T::Real, T::Bool, T::Nulo] {
            let sig = self.assinatura_funcao(args, retorno);
            let nome = self.nome();
            let Ok(id) = self.modulo.declare_function(&nome, Linkage::Local, &sig) else {
                break;
            };
            self.funcoes
                .insert(chave.clone(), EstadoFuncao::Compilando { id, retorno });
            let mut s = Sessao {
                vm,
                nat: self,
                deps: Vec::new(),
                ids: HashMap::new(),
            };
            let mut an = Analisador::novo(proto, &mut s, true, locais.clone());
            let ok = an.analisar(0, Some(retorno));
            let analise = std::mem::take(&mut an.a);
            drop(an);
            let (deps, ids) = (s.deps, s.ids);
            if ok.is_err() {
                continue;
            }
            let mut ctx = self.modulo.make_context();
            ctx.func.signature = sig;
            let mut refs = HashMap::new();
            for (&ip, (g, a, _)) in &analise.chamadas {
                let fid = ids[&(*g, a.clone())];
                refs.insert(ip, self.modulo.declare_func_in_func(fid, &mut ctx.func));
            }
            let cfg = self.modulo.target_config();
            gerar::gerar(
                &mut ctx.func,
                &mut self.fbc,
                cfg,
                proto,
                &analise,
                Modo::Funcao { retorno },
                0,
                &refs,
            );
            let definiu = self.modulo.define_function(id, &mut ctx).is_ok();
            self.modulo.clear_context(&mut ctx);
            if !definiu {
                break;
            }
            self.pendente = true;
            let mut deps = deps;
            deps.sort_unstable();
            deps.dedup();
            feito = Some((id, retorno, deps));
            break;
        }
        self.compilando.pop();
        match &feito {
            Some((id, retorno, deps)) => {
                self.vivos.push(proto.clone());
                self.funcoes.insert(
                    chave,
                    EstadoFuncao::Pronta(Pronta {
                        id: *id,
                        retorno: *retorno,
                        deps: deps.clone(),
                        porta: None,
                        codigo: None,
                    }),
                );
            }
            None => {
                self.funcoes.insert(chave, EstadoFuncao::Falhou);
            }
        }
        feito
    }

    /// Porta de entrada (já finalizada) da função compilada.
    fn porta(&mut self, chave: &(usize, Vec<T>)) -> Option<Codigo> {
        let Some(EstadoFuncao::Pronta(f)) = self.funcoes.get(chave) else {
            return None;
        };
        if let Some(c) = f.codigo {
            return Some(c);
        }
        let (alvo, porta) = (f.id, f.porta);
        let porta = match porta {
            Some(p) => p,
            None => {
                let sig = self.assinatura_porta();
                let nome = self.nome();
                let id = self
                    .modulo
                    .declare_function(&nome, Linkage::Local, &sig)
                    .ok()?;
                let mut ctx = self.modulo.make_context();
                ctx.func.signature = sig;
                let r = self.modulo.declare_func_in_func(alvo, &mut ctx.func);
                let cfg = self.modulo.target_config();
                gerar::gerar_porta(&mut ctx.func, &mut self.fbc, cfg, &chave.1, r);
                let ok = self.modulo.define_function(id, &mut ctx).is_ok();
                self.modulo.clear_context(&mut ctx);
                if !ok {
                    return None;
                }
                self.pendente = true;
                if let Some(EstadoFuncao::Pronta(f)) = self.funcoes.get_mut(chave) {
                    f.porta = Some(id);
                }
                id
            }
        };
        if !self.finalizar() {
            return None;
        }
        let p = self.modulo.get_finalized_function(porta);
        // SAFETY: a porta foi gerada com a assinatura (ctx, buf) -> u32 na
        // convenção de chamada padrão da plataforma, que é a de `extern "C"`.
        let c: Codigo = unsafe { std::mem::transmute::<*const u8, Codigo>(p) };
        if let Some(EstadoFuncao::Pronta(f)) = self.funcoes.get_mut(chave) {
            f.codigo = Some(c);
        }
        Some(c)
    }

    /// Executa `funcao` com `args` em código nativo, compilando-a na
    /// primeira vez para esses tipos de argumento. Com `Feito`, devolve o
    /// resultado e os contadores que a execução somou; não mexe na máquina.
    fn executar_funcao(
        &mut self,
        vm: &Vm,
        funcao: &Rc<Closure>,
        args: &[Valor],
    ) -> Resposta<(Valor, Ctx)> {
        let proto = &funcao.proto;
        if !funcao.capturas.is_empty() || proto.variadico || args.len() != proto.aridade as usize {
            return Resposta::Nunca;
        }
        let Some(tipos) = tipos_dos_argumentos(args) else {
            return sem_valor(self.desistir(proto));
        };
        let chave_atalho = (Rc::as_ptr(proto) as usize, tipos);
        let (codigo, retorno, valem) = match &self.ultimo {
            Some((k, c, r, d)) if *k == chave_atalho => {
                (*c, *r, d.is_empty() || dependencias_valem(vm, d))
            }
            _ => {
                if !self.atalhos.contains_key(&chave_atalho) {
                    let tipos_args: Vec<T> = args.iter().map(tipo_de).collect();
                    let Some((_, retorno, deps)) = self.compilar_funcao(vm, proto, &tipos_args)
                    else {
                        return sem_valor(self.desistir(proto));
                    };
                    let chave = (Rc::as_ptr(proto) as usize, tipos_args);
                    let Some(codigo) = self.porta(&chave) else {
                        return Resposta::Nunca;
                    };
                    self.atalhos.insert(
                        chave_atalho,
                        Atalho {
                            codigo,
                            retorno,
                            deps: deps.into(),
                        },
                    );
                }
                let a = &self.atalhos[&chave_atalho];
                let r = (
                    a.codigo,
                    a.retorno,
                    a.deps.is_empty() || dependencias_valem(vm, &a.deps),
                );
                let d = a.deps.clone();
                self.ultimo = Some((chave_atalho, r.0, r.1, d));
                r
            }
        };
        if !valem {
            return Resposta::Depois;
        }
        // até 3 argumentos (o caso comum das funções passadas a `mapear`,
        // `filtrar` e `reduzir`), sem zerar os 17 lugares
        let mut pequeno = [0u64; 4];
        let mut grande;
        let buf: &mut [u64] = if args.len() < pequeno.len() {
            &mut pequeno
        } else {
            grande = [0u64; 17];
            &mut grande
        };
        for (i, v) in args.iter().enumerate() {
            buf[i] = codificar(v);
        }
        let mut ctx = Ctx::novo(vm);
        if codigo(&mut ctx, buf.as_mut_ptr()) != 0 {
            return Resposta::Nunca;
        }
        Resposta::Feito((decodificar(buf[0], retorno), ctx))
    }

    fn desistir(&mut self, proto: &Rc<Proto>) -> Resposta<()> {
        let n = self.falhas.entry(Rc::as_ptr(proto) as usize).or_insert(0);
        *n += 1;
        if *n >= 4 {
            Resposta::Nunca
        } else {
            Resposta::Depois
        }
    }

    fn compilar_regiao(
        &mut self,
        vm: &Vm,
        proto: &Rc<Proto>,
        base: usize,
        alvo: usize,
    ) -> Option<Regiao> {
        let nlocais = (proto.nlocais as usize).max(proto.aridade as usize);
        let locais: Vec<T> = vm.pilha[base..base + nlocais]
            .iter()
            .enumerate()
            .map(|(i, v)| tipo_de_variavel(v, i))
            .collect();
        let mut s = Sessao {
            vm,
            nat: self,
            deps: Vec::new(),
            ids: HashMap::new(),
        };
        let mut an = Analisador::novo(proto, &mut s, false, locais);
        let ok = an.analisar(alvo, None);
        let analise = std::mem::take(&mut an.a);
        drop(an);
        let (mut deps, ids) = (s.deps, s.ids);
        if std::env::var_os("GANDR_NATIVO_DEPURAR").is_some() {
            let r = if ok.is_ok() {
                "compila"
            } else {
                "fica no interpretador"
            };
            eprintln!(
                "nativo: laço na posição {alvo} {r}; volta ao interpretador em {:?}",
                analise.saidas
            );
        }
        ok.ok()?;
        if analise.saidas.contains(&alvo) {
            return None;
        }
        // Só vale compilar se o código nativo consegue dar a volta: algum
        // salto de volta ao começo do laço tem de ficar dentro da região.
        // Sem isso toda entrada sai antes da primeira volta e só custa.
        let volta = analise.estados.iter().enumerate().any(|(ip, e)| {
            e.is_some()
                && ip >= alvo
                && !analise.saidas.contains(&ip)
                && proto.codigo.get(ip).and_then(analise::alvo) == Some(alvo)
        });
        if !volta {
            return None;
        }
        let sig = self.assinatura_porta();
        let nome = self.nome();
        let id = self
            .modulo
            .declare_function(&nome, Linkage::Local, &sig)
            .ok()?;
        let mut ctx = self.modulo.make_context();
        ctx.func.signature = sig;
        let mut refs = HashMap::new();
        for (&ip, (g, a, _)) in &analise.chamadas {
            let fid = ids[&(*g, a.clone())];
            refs.insert(ip, self.modulo.declare_func_in_func(fid, &mut ctx.func));
        }
        let cfg = self.modulo.target_config();
        let saidas = gerar::gerar(
            &mut ctx.func,
            &mut self.fbc,
            cfg,
            proto,
            &analise,
            Modo::Regiao,
            alvo,
            &refs,
        );
        let ok = self.modulo.define_function(id, &mut ctx).is_ok();
        self.modulo.clear_context(&mut ctx);
        if !ok {
            return None;
        }
        self.pendente = true;
        deps.sort_unstable();
        deps.dedup();
        self.vivos.push(proto.clone());
        Some(Regiao {
            entrada: analise.entrada.clone(),
            globais: analise.globais.clone(),
            nlocais,
            altura: analise.altura,
            mistas: !analise.mistas.is_empty(),
            id,
            codigo: None,
            saidas,
            deps,
            entradas: 0,
            passos: 0,
            desligada: false,
        })
    }
}

impl Drop for Nativo {
    /// Com `GANDR_NATIVO_RELATO`, conta no fim o que rodou em código nativo.
    fn drop(&mut self) {
        if std::env::var_os("GANDR_NATIVO_RELATO").is_none() {
            return;
        }
        let funcoes = self
            .funcoes
            .values()
            .filter(|f| matches!(f, EstadoFuncao::Pronta(_)))
            .count();
        let recusadas = self
            .funcoes
            .values()
            .filter(|f| matches!(f, EstadoFuncao::Falhou))
            .count();
        eprintln!("nativo: {funcoes} funções compiladas, {recusadas} recusadas");
        for ((_, alvo), v) in &self.regioes {
            for r in v {
                eprintln!(
                    "nativo: laço na posição {alvo}: {} entradas, {} passos{}",
                    r.entradas,
                    r.passos,
                    if r.desligada { ", desligado" } else { "" }
                );
            }
        }
    }
}

impl Acelerador for Nativo {
    fn chamada(&mut self, vm: &mut Vm, funcao: &Rc<Closure>, nargs: usize) -> Resposta<()> {
        let n = vm.pilha.len();
        match self.executar_funcao(vm, funcao, &vm.pilha[n - nargs..]) {
            Resposta::Feito((v, ctx)) => {
                vm.pilha.truncate(n - nargs - 1);
                vm.pilha.push(v);
                ctx.somar_em(vm);
                Resposta::Feito(())
            }
            Resposta::Depois => Resposta::Depois,
            Resposta::Nunca => Resposta::Nunca,
        }
    }

    fn chamada_direta(
        &mut self,
        vm: &mut Vm,
        funcao: &Rc<Closure>,
        args: &[Valor],
    ) -> Resposta<Valor> {
        match self.executar_funcao(vm, funcao, args) {
            Resposta::Feito((v, ctx)) => {
                ctx.somar_em(vm);
                Resposta::Feito(v)
            }
            Resposta::Depois => Resposta::Depois,
            Resposta::Nunca => Resposta::Nunca,
        }
    }

    fn laco(
        &mut self,
        vm: &mut Vm,
        funcao: &Rc<Closure>,
        base: usize,
        alvo: usize,
    ) -> Resposta<usize> {
        let proto = &funcao.proto;
        let nlocais = (proto.nlocais as usize).max(proto.aridade as usize);
        if vm.pilha.len() != base + nlocais {
            return Resposta::Nunca;
        }
        let chave = (Rc::as_ptr(proto) as usize, alvo);
        let achada = self
            .regioes
            .get(&chave)
            .and_then(|v| v.iter().position(|r| r.serve(vm, base)));
        let k = match achada {
            Some(k) if self.regioes[&chave][k].desligada => return Resposta::Nunca,
            Some(k) => k,
            None => {
                // até três versões do laço (para tipos diferentes nas
                // variáveis), contando as tentativas que não deram: cada
                // tentativa analisa a função de novo
                let ja = self.regioes.get(&chave).map_or(0, Vec::len);
                let falhou = self.falhas_laco.get(&chave).copied().unwrap_or(0);
                if ja + falhou as usize >= 3 {
                    return Resposta::Nunca;
                }
                let Some(r) = self.compilar_regiao(vm, proto, base, alvo) else {
                    *self.falhas_laco.entry(chave).or_insert(0) += 1;
                    return if ja == 0 {
                        Resposta::Nunca
                    } else {
                        Resposta::Depois
                    };
                };
                let v = self.regioes.entry(chave).or_default();
                v.push(r);
                v.len() - 1
            }
        };
        if !self.finalizar() {
            return Resposta::Nunca;
        }
        let r = &mut self.regioes.get_mut(&chave).unwrap()[k];
        let codigo = match r.codigo {
            Some(c) => c,
            None => {
                let p = self.modulo.get_finalized_function(r.id);
                // SAFETY: a região foi gerada com a assinatura
                // (ctx, buf) -> u32 na convenção de chamada padrão da
                // plataforma, que é a de `extern "C"`.
                let c: Codigo = unsafe { std::mem::transmute::<*const u8, Codigo>(p) };
                r.codigo = Some(c);
                c
            }
        };
        let nvars = r.entrada.len();
        let mut buf = std::mem::take(&mut self.rascunho);
        buf.clear();
        let tipos = nvars + r.altura + 1;
        buf.resize(if r.mistas { tipos + nvars } else { tipos }, 0);
        for (b, v) in buf.iter_mut().zip(&vm.pilha[base..base + r.nlocais]) {
            *b = codificar(v);
        }
        for (j, &g) in r.globais.iter().enumerate() {
            if let Some(v) = vm.globais.get(g as usize) {
                buf[r.nlocais + j] = codificar(v);
            }
        }
        let mut ctx = Ctx::novo(vm);
        let s = codigo(&mut ctx, buf.as_mut_ptr());
        let Some(saida) = r.saidas.get(s as usize) else {
            self.rascunho = buf;
            return Resposta::Nunca;
        };
        for &(i, t) in &saida.vars {
            // variável mista: o tipo da última escrita (0: não foi escrita)
            let t = match t {
                T::Indef => match buf[tipos + i] {
                    1 => T::Int,
                    2 => T::Real,
                    3 => T::Bool,
                    _ => continue,
                },
                t => t,
            };
            let v = decodificar(buf[i], t);
            let lugar = if i < r.nlocais {
                &mut vm.pilha[base + i]
            } else {
                &mut vm.globais[r.globais[i - r.nlocais] as usize]
            };
            let velho = std::mem::replace(lugar, v);
            gandr_vm::memoria::soltar(velho);
        }
        for (d, &t) in saida.pilha.iter().enumerate() {
            let v = match t {
                T::Func(g) => vm.globais[g as usize].clone(),
                T::Vet(i, _) if (i as usize) < r.nlocais => vm.pilha[base + i as usize].clone(),
                T::Vet(i, _) => vm.globais[r.globais[i as usize - r.nlocais] as usize].clone(),
                _ => decodificar(buf[nvars + d], t),
            };
            vm.pilha.push(v);
        }
        ctx.somar_em(vm);
        let ip = saida.ip;
        // laços que saem logo para o interpretador não compensam a troca
        r.entradas += 1;
        r.passos += ctx.passos;
        if r.entradas >= 64 && r.passos < r.entradas * 48 {
            r.desligada = true;
        }
        self.rascunho = buf;
        Resposta::Feito(ip)
    }
}
