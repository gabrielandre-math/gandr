//! A biblioteca do Gandr no Java e no C#.
//!
//! As funções e os métodos que têm uma forma direta no alvo (`escreva`,
//! `matemática.seno`) saem nela. O resto chama a biblioteca de apoio, que
//! segue a do Python e a do JavaScript: `texto.maiúsculo` vira
//! `Gandr.texto_maiúsculo(t)`, `leia.inteiro` vira `Gandr.leia_inteiro()`.

use super::*;
use crate::biblioteca::{funcao_metodo, implementada};

/// As funções públicas do `Gandr.java` (`rede_obter`, `texto_maiúsculo`).
fn funcoes_java() -> &'static std::collections::HashSet<String> {
    static F: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        let mut r = std::collections::HashSet::new();
        for l in crate::java::APOIO_JAVA.lines() {
            let l = l.trim_start();
            if !l.starts_with("public static ") {
                continue;
            }
            if let Some(i) = l.find('(') {
                if let Some(nome) = l[..i].split_whitespace().last() {
                    r.insert(nome.to_string());
                }
            }
        }
        r
    })
}

impl<'a> Emissor<'a> {
    /// O apoio do alvo tem esta função ou este método? No Java vale a lista
    /// das funções de `Gandr.java`, que vai além da comum aos três apoios.
    pub(crate) fn tem_apoio(&self, nome: &str) -> bool {
        implementada(nome)
            || (self.java() && funcoes_java().contains(&funcao_metodo(nome).replace('.', "_")))
    }

    fn apoio(&self, f: &str) -> String {
        format!("Gandr.{f}")
    }

    /// Um argumento para um parâmetro do apoio (sempre em caixa: o apoio é genérico).
    pub(crate) fn arg_apoio(&mut self, x: &Expr) -> String {
        if let Some(&qualquer) = self.espalhados.get(&x.id) {
            return self.espalhar_apoio(x, qualquer);
        }
        // uma classe usada como valor (como em `afirmar.lança(f, ErroDeSaldo)`)
        if self.java() {
            if let ExprK::Nome(n) = &x.tipo {
                let local = matches!(self.a.refs.get(&x.id), Some(Ref::Local(_)));
                if !local
                    && (self.classes.contains_key(n.as_str()) || ERROS_JAVA.contains(&n.as_str()))
                {
                    return format!("{}.class", self.nome_classe(n));
                }
            }
        }
        if let Some(c) = self.lugares.get(&x.id) {
            return c.s.clone();
        }
        let c = self.ecx(x);
        // uma função anônima solta como `Object` precisa do tipo
        let solta = matches!(x.tipo, ExprK::Lambda(_))
            || self.a.conversoes.contains_key(&x.id) && c.contains("->");
        if self.java() && solta && !c.starts_with("Gandr.converter(") {
            let tc = self.tjc(&self.tipo_no_lugar(x));
            return format!("(({tc}) {c})");
        }
        c
    }

    /// `...lista` num parâmetro variádico do apoio: o vetor do Java
    /// (`lista.toArray(new Long[0])`) ou o do C# (`lista.ToArray()`).
    fn espalhar_apoio(&mut self, x: &Expr, qualquer: bool) -> String {
        let c = self.exp(x, P_PRIM);
        if !self.java() {
            return format!("{c}.ToArray()");
        }
        if qualquer {
            return format!("{c}.toArray()");
        }
        let el = match self.tipo(x) {
            Tipo::Vetor(t) => *t,
            _ => Tipo::Qualquer,
        };
        let t = self.tjc(&el);
        // sem os genéricos: `new List<Long>[0]` não existe no Java
        let t = t.split('<').next().unwrap_or("Object").to_string();
        format!("{c}.toArray(new {t}[0])")
    }

    /// Os argumentos, com `null` no lugar dos ausentes do meio e sem os do fim.
    fn args_apoio(&mut self, v: &[Option<&Expr>]) -> Vec<String> {
        let mut fim = v.len();
        while fim > 0 && v[fim - 1].is_none() {
            fim -= 1;
        }
        let mut r = Vec::new();
        for x in &v[..fim] {
            match x {
                Some(x) => {
                    let s = self.arg_apoio(x);
                    r.push(s);
                }
                None => r.push("null".into()),
            }
        }
        r
    }

    /// Os argumentos que são funções com resultado vão para um lugar que pede
    /// funções sem resultado, como em `v.paraCada(x => conta.depositar(x))`.
    fn fixar_acoes(&mut self, v: &[Option<&Expr>]) {
        for x in v.iter().flatten() {
            if let Some(c) = self.sem_resultado(x, true) {
                self.lugares.insert(x.id, Cod::prim(c));
            }
        }
    }

    fn chamar_apoio(&mut self, f: &str, pre: Option<String>, v: &[Option<&Expr>]) -> Cod {
        let mut a = Vec::new();
        if let Some(p) = pre {
            a.push(p);
        }
        if matches!(f, "paraCada" | "vetor_paraCada") {
            self.fixar_acoes(v);
        }
        a.extend(self.args_apoio(v));
        // um `null` sozinho num `Object...` viraria o próprio vetor de argumentos
        if self.java() && a.len() == 1 && a[0] == "null" {
            a[0] = "(Object) null".into();
        }
        Cod::prim(format!("{}({})", self.apoio(f), a.join(", ")))
    }

    fn eh_grande_vetor(&self, x: &Expr) -> bool {
        matches!(self.tipo(x), Tipo::Vetor(e) if matches!(*e, Tipo::Grande))
    }

    fn eh_decimal_vetor(&self, x: &Expr) -> bool {
        matches!(self.tipo(x), Tipo::Vetor(t) if matches!(*t, Tipo::Decimal))
    }

    fn eh_real_vetor(&self, x: &Expr) -> bool {
        match self.tipo(x) {
            Tipo::Vetor(e) => matches!(*e, Tipo::Real),
            _ => false,
        }
    }

    fn escreva(&mut self, v: &[Option<&Expr>], args: &[Arg]) -> Cod {
        let java = self.java();
        let mut sep = None;
        let mut fim = None;
        for a in args {
            if let Some((n, _)) = &a.nome {
                match n.as_str() {
                    "separador" => sep = Some(&a.valor),
                    "fim" => fim = Some(&a.valor),
                    _ => {}
                }
            }
        }
        let sep = match sep {
            Some(s) => self.exp(s, P_SOMA + 1),
            None => "\" \"".into(),
        };
        let mut partes = Vec::new();
        for x in v.iter().flatten() {
            if self.espalhados.contains_key(&x.id) {
                // `escreva(...lista)`: cada item, com o separador entre eles
                let l = self.exp(x, P_PRIM);
                partes.push(Cod::prim(if java {
                    format!("{l}.stream().map(Gandr::texto).collect(Collectors.joining({sep}))")
                } else {
                    format!("string.Join({sep}, {l}.Select(Gandr.Texto))")
                }));
                continue;
            }
            let c = self.como_texto(x);
            partes.push(c);
        }
        let saida = if java { "System.out" } else { "Console" };
        let (println, print) = if java {
            ("println", "print")
        } else {
            ("WriteLine", "Write")
        };
        let corpo = match partes.len() {
            0 => String::new(),
            1 => {
                let c = partes.remove(0);
                // `println(char)` e `println(long)` escrevem como o Gandr
                c.s
            }
            _ => {
                let t: Vec<String> = partes.iter().map(|c| c.em(P_SOMA + 1)).collect();
                let primeira_texto = v
                    .iter()
                    .flatten()
                    .next()
                    .is_some_and(|x| matches!(self.tipo(x), Tipo::Texto));
                let j = t.join(&format!(" + {sep} + "));
                if primeira_texto || sep.starts_with('"') {
                    j
                } else {
                    format!("\"\" + {j}")
                }
            }
        };
        match fim {
            None => Cod::prim(format!("{saida}.{println}({corpo})")),
            Some(f) => {
                let f = self.exp(f, P_SOMA + 1);
                if corpo.is_empty() {
                    Cod::prim(format!("{saida}.{print}({f})"))
                } else {
                    Cod::prim(format!("{saida}.{print}({corpo} + {f})"))
                }
            }
        }
    }

    /// Uma função da biblioteca (`escreva`, `leia.inteiro`, `matemática.seno`).
    pub fn nativa(
        &mut self,
        e: &Expr,
        nome: &str,
        v: &[Option<&Expr>],
        args: &[Arg],
    ) -> Option<Cod> {
        let _ = e;
        let java = self.java();
        let a0 = v.first().copied().flatten();
        let a1 = v.get(1).copied().flatten();
        let m = |f: &str| -> String {
            if java {
                format!("Math.{f}")
            } else {
                format!("Math.{}", super::poo::pascal(f))
            }
        };
        let um = |s: &mut Self, f: &str| -> Option<Cod> {
            let x = a0?;
            let a = s.para(x, &Tipo::Real);
            Some(Cod::prim(format!("{f}({a})")))
        };
        match nome {
            "escreva" => return Some(self.escreva(v, args)),
            // fora do domínio o `Math` do Java dá NaN, e o Gandr avisa com um erro
            "raiz" if java => return um(self, "Gandr.raiz"),
            "matematica.raiz" if java => return um(self, "Gandr.matematica_raiz"),
            "matematica.arcoSeno" if java => return um(self, "Gandr.matematica_arcoSeno"),
            "matematica.arcoCosseno" if java => {
                return um(self, "Gandr.matematica_arcoCosseno");
            }
            "matematica.log10" if java => return um(self, "Gandr.matematica_log10"),
            "matematica.raiz" | "raiz" => return um(self, &m("sqrt")),
            "matematica.seno" => return um(self, &m("sin")),
            "matematica.cosseno" => return um(self, &m("cos")),
            "matematica.tangente" => return um(self, &m("tan")),
            "matematica.arcoSeno" => return um(self, &m("asin")),
            "matematica.arcoCosseno" => return um(self, &m("acos")),
            "matematica.arcoTangente" => return um(self, &m("atan")),
            "matematica.exp" => return um(self, &m("exp")),
            "matematica.log10" => return um(self, &m("log10")),
            "matematica.radianos" if java => return um(self, "Math.toRadians"),
            "matematica.graus" if java => return um(self, "Math.toDegrees"),
            "matematica.arcoTangente2" => {
                let a = self.para(a0?, &Tipo::Real);
                let b = self.para(a1?, &Tipo::Real);
                return Some(Cod::prim(format!("{}({a}, {b})", m("atan2"))));
            }
            "absoluto" | "matematica.absoluto"
                if matches!(self.tipo(a0?), Tipo::Inteiro | Tipo::Real) =>
            {
                let a = self.e(a0?);
                return Some(Cod::prim(format!("{}({a})", m("abs"))));
            }
            "absoluto" | "matematica.absoluto" if matches!(self.tipo(a0?), Tipo::Grande) => {
                let a = self.exp(a0?, super::P_PRIM);
                return Some(Cod::prim(if self.java() {
                    format!("{a}.abs()")
                } else {
                    format!("BigInteger.Abs({a})")
                }));
            }
            "somar" if self.eh_grande_vetor(a0?) => {
                return Some(self.chamar_apoio("somarGrandes", None, v));
            }
            "somar" if self.eh_real_vetor(a0?) => {
                return Some(self.chamar_apoio("somarReais", None, v));
            }
            "decimal" if java => {
                let x = a0?;
                return Some(Cod::prim(self.decimal_de(x)));
            }
            "somar" if java && self.eh_decimal_vetor(a0?) => {
                return Some(self.chamar_apoio("somarDecimais", None, v));
            }
            "tamanho" => {
                return Some(self.chamar_apoio("tamanho", None, v));
            }
            "potencia" | "matematica.potencia" => {
                let ta = self.tipo(a0?);
                let tb = self.tipo(a1?);
                let reais = self.a.para_real.contains(&a0?.id)
                    || matches!(ta, Tipo::Real)
                    || matches!(tb, Tipo::Real);
                if reais {
                    let a = self.para(a0?, &Tipo::Real);
                    let b = self.para(a1?, &Tipo::Real);
                    if java && nome == "matematica.potencia" {
                        return Some(Cod::prim(format!("Gandr.matematica_potencia({a}, {b})")));
                    }
                    return Some(Cod::prim(format!("{}({a}, {b})", m("pow"))));
                }
                let a = self.e(a0?);
                let b = self.e(a1?);
                let f = if java {
                    "Gandr.potencia"
                } else {
                    "Gandr.Potencia"
                };
                return Some(Cod::prim(format!("{f}({a}, {b})")));
            }
            _ => {}
        }
        if !self.tem_apoio(nome) {
            return None;
        }
        let f = funcao_metodo(nome).replace('.', "_");
        Some(self.chamar_apoio(&f, None, v))
    }

    /// Um método da biblioteca (`t.maiúsculo()`, `v.adicionar(x)`); `chave`
    /// é `receptor.nome`.
    pub fn metodo(
        &mut self,
        e: &Expr,
        chave: &str,
        objeto: &Expr,
        v: &[Option<&Expr>],
    ) -> Option<Cod> {
        let _ = e;
        if !self.tem_apoio(chave) {
            return None;
        }
        let (rec, nome) = chave.split_once('.')?;
        let obj = self.ecx(objeto);
        if let Tipo::Vetor(t) | Tipo::Conjunto(t) | Tipo::Dicionario(_, t) = self.tipo(objeto) {
            if matches!(&*t, Tipo::Funcao(_, r) if matches!(**r, Tipo::Vazio)) {
                self.fixar_acoes(v);
            }
        }
        let f = match (rec, nome) {
            ("vetor", "somar") if self.eh_real_vetor(objeto) => "vetor_somarReais".to_string(),
            ("vetor", "somar") if self.eh_grande_vetor(objeto) => "somarGrandes".to_string(),
            ("vetor", "media") if self.eh_real_vetor(objeto) => "vetor_mediaReais".to_string(),
            _ => funcao_metodo(chave),
        };
        Some(self.chamar_apoio(&f, Some(obj), v))
    }

    /// Uma função da biblioteca usada como valor (`matemática.pi`, `escreva`
    /// passado para `paraCada`).
    pub fn nativa_valor(&mut self, nome: &str) -> Option<Cod> {
        let java = self.java();
        match nome {
            "matematica.pi" => return Some(Cod::prim("Math.PI")),
            "matematica.e" => return Some(Cod::prim("Math.E")),
            "matematica.infinito" => {
                return Some(Cod::prim(if java {
                    "Double.POSITIVE_INFINITY"
                } else {
                    "double.PositiveInfinity"
                }))
            }
            "escreva" if java => return Some(Cod::prim("Gandr::escreva")),
            "escreva" => return Some(Cod::prim("Gandr.escreva")),
            _ => {}
        }
        if !self.tem_apoio(nome) {
            return None;
        }
        let f = funcao_metodo(nome).replace('.', "_");
        if java {
            Some(Cod::prim(format!("Gandr::{f}")))
        } else {
            Some(Cod::prim(format!("Gandr.{f}")))
        }
    }
}

/// As classes de erro da biblioteca, que o apoio do Java define.
pub(super) const ERROS_JAVA: &[&str] = &[
    "Erro",
    "ErroDeValor",
    "ErroDeTipo",
    "ErroDeIndice",
    "ErroDeChave",
    "ErroDeConversao",
    "ErroAritmetico",
    "ErroDeNulo",
    "ErroDeArquivo",
    "ErroDeAssercao",
    "ErroNaoImplementado",
];
