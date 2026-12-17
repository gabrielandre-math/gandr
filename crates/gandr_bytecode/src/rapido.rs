//! Código rápido: a forma do bytecode que a máquina virtual executa.
//!
//! O compilador emite só as instruções de [`Op`]; é esse código que o
//! desmontador mostra, que o depurador e o rastreio percorrem e que conta os
//! passos de `--medir` e `contar operações`. Na primeira execução de uma
//! função, a máquina deriva dele um vetor paralelo, do mesmo tamanho, em que
//! algumas posições trocam a instrução original por uma
//! **superinstrução** (os padrões mais comuns que o compilador emite, como
//! "carregar local, carregar constante, somar, guardar local") ou por uma
//! instrução com **cache inline** (acesso a campo e chamada de método).
//!
//! Regras que mantêm o comportamento igual ao do código original:
//!
//! - A posição `i` do código rápido sempre começa a fazer o que a posição `i`
//!   do original faz. Uma superinstrução que cobre as posições `i..i+k`
//!   deixa as posições seguintes como estavam (ou com a superinstrução que
//!   começa nelas), então um salto para o meio do grupo continua certo.
//! - A superinstrução só faz o caminho rápido quando nenhuma conferência cai
//!   no meio do grupo (observador, coletor, limites) e quando o caso é o
//!   simples (inteiros sem estouro, índice dentro do vetor). Em qualquer outro
//!   caso a máquina executa só a primeira instrução original (`codigo[i]`),
//!   e o resto do grupo segue instrução por instrução, com os mesmos erros e
//!   as mesmas contagens.
//! - Os contadores (passos, comparações, atribuições, acessos) andam o mesmo
//!   que andariam as instruções do grupo.
//!
//! Este código não é serializado nem mostrado: só existe na memória da
//! máquina.

use crate::{Constante, Op, Proto};
use std::cell::Cell;

/// Operação de duas entradas que tem caminho rápido (inteiros, e reais nas
/// quatro primeiras e na divisão).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bin {
    Soma,
    Sub,
    Mul,
    Div,
    Resto,
    DivInt,
    BitE,
    BitOu,
    BitXou,
}

impl Bin {
    pub fn de(op: Op) -> Option<Bin> {
        Some(match op {
            Op::Soma => Bin::Soma,
            Op::Sub => Bin::Sub,
            Op::Mul => Bin::Mul,
            Op::Div => Bin::Div,
            Op::Resto => Bin::Resto,
            Op::DivInt => Bin::DivInt,
            Op::BitE => Bin::BitE,
            Op::BitOu => Bin::BitOu,
            Op::BitXou => Bin::BitXou,
            _ => return None,
        })
    }

    pub fn op(self) -> Op {
        match self {
            Bin::Soma => Op::Soma,
            Bin::Sub => Op::Sub,
            Bin::Mul => Op::Mul,
            Bin::Div => Op::Div,
            Bin::Resto => Op::Resto,
            Bin::DivInt => Op::DivInt,
            Bin::BitE => Op::BitE,
            Bin::BitOu => Op::BitOu,
            Bin::BitXou => Op::BitXou,
        }
    }
}

/// Comparação com caminho rápido entre inteiros.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    Igual,
    Diferente,
    Menor,
    MenorIgual,
    Maior,
    MaiorIgual,
}

impl Cmp {
    pub fn de(op: Op) -> Option<Cmp> {
        Some(match op {
            Op::Igual => Cmp::Igual,
            Op::Diferente => Cmp::Diferente,
            Op::Menor => Cmp::Menor,
            Op::MenorIgual => Cmp::MenorIgual,
            Op::Maior => Cmp::Maior,
            Op::MaiorIgual => Cmp::MaiorIgual,
            _ => return None,
        })
    }

    #[inline(always)]
    pub fn inteiros(self, x: i64, y: i64) -> bool {
        match self {
            Cmp::Igual => x == y,
            Cmp::Diferente => x != y,
            Cmp::Menor => x < y,
            Cmp::MenorIgual => x <= y,
            Cmp::Maior => x > y,
            Cmp::MaiorIgual => x >= y,
        }
    }
}

/// Uma instrução do código rápido. Nos comentários, `L` é carregar local,
/// `K` é carregar uma constante inteira, `G` é guardar e `PSF` é
/// `PULA_SE_FALSO`; o número entre parênteses é quantas instruções
/// originais a superinstrução cobre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ins {
    /// A instrução original, sem troca.
    Op(Op),
    /// `L a; L b; op` (3): empilha o resultado.
    BinLL(Bin, u16, u16),
    /// `L a; K k; op` (3); `k` é a posição da constante.
    BinLK(Bin, u16, u32),
    /// `L a; L b; op; G d` (4).
    BinLLG(Bin, u16, u16, u16),
    /// `L a; K k; op; G d` (4), como em `i += 1`.
    BinLKG(Bin, u16, u32, u16),
    /// `K k; op` (2): conta entre o topo da pilha e a constante.
    BinK(Bin, u32),
    /// `op; G d` (2): conta entre os dois do topo e guarda na local.
    BinG(Bin, u16),
    /// `op; GUARDA_GLOBAL g` (2).
    BinGG(Bin, u32),
    /// `L a; L b; cmp; PSF d` (4).
    CmpLLSalto(Cmp, u16, u16, u32),
    /// `L a; K k; cmp; PSF d` (4).
    CmpLKSalto(Cmp, u16, u32, u32),
    /// `L b; cmp; PSF d` (3): compara o topo da pilha com a local.
    CmpLSalto(Cmp, u16, u32),
    /// `K k; cmp; PSF d` (3): compara o topo da pilha com a constante.
    CmpKSalto(Cmp, u32, u32),
    /// `cmp; PSF d` (2): compara os dois do topo.
    CmpSalto(Cmp, u32),
    /// `L v; L i; INDICE` (3): elemento de um vetor.
    IndiceLL(u16, u16),
    /// `PARA_TESTA s d; L s; G v` (3): testa o laço numérico e copia o
    /// contador para a variável do laço.
    ParaTestaCopia(u16, u32, u16),
    /// `PARA_INCREMENTA s; PULA d` (2).
    ParaIncrPula(u16, u32),
    /// `OBTEM_MEMBRO` com cache inline: constante do nome e cache.
    ObtemCache(u32, u32),
    /// `GUARDA_MEMBRO` com cache inline.
    GuardaCache(u32, u32),
    /// `CHAMA_METODO_NOME` com cache inline: nome, argumentos e cache.
    ChamaCache(u32, u8, u32),
    /// `L l; OBTEM_MEMBRO k` (2): campo de um objeto guardado numa local,
    /// com o cache inline do `OBTEM_MEMBRO`.
    ObtemLC(u16, u32, u32),
    /// `L l; OBTEM_MEMBRO k1; OBTEM_MEMBRO k2` (3): campo do campo (como
    /// `p.pos.x`), com os dois caches inline (nome e cache de cada um).
    ObtemLCC(u16, u16, u16, u16, u16),
    /// Bloco de registradores (ver [`crate::registros`]): posição na
    /// tabela de blocos.
    Bloco(u32),
}

impl Ins {
    /// Quantas instruções originais esta instrução cobre.
    pub fn tamanho(&self) -> usize {
        match self {
            Ins::Op(_)
            | Ins::ObtemCache(..)
            | Ins::GuardaCache(..)
            | Ins::ChamaCache(..)
            | Ins::Bloco(_) => 1,
            Ins::BinK(..)
            | Ins::BinG(..)
            | Ins::BinGG(..)
            | Ins::CmpSalto(..)
            | Ins::ParaIncrPula(..)
            | Ins::ObtemLC(..) => 2,
            Ins::BinLL(..)
            | Ins::BinLK(..)
            | Ins::CmpLSalto(..)
            | Ins::CmpKSalto(..)
            | Ins::IndiceLL(..)
            | Ins::ParaTestaCopia(..)
            | Ins::ObtemLCC(..) => 3,
            Ins::BinLLG(..) | Ins::BinLKG(..) | Ins::CmpLLSalto(..) | Ins::CmpLKSalto(..) => 4,
        }
    }
}

/// Número de entradas de cada cache inline (sítios polimórficos, como um
/// método chamado em objetos de duas classes, ficam com as duas).
pub const ENTRADAS_CACHE: usize = 2;

/// Uma entrada de cache inline: a chave identifica a classe do objeto (um
/// número que a máquina dá a cada classe, nunca repetido; 0 é vazio) e o
/// valor é a posição do campo ou do método nela.
#[derive(Debug, Default)]
pub struct EntradaCache {
    pub chave: Cell<u64>,
    pub valor: Cell<u32>,
}

/// Cache inline de um acesso a membro.
#[derive(Debug, Default)]
pub struct CacheMembro {
    pub entradas: [EntradaCache; ENTRADAS_CACHE],
    /// Próxima entrada a ser trocada quando o cache está cheio.
    pub proxima: Cell<u8>,
}

impl CacheMembro {
    /// Valor guardado para a chave, se houver.
    #[inline(always)]
    pub fn buscar(&self, chave: u64) -> Option<u32> {
        self.entradas
            .iter()
            .find(|e| e.chave.get() == chave)
            .map(|e| e.valor.get())
    }

    /// Guarda o valor da chave (numa entrada vazia, ou na vez da troca).
    pub fn guardar(&self, chave: u64, valor: u32) {
        let livre = self.entradas.iter().position(|e| e.chave.get() == 0);
        let i = match livre {
            Some(i) => i,
            None => {
                let i = self.proxima.get() as usize % ENTRADAS_CACHE;
                self.proxima.set(((i + 1) % ENTRADAS_CACHE) as u8);
                i
            }
        };
        self.entradas[i].chave.set(chave);
        self.entradas[i].valor.set(valor);
    }
}

/// O código rápido de uma função.
#[derive(Debug, Default)]
pub struct Rapido {
    pub ins: Box<[Ins]>,
    pub caches: Box<[CacheMembro]>,
    /// Blocos de registradores, apontados por [`Ins::Bloco`].
    pub blocos: Box<[crate::registros::Bloco]>,
    /// Onde fica cada variável de registrador dos blocos.
    /// (o lugar e se é lógico).
    pub variaveis: Box<[(crate::registros::Destino, bool)]>,
    /// Maior local que algum bloco lê ou grava.
    pub maior_local_blocos: u16,
    /// Quantas vezes a função foi chamada pelo interpretador, para o
    /// acelerador nativo decidir quando compilá-la (`u32::MAX`: desistiu).
    pub chamadas: Cell<u32>,
    /// Para cada posição: quantas vezes um salto para trás voltou a ela (o
    /// começo de um laço), com o mesmo uso de `chamadas`.
    pub voltas: Box<[Cell<u32>]>,
}

impl Rapido {
    /// Constante inteira na posição `k` (a tradução só usa posições de
    /// constantes inteiras).
    #[inline(always)]
    pub fn inteiro(proto: &Proto, k: u32) -> i64 {
        match proto.constantes[k as usize] {
            Constante::Inteiro(n) => n,
            _ => 0,
        }
    }

    /// Constante de texto na posição `k` (o nome de um membro).
    #[inline(always)]
    pub fn texto(proto: &Proto, k: u32) -> &str {
        match &proto.constantes[k as usize] {
            Constante::Texto(t) => t,
            _ => "",
        }
    }
}

/// Deriva o código rápido de uma função.
pub fn traduzir(p: &Proto) -> Rapido {
    let c = &p.codigo;
    let n = c.len();
    let inteiro = |i: usize| -> Option<u32> {
        match c.get(i) {
            Some(Op::Const(k)) if matches!(p.constantes[*k as usize], Constante::Inteiro(_)) => {
                Some(*k)
            }
            _ => None,
        }
    };
    let local = |i: usize| -> Option<u16> {
        match c.get(i) {
            Some(Op::CarregaLocal(l)) => Some(*l),
            _ => None,
        }
    };
    let guarda = |i: usize| -> Option<u16> {
        match c.get(i) {
            Some(Op::GuardaLocal(l)) => Some(*l),
            _ => None,
        }
    };
    let bin = |i: usize| c.get(i).and_then(|o| Bin::de(*o));
    let cmp = |i: usize| c.get(i).and_then(|o| Cmp::de(*o));
    let salto = |i: usize| -> Option<u32> {
        match c.get(i) {
            Some(Op::PuloSeFalso(d)) => Some(*d),
            _ => None,
        }
    };
    let dinamico = |i: usize| p.dinamicos.binary_search(&(i as u32)).is_ok();
    // o cache inline de cada acesso a membro (só onde a máquina não confere
    // a visibilidade), numerado antes para as instruções fundidas usarem o
    // mesmo cache que a instrução sozinha
    let mut caches: Vec<Option<u32>> = Vec::with_capacity(n);
    let mut ncaches = 0u32;
    for (i, op) in c.iter().enumerate() {
        let tem = matches!(
            op,
            Op::ObtemNome(_) | Op::GuardaNome(_) | Op::ChamaMetodoNome(..)
        ) && !dinamico(i);
        caches.push(tem.then(|| {
            ncaches += 1;
            ncaches - 1
        }));
    }
    // `OBTEM_MEMBRO` com cache na posição `i`: nome e cache
    let obtem = |i: usize| -> Option<(u32, u32)> {
        match (c.get(i), caches.get(i)) {
            (Some(Op::ObtemNome(k)), Some(Some(s))) => Some((*k, *s)),
            _ => None,
        }
    };
    let curto = |x: u32| u16::try_from(x).ok();
    let mut ins = Vec::with_capacity(n);
    for i in 0..n {
        let r = (|| {
            // quatro instruções
            if let (Some(a), Some(b), Some(o), Some(d)) =
                (local(i), local(i + 1), cmp(i + 2), salto(i + 3))
            {
                return Ins::CmpLLSalto(o, a, b, d);
            }
            if let (Some(a), Some(k), Some(o), Some(d)) =
                (local(i), inteiro(i + 1), cmp(i + 2), salto(i + 3))
            {
                return Ins::CmpLKSalto(o, a, k, d);
            }
            if let (Some(a), Some(b), Some(o), Some(d)) =
                (local(i), local(i + 1), bin(i + 2), guarda(i + 3))
            {
                return Ins::BinLLG(o, a, b, d);
            }
            if let (Some(a), Some(k), Some(o), Some(d)) =
                (local(i), inteiro(i + 1), bin(i + 2), guarda(i + 3))
            {
                return Ins::BinLKG(o, a, k, d);
            }
            // três instruções
            if let (Some(a), Some(b), Some(o)) = (local(i), local(i + 1), bin(i + 2)) {
                return Ins::BinLL(o, a, b);
            }
            if let (Some(a), Some(k), Some(o)) = (local(i), inteiro(i + 1), bin(i + 2)) {
                return Ins::BinLK(o, a, k);
            }
            if let (Some(v), Some(x), Some(Op::Indice)) = (local(i), local(i + 1), c.get(i + 2)) {
                return Ins::IndiceLL(v, x);
            }
            if let (Some(Op::ParaTesta(s, d)), Some(l), Some(v)) =
                (c.get(i), local(i + 1), guarda(i + 2))
            {
                if l == *s {
                    return Ins::ParaTestaCopia(*s, *d, v);
                }
            }
            if let (Some(l), Some((k1, s1)), Some((k2, s2))) =
                (local(i), obtem(i + 1), obtem(i + 2))
            {
                if let (Some(k1), Some(s1), Some(k2), Some(s2)) =
                    (curto(k1), curto(s1), curto(k2), curto(s2))
                {
                    return Ins::ObtemLCC(l, k1, s1, k2, s2);
                }
            }
            if let (Some(b), Some(o), Some(d)) = (local(i), cmp(i + 1), salto(i + 2)) {
                return Ins::CmpLSalto(o, b, d);
            }
            if let (Some(k), Some(o), Some(d)) = (inteiro(i), cmp(i + 1), salto(i + 2)) {
                return Ins::CmpKSalto(o, k, d);
            }
            // duas instruções
            if let (Some(o), Some(d)) = (cmp(i), salto(i + 1)) {
                return Ins::CmpSalto(o, d);
            }
            if let (Some(k), Some(o)) = (inteiro(i), bin(i + 1)) {
                return Ins::BinK(o, k);
            }
            if let (Some(o), Some(d)) = (bin(i), guarda(i + 1)) {
                return Ins::BinG(o, d);
            }
            if let (Some(o), Some(Op::GuardaGlobal(g))) = (bin(i), c.get(i + 1)) {
                return Ins::BinGG(o, *g);
            }
            if let (Some(Op::ParaIncr(s)), Some(Op::Pulo(d))) = (c.get(i), c.get(i + 1)) {
                return Ins::ParaIncrPula(*s, *d);
            }
            if let (Some(l), Some((k, s))) = (local(i), obtem(i + 1)) {
                return Ins::ObtemLC(l, k, s);
            }
            // caches inline
            match (c[i], caches[i]) {
                (Op::ObtemNome(k), Some(s)) => Ins::ObtemCache(k, s),
                (Op::GuardaNome(k), Some(s)) => Ins::GuardaCache(k, s),
                (Op::ChamaMetodoNome(k, a), Some(s)) if a & crate::ESPALHADA == 0 => {
                    Ins::ChamaCache(k, a, s)
                }
                (op, _) => Ins::Op(op),
            }
        })();
        ins.push(r);
    }
    let (blocos, variaveis) = crate::registros::traduzir_blocos(p, &mut ins);
    let maior_local_blocos = blocos.iter().map(|b| b.maior_local).max().unwrap_or(0);
    Rapido {
        ins: ins.into_boxed_slice(),
        blocos: blocos.into_boxed_slice(),
        maior_local_blocos,
        variaveis: variaveis.into_boxed_slice(),
        caches: (0..ncaches).map(|_| CacheMembro::default()).collect(),
        chamadas: Cell::new(0),
        voltas: (0..p.codigo.len()).map(|_| Cell::new(0)).collect(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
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
    fn mesmo_tamanho_e_primeira_instrucao_preservada() {
        let p = proto(
            &[
                Op::CarregaLocal(0),
                Op::Const(0),
                Op::Soma,
                Op::GuardaLocal(0),
                Op::Pulo(0),
            ],
            &[Constante::Inteiro(1)],
        );
        let r = traduzir(&p);
        assert_eq!(r.ins.len(), p.codigo.len());
        // o trecho inteiro (com o salto) virou um bloco de registradores, que
        // guarda a superinstrução da posição para quando não faz o caso simples
        assert_eq!(r.ins[0], Ins::Bloco(0));
        let antes = r.blocos[0].antes;
        assert_eq!(antes, Ins::BinLKG(Bin::Soma, 0, 0, 0));
        assert_eq!(antes.tamanho(), 4);
        // as posições seguintes continuam executáveis por conta própria
        assert_eq!(r.ins[1], Ins::BinK(Bin::Soma, 0));
        assert_eq!(r.ins[2], Ins::BinG(Bin::Soma, 0));
        assert_eq!(r.ins[3], Ins::Op(Op::GuardaLocal(0)));
        assert_eq!(r.ins[4], Ins::Op(Op::Pulo(0)));
    }

    #[test]
    fn constante_que_nao_e_inteira_nao_entra() {
        let p = proto(
            &[Op::CarregaLocal(0), Op::Const(0), Op::Soma],
            &[Constante::Real(1.5)],
        );
        let r = traduzir(&p);
        // nem superinstrução nem bloco de registradores (que são de inteiros)
        assert_eq!(r.ins[0], Ins::Op(Op::CarregaLocal(0)));
        assert!(r.blocos.is_empty());
    }

    #[test]
    fn comparacao_e_salto() {
        let p = proto(
            &[
                Op::CarregaLocal(1),
                Op::CarregaLocal(0),
                Op::Menor,
                Op::PuloSeFalso(9),
                Op::Igual,
                Op::PuloSeFalso(2),
            ],
            &[],
        );
        let r = traduzir(&p);
        assert_eq!(r.ins[0], Ins::CmpLLSalto(Cmp::Menor, 1, 0, 9));
        assert_eq!(r.ins[1], Ins::CmpLSalto(Cmp::Menor, 0, 9));
        assert_eq!(r.ins[4], Ins::CmpSalto(Cmp::Igual, 2));
    }

    #[test]
    fn laco_numerico() {
        let p = proto(
            &[
                Op::ParaTesta(0, 7),
                Op::CarregaLocal(0),
                Op::GuardaLocal(3),
                Op::ParaIncr(0),
                Op::Pulo(0),
                Op::ParaTesta(0, 7),
                Op::CarregaLocal(1),
                Op::GuardaLocal(3),
            ],
            &[],
        );
        let r = traduzir(&p);
        assert_eq!(r.ins[0], Ins::ParaTestaCopia(0, 7, 3));
        assert_eq!(r.ins[3], Ins::ParaIncrPula(0, 0));
        // a local copiada não é o contador: fica a instrução original
        assert_eq!(r.ins[5], Ins::Op(Op::ParaTesta(0, 7)));
    }

    #[test]
    fn caches_so_onde_nao_ha_conferencia_de_visibilidade() {
        let mut p = proto(
            &[
                Op::ObtemNome(0),
                Op::ObtemNome(0),
                Op::GuardaNome(0),
                Op::ChamaMetodoNome(0, 2),
            ],
            &[Constante::Texto("x".into())],
        );
        p.dinamicos = vec![1];
        let r = traduzir(&p);
        assert_eq!(r.ins[0], Ins::ObtemCache(0, 0));
        assert_eq!(r.ins[1], Ins::Op(Op::ObtemNome(0)));
        assert_eq!(r.ins[2], Ins::GuardaCache(0, 1));
        assert_eq!(r.ins[3], Ins::ChamaCache(0, 2, 2));
        assert_eq!(r.caches.len(), 3);
    }

    #[test]
    fn cache_com_duas_entradas_e_troca() {
        let c = CacheMembro::default();
        assert_eq!(c.buscar(7), None);
        c.guardar(7, 1);
        c.guardar(8, 2);
        assert_eq!(c.buscar(7), Some(1));
        assert_eq!(c.buscar(8), Some(2));
        c.guardar(9, 3);
        assert_eq!(c.buscar(9), Some(3));
        assert_eq!(
            [c.buscar(7), c.buscar(8)]
                .iter()
                .filter(|x| x.is_some())
                .count(),
            1
        );
    }

    #[test]
    fn leitura_de_campo_de_local_funde_e_divide_o_cache() {
        let p = proto(
            &[
                Op::CarregaLocal(0),
                Op::ObtemNome(0),
                Op::ObtemNome(1),
                Op::CarregaLocal(1),
                Op::ObtemNome(0),
            ],
            &[Constante::Texto("pos".into()), Constante::Texto("x".into())],
        );
        let r = traduzir(&p);
        // cada acesso tem um cache só, usado pela instrução fundida e pela
        // instrução sozinha (para onde um salto pode cair)
        assert_eq!(r.caches.len(), 3);
        assert_eq!(r.ins[0], Ins::ObtemLCC(0, 0, 0, 1, 1));
        assert_eq!(r.ins[1], Ins::ObtemCache(0, 0));
        assert_eq!(r.ins[2], Ins::ObtemCache(1, 1));
        assert_eq!(r.ins[3], Ins::ObtemLC(1, 0, 2));
        assert_eq!(r.ins[4], Ins::ObtemCache(0, 2));
    }

    #[test]
    fn instrucao_rapida_cabe_em_dezesseis_bytes() {
        assert!(
            std::mem::size_of::<Ins>() <= 16,
            "{}",
            std::mem::size_of::<Ins>()
        );
    }
}
