//! Blocos de registradores: a parte do código rápido que trabalha como uma
//! máquina de registradores.
//!
//! O compilador emite código de pilha: `x = (x * a + b) % m` vira sete
//! instruções que empilham e desempilham. Aqui, cada trecho sem desvio feito
//! só de contas, comparações, leituras e escritas de variáveis (um bloco
//! básico, até o primeiro salto) é traduzido para código de três endereços:
//! cada conta lê as variáveis e as constantes direto do lugar onde estão e
//! escreve num registrador, sem passar pela pilha. A máquina executa o bloco
//! inteiro num passo só do seu laço.
//!
//! As regras são as do código rápido (ver [`crate::rapido`]):
//!
//! - O bloco começa na posição `i` e faz o que as instruções `i..i+tamanho`
//!   fariam. As posições de dentro continuam com a tradução de sempre, então
//!   um salto para o meio do bloco continua certo.
//! - A máquina primeiro calcula tudo nos registradores, sem mudar nada; só
//!   depois de todas as contas darem certo ela grava as variáveis, mexe na
//!   pilha e conta os passos, as comparações, as atribuições e os acessos que
//!   as instruções originais contariam. Se alguma conta não é o caso simples
//!   (um texto, um estouro, uma divisão por zero) ou se alguma conferência
//!   (observador, coletor, limites) cairia no meio do bloco, nada mudou e a
//!   máquina segue pela tradução de sempre da posição `i`, com os mesmos
//!   erros e as mesmas contagens.
//! - Uma leitura de variável depois de uma escrita no mesmo bloco lê o
//!   registrador escrito (a gravação de verdade só acontece no fim).
//! - Só ficam os blocos de um laço que a máquina percorre inteiro de bloco em
//!   bloco, sem voltar ao laço principal, e que gravam só números e lógicos.
//!   As variáveis que esses blocos gravam ficam em registradores
//!   ([`Opnd::V`]) enquanto a máquina segue de um bloco a outro e voltam para
//!   a pilha quando ela sai. Um bloco sozinho, ou um que deixa valores na
//!   pilha, custa mais do que a tradução de sempre (medido nos programas de
//!   `benchmarks/`) e fica de fora; o caminho geral continua no código para
//!   os testes e para mudanças nessa escolha.

use crate::rapido::{Bin, Cmp, Ins};
use crate::{Constante, Op, Proto};
use std::cell::Cell;

/// Registradores de um bloco (a tradução para o bloco antes de passar disso).
pub const REGISTRADORES: usize = 16;
/// Valores que um bloco grava ou deixa na pilha, somados.
pub const RESULTADOS: usize = 8;
/// Valores da pilha de antes do bloco que ele pode consumir.
pub const FUNDO: usize = 4;
/// Instruções originais que um bloco cobre, no máximo.
const MAIOR_BLOCO: usize = 48;
/// Variáveis de uma função que a máquina pode manter em registradores
/// enquanto executa blocos em seguida.
pub const VARIAVEIS: usize = 16;
/// Falhas (casos que não são o simples) depois das quais o bloco desiste e
/// a posição volta a usar só a tradução de sempre.
pub const DESISTE: u32 = 64;

/// Operando de uma conta: um inteiro (ou um lógico, conforme a conta).
/// Os registradores guardam inteiros; um lógico é 0 ou 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opnd {
    /// Registrador escrito antes no bloco.
    R(u8),
    /// Variável local como estava no começo do bloco.
    L(u16),
    /// Variável global como estava no começo do bloco.
    G(u32),
    /// Variável que pode ficar num registrador enquanto os blocos seguem
    /// (posição na tabela [`Rapido::variaveis`](crate::rapido::Rapido)).
    V(u8),
    /// Constante (já com o valor).
    K(i64),
    /// Valor que já estava na pilha antes do bloco: 0 é o do topo.
    F(u8),
}

/// Uma conta do bloco, que escreve no registrador do fim. As três primeiras
/// são as formas mais comuns, com os operandos já separados.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Micro {
    /// Local e constante.
    BinLK(Bin, u16, i64, u8),
    /// Variável de registrador e constante.
    BinVK(Bin, u8, i64, u8),
    /// Registrador e constante.
    BinRK(Bin, u8, i64, u8),
    /// Comparação de registrador com constante.
    CmpRK(Cmp, u8, i64, u8),
    Bin(Bin, Opnd, Opnd, u8),
    Cmp(Cmp, Opnd, Opnd, u8),
    Nao(Opnd, u8),
    Neg(Opnd, u8),
    /// Elemento (inteiro) do vetor guardado numa local.
    Indice(u16, Opnd, u8),
}

/// De onde vem um valor que o bloco grava ou deixa na pilha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fonte {
    /// Registrador com um inteiro.
    RegI(u8),
    /// Registrador com um lógico.
    RegB(u8),
    /// Cópia da local como estava no começo do bloco (qualquer valor).
    Local(u16),
    /// Cópia da global como estava no começo do bloco.
    Global(u32),
    Int(i64),
    Logico(bool),
    /// O valor da pilha de antes do bloco (0 é o do topo), que sai dela.
    Fundo(u8),
}

impl Fonte {
    /// Como operando de uma conta de inteiros.
    fn inteiro(self) -> Option<Opnd> {
        Some(match self {
            Fonte::RegI(r) => Opnd::R(r),
            Fonte::Local(l) => Opnd::L(l),
            Fonte::Global(g) => Opnd::G(g),
            Fonte::Int(k) => Opnd::K(k),
            Fonte::Fundo(j) => Opnd::F(j),
            Fonte::RegB(_) | Fonte::Logico(_) => return None,
        })
    }

    /// Como operando lógico (condição ou `não`).
    fn logico(self) -> Option<Opnd> {
        Some(match self {
            Fonte::RegB(r) => Opnd::R(r),
            Fonte::Local(l) => Opnd::L(l),
            Fonte::Global(g) => Opnd::G(g),
            Fonte::Logico(b) => Opnd::K(b as i64),
            Fonte::Fundo(j) => Opnd::F(j),
            Fonte::RegI(_) | Fonte::Int(_) => return None,
        })
    }
}

/// Onde uma escrita do bloco grava.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destino {
    Local(u16),
    Global(u32),
    /// Variável de registrador (ver [`Opnd::V`]).
    V(u8),
}

/// Como o bloco termina.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fim {
    /// Segue para a instrução depois do bloco.
    Segue,
    /// `PULA d`.
    Pula(u32),
    /// `PULA_SE_FALSO d` com a condição.
    SeFalso(Opnd, u32),
    /// `PULA_SE_VERDADEIRO d` com a condição.
    SeVerdadeiro(Opnd, u32),
}

/// Um bloco de registradores.
#[derive(Debug)]
pub struct Bloco {
    /// Quantas instruções originais o bloco cobre.
    pub tamanho: u32,
    /// Quantos valores da pilha de antes do bloco ele consome.
    pub consome: u8,
    pub micro: Box<[Micro]>,
    /// Escritas, na ordem do código original.
    pub guardas: Box<[(Destino, Fonte)]>,
    /// O que fica na pilha no fim, de baixo para cima.
    pub saidas: Box<[Fonte]>,
    pub fim: Fim,
    pub comparacoes: u32,
    pub acessos: u32,
    /// Maior local que o bloco lê ou grava (para conferir a pilha uma vez).
    pub maior_local: u16,
    /// A tradução de sempre da posição de início, usada quando o bloco não
    /// faz o caso simples.
    pub antes: Ins,
    /// Quantas vezes o bloco não fez o caso simples.
    pub falhas: Cell<u32>,
    /// Só grava números e lógicos em variáveis de registrador, sem mexer na
    /// pilha: a máquina pode deixar as variáveis nos registradores e seguir
    /// para o próximo bloco.
    pub simples: bool,
    /// Comparações, acessos e atribuições do bloco num número só (21 bits
    /// para cada, ver [`contagens`]).
    pub pacote: u64,
    /// O bloco que começa logo depois deste ([`SEM_BLOCO`] se não houver).
    pub seguinte: u32,
    /// O bloco que começa no alvo do salto do fim ([`SEM_BLOCO`] se não
    /// houver).
    pub salto: u32,
    /// Variáveis de registrador que o bloco lê (um bit para cada).
    pub le: u32,
    /// Variáveis de registrador que o bloco grava.
    pub escreve: u32,
    /// O bloco está num laço feito só de blocos: só ele usa variáveis de
    /// registrador.
    pub laco: bool,
}

/// Nenhum bloco (em [`Bloco::seguinte`] e [`Bloco::salto`]).
pub const SEM_BLOCO: u32 = u32::MAX;

/// Separa o [`Bloco::pacote`] somado de vários blocos em comparações,
/// acessos e atribuições. Cada parte tem 21 bits: a máquina soma no máximo
/// 1024 passos de blocos antes de separar, e cada bloco conta pelo menos um
/// passo para cada comparação, acesso ou atribuição.
pub fn contagens(pacote: u64) -> (u64, u64, u64) {
    let m = (1 << 21) - 1;
    (pacote & m, (pacote >> 21) & m, pacote >> 42)
}

/// O alvo de um salto, se a instrução salta.
fn alvo(op: &Op) -> Option<u32> {
    match *op {
        Op::Pulo(d)
        | Op::PuloSeFalso(d)
        | Op::PuloSeVerdadeiro(d)
        | Op::PuloSeFalsoMantem(d)
        | Op::PuloSeVerdadeiroMantem(d)
        | Op::PuloSeNaoNulo(d)
        | Op::SePadrao(_, d)
        | Op::IterProximo(_, d)
        | Op::ParaInicio(_, d)
        | Op::ParaTesta(_, d)
        | Op::Tente(d) => Some(d),
        _ => None,
    }
}

/// A instrução pode estar dentro de um bloco (sem contar os saltos do fim)?
fn de_bloco(p: &Proto, op: &Op) -> bool {
    match *op {
        Op::Const(k) => matches!(p.constantes.get(k as usize), Some(Constante::Inteiro(_))),
        Op::Verdadeiro
        | Op::Falso
        | Op::CarregaLocal(_)
        | Op::GuardaLocal(_)
        | Op::CarregaGlobal(_)
        | Op::GuardaGlobal(_)
        | Op::Nao
        | Op::Neg
        | Op::Indice
        | Op::Pop => true,
        o => Bin::de(o).is_some() || Cmp::de(o).is_some(),
    }
}

#[derive(Clone)]
struct Tradutor {
    pilha: Vec<Fonte>,
    consome: u8,
    regs: u8,
    micro: Vec<Micro>,
    guardas: Vec<(Destino, Fonte)>,
    comparacoes: u32,
    acessos: u32,
    maior_local: u16,
}

impl Tradutor {
    fn tirar(&mut self) -> Option<Fonte> {
        if let Some(f) = self.pilha.pop() {
            return Some(f);
        }
        if self.consome as usize >= FUNDO {
            return None;
        }
        self.consome += 1;
        Some(Fonte::Fundo(self.consome - 1))
    }

    fn registrador(&mut self) -> Option<u8> {
        if self.regs as usize >= REGISTRADORES {
            return None;
        }
        self.regs += 1;
        Some(self.regs - 1)
    }

    /// Uma leitura do começo do bloco ainda vai ser usada (está na pilha
    /// do bloco)? Então a escrita nela fica para depois do bloco, porque a
    /// máquina grava as variáveis em ordem no fim.
    fn lida(&self, f: Fonte) -> bool {
        self.pilha.contains(&f)
    }

    fn local(&mut self, l: u16) {
        self.maior_local = self.maior_local.max(l);
    }

    /// O valor atual da variável (o escrito antes no bloco, se houver).
    /// Um valor da pilha de antes do bloco sai dela uma vez só: lido de novo,
    /// o bloco termina antes.
    fn ler(&self, d: Destino, comeco: Fonte) -> Option<Fonte> {
        match self.guardas.iter().rev().find(|(x, _)| *x == d) {
            Some((_, Fonte::Fundo(_))) => None,
            Some((_, f)) => Some(*f),
            None => Some(comeco),
        }
    }

    fn conta(&mut self, op: Op) -> Option<()> {
        let b = self.tirar()?;
        let a = self.tirar()?;
        let r = self.registrador()?;
        if let Some(o) = Bin::de(op) {
            let m = match (a, b.inteiro()?) {
                (Fonte::Local(l), Opnd::K(k)) => Micro::BinLK(o, l, k, r),
                (Fonte::RegI(x), Opnd::K(k)) => Micro::BinRK(o, x, k, r),
                (a, b) => Micro::Bin(o, a.inteiro()?, b, r),
            };
            self.micro.push(m);
            self.pilha.push(Fonte::RegI(r));
        } else {
            let c = Cmp::de(op)?;
            let m = match (a, b.inteiro()?) {
                (Fonte::RegI(x), Opnd::K(k)) => Micro::CmpRK(c, x, k, r),
                (a, b) => Micro::Cmp(c, a.inteiro()?, b, r),
            };
            self.micro.push(m);
            self.comparacoes += 1;
            self.pilha.push(Fonte::RegB(r));
        }
        Some(())
    }

    /// Traduz uma instrução; `None` quando ela não cabe no bloco (o bloco
    /// termina antes dela).
    fn passo(&mut self, p: &Proto, op: Op) -> Option<()> {
        match op {
            Op::Const(k) => match p.constantes.get(k as usize)? {
                Constante::Inteiro(n) => self.pilha.push(Fonte::Int(*n)),
                _ => return None,
            },
            Op::Verdadeiro => self.pilha.push(Fonte::Logico(true)),
            Op::Falso => self.pilha.push(Fonte::Logico(false)),
            Op::CarregaLocal(l) => {
                self.local(l);
                let f = self.ler(Destino::Local(l), Fonte::Local(l))?;
                self.pilha.push(f);
            }
            Op::CarregaGlobal(g) => {
                let f = self.ler(Destino::Global(g), Fonte::Global(g))?;
                self.pilha.push(f);
            }
            Op::GuardaLocal(l) => {
                self.local(l);
                let f = self.tirar()?;
                if self.lida(Fonte::Local(l)) {
                    return None;
                }
                self.guardas.push((Destino::Local(l), f));
            }
            Op::GuardaGlobal(g) => {
                let f = self.tirar()?;
                if self.lida(Fonte::Global(g)) {
                    return None;
                }
                self.guardas.push((Destino::Global(g), f));
            }
            Op::Pop => {
                // descartar uma cópia de variável ou um valor de antes do
                // bloco solta o valor (o que conta para o coletor): fica com a
                // instrução original
                match self.pilha.last()? {
                    Fonte::Local(_) | Fonte::Global(_) | Fonte::Fundo(_) => return None,
                    _ => {
                        self.pilha.pop();
                    }
                }
            }
            Op::Nao => {
                let a = self.tirar()?.logico()?;
                let r = self.registrador()?;
                self.micro.push(Micro::Nao(a, r));
                self.pilha.push(Fonte::RegB(r));
            }
            Op::Neg => {
                let a = self.tirar()?.inteiro()?;
                let r = self.registrador()?;
                self.micro.push(Micro::Neg(a, r));
                self.pilha.push(Fonte::RegI(r));
            }
            Op::Indice => {
                let i = self.tirar()?.inteiro()?;
                // só o vetor guardado numa local que o bloco não escreveu
                let Fonte::Local(v) = self.tirar()? else {
                    return None;
                };
                let r = self.registrador()?;
                self.micro.push(Micro::Indice(v, i, r));
                self.acessos += 1;
                self.pilha.push(Fonte::RegI(r));
            }
            o => self.conta(o)?,
        }
        Some(())
    }
}

/// Traduz o bloco que começa na posição `i`, se for um, com quantas
/// instruções do código rápido o mesmo trecho daria.
fn bloco(p: &Proto, i: usize, ins: &[Ins]) -> Option<(Bloco, usize)> {
    let c = &p.codigo;
    let mut t = Tradutor {
        pilha: Vec::new(),
        consome: 0,
        regs: 0,
        micro: Vec::new(),
        guardas: Vec::new(),
        comparacoes: 0,
        acessos: 0,
        maior_local: 0,
    };
    let mut fim = Fim::Segue;
    let mut j = i;
    while j < c.len() && j - i < MAIOR_BLOCO {
        let op = c[j];
        match op {
            Op::Pulo(d) => {
                fim = Fim::Pula(d);
                j += 1;
                break;
            }
            Op::PuloSeFalso(d) | Op::PuloSeVerdadeiro(d) => {
                // a condição tem de ser um lógico calculado no bloco ou uma
                // variável
                let cond = match t.pilha.last() {
                    Some(f @ (Fonte::RegB(_) | Fonte::Local(_) | Fonte::Global(_))) => f.logico(),
                    _ => None,
                };
                let Some(cond) = cond else { break };
                t.pilha.pop();
                fim = if matches!(op, Op::PuloSeFalso(_)) {
                    Fim::SeFalso(cond, d)
                } else {
                    Fim::SeVerdadeiro(cond, d)
                };
                j += 1;
                break;
            }
            _ => {}
        }
        if !de_bloco(p, &op) {
            break;
        }
        // a instrução que não cabe fica fora, e o bloco termina antes dela
        let copia = t.clone();
        if t.passo(p, op).is_none() || t.guardas.len() + t.pilha.len() > RESULTADOS {
            t = copia;
            break;
        }
        j += 1;
    }
    let tamanho = j - i;
    // quantas instruções do código rápido o trecho daria
    let mut k = i;
    let mut despachos = 0;
    while k < j {
        k += ins[k].tamanho();
        despachos += 1;
    }
    if tamanho < 2 {
        return None;
    }
    let b = Bloco {
        tamanho: tamanho as u32,
        consome: t.consome,
        micro: t.micro.into_boxed_slice(),
        guardas: t.guardas.into_boxed_slice(),
        saidas: t.pilha.into_boxed_slice(),
        fim,
        comparacoes: t.comparacoes,
        acessos: t.acessos,
        maior_local: t.maior_local,
        antes: ins[i],
        falhas: Cell::new(0),
        simples: false,
        pacote: 0,
        seguinte: SEM_BLOCO,
        salto: SEM_BLOCO,
        le: 0,
        escreve: 0,
        laco: false,
    };
    Some((b, despachos))
}

/// Troca o começo de cada bloco básico de contas pela instrução de bloco.
/// Devolve os blocos e as variáveis de registrador; `ins` é o código rápido
/// já traduzido.
pub fn traduzir_blocos(p: &Proto, ins: &mut [Ins]) -> (Vec<Bloco>, Vec<(Destino, bool)>) {
    let c = &p.codigo;
    let n = c.len();
    // começos de bloco: o início, os alvos de saltos e as posições depois de
    // uma instrução que não entra em bloco (saltos, chamadas, etc.)
    let mut comeco = vec![false; n];
    if n > 0 {
        comeco[0] = true;
    }
    for (i, op) in c.iter().enumerate() {
        if let Some(d) = alvo(op) {
            if let Some(x) = comeco.get_mut(d as usize) {
                *x = true;
            }
        }
        if !de_bloco(p, op) && i + 1 < n {
            comeco[i + 1] = true;
        }
    }
    let mut candidatos: Vec<Option<(Bloco, usize)>> = (0..n)
        .map(|i| if comeco[i] { bloco(p, i, ins) } else { None })
        .collect();
    // um bloco fica quando junta mais instruções do que a tradução de
    // sempre; um que não junta fica só no meio de outros blocos, porque a
    // máquina executa todos em seguida, sem voltar ao laço principal
    let seguintes = |i: usize, b: &Bloco| -> [usize; 2] {
        let proxima = i + b.tamanho as usize;
        match b.fim {
            Fim::Segue => [proxima, usize::MAX],
            Fim::Pula(d) => [d as usize, usize::MAX],
            Fim::SeFalso(_, d) | Fim::SeVerdadeiro(_, d) => [d as usize, proxima],
        }
    };
    // um bloco que mexe na pilha (consome valores dela ou deixa valores
    // nela) ou que grava um valor que não é número nem lógico teria de
    // passar pelo caminho geral, mais caro que a tradução de sempre: fica de
    // fora. Medido nos programas de benchmarks/.
    let escalar = |f: &Fonte| {
        matches!(
            f,
            Fonte::RegI(_) | Fonte::RegB(_) | Fonte::Int(_) | Fonte::Logico(_)
        )
    };
    for c in candidatos.iter_mut() {
        if c.as_ref().is_some_and(|(b, _)| {
            b.consome > 0 || !b.saidas.is_empty() || !b.guardas.iter().all(|g| escalar(&g.1))
        }) {
            *c = None;
        }
    }
    let mut fica: Vec<bool> = candidatos
        .iter()
        .map(|c| c.as_ref().is_some_and(|(_, d)| *d >= 2))
        .collect();
    loop {
        let mut antes = vec![false; n];
        for i in 0..n {
            if let (true, Some((b, _))) = (fica[i], &candidatos[i]) {
                for d in seguintes(i, b) {
                    if let Some(x) = antes.get_mut(d) {
                        *x = true;
                    }
                }
            }
        }
        let mut mudou = false;
        for i in 0..n {
            let Some((b, _)) = &candidatos[i] else {
                continue;
            };
            if !fica[i] && antes[i] && seguintes(i, b).iter().any(|&d| fica.get(d) == Some(&true)) {
                fica[i] = true;
                mudou = true;
            }
        }
        if !mudou {
            break;
        }
    }
    // só os blocos que voltam a si mesmos passando só por blocos: um bloco
    // sozinho, fora de um laço, custa mais do que economiza
    {
        let mut no_laco = vec![false; n];
        for i in 0..n {
            let Some((b, _)) = candidatos[i].as_ref().filter(|_| fica[i]) else {
                continue;
            };
            let mut visto = vec![false; n];
            let mut pilha: Vec<usize> = seguintes(i, b).into_iter().collect();
            while let Some(x) = pilha.pop() {
                if x == i {
                    no_laco[i] = true;
                    break;
                }
                if x < n && fica[x] && !visto[x] {
                    visto[x] = true;
                    if let Some((bx, _)) = &candidatos[x] {
                        pilha.extend(seguintes(x, bx));
                    }
                }
            }
        }
        fica = no_laco;
    }
    let mut blocos = Vec::new();
    for i in 0..n {
        if !fica[i] {
            continue;
        }
        if let Some((b, _)) = candidatos[i].take() {
            if let Ok(x) = u32::try_from(blocos.len()) {
                ins[i] = Ins::Bloco(x);
                blocos.push(b);
            }
        }
    }
    // os blocos seguintes, para a máquina ir de um a outro sem procurar
    let mut posicoes = Vec::with_capacity(blocos.len());
    for (i, x) in ins.iter().enumerate() {
        if matches!(x, Ins::Bloco(_)) {
            posicoes.push(i);
        }
    }
    let de = |pos: usize| match ins.get(pos) {
        Some(Ins::Bloco(b)) => *b,
        _ => SEM_BLOCO,
    };
    for (b, &i) in blocos.iter_mut().zip(posicoes.iter()) {
        let proxima = i + b.tamanho as usize;
        b.seguinte = match b.fim {
            Fim::Pula(_) => SEM_BLOCO,
            _ => de(proxima),
        };
        b.salto = match b.fim {
            Fim::Segue => SEM_BLOCO,
            Fim::Pula(d) | Fim::SeFalso(_, d) | Fim::SeVerdadeiro(_, d) => de(d as usize),
        };
        b.pacote = b.comparacoes as u64 | (b.acessos as u64) << 21 | (b.guardas.len() as u64) << 42;
    }
    // os blocos que voltam a si mesmos passando só por blocos: um laço que a
    // máquina executa inteiro sem voltar ao laço principal
    let k = blocos.len();
    let arestas = |b: &Bloco| {
        [b.seguinte, b.salto]
            .into_iter()
            .filter(|&x| x != SEM_BLOCO)
    };
    for i in 0..k {
        if blocos[i].consome > 0 || !blocos[i].saidas.is_empty() {
            continue;
        }
        let mut visto = vec![false; k];
        let mut pilha: Vec<u32> = arestas(&blocos[i]).collect();
        while let Some(x) = pilha.pop() {
            let x = x as usize;
            if x == i {
                blocos[i].laco = true;
                break;
            }
            if !visto[x] {
                visto[x] = true;
                pilha.extend(arestas(&blocos[x]));
            }
        }
    }
    let variaveis = em_registradores(&mut blocos);
    (blocos, variaveis)
}

/// Escolhe as variáveis que os blocos usam só como números ou lógicos e as
/// troca por variáveis de registrador ([`Opnd::V`]). Devolve a tabela delas,
/// cada uma com o tipo (`true`: lógico).
fn em_registradores(blocos: &mut [Bloco]) -> Vec<(Destino, bool)> {
    let var = |o: Opnd| match o {
        Opnd::L(l) => Some(Destino::Local(l)),
        Opnd::G(g) => Some(Destino::Global(g)),
        _ => None,
    };
    let fonte = |f: Fonte| match f {
        Fonte::Local(l) => Some(Destino::Local(l)),
        Fonte::Global(g) => Some(Destino::Global(g)),
        _ => None,
    };
    // fora: lidas como valor qualquer (copiadas), vetores e as que recebem
    // um valor de antes do bloco
    let mut fora = Vec::new();
    // (variável, é lógico), na ordem em que aparecem
    let mut usadas: Vec<(Destino, bool)> = Vec::new();
    for b in blocos.iter().filter(|b| b.laco) {
        for m in b.micro.iter() {
            let (ops, logico): ([Option<Opnd>; 2], bool) = match *m {
                Micro::BinLK(_, l, _, _) => ([Some(Opnd::L(l)), None], false),
                Micro::Bin(_, a, b, _) | Micro::Cmp(_, a, b, _) => ([Some(a), Some(b)], false),
                Micro::Nao(a, _) => ([Some(a), None], true),
                Micro::Neg(a, _) => ([Some(a), None], false),
                Micro::Indice(v, i, _) => {
                    fora.push(Destino::Local(v));
                    ([Some(i), None], false)
                }
                _ => ([None, None], false),
            };
            usadas.extend(
                ops.into_iter()
                    .flatten()
                    .filter_map(var)
                    .map(|d| (d, logico)),
            );
        }
        if let Fim::SeFalso(c, _) | Fim::SeVerdadeiro(c, _) = b.fim {
            usadas.extend(var(c).map(|d| (d, true)));
        }
        for &(d, f) in b.guardas.iter() {
            match f {
                Fonte::RegI(_) | Fonte::Int(_) => usadas.push((d, false)),
                Fonte::RegB(_) | Fonte::Logico(_) => usadas.push((d, true)),
                _ => {
                    fora.push(d);
                    fora.extend(fonte(f));
                }
            }
        }
        fora.extend(b.saidas.iter().filter_map(|f| fonte(*f)));
    }
    // usada como número e como lógico: fica fora
    for &(d, l) in usadas.iter() {
        if usadas.contains(&(d, !l)) {
            fora.push(d);
        }
    }
    // só vale guardar no registrador o que algum bloco grava (contadores,
    // acumuladores): uma variável só lida já é lida direto do lugar
    let gravadas: Vec<Destino> = blocos
        .iter()
        .filter(|b| b.laco)
        .flat_map(|b| b.guardas.iter().map(|g| g.0))
        .collect();
    let mut tabela: Vec<(Destino, bool)> = Vec::new();
    for (d, l) in usadas {
        if tabela.len() < VARIAVEIS
            && gravadas.contains(&d)
            && !fora.contains(&d)
            && !tabela.iter().any(|x| x.0 == d)
        {
            tabela.push((d, l));
        }
    }
    let slot = |d: Destino| tabela.iter().position(|x| x.0 == d).map(|i| i as u8);
    let trocar = |o: Opnd| match var(o).and_then(slot) {
        Some(v) => Opnd::V(v),
        None => o,
    };
    let escalar = |f: Fonte| {
        matches!(
            f,
            Fonte::RegI(_) | Fonte::RegB(_) | Fonte::Int(_) | Fonte::Logico(_)
        )
    };
    for b in blocos.iter_mut() {
        if !b.laco {
            // grava direto nos lugares, sem registradores
            b.simples =
                b.consome == 0 && b.saidas.is_empty() && b.guardas.iter().all(|g| escalar(g.1));
            continue;
        }
        for m in b.micro.iter_mut() {
            *m = match *m {
                Micro::BinLK(o, l, k, r) => match slot(Destino::Local(l)) {
                    Some(v) => Micro::BinVK(o, v, k, r),
                    None => *m,
                },
                Micro::Bin(o, a, c, r) => Micro::Bin(o, trocar(a), trocar(c), r),
                Micro::Cmp(o, a, c, r) => Micro::Cmp(o, trocar(a), trocar(c), r),
                Micro::Nao(a, r) => Micro::Nao(trocar(a), r),
                Micro::Neg(a, r) => Micro::Neg(trocar(a), r),
                Micro::Indice(v, i, r) => Micro::Indice(v, trocar(i), r),
                outra => outra,
            };
        }
        b.fim = match b.fim {
            Fim::SeFalso(c, d) => Fim::SeFalso(trocar(c), d),
            Fim::SeVerdadeiro(c, d) => Fim::SeVerdadeiro(trocar(c), d),
            f => f,
        };
        for g in b.guardas.iter_mut() {
            if let Some(v) = slot(g.0) {
                g.0 = Destino::V(v);
            }
        }
        b.simples = b.consome == 0
            && b.saidas.is_empty()
            && b.guardas
                .iter()
                .all(|&(d, f)| matches!(d, Destino::V(_)) || escalar(f));
        let bit = |o: Opnd| match o {
            Opnd::V(v) => 1u32 << v,
            _ => 0,
        };
        b.le = b
            .micro
            .iter()
            .map(|m| match *m {
                Micro::BinVK(_, v, _, _) => 1 << v,
                Micro::Bin(_, a, c, _) | Micro::Cmp(_, a, c, _) => bit(a) | bit(c),
                Micro::Nao(a, _) | Micro::Neg(a, _) | Micro::Indice(_, a, _) => bit(a),
                _ => 0,
            })
            .fold(0, |a, x| a | x);
        if let Fim::SeFalso(c, _) | Fim::SeVerdadeiro(c, _) = b.fim {
            b.le |= bit(c);
        }
        b.escreve = b
            .guardas
            .iter()
            .map(|(d, _)| match d {
                Destino::V(v) => 1 << v,
                _ => 0,
            })
            .fold(0, |a, x| a | x);
    }
    tabela
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::rapido::traduzir;
    use gandr_diagnosticos::Span;

    fn proto(ops: &[Op], constantes: &[Constante]) -> Proto {
        let mut p = Proto {
            nome: "f".into(),
            constantes: constantes.to_vec(),
            ..Default::default()
        };
        for op in ops {
            p.emitir(*op, Span::default());
        }
        p
    }

    #[test]
    fn conta_vira_um_bloco_com_registradores() {
        // x = (x * 3 + 1) % 7; pula para o começo
        let p = proto(
            &[
                Op::CarregaLocal(0),
                Op::Const(0),
                Op::Mul,
                Op::Const(1),
                Op::Soma,
                Op::Const(2),
                Op::Resto,
                Op::GuardaLocal(0),
                Op::Pulo(0),
            ],
            &[
                Constante::Inteiro(3),
                Constante::Inteiro(1),
                Constante::Inteiro(7),
            ],
        );
        let r = traduzir(&p);
        let Ins::Bloco(b) = r.ins[0] else {
            panic!("sem bloco: {:?}", r.ins[0]);
        };
        let b = &r.blocos[b as usize];
        assert_eq!(b.tamanho, 9);
        assert_eq!(b.consome, 0);
        // o bloco volta a si mesmo: x fica num registrador enquanto o laço
        // segue (variável V0) e só é gravado na pilha quando a máquina sai
        assert!(b.laco && b.simples);
        assert_eq!(&*r.variaveis, &[(Destino::Local(0), false)]);
        assert_eq!(
            &*b.micro,
            &[
                Micro::BinVK(Bin::Mul, 0, 3, 0),
                Micro::BinRK(Bin::Soma, 0, 1, 1),
                Micro::BinRK(Bin::Resto, 1, 7, 2),
            ]
        );
        assert_eq!(&*b.guardas, &[(Destino::V(0), Fonte::RegI(2))]);
        assert_eq!((b.le, b.escreve), (1, 1));
        assert!(b.saidas.is_empty());
        assert_eq!(b.fim, Fim::Pula(0));
        // a tradução de sempre da posição continua guardada para a volta
        assert_eq!(b.antes, Ins::BinLK(Bin::Mul, 0, 0));
        // as posições de dentro continuam como estavam
        assert_eq!(r.ins[1], Ins::BinK(Bin::Mul, 0));
    }

    #[test]
    fn leitura_depois_da_escrita_usa_o_registrador() {
        // a = a + 1; b = a; se b < 10 ...
        let p = proto(
            &[
                Op::CarregaLocal(0),
                Op::Const(0),
                Op::Soma,
                Op::GuardaLocal(0),
                Op::CarregaLocal(0),
                Op::GuardaLocal(1),
                Op::CarregaLocal(1),
                Op::Const(1),
                Op::Menor,
                Op::PuloSeFalso(0),
            ],
            &[Constante::Inteiro(1), Constante::Inteiro(10)],
        );
        let r = traduzir(&p);
        let Ins::Bloco(b) = r.ins[0] else {
            panic!("sem bloco");
        };
        let b = &r.blocos[b as usize];
        assert_eq!(
            &*b.guardas,
            &[
                (Destino::V(0), Fonte::RegI(0)),
                (Destino::V(1), Fonte::RegI(0))
            ]
        );
        assert_eq!(b.micro[1], Micro::CmpRK(Cmp::Menor, 0, 10, 1));
        assert_eq!(b.fim, Fim::SeFalso(Opnd::R(1), 0));
        assert_eq!(b.comparacoes, 1);
    }

    #[test]
    fn trecho_que_a_traducao_de_sempre_ja_junta_fica_como_esta() {
        // L a; K 1; SOMA; G a: uma superinstrução só
        let p = proto(
            &[
                Op::CarregaLocal(0),
                Op::Const(0),
                Op::Soma,
                Op::GuardaLocal(0),
                Op::Chama(0),
            ],
            &[Constante::Inteiro(1)],
        );
        let r = traduzir(&p);
        assert_eq!(r.ins[0], Ins::BinLKG(Bin::Soma, 0, 0, 0));
        assert!(r.blocos.is_empty());
    }

    #[test]
    fn texto_fica_fora_do_bloco() {
        let p = proto(
            &[
                Op::CarregaLocal(0),
                Op::Const(1),
                Op::Soma,
                Op::Const(1),
                Op::Soma,
                Op::Const(0),
                Op::Soma,
                Op::GuardaLocal(0),
                Op::Pulo(0),
            ],
            &[Constante::Texto("a".into()), Constante::Inteiro(1)],
        );
        let r = traduzir(&p);
        // o bloco pararia antes da constante de texto deixando a conta na
        // pilha, o que custa mais que a tradução de sempre: fica sem bloco
        assert!(r.blocos.is_empty());
        assert!(!r.ins.iter().any(|i| matches!(i, Ins::Bloco(_))));
    }

    #[test]
    fn bloco_sozinho_fora_de_laco_fica_sem_registradores() {
        // x = (x * 3 + 1) % 7 uma vez só, sem voltar
        let p = proto(
            &[
                Op::CarregaLocal(0),
                Op::Const(0),
                Op::Mul,
                Op::Const(1),
                Op::Soma,
                Op::Const(2),
                Op::Resto,
                Op::GuardaLocal(0),
                Op::Chama(0),
            ],
            &[
                Constante::Inteiro(3),
                Constante::Inteiro(1),
                Constante::Inteiro(7),
            ],
        );
        let r = traduzir(&p);
        assert!(r.blocos.is_empty());
        assert!(r.variaveis.is_empty());
    }
}
