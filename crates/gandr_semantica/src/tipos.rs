//! Tipos do Gandr.

use crate::nativas::Receptor;
use std::fmt;
use std::rc::Rc;

/// Referência a uma classe (ou interface, registro, enumeração) pelo número
/// dela no contexto. O nome vai junto só para as mensagens.
#[derive(Debug, Clone)]
pub struct RefClasse {
    pub id: u32,
    pub nome: Rc<str>,
    /// Argumentos de tipo de uma classe genérica (`Caixa<inteiro>`).
    pub args: Vec<Tipo>,
}

impl PartialEq for RefClasse {
    fn eq(&self, outro: &Self) -> bool {
        self.id == outro.id
    }
}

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
    /// Instância de uma classe (ou valor de registro ou enumeração).
    Objeto(RefClasse),
    /// A própria classe usada como valor (`Conta.total`, `Ponto(x: 1, y: 2)`).
    Classe(RefClasse),
    Conjunto(Box<Tipo>),
    /// Parâmetro de tipo (`T`) dentro da classe ou função genérica que o declara.
    Generico(u32, Rc<str>),
    /// Variável de tipo, resolvida por unificação (por exemplo o `T` de `[]`).
    Var(u32),
    /// Tipo de uma expressão que já deu erro; não gera erros em cascata.
    Erro,
    /// Retorno de uma função que nunca volta (sempre falha ou nunca para).
    Nunca,
    /// `inteiroGrande` (ou `longo`): inteiro de precisão ilimitada.
    Grande,
    /// `decimal`: decimal exato de até 28 dígitos.
    Decimal,
    /// Resultado de `tarefa f(x)`: o valor sai com `aguardar`.
    Tarefa(Box<Tipo>),
    /// Objeto da biblioteca padrão (`Arquivo`, `Conexão`, `Data`...): os
    /// métodos vêm das assinaturas nativas do receptor.
    Nativo(Receptor),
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

    /// O mesmo tipo com cada objeto da biblioteca trocado por `qualquer`:
    /// os tradutores escolhem o método desses objetos pelo valor ao rodar.
    pub fn sem_nativos(&self) -> Tipo {
        let b = |t: &Tipo| Box::new(t.sem_nativos());
        match self {
            Tipo::Nativo(_) => Tipo::Qualquer,
            Tipo::Vetor(t) => Tipo::Vetor(b(t)),
            Tipo::Opcional(t) => match t.sem_nativos() {
                Tipo::Qualquer => Tipo::Qualquer,
                t => Tipo::Opcional(Box::new(t)),
            },
            Tipo::Conjunto(t) => Tipo::Conjunto(b(t)),
            Tipo::Tarefa(t) => Tipo::Tarefa(b(t)),
            Tipo::Dicionario(k, v) => Tipo::Dicionario(b(k), b(v)),
            Tipo::Tupla(v) => Tipo::Tupla(v.iter().map(Tipo::sem_nativos).collect()),
            Tipo::Funcao(p, r) => Tipo::Funcao(p.iter().map(Tipo::sem_nativos).collect(), b(r)),
            Tipo::Objeto(c) if !c.args.is_empty() => Tipo::Objeto(RefClasse {
                id: c.id,
                nome: c.nome.clone(),
                args: c.args.iter().map(Tipo::sem_nativos).collect(),
            }),
            Tipo::Classe(c) if !c.args.is_empty() => Tipo::Classe(RefClasse {
                id: c.id,
                nome: c.nome.clone(),
                args: c.args.iter().map(Tipo::sem_nativos).collect(),
            }),
            t => t.clone(),
        }
    }

    /// Tem alguma parte sem tipo, como `qualquer[]` e `(inteiro, qualquer)`.
    pub fn tem_aberto(&self) -> bool {
        match self {
            t if t.eh_aberto() => true,
            Tipo::Vetor(t) | Tipo::Opcional(t) | Tipo::Conjunto(t) | Tipo::Tarefa(t) => {
                t.tem_aberto()
            }
            Tipo::Dicionario(k, v) => k.tem_aberto() || v.tem_aberto(),
            Tipo::Tupla(v) => v.iter().any(Tipo::tem_aberto),
            Tipo::Funcao(p, r) => p.iter().any(Tipo::tem_aberto) || r.tem_aberto(),
            Tipo::Objeto(c) | Tipo::Classe(c) => c.args.iter().any(Tipo::tem_aberto),
            _ => false,
        }
    }

    pub fn contem_var(&self) -> bool {
        match self {
            Tipo::Var(_) => true,
            Tipo::Vetor(t) | Tipo::Opcional(t) | Tipo::Conjunto(t) | Tipo::Tarefa(t) => {
                t.contem_var()
            }
            Tipo::Dicionario(k, v) => k.contem_var() || v.contem_var(),
            Tipo::Tupla(v) => v.iter().any(Tipo::contem_var),
            Tipo::Funcao(p, r) => p.iter().any(Tipo::contem_var) || r.contem_var(),
            Tipo::Objeto(c) | Tipo::Classe(c) => c.args.iter().any(Tipo::contem_var),
            _ => false,
        }
    }
}

/// O que a máquina faz com um valor guardado onde se espera outro tipo, para
/// um valor de tipo `real` nunca ser um inteiro.
#[derive(Debug, Clone, PartialEq)]
pub enum Conversao {
    /// O inteiro vira real; nulo e os outros valores ficam como estão.
    Real,
    Grande,
    Decimal,
    /// Só se o valor não for nulo.
    Opcional(Box<Conversao>),
    /// Uma tupla nova com os itens convertidos.
    Tupla(Vec<Option<Conversao>>),
    /// Outra função, que converte os argumentos e o resultado da original. Na
    /// máquina, o parâmetro `real` a própria função converte, ao ser chamada.
    Funcao(Vec<Option<Conversao>>, Option<Box<Conversao>>),
}

impl Conversao {
    /// A conversão de `de` para `para` (tipos já resolvidos), se precisar de uma.
    pub fn entre(de: &Tipo, para: &Tipo) -> Option<Conversao> {
        match (de, para) {
            (Tipo::Inteiro | Tipo::Qualquer, Tipo::Real) => Some(Conversao::Real),
            (Tipo::Inteiro, Tipo::Grande) => Some(Conversao::Grande),
            (Tipo::Inteiro, Tipo::Decimal) => Some(Conversao::Decimal),
            (Tipo::Opcional(a), Tipo::Opcional(b)) => match Conversao::entre(a, b)? {
                Conversao::Real => Some(Conversao::Real),
                c => Some(Conversao::Opcional(Box::new(c))),
            },
            (_, Tipo::Opcional(b)) => Conversao::entre(de, b),
            (Tipo::Tupla(a), Tipo::Tupla(b)) if a.len() == b.len() => {
                let itens: Vec<_> = a
                    .iter()
                    .zip(b)
                    .map(|(x, y)| Conversao::entre(x, y))
                    .collect();
                itens
                    .iter()
                    .any(Option::is_some)
                    .then_some(Conversao::Tupla(itens))
            }
            (Tipo::Funcao(p1, r1), Tipo::Funcao(p2, r2)) if p1.len() == p2.len() => {
                // quem chama passa `p2`, e a função espera `p1`
                let params: Vec<_> = p2
                    .iter()
                    .zip(p1)
                    .map(|(x, y)| Conversao::entre(x, y))
                    .collect();
                let retorno = Conversao::entre(r1, r2).map(Box::new);
                (retorno.is_some() || params.iter().any(Option::is_some))
                    .then_some(Conversao::Funcao(params, retorno))
            }
            // quem chama por um nome sem tipo pode passar um inteiro
            (Tipo::Funcao(p, _), para) if para.eh_aberto() => {
                let params: Vec<_> = p
                    .iter()
                    .map(|t| Conversao::entre(&Tipo::Qualquer, t))
                    .collect();
                params
                    .iter()
                    .any(Option::is_some)
                    .then_some(Conversao::Funcao(params, None))
            }
            _ => None,
        }
    }
}

impl fmt::Display for Tipo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tipo::Inteiro => write!(f, "inteiro"),
            Tipo::Real => write!(f, "real"),
            Tipo::Logico => write!(f, "logico"),
            Tipo::Caractere => write!(f, "caractere"),
            Tipo::Texto => write!(f, "texto"),
            Tipo::Vazio => write!(f, "vazio"),
            Tipo::Nunca => write!(f, "nunca"),
            Tipo::Grande => write!(f, "inteiroGrande"),
            Tipo::Decimal => write!(f, "decimal"),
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
                    write!(f, "dicionario")
                } else {
                    write!(f, "dicionario<{k}, {v}>")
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
                write!(f, "funcao(")?;
                for (i, t) in p.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{t}")?;
                }
                write!(f, "): {r}")
            }
            Tipo::Objeto(c) => {
                write!(f, "{}", c.nome)?;
                if !c.args.is_empty() {
                    write!(f, "<")?;
                    for (i, t) in c.args.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{t}")?;
                    }
                    write!(f, ">")?;
                }
                Ok(())
            }
            Tipo::Generico(_, n) => write!(f, "{n}"),
            Tipo::Classe(c) => write!(f, "a classe {}", c.nome),
            Tipo::Conjunto(t) => match **t {
                Tipo::Var(_) => write!(f, "conjunto"),
                _ => write!(f, "conjunto<{t}>"),
            },
            Tipo::Tarefa(t) => match **t {
                Tipo::Var(_) => write!(f, "Tarefa"),
                _ => write!(f, "Tarefa<{t}>"),
            },
            Tipo::Nativo(r) => write!(f, "{}", r.nome_tipo()),
            Tipo::Var(_) => write!(f, "qualquer"),
            Tipo::Erro => write!(f, "?"),
        }
    }
}
