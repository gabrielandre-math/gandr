//! Valores em tempo de execução.

use gandr_bytecode::Proto;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

pub type Celula = Rc<RefCell<Valor>>;

#[derive(Debug)]
pub struct Closure {
    pub proto: Rc<Proto>,
    pub capturas: Vec<Celula>,
}

#[derive(Debug, Clone)]
pub enum Valor {
    Nulo,
    /// Argumento não informado (só existe durante a entrada numa função).
    Ausente,
    Logico(bool),
    Inteiro(i64),
    Real(f64),
    Caractere(char),
    Texto(Rc<str>),
    Vetor(Rc<RefCell<Vec<Valor>>>),
    Dicionario(Rc<RefCell<Dic>>),
    Tupla(Rc<[Valor]>),
    Funcao(Rc<Closure>),
    Nativa(u32),
    Intervalo(i64, i64, bool),
    Celula(Celula),
    Iter(Rc<RefCell<Iterador>>),
}

#[derive(Debug)]
pub enum Iterador {
    Vetor(Rc<RefCell<Vec<Valor>>>, usize),
    Lista(Vec<Valor>, usize),
    Intervalo(i64, i64, bool),
}

impl Iterador {
    pub fn proximo(&mut self) -> Option<Valor> {
        match self {
            Iterador::Vetor(v, i) => {
                let r = v.borrow().get(*i).cloned();
                *i += 1;
                r
            }
            Iterador::Lista(v, i) => {
                let r = v.get(*i).cloned();
                *i += 1;
                r
            }
            Iterador::Intervalo(a, b, inc) => {
                let fim = if *inc { *a <= *b } else { *a < *b };
                if !fim {
                    return None;
                }
                let r = *a;
                match a.checked_add(1) {
                    Some(n) => *a = n,
                    None => {
                        *b = i64::MIN;
                        *inc = false;
                    }
                }
                Some(Valor::Inteiro(r))
            }
        }
    }
}

/// Chave de dicionário: só valores com igualdade exata.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Chave {
    Nulo,
    Logico(bool),
    Inteiro(i64),
    Caractere(char),
    Texto(Rc<str>),
    Tupla(Vec<Chave>),
}

impl Chave {
    pub fn de(v: &Valor) -> Option<Chave> {
        Some(match v {
            Valor::Nulo => Chave::Nulo,
            Valor::Logico(b) => Chave::Logico(*b),
            Valor::Inteiro(n) => Chave::Inteiro(*n),
            Valor::Caractere(c) => Chave::Caractere(*c),
            Valor::Texto(t) => Chave::Texto(t.clone()),
            Valor::Tupla(t) => Chave::Tupla(t.iter().map(Chave::de).collect::<Option<_>>()?),
            _ => return None,
        })
    }
}

/// Dicionário que lembra a ordem de inserção.
#[derive(Debug, Default, Clone)]
pub struct Dic {
    pub entradas: Vec<(Valor, Valor)>,
    indice: HashMap<Chave, usize>,
}

impl Dic {
    pub fn obter(&self, k: &Chave) -> Option<&Valor> {
        self.indice.get(k).map(|i| &self.entradas[*i].1)
    }

    pub fn contem(&self, k: &Chave) -> bool {
        self.indice.contains_key(k)
    }

    pub fn inserir(&mut self, k: Chave, chave: Valor, valor: Valor) {
        match self.indice.get(&k) {
            Some(i) => self.entradas[*i].1 = valor,
            None => {
                self.indice.insert(k, self.entradas.len());
                self.entradas.push((chave, valor));
            }
        }
    }

    pub fn remover(&mut self, k: &Chave) -> Option<Valor> {
        let i = self.indice.remove(k)?;
        let (_, v) = self.entradas.remove(i);
        for pos in self.indice.values_mut() {
            if *pos > i {
                *pos -= 1;
            }
        }
        Some(v)
    }

    pub fn limpar(&mut self) {
        self.entradas.clear();
        self.indice.clear();
    }

    pub fn len(&self) -> usize {
        self.entradas.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entradas.is_empty()
    }
}

impl Valor {
    pub fn texto(s: &str) -> Valor {
        Valor::Texto(Rc::from(s))
    }

    pub fn vetor(v: Vec<Valor>) -> Valor {
        Valor::Vetor(Rc::new(RefCell::new(v)))
    }

    pub fn tupla(v: Vec<Valor>) -> Valor {
        Valor::Tupla(Rc::from(v))
    }

    pub fn nome_tipo(&self) -> &'static str {
        match self {
            Valor::Nulo | Valor::Ausente => "nulo",
            Valor::Logico(_) => "lógico",
            Valor::Inteiro(_) => "inteiro",
            Valor::Real(_) => "real",
            Valor::Caractere(_) => "caractere",
            Valor::Texto(_) => "texto",
            Valor::Vetor(_) => "vetor",
            Valor::Dicionario(_) => "dicionário",
            Valor::Tupla(_) => "tupla",
            Valor::Funcao(_) | Valor::Nativa(_) => "função",
            Valor::Intervalo(..) => "intervalo",
            Valor::Celula(_) | Valor::Iter(_) => "interno",
        }
    }

    pub fn como_real(&self) -> Option<f64> {
        match self {
            Valor::Inteiro(n) => Some(*n as f64),
            Valor::Real(r) => Some(*r),
            _ => None,
        }
    }

    /// Igualdade de valor (estrutural para coleções).
    pub fn igual(&self, outro: &Valor) -> bool {
        match (self, outro) {
            (Valor::Nulo | Valor::Ausente, Valor::Nulo | Valor::Ausente) => true,
            (Valor::Logico(a), Valor::Logico(b)) => a == b,
            (Valor::Inteiro(a), Valor::Inteiro(b)) => a == b,
            (Valor::Inteiro(_) | Valor::Real(_), Valor::Inteiro(_) | Valor::Real(_)) => {
                self.como_real() == outro.como_real()
            }
            (Valor::Caractere(a), Valor::Caractere(b)) => a == b,
            (Valor::Texto(a), Valor::Texto(b)) => a == b,
            (Valor::Vetor(a), Valor::Vetor(b)) => {
                Rc::ptr_eq(a, b) || {
                    let (a, b) = (a.borrow(), b.borrow());
                    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.igual(y))
                }
            }
            (Valor::Tupla(a), Valor::Tupla(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.igual(y))
            }
            (Valor::Dicionario(a), Valor::Dicionario(b)) => {
                Rc::ptr_eq(a, b) || {
                    let (a, b) = (a.borrow(), b.borrow());
                    a.len() == b.len()
                        && a.entradas.iter().all(|(k, v)| {
                            Chave::de(k)
                                .and_then(|k| b.obter(&k))
                                .is_some_and(|w| v.igual(w))
                        })
                }
            }
            (Valor::Funcao(a), Valor::Funcao(b)) => Rc::ptr_eq(a, b),
            (Valor::Nativa(a), Valor::Nativa(b)) => a == b,
            (Valor::Intervalo(a, b, c), Valor::Intervalo(d, e, f)) => (a, b, c) == (d, e, f),
            _ => false,
        }
    }

    /// Ordem entre números, textos e caracteres.
    pub fn comparar(&self, outro: &Valor) -> Option<Ordering> {
        match (self, outro) {
            (Valor::Inteiro(a), Valor::Inteiro(b)) => Some(a.cmp(b)),
            (Valor::Inteiro(_) | Valor::Real(_), Valor::Inteiro(_) | Valor::Real(_)) => {
                self.como_real()?.partial_cmp(&outro.como_real()?)
            }
            (Valor::Texto(a), Valor::Texto(b)) => Some(a.cmp(b)),
            (Valor::Caractere(a), Valor::Caractere(b)) => Some(a.cmp(b)),
            (Valor::Logico(a), Valor::Logico(b)) => Some(a.cmp(b)),
            (Valor::Tupla(a), Valor::Tupla(b)) => {
                for (x, y) in a.iter().zip(b.iter()) {
                    match x.comparar(y)? {
                        Ordering::Equal => continue,
                        o => return Some(o),
                    }
                }
                Some(a.len().cmp(&b.len()))
            }
            _ => None,
        }
    }

    /// Texto que `escreva` e `texto()` mostram.
    pub fn exibir(&self, nomes_nativas: &[&str]) -> String {
        let mut s = String::new();
        exibir_em(&mut s, self, false, nomes_nativas, 0);
        s
    }

    /// Como o valor aparece dentro de uma coleção: textos com aspas, caracteres com crase.
    pub fn exibir_literal(&self, nomes_nativas: &[&str]) -> String {
        let mut s = String::new();
        exibir_em(&mut s, self, true, nomes_nativas, 0);
        s
    }
}

pub fn exibir_real(r: f64) -> String {
    if r.is_nan() {
        "NaN".into()
    } else if r.is_infinite() {
        if r > 0.0 {
            "infinito".into()
        } else {
            "-infinito".into()
        }
    } else if r.fract() == 0.0 && r.abs() < 1e16 {
        format!("{r:.1}")
    } else {
        let s = format!("{r}");
        if s.contains('e') {
            s
        } else if s.len() < 24 {
            if s.contains('.') {
                s
            } else {
                s + ".0"
            }
        } else {
            format!("{r:e}")
        }
    }
}

fn exibir_em(s: &mut String, v: &Valor, dentro: bool, nn: &[&str], profundidade: usize) {
    if profundidade > 64 {
        s.push_str("...");
        return;
    }
    match v {
        Valor::Nulo | Valor::Ausente => s.push_str("nulo"),
        Valor::Logico(b) => s.push_str(if *b { "verdadeiro" } else { "falso" }),
        Valor::Inteiro(n) => {
            let _ = write!(s, "{n}");
        }
        Valor::Real(r) => s.push_str(&exibir_real(*r)),
        Valor::Caractere(c) => {
            if dentro {
                let _ = write!(s, "`{c}`");
            } else {
                s.push(*c);
            }
        }
        Valor::Texto(t) => {
            if dentro {
                let _ = write!(s, "{t:?}");
            } else {
                s.push_str(t);
            }
        }
        Valor::Vetor(v) => {
            s.push('[');
            for (i, x) in v.borrow().iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                exibir_em(s, x, true, nn, profundidade + 1);
            }
            s.push(']');
        }
        Valor::Tupla(t) => {
            s.push('(');
            for (i, x) in t.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                exibir_em(s, x, true, nn, profundidade + 1);
            }
            if t.len() == 1 {
                s.push(',');
            }
            s.push(')');
        }
        Valor::Dicionario(d) => {
            let d = d.borrow();
            if d.is_empty() {
                s.push_str("{:}");
                return;
            }
            s.push('{');
            for (i, (k, x)) in d.entradas.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                exibir_em(s, k, true, nn, profundidade + 1);
                s.push_str(": ");
                exibir_em(s, x, true, nn, profundidade + 1);
            }
            s.push('}');
        }
        Valor::Funcao(c) => {
            let _ = write!(s, "<função {}>", c.proto.nome);
        }
        Valor::Nativa(i) => {
            let _ = write!(
                s,
                "<função {}>",
                nn.get(*i as usize).copied().unwrap_or("nativa")
            );
        }
        Valor::Intervalo(a, b, inc) => {
            let _ = write!(s, "{a}..{}{b}", if *inc { "=" } else { "" });
        }
        Valor::Celula(c) => exibir_em(s, &c.borrow(), dentro, nn, profundidade + 1),
        Valor::Iter(_) => s.push_str("<iterador>"),
    }
}

/// Número com `casas` decimais e vírgula, como se escreve no Brasil.
pub fn formatar_numero(x: f64, casas: usize) -> String {
    format!("{x:.casas$}").replace('.', ",")
}
