//! Árvores e florestas: círculos ligados, de cima para baixo.

use super::*;

/// Árvore (ou floresta) com círculos; devolve a altura usada. `chaves` tem
/// uma por nó de `a.nos`.
pub(super) fn arvore(
    m: &mut Montagem,
    x: f64,
    y: f64,
    a: &Arvore,
    chaves: &[String],
    vazia: &str,
) -> f64 {
    if a.raizes.is_empty() {
        vazio(m, x, y, vazia);
        return ALTURA;
    }
    let raio = |i: usize| -> f64 {
        (largura_valor(&a.nos[i].el.texto) / 2.0 + 9.0)
            .max(16.0)
            .round()
    };
    let larg = |i: usize| (2.0 * raio(i)) as i64;
    let p = dispor_arvore(a, &larg, 14, 32);
    // um valor comprido faz um círculo grande: os níveis se afastam para nada encostar nem sair do quadro
    let maior = (0..a.nos.len()).map(raio).fold(18.0, f64::max);
    let entre = (2.0 * maior + 24.0).max(64.0);
    let nivel_y = |n: usize| y + maior + n as f64 * entre;
    let alcancado: Vec<bool> = (0..a.nos.len())
        .map(|i| a.raizes.contains(&i) || p.pai[i].is_some())
        .collect();
    for i in (0..a.nos.len()).filter(|&i| alcancado[i]) {
        if let Some(pai) = p.pai[i] {
            let (x0, y0) = (x + p.x[pai] as f64, nivel_y(p.nivel[pai]));
            let (x1, y1) = (x + p.x[i] as f64, nivel_y(p.nivel[i]));
            let (a0, a1) = encurtar((x0, y0), (x1, y1), raio(pai), raio(i));
            m.u(a.nos[i].uso_ligacao);
            m.k(format!("{}>{}", chaves[pai], chaves[i])).linha(
                vec![a0, a1],
                false,
                false,
                Vec::new(),
            );
        }
    }
    for i in (0..a.nos.len()).filter(|&i| alcancado[i]) {
        let (cx, cy) = (x + p.x[i] as f64, nivel_y(p.nivel[i]));
        let r = raio(i);
        m.k(chaves[i].clone()).circulo(cx, cy, r, &a.nos[i].el);
        nomes_do_no(m, cx, cy + r + 13.0, &a.nos[i].el, &chaves[i]);
        if a.nos[i].el.cor.is_none() {
            if let Some(rot) = &a.nos[i].el.rotulo {
                m.k(format!("{}.r", chaves[i])).texto(
                    cx + r * 0.75,
                    cy - r * 0.75,
                    rot,
                    "start",
                    true,
                );
            }
        }
    }
    (p.niveis as f64 - 1.0) * entre + 2.0 * maior + 18.0
}

/// Os pontos de uma linha entre dois círculos, sem entrar neles.
pub(super) fn encurtar(a: (f64, f64), b: (f64, f64), ra: f64, rb: f64) -> ((f64, f64), (f64, f64)) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = (dx * dx + dy * dy).sqrt().max(0.001);
    let (ux, uy) = (dx / d, dy / d);
    (
        (a.0 + ux * ra, a.1 + uy * ra),
        (b.0 - ux * rb, b.1 - uy * rb),
    )
}

/// As variáveis que apontam para um nó redondo, embaixo dele, uma por linha.
pub(super) fn nomes_do_no(m: &mut Montagem, cx: f64, y: f64, el: &Elemento, chave: &str) {
    for (k, nome) in el.nomes.iter().enumerate() {
        m.nomes.push((nome.to_string(), chave.to_string()));
        m.k(format!("nome:{nome}"))
            .rotulo(cx, y + k as f64 * 13.0, nome, "middle");
    }
}
