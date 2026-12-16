//! Disposição em camadas para os diagramas gerados: camada pelo caminho mais
//! longo, ordem dentro da camada pelo baricentro e posição horizontal pela
//! média dos vizinhos (as mesmas peças do diagrama de classes antigo).

use crate::camadas;

/// Resultado da disposição: canto superior esquerdo de cada nó e os pontos de
/// passagem de cada aresta que pula camadas.
#[derive(Debug, Clone, Default)]
pub struct Camadas {
    pub posicoes: Vec<(f64, f64)>,
    pub passagens: Vec<Vec<(f64, f64)>>,
}

/// Dispõe nós de tamanhos `tamanhos` (largura, altura).
///
/// - `acima`: pares (a, b) que pedem `a` numa camada acima de `b`.
/// - `arestas`: todas as ligações (dão a ordem dentro da camada e os pontos
///   de passagem); os pares podem repetir os de `acima`.
/// - `deitado`: camadas da esquerda para a direita em vez de cima para baixo.
pub fn dispor_camadas(
    tamanhos: &[(f64, f64)],
    acima: &[(usize, usize)],
    arestas: &[(usize, usize)],
    folga: f64,
    entre_camadas: f64,
    deitado: bool,
) -> Camadas {
    let n = tamanhos.len();
    if n == 0 {
        return Camadas::default();
    }
    // camadas pelo caminho mais longo; arestas que fecham ciclo são ignoradas
    let mut aceitas: Vec<(usize, usize)> = Vec::new();
    for &(a, b) in acima {
        if a == b || a >= n || b >= n {
            continue;
        }
        if !alcanca(n, &aceitas, b, a) {
            aceitas.push((a, b));
        }
    }
    let mut camada = vec![0usize; n];
    for _ in 0..=n {
        let mut mudou = false;
        for &(a, b) in &aceitas {
            if camada[b] < camada[a] + 1 {
                camada[b] = camada[a] + 1;
                mudou = true;
            }
        }
        if !mudou {
            break;
        }
    }
    // a "largura" na direção da camada
    let largura = |i: usize| {
        if deitado {
            tamanhos[i].1
        } else {
            tamanhos[i].0
        }
    };
    let espessura = |i: usize| {
        if deitado {
            tamanhos[i].0
        } else {
            tamanhos[i].1
        }
    };

    let mut camada_todos = camada.clone();
    let mut larguras: Vec<f64> = (0..n).map(largura).collect();
    let mut todas: Vec<(usize, usize)> = Vec::new();
    let mut cadeias: Vec<Vec<usize>> = Vec::new();
    for &(a, b) in arestas {
        if a >= n || b >= n || a == b {
            cadeias.push(Vec::new());
            continue;
        }
        let (alto, baixo) = if camada[a] <= camada[b] {
            (a, b)
        } else {
            (b, a)
        };
        let mut anterior = alto;
        let mut cadeia = Vec::new();
        for c in camada[alto] + 1..camada[baixo] {
            let f = larguras.len();
            larguras.push(10.0);
            camada_todos.push(c);
            todas.push((anterior, f));
            anterior = f;
            cadeia.push(f);
        }
        todas.push((anterior, baixo));
        if alto != a {
            cadeia.reverse();
        }
        cadeias.push(cadeia);
    }
    let ordem: Vec<usize> = (0..larguras.len()).collect();
    let grupos = camadas::ordenar(&camada_todos, &todas, &ordem);
    let xs = camadas::coordenadas(&grupos, &camada_todos, &larguras, &todas, folga);

    // espessura de cada camada
    let total = grupos.len();
    let mut grossura = vec![0.0f64; total];
    for i in 0..n {
        grossura[camada[i]] = grossura[camada[i]].max(espessura(i));
    }
    let mut inicio = vec![0.0f64; total];
    let mut cursor = 0.0;
    for c in 0..total {
        inicio[c] = cursor;
        cursor += grossura[c] + entre_camadas;
    }
    let mut posicoes = Vec::with_capacity(n);
    for i in 0..n {
        let ao_longo = xs[i] - larguras[i] / 2.0;
        let atraves = inicio[camada[i]] + (grossura[camada[i]] - espessura(i)) / 2.0;
        posicoes.push(if deitado {
            (atraves, ao_longo)
        } else {
            (ao_longo, atraves)
        });
    }
    let passagens = cadeias
        .iter()
        .map(|c| {
            c.iter()
                .map(|&f| {
                    let meio = inicio[camada_todos[f]] + grossura[camada_todos[f]] / 2.0;
                    if deitado {
                        (meio, xs[f])
                    } else {
                        (xs[f], meio)
                    }
                })
                .collect()
        })
        .collect();
    Camadas {
        posicoes,
        passagens,
    }
}

fn alcanca(n: usize, arestas: &[(usize, usize)], de: usize, para: usize) -> bool {
    let mut visto = vec![false; n];
    let mut pilha = vec![de];
    while let Some(u) = pilha.pop() {
        if u == para {
            return true;
        }
        if std::mem::replace(&mut visto[u], true) {
            continue;
        }
        pilha.extend(arestas.iter().filter(|e| e.0 == u).map(|e| e.1));
    }
    false
}
