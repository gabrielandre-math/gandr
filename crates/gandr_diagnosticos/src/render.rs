use crate::{Diagnostico, Fonte, Severidade, Span};
use std::fmt::Write;

/// Como desenhar: com ou sem cores ANSI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estilo {
    Simples,
    Colorido,
}

struct Cores {
    negrito: &'static str,
    vermelho: &'static str,
    amarelo: &'static str,
    ciano: &'static str,
    azul: &'static str,
    verde: &'static str,
    fim: &'static str,
}

const SEM_COR: Cores = Cores {
    negrito: "",
    vermelho: "",
    amarelo: "",
    ciano: "",
    azul: "",
    verde: "",
    fim: "",
};
const COM_COR: Cores = Cores {
    negrito: "\x1b[1m",
    vermelho: "\x1b[1;31m",
    amarelo: "\x1b[1;33m",
    ciano: "\x1b[1;36m",
    azul: "\x1b[1;34m",
    verde: "\x1b[1;32m",
    fim: "\x1b[0m",
};

/// Desenha o diagnóstico no formato de terminal:
///
/// ```text
/// erro[E2001]: a operação `+` não aceita `texto` e `inteiro`
///   --> exemplo.gandr:3:9
///    |
///  3 | escreva("Total: " + total)
///    |         ^^^^^^^^^^^^^^^^^ `texto` + `inteiro`
///    |
///    = explicação: ...
///    = sugestão: ...
///    = saiba mais: gandr explicar E2001
/// ```
pub fn renderizar_terminal(d: &Diagnostico, fonte: &Fonte, estilo: Estilo) -> String {
    let c = if estilo == Estilo::Colorido {
        &COM_COR
    } else {
        &SEM_COR
    };
    let cor_sev = match d.severidade {
        Severidade::Erro => c.vermelho,
        Severidade::Aviso => c.amarelo,
        Severidade::Dica => c.verde,
    };
    let mut s = String::new();
    let _ = writeln!(
        s,
        "{cor_sev}{}[{}]{}{}: {}{}",
        d.severidade.nome(),
        d.codigo,
        c.fim,
        c.negrito,
        d.mensagem,
        c.fim
    );

    // Linhas envolvidas, em ordem.
    let mut linhas: Vec<usize> = d
        .rotulos
        .iter()
        .map(|r| fonte.posicao(r.span.inicio).linha)
        .collect();
    linhas.sort_unstable();
    linhas.dedup();
    let largura = linhas.last().map(|l| l.to_string().len()).unwrap_or(1);
    let margem = " ".repeat(largura);

    if let Some(span) = d.span_principal() {
        let p = fonte.posicao(span.inicio);
        let _ = writeln!(
            s,
            "{margem}{}-->{} {}:{}:{}",
            c.azul, c.fim, fonte.nome, p.linha, p.coluna
        );
        let _ = writeln!(s, "{margem} {}|{}", c.azul, c.fim);
        let mut anterior: Option<usize> = None;
        for &linha in &linhas {
            if let Some(a) = anterior {
                if linha > a + 1 {
                    let _ = writeln!(s, "{}...{}", c.azul, c.fim);
                }
            }
            anterior = Some(linha);
            let texto = fonte.linha(linha);
            let _ = writeln!(s, "{}{:>largura$} |{} {}", c.azul, linha, c.fim, texto);
            // Rótulos desta linha, da esquerda para a direita. Todas as marcas numa linha;
            // a mensagem do último vai ao lado, as outras descem com uma barra, como no rustc.
            let mut daqui: Vec<_> = d
                .rotulos
                .iter()
                .filter(|r| fonte.posicao(r.span.inicio).linha == linha)
                .collect();
            daqui.sort_by_key(|r| r.span.inicio);
            let mut marcas_linha = String::new();
            let mut colunas_ini = Vec::new();
            let mut cursor = 1usize;
            for r in &daqui {
                let ini = fonte.posicao(r.span.inicio);
                let fim = fonte.posicao(r.span.fim.max(r.span.inicio));
                let colunas = if fim.linha == ini.linha {
                    fim.coluna.saturating_sub(ini.coluna).max(1)
                } else {
                    (texto.chars().count() + 1)
                        .saturating_sub(ini.coluna)
                        .max(1)
                };
                let col = ini.coluna.max(cursor);
                let (marca, cor) = if r.principal {
                    ('^', cor_sev)
                } else {
                    ('-', c.ciano)
                };
                marcas_linha.push_str(&" ".repeat(col - cursor));
                marcas_linha.push_str(cor);
                marcas_linha.extend(std::iter::repeat_n(marca, colunas));
                marcas_linha.push_str(c.fim);
                cursor = col + colunas;
                colunas_ini.push((col, if r.principal { cor_sev } else { c.ciano }));
            }
            let ultimo = daqui.len().saturating_sub(1);
            match daqui.last() {
                Some(r) if !r.mensagem.is_empty() => {
                    let cor = colunas_ini[ultimo].1;
                    let _ = writeln!(
                        s,
                        "{margem} {}|{} {marcas_linha} {cor}{}{}",
                        c.azul, c.fim, r.mensagem, c.fim
                    );
                }
                Some(_) => {
                    let _ = writeln!(s, "{margem} {}|{} {marcas_linha}", c.azul, c.fim);
                }
                None => {}
            }
            let barras = |ate: usize, com_ultima: bool| -> String {
                let mut t = String::new();
                let mut cur = 1usize;
                for (i, (col, cor)) in colunas_ini.iter().enumerate().take(ate + 1) {
                    if i == ate && !com_ultima {
                        break;
                    }
                    t.push_str(&" ".repeat(col.saturating_sub(cur)));
                    t.push_str(cor);
                    t.push('|');
                    t.push_str(c.fim);
                    cur = col + 1;
                }
                t
            };
            for k in (0..ultimo).rev() {
                let r = daqui[k];
                if r.mensagem.is_empty() {
                    continue;
                }
                let (col, cor) = colunas_ini[k];
                let _ = writeln!(s, "{margem} {}|{} {}", c.azul, c.fim, barras(k, true));
                let antes = barras(k, false);
                let largura_antes = if k == 0 { 0 } else { colunas_ini[k - 1].0 };
                let pad = " ".repeat(col.saturating_sub(largura_antes + 1));
                let _ = writeln!(
                    s,
                    "{margem} {}|{} {antes}{pad}{cor}{}{}",
                    c.azul, c.fim, r.mensagem, c.fim
                );
            }
        }
        let _ = writeln!(s, "{margem} {}|{}", c.azul, c.fim);
    }

    if !d.pilha.is_empty() {
        let _ = writeln!(
            s,
            "{margem} {}={} pilha de chamadas (a mais recente primeiro):",
            c.azul, c.fim
        );
        let total = d.pilha.len();
        let mostrar: Vec<_> = if total > 12 {
            d.pilha
                .iter()
                .take(8)
                .chain(d.pilha.iter().skip(total - 3))
                .collect()
        } else {
            d.pilha.iter().collect()
        };
        for (i, q) in mostrar.iter().enumerate() {
            if total > 12 && i == 8 {
                let _ = writeln!(
                    s,
                    "{margem}     ... mais {} chamadas iguais ou parecidas ...",
                    total - 11
                );
            }
            // quadro de outro arquivo do projeto: a posição já vem no texto
            if q.span == Span::default() && q.funcao.ends_with(')') {
                let _ = writeln!(s, "{margem}     em {}", q.funcao);
                continue;
            }
            let p = fonte.posicao(q.span.inicio);
            let _ = writeln!(
                s,
                "{margem}     em {} ({}:{}:{})",
                q.funcao, fonte.nome, p.linha, p.coluna
            );
        }
    }
    if let Some(e) = &d.explicacao {
        let _ = writeln!(
            s,
            "{margem} {}={} {}explicação:{} {}",
            c.azul, c.fim, c.negrito, c.fim, e
        );
    }
    for n in &d.notas {
        let _ = writeln!(
            s,
            "{margem} {}={} {}nota:{} {}",
            c.azul, c.fim, c.negrito, c.fim, n
        );
    }
    if let Some(sug) = &d.sugestao {
        let _ = writeln!(
            s,
            "{margem} {}={} {}sugestão:{} {}",
            c.azul, c.fim, c.negrito, c.fim, sug
        );
    }
    if crate::catalogo::explicacao_longa(d.codigo).is_some() {
        let _ = writeln!(
            s,
            "{margem} {}={} saiba mais: gandr explicar {}",
            c.azul, c.fim, d.codigo
        );
    }
    s
}

fn json_texto(s: &str) -> String {
    let mut r = String::with_capacity(s.len() + 2);
    r.push('"');
    for ch in s.chars() {
        match ch {
            '"' => r.push_str("\\\""),
            '\\' => r.push_str("\\\\"),
            '\n' => r.push_str("\\n"),
            '\r' => r.push_str("\\r"),
            '\t' => r.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(r, "\\u{:04x}", c as u32);
            }
            c => r.push(c),
        }
    }
    r.push('"');
    r
}

fn json_opcional(v: &Option<String>) -> String {
    match v {
        Some(t) => json_texto(t),
        None => "null".into(),
    }
}

/// Lista de diagnósticos em JSON, para editores, corretor automático e CI.
pub fn renderizar_json(diags: &[Diagnostico], fonte: &Fonte) -> String {
    let mut s = String::from("[");
    for (i, d) in diags.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        let rotulos: Vec<String> = d
            .rotulos
            .iter()
            .map(|r| {
                let a = fonte.posicao(r.span.inicio);
                let b = fonte.posicao(r.span.fim);
                format!(
                    "{{\"inicio\":{{\"linha\":{},\"coluna\":{}}},\"fim\":{{\"linha\":{},\"coluna\":{}}},\"mensagem\":{},\"principal\":{}}}",
                    a.linha,
                    a.coluna,
                    b.linha,
                    b.coluna,
                    json_texto(&r.mensagem),
                    r.principal
                )
            })
            .collect();
        let notas: Vec<String> = d.notas.iter().map(|n| json_texto(n)).collect();
        let _ = write!(
            s,
            "{{\"codigo\":{},\"severidade\":{},\"mensagem\":{},\"arquivo\":{},\"rotulos\":[{}],\"explicacao\":{},\"sugestao\":{},\"notas\":[{}]}}",
            json_texto(d.codigo),
            json_texto(d.severidade.nome()),
            json_texto(&d.mensagem),
            json_texto(&fonte.nome),
            rotulos.join(","),
            json_opcional(&d.explicacao),
            json_opcional(&d.sugestao),
            notas.join(",")
        );
    }
    s.push(']');
    s
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::{Diagnostico, Span};

    #[test]
    fn desenha_formato_esperado() {
        let fonte = Fonte::new(
            "exemplo.gandr",
            "var total = 3;\nescreva(\"Total: \" + total);\n",
        );
        let ini = fonte.texto.find("\"Total").unwrap();
        let fim = fonte.texto.find("total)").unwrap() + 5;
        let d = Diagnostico::erro("E2001", "a operação `+` não aceita `texto` e `inteiro`")
            .em(Span::new(ini, fim), "`texto` + `inteiro`")
            .sugerindo("use interpolação: \"Total: ${total}\"");
        let saida = renderizar_terminal(&d, &fonte, Estilo::Simples);
        let esperado = "\
erro[E2001]: a operação `+` não aceita `texto` e `inteiro`
 --> exemplo.gandr:2:9
  |
2 | escreva(\"Total: \" + total);
  |         ^^^^^^^^^^^^^^^^^ `texto` + `inteiro`
  |
  = sugestão: use interpolação: \"Total: ${total}\"
  = saiba mais: gandr explicar E2001
";
        assert_eq!(saida, esperado);
    }

    #[test]
    fn json_escapa_aspas() {
        let fonte = Fonte::new("a.gandr", "x");
        let d = Diagnostico::erro("E2101", "nome \"x\"").em(Span::new(0, 1), "aqui");
        let j = renderizar_json(&[d], &fonte);
        assert!(j.contains("\\\"x\\\""));
        assert!(j.starts_with("[{\"codigo\":\"E2101\""));
    }
}
