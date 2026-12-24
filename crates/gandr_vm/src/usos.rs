//! O que o programa leu e escreveu nas estruturas, para o passo a passo
//! acender a casa em uso (`v[i]`, `m[i][j]`, `d[chave]`, `no.valor`).
//!
//! Ligado só na reexecução do passo a passo ([`Vm::usos`]). A máquina anota
//! cada leitura e escrita com o número de ordem dela. Quem mostra o passo
//! pergunta duas coisas: o que foi usado desde o passo anterior e o que já
//! foi usado desde que um laço (ou uma chamada) começou. Tudo vem da
//! execução; nada é deduzido do código.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::coletor::Fraca;
use crate::observar::{desembrulhar, endereco_de};
use crate::rapida::MapaRapido;
use crate::valor::Iterador;
use crate::{Txt, Valor, Vm};

/// Usos do mesmo passo que ficam guardados um a um. Uma linha que passa disso
/// (uma chamada que ordena um vetor enorme) avisa que há mais.
pub const MAXIMO_DO_PASSO: usize = 4096;
/// Chaves guardadas de cada dicionário antes de juntar as repetidas.
const MAXIMO_DE_CHAVES: usize = 8192;

/// Um uso desde o último passo.
#[derive(Debug, Clone)]
pub enum Uso {
    /// Posição de um vetor (pelo endereço dele).
    Casa {
        vetor: usize,
        casa: usize,
        escrita: bool,
    },
    /// Letra de um texto (pelo endereço dele), contada em grafemas.
    Letra { texto: usize, casa: usize },
    /// Chave de um dicionário ou conjunto.
    Chave {
        dicionario: usize,
        chave: Valor,
        escrita: bool,
    },
    /// Campo de um objeto (pelo número de criação dele, que não se repete).
    Campo {
        objeto: u64,
        campo: Txt,
        escrita: bool,
    },
}

/// O que segura um endereço anotado: enquanto existir, ele não vira o de
/// outro valor.
#[derive(Debug)]
enum Preso {
    Fraca(Fraca),
    Texto(Txt),
}

impl Preso {
    /// Alguém além deste caderno ainda usa o valor?
    fn vivo(&self) -> bool {
        match self {
            Preso::Fraca(f) => f.vivo(),
            Preso::Texto(t) => Txt::contagem(t) > 1,
        }
    }
}

/// Quando cada casa de um vetor, ou letra de um texto, foi usada pela última
/// vez (0: nunca).
#[derive(Debug)]
struct Casas {
    preso: Preso,
    vez: Vec<u32>,
}

#[derive(Debug)]
struct Chaves {
    preso: Fraca,
    usos: Vec<(u32, Valor)>,
}

/// O caderno de leituras e escritas.
#[derive(Debug, Default)]
pub struct Usos {
    /// O número do último uso.
    vez: Cell<u32>,
    casas: RefCell<MapaRapido<usize, Casas>>,
    chaves: RefCell<MapaRapido<usize, Chaves>>,
    objetos: RefCell<MapaRapido<u64, u32>>,
    /// O texto que cada `para letra em t` aberto percorre, pelo endereço do
    /// iterador (que só guarda as letras, já separadas).
    percorridos: RefCell<MapaRapido<usize, Txt>>,
    do_passo: RefCell<Vec<Uso>>,
    /// O passo usou mais do que [`MAXIMO_DO_PASSO`].
    demais: Cell<bool>,
    /// Com quantos vetores conhecidos vale a pena esquecer os que já morreram.
    limpar_em: Cell<usize>,
}

impl Usos {
    /// O número do último uso: o que vier depois é maior que ele.
    pub fn agora(&self) -> u32 {
        self.vez.get()
    }

    /// Começa um passo: esquece a lista do anterior (as vezes continuam).
    pub fn novo_passo(&self) {
        self.do_passo.borrow_mut().clear();
        self.demais.set(false);
    }

    /// Os usos desde o último [`Usos::novo_passo`], em ordem, e se houve mais
    /// do que coube.
    pub fn do_passo(&self) -> (Vec<Uso>, bool) {
        (self.do_passo.borrow().clone(), self.demais.get())
    }

    /// As casas do vetor usadas depois da vez `desde`, em ordem de posição.
    pub fn casas_desde(&self, vetor: usize, desde: u32) -> Vec<usize> {
        self.casas.borrow().get(&vetor).map_or_else(Vec::new, |c| {
            c.vez
                .iter()
                .enumerate()
                .filter(|(_, &v)| v > desde)
                .map(|(i, _)| i)
                .collect()
        })
    }

    /// As chaves do dicionário usadas depois da vez `desde` (com repetições).
    pub fn chaves_desde(&self, dicionario: usize, desde: u32) -> Vec<Valor> {
        self.chaves
            .borrow()
            .get(&dicionario)
            .map_or_else(Vec::new, |c| {
                c.usos
                    .iter()
                    .filter(|(v, _)| *v > desde)
                    .map(|(_, k)| k.clone())
                    .collect()
            })
    }

    /// O objeto (pelo número de criação) foi usado depois da vez `desde`?
    pub fn objeto_desde(&self, objeto: u64, desde: u32) -> bool {
        self.objetos
            .borrow()
            .get(&objeto)
            .is_some_and(|&v| v > desde)
    }

    /// As letras do texto usadas depois da vez `desde`.
    pub fn letras_desde(&self, texto: &Txt, desde: u32) -> Vec<usize> {
        self.casas_desde(Txt::endereco(texto), desde)
    }

    fn proxima(&self) -> u32 {
        let v = self.vez.get().saturating_add(1);
        self.vez.set(v);
        v
    }

    fn anotar(&self, u: Uso) {
        let mut p = self.do_passo.borrow_mut();
        if p.len() < MAXIMO_DO_PASSO {
            p.push(u);
        } else {
            // ficam os últimos: são os que explicam onde o programa está
            self.demais.set(true);
            p.drain(..MAXIMO_DO_PASSO / 2);
            p.push(u);
        }
    }

    /// Uma casa de um vetor foi lida ou escrita.
    pub(crate) fn casa(&self, v: &Valor, casa: usize, escrita: bool) {
        let Some(e) = endereco_de(v) else { return };
        if self.marcar(e, casa, || Fraca::de(v).map(Preso::Fraca)) {
            self.anotar(Uso::Casa {
                vetor: e,
                casa,
                escrita,
            });
        }
    }

    /// Uma letra de um texto foi lida.
    fn letra(&self, t: &Txt, casa: usize) {
        let texto = Txt::endereco(t);
        if self.marcar(texto, casa, || Some(Preso::Texto(t.clone()))) {
            self.anotar(Uso::Letra { texto, casa });
        }
    }

    /// Guarda a vez da casa `casa` do que está no endereço `e`.
    fn marcar(&self, e: usize, casa: usize, preso: impl FnOnce() -> Option<Preso>) -> bool {
        let vez = self.proxima();
        let mut m = self.casas.borrow_mut();
        if !m.contains_key(&e) {
            let Some(preso) = preso() else { return false };
            if m.len() >= self.limpar_em.get().max(1024) {
                m.retain(|_, c| c.preso.vivo());
                self.limpar_em.set(m.len() * 2);
            }
            m.insert(
                e,
                Casas {
                    preso,
                    vez: Vec::new(),
                },
            );
        }
        let c = m.get_mut(&e).expect("acabou de entrar");
        if c.vez.len() <= casa {
            c.vez.resize(casa + 1, 0);
        }
        c.vez[casa] = vez;
        true
    }

    /// As casas mudaram de lugar (saiu ou entrou um valor no meio): as
    /// posições anotadas não dizem mais nada.
    fn esquecer(&self, v: &Valor) {
        if let Some(e) = endereco_de(v) {
            if let Some(c) = self.casas.borrow_mut().get_mut(&e) {
                c.vez.clear();
            }
            self.do_passo
                .borrow_mut()
                .retain(|u| !matches!(u, Uso::Casa { vetor, .. } if *vetor == e));
        }
    }

    /// Uma chave de um dicionário ou conjunto foi lida ou escrita.
    pub(crate) fn chave(&self, d: &Valor, chave: &Valor, escrita: bool) {
        let Some(e) = endereco_de(d) else { return };
        let vez = self.proxima();
        let mut m = self.chaves.borrow_mut();
        if !m.contains_key(&e) {
            let Some(preso) = Fraca::de(d) else { return };
            if m.len() >= 1024 {
                m.retain(|_, c| c.preso.vivo());
            }
            m.insert(
                e,
                Chaves {
                    preso,
                    usos: Vec::new(),
                },
            );
        }
        let c = m.get_mut(&e).expect("acabou de entrar");
        if c.usos.len() >= MAXIMO_DE_CHAVES {
            c.usos.drain(..MAXIMO_DE_CHAVES / 2);
        }
        c.usos.push((vez, chave.clone()));
        drop(m);
        self.anotar(Uso::Chave {
            dicionario: e,
            chave: chave.clone(),
            escrita,
        });
    }

    /// Um campo de um objeto foi lido ou escrito.
    pub(crate) fn campo(&self, objeto: &Valor, campo: &Txt, escrita: bool) {
        let Valor::Objeto(o) = objeto else { return };
        let vez = self.proxima();
        self.objetos.borrow_mut().insert(o.id, vez);
        self.anotar(Uso::Campo {
            objeto: o.id,
            campo: campo.clone(),
            escrita,
        });
    }

    /// `v[i]` ou `d[k]` lido ou escrito.
    pub(crate) fn indice(&self, c: &Valor, i: &Valor, escrita: bool) {
        match c {
            Valor::Vetor(v) => {
                if let Valor::Inteiro(k) = i {
                    let n = v.borrow().len();
                    if let Some(k) = usize::try_from(*k).ok().filter(|k| *k < n) {
                        self.casa(c, k, escrita);
                    }
                }
            }
            Valor::Texto(t) => {
                // as letras contam em grafemas, que são no máximo os bytes
                if let Valor::Inteiro(k) = i {
                    if let Some(k) = usize::try_from(*k).ok().filter(|k| *k < t.len()) {
                        self.letra(t, k);
                    }
                }
            }
            Valor::Dicionario(_) => self.chave(c, i, escrita),
            _ => {}
        }
    }

    /// Um laço `para cada` começou a percorrer um texto (`None`: outra coisa).
    pub(crate) fn percorrer(&self, it: &Valor, texto: Option<Txt>) {
        let Valor::Iter(it) = it else { return };
        let e = Rc::as_ptr(it) as *const u8 as usize;
        let mut m = self.percorridos.borrow_mut();
        match texto {
            Some(t) => {
                m.insert(e, t);
            }
            None => {
                m.remove(&e);
            }
        }
    }

    /// O laço `para cada` vai entregar o próximo item de um vetor ou a
    /// próxima letra de um texto.
    pub(crate) fn iterador(&self, it: &Valor) {
        let Valor::Iter(it) = it else { return };
        match &*it.borrow() {
            Iterador::Vetor(v, i) if *i < v.borrow().len() => {
                self.casa(&Valor::Vetor(v.clone()), *i, false);
            }
            Iterador::Lista(xs, i) if *i < xs.len() => {
                let e = Rc::as_ptr(it) as *const u8 as usize;
                if let Some(t) = self.percorridos.borrow().get(&e) {
                    self.letra(t, *i);
                }
            }
            _ => {}
        }
    }

    /// Um método da linguagem vai rodar sobre o vetor ou o dicionário `args[0]`.
    pub(crate) fn metodo(&self, nome: &str, args: &[Valor]) {
        let Some(alvo) = args.first() else { return };
        match alvo {
            Valor::Vetor(v) => {
                let n = v.borrow().len();
                let posicao = |k: usize| match args.get(k) {
                    Some(Valor::Inteiro(i)) => usize::try_from(*i).ok().filter(|i| *i < n),
                    _ => None,
                };
                match nome {
                    "trocar" => {
                        if let (Some(i), Some(j)) = (posicao(1), posicao(2)) {
                            self.casa(alvo, i, true);
                            self.casa(alvo, j, true);
                        }
                    }
                    "primeiro" if n > 0 => self.casa(alvo, 0, false),
                    "ultimo" if n > 0 => self.casa(alvo, n - 1, false),
                    "remover" | "removerPrimeiro" | "removerUltimo" | "inserir" | "ordenar"
                    | "ordenarPor" | "inverter" | "embaralhar" | "limpar" | "encaixar" => {
                        self.esquecer(alvo)
                    }
                    _ => {}
                }
            }
            Valor::Dicionario(_) | Valor::Conjunto(_) => {
                if let Some(k) = args.get(1) {
                    let escrita = match nome {
                        "obter" | "contem" => false,
                        "adicionar" | "definirSeAusente" | "remover" => true,
                        _ => return,
                    };
                    self.chave(alvo, k, escrita);
                }
            }
            _ => {}
        }
    }

    /// Os valores guardados aqui, para o coletor dos objetos não os soltar.
    pub(crate) fn valores(&self) -> Vec<Valor> {
        let mut v: Vec<Valor> = self
            .chaves
            .borrow()
            .values()
            .flat_map(|c| c.usos.iter().map(|(_, k)| k.clone()))
            .filter(|k| endereco_de(k).is_some())
            .collect();
        for u in self.do_passo.borrow().iter() {
            if let Uso::Chave { chave, .. } = u {
                if endereco_de(chave).is_some() {
                    v.push(chave.clone());
                }
            }
        }
        v
    }
}

/// O endereço de um valor do montão, para perguntar ao [`Usos`].
pub fn endereco(v: &Valor) -> Option<usize> {
    endereco_de(&desembrulhar(v))
}

impl Vm {
    /// Liga as anotações de uso (só a reexecução do passo a passo pede).
    pub fn anotar_usos(&mut self) -> Rc<Usos> {
        let u = Rc::new(Usos::default());
        self.usos = Some(u.clone());
        u
    }

    /// O inteiro que a variável `nome` da função que está rodando (ou a
    /// global) guarda agora; `None` se ela não existe neste ponto.
    pub fn inteiro_de(&self, nome: &str) -> Option<i64> {
        match self.valor_de(nome)? {
            Valor::Inteiro(n) => Some(n),
            _ => None,
        }
    }

    /// O valor da variável `nome` da função que está rodando (ou da global)
    /// neste ponto.
    pub fn valor_de(&self, nome: &str) -> Option<Valor> {
        let q = self.quadros.last()?;
        let p = &q.closure.proto;
        let pos = q.ip as u32;
        let local = p.nomes_locais.iter().enumerate().rev().find(|(slot, n)| {
            let (ini, fim) = p.vida.get(*slot).copied().unwrap_or((u32::MAX, u32::MAX));
            &***n == nome && ini != u32::MAX && pos >= ini && pos < fim
        });
        if let Some((slot, _)) = local {
            return Some(desembrulhar(self.pilha.get(q.base + slot)?));
        }
        let g = self
            .nomes_globais
            .iter()
            .position(|n| n.as_deref() == Some(nome))?;
        Some(desembrulhar(self.globais.get(g)?))
    }
}
