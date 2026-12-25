//! Disposição dos desenhos: árvore (contornos à moda de Reingold e Tilford,
//! na versão simples), grafo em círculo, por camadas ou em grade.

use super::Arvore;

/// Onde cada nó da árvore fica: o centro na horizontal (em unidades: colunas
/// no texto, pixels no SVG) e o nível (0 é a raiz).
#[derive(Debug, Clone, PartialEq)]
pub struct PosicaoArvore {
    pub x: Vec<i64>,
    pub nivel: Vec<usize>,
    /// Largura total ocupada (de 0 a `largura - 1`).
    pub largura: i64,
    pub niveis: usize,
    /// Pai de cada nó (`None` nas raízes e nos nós fora da árvore).
    pub pai: Vec<Option<usize>>,
}

/// Extensão de um rótulo de largura `w` em volta do centro (inclusiva).
pub fn extensao(w: i64) -> (i64, i64) {
    let w = w.max(1);
    let esq = (w - 1) / 2;
    (-esq, w - 1 - esq)
}

struct Disposicao<'a> {
    arv: &'a Arvore,
    /// Quanto cada nó ocupa à esquerda e à direita do centro.
    folga: &'a dyn Fn(usize) -> (i64, i64),
    separacao: i64,
    fantasma: i64,
    /// Deslocamento de cada nó em relação ao pai.
    desloc: Vec<i64>,
}

impl Disposicao<'_> {
    /// Junta subárvores lado a lado (da esquerda para a direita), o mais perto
    /// possível sem que se encostem em nenhum nível. Devolve o contorno
    /// juntado e o deslocamento de cada uma.
    fn juntar(&self, contornos: &[Vec<(i64, i64)>]) -> (Vec<(i64, i64)>, Vec<i64>) {
        let mut acc: Vec<(i64, i64)> = Vec::new();
        let mut desl: Vec<i64> = Vec::new();
        for (k, c) in contornos.iter().enumerate() {
            let off = if k == 0 {
                0
            } else {
                let mut o = desl[k - 1] + 1;
                for d in 0..acc.len().min(c.len()) {
                    o = o.max(acc[d].1 + self.separacao + 1 - c[d].0);
                }
                o
            };
            desl.push(off);
            for (d, &(a, b)) in c.iter().enumerate() {
                let (a, b) = (a + off, b + off);
                if d < acc.len() {
                    acc[d].0 = acc[d].0.min(a);
                    acc[d].1 = acc[d].1.max(b);
                } else {
                    acc.push((a, b));
                }
            }
        }
        (acc, desl)
    }

    /// Contorno da subárvore de `i`, relativo ao centro de `i`.
    fn subarvore(&mut self, i: usize) -> Vec<(i64, i64)> {
        let eu = (self.folga)(i);
        let filhos = self.arv.nos[i].filhos.clone();
        if filhos.iter().all(|f| f.is_none()) {
            return vec![eu];
        }
        let mut quem: Vec<Option<usize>> = Vec::new();
        let mut contornos = Vec::new();
        for f in filhos {
            match f {
                Some(j) => {
                    contornos.push(self.subarvore(j));
                    quem.push(Some(j));
                }
                None if self.arv.binaria => {
                    contornos.push(vec![extensao(self.fantasma)]);
                    quem.push(None);
                }
                None => {}
            }
        }
        let (acc, desl) = self.juntar(&contornos);
        let px = (desl[0] + desl[desl.len() - 1]).div_euclid(2);
        for (k, q) in quem.iter().enumerate() {
            if let Some(j) = q {
                self.desloc[*j] = desl[k] - px;
            }
        }
        let mut r = vec![eu];
        r.extend(acc.iter().map(|(a, b)| (a - px, b - px)));
        r
    }
}

/// Dispõe a árvore (ou floresta): `largura(i)` é a largura do rótulo do nó
/// `i`, `separacao` o espaço mínimo entre vizinhos e `fantasma` a largura
/// reservada para o filho que falta numa árvore binária (para o filho que
/// existe ficar do lado certo).
pub fn dispor_arvore(
    arv: &Arvore,
    largura: &dyn Fn(usize) -> i64,
    separacao: i64,
    fantasma: i64,
) -> PosicaoArvore {
    dispor_com_folga(arv, &|i| extensao(largura(i)), separacao, fantasma)
}

/// Como [`dispor_arvore`], com um espaço para cada lado do nó (o nome de uma
/// variável só pede lugar do lado em que está).
pub fn dispor_com_folga(
    arv: &Arvore,
    folga: &dyn Fn(usize) -> (i64, i64),
    separacao: i64,
    fantasma: i64,
) -> PosicaoArvore {
    let n = arv.nos.len();
    let mut d = Disposicao {
        arv,
        folga,
        separacao,
        fantasma,
        desloc: vec![0; n],
    };
    let contornos: Vec<Vec<(i64, i64)>> = arv.raizes.iter().map(|&r| d.subarvore(r)).collect();
    let (_, desl) = d.juntar(&contornos);
    let mut x = vec![0i64; n];
    let mut nivel = vec![0usize; n];
    let mut pai = vec![None; n];
    let mut pilha: Vec<(usize, i64, usize)> = arv
        .raizes
        .iter()
        .zip(desl.iter())
        .map(|(&r, &o)| (r, o, 0))
        .collect();
    let mut alcancados = vec![false; n];
    while let Some((i, xi, nv)) = pilha.pop() {
        if std::mem::replace(&mut alcancados[i], true) {
            continue;
        }
        x[i] = xi;
        nivel[i] = nv;
        for f in arv.nos[i].filhos.iter().flatten() {
            pai[*f] = Some(i);
            pilha.push((*f, xi + d.desloc[*f], nv + 1));
        }
    }
    let mut minimo = i64::MAX;
    let mut maximo = i64::MIN;
    for i in (0..n).filter(|&i| alcancados[i]) {
        let (a, b) = folga(i);
        minimo = minimo.min(x[i] + a);
        maximo = maximo.max(x[i] + b);
    }
    if minimo == i64::MAX {
        return PosicaoArvore {
            x,
            nivel,
            largura: 0,
            niveis: 0,
            pai,
        };
    }
    for xi in x.iter_mut() {
        *xi -= minimo;
    }
    let niveis = (0..n)
        .filter(|&i| alcancados[i])
        .map(|i| nivel[i] + 1)
        .max()
        .unwrap_or(0);
    PosicaoArvore {
        x,
        nivel,
        largura: maximo - minimo + 1,
        niveis,
        pai,
    }
}

/// Posições de `n` pontos num círculo de raio `r` em volta de `(cx, cy)`,
/// começando no alto e seguindo no sentido do relógio.
pub fn circulo(n: usize, cx: f64, cy: f64, r: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let a = -std::f64::consts::FRAC_PI_2 + 2.0 * std::f64::consts::PI * i as f64 / n as f64;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

/// Camadas de um grafo dirigido sem ciclos: a camada de cada vértice é o
/// maior caminho até ele desde uma fonte; dentro da camada, a ordem segue a
/// média das posições dos vizinhos de cima. `None` se o grafo tem ciclo.
pub fn camadas(n: usize, arestas: &[(usize, usize)]) -> Option<Vec<(usize, usize)>> {
    let mut grau = vec![0usize; n];
    let mut saem: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in arestas {
        if a == b {
            return None;
        }
        grau[b] += 1;
        saem[a].push(b);
    }
    let mut fila: Vec<usize> = (0..n).filter(|&i| grau[i] == 0).collect();
    let mut camada = vec![0usize; n];
    let mut ordem = Vec::new();
    let mut k = 0;
    while k < fila.len() {
        let a = fila[k];
        k += 1;
        ordem.push(a);
        for &b in &saem[a] {
            camada[b] = camada[b].max(camada[a] + 1);
            grau[b] -= 1;
            if grau[b] == 0 {
                fila.push(b);
            }
        }
    }
    if ordem.len() < n {
        return None;
    }
    let total = camada.iter().max().map_or(0, |m| m + 1);
    let mut por_camada: Vec<Vec<usize>> = vec![Vec::new(); total];
    for (i, &c) in camada.iter().enumerate() {
        por_camada[c].push(i);
    }
    let mut posicao = vec![0usize; n];
    for (c, grupo) in por_camada.iter_mut().enumerate() {
        if c > 0 {
            let media = |v: usize| -> f64 {
                let de: Vec<f64> = arestas
                    .iter()
                    .filter(|(_, b)| *b == v)
                    .map(|(a, _)| posicao[*a] as f64)
                    .collect();
                if de.is_empty() {
                    v as f64
                } else {
                    de.iter().sum::<f64>() / de.len() as f64
                }
            };
            grupo.sort_by(|a, b| media(*a).total_cmp(&media(*b)).then(a.cmp(b)));
        }
        for (p, &v) in grupo.iter().enumerate() {
            posicao[v] = p;
        }
    }
    Some((0..n).map(|i| (camada[i], posicao[i])).collect())
}

/// Tenta pôr os vértices numa grade de modo que toda aresta ligue duas
/// células vizinhas (na horizontal ou na vertical). Serve para caminhos,
/// ciclos pequenos e grades; `None` quando não cabe assim.
pub fn grade(n: usize, ligacoes: &[(usize, usize)]) -> Option<Vec<(i64, i64)>> {
    if n == 0 || n > 16 {
        return None;
    }
    let mut viz: Vec<Vec<usize>> = vec![Vec::new(); n];
    for &(a, b) in ligacoes {
        if a == b {
            return None;
        }
        if !viz[a].contains(&b) {
            viz[a].push(b);
            viz[b].push(a);
        }
    }
    if viz.iter().any(|v| v.len() > 4) {
        return None;
    }
    let mut pos: Vec<Option<(i64, i64)>> = vec![None; n];
    let ocupada = |pos: &[Option<(i64, i64)>], c: (i64, i64)| pos.contains(&Some(c));
    let mut coluna_livre = 0i64;
    for inicio in 0..n {
        if pos[inicio].is_some() {
            continue;
        }
        pos[inicio] = Some((coluna_livre, 0));
        let mut fila = vec![inicio];
        let mut k = 0;
        while k < fila.len() {
            let u = fila[k];
            k += 1;
            let (ux, uy) = pos[u]?;
            for &v in &viz[u] {
                if pos[v].is_some() {
                    continue;
                }
                let candidatas = [(ux + 1, uy), (ux, uy + 1), (ux - 1, uy), (ux, uy - 1)];
                let escolhida = candidatas.into_iter().find(|&c| {
                    if ocupada(&pos, c) || c.0 < coluna_livre || c.1 < 0 {
                        return false;
                    }
                    viz[v].iter().all(|&w| match pos[w] {
                        Some((wx, wy)) => (wx - c.0).abs() + (wy - c.1).abs() == 1,
                        None => true,
                    })
                });
                let c = escolhida?;
                // Um vizinho já posto encostado na célula sem aresta é aceito;
                // os outros vizinhos ainda não postos precisam de lugar depois.
                pos[v] = Some(c);
                fila.push(v);
            }
        }
        coluna_livre = pos.iter().flatten().map(|p| p.0).max().unwrap_or(0) + 2;
    }
    // Toda aresta liga células vizinhas?
    for &(a, b) in ligacoes {
        let (pa, pb) = (pos[a]?, pos[b]?);
        if (pa.0 - pb.0).abs() + (pa.1 - pb.1).abs() != 1 {
            return None;
        }
    }
    let minx = pos.iter().flatten().map(|p| p.0).min()?;
    let miny = pos.iter().flatten().map(|p| p.1).min()?;
    Some(
        pos.iter()
            .map(|p| {
                let (x, y) = p.unwrap_or((0, 0));
                (x - minx, y - miny)
            })
            .collect(),
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::desenho::{Elemento, No};

    fn no(t: &str, filhos: Vec<Option<usize>>) -> No {
        No {
            uso_ligacao: Default::default(),
            el: Elemento::novo(t),
            filhos,
        }
    }

    #[test]
    fn arvore_binaria_sem_sobreposicao() {
        // 8 com filhos 3 e 10; 3 com 1 e 6; 10 só com a direita 14.
        let arv = Arvore {
            voltas: Vec::new(),
            irmao: None,
            nos: vec![
                no("8", vec![Some(1), Some(2)]),
                no("3", vec![Some(3), Some(4)]),
                no("10", vec![None, Some(5)]),
                no("1", vec![None, None]),
                no("6", vec![None, None]),
                no("14", vec![None, None]),
            ],
            raizes: vec![0],
            binaria: true,
            do_passo: false,
        };
        let w = |i: usize| arv.nos[i].el.texto.chars().count() as i64;
        let p = dispor_arvore(&arv, &w, 1, 1);
        assert_eq!(p.niveis, 3);
        // A raiz fica entre os filhos e o filho único da direita fica à direita.
        assert!(p.x[1] < p.x[0] && p.x[0] < p.x[2]);
        assert!(p.x[5] > p.x[2]);
        // Nenhum par do mesmo nível se encosta.
        for a in 0..6 {
            for b in 0..6 {
                if a != b && p.nivel[a] == p.nivel[b] && p.x[a] < p.x[b] {
                    let (_, fa) = extensao(w(a));
                    let (ib, _) = extensao(w(b));
                    assert!(p.x[a] + fa + 1 < p.x[b] + ib, "{a} e {b} se encostam");
                }
            }
        }
    }

    #[test]
    fn floresta_lado_a_lado() {
        let arv = Arvore {
            voltas: Vec::new(),
            irmao: None,
            nos: vec![no("0", vec![Some(1)]), no("1", vec![]), no("2", vec![])],
            raizes: vec![0, 2],
            binaria: false,
            do_passo: false,
        };
        let p = dispor_arvore(&arv, &|_| 1, 2, 1);
        assert_eq!(p.x[0], p.x[1]);
        assert!(p.x[2] >= p.x[0] + 3);
        assert_eq!(p.pai[1], Some(0));
    }

    #[test]
    fn camadas_de_um_dag_e_ciclo() {
        let c = camadas(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]).unwrap();
        assert_eq!(c[0].0, 0);
        assert_eq!(c[3].0, 2);
        assert!(camadas(2, &[(0, 1), (1, 0)]).is_none());
    }

    #[test]
    fn grade_de_um_caminho_e_de_um_ciclo_de_quatro() {
        let g = grade(3, &[(0, 1), (1, 2)]).unwrap();
        assert_eq!(g, vec![(0, 0), (1, 0), (2, 0)]);
        assert!(grade(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]).is_some());
        // Triângulo não cabe numa grade.
        assert!(grade(3, &[(0, 1), (1, 2), (2, 0)]).is_none());
    }
}
