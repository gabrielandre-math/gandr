//! Avaliador pequeno de expressões sobre um retrato da memória, para as
//! condições dos pontos de parada, as mensagens de registro (`{x}`) e o
//! painel de observação do depurador.
//!
//! Só lê: nomes de variáveis visíveis, literais, `a.campo`, `v[i]`, `tamanho`
//! (`v.tamanho`), aritmética, comparações e `e`, `ou`, `não`. Não chama
//! funções, para nunca mudar o estado do programa.

use std::collections::HashMap;

use gandr_vm::{Caixa, Visto};

/// Um valor durante a avaliação.
#[derive(Debug, Clone, PartialEq)]
pub enum Val {
    Inteiro(i64),
    Real(f64),
    Texto(String),
    Caractere(char),
    Logico(bool),
    Nulo,
    /// Objeto do montão.
    Ref(u64),
    /// Valor que só sabemos mostrar.
    Outro(String, String),
}

/// Onde procurar os nomes: as variáveis do quadro e as globais, e o montão.
pub struct Escopo<'a> {
    pub locais: &'a [(gandr_vm::Txt, Visto)],
    pub globais: &'a [(gandr_vm::Txt, Visto)],
    pub montao: &'a HashMap<u64, Caixa>,
}

impl Escopo<'_> {
    fn nome(&self, n: &str) -> Option<Val> {
        let alvo = gandr_diagnosticos::sem_acentos(n);
        let achar = |lista: &[(gandr_vm::Txt, Visto)]| {
            lista
                .iter()
                .rev()
                .find(|(k, _)| &**k == n)
                .or_else(|| {
                    lista
                        .iter()
                        .rev()
                        .find(|(k, _)| gandr_diagnosticos::sem_acentos(k) == alvo)
                })
                .map(|(_, v)| de_visto(v))
        };
        achar(self.locais).or_else(|| achar(self.globais))
    }
}

/// Converte o valor de um retrato.
pub fn de_visto(v: &Visto) -> Val {
    match v {
        Visto::Ref(id) => Val::Ref(*id),
        Visto::Simples { texto, tipo } => match *tipo {
            "inteiro" => texto
                .parse()
                .map(Val::Inteiro)
                .unwrap_or_else(|_| Val::Outro(texto.clone(), tipo.to_string())),
            "real" => texto
                .replace(',', ".")
                .parse()
                .map(Val::Real)
                .unwrap_or_else(|_| Val::Outro(texto.clone(), tipo.to_string())),
            "logico" => Val::Logico(texto == "verdadeiro"),
            "nulo" => Val::Nulo,
            "texto" => Val::Texto(sem_aspas(texto, '"')),
            "caractere" => sem_aspas(texto, '\'')
                .chars()
                .next()
                .map(Val::Caractere)
                .unwrap_or_else(|| Val::Outro(texto.clone(), tipo.to_string())),
            _ => Val::Outro(texto.clone(), tipo.to_string()),
        },
    }
}

/// Tira as aspas e desfaz os escapes mais comuns (`\"`, `\\`, `\n`, `\t`).
fn sem_aspas(t: &str, aspa: char) -> String {
    let t = t
        .strip_prefix(aspa)
        .and_then(|t| t.strip_suffix(aspa))
        .unwrap_or(t);
    let mut s = String::with_capacity(t.len());
    let mut cs = t.chars();
    while let Some(c) = cs.next() {
        if c == '\\' {
            match cs.next() {
                Some('n') => s.push('\n'),
                Some('t') => s.push('\t'),
                Some(o) => s.push(o),
                None => s.push('\\'),
            }
        } else {
            s.push(c);
        }
    }
    s
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Nome(String),
    Int(i64),
    Real(f64),
    Txt(String),
    Car(char),
    Op(&'static str),
}

fn tokens(s: &str) -> Result<Vec<Tok>, String> {
    let cs: Vec<char> = s.chars().collect();
    let mut v = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let ini = i;
            while i < cs.len() && (cs[i].is_alphanumeric() || cs[i] == '_') {
                i += 1;
            }
            v.push(Tok::Nome(cs[ini..i].iter().collect()));
            continue;
        }
        if c.is_ascii_digit() {
            let ini = i;
            while i < cs.len() && (cs[i].is_ascii_digit() || cs[i] == '_') {
                i += 1;
            }
            let mut real = false;
            if i + 1 < cs.len() && cs[i] == '.' && cs[i + 1].is_ascii_digit() {
                real = true;
                i += 1;
                while i < cs.len() && cs[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let t: String = cs[ini..i].iter().filter(|c| **c != '_').collect();
            if real {
                v.push(Tok::Real(
                    t.parse().map_err(|_| format!("número inválido: {t}"))?,
                ));
            } else {
                v.push(Tok::Int(
                    t.parse()
                        .map_err(|_| format!("número grande demais: {t}"))?,
                ));
            }
            continue;
        }
        if c == '"' || c == '\'' {
            let ini = i;
            i += 1;
            while i < cs.len() && cs[i] != c {
                if cs[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            if i >= cs.len() {
                return Err("faltou fechar as aspas".into());
            }
            i += 1;
            let bruto: String = cs[ini..i].iter().collect();
            let t = sem_aspas(&bruto, c);
            if c == '"' {
                v.push(Tok::Txt(t));
            } else {
                v.push(Tok::Car(t.chars().next().unwrap_or(' ')));
            }
            continue;
        }
        let dois: String = cs[i..(i + 2).min(cs.len())].iter().collect();
        let op2 = ["==", "!=", "<=", ">=", "&&", "||"]
            .into_iter()
            .find(|o| *o == dois);
        if let Some(o) = op2 {
            v.push(Tok::Op(o));
            i += 2;
            continue;
        }
        let op1 = [
            "+", "-", "*", "/", "%", "<", ">", "(", ")", "[", "]", ".", "!", ",",
        ]
        .into_iter()
        .find(|o| o.starts_with(c));
        match op1 {
            Some(o) => v.push(Tok::Op(o)),
            None => return Err(format!("não sei ler `{c}` aqui")),
        }
        i += 1;
    }
    Ok(v)
}

struct Leitor<'a, 'b> {
    t: Vec<Tok>,
    i: usize,
    e: &'a Escopo<'b>,
}

/// Avalia `texto` no escopo dado.
pub fn avaliar(texto: &str, e: &Escopo) -> Result<Val, String> {
    let t = tokens(texto)?;
    if t.is_empty() {
        return Err("expressão vazia".into());
    }
    let mut l = Leitor { t, i: 0, e };
    let v = l.ou()?;
    if l.i < l.t.len() {
        return Err("sobrou texto depois da expressão".into());
    }
    Ok(v)
}

/// Verdadeiro ou falso de uma condição.
pub fn verdade(v: &Val) -> Result<bool, String> {
    match v {
        Val::Logico(b) => Ok(*b),
        outro => Err(format!(
            "a condição precisa ser lógica, mas deu {}",
            mostrar(outro, &HashMap::new())
        )),
    }
}

/// Texto curto de um valor, como no código.
pub fn mostrar(v: &Val, montao: &HashMap<u64, Caixa>) -> String {
    match v {
        Val::Inteiro(n) => n.to_string(),
        Val::Real(r) => {
            if r.fract() == 0.0 && r.abs() < 1e15 {
                format!("{r:.1}")
            } else {
                r.to_string()
            }
        }
        Val::Texto(s) => s.clone(),
        Val::Caractere(c) => c.to_string(),
        Val::Logico(b) => if *b { "verdadeiro" } else { "falso" }.into(),
        Val::Nulo => "nulo".into(),
        Val::Ref(id) => super::resumo_de_caixa(*id, montao, 2),
        Val::Outro(t, _) => t.clone(),
    }
}

impl Leitor<'_, '_> {
    fn ver(&self) -> Option<&Tok> {
        self.t.get(self.i)
    }

    fn eh_op(&self, o: &str) -> bool {
        matches!(self.ver(), Some(Tok::Op(x)) if *x == o)
    }

    fn eh_palavra(&self, p: &str) -> bool {
        matches!(self.ver(), Some(Tok::Nome(x)) if x == p)
    }

    fn ou(&mut self) -> Result<Val, String> {
        let mut a = self.e_()?;
        while self.eh_palavra("ou") || self.eh_op("||") {
            self.i += 1;
            let b = self.e_()?;
            a = Val::Logico(verdade(&a)? || verdade(&b)?);
        }
        Ok(a)
    }

    fn e_(&mut self) -> Result<Val, String> {
        let mut a = self.nao()?;
        while self.eh_palavra("e") || self.eh_op("&&") {
            self.i += 1;
            let b = self.nao()?;
            a = Val::Logico(verdade(&a)? && verdade(&b)?);
        }
        Ok(a)
    }

    fn nao(&mut self) -> Result<Val, String> {
        if self.eh_palavra("não") || self.eh_palavra("nao") || self.eh_op("!") {
            self.i += 1;
            let v = self.nao()?;
            return Ok(Val::Logico(!verdade(&v)?));
        }
        self.comparacao()
    }

    fn comparacao(&mut self) -> Result<Val, String> {
        let a = self.soma()?;
        let op = match self.ver() {
            Some(Tok::Op(o)) if ["==", "!=", "<", "<=", ">", ">="].contains(o) => *o,
            _ => return Ok(a),
        };
        self.i += 1;
        let b = self.soma()?;
        comparar(op, &a, &b)
    }

    fn soma(&mut self) -> Result<Val, String> {
        let mut a = self.produto()?;
        while let Some(Tok::Op(o)) = self.ver() {
            let o = *o;
            if o != "+" && o != "-" {
                break;
            }
            self.i += 1;
            let b = self.produto()?;
            a = aritmetica(o, &a, &b)?;
        }
        Ok(a)
    }

    fn produto(&mut self) -> Result<Val, String> {
        let mut a = self.unario()?;
        while let Some(Tok::Op(o)) = self.ver() {
            let o = *o;
            if o != "*" && o != "/" && o != "%" {
                break;
            }
            self.i += 1;
            let b = self.unario()?;
            a = aritmetica(o, &a, &b)?;
        }
        Ok(a)
    }

    fn unario(&mut self) -> Result<Val, String> {
        if self.eh_op("-") {
            self.i += 1;
            return match self.unario()? {
                Val::Inteiro(n) => Ok(Val::Inteiro(-n)),
                Val::Real(r) => Ok(Val::Real(-r)),
                _ => Err("`-` só vale para números".into()),
            };
        }
        self.posfixo()
    }

    fn posfixo(&mut self) -> Result<Val, String> {
        let mut v = self.primario()?;
        loop {
            if self.eh_op(".") {
                self.i += 1;
                let Some(Tok::Nome(n)) = self.ver().cloned() else {
                    return Err("esperava um nome depois do ponto".into());
                };
                self.i += 1;
                // `v.tamanho()` também vale
                if self.eh_op("(") && matches!(self.t.get(self.i + 1), Some(Tok::Op(")"))) {
                    self.i += 2;
                }
                v = self.campo(&v, &n)?;
            } else if self.eh_op("[") {
                self.i += 1;
                let i = self.ou()?;
                if !self.eh_op("]") {
                    return Err("faltou fechar o colchete".into());
                }
                self.i += 1;
                v = self.indice(&v, &i)?;
            } else {
                return Ok(v);
            }
        }
    }

    fn primario(&mut self) -> Result<Val, String> {
        let Some(t) = self.ver().cloned() else {
            return Err("a expressão terminou antes da hora".into());
        };
        self.i += 1;
        match t {
            Tok::Int(n) => Ok(Val::Inteiro(n)),
            Tok::Real(r) => Ok(Val::Real(r)),
            Tok::Txt(s) => Ok(Val::Texto(s)),
            Tok::Car(c) => Ok(Val::Caractere(c)),
            Tok::Op("(") => {
                let v = self.ou()?;
                if !self.eh_op(")") {
                    return Err("faltou fechar o parêntese".into());
                }
                self.i += 1;
                Ok(v)
            }
            Tok::Nome(n) => match n.as_str() {
                "verdadeiro" => Ok(Val::Logico(true)),
                "falso" => Ok(Val::Logico(false)),
                "nulo" => Ok(Val::Nulo),
                _ => {
                    if self.eh_op("(") {
                        return Err(format!(
                            "o depurador não chama funções (`{n}(...)`), para não mudar o programa"
                        ));
                    }
                    self.e
                        .nome(&n)
                        .ok_or_else(|| format!("não há uma variável `{n}` visível neste ponto"))
                }
            },
            Tok::Op(o) => Err(format!("não esperava `{o}` aqui")),
        }
    }

    fn campo(&self, v: &Val, n: &str) -> Result<Val, String> {
        let sa = gandr_diagnosticos::sem_acentos(n);
        if sa == "tamanho" {
            match v {
                Val::Texto(s) => return Ok(Val::Inteiro(s.chars().count() as i64)),
                Val::Ref(id) => match self.e.montao.get(id) {
                    Some(Caixa::Vetor(x) | Caixa::Tupla(x) | Caixa::Conjunto(x)) => {
                        return Ok(Val::Inteiro(x.len() as i64))
                    }
                    Some(Caixa::Dicionario(x)) => return Ok(Val::Inteiro(x.len() as i64)),
                    _ => {}
                },
                _ => {}
            }
        }
        let Val::Ref(id) = v else {
            return Err(format!(
                "`{}` não tem o campo `{n}`",
                mostrar(v, self.e.montao)
            ));
        };
        match self.e.montao.get(id) {
            Some(Caixa::Objeto { campos, classe }) => campos
                .iter()
                .find(|(k, _)| &**k == n || gandr_diagnosticos::sem_acentos(k) == sa)
                .map(|(_, v)| de_visto(v))
                .ok_or_else(|| format!("um objeto {classe} não tem o campo `{n}`")),
            _ => Err(format!("este valor não tem o campo `{n}`")),
        }
    }

    fn indice(&self, v: &Val, i: &Val) -> Result<Val, String> {
        match v {
            Val::Texto(s) => {
                let Val::Inteiro(k) = i else {
                    return Err("a posição de um texto precisa ser inteira".into());
                };
                let n = s.chars().count() as i64;
                let k2 = if *k < 0 { n + k } else { *k };
                s.chars()
                    .nth(k2.max(0) as usize)
                    .filter(|_| k2 >= 0)
                    .map(Val::Caractere)
                    .ok_or_else(|| format!("posição {k} fora do texto (tamanho {n})"))
            }
            Val::Ref(id) => match self.e.montao.get(id) {
                Some(Caixa::Vetor(x) | Caixa::Tupla(x)) => {
                    let Val::Inteiro(k) = i else {
                        return Err("a posição de um vetor precisa ser inteira".into());
                    };
                    let n = x.len() as i64;
                    let k2 = if *k < 0 { n + k } else { *k };
                    if k2 < 0 || k2 >= n {
                        return Err(format!("posição {k} fora do vetor (tamanho {n})"));
                    }
                    Ok(de_visto(&x[k2 as usize]))
                }
                Some(Caixa::Dicionario(pares)) => pares
                    .iter()
                    .find(|(k, _)| de_visto(k) == *i)
                    .map(|(_, v)| de_visto(v))
                    .ok_or_else(|| {
                        format!(
                            "a chave {} não está no dicionário",
                            mostrar(i, self.e.montao)
                        )
                    }),
                _ => Err("este valor não tem posições".into()),
            },
            _ => Err("este valor não tem posições".into()),
        }
    }
}

fn numero(v: &Val) -> Option<f64> {
    match v {
        Val::Inteiro(n) => Some(*n as f64),
        Val::Real(r) => Some(*r),
        _ => None,
    }
}

fn comparar(op: &str, a: &Val, b: &Val) -> Result<Val, String> {
    use std::cmp::Ordering;
    let ordem = match (a, b) {
        (Val::Inteiro(x), Val::Inteiro(y)) => Some(x.cmp(y)),
        (Val::Texto(x), Val::Texto(y)) => Some(x.cmp(y)),
        (Val::Caractere(x), Val::Caractere(y)) => Some(x.cmp(y)),
        _ => match (numero(a), numero(b)) {
            (Some(x), Some(y)) => x.partial_cmp(&y),
            _ => None,
        },
    };
    let r = match op {
        "==" => ordem.map(|o| o == Ordering::Equal).unwrap_or(a == b),
        "!=" => !ordem.map(|o| o == Ordering::Equal).unwrap_or(a == b),
        _ => {
            let Some(o) = ordem else {
                return Err(format!("não sei comparar estes valores com `{op}`"));
            };
            match op {
                "<" => o == Ordering::Less,
                "<=" => o != Ordering::Greater,
                ">" => o == Ordering::Greater,
                _ => o != Ordering::Less,
            }
        }
    };
    Ok(Val::Logico(r))
}

fn aritmetica(op: &str, a: &Val, b: &Val) -> Result<Val, String> {
    if let (Val::Inteiro(x), Val::Inteiro(y)) = (a, b) {
        let r = match op {
            "+" => x.checked_add(*y),
            "-" => x.checked_sub(*y),
            "*" => x.checked_mul(*y),
            "/" | "%" if *y == 0 => return Err("divisão por zero".into()),
            "/" => x.checked_div(*y),
            _ => x.checked_rem(*y),
        };
        return r
            .map(Val::Inteiro)
            .ok_or_else(|| "o resultado não cabe num inteiro".into());
    }
    if op == "+" {
        if let Val::Texto(x) = a {
            return Ok(Val::Texto(format!("{x}{}", mostrar(b, &HashMap::new()))));
        }
    }
    match (numero(a), numero(b)) {
        (Some(x), Some(y)) => Ok(Val::Real(match op {
            "+" => x + y,
            "-" => x - y,
            "*" => x * y,
            "/" => x / y,
            _ => x % y,
        })),
        _ => Err(format!("`{op}` só vale para números")),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn expressoes() {
        let locais = vec![
            (
                gandr_vm::Txt::from("i"),
                Visto::Simples {
                    texto: "3".into(),
                    tipo: "inteiro",
                },
            ),
            (gandr_vm::Txt::from("v"), Visto::Ref(1)),
            (
                gandr_vm::Txt::from("nome"),
                Visto::Simples {
                    texto: "\"Ana\"".into(),
                    tipo: "texto",
                },
            ),
        ];
        let caixa = Caixa::Vetor(vec![
            Visto::Simples {
                texto: "10".into(),
                tipo: "inteiro",
            },
            Visto::Simples {
                texto: "20".into(),
                tipo: "inteiro",
            },
        ]);
        let mut montao = HashMap::new();
        montao.insert(1, caixa);
        let e = Escopo {
            locais: &locais,
            globais: &[],
            montao: &montao,
        };
        assert_eq!(avaliar("i * 2 + 1", &e), Ok(Val::Inteiro(7)));
        assert_eq!(avaliar("i == 3 e não falso", &e), Ok(Val::Logico(true)));
        assert_eq!(avaliar("v[1]", &e), Ok(Val::Inteiro(20)));
        assert_eq!(avaliar("v[-1] > v[0]", &e), Ok(Val::Logico(true)));
        assert_eq!(avaliar("v.tamanho", &e), Ok(Val::Inteiro(2)));
        assert_eq!(avaliar("nome == \"Ana\"", &e), Ok(Val::Logico(true)));
        assert!(avaliar("x + 1", &e).is_err());
        assert!(avaliar("escreva(1);", &e).is_err());
    }
}
