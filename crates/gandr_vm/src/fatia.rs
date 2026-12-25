//! Fatias: `v[i:j]`, `v[i:j:k]`, `v[:j]`, `v[i:]`, com posições negativas
//! (contadas a partir do fim) e passo negativo (de trás para a frente), para
//! vetores, textos e tuplas. As regras são as do Python: posições fora da faixa
//! são ajustadas ao começo ou ao fim, e uma faixa vazia dá uma coleção vazia.

use crate::valor::Valor;
use crate::{ErroExec, Resultado};

/// Posições escolhidas por uma fatia numa coleção de `n` elementos.
pub fn posicoes(
    n: usize,
    inicio: Option<i64>,
    fim: Option<i64>,
    passo: Option<i64>,
) -> Resultado<Vec<usize>> {
    let passo = passo.unwrap_or(1);
    if passo == 0 {
        return Err(ErroExec::novo("E3006", "passo zero na fatia")
            .explicando("com passo 0 a fatia nunca andaria; o passo diz de quantas em quantas posições pular")
            .sugerindo("use 1 para seguir em frente ou -1 para ir de trás para a frente"));
    }
    let n = n as i64;
    // ajusta uma posição: negativas contam do fim; depois limita à faixa
    let ajustar = |p: i64, baixo: i64, alto: i64| -> i64 {
        let p = if p < 0 { p.saturating_add(n) } else { p };
        p.clamp(baixo, alto)
    };
    let mut saida = Vec::new();
    if passo > 0 {
        let i = inicio.map_or(0, |p| ajustar(p, 0, n));
        let j = fim.map_or(n, |p| ajustar(p, 0, n));
        let mut k = i;
        while k < j {
            saida.push(k as usize);
            k = match k.checked_add(passo) {
                Some(x) => x,
                None => break,
            };
        }
    } else {
        let i = inicio.map_or(n - 1, |p| ajustar(p, -1, n - 1));
        let j = fim.map_or(-1, |p| ajustar(p, -1, n - 1));
        let mut k = i;
        while k > j {
            saida.push(k as usize);
            k = match k.checked_add(passo) {
                Some(x) => x,
                None => break,
            };
        }
    }
    Ok(saida)
}

fn limite(v: &Valor, o_que: &str) -> Resultado<Option<i64>> {
    match v {
        Valor::Nulo | Valor::Ausente => Ok(None),
        Valor::Inteiro(n) => Ok(Some(*n)),
        outro => Err(ErroExec::new_tipo(format!(
            "o {o_que} da fatia precisa ser inteiro, mas é {}",
            outro.nome_tipo()
        ))),
    }
}

/// As posições que a fatia lê: nenhuma quando ela não pode ser feita.
pub fn lidas(colecao: &Valor, inicio: &Valor, fim: &Valor, passo: &Valor) -> Vec<usize> {
    let n = match colecao {
        Valor::Vetor(v) => v.borrow().len(),
        Valor::Texto(t) => t.chars().count(),
        _ => 0,
    };
    let (Ok(i), Ok(j), Ok(k)) = (
        limite(inicio, "inicio"),
        limite(fim, "fim"),
        limite(passo, "passo"),
    ) else {
        return Vec::new();
    };
    posicoes(n, i, j, k).unwrap_or_default()
}

/// `colecao[inicio:fim:passo]`; limites ausentes chegam como nulo.
pub fn fatiar(colecao: &Valor, inicio: &Valor, fim: &Valor, passo: &Valor) -> Resultado<Valor> {
    let (i, j, k) = (
        limite(inicio, "inicio")?,
        limite(fim, "fim")?,
        limite(passo, "passo")?,
    );
    match colecao {
        Valor::Vetor(v) => {
            let v = v.borrow();
            let pos = posicoes(v.len(), i, j, k)?;
            Ok(Valor::vetor(
                pos.into_iter().map(|p| v[p].clone()).collect(),
            ))
        }
        Valor::Tupla(t) => {
            let pos = posicoes(t.len(), i, j, k)?;
            Ok(Valor::tupla(
                pos.into_iter().map(|p| t[p].clone()).collect(),
            ))
        }
        Valor::Texto(t) => {
            let chars: Vec<char> = t.chars().collect();
            let pos = posicoes(chars.len(), i, j, k)?;
            Ok(Valor::texto(
                &pos.into_iter().map(|p| chars[p]).collect::<String>(),
            ))
        }
        Valor::Nulo => Err(ErroExec::novo("E3010", "fatia de um valor nulo")),
        outro => Err(ErroExec::new_tipo(format!(
            "{} não pode ser fatiado com [i:j]",
            outro.nome_tipo()
        ))),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn p(n: usize, i: Option<i64>, j: Option<i64>, k: Option<i64>) -> Vec<usize> {
        posicoes(n, i, j, k).unwrap()
    }

    #[test]
    fn como_no_python() {
        assert_eq!(p(5, Some(1), Some(3), None), vec![1, 2]);
        assert_eq!(p(5, None, Some(2), None), vec![0, 1]);
        assert_eq!(p(5, Some(-2), None, None), vec![3, 4]);
        assert_eq!(p(5, None, None, Some(-1)), vec![4, 3, 2, 1, 0]);
        assert_eq!(p(5, None, None, Some(2)), vec![0, 2, 4]);
        assert_eq!(p(5, Some(3), Some(0), Some(-1)), vec![3, 2, 1]);
        assert_eq!(p(5, Some(-1), Some(-6), Some(-2)), vec![4, 2, 0]);
        assert_eq!(p(5, Some(10), Some(20), None), Vec::<usize>::new());
        assert_eq!(p(5, Some(-100), Some(100), None), vec![0, 1, 2, 3, 4]);
        assert_eq!(p(0, None, None, Some(-1)), Vec::<usize>::new());
        assert!(posicoes(3, None, None, Some(0)).is_err());
    }
}
