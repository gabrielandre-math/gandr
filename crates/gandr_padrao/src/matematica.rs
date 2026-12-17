//! O resto do módulo `matemática`: combinatória, geometria analítica, vetores
//! e matrizes (como vetores de números) e frações exatas.

use crate::nativos::{com, como, valor, FracaoV};
use crate::{arg, eh_primo, int, invalida, real, tipo_errado, v_texto, vetor};
use gandr_semantica::Receptor;
use gandr_vm::{estouro, exibir_real, ErroExec, FnNativa, Resultado, Valor};

/// Os números de um ponto ou vetor (vetor ou tupla de inteiros e reais).
fn numeros(v: &Valor, o_que: &str) -> Resultado<Vec<f64>> {
    let itens: Vec<Valor> = match v {
        Valor::Vetor(x) => x.borrow().to_vec(),
        Valor::Tupla(t) => t.to_vec(),
        v => {
            return Err(tipo_errado(
                &format!("{o_que} precisa ser um vetor de números"),
                v,
            ))
        }
    };
    itens
        .iter()
        .map(|x| match x {
            Valor::Inteiro(n) => Ok(*n as f64),
            Valor::Real(r) => Ok(*r),
            v => Err(tipo_errado(&format!("{o_que} precisa ter só números"), v)),
        })
        .collect()
}

fn pontos(a: &[Valor], i: usize, o_que: &str) -> Resultado<Vec<f64>> {
    numeros(a.get(i).unwrap_or(&Valor::Nulo), o_que)
}

fn mesma_dimensao(p: &[f64], q: &[f64]) -> Resultado<()> {
    if p.len() != q.len() {
        return Err(invalida(format!(
            "os vetores têm tamanhos diferentes ({} e {})",
            p.len(),
            q.len()
        ))
        .sugerindo("as operações entre vetores pedem a mesma quantidade de coordenadas"));
    }
    Ok(())
}

fn v_reais(v: Vec<f64>) -> Valor {
    Valor::vetor(v.into_iter().map(Valor::Real).collect())
}

fn matriz(a: &[Valor], i: usize) -> Resultado<Vec<Vec<f64>>> {
    let linhas = vetor(a, i)?.borrow().clone();
    let m: Vec<Vec<f64>> = linhas
        .iter()
        .map(|l| numeros(l, "cada linha da matriz"))
        .collect::<Resultado<_>>()?;
    if let Some(p) = m.first() {
        if m.iter().any(|l| l.len() != p.len()) {
            return Err(invalida("as linhas da matriz têm tamanhos diferentes"));
        }
    }
    Ok(m)
}

fn v_matriz(m: Vec<Vec<f64>>) -> Valor {
    Valor::vetor(m.into_iter().map(v_reais).collect())
}

fn quadrada(m: &[Vec<f64>], o_que: &str) -> Resultado<()> {
    if m.iter().any(|l| l.len() != m.len()) {
        return Err(invalida(format!(
            "{o_que} só existe para matrizes quadradas (mesmo número de linhas e colunas)"
        )));
    }
    Ok(())
}

/// Eliminação de Gauss com pivoteamento parcial: devolve o determinante e,
/// se pedido, a inversa.
fn gauss(m: &[Vec<f64>], inverter: bool) -> (f64, Option<Vec<Vec<f64>>>) {
    let n = m.len();
    let mut a: Vec<Vec<f64>> = m.to_vec();
    let mut inv: Vec<Vec<f64>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
        .collect();
    let mut det = 1.0;
    for c in 0..n {
        let p = (c..n)
            .max_by(|&x, &y| a[x][c].abs().total_cmp(&a[y][c].abs()))
            .unwrap();
        if a[p][c].abs() < 1e-12 {
            return (0.0, None);
        }
        if p != c {
            a.swap(p, c);
            inv.swap(p, c);
            det = -det;
        }
        let piv = a[c][c];
        det *= piv;
        for j in 0..n {
            a[c][j] /= piv;
            inv[c][j] /= piv;
        }
        for i in 0..n {
            if i != c {
                let f = a[i][c];
                if f != 0.0 {
                    for j in 0..n {
                        a[i][j] -= f * a[c][j];
                        inv[i][j] -= f * inv[c][j];
                    }
                }
            }
        }
    }
    // tira o "-0" e o ruído de arredondamento perto de inteiros
    let limpo = |x: f64| {
        let r = x.round();
        if (x - r).abs() < 1e-9 {
            r + 0.0
        } else {
            x
        }
    };
    let inv = inverter.then(|| {
        inv.into_iter()
            .map(|l| l.into_iter().map(limpo).collect())
            .collect()
    });
    (limpo(det), inv)
}

fn binomial(n: i64, k: i64) -> Resultado<i64> {
    if n < 0 || k < 0 {
        return Err(invalida(format!(
            "combinação({n}, {k}): os números não podem ser negativos"
        )));
    }
    if k > n {
        return Ok(0);
    }
    let k = k.min(n - k);
    let mut r: i128 = 1;
    for i in 0..k {
        r = r * (n - i) as i128 / (i + 1) as i128;
        if r > i64::MAX as i128 {
            return Err(estouro());
        }
    }
    Ok(r as i64)
}

fn arranjo(n: i64, k: i64) -> Resultado<i64> {
    if n < 0 || k < 0 {
        return Err(invalida(format!(
            "arranjo({n}, {k}): os números não podem ser negativos"
        )));
    }
    if k > n {
        return Ok(0);
    }
    let mut r: i64 = 1;
    for i in 0..k {
        r = r.checked_mul(n - i).ok_or_else(estouro)?;
    }
    Ok(r)
}

fn combinacoes(
    itens: &[Valor],
    k: usize,
    desde: usize,
    atual: &mut Vec<Valor>,
    saida: &mut Vec<Valor>,
) {
    if atual.len() == k {
        saida.push(Valor::vetor(atual.clone()));
        return;
    }
    for i in desde..itens.len() {
        if itens.len() - i < k - atual.len() {
            break;
        }
        atual.push(itens[i].clone());
        combinacoes(itens, k, i + 1, atual, saida);
        atual.pop();
    }
}

fn permutacoes(itens: &mut Vec<Valor>, k: usize, saida: &mut Vec<Valor>) {
    if k == itens.len() {
        saida.push(Valor::vetor(itens.clone()));
        return;
    }
    for i in k..itens.len() {
        // mantém a ordem lexicográfica das posições: gira em vez de trocar
        itens[k..=i].rotate_right(1);
        permutacoes(itens, k + 1, saida);
        itens[k..=i].rotate_left(1);
    }
}

const LIMITE_LISTAS: usize = 1_000_000;

// ----- frações ---------------------------------------------------------------------

fn mdc(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn fracao(num: i128, den: i128) -> Resultado<FracaoV> {
    if den == 0 {
        return Err(ErroExec::novo("E3002", "fração com denominador zero")
            .sugerindo("o denominador de uma fração não pode ser 0"));
    }
    let g = mdc(num, den).max(1);
    let (mut n, mut d) = (num / g, den / g);
    if d < 0 {
        n = -n;
        d = -d;
    }
    match (i64::try_from(n), i64::try_from(d)) {
        (Ok(num), Ok(den)) => Ok(FracaoV { num, den }),
        _ => Err(estouro()),
    }
}

/// Aproxima um real por uma fração (frações contínuas, denominador até 10^9).
fn fracao_de_real(x: f64) -> Resultado<FracaoV> {
    if !x.is_finite() {
        return Err(invalida(format!(
            "não dá para escrever {} como fração",
            exibir_real(x)
        )));
    }
    let (mut h0, mut h1, mut k0, mut k1) = (0i128, 1i128, 1i128, 0i128);
    let mut r = x;
    for _ in 0..64 {
        let a = r.floor();
        if a.abs() > 1e15 {
            break;
        }
        let a = a as i128;
        let (h2, k2) = (a * h1 + h0, a * k1 + k0);
        if k2 > 1_000_000_000 {
            break;
        }
        (h0, h1, k0, k1) = (h1, h2, k1, k2);
        let resto = r - a as f64;
        if resto.abs() < 1e-12 || ((h1 as f64 / k1 as f64) - x).abs() < 1e-12 {
            break;
        }
        r = 1.0 / resto;
    }
    fracao(h1, k1)
}

/// A fração em `a[i]`: uma fração ou um inteiro.
fn fracao_arg(a: &[Valor], i: usize) -> Resultado<FracaoV> {
    match a.get(i) {
        Some(Valor::Inteiro(n)) => Ok(FracaoV { num: *n, den: 1 }),
        Some(v) => match como::<FracaoV>(v) {
            Some(f) => Ok(*f),
            None => Err(tipo_errado("esperava uma fração ou um inteiro", v)),
        },
        None => Err(ErroExec::new_tipo("faltou uma fração")),
    }
}

/// Uma operação entre frações: (n1, d1, n2, d2) dá (n, d).
type OperacaoFracao = fn(i128, i128, i128, i128) -> Resultado<(i128, i128)>;

fn operar(a: &[Valor], f: OperacaoFracao) -> Resultado<Valor> {
    let (x, y) = (fracao_arg(a, 0)?, fracao_arg(a, 1)?);
    let (n, d) = f(x.num as i128, x.den as i128, y.num as i128, y.den as i128)?;
    fracao(n, d).map(valor)
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "matemática.combinação" => |_, a| binomial(int(a, 0)?, int(a, 1)?).map(Valor::Inteiro),
        "matemática.arranjo" => |_, a| arranjo(int(a, 0)?, int(a, 1)?).map(Valor::Inteiro),
        "matemática.permutação" => |_, a| {
            let n = int(a, 0)?;
            arranjo(n, n).map(Valor::Inteiro)
        },
        "matemática.combinações" => |_, a| {
            let itens = vetor(a, 0)?.borrow().clone();
            let k = int(a, 1)?;
            if k < 0 {
                return Err(invalida(format!(
                    "combinações de {k} elementos: o tamanho não pode ser negativo"
                )));
            }
            let total = binomial(itens.len() as i64, k).unwrap_or(i64::MAX);
            if total as u64 > LIMITE_LISTAS as u64 {
                return Err(invalida(format!(
                    "seriam {total} combinações; o limite é {LIMITE_LISTAS}"
                )));
            }
            let mut saida = Vec::new();
            combinacoes(&itens, k as usize, 0, &mut Vec::new(), &mut saida);
            Ok(Valor::vetor(saida))
        },
        "matemática.permutações" => |_, a| {
            let mut itens = vetor(a, 0)?.borrow().to_vec();
            if itens.len() > 9 {
                return Err(invalida(format!(
                    "um vetor com {} elementos tem permutações demais para listar (o limite é 9 elementos)",
                    itens.len()
                ))
                .sugerindo("use matemática.permutação(n) para só contar"));
            }
            let mut saida = Vec::new();
            permutacoes(&mut itens, 0, &mut saida);
            Ok(Valor::vetor(saida))
        },
        "matemática.fibonacci" => |_, a| {
            let n = int(a, 0)?;
            if n < 0 {
                return Err(invalida(format!(
                    "fibonacci({n}): a posição não pode ser negativa"
                )));
            }
            let (mut x, mut y) = (0i64, 1i64);
            for _ in 0..n {
                (x, y) = (y, x.checked_add(y).ok_or_else(estouro)?);
            }
            Ok(Valor::Inteiro(x))
        },
        "matemática.éPrimo" => |_, a| Ok(Valor::Logico(eh_primo(int(a, 0)?))),
        "matemática.primos" => |_, a| {
            let n = int(a, 0)?;
            if n > 10_000_000 {
                return Err(invalida(format!("primos até {n}: o limite é 10.000.000")));
            }
            let n = n.max(0) as usize;
            // crivo de Eratóstenes
            let mut composto = vec![false; n + 1];
            let mut r = Vec::new();
            for i in 2..=n {
                if !composto[i] {
                    r.push(Valor::Inteiro(i as i64));
                    let mut j = i * i;
                    while j <= n {
                        composto[j] = true;
                        j += i;
                    }
                }
            }
            Ok(Valor::vetor(r))
        },
        "matemática.bhaskara" => |_, a| {
            let (x, y, z) = (real(a, 0)?, real(a, 1)?, real(a, 2)?);
            if x == 0.0 {
                return Err(
                    invalida("bhaskara com a = 0: a equação não é do segundo grau")
                        .sugerindo("para bx + c = 0, a raiz é -c / b"),
                );
            }
            let delta = y * y - 4.0 * x * z;
            Ok(v_reais(if delta < 0.0 {
                Vec::new()
            } else if delta == 0.0 {
                vec![-y / (2.0 * x) + 0.0]
            } else {
                let r = delta.sqrt();
                let mut v = vec![(-y - r) / (2.0 * x), (-y + r) / (2.0 * x)];
                v.sort_by(f64::total_cmp);
                v
            }))
        },
        "matemática.hipotenusa" => |_, a| Ok(Valor::Real(real(a, 0)?.hypot(real(a, 1)?))),
        "matemática.distância" => |_, a| {
            let (p, q) = (pontos(a, 0, "o ponto")?, pontos(a, 1, "o ponto")?);
            mesma_dimensao(&p, &q)?;
            Ok(Valor::Real(
                p.iter()
                    .zip(&q)
                    .map(|(x, y)| (x - y) * (x - y))
                    .sum::<f64>()
                    .sqrt(),
            ))
        },
        "matemática.pontoMédio" => |_, a| {
            let (p, q) = (pontos(a, 0, "o ponto")?, pontos(a, 1, "o ponto")?);
            mesma_dimensao(&p, &q)?;
            Ok(v_reais(
                p.iter().zip(&q).map(|(x, y)| (x + y) / 2.0).collect(),
            ))
        },
        "matemática.inclinação" => |_, a| {
            let (p, q) = (pontos(a, 0, "o ponto")?, pontos(a, 1, "o ponto")?);
            if p.len() != 2 || q.len() != 2 {
                return Err(invalida(
                    "a inclinação é calculada entre pontos do plano: [x, y]",
                ));
            }
            if p[0] == q[0] {
                return Err(invalida(
                    "os dois pontos estão na mesma vertical: a reta não tem inclinação",
                ));
            }
            Ok(Valor::Real((q[1] - p[1]) / (q[0] - p[0])))
        },
        "matemática.áreaPolígono" => |_, a| {
            let vs = vetor(a, 0)?.borrow().clone();
            let ps: Vec<Vec<f64>> = vs
                .iter()
                .map(|p| numeros(p, "cada vértice"))
                .collect::<Resultado<_>>()?;
            if ps.len() < 3 || ps.iter().any(|p| p.len() != 2) {
                return Err(invalida(
                    "o polígono precisa de pelo menos 3 vértices [x, y]",
                ));
            }
            // fórmula do cadarço
            let mut s = 0.0;
            for i in 0..ps.len() {
                let (p, q) = (&ps[i], &ps[(i + 1) % ps.len()]);
                s += p[0] * q[1] - q[0] * p[1];
            }
            Ok(Valor::Real(s.abs() / 2.0))
        },
        "matemática.produtoEscalar" => |_, a| {
            let (p, q) = (pontos(a, 0, "o vetor")?, pontos(a, 1, "o vetor")?);
            mesma_dimensao(&p, &q)?;
            Ok(Valor::Real(p.iter().zip(&q).map(|(x, y)| x * y).sum()))
        },
        "matemática.produtoVetorial" => |_, a| {
            let (p, q) = (pontos(a, 0, "o vetor")?, pontos(a, 1, "o vetor")?);
            if p.len() != 3 || q.len() != 3 {
                return Err(invalida(
                    "o produto vetorial é definido para vetores de 3 coordenadas",
                ));
            }
            Ok(v_reais(vec![
                p[1] * q[2] - p[2] * q[1],
                p[2] * q[0] - p[0] * q[2],
                p[0] * q[1] - p[1] * q[0],
            ]))
        },
        "matemática.norma" => |_, a| {
            Ok(Valor::Real(
                pontos(a, 0, "o vetor")?
                    .iter()
                    .map(|x| x * x)
                    .sum::<f64>()
                    .sqrt(),
            ))
        },
        "matemática.normalizar" => |_, a| {
            let p = pontos(a, 0, "o vetor")?;
            let n = p.iter().map(|x| x * x).sum::<f64>().sqrt();
            if n == 0.0 {
                return Err(invalida("o vetor nulo não tem direção para normalizar"));
            }
            Ok(v_reais(p.iter().map(|x| x / n).collect()))
        },
        "matemática.somarVetores" => |_, a| {
            let (p, q) = (pontos(a, 0, "o vetor")?, pontos(a, 1, "o vetor")?);
            mesma_dimensao(&p, &q)?;
            Ok(v_reais(p.iter().zip(&q).map(|(x, y)| x + y).collect()))
        },
        "matemática.subtrairVetores" => |_, a| {
            let (p, q) = (pontos(a, 0, "o vetor")?, pontos(a, 1, "o vetor")?);
            mesma_dimensao(&p, &q)?;
            Ok(v_reais(p.iter().zip(&q).map(|(x, y)| x - y).collect()))
        },
        "matemática.multiplicarVetor" => |_, a| {
            let k = real(a, 1)?;
            Ok(v_reais(
                pontos(a, 0, "o vetor")?.iter().map(|x| x * k).collect(),
            ))
        },
        "matemática.ânguloEntre" => |_, a| {
            let (p, q) = (pontos(a, 0, "o vetor")?, pontos(a, 1, "o vetor")?);
            mesma_dimensao(&p, &q)?;
            let np = p.iter().map(|x| x * x).sum::<f64>().sqrt();
            let nq = q.iter().map(|x| x * x).sum::<f64>().sqrt();
            if np == 0.0 || nq == 0.0 {
                return Err(invalida("o vetor nulo não forma ângulo com outro vetor"));
            }
            let c = p.iter().zip(&q).map(|(x, y)| x * y).sum::<f64>() / (np * nq);
            Ok(Valor::Real(c.clamp(-1.0, 1.0).acos()))
        },
        "matemática.identidade" => |_, a| {
            let n = int(a, 0)?;
            if !(0..=1000).contains(&n) {
                return Err(invalida(format!(
                    "identidade({n}): o tamanho vai de 0 a 1000"
                )));
            }
            let n = n as usize;
            Ok(v_matriz(
                (0..n)
                    .map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())
                    .collect(),
            ))
        },
        "matemática.transposta" => |_, a| {
            let m = matriz(a, 0)?;
            let colunas = m.first().map_or(0, Vec::len);
            Ok(v_matriz(
                (0..colunas)
                    .map(|j| m.iter().map(|l| l[j]).collect())
                    .collect(),
            ))
        },
        "matemática.somarMatrizes" => |_, a| {
            let (x, y) = (matriz(a, 0)?, matriz(a, 1)?);
            if x.len() != y.len() || x.first().map(Vec::len) != y.first().map(Vec::len) {
                return Err(invalida("só dá para somar matrizes do mesmo tamanho"));
            }
            Ok(v_matriz(
                x.iter()
                    .zip(&y)
                    .map(|(l, k)| l.iter().zip(k).map(|(p, q)| p + q).collect())
                    .collect(),
            ))
        },
        "matemática.multiplicarMatrizes" => |_, a| {
            let (x, y) = (matriz(a, 0)?, matriz(a, 1)?);
            let colunas_x = x.first().map_or(0, Vec::len);
            if colunas_x != y.len() {
                return Err(invalida(format!(
                    "a primeira matriz tem {colunas_x} colunas e a segunda tem {} linhas; precisam ser iguais",
                    y.len()
                )));
            }
            let colunas_y = y.first().map_or(0, Vec::len);
            Ok(v_matriz(
                x.iter()
                    .map(|l| {
                        (0..colunas_y)
                            .map(|j| (0..colunas_x).map(|k| l[k] * y[k][j]).sum())
                            .collect()
                    })
                    .collect(),
            ))
        },
        "matemática.determinante" => |_, a| {
            let m = matriz(a, 0)?;
            quadrada(&m, "o determinante")?;
            Ok(Valor::Real(gauss(&m, false).0))
        },
        "matemática.inversa" => |_, a| {
            let m = matriz(a, 0)?;
            quadrada(&m, "a inversa")?;
            match gauss(&m, true) {
                (_, Some(inv)) => Ok(v_matriz(inv)),
                _ => Err(invalida("a matriz não tem inversa (o determinante é zero)")
                    .sugerindo("isso acontece quando uma linha é combinação das outras; confira com matemática.determinante")),
            }
        },
        "matemática.fração" => |_, a| match (arg(a, 0), arg(a, 1)) {
            (Some(Valor::Real(x)), None) => fracao_de_real(*x).map(valor),
            (Some(Valor::Texto(t)), None) => {
                let (n, d) = t.split_once('/').unwrap_or((t, "1"));
                match (crate::ler_texto_inteiro(n), crate::ler_texto_inteiro(d)) {
                    (Some(n), Some(d)) => fracao(n as i128, d as i128).map(valor),
                    _ => Err(ErroExec::novo(
                        "E3003",
                        format!("não dá para ler {:?} como fração", &**t),
                    )
                    .sugerindo("escreva como \"3/4\"")),
                }
            }
            _ => {
                let d = arg(a, 1).map(|_| int(a, 1)).transpose()?.unwrap_or(1);
                fracao(int(a, 0)? as i128, d as i128).map(valor)
            }
        },
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    if rec != Receptor::Fracao {
        return None;
    }
    Some(match nome {
        "numerador" => |_, a| Ok(Valor::Inteiro(fracao_arg(a, 0)?.num)),
        "denominador" => |_, a| Ok(Valor::Inteiro(fracao_arg(a, 0)?.den)),
        "somar" => |_, a| operar(a, |a, b, c, d| Ok((a * d + c * b, b * d))),
        "subtrair" => |_, a| operar(a, |a, b, c, d| Ok((a * d - c * b, b * d))),
        "multiplicar" => |_, a| operar(a, |a, b, c, d| Ok((a * c, b * d))),
        "dividir" => |_, a| {
            operar(a, |a, b, c, d| {
                if c == 0 {
                    return Err(ErroExec::novo("E3002", "divisão de fração por zero"));
                }
                Ok((a * d, b * c))
            })
        },
        "inverso" => |_, a| {
            let f = fracao_arg(a, 0)?;
            if f.num == 0 {
                return Err(ErroExec::novo("E3002", "a fração 0 não tem inverso"));
            }
            fracao(f.den as i128, f.num as i128).map(valor)
        },
        "paraReal" => |_, a| {
            let f = fracao_arg(a, 0)?;
            Ok(Valor::Real(f.num as f64 / f.den as f64))
        },
        "paraTexto" => |_, a| {
            com::<FracaoV, _>(a, 0, "fração", |f| {
                use gandr_vm::ValorNativo;
                Ok(v_texto(f.exibir()))
            })
        },
        "misto" => |_, a| {
            let f = fracao_arg(a, 0)?;
            let (q, r) = (f.num / f.den, (f.num % f.den).abs());
            Ok(v_texto(match (q, r) {
                (_, 0) => q.to_string(),
                (0, _) => format!("{}/{}", f.num, f.den),
                _ => format!("{q} {r}/{}", f.den),
            }))
        },
        "comparar" => |_, a| {
            let (x, y) = (fracao_arg(a, 0)?, fracao_arg(a, 1)?);
            let o = (x.num as i128 * y.den as i128).cmp(&(y.num as i128 * x.den as i128));
            Ok(Valor::Inteiro(o as i64))
        },
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn determinante_e_inversa() {
        let m = vec![vec![2.0, 1.0], vec![5.0, 3.0]];
        let (d, inv) = gauss(&m, true);
        assert_eq!(d, 1.0);
        assert_eq!(inv.unwrap(), vec![vec![3.0, -1.0], vec![-5.0, 2.0]]);
    }

    #[test]
    fn fracoes() {
        assert_eq!(fracao(6, -8).unwrap(), FracaoV { num: -3, den: 4 });
        assert_eq!(fracao_de_real(0.75).unwrap(), FracaoV { num: 3, den: 4 });
        assert_eq!(
            fracao_de_real(1.0 / 3.0).unwrap(),
            FracaoV { num: 1, den: 3 }
        );
        assert_eq!(binomial(5, 2).unwrap(), 10);
        assert_eq!(arranjo(5, 2).unwrap(), 20);
    }
}
