//! `escolha`, `se var` e `enquanto var`: cada padrão vira uma condição e uma
//! lista de nomes a ligar.

use super::expr::nome_primitivo;
use super::Emissor;
use crate::comum::literal_texto;
use gandr_semantica::{chave_padrao, padrao_de_caso, InfoPadrao, TesteTipo};
use gandr_sintaxe::ast::*;

/// Resultado de traduzir um padrão: condições (todas precisam valer) e
/// ligações (nome no alvo, expressão).
#[derive(Default)]
pub struct Casamento {
    pub conds: Vec<String>,
    pub ligacoes: Vec<(String, String)>,
}

impl Emissor<'_> {
    /// Junta as condições com `and`/`&&` (vazio: sempre verdadeiro).
    fn juntar(&self, conds: &[String]) -> String {
        if conds.is_empty() {
            return self.verdadeiro().into();
        }
        let sep = if self.py { " and " } else { " && " };
        if conds.len() == 1 {
            return conds[0].clone();
        }
        conds
            .iter()
            .map(|c| {
                if c.contains(" or ") || c.contains(" || ") || c.contains(" if ") || c.contains('?')
                {
                    format!("({c})")
                } else {
                    c.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(sep)
    }

    fn igual_txt(&self, a: &str, b: &str) -> String {
        if self.py {
            if b == "None" {
                format!("{a} is None")
            } else {
                format!("{a} == {b}")
            }
        } else {
            format!("gandr.igual({a}, {b})")
        }
    }

    /// Traduz um padrão aplicado ao valor `alvo` (texto já pronto, sem
    /// efeitos), como o compilador faz: o verificador anotou o teste que cada
    /// padrão precisa (`InfoPadrao`); sem anotação, o padrão sempre casa.
    pub fn casar(&mut self, p: &Padrao, alvo: &str, c: &mut Casamento) {
        let info = self
            .a
            .padroes_completos
            .get(&chave_padrao(p))
            .cloned()
            .unwrap_or(InfoPadrao::Sempre);
        let nao_nulo = |s: &Self| {
            if s.py {
                format!("{alvo} is not None")
            } else {
                format!("{alvo} !== null")
            }
        };
        match (&info, p) {
            (InfoPadrao::Sempre, _) => {}
            (InfoPadrao::NaoNulo, _) => c.conds.push(nao_nulo(self)),
            (InfoPadrao::Igual, Padrao::Valor(e)) => {
                let v = self.e(e);
                c.conds.push(self.igual_txt(alvo, &v));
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
                c.conds.push(nao_nulo(self));
                let a = self.e(inicio);
                let b = self.e(fim);
                let o = if *inclusivo { "<=" } else { "<" };
                if self.py {
                    c.conds.push(format!("{a} <= {alvo} {o} {b}"));
                } else {
                    c.conds.push(format!("{a} <= {alvo} && {alvo} {o} {b}"));
                }
            }
            (InfoPadrao::Tipo(t), _) => {
                let nome = match p {
                    Padrao::Tipo { tipo, .. } => super::nome_tipo(tipo).unwrap_or_default(),
                    Padrao::Nome(d) => d.nome.clone(),
                    _ => String::new(),
                };
                c.conds.push(self.teste_tipo(alvo, t, &nome));
            }
            (InfoPadrao::Variante { classe, .. }, _) => {
                let nome = match p {
                    Padrao::Construtor { nome, .. } => nome.clone(),
                    Padrao::Tipo { tipo, .. } => super::nome_tipo(tipo).unwrap_or_default(),
                    Padrao::Nome(d) => d.nome.clone(),
                    _ => String::new(),
                };
                let nome = nome.rsplit('.').next().unwrap_or(&nome).to_string();
                let en = self
                    .classe_do_global(*classe)
                    .unwrap_or_else(|| self.enum_da_variante(&nome));
                c.conds.push(format!(
                    "gandr.é_variante({alvo}, {en}, {})",
                    literal_texto(&nome)
                ));
            }
            (
                InfoPadrao::Objeto {
                    classe,
                    testar_classe: true,
                    ..
                },
                Padrao::Construtor { nome, .. },
            ) => {
                let cl = self
                    .classe_do_global(*classe)
                    .unwrap_or_else(|| self.nome_classe_uso(nome));
                c.conds.push(if self.py {
                    format!("isinstance({alvo}, {cl})")
                } else {
                    format!("gandr.é({alvo}, {cl})")
                });
            }
            (InfoPadrao::Tupla { testar: true }, Padrao::Tupla(itens, _)) => {
                c.conds.push(format!(
                    "gandr.é_tupla({alvo}, {})",
                    self.inteiro_lit(itens.len())
                ));
            }
            (InfoPadrao::Vetor, Padrao::Vetor { itens, resto, .. }) => {
                let n = itens.len();
                let (len, cmp) = if self.py {
                    (
                        format!("len({alvo})"),
                        if resto.is_some() { ">=" } else { "==" },
                    )
                } else {
                    (
                        format!("{alvo}.length"),
                        if resto.is_some() { ">=" } else { "===" },
                    )
                };
                c.conds.push(if self.py {
                    format!("isinstance({alvo}, list)")
                } else {
                    format!("Array.isArray({alvo})")
                });
                c.conds.push(format!("{len} {cmp} {n}"));
            }
            (InfoPadrao::Alternativas, Padrao::Alternativas(alts, _)) => {
                let mut ou = Vec::new();
                for alt in alts {
                    let mut sub = Casamento::default();
                    self.casar(alt, alvo, &mut sub);
                    ou.push(self.juntar(&sub.conds));
                }
                let sep = if self.py { " or " } else { " || " };
                c.conds.push(format!("({})", ou.join(sep)));
            }
            _ => {}
        }
        // partes e nomes ligados
        match (&info, p) {
            (InfoPadrao::Sempre | InfoPadrao::NaoNulo, Padrao::Nome(d)) if d.nome != "_" => {
                let n = self.nome_decl(d);
                c.ligacoes.push((n, alvo.to_string()));
            }
            (_, Padrao::Tipo { decl: Some(d), .. }) if d.nome != "_" => {
                let n = self.nome_decl(d);
                c.ligacoes.push((n, alvo.to_string()));
            }
            (InfoPadrao::Variante { campos: pos, .. }, Padrao::Construtor { campos, .. }) => {
                for (cp, k) in campos.iter().zip(pos.iter()) {
                    let sub = format!("{alvo}._valores[{k}]");
                    self.casar(&cp.padrao, &sub, c);
                }
            }
            (InfoPadrao::Objeto { campos: nomes, .. }, Padrao::Construtor { campos, .. }) => {
                for (cp, n) in campos.iter().zip(nomes.iter()) {
                    let sub = format!("{alvo}.{}", self.atributo(n));
                    self.casar(&cp.padrao, &sub, c);
                }
            }
            (_, Padrao::Tupla(itens, _)) => {
                for (k, it) in itens.iter().enumerate() {
                    let sub = format!("{alvo}[{k}]");
                    self.casar(it, &sub, c);
                }
            }
            (_, Padrao::Vetor { itens, resto, .. }) => {
                let n = itens.len();
                let pos_resto = resto.as_ref().map(|r| r.posicao).unwrap_or(n);
                for (k, it) in itens.iter().enumerate() {
                    let sub = if k < pos_resto {
                        format!("{alvo}[{k}]")
                    } else {
                        let de_tras = n - k;
                        if self.py {
                            format!("{alvo}[-{de_tras}]")
                        } else {
                            format!("{alvo}[{alvo}.length - {de_tras}]")
                        }
                    };
                    self.casar(it, &sub, c);
                }
                if let Some(RestoPadrao { decl: Some(d), .. }) = resto {
                    let depois = n - pos_resto;
                    let fatia = match (self.py, depois) {
                        (true, 0) => format!("{alvo}[{pos_resto}:]"),
                        (true, k) => format!("{alvo}[{pos_resto}:len({alvo}) - {k}]"),
                        (false, 0) => format!("{alvo}.slice({pos_resto})"),
                        (false, k) => format!("{alvo}.slice({pos_resto}, {alvo}.length - {k})"),
                    };
                    let nome = self.nome_decl(d);
                    c.ligacoes.push((nome, fatia));
                }
            }
            _ => {}
        }
    }

    /// Nome (no alvo) da classe declarada neste arquivo com a global `g`.
    fn classe_do_global(&self, g: u32) -> Option<String> {
        self.a
            .classes
            .values()
            .find(|c| c.global == g)
            .map(|c| self.nome_classe_uso(&c.nome))
    }

    fn inteiro_lit(&self, n: usize) -> String {
        if self.py {
            n.to_string()
        } else {
            format!("{n}")
        }
    }

    fn teste_tipo(&self, alvo: &str, t: &TesteTipo, nome: &str) -> String {
        match t {
            TesteTipo::Primitivo(k) => {
                format!(
                    "gandr.é_tipo({alvo}, {})",
                    literal_texto(nome_primitivo(*k))
                )
            }
            TesteTipo::Classe(_) => {
                let cl = self.nome_classe_uso(nome);
                if self.py {
                    format!("isinstance({alvo}, {cl})")
                } else {
                    format!("gandr.é({alvo}, {cl})")
                }
            }
        }
    }

    /// Ligações como instruções (no começo do bloco do caso).
    fn ligar(&mut self, ligacoes: &[(String, String)]) {
        for (n, v) in ligacoes {
            if n == v {
                continue;
            }
            if self.py {
                self.linha(format!("{n} = {v}"));
            } else {
                self.linha(format!("{n} = {v};"));
            }
        }
    }

    /// Ligações dentro da condição (casos com guarda).
    fn ligacoes_na_condicao(&self, ligacoes: &[(String, String)]) -> Vec<String> {
        ligacoes
            .iter()
            .filter(|(n, v)| n != v)
            .map(|(n, v)| {
                if self.py {
                    format!("(({n} := {v}) or True)")
                } else {
                    format!("(({n} = {v}), true)")
                }
            })
            .collect()
    }

    /// Um padrão de caso. No `escolha` completo (com padrões completos ou
    /// guardas), todo caso segue a anotação do verificador; no simples,
    /// `caso 1, 2:` compara e `caso Círculo(r):` testa a variante.
    fn casar_caso(&mut self, pc: &PadraoCaso, alvo: &str, completa: bool, c: &mut Casamento) {
        if completa {
            let p = padrao_de_caso(pc);
            self.casar(&p, alvo, c);
            return;
        }
        let variante = match pc {
            PadraoCaso::Variante { span, .. } => self.a.padroes.contains_key(&span.inicio),
            PadraoCaso::Valor(e) => self.a.padroes.contains_key(&e.span.inicio),
            _ => false,
        };
        match pc {
            PadraoCaso::Variante { nome, ligacoes, .. } => {
                let en = self.enum_da_variante(nome);
                c.conds.push(format!(
                    "gandr.é_variante({alvo}, {en}, {})",
                    literal_texto(nome)
                ));
                for (k, d) in ligacoes.iter().enumerate() {
                    if d.nome == "_" {
                        continue;
                    }
                    let n = self.nome_decl(d);
                    c.ligacoes.push((n, format!("{alvo}._valores[{k}]")));
                }
            }
            PadraoCaso::Valor(e) if variante => {
                let nome = match &e.tipo {
                    ExprK::Nome(n) => n.clone(),
                    ExprK::Membro { nome, .. } => nome.clone(),
                    _ => String::new(),
                };
                let en = self.enum_da_variante(&nome);
                c.conds.push(format!(
                    "gandr.é_variante({alvo}, {en}, {})",
                    literal_texto(&nome)
                ));
            }
            PadraoCaso::Valor(e) => {
                let v = self.e(e);
                c.conds.push(self.igual_txt(alvo, &v));
            }
            PadraoCaso::Intervalo {
                inicio,
                fim,
                inclusivo,
            } => {
                let a = self.e(inicio);
                let b = self.e(fim);
                let o = if *inclusivo { "<=" } else { "<" };
                if self.py {
                    c.conds.push(format!("{a} <= {alvo} {o} {b}"));
                } else {
                    c.conds.push(format!("{a} <= {alvo} && {alvo} {o} {b}"));
                }
            }
            PadraoCaso::Completo(_) => c.conds.push(if self.py { "False" } else { "false" }.into()),
        }
    }

    pub fn escolha(&mut self, valor: &Expr, casos: &[Caso], padrao: Option<&Bloco>) {
        let v = self.e(valor);
        let alvo = if super::instr::eh_simples(valor) {
            v
        } else {
            let t = self.novo_temp("valor");
            if self.py {
                self.linha(format!("{t} = {v}"));
            } else {
                self.linha(format!("const {t} = {v};"));
            }
            t
        };
        let completa = casos.iter().flat_map(|c| c.padroes.iter()).any(|p| {
            self.a
                .padroes_completos
                .contains_key(&chave_padrao(&padrao_de_caso(p)))
        });
        // no JavaScript, os nomes ligados precisam existir antes da cadeia de `if`
        let mut bloco_js = None;
        if !self.py {
            let mut nomes: Vec<String> = Vec::new();
            for caso in casos {
                for pc in &caso.padroes {
                    let p = padrao_de_caso(pc);
                    let mut ds = Vec::new();
                    if completa {
                        p.nomes(&mut ds);
                    }
                    if let PadraoCaso::Variante { ligacoes, .. } = pc {
                        ds.extend(ligacoes.iter());
                    }
                    for d in ds {
                        if d.nome == "_" {
                            continue;
                        }
                        let info = self.a.padroes_completos.get(&(d.span.inicio, d.span.fim));
                        let eh_variante = matches!(
                            info,
                            Some(InfoPadrao::Variante { .. } | InfoPadrao::Tipo(_))
                        ) || self.a.padroes.contains_key(&d.span.inicio)
                            && matches!(pc, PadraoCaso::Valor(_));
                        if eh_variante {
                            continue;
                        }
                        let n = self.nome_decl(d);
                        if !nomes.contains(&n) {
                            nomes.push(n);
                        }
                    }
                }
            }
            if !nomes.is_empty() {
                bloco_js = Some(self.abrir(""));
                self.linha(format!("let {};", nomes.join(", ")));
            }
        }
        let mut marca: Option<usize> = None;
        for caso in casos {
            let mut alternativas = Vec::new();
            let mut ligacoes = Vec::new();
            for pc in &caso.padroes {
                let mut c = Casamento::default();
                self.casar_caso(pc, &alvo, completa, &mut c);
                alternativas.push(self.juntar(&c.conds));
                ligacoes.extend(c.ligacoes);
            }
            let sep = if self.py { " or " } else { " || " };
            let mut cond = if alternativas.len() == 1 {
                alternativas.pop().unwrap()
            } else {
                alternativas
                    .iter()
                    .map(|a| {
                        if a.contains(" and ") || a.contains(" && ") {
                            format!("({a})")
                        } else {
                            a.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(sep)
            };
            let com_guarda = caso.guarda.is_some();
            if let Some(g) = &caso.guarda {
                let mut partes = vec![if cond.contains(sep) {
                    format!("({cond})")
                } else {
                    cond.clone()
                }];
                partes.extend(self.ligacoes_na_condicao(&ligacoes));
                let sg = self.exp(g, super::expr::P_NAO);
                partes.push(sg);
                cond = partes.join(if self.py { " and " } else { " && " });
            }
            marca = Some(match marca {
                None => {
                    let cab = self.se(&cond);
                    self.abrir(cab)
                }
                Some(m) => {
                    let cab = self.senao_se(&cond);
                    self.emendar(m, cab)
                }
            });
            if !com_guarda {
                self.ligar(&ligacoes);
            }
            self.instrs(&caso.corpo.instrucoes);
        }
        if let Some(b) = padrao {
            marca = Some(match marca {
                None => {
                    let cab = self.se(self.verdadeiro());
                    self.abrir(cab)
                }
                Some(m) => self.emendar(m, "else"),
            });
            self.instrs(&b.instrucoes);
        }
        if let Some(m) = marca {
            self.fechar(m);
        }
        if let Some(m) = bloco_js {
            self.fechar(m);
        }
    }

    /// Prepara o valor de um `se var`/`enquanto var` e devolve o casamento.
    fn preparar_var(&mut self, padrao: &Padrao, valor: &Expr) -> Casamento {
        let v = self.e(valor);
        let alvo = if super::instr::eh_simples(valor) {
            v
        } else {
            let t = self.novo_temp("valor");
            if self.py {
                self.linha(format!("{t} = {v}"));
            } else {
                self.linha(format!("const {t} = {v};"));
            }
            t
        };
        let mut c = Casamento::default();
        self.casar(padrao, &alvo, &mut c);
        c
    }

    pub fn se_var(&mut self, padrao: &Padrao, valor: &Expr, entao: &Bloco, senao: Option<&Instr>) {
        let m0 = if self.py { None } else { Some(self.abrir("")) };
        let c = self.preparar_var(padrao, valor);
        if !self.py {
            let nomes: Vec<String> = c
                .ligacoes
                .iter()
                .filter(|(n, v)| n != v)
                .map(|(n, _)| n.clone())
                .collect();
            if !nomes.is_empty() {
                self.linha(format!("let {};", nomes.join(", ")));
            }
        }
        let cond = self.juntar(&c.conds);
        let cab = self.se(&cond);
        let mut m = self.abrir(cab);
        self.ligar(&c.ligacoes);
        self.instrs(&entao.instrucoes);
        if let Some(s) = senao {
            m = self.emendar(m, "else");
            match &s.tipo {
                InstrK::Bloco(b) => self.instrs(&b.instrucoes),
                _ => self.instr(s),
            }
        }
        self.fechar(m);
        if let Some(m0) = m0 {
            self.fechar(m0);
        }
    }

    pub fn enquanto_var(
        &mut self,
        padrao: &Padrao,
        valor: &Expr,
        corpo: &Bloco,
        rotulo: Option<&Rotulo>,
    ) {
        let cab = if self.py {
            "while True".to_string()
        } else {
            match rotulo {
                Some(r) => format!("{}: while (true)", r.nome),
                None => "while (true)".to_string(),
            }
        };
        self.lacos.push(super::Laco {
            rotulo: rotulo.map(|r| r.nome.clone()),
            bandeira_sustar: None,
            bandeira_continua: None,
            continua: super::Continua::Simples,
            valor: false,
            capturas: self.capturas_laco.len(),
        });
        let m = self.abrir(cab);
        let c = self.preparar_var(padrao, valor);
        let cond = self.juntar(&c.conds);
        let neg = if self.py {
            format!("not ({cond})")
        } else {
            format!("!({cond})")
        };
        let cab = self.se(&neg);
        let m2 = self.abrir(cab);
        self.linha(if self.py { "break" } else { "break;" });
        self.fechar(m2);
        if self.py {
            self.ligar(&c.ligacoes);
        } else {
            for (n, v) in &c.ligacoes {
                if n != v {
                    self.linha(format!("const {n} = {v};"));
                }
            }
        }
        self.instrs(&corpo.instrucoes);
        self.fechar(m);
        self.lacos.pop();
    }
}
