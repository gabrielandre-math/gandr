//! JSON mínimo, escrito do zero (o Gandr não usa bibliotecas externas):
//! valores, escrita e leitura. É uma cópia do JSON de `gandr_cli`, para esta
//! crate não depender da linha de comando (que depende dela).

use std::fmt::Write;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Nulo,
    Logico(bool),
    Numero(f64),
    Texto(String),
    Lista(Vec<Json>),
    /// Pares na ordem em que foram escritos.
    Objeto(Vec<(String, Json)>),
}

impl Json {
    pub fn objeto() -> Json {
        Json::Objeto(Vec::new())
    }

    /// Acrescenta um par a um objeto (encadeável).
    pub fn com(mut self, chave: &str, valor: impl Into<Json>) -> Json {
        if let Json::Objeto(v) = &mut self {
            v.push((chave.to_string(), valor.into()));
        }
        self
    }

    pub fn inserir(&mut self, chave: &str, valor: impl Into<Json>) {
        if let Json::Objeto(v) = self {
            let valor = valor.into();
            match v.iter_mut().find(|(k, _)| k == chave) {
                Some(par) => par.1 = valor,
                None => v.push((chave.to_string(), valor)),
            }
        }
    }

    pub fn obter(&self, chave: &str) -> Option<&Json> {
        match self {
            Json::Objeto(v) => v.iter().find(|(k, _)| k == chave).map(|(_, j)| j),
            _ => None,
        }
    }

    pub fn texto(&self) -> Option<&str> {
        match self {
            Json::Texto(s) => Some(s),
            _ => None,
        }
    }

    pub fn numero(&self) -> Option<f64> {
        match self {
            Json::Numero(n) => Some(*n),
            _ => None,
        }
    }

    pub fn inteiro(&self) -> Option<i64> {
        self.numero().map(|n| n as i64)
    }

    pub fn logico(&self) -> Option<bool> {
        match self {
            Json::Logico(b) => Some(*b),
            _ => None,
        }
    }

    pub fn lista(&self) -> Option<&[Json]> {
        match self {
            Json::Lista(v) => Some(v),
            _ => None,
        }
    }

    pub fn eh_nulo(&self) -> bool {
        matches!(self, Json::Nulo)
    }

    /// Texto JSON compacto.
    pub fn escrever(&self) -> String {
        let mut s = String::new();
        self.escrever_em(&mut s);
        s
    }

    fn escrever_em(&self, s: &mut String) {
        match self {
            Json::Nulo => s.push_str("null"),
            Json::Logico(b) => s.push_str(if *b { "true" } else { "false" }),
            Json::Numero(n) => {
                if n.is_finite() {
                    if n.fract() == 0.0 && n.abs() < 1e15 {
                        let _ = write!(s, "{}", *n as i64);
                    } else {
                        let _ = write!(s, "{n}");
                    }
                } else {
                    s.push_str("null");
                }
            }
            Json::Texto(t) => escrever_texto(s, t),
            Json::Lista(v) => {
                s.push('[');
                for (i, e) in v.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    e.escrever_em(s);
                }
                s.push(']');
            }
            Json::Objeto(v) => {
                s.push('{');
                for (i, (k, e)) in v.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    escrever_texto(s, k);
                    s.push(':');
                    e.escrever_em(s);
                }
                s.push('}');
            }
        }
    }

    /// Lê um texto JSON.
    pub fn ler(texto: &str) -> Result<Json, String> {
        let mut l = Leitor {
            b: texto.as_bytes(),
            i: 0,
            t: texto,
        };
        l.espacos();
        let v = l.valor(0)?;
        l.espacos();
        if l.i != l.b.len() {
            return Err(format!("texto sobrando na posição {}", l.i));
        }
        Ok(v)
    }
}

fn escrever_texto(s: &mut String, t: &str) {
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\r' => s.push_str("\\r"),
            '\t' => s.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(s, "\\u{:04x}", c as u32);
            }
            c => s.push(c),
        }
    }
    s.push('"');
}

struct Leitor<'a> {
    b: &'a [u8],
    i: usize,
    t: &'a str,
}

impl Leitor<'_> {
    fn espacos(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }

    fn esperar(&mut self, c: u8) -> Result<(), String> {
        if self.b.get(self.i) == Some(&c) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!("esperava `{}` na posição {}", c as char, self.i))
        }
    }

    fn valor(&mut self, nivel: usize) -> Result<Json, String> {
        if nivel > 200 {
            return Err("JSON aninhado demais".into());
        }
        match self.b.get(self.i) {
            None => Err("o JSON acabou antes da hora".into()),
            Some(b'n') => self.palavra("null", Json::Nulo),
            Some(b't') => self.palavra("true", Json::Logico(true)),
            Some(b'f') => self.palavra("false", Json::Logico(false)),
            Some(b'"') => Ok(Json::Texto(self.texto()?)),
            Some(b'[') => {
                self.i += 1;
                let mut v = Vec::new();
                self.espacos();
                if self.b.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Json::Lista(v));
                }
                loop {
                    self.espacos();
                    v.push(self.valor(nivel + 1)?);
                    self.espacos();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(Json::Lista(v));
                        }
                        _ => return Err(format!("esperava `,` ou `]` na posição {}", self.i)),
                    }
                }
            }
            Some(b'{') => {
                self.i += 1;
                let mut v = Vec::new();
                self.espacos();
                if self.b.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Json::Objeto(v));
                }
                loop {
                    self.espacos();
                    let k = self.texto()?;
                    self.espacos();
                    self.esperar(b':')?;
                    self.espacos();
                    let e = self.valor(nivel + 1)?;
                    v.push((k, e));
                    self.espacos();
                    match self.b.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(Json::Objeto(v));
                        }
                        _ => return Err(format!("esperava `,` ou `}}` na posição {}", self.i)),
                    }
                }
            }
            Some(c) if *c == b'-' || c.is_ascii_digit() => {
                let ini = self.i;
                self.i += 1;
                while self.i < self.b.len()
                    && matches!(
                        self.b[self.i],
                        b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-'
                    )
                {
                    self.i += 1;
                }
                self.t[ini..self.i]
                    .parse::<f64>()
                    .map(Json::Numero)
                    .map_err(|_| format!("número inválido na posição {ini}"))
            }
            Some(_) => Err(format!("caractere inesperado na posição {}", self.i)),
        }
    }

    fn palavra(&mut self, p: &str, v: Json) -> Result<Json, String> {
        if self.t[self.i..].starts_with(p) {
            self.i += p.len();
            Ok(v)
        } else {
            Err(format!("palavra inválida na posição {}", self.i))
        }
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let h = self
            .t
            .get(self.i..self.i + 4)
            .ok_or("escape \\u incompleto")?;
        self.i += 4;
        u32::from_str_radix(h, 16).map_err(|_| "escape \\u inválido".to_string())
    }

    fn texto(&mut self) -> Result<String, String> {
        self.esperar(b'"')?;
        let mut s = String::new();
        loop {
            let ini = self.i;
            while self.i < self.b.len() && self.b[self.i] != b'"' && self.b[self.i] != b'\\' {
                self.i += 1;
            }
            s.push_str(&self.t[ini..self.i]);
            match self.b.get(self.i) {
                None => return Err("texto sem aspas de fechamento".into()),
                Some(b'"') => {
                    self.i += 1;
                    return Ok(s);
                }
                _ => {
                    self.i += 1;
                    let c = *self.b.get(self.i).ok_or("escape incompleto")?;
                    self.i += 1;
                    match c {
                        b'"' => s.push('"'),
                        b'\\' => s.push('\\'),
                        b'/' => s.push('/'),
                        b'b' => s.push('\u{8}'),
                        b'f' => s.push('\u{c}'),
                        b'n' => s.push('\n'),
                        b'r' => s.push('\r'),
                        b't' => s.push('\t'),
                        b'u' => {
                            let mut u = self.hex4()?;
                            if (0xD800..0xDC00).contains(&u) && self.t[self.i..].starts_with("\\u")
                            {
                                self.i += 2;
                                let baixo = self.hex4()?;
                                u = 0x10000
                                    + ((u - 0xD800) << 10)
                                    + (baixo.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            s.push(char::from_u32(u).unwrap_or('\u{FFFD}'));
                        }
                        _ => return Err(format!("escape inválido na posição {}", self.i)),
                    }
                }
            }
        }
    }
}

impl From<&str> for Json {
    fn from(s: &str) -> Json {
        Json::Texto(s.to_string())
    }
}
impl From<String> for Json {
    fn from(s: String) -> Json {
        Json::Texto(s)
    }
}
impl From<&String> for Json {
    fn from(s: &String) -> Json {
        Json::Texto(s.clone())
    }
}
impl From<bool> for Json {
    fn from(b: bool) -> Json {
        Json::Logico(b)
    }
}
impl From<f64> for Json {
    fn from(n: f64) -> Json {
        Json::Numero(n)
    }
}
macro_rules! de_inteiro {
    ($($t:ty),*) => {$(
        impl From<$t> for Json {
            fn from(n: $t) -> Json {
                Json::Numero(n as f64)
            }
        }
    )*};
}
de_inteiro!(i32, i64, u32, u64, usize);
impl From<Vec<Json>> for Json {
    fn from(v: Vec<Json>) -> Json {
        Json::Lista(v)
    }
}
impl<T: Into<Json>> From<Option<T>> for Json {
    fn from(v: Option<T>) -> Json {
        v.map(Into::into).unwrap_or(Json::Nulo)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta() {
        let t = r#"{"a":[1,2.5,"x\ny",true,null],"b":{"ç":"é😀"}}"#;
        let j = Json::ler(t).unwrap();
        assert_eq!(
            j.obter("b").unwrap().obter("ç").unwrap().texto(),
            Some("é😀")
        );
        let de_novo = Json::ler(&j.escrever()).unwrap();
        assert_eq!(j, de_novo);
    }

    #[test]
    fn erros() {
        assert!(Json::ler("{").is_err());
        assert!(Json::ler("[1,]").is_err());
        assert!(Json::ler("1 2").is_err());
    }
}
