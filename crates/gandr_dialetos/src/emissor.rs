//! Emissor de código Gandr para a árvore comum do VisuAlg e do Portugol Studio.
//!
//! O emissor conhece os tipos de cada variável e de cada função, então escolhe
//! a forma Gandr certa para cada operação: divisão inteira, concatenação de
//! texto com número, leitura conforme o tipo, deslocamento de índices de
//! vetores que não começam em zero e parâmetros por referência.

use crate::arvore::*;
use crate::saida::{literal_caractere, literal_real, literal_texto, nome_gandr, Saida};
use gandr_diagnosticos::{Diagnostico, Span};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sabor {
    VisuAlg,
    Portugol,
    /// Calango, Mapler e Portugol IPT: divisão real e reais escritos como
    /// no VisuAlg; o Mapler e o Portugol IPT não diferenciam maiúsculas.
    Calango,
    Mapler,
    Ipt,
    /// BIRL: como o C, a divisão de inteiros é inteira.
    Birl,
}

impl Sabor {
    /// Os nomes não diferenciam maiúsculas de minúsculas nem acentos.
    fn sem_caixa(self) -> bool {
        matches!(self, Sabor::VisuAlg | Sabor::Mapler | Sabor::Ipt)
    }

    /// Reais escritos sem o `.0` quando são inteiros (como nos
    /// interpretadores da outra linguagem para esses dialetos).
    fn real_curto(self) -> bool {
        matches!(
            self,
            Sabor::VisuAlg | Sabor::Calango | Sabor::Mapler | Sabor::Ipt
        )
    }

    /// `inteiro / inteiro` dá inteiro, como no C.
    fn divisao_inteira(self) -> bool {
        matches!(self, Sabor::Portugol | Sabor::Birl)
    }
}

#[derive(Clone, Debug)]
struct InfoVar {
    g: String,
    tipo: Tipo,
    /// Posição inicial de cada dimensão, já em Gandr ("0" quando não há deslocamento).
    bases: Vec<String>,
}

#[derive(Clone, Debug)]
struct InfoParam {
    tipo: Tipo,
    por_ref: bool,
}

#[derive(Clone, Debug)]
struct InfoFunc {
    g: String,
    params: Vec<InfoParam>,
    retorno: Tipo,
}

impl InfoFunc {
    fn refs(&self) -> usize {
        self.params.iter().filter(|p| p.por_ref).count()
    }
}

#[derive(Clone, Debug)]
struct InfoCampo {
    chave: String,
    g: String,
    tipo: Tipo,
    bases: Vec<String>,
}

#[derive(Clone, Debug)]
struct InfoReg {
    g: String,
    campos: Vec<InfoCampo>,
}

/// Expressão já traduzida: o texto Gandr, o tipo e a precedência do operador
/// mais externo (para decidir onde pôr parênteses).
#[derive(Clone, Debug)]
pub struct E {
    pub s: String,
    pub t: Tipo,
    pub p: u8,
}

pub(crate) const P_OU: u8 = 2;
pub(crate) const P_E: u8 = 3;
pub(crate) const P_NAO: u8 = 4;
pub(crate) const P_CMP: u8 = 5;
pub(crate) const P_BOU: u8 = 6;
pub(crate) const P_BXOU: u8 = 7;
pub(crate) const P_BE: u8 = 8;
pub(crate) const P_DESL: u8 = 9;
pub(crate) const P_ADD: u8 = 11;
pub(crate) const P_MUL: u8 = 12;
pub(crate) const P_UN: u8 = 13;
pub(crate) const P_POT: u8 = 14;
pub(crate) const P_ATOM: u8 = 15;

pub(crate) fn e(s: impl Into<String>, t: Tipo, p: u8) -> E {
    E { s: s.into(), t, p }
}

pub(crate) fn atomo(s: impl Into<String>, t: Tipo) -> E {
    e(s, t, P_ATOM)
}

pub(crate) fn par(x: &E, min: u8) -> String {
    if x.p < min {
        format!("({})", x.s)
    } else {
        x.s.clone()
    }
}

/// Nome Gandr de um tipo.
pub fn nome_tipo(t: &Tipo, regs: &dyn Fn(&str) -> String) -> String {
    match t {
        Tipo::Inteiro => "inteiro".into(),
        Tipo::Real => "real".into(),
        Tipo::Texto => "texto".into(),
        Tipo::Caractere => "caractere".into(),
        Tipo::Logico => "lógico".into(),
        Tipo::Vazio => "vazio".into(),
        Tipo::Vetor(el, n) => format!("{}{}", nome_tipo(el, regs), "[]".repeat(*n)),
        Tipo::Registro(r) => regs(r),
        Tipo::Desconhecido => "qualquer".into(),
    }
}

pub struct Emissor {
    pub s: Saida,
    pub diags: Vec<Diagnostico>,
    sabor: Sabor,
    escopos: Vec<HashMap<String, InfoVar>>,
    funcs: HashMap<String, InfoFunc>,
    regs: HashMap<String, InfoReg>,
    libs: HashMap<String, String>,
    /// Linhas a emitir antes da instrução atual (chamadas com parâmetros por referência).
    pre: Vec<String>,
    /// Função em tradução: tipo de retorno e nomes Gandr dos parâmetros por referência.
    func_atual: Option<(Tipo, Vec<String>)>,
    /// O programa usa `aleatorio` (VisuAlg), então `leia` pode sortear valores.
    usa_aleatorio: bool,
    /// Profundidade de laços e de `escolha` (para saber o que `pare` interrompe).
    pilha_quebra: Vec<bool>,
}

impl Emissor {
    pub fn new(sabor: Sabor) -> Self {
        Emissor {
            s: Saida::new(),
            diags: Vec::new(),
            sabor,
            escopos: vec![HashMap::new()],
            funcs: HashMap::new(),
            regs: HashMap::new(),
            libs: HashMap::new(),
            pre: Vec::new(),
            func_atual: None,
            usa_aleatorio: false,
            pilha_quebra: Vec::new(),
        }
    }

    fn vg(&self) -> bool {
        self.sabor == Sabor::VisuAlg
    }

    fn chave(&self, n: &str) -> String {
        if self.sabor.sem_caixa() {
            crate::lexico::chave(n)
        } else {
            n.to_string()
        }
    }

    fn erro(
        &mut self,
        codigo: &'static str,
        msg: impl Into<String>,
        span: Span,
        rotulo: impl Into<String>,
    ) {
        self.diags
            .push(Diagnostico::erro(codigo, msg).em(span, rotulo));
    }

    fn nome_reg(&self, r: &str) -> String {
        self.regs
            .get(&self.chave(r))
            .map(|i| i.g.clone())
            .unwrap_or_else(|| nome_gandr(r))
    }

    fn tipo_g(&self, t: &Tipo) -> String {
        nome_tipo(t, &|r| self.nome_reg(r))
    }

    fn achar_var(&self, n: &str) -> Option<&InfoVar> {
        let k = self.chave(n);
        self.escopos.iter().rev().find_map(|m| m.get(&k))
    }

    fn achar_func(&self, n: &str) -> Option<&InfoFunc> {
        self.funcs.get(&self.chave(n))
    }

    /// Nome Gandr novo para uma variável, sem colidir com funções do programa.
    fn nome_para_var(&self, n: &str) -> String {
        let mut g = nome_gandr(n);
        while self.funcs.values().any(|f| f.g == g) || self.regs.values().any(|r| r.g == g) {
            g.push('_');
        }
        g
    }

    fn declarar(&mut self, n: &str, tipo: Tipo, bases: Vec<String>) -> String {
        let g = self.nome_para_var(n);
        let k = self.chave(n);
        if let Some(m) = self.escopos.last_mut() {
            m.insert(
                k,
                InfoVar {
                    g: g.clone(),
                    tipo,
                    bases,
                },
            );
        }
        g
    }

    fn abrir_escopo(&mut self) {
        self.escopos.push(HashMap::new());
    }

    fn fechar_escopo(&mut self) {
        self.escopos.pop();
    }

    // ------------------------------------------------------------------
    // Programa
    // ------------------------------------------------------------------

    pub fn programa(&mut self, p: &Programa) {
        self.usa_aleatorio = p_usa_aleatorio(p);
        for b in &p.bibliotecas {
            self.libs.insert(b.apelido.clone(), b.nome.clone());
        }
        // registros
        for r in &p.registros {
            let g = nome_gandr(&r.nome);
            let k = self.chave(&r.nome);
            self.regs.insert(
                k,
                InfoReg {
                    g,
                    campos: Vec::new(),
                },
            );
        }
        for r in &p.registros {
            let mut campos = Vec::new();
            for c in &r.campos {
                let bases = c.dims.iter().map(|d| self.base_dim(d)).collect();
                campos.push(InfoCampo {
                    chave: self.chave(&c.nome),
                    g: nome_gandr(&c.nome),
                    tipo: tipo_com_dims(&c.tipo, c.dims.len()),
                    bases,
                });
            }
            let k = self.chave(&r.nome);
            if let Some(info) = self.regs.get_mut(&k) {
                info.campos = campos;
            }
        }
        // funções (antes das variáveis, para que as variáveis não colidam com elas)
        for f in &p.funcoes {
            let mut g = nome_gandr(&f.nome);
            while self.regs.values().any(|r| r.g == g) {
                g.push('_');
            }
            let info = InfoFunc {
                g,
                params: f
                    .params
                    .iter()
                    .map(|p| InfoParam {
                        tipo: p.tipo.clone(),
                        por_ref: p.por_ref,
                    })
                    .collect(),
                retorno: f.retorno.clone(),
            };
            let k = self.chave(&f.nome);
            self.funcs.insert(k, info);
        }
        for r in &p.registros {
            self.registro(r);
        }
        for v in &p.globais {
            self.decl(v);
        }
        for f in &p.funcoes {
            self.funcao(f);
        }
        if !p.principal.is_empty() && !p.funcoes.is_empty() {
            self.s.linha("");
        }
        self.bloco_sem_escopo(&p.principal);
        if p.chamar_inicio {
            self.s.origem = p.linha_fim;
            match self.achar_func("inicio").map(|f| f.g.clone()) {
                Some(g) => {
                    self.s.linha("");
                    self.s.linha(format!("{g}()"));
                }
                None => self.erro(
                    "E1505",
                    "o programa não tem a função `inicio`",
                    Span::new(0, 0),
                    "o Portugol Studio começa pela função `inicio`",
                ),
            }
        }
    }

    fn registro(&mut self, r: &Registro) {
        self.s.origem = r.linha;
        let info = self.regs.get(&self.chave(&r.nome)).cloned();
        let Some(info) = info else { return };
        self.s.abrir(format!("registro {} {{", info.g));
        let n = info.campos.len();
        for (i, c) in info.campos.iter().enumerate() {
            let virgula = if i + 1 < n { "," } else { "" };
            let t = self.tipo_g(&c.tipo);
            self.s.linha(format!("{}: {t}{virgula}", c.g));
        }
        self.s.fechar("}");
        self.s.linha("");
    }

    /// Posição inicial de uma dimensão, em Gandr.
    fn base_dim(&mut self, d: &Dim) -> String {
        match &d.base {
            None => "0".into(),
            Some(b) => match b.inteiro_literal() {
                Some(n) => n.to_string(),
                None => {
                    let x = self.expr(b);
                    par(&x, P_ADD)
                }
            },
        }
    }

    /// Quantidade de elementos de uma dimensão, em Gandr.
    fn tamanho_dim(&mut self, d: &Dim) -> Option<String> {
        let t = d.tamanho.as_ref()?;
        match (&d.base, t.inteiro_literal()) {
            (None, _) => {
                let x = self.expr(t);
                Some(x.s)
            }
            (Some(b), Some(fim)) if b.inteiro_literal().is_some() => {
                let ini = b.inteiro_literal().unwrap_or(0);
                Some((fim - ini + 1).max(0).to_string())
            }
            (Some(b), _) => {
                let fim = self.expr(t);
                let ini = self.expr(b);
                Some(format!("{} - {} + 1", par(&fim, P_ADD), par(&ini, P_MUL)))
            }
        }
    }

    /// Valor inicial de um tipo.
    fn padrao(&mut self, t: &Tipo) -> String {
        match t {
            Tipo::Inteiro => "0".into(),
            Tipo::Real => "0.0".into(),
            Tipo::Texto => "\"\"".into(),
            Tipo::Caractere => "` `".into(),
            Tipo::Logico => "falso".into(),
            Tipo::Registro(r) => {
                let info = self.regs.get(&self.chave(r)).cloned();
                match info {
                    Some(info) => {
                        let mut partes = Vec::new();
                        for c in &info.campos {
                            let v = self.padrao(&c.tipo);
                            partes.push(format!("{}: {v}", c.g));
                        }
                        format!("{}({})", info.g, partes.join(", "))
                    }
                    None => "nulo".into(),
                }
            }
            Tipo::Vetor(..) => "[]".into(),
            _ => "nulo".into(),
        }
    }

    fn decl(&mut self, v: &DeclVar) {
        self.s.origem = v.linha;
        let tipo = tipo_com_dims(&v.tipo, v.dims.len());
        let bases: Vec<String> = v.dims.iter().map(|d| self.base_dim(d)).collect();
        // valor inicial
        let valor = match &v.valor {
            Some(x) => {
                if let ExprK::Lista(_) = x.k {
                    self.conferir_lista(x, &v.dims);
                    self.lista(x, &tipo)
                } else {
                    let ex = self.expr(x);
                    self.conv(ex, &tipo).s
                }
            }
            None => {
                if v.dims.is_empty() {
                    self.padrao(&tipo)
                } else {
                    let mut tamanhos = Vec::new();
                    for d in &v.dims {
                        match self.tamanho_dim(d) {
                            Some(t) => tamanhos.push(t),
                            None => {
                                self.erro(
                                    "E1504",
                                    "vetor sem tamanho",
                                    v.span,
                                    "informe o tamanho do vetor ou os seus valores",
                                );
                                tamanhos.push("0".into());
                            }
                        }
                    }
                    let mut s = self.padrao(&v.tipo);
                    for t in tamanhos.iter().rev() {
                        s = format!("vetor({t}, {s})");
                    }
                    s
                }
            }
        };
        let kw = if v.constante { "const" } else { "var" };
        let g = self.declarar(&v.nome, tipo.clone(), bases);
        let t = self.tipo_g(&tipo);
        self.s.linha(format!("{kw} {g}: {t} = {valor}"));
    }

    /// A lista de inicialização tem a quantidade de valores do tamanho declarado.
    fn conferir_lista(&mut self, x: &Expr, dims: &[Dim]) {
        let (Some(d), ExprK::Lista(itens)) = (dims.first(), &x.k) else {
            return;
        };
        if let Some(n) = d.tamanho.as_ref().and_then(|t| t.inteiro_literal()) {
            if n != itens.len() as i64 {
                self.erro(
                    "E1504",
                    format!(
                        "o vetor tem {n} posições, mas a lista tem {} valores",
                        itens.len()
                    ),
                    x.span,
                    "a quantidade de valores precisa ser igual ao tamanho",
                );
                return;
            }
        }
        for i in itens {
            self.conferir_lista(i, &dims[1..]);
        }
    }

    /// Lista de inicialização `{1, 2, 3}` como vetor Gandr.
    fn lista(&mut self, x: &Expr, tipo: &Tipo) -> String {
        match (&x.k, tipo) {
            (ExprK::Lista(itens), Tipo::Vetor(el, n)) => {
                let interno = if *n > 1 {
                    Tipo::Vetor(el.clone(), n - 1)
                } else {
                    (**el).clone()
                };
                let partes: Vec<String> = itens.iter().map(|i| self.lista(i, &interno)).collect();
                format!("[{}]", partes.join(", "))
            }
            (ExprK::Lista(itens), _) => {
                let partes: Vec<String> = itens
                    .iter()
                    .map(|i| self.lista(i, &Tipo::Desconhecido))
                    .collect();
                format!("[{}]", partes.join(", "))
            }
            _ => {
                let ex = self.expr(x);
                let ex = if *tipo == Tipo::Real && ex.t == Tipo::Inteiro {
                    if let Some(n) = x.inteiro_literal() {
                        return literal_real(&n.to_string());
                    }
                    ex
                } else {
                    ex
                };
                self.conv(ex, tipo).s
            }
        }
    }

    fn funcao(&mut self, f: &Funcao) {
        let info = match self.achar_func(&f.nome) {
            Some(i) => i.clone(),
            None => return,
        };
        self.s.origem = f.linha;
        self.s.linha("");
        self.abrir_escopo();
        let mut params = Vec::new();
        let mut refs = Vec::new();
        let mut tipos_ref = Vec::new();
        for p in &f.params {
            let g = self.declarar(&p.nome, p.tipo.clone(), vec!["0".into(); dims_de(&p.tipo)]);
            let t = self.tipo_g(&p.tipo);
            params.push(format!("{g}: {t}"));
            if p.por_ref {
                refs.push(g.clone());
                tipos_ref.push(t);
            }
        }
        // tipo de retorno
        let mut tipos_ret = Vec::new();
        if f.retorno != Tipo::Vazio {
            tipos_ret.push(self.tipo_g(&f.retorno));
        }
        tipos_ret.extend(tipos_ref);
        let ret = match tipos_ret.len() {
            0 => String::new(),
            1 => format!(": {}", tipos_ret[0]),
            _ => format!(": ({})", tipos_ret.join(", ")),
        };
        self.s
            .abrir(format!("função {}({}){ret} {{", info.g, params.join(", ")));
        self.func_atual = Some((f.retorno.clone(), refs.clone()));
        for l in &f.locais {
            self.decl(l);
        }
        self.bloco_sem_escopo(&f.corpo);
        let termina_com_retorno = matches!(
            f.corpo.last(),
            Some(Instr {
                k: InstrK::Retorne(_),
                ..
            })
        );
        if !termina_com_retorno && (f.retorno != Tipo::Vazio || !refs.is_empty()) {
            self.s.origem = f.linha_fim;
            let mut valores = Vec::new();
            if f.retorno != Tipo::Vazio {
                valores.push(self.padrao(&f.retorno));
            }
            valores.extend(refs.iter().cloned());
            self.s.linha(format!("retorna {}", tupla(&valores)));
        }
        self.func_atual = None;
        self.s.origem = f.linha_fim;
        self.s.fechar("}");
        self.fechar_escopo();
    }

    // ------------------------------------------------------------------
    // Instruções
    // ------------------------------------------------------------------

    fn bloco(&mut self, instrs: &[Instr]) {
        self.abrir_escopo();
        self.bloco_sem_escopo(instrs);
        self.fechar_escopo();
    }

    fn bloco_sem_escopo(&mut self, instrs: &[Instr]) {
        for i in instrs {
            self.instr(i);
        }
    }

    fn despejar_pre(&mut self) {
        for l in std::mem::take(&mut self.pre) {
            self.s.linha(l);
        }
    }

    fn instr(&mut self, i: &Instr) {
        self.s.origem = i.linha;
        match &i.k {
            InstrK::Decl(vs) => {
                for v in vs {
                    self.decl(v);
                }
            }
            InstrK::Atrib(alvo, valor) => {
                let t = self.tipo_alvo(alvo);
                let v = if let ExprK::Lista(_) = valor.k {
                    self.lista(valor, &t)
                } else {
                    let ex = self.expr(valor);
                    self.conv(ex, &t).s
                };
                let linha = self.atribuicao(alvo, v);
                self.despejar_pre();
                self.s.linha(linha);
            }
            InstrK::AtribOp(alvo, op, valor) => {
                let bin = Expr::novo(
                    ExprK::Binaria(*op, Box::new(alvo.clone()), Box::new(valor.clone())),
                    i.span,
                    i.linha,
                );
                self.instr(&Instr {
                    k: InstrK::Atrib(alvo.clone(), bin),
                    span: i.span,
                    linha: i.linha,
                });
            }
            InstrK::Incremento(alvo, d) => {
                let um = Expr::novo(ExprK::Inteiro(d.abs()), i.span, i.linha);
                let op = if *d >= 0 { Bin::Soma } else { Bin::Sub };
                self.instr(&Instr {
                    k: InstrK::AtribOp(alvo.clone(), op, um),
                    span: i.span,
                    linha: i.linha,
                });
            }
            InstrK::Escreva { args, quebra } => self.escreva(args, *quebra),
            InstrK::Leia(alvos) => {
                for a in alvos {
                    self.leia(a);
                }
            }
            InstrK::Se(c, entao, senao) => self.se(c, entao, senao.as_deref(), false),
            InstrK::Enquanto(c, corpo) => {
                let ce = self.condicao(c);
                if self.pre.is_empty() {
                    self.s.abrir(format!("enquanto {} {{", ce.s));
                    self.laco(corpo);
                    self.s.fechar("}");
                } else {
                    self.s.abrir("enquanto verdadeiro {");
                    self.despejar_pre();
                    self.s.linha(format!("se não {} {{ sustar }}", parn(&ce)));
                    self.laco(corpo);
                    self.s.fechar("}");
                }
            }
            InstrK::FacaEnquanto(corpo, c) | InstrK::RepitaAte(corpo, c) => {
                let ate = matches!(i.k, InstrK::RepitaAte(..));
                // Laço com teste no fim: o corpo e o teste ficam no mesmo bloco.
                self.s.abrir("enquanto verdadeiro {");
                self.pilha_quebra.push(true);
                self.abrir_escopo();
                self.bloco_sem_escopo(corpo);
                self.s.origem = c.linha;
                let ce = self.condicao(c);
                self.despejar_pre();
                if ate {
                    self.s.linha(format!("se {} {{ sustar }}", ce.s));
                } else {
                    self.s.linha(format!("se não {} {{ sustar }}", parn(&ce)));
                }
                self.fechar_escopo();
                self.pilha_quebra.pop();
                self.s.fechar("}");
            }
            InstrK::ParaVg {
                var,
                inicio,
                fim,
                passo,
                corpo,
            } => self.para_vg(var, inicio, fim, passo.as_ref(), corpo, i),
            InstrK::ParaC {
                inicio,
                condicao,
                passo,
                corpo,
            } => self.para_c(
                inicio.as_deref(),
                condicao.as_ref(),
                passo.as_deref(),
                corpo,
            ),
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => self.escolha(valor, casos, padrao.as_deref()),
            InstrK::Interrompa => {
                if self.pilha_quebra.last() == Some(&false) {
                    // `pare` dentro de um caso, no meio do corpo
                    self.erro(
                        "E1506",
                        "`pare` no meio de um caso não é suportado",
                        i.span,
                        "use `pare` só no fim do caso",
                    );
                }
                self.s.linha("sustar");
            }
            InstrK::Retorne(v) => {
                let ctx = self.func_atual.clone();
                match ctx {
                    Some((tipo, refs)) => {
                        let mut valores = Vec::new();
                        if let Some(v) = v {
                            let ex = self.expr(v);
                            valores.push(self.conv(ex, &tipo).s);
                        } else if tipo != Tipo::Vazio {
                            valores.push(self.padrao(&tipo));
                        }
                        valores.extend(refs);
                        self.despejar_pre();
                        if valores.is_empty() {
                            self.s.linha("retorna");
                        } else {
                            self.s.linha(format!("retorna {}", tupla(&valores)));
                        }
                    }
                    None => {
                        self.erro(
                            "E1504",
                            "`retorne` fora de uma função",
                            i.span,
                            "só funções e procedimentos podem retornar",
                        );
                    }
                }
            }
            InstrK::Expressao(x) => {
                let ex = self.expr_instrucao(x);
                self.despejar_pre();
                if !ex.is_empty() {
                    self.s.linha(ex);
                }
            }
            InstrK::Limpa => self.s.linha("// limpar a tela (sem efeito no Gandr)"),
            InstrK::Aleatorio(a) => {
                self.s.usar("_g_vg_aleatorio");
                match a {
                    None => self.s.linha("_g_aleatorio = falso"),
                    Some(None) => self.s.linha("_g_vg_aleatorio_faixa(0, 100)"),
                    Some(Some((x, y))) => {
                        let a = self.expr(x);
                        let b = self.expr(y);
                        let a = self.conv(a, &Tipo::Inteiro);
                        let b = self.conv(b, &Tipo::Inteiro);
                        self.s
                            .linha(format!("_g_vg_aleatorio_faixa({}, {})", a.s, b.s));
                    }
                }
            }
            InstrK::Ignorado(c) => {
                self.s.linha(format!("// {c} (sem efeito no Gandr)"));
            }
        }
    }

    /// Corpo de laço: `pare`/`interrompa` sai do laço.
    fn laco(&mut self, corpo: &[Instr]) {
        self.pilha_quebra.push(true);
        self.bloco(corpo);
        self.pilha_quebra.pop();
    }

    fn condicao(&mut self, c: &Expr) -> E {
        let ex = self.expr(c);
        if ex.t != Tipo::Logico && ex.t != Tipo::Desconhecido {
            self.erro(
                "E1504",
                "a condição precisa ser um valor lógico",
                c.span,
                "esta expressão não é verdadeira nem falsa",
            );
        }
        ex
    }

    fn se(&mut self, c: &Expr, entao: &[Instr], senao: Option<&[Instr]>, encadeado: bool) {
        let ce = self.condicao(c);
        let tem_pre = !self.pre.is_empty();
        if encadeado && tem_pre {
            // não dá para encadear: abre um `senão` com bloco
            self.s.abrir("} senão {");
            self.despejar_pre();
            self.s.abrir(format!("se {} {{", ce.s));
            self.bloco(entao);
            self.senao(senao);
            self.s.fechar("}");
            self.s.recuar();
            return;
        }
        self.despejar_pre();
        if encadeado {
            self.s.recuar();
            self.s.abrir(format!("}} senão se {} {{", ce.s));
        } else {
            self.s.abrir(format!("se {} {{", ce.s));
        }
        self.bloco(entao);
        self.senao(senao);
        if !encadeado {
            self.s.fechar("}");
        }
    }

    fn senao(&mut self, senao: Option<&[Instr]>) {
        if let Some(b) = senao {
            if let [Instr {
                k: InstrK::Se(c2, e2, s2),
                linha,
                ..
            }] = b
            {
                self.s.origem = *linha;
                self.se(c2, e2, s2.as_deref(), true);
            } else {
                self.s.recuar();
                self.s.abrir("} senão {");
                self.bloco(b);
            }
        }
    }

    fn para_vg(
        &mut self,
        var: &Expr,
        inicio: &Expr,
        fim: &Expr,
        passo: Option<&Expr>,
        corpo: &[Instr],
        i: &Instr,
    ) {
        let tv = self.tipo_alvo(var);
        let ini = self.expr(inicio);
        let ini = self.conv(ini, &tv).s;
        let atr = self.atribuicao(var, ini);
        self.despejar_pre();
        self.s.linha(atr);
        let fim_e = self.expr(fim);
        let fim_s = if fim.inteiro_literal().is_some() || matches!(fim.k, ExprK::Real(_)) {
            fim_e.s.clone()
        } else {
            let t = self.s.temporaria("fim");
            self.despejar_pre();
            self.s.linha(format!("var {t} = {}", fim_e.s));
            t
        };
        let (passo_s, sinal) = match passo {
            None => ("1".to_string(), Some(true)),
            Some(p) => match p.inteiro_literal() {
                Some(n) => (n.to_string(), Some(n >= 0)),
                None => {
                    let pe = self.expr(p);
                    let t = self.s.temporaria("passo");
                    self.despejar_pre();
                    self.s.linha(format!("var {t} = {}", pe.s));
                    (t, None)
                }
            },
        };
        let lv = self.lvalor(var);
        let cond = match sinal {
            Some(true) => format!("{lv} <= {fim_s}"),
            Some(false) => format!("{lv} >= {fim_s}"),
            None => {
                format!("({passo_s} >= 0 e {lv} <= {fim_s}) ou ({passo_s} < 0 e {lv} >= {fim_s})")
            }
        };
        self.s.abrir(format!("enquanto {cond} {{"));
        self.laco(corpo);
        self.s.origem = i.linha;
        let inc = if let Some(positivo) = passo_s.strip_prefix('-') {
            format!("{lv} -= {positivo}")
        } else {
            format!("{lv} += {passo_s}")
        };
        self.s.linha(inc);
        self.s.fechar("}");
    }

    fn para_c(
        &mut self,
        inicio: Option<&Instr>,
        condicao: Option<&Expr>,
        passo: Option<&Instr>,
        corpo: &[Instr],
    ) {
        // `para (inicio; condição; passo)` vira um laço `enquanto` dentro de
        // um bloco próprio, para que a variável do laço fique local a ele.
        self.abrir_escopo();
        self.s.abrir("se verdadeiro {");
        if let Some(i) = inicio {
            self.instr(i);
        }
        let ce = match condicao {
            Some(c) => self.condicao(c).s,
            None => "verdadeiro".into(),
        };
        if self.pre.is_empty() {
            self.s.abrir(format!("enquanto {ce} {{"));
        } else {
            self.s.abrir("enquanto verdadeiro {");
            self.despejar_pre();
            self.s.linha(format!("se não ({ce}) {{ sustar }}"));
        }
        self.laco(corpo);
        if let Some(p) = passo {
            self.instr(p);
        }
        self.s.fechar("}");
        self.s.fechar("}");
        self.fechar_escopo();
    }

    fn escolha(&mut self, valor: &Expr, casos: &[Caso], padrao: Option<&[Instr]>) {
        let v = self.expr(valor);
        self.despejar_pre();
        let tv = v.t.clone();
        // Portugol Studio: casos sem `pare` continuam no seguinte.
        let mut grupos: Vec<(Vec<String>, Vec<Instr>, u32)> = Vec::new();
        let mut pendentes: Vec<String> = Vec::new();
        let mut corpo_padrao: Option<Vec<Instr>> = padrao.map(|p| p.to_vec());
        let n = casos.len();
        for (idx, c) in casos.iter().enumerate() {
            let mut valores = std::mem::take(&mut pendentes);
            for vc in &c.valores {
                match vc {
                    ValorCaso::Um(x) => {
                        let ex = self.expr(x);
                        let ex = if tv == Tipo::Texto && ex.t == Tipo::Caractere {
                            self.conv(ex, &Tipo::Texto)
                        } else {
                            ex
                        };
                        valores.push(ex.s);
                    }
                    ValorCaso::Faixa(a, b) => match (a.inteiro_literal(), b.inteiro_literal()) {
                        (Some(x), Some(y)) if y >= x && y - x <= 200 => {
                            for k in x..=y {
                                valores.push(k.to_string());
                            }
                        }
                        _ => self.erro(
                            "E1506",
                            "faixa de valores em `caso` não é suportada",
                            a.span,
                            "use valores separados por vírgula",
                        ),
                    },
                }
            }
            if c.corpo.is_empty() && self.sabor == Sabor::Portugol && idx + 1 < n {
                pendentes = valores;
                continue;
            }
            let mut corpo = c.corpo.clone();
            let terminou = matches!(
                corpo.last(),
                Some(Instr {
                    k: InstrK::Interrompa,
                    ..
                })
            );
            if terminou {
                corpo.pop();
            } else if self.sabor == Sabor::Portugol {
                // cai no caso seguinte
                let mut j = idx + 1;
                loop {
                    if j < n {
                        let prox = &casos[j].corpo;
                        let fim = matches!(
                            prox.last(),
                            Some(Instr {
                                k: InstrK::Interrompa,
                                ..
                            })
                        );
                        corpo.extend(prox.iter().cloned());
                        if fim {
                            corpo.pop();
                            break;
                        }
                        j += 1;
                    } else {
                        if let Some(p) = &corpo_padrao {
                            corpo.extend(p.iter().cloned());
                            if matches!(
                                corpo.last(),
                                Some(Instr {
                                    k: InstrK::Interrompa,
                                    ..
                                })
                            ) {
                                corpo.pop();
                            }
                        }
                        break;
                    }
                }
            }
            grupos.push((valores, corpo, c.linha));
        }
        if !pendentes.is_empty() {
            grupos.push((pendentes, Vec::new(), valor.linha));
        }
        if let Some(p) = &mut corpo_padrao {
            if matches!(
                p.last(),
                Some(Instr {
                    k: InstrK::Interrompa,
                    ..
                })
            ) {
                p.pop();
            }
        }
        // valores repetidos em casos diferentes: o primeiro vence
        let mut vistos: Vec<String> = Vec::new();
        for g in grupos.iter_mut() {
            g.0.retain(|x| {
                if vistos.contains(x) {
                    false
                } else {
                    vistos.push(x.clone());
                    true
                }
            });
        }
        self.s.abrir(format!("escolha {} {{", v.s));
        for (valores, corpo, linha) in &grupos {
            if valores.is_empty() {
                continue;
            }
            self.s.origem = *linha;
            self.s.abrir(format!("caso {}:", valores.join(", ")));
            self.pilha_quebra.push(false);
            self.bloco(corpo);
            self.pilha_quebra.pop();
            self.s.recuar();
        }
        if let Some(p) = &corpo_padrao {
            self.s.abrir("padrão:");
            self.pilha_quebra.push(false);
            self.bloco(p);
            self.pilha_quebra.pop();
            self.s.recuar();
        }
        self.s.linha("}");
    }

    fn escreva(&mut self, args: &[ArgEscreva], quebra: bool) {
        let mut partes = Vec::new();
        for a in args {
            let ex = self.expr(&a.valor);
            let p = match (&a.largura, &a.casas) {
                (None, None) => {
                    if self.sabor.real_curto() && ex.t == Tipo::Real {
                        self.s.usar("_g_texto_real");
                        format!("_g_texto_real({})", ex.s)
                    } else {
                        ex.s
                    }
                }
                (Some(l), None) => {
                    let le = self.expr(l);
                    let t = self.como_texto(ex);
                    self.s.usar("_g_alinhar");
                    format!("_g_alinhar({}, {})", t.s, le.s)
                }
                (l, Some(c)) => {
                    let ce = self.expr(c);
                    let ls = match l {
                        Some(l) => self.expr(l).s,
                        None => "0".into(),
                    };
                    if ex.t.eh_numero() && self.sabor == Sabor::Birl {
                        // o printf do C escreve o ponto decimal
                        self.s.usar("_g_c_formatar");
                        format!("_g_c_formatar({}, {ls}, {})", ex.s, ce.s)
                    } else if ex.t.eh_numero() {
                        self.s.usar("_g_vg_formatar");
                        format!("_g_vg_formatar({}, {ls}, {})", ex.s, ce.s)
                    } else {
                        let t = self.como_texto(ex);
                        self.s.usar("_g_alinhar");
                        format!("_g_alinhar({}, {ls})", t.s)
                    }
                }
            };
            partes.push(p);
        }
        self.despejar_pre();
        // `escreva("...\n")` sem quebra vira `escreva("...")` com a quebra do Gandr
        let mut quebra = quebra;
        if !quebra {
            if let Some(sem) = partes.last().and_then(|u| sem_quebra_final(u)) {
                quebra = true;
                partes.pop();
                if sem != "\"\"" || partes.is_empty() {
                    partes.push(sem);
                }
                if partes.len() == 1 && partes[0] == "\"\"" {
                    partes.clear();
                }
            }
        }
        let mut linha = partes.join(", ");
        if partes.len() > 1 {
            linha.push_str(", separador: \"\"");
        }
        if !quebra {
            if partes.is_empty() {
                return;
            }
            linha.push_str(", fim: \"\"");
        }
        self.s.linha(format!("escreva({linha})"));
    }

    fn leia(&mut self, alvo: &Expr) {
        if !alvo.eh_alvo() {
            self.erro(
                "E1509",
                "`leia` precisa de uma variável",
                alvo.span,
                "não dá para guardar o valor lido aqui",
            );
            return;
        }
        let t = self.tipo_alvo(alvo);
        let leitura = match (&t, self.usa_aleatorio) {
            (Tipo::Inteiro, false) => "leia.inteiro()".to_string(),
            (Tipo::Real, false) => "leia.real()".to_string(),
            (Tipo::Texto, false) => "leia()".to_string(),
            (Tipo::Caractere, _) => self.s.usar("_g_ler_caractere").to_string() + "()",
            (Tipo::Logico, false) => self.s.usar("_g_ler_logico").to_string() + "()",
            (Tipo::Inteiro, true) => self.s.usar("_g_vg_leia_inteiro").to_string() + "()",
            (Tipo::Real, true) => self.s.usar("_g_vg_leia_real").to_string() + "()",
            (Tipo::Texto, true) => self.s.usar("_g_vg_leia_texto").to_string() + "()",
            (Tipo::Logico, true) => self.s.usar("_g_vg_leia_logico").to_string() + "()",
            _ => {
                self.erro(
                    "E1509",
                    "`leia` só lê valores simples",
                    alvo.span,
                    "leia um elemento de cada vez",
                );
                return;
            }
        };
        let linha = self.atribuicao(alvo, leitura);
        self.despejar_pre();
        self.s.linha(linha);
    }

    /// Linha de atribuição. Campos de registro são trocados com `.com(...)`.
    fn atribuicao(&mut self, alvo: &Expr, valor: String) -> String {
        if let ExprK::Campo(base, campo) = &alvo.k {
            if let Tipo::Registro(r) = self.expr_tipo(base) {
                let g = self.campo_g(&r, campo);
                let b = self.lvalor(base);
                return self.atribuicao(base, format!("{b}.com({g}: {valor})"));
            }
        }
        if let ExprK::Nome(n) = &alvo.k {
            if self.achar_var(n).is_none() {
                self.erro(
                    "E1507",
                    format!("a variável `{n}` não foi declarada"),
                    alvo.span,
                    "declare a variável antes de usar",
                );
            }
        }
        let lv = self.lvalor(alvo);
        format!("{lv} = {valor}")
    }

    fn lvalor(&mut self, alvo: &Expr) -> String {
        self.expr(alvo).s
    }

    fn campo_g(&self, r: &str, campo: &str) -> String {
        let k = self.chave(campo);
        self.regs
            .get(&self.chave(r))
            .and_then(|info| info.campos.iter().find(|c| c.chave == k))
            .map(|c| c.g.clone())
            .unwrap_or_else(|| nome_gandr(campo))
    }

    fn tipo_alvo(&mut self, alvo: &Expr) -> Tipo {
        self.expr_tipo(alvo)
    }

    /// Tipo de uma expressão, sem emitir nada nem registrar erros.
    fn expr_tipo(&mut self, x: &Expr) -> Tipo {
        let diags = self.diags.len();
        let pre = self.pre.len();
        let t = self.expr(x).t;
        self.diags.truncate(diags);
        self.pre.truncate(pre);
        t
    }

    /// Chamada usada como instrução.
    fn expr_instrucao(&mut self, x: &Expr) -> String {
        if let ExprK::Chamada(n, args) = &x.k {
            if let Some(f) = self.achar_func(n).cloned() {
                if f.refs() > 0 {
                    self.chamada_ref(&f, args, x.span);
                    return String::new();
                }
            }
        }
        if let ExprK::Nome(n) = &x.k {
            if self.achar_var(n).is_none() {
                if let Some(f) = self.achar_func(n).cloned() {
                    if f.refs() > 0 {
                        self.chamada_ref(&f, &[], x.span);
                        return String::new();
                    }
                }
            }
        }
        self.expr(x).s
    }

    /// Chamada de função com parâmetros por referência: o resultado vai para
    /// uma temporária e os argumentos recebem os valores devolvidos.
    fn chamada_ref(&mut self, f: &InfoFunc, args: &[Expr], span: Span) -> E {
        let mut partes = Vec::new();
        let mut alvos = Vec::new();
        for (i, a) in args.iter().enumerate() {
            let p = f.params.get(i).cloned();
            let ex = self.expr(a);
            match p {
                Some(p) => {
                    if p.por_ref {
                        if a.eh_alvo() {
                            alvos.push(Some(a.clone()));
                        } else {
                            alvos.push(None);
                        }
                    }
                    partes.push(self.conv(ex, &p.tipo).s);
                }
                None => partes.push(ex.s),
            }
        }
        if args.len() != f.params.len() {
            self.erro(
                "E1504",
                format!(
                    "a chamada passa {} argumento(s), mas a função espera {}",
                    args.len(),
                    f.params.len()
                ),
                span,
                "número de argumentos diferente",
            );
        }
        let t = self.s.temporaria("r");
        self.pre
            .push(format!("var {t} = {}({})", f.g, partes.join(", ")));
        let com_valor = f.retorno != Tipo::Vazio;
        let total = f.refs() + usize::from(com_valor);
        for (idx, a) in (usize::from(com_valor)..).zip(alvos) {
            if let Some(a) = a {
                let v = if total == 1 {
                    t.clone()
                } else {
                    format!("{t}.{idx}")
                };
                let linha = self.atribuicao(&a, v);
                self.pre.push(linha);
            }
        }
        if com_valor {
            let v = if total == 1 { t } else { format!("{t}.0") };
            atomo(v, f.retorno.clone())
        } else {
            atomo("nulo", Tipo::Vazio)
        }
    }

    // ------------------------------------------------------------------
    // Expressões
    // ------------------------------------------------------------------

    pub fn conv(&mut self, x: E, para: &Tipo) -> E {
        match (&x.t, para) {
            (Tipo::Real, Tipo::Inteiro) => atomo(format!("inteiro({})", x.s), Tipo::Inteiro),
            (Tipo::Caractere, Tipo::Texto) => atomo(format!("texto({})", x.s), Tipo::Texto),
            (Tipo::Texto, Tipo::Caractere) => {
                self.s.usar("_g_ps_cadeia_para_caracter");
                atomo(
                    format!("_g_ps_cadeia_para_caracter({})", x.s),
                    Tipo::Caractere,
                )
            }
            (Tipo::Inteiro, Tipo::Caractere) => {
                atomo(format!("caractere({})", x.s), Tipo::Caractere)
            }
            (Tipo::Caractere, Tipo::Inteiro) => {
                atomo(format!("{}.código()", par(&x, P_ATOM)), Tipo::Inteiro)
            }
            _ => x,
        }
    }

    /// Converte para texto (concatenação).
    fn como_texto(&mut self, x: E) -> E {
        match x.t {
            Tipo::Texto => x,
            Tipo::Real if self.sabor.real_curto() => {
                self.s.usar("_g_texto_real");
                atomo(format!("_g_texto_real({})", x.s), Tipo::Texto)
            }
            _ => atomo(format!("texto({})", x.s), Tipo::Texto),
        }
    }

    pub fn expr(&mut self, x: &Expr) -> E {
        match &x.k {
            ExprK::Inteiro(n) => {
                if *n < 0 {
                    e(n.to_string(), Tipo::Inteiro, P_UN)
                } else {
                    atomo(n.to_string(), Tipo::Inteiro)
                }
            }
            ExprK::Real(s) => atomo(literal_real(s), Tipo::Real),
            ExprK::Texto(s) => atomo(literal_texto(s), Tipo::Texto),
            ExprK::Caractere(c) => atomo(literal_caractere(*c), Tipo::Caractere),
            ExprK::Logico(b) => atomo(if *b { "verdadeiro" } else { "falso" }, Tipo::Logico),
            ExprK::Nome(n) => self.nome(n, x.span),
            ExprK::Indice(base, idx) => self.indice(base, idx, x.span),
            ExprK::Campo(base, campo) => {
                let b = self.expr(base);
                match &b.t {
                    Tipo::Registro(r) => {
                        let r = r.clone();
                        let k = self.chave(campo);
                        let info = self
                            .regs
                            .get(&self.chave(&r))
                            .and_then(|i| i.campos.iter().find(|c| c.chave == k))
                            .cloned();
                        match info {
                            Some(c) => atomo(format!("{}.{}", par(&b, P_ATOM), c.g), c.tipo),
                            None => {
                                self.erro(
                                    "E1507",
                                    format!("o registro não tem o campo `{campo}`"),
                                    x.span,
                                    "campo desconhecido",
                                );
                                atomo(
                                    format!("{}.{}", par(&b, P_ATOM), nome_gandr(campo)),
                                    Tipo::Desconhecido,
                                )
                            }
                        }
                    }
                    _ => atomo(
                        format!("{}.{}", par(&b, P_ATOM), nome_gandr(campo)),
                        Tipo::Desconhecido,
                    ),
                }
            }
            ExprK::Chamada(n, args) => self.chamada(n, args, x.span),
            ExprK::Biblioteca(lib, membro, args) => {
                crate::bibliotecas::portugol(self, lib, membro, args.as_deref(), x.span)
            }
            ExprK::Binaria(op, a, b) => self.binaria(*op, a, b),
            ExprK::Unaria(op, a) => {
                let ea = self.expr(a);
                match op {
                    Un::Neg => {
                        if let Some(n) = a.inteiro_literal() {
                            return e((-n).to_string(), Tipo::Inteiro, P_UN);
                        }
                        e(format!("-{}", par(&ea, P_UN)), ea.t, P_UN)
                    }
                    Un::Mais => ea,
                    Un::Nao => e(format!("não {}", par(&ea, P_CMP)), Tipo::Logico, P_NAO),
                    Un::BitNao => e(format!("~{}", par(&ea, P_UN)), Tipo::Inteiro, P_UN),
                }
            }
            ExprK::Lista(_) => {
                let s = self.lista(x, &Tipo::Desconhecido);
                atomo(s, Tipo::Desconhecido)
            }
        }
    }

    fn nome(&mut self, n: &str, span: Span) -> E {
        if let Some(v) = self.achar_var(n) {
            return atomo(v.g.clone(), v.tipo.clone());
        }
        // VisuAlg: função sem parênteses é chamada
        if self.achar_func(n).is_some() || (self.vg() && crate::bibliotecas::eh_visualg(n)) {
            return self.chamada(n, &[], span);
        }
        self.erro(
            "E1507",
            format!("a variável `{n}` não foi declarada"),
            span,
            "declare a variável antes de usar",
        );
        atomo(nome_gandr(n), Tipo::Desconhecido)
    }

    fn indice(&mut self, base: &Expr, idx: &[Expr], span: Span) -> E {
        // junta índices encadeados: m[i][j]
        let mut cadeia: Vec<&Expr> = idx.iter().collect();
        let mut raiz = base;
        while let ExprK::Indice(b2, i2) = &raiz.k {
            let mut novos: Vec<&Expr> = i2.iter().collect();
            novos.extend(cadeia);
            cadeia = novos;
            raiz = b2;
        }
        let bases: Vec<String> = match &raiz.k {
            ExprK::Nome(n) => self
                .achar_var(n)
                .map(|v| v.bases.clone())
                .unwrap_or_default(),
            ExprK::Campo(b, c) => {
                let tb = self.expr_tipo(b);
                match tb {
                    Tipo::Registro(r) => {
                        let k = self.chave(c);
                        self.regs
                            .get(&self.chave(&r))
                            .and_then(|i| i.campos.iter().find(|x| x.chave == k))
                            .map(|x| x.bases.clone())
                            .unwrap_or_default()
                    }
                    _ => Vec::new(),
                }
            }
            _ => Vec::new(),
        };
        let r = self.expr(raiz);
        let mut s = par(&r, P_ATOM);
        let mut t = r.t.clone();
        for (k, i) in cadeia.iter().enumerate() {
            let ie = self.expr(i);
            let ie = self.conv(ie, &Tipo::Inteiro);
            let base = bases.get(k).cloned().unwrap_or_else(|| "0".into());
            let is = if base == "0" {
                ie.s
            } else if let (Some(n), Ok(b)) = (i.inteiro_literal(), base.parse::<i64>()) {
                (n - b).to_string()
            } else if let Some(b) = base.strip_prefix('-') {
                format!("{} + {b}", par(&ie, P_ADD))
            } else {
                format!("{} - {base}", par(&ie, P_ADD))
            };
            s = format!("{s}[{is}]");
            t = match t {
                Tipo::Vetor(el, n) => {
                    if n > 1 {
                        Tipo::Vetor(el, n - 1)
                    } else {
                        *el
                    }
                }
                Tipo::Texto => Tipo::Caractere,
                Tipo::Desconhecido => Tipo::Desconhecido,
                _ => {
                    self.erro(
                        "E1504",
                        "esta variável não é um vetor",
                        span,
                        "só vetores e matrizes têm índices",
                    );
                    Tipo::Desconhecido
                }
            };
        }
        atomo(s, t)
    }

    pub fn args_tipados(&mut self, args: &[Expr], tipos: &[Tipo]) -> Vec<E> {
        args.iter()
            .enumerate()
            .map(|(i, a)| {
                let ex = self.expr(a);
                match tipos.get(i) {
                    Some(t) => self.conv(ex, t),
                    None => ex,
                }
            })
            .collect()
    }

    fn chamada(&mut self, n: &str, args: &[Expr], span: Span) -> E {
        if let Some(f) = self.achar_func(n).cloned() {
            if f.refs() > 0 {
                return self.chamada_ref(&f, args, span);
            }
            if args.len() != f.params.len() {
                self.erro(
                    "E1504",
                    format!(
                        "a chamada passa {} argumento(s), mas `{n}` espera {}",
                        args.len(),
                        f.params.len()
                    ),
                    span,
                    "número de argumentos diferente",
                );
            }
            let tipos: Vec<Tipo> = f.params.iter().map(|p| p.tipo.clone()).collect();
            let partes: Vec<String> = self
                .args_tipados(args, &tipos)
                .into_iter()
                .map(|x| x.s)
                .collect();
            return atomo(format!("{}({})", f.g, partes.join(", ")), f.retorno);
        }
        if self.vg() {
            if let Some(r) = crate::bibliotecas::visualg(self, n, args, span) {
                return r;
            }
        }
        if self.sabor == Sabor::Portugol {
            if let Some(r) = crate::bibliotecas::portugol_global(self, n, args) {
                return r;
            }
        }
        if matches!(
            self.sabor,
            Sabor::Calango | Sabor::Mapler | Sabor::Ipt | Sabor::Birl
        ) {
            let k = self.chave(n);
            if let Some(r) = crate::biblioteca_classica::chamada(self, &k, args, span) {
                return r;
            }
        }
        self.erro(
            "E1507",
            format!("a função `{n}` não existe"),
            span,
            "função desconhecida",
        );
        let partes: Vec<String> = args.iter().map(|a| self.expr(a).s).collect();
        atomo(
            format!("{}({})", nome_gandr(n), partes.join(", ")),
            Tipo::Desconhecido,
        )
    }

    fn binaria(&mut self, op: Bin, a: &Expr, b: &Expr) -> E {
        let ea = self.expr(a);
        let eb = self.expr(b);
        let num = |x: &Tipo, y: &Tipo| {
            if *x == Tipo::Real || *y == Tipo::Real {
                Tipo::Real
            } else if *x == Tipo::Desconhecido || *y == Tipo::Desconhecido {
                Tipo::Desconhecido
            } else {
                Tipo::Inteiro
            }
        };
        match op {
            Bin::Soma => {
                if ea.t.eh_textual() || eb.t.eh_textual() {
                    let ta = self.como_texto(ea);
                    let tb = self.como_texto(eb);
                    return e(
                        format!("{} + {}", par(&ta, P_ADD), par(&tb, P_ADD + 1)),
                        Tipo::Texto,
                        P_ADD,
                    );
                }
                let t = num(&ea.t, &eb.t);
                e(
                    format!("{} + {}", par(&ea, P_ADD), par(&eb, P_ADD + 1)),
                    t,
                    P_ADD,
                )
            }
            Bin::Sub => {
                let t = num(&ea.t, &eb.t);
                e(
                    format!("{} - {}", par(&ea, P_ADD), par(&eb, P_ADD + 1)),
                    t,
                    P_ADD,
                )
            }
            Bin::Mul => {
                let t = num(&ea.t, &eb.t);
                e(
                    format!("{} * {}", par(&ea, P_MUL), par(&eb, P_MUL + 1)),
                    t,
                    P_MUL,
                )
            }
            Bin::Div => {
                if self.sabor.divisao_inteira() && ea.t == Tipo::Inteiro && eb.t == Tipo::Inteiro {
                    return e(
                        format!("{} / {}", par(&ea, P_MUL), par(&eb, P_MUL + 1)),
                        Tipo::Inteiro,
                        P_MUL,
                    );
                }
                // no Gandr, como em C# e Java, `/` entre inteiros é a divisão
                // inteira; a divisão do dialeto dá real, então um lado vira real
                let ea = if ea.t != Tipo::Real && eb.t != Tipo::Real {
                    como_real(ea)
                } else {
                    ea
                };
                e(
                    format!("{} / {}", par(&ea, P_MUL), par(&eb, P_MUL + 1)),
                    Tipo::Real,
                    P_MUL,
                )
            }
            Bin::DivInt => {
                let ea = self.conv(ea, &Tipo::Inteiro);
                let eb = self.conv(eb, &Tipo::Inteiro);
                e(
                    format!("{} / {}", par(&ea, P_MUL), par(&eb, P_MUL + 1)),
                    Tipo::Inteiro,
                    P_MUL,
                )
            }
            Bin::Resto => {
                let t = num(&ea.t, &eb.t);
                e(
                    format!("{} % {}", par(&ea, P_MUL), par(&eb, P_MUL + 1)),
                    t,
                    P_MUL,
                )
            }
            Bin::Pot => {
                let t = num(&ea.t, &eb.t);
                e(
                    format!("{} ** {}", par(&ea, P_POT + 1), par(&eb, P_UN)),
                    t,
                    P_POT,
                )
            }
            Bin::Igual | Bin::Dif | Bin::Menor | Bin::MenorIg | Bin::Maior | Bin::MaiorIg => {
                let (ea, eb) = if ea.t == Tipo::Caractere && eb.t == Tipo::Texto {
                    (self.conv(ea, &Tipo::Texto), eb)
                } else if ea.t == Tipo::Texto && eb.t == Tipo::Caractere {
                    let eb = self.conv(eb, &Tipo::Texto);
                    (ea, eb)
                } else {
                    (ea, eb)
                };
                let s = match op {
                    Bin::Igual => "==",
                    Bin::Dif => "!=",
                    Bin::Menor => "<",
                    Bin::MenorIg => "<=",
                    Bin::Maior => ">",
                    _ => ">=",
                };
                e(
                    format!("{} {s} {}", par(&ea, P_CMP + 1), par(&eb, P_CMP + 1)),
                    Tipo::Logico,
                    P_CMP,
                )
            }
            Bin::E => e(
                format!("{} e {}", par(&ea, P_E), par(&eb, P_E + 1)),
                Tipo::Logico,
                P_E,
            ),
            Bin::Ou => e(
                format!("{} ou {}", par(&ea, P_OU), par(&eb, P_OU + 1)),
                Tipo::Logico,
                P_OU,
            ),
            Bin::Xou => e(
                format!("{} != {}", par(&ea, P_CMP + 1), par(&eb, P_CMP + 1)),
                Tipo::Logico,
                P_CMP,
            ),
            Bin::BitE | Bin::BitOu | Bin::BitXou | Bin::Shl | Bin::Shr => {
                let (s, p) = match op {
                    Bin::BitE => ("&", P_BE),
                    Bin::BitOu => ("|", P_BOU),
                    Bin::BitXou => ("^", P_BXOU),
                    Bin::Shl => ("<<", P_DESL),
                    _ => (">>", P_DESL),
                };
                e(
                    format!("{} {s} {}", par(&ea, p), par(&eb, p + 1)),
                    Tipo::Inteiro,
                    p,
                )
            }
        }
    }

    /// Acesso para os módulos de bibliotecas.
    pub fn usar(&mut self, nome: &'static str) -> &'static str {
        self.s.usar(nome)
    }

    pub fn importar(&mut self, m: &'static str) {
        self.s.importar(m)
    }

    pub fn erro_pub(
        &mut self,
        codigo: &'static str,
        msg: impl Into<String>,
        span: Span,
        rotulo: &str,
    ) {
        self.erro(codigo, msg, span, rotulo);
    }

    pub fn usa_poo(p: &Programa) -> bool {
        !p.registros.is_empty()
    }
}

fn parn(x: &E) -> String {
    par(x, P_CMP)
}

fn tupla(valores: &[String]) -> String {
    if valores.len() == 1 {
        valores[0].clone()
    } else {
        format!("({})", valores.join(", "))
    }
}

pub fn tipo_com_dims(t: &Tipo, n: usize) -> Tipo {
    if n == 0 {
        t.clone()
    } else {
        match t {
            Tipo::Vetor(el, m) => Tipo::Vetor(el.clone(), m + n),
            _ => Tipo::Vetor(Box::new(t.clone()), n),
        }
    }
}

fn dims_de(t: &Tipo) -> usize {
    match t {
        Tipo::Vetor(_, n) => *n,
        _ => 0,
    }
}

fn p_usa_aleatorio(p: &Programa) -> bool {
    fn em(is: &[Instr]) -> bool {
        is.iter().any(|i| match &i.k {
            InstrK::Aleatorio(_) => true,
            InstrK::Se(_, a, b) => em(a) || b.as_deref().is_some_and(em),
            InstrK::Enquanto(_, c)
            | InstrK::FacaEnquanto(c, _)
            | InstrK::RepitaAte(c, _)
            | InstrK::ParaVg { corpo: c, .. }
            | InstrK::ParaC { corpo: c, .. } => em(c),
            InstrK::Escolha { casos, padrao, .. } => {
                casos.iter().any(|c| em(&c.corpo)) || padrao.as_deref().is_some_and(em)
            }
            _ => false,
        })
    }
    em(&p.principal) || p.funcoes.iter().any(|f| em(&f.corpo))
}

/// Um literal de texto que termina com `\n` (`"total\n"`), sem essa quebra
/// (`"total"`); `None` para qualquer outra expressão.
fn sem_quebra_final(s: &str) -> Option<String> {
    let corpo = s.strip_prefix('"')?.strip_suffix("\\n\"")?;
    // o literal inteiro, sem aspas nem barras soltas no meio
    let barras = corpo.chars().rev().take_while(|c| *c == '\\').count();
    if barras % 2 == 1 || corpo.contains("${") {
        return None;
    }
    let mut escapado = false;
    for c in corpo.chars() {
        match c {
            _ if escapado => escapado = false,
            '\\' => escapado = true,
            '"' => return None,
            _ => {}
        }
    }
    Some(format!("\"{corpo}\""))
}

/// O valor como real, para a divisão do dialeto continuar dando real no Gandr.
fn como_real(x: E) -> E {
    if !x.s.is_empty() && x.s.bytes().all(|c| c.is_ascii_digit()) {
        return atomo(format!("{}.0", x.s), Tipo::Real);
    }
    atomo(format!("real({})", x.s), Tipo::Real)
}
