//! Expressões. `ex` devolve o texto e a precedência; `exp` põe parênteses
//! quando a precedência é menor que a pedida.

use super::{embutida, escrito_real, Emissor, SEM_TRADUCAO};
use crate::comum::{literal_real, literal_texto};
use gandr_semantica::{Conversao, FonteArg, Ref, Tipo, METODOS, NATIVAS};
use gandr_sintaxe::ast::*;

pub const P_LAMBDA: u8 = 1;
pub const P_TERN: u8 = 2;
pub const P_OU: u8 = 3;
pub const P_E: u8 = 4;
pub const P_NAO: u8 = 5;
pub const P_CMP: u8 = 6;
pub const P_BOR: u8 = 7;
pub const P_BXOR: u8 = 8;
pub const P_BAND: u8 = 9;
pub const P_DESL: u8 = 10;
pub const P_SOMA: u8 = 11;
pub const P_MUL: u8 = 12;
pub const P_UN: u8 = 13;
pub const P_POT: u8 = 14;
pub const P_PRIM: u8 = 16;

impl Emissor<'_> {
    /// A expressão inteira (sem parênteses por fora).
    pub fn e(&mut self, e: &Expr) -> String {
        self.ex(e).0
    }

    /// A expressão com parênteses se a precedência dela for menor que `min`.
    pub fn exp(&mut self, e: &Expr, min: u8) -> String {
        let (s, p) = self.ex(e);
        if p < min {
            format!("({s})")
        } else {
            s
        }
    }

    /// A expressão como número real do JavaScript (`Number(...)` nos inteiros).
    pub fn num(&mut self, e: &Expr) -> String {
        if !self.py && self.eh_inteiro(e) {
            if let ExprK::Inteiro(n) = e.tipo {
                return n.to_string();
            }
            let s = self.e(e);
            return format!("Number({s})");
        }
        self.exp(e, P_UN)
    }

    pub fn ex(&mut self, e: &Expr) -> (String, u8) {
        if let Some(t) = self.lugares.get(&e.id) {
            return (t.clone(), P_PRIM);
        }
        let (s, p) = self.ex_com_real(e);
        match self.a.faixas_valor.get(&e.id).copied() {
            Some(f) => (self.com_faixa(f, s), P_PRIM),
            None => (s, p),
        }
    }

    /// `gandr.confere_faixa("byte", v)`: o apoio confere a faixa do tipo com
    /// tamanho antes de guardar, como a máquina do Gandr (erro E3026).
    pub fn com_faixa(&self, f: gandr_diagnosticos::numeros::Faixa, s: String) -> String {
        let nome = f.largura.nome();
        if f.profundidade == 0 {
            format!("gandr.confere_faixa(\"{nome}\", {s})")
        } else {
            format!("gandr.confere_faixa(\"{nome}\", {s}, {})", f.profundidade)
        }
    }

    fn ex_com_real(&mut self, e: &Expr) -> (String, u8) {
        let (s, p) = self.ex_cru(e);
        let t = self.tipo(e);
        if let Some((c, para)) = self.a.conversoes.get(&e.id) {
            let quais = match self.a.refs.get(&e.id) {
                // as funções da biblioteca já recebem os dois números
                Some(Ref::Nativa(_)) => return (s, p),
                // sem tipo, a chamada pode passar mais ou menos argumentos
                Some(Ref::Global(g)) if para.eh_aberto() => self.argumentos_reais(*g),
                _ => None,
            };
            return match quais {
                Some(quais) => (format!("gandr.com_reais({s}, {quais})"), P_PRIM),
                None => self.converter(c, s, p, &t),
            };
        }
        if !self.a.para_real.contains(&e.id) {
            return (s, p);
        }
        match (&e.tipo, &t) {
            (ExprK::Inteiro(n), _) => (literal_real(*n as f64, self.py), P_PRIM),
            // um método `real` só devolve inteiro quando uma classe o
            // escreve assim; `somar` trata o vetor vazio sozinho
            (ExprK::Chamada { funcao, .. }, Tipo::Real) => match &funcao.tipo {
                ExprK::Membro { nome, .. } if self.alargados.contains(nome.as_str()) => {
                    self.converter(&Conversao::Real, s, p, &Tipo::Qualquer)
                }
                _ => (s, p),
            },
            _ => self.converter(&Conversao::Real, s, p, &t),
        }
    }

    /// As posições dos parâmetros `real` de uma função com valor padrão ou
    /// parâmetro variádico (e a partir de qual o resto é real).
    fn argumentos_reais(&self, global: u32) -> Option<String> {
        let f = self.funcoes_globais.get(&global)?;
        let variadico = f.params.iter().position(|p| p.variadico);
        if variadico.is_none() && f.params.iter().all(|p| p.padrao.is_none()) {
            return None;
        }
        let quais: Vec<String> = (0..f.params.len())
            .filter(|i| escrito_real(&f.params[*i].tipo))
            .map(|i| i.to_string())
            .collect();
        let resto = variadico.filter(|i| match &f.params[*i].tipo {
            Some(TipoAst::Vetor(t, _)) => escrito_real(&Some((**t).clone())),
            t => escrito_real(t),
        });
        Some(match resto {
            Some(i) => format!("[{}], {i}", quais.join(", ")),
            None => format!("[{}]", quais.join(", ")),
        })
    }

    /// O código `s`, de um valor do tipo `de`, com a conversão que o lugar
    /// para onde ele vai pede.
    fn converter(&self, c: &Conversao, s: String, p: u8, de: &Tipo) -> (String, u8) {
        let inteiro = matches!(de, Tipo::Inteiro | Tipo::Grande);
        match c {
            Conversao::Real if inteiro && self.py => (format!("float({s})"), P_PRIM),
            Conversao::Real if inteiro => (format!("Number({s})"), P_PRIM),
            Conversao::Real => (format!("gandr.como_real({s})"), P_PRIM),
            // o inteiro das duas linguagens já não tem limite, e o decimal
            // não tem tradução
            Conversao::Grande | Conversao::Decimal => (s, p),
            Conversao::Opcional(c) => {
                let dentro = match de {
                    Tipo::Opcional(t) => t,
                    t => t,
                };
                self.com_nome("v", s, |n| {
                    let (x, _) = self.converter(c, n.to_string(), P_PRIM, dentro);
                    if self.py {
                        format!("None if {n} is None else {x}")
                    } else {
                        format!("{n} === null ? null : {x}")
                    }
                })
            }
            Conversao::Tupla(itens) => self.com_nome("t", s, |n| {
                let v: Vec<String> = itens
                    .iter()
                    .enumerate()
                    .map(|(i, c)| {
                        let x = format!("{n}[{i}]");
                        let t = match de {
                            Tipo::Tupla(ts) => ts.get(i).cloned().unwrap_or(Tipo::Qualquer),
                            _ => Tipo::Qualquer,
                        };
                        match c {
                            Some(c) => self.converter(c, x, P_PRIM, &t).0,
                            None => x,
                        }
                    })
                    .collect();
                if !self.py {
                    format!("gandr.tup({})", v.join(", "))
                } else if v.len() == 1 {
                    format!("({},)", v[0])
                } else {
                    format!("({})", v.join(", "))
                }
            }),
            Conversao::Funcao(params, retorno) => self.com_nome("f", s, |n| {
                let nomes: Vec<String> = match params.len() {
                    k @ 0..=3 => ["x", "y", "z"][..k]
                        .iter()
                        .map(|x| {
                            if *x == n {
                                format!("_{x}")
                            } else {
                                x.to_string()
                            }
                        })
                        .collect(),
                    k => (1..=k).map(|i| format!("x{i}")).collect(),
                };
                let args: Vec<String> = nomes
                    .iter()
                    .zip(params)
                    .map(|(x, c)| match c {
                        Some(c) => self.converter(c, x.clone(), P_PRIM, &Tipo::Qualquer).0,
                        None => x.clone(),
                    })
                    .collect();
                let chamada = format!("{n}({})", args.join(", "));
                let corpo = match (retorno, de) {
                    (Some(c), Tipo::Funcao(_, r)) => self.converter(c, chamada, P_PRIM, r).0,
                    (Some(c), _) => self.converter(c, chamada, P_PRIM, &Tipo::Qualquer).0,
                    (None, _) => chamada,
                };
                if !self.py {
                    format!("({}) => {corpo}", nomes.join(", "))
                } else if nomes.is_empty() {
                    format!("lambda: {corpo}")
                } else {
                    format!("lambda {}: {corpo}", nomes.join(", "))
                }
            }),
        }
    }

    /// O valor que vai para `objeto.nome`. Num objeto de tipo desconhecido, o
    /// inteiro vira real quando todas as classes declaram o campo `real`.
    pub fn valor_do_campo(&mut self, objeto: &Expr, nome: &str, valor: &Expr) -> String {
        let (s, p) = self.ex(valor);
        let t = self.tipo(valor);
        let sem_marca = !self.a.para_real.contains(&valor.id);
        if !self.tipo(objeto).eh_aberto() || !matches!(t, Tipo::Inteiro | Tipo::Qualquer) {
            return s;
        }
        let mut campos = self
            .classes
            .values()
            .flat_map(|c| &c.classe.membros)
            .filter_map(|m| match &m.k {
                MembroK::Campo { decl, tipo, .. } if decl.nome == nome => Some(escrito_real(tipo)),
                MembroK::Metodo {
                    tipo: TipoMetodo::Definir,
                    funcao,
                    ..
                } if m.nome() == nome => {
                    Some(funcao.params.last().is_some_and(|p| escrito_real(&p.tipo)))
                }
                _ => None,
            });
        if sem_marca && campos.next() == Some(true) && campos.all(|r| r) {
            return match valor.tipo {
                ExprK::Inteiro(n) => literal_real(n as f64, self.py),
                _ => self.converter(&Conversao::Real, s, p, &t).0,
            };
        }
        s
    }

    /// `corpo` com o valor `s` num nome: o próprio `s`, quando ele é um nome,
    /// ou o parâmetro de uma função chamada na hora, para `s` rodar uma vez só.
    fn com_nome(&self, nome: &str, s: String, corpo: impl Fn(&str) -> String) -> (String, u8) {
        let simples = s
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '$' | '.'));
        if simples {
            let c = corpo(&s);
            let fechado = c.starts_with("gandr.") || c.starts_with("(") && c.ends_with(')');
            return (c, if fechado { P_PRIM } else { P_LAMBDA });
        }
        let c = corpo(nome);
        if self.py {
            (format!("(lambda {nome}: {c})({s})"), P_PRIM)
        } else {
            (format!("(({nome}) => {c})({s})"), P_PRIM)
        }
    }

    fn ex_cru(&mut self, e: &Expr) -> (String, u8) {
        let py = self.py;
        match &e.tipo {
            ExprK::Inteiro(n) => {
                let s = if py { n.to_string() } else { format!("{n}n") };
                (s, if *n < 0 { P_UN } else { P_PRIM })
            }
            ExprK::Real(x) => {
                let s = literal_real(*x, py);
                let p = if s.starts_with('-') { P_UN } else { P_PRIM };
                (s, p)
            }
            ExprK::Grande(d) => {
                let s = if py { d.to_string() } else { format!("{d}n") };
                (s, P_PRIM)
            }
            ExprK::Texto(t) => (literal_texto(t), P_PRIM),
            ExprK::Caractere(c) => (self.caractere(*c), P_PRIM),
            ExprK::Logico(b) => {
                let s = match (py, b) {
                    (true, true) => "True",
                    (true, false) => "False",
                    (false, true) => "true",
                    (false, false) => "false",
                };
                (s.into(), P_PRIM)
            }
            ExprK::Nulo => (self.nulo().into(), P_PRIM),
            ExprK::Regex { padrao, opcoes } => (
                format!(
                    "gandr.regex({}, {})",
                    literal_texto(padrao),
                    literal_texto(opcoes)
                ),
                P_PRIM,
            ),
            ExprK::Interpolacao(partes) => (self.interpolacao(partes), P_PRIM),
            ExprK::Nome(n) => (self.nome_uso(e, n), P_PRIM),
            ExprK::Vetor(itens) => {
                let v: Vec<String> = itens.iter().map(|x| self.e(x)).collect();
                (format!("[{}]", v.join(", ")), P_PRIM)
            }
            ExprK::Dicionario(pares) => {
                let v: Vec<(String, String)> =
                    pares.iter().map(|(k, x)| (self.e(k), self.e(x))).collect();
                if py {
                    let v: Vec<String> = v.iter().map(|(k, x)| format!("{k}: {x}")).collect();
                    (format!("{{{}}}", v.join(", ")), P_PRIM)
                } else if v.is_empty() {
                    ("gandr.dicionario()".into(), P_PRIM)
                } else {
                    let v: Vec<String> = v.iter().map(|(k, x)| format!("[{k}, {x}]")).collect();
                    (format!("gandr.dicionario([{}])", v.join(", ")), P_PRIM)
                }
            }
            ExprK::Tupla(itens) => {
                let v: Vec<String> = itens.iter().map(|x| self.e(x)).collect();
                if py {
                    if v.len() == 1 {
                        (format!("({},)", v[0]), P_PRIM)
                    } else {
                        (format!("({})", v.join(", ")), P_PRIM)
                    }
                } else {
                    (format!("gandr.tup({})", v.join(", ")), P_PRIM)
                }
            }
            ExprK::Conjunto(itens) => {
                let v: Vec<String> = itens.iter().map(|x| self.e(x)).collect();
                (format!("gandr.conjunto([{}])", v.join(", ")), P_PRIM)
            }
            ExprK::Unaria(op, x) => self.unaria(*op, x),
            ExprK::Binaria(op, a, b) => {
                if py {
                    self.binaria_py(*op, a, b)
                } else {
                    let t = self.tipo(e);
                    let s = self.binaria_js(*op, a, b, &t);
                    (s, P_SOMA.min(prec_bin(*op)))
                }
            }
            ExprK::Comparacao(primeiro, resto) => self.comparacao(primeiro, resto),
            ExprK::Logica(op, a, b) => {
                let (o, p) = match (op, py) {
                    (OpLogico::E, true) => ("and", P_E),
                    (OpLogico::Ou, true) => ("or", P_OU),
                    (OpLogico::E, false) => ("&&", P_E),
                    (OpLogico::Ou, false) => ("||", P_OU),
                };
                let sa = self.exp(a, p);
                let sb = self.exp(b, p + 1);
                (format!("{sa} {o} {sb}"), p)
            }
            ExprK::Ternario(c, a, b) => {
                if py {
                    let sa = self.exp(a, P_OU);
                    let sc = self.exp(c, P_OU);
                    let sb = self.exp(b, P_TERN);
                    (format!("{sa} if {sc} else {sb}"), P_TERN)
                } else {
                    let sc = self.exp(c, P_OU);
                    let sa = self.exp(a, P_TERN);
                    let sb = self.exp(b, P_TERN);
                    (format!("{sc} ? {sa} : {sb}"), P_TERN)
                }
            }
            ExprK::Coalescencia(a, b) => {
                if py {
                    let sb = self.exp(b, P_TERN);
                    if crate::comum::eh_simples(a) {
                        let sa = self.e(a);
                        (format!("{sa} if {sa} is not None else {sb}"), P_TERN)
                    } else {
                        let t = self.novo_temp("v");
                        let sa = self.e(a);
                        (
                            format!("{t} if ({t} := {sa}) is not None else {sb}"),
                            P_TERN,
                        )
                    }
                } else {
                    let sa = self.exp(a, P_CMP);
                    let sb = self.exp(b, P_CMP);
                    (format!("{sa} ?? {sb}"), P_OU)
                }
            }
            ExprK::Chamada { funcao, args } => self.chamada(e, funcao, args),
            ExprK::Membro { objeto, nome, .. } => self.membro(e, objeto, nome),
            ExprK::Indice(obj, i) => self.indice(obj, i),
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => {
                let o = self.exp(objeto, P_PRIM);
                let f = |x: &Option<Box<Expr>>, s: &mut Self| match x {
                    Some(x) => s.e(x),
                    None => String::new(),
                };
                let a = f(inicio, self);
                let b = f(fim, self);
                let c = f(passo, self);
                if py {
                    if c.is_empty() {
                        (format!("{o}[{a}:{b}]"), P_PRIM)
                    } else {
                        (format!("{o}[{a}:{b}:{c}]"), P_PRIM)
                    }
                } else {
                    let n = |s: String| if s.is_empty() { "null".to_string() } else { s };
                    (
                        format!("gandr.fatia({o}, {}, {}, {})", n(a), n(b), n(c)),
                        P_PRIM,
                    )
                }
            }
            ExprK::CampoTupla(t, i) => {
                let o = self.exp(t, P_PRIM);
                (format!("{o}[{i}]"), P_PRIM)
            }
            ExprK::Desembrulhar(x) => {
                let s = self.e(x);
                (format!("gandr.desembrulhar({s})"), P_PRIM)
            }
            ExprK::Seguro { objeto, corpo } => self.seguro(objeto, corpo),
            ExprK::Alvo => (
                self.alvos.last().cloned().unwrap_or_else(|| "_".into()),
                P_PRIM,
            ),
            ExprK::Lambda(f) => self.lambda(f),
            ExprK::TipoDe(x) => {
                let s = self.e(x);
                // o inteiro sem limite e o decimal têm a mesma forma do inteiro e do real
                match self.tipo(x) {
                    Tipo::Grande => (format!("gandr.tipo_de({s}, \"inteiroGrande\")"), P_PRIM),
                    Tipo::Decimal => (format!("gandr.tipo_de({s}, \"decimal\")"), P_PRIM),
                    _ => (format!("gandr.tipo_de({s})"), P_PRIM),
                }
            }
            ExprK::Intervalo {
                inicio,
                fim,
                inclusivo,
                passo,
            } => {
                let a = self.e(inicio);
                let b = self.e(fim);
                let inc = if *inclusivo {
                    self.verdadeiro()
                } else if py {
                    "False"
                } else {
                    "false"
                };
                let p = match passo {
                    Some(p) => format!(", {}", self.e(p)),
                    None => String::new(),
                };
                let novo = if py { "" } else { "new " };
                (format!("{novo}gandr.Intervalo({a}, {b}, {inc}{p})"), P_PRIM)
            }
            ExprK::Compreensao(c) => (self.compreensao(c), P_PRIM),
            ExprK::Laco { laco, senao } => (self.laco_expr(e, laco, senao.as_deref()), P_PRIM),
            ExprK::Novo { classe, args, .. } => {
                let nome = self.nome_classe_uso(classe);
                let a = self.argumentos(e.id, args, false);
                if py {
                    (format!("{nome}({})", a.join(", ")), P_PRIM)
                } else {
                    (format!("new {nome}({})", a.join(", ")), P_PRIM)
                }
            }
            ExprK::Super { nome, .. } => {
                let m = self.nome_metodo(nome);
                if py {
                    (format!("super().{m}"), P_PRIM)
                } else {
                    (format!("super.{m}"), P_PRIM)
                }
            }
            ExprK::ImportarDinamico(_) => {
                let c = self.sem_traducao(
                    "importar(...)",
                    "carrega um módulo do Gandr pelo nome durante a execução",
                    e.span,
                );
                (format!("gandr.sem_traducao({})", literal_texto(&c)), P_PRIM)
            }
            ExprK::Eh {
                valor,
                tipo,
                negado,
            } => {
                let t = self.teste_tipo_expr(e, valor, tipo);
                if *negado {
                    if py {
                        (format!("not {t}"), P_NAO)
                    } else {
                        (format!("!{t}"), P_UN)
                    }
                } else {
                    (t, P_PRIM)
                }
            }
            // a tradução roda a tarefa na hora, num núcleo só: o resultado
            // é o mesmo, porque a tarefa trabalha sobre cópias
            ExprK::Tarefa(c) => {
                let s = self.e(c);
                if py {
                    (format!("gandr.tarefa(lambda: {s})"), P_PRIM)
                } else {
                    (format!("gandr.tarefa(() => {s})"), P_PRIM)
                }
            }
            ExprK::Aguardar(t) => {
                let s = self.e(t);
                (format!("gandr.aguardar({s})"), P_PRIM)
            }
            ExprK::Invalida => (self.nulo().into(), P_PRIM),
        }
    }

    pub fn caractere(&self, c: char) -> String {
        let l = literal_texto(&c.to_string());
        if self.py {
            format!("gandr.Caractere({l})")
        } else {
            format!("gandr.car({l})")
        }
    }

    // ----- nomes -----------------------------------------------------------------------

    /// Nome usado numa expressão, conforme o que o verificador achou.
    fn nome_uso(&mut self, e: &Expr, n: &str) -> String {
        if let Some((_, var)) = self.a.variantes_nome.get(&e.id).cloned() {
            let en = self.enum_da_variante(&var);
            return format!("{en}.{}", self.atributo(&var));
        }
        match self.a.refs.get(&e.id).copied() {
            Some(Ref::Local(d)) => self
                .n
                .de(d)
                .map(str::to_string)
                .unwrap_or_else(|| crate::comum::seguro(n, self.py)),
            Some(Ref::Global(g)) => match self.n.global_decl.get(&g).and_then(|d| self.n.de(*d)) {
                Some(s) => s.to_string(),
                None => {
                    if embutida(n) {
                        format!("gandr.{n}")
                    } else {
                        self.nome_global_texto(n)
                    }
                }
            },
            Some(Ref::Nativa(i)) => self.nativa_valor(i, e.span),
            None => {
                if embutida(n) {
                    format!("gandr.{n}")
                } else {
                    self.nome_global_texto(n)
                }
            }
        }
    }

    /// Enumeração a que pertence uma variante (pelo nome dela).
    pub fn enum_da_variante(&self, var: &str) -> String {
        match self.variantes.get(var).and_then(|v| v.first()) {
            Some(en) => self.nome_classe_uso(en),
            None => "_".into(),
        }
    }

    /// Nome de uma classe pelo texto escrito.
    pub fn nome_classe_uso(&self, nome: &str) -> String {
        let base = nome.split('<').next().unwrap_or(nome).trim();
        self.nome_classe(base)
    }

    /// Uma função da biblioteca usada como valor ou chamada.
    fn nativa_valor(&mut self, i: u32, span: gandr_diagnosticos::Span) -> String {
        let nome = NATIVAS[i as usize].nome;
        if let Some(v) = self.limite_de_tipo(nome) {
            return v;
        }
        if gandr_diagnosticos::numeros::Largura::do_nome(nome).is_some() {
            // `byte(x)` como valor: uma função que converte e confere
            return if self.py {
                format!("(lambda v: gandr.com_tamanho(\"{nome}\", v))")
            } else {
                format!("((v) => gandr.com_tamanho(\"{nome}\", v))")
            };
        }
        if let Some((_, motivo)) = SEM_TRADUCAO.iter().find(|(n, _)| *n == nome) {
            let c = self.sem_traducao(nome, motivo, span);
            return format!("gandr.sem_traducao({})", literal_texto(&c));
        }
        if nome.starts_with("testes.") || nome.starts_with("teste.") || nome.starts_with("afirmar.")
        {
            let c = self.sem_traducao(
                nome,
                "faz parte do executor de testes do Gandr (`gandr testar`)",
                span,
            );
            return format!("gandr.sem_traducao({})", literal_texto(&c));
        }
        if !crate::biblioteca::implementada(nome) {
            let alvo = if self.py { "Python" } else { "JavaScript" };
            self.erro(
                "E4002",
                format!("a função `{nome}` ainda não tem tradução para {alvo}"),
                span,
                "sem equivalente no apoio",
            );
        }
        format!("gandr.{nome}")
    }

    /// Nome de um método no alvo (operadores viram os métodos especiais).
    /// Nome traduzido de um método: o das versões extras de uma sobrecarga
    /// vira `area_real`, porque Python e JavaScript não têm sobrecarga.
    pub fn nome_metodo_de(&self, f: &Funcao, nome: &str) -> String {
        match self.a.metodos_internos.get(&f.id) {
            Some(interno) => self.atributo(&nome_de_versao(interno)),
            None => self.nome_metodo(nome),
        }
    }

    pub fn nome_metodo(&self, nome: &str) -> String {
        if nome == "construtor" {
            return if self.py {
                "__init__".into()
            } else {
                "construtor".into()
            };
        }
        if let Some(op) = nome.strip_prefix("operador ") {
            return metodo_operador(op, self.py).to_string();
        }
        self.atributo(nome)
    }

    // ----- interpolação ----------------------------------------------------------------

    fn interpolacao(&mut self, partes: &[ParteInterp]) -> String {
        let mut pedacos: Vec<(bool, String)> = Vec::new();
        // pedaços que o f-string converte sozinho, mas a concatenação não
        let mut crus: Vec<usize> = Vec::new();
        for p in partes {
            match p {
                ParteInterp::Texto(t) => pedacos.push((false, t.clone())),
                ParteInterp::Expr { expr, casas } => {
                    let s = match casas {
                        Some(c) => {
                            let x = self.e(expr);
                            format!("gandr.casas({x}, {c})")
                        }
                        None => {
                            if self.eh_texto(expr) {
                                self.e(expr)
                            } else if self.py
                                && matches!(self.tipo(expr), Tipo::Inteiro | Tipo::Caractere)
                                && !self.a.para_real.contains(&expr.id)
                            {
                                crus.push(pedacos.len());
                                self.e(expr)
                            } else {
                                let x = self.e(expr);
                                format!("gandr.texto({x})")
                            }
                        }
                    };
                    pedacos.push((true, s));
                }
            }
        }
        if self.py {
            let fstring_ok = pedacos
                .iter()
                .filter(|(e, _)| *e)
                .all(|(_, s)| !s.contains(['"', '\\', '{', '}', '\n', '\'']));
            if fstring_ok {
                let mut r = String::from("f\"");
                for (eh_expr, s) in &pedacos {
                    if *eh_expr {
                        r.push('{');
                        r.push_str(s);
                        r.push('}');
                    } else {
                        let l = literal_texto(s);
                        let l = &l[1..l.len() - 1];
                        r.push_str(&l.replace('{', "{{").replace('}', "}}"));
                    }
                }
                r.push('"');
                return r;
            }
            let v: Vec<String> = pedacos
                .iter()
                .enumerate()
                .map(|(k, (eh, s))| {
                    if crus.contains(&k) {
                        format!("gandr.texto({s})")
                    } else if *eh {
                        format!("({s})")
                    } else {
                        literal_texto(s)
                    }
                })
                .collect();
            return format!("({})", v.join(" + "));
        }
        let mut r = String::from("`");
        for (eh_expr, s) in &pedacos {
            if *eh_expr {
                r.push_str("${");
                r.push_str(s);
                r.push('}');
            } else {
                for c in s.chars() {
                    match c {
                        '`' => r.push_str("\\`"),
                        '\\' => r.push_str("\\\\"),
                        '$' => r.push_str("\\$"),
                        '\r' => r.push_str("\\r"),
                        '\u{2028}' => r.push_str("\\u2028"),
                        '\u{2029}' => r.push_str("\\u2029"),
                        c => r.push(c),
                    }
                }
            }
        }
        r.push('`');
        r
    }

    // ----- operadores ------------------------------------------------------------------

    fn unaria(&mut self, op: OpUn, x: &Expr) -> (String, u8) {
        if let Some(c) = self.classe_de(x) {
            if op == OpUn::Neg && self.classe_tem_operador(&c, "operador neg") && !self.py {
                let s = self.exp(x, P_PRIM);
                return (format!("{s}.$neg()"), P_PRIM);
            }
        }
        match op {
            OpUn::Neg => {
                if !self.py && !self.eh_numero(x) && !matches!(self.tipo(x), Tipo::Real) {
                    let s = self.e(x);
                    return (format!("gandr.neg({s})"), P_PRIM);
                }
                let s = self.exp(x, P_UN);
                (format!("-{s}"), P_UN)
            }
            OpUn::Pos => {
                if self.py {
                    let s = self.exp(x, P_UN);
                    (format!("+{s}"), P_UN)
                } else {
                    self.ex(x)
                }
            }
            OpUn::Nao => {
                if self.py {
                    let s = self.exp(x, P_NAO);
                    (format!("not {s}"), P_NAO)
                } else {
                    let s = self.exp(x, P_UN);
                    (format!("!{s}"), P_UN)
                }
            }
            OpUn::BitNao => {
                let s = self.exp(x, P_UN);
                (format!("~{s}"), P_UN)
            }
        }
    }

    pub fn binaria_py(&mut self, op: OpBin, a: &Expr, b: &Expr) -> (String, u8) {
        let p = prec_bin(op);
        // `/` como em C# e Java: entre dois inteiros é a divisão inteira;
        // com um real conhecido é a divisão comum do Python; sem saber, o apoio decide
        let op = if op == OpBin::Div && self.eh_inteiro(a) && self.eh_inteiro(b) {
            OpBin::DivInt
        } else {
            op
        };
        if op == OpBin::Div && !(self.eh_real(a) || self.eh_real(b)) && self.classe_de(a).is_none()
        {
            let sa = self.e(a);
            let sb = self.e(b);
            return (format!("gandr.div({sa}, {sb})"), P_PRIM);
        }
        match op {
            OpBin::DeslEsq | OpBin::DeslDir if !casas_certas(b) && self.classe_de(a).is_none() => {
                let sa = self.e(a);
                let sb = self.e(b);
                (format!("gandr.{}({sa}, {sb})", funcao_desl(op)), P_PRIM)
            }
            OpBin::DivInt | OpBin::Resto => {
                let tem_classe = self.classe_de(a).is_some_and(|c| {
                    self.classe_tem_operador(&c, &format!("operador {}", op.simbolo()))
                });
                if tem_classe {
                    let sa = self.exp(a, p);
                    let sb = self.exp(b, p + 1);
                    let o = if op == OpBin::DivInt { "//" } else { "%" };
                    return (format!("{sa} {o} {sb}"), p);
                }
                let sa = self.e(a);
                let sb = self.e(b);
                let f = if op == OpBin::DivInt {
                    "divint"
                } else {
                    "resto"
                };
                (format!("gandr.{f}({sa}, {sb})"), P_PRIM)
            }
            // expoente negativo entre inteiros é erro, e entre reais não há exceção
            OpBin::Pot if !expoente_simples(b) && self.classe_de(a).is_none() => {
                let sa = self.e(a);
                let sb = self.e(b);
                (format!("gandr.pot({sa}, {sb})"), P_PRIM)
            }
            OpBin::Pot => {
                let sa = self.exp(a, P_PRIM);
                let sb = self.exp(b, P_UN);
                (format!("{sa} ** {sb}"), P_POT)
            }
            _ => {
                let sa = self.exp(a, p);
                let sb = self.exp(b, p + 1);
                (format!("{sa} {} {sb}", op_simbolo_py(op)), p)
            }
        }
    }

    /// Operação binária no JavaScript, escolhida pelos tipos dos dois lados.
    pub fn binaria_js(&mut self, op: OpBin, a: &Expr, b: &Expr, t: &Tipo) -> String {
        let p = prec_bin(op);
        // operador redefinido numa classe
        if let Some(c) = self.classe_de(a) {
            let nome = format!("operador {}", op.simbolo());
            if self.classe_tem_operador(&c, &nome) {
                let sa = self.exp(a, P_PRIM);
                let sb = if self.operador_quer_real(&c, &nome) {
                    self.num(b)
                } else {
                    self.e(b)
                };
                return format!("{sa}.{}({sb})", metodo_operador(op.simbolo(), false));
            }
        }
        let (ta, tb) = (self.tipo(a), self.tipo(b));
        let ia = self.eh_inteiro(a);
        let ib = self.eh_inteiro(b);
        let ra = self.eh_real(a);
        let rb = self.eh_real(b);
        let texto = matches!(t, Tipo::Texto);
        if op == OpBin::Soma && texto && self.eh_texto(a) && self.eh_texto(b) {
            return format!("{} + {}", self.exp(a, P_SOMA), self.exp(b, P_SOMA + 1));
        }
        if op == OpBin::Soma && matches!(ta, Tipo::Vetor(_)) && matches!(tb, Tipo::Vetor(_)) {
            let sa = self.e(a);
            let sb = self.e(b);
            return format!("[...{sa}, ...{sb}]");
        }
        let o = super::instr::op_js(op);
        if ia && ib && matches!(t, Tipo::Inteiro | Tipo::Grande) {
            // BigInt: `/` já trunca como `\` e `%` segue o sinal como o Gandr
            if op == OpBin::Pot {
                let sa = self.exp(a, P_PRIM);
                let sb = self.exp(b, P_PRIM);
                return format!("{sa} ** {sb}");
            }
            if matches!(op, OpBin::DeslEsq | OpBin::DeslDir) && !casas_certas(b) {
                let sa = self.e(a);
                let sb = self.e(b);
                return format!("gandr.{}({sa}, {sb})", funcao_desl(op));
            }
            let sa = self.exp(a, p);
            let sb = self.exp(b, p + 1);
            return format!("{sa} {o} {sb}");
        }
        let numericos = (ia || ra) && (ib || rb);
        if numericos {
            let divisor_seguro = divisor_certo(b);
            if op == OpBin::DivInt {
                let sa = self.num(a);
                let sb = self.num(b);
                if divisor_seguro {
                    return format!("Math.trunc({sa} / {sb})");
                }
                return format!("gandr.divint({sa}, {sb})");
            }
            if matches!(op, OpBin::Div | OpBin::Resto) && !divisor_seguro {
                let sa = self.num(a);
                let sb = self.num(b);
                let f = if op == OpBin::Div { "div" } else { "resto" };
                return format!("gandr.{f}({sa}, {sb})");
            }
            if op == OpBin::Pot {
                let sa = self.num_prec(a, P_PRIM);
                let sb = self.num_prec(b, P_PRIM);
                return format!("{sa} ** {sb}");
            }
            let sa = self.num_prec(a, p);
            let sb = self.num_prec(b, p + 1);
            return format!("{sa} {o} {sb}");
        }
        // tipos desconhecidos (genéricos): a função do apoio decide na execução
        let sa = self.e(a);
        let sb = self.e(b);
        let f = match op {
            OpBin::Soma => "soma",
            OpBin::Sub => "sub",
            OpBin::Mul => "mul",
            OpBin::Div => "div",
            OpBin::DivInt => "divint",
            OpBin::Resto => "resto",
            OpBin::Pot => "pot",
            OpBin::DeslEsq | OpBin::DeslDir => funcao_desl(op),
            OpBin::BitE | OpBin::BitOu | OpBin::BitXou if !(ia && ib) => {
                return format!("gandr.bits(\"{o}\", {sa}, {sb})");
            }
            _ => {
                let sa2 = format!("({sa})");
                let sb2 = format!("({sb})");
                return format!("{sa2} {o} {sb2}");
            }
        };
        format!("gandr.{f}({sa}, {sb})")
    }

    /// Número real do JavaScript com parênteses quando precisa.
    fn num_prec(&mut self, e: &Expr, min: u8) -> String {
        if self.eh_inteiro(e) && !self.a.para_real.contains(&e.id) {
            self.num(e)
        } else {
            self.exp(e, min)
        }
    }

    fn comparacao(
        &mut self,
        primeiro: &Expr,
        resto: &[(OpCmp, Expr, gandr_diagnosticos::Span)],
    ) -> (String, u8) {
        if self.py {
            if let [(op @ (OpCmp::Igual | OpCmp::Diferente), x, _)] = resto {
                // coleções de `qualquer` podem conter a si mesmas: o `==` do
                // Python não termina nesse caso
                if !x_eh_nulo(primeiro)
                    && !x_eh_nulo(x)
                    && (tem_colecao_qualquer(&self.tipo(primeiro))
                        || tem_colecao_qualquer(&self.tipo(x)))
                {
                    let sa = self.e(primeiro);
                    let sb = self.e(x);
                    if *op == OpCmp::Diferente {
                        return (format!("not gandr.igual({sa}, {sb})"), P_NAO);
                    }
                    return (format!("gandr.igual({sa}, {sb})"), P_PRIM);
                }
            }
            let mut s = self.cmp_operando_py(primeiro, resto.first().map(|r| r.0));
            for (op, x, _) in resto {
                let sx = self.cmp_operando_py(x, Some(*op));
                let o = match op {
                    OpCmp::Igual => "==",
                    OpCmp::Diferente => "!=",
                    OpCmp::Menor => "<",
                    OpCmp::MenorIgual => "<=",
                    OpCmp::Maior => ">",
                    OpCmp::MaiorIgual => ">=",
                    OpCmp::Em => "in",
                    OpCmp::NaoEm => "not in",
                    OpCmp::Contem | OpCmp::NaoContem => "",
                };
                if o.is_empty() {
                    // `a contém b` vira `b in a` (só aparece sozinho)
                    let neg = if *op == OpCmp::NaoContem {
                        "not in"
                    } else {
                        "in"
                    };
                    s = format!("{sx} {neg} {s}");
                } else if matches!(op, OpCmp::Igual | OpCmp::Diferente) && x_eh_nulo(x) {
                    let o = if *op == OpCmp::Igual { "is" } else { "is not" };
                    s = format!("{s} {o} None");
                } else {
                    s = format!("{s} {o} {sx}");
                }
            }
            return (s, P_CMP);
        }
        // JavaScript: cada par vira uma comparação, ligadas por &&
        let mut partes = Vec::new();
        let mut esq = primeiro;
        for (op, dir, _) in resto {
            partes.push(self.cmp_js(*op, esq, dir));
            esq = dir;
        }
        if partes.len() == 1 {
            let s = partes.pop().unwrap();
            (s, P_CMP)
        } else {
            let v: Vec<String> = partes.into_iter().map(|p| format!("({p})")).collect();
            (v.join(" && "), P_E)
        }
    }

    fn cmp_operando_py(&mut self, e: &Expr, _op: Option<OpCmp>) -> String {
        self.exp(e, P_BOR)
    }

    fn cmp_js(&mut self, op: OpCmp, a: &Expr, b: &Expr) -> String {
        match op {
            OpCmp::Em | OpCmp::NaoEm => {
                let sa = self.e(a);
                let sb = self.e(b);
                let s = format!("gandr.em({sa}, {sb})");
                if op == OpCmp::NaoEm {
                    format!("!{s}")
                } else {
                    s
                }
            }
            OpCmp::Contem | OpCmp::NaoContem => {
                let sa = self.e(a);
                let sb = self.e(b);
                let s = format!("gandr.em({sb}, {sa})");
                if op == OpCmp::NaoContem {
                    format!("!{s}")
                } else {
                    s
                }
            }
            OpCmp::Igual | OpCmp::Diferente => {
                let neg = op == OpCmp::Diferente;
                // um dos dois pode ser nulo ou não ser objeto: aí decide o apoio
                let objetos = [a, b].map(|x| matches!(self.tipo(x), Tipo::Objeto(_)));
                if let (Some(c), [true, true]) = (self.classe_de(a), objetos) {
                    if self.classe_tem_operador(&c, "operador ==") {
                        let sa = self.exp(a, P_PRIM);
                        let sb = self.e(b);
                        let s = format!("{sa}.$igual({sb})");
                        return if neg { format!("!{s}") } else { s };
                    }
                }
                let simples = |t: &Tipo| {
                    matches!(
                        t,
                        Tipo::Inteiro
                            | Tipo::Grande
                            | Tipo::Real
                            | Tipo::Texto
                            | Tipo::Logico
                            | Tipo::Nulo
                            | Tipo::Caractere
                    )
                };
                let (ta, tb) = (self.tipo(a), self.tipo(b));
                if x_eh_nulo(a) || x_eh_nulo(b) || (simples(&ta) && simples(&tb)) {
                    let mista = (self.eh_inteiro(a) && matches!(tb, Tipo::Real))
                        || (self.eh_inteiro(b) && matches!(ta, Tipo::Real));
                    let (sa, sb) = if mista {
                        (self.num_prec(a, P_CMP + 1), self.num_prec(b, P_CMP + 1))
                    } else {
                        (self.exp(a, P_CMP + 1), self.exp(b, P_CMP + 1))
                    };
                    let o = if neg { "!==" } else { "===" };
                    return format!("{sa} {o} {sb}");
                }
                let sa = self.e(a);
                let sb = self.e(b);
                let s = format!("gandr.igual({sa}, {sb})");
                if neg {
                    format!("!{s}")
                } else {
                    s
                }
            }
            _ => {
                if let Some(c) = self.classe_de(a) {
                    if self.classe_tem_operador(&c, "operador <") {
                        let sa = self.exp(a, P_PRIM);
                        let sb = self.exp(b, P_PRIM);
                        return match op {
                            OpCmp::Menor => format!("{sa}.$menor({sb})"),
                            OpCmp::Maior => format!("{sb}.$menor({sa})"),
                            OpCmp::MenorIgual => format!("!{sb}.$menor({sa})"),
                            _ => format!("!{sa}.$menor({sb})"),
                        };
                    }
                }
                let o = match op {
                    OpCmp::Menor => "<",
                    OpCmp::MenorIgual => "<=",
                    OpCmp::Maior => ">",
                    _ => ">=",
                };
                let ok = |t: &Tipo| {
                    matches!(
                        t,
                        Tipo::Inteiro | Tipo::Grande | Tipo::Real | Tipo::Texto | Tipo::Caractere
                    )
                };
                if ok(&self.tipo(a)) && ok(&self.tipo(b)) {
                    let sa = self.exp(a, P_CMP + 1);
                    let sb = self.exp(b, P_CMP + 1);
                    return format!("{sa} {o} {sb}");
                }
                let sa = self.e(a);
                let sb = self.e(b);
                match op {
                    OpCmp::Menor => format!("gandr.menor({sa}, {sb})"),
                    OpCmp::Maior => format!("gandr.maior({sa}, {sb})"),
                    OpCmp::MenorIgual => format!("gandr.menor_igual({sa}, {sb})"),
                    _ => format!("gandr.maior_igual({sa}, {sb})"),
                }
            }
        }
    }

    // ----- membros e índices -----------------------------------------------------------

    fn membro(&mut self, e: &Expr, objeto: &Expr, nome: &str) -> (String, u8) {
        if let Some(Ref::Nativa(i)) = self.a.refs.get(&e.id).copied() {
            return (self.nativa_valor(i, e.span), P_PRIM);
        }
        if let Some((_, var)) = self.a.variantes_nome.get(&e.id).cloned() {
            let en = self.enum_da_variante(&var);
            return (format!("{en}.{}", self.atributo(&var)), P_PRIM);
        }
        // campos de erro e de tupla com nome não precisam de nada especial
        if let Tipo::Tupla(_) = self.tipo(objeto) {
            const ORDINAIS: [&str; 10] = [
                "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo",
                "nono", "décimo",
            ];
            let k = ORDINAIS
                .iter()
                .position(|o| *o == nome)
                .or_else(|| nome.parse::<usize>().ok());
            if let Some(k) = k {
                let o = self.exp(objeto, P_PRIM);
                return (format!("{o}[{k}]"), P_PRIM);
            }
        }
        let o = self.exp(objeto, P_PRIM);
        let o = if !self.py && matches!(objeto.tipo, ExprK::Inteiro(_) | ExprK::Real(_)) {
            format!("({o})")
        } else {
            o
        };
        (format!("{o}.{}", self.atributo(nome)), P_PRIM)
    }

    fn indice(&mut self, obj: &Expr, i: &Expr) -> (String, u8) {
        let o = self.exp(obj, P_PRIM);
        let k = self.e(i);
        match self.tipo(obj) {
            Tipo::Texto => (format!("gandr.car_em({o}, {k})"), P_PRIM),
            Tipo::Dicionario(..) if !self.py => (format!("{o}.get({k})"), P_PRIM),
            Tipo::Objeto(_) if !self.py => (format!("{o}.$indice({k})"), P_PRIM),
            Tipo::Dicionario(..) | Tipo::Objeto(_) => (format!("{o}[{k}]"), P_PRIM),
            // vetores e tuplas passam pela leitura conferida: no Python, `v[-1]` não daria erro
            _ => (format!("gandr.indice({o}, {k})"), P_PRIM),
        }
    }

    // ----- `?.` ------------------------------------------------------------------------

    fn seguro(&mut self, objeto: &Expr, corpo: &Expr) -> (String, u8) {
        let simples = crate::comum::eh_simples(objeto);
        let o = self.e(objeto);
        if self.py {
            let (alvo, teste) = if simples {
                (o.clone(), o)
            } else {
                let t = self.novo_temp("o");
                (t.clone(), format!("({t} := {o})"))
            };
            self.alvos.push(alvo);
            let c = self.exp(corpo, P_OU);
            self.alvos.pop();
            return (format!("None if {teste} is None else {c}"), P_TERN);
        }
        const MARCA: &str = "\u{1}ALVO\u{1}";
        self.alvos.push(MARCA.into());
        let c = self.e(corpo);
        self.alvos.pop();
        let o_p = if simples { o.clone() } else { format!("({o})") };
        if c.matches(MARCA).count() == 1 {
            if let Some(resto) = c.strip_prefix(MARCA) {
                if resto.starts_with('.') {
                    return (format!("{o_p}?{resto} ?? null"), P_OU);
                }
                if resto.starts_with('[') {
                    return (format!("{o_p}?.{resto} ?? null"), P_OU);
                }
            }
        }
        let t = self.novo_temp("o");
        let c = c.replace(MARCA, &t);
        (format!("(({t}) => {t} === null ? null : {c})({o})"), P_PRIM)
    }

    // ----- funções anônimas, compreensões, laços como valor -----------------------------

    fn lambda(&mut self, f: &Funcao) -> (String, u8) {
        let mut params = self.params(f);
        if self.py {
            // variáveis de laço capturadas: o valor da volta vira um padrão
            let nao_locais = self.n.nao_locais.get(&f.id).cloned().unwrap_or_default();
            let mut vistos: Vec<String> = Vec::new();
            for (_, n) in self.capturas_laco.iter().rev() {
                let ja = params
                    .iter()
                    .any(|p| p == n || p.starts_with(&format!("{n}=")));
                if !ja && !vistos.contains(n) && !nao_locais.contains(n) {
                    vistos.push(n.clone());
                }
            }
            for n in vistos {
                params.push(format!("{n}={n}"));
            }
            let expr = match &f.corpo {
                CorpoFuncao::Expr(e) => Some(&**e),
                CorpoFuncao::Bloco(b) => match b.instrucoes.as_slice() {
                    [Instr {
                        tipo: InstrK::Retorna(Some(e)),
                        ..
                    }] => Some(e),
                    _ => None,
                },
            };
            let simples = f.params.iter().all(|p| p.padrao.is_none() && !p.variadico)
                && !self.tem_param_com_faixa(f)
                && !self.n.globais.get(&f.id).is_some_and(|v| !v.is_empty())
                && !self.n.nao_locais.get(&f.id).is_some_and(|v| !v.is_empty());
            if let (Some(e), true) = (expr, simples) {
                self.funcoes.push(f.id);
                let s = self.exp(e, P_LAMBDA);
                self.funcoes.pop();
                if params.is_empty() {
                    return (format!("lambda: {s}"), P_LAMBDA);
                }
                return (format!("lambda {}: {s}", params.join(", ")), P_LAMBDA);
            }
            // função com corpo de várias instruções: vira uma função com nome antes
            let nome = self.novo_temp("funcao");
            let linhas = self.capturar(|s| s.funcao_corpo_py(&nome, f, &params, &[]));
            self.antes(linhas);
            return (nome, P_PRIM);
        }
        let ps = params.join(", ");
        match &f.corpo {
            CorpoFuncao::Expr(e)
                if f.params.iter().all(|p| p.padrao.is_none()) && !self.tem_param_com_faixa(f) =>
            {
                self.funcoes.push(f.id);
                let s = self.exp(e, P_LAMBDA);
                self.funcoes.pop();
                let s = if s.starts_with('{') {
                    format!("({s})")
                } else {
                    s
                };
                (format!("({ps}) => {s}"), P_LAMBDA)
            }
            _ => {
                let corpo = self.bloco_inline(|s| {
                    s.funcoes.push(f.id);
                    s.preambulo_params(f);
                    match &f.corpo {
                        CorpoFuncao::Bloco(b) => s.instrs(&b.instrucoes),
                        CorpoFuncao::Expr(e) => {
                            let x = s.e(e);
                            s.linha(format!("return {x};"));
                        }
                    }
                    s.funcoes.pop();
                });
                (format!("({ps}) => {corpo}"), P_LAMBDA)
            }
        }
    }

    /// Bloco de JavaScript escrito dentro de uma expressão: `{\n ... \n}`.
    pub fn bloco_inline(&mut self, f: impl FnOnce(&mut Self)) -> String {
        let linhas = self.capturar(f);
        let ind = "    ".repeat(self.ind() + 1);
        let fim = "    ".repeat(self.ind());
        let mut s = String::from("{\n");
        for l in linhas {
            if l.is_empty() {
                s.push('\n');
            } else {
                s.push_str(&ind);
                s.push_str(&l);
                s.push('\n');
            }
        }
        s.push_str(&fim);
        s.push('}');
        s
    }

    fn compreensao(&mut self, c: &Compreensao) -> String {
        if self.py {
            let mut partes = Vec::new();
            let antes = self.capturas_laco.len();
            for cl in &c.clausulas {
                match cl {
                    Clausula::Para { alvo, iteravel } => {
                        let it = self.iteravel(alvo, iteravel, None);
                        if tem_registro(alvo) {
                            let t = self.novo_temp("item");
                            let mut pares = Vec::new();
                            self.extrair_py(alvo, &t, &mut pares);
                            let nomes: Vec<&str> = pares.iter().map(|p| p.0.as_str()).collect();
                            let valores: Vec<&str> = pares.iter().map(|p| p.1.as_str()).collect();
                            partes.push(format!(
                                "for {t} in {it} for ({},) in [({},)]",
                                nomes.join(", "),
                                valores.join(", ")
                            ));
                        } else {
                            let a = self.alvo_py(alvo);
                            partes.push(format!("for {a} in {it}"));
                        }
                        // funções criadas no elemento lembram o valor da vez
                        for d in alvo.nomes() {
                            if self.a.capturadas.contains(&d.id) {
                                let n = self.nome_decl(d);
                                self.capturas_laco.push((d.id, n));
                            }
                        }
                    }
                    Clausula::Se(cond) => {
                        let s = self.exp(cond, P_TERN);
                        partes.push(format!("if {s}"));
                    }
                }
            }
            let el = self.exp(&c.elemento, P_TERN);
            let clausulas = partes.join(" ");
            let r = match c.colecao {
                TipoColecao::Vetor => format!("[{el} {clausulas}]"),
                TipoColecao::Dicionario => {
                    let v = c
                        .valor
                        .as_ref()
                        .map(|v| self.exp(v, P_TERN))
                        .unwrap_or_default();
                    format!("{{{el}: {v} {clausulas}}}")
                }
                TipoColecao::Conjunto => format!("gandr.conjunto({el} {clausulas})"),
            };
            self.capturas_laco.truncate(antes);
            return r;
        }
        let r = self.novo_temp("r");
        let corpo = self.bloco_inline(|s| {
            let ini = match c.colecao {
                TipoColecao::Vetor => "[]",
                TipoColecao::Dicionario => "gandr.dicionario()",
                TipoColecao::Conjunto => "gandr.conjunto()",
            };
            s.linha(format!("const {r} = {ini};"));
            let mut marcas = Vec::new();
            for cl in &c.clausulas {
                match cl {
                    Clausula::Para { alvo, iteravel } => {
                        let it = s.iteravel(alvo, iteravel, None);
                        let a = s.alvo_js(alvo);
                        marcas.push(s.abrir(format!("for (const {a} of {it})")));
                    }
                    Clausula::Se(cond) => {
                        let x = s.e(cond);
                        let cab = s.se(&x);
                        marcas.push(s.abrir(cab));
                    }
                }
            }
            let el = s.e(&c.elemento);
            match c.colecao {
                TipoColecao::Vetor => s.linha(format!("{r}.push({el});")),
                TipoColecao::Conjunto => s.linha(format!("{r}.adicionar({el});")),
                TipoColecao::Dicionario => {
                    let v = c.valor.as_ref().map(|v| s.e(v)).unwrap_or_default();
                    s.linha(format!("{r}.set({el}, {v});"));
                }
            }
            while let Some(m) = marcas.pop() {
                s.fechar(m);
            }
            s.linha(format!("return {r};"));
        });
        format!("(() => {corpo})()")
    }

    fn laco_expr(&mut self, e: &Expr, laco: &Instr, senao: Option<&Expr>) -> String {
        if self.py {
            let nome = self.novo_temp("laco");
            let linhas = self.capturar(|s| {
                let m = s.abrir(format!("def {nome}()"));
                s.funcoes.push(e.id);
                s.declaracoes_escopo(e.id);
                s.laco_valor(laco);
                let v = match senao {
                    Some(x) => s.e(x),
                    None => "None".into(),
                };
                s.linha(format!("return {v}"));
                s.funcoes.pop();
                s.fechar(m);
            });
            self.antes(linhas);
            return format!("{nome}()");
        }
        let corpo = self.bloco_inline(|s| {
            s.funcoes.push(e.id);
            s.laco_valor(laco);
            let v = match senao {
                Some(x) => s.e(x),
                None => "null".into(),
            };
            s.linha(format!("return {v};"));
            s.funcoes.pop();
        });
        format!("(() => {corpo})()")
    }

    // ----- chamadas --------------------------------------------------------------------

    fn chamada(&mut self, e: &Expr, funcao: &Expr, args: &[Arg]) -> (String, u8) {
        // `ajuda(...)` e companhia
        if let Some(Ref::Nativa(i)) = self.a.refs.get(&funcao.id).copied() {
            let nome = NATIVAS[i as usize].nome;
            if SEM_TRADUCAO.iter().any(|(n, _)| *n == nome)
                || nome.starts_with("testes.")
                || nome.starts_with("teste.")
                || nome.starts_with("afirmar.")
            {
                let v = self.nativa_valor(i, e.span);
                return (v, P_PRIM);
            }
            return self.chamada_nativa(e, i, args);
        }
        // método da biblioteca (`v.adicionar(x)`, `t.maiúsculo()`)
        if let Some(m) = self.a.metodos.get(&e.id).copied() {
            if let ExprK::Membro { objeto, .. } = &funcao.tipo {
                return self.metodo_biblioteca(e, m, objeto, args);
            }
        }
        // método de extensão
        if let Some(g) = self.a.chamadas_extensao.get(&e.id).copied() {
            if let ExprK::Membro { objeto, .. } = &funcao.tipo {
                let nome = match self.extensoes.get(&g) {
                    Some(n) => n.clone(),
                    None => {
                        self.erro(
                            "E4002",
                            "método de extensão de outro arquivo sem tradução".into(),
                            e.span,
                            "aqui",
                        );
                        "_extensão".into()
                    }
                };
                let o = self.e(objeto);
                let mut a = vec![o];
                a.extend(self.argumentos(e.id, args, false));
                if self.py {
                    return (format!("{nome}({})", a.join(", ")), P_PRIM);
                }
                return (format!("{nome}.call({})", a.join(", ")), P_PRIM);
            }
        }
        // `registro.com(campo: valor)`
        if let ExprK::Membro { objeto, nome, .. } = &funcao.tipo {
            if nome == "com" && args.iter().all(|a| a.nome.is_some()) {
                if let Some(c) = self.classe_de(objeto) {
                    if self
                        .classes
                        .get(&c)
                        .is_some_and(|i| i.classe.tipo == TipoClasse::Registro)
                    {
                        let o = self.exp(objeto, P_PRIM);
                        let partes: Vec<String> = args
                            .iter()
                            .map(|a| {
                                let n = &a.nome.as_ref().unwrap().0;
                                let v = self.e(&a.valor);
                                if self.py {
                                    format!("{}={v}", crate::comum::seguro(n, true))
                                } else {
                                    format!("{}: {v}", literal_texto(n))
                                }
                            })
                            .collect();
                        return if self.py {
                            (format!("{o}.com({})", partes.join(", ")), P_PRIM)
                        } else {
                            (format!("{o}.com({{{}}})", partes.join(", ")), P_PRIM)
                        };
                    }
                }
            }
        }
        // `x.comparar(y)` com `x` de um tipo genérico: pode ser um número ou um
        // texto, que não têm esse método no alvo
        if let ExprK::Membro { objeto, nome, .. } = &funcao.tipo {
            if nome == "comparar" && crate::comum::so_comparavel(&self.tipo(objeto)) {
                let mut todos = vec![self.e(objeto), "\"comparar\"".into()];
                todos.extend(self.argumentos(e.id, args, true));
                return (format!("gandr.metodo({})", todos.join(", ")), P_PRIM);
            }
        }
        // versão de um método sobrecarregado: cada versão tem um nome próprio
        if let Some(interno) = self.a.sobrecargas.get(&e.id).cloned() {
            let nome = self.atributo(&nome_de_versao(&interno));
            match &funcao.tipo {
                ExprK::Membro { objeto, .. } => {
                    let o = self.exp(objeto, P_PRIM);
                    let a = self.argumentos(e.id, args, true);
                    return (format!("{o}.{nome}({})", a.join(", ")), P_PRIM);
                }
                ExprK::Super { .. } if !interno.starts_with("construtor") => {
                    let a = self.argumentos(e.id, args, true);
                    let s = if self.py { "super()" } else { "super" };
                    return (format!("{s}.{nome}({})", a.join(", ")), P_PRIM);
                }
                _ => {}
            }
        }
        // classe chamada como função: construção
        let construcao = matches!(self.tipo(funcao), Tipo::Classe(_));
        let f = match &funcao.tipo {
            ExprK::Super { .. } => self.e(funcao),
            _ => self.exp(funcao, P_PRIM),
        };
        let a = self.argumentos(e.id, args, !construcao);
        // objeto com `operador chamar`
        if !self.py {
            if let Some(c) = self.classe_de(funcao) {
                if self.classe_tem_operador(&c, "operador chamar") {
                    return (format!("{f}.$chamar({})", a.join(", ")), P_PRIM);
                }
            }
        }
        if construcao && !self.py {
            return (format!("new {f}({})", a.join(", ")), P_PRIM);
        }
        let metodo = matches!(funcao.tipo, ExprK::Membro { .. } | ExprK::Super { .. });
        let conferir = self.classes_soltas || self.chamaveis && !self.py;
        if conferir && !metodo && self.tipo(funcao).eh_aberto() {
            // pode ser uma classe ou um objeto com `operador chamar`
            let mut todos = vec![f];
            todos.extend(a);
            return (format!("gandr.chamar({})", todos.join(", ")), P_PRIM);
        }
        (format!("{f}({})", a.join(", ")), P_PRIM)
    }

    /// Argumentos de uma chamada de função do programa, na ordem dos parâmetros.
    /// Um argumento: `*lista` no Python e `...lista` no JavaScript quando
    /// a chamada espalha a lista (`f(...lista)`).
    fn arg(&mut self, a: &Arg) -> String {
        let v = self.e(&a.valor);
        match (a.espalhar, self.py) {
            (None, _) => v,
            (Some(_), true) => format!("*{v}"),
            (Some(_), false) => format!("...{v}"),
        }
    }

    pub fn argumentos(&mut self, id: Id, args: &[Arg], _usuario: bool) -> Vec<String> {
        let Some(ordem) = self.a.args.get(&id).cloned() else {
            return args.iter().map(|a| self.arg(a)).collect();
        };
        let mut r = Vec::new();
        let mut nomeados = false;
        for (k, f) in ordem.iter().enumerate() {
            match f {
                FonteArg::Arg(i) => {
                    let v = self.arg(&args[*i]);
                    if nomeados && self.py {
                        match &args[*i].nome {
                            Some((n, _)) => {
                                r.push(format!("{}={v}", crate::comum::seguro(n, true)));
                            }
                            None => r.push(v),
                        }
                    } else {
                        r.push(v);
                    }
                }
                FonteArg::Ausente => {
                    if self.py {
                        // os seguintes vão pelo nome (o Python completa os que faltam)
                        let resto_tem_nome = ordem[k + 1..].iter().all(|f| match f {
                            FonteArg::Arg(i) => args[*i].nome.is_some(),
                            FonteArg::Ausente => true,
                        });
                        if resto_tem_nome {
                            nomeados = true;
                        } else {
                            r.push("gandr.AUSENTE".into());
                        }
                    } else {
                        r.push("undefined".into());
                    }
                }
            }
        }
        r
    }

    /// Argumentos de uma função ou método da biblioteca.
    fn argumentos_nativa(
        &mut self,
        id: Id,
        args: &[Arg],
        assinatura: &str,
        variadico: Option<usize>,
    ) -> Vec<String> {
        if variadico.is_none() {
            return self.argumentos(id, args, false);
        }
        if args.iter().all(|a| a.nome.is_none()) {
            return args.iter().map(|a| self.arg(a)).collect();
        }
        // variádica com nomeados: posicionais e depois os nomeados pelo nome canônico
        let nomes = nomes_params(assinatura);
        let mut pos = Vec::new();
        let mut nom = Vec::new();
        for a in args {
            let v = self.arg(a);
            match &a.nome {
                None => pos.push(v),
                Some((n, _)) => {
                    let alvo = gandr_diagnosticos::sem_acentos(n);
                    let canon = nomes
                        .iter()
                        .find(|p| gandr_diagnosticos::sem_acentos(p) == alvo)
                        .cloned()
                        .unwrap_or_else(|| n.clone());
                    nom.push((canon, v));
                }
            }
        }
        if self.py {
            for (n, v) in nom {
                pos.push(format!("{n}={v}"));
            }
        } else {
            let partes: Vec<String> = nom.iter().map(|(n, v)| format!("{n}: {v}")).collect();
            pos.push(format!("gandr.nomeados({{{}}})", partes.join(", ")));
        }
        pos
    }

    /// `int.máximo`, `byte.mínimo`...: o número escrito direto.
    fn limite_de_tipo(&self, nome: &str) -> Option<String> {
        use gandr_diagnosticos::numeros::Largura;
        let (tipo, ponta) = nome.split_once('.')?;
        let l = Largura::do_nome(tipo)?;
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
                literal_real(x, self.py)
            }
            _ => {
                let n = match (l.faixa(), maximo) {
                    (Some((_, b)), true) => b,
                    (Some((a, _)), false) => a,
                    (None, true) => i64::MAX,
                    (None, false) => i64::MIN,
                };
                if self.py {
                    n.to_string()
                } else {
                    format!("{n}n")
                }
            }
        })
    }

    fn chamada_nativa(&mut self, e: &Expr, i: u32, args: &[Arg]) -> (String, u8) {
        let def = &NATIVAS[i as usize];
        if gandr_diagnosticos::numeros::Largura::do_nome(def.nome).is_some() && args.len() == 1 {
            let v = self.e(&args[0].valor);
            return (format!("gandr.com_tamanho(\"{}\", {v})", def.nome), P_PRIM);
        }
        let f = self.nativa_valor(i, e.span);
        let mut a = self.argumentos_nativa(e.id, args, def.assinatura, def.variadico);
        if def.nome == "somar" {
            a.extend(self.zero_da_soma(e));
        }
        (format!("{f}({})", a.join(", ")), P_PRIM)
    }

    /// A soma de um vetor de reais vazio é 0.0, e não 0.
    fn zero_da_soma(&self, e: &Expr) -> Option<String> {
        matches!(self.tipo(e), Tipo::Real).then(|| literal_real(0.0, self.py))
    }

    fn metodo_biblioteca(&mut self, e: &Expr, m: u32, objeto: &Expr, args: &[Arg]) -> (String, u8) {
        let def = &METODOS[m as usize];
        let rec = def.receptor.nome();
        let chave = format!("{rec}.{}", def.nome);
        let o = self.exp(objeto, P_PRIM);
        let mut a = self.argumentos_nativa(e.id, args, def.assinatura, def.variadico);
        if chave == "vetor.somar" {
            a.extend(self.zero_da_soma(e));
        }
        let dinamico = matches!(
            self.tipo(objeto),
            Tipo::Qualquer | Tipo::Var(_) | Tipo::Generico(..)
        );
        if dinamico && crate::biblioteca::implementada(&chave) {
            // o tipo só se sabe ao rodar: o apoio escolhe o método pelo valor
            let mut todos = vec![o, format!("\"{}\"", def.nome)];
            todos.extend(a);
            return (format!("gandr.metodo({})", todos.join(", ")), P_PRIM);
        }
        if let Some(s) = self.metodo_idiomatico(&chave, &o, &a) {
            return (s, P_PRIM);
        }
        if !crate::biblioteca::implementada(&chave) {
            let alvo = if self.py { "Python" } else { "JavaScript" };
            self.erro(
                "E4002",
                format!(
                    "o método `{}` de {rec} ainda não tem tradução para {alvo}",
                    def.nome
                ),
                e.span,
                "sem equivalente no apoio",
            );
        }
        let mut todos = vec![o];
        todos.extend(a);
        (
            format!(
                "gandr.{}({})",
                crate::biblioteca::funcao_metodo(&chave),
                todos.join(", ")
            ),
            P_PRIM,
        )
    }

    /// Métodos que têm forma direta na linguagem de destino.
    fn metodo_idiomatico(&self, chave: &str, o: &str, a: &[String]) -> Option<String> {
        let py = self.py;
        let s = match (chave, a.len()) {
            ("vetor.tamanho" | "tupla.tamanho" | "dicionario.tamanho" | "conjunto.tamanho", 0)
                if py =>
            {
                format!("len({o})")
            }
            ("vetor.tamanho" | "tupla.tamanho", 0) => format!("BigInt({o}.length)"),
            ("dicionario.tamanho" | "conjunto.tamanho", 0) => format!("BigInt({o}.size)"),
            ("vetor.vazio", 0) => {
                if py {
                    format!("(len({o}) == 0)")
                } else {
                    format!("({o}.length === 0)")
                }
            }
            ("dicionario.chaves", 0) => {
                if py {
                    format!("list({o}.keys())")
                } else {
                    format!("[...{o}.keys()]")
                }
            }
            ("dicionario.valores", 0) => {
                if py {
                    format!("list({o}.values())")
                } else {
                    format!("[...{o}.values()]")
                }
            }
            ("dicionario.contem", 1) | ("conjunto.contem", 1) if py => {
                format!("({} in {o})", a[0])
            }
            ("dicionario.contem", 1) => format!("{o}.has({})", a[0]),
            ("texto.maiusculo" | "texto.tudoMaiusculo", 0) if py => format!("{o}.upper()"),
            ("texto.minusculo" | "texto.tudoMinusculo", 0) if py => format!("{o}.lower()"),
            ("texto.maiusculo" | "texto.tudoMaiusculo", 0) => format!("{o}.toUpperCase()"),
            ("texto.minusculo" | "texto.tudoMinusculo", 0) => format!("{o}.toLowerCase()"),
            _ => return None,
        };
        Some(s)
    }

    // ----- testes de tipo --------------------------------------------------------------

    fn teste_tipo_expr(&mut self, e: &Expr, valor: &Expr, tipo: &TipoAst) -> String {
        let v = self.e(valor);
        if let Some((_, var, _)) = self.a.eh_variante.get(&e.id).copied() {
            let _ = var;
            let nome = super::nome_tipo(tipo).unwrap_or_default();
            let nome = nome.rsplit('.').next().unwrap_or(&nome).to_string();
            let en = self.enum_da_variante(&nome);
            return format!("gandr.e_variante({v}, {en}, {})", literal_texto(&nome));
        }
        match self.a.eh.get(&e.id) {
            Some(gandr_semantica::TesteTipo::Primitivo(k)) => {
                format!("gandr.e_tipo({v}, {})", literal_texto(nome_primitivo(*k)))
            }
            _ => {
                let nome = super::nome_tipo(tipo).unwrap_or_default();
                let c = self.nome_classe_uso(&nome);
                if self.py {
                    format!("isinstance({v}, {c})")
                } else {
                    format!("gandr.e({v}, {c})")
                }
            }
        }
    }

    /// Indentação atual (para os blocos dentro de expressões).
    pub fn ind(&self) -> usize {
        self.indentacao()
    }
}

pub fn nome_primitivo(k: u8) -> &'static str {
    match k {
        0 => "inteiro",
        1 => "real",
        2 => "texto",
        3 => "lógico",
        4 => "caractere",
        5 => "vetor",
        6 => "dicionário",
        7 => "tupla",
        8 => "conjunto",
        9 => "nulo",
        _ => "função",
    }
}

fn x_eh_nulo(e: &Expr) -> bool {
    matches!(e.tipo, ExprK::Nulo)
}

fn tem_registro(a: &Alvo) -> bool {
    match a {
        Alvo::Nome(_) => false,
        Alvo::Tupla(v, _) => v.iter().any(tem_registro),
        Alvo::Vetor { itens, .. } => itens.iter().any(tem_registro),
        Alvo::Registro(..) => true,
    }
}

/// Coleção cujo tipo de elemento é `qualquer` (e por isso pode conter a si mesma).
fn tem_colecao_qualquer(t: &Tipo) -> bool {
    match t {
        Tipo::Vetor(e) | Tipo::Opcional(e) => {
            matches!(**e, Tipo::Qualquer) || tem_colecao_qualquer(e)
        }
        Tipo::Dicionario(k, v) => {
            matches!(**v, Tipo::Qualquer)
                || matches!(**k, Tipo::Qualquer)
                || tem_colecao_qualquer(v)
        }
        _ => false,
    }
}

pub fn prec_bin(op: OpBin) -> u8 {
    match op {
        OpBin::Soma | OpBin::Sub => P_SOMA,
        OpBin::Mul | OpBin::Div | OpBin::DivInt | OpBin::Resto => P_MUL,
        OpBin::Pot => P_POT,
        OpBin::BitE => P_BAND,
        OpBin::BitOu => P_BOR,
        OpBin::BitXou => P_BXOR,
        OpBin::DeslEsq | OpBin::DeslDir => P_DESL,
        OpBin::Coalescencia => P_OU,
    }
}

fn op_simbolo_py(op: OpBin) -> &'static str {
    match op {
        OpBin::DivInt => "//",
        o => o.simbolo(),
    }
}

/// Método que implementa um operador redefinido.
pub fn metodo_operador(op: &str, py: bool) -> &'static str {
    match (op, py) {
        ("+", true) => "__add__",
        ("-", true) => "__sub__",
        ("*", true) => "__mul__",
        ("/", true) => "__truediv__",
        ("\\", true) => "__floordiv__",
        ("%", true) => "__mod__",
        ("**", true) => "__pow__",
        ("==", true) => "__eq__",
        ("<", true) => "__lt__",
        ("[]", true) => "__getitem__",
        ("[]=", true) => "__setitem__",
        ("chamar", true) => "__call__",
        ("neg", true) => "__neg__",
        ("+", false) => "$soma",
        ("-", false) => "$sub",
        ("*", false) => "$mul",
        ("/", false) => "$div",
        ("\\", false) => "$divint",
        ("%", false) => "$resto",
        ("**", false) => "$pot",
        ("==", false) => "$igual",
        ("<", false) => "$menor",
        ("[]", false) => "$indice",
        ("[]=", false) => "$definirIndice",
        ("chamar", false) => "$chamar",
        ("neg", false) => "$neg",
        (_, true) => "__operador__",
        (_, false) => "$operador",
    }
}

/// Nomes dos parâmetros de uma assinatura `(a: t, b: t = x): r`.
pub fn nomes_params(assinatura: &str) -> Vec<String> {
    let Some(dentro) = assinatura.strip_prefix('(') else {
        return Vec::new();
    };
    let mut prof = 0i32;
    let mut atual = String::new();
    let mut partes = Vec::new();
    for c in dentro.chars() {
        match c {
            '(' | '[' | '<' | '{' => {
                prof += 1;
                atual.push(c);
            }
            ')' if prof == 0 => {
                partes.push(std::mem::take(&mut atual));
                break;
            }
            ')' | ']' | '>' | '}' => {
                prof -= 1;
                atual.push(c);
            }
            ',' if prof == 0 => partes.push(std::mem::take(&mut atual)),
            c => atual.push(c),
        }
    }
    partes
        .iter()
        .filter_map(|p| {
            let n = p.split(':').next()?.trim().trim_start_matches("...");
            (!n.is_empty()).then(|| n.to_string())
        })
        .collect()
}

/// `area(real, inteiro)` vira `area_real_inteiro`.
pub(crate) fn nome_de_versao(interno: &str) -> String {
    let mut s = String::new();
    for ch in interno.chars() {
        if ch.is_alphanumeric() {
            s.push(ch);
        } else if !s.ends_with('_') {
            s.push('_');
        }
    }
    s.trim_end_matches('_').to_string()
}

/// As casas de um `<<` ou `>>` são um literal de 0 a 63: não há o que conferir.
pub fn casas_certas(e: &Expr) -> bool {
    matches!(&e.tipo, ExprK::Inteiro(n) if (0..64).contains(n))
}

/// O divisor é um literal diferente de zero.
pub fn divisor_certo(e: &Expr) -> bool {
    matches!(&e.tipo, ExprK::Real(x) if *x != 0.0)
        || matches!(&e.tipo, ExprK::Inteiro(n) if *n != 0)
}

fn funcao_desl(op: OpBin) -> &'static str {
    if op == OpBin::DeslEsq {
        "desl_esq"
    } else {
        "desl_dir"
    }
}

/// Um expoente escrito no programa como inteiro não negativo: `x ** 2`.
pub fn expoente_simples(e: &Expr) -> bool {
    matches!(e.tipo, ExprK::Inteiro(n) if n >= 0)
}
