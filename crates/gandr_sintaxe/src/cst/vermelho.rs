//! Árvore vermelha: uma vista da árvore verde com posições absolutas e pais.
//! Os nós vermelhos são criados sob demanda, enquanto se navega, e são baratos
//! de clonar (um contador de referências).

use super::tipo::TipoSintaxe;
use super::verde::{ElementoVerde, NoVerde, TokenVerde};
use gandr_diagnosticos::Span;
use std::fmt;
use std::rc::Rc;

/// Um nó com posição e pai.
#[derive(Clone)]
pub struct NoSintaxe(Rc<DadosNo>);

struct DadosNo {
    verde: Rc<NoVerde>,
    pai: Option<NoSintaxe>,
    /// Posição entre os filhos do pai.
    indice: usize,
    inicio: u32,
}

/// Um token com posição e pai.
#[derive(Clone)]
pub struct TokenSintaxe {
    verde: Rc<TokenVerde>,
    pai: NoSintaxe,
    indice: usize,
    inicio: u32,
}

/// Filho de um nó: outro nó ou um token.
#[derive(Clone, PartialEq, Eq)]
pub enum ElementoSintaxe {
    No(NoSintaxe),
    Token(TokenSintaxe),
}

impl NoSintaxe {
    pub(crate) fn raiz(verde: Rc<NoVerde>) -> NoSintaxe {
        NoSintaxe(Rc::new(DadosNo {
            verde,
            pai: None,
            indice: 0,
            inicio: 0,
        }))
    }

    pub fn tipo(&self) -> TipoSintaxe {
        self.0.verde.tipo()
    }

    pub fn verde(&self) -> &Rc<NoVerde> {
        &self.0.verde
    }

    /// Trecho do arquivo coberto pelo nó, em bytes.
    pub fn intervalo(&self) -> Span {
        Span::new(
            self.0.inicio as usize,
            (self.0.inicio + self.0.verde.largura()) as usize,
        )
    }

    /// O texto exato do nó, com a trivia que fica dentro dele.
    pub fn texto(&self) -> String {
        let mut s = String::new();
        self.0.verde.escrever(&mut s);
        s
    }

    pub fn pai(&self) -> Option<NoSintaxe> {
        self.0.pai.clone()
    }

    /// O próprio nó e os seus ancestrais, até a raiz.
    pub fn ancestrais(&self) -> Vec<NoSintaxe> {
        let mut v = vec![self.clone()];
        while let Some(p) = v.last().and_then(NoSintaxe::pai) {
            v.push(p);
        }
        v
    }

    fn elemento(&self, indice: usize, inicio: u32) -> ElementoSintaxe {
        match &self.0.verde.filhos()[indice] {
            ElementoVerde::No(n) => ElementoSintaxe::No(NoSintaxe(Rc::new(DadosNo {
                verde: n.clone(),
                pai: Some(self.clone()),
                indice,
                inicio,
            }))),
            ElementoVerde::Token(t) => ElementoSintaxe::Token(TokenSintaxe {
                verde: t.clone(),
                pai: self.clone(),
                indice,
                inicio,
            }),
        }
    }

    /// Filhos em ordem: nós e tokens (inclusive a trivia).
    pub fn filhos_e_tokens(&self) -> Vec<ElementoSintaxe> {
        let mut pos = self.0.inicio;
        let mut v = Vec::with_capacity(self.0.verde.filhos().len());
        for (i, f) in self.0.verde.filhos().iter().enumerate() {
            v.push(self.elemento(i, pos));
            pos += f.largura();
        }
        v
    }

    /// Só os filhos que são nós.
    pub fn filhos(&self) -> Vec<NoSintaxe> {
        self.filhos_e_tokens()
            .into_iter()
            .filter_map(|e| match e {
                ElementoSintaxe::No(n) => Some(n),
                ElementoSintaxe::Token(_) => None,
            })
            .collect()
    }

    /// O primeiro filho (nó) do tipo dado.
    pub fn filho(&self, tipo: TipoSintaxe) -> Option<NoSintaxe> {
        self.filhos().into_iter().find(|n| n.tipo() == tipo)
    }

    /// O nó e todos os nós abaixo dele, em pré-ordem.
    pub fn descendentes(&self) -> Vec<NoSintaxe> {
        let mut v = Vec::new();
        let mut pilha = vec![self.clone()];
        while let Some(n) = pilha.pop() {
            let filhos = n.filhos();
            v.push(n);
            pilha.extend(filhos.into_iter().rev());
        }
        v
    }

    /// Todos os tokens abaixo do nó, em ordem, inclusive a trivia.
    pub fn tokens(&self) -> Vec<TokenSintaxe> {
        let mut v = Vec::new();
        self.juntar_tokens(&mut v);
        v
    }

    fn juntar_tokens(&self, v: &mut Vec<TokenSintaxe>) {
        for e in self.filhos_e_tokens() {
            match e {
                ElementoSintaxe::No(n) => n.juntar_tokens(v),
                ElementoSintaxe::Token(t) => v.push(t),
            }
        }
    }

    pub fn primeiro_token(&self) -> Option<TokenSintaxe> {
        match self.filhos_e_tokens().into_iter().next()? {
            ElementoSintaxe::Token(t) => Some(t),
            ElementoSintaxe::No(n) => n.primeiro_token(),
        }
    }

    pub fn ultimo_token(&self) -> Option<TokenSintaxe> {
        match self.filhos_e_tokens().into_iter().next_back()? {
            ElementoSintaxe::Token(t) => Some(t),
            ElementoSintaxe::No(n) => n.ultimo_token(),
        }
    }

    pub fn irmao_seguinte(&self) -> Option<ElementoSintaxe> {
        let pai = self.0.pai.as_ref()?;
        let i = self.0.indice + 1;
        (i < pai.0.verde.filhos().len()).then(|| pai.elemento(i, self.intervalo().fim))
    }

    pub fn irmao_anterior(&self) -> Option<ElementoSintaxe> {
        let pai = self.0.pai.as_ref()?;
        let i = self.0.indice.checked_sub(1)?;
        let largura = pai.0.verde.filhos()[i].largura();
        Some(pai.elemento(i, self.0.inicio - largura))
    }

    /// O token que contém a posição. Numa fronteira entre dois tokens fica o
    /// da direita; no fim do arquivo, o último.
    pub fn token_em(&self, pos: u32) -> Option<TokenSintaxe> {
        let span = self.intervalo();
        if pos < span.inicio || pos > span.fim {
            return None;
        }
        let filhos = self.filhos_e_tokens();
        let escolhido = filhos
            .iter()
            .find(|e| {
                let s = e.intervalo();
                s.inicio <= pos && pos < s.fim
            })
            .or_else(|| filhos.last().filter(|e| e.intervalo().fim == pos))?;
        match escolhido {
            ElementoSintaxe::Token(t) => Some(t.clone()),
            ElementoSintaxe::No(n) => n.token_em(pos),
        }
    }

    /// O menor nó que cobre o trecho inteiro (a raiz, se nenhum outro cobrir).
    pub fn no_que_cobre(&self, inicio: u32, fim: u32) -> NoSintaxe {
        let mut atual = self.clone();
        'descer: loop {
            for f in atual.filhos() {
                let s = f.intervalo();
                if s.inicio <= inicio && fim <= s.fim {
                    atual = f;
                    continue 'descer;
                }
            }
            return atual;
        }
    }
}

impl PartialEq for NoSintaxe {
    fn eq(&self, outro: &NoSintaxe) -> bool {
        Rc::ptr_eq(&self.0.verde, &outro.0.verde) && self.0.inicio == outro.0.inicio
    }
}

impl Eq for NoSintaxe {}

impl fmt::Debug for NoSintaxe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.intervalo();
        write!(f, "{:?}@{}..{}", self.tipo(), s.inicio, s.fim)
    }
}

impl TokenSintaxe {
    pub fn tipo(&self) -> TipoSintaxe {
        self.verde.tipo()
    }

    pub fn texto(&self) -> &str {
        self.verde.texto()
    }

    pub fn intervalo(&self) -> Span {
        Span::new(
            self.inicio as usize,
            (self.inicio + self.verde.largura()) as usize,
        )
    }

    pub fn pai(&self) -> NoSintaxe {
        self.pai.clone()
    }

    pub fn eh_trivia(&self) -> bool {
        self.tipo().eh_trivia()
    }

    /// O próximo token do arquivo (de qualquer nó).
    pub fn proximo_token(&self) -> Option<TokenSintaxe> {
        let i = self.indice + 1;
        let mut irmao = if i < self.pai.0.verde.filhos().len() {
            Some(self.pai.elemento(i, self.intervalo().fim))
        } else {
            None
        };
        let mut no = self.pai.clone();
        loop {
            match irmao {
                Some(ElementoSintaxe::Token(t)) => return Some(t),
                Some(ElementoSintaxe::No(n)) => match n.primeiro_token() {
                    Some(t) => return Some(t),
                    None => {
                        irmao = n.irmao_seguinte();
                        no = n;
                    }
                },
                None => {
                    irmao = no.irmao_seguinte();
                    no = no.pai()?;
                }
            }
        }
    }

    /// O token anterior do arquivo (de qualquer nó).
    pub fn token_anterior(&self) -> Option<TokenSintaxe> {
        let mut irmao = match self.indice.checked_sub(1) {
            Some(i) => {
                let largura = self.pai.0.verde.filhos()[i].largura();
                Some(self.pai.elemento(i, self.inicio - largura))
            }
            None => None,
        };
        let mut no = self.pai.clone();
        loop {
            match irmao {
                Some(ElementoSintaxe::Token(t)) => return Some(t),
                Some(ElementoSintaxe::No(n)) => match n.ultimo_token() {
                    Some(t) => return Some(t),
                    None => {
                        irmao = n.irmao_anterior();
                        no = n;
                    }
                },
                None => {
                    irmao = no.irmao_anterior();
                    no = no.pai()?;
                }
            }
        }
    }

    /// Trivia logo depois do token, na mesma linha: espaços e comentários até
    /// a quebra de linha (que fica de fora). Um comentário no fim da linha de
    /// uma instrução aparece aqui.
    pub fn trivia_depois(&self) -> Vec<TokenSintaxe> {
        let mut v = Vec::new();
        let mut t = self.proximo_token();
        while let Some(x) = t {
            if !x.eh_trivia() || x.tipo() == TipoSintaxe::QuebraLinha {
                break;
            }
            t = x.proximo_token();
            v.push(x);
        }
        v
    }

    /// Trivia antes do token que não é a trivia de depois do token anterior:
    /// as linhas de comentário e em branco acima dele e a indentação. Assim,
    /// `trivia_antes` de um token e `trivia_depois` do anterior nunca se repetem.
    pub fn trivia_antes(&self) -> Vec<TokenSintaxe> {
        let mut v = Vec::new();
        let mut t = self.token_anterior();
        let mut ha_anterior = false;
        while let Some(x) = t {
            if !x.eh_trivia() {
                ha_anterior = true;
                break;
            }
            t = x.token_anterior();
            v.push(x);
        }
        v.reverse();
        // Se havia um token significativo antes, o que vem até a primeira
        // quebra de linha é a trivia de depois dele.
        if ha_anterior {
            match v.iter().position(|x| x.tipo() == TipoSintaxe::QuebraLinha) {
                Some(q) => {
                    v.drain(..=q);
                }
                None => v.clear(),
            }
        }
        v
    }
}

impl PartialEq for TokenSintaxe {
    fn eq(&self, outro: &TokenSintaxe) -> bool {
        Rc::ptr_eq(&self.verde, &outro.verde) && self.inicio == outro.inicio
    }
}

impl Eq for TokenSintaxe {}

impl fmt::Debug for TokenSintaxe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self.intervalo();
        write!(
            f,
            "{:?}@{}..{} {:?}",
            self.tipo(),
            s.inicio,
            s.fim,
            self.texto()
        )
    }
}

impl ElementoSintaxe {
    pub fn tipo(&self) -> TipoSintaxe {
        match self {
            ElementoSintaxe::No(n) => n.tipo(),
            ElementoSintaxe::Token(t) => t.tipo(),
        }
    }

    pub fn intervalo(&self) -> Span {
        match self {
            ElementoSintaxe::No(n) => n.intervalo(),
            ElementoSintaxe::Token(t) => t.intervalo(),
        }
    }
}

impl fmt::Debug for ElementoSintaxe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ElementoSintaxe::No(n) => n.fmt(f),
            ElementoSintaxe::Token(t) => t.fmt(f),
        }
    }
}
