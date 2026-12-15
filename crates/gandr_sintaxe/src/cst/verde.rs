//! Árvore verde: imutável, sem posições absolutas e sem ponteiro para o pai.
//! Cada nó guarda só o tipo, a largura em bytes e os filhos; por isso pedaços
//! iguais podem ser compartilhados (tokens repetidos, como `(` ou `var`, são
//! uma única alocação). As posições e os pais ficam na árvore vermelha.

use super::tipo::TipoSintaxe;
use std::collections::HashMap;
use std::rc::Rc;

/// Um token: tipo e texto exato do arquivo.
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct TokenVerde {
    tipo: TipoSintaxe,
    texto: Box<str>,
}

impl TokenVerde {
    pub fn tipo(&self) -> TipoSintaxe {
        self.tipo
    }

    pub fn texto(&self) -> &str {
        &self.texto
    }

    pub fn largura(&self) -> u32 {
        self.texto.len() as u32
    }
}

/// Um nó: tipo, largura (soma das larguras dos filhos) e filhos em ordem.
#[derive(Debug, PartialEq, Eq)]
pub struct NoVerde {
    tipo: TipoSintaxe,
    largura: u32,
    filhos: Vec<ElementoVerde>,
}

impl NoVerde {
    pub fn tipo(&self) -> TipoSintaxe {
        self.tipo
    }

    pub fn largura(&self) -> u32 {
        self.largura
    }

    pub fn filhos(&self) -> &[ElementoVerde] {
        &self.filhos
    }

    /// O texto do nó, juntando os tokens em ordem.
    pub fn escrever(&self, saida: &mut String) {
        for f in &self.filhos {
            match f {
                ElementoVerde::No(n) => n.escrever(saida),
                ElementoVerde::Token(t) => saida.push_str(&t.texto),
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElementoVerde {
    No(Rc<NoVerde>),
    Token(Rc<TokenVerde>),
}

impl ElementoVerde {
    pub fn tipo(&self) -> TipoSintaxe {
        match self {
            ElementoVerde::No(n) => n.tipo,
            ElementoVerde::Token(t) => t.tipo,
        }
    }

    pub fn largura(&self) -> u32 {
        match self {
            ElementoVerde::No(n) => n.largura,
            ElementoVerde::Token(t) => t.largura(),
        }
    }
}

/// Monta a árvore verde a partir de eventos: `iniciar_no`, `token`, `terminar_no`.
#[derive(Default)]
pub struct ConstrutorVerde {
    pilha: Vec<(TipoSintaxe, Vec<ElementoVerde>)>,
    /// Tokens iguais (mesmo tipo e texto) viram a mesma alocação.
    cache: HashMap<(TipoSintaxe, Box<str>), Rc<TokenVerde>>,
    raiz: Option<Rc<NoVerde>>,
}

impl ConstrutorVerde {
    pub fn iniciar_no(&mut self, tipo: TipoSintaxe) {
        self.pilha.push((tipo, Vec::new()));
    }

    pub fn token(&mut self, tipo: TipoSintaxe, texto: &str) {
        let chave = (tipo, Box::from(texto));
        let t = self
            .cache
            .entry(chave)
            .or_insert_with(|| {
                Rc::new(TokenVerde {
                    tipo,
                    texto: Box::from(texto),
                })
            })
            .clone();
        if let Some((_, filhos)) = self.pilha.last_mut() {
            filhos.push(ElementoVerde::Token(t));
        }
    }

    pub fn terminar_no(&mut self) {
        let (tipo, filhos) = self.pilha.pop().expect("terminar_no sem iniciar_no");
        let largura = filhos.iter().map(ElementoVerde::largura).sum();
        let no = Rc::new(NoVerde {
            tipo,
            largura,
            filhos,
        });
        match self.pilha.last_mut() {
            Some((_, filhos)) => filhos.push(ElementoVerde::No(no)),
            None => self.raiz = Some(no),
        }
    }

    /// A raiz, depois do último `terminar_no`.
    pub fn concluir(self) -> Rc<NoVerde> {
        assert!(
            self.pilha.is_empty(),
            "eventos desequilibrados ao montar a árvore verde"
        );
        self.raiz.expect("nenhum nó foi montado")
    }
}
