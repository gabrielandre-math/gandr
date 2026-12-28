//! Vetor, pilha, fila, fila circular e lista ligada.

use super::arvores::{largura_da_chave, paginas};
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

// ----- no passo a passo ---------------------------------------------------------------

/// Espaço que o ponteiro de um nó ocupa e o vão até o nó seguinte.
const PONTEIRO: f64 = 18.0;
const VAO_NO: f64 = 40.0;
/// Altura de cada nome em cima (ou embaixo) do que ele aponta.
pub(super) const ALTURA_NOME: f64 = 15.0;
/// O que a seta para o nulo ocupa, com a palavra.
const NULO: f64 = 64.0;

/// Quem tem nome numa fila de casas: o centro, os nomes e a chave da peça.
type Nomeado<'n> = (f64, &'n [Txt], &'n str);

/// Onde cada nome fica, para nenhum encostar no do vizinho nem ficar no
/// caminho da seta dele: o centro e o andar (0 é o mais perto da casa), na
/// ordem do mais perto para o mais longe. E quantos andares são.
///
/// O terceiro nome da mesma casa divide o segundo andar com o anterior, se
/// couber: a fila não desce por causa dele.
fn andares_dos_nomes(quem: &[Nomeado<'_>]) -> (Vec<Vec<(f64, usize)>>, usize) {
    let mut ocupado: Vec<Vec<(f64, f64)>> = Vec::new();
    let livre = |ocupado: &[Vec<(f64, f64)>], k: usize, a: f64, b: f64| {
        ocupado
            .get(k)
            .is_none_or(|xs| xs.iter().all(|(x, y)| *y <= a || *x >= b))
    };
    let por = |ocupado: &mut Vec<Vec<(f64, f64)>>, k: usize, a: f64, b: f64| {
        if ocupado.len() <= k {
            ocupado.resize(k + 1, Vec::new());
        }
        ocupado[k].push((a, b));
    };
    let mut r = Vec::new();
    for (centro, nomes, _) in quem {
        let meia = |nome: &Txt| largura_nome(nome) / 2.0 + 4.0;
        let mut meus: Vec<(f64, usize)> = Vec::new();
        let mut fila: Vec<&Txt> = nomes.iter().rev().collect();
        while !fila.is_empty() {
            let nome = fila.remove(0);
            if let (1, [outro]) = (meus.len(), fila.as_slice()) {
                let (l, m) = (2.0 * meia(outro), 2.0 * meia(nome));
                let (a, b) = (centro - (l + m) / 2.0, centro + (l + m) / 2.0);
                let k = meus[0].1 + 1;
                if a > 0.0 && livre(&ocupado, k, a, b) {
                    por(&mut ocupado, k, a, b);
                    meus.push((b - m / 2.0, k));
                    meus.push((a + l / 2.0, k));
                    break;
                }
            }
            let (a, b) = (centro - meia(nome), centro + meia(nome));
            let mut k = meus.last().map_or(0, |(_, k)| k + 1);
            // a seta do primeiro nome desce até a casa: nada no caminho
            while !livre(&ocupado, k, a, b)
                || meus.is_empty()
                    && (0..k).any(|j| !livre(&ocupado, j, centro - 3.0, centro + 3.0))
            {
                k += 1;
            }
            if meus.is_empty() {
                for j in 0..k {
                    por(&mut ocupado, j, centro - 3.0, centro + 3.0);
                }
            }
            por(&mut ocupado, k, a, b);
            meus.push((*centro, k));
        }
        r.push(meus);
    }
    let n = ocupado.len();
    (r, n)
}

/// O maior nome entre os que apontam para alguma casa: metade dele pode sair
/// para a esquerda da primeira.
fn recuo_dos_nomes<'n>(itens: impl Iterator<Item = &'n Elemento>, w: f64) -> f64 {
    let maior = itens
        .flat_map(|e| &e.nomes)
        .map(|t| largura_nome(t))
        .fold(0.0, f64::max);
    ((maior - w) / 2.0).max(12.0).ceil()
}

/// Largura de um nome de variável no desenho.
pub(super) fn largura_nome(nome: &str) -> f64 {
    nome.chars().count() as f64 * 7.2
}

/// As variáveis e os campos que apontam para uma casa, em cima dela (ou
/// embaixo), com uma seta só. `borda` é o lado da casa de onde saem.
fn nomes_na_fila(m: &mut Montagem, quem: &[Nomeado<'_>], borda: f64, em_cima: bool, chave: &str) {
    let (andares, _) = andares_dos_nomes(quem);
    let sinal = if em_cima { -1.0 } else { 1.0 };
    let altura = |k: usize| {
        let base = if em_cima { borda - 18.0 } else { borda + 27.0 };
        base + sinal * k as f64 * ALTURA_NOME
    };
    for ((centro, nomes, alvo), ks) in quem.iter().zip(andares) {
        for (nome, (cx, k)) in nomes.iter().rev().zip(&ks) {
            m.nomes.push((nome.to_string(), alvo.to_string()));
            m.k(format!("{chave}:{nome}"))
                .rotulo(*cx, altura(*k), nome, "middle");
        }
        let (Some(perto), Some((_, k))) = (nomes.last(), ks.first()) else {
            continue;
        };
        let de = if em_cima {
            altura(*k) + 4.0
        } else {
            altura(*k) - 11.0
        };
        m.k(format!("{chave}:{perto}.l")).linha(
            vec![(*centro, de), (*centro, borda + sinal * 2.0)],
            true,
            false,
            Vec::new(),
        );
    }
}

/// Os itens com nome de uma fila de casas de largura `w`, a cada `passo`.
fn nomeados<'n>(
    itens: &'n [Elemento],
    chaves: &'n [String],
    x: f64,
    w: f64,
    passo: f64,
) -> Vec<Nomeado<'n>> {
    itens
        .iter()
        .zip(chaves)
        .enumerate()
        .filter(|(_, (e, _))| !e.nomes.is_empty())
        .map(|(i, (e, c))| (x + i as f64 * passo + w / 2.0, &e.nomes[..], c.as_str()))
        .collect()
}

/// A caixa de um item: tracejada, se o lugar está vago ou se ela só diz
/// quantos ficaram de fora.
pub(super) fn casa(m: &mut Montagem, x: f64, y: f64, w: f64, e: &Elemento) {
    let tipo = if e.livre {
        TipoCaixa::Livre
    } else {
        TipoCaixa::Valor
    };
    m.caixa_tipo(x, y, w, ALTURA, e, tipo);
}

/// As chaves dos itens, com uma para cada aviso do que ficou de fora.
fn chaves_do_passo(prefixo: &str, itens: &[Elemento]) -> Vec<String> {
    let mut avisos = 0;
    chaves_de(prefixo, itens)
        .into_iter()
        .zip(itens)
        .map(|(c, e)| {
            if e.resto {
                avisos += 1;
                format!("{prefixo}mais{avisos}")
            } else {
                c
            }
        })
        .collect()
}

/// A pilha num vetor de tamanho fixo ou grande demais: cada casa com a
/// posição, os lugares vagos tracejados e, à direita, o que aponta para onde.
pub(super) fn pilha_do_passo(m: &mut Montagem, x: f64, y: f64, itens: &[Elemento]) {
    // o topo em -1: o nome espera embaixo da primeira casa
    let (chao, itens) = match itens.split_first() {
        Some((e, resto)) if e.livre && !e.resto && e.indice.is_none() => (Some(e), resto),
        _ => (None, itens),
    };
    // e o topo logo depois da última casa, em cima dela
    let (teto, itens) = match itens.split_last() {
        Some((e, resto)) if e.livre && !e.resto && e.indice.is_none() && chao.is_none() => {
            (Some(e), resto)
        }
        _ => (None, itens),
    };
    if itens.is_empty() {
        vazio(m, x, y, "pilha vazia");
        return;
    }
    let y = if teto.is_some() { y + 24.0 } else { y };
    let com_posicao = itens.iter().any(|e| e.indice.is_some());
    let chaves: Vec<String> = if com_posicao {
        // o lugar é fixo: o valor muda dentro dele
        chaves_do_passo("", itens)
            .into_iter()
            .zip(itens)
            .map(|(c, e)| match e.indice {
                Some(i) if !e.resto => format!("c{i}"),
                _ => c,
            })
            .collect()
    } else {
        chaves_do_passo("", itens)
    };
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos).max(56.0);
    let passo = ALTURA + VAO;
    let n = itens.len();
    let px = if com_posicao { x + 22.0 } else { x };
    m.k("moldura").moldura(
        px,
        y,
        w + 2.0 * FOLGA,
        n as f64 * passo - VAO + 2.0 * FOLGA,
        "cima",
    );
    let topo_da = |i: usize| y + FOLGA + (n - 1 - i) as f64 * passo;
    let ultimo = itens.iter().rposition(|e| !e.livre);
    let tem_topo = chao.is_some()
        || teto.is_some()
        || itens.iter().any(|e| {
            e.nomes
                .iter()
                .any(|t| t.starts_with("topo") || **t == *"top")
        });
    for (i, (e, c)) in itens.iter().zip(&chaves).enumerate() {
        let cy = topo_da(i);
        if let Some(k) = e.indice.filter(|_| !e.resto) {
            m.k(format!("ci{k}")).texto(
                px - 8.0,
                cy + ALTURA / 2.0 + 4.0,
                &k.to_string(),
                "end",
                true,
            );
        }
        m.k(c.clone());
        casa(m, px + FOLGA, cy, w, e);
    }
    let mut ao_lado = |cy: f64, nomes: &[Txt], do_topo: bool, chave: &str| {
        let mut tx = px + w + 2.0 * FOLGA + 14.0;
        let topo = Txt::from("topo");
        let todos = do_topo.then_some(&topo).into_iter().chain(nomes);
        for (k, nome) in todos.enumerate() {
            let t = match k {
                0 => format!("\u{2190} {nome}"),
                _ => nome.to_string(),
            };
            if !do_topo || k > 0 {
                m.nomes.push((nome.to_string(), chave.to_string()));
            }
            m.k(if do_topo && k == 0 {
                "topo".to_string()
            } else {
                format!("nome:{nome}")
            })
            .rotulo(tx, cy + 4.5, &t, "start");
            tx += largura_nome(&t) + 12.0;
        }
    };
    for (i, (e, c)) in itens.iter().zip(&chaves).enumerate() {
        let do_topo = !tem_topo && ultimo == Some(i);
        ao_lado(topo_da(i) + ALTURA / 2.0, &e.nomes, do_topo, c);
    }
    if let Some(e) = teto {
        ao_lado(y - 12.0, &e.nomes, false, "teto");
    }
    if let Some(e) = chao {
        ao_lado(
            y + n as f64 * passo + 2.0 * FOLGA + 6.0,
            &e.nomes,
            false,
            "chao",
        );
    }
}

/// A fila no passo a passo: as casas em ordem e, embaixo, quem aponta para
/// cada uma.
pub(super) fn fila_do_passo(m: &mut Montagem, x: f64, y: f64, itens: &[Elemento]) {
    let chaves = chaves_do_passo("", itens);
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos).max(44.0);
    let passo = w + VAO;
    let x = x + recuo_dos_nomes(itens.iter(), w);
    m.k("moldura").moldura(
        x,
        y,
        itens.len() as f64 * passo - VAO + 2.0 * FOLGA,
        ALTURA + 2.0 * FOLGA,
        "lados",
    );
    for (i, (e, c)) in itens.iter().zip(&chaves).enumerate() {
        m.k(c.clone());
        casa(m, x + FOLGA + i as f64 * passo, y + FOLGA, w, e);
    }
    let quem = nomeados(itens, &chaves, x + FOLGA, w, passo);
    nomes_na_fila(m, &quem, y + ALTURA + 2.0 * FOLGA, false, "nome");
}

/// A fila num vetor de tamanho fixo: os lugares na posição deles, os vagos
/// tracejados e, na circular, a volta do último para o primeiro.
pub(super) fn lugares(m: &mut Montagem, x: f64, y: f64, itens: &[Elemento], circular: bool) {
    if itens.is_empty() {
        vazio(m, x, y, "fila sem lugares");
        return;
    }
    let chaves: Vec<String> = chaves_do_passo("", itens)
        .into_iter()
        .zip(itens)
        .map(|(c, e)| match e.indice {
            Some(i) if !e.resto => format!("c{i}"),
            _ => c,
        })
        .collect();
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos).max(44.0);
    let passo = w + VAO;
    let x = x + recuo_dos_nomes(itens.iter(), w);
    let volta = circular && itens.len() > 1;
    let topo = if volta { y + 26.0 } else { y };
    let centro = |i: usize| x + i as f64 * passo + w / 2.0;
    if volta {
        let (a, b, alto) = (centro(0), centro(itens.len() - 1), topo - 16.0);
        m.k("volta").linha(
            vec![(b, topo - 3.0), (b, alto), (a, alto), (a, topo - 3.0)],
            true,
            false,
            Vec::new(),
        );
        m.k("volta.t");
        etiqueta(m, (a + b) / 2.0, alto, "volta ao 0");
    }
    for (i, (e, c)) in itens.iter().zip(&chaves).enumerate() {
        m.k(c.clone());
        casa(m, x + i as f64 * passo, topo, w, e);
        if let Some(k) = e.indice.filter(|_| !e.resto) {
            m.k(format!("ci{k}")).texto(
                centro(i),
                topo + ALTURA + 15.0,
                &k.to_string(),
                "middle",
                true,
            );
        }
    }
    let quem = nomeados(itens, &chaves, x, w, passo);
    nomes_na_fila(m, &quem, topo + ALTURA + 18.0, false, "nome");
}

/// Quantas casas do vetor de um heap grande cabem em cada linha.
const CASAS_POR_LINHA: usize = 11;

/// O vetor de um heap, embaixo da árvore, com os mesmos nomes nas mesmas
/// posições. O de um heap grande, que já vem em pedaços, quebra em linhas
/// para não ficar bem mais largo que a árvore.
pub(super) fn vetor_do_heap(m: &mut Montagem, x: f64, y: f64, itens: &[Elemento]) {
    let chaves = chaves_do_passo("hv", itens);
    let textos: Vec<&str> = itens.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos);
    let passo = w + VAO_VETOR;
    let x = x + recuo_dos_nomes(itens.iter(), w);
    let inteiro = !itens.iter().any(|e| e.resto);
    let por_linha = if inteiro {
        itens.len().max(1)
    } else {
        CASAS_POR_LINHA
    };
    let mut y = y + 22.0;
    for (itens, chaves) in itens.chunks(por_linha).zip(chaves.chunks(por_linha)) {
        let quem = nomeados(itens, chaves, x, w, passo);
        let (_, andares) = andares_dos_nomes(&quem);
        let reserva = match (quem.is_empty(), inteiro) {
            (true, true) => 1,
            (false, true) => andares.max(2),
            (_, false) => andares.max(1),
        };
        let topo = y + ALTURA_NOME * reserva as f64;
        for (i, (e, c)) in itens.iter().zip(chaves).enumerate() {
            let cx = x + i as f64 * passo;
            m.k(c.clone());
            casa(m, cx, topo, w, e);
            if let Some(k) = e.indice.filter(|_| !e.resto) {
                m.k(format!("hvi{k}")).texto(
                    cx + w / 2.0,
                    topo + ALTURA + 14.0,
                    &k.to_string(),
                    "middle",
                    true,
                );
            }
        }
        // os nomes já contam na árvore: aqui são só o desenho
        let antes = m.nomes.len();
        nomes_na_fila(m, &quem, topo, true, "nomev");
        m.nomes.truncate(antes);
        y = topo + ALTURA + 22.0;
    }
}

/// Onde cada parte de um nó de lista fica.
#[derive(Clone, Copy, Default)]
struct Posto {
    /// As bordas do nó inteiro.
    x0: f64,
    x1: f64,
    /// A parte do valor.
    xv: f64,
    w: f64,
    /// O centro da parte do `proximo` e a da `anterior`.
    prox: f64,
    ant: f64,
    topo: f64,
}

impl Posto {
    fn meio(&self) -> f64 {
        self.topo + ALTURA / 2.0
    }
    fn base(&self) -> f64 {
        self.topo + ALTURA
    }
    /// O ponto da borda onde uma seta que vem de `x` chega: reto, se der.
    fn chegada(&self, x: f64, dupla: bool) -> f64 {
        // no valor, e não nas pontas: a seta aponta para o nó, não para um campo dele
        let folga = if dupla { 2.0 } else { 6.0 };
        let (a, b) = (self.xv + folga, self.xv + self.w - folga);
        if (a..=b).contains(&x) {
            x
        } else {
            self.xv + self.w / 2.0
        }
    }
}

/// Até onde vai uma linha de nós soltos.
const LADO_A_LADO: f64 = 620.0;

/// Lista ligada no passo a passo: em cima a sequência que começa na cabeça;
/// embaixo, os nós que não estão nela (um recém-criado, um que acabou de
/// sair). Cada ligação vai para onde está guardada, o nulo inclusive.
pub(super) fn lista_do_passo(m: &mut Montagem, x: f64, y: f64, dupla: bool, p: &Passeio) {
    if p.nos.is_empty() {
        vazio(m, x, y, "lista vazia");
        return;
    }
    let nos = &p.nos;
    let elementos: Vec<Elemento> = nos.iter().map(|n| n.el.clone()).collect();
    let chaves = chaves_do_passo("l", &elementos);
    let proxima = |i: usize| p.setas.iter().find(|s| s.de == i && !s.anterior);
    // um bloco que guarda vários valores tem uma casa para cada
    let do_valor = |i: usize| match nos[i].el.celulas.len() {
        0 => largura_celula(&[&nos[i].el.texto]),
        n => n as f64 * (largura_da_chave(&nos[i].el) + EMENDA) - EMENDA,
    };
    let largura = |i: usize| {
        let w = do_valor(i);
        let partes = if nos[i].el.resto {
            0.0
        } else if dupla {
            2.0 * (EMENDA + PONTEIRO)
        } else {
            EMENDA + PONTEIRO
        };
        w + partes
    };
    let por = |i: usize, x0: f64, topo: f64| -> Posto {
        let w = do_valor(i);
        let x1 = x0 + largura(i);
        let pontas = !nos[i].el.resto;
        let antes = if pontas && (dupla || nos[i].virado) {
            PONTEIRO + EMENDA
        } else {
            0.0
        };
        let prox = match (pontas, nos[i].virado) {
            (false, _) => x1,
            (_, true) => x0 + PONTEIRO / 2.0,
            _ => x1 - PONTEIRO / 2.0,
        };
        Posto {
            x0,
            x1,
            xv: x0 + antes,
            w,
            prox,
            ant: x0 + PONTEIRO / 2.0,
            topo,
        }
    };
    let do_andar = |a: usize| (0..nos.len()).filter(move |&i| nos[i].andar == a);
    // o que vem depois de um nó na mesma fila
    let vao = |i: usize| {
        let nulo_no_meio = !nos[i].virado && proxima(i).is_some_and(|s| s.para.is_none());
        if nulo_no_meio {
            NULO + 24.0
        } else {
            VAO_NO
        }
    };
    // lugar para o nulo à esquerda do primeiro
    let recuo = |i: usize| {
        if dupla || nos[i].virado {
            NULO
        } else {
            0.0
        }
    };

    // a fila de cima
    let mut postos = vec![Posto::default(); nos.len()];
    let x = x + if dupla {
        0.0
    } else {
        recuo_dos_nomes(nos.iter().map(|n| &n.el), 36.0)
    };
    let mut cx = x + do_andar(0).next().map_or(0.0, recuo);
    for i in do_andar(0) {
        postos[i] = por(i, cx, 0.0);
        cx = postos[i].x1 + vao(i);
    }
    let em_cima: Vec<Nomeado<'_>> = do_andar(0)
        .filter(|&i| !nos[i].el.nomes.is_empty())
        .map(|i| {
            let c = postos[i].xv + postos[i].w / 2.0;
            (c, &nos[i].el.nomes[..], chaves[i].as_str())
        })
        .collect();
    let (_, andares) = andares_dos_nomes(&em_cima);
    let topo = y + 22.0 + ALTURA_NOME * andares.max(2) as f64;
    for i in do_andar(0) {
        postos[i].topo = topo;
    }

    // as setas que dão a volta por baixo da fila de cima, uma mais funda que
    // a outra, e o nulo de um `anterior` no meio
    let vizinhos = |s: &Seta, para: usize| {
        nos[s.de].andar == nos[para].andar
            && if s.anterior || nos[s.de].virado {
                para + 1 == s.de
            } else {
                para == s.de + 1
            }
    };
    let arcos: Vec<usize> = (0..p.setas.len())
        .filter(|&k| {
            let s = &p.setas[k];
            s.para
                .is_some_and(|b| nos[s.de].andar == 0 && nos[b].andar == 0 && !vizinhos(s, b))
        })
        .collect();
    let primeiro = |i: usize| i == 0 || nos[i - 1].andar != nos[i].andar;
    let nulo_embaixo = p
        .setas
        .iter()
        .any(|s| s.anterior && s.para.is_none() && !primeiro(s.de));
    let mut fundo = topo + ALTURA;
    if !arcos.is_empty() {
        fundo += 8.0 + 10.0 * arcos.len() as f64;
    }
    if nulo_embaixo {
        fundo = fundo.max(topo + ALTURA + 28.0);
    }

    // as outras filas: cada uma o mais perto possível de para onde aponta, e
    // lado a lado enquanto couber
    let ultimo_andar = nos.iter().map(|n| n.andar).max().unwrap_or(0);
    let mut linhas: Vec<Vec<(f64, f64)>> = Vec::new();
    let mut linha_do: Vec<usize> = vec![0; ultimo_andar + 1];
    #[allow(clippy::needless_range_loop)]
    for a in 1..=ultimo_andar {
        let v: Vec<usize> = do_andar(a).collect();
        let (Some(&i0), Some(&fim)) = (v.first(), v.last()) else {
            continue;
        };
        let total: f64 = v.iter().map(|&i| largura(i)).sum::<f64>()
            + v[..v.len() - 1].iter().map(|&i| vao(i)).sum::<f64>();
        let alvo = proxima(fim)
            .and_then(|s| s.para)
            .filter(|&b| nos[b].andar == 0);
        let minimo = x + if dupla { NULO } else { 0.0 };
        let rx = match alvo {
            Some(b) => {
                let chega = postos[b].xv + if dupla { 8.0 } else { 12.0 };
                (chega + PONTEIRO / 2.0 - total).max(minimo)
            }
            None => minimo,
        };
        // sem próximo, o nó novo do fim fica logo depois do anterior dele
        let antes = p
            .setas
            .iter()
            .find(|s| s.anterior && s.de == i0)
            .and_then(|s| s.para)
            .filter(|&b| alvo.is_none() && nos[b].andar == 0);
        let rx = antes.map_or(rx, |b| postos[b].xv + postos[b].w - 8.0 - PONTEIRO / 2.0);
        let nulos = proxima(fim).is_some_and(|s| s.para.is_none());
        // vários nós ainda soltos vão lado a lado, e não um por linha
        let depois = linhas.last().and_then(|l| {
            let ate = l.iter().map(|(_, q)| *q).fold(0.0, f64::max);
            (p.lado_a_lado && alvo.is_none() && antes.is_none() && ate + total < LADO_A_LADO)
                .then_some(ate + recuo(i0) + 12.0)
        });
        let rx = depois.unwrap_or(rx);
        let espaco = (
            rx - recuo(i0) - 12.0,
            rx + total + if nulos { NULO } else { 0.0 } + 12.0,
        );
        let cabe = |l: &Vec<(f64, f64)>| l.iter().all(|(p, q)| *q <= espaco.0 || *p >= espaco.1);
        let k = linhas.iter().position(cabe).unwrap_or(linhas.len());
        if k == linhas.len() {
            linhas.push(Vec::new());
        }
        linhas[k].push(espaco);
        linha_do[a] = k;
        let mut cx = rx;
        for i in v {
            postos[i] = por(i, cx, 0.0);
            cx = postos[i].x1 + vao(i);
        }
    }
    let mut ty = fundo + 44.0;
    for k in 0..linhas.len() {
        let daqui: Vec<usize> = (0..nos.len())
            .filter(|&i| nos[i].andar > 0 && linha_do[nos[i].andar] == k)
            .collect();
        for &i in &daqui {
            postos[i].topo = ty;
        }
        let quem: Vec<Nomeado<'_>> = daqui
            .iter()
            .filter(|&&i| !nos[i].el.nomes.is_empty())
            .map(|&i| {
                let c = postos[i].xv + postos[i].w / 2.0;
                (c, &nos[i].el.nomes[..], chaves[i].as_str())
            })
            .collect();
        let (_, andares) = andares_dos_nomes(&quem);
        nomes_na_fila(m, &quem, ty + ALTURA, false, "nome");
        ty += ALTURA + 18.0 + ALTURA_NOME * andares.max(1) as f64 + 30.0;
    }

    // as peças
    nomes_na_fila(m, &em_cima, topo, true, "nome");
    for (i, n) in nos.iter().enumerate() {
        let (q, c) = (postos[i], &chaves[i]);
        if n.el.celulas.is_empty() {
            m.k(c.clone());
            casa(m, q.xv, q.topo, q.w, &n.el);
        } else {
            paginas(m, q.xv, q.topo, &n.el, c);
        }
        if n.el.resto {
            continue;
        }
        m.k(format!("{c}.p"))
            .ponteiro(q.prox - PONTEIRO / 2.0, q.topo, PONTEIRO, ALTURA);
        if dupla {
            m.k(format!("{c}.a"))
                .ponteiro(q.ant - PONTEIRO / 2.0, q.topo, PONTEIRO, ALTURA);
        }
        if !n.fora {
            m.ordem.push(c.clone());
        }
    }
    let desvio = if dupla { 6.0 } else { 0.0 };
    for (k, s) in p.setas.iter().enumerate() {
        let (a, c) = (postos[s.de], &chaves[s.de]);
        let virado = nos[s.de].virado;
        m.u(s.uso);
        let Some(para) = s.para else {
            if s.anterior && !primeiro(s.de) {
                // no meio da fila não há espaço ao lado: o nulo vai embaixo
                m.k(format!("{c}.antes.l")).linha(
                    vec![(a.ant, a.base()), (a.ant, a.base() + 12.0)],
                    true,
                    false,
                    Vec::new(),
                );
                m.k(format!("{c}.antes"))
                    .texto(a.ant, a.base() + 24.0, "nulo", "middle", true);
                continue;
            }
            let para_esquerda = s.anterior || virado;
            let h = a.meio() + if s.anterior { desvio } else { -desvio };
            let (de, ate) = match (para_esquerda, dupla) {
                (true, true) => (a.x0, a.x0 - 26.0),
                (true, false) => (a.prox, a.x0 - 21.0),
                (false, true) => (a.x1, a.x1 + 26.0),
                (false, false) => (a.prox, a.x1 + 21.0),
            };
            let nome = match (nos[s.de].andar, s.anterior) {
                (0, false) => "nulo-depois".to_string(),
                (0, true) => "nulo-antes".to_string(),
                (_, false) => format!("{c}.nulo"),
                (_, true) => format!("{c}.antes"),
            };
            m.k(format!("{nome}.l"))
                .linha(vec![(de, h), (ate, h)], true, false, Vec::new());
            let (tx, ancora) = if para_esquerda {
                (ate - 4.0, "end")
            } else {
                (ate + 4.0, "start")
            };
            m.k(nome).texto(tx, h + 4.0, "nulo", ancora, true);
            continue;
        };
        let b = postos[para];
        let chave = if s.anterior {
            format!("{}<{c}", chaves[para])
        } else {
            format!("{c}>{}", chaves[para])
        };
        // sempre quatro pontos: a mesma seta muda de caminho sem dar salto
        let reta = |p: (f64, f64), q: (f64, f64)| vec![p, p, q, q];
        let quebrada = |de: (f64, f64), altura: f64, ate: (f64, f64)| {
            vec![de, (de.0, altura), (ate.0, altura), ate]
        };
        let pontos = if vizinhos(s, para) {
            if s.anterior {
                reta((a.x0, a.meio() + desvio), (b.x1, a.meio() + desvio))
            } else if virado {
                reta((a.prox, a.meio()), (b.x1, a.meio()))
            } else {
                let de = if dupla { a.x1 } else { a.prox };
                reta((de, a.meio() - desvio), (b.x0, a.meio() - desvio))
            }
        } else if a.topo == b.topo {
            let ordem = arcos.iter().position(|x| *x == k).unwrap_or(0);
            let baixo = a.base() + 14.0 + 10.0 * ordem as f64;
            let sai = if s.anterior { a.ant } else { a.prox };
            let de = if dupla { a.base() } else { a.meio() };
            let chega =
                b.xv + b.w / 2.0 + if s.anterior { 5.0 } else { -5.0 } * f64::from(u8::from(dupla));
            quebrada((sai, de), baixo, (chega, b.base()))
        } else if a.topo > b.topo {
            // de baixo para a fila de cima
            let sai = if s.anterior { a.ant } else { a.prox };
            let de = if dupla { a.topo } else { a.meio() };
            let chega = b.chegada(sai, dupla);
            quebrada((sai, de), (a.topo + b.base()) / 2.0, (chega, b.base()))
        } else {
            let sai = if s.anterior { a.ant } else { a.prox } - 8.0;
            let chega = b.chegada(sai, dupla);
            quebrada(
                (sai, a.base()),
                (a.base() + b.topo) / 2.0 - 8.0,
                (chega, b.topo),
            )
        };
        m.k(chave).linha(pontos, true, false, Vec::new());
    }
}

/// Altura de cada andar de um nó da lista de saltos.
const ANDAR: f64 = 20.0;

/// Lista de saltos: os nós numa linha, com uma casa de ligação por andar em
/// cima do valor. A seta de cada andar corre na altura dele, por cima dos nós
/// que ela pula. Os nomes ficam embaixo, onde nenhuma seta passa.
pub(super) fn lista_de_saltos(m: &mut Montagem, x: f64, y: f64, p: &Passeio) {
    let elementos: Vec<Elemento> = p.nos.iter().map(|n| n.el.clone()).collect();
    let chaves = chaves_do_passo("l", &elementos);
    let altos = p.torres.iter().map(|t| t.len()).max().unwrap_or(0) as f64;
    let textos: Vec<&str> = elementos.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos).max(34.0);
    let x = x + 18.0;
    let topo = y + 6.0 + ANDAR * altos;
    let abaixo = topo + ALTURA + 42.0 + ANDAR * altos;
    let mut cx = [x, x];
    let postos: Vec<(f64, f64)> = p
        .nos
        .iter()
        .map(|n| {
            let a = n.andar.min(1);
            let aqui = (cx[a], [topo, abaixo][a]);
            cx[a] += w + VAO_NO + 6.0;
            aqui
        })
        .collect();
    let altura = |topo: f64, k: usize| topo - ANDAR * (k as f64 + 0.5);
    for k in 0..altos as usize {
        // o número da casa, que é o do andar
        m.k(format!("andar{k}"))
            .texto(x - 8.0, altura(topo, k) + 4.0, &k.to_string(), "end", true);
    }
    for (torre, chave) in p.torres.iter().zip(&chaves) {
        for (k, s) in torre.iter().enumerate() {
            let (bx, by) = postos[s.de];
            m.k(format!("{chave}.p{k}"))
                .ponteiro(bx, by - ANDAR * (k as f64 + 1.0), w, ANDAR);
            let Some(para) = s.para else { continue };
            let (tx, ty) = postos[para];
            let cabe = p.torres[para].len().max(1) - 1;
            let de = (bx + w / 2.0, altura(by, k));
            let ate = (tx, altura(ty, k.min(cabe)));
            m.u(s.uso);
            // um nó que ainda não está neste andar fica no meio do caminho: a
            // seta passa por cima dele
            let no_meio = (s.de + 1..para).map(|i| p.torres[i].len());
            let teto = no_meio.filter(|alto| *alto > k).max();
            let pontos = match teto.filter(|_| by == ty) {
                Some(alto) => {
                    let por_cima = by - ANDAR * alto as f64 - 5.0;
                    let (sobe, desce) = (bx + w + 7.0, tx - 11.0);
                    vec![
                        de,
                        (sobe, de.1),
                        (sobe, por_cima),
                        (desce, por_cima),
                        (desce, ate.1),
                        ate,
                    ]
                }
                None => vec![de, ate],
            };
            m.k(format!("{chave}>{}.{k}", chaves[para]))
                .linha(pontos, true, false, Vec::new());
        }
    }
    for ((n, chave), (bx, by)) in p.nos.iter().zip(&chaves).zip(&postos) {
        m.k(chave.clone());
        casa(m, *bx, *by, w, &n.el);
        if !n.fora {
            m.ordem.push(chave.clone());
        }
    }
    for a in [0, 1] {
        let quem: Vec<Nomeado<'_>> = (0..p.nos.len())
            .filter(|&i| p.nos[i].andar.min(1) == a && !p.nos[i].el.nomes.is_empty())
            .map(|i| {
                let nomes = &p.nos[i].el.nomes[..];
                (postos[i].0 + w / 2.0, nomes, chaves[i].as_str())
            })
            .collect();
        nomes_na_fila(m, &quem, [topo, abaixo][a] + ALTURA, false, "nome");
    }
}

/// Correntes de nós que uma segunda ligação une: cada corrente numa fileira, e
/// quem desce de uma para a outra na mesma coluna. Os nomes ficam em cima na
/// primeira fileira e embaixo nas outras.
pub(super) fn correntes(m: &mut Montagem, x: f64, y: f64, p: &Passeio) {
    let elementos: Vec<Elemento> = p.nos.iter().map(|n| n.el.clone()).collect();
    let chaves = chaves_do_passo("l", &elementos);
    let textos: Vec<&str> = elementos.iter().map(|e| e.texto.as_str()).collect();
    let w = largura_celula(&textos).max(34.0);
    let x = x + recuo_dos_nomes(elementos.iter(), w);
    let desce = |i: usize| p.setas.iter().any(|s| s.anterior && s.de == i);
    let nomes = |i: usize| p.nos[i].el.nomes.len();
    let mais = |em_cima: bool| {
        let daqui = (0..p.nos.len()).filter(|&i| (p.nos[i].andar == 0) == em_cima);
        daqui.map(nomes).max().unwrap_or(0)
    };
    let topo = y + 22.0 + ALTURA_NOME * mais(true).max(2) as f64;
    let entre = ALTURA + 40.0 + ALTURA_NOME * mais(false).max(1) as f64;
    let postos: Vec<(f64, f64)> = p
        .nos
        .iter()
        .zip(&p.colunas)
        .map(|(n, c)| {
            let passo = w + VAO_NO + 6.0;
            (x + *c as f64 * passo, topo + n.andar as f64 * entre)
        })
        .collect();
    for s in &p.setas {
        let Some(para) = s.para else { continue };
        let ((ax, ay), (bx, by)) = (postos[s.de], postos[para]);
        let pontos = if s.anterior {
            vec![(ax + w / 2.0, ay + ALTURA), (bx + w / 2.0, by)]
        } else {
            vec![(ax + w, ay + ALTURA / 2.0), (bx, by + ALTURA / 2.0)]
        };
        m.u(s.uso);
        m.k(format!("{}>{}", chaves[s.de], chaves[para]))
            .linha(pontos, true, false, Vec::new());
    }
    for ((n, chave), (bx, by)) in p.nos.iter().zip(&chaves).zip(&postos) {
        m.k(chave.clone());
        casa(m, *bx, *by, w, &n.el);
        if !n.fora {
            m.ordem.push(chave.clone());
        }
    }
    let ultimo = p.nos.iter().map(|n| n.andar).max().unwrap_or(0);
    for a in 0..=ultimo {
        let quem: Vec<Nomeado<'_>> = (0..p.nos.len())
            .filter(|&i| p.nos[i].andar == a && nomes(i) > 0)
            .map(|i| {
                // a ligação que desce já ocupa o meio
                let largo = p.nos[i].el.nomes.iter().map(|n| largura_nome(n));
                let lado = if a > 0 && desce(i) {
                    largo.fold(0.0, f64::max) / 2.0 + 8.0
                } else {
                    0.0
                };
                let c = postos[i].0 + w / 2.0 + lado;
                (c, &p.nos[i].el.nomes[..], chaves[i].as_str())
            })
            .collect();
        let borda = topo + a as f64 * entre + if a == 0 { 0.0 } else { ALTURA };
        nomes_na_fila(m, &quem, borda, a == 0, "nome");
    }
}

/// As variáveis e os campos que apontam para um cartão, em cima dele:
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
