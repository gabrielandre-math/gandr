//! Similaridade entre respostas (para apoiar a verificação de plágio,
//! sempre com revisão humana).
//!
//! Cada resposta vira a árvore sintática normalizada: sem trechos de código
//! (posições), sem comentários e com cada nome trocado por um número na ordem
//! em que aparece, então renomear variáveis, mudar espaços ou comentários não
//! muda nada. A árvore é escrita como uma sequência de símbolos, e as
//! sequências de `K` símbolos seguidos (as "impressões") são comparadas pelo
//! índice de Jaccard: impressões em comum sobre impressões das duas. As
//! impressões do arquivo inicial do exercício (o que o professor deu) são
//! descontadas de todas as respostas.

use std::collections::{HashMap, HashSet};

/// Tamanho de cada impressão, em símbolos da árvore.
const K: usize = 10;

/// Limiar padrão (de 0 a 1) para um par entrar na lista.
pub const LIMIAR_PADRAO: f64 = 0.8;

/// As impressões de uma resposta.
#[derive(Debug, Clone, Default)]
pub struct Assinatura {
    impressoes: HashSet<u64>,
}

impl Assinatura {
    pub fn tamanho(&self) -> usize {
        self.impressoes.len()
    }

    /// Tira as impressões que estão em `base` (o arquivo inicial).
    pub fn sem(&mut self, base: &Assinatura) {
        self.impressoes.retain(|h| !base.impressoes.contains(h));
    }
}

fn fnv(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Separa a escrita da árvore (formato de depuração do Rust) em símbolos.
fn simbolos(t: &str) -> Vec<String> {
    let c: Vec<char> = t.chars().collect();
    let mut v = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch == '"' {
            let mut s = String::from('"');
            i += 1;
            while i < c.len() && c[i] != '"' {
                if c[i] == '\\' && i + 1 < c.len() {
                    s.push(c[i]);
                    i += 1;
                }
                s.push(c[i]);
                i += 1;
            }
            s.push('"');
            i += 1;
            v.push(s);
        } else if ch.is_alphanumeric() || ch == '_' {
            let mut s = String::new();
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '.') {
                s.push(c[i]);
                i += 1;
            }
            v.push(s);
        } else {
            v.push(ch.to_string());
            i += 1;
        }
    }
    v
}

/// A árvore normalizada de `codigo` como sequência de símbolos; `None` se o
/// código não compila (não há árvore para comparar).
pub fn arvore_normalizada(codigo: &str) -> Option<Vec<String>> {
    let r = gandr_sintaxe::analisar(codigo);
    if r.diagnosticos.iter().any(|d| d.eh_erro()) {
        return None;
    }
    let bruto = format!("{:?}", r.programa.instrucoes);
    let s = simbolos(&bruto);
    let mut nomes: HashMap<String, usize> = HashMap::new();
    let mut saida = Vec::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let t = &s[i];
        // campos que só dizem onde o código está: `id: 7`, `span: Span { .. }`
        if (t == "id" || t.starts_with("span")) && s.get(i + 1).is_some_and(|x| x == ":") {
            i += 2;
            if s.get(i).is_some_and(|x| x == "Span") {
                while i < s.len() && s[i] != "}" {
                    i += 1;
                }
                i += 1;
            } else if s
                .get(i)
                .is_some_and(|x| x.chars().all(|c| c.is_ascii_digit()))
            {
                i += 1;
            }
            continue;
        }
        if t == "Span" && s.get(i + 1).is_some_and(|x| x == "{") {
            while i < s.len() && s[i] != "}" {
                i += 1;
            }
            i += 1;
            continue;
        }
        if t.starts_with('"') {
            let n = nomes.len();
            let k = *nomes.entry(t.clone()).or_insert(n);
            saida.push(format!("${k}"));
        } else if t != "," {
            saida.push(t.clone());
        }
        i += 1;
    }
    Some(saida)
}

/// As impressões de `codigo` (vazio se não compila).
pub fn assinatura(codigo: &str) -> Assinatura {
    let Some(s) = arvore_normalizada(codigo) else {
        return Assinatura::default();
    };
    let hs: Vec<u64> = s.iter().map(|t| fnv(t)).collect();
    let mut impressoes = HashSet::new();
    if hs.len() < K {
        if !hs.is_empty() {
            impressoes.insert(juntar(&hs));
        }
    } else {
        for janela in hs.windows(K) {
            impressoes.insert(juntar(janela));
        }
    }
    Assinatura { impressoes }
}

fn juntar(hs: &[u64]) -> u64 {
    hs.iter().fold(0x9E37_79B9_7F4A_7C15u64, |a, h| {
        a.rotate_left(7) ^ h.wrapping_mul(0x100_0000_01b3)
    })
}

/// Índice de Jaccard entre duas assinaturas, de 0 a 1.
pub fn semelhanca(a: &Assinatura, b: &Assinatura) -> f64 {
    if a.impressoes.is_empty() || b.impressoes.is_empty() {
        return 0.0;
    }
    let comum = a.impressoes.intersection(&b.impressoes).count();
    let uniao = a.impressoes.len() + b.impressoes.len() - comum;
    comum as f64 / uniao as f64
}

/// Um par de respostas parecidas.
#[derive(Debug, Clone, PartialEq)]
pub struct Par {
    /// Índices das duas respostas na lista dada.
    pub a: usize,
    pub b: usize,
    pub semelhanca: f64,
}

/// Os pares com semelhança de pelo menos `limiar`, do mais parecido ao menos.
pub fn pares_parecidos(assinaturas: &[Assinatura], limiar: f64) -> Vec<Par> {
    let mut v = Vec::new();
    for a in 0..assinaturas.len() {
        for b in a + 1..assinaturas.len() {
            let s = semelhanca(&assinaturas[a], &assinaturas[b]);
            if s >= limiar && s > 0.0 {
                v.push(Par {
                    a,
                    b,
                    semelhanca: s,
                });
            }
        }
    }
    v.sort_by(|x, y| {
        y.semelhanca
            .partial_cmp(&x.semelhanca)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(x.a.cmp(&y.a))
            .then(x.b.cmp(&y.b))
    });
    v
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

/// Uma resposta na planilha: aluno e arquivo.
pub struct Identificacao<'a> {
    pub aluno: &'a str,
    pub arquivo: &'a str,
}

/// A planilha `similaridade.csv`. A coluna `revisao` é do professor: o que
/// ele escreveu numa planilha anterior (`anterior`) para o mesmo par de
/// arquivos é mantido.
pub fn csv(pares: &[Par], quem: &[Identificacao<'_>], anterior: Option<&str>) -> String {
    let mut revisoes: HashMap<(String, String), String> = HashMap::new();
    if let Some(t) = anterior {
        for linha in t.lines().skip(1) {
            let c = campos_csv(linha);
            if c.len() >= 6 && !c[5].trim().is_empty() {
                revisoes.insert((c[2].clone(), c[4].clone()), c[5].clone());
            }
        }
    }
    let mut s = String::from("similaridade,aluno_a,arquivo_a,aluno_b,arquivo_b,revisao\n");
    for p in pares {
        let (a, b) = (&quem[p.a], &quem[p.b]);
        let revisao = revisoes
            .get(&(a.arquivo.to_string(), b.arquivo.to_string()))
            .or_else(|| revisoes.get(&(b.arquivo.to_string(), a.arquivo.to_string())))
            .cloned()
            .unwrap_or_default();
        s.push_str(&format!(
            "{:.2},{},{},{},{},{}\n",
            p.semelhanca,
            campo(a.aluno),
            campo(a.arquivo),
            campo(b.aluno),
            campo(b.arquivo),
            campo(&revisao)
        ));
    }
    s
}

/// `similaridade.md`: cada par com os dois códigos, um depois do outro, para
/// a revisão humana.
pub fn relatorio(
    pares: &[Par],
    quem: &[Identificacao<'_>],
    codigos: &[String],
    limiar: f64,
) -> String {
    let mut s = String::from("# Respostas parecidas\n\n");
    s.push_str(&format!(
        "Pares com semelhança de pelo menos {:.0}% na árvore sintática normalizada (nomes, espaços e comentários não contam). Semelhança não é prova de cópia: soluções curtas e o arquivo inicial do exercício tendem a ficar parecidos. Leia os dois códigos e anote a conclusão na coluna `revisao` de `similaridade.csv`.\n\n",
        limiar * 100.0
    ));
    if pares.is_empty() {
        s.push_str("Nenhum par passou do limiar.\n");
    }
    for (n, p) in pares.iter().enumerate() {
        let (a, b) = (&quem[p.a], &quem[p.b]);
        s.push_str(&format!(
            "## {}. {} e {} ({:.0}%)\n\n",
            n + 1,
            a.aluno,
            b.aluno,
            p.semelhanca * 100.0
        ));
        for (q, i) in [(a, p.a), (b, p.b)] {
            s.push_str(&format!("### {} ({})\n\n```gandr\n", q.aluno, q.arquivo));
            s.push_str(codigos[i].trim_end());
            s.push_str("\n```\n\n");
        }
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    const A: &str = "var n = leia.inteiro()\nvar maior = leia.inteiro()\npara i de 2 até n {\n    var x = leia.inteiro()\n    se x > maior {\n        maior = x\n    }\n}\nescreva(maior)\n";
    const B: &str = "// comentário novo\nvar quantidade = leia.inteiro()\nvar resposta = leia.inteiro()\npara k de 2 até quantidade {\n    var numero = leia.inteiro()   // próximo\n    se numero > resposta { resposta = numero }\n}\nescreva(resposta)\n";
    const C: &str = "var n = leia.inteiro()\nvar valores: inteiro[] = []\nenquanto valores.tamanho() < n {\n    valores.adicionar(leia.inteiro())\n}\nvar maior = valores[0]\npara v em valores {\n    se v > maior { maior = v }\n}\nescreva(maior)\n";

    #[test]
    fn renomear_e_comentar_nao_muda_a_arvore() {
        assert_eq!(arvore_normalizada(A), arvore_normalizada(B));
        assert!((semelhanca(&assinatura(A), &assinatura(B)) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn solucoes_diferentes_ficam_abaixo_do_limiar() {
        let s = semelhanca(&assinatura(A), &assinatura(C));
        assert!(s < LIMIAR_PADRAO, "{s}");
        assert_eq!(semelhanca(&assinatura(A), &assinatura("var x = (")), 0.0);
    }

    #[test]
    fn pares_e_planilha_com_revisao_mantida() {
        let ass = vec![assinatura(A), assinatura(B), assinatura(C)];
        let p = pares_parecidos(&ass, 0.8);
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].a, p[0].b), (0, 1));
        let quem = [
            Identificacao {
                aluno: "Ana",
                arquivo: "a.gandr",
            },
            Identificacao {
                aluno: "Beto, o Bruno",
                arquivo: "b.gandr",
            },
            Identificacao {
                aluno: "Caio",
                arquivo: "c.gandr",
            },
        ];
        let t = csv(&p, &quem, None);
        assert_eq!(
            t,
            "similaridade,aluno_a,arquivo_a,aluno_b,arquivo_b,revisao\n1.00,Ana,a.gandr,\"Beto, o Bruno\",b.gandr,\n"
        );
        let anotada = t.replace("b.gandr,\n", "b.gandr,\"cópia, conversei\"\n");
        let nova = csv(&p, &quem, Some(&anotada));
        assert!(nova.ends_with(",\"cópia, conversei\"\n"), "{nova}");
    }

    #[test]
    fn limiar_em_fracao_ou_porcentagem() {
        assert_eq!(limiar_de("0.7"), Some(0.7));
        assert_eq!(limiar_de("70"), Some(0.7));
        assert_eq!(limiar_de("85%"), Some(0.85));
        assert_eq!(limiar_de("0,9"), Some(0.9));
        assert_eq!(limiar_de("abc"), None);
        assert_eq!(limiar_de("150"), None);
    }
}
