//! Vetor, pilha, fila, fila circular e lista ligada.

use super::*;

/// Células lado a lado; devolve a altura usada. `chaves` tem uma por item;
/// os índices embaixo ficam no lugar (`<prefixo>i<n>`).
pub(super) fn vetor(
    m: &mut Montagem,
    x: f64,
    y: f64,
    itens: &[Elemento],
    chaves: &[String],
    indices: bool,
    prefixo: &str,
) -> f64 {
    if itens.is_empty() {
        vazio(m, x, y, "vazio");
        return ALTURA;
    }
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos);
    for (i, e) in itens.iter().enumerate() {
        let cx = x + i as f64 * (w + VAO_VETOR);
        m.k(chaves[i].clone()).caixa(cx, y, w, ALTURA, e);
        if indices && !e.resto {
            m.k(format!("{prefixo}i{i}")).texto(
                cx + w / 2.0,
                y + ALTURA + 14.0,
                &i.to_string(),
                "middle",
                true,
            );
        }
    }
    ALTURA + if indices { 18.0 } else { 0.0 }
}

pub(super) fn pilha(m: &mut Montagem, x: f64, y: f64, itens: &[Elemento]) {
    if itens.is_empty() {
        vazio(m, x, y, "pilha vazia");
        return;
    }
    // Contadas da base para o topo: empilhar não muda a chave das de baixo.
    let chaves = chaves_de("", itens);
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos).max(56.0);
    let passo = ALTURA + VAO;
    let n = itens.len() as f64;
    // O copo, aberto em cima, como a pilha do site.
    m.k("moldura")
        .moldura(x, y, w + 2.0 * FOLGA, n * passo - VAO + 2.0 * FOLGA, "cima");
    for (k, (e, c)) in itens.iter().zip(&chaves).rev().enumerate() {
        let tipo = if k == 0 {
            TipoCaixa::Ativo
        } else {
            TipoCaixa::Valor
        };
        m.k(c.clone())
            .caixa_tipo(x + FOLGA, y + FOLGA + k as f64 * passo, w, ALTURA, e, tipo);
    }
    let meio = y + FOLGA + ALTURA / 2.0;
    m.k("topo").rotulo(
        x + w + 2.0 * FOLGA + 14.0,
        meio + 4.5,
        "\u{2190} topo",
        "start",
    );
}

/// Os rótulos embaixo de uma fila (`↑` e o nome), juntando os que caem na
/// mesma célula. `marcas` traz o centro da célula, o nome e a chave.
pub(super) fn rotulos_embaixo(m: &mut Montagem, base: f64, marcas: &[(f64, String, &str)]) {
    for (cx, nome, chave) in marcas {
        m.k(format!("{chave}.l"))
            .rotulo(*cx, base + 14.0, "\u{2191}", "middle");
        m.k(chave.to_string())
            .rotulo(*cx, base + 30.0, nome, "middle");
    }
}

pub(super) fn fila(m: &mut Montagem, x: f64, y: f64, itens: &[Elemento], deque: bool) {
    if itens.is_empty() {
        vazio(m, x, y, if deque { "deque vazia" } else { "fila vazia" });
        return;
    }
    let chaves = chaves_de("", itens);
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos).max(44.0);
    let passo = w + VAO;
    let n = itens.len();
    // O tubo: as linhas de cima e de baixo, abertas nas pontas.
    m.k("moldura").moldura(
        x,
        y,
        n as f64 * passo - VAO + 2.0 * FOLGA,
        ALTURA + 2.0 * FOLGA,
        "lados",
    );
    for (i, (e, c)) in itens.iter().zip(&chaves).enumerate() {
        // Na fila, quem sai primeiro fica em evidência.
        let tipo = if !deque && i == 0 {
            TipoCaixa::Ativo
        } else {
            TipoCaixa::Valor
        };
        m.k(c.clone())
            .caixa_tipo(x + FOLGA + i as f64 * passo, y + FOLGA, w, ALTURA, e, tipo);
    }
    let (a, b) = if deque {
        ("inicio", "fim")
    } else {
        ("frente", "fim")
    };
    let centro = |i: usize| x + FOLGA + i as f64 * passo + w / 2.0;
    let base = y + ALTURA + 2.0 * FOLGA;
    if n == 1 {
        rotulos_embaixo(m, base, &[(centro(0), format!("{a}, {b}"), "frente")]);
    } else {
        rotulos_embaixo(
            m,
            base,
            &[
                (centro(0), a.to_string(), "frente"),
                (centro(n - 1), b.to_string(), "fim"),
            ],
        );
    }
}

/// Fila circular: os lugares fixos do vetor, com os índices, os livres
/// tracejados, a frente em evidência e uma seta de volta do último lugar
/// para o primeiro.
pub(super) fn fila_circular(
    m: &mut Montagem,
    x: f64,
    y: f64,
    itens: &[Elemento],
    inicio: usize,
    quantidade: usize,
) {
    if itens.is_empty() {
        vazio(m, x, y, "fila circular sem lugares");
        return;
    }
    let cap = itens.len();
    let ocupado = super::super::ocupados(cap, inicio, quantidade);
    let frente = inicio % cap;
    let ultimo = (cap - 1).to_string();
    let mut textos: Vec<&str> = itens
        .iter()
        .zip(&ocupado)
        .filter(|(_, &o)| o)
        .map(|(e, _)| e.texto.as_str())
        .collect();
    textos.push(&ultimo);
    let w = largura_celula(&textos).max(44.0);
    let passo = w + VAO;
    let topo = y + 26.0;
    let centro = |i: usize| x + i as f64 * passo + w / 2.0;
    if cap > 1 {
        let alto = topo - 16.0;
        m.k("volta").linha(
            vec![
                (centro(cap - 1), topo - 3.0),
                (centro(cap - 1), alto),
                (centro(0), alto),
                (centro(0), topo - 3.0),
            ],
            true,
            false,
            Vec::new(),
        );
        m.k("volta.t");
        etiqueta(m, (centro(0) + centro(cap - 1)) / 2.0, alto, "volta ao 0");
    }
    for (i, e) in itens.iter().enumerate() {
        let (el, tipo) = if !ocupado[i] {
            (
                Elemento {
                    marcas: e.marcas.clone(),
                    ..Default::default()
                },
                TipoCaixa::Livre,
            )
        } else if i == frente {
            (e.clone(), TipoCaixa::Ativo)
        } else {
            (e.clone(), TipoCaixa::Valor)
        };
        // Cada lugar tem posição fixa: a chave é o índice.
        m.k(format!("c{i}"))
            .caixa_tipo(x + i as f64 * passo, topo, w, ALTURA, &el, tipo);
        m.k(format!("ci{i}")).texto(
            centro(i),
            topo + ALTURA + 15.0,
            &i.to_string(),
            "middle",
            true,
        );
    }
    let base = topo + ALTURA + 20.0;
    let mut marcas = vec![(centro(frente), "frente".to_string(), "frente")];
    if quantidade > 0 {
        let fim = (inicio + quantidade.min(cap) - 1) % cap;
        if fim == frente {
            marcas[0].1 = "frente, fim".to_string();
        } else {
            marcas.push((centro(fim), "fim".to_string(), "fim"));
        }
    }
    rotulos_embaixo(m, base, &marcas);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn lista(
    m: &mut Montagem,
    x: f64,
    y: f64,
    nos: &[Elemento],
    dupla: bool,
    volta: Option<usize>,
    inicio: &str,
    fim: Option<&(String, Option<usize>)>,
) {
    let topo = y + 40.0;
    if nos.is_empty() {
        m.k("vazio")
            .texto(x, y + 20.0, &format!("{inicio} → nulo"), "start", false);
        return;
    }
    let chaves = chaves_de("l", nos);
    let ponteiro = 18.0;
    let vao = 40.0;
    let mut cx = x + if dupla { 50.0 } else { 0.0 };
    if dupla {
        m.k("nulo-antes")
            .texto(x, topo + ALTURA / 2.0 + 4.0, "nulo", "start", true);
        m.k("nulo-antes.l").linha(
            vec![
                (cx + 4.0, topo + ALTURA / 2.0),
                (x + 30.0, topo + ALTURA / 2.0),
            ],
            true,
            false,
            Vec::new(),
        );
    }
    let mut caixas: Vec<(f64, f64)> = Vec::new();
    for e in nos {
        let w = largura_celula(&[&e.texto]);
        caixas.push((cx, w));
        cx += w + EMENDA + ponteiro + vao;
    }
    for (i, e) in nos.iter().enumerate() {
        let c = &chaves[i];
        let (bx, w) = caixas[i];
        m.k(c.clone()).caixa(bx, topo, w, ALTURA, e);
        m.k(format!("{c}.p"))
            .ponteiro(bx + w + EMENDA, topo, ponteiro, ALTURA);
        let pc = bx + w + EMENDA + ponteiro / 2.0;
        let meio = topo + ALTURA / 2.0;
        if i + 1 < nos.len() {
            let alvo = caixas[i + 1].0;
            let seguinte = &chaves[i + 1];
            if dupla {
                m.k(format!("{c}>{seguinte}")).linha(
                    vec![(pc, meio - 6.0), (alvo, meio - 6.0)],
                    true,
                    false,
                    Vec::new(),
                );
                m.k(format!("{seguinte}>{c}")).linha(
                    vec![
                        (alvo + 4.0, meio + 6.0),
                        (bx + w + EMENDA + ponteiro, meio + 6.0),
                    ],
                    true,
                    false,
                    Vec::new(),
                );
            } else {
                m.k(format!("{c}>{seguinte}")).linha(
                    vec![(pc, meio), (alvo, meio)],
                    true,
                    false,
                    Vec::new(),
                );
            }
        } else if let Some(a) = volta {
            let (ax, aw) = caixas[a];
            let baixo = topo + ALTURA + 22.0;
            m.k(format!("{c}>{}", chaves[a])).linha(
                vec![
                    (pc, meio),
                    (pc + 24.0, meio),
                    (pc + 24.0, baixo),
                    (ax + aw / 2.0, baixo),
                    (ax + aw / 2.0, topo + ALTURA),
                ],
                true,
                false,
                Vec::new(),
            );
        } else {
            m.k("nulo-depois.l").linha(
                vec![(pc, meio), (pc + 30.0, meio)],
                true,
                false,
                Vec::new(),
            );
            m.k("nulo-depois")
                .texto(pc + 34.0, meio + 4.0, "nulo", "start", true);
        }
        let mut nomes = Vec::new();
        if i == 0 {
            nomes.push(inicio.to_string());
        }
        if let Some((nome, Some(f))) = fim {
            if *f == i {
                nomes.push(nome.clone());
            }
        }
        if !nomes.is_empty() {
            let meio_caixa = bx + w / 2.0;
            let nome = nomes.join(", ");
            m.k(format!("nome:{nome}"))
                .rotulo(meio_caixa, y + 10.0, &nome, "middle");
            m.k(format!("nome:{nome}.l")).linha(
                vec![(meio_caixa, y + 16.0), (meio_caixa, topo - 2.0)],
                true,
                false,
                Vec::new(),
            );
        }
    }
}

/// Espaço que o ponteiro de um nó ocupa e o vão até o nó seguinte.
const PONTEIRO: f64 = 18.0;
const VAO_NO: f64 = 40.0;
/// Altura de cada nome em cima de um nó.
pub(super) const ALTURA_NOME: f64 = 15.0;

/// As variáveis e os campos que apontam para um nó de lista, em cima dele:
/// uma seta só, e cada nome numa linha.
pub(super) fn nomes_em_cima(m: &mut Montagem, centro: f64, topo: f64, el: &Elemento, chave: &str) {
    if el.nomes.is_empty() {
        return;
    }
    let base = topo - 18.0;
    for (k, nome) in el.nomes.iter().rev().enumerate() {
        m.nomes.push((nome.to_string(), chave.to_string()));
        m.k(format!("nome:{nome}"))
            .rotulo(centro, base - k as f64 * ALTURA_NOME, nome, "middle");
    }
    let ultimo = el.nomes.last().map(|n| n.to_string()).unwrap_or_default();
    m.k(format!("nome:{ultimo}.l")).linha(
        vec![(centro, base + 4.0), (centro, topo - 2.0)],
        true,
        false,
        Vec::new(),
    );
}

/// Uma sequência de nós lado a lado; devolve o canto e a largura de cada um.
fn nos_em_linha(
    m: &mut Montagem,
    x: f64,
    topo: f64,
    nos: &[Elemento],
    chaves: &[String],
) -> Vec<(f64, f64)> {
    let mut cx = x;
    let mut caixas = Vec::new();
    for (e, c) in nos.iter().zip(chaves) {
        let w = largura_celula(&[&e.texto]);
        m.k(c.clone()).caixa(cx, topo, w, ALTURA, e);
        if !e.resto {
            m.k(format!("{c}.p"))
                .ponteiro(cx + w + EMENDA, topo, PONTEIRO, ALTURA);
        }
        nomes_em_cima(m, cx + w / 2.0, topo, e, c);
        caixas.push((cx, w));
        cx += w + EMENDA + PONTEIRO + VAO_NO;
    }
    caixas
}

/// Lista ligada no passo a passo: a sequência que começa na cabeça e, embaixo,
/// os nós que não estão nela (um recém-criado, um que acabou de sair), com a
/// seta deles para onde apontam de verdade.
pub(super) fn lista_do_passo(
    m: &mut Montagem,
    x: f64,
    y: f64,
    nos: &[Elemento],
    dupla: bool,
    volta: Option<usize>,
    p: &Passeio,
) {
    if nos.is_empty() {
        vazio(m, x, y, "lista vazia");
        return;
    }
    let andares = |xs: &[Elemento]| xs.iter().map(|e| e.nomes.len()).max().unwrap_or(0).max(1);
    let topo = y + 22.0 + ALTURA_NOME * andares(nos).max(2) as f64;
    let meio = topo + ALTURA / 2.0;
    let chaves = chaves_de("l", nos);
    let caixas = nos_em_linha(m, x, topo, nos, &chaves);
    let saida = |(bx, w): (f64, f64)| bx + w + EMENDA + PONTEIRO / 2.0;
    let uso = |i: usize| p.setas.get(i).copied().unwrap_or_default();
    for i in 0..nos.len() {
        let c = &chaves[i];
        let pc = saida(caixas[i]);
        if i + 1 < nos.len() {
            let desvio = if dupla { 6.0 } else { 0.0 };
            m.u(uso(i));
            m.k(format!("{c}>{}", chaves[i + 1])).linha(
                vec![(pc, meio - desvio), (caixas[i + 1].0, meio - desvio)],
                true,
                false,
                Vec::new(),
            );
        } else if let Some(a) = volta {
            let (ax, aw) = caixas[a];
            let baixo = topo + ALTURA + 22.0;
            m.u(uso(i));
            m.k(format!("{c}>{}", chaves[a])).linha(
                vec![
                    (pc, meio),
                    (pc + 24.0, meio),
                    (pc + 24.0, baixo),
                    (ax + aw / 2.0, baixo),
                    (ax + aw / 2.0, topo + ALTURA),
                ],
                true,
                false,
                Vec::new(),
            );
        } else if !nos[i].resto {
            m.u(uso(i));
            m.k("nulo-depois.l").linha(
                vec![(pc, meio), (pc + 30.0, meio)],
                true,
                false,
                Vec::new(),
            );
            m.k("nulo-depois")
                .texto(pc + 34.0, meio + 4.0, "nulo", "start", true);
        }
    }
    // o `anterior` de cada nó, como está guardado: some enquanto é nulo
    for (i, a) in p.anteriores.iter().enumerate() {
        let Some(a) = a else { continue };
        let chave = format!("{}<{}", chaves[*a], chaves[i]);
        if *a + 1 == i {
            m.k(chave).linha(
                vec![
                    (caixas[i].0 + 4.0, meio + 6.0),
                    (caixas[*a].0 + caixas[*a].1 + EMENDA + PONTEIRO, meio + 6.0),
                ],
                true,
                false,
                Vec::new(),
            );
        } else {
            let baixo = topo + ALTURA + 14.0;
            let (de, para) = (caixas[i], caixas[*a]);
            m.k(chave).linha(
                vec![
                    (de.0 + de.1 * 0.3, topo + ALTURA),
                    (de.0 + de.1 * 0.3, baixo),
                    (para.0 + para.1 * 0.7, baixo),
                    (para.0 + para.1 * 0.7, topo + ALTURA),
                ],
                true,
                false,
                Vec::new(),
            );
        }
    }
    let mut chao = topo + ALTURA + if volta.is_some() { 22.0 } else { 0.0 };
    for ramo in &p.ramos {
        let chaves_r = chaves_de("r", &ramo.nos);
        let total: f64 = ramo
            .nos
            .iter()
            .map(|e| largura_celula(&[&e.texto]) + EMENDA + PONTEIRO + VAO_NO)
            .sum();
        // termina um pouco antes do nó para onde aponta, e a seta sobe
        let alvo = ramo.alvo.map(|i| caixas[i].0 + caixas[i].1 / 2.0);
        let rx = alvo.map_or(x, |a| (a - total + VAO_NO - 26.0).max(x));
        let rtopo = chao + 26.0 + ALTURA_NOME * andares(&ramo.nos) as f64 + 8.0;
        let caixas_r = nos_em_linha(m, rx, rtopo, &ramo.nos, &chaves_r);
        let rmeio = rtopo + ALTURA / 2.0;
        for (i, c) in chaves_r.iter().enumerate() {
            let pc = saida(caixas_r[i]);
            if i + 1 < ramo.nos.len() {
                m.k(format!("{c}>{}", chaves_r[i + 1])).linha(
                    vec![(pc, rmeio), (caixas_r[i + 1].0, rmeio)],
                    true,
                    false,
                    Vec::new(),
                );
            } else if let (Some(ax), Some(a)) = (alvo, ramo.alvo) {
                let sobe = ax.max(pc + 18.0);
                let mut pontos = vec![(pc, rmeio), (sobe, rmeio)];
                if sobe > ax {
                    pontos.push((sobe, topo + ALTURA + 14.0));
                    pontos.push((ax, topo + ALTURA + 14.0));
                }
                pontos.push((ax, topo + ALTURA));
                m.k(format!("{c}>{}", chaves[a]))
                    .linha(pontos, true, false, Vec::new());
            } else {
                m.k(format!("{c}.nulo.l")).linha(
                    vec![(pc, rmeio), (pc + 30.0, rmeio)],
                    true,
                    false,
                    Vec::new(),
                );
                m.k(format!("{c}.nulo"))
                    .texto(pc + 34.0, rmeio + 4.0, "nulo", "start", true);
            }
        }
        chao = rtopo + ALTURA;
    }
}
