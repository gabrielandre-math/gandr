//! Relatórios da similaridade: HTML autocontido (trechos coincidentes lado a
//! lado, com realce), JSON e texto.

use super::{Medidas, Par, Resposta, Trecho, AVISO};
use crate::json::Json;

/// Quantas cores de realce o HTML tem (os trechos repetem as cores).
const CORES: usize = 8;

/// Porcentagem arredondada, com vírgula.
fn pct(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
}

/// As três medidas numa linha: `tokens 92%, winnowing 88%, estrutura 100%`.
pub fn medidas_em_texto(m: &Medidas) -> String {
    format!(
        "tokens {}, winnowing {}, estrutura {}",
        pct(m.tokens),
        pct(m.winnowing),
        m.estrutura
            .map(pct)
            .unwrap_or_else(|| "sem árvore (não compila)".into())
    )
}

/// Início de cada linha (em bytes).
fn inicios(codigo: &str) -> Vec<usize> {
    let mut v = vec![0];
    for (i, b) in codigo.bytes().enumerate() {
        if b == b'\n' {
            v.push(i + 1);
        }
    }
    v
}

/// Linha (a partir de 1) do byte `pos`.
fn linha(inicios: &[usize], pos: usize) -> usize {
    match inicios.binary_search(&pos) {
        Ok(i) => i + 1,
        Err(i) => i,
    }
}

/// Linhas (primeira e última, a partir de 1) de um trecho de bytes.
fn linhas(codigo: &str, inicio: usize, fim: usize) -> (usize, usize) {
    let ini = inicios(codigo);
    (
        linha(&ini, inicio),
        linha(&ini, fim.saturating_sub(1).max(inicio)),
    )
}

fn escapar(t: &str) -> String {
    let mut s = String::with_capacity(t.len());
    for c in t.chars() {
        match c {
            '&' => s.push_str("&amp;"),
            '<' => s.push_str("&lt;"),
            '>' => s.push_str("&gt;"),
            '"' => s.push_str("&quot;"),
            '\t' => s.push_str("    "),
            c => s.push(c),
        }
    }
    s
}

/// As linhas `de..=ate` de `codigo` em HTML, com número e os trechos
/// `(inicio, fim, cor)` realçados (os trechos não se sobrepõem).
fn realcar(codigo: &str, trechos: &[(usize, usize, usize)], de: usize, ate: usize) -> String {
    let ini = inicios(codigo);
    let mut s = String::new();
    for n in de..=ate.min(ini.len()) {
        let (a, b) = (
            ini[n - 1],
            ini.get(n)
                .map(|x| x.saturating_sub(1))
                .unwrap_or(codigo.len()),
        );
        let texto = &codigo[a..b];
        let mut partes: Vec<(usize, usize, Option<usize>)> = Vec::new();
        let mut pos = a;
        let mut dentro: Vec<&(usize, usize, usize)> = trechos
            .iter()
            .filter(|(i, f, _)| *i < b.max(a + 1) && *f > a)
            .collect();
        dentro.sort_by_key(|t| t.0);
        for (i, f, cor) in dentro {
            let i = (*i).max(a);
            let f = (*f).min(b);
            if i > pos {
                partes.push((pos, i, None));
            }
            if f > i {
                partes.push((i, f, Some(*cor)));
            }
            pos = pos.max(f);
        }
        if pos < b {
            partes.push((pos, b, None));
        }
        s.push_str(&format!(
            "<div class=\"l\"><span class=\"n\">{n}</span><code>"
        ));
        if texto.is_empty() {
            s.push(' ');
        }
        for (i, f, cor) in partes {
            let t = escapar(&codigo[i..f]);
            match cor {
                Some(c) => s.push_str(&format!("<mark class=\"c{}\">{t}</mark>", c % CORES)),
                None => s.push_str(&t),
            }
        }
        s.push_str("</code></div>\n");
    }
    s
}

const ESTILO: &str = r#"
:root { --fundo: #fbfaf7; --texto: #1d1d1f; --suave: #5f6368; --borda: #dedbd2; --cartao: #ffffff; --aviso: #fff4d6; --aviso-borda: #e3b341; }
@media (prefers-color-scheme: dark) { :root { --fundo: #17181a; --texto: #e8e6e3; --suave: #a7a9ad; --borda: #34363a; --cartao: #1f2023; --aviso: #3a3115; --aviso-borda: #b38b2d; } }
* { box-sizing: border-box; }
body { margin: 0; padding: 2rem clamp(1rem, 4vw, 3rem); background: var(--fundo); color: var(--texto); font: 15px/1.5 system-ui, -apple-system, "Segoe UI", sans-serif; }
h1 { font-size: 1.6rem; margin: 0 0 .25rem; }
h2 { font-size: 1.2rem; margin: 0; }
.sub { color: var(--suave); margin: 0 0 1.25rem; }
.aviso { background: var(--aviso); border-left: 4px solid var(--aviso-borda); padding: .8rem 1rem; border-radius: 4px 10px 10px 4px; margin: 0 0 1.5rem; }
table.resumo { border-collapse: collapse; width: 100%; margin-bottom: 2rem; background: var(--cartao); border-radius: 10px; overflow: hidden; }
.resumo th, .resumo td { text-align: left; padding: .45rem .7rem; border-bottom: 1px solid var(--borda); }
.resumo td.num { font-variant-numeric: tabular-nums; }
.resumo th { font-weight: 600; color: var(--suave); font-size: .85rem; }
section.par { background: var(--cartao); border: 1px solid var(--borda); border-radius: 14px; padding: 1.1rem 1.2rem; margin-bottom: 1.6rem; }
.cabeca { display: flex; justify-content: space-between; align-items: baseline; gap: 1rem; flex-wrap: wrap; }
.nota { font-size: 1.5rem; font-weight: 700; font-variant-numeric: tabular-nums; }
.medidas { color: var(--suave); margin: .2rem 0 1rem; }
.lado { display: grid; grid-template-columns: 1fr 1fr; gap: .8rem; margin: .6rem 0 1rem; }
.lado > div { min-width: 0; }
.titulo-trecho { font-size: .85rem; color: var(--suave); margin: .9rem 0 .2rem; }
.rotulo { font-size: .8rem; color: var(--suave); margin-bottom: .2rem; }
.codigo { border: 1px solid var(--borda); border-radius: 6px; overflow-x: auto; padding: .35rem 0; font: 13px/1.45 ui-monospace, "SF Mono", Menlo, Consolas, monospace; }
.l { display: flex; white-space: pre; }
.l .n { flex: 0 0 3.2em; text-align: right; padding-right: .8em; color: var(--suave); user-select: none; }
.l code { font: inherit; padding-right: .6em; }
details summary { cursor: pointer; color: var(--suave); margin-top: .4rem; }
mark { color: inherit; border-radius: 3px; }
mark.c0 { background: #ffd8a8; } mark.c1 { background: #b2f2bb; } mark.c2 { background: #a5d8ff; } mark.c3 { background: #eebefa; }
mark.c4 { background: #ffec99; } mark.c5 { background: #96f2d7; } mark.c6 { background: #ffc9c9; } mark.c7 { background: #d0bfff; }
@media (prefers-color-scheme: dark) {
  mark.c0 { background: #6b4415; } mark.c1 { background: #22562b; } mark.c2 { background: #1d4a73; } mark.c3 { background: #5c2f66; }
  mark.c4 { background: #5f5313; } mark.c5 { background: #145646; } mark.c6 { background: #6a2a2a; } mark.c7 { background: #3f3170; }
}
@media (max-width: 800px) { .lado { grid-template-columns: 1fr; } }
@media print { details { display: block; } section.par { break-inside: avoid; } }
"#;

/// O relatório HTML autocontido (sem arquivos externos nem scripts).
pub fn html(pares: &[Par], respostas: &[Resposta], limiar: f64, base: Option<&str>) -> String {
    let mut s = String::from(
        "<!DOCTYPE html>\n<html lang=\"pt-BR\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>Respostas parecidas</title>\n<style>",
    );
    s.push_str(ESTILO);
    s.push_str("</style>\n</head>\n<body>\n<h1>Respostas parecidas</h1>\n");
    s.push_str(&format!(
        "<p class=\"sub\">{} comparadas duas a duas; {} com semelhança de pelo menos {}{}.</p>\n",
        if respostas.len() == 1 {
            "1 resposta".to_string()
        } else {
            format!("{} respostas", respostas.len())
        },
        match pares.len() {
            0 => "nenhum par".to_string(),
            1 => "1 par".to_string(),
            n => format!("{n} pares"),
        },
        pct(limiar),
        match base {
            Some(b) => format!(" (código do professor descontado: {})", escapar(b)),
            None => String::new(),
        }
    ));
    s.push_str(&format!(
        "<p class=\"aviso\"><strong>Atenção:</strong> {}</p>\n",
        escapar(AVISO)
    ));
    s.push_str("<p class=\"sub\">Cada par tem três medidas, de 0 a 100%: <b>tokens</b> (fração do código coberta por trechos iguais depois de trocar nomes, números e textos por marcas genéricas e apagar comentários e espaços), <b>winnowing</b> (impressões digitais de sequências de tokens, como no MOSS) e <b>estrutura</b> (sequências de nós da árvore sintática por função, com <code>para</code>, <code>enquanto</code> e <code>x = x + 1</code> e <code>x += 1</code> igualados). A semelhança é a média das duas mais altas. Trechos coincidentes da mesma cor são o mesmo trecho nos dois códigos.</p>\n");
    if pares.is_empty() {
        s.push_str("<p>Nenhum par passou do limiar.</p>\n</body>\n</html>\n");
        return s;
    }
    s.push_str("<table class=\"resumo\">\n<tr><th>#</th><th>Resposta A</th><th>Resposta B</th><th>Semelhança</th><th>Tokens</th><th>Winnowing</th><th>Estrutura</th></tr>\n");
    for (i, p) in pares.iter().enumerate() {
        let (a, b) = (&respostas[p.a], &respostas[p.b]);
        s.push_str(&format!(
            "<tr><td><a href=\"#par-{n}\">{n}</a></td><td>{}</td><td>{}</td><td class=\"num\"><b>{}</b></td><td class=\"num\">{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td></tr>\n",
            escapar(&a.aluno),
            escapar(&b.aluno),
            pct(p.semelhanca),
            pct(p.medidas.tokens),
            pct(p.medidas.winnowing),
            p.medidas.estrutura.map(pct).unwrap_or_else(|| "sem árvore".into()),
            n = i + 1
        ));
    }
    s.push_str("</table>\n");
    for (i, p) in pares.iter().enumerate() {
        par_html(&mut s, i + 1, p, respostas);
    }
    s.push_str("</body>\n</html>\n");
    s
}

fn par_html(s: &mut String, n: usize, p: &Par, respostas: &[Resposta]) {
    let (a, b) = (&respostas[p.a], &respostas[p.b]);
    s.push_str(&format!(
        "<section class=\"par\" id=\"par-{n}\">\n<div class=\"cabeca\"><h2>{n}. {} ({}) e {} ({})</h2><span class=\"nota\">{}</span></div>\n<p class=\"medidas\">{}</p>\n",
        escapar(&a.aluno),
        escapar(&a.arquivo),
        escapar(&b.aluno),
        escapar(&b.arquivo),
        pct(p.semelhanca),
        escapar(&medidas_em_texto(&p.medidas))
    ));
    if p.trechos.is_empty() {
        s.push_str("<p>Nenhum trecho longo coincide; a semelhança vem da estrutura e das impressões espalhadas.</p>\n");
    }
    let ta: Vec<(usize, usize, usize)> = p
        .trechos
        .iter()
        .enumerate()
        .map(|(i, t)| (t.inicio_a, t.fim_a, i))
        .collect();
    let tb: Vec<(usize, usize, usize)> = p
        .trechos
        .iter()
        .enumerate()
        .map(|(i, t)| (t.inicio_b, t.fim_b, i))
        .collect();
    for (i, t) in p.trechos.iter().enumerate() {
        let (la1, la2) = linhas(&a.codigo, t.inicio_a, t.fim_a);
        let (lb1, lb2) = linhas(&b.codigo, t.inicio_b, t.fim_b);
        s.push_str(&format!(
            "<p class=\"titulo-trecho\">Trecho {} ({} tokens): {} e {}</p>\n<div class=\"lado\">\n<div><div class=\"rotulo\">{}</div><div class=\"codigo\">\n{}</div></div>\n<div><div class=\"rotulo\">{}</div><div class=\"codigo\">\n{}</div></div>\n</div>\n",
            i + 1,
            t.tokens,
            intervalo(la1, la2),
            intervalo(lb1, lb2),
            escapar(&a.aluno),
            realcar(&a.codigo, &[(t.inicio_a, t.fim_a, i)], la1, la2),
            escapar(&b.aluno),
            realcar(&b.codigo, &[(t.inicio_b, t.fim_b, i)], lb1, lb2),
        ));
    }
    let na = inicios(&a.codigo).len();
    let nb = inicios(&b.codigo).len();
    s.push_str(&format!(
        "<details>\n<summary>Códigos completos</summary>\n<div class=\"lado\">\n<div><div class=\"rotulo\">{}</div><div class=\"codigo\">\n{}</div></div>\n<div><div class=\"rotulo\">{}</div><div class=\"codigo\">\n{}</div></div>\n</div>\n</details>\n</section>\n",
        escapar(&a.arquivo),
        realcar(&a.codigo, &ta, 1, na),
        escapar(&b.arquivo),
        realcar(&b.codigo, &tb, 1, nb),
    ));
}

fn intervalo(a: usize, b: usize) -> String {
    if a == b {
        format!("linha {a}")
    } else {
        format!("linhas {a} a {b}")
    }
}

fn trecho_json(t: &Trecho, a: &Resposta, b: &Resposta) -> Json {
    let (la1, la2) = linhas(&a.codigo, t.inicio_a, t.fim_a);
    let (lb1, lb2) = linhas(&b.codigo, t.inicio_b, t.fim_b);
    Json::objeto()
        .com("tokens", t.tokens)
        .com(
            "a",
            Json::objeto()
                .com("linha_inicio", la1)
                .com("linha_fim", la2)
                .com("texto", &a.codigo[t.inicio_a..t.fim_a]),
        )
        .com(
            "b",
            Json::objeto()
                .com("linha_inicio", lb1)
                .com("linha_fim", lb2)
                .com("texto", &b.codigo[t.inicio_b..t.fim_b]),
        )
}

fn arredondar(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// O relatório em JSON (formato `gandr-similaridade-1`).
pub fn json(pares: &[Par], respostas: &[Resposta], limiar: f64, base: Option<&str>) -> String {
    let lista_respostas: Vec<Json> = respostas
        .iter()
        .map(|r| {
            Json::objeto()
                .com("aluno", &r.aluno)
                .com("arquivo", &r.arquivo)
                .com("compila", super::compila(&r.codigo))
        })
        .collect();
    let lista_pares: Vec<Json> = pares
        .iter()
        .map(|p| {
            let (a, b) = (&respostas[p.a], &respostas[p.b]);
            Json::objeto()
                .com("a", p.a)
                .com("b", p.b)
                .com("aluno_a", &a.aluno)
                .com("arquivo_a", &a.arquivo)
                .com("aluno_b", &b.aluno)
                .com("arquivo_b", &b.arquivo)
                .com("semelhanca", arredondar(p.semelhanca))
                .com("tokens", arredondar(p.medidas.tokens))
                .com("winnowing", arredondar(p.medidas.winnowing))
                .com("estrutura", p.medidas.estrutura.map(arredondar))
                .com(
                    "trechos",
                    p.trechos
                        .iter()
                        .map(|t| trecho_json(t, a, b))
                        .collect::<Vec<_>>(),
                )
        })
        .collect();
    let mut j = Json::objeto()
        .com("formato", "gandr-similaridade-1")
        .com("limite", limiar)
        .com("aviso", AVISO);
    if let Some(b) = base {
        j = j.com("base", b);
    }
    let mut t = j
        .com("respostas", lista_respostas)
        .com("pares", lista_pares)
        .escrever();
    t.push('\n');
    t
}

/// O relatório em texto, para o terminal.
pub fn texto(pares: &[Par], respostas: &[Resposta], limiar: f64) -> String {
    let mut s = format!(
        "{} acima de {} entre {}\n",
        match pares.len() {
            0 => "nenhum par".to_string(),
            1 => "1 par".to_string(),
            n => format!("{n} pares"),
        },
        pct(limiar),
        if respostas.len() == 1 {
            "1 resposta".to_string()
        } else {
            format!("{} respostas", respostas.len())
        }
    );
    for (i, p) in pares.iter().enumerate() {
        let (a, b) = (&respostas[p.a], &respostas[p.b]);
        s.push_str(&format!(
            "\n{}. {} ({}) e {} ({}): {}\n   {}\n",
            i + 1,
            a.aluno,
            a.arquivo,
            b.aluno,
            b.arquivo,
            pct(p.semelhanca),
            medidas_em_texto(&p.medidas)
        ));
        for (k, t) in p.trechos.iter().enumerate() {
            let (la1, la2) = linhas(&a.codigo, t.inicio_a, t.fim_a);
            let (lb1, lb2) = linhas(&b.codigo, t.inicio_b, t.fim_b);
            s.push_str(&format!(
                "   trecho {}: {} de {} e {} de {} ({} tokens)\n",
                k + 1,
                intervalo(la1, la2),
                a.arquivo,
                intervalo(lb1, lb2),
                b.arquivo,
                t.tokens
            ));
        }
    }
    s.push_str(&format!("\n{AVISO}\n"));
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn realce_por_linha_com_trecho_em_duas_linhas() {
        let c = "var a = 1\nvar b = a < 2\n";
        let h = realcar(c, &[(4, 15, 0)], 1, 2);
        assert!(
            h.contains(
                "<span class=\"n\">1</span><code>var <mark class=\"c0\">a = 1</mark></code>"
            ),
            "{h}"
        );
        assert!(
            h.contains("<mark class=\"c0\">var b</mark> = a &lt; 2"),
            "{h}"
        );
        assert_eq!(linhas(c, 4, 15), (1, 2));
        assert_eq!(linhas(c, 10, 13), (2, 2));
    }
}
