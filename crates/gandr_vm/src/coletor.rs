//! Coletor de ciclos sobre a contagem de referências.
//!
//! Os valores do Gandr são contados (`Rc`): um vetor, objeto ou dicionário é
//! liberado quando a última referência some. Um ciclo (`a.outro = b`,
//! `b.outro = a`, ou `v.adicionar(v)`) nunca chega a zero, e sem coletor o
//! programa que cria muitos ciclos só cresce.
//!
//! O coletor segue o algoritmo síncrono de Bacon e Rajan:
//!
//! 1. **Candidatos.** Quando uma referência a uma coleção some e a contagem
//!    dela cai para um valor maior que zero, a coleção pode ter virado lixo
//!    preso num ciclo; ela entra na lista de candidatos (guardada como
//!    referência fraca, que não segura o valor). A máquina avisa nos pontos
//!    em que solta valores: variáveis sobrescritas, quadros que retornam,
//!    resultados descartados, argumentos de funções da biblioteca e os campos
//!    de objetos e coleções liberados.
//! 2. **Coleta.** Quando a lista passa de um limite, o coletor percorre o que
//!    os candidatos alcançam e conta, para cada valor, quantas referências vêm
//!    de dentro desse pedaço (a "exclusão de teste": como se as referências
//!    internas fossem apagadas). Um valor com mais referências do que as
//!    internas é segurado de fora (uma variável, a pilha, uma classe) e está
//!    vivo, assim como tudo o que ele alcança. O resto só é segurado por si
//!    mesmo: é lixo.
//! 3. **Liberação.** O conteúdo do lixo é esvaziado, o que quebra os ciclos,
//!    e a contagem de referências libera o resto.
//!
//! O limite cresce com o tamanho do que a última coleta percorreu, então o
//! custo total fica proporcional ao trabalho do programa.

use crate::valor::{Closure, Dic, Iterador, Memo, Objeto, Valor};
use crate::Txt;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::{Rc, Weak};

/// Referência fraca a um valor que pode estar num ciclo.
#[derive(Debug)]
pub(crate) enum Fraca {
    Vetor(Weak<RefCell<crate::Lista>>),
    Dicionario(Weak<RefCell<Dic>>),
    Conjunto(Weak<RefCell<Dic>>),
    Objeto(Weak<Objeto>),
    Celula(Weak<RefCell<Valor>>),
    Funcao(Weak<Closure>),
    Iter(Weak<RefCell<Iterador>>),
    Memo(Weak<Memo>),
}

impl Fraca {
    pub(crate) fn de(v: &Valor) -> Option<Fraca> {
        Some(match v {
            Valor::Vetor(x) => Fraca::Vetor(Rc::downgrade(x)),
            Valor::Dicionario(x) => Fraca::Dicionario(Rc::downgrade(x)),
            Valor::Conjunto(x) => Fraca::Conjunto(Rc::downgrade(x)),
            Valor::Objeto(x) => Fraca::Objeto(Rc::downgrade(x)),
            Valor::Celula(x) => Fraca::Celula(Rc::downgrade(x)),
            Valor::Funcao(x) if !x.capturas.is_empty() => Fraca::Funcao(Rc::downgrade(x)),
            Valor::Iter(x) => Fraca::Iter(Rc::downgrade(x)),
            Valor::Memo(x) => Fraca::Memo(Rc::downgrade(x)),
            _ => return None,
        })
    }

    fn subir(&self) -> Option<Valor> {
        Some(match self {
            Fraca::Vetor(x) => Valor::Vetor(x.upgrade()?),
            Fraca::Dicionario(x) => Valor::Dicionario(x.upgrade()?),
            Fraca::Conjunto(x) => Valor::Conjunto(x.upgrade()?),
            Fraca::Objeto(x) => Valor::Objeto(x.upgrade()?),
            Fraca::Celula(x) => Valor::Celula(x.upgrade()?),
            Fraca::Funcao(x) => Valor::Funcao(x.upgrade()?),
            Fraca::Iter(x) => Valor::Iter(x.upgrade()?),
            Fraca::Memo(x) => Valor::Memo(x.upgrade()?),
        })
    }
}

/// Tamanho da lista de candidatos que dispara a primeira coleta.
pub const LIMITE_INICIAL: usize = 10_000;

thread_local! {
    static CANDIDATOS: RefCell<Vec<Fraca>> = const { RefCell::new(Vec::new()) };
    static LIMITE: Cell<usize> = const { Cell::new(LIMITE_INICIAL) };
    /// Itens olhados por `filhos` (inclusive números e textos dentro dos
    /// vetores): o custo real de uma coleta.
    static OLHADOS: Cell<usize> = const { Cell::new(0) };
    /// Quantos valores teriam entrado na lista desde a última coleta, contando
    /// os repetidos que ela dispensa. A hora da
    /// coleta segue esta conta, para cair nos mesmos pontos de sempre.
    static EVENTOS: Cell<usize> = const { Cell::new(0) };
    /// Ligado enquanto o coletor solta o lixo: o que sai dali já é lixo e não
    /// precisa voltar para a lista.
    static SOLTANDO: Cell<bool> = const { Cell::new(false) };
    /// Coletas feitas nesta thread (para saber se uma medida passou por uma).
    static COLETAS: Cell<u64> = const { Cell::new(0) };
}

/// A conta da hora da coleta e o número de coletas feitas até agora: um
/// trecho medido entre duas leituras com o mesmo número de coletas somou à
/// conta a diferença das duas.
pub(crate) fn marca_eventos() -> (usize, u64) {
    (EVENTOS.with(|e| e.get()), COLETAS.with(|c| c.get()))
}

/// Uma referência a `v` acabou de sumir e a contagem dele continua maior que
/// zero: `v` vira candidato a raiz de um ciclo.
#[inline]
pub(crate) fn candidato(v: &Valor) {
    if SOLTANDO.with(|s| s.get()) {
        return;
    }
    // A hora da coleta conta toda entrada, repetida ou não, como sempre.
    // Um objeto que já espera a próxima coleta não entra de novo: a coleta
    // percorre cada valor uma vez só, então a repetição não muda nada.
    match v {
        Valor::Objeto(o) => {
            EVENTOS.with(|e| e.set(e.get() + 1));
            if o.na_lista.get() {
                return;
            }
        }
        Valor::Funcao(x) if x.capturas.is_empty() => return,
        Valor::Vetor(_)
        | Valor::Dicionario(_)
        | Valor::Conjunto(_)
        | Valor::Celula(_)
        | Valor::Funcao(_)
        | Valor::Iter(_)
        | Valor::Memo(_) => EVENTOS.with(|e| e.set(e.get() + 1)),
        _ => return,
    }
    entrar_na_lista(v);
}

/// Para o código nativo: o que [`candidato`] faria com o objeto `o`, solto
/// por um quadro que retornou dentro do código nativo (a conta da hora da
/// coleta e a entrada na lista, se ele ainda não está nela).
pub fn objeto_solto(o: &std::rc::Rc<Objeto>) {
    candidato(&Valor::Objeto(o.clone()));
}

/// Para o código nativo: `n` entradas repetidas de objetos que já passaram
/// por [`objeto_solto`] (só contam para a hora da coleta).
pub fn contar_eventos(n: u64) {
    if n > 0 && !SOLTANDO.with(|s| s.get()) {
        EVENTOS.with(|e| e.set(e.get() + n as usize));
    }
}

/// Põe `v` na lista de candidatos. Fora de [`candidato`], que é chamada a
/// cada referência solta e quase sempre só conta: assim a conta fica curta.
#[inline(never)]
fn entrar_na_lista(v: &Valor) {
    let Some(f) = Fraca::de(v) else {
        return;
    };
    let _ = CANDIDATOS.try_with(|c| {
        if let Ok(mut c) = c.try_borrow_mut() {
            c.push(f);
            if let Valor::Objeto(o) = v {
                o.na_lista.set(true);
            }
        }
    });
}

/// A lista de candidatos passou do limite?
#[inline]
pub(crate) fn hora_de_coletar() -> bool {
    EVENTOS.with(|e| e.get()) > LIMITE.with(|l| l.get())
}

/// Quantos candidatos esperam a próxima coleta.
pub fn candidatos_pendentes() -> usize {
    CANDIDATOS
        .try_with(|c| c.try_borrow().map(|c| c.len()).unwrap_or(0))
        .unwrap_or(0)
}

/// O que uma coleta fez.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Coleta {
    /// Valores percorridos (alcançados pelos candidatos).
    pub examinados: usize,
    /// Valores liberados (vetores, dicionários, objetos, funções...).
    pub liberados: usize,
    /// Valores que o aluno enxerga (objetos e coleções) liberados: o nome
    /// (a classe, ou "vetor", "dicionário", "conjunto") e o endereço, que o
    /// painel de memória usa para achar o número que tinha dado ao valor.
    pub valores: Vec<(Txt, usize)>,
}

fn endereco(v: &Valor) -> usize {
    v.endereco().unwrap_or(0)
}

/// Os filhos de `v` que podem estar em ciclos, passados um a um a `por`.
/// `false`: não deu para olhar dentro agora (alguém está mudando o valor);
/// ele conta como vivo.
fn filhos(v: &Valor, por: &mut dyn FnMut(&Valor)) -> bool {
    fn no(x: &Valor) -> bool {
        matches!(
            x,
            Valor::Vetor(_)
                | Valor::Dicionario(_)
                | Valor::Conjunto(_)
                | Valor::Objeto(_)
                | Valor::Celula(_)
                | Valor::Funcao(_)
                | Valor::Tupla(_)
                | Valor::Iter(_)
                | Valor::Memo(_)
        )
    }
    let mut olhados = 0usize;
    let mut por = |x: &Valor| {
        olhados += 1;
        if no(x) {
            por(x);
        }
    };
    match v {
        Valor::Vetor(x) => match x.try_borrow() {
            Ok(b) => b.iter().for_each(&mut por),
            Err(_) => return false,
        },
        Valor::Dicionario(x) | Valor::Conjunto(x) => match x.try_borrow() {
            Ok(b) => b.entradas.iter().for_each(|(k, v)| {
                por(k);
                por(v);
            }),
            Err(_) => return false,
        },
        Valor::Objeto(o) => match o.campos.try_borrow() {
            Ok(b) => b.iter().for_each(&mut por),
            Err(_) => return false,
        },
        Valor::Celula(c) => match c.try_borrow() {
            Ok(b) => por(&b),
            Err(_) => return false,
        },
        Valor::Funcao(f) => {
            for c in &f.capturas {
                por(&Valor::Celula(c.clone()));
            }
        }
        Valor::Tupla(t) => t.iter().for_each(&mut por),
        Valor::Iter(it) => match it.try_borrow() {
            Ok(b) => match &*b {
                Iterador::Vetor(x, _) => por(&Valor::Vetor(x.clone())),
                Iterador::Lista(xs, _) => xs.iter().for_each(&mut por),
                Iterador::Objeto(x) => por(x),
                Iterador::Intervalo(..) | Iterador::Passo(..) => {}
            },
            Err(_) => return false,
        },
        Valor::Memo(m) => {
            por(&m.funcao);
            match m.cache.try_borrow() {
                Ok(b) => b.values().for_each(&mut por),
                Err(_) => return false,
            }
        }
        _ => {}
    }
    OLHADOS.with(|o| o.set(o.get() + olhados));
    true
}

/// Referências fortes ao valor (todas: de dentro e de fora do pedaço).
fn contagem(v: &Valor) -> usize {
    match v {
        Valor::Vetor(x) => Rc::strong_count(x),
        Valor::Dicionario(x) | Valor::Conjunto(x) => Rc::strong_count(x),
        Valor::Objeto(x) => Rc::strong_count(x),
        Valor::Celula(x) => Rc::strong_count(x),
        Valor::Funcao(x) => Rc::strong_count(x),
        Valor::Tupla(x) => crate::Fina::contagem(x),
        Valor::Iter(x) => Rc::strong_count(x),
        Valor::Memo(x) => Rc::strong_count(x),
        _ => usize::MAX,
    }
}

/// Esvazia um valor que é lixo, guardando o conteúdo em `sacola` (que será
/// solta depois, quando nenhum valor do pedaço estiver mais emprestado).
fn esvaziar(v: &Valor, sacola: &mut Vec<Valor>) {
    match v {
        Valor::Vetor(x) => {
            if let Ok(mut b) = x.try_borrow_mut() {
                sacola.append(b.como_vec());
            }
        }
        Valor::Dicionario(x) | Valor::Conjunto(x) => {
            if let Ok(mut b) = x.try_borrow_mut() {
                let d = std::mem::take(&mut *b);
                sacola.extend(d.entradas.into_iter().flat_map(|(k, v)| [k, v]));
            }
        }
        Valor::Objeto(o) => {
            if let Ok(mut b) = o.campos.try_borrow_mut() {
                for c in b.iter_mut() {
                    sacola.push(std::mem::replace(c, Valor::Nulo));
                }
            }
        }
        Valor::Celula(c) => {
            if let Ok(mut b) = c.try_borrow_mut() {
                sacola.push(std::mem::replace(&mut *b, Valor::Nulo));
            }
        }
        Valor::Iter(it) => {
            if let Ok(mut b) = it.try_borrow_mut() {
                let velho = std::mem::replace(&mut *b, Iterador::Lista(Vec::new(), 0));
                match velho {
                    Iterador::Vetor(x, _) => sacola.push(Valor::Vetor(x)),
                    Iterador::Lista(xs, _) => sacola.extend(xs),
                    Iterador::Objeto(x) => sacola.push(x),
                    Iterador::Intervalo(..) | Iterador::Passo(..) => {}
                }
            }
        }
        Valor::Memo(m) => {
            if let Ok(mut b) = m.cache.try_borrow_mut() {
                sacola.extend(b.drain().map(|(_, v)| v));
            }
        }
        // Funções e tuplas não mudam: um ciclo por elas passa sempre por uma
        // célula, vetor ou objeto, que é esvaziado.
        _ => {}
    }
}

/// Como [`esvaziar`], mas um campo de objeto que aponta para outro objeto
/// do lixo sai na hora (a lista dos nós ainda segura o alvo, então nada é
/// liberado aqui): só o resto passa pela sacola.
fn esvaziar_lixo(v: &Valor, vivo: &[bool], sacola: &mut Vec<Valor>) {
    let Valor::Objeto(o) = v else {
        esvaziar(v, sacola);
        return;
    };
    if let Ok(mut b) = o.campos.try_borrow_mut() {
        for c in b.iter_mut() {
            let velho = std::mem::replace(c, Valor::Nulo);
            if let Valor::Objeto(f) = &velho {
                let k = f.no.get();
                if k != 0 && !vivo[k as usize - 1] {
                    drop(velho);
                    continue;
                }
            }
            if velho.endereco().is_some() {
                sacola.push(velho);
            }
        }
    }
}

/// Dispersão dos endereços no índice do coletor: o índice só serve para
/// achar um nó pelo endereço (nunca é percorrido), então a função não muda
/// o resultado; é bem mais barata que a SipHash padrão.
#[derive(Default, Clone, Copy)]
struct DispersaoEndereco;

#[derive(Default)]
struct HashEndereco(u64);

impl std::hash::BuildHasher for DispersaoEndereco {
    type Hasher = HashEndereco;

    fn build_hasher(&self) -> HashEndereco {
        HashEndereco(0)
    }
}

impl std::hash::Hasher for HashEndereco {
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = (self.0.rotate_left(8) ^ *b as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
    }

    fn write_usize(&mut self, n: usize) {
        // os endereços são múltiplos de 8: os bits de baixo não dizem nada
        let x = (n as u64) >> 3;
        self.0 = x.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    }

    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 31)
    }
}

/// Coleta os ciclos que os candidatos alcançam. Devolve o que foi feito.
/// `valores`: anotar o nome e o endereço de cada liberado (só o painel de
/// memória usa).
pub(crate) fn coletar(valores: bool) -> Coleta {
    EVENTOS.with(|e| e.set(0));
    COLETAS.with(|c| c.set(c.get() + 1));
    let fracas: Vec<Fraca> = CANDIDATOS
        .try_with(|c| {
            c.try_borrow_mut()
                .map(|mut c| std::mem::take(&mut *c))
                .unwrap_or_default()
        })
        .unwrap_or_default();
    // Os nós: uma referência forte a cada valor alcançado, sem repetição,
    // numerados na ordem em que aparecem. O número de um objeto fica nele
    // mesmo (`Objeto::no`); o dos outros valores, num índice pelo endereço.
    // Os números dos filhos de cada nó ficam numa lista só
    // (`alvos[faixa[i].0..faixa[i].1]`), olhados uma vez.
    let mut nos: Vec<Valor> = Vec::new();
    let mut indice: HashMap<usize, usize, DispersaoEndereco> = HashMap::default();
    let mut opacos: Vec<bool> = Vec::new();
    let mut faixa: Vec<(u32, u32)> = Vec::new();
    let mut alvos: Vec<usize> = Vec::new();
    let mut abertos: Vec<usize> = Vec::new();
    let mut olhados_aqui = 0usize;
    OLHADOS.with(|o| o.set(0));
    fn descobrir(
        v: &Valor,
        nos: &mut Vec<Valor>,
        indice: &mut HashMap<usize, usize, DispersaoEndereco>,
        abertos: &mut Vec<usize>,
    ) -> usize {
        let i = nos.len();
        if let Valor::Objeto(o) = v {
            let k = o.no.get();
            if k != 0 {
                return k as usize - 1;
            }
            o.no.set(i as u32 + 1);
        } else {
            match indice.entry(endereco(v)) {
                std::collections::hash_map::Entry::Occupied(e) => return *e.get(),
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert(i);
                }
            }
        }
        nos.push(v.clone());
        abertos.push(i);
        i
    }
    for f in fracas {
        if let Some(v) = f.subir() {
            if let Valor::Objeto(o) = &v {
                o.na_lista.set(false);
            }
            descobrir(&v, &mut nos, &mut indice, &mut abertos);
        }
        while let Some(i) = abertos.pop() {
            let ini = alvos.len() as u32;
            // Objetos (o caso comum) sem passar pela função genérica.
            let ok = if let Valor::Objeto(o) = &nos[i] {
                let o = o.clone();
                let r = match o.campos.try_borrow() {
                    Ok(cs) => {
                        olhados_aqui += cs.len();
                        for x in cs.iter() {
                            match x {
                                Valor::Objeto(f) => {
                                    let k = f.no.get();
                                    let j = if k != 0 {
                                        k as usize - 1
                                    } else {
                                        descobrir(x, &mut nos, &mut indice, &mut abertos)
                                    };
                                    alvos.push(j);
                                }
                                Valor::Vetor(_)
                                | Valor::Dicionario(_)
                                | Valor::Conjunto(_)
                                | Valor::Celula(_)
                                | Valor::Funcao(_)
                                | Valor::Tupla(_)
                                | Valor::Iter(_)
                                | Valor::Memo(_) => {
                                    let j = descobrir(x, &mut nos, &mut indice, &mut abertos);
                                    alvos.push(j);
                                }
                                _ => {}
                            }
                        }
                        true
                    }
                    Err(_) => false,
                };
                r
            } else {
                let v = nos[i].clone();
                filhos(&v, &mut |x| {
                    let j = descobrir(x, &mut nos, &mut indice, &mut abertos);
                    alvos.push(j);
                })
            };
            if faixa.len() < nos.len() {
                faixa.resize(nos.len(), (0, 0));
                opacos.resize(nos.len(), false);
            }
            faixa[i] = (ini, alvos.len() as u32);
            opacos[i] = !ok;
        }
    }
    drop(indice);
    let olhados = OLHADOS.with(|o| o.replace(0)) + olhados_aqui;
    let n = nos.len();
    if n == 0 {
        return Coleta::default();
    }
    // Os números ficam nos objetos até o lixo ser esvaziado (`esvaziar_lixo`
    // os usa) e saem antes de qualquer soltura.
    faixa.resize(n, (0, 0));
    opacos.resize(n, false);
    // Referências internas: quantas setas de dentro do pedaço chegam em cada nó.
    let mut internas = vec![0usize; n];
    for &a in &alvos {
        internas[a] += 1;
    }
    // Vivos: segurados de fora (a lista `nos` segura uma referência a cada um)
    // e tudo o que eles alcançam.
    let mut vivo = vec![false; n];
    let mut pendentes: Vec<usize> = Vec::new();
    for i in 0..n {
        let de_fora = contagem(&nos[i]).saturating_sub(1) > internas[i];
        if de_fora || opacos[i] {
            vivo[i] = true;
            pendentes.push(i);
        }
    }
    while let Some(i) = pendentes.pop() {
        let (ini, fim) = faixa[i];
        for &a in &alvos[ini as usize..fim as usize] {
            if !vivo[a] {
                vivo[a] = true;
                pendentes.push(a);
            }
        }
    }
    let mut coleta = Coleta {
        examinados: n,
        ..Coleta::default()
    };
    let mut sacola = Vec::new();
    for (i, v) in nos.iter().enumerate() {
        if vivo[i] {
            continue;
        }
        coleta.liberados += 1;
        if !valores {
            esvaziar_lixo(v, &vivo, &mut sacola);
            continue;
        }
        let nome: Option<Txt> = match v {
            Valor::Objeto(o) => Some(o.classe.nome.clone()),
            Valor::Vetor(_) => Some("vetor".into()),
            Valor::Dicionario(_) => Some("dicionário".into()),
            Valor::Conjunto(_) => Some("conjunto".into()),
            _ => None,
        };
        if let Some(nome) = nome {
            coleta.valores.push((nome, endereco(v)));
        }
        esvaziar_lixo(v, &vivo, &mut sacola);
    }
    // O próximo limite acompanha o custo do que foi percorrido: um vetor de
    // dez milhões de números é um nó só, mas olhar dentro dele custa dez
    // milhões. Sem isso, encher um vetor grande (que entra na lista a cada
    // `adicionar`) disparava uma coleta inteira a cada dez mil itens, e o
    // tempo crescia com o quadrado do tamanho.
    for v in &nos {
        if let Valor::Objeto(o) = v {
            o.no.set(0);
        }
    }
    LIMITE.with(|l| l.set(LIMITE_INICIAL.max(n).max(olhados)));
    SOLTANDO.with(|s| s.set(true));
    drop(nos);
    crate::memoria::soltar_todos(sacola);
    SOLTANDO.with(|s| s.set(false));
    coleta
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um vetor grande de números é um nó só, mas cada coleta o percorre
    /// inteiro: a próxima coleta tem de esperar o bastante para pagar isso.
    #[test]
    fn o_limite_acompanha_o_custo_de_olhar_dentro_dos_vetores() {
        let v = Valor::vetor((0..400_000).map(Valor::Inteiro).collect());
        candidato(&v);
        let c = coletar(true);
        assert_eq!(c.liberados, 0);
        assert!(
            LIMITE.with(|l| l.get()) >= 100_000,
            "{}",
            LIMITE.with(|l| l.get())
        );
        // encher o vetor punha ele na lista a cada item: agora são poucas coletas
        let mut coletas = 0;
        for _ in 0..200_000 {
            candidato(&v);
            if hora_de_coletar() {
                coletar(true);
                coletas += 1;
            }
        }
        assert!(coletas <= 2, "{coletas} coletas");
        LIMITE.with(|l| l.set(LIMITE_INICIAL));
    }
}
