//! Instruções do Java e do C#.

use super::expr::nome_tipo_ast;
use super::*;
use crate::comum::{eh_simples, tem_chamada};

/// O laço que conta: `para i de a ate b` ou `para i em a..b`.
#[derive(Clone, Copy)]
enum Contagem {
    DeAte,
    Intervalo { inclusivo: bool },
}

impl<'a> Emissor<'a> {
    pub fn instrs(&mut self, v: &[Instr]) {
        let mut morto = false;
        for i in v {
            // depois de `retorna`, `falhar`, `sustar` ou `continua` o resto do
            // bloco nunca roda; o Java recusa esse código ("unreachable
            // statement"), então só as declarações seguem
            if morto
                && !matches!(
                    i.tipo,
                    InstrK::Funcao(_)
                        | InstrK::Classe(_)
                        | InstrK::ApelidoTipo { .. }
                        | InstrK::Modulo(_)
                        | InstrK::Importar(_)
                        | InstrK::Exportar(_)
                )
            {
                continue;
            }
            self.instr(i);
            if self.termina(i) {
                morto = true;
            }
        }
    }

    /// `produzir x;`: `yield return x;` no C#; no Java, entrega o item à
    /// saída do gerador (veja `Gandr.gerador`).
    fn produzir(&mut self, x: &Expr) {
        let item = match self.abertas.last().map(|f| f.retorno.clone()) {
            Some(Tipo::Objeto(r)) if r.args.len() == 1 => r.args[0].clone(),
            _ => Tipo::Qualquer,
        };
        let s = self.elemento(x, &item);
        if self.java() {
            self.linha(format!("_saida.produzir({s});"));
        } else {
            self.linha(format!("yield return {s};"));
        }
    }

    /// A instrução sempre sai do bloco.
    pub fn termina(&self, i: &Instr) -> bool {
        match &i.tipo {
            InstrK::Retorna(_)
            | InstrK::Falhar(_)
            | InstrK::Sustar(_)
            | InstrK::Continua(_)
            | InstrK::SustarValor { .. } => true,
            InstrK::Expr(x) => matches!(self.tipo(x), Tipo::Nunca),
            // `enquanto verdadeiro { }` sem um `pare` que o alcance nunca
            // termina; o Java também recusa o que vem depois dele
            InstrK::Enquanto {
                cond,
                corpo,
                rotulo,
            } => {
                matches!(cond.tipo, ExprK::Logico(true))
                    && !sai_do_laco(
                        &corpo.instrucoes,
                        rotulo.as_ref().map(|r| r.nome.as_str()),
                        false,
                    )
            }
            _ => false,
        }
    }

    pub fn bloco(&mut self, b: &Bloco) {
        self.instrs(&b.instrucoes);
    }

    // ----- tipos escritos ------------------------------------------------------------

    /// Um tipo escrito no programa (`inteiro`, `Pilha<T>`).
    pub fn tipo_ast(&self, t: &TipoAst, caixa: bool) -> String {
        match t {
            TipoAst::Nome {
                nome, argumentos, ..
            } => {
                let prim = match nome.as_str() {
                    "inteiro" | "int" | "long" | "short" | "byte" | "sbyte" | "ushort" | "uint" => {
                        Some(Tipo::Inteiro)
                    }
                    "real" | "float" | "double" => Some(Tipo::Real),
                    "texto" => Some(Tipo::Texto),
                    "lógico" | "logico" => Some(Tipo::Logico),
                    "caractere" => Some(Tipo::Caractere),
                    "vazio" => Some(Tipo::Vazio),
                    "qualquer" => Some(Tipo::Qualquer),
                    "inteiroGrande" => Some(Tipo::Grande),
                    _ => None,
                };
                if let Some(p) = prim {
                    return self.tipo_alvo(&p, caixa);
                }
                // objeto da biblioteca (`Arquivo`, `Resposta`): no alvo é um
                // valor do apoio, salvo se o programa tem uma classe com o nome
                if argumentos.is_empty()
                    && !self.classes.contains_key(nome.as_str())
                    && gandr_semantica::nativas::Receptor::por_nome_tipo(nome).is_some()
                {
                    return self.tipo_alvo(&Tipo::Qualquer, caixa);
                }
                let args: Vec<String> = argumentos.iter().map(|a| self.tipo_ast(a, true)).collect();
                let base = match (nome.as_str(), self.java()) {
                    ("Comparável" | "Comparavel", true) => "Comparable".to_string(),
                    ("Comparável" | "Comparavel", false) => "IComparable".to_string(),
                    ("vetor", true) => "List".into(),
                    ("vetor", false) => "List".into(),
                    ("dicionario", true) => "Map".into(),
                    ("dicionario", false) => "Dictionary".into(),
                    ("conjunto", true) => "Set".into(),
                    ("conjunto", false) => "HashSet".into(),
                    _ => self.nome_classe(nome),
                };
                if args.is_empty() {
                    base
                } else {
                    format!("{base}<{}>", args.join(", "))
                }
            }
            TipoAst::Vetor(x, _) => format!("List<{}>", self.tipo_ast(x, true)),
            TipoAst::Opcional(x, _) => self.tipo_ast(x, true),
            TipoAst::Tupla(v, _) => {
                let a: Vec<String> = v.iter().map(|x| self.tipo_ast(x, true)).collect();
                if self.java() {
                    format!("Tupla{}<{}>", v.len(), a.join(", "))
                } else {
                    format!("({})", a.join(", "))
                }
            }
            TipoAst::Funcao(..) => {
                if self.java() {
                    "Object".into()
                } else {
                    "Delegate".into()
                }
            }
        }
    }

    pub fn genericos(&self, gs: &[ParamGenerico]) -> String {
        if gs.is_empty() {
            return String::new();
        }
        let v: Vec<String> = gs
            .iter()
            .map(|g| {
                if g.restricoes.is_empty() || !self.java() {
                    return g.nome.clone();
                }
                let r: Vec<String> = g
                    .restricoes
                    .iter()
                    .map(|t| {
                        let s = self.tipo_ast(t, true);
                        if s == "Comparable" {
                            format!("Comparable<{}>", g.nome)
                        } else {
                            s
                        }
                    })
                    .collect();
                format!("{} extends {}", g.nome, r.join(" & "))
            })
            .collect();
        format!("<{}>", v.join(", "))
    }

    /// Onde clauses do C#: `where T : IComparable<T>`.
    pub fn restricoes_cs(&self, gs: &[ParamGenerico]) -> String {
        if self.java() {
            return String::new();
        }
        let mut s = String::new();
        for g in gs {
            if g.restricoes.is_empty() {
                continue;
            }
            let r: Vec<String> = g
                .restricoes
                .iter()
                .map(|t| {
                    let x = self.tipo_ast(t, true);
                    if x == "IComparable" {
                        format!("IComparable<{}>", g.nome)
                    } else {
                        x
                    }
                })
                .collect();
            s.push_str(&format!(" where {} : {}", g.nome, r.join(", ")));
        }
        s
    }

    /// Tipo de retorno e parâmetros de uma função.
    pub fn assinatura(&self, f: &Funcao, metodo: bool) -> (Tipo, Vec<String>) {
        self.assinatura_c(f, metodo, &[])
    }

    /// Como `assinatura`, com os parâmetros marcados em `caixa` no tipo de
    /// objeto (`Long` em vez de `long`): no Java, o método que implementa
    /// `atualizar(T)` de uma interface genérica recebe `Double`, não `double`.
    pub fn assinatura_c(&self, f: &Funcao, metodo: bool, caixa: &[bool]) -> (Tipo, Vec<String>) {
        let tf = f
            .nome
            .as_ref()
            .and_then(|n| self.a.tipos_decl.get(&n.id))
            .map(Tipo::sem_nativos)
            .or_else(|| self.a.tipos.get(&f.id).map(Tipo::sem_nativos));
        let retorno = match tf {
            Some(Tipo::Funcao(_, r)) => *r,
            _ => match &f.retorno {
                Some(_) => Tipo::Qualquer,
                None => Tipo::Vazio,
            },
        };
        let retorno = match (&f.retorno, retorno) {
            (Some(t), Tipo::Qualquer) => self.tipo_do_ast(t),
            (_, r) => r,
        };
        let ps: Vec<String> = f
            .params
            .iter()
            .filter(|p| !(metodo && p.decl.nome == "isto"))
            .enumerate()
            .map(|(i, p)| {
                let t = self.tipo_decl(p.decl.id);
                let em_caixa = caixa.get(i).copied().unwrap_or(false);
                let t = match (&t, &p.tipo) {
                    (t, Some(ast)) if t.eh_aberto() => self.tipo_ast(ast, em_caixa),
                    _ => {
                        if em_caixa
                            || p.padrao.is_some()
                                && matches!(p.padrao.as_ref().map(|x| &x.tipo), Some(ExprK::Nulo))
                        {
                            self.tjc(&t)
                        } else {
                            self.tj(&t)
                        }
                    }
                };
                format!("{t} {}", self.nome_decl(&p.decl))
            })
            .collect();
        (retorno, ps)
    }

    /// O tipo que um tipo escrito descreve (para os casos que a análise não guardou).
    pub fn tipo_do_ast(&self, t: &TipoAst) -> Tipo {
        match t {
            TipoAst::Nome {
                nome, argumentos, ..
            } => match nome.as_str() {
                "inteiro" | "int" | "long" | "short" | "byte" | "sbyte" | "ushort" | "uint" => {
                    Tipo::Inteiro
                }
                "real" | "double" | "float" => Tipo::Real,
                "texto" => Tipo::Texto,
                "lógico" | "logico" => Tipo::Logico,
                "caractere" => Tipo::Caractere,
                "vazio" => Tipo::Vazio,
                "inteiroGrande" => Tipo::Grande,
                "decimal" => Tipo::Decimal,
                "dicionário" | "dicionario" if argumentos.len() == 2 => Tipo::Dicionario(
                    Box::new(self.tipo_do_ast(&argumentos[0])),
                    Box::new(self.tipo_do_ast(&argumentos[1])),
                ),
                "conjunto" if argumentos.len() == 1 => {
                    Tipo::Conjunto(Box::new(self.tipo_do_ast(&argumentos[0])))
                }
                n => match self.tipos_de_classe.get(n).cloned() {
                    Some(Tipo::Objeto(mut c)) => {
                        if !argumentos.is_empty() {
                            c.args = argumentos.iter().map(|a| self.tipo_do_ast(a)).collect();
                        }
                        Tipo::Objeto(c)
                    }
                    Some(t) => t,
                    None => {
                        // classe que nenhuma expressão usou (como `Iterador<T>`)
                        let id = self
                            .a
                            .classes
                            .iter()
                            .find(|(_, c)| c.nome == n)
                            .map(|(id, _)| *id)
                            .or(matches!(n, "Iterador" | "Iteravel").then_some(u32::MAX));
                        match id {
                            Some(id) => Tipo::Objeto(gandr_semantica::tipos::RefClasse {
                                id,
                                nome: n.into(),
                                args: argumentos.iter().map(|a| self.tipo_do_ast(a)).collect(),
                            }),
                            None => Tipo::Qualquer,
                        }
                    }
                },
            },
            TipoAst::Vetor(x, _) => Tipo::Vetor(Box::new(self.tipo_do_ast(x))),
            TipoAst::Opcional(x, _) => match self.tipo_do_ast(x) {
                Tipo::Qualquer => Tipo::Qualquer,
                t => Tipo::Opcional(Box::new(t)),
            },
            TipoAst::Tupla(v, _) => Tipo::Tupla(v.iter().map(|x| self.tipo_do_ast(x)).collect()),
            TipoAst::Funcao(ps, r, _) => Tipo::Funcao(
                ps.iter().map(|x| self.tipo_do_ast(x)).collect(),
                Box::new(self.tipo_do_ast(r)),
            ),
        }
    }

    // ----- funções -------------------------------------------------------------------

    /// Função do topo: um método estático da classe principal.
    pub fn funcao_estatica(&mut self, f: &Funcao) {
        let java = self.java();
        let nome = f
            .nome
            .as_ref()
            .map(|n| self.nome_decl(n))
            .unwrap_or_else(|| "f".into());
        let (ret, ps) = self.assinatura(f, false);
        let g = self.genericos(&f.genericos);
        let g = if g.is_empty() { g } else { format!("{g} ") };
        let r = self.tj(&ret);
        let cab = if java {
            format!("static {g}{r} {nome}({})", ps.join(", "))
        } else {
            let g = self.genericos(&f.genericos);
            format!(
                "public static {r} {}{g}({}){}",
                super::poo::pascal_se(&nome, false),
                ps.join(", "),
                self.restricoes_cs(&f.genericos)
            )
        };
        let memorizar = !matches!(ret, Tipo::Vazio)
            && f.params.iter().all(|p| !p.variadico)
            && (self.a.memorizar.contains(&f.id)
                || f.decoradores.iter().any(|d| d.nome == "memorizar"));
        if !memorizar {
            self.abrir(cab);
            self.corpo_funcao(f, ret, false);
            self.fechar();
            return;
        }
        // `@memorizar`: a função guarda num dicionário os resultados já
        // calculados; a chamada recursiva passa pela memória, como no Gandr
        let nomes: Vec<String> = f.params.iter().map(|p| self.nome_decl(&p.decl)).collect();
        // numa função genérica o campo da memória não conhece `T`: guarda
        // `Object` e converte na volta
        let generica = !f.genericos.is_empty();
        let rc = if generica {
            if java {
                "Object".to_string()
            } else {
                "object".to_string()
            }
        } else {
            self.tjc(&ret)
        };
        let conv = if generica {
            format!("({r}) ")
        } else {
            String::new()
        };
        let calc = format!("{nome}__calcular");
        let memoria = format!("{nome}__memória");
        if java {
            let chave = match nomes.len() {
                0 => "\"\"".to_string(),
                1 => nomes[0].clone(),
                _ => format!("Arrays.asList({})", nomes.join(", ")),
            };
            self.linha(format!(
                "private static final HashMap<Object, {rc}> {memoria} = new HashMap<>();"
            ));
            self.abrir(cab);
            self.linha(format!("Object chave = {chave};"));
            self.abrir(format!("if ({memoria}.containsKey(chave))"));
            self.linha(format!("return {conv}{memoria}.get(chave);"));
            self.fechar();
            self.linha(format!("{r} valor = {calc}({});", nomes.join(", ")));
            self.linha(format!("{memoria}.put(chave, valor);"));
            self.linha("return valor;");
            self.fechar();
            let cab_calc = format!("private static {g}{r} {calc}({})", ps.join(", "));
            self.abrir(cab_calc);
        } else {
            let chave = match nomes.len() {
                0 => "\"\"".to_string(),
                1 => nomes[0].clone(),
                _ => format!("({})", nomes.join(", ")),
            };
            let nome_cs = super::poo::pascal_se(&nome, false);
            let memoria_cs = format!("{nome_cs}Memória");
            let calc_cs = format!("{nome_cs}Calcular");
            self.linha(format!(
                "private static readonly Dictionary<object, {rc}> {memoria_cs} = new();"
            ));
            self.abrir(cab);
            self.linha(format!("object chave = {chave};"));
            self.abrir(format!(
                "if ({memoria_cs}.TryGetValue(chave, out var guardado))"
            ));
            self.linha(format!("return {conv}guardado;"));
            self.fechar();
            self.linha(format!("var valor = {calc_cs}({});", nomes.join(", ")));
            self.linha(format!("{memoria_cs}[chave] = valor;"));
            self.linha("return valor;");
            self.fechar();
            let g2 = self.genericos(&f.genericos);
            let cab_calc = format!(
                "private static {r} {calc_cs}{g2}({}){}",
                ps.join(", "),
                self.restricoes_cs(&f.genericos)
            );
            self.abrir(cab_calc);
        }
        self.corpo_funcao(f, ret, false);
        self.fechar();
    }

    pub fn corpo_funcao(&mut self, f: &Funcao, ret: Tipo, anonima: bool) {
        let vazio = matches!(ret, Tipo::Vazio);
        self.abertas.push(FuncaoAberta {
            retorno: ret.clone(),
            anonima,
        });
        // parâmetros que funções anônimas capturam e mudam
        for p in &f.params {
            if self.em_ref.contains(&p.decl.id) {
                let n = self.nome_decl(&p.decl);
                let t = self.tjc(&self.tipo_decl(p.decl.id));
                let _ = t;
                self.ainda_nao("o parâmetro mudado por uma função de dentro", p.decl.span);
                let _ = n;
            }
        }
        // função com `produzir` no Java: o corpo roda num `Gerador`, que o
        // pausa a cada `_saida.produzir(...)` até o próximo pedido
        let gerador = self.java() && gandr_semantica::dicas::tem_produzir(f);
        let mut trocados = Vec::new();
        if gerador {
            self.abrir("return new Gerador<>(_saida ->");
            // o corpo vira uma função anônima, que só lê parâmetros que não
            // mudam: o que o corpo muda ganha uma cópia própria
            for p in &f.params {
                if self.mudadas.contains(&p.decl.id) {
                    let n = self.nome_decl(&p.decl);
                    let t = self.tjc(&self.tipo_decl(p.decl.id));
                    let copia = format!("{n}Aqui");
                    self.linha(format!("{t} {copia} = {n};"));
                    self.troca.insert(p.decl.id, copia);
                    trocados.push(p.decl.id);
                }
            }
        }
        match &f.corpo {
            CorpoFuncao::Bloco(b) => self.bloco(b),
            CorpoFuncao::Expr(x) => {
                if vazio {
                    let s = self.e(x);
                    self.linha(format!("{s};"));
                } else {
                    let s = self.para(x, &ret);
                    self.linha(format!("return {s};"));
                }
            }
        }
        if gerador {
            self.ind = self.ind.saturating_sub(1);
            self.linha("});");
            for id in trocados {
                self.troca.remove(&id);
            }
        }
        self.abertas.pop();
    }

    // ----- instruções ----------------------------------------------------------------

    pub fn instr(&mut self, i: &Instr) {
        let java = self.java();
        match &i.tipo {
            InstrK::Var {
                alvo,
                valor,
                constante,
                anotacao,
            } => {
                let qualquer =
                    matches!(anotacao, Some(TipoAst::Nome { nome, .. }) if nome == "qualquer");
                self.var(alvo, valor.as_ref(), *constante, qualquer, i.span)
            }
            InstrK::Funcao(f) => self.funcao_local(f, i.span),
            InstrK::Expr(x) => {
                // `destacar(...)` e `pausar()` só mexem nos desenhos e no passo a
                // passo do Gandr; a saída do programa é a mesma sem eles
                if let ExprK::Chamada { funcao, .. } = &x.tipo {
                    if let Some(Ref::Nativa(n)) = self.a.refs.get(&funcao.id) {
                        let nome = gandr_semantica::NATIVAS[*n as usize].nome;
                        // no módulo `algoritmos`, `desenhar` só roda com o passo a
                        // passo ligado, e `mostrarPassos` não tem tradução
                        if nome == "destacar"
                            || nome == "pausar"
                            || (nome == "desenhar" && self.biblioteca)
                        {
                            self.linha(format!("// {nome}: só aparece nos desenhos do Gandr"));
                            return;
                        }
                    }
                }
                let s = self.e(x);
                if !s.is_empty() {
                    // `((T) chamada)` não vale como instrução: fica só a chamada
                    let s = sem_conversao(&s).unwrap_or(&s).to_string();
                    self.linha(format!("{s};"));
                }
                // chamada de uma função `nunca`: o compilador do alvo não sabe
                // que ela não volta, então a função dispensa o `retorna` do fim
                if matches!(self.tipo(x), Tipo::Nunca) {
                    if java {
                        self.linha("throw new AssertionError(\"inalcançável\");");
                    } else {
                        self.linha("throw new InvalidOperationException(\"inalcançável\");");
                    }
                }
            }
            InstrK::Atribuicao {
                alvo, op, valor, ..
            } => {
                let fixos = match op {
                    Some(_) => self.fixar_lugar(alvo),
                    None => Vec::new(),
                };
                self.atribuicao(alvo, *op, valor);
                self.soltar_lugar(fixos);
            }
            InstrK::Incremento { alvo, .. } if self.tem_lugar_a_fixar(alvo) => {
                let fixos = self.fixar_lugar(alvo);
                self.instr(i);
                self.soltar_lugar(fixos);
            }
            InstrK::Incremento { alvo, delta } => {
                let c = self.ex(alvo);
                if let Some(f) = self.a.faixas_alvo.get(&alvo.id).copied() {
                    let soma = Cod::novo(format!("{} + {delta}", c.em(P_SOMA)), P_SOMA);
                    let v = self.com_faixa(f, soma, alvo.span);
                    self.atribuir(alvo, v.s);
                    return;
                }
                if self.java() && matches!(self.tipo(alvo), Tipo::Grande) {
                    let v = format!("{}.add(BigInteger.valueOf({delta}))", c.em(super::P_PRIM));
                    self.atribuir(alvo, v);
                    return;
                }
                if self.java() && matches!(self.tipo(alvo), Tipo::Qualquer) {
                    let a = self.caixa(c);
                    let (o, n) = if *delta < 0 {
                        ("-", -delta)
                    } else {
                        ("+", *delta)
                    };
                    self.atribuir(alvo, format!("Gandr.operar(\"{o}\", {a}, {n}L)"));
                    return;
                }
                if self.eh_simples_alvo(alvo) {
                    match delta {
                        1 => self.linha(format!("{}++;", c.s)),
                        -1 => self.linha(format!("{}--;", c.s)),
                        d if *d > 0 => self.linha(format!("{} += {d};", c.s)),
                        d => self.linha(format!("{} -= {};", c.s, -d)),
                    }
                } else {
                    let v = format!("{} + {delta}", c.em(P_SOMA));
                    let v = v.replace("+ -", "- ");
                    self.atribuir(alvo, v);
                }
            }
            InstrK::Se { cond, entao, senao } => {
                let c = self.condicao(cond).s;
                self.abrir(format!("if ({c})"));
                self.bloco(entao);
                let mut resto = senao.as_deref();
                while let Some(s) = resto {
                    match &s.tipo {
                        InstrK::Se { cond, entao, senao } => {
                            let c = self.condicao(cond).s;
                            self.emendar(format!("else if ({c})"));
                            self.bloco(entao);
                            resto = senao.as_deref();
                        }
                        _ => {
                            self.emendar("else");
                            self.instr_corpo(s);
                            resto = None;
                        }
                    }
                }
                self.fechar();
            }
            InstrK::Enquanto {
                cond,
                corpo,
                rotulo,
            } => {
                let c = self.condicao(cond).s;
                let r = self.rotulo(rotulo.as_ref());
                self.abrir(format!("{r}while ({c})"));
                self.lacos.push(Laco);
                self.bloco(corpo);
                self.lacos.pop();
                self.fechar();
            }
            InstrK::Fazer {
                corpo,
                cond,
                rotulo,
            }
            | InstrK::Repita {
                corpo,
                cond,
                rotulo,
            } => {
                let repita = matches!(i.tipo, InstrK::Repita { .. });
                let r = self.rotulo(rotulo.as_ref());
                self.abrir(format!("{r}do"));
                self.lacos.push(Laco);
                self.bloco(corpo);
                self.lacos.pop();
                let c = if repita {
                    let s = self.condicao(cond).em(P_UN);
                    format!("!{s}")
                } else {
                    self.condicao(cond).s
                };
                self.ind_menos();
                self.linha(format!("}} while ({c});"));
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
                Contagem::DeAte,
                Some(corpo),
                &mut |s: &mut Self| s.bloco(corpo),
                rotulo.as_ref(),
            ),
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                rotulo,
                paralelo,
            } => {
                let _ = paralelo;
                self.para_cada(
                    alvo,
                    iteravel,
                    Some(corpo),
                    &mut |s: &mut Self| s.bloco(corpo),
                    rotulo.as_ref(),
                );
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                rotulo,
            } => {
                let ini = match inicio.as_deref() {
                    Some(x) => {
                        let l = self.capturar(|s| s.instr(x));
                        l.join(" ").trim_end_matches(';').to_string()
                    }
                    None => String::new(),
                };
                let c = match cond {
                    Some(c) => self.condicao(c).s,
                    None => String::new(),
                };
                let p = match passo.as_deref() {
                    Some(x) => {
                        let l = self.capturar(|s| s.instr(x));
                        l.join(" ").trim_end_matches(';').to_string()
                    }
                    None => String::new(),
                };
                let r = self.rotulo(rotulo.as_ref());
                self.abrir(format!("{r}for ({ini}; {c}; {p})"));
                self.lacos.push(Laco);
                self.bloco(corpo);
                self.lacos.pop();
                self.fechar();
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => self.escolha(valor, casos, padrao.as_ref(), i.span),
            InstrK::Retorna(x) => {
                let Some(x) = x else {
                    self.linha("return;");
                    return;
                };
                let (ret, anonima) = match self.abertas.last() {
                    Some(f) => (f.retorno.clone(), f.anonima),
                    None => (Tipo::Qualquer, false),
                };
                let s = if anonima && java {
                    self.elemento(x, &ret)
                } else if matches!(
                    ret,
                    Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere
                ) {
                    self.para(x, &ret)
                } else {
                    self.elemento(x, &ret)
                };
                self.linha(format!("return {s};"));
            }
            InstrK::Produzir(x) => self.produzir(x),
            InstrK::Sustar(r) => {
                // `sustar` do laço usado como valor: o valor é nulo
                let do_valor = self.lacos_valor.last().is_some_and(|(base, rot)| match r {
                    Some(r) => rot.as_deref() == Some(r.nome.as_str()),
                    None => self.lacos.len() == base + 1,
                });
                if do_valor {
                    self.linha("return null;");
                } else {
                    match r {
                        Some(r) => self.linha(format!("break {};", nome_rotulo(&r.nome))),
                        None => self.linha("break;"),
                    }
                }
            }
            InstrK::Continua(r) => match r {
                Some(r) => self.linha(format!("continue {};", nome_rotulo(&r.nome))),
                None => self.linha("continue;"),
            },
            InstrK::SustarValor { valor, .. } => {
                if self.lacos_valor.is_empty() {
                    self.ainda_nao(
                        "o `sustar` com valor fora de um laço usado como valor",
                        i.span,
                    );
                } else {
                    let t = self
                        .abertas
                        .last()
                        .map(|a| a.retorno.clone())
                        .unwrap_or(Tipo::Qualquer);
                    let v = self.elemento(valor, &t);
                    self.linha(format!("return {v};"));
                }
            }
            InstrK::Assercao { cond, mensagem } => {
                let c = self.condicao(cond).s;
                let f = if java {
                    "Gandr.afirmar"
                } else {
                    "Gandr.Afirmar"
                };
                match mensagem {
                    Some(m) => {
                        let m = self.e(m);
                        self.linha(format!("{f}({c}, {m});"));
                    }
                    None => self.linha(format!("{f}({c});")),
                }
            }
            // `var a, b = 1, 2` chega como um bloco sem posição, que não abre escopo
            InstrK::Bloco(b) if b.span.inicio == 0 && b.span.fim == 0 => {
                for x in &b.instrucoes {
                    self.instr(x);
                }
            }
            InstrK::Bloco(b) => {
                self.abrir("");
                self.bloco(b);
                self.fechar();
            }
            InstrK::Classe(_) => {
                self.ainda_nao("a classe declarada dentro de uma função", i.span);
            }
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => self.tente(corpo, pegues, senao.as_ref(), finalmente.as_ref(), i.span),
            InstrK::Falhar(x) => {
                let t = self.tipo(x);
                let s = self.e(x);
                if matches!(t, Tipo::Texto) {
                    self.linha(format!("throw new Erro({s});"));
                } else {
                    self.linha(format!("throw {s};"));
                }
            }
            InstrK::Tendo { valor, decl, corpo } => {
                // `tendo v como f { ... }` chama `f.finalizar()` na saída do bloco,
                // com ou sem erro: um `try`/`finally` dentro de um bloco próprio
                let t = self.tipo_decl(decl.id);
                let t = if t.eh_aberto() { self.tipo(valor) } else { t };
                let tj = self.tj(&t);
                let v = self.valor_decl(valor, &t, false);
                let n = self.nome_decl(decl);
                let fim = self.nome_metodo_chamado("finalizar");
                self.linha("{");
                self.ind += 1;
                self.linha(format!("{tj} {n} = {v};"));
                self.abrir("try");
                self.bloco(corpo);
                self.emendar("finally");
                if t.eh_aberto() {
                    // um arquivo ou uma conexão chega como `Object`: o apoio acha o método
                    let fx = if self.java() {
                        "Gandr.metodoAberto"
                    } else {
                        "Gandr.MetodoAberto"
                    };
                    self.linha(format!("{fx}({n}, \"finalizar\");"));
                } else {
                    self.linha(format!("{n}.{fim}();"));
                }
                self.fechar();
                self.fechar();
            }
            InstrK::Importar(imp) => self.importar(imp, i.span),
            InstrK::Exportar(x) => self.instr(x),
            InstrK::ApelidoTipo { .. } | InstrK::Modulo(_) | InstrK::Invalida => {}
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => self.se_var(padrao, valor, entao, senao.as_deref(), i.span),
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                rotulo,
            } => self.enquanto_var(padrao, valor, corpo, rotulo.as_ref(), i.span),
            InstrK::Externo(_) => {
                let c = self.sem_traducao(
                    "externo",
                    "chama uma biblioteca nativa do sistema, que o Java e o C# carregam de outro jeito",
                    i.span,
                );
                self.linha(format!("// {c}"));
            }
        }
    }

    /// Corpo de um `se`: um bloco vira as instruções dele.
    fn instr_corpo(&mut self, i: &Instr) {
        match &i.tipo {
            InstrK::Bloco(b) => self.bloco(b),
            _ => self.instr(i),
        }
    }

    fn ind_menos(&mut self) {
        self.fechar_sem_linha();
    }

    fn rotulo(&self, r: Option<&Rotulo>) -> String {
        match r {
            Some(r) => format!("{}: ", nome_rotulo(&r.nome)),
            None => String::new(),
        }
    }

    fn eh_simples_alvo(&self, alvo: &Expr) -> bool {
        match &alvo.tipo {
            ExprK::Nome(_) => true,
            ExprK::Membro { objeto, nome, .. } => {
                // propriedade com acessor não aceita `++`
                match self.classe_ou_estatica(objeto) {
                    Some(c) => self.propriedade(&c, nome).is_none() && !self.eh_registro(&c),
                    None => !matches!(self.tipo(objeto), Tipo::Classe(_)) || true,
                }
            }
            _ => false,
        }
    }

    pub fn eh_registro(&self, c: &str) -> bool {
        self.classes
            .get(c)
            .is_some_and(|i| i.classe.tipo == TipoClasse::Registro)
    }

    // ----- variáveis -----------------------------------------------------------------

    fn valor_decl(&mut self, v: &Expr, t: &Tipo, caixa: bool) -> String {
        if caixa && self.java() {
            return self.elemento(v, t);
        }
        match t {
            Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere => self.para(v, t),
            _ => self.elemento(v, t),
        }
    }

    fn var(
        &mut self,
        alvo: &Alvo,
        valor: Option<&Expr>,
        constante: bool,
        qualquer: bool,
        span: Span,
    ) {
        let java = self.java();
        match alvo {
            Alvo::Nome(d) => {
                let t = self.tipo_decl(d.id);
                let t = if qualquer {
                    Tipo::Qualquer
                } else if t.eh_aberto() {
                    match valor {
                        Some(v) => {
                            let tv = self.tipo(v);
                            if tv.eh_aberto() {
                                t
                            } else {
                                tv
                            }
                        }
                        None => t,
                    }
                } else {
                    t
                };
                let n = self.nome_decl(d);
                if self.estaticos.contains(&d.id) {
                    let tj = self.tj(&t);
                    let _ = constante;
                    let kw = if java { "static" } else { "public static" };
                    self.campo_estatico(format!("{kw} {tj} {n};"));
                    let v = match valor {
                        Some(v) => self.valor_decl(v, &t, false),
                        None => self.valor_padrao(&t),
                    };
                    self.linha(format!("{n} = {v};"));
                    return;
                }
                if self.em_ref.contains(&d.id) {
                    let tj = self.tjc(&t);
                    let v = match valor {
                        Some(v) => self.valor_decl(v, &t, true),
                        None => self.valor_padrao(&t),
                    };
                    self.linha(format!("Ref<{tj}> {n} = new Ref<>({v});"));
                    return;
                }
                let tj = self.tj(&t);
                let fin = if constante {
                    if java {
                        "final "
                    } else {
                        ""
                    }
                } else {
                    ""
                };
                let v = match valor {
                    Some(v) => self.valor_decl(v, &t, false),
                    None => self.valor_padrao(&t),
                };
                self.linha(format!("{fin}{tj} {n} = {v};"));
            }
            _ => {
                let Some(v) = valor else {
                    self.ainda_nao("a desestruturação sem valor", span);
                    return;
                };
                let tv = self.tipo(v);
                let s = self.e(v);
                let tmp = self.novo_temp("valor");
                let tj = self.tj(&tv);
                self.linha(format!("{tj} {tmp} = {s};"));
                self.desestruturar(alvo, &tmp, &tv);
            }
        }
    }

    /// Declara as variáveis de um alvo (`(a, b)`, `[x, ...resto]`) a partir de `origem`.
    pub fn desestruturar(&mut self, alvo: &Alvo, origem: &str, t: &Tipo) {
        let java = self.java();
        match alvo {
            Alvo::Nome(d) => {
                let td = self.tipo_decl(d.id);
                let td = if td.eh_aberto() { t.clone() } else { td };
                let n = self.nome_decl(d);
                let tj = self.tj(&td);
                if self.estaticos.contains(&d.id) {
                    let kw = if java { "static" } else { "public static" };
                    self.campo_estatico(format!("{kw} {tj} {n};"));
                    self.linha(format!("{n} = {origem};"));
                } else {
                    self.linha(format!("{tj} {n} = {origem};"));
                }
            }
            Alvo::Tupla(itens, _) => {
                let tipos = match t {
                    Tipo::Tupla(v) => v.clone(),
                    _ => vec![Tipo::Qualquer; itens.len()],
                };
                // sem o tipo da tupla (um valor dinâmico), os itens saem pela interface
                let dinamica = !matches!(t, Tipo::Tupla(_));
                for (k, a) in itens.iter().enumerate() {
                    let o = if java && dinamica {
                        format!("((Tupla) {origem}).itens().get({k})")
                    } else if java {
                        format!("{origem}.item{}()", k + 1)
                    } else {
                        format!("{origem}.Item{}", k + 1)
                    };
                    let tk = tipos.get(k).cloned().unwrap_or(Tipo::Qualquer);
                    self.desestruturar(a, &o, &tk);
                }
            }
            Alvo::Vetor { itens, resto, .. } => {
                let el = match t {
                    Tipo::Vetor(x) => (**x).clone(),
                    _ => Tipo::Qualquer,
                };
                for (k, a) in itens.iter().enumerate() {
                    let o = if java {
                        format!("{origem}.get({k})")
                    } else {
                        format!("{origem}[{k}]")
                    };
                    self.desestruturar(a, &o, &el);
                }
                if let Some(r) = resto {
                    let n = itens.len();
                    let o = if java {
                        format!("new ArrayList<>({origem}.subList({n}, {origem}.size()))")
                    } else {
                        format!("{origem}.Skip({n}).ToList()")
                    };
                    self.desestruturar(&Alvo::Nome(r.clone()), &o, t);
                }
            }
            Alvo::Registro(campos, _) => {
                let classe = match t {
                    Tipo::Objeto(c) => c.nome.to_string(),
                    _ => String::new(),
                };
                let registro = self.eh_registro(&classe);
                for c in campos {
                    let nm = self.nome_membro(&c.campo);
                    let o = if registro && java {
                        format!("{origem}.{nm}()")
                    } else {
                        format!("{origem}.{nm}")
                    };
                    let tc = Tipo::Qualquer;
                    self.desestruturar(&c.alvo, &o, &tc);
                }
            }
        }
    }

    fn funcao_local(&mut self, f: &Funcao, span: Span) {
        let java = self.java();
        let Some(nome) = &f.nome else {
            return;
        };
        let n = self.nome_decl(nome);
        let t = self.tipo_decl(nome.id);
        let (ret, ps) = self.assinatura(f, false);
        if !java {
            // C#: função local
            let r = self.tj(&ret);
            self.abrir(format!("{r} {n}({})", ps.join(", ")));
            self.corpo_funcao(f, ret, false);
            self.fechar();
            return;
        }
        // Java: variável de tipo função com uma função anônima
        let recursiva = {
            let mut achou = false;
            let id = nome.id;
            let a = self.a;
            visita::funcao(f, 0, &mut |no, _| {
                if let No::Expr(e) = no {
                    if let Some(Ref::Local(d)) = a.refs.get(&e.id) {
                        if *d == id {
                            achou = true;
                        }
                    }
                }
            });
            achou
        };
        let tj = self.tj(&t);
        let nomes: Vec<String> = f.params.iter().map(|p| self.nome_decl(&p.decl)).collect();
        let cab = if nomes.len() == 1 {
            nomes[0].clone()
        } else {
            format!("({})", nomes.join(", "))
        };
        let corpo = self.bloco_inline(|s| s.corpo_funcao(f, ret.clone(), true));
        if recursiva {
            // a função anônima se chama pelo `Ref`
            self.linha(format!("Ref<{tj}> {n} = new Ref<>(null);"));
            self.em_ref.insert(nome.id);
            let corpo = self.bloco_inline(|s| s.corpo_funcao(f, ret.clone(), true));
            self.linha(format!("{n}.valor = {cab} -> {corpo};"));
            let _ = span;
            return;
        }
        self.linha(format!("{tj} {n} = {cab} -> {corpo};"));
    }

    // ----- atribuição ----------------------------------------------------------------

    /// O que um alvo lido e escrito (`v[próximo()] += 1`) tem para calcular antes.
    fn partes_do_lugar(alvo: &Expr) -> Vec<(&Expr, &'static str)> {
        match &alvo.tipo {
            ExprK::Indice(obj, i) => vec![(obj, "vetor"), (i, "posicao")],
            ExprK::Membro { objeto, .. } => vec![(objeto, "objeto")],
            _ => Vec::new(),
        }
    }

    fn tem_lugar_a_fixar(&self, alvo: &Expr) -> bool {
        self.java()
            && Self::partes_do_lugar(alvo)
                .iter()
                .any(|(x, _)| tem_chamada(x) && !self.lugares.contains_key(&x.id))
    }

    /// `v[próximo()] += 1` lê e escreve na mesma posição, e `próximo()` só pode
    /// ser chamada uma vez: o que tem chamada no alvo vai antes para uma variável.
    fn fixar_lugar(&mut self, alvo: &Expr) -> Vec<Id> {
        if !self.tem_lugar_a_fixar(alvo) {
            return Vec::new();
        }
        let mut fixos = Vec::new();
        for (x, base) in Self::partes_do_lugar(alvo) {
            if eh_simples(x) {
                continue;
            }
            let t = self.tipo(x);
            let tj = self.tj(&t);
            let v = self.para(x, &t);
            let n = self.novo_temp(base);
            self.linha(format!("{tj} {n} = {v};"));
            self.lugares.insert(x.id, Cod::prim(n));
            fixos.push(x.id);
        }
        fixos
    }

    fn soltar_lugar(&mut self, fixos: Vec<Id>) {
        for id in fixos {
            self.lugares.remove(&id);
        }
    }

    fn atribuicao(&mut self, alvo: &Expr, op: Option<OpBin>, valor: &Expr) {
        let ta = self.tipo(alvo);
        let java = self.java();
        // `x ??= v` no Java: `v` só é calculado quando `x` é nulo
        if java && op == Some(OpBin::Coalescencia) {
            let atual = self.ex(alvo);
            self.abrir(format!("if ({} == null)", atual.s));
            self.atribuicao(alvo, None, valor);
            self.fechar();
            return;
        }
        // faixa do tipo com tamanho: o valor novo passa pela conferência
        if let (Some(op), Some(f)) = (op, self.a.faixas_alvo.get(&alvo.id).copied()) {
            let s = if java && self.tipo(valor).eh_aberto() {
                self.binaria(alvo, op, alvo, valor)
            } else {
                let atual = self.ex(alvo);
                let v = self.ex(valor);
                Cod::novo(
                    format!("{} {} {}", atual.em(P_SOMA), op.simbolo(), v.em(P_MUL + 1)),
                    P_SOMA,
                )
            };
            let c = self.com_faixa(f, s, alvo.span);
            self.atribuir(alvo, c.s);
            return;
        }
        // `(a, b) = (b, a)`: cada valor vai para um temporário antes de trocar
        if let (None, ExprK::Tupla(alvos)) = (op, &alvo.tipo) {
            let mut temps = Vec::new();
            if let ExprK::Tupla(valores) = &valor.tipo {
                if valores.len() == alvos.len() {
                    for (a, v) in alvos.iter().zip(valores) {
                        let t = self.tipo(a);
                        let tj = self.tj(&t);
                        let s = self.elemento(v, &t);
                        let tmp = self.novo_temp("troca");
                        self.linha(format!("{tj} {tmp} = {s};"));
                        temps.push(tmp);
                    }
                }
            }
            if temps.is_empty() {
                let tv = self.tipo(valor);
                let tj = self.tj(&tv);
                let s = self.e(valor);
                let tmp = self.novo_temp("valor");
                self.linha(format!("{tj} {tmp} = {s};"));
                for k in 0..alvos.len() {
                    temps.push(if java {
                        format!("{tmp}.item{}()", k + 1)
                    } else {
                        format!("{tmp}.Item{}", k + 1)
                    });
                }
            }
            for (a, t) in alvos.iter().zip(temps) {
                self.atribuir(a, t);
            }
            return;
        }
        let Some(op) = op else {
            let caixa = self.alvo_em_caixa(alvo);
            let v = if caixa {
                self.elemento(valor, &ta)
            } else {
                match &ta {
                    Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere => {
                        self.para(valor, &ta)
                    }
                    _ => self.elemento(valor, &ta),
                }
            };
            self.atribuir(alvo, v);
            return;
        };
        // sem tipo conhecido num dos lados, o apoio faz a conta
        let aberto = ta.eh_aberto() || self.tipo(valor).eh_aberto();
        if java && aberto && op != OpBin::Coalescencia {
            let novo = self.binaria(alvo, op, alvo, valor);
            self.atribuir(alvo, novo.s);
            return;
        }
        // `x op= v` direto quando o alvo é simples
        let simples = self.eh_simples_alvo(alvo) && !self.alvo_em_caixa(alvo);
        let texto = matches!(ta, Tipo::Texto);
        if java && matches!(ta, Tipo::Decimal) && op != OpBin::Coalescencia {
            let a = self.exp(alvo, super::P_PRIM);
            let novo = if op == OpBin::Pot {
                let v = self.e(valor);
                format!("Gandr.decPotencia({a}, {v})")
            } else {
                let v = self.decimal_de(valor);
                format!("Gandr.{}({a}, {v})", super::expr::funcao_decimal(op))
            };
            self.atribuir(alvo, novo);
            return;
        }
        if java && matches!(ta, Tipo::Grande) && op != OpBin::Coalescencia {
            let a = self.exp(alvo, super::P_PRIM);
            let novo = if op == OpBin::Pot {
                let v = self.e(valor);
                format!("{a}.pow((int) {v})")
            } else {
                let v = self.grande(valor);
                let m = super::expr::metodo_grande(op);
                format!("{a}.{m}({v})")
            };
            self.atribuir(alvo, novo);
            return;
        }
        let conferida = java
            .then(|| super::expr::conta_conferida(op, &ta, valor))
            .flatten();
        if simples
            && conferida.is_none()
            && !matches!(op, OpBin::Pot | OpBin::Coalescencia | OpBin::DivInt)
        {
            let a = self.e(alvo);
            let v = if texto {
                self.como_texto(valor).s
            } else if matches!(self.tipo(valor), Tipo::Qualquer)
                && matches!(
                    ta,
                    Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere
                )
            {
                self.para(valor, &ta)
            } else {
                self.e(valor)
            };
            let o = op.simbolo();
            self.linha(format!("{a} {o}= {v};"));
            return;
        }
        // os outros: `alvo = alvo op valor`
        let atual = self.ex(alvo);
        let novo = match op {
            _ if conferida.is_some() => {
                let v = self.para(valor, &ta);
                format!("Gandr.{}({}, {v})", conferida.unwrap_or_default(), atual.s)
            }
            OpBin::Pot => {
                let v = self.e(valor);
                if matches!(ta, Tipo::Inteiro) {
                    if java {
                        format!("Gandr.potencia({}, {v})", atual.s)
                    } else {
                        format!("Gandr.Potencia({}, {v})", atual.s)
                    }
                } else if java {
                    format!("Math.pow({}, {v})", atual.s)
                } else {
                    format!("Math.Pow({}, {v})", atual.s)
                }
            }
            OpBin::Coalescencia => {
                let v = self.ecx(valor);
                if java {
                    format!("Objects.requireNonNullElse({}, {v})", atual.s)
                } else {
                    format!("{} ?? {v}", atual.s)
                }
            }
            OpBin::DivInt if !matches!(ta, Tipo::Inteiro) => {
                let v = self.exp(valor, P_MUL + 1);
                format!("(long) ({} / {v})", atual.em(P_MUL))
            }
            _ => {
                let v = if texto {
                    self.como_texto(valor).em(P_SOMA + 1)
                } else {
                    self.exp(valor, P_MUL + 1)
                };
                let o = match op {
                    OpBin::DivInt => "/",
                    o => o.simbolo(),
                };
                format!("{} {o} {v}", atual.em(P_SOMA))
            }
        };
        self.atribuir(alvo, novo);
    }

    /// O alvo guarda um valor em caixa (elemento de coleção, `Ref`).
    fn alvo_em_caixa(&self, alvo: &Expr) -> bool {
        if !self.java() {
            return false;
        }
        match &alvo.tipo {
            ExprK::Nome(_) => match self.a.refs.get(&alvo.id) {
                Some(Ref::Local(d)) => self.em_ref.contains(d),
                _ => false,
            },
            ExprK::Indice(..) => true,
            _ => false,
        }
    }

    /// Escreve `alvo = valor` (ou `v.set(i, valor)`, `d.put(k, valor)`, `o.setX(valor)`).
    pub fn atribuir(&mut self, alvo: &Expr, valor: String) {
        let java = self.java();
        match &alvo.tipo {
            ExprK::Indice(obj, i) => {
                // `operador []=` de uma classe
                if let Some(c) = self.classe_de(obj) {
                    if self.tem_operador(&c, "[]=") {
                        let o = self.exp(obj, P_PRIM);
                        // um genérico (`K`) pede `Long`: o literal ganha o `L`
                        let k = self.ecx(i);
                        let m = if java {
                            "definirNoIndice".to_string()
                        } else {
                            super::poo::pascal("definirNoIndice")
                        };
                        self.linha(format!("{o}.{m}({k}, {valor});"));
                        return;
                    }
                }
                let to = self.tipo(obj);
                let o = self.exp(obj, P_PRIM);
                match &to {
                    Tipo::Qualquer | Tipo::Generico(..) => {
                        // o apoio olha na hora o que o valor é
                        let k = self.ecx(i);
                        let f = if java {
                            "Gandr.definirValor"
                        } else {
                            "Gandr.DefinirValor"
                        };
                        self.linha(format!("{f}({o}, {k}, {valor});"));
                    }
                    Tipo::Dicionario(k, _) => {
                        let k = (**k).clone();
                        let ki = self.elemento(i, &k);
                        if java {
                            self.linha(format!("{o}.put({ki}, {valor});"));
                        } else {
                            self.linha(format!("{o}[{ki}] = {valor};"));
                        }
                    }
                    _ => {
                        let s = self.indice_int(i);
                        if java {
                            self.linha(format!("{o}.set({s}, {valor});"));
                        } else {
                            self.linha(format!("{o}[{s}] = {valor};"));
                        }
                    }
                }
            }
            ExprK::Membro { objeto, nome, .. } => {
                if let Some(c) = self.classe_ou_estatica(objeto) {
                    if let Some((_, true)) = self.propriedade(&c, nome) {
                        let o = self.exp(objeto, P_PRIM);
                        let m = self.acessor(nome, true);
                        if java {
                            self.linha(format!("{o}.{m}({valor});"));
                        } else {
                            self.linha(format!("{o}.{m} = {valor};"));
                        }
                        return;
                    }
                    // `{ obter; }` só se escreve no construtor: o campo por trás
                    // no Java, a própria propriedade no C#
                    if !java && self.propriedade_automatica(&c, nome) {
                        let o = self.exp(objeto, P_PRIM);
                        let m = self.acessor(nome, false);
                        self.linha(format!("{o}.{m} = {valor};"));
                        return;
                    }
                }
                if self.dinamico(objeto) {
                    let o = self.e(objeto);
                    let nm = self.nome_membro(nome);
                    let q = self.quem();
                    let f = if java {
                        "Gandr.definirCampo"
                    } else {
                        "Gandr.DefinirCampo"
                    };
                    self.linha(format!("{f}({o}, \"{nm}\", {valor}, {q});"));
                    return;
                }
                let o = self.exp(objeto, P_PRIM);
                let nm = self.nome_membro(nome);
                self.linha(format!("{o}.{nm} = {valor};"));
            }
            _ => {
                self.sem_estreito = true;
                let a = self.e(alvo);
                self.sem_estreito = false;
                self.linha(format!("{a} = {valor};"));
            }
        }
    }

    // ----- laços ---------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn para_numerico(
        &mut self,
        var: &Decl,
        inicio: &Expr,
        fim: &Expr,
        passo: Option<&Expr>,
        contagem: Contagem,
        bloco: Option<&Bloco>,
        corpo: &mut dyn FnMut(&mut Self),
        rotulo: Option<&Rotulo>,
    ) {
        let java = self.java();
        let inclusivo = !matches!(contagem, Contagem::Intervalo { inclusivo: false });
        let n = self.nome_decl(var);
        // sem tipo, o apoio confere que os limites são inteiros
        let aberto = [Some(inicio), Some(fim), passo]
            .into_iter()
            .flatten()
            .any(|x| self.tipo(x).eh_aberto());
        let ini = if java && aberto {
            self.ecx(inicio)
        } else {
            self.e(inicio)
        };
        // o que muda durante o laço é calculado uma vez só, na entrada
        let mut guardados = String::new();
        let f = if java && aberto {
            self.ecx(fim)
        } else if java && !crate::comum::fixo_no_laco(fim, bloco, self.a) {
            let (t, f) = (self.novo_temp("fim"), self.e(fim));
            guardados.push_str(&format!(", {t} = {f}"));
            t
        } else {
            self.exp(fim, P_REL + 1)
        };
        let sinal = match passo {
            None => Some(1),
            Some(p) => literal_inteiro(p).map(|k| k.signum()),
        };
        let r = self.rotulo(rotulo);
        let tj = "long";
        let menor = if inclusivo { "<=" } else { "<" };
        let maior = if inclusivo { ">=" } else { ">" };
        let cab = match (passo, sinal) {
            _ if java && aberto => {
                let p = match passo {
                    Some(p) => self.ecx(p),
                    None => "1L".into(),
                };
                match contagem {
                    Contagem::DeAte => format!("{r}for (long {n} : Gandr.deAte({ini}, {f}, {p}))"),
                    Contagem::Intervalo { .. } if passo.is_none() => {
                        format!("{r}for (long {n} : Gandr.intervalo({ini}, {f}, {inclusivo}))")
                    }
                    Contagem::Intervalo { .. } => {
                        format!("{r}for (long {n} : Gandr.intervalo({ini}, {f}, {inclusivo}, {p}))")
                    }
                }
            }
            (None, _) => format!("{r}for ({tj} {n} = {ini}{guardados}; {n} {menor} {f}; {n}++)"),
            (Some(p), Some(s)) if s != 0 => {
                let lit = literal_inteiro(p);
                let ps = self.e(p);
                let cmp = if s > 0 { menor } else { maior };
                let inc = match lit {
                    Some(1) => format!("{n}++"),
                    Some(-1) => format!("{n}--"),
                    Some(k) if k < 0 => format!("{n} -= {}", -k),
                    _ => format!("{n} += {ps}"),
                };
                format!("{r}for ({tj} {n} = {ini}{guardados}; {n} {cmp} {f}; {inc})")
            }
            (Some(p), _) if java => {
                let (t, ps) = (self.novo_temp("passo"), self.e(p));
                let conferido = match contagem {
                    Contagem::DeAte => "passoDoPara",
                    Contagem::Intervalo { .. } => "passoDoIntervalo",
                };
                format!(
                    "{r}for ({tj} {n} = {ini}{guardados}, {t} = Gandr.{conferido}({ps}); {t} > 0 ? {n} {menor} {f} : {n} {maior} {f}; {n} += {t})"
                )
            }
            (Some(p), _) => {
                let ps = self.e(p);
                format!(
                    "{r}for ({tj} {n} = {ini}; {ps} > 0 ? {n} {menor} {f} : {n} {maior} {f}; {n} += {ps})"
                )
            }
        };
        self.abrir(cab);
        self.lacos.push(Laco);
        let copia = self.copias_laco.contains(&var.id);
        if copia {
            let c = format!("final{}", super::poo::pascal(&n));
            if java {
                self.linha(format!("final long {c} = {n};"));
            } else {
                self.linha(format!("long {c} = {n};"));
            }
            self.troca.insert(var.id, c);
        }
        corpo(self);
        if copia {
            self.troca.remove(&var.id);
        }
        self.lacos.pop();
        self.fechar();
    }

    pub fn para_cada(
        &mut self,
        alvo: &Alvo,
        iteravel: &Expr,
        bloco: Option<&Bloco>,
        corpo: &mut dyn FnMut(&mut Self),
        rotulo: Option<&Rotulo>,
    ) {
        let java = self.java();
        // `para i em 0..n`: o `for` de contagem
        if let (
            ExprK::Intervalo {
                inicio,
                fim,
                inclusivo,
                passo,
            },
            Alvo::Nome(d),
        ) = (&iteravel.tipo, alvo)
        {
            if java || matches!(self.tipo(inicio), Tipo::Inteiro) {
                let contagem = Contagem::Intervalo {
                    inclusivo: *inclusivo,
                };
                self.para_numerico(
                    d,
                    inicio,
                    fim,
                    passo.as_deref(),
                    contagem,
                    bloco,
                    corpo,
                    rotulo,
                );
                return;
            }
        }
        let t = self.tipo(iteravel);
        let r = self.rotulo(rotulo);
        let fe = if java { "for" } else { "foreach" };
        let sep = if java { ":" } else { "in" };
        // dicionário com par (chave, valor)
        if let (Tipo::Dicionario(k, v), Alvo::Tupla(itens, _)) = (&t, alvo) {
            if itens.len() == 2 && !self.a.para_chaves.contains(&iteravel.id) {
                let o = self.exp(iteravel, P_PRIM);
                let par = self.novo_temp("par");
                if java {
                    let o = if crate::comum::muda_no_laco(alvo, iteravel, bloco, self.a) {
                        format!("new LinkedHashMap<>({o})")
                    } else {
                        o
                    };
                    let tk = self.tjc(k);
                    let tv = self.tjc(v);
                    self.abrir(format!(
                        "{r}for (Map.Entry<{tk}, {tv}> {par} : {o}.entrySet())"
                    ));
                    self.lacos.push(Laco);
                    self.desestruturar(&itens[0], &format!("{par}.getKey()"), k);
                    self.desestruturar(&itens[1], &format!("{par}.getValue()"), v);
                } else {
                    self.abrir(format!("{r}foreach (var {par} in {o})"));
                    self.lacos.push(Laco);
                    self.desestruturar(&itens[0], &format!("{par}.Key"), k);
                    self.desestruturar(&itens[1], &format!("{par}.Value"), v);
                }
                corpo(self);
                self.lacos.pop();
                self.fechar();
                return;
            }
        }
        // `d.itens()`: os pares direto do mapa
        if let (ExprK::Chamada { funcao, args }, Alvo::Tupla(itens, _)) = (&iteravel.tipo, alvo) {
            if let ExprK::Membro { objeto, nome, .. } = &funcao.tipo {
                if nome == "itens" && args.is_empty() && itens.len() == 2 {
                    if let Tipo::Dicionario(k, v) = self.tipo(objeto) {
                        let o = self.exp(objeto, P_PRIM);
                        let par = self.novo_temp("par");
                        if java {
                            let o = if crate::comum::muda_no_laco(alvo, objeto, bloco, self.a) {
                                format!("new LinkedHashMap<>({o})")
                            } else {
                                o
                            };
                            let tk = self.tjc(&k);
                            let tv = self.tjc(&v);
                            self.abrir(format!(
                                "{r}for (Map.Entry<{tk}, {tv}> {par} : {o}.entrySet())"
                            ));
                            self.lacos.push(Laco);
                            self.desestruturar(&itens[0], &format!("{par}.getKey()"), &k);
                            self.desestruturar(&itens[1], &format!("{par}.getValue()"), &v);
                        } else {
                            self.abrir(format!("{r}foreach (var {par} in {o})"));
                            self.lacos.push(Laco);
                            self.desestruturar(&itens[0], &format!("{par}.Key"), &k);
                            self.desestruturar(&itens[1], &format!("{par}.Value"), &v);
                        }
                        corpo(self);
                        self.lacos.pop();
                        self.fechar();
                        return;
                    }
                }
            }
        }
        let el = match &t {
            Tipo::Vetor(x) | Tipo::Conjunto(x) => (**x).clone(),
            Tipo::Dicionario(k, _) => (**k).clone(),
            Tipo::Texto => Tipo::Caractere,
            Tipo::Intervalo => Tipo::Inteiro,
            _ => Tipo::Qualquer,
        };
        let o = self.exp(iteravel, P_PRIM);
        let muda = java && crate::comum::muda_no_laco(alvo, iteravel, bloco, self.a);
        let it = match &t {
            Tipo::Vetor(_) if muda => format!("Gandr.vivo({o})"),
            Tipo::Conjunto(_) if muda => format!("new ArrayList<>({o})"),
            Tipo::Dicionario(..) if muda => format!("new ArrayList<>({o}.keySet())"),
            Tipo::Texto => {
                if java {
                    format!("{o}.toCharArray()")
                } else {
                    o
                }
            }
            Tipo::Dicionario(..) => {
                if java {
                    format!("{o}.keySet()")
                } else {
                    format!("{o}.Keys")
                }
            }
            Tipo::Qualquer => {
                if java && !matches!(alvo, Alvo::Nome(_)) {
                    format!("Gandr.iteravelPares({o})")
                } else if java {
                    format!("Gandr.iteravel({o})")
                } else {
                    format!("Gandr.Iteravel({o})")
                }
            }
            _ => o,
        };
        match alvo {
            Alvo::Nome(d) => {
                let td = self.tipo_decl(d.id);
                let td = if td.eh_aberto() { el.clone() } else { td };
                let n = self.nome_decl(d);
                let tj = self.tj(&td);
                // `Gandr.iteravel` dá `Object`; a variável tem o tipo das linhas
                let it = if java && matches!(t, Tipo::Qualquer) && !td.eh_aberto() {
                    let tc = self.tjc(&td);
                    format!("(Iterable<{tc}>) (Iterable<?>) {it}")
                } else {
                    it
                };
                self.abrir(format!("{r}{fe} ({tj} {n} {sep} {it})"));
                self.lacos.push(Laco);
            }
            _ => {
                let tmp = self.novo_temp("item");
                let tj = self.tj(&el);
                self.abrir(format!("{r}{fe} ({tj} {tmp} {sep} {it})"));
                self.lacos.push(Laco);
                self.desestruturar(alvo, &tmp, &el);
            }
        }
        corpo(self);
        self.lacos.pop();
        self.fechar();
    }

    // ----- exceções ------------------------------------------------------------------

    fn tente(
        &mut self,
        corpo: &Bloco,
        pegues: &[Pegue],
        senao: Option<&Bloco>,
        finalmente: Option<&Bloco>,
        _span: Span,
    ) {
        let java = self.java();
        // os `catch` que entram: um `pegue` cujos erros já foram pegos acima
        // nunca roda (W0106); o Java e o C# recusam esse `catch`
        let mut catches: Vec<(Vec<String>, String, &Bloco, Option<&Expr>)> = Vec::new();
        let mut pegos: Vec<String> = Vec::new();
        for p in pegues {
            let mut tipos = Vec::new();
            if let Some(t) = &p.tipo {
                tipos.push(t);
            }
            tipos.extend(p.outros_tipos.iter());
            let gandr: Vec<String> = if tipos.is_empty() {
                vec!["Erro".into()]
            } else {
                tipos
                    .iter()
                    .map(|t| nome_tipo_ast(t).unwrap_or_default())
                    .collect()
            };
            if gandr
                .iter()
                .all(|n| pegos.iter().any(|a| self.erro_herda(n, a)))
            {
                continue;
            }
            // um `pegue ... quando` pode deixar o erro passar: não cobre os de baixo
            if p.filtro.is_none() {
                pegos.extend(gandr);
            }
            let nomes: Vec<String> = if tipos.is_empty() {
                vec![if java {
                    "RuntimeException".into()
                } else {
                    "Exception".into()
                }]
            } else {
                let mut v = Vec::new();
                for t in tipos {
                    let n = nome_tipo_ast(t).unwrap_or_default();
                    for x in self.excecao_alvo(&n) {
                        if !v.contains(&x) {
                            v.push(x);
                        }
                    }
                }
                v
            };
            let var = match &p.decl {
                Some(d) => self.nome_decl(d),
                None => self.novo_temp("erro"),
            };
            catches.push((nomes, var, &p.corpo, p.filtro.as_ref()));
        }
        // `senão` roda quando o corpo termina sem erro, e um erro dentro dele não
        // passa pelos `pegue`: o corpo e os `catch` ficam num `try` de dentro, e o
        // `senão` depois dele, só se nenhum `catch` rodou
        let falhou = senao.map(|_| self.novo_temp("falhou"));
        if let Some(f) = &falhou {
            let tb = if java { "boolean" } else { "bool" };
            self.linha(format!("{tb} {f} = false;"));
        }
        let por_fora = senao.is_some() && finalmente.is_some();
        if por_fora {
            self.abrir("try");
        }
        if catches.is_empty() && (senao.is_some() || finalmente.is_none()) {
            // nada a pegar: o corpo roda direto
            self.bloco(corpo);
        } else {
            self.abrir("try");
            self.bloco(corpo);
            if java && catches.iter().any(|c| c.3.is_some()) {
                self.catches_com_filtro(&catches, falhou.as_deref());
            }
            for (nomes, var, bloco, filtro) in &catches {
                if java && catches.iter().any(|c| c.3.is_some()) {
                    break;
                }
                let quando = filtro.map(|f| self.condicao(f).s);
                if java {
                    self.emendar(format!("catch ({} {var})", nomes.join(" | ")));
                } else if nomes.len() == 1 {
                    match &quando {
                        Some(q) => self.emendar(format!("catch ({} {var}) when ({q})", nomes[0])),
                        None => self.emendar(format!("catch ({} {var})", nomes[0])),
                    }
                } else {
                    let tipos = nomes
                        .iter()
                        .map(|n| format!("{var} is {n}"))
                        .collect::<Vec<_>>()
                        .join(" || ");
                    match &quando {
                        Some(q) => self
                            .emendar(format!("catch (Exception {var}) when (({tipos}) && ({q}))")),
                        None => self.emendar(format!("catch (Exception {var}) when ({tipos})")),
                    }
                }
                if let Some(f) = &falhou {
                    self.linha(format!("{f} = true;"));
                }
                self.bloco(bloco);
            }
            if !por_fora {
                if let (Some(f), None) = (finalmente, senao) {
                    self.emendar("finally");
                    self.bloco(f);
                }
            }
            self.fechar();
        }
        if let (Some(s), Some(f)) = (senao, &falhou) {
            if catches.is_empty() {
                self.bloco(s);
            } else {
                self.abrir(format!("if (!{f})"));
                self.bloco(s);
                self.fechar();
            }
        }
        if por_fora {
            self.emendar("finally");
            if let Some(f) = finalmente {
                self.bloco(f);
            }
            self.fechar();
        }
    }

    /// Os `catch` do Java quando algum `pegue` tem `quando`: o Java não filtra um
    /// `catch`, então um só `catch (Throwable)` escolhe o `pegue` numa cadeia de `if`,
    /// testando o tipo e o filtro em ordem, e devolve o erro que nenhum pegou.
    fn catches_com_filtro(
        &mut self,
        catches: &[(Vec<String>, String, &Bloco, Option<&Expr>)],
        falhou: Option<&str>,
    ) {
        let erro = self.novo_temp("erro");
        let qual = self.novo_temp("qual");
        self.emendar(format!("catch (Throwable {erro})"));
        self.linha(format!("int {qual} = -1;"));
        let tipo_var = |nomes: &[String]| -> String {
            if nomes.len() == 1 {
                nomes[0].clone()
            } else if nomes.iter().any(|n| n == "StackOverflowError") {
                "Throwable".into()
            } else {
                "RuntimeException".into()
            }
        };
        for (k, (nomes, var, _, filtro)) in catches.iter().enumerate() {
            let teste = nomes
                .iter()
                .map(|n| format!("{erro} instanceof {n}"))
                .collect::<Vec<_>>()
                .join(" || ");
            let guarda = if k == 0 {
                teste
            } else {
                format!("{qual} < 0 && ({teste})")
            };
            match filtro {
                Some(f) => {
                    self.abrir(format!("if ({guarda})"));
                    self.linha(format!("{t} {var} = ({t}) {erro};", t = tipo_var(nomes)));
                    let c = self.condicao(f).s;
                    self.linha(format!("if ({c}) {qual} = {k};"));
                    self.fechar();
                }
                None => self.linha(format!("if ({guarda}) {qual} = {k};")),
            }
        }
        for (k, (nomes, var, bloco, _)) in catches.iter().enumerate() {
            if k == 0 {
                self.abrir(format!("if ({qual} == {k})"));
            } else {
                self.emendar(format!("else if ({qual} == {k})"));
            }
            self.linha(format!("{t} {var} = ({t}) {erro};", t = tipo_var(nomes)));
            if let Some(f) = falhou {
                self.linha(format!("{f} = true;"));
            }
            self.bloco(bloco);
        }
        self.emendar("else");
        self.linha(format!("throw {erro};"));
        self.fechar();
    }

    /// `filho` é `ancestral` ou herda dele (todos os erros herdam de `Erro`).
    fn erro_herda(&self, filho: &str, ancestral: &str) -> bool {
        if ancestral == "Erro" {
            return true;
        }
        let mut atual = filho.to_string();
        for _ in 0..64 {
            if atual == ancestral {
                return true;
            }
            let pai = self
                .classes
                .get(&atual)
                .and_then(|i| i.classe.pai.as_ref())
                .and_then(nome_tipo_ast);
            match pai {
                Some(p) => atual = p,
                None => return false,
            }
        }
        false
    }

    /// As exceções do alvo que um erro do Gandr pega.
    fn excecao_alvo(&self, nome: &str) -> Vec<String> {
        let java = self.java();
        if nome == "ErroDeEstouroDePilha" {
            // a JVM avisa com um `Error`, não com uma exceção comum; o .NET
            // encerra o processo e não deixa pegar
            return vec![if java {
                "StackOverflowError".into()
            } else {
                "InsufficientExecutionStackException".into()
            }];
        }
        let mut v = vec![self.nome_classe(nome)];
        let extra: &[&str] = match (nome, java) {
            ("Erro", true) => return vec!["RuntimeException".into()],
            ("Erro", false) => return vec!["Exception".into()],
            ("ErroDeIndice", true) => &["IndexOutOfBoundsException"],
            ("ErroDeIndice", false) => &["ArgumentOutOfRangeException"],
            ("ErroAritmetico", true) => &["ArithmeticException"],
            ("ErroAritmetico", false) => &["DivideByZeroException"],
            ("ErroDeConversao", true) => &["NumberFormatException"],
            ("ErroDeConversao", false) => &["FormatException"],
            ("ErroDeNulo", true) => &["NullPointerException"],
            ("ErroDeNulo", false) => &["NullReferenceException"],
            ("ErroDeChave", false) => &["KeyNotFoundException"],
            ("ErroDeTipo", true) => &["ClassCastException"],
            ("ErroDeTipo", false) => &["InvalidCastException"],
            _ => &[],
        };
        v.extend(extra.iter().map(|s| s.to_string()));
        v
    }

    // ----- se var --------------------------------------------------------------------

    fn se_var(
        &mut self,
        padrao: &Padrao,
        valor: &Expr,
        entao: &Bloco,
        senao: Option<&Instr>,
        span: Span,
    ) {
        let tv = self.tipo(valor);
        let v = self.e(valor);
        let tmp = if matches!(valor.tipo, ExprK::Nome(_)) {
            v
        } else {
            let t = self.novo_temp("valor");
            let tj = self.tj(&tv);
            self.linha(format!("{tj} {t} = {v};"));
            t
        };
        let interno = match &tv {
            Tipo::Opcional(x) => (**x).clone(),
            t => t.clone(),
        };
        let mut ligacoes = Vec::new();
        let mut conds = vec![format!("{tmp} != null")];
        if let Some(c) = self.padrao(padrao, &tmp, &interno, &mut ligacoes, span) {
            if c != "true" {
                conds.push(c);
            }
        }
        self.abrir(format!("if ({})", conds.join(" && ")));
        self.declarar_ligacoes(&ligacoes);
        self.bloco(entao);
        if let Some(s) = senao {
            self.emendar("else");
            self.instr_corpo(s);
        }
        self.fechar();
    }
}

impl Emissor<'_> {
    /// `enquanto var nó = atual { ... }`: o valor é lido a cada volta e o laço
    /// para quando ele é nulo ou não casa com o padrão.
    fn enquanto_var(
        &mut self,
        padrao: &Padrao,
        valor: &Expr,
        corpo: &Bloco,
        rotulo: Option<&Rotulo>,
        span: Span,
    ) {
        let r = self.rotulo(rotulo);
        self.abrir(format!("{r}while (true)"));
        self.lacos.push(Laco);
        let tv = self.tipo(valor);
        let v = self.e(valor);
        let tmp = self.novo_temp("valor");
        let tj = self.tj(&tv);
        self.linha(format!("{tj} {tmp} = {v};"));
        let interno = match &tv {
            Tipo::Opcional(x) => (**x).clone(),
            t => t.clone(),
        };
        let mut ligacoes = Vec::new();
        let mut conds = vec![format!("{tmp} != null")];
        if let Some(c) = self.padrao(padrao, &tmp, &interno, &mut ligacoes, span) {
            if c != "true" {
                conds.push(c);
            }
        }
        self.linha(format!("if (!({})) break;", conds.join(" && ")));
        self.declarar_ligacoes(&ligacoes);
        self.bloco(corpo);
        self.lacos.pop();
        self.fechar();
    }
}

pub(crate) fn literal_inteiro(e: &Expr) -> Option<i64> {
    match &e.tipo {
        ExprK::Inteiro(n) => Some(*n),
        ExprK::Unaria(OpUn::Neg, x) => match &x.tipo {
            ExprK::Inteiro(n) => Some(-n),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn nome_rotulo(n: &str) -> String {
    gandr_diagnosticos::sem_acentos(n).replace(['-', ' '], "_")
}

/// Algum `pare` dentro de `v` sai do laço de rótulo `rotulo`? `interno` diz que
/// já estamos dentro de outro laço, onde um `pare` sem rótulo sai só dele.
fn sai_do_laco(v: &[Instr], rotulo: Option<&str>, interno: bool) -> bool {
    v.iter().any(|i| sai_instr(i, rotulo, interno))
}

fn sai_instr(i: &Instr, rotulo: Option<&str>, interno: bool) -> bool {
    let alvo = |r: &Option<Rotulo>| match r {
        None => !interno,
        Some(r) => Some(r.nome.as_str()) == rotulo,
    };
    let b = |b: &Bloco, interno: bool| sai_do_laco(&b.instrucoes, rotulo, interno);
    match &i.tipo {
        InstrK::Sustar(r) => alvo(r),
        InstrK::SustarValor { rotulo: r, .. } => alvo(r),
        InstrK::Se { entao, senao, .. } | InstrK::SeVar { entao, senao, .. } => {
            b(entao, interno)
                || senao
                    .as_deref()
                    .is_some_and(|s| sai_instr(s, rotulo, interno))
        }
        InstrK::Bloco(x) | InstrK::Tendo { corpo: x, .. } => b(x, interno),
        InstrK::Escolha { casos, padrao, .. } => {
            casos.iter().any(|c| b(&c.corpo, interno))
                || padrao.as_ref().is_some_and(|p| b(p, interno))
        }
        InstrK::Tente {
            corpo,
            pegues,
            senao,
            finalmente,
        } => {
            b(corpo, interno)
                || pegues.iter().any(|p| b(&p.corpo, interno))
                || senao.as_ref().is_some_and(|x| b(x, interno))
                || finalmente.as_ref().is_some_and(|x| b(x, interno))
        }
        InstrK::Enquanto { corpo, .. }
        | InstrK::Fazer { corpo, .. }
        | InstrK::Repita { corpo, .. }
        | InstrK::ParaNumerico { corpo, .. }
        | InstrK::ParaCada { corpo, .. }
        | InstrK::ParaC { corpo, .. }
        | InstrK::EnquantoVar { corpo, .. } => b(corpo, true),
        _ => false,
    }
}

/// `((T) x)` → `x`, quando o texto todo é uma conversão entre parênteses:
/// Java e C# não aceitam uma conversão sozinha como instrução.
fn sem_conversao(s: &str) -> Option<&str> {
    let dentro = s.strip_prefix('(')?.strip_suffix(')')?;
    // os parênteses de fora fecham no fim?
    let mut nivel = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '(' => nivel += 1,
            ')' => {
                nivel -= 1;
                if nivel == 0 && i + 1 != s.len() {
                    return None;
                }
            }
            _ => {}
        }
    }
    let resto = dentro.strip_prefix('(')?;
    let fim = resto.find(')')?;
    let tipo = &resto[..fim];
    if tipo.is_empty() || tipo.contains('(') {
        return None;
    }
    let x = resto[fim + 1..].trim();
    (x.ends_with(')') && !x.starts_with('(')).then_some(x)
}
