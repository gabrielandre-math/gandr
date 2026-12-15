//! Conversões para `inteiroGrande` (e o apelido `longo`, da outra linguagem) e para
//! `decimal`.

use gandr_vm::exatos::estouro_decimal;
use gandr_vm::extra::Extra;
use gandr_vm::grande::{Decimal, Grande};
use gandr_vm::{ErroExec, FnNativa, Resultado, Valor};

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "inteiroGrande" | "longo" => |_, a| para_grande(a.first()).map(Valor::grande),
        "decimal" => |_, a| para_decimal(a.first()).map(Valor::decimal),
        _ => return None,
    })
}

/// É inteiro grande ou decimal?
pub(crate) fn eh_exato(v: &Valor) -> bool {
    matches!(v, Valor::Extra(e) if matches!(**e, Extra::Grande(_) | Extra::Decimal(_)))
}

fn grande_de(v: &Valor) -> Option<Grande> {
    match v {
        Valor::Extra(e) => match &**e {
            Extra::Grande(g) => Some(g.clone()),
            Extra::Decimal(d) => Some(d.truncar()),
            _ => None,
        },
        _ => None,
    }
}

/// `inteiro(x)` para inteiro grande e decimal: trunca, e para se não couber.
pub(crate) fn inteiro_de(v: &Valor) -> Resultado<Valor> {
    let g = grande_de(v).ok_or_else(|| ErroExec::new_tipo("número exato esperado"))?;
    g.para_i64()
        .map(Valor::Inteiro)
        .ok_or_else(gandr_vm::estouro)
}

/// `real(x)` para inteiro grande e decimal (o real mais próximo).
pub(crate) fn real_de(v: &Valor) -> Resultado<Valor> {
    match v {
        Valor::Extra(e) => match &**e {
            Extra::Grande(g) => Ok(Valor::Real(g.para_f64())),
            Extra::Decimal(d) => Ok(Valor::Real(d.para_f64())),
            _ => Err(ErroExec::new_tipo("número exato esperado")),
        },
        _ => Err(ErroExec::new_tipo("número exato esperado")),
    }
}

/// `absoluto(x)` para inteiro grande e decimal.
pub(crate) fn absoluto_de(v: &Valor) -> Resultado<Valor> {
    match v {
        Valor::Extra(e) => match &**e {
            Extra::Grande(g) => Ok(Valor::grande(g.absoluto())),
            Extra::Decimal(d) => Ok(Valor::decimal(d.absoluto())),
            _ => Err(ErroExec::new_tipo("número exato esperado")),
        },
        _ => Err(ErroExec::new_tipo("número exato esperado")),
    }
}

fn nao_converte(v: &Valor, tipo: &str) -> ErroExec {
    ErroExec::new_tipo(format!(
        "{tipo}() converte números e textos, mas recebeu {}",
        v.nome_tipo()
    ))
}

fn para_grande(v: Option<&Valor>) -> Resultado<Grande> {
    match v {
        None | Some(Valor::Nulo | Valor::Ausente) => {
            Err(ErroExec::novo("E3010", "inteiroGrande() de um valor nulo"))
        }
        Some(Valor::Inteiro(n)) => Ok(Grande::de_i64(*n)),
        Some(Valor::Real(x)) => {
            if !x.is_finite() {
                return Err(ErroExec::novo(
                    "E3003",
                    format!("{x} não vira inteiroGrande"),
                ));
            }
            // o texto do real sem a parte fracionária
            let t = format!("{:.0}", x.trunc());
            Ok(Grande::de_texto(&t).unwrap_or_else(Grande::zero))
        }
        Some(Valor::Texto(t)) => Grande::de_texto(t).ok_or_else(|| {
            ErroExec::novo(
                "E3003",
                format!("não dá para converter {:?} em inteiroGrande", &**t),
            )
            .sugerindo("o texto precisa ter só dígitos, com um sinal opcional na frente")
        }),
        Some(v) => grande_de(v).ok_or_else(|| nao_converte(v, "inteiroGrande")),
    }
}

fn para_decimal(v: Option<&Valor>) -> Resultado<Decimal> {
    match v {
        None | Some(Valor::Nulo | Valor::Ausente) => {
            Err(ErroExec::novo("E3010", "decimal() de um valor nulo"))
        }
        Some(Valor::Real(x)) => Decimal::de_f64(*x).map_err(|estourou| {
            if estourou {
                estouro_decimal()
            } else {
                ErroExec::novo("E3003", format!("{x} não vira decimal"))
            }
        }),
        Some(Valor::Texto(t)) => Decimal::de_texto(t).map_err(|estourou| {
            if estourou {
                estouro_decimal()
            } else {
                ErroExec::novo(
                    "E3003",
                    format!("não dá para converter {:?} em decimal", &**t),
                )
                .sugerindo("escreva o número com ponto ou vírgula: \"19.90\" ou \"19,90\"")
            }
        }),
        Some(v) => match v.como_decimal() {
            Some(r) => r,
            None => Err(nao_converte(v, "decimal")),
        },
    }
}
