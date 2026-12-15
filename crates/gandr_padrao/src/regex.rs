//! `regex(padrão, opções)`: o mesmo valor que o literal `r/padrão/opções`.
//!
//! Ponto de ligação com o motor de regex: o valor é um registro `Regex` com os
//! campos `padrão` e `opções` (texto), na ordem de
//! `gandr_diagnosticos::regex::CAMPOS_REGEX`, já conferidos por
//! `gandr_diagnosticos::regex::validar_padrao` e `validar_opcoes`. Funções como
//! `corresponde` e `buscarTodos` leem esses dois campos do objeto.

use gandr_diagnosticos::regex::{validar_opcoes, validar_padrao};
use gandr_vm::{ErroExec, FnNativa, Valor};
use std::rc::Rc;

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "regex" => |vm, a| {
            let padrao = match a.first() {
                Some(Valor::Texto(t)) => t.clone(),
                Some(v) => {
                    return Err(ErroExec::new_tipo(format!(
                        "o padrão do regex precisa ser texto, mas recebeu {}",
                        v.nome_tipo()
                    )))
                }
                None => return Err(ErroExec::new_tipo("faltou o padrão do regex")),
            };
            let opcoes = match a.get(1) {
                None | Some(Valor::Nulo) | Some(Valor::Ausente) => Rc::from(""),
                Some(Valor::Texto(t)) => t.clone(),
                Some(v) => {
                    return Err(ErroExec::new_tipo(format!(
                        "as opções do regex precisam ser texto, mas recebeu {}",
                        v.nome_tipo()
                    )))
                }
            };
            if let Err(msg) = validar_padrao(&padrao).and_then(|_| validar_opcoes(&opcoes)) {
                return Err(ErroExec::novo("E3071", format!("regex inválido: {msg}"))
                    .explicando("o padrão e as opções de um regex são conferidos quando ele é criado; as opções são i, m e s")
                    .sugerindo("para usar `(`, `[`, `*`, `+` ou `?` como caractere comum, ponha `\\` antes"));
            }
            Ok(vm.nova_regex(padrao, opcoes))
        },
        _ => return None,
    })
}
