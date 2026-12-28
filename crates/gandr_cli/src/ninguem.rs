//! O nó que faz papel de nulo: `const NADA = novo No(-1);`, com `x != NADA` no
//! lugar de `x != nulo`. Muita gente escreve assim a árvore rubro-negra e a
//! lista sem nulo. Ele não é um nó da estrutura: é o "ninguém" dela.
//!
//! Não basta o nome. O objeto nasce uma vez só, é comparado com os outros, é
//! posto nas ligações deles e o programa nunca segue uma ligação que sai dele:
//! o nó-cabeça de uma lista circular também é comparado, mas é por ele que se
//! chega ao primeiro.

use std::collections::{BTreeMap, HashMap, HashSet};

use gandr_sintaxe::ast::*;

use crate::indicios::{cita, sem_desembrulhar};
use crate::lsp::acoes::{percorrer, No};

/// Onde ele mora: a classe (vazia, numa variável de fora) e o nome.
type Lugar = (String, String);

#[derive(Default)]
struct Candidato {
    /// Quantas vezes nasce de um `novo` e quantas recebe outra coisa.
    nascido: usize,
    trocado: bool,
    comparado: bool,
    ligado: bool,
    seguido: bool,
}

/// O nó que um `novo` faz, se a classe dele tem uma ligação para outro nó.
fn faz_no(e: &Expr, classes: &HashMap<String, &Classe>) -> bool {
    match &sem_desembrulhar(e).tipo {
        ExprK::Novo { classe, .. } => classes.get(classe).is_some_and(|c| {
            c.membros.iter().any(|m| match &m.k {
                MembroK::Campo { tipo: Some(t), .. } => cita(t, classe),
                _ => false,
            })
        }),
        _ => false,
    }
}

/// O lugar que a expressão diz, dentro da classe `daqui`.
fn lugar(e: &Expr, daqui: &str) -> Option<Lugar> {
    match &sem_desembrulhar(e).tipo {
        ExprK::Nome(n) => Some((String::new(), n.clone())),
        ExprK::Membro { objeto, nome, .. } => match &sem_desembrulhar(objeto).tipo {
            ExprK::Nome(n) if n == "isto" && !daqui.is_empty() => {
                Some((daqui.to_string(), nome.clone()))
            }
            _ => None,
        },
        _ => None,
    }
}

/// Os lugares que guardam o nó que quer dizer "ninguém".
pub(crate) fn achar(modulos: &[&Vec<Instr>], classes: &HashMap<String, &Classe>) -> Vec<Lugar> {
    let mut achados: BTreeMap<Lugar, Candidato> = BTreeMap::new();
    let instrucoes = || {
        let todas = modulos.iter().flat_map(|m| m.iter());
        todas.map(|i| match &i.tipo {
            InstrK::Exportar(x) => &**x,
            _ => i,
        })
    };
    // quem nasce de um `novo`: variáveis de fora e campos
    for i in instrucoes() {
        match &i.tipo {
            InstrK::Var {
                alvo: Alvo::Nome(d),
                valor: Some(v),
                ..
            } if faz_no(v, classes) => {
                let c = achados.entry((String::new(), d.nome.clone())).or_default();
                c.nascido += 1;
            }
            InstrK::Classe(c) => {
                let daqui = &c.nome.nome;
                for m in &c.membros {
                    if let MembroK::Campo {
                        decl,
                        valor: Some(v),
                        ..
                    } = &m.k
                    {
                        if faz_no(v, classes) {
                            let onde = (daqui.clone(), decl.nome.clone());
                            achados.entry(onde).or_default().nascido += 1;
                        }
                    }
                }
                percorrer(std::slice::from_ref(i), &mut |x| {
                    if let No::Instr(Instr {
                        tipo: InstrK::Atribuicao { alvo, valor, .. },
                        ..
                    }) = x
                    {
                        let onde = lugar(alvo, daqui).filter(|l| !l.0.is_empty());
                        if let (Some(onde), true) = (onde, faz_no(valor, classes)) {
                            achados.entry(onde).or_default().nascido += 1;
                        }
                    }
                });
            }
            _ => {}
        }
    }
    if achados.is_empty() {
        return Vec::new();
    }
    // o campo liga um nó a outro?
    let liga = |campo: &str| {
        classes.iter().any(|(nome, c)| {
            c.membros.iter().any(|m| match &m.k {
                MembroK::Campo {
                    decl,
                    tipo: Some(t),
                    ..
                } => decl.nome == campo && cita(t, nome),
                _ => false,
            })
        })
    };
    for i in instrucoes() {
        let daqui = match &i.tipo {
            InstrK::Classe(c) => c.nome.nome.clone(),
            _ => String::new(),
        };
        let mut marcar = |e: &Expr, como: &dyn Fn(&mut Candidato)| {
            if let Some(c) = lugar(e, &daqui).and_then(|l| achados.get_mut(&l)) {
                como(c);
            }
        };
        if let InstrK::Classe(c) = &i.tipo {
            for m in &c.membros {
                if let MembroK::Campo {
                    decl,
                    valor: Some(v),
                    ..
                } = &m.k
                {
                    if liga(&decl.nome) {
                        marcar(v, &|c| c.ligado = true);
                    }
                }
            }
        }
        // `NADA.esq = x` escreve na ligação, não segue por ela
        let mut escritos: HashSet<*const Expr> = HashSet::new();
        percorrer(std::slice::from_ref(i), &mut |x| match x {
            No::Instr(i) => match &i.tipo {
                InstrK::Atribuicao { alvo, valor, .. } => {
                    let novo = faz_no(valor, classes);
                    marcar(alvo, &|c| c.trocado |= !novo);
                    if let ExprK::Membro { nome, .. } = &sem_desembrulhar(alvo).tipo {
                        escritos.insert(sem_desembrulhar(alvo));
                        if liga(nome) {
                            marcar(valor, &|c| c.ligado = true);
                        }
                    }
                }
                _ => {}
            },
            No::Expr(e) => match &e.tipo {
                ExprK::Comparacao(a, resto) => {
                    let mut antes: &Expr = a;
                    for (op, b, _) in resto {
                        if matches!(op, OpCmp::Igual | OpCmp::Diferente) {
                            marcar(antes, &|c| c.comparado = true);
                            marcar(b, &|c| c.comparado = true);
                        }
                        antes = b;
                    }
                }
                ExprK::Novo { args, .. } => {
                    for a in args {
                        marcar(&a.valor, &|c| c.ligado = true);
                    }
                }
                ExprK::Membro { objeto, nome, .. }
                    if liga(nome) && !escritos.contains(&(e as *const Expr)) =>
                {
                    marcar(objeto, &|c| c.seguido = true);
                }
                _ => {}
            },
        });
    }
    let serve =
        |c: &Candidato| c.nascido == 1 && !c.trocado && c.comparado && c.ligado && !c.seguido;
    let servem = achados.into_iter().filter(|(_, c)| serve(c));
    servem.map(|(l, _)| l).collect()
}
