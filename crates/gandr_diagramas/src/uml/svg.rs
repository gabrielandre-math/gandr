//! SVG de um diagrama UML. Cada peça leva uma classe (`uml-caixa`,
//! `uml-traco`, `uml-texto`...) e as cores ficam num `<style>` com variáveis,
//! para o arquivo abrir certo sozinho e para quem o embute poder trocar o tema.

use super::medida::{altura_cabeca, largura_texto, membro_curto, ALTURA_LINHA, CABECA_VIDA};
use super::{Diagrama, Ligacao, No};
use crate::texto::xml;
use std::fmt::Write;

const ESTILO: &str = "\
.uml{font-family:Onest,system-ui,sans-serif;font-size:13px}\
.uml-fundo{fill:var(--uml-fundo,#f7f6f3)}\
.uml-caixa{fill:var(--uml-caixa,#ffffff);stroke:var(--uml-borda,#45443f);stroke-width:1.2}\
.uml-cabeca{fill:var(--uml-cabeca,#f1efea)}\
.uml-traco{fill:none;stroke:var(--uml-borda,#45443f);stroke-width:1.2}\
.uml-ligacao{fill:none;stroke:var(--uml-linha,#5c5b55);stroke-width:1.3}\
.uml-tracejado{stroke-dasharray:6 4}\
.uml-pontilhado{stroke-dasharray:2 3}\
.uml-cheio{fill:var(--uml-tinta,#1d1d1b);stroke:none}\
.uml-vazado{fill:var(--uml-fundo,#f7f6f3);stroke:var(--uml-linha,#5c5b55);stroke-width:1.2}\
.uml-texto{fill:var(--uml-tinta,#1d1d1b)}\
.uml-nome{fill:var(--uml-tinta,#1d1d1b);font-weight:600}\
.uml-suave{fill:var(--uml-suave,#6b6a64);font-size:11px}\
.uml-rotulo{fill:var(--uml-tinta,#1d1d1b);font-size:12px;paint-order:stroke;stroke:var(--uml-fundo,#f7f6f3);stroke-width:5px;stroke-linejoin:round}\
.uml-italico{font-style:italic}\
.uml-sublinhado{text-decoration:underline}\
.uml-destaque{fill:var(--uml-verde,#1f9e66)}\
";

/// Desenha o diagrama inteiro. `fundo` põe a folha clara atrás.
pub fn desenhar(d: &Diagrama, fundo: bool) -> String {
    let d = &d.arredondado();
    let (x0, y0, x1, y1) = d.limites();
    let margem = 32.0;
    let (mut x0, mut y0, mut x1, mut y1) = (x0 - margem, y0 - margem, x1 + margem, y1 + margem);
    if d.nos.is_empty() {
        x0 = 0.0;
        y0 = 0.0;
        x1 = 320.0;
        y1 = 120.0;
    }
    // folga para rótulos fora das caixas
    x1 += 40.0;
    y1 += 8.0;
    let (w, h) = (x1 - x0, y1 - y0);
    let mut s = String::new();
    let _ = write!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"uml\" width=\"{w:.0}\" height=\"{h:.0}\" viewBox=\"{x0:.0} {y0:.0} {w:.0} {h:.0}\">\
         <title>{}</title><style>{ESTILO}</style>{}",
        xml(&d.titulo),
        marcadores()
    );
    if fundo {
        let _ = write!(
            s,
            "<rect class=\"uml-fundo\" x=\"{x0:.0}\" y=\"{y0:.0}\" width=\"{w:.0}\" height=\"{h:.0}\"/>"
        );
    }
    // pais antes dos filhos
    let mut ordem: Vec<(usize, &No)> = d.nos.iter().map(|n| (profundidade(d, n), n)).collect();
    ordem.sort_by_key(|(p, n)| (*p, (n.forma == "ativacao") as u8));
    for (_, n) in &ordem {
        let _ = write!(s, "<g data-id=\"{}\">", xml(&n.id));
        no(&mut s, d, n);
        s.push_str("</g>");
    }
    // retângulos já usados por blocos de mensagens (comunicação)
    let mut ocupados: Vec<(f64, f64, f64, f64)> = d
        .nos
        .iter()
        .map(|n| (n.x - 4.0, n.y - 4.0, n.x + n.l + 4.0, n.y + n.a + 4.0))
        .collect();
    for g in &d.ligacoes {
        let _ = write!(s, "<g data-id=\"{}\">", xml(&g.id));
        ligacao(&mut s, d, g, &mut ocupados);
        s.push_str("</g>");
    }
    s.push_str("</svg>\n");
    s
}

fn profundidade(d: &Diagrama, n: &No) -> usize {
    let mut p = 0;
    let mut atual = n.pai.clone();
    while let Some(id) = atual {
        p += 1;
        if p > 16 {
            break;
        }
        atual = d.no(&id).and_then(|x| x.pai.clone());
    }
    p
}

fn marcadores() -> String {
    let m = |id: &str, w: f64, h: f64, rx: f64, d: &str, classe: &str| {
        format!(
            "<marker id=\"{id}\" viewBox=\"0 0 {w} {h}\" refX=\"{rx}\" refY=\"{}\" markerWidth=\"{w}\" markerHeight=\"{h}\" markerUnits=\"userSpaceOnUse\" orient=\"auto\"><path d=\"{d}\" class=\"{classe}\"/></marker>",
            h / 2.0
        )
    };
    let mut s = String::from("<defs>");
    s.push_str(&m(
        "uml-seta-cheia",
        12.0,
        10.0,
        12.0,
        "M0,0 L12,5 L0,10 Z",
        "uml-cheio",
    ));
    s.push_str(&m(
        "uml-seta-aberta",
        12.0,
        12.0,
        12.0,
        "M0,0 L12,6 L0,12",
        "uml-traco",
    ));
    s.push_str(&m(
        "uml-triangulo",
        16.0,
        16.0,
        16.0,
        "M1,1 L16,8 L1,15 Z",
        "uml-vazado",
    ));
    s.push_str(&m(
        "uml-triangulo-cheio",
        16.0,
        16.0,
        16.0,
        "M1,1 L16,8 L1,15 Z",
        "uml-cheio",
    ));
    s.push_str(&m(
        "uml-losango",
        20.0,
        12.0,
        0.0,
        "M1,6 L10,1 L19,6 L10,11 Z",
        "uml-vazado",
    ));
    s.push_str(&m(
        "uml-losango-cheio",
        20.0,
        12.0,
        0.0,
        "M1,6 L10,1 L19,6 L10,11 Z",
        "uml-cheio",
    ));
    s.push_str(&m(
        "uml-contencao",
        14.0,
        14.0,
        0.0,
        "M1,7 A6,6 0 1,1 13,7 A6,6 0 1,1 1,7 Z M7,1 L7,13 M1,7 L13,7",
        "uml-vazado",
    ));
    s.push_str("</defs>");
    s
}

fn texto(s: &mut String, x: f64, y: f64, t: &str, classe: &str, ancora: &str) {
    let _ = write!(
        s,
        "<text x=\"{x:.1}\" y=\"{y:.1}\" class=\"{classe}\" text-anchor=\"{ancora}\">{}</text>",
        xml(t)
    );
}

fn retangulo(s: &mut String, x: f64, y: f64, l: f64, a: f64, r: f64, classe: &str) {
    let _ = write!(
        s,
        "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{l:.1}\" height=\"{a:.1}\" rx=\"{r}\" class=\"{classe}\"/>"
    );
}

fn caminho(s: &mut String, d: &str, classe: &str) {
    let _ = write!(s, "<path d=\"{d}\" class=\"{classe}\"/>");
}

fn classes_nome(n: &No, base: &str) -> String {
    let mut c = base.to_string();
    if n.italico {
        c.push_str(" uml-italico");
    }
    if n.sublinhado {
        c.push_str(" uml-sublinhado");
    }
    c
}

/// Linhas de texto centradas verticalmente num retângulo.
fn centrado(s: &mut String, n: &No, cx: f64, cy: f64, classe: &str) {
    let linhas: Vec<&str> = n.nome.lines().collect();
    let total = linhas.len() as f64 * ALTURA_LINHA;
    let mut y = cy - total / 2.0 + 13.0;
    if let Some(e) = &n.estereotipo {
        texto(
            s,
            cx,
            y - 15.0 + 2.0,
            &format!("«{e}»"),
            "uml-suave",
            "middle",
        );
        y += 7.0;
    }
    for l in linhas {
        texto(s, cx, y, l, &classes_nome(n, classe), "middle");
        y += ALTURA_LINHA;
    }
}

fn cabeca_e_secoes(s: &mut String, n: &No, y_cabeca: f64) {
    let cx = n.x + n.l / 2.0;
    let mut y = y_cabeca;
    if let Some(e) = &n.estereotipo {
        texto(s, cx, y + 17.0, &format!("«{e}»"), "uml-suave", "middle");
        y += 14.0;
    }
    texto(
        s,
        cx,
        y + 22.0,
        &n.nome,
        &classes_nome(n, "uml-nome"),
        "middle",
    );
    let mut y = y_cabeca + altura_cabeca(n.estereotipo.is_some());
    for sec in &n.secoes {
        let _ = write!(
            s,
            "<path d=\"M{:.1},{y:.1} H{:.1}\" class=\"uml-traco\"/>",
            n.x,
            n.x + n.l
        );
        let mut ly = y + 5.0;
        for l in sec {
            let mut c = String::from("uml-texto");
            if l.sublinhado {
                c.push_str(" uml-sublinhado");
            }
            if l.italico {
                c.push_str(" uml-italico");
            }
            let curto = membro_curto(&l.texto);
            if curto != l.texto {
                let _ = write!(s, "<g><title>{}</title>", xml(&l.texto));
            }
            texto(s, n.x + 12.0, ly + 13.0, &curto, &c, "start");
            if curto != l.texto {
                s.push_str("</g>");
            }
            ly += ALTURA_LINHA;
        }
        y += if sec.is_empty() {
            12.0
        } else {
            10.0 + sec.len() as f64 * ALTURA_LINHA
        };
    }
}

/// Pentágono do rótulo de uma moldura (`sd`, `loop`, `ref`).
fn etiqueta(s: &mut String, x: f64, y: f64, t: &str) -> f64 {
    let w = largura_texto(t, 12.0) + 22.0;
    caminho(
        s,
        &format!(
            "M{x:.1},{y:.1} H{:.1} V{:.1} L{:.1},{:.1} H{x:.1} Z",
            x + w,
            y + 13.0,
            x + w - 7.0,
            y + 20.0
        ),
        "uml-caixa uml-cabeca",
    );
    texto(s, x + 8.0, y + 14.5, t, "uml-nome", "start");
    w
}

fn boneco(s: &mut String, cx: f64, topo: f64) {
    let _ = write!(
        s,
        "<circle cx=\"{cx:.1}\" cy=\"{:.1}\" r=\"8\" class=\"uml-caixa\"/>\
         <path d=\"M{cx:.1},{:.1} V{:.1} M{:.1},{:.1} H{:.1} M{cx:.1},{:.1} L{:.1},{:.1} M{cx:.1},{:.1} L{:.1},{:.1}\" class=\"uml-traco\"/>",
        topo + 8.0,
        topo + 16.0,
        topo + 36.0,
        cx - 14.0,
        topo + 23.0,
        cx + 14.0,
        topo + 36.0,
        cx - 12.0,
        topo + 54.0,
        topo + 36.0,
        cx + 12.0,
        topo + 54.0
    );
}

fn no(s: &mut String, d: &Diagrama, n: &No) {
    let (x, y, l, a) = (n.x, n.y, n.l, n.a);
    let (cx, cy) = (x + l / 2.0, y + a / 2.0);
    match n.forma.as_str() {
        "pacote" => {
            let tem_filhos = d
                .nos
                .iter()
                .any(|f| f.pai.as_deref() == Some(n.id.as_str()));
            let rotulo = match &n.estereotipo {
                Some(e) => format!("«{e}» {}", n.nome),
                None => n.nome.clone(),
            };
            let aba = if tem_filhos {
                (largura_texto(&rotulo, 12.0) + 24.0).min(l - 10.0)
            } else {
                (l * 0.4).min(90.0)
            };
            caminho(
                s,
                &format!(
                    "M{x:.1},{:.1} V{y:.1} H{:.1} V{:.1} H{:.1} V{:.1} H{x:.1} Z",
                    y + a,
                    x + aba,
                    y + 20.0,
                    x + l,
                    y + a
                ),
                "uml-caixa",
            );
            caminho(
                s,
                &format!("M{x:.1},{:.1} H{:.1}", y + 20.0, x + aba),
                "uml-traco",
            );
            if tem_filhos {
                texto(s, x + 10.0, y + 15.0, &rotulo, "uml-nome", "start");
            } else {
                let mut m = n.clone();
                m.y += 20.0;
                m.a -= 20.0;
                centrado(s, &m, cx, cy + 10.0, "uml-nome");
            }
        }
        "no_implantacao" => {
            let p = 12.0;
            caminho(
                s,
                &format!(
                    "M{x:.1},{:.1} L{:.1},{y:.1} H{:.1} V{:.1} L{:.1},{:.1} Z",
                    y + p,
                    x + p,
                    x + l,
                    y + a - p,
                    x + l - p,
                    y + a
                ),
                "uml-caixa uml-cabeca",
            );
            retangulo(s, x, y + p, l - p, a - p, 0.0, "uml-caixa");
            caminho(
                s,
                &format!("M{:.1},{:.1} L{:.1},{y:.1}", x + l - p, y + p, x + l),
                "uml-traco",
            );
            let mut ty = y + p + 18.0;
            if let Some(e) = &n.estereotipo {
                texto(s, x + 12.0, ty, &format!("«{e}»"), "uml-suave", "start");
                ty += 16.0;
            }
            texto(s, x + 12.0, ty, &n.nome, "uml-nome", "start");
        }
        "artefato" => {
            retangulo(s, x, y, l, a, 0.0, "uml-caixa");
            let (ix, iy) = (x + l - 22.0, y + 8.0);
            caminho(
                s,
                &format!(
                    "M{ix:.1},{iy:.1} h8 l5,5 v12 h-13 Z M{:.1},{iy:.1} v5 h5",
                    ix + 8.0
                ),
                "uml-traco",
            );
            centrado(s, n, cx - 6.0, cy, "uml-nome");
        }
        "ator" => {
            boneco(s, cx, y);
            texto(s, cx, y + 72.0, &n.nome, "uml-nome", "middle");
        }
        "caso_uso" => {
            let _ = write!(
                s,
                "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" class=\"uml-caixa\"/>",
                l / 2.0,
                a / 2.0
            );
            centrado(s, n, cx, cy, "uml-texto");
        }
        "colaboracao" => {
            let _ = write!(
                s,
                "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" class=\"uml-caixa uml-tracejado\"/>",
                l / 2.0,
                a / 2.0
            );
            centrado(s, n, cx, cy, "uml-nome");
        }
        "sistema" | "particao" => {
            retangulo(s, x, y, l, a, 0.0, "uml-caixa");
            if n.forma == "particao" {
                caminho(
                    s,
                    &format!("M{x:.1},{:.1} H{:.1}", y + 28.0, x + l),
                    "uml-traco",
                );
                texto(s, cx, y + 19.0, &n.nome, "uml-nome", "middle");
            } else {
                texto(s, x + 12.0, y + 22.0, &n.nome, "uml-nome", "start");
            }
        }
        "estado" => {
            retangulo(s, x, y, l, a, 12.0, "uml-caixa");
            if n.secoes.iter().all(|sec| sec.is_empty()) {
                centrado(s, n, cx, cy, "uml-nome");
            } else {
                cabeca_e_secoes(s, n, y);
            }
        }
        "inicial" => {
            let _ = write!(
                s,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" class=\"uml-cheio\"/>",
                l / 2.0
            );
        }
        "final" => {
            let _ = write!(
                s,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" class=\"uml-caixa\"/>\
                 <circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" class=\"uml-cheio\"/>",
                l / 2.0,
                l / 2.0 - 5.0
            );
        }
        "final_fluxo" => {
            let r = l / 2.0;
            let k = r * 0.7;
            let _ = write!(
                s,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" class=\"uml-caixa\"/>\
                 <path d=\"M{:.1},{:.1} L{:.1},{:.1} M{:.1},{:.1} L{:.1},{:.1}\" class=\"uml-traco\"/>",
                cx - k,
                cy - k,
                cx + k,
                cy + k,
                cx + k,
                cy - k,
                cx - k,
                cy + k
            );
        }
        "historico" => {
            let _ = write!(
                s,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" class=\"uml-caixa\"/>",
                l / 2.0
            );
            texto(
                s,
                cx,
                cy + 4.5,
                if n.nome.is_empty() { "H" } else { &n.nome },
                "uml-nome",
                "middle",
            );
        }
        "terminar" => {
            caminho(
                s,
                &format!(
                    "M{x:.1},{y:.1} L{:.1},{:.1} M{:.1},{y:.1} L{x:.1},{:.1}",
                    x + l,
                    y + a,
                    x + l,
                    y + a
                ),
                "uml-traco",
            );
        }
        "decisao" | "escolha" => {
            caminho(
                s,
                &format!(
                    "M{cx:.1},{y:.1} L{:.1},{cy:.1} L{cx:.1},{:.1} L{x:.1},{cy:.1} Z",
                    x + l,
                    y + a
                ),
                "uml-caixa",
            );
            if !n.nome.is_empty() {
                texto(s, x + l + 6.0, y - 2.0, &n.nome, "uml-rotulo", "start");
            }
        }
        "barra" => retangulo(s, x, y, l, a, 1.5, "uml-cheio"),
        "acao" | "acao_chamada" => {
            retangulo(s, x, y, l, a, 10.0, "uml-caixa");
            centrado(s, n, cx, cy, "uml-texto");
            if n.forma == "acao_chamada" {
                let (rx, ry) = (x + l - 16.0, y + a - 14.0);
                caminho(
                    s,
                    &format!(
                        "M{rx:.1},{ry:.1} v8 M{:.1},{:.1} v-4 h10 v4",
                        rx - 5.0,
                        ry + 8.0
                    ),
                    "uml-traco",
                );
            }
        }
        "envio" => {
            caminho(
                s,
                &format!(
                    "M{x:.1},{y:.1} H{:.1} L{:.1},{cy:.1} L{:.1},{:.1} H{x:.1} Z",
                    x + l - 16.0,
                    x + l,
                    x + l - 16.0,
                    y + a
                ),
                "uml-caixa",
            );
            centrado(s, n, cx - 6.0, cy, "uml-texto");
        }
        "recepcao" => {
            caminho(
                s,
                &format!(
                    "M{x:.1},{y:.1} H{:.1} V{:.1} H{x:.1} L{:.1},{cy:.1} Z",
                    x + l,
                    y + a,
                    x + 16.0
                ),
                "uml-caixa",
            );
            centrado(s, n, cx + 6.0, cy, "uml-texto");
        }
        "linha_vida" | "linha_vida_ator" => {
            let topo_linha = if n.forma == "linha_vida" {
                retangulo(s, x, y, l, CABECA_VIDA, 2.0, "uml-caixa");
                texto(
                    s,
                    cx,
                    y + 25.0,
                    &n.nome,
                    &classes_nome(n, "uml-nome"),
                    "middle",
                );
                y + CABECA_VIDA
            } else {
                boneco(s, cx, y);
                texto(s, cx, y + 72.0, &n.nome, "uml-nome", "middle");
                y + 80.0
            };
            caminho(
                s,
                &format!("M{cx:.1},{topo_linha:.1} V{:.1}", y + a),
                "uml-traco uml-tracejado",
            );
        }
        "ativacao" => retangulo(s, x, y, l, a, 0.0, "uml-caixa"),
        "fragmento" | "ref" | "moldura" => {
            retangulo(s, x, y, l, a, 0.0, "uml-traco");
            let rotulo = match n.forma.as_str() {
                "ref" => "ref".to_string(),
                "moldura" => "sd".to_string(),
                _ => n.nome.clone(),
            };
            etiqueta(s, x, y, &rotulo);
            if n.forma == "fragmento" {
                let guardas = n.secoes.first().cloned().unwrap_or_default();
                let mut topos = vec![y + 20.0];
                for dv in &n.divisoes {
                    caminho(
                        s,
                        &format!("M{x:.1},{dv:.1} H{:.1}", x + l),
                        "uml-traco uml-tracejado",
                    );
                    topos.push(*dv);
                }
                for (g, t) in guardas.iter().zip(topos) {
                    texto(s, x + 10.0, t + 16.0, &g.texto, "uml-texto", "start");
                }
            } else {
                centrado(
                    s,
                    n,
                    cx,
                    cy + 8.0,
                    if n.forma == "ref" {
                        "uml-nome"
                    } else {
                        "uml-texto"
                    },
                );
            }
        }
        "nota" => {
            caminho(
                s,
                &format!(
                    "M{x:.1},{y:.1} H{:.1} L{:.1},{:.1} V{:.1} H{x:.1} Z",
                    x + l - 12.0,
                    x + l,
                    y + 12.0,
                    y + a
                ),
                "uml-caixa",
            );
            caminho(
                s,
                &format!("M{:.1},{y:.1} V{:.1} H{:.1}", x + l - 12.0, y + 12.0, x + l),
                "uml-traco",
            );
            let mut ty = y + 20.0;
            for linha in n.nome.lines() {
                texto(s, x + 10.0, ty, linha, "uml-texto", "start");
                ty += ALTURA_LINHA;
            }
        }
        "bola" => {
            let _ = write!(
                s,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" class=\"uml-caixa\"/>",
                l / 2.0
            );
            texto(s, cx, y + a + 16.0, &n.nome, "uml-texto", "middle");
        }
        "soquete" => {
            let r = l / 2.0;
            caminho(
                s,
                &format!("M{x:.1},{cy:.1} A{r:.1},{r:.1} 0 0 1 {:.1},{cy:.1}", x + l),
                "uml-traco",
            );
            texto(s, x + l + 6.0, cy + 4.0, &n.nome, "uml-texto", "start");
        }
        "porta" => retangulo(s, x, y, l, a, 0.0, "uml-caixa"),
        "linha_tempo" => linha_tempo(s, n),
        _ => {
            // classificadores: classe, interface, enumeração, objeto, componente,
            // parte, estereótipo, metaclasse, nó de objeto
            let tracejado = n.forma == "parte_ref";
            retangulo(
                s,
                x,
                y,
                l,
                a,
                if n.forma == "objeto" { 2.0 } else { 0.0 },
                if tracejado {
                    "uml-caixa uml-tracejado"
                } else {
                    "uml-caixa"
                },
            );
            if n.forma == "componente" {
                let (ix, iy) = (x + l - 24.0, y + 8.0);
                caminho(
                    s,
                    &format!(
                        "M{:.1},{iy:.1} h12 v16 h-12 Z M{ix:.1},{:.1} h8 v4 h-8 Z M{ix:.1},{:.1} h8 v4 h-8 Z",
                        ix + 4.0,
                        iy + 3.0,
                        iy + 9.0
                    ),
                    "uml-caixa",
                );
            }
            if matches!(n.forma.as_str(), "parte" | "parte_ref") {
                centrado(s, n, cx, cy, "uml-texto");
            } else {
                cabeca_e_secoes(s, n, y);
            }
        }
    }
}

fn linha_tempo(s: &mut String, n: &No) {
    let (x, y, l, a) = (n.x, n.y, n.l, n.a);
    retangulo(s, x, y, l, a, 0.0, "uml-traco");
    let coluna = 120.0;
    caminho(
        s,
        &format!("M{:.1},{y:.1} V{:.1}", x + coluna, y + a),
        "uml-traco",
    );
    texto(s, x + 10.0, y + 20.0, &n.nome, "uml-nome", "start");
    let estados = n.secoes.first().cloned().unwrap_or_default();
    let eventos = n.secoes.get(1).cloned().unwrap_or_default();
    let topo = y + 34.0;
    let passo = ((a - 46.0) / estados.len().max(1) as f64).min(28.0);
    let nivel = |i: usize| topo + 6.0 + i as f64 * passo;
    for (i, e) in estados.iter().enumerate() {
        texto(
            s,
            x + coluna - 8.0,
            nivel(i) + 4.0,
            &e.texto,
            "uml-suave",
            "end",
        );
    }
    if n.serie.is_empty() {
        return;
    }
    let x0 = x + coluna + 12.0;
    let mut d = String::new();
    for (k, (sx, e)) in n.serie.iter().enumerate() {
        let px = x0 + sx;
        let py = nivel(*e);
        if k == 0 {
            let _ = write!(d, "M{px:.1},{py:.1}");
        } else {
            let _ = write!(d, " H{px:.1} V{py:.1}");
        }
        if let Some(ev) = eventos.get(k) {
            if !ev.texto.is_empty() && k > 0 {
                texto(s, px + 4.0, y + a - 6.0, &ev.texto, "uml-suave", "start");
                caminho(
                    s,
                    &format!("M{px:.1},{:.1} V{:.1}", y + a - 18.0, y + a),
                    "uml-traco uml-pontilhado",
                );
            }
        }
    }
    let _ = write!(d, " H{:.1}", x + l - 8.0);
    let _ = write!(
        s,
        "<path d=\"{d}\" class=\"uml-ligacao\" style=\"stroke-width:2\"/>"
    );
}

// ===== ligações ====================================================================

fn centro(n: &No) -> (f64, f64) {
    (n.x + n.l / 2.0, n.y + n.a / 2.0)
}

/// Onde a reta do centro do nó até `para` cruza a borda dele.
fn borda(n: &No, para: (f64, f64)) -> (f64, f64) {
    let (cx, cy) = centro(n);
    let (dx, dy) = (para.0 - cx, para.1 - cy);
    if dx.abs() < 1e-6 && dy.abs() < 1e-6 {
        return (cx, cy);
    }
    let (rx, ry) = (n.l / 2.0, n.a / 2.0);
    match n.forma.as_str() {
        "caso_uso" | "inicial" | "final" | "final_fluxo" | "historico" | "bola" | "colaboracao" => {
            let k = 1.0 / ((dx / rx).powi(2) + (dy / ry).powi(2)).sqrt();
            (cx + dx * k, cy + dy * k)
        }
        "decisao" | "escolha" => {
            let k = 1.0 / (dx.abs() / rx + dy.abs() / ry);
            (cx + dx * k, cy + dy * k)
        }
        _ => {
            let kx = if dx.abs() > 1e-9 {
                rx / dx.abs()
            } else {
                f64::INFINITY
            };
            let ky = if dy.abs() > 1e-9 {
                ry / dy.abs()
            } else {
                f64::INFINITY
            };
            let k = kx.min(ky);
            (cx + dx * k, cy + dy * k)
        }
    }
}

/// x da linha de vida (ou da ativação que cobre `y`) olhando para `lado`.
fn x_na_vida(d: &Diagrama, vida: &No, y: f64, para_direita: bool) -> f64 {
    let mut x = vida.x + vida.l / 2.0;
    let mut melhor: Option<&No> = None;
    for a in d
        .nos
        .iter()
        .filter(|a| a.forma == "ativacao" && a.pai.as_deref() == Some(vida.id.as_str()))
    {
        if y >= a.y - 0.5 && y <= a.y + a.a + 0.5 && melhor.is_none_or(|m| a.x > m.x) {
            melhor = Some(a);
        }
    }
    if let Some(a) = melhor {
        x = if para_direita { a.x + a.l } else { a.x };
    }
    x
}

fn estilo_ligacao(tipo: &str) -> (&'static str, &'static str, &'static str) {
    // (classe do traço, marcador no início, marcador no fim)
    match tipo {
        "heranca" | "generalizacao_uc" => ("uml-ligacao", "", "uml-triangulo"),
        "realizacao" => ("uml-ligacao uml-tracejado", "", "uml-triangulo"),
        "composicao" => ("uml-ligacao", "uml-losango-cheio", ""),
        "agregacao" => ("uml-ligacao", "uml-losango", ""),
        "aninhamento" => ("uml-ligacao", "uml-contencao", ""),
        "associacao_dirigida" | "transicao" | "fluxo" | "assincrona" => {
            ("uml-ligacao", "", "uml-seta-aberta")
        }
        "dependencia" | "inclusao" | "extensao" | "resposta" | "criacao" => {
            ("uml-ligacao uml-tracejado", "", "uml-seta-aberta")
        }
        "mensagem" => ("uml-ligacao", "", "uml-seta-cheia"),
        "extensao_perfil" => ("uml-ligacao", "", "uml-triangulo-cheio"),
        "ancora" => ("uml-ligacao uml-tracejado", "", ""),
        _ => ("uml-ligacao", "", ""),
    }
}

fn traco(s: &mut String, pontos: &[(f64, f64)], tipo: &str) {
    let (classe, inicio, fim) = estilo_ligacao(tipo);
    let mut dd = String::new();
    for (i, (x, y)) in pontos.iter().enumerate() {
        let _ = write!(dd, "{}{x:.1},{y:.1}", if i == 0 { "M" } else { " L" });
    }
    let _ = write!(s, "<path d=\"{dd}\" class=\"{classe}\"");
    if !inicio.is_empty() {
        let _ = write!(s, " marker-start=\"url(#{inicio})\"");
    }
    if !fim.is_empty() {
        let _ = write!(s, " marker-end=\"url(#{fim})\"");
    }
    s.push_str("/>");
}

fn ligacao(s: &mut String, d: &Diagrama, g: &Ligacao, ocupados: &mut Vec<(f64, f64, f64, f64)>) {
    let (Some(a), Some(b)) = (d.no(&g.de), d.no(&g.para)) else {
        return;
    };
    // mensagens do diagrama de sequência
    if let Some(y) = g.y {
        mensagem(s, d, g, a, b, y);
        return;
    }
    let pontos = if a.id == b.id {
        // laço no próprio nó (transição para o mesmo estado)
        let (x1, y1) = (a.x + a.l * 0.7, a.y);
        let (x2, y2) = (a.x + a.l, a.y + a.a * 0.35);
        vec![
            (x1, y1),
            (x1, y1 - 26.0),
            (x2 + 28.0, y1 - 26.0),
            (x2 + 28.0, y2),
            (x2, y2),
        ]
    } else {
        let primeiro = g.pontos.first().copied().unwrap_or(centro(b));
        let ultimo = g.pontos.last().copied().unwrap_or(centro(a));
        let mut v = vec![borda(a, primeiro)];
        v.extend(g.pontos.iter().copied());
        v.push(borda(b, ultimo));
        v
    };
    traco(s, &pontos, &g.tipo);
    // rótulo no meio do trecho do meio
    let k = (pontos.len() - 1) / 2;
    let (p, q) = (pontos[k], pontos[k + 1]);
    let (mx, my) = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
    if let Some(r) = &g.rotulo {
        texto(s, mx, my - 6.0, r, "uml-rotulo", "middle");
    }
    let ponta = |s: &mut String, p: (f64, f64), q: (f64, f64), t: &str| {
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / len, dy / len);
        let (x, y) = (
            p.0 + ux * 22.0 - uy * 12.0,
            p.1 + uy * 22.0 + ux * 12.0 + 4.0,
        );
        texto(s, x, y, t, "uml-rotulo", "middle");
    };
    if let Some(t) = &g.mult_de {
        ponta(s, pontos[0], pontos[1], t);
    }
    if let Some(t) = &g.mult_para {
        let n = pontos.len();
        ponta(s, pontos[n - 1], pontos[n - 2], t);
    }
    // mensagens do diagrama de comunicação: uma seta por sentido, ao lado da
    // ligação, com as mensagens daquele sentido empilhadas junto dela
    if !g.mensagens.is_empty() {
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / len, dy / len);
        // no laço do próprio nó, o texto vai para fora
        let (nx, ny) = if a.id == b.id { (uy, -ux) } else { (-uy, ux) };
        for (lado, ida) in [(1.0, true), (-1.0, false)] {
            let grupo: Vec<&str> = g
                .mensagens
                .iter()
                .filter(|m| m.ida == ida)
                .map(|m| m.texto.as_str())
                .collect();
            if grupo.is_empty() {
                continue;
            }
            let (vx, vy) = (nx * lado, ny * lado);
            let ancora = if vx > 0.3 {
                "start"
            } else if vx < -0.3 {
                "end"
            } else {
                "middle"
            };
            let largura = grupo
                .iter()
                .map(|t| largura_texto(t, 12.0))
                .fold(0.0, f64::max);
            let n = grupo.len() as f64;
            // o bloco desliza pela ligação até achar um lugar livre
            let lugar = |t: f64| {
                let (cx, cy) = (p.0 + dx * t, p.1 + dy * t);
                let (bx, by) = (cx + vx * 14.0, cy + vy * 14.0);
                let (tx, ty) = (bx + vx * 12.0, by + vy * 12.0);
                let y0 = if vy >= 0.0 { ty } else { ty - n * 15.0 + 4.0 };
                let x0 = match ancora {
                    "start" => tx,
                    "end" => tx - largura,
                    _ => tx - largura / 2.0,
                };
                (bx, by, tx, ty, (x0, y0, x0 + largura, y0 + n * 15.0 + 2.0))
            };
            let cruza = |r: &(f64, f64, f64, f64), o: &(f64, f64, f64, f64)| {
                r.0 < o.2 && o.0 < r.2 && r.1 < o.3 && o.1 < r.3
            };
            let mut escolhido = lugar(0.5);
            for t in [0.5, 0.38, 0.62, 0.28, 0.72, 0.2, 0.8] {
                let l = lugar(t);
                if !ocupados.iter().any(|o| cruza(&l.4, o)) {
                    escolhido = l;
                    break;
                }
            }
            let (bx, by, tx, ty, r) = escolhido;
            ocupados.push(r);
            let sinal = if ida { 1.0 } else { -1.0 };
            let (ax, ay) = (bx - ux * 14.0 * sinal, by - uy * 14.0 * sinal);
            let (zx, zy) = (bx + ux * 14.0 * sinal, by + uy * 14.0 * sinal);
            let _ = write!(
                s,
                "<path d=\"M{ax:.1},{ay:.1} L{zx:.1},{zy:.1}\" class=\"uml-ligacao\" marker-end=\"url(#uml-seta-cheia)\"/>"
            );
            for (k, t) in grupo.iter().enumerate() {
                let y = if vy >= 0.0 {
                    ty + 10.0 + k as f64 * 15.0
                } else {
                    ty - (n - 1.0 - k as f64) * 15.0
                };
                texto(s, tx, y, t, "uml-rotulo", ancora);
            }
        }
    }
}

fn mensagem(s: &mut String, d: &Diagrama, g: &Ligacao, a: &No, b: &No, y: f64) {
    if a.id == b.id {
        let x = x_na_vida(d, a, y, true);
        let x2 = x_na_vida(d, a, y + 18.0, true);
        traco(
            s,
            &[(x, y), (x + 34.0, y), (x + 34.0, y + 18.0), (x2, y + 18.0)],
            &g.tipo,
        );
        if let Some(r) = &g.rotulo {
            texto(s, x + 40.0, y + 4.0, r, "uml-rotulo", "start");
        }
        return;
    }
    let direita = b.x > a.x;
    let x1 = x_na_vida(d, a, y, direita);
    let x2 = if g.tipo == "criacao" {
        if direita {
            b.x
        } else {
            b.x + b.l
        }
    } else {
        x_na_vida(d, b, y, !direita)
    };
    traco(s, &[(x1, y), (x2, y)], &g.tipo);
    if let Some(r) = &g.rotulo {
        let w = largura_texto(r, 12.0);
        let mx = (x1 + x2) / 2.0;
        // rótulo longo encosta na origem para não sair da mensagem
        let (tx, ancora) = if w > (x2 - x1).abs() - 10.0 {
            (
                x1 + if direita { 6.0 } else { -6.0 },
                if direita { "start" } else { "end" },
            )
        } else {
            (mx, "middle")
        };
        texto(s, tx, y - 6.0, r, "uml-rotulo", ancora);
    }
}
