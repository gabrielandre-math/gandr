//! Módulo `estatística`: medidas de posição e dispersão, quartis e
//! percentis, forma (assimetria e curtose), correlação de Pearson e de
//! Spearman, regressão linear simples, padronização, as distribuições normal,
//! binomial e de Poisson, tabela de frequências e histograma em texto.
//!
//! As fórmulas seguem as das planilhas (PERCENTIL.INC, DISTORÇÃO, CURT), para
//! o aluno conferir os resultados nelas.

use crate::{arg, int, real, tipo_errado, v_texto, vazia};
use gandr_vm::{casas_fixas, exibir_real, Chave, Dic, ErroExec, FnNativa, Resultado, Valor};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

fn invalida(msg: impl Into<String>) -> ErroExec {
    ErroExec::novo("E3012", msg)
}

/// Os itens de um vetor (ou tupla) de números, como valores.
fn itens(a: &[Valor], i: usize, o_que: &str) -> Resultado<Vec<Valor>> {
    let v = match arg(a, i) {
        Some(Valor::Vetor(x)) => x.borrow().to_vec(),
        Some(Valor::Tupla(t)) => t.to_vec(),
        Some(v) => {
            return Err(tipo_errado(
                &format!("{o_que} precisa ser um vetor de números"),
                v,
            ))
        }
        None => return Err(ErroExec::new_tipo(format!("faltou {o_que}"))),
    };
    for x in &v {
        if !matches!(x, Valor::Inteiro(_) | Valor::Real(_)) {
            return Err(tipo_errado(&format!("{o_que} precisam ser só números"), x));
        }
    }
    Ok(v)
}

fn num(v: &Valor) -> f64 {
    v.como_real().unwrap_or(f64::NAN)
}

fn numeros(a: &[Valor], i: usize, o_que: &str) -> Resultado<Vec<f64>> {
    Ok(itens(a, i, o_que)?.iter().map(num).collect())
}

/// Os números de `a[i]`, com pelo menos `minimo` valores.
fn dados(a: &[Valor], i: usize, minimo: usize, funcao: &str) -> Resultado<Vec<f64>> {
    let v = numeros(a, i, "os valores")?;
    if v.is_empty() {
        return Err(vazia(&format!("estatística.{funcao}")));
    }
    if v.len() < minimo {
        return Err(invalida(format!(
            "estatística.{funcao} precisa de pelo menos {minimo} valores, mas recebeu {}",
            v.len()
        )));
    }
    Ok(v)
}

fn par(a: &[Valor], minimo: usize, funcao: &str) -> Resultado<(Vec<f64>, Vec<f64>)> {
    let x = numeros(a, 0, "x")?;
    let y = numeros(a, 1, "y")?;
    if x.len() != y.len() {
        return Err(invalida(format!(
            "estatística.{funcao}: x tem {} valores e y tem {}; precisam ter o mesmo tamanho",
            x.len(),
            y.len()
        )));
    }
    if x.len() < minimo {
        return Err(invalida(format!(
            "estatística.{funcao} precisa de pelo menos {minimo} pares de valores, mas recebeu {}",
            x.len()
        )));
    }
    Ok((x, y))
}

fn media(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len() as f64
}

fn ordenados(v: &[f64]) -> Vec<f64> {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    s
}

fn mediana(v: &[f64]) -> f64 {
    percentil(&ordenados(v), 50.0)
}

/// Percentil com interpolação linear (o PERCENTIL.INC das planilhas), sobre
/// dados já ordenados.
fn percentil(s: &[f64], p: f64) -> f64 {
    let h = (s.len() - 1) as f64 * p / 100.0;
    let lo = h.floor() as usize;
    let hi = (lo + 1).min(s.len() - 1);
    s[lo] + (h - lo as f64) * (s[hi] - s[lo])
}

fn soma_quadrados(v: &[f64]) -> f64 {
    let m = media(v);
    v.iter().map(|x| (x - m) * (x - m)).sum()
}

fn variancia(v: &[f64], populacao: bool, funcao: &str) -> Resultado<f64> {
    if !populacao && v.len() < 2 {
        return Err(invalida(format!(
            "estatística.{funcao} amostral precisa de pelo menos 2 valores (divide por n - 1)"
        ))
        .sugerindo("com um valor só, use população: verdadeiro"));
    }
    let n = if populacao { v.len() } else { v.len() - 1 } as f64;
    Ok(soma_quadrados(v) / n)
}

fn populacao(a: &[Valor], i: usize) -> Resultado<bool> {
    match arg(a, i) {
        None => Ok(false),
        Some(Valor::Logico(b)) => Ok(*b),
        Some(v) => Err(tipo_errado("população precisa ser lógico", v)),
    }
}

fn covariancia(x: &[f64], y: &[f64], populacao: bool) -> f64 {
    let (mx, my) = (media(x), media(y));
    let s: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
    s / if populacao { x.len() } else { x.len() - 1 } as f64
}

fn pearson(x: &[f64], y: &[f64]) -> Resultado<f64> {
    let (sx, sy) = (soma_quadrados(x), soma_quadrados(y));
    if sx == 0.0 || sy == 0.0 {
        return Err(invalida(
            "a correlação não existe quando um dos vetores tem todos os valores iguais",
        ));
    }
    let (mx, my) = (media(x), media(y));
    let sxy: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
    Ok((sxy / (sx * sy).sqrt()).clamp(-1.0, 1.0))
}

/// Postos (1 para o menor), com a média dos postos nos empates.
fn postos(v: &[f64]) -> Vec<f64> {
    let mut idx: Vec<usize> = (0..v.len()).collect();
    idx.sort_by(|a, b| v[*a].partial_cmp(&v[*b]).unwrap_or(Ordering::Equal));
    let mut r = vec![0.0; v.len()];
    let mut i = 0;
    while i < idx.len() {
        let mut j = i;
        while j + 1 < idx.len() && v[idx[j + 1]] == v[idx[i]] {
            j += 1;
        }
        let posto = (i + j) as f64 / 2.0 + 1.0;
        for k in &idx[i..=j] {
            r[*k] = posto;
        }
        i = j + 1;
    }
    r
}

/// (inclinação, intercepto, r²) da reta de mínimos quadrados.
fn regressao(x: &[f64], y: &[f64]) -> Resultado<(f64, f64, f64)> {
    let sxx = soma_quadrados(x);
    if sxx == 0.0 {
        return Err(invalida(
            "a regressão precisa de pelo menos dois valores diferentes de x",
        ));
    }
    let (mx, my) = (media(x), media(y));
    let sxy: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
    let syy = soma_quadrados(y);
    let b = sxy / sxx;
    let r2 = if syy == 0.0 {
        1.0
    } else {
        (sxy * sxy / (sxx * syy)).min(1.0)
    };
    Ok((b, my - b * mx, r2))
}

fn dicionario(pares: Vec<(&str, Valor)>) -> Valor {
    let mut d = Dic::default();
    for (k, v) in pares {
        let k = v_texto(k);
        d.inserir(Chave::de(&k).unwrap(), k, v);
    }
    Valor::Dicionario(Rc::new(RefCell::new(d)))
}

fn reais(v: impl IntoIterator<Item = f64>) -> Valor {
    Valor::vetor(v.into_iter().map(Valor::Real).collect())
}

// ----- distribuições ---------------------------------------------------------------

/// Função erro complementar: série de Taylor perto de zero e fração
/// contínua longe dele (erro relativo perto de 1e-14).
fn erfc(x: f64) -> f64 {
    if x < 0.0 {
        return 2.0 - erfc(-x);
    }
    if x < 2.5 {
        // erf(x) = 2/√π Σ (-1)^n x^(2n+1) / (n! (2n+1))
        let mut termo = x;
        let mut soma = x;
        let x2 = x * x;
        let mut n = 0.0;
        loop {
            n += 1.0;
            termo *= -x2 / n;
            let t = termo / (2.0 * n + 1.0);
            soma += t;
            // com x = 0 tudo é zero: o `<=` e o limite de termos garantem o fim
            if t.abs() <= 1e-17 * soma.abs() || n > 200.0 {
                break;
            }
        }
        return 1.0 - 2.0 / std::f64::consts::PI.sqrt() * soma;
    }
    // erfc(x) = e^(-x²)/√π · 1/(x + (1/2)/(x + 1/(x + (3/2)/(x + ...))))
    let mut f = x;
    for k in (1..=80).rev() {
        f = x + (k as f64 / 2.0) / f;
    }
    (-x * x).exp() / std::f64::consts::PI.sqrt() / f
}

fn normal_acumulada(z: f64) -> f64 {
    0.5 * erfc(-z / std::f64::consts::SQRT_2)
}

fn normal_densidade(z: f64) -> f64 {
    (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

/// Inversa da normal padrão: aproximação de Acklam e um passo de Halley.
fn normal_inversa(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    let baixo = 0.02425;
    let x = if p < baixo {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= 1.0 - baixo {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    };
    // um passo de Halley com a acumulada precisa
    let e = normal_acumulada(x) - p;
    let u = e * (2.0 * std::f64::consts::PI).sqrt() * (x * x / 2.0).exp();
    x - u / (1.0 + x * u / 2.0)
}

fn media_desvio(a: &[Valor], i: usize) -> Resultado<(f64, f64)> {
    let m = arg(a, i).map(|_| real(a, i)).transpose()?.unwrap_or(0.0);
    let s = arg(a, i + 1)
        .map(|_| real(a, i + 1))
        .transpose()?
        .unwrap_or(1.0);
    if s <= 0.0 || !s.is_finite() {
        return Err(invalida(format!(
            "o desvio padrão precisa ser positivo, mas é {}",
            exibir_real(s)
        )));
    }
    Ok((m, s))
}

fn prob(p: f64) -> Resultado<f64> {
    if !(0.0..=1.0).contains(&p) {
        return Err(invalida(format!(
            "a probabilidade precisa estar entre 0 e 1, mas é {}",
            exibir_real(p)
        )));
    }
    Ok(p)
}

fn ln_fatorial(n: i64) -> f64 {
    (2..=n).map(|i| (i as f64).ln()).sum()
}

fn binomial(k: i64, n: i64, p: f64) -> f64 {
    if k < 0 || k > n {
        return 0.0;
    }
    if p == 0.0 {
        return if k == 0 { 1.0 } else { 0.0 };
    }
    if p == 1.0 {
        return if k == n { 1.0 } else { 0.0 };
    }
    let k2 = k.min(n - k);
    if n <= 1000 {
        // o coeficiente multiplicado direto é exato até onde o real alcança
        let c: f64 = (1..=k2).fold(1.0, |c, i| c * (n - k2 + i) as f64 / i as f64);
        return c.round() * p.powi(k as i32) * (1.0 - p).powi((n - k) as i32);
    }
    let ln_c: f64 = (1..=k2)
        .map(|i| ((n - k2 + i) as f64 / i as f64).ln())
        .sum();
    (ln_c + k as f64 * p.ln() + (n - k) as f64 * (1.0 - p).ln()).exp()
}

fn poisson(k: i64, l: f64) -> f64 {
    if k < 0 {
        return 0.0;
    }
    if l == 0.0 {
        return if k == 0 { 1.0 } else { 0.0 };
    }
    if k <= 170 {
        let fatorial: f64 = (2..=k).map(|i| i as f64).product();
        let r = l.powi(k as i32) * (-l).exp() / fatorial;
        if r.is_finite() && r > 0.0 {
            return r;
        }
    }
    (k as f64 * l.ln() - l - ln_fatorial(k)).exp()
}

fn limite_contagem(k: i64, o_que: &str) -> Resultado<()> {
    if k > 10_000_000 {
        return Err(invalida(format!("{o_que} grande demais ({k})")));
    }
    Ok(())
}

// ----- frequências -----------------------------------------------------------------

/// Os itens de um vetor (ou tupla) de qualquer tipo: a moda e as
/// frequências também servem para dados que não são números ("azul", "verde").
fn itens_quaisquer(a: &[Valor], i: usize) -> Resultado<Vec<Valor>> {
    match arg(a, i) {
        Some(Valor::Vetor(x)) => Ok(x.borrow().to_vec()),
        Some(Valor::Tupla(t)) => Ok(t.to_vec()),
        Some(v) => Err(tipo_errado("os valores precisam vir num vetor", v)),
        None => Err(ErroExec::new_tipo("faltou o vetor de valores")),
    }
}

/// Ordem para contar: números pelo valor, depois textos, depois o resto pelo
/// texto que `escreva` mostra.
fn ordem(a: &Valor, b: &Valor) -> Ordering {
    let grupo = |v: &Valor| match v {
        Valor::Inteiro(_) | Valor::Real(_) => 0,
        Valor::Texto(_) => 1,
        _ => 2,
    };
    match (a, b) {
        (Valor::Texto(x), Valor::Texto(y)) => x.cmp(y),
        _ if grupo(a) == 0 && grupo(b) == 0 => {
            num(a).partial_cmp(&num(b)).unwrap_or(Ordering::Equal)
        }
        _ if grupo(a) != grupo(b) => grupo(a).cmp(&grupo(b)),
        _ => a.exibir(&[]).cmp(&b.exibir(&[])),
    }
}

/// Os valores distintos em ordem crescente, com a contagem de cada um.
fn contagens(v: &[Valor]) -> Vec<(Valor, usize)> {
    let mut s = v.to_vec();
    s.sort_by(ordem);
    let mut r: Vec<(Valor, usize)> = Vec::new();
    for x in s {
        match r.last_mut() {
            Some((y, c)) if ordem(y, &x) == Ordering::Equal => *c += 1,
            _ => r.push((x, 1)),
        }
    }
    r
}

fn por_cento(x: f64) -> String {
    format!("{}%", casas_fixas(x * 100.0, 1)).replace('.', ",")
}

fn tabela_frequencias(v: &[Valor]) -> String {
    let n = v.len() as f64;
    let mut linhas = vec![[
        "valor".to_string(),
        "fi".to_string(),
        "fr".to_string(),
        "Fi".to_string(),
        "Fr".to_string(),
    ]];
    let mut acum = 0;
    for (x, c) in contagens(v) {
        acum += c;
        linhas.push([
            x.exibir(&[]),
            c.to_string(),
            por_cento(c as f64 / n),
            acum.to_string(),
            por_cento(acum as f64 / n),
        ]);
    }
    linhas.push([
        "total".to_string(),
        v.len().to_string(),
        por_cento(1.0),
        String::new(),
        String::new(),
    ]);
    let mut larg = [0usize; 5];
    for l in &linhas {
        for (i, c) in l.iter().enumerate() {
            larg[i] = larg[i].max(c.chars().count());
        }
    }
    let mut s = String::new();
    for l in &linhas {
        let mut linha = String::new();
        for (i, c) in l.iter().enumerate() {
            if i > 0 {
                linha.push_str("  ");
            }
            let falta = larg[i] - c.chars().count();
            if i == 0 {
                linha.push_str(c);
                linha.push_str(&" ".repeat(falta));
            } else {
                linha.push_str(&" ".repeat(falta));
                linha.push_str(c);
            }
        }
        if !s.is_empty() {
            s.push('\n');
        }
        s.push_str(linha.trim_end());
    }
    s
}

fn curto(x: f64) -> String {
    let r = gandr_vm::arredondar(x, 2);
    exibir_real(if r == 0.0 { 0.0 } else { r })
}

fn histograma(v: &[f64], classes: Option<i64>, largura: i64) -> Resultado<String> {
    let n = v.len();
    let k = match classes {
        Some(k) if !(1..=100).contains(&k) => {
            return Err(invalida(format!(
                "o histograma aceita de 1 a 100 classes, mas foram pedidas {k}"
            )))
        }
        Some(k) => k as usize,
        None => (1.0 + (n as f64).log2()).ceil() as usize,
    };
    if !(1..=200).contains(&largura) {
        return Err(invalida(format!(
            "a largura do histograma precisa ficar entre 1 e 200, mas é {largura}"
        )));
    }
    let s = ordenados(v);
    let (min, max) = (s[0], s[n - 1]);
    let k = if max == min { 1 } else { k };
    let h = if max == min {
        1.0
    } else {
        (max - min) / k as f64
    };
    let mut cont = vec![0usize; k];
    for x in v {
        let i = (((x - min) / h).floor() as usize).min(k - 1);
        cont[i] += 1;
    }
    let maior = *cont.iter().max().unwrap_or(&1);
    let rotulos: Vec<String> = (0..k)
        .map(|i| {
            let a = min + h * i as f64;
            let b = if i + 1 == k {
                max.max(a + h * f64::from(max == min))
            } else {
                min + h * (i + 1) as f64
            };
            let fecha = if i + 1 == k { ']' } else { ')' };
            format!("[{}, {}{fecha}", curto(a), curto(b))
        })
        .collect();
    let lr = rotulos.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let mut saida = String::new();
    for (r, c) in rotulos.iter().zip(&cont) {
        let barras = if *c == 0 {
            0
        } else {
            ((*c as f64 * largura as f64 / maior as f64).round() as usize).max(1)
        };
        let barra = if barras > 0 {
            format!("{} ", "#".repeat(barras))
        } else {
            String::new()
        };
        if !saida.is_empty() {
            saida.push('\n');
        }
        saida.push_str(&format!(
            "{r}{} {barra}{c}",
            " ".repeat(lr - r.chars().count())
        ));
    }
    Ok(saida)
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "estatistica.media" => |_, a| Ok(Valor::Real(media(&dados(a, 0, 1, "media")?))),
        "estatistica.mediaPonderada" => |_, a| {
            let v = dados(a, 0, 1, "mediaPonderada")?;
            let p = numeros(a, 1, "os pesos")?;
            if p.len() != v.len() {
                return Err(invalida(format!(
                    "há {} valores e {} pesos; precisam ser a mesma quantidade",
                    v.len(),
                    p.len()
                )));
            }
            let total: f64 = p.iter().sum();
            if total == 0.0 {
                return Err(invalida("a soma dos pesos é zero"));
            }
            Ok(Valor::Real(
                v.iter().zip(&p).map(|(x, w)| x * w).sum::<f64>() / total,
            ))
        },
        "estatistica.mediaGeometrica" => |_, a| {
            let v = dados(a, 0, 1, "mediaGeometrica")?;
            if v.iter().any(|x| *x <= 0.0) {
                return Err(invalida(
                    "a média geométrica só vale para valores positivos",
                ));
            }
            Ok(Valor::Real(
                (v.iter().map(|x| x.ln()).sum::<f64>() / v.len() as f64).exp(),
            ))
        },
        "estatistica.mediaHarmonica" => |_, a| {
            let v = dados(a, 0, 1, "mediaHarmonica")?;
            if v.iter().any(|x| *x <= 0.0) {
                return Err(invalida("a média harmônica só vale para valores positivos"));
            }
            Ok(Valor::Real(
                v.len() as f64 / v.iter().map(|x| 1.0 / x).sum::<f64>(),
            ))
        },
        "estatistica.mediana" => |_, a| Ok(Valor::Real(mediana(&dados(a, 0, 1, "mediana")?))),
        "estatistica.moda" => |_, a| {
            let v = itens_quaisquer(a, 0)?;
            if v.is_empty() {
                return Err(vazia("estatistica.moda"));
            }
            let c = contagens(&v);
            let maior = c.iter().map(|(_, n)| *n).max().unwrap_or(0);
            Ok(Valor::vetor(
                c.into_iter()
                    .filter(|(_, n)| *n == maior)
                    .map(|(x, _)| x)
                    .collect(),
            ))
        },
        "estatistica.amplitude" => |_, a| {
            let s = ordenados(&dados(a, 0, 1, "amplitude")?);
            Ok(Valor::Real(s[s.len() - 1] - s[0]))
        },
        "estatistica.minimo" => |_, a| Ok(Valor::Real(ordenados(&dados(a, 0, 1, "minimo")?)[0])),
        "estatistica.maximo" => |_, a| {
            let s = ordenados(&dados(a, 0, 1, "maximo")?);
            Ok(Valor::Real(s[s.len() - 1]))
        },
        "estatistica.soma" => |_, a| Ok(Valor::Real(numeros(a, 0, "os valores")?.iter().sum())),
        "estatistica.variancia" => |_, a| {
            let v = dados(a, 0, 1, "variancia")?;
            variancia(&v, populacao(a, 1)?, "variancia").map(Valor::Real)
        },
        "estatistica.desvioPadrao" => |_, a| {
            let v = dados(a, 0, 1, "desvioPadrao")?;
            variancia(&v, populacao(a, 1)?, "desvioPadrao").map(|x| Valor::Real(x.sqrt()))
        },
        "estatistica.varianciaPopulacional" => |_, a| {
            let v = dados(a, 0, 1, "varianciaPopulacional")?;
            variancia(&v, true, "varianciaPopulacional").map(Valor::Real)
        },
        "estatistica.desvioPadraoPopulacional" => |_, a| {
            let v = dados(a, 0, 1, "desvioPadraoPopulacional")?;
            variancia(&v, true, "desvioPadraoPopulacional").map(|x| Valor::Real(x.sqrt()))
        },
        "estatistica.coeficienteDeVariacao" => |_, a| {
            let v = dados(a, 0, 2, "coeficienteDeVariacao")?;
            let m = media(&v);
            if m == 0.0 {
                return Err(invalida(
                    "o coeficiente de variação não existe com média zero",
                ));
            }
            Ok(Valor::Real(
                variancia(&v, false, "coeficienteDeVariacao")?.sqrt() / m,
            ))
        },
        "estatistica.erroPadrao" => |_, a| {
            let v = dados(a, 0, 2, "erroPadrao")?;
            Ok(Valor::Real(
                (variancia(&v, false, "erroPadrao")? / v.len() as f64).sqrt(),
            ))
        },
        "estatistica.percentil" => |_, a| {
            let v = dados(a, 0, 1, "percentil")?;
            let p = real(a, 1)?;
            if !(0.0..=100.0).contains(&p) {
                return Err(invalida(format!(
                    "o percentil precisa estar entre 0 e 100, mas é {}",
                    exibir_real(p)
                )));
            }
            Ok(Valor::Real(percentil(&ordenados(&v), p)))
        },
        "estatistica.quartis" => |_, a| {
            let s = ordenados(&dados(a, 0, 1, "quartis")?);
            Ok(reais([25.0, 50.0, 75.0].map(|p| percentil(&s, p))))
        },
        "estatistica.intervaloInterquartil" => |_, a| {
            let s = ordenados(&dados(a, 0, 1, "intervaloInterquartil")?);
            Ok(Valor::Real(percentil(&s, 75.0) - percentil(&s, 25.0)))
        },
        "estatistica.discrepantes" => |_, a| {
            let v = itens(a, 0, "os valores")?;
            if v.is_empty() {
                return Err(vazia("estatistica.discrepantes"));
            }
            let s = ordenados(&v.iter().map(num).collect::<Vec<_>>());
            let (q1, q3) = (percentil(&s, 25.0), percentil(&s, 75.0));
            let iiq = q3 - q1;
            let (lo, hi) = (q1 - 1.5 * iiq, q3 + 1.5 * iiq);
            Ok(Valor::vetor(
                v.into_iter()
                    .filter(|x| num(x) < lo || num(x) > hi)
                    .collect(),
            ))
        },
        "estatistica.resumo" => |_, a| {
            let v = dados(a, 0, 1, "resumo")?;
            let s = ordenados(&v);
            let dp = if v.len() > 1 {
                Valor::Real(variancia(&v, false, "resumo")?.sqrt())
            } else {
                Valor::Nulo
            };
            Ok(dicionario(vec![
                ("n", Valor::Inteiro(v.len() as i64)),
                ("mínimo", Valor::Real(s[0])),
                ("q1", Valor::Real(percentil(&s, 25.0))),
                ("mediana", Valor::Real(percentil(&s, 50.0))),
                ("q3", Valor::Real(percentil(&s, 75.0))),
                ("máximo", Valor::Real(s[s.len() - 1])),
                ("média", Valor::Real(media(&v))),
                ("desvioPadrão", dp),
            ]))
        },
        "estatistica.assimetria" => |_, a| {
            let v = dados(a, 0, 3, "assimetria")?;
            let n = v.len() as f64;
            let s = variancia(&v, false, "assimetria")?.sqrt();
            if s == 0.0 {
                return Err(invalida(
                    "a assimetria não existe quando todos os valores são iguais",
                ));
            }
            let m = media(&v);
            let soma: f64 = v.iter().map(|x| ((x - m) / s).powi(3)).sum();
            Ok(Valor::Real(n / ((n - 1.0) * (n - 2.0)) * soma))
        },
        "estatistica.curtose" => |_, a| {
            let v = dados(a, 0, 4, "curtose")?;
            let n = v.len() as f64;
            let s = variancia(&v, false, "curtose")?.sqrt();
            if s == 0.0 {
                return Err(invalida(
                    "a curtose não existe quando todos os valores são iguais",
                ));
            }
            let m = media(&v);
            let soma: f64 = v.iter().map(|x| ((x - m) / s).powi(4)).sum();
            Ok(Valor::Real(
                n * (n + 1.0) / ((n - 1.0) * (n - 2.0) * (n - 3.0)) * soma
                    - 3.0 * (n - 1.0) * (n - 1.0) / ((n - 2.0) * (n - 3.0)),
            ))
        },
        "estatistica.covariancia" => |_, a| {
            let pop = populacao(a, 2)?;
            let (x, y) = par(a, if pop { 1 } else { 2 }, "covariancia")?;
            Ok(Valor::Real(covariancia(&x, &y, pop)))
        },
        "estatistica.correlacao" => |_, a| {
            let (x, y) = par(a, 2, "correlacao")?;
            pearson(&x, &y).map(Valor::Real)
        },
        "estatistica.spearman" => |_, a| {
            let (x, y) = par(a, 2, "spearman")?;
            pearson(&postos(&x), &postos(&y)).map(Valor::Real)
        },
        "estatistica.postos" => |_, a| Ok(reais(postos(&numeros(a, 0, "os valores")?))),
        "estatistica.regressao" => |_, a| {
            let (x, y) = par(a, 2, "regressao")?;
            let (b, c, r2) = regressao(&x, &y)?;
            Ok(dicionario(vec![
                ("inclinação", Valor::Real(b)),
                ("intercepto", Valor::Real(c)),
                ("r2", Valor::Real(r2)),
            ]))
        },
        "estatistica.inclinacao" => |_, a| {
            let (x, y) = par(a, 2, "inclinacao")?;
            Ok(Valor::Real(regressao(&x, &y)?.0))
        },
        "estatistica.intercepto" => |_, a| {
            let (x, y) = par(a, 2, "intercepto")?;
            Ok(Valor::Real(regressao(&x, &y)?.1))
        },
        "estatistica.determinacao" => |_, a| {
            let (x, y) = par(a, 2, "determinacao")?;
            Ok(Valor::Real(regressao(&x, &y)?.2))
        },
        "estatistica.prever" => |_, a| {
            let (x, y) = par(a, 2, "prever")?;
            let (b, c, _) = regressao(&x, &y)?;
            Ok(Valor::Real(c + b * real(a, 2)?))
        },
        "estatistica.zEscore" => |_, a| {
            let d = real(a, 2)?;
            if d <= 0.0 {
                return Err(invalida(format!(
                    "o desvio padrão precisa ser positivo, mas é {}",
                    exibir_real(d)
                )));
            }
            Ok(Valor::Real((real(a, 0)? - real(a, 1)?) / d))
        },
        "estatistica.zEscores" | "estatistica.padronizar" => |_, a| {
            let v = dados(a, 0, 2, "zEscores")?;
            let m = media(&v);
            let s = variancia(&v, false, "zEscores")?.sqrt();
            if s == 0.0 {
                return Err(invalida(
                    "não dá para padronizar quando todos os valores são iguais (desvio zero)",
                ));
            }
            Ok(reais(v.iter().map(|x| (x - m) / s)))
        },
        "estatistica.normalizar" => |_, a| {
            let v = numeros(a, 0, "os valores")?;
            if v.is_empty() {
                return Ok(Valor::vetor(Vec::new()));
            }
            let s = ordenados(&v);
            let (min, max) = (s[0], s[s.len() - 1]);
            Ok(reais(v.iter().map(|x| {
                if max == min {
                    0.0
                } else {
                    (x - min) / (max - min)
                }
            })))
        },
        "estatistica.normal" => |_, a| {
            let (m, s) = media_desvio(a, 1)?;
            Ok(Valor::Real(normal_densidade((real(a, 0)? - m) / s) / s))
        },
        "estatistica.normalAcumulada" => |_, a| {
            let (m, s) = media_desvio(a, 1)?;
            Ok(Valor::Real(normal_acumulada((real(a, 0)? - m) / s)))
        },
        "estatistica.normalInversa" => |_, a| {
            let p = real(a, 0)?;
            if !(p > 0.0 && p < 1.0) {
                return Err(invalida(format!(
                    "normalInversa precisa de p entre 0 e 1 (sem os extremos), mas recebeu {}",
                    exibir_real(p)
                )));
            }
            let (m, s) = media_desvio(a, 1)?;
            Ok(Valor::Real(m + s * normal_inversa(p)))
        },
        "estatistica.binomial" => |_, a| {
            let (k, n, p) = (int(a, 0)?, int(a, 1)?, prob(real(a, 2)?)?);
            if n < 0 {
                return Err(invalida("o número de tentativas não pode ser negativo"));
            }
            limite_contagem(n, "número de tentativas")?;
            Ok(Valor::Real(binomial(k, n, p)))
        },
        "estatistica.binomialAcumulada" => |_, a| {
            let (k, n, p) = (int(a, 0)?, int(a, 1)?, prob(real(a, 2)?)?);
            if n < 0 {
                return Err(invalida("o número de tentativas não pode ser negativo"));
            }
            limite_contagem(n, "número de tentativas")?;
            let s: f64 = (0..=k.min(n)).map(|i| binomial(i, n, p)).sum();
            Ok(Valor::Real(s.min(1.0)))
        },
        "estatistica.poisson" => |_, a| {
            let (k, l) = (int(a, 0)?, real(a, 1)?);
            if l < 0.0 {
                return Err(invalida("a média lambda não pode ser negativa"));
            }
            limite_contagem(k, "k")?;
            Ok(Valor::Real(poisson(k, l)))
        },
        "estatistica.poissonAcumulada" => |_, a| {
            let (k, l) = (int(a, 0)?, real(a, 1)?);
            if l < 0.0 {
                return Err(invalida("a média lambda não pode ser negativa"));
            }
            limite_contagem(k, "k")?;
            let s: f64 = (0..=k).map(|i| poisson(i, l)).sum();
            Ok(Valor::Real(s.min(1.0)))
        },
        "estatistica.frequencias" => |_, a| {
            let v = itens_quaisquer(a, 0)?;
            let mut d = Dic::default();
            for (x, c) in contagens(&v) {
                let Some(k) = Chave::de(&x) else {
                    return Err(ErroExec::new_tipo(format!(
                        "estatística.frequências: {} não pode ser chave de dicionário",
                        x.nome_tipo()
                    ))
                    .sugerindo(
                        "use `estatística.tabelaDeFrequências`, ou passe os valores como texto",
                    ));
                };
                d.inserir(k, x, Valor::Inteiro(c as i64));
            }
            Ok(Valor::Dicionario(Rc::new(RefCell::new(d))))
        },
        "estatistica.tabelaDeFrequencias" => |_, a| {
            let v = itens_quaisquer(a, 0)?;
            if v.is_empty() {
                return Err(vazia("estatistica.tabelaDeFrequencias"));
            }
            Ok(v_texto(tabela_frequencias(&v)))
        },
        "estatistica.histograma" => |_, a| {
            let v = dados(a, 0, 1, "histograma")?;
            let classes = arg(a, 1).map(|_| int(a, 1)).transpose()?;
            let largura = arg(a, 2).map(|_| int(a, 2)).transpose()?.unwrap_or(40);
            histograma(&v, classes, largura).map(v_texto)
        },
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn normal_bate_com_as_tabelas() {
        assert_eq!(normal_acumulada(0.0), 0.5);
        assert!(normal_inversa(0.5).abs() < 1e-15);
        assert!((normal_acumulada(1.96) - 0.975_002_104_851_780).abs() < 1e-12);
        assert!((normal_acumulada(-3.0) - 0.001_349_898_031_630_1).abs() < 1e-13);
        assert!((normal_acumulada(5.0) - 0.999_999_713_348_428).abs() < 1e-13);
        assert!((normal_inversa(0.975) - 1.959_963_984_540_054).abs() < 1e-9);
        assert!((normal_inversa(0.001) + 3.090_232_306_167_813).abs() < 1e-9);
        assert!((erfc(0.5) - 0.479_500_122_186_953_5).abs() < 1e-14);
        assert!((erfc(3.0) - 2.209_049_699_858_544e-5).abs() < 1e-18);
    }

    #[test]
    fn postos_com_empates() {
        assert_eq!(postos(&[10.0, 20.0, 20.0, 5.0]), vec![2.0, 3.5, 3.5, 1.0]);
    }
}
