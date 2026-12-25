//! Árvores e florestas: círculos ligados, de cima para baixo.

use super::*;

/// Árvore (ou floresta) com círculos; devolve a altura usada. `chaves` tem
/// uma por nó de `a.nos`.
pub(super) fn arvore(
    m: &mut Montagem,
    x: f64,
    y: f64,
    a: &Arvore,
    chaves: &[String],
    vazia: &str,
) -> f64 {
    if a.raizes.is_empty() {
        vazio(m, x, y, vazia);
        return ALTURA;
    }
    if a.do_passo {
        return arvore_do_passo(m, x, y, a, chaves);
    }
    let raio = |i: usize| -> f64 {
        (largura_valor(&a.nos[i].el.texto) / 2.0 + 9.0)
            .max(16.0)
            .round()
    };
    let larg = |i: usize| (2.0 * raio(i)) as i64;
    let p = dispor_arvore(a, &larg, 14, 32);
    // um valor comprido faz um círculo grande: os níveis se afastam para nada encostar nem sair do quadro
    let maior = (0..a.nos.len()).map(raio).fold(18.0, f64::max);
    let entre = (2.0 * maior + 24.0).max(64.0);
    let nivel_y = |n: usize| y + maior + n as f64 * entre;
    let alcancado: Vec<bool> = (0..a.nos.len())
        .map(|i| a.raizes.contains(&i) || p.pai[i].is_some())
        .collect();
    for i in (0..a.nos.len()).filter(|&i| alcancado[i]) {
        if let Some(pai) = p.pai[i] {
            let (x0, y0) = (x + p.x[pai] as f64, nivel_y(p.nivel[pai]));
            let (x1, y1) = (x + p.x[i] as f64, nivel_y(p.nivel[i]));
            let (a0, a1) = encurtar((x0, y0), (x1, y1), raio(pai), raio(i));
            m.u(a.nos[i].uso_ligacao);
            m.k(format!("{}>{}", chaves[pai], chaves[i])).linha(
                vec![a0, a1],
                false,
                false,
                Vec::new(),
            );
        }
    }
    for i in (0..a.nos.len()).filter(|&i| alcancado[i]) {
        let (cx, cy) = (x + p.x[i] as f64, nivel_y(p.nivel[i]));
        let r = raio(i);
        m.k(chaves[i].clone()).circulo(cx, cy, r, &a.nos[i].el);
        nomes_do_no(m, cx, cy + r + 13.0, &a.nos[i].el, &chaves[i]);
        if a.nos[i].el.cor.is_none() {
            if let Some(rot) = &a.nos[i].el.rotulo {
                m.k(format!("{}.r", chaves[i])).texto(
                    cx + r * 0.75,
                    cy - r * 0.75,
                    rot,
                    "start",
                    true,
                );
            }
        }
    }
    (p.niveis as f64 - 1.0) * entre + 2.0 * maior + 18.0
}

// ----- no passo a passo ---------------------------------------------------------------

/// O maior círculo de um nó; um valor que não cabe nele vai numa caixa.
const RAIO_MAIOR: f64 = 22.0;
/// Espaço entre dois vizinhos do mesmo nível.
const ENTRE_NOS: i64 = 22;
/// Altura de cada nome em cima de um nó.
const NOME: f64 = 13.0;

/// De que lado do nó os nomes ficam: do lado de fora, longe da ligação que
/// vem do pai.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lado {
    /// A raiz: em cima, no meio.
    Meio,
    Esquerda,
    Direita,
    /// Um filho do meio, com irmãos dos dois lados: em cima, e a ligação
    /// termina no nome.
    Entre,
}

/// Como um nó aparece: círculo, caixa ou uma casa por chave.
struct Forma {
    /// Metade da largura e da altura.
    meia: f64,
    alta: f64,
    redondo: bool,
}

fn forma_do_no(el: &Elemento) -> Forma {
    if !el.celulas.is_empty() {
        let n = el.celulas.len() as f64;
        return Forma {
            meia: (n * largura_da_chave(el) + (n - 1.0) * EMENDA) / 2.0,
            alta: ALTURA / 2.0,
            redondo: false,
        };
    }
    let r = (largura_valor(&el.texto) / 2.0 + 9.0).max(16.0).round();
    if r > RAIO_MAIOR || el.resto || el.livre && el.texto.is_empty() {
        return Forma {
            meia: r.max(18.0),
            alta: ALTURA / 2.0,
            redondo: false,
        };
    }
    Forma {
        meia: r,
        alta: r,
        redondo: true,
    }
}

/// Os nomes de um nó em linhas, a mais perto dele primeiro. O terceiro nome
/// divide a segunda linha com o outro: a árvore não desce por causa dele.
fn linhas_de_nomes(el: &Elemento) -> Vec<Vec<&Txt>> {
    let n = el.nomes.len();
    let mut v: Vec<Vec<&Txt>> = el.nomes.iter().rev().map(|t| vec![t]).collect();
    if n >= 3 {
        let ultima = v.pop().unwrap_or_default();
        if let Some(l) = v.last_mut() {
            l.insert(0, ultima[0]);
        }
    }
    v
}

pub(super) fn largura_da_chave(el: &Elemento) -> f64 {
    let textos: Vec<&str> = el.celulas.iter().map(|c| c.texto.as_str()).collect();
    largura_celula(&textos)
}

impl Forma {
    /// Onde a linha que sai do centro para `(dx, dy)` cruza a borda.
    fn borda(&self, (cx, cy): (f64, f64), (dx, dy): (f64, f64)) -> (f64, f64) {
        let d = (dx * dx + dy * dy).sqrt().max(0.001);
        let t = if self.redondo {
            self.meia / d
        } else {
            let tx = if dx.abs() < 0.001 {
                f64::INFINITY
            } else {
                self.meia / dx.abs()
            };
            let ty = if dy.abs() < 0.001 {
                f64::INFINITY
            } else {
                self.alta / dy.abs()
            };
            tx.min(ty)
        };
        (cx + dx * t, cy + dy * t)
    }
}

/// Árvore no passo a passo: os nomes das variáveis ficam em cima do nó, do
/// lado de fora, onde nenhuma ligação passa. O lugar deles já conta na
/// disposição, e por isso a árvore não muda de largura quando um ponteiro
/// anda.
fn arvore_do_passo(m: &mut Montagem, x: f64, y: f64, a: &Arvore, chaves: &[String]) -> f64 {
    let n = a.nos.len();
    let mut formas: Vec<Forma> = a.nos.iter().map(|no| forma_do_no(&no.el)).collect();
    // os círculos têm todos o mesmo tamanho, o do maior valor
    let raio = formas
        .iter()
        .filter(|f| f.redondo)
        .map(|f| f.meia)
        .fold(16.0, f64::max);
    for f in formas.iter_mut().filter(|f| f.redondo) {
        (f.meia, f.alta) = (raio, raio);
    }
    // o aviso do que ficou de fora é do pai dele
    let mut chaves = chaves.to_vec();
    for (i, no) in a.nos.iter().enumerate() {
        for (k, f) in no.filhos.iter().enumerate() {
            if let Some(f) = f.filter(|f| a.nos[*f].el.resto) {
                chaves[f] = format!("mais{k}:{}", chaves[i]);
            }
        }
    }
    let mut lados = vec![Lado::Meio; n];
    for no in &a.nos {
        let quantos = no.filhos.iter().flatten().count();
        for (k, f) in no.filhos.iter().enumerate() {
            let Some(f) = f else { continue };
            lados[*f] = if k == 0 && (a.binaria || quantos > 1) {
                Lado::Esquerda
            } else if k + 1 == no.filhos.len() || a.irmao.is_some() {
                Lado::Direita
            } else {
                Lado::Entre
            };
        }
    }
    let linhas: Vec<Vec<Vec<&Txt>>> = a.nos.iter().map(|no| linhas_de_nomes(&no.el)).collect();
    let largura_da_linha = |l: &[&Txt]| {
        l.iter().map(|t| largura_nome(t)).sum::<f64>() + (l.len().max(1) - 1) as f64 * 8.0
    };
    let nome_maior = |i: usize| {
        linhas[i]
            .iter()
            .map(|l| largura_da_linha(l))
            .fold(0.0, f64::max)
    };
    // um nome curto cabe no espaço de sempre; só um comprido afasta o vizinho
    let folga = |i: usize| -> (i64, i64) {
        let meia = formas[i].meia;
        let nome = nome_maior(i);
        let (mut e, mut d) = (meia, meia);
        // um rótulo comprido (`fim`) ao lado do nó pede lugar também
        if let Some(t) = rotulo_visivel(&a.nos[i].el) {
            let anotado = a.nos[i].el.anotado;
            let maior = t.split('\n').map(|l| {
                if anotado {
                    // o Assistir escreve a anotação maior, com letras de largura igual
                    l.chars().count() as f64 * 7.4 + 8.0
                } else {
                    largura_texto(l, 12.0) - 10.0
                }
            });
            let w = meia + maior.fold(0.0, f64::max);
            if lados[i] == Lado::Esquerda {
                e = e.max(w);
            } else {
                d = d.max(w);
            }
        }
        if nome > 0.0 {
            match lados[i] {
                Lado::Esquerda => e = e.max(nome - 25.0),
                Lado::Direita => d = d.max(nome - 25.0),
                Lado::Entre => {
                    e = e.max(nome / 2.0 - 4.0);
                    d = d.max(nome / 2.0 - 4.0);
                }
                Lado::Meio => {
                    e = e.max(nome / 2.0);
                    d = d.max(nome / 2.0);
                }
            }
        }
        (-(e.ceil() as i64), d.ceil() as i64)
    };
    // entre dois irmãos em fila cabe o nome da ligação
    let entre_irmaos = a.irmao.as_ref().map_or(ENTRE_NOS, |n| {
        ENTRE_NOS.max((n.chars().count() as f64 * 6.4 + 20.0) as i64)
    });
    let p = dispor_com_folga(a, &folga, entre_irmaos, 32);
    let alcancado: Vec<bool> = (0..n)
        .map(|i| a.raizes.contains(&i) || p.pai[i].is_some())
        .collect();
    let vivos: Vec<usize> = (0..n).filter(|&i| alcancado[i]).collect();
    // o lugar dos nomes: em cima da raiz, entre os níveis e à esquerda. Dois
    // andares ficam sempre guardados, para o desenho não descer quando o
    // segundo nome chega
    let nomes_em = |raiz: bool| {
        vivos
            .iter()
            .filter(|&&i| (lados[i] == Lado::Meio) == raiz)
            .map(|&i| linhas[i].len())
            .max()
            .unwrap_or(0)
            .max(2)
    };
    let alta = vivos.iter().map(|&i| formas[i].alta).fold(16.0, f64::max);
    let entre = 2.0 * alta + 6.0 + NOME * nomes_em(false) as f64;
    let y0 = y + 4.0 + NOME * nomes_em(true) as f64 + alta;
    let maior_nome = vivos
        .iter()
        .filter(|&&i| lados[i] != Lado::Meio)
        .map(|&i| nome_maior(i))
        .fold(0.0, f64::max);
    let sobra = (maior_nome - 14.0).max(24.0);
    let x = x + sobra;
    let centro = |i: usize| (x + p.x[i] as f64, y0 + p.nivel[i] as f64 * entre);
    let altura_dos_nomes = |i: usize| linhas[i].len() as f64 * NOME;
    // o filho do meio recebe a ligação bem em cima: havendo lugar do lado dele,
    // os nomes ficam ali e a ligação chega inteira
    let do_lado: Vec<bool> = (0..n)
        .map(|i| {
            let nome = nome_maior(i);
            if lados[i] != Lado::Entre || nome == 0.0 || !alcancado[i] {
                return false;
            }
            let (c, f) = (centro(i), &formas[i]);
            let (esq, dir) = (c.0 - f.meia - 10.0 - nome, c.0 - f.meia - 4.0);
            let meia = (linhas[i].len() as f64 * NOME / 2.0).max(8.0);
            vivos.iter().all(|&j| {
                let (o, g) = (centro(j), &formas[j]);
                let livre = |x0: f64, x1: f64, y0: f64, y1: f64| {
                    x1 < esq || x0 > dir || y1 < c.1 - meia || y0 > c.1 + meia
                };
                if j != i && !livre(o.0 - g.meia, o.0 + g.meia, o.1 - g.alta, o.1 + g.alta) {
                    return false;
                }
                // a ligação que passa por ali, olhada em alguns pontos
                p.pai[j].is_none_or(|k| {
                    let a = centro(k);
                    (0..=12).all(|t| {
                        let t = f64::from(t) / 12.0;
                        let (x, y) = (a.0 + (o.0 - a.0) * t, a.1 + (o.1 - a.1) * t);
                        livre(x, x, y, y)
                    })
                })
            })
        })
        .collect();

    for &i in &vivos {
        let Some(pai) = p.pai[i] else { continue };
        let (c0, c1) = (centro(pai), centro(i));
        let irmaos: Vec<usize> = a.nos[pai].filhos.iter().flatten().copied().collect();
        let antes = irmaos.iter().position(|x| *x == i).filter(|k| *k > 0);
        if let (Some(k), true) = (antes, a.irmao.is_some()) {
            // o irmão de antes é quem aponta para ele
            let antes = irmaos[k - 1];
            let c = centro(antes);
            m.u(a.nos[i].uso_ligacao);
            m.k(format!("{}>{}", chaves[antes], chaves[i])).linha(
                vec![
                    formas[antes].borda(c, (1.0, 0.0)),
                    formas[i].borda(c1, (-1.0, 0.0)),
                ],
                false,
                false,
                Vec::new(),
            );
            continue;
        }
        let com_chaves = !a.nos[pai].el.celulas.is_empty();
        let de = if com_chaves {
            // o filho `k` de uma página sai de entre as chaves `k - 1` e `k`
            let k = a.nos[pai]
                .filhos
                .iter()
                .position(|f| *f == Some(i))
                .unwrap_or(0);
            let passo = largura_da_chave(&a.nos[pai].el) + EMENDA;
            let borda = c0.0 - formas[pai].meia + k as f64 * passo - EMENDA / 2.0;
            let limite = formas[pai].meia - 6.0;
            (
                borda.clamp(c0.0 - limite, c0.0 + limite),
                c0.1 + formas[pai].alta,
            )
        } else {
            formas[pai].borda(c0, (c1.0 - c0.0, c1.1 - c0.1))
        };
        let ate = if lados[i] == Lado::Entre && !a.nos[i].el.nomes.is_empty() && !do_lado[i] {
            (c1.0, c1.1 - formas[i].alta - altura_dos_nomes(i) - 5.0)
        } else {
            formas[i].borda(c1, (de.0 - c1.0, de.1 - c1.1))
        };
        m.u(a.nos[i].uso_ligacao);
        m.k(format!("{}>{}", chaves[pai], chaves[i])).linha(
            vec![de, ate],
            false,
            false,
            Vec::new(),
        );
    }
    // quem aponta para um nó que já está em outro lugar: uma seta até ele, em
    // arco, para não correr por cima das ligações da árvore
    for (de, para, uso) in &a.voltas {
        let (c0, c1) = (centro(*de), centro(*para));
        let (dx, dy) = (c1.0 - c0.0, c1.1 - c0.1);
        if p.pai[*para] == Some(*de) {
            continue;
        }
        // para o lado de fora: longe do meio da árvore
        let lado = if (c0.0 - centro(0).0) * dy >= 0.0 {
            -1.0
        } else {
            1.0
        };
        let meio = (
            (c0.0 + c1.0) / 2.0 - dy * 0.22 * lado,
            (c0.1 + c1.1) / 2.0 + dx * 0.22 * lado,
        );
        let ini = formas[*de].borda(c0, (meio.0 - c0.0, meio.1 - c0.1));
        let fim = formas[*para].borda(c1, (meio.0 - c1.0, meio.1 - c1.1));
        let arco = (0..=8)
            .map(|k| {
                let t = f64::from(k) / 8.0;
                let em = |a: f64, b: f64, c: f64| {
                    (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * b + t * t * c
                };
                (em(ini.0, meio.0, fim.0), em(ini.1, meio.1, fim.1))
            })
            .collect();
        m.u(*uso);
        m.k(format!("{}>{}", chaves[*de], chaves[*para]))
            .linha(arco, true, false, Vec::new());
    }
    let raiz = a.raizes.first().copied();
    for &i in &vivos {
        let ((cx, cy), f, el) = (centro(i), &formas[i], &a.nos[i].el);
        if !el.celulas.is_empty() {
            paginas(m, cx - f.meia, cy - f.alta, el, &chaves[i]);
        } else if f.redondo {
            m.k(chaves[i].clone()).circulo(cx, cy, f.meia, el);
        } else {
            m.k(chaves[i].clone());
            casa(m, cx - f.meia, cy - f.alta, 2.0 * f.meia, el);
        }
        let mut alto = i;
        while let Some(p) = p.pai[alto] {
            alto = p;
        }
        if Some(alto) == raiz && !el.livre {
            m.ordem.push(chaves[i].clone());
        }
        let (tx, ancora) = match lados[i] {
            Lado::Entre if do_lado[i] => (cx - f.meia - 6.0, "end"),
            Lado::Meio | Lado::Entre => (cx, "middle"),
            Lado::Esquerda => (cx + 1.0, "end"),
            // um filho único fica bem embaixo do pai: o nome sai do caminho
            Lado::Direita if p.pai[i].is_some_and(|k| cx - centro(k).0 < 16.0) => {
                (cx + 6.0, "start")
            }
            Lado::Direita => (cx - 1.0, "start"),
        };
        for (k, linha) in linhas[i].iter().enumerate() {
            let ty = if do_lado[i] {
                cy + 4.0 + ((linhas[i].len() - 1) as f64 / 2.0 - k as f64) * NOME
            } else {
                cy - f.alta - 6.0 - k as f64 * NOME
            };
            let w = largura_da_linha(linha);
            // do canto da linha para a direita, seja qual for o lado
            let mut nx = match ancora {
                "middle" => tx - w / 2.0,
                "end" => tx - w,
                _ => tx,
            };
            for nome in linha {
                m.nomes.push((nome.to_string(), chaves[i].clone()));
                m.k(format!("nome:{nome}")).rotulo(nx, ty, nome, "start");
                nx += largura_nome(nome) + 8.0;
            }
        }
        if let Some(rot) = rotulo_visivel(el) {
            // no ombro de fora do círculo, embaixo dos nomes
            let sobe = cy - f.alta * 0.5;
            let (rx, ancora) = if lados[i] == Lado::Esquerda {
                (cx - f.meia - 2.0, "end")
            } else {
                (cx + f.meia + 2.0, "start")
            };
            for (k, linha) in rot.split('\n').enumerate() {
                let sufixo = if k == 0 { String::new() } else { k.to_string() };
                m.k(format!("{}.r{sufixo}", chaves[i])).texto(
                    rx,
                    sobe + k as f64 * 13.0,
                    linha,
                    ancora,
                    true,
                );
            }
        }
    }
    // o índice que percorre as chaves fica embaixo delas, também na última linha
    if vivos.iter().any(|&i| !a.nos[i].el.celulas.is_empty()) {
        m.ocupar(0.0, y0 + (p.niveis as f64 - 1.0) * entre + alta + 16.0);
    }
    (p.niveis as f64 - 1.0) * entre + (y0 - y) + alta + 4.0
}

/// Um nó que guarda várias chaves (a página de uma árvore B): uma casa para
/// cada uma, com o índice da variável que a percorre embaixo.
pub(super) fn paginas(m: &mut Montagem, x: f64, y: f64, el: &Elemento, chave: &str) {
    let w = largura_da_chave(el);
    for (i, (c, k)) in el
        .celulas
        .iter()
        .zip(chaves_de(&format!("{chave}:"), &el.celulas))
        .enumerate()
    {
        let cx = x + i as f64 * (w + EMENDA);
        m.k(k.clone());
        casa(m, cx, y, w, c);
        for (j, nome) in c.nomes.iter().enumerate() {
            m.nomes.push((nome.to_string(), k.clone()));
            m.k(format!("nome:{nome}")).rotulo(
                cx + w / 2.0,
                y + ALTURA + 12.0 + j as f64 * NOME,
                nome,
                "middle",
            );
        }
    }
}

/// O que vai escrito ao lado do nó: a palavra da cor não, que ele já é pintado.
fn rotulo_visivel(el: &Elemento) -> Option<&String> {
    el.rotulo
        .as_ref()
        .filter(|r| el.cor.is_none() || r.contains(' ') || r.contains('\n'))
}

/// Os pontos de uma linha entre dois círculos, sem entrar neles.
pub(super) fn encurtar(a: (f64, f64), b: (f64, f64), ra: f64, rb: f64) -> ((f64, f64), (f64, f64)) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = (dx * dx + dy * dy).sqrt().max(0.001);
    let (ux, uy) = (dx / d, dy / d);
    (
        (a.0 + ux * ra, a.1 + uy * ra),
        (b.0 - ux * rb, b.1 - uy * rb),
    )
}

/// As variáveis que apontam para um nó redondo, embaixo dele, uma por linha.
pub(super) fn nomes_do_no(m: &mut Montagem, cx: f64, y: f64, el: &Elemento, chave: &str) {
    for (k, nome) in el.nomes.iter().enumerate() {
        m.nomes.push((nome.to_string(), chave.to_string()));
        m.k(format!("nome:{nome}"))
            .rotulo(cx, y + k as f64 * 13.0, nome, "middle");
    }
}
