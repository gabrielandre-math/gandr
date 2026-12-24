//! Grafos: vértices em círculo ou em camadas, com as arestas.

use super::*;

pub(super) fn grafo(
    m: &mut Montagem,
    x: f64,
    y: f64,
    vertices: &[Elemento],
    arestas: &[Aresta],
    dirigido: bool,
) {
    if vertices.is_empty() {
        vazio(m, x, y, "grafo vazio");
        return;
    }
    let chaves = chaves_de("g", vertices);
    let n = vertices.len();
    let raio = |i: usize| -> f64 {
        (largura_valor(&vertices[i].texto) / 2.0 + 9.0)
            .max(18.0)
            .round()
    };
    let rmax = (0..n).map(raio).fold(0.0, f64::max);
    let ligacoes: Vec<(usize, usize)> = arestas.iter().map(|a| (a.de, a.para)).collect();
    let por_camadas = if dirigido {
        camadas(n, &ligacoes)
    } else {
        None
    };
    let posicoes: Vec<(f64, f64)> = match por_camadas {
        Some(c) if n > 1 => {
            let largura_camada = c.iter().map(|(_, p)| p + 1).max().unwrap_or(1);
            let passo = 2.0 * rmax + 40.0;
            let mut por: Vec<usize> = vec![0; c.iter().map(|(k, _)| k + 1).max().unwrap_or(1)];
            for (k, _) in &c {
                por[*k] += 1;
            }
            c.iter()
                .map(|(k, p)| {
                    let deslocar = (largura_camada - por[*k]) as f64 * passo / 2.0;
                    (
                        x + rmax + deslocar + *p as f64 * passo,
                        y + rmax + 6.0 + *k as f64 * (2.0 * rmax + 50.0),
                    )
                })
                .collect()
        }
        _ if n == 1 => vec![(x + rmax, y + rmax + 6.0)],
        _ => {
            let r = ((2.0 * rmax + 34.0) * n as f64 / (2.0 * std::f64::consts::PI)).max(60.0);
            circulo(n, x + r + rmax, y + r + rmax + 6.0, r)
        }
    };
    for a in arestas {
        let (pa, pb) = (posicoes[a.de], posicoes[a.para]);
        let c = format!("{}>{}", chaves[a.de], chaves[a.para]);
        m.u(a.uso);
        if a.de == a.para {
            let (cx, cy) = pa;
            let r = raio(a.de);
            m.k(c.clone()).linha(
                vec![
                    (cx - r * 0.5, cy - r * 0.85),
                    (cx - r * 0.7, cy - r - 22.0),
                    (cx + r * 0.7, cy - r - 22.0),
                    (cx + r * 0.5, cy - r * 0.85),
                ],
                dirigido,
                false,
                a.marcas.clone(),
            );
            if let Some(p) = &a.peso {
                m.k(format!("{c}.w"));
                etiqueta(m, cx, cy - r - 22.0, p);
            }
            continue;
        }
        // Duas arestas opostas num grafo dirigido não se sobrepõem.
        let oposta = dirigido && arestas.iter().any(|b| b.de == a.para && b.para == a.de);
        let (mut a0, mut a1) = encurtar(pa, pb, raio(a.de), raio(a.para));
        if oposta {
            let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
            let d = (dx * dx + dy * dy).sqrt().max(0.001);
            let (nx, ny) = (-dy / d * 5.0, dx / d * 5.0);
            a0 = (a0.0 + nx, a0.1 + ny);
            a1 = (a1.0 + nx, a1.1 + ny);
        }
        m.k(c.clone())
            .linha(vec![a0, a1], dirigido, false, a.marcas.clone());
        if let Some(p) = &a.peso {
            m.k(format!("{c}.w"));
            etiqueta(m, (a0.0 + a1.0) / 2.0, (a0.1 + a1.1) / 2.0, p);
        }
    }
    for (i, v) in vertices.iter().enumerate() {
        m.k(chaves[i].clone())
            .circulo(posicoes[i].0, posicoes[i].1, raio(i), v);
        nomes_do_no(
            m,
            posicoes[i].0,
            posicoes[i].1 + raio(i) + 13.0,
            v,
            &chaves[i],
        );
    }
}

pub(super) fn etiqueta(m: &mut Montagem, cx: f64, cy: f64, t: &str) {
    let w = largura_texto(t, 11.0) + 8.0;
    m.empurrar(Peca::Caixa {
        x: cx - w / 2.0,
        y: cy - 8.0,
        largura: w,
        altura: 16.0,
        texto: t.to_string(),
        marcas: Vec::new(),
        tipo: TipoCaixa::Etiqueta,
    });
}
