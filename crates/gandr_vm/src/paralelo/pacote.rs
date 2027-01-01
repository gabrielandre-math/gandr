//! Cópia de valores entre máquinas.
//!
//! Cada núcleo roda a sua própria máquina, e os valores do Gandr (com `Rc` e
//! `RefCell`) não passam de uma thread para outra. Um [`Pacote`] é a cópia
//! de um grupo de valores num formato que passa: um grafo de nós, com os
//! compartilhamentos e os ciclos preservados (dois nomes para o mesmo vetor
//! continuam sendo o mesmo vetor do outro lado). As funções levam o
//! bytecode e as globais que o código delas lê.
//!
//! A codificação e a decodificação não usam a pilha do Rust para descer nos
//! valores: uma lista encadeada de cem mil objetos passa como qualquer outra.

use crate::extra::Extra;
use crate::valor::{ClasseRt, Closure, Dic, Memo};
use crate::{Celula, ErroExec, Resultado, Valor, Vm};
use crate::{Fina, Txt};
use gandr_bytecode::{Op, Proto};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

/// Referência a um valor dentro do pacote: os escalares vão direto.
#[derive(Clone, Debug)]
pub(crate) enum Ref {
    Nulo,
    Ausente,
    Logico(bool),
    Inteiro(i64),
    Real(f64),
    Caractere(char),
    Texto(Arc<str>),
    Nativa(u32),
    Intervalo(i64, i64, bool),
    No(u32),
}

/// Bytecode de uma função, gravado uma vez e compartilhado entre pacotes.
#[derive(Debug)]
pub(crate) struct ProtoEnviado {
    bytes: Vec<u8>,
}

#[derive(Debug)]
pub(crate) struct ClasseEnviada {
    nome: Arc<str>,
    global: u32,
    tipo: u8,
    pai: Option<Ref>,
    ancestrais: Vec<u32>,
    campos: Vec<Arc<str>>,
    iniciares: Vec<Ref>,
    metodos: Vec<(Arc<str>, Ref)>,
    obter: Vec<(Arc<str>, Ref)>,
    definir: Vec<(Arc<str>, Ref)>,
    estaticos: Vec<(Arc<str>, Ref)>,
    metodos_estaticos: Vec<(Arc<str>, Ref)>,
    variantes: Vec<(Arc<str>, Vec<Arc<str>>)>,
    unitarias: Vec<Option<Ref>>,
    abstrata: bool,
    eh_erro: bool,
    decoradores: Vec<Arc<str>>,
    decoradores_membros: Vec<(Arc<str>, Vec<Arc<str>>)>,
    nomes_metodos: Vec<Arc<str>>,
    nomes_estaticos: Vec<Arc<str>>,
    restritos: Vec<(Arc<str>, u32, u8)>,
    reais: Vec<Arc<str>>,
    campos_reais: u64,
    /// Número de série da classe na máquina principal: quem recebe a classe
    /// de volta usa a original em vez de criar outra.
    serial: u64,
}

#[derive(Debug)]
enum No {
    Vazio,
    Vetor(Vec<Ref>),
    Dic {
        conjunto: bool,
        pares: Vec<(Ref, Ref)>,
    },
    Celula(Ref),
    Tupla(Vec<Ref>),
    Funcao {
        proto: Arc<ProtoEnviado>,
        capturas: Vec<Ref>,
    },
    Objeto {
        classe: Ref,
        variante: Option<u16>,
        campos: Vec<Ref>,
    },
    Classe(Box<ClasseEnviada>),
    /// Classe embutida (erros, interfaces): cada máquina tem as suas.
    Embutida(u32),
    Memo(Ref),
    Extra(Extra),
}

/// Valores copiados, prontos para atravessar para outra thread.
#[derive(Debug, Default)]
pub(crate) struct Pacote {
    nos: Vec<No>,
    raizes: Vec<Ref>,
    globais: Vec<(u32, Ref)>,
}

impl Pacote {
    /// Quantas globais a máquina que recebe precisa ter.
    pub(crate) fn globais_necessarias(&self) -> usize {
        self.globais
            .iter()
            .map(|(g, _)| *g as usize + 1)
            .max()
            .unwrap_or(0)
    }
}

/// Função já enviada: o original (para comparar o ponteiro), o pacote
/// pronto e as globais que ela usa.
type ProtoEmCache = (Rc<Proto>, Arc<ProtoEnviado>, Rc<[u32]>);

/// O que cada máquina lembra entre um pacote e outro: o bytecode já gravado
/// ou já lido e as classes já vistas.
#[derive(Default)]

pub(crate) struct Caches {
    /// Proto local (pelo endereço) -> bytecode gravado e globais que ele lê.
    enviados: HashMap<usize, ProtoEmCache>,
    /// Bytecode recebido (pelo endereço do `Arc`) -> proto local.
    recebidos: HashMap<usize, (Arc<ProtoEnviado>, Rc<Proto>)>,
    /// Classes da máquina principal pelo número de série.
    classes: HashMap<u64, Rc<ClasseRt>>,
    /// Numa máquina de núcleo: série local -> série da classe original.
    pub(crate) origem: HashMap<u64, u64>,
}

impl Caches {
    /// As classes guardadas (os valores delas, como as variantes sem campos,
    /// são objetos do monte desta máquina).
    pub(crate) fn valores(&self) -> Vec<Valor> {
        self.classes
            .values()
            .map(|c| Valor::Classe(c.clone()))
            .collect()
    }
}

fn erro_copia(nome: &str) -> ErroExec {
    ErroExec::novo(
        "E3130",
        format!("{nome} não passa para outro núcleo"),
    )
    .explicando("`tarefa` e `paralelo para cada` trabalham sobre cópias dos valores, e este tipo de valor (um arquivo aberto, uma conexão, um iterador, outra tarefa) não tem cópia")
    .sugerindo("abra o recurso dentro da função que roda no outro núcleo, ou passe só os dados de que ela precisa")
}

fn erro_interno(o_que: &str) -> ErroExec {
    ErroExec::novo("E3130", format!("cópia entre núcleos com defeito: {o_que}"))
}

fn texto(t: &str) -> Arc<str> {
    Arc::from(t)
}

fn rc_texto(t: &Arc<str>) -> Txt {
    Txt::from(&**t)
}

/// Endereço de um `Rc` (a identidade do valor).
fn ptr<T: ?Sized>(r: &Rc<T>) -> usize {
    Rc::as_ptr(r) as *const () as usize
}

/// Globais que o código de `p` (e das funções dentro dele) lê ou grava.
fn globais_do_proto(p: &Proto, saida: &mut Vec<u32>) {
    for op in &p.codigo {
        if let Op::CarregaGlobal(g) | Op::GuardaGlobal(g) = op {
            saida.push(*g);
        }
    }
    if let Some(c) = p.classe {
        saida.push(c);
    }
    for c in &p.classes {
        saida.extend(c.pai);
        saida.extend(c.interfaces.iter().copied());
        saida.extend(c.mesclas.iter().copied());
        saida.push(c.global);
    }
    for f in &p.protos {
        globais_do_proto(f, saida);
    }
}

// ----- codificação ---------------------------------------------------------------

pub(crate) struct Codificador<'a> {
    vm: &'a Vm,
    caches: &'a mut Caches,
    nos: Vec<No>,
    vistos: HashMap<usize, u32>,
    pendentes: Vec<(u32, Valor)>,
    com_globais: bool,
    globais_vistas: HashSet<u32>,
    globais: Vec<(u32, Ref)>,
}

impl<'a> Codificador<'a> {
    /// `com_globais`: as funções levam as globais que leem (de ida para um
    /// núcleo). Na volta não, porque a máquina principal já tem as dela.
    pub(crate) fn novo(vm: &'a Vm, caches: &'a mut Caches, com_globais: bool) -> Self {
        Codificador {
            vm,
            caches,
            nos: Vec::new(),
            vistos: HashMap::new(),
            pendentes: Vec::new(),
            com_globais,
            globais_vistas: HashSet::new(),
            globais: Vec::new(),
        }
    }

    /// Copia os valores (as raízes do pacote, na ordem).
    pub(crate) fn pacote(mut self, raizes: &[Valor]) -> Resultado<Pacote> {
        let mut rs = Vec::with_capacity(raizes.len());
        for v in raizes {
            rs.push(self.referencia(v)?);
        }
        self.esvaziar()?;
        Ok(Pacote {
            nos: self.nos,
            raizes: rs,
            globais: self.globais,
        })
    }

    fn no(&mut self, chave: usize, v: &Valor) -> Ref {
        if let Some(i) = self.vistos.get(&chave) {
            return Ref::No(*i);
        }
        let i = self.nos.len() as u32;
        self.nos.push(No::Vazio);
        self.vistos.insert(chave, i);
        self.pendentes.push((i, v.clone()));
        Ref::No(i)
    }

    fn referencia(&mut self, v: &Valor) -> Resultado<Ref> {
        Ok(match v {
            Valor::Nulo => Ref::Nulo,
            Valor::Ausente => Ref::Ausente,
            Valor::Logico(b) => Ref::Logico(*b),
            Valor::Inteiro(i) => Ref::Inteiro(*i),
            Valor::Real(r) => Ref::Real(*r),
            Valor::Caractere(c) => Ref::Caractere(*c),
            Valor::Texto(t) => Ref::Texto(texto(t)),
            Valor::Nativa(i) => Ref::Nativa(*i),
            Valor::Intervalo(f) => Ref::Intervalo(f.0, f.1, f.2),
            Valor::Vetor(r) => self.no(ptr(r), v),
            Valor::Dicionario(r) | Valor::Conjunto(r) => self.no(ptr(r), v),
            Valor::Tupla(t) => self.no(Fina::endereco(t), v),
            Valor::Funcao(c) => self.no(ptr(c), v),
            Valor::Celula(c) => self.no(ptr(c), v),
            Valor::Objeto(o) => self.no(crate::monte::Gc::as_ptr(o) as usize, v),
            Valor::Classe(c) => self.no(ptr(c), v),
            Valor::Memo(m) => self.no(ptr(m), v),
            Valor::Extra(e) => self.no(ptr(e), v),
            Valor::Iter(_) => return Err(erro_copia("um iterador")),
            Valor::Nativo(n) => return Err(erro_copia(&format!("um valor de {}", n.nome_tipo()))),
        })
    }

    fn celula(&mut self, c: &Celula) -> Ref {
        self.no(ptr(c), &Valor::Celula(c.clone()))
    }

    fn lista(&mut self, vs: &[Valor]) -> Resultado<Vec<Ref>> {
        let mut r = Vec::with_capacity(vs.len());
        for v in vs {
            r.push(self.referencia(v)?);
        }
        Ok(r)
    }

    fn mapa(&mut self, m: &HashMap<Txt, Valor>) -> Resultado<Vec<(Arc<str>, Ref)>> {
        let mut r = Vec::with_capacity(m.len());
        for (k, v) in m {
            r.push((texto(k), self.referencia(v)?));
        }
        Ok(r)
    }

    fn global(&mut self, g: u32) -> Resultado<()> {
        if !self.com_globais || !self.globais_vistas.insert(g) {
            return Ok(());
        }
        let v = self
            .vm
            .globais
            .get(g as usize)
            .cloned()
            .unwrap_or(Valor::Ausente);
        if matches!(v, Valor::Ausente) {
            return Ok(());
        }
        let r = self.referencia(&v)?;
        self.globais.push((g, r));
        Ok(())
    }

    fn proto(&mut self, p: &Rc<Proto>) -> (Arc<ProtoEnviado>, Rc<[u32]>) {
        if let Some((_, a, g)) = self.caches.enviados.get(&ptr(p)) {
            return (a.clone(), g.clone());
        }
        let mut gs = Vec::new();
        globais_do_proto(p, &mut gs);
        gs.sort_unstable();
        gs.dedup();
        let gs: Rc<[u32]> = Rc::from(gs);
        let a = Arc::new(ProtoEnviado {
            bytes: gandr_bytecode::serial::serializar(p),
        });
        self.caches
            .enviados
            .insert(ptr(p), (p.clone(), a.clone(), gs.clone()));
        (a, gs)
    }

    fn esvaziar(&mut self) -> Resultado<()> {
        while let Some((i, v)) = self.pendentes.pop() {
            let no = match &v {
                Valor::Vetor(r) => No::Vetor(self.lista(&r.borrow())?),
                Valor::Dicionario(r) | Valor::Conjunto(r) => {
                    let conjunto = matches!(v, Valor::Conjunto(_));
                    let entradas = r.borrow().entradas.clone();
                    let mut pares = Vec::with_capacity(entradas.len());
                    for (k, x) in &entradas {
                        pares.push((self.referencia(k)?, self.referencia(x)?));
                    }
                    No::Dic { conjunto, pares }
                }
                Valor::Tupla(t) => No::Tupla(self.lista(t)?),
                Valor::Celula(c) => {
                    let dentro = c.borrow().clone();
                    No::Celula(self.referencia(&dentro)?)
                }
                Valor::Funcao(c) => {
                    let (proto, gs) = self.proto(&c.proto);
                    let capturas = c.capturas.iter().map(|x| self.celula(x)).collect();
                    for g in gs.iter() {
                        self.global(*g)?;
                    }
                    No::Funcao { proto, capturas }
                }
                Valor::Objeto(o) => {
                    let classe = self.referencia(&Valor::Classe(o.classe.clone()))?;
                    let campos = self.lista(&o.campos.borrow())?;
                    No::Objeto {
                        classe,
                        variante: o.variante,
                        campos,
                    }
                }
                Valor::Classe(c) => self.classe(c)?,
                Valor::Memo(m) => No::Memo(self.referencia(&m.funcao)?),
                Valor::Extra(e) => No::Extra((**e).clone()),
                _ => return Err(erro_interno("nó sem tipo")),
            };
            self.nos[i as usize] = no;
        }
        Ok(())
    }

    fn classe(&mut self, c: &Rc<ClasseRt>) -> Resultado<No> {
        if let Some(i) = self.vm.embutidas.iter().position(|e| Rc::ptr_eq(e, c)) {
            return Ok(No::Embutida(i as u32));
        }
        let serial = self
            .caches
            .origem
            .get(&c.serial)
            .copied()
            .unwrap_or(c.serial);
        self.caches
            .classes
            .entry(serial)
            .or_insert_with(|| c.clone());
        let pai = match &c.pai {
            Some(p) => Some(self.referencia(&Valor::Classe(p.clone()))?),
            None => None,
        };
        let estaticos = c.estaticos.borrow().clone();
        let unitarias = c.unitarias.borrow().clone();
        let mut us = Vec::with_capacity(unitarias.len());
        for u in &unitarias {
            us.push(match u {
                Some(v) => Some(self.referencia(v)?),
                None => None,
            });
        }
        let nomes = |v: &[Txt]| v.iter().map(|n| texto(n)).collect::<Vec<_>>();
        Ok(No::Classe(Box::new(ClasseEnviada {
            nome: texto(&c.nome),
            global: c.global,
            tipo: c.tipo,
            pai,
            ancestrais: c.ancestrais.clone(),
            campos: nomes(&c.campos),
            iniciares: self.lista(&c.iniciares)?,
            metodos: self.mapa(&c.metodos)?,
            obter: self.mapa(&c.obter)?,
            definir: self.mapa(&c.definir)?,
            estaticos: self.mapa(&estaticos)?,
            metodos_estaticos: self.mapa(&c.metodos_estaticos)?,
            variantes: c
                .variantes
                .iter()
                .map(|(n, cs)| (texto(n), nomes(cs)))
                .collect(),
            unitarias: us,
            abstrata: c.abstrata,
            eh_erro: c.eh_erro,
            decoradores: nomes(&c.decoradores),
            decoradores_membros: c
                .decoradores_membros
                .iter()
                .map(|(n, ds)| (texto(n), nomes(ds)))
                .collect(),
            nomes_metodos: nomes(&c.nomes_metodos),
            nomes_estaticos: nomes(&c.nomes_estaticos),
            restritos: c
                .restritos
                .iter()
                .map(|(n, (g, k))| (texto(n), *g, *k))
                .collect(),
            reais: nomes(&c.reais),
            campos_reais: c.campos_reais,
            serial,
        })))
    }
}

// ----- decodificação -------------------------------------------------------------

/// Como uma máquina recebe um pacote.
#[derive(Clone, Copy)]
pub(crate) struct Modo {
    /// Grava as globais do pacote nas globais da máquina (ida para um núcleo).
    pub aplicar_globais: bool,
    /// Usa as classes originais que a máquina já conhece (volta de um núcleo).
    pub reusar_classes: bool,
    /// Lembra a série original de cada classe recebida (máquina de núcleo).
    pub lembrar_origem: bool,
}

fn eh_imutavel(no: &No) -> bool {
    matches!(
        no,
        No::Tupla(_)
            | No::Funcao { .. }
            | No::Objeto { .. }
            | No::Classe(_)
            | No::Memo(_)
            | No::Extra(_)
    )
}

/// Nós imutáveis de que `no` precisa prontos antes de ser criado.
fn dependencias(no: &No, saida: &mut Vec<u32>) {
    let mut r = |x: &Ref| {
        if let Ref::No(i) = x {
            saida.push(*i);
        }
    };
    match no {
        No::Tupla(v) => v.iter().for_each(&mut r),
        No::Objeto { classe, .. } => r(classe),
        No::Memo(f) => r(f),
        No::Classe(c) => {
            if let Some(p) = &c.pai {
                r(p);
            }
            c.iniciares.iter().for_each(&mut r);
            for (_, x) in c
                .metodos
                .iter()
                .chain(&c.obter)
                .chain(&c.definir)
                .chain(&c.metodos_estaticos)
            {
                r(x);
            }
        }
        _ => {}
    }
}

struct Decodificador<'a> {
    vm: &'a mut Vm,
    caches: &'a mut Caches,
    pacote: &'a Pacote,
    valores: Vec<Option<Valor>>,
    /// Classes criadas agora (as reusadas já têm os estáticos).
    novas: Vec<bool>,
    modo: Modo,
}

/// Recria na máquina os valores do pacote e devolve as raízes.
pub(crate) fn decodificar(
    vm: &mut Vm,
    caches: &mut Caches,
    pacote: &Pacote,
    modo: Modo,
) -> Resultado<Vec<Valor>> {
    vm.criar_embutidas();
    let n = pacote.nos.len();
    let mut d = Decodificador {
        vm,
        caches,
        pacote,
        valores: vec![None; n],
        novas: vec![false; n],
        modo,
    };
    d.cascas()?;
    d.imutaveis()?;
    d.preencher()?;
    d.dicionarios()?;
    if modo.aplicar_globais {
        for (g, r) in &pacote.globais {
            let v = d.valor(r);
            let g = *g as usize;
            if d.vm.globais.len() <= g {
                d.vm.globais.resize(g + 1, Valor::Ausente);
            }
            d.vm.globais[g] = v;
        }
    }
    Ok(pacote.raizes.iter().map(|r| d.valor(r)).collect())
}

impl Decodificador<'_> {
    fn valor(&self, r: &Ref) -> Valor {
        match r {
            Ref::Nulo => Valor::Nulo,
            Ref::Ausente => Valor::Ausente,
            Ref::Logico(b) => Valor::Logico(*b),
            Ref::Inteiro(i) => Valor::Inteiro(*i),
            Ref::Real(x) => Valor::Real(*x),
            Ref::Caractere(c) => Valor::Caractere(*c),
            Ref::Texto(t) => Valor::Texto(rc_texto(t)),
            Ref::Nativa(i) => Valor::Nativa(*i),
            Ref::Intervalo(a, b, i) => Valor::intervalo(*a, *b, *i),
            Ref::No(i) => self.valores[*i as usize].clone().unwrap_or(Valor::Nulo),
        }
    }

    /// Fase 1: os recipientes mutáveis, vazios por enquanto.
    fn cascas(&mut self) -> Resultado<()> {
        for (i, no) in self.pacote.nos.iter().enumerate() {
            let v = match no {
                No::Vetor(itens) => Valor::Vetor(Rc::new(RefCell::new(
                    crate::Lista::with_capacity(itens.len()),
                ))),
                No::Dic { conjunto, .. } => {
                    let d = Rc::new(RefCell::new(Dic::default()));
                    if *conjunto {
                        Valor::Conjunto(d)
                    } else {
                        Valor::Dicionario(d)
                    }
                }
                No::Celula(_) => Valor::Celula(Rc::new(RefCell::new(Valor::Nulo))),
                No::Embutida(k) => match self.vm.embutidas.get(*k as usize) {
                    Some(c) => Valor::Classe(c.clone()),
                    None => return Err(erro_interno("classe embutida")),
                },
                _ => continue,
            };
            self.valores[i] = Some(v);
        }
        Ok(())
    }

    /// Fase 2: os valores imutáveis, depois das partes de que precisam.
    fn imutaveis(&mut self) -> Resultado<()> {
        let n = self.pacote.nos.len();
        let mut deps = Vec::new();
        for raiz in 0..n {
            if self.valores[raiz].is_some() || !eh_imutavel(&self.pacote.nos[raiz]) {
                continue;
            }
            // pós-ordem sem recursão: (nó, já expandido)
            let mut pilha = vec![(raiz as u32, false)];
            while let Some((i, expandido)) = pilha.pop() {
                let iu = i as usize;
                if self.valores[iu].is_some() {
                    continue;
                }
                if expandido {
                    let v = self.criar(iu)?;
                    self.valores[iu] = Some(v);
                    continue;
                }
                pilha.push((i, true));
                deps.clear();
                dependencias(&self.pacote.nos[iu], &mut deps);
                for &j in &deps {
                    let ju = j as usize;
                    if self.valores[ju].is_none() && eh_imutavel(&self.pacote.nos[ju]) {
                        pilha.push((j, false));
                    }
                }
            }
        }
        Ok(())
    }

    fn proto(&mut self, a: &Arc<ProtoEnviado>) -> Resultado<Rc<Proto>> {
        let chave = Arc::as_ptr(a) as usize;
        if let Some((_, p)) = self.caches.recebidos.get(&chave) {
            return Ok(p.clone());
        }
        let p = gandr_bytecode::serial::desserializar(&a.bytes)
            .map_err(|e| erro_interno(&e.to_string()))?;
        self.caches.recebidos.insert(chave, (a.clone(), p.clone()));
        // ao mandar a mesma função de volta, o mesmo bytecode vai junto
        let mut gs = Vec::new();
        globais_do_proto(&p, &mut gs);
        gs.sort_unstable();
        gs.dedup();
        self.caches
            .enviados
            .entry(ptr(&p))
            .or_insert_with(|| (p.clone(), a.clone(), Rc::from(gs)));
        Ok(p)
    }

    fn mapa(&self, v: &[(Arc<str>, Ref)]) -> HashMap<Txt, Valor> {
        v.iter()
            .map(|(k, x)| (rc_texto(k), self.valor(x)))
            .collect()
    }

    fn criar(&mut self, i: usize) -> Resultado<Valor> {
        let no = &self.pacote.nos[i];
        Ok(match no {
            No::Tupla(v) => Valor::tupla(v.iter().map(|r| self.valor(r)).collect()),
            No::Memo(f) => Valor::Memo(Rc::new(Memo {
                funcao: self.valor(f),
                cache: RefCell::new(Default::default()),
                presos: RefCell::new(Vec::new()),
            })),
            No::Extra(e) => Valor::Extra(Rc::new(e.clone())),
            No::Funcao { proto, capturas } => {
                let proto = self.proto(proto)?;
                let mut cs = Vec::with_capacity(capturas.len());
                for r in capturas {
                    match self.valor(r) {
                        Valor::Celula(c) => cs.push(c),
                        _ => return Err(erro_interno("captura")),
                    }
                }
                Valor::Funcao(Rc::new(Closure {
                    proto,
                    capturas: cs,
                }))
            }
            No::Objeto {
                classe, variante, ..
            } => {
                let Valor::Classe(c) = self.valor(classe) else {
                    return Err(erro_interno("classe do objeto"));
                };
                self.vm.novo_objeto(&c, *variante, Vec::new())
            }
            No::Classe(c) => {
                if self.modo.reusar_classes {
                    if let Some(orig) = self.caches.classes.get(&c.serial) {
                        return Ok(Valor::Classe(orig.clone()));
                    }
                }
                self.novas[i] = true;
                let nomes = |v: &[Arc<str>]| v.iter().map(rc_texto).collect::<Vec<_>>();
                let campos = nomes(&c.campos);
                let indice = campos
                    .iter()
                    .enumerate()
                    .map(|(k, n)| (n.clone(), k))
                    .collect();
                let metodos = self.mapa(&c.metodos);
                let (vtabela, posicao_metodo) = ClasseRt::montar_vtabela(&metodos);
                let pai = match &c.pai {
                    Some(p) => match self.valor(p) {
                        Valor::Classe(p) => Some(p),
                        _ => return Err(erro_interno("classe mãe")),
                    },
                    None => None,
                };
                let rt = ClasseRt {
                    nome: rc_texto(&c.nome),
                    global: c.global,
                    tipo: c.tipo,
                    pai,
                    ancestrais: c.ancestrais.clone(),
                    campos,
                    indice,
                    iniciares: c.iniciares.iter().map(|r| self.valor(r)).collect(),
                    metodos,
                    obter: self.mapa(&c.obter),
                    definir: self.mapa(&c.definir),
                    estaticos: RefCell::new(HashMap::new()),
                    metodos_estaticos: self.mapa(&c.metodos_estaticos),
                    variantes: c
                        .variantes
                        .iter()
                        .map(|(n, cs)| (rc_texto(n), nomes(cs)))
                        .collect(),
                    unitarias: RefCell::new(vec![None; c.unitarias.len()]),
                    abstrata: c.abstrata,
                    eh_erro: c.eh_erro,
                    decoradores: nomes(&c.decoradores),
                    decoradores_membros: c
                        .decoradores_membros
                        .iter()
                        .map(|(n, ds)| (rc_texto(n), nomes(ds)))
                        .collect(),
                    nomes_metodos: nomes(&c.nomes_metodos),
                    nomes_estaticos: nomes(&c.nomes_estaticos),
                    restritos: c
                        .restritos
                        .iter()
                        .map(|(n, g, k)| (rc_texto(n), (*g, *k)))
                        .collect(),
                    reais: nomes(&c.reais),
                    campos_reais: c.campos_reais,
                    serial: ClasseRt::novo_serial(),
                    vtabela,
                    posicao_metodo,
                    molde: Default::default(),
                    simples: Default::default(),
                };
                if self.modo.lembrar_origem {
                    self.caches.origem.insert(rt.serial, c.serial);
                }
                Valor::Classe(Rc::new(rt))
            }
            _ => return Err(erro_interno("nó imutável")),
        })
    }

    /// Fase 3: o conteúdo dos vetores, células, objetos e estáticos.
    fn preencher(&mut self) -> Resultado<()> {
        for (i, no) in self.pacote.nos.iter().enumerate() {
            match (no, &self.valores[i]) {
                (No::Vetor(itens), Some(Valor::Vetor(r))) => {
                    let vs: Vec<Valor> = itens.iter().map(|x| self.valor(x)).collect();
                    *r.borrow_mut() = vs.into();
                }
                (No::Celula(x), Some(Valor::Celula(c))) => {
                    let v = self.valor(x);
                    *c.borrow_mut() = v;
                }
                (No::Objeto { campos, .. }, Some(Valor::Objeto(o))) => {
                    let vs: Vec<Valor> = campos.iter().map(|x| self.valor(x)).collect();
                    *o.campos.borrow_mut() = vs;
                }
                (No::Classe(c), Some(Valor::Classe(rt))) if self.novas[i] => {
                    *rt.estaticos.borrow_mut() = self.mapa(&c.estaticos);
                    *rt.unitarias.borrow_mut() = c
                        .unitarias
                        .iter()
                        .map(|u| u.as_ref().map(|x| self.valor(x)))
                        .collect();
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Fase 4: dicionários e conjuntos, com os objetos já completos (a chave
    /// de um objeto com `dispersão()` chama o método).
    fn dicionarios(&mut self) -> Resultado<()> {
        for (i, no) in self.pacote.nos.iter().enumerate() {
            let No::Dic { pares, .. } = no else {
                continue;
            };
            let r = match &self.valores[i] {
                Some(Valor::Dicionario(r)) | Some(Valor::Conjunto(r)) => r.clone(),
                _ => continue,
            };
            for (k, x) in pares {
                let kv = self.valor(k);
                let xv = self.valor(x);
                let chave = self.vm.chave_em(&r, &kv)?;
                r.borrow_mut().inserir(chave, kv, xv);
            }
        }
        Ok(())
    }
}
