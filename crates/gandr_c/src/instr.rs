//! Instruções: cada uma vira uma ou mais linhas de C, depois de um
//! comentário com a linha do programa.

use super::*;

impl Gerador<'_> {
    pub(crate) fn instrucoes(&mut self, instrs: &[Instr]) {
        for i in instrs {
            self.instrucao(i);
        }
    }

    fn bloco(&mut self, b: &Bloco) {
        self.nivel += 1;
        self.instrucoes(&b.instrucoes);
        self.nivel -= 1;
    }

    pub(crate) fn instrucao(&mut self, i: &Instr) {
        if !matches!(i.tipo, InstrK::Bloco(_)) {
            self.comentar(i.span);
        }
        match &i.tipo {
            InstrK::Var { alvo, valor, .. } => self.var(alvo, valor.as_ref(), i.span),
            InstrK::Expr(e) => {
                let v = self.expr(e);
                self.linha(&format!("{v};"));
            }
            InstrK::Atribuicao {
                alvo, op, valor, ..
            } => match (&alvo.tipo, &valor.tipo, op) {
                (ExprK::Tupla(alvos), ExprK::Tupla(valores), None)
                    if alvos.len() == valores.len() =>
                {
                    self.atribuicao_multipla(alvos, valores)
                }
                _ => self.atribuicao(alvo, *op, valor),
            },
            InstrK::Incremento { alvo, delta } => {
                let um = Expr {
                    id: Id::MAX,
                    tipo: ExprK::Inteiro(delta.abs()),
                    span: i.span,
                };
                let op = if *delta >= 0 { OpBin::Soma } else { OpBin::Sub };
                self.atribuicao_com(alvo, Some(op), &um, Tipo::Inteiro);
            }
            InstrK::Se { cond, entao, senao } => {
                let c = self.condicao(cond);
                self.linha(&format!("if ({c}) {{"));
                self.bloco(entao);
                let mut resto = senao.as_deref();
                while let Some(r) = resto {
                    match &r.tipo {
                        InstrK::Se { cond, entao, senao } => {
                            let c = self.condicao(cond);
                            self.linha(&format!("}} else if ({c}) {{"));
                            self.bloco(entao);
                            resto = senao.as_deref();
                        }
                        InstrK::Bloco(b) => {
                            self.linha("} else {");
                            self.bloco(b);
                            resto = None;
                        }
                        _ => {
                            self.linha("} else {");
                            self.nivel += 1;
                            self.instrucao(r);
                            self.nivel -= 1;
                            resto = None;
                        }
                    }
                }
                self.linha("}");
            }
            InstrK::Enquanto {
                cond,
                corpo,
                rotulo,
            } => {
                let c = self.condicao(cond);
                self.linha(&format!("while ({c}) {{"));
                self.corpo_laco(corpo, rotulo.as_ref());
                self.linha("}");
                self.fim_laco(rotulo.as_ref());
            }
            InstrK::Fazer {
                corpo,
                cond,
                rotulo,
            } => {
                self.linha("do {");
                self.corpo_laco(corpo, rotulo.as_ref());
                let c = self.condicao(cond);
                self.linha(&format!("}} while ({c});"));
                self.fim_laco(rotulo.as_ref());
            }
            InstrK::Repita {
                corpo,
                cond,
                rotulo,
            } => {
                self.linha("do {");
                self.corpo_laco(corpo, rotulo.as_ref());
                let c = self.condicao(cond);
                self.linha(&format!("}} while (!({c}));"));
                self.fim_laco(rotulo.as_ref());
            }
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                corpo,
                rotulo,
            } => self.para_numerico(
                var,
                inicio,
                fim,
                passo.as_ref(),
                corpo,
                rotulo.as_ref(),
                i.span,
            ),
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                rotulo,
                ..
            } => self.para_cada(alvo, iteravel, corpo, rotulo.as_ref()),
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                rotulo,
            } => {
                self.linha("{");
                self.nivel += 1;
                if let Some(ini) = inicio {
                    self.instrucao(ini);
                }
                let c = match cond {
                    Some(c) => self.condicao(c),
                    None => "true".into(),
                };
                self.linha(&format!("while ({c}) {{"));
                // `continua` precisa passar pelo passo: vira um goto para cá
                let continua = match rotulo {
                    Some(r) => format!("{}_continua", self.rotulo_c(&r.nome)),
                    None => self.temporario("proximo"),
                };
                self.rotulos.push(Some(continua.clone()));
                self.bloco(corpo);
                self.linha(&format!("{continua}:;"));
                if let Some(p) = passo {
                    self.nivel += 1;
                    self.instrucao(p);
                    self.nivel -= 1;
                }
                self.rotulos.pop();
                self.linha("}");
                self.fim_laco(rotulo.as_ref());
                self.nivel -= 1;
                self.linha("}");
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => self.escolha(valor, casos, padrao.as_ref()),
            InstrK::Retorna(v) => match (v, self.retorno.clone()) {
                (_, None) => self.fora(i.span, "`retorna` fora de função"),
                (Some(v), Some(t)) if !matches!(t, Tipo::Vazio | Tipo::Nunca) => {
                    let x = self.expr(v);
                    let x = self.converter(v, x, Some(&t));
                    self.linha(&format!("return {x};"));
                }
                (Some(v), _) => {
                    let x = self.expr(v);
                    self.linha(&format!("{x};"));
                    self.linha("return;");
                }
                (None, _) => self.linha("return;"),
            },
            InstrK::Sustar(r) => match r {
                None => self.linha("break;"),
                Some(r) => {
                    let n = self.rotulo_c(&r.nome);
                    self.linha(&format!("goto {n}_fim;"));
                }
            },
            InstrK::Continua(r) => match r {
                None => match self.rotulos.last() {
                    // num `para` estilo C, `continue` pularia o passo
                    Some(Some(n)) => {
                        let n = n.clone();
                        self.linha(&format!("goto {n};"));
                    }
                    _ => self.linha("continue;"),
                },
                Some(r) => {
                    let n = self.rotulo_c(&r.nome);
                    self.linha(&format!("goto {n}_continua;"));
                }
            },
            // `var a, b = 1, 2` chega como um bloco sem lugar no texto: não abre escopo
            InstrK::Bloco(b) if b.span.inicio == 0 && b.span.fim == 0 => {
                self.instrucoes(&b.instrucoes)
            }
            InstrK::Bloco(b) => {
                self.linha("{");
                self.bloco(b);
                self.linha("}");
            }
            InstrK::Funcao(f) => self.fora(f.span, "função dentro de outra função"),
            // as classes já saíram em `gerar_classes`; aqui só os membros estáticos
            InstrK::Classe(c) => {
                if self.classes.contains_key(&c.nome.nome) {
                    self.iniciar_estaticos(c);
                }
            }
            // `importar matemática` só libera os nomes da biblioteca
            InstrK::Importar(imp)
                if !imp.caminho
                    && gandr_semantica::nativas::MODULOS_PADRAO
                        .iter()
                        .any(|m| sem_acentos(m) == sem_acentos(&imp.modulo)) => {}
            InstrK::Importar(_) | InstrK::Exportar(_) => {
                self.fora(i.span, "importar e exportar módulos")
            }
            InstrK::Falhar(e) => self.falhar(e, i.span),
            InstrK::Tente { .. } => self.fora(i.span, "exceções (`tente`)"),
            InstrK::ApelidoTipo { .. } => {}
            InstrK::Externo(_) => self.fora(i.span, "`externo`"),
            InstrK::Assercao { cond, mensagem } => {
                let c = self.expr(cond);
                let onde = self.onde(i.span);
                self.linha(&format!("if (!({})) {{", tirar_parenteses(&c)));
                self.nivel += 1;
                match mensagem {
                    Some(m) => {
                        let t = self.tipo_expr(m);
                        let x = self.expr(m);
                        let x = self.exibir(&x, &t, false);
                        self.linha(&format!(
                            "gd_falhar(\"E3040\", {onde}, \"asserção falhou: %s\", {x});"
                        ));
                    }
                    None => self.linha(&format!(
                        "gd_falhar(\"E3040\", {onde}, \"asserção falhou\");"
                    )),
                }
                self.nivel -= 1;
                self.linha("}");
            }
            InstrK::SustarValor { .. } => self.fora(i.span, "`sustar` com valor"),
            InstrK::Tendo { .. } => self.fora(i.span, "`tendo`"),
            InstrK::Invalida => {}
            _ => self.fora(i.span, "esta instrução"),
        }
    }

    fn var(&mut self, alvo: &Alvo, valor: Option<&Expr>, span: Span) {
        let Alvo::Nome(d) = alvo else {
            self.fora(span, "desestruturação em `var`");
            return;
        };
        let t = self.tipo_decl(d);
        let v = match valor {
            Some(v) => {
                let x = self.expr(v);
                self.converter(v, x, Some(&t))
            }
            None => self.valor_inicial(&t, d.span),
        };
        if let Some(g) = self.a.globais_decl.get(&d.id) {
            let n = self.globais.get(g).cloned().unwrap_or_default();
            self.linha(&format!("{n} = {v};"));
            return;
        }
        let tc = self.tipo_c(&t, d.span);
        let n = self.declarar_local(d);
        self.linha(&format!("{} {n} = {v};", junto(&tc)));
    }

    /// Converte um inteiro para real quando o destino é real.
    pub(crate) fn converter(&self, e: &Expr, x: String, destino: Option<&Tipo>) -> String {
        match (self.a.tipos.get(&e.id), destino) {
            (Some(Tipo::Inteiro), Some(Tipo::Real)) => format!("(double)({x})"),
            (Some(de), Some(para)) => self.como_classe(x, de, para),
            _ => x,
        }
    }

    fn atribuicao(&mut self, alvo: &Expr, op: Option<OpBin>, valor: &Expr) {
        let t = self.tipo_expr(alvo);
        self.atribuicao_com(alvo, op, valor, t);
    }

    /// `a, b = b, a % b`: os valores primeiro, as atribuições depois.
    fn atribuicao_multipla(&mut self, alvos: &[Expr], valores: &[Expr]) {
        self.linha("{");
        self.nivel += 1;
        let mut temps = Vec::new();
        for (a, v) in alvos.iter().zip(valores) {
            let t = self.tipo_expr(a);
            let tc = self.tipo_c(&t, a.span);
            let x = self.expr(v);
            let x = self.converter(v, x, Some(&t));
            let x = match self.a.faixas_alvo.get(&a.id) {
                Some(&f) => self.com_faixa(f, &x, a.span),
                None => x,
            };
            let tmp = self.temporario("valor");
            self.linha(&format!("{} {tmp} = {x};", junto(&tc)));
            temps.push(tmp);
        }
        for (a, tmp) in alvos.iter().zip(temps) {
            if let Some(lugar) = self.lugar(a) {
                self.linha(&format!("{lugar} = {tmp};"));
            }
        }
        self.nivel -= 1;
        self.linha("}");
    }

    /// O lugar de C (uma variável ou uma posição de vetor) que `alvo` nomeia.
    fn lugar(&mut self, alvo: &Expr) -> Option<String> {
        Some(match &alvo.tipo {
            ExprK::Nome(_) => match self.nome_ref(self.a.refs.get(&alvo.id)) {
                Some(n) => n,
                None => {
                    self.fora(alvo.span, "esta atribuição");
                    return None;
                }
            },
            ExprK::Indice(obj, idx) => {
                let to = self.tipo_expr(obj);
                let Tipo::Vetor(el) = &to else {
                    self.fora(alvo.span, "atribuição numa posição que não é de vetor");
                    return None;
                };
                let campo = celula(el).unwrap_or('i');
                let o = self.expr(obj);
                let i = self.expr(idx);
                let onde = self.onde(alvo.span);
                let p = self.temporario("pos");
                self.linha(&format!("gd_cel *{p} = gd_vetor_pos({o}, {i}, {onde});"));
                format!("{p}->{campo}")
            }
            ExprK::Membro { objeto, nome, .. } if !self.a.refs.contains_key(&alvo.id) => {
                if self.definidor(objeto, nome).is_some() {
                    self.fora(alvo.span, "atribuição múltipla a uma propriedade");
                    return None;
                }
                return self.lugar_membro(alvo, objeto, nome);
            }
            _ => {
                self.fora(alvo.span, "atribuição a este alvo");
                return None;
            }
        })
    }

    fn atribuicao_com(&mut self, alvo: &Expr, op: Option<OpBin>, valor: &Expr, t: Tipo) {
        let propriedade = match &alvo.tipo {
            ExprK::Membro { objeto, nome, .. } => self
                .definidor(objeto, nome)
                .map(|(classe, chave)| (objeto, nome, classe, chave)),
            _ => None,
        };
        // o valor muda a memória: a posição e o valor antigo saem antes dele
        let muda = self.efeito(valor).altera();
        if let (true, ExprK::Indice(obj, idx)) = (muda, &alvo.tipo) {
            let Tipo::Vetor(el) = self.tipo_expr(obj) else {
                self.fora(alvo.span, "atribuição numa posição que não é de vetor");
                return;
            };
            let campo = celula(&el).unwrap_or('i');
            let onde = self.onde(alvo.span);
            let tc = self.tipo_c(&t, alvo.span);
            let (o, i) = (self.expr(obj), self.expr(idx));
            let (to, ti) = (self.temporario("vetor"), self.temporario("indice"));
            self.linha(&format!("gd_vetor *{to} = {o};"));
            self.linha(&format!("int64_t {ti} = {i};"));
            let posicao = format!("gd_vetor_pos({to}, {ti}, {onde})->{campo}");
            let v = self.expr(valor);
            let v = self.converter(valor, v, Some(&t));
            let tv = self.temporario("valor");
            match op {
                None => self.linha(&format!("{} {tv} = {v};", junto(&tc))),
                Some(op) => {
                    let antigo = self.temporario("antigo");
                    let x = self.item(posicao.clone(), &t);
                    self.linha(&format!("{} {antigo} = {x};", junto(&tc)));
                    let td = self.tipo_expr(valor);
                    let novo = self.conta(op, &antigo, &t, &v, &td, &t, valor.span);
                    self.linha(&format!("{} {tv} = {novo};", junto(&tc)));
                }
            }
            let novo = match self.a.faixas_alvo.get(&alvo.id) {
                Some(&f) => self.com_faixa(f, &tv, alvo.span),
                None => tv,
            };
            self.linha(&format!("{posicao} = {novo};"));
            return;
        }
        let lugar = match &propriedade {
            Some((objeto, nome, ..)) if op.is_some() => self.membro(alvo, objeto, nome),
            Some(_) => String::new(),
            None => match self.lugar(alvo) {
                Some(l) => l,
                None => return,
            },
        };
        let v = self.expr(valor);
        let v = self.converter(valor, v, Some(&t));
        let novo = match op {
            None => v,
            Some(op) => {
                let tv = self.tipo_expr(valor);
                let tv = if tv == Tipo::Erro { Tipo::Inteiro } else { tv };
                let mut antigo = lugar.clone();
                if muda && !self.efeito(alvo).puro() {
                    let tc = self.tipo_c(&t, alvo.span);
                    antigo = self.temporario("antigo");
                    self.linha(&format!("{} {antigo} = {lugar};", junto(&tc)));
                }
                self.conta(op, &antigo, &t, &v, &tv, &t, valor.span)
            }
        };
        let novo = match self.a.faixas_alvo.get(&alvo.id) {
            Some(&f) => self.com_faixa(f, &novo, alvo.span),
            None => novo,
        };
        if let Some((objeto, nome, classe, chave)) = propriedade {
            return self.definir(objeto, &classe, &chave, nome, &novo);
        }
        self.linha(&format!("{lugar} = {novo};"));
    }

    /// `if`/`while` em C a partir de uma condição lógica.
    fn condicao(&mut self, c: &Expr) -> String {
        let x = self.expr(c);
        tirar_parenteses(&x)
    }

    // ----- laços --------------------------------------------------------------------

    fn rotulo_c(&self, nome: &str) -> String {
        format!(
            "laco_{}",
            sem_acentos(nome).replace(|c: char| !c.is_ascii_alphanumeric(), "_")
        )
    }

    fn corpo_laco(&mut self, corpo: &Bloco, rotulo: Option<&Rotulo>) {
        self.rotulos.push(None);
        self.bloco(corpo);
        if let Some(r) = rotulo {
            let n = self.rotulo_c(&r.nome);
            self.linha(&format!("    {n}_continua:;"));
        }
        self.rotulos.pop();
    }

    fn fim_laco(&mut self, rotulo: Option<&Rotulo>) {
        if let Some(r) = rotulo {
            let n = self.rotulo_c(&r.nome);
            self.linha(&format!("{n}_fim:;"));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn para_numerico(
        &mut self,
        var: &Decl,
        inicio: &Expr,
        fim: &Expr,
        passo: Option<&Expr>,
        corpo: &Bloco,
        rotulo: Option<&Rotulo>,
        span: Span,
    ) {
        let a = self.expr(inicio);
        let b = self.expr(fim);
        let p = match passo {
            Some(p) => self.expr(p),
            None => "1".into(),
        };
        let c = self.temporario("i");
        let f = self.temporario("fim");
        let pa = self.temporario("passo");
        let segue = self.temporario("segue");
        self.linha("{");
        self.nivel += 1;
        self.linha(&format!("int64_t {c} = {a}, {f} = {b}, {pa} = {p};"));
        self.linha(&format!("bool {segue} = true;"));
        if passo.is_some() {
            let onde = self.onde(span);
            self.linha(&format!(
                "if ({pa} == 0) gd_falhar(\"E3006\", {onde}, \"o passo do `para` é zero\");"
            ));
        }
        let cond = if passo.is_none() {
            format!("{c} <= {f}")
        } else {
            format!("({pa} > 0 ? {c} <= {f} : {c} >= {f})")
        };
        let n = self.declarar_local(var);
        self.linha(&format!(
            "for (; {segue} && {cond}; {segue} = gd_para_segue(&{c}, {pa})) {{"
        ));
        self.nivel += 1;
        self.linha(&format!("int64_t {n} = {c};"));
        self.nivel -= 1;
        self.corpo_laco(corpo, rotulo);
        self.linha("}");
        self.fim_laco(rotulo);
        self.nivel -= 1;
        self.linha("}");
    }

    fn para_cada(&mut self, alvo: &Alvo, iteravel: &Expr, corpo: &Bloco, rotulo: Option<&Rotulo>) {
        let Alvo::Nome(d) = alvo else {
            self.fora(iteravel.span, "`para cada` com mais de um nome");
            return;
        };
        if let ExprK::Intervalo {
            inicio,
            fim,
            inclusivo,
            passo,
        } = &iteravel.tipo
        {
            if passo.is_some() {
                self.fora(iteravel.span, "intervalo com `passo` em `para cada`");
                return;
            }
            let a = self.expr(inicio);
            let b = self.expr(fim);
            let c = self.temporario("i");
            let f = self.temporario("fim");
            let n = self.declarar_local(d);
            let cmp = if *inclusivo { "<=" } else { "<" };
            self.linha("{");
            self.nivel += 1;
            self.linha(&format!("int64_t {c}, {f} = {b};"));
            self.linha(&format!("for ({c} = {a}; {c} {cmp} {f}; {c}++) {{"));
            self.nivel += 1;
            self.linha(&format!("int64_t {n} = {c};"));
            self.nivel -= 1;
            self.corpo_laco(corpo, rotulo);
            self.linha("}");
            self.fim_laco(rotulo);
            self.nivel -= 1;
            self.linha("}");
            return;
        }
        let t = self.tipo_expr(iteravel);
        match &t {
            Tipo::Vetor(el) if celula(el).is_some() => {
                let campo = celula(el).unwrap();
                let tc = self.tipo_c(el, d.span);
                let v = self.expr(iteravel);
                let tv = self.temporario("vetor");
                let c = self.temporario("i");
                let n = self.declarar_local(d);
                self.linha("{");
                self.nivel += 1;
                self.linha(&format!("gd_vetor *{tv} = {v};"));
                self.linha(&format!("int64_t {c};"));
                self.linha(&format!("for ({c} = 0; {c} < {tv}->n; {c}++) {{"));
                self.nivel += 1;
                self.linha(&format!("{} {n} = {tv}->d[{c}].{campo};", junto(&tc)));
                self.nivel -= 1;
                self.corpo_laco(corpo, rotulo);
                self.linha("}");
                self.fim_laco(rotulo);
                self.nivel -= 1;
                self.linha("}");
            }
            Tipo::Texto => {
                if self.tipo_decl(d) != Tipo::Caractere {
                    self.fora(iteravel.span, "`para cada` em texto com letras compostas");
                    return;
                }
                let v = self.expr(iteravel);
                let p = self.temporario("p");
                let n = self.declarar_local(d);
                self.linha("{");
                self.nivel += 1;
                self.linha(&format!("const char *{p} = {v};"));
                self.linha(&format!("while (*{p}) {{"));
                self.nivel += 1;
                self.linha(&format!("gd_car {n} = gd_utf8_ler(&{p});"));
                self.nivel -= 1;
                self.corpo_laco(corpo, rotulo);
                self.linha("}");
                self.fim_laco(rotulo);
                self.nivel -= 1;
                self.linha("}");
            }
            Tipo::Intervalo => self.fora(iteravel.span, "intervalo guardado numa variável"),
            t => self.tipo_fora(iteravel.span, t),
        }
    }

    fn escolha(&mut self, valor: &Expr, casos: &[Caso], padrao: Option<&Bloco>) {
        let t = self.tipo_expr(valor);
        let tc = match t {
            Tipo::Inteiro | Tipo::Texto | Tipo::Caractere | Tipo::Logico | Tipo::Real => {
                self.tipo_c(&t, valor.span)
            }
            ref t => {
                self.tipo_fora(valor.span, t);
                return;
            }
        };
        let v = self.expr(valor);
        let x = self.temporario("valor");
        self.linha("{");
        self.nivel += 1;
        self.linha(&format!("{tc} {x} = {v};"));
        let mut primeiro = true;
        for c in casos {
            if c.guarda.is_some() {
                self.fora(c.span, "caso com guarda (`se`)");
                continue;
            }
            let mut testes = Vec::new();
            for p in &c.padroes {
                match p {
                    PadraoCaso::Valor(e) => {
                        let y = self.expr(e);
                        testes.push(if t == Tipo::Texto {
                            format!("gd_texto_igual({x}, {y})")
                        } else {
                            format!("{x} == {y}")
                        });
                    }
                    PadraoCaso::Intervalo {
                        inicio,
                        fim,
                        inclusivo,
                    } if t != Tipo::Texto => {
                        let a = self.expr(inicio);
                        let b = self.expr(fim);
                        let cmp = if *inclusivo { "<=" } else { "<" };
                        testes.push(format!("({x} >= {a} && {x} {cmp} {b})"));
                    }
                    _ => self.fora(c.span, "este padrão de `caso`"),
                }
            }
            let cond = testes.join(" || ");
            if primeiro {
                self.linha(&format!("if ({cond}) {{"));
            } else {
                self.linha(&format!("}} else if ({cond}) {{"));
            }
            primeiro = false;
            self.bloco(&c.corpo);
        }
        if let Some(p) = padrao {
            if primeiro {
                self.linha("{");
            } else {
                self.linha("} else {");
            }
            primeiro = false;
            self.bloco(p);
        }
        if !primeiro {
            self.linha("}");
        }
        self.nivel -= 1;
        self.linha("}");
    }
}

/// Tira um par de parênteses que embrulha a expressão inteira.
fn tirar_parenteses(s: &str) -> String {
    let b = s.as_bytes();
    if b.first() != Some(&b'(') || b.last() != Some(&b')') {
        return s.to_string();
    }
    let mut nivel = 0i32;
    let mut em_texto = false;
    let mut escape = false;
    for (i, &c) in b.iter().enumerate() {
        if em_texto {
            if escape {
                escape = false;
            } else if c == b'\\' {
                escape = true;
            } else if c == b'"' {
                em_texto = false;
            }
            continue;
        }
        match c {
            b'"' => em_texto = true,
            b'(' => nivel += 1,
            b')' => {
                nivel -= 1;
                if nivel == 0 && i != b.len() - 1 {
                    return s.to_string();
                }
            }
            _ => {}
        }
    }
    s[1..s.len() - 1].to_string()
}
