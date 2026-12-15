//! Disposição em camadas, de cima para baixo, usada pelos dois desenhos: cada
//! nó já tem a sua camada; aqui se decide a ordem dentro da camada e a posição
//! horizontal.

/// Ordena os nós de cada camada pelo baricentro dos vizinhos nas camadas
/// vizinhas, partindo da ordem em que os nós aparecem em `nos_em_ordem`.
pub fn ordenar(
    camada: &[usize],
    arestas: &[(usize, usize)],
    nos_em_ordem: &[usize],
) -> Vec<Vec<usize>> {
    let total = camada.iter().copied().max().map_or(0, |m| m + 1);
    let mut camadas: Vec<Vec<usize>> = vec![Vec::new(); total];
    for &n in nos_em_ordem {
        camadas[camada[n]].push(n);
    }
    let vizinhos = vizinhanca(camada.len(), arestas);
    let mut pos = vec![0.0f64; camada.len()];
    let atualizar = |camadas: &Vec<Vec<usize>>, pos: &mut Vec<f64>| {
        for c in camadas {
            for (i, &n) in c.iter().enumerate() {
                pos[n] = i as f64;
            }
        }
    };
    atualizar(&camadas, &mut pos);
    for volta in 0..8 {
        let descendo = volta % 2 == 0;
        let ordem: Vec<usize> = if descendo {
            (1..total).collect()
        } else {
            (0..total.saturating_sub(1)).rev().collect()
        };
        for r in ordem {
            let referencia = if descendo { r - 1 } else { r + 1 };
            let mut chaves: Vec<(f64, usize)> = camadas[r]
                .iter()
                .map(|&n| {
                    let v: Vec<f64> = vizinhos[n]
                        .iter()
                        .filter(|&&m| camada[m] == referencia)
                        .map(|&m| pos[m])
                        .collect();
                    let chave = if v.is_empty() {
                        pos[n]
                    } else {
                        v.iter().sum::<f64>() / v.len() as f64
                    };
                    (chave, n)
                })
                .collect();
            // ordenação estável: empates mantêm a ordem anterior
            chaves.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            camadas[r] = chaves.into_iter().map(|(_, n)| n).collect();
            atualizar(&camadas, &mut pos);
        }
    }
    camadas
}

fn vizinhanca(n: usize, arestas: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut v = vec![Vec::new(); n];
    for &(a, b) in arestas {
        if a != b {
            v[a].push(b);
            v[b].push(a);
        }
    }
    v
}

/// Centro horizontal de cada nó: cada camada tenta ficar alinhada com a média
/// dos vizinhos das camadas de cima e de baixo, sem sobrepor nós.
pub fn coordenadas(
    camadas: &[Vec<usize>],
    camada: &[usize],
    larguras: &[f64],
    arestas: &[(usize, usize)],
    folga: f64,
) -> Vec<f64> {
    let vizinhos = vizinhanca(larguras.len(), arestas);
    let mut x = vec![0.0f64; larguras.len()];
    for c in camadas {
        let mut cursor = 0.0;
        for &n in c {
            x[n] = cursor + larguras[n] / 2.0;
            cursor += larguras[n] + folga;
        }
    }
    let total = camadas.len();
    for volta in 0..10 {
        let descendo = volta % 2 == 0;
        let ordem: Vec<usize> = if descendo {
            (0..total).collect()
        } else {
            (0..total).rev().collect()
        };
        for r in ordem {
            let c = &camadas[r];
            if c.is_empty() {
                continue;
            }
            let desejado: Vec<f64> = c
                .iter()
                .map(|&n| {
                    let v: Vec<f64> = vizinhos[n]
                        .iter()
                        .filter(|&&m| {
                            let rm = camada[m];
                            if descendo {
                                rm + 1 == r
                            } else {
                                rm == r + 1
                            }
                        })
                        .map(|&m| x[m])
                        .collect();
                    if v.is_empty() {
                        x[n]
                    } else {
                        v.iter().sum::<f64>() / v.len() as f64
                    }
                })
                .collect();
            // empurra para a direita o que sobrepõe, depois recentra o grupo
            let mut novo = desejado.clone();
            for i in 1..c.len() {
                let minimo = novo[i - 1] + (larguras[c[i - 1]] + larguras[c[i]]) / 2.0 + folga;
                if novo[i] < minimo {
                    novo[i] = minimo;
                }
            }
            let deslocamento: f64 =
                desejado.iter().zip(&novo).map(|(d, n)| d - n).sum::<f64>() / c.len() as f64;
            for (i, &n) in c.iter().enumerate() {
                x[n] = novo[i] + deslocamento;
            }
        }
    }
    // tudo começa em zero
    let minimo = (0..larguras.len())
        .map(|n| x[n] - larguras[n] / 2.0)
        .fold(f64::INFINITY, f64::min);
    if minimo.is_finite() {
        for v in &mut x {
            *v -= minimo;
        }
    }
    x
}
