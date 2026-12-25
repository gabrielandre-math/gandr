//! Índice de nomes: onde cada nome aparece no código e a que declaração ele
//! se refere. É construído percorrendo as árvores dos módulos junto com as
//! tabelas da análise semântica (`refs`, `tipos`, `tipos_decl`, `novos`) e as
//! classes do contexto. Serve ao hover, ao "ir para a definição", às
//! referências, à renomeação, ao autocompletar e aos símbolos do documento.

use std::collections::HashMap;

use gandr_diagnosticos::{sem_acentos, Span};
use gandr_semantica::nativas::{metodo_por_nome, ESPACOS, MODULOS_PADRAO};
use gandr_semantica::{Analise, Contexto, Receptor, Ref, Tipo};
use gandr_sintaxe::ast::*;

use super::projeto::Analisado;

/// A que um nome se refere.
#[derive(Debug, Clone, PartialEq)]
pub enum Alvo {
    /// Uma declaração do usuário, pela posição (no projeto) do nome declarado.
    Decl(u32),
    /// Função ou constante da biblioteca padrão (índice em `NATIVAS`).
    Nativa(usize),
    /// Método embutido (índice em `METODOS`).
    MetodoNativo(usize),
    /// Módulo ou espaço de nomes da biblioteca padrão.
    Modulo(&'static str),
    /// Algo que só tem tipo (como `isto`).
    SoTipo(Tipo),
}

#[derive(Debug, Clone)]
pub struct Ocorrencia {
    pub span: Span,
    pub alvo: Alvo,
    pub eh_decl: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Especie {
    Variavel,
    Constante,
    Parametro,
    Funcao,
    Classe(TipoClasse),
    Campo,
    Metodo,
    Construtor,
    Variante,
    /// Nome dado a um módulo importado (`importar geometria`, `tudo como g`).
    Modulo,
}

impl Especie {
    pub fn nome(self) -> &'static str {
        match self {
            Especie::Variavel => "variavel",
            Especie::Constante => "constante",
            Especie::Parametro => "parâmetro",
            Especie::Funcao => "funcao",
            Especie::Classe(t) => t.nome(),
            Especie::Campo => "campo",
            Especie::Metodo => "metodo",
            Especie::Construtor => "construtor",
            Especie::Variante => "variante",
            Especie::Modulo => "modulo",
        }
    }
}

#[derive(Debug, Clone)]
pub struct InfoDecl {
    pub nome: String,
    /// Trecho do nome declarado (no projeto).
    pub span: Span,
    pub especie: Especie,
    pub tipo: Option<Tipo>,
    /// A declaração inteira (para a assinatura e o comentário de documentação).
    pub inteiro: Span,
    /// Onde o nome pode ser usado.
    pub escopo: Span,
    pub modulo: usize,
    /// Classe dona, para campos, métodos e variantes.
    pub classe: Option<String>,
    /// Membro estático.
    pub estatico: bool,
    /// Tipo com tamanho declarado (`byte`, `float[]`...), se houver.
    pub faixa: Option<gandr_diagnosticos::numeros::Faixa>,
}

#[derive(Debug, Default)]
pub struct Indice {
    /// Em ordem de posição.
    pub ocorrencias: Vec<Ocorrencia>,
    pub decls: HashMap<u32, InfoDecl>,
    /// Tipo do objeto de cada `objeto.nome`, pelo início do `nome` (para o autocompletar).
    pub receptores: HashMap<u32, Tipo>,
    /// Módulo do usuário de cada nome de módulo importado (`importar geometria`),
    /// pela posição da declaração do nome: chave do módulo.
    pub apelidos: HashMap<u32, String>,
}

impl Indice {
    /// A ocorrência que contém a posição (a menor, se houver mais de uma).
    pub fn no_ponto(&self, pos: u32) -> Option<&Ocorrencia> {
        self.ocorrencias
            .iter()
            .filter(|o| o.span.inicio <= pos && pos <= o.span.fim)
            .min_by_key(|o| o.span.fim - o.span.inicio)
    }

    /// Todas as ocorrências de um alvo.
    pub fn do_alvo<'a>(&'a self, alvo: &'a Alvo) -> impl Iterator<Item = &'a Ocorrencia> + 'a {
        self.ocorrencias.iter().filter(move |o| &o.alvo == alvo)
    }

    /// Declarações visíveis numa posição de um módulo (sem membros de classe).
    pub fn visiveis(&self, modulo: usize, pos: u32) -> Vec<&InfoDecl> {
        let mut v: Vec<&InfoDecl> = self
            .decls
            .values()
            .filter(|d| {
                d.modulo == modulo
                    && d.escopo.inicio <= pos
                    && pos <= d.escopo.fim
                    && !matches!(
                        d.especie,
                        Especie::Campo | Especie::Metodo | Especie::Construtor | Especie::Variante
                    )
            })
            .collect();
        v.sort_by_key(|d| std::cmp::Reverse(d.escopo.inicio));
        let mut vistos = std::collections::HashSet::new();
        v.retain(|d| vistos.insert(d.nome.clone()));
        v
    }
}

fn valido(s: Span) -> bool {
    s.fim > s.inicio
}

/// Membro de uma classe pelo tipo do objeto: (trecho da declaração, espécie, tipo, dona, estático).
pub fn membro_do_tipo(
    ctx: &Contexto,
    t: &Tipo,
    nome: &str,
) -> Option<(Span, Especie, Tipo, String, bool)> {
    let igual = |a: &str| a == nome || sem_acentos(a) == sem_acentos(nome);
    let dona = |i: u32| {
        ctx.classes
            .get(i as usize)
            .map(|c| c.nome.clone())
            .unwrap_or_default()
    };
    match t {
        Tipo::Objeto(rc) => {
            let info = ctx.classes.get(rc.id as usize)?;
            if let Some(c) = info.campos.iter().find(|c| igual(&c.nome)) {
                return Some((c.span, Especie::Campo, c.tipo.clone(), dona(c.dona), false));
            }
            for m in info.metodos.iter().chain(&info.obter).chain(&info.definir) {
                if igual(&m.nome) {
                    return Some((m.span, Especie::Metodo, m.sig.tipo(), dona(m.dona), false));
                }
            }
            None
        }
        Tipo::Classe(rc) => {
            let info = ctx.classes.get(rc.id as usize)?;
            if let Some(c) = info.estaticos.iter().find(|c| igual(&c.nome)) {
                return Some((c.span, Especie::Campo, c.tipo.clone(), dona(c.dona), true));
            }
            if let Some(m) = info.metodos_estaticos.iter().find(|m| igual(&m.nome)) {
                return Some((m.span, Especie::Metodo, m.sig.tipo(), dona(m.dona), true));
            }
            None
        }
        _ => None,
    }
}

/// Declaração da versão de um método sobrecarregado pelo nome interno escolhido.
fn versao_do_tipo(ctx: &Contexto, t: &Tipo, interno: &str) -> Option<Span> {
    let info = match t {
        Tipo::Objeto(rc) | Tipo::Classe(rc) => ctx.classes.get(rc.id as usize)?,
        Tipo::Opcional(t) => return versao_do_tipo(ctx, t, interno),
        _ => return None,
    };
    let lista = if matches!(t, Tipo::Classe(_)) {
        &info.metodos_estaticos
    } else {
        &info.metodos
    };
    lista.iter().find(|m| m.interno == interno).map(|m| m.span)
}

/// Receptor dos métodos embutidos para um tipo.
pub fn receptor_de(t: &Tipo) -> Option<Receptor> {
    Some(match t {
        Tipo::Texto => Receptor::Texto,
        Tipo::Caractere => Receptor::Caractere,
        Tipo::Inteiro => Receptor::Inteiro,
        Tipo::Real => Receptor::Real,
        Tipo::Vetor(_) => Receptor::Vetor,
        Tipo::Dicionario(..) => Receptor::Dicionario,
        Tipo::Tupla(_) => Receptor::Tupla,
        Tipo::Intervalo => Receptor::Intervalo,
        Tipo::Conjunto(_) => Receptor::Conjunto,
        Tipo::Nativo(r) => *r,
        Tipo::Opcional(t) => return receptor_de(t),
        _ => return None,
    })
}

/// Nome canônico de um módulo ou espaço de nomes da biblioteca padrão.
pub fn modulo_padrao(nome: &str) -> Option<&'static str> {
    let n = sem_acentos(nome);
    MODULOS_PADRAO
        .iter()
        .chain(ESPACOS.iter())
        .find(|m| sem_acentos(m) == n)
        .copied()
}

/// Classe declarada pelo nome (a do usuário, se houver uma do usuário e uma embutida).
pub fn classe_por_nome(ctx: &Contexto, nome: &str) -> Option<u32> {
    ctx.classes
        .iter()
        .enumerate()
        .filter(|(_, c)| c.nome == nome && !c.eh_erro)
        .max_by_key(|(_, c)| !c.embutida)
        .map(|(i, _)| i as u32)
}

enum Bruto {
    Pronto(Alvo),
    Local(Id),
}

struct Coletor<'a> {
    a: &'a Analise,
    ctx: &'a Contexto,
    resolucao: &'a HashMap<String, String>,
    /// Classe pelo nome, como `classe_por_nome`, montado uma vez por índice.
    classes: &'a HashMap<&'a str, u32>,
    modulo: usize,
    fim_modulo: u32,
    decl_ids: HashMap<Id, u32>,
    brutos: Vec<(Span, Bruto, bool)>,
    decls: HashMap<u32, InfoDecl>,
    receptores: HashMap<u32, Tipo>,
    apelidos: HashMap<u32, String>,
    /// Fim do bloco atual (para o escopo das variáveis).
    fins: Vec<u32>,
    /// Versão escolhida pela sobrecarga para o membro chamado a seguir.
    versao: Option<String>,
}

impl Coletor<'_> {
    fn classe_id(&self, nome: &str) -> Option<u32> {
        self.classes.get(nome).copied()
    }

    fn tipo_decl(&self, id: Id) -> Option<Tipo> {
        self.a.tipos_decl.get(&id).map(|t| self.ctx.resolver(t))
    }

    fn tipo_expr(&self, id: Id) -> Option<Tipo> {
        self.a.tipos.get(&id).map(|t| self.ctx.resolver(t))
    }

    #[allow(clippy::too_many_arguments)]
    fn declarar(
        &mut self,
        d: &Decl,
        especie: Especie,
        tipo: Option<Tipo>,
        inteiro: Span,
        escopo: Span,
        classe: Option<String>,
        estatico: bool,
    ) {
        if !valido(d.span) {
            return;
        }
        self.decl_ids.insert(d.id, d.span.inicio);
        self.brutos
            .push((d.span, Bruto::Pronto(Alvo::Decl(d.span.inicio)), true));
        self.decls.insert(
            d.span.inicio,
            InfoDecl {
                nome: d.nome.clone(),
                span: d.span,
                especie,
                tipo,
                inteiro,
                escopo,
                modulo: self.modulo,
                classe,
                estatico,
                faixa: self.a.faixas_decl.get(&d.id).copied(),
            },
        );
    }

    fn fim(&self) -> u32 {
        self.fins.last().copied().unwrap_or(self.fim_modulo)
    }

    fn usar(&mut self, span: Span, alvo: Alvo) {
        if valido(span) {
            self.brutos.push((span, Bruto::Pronto(alvo), false));
        }
    }

    fn global(&mut self, span: Span, g: u32) {
        if let Some(info) = self.ctx.globais.get(g as usize) {
            if valido(info.span) {
                self.usar(span, Alvo::Decl(info.span.inicio));
            }
        }
    }

    fn bloco(&mut self, b: &Bloco) {
        self.fins.push(b.span.fim);
        for i in &b.instrucoes {
            self.instr(i);
        }
        self.fins.pop();
    }

    fn tipo_ast(&mut self, t: &TipoAst) {
        match t {
            TipoAst::Nome {
                nome,
                argumentos,
                span,
            } => {
                if let Some(c) = self.classe_id(nome) {
                    let g = self.ctx.classes[c as usize].global;
                    self.global(*span, g);
                }
                for a in argumentos {
                    self.tipo_ast(a);
                }
            }
            TipoAst::Vetor(t, _) | TipoAst::Opcional(t, _) => self.tipo_ast(t),
            TipoAst::Tupla(v, _) => {
                for t in v {
                    self.tipo_ast(t);
                }
            }
            TipoAst::Funcao(p, r, _) => {
                for t in p {
                    self.tipo_ast(t);
                }
                self.tipo_ast(r);
            }
        }
    }

    fn funcao(&mut self, f: &Funcao, metodo: bool) {
        let escopo = f.span;
        for (k, p) in f.params.iter().enumerate() {
            if metodo && k == 0 && p.decl.nome == "isto" {
                continue;
            }
            let t = self.tipo_decl(p.decl.id);
            self.declarar(
                &p.decl,
                Especie::Parametro,
                t,
                p.decl.span,
                escopo,
                None,
                false,
            );
            if let Some(t) = &p.tipo {
                self.tipo_ast(t);
            }
            if let Some(e) = &p.padrao {
                self.expr(e);
            }
        }
        if let Some(r) = &f.retorno {
            self.tipo_ast(r);
        }
        for d in &f.decoradores {
            for a in &d.args {
                self.expr(&a.valor);
            }
        }
        match &f.corpo {
            CorpoFuncao::Bloco(b) => self.bloco(b),
            CorpoFuncao::Expr(e) => self.expr(e),
        }
    }

    fn assinatura_global(&self, d: &Decl) -> Option<Tipo> {
        self.tipo_decl(d.id).or_else(|| {
            let g = self.a.globais_decl.get(&d.id)?;
            Some(self.ctx.resolver(&self.ctx.globais.get(*g as usize)?.tipo))
        })
    }

    fn instr(&mut self, i: &Instr) {
        match &i.tipo {
            InstrK::Var {
                alvo,
                anotacao,
                valor,
                constante,
            } => {
                if let Some(t) = anotacao {
                    self.tipo_ast(t);
                }
                if let Some(v) = valor {
                    self.expr(v);
                }
                let escopo = Span {
                    inicio: i.span.inicio,
                    fim: self.fim(),
                };
                let especie = if *constante {
                    Especie::Constante
                } else {
                    Especie::Variavel
                };
                for d in alvo.nomes() {
                    let t = self.tipo_decl(d.id);
                    self.declarar(d, especie, t, i.span, escopo, None, false);
                }
            }
            InstrK::Funcao(f) => {
                if let Some(d) = &f.nome {
                    let escopo = Span {
                        inicio: i.span.inicio,
                        fim: self.fim(),
                    };
                    let t = self.assinatura_global(d);
                    self.declarar(d, Especie::Funcao, t, f.span, escopo, None, false);
                }
                self.funcao(f, false);
            }
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => {
                self.expr(valor);
                self.padrao(padrao, entao.span);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.instr(s);
                }
            }
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                ..
            } => {
                self.expr(valor);
                self.padrao(padrao, corpo.span);
                self.bloco(corpo);
            }
            InstrK::Modulo(_) => {}
            InstrK::Expr(e) => self.expr(e),
            InstrK::Atribuicao { alvo, valor, .. } => {
                self.expr(alvo);
                self.expr(valor);
            }
            InstrK::Incremento { alvo, .. } => self.expr(alvo),
            InstrK::Se { cond, entao, senao } => {
                self.expr(cond);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.instr(s);
                }
            }
            InstrK::Enquanto { cond, corpo, .. } => {
                self.expr(cond);
                self.bloco(corpo);
            }
            InstrK::Fazer { corpo, cond, .. } | InstrK::Repita { corpo, cond, .. } => {
                self.bloco(corpo);
                self.expr(cond);
            }
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                corpo,
                ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                if let Some(p) = passo {
                    self.expr(p);
                }
                let t = self.tipo_decl(var.id);
                self.declarar(var, Especie::Variavel, t, i.span, i.span, None, false);
                self.bloco(corpo);
            }
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                ..
            } => {
                self.expr(iteravel);
                for d in alvo.nomes() {
                    let t = self.tipo_decl(d.id);
                    self.declarar(d, Especie::Variavel, t, i.span, i.span, None, false);
                }
                self.bloco(corpo);
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                ..
            } => {
                self.fins.push(i.span.fim);
                if let Some(x) = inicio {
                    self.instr(x);
                }
                if let Some(c) = cond {
                    self.expr(c);
                }
                if let Some(p) = passo {
                    self.instr(p);
                }
                self.bloco(corpo);
                self.fins.pop();
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                self.expr(valor);
                for c in casos {
                    for p in &c.padroes {
                        match p {
                            PadraoCaso::Valor(e) => self.expr(e),
                            PadraoCaso::Intervalo { inicio, fim, .. } => {
                                self.expr(inicio);
                                self.expr(fim);
                            }
                            PadraoCaso::Variante { ligacoes, .. } => {
                                for d in ligacoes {
                                    let t = self.tipo_decl(d.id);
                                    self.declarar(
                                        d,
                                        Especie::Variavel,
                                        t,
                                        c.span,
                                        c.span,
                                        None,
                                        false,
                                    );
                                }
                            }
                            PadraoCaso::Completo(p) => self.padrao(p, c.span),
                        }
                    }
                    if let Some(g) = &c.guarda {
                        self.expr(g);
                    }
                    self.bloco(&c.corpo);
                }
                if let Some(b) = padrao {
                    self.bloco(b);
                }
            }
            InstrK::Retorna(e) => {
                if let Some(e) = e {
                    self.expr(e);
                }
            }
            InstrK::Produzir(e) => self.expr(e),
            InstrK::Sustar(_) | InstrK::Continua(_) | InstrK::Invalida => {}
            InstrK::ApelidoTipo { .. } => {}
            InstrK::Externo(e) => {
                for f in &e.funcoes {
                    if let Some(d) = &f.nome {
                        let escopo = Span {
                            inicio: i.span.inicio,
                            fim: self.fim(),
                        };
                        let t = self.assinatura_global(d);
                        self.declarar(d, Especie::Funcao, t, f.span, escopo, None, false);
                    }
                    self.funcao(f, false);
                }
            }
            InstrK::SustarValor { valor, .. } => self.expr(valor),
            InstrK::Assercao { cond, mensagem } => {
                self.expr(cond);
                if let Some(m) = mensagem {
                    self.expr(m);
                }
            }
            // `var a, b = 1, 2` vem num bloco sem trecho: os nomes valem no escopo de fora
            InstrK::Bloco(b) if b.span == Span::new(0, 0) => {
                for i in &b.instrucoes {
                    self.instr(i);
                }
            }
            InstrK::Bloco(b) => self.bloco(b),
            InstrK::Classe(c) => self.classe(c, i.span),
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => {
                self.bloco(corpo);
                for p in pegues {
                    if let Some(t) = &p.tipo {
                        self.tipo_ast(t);
                    }
                    if let Some(d) = &p.decl {
                        let t = self.tipo_decl(d.id);
                        self.declarar(d, Especie::Variavel, t, p.span, p.span, None, false);
                    }
                    if let Some(f) = &p.filtro {
                        self.expr(f);
                    }
                    self.bloco(&p.corpo);
                }
                if let Some(b) = senao {
                    self.bloco(b);
                }
                if let Some(b) = finalmente {
                    self.bloco(b);
                }
            }
            InstrK::Falhar(e) => self.expr(e),
            InstrK::Tendo { valor, decl, corpo } => {
                self.expr(valor);
                let t = self.tipo_decl(decl.id);
                self.declarar(decl, Especie::Variavel, t, i.span, i.span, None, false);
                self.bloco(corpo);
            }
            InstrK::Importar(imp) => self.importar(imp, i.span),
            InstrK::Exportar(dentro) => self.instr(dentro),
        }
    }

    fn importar(&mut self, imp: &Importacao, inteiro: Span) {
        let escopo = Span {
            inicio: inteiro.inicio,
            fim: self.fim(),
        };
        let padrao = if imp.caminho {
            None
        } else {
            modulo_padrao(&imp.modulo)
        };
        if let Some(m) = padrao {
            self.usar(imp.span_modulo, Alvo::Modulo(m));
        }
        match &imp.forma {
            FormaImportacao::Modulo(d) | FormaImportacao::Tudo(d) => {
                if padrao.is_none() || d.span != imp.span_modulo {
                    self.declarar(d, Especie::Modulo, None, inteiro, escopo, None, false);
                }
                if padrao.is_none() {
                    if let Some(c) = self.resolucao.get(&imp.modulo) {
                        self.apelidos.insert(d.span.inicio, c.clone());
                    }
                }
            }
            FormaImportacao::Nomes(nomes) => {
                for (n, s, d) in nomes {
                    if let Some(m) = padrao {
                        let alvo = format!("{}.{}", sem_acentos(m), sem_acentos(n));
                        if let Some(idx) = gandr_semantica::NATIVAS
                            .iter()
                            .position(|x| sem_acentos(x.nome) == alvo)
                        {
                            self.usar(*s, Alvo::Nativa(idx));
                            if d.span != *s {
                                self.usar(d.span, Alvo::Nativa(idx));
                            }
                        }
                        continue;
                    }
                    // nome exportado por um módulo do usuário
                    let g = self.resolucao.get(&imp.modulo).and_then(|c| {
                        self.ctx
                            .modulos
                            .get(c)
                            .and_then(|v| v.iter().find(|(e, _)| e == n).map(|(_, g)| *g))
                    });
                    if let Some(g) = g {
                        self.global(*s, g);
                        if d.span != *s {
                            self.global(d.span, g);
                        }
                    }
                }
            }
        }
    }

    fn classe(&mut self, c: &Classe, inteiro: Span) {
        let escopo = Span {
            inicio: 0,
            fim: self.fim(),
        };
        self.declarar(
            &c.nome,
            Especie::Classe(c.tipo),
            None,
            inteiro,
            escopo,
            None,
            false,
        );
        for t in c
            .pai
            .iter()
            .chain(c.interfaces.iter())
            .chain(c.mesclas.iter())
            .chain(c.alvo.iter())
        {
            self.tipo_ast(t);
        }
        let dona = Some(c.nome.nome.clone());
        let id_classe = self.classe_id(&c.nome.nome);
        for v in &c.variantes {
            self.declarar(
                &v.nome,
                Especie::Variante,
                None,
                v.nome.span,
                c.span,
                dona.clone(),
                true,
            );
            for (d, t) in &v.campos {
                self.tipo_ast(t);
                self.declarar(d, Especie::Campo, None, d.span, c.span, dona.clone(), false);
            }
        }
        for m in &c.membros {
            match &m.k {
                MembroK::Campo {
                    decl, tipo, valor, ..
                } => {
                    if let Some(t) = tipo {
                        self.tipo_ast(t);
                    }
                    if let Some(v) = valor {
                        self.expr(v);
                    }
                    let t = id_classe.and_then(|ic| {
                        let info = &self.ctx.classes[ic as usize];
                        info.campos
                            .iter()
                            .chain(&info.estaticos)
                            .find(|x| x.nome == decl.nome)
                            .map(|x| self.ctx.resolver(&x.tipo))
                    });
                    self.declarar(
                        decl,
                        Especie::Campo,
                        t.or_else(|| self.tipo_decl(decl.id)),
                        m.span,
                        c.span,
                        dona.clone(),
                        m.estatico,
                    );
                }
                MembroK::Metodo { tipo, funcao, .. } => {
                    if let Some(d) = &funcao.nome {
                        let especie = if *tipo == TipoMetodo::Construtor {
                            Especie::Construtor
                        } else {
                            Especie::Metodo
                        };
                        let t = id_classe.and_then(|ic| {
                            let info = &self.ctx.classes[ic as usize];
                            info.metodos
                                .iter()
                                .chain(&info.metodos_estaticos)
                                .chain(info.construtor.iter())
                                .find(|x| x.nome == d.nome && x.span == d.span)
                                .map(|x| self.ctx.resolver(&x.sig.tipo()))
                        });
                        self.declarar(d, especie, t, m.span, c.span, dona.clone(), m.estatico);
                    }
                    self.funcao(funcao, !m.estatico);
                }
            }
        }
    }

    fn args(&mut self, args: &[Arg]) {
        for a in args {
            self.expr(&a.valor);
        }
    }

    /// Expressões e nomes de um padrão; os nomes valem no trecho `escopo`.
    fn padrao(&mut self, p: &Padrao, escopo: Span) {
        let mut es = Vec::new();
        p.expressoes(&mut es);
        for e in es {
            self.expr(e);
        }
        let mut nomes = Vec::new();
        p.nomes(&mut nomes);
        for d in nomes {
            if let Some(t) = self.tipo_decl(d.id) {
                self.declarar(d, Especie::Variavel, Some(t), d.span, escopo, None, false);
            }
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.tipo {
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Texto(_)
            | ExprK::Caractere(_)
            | ExprK::Regex { .. }
            | ExprK::Grande(_)
            | ExprK::Logico(_)
            | ExprK::Nulo
            | ExprK::Alvo
            | ExprK::Invalida => {}
            ExprK::Interpolacao(partes) => {
                for p in partes {
                    if let ParteInterp::Expr { expr, .. } = p {
                        self.expr(expr);
                    }
                }
            }
            ExprK::Nome(n) => match self.a.refs.get(&e.id) {
                Some(Ref::Local(d)) => {
                    if n == "isto" {
                        if let Some(t) = self.tipo_expr(e.id) {
                            self.usar(e.span, Alvo::SoTipo(t));
                        }
                    } else {
                        self.brutos.push((e.span, Bruto::Local(*d), false));
                    }
                }
                Some(Ref::Global(g)) => {
                    let g = *g;
                    self.global(e.span, g);
                }
                Some(Ref::Nativa(i)) => self.usar(e.span, Alvo::Nativa(*i as usize)),
                None => {
                    if let Some(c) = self.classe_id(n) {
                        let g = self.ctx.classes[c as usize].global;
                        self.global(e.span, g);
                    } else if let Some(m) = modulo_padrao(n) {
                        self.usar(e.span, Alvo::Modulo(m));
                    }
                }
            },
            ExprK::Vetor(v) | ExprK::Tupla(v) | ExprK::Conjunto(v) => {
                for x in v {
                    self.expr(x);
                }
            }
            ExprK::Dicionario(v) => {
                for (k, x) in v {
                    self.expr(k);
                    self.expr(x);
                }
            }
            ExprK::Unaria(_, x)
            | ExprK::Tarefa(x)
            | ExprK::Aguardar(x)
            | ExprK::CampoTupla(x, _)
            | ExprK::Desembrulhar(x)
            | ExprK::ImportarDinamico(x)
            | ExprK::TipoDe(x) => self.expr(x),
            ExprK::Binaria(_, a, b)
            | ExprK::Logica(_, a, b)
            | ExprK::Coalescencia(a, b)
            | ExprK::Indice(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            ExprK::Compreensao(c) => {
                for cl in &c.clausulas {
                    match cl {
                        Clausula::Para { alvo, iteravel } => {
                            self.expr(iteravel);
                            for d in alvo.nomes() {
                                let t = self.tipo_decl(d.id);
                                self.declarar(d, Especie::Variavel, t, e.span, e.span, None, false);
                            }
                        }
                        Clausula::Se(x) => self.expr(x),
                    }
                }
                self.expr(&c.elemento);
                if let Some(v) = &c.valor {
                    self.expr(v);
                }
            }
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => {
                self.expr(objeto);
                for l in [inicio, fim, passo].into_iter().flatten() {
                    self.expr(l);
                }
            }
            ExprK::Comparacao(a, resto) => {
                self.expr(a);
                for (_, x, _) in resto {
                    self.expr(x);
                }
            }
            ExprK::Laco { laco, senao } => {
                self.instr(laco);
                if let Some(s) = senao {
                    self.expr(s);
                }
            }
            ExprK::Ternario(a, b, c) => {
                self.expr(a);
                self.expr(b);
                self.expr(c);
            }
            ExprK::Chamada { funcao, args } => {
                if matches!(funcao.tipo, ExprK::Membro { .. }) {
                    self.versao = self.a.sobrecargas.get(&e.id).cloned();
                }
                self.expr(funcao);
                self.versao = None;
                self.args(args);
            }
            ExprK::Membro {
                objeto,
                nome,
                span_nome,
            } => {
                let versao = self.versao.take();
                self.expr(objeto);
                if let Some(t) = self.tipo_expr(objeto.id) {
                    self.receptores.insert(span_nome.inicio, t);
                }
                match self.a.refs.get(&e.id) {
                    Some(Ref::Global(g)) => {
                        let g = *g;
                        self.global(*span_nome, g);
                        return;
                    }
                    Some(Ref::Nativa(i)) => {
                        self.usar(*span_nome, Alvo::Nativa(*i as usize));
                        return;
                    }
                    _ => {}
                }
                let Some(t) = self.tipo_expr(objeto.id) else {
                    return;
                };
                if let Some(span) = versao.and_then(|v| versao_do_tipo(self.ctx, &t, &v)) {
                    if valido(span) {
                        self.usar(*span_nome, Alvo::Decl(span.inicio));
                    }
                } else if let Some((span, ..)) = membro_do_tipo(self.ctx, &t, nome) {
                    if valido(span) {
                        self.usar(*span_nome, Alvo::Decl(span.inicio));
                    }
                } else if let Some(r) = receptor_de(&t) {
                    if let Some(i) = metodo_por_nome(r, nome) {
                        self.usar(*span_nome, Alvo::MetodoNativo(i));
                    }
                }
            }
            ExprK::Seguro { objeto, corpo } => {
                self.expr(objeto);
                self.expr(corpo);
            }
            ExprK::Lambda(f) => self.funcao(f, false),
            ExprK::Intervalo {
                inicio, fim, passo, ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                if let Some(k) = passo {
                    self.expr(k);
                }
            }
            ExprK::Novo {
                classe,
                span_classe,
                tipos,
                args,
            } => {
                if let Some(g) = self.a.novos.get(&e.id) {
                    let g = *g;
                    self.global(*span_classe, g);
                } else if let Some(c) = self.classe_id(classe) {
                    let g = self.ctx.classes[c as usize].global;
                    self.global(*span_classe, g);
                }
                for t in tipos {
                    self.tipo_ast(t);
                }
                self.args(args);
            }
            ExprK::Super { .. } => {}
            ExprK::Eh { valor, tipo, .. } => {
                self.expr(valor);
                self.tipo_ast(tipo);
            }
        }
    }
}

/// Monta o índice de todos os módulos de uma análise.
pub fn indexar(an: &Analisado) -> Indice {
    // o mesmo critério de `classe_por_nome`: a última do usuário com o nome,
    // ou a última embutida se não houver uma do usuário
    let mut classes: HashMap<&str, u32> = HashMap::new();
    for (i, c) in an.ctx.classes.iter().enumerate() {
        if c.eh_erro {
            continue;
        }
        let trocar = match classes.get(c.nome.as_str()) {
            None => true,
            Some(&j) => !c.embutida || an.ctx.classes[j as usize].embutida,
        };
        if trocar {
            classes.insert(c.nome.as_str(), i as u32);
        }
    }
    let mut ocorrencias = Vec::new();
    let mut decls = HashMap::new();
    let mut receptores = HashMap::new();
    let mut apelidos = HashMap::new();
    for (k, m) in an.modulos.iter().enumerate() {
        let Some(a) = an.analises.get(k).and_then(Option::as_ref) else {
            continue;
        };
        let mut c = Coletor {
            a,
            ctx: &an.ctx,
            resolucao: &m.resolucao,
            classes: &classes,
            modulo: k,
            fim_modulo: m.base + m.fonte.texto.len() as u32,
            decl_ids: HashMap::new(),
            brutos: Vec::new(),
            decls: HashMap::new(),
            receptores: HashMap::new(),
            apelidos: HashMap::new(),
            fins: Vec::new(),
            versao: None,
        };
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            for i in &m.arvore.instrucoes {
                c.instr(i);
            }
        }));
        if r.is_err() {
            continue;
        }
        // as declarações do topo valem no módulo inteiro (funções e classes podem
        // ser usadas antes da declaração)
        for d in c.decls.values_mut() {
            if matches!(d.especie, Especie::Funcao | Especie::Classe(_))
                && d.escopo.fim == c.fim_modulo
            {
                d.escopo.inicio = m.base;
            }
        }
        for (span, b, eh_decl) in c.brutos {
            let alvo = match b {
                Bruto::Pronto(a) => a,
                Bruto::Local(id) => match c.decl_ids.get(&id) {
                    Some(p) => Alvo::Decl(*p),
                    None => continue,
                },
            };
            ocorrencias.push(Ocorrencia {
                span,
                alvo,
                eh_decl,
            });
        }
        decls.extend(c.decls);
        receptores.extend(c.receptores);
        apelidos.extend(c.apelidos);
    }
    ocorrencias.sort_by_key(|o| (o.span.inicio, o.span.fim));
    ocorrencias.dedup_by(|a, b| a.span == b.span && a.alvo == b.alvo);
    Indice {
        ocorrencias,
        decls,
        receptores,
        apelidos,
    }
}
