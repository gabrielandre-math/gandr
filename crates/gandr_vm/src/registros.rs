//! Execução dos blocos de registradores (a tradução está em
//! [`gandr_bytecode::registros`]).
//!
//! A máquina calcula cada bloco em registradores de números, sem mudar nada;
//! se tudo for o caso simples e nenhuma conferência cair no meio, ela grava
//! as variáveis, ajusta a pilha e conta o que as instruções originais
//! contariam. Senão devolve a tradução de sempre da posição, que segue
//! instrução por instrução.
//!
//! Quando o bloco termina num outro bloco, a máquina segue direto para ele,
//! sem voltar ao laço principal, e as variáveis de registrador ficam nos
//! registradores ([`Cache`]) até a saída: um laço de contas roda inteiro
//! aqui. Antes de sair (ou de um bloco que mexe na pilha), as variáveis
//! voltam para os seus lugares e os contadores recebem o que acumularam,
//! então quem olha de fora vê o mesmo que veria instrução por instrução.

use crate::rapido;
use crate::valor::Valor;
use crate::Vm;
use gandr_bytecode::rapido::{Bin, Ins};
use gandr_bytecode::registros::{
    contagens, Bloco, Destino, Fim, Fonte, Micro, Opnd, DESISTE, FUNDO, REGISTRADORES, SEM_BLOCO,
    VARIAVEIS,
};
use gandr_bytecode::Proto;

/// A mesma conta de [`rapido::conta_bin`] entre dois inteiros.
#[inline(always)]
fn conta(o: Bin, x: i64, y: i64) -> Option<i64> {
    match o {
        Bin::Soma => x.checked_add(y),
        Bin::Sub => x.checked_sub(y),
        Bin::Mul => x.checked_mul(y),
        Bin::Resto if y != 0 => Some(x.checked_rem(y).unwrap_or(0)),
        Bin::Div | Bin::DivInt if y != 0 => x.checked_div(y),
        Bin::BitE => Some(x & y),
        Bin::BitOu => Some(x | y),
        Bin::BitXou => Some(x ^ y),
        _ => None,
    }
}

/// As variáveis de registrador enquanto a máquina segue de bloco em bloco.
/// O tipo de cada uma (número ou lógico) vem da tradução.
pub(crate) struct Cache {
    /// Valor de cada variável lida ou escrita (um lógico é 0 ou 1).
    val: [i64; VARIAVEIS],
    /// Variáveis com valor em `val`.
    tem: u32,
    /// Escritas que ainda não voltaram para o lugar.
    sujo: u32,
    regs: [i64; REGISTRADORES],
}

impl Vm {
    /// Executa o bloco `b` da função `proto` (a posição dele já foi contada)
    /// e os blocos que vêm em seguida, enquanto a próxima posição for outro
    /// bloco. `Ok`: a próxima posição (num salto para trás até antes de `ip`,
    /// o laço principal passa pelo acelerador, como em qualquer salto);
    /// `Err`: a tradução de sempre da posição, que a máquina executa no lugar
    /// do bloco.
    // a chamada é fria para o compilador, para o laço principal ficar
    // compilado como antes para as outras instruções; o bloco em si não
    #[cold]
    #[inline(never)]
    pub(crate) fn bloco(
        &mut self,
        b: u32,
        proto: &Proto,
        base: usize,
        ip: usize,
    ) -> Result<usize, Ins> {
        self.blocos_em_seguida(b, proto, base, ip)
    }

    #[inline(never)]
    fn blocos_em_seguida(
        &mut self,
        b: u32,
        proto: &Proto,
        base: usize,
        ip: usize,
    ) -> Result<usize, Ins> {
        let rapido = proto.rapido();
        let blocos = &rapido.blocos[..];
        let mut bl = &blocos[b as usize];
        // passos que ainda cabem antes da próxima conferência (coletor,
        // limite): no máximo 1024, então os contadores somados no pacote não
        // transbordam
        let limite = self.proximo_evento.saturating_sub(self.contadores.passos);
        if bl.falhas.get() >= DESISTE || bl.tamanho as u64 > limite {
            return Err(bl.antes);
        }
        let vars = &rapido.variaveis[..];
        let maior = rapido.maior_local_blocos as usize;
        let mut c = match self.registradores.take() {
            Some(c) => c,
            None => Box::new(Cache {
                val: [0; VARIAVEIS],
                tem: 0,
                sujo: 0,
                regs: [0; REGISTRADORES],
            }),
        };
        let mut pilha_ok = base + maior < self.pilha.len();
        let Some((mut destino, mut seguinte)) =
            self.executar_bloco(bl, base, ip, vars, &mut c, pilha_ok)
        else {
            bl.falhas.set(bl.falhas.get() + 1);
            c.tem = 0;
            self.registradores = Some(c);
            return Err(bl.antes);
        };
        let mut passos = bl.tamanho as u64 - 1;
        let mut pacote = bl.pacote;
        if !bl.simples {
            pilha_ok = base + maior < self.pilha.len();
        }
        let mut atual = ip;
        // a volta de um laço passa pelo acelerador, que pode executá-lo
        let acelerar = self.acelerador.is_some();
        while seguinte != SEM_BLOCO && !(acelerar && destino < atual) {
            bl = &blocos[seguinte as usize];
            // o bloco seguinte conta também a instrução que o laço principal
            // contaria ao chegar nele
            let t = bl.tamanho as u64;
            if bl.falhas.get() >= DESISTE || passos + t >= limite {
                break;
            }
            match self.executar_bloco(bl, base, destino + 1, vars, &mut c, pilha_ok) {
                Some((d, s)) => {
                    passos += t;
                    pacote += bl.pacote;
                    atual = destino + 1;
                    destino = d;
                    seguinte = s;
                    if !bl.simples {
                        pilha_ok = base + maior < self.pilha.len();
                    }
                }
                None => {
                    bl.falhas.set(bl.falhas.get() + 1);
                    break;
                }
            }
        }
        self.devolver(&mut c, base, vars);
        self.registradores = Some(c);
        self.contar_passos(passos);
        let (comparacoes, acessos, atribuicoes) = contagens(pacote);
        self.contadores.comparacoes += comparacoes;
        self.contadores.acessos += acessos;
        self.contadores.atribuicoes += atribuicoes;
        // salto para trás de um bloco do meio da sequência: o acelerador
        // pode executar o laço (um salto para antes de `ip` passa por ele no
        // laço principal)
        if acelerar && destino < atual && destino >= ip {
            if let Some(funcao) = self.quadros.last().map(|q| q.closure.clone()) {
                if let Some(novo) = self.acelerar_laco(&funcao, base, destino) {
                    return Ok(novo);
                }
            }
        }
        Ok(destino)
    }

    /// Devolve as variáveis de registrador para os seus lugares.
    fn devolver(&mut self, c: &mut Cache, base: usize, vars: &[(Destino, bool)]) {
        let mut sujo = c.sujo;
        while sujo != 0 {
            let i = sujo.trailing_zeros() as usize;
            sujo &= sujo - 1;
            let v = c.val[i];
            let (d, logico) = vars[i];
            let lugar = match d {
                Destino::Local(l) => &mut self.pilha[base + l as usize],
                Destino::Global(g) => {
                    let g = g as usize;
                    if g >= self.globais.len() {
                        self.globais.resize(g + 1, Valor::Nulo);
                    }
                    &mut self.globais[g]
                }
                Destino::V(_) => unreachable!("a tabela só tem locais e globais"),
            };
            *lugar = if logico {
                Valor::Logico(v != 0)
            } else {
                Valor::Inteiro(v)
            };
        }
        c.sujo = 0;
        c.tem = 0;
    }

    /// O lugar de uma variável de registrador.
    #[inline(always)]
    fn lugar_var(&self, d: Destino, base: usize) -> Option<&Valor> {
        match d {
            Destino::Local(l) => self.pilha.get(base + l as usize),
            Destino::Global(g) => self.globais.get(g as usize),
            Destino::V(_) => None,
        }
    }

    /// Executa um bloco. Devolve a próxima posição e o bloco que começa nela
    /// ([`SEM_BLOCO`] se nenhum); `None` se não for o caso simples (nada
    /// mudou). `pilha_ok`: a pilha cobre todas as locais dos blocos.
    #[inline(always)]
    fn executar_bloco(
        &mut self,
        bl: &Bloco,
        base: usize,
        ip: usize,
        vars: &[(Destino, bool)],
        c: &mut Cache,
        pilha_ok: bool,
    ) -> Option<(usize, u32)> {
        if !(bl.simples && bl.laco) && c.tem != 0 {
            // o bloco lê ou grava as variáveis nos lugares delas: elas voltam
            // para o lugar antes
            self.devolver(c, base, vars);
        }
        let consome = bl.consome as usize;
        // as variáveis ficam abaixo dos valores da pilha que o bloco consome
        if !(pilha_ok && consome == 0) {
            let n = self.pilha.len();
            if n < base + consome || base + bl.maior_local as usize >= n - consome {
                return None;
            }
        }
        // 1. as contas, sem mudar nada fora dos registradores
        // as variáveis que o bloco lê já estão nos registradores
        if c.tem & bl.le != bl.le {
            self.carregar(bl.le & !c.tem, base, vars, c)?;
        }
        macro_rules! var {
            ($v:expr) => {
                c.val[$v as usize % VARIAVEIS]
            };
        }
        macro_rules! int {
            ($o:expr) => {
                match $o {
                    Opnd::R(r) => c.regs[r as usize % REGISTRADORES],
                    Opnd::K(k) => k,
                    Opnd::V(v) => var!(v),
                    Opnd::L(l) => match self.pilha[base + l as usize] {
                        Valor::Inteiro(x) => x,
                        _ => return None,
                    },
                    Opnd::G(g) => match self.globais.get(g as usize)? {
                        Valor::Inteiro(x) => *x,
                        _ => return None,
                    },
                    Opnd::F(j) => match self.pilha[self.pilha.len() - 1 - j as usize] {
                        Valor::Inteiro(x) => x,
                        _ => return None,
                    },
                }
            };
        }
        macro_rules! logico {
            ($o:expr) => {
                match $o {
                    Opnd::R(r) => c.regs[r as usize % REGISTRADORES] != 0,
                    Opnd::K(k) => k != 0,
                    Opnd::V(v) => var!(v) != 0,
                    Opnd::L(l) => match self.pilha[base + l as usize] {
                        Valor::Logico(x) => x,
                        _ => return None,
                    },
                    Opnd::G(g) => match self.globais.get(g as usize)? {
                        Valor::Logico(x) => *x,
                        _ => return None,
                    },
                    Opnd::F(j) => match self.pilha[self.pilha.len() - 1 - j as usize] {
                        Valor::Logico(x) => x,
                        _ => return None,
                    },
                }
            };
        }
        for m in bl.micro.iter() {
            match *m {
                Micro::BinVK(o, v, k, d) => {
                    let x = var!(v);
                    c.regs[d as usize % REGISTRADORES] = conta(o, x, k)?;
                }
                Micro::BinRK(o, r, k, d) => {
                    c.regs[d as usize % REGISTRADORES] =
                        conta(o, c.regs[r as usize % REGISTRADORES], k)?;
                }
                Micro::CmpRK(o, r, k, d) => {
                    c.regs[d as usize % REGISTRADORES] =
                        o.inteiros(c.regs[r as usize % REGISTRADORES], k) as i64;
                }
                Micro::BinLK(o, l, k, d) => {
                    let Valor::Inteiro(x) = self.pilha[base + l as usize] else {
                        return None;
                    };
                    c.regs[d as usize % REGISTRADORES] = conta(o, x, k)?;
                }
                Micro::Bin(o, a, b, d) => {
                    let x = int!(a);
                    let y = int!(b);
                    c.regs[d as usize % REGISTRADORES] = conta(o, x, y)?;
                }
                Micro::Cmp(o, a, b, d) => {
                    let x = int!(a);
                    let y = int!(b);
                    c.regs[d as usize % REGISTRADORES] = o.inteiros(x, y) as i64;
                }
                Micro::Nao(a, d) => {
                    c.regs[d as usize % REGISTRADORES] = !logico!(a) as i64;
                }
                Micro::Neg(a, d) => {
                    c.regs[d as usize % REGISTRADORES] = int!(a).checked_neg()?;
                }
                Micro::Indice(v, i, d) => {
                    let i = usize::try_from(int!(i)).ok()?;
                    let Valor::Vetor(vet) = &self.pilha[base + v as usize] else {
                        return None;
                    };
                    let e = match vet.borrow().get(i) {
                        Some(Valor::Inteiro(e)) => *e,
                        _ => return None,
                    };
                    c.regs[d as usize % REGISTRADORES] = e;
                }
            }
        }
        let proxima = ip + bl.tamanho as usize - 1;
        let (destino, seguinte) = match bl.fim {
            Fim::Segue => (proxima, bl.seguinte),
            Fim::Pula(d) => (d as usize, bl.salto),
            Fim::SeFalso(o, d) => {
                if logico!(o) {
                    (proxima, bl.seguinte)
                } else {
                    (d as usize, bl.salto)
                }
            }
            Fim::SeVerdadeiro(o, d) => {
                if logico!(o) {
                    (d as usize, bl.salto)
                } else {
                    (proxima, bl.seguinte)
                }
            }
        };
        // 2. deu certo: grava
        if bl.simples {
            let novos = bl.escreve & !c.tem;
            if novos != 0 {
                self.preparar_vars(novos, base, vars);
            }
            c.tem |= bl.escreve;
            c.sujo |= bl.escreve;
            for &(d, f) in bl.guardas.iter() {
                let x = match f {
                    Fonte::RegI(r) | Fonte::RegB(r) => c.regs[r as usize % REGISTRADORES],
                    Fonte::Int(k) => k,
                    Fonte::Logico(b) => b as i64,
                    _ => unreachable!("o bloco simples só grava números e lógicos"),
                };
                match d {
                    Destino::V(v) => c.val[v as usize % VARIAVEIS] = x,
                    d => {
                        let v = match f {
                            Fonte::RegB(_) | Fonte::Logico(_) => Valor::Logico(x != 0),
                            _ => Valor::Inteiro(x),
                        };
                        self.gravar_direto(d, v, base);
                    }
                }
            }
        } else {
            let regs = c.regs;
            let n = self.pilha.len();
            self.gravar_tudo(bl, &regs, base, n, vars);
            // o que foi lido para os registradores pode ter mudado
            c.tem = 0;
        }
        Some((destino, seguinte))
    }

    /// Grava um número ou lógico direto no lugar da variável (como o
    /// `GUARDA` faria).
    #[inline(always)]
    fn gravar_direto(&mut self, d: Destino, v: Valor, base: usize) {
        let lugar = match d {
            Destino::Local(l) => &mut self.pilha[base + l as usize],
            Destino::Global(g) => {
                let g = g as usize;
                if g >= self.globais.len() {
                    self.globais.resize(g + 1, Valor::Nulo);
                }
                &mut self.globais[g]
            }
            Destino::V(_) => unreachable!("só blocos de laço usam registradores"),
        };
        rapido::largar(std::mem::replace(lugar, v));
    }

    /// Lê para os registradores as variáveis de `faltam`, conferindo o tipo.
    #[cold]
    #[inline(never)]
    fn carregar(
        &self,
        mut faltam: u32,
        base: usize,
        vars: &[(Destino, bool)],
        c: &mut Cache,
    ) -> Option<()> {
        while faltam != 0 {
            let i = faltam.trailing_zeros() as usize;
            faltam &= faltam - 1;
            let (d, logico) = vars[i];
            c.val[i] = match (self.lugar_var(d, base)?, logico) {
                (Valor::Inteiro(x), false) => *x,
                (Valor::Logico(x), true) => *x as i64,
                _ => return None,
            };
            c.tem |= 1 << i;
        }
        Some(())
    }

    /// [`Vm::preparar_var`] para cada variável de `novas`.
    #[cold]
    #[inline(never)]
    fn preparar_vars(&mut self, mut novas: u32, base: usize, vars: &[(Destino, bool)]) {
        while novas != 0 {
            let i = novas.trailing_zeros() as usize;
            novas &= novas - 1;
            self.preparar_var(vars[i].0, base);
        }
    }

    /// Antes de a variável ir para o registrador: o valor de agora sai do
    /// lugar já, se tiver o que liberar (como o `GUARDA` faria), para a
    /// memória mudar no mesmo momento.
    #[inline(always)]
    fn preparar_var(&mut self, d: Destino, base: usize) {
        let lugar = match d {
            Destino::Local(l) => &mut self.pilha[base + l as usize],
            Destino::Global(g) => {
                let g = g as usize;
                if g >= self.globais.len() {
                    return;
                }
                &mut self.globais[g]
            }
            Destino::V(_) => return,
        };
        if !rapido::simples(lugar) {
            rapido::largar(std::mem::replace(lugar, Valor::Nulo));
        }
    }

    /// Grava na variável `d` o resultado `f` do bloco (`tirados`: os
    /// valores de antes do bloco que ele tirou da pilha).
    fn gravar(
        &mut self,
        d: Destino,
        f: Fonte,
        regs: &[i64],
        base: usize,
        vars: &[(Destino, bool)],
        tirados: &mut [Valor],
    ) {
        let v = self.resultado(f, regs, base, tirados);
        let d = match d {
            Destino::V(i) => vars[i as usize].0,
            d => d,
        };
        let velho = match d {
            Destino::Local(l) => std::mem::replace(&mut self.pilha[base + l as usize], v),
            Destino::Global(g) => {
                let g = g as usize;
                if g >= self.globais.len() {
                    self.globais.resize(g + 1, Valor::Nulo);
                }
                std::mem::replace(&mut self.globais[g], v)
            }
            Destino::V(_) => unreachable!("a tabela só tem locais e globais"),
        };
        rapido::largar(velho);
    }

    fn resultado(&self, f: Fonte, regs: &[i64], base: usize, tirados: &mut [Valor]) -> Valor {
        match f {
            Fonte::RegI(r) => Valor::Inteiro(regs[r as usize]),
            Fonte::RegB(r) => Valor::Logico(regs[r as usize] != 0),
            Fonte::Local(l) => rapido::copia(&self.pilha[base + l as usize]),
            Fonte::Global(g) => rapido::copia(&self.globais[g as usize]),
            Fonte::Int(k) => Valor::Inteiro(k),
            Fonte::Logico(b) => Valor::Logico(b),
            Fonte::Fundo(j) => std::mem::replace(&mut tirados[j as usize], Valor::Nulo),
        }
    }

    /// Ajusta a pilha e grava as variáveis de um bloco que não é simples.
    #[cold]
    #[inline(never)]
    fn gravar_tudo(
        &mut self,
        bl: &Bloco,
        regs: &[i64],
        base: usize,
        n: usize,
        vars: &[(Destino, bool)],
    ) {
        let consome = bl.consome as usize;
        // os valores de antes do bloco que vão para uma variável saem da
        // pilha como estão (como o `GUARDA_LOCAL` faria); os outros eram
        // números, nada a liberar
        let mut tirados: [Valor; FUNDO] = [Valor::Nulo, Valor::Nulo, Valor::Nulo, Valor::Nulo];
        for (j, t) in tirados.iter_mut().enumerate().take(consome) {
            *t = std::mem::replace(&mut self.pilha[n - 1 - j], Valor::Nulo);
        }
        self.pilha.truncate(n - consome);
        for f in bl.saidas.iter() {
            let v = self.resultado(*f, regs, base, &mut tirados);
            self.pilha.push(v);
        }
        for &(d, f) in bl.guardas.iter() {
            self.gravar(d, f, regs, base, vars, &mut tirados);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn contas_iguais_as_do_caminho_rapido_de_sempre() {
        let casos = [
            (7, 2),
            (-7, 2),
            (i64::MAX, 1),
            (i64::MIN, -1),
            (5, 0),
            (0, 5),
            (-9, -4),
        ];
        let ops = [
            Bin::Soma,
            Bin::Sub,
            Bin::Mul,
            Bin::Div,
            Bin::Resto,
            Bin::DivInt,
            Bin::BitE,
            Bin::BitOu,
            Bin::BitXou,
        ];
        for (a, b) in casos {
            for o in ops {
                let esperado =
                    rapido::conta_bin(o, &Valor::Inteiro(a), &Valor::Inteiro(b)).map(|v| match v {
                        Valor::Inteiro(n) => n,
                        _ => panic!("não inteiro"),
                    });
                assert_eq!(conta(o, a, b), esperado, "{o:?} {a} {b}");
            }
        }
    }
}
