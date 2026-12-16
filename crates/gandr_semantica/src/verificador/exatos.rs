//! Tipos numéricos exatos: `inteiroGrande` (com o apelido `longo`) e
//! `decimal`. Os dois aceitam `inteiro` (que é promovido sozinho), mas não se
//! misturam com `real`: o real é aproximado e a mistura perderia a exatidão
//! sem ninguém ver.

use super::*;

pub(super) fn eh_exato(t: &Tipo) -> bool {
    matches!(t, Tipo::Grande | Tipo::Decimal)
}

/// Inteiro, inteiro grande ou decimal: os tipos que se misturam numa conta exata.
fn parceiro(t: &Tipo) -> bool {
    matches!(t, Tipo::Inteiro | Tipo::Grande | Tipo::Decimal) || t.eh_aberto()
}

/// `==`, `<` etc. entre números exatos e inteiros.
pub(super) fn comparaveis(a: &Tipo, b: &Tipo) -> bool {
    (eh_exato(a) || eh_exato(b)) && parceiro(a) && parceiro(b)
}

/// Tipo de `a op b` quando um dos lados é exato: `None` se nenhum for,
/// `Some(None)` se a conta não existir.
pub(super) fn tipo_conta(op: OpBin, a: &Tipo, b: &Tipo) -> Option<Option<Tipo>> {
    if !(eh_exato(a) || eh_exato(b)) || op == OpBin::Coalescencia {
        return None;
    }
    if !(parceiro(a) && parceiro(b)) {
        return Some(None);
    }
    let decimal = *a == Tipo::Decimal || *b == Tipo::Decimal;
    let exato = if decimal { Tipo::Decimal } else { Tipo::Grande };
    Some(match op {
        OpBin::Soma | OpBin::Sub | OpBin::Mul | OpBin::Resto => Some(exato),
        // `/` entre inteiros (grandes ou não) é a divisão inteira; com decimal, decimal
        OpBin::Div => Some(exato),
        OpBin::DivInt if !decimal => Some(Tipo::Grande),
        // o expoente de um decimal é um inteiro comum
        OpBin::Pot if !decimal || *b == Tipo::Inteiro || b.eh_aberto() => Some(exato),
        _ => None,
    })
}

/// Explicação para a comparação de um número exato com um real.
pub(super) fn explicar_comparacao(d: Diagnostico, a: &Tipo, b: &Tipo) -> Diagnostico {
    let exato = if eh_exato(a) { a } else { b };
    if !eh_exato(exato) || !(*a == Tipo::Real || *b == Tipo::Real) {
        return d;
    }
    d.explicando(format!(
        "{exato} é exato e real é aproximado, então o Gandr não compara os dois sem uma conversão à vista"
    ))
    .sugerindo(format!(
        "converta um dos lados: {}(x) ou real(x)",
        if *exato == Tipo::Decimal { "decimal" } else { "inteiroGrande" }
    ))
}

impl Verificador<'_> {
    /// Explicação para uma conta que mistura número exato com outra coisa.
    pub(super) fn explicar_conta_exata(
        &self,
        d: Diagnostico,
        op: OpBin,
        a: &Tipo,
        b: &Tipo,
    ) -> Diagnostico {
        if !(eh_exato(a) || eh_exato(b)) {
            return d;
        }
        let exato = if eh_exato(a) { a } else { b };
        if *a == Tipo::Real || *b == Tipo::Real {
            return d
                .explicando(format!(
                    "{exato} é exato e real é aproximado; misturar os dois perderia a exatidão sem aviso"
                ))
                .sugerindo(format!(
                    "converta um dos lados: {}(x) ou real(x)",
                    if *exato == Tipo::Decimal { "decimal" } else { "inteiroGrande" }
                ));
        }
        match op {
            OpBin::DivInt => {
                d.explicando("`\\` é a forma antiga da divisão inteira; com decimais use `/`")
            }
            OpBin::Pot => d.explicando("o expoente de um decimal precisa ser um inteiro"),
            OpBin::BitE | OpBin::BitOu | OpBin::BitXou | OpBin::DeslEsq | OpBin::DeslDir => {
                d.explicando("os operadores de bits funcionam só com inteiros de 64 bits")
            }
            _ => d,
        }
    }
}
