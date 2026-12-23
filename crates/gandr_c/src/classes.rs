//! Classes: cada uma vira uma `struct` de C e cada método, uma função que
//! recebe o objeto em `isto`.
//!
//! - a `struct` da filha começa com a da mãe (campo `mae`), então um ponteiro
//!   para a filha serve onde a mãe é esperada;
//! - toda `struct` começa com `gd_objeto`: a classe do objeto e o número dele;
//! - `novo Conta(...)` vira `novo_Conta(...)`: reserva a memória, dá os valores
//!   iniciais (`Conta_iniciar`) e chama o construtor;
//! - um método redefinido por uma filha é chamado por uma função que olha a
//!   classe do objeto num `switch` (`Animal_falar_do_objeto`): é o
//!   polimorfismo à vista. Sem redefinição, a chamada é direta.

use super::ordem::Operando;
use super::*;
use gandr_diagnosticos::numeros::Largura;
use gandr_semantica::tipos::RefClasse;
use gandr_semantica::TesteTipo;

pub(crate) struct CampoC {
    nome: String,
    c: String,
    decl: Id,
    /// Nome da variável global, num campo estático.
    global: Option<String>,
}

pub(crate) struct MetodoC {
    /// Nome interno: `sacar`, `obter saldo`, ou o da versão de uma sobrecarga.
    chave: String,
    c: String,
    funcao: Rc<Funcao>,
    estatico: bool,
    abstrato: bool,
}

pub(crate) struct ClasseC {
    /// Nome em C.
    pub(crate) c: String,
    global: u32,
    pai: Option<String>,
    interfaces: Vec<String>,
    interface: bool,
    abstrata: bool,
    classe: Rc<Classe>,
    campos: Vec<CampoC>,
    metodos: Vec<MetodoC>,
}

/// Onde está o código de um método: a classe dona e a posição nela.
type Lugar = (String, usize);

fn nome_tipo(t: &TipoAst) -> Option<&str> {
    match t {
        TipoAst::Nome {
            nome, argumentos, ..
        } if argumentos.is_empty() => Some(nome),
        _ => None,
    }
}

/// O método sem tipo de retorno escrito não devolve valor nenhum?
fn nao_devolve(f: &Funcao) -> bool {
    fn devolve(b: &[Instr]) -> bool {
        b.iter().any(|i| match &i.tipo {
            InstrK::Retorna(v) => v.is_some(),
            InstrK::Se { entao, senao, .. } => {
                devolve(&entao.instrucoes)
                    || senao
                        .as_deref()
                        .is_some_and(|s| devolve(std::slice::from_ref(s)))
            }
            InstrK::Bloco(b) => devolve(&b.instrucoes),
            InstrK::Enquanto { corpo, .. }
            | InstrK::Fazer { corpo, .. }
            | InstrK::Repita { corpo, .. }
            | InstrK::ParaNumerico { corpo, .. }
            | InstrK::ParaCada { corpo, .. }
            | InstrK::ParaC { corpo, .. } => devolve(&corpo.instrucoes),
            InstrK::Escolha { casos, padrao, .. } => {
                casos.iter().any(|c| devolve(&c.corpo.instrucoes))
                    || padrao.as_ref().is_some_and(|p| devolve(&p.instrucoes))
            }
            _ => false,
        })
    }
    matches!(&f.corpo, CorpoFuncao::Bloco(b) if !devolve(&b.instrucoes))
}

fn eh_isto(e: &Expr) -> bool {
    matches!(&e.tipo, ExprK::Nome(n) if n == "isto")
}

/// Tipos que em C são um ponteiro para objeto.
pub(crate) fn eh_objeto(t: &Tipo) -> bool {
    match t {
        Tipo::Objeto(_) => true,
        Tipo::Opcional(t) => matches!(**t, Tipo::Objeto(_)),
        _ => false,
    }
}

impl ClasseC {
    /// As funções dos métodos, com o nome interno de cada uma.
    pub(crate) fn funcoes(&self) -> impl Iterator<Item = (&str, Rc<Funcao>)> + '_ {
        self.metodos
            .iter()
            .map(|m| (m.chave.as_str(), m.funcao.clone()))
    }
}

impl Gerador<'_> {
    // ----- registro -------------------------------------------------------------

    /// Anota as classes do programa antes de tudo, para os tipos e as chamadas
    /// as conhecerem em qualquer ordem.
    pub(crate) fn registrar_classes(&mut self, instrs: &[Instr]) {
        for i in instrs {
            let InstrK::Classe(c) = &i.tipo else {
                continue;
            };
            if let Some(o_que) = self.classe_fora(c) {
                self.fora(i.span, &o_que);
                continue;
            }
            let nome = self.nome_c(&c.nome.nome, true);
            let mut r = ClasseC {
                c: nome.clone(),
                global: self.a.classes.get(&c.id).map_or(u32::MAX, |x| x.global),
                pai: c.pai.as_ref().and_then(nome_tipo).map(String::from),
                interfaces: c
                    .interfaces
                    .iter()
                    .filter_map(nome_tipo)
                    .map(String::from)
                    .collect(),
                interface: c.tipo == TipoClasse::Interface,
                abstrata: c.abstrata || c.tipo == TipoClasse::Interface,
                classe: c.clone(),
                campos: Vec::new(),
                metodos: Vec::new(),
            };
            for m in &c.membros {
                match &m.k {
                    MembroK::Campo { decl, .. } => {
                        let mut c = identificador(&decl.nome);
                        if matches!(c.as_str(), "mae" | "gd") {
                            c.push('_');
                        }
                        r.campos.push(CampoC {
                            global: m
                                .estatico
                                .then(|| self.nome_c(&format!("{nome}_{}", decl.nome), true)),
                            nome: decl.nome.clone(),
                            c,
                            decl: decl.id,
                        });
                    }
                    MembroK::Metodo {
                        tipo,
                        funcao,
                        sem_corpo,
                    } => {
                        let n = funcao.nome.as_ref().map_or("metodo", |d| &d.nome);
                        let chave = match (self.a.metodos_internos.get(&funcao.id), tipo) {
                            (Some(interno), _) => interno.clone(),
                            (None, TipoMetodo::Obter) => format!("obter {n}"),
                            (None, TipoMetodo::Definir) => format!("definir {n}"),
                            _ => n.to_string(),
                        };
                        let prefixo = match tipo {
                            TipoMetodo::Obter => "obter_",
                            TipoMetodo::Definir => "definir_",
                            _ => "",
                        };
                        r.metodos.push(MetodoC {
                            c: self.nome_c(&format!("{nome}_{prefixo}{n}"), true),
                            chave,
                            funcao: funcao.clone(),
                            estatico: m.estatico,
                            abstrato: *sem_corpo,
                        });
                    }
                }
            }
            self.ordem_classes.push(c.nome.nome.clone());
            self.classes.insert(c.nome.nome.clone(), r);
        }
        for n in self.ordem_classes.clone() {
            let c = self.classes[&n].classe.clone();
            for m in &c.membros {
                if let MembroK::Metodo { funcao, .. } = &m.k {
                    let t = match &funcao.retorno {
                        Some(t) => self.tipo_do_ast(t, &n),
                        None if nao_devolve(funcao) => Some(Tipo::Vazio),
                        None => None,
                    };
                    if let Some(t) = t {
                        self.retornos.insert(funcao.id, t);
                    }
                    for p in &funcao.params {
                        if let Some(t) = p.tipo.as_ref().and_then(|t| self.tipo_do_ast(t, &n)) {
                            self.params_ast.insert(p.decl.id, t);
                        }
                    }
                }
            }
        }
        // uma filha de classe que ficou de fora também fica
        for n in self.ordem_classes.clone() {
            let c = &self.classes[&n];
            if let Some(p) = &c.pai {
                if !self.classes.contains_key(p) {
                    let (span, o_que) = (
                        c.classe.nome.span,
                        format!("herdar de `{p}`, que não tem tradução,"),
                    );
                    self.fora(span, &o_que);
                }
            }
        }
    }

    /// O que impede a classe de virar C, se houver.
    fn classe_fora(&self, c: &Classe) -> Option<String> {
        match c.tipo {
            TipoClasse::Classe | TipoClasse::Interface => {}
            t => return Some(format!("`{}`", t.nome())),
        }
        let o_que =
            if !c.genericos.is_empty() || c.pai.as_ref().is_some_and(|p| nome_tipo(p).is_none()) {
                "classe genérica"
            } else if !c.mesclas.is_empty() {
                "`mescla`"
            } else if self.a.classes.get(&c.id).is_some_and(|x| x.eh_erro) {
                "classe de erro"
            } else if !c.decoradores.is_empty()
                || c.membros
                    .iter()
                    .flat_map(|m| &m.decoradores)
                    .any(|d| sem_acentos(&d.nome) != "sobrescreve")
            {
                "classe com decoradores"
            } else if c.membros.iter().any(|m| {
                matches!(
                    &m.k,
                    MembroK::Metodo {
                        tipo: TipoMetodo::Operador,
                        ..
                    }
                )
            }) {
                "operador redefinido numa classe"
            } else {
                return None;
            };
        Some(o_que.to_string())
    }

    // ----- consultas ------------------------------------------------------------

    /// Nome da classe de um tipo de objeto (também opcional), se ela tem C.
    pub(crate) fn classe_de(&self, t: &Tipo) -> Option<&str> {
        let r = match t {
            Tipo::Objeto(r) => r,
            Tipo::Opcional(t) => match &**t {
                Tipo::Objeto(r) => r,
                _ => return None,
            },
            _ => return None,
        };
        if !r.args.is_empty() {
            return None;
        }
        self.classes
            .get_key_value(&*r.nome)
            .map(|(k, _)| k.as_str())
    }

    fn classe_do_global(&self, g: u32) -> Option<String> {
        self.classes
            .iter()
            .find(|(_, c)| c.global == g)
            .map(|(n, _)| n.clone())
    }

    /// A classe e as mães dela, da própria para a mais antiga.
    fn linhagem(&self, classe: &str) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        let mut atual = Some(classe.to_string());
        while let Some(n) = atual {
            let Some(c) = self.classes.get(&n) else { break };
            if v.contains(&n) {
                break;
            }
            atual = c.pai.clone();
            v.push(n);
        }
        v
    }

    /// Interfaces da classe, com as das mães e as que elas estendem.
    fn interfaces_de(&self, classe: &str) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        let mut fila = self.linhagem(classe);
        while let Some(n) = fila.pop() {
            let Some(c) = self.classes.get(&n) else {
                continue;
            };
            for i in c
                .interfaces
                .iter()
                .chain(c.pai.iter().filter(|_| c.interface))
            {
                if !v.contains(i) {
                    v.push(i.clone());
                    fila.push(i.clone());
                }
            }
        }
        v
    }

    fn eh_subtipo(&self, classe: &str, de: &str) -> bool {
        self.linhagem(classe).iter().any(|c| c == de)
            || self.interfaces_de(classe).iter().any(|c| c == de)
    }

    /// Procura um método na classe, nas mães e nas interfaces. Com `codigo`,
    /// só os que têm corpo.
    fn achar_metodo(&self, classe: &str, chave: &str, codigo: bool) -> Option<Lugar> {
        let mut onde = self.linhagem(classe);
        onde.extend(self.interfaces_de(classe));
        onde.into_iter().find_map(|n| {
            let i = self
                .classes
                .get(&n)?
                .metodos
                .iter()
                .position(|m| m.chave == chave && !(codigo && m.abstrato))?;
            Some((n, i))
        })
    }

    fn metodo_c(&self, l: &Lugar) -> &MetodoC {
        &self.classes[&l.0].metodos[l.1]
    }

    /// O campo e a classe que o declara.
    fn achar_campo(&self, classe: &str, nome: &str) -> Option<Lugar> {
        self.linhagem(classe).into_iter().find_map(|n| {
            let i = self.classes[&n]
                .campos
                .iter()
                .position(|c| c.nome == nome)?;
            Some((n, i))
        })
    }

    /// Tipo que uma função ou um método devolve.
    pub(crate) fn tipo_retorno(&self, f: &Funcao) -> Option<Tipo> {
        if let Some(t) = self.retornos.get(&f.id) {
            return Some(t.clone());
        }
        match self.a.tipos_decl.get(&f.nome.as_ref()?.id) {
            Some(Tipo::Funcao(_, r)) => Some((**r).clone()),
            _ => None,
        }
    }

    /// O tipo escrito no retorno de um método (a análise não guarda o tipo
    /// dos métodos). `classe` resolve o nome curto de uma classe aninhada.
    fn tipo_do_ast(&self, t: &TipoAst, classe: &str) -> Option<Tipo> {
        Some(match t {
            TipoAst::Vetor(t, _) => Tipo::Vetor(Box::new(self.tipo_do_ast(t, classe)?)),
            TipoAst::Opcional(t, _) => Tipo::Opcional(Box::new(self.tipo_do_ast(t, classe)?)),
            _ => {
                let nome = nome_tipo(t)?;
                match sem_acentos(nome).as_str() {
                    "inteiro" => Tipo::Inteiro,
                    "real" => Tipo::Real,
                    "logico" => Tipo::Logico,
                    "caractere" => Tipo::Caractere,
                    "texto" => Tipo::Texto,
                    "vazio" => Tipo::Vazio,
                    n => {
                        if let Some(l) = Largura::do_nome(n) {
                            return Some(if l.eh_real() {
                                Tipo::Real
                            } else {
                                Tipo::Inteiro
                            });
                        }
                        let mut fora = Some(classe);
                        let completo = std::iter::from_fn(|| {
                            let c = fora?;
                            fora = c.rsplit_once('.').map(|(antes, _)| antes);
                            Some(format!("{c}.{nome}"))
                        })
                        .chain([nome.to_string()])
                        .find(|c| self.classes.contains_key(c))?;
                        Tipo::Objeto(RefClasse {
                            id: u32::MAX - self.classes[&completo].global,
                            nome: completo.into(),
                            args: Vec::new(),
                        })
                    }
                }
            }
        })
    }

    // ----- valores --------------------------------------------------------------

    /// `x` (do tipo `de`) no lugar de um valor do tipo `para`: entre classes
    /// diferentes o C pede a conversão do ponteiro.
    pub(crate) fn como_classe(&self, x: String, de: &Tipo, para: &Tipo) -> String {
        match (self.classe_de(de), self.classe_de(para)) {
            (Some(a), Some(b)) if a != b => format!("(({} *){x})", self.classes[b].c),
            _ => x,
        }
    }

    /// O objeto como ponteiro para `classe`, com a conferência de nulo (que
    /// `isto` e `novo` dispensam).
    fn objeto(&mut self, objeto: &Expr, classe: &str, nome: &str) -> String {
        let t = self.tipo_expr(objeto);
        let x = self.expr(objeto);
        let c = self.classes[classe].c.clone();
        if eh_isto(objeto) || matches!(objeto.tipo, ExprK::Novo { .. }) {
            return match self.classe_de(&t) {
                Some(de) if de == classe => x,
                _ => format!("(({c} *){x})"),
            };
        }
        let onde = self.onde(objeto.span);
        format!("GD_OBJ({c}, {x}, {}, {onde})", literal_c(nome))
    }

    /// `objeto.nome` lido como valor.
    pub(crate) fn membro(&mut self, e: &Expr, objeto: &Expr, nome: &str) -> String {
        let to = self.tipo_expr(objeto);
        if let Tipo::Classe(r) = &to {
            let achado = self
                .achar_campo(&r.nome, nome)
                .and_then(|l| self.classes[&l.0].campos[l.1].global.clone());
            return match achado {
                Some(g) => g,
                None => self.fora_valor(e.span, "este membro da classe"),
            };
        }
        let Some(classe) = self.classe_de(&to).map(String::from) else {
            return self.fora_valor(e.span, "acesso a campo ou propriedade");
        };
        if self
            .achar_metodo(&classe, &format!("obter {nome}"), false)
            .is_some()
        {
            return self.chamar(e, objeto, &classe, &format!("obter {nome}"), nome, &[]);
        }
        let Some(l) = self.achar_campo(&classe, nome) else {
            return self.fora_valor(e.span, "este membro");
        };
        let decl = self.classes[&l.0].campos[l.1].decl;
        let campo = self.classes[&l.0].campos[l.1].c.clone();
        let o = self.objeto(objeto, &l.0, nome);
        let t = self.a.tipos_decl.get(&decl).cloned().unwrap_or(Tipo::Erro);
        self.como_classe(format!("{o}->{campo}"), &t, &self.tipo_expr(e))
    }

    /// O lugar de C de `objeto.nome` à esquerda de `=`.
    pub(crate) fn lugar_membro(
        &mut self,
        alvo: &Expr,
        objeto: &Expr,
        nome: &str,
    ) -> Option<String> {
        let to = self.tipo_expr(objeto);
        if matches!(to, Tipo::Classe(_)) {
            return Some(self.membro(alvo, objeto, nome));
        }
        let achado = self.classe_de(&to).and_then(|c| self.achar_campo(c, nome));
        let Some(l) = achado else {
            self.fora(alvo.span, "atribuição a este membro");
            return None;
        };
        let campo = self.classes[&l.0].campos[l.1].c.clone();
        let o = self.objeto(objeto, &l.0, nome);
        if eh_isto(objeto) {
            return Some(format!("{o}->{campo}"));
        }
        let p = self.temporario("objeto");
        let c = self.classes[&l.0].c.clone();
        self.linha(&format!("{c} *{p} = {o};"));
        Some(format!("{p}->{campo}"))
    }

    /// `objeto.nome = valor` quando a classe tem `definir nome`: a chave do método.
    pub(crate) fn definidor(&self, objeto: &Expr, nome: &str) -> Option<(String, String)> {
        let classe = self.classe_de(&self.tipo_expr(objeto))?.to_string();
        let chave = format!("definir {nome}");
        self.achar_metodo(&classe, &chave, false)?;
        Some((classe, chave))
    }

    /// Chama o `definir` da propriedade com um valor já traduzido.
    pub(crate) fn definir(
        &mut self,
        objeto: &Expr,
        classe: &str,
        chave: &str,
        nome: &str,
        valor: &str,
    ) {
        let (f, dona) = self.despacho(classe, chave);
        let o = self.objeto(objeto, &dona, nome);
        self.linha(&format!("{f}({o}, {valor});"));
    }

    // ----- chamadas -------------------------------------------------------------

    /// Uma chamada que só existe com classes, ou `None`.
    pub(crate) fn chamada_poo(&mut self, e: &Expr, funcao: &Expr, args: &[Arg]) -> Option<String> {
        match &funcao.tipo {
            ExprK::Super { nome, .. } => {
                let mae = self
                    .a
                    .supers
                    .get(&e.id)
                    .and_then(|&g| self.classe_do_global(g));
                let Some(mae) = mae else {
                    return Some(self.fora_valor(e.span, "`super` de uma classe sem tradução"));
                };
                let chave = self.a.sobrecargas.get(&e.id).unwrap_or(nome).clone();
                let Some(l) = self.achar_metodo(&mae, &chave, true) else {
                    if nome == "construtor" {
                        return Some("(void)0".into());
                    }
                    return Some(self.fora_valor(e.span, "este método de `super`"));
                };
                let (f, c) = (
                    self.metodo_c(&l).funcao.clone(),
                    self.classes[&l.0].c.clone(),
                );
                let mut v = vec![format!("({c} *)isto")];
                let ops = self.valores(e, &f.params[1..], args);
                let (comeco, ops) = self.ordenar(ops);
                v.extend(ops);
                let x = format!("{}({})", self.metodo_c(&l).c, v.join(", "));
                let x = Self::depois_de(&comeco, x);
                Some(self.resultado(e, x, &f))
            }
            ExprK::Membro { objeto, nome, .. } if !self.a.refs.contains_key(&funcao.id) => {
                let chave = self.a.sobrecargas.get(&e.id).unwrap_or(nome).clone();
                let to = self.tipo_expr(objeto);
                if let Tipo::Classe(r) = &to {
                    let l = self.achar_metodo(&r.nome, &chave, true)?;
                    let m = self.metodo_c(&l);
                    if !m.estatico {
                        return None;
                    }
                    let (c, f) = (m.c.clone(), m.funcao.clone());
                    let ops = self.valores(e, &f.params, args);
                    let (comeco, v) = self.ordenar(ops);
                    let x = Self::depois_de(&comeco, format!("{c}({})", v.join(", ")));
                    return Some(self.resultado(e, x, &f));
                }
                let classe = self.classe_de(&to)?.to_string();
                self.achar_metodo(&classe, &chave, false)?;
                Some(self.chamar(e, objeto, &classe, &chave, nome, args))
            }
            _ => None,
        }
    }

    /// O valor devolvido, no tipo que o verificador deu à chamada.
    fn resultado(&self, e: &Expr, x: String, f: &Funcao) -> String {
        match self.tipo_retorno(f) {
            Some(t) => self.como_classe(x, &t, &self.tipo_expr(e)),
            None => x,
        }
    }

    fn chamar(
        &mut self,
        e: &Expr,
        objeto: &Expr,
        classe: &str,
        chave: &str,
        nome: &str,
        args: &[Arg],
    ) -> String {
        let l = self.achar_metodo(classe, chave, false).unwrap();
        let f = self.metodo_c(&l).funcao.clone();
        let (c, dona) = self.despacho(classe, chave);
        let mut ops = vec![Operando {
            x: self.objeto(objeto, &dona, nome),
            tipo: format!("{} *", self.classes[&dona].c),
            efeito: self.efeito(objeto),
        }];
        ops.extend(self.valores(e, f.params.get(1..).unwrap_or(&[]), args));
        let (comeco, v) = self.ordenar(ops);
        let x = Self::depois_de(&comeco, format!("{c}({})", v.join(", ")));
        self.resultado(e, x, &f)
    }

    /// A função de C que atende `chave` num objeto de tipo `classe`, e a
    /// classe do ponteiro que ela recebe. Com mais de uma versão possível, é
    /// uma função gerada que olha a classe do objeto.
    fn despacho(&mut self, classe: &str, chave: &str) -> (String, String) {
        let mut versoes: Vec<(Lugar, Vec<String>)> = Vec::new();
        for n in &self.ordem_classes {
            if self.classes[n].abstrata || !self.eh_subtipo(n, classe) {
                continue;
            }
            let Some(l) = self.achar_metodo(n, chave, true) else {
                continue;
            };
            match versoes.iter_mut().find(|(v, _)| *v == l) {
                Some((_, cs)) => cs.push(n.clone()),
                None => versoes.push((l, vec![n.clone()])),
            }
        }
        if versoes.len() == 1 {
            let l = &versoes[0].0;
            return (self.metodo_c(l).c.clone(), l.0.clone());
        }
        let k = (classe.to_string(), chave.to_string());
        if let Some(n) = self.despachos.get(&k) {
            return (n.clone(), classe.to_string());
        }
        let l = self.achar_metodo(classe, chave, false).unwrap();
        let f = self.metodo_c(&l).funcao.clone();
        let curto = f.nome.as_ref().map_or("metodo", |d| &d.nome).to_string();
        let c = self.classes[classe].c.clone();
        let nome = self.nome_c(&format!("{c}_{curto}_do_objeto"), true);
        self.despachos.insert(k, nome.clone());
        let ret = self.tipo_retorno(&f).unwrap_or(Tipo::Vazio);
        let vazio = matches!(ret, Tipo::Vazio | Tipo::Nunca);
        let ret_c = if vazio {
            "void".to_string()
        } else {
            self.tipo_c(&ret, f.span)
        };
        let mut params = vec![format!("{c} *isto")];
        let mut repassa = Vec::new();
        for (i, p) in f.params.iter().skip(1).enumerate() {
            let t = self.tipo_decl(&p.decl);
            let tc = self.tipo_c(&t, p.decl.span);
            let n = format!("{}_{}", identificador(&p.decl.nome), i + 1);
            params.push(format!("{} {n}", junto(&tc)));
            repassa.push(n);
        }
        let cabeca = format!("{} {nome}({})", junto(&ret_c), params.join(", "));
        let _ = writeln!(self.prototipos, "GD_APOIO {cabeca};");
        let mut s = String::new();
        let _ = writeln!(s, "/* chama o `{curto}` da classe do objeto */");
        let _ = writeln!(s, "static {cabeca} {{");
        let _ = writeln!(s, "    switch (((gd_objeto *)isto)->classe) {{");
        for (l, cs) in &versoes {
            for n in cs {
                let _ = writeln!(s, "    case GD_{}:", self.classes[n].c);
            }
            let m = self.metodo_c(l);
            let mut v = vec![format!("({} *)isto", self.classes[&l.0].c)];
            v.extend(repassa.iter().cloned());
            let x = format!("{}({})", m.c, v.join(", "));
            if vazio {
                let _ = writeln!(s, "        {x};\n        return;");
            } else {
                let x = match self.tipo_retorno(&m.funcao) {
                    Some(t) => self.como_classe(x, &t, &ret),
                    None => x,
                };
                let _ = writeln!(s, "        return {x};");
            }
        }
        let _ = writeln!(s, "    }}");
        let _ = writeln!(
            s,
            "    gd_falhar(\"E3099\", {}, \"nenhuma classe tem este método\");",
            self.onde(f.span)
        );
        if !vazio {
            // nunca chega aqui; só cala o compilador de C
            let _ = writeln!(s, "    return {}({});", nome, {
                let mut v = vec!["isto".to_string()];
                v.extend(repassa);
                v.join(", ")
            });
        }
        let _ = writeln!(s, "}}\n");
        self.corpos_despacho.push_str(&s);
        (nome, classe.to_string())
    }

    /// `novo Classe(args)`.
    pub(crate) fn novo_objeto(&mut self, e: &Expr, args: &[Arg]) -> String {
        let classe = self
            .a
            .novos
            .get(&e.id)
            .and_then(|&g| self.classe_do_global(g));
        let Some(classe) = classe else {
            return self.fora_valor(e.span, "objetos desta classe");
        };
        let chave = self
            .a
            .sobrecargas
            .get(&e.id)
            .cloned()
            .unwrap_or("construtor".into());
        let construtor = self
            .achar_metodo(&classe, &chave, true)
            .map(|l| self.metodo_c(&l).funcao.clone());
        let ops = match &construtor {
            Some(f) => self.valores(e, &f.params[1..], args),
            None => Vec::new(),
        };
        let nome = self.criador(&classe, &chave);
        let (comeco, v) = self.ordenar(ops);
        Self::depois_de(&comeco, format!("{nome}({})", v.join(", ")))
    }

    /// Gera (uma vez) a função que cria um objeto da classe.
    fn criador(&mut self, classe: &str, chave: &str) -> String {
        let k = (classe.to_string(), format!("novo {chave}"));
        if let Some(n) = self.despachos.get(&k) {
            return n.clone();
        }
        let c = self.classes[classe].c.clone();
        let nome = self.nome_c(&format!("novo_{c}"), true);
        self.despachos.insert(k, nome.clone());
        let construtor = self.achar_metodo(classe, chave, true);
        let mut params = Vec::new();
        let mut repassa = Vec::new();
        if let Some(l) = &construtor {
            let f = self.metodo_c(l).funcao.clone();
            for (i, p) in f.params.iter().skip(1).enumerate() {
                let t = self.tipo_decl(&p.decl);
                let tc = self.tipo_c(&t, p.decl.span);
                let n = format!("{}_{}", identificador(&p.decl.nome), i + 1);
                params.push(format!("{} {n}", junto(&tc)));
                repassa.push(n);
            }
        }
        let params = if params.is_empty() {
            "void".to_string()
        } else {
            params.join(", ")
        };
        let cabeca = format!("{c} *{nome}({params})");
        let _ = writeln!(self.prototipos, "GD_APOIO {cabeca};");
        let mut s = String::new();
        let _ = writeln!(s, "/* novo {classe}(...) */\nstatic {cabeca} {{");
        let _ = writeln!(s, "    {c} *isto = gd_objeto_novo(sizeof({c}), GD_{c});");
        for n in self.linhagem(classe).iter().rev() {
            let d = &self.classes[n];
            if d.campos.iter().any(|x| x.global.is_none()) {
                let _ = writeln!(s, "    {0}_iniciar(({0} *)isto);", d.c);
            }
        }
        if let Some(l) = &construtor {
            let mut v = vec![format!("({} *)isto", self.classes[&l.0].c)];
            v.extend(repassa);
            let _ = writeln!(s, "    {}({});", self.metodo_c(l).c, v.join(", "));
        }
        let _ = writeln!(s, "    return isto;\n}}\n");
        self.corpos_despacho.push_str(&s);
        nome
    }

    /// `x é Classe`.
    pub(crate) fn eh_classe(&mut self, e: &Expr, valor: &Expr, negado: bool) -> String {
        let alvo = match self.a.eh.get(&e.id) {
            Some(TesteTipo::Classe(g)) => self.classe_do_global(*g),
            _ => None,
        };
        let t = self.tipo_expr(valor);
        let Some(alvo) = alvo.filter(|_| self.classe_de(&t).is_some()) else {
            return self.fora_valor(e.span, "este teste com `é`");
        };
        let x = self.expr(valor);
        let c = self.classes[&alvo].c.clone();
        let nome = format!("gd_e_{c}");
        let k = (alvo.clone(), "e".to_string());
        if self.despachos.insert(k, nome.clone()).is_none() {
            let _ = writeln!(self.prototipos, "GD_APOIO bool {nome}(const void *x);");
            let mut s = String::new();
            let _ = writeln!(s, "/* x é {alvo} */\nstatic bool {nome}(const void *x) {{");
            let _ = writeln!(s, "    if (!x) return false;");
            let _ = writeln!(s, "    switch (((const gd_objeto *)x)->classe) {{");
            let mut algum = false;
            for n in &self.ordem_classes {
                if !self.classes[n].abstrata && self.eh_subtipo(n, &alvo) {
                    let _ = writeln!(s, "    case GD_{}:", self.classes[n].c);
                    algum = true;
                }
            }
            if algum {
                let _ = writeln!(s, "        return true;");
            }
            let _ = writeln!(s, "    default:\n        return false;\n    }}\n}}\n");
            self.corpos_despacho.push_str(&s);
        }
        format!("{}{nome}({x})", if negado { "!" } else { "" })
    }

    /// `falhar ErroDeValor("mensagem")`: sem `tente` no subconjunto, o erro
    /// sempre termina o programa.
    pub(crate) fn falhar(&mut self, e: &Expr, span: Span) {
        let args = match &e.tipo {
            ExprK::Chamada { args, .. } | ExprK::Novo { args, .. } => args,
            _ => return self.fora(span, "`falhar` com este valor"),
        };
        let nome = match self.tipo_expr(e) {
            Tipo::Objeto(r) if !self.classes.contains_key(&*r.nome) => r.nome.to_string(),
            _ => return self.fora(span, "`falhar` com este valor"),
        };
        match args.as_slice() {
            [a] if a.nome.is_none() && self.tipo_expr(&a.valor) == Tipo::Texto => {
                let m = self.expr(&a.valor);
                let onde = self.onde(span);
                self.linha(&format!(
                    "gd_falhar(\"E3050\", {onde}, \"%s: %s\", {}, {m});",
                    literal_c(&nome)
                ));
            }
            _ => self.fora(span, "`falhar` com este valor"),
        }
    }

    // ----- geração --------------------------------------------------------------

    /// Os corpos dos métodos e os valores iniciais de cada classe.
    pub(crate) fn gerar_classes(&mut self) {
        for n in self.ordem_classes.clone() {
            let c = self.classes[&n].c.clone();
            let classe = self.classes[&n].classe.clone();
            // campos estáticos: variáveis globais
            let estaticos: Vec<(Id, String)> = self.classes[&n]
                .campos
                .iter()
                .filter_map(|x| Some((x.decl, x.global.clone()?)))
                .collect();
            for (decl, g) in estaticos {
                let t = self.a.tipos_decl.get(&decl).cloned().unwrap_or(Tipo::Erro);
                let tc = self.tipo_c(&t, classe.nome.span);
                let _ = writeln!(self.decl_globais, "static {} {g};", junto(&tc));
            }
            if self.classes[&n].campos.iter().any(|x| x.global.is_none()) {
                self.usados.clear();
                self.saida.clear();
                self.ultima_linha = 0;
                self.nivel = 1;
                for m in &classe.membros {
                    if let MembroK::Campo { decl, valor, .. } = &m.k {
                        if !m.estatico {
                            self.iniciar_campo(&n, decl, valor.as_ref(), "isto->");
                        }
                    }
                }
                self.nivel = 0;
                let corpo = self.corpo_pronto();
                let _ = writeln!(self.prototipos, "GD_APOIO void {c}_iniciar({c} *isto);");
                let _ = writeln!(
                    self.corpos,
                    "/* valores iniciais dos campos de {n} */\nstatic void {c}_iniciar({c} *isto) {{\n{corpo}}}\n"
                );
            }
            for i in 0..self.classes[&n].metodos.len() {
                let m = &self.classes[&n].metodos[i];
                if m.abstrato {
                    continue;
                }
                let (nome, f, estatico) = (m.c.clone(), m.funcao.clone(), m.estatico);
                self.funcao(&nome, &f, (!estatico).then_some(n.as_str()));
            }
        }
    }

    fn iniciar_campo(&mut self, classe: &str, decl: &Decl, valor: Option<&Expr>, antes: &str) {
        let t = self.tipo_decl(decl);
        let _ = self.tipo_c(&t, decl.span);
        let v = match valor {
            Some(v) => {
                let x = self.expr(v);
                self.converter(v, x, Some(&t))
            }
            None => self.valor_inicial(&t, decl.span),
        };
        let campo = self.classes[classe]
            .campos
            .iter()
            .find(|x| x.decl == decl.id)
            .map(|x| x.global.clone().unwrap_or(x.c.clone()))
            .unwrap_or_default();
        self.linha(&format!("{antes}{campo} = {v};"));
    }

    /// No ponto da declaração, em `main`: os campos estáticos recebem o valor.
    pub(crate) fn iniciar_estaticos(&mut self, c: &Classe) {
        for m in &c.membros {
            if let MembroK::Campo { decl, valor, .. } = &m.k {
                if m.estatico {
                    self.iniciar_campo(&c.nome.nome, decl, valor.as_ref(), "");
                }
            }
        }
    }

    /// Chamada do construtor da mãe que o programa deixou por conta do Gandr.
    pub(crate) fn super_implicito(&mut self, f: &Funcao) {
        let Some(mae) = self
            .a
            .super_implicito
            .get(&f.id)
            .and_then(|&g| self.classe_do_global(g))
        else {
            return;
        };
        let chave = self
            .a
            .super_implicito_nome
            .get(&f.id)
            .cloned()
            .unwrap_or("construtor".into());
        if let Some(l) = self.achar_metodo(&mae, &chave, true) {
            let g = self.metodo_c(&l).funcao.clone();
            let mut v = vec![format!("({} *)isto", self.classes[&l.0].c)];
            for p in &g.params[1..] {
                match &p.padrao {
                    Some(x) if expr::literal(x) => {
                        let t = self.tipo_decl(&p.decl);
                        let y = self.expr(x);
                        v.push(self.converter(x, y, Some(&t)));
                    }
                    _ => self.fora(f.span, "valor padrão que não é um literal"),
                }
            }
            self.linha(&format!("{}({});", self.metodo_c(&l).c, v.join(", ")));
        }
    }

    /// Os números das classes, as `struct`s (a mãe antes da filha) e o apoio
    /// que precisa conhecer todas.
    pub(crate) fn declaracoes_de_classes(&mut self) -> String {
        let mut s = String::new();
        if self.classes.is_empty() {
            return s;
        }
        s.push_str("/* ----- classes do programa ----- */\n\n");
        let nomes: Vec<String> = self
            .ordem_classes
            .iter()
            .map(|n| format!("GD_{}", self.classes[n].c))
            .collect();
        let _ = writeln!(s, "enum {{ {} }};\n", nomes.join(", "));
        for n in &self.ordem_classes {
            let c = &self.classes[n];
            if c.interface {
                let _ = writeln!(s, "typedef gd_objeto {};", c.c);
            } else {
                let _ = writeln!(s, "typedef struct {0} {0};", c.c);
            }
        }
        s.push('\n');
        let mut prontas: Vec<String> = Vec::new();
        for n in self.ordem_classes.clone() {
            for n in self.linhagem(&n).into_iter().rev() {
                if prontas.contains(&n) || self.classes[&n].interface {
                    continue;
                }
                prontas.push(n.clone());
                let _ = writeln!(s, "struct {} {{", self.classes[&n].c);
                match self.classes[&n]
                    .pai
                    .as_ref()
                    .and_then(|p| self.classes.get(p))
                {
                    Some(p) => {
                        let _ = writeln!(s, "    {} mae;", p.c);
                    }
                    None => s.push_str("    gd_objeto gd;\n"),
                }
                let campos: Vec<(Id, String)> = self.classes[&n]
                    .campos
                    .iter()
                    .filter(|x| x.global.is_none())
                    .map(|x| (x.decl, x.c.clone()))
                    .collect();
                let span = self.classes[&n].classe.nome.span;
                for (decl, c) in campos {
                    let t = self.a.tipos_decl.get(&decl).cloned().unwrap_or(Tipo::Erro);
                    let tc = self.tipo_c(&t, span);
                    let sep = if tc.ends_with('*') { "" } else { " " };
                    let _ = writeln!(s, "    {tc}{sep}{c};");
                }
                s.push_str("};\n\n");
            }
        }
        s.push_str("GD_APOIO gd_texto gd_exibir_objeto(const void *x);\n");
        s
    }

    /// `escreva(objeto)`: o `paraTexto` da classe, ou `<Conta #1>`.
    pub(crate) fn exibidor_de_objetos(&self) -> String {
        let mut s = String::new();
        if self.classes.is_empty() {
            return s;
        }
        let nomes: Vec<String> = self.ordem_classes.iter().map(|n| literal_c(n)).collect();
        let _ = writeln!(
            s,
            "GD_APOIO gd_texto gd_nome_da_classe(const void *x) {{\n    static const char *const nomes[] = {{{}}};\n    return x ? nomes[((const gd_objeto *)x)->classe] : \"nulo\";\n}}\n",
            nomes.join(", ")
        );
        s.push_str("/* o `paraTexto` da classe do objeto, ou <Classe #número> */\n");
        s.push_str("GD_APOIO gd_texto gd_exibir_objeto(const void *x) {\n");
        s.push_str("    const gd_objeto *o = x;\n    if (!o) return \"nulo\";\n");
        let mut casos = String::new();
        for n in &self.ordem_classes {
            if self.classes[n].abstrata {
                continue;
            }
            let Some(l) = self.achar_metodo(n, "paraTexto", true) else {
                continue;
            };
            let m = self.metodo_c(&l);
            if m.funcao.params.len() == 1 && self.tipo_retorno(&m.funcao) == Some(Tipo::Texto) {
                let _ = writeln!(
                    casos,
                    "    case GD_{}: return {}(({} *)x);",
                    self.classes[n].c, m.c, self.classes[&l.0].c
                );
            }
        }
        if !casos.is_empty() {
            let _ = writeln!(
                s,
                "    switch (o->classe) {{\n{casos}    default: break;\n    }}"
            );
        }
        s.push_str("    return gd_juntar(5, (gd_texto[]){\"<\", gd_nome_da_classe(x), \" #\", gd_exibir_i(o->numero), \">\"});\n}\n\n");
        s
    }
}
