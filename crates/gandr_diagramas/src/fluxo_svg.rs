//! Fluxograma desenhado em SVG: camadas de cima para baixo, arestas em ângulo
//! reto e as voltas dos laços por corredores à esquerda.

use crate::camadas;
use crate::fluxo::{Forma, Grafo};
use crate::svg::{self, largura_texto, CAIXA, FUNDO, TAMANHO, TINTA, VERDE};
use crate::texto::xml;
use std::fmt::Write;

const LINHA: f64 = 18.0;
const ENTRE_CAMADAS: f64 = 44.0;
const FOLGA: f64 = 36.0;
const MARGEM: f64 = 24.0;
const FANTASMA: f64 = 8.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Porta {
    Baixo,
    Direita,
}

struct Medida {
    largura: f64,
    altura: f64,
}

fn medir(forma: Forma, linhas: &[String]) -> Medida {
    let tw = linhas
        .iter()
        .map(|l| largura_texto(l, TAMANHO))
        .fold(0.0, f64::max);
    let th = linhas.len().max(1) as f64 * LINHA;
    match forma {
        Forma::Terminal => Medida {
            largura: (tw + 40.0).max(80.0),
            altura: 34.0,
        },
        Forma::Processo => Medida {
            largura: (tw + 24.0).max(80.0),
            altura: th + 14.0,
        },
        Forma::Chamada => Medida {
            largura: (tw + 40.0).max(90.0),
            altura: th + 14.0,
        },
        Forma::EntradaSaida => Medida {
            largura: (tw + 44.0).max(90.0),
            altura: th + 14.0,
        },
        Forma::Falha => Medida {
            largura: (tw + 40.0).max(90.0),
            altura: th + 14.0,
        },
        Forma::Decisao => {
            let b = th / 2.0 + 18.0;
            let a = (tw / 2.0) * b / 18.0 + 10.0;
            Medida {
                largura: (2.0 * a).max(90.0),
                altura: 2.0 * b,
            }
        }
    }
}

/// Arestas que voltam para trás (fecham um laço), pela busca em profundidade.
/// Devolve também a ordem de descoberta dos nós.
fn arestas_de_volta(g: &Grafo) -> (Vec<bool>, Vec<usize>) {
    let n = g.nos.len();
    let mut saida: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (k, a) in g.arestas.iter().enumerate() {
        saida[a.de].push(k);
    }
    let mut volta = vec![false; g.arestas.len()];
    let mut estado = vec![0u8; n]; // 0 novo, 1 na pilha, 2 terminado
    let mut ordem = Vec::new();
    for raiz in 0..n {
        if estado[raiz] != 0 {
            continue;
        }
        let mut pilha: Vec<(usize, usize)> = vec![(raiz, 0)];
        estado[raiz] = 1;
        ordem.push(raiz);
        while let Some(&mut (u, ref mut i)) = pilha.last_mut() {
            if *i < saida[u].len() {
                let k = saida[u][*i];
                *i += 1;
                let v = g.arestas[k].para;
                match estado[v] {
                    0 => {
                        estado[v] = 1;
                        ordem.push(v);
                        pilha.push((v, 0));
                    }
                    1 => volta[k] = true,
                    _ => {}
                }
            } else {
                estado[u] = 2;
                pilha.pop();
            }
        }
    }
    (volta, ordem)
}

pub fn desenhar(g: &Grafo) -> String {
    desenhar_com(g, false)
}

/// Com `vivo`, cada nó fica num grupo `data-no` com um texto vazio para a
/// contagem, e cada aresta leva `data-aresta` e um texto vazio para a contagem
/// dela: o editor preenche esses textos a cada passo sem desenhar de novo.
pub fn desenhar_com(g: &Grafo, vivo: bool) -> String {
    let n = g.nos.len();
    let (volta, ordem_dfs) = arestas_de_volta(g);

    // camada: caminho mais longo pelas arestas que vão para a frente
    let mut camada = vec![0usize; n];
    let mut grau = vec![0usize; n];
    for (k, a) in g.arestas.iter().enumerate() {
        if !volta[k] && a.de != a.para {
            grau[a.para] += 1;
        }
    }
    let mut fila: Vec<usize> = (0..n).filter(|&i| grau[i] == 0).collect();
    while let Some(u) = fila.pop() {
        for (k, a) in g.arestas.iter().enumerate() {
            if a.de == u && !volta[k] && a.de != a.para {
                camada[a.para] = camada[a.para].max(camada[u] + 1);
                grau[a.para] -= 1;
                if grau[a.para] == 0 {
                    fila.push(a.para);
                }
            }
        }
    }

    // nós fantasmas nas arestas que pulam camadas
    let mut medidas: Vec<Medida> = g.nos.iter().map(|no| medir(no.forma, &no.linhas)).collect();
    let mut camada_total = camada.clone();
    let mut cadeias: Vec<Vec<usize>> = Vec::new(); // por aresta: nós do caminho
    let mut fantasmas_de: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (k, a) in g.arestas.iter().enumerate() {
        let mut cadeia = vec![a.de];
        if !volta[k] && a.de != a.para {
            for r in camada[a.de] + 1..camada[a.para] {
                let f = medidas.len();
                medidas.push(Medida {
                    largura: FANTASMA,
                    altura: 0.0,
                });
                camada_total.push(r);
                fantasmas_de[a.de].push(f);
                cadeia.push(f);
            }
        }
        cadeia.push(a.para);
        cadeias.push(cadeia);
    }
    let mut ordem = Vec::new();
    for &u in &ordem_dfs {
        ordem.push(u);
        ordem.extend(&fantasmas_de[u]);
    }
    let mut segmentos: Vec<(usize, usize)> = Vec::new();
    for (k, c) in cadeias.iter().enumerate() {
        if !volta[k] {
            for w in c.windows(2) {
                segmentos.push((w[0], w[1]));
            }
        }
    }
    let camadas_ord = camadas::ordenar(&camada_total, &segmentos, &ordem);
    let larguras: Vec<f64> = medidas.iter().map(|m| m.largura).collect();
    let xs = camadas::coordenadas(&camadas_ord, &camada_total, &larguras, &segmentos, FOLGA);

    // alturas das camadas
    let mut topo_camada = Vec::new();
    let mut altura_camada = Vec::new();
    let mut y = 0.0;
    for c in &camadas_ord {
        let h = c.iter().map(|&i| medidas[i].altura).fold(0.0, f64::max);
        topo_camada.push(y);
        altura_camada.push(h);
        y += h + ENTRE_CAMADAS;
    }
    let cy = |i: usize| topo_camada[camada_total[i]] + altura_camada[camada_total[i]] / 2.0;
    let topo = |i: usize| cy(i) - medidas[i].altura / 2.0;
    let fundo = |i: usize| cy(i) + medidas[i].altura / 2.0;
    let meio_vao = |r: usize| topo_camada[r] + altura_camada[r] + ENTRE_CAMADAS / 2.0;

    // portas de saída dos losangos
    let mut porta = vec![Porta::Baixo; g.arestas.len()];
    for u in 0..n {
        if g.nos[u].forma != Forma::Decisao {
            continue;
        }
        let saidas: Vec<usize> = (0..g.arestas.len())
            .filter(|&k| g.arestas[k].de == u && !volta[k] && g.arestas[k].para != u)
            .collect();
        if saidas.len() != 2 {
            continue;
        }
        // a saída com o alvo mais à direita sai pela direita; a outra, por baixo
        // (a esquerda fica livre para as voltas dos laços)
        let (a, b) = (saidas[0], saidas[1]);
        let (pa, pb) = if xs[cadeias[b][1]] >= xs[cadeias[a][1]] {
            (Porta::Baixo, Porta::Direita)
        } else {
            (Porta::Direita, Porta::Baixo)
        };
        porta[a] = pa;
        porta[b] = pb;
    }

    // corredores das voltas, dos laços de dentro para os de fora
    let mut borda_esq: Vec<f64> = camadas_ord
        .iter()
        .map(|c| {
            c.iter()
                .map(|&i| xs[i] - medidas[i].largura / 2.0)
                .fold(f64::INFINITY, f64::min)
        })
        .collect();
    let mut voltas: Vec<usize> = (0..g.arestas.len())
        .filter(|&k| volta[k] || g.arestas[k].de == g.arestas[k].para)
        .collect();
    voltas.sort_by_key(|&k| {
        camada[g.arestas[k].de] - camada[g.arestas[k].para].min(camada[g.arestas[k].de])
    });
    // voltas para o mesmo nó dividem o corredor
    let mut corredor = vec![0.0f64; g.arestas.len()];
    let mut feitos = vec![false; g.arestas.len()];
    for &k in &voltas {
        if feitos[k] {
            continue;
        }
        let alvo = g.arestas[k].para;
        let grupo: Vec<usize> = voltas
            .iter()
            .copied()
            .filter(|&j| !feitos[j] && g.arestas[j].para == alvo)
            .collect();
        let r0 = camada[alvo];
        let r1 = grupo
            .iter()
            .map(|&j| camada[g.arestas[j].de])
            .max()
            .unwrap_or(r0)
            .max(r0);
        let x = (r0..=r1)
            .map(|r| borda_esq[r])
            .fold(f64::INFINITY, f64::min)
            - 18.0;
        for &j in &grupo {
            corredor[j] = x;
            feitos[j] = true;
        }
        for b in &mut borda_esq[r0..=r1] {
            *b = x;
        }
    }

    // desenho das arestas
    let mut tracos = String::new();
    let mut rotulos = String::new();
    let mut todos: Vec<(f64, f64)> = Vec::new();
    for (k, a) in g.arestas.iter().enumerate() {
        let (u, v) = (a.de, a.para);
        let mut pts: Vec<(f64, f64)> = Vec::new();
        let decisao_u = g.nos[u].forma == Forma::Decisao;
        let entrada_lateral = |v: usize| (xs[v] - medidas[v].largura / 2.0, cy(v));
        let ancora_rotulo;
        let mut ancora_fim = "start";
        if volta[k] || u == v {
            let x = corredor[k];
            if decisao_u && u != v {
                let s = (xs[u] - medidas[u].largura / 2.0, cy(u));
                pts.push(s);
                pts.push((x, s.1));
                ancora_rotulo = (s.0 - 6.0, s.1 - 6.0);
                ancora_fim = "end";
            } else {
                let s = (xs[u], fundo(u));
                pts.push(s);
                pts.push((s.0, s.1 + 12.0));
                pts.push((x, s.1 + 12.0));
                ancora_rotulo = (s.0 + 6.0, s.1 + 12.0);
            }
            let e = entrada_lateral(v);
            pts.push((x, e.1));
            pts.push(e);
        } else {
            let cadeia = &cadeias[k];
            let primeiro = cadeia[1];
            let mut atual;
            match porta[k] {
                Porta::Baixo => {
                    atual = (xs[u], fundo(u));
                    pts.push(atual);
                    ancora_rotulo = (atual.0 + 6.0, atual.1 + 13.0);
                }
                Porta::Direita => {
                    let vx = xs[u] + medidas[u].largura / 2.0;
                    pts.push((vx, cy(u)));
                    atual = (xs[primeiro].max(vx + 14.0), cy(u));
                    pts.push(atual);
                    ancora_rotulo = (vx + 6.0, cy(u) - 6.0);
                }
            }
            let mut r = camada_total[u];
            for &w in &cadeia[1..] {
                let ym = meio_vao(r);
                if (atual.0 - xs[w]).abs() > 0.5 {
                    pts.push((atual.0, ym));
                    pts.push((xs[w], ym));
                }
                atual = (xs[w], ym);
                r = camada_total[w];
            }
            pts.push((xs[v], topo(v)));
        }
        let pts = simplificar(pts);
        todos.extend(&pts);
        if vivo {
            let _ = writeln!(
                tracos,
                "<path data-aresta=\"{k}\" d=\"{}\" marker-end=\"url(#seta)\"/>",
                svg::caminho(&pts)
            );
        } else {
            let _ = writeln!(
                tracos,
                "<path d=\"{}\" marker-end=\"url(#seta)\"/>",
                svg::caminho(&pts)
            );
        }
        if let Some(r) = &a.rotulo {
            let saidas_de_u = g.arestas.iter().filter(|b| b.de == u).count();
            let (x, y, ancora) = if saidas_de_u > 2 && !volta[k] {
                // escolha: o rótulo fica perto do caso
                let fim = pts[pts.len() - 1];
                (fim.0 + 5.0, fim.1 - 7.0, "start")
            } else {
                (ancora_rotulo.0, ancora_rotulo.1, ancora_fim)
            };
            let _ = writeln!(
                rotulos,
                "<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"11\" fill=\"{VERDE}\" text-anchor=\"{ancora}\">{}</text>",
                xml(r)
            );
            todos.push((x - largura_texto(r, 11.0), y));
            todos.push((x + largura_texto(r, 11.0), y));
            if vivo {
                let dx = if ancora == "end" {
                    0.0
                } else {
                    largura_texto(r, 11.0) + 4.0
                };
                let _ = writeln!(
                    rotulos,
                    "<text class=\"fx-conta-aresta\" data-conta-aresta=\"{k}\" x=\"{:.1}\" y=\"{y:.1}\" font-size=\"11\" fill=\"{TINTA}\" text-anchor=\"{ancora}\"></text>",
                    x + dx
                );
                // espaço para uma contagem de até 7 algarismos
                todos.push((x + dx + largura_texto("(0000000)", 11.0), y));
            }
        } else if vivo && !volta[k] {
            let fim = pts[pts.len() - 1];
            let (x, y) = (fim.0 + 5.0, fim.1 - 7.0);
            let _ = writeln!(
                rotulos,
                "<text class=\"fx-conta-aresta\" data-conta-aresta=\"{k}\" x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"11\" fill=\"{TINTA}\" text-anchor=\"start\"></text>"
            );
        }
    }

    // limites do desenho
    for i in 0..n {
        let m = &medidas[i];
        todos.push((xs[i] - m.largura / 2.0, topo(i)));
        todos.push((xs[i] + m.largura / 2.0, fundo(i)));
        if vivo {
            todos.push((
                xs[i] + m.largura / 2.0 + 6.0 + largura_texto("0000000x", 11.0),
                topo(i),
            ));
        }
    }
    let min_x = todos.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let max_x = todos.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max);
    let min_y = todos.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let max_y = todos.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    let (dx, dy) = (MARGEM - min_x, MARGEM - min_y);
    let largura = max_x - min_x + 2.0 * MARGEM;
    let altura = max_y - min_y + 2.0 * MARGEM;

    let mut s = svg::abrir(largura, altura);
    let _ = writeln!(s, "<g transform=\"translate({dx:.1},{dy:.1})\">");
    let _ = writeln!(
        s,
        "<g fill=\"none\" stroke=\"{TINTA}\" stroke-width=\"1.2\">"
    );
    s.push_str(&tracos);
    s.push_str("</g>\n");
    for i in 0..n {
        if vivo {
            let _ = writeln!(s, "<g class=\"fx-no\" data-no=\"{i}\">");
        }
        no(
            &mut s,
            g.nos[i].forma,
            &g.nos[i].linhas,
            xs[i],
            cy(i),
            &medidas[i],
        );
        if vivo {
            let m = &medidas[i];
            // no losango, o canto de cima à direita é das saídas (sim, não):
            // a conta vai à esquerda da ponta de cima
            let (x, y, ancora) = if g.nos[i].forma == Forma::Decisao {
                (xs[i] - 6.0, topo(i) - 4.0, "end")
            } else {
                (xs[i] + m.largura / 2.0 + 6.0, topo(i) + 10.0, "start")
            };
            let _ = writeln!(
                s,
                "<text class=\"fx-conta\" data-conta=\"{i}\" x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"11\" fill=\"{TINTA}\" text-anchor=\"{ancora}\"></text>",
            );
            s.push_str("</g>\n");
        }
    }
    s.push_str(&rotulos);
    s.push_str("</g>\n");
    svg::fechar(&mut s);
    s
}

/// Tira pontos repetidos e pontos no meio de retas.
fn simplificar(pts: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    let mut r: Vec<(f64, f64)> = Vec::new();
    for p in pts {
        if let Some(&q) = r.last() {
            if (p.0 - q.0).abs() < 0.01 && (p.1 - q.1).abs() < 0.01 {
                continue;
            }
        }
        if r.len() >= 2 {
            let a = r[r.len() - 2];
            let b = r[r.len() - 1];
            let colinear = ((a.0 - b.0).abs() < 0.01 && (b.0 - p.0).abs() < 0.01)
                || ((a.1 - b.1).abs() < 0.01 && (b.1 - p.1).abs() < 0.01);
            if colinear {
                r.pop();
            }
        }
        r.push(p);
    }
    r
}

fn no(s: &mut String, forma: Forma, linhas: &[String], cx: f64, cy: f64, m: &Medida) {
    let (x, y, w, h) = (
        cx - m.largura / 2.0,
        cy - m.altura / 2.0,
        m.largura,
        m.altura,
    );
    let mut cor_texto = TINTA;
    match forma {
        Forma::Terminal => {
            let _ = writeln!(
                s,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"{:.1}\" fill=\"{VERDE}\" stroke=\"{TINTA}\" stroke-width=\"1.2\"/>",
                h / 2.0
            );
            cor_texto = CAIXA;
        }
        Forma::Processo => {
            let _ = writeln!(
                s,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"2\" fill=\"{CAIXA}\" stroke=\"{TINTA}\" stroke-width=\"1.2\"/>"
            );
        }
        Forma::Chamada => {
            let _ = writeln!(
                s,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" fill=\"{CAIXA}\" stroke=\"{TINTA}\" stroke-width=\"1.2\"/>"
            );
            for bx in [x + 9.0, x + w - 9.0] {
                let _ = writeln!(
                    s,
                    "<line x1=\"{bx:.1}\" y1=\"{y:.1}\" x2=\"{bx:.1}\" y2=\"{:.1}\" stroke=\"{TINTA}\" stroke-width=\"1.2\"/>",
                    y + h
                );
            }
        }
        Forma::EntradaSaida => {
            let k = 14.0;
            let _ = writeln!(
                s,
                "<polygon points=\"{:.1},{y:.1} {:.1},{y:.1} {:.1},{:.1} {x:.1},{:.1}\" fill=\"{CAIXA}\" stroke=\"{VERDE}\" stroke-width=\"1.6\"/>",
                x + k,
                x + w,
                x + w - k,
                y + h,
                y + h
            );
        }
        Forma::Falha => {
            let _ = writeln!(
                s,
                "<polygon points=\"{x:.1},{y:.1} {:.1},{y:.1} {:.1},{cy:.1} {:.1},{:.1} {x:.1},{:.1}\" fill=\"{FUNDO}\" stroke=\"{TINTA}\" stroke-width=\"1.2\" stroke-dasharray=\"5 3\"/>",
                x + w - 14.0,
                x + w,
                x + w - 14.0,
                y + h,
                y + h
            );
        }
        Forma::Decisao => {
            let _ = writeln!(
                s,
                "<polygon points=\"{cx:.1},{y:.1} {:.1},{cy:.1} {cx:.1},{:.1} {x:.1},{cy:.1}\" fill=\"{CAIXA}\" stroke=\"{VERDE}\" stroke-width=\"1.6\"/>",
                x + w,
                y + h
            );
        }
    }
    let total = linhas.len() as f64 * LINHA;
    let mut ty = cy - total / 2.0 + 13.0;
    for l in linhas {
        let _ = writeln!(
            s,
            "<text x=\"{cx:.1}\" y=\"{ty:.1}\" text-anchor=\"middle\" fill=\"{cor_texto}\">{}</text>",
            xml(l)
        );
        ty += LINHA;
    }
}
