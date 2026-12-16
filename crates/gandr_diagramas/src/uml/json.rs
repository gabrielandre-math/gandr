//! JSON do modelo UML, escrito à mão (o crate não tem dependências).

use super::{Diagrama, Ligacao, Linha, No};
use std::fmt::Write;

pub fn texto(s: &str) -> String {
    let mut r = String::with_capacity(s.len() + 2);
    r.push('"');
    for c in s.chars() {
        match c {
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

fn numero(v: f64) -> String {
    if v.is_finite() {
        let r = (v * 10.0).round() / 10.0;
        if r.fract() == 0.0 {
            format!("{}", r as i64)
        } else {
            format!("{r}")
        }
    } else {
        "0".into()
    }
}

fn opcional(o: &Option<String>) -> String {
    o.as_deref().map_or_else(|| "null".into(), texto)
}

fn linha(l: &Linha) -> String {
    let mut s = format!("{{\"texto\":{}", texto(&l.texto));
    if l.sublinhado {
        s.push_str(",\"sublinhado\":true");
    }
    if l.italico {
        s.push_str(",\"italico\":true");
    }
    s.push('}');
    s
}

fn no(n: &No) -> String {
    let mut s = format!(
        "{{\"id\":{},\"forma\":{},\"nome\":{},\"estereotipo\":{},\"x\":{},\"y\":{},\"l\":{},\"a\":{}",
        texto(&n.id),
        texto(&n.forma),
        texto(&n.nome),
        opcional(&n.estereotipo),
        numero(n.x),
        numero(n.y),
        numero(n.l),
        numero(n.a)
    );
    s.push_str(",\"secoes\":[");
    for (i, sec) in n.secoes.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push('[');
        s.push_str(&sec.iter().map(linha).collect::<Vec<_>>().join(","));
        s.push(']');
    }
    s.push(']');
    if let Some(p) = &n.pai {
        let _ = write!(s, ",\"pai\":{}", texto(p));
    }
    if n.italico {
        s.push_str(",\"italico\":true");
    }
    if n.sublinhado {
        s.push_str(",\"sublinhado\":true");
    }
    if !n.divisoes.is_empty() {
        let d: Vec<String> = n.divisoes.iter().map(|v| numero(*v)).collect();
        let _ = write!(s, ",\"divisoes\":[{}]", d.join(","));
    }
    if !n.serie.is_empty() {
        let d: Vec<String> = n
            .serie
            .iter()
            .map(|(x, e)| format!("[{},{e}]", numero(*x)))
            .collect();
        let _ = write!(s, ",\"serie\":[{}]", d.join(","));
    }
    s.push('}');
    s
}

fn ligacao(g: &Ligacao) -> String {
    let mut s = format!(
        "{{\"id\":{},\"tipo\":{},\"de\":{},\"para\":{},\"rotulo\":{},\"multDe\":{},\"multPara\":{}",
        texto(&g.id),
        texto(&g.tipo),
        texto(&g.de),
        texto(&g.para),
        opcional(&g.rotulo),
        opcional(&g.mult_de),
        opcional(&g.mult_para)
    );
    if let Some(y) = g.y {
        let _ = write!(s, ",\"y\":{}", numero(y));
    }
    if !g.pontos.is_empty() {
        let d: Vec<String> = g
            .pontos
            .iter()
            .map(|(x, y)| format!("[{},{}]", numero(*x), numero(*y)))
            .collect();
        let _ = write!(s, ",\"pontos\":[{}]", d.join(","));
    }
    if !g.mensagens.is_empty() {
        let d: Vec<String> = g
            .mensagens
            .iter()
            .map(|m| format!("{{\"texto\":{},\"ida\":{}}}", texto(&m.texto), m.ida))
            .collect();
        let _ = write!(s, ",\"mensagens\":[{}]", d.join(","));
    }
    s.push('}');
    s
}

pub fn diagrama(d: &Diagrama) -> String {
    let nos: Vec<String> = d.nos.iter().map(no).collect();
    let ligacoes: Vec<String> = d.ligacoes.iter().map(ligacao).collect();
    let avisos: Vec<String> = d.avisos.iter().map(|a| texto(a)).collect();
    format!(
        "{{\"formato\":\"gandr-uml\",\"versao\":1,\"tipo\":{},\"titulo\":{},\"origem\":{},\"nos\":[{}],\"ligacoes\":[{}],\"avisos\":[{}]}}",
        texto(d.tipo.id()),
        texto(&d.titulo),
        texto(d.origem.id()),
        nos.join(","),
        ligacoes.join(","),
        avisos.join(",")
    )
}
