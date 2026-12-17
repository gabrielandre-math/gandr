//! Diagrama de classes desenhado em SVG: caixas em camadas (as mães em cima),
//! generalizações em árvore e as outras relações em linha reta.

use crate::camadas;
use crate::classes::{ClasseM, Modelo, TipoRelacao};
use crate::svg::{self, largura_texto, CAIXA, FUNDO, TAMANHO, TINTA, VERDE};
use std::fmt::Write;

const MARGEM: f64 = 30.0;
const LINHA: f64 = 18.0;
const RECUO: f64 = 10.0;
const ENTRE_CAMADAS: f64 = 80.0;
const ENTRE_CAIXAS: f64 = 50.0;

struct Caixa {
    largura: f64,
    altura: f64,
    cabecalho: f64,
    campos: f64,
    x: f64,
    y: f64,
}

impl Caixa {
    fn cx(&self) -> f64 {
        self.x + self.largura / 2.0
    }
    fn cy(&self) -> f64 {
        self.y + self.altura / 2.0
    }
    /// Ponto da borda na direção de `(dx, dy)` a partir do centro.
    fn borda(&self, dx: f64, dy: f64) -> (f64, f64) {
        let (hw, hh) = (self.largura / 2.0, self.altura / 2.0);
        let tx = if dx.abs() > 1e-9 {
            hw / dx.abs()
        } else {
            f64::INFINITY
        };
        let ty = if dy.abs() > 1e-9 {
            hh / dy.abs()
        } else {
            f64::INFINITY
        };
        let t = tx.min(ty);
        (self.cx() + dx * t, self.cy() + dy * t)
    }
}

fn medir(c: &ClasseM) -> Caixa {
    let mut largura = largura_texto(&c.titulo, TAMANHO) * 1.08 + 2.0 * RECUO;
    let mut linhas_cab = 1.0;
    if let Some(e) = c.estereotipo {
        largura = largura.max(largura_texto(&format!("«{e}»"), 11.0) + 2.0 * RECUO);
        linhas_cab += 1.0;
    }
    for m in c.campos.iter().chain(&c.metodos) {
        largura = largura
            .max(largura_texto(&format!("{} {}", m.visibilidade, m.texto), TAMANHO) + 2.0 * RECUO);
    }
    let largura = largura.max(90.0).ceil();
    let cabecalho = 8.0 + linhas_cab * LINHA;
    let (campos, metodos) = if c.externa {
        (0.0, 0.0)
    } else {
        (
            8.0 + c.campos.len() as f64 * LINHA,
            8.0 + c.metodos.len() as f64 * LINHA,
        )
    };
    Caixa {
        largura,
        altura: cabecalho + campos + metodos,
        cabecalho,
        campos,
        x: 0.0,
        y: 0.0,
    }
}

/// Camada de cada caixa: mães acima das filhas e, quando não cria ciclo, as
/// partes abaixo do dono.
fn camadas_das_caixas(m: &Modelo) -> Vec<usize> {
    let n = m.classes.len();
    // restrições "a acima de b"
    let mut acima: Vec<(usize, usize)> = m
        .relacoes
        .iter()
        .filter(|r| r.tipo.generalizacao() && r.de != r.para)
        .map(|r| (r.para, r.de))
        .collect();
    let alcanca = |arestas: &[(usize, usize)], de: usize, para: usize| {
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
    };
    for r in m.relacoes.iter().filter(|r| !r.tipo.generalizacao()) {
        if r.de != r.para && !alcanca(&acima, r.para, r.de) {
            acima.push((r.de, r.para));
        }
    }
    // caminho mais longo; a guarda de voltas protege contra ciclos que
    // tenham vindo das próprias generalizações
    let mut camada = vec![0usize; n];
    for _ in 0..=n {
        let mut mudou = false;
        for &(a, b) in &acima {
            if camada[b] < camada[a] + 1 && camada[a] < n {
                camada[b] = camada[a] + 1;
                mudou = true;
            }
        }
        if !mudou {
            break;
        }
    }
    // tira camadas vazias
    let mut usadas: Vec<usize> = camada.clone();
    usadas.sort_unstable();
    usadas.dedup();
    camada
        .iter()
        .map(|c| usadas.binary_search(c).unwrap_or(0))
        .collect()
}

pub fn desenhar(m: &Modelo) -> String {
    let mut caixas: Vec<Caixa> = m.classes.iter().map(medir).collect();
    let n = caixas.len();
    let camada_real = camadas_das_caixas(m);

    // relações que pulam camadas ganham pontos de passagem (nós fantasmas) nas
    // camadas do meio, para não atravessar caixas
    let mut camada = camada_real.clone();
    let mut larguras: Vec<f64> = caixas.iter().map(|c| c.largura).collect();
    let mut passagens: Vec<Vec<usize>> = Vec::new(); // de cima para baixo
    let mut arestas: Vec<(usize, usize)> = Vec::new();
    for r in &m.relacoes {
        let (alto, baixo) = if camada_real[r.de] <= camada_real[r.para] {
            (r.de, r.para)
        } else {
            (r.para, r.de)
        };
        let mut cadeia = Vec::new();
        let mut anterior = alto;
        for c in camada_real[alto] + 1..camada_real[baixo] {
            let f = larguras.len();
            larguras.push(12.0);
            camada.push(c);
            arestas.push((anterior, f));
            anterior = f;
            cadeia.push(f);
        }
        arestas.push((anterior, baixo));
        passagens.push(cadeia);
    }
    let ordem: Vec<usize> = (0..larguras.len()).collect();
    let camadas = camadas::ordenar(&camada, &arestas, &ordem);
    let xs = camadas::coordenadas(&camadas, &camada, &larguras, &arestas, ENTRE_CAIXAS);
    let px = |i: usize| MARGEM + xs[i];

    let mut posicao = vec![0usize; larguras.len()];
    for c in &camadas {
        for (k, &i) in c.iter().enumerate() {
            posicao[i] = k;
        }
    }
    let mut y = MARGEM;
    let mut topo_camada = Vec::new();
    let mut fundo_camada = Vec::new();
    for c in &camadas {
        let altura = c
            .iter()
            .filter(|&&i| i < n)
            .map(|&i| caixas[i].altura)
            .fold(0.0, f64::max);
        for &i in c.iter().filter(|&&i| i < n) {
            caixas[i].x = px(i) - caixas[i].largura / 2.0;
            caixas[i].y = y;
        }
        topo_camada.push(y);
        fundo_camada.push(y + altura);
        y += altura + ENTRE_CAMADAS;
    }
    let largura = (0..larguras.len())
        .map(|i| px(i) + larguras[i] / 2.0)
        .fold(0.0, f64::max)
        + MARGEM
        + 40.0;
    let altura = (y - ENTRE_CAMADAS + MARGEM).max(2.0 * MARGEM);

    let mut s = svg::abrir(largura.max(200.0), altura);
    let _ = writeln!(
        s,
        "<g fill=\"none\" stroke=\"{TINTA}\" stroke-width=\"1.2\">"
    );
    let dentro = |x: f64, k: &Caixa| x >= k.x + 12.0 && x <= k.x + k.largura - 12.0;
    let prender = |x: f64, k: &Caixa| x.clamp(k.x + 10.0, k.x + k.largura - 10.0);
    // caminho vertical pelas passagens, de cima para baixo
    let pelas_passagens = |cadeia: &[usize]| {
        let mut v = Vec::new();
        for &f in cadeia {
            v.push((px(f), topo_camada[camada[f]]));
            v.push((px(f), fundo_camada[camada[f]]));
        }
        v
    };

    // generalizações: barramento logo abaixo da camada da mãe
    let mut barramentos: Vec<(usize, TipoRelacao)> = Vec::new();
    for (k, r) in m.relacoes.iter().enumerate() {
        if !r.tipo.generalizacao() {
            continue;
        }
        let (f, p) = (&caixas[r.de], &caixas[r.para]);
        let tracejado = if r.tipo == TipoRelacao::Heranca {
            ""
        } else {
            " stroke-dasharray=\"6 4\""
        };
        let marcador = if r.tipo == TipoRelacao::Mescla {
            "seta-aberta"
        } else {
            "triangulo"
        };
        let unica = m
            .relacoes
            .iter()
            .filter(|o| o.para == r.para && o.tipo == r.tipo)
            .count()
            == 1;
        let cadeia = &passagens[k];
        let pontos = if camada_real[r.para] < camada_real[r.de] {
            // ponto em que a linha sai da camada logo abaixo da mãe
            let saida_x = cadeia.first().map(|&c| px(c)).unwrap_or(f.cx());
            let reta = if unica && cadeia.is_empty() {
                if dentro(f.cx(), p) {
                    Some(f.cx())
                } else if dentro(p.cx(), f) {
                    Some(p.cx())
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(x) = reta {
                vec![(x, f.y), (x, p.y + p.altura)]
            } else {
                let chave = (r.para, r.tipo);
                if !barramentos.contains(&chave) {
                    barramentos.push(chave);
                }
                let irmaos = barramentos
                    .iter()
                    .filter(|(i, _)| camada_real[*i] == camada_real[r.para])
                    .position(|b| *b == chave)
                    .unwrap_or(0);
                let yb = fundo_camada[camada_real[r.para]] + 22.0 + 9.0 * (irmaos % 5) as f64;
                let x0 = if cadeia.is_empty() {
                    f.cx()
                } else {
                    prender(cadeia.last().map(|&c| px(c)).unwrap_or(f.cx()), f)
                };
                let mut v = vec![(x0, f.y)];
                let mut subida = pelas_passagens(cadeia);
                subida.reverse();
                if let Some(&(x, _)) = subida.first() {
                    v.push((x0, (fundo_camada[camada_real[r.de] - 1] + f.y) / 2.0));
                    v.push((x, (fundo_camada[camada_real[r.de] - 1] + f.y) / 2.0));
                }
                v.extend(subida);
                v.push((saida_x, yb));
                v.push((p.cx(), yb));
                v.push((p.cx(), p.y + p.altura));
                v
            }
        } else {
            let (dx, dy) = (p.cx() - f.cx(), p.cy() - f.cy());
            vec![f.borda(dx, dy), p.borda(-dx, -dy)]
        };
        let _ = writeln!(
            s,
            "<path d=\"{}\"{tracejado} marker-end=\"url(#{marcador})\"/>",
            svg::caminho(&pontos)
        );
        if r.tipo == TipoRelacao::Mescla {
            let (x, y) = pontos[pontos.len() - 1];
            let _ = writeln!(
                s,
                "<text x=\"{:.1}\" y=\"{:.1}\" stroke=\"none\" fill=\"{VERDE}\" font-size=\"11\">«mescla»</text>",
                x + 6.0,
                y + 16.0
            );
        }
    }

    // composição, agregação e associação
    let mut pares: Vec<(usize, usize)> = Vec::new();
    for (k, r) in m.relacoes.iter().enumerate() {
        if r.tipo.generalizacao() {
            continue;
        }
        let (a, b) = (&caixas[r.de], &caixas[r.para]);
        let inicio = match r.tipo {
            TipoRelacao::Composicao => " marker-start=\"url(#losango-cheio)\"",
            TipoRelacao::Agregacao => " marker-start=\"url(#losango-vazio)\"",
            TipoRelacao::Aninhamento => " marker-start=\"url(#contencao)\"",
            _ => "",
        };
        let fim = if r.tipo == TipoRelacao::Associacao {
            " marker-end=\"url(#seta-aberta)\""
        } else {
            ""
        };
        let par = (r.de.min(r.para), r.de.max(r.para));
        let repeticao = pares.iter().filter(|p| **p == par).count() as f64;
        pares.push(par);
        let cadeia = &passagens[k];
        let entre = camada_real[r.de] == camada_real[r.para] && {
            let (i, j) = (
                posicao[r.de].min(posicao[r.para]),
                posicao[r.de].max(posicao[r.para]),
            );
            j > i + 1
        };
        let (pontos, ponta, meio) = if !cadeia.is_empty() {
            // desce (ou sobe) pelas passagens
            let (alto, baixo) = if camada_real[r.de] < camada_real[r.para] {
                (a, b)
            } else {
                (b, a)
            };
            let meio_pts = pelas_passagens(cadeia);
            let x_alto = prender(meio_pts[0].0, alto);
            let x_baixo = prender(meio_pts[meio_pts.len() - 1].0, baixo);
            let mut pts = vec![(x_alto, alto.y + alto.altura)];
            pts.extend(meio_pts);
            pts.push((x_baixo, baixo.y));
            if camada_real[r.de] > camada_real[r.para] {
                pts.reverse();
            }
            let fim_p = pts[pts.len() - 1];
            let sobe = camada_real[r.de] > camada_real[r.para];
            let ponta = (
                fim_p.0 + 10.0,
                if sobe { fim_p.1 + 16.0 } else { fim_p.1 - 8.0 },
            );
            let m1 = pts[1];
            let meio = (m1.0 + 6.0, m1.1 + if sobe { 14.0 } else { -6.0 });
            (pts, ponta, meio)
        } else if entre {
            // mesma camada com caixas no meio: passa por baixo delas
            let y = fundo_camada[camada_real[r.de]] + 12.0 + repeticao * 8.0;
            let pts = vec![
                (a.cx(), a.y + a.altura),
                (a.cx(), y),
                (b.cx(), y),
                (b.cx(), b.y + b.altura),
            ];
            (
                pts,
                (b.cx() + 10.0, b.y + b.altura + 14.0),
                ((a.cx() + b.cx()) / 2.0, y - 4.0),
            )
        } else if r.de == r.para {
            let x = a.x + a.largura;
            let y0 = a.y + a.cabecalho / 2.0 + repeticao * 14.0;
            let alcance = 32.0 + repeticao * 10.0;
            let pts = vec![
                (x, y0),
                (x + alcance, y0),
                (x + alcance, y0 + 22.0),
                (x, y0 + 22.0),
            ];
            (pts, (x + 4.0, y0 + 36.0), (x + alcance + 4.0, y0 + 14.0))
        } else {
            let (dx, dy) = (b.cx() - a.cx(), b.cy() - a.cy());
            let comp = (dx * dx + dy * dy).sqrt().max(1e-9);
            // relações repetidas entre o mesmo par correm em paralelo
            let desvio = repeticao * 14.0;
            let (ox, oy) = (-dy / comp * desvio, dx / comp * desvio);
            let p0 = a.borda(dx, dy);
            let p1 = b.borda(-dx, -dy);
            let p0 = (p0.0 + ox, p0.1 + oy);
            let p1 = (p1.0 + ox, p1.1 + oy);
            let (ux, uy) = (dx / comp, dy / comp);
            let ponta = (
                p1.0 - ux * 16.0 - uy * 10.0,
                p1.1 - uy * 16.0 + ux * 10.0 + 4.0,
            );
            let meio = (
                (p0.0 + p1.0) / 2.0 - uy * 10.0,
                (p0.1 + p1.1) / 2.0 + ux * 10.0,
            );
            (vec![p0, p1], ponta, meio)
        };
        let _ = writeln!(s, "<path d=\"{}\"{inicio}{fim}/>", svg::caminho(&pontos));
        if let Some(mult) = r.multiplicidade {
            let _ = writeln!(
                s,
                "<text x=\"{:.1}\" y=\"{:.1}\" stroke=\"none\" fill=\"{TINTA}\" font-size=\"11\" text-anchor=\"middle\">{mult}</text>",
                ponta.0, ponta.1
            );
        }
        if let Some(rot) = &r.rotulo {
            let _ = writeln!(
                s,
                "<text x=\"{:.1}\" y=\"{:.1}\" stroke=\"none\" fill=\"{VERDE}\" font-size=\"11\" text-anchor=\"start\">{}</text>",
                meio.0,
                meio.1,
                crate::texto::xml(rot)
            );
        }
    }
    s.push_str("</g>\n");

    for (c, cx) in m.classes.iter().zip(&caixas) {
        caixa(&mut s, c, cx);
    }
    svg::fechar(&mut s);
    s
}

fn caixa(s: &mut String, c: &ClasseM, k: &Caixa) {
    let (preenchimento, borda) = if c.externa {
        (FUNDO, " stroke-dasharray=\"5 3\"")
    } else {
        (CAIXA, "")
    };
    let _ = writeln!(s, "<g>");
    let _ = writeln!(
        s,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"3\" fill=\"{preenchimento}\" stroke=\"{TINTA}\" stroke-width=\"1.2\"{borda}/>",
        k.x, k.y, k.largura, k.altura
    );
    if !c.externa {
        // faixa verde no alto da caixa
        let _ = writeln!(
            s,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"4\" fill=\"{VERDE}\"/>",
            k.x + 0.6,
            k.y + 0.6,
            k.largura - 1.2
        );
    }
    let meio = k.x + k.largura / 2.0;
    let mut y = k.y + 4.0 + LINHA;
    if let Some(e) = c.estereotipo {
        svg::texto(
            s,
            meio,
            y - 2.0,
            &format!("«{e}»"),
            &format!("text-anchor=\"middle\" font-size=\"11\" fill=\"{VERDE}\""),
        );
        y += LINHA;
    }
    let estilo = if c.abstrata || c.tipo == gandr_sintaxe::ast::TipoClasse::Interface {
        "text-anchor=\"middle\" font-weight=\"700\" font-style=\"italic\""
    } else {
        "text-anchor=\"middle\" font-weight=\"700\""
    };
    svg::texto(s, meio, y - 2.0, &c.titulo, estilo);
    if c.externa {
        let _ = writeln!(s, "</g>");
        return;
    }
    let linha = |s: &mut String, y: f64| {
        let _ = writeln!(
            s,
            "<line x1=\"{:.1}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\" stroke=\"{TINTA}\" stroke-width=\"1\"/>",
            k.x,
            k.x + k.largura
        );
    };
    let topo_campos = k.y + k.cabecalho;
    linha(s, topo_campos);
    let mut y = topo_campos + 4.0 + LINHA - 4.0;
    for f in &c.campos {
        membro(s, k.x + RECUO, y, f);
        y += LINHA;
    }
    let topo_metodos = topo_campos + k.campos;
    linha(s, topo_metodos);
    let mut y = topo_metodos + 4.0 + LINHA - 4.0;
    for f in &c.metodos {
        membro(s, k.x + RECUO, y, f);
        y += LINHA;
    }
    let _ = writeln!(s, "</g>");
}

fn membro(s: &mut String, x: f64, y: f64, f: &crate::classes::MembroM) {
    let mut extra = String::new();
    if f.estatico {
        extra.push_str("text-decoration=\"underline\"");
    }
    if f.abstrato {
        if !extra.is_empty() {
            extra.push(' ');
        }
        extra.push_str("font-style=\"italic\"");
    }
    let texto = if f.visibilidade == ' ' {
        f.texto.clone()
    } else {
        format!("{} {}", f.visibilidade, f.texto)
    };
    svg::texto(s, x, y, &texto, &extra);
}
