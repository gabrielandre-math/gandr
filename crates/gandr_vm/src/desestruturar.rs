//! Desestruturação de vetor: `var [a, b, ...resto] = v`.

use crate::valor::Valor;
use crate::{ErroExec, Resultado};

/// Os `n` primeiros elementos de `v` e, com `resto`, um vetor novo com os
/// que sobram (na ordem do vetor).
pub fn separar(v: &Valor, n: usize, resto: bool) -> Resultado<Vec<Valor>> {
    let Valor::Vetor(rc) = v else {
        return Err(ErroExec::new_tipo(format!(
            "`[ ]` separa um vetor, mas o valor é {}",
            v.nome_tipo()
        )));
    };
    let itens = rc.borrow();
    let cabe = if resto {
        itens.len() >= n
    } else {
        itens.len() == n
    };
    if !cabe {
        let quer = if resto {
            format!("pelo menos {n}")
        } else {
            format!("{n}")
        };
        return Err(ErroExec::novo(
            "E3070",
            format!(
                "o vetor tem {} elemento(s), mas a desestruturação pede {quer}",
                itens.len()
            ),
        )
        .explicando("sem `...resto`, o vetor precisa ter um elemento para cada nome; com `...resto`, pelo menos um para cada nome antes dele")
        .sugerindo(if resto {
            "confira o tamanho antes com `se v.tamanho() >= ...`"
        } else {
            "acrescente `...resto` no fim para aceitar elementos a mais, ou confira o tamanho antes"
        }));
    }
    let mut partes: Vec<Valor> = itens[..n].to_vec();
    if resto {
        partes.push(Valor::vetor(itens[n..].to_vec()));
    }
    Ok(partes)
}
