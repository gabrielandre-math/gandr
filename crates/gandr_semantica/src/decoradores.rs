//! Argumentos dos decoradores de ensino `@complexidade` e `@limiteTempo`,
//! lidos pelo verificador (que confere) e pelo `gandr testar` (que aplica o
//! limite de tempo).

use gandr_sintaxe::ast::{Decorador, ExprK};
use std::time::Duration;

/// A notação de `@complexidade("O(n log n)")`: `O(...)`, `Θ(...)` ou `Ω(...)`
/// com os parênteses equilibrados e algo dentro.
pub fn complexidade(d: &Decorador) -> Option<String> {
    let [a] = d.args.as_slice() else {
        return None;
    };
    let ExprK::Texto(t) = &a.valor.tipo else {
        return None;
    };
    let t = t.trim();
    let dentro = ["O(", "Θ(", "Ω("]
        .iter()
        .find_map(|p| t.strip_prefix(p))?
        .strip_suffix(')')?;
    if dentro.trim().is_empty() {
        return None;
    }
    let mut abertos = 0i32;
    for c in dentro.chars() {
        match c {
            '(' => abertos += 1,
            ')' => {
                abertos -= 1;
                if abertos < 0 {
                    return None;
                }
            }
            '"' | '\n' => return None,
            _ => {}
        }
    }
    (abertos == 0).then(|| t.to_string())
}

/// O limite de `@limiteTempo`: um texto com unidade (`"2s"`, `"1,5s"`,
/// `"500ms"`) ou um número de segundos (`2`, `0.5`). Precisa ser positivo.
pub fn limite_de_tempo(d: &Decorador) -> Option<Duration> {
    let [a] = d.args.as_slice() else {
        return None;
    };
    let segundos = match &a.valor.tipo {
        ExprK::Inteiro(n) => *n as f64,
        ExprK::Real(r) => *r,
        ExprK::Texto(t) => {
            let t = t.trim().replace(',', ".");
            if let Some(ms) = t.strip_suffix("ms") {
                ms.trim().parse::<f64>().ok()? / 1000.0
            } else {
                t.strip_suffix('s')?.trim().parse::<f64>().ok()?
            }
        }
        _ => return None,
    };
    (segundos.is_finite() && segundos > 0.0 && segundos < 1.0e9)
        .then(|| Duration::from_secs_f64(segundos))
}

/// Duração para mostrar: `500 ms` abaixo de um segundo, `2 s` e `1,5 s` acima.
pub fn mostrar_duracao(d: Duration) -> String {
    if d < Duration::from_secs(1) {
        return format!("{} ms", d.as_millis().max(1));
    }
    let s = format!("{:.3}", d.as_secs_f64());
    let s = s.trim_end_matches('0').trim_end_matches('.');
    format!("{} s", s.replace('.', ","))
}
