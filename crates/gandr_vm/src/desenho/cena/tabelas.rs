//! Tabela hash, floresta da união e busca, matriz e dicionário.

use super::*;

pub(super) fn hash(m: &mut Montagem, x: f64, y: f64, baldes: &[(Elemento, Vec<Elemento>)]) {
    if baldes.is_empty() {
        vazio(m, x, y, "sem baldes");
        return;
    }
    // As entradas contam pela tabela toda: quando a tabela cresce, cada uma
    // muda de balde levando a mesma chave.
    let mut o = Ocorrencias::default();
    let indices: Vec<&str> = baldes.iter().map(|(i, _)| i.texto.as_str()).collect();
    let wi = largura_celula(&indices);
    for (k, (i, entradas)) in baldes.iter().enumerate() {
        let by = y + k as f64 * (ALTURA + 8.0);
        m.k(format!("b{k}")).caixa(x, by, wi, ALTURA, i);
        let meio = by + ALTURA / 2.0;
        if entradas.is_empty() {
            m.k(format!("b{k}.vazio"))
                .texto(x + wi + 12.0, meio + 4.0, "∅", "start", false);
            continue;
        }
        let mut cx = x + wi;
        for e in entradas {
            let c = o.chave("e", e);
            let w = largura_celula(&[&e.texto]);
            m.k(format!("{c}.l")).linha(
                vec![(cx, meio), (cx + 26.0, meio)],
                true,
                false,
                Vec::new(),
            );
            m.k(c).caixa(cx + 26.0, by, w, ALTURA, e);
            cx += 26.0 + w;
        }
    }
}

/// Linhas de uma coluna da tabela aberta: uma tabela maior continua ao lado.
const LINHAS_DA_ABERTA: usize = 12;

/// Os baldes no passo a passo: encadeada, uma linha por balde com as entradas
/// em fila; aberta, uma casa por balde, com a ordem da sondagem ao lado.
pub(super) fn baldes(
    m: &mut Montagem,
    x: f64,
    y: f64,
    baldes: &[Balde],
    (encadeada, de_nos): (bool, bool),
    fora: usize,
) {
    if baldes.is_empty() {
        vazio(m, x, y, "sem baldes");
        return;
    }
    let mut o = Ocorrencias::default();
    let textos: Vec<&str> = baldes
        .iter()
        .flat_map(|b| b.entradas.iter().map(|e| e.texto.as_str()))
        .collect();
    let we = largura_celula(&textos);
    let passo = ALTURA
        + match (encadeada, de_nos) {
            (true, true) => 20.0, // cabe o nome de uma variável embaixo do nó
            (true, false) => 8.0,
            _ => VAO_VETOR,
        };
    for (n, b) in baldes.iter().enumerate() {
        let k = &b.indice.texto;
        let (coluna, linha) = if encadeada {
            (0, n)
        } else {
            (n / LINHAS_DA_ABERTA, n % LINHAS_DA_ABERTA)
        };
        let bx = x + coluna as f64 * (22.0 + we + 104.0);
        let by = y + linha as f64 * passo;
        let meio = by + ALTURA / 2.0;
        m.k(format!("bi{k}"))
            .texto(bx + 14.0, meio + 4.0, k, "end", true);
        let mut cx = bx + 22.0;
        if encadeada {
            // a casa do vetor guarda a ponta da lista, e não um valor
            let vazia = b.entradas.is_empty();
            let mut casa = Elemento::novo(if vazia { "∅" } else { "" });
            casa.uso = b.indice.uso;
            let tipo = if vazia {
                TipoCaixa::Valor
            } else {
                TipoCaixa::Ponteiro
            };
            m.k(format!("b{k}"))
                .caixa_tipo(cx, by, ALTURA, ALTURA, &casa, tipo);
            cx += ALTURA;
            for (n, e) in b.entradas.iter().enumerate() {
                let c = o.chave("e", e);
                let w = largura_celula(&[&e.texto]);
                m.u(e.uso);
                m.k(format!("{c}.l")).linha(
                    vec![
                        (cx - if n == 0 { ALTURA / 2.0 } else { 0.0 }, meio),
                        (cx + 26.0, meio),
                    ],
                    true,
                    false,
                    Vec::new(),
                );
                m.k(c.clone()).caixa(cx + 26.0, by, w, ALTURA, e);
                if !e.nomes.is_empty() {
                    for nome in &e.nomes {
                        m.nomes.push((nome.to_string(), c.clone()));
                    }
                    let t: Vec<&str> = e.nomes.iter().map(|n| &**n).collect();
                    m.k(format!("nome:{}", t[0])).rotulo(
                        cx + 26.0 + w / 2.0,
                        by + ALTURA + 13.0,
                        &t.join(" "),
                        "middle",
                    );
                }
                cx += 26.0 + w;
            }
        } else {
            // a casa fica no lugar; a entrada entra e sai de dentro dela
            let mut casa = Elemento::novo("");
            let vazia = b.entradas.is_empty();
            if vazia {
                casa.uso = b.indice.uso;
            }
            let tipo = if vazia {
                TipoCaixa::Livre
            } else {
                TipoCaixa::Valor
            };
            m.k(format!("b{k}"))
                .caixa_tipo(cx, by, we, ALTURA, &casa, tipo);
            for e in b.entradas.iter().take(1) {
                m.k(o.chave("e", e)).caixa(cx, by, we, ALTURA, e);
            }
            cx += we;
            let nota = match (b.apagada, b.nota.is_empty()) {
                (true, true) => "apagada".to_string(),
                (true, false) => format!("apagada, {}", b.nota),
                _ => b.nota.clone(),
            };
            if !nota.is_empty() && b.indice.nomes.is_empty() {
                m.k(format!("b{k}.nota"))
                    .texto(cx + 10.0, meio + 4.0, &nota, "start", true);
            }
        }
        // o nome da variável que diz o balde, no fim da linha, como o do topo
        for nome in b.indice.nomes.iter() {
            let chave = format!("b{k}");
            m.nomes.push((nome.to_string(), chave));
            let t = format!("← {nome}");
            let w = largura_texto(&t, TAMANHO);
            m.k(format!("nome:{nome}"))
                .rotulo(cx + 10.0, meio + 4.0, &t, "start");
            cx += w + 10.0;
        }
    }
    if fora > 0 {
        let baixo = m.max_y + 20.0;
        m.k("sobra").texto(
            x,
            baixo,
            &format!("mais {fora} baldes fora do desenho"),
            "start",
            true,
        );
    }
}

/// União e busca: cada item com a seta para o pai, e embaixo o vetor `pai`.
pub(super) fn floresta(
    m: &mut Montagem,
    x: f64,
    y: f64,
    pai: &[i64],
    itens: &[Elemento],
    nome_do_vetor: &str,
) {
    let a = Arvore::de_pais(pai, itens);
    // Cada item tem seu lugar fixo: a chave é o índice.
    let chaves: Vec<String> = (0..pai.len()).map(|i| format!("u{i}")).collect();
    if a.raizes.is_empty() {
        vazio(m, x, y, "vazio");
        return;
    }
    let raio = |i: usize| -> f64 {
        (largura_valor(&itens[i].texto) / 2.0 + 9.0)
            .max(16.0)
            .round()
    };
    let p = dispor_arvore(&a, &|i| (2.0 * raio(i)) as i64, 18, 32);
    let maior = (0..pai.len()).map(raio).fold(16.0, f64::max);
    let entre = 2.0 * maior + 26.0;
    // em cima, o lugar do nome de uma variável que está numa raiz
    let topo = y + 14.0;
    let centro = |i: usize| (x + p.x[i] as f64, topo + maior + p.nivel[i] as f64 * entre);
    for i in 0..pai.len() {
        if let Some(q) = p.pai[i] {
            let (de, para) = encurtar(centro(i), centro(q), raio(i), raio(q) + 2.0);
            m.u(itens[i].uso);
            m.k(format!("{}>pai", chaves[i]))
                .linha(vec![de, para], true, false, Vec::new());
        }
    }
    for (i, el) in itens.iter().enumerate().take(pai.len()) {
        let (cx, cy) = centro(i);
        // quem mudou foi a seta (e a casa do vetor), não o item
        let mut no = el.clone();
        if no.uso == Usado::Escrita {
            no.uso = Usado::Nao;
        }
        m.k(chaves[i].clone()).circulo(cx, cy, raio(i), &no);
        // numa raiz o nome vai em cima; nos outros, embaixo ou ao lado das setas que chegam
        let folha = a.nos[i].filhos.iter().all(Option::is_none);
        for (k, nome) in el.nomes.iter().enumerate() {
            m.nomes.push((nome.to_string(), chaves[i].clone()));
            m.k(format!("nome:{nome}"));
            let k = k as f64 * 13.0;
            if p.pai[i].is_none() {
                m.rotulo(cx, cy - raio(i) - 5.0 - k, nome, "middle");
            } else if folha {
                m.rotulo(cx, cy + raio(i) + 13.0 + k, nome, "middle");
            } else {
                m.rotulo(cx + raio(i) + 5.0, cy + 4.0 + k, nome, "start");
            }
        }
    }
    let h = topo + 2.0 * maior + (p.niveis as f64 - 1.0) * entre + 16.0;
    let valores: Vec<Elemento> = pai
        .iter()
        .zip(itens)
        .map(|(p, e)| Elemento {
            texto: p.to_string(),
            marcas: e.marcas.clone(),
            uso: e.uso,
            ..Default::default()
        })
        .collect();
    m.k("rotulo-pai")
        .texto(x, h + 16.0, nome_do_vetor, "start", true);
    let chaves: Vec<String> = (0..valores.len()).map(|i| format!("up{i}")).collect();
    vetor(m, x, h + 24.0, &valores, &chaves, true, "up");
}

pub(super) fn matriz(m: &mut Montagem, x: f64, y: f64, linhas: &[Vec<Elemento>]) {
    if linhas.is_empty() {
        vazio(m, x, y, "matriz vazia");
        return;
    }
    let colunas = linhas.iter().map(|l| l.len()).max().unwrap_or(0);
    let textos: Vec<&str> = linhas.iter().flatten().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos);
    let x0 = x + 24.0;
    let y0 = y + 18.0;
    let pw = w + VAO_VETOR;
    let pa = ALTURA + VAO_VETOR;
    for j in 0..colunas {
        m.k(format!("mc{j}")).texto(
            x0 + j as f64 * pw + w / 2.0,
            y + 10.0,
            &j.to_string(),
            "middle",
            true,
        );
    }
    for (i, l) in linhas.iter().enumerate() {
        let ly = y0 + i as f64 * pa;
        m.k(format!("ml{i}")).texto(
            x + 16.0,
            ly + ALTURA / 2.0 + 4.0,
            &i.to_string(),
            "end",
            true,
        );
        for j in 0..colunas {
            let el = l.get(j).cloned().unwrap_or_default();
            m.k(format!("m{i},{j}"))
                .caixa(x0 + j as f64 * pw, ly, w, ALTURA, &el);
        }
    }
}

pub(super) fn tabela(m: &mut Montagem, x: f64, y: f64, pares: &[(Elemento, Elemento)]) {
    if pares.is_empty() {
        vazio(m, x, y, "dicionário vazio");
        return;
    }
    let chaves = chaves_de("k", pares.iter().map(|(k, _)| k));
    let ks: Vec<&str> = pares.iter().map(|(k, _)| k.texto.as_str()).collect();
    let vs: Vec<&str> = pares.iter().map(|(_, v)| v.texto.as_str()).collect();
    let (wk, wv) = (largura_celula(&ks), largura_celula(&vs));
    for (i, (k, v)) in pares.iter().enumerate() {
        let ly = y + i as f64 * (ALTURA + VAO_VETOR);
        m.k(chaves[i].clone()).caixa(x, ly, wk, ALTURA, k);
        m.k(format!("{}.v", chaves[i]))
            .caixa(x + wk + EMENDA, ly, wv, ALTURA, v);
    }
}
