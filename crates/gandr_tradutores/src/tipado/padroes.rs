//! `escolha` e `se var` no Java e no C#: cada padrão vira uma condição e uma
//! lista de nomes com tipo a declarar.

use super::expr::nome_tipo_ast;
use super::*;
use gandr_semantica::{chave_padrao, padrao_de_caso, InfoPadrao, TesteTipo};

/// Nome no alvo, tipo no alvo e valor de um nome ligado por um padrão.
pub(crate) type Ligacao = (String, String, String);

#[derive(Default)]
pub(crate) struct Casamento {
    pub conds: Vec<String>,
    pub ligacoes: Vec<Ligacao>,
}

impl<'a> Emissor<'a> {
    fn juntar_e(&self, conds: &[String]) -> String {
        if conds.is_empty() {
            return "true".into();
        }
        conds
            .iter()
            .map(|c| {
                if conds.len() > 1 && (c.contains(" || ") || c.contains(" ? ")) {
                    format!("({c})")
                } else {
                    c.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" && ")
    }

    /// Para o `se var`: a condição do padrão (sem o teste de nulo) e as ligações.
    pub fn padrao(
        &mut self,
        p: &Padrao,
        alvo: &str,
        tipo: &Tipo,
        ligacoes: &mut Vec<Ligacao>,
        span: Span,
    ) -> Option<String> {
        let _ = span;
        let mut c = Casamento::default();
        let caixa = !matches!(
            tipo,
            Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere
        );
        self.casar(p, alvo, tipo, caixa, &mut c);
        ligacoes.extend(c.ligacoes);
        let conds: Vec<String> = c
            .conds
            .into_iter()
            .filter(|x| *x != format!("{alvo} != null"))
            .collect();
        Some(self.juntar_e(&conds))
    }

    pub fn declarar_ligacoes(&mut self, ligacoes: &[Ligacao]) {
        for (n, t, v) in ligacoes {
            if n == v {
                continue;
            }
            self.linha(format!("{t} {n} = {v};"));
        }
    }

    fn tipo_ligacao(&self, d: &Decl, sub: &Tipo) -> String {
        let t = self.tipo_decl(d.id);
        let t = if t.eh_aberto() { sub.clone() } else { t };
        if t.eh_aberto() {
            return "var".into();
        }
        self.tj(&t)
    }

    /// Nome da enumeração (no programa) pela global da classe.
    fn classe_do_global(&self, g: u32) -> Option<String> {
        self.a
            .classes
            .values()
            .find(|c| c.global == g)
            .map(|c| c.nome.clone())
    }

    fn teste_variante(&self, alvo: &str, en: &str, var: &str) -> String {
        let enj = self.nome_classe(en);
        let vj = self.nome_membro(var);
        let java = self.java();
        if self.variante_tem_dados(en, var) {
            if java {
                format!("{alvo} instanceof {enj}.{vj}")
            } else {
                format!("{alvo} is {enj}.{vj}")
            }
        } else {
            format!("{alvo} == {enj}.{vj}")
        }
    }

    /// O campo `k` de uma variante (e o tipo dele).
    fn campo_variante(&self, alvo: &str, en: &str, var: &str, k: usize) -> (String, Tipo) {
        let java = self.java();
        let enj = self.nome_classe(en);
        let vj = self.nome_membro(var);
        let Some(i) = self.classes.get(en) else {
            return (alvo.to_string(), Tipo::Qualquer);
        };
        let Some(v) = i.classe.variantes.iter().find(|v| v.nome.nome == var) else {
            return (alvo.to_string(), Tipo::Qualquer);
        };
        let Some((d, _)) = v.campos.get(k) else {
            return (alvo.to_string(), Tipo::Qualquer);
        };
        let c = self.nome_membro(&d.nome);
        let t = self.tipo_decl(d.id);
        if java {
            (format!("(({enj}.{vj}) {alvo}).{c}()"), t)
        } else {
            (format!("(({enj}.{vj}) {alvo}).{c}"), t)
        }
    }

    fn primitivo_java(&self, k: u8) -> &'static str {
        let java = self.java();
        match (k, java) {
            (0, true) => "Long",
            (1, true) => "Double",
            (2, true) => "String",
            (3, true) => "Boolean",
            (4, true) => "Character",
            (5, true) => "List",
            (6, true) => "Map",
            (7, true) => "Tupla",
            (8, true) => "Set",
            (10, true) => "Object",
            (0, false) => "long",
            (1, false) => "double",
            (2, false) => "string",
            (3, false) => "bool",
            (4, false) => "char",
            (5, false) => "System.Collections.IList",
            (6, false) => "System.Collections.IDictionary",
            (7, false) => "System.Runtime.CompilerServices.ITuple",
            (8, false) => "System.Collections.IEnumerable",
            _ => "object",
        }
    }

    fn eh_tipo(&self, alvo: &str, nome: &str) -> String {
        if self.java() {
            format!("{alvo} instanceof {nome}")
        } else {
            format!("{alvo} is {nome}")
        }
    }

    /// Igualdade entre o valor (texto `alvo`, do tipo `tipo`) e um literal.
    fn igual_a(&mut self, alvo: &str, tipo: &Tipo, caixa: bool, e: &Expr) -> String {
        let java = self.java();
        if matches!(e.tipo, ExprK::Nulo) {
            return format!("{alvo} == null");
        }
        let prim = matches!(
            tipo,
            Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere
        );
        if prim && !caixa {
            let v = self.para(e, tipo);
            return format!("{alvo} == {v}");
        }
        if !java {
            let v = self.e(e);
            return format!("Equals({alvo}, {v})");
        }
        if matches!(tipo, Tipo::Texto) {
            let v = self.exp(e, P_PRIM);
            return format!("{v}.equals({alvo})");
        }
        // um valor de enumeração sem dados é único
        if let ExprK::Membro { .. } | ExprK::Nome(_) = &e.tipo {
            if self.a.variantes_nome.contains_key(&e.id) {
                let v = self.e(e);
                return format!("{alvo} == {v}");
            }
        }
        // `caso 1` também casa com 1.0
        if tipo.eh_aberto() {
            let v = self.ecx(e);
            return format!("Gandr.igual({alvo}, {v})");
        }
        let v = if prim {
            let c = self.ex(e);
            self.caixa(c)
        } else {
            self.ecx(e)
        };
        format!("Objects.equals({alvo}, {v})")
    }

    pub fn casar(&mut self, p: &Padrao, alvo: &str, tipo: &Tipo, caixa: bool, c: &mut Casamento) {
        let java = self.java();
        let info = self
            .a
            .padroes_completos
            .get(&chave_padrao(p))
            .cloned()
            .unwrap_or(InfoPadrao::Sempre);
        let nao_nulo = format!("{alvo} != null");
        let nulavel = caixa
            || !matches!(
                tipo,
                Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere
            );
        match (&info, p) {
            (InfoPadrao::Sempre, _) => {}
            (InfoPadrao::NaoNulo, _) => {
                if nulavel {
                    c.conds.push(nao_nulo.clone())
                }
            }
            (InfoPadrao::Igual, Padrao::Valor(e)) => {
                let s = self.igual_a(alvo, tipo, caixa, e);
                c.conds.push(s);
            }
            (
                InfoPadrao::Intervalo,
                Padrao::Intervalo {
                    inicio,
                    fim,
                    inclusivo,
                    ..
                },
            ) => {
                if java && tipo.eh_aberto() {
                    let (a, b) = (self.ecx(inicio), self.ecx(fim));
                    c.conds
                        .push(format!("Gandr.entre({alvo}, {a}, {b}, {inclusivo})"));
                    return;
                }
                if nulavel {
                    c.conds.push(nao_nulo.clone());
                }
                let t = if tipo.eh_aberto() {
                    self.tipo(inicio)
                } else {
                    tipo.clone()
                };
                let a = self.para(inicio, &t);
                let b = self.para(fim, &t);
                let o = if *inclusivo { "<=" } else { "<" };
                let al = if tipo.eh_aberto() {
                    format!("(({}) {alvo})", self.tjc(&t))
                } else {
                    alvo.to_string()
                };
                c.conds.push(format!("{a} <= {al} && {al} {o} {b}"));
            }
            (InfoPadrao::Tipo(t), _) => {
                let nome = match p {
                    Padrao::Tipo { tipo, .. } => nome_tipo_ast(tipo).unwrap_or_default(),
                    Padrao::Nome(d) => d.nome.clone(),
                    _ => String::new(),
                };
                let s = match t {
                    TesteTipo::Primitivo(9) => format!("{alvo} == null"),
                    TesteTipo::Primitivo(k) => {
                        let n = self.primitivo_java(*k);
                        self.eh_tipo(alvo, n)
                    }
                    TesteTipo::Classe(g) => {
                        let n = self.classe_do_global(*g).unwrap_or(nome.clone());
                        let nj = self.nome_classe(&n);
                        self.eh_tipo(alvo, &nj)
                    }
                };
                c.conds.push(s);
            }
            (InfoPadrao::Variante { classe, .. }, _) => {
                let nome = match p {
                    Padrao::Construtor { nome, .. } => nome.clone(),
                    Padrao::Tipo { tipo, .. } => nome_tipo_ast(tipo).unwrap_or_default(),
                    Padrao::Nome(d) => d.nome.clone(),
                    Padrao::Valor(e) => match &e.tipo {
                        ExprK::Nome(n) => n.clone(),
                        ExprK::Membro { nome, .. } => nome.clone(),
                        _ => String::new(),
                    },
                    _ => String::new(),
                };
                let nome = nome.rsplit('.').next().unwrap_or(&nome).to_string();
                let en = self
                    .classe_do_global(*classe)
                    .unwrap_or_else(|| self.enum_da_variante(&nome));
                c.conds.push(self.teste_variante(alvo, &en, &nome));
            }
            (
                InfoPadrao::Objeto {
                    classe,
                    testar_classe: true,
                    ..
                },
                Padrao::Construtor { nome, .. },
            ) => {
                let n = self.classe_do_global(*classe).unwrap_or(nome.clone());
                let nj = self.nome_classe(&n);
                c.conds.push(self.eh_tipo(alvo, &nj));
            }
            (InfoPadrao::Tupla { testar: true }, Padrao::Tupla(itens, _)) => {
                if java {
                    c.conds
                        .push(format!("{alvo} instanceof Tupla{}", itens.len()));
                } else {
                    c.conds.push(format!(
                        "{alvo} is System.Runtime.CompilerServices.ITuple t_ && t_.Length == {}",
                        itens.len()
                    ));
                }
            }
            (InfoPadrao::Vetor, Padrao::Vetor { itens, resto, .. }) => {
                let n = itens.len();
                let cmp = if resto.is_some() { ">=" } else { "==" };
                if java {
                    if !matches!(tipo, Tipo::Vetor(_)) {
                        c.conds.push(format!("{alvo} instanceof List"));
                        c.conds.push(format!("((List<?>) {alvo}).size() {cmp} {n}"));
                    } else {
                        c.conds.push(format!("{alvo}.size() {cmp} {n}"));
                    }
                } else if !matches!(tipo, Tipo::Vetor(_)) {
                    c.conds.push(format!("{alvo} is System.Collections.IList"));
                    c.conds.push(format!(
                        "((System.Collections.IList) {alvo}).Count {cmp} {n}"
                    ));
                } else {
                    c.conds.push(format!("{alvo}.Count {cmp} {n}"));
                }
            }
            (InfoPadrao::Alternativas, Padrao::Alternativas(alts, _)) => {
                let mut ou = Vec::new();
                for alt in alts {
                    let mut sub = Casamento::default();
                    self.casar(alt, alvo, tipo, caixa, &mut sub);
                    ou.push(self.juntar_e(&sub.conds));
                }
                let v: Vec<String> = ou
                    .iter()
                    .map(|x| {
                        if x.contains(" && ") {
                            format!("({x})")
                        } else {
                            x.clone()
                        }
                    })
                    .collect();
                c.conds.push(format!("({})", v.join(" || ")));
            }
            _ => {}
        }
        // partes e nomes ligados
        match (&info, p) {
            (InfoPadrao::Sempre | InfoPadrao::NaoNulo, Padrao::Nome(d)) if d.nome != "_" => {
                let n = self.nome_decl(d);
                let t = self.tipo_ligacao(d, tipo);
                c.ligacoes.push((n, t, alvo.to_string()));
            }
            (
                _,
                Padrao::Tipo {
                    decl: Some(d),
                    tipo: ta,
                    ..
                },
            ) if d.nome != "_" => {
                let n = self.nome_decl(d);
                let t = self.tipo_decl(d.id);
                let t = if t.eh_aberto() {
                    self.tipo_ast(ta, true)
                } else {
                    self.tj(&t)
                };
                let tc = match t.as_str() {
                    "long" => "Long".to_string(),
                    "double" => "Double".to_string(),
                    "boolean" => "Boolean".to_string(),
                    "char" => "Character".to_string(),
                    _ => t.clone(),
                };
                c.ligacoes.push((n, t, format!("({tc}) {alvo}")));
            }
            (
                InfoPadrao::Variante {
                    classe,
                    campos: pos,
                    ..
                },
                Padrao::Construtor { campos, nome, .. },
            ) => {
                let nome = nome.rsplit('.').next().unwrap_or(nome).to_string();
                let en = self
                    .classe_do_global(*classe)
                    .unwrap_or_else(|| self.enum_da_variante(&nome));
                for (cp, k) in campos.iter().zip(pos.iter()) {
                    let (sub, t) = self.campo_variante(alvo, &en, &nome, *k as usize);
                    self.casar(&cp.padrao, &sub, &t, false, c);
                }
            }
            (
                InfoPadrao::Objeto {
                    classe,
                    campos: nomes,
                    testar_classe,
                },
                Padrao::Construtor { campos, nome, .. },
            ) => {
                let n = self.classe_do_global(*classe).unwrap_or(nome.clone());
                let nj = self.nome_classe(&n);
                let registro = self.eh_registro(&n);
                let base = if *testar_classe {
                    format!("(({nj}) {alvo})")
                } else {
                    alvo.to_string()
                };
                for (cp, campo) in campos.iter().zip(nomes.iter()) {
                    let (sub, t) = self.campo_objeto(&base, &n, campo, registro);
                    self.casar(&cp.padrao, &sub, &t, false, c);
                }
            }
            (_, Padrao::Tupla(itens, _)) => {
                let tipos = match tipo {
                    Tipo::Tupla(v) => v.clone(),
                    _ => vec![Tipo::Qualquer; itens.len()],
                };
                let base = if matches!(tipo, Tipo::Tupla(_)) || !java {
                    alvo.to_string()
                } else {
                    format!(
                        "((Tupla{}<{}>) {alvo})",
                        itens.len(),
                        vec!["?"; itens.len()].join(", ")
                    )
                };
                for (k, it) in itens.iter().enumerate() {
                    let sub = if java {
                        format!("{base}.item{}()", k + 1)
                    } else {
                        format!("{base}.Item{}", k + 1)
                    };
                    let t = tipos.get(k).cloned().unwrap_or(Tipo::Qualquer);
                    self.casar(it, &sub, &t, true, c);
                }
            }
            (_, Padrao::Vetor { itens, resto, .. }) => {
                let el = match tipo {
                    Tipo::Vetor(x) => (**x).clone(),
                    _ => Tipo::Qualquer,
                };
                let base = if matches!(tipo, Tipo::Vetor(_)) {
                    alvo.to_string()
                } else if java {
                    format!("((List<Object>) {alvo})")
                } else {
                    format!("((System.Collections.IList) {alvo})")
                };
                let n = itens.len();
                let pos_resto = resto.as_ref().map(|r| r.posicao).unwrap_or(n);
                let tam = if java {
                    format!("{base}.size()")
                } else {
                    format!("{base}.Count")
                };
                for (k, it) in itens.iter().enumerate() {
                    let idx = if k < pos_resto {
                        k.to_string()
                    } else {
                        format!("{tam} - {}", n - k)
                    };
                    let sub = if java {
                        format!("{base}.get({idx})")
                    } else {
                        format!("{base}[{idx}]")
                    };
                    self.casar(it, &sub, &el, true, c);
                }
                if let Some(RestoPadrao { decl: Some(d), .. }) = resto {
                    let depois = n - pos_resto;
                    let fim = if depois == 0 {
                        tam.clone()
                    } else {
                        format!("{tam} - {depois}")
                    };
                    let fatia = if java {
                        format!("new ArrayList<>({base}.subList({pos_resto}, {fim}))")
                    } else {
                        format!("{base}.GetRange({pos_resto}, {fim} - {pos_resto})")
                    };
                    let nome = self.nome_decl(d);
                    let t = self.tipo_ligacao(d, tipo);
                    c.ligacoes.push((nome, t, fatia));
                }
            }
            _ => {}
        }
    }

    fn campo_objeto(
        &self,
        base: &str,
        classe: &str,
        campo: &str,
        registro: bool,
    ) -> (String, Tipo) {
        let java = self.java();
        let t = self
            .classes
            .get(classe)
            .and_then(|i| {
                i.classe.membros.iter().find_map(|m| match &m.k {
                    MembroK::Campo { decl, .. } if decl.nome == campo => {
                        Some(self.tipo_decl(decl.id))
                    }
                    _ => None,
                })
            })
            .unwrap_or(Tipo::Qualquer);
        if let Some((true, _)) = self.propriedade(classe, campo) {
            let a = self.acessor(campo, false);
            if java {
                return (format!("{base}.{a}()"), t);
            }
            return (format!("{base}.{a}"), t);
        }
        let n = self.nome_membro(campo);
        if registro && java {
            (format!("{base}.{n}()"), t)
        } else {
            (format!("{base}.{n}"), t)
        }
    }

    /// Um padrão de caso no `escolha`.
    fn casar_caso(
        &mut self,
        pc: &PadraoCaso,
        alvo: &str,
        tipo: &Tipo,
        caixa: bool,
        completa: bool,
        c: &mut Casamento,
    ) {
        if completa {
            let p = padrao_de_caso(pc);
            self.casar(&p, alvo, tipo, caixa, c);
            return;
        }
        let variante = match pc {
            PadraoCaso::Variante { span, .. } => self.a.padroes.contains_key(&span.inicio),
            PadraoCaso::Valor(e) => self.a.padroes.contains_key(&e.span.inicio),
            _ => false,
        };
        match pc {
            PadraoCaso::Variante { nome, ligacoes, .. } => {
                let en = match tipo {
                    Tipo::Objeto(r) => r.nome.to_string(),
                    _ => self.enum_da_variante(nome),
                };
                let en = if self.classes.contains_key(&en) {
                    en
                } else {
                    self.enum_da_variante(nome)
                };
                c.conds.push(self.teste_variante(alvo, &en, nome));
                for (k, d) in ligacoes.iter().enumerate() {
                    if d.nome == "_" {
                        continue;
                    }
                    let (sub, t) = self.campo_variante(alvo, &en, nome, k);
                    let n = self.nome_decl(d);
                    let tl = self.tipo_ligacao(d, &t);
                    c.ligacoes.push((n, tl, sub));
                }
            }
            PadraoCaso::Valor(e) if variante => {
                let nome = match &e.tipo {
                    ExprK::Nome(n) => n.clone(),
                    ExprK::Membro { nome, .. } => nome.clone(),
                    _ => String::new(),
                };
                let en = match tipo {
                    Tipo::Objeto(r) if self.classes.contains_key(&*r.nome) => r.nome.to_string(),
                    _ => self.enum_da_variante(&nome),
                };
                c.conds.push(self.teste_variante(alvo, &en, &nome));
            }
            PadraoCaso::Valor(e) => {
                let s = self.igual_a(alvo, tipo, caixa, e);
                c.conds.push(s);
            }
            PadraoCaso::Intervalo {
                inicio,
                fim,
                inclusivo,
            } => {
                if self.java() && tipo.eh_aberto() {
                    let (a, b) = (self.ecx(inicio), self.ecx(fim));
                    c.conds
                        .push(format!("Gandr.entre({alvo}, {a}, {b}, {inclusivo})"));
                    return;
                }
                let t = if tipo.eh_aberto() {
                    self.tipo(inicio)
                } else {
                    tipo.clone()
                };
                let a = self.para(inicio, &t);
                let b = self.para(fim, &t);
                let o = if *inclusivo { "<=" } else { "<" };
                c.conds.push(format!("{a} <= {alvo} && {alvo} {o} {b}"));
            }
            PadraoCaso::Completo(_) => c.conds.push("false".into()),
        }
    }

    pub fn escolha(&mut self, valor: &Expr, casos: &[Caso], padrao: Option<&Bloco>, span: Span) {
        let _ = span;
        let tipo = self.tipo(valor);
        let v = self.e(valor);
        let simples = matches!(valor.tipo, ExprK::Nome(_)) && !v.contains('.');
        let alvo = if simples {
            v
        } else {
            let t = self.novo_temp("valor");
            let tj = self.tj(&tipo);
            self.linha(format!("{tj} {t} = {v};"));
            t
        };
        let caixa = !matches!(
            tipo,
            Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere
        );
        let completa = casos.iter().flat_map(|c| c.padroes.iter()).any(|p| {
            self.a
                .padroes_completos
                .contains_key(&chave_padrao(&padrao_de_caso(p)))
        });
        let com_guarda = casos.iter().any(|c| c.guarda.is_some());
        // todos os casos terminam (`retorna` ou `falhar`) e não há `padrão`:
        // o Java e o C# pedem uma saída depois da cadeia
        let terminam = padrao.is_none()
            && !casos.is_empty()
            && casos.iter().all(|c| {
                matches!(
                    c.corpo.instrucoes.last().map(|i| &i.tipo),
                    Some(InstrK::Retorna(_) | InstrK::Falhar(_))
                )
            });
        let falha = if self.java() {
            "throw new IllegalStateException(\"nenhum caso do escolha casou\");"
        } else {
            "throw new InvalidOperationException(\"nenhum caso do escolha casou\");"
        };
        let mut casos_trad = Vec::new();
        for caso in casos {
            let mut alternativas = Vec::new();
            let mut ligacoes = Vec::new();
            for pc in &caso.padroes {
                let mut c = Casamento::default();
                self.casar_caso(pc, &alvo, &tipo, caixa, completa, &mut c);
                alternativas.push(self.juntar_e(&c.conds));
                ligacoes.extend(c.ligacoes);
            }
            let cond = if alternativas.len() == 1 {
                alternativas.pop().unwrap()
            } else {
                alternativas
                    .iter()
                    .map(|a| {
                        if a.contains(" && ") {
                            format!("({a})")
                        } else {
                            a.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" || ")
            };
            casos_trad.push((cond, ligacoes));
        }
        if !com_guarda {
            let mut aberto = false;
            for ((cond, ligacoes), caso) in casos_trad.into_iter().zip(casos.iter()) {
                if aberto {
                    self.emendar(format!("else if ({cond})"));
                } else {
                    self.abrir(format!("if ({cond})"));
                    aberto = true;
                }
                self.declarar_ligacoes(&ligacoes);
                self.bloco(&caso.corpo);
            }
            if let Some(b) = padrao {
                if aberto {
                    self.emendar("else");
                    self.bloco(b);
                    self.fechar();
                } else {
                    self.abrir("");
                    self.bloco(b);
                    self.fechar();
                }
            } else if aberto {
                if terminam {
                    self.emendar("else");
                    self.linha(falha);
                }
                self.fechar();
            }
            return;
        }
        // com guardas: os casos em sequência, com uma marca de que um já casou.
        // Quando todo caso sai do bloco (`retorna`, `falhar`...), chegar ao
        // próximo já diz que nenhum casou, e o Java e o C# veem isso sem a marca
        let saem = casos
            .iter()
            .all(|c| c.corpo.instrucoes.last().is_some_and(|i| self.termina(i)));
        let marca = if saem {
            String::new()
        } else {
            let marca = self.novo_temp("casou");
            let tb = if self.java() { "boolean" } else { "bool" };
            self.linha(format!("{tb} {marca} = false;"));
            marca
        };
        let mut pega_tudo = false;
        for ((cond, ligacoes), caso) in casos_trad.into_iter().zip(casos.iter()) {
            // depois de um caso que pega qualquer valor, nada mais roda
            if pega_tudo {
                break;
            }
            pega_tudo = cond == "true" && caso.guarda.is_none();
            let cond = if !saem && cond.contains(" || ") {
                format!("({cond})")
            } else {
                cond
            };
            self.abrir(match (saem, cond == "true") {
                (true, true) => String::new(),
                (true, false) => format!("if ({cond})"),
                (false, true) => format!("if (!{marca})"),
                (false, false) => format!("if (!{marca} && {cond})"),
            });
            self.declarar_ligacoes(&ligacoes);
            match &caso.guarda {
                Some(g) => {
                    let sg = self.condicao(g).s;
                    self.abrir(format!("if ({sg})"));
                    if !saem {
                        self.linha(format!("{marca} = true;"));
                    }
                    self.bloco(&caso.corpo);
                    self.fechar();
                }
                None => {
                    if !saem {
                        self.linha(format!("{marca} = true;"));
                    }
                    self.bloco(&caso.corpo);
                }
            }
            self.fechar();
        }
        if pega_tudo {
            return;
        }
        if let Some(b) = padrao {
            self.abrir(if saem {
                String::new()
            } else {
                format!("if (!{marca})")
            });
            self.bloco(b);
            self.fechar();
        } else if terminam {
            self.linha(falha);
        }
    }
}
