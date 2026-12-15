//! Similaridade entre respostas, para apoiar a verificação de plágio,
//! sempre com revisão humana.
//!
//! Cada par de respostas de um exercício é comparado de três jeitos, todos
//! resistentes a disfarces comuns (renomear, mudar espaços e comentários,
//! trocar literais, mudar funções de ordem, trocar `para` por `enquanto`):
//!
//! - **tokens** ([`tokens`]): os tokens normalizados das duas respostas são
//!   alinhados por ladrilhos (Greedy String Tiling, como no JPlag); a medida é
//!   a fração dos tokens coberta por trechos iguais de pelo menos
//!   [`LADRILHO_MINIMO`] tokens. Os ladrilhos são também os trechos
//!   coincidentes que o relatório mostra lado a lado;
//! - **winnowing** ([`winnowing`]): as impressões digitais de k-gramas de
//!   tokens, como no MOSS;
//! - **estrutura** ([`estrutura`]): as sequências de nós da árvore sintática
//!   normalizada, por função.
//!
//! A semelhança do par é a média das duas medidas mais altas (das duas
//! primeiras, se uma das respostas não compila): um disfarce que engana uma
//! técnica, como trocar `para` por `enquanto` para os tokens, não esconde o
//! par, e uma medida alta sozinha não basta. O código dado pelo professor (o arquivo inicial
//! do exercício ou `--base`) é descontado de todas as respostas antes da
//! comparação. Um número alto é um indício para o professor olhar, nunca uma
//! prova de cópia: soluções curtas de um exercício pequeno tendem a se
//! parecer.

pub mod estrutura;
pub mod relatorio;
pub mod tokens;
pub mod winnowing;

use std::collections::HashMap;

/// Limiar padrão (de 0 a 1) para um par entrar no relatório.
pub const LIMIAR_PADRAO: f64 = 0.8;

/// Menor trecho igual (em tokens normalizados) que conta como coincidência.
pub const LADRILHO_MINIMO: usize = 8;

/// O aviso que acompanha todo relatório.
pub const AVISO: &str = "A semelhança é um indício para o professor olhar, não uma prova de cópia. Soluções curtas de um exercício pequeno tendem a se parecer, e duas pessoas podem chegar ao mesmo código sem copiar. Leia os trechos, converse com os alunos e só então tire uma conclusão.";

/// Uma resposta: quem entregou, o arquivo e o código Gandr (já traduzido, se
/// veio de um dialeto).
#[derive(Debug, Clone)]
pub struct Resposta {
    pub aluno: String,
    pub arquivo: String,
    pub codigo: String,
}

/// O que se guarda de cada resposta para as comparações.
struct Preparada {
    tokens: Vec<tokens::Token>,
    /// Tokens que vieram do código do professor (ficam de fora).
    da_base: Vec<bool>,
    impressoes: winnowing::Impressoes,
    perfil: Option<estrutura::Perfil>,
}

impl Preparada {
    fn validos(&self) -> usize {
        self.da_base.iter().filter(|b| !**b).count()
    }
}

fn preparar(codigo: &str, base: Option<&Base>) -> Preparada {
    let toks = tokens::tokens(codigo);
    let mut da_base = vec![false; toks.len()];
    let mut impressoes = winnowing::impressoes(&toks);
    let mut perfil = estrutura::arvore(codigo).map(|a| estrutura::perfil(&a));
    if let Some(b) = base {
        let mut usados_b = vec![false; b.tokens.len()];
        tokens::ladrilhos(
            &toks,
            &b.tokens,
            &mut da_base,
            &mut usados_b,
            LADRILHO_MINIMO,
        );
        impressoes.sem(&b.impressoes);
        if let (Some(p), Some(pb)) = (perfil.as_mut(), b.perfil.as_ref()) {
            p.sem(pb);
        }
    }
    Preparada {
        tokens: toks,
        da_base,
        impressoes,
        perfil,
    }
}

struct Base {
    tokens: Vec<tokens::Token>,
    impressoes: winnowing::Impressoes,
    perfil: Option<estrutura::Perfil>,
}

/// As três medidas de um par, de 0 a 1 (`estrutura` é `None` quando uma
/// das respostas não compila).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Medidas {
    pub tokens: f64,
    pub winnowing: f64,
    pub estrutura: Option<f64>,
}

impl Medidas {
    /// A semelhança do par: a média das duas medidas mais altas.
    pub fn media(&self) -> f64 {
        let mut v = vec![self.tokens, self.winnowing];
        v.extend(self.estrutura);
        v.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
        (v[0] + v[1]) / 2.0
    }
}

/// Um trecho coincidente: o mesmo trecho (em tokens normalizados) nas duas
/// respostas, com os bytes de cada uma.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trecho {
    pub inicio_a: usize,
    pub fim_a: usize,
    pub inicio_b: usize,
    pub fim_b: usize,
    pub tokens: usize,
}

/// Um par de respostas comparadas.
#[derive(Debug, Clone, PartialEq)]
pub struct Par {
    /// Índices das duas respostas na lista dada.
    pub a: usize,
    pub b: usize,
    pub semelhanca: f64,
    pub medidas: Medidas,
    /// Os trechos coincidentes, na ordem em que aparecem na primeira resposta.
    pub trechos: Vec<Trecho>,
}

fn comparar_par(x: &Preparada, y: &Preparada) -> (Medidas, Vec<Trecho>) {
    let mut ua = x.da_base.clone();
    let mut ub = y.da_base.clone();
    let lads = tokens::ladrilhos(&x.tokens, &y.tokens, &mut ua, &mut ub, LADRILHO_MINIMO);
    let medidas = Medidas {
        tokens: tokens::semelhanca(&lads, x.validos(), y.validos()),
        winnowing: winnowing::semelhanca(&x.impressoes, &y.impressoes),
        estrutura: match (&x.perfil, &y.perfil) {
            (Some(p), Some(q)) => Some(estrutura::semelhanca(p, q)),
            _ => None,
        },
    };
    let trechos = lads
        .iter()
        .map(|l| Trecho {
            inicio_a: x.tokens[l.a].inicio,
            fim_a: x.tokens[l.a + l.tamanho - 1].fim,
            inicio_b: y.tokens[l.b].inicio,
            fim_b: y.tokens[l.b + l.tamanho - 1].fim,
            tokens: l.tamanho,
        })
        .collect();
    (medidas, trechos)
}

/// Compara todas as respostas duas a duas e devolve os pares com semelhança
/// de pelo menos `limiar`, do mais parecido ao menos. `base` é o código dado
/// pelo professor, descontado de todas.
pub fn comparar(respostas: &[Resposta], base: Option<&str>, limiar: f64) -> Vec<Par> {
    let base = base.filter(|b| !b.trim().is_empty()).map(|b| {
        let t = tokens::tokens(b);
        Base {
            impressoes: winnowing::impressoes(&t),
            tokens: t,
            perfil: estrutura::arvore(b).map(|a| estrutura::perfil(&a)),
        }
    });
    let prontas: Vec<Preparada> = respostas
        .iter()
        .map(|r| preparar(&r.codigo, base.as_ref()))
        .collect();
    let mut pares = Vec::new();
    for a in 0..prontas.len() {
        for b in a + 1..prontas.len() {
            let (medidas, trechos) = comparar_par(&prontas[a], &prontas[b]);
            let s = medidas.media();
            if s >= limiar && s > 0.0 {
                pares.push(Par {
                    a,
                    b,
                    semelhanca: s,
                    medidas,
                    trechos,
                });
            }
        }
    }
    pares.sort_by(|x, y| {
        y.semelhanca
            .partial_cmp(&x.semelhanca)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(x.a.cmp(&y.a))
            .then(x.b.cmp(&y.b))
    });
    pares
}

/// Se a resposta compila (tem árvore sintática para a comparação de estrutura).
pub fn compila(codigo: &str) -> bool {
    estrutura::arvore(codigo).is_some()
}

/// Lê o limiar de `--similaridade=0.7` ou `--similaridade=70` (porcentagem).
pub fn limiar_de(texto: &str) -> Option<f64> {
    let t = texto.trim().trim_end_matches('%').replace(',', ".");
    let x: f64 = t.parse().ok()?;
    let x = if x > 1.0 { x / 100.0 } else { x };
    (0.0..=1.0).contains(&x).then_some(x)
}

/// Campos de uma linha CSV (aspas duplas, `""` dentro de aspas).
fn campos_csv(linha: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut atual = String::new();
    let mut aspas = false;
    let mut it = linha.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if aspas && it.peek() == Some(&'"') => {
                atual.push('"');
                it.next();
            }
            '"' => aspas = !aspas,
            ',' if !aspas => v.push(std::mem::take(&mut atual)),
            _ => atual.push(c),
        }
    }
    v.push(atual);
    v
}

fn campo(t: &str) -> String {
    if t.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", t.replace('"', "\"\""))
    } else {
        t.to_string()
    }
}

/// A planilha `similaridade.csv`. A coluna `revisao` é do professor: o que
/// ele escreveu numa planilha anterior (`anterior`) para o mesmo par de
/// arquivos é mantido. As três medidas vêm depois dela.
pub fn csv(pares: &[Par], respostas: &[Resposta], anterior: Option<&str>) -> String {
    let mut revisoes: HashMap<(String, String), String> = HashMap::new();
    if let Some(t) = anterior {
        for linha in t.lines().skip(1) {
            let c = campos_csv(linha);
            if c.len() >= 6 && !c[5].trim().is_empty() {
                revisoes.insert((c[2].clone(), c[4].clone()), c[5].clone());
            }
        }
    }
    let mut s = String::from(
        "similaridade,aluno_a,arquivo_a,aluno_b,arquivo_b,revisao,tokens,winnowing,estrutura\n",
    );
    for p in pares {
        let (a, b) = (&respostas[p.a], &respostas[p.b]);
        let revisao = revisoes
            .get(&(a.arquivo.clone(), b.arquivo.clone()))
            .or_else(|| revisoes.get(&(b.arquivo.clone(), a.arquivo.clone())))
            .cloned()
            .unwrap_or_default();
        s.push_str(&format!(
            "{:.2},{},{},{},{},{},{:.2},{:.2},{}\n",
            p.semelhanca,
            campo(&a.aluno),
            campo(&a.arquivo),
            campo(&b.aluno),
            campo(&b.arquivo),
            campo(&revisao),
            p.medidas.tokens,
            p.medidas.winnowing,
            p.medidas
                .estrutura
                .map(|e| format!("{e:.2}"))
                .unwrap_or_default()
        ));
    }
    s
}

/// `similaridade.md`: cada par com os dois códigos, um depois do outro, para
/// a revisão humana.
pub fn relatorio_md(pares: &[Par], respostas: &[Resposta], limiar: f64) -> String {
    let mut s = String::from("# Respostas parecidas\n\n");
    s.push_str(&format!(
        "Pares com semelhança de pelo menos {:.0}%, pela média das duas mais altas de três medidas: tokens normalizados, winnowing de k-gramas e estrutura da árvore sintática (nomes, literais, espaços e comentários não contam, e o código dado pelo professor é descontado). {AVISO} Anote a conclusão na coluna `revisao` de `similaridade.csv`; os trechos coincidentes lado a lado estão em `similaridade.html`.\n\n",
        limiar * 100.0
    ));
    if pares.is_empty() {
        s.push_str("Nenhum par passou do limiar.\n");
    }
    for (n, p) in pares.iter().enumerate() {
        let (a, b) = (&respostas[p.a], &respostas[p.b]);
        s.push_str(&format!(
            "## {}. {} e {} ({:.0}%)\n\n",
            n + 1,
            a.aluno,
            b.aluno,
            p.semelhanca * 100.0
        ));
        s.push_str(&format!("{}\n\n", relatorio::medidas_em_texto(&p.medidas)));
        for q in [a, b] {
            s.push_str(&format!("### {} ({})\n\n```gandr\n", q.aluno, q.arquivo));
            s.push_str(q.codigo.trim_end());
            s.push_str("\n```\n\n");
        }
    }
    s
}

#[cfg(test)]
mod testes;
