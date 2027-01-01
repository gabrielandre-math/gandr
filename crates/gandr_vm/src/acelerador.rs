//! Ganchos para um acelerador: quem compila para código de máquina as
//! funções e os laços que o interpretador executa muitas vezes.
//!
//! A máquina não sabe compilar nada. Ela só conta, em cada função, quantas
//! vezes o interpretador a chamou e, em cada começo de laço, quantas vezes um
//! salto para trás voltou a ele. Passado o limiar
//! ([`Vm::limiar_acelerador`]), ela pergunta ao acelerador instalado em
//! [`Vm::acelerador`] se ele executa aquela chamada ou aquele laço. O
//! acelerador do `gandr` fica na crate `gandr_nativo` (Cranelift).
//!
//! O contrato que mantém o comportamento igual:
//!
//! - O acelerador só é consultado sem observador (rastreio, depurador,
//!   cobertura, linha do tempo), sem limite de passos, sem limite de tempo e
//!   fora do modo de referência.
//! - Quando responde [`Resposta::Feito`], a pilha, as variáveis locais, as
//!   globais e os contadores ([`crate::observar::Contadores`]) estão
//!   exatamente como estariam se o interpretador tivesse executado a mesma
//!   coisa.
//! - Quando não executa, não muda nada: a máquina segue como se não tivesse
//!   perguntado. Um erro no meio (estouro, divisão por zero, chamadas demais,
//!   pedido de parada) é "não executei": o interpretador refaz o trecho do
//!   começo e dá o erro com a mesma mensagem, o mesmo trecho e a mesma pilha
//!   de chamadas.
//! - A exceção é o laço que grava em vetor, que não pode ser refeito porque
//!   o vetor já mudou: nele, um erro vira [`Resposta::Feito`] na instrução
//!   que falhou, com tudo como estaria logo antes dela, e o interpretador
//!   executa essa instrução e dá o erro.

use crate::valor::{Closure, Valor};
use crate::{memoria, Resultado, Vm};
use gandr_bytecode::Op;
use std::rc::Rc;

/// Limiar padrão de chamadas e de voltas antes de consultar o acelerador.
pub const LIMIAR_PADRAO: u32 = 64;

/// Resposta do acelerador a uma consulta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resposta<T> {
    /// Executou; o interpretador continua dali.
    Feito(T),
    /// Não executou desta vez; pode perguntar de novo depois.
    Depois,
    /// Não executou e não vai executar: não pergunte mais por esta função
    /// ou por este laço.
    Nunca,
}

/// Quem dá os argumentos e recebe os resultados de chamadas seguidas da
/// mesma função ([`Vm::chamar_seguidas`], usado por `mapear`, `filtrar` e
/// `reduzir`).
pub trait Seguidas {
    /// Põe em `args` (vazio) os argumentos da próxima chamada; `false`
    /// quando não há mais chamadas.
    fn proximos(&mut self, args: &mut Vec<Valor>) -> bool;
    /// Recebe o resultado da chamada feita com os últimos argumentos.
    fn receber(&mut self, v: Valor) -> Resultado<()>;
    /// Para quem percorre um vetor: os itens e o estado, para quem chama
    /// fazer o laço sem passar por `proximos` e `receber` a cada item.
    fn lote(&mut self) -> Option<Lote<'_>> {
        None
    }
    /// Quem percorre segura numa [`crate::monte::Segura`] tudo o que guarda
    /// fora da máquina: o monte pode coletar durante as chamadas.
    fn livre(&self) -> bool {
        false
    }
}

/// O que fazer com o resultado de cada chamada num [`Lote`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ModoLote {
    /// Guarda o resultado.
    Mapear,
    /// Guarda o item quando o resultado é verdadeiro.
    Filtrar,
    /// O resultado vira o acumulador, primeiro argumento da próxima chamada.
    Reduzir,
}

/// Estado de um percurso: chamar com `itens[*i]` (depois de `acc` no modo
/// reduzir) e avançar `i`.
pub struct Lote<'a> {
    pub itens: &'a [Valor],
    pub i: &'a mut usize,
    pub modo: ModoLote,
    pub r: &'a mut Vec<Valor>,
    pub acc: &'a mut Option<Valor>,
}

/// Quem executa em código de máquina as partes quentes do programa.
pub trait Acelerador {
    /// O interpretador vai chamar `funcao` com os `nargs` argumentos que estão
    /// no topo da pilha (a função está logo abaixo deles). Com `Feito`, a
    /// função e os argumentos já saíram da pilha e o resultado entrou no
    /// lugar.
    fn chamada(&mut self, vm: &mut Vm, funcao: &Rc<Closure>, nargs: usize) -> Resposta<()>;

    /// Como [`Acelerador::chamada`], para uma função da biblioteca (como
    /// `mapear`) que chama `funcao` com `args` fora da pilha. Com
    /// `Feito(v)`, `v` é o resultado e a pilha não mudou.
    fn chamada_direta(
        &mut self,
        vm: &mut Vm,
        funcao: &Rc<Closure>,
        args: &[Valor],
    ) -> Resposta<Valor> {
        let _ = (vm, funcao, args);
        Resposta::Nunca
    }

    /// Chamadas seguidas de `funcao`: `args` tem os argumentos da primeira.
    /// Executa uma depois da outra, como [`Acelerador::chamada_direta`],
    /// pedindo os próximos argumentos a `s` e entregando os resultados a
    /// ele. Com `Feito`, `s` não tem mais chamadas; com `Depois` ou `Nunca`,
    /// `args` tem os argumentos de uma chamada que não foi feita. Os
    /// contadores das chamadas feitas já estão somados na máquina.
    fn seguidas(
        &mut self,
        vm: &mut Vm,
        funcao: &Rc<Closure>,
        s: &mut dyn Seguidas,
        args: &mut Vec<Valor>,
    ) -> Resultado<Resposta<()>> {
        let _ = (vm, funcao, s, args);
        Ok(Resposta::Nunca)
    }

    /// Uma chamada de método `alvo.m(args)` que o interpretador resolveu
    /// para `funcao` (uma função Gandr da classe do objeto): o receptor e os
    /// `nargs` argumentos estão no topo da pilha, sem a função. Com `Feito`,
    /// o receptor e os argumentos já saíram da pilha (soltos como o retorno
    /// do quadro os soltaria) e o resultado entrou no lugar.
    fn chamada_metodo(&mut self, vm: &mut Vm, funcao: &Rc<Closure>, nargs: usize) -> Resposta<()> {
        let _ = (vm, funcao, nargs);
        Resposta::Nunca
    }

    /// Um salto para trás vai voltar à posição `alvo` de `funcao`, cujo quadro
    /// começa em `base` na pilha. Com `Feito(ip)`, o interpretador continua
    /// na posição `ip` da mesma função.
    fn laco(
        &mut self,
        vm: &mut Vm,
        funcao: &Rc<Closure>,
        base: usize,
        alvo: usize,
    ) -> Resposta<usize>;
}

impl Vm {
    /// Chama `f` uma vez para cada grupo de argumentos que `s` der, como
    /// [`Vm::chamar`] faria uma chamada por vez, mas sem passar pela
    /// consulta ao acelerador a cada chamada quando a função já roda em
    /// código nativo.
    pub fn chamar_seguidas(&mut self, f: &Valor, s: &mut dyn Seguidas) -> Resultado<()> {
        let mut args = Vec::new();
        if !s.proximos(&mut args) {
            return Ok(());
        }
        loop {
            if let Valor::Funcao(c) = f {
                if self.acelerador.is_some()
                    && self.pode_acelerar()
                    && !matches!(c.proto.codigo.first(), Some(Op::Gerador))
                {
                    let r = c.proto.rapido();
                    let k = r.chamadas.get();
                    let _marca = memoria::MarcaPilha::nova();
                    if k >= self.limiar_acelerador
                        && k != u32::MAX
                        && memoria::pilha_usada() <= self.limite_pilha_rust
                    {
                        let mut a = self.acelerador.take().expect("acelerador");
                        // os resultados do lote nativo não passam pela guarda
                        self.aninhamento += 1;
                        let resposta = a.seguidas(self, c, s, &mut args);
                        self.aninhamento -= 1;
                        self.acelerador = Some(a);
                        self.invalidar_eventos();
                        match resposta? {
                            Resposta::Feito(()) => return Ok(()),
                            Resposta::Depois => {}
                            Resposta::Nunca => r.chamadas.set(u32::MAX),
                        }
                    }
                }
            }
            let v = if s.livre() {
                self.chamar_livre(f, &args)?
            } else {
                self.chamar(f, &args)?
            };
            s.receber(v)?;
            args.clear();
            if !s.proximos(&mut args) {
                return Ok(());
            }
        }
    }

    /// O acelerador pode ser consultado agora?
    #[inline]
    fn pode_acelerar(&self) -> bool {
        self.observador.is_none()
            && self.limite_passos.is_none()
            && self.limite_tempo.is_none()
            && !self.modo_referencia
    }

    /// Conta a chamada e, passado o limiar, pergunta ao acelerador se ele a
    /// executa. Só chamar com um acelerador instalado. A contagem fica no
    /// laço do interpretador; só a consulta sai dele.
    #[inline(always)]
    pub(crate) fn acelerar_chamada(&mut self, funcao: &Rc<Closure>, nargs: usize) -> bool {
        if matches!(funcao.proto.codigo.first(), Some(Op::Gerador)) {
            return false;
        }
        let r = funcao.proto.rapido();
        let k = r.chamadas.get();
        if k < self.limiar_acelerador {
            r.chamadas.set(k + 1);
            return false;
        }
        k != u32::MAX && self.consultar_chamada(funcao, nargs, false)
    }

    /// Como [`Vm::acelerar_chamada`], para uma chamada de método já resolvida
    /// pelo cache inline: o receptor e os `nargs` argumentos no topo da
    /// pilha, sem a função. Só chamar com um acelerador instalado.
    #[inline(always)]
    pub(crate) fn acelerar_metodo(&mut self, funcao: &Rc<Closure>, nargs: usize) -> bool {
        let r = funcao.proto.rapido();
        let k = r.chamadas.get();
        if k < self.limiar_acelerador {
            r.chamadas.set(k + 1);
            return false;
        }
        k != u32::MAX && self.consultar_chamada(funcao, nargs, true)
    }

    #[cold]
    #[inline(never)]
    fn consultar_chamada(&mut self, funcao: &Rc<Closure>, nargs: usize, metodo: bool) -> bool {
        if !self.pode_acelerar() {
            return false;
        }
        let Some(mut a) = self.acelerador.take() else {
            return false;
        };
        self.reais_na_entrada(&funcao.proto, nargs + metodo as usize);
        let resposta = if metodo {
            a.chamada_metodo(self, funcao, nargs)
        } else {
            a.chamada(self, funcao, nargs)
        };
        self.acelerador = Some(a);
        match resposta {
            Resposta::Feito(()) => {
                self.invalidar_eventos();
                true
            }
            Resposta::Depois => false,
            Resposta::Nunca => {
                funcao.proto.rapido().chamadas.set(u32::MAX);
                false
            }
        }
    }

    /// Como [`Vm::acelerar_chamada`], para [`Vm::chamar`]: a mesma contagem
    /// e a mesma consulta, com os argumentos fora da pilha. Devolve o
    /// resultado quando o acelerador executou a chamada.
    #[inline(always)]
    pub(crate) fn acelerar_chamada_direta(
        &mut self,
        funcao: &Rc<Closure>,
        args: &[Valor],
    ) -> Option<Valor> {
        if matches!(funcao.proto.codigo.first(), Some(Op::Gerador)) {
            return None;
        }
        let r = funcao.proto.rapido();
        let k = r.chamadas.get();
        if k < self.limiar_acelerador {
            r.chamadas.set(k + 1);
            return None;
        }
        if k == u32::MAX || !self.pode_acelerar() {
            return None;
        }
        let mut a = self.acelerador.take()?;
        let mut convertidos = Vec::new();
        let args = if funcao.proto.reais == 0 {
            args
        } else {
            convertidos.extend_from_slice(args);
            crate::poo::reais_na_entrada(funcao.proto.reais, usize::MAX, &mut convertidos);
            &convertidos[..]
        };
        let resposta = a.chamada_direta(self, funcao, args);
        self.acelerador = Some(a);
        match resposta {
            Resposta::Feito(v) => {
                self.invalidar_eventos();
                Some(v)
            }
            Resposta::Depois => None,
            Resposta::Nunca => {
                funcao.proto.rapido().chamadas.set(u32::MAX);
                None
            }
        }
    }

    /// Conta a volta ao começo do laço e, passado o limiar, pergunta ao
    /// acelerador se ele executa o laço. Devolve onde o interpretador
    /// continua. Só chamar com um acelerador instalado.
    #[inline(always)]
    pub(crate) fn acelerar_laco(
        &mut self,
        funcao: &Rc<Closure>,
        base: usize,
        alvo: usize,
    ) -> Option<usize> {
        let contador = funcao.proto.rapido().voltas.get(alvo)?;
        let k = contador.get();
        if k < self.limiar_acelerador {
            contador.set(k + 1);
            return None;
        }
        if k == u32::MAX {
            return None;
        }
        self.consultar_laco(funcao, base, alvo)
    }

    #[cold]
    #[inline(never)]
    fn consultar_laco(&mut self, funcao: &Rc<Closure>, base: usize, alvo: usize) -> Option<usize> {
        if !self.pode_acelerar() {
            return None;
        }
        let mut a = self.acelerador.take()?;
        let resposta = a.laco(self, funcao, base, alvo);
        self.acelerador = Some(a);
        match resposta {
            Resposta::Feito(ip) => {
                self.invalidar_eventos();
                Some(ip)
            }
            Resposta::Depois => None,
            Resposta::Nunca => {
                if let Some(c) = funcao.proto.rapido().voltas.get(alvo) {
                    c.set(u32::MAX);
                }
                None
            }
        }
    }
}
