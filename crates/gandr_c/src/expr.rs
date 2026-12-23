//! Expressões: cada uma vira uma expressão de C. As contas de inteiros
//! passam pelas funções do apoio que conferem estouro e divisão por zero.

use super::ordem::Operando;
use super::*;
use gandr_diagnosticos::numeros::{Faixa, Largura};
use gandr_semantica::{Receptor, METODOS, NATIVAS};

impl Gerador<'_> {
    pub(crate) fn expr(&mut self, e: &Expr) -> String {
        if self.a.para_grande.contains(&e.id) || self.a.para_decimal.contains(&e.id) {
            self.fora(e.span, "inteiroGrande e decimal");
        }
        let mut x = self.expr_k(e);
        if self.a.para_real.contains(&e.id) && self.a.tipos.get(&e.id) == Some(&Tipo::Inteiro) {
            x = format!("(double)({x})");
        }
        match self.a.faixas_valor.get(&e.id) {
            Some(&f) => self.com_faixa(f, &x, e.span),
            None => x,
        }
    }

    /// `x` conferido contra a faixa de um tipo com tamanho (`byte`, `int`,
    /// `float`...): o programa para com E3026 quando o valor não cabe.
    pub(crate) fn com_faixa(&mut self, f: Faixa, x: &str, span: Span) -> String {
        if !f.largura.confere() {
            return x.to_string();
        }
        let onde = self.onde(span);
        let nome = f.largura.nome();
        let (lo, hi) = f.largura.faixa().unwrap_or((i64::MIN, i64::MAX));
        if f.profundidade > 0 {
            let real = i32::from(f.largura.eh_real());
            return format!(
                "gd_faixa_v({x}, {}, {real}, INT64_C({lo}), INT64_C({hi}), \"{nome}\", {onde})",
                f.profundidade
            );
        }
        if f.largura.eh_real() {
            format!("gd_faixa_f({x}, {onde})")
        } else {
            format!("gd_faixa_i({x}, INT64_C({lo}), INT64_C({hi}), \"{nome}\", {onde})")
        }
    }

    /// O valor de `e` já como real, se for inteiro.
    fn real(&mut self, e: &Expr) -> String {
        let x = self.expr(e);
        if self.a.tipos.get(&e.id) == Some(&Tipo::Inteiro) && !self.a.para_real.contains(&e.id) {
            format!("(double)({x})")
        } else {
            x
        }
    }

    fn expr_k(&mut self, e: &Expr) -> String {
        let span = e.span;
        match &e.tipo {
            ExprK::Inteiro(n) => {
                if *n > i32::MAX as i64 {
                    format!("INT64_C({n})")
                } else {
                    n.to_string()
                }
            }
            ExprK::Real(r) => {
                if r.is_infinite() {
                    "INFINITY".into()
                } else {
                    format!("{r:?}")
                }
            }
            ExprK::Texto(t) => literal_c(t),
            ExprK::Caractere(c) => {
                if c.is_ascii_graphic() && *c != '\'' && *c != '\\' || *c == ' ' {
                    format!("'{c}'")
                } else {
                    format!("0x{:x}", *c as u32)
                }
            }
            ExprK::Logico(b) => if *b { "true" } else { "false" }.into(),
            ExprK::Nome(_) => {
                let x = self.nome(e);
                let t = self.tipo_expr(e);
                if classes::eh_objeto(&t) {
                    let de = self.tipo_da_variavel(e);
                    return self.como_classe(x, &de, &t);
                }
                x
            }
            ExprK::Interpolacao(partes) => {
                let mut itens = Vec::new();
                for p in partes {
                    match p {
                        ParteInterp::Texto(t) => itens.push(literal_c(t)),
                        ParteInterp::Expr { expr, casas } => {
                            let t = self.tipo_expr(expr);
                            match casas {
                                Some(c) => {
                                    let x = self.real(expr);
                                    itens.push(format!("gd_formatar_r({x}, {c})"));
                                }
                                None => {
                                    let x = self.expr(expr);
                                    self.conferir_exibivel(&t, expr.span);
                                    itens.push(self.exibir(&x, &t, false));
                                }
                            }
                        }
                    }
                }
                format!(
                    "gd_juntar({}, (gd_texto[]){{{}}})",
                    itens.len(),
                    itens.join(", ")
                )
            }
            ExprK::Vetor(itens) => {
                let t = self.tipo_expr(e);
                let Tipo::Vetor(el) = &t else {
                    self.tipo_fora(span, &t);
                    return "0".into();
                };
                let Some(campo) = celula(el) else {
                    self.tipo_fora(span, &t);
                    return "0".into();
                };
                if itens.is_empty() {
                    return "gd_vetor_novo(0)".into();
                }
                let mut v = Vec::new();
                for i in itens {
                    let x = self.expr(i);
                    let x = self.converter(i, x, Some(el));
                    v.push(format!("{{.{campo} = {x}}}"));
                }
                format!("gd_vetor_de({}, (gd_cel[]){{{}}})", v.len(), v.join(", "))
            }
            ExprK::Unaria(op, x) => {
                let t = self.tipo_expr(x);
                let v = self.expr(x);
                match (op, &t) {
                    (OpUn::Neg, Tipo::Inteiro) => {
                        let onde = self.onde(span);
                        format!("gd_neg_i({v}, {onde})")
                    }
                    (OpUn::Neg, Tipo::Real) => format!("(-{v})"),
                    (OpUn::Pos, _) => v,
                    (OpUn::Nao, _) => format!("(!{v})"),
                    (OpUn::BitNao, Tipo::Inteiro) => format!("(~{v})"),
                    _ => {
                        self.fora(span, "este operador");
                        v
                    }
                }
            }
            ExprK::Binaria(op, x, y) => {
                let tx = self.tipo_expr(x);
                let ty = self.tipo_expr(y);
                let tr = self.tipo_expr(e);
                let a = self.expr(x);
                let b = self.expr(y);
                let ops = vec![
                    self.operando(x, a, &self.tipo_em_c(x)),
                    self.operando(y, b, &self.tipo_em_c(y)),
                ];
                let (comeco, v) = self.ordenar(ops);
                let r = self.conta(*op, &v[0], &tx, &v[1], &ty, &tr, span);
                Self::depois_de(&comeco, r)
            }
            ExprK::Comparacao(primeiro, resto) => {
                if resto.len() > 1 {
                    for (_, m, s) in &resto[..resto.len() - 1] {
                        if !simples(m) {
                            self.fora(*s, "comparação encadeada com uma conta no meio");
                        }
                    }
                }
                let mut partes = Vec::new();
                let mut esq = primeiro.as_ref();
                for (op, dir, _) in resto {
                    let tl = self.tipo_expr(esq);
                    let tr = self.tipo_expr(dir);
                    let l = self.expr(esq);
                    let r = self.expr(dir);
                    let ops = vec![
                        self.operando(esq, l, &self.tipo_em_c(esq)),
                        self.operando(dir, r, &self.tipo_em_c(dir)),
                    ];
                    let (comeco, v) = self.ordenar(ops);
                    let c = self.comparar(*op, &v[0], &tl, &v[1], &tr, span);
                    partes.push(Self::depois_de(&comeco, c));
                    esq = dir;
                }
                if partes.len() == 1 {
                    partes.pop().unwrap()
                } else {
                    format!("({})", partes.join(" && "))
                }
            }
            ExprK::Logica(op, x, y) => {
                let a = self.expr(x);
                let b = self.expr(y);
                match op {
                    OpLogico::E => format!("({a} && {b})"),
                    OpLogico::Ou => format!("({a} || {b})"),
                }
            }
            ExprK::Ternario(c, x, y) => {
                let t = self.tipo_expr(e);
                let c = self.expr(c);
                let a = self.expr(x);
                let a = self.converter(x, a, Some(&t));
                let b = self.expr(y);
                let b = self.converter(y, b, Some(&t));
                format!("({c} ? {a} : {b})")
            }
            ExprK::Chamada { funcao, args } => self.chamada(e, funcao, args),
            ExprK::Membro { objeto, nome, .. } => match self.a.refs.get(&e.id) {
                Some(Ref::Nativa(i)) => self.constante_nativa(*i, span),
                Some(_) => self.fora_valor(span, "acesso a nome de módulo"),
                None => self.membro(e, objeto, nome),
            },
            ExprK::Indice(obj, idx) => {
                let to = self.tipo_expr(obj);
                let o = self.expr(obj);
                let i = self.expr(idx);
                let onde = self.onde(span);
                let ops = vec![
                    self.operando(obj, o, &to),
                    self.operando(idx, i, &Tipo::Inteiro),
                ];
                let (comeco, mut v) = self.ordenar(ops);
                let i = v.pop().unwrap_or_default();
                let o = v.pop().unwrap_or_default();
                let r = match &to {
                    Tipo::Vetor(el) if celula(el).is_some() => {
                        let x = format!("gd_vetor_pos({o}, {i}, {onde})->{}", celula(el).unwrap());
                        self.item(x, &self.tipo_expr(e))
                    }
                    Tipo::Texto if self.tipo_expr(e) == Tipo::Caractere => {
                        format!("gd_texto_pos({o}, {i}, {onde})")
                    }
                    t => {
                        self.tipo_fora(obj.span, t);
                        "0".into()
                    }
                };
                Self::depois_de(&comeco, r)
            }
            // o tipo já é conhecido na tradução; o valor só é calculado
            ExprK::TipoDe(x) => {
                let t = self.tipo_expr(x);
                let nome = match t {
                    Tipo::Inteiro => "inteiro",
                    Tipo::Real => "real",
                    Tipo::Logico => "lógico",
                    Tipo::Caractere => "caractere",
                    Tipo::Texto => "texto",
                    ref t if self.classe_de(t).is_some() => {
                        return format!("gd_nome_da_classe({})", self.expr(x));
                    }
                    _ => return self.fora_valor(span, "`tipo de` um valor que não é básico"),
                };
                let v = self.expr(x);
                format!("((void)({v}), {})", literal_c(nome))
            }
            ExprK::Lambda(_) => self.fora_valor(span, "função anônima"),
            ExprK::Dicionario(_) => self.fora_valor(span, "dicionário"),
            ExprK::Conjunto(_) => self.fora_valor(span, "conjunto"),
            ExprK::Tupla(_) => self.fora_valor(span, "tupla"),
            ExprK::Intervalo { .. } => self.fora_valor(span, "intervalo fora de `para cada`"),
            ExprK::Compreensao(_) => self.fora_valor(span, "compreensão de vetor"),
            // só um objeto pode ser nulo no C gerado
            ExprK::Nulo => "NULL".into(),
            ExprK::Desembrulhar(x) if self.classe_de(&self.tipo_expr(x)).is_some() => {
                let t = self.tipo_expr(x);
                let c = self.classes[self.classe_de(&t).unwrap()].c.clone();
                let v = self.expr(x);
                let onde = self.onde(span);
                format!("GD_OBJ({c}, {v}, NULL, {onde})")
            }
            ExprK::Coalescencia(x, y)
                if simples(x) && self.classe_de(&self.tipo_expr(x)).is_some() =>
            {
                let t = self.tipo_expr(e);
                let a = self.expr(x);
                let c = a.clone();
                let a = self.converter(x, a, Some(&t));
                let b = self.expr(y);
                let b = self.converter(y, b, Some(&t));
                format!("({c} ? {a} : {b})")
            }
            ExprK::Coalescencia(..) | ExprK::Seguro { .. } | ExprK::Desembrulhar(_) => {
                self.fora_valor(span, "valores opcionais que não são objetos")
            }
            ExprK::Novo { args, .. } => self.novo_objeto(e, args),
            ExprK::Super { .. } => self.fora_valor(span, "`super` fora de uma chamada"),
            ExprK::Eh { valor, negado, .. } => self.eh_classe(e, valor, *negado),
            ExprK::Fatia { .. } => self.fora_valor(span, "fatias (`v[i:j]`)"),
            ExprK::Grande(_) => self.fora_valor(span, "inteiroGrande"),
            ExprK::Regex { .. } => self.fora_valor(span, "expressões regulares"),
            ExprK::Laco { .. } => self.fora_valor(span, "laço usado como valor"),
            ExprK::Invalida => "0".into(),
            _ => self.fora_valor(span, "esta expressão"),
        }
    }

    /// Um elemento lido de um vetor: o de objeto é guardado como `void *`.
    pub(crate) fn item(&self, x: String, t: &Tipo) -> String {
        match self.classe_de(t) {
            Some(c) => format!("(({} *){x})", self.classes[c].c),
            None => x,
        }
    }

    pub(crate) fn fora_valor(&mut self, span: Span, o_que: &str) -> String {
        self.fora(span, o_que);
        "0".into()
    }

    fn conferir_exibivel(&mut self, t: &Tipo, span: Span) {
        if (tipo_c(t).is_none() && self.classe_de(t).is_none()) || *t == Tipo::Vazio {
            self.tipo_fora(span, t);
        }
    }

    fn nome(&mut self, e: &Expr) -> String {
        match self.a.refs.get(&e.id) {
            Some(Ref::Nativa(i)) => self.constante_nativa(*i, e.span),
            Some(Ref::Global(g)) if self.funcoes.contains_key(g) => {
                self.fora(e.span, "função usada como valor");
                "0".into()
            }
            r => match self.nome_ref(r) {
                Some(n) => n,
                None => {
                    self.fora(e.span, "este nome");
                    "0".into()
                }
            },
        }
    }

    /// O tipo com que a variável foi declarada (dentro de `se x é Filha`, o
    /// tipo do nome é outro).
    fn tipo_da_variavel(&self, e: &Expr) -> Tipo {
        let t = match self.a.refs.get(&e.id) {
            Some(Ref::Local(id)) => self.a.tipos_decl.get(id).cloned(),
            Some(Ref::Global(g)) => self
                .a
                .globais_decl
                .iter()
                .find(|(_, x)| *x == g)
                .and_then(|(id, _)| self.a.tipos_decl.get(id).cloned()),
            _ => None,
        };
        t.unwrap_or_else(|| self.tipo_expr(e))
    }

    fn constante_nativa(&mut self, i: u32, span: Span) -> String {
        let nome = NATIVAS[i as usize].nome;
        match nome {
            "matematica.pi" => format!("{:?}", std::f64::consts::PI),
            "matematica.e" => format!("{:?}", std::f64::consts::E),
            "matematica.infinito" => "INFINITY".into(),
            "inteiro.maximo" => "INT64_MAX".into(),
            "inteiro.minimo" => "INT64_MIN".into(),
            n if limite_c(n).is_some() => limite_c(n).unwrap(),
            _ => {
                self.biblioteca_fora(span, nome);
                "0".into()
            }
        }
    }

    /// Uma conta entre dois valores já traduzidos.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn conta(
        &mut self,
        op: OpBin,
        a: &str,
        ta: &Tipo,
        b: &str,
        tb: &Tipo,
        tr: &Tipo,
        span: Span,
    ) -> String {
        let onde = self.onde(span);
        let inteiros = *ta == Tipo::Inteiro && *tb == Tipo::Inteiro;
        let numeros =
            matches!(ta, Tipo::Inteiro | Tipo::Real) && matches!(tb, Tipo::Inteiro | Tipo::Real);
        let ra = if *ta == Tipo::Inteiro {
            format!("(double){a}")
        } else {
            a.to_string()
        };
        let rb = if *tb == Tipo::Inteiro {
            format!("(double){b}")
        } else {
            b.to_string()
        };
        match op {
            OpBin::Soma if *ta == Tipo::Texto && *tb == Tipo::Texto => {
                format!("gd_concat({a}, {b})")
            }
            // como em C# e Java, `/` entre dois inteiros é a divisão inteira
            OpBin::Div if numeros && !inteiros => format!("gd_div_r({ra}, {rb}, {onde})"),
            _ if inteiros && *tr != Tipo::Real => match op {
                OpBin::Soma => format!("gd_soma_i({a}, {b}, {onde})"),
                OpBin::Sub => format!("gd_sub_i({a}, {b}, {onde})"),
                OpBin::Mul => format!("gd_mul_i({a}, {b}, {onde})"),
                OpBin::Div | OpBin::DivInt => format!("gd_divint_i({a}, {b}, {onde})"),
                OpBin::Resto => format!("gd_resto_i({a}, {b}, {onde})"),
                OpBin::Pot => format!("gd_pot_i({a}, {b}, {onde})"),
                OpBin::BitE => format!("({a} & {b})"),
                OpBin::BitOu => format!("({a} | {b})"),
                OpBin::BitXou => format!("({a} ^ {b})"),
                OpBin::DeslEsq => format!("gd_desl_esq({a}, {b}, {onde})"),
                OpBin::DeslDir => format!("gd_desl_dir({a}, {b}, {onde})"),
                _ => {
                    self.fora(span, "este operador");
                    "0".into()
                }
            },
            OpBin::Soma if numeros => format!("({ra} + {rb})"),
            OpBin::Sub if numeros => format!("({ra} - {rb})"),
            OpBin::Mul if numeros => format!("({ra} * {rb})"),
            OpBin::Resto if numeros => format!("gd_resto_r({ra}, {rb}, {onde})"),
            OpBin::Pot if numeros => format!("pow({ra}, {rb})"),
            _ => {
                self.fora(
                    span,
                    &format!("o operador `{}` entre {ta} e {tb}", simbolo(op)),
                );
                "0".into()
            }
        }
    }

    fn comparar(
        &mut self,
        op: OpCmp,
        l: &str,
        tl: &Tipo,
        r: &str,
        tr: &Tipo,
        span: Span,
    ) -> String {
        let simbolo = match op {
            OpCmp::Igual => "==",
            OpCmp::Diferente => "!=",
            OpCmp::Menor => "<",
            OpCmp::MenorIgual => "<=",
            OpCmp::Maior => ">",
            OpCmp::MaiorIgual => ">=",
            _ => {
                self.fora(span, "`em` e `contem`");
                return "false".into();
            }
        };
        let basico = |t: &Tipo| {
            matches!(
                t,
                Tipo::Inteiro | Tipo::Real | Tipo::Caractere | Tipo::Logico
            )
        };
        if basico(tl) && basico(tr) {
            return format!("({l} {simbolo} {r})");
        }
        if *tl == Tipo::Texto && *tr == Tipo::Texto {
            return match op {
                OpCmp::Igual => format!("gd_texto_igual({l}, {r})"),
                OpCmp::Diferente => format!("(!gd_texto_igual({l}, {r}))"),
                _ => format!("(strcmp({l}, {r}) {simbolo} 0)"),
            };
        }
        if let (Tipo::Vetor(a), Tipo::Vetor(b)) = (tl, tr) {
            if a == b && matches!(op, OpCmp::Igual | OpCmp::Diferente) && celula(a).is_some() {
                let f = self.igual_vetor(a);
                let neg = if op == OpCmp::Diferente { "!" } else { "" };
                return format!("({neg}{f}({l}, {r}))");
            }
        }
        let ponteiro = |t: &Tipo| *t == Tipo::Nulo || self.classe_de(t).is_some();
        if ponteiro(tl) && ponteiro(tr) && matches!(op, OpCmp::Igual | OpCmp::Diferente) {
            // o mesmo objeto, como o `==` do Gandr entre objetos
            return format!("((const void *){l} {simbolo} (const void *){r})");
        }
        self.fora(span, &format!("comparar {tl} com {tr}"));
        "false".into()
    }

    /// Gera (uma vez) a função que compara dois vetores de `el`, item a item.
    fn igual_vetor(&mut self, el: &Tipo) -> String {
        let chave = format!("igual_vetor_{}", chave_tipo(el));
        let nome = format!("gd_{chave}");
        if self.exibidores.contains_key(&chave) {
            return nome;
        }
        self.exibidores.insert(chave.clone(), String::new());
        let campo = celula(el).unwrap_or('i');
        let (x, y) = (format!("a->d[i].{campo}"), format!("b->d[i].{campo}"));
        let item = match el {
            Tipo::Texto => format!("gd_texto_igual({x}, {y})"),
            Tipo::Vetor(inner) => {
                let f = self.igual_vetor(inner);
                format!("{f}({x}, {y})")
            }
            _ => format!("{x} == {y}"),
        };
        let mut f = String::new();
        let _ = writeln!(
            f,
            "/* compara dois vetores item a item, como o `==` do Gandr */"
        );
        let _ = writeln!(f, "static bool {nome}(gd_vetor *a, gd_vetor *b) {{");
        let _ = writeln!(f, "    int64_t i;");
        let _ = writeln!(f, "    if (a == b) return true;");
        let _ = writeln!(f, "    if (a->n != b->n) return false;");
        let _ = writeln!(f, "    for (i = 0; i < a->n; i++)");
        let _ = writeln!(f, "        if (!({item})) return false;");
        let _ = writeln!(f, "    return true;");
        let _ = writeln!(f, "}}");
        self.apoio_pronto(chave, f);
        nome
    }

    /// Gera (uma vez) a função `contém` de um vetor de `el`.
    fn contem_vetor(&mut self, el: &Tipo, span: Span) -> String {
        let chave = format!("contem_vetor_{}", chave_tipo(el));
        let nome = format!("gd_{chave}");
        if self.exibidores.contains_key(&chave) {
            return nome;
        }
        let tc = self.tipo_c(el, span);
        self.exibidores.insert(chave.clone(), String::new());
        let campo = celula(el).unwrap_or('i');
        let x = format!("v->d[i].{campo}");
        let item = match el {
            Tipo::Texto => format!("gd_texto_igual({x}, x)"),
            Tipo::Vetor(inner) => {
                let f = self.igual_vetor(inner);
                format!("{f}({x}, x)")
            }
            _ => format!("{x} == x"),
        };
        let mut f = String::new();
        let _ = writeln!(f, "/* vetor.contem(x) */");
        let _ = writeln!(f, "static bool {nome}(gd_vetor *v, {} x) {{", junto(&tc));
        let _ = writeln!(f, "    int64_t i;");
        let _ = writeln!(f, "    for (i = 0; i < v->n; i++)");
        let _ = writeln!(f, "        if ({item}) return true;");
        let _ = writeln!(f, "    return false;");
        let _ = writeln!(f, "}}");
        self.apoio_pronto(chave, f);
        nome
    }

    // ----- chamadas -----------------------------------------------------------------

    fn chamada(&mut self, e: &Expr, funcao: &Expr, args: &[Arg]) -> String {
        if let Some(r) = args.iter().find_map(|a| a.espalhar) {
            return self.fora_valor(r, "argumento espalhado (`...v`)");
        }
        if let Some(&m) = self.a.metodos.get(&e.id) {
            let ExprK::Membro { objeto, .. } = &funcao.tipo else {
                self.fora(e.span, "esta chamada");
                return "0".into();
            };
            return self.metodo(e, objeto, m, args);
        }
        if self.a.chamadas_extensao.contains_key(&e.id) {
            self.fora(e.span, "métodos de extensão");
            return "0".into();
        }
        if let Some(x) = self.chamada_poo(e, funcao, args) {
            return x;
        }
        match self.a.refs.get(&funcao.id).cloned() {
            Some(Ref::Nativa(i)) => self.nativa(e, NATIVAS[i as usize].nome, args),
            Some(Ref::Global(g)) if self.funcoes.contains_key(&g) => {
                let nome = self.funcoes[&g].nome.clone();
                let f = self.funcoes[&g].funcao.clone();
                let ops = self.valores(e, &f.params, args);
                let (comeco, v) = self.ordenar(ops);
                Self::depois_de(&comeco, format!("{nome}({})", v.join(", ")))
            }
            _ => {
                self.fora(e.span, "chamada de função guardada em variável");
                "0".into()
            }
        }
    }

    /// Os argumentos na ordem dos parâmetros, com os valores padrão.
    pub(crate) fn valores(&mut self, e: &Expr, params: &[Param], args: &[Arg]) -> Vec<Operando> {
        let mut ordem: Vec<FonteArg> = match self.a.args.get(&e.id) {
            Some(o) => o.clone(),
            None => (0..params.len())
                .map(|i| {
                    if i < args.len() {
                        FonteArg::Arg(i)
                    } else {
                        FonteArg::Ausente
                    }
                })
                .collect(),
        };
        // os que faltam no fim também ficam com o valor padrão
        while ordem.len() < params.len() {
            ordem.push(FonteArg::Ausente);
        }
        let mut valores = Vec::new();
        for (j, fonte) in ordem.iter().enumerate() {
            let destino = params.get(j).map(|p| self.tipo_decl(&p.decl));
            match fonte {
                FonteArg::Arg(i) => {
                    let a = &args[*i].valor;
                    let x = self.expr(a);
                    let x = self.converter(a, x, destino.as_ref());
                    let t = destino.unwrap_or_else(|| self.tipo_expr(a));
                    valores.push(self.operando(a, x, &t));
                }
                FonteArg::Ausente => match params.get(j).and_then(|p| p.padrao.as_ref()) {
                    Some(p) if literal(p) => {
                        let x = self.expr(p);
                        let x = self.converter(p, x, destino.as_ref());
                        valores.push(self.operando(p, x, &destino.unwrap_or(Tipo::Erro)));
                    }
                    _ => {
                        self.fora(e.span, "valor padrão que não é um literal");
                        valores.push(self.operando(e, "0".into(), &Tipo::Inteiro));
                    }
                },
            }
        }
        valores
    }

    /// O receptor (quando há) e os argumentos sem nome e com nome, já
    /// traduzidos, com o começo que os calcula na ordem do Gandr.
    fn argumentos(&mut self, objeto: Option<&Expr>, args: &[Arg], ordem: bool) -> Argumentos {
        let mut pos = Vec::new();
        let mut nomeados = Vec::new();
        let mut ops = Vec::new();
        for e in objeto.into_iter().chain(args.iter().map(|a| &a.valor)) {
            let x = self.expr(e);
            let t = self.tipo_em_c(e);
            ops.push(self.operando(e, x, &t));
        }
        let (comeco, v) = if ordem {
            self.ordenar(ops)
        } else {
            (String::new(), ops.into_iter().map(|o| o.x).collect())
        };
        let mut v = v.into_iter();
        let receptor = objeto.and_then(|_| v.next()).unwrap_or_default();
        for (a, x) in args.iter().zip(v) {
            match &a.nome {
                None => pos.push((x, self.tipo_expr(&a.valor), a.valor.span)),
                Some((n, _)) => nomeados.push((sem_acentos(n), x)),
            }
        }
        Argumentos {
            comeco,
            receptor,
            pos,
            nomeados,
        }
    }

    /// O tipo que a expressão já traduzida tem no C (o inteiro que o
    /// verificador mandou virar real já virou).
    pub(crate) fn tipo_em_c(&self, e: &Expr) -> Tipo {
        if self.a.para_real.contains(&e.id) && self.a.tipos.get(&e.id) == Some(&Tipo::Inteiro) {
            Tipo::Real
        } else {
            self.tipo_expr(e)
        }
    }

    fn nativa(&mut self, e: &Expr, nome: &str, args: &[Arg]) -> String {
        // o `escreva` arma a lista dos textos, que o C já calcula na ordem
        let a = self.argumentos(None, args, nome != "escreva");
        let x = self.nativa_com(e, nome, a.pos, a.nomeados);
        Self::depois_de(&a.comeco, x)
    }

    fn nativa_com(
        &mut self,
        e: &Expr,
        nome: &str,
        pos: Vec<ArgC>,
        nomeados: Vec<(String, String)>,
    ) -> String {
        let span = e.span;
        let onde = self.onde(span);
        let um = |pos: &[(String, Tipo, Span)]| pos.first().cloned();
        let mensagem = |pos: &[(String, Tipo, Span)]| {
            pos.first()
                .map(|p| p.0.clone())
                .unwrap_or_else(|| "NULL".into())
        };
        match nome {
            "escreva" => {
                let mut sep = "\" \"".to_string();
                let mut fim = "\"\\n\"".to_string();
                for (n, x) in &nomeados {
                    match n.as_str() {
                        "separador" => sep = x.clone(),
                        "fim" => fim = x.clone(),
                        _ => {}
                    }
                }
                if pos.is_empty() {
                    return format!("gd_escreva(0, NULL, {sep}, {fim})");
                }
                let mut partes = Vec::new();
                for (x, t, s) in &pos {
                    self.conferir_exibivel(t, *s);
                    partes.push(self.exibir(x, t, false));
                }
                format!(
                    "gd_escreva({}, (gd_texto[]){{{}}}, {sep}, {fim})",
                    partes.len(),
                    partes.join(", ")
                )
            }
            "leia" => format!("gd_leia({}, {onde})", mensagem(&pos)),
            "leia.inteiro" => format!("gd_leia_inteiro({}, {onde})", mensagem(&pos)),
            "leia.real" => format!("gd_leia_real({}, {onde})", mensagem(&pos)),
            "tamanho" => match um(&pos) {
                Some((x, Tipo::Texto, _)) => format!("gd_texto_tamanho({x})"),
                Some((x, Tipo::Vetor(_), _)) => format!("({x})->n"),
                Some((_, t, s)) => {
                    self.tipo_fora(s, &t);
                    "0".into()
                }
                None => "0".into(),
            },
            "texto" => match um(&pos) {
                Some((x, t, s)) => {
                    self.conferir_exibivel(&t, s);
                    self.exibir(&x, &t, false)
                }
                None => "\"\"".into(),
            },
            "inteiro" => match um(&pos) {
                Some((x, Tipo::Inteiro, _)) => x,
                Some((x, Tipo::Real, _)) => format!("gd_real_para_inteiro({x}, {onde})"),
                Some((x, Tipo::Caractere, _)) => {
                    format!("gd_inteiro_de_texto(gd_car_texto({x}), {onde})")
                }
                Some((x, Tipo::Texto, _)) => format!("gd_inteiro_de_texto({x}, {onde})"),
                Some((_, t, s)) => {
                    self.tipo_fora(s, &t);
                    "0".into()
                }
                None => "0".into(),
            },
            n if Largura::do_nome(n).is_some() => {
                let l = Largura::do_nome(n).unwrap();
                let x = match (um(&pos), l.eh_real()) {
                    (Some((x, Tipo::Inteiro, _)), false) => x,
                    (Some((x, Tipo::Real, _)), false) => {
                        format!("gd_real_para_inteiro({x}, {onde})")
                    }
                    (Some((x, Tipo::Caractere, _)), false) => {
                        format!("gd_inteiro_de_texto(gd_car_texto({x}), {onde})")
                    }
                    (Some((x, Tipo::Texto, _)), false) => {
                        format!("gd_inteiro_de_texto({x}, {onde})")
                    }
                    (Some((x, Tipo::Inteiro, _)), true) => format!("(double)({x})"),
                    (Some((x, Tipo::Real, _)), true) => x,
                    (Some((x, Tipo::Texto, _)), true) => format!("gd_real_de_texto({x}, {onde})"),
                    (Some((_, t, s)), _) => {
                        self.tipo_fora(s, &t);
                        "0".into()
                    }
                    (None, _) => "0".into(),
                };
                self.com_faixa(
                    Faixa {
                        largura: l,
                        profundidade: 0,
                    },
                    &x,
                    span,
                )
            }
            "real" => match um(&pos) {
                Some((x, Tipo::Inteiro, _)) => format!("(double)({x})"),
                Some((x, Tipo::Real, _)) => x,
                Some((x, Tipo::Texto, _)) => format!("gd_real_de_texto({x}, {onde})"),
                Some((_, t, s)) => {
                    self.tipo_fora(s, &t);
                    "0".into()
                }
                None => "0.0".into(),
            },
            "absoluto" | "matematica.absoluto" => match um(&pos) {
                Some((x, Tipo::Inteiro, _)) if nome == "absoluto" => {
                    format!("gd_abs_i({x}, {onde})")
                }
                Some((x, Tipo::Inteiro, _)) => format!("fabs((double)({x}))"),
                Some((x, _, _)) => format!("fabs({x})"),
                None => "0".into(),
            },
            "raiz" | "matematica.raiz" => match um(&pos) {
                Some((x, t, _)) => format!("gd_raiz({}, {onde})", como_real(&x, &t)),
                None => "0".into(),
            },
            "potencia" | "matematica.potencia" if pos.len() == 2 => format!(
                "pow({}, {})",
                como_real(&pos[0].0, &pos[0].1),
                como_real(&pos[1].0, &pos[1].1)
            ),
            "maximo" | "minimo" if pos.len() == 2 && nomeados.is_empty() => {
                let f = if nome == "maximo" {
                    "gd_maior"
                } else {
                    "gd_menor"
                };
                let tr = self.tipo_expr(e);
                match tr {
                    Tipo::Inteiro => format!("{f}_i({}, {})", pos[0].0, pos[1].0),
                    Tipo::Real => format!(
                        "{f}_r({}, {})",
                        como_real(&pos[0].0, &pos[0].1),
                        como_real(&pos[1].0, &pos[1].1)
                    ),
                    _ => {
                        self.biblioteca_fora(span, nome);
                        "0".into()
                    }
                }
            }
            "matematica.seno"
            | "matematica.cosseno"
            | "matematica.tangente"
            | "matematica.log"
            | "matematica.log10"
            | "matematica.exp" => {
                let f = match nome {
                    "matematica.seno" => "sin",
                    "matematica.cosseno" => "cos",
                    "matematica.tangente" => "tan",
                    "matematica.log" => "log",
                    "matematica.log10" => "log10",
                    _ => "exp",
                };
                match um(&pos) {
                    Some((x, t, _)) => format!("{f}({})", como_real(&x, &t)),
                    None => "0".into(),
                }
            }
            "matematica.piso" | "matematica.teto" => {
                let f = if nome == "matematica.piso" {
                    "floor"
                } else {
                    "ceil"
                };
                match um(&pos) {
                    Some((x, t, _)) => {
                        format!("gd_real_para_inteiro({f}({}), {onde})", como_real(&x, &t))
                    }
                    None => "0".into(),
                }
            }
            "caractere" => match um(&pos) {
                Some((x, _, _)) => format!("(gd_car)({x})"),
                None => "0".into(),
            },
            "vetor" if pos.len() == 2 => {
                let t = self.tipo_expr(e);
                match &t {
                    Tipo::Vetor(el)
                        if matches!(
                            **el,
                            Tipo::Inteiro
                                | Tipo::Real
                                | Tipo::Logico
                                | Tipo::Caractere
                                | Tipo::Texto
                        ) =>
                    {
                        let campo = celula(el).unwrap();
                        let v = if **el == Tipo::Real {
                            como_real(&pos[1].0, &pos[1].1)
                        } else {
                            pos[1].0.clone()
                        };
                        format!(
                            "gd_vetor_repetido({}, (gd_cel){{.{campo} = {v}}}, {onde})",
                            pos[0].0
                        )
                    }
                    Tipo::Vetor(el) if matches!(**el, Tipo::Vetor(_)) && celula(el).is_some() => {
                        format!(
                            "gd_vetor_repetido_v({}, {}, {}, {onde})",
                            pos[0].0,
                            pos[1].0,
                            profundidade(el)
                        )
                    }
                    _ => {
                        self.biblioteca_fora(span, "vetor (com elementos que não são básicos)");
                        "0".into()
                    }
                }
            }
            _ => {
                self.biblioteca_fora(span, nome);
                "0".into()
            }
        }
    }

    fn metodo(&mut self, e: &Expr, objeto: &Expr, m: u32, args: &[Arg]) -> String {
        let def = &METODOS[m as usize];
        let span = e.span;
        let onde = self.onde(span);
        let to = self.tipo_expr(objeto);
        let a = self.argumentos(Some(objeto), args, true);
        let (o, pos, nomeados) = (a.receptor, a.pos, a.nomeados);
        let campo = match &to {
            Tipo::Vetor(el) => celula(el),
            _ => None,
        };
        if !nomeados.is_empty() {
            self.biblioteca_fora(
                span,
                &format!(
                    "{}.{} com argumentos nomeados",
                    def.receptor.nome(),
                    def.nome
                ),
            );
            return "0".into();
        }
        let x = match (def.receptor, def.nome, pos.len()) {
            (Receptor::Vetor, "tamanho", 0) => format!("({o})->n"),
            (Receptor::Texto, "tamanho", 0) => format!("gd_texto_tamanho({o})"),
            (Receptor::Vetor, "vazio", 0) => format!("(({o})->n == 0)"),
            (Receptor::Texto, "vazio", 0) => format!("(({o})[0] == 0)"),
            (Receptor::Vetor, "adicionar", 1) if campo.is_some() => {
                let el = match &to {
                    Tipo::Vetor(el) => (**el).clone(),
                    _ => Tipo::Erro,
                };
                let x = if el == Tipo::Real {
                    como_real(&pos[0].0, &pos[0].1)
                } else {
                    pos[0].0.clone()
                };
                format!(
                    "gd_vetor_adicionar({o}, (gd_cel){{.{} = {x}}})",
                    campo.unwrap()
                )
            }
            (Receptor::Vetor, "removerUltimo", 0) if campo.is_some() => {
                let x = format!("gd_vetor_remover_ultimo({o}, {onde}).{}", campo.unwrap());
                self.item(x, &self.tipo_expr(e))
            }
            (Receptor::Vetor, "ultimo", 0) if campo.is_some() => {
                let x = format!("gd_vetor_ultimo({o}, {onde})->{}", campo.unwrap());
                self.item(x, &self.tipo_expr(e))
            }
            (Receptor::Vetor, "primeiro", 0) if campo.is_some() => {
                let x = format!("gd_vetor_pos({o}, 0, {onde})->{}", campo.unwrap());
                self.item(x, &self.tipo_expr(e))
            }
            (Receptor::Vetor, "trocar", 2) => {
                format!("gd_vetor_trocar({o}, {}, {}, {onde})", pos[0].0, pos[1].0)
            }
            (Receptor::Inteiro, "ePar", 0) => format!("(({o}) % 2 == 0)"),
            (Receptor::Inteiro, "eImpar", 0) => format!("(({o}) % 2 != 0)"),
            (Receptor::Inteiro, "absoluto", 0) => format!("gd_abs_i({o}, {onde})"),
            (Receptor::Real, "absoluto", 0) => format!("fabs({o})"),
            (Receptor::Caractere, "codigo", 0) => format!("(int64_t)({o})"),
            (Receptor::Texto, "repetir", 1) => {
                format!("gd_texto_repetir({o}, {}, {onde})", pos[0].0)
            }
            (Receptor::Texto, "maiusculo", 0) => format!("gd_texto_caixa({o}, true)"),
            (Receptor::Texto, "minusculo", 0) => format!("gd_texto_caixa({o}, false)"),
            (Receptor::Texto, "contem" | "inclui", 1) if pos[0].1 == Tipo::Texto => {
                format!("(strstr({o}, {}) != NULL)", pos[0].0)
            }
            (Receptor::Texto, "comecaCom", 1) => format!("gd_texto_comeca({o}, {})", pos[0].0),
            (Receptor::Texto, "terminaCom", 1) => format!("gd_texto_termina({o}, {})", pos[0].0),
            (Receptor::Vetor, "contem" | "inclui", 1) if campo.is_some() => {
                let el = match &to {
                    Tipo::Vetor(el) => (**el).clone(),
                    _ => Tipo::Erro,
                };
                let f = self.contem_vetor(&el, span);
                format!("{f}({o}, {})", pos[0].0)
            }
            _ => {
                self.biblioteca_fora(span, &format!("{}.{}", def.receptor.nome(), def.nome));
                "0".into()
            }
        };
        Self::depois_de(&a.comeco, x)
    }
}

use gandr_semantica::FonteArg;

/// Um argumento já traduzido: o C, o tipo e onde está no fonte.
type ArgC = (String, Tipo, Span);

struct Argumentos {
    comeco: String,
    receptor: String,
    pos: Vec<ArgC>,
    nomeados: Vec<(String, String)>,
}

fn como_real(x: &str, t: &Tipo) -> String {
    if *t == Tipo::Inteiro {
        format!("(double)({x})")
    } else {
        x.to_string()
    }
}

/// Expressão sem efeitos que pode ser repetida no C (nome ou literal).
fn simples(e: &Expr) -> bool {
    match &e.tipo {
        ExprK::Nome(_)
        | ExprK::Inteiro(_)
        | ExprK::Real(_)
        | ExprK::Texto(_)
        | ExprK::Caractere(_)
        | ExprK::Logico(_) => true,
        ExprK::Unaria(OpUn::Neg, x) => matches!(x.tipo, ExprK::Inteiro(_) | ExprK::Real(_)),
        _ => false,
    }
}

/// Literal (o valor padrão de um parâmetro precisa ser um).
pub(crate) fn literal(e: &Expr) -> bool {
    !matches!(e.tipo, ExprK::Nome(_)) && simples(e)
}

fn simbolo(op: OpBin) -> &'static str {
    match op {
        OpBin::Soma => "+",
        OpBin::Sub => "-",
        OpBin::Mul => "*",
        OpBin::Div => "/",
        OpBin::DivInt => "\\",
        OpBin::Resto => "%",
        OpBin::Pot => "**",
        OpBin::BitE => "&",
        OpBin::BitOu => "|",
        OpBin::BitXou => "^",
        OpBin::DeslEsq => "<<",
        OpBin::DeslDir => ">>",
        OpBin::Coalescencia => "??",
    }
}

/// Quantos níveis de vetor há em `t` (`inteiro[][]` tem dois).
fn profundidade(t: &Tipo) -> usize {
    match t {
        Tipo::Vetor(el) => 1 + profundidade(el),
        _ => 0,
    }
}

/// `int.máximo`, `byte.mínimo`, `float.máximo`... como constante de C.
fn limite_c(nome: &str) -> Option<String> {
    let (tipo, campo) = nome.split_once('.')?;
    let l = Largura::do_nome(tipo)?;
    let maximo = match campo {
        "maximo" => true,
        "minimo" => false,
        _ => return None,
    };
    Some(match l.faixa() {
        Some((a, b)) => format!("INT64_C({})", if maximo { b } else { a }),
        None => match (l, maximo) {
            (Largura::Float, true) => "3.4028234663852886e38".into(),
            (Largura::Float, false) => "(-3.4028234663852886e38)".into(),
            (Largura::Double, true) => "1.7976931348623157e308".into(),
            (Largura::Double, false) => "(-1.7976931348623157e308)".into(),
            (_, true) => "INT64_MAX".into(),
            (_, false) => "INT64_MIN".into(),
        },
    })
}
