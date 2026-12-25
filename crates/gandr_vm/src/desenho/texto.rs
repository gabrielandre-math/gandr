//! O desenho em texto Unicode para o terminal: caixas, setas e ramos.

use super::disposicao::{dispor_arvore, extensao, grade};
use super::{marca, Arvore, Corpo, Desenho, Elemento};

/// Largura em colunas que o desenho tenta não passar.
const LARGURA: usize = 78;

/// Uma tela de caracteres que cresce conforme se escreve.
#[derive(Default)]
pub(crate) struct Tela {
    linhas: Vec<Vec<char>>,
}

impl Tela {
    fn por(&mut self, x: usize, y: usize, c: char) {
        while self.linhas.len() <= y {
            self.linhas.push(Vec::new());
        }
        let l = &mut self.linhas[y];
        while l.len() <= x {
            l.push(' ');
        }
        l[x] = c;
    }

    fn escrever(&mut self, x: usize, y: usize, s: &str) {
        for (i, c) in s.chars().enumerate() {
            self.por(x + i, y, c);
        }
    }

    fn texto(&self) -> String {
        let mut s = String::new();
        for l in &self.linhas {
            let linha: String = l.iter().collect();
            s.push_str(linha.trim_end());
            s.push('\n');
        }
        while s.ends_with("\n\n") {
            s.pop();
        }
        s
    }
}

fn largura(s: &str) -> usize {
    s.chars().count()
}

fn centralizar(s: &str, w: usize) -> String {
    let l = largura(s);
    if l >= w {
        return s.to_string();
    }
    let esq = (w - l) / 2;
    format!("{}{}{}", " ".repeat(esq), s, " ".repeat(w - l - esq))
}

/// O desenho inteiro em texto, terminado em quebra de linha.
pub fn desenhar(d: &Desenho) -> String {
    let mut s = match &d.corpo {
        Corpo::Vetor { itens, indices } => vetor(itens, *indices, "vazio"),
        Corpo::Cartoes(c) => c.em_texto(),
        Corpo::Pilha(itens) => match itens.split_first() {
            // o lugar embaixo da primeira casa, onde o topo em -1 aponta
            Some((e, casas)) if e.livre && !e.resto && e.indice.is_none() => pilha(casas),
            _ => pilha(itens),
        },
        Corpo::Fila { itens, deque } => fila(itens, *deque),
        Corpo::Lugares { itens, .. } => vetor(itens, true, "vazio"),
        Corpo::FilaCircular {
            itens,
            inicio,
            quantidade,
        } => fila_circular(itens, *inicio, *quantidade),
        Corpo::Lista {
            nos,
            dupla,
            volta,
            inicio,
            fim,
            ..
        } => lista(nos, *dupla, *volta, inicio, fim.as_ref()),
        Corpo::Arvore(a) => arvore(a, "(árvore vazia)"),
        Corpo::Heap(itens) => {
            if itens.is_empty() {
                "(heap vazio)\n".to_string()
            } else {
                let mut s = arvore(&Arvore::de_heap(itens), "");
                s.push('\n');
                s.push_str(&vetor(itens, true, "vazio"));
                s
            }
        }
        Corpo::Hash(baldes) => hash(baldes),
        Corpo::Baldes { baldes, .. } => {
            let pares: Vec<_> = baldes
                .iter()
                .map(|b| (b.indice.clone(), b.entradas.clone()))
                .collect();
            hash(&pares)
        }
        Corpo::Grafo {
            vertices,
            arestas,
            dirigido,
        } => grafo(vertices, arestas, *dirigido),
        Corpo::UniaoBusca { pai, itens, .. } => {
            if pai.is_empty() {
                "(vazio)\n".to_string()
            } else {
                let mut s = arvore(&Arvore::de_pais(pai, itens), "");
                s.push('\n');
                let valores: Vec<Elemento> = pai
                    .iter()
                    .zip(itens)
                    .map(|(p, e)| Elemento {
                        texto: p.to_string(),
                        marcas: e.marcas.clone(),
                        ..Default::default()
                    })
                    .collect();
                s.push_str("pai\n");
                s.push_str(&vetor(&valores, true, "vazio"));
                s
            }
        }
        Corpo::Matriz(linhas) => matriz(linhas),
        Corpo::Tabela(pares) => tabela(pares),
    };
    if !d.legenda.is_empty() {
        let partes: Vec<String> = d
            .legenda
            .iter()
            .enumerate()
            .map(|(i, r)| format!("{} {r}", marca(i)))
            .collect();
        s.push_str(&partes.join("   "));
        s.push('\n');
    }
    s
}

// ----- vetores ------------------------------------------------------------------------

/// Uma fila de caixas com os textos, a partir de `(x, y)`. Devolve a coluna
/// do centro de cada caixa. Todas as caixas têm a largura `w` (por dentro).
fn fila_de_caixas(t: &mut Tela, x: usize, y: usize, textos: &[String], w: usize) -> Vec<usize> {
    let mut centros = Vec::new();
    let mut cx = x;
    for (i, s) in textos.iter().enumerate() {
        let primeira = i == 0;
        t.por(cx, y, if primeira { '┌' } else { '┬' });
        t.por(cx, y + 1, '│');
        t.por(cx, y + 2, if primeira { '└' } else { '┴' });
        for k in 0..w {
            t.por(cx + 1 + k, y, '─');
            t.por(cx + 1 + k, y + 2, '─');
        }
        t.escrever(cx + 1, y + 1, &centralizar(s, w));
        centros.push(cx + 1 + w / 2);
        cx += w + 1;
    }
    t.por(cx, y, '┐');
    t.por(cx, y + 1, '│');
    t.por(cx, y + 2, '┘');
    centros
}

fn vetor(itens: &[Elemento], indices: bool, vazio: &str) -> String {
    if itens.is_empty() {
        return format!("[ ] ({vazio})\n");
    }
    let textos: Vec<String> = itens.iter().map(Elemento::texto_marcado).collect();
    let mut w = textos.iter().map(|s| largura(s)).max().unwrap_or(1) + 2;
    if indices {
        w = w.max(largura(&(itens.len() - 1).to_string()) + 2);
    }
    let por_linha = ((LARGURA - 1) / (w + 1)).max(1);
    let mut t = Tela::default();
    let mut y = 0;
    for (bloco, parte) in textos.chunks(por_linha).enumerate() {
        let centros = fila_de_caixas(&mut t, 0, y, parte, w);
        if indices {
            for (k, c) in centros.iter().enumerate() {
                let e = &itens[bloco * por_linha + k];
                let i = e.indice.unwrap_or(bloco * por_linha + k).to_string();
                let x = c.saturating_sub(largura(&i).saturating_sub(1) / 2);
                if !e.resto {
                    t.escrever(x, y + 3, &i);
                }
            }
            y += 5;
        } else {
            y += 4;
        }
    }
    t.texto()
}

fn pilha(itens: &[Elemento]) -> String {
    if itens.is_empty() {
        return "(pilha vazia)\n".to_string();
    }
    let textos: Vec<String> = itens.iter().rev().map(Elemento::texto_marcado).collect();
    let w = textos.iter().map(|s| largura(s)).max().unwrap_or(1) + 2;
    let mut t = Tela::default();
    let linha = |esq: char, dir: char| format!("{esq}{}{dir}", "─".repeat(w));
    t.escrever(0, 0, &linha('┌', '┐'));
    for (i, s) in textos.iter().enumerate() {
        let y = 1 + 2 * i;
        t.escrever(0, y, &format!("│{}│", centralizar(s, w)));
        if i == 0 {
            t.escrever(w + 3, y, "← topo");
        }
        let fim = i + 1 == textos.len();
        t.escrever(
            0,
            y + 1,
            &if fim {
                linha('└', '┘')
            } else {
                linha('├', '┤')
            },
        );
    }
    t.texto()
}

fn fila(itens: &[Elemento], deque: bool) -> String {
    let (frente, fim) = if deque {
        ("inicio", "fim")
    } else {
        ("frente", "fim")
    };
    if itens.is_empty() {
        return format!("({} vazia)\n", if deque { "deque" } else { "fila" });
    }
    let textos: Vec<String> = itens.iter().map(Elemento::texto_marcado).collect();
    let w = textos.iter().map(|s| largura(s)).max().unwrap_or(1) + 2;
    let mut t = Tela::default();
    let rotulo = format!("{frente} → ");
    let x = largura(&rotulo);
    t.escrever(0, 1, &rotulo);
    fila_de_caixas(&mut t, x, 0, &textos, w);
    let depois = x + textos.len() * (w + 1) + 1;
    t.escrever(depois, 1, &format!(" ← {fim}"));
    t.texto()
}

/// A fila circular: os lugares do vetor com os índices, os livres em branco,
/// e embaixo onde estão a frente e o fim.
fn fila_circular(itens: &[Elemento], inicio: usize, quantidade: usize) -> String {
    if itens.is_empty() {
        return "(fila circular sem lugares)\n".to_string();
    }
    let cap = itens.len();
    let ocupado = super::ocupados(cap, inicio, quantidade);
    let textos: Vec<String> = itens
        .iter()
        .zip(&ocupado)
        .map(|(e, &o)| if o { e.texto_marcado() } else { String::new() })
        .collect();
    let w = textos
        .iter()
        .map(|s| largura(s))
        .max()
        .unwrap_or(1)
        .max(largura(&(cap - 1).to_string()))
        + 2;
    let mut t = Tela::default();
    let centros = fila_de_caixas(&mut t, 0, 0, &textos, w);
    for (i, c) in centros.iter().enumerate() {
        let n = i.to_string();
        t.escrever(c.saturating_sub(largura(&n).saturating_sub(1) / 2), 3, &n);
    }
    let frente = inicio % cap;
    let mut marcas: Vec<(usize, String)> = vec![(frente, "frente".to_string())];
    if quantidade > 0 {
        let fim = (inicio + quantidade.min(cap) - 1) % cap;
        if fim == frente {
            marcas[0].1 = "frente, fim".to_string();
        } else {
            marcas.push((fim, "fim".to_string()));
        }
    }
    marcas.sort();
    let mut livre = 0;
    for (i, rotulo) in &marcas {
        let c = centros[*i];
        t.por(c, 4, '↑');
        let x = c.saturating_sub(largura(rotulo) / 2).max(livre);
        t.escrever(x, 5, rotulo);
        livre = x + largura(rotulo) + 1;
    }
    let mut s = t.texto();
    s.push_str(&format!(
        "{quantidade} de {cap} lugares ocupados; depois do lugar {} vem o 0\n",
        cap - 1
    ));
    s
}

// ----- lista ligada -------------------------------------------------------------------

fn lista(
    nos: &[Elemento],
    dupla: bool,
    volta: Option<usize>,
    inicio: &str,
    fim: Option<&(String, Option<usize>)>,
) -> String {
    let mut t = Tela::default();
    if nos.is_empty() {
        let mut s = format!("{inicio} → nulo\n");
        if let Some((nome, _)) = fim {
            s.push_str(&format!("{nome} → nulo\n"));
        }
        return s;
    }
    let textos: Vec<String> = nos.iter().map(Elemento::texto_marcado).collect();
    let seta = if dupla { "◀─▶" } else { "──▶" };
    let margem = if dupla { largura("nulo ◀─") } else { 0 };
    // Quebra em linhas que caibam na largura.
    let mut linhas: Vec<Vec<usize>> = vec![Vec::new()];
    let mut x = margem;
    for (i, s) in textos.iter().enumerate() {
        let w = largura(s) + 4 + 3;
        if x + w > LARGURA && !linhas.last().is_some_and(|l| l.is_empty()) {
            linhas.push(Vec::new());
            x = 3;
        }
        linhas.last_mut().unwrap_or(&mut Vec::new()).push(i);
        x += w;
    }
    let mut y = 0;
    let mut centro = vec![0usize; nos.len()];
    let mut linha_de = vec![0usize; nos.len()];
    let mut col_volta = 0usize;
    for (k, linha) in linhas.iter().enumerate() {
        let mut rotulos: Vec<(usize, String)> = Vec::new();
        let mut cx = if k == 0 { margem } else { 3 };
        if k == 0 && dupla {
            t.escrever(0, y + 3, "nulo ◀─");
        }
        if k > 0 {
            t.escrever(0, y + 3, seta);
        }
        for &i in linha {
            let s = &textos[i];
            let w = largura(s) + 2;
            t.escrever(cx, y + 2, &format!("┌{}┐", "─".repeat(w)));
            t.escrever(cx, y + 3, &format!("│{}│", centralizar(s, w)));
            t.escrever(cx, y + 4, &format!("└{}┘", "─".repeat(w)));
            centro[i] = cx + 1 + w / 2;
            linha_de[i] = k;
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
                rotulos.push((i, nomes.join(", ")));
            }
            cx += w + 2;
            let ultimo = i + 1 == nos.len();
            if !ultimo {
                t.escrever(cx, y + 3, seta);
                cx += 3;
            } else if volta.is_some() {
                t.escrever(cx, y + 3, "──┐");
                col_volta = cx + 2;
            } else if dupla {
                t.escrever(cx, y + 3, "─▶ nulo");
            } else {
                t.escrever(cx, y + 3, "──▶ nulo");
            }
        }
        for (i, nome) in rotulos {
            let c = centro[i];
            let x = c.saturating_sub(largura(&nome) / 2);
            t.escrever(x, y, &nome);
            t.por(c, y + 1, '↓');
        }
        y += 5;
    }
    if let Some(alvo) = volta {
        let ultimo = nos.len() - 1;
        let base = 5 * linha_de[ultimo];
        let xr = col_volta;
        if linha_de[alvo] == linha_de[ultimo] {
            t.por(xr, base + 4, '│');
            t.por(xr, base + 5, '│');
            t.por(centro[alvo], base + 5, '▲');
            t.por(xr, base + 6, '┘');
            t.por(centro[alvo], base + 6, '└');
            for x in centro[alvo] + 1..xr {
                t.por(x, base + 6, '─');
            }
        } else {
            t.por(xr, base + 4, '│');
            t.escrever(xr, base + 5, &format!("└─▶ volta ao nó {}", alvo + 1));
        }
    }
    t.texto()
}

// ----- árvore -------------------------------------------------------------------------

/// O caractere de junção com linhas para cima, baixo, esquerda e direita.
fn juncao(cima: bool, baixo: bool, esq: bool, dir: bool) -> char {
    match (cima, baixo, esq, dir) {
        (false, true, false, true) => '┌',
        (false, true, true, false) => '┐',
        (false, true, true, true) => '┬',
        (true, false, true, true) => '┴',
        (true, false, false, true) => '└',
        (true, false, true, false) => '┘',
        (true, true, true, true) => '┼',
        (true, true, false, true) => '├',
        (true, true, true, false) => '┤',
        (true, true, false, false) | (true, false, false, false) | (false, true, false, false) => {
            '│'
        }
        _ => '─',
    }
}

/// A árvore (ou floresta) de cima para baixo, com ramos.
pub(crate) fn arvore(a: &Arvore, vazia: &str) -> String {
    if a.raizes.is_empty() {
        return format!("{vazia}\n");
    }
    let textos: Vec<String> = a.nos.iter().map(|n| n.el.texto_marcado()).collect();
    let w = |i: usize| largura(&textos[i]) as i64;
    let p = dispor_arvore(a, &w, 3, 1);
    let mut t = Tela::default();
    let mut alcancado = vec![false; a.nos.len()];
    let mut pilha = a.raizes.clone();
    while let Some(i) = pilha.pop() {
        if std::mem::replace(&mut alcancado[i], true) {
            continue;
        }
        let y = 2 * p.nivel[i];
        let (esq, _) = extensao(w(i));
        t.escrever((p.x[i] + esq) as usize, y, &textos[i]);
        let filhos: Vec<usize> = a.nos[i].filhos.iter().flatten().copied().collect();
        if filhos.is_empty() {
            continue;
        }
        let px = p.x[i] as usize;
        let cols: Vec<usize> = filhos.iter().map(|&f| p.x[f] as usize).collect();
        let lo = cols.iter().copied().chain([px]).min().unwrap_or(px);
        let hi = cols.iter().copied().chain([px]).max().unwrap_or(px);
        for x in lo..=hi {
            let cima = x == px;
            let baixo = cols.contains(&x);
            t.por(x, y + 1, juncao(cima, baixo, x > lo, x < hi));
        }
        pilha.extend(filhos);
    }
    t.texto()
}

// ----- tabela hash --------------------------------------------------------------------

fn hash(baldes: &[(Elemento, Vec<Elemento>)]) -> String {
    if baldes.is_empty() {
        return "(sem baldes)\n".to_string();
    }
    let indices: Vec<String> = baldes.iter().map(|(i, _)| i.texto_marcado()).collect();
    let w = indices.iter().map(|s| largura(s)).max().unwrap_or(1) + 2;
    let mut s = format!("┌{}┐\n", "─".repeat(w));
    for (k, ((_, entradas), i)) in baldes.iter().zip(&indices).enumerate() {
        let conteudo = if entradas.is_empty() {
            " ∅".to_string()
        } else {
            entradas
                .iter()
                .map(|e| format!("──▶ {}", e.texto_marcado()))
                .collect::<Vec<_>>()
                .join(" ")
        };
        s.push_str(&format!("│{}│{}\n", centralizar(i, w), conteudo));
        if k + 1 < baldes.len() {
            s.push_str(&format!("├{}┤\n", "─".repeat(w)));
        }
    }
    s.push_str(&format!("└{}┘\n", "─".repeat(w)));
    s
}

// ----- grafo --------------------------------------------------------------------------

fn grafo(vertices: &[Elemento], arestas: &[super::Aresta], dirigido: bool) -> String {
    if vertices.is_empty() {
        return "(grafo vazio)\n".to_string();
    }
    let textos: Vec<String> = vertices.iter().map(Elemento::texto_marcado).collect();
    let w = textos.iter().map(|s| largura(s)).max().unwrap_or(1);
    let seta = if dirigido { "──▶" } else { "───" };
    let mut s = String::new();
    for (i, v) in textos.iter().enumerate() {
        let mut vizinhos = Vec::new();
        for a in arestas {
            let outro = if a.de == i {
                Some(a.para)
            } else if !dirigido && a.para == i {
                Some(a.de)
            } else {
                None
            };
            if let Some(o) = outro {
                let marcas: String = a.marcas.iter().map(|&m| marca(m)).collect();
                let peso = a
                    .peso
                    .as_ref()
                    .map(|p| format!(" ({p})"))
                    .unwrap_or_default();
                vizinhos.push(format!("{marcas}{}{peso}", textos[o]));
            }
        }
        let lista = if vizinhos.is_empty() {
            "(sem vizinhos)".to_string()
        } else {
            vizinhos.join(", ")
        };
        s.push_str(&format!(
            "{v}{} {seta} {lista}\n",
            " ".repeat(w - largura(v))
        ));
    }
    if let Some(g) = grafo_em_grade(&textos, arestas, dirigido) {
        s.push('\n');
        s.push_str(&g);
    }
    s
}

/// O grafo desenhado numa grade, quando toda aresta liga células vizinhas.
fn grafo_em_grade(textos: &[String], arestas: &[super::Aresta], dirigido: bool) -> Option<String> {
    let ligacoes: Vec<(usize, usize)> = arestas.iter().map(|a| (a.de, a.para)).collect();
    if ligacoes.is_empty() {
        return None;
    }
    let pos = grade(textos.len(), &ligacoes)?;
    let cel = textos.iter().map(|s| largura(s)).max().unwrap_or(1) + 2;
    let pesos = arestas
        .iter()
        .filter_map(|a| a.peso.as_ref())
        .map(|p| largura(p))
        .max()
        .unwrap_or(0);
    let vao = (pesos + 4).max(5);
    let passo_x = cel + vao;
    let passo_y = 3;
    let colunas = pos.iter().map(|p| p.0).max()? as usize + 1;
    if colunas * passo_x > LARGURA + vao {
        return None;
    }
    // Cada vértice ocupa só a largura do seu nome, no meio da sua célula.
    let inicio = |i: usize| pos[i].0 as usize * passo_x + (cel - largura(&textos[i]) - 2) / 2;
    let fim = |i: usize| inicio(i) + largura(&textos[i]) + 2;
    let mut t = Tela::default();
    for (i, s) in textos.iter().enumerate() {
        t.escrever(inicio(i), pos[i].1 as usize * passo_y, &format!("({s})"));
    }
    for a in arestas {
        let (pa, pb) = (pos[a.de], pos[a.para]);
        let ida = dirigido;
        let volta = dirigido && arestas.iter().any(|b| b.de == a.para && b.para == a.de);
        if pa.1 == pb.1 {
            let (esq, dir, para_dir) = if pa.0 < pb.0 {
                (a.de, a.para, true)
            } else {
                (a.para, a.de, false)
            };
            let x0 = fim(esq);
            let x1 = inicio(dir);
            let y = pos[esq].1 as usize * passo_y;
            for x in x0..x1 {
                t.por(x, y, '─');
            }
            if ida {
                if para_dir || volta {
                    t.por(x1 - 1, y, '▶');
                }
                if !para_dir || volta {
                    t.por(x0, y, '◀');
                }
            }
            if let Some(p) = &a.peso {
                let meio = (x0 + x1) / 2 - largura(p) / 2;
                t.escrever(meio, y, p);
            }
        } else {
            let (cima, baixo, para_baixo) = if pa.1 < pb.1 {
                (pa, pb, true)
            } else {
                (pb, pa, false)
            };
            let x = cima.0 as usize * passo_x + cel / 2;
            let y0 = cima.1 as usize * passo_y + 1;
            let y1 = baixo.1 as usize * passo_y;
            for y in y0..y1 {
                t.por(x, y, '│');
            }
            if ida {
                if para_baixo || volta {
                    t.por(x, y1 - 1, '▼');
                }
                if !para_baixo || volta {
                    t.por(x, y0, '▲');
                }
            }
            if let Some(p) = &a.peso {
                t.escrever(x + 2, y0, p);
            }
        }
    }
    Some(t.texto())
}

// ----- matriz e dicionário ------------------------------------------------------------

fn matriz(linhas: &[Vec<Elemento>]) -> String {
    if linhas.is_empty() {
        return "(matriz vazia)\n".to_string();
    }
    let colunas = linhas.iter().map(|l| l.len()).max().unwrap_or(0);
    let textos: Vec<Vec<String>> = linhas
        .iter()
        .map(|l| l.iter().map(Elemento::texto_marcado).collect())
        .collect();
    let w = textos
        .iter()
        .flatten()
        .map(|s| largura(s))
        .chain([largura(&colunas.saturating_sub(1).to_string())])
        .max()
        .unwrap_or(1)
        + 2;
    let ri = largura(&(linhas.len() - 1).to_string());
    let mut s = String::new();
    let margem = " ".repeat(ri + 1);
    let mut cab = margem.clone();
    for j in 0..colunas {
        cab.push(' ');
        cab.push_str(&centralizar(&j.to_string(), w));
    }
    s.push_str(cab.trim_end());
    s.push('\n');
    let borda = |esq: char, meio: char, dir: char| {
        let mut b = format!("{margem}{esq}");
        for j in 0..colunas.max(1) {
            if j > 0 {
                b.push(meio);
            }
            b.push_str(&"─".repeat(w));
        }
        b.push(dir);
        b.push('\n');
        b
    };
    s.push_str(&borda('┌', '┬', '┐'));
    for (i, l) in textos.iter().enumerate() {
        let mut linha = format!("{:>ri$} │", i);
        for j in 0..colunas.max(1) {
            let c = l.get(j).map(String::as_str).unwrap_or("");
            linha.push_str(&centralizar(c, w));
            linha.push('│');
        }
        s.push_str(&linha);
        s.push('\n');
        if i + 1 < textos.len() {
            s.push_str(&borda('├', '┼', '┤'));
        }
    }
    s.push_str(&borda('└', '┴', '┘'));
    s
}

fn tabela(pares: &[(Elemento, Elemento)]) -> String {
    if pares.is_empty() {
        return "{ } (dicionário vazio)\n".to_string();
    }
    let ks: Vec<String> = pares.iter().map(|(k, _)| k.texto_marcado()).collect();
    let vs: Vec<String> = pares.iter().map(|(_, v)| v.texto.clone()).collect();
    let wk = ks.iter().map(|s| largura(s)).max().unwrap_or(1) + 2;
    let wv = vs.iter().map(|s| largura(s)).max().unwrap_or(1) + 2;
    let borda =
        |a: char, b: char, c: char| format!("{a}{}{b}{}{c}\n", "─".repeat(wk), "─".repeat(wv));
    let mut s = borda('┌', '┬', '┐');
    for (i, (k, v)) in ks.iter().zip(&vs).enumerate() {
        s.push_str(&format!(
            "│ {k}{} │ {v}{} │\n",
            " ".repeat(wk - 2 - largura(k)),
            " ".repeat(wv - 2 - largura(v))
        ));
        if i + 1 < ks.len() {
            s.push_str(&borda('├', '┼', '┤'));
        }
    }
    s.push_str(&borda('└', '┴', '┘'));
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::desenho::No;

    fn els(xs: &[&str]) -> Vec<Elemento> {
        xs.iter().map(|x| Elemento::novo(*x)).collect()
    }

    #[test]
    fn vetor_com_indices() {
        assert_eq!(
            vetor(&els(&["3", "1", "2"]), true, "vazio"),
            "┌───┬───┬───┐\n│ 3 │ 1 │ 2 │\n└───┴───┴───┘\n  0   1   2\n"
        );
    }

    #[test]
    fn pilha_com_topo_em_cima() {
        assert_eq!(
            pilha(&els(&["1", "2"])),
            "┌───┐\n│ 2 │ ← topo\n├───┤\n│ 1 │\n└───┘\n"
        );
    }

    #[test]
    fn lista_circular_volta_ao_primeiro() {
        let s = lista(&els(&["1", "2", "3"]), false, Some(0), "cabeça", None);
        assert!(s.contains("──┐"), "{s}");
        assert!(s.contains('▲'), "{s}");
        assert!(!s.contains("nulo"), "{s}");
    }

    #[test]
    fn arvore_com_ramos() {
        let a = Arvore {
            voltas: Vec::new(),
            irmao: None,
            nos: vec![
                No {
                    uso_ligacao: Default::default(),
                    el: Elemento::novo("8"),
                    filhos: vec![Some(1), Some(2)],
                },
                No {
                    uso_ligacao: Default::default(),
                    el: Elemento::novo("3"),
                    filhos: vec![None, None],
                },
                No {
                    uso_ligacao: Default::default(),
                    el: Elemento::novo("10"),
                    filhos: vec![None, None],
                },
            ],
            raizes: vec![0],
            binaria: true,
            do_passo: false,
        };
        assert_eq!(arvore(&a, ""), "  8\n┌─┴─┐\n3   10\n");
    }

    #[test]
    fn juncoes() {
        assert_eq!(juncao(true, false, true, true), '┴');
        assert_eq!(juncao(true, true, false, false), '│');
        assert_eq!(juncao(false, true, false, true), '┌');
    }
}
