//! Contas com `inteiroGrande` e `decimal` na VM. Os dois se misturam com
//! `inteiro` (que é promovido), mas não com `real`, para não perder a exatidão
//! sem ninguém ver.

use crate::extra::Extra;
use crate::grande::{Decimal, Grande};
use crate::valor::Valor;
use crate::{divisao_por_zero, ErroExec, Resultado};
use gandr_bytecode::Op;
use std::cmp::Ordering;
use std::rc::Rc;

/// Maior quantidade de dígitos que uma potência de `inteiroGrande` pode ter.
const MAX_DIGITOS_POTENCIA: u64 = 100_000;

impl Valor {
    pub fn grande(g: Grande) -> Valor {
        Valor::Extra(Rc::new(Extra::Grande(g)))
    }

    pub fn decimal(d: Decimal) -> Valor {
        Valor::Extra(Rc::new(Extra::Decimal(d)))
    }

    /// Inteiro ou inteiro grande, como inteiro grande.
    pub fn como_grande(&self) -> Option<Grande> {
        match self {
            Valor::Inteiro(n) => Some(Grande::de_i64(*n)),
            Valor::Extra(e) => match &**e {
                Extra::Grande(g) => Some(g.clone()),
                _ => None,
            },
            _ => None,
        }
    }

    /// Inteiro, inteiro grande ou decimal, como decimal (`Err` se estourar).
    pub fn como_decimal(&self) -> Option<Resultado<Decimal>> {
        match self {
            Valor::Inteiro(n) => Some(Ok(Decimal::de_i64(*n))),
            Valor::Extra(e) => match &**e {
                Extra::Grande(g) => Some(Decimal::de_grande(g).ok_or_else(estouro_decimal)),
                Extra::Decimal(d) => Some(Ok(d.clone())),
                _ => None,
            },
            _ => None,
        }
    }

    fn eh_decimal(&self) -> bool {
        matches!(self, Valor::Extra(e) if matches!(**e, Extra::Decimal(_)))
    }

    fn eh_grande(&self) -> bool {
        matches!(self, Valor::Extra(e) if matches!(**e, Extra::Grande(_)))
    }
}

pub fn estouro_decimal() -> ErroExec {
    ErroExec::novo("E3016", "estouro de decimal: o resultado passa de 28 dígitos")
        .explicando("um decimal guarda até 28 dígitos exatos; as casas depois da vírgula são arredondadas, mas a parte inteira não pode ser cortada")
        .sugerindo("para números inteiros maiores use inteiroGrande; para valores aproximados use real")
}

fn potencia_grande_demais() -> ErroExec {
    ErroExec::novo("E3017", "potência grande demais")
        .explicando(format!(
            "o resultado teria mais de {MAX_DIGITOS_POTENCIA} dígitos, o que levaria muito tempo e memória"
        ))
        .sugerindo("confira o expoente; para só ter uma ideia do tamanho use real")
}

fn expoente_negativo() -> ErroExec {
    ErroExec::novo("E3004", "expoente negativo em potência de inteiros")
        .explicando("2g ** -1 é 0,5, que não é inteiro")
        .sugerindo("use um decimal na base: decimal(2) ** -1")
}

/// Conta entre dois valores quando ao menos um é `inteiroGrande` ou
/// `decimal`; `None` nos demais casos.
pub fn aritmetica(op: Op, a: &Valor, b: &Valor) -> Option<Resultado<Valor>> {
    if a.eh_decimal() || b.eh_decimal() {
        let x = a.como_decimal()?;
        // o expoente de uma potência fica inteiro
        if op == Op::Pot {
            let Valor::Inteiro(e) = b else {
                return None;
            };
            return Some(x.and_then(|x| match x.pot(*e) {
                None => Err(divisao_por_zero()),
                Some(None) => Err(estouro_decimal()),
                Some(Some(r)) => Ok(Valor::decimal(r)),
            }));
        }
        let y = b.como_decimal()?;
        return Some(conta_decimal(op, x, y));
    }
    if a.eh_grande() || b.eh_grande() {
        let x = a.como_grande()?;
        let y = b.como_grande()?;
        return Some(conta_grande(op, &x, &y));
    }
    None
}

fn conta_decimal(op: Op, x: Resultado<Decimal>, y: Resultado<Decimal>) -> Resultado<Valor> {
    let (x, y) = (x?, y?);
    let r = match op {
        Op::Soma => x.soma(&y),
        Op::Sub => x.sub(&y),
        Op::Mul => x.mul(&y),
        Op::Div => match x.div(&y) {
            None => return Err(divisao_por_zero()),
            Some(r) => r,
        },
        Op::Resto => match x.resto(&y) {
            None => return Err(divisao_por_zero()),
            r => r,
        },
        _ => return Err(erro_tipo(op, "decimal")),
    };
    r.map(Valor::decimal).ok_or_else(estouro_decimal)
}

fn conta_grande(op: Op, x: &Grande, y: &Grande) -> Resultado<Valor> {
    Ok(Valor::grande(match op {
        Op::Soma => x.soma(y),
        Op::Sub => x.sub(y),
        Op::Mul => x.mul(y),
        // `/` entre inteiros dá real, como entre inteiros comuns
        Op::Div => {
            if y.eh_zero() {
                return Err(divisao_por_zero());
            }
            return Ok(Valor::Real(x.para_f64() / y.para_f64()));
        }
        Op::DivInt => x.div_resto(y).ok_or_else(divisao_por_zero)?.0,
        Op::Resto => x.div_resto(y).ok_or_else(divisao_por_zero)?.1,
        Op::Pot => {
            if y.negativo() {
                return Err(expoente_negativo());
            }
            let e = y.para_i64().unwrap_or(i64::MAX) as u64;
            let um = x.absoluto() == Grande::de_i64(1);
            if !x.eh_zero() && !um && (x.digitos() as u64).saturating_mul(e) > MAX_DIGITOS_POTENCIA
            {
                return Err(potencia_grande_demais());
            }
            x.pot(e)
        }
        _ => return Err(erro_tipo(op, "inteiroGrande")),
    }))
}

fn erro_tipo(op: Op, tipo: &str) -> ErroExec {
    let simbolo = match op {
        Op::DivInt => "\\",
        Op::BitE => "&",
        Op::BitOu => "|",
        Op::BitXou => "^",
        Op::DeslEsq => "<<",
        Op::DeslDir => ">>",
        _ => "?",
    };
    ErroExec::new_tipo(format!("o operador `{simbolo}` não funciona com {tipo}"))
}

/// `-x` para inteiro grande e decimal.
pub fn negar(v: &Valor) -> Option<Valor> {
    match v {
        Valor::Extra(e) => match &**e {
            Extra::Grande(g) => Some(Valor::grande(g.oposto())),
            Extra::Decimal(d) => Some(Valor::decimal(d.oposto())),
            _ => None,
        },
        _ => None,
    }
}

/// Ordem entre números exatos (e inteiros); `None` se nenhum for exato ou se
/// algum não for número exato.
pub fn comparar(a: &Valor, b: &Valor) -> Option<Ordering> {
    if a.eh_decimal() || b.eh_decimal() {
        let x = a.como_decimal()?.ok()?;
        let y = b.como_decimal()?.ok()?;
        return Some(x.cmp(&y));
    }
    if a.eh_grande() || b.eh_grande() {
        return Some(a.como_grande()?.cmp(&b.como_grande()?));
    }
    None
}

/// `somar(v)` quando algum elemento é inteiro grande ou decimal; `None` se
/// nenhum for.
pub fn somar(itens: &[Valor]) -> Option<Resultado<Valor>> {
    let exato = |v: &Valor| v.eh_grande() || v.eh_decimal();
    if !itens.iter().any(exato) {
        return None;
    }
    let mut total = Valor::Inteiro(0);
    for x in itens {
        total = match aritmetica(Op::Soma, &total, x).or_else(|| aritmetica(Op::Soma, x, &total)) {
            Some(Ok(v)) => v,
            Some(Err(e)) => return Some(Err(e)),
            None => {
                return Some(Err(ErroExec::new_tipo(format!(
                    "somar não mistura {} com números exatos",
                    x.nome_tipo()
                ))))
            }
        };
    }
    Some(Ok(total))
}
