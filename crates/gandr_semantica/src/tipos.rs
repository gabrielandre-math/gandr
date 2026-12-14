//! Tipos do Gandr na fase 1.

use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum Tipo {
    Inteiro,
    Real,
    Logico,
    Caractere,
    Texto,
    Vazio,
    /// Tipo do literal `nulo` antes de ser encaixado num `T?`.
    Nulo,
    Qualquer,
    Intervalo,
    Vetor(Box<Tipo>),
    Dicionario(Box<Tipo>, Box<Tipo>),
    Tupla(Vec<Tipo>),
    Opcional(Box<Tipo>),
    Funcao(Vec<Tipo>, Box<Tipo>),
    /// Variável de tipo, resolvida por unificação (por exemplo o `T` de `[]`).
    Var(u32),
    /// Tipo de uma expressão que já deu erro; não gera erros em cascata.
    Erro,
}

impl Tipo {
    pub fn vetor(t: Tipo) -> Tipo {
        Tipo::Vetor(Box::new(t))
    }

    pub fn opcional(t: Tipo) -> Tipo {
        match t {
            Tipo::Opcional(_) | Tipo::Qualquer | Tipo::Erro | Tipo::Nulo => t,
            t => Tipo::Opcional(Box::new(t)),
        }
    }

    pub fn eh_numerico(&self) -> bool {
        matches!(self, Tipo::Inteiro | Tipo::Real)
    }

    pub fn eh_aberto(&self) -> bool {
        matches!(self, Tipo::Qualquer | Tipo::Erro | Tipo::Var(_))
    }

    /// Nome do tipo como o aluno escreve no código.
    pub fn nome(&self) -> String {
        self.to_string()
    }

    pub fn contem_var(&self) -> bool {
        match self {
            Tipo::Var(_) => true,
            Tipo::Vetor(t) | Tipo::Opcional(t) => t.contem_var(),
            Tipo::Dicionario(k, v) => k.contem_var() || v.contem_var(),
            Tipo::Tupla(v) => v.iter().any(Tipo::contem_var),
            Tipo::Funcao(p, r) => p.iter().any(Tipo::contem_var) || r.contem_var(),
            _ => false,
        }
    }
}

impl fmt::Display for Tipo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tipo::Inteiro => write!(f, "inteiro"),
            Tipo::Real => write!(f, "real"),
            Tipo::Logico => write!(f, "lógico"),
            Tipo::Caractere => write!(f, "caractere"),
            Tipo::Texto => write!(f, "texto"),
            Tipo::Vazio => write!(f, "vazio"),
            Tipo::Nulo => write!(f, "nulo"),
            Tipo::Qualquer => write!(f, "qualquer"),
            Tipo::Intervalo => write!(f, "intervalo"),
            Tipo::Vetor(t) => match **t {
                Tipo::Funcao(..) | Tipo::Opcional(_) => write!(f, "({t})[]"),
                Tipo::Var(_) => write!(f, "vetor"),
                _ => write!(f, "{t}[]"),
            },
            Tipo::Dicionario(k, v) => {
                if matches!(**k, Tipo::Var(_)) && matches!(**v, Tipo::Var(_)) {
                    write!(f, "dicionário")
                } else {
                    write!(f, "dicionário<{k}, {v}>")
                }
            }
            Tipo::Tupla(v) => {
                write!(f, "(")?;
                for (i, t) in v.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{t}")?;
                }
                write!(f, ")")
            }
            Tipo::Opcional(t) => match **t {
                Tipo::Funcao(..) => write!(f, "({t})?"),
                _ => write!(f, "{t}?"),
            },
            Tipo::Funcao(p, r) => {
                write!(f, "função(")?;
                for (i, t) in p.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{t}")?;
                }
                write!(f, "): {r}")
            }
            Tipo::Var(_) => write!(f, "qualquer"),
            Tipo::Erro => write!(f, "?"),
        }
    }
}
