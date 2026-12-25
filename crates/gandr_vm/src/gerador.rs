//! Geradores: funções com `produzir`.
//!
//! Chamar um gerador não roda o corpo: cria um objeto da classe `Gerador`
//! que guarda os argumentos. Cada pedido do próximo item põe o quadro da
//! função de volta na pilha e roda até o próximo `produzir`, que tira o
//! quadro de novo (com a parte da pilha e os `tente` abertos dele) e entrega
//! o valor. Quando o corpo chega ao fim ou a um `retorna;`, o gerador acaba.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

use gandr_diagnosticos::{sem_acentos, CLASSES_ERRO};

use crate::nativo::ValorNativo;
use crate::valor::{Closure, Objeto};
use crate::{ErroExec, Quadro, Resultado, Tratador, Txt, Valor, Vm};

/// Onde um gerador parou: o `ip` logo depois do `produzir`, as posições
/// locais e os `tente` abertos (o `ip` do `pegue` e a altura relativa).
pub(crate) struct Pausa {
    pub closure: Rc<Closure>,
    pub ip: usize,
    pub pilha: Vec<Valor>,
    pub tratadores: Vec<(usize, usize)>,
}

enum Fase {
    Pausado(Pausa),
    Rodando,
    Fim,
}

pub(crate) struct EstadoGerador {
    fase: RefCell<Fase>,
    /// Item já calculado por `temPróximo()` e ainda não entregue.
    espiado: RefCell<Option<Valor>>,
}

impl std::fmt::Debug for EstadoGerador {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Gerador")
    }
}

impl ValorNativo for EstadoGerador {
    fn receptor(&self) -> u8 {
        255
    }
    fn valores(&self) -> Vec<Valor> {
        let mut r = Vec::new();
        if let Ok(f) = self.fase.try_borrow() {
            if let Fase::Pausado(p) = &*f {
                r.push(Valor::Funcao(p.closure.clone()));
                r.extend(p.pilha.iter().cloned());
            }
        }
        if let Ok(e) = self.espiado.try_borrow() {
            r.extend(e.iter().cloned());
        }
        r
    }
    fn nome_tipo(&self) -> &'static str {
        "Gerador"
    }
    fn exibir(&self) -> String {
        "<gerador>".into()
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

impl Vm {
    /// A função de um gerador parado e o que ela guarda até continuar.
    pub(crate) fn guarda_do_gerador(&self, o: &Objeto) -> Option<(Txt, Vec<(Txt, Valor)>)> {
        let n = self.gerador_de(o)?;
        let fase = estado(&n).fase.try_borrow().ok()?;
        let Fase::Pausado(p) = &*fase else {
            return None;
        };
        let proto = &p.closure.proto;
        let vive = |slot: usize| {
            let (ini, fim) = proto.vida.get(slot).copied().unwrap_or((u32::MAX, 0));
            // antes de começar, ela só tem o que recebeu
            slot < proto.aridade as usize || (ini <= p.ip as u32 && (p.ip as u32) < fim)
        };
        let nomes = proto.nomes_locais.iter().enumerate();
        let campos = nomes
            .filter(|(s, n)| !n.is_empty() && !n.starts_with('(') && vive(*s))
            .filter_map(|(s, n)| Some((n.clone(), p.pilha.get(s)?.clone())))
            .collect();
        Some((proto.nome.clone(), campos))
    }

    fn classe_gerador(&mut self) -> Rc<crate::valor::ClasseRt> {
        if let Some(c) = &self.classe_gerador {
            return c.clone();
        }
        // passa por `Iterador<T>` e `Iterável<T>` em `é`
        let iterador = CLASSES_ERRO.len() as u32 + 1;
        let c = Rc::new(crate::poo::classe_vazia(
            "Gerador",
            iterador,
            0,
            None,
            vec![iterador, iterador + 1],
            vec!["estado".into()],
            false,
        ));
        self.classe_gerador = Some(c.clone());
        c
    }

    /// Cria o gerador de uma chamada; `pilha` tem os argumentos e as
    /// posições locais já preparadas.
    pub(crate) fn novo_gerador(&mut self, closure: Rc<Closure>, pilha: Vec<Valor>) -> Valor {
        let estado = EstadoGerador {
            fase: RefCell::new(Fase::Pausado(Pausa {
                closure,
                ip: 0,
                pilha,
                tratadores: Vec::new(),
            })),
            espiado: RefCell::new(None),
        };
        let classe = self.classe_gerador();
        let n: Rc<Box<dyn ValorNativo>> = Rc::new(Box::new(estado));
        self.novo_objeto(&classe, None, vec![Valor::Nativo(n)])
    }

    /// O estado, se o objeto é um gerador.
    pub(crate) fn gerador_de(&self, o: &Objeto) -> Option<Rc<Box<dyn ValorNativo>>> {
        if !self
            .classe_gerador
            .as_ref()
            .is_some_and(|c| Rc::ptr_eq(c, &o.classe))
        {
            return None;
        }
        match o.campos.borrow().first() {
            Some(Valor::Nativo(n)) => Some(n.clone()),
            _ => None,
        }
    }

    pub(crate) fn gerador_proximo(
        &mut self,
        n: &Rc<Box<dyn ValorNativo>>,
    ) -> Resultado<Option<Valor>> {
        let est = estado(n);
        if let Some(v) = est.espiado.borrow_mut().take() {
            return Ok(Some(v));
        }
        self.retomar(est)
    }

    pub(crate) fn gerador_tem(&mut self, n: &Rc<Box<dyn ValorNativo>>) -> Resultado<bool> {
        let est = estado(n);
        if est.espiado.borrow().is_some() {
            return Ok(true);
        }
        let v = self.retomar(est)?;
        let tem = v.is_some();
        *est.espiado.borrow_mut() = v;
        Ok(tem)
    }

    /// Métodos de um objeto gerador.
    pub(crate) fn metodo_gerador(
        &mut self,
        obj: &crate::monte::Gc,
        n: &Rc<Box<dyn ValorNativo>>,
        nome: &str,
    ) -> Option<Resultado<Valor>> {
        Some(match sem_acentos(nome).to_lowercase().as_str() {
            "temproximo" => self.gerador_tem(n).map(Valor::Logico),
            "proximo" => match self.gerador_proximo(n) {
                Ok(Some(v)) => Ok(v),
                Ok(None) => Err(ErroExec::novo("E3091", "o gerador já entregou todos os itens")
                    .sugerindo("confira com `temProximo()` antes de pedir `proximo()`, ou percorra com `para cada`")),
                Err(e) => Err(e),
            },
            "iterador" => Ok(Valor::Objeto(obj.clone())),
            _ => return None,
        })
    }

    fn retomar(&mut self, est: &EstadoGerador) -> Resultado<Option<Valor>> {
        let fase = std::mem::replace(&mut *est.fase.borrow_mut(), Fase::Rodando);
        let p = match fase {
            Fase::Pausado(p) => p,
            Fase::Fim => {
                *est.fase.borrow_mut() = Fase::Fim;
                return Ok(None);
            }
            Fase::Rodando => {
                return Err(ErroExec::novo(
                    "E3091",
                    "o gerador pediu o próprio próximo item enquanto rodava",
                )
                .explicando("um gerador fica parado num `produzir` até alguém pedir o item seguinte; de dentro dele mesmo não há item pronto para pedir"));
            }
        };
        let _marca = crate::memoria::MarcaPilha::nova();
        if crate::memoria::pilha_usada() > self.limite_pilha_rust {
            *est.fase.borrow_mut() = Fase::Fim;
            return Err(self.erro_pilha_rust());
        }
        let profundidade = self.quadros.len();
        self.pilha.push(Valor::Funcao(p.closure.clone()));
        let base = self.pilha.len();
        self.pilha.extend(p.pilha);
        for (ip, altura) in p.tratadores {
            self.tratadores.push(Tratador {
                quadro: profundidade,
                pilha: base + altura,
                ip,
            });
        }
        self.quadros.push(Quadro {
            closure: p.closure,
            ip: p.ip,
            base,
            construcao: None,
        });
        self.aninhamento += 1;
        let r = self.laco(profundidade);
        self.aninhamento -= 1;
        let pausa = self.pausa.take();
        match r {
            Ok(()) => {
                let v = self.pilha.pop().unwrap_or(Valor::Nulo);
                match pausa {
                    Some(p) => {
                        *est.fase.borrow_mut() = Fase::Pausado(p);
                        Ok(Some(v))
                    }
                    None => {
                        *est.fase.borrow_mut() = Fase::Fim;
                        Ok(None)
                    }
                }
            }
            Err(e) => {
                *est.fase.borrow_mut() = Fase::Fim;
                Err(e)
            }
        }
    }

    /// `produzir`: tira o quadro do gerador (que está no topo) e guarda
    /// onde ele parou; o valor fica no topo da pilha.
    pub(crate) fn pausar_gerador(&mut self, ip: usize, v: Valor) {
        let q = self.quadros.pop().unwrap();
        let idx = self.quadros.len();
        let mut tratadores = Vec::new();
        while self.tratadores.last().is_some_and(|t| t.quadro >= idx) {
            let t = self.tratadores.pop().unwrap();
            tratadores.push((t.ip, t.pilha - q.base));
        }
        tratadores.reverse();
        let pilha = self.pilha.split_off(q.base);
        self.pilha.pop();
        self.pausa = Some(Pausa {
            closure: q.closure,
            ip,
            pilha,
            tratadores,
        });
        self.pilha.push(v);
    }
}

fn estado(n: &Rc<Box<dyn ValorNativo>>) -> &EstadoGerador {
    n.como_any()
        .downcast_ref::<EstadoGerador>()
        .expect("estado de gerador")
}
