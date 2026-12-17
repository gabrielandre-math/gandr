//! Conversões e limites dos tipos com tamanho (`int`, `long`, `short`,
//! `byte`, `sbyte`, `ushort`, `uint`, `float` e `double`).
//!
//! `byte(x)` converte como `inteiro(x)` e `float(x)` como `real(x)`; depois
//! confere a faixa do C# e para com o erro E3026 em vez de dar a volta, como
//! o C# num bloco `checked` (ou o `Convert.ToByte`).

use gandr_diagnosticos::numeros::{estouro_inteiro, estouro_real, Largura};
use gandr_vm::{ErroExec, FnNativa, Resultado, Valor, Vm};

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "int" => |vm, a| converter(Largura::Int, vm, a),
        "long" => |vm, a| converter(Largura::Long, vm, a),
        "short" => |vm, a| converter(Largura::Short, vm, a),
        "byte" => |vm, a| converter(Largura::Byte, vm, a),
        "sbyte" => |vm, a| converter(Largura::SByte, vm, a),
        "ushort" => |vm, a| converter(Largura::UShort, vm, a),
        "uint" => |vm, a| converter(Largura::UInt, vm, a),
        "float" => |vm, a| converter(Largura::Float, vm, a),
        "double" => |vm, a| converter(Largura::Double, vm, a),
        _ => match nome {
            "int.maximo" => |_, _| limite_valor(Largura::Int, true),
            "int.minimo" => |_, _| limite_valor(Largura::Int, false),
            "long.maximo" => |_, _| limite_valor(Largura::Long, true),
            "long.minimo" => |_, _| limite_valor(Largura::Long, false),
            "short.maximo" => |_, _| limite_valor(Largura::Short, true),
            "short.minimo" => |_, _| limite_valor(Largura::Short, false),
            "byte.maximo" => |_, _| limite_valor(Largura::Byte, true),
            "byte.minimo" => |_, _| limite_valor(Largura::Byte, false),
            "sbyte.maximo" => |_, _| limite_valor(Largura::SByte, true),
            "sbyte.minimo" => |_, _| limite_valor(Largura::SByte, false),
            "ushort.maximo" => |_, _| limite_valor(Largura::UShort, true),
            "ushort.minimo" => |_, _| limite_valor(Largura::UShort, false),
            "uint.maximo" => |_, _| limite_valor(Largura::UInt, true),
            "uint.minimo" => |_, _| limite_valor(Largura::UInt, false),
            "float.maximo" => |_, _| limite_valor(Largura::Float, true),
            "float.minimo" => |_, _| limite_valor(Largura::Float, false),
            "double.maximo" => |_, _| limite_valor(Largura::Double, true),
            "double.minimo" => |_, _| limite_valor(Largura::Double, false),
            _ => return None,
        },
    })
}

/// O maior ou o menor valor do tipo, como `int.MaxValue` do C#.
pub fn limite(l: Largura, maximo: bool) -> Option<Valor> {
    Some(match l {
        Largura::Long => Valor::Inteiro(if maximo { i64::MAX } else { i64::MIN }),
        Largura::Float => Valor::Real(if maximo {
            f32::MAX as f64
        } else {
            f32::MIN as f64
        }),
        Largura::Double => Valor::Real(if maximo { f64::MAX } else { f64::MIN }),
        _ => {
            let (a, b) = l.faixa()?;
            Valor::Inteiro(if maximo { b } else { a })
        }
    })
}

fn limite_valor(l: Largura, maximo: bool) -> Resultado<Valor> {
    Ok(limite(l, maximo).unwrap_or(Valor::Nulo))
}

fn converter(l: Largura, vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let base = if l.eh_real() { "real" } else { "inteiro" };
    let f = crate::nativa(base).expect("conversão básica existe");
    let v = f(vm, a)?;
    match &v {
        Valor::Inteiro(n) if !l.cabe_inteiro(*n) => {
            let (m, ex, su) = estouro_inteiro(l, *n);
            Err(ErroExec::novo("E3026", m).explicando(ex).sugerindo(su))
        }
        Valor::Real(x) if !l.cabe_real(*x) => {
            let (m, ex, su) = estouro_real(*x);
            Err(ErroExec::novo("E3026", m).explicando(ex).sugerindo(su))
        }
        _ => Ok(v),
    }
}
