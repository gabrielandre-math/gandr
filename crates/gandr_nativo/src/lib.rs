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

use analise::{Analisador, Contexto, Elem, T, VET_CAMPO};
use cranelift_codegen::ir::{AbiParam, Signature};
use cranelift_codegen::settings::{self, Configurable};
use cranelift_frontend::FunctionBuilderContext;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{FuncId, Linkage, Module};
use gandr_bytecode::Proto;
use gandr_vm::acelerador::{Acelerador, Resposta, Seguidas};
use gandr_vm::valor::{Chave, ClasseRt, Closure, Dic, Iterador, Objeto, Valor};
use gandr_vm::{Txt, Vm};
use gerar::{tipo_cl, Modo, Saida};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::rc::{Rc, Weak};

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

/// Tipos dos argumentos para achar o código já compilado: 2 bits cada (até
/// 16 argumentos; zero é objeto) e o número de série da classe dos dois
/// primeiros objetos (no máximo dois).
type Tipos = (u64, [u64; 2]);

fn tipos_dos_argumentos(args: &[Valor]) -> Option<Tipos> {
    if args.len() > 16 {
        return None;
    }
    let mut k = 0u64;
    let mut classes = [0u64; 2];
    let mut nobj = 0;
    for (i, v) in args.iter().enumerate() {
        let t = match v {
            Valor::Inteiro(_) => 1,
            Valor::Real(_) => 2,
            Valor::Logico(_) => 3,
            Valor::Objeto(o) if o.variante.is_none() && nobj < 2 => {
                classes[nobj] = o.classe.serial;
                nobj += 1;
                0
            }
            Valor::Vetor(vet) => 4 + elem_do_vetor(vet)? as u64,
            _ => return None,
        };
        k |= t << (3 * i);
    }
    Some((k, classes))
}

/// Até 3 argumentos só de números e lógicos: o tipo de cada um.
type Padrao = (usize, [u8; 3]);

fn etiqueta_escalar(v: &Valor) -> u8 {
    match v {
        Valor::Inteiro(_) => 1,
        Valor::Real(_) => 2,
        Valor::Logico(_) => 3,
        _ => 0,
    }
}

fn padrao_escalar(args: &[Valor]) -> Option<Padrao> {
    if args.len() > 3 {
        return None;
    }
    let mut p = [0u8; 3];
    for (e, a) in p.iter_mut().zip(args) {
        *e = etiqueta_escalar(a);
        if *e == 0 {
            return None;
        }
    }
    Some((args.len(), p))
}

/// Percorre o resto do lote chamando o código direto enquanto os argumentos
/// seguem o mesmo padrão. `true` quando acabou; `false` quando o resto fica
/// com o caminho geral (padrão diferente, falha ou resultado não lógico no
/// filtrar), que refaz o item atual do começo.
fn lote_escalar(
    ctx: &mut Ctx,
    codigo: Codigo,
    retorno: T,
    p: &Padrao,
    l: gandr_vm::acelerador::Lote<'_>,
) -> bool {
    use gandr_vm::acelerador::ModoLote;
    let reduzir = l.modo == ModoLote::Reduzir;
    if p.0 != 1 + reduzir as usize {
        return false;
    }
    let mut buf = [0u64; 4];
    loop {
        let Some(x) = l.itens.get(*l.i) else {
            return true;
        };
        if reduzir {
            match l.acc {
                Some(a) if etiqueta_escalar(a) == p.1[0] => buf[0] = codificar(a),
                _ => return false,
            }
            if etiqueta_escalar(x) != p.1[1] {
                return false;
            }
            buf[1] = codificar(x);
        } else {
            if etiqueta_escalar(x) != p.1[0] {
                return false;
            }
            buf[0] = codificar(x);
        }
        let antes = ctx.contagem();
        if codigo(ctx, buf.as_mut_ptr()) != 0 {
            ctx.restaurar(antes);
            return false;
        }
        let v = decodificar(buf[0], retorno);
        match l.modo {
            ModoLote::Mapear => l.r.push(v),
            ModoLote::Filtrar => match v {
                Valor::Logico(b) => {
                    if b {
                        l.r.push(x.clone());
                    }
                }
                _ => {
                    ctx.restaurar(antes);
                    return false;
                }
            },
            ModoLote::Reduzir => *l.acc = Some(v),
        }
        if ctx.eventos != 0 {
            ctx.aplicar_eventos();
        }
        *l.i += 1;
    }
}

fn mesmo_padrao(p: &Padrao, args: &[Valor]) -> bool {
    args.len() == p.0
        && args
            .iter()
            .zip(&p.1)
            .all(|(a, &e)| etiqueta_escalar(a) == e)
}

/// Tipo dos elementos de um vetor que entra numa função nativa, pelo
/// primeiro (o vazio conta como de inteiros). Os outros são conferidos a
/// cada leitura e escrita.
fn elem_do_vetor(vet: &RefCell<gandr_vm::Lista>) -> Option<Elem> {
    let v = vet.try_borrow().ok()?;
    match v.first() {
        None => Some(Elem::Int),
        Some(x) => Elem::de(tipo_de(x)),
    }
}

/// Uma classe que o código nativo conhece: os objetos dela entram como
/// [`T::Obj`] com o número dela na lista.
struct Forma {
    /// Fraca: o acelerador não segura a classe (nem muda a contagem de
    /// referências que o interpretador vê).
    classe: Weak<ClasseRt>,
    serial: u64,
    /// Tipo de cada campo num objeto visto (o primeiro que a apresentou).
    campos: Vec<T>,
}

/// Caminho curto de uma função já compilada para uns tipos de argumentos.
struct Atalho {
    codigo: Codigo,
    retorno: T,
    deps: Rc<[(u32, usize)]>,
}

/// Os últimos atalhos usados, para a mesma função chamada muitas vezes
/// seguidas (as funções passadas a `mapear`, `filtrar` e `reduzir`, ou um
/// método chamado para objetos de poucas classes alternadas) não procurar
/// no mapa a cada chamada. Atalhos nunca saem do mapa, então a cópia vale.
type UltimoAtalho = [Option<((usize, Tipos), Codigo, T, Rc<[(u32, usize)]>)>; 4];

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
    /// Objetos que os quadros das funções nativas soltaram na volta
    /// ([`anotar_solto`]): o coletor fica sabendo deles só se a execução
    /// der certo. `eventos` conta todos, repetidos inclusive.
    pub eventos: u64,
    /// Trocas de elementos (`vetor.trocar`), que o interpretador conta.
    pub trocas: u64,
    /// Objetos criados (`novo` numa função) e quantos números de objeto
    /// eles usaram, depois do último da máquina (`id_base`).
    pub alocacoes: u64,
    pub ids: u64,
    pub id_base: u64,
    /// Diferente de zero: o laço sai na próxima volta, para o coletor rodar
    /// (muitos objetos criados desde a entrada).
    pub pausa: u64,
    pub soltos: Vec<usize>,
    /// Num laço: objetos criados (com os eventos que a volta do construtor
    /// contaria) e valores tirados de campos, vivos até o fim do laço.
    pub vivos: Vec<(Valor, u64)>,
    /// O construtor simples e o molde da última classe criada com `novo`.
    novo_cache: Option<(
        *const ClasseRt,
        Rc<gandr_vm::valor::ConstrutorSimples>,
        Rc<gandr_vm::valor::MoldeCampos>,
    )>,
}

// as posições que o código gerado usa
const _: () = {
    assert!(std::mem::offset_of!(Ctx, eventos) == gerar::OFS_EVENTOS as usize);
    assert!(std::mem::offset_of!(Ctx, trocas) == gerar::OFS_TROCAS as usize);
    assert!(std::mem::offset_of!(Ctx, alocacoes) == gerar::OFS_ALOCACOES as usize);
    assert!(std::mem::offset_of!(Ctx, ids) == gerar::OFS_IDS as usize);
    assert!(std::mem::offset_of!(Ctx, pausa) == gerar::OFS_PAUSA as usize);
};

static SEM_PARADA: u8 = 0;

thread_local! {
    /// Iteradores que um laço criou (`para cada` que recomeça): vivos até a
    /// volta ao interpretador, que fica com uma referência ao último. Fora
    /// do `Ctx` para ele continuar pequeno (vai e volta por valor a cada
    /// chamada nativa).
    static ITERS: RefCell<Vec<Rc<RefCell<Iterador>>>> = const { RefCell::new(Vec::new()) };
}

/// Funções nativas aninhadas além dos quadros do interpretador: protege a
/// pilha do Rust (o interpretador guarda os quadros no montão).
const PROFUNDIDADE_NATIVA: usize = 20_000;

impl Ctx {
    /// Um estado sem execução, que [`Ctx::preparar`] completa só quando o
    /// código nativo vai mesmo rodar.
    fn vazio() -> Ctx {
        Ctx {
            passos: 0,
            comparacoes: 0,
            atribuicoes: 0,
            chamadas: 0,
            prof: 0,
            limite: 0,
            parada: &SEM_PARADA as *const u8,
            erro: 0,
            acessos: 0,
            tmp: 0,
            eventos: 0,
            trocas: 0,
            alocacoes: 0,
            ids: 0,
            id_base: 0,
            pausa: 0,
            soltos: Vec::new(),
            vivos: Vec::new(),
            novo_cache: None,
        }
    }

    fn contagem(&self) -> [u64; 8] {
        [
            self.passos,
            self.comparacoes,
            self.atribuicoes,
            self.chamadas,
            self.acessos,
            self.trocas,
            self.alocacoes,
            self.ids,
        ]
    }

    fn restaurar(&mut self, c: [u64; 8]) {
        [
            self.passos,
            self.comparacoes,
            self.atribuicoes,
            self.chamadas,
            self.acessos,
            self.trocas,
            self.alocacoes,
            self.ids,
        ] = c;
        self.soltos.clear();
        self.eventos = 0;
        self.erro = 0;
    }

    fn preparar(&mut self, vm: &Vm) {
        self.id_base = vm.ultimo_id();
        let prof = vm.profundidade();
        self.prof = prof as i64;
        self.limite = vm.limite_chamadas.min(prof + PROFUNDIDADE_NATIVA) as i64;
        if let Some(p) = &vm.parada {
            self.parada = p.as_ptr() as *const u8;
        }
    }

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
            eventos: 0,
            trocas: 0,
            alocacoes: 0,
            ids: 0,
            id_base: vm.ultimo_id(),
            pausa: 0,
            soltos: Vec::new(),
            vivos: Vec::new(),
            novo_cache: None,
        }
    }

    /// Passa ao coletor os objetos soltos durante a execução, como os
    /// quadros do interpretador teriam feito.
    fn aplicar_eventos(&mut self) {
        for (v, n) in &self.vivos {
            if let (Valor::Objeto(o), 1..) = (v, *n) {
                gandr_vm::coletor::objeto_solto(o);
                gandr_vm::coletor::contar_eventos(n - 1);
            }
        }
        if self.eventos == 0 {
            return;
        }
        for &p in &self.soltos {
            let p = p as *const Objeto;
            // SAFETY: `p` é o endereço de um objeto que continua vivo (um
            // argumento ou um campo de um argumento da execução, e nada foi
            // escrito nela); a contagem sobe antes de montar o `Rc`.
            let o = unsafe {
                Rc::increment_strong_count(p);
                Rc::from_raw(p)
            };
            gandr_vm::coletor::objeto_solto(&o);
        }
        gandr_vm::coletor::contar_eventos(self.eventos - self.soltos.len() as u64);
        self.soltos.clear();
        self.eventos = 0;
    }

    fn somar_em(&self, vm: &mut Vm) {
        vm.contadores.passos += self.passos;
        vm.contadores.comparacoes += self.comparacoes;
        vm.contadores.atribuicoes += self.atribuicoes;
        vm.contadores.chamadas += self.chamadas;
        vm.contadores.acessos += self.acessos;
        vm.contadores.trocas += self.trocas;
        vm.contadores.alocacoes += self.alocacoes;
        vm.avancar_ids(self.ids);
    }
}

/// Lê `vet[k]` para o código nativo de um laço: devolve 1 e deixa o valor
/// em `ctx.tmp` quando a posição existe e o elemento é do tipo `tipo`
/// ([`Elem`]); senão devolve 0 e o laço sai para o interpretador.
pub(crate) extern "C" fn ler_elemento(
    ctx: *mut Ctx,
    vet: *const RefCell<gandr_vm::Lista>,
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

/// A chave de dicionário de um inteiro (`tipo` 0) ou de um texto
/// emprestado (`tipo` 1, o endereço do texto), sem contar referência: não
/// pode ser solta.
fn chave_emprestada(k: u64, tipo: u32) -> std::mem::ManuallyDrop<Chave> {
    std::mem::ManuallyDrop::new(match tipo {
        0 => Chave::Inteiro(k as i64),
        // SAFETY: o texto é de uma variável ou de um vetor de textos que o
        // laço não troca, vivo enquanto o código nativo roda.
        _ => Chave::Texto(std::mem::ManuallyDrop::into_inner(unsafe {
            Txt::emprestado(k as usize)
        })),
    })
}

/// Atalho das chaves de texto: o mesmo texto (o mesmo bloco) no mesmo
/// dicionário costuma voltar muitas vezes num laço (como na contagem de
/// palavras). Cada vaga guarda dicionário, endereço do texto e posição da
/// entrada; a posição só vale se a entrada ainda tiver aquele mesmo bloco
/// como chave (conferido a cada uso), então nada precisa ser limpo.
type Vagas = [(usize, u64, u32); 64];

thread_local! {
    static ATALHO_TEXTO: RefCell<Vagas> = const { RefCell::new([(0, 0, 0); 64]) };
}

fn vaga(d: usize, k: u64) -> usize {
    ((k >> 4) ^ (d >> 4) as u64) as usize & 63
}

/// A posição da chave de texto `k` em `d`, pelo atalho ou pelo índice.
fn posicao_texto(d: &Dic, end: usize, k: u64) -> Option<usize> {
    let (dd, kk, pos) = ATALHO_TEXTO.with_borrow(|v| v[vaga(end, k)]);
    if dd == end && kk == k {
        if let Some((Valor::Texto(t), _)) = d.entradas.get(pos as usize) {
            if Txt::endereco(t) as u64 == k {
                return Some(pos as usize);
            }
        }
    }
    let pos = d.posicao(&chave_emprestada(k, 1))?;
    anotar_texto(end, k, pos);
    Some(pos)
}

fn anotar_texto(end: usize, k: u64, pos: usize) {
    if let Ok(p) = u32::try_from(pos) {
        ATALHO_TEXTO.with_borrow_mut(|v| v[vaga(end, k)] = (end, k, p));
    }
}

/// Os bits de um valor do tipo `el`, se ele for desse tipo.
fn bits_de(v: &Valor, el: u32) -> Option<u64> {
    Some(match (v, el) {
        (Valor::Inteiro(n), 0) => *n as u64,
        (Valor::Real(x), 1) => x.to_bits(),
        (Valor::Logico(b), 2) => *b as u64,
        _ => return None,
    })
}

/// O valor do tipo `el` com estes bits.
fn valor_de(x: u64, el: u32) -> Valor {
    match el {
        0 => Valor::Inteiro(x as i64),
        1 => Valor::Real(f64::from_bits(x)),
        _ => Valor::Logico(x as u8 != 0),
    }
}

/// Lê `d[k]` para o código nativo de um laço. Com `padrao` (o
/// `d.obter(k, padrao)`), a chave ausente dá o padrão; sem ele, não dá
/// (zero: o interpretador refaz e dá o erro). Um valor de outro tipo também
/// não dá.
pub(crate) extern "C" fn dic_ler(
    ctx: *mut Ctx,
    d: *const RefCell<Dic>,
    k: u64,
    tipo_chave: u32,
    el: u32,
    padrao: u64,
    tem_padrao: u32,
) -> u32 {
    // SAFETY: `d` é o dicionário de uma variável que o laço não troca, vivo
    // enquanto o código nativo roda. `ctx` é o do laço.
    let end = d as usize;
    let (d, ctx) = unsafe { (&*d, &mut *ctx) };
    let Ok(d) = d.try_borrow() else {
        return 0;
    };
    let achado = if tipo_chave == 1 {
        posicao_texto(&d, end, k).map(|p| &d.entradas[p].1)
    } else {
        d.obter(&chave_emprestada(k, 0))
    };
    ctx.tmp = match achado {
        Some(v) => match bits_de(v, el) {
            Some(b) => b,
            None => return 0,
        },
        None if tem_padrao != 0 => padrao,
        None => return 0,
    };
    1
}

/// Escreve `d[k] = x` para o código nativo de um laço (`x` com os bits do
/// tipo `el`). A chave nova entra com uma referência a mais do texto.
pub(crate) extern "C" fn dic_guardar(
    d: *const RefCell<Dic>,
    k: u64,
    tipo_chave: u32,
    x: u64,
    el: u32,
) -> u32 {
    let end = d as usize;
    // SAFETY: como em `dic_ler`.
    let d = unsafe { &*d };
    let Ok(mut d) = d.try_borrow_mut() else {
        return 0;
    };
    let v = valor_de(x, el);
    if tipo_chave == 1 {
        if let Some(p) = posicao_texto(&d, end, k) {
            d.entradas[p].1 = v;
            return 1;
        }
    }
    let c = chave_emprestada(k, tipo_chave);
    if tipo_chave == 0 {
        if let Some(lugar) = d.valor_mut(&c) {
            *lugar = v;
            return 1;
        }
    }
    let chave = match &*c {
        Chave::Texto(t) => Valor::Texto(t.clone()),
        _ => Valor::Inteiro(k as i64),
    };
    let pos = d.len();
    d.inserir(Chave::clone(&c), chave, v);
    if tipo_chave == 1 {
        anotar_texto(end, k, pos);
    }
    1
}

/// Escreve `vet[k] = x` para o código nativo de um laço (`x` com os bits do
/// tipo `tipo`): devolve 1, ou 0 sem escrever nada se a posição não existe.
pub(crate) extern "C" fn guardar_elemento(
    vet: *const RefCell<gandr_vm::Lista>,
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

/// Escritas em vetores feitas por funções nativas. Uma função que desiste
/// é refeita do começo pelo interpretador, então o que ela escreveu nos
/// vetores precisa voltar ao que era. Cada chamada que entra no código
/// nativo vinda do interpretador (ou de um laço) abre um marco com os
/// vetores que ela recebe, os únicos que o código dela alcança; cada escrita
/// anota o endereço e os bits velhos. Com escritas demais, o marco troca a
/// lista por uma cópia dos vetores como estavam na entrada.
struct Escritas {
    anotadas: Vec<Anotacao>,
    marcos: Vec<Marco>,
    /// O marco de cima já tem as cópias: nada a anotar.
    copiado: bool,
}

/// Uma mudança num vetor, com o que desfaz.
enum Anotacao {
    /// `vet[k]` tinha os bits `bits` na palavra `ofs` (0 para lógicos, que
    /// anotam a palavra inteira, 8 para os outros).
    Escrita {
        vet: usize,
        k: usize,
        ofs: u8,
        bits: u64,
    },
    /// Um elemento entrou no fim.
    Inclusao { vet: usize },
    /// O último elemento saiu: os bits e o tipo dele.
    Remocao { vet: usize, bits: u64, el: u8 },
    /// O primeiro elemento saiu: os bits e o tipo dele.
    RemocaoInicio { vet: usize, bits: u64, el: u8 },
    /// Dois elementos trocaram de lugar.
    Troca { vet: usize, i: usize, j: usize },
    /// O campo `k` do objeto `obj` tinha `velho` (que fica vivo aqui até o
    /// fim da chamada: o código pode ainda ter o endereço dele).
    Campo { obj: usize, k: usize, velho: Valor },
    /// Um objeto criado pelo código, vivo aqui até o fim da chamada; no fim,
    /// conta `eventos` para o coletor, como a volta do construtor contaria.
    Novo { obj: Rc<Objeto>, eventos: u64 },
}

impl Anotacao {
    /// Desfaz a mudança (a função desistiu).
    fn desfazer(self) {
        let vet = match self {
            Anotacao::Escrita { vet, .. }
            | Anotacao::Inclusao { vet }
            | Anotacao::Remocao { vet, .. }
            | Anotacao::RemocaoInicio { vet, .. }
            | Anotacao::Troca { vet, .. } => vet,
            Anotacao::Campo { obj, k, velho } => {
                // SAFETY: o objeto segue vivo (desfeito na ordem contrária, o
                // que o segurava ainda está nas anotações ou no programa).
                let o = unsafe { &*(obj as *const Objeto) };
                if let Ok(mut c) = o.campos.try_borrow_mut() {
                    if let Some(lugar) = c.get_mut(k) {
                        let agora = std::mem::replace(lugar, velho);
                        drop(c);
                        drop(agora);
                    }
                }
                return;
            }
            Anotacao::Novo { .. } => return,
        };
        // SAFETY: o vetor é de um argumento ou de um campo de um argumento da
        // chamada que abriu o marco, vivo até o fim dela.
        let vet = unsafe { &*(vet as *const RefCell<gandr_vm::Lista>) };
        let Ok(mut v) = vet.try_borrow_mut() else {
            return;
        };
        match self {
            Anotacao::Escrita { k, ofs, bits, .. } => {
                if let Some(lugar) = v.get_mut(k) {
                    let end = (lugar as *mut Valor as usize) + ofs as usize;
                    // SAFETY: o elemento tem o mesmo tipo de quando foi escrito.
                    unsafe { std::ptr::write(end as *mut u64, bits) };
                }
            }
            Anotacao::Inclusao { .. } => {
                v.pop();
            }
            Anotacao::Remocao { bits, el, .. } => v.push(valor_de_bits(bits, el as u32)),
            Anotacao::RemocaoInicio { bits, el, .. } => v.insert(0, valor_de_bits(bits, el as u32)),
            Anotacao::Troca { i, j, .. } => {
                if i < v.len() && j < v.len() {
                    v.swap(i, j);
                }
            }
            Anotacao::Campo { .. } | Anotacao::Novo { .. } => {}
        }
    }

    /// A chamada deu certo: o que fica para depois dela.
    fn confirmar(self) {
        if let Anotacao::Novo { obj, eventos } = self {
            gandr_vm::coletor::objeto_solto(&obj);
            gandr_vm::coletor::contar_eventos(eventos.saturating_sub(1));
        }
    }
}

fn valor_de_bits(x: u64, tipo: u32) -> Valor {
    match tipo {
        0 => Valor::Inteiro(x as i64),
        1 => Valor::Real(f64::from_bits(x)),
        _ => Valor::Logico(x != 0),
    }
}

struct Marco {
    inicio: usize,
    /// Há anotações com valores (campos e objetos novos): o fecho as tira
    /// da lista antes de soltar.
    valores: bool,
    vetores: Vec<*const RefCell<gandr_vm::Lista>>,
    copias: Option<Vec<Vec<Valor>>>,
}

/// Anotações de um marco antes de trocar pelas cópias.
const MAX_ANOTADAS: usize = 1 << 16;

thread_local! {
    static ESCRITAS: RefCell<Escritas> = const {
        RefCell::new(Escritas { anotadas: Vec::new(), marcos: Vec::new(), copiado: false })
    };
}

pub(crate) extern "C" fn escritas_abrir() {
    ESCRITAS.with_borrow_mut(|e| {
        let inicio = e.anotadas.len();
        e.marcos.push(Marco {
            inicio,
            valores: false,
            vetores: Vec::new(),
            copias: None,
        });
        e.copiado = false;
    });
}

pub(crate) extern "C" fn escritas_vetor(vet: *const RefCell<gandr_vm::Lista>) {
    ESCRITAS.with_borrow_mut(|e| {
        if let Some(m) = e.marcos.last_mut() {
            if !m.vetores.contains(&vet) {
                m.vetores.push(vet);
            }
        }
    });
}

/// Fecha o marco de cima; com `falhou`, desfaz as escritas dele.
pub(crate) extern "C" fn escritas_fechar(falhou: u64) {
    // as anotações saem daqui antes de desfazer ou confirmar: soltar valores
    // pode rodar código da máquina, fora do empréstimo
    let Some((m, anotadas)) = ESCRITAS.with_borrow_mut(|e| {
        let m = e.marcos.pop()?;
        // o caso comum: deu certo e só há escritas em vetores (nada a soltar)
        let anotadas: Vec<Anotacao> = if falhou == 0 && !m.valores {
            e.anotadas.truncate(m.inicio);
            Vec::new()
        } else {
            e.anotadas.drain(m.inicio..).collect()
        };
        e.copiado = e.marcos.last().is_some_and(|m| m.copias.is_some());
        Some((m, anotadas))
    }) else {
        return;
    };
    if falhou == 0 {
        for a in anotadas {
            a.confirmar();
        }
        return;
    }
    match &m.copias {
        Some(copias) => {
            for (&vet, copia) in m.vetores.iter().zip(copias) {
                // SAFETY: o vetor veio de um argumento que segue vivo
                // na pilha de quem chamou até o fim da chamada.
                let mut v = unsafe { &*vet }.borrow_mut();
                for (lugar, x) in v.as_mut_slice().iter_mut().zip(copia) {
                    *lugar = x.clone();
                }
            }
        }
        None => {
            for a in anotadas.into_iter().rev() {
                a.desfazer();
            }
        }
    }
}

/// Anota uma mudança. Devolve 0 quando não dá para guardar (sem marco, ou
/// cópia impossível): a função desiste.
fn anotar_mudanca(a: Anotacao) -> u32 {
    match anotar(a) {
        Ok(()) => 1,
        Err(a) => {
            drop(a);
            0
        }
    }
}

/// Como [`anotar_mudanca`], devolvendo a anotação que não coube.
fn anotar(a: Anotacao) -> Result<(), Anotacao> {
    ESCRITAS.with_borrow_mut(|e| {
        let Some(m) = e.marcos.last() else {
            return Err(a);
        };
        if e.copiado {
            // as cópias desfazem só escritas nos vetores do marco
            return match a {
                Anotacao::Escrita { vet, .. } if m.vetores.iter().any(|&p| p as usize == vet) => {
                    Ok(())
                }
                a => Err(a),
            };
        }
        let valores = matches!(a, Anotacao::Campo { .. } | Anotacao::Novo { .. });
        e.anotadas.push(a);
        if valores {
            if let Some(m) = e.marcos.last_mut() {
                m.valores = true;
            }
        }
        let m = e.marcos.last().expect("marco");
        if e.anotadas.len() - m.inicio > MAX_ANOTADAS && !copiar_marco(e) {
            // a mudança ainda não foi feita: sai da lista, e a função desiste
            return Err(e.anotadas.pop().expect("anotação recém-posta"));
        }
        Ok(())
    })
}

/// Anota uma escrita em `vet[k]`: os bits velhos `bits` na palavra `ofs`.
pub(crate) extern "C" fn escritas_anotar(vet: u64, k: u64, ofs: u64, bits: u64) -> u32 {
    // o caminho de cada escrita num vetor: curto
    ESCRITAS.with_borrow_mut(|e| {
        let Some(m) = e.marcos.last() else { return 0 };
        if e.copiado {
            return m.vetores.iter().any(|&p| p as u64 == vet) as u32;
        }
        let inicio = m.inicio;
        e.anotadas.push(Anotacao::Escrita {
            vet: vet as usize,
            k: k as usize,
            ofs: ofs as u8,
            bits,
        });
        if e.anotadas.len() - inicio > MAX_ANOTADAS && !copiar_marco(e) {
            e.anotadas.pop();
            return 0;
        }
        1
    })
}

/// Troca as anotações do marco de cima por cópias dos vetores como estavam
/// na entrada (os de agora com as anotações desfeitas). Só com escritas em
/// vetores do marco.
fn copiar_marco(e: &mut Escritas) -> bool {
    let Some(m) = e.marcos.last() else {
        return false;
    };
    let mut copias = Vec::with_capacity(m.vetores.len());
    for &vet in &m.vetores {
        // SAFETY: como em `escritas_fechar`.
        let Ok(v) = unsafe { &*vet }.try_borrow() else {
            return false;
        };
        if !v
            .as_slice()
            .iter()
            .all(|x| matches!(x, Valor::Inteiro(_) | Valor::Real(_) | Valor::Logico(_)))
        {
            return false;
        }
        copias.push(v.as_slice().to_vec());
    }
    for a in e.anotadas[m.inicio..].iter().rev() {
        let &Anotacao::Escrita { vet, k, bits, .. } = a else {
            return false;
        };
        let Some(j) = m.vetores.iter().position(|&p| p as usize == vet) else {
            return false;
        };
        let Some(lugar) = copias[j].get_mut(k) else {
            return false;
        };
        *lugar = match lugar {
            Valor::Inteiro(_) => Valor::Inteiro(bits as i64),
            Valor::Real(_) => Valor::Real(f64::from_bits(bits)),
            // o lógico anota a palavra inteira, com a etiqueta no primeiro byte
            _ => Valor::Logico((bits >> 8) & 0xff != 0),
        };
    }
    let inicio = m.inicio;
    e.anotadas.truncate(inicio);
    if let Some(m) = e.marcos.last_mut() {
        m.copias = Some(copias);
    }
    e.copiado = true;
    true
}

/// Objetos criados num laço nativo antes de ele sair para o coletor rodar.
const VIVOS_NO_LACO: usize = 4096;

/// Um valor que o código nativo passa com o tipo ao lado: 0 inteiro, 1 real,
/// 2 lógico, 3 objeto (o endereço, ou zero para nulo), 4 nulo.
fn valor_com_tipo(x: u64, tipo: u32) -> Valor {
    match tipo {
        0..=2 => valor_de_bits(x, tipo),
        3 if x != 0 => {
            let p = x as *const Objeto;
            // SAFETY: o objeto é de um argumento, de um campo ou criado pela
            // chamada, vivo até aqui; a contagem sobe antes de montar o `Rc`.
            unsafe {
                Rc::increment_strong_count(p);
                Valor::Objeto(Rc::from_raw(p))
            }
        }
        _ => Valor::Nulo,
    }
}

/// `obj.campo k = x` numa função nativa (`x` com o tipo como em
/// [`valor_com_tipo`]): o valor velho fica anotado, para desfazer se a função
/// desistir. Devolve 1, ou 0 sem mudar nada.
pub(crate) extern "C" fn campo_guardar(obj: *const Objeto, k: u64, x: u64, tipo: u32) -> u32 {
    // SAFETY: o objeto é de um argumento, de um campo ou criado pela chamada.
    let o = unsafe { &*obj };
    let Ok(mut c) = o.campos.try_borrow_mut() else {
        return 0;
    };
    let Some(lugar) = c.get_mut(k as usize) else {
        return 0;
    };
    let velho = std::mem::replace(lugar, valor_com_tipo(x, tipo));
    drop(c);
    match anotar(Anotacao::Campo {
        obj: obj as usize,
        k: k as usize,
        velho,
    }) {
        Ok(()) => 1,
        Err(Anotacao::Campo { velho, .. }) => {
            let novo = o
                .campos
                .try_borrow_mut()
                .ok()
                .map(|mut c| std::mem::replace(&mut c[k as usize], velho));
            drop(novo);
            0
        }
        Err(_) => 0,
    }
}

/// `novo Classe(args)` numa função nativa, para uma classe com construtor
/// simples e molde (ver `gandr_vm::poo::novo_simples`): os argumentos vêm em
/// `n` pares (bits, tipo). Soma os contadores que o interpretador somaria e
/// devolve o endereço do objeto, vivo nas anotações até o fim da chamada (0:
/// não deu, e a função desiste).
pub(crate) extern "C" fn novo_nativo(
    ctx: *mut Ctx,
    classe: *const ClasseRt,
    args: *const u64,
    n: u64,
    laco: u64,
) -> u64 {
    // SAFETY: `ctx` é o da execução; a classe é a da global conferida na
    // entrada (viva); `args` tem `2 n` números na pilha do código.
    let (ctx, args) = unsafe { (&mut *ctx, std::slice::from_raw_parts(args, 2 * n as usize)) };
    let c = unsafe {
        Rc::increment_strong_count(classe);
        Rc::from_raw(classe)
    };
    let (s, m) = match &ctx.novo_cache {
        Some((p, s, m)) if *p == classe => (s.clone(), m.clone()),
        _ => {
            let Some((s, m)) = gandr_vm::poo::novo_simples(&c) else {
                return 0;
            };
            ctx.novo_cache = Some((classe, s.clone(), m.clone()));
            (s, m)
        }
    };
    if s.aridade != n as usize + 1 {
        return 0;
    }
    let mut campos = m.campos.clone();
    let mut a_si_mesmo = Vec::new();
    for (fonte, i) in &s.guardas {
        campos[*i] = match fonte {
            gandr_vm::valor::FonteCampo::Local(0) => {
                a_si_mesmo.push(*i);
                Valor::Nulo
            }
            gandr_vm::valor::FonteCampo::Local(j) => {
                valor_com_tipo(args[2 * (j - 1)], args[2 * (j - 1) + 1] as u32)
            }
            gandr_vm::valor::FonteCampo::Valor(v) => v.clone(),
        };
    }
    ctx.ids += 1;
    let obj = gandr_vm::poo::objeto_novo_com(c, ctx.id_base + ctx.ids, campos);
    if !a_si_mesmo.is_empty() {
        let mut cs = obj.campos.borrow_mut();
        for i in a_si_mesmo {
            cs[i] = Valor::Objeto(obj.clone());
        }
    }
    let mc = &m.contadores;
    ctx.passos += mc.passos + s.instrucoes;
    ctx.comparacoes += mc.comparacoes;
    ctx.atribuicoes += mc.atribuicoes + s.guardas.len() as u64;
    ctx.acessos += mc.acessos;
    ctx.chamadas += mc.chamadas + 1;
    ctx.trocas += mc.trocas;
    ctx.alocacoes += mc.alocacoes + 1;
    let p = Rc::as_ptr(&obj) as u64;
    let eventos = m.eventos as u64 + 1;
    if laco != 0 {
        // num laço (que não é refeito): vivo até o fim dele, que vem logo
        // quando há objetos novos demais (para o coletor rodar)
        if ctx.vivos.capacity() == 0 {
            ctx.vivos.reserve(VIVOS_NO_LACO);
        }
        ctx.vivos.push((Valor::Objeto(obj), eventos));
        if ctx.vivos.len() >= VIVOS_NO_LACO {
            ctx.pausa = 1;
        }
    } else if anotar_mudanca(Anotacao::Novo { obj, eventos }) == 0 {
        return 0;
    }
    p
}

/// `obj.campo k = x` num laço, com objeto ou nulo (`x` como em
/// [`valor_com_tipo`]): o valor velho fica vivo até o fim do laço.
pub(crate) extern "C" fn campo_guardar_laco(
    ctx: *mut Ctx,
    obj: *const Objeto,
    k: u64,
    x: u64,
    tipo: u32,
) -> u32 {
    // SAFETY: `ctx` é o da execução; o objeto é de uma variável, de um campo
    // ou criado no laço, vivo enquanto ele roda.
    let (ctx, o) = unsafe { (&mut *ctx, &*obj) };
    let Ok(mut c) = o.campos.try_borrow_mut() else {
        return 0;
    };
    let Some(lugar) = c.get_mut(k as usize) else {
        return 0;
    };
    let velho = std::mem::replace(lugar, valor_com_tipo(x, tipo));
    drop(c);
    if velho.pode_ter_ciclo() {
        ctx.vivos.push((velho, 0));
    }
    1
}

/// Os métodos de vetor que as funções nativas fazem, com as mudanças
/// anotadas (para desfazer se a função desistir): `codigo` 1 `tamanho`, 2
/// `vazio`, 3 `adicionar(a)`, 4 `removerUltimo()`, 5 `trocar(a, b)`; `el` é o
/// tipo dos elementos. Devolve 1 e o resultado em `ctx.tmp`, ou 0 sem mexer
/// em nada (o interpretador refaz a chamada e dá o erro, se houver).
pub(crate) extern "C" fn vetor_metodo(
    ctx: *mut Ctx,
    vet: *const RefCell<gandr_vm::Lista>,
    codigo: u32,
    a: u64,
    b: u64,
    el: u32,
) -> u32 {
    // SAFETY: `ctx` é o da execução; o vetor é de um campo de um argumento,
    // vivo enquanto o código roda.
    let (ctx, cel) = unsafe { (&mut *ctx, &*vet) };
    let end = vet as usize;
    let r = match codigo {
        1 | 2 => {
            let Ok(v) = cel.try_borrow() else { return 0 };
            if codigo == 1 {
                v.len() as u64
            } else {
                v.is_empty() as u64
            }
        }
        3 => {
            let Ok(mut v) = cel.try_borrow_mut() else {
                return 0;
            };
            if anotar_mudanca(Anotacao::Inclusao { vet: end }) == 0 {
                return 0;
            }
            v.push(valor_de_bits(a, el));
            0
        }
        6 => {
            let Ok(mut v) = cel.try_borrow_mut() else {
                return 0;
            };
            let bits = match (v.first(), el) {
                (Some(Valor::Inteiro(n)), 0) => *n as u64,
                (Some(Valor::Real(x)), 1) => x.to_bits(),
                (Some(Valor::Logico(x)), 2) => *x as u64,
                _ => return 0,
            };
            if anotar_mudanca(Anotacao::RemocaoInicio {
                vet: end,
                bits,
                el: el as u8,
            }) == 0
            {
                return 0;
            }
            v.remove(0);
            bits
        }
        4 => {
            let Ok(mut v) = cel.try_borrow_mut() else {
                return 0;
            };
            let bits = match (v.last(), el) {
                (Some(Valor::Inteiro(n)), 0) => *n as u64,
                (Some(Valor::Real(x)), 1) => x.to_bits(),
                (Some(Valor::Logico(x)), 2) => *x as u64,
                _ => return 0,
            };
            if anotar_mudanca(Anotacao::Remocao {
                vet: end,
                bits,
                el: el as u8,
            }) == 0
            {
                return 0;
            }
            v.pop();
            bits
        }
        5 => {
            let Ok(mut v) = cel.try_borrow_mut() else {
                return 0;
            };
            let n = v.len();
            let (i, j) = (a as i64, b as i64);
            if i < 0 || j < 0 || i as usize >= n || j as usize >= n {
                return 0;
            }
            let (i, j) = (i as usize, j as usize);
            if anotar_mudanca(Anotacao::Troca { vet: end, i, j }) == 0 {
                return 0;
            }
            v.swap(i, j);
            ctx.trocas += 1;
            ctx.acessos += 4;
            ctx.atribuicoes += 2;
            0
        }
        _ => return 0,
    };
    ctx.tmp = r;
    1
}

/// `vet.adicionar(x)` para o código nativo de um laço: devolve 1, ou 0 sem
/// mexer em nada se o vetor está emprestado.
pub(crate) extern "C" fn adicionar_elemento(
    vet: *const RefCell<gandr_vm::Lista>,
    _k: i64,
    x: u64,
    tipo: u32,
) -> u32 {
    // SAFETY: como em `ler_elemento`.
    let vet = unsafe { &*vet };
    let Ok(mut v) = vet.try_borrow_mut() else {
        return 0;
    };
    v.push(match tipo {
        0 => Valor::Inteiro(x as i64),
        1 => Valor::Real(f64::from_bits(x)),
        _ => Valor::Logico(x != 0),
    });
    1
}

/// Lê o campo `k` do objeto `obj` para o código nativo de uma função:
/// devolve 1 e deixa o valor em `ctx.tmp` quando ele é do tipo `tipo` (0
/// inteiro, 1 real, 2 lógico, 3 objeto comum da classe de série `serial`,
/// pelo endereço); senão marca o bit 2 de `ctx.erro` e devolve 0.
pub(crate) extern "C" fn ler_campo(
    ctx: *mut Ctx,
    obj: *const Objeto,
    k: u64,
    tipo: u32,
    serial: u64,
) -> u32 {
    // SAFETY: `obj` é um argumento da função ou um campo lido daí, vivo
    // enquanto o código nativo roda (a função não escreve em nada).
    let (o, ctx) = unsafe { (&*obj, &mut *ctx) };
    let lido = o.campos.try_borrow().ok().and_then(|c| {
        Some(match (c.get(k as usize)?, tipo) {
            (Valor::Inteiro(n), 0) => *n as u64,
            (Valor::Real(x), 1) => x.to_bits(),
            (Valor::Logico(b), 2) => *b as u64,
            (Valor::Objeto(f), 3) if f.variante.is_none() && f.classe.serial == serial => {
                Rc::as_ptr(f) as u64
            }
            (Valor::Vetor(v), 4) => Rc::as_ptr(v) as u64,
            (Valor::Texto(t), 5) => Txt::endereco(t) as u64,
            (Valor::Nulo, 6 | 7) => 0,
            (Valor::Objeto(f), 7) if f.variante.is_none() && f.classe.serial == serial => {
                Rc::as_ptr(f) as u64
            }
            _ => return None,
        })
    });
    match lido {
        Some(x) => {
            ctx.tmp = x;
            1
        }
        None => {
            ctx.erro |= 2;
            0
        }
    }
}

/// Anota que o quadro de uma função chamada pelo código nativo soltou o
/// objeto `obj` (um argumento) na volta. Repetidos seguidos só contam.
pub(crate) extern "C" fn anotar_solto(ctx: *mut Ctx, obj: u64) {
    // SAFETY: `ctx` é o da execução em andamento.
    let ctx = unsafe { &mut *ctx };
    ctx.eventos += 1;
    let p = obj as usize;
    if ctx.soltos.last() != Some(&p) {
        ctx.soltos.push(p);
    }
}

/// Onde ficam, na memória, as partes de vetores, objetos e valores que o
/// código nativo lê sem chamar a máquina. Medido uma vez, com valores de
/// prova: `Valor` tem a etiqueta num byte no começo (`repr(u8)`), o lógico
/// logo depois e os outros dados a partir do byte 8.
pub(crate) struct Disposicao {
    /// De um `RefCell<Lista>` até o `Vec` dos elementos e até `ini`.
    pub vet_buf: i32,
    pub vet_ini: i32,
    /// De um `Objeto` até o `Vec` dos campos.
    pub obj_campos: i32,
    /// Dentro de um `Vec<Valor>`: o endereço dos dados e o tamanho.
    pub vec_ptr: i32,
    pub vec_len: i32,
    pub etiqueta_int: u8,
    pub etiqueta_real: u8,
    pub etiqueta_bool: u8,
    pub etiqueta_txt: u8,
    /// Dentro de um `Valor::Texto`: onde fica o endereço do texto.
    pub ofs_txt: i32,
    pub etiqueta_obj: u8,
    /// Do endereço guardado num `Rc` até o valor dentro dele.
    pub rc_valor: i32,
    /// De um `Objeto` até o `Rc` da classe e até a marca da lista do coletor.
    pub obj_classe: i32,
    pub obj_na_lista: i32,
    /// Do endereço guardado no `Rc` da classe até o número de série.
    pub classe_serial: i32,
}

fn etiqueta(v: &Valor) -> u8 {
    // SAFETY: `Valor` é `repr(u8)`: o primeiro byte é a etiqueta.
    unsafe { *(v as *const Valor).cast::<u8>() }
}

pub(crate) fn disposicao() -> &'static Disposicao {
    static D: std::sync::OnceLock<Disposicao> = std::sync::OnceLock::new();
    D.get_or_init(|| {
        let longe = |a: *const u8, b: *const u8| (b as usize - a as usize) as i32;
        let lista = RefCell::new(gandr_vm::Lista::new());
        let dentro = longe((&lista as *const RefCell<_>).cast(), lista.as_ptr().cast());
        let campos = RefCell::new(Vec::<Valor>::new());
        let campos_dentro = longe(
            (&campos as *const RefCell<_>).cast(),
            campos.as_ptr().cast(),
        );
        let mut v: Vec<Valor> = Vec::with_capacity(3);
        v.push(Valor::Nulo);
        assert_eq!(std::mem::size_of::<Vec<Valor>>(), 24);
        // SAFETY: um `Vec` são três palavras (endereço, capacidade, tamanho,
        // em ordem que o Rust escolhe); só se procura qual é qual.
        let palavras: [usize; 3] = unsafe { std::mem::transmute_copy(&v) };
        let achar = |x: usize| 8 * palavras.iter().position(|&w| w == x).expect("Vec") as i32;
        let (buf, ini) = gandr_vm::Lista::DISPOSICAO;
        let texto = Valor::texto("a");
        let Valor::Texto(t) = &texto else {
            unreachable!()
        };
        // SAFETY: um `Valor` são duas palavras; só se procura qual tem o
        // endereço do texto.
        let duas: [usize; 2] = unsafe { std::mem::transmute_copy(&texto) };
        let ofs_txt = 8 * duas
            .iter()
            .position(|&w| w == Txt::endereco(t))
            .expect("Valor::Texto") as i32;
        // `Valor` é `repr(u8)`: o `Rc` de um objeto fica no byte 8, e o
        // `Rc` guarda o endereço da caixa (as duas contagens antes do valor)
        let caixa = Rc::new(0u64);
        // SAFETY: um `Rc` é um endereço só.
        let cru: usize = unsafe { std::mem::transmute_copy(&caixa) };
        let rc_valor = (Rc::as_ptr(&caixa) as usize - cru) as i32;
        assert!(std::mem::align_of::<Objeto>() <= 8);
        assert!(std::mem::align_of::<gandr_vm::ClasseRt>() <= 8);
        let etiqueta_obj = gandr_vm::Valor::ETIQUETA_OBJETO;
        Disposicao {
            vet_buf: dentro + buf as i32,
            vet_ini: dentro + ini as i32,
            obj_campos: std::mem::offset_of!(Objeto, campos) as i32 + campos_dentro,
            vec_ptr: achar(v.as_ptr() as usize),
            vec_len: achar(1),
            etiqueta_int: etiqueta(&Valor::Inteiro(0)),
            etiqueta_real: etiqueta(&Valor::Real(0.0)),
            etiqueta_bool: etiqueta(&Valor::Logico(false)),
            etiqueta_txt: etiqueta(&texto),
            ofs_txt,
            etiqueta_obj,
            rc_valor,
            obj_classe: std::mem::offset_of!(Objeto, classe) as i32,
            obj_na_lista: Objeto::DESLOCAMENTO_NA_LISTA as i32,
            classe_serial: rc_valor + std::mem::offset_of!(gandr_vm::ClasseRt, serial) as i32,
        }
    })
}

/// Quantos objetos `soltos` tem agora (para [`voltar_eventos`]).
pub(crate) extern "C" fn quantos_soltos(ctx: *const Ctx) -> u64 {
    // SAFETY: `ctx` é o contexto da execução em andamento.
    unsafe { (&*ctx).soltos.len() as u64 }
}

/// Desfaz o que uma chamada que desistiu anotou para o coletor (o laço sai
/// antes dela e o interpretador a refaz).
pub(crate) extern "C" fn voltar_eventos(ctx: *mut Ctx, eventos: u64, nsoltos: u64) {
    // SAFETY: `ctx` é o da execução em andamento.
    let ctx = unsafe { &mut *ctx };
    ctx.eventos = eventos;
    ctx.soltos.truncate(nsoltos as usize);
}

/// Número de série da classe do objeto.
pub(crate) extern "C" fn serial_de(obj: *const Objeto) -> u64 {
    // SAFETY: `obj` é um objeto vivo enquanto o laço roda (de um vetor, de
    // um campo ou de uma variável que o laço não solta).
    unsafe { (&*obj).classe.serial }
}

/// `ITER_PROXIMO` sobre um vetor: devolve 1 com o elemento em `ctx.tmp`
/// (os bits do número, ou o endereço do objeto), 2 no fim (o iterador anda
/// mesmo assim, como no interpretador) e 0 sem mexer em nada quando o
/// elemento não é do tipo `tipo` (0 inteiro, 1 real, 2 lógico, 3 objeto de
/// uma das classes de série em `tab[..n]`).
pub(crate) extern "C" fn proximo_iter(
    ctx: *mut Ctx,
    it: *const RefCell<Iterador>,
    tipo: u32,
    tab: *const u64,
    n: u64,
) -> u32 {
    // SAFETY: `it` é o iterador de uma local do laço (vivo na pilha da
    // máquina ou em `ctx.iters`); `tab` aponta `n` números guardados com a
    // região.
    let (it, ctx) = unsafe { (&*it, &mut *ctx) };
    let Ok(mut it) = it.try_borrow_mut() else {
        return 0;
    };
    if let (Iterador::Lista(v, i), 4) = (&mut *it, tipo) {
        return match v.get(*i) {
            None => {
                *i += 1;
                2
            }
            Some(Valor::Caractere(c)) => {
                ctx.tmp = *c as u64;
                *i += 1;
                1
            }
            _ => 0,
        };
    }
    let Iterador::Vetor(v, i) = &mut *it else {
        return 0;
    };
    if tipo == 5 {
        let Ok(v2) = v.try_borrow() else {
            return 0;
        };
        let r = match v2.get(*i) {
            None => 2,
            Some(Valor::Texto(t)) => {
                ctx.tmp = Txt::endereco(t) as u64;
                1
            }
            _ => return 0,
        };
        drop(v2);
        *i += 1;
        return r;
    }
    let bits = {
        let Ok(v) = v.try_borrow() else {
            return 0;
        };
        match (v.get(*i), tipo) {
            (None, _) => None,
            (Some(Valor::Inteiro(x)), 0) => Some(*x as u64),
            (Some(Valor::Real(x)), 1) => Some(x.to_bits()),
            (Some(Valor::Logico(b)), 2) => Some(*b as u64),
            (Some(Valor::Objeto(o)), 3) if o.variante.is_none() => {
                // SAFETY: a tabela tem `n` números.
                let tab = unsafe { std::slice::from_raw_parts(tab, n as usize) };
                if !tab.contains(&o.classe.serial) {
                    return 0;
                }
                Some(Rc::as_ptr(o) as u64)
            }
            _ => return 0,
        }
    };
    *i += 1;
    match bits {
        Some(b) => {
            ctx.tmp = b;
            1
        }
        None => 2,
    }
}

/// `c em t`: o texto `t` (endereço de um [`Txt`] vivo) tem o caractere `c`?
pub(crate) extern "C" fn texto_tem_car(t: u64, c: u64) -> u8 {
    // SAFETY: o texto é o de uma constante ou variável viva enquanto o
    // código roda.
    let t = unsafe { Txt::emprestado(t as usize) };
    char::from_u32(c as u32).is_some_and(|c| t.contains(c)) as u8
}

/// Um texto que o código nativo segura: emprestado (`dono` 0) ou dele
/// (`dono` 1, solto aqui quando sai de vez).
fn texto_de(x: u64, dono: u64) -> Txt {
    // SAFETY: emprestado, é o de uma variável, constante ou vetor vivo; dono,
    // veio de `Txt::em_endereco` e só o código o tem.
    let t = unsafe { Txt::emprestado(x as usize) };
    if dono != 0 {
        std::mem::ManuallyDrop::into_inner(t)
    } else {
        Txt::clone(&t)
    }
}

/// `INTERPOLAR n` com partes que o código tem: `partes` traz `n` pares
/// (bits, tipo), tipo 0 inteiro, 1 texto emprestado, 2 texto dele, 3
/// caractere. Devolve o texto novo (dono: o código).
pub(crate) extern "C" fn interpolar_nativo(partes: *const u64, n: u64) -> u64 {
    // SAFETY: o código guardou `2 n` números numa área da sua pilha.
    let p = unsafe { std::slice::from_raw_parts(partes, 2 * n as usize) };
    let mut s = String::with_capacity(32);
    for par in p.as_chunks::<2>().0 {
        match par[1] {
            0 => gandr_vm::valor::escrever_inteiro(&mut s, par[0] as i64),
            3 => s.push(char::from_u32(par[0] as u32).unwrap_or('\0')),
            d => s.push_str(&texto_de(par[0], (d == 2) as u64)),
        }
    }
    Txt::em_endereco(Txt::novo(&s)) as u64
}

/// `t.maiusculo()` (`modo` 1) ou `t.minusculo()` (2) para o código nativo;
/// um texto dele ASCII e sem outros donos troca no lugar.
pub(crate) extern "C" fn texto_caixa(t: u64, dono: u64, modo: u64) -> u64 {
    let f: fn(u8) -> u8 = if modo == 1 {
        |b| b.to_ascii_uppercase()
    } else {
        |b| b.to_ascii_lowercase()
    };
    let mut t = texto_de(t, dono);
    if dono != 0 && Txt::ascii_no_lugar(&mut t, f) {
        return Txt::em_endereco(t) as u64;
    }
    let novo = if t.is_ascii() {
        Txt::de_ascii(&t, f)
    } else if modo == 1 {
        Txt::novo(&t.to_uppercase())
    } else {
        Txt::novo(&t.to_lowercase())
    };
    Txt::em_endereco(novo) as u64
}

/// `a.comecaCom(b)` (`modo` 3), `terminaCom` (4) e `contem` (5) para o
/// código nativo; solta os textos que são dele.
pub(crate) extern "C" fn texto_teste(a: u64, da: u64, b: u64, db: u64, modo: u64) -> u8 {
    let (a, b) = (texto_de(a, da), texto_de(b, db));
    (match modo {
        3 => a.starts_with(&*b),
        4 => a.ends_with(&*b),
        6 => *a == *b,
        _ => a.contains(&*b),
    }) as u8
}

/// `vet.adicionar(t)` de um texto para o código nativo: 1, ou 0 sem mexer em
/// nada (nem no texto) se o vetor está emprestado.
pub(crate) extern "C" fn adicionar_texto(
    vet: *const RefCell<gandr_vm::Lista>,
    t: u64,
    dono: u64,
) -> u32 {
    // SAFETY: como em `ler_elemento`.
    let vet = unsafe { &*vet };
    let Ok(mut v) = vet.try_borrow_mut() else {
        return 0;
    };
    v.push(Valor::Texto(texto_de(t, dono)));
    1
}

/// `ITER_INICIO` sobre um vetor: o iterador novo (o endereço). O último que
/// o próprio laço criou para esta local (`velho`) é reaproveitado.
pub(crate) extern "C" fn iter_novo(
    ctx: *mut Ctx,
    vet: *const RefCell<gandr_vm::Lista>,
    velho: u64,
) -> u64 {
    // SAFETY: `vet` é o vetor de uma variável que o laço não troca, vivo; a
    // contagem sobe antes de montar o `Rc`.
    let (v, ctx) = unsafe {
        Rc::increment_strong_count(vet);
        (Rc::from_raw(vet), &mut *ctx)
    };
    let _ = ctx;
    ITERS.with_borrow_mut(|iters| {
        if let Some(r) = iters.iter().find(|r| Rc::as_ptr(r) as u64 == velho) {
            if Rc::strong_count(r) == 1 {
                if let Ok(mut it) = r.try_borrow_mut() {
                    *it = Iterador::Vetor(v, 0);
                    return velho;
                }
            }
        }
        let r = Rc::new(RefCell::new(Iterador::Vetor(v, 0)));
        let p = Rc::as_ptr(&r) as u64;
        iters.push(r);
        p
    })
}

/// Escreve um inteiro, real ou lógico (`tipo` 0, 1, 2) no campo `k` de um
/// objeto quando o campo já guarda um valor desse tipo; senão devolve 0 sem
/// escrever.
pub(crate) extern "C" fn guardar_campo(obj: *const Objeto, k: u64, tipo: u32, x: u64) -> u32 {
    // SAFETY: como em `serial_de`.
    let o = unsafe { &*obj };
    let Ok(mut c) = o.campos.try_borrow_mut() else {
        return 0;
    };
    let Some(lugar) = c.get_mut(k as usize) else {
        return 0;
    };
    *lugar = match (&*lugar, tipo) {
        (Valor::Inteiro(_), 0) => Valor::Inteiro(x as i64),
        (Valor::Real(_), 1) => Valor::Real(f64::from_bits(x)),
        (Valor::Logico(_), 2) => Valor::Logico(x != 0),
        _ => return 0,
    };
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
        Valor::Caractere(_) => T::Car,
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
    tipo_de_lista(&itens, i)
}

fn tipo_de_lista(itens: &gandr_vm::Lista, i: usize) -> T {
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
fn confere(t: T, v: &Valor, serial: u64) -> bool {
    match t {
        T::Indef => true,
        T::Vet(..) | T::VetObj(..) | T::VetTxt(_) => matches!(v, Valor::Vetor(_)),
        T::Dic(..) => matches!(v, Valor::Dicionario(_)),
        T::Txt => matches!(v, Valor::Texto(_)),
        T::Obj(_) => {
            matches!(v, Valor::Objeto(o) if o.variante.is_none() && o.classe.serial == serial)
        }
        T::IterVet(_) | T::IterObj(_) | T::IterTxt => match v {
            Valor::Iter(it) => it
                .try_borrow()
                .is_ok_and(|it| matches!(*it, Iterador::Vetor(..))),
            _ => false,
        },
        T::IterCar => match v {
            Valor::Iter(it) => it
                .try_borrow()
                .is_ok_and(|it| matches!(*it, Iterador::Lista(..))),
            _ => false,
        },
        _ => t == tipo_de(v),
    }
}

fn codificar(v: &Valor) -> u64 {
    match v {
        Valor::Inteiro(n) => *n as u64,
        Valor::Real(x) => x.to_bits(),
        Valor::Logico(b) => *b as u64,
        Valor::Vetor(vet) => Rc::as_ptr(vet) as u64,
        Valor::Objeto(o) => Rc::as_ptr(o) as u64,
        Valor::Iter(it) => Rc::as_ptr(it) as u64,
        Valor::Dicionario(d) => Rc::as_ptr(d) as u64,
        Valor::Texto(t) => Txt::endereco(t) as u64,
        Valor::Caractere(c) => *c as u64,
        _ => 0,
    }
}

fn decodificar(x: u64, t: T) -> Valor {
    match t {
        T::Int => Valor::Inteiro(x as i64),
        T::Real => Valor::Real(f64::from_bits(x)),
        T::Bool => Valor::Logico(x as u8 != 0),
        // SAFETY: num laço, um objeto ou iterador no código é o de uma
        // variável, de um vetor, de um campo ou de `ctx.iters`, vivo até
        // aqui; a contagem sobe antes de montar o `Rc`.
        T::Obj(_) | T::Mix(_) => unsafe {
            let p = x as *const Objeto;
            Rc::increment_strong_count(p);
            Valor::Objeto(Rc::from_raw(p))
        },
        T::ObjN(_) if x == 0 => Valor::Nulo,
        // SAFETY: como acima; o objeto continua vivo até aqui (as anotações
        // da chamada seguram os que ela criou ou tirou de campos).
        T::ObjN(_) => unsafe {
            let p = x as *const Objeto;
            Rc::increment_strong_count(p);
            Valor::Objeto(Rc::from_raw(p))
        },
        T::Car => Valor::Caractere(char::from_u32(x as u32).unwrap_or('\0')),
        T::IterVet(_) | T::IterObj(_) | T::IterCar | T::IterTxt => unsafe {
            let p = x as *const RefCell<Iterador>;
            Rc::increment_strong_count(p);
            Valor::Iter(Rc::from_raw(p))
        },
        // SAFETY: um texto no código é o de uma variável ou de um vetor de
        // textos que o laço não troca, vivo até aqui.
        T::Txt => Valor::Texto(Txt::clone(&*unsafe { Txt::emprestado(x as usize) })),
        // SAFETY: um texto novo no código veio de `Txt::em_endereco` e é só
        // dele: passa ao interpretador.
        T::TxtNovo => Valor::Texto(std::mem::ManuallyDrop::into_inner(unsafe {
            Txt::emprestado(x as usize)
        })),
        _ => Valor::Nulo,
    }
}

/// Identificador estável da função guardada na global (o endereço do
/// protótipo), se ela pode ser chamada pelo código nativo.
fn funcao_da_global(vm: &Vm, g: u32) -> Option<&Rc<Closure>> {
    match vm.globais.get(g as usize) {
        Some(Valor::Funcao(c)) if !c.proto.variadico => Some(c),
        _ => None,
    }
}

/// Quem identifica o código de uma função: o protótipo, ou a própria
/// closure quando ela captura variáveis (o código lê as células dela).
fn identidade(c: &Rc<Closure>) -> usize {
    if c.capturas.is_empty() {
        Rc::as_ptr(&c.proto) as usize
    } else {
        Rc::as_ptr(c) as usize
    }
}

/// Endereço e bits velhos de cada escrita, e onde começa cada função aberta.
type Celulas = (Vec<(usize, u64)>, Vec<usize>);

thread_local! {
    /// Escritas em capturas das funções em código nativo, para desfazer
    /// quando a função falha (o interpretador refaz a chamada): endereço e
    /// bits velhos, e onde começa cada função aberta.
    static CELULAS: RefCell<Celulas> = const { RefCell::new((Vec::new(), Vec::new())) };
}

pub(crate) extern "C" fn celulas_abrir() {
    CELULAS.with_borrow_mut(|(log, marcos)| marcos.push(log.len()));
}

pub(crate) extern "C" fn celulas_anotar(end: u64, bits: u64) {
    CELULAS.with_borrow_mut(|(log, marcos)| {
        let m = marcos.last().copied().unwrap_or(0);
        // basta a primeira escrita em cada célula
        if !log[m..].iter().any(|&(e, _)| e == end as usize) {
            log.push((end as usize, bits));
        }
    });
}

pub(crate) extern "C" fn celulas_fechar(falhou: u64) {
    CELULAS.with_borrow_mut(|(log, marcos)| {
        let m = marcos.pop().unwrap_or(0);
        if falhou != 0 {
            for &(end, bits) in log[m..].iter().rev() {
                // SAFETY: o endereço é o do valor de uma célula que a closure
                // (guardada viva pelo acelerador) segura.
                unsafe { std::ptr::write(end as *mut u64, bits) };
            }
            log.truncate(m);
        } else if marcos.is_empty() {
            log.clear();
        }
    });
}

/// As globais de que um código depende ainda guardam as mesmas funções?
/// A mesma resposta, para quem devolve um valor com o `Feito`.
/// Roda `codigo` com `args` e o estado `ctx` já preparado. `Err(true)`:
/// um campo tinha tipo diferente do esperado; `Err(false)`: outro erro.
fn rodar(codigo: Codigo, retorno: T, args: &[Valor], ctx: &mut Ctx) -> Result<Valor, bool> {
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
    let mut vetores = false;
    for (i, v) in args.iter().enumerate() {
        buf[i] = codificar(v);
        vetores |= matches!(v, Valor::Vetor(_));
    }
    // o marco cobre também os vetores dos campos que a função muda
    escritas_abrir();
    if vetores {
        for v in args {
            if let Valor::Vetor(vet) = v {
                escritas_vetor(Rc::as_ptr(vet));
            }
        }
    }
    let falhou = codigo(ctx, buf.as_mut_ptr()) != 0;
    // o resultado sai antes de fechar o marco: um objeto criado pela chamada
    // só fica vivo nas anotações até aqui
    let r = (!falhou).then(|| decodificar(buf[0], retorno));
    escritas_fechar(falhou as u64);
    match r {
        Some(v) => Ok(v),
        None => Err(ctx.erro & 2 != 0),
    }
}

/// O código de uma função para certos tipos, o tipo do retorno e as
/// globais de que ele depende.
type Resolvido = (Codigo, T, Rc<[(u32, usize)]>);

fn sem_valor<V>(r: Resposta<()>) -> Resposta<V> {
    match r {
        Resposta::Feito(()) | Resposta::Depois => Resposta::Depois,
        Resposta::Nunca => Resposta::Nunca,
    }
}

fn dependencias_valem(vm: &Vm, deps: &[(u32, usize)]) -> bool {
    deps.iter().all(|&(g, p)| {
        if p & 1 == 1 {
            // uma classe (o endereço com o bit de baixo ligado)
            matches!(vm.globais.get(g as usize), Some(Valor::Classe(c)) if Rc::as_ptr(c) as usize | 1 == p)
        } else {
            funcao_da_global(vm, g).is_some_and(|c| identidade(c) == p)
        }
    })
}

struct Pronta {
    id: FuncId,
    retorno: T,
    deps: Vec<(u32, usize)>,
    escreve: bool,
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
    /// Número de série da classe de cada variável que entra com objeto.
    seriais: Vec<u64>,
    /// Classes aceitas em cada `ITER_PROXIMO` (o código lê daqui).
    #[allow(dead_code)]
    tabelas: Vec<Vec<u64>>,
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
            if !confere(self.entrada[i], &vm.pilha[base + i], self.seriais[i]) {
                return false;
            }
        }
        for (k, &g) in self.globais.iter().enumerate() {
            let t = self.entrada[self.nlocais + k];
            match vm.globais.get(g as usize) {
                Some(v) if confere(t, v, self.seriais[self.nlocais + k]) => {}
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
    atalhos: Mapa<(usize, Tipos), Atalho>,
    ultimo: UltimoAtalho,
    /// Lugar de `ultimo` que a próxima busca no mapa ocupa.
    proximo_ultimo: usize,
    /// Lista de objetos soltos reaproveitada de uma execução para outra.
    soltos: Vec<usize>,
    falhas: Mapa<usize, u32>,
    /// Compilações de laço que não deram, por laço.
    falhas_laco: Mapa<(usize, usize), u32>,
    rascunho: Vec<u64>,
    /// A memória da lista de objetos novos de um laço, guardada entre
    /// as entradas.
    vivos_guardados: Vec<(Valor, u64)>,
    vivos: Vec<Rc<Proto>>,
    vivas: Vec<Rc<Closure>>,
    pendente: bool,
    nomes: u64,
    formas: Vec<Forma>,
    forma_de_serial: Mapa<u64, u32>,
    /// Funções compiladas que mudam algo fora delas (ver `Analise::efeitos`).
    com_efeitos: std::collections::HashSet<FuncId>,
}

/// O que a análise vê do programa enquanto compila.
struct Sessao<'a> {
    vm: &'a Vm,
    nat: &'a mut Nativo,
    deps: Vec<(u32, usize)>,
    ids: HashMap<(u32, Vec<T>), FuncId>,
    /// Métodos compilados, pelo endereço do protótipo e os tipos.
    ids_metodos: HashMap<(usize, Vec<T>), FuncId>,
    /// A closure em análise, quando ela captura variáveis.
    capturas: Option<Rc<Closure>>,
    /// Alguma função chamada escreve em capturas.
    escreve: bool,
    /// Alguma função chamada muda vetores, campos ou cria objetos.
    efeitos: bool,
    /// A última compilada por `chamar` ou `metodo` muda.
    ultima_efeitos: bool,
}

impl Contexto for Sessao<'_> {
    fn adicionar_em_vetor(&self, m: u32) -> bool {
        self.vm
            .metodo_embutido(4, m)
            .is_some_and(|n| n == "adicionar")
    }
    fn metodo_vetor(&self, m: u32) -> u8 {
        match self.vm.metodo_embutido(4, m) {
            Some("tamanho") => 1,
            Some("vazio") => 2,
            Some("adicionar") => 3,
            Some("removerUltimo") => 4,
            Some("trocar") => 5,
            Some("removerPrimeiro") => 6,
            _ => 0,
        }
    }
    fn obter_de_dicionario(&self, m: u32) -> bool {
        self.vm.metodo_embutido(5, m).is_some_and(|n| n == "obter")
    }
    fn metodo_texto(&self, m: u32) -> u8 {
        match self.vm.metodo_embutido(0, m) {
            Some("maiusculo") => 1,
            Some("minusculo") => 2,
            Some("comecaCom") => 3,
            Some("terminaCom") => 4,
            Some("contem" | "inclui") => 5,
            _ => 0,
        }
    }
    fn tipo_global(&mut self, g: u32) -> T {
        match self.vm.globais.get(g as usize) {
            Some(v) => self.nat.tipo_regiao(v, 0),
            None => T::Indef,
        }
    }
    fn serial(&self, forma: u32) -> u64 {
        self.nat.formas[forma as usize].serial
    }
    fn funcao_global(&self, g: u32) -> Option<usize> {
        funcao_da_global(self.vm, g).map(identidade)
    }
    fn captura(&self, k: u32) -> Option<(T, usize, u8)> {
        let c = self.capturas.as_ref()?.capturas.get(k as usize)?;
        let t = match &*c.try_borrow().ok()? {
            Valor::Inteiro(_) => T::Int,
            Valor::Real(_) => T::Real,
            Valor::Logico(_) => T::Bool,
            _ => return None,
        };
        let end = c.as_ptr() as usize;
        // SAFETY: `end` aponta para um `Valor` vivo; a etiqueta é o 1º byte.
        let etiqueta = unsafe { *(end as *const u8) };
        Some((t, end, etiqueta))
    }
    fn global_existe(&self, g: u32) -> bool {
        (g as usize) < self.vm.globais.len()
    }
    fn chamar(&mut self, g: u32, args: &[T]) -> Option<T> {
        let f = funcao_da_global(self.vm, g)?.clone();
        let cap = (!f.capturas.is_empty()).then_some(&f);
        let (id, r, deps, escreve) = self.nat.compilar_funcao(self.vm, &f.proto, cap, args)?;
        self.escreve |= escreve;
        self.ultima_efeitos = self.nat.com_efeitos.contains(&id);
        self.efeitos |= self.ultima_efeitos;
        self.deps.push((g, identidade(&f)));
        self.deps.extend(deps);
        self.ids.insert((g, args.to_vec()), id);
        Some(r)
    }
    fn efeitos_da_ultima(&self) -> bool {
        self.ultima_efeitos
    }
    fn classe_global(&mut self, g: u32) -> Option<(u32, usize, usize)> {
        let Some(Valor::Classe(c)) = self.vm.globais.get(g as usize) else {
            return None;
        };
        let (s, m) = gandr_vm::poo::novo_simples(c)?;
        let k = self.nat.forma_de_classe(c, &m.campos);
        self.deps.push((g, Rc::as_ptr(c) as usize | 1));
        Some((k, s.aridade - 1, Rc::as_ptr(c) as usize))
    }
    fn campo(&mut self, classe: u32, nome: &str) -> Option<(u32, T, u64)> {
        let f = self.nat.formas.get(classe as usize)?;
        let c = f.classe.upgrade()?;
        // com acessor, o interpretador chama a função dele
        if c.obter.contains_key(nome) || c.definir.contains_key(nome) {
            return None;
        }
        let k = *c.indice.get(nome)?;
        let t = *f.campos.get(k)?;
        let serial = match t {
            T::Int | T::Real | T::Bool | T::Vet(..) | T::Txt | T::Nulo => 0,
            T::Obj(o) => {
                let f = &self.nat.formas[o as usize];
                let enumeracao = f.classe.upgrade().is_none_or(|c| c.tipo == 3);
                f.serial
                    | if enumeracao {
                        crate::gerar::SEM_ATALHO
                    } else {
                        0
                    }
            }
            _ => return None,
        };
        Some((k as u32, t, serial))
    }
    fn metodo(&mut self, classe: u32, nome: &str, args: &[T]) -> Option<(usize, T)> {
        let c = self.nat.formas.get(classe as usize)?.classe.upgrade()?;
        let k = *c.posicao_metodo.get(nome)? as usize;
        let proto = match c.vtabela.get(k) {
            Some(Valor::Funcao(f)) if f.capturas.is_empty() && !f.proto.variadico => {
                f.proto.clone()
            }
            _ => return None,
        };
        let (id, r, deps, escreve) = self.nat.compilar_funcao(self.vm, &proto, None, args)?;
        self.escreve |= escreve;
        self.ultima_efeitos = self.nat.com_efeitos.contains(&id);
        self.efeitos |= self.ultima_efeitos;
        let p = Rc::as_ptr(&proto) as usize;
        self.deps.extend(deps);
        self.ids_metodos.insert((p, args.to_vec()), id);
        Some((p, r))
    }
}

impl Nativo {
    /// Cria o acelerador; `None` se o Cranelift não gera código para esta
    /// máquina.
    pub fn novo() -> Option<Nativo> {
        let mut flags = settings::builder();
        flags.set("opt_level", "speed").ok()?;
        // o código gerado já sai conferido pelos testes; o verificador do
        // Cranelift só atrasa cada compilação
        flags.set("enable_verifier", "false").ok()?;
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
            ultimo: Default::default(),
            proximo_ultimo: 0,
            soltos: Vec::new(),
            falhas: Mapa::default(),
            falhas_laco: Mapa::default(),
            rascunho: Vec::new(),
            vivos_guardados: Vec::new(),
            vivos: Vec::new(),
            vivas: Vec::new(),
            pendente: false,
            nomes: 0,
            formas: Vec::new(),
            forma_de_serial: Mapa::default(),
            com_efeitos: Default::default(),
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
        capturas: Option<&Rc<Closure>>,
        args: &[T],
    ) -> Option<(FuncId, T, Deps, bool)> {
        // um vetor entra como a variável do parâmetro dele
        let args: Vec<T> = args
            .iter()
            .enumerate()
            .map(|(i, &t)| match t {
                T::Vet(_, el) => T::Vet(i as u32, el),
                t => t,
            })
            .collect();
        let args = &args[..];
        let chave = (
            capturas.map_or(Rc::as_ptr(proto) as usize, identidade),
            args.to_vec(),
        );
        match self.funcoes.get(&chave) {
            Some(EstadoFuncao::Pronta(f)) => {
                return Some((f.id, f.retorno, f.deps.clone(), f.escreve))
            }
            Some(EstadoFuncao::Falhou) => return None,
            Some(EstadoFuncao::Compilando { id, retorno }) => {
                // só a recursão direta usa o tipo suposto
                return (self.compilando.last() == Some(&chave)).then_some((
                    *id,
                    *retorno,
                    vec![],
                    false,
                ));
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
        // os retornos que se tenta: números, lógico, nulo e objeto (que pode
        // ser nulo) das classes dos argumentos, dos últimos para o primeiro
        let mut tentativas = vec![T::Int, T::Real, T::Bool, T::Nulo];
        for t in args.iter().rev() {
            if let Some(k) = t.classe_ou_nulo() {
                if !tentativas.contains(&T::ObjN(k)) {
                    tentativas.push(T::ObjN(k));
                }
            }
        }
        for retorno in tentativas {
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
                ids_metodos: HashMap::new(),
                capturas: capturas.cloned(),
                escreve: false,
                efeitos: false,
                ultima_efeitos: false,
            };
            let mut an = Analisador::novo(proto, &mut s, true, locais.clone());
            let ok = an.analisar(0, Some(retorno));
            let mut analise = std::mem::take(&mut an.a);
            drop(an);
            analise.escreve |= s.escreve;
            analise.efeitos |= s.efeitos;
            let (deps, ids, ids_metodos) = (s.deps, s.ids, s.ids_metodos);
            if ok.is_err() {
                continue;
            }
            let mut ctx = self.modulo.make_context();
            ctx.func.signature = sig;
            let mut refs = HashMap::new();
            for (&ip, (g, a, _)) in &analise.chamadas {
                let fid = ids[&(*g, a.clone())];
                refs.insert(
                    ip,
                    vec![self.modulo.declare_func_in_func(fid, &mut ctx.func)],
                );
            }
            for (&ip, (p, a, _)) in &analise.metodos {
                let fid = ids_metodos[&(*p, a.clone())];
                refs.insert(
                    ip,
                    vec![self.modulo.declare_func_in_func(fid, &mut ctx.func)],
                );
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
            let definiu = match self.modulo.define_function(id, &mut ctx) {
                Ok(_) => true,
                Err(e) => {
                    if std::env::var_os("GANDR_NATIVO_DEPURAR").is_some() {
                        eprintln!("nativo: erro do Cranelift em {}: {e:?}", proto.nome);
                    }
                    false
                }
            };
            self.modulo.clear_context(&mut ctx);
            if !definiu {
                break;
            }
            self.pendente = true;
            let mut deps = deps;
            deps.sort_unstable();
            deps.dedup();
            if analise.efeitos {
                self.com_efeitos.insert(id);
            }
            feito = Some((id, retorno, deps, analise.escreve));
            break;
        }
        self.compilando.pop();
        match &feito {
            Some((id, retorno, deps, escreve)) => {
                self.vivos.push(proto.clone());
                if let Some(c) = capturas {
                    // o endereço da closure identifica o código: fica viva
                    self.vivas.push(c.clone());
                }
                self.funcoes.insert(
                    chave,
                    EstadoFuncao::Pronta(Pronta {
                        id: *id,
                        retorno: *retorno,
                        deps: deps.clone(),
                        escreve: *escreve,
                        porta: None,
                        codigo: None,
                    }),
                );
            }
            None => {
                if std::env::var_os("GANDR_NATIVO_DEPURAR").is_some() {
                    eprintln!(
                        "nativo: função {} com {:?} fica no interpretador",
                        proto.nome, chave.1
                    );
                }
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
        ctx: &mut Ctx,
    ) -> Resposta<Valor> {
        let (codigo, retorno, _) = match self.resolver(vm, funcao, args) {
            Resposta::Feito(x) => x,
            Resposta::Depois => return Resposta::Depois,
            Resposta::Nunca => return Resposta::Nunca,
        };
        ctx.preparar(vm);
        std::mem::swap(&mut ctx.soltos, &mut self.soltos);
        match rodar(codigo, retorno, args, ctx) {
            Ok(v) => Resposta::Feito(v),
            Err(campo) => {
                self.devolver(ctx);
                // um campo com tipo diferente do esperado: o interpretador faz
                // esta chamada, e a função ainda pode servir para outros objetos
                if campo {
                    sem_valor(self.desistir(&funcao.proto))
                } else {
                    Resposta::Nunca
                }
            }
        }
    }

    /// O código nativo de `funcao` para os tipos de `args` (compilado na
    /// primeira vez), o tipo do retorno e as globais de que ele depende.
    fn resolver(&mut self, vm: &Vm, funcao: &Rc<Closure>, args: &[Valor]) -> Resposta<Resolvido> {
        let proto = &funcao.proto;
        if !funcao.capturas.is_empty() || proto.variadico || args.len() != proto.aridade as usize {
            return Resposta::Nunca;
        }
        let Some(tipos) = tipos_dos_argumentos(args) else {
            return sem_valor(self.desistir(proto));
        };
        let chave_atalho = (Rc::as_ptr(proto) as usize, tipos);
        let achado = self
            .ultimo
            .iter()
            .flatten()
            .find(|(k, ..)| *k == chave_atalho);
        let (codigo, retorno, deps) = match achado {
            Some((_, c, r, d)) => (*c, *r, d.clone()),
            None => {
                if !self.atalhos.contains_key(&chave_atalho) {
                    let mut tipos_args = Vec::with_capacity(args.len());
                    for (i, v) in args.iter().enumerate() {
                        let t = match v {
                            Valor::Objeto(o) => match self.forma(o, 0) {
                                Some(k) => T::Obj(k),
                                None => return sem_valor(self.desistir(proto)),
                            },
                            Valor::Vetor(vet) => match elem_do_vetor(vet) {
                                Some(el) => T::Vet(i as u32, el),
                                None => return sem_valor(self.desistir(proto)),
                            },
                            v => tipo_de(v),
                        };
                        tipos_args.push(t);
                    }
                    let Some((_, retorno, deps, _)) =
                        self.compilar_funcao(vm, proto, None, &tipos_args)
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
                let r = (a.codigo, a.retorno, a.deps.clone());
                let d = a.deps.clone();
                let lugar = self.proximo_ultimo;
                self.ultimo[lugar] = Some((chave_atalho, r.0, r.1, d));
                self.proximo_ultimo = (lugar + 1) % self.ultimo.len();
                r
            }
        };
        if !deps.is_empty() && !dependencias_valem(vm, &deps) {
            return Resposta::Depois;
        }
        Resposta::Feito((codigo, retorno, deps))
    }

    /// Número da classe `c` na lista de [`Forma`]s; uma classe nova entra
    /// com os tipos dos campos iniciais `campos`.
    fn forma_de_classe(&mut self, c: &Rc<ClasseRt>, campos: &[Valor]) -> u32 {
        if let Some(&k) = self.forma_de_serial.get(&c.serial) {
            return k;
        }
        let k = self.formas.len() as u32;
        self.forma_de_serial.insert(c.serial, k);
        self.formas.push(Forma {
            classe: Rc::downgrade(c),
            serial: c.serial,
            campos: campos.iter().map(tipo_de).collect(),
        });
        k
    }

    /// Número da classe do objeto na lista de [`Forma`]s, que entra nela na
    /// primeira vez com os tipos dos campos deste objeto (e as classes dos
    /// objetos nos campos, até alguns níveis). `None` para uma variante.
    fn forma(&mut self, o: &Rc<Objeto>, fundo: u32) -> Option<u32> {
        if o.variante.is_some() {
            return None;
        }
        let serial = o.classe.serial;
        if let Some(&k) = self.forma_de_serial.get(&serial) {
            return Some(k);
        }
        let k = self.formas.len() as u32;
        self.forma_de_serial.insert(serial, k);
        self.formas.push(Forma {
            classe: Rc::downgrade(&o.classe),
            serial,
            campos: Vec::new(),
        });
        let Ok(campos) = o.campos.try_borrow() else {
            return Some(k);
        };
        let mut tipos = Vec::with_capacity(campos.len());
        for v in campos.iter() {
            tipos.push(match v {
                Valor::Objeto(f) if fundo < 4 => self.forma(f, fundo + 1).map_or(T::Indef, T::Obj),
                // um vetor ou texto num campo: só as funções leem (emprestado)
                Valor::Vetor(vet) => {
                    elem_do_vetor(vet).map_or(T::Indef, |el| T::Vet(VET_CAMPO, el))
                }
                Valor::Texto(_) => T::Txt,
                v => tipo_de(v),
            });
        }
        drop(campos);
        self.formas[k as usize].campos = tipos;
        Some(k)
    }

    /// Tipo da variável `i` de um laço: como [`tipo_de_variavel`], mais os
    /// objetos, os vetores de objetos e os iteradores de vetor.
    fn tipo_regiao(&mut self, v: &Valor, i: usize) -> T {
        match v {
            Valor::Objeto(o) => self.forma(o, 0).map_or(T::Indef, T::Obj),
            Valor::Vetor(vet) => match tipo_de_variavel(v, i) {
                T::Indef => match self.mascara(vet) {
                    Some(m) => T::VetObj(i as u32, m),
                    None if vet
                        .try_borrow()
                        .is_ok_and(|itens| itens.iter().all(|x| matches!(x, Valor::Texto(_)))) =>
                    {
                        T::VetTxt(i as u32)
                    }
                    None => T::Indef,
                },
                t => t,
            },
            Valor::Texto(_) => T::Txt,
            Valor::Dicionario(d) => {
                let Ok(d) = d.try_borrow() else {
                    return T::Indef;
                };
                match d.entradas.first().map(|(_, v)| Elem::de(tipo_de(v))) {
                    None => T::Dic(i as u32, Elem::Int),
                    Some(Some(el)) => T::Dic(i as u32, el),
                    Some(None) => T::Indef,
                }
            }
            Valor::Iter(it) => {
                let Ok(it) = it.try_borrow() else {
                    return T::Indef;
                };
                let vet = match &*it {
                    Iterador::Vetor(vet, _) => vet,
                    Iterador::Lista(itens, k) => {
                        return match itens.get(*k) {
                            Some(Valor::Caractere(_)) => T::IterCar,
                            _ => T::Indef,
                        }
                    }
                    _ => return T::Indef,
                };
                let t = match vet.try_borrow() {
                    Ok(itens)
                        if !itens.is_empty()
                            && itens.iter().all(|x| matches!(x, Valor::Texto(_))) =>
                    {
                        T::VetTxt(i as u32)
                    }
                    Ok(itens) => tipo_de_lista(&itens, i),
                    Err(_) => return T::Indef,
                };
                match t {
                    T::Vet(_, el) => T::IterVet(el),
                    T::VetTxt(_) => T::IterTxt,
                    _ => self.mascara(vet).map_or(T::Indef, T::IterObj),
                }
            }
            _ => tipo_de_variavel(v, i),
        }
    }

    /// Classes dos objetos de um vetor que só tem objetos comuns de até
    /// quatro classes, em bits.
    fn mascara(&mut self, vet: &RefCell<gandr_vm::Lista>) -> Option<u32> {
        let itens = vet.try_borrow().ok()?;
        let mut m = 0u32;
        let mut ultimo = 0;
        for x in itens.iter() {
            let Valor::Objeto(o) = x else {
                return None;
            };
            if o.classe.serial != ultimo {
                let k = self.forma(o, 0)?;
                if k >= 32 {
                    return None;
                }
                m |= 1 << k;
                ultimo = o.classe.serial;
            }
        }
        (m != 0 && m.count_ones() <= 4).then_some(m)
    }

    /// Guarda a lista de objetos soltos do `ctx` para a próxima execução.
    fn devolver(&mut self, ctx: &mut Ctx) {
        ctx.soltos.clear();
        std::mem::swap(&mut self.soltos, &mut ctx.soltos);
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
            .map(|(i, v)| self.tipo_regiao(v, i))
            .collect();
        let mut s = Sessao {
            vm,
            nat: self,
            deps: Vec::new(),
            ids: HashMap::new(),
            ids_metodos: HashMap::new(),
            capturas: None,
            escreve: false,
            efeitos: false,
            ultima_efeitos: false,
        };
        let mut an = Analisador::novo(proto, &mut s, false, locais);
        let ok = an.analisar(alvo, None);
        let mut analise = std::mem::take(&mut an.a);
        drop(an);
        analise.efeitos |= s.efeitos;
        let (mut deps, ids, ids_metodos) = (s.deps, s.ids, s.ids_metodos);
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
            refs.insert(
                ip,
                vec![self.modulo.declare_func_in_func(fid, &mut ctx.func)],
            );
        }
        for (&ip, (p, a, _)) in &analise.metodos {
            let fid = ids_metodos[&(*p, a.clone())];
            refs.insert(
                ip,
                vec![self.modulo.declare_func_in_func(fid, &mut ctx.func)],
            );
        }
        for (&ip, (alvos, _)) in &analise.despachos {
            let v = alvos
                .iter()
                .map(|(_, p, a)| {
                    let fid = ids_metodos[&(*p, a.clone())];
                    self.modulo.declare_func_in_func(fid, &mut ctx.func)
                })
                .collect();
            refs.insert(ip, v);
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
        let seriais = analise
            .entrada
            .iter()
            .map(|t| match *t {
                T::Obj(k) => self.formas[k as usize].serial,
                _ => 0,
            })
            .collect();
        let tabelas = analise.iters.into_values().map(|(_, t)| t).collect();
        Some(Regiao {
            seriais,
            tabelas,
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

/// Tira da pilha da máquina tudo a partir de `inicio`, como a volta de um
/// quadro do interpretador: solta pelo coletor o que pode estar num ciclo.
fn soltar_desde(vm: &mut Vm, inicio: usize) {
    if vm.pilha[inicio..].iter().any(Valor::pode_ter_ciclo) {
        for v in vm.pilha.drain(inicio..) {
            gandr_vm::memoria::soltar(v);
        }
    } else {
        vm.pilha.truncate(inicio);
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
        let mut ctx = Ctx::vazio();
        match self.executar_funcao(vm, funcao, &vm.pilha[n - nargs..], &mut ctx) {
            Resposta::Feito(v) => {
                ctx.aplicar_eventos();
                soltar_desde(vm, n - nargs - 1);
                vm.pilha.push(v);
                ctx.somar_em(vm);
                self.devolver(&mut ctx);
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
        let mut ctx = Ctx::vazio();
        match self.executar_funcao(vm, funcao, args, &mut ctx) {
            Resposta::Feito(v) => {
                ctx.aplicar_eventos();
                // o quadro do interpretador soltaria as cópias dos argumentos
                for a in args {
                    if a.pode_ter_ciclo() {
                        gandr_vm::memoria::soltar(a.clone());
                    }
                }
                ctx.somar_em(vm);
                self.devolver(&mut ctx);
                Resposta::Feito(v)
            }
            Resposta::Depois => Resposta::Depois,
            Resposta::Nunca => Resposta::Nunca,
        }
    }

    fn seguidas(
        &mut self,
        vm: &mut Vm,
        funcao: &Rc<Closure>,
        s: &mut dyn Seguidas,
        args: &mut Vec<Valor>,
    ) -> gandr_vm::Resultado<Resposta<()>> {
        let (mut codigo, mut retorno, mut deps) = match self.resolver(vm, funcao, args) {
            Resposta::Feito(x) => x,
            Resposta::Depois => return Ok(Resposta::Depois),
            Resposta::Nunca => return Ok(Resposta::Nunca),
        };
        let mut tipos = tipos_dos_argumentos(args);
        let mut padrao = padrao_escalar(args);
        let mut ctx = Ctx::vazio();
        ctx.preparar(vm);
        std::mem::swap(&mut ctx.soltos, &mut self.soltos);
        let r = loop {
            // os tipos mudaram (as globais de que o código depende não mudam
            // aqui: nem a biblioteca nem o código nativo escrevem nelas)
            let mesmo = match &padrao {
                Some(p) => mesmo_padrao(p, args),
                None => {
                    let t = tipos_dos_argumentos(args);
                    t.is_some() && t == tipos
                }
            };
            if !mesmo || (!deps.is_empty() && !dependencias_valem(vm, &deps)) {
                match self.resolver(vm, funcao, args) {
                    Resposta::Feito(x) => (codigo, retorno, deps) = x,
                    Resposta::Depois => break Ok(Resposta::Depois),
                    Resposta::Nunca => break Ok(Resposta::Nunca),
                }
                tipos = tipos_dos_argumentos(args);
                padrao = padrao_escalar(args);
            }
            let antes = ctx.contagem();
            let res = if padrao.is_some() {
                // só números e lógicos: direto, sem passar por `rodar`
                let mut buf = [0u64; 4];
                for (b, a) in buf.iter_mut().zip(args.iter()) {
                    *b = codificar(a);
                }
                if codigo(&mut ctx, buf.as_mut_ptr()) != 0 {
                    Err(ctx.erro & 2 != 0)
                } else {
                    Ok(decodificar(buf[0], retorno))
                }
            } else {
                rodar(codigo, retorno, args, &mut ctx)
            };
            let v = match res {
                Ok(v) => v,
                Err(campo) => {
                    // o interpretador refaz esta chamada do começo
                    ctx.restaurar(antes);
                    break Ok(if campo {
                        sem_valor(self.desistir(&funcao.proto))
                    } else {
                        Resposta::Nunca
                    });
                }
            };
            if ctx.eventos != 0 {
                ctx.aplicar_eventos();
            }
            if padrao.is_some() {
                // só números e lógicos: nada a soltar
                // SAFETY: esses valores não têm destrutor.
                unsafe { args.set_len(0) };
            } else {
                // o quadro do interpretador soltaria as cópias dos argumentos
                for a in args.drain(..) {
                    if a.pode_ter_ciclo() {
                        gandr_vm::memoria::soltar(a);
                    }
                }
            }
            if let Err(e) = s.receber(v) {
                break Err(e);
            }
            if let Some(p) = &padrao {
                if let Some(l) = s.lote() {
                    if lote_escalar(&mut ctx, codigo, retorno, p, l) {
                        break Ok(Resposta::Feito(()));
                    }
                }
            }
            if !s.proximos(args) {
                break Ok(Resposta::Feito(()));
            }
        };
        ctx.somar_em(vm);
        self.devolver(&mut ctx);
        r
    }

    fn chamada_metodo(&mut self, vm: &mut Vm, funcao: &Rc<Closure>, nargs: usize) -> Resposta<()> {
        let n = vm.pilha.len();
        let mut ctx = Ctx::vazio();
        match self.executar_funcao(vm, funcao, &vm.pilha[n - nargs - 1..], &mut ctx) {
            Resposta::Feito(v) => {
                ctx.aplicar_eventos();
                soltar_desde(vm, n - nargs - 1);
                vm.pilha.push(v);
                ctx.somar_em(vm);
                self.devolver(&mut ctx);
                Resposta::Feito(())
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
        // um objeto que só a variável segura sairia dela sem contar para o
        // coletor no interpretador: esse caso fica com ele
        for (i, t) in r.entrada[..r.nlocais].iter().enumerate() {
            if let (T::Obj(_), Valor::Objeto(o)) = (t, &vm.pilha[base + i]) {
                if Rc::strong_count(o) == 1 {
                    return Resposta::Depois;
                }
            }
        }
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
        ctx.vivos = std::mem::take(&mut self.vivos_guardados);
        let s = codigo(&mut ctx, buf.as_mut_ptr());
        let Some(saida) = r.saidas.get(s as usize) else {
            ITERS.with_borrow_mut(Vec::clear);
            self.rascunho = buf;
            return Resposta::Nunca;
        };
        // os objetos que saíram das variáveis no laço, na ordem
        ctx.aplicar_eventos();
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
            if t.objeto() || t.iterador() {
                // o código já anotou cada objeto que saiu da variável
                drop(velho);
            } else {
                gandr_vm::memoria::soltar(velho);
            }
        }
        for (d, &t) in saida.pilha.iter().enumerate() {
            let v = match t {
                T::Func(g) | T::Classe(g) => vm.globais[g as usize].clone(),
                T::Vet(i, _) | T::VetObj(i, _) | T::Dic(i, _) | T::VetTxt(i)
                    if (i as usize) < r.nlocais =>
                {
                    vm.pilha[base + i as usize].clone()
                }
                T::Vet(i, _) | T::VetObj(i, _) | T::Dic(i, _) | T::VetTxt(i) => {
                    vm.globais[r.globais[i as usize - r.nlocais] as usize].clone()
                }
                _ => decodificar(buf[nvars + d], t),
            };
            vm.pilha.push(v);
        }
        ITERS.with_borrow_mut(Vec::clear);
        ctx.somar_em(vm);
        let mut vivos = std::mem::take(&mut ctx.vivos);
        vivos.clear();
        self.vivos_guardados = vivos;
        if ctx.pausa != 0 {
            vm.coletar_se_for_hora();
        }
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
