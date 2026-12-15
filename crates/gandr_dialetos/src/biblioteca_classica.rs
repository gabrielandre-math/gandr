//! Funções embutidas comuns ao Calango, ao Mapler, ao Portugol IPT e ao
//! BIRL, traduzidas para a biblioteca padrão do Gandr.
//!
//! Os quatro dialetos têm poucas funções próprias e com nomes parecidos
//! (`raiz`, `potencia`, `abs`, `tamanho`, `maiusculo`...); a tabela aceita
//! as variações mais comuns de cada nome.

use crate::arvore::{Expr, Tipo};
use crate::emissor::{atomo, par, Emissor, E, P_ADD, P_ATOM};
use gandr_diagnosticos::Span;

fn aridade(em: &mut Emissor, n: &str, args: &[Expr], aceitas: &[usize], span: Span) -> bool {
    if aceitas.contains(&args.len()) {
        return true;
    }
    let esperado = aceitas
        .iter()
        .map(|a| a.to_string())
        .collect::<Vec<_>>()
        .join(" ou ");
    em.erro_pub(
        "E1504",
        format!(
            "`{n}` recebe {esperado} argumento(s), mas a chamada passa {}",
            args.len()
        ),
        span,
        "número de argumentos diferente",
    );
    false
}

/// Tradução de uma chamada a função embutida, ou `None` se o nome não é de
/// uma função conhecida.
pub fn chamada(em: &mut Emissor, n: &str, args: &[Expr], span: Span) -> Option<E> {
    let k = crate::lexico::chave(n);
    let aceitas: &[usize] = match k.as_str() {
        "pi" => &[0],
        "raiz" | "raizq" | "raizquadrada" | "abs" | "absoluto" | "arredondar" | "arredonda"
        | "tamanho" | "comprimento" | "compr" | "maiusculo" | "maiusculas" | "minusculo"
        | "minusculas" | "sen" | "seno" | "cos" | "cosseno" | "tan" | "tangente" | "truncar"
        | "inteiro" | "real" | "texto" => &[1],
        "potencia" | "pot" => &[2],
        "aleatorio" | "sorteia" => &[0, 1, 2],
        _ => return None,
    };
    if !aridade(em, n, args, aceitas, span) {
        return Some(atomo("nulo", Tipo::Desconhecido));
    }
    let a: Vec<E> = args.iter().map(|x| em.expr(x)).collect();
    let mat = |em: &mut Emissor, f: &str, x: &E| {
        em.importar("matemática");
        atomo(format!("matemática.{f}({})", x.s), Tipo::Real)
    };
    let r = match k.as_str() {
        "pi" => {
            em.importar("matemática");
            atomo("matemática.pi", Tipo::Real)
        }
        "raiz" | "raizq" | "raizquadrada" => atomo(format!("raiz({})", a[0].s), Tipo::Real),
        // o resultado é real, como nos dialetos originais
        "potencia" | "pot" => atomo(format!("potência({}, {})", a[0].s, a[1].s), Tipo::Real),
        "abs" | "absoluto" => atomo(format!("absoluto({})", a[0].s), a[0].t.clone()),
        "arredondar" | "arredonda" => atomo(format!("arredondar({})", a[0].s), Tipo::Real),
        "truncar" | "inteiro" => {
            if a[0].t == Tipo::Inteiro {
                a[0].clone()
            } else {
                atomo(format!("inteiro({})", a[0].s), Tipo::Inteiro)
            }
        }
        "real" => atomo(format!("real({})", a[0].s), Tipo::Real),
        "texto" => atomo(format!("texto({})", a[0].s), Tipo::Texto),
        "tamanho" | "comprimento" | "compr" => atomo(format!("tamanho({})", a[0].s), Tipo::Inteiro),
        "maiusculo" | "maiusculas" => {
            atomo(format!("{}.maiúsculo()", par(&a[0], P_ATOM)), Tipo::Texto)
        }
        "minusculo" | "minusculas" => {
            atomo(format!("{}.minúsculo()", par(&a[0], P_ATOM)), Tipo::Texto)
        }
        "sen" | "seno" => mat(em, "seno", &a[0]),
        "cos" | "cosseno" => mat(em, "cosseno", &a[0]),
        "tan" | "tangente" => mat(em, "tangente", &a[0]),
        "aleatorio" | "sorteia" => {
            em.importar("aleatório");
            match a.len() {
                0 => atomo("aleatório.real()", Tipo::Real),
                1 => atomo(
                    format!("aleatório.inteiro(0, {} - 1)", par(&a[0], P_ADD)),
                    Tipo::Inteiro,
                ),
                _ => atomo(
                    format!("aleatório.inteiro({}, {})", a[0].s, a[1].s),
                    Tipo::Inteiro,
                ),
            }
        }
        _ => return None,
    };
    Some(r)
}
