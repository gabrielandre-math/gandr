//! Tabela hash, matriz e dicionário.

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
