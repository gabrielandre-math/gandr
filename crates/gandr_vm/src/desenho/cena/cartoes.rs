//! Cartões de objetos: uma coluna para cada distância até a variável, e as
//! setas saindo do campo até o título do cartão que ele guarda.

use super::super::cartoes::{Cartao, Cartoes, NoCampo};
use super::*;

const PONTEIRO: f64 = 36.0;
/// Folga dentro do cartão.
const RECUO: f64 = 12.0;
const TITULO: f64 = 32.0;
const ENTRE_LINHAS: f64 = 6.0;
/// Espaço entre as colunas, sem contar os caminhos das setas.
const VAO_COLUNAS: f64 = 34.0;
const VAO_CARTOES: f64 = 22.0;
/// Distância entre duas setas que correm lado a lado.
const TRILHO: f64 = 9.0;
/// Entre duas setas que chegam no mesmo cartão.
const CHEGADA: f64 = 10.0;
const INDICE: f64 = 17.0;
/// Largura em que a fila de cartões muda de linha.
const LARGURA_DA_FILA: f64 = 640.0;

/// O tamanho de um cartão já medido.
struct Medida {
    largura: f64,
    altura: f64,
    /// Onde as casas começam, contado do canto do cartão.
    casas: f64,
    /// Largura comum das casas de um valor só.
    casa: f64,
    /// O topo de cada campo, contado do canto do cartão.
    campos: Vec<f64>,
}

/// O nome de um campo sai na fonte do código, em 12.
fn largura_rotulo(s: &str) -> f64 {
    s.chars().count() as f64 * 7.3
}

fn largura_itens(itens: &[Elemento]) -> f64 {
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    largura_celula(&textos)
}

fn medir(c: &Cartao) -> Medida {
    let rotulo = c
        .campos
        .iter()
        .map(|f| largura_rotulo(&f.nome))
        .fold(0.0, f64::max);
    let casas = if c.campos.is_empty() {
        RECUO
    } else {
        (RECUO + rotulo + 14.0).round()
    };
    let casa = c
        .campos
        .iter()
        .map(|f| match &f.valor {
            NoCampo::Casa { el, .. } => largura_celula(&[&el.texto]),
            _ => 0.0,
        })
        .fold(PONTEIRO, f64::max);
    let mut largura = (largura_valor(&c.titulo) + 2.0 * RECUO).max(76.0);
    let mut y = TITULO;
    let mut campos = Vec::new();
    for f in &c.campos {
        let (l, a, acima) = match &f.valor {
            NoCampo::Casa { .. } | NoCampo::Liga { .. } => (casa, ALTURA, 0.0),
            NoCampo::Casas { itens, vazio, .. } if itens.is_empty() => {
                (largura_texto(vazio, 12.0), ALTURA, 0.0)
            }
            NoCampo::Casas {
                itens,
                indices,
                apontados,
                ..
            } => (
                itens.len() as f64 * (largura_itens(itens) + VAO_VETOR) - VAO_VETOR,
                ALTURA + if *indices { INDICE } else { 0.0 },
                if apontados.is_empty() { 0.0 } else { 20.0 },
            ),
            NoCampo::Pares(ps) => {
                let (k, v) = larguras_dos_pares(ps);
                (
                    k + EMENDA + v,
                    ps.len() as f64 * (ALTURA + VAO_VETOR) - VAO_VETOR,
                    0.0,
                )
            }
        };
        largura = largura.max(casas + l + RECUO);
        campos.push(y + acima);
        y += acima + a + ENTRE_LINHAS;
    }
    if c.faltam > 0 {
        y += 18.0;
    }
    Medida {
        largura: largura.round(),
        altura: if c.campos.is_empty() {
            ALTURA
        } else {
            y - ENTRE_LINHAS + RECUO
        },
        casas,
        casa,
        campos,
    }
}

fn larguras_dos_pares(ps: &[(Elemento, Elemento)]) -> (f64, f64) {
    let ks: Vec<&str> = ps.iter().map(|(k, _)| k.texto.as_str()).collect();
    let vs: Vec<&str> = ps.iter().map(|(_, v)| v.texto.as_str()).collect();
    (largura_celula(&ks), largura_celula(&vs))
}

/// A chave do cartão: o número do objeto ou, sem ele, a posição.
fn chave_do(c: &Cartao, i: usize) -> String {
    match c.id {
        Some(id) => format!("o{id}"),
        None => format!("c{i}"),
    }
}

fn cartao(m: &mut Montagem, x: f64, y: f64, c: &Cartao, d: &Medida, chave: &str) {
    m.u(c.uso);
    m.k(format!("{chave}.moldura"))
        .moldura(x, y, d.largura, d.altura, "");
    m.k(format!("{chave}.titulo"))
        .texto(x + RECUO, y + 21.5, &c.titulo, "start", false);
    let cx = x + d.casas;
    for (f, topo) in c.campos.iter().zip(&d.campos) {
        let fy = y + topo;
        let k = format!("{chave}.{}", f.nome);
        m.k(format!("{k}.rotulo")).texto(
            x + RECUO,
            fy + ALTURA / 2.0 + 4.0,
            &f.nome,
            "start",
            true,
        );
        match &f.valor {
            NoCampo::Casa { el, livre } => {
                let tipo = if *livre {
                    TipoCaixa::Livre
                } else {
                    TipoCaixa::Valor
                };
                m.k(k).caixa_tipo(cx, fy, d.casa, ALTURA, el, tipo);
            }
            NoCampo::Liga { uso, .. } => {
                m.u(*uso);
                m.k(format!("{k}.p")).ponteiro(cx, fy, d.casa, ALTURA);
            }
            NoCampo::Casas { itens, vazio, .. } if itens.is_empty() => {
                m.k(format!("{k}.vazio"))
                    .texto(cx, fy + ALTURA / 2.0 + 4.0, vazio, "start", true);
            }
            NoCampo::Casas {
                itens,
                indices,
                apontados,
                ..
            } => {
                let w = largura_itens(itens);
                for (i, el) in itens.iter().enumerate() {
                    let ix = cx + i as f64 * (w + VAO_VETOR);
                    m.k(format!("{k}[{i}]")).caixa(ix, fy, w, ALTURA, el);
                    if *indices {
                        m.k(format!("{k}[{i}].i")).texto(
                            ix + w / 2.0,
                            fy + ALTURA + 13.0,
                            &i.to_string(),
                            "middle",
                            true,
                        );
                    }
                    let nomes: Vec<&str> = apontados
                        .iter()
                        .filter(|(_, p)| *p == i)
                        .map(|(n, _)| &**n)
                        .collect();
                    if !nomes.is_empty() {
                        m.k(format!("{k}.nome:{}", nomes.join(" "))).rotulo(
                            ix + w / 2.0,
                            fy - 6.0,
                            &nomes.join(" "),
                            "middle",
                        );
                    }
                }
            }
            NoCampo::Pares(ps) => {
                let (wk, wv) = larguras_dos_pares(ps);
                for (i, (c, v)) in ps.iter().enumerate() {
                    let ly = fy + i as f64 * (ALTURA + VAO_VETOR);
                    m.k(format!("{k}[{}].chave", c.texto))
                        .caixa(cx, ly, wk, ALTURA, c);
                    m.k(format!("{k}[{}]", c.texto))
                        .caixa(cx + wk + EMENDA, ly, wv, ALTURA, v);
                }
            }
        }
    }
    if c.faltam > 0 {
        let s = if c.faltam == 1 { "" } else { "s" };
        m.k(format!("{chave}.faltam")).texto(
            x + RECUO,
            y + d.altura - RECUO,
            &format!("mais {} campo{s}", c.faltam),
            "start",
            true,
        );
    }
}

pub(super) fn cartoes(m: &mut Montagem, x: f64, y: f64, cs: &Cartoes) {
    if cs.cartoes.is_empty() {
        vazio(m, x, y, "vazio");
        return;
    }
    let medidas: Vec<Medida> = cs.cartoes.iter().map(medir).collect();
    if cs.em_fila {
        em_fila(m, x, y, cs, &medidas);
    } else {
        em_colunas(m, x, y, cs, &medidas);
    }
    // mais largo que o painel, ele rola: a barra não fica em cima do desenho
    if m.max_x > 600.0 {
        let baixo = m.max_y + 12.0;
        m.ocupar(0.0, baixo);
    }
    if cs.faltam > 0 {
        let base = m.max_y + 22.0;
        let o_que = match (cs.em_fila, cs.faltam) {
            (true, 1) => "item",
            (true, _) => "itens",
            (false, 1) => "objeto",
            (false, _) => "objetos",
        };
        m.k("faltam").texto(
            x,
            base,
            &format!("mais {} {o_que}", cs.faltam),
            "start",
            true,
        );
    }
}

/// Os itens de um vetor misto: lado a lado, com a posição embaixo.
fn em_fila(m: &mut Montagem, x: f64, y: f64, cs: &Cartoes, medidas: &[Medida]) {
    let (mut cx, mut cy) = (x, y);
    let mut da_linha = 0.0_f64;
    for (i, (c, d)) in cs.cartoes.iter().zip(medidas).enumerate() {
        if cx > x && cx + d.largura > x + LARGURA_DA_FILA {
            cx = x;
            cy += da_linha + INDICE + 16.0;
            da_linha = 0.0;
        }
        // a posição faz parte da chave: o mesmo objeto pode estar em duas
        let chave = format!("{}@{i}", chave_do(c, i));
        cartao(m, cx, cy, c, d, &chave);
        m.k(format!("i{i}")).texto(
            cx + d.largura / 2.0,
            cy + d.altura + 14.0,
            &i.to_string(),
            "middle",
            true,
        );
        da_linha = da_linha.max(d.altura);
        cx += d.largura + 10.0;
    }
}

/// Uma seta entre dois cartões, do campo ao título.
struct Seta {
    de: usize,
    campo: usize,
    para: usize,
    uso: Usado,
}

fn em_colunas(m: &mut Montagem, x: f64, y: f64, cs: &Cartoes, medidas: &[Medida]) {
    let n = cs.cartoes.len();
    let mut setas: Vec<Seta> = Vec::new();
    for (de, c) in cs.cartoes.iter().enumerate() {
        for (campo, f) in c.campos.iter().enumerate() {
            if let NoCampo::Liga { cartao: para, uso } = f.valor {
                setas.push(Seta {
                    de,
                    campo,
                    para,
                    uso,
                });
            }
        }
    }
    // a coluna: quantas setas até chegar nele. A ordem dos cartões já é a de
    // chegada, então o primeiro sem coluna começa outra família na coluna 0
    let mut coluna = vec![usize::MAX; n];
    for r in 0..n {
        if coluna[r] != usize::MAX {
            continue;
        }
        coluna[r] = 0;
        let mut fila = std::collections::VecDeque::from([r]);
        while let Some(a) = fila.pop_front() {
            for s in setas.iter().filter(|s| s.de == a) {
                if coluna[s.para] == usize::MAX {
                    coluna[s.para] = coluna[a] + 1;
                    fila.push_back(s.para);
                }
            }
        }
    }
    let colunas = coluna.iter().max().map_or(0, |c| c + 1);
    let adiante = |s: &Seta| coluna[s.para] == coluna[s.de] + 1;
    let por_baixo: Vec<usize> = (0..setas.len()).filter(|&i| !adiante(&setas[i])).collect();
    // onde cada coluna começa: o vão cabe as setas que passam por ele
    let mut inicio = vec![0.0; colunas];
    let mut cx = x + if por_baixo.iter().any(|&i| coluna[setas[i].para] == 0) {
        22.0
    } else {
        0.0
    };
    for (c, onde) in inicio.iter_mut().enumerate() {
        *onde = cx;
        let largura = (0..n)
            .filter(|&i| coluna[i] == c)
            .map(|i| medidas[i].largura)
            .fold(0.0, f64::max);
        let passam = setas.iter().filter(|s| coluna[s.de] == c).count();
        let chegam = por_baixo
            .iter()
            .filter(|&&i| coluna[setas[i].para] == c + 1)
            .count();
        cx += largura + VAO_COLUNAS + TRILHO * (passam + chegam) as f64;
    }
    // com um cartão só, o nome já está na linha de cima
    let com_nomes = n > 1;
    let andares = |i: usize| -> f64 {
        if com_nomes && !cs.cartoes[i].nomes.is_empty() {
            20.0 + ALTURA_NOME * cs.cartoes[i].nomes.len() as f64
        } else {
            0.0
        }
    };
    let primeiro = (0..n)
        .filter(|&i| coluna[i] == 0)
        .map(andares)
        .fold(0.0, f64::max);
    let mut topo = vec![0.0; n];
    let mut livre = vec![y; colunas];
    let mut postos = vec![false; colunas];
    for i in 0..n {
        let c = coluna[i];
        let folga = if postos[c] { VAO_CARTOES } else { 0.0 };
        let minimo = if c == 0 && !postos[c] {
            y + primeiro
        } else {
            livre[c] + folga + andares(i)
        };
        // na altura do campo que aponta para ele, se der: a seta sai reta
        let campo = setas
            .iter()
            .find(|s| s.para == i && adiante(s))
            .map(|s| topo[s.de] + medidas[s.de].campos[s.campo] + (ALTURA - TITULO) / 2.0);
        topo[i] = campo.map_or(minimo, |a| a.max(minimo));
        livre[c] = topo[i] + medidas[i].altura;
        postos[c] = true;
    }
    let baixo = livre.iter().copied().fold(0.0, f64::max);
    let chaves: Vec<String> = (0..n).map(|i| chave_do(&cs.cartoes[i], i)).collect();
    for i in 0..n {
        let c = &cs.cartoes[i];
        let cx = inicio[coluna[i]];
        cartao(m, cx, topo[i], c, &medidas[i], &chaves[i]);
        if com_nomes {
            let el = Elemento {
                nomes: c.nomes.clone(),
                ..Default::default()
            };
            let meio = cx + (medidas[i].largura / 2.0).min(60.0);
            nomes_em_cima(m, meio, topo[i], &el, &format!("{}.moldura", chaves[i]));
        }
    }
    // o lado direito de cada coluna, onde os trilhos começam
    let direita = |c: usize| {
        inicio[c]
            + (0..n)
                .filter(|&i| coluna[i] == c)
                .map(|i| medidas[i].largura)
                .fold(0.0, f64::max)
    };
    let saida = |s: &Seta| {
        (
            inicio[coluna[s.de]] + medidas[s.de].casas + medidas[s.de].casa / 2.0,
            topo[s.de] + medidas[s.de].campos[s.campo] + ALTURA / 2.0,
        )
    };
    for c in 0..colunas {
        // quem desce mais de baixo vira antes, para as setas não se cruzarem
        let mut daqui: Vec<&Seta> = setas.iter().filter(|s| coluna[s.de] == c).collect();
        let desce = |s: &Seta| !adiante(s) || topo[s.para] + TITULO / 2.0 >= saida(s).1 - 1.0;
        daqui.sort_by(|a, b| {
            let (ya, yb) = (saida(a).1, saida(b).1);
            match (desce(a), desce(b)) {
                (true, true) => yb.total_cmp(&ya),
                (false, false) => ya.total_cmp(&yb),
                (da, _) => da.cmp(&true),
            }
        });
        for (k, s) in daqui.iter().enumerate() {
            let (px, py) = saida(s);
            let trilho = direita(c) + 14.0 + k as f64 * TRILHO;
            let ex = inicio[coluna[s.para]];
            // várias setas no mesmo cartão chegam uma abaixo da outra
            let ordem = setas
                .iter()
                .filter(|t| t.para == s.para)
                .position(|t| t.de == s.de && t.campo == s.campo)
                .unwrap_or(0);
            let espaco = (medidas[s.para].altura - TITULO / 2.0 - 8.0).max(0.0);
            let ey = topo[s.para] + TITULO / 2.0 + (ordem as f64 * CHEGADA).min(espaco);
            let campo = &cs.cartoes[s.de].campos[s.campo].nome;
            let pontos = if adiante(s) {
                vec![(px, py), (trilho, py), (trilho, ey), (ex, ey)]
            } else {
                // quem sai mais de baixo passa mais perto dos cartões
                let j = setas
                    .iter()
                    .filter(|t| !adiante(t) && saida(t).1 > saida(s).1)
                    .count() as f64;
                let chao = baixo + 16.0 + j * TRILHO;
                let volta = ex - 14.0 - j * 5.0;
                vec![
                    (px, py),
                    (trilho, py),
                    (trilho, chao),
                    (volta, chao),
                    (volta, ey),
                    (ex, ey),
                ]
            };
            m.u(s.uso);
            m.k(format!("{}.{campo}>{}", chaves[s.de], chaves[s.para]))
                .linha(pontos, true, false, Vec::new());
        }
    }
}
