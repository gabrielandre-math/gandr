//! Volta da árvore sintática para texto Gandr: tipos, expressões e um resumo de
//! cada instrução, usados nos rótulos dos diagramas.

use gandr_sintaxe::ast::*;

/// Tipo como o aluno escreveria: `texto[]`, `dicionário<texto, inteiro>`, `Livro?`.
pub fn tipo(t: &TipoAst) -> String {
    match t {
        TipoAst::Nome {
            nome, argumentos, ..
        } => {
            if argumentos.is_empty() {
                nome.clone()
            } else {
                let args: Vec<String> = argumentos.iter().map(tipo).collect();
                format!("{nome}<{}>", args.join(", "))
            }
        }
        TipoAst::Vetor(t, _) => format!("{}[]", tipo_agrupado(t)),
        TipoAst::Opcional(t, _) => format!("{}?", tipo_agrupado(t)),
        TipoAst::Tupla(v, _) => {
            let partes: Vec<String> = v.iter().map(tipo).collect();
            if partes.len() == 1 {
                format!("({},)", partes[0])
            } else {
                format!("({})", partes.join(", "))
            }
        }
        TipoAst::Funcao(params, ret, _) => {
            let partes: Vec<String> = params.iter().map(tipo).collect();
            format!("({}) => {}", partes.join(", "), tipo(ret))
        }
    }
}

fn tipo_agrupado(t: &TipoAst) -> String {
    match t {
        TipoAst::Funcao(..) => format!("({})", tipo(t)),
        _ => tipo(t),
    }
}

/// Precedência de cada forma de expressão (maior liga mais forte).
fn precedencia(e: &Expr) -> u8 {
    match &e.tipo {
        ExprK::Ternario(..) | ExprK::Lambda(_) | ExprK::Laco { .. } => 1,
        ExprK::Coalescencia(..) => 2,
        ExprK::Logica(OpLogico::Ou, ..) => 3,
        ExprK::Logica(OpLogico::E, ..) => 4,
        ExprK::Unaria(OpUn::Nao, _) => 5,
        ExprK::Comparacao(..) | ExprK::Eh { .. } => 6,
        ExprK::Binaria(op, ..) => match op {
            OpBin::BitOu => 7,
            OpBin::BitXou => 8,
            OpBin::BitE => 9,
            OpBin::DeslEsq | OpBin::DeslDir => 10,
            OpBin::Soma | OpBin::Sub => 12,
            OpBin::Mul | OpBin::Div | OpBin::DivInt | OpBin::Resto => 13,
            OpBin::Pot => 15,
            OpBin::Coalescencia => 2,
        },
        ExprK::Intervalo { .. } => 11,
        ExprK::Unaria(..) | ExprK::Tarefa(_) | ExprK::Aguardar(_) => 14,
        _ => 17,
    }
}

/// Texto de uma expressão.
pub fn expr(e: &Expr) -> String {
    Impressor { alvo: Vec::new() }.expr(e)
}

/// Escapa um texto literal para aparecer entre aspas.
fn literal_texto(s: &str) -> String {
    let mut r = String::with_capacity(s.len() + 2);
    r.push('"');
    for c in s.chars() {
        match c {
            '"' => r.push_str("\\\""),
            '\\' => r.push_str("\\\\"),
            '\n' => r.push_str("\\n"),
            '\t' => r.push_str("\\t"),
            '$' => r.push_str("\\$"),
            c => r.push(c),
        }
    }
    r.push('"');
    r
}

fn real(x: f64) -> String {
    if x.is_finite() && x.fract() == 0.0 && x.abs() < 1e15 {
        format!("{x:.1}")
    } else {
        format!("{x}")
    }
}

struct Impressor {
    /// Objeto de cada `?.` aberto: o `Alvo` dentro do corpo vira `objeto?`.
    alvo: Vec<String>,
}

impl Impressor {
    fn sub(&mut self, e: &Expr, minimo: u8) -> String {
        let s = self.expr(e);
        if precedencia(e) < minimo {
            format!("({s})")
        } else {
            s
        }
    }

    fn args(&mut self, args: &[Arg]) -> String {
        let v: Vec<String> = args
            .iter()
            .map(|a| match &a.nome {
                Some((n, _)) => format!("{n}: {}", self.expr(&a.valor)),
                None => self.expr(&a.valor),
            })
            .collect();
        v.join(", ")
    }

    fn lista(&mut self, v: &[Expr]) -> String {
        let partes: Vec<String> = v.iter().map(|x| self.expr(x)).collect();
        partes.join(", ")
    }

    fn expr(&mut self, e: &Expr) -> String {
        let p = precedencia(e);
        match &e.tipo {
            ExprK::Inteiro(n) => n.to_string(),
            ExprK::Real(x) => real(*x),
            ExprK::Texto(t) => literal_texto(t),
            ExprK::Regex { padrao, opcoes } => format!("r/{}/{opcoes}", padrao.replace('/', "\\/")),
            ExprK::Grande(n) => format!("{n}g"),
            ExprK::Interpolacao(partes) => {
                let mut s = String::from("\"");
                for parte in partes {
                    match parte {
                        ParteInterp::Texto(t) => {
                            let l = literal_texto(t);
                            s.push_str(&l[1..l.len() - 1]);
                        }
                        ParteInterp::Expr { expr, casas } => {
                            s.push_str("${");
                            s.push_str(&self.expr(expr));
                            if let Some(c) = casas {
                                s.push_str(&format!(":.{c}"));
                            }
                            s.push('}');
                        }
                    }
                }
                s.push('"');
                s
            }
            ExprK::Caractere(c) => format!("`{c}`"),
            ExprK::Logico(true) => "verdadeiro".into(),
            ExprK::Logico(false) => "falso".into(),
            ExprK::Nulo => "nulo".into(),
            ExprK::Nome(n) => n.clone(),
            ExprK::Vetor(v) => format!("[{}]", self.lista(v)),
            ExprK::Tupla(v) => {
                if v.len() == 1 {
                    format!("({},)", self.lista(v))
                } else {
                    format!("({})", self.lista(v))
                }
            }
            ExprK::Conjunto(v) => format!("#{{{}}}", self.lista(v)),
            ExprK::Compreensao(c) => {
                let mut s = self.expr(&c.elemento);
                if let Some(v) = &c.valor {
                    s = format!("{s}: {}", self.expr(v));
                }
                for cl in &c.clausulas {
                    match cl {
                        Clausula::Para { alvo, iteravel } => {
                            s += &format!(
                                " para cada {} em {}",
                                alvo_texto(alvo),
                                self.expr(iteravel)
                            )
                        }
                        Clausula::Se(x) => s += &format!(" se {}", self.expr(x)),
                    }
                }
                match c.colecao {
                    TipoColecao::Vetor => format!("[{s}]"),
                    TipoColecao::Dicionario => format!("{{{s}}}"),
                    TipoColecao::Conjunto => format!("#{{{s}}}"),
                }
            }
            ExprK::Dicionario(pares) => {
                if pares.is_empty() {
                    "{:}".into()
                } else {
                    let v: Vec<String> = pares
                        .iter()
                        .map(|(k, v)| format!("{}: {}", self.expr(k), self.expr(v)))
                        .collect();
                    format!("{{{}}}", v.join(", "))
                }
            }
            ExprK::Unaria(op, x) => {
                let dentro = self.sub(x, p);
                match op {
                    OpUn::Neg => format!("-{dentro}"),
                    OpUn::Pos => format!("+{dentro}"),
                    OpUn::Nao => format!("não {dentro}"),
                    OpUn::BitNao => format!("~{dentro}"),
                }
            }
            ExprK::Tarefa(x) => format!("tarefa {}", self.sub(x, p)),
            ExprK::Aguardar(x) => format!("aguardar {}", self.sub(x, p)),
            ExprK::Binaria(op, a, b) => {
                // potência associa à direita; as outras, à esquerda
                let (pa, pb) = if *op == OpBin::Pot {
                    (p + 1, p)
                } else {
                    (p, p + 1)
                };
                format!("{} {} {}", self.sub(a, pa), op.simbolo(), self.sub(b, pb))
            }
            ExprK::Comparacao(a, cadeia) => {
                let mut s = self.sub(a, p + 1);
                for (op, x, _) in cadeia {
                    s.push_str(&format!(" {} {}", op.simbolo(), self.sub(x, p + 1)));
                }
                s
            }
            ExprK::Logica(op, a, b) => {
                let palavra = if *op == OpLogico::E { "e" } else { "ou" };
                format!("{} {palavra} {}", self.sub(a, p), self.sub(b, p + 1))
            }
            ExprK::Ternario(c, a, b) => format!(
                "{} ? {} : {}",
                self.sub(c, 2),
                self.sub(a, 1),
                self.sub(b, 1)
            ),
            ExprK::Coalescencia(a, b) => format!("{} ?? {}", self.sub(a, p + 1), self.sub(b, p)),
            ExprK::Chamada { funcao, args } => {
                format!("{}({})", self.sub(funcao, 16), self.args(args))
            }
            ExprK::Membro { objeto, nome, .. } => format!("{}.{nome}", self.sub(objeto, 16)),
            ExprK::Indice(o, i) => format!("{}[{}]", self.sub(o, 16), self.expr(i)),
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => {
                let mut l =
                    |x: &Option<Box<Expr>>| x.as_ref().map_or(String::new(), |e| self.expr(e));
                let (i, f) = (l(inicio), l(fim));
                let k = passo.as_ref().map(|e| format!(":{}", self.expr(e)));
                format!("{}[{i}:{f}{}]", self.sub(objeto, 16), k.unwrap_or_default())
            }
            ExprK::CampoTupla(o, n) => format!("{}.{n}", self.sub(o, 16)),
            ExprK::Desembrulhar(o) => format!("{}!", self.sub(o, 16)),
            ExprK::Seguro { objeto, corpo } => {
                let o = self.sub(objeto, 16);
                self.alvo.push(o);
                let s = self.expr(corpo);
                self.alvo.pop();
                s
            }
            ExprK::Alvo => format!("{}?", self.alvo.last().cloned().unwrap_or_default()),
            ExprK::Laco { laco, senao } => {
                let cabeca = match &laco.tipo {
                    InstrK::ParaCada { alvo, iteravel, .. } => {
                        format!("para cada {} em {}", alvo_texto(alvo), self.expr(iteravel))
                    }
                    InstrK::Enquanto { cond, .. } => format!("enquanto {}", self.expr(cond)),
                    InstrK::Fazer { .. } => "fazer".into(),
                    InstrK::Repita { .. } => "repita".into(),
                    _ => "para".into(),
                };
                match senao {
                    Some(s) => format!("{cabeca} {{ ... }} senão {{ {} }}", self.expr(s)),
                    None => format!("{cabeca} {{ ... }}"),
                }
            }
            ExprK::Lambda(f) => {
                let params: Vec<String> = f
                    .params
                    .iter()
                    .map(|p| match &p.tipo {
                        Some(t) => format!("{}: {}", p.decl.nome, tipo(t)),
                        None => p.decl.nome.clone(),
                    })
                    .collect();
                let corpo = match &f.corpo {
                    CorpoFuncao::Expr(e) => self.expr(e),
                    CorpoFuncao::Bloco(_) => "{ ... }".into(),
                };
                if params.len() == 1 && f.params[0].tipo.is_none() {
                    format!("{} => {corpo}", params[0])
                } else {
                    format!("({}) => {corpo}", params.join(", "))
                }
            }
            ExprK::TipoDe(x) => format!("tipo de {}", self.sub(x, 14)),
            ExprK::Intervalo {
                inicio,
                fim,
                inclusivo,
                passo,
            } => format!(
                "{}{}{}{}",
                self.sub(inicio, p + 1),
                if *inclusivo { "..=" } else { ".." },
                self.sub(fim, p + 1),
                passo
                    .as_ref()
                    .map(|k| format!(" passo {}", self.sub(k, p + 1)))
                    .unwrap_or_default()
            ),
            ExprK::Novo {
                classe,
                tipos,
                args,
                ..
            } => {
                let genericos = if tipos.is_empty() {
                    String::new()
                } else {
                    let v: Vec<String> = tipos.iter().map(tipo).collect();
                    format!("<{}>", v.join(", "))
                };
                format!("novo {classe}{genericos}({})", self.args(args))
            }
            ExprK::Super { nome, .. } => format!("super.{nome}"),
            ExprK::ImportarDinamico(arg) => format!("importar({})", self.expr(arg)),
            ExprK::Eh {
                valor,
                tipo: t,
                negado,
            } => format!(
                "{} {} {}",
                self.sub(valor, p + 1),
                if *negado { "não é" } else { "é" },
                tipo(t)
            ),
            ExprK::Invalida => "?".into(),
        }
    }
}

/// Resumo de uma instrução simples (sem os blocos internos).
pub fn instrucao(i: &Instr) -> String {
    match &i.tipo {
        InstrK::Var {
            alvo,
            anotacao,
            valor,
            constante,
        } => {
            let palavra = if *constante { "const" } else { "var" };
            let mut s = format!("{palavra} {}", alvo_texto(alvo));
            if let Some(t) = anotacao {
                s.push_str(&format!(": {}", tipo(t)));
            }
            if let Some(v) = valor {
                s.push_str(&format!(" = {}", expr(v)));
            }
            s
        }
        InstrK::Expr(e) => expr(e),
        InstrK::Atribuicao {
            alvo, op, valor, ..
        } => {
            let alvo = match &alvo.tipo {
                ExprK::Tupla(v) => {
                    let p: Vec<String> = v.iter().map(expr).collect();
                    p.join(", ")
                }
                _ => expr(alvo),
            };
            let valor = match &valor.tipo {
                ExprK::Tupla(v) if op.is_none() => {
                    let p: Vec<String> = v.iter().map(expr).collect();
                    p.join(", ")
                }
                _ => expr(valor),
            };
            match op {
                Some(o) => format!("{alvo} {}= {valor}", o.simbolo()),
                None => format!("{alvo} = {valor}"),
            }
        }
        InstrK::Incremento { alvo, delta } => {
            format!("{}{}", expr(alvo), if *delta > 0 { "++" } else { "--" })
        }
        InstrK::Retorna(Some(e)) => format!("retorna {}", expr(e)),
        InstrK::Retorna(None) => "retorna".into(),
        InstrK::Falhar(e) => format!("falhar {}", expr(e)),
        InstrK::Sustar(r) => match r {
            Some(r) => format!("sustar {}", r.nome),
            None => "sustar".into(),
        },
        InstrK::SustarValor { valor, rotulo } => match rotulo {
            Some(r) => format!("sustar {} {}", r.nome, expr(valor)),
            None => format!("sustar {}", expr(valor)),
        },
        InstrK::Continua(r) => match r {
            Some(r) => format!("continua {}", r.nome),
            None => "continua".into(),
        },
        InstrK::Importar(imp) => {
            let m = if imp.caminho {
                format!("\"{}\"", imp.modulo)
            } else {
                imp.modulo.clone()
            };
            match &imp.forma {
                FormaImportacao::Modulo(_) => format!("importar {m}"),
                FormaImportacao::Tudo(d) => format!("importar tudo como {} de {m}", d.nome),
                FormaImportacao::Nomes(v) => {
                    let nomes: Vec<String> = v
                        .iter()
                        .map(|(n, _, d)| {
                            if *n == d.nome {
                                n.clone()
                            } else {
                                format!("{n} como {}", d.nome)
                            }
                        })
                        .collect();
                    format!("importar {{ {} }} de {m}", nomes.join(", "))
                }
            }
        }
        InstrK::Exportar(dentro) => format!("exportar {}", instrucao(dentro)),
        _ => String::new(),
    }
}

pub fn alvo_texto(a: &Alvo) -> String {
    match a {
        Alvo::Nome(d) => d.nome.clone(),
        Alvo::Tupla(v, _) => {
            let p: Vec<String> = v.iter().map(alvo_texto).collect();
            format!("({})", p.join(", "))
        }
        Alvo::Vetor { itens, resto, .. } => {
            let mut p: Vec<String> = itens.iter().map(alvo_texto).collect();
            if let Some(r) = resto {
                p.push(format!("...{}", r.nome));
            }
            format!("[{}]", p.join(", "))
        }
        Alvo::Registro(campos, _) => {
            let p: Vec<String> = campos
                .iter()
                .map(|c| match &c.alvo {
                    Alvo::Nome(d) if d.nome == c.campo => c.campo.clone(),
                    a => format!("{}: {}", c.campo, alvo_texto(a)),
                })
                .collect();
            format!("{{{}}}", p.join(", "))
        }
    }
}

/// Encurta um rótulo longo demais para caber num nó.
pub fn encurtar(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let mut r: String = s.chars().take(max.saturating_sub(3)).collect();
        r.push_str("...");
        r
    }
}

/// Escapa texto para XML (SVG).
pub fn xml(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => r.push_str("&amp;"),
            '<' => r.push_str("&lt;"),
            '>' => r.push_str("&gt;"),
            '"' => r.push_str("&quot;"),
            '\'' => r.push_str("&#39;"),
            c => r.push(c),
        }
    }
    r
}

/// Identificador só com letras ASCII, dígitos e `_` (para Mermaid e PlantUML).
pub fn ident(s: &str) -> String {
    let base = gandr_diagnosticos::sem_acentos(s);
    let mut r: String = base
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    if r.is_empty() || r.starts_with(|c: char| c.is_ascii_digit()) {
        r.insert(0, '_');
    }
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    fn primeira_expr(fonte: &str) -> String {
        let r = gandr_sintaxe::analisar(fonte);
        assert!(r.diagnosticos.is_empty(), "{:?}", r.diagnosticos);
        match &r.programa.instrucoes[0].tipo {
            InstrK::Var { valor: Some(e), .. } => expr(e),
            outro => panic!("{outro:?}"),
        }
    }

    #[test]
    fn expressoes_voltam_a_texto() {
        assert_eq!(primeira_expr("var x = (1 + 2) * 3;"), "(1 + 2) * 3");
        assert_eq!(primeira_expr("var x = 2 ** 3 ** 2;"), "2 ** 3 ** 2");
        assert_eq!(primeira_expr("var x = a?.b.c ?? 0;"), "a?.b.c ?? 0");
        assert_eq!(primeira_expr("var x = \"oi ${n:.2}\";"), "\"oi ${n:.2}\"");
        assert_eq!(
            primeira_expr("var x = v.mapear(y => y * 2);"),
            "v.mapear(y => y * 2)"
        );
        assert_eq!(
            primeira_expr("var x = 0 <= i < n e não ok;"),
            "0 <= i < n e não ok"
        );
        assert_eq!(primeira_expr("var x = 1..=n;"), "1..=n");
    }
}
