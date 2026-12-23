//! Expressões do Java e do C#.

use super::*;
use gandr_semantica::{FonteArg, TesteTipo, NATIVAS};

impl<'a> Emissor<'a> {
    pub fn e(&mut self, e: &Expr) -> String {
        self.ex(e).s
    }

    /// A expressão com parênteses se a precedência dela for menor que `min`.
    pub fn exp(&mut self, e: &Expr, min: u8) -> String {
        self.ex(e).em(min)
    }

    /// A expressão num lugar que guarda um valor em caixa (`Long`, `Object`,
    /// argumento de um genérico): o literal `5` vira `5L`, o `size()` vira `long`.
    pub fn ecx(&mut self, e: &Expr) -> String {
        let c = self.ex(e);
        self.caixa(c)
    }

    pub fn caixa(&self, c: Cod) -> String {
        if !self.java() || !c.int {
            return c.s;
        }
        if c.s.chars().all(|ch| ch.is_ascii_digit() || ch == '-') {
            return format!("{}L", c.s);
        }
        format!("(long) {}", c.em(P_UN))
    }

    /// A expressão convertida para um valor de `para` (num lugar de `Double`
    /// um inteiro vira `(double)`).
    pub fn para(&mut self, e: &Expr, alvo: &Tipo) -> String {
        if matches!(alvo, Tipo::Grande) {
            return self.grande(e);
        }
        if self.java() && matches!(alvo, Tipo::Decimal) {
            return self.decimal_de(e);
        }
        let c = self.ex(e);
        let t = self.tipo(e);
        match (alvo, &t) {
            (Tipo::Real, Tipo::Inteiro) if !self.a.para_real.contains(&e.id) => {
                if let ExprK::Inteiro(n) = &e.tipo {
                    return literal_real(*n as f64, self.java());
                }
                format!("(double) {}", c.em(P_UN))
            }
            (Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere, Tipo::Qualquer) => {
                self.de_qualquer(c, alvo)
            }
            (Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere, _) => c.s,
            (Tipo::Texto, Tipo::Qualquer) => {
                if self.java() {
                    format!("(String) {}", c.em(P_UN))
                } else {
                    format!("(string) {}", c.em(P_UN))
                }
            }
            (Tipo::Objeto(cl), Tipo::Qualquer)
                if !cl.nome.contains('<') && self.classes.contains_key(&*cl.nome.to_string()) =>
            {
                format!("({}) {}", self.nome_classe(&cl.nome), c.em(P_UN))
            }
            // `Classe::f` e `x -> ...` só valem onde o Java sabe a interface: num `Object` ela vai escrita
            (alvo, Tipo::Funcao(..))
                if self.java()
                    && (c.s.contains("::") || c.s.contains("->"))
                    && !matches!(alvo, Tipo::Funcao(..)) =>
            {
                self.com_interface(c, &t).s
            }
            _ => self.caixa(c),
        }
    }

    /// `Classe::f` com a interface escrita na frente (Java).
    fn com_interface(&self, c: Cod, t: &Tipo) -> Cod {
        if !matches!(t, Tipo::Funcao(..)) {
            return c;
        }
        let f = self.tj(t);
        Cod::novo(format!("({f}) {}", c.em(P_UN)), P_UN)
    }

    /// Um valor do tipo `qualquer` (um `Object`) usado onde se espera um primitivo.
    pub fn de_qualquer(&self, c: Cod, alvo: &Tipo) -> String {
        let java = self.java();
        let f = match (alvo, java) {
            (Tipo::Real, true) => "Gandr.comoReal",
            (Tipo::Inteiro, true) => "Gandr.comoInteiro",
            (Tipo::Logico, true) => "Gandr.comoLogico",
            (Tipo::Caractere, true) => "Gandr.comoCaractere",
            (Tipo::Real, false) => "Gandr.ComoReal",
            (Tipo::Inteiro, false) => "Gandr.ComoInteiro",
            (Tipo::Logico, false) => "Gandr.ComoLogico",
            (Tipo::Caractere, false) => "Gandr.ComoCaractere",
            _ => return c.s,
        };
        format!("{f}({})", c.s)
    }

    /// A classe em cujo corpo está o código (para conferir `privado` na execução).
    pub fn quem(&self) -> String {
        let c = match self.classe_atual.last() {
            Some(c) => self.nome_classe(c),
            None => self.principal.clone(),
        };
        if self.java() {
            format!("{c}.class")
        } else {
            format!("typeof({c})")
        }
    }

    /// O objeto é um valor do tipo `qualquer` (sem classe conhecida na tradução).
    pub fn dinamico(&self, objeto: &Expr) -> bool {
        if !matches!(self.tipo(objeto), Tipo::Qualquer) {
            return false;
        }
        !matches!(self.a.refs.get(&objeto.id), Some(Ref::Nativa(_)))
    }

    pub fn ex(&mut self, e: &Expr) -> Cod {
        let mut c = self.ex_cru(e);
        let t = self.tipo(e);
        if self.a.para_real.contains(&e.id) && matches!(t, Tipo::Inteiro) {
            c = match &e.tipo {
                ExprK::Inteiro(n) => Cod::prim(literal_real(*n as f64, self.java())),
                _ => Cod::novo(format!("(double) {}", c.em(P_UN)), P_UN),
            };
        }
        if let Some(f) = self.a.faixas_valor.get(&e.id).copied() {
            c = self.com_faixa(f, c, e.span);
        }
        c
    }

    pub fn com_faixa(&mut self, f: gandr_diagnosticos::numeros::Faixa, c: Cod, span: Span) -> Cod {
        if f.profundidade != 0 {
            return self.ainda_nao("um vetor de tipo com tamanho", span);
        }
        let nome = f.largura.nome();
        if self.java() {
            Cod::prim(format!("Gandr.faixa(\"{nome}\", {})", c.s))
        } else {
            Cod::prim(format!("Gandr.Faixa(\"{nome}\", {})", c.s))
        }
    }

    fn ex_cru(&mut self, e: &Expr) -> Cod {
        let java = self.java();
        match &e.tipo {
            ExprK::Inteiro(n) => {
                if *n > i32::MAX as i64 || *n < i32::MIN as i64 {
                    Cod::prim(format!("{n}L"))
                } else if *n < 0 {
                    Cod::novo(n.to_string(), P_UN).int()
                } else {
                    Cod::prim(n.to_string()).int()
                }
            }
            ExprK::Real(x) => {
                let s = literal_real(*x, java);
                if s.starts_with('-') {
                    Cod::novo(s, P_UN)
                } else {
                    Cod::prim(s)
                }
            }
            ExprK::Texto(s) => Cod::prim(literal_texto(s)),
            ExprK::Caractere(c) => Cod::prim(literal_caractere(*c)),
            ExprK::Logico(b) => Cod::prim(if *b { "true" } else { "false" }),
            ExprK::Nulo => Cod::prim("null"),
            ExprK::Grande(s) => {
                if java {
                    Cod::prim(format!("new BigInteger(\"{s}\")"))
                } else {
                    Cod::prim(format!("BigInteger.Parse(\"{s}\")"))
                }
            }
            ExprK::Interpolacao(partes) => self.interpolacao(partes),
            ExprK::Nome(n) => self.nome(e, n),
            ExprK::Vetor(itens) => self.vetor(e, itens),
            ExprK::Dicionario(pares) => self.dicionario(e, pares),
            ExprK::Conjunto(itens) => self.conjunto(e, itens),
            ExprK::Tupla(itens) => self.tupla(itens),
            ExprK::Unaria(op, x) => self.unaria(*op, x),
            ExprK::Binaria(op, a, b) => self.binaria(e, *op, a, b),
            ExprK::Comparacao(a, resto) => self.comparacao(a, resto),
            ExprK::Logica(op, a, b) => {
                let p = if *op == OpLogico::E { P_E } else { P_OU };
                let o = if *op == OpLogico::E { "&&" } else { "||" };
                let sa = self.exp(a, p);
                let sb = self.exp(b, p + 1);
                Cod::novo(format!("{sa} {o} {sb}"), p)
            }
            ExprK::Ternario(c, a, b) => {
                let sc = self.exp(c, P_OU);
                let t = self.tipo(e);
                let sa = self.para(a, &t);
                let sb = self.para(b, &t);
                let sa = self.ajustar_ramo(a, sa);
                let sb = self.ajustar_ramo(b, sb);
                Cod::novo(format!("{sc} ? {sa} : {sb}"), P_TERN)
            }
            ExprK::Coalescencia(a, b) => {
                let t = self.tipo(e);
                if java {
                    self.coalescer_java(a, b, &t)
                } else {
                    let sa = self.exp(a, P_OU + 1);
                    let sb = self.para(b, &t);
                    Cod::novo(format!("{sa} ?? {sb}"), P_OU)
                }
            }
            ExprK::Chamada { funcao, args } => self.chamada(e, funcao, args),
            ExprK::Membro { objeto, nome, .. } => self.membro(e, objeto, nome),
            ExprK::Indice(obj, i) => self.indice(e, obj, i),
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => {
                let o = self.e(objeto);
                let tupla = matches!(self.tipo(objeto), Tipo::Tupla(_));
                let i = match inicio {
                    Some(x) => self.ecx(x),
                    None => "null".into(),
                };
                let f = match fim {
                    Some(x) => self.ecx(x),
                    None => "null".into(),
                };
                let p = match passo {
                    Some(x) => Some(self.ecx(x)),
                    None if tupla => Some("null".into()),
                    None => None,
                };
                let resto = match p {
                    Some(p) => format!("{i}, {f}, {p}"),
                    None => format!("{i}, {f}"),
                };
                if java && tupla {
                    let tj = self.tj(&self.tipo(e));
                    Cod::prim(format!("(({tj}) Gandr.fatia({o}, {resto}))"))
                } else if java {
                    Cod::prim(format!("Gandr.fatia({o}, {resto})"))
                } else {
                    Cod::prim(format!("Gandr.Fatia({o}, {resto})"))
                }
            }
            ExprK::CampoTupla(x, k) => {
                let o = self.exp(x, P_PRIM);
                if java {
                    Cod::prim(format!("{o}.item{}()", k + 1)).caixa()
                } else {
                    Cod::prim(format!("{o}.Item{}", k + 1))
                }
            }
            ExprK::Desembrulhar(x) => {
                let c = self.ex(x);
                if java {
                    Cod::prim(format!("Objects.requireNonNull({})", c.s)).caixa()
                } else {
                    let t = self.tipo(x);
                    if let Tipo::Opcional(i) = &t {
                        if eh_valor_cs(i) {
                            return Cod::prim(format!("{}.Value", c.em(P_PRIM)));
                        }
                    }
                    Cod::novo(format!("{}!", c.em(P_PRIM)), P_PRIM)
                }
            }
            ExprK::Seguro { objeto, corpo } => self.seguro_(e, objeto, corpo),
            ExprK::Alvo => match self.alvos.last() {
                Some(s) => Cod::prim(s.clone()),
                None => self.ainda_nao("o `?.` fora de lugar", e.span),
            },
            ExprK::Lambda(f) => self.lambda(f, &self.tipo(e)),
            ExprK::Intervalo {
                inicio,
                fim,
                inclusivo,
                passo,
            } => {
                let i = self.e(inicio);
                let f = self.e(fim);
                let p = match passo {
                    Some(p) => self.e(p),
                    None => "1".into(),
                };
                Cod::prim(format!("new Intervalo({i}, {f}, {inclusivo}, {p})"))
            }
            ExprK::Compreensao(c) => self.compreensao(e, c),
            ExprK::Novo {
                classe,
                tipos,
                args,
                ..
            } => self.novo_(e, classe, tipos, args),
            ExprK::Eh {
                valor,
                tipo,
                negado,
            } => {
                let t = self.teste_tipo(e, valor, tipo);
                if *negado {
                    Cod::novo(format!("!({t})"), P_UN)
                } else {
                    Cod::novo(t, P_REL)
                }
            }
            ExprK::TipoDe(x) => {
                let v = self.e(x);
                if java {
                    Cod::prim(format!("Gandr.tipoDe({v})"))
                } else {
                    Cod::prim(format!("Gandr.TipoDe({v})"))
                }
            }
            ExprK::Super { nome, .. } => {
                if java {
                    Cod::prim(format!("super.{}", self.nome_membro(nome)))
                } else {
                    Cod::prim(format!("base.{}", self.nome_membro(nome)))
                }
            }
            ExprK::Regex { padrao, opcoes } if self.java() => Cod::prim(format!(
                "Gandr.regex({}, {})",
                literal_texto(padrao),
                literal_texto(opcoes)
            )),
            ExprK::Regex { .. } => self.ainda_nao("a expressão regular", e.span),
            ExprK::Laco { laco, senao } => self.laco_valor(e, laco, senao.as_deref()),
            ExprK::Tarefa(_) | ExprK::Aguardar(_) => self.ainda_nao("a tarefa assíncrona", e.span),
            ExprK::ImportarDinamico(..) => self.ainda_nao("o `importar` dinâmico", e.span),
            ExprK::Invalida => Cod::prim("null"),
        }
    }

    /// Ramo de um ternário: um literal `int` vira `long`, para os dois ramos
    /// terem o mesmo tipo.
    fn ajustar_ramo(&self, x: &Expr, s: String) -> String {
        if self.java()
            && matches!(x.tipo, ExprK::Inteiro(_))
            && matches!(self.tipo(x), Tipo::Inteiro)
            && !self.a.para_real.contains(&x.id)
        {
            return format!("{s}L");
        }
        s
    }

    // ----- nomes ---------------------------------------------------------------------

    fn nome(&mut self, e: &Expr, n: &str) -> Cod {
        if let Some((_, var)) = self.a.variantes_nome.get(&e.id).cloned() {
            let en = self.enum_da_variante(&var);
            let tem_dados = self.variante_tem_dados(&en, &var);
            if tem_dados {
                // variante com dados usada sem argumentos: não acontece
                return Cod::prim(format!("{en}.{var}"));
            }
            return Cod::prim(format!("{en}.{var}"));
        }
        if n == "isto" {
            // numa `extensão`, `isto` é o primeiro parâmetro da função
            if let Some(Ref::Local(d)) = self.a.refs.get(&e.id).copied() {
                if let Some(x) = self.nomes.get(&d) {
                    if x != "this" {
                        return Cod::prim(x.clone());
                    }
                }
            }
            return Cod::prim("this");
        }
        match self.a.refs.get(&e.id).copied() {
            Some(Ref::Local(d)) => {
                let s = self.nome_id(d, n);
                let c = if self.em_ref.contains(&d) {
                    Cod::prim(format!("{s}.valor")).caixa()
                } else {
                    Cod::prim(s)
                };
                self.estreitado(e, d, c)
            }
            Some(Ref::Global(g)) => match self.global_decl.get(&g).copied() {
                Some(d) => {
                    if self.funcoes.contains_key(&d) {
                        // função usada como valor
                        let f = self.nome_id(d, n);
                        let p = self.principal.clone();
                        return if self.java() {
                            let c = Cod::prim(format!("{p}::{f}"));
                            // a função que devolve a si mesma, por exemplo, é um `Object`
                            if matches!(self.tipo(e), Tipo::Funcao(..)) {
                                c
                            } else {
                                self.com_interface(c, &self.tipo_decl(d))
                            }
                        } else {
                            Cod::prim(super::poo::pascal_se(&f, false))
                        };
                    }
                    let c = Cod::prim(self.nome_id(d, n));
                    self.estreitado(e, d, c)
                }
                None => {
                    if let Some(c) = self.externo(g) {
                        c
                    } else if self.classes.contains_key(n) {
                        Cod::prim(self.nome_classe(n))
                    } else {
                        Cod::prim(nomes::seguro(n, self.d))
                    }
                }
            },
            Some(Ref::Nativa(i)) => self.nativa_como_valor(i, e),
            None => {
                if self.classes.contains_key(n) {
                    Cod::prim(self.nome_classe(n))
                } else {
                    Cod::prim(nomes::seguro(n, self.d))
                }
            }
        }
    }

    /// Depois de `se a é Cão`, `a` é um `Cão` para o Gandr; no Java e no C# a
    /// variável continua com o tipo declarado, então converte.
    fn estreitado(&self, e: &Expr, decl: Id, c: Cod) -> Cod {
        if self.sem_estreito {
            return c;
        }
        let (Tipo::Objeto(agora), Tipo::Objeto(antes)) = (self.tipo(e), self.tipo_decl(decl))
        else {
            return c;
        };
        if agora.id == antes.id || !self.classes.contains_key(&*agora.nome.to_string()) {
            return c;
        }
        let t = self.tj(&Tipo::Objeto(agora));
        Cod::prim(format!("(({t}) {})", c.em(P_UN)))
    }

    /// Função ou variável do topo de outro arquivo, usada como valor.
    pub fn externo(&self, g: u32) -> Option<Cod> {
        let x = self.externos.get(&g)?;
        let java = self.java();
        Some(match (x.funcao, java) {
            (Some(_), true) => Cod::prim(format!("{}::{}", x.modulo, x.nome)),
            _ => Cod::prim(format!("{}.{}", x.modulo, x.nome)),
        })
    }

    /// `geo.nome` com `importar tudo como geo`: o nome exportado pelo módulo.
    fn membro_de_modulo(&mut self, e: &Expr, objeto: &Expr, nome: &str) -> Option<Cod> {
        let ExprK::Nome(m) = &objeto.tipo else {
            return None;
        };
        if !self.apelidos_modulo.contains_key(m)
            || matches!(self.a.refs.get(&objeto.id), Some(Ref::Local(_)))
        {
            return None;
        }
        if let Some(Ref::Global(g)) = self.a.refs.get(&e.id).copied() {
            if let Some(c) = self.externo(g) {
                return Some(c);
            }
        }
        Some(Cod::prim(self.nome_classe(&format!("{m}.{nome}"))))
    }

    pub fn enum_da_variante(&self, var: &str) -> String {
        match self.variantes.get(var).and_then(|v| v.first()) {
            Some(en) => self.nome_classe(en),
            None => "_".into(),
        }
    }

    /// `Enumeração.Variante` escrita com o nome da enumeração: (enumeração, variante).
    pub fn variante_qualificada(&self, e: &Expr) -> Option<(String, String)> {
        let ExprK::Membro { objeto, nome, .. } = &e.tipo else {
            return None;
        };
        let n = self.classe_escrita(objeto)?;
        let info = self.classes.get(n.as_str())?;
        if info.classe.tipo != TipoClasse::Enumeracao
            || !info.classe.variantes.iter().any(|v| v.nome.nome == *nome)
        {
            return None;
        }
        Some((n.clone(), nome.clone()))
    }

    /// O nome completo da classe escrita em `e`: `Mapa` ou `Mapa.Direcao`
    /// (classe aninhada lida pela de fora).
    pub fn classe_escrita(&self, e: &Expr) -> Option<String> {
        if matches!(self.a.refs.get(&e.id), Some(Ref::Local(_))) {
            return None;
        }
        match &e.tipo {
            ExprK::Nome(n) => Some(n.clone()),
            ExprK::Membro { objeto, nome, .. } => {
                let dona = self.classe_escrita(objeto)?;
                let n = format!("{dona}.{nome}");
                self.classes.contains_key(n.as_str()).then_some(n)
            }
            _ => None,
        }
    }

    pub fn variante_tem_dados(&self, en: &str, var: &str) -> bool {
        self.classes.get(en).is_some_and(|i| {
            i.classe
                .variantes
                .iter()
                .any(|v| !v.campos.is_empty() || v.nome.nome != var && false)
                && i.classe.variantes.iter().any(|v| !v.campos.is_empty())
        })
    }

    /// A enumeração tem alguma variante com dados (vira interface selada).
    pub fn enum_com_dados(&self, c: &Classe) -> bool {
        c.variantes.iter().any(|v| !v.campos.is_empty())
    }

    // ----- texto ---------------------------------------------------------------------

    /// O valor como o Gandr o escreve, num lugar de texto (`"" + x`).
    pub fn como_texto(&mut self, e: &Expr) -> Cod {
        let t = self.tipo(e);
        let real = self.a.para_real.contains(&e.id);
        let c = self.ex(e);
        match t {
            Tipo::Texto | Tipo::Caractere => c,
            Tipo::Inteiro if !real => c,
            _ => {
                let f = if self.java() {
                    "Gandr.texto"
                } else {
                    "Gandr.Texto"
                };
                Cod::prim(format!("{f}({})", c.s))
            }
        }
    }

    fn interpolacao(&mut self, partes: &[ParteInterp]) -> Cod {
        let mut v: Vec<String> = Vec::new();
        let mut primeira_texto = false;
        for (k, p) in partes.iter().enumerate() {
            match p {
                ParteInterp::Texto(s) => {
                    if s.is_empty() {
                        continue;
                    }
                    if k == 0 {
                        primeira_texto = true;
                    }
                    v.push(literal_texto(s));
                }
                ParteInterp::Expr { expr, casas } => {
                    if let Some(n) = casas {
                        let x = self.e(expr);
                        let f = if self.java() {
                            "Gandr.casas"
                        } else {
                            "Gandr.Casas"
                        };
                        v.push(format!("{f}({x}, {n})"));
                        if k == 0 {
                            primeira_texto = true;
                        }
                        continue;
                    }
                    let t = self.tipo(expr);
                    let c = self.como_texto(expr);
                    if k == 0 && matches!(t, Tipo::Texto) && !self.a.para_real.contains(&expr.id) {
                        primeira_texto = true;
                    }
                    v.push(c.em(P_SOMA + 1));
                }
            }
        }
        if v.is_empty() {
            return Cod::prim("\"\"");
        }
        if v.len() == 1 && primeira_texto {
            return Cod::prim(v.remove(0));
        }
        if !primeira_texto {
            v.insert(0, "\"\"".into());
        }
        Cod::novo(v.join(" + "), P_SOMA)
    }

    // ----- coleções ------------------------------------------------------------------

    fn vetor(&mut self, e: &Expr, itens: &[Expr]) -> Cod {
        let t = self.tipo(e);
        let el = match &t {
            Tipo::Vetor(x) => (**x).clone(),
            _ => Tipo::Qualquer,
        };
        if !self.java() {
            let tj = self.tj(&t);
            if itens.is_empty() {
                return Cod::prim(format!("new {tj}()"));
            }
            let v: Vec<String> = itens.iter().map(|x| self.para(x, &el)).collect();
            return Cod::prim(format!("new {tj} {{ {} }}", v.join(", ")));
        }
        if itens.is_empty() {
            return Cod::prim("new ArrayList<>()");
        }
        let v: Vec<String> = itens.iter().map(|x| self.elemento(x, &el)).collect();
        let tem_nulo = itens.iter().any(|x| matches!(x.tipo, ExprK::Nulo))
            || matches!(el, Tipo::Opcional(_) | Tipo::Nulo);
        let f = if tem_nulo { "Arrays.asList" } else { "List.of" };
        let tipo_explicito = if el.eh_aberto() || matches!(el, Tipo::Opcional(_)) {
            format!("<{}>", self.tjc(&el))
        } else {
            String::new()
        };
        let f = if tipo_explicito.is_empty() {
            f.to_string()
        } else {
            let (cls, m) = f.split_once('.').unwrap();
            format!("{cls}.{tipo_explicito}{m}")
        };
        Cod::prim(format!("new ArrayList<>({f}({}))", v.join(", ")))
    }

    /// Um elemento de coleção do Java: sempre em caixa e do tipo do elemento.
    pub fn elemento(&mut self, x: &Expr, el: &Tipo) -> String {
        if matches!(el, Tipo::Grande) {
            return self.grande(x);
        }
        if self.java() && matches!(el, Tipo::Decimal) {
            return self.decimal_de(x);
        }
        if matches!(el, Tipo::Real) && matches!(self.tipo(x), Tipo::Inteiro) {
            return self.para(x, &Tipo::Real);
        }
        if matches!(self.tipo(x), Tipo::Qualquer) && !el.eh_aberto() {
            return self.para(x, el);
        }
        // uma função guardada num `Object` precisa da interface escrita
        if self.java() && matches!(el, Tipo::Qualquer) && matches!(self.tipo(x), Tipo::Funcao(..)) {
            return self.para(x, el);
        }
        self.ecx(x)
    }

    fn dicionario(&mut self, e: &Expr, pares: &[(Expr, Expr)]) -> Cod {
        let t = self.tipo(e);
        let (kt, vt) = match &t {
            Tipo::Dicionario(k, v) => ((**k).clone(), (**v).clone()),
            _ => (Tipo::Qualquer, Tipo::Qualquer),
        };
        if !self.java() {
            let tj = self.tj(&t);
            if pares.is_empty() {
                return Cod::prim(format!("new {tj}()"));
            }
            let v: Vec<String> = pares
                .iter()
                .map(|(k, x)| {
                    let k = self.para(k, &kt);
                    let x = self.para(x, &vt);
                    format!("[{k}] = {x}")
                })
                .collect();
            return Cod::prim(format!("new {tj} {{ {} }}", v.join(", ")));
        }
        if pares.is_empty() {
            return Cod::prim("new LinkedHashMap<>()");
        }
        let v: Vec<String> = pares
            .iter()
            .map(|(k, x)| {
                let k = self.elemento(k, &kt);
                let x = self.elemento(x, &vt);
                // `Map.entry` recusa nulo; o par simples aceita
                if x == "null" || matches!(vt, Tipo::Opcional(_) | Tipo::Qualquer) {
                    format!("new AbstractMap.SimpleEntry<>({k}, {x})")
                } else {
                    format!("Map.entry({k}, {x})")
                }
            })
            .collect();
        let explicito = if kt.eh_aberto() || vt.eh_aberto() {
            format!("<{}, {}>", self.tjc(&kt), self.tjc(&vt))
        } else {
            String::new()
        };
        Cod::prim(format!("Gandr.{explicito}mapa({})", v.join(", ")))
    }

    fn conjunto(&mut self, e: &Expr, itens: &[Expr]) -> Cod {
        let t = self.tipo(e);
        let el = match &t {
            Tipo::Conjunto(x) => (**x).clone(),
            _ => Tipo::Qualquer,
        };
        if !self.java() {
            let tj = self.tj(&t);
            let v: Vec<String> = itens.iter().map(|x| self.para(x, &el)).collect();
            if v.is_empty() {
                return Cod::prim(format!("new {tj}()"));
            }
            return Cod::prim(format!("new {tj} {{ {} }}", v.join(", ")));
        }
        if itens.is_empty() {
            return Cod::prim("new LinkedHashSet<>()");
        }
        let v: Vec<String> = itens.iter().map(|x| self.elemento(x, &el)).collect();
        Cod::prim(format!("new LinkedHashSet<>(List.of({}))", v.join(", ")))
    }

    fn tupla(&mut self, itens: &[Expr]) -> Cod {
        let v: Vec<String> = itens.iter().map(|x| self.ecx(x)).collect();
        if !self.java() {
            return Cod::prim(format!("({})", v.join(", ")));
        }
        if (2..=6).contains(&itens.len()) {
            Cod::prim(format!("new Tupla{}<>({})", itens.len(), v.join(", ")))
        } else {
            Cod::prim(format!("Gandr.tupla({})", v.join(", ")))
        }
    }

    // ----- operadores ----------------------------------------------------------------

    fn unaria(&mut self, op: OpUn, x: &Expr) -> Cod {
        match op {
            OpUn::Neg => {
                if self.java() && matches!(self.tipo(x), Tipo::Grande | Tipo::Decimal) {
                    let s = self.exp(x, P_PRIM);
                    return Cod::prim(format!("{s}.negate()"));
                }
                let c = self.ex(x);
                let s = c.em(P_UN);
                let s = if s.starts_with('-') {
                    format!("({s})")
                } else {
                    s
                };
                let mut r = Cod::novo(format!("-{s}"), P_UN);
                r.int = c.int;
                r
            }
            OpUn::Pos => self.ex(x),
            OpUn::Nao => {
                let s = self.exp(x, P_UN);
                Cod::novo(format!("!{s}"), P_UN)
            }
            OpUn::BitNao => {
                let c = self.ex(x);
                let mut r = Cod::novo(format!("~{}", c.em(P_UN)), P_UN);
                r.int = c.int;
                r
            }
        }
    }

    /// `a ?? b` no Java: `b` só é calculado quando `a` é nulo, como no Gandr.
    pub fn coalescer_java(&mut self, a: &Expr, b: &Expr, t: &Tipo) -> Cod {
        let sa = self.ecx(a);
        let sb = self.para(b, t);
        let sb = longo_literal(t, sb);
        if sem_efeito(b) {
            Cod::prim(format!("Objects.requireNonNullElse({sa}, {sb})"))
        } else if sem_efeito(a) {
            Cod::novo(format!("{sa} != null ? {sa} : {sb}"), P_TERN)
        } else {
            Cod::prim(format!("Objects.requireNonNullElseGet({sa}, () -> {sb})"))
        }
    }

    fn eh_int(&self, e: &Expr) -> bool {
        matches!(self.tipo(e), Tipo::Inteiro) && !self.a.para_real.contains(&e.id)
    }

    fn binaria(&mut self, e: &Expr, op: OpBin, a: &Expr, b: &Expr) -> Cod {
        let java = self.java();
        let t = self.tipo(e);
        // operador redefinido numa classe
        if let Some(m) = self.operador_de_classe(a, op) {
            let sa = self.exp(a, P_PRIM);
            let sb = self.e(b);
            return Cod::prim(format!("{sa}.{m}({sb})"));
        }
        if op == OpBin::Coalescencia {
            if java {
                return self.coalescer_java(a, b, &t);
            }
            let sa = self.ecx(a);
            let sb = self.para(b, &t);
            return Cod::novo(format!("{sa} ?? {sb}"), P_OU);
        }
        if op == OpBin::Soma && matches!(t, Tipo::Texto) {
            let ca = self.como_texto(a);
            let cb = self.como_texto(b);
            let ta = self.tipo(a);
            let tb = self.tipo(b);
            // char + char somaria os códigos
            let sa = if matches!(ta, Tipo::Texto) || matches!(tb, Tipo::Texto) {
                ca.em(P_SOMA)
            } else {
                format!("\"\" + {}", ca.em(P_SOMA))
            };
            return Cod::novo(format!("{sa} + {}", cb.em(P_SOMA + 1)), P_SOMA);
        }
        if op == OpBin::Soma && matches!(t, Tipo::Vetor(_)) {
            let sa = self.e(a);
            let sb = self.e(b);
            return if java {
                Cod::prim(format!("Gandr.concatenar({sa}, {sb})"))
            } else {
                Cod::prim(format!("{sa}.Concat({sb}).ToList()"))
            };
        }
        if matches!(t, Tipo::Grande) {
            return self.binaria_grande(op, a, b);
        }
        if java && matches!(t, Tipo::Decimal) {
            return self.binaria_decimal(op, a, b);
        }
        let ta = self.tipo(a);
        let tb = self.tipo(b);
        if matches!(ta, Tipo::Qualquer) || matches!(tb, Tipo::Qualquer) {
            if let Some(o) = op_dinamico(op) {
                if matches!(t, Tipo::Inteiro | Tipo::Real) && op != OpBin::Pot {
                    // o resultado tem tipo conhecido: os lados viram números
                    let sa = self.para(a, &t);
                    let sb = self.para(b, &t);
                    let f = if java { "Gandr.operar" } else { "Gandr.Operar" };
                    let c = Cod::prim(format!("{f}(\"{o}\", {sa}, {sb})"));
                    return Cod::prim(self.de_qualquer(c, &t));
                }
                let sa = self.ecx(a);
                let sb = self.ecx(b);
                let f = if java { "Gandr.operar" } else { "Gandr.Operar" };
                return Cod::prim(format!("{f}(\"{o}\", {sa}, {sb})")).caixa();
            }
        }
        if op == OpBin::Pot {
            if matches!(t, Tipo::Inteiro) {
                let sa = self.e(a);
                let sb = self.e(b);
                let f = if java {
                    "Gandr.potencia"
                } else {
                    "Gandr.Potencia"
                };
                return Cod::prim(format!("{f}({sa}, {sb})"));
            }
            let sa = self.e(a);
            let sb = self.e(b);
            let f = if java { "Math.pow" } else { "Math.Pow" };
            return Cod::prim(format!("{f}({sa}, {sb})"));
        }
        let (p, o) = match op {
            OpBin::Soma => (P_SOMA, "+"),
            OpBin::Sub => (P_SOMA, "-"),
            OpBin::Mul => (P_MUL, "*"),
            OpBin::Div | OpBin::DivInt => (P_MUL, "/"),
            OpBin::Resto => (P_MUL, "%"),
            OpBin::BitE => (P_BE, "&"),
            OpBin::BitOu => (P_BOU, "|"),
            OpBin::BitXou => (P_BXOU, "^"),
            OpBin::DeslEsq => (P_DESL, "<<"),
            OpBin::DeslDir => (P_DESL, ">>"),
            _ => (P_SOMA, "+"),
        };
        let ca = self.ex(a);
        let cb = self.ex(b);
        // `\` entre reais: a parte inteira da divisão
        if op == OpBin::DivInt && !(self.eh_int(a) && self.eh_int(b)) {
            return Cod::novo(
                format!("(long) ({} / {})", ca.em(P_MUL), cb.em(P_MUL + 1)),
                P_UN,
            );
        }
        // `int * int` no Java estoura em 32 bits: o lado esquerdo vira `long`
        let sa = if java && ca.int && cb.int && ca.s.chars().all(|c| c.is_ascii_digit()) {
            format!("{}L", ca.s)
        } else if java && ca.int && cb.int {
            format!("(long) {}", ca.em(P_UN))
        } else {
            ca.em(p)
        };
        let sb = cb.em(p + 1);
        Cod::novo(format!("{sa} {o} {sb}"), p)
    }

    /// Conta entre decimais no Java: até 28 dígitos, como na máquina.
    fn binaria_decimal(&mut self, op: OpBin, a: &Expr, b: &Expr) -> Cod {
        let sa = self.decimal_de(a);
        if op == OpBin::Pot {
            let e = self.e(b);
            return Cod::prim(format!("Gandr.decPotencia({sa}, {e})"));
        }
        let sb = self.decimal_de(b);
        Cod::prim(format!("Gandr.{}({sa}, {sb})", funcao_decimal(op)))
    }

    /// Um valor como `BigDecimal` (no Java).
    pub fn decimal_de(&mut self, e: &Expr) -> String {
        if matches!(self.tipo(e), Tipo::Decimal) {
            return self.exp(e, P_PRIM);
        }
        if let ExprK::Inteiro(n) = &e.tipo {
            return format!("BigDecimal.valueOf({n}L)");
        }
        let s = self.e(e);
        format!("Gandr.decimal({s})")
    }

    fn binaria_grande(&mut self, op: OpBin, a: &Expr, b: &Expr) -> Cod {
        let sa = self.grande(a);
        let sb = self.grande(b);
        let java = self.java();
        if !java {
            let o = match op {
                OpBin::Soma => "+",
                OpBin::Sub => "-",
                OpBin::Mul => "*",
                OpBin::Div | OpBin::DivInt => "/",
                OpBin::Resto => "%",
                OpBin::Pot => return Cod::prim(format!("BigInteger.Pow({sa}, (int) {sb})")),
                _ => "+",
            };
            let p = if matches!(op, OpBin::Soma | OpBin::Sub) {
                P_SOMA
            } else {
                P_MUL
            };
            return Cod::novo(format!("{sa} {o} {sb}"), p);
        }
        if op == OpBin::Pot {
            let e = self.e(b);
            return Cod::prim(format!("{sa}.pow((int) {e})"));
        }
        let m = metodo_grande(op);
        Cod::prim(format!("{sa}.{m}({sb})"))
    }

    /// Um valor como `BigInteger`.
    pub fn grande(&mut self, e: &Expr) -> String {
        let t = self.tipo(e);
        if matches!(t, Tipo::Grande) && !self.a.para_grande.contains(&e.id) {
            return self.exp(e, P_PRIM);
        }
        let s = self.e(e);
        if self.java() {
            if let ExprK::Inteiro(n) = &e.tipo {
                return format!("BigInteger.valueOf({n}L)");
            }
            format!("BigInteger.valueOf({s})")
        } else {
            format!("new BigInteger({s})")
        }
    }

    fn operador_de_classe(&mut self, a: &Expr, op: OpBin) -> Option<String> {
        let nome = self.classe_de(a)?;
        let simb = op.simbolo();
        self.tem_operador(&nome, simb)
            .then(|| super::poo::metodo_operador(simb).to_string())
    }

    /// A classe (ou uma ancestral dela) declara `operador simb`.
    pub fn tem_operador(&self, classe: &str, simb: &str) -> bool {
        let chave = format!("operador {simb}");
        let mut atual = classe.to_string();
        for _ in 0..64 {
            let Some(info) = self.classes.get(&atual) else {
                return false;
            };
            let tem = info.classe.membros.iter().any(|m| {
                matches!(&m.k, MembroK::Metodo { tipo: TipoMetodo::Operador, funcao, .. }
                    if funcao.nome.as_ref().is_some_and(|n| n.nome == chave))
            });
            if tem {
                return true;
            }
            match info.classe.pai.as_ref().and_then(nome_tipo_ast) {
                Some(p) => atual = p,
                None => return false,
            }
        }
        false
    }

    /// `a < b` com objetos de uma classe que declara os operadores de ordem:
    /// o que faltar sai do `<` (`a > b` é `b < a`, `a >= b` é `!(a < b)`).
    fn comparacao_de_classe(&mut self, op: OpCmp, a: &Expr, b: &Expr) -> Option<Cod> {
        let c = self.classe_de(a)?;
        let java = self.java();
        let simb = match op {
            OpCmp::Menor => "<",
            OpCmp::MenorIgual => "<=",
            OpCmp::Maior => ">",
            OpCmp::MaiorIgual => ">=",
            _ => return None,
        };
        let m = |n: &str| {
            if java {
                n.to_string()
            } else {
                super::poo::pascal(n)
            }
        };
        if self.tem_operador(&c, simb) {
            let sa = self.exp(a, P_PRIM);
            let sb = self.e(b);
            let f = m(super::poo::metodo_operador(simb));
            return Some(Cod::prim(format!("{sa}.{f}({sb})")));
        }
        if !self.tem_operador(&c, "<") {
            return None;
        }
        let menor = m("menorQue");
        let (x, y, negar) = match op {
            OpCmp::Maior => (b, a, false),
            OpCmp::MaiorIgual => (a, b, true),
            OpCmp::MenorIgual => (b, a, true),
            _ => return None,
        };
        let sx = self.exp(x, P_PRIM);
        let sy = self.e(y);
        let s = format!("{sx}.{menor}({sy})");
        Some(if negar {
            Cod::novo(format!("!{s}"), P_UN)
        } else {
            Cod::prim(s)
        })
    }

    /// Nome da classe do valor, se for um objeto de classe do programa.
    pub fn classe_de(&self, e: &Expr) -> Option<String> {
        match self.tipo(e) {
            Tipo::Objeto(c) => {
                let n = c.nome.to_string();
                let n = n.split('<').next().unwrap_or(&n).to_string();
                self.classes.contains_key(&n).then_some(n)
            }
            _ => None,
        }
    }

    fn comparacao(&mut self, a: &Expr, resto: &[(OpCmp, Expr, Span)]) -> Cod {
        let mut partes = Vec::new();
        let mut esq = a;
        for (op, dir, _) in resto {
            partes.push(self.cmp(*op, esq, dir));
            esq = dir;
        }
        if partes.len() == 1 {
            return partes.remove(0);
        }
        let v: Vec<String> = partes.iter().map(|c| c.em(P_E + 1)).collect();
        Cod::novo(v.join(" && "), P_E)
    }

    fn cmp(&mut self, op: OpCmp, a: &Expr, b: &Expr) -> Cod {
        let java = self.java();
        match op {
            OpCmp::Em | OpCmp::NaoEm | OpCmp::Contem | OpCmp::NaoContem => {
                let (col, x) = if matches!(op, OpCmp::Em | OpCmp::NaoEm) {
                    (b, a)
                } else {
                    (a, b)
                };
                let neg = matches!(op, OpCmp::NaoEm | OpCmp::NaoContem);
                let tc = self.tipo(col);
                let sc = self.exp(col, P_PRIM);
                let el = match &tc {
                    Tipo::Vetor(t) | Tipo::Conjunto(t) => (**t).clone(),
                    Tipo::Dicionario(k, _) => (**k).clone(),
                    _ => Tipo::Qualquer,
                };
                let s = match &tc {
                    Tipo::Texto => {
                        let sx = self.e(x);
                        let tx = self.tipo(x);
                        let sx = if matches!(tx, Tipo::Caractere) {
                            format!("String.valueOf({sx})")
                        } else {
                            sx
                        };
                        if java {
                            format!("{sc}.contains({sx})")
                        } else {
                            format!("{sc}.Contains({sx})")
                        }
                    }
                    Tipo::Dicionario(..) => {
                        let sx = self.elemento(x, &el);
                        if java {
                            format!("{sc}.containsKey({sx})")
                        } else {
                            format!("{sc}.ContainsKey({sx})")
                        }
                    }
                    Tipo::Intervalo => {
                        let sx = self.e(x);
                        if java {
                            format!("{sc}.contem({sx})")
                        } else {
                            format!("{sc}.Contem({sx})")
                        }
                    }
                    _ => {
                        let sx = self.elemento(x, &el);
                        if java {
                            format!("{sc}.contains({sx})")
                        } else {
                            format!("{sc}.Contains({sx})")
                        }
                    }
                };
                if neg {
                    Cod::novo(format!("!{s}"), P_UN)
                } else {
                    Cod::prim(s)
                }
            }
            OpCmp::Igual | OpCmp::Diferente => {
                let neg = op == OpCmp::Diferente;
                let s = self.igualdade(a, b);
                if neg {
                    match s.p {
                        P_IGUAL => Cod::novo(s.s.replacen(" == ", " != ", 1), P_IGUAL),
                        _ => Cod::novo(format!("!{}", s.em(P_UN)), P_UN),
                    }
                } else {
                    s
                }
            }
            _ => {
                let o = match op {
                    OpCmp::Menor => "<",
                    OpCmp::MenorIgual => "<=",
                    OpCmp::Maior => ">",
                    _ => ">=",
                };
                if let Some(c) = self.comparacao_de_classe(op, a, b) {
                    return c;
                }
                let ta = self.tipo(a);
                let numerico = |t: &Tipo| {
                    matches!(t, Tipo::Inteiro | Tipo::Real | Tipo::Caractere)
                        || matches!(t, Tipo::Opcional(x) if matches!(**x, Tipo::Inteiro | Tipo::Real))
                };
                if numerico(&ta) && numerico(&self.tipo(b)) {
                    let sa = self.exp(a, P_REL);
                    let sb = self.exp(b, P_REL + 1);
                    return Cod::novo(format!("{sa} {o} {sb}"), P_REL);
                }
                if java && (matches!(ta, Tipo::Decimal) || matches!(self.tipo(b), Tipo::Decimal)) {
                    let sa = self.decimal_de(a);
                    let sb = self.decimal_de(b);
                    return Cod::novo(format!("{sa}.compareTo({sb}) {o} 0"), P_REL);
                }
                if matches!(ta, Tipo::Grande) {
                    let sa = self.grande(a);
                    let sb = self.grande(b);
                    if !java {
                        return Cod::novo(format!("{sa} {o} {sb}"), P_REL);
                    }
                    return Cod::novo(format!("{sa}.compareTo({sb}) {o} 0"), P_REL);
                }
                let sa = self.exp(a, P_PRIM);
                let sb = self.ecx(b);
                if matches!(ta, Tipo::Tupla(..) | Tipo::Vetor(..)) {
                    let sa = self.e(a);
                    let f = if java {
                        "Gandr.comparar"
                    } else {
                        "Gandr.Comparar"
                    };
                    return Cod::novo(format!("{f}({sa}, {sb}) {o} 0"), P_REL);
                }
                if !java {
                    if matches!(ta, Tipo::Texto) {
                        return Cod::novo(
                            format!("string.CompareOrdinal({sa}, {sb}) {o} 0"),
                            P_REL,
                        );
                    }
                    return Cod::novo(format!("{sa}.CompareTo({sb}) {o} 0"), P_REL);
                }
                if ta.eh_aberto() || matches!(ta, Tipo::Generico(..)) {
                    let sa = self.e(a);
                    return Cod::novo(format!("Gandr.comparar({sa}, {sb}) {o} 0"), P_REL);
                }
                Cod::novo(format!("{sa}.compareTo({sb}) {o} 0"), P_REL)
            }
        }
    }

    /// `a == b` com a regra de cada tipo.
    fn igualdade(&mut self, a: &Expr, b: &Expr) -> Cod {
        let java = self.java();
        let (ta, tb) = (self.tipo(a), self.tipo(b));
        let nulo_a = matches!(a.tipo, ExprK::Nulo);
        let nulo_b = matches!(b.tipo, ExprK::Nulo);
        if nulo_a || nulo_b {
            let sa = self.exp(a, P_IGUAL);
            let sb = self.exp(b, P_IGUAL + 1);
            return Cod::novo(format!("{sa} == {sb}"), P_IGUAL);
        }
        if !java {
            if matches!(
                ta,
                Tipo::Vetor(_) | Tipo::Dicionario(..) | Tipo::Conjunto(_)
            ) || ta.eh_aberto()
                || matches!(ta, Tipo::Generico(..))
            {
                let sa = self.e(a);
                let sb = self.e(b);
                return Cod::prim(format!("Gandr.Igual({sa}, {sb})"));
            }
            if let Some(c) = self.classe_de(a) {
                if self.classe_tem_metodo(&c, "igual") || self.tem_operador(&c, "==") {
                    let sa = self.exp(a, P_PRIM);
                    let sb = self.e(b);
                    return Cod::prim(format!("{sa}.Equals({sb})"));
                }
            }
            let sa = self.exp(a, P_IGUAL);
            let sb = self.exp(b, P_IGUAL + 1);
            return Cod::novo(format!("{sa} == {sb}"), P_IGUAL);
        }
        if matches!(ta, Tipo::Decimal) || matches!(tb, Tipo::Decimal) {
            let sa = self.decimal_de(a);
            let sb = self.decimal_de(b);
            return Cod::novo(format!("{sa}.compareTo({sb}) == 0"), P_IGUAL);
        }
        let prim = |t: &Tipo| {
            matches!(
                t,
                Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere
            )
        };
        let ca = self.ex(a);
        let cb = self.ex(b);
        if prim(&ta) && prim(&tb) && !(ca.caixa && cb.caixa) {
            return Cod::novo(
                format!("{} == {}", ca.em(P_IGUAL), cb.em(P_IGUAL + 1)),
                P_IGUAL,
            );
        }
        if prim(&ta) && prim(&tb) && ta == tb {
            return Cod::prim(format!("Objects.equals({}, {})", ca.s, cb.s));
        }
        // enumeração sem dados: a mesma constante
        if let Tipo::Objeto(c) = &ta {
            if let Some(i) = self.classes.get(&*c.nome) {
                if i.classe.tipo == TipoClasse::Enumeracao && !self.enum_com_dados(i.classe) {
                    return Cod::novo(
                        format!("{} == {}", ca.em(P_IGUAL), cb.em(P_IGUAL + 1)),
                        P_IGUAL,
                    );
                }
            }
        }
        if matches!(ta, Tipo::Texto)
            && !ca.caixa
            && !matches!(a.tipo, ExprK::Nulo)
            && (matches!(&a.tipo, ExprK::Texto(_)) || !matches!(ta, Tipo::Opcional(_)))
        {
            return Cod::prim(format!("{}.equals({})", ca.em(P_PRIM), cb.s));
        }
        if prim(&ta) || prim(&tb) {
            // um lado em caixa e o outro não (ou opcionais): o apoio compara os valores
            let sa = self.caixa(ca);
            let sb = self.caixa(cb);
            return Cod::prim(format!("Gandr.igual({sa}, {sb})"));
        }
        if ta.eh_aberto()
            || tb.eh_aberto()
            || matches!(
                ta,
                Tipo::Generico(..) | Tipo::Vetor(_) | Tipo::Dicionario(..) | Tipo::Tupla(_)
            )
        {
            let sa = self.caixa(ca);
            let sb = self.caixa(cb);
            return Cod::prim(format!("Gandr.igual({sa}, {sb})"));
        }
        Cod::prim(format!("Objects.equals({}, {})", ca.s, cb.s))
    }

    pub fn classe_tem_metodo(&self, classe: &str, nome: &str) -> bool {
        let mut atual = Some(classe.to_string());
        let mut voltas = 0;
        while let Some(c) = atual {
            voltas += 1;
            if voltas > 32 {
                break;
            }
            let Some(i) = self.classes.get(&c) else {
                break;
            };
            if i.classe.membros.iter().any(|m| m.nome() == nome) {
                return true;
            }
            atual = i.classe.pai.as_ref().and_then(nome_tipo_ast);
        }
        false
    }

    // ----- membros e índices ---------------------------------------------------------

    pub fn nome_membro(&self, nome: &str) -> String {
        nomes::seguro(nome, self.d)
    }

    /// O membro é uma propriedade com `obter` em alguma classe da cadeia.
    pub fn propriedade(&self, classe: &str, nome: &str) -> Option<(bool, bool)> {
        let mut atual = Some(classe.to_string());
        let mut voltas = 0;
        while let Some(c) = atual {
            voltas += 1;
            if voltas > 32 {
                break;
            }
            let i = self.classes.get(&c)?;
            let mut obter = false;
            let mut definir = false;
            for m in &i.classe.membros {
                // campo com `{ obter; definir; }`: propriedade automática
                if let MembroK::Campo { decl, .. } = &m.k {
                    if decl.nome == nome {
                        let a = m.acessores.as_ref()?;
                        return Some((true, a.definir.is_some()));
                    }
                }
                if let MembroK::Metodo { tipo, funcao, .. } = &m.k {
                    if funcao.nome.as_ref().is_some_and(|n| n.nome == nome) {
                        match tipo {
                            TipoMetodo::Obter => obter = true,
                            TipoMetodo::Definir => definir = true,
                            _ => {}
                        }
                    }
                }
            }
            if obter || definir {
                return Some((obter, definir));
            }
            atual = i.classe.pai.as_ref().and_then(nome_tipo_ast);
        }
        None
    }

    /// O membro é um campo com `{ obter; ... }` em alguma classe da cadeia.
    pub fn propriedade_automatica(&self, classe: &str, nome: &str) -> bool {
        let mut atual = Some(classe.to_string());
        let mut voltas = 0;
        while let Some(c) = atual {
            voltas += 1;
            if voltas > 32 {
                break;
            }
            let Some(i) = self.classes.get(&c) else {
                return false;
            };
            for m in &i.classe.membros {
                if let MembroK::Campo { decl, .. } = &m.k {
                    if decl.nome == nome {
                        return m.acessores.is_some();
                    }
                }
            }
            atual = i.classe.pai.as_ref().and_then(nome_tipo_ast);
        }
        false
    }

    /// A classe de um objeto ou de uma classe escrita (`Contador.total`).
    pub fn classe_ou_estatica(&self, e: &Expr) -> Option<String> {
        match self.tipo(e) {
            Tipo::Objeto(c) | Tipo::Classe(c) => {
                let n = c.nome.to_string();
                let n = n.split('<').next().unwrap_or(&n).to_string();
                self.classes.contains_key(&n).then_some(n)
            }
            _ => None,
        }
    }

    /// Nome do método que lê (`getTemperatura`) ou escreve uma propriedade.
    pub fn acessor(&self, nome: &str, definir: bool) -> String {
        let base = gandr_diagnosticos::sem_acentos(nome);
        let mut cs = base.chars();
        let cap: String = match cs.next() {
            Some(c) => c.to_uppercase().chain(cs).collect(),
            None => String::new(),
        };
        let cap = nomes::seguro(&cap, self.d);
        if self.java() {
            if definir {
                format!("set{cap}")
            } else {
                format!("get{cap}")
            }
        } else {
            cap
        }
    }

    fn membro(&mut self, e: &Expr, objeto: &Expr, nome: &str) -> Cod {
        let java = self.java();
        if let Some(c) = self.membro_de_modulo(e, objeto, nome) {
            return c;
        }
        if let Some((_, var)) = self.a.variantes_nome.get(&e.id).cloned() {
            let en = self.enum_da_variante(&var);
            return Cod::prim(format!("{en}.{var}"));
        }
        if let Some((en, var)) = self.variante_qualificada(e) {
            let en = self.nome_classe(&en);
            return Cod::prim(format!("{en}.{}", nomes::seguro(&var, self.d)));
        }
        // `int.máximo`
        if let ExprK::Nome(t) = &objeto.tipo {
            if let Some(s) = self.limite_de_tipo(&format!("{t}.{nome}")) {
                return s;
            }
        }
        if let Some(Ref::Nativa(i)) = self.a.refs.get(&e.id).copied() {
            return self.nativa_como_valor(i, e);
        }
        let to = self.tipo(objeto);
        // campo de tupla pelo nome do ordinal
        if let Tipo::Tupla(_) = &to {
            const ORD: [&str; 10] = [
                "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo",
                "nono", "décimo",
            ];
            if let Some(k) = ORD.iter().position(|o| *o == nome) {
                let o = self.exp(objeto, P_PRIM);
                return if java {
                    Cod::prim(format!("{o}.item{}()", k + 1)).caixa()
                } else {
                    Cod::prim(format!("{o}.Item{}", k + 1))
                };
            }
        }
        if self.dinamico(objeto) {
            let o = self.e(objeto);
            let nm = self.nome_membro(nome);
            let q = self.quem();
            let f = if java { "Gandr.campo" } else { "Gandr.Campo" };
            let chamada = format!("{f}({o}, \"{nm}\", {q})");
            // o campo de um objeto da biblioteca tem tipo (`resposta.estado`)
            let t = self.tipo(e);
            if t.eh_aberto() {
                return Cod::prim(chamada).caixa();
            }
            let tc = self.tjc(&t);
            let c = Cod::prim(format!("(({tc}) {chamada})"));
            return if java { c.caixa() } else { c };
        }
        let o = self.exp(objeto, P_PRIM);
        // erro: `e.mensagem`
        if nome == "mensagem" && self.eh_erro(&to) {
            return if java {
                Cod::prim(format!("Gandr.mensagem({o})"))
            } else {
                Cod::prim(format!("Gandr.Mensagem({o})"))
            };
        }
        // `e.causa` e `e.pilha` valem para qualquer exceção do alvo
        if (nome == "causa" || nome == "pilha") && self.eh_erro(&to) {
            let f = match (nome, java) {
                ("causa", true) => "Gandr.causa",
                ("causa", false) => "Gandr.Causa",
                (_, true) => "Gandr.pilha",
                _ => "Gandr.Pilha",
            };
            return Cod::prim(format!("{f}({o})"));
        }
        let classe = match &to {
            Tipo::Objeto(c) | Tipo::Classe(c) => Some(c.nome.to_string()),
            _ => None,
        };
        if let Some(c) = &classe {
            let c = c.split('<').next().unwrap_or(c).to_string();
            if let Some(info) = self.classes.get(&c) {
                // campo de registro: `p.x()` no Java
                if info.classe.tipo == TipoClasse::Registro && java {
                    return Cod::prim(format!("{o}.{}()", self.nome_membro(nome))).caixa();
                }
                // variante com dados: depois de `x é Variante`, só a variante
                // tem o campo, então converte para ela
                if info.classe.tipo == TipoClasse::Enumeracao {
                    let donas: Vec<String> = info
                        .classe
                        .variantes
                        .iter()
                        .filter(|v| v.campos.iter().any(|f| f.0.nome == nome))
                        .map(|v| v.nome.nome.clone())
                        .collect();
                    let todas = donas.len() == info.classe.variantes.len();
                    let nm = self.nome_membro(nome);
                    let en = self.nome_classe(&c);
                    if donas.len() == 1 && !todas {
                        let var = nomes::seguro(&donas[0], self.d);
                        return if java {
                            Cod::prim(format!("(({en}.{var}) {o}).{nm}()")).caixa()
                        } else {
                            Cod::prim(format!("(({en}.{var}) {o}).{nm}"))
                        };
                    }
                    if !todas && !donas.is_empty() {
                        let q = self.quem();
                        let f = if java { "Gandr.campo" } else { "Gandr.Campo" };
                        let t = self.tipo(e);
                        let c = Cod::prim(format!("{f}({o}, \"{nm}\", {q})")).caixa();
                        return match t {
                            Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere => {
                                Cod::prim(self.de_qualquer(c, &t))
                            }
                            _ => Cod::prim(format!("(({}) {})", self.tj(&t), c.s)),
                        };
                    }
                    if java {
                        return Cod::prim(format!("{o}.{nm}()")).caixa();
                    }
                }
            }
            if let Some((true, _)) = self.propriedade(&c, nome) {
                let m = self.acessor(nome, false);
                return if java {
                    Cod::prim(format!("{o}.{m}()"))
                } else {
                    Cod::prim(format!("{o}.{m}"))
                };
            }
        }
        let caixa = matches!(self.tipo(e), Tipo::Generico(..));
        let mut c = Cod::prim(format!("{o}.{}", self.nome_membro(nome)));
        c.caixa = caixa;
        c
    }

    /// `refletir` no Java: a descrição de cada classe do programa sai pronta
    /// da tradução e fica registrada no apoio quando a classe principal carrega.
    fn registrar_reflexoes(&mut self) {
        let campo = "REFLEXOES";
        if self.campos.iter().any(|l| l.contains(campo)) {
            return;
        }
        let mut vistas: Vec<*const Classe> = Vec::new();
        let mut nomes: Vec<String> = self.classes.keys().cloned().collect();
        nomes.sort();
        let mut itens = Vec::new();
        for n in nomes {
            let c = self.classes[&n].classe;
            if c.tipo == TipoClasse::Extensao || vistas.contains(&(c as *const Classe)) {
                continue;
            }
            vistas.push(c as *const Classe);
            let textos = |v: &[String]| {
                let xs: Vec<String> = v.iter().map(|x| literal_texto(x)).collect();
                format!("new String[] {{ {} }}", xs.join(", "))
            };
            let (decs, decs_membros) = self.decoradores_da_classe(c);
            let membros: Vec<String> = decs_membros
                .iter()
                .map(|(m, ds)| {
                    let mut v = vec![m.clone()];
                    v.extend(ds.iter().cloned());
                    textos(&v)
                })
                .collect();
            let pai = c
                .pai
                .as_ref()
                .and_then(nome_tipo_ast)
                .map(|p| literal_texto(p.split('<').next().unwrap_or(&p).trim()))
                .unwrap_or_else(|| "null".into());
            itens.push(format!(
                "{}.class, {}, {}, {pai}, {}, {}, {}, new String[][] {{ {} }}",
                self.nome_classe(&n),
                literal_texto(&c.nome.nome),
                literal_texto(match c.tipo.nome() {
                    "enumeracao" => "enumeração",
                    t => t,
                }),
                textos(&self.campos_da_classe(c, 0)),
                textos(&metodos_da_classe(c, |id| self.metodo_interno(id))),
                textos(&decs),
                membros.join(", ")
            ));
        }
        self.campo_estatico(format!(
            "static final boolean {campo} = Gandr.registrarReflexoes(new Object[] {{ {} }});",
            itens.join(", ")
        ));
    }

    /// A classe do programa com este nome, já compilada pelo verificador.
    fn compilada(&self, c: &Classe) -> Option<&'a gandr_semantica::ClasseCompilada> {
        let a: &'a Analise = self.a;
        std::iter::once(a)
            .chain(self.outras.iter().copied())
            .find_map(|an| an.classes.get(&c.id).filter(|cc| cc.nome == c.nome.nome))
    }

    fn metodo_interno(&self, id: Id) -> Option<String> {
        let a: &'a Analise = self.a;
        std::iter::once(a)
            .chain(self.outras.iter().copied())
            .find_map(|an| an.metodos_internos.get(&id).cloned())
    }

    fn decoradores_da_classe(&self, c: &Classe) -> (Vec<String>, Vec<(String, Vec<String>)>) {
        match self.compilada(c) {
            Some(cc) => (cc.decoradores.clone(), cc.decoradores_membros.clone()),
            None => (Vec::new(), Vec::new()),
        }
    }

    /// Os campos como a máquina os guarda: os da mãe, os das mesclas, os da
    /// própria classe e, por fim, os estáticos.
    fn campos_da_classe(&self, c: &Classe, fundo: usize) -> Vec<String> {
        let mut r: Vec<String> = Vec::new();
        let herdados = |nome: &str, r: &mut Vec<String>| {
            let nome = nome.split('<').next().unwrap_or(nome).trim();
            if gandr_diagnosticos::CLASSES_ERRO
                .iter()
                .any(|(n, _)| *n == nome)
            {
                for x in gandr_diagnosticos::CAMPOS_ERRO {
                    if !r.iter().any(|y| y == x) {
                        r.push(x.to_string());
                    }
                }
            } else if let Some(i) = self.classes.get(nome) {
                if fundo < 32 {
                    for x in self.campos_da_classe(i.classe, fundo + 1) {
                        if !r.contains(&x) {
                            r.push(x);
                        }
                    }
                }
            }
        };
        if let Some(p) = c.pai.as_ref().and_then(nome_tipo_ast) {
            herdados(&p, &mut r);
        }
        for m in &c.mesclas {
            if let Some(n) = nome_tipo_ast(m) {
                herdados(&n, &mut r);
            }
        }
        let (proprios, estaticos) = match self.compilada(c) {
            Some(cc) => (cc.campos.clone(), cc.estaticos.clone()),
            None => (Vec::new(), Vec::new()),
        };
        for x in proprios {
            if !r.contains(&x) {
                r.push(x);
            }
        }
        if fundo == 0 {
            for x in estaticos {
                if !r.contains(&x) {
                    r.push(x);
                }
            }
        }
        r
    }

    /// `ajuda(...)` no Java: o texto sai pronto da tradução quando o assunto é
    /// conhecido (um texto literal, uma função da biblioteca, uma classe ou
    /// função do programa, o tipo do valor); de um erro pego num `pegue`, o
    /// apoio monta a mensagem e escolhe a explicação pelo código do erro.
    fn ajuda_java(&mut self, e: &Expr, args: &[Arg]) -> Option<Cod> {
        use gandr_semantica::ajuda;
        let imprime = |t: &str| Cod::prim(format!("System.out.println({})", literal_texto(t)));
        if let Some(t) = self.a.ajudas.get(&e.id) {
            return Some(imprime(t));
        }
        let x = match args {
            [] => return Some(imprime(&ajuda::geral())),
            [a] if a.nome.is_none() => &a.valor,
            _ => return None,
        };
        match &x.tipo {
            ExprK::Texto(t) => return Some(imprime(&ajuda::explicar_ou_sugerir(t))),
            ExprK::Nulo => return Some(imprime(&ajuda::geral())),
            ExprK::Nome(_) => {
                if let Some(Ref::Nativa(i)) = self.a.refs.get(&x.id) {
                    let n = NATIVAS[*i as usize].nome;
                    return Some(imprime(&ajuda::explicar_ou_sugerir(n)));
                }
            }
            _ => {}
        }
        let t = self.tipo(x);
        if self.eh_erro(&t) {
            let campo = "AJUDA_ERROS";
            if !self.campos.iter().any(|l| l.contains(campo)) {
                let mut pares = Vec::new();
                for c in CODIGOS_DE_ERRO_JAVA {
                    if let Some(t) = ajuda::explicar_codigo(c) {
                        pares.push(literal_texto(c));
                        pares.push(literal_texto(&t));
                    }
                }
                for c in CLASSES_DE_ERRO_JAVA {
                    if let Ok(t) = ajuda::explicar(c) {
                        pares.push(literal_texto(&format!("#{c}")));
                        pares.push(literal_texto(&t));
                    }
                }
                self.campo_estatico(format!(
                    "static final String[] {campo} = {{ {} }};",
                    pares.join(", ")
                ));
            }
            let v = self.exp(x, 0);
            return Some(Cod::prim(format!(
                "Gandr.ajudaDoErro({v}, {}.{campo})",
                self.principal
            )));
        }
        let n = match &t {
            Tipo::Inteiro => "inteiro",
            Tipo::Real => "real",
            Tipo::Logico => "logico",
            Tipo::Caractere => "caractere",
            Tipo::Vetor(_) => "vetor",
            Tipo::Dicionario(..) => "dicionario",
            Tipo::Tupla(_) => "tupla",
            Tipo::Conjunto(_) => "conjunto",
            Tipo::Intervalo => "intervalo",
            Tipo::Grande => "inteiroGrande",
            Tipo::Decimal => "decimal",
            Tipo::Nativo(r) => r.nome_tipo(),
            Tipo::Classe(c) | Tipo::Objeto(c) => {
                return ajuda::explicar(&c.nome).ok().map(|s| imprime(&s));
            }
            _ => return None,
        };
        Some(imprime(&ajuda::explicar_ou_sugerir(n)))
    }

    pub fn eh_erro(&self, t: &Tipo) -> bool {
        match t {
            Tipo::Objeto(c) => {
                let n = c.nome.to_string();
                n.starts_with("Erro")
                    || self
                        .a
                        .classes
                        .values()
                        .any(|cc| cc.eh_erro && *cc.nome == *n)
            }
            _ => false,
        }
    }

    fn indice(&mut self, e: &Expr, obj: &Expr, i: &Expr) -> Cod {
        let java = self.java();
        // `operador []` de uma classe
        if let Some(c) = self.classe_de(obj) {
            if self.tem_operador(&c, "[]") {
                let o = self.exp(obj, P_PRIM);
                // um genérico (`K`) pede `Long`: o literal ganha o `L`
                let k = self.ecx(i);
                let m = if java {
                    "noIndice".to_string()
                } else {
                    super::poo::pascal("noIndice")
                };
                return Cod::prim(format!("{o}.{m}({k})"));
            }
        }
        let to = self.tipo(obj);
        let o = self.exp(obj, P_PRIM);
        match &to {
            Tipo::Texto => {
                // o índice conta letras como o aluno vê, não unidades UTF-16
                let s = self.e(i);
                if java {
                    Cod::prim(format!("Gandr.em({o}, {s})"))
                } else {
                    Cod::prim(format!("Gandr.Em({o}, {s})"))
                }
            }
            Tipo::Dicionario(k, _) => {
                let k = (**k).clone();
                let s = self.elemento(i, &k);
                if java {
                    Cod::prim(format!("Gandr.em({o}, {s})")).caixa()
                } else {
                    Cod::prim(format!("Gandr.Em({o}, {s})"))
                }
            }
            Tipo::Qualquer | Tipo::Generico(..) => {
                // valor sem tipo conhecido (o que `lerJson` devolve): o apoio
                // olha o que ele é na hora
                let k = self.ecx(i);
                if java {
                    // um objeto da biblioteca (a linha de uma tabela) tem o tipo
                    // do resultado conhecido: o valor sai convertido
                    let te = self.tipo(e);
                    if !te.eh_aberto() && !matches!(te, Tipo::Vazio) {
                        let tc = self.tjc(&te);
                        return Cod::prim(format!("(({tc}) Gandr.emValor({o}, {k}))")).caixa();
                    }
                    Cod::prim(format!("Gandr.emValor({o}, {k})"))
                } else {
                    Cod::prim(format!("Gandr.EmValor({o}, {k})"))
                }
            }
            Tipo::Tupla(_) => {
                if let ExprK::Inteiro(k) = &i.tipo {
                    return if java {
                        Cod::prim(format!("{o}.item{}()", k + 1)).caixa()
                    } else {
                        Cod::prim(format!("{o}.Item{}", k + 1))
                    };
                }
                let s = self.indice_int(i);
                Cod::prim(format!("{o}.itens().get({s})")).caixa()
            }
            _ => {
                let s = self.indice_int(i);
                if java {
                    Cod::prim(format!("{o}.get({s})")).caixa()
                } else {
                    Cod::prim(format!("{o}[{s}]"))
                }
            }
        }
    }

    /// Um índice como `int`.
    pub fn indice_int(&mut self, i: &Expr) -> String {
        let c = self.ex(i);
        if c.int {
            return c.s;
        }
        format!("(int) {}", c.em(P_UN))
    }

    fn seguro_(&mut self, e: &Expr, objeto: &Expr, corpo: &Expr) -> Cod {
        let o = self.e(objeto);
        let java = self.java();
        if !java {
            // `objeto?.resto` do C#: o corpo usa o alvo
            self.alvos.push(format!("{o}?"));
            let c = self.e(corpo);
            self.alvos.pop();
            return Cod::prim(c);
        }
        // `Optional.ofNullable(o).map(x -> ...).orElse(null)`
        let t = self.novo_temp("v");
        self.alvos.push(t.clone());
        let c = self.ecx(corpo);
        self.alvos.pop();
        let _ = e;
        Cod::prim(format!(
            "Optional.ofNullable({o}).map({t} -> {c}).orElse(null)"
        ))
        .caixa()
    }

    // ----- funções anônimas ----------------------------------------------------------

    /// Laço usado como valor: uma função anônima chamada na hora; `sustar v`
    /// vira `return v` e, sem `sustar`, vale o `senão` (ou nulo).
    fn laco_valor(&mut self, e: &Expr, laco: &Instr, senao: Option<&Expr>) -> Cod {
        let java = self.java();
        let t = self.tipo(e);
        let rotulo = match &laco.tipo {
            InstrK::Enquanto { rotulo, .. }
            | InstrK::Fazer { rotulo, .. }
            | InstrK::Repita { rotulo, .. }
            | InstrK::ParaNumerico { rotulo, .. }
            | InstrK::ParaCada { rotulo, .. }
            | InstrK::ParaC { rotulo, .. } => rotulo.as_ref().map(|r| r.nome.clone()),
            _ => None,
        };
        self.lacos_valor.push((self.lacos.len(), rotulo));
        self.abertas.push(FuncaoAberta {
            retorno: t.clone(),
            anonima: true,
        });
        // o Java recusa o `return` do `senão` quando o laço nunca termina
        // sozinho (`fazer { sustar x; } enquanto falso`): o `if (true)` deixa
        let preso = java
            && match &laco.tipo {
                InstrK::Fazer { corpo, .. } | InstrK::Repita { corpo, .. } => {
                    corpo.instrucoes.last().is_some_and(|i| self.termina(i))
                }
                InstrK::Enquanto { cond, .. } => matches!(cond.tipo, ExprK::Logico(true)),
                _ => false,
            };
        let corpo = self.bloco_inline(|s| {
            if preso {
                s.abrir("if (true)");
            }
            s.instr(laco);
            if preso {
                s.fechar();
            }
            let v = match senao {
                Some(x) => s.elemento(x, &t),
                None => "null".into(),
            };
            s.linha(format!("return {v};"));
        });
        self.abertas.pop();
        self.lacos_valor.pop();
        let tc = self.tjc(&t);
        if java {
            Cod::prim(format!("((Supplier<{tc}>) () -> {corpo}).get()"))
        } else {
            Cod::prim(format!("((Func<{tc}>) (() => {corpo}))()"))
        }
    }

    pub fn lambda(&mut self, f: &Funcao, t: &Tipo) -> Cod {
        let java = self.java();
        let ps: Vec<String> = f.params.iter().map(|p| self.nome_decl(&p.decl)).collect();
        let cab = if ps.len() == 1 {
            ps[0].clone()
        } else {
            format!("({})", ps.join(", "))
        };
        let retorno = match t {
            Tipo::Funcao(_, r) => (**r).clone(),
            _ => Tipo::Qualquer,
        };
        let seta = if java { "->" } else { "=>" };
        match &f.corpo {
            CorpoFuncao::Expr(x) => {
                let corpo = if matches!(retorno, Tipo::Vazio) {
                    self.e(x)
                } else if java {
                    self.elemento(x, &retorno)
                } else {
                    self.para(x, &retorno)
                };
                Cod::novo(format!("{cab} {seta} {corpo}"), P_LAMBDA)
            }
            CorpoFuncao::Bloco(b) => {
                self.abertas.push(FuncaoAberta {
                    retorno,
                    anonima: true,
                });
                let corpo = self.bloco_inline(|s| s.instrs(&b.instrucoes));
                self.abertas.pop();
                Cod::novo(format!("{cab} {seta} {corpo}"), P_LAMBDA)
            }
        }
    }

    // ----- compreensões --------------------------------------------------------------

    fn compreensao(&mut self, e: &Expr, c: &Compreensao) -> Cod {
        let java = self.java();
        let t = self.tipo(e);
        // com desestruturação ou mais de um `para`, a compreensão vira os
        // próprios laços dentro de uma função anônima
        let paras = c
            .clausulas
            .iter()
            .filter(|cl| matches!(cl, Clausula::Para { .. }))
            .count();
        let desestrutura = c
            .clausulas
            .iter()
            .any(|cl| matches!(cl, Clausula::Para { alvo, .. } if !matches!(alvo, Alvo::Nome(_))));
        // o dicionário também: o `Collectors.toMap` perde o tipo quando a
        // compreensão é argumento de um método com sobrecarga
        if paras > 1 || desestrutura || c.colecao == TipoColecao::Dicionario {
            return self.compreensao_lacos(c, &t);
        }
        // fonte: a primeira cláusula `para`
        let mut fonte = String::new();
        let mut v: Vec<String> = Vec::new();
        let mut primeiro = true;
        let mut nome_atual: Option<String> = None;
        let _ = &mut nome_atual;
        for cl in &c.clausulas {
            match cl {
                Clausula::Para { alvo, iteravel } => {
                    let Alvo::Nome(d) = alvo else {
                        return self.ainda_nao("a compreensão com desestruturação", e.span);
                    };
                    let n = self.nome_decl(d);
                    let s = self.fluxo(iteravel);
                    if primeiro {
                        fonte = s;
                        primeiro = false;
                        nome_atual = Some(n);
                    } else {
                        return self.ainda_nao("a compreensão com dois `para`", e.span);
                    }
                }
                Clausula::Se(cond) => {
                    let n = nome_atual.clone().unwrap_or_default();
                    let sc = self.e(cond);
                    if java {
                        v.push(format!(".filter({n} -> {sc})"));
                    } else {
                        v.push(format!(".Where({n} => {sc})"));
                    }
                }
            }
        }
        let n = nome_atual.unwrap_or_default();
        let el_t = match &t {
            Tipo::Vetor(x) | Tipo::Conjunto(x) => (**x).clone(),
            _ => Tipo::Qualquer,
        };
        match c.colecao {
            TipoColecao::Vetor | TipoColecao::Conjunto => {
                let x = if java {
                    self.elemento(&c.elemento, &el_t)
                } else {
                    self.para(&c.elemento, &el_t)
                };
                let identidade = x == n;
                if !identidade {
                    if java && matches!(el_t, Tipo::Funcao(..)) {
                        // uma função anônima como elemento precisa do tipo
                        let tc = self.tjc(&el_t);
                        v.push(format!(".<{tc}>map({n} -> {x})"));
                    } else if java {
                        v.push(format!(".map({n} -> {x})"));
                    } else {
                        v.push(format!(".Select({n} => {x})"));
                    }
                }
                let fim = match (c.colecao, java) {
                    (TipoColecao::Vetor, true) => ".collect(Collectors.toList())",
                    (_, true) => ".collect(Collectors.toCollection(LinkedHashSet::new))",
                    (TipoColecao::Vetor, false) => ".ToList()",
                    (_, false) => ".ToHashSet()",
                };
                if java && c.colecao == TipoColecao::Conjunto {
                    // o `toCollection` só acha o tipo com um alvo: o molde dá
                    let tj = self.tj(&t);
                    return Cod::prim(format!("(({tj}) {fonte}{}{fim})", v.join("")));
                }
                Cod::prim(format!("{fonte}{}{fim}", v.join("")))
            }
            TipoColecao::Dicionario => {
                let (kt, vt) = match &t {
                    Tipo::Dicionario(k, v) => ((**k).clone(), (**v).clone()),
                    _ => (Tipo::Qualquer, Tipo::Qualquer),
                };
                let k = self.elemento(&c.elemento, &kt);
                let val = match &c.valor {
                    Some(x) => self.elemento(x, &vt),
                    None => "null".into(),
                };
                if java {
                    Cod::prim(format!(
                        "{fonte}{}.collect(Collectors.toMap({n} -> {k}, {n} -> {val}, (a, b) -> b, LinkedHashMap::new))",
                        v.join("")
                    ))
                } else {
                    Cod::prim(format!(
                        "{fonte}{}.ToDictionary({n} => {k}, {n} => {val})",
                        v.join("")
                    ))
                }
            }
        }
    }

    fn compreensao_lacos(&mut self, c: &Compreensao, t: &Tipo) -> Cod {
        let java = self.java();
        let tj = self.tj(t);
        let r = self.novo_temp("colecao");
        let novo = if java {
            match c.colecao {
                TipoColecao::Vetor => "new ArrayList<>()".to_string(),
                TipoColecao::Conjunto => "new LinkedHashSet<>()".to_string(),
                TipoColecao::Dicionario => "new LinkedHashMap<>()".to_string(),
            }
        } else {
            format!("new {tj}()")
        };
        let corpo = self.bloco_inline(|s| {
            s.linha(format!("{tj} {r} = {novo};"));
            s.clausulas(c, 0, &r, t);
            s.linha(format!("return {r};"));
        });
        let tc = self.tjc(t);
        if java {
            Cod::prim(format!("((Supplier<{tc}>) () -> {corpo}).get()"))
        } else {
            Cod::prim(format!("((Func<{tc}>) (() => {corpo}))()"))
        }
    }

    /// As cláusulas da compreensão a partir de `i`, uma dentro da outra; no
    /// fim, o elemento entra na coleção `r`.
    fn clausulas(&mut self, c: &Compreensao, i: usize, r: &str, t: &Tipo) {
        let java = self.java();
        match c.clausulas.get(i) {
            Some(Clausula::Para { alvo, iteravel }) => {
                self.para_cada(
                    alvo,
                    iteravel,
                    &mut |s: &mut Self| s.clausulas(c, i + 1, r, t),
                    None,
                );
            }
            Some(Clausula::Se(cond)) => {
                let sc = self.e(cond);
                self.abrir(format!("if ({sc})"));
                self.clausulas(c, i + 1, r, t);
                self.fechar();
            }
            None => match (c.colecao, t) {
                (TipoColecao::Dicionario, Tipo::Dicionario(kt, vt)) => {
                    let (kt, vt) = ((**kt).clone(), (**vt).clone());
                    let (k, v) = if java {
                        let k = self.elemento(&c.elemento, &kt);
                        let v = match &c.valor {
                            Some(x) => self.elemento(x, &vt),
                            None => "null".into(),
                        };
                        (k, v)
                    } else {
                        let k = self.para(&c.elemento, &kt);
                        let v = match &c.valor {
                            Some(x) => self.para(x, &vt),
                            None => "null".into(),
                        };
                        (k, v)
                    };
                    if java {
                        self.linha(format!("{r}.put({k}, {v});"));
                    } else {
                        self.linha(format!("{r}[{k}] = {v};"));
                    }
                }
                _ => {
                    let el = match t {
                        Tipo::Vetor(x) | Tipo::Conjunto(x) => (**x).clone(),
                        _ => Tipo::Qualquer,
                    };
                    let x = if java {
                        self.elemento(&c.elemento, &el)
                    } else {
                        self.para(&c.elemento, &el)
                    };
                    if java {
                        self.linha(format!("{r}.add({x});"));
                    } else {
                        self.linha(format!("{r}.Add({x});"));
                    }
                }
            },
        }
    }

    /// Uma coleção como fluxo (`stream()` do Java, a própria coleção no C#).
    pub fn fluxo(&mut self, iteravel: &Expr) -> String {
        let java = self.java();
        let t = self.tipo(iteravel);
        if let ExprK::Intervalo {
            inicio,
            fim,
            inclusivo,
            passo: None,
        } = &iteravel.tipo
        {
            let i = self.e(inicio);
            let f = self.e(fim);
            if java {
                let m = if *inclusivo { "rangeClosed" } else { "range" };
                return format!("LongStream.{m}({i}, {f}).boxed()");
            }
            let f = if *inclusivo { format!("{f} + 1") } else { f };
            return format!("Gandr.Intervalo({i}, {f})");
        }
        let o = self.exp(iteravel, P_PRIM);
        match t {
            Tipo::Texto => {
                if java {
                    format!("Gandr.caracteres({o}).stream()")
                } else {
                    o
                }
            }
            Tipo::Intervalo => {
                if java {
                    format!("{o}.paraVetor().stream()")
                } else {
                    o
                }
            }
            Tipo::Dicionario(..) => {
                if java {
                    format!("{o}.keySet().stream()")
                } else {
                    format!("{o}.Keys")
                }
            }
            _ => {
                if java {
                    format!("{o}.stream()")
                } else {
                    o
                }
            }
        }
    }

    // ----- objetos -------------------------------------------------------------------

    fn novo_(&mut self, e: &Expr, classe: &str, tipos: &[TipoAst], args: &[Arg]) -> Cod {
        let nome = self.nome_classe(classe);
        let ger = if tipos.is_empty() {
            match self.tipo(e) {
                Tipo::Objeto(c) if !c.args.is_empty() => "<>".to_string(),
                _ => String::new(),
            }
        } else {
            let v: Vec<String> = tipos.iter().map(|t| self.tipo_ast(t, true)).collect();
            format!("<{}>", v.join(", "))
        };
        let a = self.argumentos_construtor(e, classe, args);
        Cod::prim(format!("new {nome}{ger}({})", a.join(", ")))
    }

    pub fn teste_tipo(&mut self, e: &Expr, valor: &Expr, tipo: &TipoAst) -> String {
        let java = self.java();
        let v = if java
            && matches!(
                self.tipo(valor),
                Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere
            ) {
            let x = self.ecx(valor);
            format!("((Object) {x})")
        } else {
            self.exp(valor, P_REL)
        };
        if let Some((_, _, _)) = self.a.eh_variante.get(&e.id).copied() {
            let nome = nome_tipo_ast(tipo).unwrap_or_default();
            let var = nome.rsplit('.').next().unwrap_or(&nome).to_string();
            let en = self.enum_da_variante(&var);
            let tem = self
                .classes
                .get(&en)
                .is_some_and(|i| self.enum_com_dados(i.classe));
            if tem {
                return format!("{v} instanceof {en}.{var}");
            }
            return format!("{v} == {en}.{var}");
        }
        let kw = if java { "instanceof" } else { "is" };
        match self.a.eh.get(&e.id) {
            Some(TesteTipo::Primitivo(k)) => {
                let t = match (k, java) {
                    (0, true) => "Long",
                    (1, true) => "Double",
                    (2, true) => "String",
                    (3, true) => "Boolean",
                    (4, true) => "Character",
                    (5, true) => "List<?>",
                    (6, true) => "Map<?, ?>",
                    (7, true) => "Tupla",
                    (8, true) => "Set<?>",
                    (10, true) => "Object",
                    (0, false) => "long",
                    (1, false) => "double",
                    (2, false) => "string",
                    (3, false) => "bool",
                    (4, false) => "char",
                    (5, false) => "System.Collections.IList",
                    (6, false) => "System.Collections.IDictionary",
                    (8, false) => "System.Collections.ISet",
                    _ => "object",
                };
                if *k == 9 {
                    return format!("{v} == null");
                }
                format!("{v} {kw} {t}")
            }
            _ => {
                let nome = nome_tipo_ast(tipo).unwrap_or_default();
                let c = self.nome_classe(&nome);
                format!("{v} {kw} {c}")
            }
        }
    }

    // ----- chamadas ------------------------------------------------------------------

    fn chamada(&mut self, e: &Expr, funcao: &Expr, args: &[Arg]) -> Cod {
        let java = self.java();
        // função da biblioteca
        if let Some(Ref::Nativa(i)) = self.a.refs.get(&funcao.id).copied() {
            return self.chamada_nativa(e, i, args);
        }
        // função ou classe de outro arquivo (`área(2)`, `geo.área(2)`, `geo.Ponto(1, 2)`)
        if let Some(Ref::Global(g)) = self.a.refs.get(&funcao.id).copied() {
            if !self.global_decl.contains_key(&g) {
                // o passo a passo de `algoritmos` desenha com o motor de
                // desenhos do Gandr, que não existe no alvo
                let passos = self.externos.get(&g).is_some_and(|x| {
                    x.caminho.trim_end_matches(".gandr")
                        == format!("{}algoritmos", crate::emissor::MODULO_DA_BIBLIOTECA)
                        && x.funcao
                            .and_then(|f| f.nome.as_ref())
                            .is_some_and(|n| n.nome == "mostrarPassos")
                });
                if passos {
                    let c = self.sem_traducao(
                        "mostrarPassos",
                        "liga o passo a passo, que desenha cada troca com o motor de desenhos do Gandr, que não existe no alvo",
                        e.span,
                    );
                    return Cod::prim(format!("null /* {c} */"));
                }
                let x = self
                    .externos
                    .get(&g)
                    .map(|x| (format!("{}.{}", x.modulo, x.nome), x.funcao));
                if let Some((alvo, Some(f))) = x {
                    let a = self.argumentos(e.id, args, Some(f));
                    let caixa = matches!(self.tipo(e), Tipo::Generico(..));
                    let mut c = Cod::prim(format!("{alvo}({})", a.join(", ")));
                    c.caixa = caixa && java;
                    return c;
                }
                if let (Tipo::Classe(_), ExprK::Membro { objeto, nome, .. }) =
                    (self.tipo(funcao), &funcao.tipo)
                {
                    if let ExprK::Nome(m) = &objeto.tipo {
                        return self.novo_(e, &format!("{m}.{nome}"), &[], args);
                    }
                }
            }
        }
        // registro ou erro aninhado: `Tabuleiro.Casa(1, 1)`
        if let (Some(Ref::Global(_)), ExprK::Membro { .. }, Tipo::Classe(r)) = (
            self.a.refs.get(&funcao.id).copied(),
            &funcao.tipo,
            self.tipo(funcao),
        ) {
            if self.classes.contains_key(r.nome.as_ref()) {
                return self.novo_(e, &r.nome, &[], args);
            }
        }
        // método da biblioteca (`v.adicionar(x)`)
        if let Some(m) = self.a.metodos.get(&e.id).copied() {
            if let ExprK::Membro { objeto, .. } = &funcao.tipo {
                return self.metodo_biblioteca(e, m, objeto, args);
            }
        }
        if let Some(g) = self.a.chamadas_extensao.get(&e.id).copied() {
            let (Some(f), ExprK::Membro { objeto, .. }) =
                (self.extensoes.get(&g).copied(), &funcao.tipo)
            else {
                return self.ainda_nao("o método de extensão de outro arquivo", e.span);
            };
            let nome = f
                .nome
                .as_ref()
                .map(|n| self.nome_decl(n))
                .unwrap_or_default();
            let nome = if self.java() {
                nome
            } else {
                super::poo::pascal_se(&nome, false)
            };
            let tisto = f
                .params
                .iter()
                .find(|p| p.decl.nome == "isto")
                .map(|p| self.tipo_decl(p.decl.id))
                .unwrap_or(Tipo::Qualquer);
            let mut a = vec![self.para(objeto, &tisto)];
            a.extend(self.argumentos(e.id, args, Some(f)));
            return Cod::prim(format!("{nome}({})", a.join(", ")));
        }
        // variante com dados: `Forma.Círculo(2.0)`
        if let Some((_, var)) = self.a.variantes_nome.get(&funcao.id).cloned() {
            let en = self.enum_da_variante(&var);
            let a = self.argumentos_variante(&en, &var, args);
            return Cod::prim(format!("new {en}.{var}({})", a.join(", ")));
        }
        if let Some((en_g, var)) = self.variante_qualificada(funcao) {
            let en = self.nome_classe(&en_g);
            let v = nomes::seguro(&var, self.d);
            let com_dados = self.classes[en_g.as_str()]
                .classe
                .variantes
                .iter()
                .any(|x| x.nome.nome == var && !x.campos.is_empty());
            if !com_dados {
                return Cod::prim(format!("{en}.{v}"));
            }
            let a = self.argumentos_variante(&en_g, &var, args);
            return Cod::prim(format!("new {en}.{v}({})", a.join(", ")));
        }
        // `Enum.valores()`, `e.nome()`, `e.ordinal()`
        if let ExprK::Membro { objeto, nome, .. } = &funcao.tipo {
            if args.is_empty() {
                if let Some(c) = self.metodo_de_enumeracao(objeto, nome) {
                    return c;
                }
            }
        }
        // `registro.com(campo: valor)`
        if let ExprK::Membro { objeto, nome, .. } = &funcao.tipo {
            if nome == "com" && !args.is_empty() && args.iter().all(|a| a.nome.is_some()) {
                return self.registro_com(e, objeto, args);
            }
        }
        match &funcao.tipo {
            ExprK::Super { nome, .. } => {
                let a = self.argumentos(e.id, args, None);
                let s = if java { "super" } else { "base" };
                if nome == "construtor" {
                    return Cod::prim(format!("{s}({})", a.join(", ")));
                }
                return Cod::prim(format!("{s}.{}({})", self.nome_membro(nome), a.join(", ")));
            }
            ExprK::Membro { objeto, nome, .. } if self.dinamico(objeto) => {
                let o = self.e(objeto);
                let a = self.argumentos(e.id, args, None);
                let nm = self.nome_metodo_chamado(nome);
                let q = self.quem();
                let f = if java { "Gandr.chamar" } else { "Gandr.Chamar" };
                let mut todos = vec![o, format!("\"{nm}\""), q];
                todos.extend(a);
                return Cod::prim(format!("{f}({})", todos.join(", "))).caixa();
            }
            ExprK::Membro { objeto, nome, .. } => {
                let to = self.tipo(objeto);
                // método de classe (estático): `Classe.m(...)`
                let o = self.exp(objeto, P_PRIM);
                let f = self.funcao_de_metodo_em(&to, nome, Some(e.id));
                let a = self.argumentos(e.id, args, f);
                // campo de tipo função: `o.f.apply(...)`
                let tf = match self.tipo(funcao) {
                    Tipo::Funcao(ps, r) => Some(Tipo::Funcao(ps, r)),
                    _ => self.tipo_campo(&to, nome),
                };
                if let Some(Tipo::Funcao(ps, r)) = tf {
                    let eh_metodo = self.metodo_existe(&to, nome);
                    if !eh_metodo {
                        let m = self.metodo_funcional(ps.len(), &r);
                        let caixa = !matches!(*r, Tipo::Vazio);
                        let mut c = if java {
                            Cod::prim(format!(
                                "{o}.{}.{m}({})",
                                self.nome_membro(nome),
                                a.join(", ")
                            ))
                        } else {
                            Cod::prim(format!("{o}.{}({})", self.nome_membro(nome), a.join(", ")))
                        };
                        c.caixa = caixa && java;
                        return c;
                    }
                }
                let nm = self.nome_metodo_chamado(nome);
                let caixa = matches!(self.tipo(e), Tipo::Generico(..));
                let mut c = Cod::prim(format!("{o}.{nm}({})", a.join(", ")));
                c.caixa = caixa;
                return c;
            }
            _ => {}
        }
        // função do programa chamada pelo nome
        if let ExprK::Nome(n) = &funcao.tipo {
            let decl = match self.a.refs.get(&funcao.id).copied() {
                Some(Ref::Global(g)) => self.global_decl.get(&g).copied(),
                Some(Ref::Local(d)) => Some(d),
                _ => None,
            };
            if let Some(d) = decl {
                let topo = matches!(self.a.refs.get(&funcao.id), Some(Ref::Global(_)));
                if topo {
                    if let Some(f) = self.funcoes.get(&d).copied() {
                        let a = self.argumentos(e.id, args, Some(f));
                        let nome = super::poo::pascal_se(&self.nome_id(d, n), java);
                        return Cod::prim(format!("{nome}({})", a.join(", ")));
                    }
                }
            }
            // construção sem `novo`
            if let Tipo::Classe(_) = self.tipo(funcao) {
                return self.novo_(e, n, &[], args);
            }
        }
        // valor de tipo função: `f.apply(x)`
        let tf = self.tipo(funcao);
        let a = self.argumentos(e.id, args, None);
        let f = self.exp(funcao, P_PRIM);
        match tf {
            Tipo::Funcao(ps, r) => {
                if java {
                    let m = self.metodo_funcional(ps.len(), &r);
                    let mut c = Cod::prim(format!("{f}.{m}({})", a.join(", ")));
                    c.caixa = !matches!(*r, Tipo::Vazio);
                    c
                } else {
                    Cod::prim(format!("{f}({})", a.join(", ")))
                }
            }
            Tipo::Qualquer => {
                let fx = if java {
                    "Gandr.chamarValor"
                } else {
                    "Gandr.ChamarValor"
                };
                let mut todos = vec![f];
                todos.extend(a);
                Cod::prim(format!("{fx}({})", todos.join(", "))).caixa()
            }
            // objeto com `operador chamar`: `dobro(21)` -> `dobro.chamar(21)`
            Tipo::Objeto(_)
                if self
                    .classe_de(funcao)
                    .is_some_and(|c| self.tem_operador(&c, "chamar")) =>
            {
                let m = super::poo::pascal_se(super::poo::metodo_operador("chamar"), java);
                Cod::prim(format!("{f}.{m}({})", a.join(", ")))
            }
            _ => self.ainda_nao("a chamada de um valor sem tipo de função", e.span),
        }
    }

    pub fn nome_metodo_chamado(&self, nome: &str) -> String {
        match nome {
            "paraTexto" => {
                if self.java() {
                    "toString".into()
                } else {
                    "ToString".into()
                }
            }
            "comparar" => {
                if self.java() {
                    "compareTo".into()
                } else {
                    "CompareTo".into()
                }
            }
            _ => {
                if self.java() {
                    self.nome_membro(nome)
                } else {
                    super::poo::pascal(nome)
                }
            }
        }
    }

    /// Os métodos que toda enumeração tem: `valores()`, `nome()` e `ordinal()`.
    fn metodo_de_enumeracao(&mut self, objeto: &Expr, nome: &str) -> Option<Cod> {
        let java = self.java();
        let to = self.tipo(objeto);
        let (classe, estatico) = match &to {
            Tipo::Objeto(c) => (c.nome.to_string(), false),
            Tipo::Classe(c) => (c.nome.to_string(), true),
            _ => return None,
        };
        let base = classe.split('<').next().unwrap_or(&classe).to_string();
        let info = self.classes.get(&base)?;
        if info.classe.tipo != TipoClasse::Enumeracao || self.metodo_existe(&to, nome) {
            return None;
        }
        let com_dados = info.classe.variantes.iter().any(|v| !v.campos.is_empty());
        let en = self.nome_classe(&base);
        if estatico {
            if !matches!(nome, "valores" | "todos") || com_dados {
                return None;
            }
            return Some(if java {
                Cod::prim(format!("new ArrayList<>(List.of({en}.values()))"))
            } else {
                Cod::prim(format!("Enum.GetValues<{en}>().ToList()"))
            });
        }
        let o = self.exp(objeto, P_PRIM);
        match (nome, com_dados, java) {
            ("nome", false, true) => Some(Cod::prim(format!("{o}.name()"))),
            ("nome", false, false) => Some(Cod::prim(format!("{o}.ToString()"))),
            ("nome", true, true) => Some(Cod::prim(format!("{o}.getClass().getSimpleName()"))),
            ("nome", true, false) => Some(Cod::prim(format!("{o}.GetType().Name"))),
            ("ordinal", false, true) => {
                let mut c = Cod::novo(format!("(long) {o}.ordinal()"), P_UN);
                c.int = false;
                Some(c)
            }
            ("ordinal", false, false) => Some(Cod::novo(format!("(long) {o}"), P_UN)),
            _ => None,
        }
    }

    fn metodo_existe(&self, t: &Tipo, nome: &str) -> bool {
        match t {
            Tipo::Objeto(c) | Tipo::Classe(c) => {
                let n = c.nome.to_string();
                let n = n.split('<').next().unwrap_or(&n).to_string();
                let mut atual = Some(n);
                let mut voltas = 0;
                while let Some(cn) = atual {
                    voltas += 1;
                    if voltas > 32 {
                        break;
                    }
                    let Some(i) = self.classes.get(&cn) else {
                        break;
                    };
                    if i.classe.membros.iter().any(|m| {
                        matches!(&m.k, MembroK::Metodo { funcao, .. } if funcao.nome.as_ref().is_some_and(|x| x.nome == nome))
                    }) {
                        return true;
                    }
                    for interface in &i.classe.interfaces {
                        if let Some(nn) = nome_tipo_ast(interface) {
                            if self.metodo_existe(
                                &Tipo::Objeto(gandr_semantica::tipos::RefClasse {
                                    id: 0,
                                    nome: nn.as_str().into(),
                                    args: Vec::new(),
                                }),
                                nome,
                            ) {
                                return true;
                            }
                        }
                    }
                    atual = i.classe.pai.as_ref().and_then(nome_tipo_ast);
                }
                false
            }
            _ => false,
        }
    }

    /// O tipo do campo `nome` da classe do valor (subindo pelos pais).
    pub fn tipo_campo(&self, t: &Tipo, nome: &str) -> Option<Tipo> {
        let n = match t {
            Tipo::Objeto(c) | Tipo::Classe(c) => c.nome.to_string(),
            _ => return None,
        };
        let mut atual = Some(n.split('<').next().unwrap_or(&n).to_string());
        let mut voltas = 0;
        while let Some(cn) = atual {
            voltas += 1;
            if voltas > 32 {
                break;
            }
            let i = self.classes.get(&cn)?;
            for m in &i.classe.membros {
                if let MembroK::Campo { decl, .. } = &m.k {
                    if decl.nome == nome {
                        return Some(self.tipo_decl(decl.id));
                    }
                }
            }
            atual = i.classe.pai.as_ref().and_then(nome_tipo_ast);
        }
        None
    }

    /// A função do método `nome` da classe do valor (para os parâmetros padrão).
    /// A versão escolhida pela análise, quando `f` é uma de várias com o mesmo nome.
    pub fn eh_versao_escolhida(&self, chamada: Option<Id>, f: &Funcao, nome: &str) -> bool {
        let Some(w) = chamada.and_then(|c| self.a.sobrecargas.get(&c)) else {
            return true;
        };
        match self.a.metodos_internos.get(&f.id) {
            Some(i) => i == w,
            None => w == nome,
        }
    }

    pub fn funcao_de_metodo_em(
        &self,
        t: &Tipo,
        nome: &str,
        chamada: Option<Id>,
    ) -> Option<&'a Funcao> {
        let n = match t {
            Tipo::Objeto(c) | Tipo::Classe(c) => c.nome.to_string(),
            _ => return None,
        };
        let mut atual = Some(n.split('<').next().unwrap_or(&n).to_string());
        let mut voltas = 0;
        while let Some(cn) = atual {
            voltas += 1;
            if voltas > 32 {
                break;
            }
            let i = self.classes.get(&cn)?;
            for m in &i.classe.membros {
                if let MembroK::Metodo { funcao, .. } = &m.k {
                    if funcao.nome.as_ref().is_some_and(|x| x.nome == nome)
                        && self.eh_versao_escolhida(chamada, funcao, nome)
                    {
                        return Some(&**funcao);
                    }
                }
            }
            atual = i.classe.pai.as_ref().and_then(nome_tipo_ast);
        }
        None
    }

    fn construtor_de_em(&self, classe: &str, chamada: Option<Id>) -> Option<&'a Funcao> {
        let i = self.classes.get(classe)?;
        for m in &i.classe.membros {
            if let MembroK::Metodo {
                tipo: TipoMetodo::Construtor,
                funcao,
                ..
            } = &m.k
            {
                if self.eh_versao_escolhida(chamada, funcao, "construtor") {
                    return Some(&**funcao);
                }
            }
        }
        None
    }

    fn argumentos_construtor(&mut self, e: &Expr, classe: &str, args: &[Arg]) -> Vec<String> {
        let base = classe
            .split('<')
            .next()
            .unwrap_or(classe)
            .trim()
            .to_string();
        let f = self.construtor_de_em(&base, Some(e.id));
        let info = self.classes.get(&base);
        // registro sem construtor: os campos na ordem
        if let Some(i) = info {
            if f.is_none() && i.classe.tipo == TipoClasse::Registro {
                let campos: Vec<Tipo> = i
                    .classe
                    .membros
                    .iter()
                    .filter_map(|m| match &m.k {
                        MembroK::Campo { decl, .. } if !m.estatico => Some(self.tipo_decl(decl.id)),
                        _ => None,
                    })
                    .collect();
                let mut ordem = self
                    .a
                    .args
                    .get(&e.id)
                    .cloned()
                    .unwrap_or_else(|| (0..args.len()).map(FonteArg::Arg).collect());
                while ordem.len() < campos.len() {
                    ordem.push(FonteArg::Ausente);
                }
                let mut r = Vec::new();
                for (k, fa) in ordem.iter().enumerate() {
                    let t = campos.get(k).cloned().unwrap_or(Tipo::Qualquer);
                    match fa {
                        FonteArg::Arg(i) => r.push(self.para(&args[*i].valor, &t)),
                        FonteArg::Ausente => {
                            // valor padrão do campo
                            let v = self.valor_campo(&base, k);
                            r.push(v);
                        }
                    }
                }
                return r;
            }
        }
        self.argumentos(e.id, args, f)
    }

    fn valor_campo(&mut self, classe: &str, k: usize) -> String {
        let Some(i) = self.classes.get(classe) else {
            return "null".into();
        };
        let campos: Vec<&Membro> = i
            .classe
            .membros
            .iter()
            .filter(|m| matches!(m.k, MembroK::Campo { .. }) && !m.estatico)
            .collect();
        if let Some(m) = campos.get(k) {
            if let MembroK::Campo {
                valor: Some(v),
                decl,
                ..
            } = &m.k
            {
                let t = self.tipo_decl(decl.id);
                return self.para(v, &t);
            }
            if let MembroK::Campo { decl, .. } = &m.k {
                let t = self.tipo_decl(decl.id);
                return self.valor_padrao(&t);
            }
        }
        "null".into()
    }

    fn argumentos_variante(&mut self, en: &str, var: &str, args: &[Arg]) -> Vec<String> {
        let tipos: Vec<Tipo> = self
            .classes
            .get(en)
            .and_then(|i| i.classe.variantes.iter().find(|v| v.nome.nome == var))
            .map(|v| v.campos.iter().map(|(d, _)| self.tipo_decl(d.id)).collect())
            .unwrap_or_default();
        args.iter()
            .enumerate()
            .map(|(k, a)| {
                let t = tipos.get(k).cloned().unwrap_or(Tipo::Qualquer);
                self.para(&a.valor, &t)
            })
            .collect()
    }

    fn registro_com(&mut self, e: &Expr, objeto: &Expr, args: &[Arg]) -> Cod {
        let Some(c) = self.classe_de(objeto) else {
            return self.ainda_nao("o `com` fora de um registro", e.span);
        };
        let campos: Vec<(String, Tipo)> = self.classes[&c]
            .classe
            .membros
            .iter()
            .filter_map(|m| match &m.k {
                MembroK::Campo { decl, .. } if !m.estatico => {
                    Some((decl.nome.clone(), self.tipo_decl(decl.id)))
                }
                _ => None,
            })
            .collect();
        let o = self.exp(objeto, P_PRIM);
        let java = self.java();
        if !java {
            let partes: Vec<String> = args
                .iter()
                .map(|a| {
                    let n = &a.nome.as_ref().unwrap().0;
                    let t = campos
                        .iter()
                        .find(|(c, _)| c == n)
                        .map(|(_, t)| t.clone())
                        .unwrap_or(Tipo::Qualquer);
                    format!("{} = {}", super::poo::pascal(n), self.para(&a.valor, &t))
                })
                .collect();
            return Cod::prim(format!("{o} with {{ {} }}", partes.join(", ")));
        }
        let mut v = Vec::new();
        for (n, t) in &campos {
            match args
                .iter()
                .find(|a| a.nome.as_ref().is_some_and(|x| &x.0 == n))
            {
                Some(a) => v.push(self.para(&a.valor, t)),
                None => v.push(format!("{o}.{}()", self.nome_membro(n))),
            }
        }
        let nome = self.nome_classe(&c);
        Cod::prim(format!("new {nome}({})", v.join(", ")))
    }

    /// Argumentos de uma chamada de função do programa, na ordem dos parâmetros.
    pub fn argumentos(&mut self, id: Id, args: &[Arg], f: Option<&Funcao>) -> Vec<String> {
        let params: Vec<&Param> = match f {
            Some(f) => f.params.iter().filter(|p| p.decl.nome != "isto").collect(),
            None => Vec::new(),
        };
        let tipo_param = |s: &Self, k: usize| -> Tipo {
            params
                .get(k)
                .map(|p| s.tipo_decl(p.decl.id))
                .unwrap_or(Tipo::Qualquer)
        };
        let variadico = params.iter().position(|p| p.variadico);
        let mut ordem = match self.a.args.get(&id).cloned() {
            Some(o) => o,
            None if f.is_none() => {
                return args
                    .iter()
                    .enumerate()
                    .map(|(k, a)| {
                        let t = tipo_param(self, k);
                        self.para(&a.valor, &t)
                    })
                    .collect();
            }
            // só posicionais: os que faltam ficam com o valor padrão
            None => {
                let mut o: Vec<FonteArg> = (0..args.len()).map(FonteArg::Arg).collect();
                let minimo = if variadico.is_some() {
                    params.len().saturating_sub(1)
                } else {
                    params.len()
                };
                while o.len() < minimo {
                    o.push(FonteArg::Ausente);
                }
                o
            }
        };
        if variadico.is_none() {
            while ordem.len() < params.len() {
                ordem.push(FonteArg::Ausente);
            }
        }
        // variádica: os extras vão num vetor
        let mut r = Vec::new();
        if let Some(pv) = variadico {
            let n_extras = (ordem.len() + 1).saturating_sub(params.len());
            let mut k = 0;
            let mut feito = false;
            while k < ordem.len() || (k == pv && !feito) {
                if k == pv {
                    feito = true;
                    let el = match tipo_param(self, pv) {
                        Tipo::Vetor(t) => *t,
                        t => t,
                    };
                    let mut v = Vec::new();
                    let mut espalhada = None;
                    for fa in &ordem[k..k + n_extras] {
                        if let FonteArg::Arg(i) = fa {
                            if args[*i].espalhar.is_some() {
                                let x = &args[*i].valor;
                                let tv = Tipo::Vetor(Box::new(el.clone()));
                                espalhada = Some(if self.tipo(x).eh_aberto() {
                                    // de tipo aberto: confere que é vetor ao rodar
                                    // e já devolve a cópia
                                    let c = self.e(x);
                                    let t = self.tjc(&el);
                                    if self.java() {
                                        (format!("Gandr.<{t}>espalhar({c})"), true)
                                    } else {
                                        (format!("((IEnumerable<object>) {c}).Cast<{t}>()"), false)
                                    }
                                } else {
                                    (self.para(x, &tv), false)
                                });
                            } else {
                                v.push(self.elemento(&args[*i].valor, &el));
                            }
                        }
                    }
                    if let Some((lista, copiada)) = espalhada {
                        // `f(...lista)`: a função recebe uma cópia da lista
                        if copiada {
                            r.push(lista);
                        } else if self.java() {
                            r.push(format!("new ArrayList<>({lista})"));
                        } else {
                            let t = self.tjc(&el);
                            r.push(format!("new List<{t}>({lista})"));
                        }
                    } else if self.java() {
                        if v.is_empty() {
                            r.push("new ArrayList<>()".into());
                        } else {
                            r.push(format!("new ArrayList<>(List.of({}))", v.join(", ")));
                        }
                    } else {
                        let t = self.tjc(&el);
                        r.push(format!("new List<{t}> {{ {} }}", v.join(", ")));
                    }
                    k += n_extras;
                    continue;
                }
                let pk = if k > pv { k - n_extras + 1 } else { k };
                let t = tipo_param(self, pk);
                match &ordem[k] {
                    FonteArg::Arg(i) => r.push(self.para(&args[*i].valor, &t)),
                    FonteArg::Ausente => r.push(self.padrao_param(params.get(pk).copied(), &t)),
                }
                k += 1;
            }
            return r;
        }
        for (k, fa) in ordem.iter().enumerate() {
            let t = tipo_param(self, k);
            match fa {
                FonteArg::Arg(i) => r.push(self.para(&args[*i].valor, &t)),
                FonteArg::Ausente => r.push(self.padrao_param(params.get(k).copied(), &t)),
            }
        }
        r
    }

    fn padrao_param(&mut self, p: Option<&Param>, t: &Tipo) -> String {
        match p.and_then(|p| p.padrao.as_ref()) {
            Some(x) => self.para(x, t),
            None => self.valor_padrao(t),
        }
    }

    /// `int.máximo`, `byte.mínimo`...
    pub fn limite_de_tipo(&self, nome: &str) -> Option<Cod> {
        use gandr_diagnosticos::numeros::Largura;
        let (tipo, ponta) = nome.split_once('.')?;
        let l = match tipo {
            "inteiro" => Largura::Long,
            "real" => Largura::Double,
            t => Largura::do_nome(t)?,
        };
        let maximo = match ponta {
            "maximo" => true,
            "minimo" => false,
            _ => return None,
        };
        Some(match l {
            Largura::Float | Largura::Double => {
                let x = match (l, maximo) {
                    (Largura::Float, true) => f32::MAX as f64,
                    (Largura::Float, false) => f32::MIN as f64,
                    (_, true) => f64::MAX,
                    _ => f64::MIN,
                };
                Cod::novo(literal_real(x, self.java()), P_UN)
            }
            _ => {
                let n = match (l.faixa(), maximo) {
                    (Some((_, b)), true) => b,
                    (Some((a, _)), false) => a,
                    (None, true) => i64::MAX,
                    (None, false) => i64::MIN,
                };
                if n == i64::MIN {
                    Cod::prim(if self.java() {
                        "Long.MIN_VALUE"
                    } else {
                        "long.MinValue"
                    })
                } else if n > i32::MAX as i64 || n < i32::MIN as i64 {
                    Cod::novo(format!("{n}L"), P_UN)
                } else {
                    let mut c = Cod::novo(n.to_string(), P_UN);
                    c.int = true;
                    c
                }
            }
        })
    }

    fn chamada_nativa(&mut self, e: &Expr, i: u32, args: &[Arg]) -> Cod {
        let def = &NATIVAS[i as usize];
        let java = self.java();
        let nome = def.nome;
        if java && nome == "refletir" {
            if let [a] = args {
                if a.nome.is_none() {
                    self.registrar_reflexoes();
                    let v = self.arg_apoio(&a.valor);
                    return Cod::prim(format!("Gandr.refletir({v})"));
                }
            }
        }
        if java && nome == "ajuda" {
            if let Some(c) = self.ajuda_java(e, args) {
                return c;
            }
        }
        if let Some((_, motivo)) = crate::emissor::SEM_TRADUCAO
            .iter()
            .find(|(n, _)| *n == nome)
        {
            let c = self.sem_traducao(nome, motivo, e.span);
            return Cod::prim(format!("null /* {c} */"));
        }
        if (nome.starts_with("testes.")
            || nome.starts_with("teste.")
            || nome.starts_with("afirmar."))
            && !(java && self.tem_apoio(nome))
        {
            let c = self.sem_traducao(
                nome,
                "faz parte do executor de testes do Gandr (`gandr testar`)",
                e.span,
            );
            return Cod::prim(format!("null /* {c} */"));
        }
        if let Some(l) = gandr_diagnosticos::numeros::Largura::do_nome(nome) {
            if args.len() == 1 {
                let f = gandr_diagnosticos::numeros::Faixa {
                    largura: l,
                    profundidade: 0,
                };
                let x = &args[0].valor;
                let tx = self.tipo(x);
                let (alvo, conv) = if l.eh_real() {
                    (Tipo::Real, if java { "Gandr.real" } else { "Gandr.Real" })
                } else {
                    (
                        Tipo::Inteiro,
                        if java {
                            "Gandr.inteiro"
                        } else {
                            "Gandr.Inteiro"
                        },
                    )
                };
                let c = if tx == alvo || (l.eh_real() && tx == Tipo::Inteiro) {
                    Cod::prim(self.para(x, &alvo))
                } else {
                    let s = self.e(x);
                    Cod::prim(format!("{conv}({s})"))
                };
                return self.com_faixa(f, c, e.span);
            }
        }
        // os argumentos na ordem dos parâmetros; `máximo(...v)` é o mesmo
        // que `máximo(v)`
        if !matches!(nome, "maximo" | "minimo") {
            self.marcar_espalhados(args, def.assinatura, def.variadico);
        }
        let ordem = self.a.args.get(&e.id).cloned();
        let mut v: Vec<Option<&Expr>> = Vec::new();
        match (&ordem, def.variadico) {
            (Some(o), None) => {
                for fa in o {
                    match fa {
                        FonteArg::Arg(k) => v.push(Some(&args[*k].valor)),
                        FonteArg::Ausente => v.push(None),
                    }
                }
            }
            _ => {
                // variádica: os posicionais na ordem; os nomeados ficam de fora,
                // salvo a `chave:` de `máximo` e `mínimo`, que vem depois do vetor
                let com_chave = matches!(nome, "maximo" | "minimo")
                    && args.iter().filter(|a| a.nome.is_none()).count() == 1
                    && args
                        .iter()
                        .filter_map(|a| a.nome.as_ref())
                        .all(|(n, _)| n == "chave");
                if args.iter().any(|a| a.nome.is_some()) && nome != "escreva" && !com_chave {
                    return self.ainda_nao(&format!("`{nome}` com argumentos nomeados"), e.span);
                }
                for a in args {
                    if a.nome.is_none() {
                        v.push(Some(&a.valor));
                    }
                }
                if com_chave {
                    v.extend(
                        args.iter()
                            .filter(|a| a.nome.is_some())
                            .map(|a| Some(&a.valor)),
                    );
                }
            }
        }
        match self.nativa(e, nome, &v, args) {
            Some(c) => c,
            None => self.ainda_nao(&format!("a função `{nome}`"), e.span),
        }
    }

    /// Guarda os valores espalhados (`...lista`) de uma chamada da biblioteca,
    /// que viram o vetor do parâmetro variádico.
    fn marcar_espalhados(&mut self, args: &[Arg], assinatura: &str, variadico: Option<usize>) {
        // `(partes: qualquer): texto`: o parâmetro variádico é `Object...`
        let qualquer = variadico.is_some_and(|k| {
            let dentro = assinatura
                .strip_prefix('(')
                .and_then(|r| r.split_once("):"))
                .map_or("", |(d, _)| d);
            dentro
                .split(", ")
                .nth(k)
                .is_some_and(|p| p.ends_with(": qualquer"))
        });
        for a in args {
            if a.espalhar.is_some() {
                self.espalhados.insert(a.valor.id, qualquer);
            }
        }
    }

    fn metodo_biblioteca(&mut self, e: &Expr, m: u32, objeto: &Expr, args: &[Arg]) -> Cod {
        let def = &gandr_semantica::METODOS[m as usize];
        let rec = def.receptor.nome();
        let chave = format!("{rec}.{}", def.nome);
        self.marcar_espalhados(args, def.assinatura, def.variadico);
        let ordem = self.a.args.get(&e.id).cloned();
        let mut v: Vec<Option<&Expr>> = Vec::new();
        match (&ordem, def.variadico) {
            (Some(o), None) => {
                for fa in o {
                    match fa {
                        FonteArg::Arg(k) => v.push(Some(&args[*k].valor)),
                        FonteArg::Ausente => v.push(None),
                    }
                }
            }
            _ => {
                if args.iter().any(|a| a.nome.is_some()) {
                    return self.ainda_nao(
                        &format!("o método `{}` com argumentos nomeados", def.nome),
                        e.span,
                    );
                }
                for a in args {
                    v.push(Some(&a.valor));
                }
            }
        }
        if self.tipo(objeto).eh_aberto() || matches!(self.tipo(objeto), Tipo::Generico(..)) {
            return self.metodo_aberto(e, def.nome, def.assinatura, objeto, &v);
        }
        match self.metodo(e, &chave, objeto, &v) {
            Some(c) => c,
            None => self.ainda_nao(&format!("o método `{}` de {rec}", def.nome), e.span),
        }
    }

    /// Método da biblioteca num valor de tipo aberto: quem escolhe a forma é
    /// o tipo que o valor tem quando o programa roda.
    fn metodo_aberto(
        &mut self,
        e: &Expr,
        nome: &str,
        assin: &str,
        objeto: &Expr,
        v: &[Option<&Expr>],
    ) -> Cod {
        let java = self.java();
        let o = self.e(objeto);
        let mut todos = vec![o, format!("\"{nome}\"")];
        for x in v {
            todos.push(match x {
                None => "null".into(),
                Some(x) => {
                    let tx = self.tipo(x);
                    let c = self.e(x);
                    // uma função anônima solta como `Object` precisa do tipo
                    if matches!(x.tipo, ExprK::Lambda(_)) && java {
                        let tc = self.tjc(&tx);
                        format!("({tc}) {c}")
                    } else {
                        c
                    }
                }
            });
        }
        let fx = if java {
            "Gandr.metodoAberto"
        } else {
            "Gandr.MetodoAberto"
        };
        let chamada = format!("{fx}({})", todos.join(", "));
        let mut t = self.tipo(e);
        if t.eh_aberto() {
            // o tipo do resultado não depende do receptor: vem da assinatura
            let ret = assin.rsplit_once("):").map(|(_, r)| r.trim()).unwrap_or("");
            t = match ret {
                "logico" => Tipo::Logico,
                "inteiro" => Tipo::Inteiro,
                "real" => Tipo::Real,
                "texto" => Tipo::Texto,
                "caractere" => Tipo::Caractere,
                _ => t,
            };
        }
        if t.eh_aberto() || matches!(t, Tipo::Vazio) {
            return Cod::prim(chamada).caixa();
        }
        let tc = self.tjc(&t);
        if java {
            Cod::prim(format!("(({tc}) {chamada})")).caixa()
        } else {
            Cod::prim(format!("(({tc}) {chamada})"))
        }
    }

    fn nativa_como_valor(&mut self, i: u32, e: &Expr) -> Cod {
        let nome = NATIVAS[i as usize].nome;
        if let Some(c) = self.limite_de_tipo(nome) {
            return c;
        }
        match self.nativa_valor(nome) {
            Some(c) => c,
            None => self.ainda_nao(&format!("a função `{nome}` usada como valor"), e.span),
        }
    }
}

/// O nome escrito num tipo (`Animal`, `Pilha<T>` -> `Pilha`).
pub(crate) fn nome_tipo_ast(t: &TipoAst) -> Option<String> {
    match t {
        TipoAst::Nome { nome, .. } => Some(nome.clone()),
        _ => None,
    }
}

/// O operador aritmético de um `Gandr.operar` (valores do tipo `qualquer`).
fn op_dinamico(op: OpBin) -> Option<&'static str> {
    Some(match op {
        OpBin::Soma => "+",
        OpBin::Sub => "-",
        OpBin::Mul => "*",
        OpBin::Div | OpBin::DivInt => "/",
        OpBin::Resto => "%",
        OpBin::BitE => "&",
        OpBin::BitOu => "|",
        OpBin::BitXou => "^",
        OpBin::DeslEsq => "<<",
        OpBin::DeslDir => ">>",
        _ => return None,
    })
}

/// Um literal inteiro no Java precisa do `L` para casar com `Long`.
pub fn longo_literal(t: &Tipo, s: String) -> String {
    let nu = s.trim_start_matches('(').trim_end_matches(')');
    let nu = nu.strip_prefix('-').unwrap_or(nu);
    if matches!(t, Tipo::Inteiro) && !nu.is_empty() && nu.chars().all(|c| c.is_ascii_digit()) {
        format!("{s}L")
    } else {
        s
    }
}

/// O método do `BigInteger` (Java) para o operador.
/// A função do apoio Java que faz a conta entre decimais.
pub fn funcao_decimal(op: OpBin) -> &'static str {
    match op {
        OpBin::Sub => "decSubtrair",
        OpBin::Mul => "decMultiplicar",
        OpBin::Div | OpBin::DivInt => "decDividir",
        OpBin::Resto => "decResto",
        _ => "decSomar",
    }
}

pub fn metodo_grande(op: OpBin) -> &'static str {
    match op {
        OpBin::Sub => "subtract",
        OpBin::Mul => "multiply",
        OpBin::Div | OpBin::DivInt => "divide",
        OpBin::Resto => "remainder",
        _ => "add",
    }
}

/// Uma expressão que pode ser calculada de novo, ou não ser calculada, sem mudar
/// nada: literais, nomes e campos.
pub fn sem_efeito(e: &Expr) -> bool {
    match &e.tipo {
        ExprK::Inteiro(_)
        | ExprK::Real(_)
        | ExprK::Texto(_)
        | ExprK::Caractere(_)
        | ExprK::Grande(_)
        | ExprK::Logico(_)
        | ExprK::Nulo
        | ExprK::Nome(_) => true,
        ExprK::Membro { objeto, .. } => sem_efeito(objeto),
        ExprK::Unaria(_, x) => sem_efeito(x),
        _ => false,
    }
}

/// Os códigos que o apoio do Java reconhece num erro pego (`codigoDoErro`).
const CODIGOS_DE_ERRO_JAVA: &[&str] = &[
    "E3001", "E3002", "E3003", "E3004", "E3006", "E3007", "E3008", "E3010", "E3011", "E3012",
    "E3020", "E3040", "E3060",
];

/// As classes de erro do apoio do Java.
const CLASSES_DE_ERRO_JAVA: &[&str] = &[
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

/// Os métodos que a própria classe declara, na ordem da máquina: os de
/// instância (com o construtor) e depois os estáticos.
fn metodos_da_classe(c: &Classe, interno: impl Fn(Id) -> Option<String>) -> Vec<String> {
    let mut inst = Vec::new();
    let mut est = Vec::new();
    for mb in &c.membros {
        let MembroK::Metodo {
            tipo,
            funcao,
            sem_corpo,
        } = &mb.k
        else {
            continue;
        };
        if *sem_corpo || matches!(tipo, TipoMetodo::Obter | TipoMetodo::Definir) {
            continue;
        }
        let nome = interno(funcao.id).unwrap_or_else(|| {
            funcao
                .nome
                .as_ref()
                .map(|d| d.nome.clone())
                .unwrap_or_else(|| "metodo".into())
        });
        if mb.estatico {
            est.push(nome);
        } else {
            inst.push(nome);
        }
    }
    inst.extend(est);
    inst
}
