//! Leitura e escrita de JSON, CSV, YAML simples e TOML (módulo `formatos`).
//! Tudo passa por uma árvore intermediária: os valores do Gandr viram `Arv`
//! para escrever, e o texto lido vira `Arv` antes de virar valor.

use crate::{arg, int, texto, v_texto};
use gandr_vm::{exibir_real, Chave, Dic, ErroExec, FnNativa, Resultado, Valor};
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Arv {
    Nulo,
    Logico(bool),
    Inteiro(i64),
    Real(f64),
    Texto(String),
    Lista(Vec<Arv>),
    Mapa(Vec<(String, Arv)>),
}

// ----- valores <-> árvore -----------------------------------------------------------

fn chave_texto(k: &Valor) -> String {
    match k {
        Valor::Texto(t) => t.to_string(),
        k => k.exibir(&[]),
    }
}

pub(crate) fn de_valor(v: &Valor) -> Arv {
    match v {
        Valor::Nulo | Valor::Ausente => Arv::Nulo,
        Valor::Logico(b) => Arv::Logico(*b),
        Valor::Inteiro(n) => Arv::Inteiro(*n),
        Valor::Real(r) if r.is_finite() => Arv::Real(*r),
        Valor::Real(_) => Arv::Nulo,
        Valor::Texto(t) => Arv::Texto(t.to_string()),
        Valor::Caractere(c) => Arv::Texto(c.to_string()),
        Valor::Vetor(x) => Arv::Lista(x.borrow().iter().map(de_valor).collect()),
        Valor::Tupla(t) => Arv::Lista(t.iter().map(de_valor).collect()),
        Valor::Conjunto(d) => Arv::Lista(
            d.borrow()
                .entradas
                .iter()
                .map(|(k, _)| de_valor(k))
                .collect(),
        ),
        Valor::Dicionario(d) => Arv::Mapa(
            d.borrow()
                .entradas
                .iter()
                .map(|(k, x)| (chave_texto(k), de_valor(x)))
                .collect(),
        ),
        Valor::Objeto(o) => {
            let nomes = o.nomes_campos();
            if o.classe.tipo == 3 && nomes.is_empty() {
                if let Some(i) = o.variante {
                    return Arv::Texto(o.classe.variantes[i as usize].0.to_string());
                }
            }
            let campos = o.campos.borrow().clone();
            Arv::Mapa(
                nomes
                    .iter()
                    .zip(campos.iter())
                    .map(|(n, x)| (n.to_string(), de_valor(x)))
                    .collect(),
            )
        }
        Valor::Celula(c) => de_valor(&c.borrow()),
        v => Arv::Texto(v.exibir(&[])),
    }
}

pub(crate) fn para_valor(a: Arv) -> Valor {
    match a {
        Arv::Nulo => Valor::Nulo,
        Arv::Logico(b) => Valor::Logico(b),
        Arv::Inteiro(n) => Valor::Inteiro(n),
        Arv::Real(r) => Valor::Real(r),
        Arv::Texto(t) => v_texto(t),
        Arv::Lista(l) => Valor::vetor(l.into_iter().map(para_valor).collect()),
        Arv::Mapa(m) => {
            let mut d = Dic::default();
            for (k, x) in m {
                let k = v_texto(k);
                d.inserir(Chave::de(&k).unwrap(), k, para_valor(x));
            }
            Valor::Dicionario(Rc::new(RefCell::new(d)))
        }
    }
}

fn erro_formato(formato: &str, linha: usize, msg: impl std::fmt::Display) -> ErroExec {
    ErroExec::novo(
        "E3072",
        format!("{formato} mal formatado na linha {linha}: {msg}"),
    )
    .sugerindo(format!("confira o texto {formato} perto da linha {linha}"))
}

// ----- JSON ------------------------------------------------------------------------

fn texto_json(t: &str, s: &mut String) {
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\t' => s.push_str("\\t"),
            '\r' => s.push_str("\\r"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s.push('"');
}

fn real_texto(r: f64) -> String {
    let s = exibir_real(r);
    if s.contains(['.', 'e', 'E']) {
        s
    } else {
        format!("{s}.0")
    }
}

/// Escreve JSON; com `recuo`, uma entrada por linha.
pub(crate) fn escrever_json(a: &Arv, recuo: Option<usize>, nivel: usize, s: &mut String) {
    let quebra = |s: &mut String, n: usize| {
        if let Some(r) = recuo {
            s.push('\n');
            s.push_str(&" ".repeat(r * n));
        }
    };
    let sep = if recuo.is_some() { "," } else { ", " };
    match a {
        Arv::Nulo => s.push_str("null"),
        Arv::Logico(b) => s.push_str(if *b { "true" } else { "false" }),
        Arv::Inteiro(n) => s.push_str(&n.to_string()),
        Arv::Real(r) => s.push_str(&exibir_real(*r)),
        Arv::Texto(t) => texto_json(t, s),
        Arv::Lista(l) if l.is_empty() => s.push_str("[]"),
        Arv::Mapa(m) if m.is_empty() => s.push_str("{}"),
        Arv::Lista(l) => {
            s.push('[');
            for (i, x) in l.iter().enumerate() {
                if i > 0 {
                    s.push_str(sep);
                }
                quebra(s, nivel + 1);
                escrever_json(x, recuo, nivel + 1, s);
            }
            quebra(s, nivel);
            s.push(']');
        }
        Arv::Mapa(m) => {
            s.push('{');
            for (i, (k, x)) in m.iter().enumerate() {
                if i > 0 {
                    s.push_str(sep);
                }
                quebra(s, nivel + 1);
                texto_json(k, s);
                s.push_str(": ");
                escrever_json(x, recuo, nivel + 1, s);
            }
            quebra(s, nivel);
            s.push('}');
        }
    }
}

struct LeitorJson<'a> {
    c: Vec<char>,
    i: usize,
    _t: &'a str,
}

impl LeitorJson<'_> {
    fn linha(&self) -> usize {
        self.c[..self.i.min(self.c.len())]
            .iter()
            .filter(|c| **c == '\n')
            .count()
            + 1
    }

    fn erro(&self, msg: impl std::fmt::Display) -> ErroExec {
        erro_formato("JSON", self.linha(), msg)
    }

    fn espacos(&mut self) {
        while self.i < self.c.len() && self.c[self.i].is_whitespace() {
            self.i += 1;
        }
    }

    fn espera(&mut self, ch: char) -> Resultado<()> {
        self.espacos();
        if self.c.get(self.i) == Some(&ch) {
            self.i += 1;
            Ok(())
        } else {
            Err(self.erro(format!("esperava '{ch}'{}", self.achou())))
        }
    }

    fn achou(&self) -> String {
        match self.c.get(self.i) {
            Some(c) => format!(", mas achou '{c}'"),
            None => ", mas o texto acabou".into(),
        }
    }

    fn valor(&mut self, prof: usize) -> Resultado<Arv> {
        if prof > 500 {
            return Err(self.erro("aninhamento fundo demais"));
        }
        self.espacos();
        match self.c.get(self.i) {
            Some('{') => {
                self.i += 1;
                let mut m: Vec<(String, Arv)> = Vec::new();
                self.espacos();
                if self.c.get(self.i) == Some(&'}') {
                    self.i += 1;
                    return Ok(Arv::Mapa(m));
                }
                loop {
                    self.espacos();
                    if self.c.get(self.i) != Some(&'"') {
                        return Err(self.erro(format!(
                            "as chaves de um objeto JSON ficam entre aspas{}",
                            self.achou()
                        )));
                    }
                    let k = self.texto()?;
                    self.espera(':')?;
                    let v = self.valor(prof + 1)?;
                    match m.iter_mut().find(|(c, _)| *c == k) {
                        Some(e) => e.1 = v,
                        None => m.push((k, v)),
                    }
                    self.espacos();
                    match self.c.get(self.i) {
                        Some(',') => self.i += 1,
                        Some('}') => {
                            self.i += 1;
                            return Ok(Arv::Mapa(m));
                        }
                        _ => return Err(self.erro(format!("esperava ',' ou '}}'{}", self.achou()))),
                    }
                }
            }
            Some('[') => {
                self.i += 1;
                let mut l = Vec::new();
                self.espacos();
                if self.c.get(self.i) == Some(&']') {
                    self.i += 1;
                    return Ok(Arv::Lista(l));
                }
                loop {
                    l.push(self.valor(prof + 1)?);
                    self.espacos();
                    match self.c.get(self.i) {
                        Some(',') => self.i += 1,
                        Some(']') => {
                            self.i += 1;
                            return Ok(Arv::Lista(l));
                        }
                        _ => return Err(self.erro(format!("esperava ',' ou ']'{}", self.achou()))),
                    }
                }
            }
            Some('"') => Ok(Arv::Texto(self.texto()?)),
            Some(c) if *c == '-' || c.is_ascii_digit() => self.numero(),
            Some(_) => {
                for (p, v) in [
                    ("true", Arv::Logico(true)),
                    ("false", Arv::Logico(false)),
                    ("null", Arv::Nulo),
                ] {
                    let fim = self.i + p.len();
                    if fim <= self.c.len() && self.c[self.i..fim].iter().copied().eq(p.chars()) {
                        self.i = fim;
                        return Ok(v);
                    }
                }
                Err(self.erro(format!("valor inesperado{}", self.achou())))
            }
            None => Err(self.erro("esperava um valor, mas o texto acabou")),
        }
    }

    fn texto(&mut self) -> Resultado<String> {
        self.i += 1;
        let mut s = String::new();
        loop {
            match self.c.get(self.i).copied() {
                None => return Err(self.erro("texto sem as aspas de fechamento")),
                Some('"') => {
                    self.i += 1;
                    return Ok(s);
                }
                Some('\\') => {
                    self.i += 1;
                    let e = self.c.get(self.i).copied();
                    self.i += 1;
                    match e {
                        Some('n') => s.push('\n'),
                        Some('t') => s.push('\t'),
                        Some('r') => s.push('\r'),
                        Some('b') => s.push('\u{8}'),
                        Some('f') => s.push('\u{c}'),
                        Some('u') => {
                            let mut cod = self.hex4()?;
                            if (0xD800..0xDC00).contains(&cod)
                                && self.c.get(self.i) == Some(&'\\')
                                && self.c.get(self.i + 1) == Some(&'u')
                            {
                                self.i += 2;
                                let baixo = self.hex4()?;
                                cod = 0x10000
                                    + ((cod - 0xD800) << 10)
                                    + (baixo.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            s.push(char::from_u32(cod).unwrap_or('\u{FFFD}'));
                        }
                        Some(c @ ('"' | '\\' | '/')) => s.push(c),
                        _ => return Err(self.erro("escape inválido dentro do texto")),
                    }
                }
                Some(c) => {
                    s.push(c);
                    self.i += 1;
                }
            }
        }
    }

    fn hex4(&mut self) -> Resultado<u32> {
        let fim = self.i + 4;
        if fim > self.c.len() {
            return Err(self.erro("\\u precisa de 4 dígitos hexadecimais"));
        }
        let h: String = self.c[self.i..fim].iter().collect();
        self.i = fim;
        u32::from_str_radix(&h, 16).map_err(|_| self.erro("\\u precisa de 4 dígitos hexadecimais"))
    }

    fn numero(&mut self) -> Resultado<Arv> {
        let ini = self.i;
        while self.i < self.c.len()
            && (self.c[self.i].is_ascii_digit() || "+-.eE".contains(self.c[self.i]))
        {
            self.i += 1;
        }
        let s: String = self.c[ini..self.i].iter().collect();
        numero_de(&s).ok_or_else(|| self.erro(format!("número inválido: {s}")))
    }
}

pub(crate) fn numero_de(s: &str) -> Option<Arv> {
    if !s.contains(['.', 'e', 'E']) {
        if let Ok(n) = s.parse::<i64>() {
            return Some(Arv::Inteiro(n));
        }
    }
    s.parse::<f64>()
        .ok()
        .filter(|r| r.is_finite())
        .map(Arv::Real)
}

pub(crate) fn ler_json(t: &str) -> Resultado<Arv> {
    let mut l = LeitorJson {
        c: t.chars().collect(),
        i: 0,
        _t: t,
    };
    let v = l.valor(0)?;
    l.espacos();
    if l.i < l.c.len() {
        return Err(l.erro(format!("sobrou texto depois do valor{}", l.achou())));
    }
    Ok(v)
}

// ----- CSV -------------------------------------------------------------------------

pub(crate) fn celula_csv(a: &Arv, sep: char) -> String {
    let s = match a {
        Arv::Nulo => String::new(),
        Arv::Logico(b) => if *b { "verdadeiro" } else { "falso" }.into(),
        Arv::Inteiro(n) => n.to_string(),
        Arv::Real(r) => exibir_real(*r),
        Arv::Texto(t) => t.clone(),
        outro => {
            let mut s = String::new();
            escrever_json(outro, None, 0, &mut s);
            s
        }
    };
    if s.contains([sep, '"', '\n', '\r']) || s.starts_with(' ') || s.ends_with(' ') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

fn escrever_csv(a: &Arv, sep: char) -> Result<String, String> {
    let Arv::Lista(linhas) = a else {
        return Err("csv recebe um vetor de linhas (vetores ou dicionários)".into());
    };
    let mut s = String::new();
    let linha = |s: &mut String, cel: Vec<String>| {
        s.push_str(&cel.join(&sep.to_string()));
        s.push('\n');
    };
    if let Some(Arv::Mapa(primeira)) = linhas.first() {
        let cab: Vec<String> = primeira.iter().map(|(k, _)| k.clone()).collect();
        linha(
            &mut s,
            cab.iter()
                .map(|k| celula_csv(&Arv::Texto(k.clone()), sep))
                .collect(),
        );
        for (i, l) in linhas.iter().enumerate() {
            let Arv::Mapa(m) = l else {
                return Err(format!("a linha {i} não é um dicionário como a primeira"));
            };
            linha(
                &mut s,
                cab.iter()
                    .map(|k| {
                        celula_csv(
                            m.iter().find(|(c, _)| c == k).map_or(&Arv::Nulo, |e| &e.1),
                            sep,
                        )
                    })
                    .collect(),
            );
        }
    } else {
        for (i, l) in linhas.iter().enumerate() {
            match l {
                Arv::Lista(c) => linha(&mut s, c.iter().map(|x| celula_csv(x, sep)).collect()),
                _ => return Err(format!("a linha {i} não é um vetor")),
            }
        }
    }
    Ok(s)
}

pub(crate) fn ler_csv(t: &str, sep: char) -> Resultado<Vec<Vec<String>>> {
    let mut linhas = Vec::new();
    let mut linha = Vec::new();
    let mut cel = String::new();
    let mut aspas = false;
    let mut n_linha = 1;
    let mut cs = t.chars().peekable();
    let mut alguma = false;
    while let Some(c) = cs.next() {
        alguma = true;
        if aspas {
            match c {
                '"' if cs.peek() == Some(&'"') => {
                    cs.next();
                    cel.push('"');
                }
                '"' => aspas = false,
                '\n' => {
                    n_linha += 1;
                    cel.push(c);
                }
                c => cel.push(c),
            }
            continue;
        }
        match c {
            '"' if cel.is_empty() => aspas = true,
            '\r' if cs.peek() == Some(&'\n') => {}
            '\n' | '\r' => {
                linha.push(std::mem::take(&mut cel));
                linhas.push(std::mem::take(&mut linha));
                n_linha += 1;
                alguma = false;
            }
            c if c == sep => linha.push(std::mem::take(&mut cel)),
            c => cel.push(c),
        }
    }
    if aspas {
        return Err(erro_formato("CSV", n_linha, "aspas abertas e não fechadas"));
    }
    if alguma {
        linha.push(cel);
        linhas.push(linha);
    }
    Ok(linhas)
}

/// Converte a célula lida: números viram números, o resto continua texto.
fn celula_lida(s: String, converter: bool) -> Valor {
    if converter {
        match numero_de(s.trim()) {
            Some(Arv::Inteiro(n)) => return Valor::Inteiro(n),
            Some(Arv::Real(r)) => return Valor::Real(r),
            _ => {}
        }
    }
    v_texto(s)
}

// ----- YAML (subconjunto) ----------------------------------------------------------

fn precisa_aspas_yaml(t: &str) -> bool {
    t.is_empty()
        || t.trim() != t
        || t.contains(": ")
        || t.contains(" #")
        || t.ends_with(':')
        || t.starts_with([
            '-', '[', ']', '{', '}', '#', '&', '*', '!', '|', '>', '\'', '"', '%', '@', '`', '?',
            ',',
        ])
        || t.contains('\n')
        || matches!(
            escalar_yaml(t),
            Arv::Logico(_) | Arv::Nulo | Arv::Inteiro(_) | Arv::Real(_)
        )
}

fn escalar_texto(a: &Arv, aspas_se_preciso: bool) -> String {
    match a {
        Arv::Nulo => "null".into(),
        Arv::Logico(b) => if *b { "true" } else { "false" }.into(),
        Arv::Inteiro(n) => n.to_string(),
        Arv::Real(r) => real_texto(*r),
        Arv::Texto(t) if aspas_se_preciso && precisa_aspas_yaml(t) => {
            let mut s = String::new();
            texto_json(t, &mut s);
            s
        }
        Arv::Texto(t) => t.clone(),
        _ => unreachable!(),
    }
}

fn escrever_yaml(a: &Arv, nivel: usize, s: &mut String) {
    let ind = "  ".repeat(nivel);
    match a {
        Arv::Lista(l) if l.is_empty() => s.push_str(" []\n"),
        Arv::Mapa(m) if m.is_empty() => s.push_str(" {}\n"),
        Arv::Lista(l) => {
            if !s.is_empty() && !s.ends_with('\n') {
                s.push('\n');
            }
            for x in l {
                s.push_str(&ind);
                s.push('-');
                match x {
                    Arv::Mapa(m) if !m.is_empty() => {
                        // primeira chave na mesma linha do traço
                        let mut sub = String::new();
                        escrever_yaml(x, nivel + 1, &mut sub);
                        s.push(' ');
                        s.push_str(sub.trim_start());
                    }
                    _ => escrever_yaml(x, nivel + 1, s),
                }
            }
        }
        Arv::Mapa(m) => {
            if !s.is_empty() && !s.ends_with('\n') {
                s.push('\n');
            }
            for (k, x) in m {
                s.push_str(&ind);
                s.push_str(&escalar_texto(&Arv::Texto(k.clone()), true));
                s.push(':');
                escrever_yaml(x, nivel + 1, s);
            }
        }
        escalar => {
            s.push(' ');
            s.push_str(&escalar_texto(escalar, true));
            s.push('\n');
        }
    }
}

fn escalar_yaml(t: &str) -> Arv {
    let t = t.trim();
    match t {
        "" | "~" | "null" | "Null" | "NULL" | "nulo" => return Arv::Nulo,
        "true" | "True" | "TRUE" | "verdadeiro" | "sim" => return Arv::Logico(true),
        "false" | "False" | "FALSE" | "falso" | "não" => return Arv::Logico(false),
        _ => {}
    }
    if t.starts_with('"') && t.ends_with('"') && t.len() >= 2 {
        if let Ok(Arv::Texto(s)) = ler_json(t) {
            return Arv::Texto(s);
        }
    }
    if t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2 {
        return Arv::Texto(t[1..t.len() - 1].replace("''", "'"));
    }
    numero_de(&t.replace('_', ""))
        .filter(|_| !t.starts_with('_'))
        .unwrap_or_else(|| Arv::Texto(t.to_string()))
}

/// Tira um comentário `#` que não está dentro de aspas.
fn sem_comentario(l: &str) -> &str {
    let mut aspas: Option<char> = None;
    let mut ant = ' ';
    for (i, c) in l.char_indices() {
        match aspas {
            Some(q) if c == q => aspas = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => aspas = Some(c),
            None if c == '#' && (i == 0 || ant.is_whitespace()) => return &l[..i],
            None => {}
        }
        ant = c;
    }
    l
}

/// Divide "chave: valor" (a chave pode estar entre aspas).
fn chave_valor(t: &str) -> Option<(String, &str)> {
    if t.starts_with('"') || t.starts_with('\'') {
        let q = t.chars().next().unwrap();
        let fim = t[1..].find(q)? + 1;
        let resto = t[fim + 1..].trim_start();
        let resto = resto.strip_prefix(':')?;
        let Arv::Texto(k) = escalar_yaml(&t[..=fim]) else {
            return None;
        };
        return Some((k, resto));
    }
    let i = t
        .find(": ")
        .or_else(|| t.ends_with(':').then(|| t.len() - 1))?;
    Some((t[..i].trim().to_string(), &t[i + 1..]))
}

struct LeitorYaml {
    /// (número da linha, recuo, conteúdo sem recuo)
    linhas: Vec<(usize, usize, String)>,
    i: usize,
}

impl LeitorYaml {
    fn erro(&self, msg: impl std::fmt::Display) -> ErroExec {
        let n = self
            .linhas
            .get(self.i)
            .or(self.linhas.last())
            .map_or(1, |l| l.0);
        erro_formato("YAML", n, msg)
    }

    fn bloco(&mut self, recuo: usize) -> Resultado<Arv> {
        let Some((_, r, t)) = self.linhas.get(self.i).cloned() else {
            return Ok(Arv::Nulo);
        };
        if r < recuo {
            return Ok(Arv::Nulo);
        }
        if t == "-" || t.starts_with("- ") {
            self.lista(r)
        } else if chave_valor(&t).is_some() {
            self.mapa(r)
        } else {
            self.i += 1;
            Ok(self.fluxo(&t)?)
        }
    }

    /// Valores em linha: `[a, b]`, `{a: 1}` ou um escalar.
    fn fluxo(&self, t: &str) -> Resultado<Arv> {
        let t = t.trim();
        if t.starts_with('[') || t.starts_with('{') {
            // o JSON é um caso particular; aceitamos também textos sem aspas
            if let Ok(a) = ler_json(t) {
                return Ok(a);
            }
            let dentro = &t[1..t.len().saturating_sub(1)];
            if t.starts_with('[') && t.ends_with(']') {
                return Ok(Arv::Lista(
                    dividir_fluxo(dentro)
                        .iter()
                        .filter(|x| !x.trim().is_empty())
                        .map(|x| escalar_yaml(x))
                        .collect(),
                ));
            }
            if t.ends_with('}') {
                let mut m = Vec::new();
                for p in dividir_fluxo(dentro) {
                    if p.trim().is_empty() {
                        continue;
                    }
                    let (k, v) = p
                        .split_once(':')
                        .ok_or_else(|| self.erro(format!("esperava `chave: valor` em {p:?}")))?;
                    m.push((k.trim().trim_matches('"').to_string(), escalar_yaml(v)));
                }
                return Ok(Arv::Mapa(m));
            }
            return Err(self.erro("colchete ou chave sem fechamento"));
        }
        Ok(escalar_yaml(t))
    }

    fn lista(&mut self, recuo: usize) -> Resultado<Arv> {
        let mut l = Vec::new();
        while let Some((_, r, t)) = self.linhas.get(self.i).cloned() {
            if r < recuo {
                break;
            }
            if r > recuo {
                return Err(self.erro("recuo inesperado"));
            }
            if !(t == "-" || t.starts_with("- ")) {
                break;
            }
            let resto = t[1..].trim_start();
            if resto.is_empty() {
                self.i += 1;
                l.push(self.bloco(recuo + 1)?);
            } else {
                // "- chave: valor" abre um dicionário recuado depois do traço
                let novo = r + (t.len() - resto.len());
                self.linhas[self.i] = (self.linhas[self.i].0, novo, resto.to_string());
                l.push(self.bloco(novo)?);
            }
        }
        Ok(Arv::Lista(l))
    }

    fn mapa(&mut self, recuo: usize) -> Resultado<Arv> {
        let mut m: Vec<(String, Arv)> = Vec::new();
        while let Some((_, r, t)) = self.linhas.get(self.i).cloned() {
            if r < recuo {
                break;
            }
            if r > recuo {
                return Err(self.erro("recuo inesperado"));
            }
            let Some((k, v)) = chave_valor(&t) else {
                return Err(self.erro(format!("esperava `chave: valor`, mas achou {t:?}")));
            };
            self.i += 1;
            let v = v.trim();
            let x = if v.is_empty() {
                match self.linhas.get(self.i) {
                    Some((_, r2, t2))
                        if *r2 > recuo || (*r2 == recuo && (t2 == "-" || t2.starts_with("- "))) =>
                    {
                        let r2 = *r2;
                        self.bloco(r2)?
                    }
                    _ => Arv::Nulo,
                }
            } else if v == "|" || v == ">" {
                self.texto_em_bloco(recuo, v == ">")
            } else {
                self.fluxo(v)?
            };
            match m.iter_mut().find(|(c, _)| *c == k) {
                Some(e) => e.1 = x,
                None => m.push((k, x)),
            }
        }
        Ok(Arv::Mapa(m))
    }

    fn texto_em_bloco(&mut self, recuo: usize, dobrar: bool) -> Arv {
        let mut partes = Vec::new();
        while let Some((_, r, t)) = self.linhas.get(self.i) {
            if *r <= recuo {
                break;
            }
            partes.push(t.clone());
            self.i += 1;
        }
        let mut s = partes.join(if dobrar { " " } else { "\n" });
        s.push('\n');
        Arv::Texto(s)
    }
}

fn dividir_fluxo(t: &str) -> Vec<String> {
    let mut partes = Vec::new();
    let mut atual = String::new();
    let mut aspas: Option<char> = None;
    for c in t.chars() {
        match aspas {
            Some(q) if c == q => {
                aspas = None;
                atual.push(c)
            }
            Some(_) => atual.push(c),
            None if c == '"' || c == '\'' => {
                aspas = Some(c);
                atual.push(c)
            }
            None if c == ',' => partes.push(std::mem::take(&mut atual)),
            None => atual.push(c),
        }
    }
    partes.push(atual);
    partes
}

pub(crate) fn ler_yaml(t: &str) -> Resultado<Arv> {
    let mut linhas = Vec::new();
    for (n, l) in t.lines().enumerate() {
        if l.trim() == "---" || l.trim() == "..." {
            continue;
        }
        if l.starts_with('\t') {
            return Err(erro_formato(
                "YAML",
                n + 1,
                "o recuo em YAML usa espaços, não tabulação",
            ));
        }
        let sem = sem_comentario(l).trim_end();
        if sem.trim().is_empty() {
            continue;
        }
        let recuo = sem.len() - sem.trim_start().len();
        linhas.push((n + 1, recuo, sem.trim_start().to_string()));
    }
    let mut l = LeitorYaml { linhas, i: 0 };
    let r = l.bloco(0)?;
    if l.i < l.linhas.len() {
        return Err(l.erro("conteúdo fora do lugar (confira o recuo)"));
    }
    Ok(r)
}

// ----- TOML ------------------------------------------------------------------------

fn chave_toml(k: &str) -> String {
    if !k.is_empty()
        && k.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        k.to_string()
    } else {
        let mut s = String::new();
        texto_json(k, &mut s);
        s
    }
}

fn valor_toml_em_linha(a: &Arv) -> Result<String, String> {
    Ok(match a {
        Arv::Nulo => return Err("TOML não tem valor nulo".into()),
        Arv::Logico(b) => if *b { "true" } else { "false" }.into(),
        Arv::Inteiro(n) => n.to_string(),
        Arv::Real(r) => real_texto(*r),
        Arv::Texto(t) => {
            let mut s = String::new();
            texto_json(t, &mut s);
            s
        }
        Arv::Lista(l) => {
            let itens: Result<Vec<String>, String> = l.iter().map(valor_toml_em_linha).collect();
            format!("[{}]", itens?.join(", "))
        }
        Arv::Mapa(m) => {
            let itens: Result<Vec<String>, String> = m
                .iter()
                .filter(|(_, x)| *x != Arv::Nulo)
                .map(|(k, x)| Ok(format!("{} = {}", chave_toml(k), valor_toml_em_linha(x)?)))
                .collect();
            format!("{{ {} }}", itens?.join(", "))
        }
    })
}

fn eh_tabela_de_tabelas(a: &Arv) -> bool {
    matches!(a, Arv::Lista(l) if !l.is_empty() && l.iter().all(|x| matches!(x, Arv::Mapa(_))))
}

fn escrever_toml(m: &[(String, Arv)], caminho: &str, s: &mut String) -> Result<(), String> {
    // primeiro os valores simples, depois as tabelas
    for (k, x) in m {
        if matches!(x, Arv::Mapa(_) | Arv::Nulo) || eh_tabela_de_tabelas(x) {
            continue;
        }
        s.push_str(&format!(
            "{} = {}\n",
            chave_toml(k),
            valor_toml_em_linha(x)?
        ));
    }
    for (k, x) in m {
        let nome = if caminho.is_empty() {
            chave_toml(k)
        } else {
            format!("{caminho}.{}", chave_toml(k))
        };
        match x {
            Arv::Mapa(sub) => {
                if !s.is_empty() {
                    s.push('\n');
                }
                s.push_str(&format!("[{nome}]\n"));
                escrever_toml(sub, &nome, s)?;
            }
            Arv::Lista(l) if eh_tabela_de_tabelas(x) => {
                for t in l {
                    if !s.is_empty() {
                        s.push('\n');
                    }
                    s.push_str(&format!("[[{nome}]]\n"));
                    if let Arv::Mapa(sub) = t {
                        escrever_toml(sub, &nome, s)?;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}

struct LeitorToml {
    c: Vec<char>,
    i: usize,
    linha: usize,
}

impl LeitorToml {
    fn erro(&self, msg: impl std::fmt::Display) -> ErroExec {
        erro_formato("TOML", self.linha, msg)
    }

    fn espacos(&mut self, quebras: bool) {
        while let Some(&c) = self.c.get(self.i) {
            if c == ' ' || c == '\t' || c == '\r' {
                self.i += 1;
            } else if c == '\n' && quebras {
                self.i += 1;
                self.linha += 1;
            } else if c == '#' {
                while self.c.get(self.i).is_some_and(|c| *c != '\n') {
                    self.i += 1;
                }
            } else {
                break;
            }
        }
    }

    fn chave(&mut self) -> Resultado<Vec<String>> {
        let mut partes = Vec::new();
        loop {
            self.espacos(false);
            match self.c.get(self.i) {
                Some('"') => partes.push(self.texto()?),
                Some('\'') => partes.push(self.texto_literal()?),
                _ => {
                    let ini = self.i;
                    while self
                        .c
                        .get(self.i)
                        .is_some_and(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                    {
                        self.i += 1;
                    }
                    if ini == self.i {
                        return Err(self.erro("esperava o nome de uma chave"));
                    }
                    partes.push(self.c[ini..self.i].iter().collect());
                }
            }
            self.espacos(false);
            if self.c.get(self.i) == Some(&'.') {
                self.i += 1;
            } else {
                return Ok(partes);
            }
        }
    }

    fn texto(&mut self) -> Resultado<String> {
        // reaproveita o leitor de JSON para os escapes
        let ini = self.i;
        self.i += 1;
        while let Some(&c) = self.c.get(self.i) {
            match c {
                '\\' => self.i += 2,
                '"' => break,
                '\n' => return Err(self.erro("texto sem as aspas de fechamento")),
                _ => self.i += 1,
            }
        }
        if self.i >= self.c.len() {
            return Err(self.erro("texto sem as aspas de fechamento"));
        }
        self.i += 1;
        let bruto: String = self.c[ini..self.i].iter().collect();
        match ler_json(&bruto) {
            Ok(Arv::Texto(s)) => Ok(s),
            _ => Err(self.erro("escape inválido dentro do texto")),
        }
    }

    fn texto_literal(&mut self) -> Resultado<String> {
        self.i += 1;
        let ini = self.i;
        while self.c.get(self.i).is_some_and(|c| *c != '\'' && *c != '\n') {
            self.i += 1;
        }
        if self.c.get(self.i) != Some(&'\'') {
            return Err(self.erro("texto sem o apóstrofo de fechamento"));
        }
        let s = self.c[ini..self.i].iter().collect();
        self.i += 1;
        Ok(s)
    }

    fn valor(&mut self) -> Resultado<Arv> {
        self.espacos(false);
        match self.c.get(self.i) {
            Some('"') => {
                if self.c.get(self.i + 1) == Some(&'"') && self.c.get(self.i + 2) == Some(&'"') {
                    self.i += 3;
                    if self.c.get(self.i) == Some(&'\n') {
                        self.i += 1;
                        self.linha += 1;
                    }
                    let ini = self.i;
                    while self.i + 2 < self.c.len()
                        && !(self.c[self.i] == '"'
                            && self.c[self.i + 1] == '"'
                            && self.c[self.i + 2] == '"')
                    {
                        if self.c[self.i] == '\n' {
                            self.linha += 1;
                        }
                        self.i += 1;
                    }
                    if self.i + 2 >= self.c.len() {
                        return Err(
                            self.erro("texto de várias linhas sem as aspas triplas de fechamento")
                        );
                    }
                    let s = self.c[ini..self.i].iter().collect();
                    self.i += 3;
                    return Ok(Arv::Texto(s));
                }
                Ok(Arv::Texto(self.texto()?))
            }
            Some('\'') => Ok(Arv::Texto(self.texto_literal()?)),
            Some('[') => {
                self.i += 1;
                let mut l = Vec::new();
                loop {
                    self.espacos(true);
                    if self.c.get(self.i) == Some(&']') {
                        self.i += 1;
                        return Ok(Arv::Lista(l));
                    }
                    l.push(self.valor()?);
                    self.espacos(true);
                    match self.c.get(self.i) {
                        Some(',') => self.i += 1,
                        Some(']') => {}
                        _ => return Err(self.erro("esperava ',' ou ']' na lista")),
                    }
                }
            }
            Some('{') => {
                self.i += 1;
                let mut m = Vec::new();
                loop {
                    self.espacos(false);
                    if self.c.get(self.i) == Some(&'}') {
                        self.i += 1;
                        return Ok(Arv::Mapa(m));
                    }
                    let k = self.chave()?;
                    self.espacos(false);
                    if self.c.get(self.i) != Some(&'=') {
                        return Err(self.erro("esperava '=' depois da chave"));
                    }
                    self.i += 1;
                    let v = self.valor()?;
                    inserir(&mut m, &k, v).map_err(|e| self.erro(e))?;
                    self.espacos(false);
                    match self.c.get(self.i) {
                        Some(',') => self.i += 1,
                        Some('}') => {}
                        _ => return Err(self.erro("esperava ',' ou '}' na tabela em linha")),
                    }
                }
            }
            Some(_) => {
                let ini = self.i;
                while self
                    .c
                    .get(self.i)
                    .is_some_and(|c| !matches!(c, ',' | ']' | '}' | '\n' | '#' | '\r'))
                {
                    self.i += 1;
                }
                let t: String = self.c[ini..self.i]
                    .iter()
                    .collect::<String>()
                    .trim()
                    .to_string();
                match t.as_str() {
                    "true" => Ok(Arv::Logico(true)),
                    "false" => Ok(Arv::Logico(false)),
                    "inf" | "+inf" | "-inf" | "nan" => {
                        Err(self.erro("infinito e NaN não são aceitos"))
                    }
                    _ => numero_de(&t.replace('_', ""))
                        // datas ficam como texto
                        .or_else(|| {
                            (t.len() >= 10 && t.as_bytes()[4] == b'-')
                                .then(|| Arv::Texto(t.clone()))
                        })
                        .ok_or_else(|| {
                            self.erro(format!(
                                "valor desconhecido: {t:?} (textos ficam entre aspas)"
                            ))
                        }),
                }
            }
            None => Err(self.erro("faltou o valor depois do '='")),
        }
    }
}

/// Insere `v` no caminho de chaves `k` (criando as tabelas do meio).
fn inserir(m: &mut Vec<(String, Arv)>, k: &[String], v: Arv) -> Result<(), String> {
    let (primeira, resto) = k.split_first().unwrap();
    if resto.is_empty() {
        if m.iter().any(|(c, _)| c == primeira) {
            return Err(format!("a chave `{primeira}` aparece duas vezes"));
        }
        m.push((primeira.clone(), v));
        return Ok(());
    }
    let pos = match m.iter().position(|(c, _)| c == primeira) {
        Some(p) => p,
        None => {
            m.push((primeira.clone(), Arv::Mapa(Vec::new())));
            m.len() - 1
        }
    };
    match &mut m[pos].1 {
        Arv::Mapa(sub) => inserir(sub, resto, v),
        Arv::Lista(l) => match l.last_mut() {
            Some(Arv::Mapa(sub)) => inserir(sub, resto, v),
            _ => Err(format!("`{primeira}` não é uma tabela")),
        },
        _ => Err(format!(
            "`{primeira}` já tem um valor e não pode virar tabela"
        )),
    }
}

/// A tabela no caminho `k`, criando-a; com `nova_da_lista`, acrescenta uma
/// tabela ao fim da lista de tabelas `[[k]]`.
fn tabela<'a>(
    m: &'a mut Vec<(String, Arv)>,
    k: &[String],
    nova_da_lista: bool,
) -> Result<&'a mut Vec<(String, Arv)>, String> {
    let (primeira, resto) = k.split_first().unwrap();
    let pos = match m.iter().position(|(c, _)| c == primeira) {
        Some(p) => p,
        None => {
            let novo = if resto.is_empty() && nova_da_lista {
                Arv::Lista(Vec::new())
            } else {
                Arv::Mapa(Vec::new())
            };
            m.push((primeira.clone(), novo));
            m.len() - 1
        }
    };
    let alvo = &mut m[pos].1;
    if resto.is_empty() && nova_da_lista {
        let Arv::Lista(l) = alvo else {
            return Err(format!(
                "`{primeira}` já existe e não é uma lista de tabelas"
            ));
        };
        l.push(Arv::Mapa(Vec::new()));
        let Some(Arv::Mapa(t)) = l.last_mut() else {
            unreachable!()
        };
        return Ok(t);
    }
    let sub = match alvo {
        Arv::Mapa(sub) => sub,
        Arv::Lista(l) => match l.last_mut() {
            Some(Arv::Mapa(sub)) => sub,
            _ => return Err(format!("`{primeira}` não é uma tabela")),
        },
        _ => {
            return Err(format!(
                "`{primeira}` já tem um valor e não pode virar tabela"
            ))
        }
    };
    if resto.is_empty() {
        Ok(sub)
    } else {
        tabela(sub, resto, nova_da_lista)
    }
}

pub(crate) fn ler_toml(t: &str) -> Resultado<Arv> {
    let mut l = LeitorToml {
        c: t.chars().collect(),
        i: 0,
        linha: 1,
    };
    let mut raiz: Vec<(String, Arv)> = Vec::new();
    let mut atual: Vec<String> = Vec::new();
    loop {
        l.espacos(true);
        let Some(&c) = l.c.get(l.i) else { break };
        if c == '[' {
            l.i += 1;
            let dupla = l.c.get(l.i) == Some(&'[');
            if dupla {
                l.i += 1;
            }
            let k = l.chave()?;
            let fecha = if dupla { "]]" } else { "]" };
            for ch in fecha.chars() {
                if l.c.get(l.i) != Some(&ch) {
                    return Err(l.erro(format!("esperava '{fecha}' fechando o nome da tabela")));
                }
                l.i += 1;
            }
            tabela(&mut raiz, &k, dupla).map_err(|e| l.erro(e))?;
            atual = k;
        } else {
            let k = l.chave()?;
            l.espacos(false);
            if l.c.get(l.i) != Some(&'=') {
                return Err(l.erro("esperava '=' depois da chave"));
            }
            l.i += 1;
            let v = l.valor()?;
            let destino = if atual.is_empty() {
                &mut raiz
            } else {
                tabela(&mut raiz, &atual, false).map_err(|e| l.erro(e))?
            };
            inserir(destino, &k, v).map_err(|e| l.erro(e))?;
        }
        l.espacos(false);
        match l.c.get(l.i) {
            None => break,
            Some('\n') => {}
            Some(c) => return Err(l.erro(format!("sobrou texto na linha: '{c}'"))),
        }
    }
    Ok(Arv::Mapa(raiz))
}

// ----- funções ---------------------------------------------------------------------

fn separador(a: &[Valor], i: usize) -> Resultado<char> {
    match arg(a, i) {
        None => Ok(','),
        Some(Valor::Caractere(c)) => Ok(*c),
        Some(Valor::Texto(t)) if t.chars().count() == 1 => Ok(t.chars().next().unwrap()),
        Some(v) => Err(crate::tipo_errado(
            "o separador precisa ser um único caractere",
            v,
        )),
    }
}

fn logico_opcional(a: &[Valor], i: usize, padrao: bool) -> bool {
    match arg(a, i) {
        Some(Valor::Logico(b)) => *b,
        _ => padrao,
    }
}

pub(crate) fn json_com_recuo(a: &[Valor]) -> Resultado<Valor> {
    let recuo = match arg(a, 1) {
        Some(_) => Some(int(a, 1)?.clamp(0, 16) as usize),
        None => None,
    };
    let mut s = String::new();
    escrever_json(
        &de_valor(a.first().unwrap_or(&Valor::Nulo)),
        recuo,
        0,
        &mut s,
    );
    Ok(v_texto(s))
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "formatos.lerJson" => |_, a| ler_json(&texto(a, 0)?).map(para_valor),
        "formatos.csv" => |_, a| {
            let sep = separador(a, 1)?;
            escrever_csv(&de_valor(a.first().unwrap_or(&Valor::Nulo)), sep)
                .map(v_texto)
                .map_err(ErroExec::new_tipo)
        },
        "formatos.lerCsv" => |_, a| {
            let t = texto(a, 0)?;
            let sep = separador(a, 1)?;
            let cabecalho = logico_opcional(a, 2, false);
            let converter = logico_opcional(a, 3, false);
            let mut linhas = ler_csv(&t, sep)?;
            if !cabecalho {
                return Ok(Valor::vetor(
                    linhas
                        .into_iter()
                        .map(|l| {
                            Valor::vetor(l.into_iter().map(|c| celula_lida(c, converter)).collect())
                        })
                        .collect(),
                ));
            }
            if linhas.is_empty() {
                return Ok(Valor::vetor(Vec::new()));
            }
            let cab = linhas.remove(0);
            let mut r = Vec::new();
            for (n, l) in linhas.into_iter().enumerate() {
                if l.len() != cab.len() {
                    return Err(erro_formato(
                        "CSV",
                        n + 2,
                        format!(
                            "a linha tem {} colunas, mas o cabeçalho tem {}",
                            l.len(),
                            cab.len()
                        ),
                    ));
                }
                let mut d = Dic::default();
                for (k, c) in cab.iter().zip(l) {
                    let k = v_texto(k);
                    d.inserir(Chave::de(&k).unwrap(), k, celula_lida(c, converter));
                }
                r.push(Valor::Dicionario(Rc::new(RefCell::new(d))));
            }
            Ok(Valor::vetor(r))
        },
        "formatos.yaml" => |_, a| {
            let mut s = String::new();
            let arv = de_valor(a.first().unwrap_or(&Valor::Nulo));
            escrever_yaml(&arv, 0, &mut s);
            Ok(v_texto(s.trim_start()))
        },
        "formatos.lerYaml" => |_, a| ler_yaml(&texto(a, 0)?).map(para_valor),
        "formatos.toml" => |_, a| {
            let Arv::Mapa(m) = de_valor(a.first().unwrap_or(&Valor::Nulo)) else {
                return Err(ErroExec::new_tipo(
                    "toml recebe um dicionário (ou registro) com as chaves do topo",
                ));
            };
            let mut s = String::new();
            escrever_toml(&m, "", &mut s).map_err(|e| ErroExec::novo("E3012", e))?;
            Ok(v_texto(s))
        },
        "formatos.lerToml" => |_, a| ler_toml(&texto(a, 0)?).map(para_valor),
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn json(a: &Arv) -> String {
        let mut s = String::new();
        escrever_json(a, None, 0, &mut s);
        s
    }

    #[test]
    fn json_ida_e_volta() {
        let t = r#"{"nome": "Ana", "notas": [7, 8.5, null], "ok": true, "x": {"y": "a\nb\u00e9"}}"#;
        let a = ler_json(t).unwrap();
        assert_eq!(
            json(&a),
            r#"{"nome": "Ana", "notas": [7, 8.5, null], "ok": true, "x": {"y": "a\nbé"}}"#
        );
        assert!(ler_json("[1, 2").is_err());
        assert!(ler_json("{\"a\": 1} x").is_err());
    }

    #[test]
    fn csv_com_aspas() {
        let l = ler_csv("a,b\n\"x, y\",\"diz \"\"oi\"\"\"\n", ',').unwrap();
        assert_eq!(l, vec![vec!["a", "b"], vec!["x, y", "diz \"oi\""]]);
    }

    #[test]
    fn yaml_e_toml() {
        let y = "nome: Ana\nidade: 20\nnotas:\n  - 7\n  - 8\nendereço:\n  cidade: Recife  # comentário\npessoas:\n  - nome: Bia\n    idade: 3\n";
        let a = ler_yaml(y).unwrap();
        assert_eq!(
            json(&a),
            r#"{"nome": "Ana", "idade": 20, "notas": [7, 8], "endereço": {"cidade": "Recife"}, "pessoas": [{"nome": "Bia", "idade": 3}]}"#
        );
        let mut s = String::new();
        escrever_yaml(&a, 0, &mut s);
        assert_eq!(ler_yaml(&s).unwrap(), a);
        let t =
            "titulo = \"Gandr\"\n[dono]\nnome = \"Ana\"\n[[livros]]\nn = 1\n[[livros]]\nn = 2\n";
        let a = ler_toml(t).unwrap();
        assert_eq!(
            json(&a),
            r#"{"titulo": "Gandr", "dono": {"nome": "Ana"}, "livros": [{"n": 1}, {"n": 2}]}"#
        );
        let Arv::Mapa(m) = &a else { panic!() };
        let mut s = String::new();
        escrever_toml(m, "", &mut s).unwrap();
        assert_eq!(ler_toml(&s).unwrap(), a);
    }
}
