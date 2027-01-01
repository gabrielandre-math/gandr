//! Funções e classes: parâmetros com valor padrão, métodos, acessores,
//! operadores, interfaces, mesclas, registros, enumerações e extensões.

use super::expr::P_PRIM;
use super::{nome_tipo, Emissor};
use crate::comum::literal_texto;
use gandr_sintaxe::ast::*;

/// O valor padrão pode ir direto na assinatura do Python?
fn padrao_literal_py(e: &Expr) -> bool {
    e.eh_literal() && !matches!(e.tipo, ExprK::Vetor(_))
}

impl Emissor<'_> {
    /// Parâmetros como aparecem na assinatura.
    pub fn params(&mut self, f: &Funcao) -> Vec<String> {
        let mut r = Vec::new();
        for p in &f.params {
            let n = self.nome_decl(&p.decl);
            if p.variadico {
                r.push(if self.py {
                    format!("*{n}")
                } else {
                    format!("...{n}")
                });
                continue;
            }
            match &p.padrao {
                None => r.push(n),
                Some(v) => {
                    if self.py {
                        if padrao_literal_py(v) {
                            let s = self.e(v);
                            r.push(format!("{n}={s}"));
                        } else {
                            r.push(format!("{n}=gandr.AUSENTE"));
                        }
                    } else {
                        let s = self.e(v);
                        r.push(format!("{n} = {s}"));
                    }
                }
            }
        }
        r
    }

    /// Começo do corpo: valores padrão que não cabem na assinatura do Python
    /// e o vetor dos parâmetros variádicos.
    pub fn preambulo_params(&mut self, f: &Funcao) {
        self.preambulo_padroes_py(f);
        let operador = f
            .nome
            .as_ref()
            .is_some_and(|d| d.nome.starts_with("operador "));
        if self.operadores_soltos && operador {
            for p in f.params.iter().filter(|p| super::escrito_real(&p.tipo)) {
                let n = self.nome_decl(&p.decl);
                let fim = self.fim_instr();
                self.linha(format!("{n} = gandr.como_real({n}){fim}"));
            }
        }
        // parâmetros com tamanho (`b: byte`): conferidos na entrada, como na
        // máquina do Gandr
        for p in &f.params {
            if p.variadico {
                continue;
            }
            if let Some(fx) = self.a.faixas_decl.get(&p.decl.id).copied() {
                if fx.largura.confere() && fx.profundidade == 0 {
                    let n = self.nome_decl(&p.decl);
                    let v = self.com_faixa(fx, n.clone());
                    let fim = self.fim_instr();
                    self.linha(format!("{n} = {v}{fim}"));
                }
            }
        }
    }

    /// Algum parâmetro com tamanho que precisa de conferência na entrada?
    pub fn tem_param_com_faixa(&self, f: &Funcao) -> bool {
        f.params.iter().any(|p| {
            !p.variadico
                && self
                    .a
                    .faixas_decl
                    .get(&p.decl.id)
                    .is_some_and(|fx| fx.largura.confere() && fx.profundidade == 0)
        })
    }

    fn preambulo_padroes_py(&mut self, f: &Funcao) {
        if !self.py {
            return;
        }
        for p in &f.params {
            let n = self.nome_decl(&p.decl);
            if p.variadico {
                self.linha(format!("{n} = list({n})"));
                continue;
            }
            if let Some(v) = &p.padrao {
                if !padrao_literal_py(v) {
                    let s = self.e(v);
                    let cab = self.se(&format!("{n} is gandr.AUSENTE"));
                    let m = self.abrir(cab);
                    self.linha(format!("{n} = {s}"));
                    self.fechar(m);
                }
            }
        }
    }

    /// Corpo de uma função (sem a linha de declaração).
    fn corpo_funcao(&mut self, f: &Funcao) {
        let lacos = std::mem::take(&mut self.lacos);
        let alvos = std::mem::take(&mut self.alvos);
        self.funcoes.push(f.id);
        self.declaracoes_escopo(f.id);
        self.preambulo_params(f);
        // função com `produzir`: no JavaScript o corpo vira um `function*`
        // embrulhado; no Python o `yield` já faz dela um gerador, e o
        // decorador `@gandr.gerador` (posto na declaração) embrulha o resultado.
        let gerador_js = !self.py && gandr_semantica::dicas::tem_produzir(f);
        let marca_gerador = gerador_js.then(|| self.abrir("return gandr.gerador(function* ()"));
        match &f.corpo {
            CorpoFuncao::Bloco(b) => self.instrs(&b.instrucoes),
            CorpoFuncao::Expr(e) => {
                let s = self.e(e);
                let fim = self.fim_instr();
                self.linha(format!("return {s}{fim}"));
            }
        }
        if marca_gerador.is_some() {
            self.ind -= 1;
            self.linha("}.call(this));");
        }
        self.funcoes.pop();
        self.lacos = lacos;
        self.alvos = alvos;
    }

    /// `def nome(...):` com o corpo, no Python.
    pub fn funcao_corpo_py(&mut self, nome: &str, f: &Funcao, params: &[String], antes: &[String]) {
        for d in antes {
            self.linha(d);
        }
        let m = self.abrir(format!("def {nome}({})", params.join(", ")));
        self.corpo_funcao(f);
        self.fechar(m);
    }

    pub fn funcao_decl(&mut self, f: &Funcao, exportar: bool) {
        let Some(d) = &f.nome else {
            return;
        };
        let nome = self.nome_decl(d);
        let memorizar =
            self.a.memorizar.contains(&f.id) || f.decoradores.iter().any(|d| d.nome == "memorizar");
        let params = self.params(f);
        if self.py {
            let mut antes = if memorizar {
                vec!["@gandr.memorizar".to_string()]
            } else {
                Vec::new()
            };
            if gandr_semantica::dicas::tem_produzir(f) {
                antes.push("@gandr.gerador".to_string());
            }
            self.funcao_corpo_py(&nome, f, &params, &antes);
            return;
        }
        let ex = if exportar { "export " } else { "" };
        if memorizar {
            let m = self.abrir(format!(
                "{ex}const {nome} = gandr.memorizar(function ({})",
                params.join(", ")
            ));
            self.corpo_funcao(f);
            self.ind -= 1;
            // sem nome na função de dentro: a chamada recursiva passa pela memória
            self.linha(format!("}}, \"{nome}\");"));
            let _ = m;
        } else {
            let m = self.abrir(format!("{ex}function {nome}({})", params.join(", ")));
            self.corpo_funcao(f);
            self.fechar(m);
        }
    }

    // ----- classes ---------------------------------------------------------------------

    pub fn classe(&mut self, c: &Classe, exportar: bool) {
        for d in c.decoradores.iter().filter(|d| d.nome == "visualizar") {
            let comentario = self.sem_traducao(
                "@visualizar",
                "marca a classe para o motor de desenhos do Gandr, que não existe no alvo",
                d.span,
            );
            self.comentario(comentario);
        }
        match c.tipo {
            TipoClasse::Extensao => self.extensao(c),
            _ => self.classe_comum(c, exportar),
        }
    }

    fn bases(&self, c: &Classe) -> Vec<String> {
        let mut v = Vec::new();
        for t in &c.mesclas {
            if let Some(n) = nome_tipo(t) {
                v.push(self.nome_classe_uso(&n));
            }
        }
        if let Some(n) = c.pai.as_ref().and_then(nome_tipo) {
            v.push(self.nome_classe_uso(&n));
        }
        for t in &c.interfaces {
            if let Some(n) = nome_tipo(t) {
                v.push(self.nome_classe_uso(&n));
            }
        }
        v
    }

    /// Classes declaradas direto dentro de `c`, na ordem do arquivo, com as
    /// mães antes das filhas.
    fn aninhadas_de(&self, c: &Classe) -> Vec<std::rc::Rc<Classe>> {
        let mut v: Vec<std::rc::Rc<Classe>> = Vec::new();
        for i in &self.m.programa.instrucoes {
            let x = match &i.tipo {
                InstrK::Classe(x) => x,
                InstrK::Exportar(d) => match &d.tipo {
                    InstrK::Classe(x) => x,
                    _ => continue,
                },
                _ => continue,
            };
            if x.externa.as_deref() == Some(c.nome.nome.as_str()) {
                v.push(x.clone());
            }
        }
        // mães antes das filhas
        let mut ordem: Vec<std::rc::Rc<Classe>> = Vec::new();
        while !v.is_empty() {
            let k = v
                .iter()
                .position(|x| {
                    !x.pai
                        .iter()
                        .chain(x.interfaces.iter())
                        .filter_map(nome_tipo)
                        .any(|d| v.iter().any(|o| o.nome.nome == d))
                })
                .unwrap_or(0);
            ordem.push(v.remove(k));
        }
        ordem
    }

    fn classe_comum(&mut self, c: &Classe, exportar: bool) {
        let nome = self.nome_decl(&c.nome);
        let aninhada = c.externa.is_some();
        // o nome na declaração: `Ponto` dentro de `Mapa`
        let nome_decl = if aninhada {
            crate::comum::seguro(c.nome_curto(), self.py)
        } else {
            nome.clone()
        };
        let base_apoio = match c.tipo {
            TipoClasse::Registro => "gandr.Registro",
            TipoClasse::Enumeracao => "gandr.Enumeracao",
            _ => "gandr.Objeto",
        };
        let bases = self.bases(c);
        let tem_pai = c.pai.is_some();
        let campos: Vec<&Membro> = c
            .membros
            .iter()
            .filter(|m| matches!(m.k, MembroK::Campo { .. }) && !m.estatico)
            .collect();
        let estaticos: Vec<&Membro> = c
            .membros
            .iter()
            .filter(|m| matches!(m.k, MembroK::Campo { .. }) && m.estatico)
            .collect();
        let tem_menor = c.membros.iter().any(|m| m.nome() == "operador <");
        let tem_igual = c.membros.iter().any(|m| m.nome() == "operador ==");
        self.classe_atual.push((nome.clone(), tem_pai));
        if self.py {
            if tem_menor {
                self.linha("@gandr.ordenavel");
            }
            let mut b = Vec::new();
            if c.tipo == TipoClasse::Registro || c.tipo == TipoClasse::Enumeracao {
                b.push(base_apoio.to_string());
                b.extend(
                    bases
                        .iter()
                        .filter(|x| {
                            !c.pai
                                .as_ref()
                                .and_then(nome_tipo)
                                .is_some_and(|p| self.nome_classe_uso(&p) == **x)
                        })
                        .cloned(),
                );
            } else if bases.is_empty() {
                b.push(base_apoio.to_string());
            } else {
                b.extend(bases.clone());
            }
            let m = self.abrir(format!("class {nome_decl}({})", b.join(", ")));
            if let Some(v) = self.parametros_reais(c) {
                let v: String = v.iter().map(|i| format!("{i}, ")).collect();
                self.linha(format!("_reais = ({})", v.trim_end()));
            }
            if c.tipo == TipoClasse::Registro {
                self.registro_py(c);
            } else if !campos.is_empty() {
                let mm = self.abrir("def _campos(self)");
                for cp in &campos {
                    self.iniciar_campo(cp, "self");
                }
                self.fechar(mm);
            }
            if tem_igual {
                self.linha("__hash__ = gandr.Objeto.__hash__");
            }
            self.metodos(c);
            for a in self.aninhadas_de(c) {
                self.classe(&a, false);
            }
            self.fechar(m);
        } else {
            let ex = if exportar { "export " } else { "" };
            let pai = match c.pai.as_ref().and_then(nome_tipo) {
                Some(p) if c.tipo != TipoClasse::Registro && c.tipo != TipoClasse::Enumeracao => {
                    self.nome_classe_uso(&p)
                }
                _ => base_apoio.to_string(),
            };
            let m = if aninhada {
                // campo estático da classe de fora; a classe anônima ganha o
                // nome do campo
                self.abrir(format!("static {nome_decl} = class extends {pai}"))
            } else {
                self.abrir(format!("{ex}class {nome} extends {pai}"))
            };
            if aninhada {
                self.linha(format!(
                    "static _nomeGandr = {};",
                    literal_texto(&c.nome.nome)
                ));
            }
            if let Some(v) = self.parametros_reais(c) {
                let v: Vec<String> = v.iter().map(|i| i.to_string()).collect();
                self.linha(format!("static _reais = [{}];", v.join(", ")));
            }
            if c.tipo == TipoClasse::Registro {
                self.registro_js(c);
            } else if !campos.is_empty() {
                let mm = self.abrir("_campos()");
                for cp in &campos {
                    self.iniciar_campo(cp, "this");
                }
                self.fechar(mm);
            }
            self.metodos(c);
            for a in self.aninhadas_de(c) {
                self.classe(&a, false);
            }
            self.fechar(m);
            if aninhada {
                if let Some(l) = self.linhas.last_mut() {
                    l.push(';');
                }
            }
        }
        let linhas_corpo = self.linhas.len();
        // campos estáticos depois da classe (podem usar a própria classe)
        for cp in &estaticos {
            if let MembroK::Campo { decl, valor, .. } = &cp.k {
                let v = match valor {
                    Some(v) => self.e(v),
                    None => {
                        let t = self.tipo_decl(decl.id);
                        self.valor_padrao(t.as_ref())
                    }
                };
                let f = self.fim_instr();
                let a = self.atributo(&decl.nome);
                self.linha(format!("{nome}.{a} = {v}{f}"));
            }
        }
        match c.tipo {
            TipoClasse::Enumeracao => {
                let vs: Vec<String> = c
                    .variantes
                    .iter()
                    .map(|v| {
                        let campos: Vec<String> = v
                            .campos
                            .iter()
                            .map(|(d, _)| literal_texto(&d.nome))
                            .collect();
                        if self.py {
                            format!("({}, [{}])", literal_texto(&v.nome.nome), campos.join(", "))
                        } else {
                            format!("[{}, [{}]]", literal_texto(&v.nome.nome), campos.join(", "))
                        }
                    })
                    .collect();
                let f = self.fim_instr();
                self.linha(format!("gandr.enumeracao({nome}, [{}]){f}", vs.join(", ")));
            }
            _ if !self.py => {
                let mut extras = Vec::new();
                for t in c.interfaces.iter().chain(c.mesclas.iter()) {
                    if let Some(n) = nome_tipo(t) {
                        extras.push(self.nome_classe_uso(&n));
                    }
                }
                if c.tipo == TipoClasse::Registro {
                    if let Some(p) = c.pai.as_ref().and_then(nome_tipo) {
                        extras.push(self.nome_classe_uso(&p));
                    }
                }
                if !extras.is_empty() {
                    self.linha(format!(
                        "gandr.implementar({nome}, [{}]);",
                        extras.join(", ")
                    ));
                }
                if tem_menor {
                    self.linha(format!("gandr.ordenavel({nome});"));
                }
            }
            _ => {}
        }
        // o que veio depois da classe aninhada sai depois da de fora
        if aninhada {
            let ind = "    ".repeat(self.ind);
            let extra: Vec<String> = self
                .linhas
                .drain(linhas_corpo..)
                .map(|l| l.strip_prefix(&ind).unwrap_or(&l).to_string())
                .collect();
            self.depois_aninhadas.extend(extra);
        } else {
            let extra = std::mem::take(&mut self.depois_aninhadas);
            for l in extra {
                self.linha(l);
            }
        }
        self.classe_atual.pop();
    }

    fn iniciar_campo(&mut self, cp: &Membro, eu: &str) {
        if let MembroK::Campo { decl, valor, .. } = &cp.k {
            let v = match valor {
                Some(v) => self.e(v),
                None => {
                    let t = self.tipo_decl(decl.id);
                    self.valor_padrao(t.as_ref())
                }
            };
            let a = self.atributo(&decl.nome);
            let f = self.fim_instr();
            self.linha(format!("{eu}.{a} = {v}{f}"));
        }
    }

    fn campos_registro(c: &Classe) -> Vec<(&Decl, Option<&Expr>)> {
        c.membros
            .iter()
            .filter_map(|m| match &m.k {
                MembroK::Campo { decl, valor, .. } if !m.estatico => Some((decl, valor.as_ref())),
                _ => None,
            })
            .collect()
    }

    /// As posições dos parâmetros `real` do construtor, quando alguma classe
    /// do programa é usada como valor: a chamada sem tipo converte por elas.
    fn parametros_reais(&self, c: &Classe) -> Option<Vec<usize>> {
        if !self.classes_soltas {
            return None;
        }
        let tipos: Vec<&Option<TipoAst>> = if c.tipo == TipoClasse::Registro {
            c.membros
                .iter()
                .filter(|m| !m.estatico)
                .filter_map(|m| match &m.k {
                    MembroK::Campo { tipo, .. } => Some(tipo),
                    _ => None,
                })
                .collect()
        } else {
            let construtor = c.membros.iter().find_map(|m| match &m.k {
                MembroK::Metodo {
                    tipo: TipoMetodo::Construtor,
                    funcao,
                    ..
                } => Some(funcao),
                _ => None,
            })?;
            construtor
                .params
                .iter()
                .filter(|p| p.decl.nome != "isto")
                .map(|p| &p.tipo)
                .collect()
        };
        let v: Vec<usize> = (0..tipos.len())
            .filter(|i| super::escrito_real(tipos[*i]))
            .collect();
        (!v.is_empty() || c.pai.is_some()).then_some(v)
    }

    fn registro_py(&mut self, c: &Classe) {
        let campos = Self::campos_registro(c);
        let nomes: Vec<String> = campos.iter().map(|(d, _)| literal_texto(&d.nome)).collect();
        let virgula = if nomes.len() == 1 { "," } else { "" };
        self.linha(format!("_nomes = ({}{virgula})", nomes.join(", ")));
        let mut params = vec!["self".to_string()];
        let mut tardios = Vec::new();
        for (d, v) in &campos {
            let n = self.atributo(&d.nome);
            match v {
                None => params.push(n),
                Some(v) if padrao_literal_py(v) => {
                    let s = self.e(v);
                    params.push(format!("{n}={s}"));
                }
                Some(v) => {
                    params.push(format!("{n}=gandr.AUSENTE"));
                    tardios.push((n, *v));
                }
            }
        }
        let m = self.abrir(format!("def __init__({})", params.join(", ")));
        for (n, v) in tardios {
            let s = self.e(v);
            let cab = self.se(&format!("{n} is gandr.AUSENTE"));
            let mm = self.abrir(cab);
            self.linha(format!("{n} = {s}"));
            self.fechar(mm);
        }
        for (d, _) in &campos {
            let n = self.atributo(&d.nome);
            self.linha(format!("self.{n} = {n}"));
        }
        self.fechar(m);
    }

    fn registro_js(&mut self, c: &Classe) {
        let campos = Self::campos_registro(c);
        let nomes: Vec<String> = campos.iter().map(|(d, _)| literal_texto(&d.nome)).collect();
        self.linha(format!(
            "static get _nomes() {{ return [{}]; }}",
            nomes.join(", ")
        ));
        let mut params = Vec::new();
        for (d, v) in &campos {
            match v {
                None => params.push(d.nome.clone()),
                Some(v) => {
                    let s = self.e(v);
                    params.push(format!("{} = {s}", d.nome));
                }
            }
        }
        let m = self.abrir(format!("construtor({})", params.join(", ")));
        for (d, _) in &campos {
            self.linha(format!("this.{0} = {0};", d.nome));
        }
        self.fechar(m);
    }

    /// Métodos, acessores e operadores de uma classe.
    fn metodos(&mut self, c: &Classe) {
        let mut feitos_obter: Vec<String> = Vec::new();
        for (k, m) in c.membros.iter().enumerate() {
            let MembroK::Metodo {
                tipo,
                funcao,
                sem_corpo,
            } = &m.k
            else {
                continue;
            };
            let nome_g = funcao
                .nome
                .as_ref()
                .map(|d| d.nome.clone())
                .unwrap_or_default();
            match tipo {
                TipoMetodo::Obter => {
                    feitos_obter.push(nome_g.clone());
                    self.metodo(funcao, m, *sem_corpo, Acessor::Obter);
                    // o `definir` do mesmo nome vem logo depois no Python
                    if self.py {
                        if let Some(def) = c.membros.iter().find(|x| {
                            matches!(&x.k, MembroK::Metodo { tipo: TipoMetodo::Definir, funcao: f, .. } if f.nome.as_ref().is_some_and(|d| d.nome == nome_g))
                        }) {
                            if let MembroK::Metodo { funcao: f, sem_corpo: s, .. } = &def.k {
                                self.metodo(f, def, *s, Acessor::Definir(true));
                            }
                        }
                    }
                }
                TipoMetodo::Definir => {
                    if self.py {
                        let tem_obter = c.membros[..].iter().any(|x| {
                            matches!(&x.k, MembroK::Metodo { tipo: TipoMetodo::Obter, funcao: f, .. } if f.nome.as_ref().is_some_and(|d| d.nome == nome_g))
                        });
                        if tem_obter {
                            continue;
                        }
                        self.metodo(funcao, m, *sem_corpo, Acessor::Definir(false));
                    } else {
                        self.metodo(funcao, m, *sem_corpo, Acessor::Definir(false));
                    }
                }
                _ => self.metodo(funcao, m, *sem_corpo, Acessor::Nao),
            }
            let _ = k;
        }
    }

    fn metodo(&mut self, f: &Funcao, m: &Membro, sem_corpo: bool, acessor: Acessor) {
        let nome_g = f.nome.as_ref().map(|d| d.nome.clone()).unwrap_or_default();
        let nome = self.nome_metodo_de(f, &nome_g);
        let construtor = matches!(
            &m.k,
            MembroK::Metodo {
                tipo: TipoMetodo::Construtor,
                ..
            }
        );
        if construtor && self.a.metodos_internos.contains_key(&f.id) {
            let c = self.sem_traducao(
                "construtor sobrecarregado",
                "tem mais de uma versão, e uma classe do alvo tem um construtor só",
                f.span,
            );
            self.comentario(&c);
            return;
        }
        let params = self.params(f);
        let super_impl = construtor && self.a.super_implicito.contains_key(&f.id);
        if self.py {
            match acessor {
                Acessor::Obter => self.linha("@property"),
                Acessor::Definir(true) => self.linha(format!("@{nome}.setter")),
                Acessor::Definir(false) => {}
                Acessor::Nao => {
                    if m.estatico {
                        self.linha("@staticmethod");
                    }
                    if gandr_semantica::dicas::tem_produzir(f) {
                        self.linha("@gandr.gerador");
                    }
                }
            }
            let nome_def = match acessor {
                Acessor::Definir(false) => format!("_definir_{nome}"),
                _ => nome.clone(),
            };
            let marca = self.abrir(format!("def {nome_def}({})", params.join(", ")));
            if sem_corpo {
                self.linha(format!(
                    "raise gandr.ErroNaoImplementado({})",
                    literal_texto(&format!("`{nome_g}` não foi implementado"))
                ));
            } else {
                if super_impl {
                    self.linha("super().__init__()");
                }
                self.corpo_funcao(f);
            }
            self.fechar(marca);
            if let Acessor::Definir(false) = acessor {
                self.linha(format!("{nome} = property(None, {nome_def})"));
            }
            return;
        }
        let prefixo = match acessor {
            Acessor::Obter => "get ",
            Acessor::Definir(_) => "set ",
            Acessor::Nao => {
                if m.estatico {
                    "static "
                } else {
                    ""
                }
            }
        };
        // `isto` é implícito no JavaScript
        let params: Vec<String> = if m.estatico || params.is_empty() {
            params
        } else {
            params[1..].to_vec()
        };
        let marca = self.abrir(format!("{prefixo}{nome}({})", params.join(", ")));
        if sem_corpo {
            self.linha(format!(
                "throw new gandr.ErroNaoImplementado({});",
                literal_texto(&format!("`{nome_g}` não foi implementado"))
            ));
        } else {
            if super_impl {
                self.linha("super.construtor();");
            }
            self.corpo_funcao(f);
        }
        self.fechar(marca);
    }

    /// `extensão texto { ... }`: cada método vira uma função comum.
    fn extensao(&mut self, c: &Classe) {
        let alvo = c
            .alvo
            .as_ref()
            .and_then(nome_tipo)
            .unwrap_or_else(|| "tipo".into());
        for m in &c.membros {
            if let MembroK::Metodo { funcao, .. } = &m.k {
                let Some(d) = &funcao.nome else { continue };
                let nome = format!("{}_{}", gandr_diagnosticos::sem_acentos(&alvo), d.nome);
                let nome = crate::comum::seguro(&nome, self.py);
                let params = self.params(funcao);
                if self.py {
                    self.funcao_corpo_py(&nome, funcao, &params, &[]);
                } else {
                    // chamada com `nome.call(valor, ...)`: `isto` é o `this`
                    let ps: Vec<String> = params.iter().skip(1).cloned().collect();
                    let marca = self.abrir(format!("function {nome}({})", ps.join(", ")));
                    self.corpo_funcao(funcao);
                    self.fechar(marca);
                }
                self.vazia();
            }
        }
    }

    /// Nomes das funções de extensão declaradas neste arquivo (pela global).
    pub fn registrar_extensoes(&mut self) {
        let mut novas = Vec::new();
        for i in &self.m.programa.instrucoes {
            let c = match &i.tipo {
                InstrK::Classe(c) => c.clone(),
                InstrK::Exportar(d) => match &d.tipo {
                    InstrK::Classe(c) => c.clone(),
                    _ => continue,
                },
                _ => continue,
            };
            if c.tipo != TipoClasse::Extensao {
                continue;
            }
            let alvo = c
                .alvo
                .as_ref()
                .and_then(nome_tipo)
                .unwrap_or_else(|| "tipo".into());
            for m in &c.membros {
                if let MembroK::Metodo { funcao, .. } = &m.k {
                    if let (Some(d), Some(g)) = (&funcao.nome, self.a.extensoes.get(&funcao.id)) {
                        let nome = format!("{}_{}", gandr_diagnosticos::sem_acentos(&alvo), d.nome);
                        novas.push((*g, crate::comum::seguro(&nome, self.py)));
                    }
                }
            }
        }
        self.extensoes.extend(novas);
        let _ = P_PRIM;
    }
}

#[derive(Clone, Copy)]
enum Acessor {
    Nao,
    Obter,
    /// `definir`; `true` quando há `obter` do mesmo nome (Python: `@x.setter`).
    Definir(bool),
}
