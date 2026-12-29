//! Grafos: cada vértice no lugar que [`plano`] escolhe, as arestas retas (com
//! uma curva quando nada mais desvia de um vértice), os pesos onde há espaço e
//! os nomes das variáveis ao lado do vértice que elas guardam.

use super::plano::{corta, dispor, encosta, Forma, Ponto};
use super::*;

/// Textos até este tamanho cabem num círculo; os maiores vão numa caixa.
const NO_CIRCULO: usize = 4;
/// Espaço entre os nomes de duas variáveis do mesmo vértice.
const ENTRE_NOMES: f64 = 6.0;
/// Meia altura de um peso e de um nome de variável.
const MEIA_LETRA: f64 = 8.0;

pub(super) fn grafo(
    m: &mut Montagem,
    x: f64,
    y: f64,
    vertices: &[Elemento],
    arestas: &[Aresta],
    dirigido: bool,
) {
    let sobra = vertices.last().filter(|v| v.resto);
    let vertices = &vertices[..vertices.len() - usize::from(sobra.is_some())];
    if vertices.is_empty() {
        vazio(m, x, y, "grafo vazio");
        return;
    }
    let chaves = chaves_de("g", vertices);
    let maior = vertices.iter().map(|v| v.texto.chars().count()).max();
    let redondo = maior.unwrap_or(0) <= NO_CIRCULO;
    let largura = vertices
        .iter()
        .map(|v| largura_valor(&v.texto))
        .fold(0.0, f64::max);
    let forma = if redondo {
        let r = (largura / 2.0 + 9.0).max(18.0).round();
        Forma {
            rx: r,
            ry: r,
            redondo,
        }
    } else {
        Forma {
            rx: ((largura + 22.0) / 2.0).round(),
            ry: ALTURA / 2.0,
            redondo,
        }
    };
    // embaixo de cada vértice, o que o programa anota nele (`nivel 2`)
    let linhas_de = |v: &Elemento| -> Vec<String> {
        let t = v
            .rotulo
            .as_deref()
            .filter(|_| v.anotado)
            .unwrap_or_default();
        t.lines().map(str::to_string).collect()
    };
    let anotado = vertices.iter().map(|v| linhas_de(v).len()).max();
    let anotado = anotado.unwrap_or(0) as f64 * 13.0;
    let largo = vertices
        .iter()
        .flat_map(linhas_de)
        .map(|l| largura_texto(&l, 14.0) / 2.0)
        .fold(0.0, f64::max);
    let com_rotulo = Forma {
        rx: forma.rx.max(largo),
        ry: forma.ry + anotado / 2.0,
        redondo: forma.redondo && anotado == 0.0,
    };
    let pesos = arestas
        .iter()
        .map(|a| {
            let escritos = a.pontas.iter().chain(&a.peso).filter(|t| !t.is_empty());
            escritos.map(|t| largura_texto(t, 12.0) + 8.0).sum()
        })
        .fold(0.0, f64::max);
    let ligacoes: Vec<(usize, usize)> = arestas.iter().map(|a| (a.de, a.para)).collect();
    // em cima fica o espaço do nome de uma variável, com ou sem nome agora:
    // o desenho não muda de tamanho quando ela aparece
    let topo = y + 14.0;
    let pontos: Vec<Ponto> = dispor(vertices.len(), &ligacoes, dirigido, com_rotulo, pesos)
        .into_iter()
        .map(|p| (x + p.0, topo + p.1 - anotado / 2.0))
        .collect();
    let direita = pontos.iter().map(|p| p.0).fold(0.0, f64::max) + com_rotulo.rx;
    let fundo = pontos.iter().map(|p| p.1).fold(0.0, f64::max) + forma.ry;
    m.ocupar(direita, fundo + anotado + 16.0);

    let mut linhas: Vec<Vec<Ponto>> = Vec::with_capacity(arestas.len());
    for a in arestas {
        let oposta =
            dirigido && a.de != a.para && arestas.iter().any(|b| b.de == a.para && b.para == a.de);
        linhas.push(if a.de == a.para {
            laco(&pontos, &linhas, a.de, forma, (x, topo))
        } else {
            tracado(&pontos, a, forma, oposta)
        });
    }
    for (a, pts) in arestas.iter().zip(&linhas) {
        m.u(a.uso);
        m.k(format!("{}>{}", chaves[a.de], chaves[a.para])).linha(
            pts.clone(),
            dirigido,
            false,
            a.marcas.clone(),
        );
    }
    let mut ocupados: Vec<(Ponto, f64)> = Vec::new();
    for (i, a) in arestas.iter().enumerate() {
        let Some(p) = &a.peso else { continue };
        let w = largura_texto(p, 12.0) + 8.0;
        let oposta = dirigido && arestas.iter().any(|b| b.de == a.para && b.para == a.de);
        let em = lugar_do_peso(&linhas, i, w, oposta, &pontos, forma, &ocupados);
        ocupados.push((em, w / 2.0));
        m.u(a.uso);
        m.k(format!("{}>{}.w", chaves[a.de], chaves[a.para]));
        etiqueta(m, em.0, em.1, p);
    }
    // o que a ligação diz de um lado só fica encostado nesse lado
    for (i, a) in arestas.iter().enumerate() {
        for (k, t) in a.pontas.iter().enumerate().filter(|(_, t)| !t.is_empty()) {
            let v = [a.de, a.para][k];
            let abaixo = 13.0 * linhas_de(&vertices[v]).len() as f64;
            let (em, ancora) = lugar_da_ponta(&linhas[i], k == 1, abaixo);
            m.u(a.uso);
            m.k(format!(
                "{}>{}.{}",
                chaves[a.de],
                chaves[a.para],
                ["a", "b"][k]
            ))
            .texto(em.0, em.1, t, ancora, true);
        }
    }
    for (i, v) in vertices.iter().enumerate() {
        let (cx, cy) = pontos[i];
        m.k(chaves[i].clone());
        if redondo {
            m.circulo(cx, cy, forma.rx, v);
        } else {
            m.caixa(cx - forma.rx, cy - forma.ry, 2.0 * forma.rx, ALTURA, v);
        }
    }
    for (i, v) in vertices.iter().enumerate() {
        for (k, linha) in linhas_de(v).iter().enumerate() {
            let em = (pontos[i].0, pontos[i].1 + forma.ry + 13.0 + k as f64 * 13.0);
            ocupados.push(((em.0, em.1 - 4.0), largura_texto(linha, 14.0) / 2.0));
            m.k(format!("{}.r{k}", chaves[i]))
                .texto(em.0, em.1, linha, "middle", true);
        }
    }
    for (i, v) in vertices.iter().enumerate() {
        if v.nomes.is_empty() {
            continue;
        }
        let caixas = lugar_dos_nomes(
            &v.nomes,
            pontos[i],
            forma,
            &linhas,
            &pontos,
            &ocupados,
            (x - 10.0, y - 4.0, fundo + 18.0),
        );
        for (nome, em) in v.nomes.iter().zip(caixas) {
            ocupados.push((em, largura_do_nome(nome) / 2.0));
            m.nomes.push((nome.to_string(), chaves[i].clone()));
            m.k(format!("nome:{nome}"))
                .rotulo(em.0, em.1 + 4.0, nome, "middle");
        }
    }
    if let Some(s) = sobra {
        let baixo = m.max_y + 14.0;
        m.k("sobra").texto(x, baixo, &s.texto, "start", true);
    }
}

fn largura_do_nome(nome: &str) -> f64 {
    nome.chars().count() as f64 * 7.3 + 4.0
}

/// Onde a reta do centro `c` até `para` sai do vértice.
fn borda(c: Ponto, para: Ponto, f: Forma) -> Ponto {
    let (dx, dy) = (para.0 - c.0, para.1 - c.1);
    let d = (dx * dx + dy * dy).sqrt().max(0.001);
    let t = if f.redondo {
        f.rx / d
    } else {
        (f.rx / dx.abs().max(1e-6)).min(f.ry / dy.abs().max(1e-6))
    };
    (c.0 + dx * t, c.1 + dy * t)
}

/// A linha de uma aresta entre dois vértices diferentes.
fn tracado(pontos: &[Ponto], a: &Aresta, f: Forma, oposta: bool) -> Vec<Ponto> {
    let (pa, pb) = (pontos[a.de], pontos[a.para]);
    let livre = |pts: &[Ponto]| {
        !(0..pontos.len()).any(|v| {
            v != a.de
                && v != a.para
                && pts
                    .windows(2)
                    .any(|t| encosta(t[0], t[1], pontos[v], f, 4.0))
        })
    };
    let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
    let d = (dx * dx + dy * dy).sqrt().max(0.001);
    let normal = (-dy / d, dx / d);
    // ida e volta num grafo dirigido são duas linhas, uma de cada lado
    let desvio = if oposta { 6.0 } else { 0.0 };
    let mover = |p: Ponto, k: f64| (p.0 + normal.0 * k, p.1 + normal.1 * k);
    let reta = vec![
        mover(borda(pa, pb, f), desvio),
        mover(borda(pb, pa, f), desvio),
    ];
    if livre(&reta) {
        return reta;
    }
    // uma curva para o lado que desvia mais cedo
    let desvios = [0.1, 0.16, 0.22, 0.28, 0.35, 0.43, 0.52, 0.62, 0.75];
    let curvas = desvios
        .into_iter()
        .flat_map(|k| [k, -k])
        .flat_map(|k| [0.5, 0.25, 0.75].map(|t| (k, t)));
    for (k, t) in curvas {
        let meio = mover((pa.0 + dx * t, pa.1 + dy * t), 2.0 * k * d);
        let (ini, fim) = (borda(pa, meio, f), borda(pb, meio, f));
        let curva: Vec<Ponto> = (0..=14)
            .map(|i| {
                let t = i as f64 / 14.0;
                let q = |a: f64, b: f64, c: f64| {
                    (1.0 - t).powi(2) * a + 2.0 * t * (1.0 - t) * b + t * t * c
                };
                (q(ini.0, meio.0, fim.0), q(ini.1, meio.1, fim.1))
            })
            .collect();
        if livre(&curva) {
            return curva;
        }
    }
    reta
}

/// A volta de uma aresta de um vértice para ele mesmo, no canto mais livre.
fn laco(pontos: &[Ponto], linhas: &[Vec<Ponto>], v: usize, f: Forma, canto: Ponto) -> Vec<Ponto> {
    let (cx, cy) = pontos[v];
    let r = 11.0;
    let volta = |lado_x: f64, lado_y: f64| -> Vec<Ponto> {
        // um círculo que sai do canto do vértice
        let k = if f.redondo { f.rx * 0.74 } else { 0.0 };
        let (ox, oy) = if f.redondo {
            (cx + lado_x * (k + 7.0), cy + lado_y * (k + 7.0))
        } else {
            (cx + lado_x * (f.rx - 14.0), cy + lado_y * (f.ry + 6.0))
        };
        let meio = lado_y.atan2(lado_x);
        (0..=12)
            .map(|i| {
                let a = meio + std::f64::consts::PI * 0.72 * (i as f64 / 6.0 - 1.0);
                (ox + r * a.cos(), oy + r * a.sin())
            })
            .collect()
    };
    let cantos = [(1.0, -1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let preco = |pts: &Vec<Ponto>| -> usize {
        let (ox, oy) = pts[6];
        let fora = pts
            .iter()
            .any(|p| p.0 < canto.0 - 8.0 || p.1 < canto.1 - 12.0);
        usize::from(fora) * 4
            + linhas
                .iter()
                .flat_map(|l| l.windows(2))
                .filter(|t| corta(t[0], t[1], (ox, oy), r, r))
                .count()
            + pontos
                .iter()
                .enumerate()
                .filter(|(i, p)| {
                    *i != v && (p.0 - ox).abs() < f.rx + r && (p.1 - oy).abs() < f.ry + r
                })
                .count()
                * 3
    };
    cantos
        .iter()
        .map(|&(a, b)| volta(a, b))
        .min_by_key(preco)
        .unwrap_or_default()
}

/// Dois retângulos pelo centro, com a meia largura de cada um.
fn colidem(a: Ponto, wa: f64, ha: f64, b: Ponto, wb: f64, hb: f64) -> bool {
    (a.0 - b.0).abs() < wa + wb && (a.1 - b.1).abs() < ha + hb
}

/// O ponto da linha em que o peso não fica em cima de outra coisa, o mais
/// perto do meio.
fn lugar_do_peso(
    linhas: &[Vec<Ponto>],
    qual: usize,
    w: f64,
    oposta: bool,
    pontos: &[Ponto],
    f: Forma,
    ocupados: &[(Ponto, f64)],
) -> Ponto {
    let pts = &linhas[qual];
    let em = |t: f64| -> Ponto {
        let total = (pts.len() - 1) as f64 * t;
        let i = (total as usize).min(pts.len() - 2);
        let r = total - i as f64;
        let (a, b) = (pts[i], pts[i + 1]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        // na ida e volta, cada peso do lado de fora da linha dele
        let k = if oposta { 7.0 } else { 0.0 } / (dx * dx + dy * dy).sqrt().max(0.001);
        (a.0 + dx * r - dy * k, a.1 + dy * r + dx * k)
    };
    let meia = w / 2.0;
    let preco = |p: Ponto| -> usize {
        let vertices = pontos
            .iter()
            .filter(|c| colidem(p, meia, MEIA_LETRA, **c, f.rx + 1.0, f.ry + 1.0))
            .count();
        let pesos = ocupados
            .iter()
            .filter(|(o, m)| colidem(p, meia, MEIA_LETRA, *o, *m + 2.0, MEIA_LETRA))
            .count();
        let cortes = linhas
            .iter()
            .enumerate()
            .filter(|(i, l)| {
                *i != qual && l.windows(2).any(|t| corta(t[0], t[1], p, meia, MEIA_LETRA))
            })
            .count();
        vertices * 8 + pesos * 8 + cortes
    };
    [
        0.5, 0.44, 0.56, 0.38, 0.62, 0.32, 0.68, 0.26, 0.74, 0.2, 0.8,
    ]
    .into_iter()
    .map(em)
    .min_by_key(|p| preco(*p))
    .unwrap_or_default()
}

/// Onde escrever o texto de uma ponta da linha: em cima dela, quando ela é
/// deitada, ou do lado, quando desce, depois do que está anotado no vértice.
fn lugar_da_ponta(linha: &[Ponto], no_fim: bool, anotado: f64) -> (Ponto, &'static str) {
    let n = linha.len();
    let (p, q) = match no_fim {
        true => (linha[n - 1], linha[n - 2]),
        false => (linha[0], linha[1]),
    };
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    if dx.abs() > dy.abs() {
        let ancora = if dx > 0.0 { "start" } else { "end" };
        return (
            (p.0 + 5.0 * dx.signum(), p.1 + dy / dx.abs() * 5.0 - 5.0),
            ancora,
        );
    }
    let anda = if dy > 0.0 { 13.0 + anotado } else { -6.0 };
    let x = p.0 + dx / dy.abs().max(1.0) * anda.abs();
    ((x + 6.0, p.1 + anda), "start")
}

/// O centro de cada nome de variável de um vértice: embaixo, em cima ou ao
/// lado, onde não cruza ligação nem encosta em nada.
fn lugar_dos_nomes(
    nomes: &[crate::Txt],
    c: Ponto,
    f: Forma,
    linhas: &[Vec<Ponto>],
    pontos: &[Ponto],
    ocupados: &[(Ponto, f64)],
    // esquerda, alto e fundo do espaço do desenho
    quadro: (f64, f64, f64),
) -> Vec<Ponto> {
    let n = nomes.len() as f64;
    let larguras: Vec<f64> = nomes.iter().map(|n| largura_do_nome(n)).collect();
    let maior = larguras.iter().copied().fold(0.0, f64::max);
    let bloco = |dx: f64, dy: f64| -> Vec<Ponto> {
        if dy == 0.0 {
            // ao lado, um embaixo do outro
            return (0..nomes.len())
                .map(|k| {
                    let x = c.0 + dx * (f.rx + 4.0 + maior / 2.0);
                    (x, c.1 + (k as f64 - (n - 1.0) / 2.0) * 13.0)
                })
                .collect();
        }
        // em cima ou embaixo, na mesma linha
        let y = if dy > 0.0 {
            c.1 + f.ry + 10.0
        } else {
            c.1 - f.ry - 10.0
        };
        let total: f64 = larguras.iter().sum::<f64>() + (n - 1.0) * ENTRE_NOMES;
        let mut x = c.0 + dx * (f.rx * 0.6 + total / 2.0) - total / 2.0;
        larguras
            .iter()
            .map(|w| {
                let p = (x + w / 2.0, y);
                x += w + ENTRE_NOMES;
                p
            })
            .collect()
    };
    let preco = |ps: &Vec<Ponto>| -> usize {
        ps.iter()
            .zip(&larguras)
            .map(|(p, w)| {
                let meia = w / 2.0;
                // à esquerda e em cima o nome sairia do quadro; embaixo o
                // quadro cresce, melhor que cruzar uma ligação
                let cortado = p.0 - meia < quadro.0 || p.1 - 7.0 < quadro.1;
                let cresce = p.1 + 7.0 > quadro.2;
                let cortes = linhas
                    .iter()
                    .filter(|l| l.windows(2).any(|t| corta(t[0], t[1], *p, meia, 8.0)))
                    .count();
                let vertices = pontos
                    .iter()
                    .filter(|v| colidem(*p, meia, 6.0, **v, f.rx, f.ry))
                    .count();
                let outros = ocupados
                    .iter()
                    .filter(|(o, m)| colidem(*p, meia, 7.0, *o, *m, 7.0))
                    .count();
                usize::from(cortado) * 20
                    + usize::from(cresce) * 2
                    + cortes * 5
                    + vertices * 12
                    + outros * 9
            })
            .sum()
    };
    [
        (0.0, 1.0),
        (0.0, -1.0),
        (1.0, 0.0),
        (-1.0, 0.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (1.0, -1.0),
        (-1.0, -1.0),
    ]
    .into_iter()
    .map(|(dx, dy)| bloco(dx, dy))
    .min_by_key(preco)
    .unwrap_or_default()
}

pub(super) fn etiqueta(m: &mut Montagem, cx: f64, cy: f64, t: &str) {
    let w = largura_texto(t, 12.0) + 8.0;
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
