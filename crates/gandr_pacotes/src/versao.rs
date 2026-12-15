//! Versões semânticas (`1.4.2`, `2.0.0-alfa.1`) e requisitos de versão.
//!
//! Requisitos aceitos (podem ser combinados com vírgula ou espaço, que valem
//! como "e", e com `||`, que vale como "ou"):
//!
//! | Escrita            | Quer dizer                         |
//! |--------------------|------------------------------------|
//! | `^1.2.3`           | `>=1.2.3, <2.0.0` (compatível)     |
//! | `^0.2.3`           | `>=0.2.3, <0.3.0`                  |
//! | `~1.2.3`           | `>=1.2.3, <1.3.0` (só correções)   |
//! | `1.2.3`, `=1.2.3`  | exatamente 1.2.3                   |
//! | `1.2`, `1.2.x`     | `>=1.2.0, <1.3.0`                  |
//! | `>=1.0, <2.0`      | intervalo                          |
//! | `1.0.0 - 1.4.0`    | intervalo com as duas pontas       |
//! | `*`                | qualquer versão                    |
//!
//! Versões de pré-lançamento (`1.0.0-beta`) só entram quando o requisito
//! cita uma pré-versão do mesmo número (`>=1.0.0-alfa`), como no npm e no
//! Cargo: quem pede `^1.0` não recebe uma versão de teste sem querer.

use std::cmp::Ordering;
use std::fmt;

/// Um identificador da parte de pré-lançamento.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Ident {
    Numero(u64),
    Texto(String),
}

impl Ord for Ident {
    fn cmp(&self, outro: &Self) -> Ordering {
        match (self, outro) {
            (Ident::Numero(a), Ident::Numero(b)) => a.cmp(b),
            (Ident::Numero(_), Ident::Texto(_)) => Ordering::Less,
            (Ident::Texto(_), Ident::Numero(_)) => Ordering::Greater,
            (Ident::Texto(a), Ident::Texto(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for Ident {
    fn partial_cmp(&self, outro: &Self) -> Option<Ordering> {
        Some(self.cmp(outro))
    }
}

/// Versão semântica `MAIOR.MENOR.CORREÇÃO[-pré]` (metadados `+...` são lidos
/// e ignorados, como manda a especificação).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Versao {
    pub maior: u64,
    pub menor: u64,
    pub correcao: u64,
    pub pre: Vec<Ident>,
}

impl Versao {
    pub fn nova(maior: u64, menor: u64, correcao: u64) -> Versao {
        Versao {
            maior,
            menor,
            correcao,
            pre: Vec::new(),
        }
    }

    /// Lê `1.2.3` ou `1.2.3-beta.2` (com os três números).
    pub fn ler(texto: &str) -> Result<Versao, String> {
        let t = texto.trim();
        let erro = || {
            format!("`{t}` não é uma versão; escreva três números separados por ponto, como 1.0.0")
        };
        let t_sem_meta = t.split('+').next().unwrap_or("");
        let (nums, pre) = match t_sem_meta.split_once('-') {
            Some((n, p)) => (n, Some(p)),
            None => (t_sem_meta, None),
        };
        let partes: Vec<&str> = nums.split('.').collect();
        if partes.len() != 3 {
            return Err(erro());
        }
        let mut n = [0u64; 3];
        for (i, p) in partes.iter().enumerate() {
            n[i] = numero(p).ok_or_else(erro)?;
        }
        let mut v = Versao::nova(n[0], n[1], n[2]);
        if let Some(p) = pre {
            if p.is_empty() {
                return Err(erro());
            }
            for id in p.split('.') {
                if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                    return Err(erro());
                }
                v.pre.push(match numero(id) {
                    Some(x) => Ident::Numero(x),
                    None => Ident::Texto(id.to_string()),
                });
            }
        }
        Ok(v)
    }

    /// Lê uma etiqueta do Git (`v1.2.0` ou `1.2.0`).
    pub fn de_etiqueta(etiqueta: &str) -> Option<Versao> {
        let t = etiqueta.trim();
        let t = t.strip_prefix(['v', 'V']).unwrap_or(t);
        Versao::ler(t).ok()
    }

    pub fn eh_pre(&self) -> bool {
        !self.pre.is_empty()
    }

    fn mesmo_numero(&self, o: &Versao) -> bool {
        (self.maior, self.menor, self.correcao) == (o.maior, o.menor, o.correcao)
    }
}

fn numero(t: &str) -> Option<u64> {
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit()) || (t.len() > 1 && t.starts_with('0'))
    {
        return None;
    }
    t.parse().ok()
}

impl Ord for Versao {
    fn cmp(&self, o: &Self) -> Ordering {
        (self.maior, self.menor, self.correcao)
            .cmp(&(o.maior, o.menor, o.correcao))
            .then_with(|| match (self.pre.is_empty(), o.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&o.pre),
            })
    }
}

impl PartialOrd for Versao {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl fmt::Display for Versao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.maior, self.menor, self.correcao)?;
        for (i, p) in self.pre.iter().enumerate() {
            f.write_str(if i == 0 { "-" } else { "." })?;
            match p {
                Ident::Numero(n) => write!(f, "{n}")?,
                Ident::Texto(t) => f.write_str(t)?,
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Igual,
    Maior,
    MaiorIgual,
    Menor,
    MenorIgual,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Comparador {
    op: Op,
    versao: Versao,
}

impl Comparador {
    fn aceita(&self, v: &Versao) -> bool {
        match self.op {
            Op::Igual => v == &self.versao,
            Op::Maior => v > &self.versao,
            Op::MaiorIgual => v >= &self.versao,
            Op::Menor => v < &self.versao,
            Op::MenorIgual => v <= &self.versao,
        }
    }
}

/// Um requisito de versão, como `^1.2` ou `>=1.0, <2.0`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Requisito {
    texto: String,
    /// "ou" de "e"s.
    alternativas: Vec<Vec<Comparador>>,
}

/// Uma versão escrita pela metade: `1`, `1.2`, `1.2.x`, `1.2.3-beta`.
struct Parcial {
    numeros: Vec<u64>,
    pre: Vec<Ident>,
}

impl Parcial {
    fn ler(t: &str) -> Option<Parcial> {
        let t_sem_meta = t.split('+').next().unwrap_or("");
        let (nums, pre) = match t_sem_meta.split_once('-') {
            Some((n, p)) => (n, Some(p)),
            None => (t_sem_meta, None),
        };
        let mut numeros = Vec::new();
        let mut curinga = false;
        for p in nums.split('.') {
            if matches!(p, "x" | "X" | "*") {
                curinga = true;
                continue;
            }
            if curinga {
                return None;
            }
            numeros.push(numero(p)?);
        }
        if numeros.len() > 3 || nums.split('.').count() > 3 {
            return None;
        }
        let mut parcial = Parcial {
            numeros,
            pre: Vec::new(),
        };
        if let Some(p) = pre {
            if parcial.numeros.len() != 3 {
                return None;
            }
            parcial.pre = Versao::ler(&format!("0.0.0-{p}")).ok()?.pre;
        }
        Some(parcial)
    }

    fn piso(&self) -> Versao {
        let n = |i: usize| self.numeros.get(i).copied().unwrap_or(0);
        Versao {
            maior: n(0),
            menor: n(1),
            correcao: n(2),
            pre: self.pre.clone(),
        }
    }

    /// Primeira versão acima de tudo o que a parcial cobre (`1.2` -> `1.3.0`).
    fn teto(&self) -> Option<Versao> {
        let n = &self.numeros;
        match n.len() {
            0 => None,
            1 => Some(Versao::nova(n[0] + 1, 0, 0)),
            2 => Some(Versao::nova(n[0], n[1] + 1, 0)),
            _ => Some(Versao::nova(n[0], n[1], n[2] + 1)),
        }
    }
}

impl Requisito {
    /// Qualquer versão (`*`).
    pub fn qualquer() -> Requisito {
        Requisito::ler("*").expect("`*` é um requisito válido")
    }

    /// `^versão`, o requisito que `gandr pacote adicionar` escreve.
    pub fn compativel(v: &Versao) -> Requisito {
        Requisito::ler(&format!("^{v}")).expect("versão válida dá requisito válido")
    }

    pub fn ler(texto: &str) -> Result<Requisito, String> {
        let t = texto.trim();
        let erro = |m: &str| format!("requisito de versão `{t}` inválido: {m}");
        let mut alternativas = Vec::new();
        for alt in t.split("||") {
            let pedacos = juntar_operadores(alt);
            let mut cmps = Vec::new();
            let mut i = 0;
            while i < pedacos.len() {
                // intervalo com hífen: `1.0.0 - 2.0.0`
                if pedacos.get(i + 1).map(String::as_str) == Some("-") {
                    let a = Parcial::ler(&pedacos[i]).ok_or_else(|| erro("versão mal escrita"))?;
                    let b = pedacos
                        .get(i + 2)
                        .and_then(|x| Parcial::ler(x))
                        .ok_or_else(|| erro("falta a versão depois do `-`"))?;
                    cmps.push(Comparador {
                        op: Op::MaiorIgual,
                        versao: a.piso(),
                    });
                    match (b.numeros.len(), b.teto()) {
                        (3, _) => cmps.push(Comparador {
                            op: Op::MenorIgual,
                            versao: b.piso(),
                        }),
                        (_, Some(teto)) => cmps.push(Comparador {
                            op: Op::Menor,
                            versao: teto,
                        }),
                        _ => {}
                    }
                    i += 3;
                    continue;
                }
                comparadores(&pedacos[i], &mut cmps).map_err(|m| erro(&m))?;
                i += 1;
            }
            if alt.trim().is_empty() && t != "*" && !t.is_empty() {
                return Err(erro("há um `||` sem nada de um dos lados"));
            }
            alternativas.push(cmps);
        }
        Ok(Requisito {
            texto: t.to_string(),
            alternativas,
        })
    }

    /// A versão atende ao requisito?
    pub fn aceita(&self, v: &Versao) -> bool {
        self.alternativas.iter().any(|cmps| {
            cmps.iter().all(|c| c.aceita(v))
                && (!v.eh_pre()
                    || cmps
                        .iter()
                        .any(|c| c.versao.eh_pre() && c.versao.mesmo_numero(v)))
        })
    }

    /// O requisito é uma versão exata (`=1.2.3` ou `1.2.3`)?
    pub fn exata(&self) -> Option<&Versao> {
        match self.alternativas.as_slice() {
            [cmps] => match cmps.as_slice() {
                [Comparador {
                    op: Op::Igual,
                    versao,
                }] => Some(versao),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn texto(&self) -> &str {
        &self.texto
    }
}

impl fmt::Display for Requisito {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.texto)
    }
}

/// Separa um requisito em pedaços, juntando o operador ao número que vem
/// depois (`>= 1.0` vira `>=1.0`).
fn juntar_operadores(t: &str) -> Vec<String> {
    let mut pedacos: Vec<String> = Vec::new();
    let mut pendente = String::new();
    for p in t.split([',', ' ', '\t']).filter(|p| !p.is_empty()) {
        if p.chars().all(|c| "<>=^~".contains(c)) {
            pendente.push_str(p);
            continue;
        }
        pedacos.push(format!("{pendente}{p}"));
        pendente.clear();
    }
    if !pendente.is_empty() {
        pedacos.push(pendente);
    }
    pedacos
}

fn comparadores(p: &str, cmps: &mut Vec<Comparador>) -> Result<(), String> {
    let (op, resto) = ["<=", ">=", "<", ">", "=", "^", "~"]
        .iter()
        .find_map(|o| p.strip_prefix(o).map(|r| (*o, r)))
        .unwrap_or(("", p));
    if op.is_empty() && matches!(resto, "*" | "x" | "X") {
        return Ok(());
    }
    let parcial = Parcial::ler(resto).ok_or_else(|| {
        if resto.is_empty() {
            format!("falta a versão depois de `{op}`")
        } else {
            format!("`{resto}` não é uma versão")
        }
    })?;
    let piso = parcial.piso();
    let mut push = |op: Op, versao: Versao| cmps.push(Comparador { op, versao });
    let completa = parcial.numeros.len() == 3;
    match op {
        "^" => {
            push(Op::MaiorIgual, piso.clone());
            let n = &parcial.numeros;
            let teto = if n.is_empty() {
                None
            } else if n[0] > 0 || n.len() == 1 {
                Some(Versao::nova(n[0] + 1, 0, 0))
            } else if n[1] > 0 || n.len() == 2 {
                Some(Versao::nova(0, n[1] + 1, 0))
            } else {
                Some(Versao::nova(0, 0, n[2] + 1))
            };
            if let Some(t) = teto {
                push(Op::Menor, t);
            }
        }
        "~" => {
            push(Op::MaiorIgual, piso.clone());
            let n = &parcial.numeros;
            let teto = match n.len() {
                0 => None,
                1 => Some(Versao::nova(n[0] + 1, 0, 0)),
                _ => Some(Versao::nova(n[0], n[1] + 1, 0)),
            };
            if let Some(t) = teto {
                push(Op::Menor, t);
            }
        }
        "" | "=" => {
            if completa {
                push(Op::Igual, piso);
            } else {
                push(Op::MaiorIgual, piso);
                if let Some(t) = parcial.teto() {
                    push(Op::Menor, t);
                }
            }
        }
        ">=" => push(Op::MaiorIgual, piso),
        "<" => push(Op::Menor, piso),
        ">" => {
            if completa {
                push(Op::Maior, piso);
            } else if let Some(t) = parcial.teto() {
                push(Op::MaiorIgual, t);
            }
        }
        "<=" => {
            if completa {
                push(Op::MenorIgual, piso);
            } else if let Some(t) = parcial.teto() {
                push(Op::Menor, t);
            }
        }
        _ => unreachable!(),
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn v(t: &str) -> Versao {
        Versao::ler(t).unwrap()
    }

    fn aceita(req: &str, ver: &str) -> bool {
        Requisito::ler(req).unwrap().aceita(&v(ver))
    }

    #[test]
    fn le_e_escreve_versoes() {
        assert_eq!(v("1.2.3").to_string(), "1.2.3");
        assert_eq!(v("1.0.0-alfa.1").to_string(), "1.0.0-alfa.1");
        assert_eq!(v("1.0.0+build.5").to_string(), "1.0.0");
        for ruim in [
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "a.b.c",
            "1.2.3-",
            "1.2.3-a..b",
            "",
        ] {
            assert!(Versao::ler(ruim).is_err(), "{ruim}");
        }
        assert_eq!(Versao::de_etiqueta("v2.1.0"), Some(v("2.1.0")));
        assert_eq!(Versao::de_etiqueta("versao-boa"), None);
    }

    #[test]
    fn ordena_como_a_especificacao() {
        let mut lista: Vec<Versao> = [
            "1.0.0",
            "1.0.0-rc.1",
            "1.0.0-beta.11",
            "1.0.0-beta.2",
            "1.0.0-beta",
            "1.0.0-alfa.beta",
            "1.0.0-alfa.1",
            "1.0.0-alfa",
            "0.9.10",
            "0.9.9",
            "2.0.0",
        ]
        .iter()
        .map(|t| v(t))
        .collect();
        lista.sort();
        let texto: Vec<String> = lista.iter().map(Versao::to_string).collect();
        assert_eq!(
            texto,
            [
                "0.9.9",
                "0.9.10",
                "1.0.0-alfa",
                "1.0.0-alfa.1",
                "1.0.0-alfa.beta",
                "1.0.0-beta",
                "1.0.0-beta.2",
                "1.0.0-beta.11",
                "1.0.0-rc.1",
                "1.0.0",
                "2.0.0"
            ]
        );
    }

    #[test]
    fn circunflexo_e_til() {
        assert!(aceita("^1.2.3", "1.2.3"));
        assert!(aceita("^1.2.3", "1.9.0"));
        assert!(!aceita("^1.2.3", "2.0.0"));
        assert!(!aceita("^1.2.3", "1.2.2"));
        assert!(aceita("^0.2.3", "0.2.9"));
        assert!(!aceita("^0.2.3", "0.3.0"));
        assert!(aceita("^0.0.3", "0.0.3"));
        assert!(!aceita("^0.0.3", "0.0.4"));
        assert!(aceita("^1", "1.7.0"));
        assert!(aceita("^0", "0.7.0"));
        assert!(!aceita("^0", "1.0.0"));
        assert!(aceita("~1.2.3", "1.2.9"));
        assert!(!aceita("~1.2.3", "1.3.0"));
        assert!(aceita("~1", "1.9.9"));
    }

    #[test]
    fn exatas_parciais_e_intervalos() {
        assert!(aceita("1.2.3", "1.2.3"));
        assert!(!aceita("1.2.3", "1.2.4"));
        assert!(aceita("=1.2.3", "1.2.3"));
        assert_eq!(Requisito::ler("=1.2.3").unwrap().exata(), Some(&v("1.2.3")));
        assert!(aceita("1.2", "1.2.7"));
        assert!(aceita("1.x", "1.9.0"));
        assert!(!aceita("1.2.x", "1.3.0"));
        assert!(aceita(">=1.0, <2.0", "1.5.0"));
        assert!(!aceita(">=1.0, <2.0", "2.0.0"));
        assert!(aceita(">= 1.0 < 2.0", "1.0.0"));
        assert!(aceita(">1.2", "1.3.0"));
        assert!(!aceita(">1.2", "1.2.9"));
        assert!(aceita("<=1.2", "1.2.9"));
        assert!(aceita("1.0.0 - 1.4.0", "1.4.0"));
        assert!(!aceita("1.0.0 - 1.4.0", "1.4.1"));
        assert!(aceita("1.0 - 1.4", "1.4.9"));
        assert!(aceita("^1.0 || ^3.0", "3.1.0"));
        assert!(!aceita("^1.0 || ^3.0", "2.1.0"));
        assert!(aceita("*", "7.0.0"));
    }

    #[test]
    fn pre_versoes_so_quando_pedidas() {
        assert!(!aceita("^1.0.0", "1.1.0-beta"));
        assert!(!aceita("*", "1.0.0-beta"));
        assert!(aceita(">=1.0.0-alfa", "1.0.0-beta"));
        assert!(!aceita(">=1.0.0-alfa", "1.0.1-beta"));
        assert!(aceita(">=1.0.0-alfa", "1.0.1"));
        assert!(aceita("=2.0.0-rc.1", "2.0.0-rc.1"));
    }

    #[test]
    fn recusa_requisitos_mal_escritos() {
        for ruim in [">=", "^a.b", "1.2.3.4", "^1 ||", "1.x.3", ">=1.0 -"] {
            assert!(Requisito::ler(ruim).is_err(), "{ruim}");
        }
    }
}
