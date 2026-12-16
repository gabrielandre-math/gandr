//! Tradutor do dialeto outra linguagem (`.compat`, `.egua`).
//!
//! A outra linguagem é dinâmica: uma variável pode guardar um número e depois um
//! texto. O programa traduzido declara as variáveis como `qualquer` e não usa
//! a diretiva `#nível`. Quando a semântica muda (divisão, texto somado com
//! número, objetos sem `novo`), o tradutor emite um aviso de migração
//! explicando como escrever o mesmo em Gandr.

use crate::cursor::{Cursor, Falha, R};
use crate::lexico::{self, Config, TokK};
use crate::saida::{literal_texto, nome_gandr, sem_parenteses_externos, Saida};
use crate::Traducao;
use gandr_diagnosticos::{Diagnostico, Span};
use std::collections::{HashMap, HashSet};

const CONFIG: Config = Config {
    comentario_cerquilha: false,
    comentario_barras: true,
    comentario_chaves: false,
    comentario_bloco: true,
    escapes: true,
    aspas_simples_caractere: false,
    aspas_simples: true,
    texto_multilinha: false,
    operadores: &[
        "**=", "...", "**", "++", "--", "+=", "-=", "*=", "/=", "%=", "==", "!=", "<=", ">=", "<<",
        ">>", "&&", "||", "=>", "+", "-", "*", "/", "\\", "%", "=", "<", ">", "(", ")", "[", "]",
        "{", "}", ",", ";", ":", ".", "&", "|", "^", "~", "!", "?",
    ],
};

// ----------------------------------------------------------------------
// Árvore
// ----------------------------------------------------------------------

#[derive(Debug, Clone)]
pub(crate) struct Ex {
    pub(crate) k: ExK,
    pub(crate) span: Span,
}

#[derive(Debug, Clone)]
pub(crate) enum ExK {
    Numero(String),
    Texto(String),
    Logico(bool),
    Nulo,
    Nome(String),
    Vetor(Vec<Ex>),
    Dicionario(Vec<(Ex, Ex)>),
    Binaria(&'static str, Box<Ex>, Box<Ex>),
    Unaria(&'static str, Box<Ex>),
    Chamada(Box<Ex>, Vec<Ex>),
    Indice(Box<Ex>, Box<Ex>),
    Membro(Box<Ex>, String),
    Isto,
    /// `super.metodo` ou `super` sozinho (chamada do construtor do pai).
    Super(Option<String>),
    Funcao(Vec<ParamD>, Vec<St>),
    TipoDe(Box<Ex>),
    Novo(Box<Ex>),
    /// `condição ? valor : outro` (o `se` como expressão de outros dialetos).
    Ternario(Box<Ex>, Box<Ex>, Box<Ex>),
    /// Chamada direta de uma função da biblioteca do Gandr (`ordenado(v)`),
    /// que outros dialetos produzem a partir dos nomes deles.
    Nativa(&'static str, Vec<Ex>),
    /// O valor como texto, do jeito que a outra linguagem o escreve (as partes de
    /// uma interpolação que outros dialetos desmontam).
    TextoDe(Box<Ex>),
}

#[derive(Debug, Clone)]
pub(crate) struct ParamD {
    pub(crate) nome: String,
    pub(crate) padrao: Option<Ex>,
}

#[derive(Debug, Clone)]
pub(crate) struct St {
    pub(crate) k: StK,
    pub(crate) linha: u32,
    pub(crate) span: Span,
}

#[derive(Debug, Clone)]
pub(crate) enum StK {
    Var(Vec<(String, Option<Ex>)>, bool),
    Expr(Ex),
    Atrib(Ex, &'static str, Ex),
    Incr(Ex, &'static str),
    Escreva(Vec<Ex>, bool),
    Se(Ex, Vec<St>, Option<Vec<St>>),
    Enquanto(Ex, Vec<St>),
    Para(Option<Box<St>>, Option<Ex>, Option<Box<St>>, Vec<St>),
    ParaCada(String, Ex, Vec<St>),
    Fazer(Vec<St>, Ex),
    Escolha(Ex, Vec<(Vec<Ex>, Vec<St>, u32)>, Option<Vec<St>>),
    Retorna(Option<Ex>),
    Sustar,
    Continua,
    Funcao(String, Vec<ParamD>, Vec<St>, u32),
    Classe(Classe),
    Tente(Vec<St>, Option<(Option<String>, Vec<St>)>, Option<Vec<St>>),
    Falhar(Ex),
    Bloco(Vec<St>),
    /// Várias instruções sem escopo novo (atribuição encadeada).
    Varias(Vec<St>),
    /// `para i de início até fim passo p` (Potigol, Calango e afins).
    ParaDe(String, Ex, Ex, Option<Ex>, Vec<St>),
}

#[derive(Debug, Clone)]
pub(crate) struct Classe {
    pub(crate) nome: String,
    pub(crate) pai: Option<String>,
    pub(crate) metodos: Vec<Metodo>,
    pub(crate) linha_fim: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct Metodo {
    pub(crate) nome: String,
    pub(crate) params: Vec<ParamD>,
    pub(crate) corpo: Vec<St>,
    pub(crate) linha: u32,
    pub(crate) linha_fim: u32,
}

// ----------------------------------------------------------------------
// Análise sintática
// ----------------------------------------------------------------------

pub(crate) struct Analisador {
    pub(crate) c: Cursor,
}

pub(crate) fn ex(k: ExK, span: Span) -> Ex {
    Ex { k, span }
}

pub(crate) fn juntar(a: Span, b: Span) -> Span {
    Span {
        inicio: a.inicio,
        fim: b.fim.max(a.fim),
    }
}

impl Analisador {
    fn eh_kw(&self, palavras: &[&str]) -> bool {
        palavras.iter().any(|p| self.c.eh(p))
    }

    /// Pula uma anotação de tipo (`inteiro`, `numero[]`, `dicionario<texto, numero>`).
    pub(crate) fn pular_tipo(&mut self) -> R<()> {
        self.c.nome()?;
        if self.c.aceitar_op("<") {
            let mut nivel = 1;
            while nivel > 0 && !self.c.no_fim() {
                if self.c.op("<") {
                    nivel += 1;
                } else if self.c.op(">") {
                    nivel -= 1;
                } else if self.c.op(">>") {
                    nivel -= 2;
                }
                self.c.avancar();
            }
        }
        while self.c.op("[") && self.c.ver(1).eh_op("]") {
            self.c.avancar();
            self.c.avancar();
        }
        Ok(())
    }

    fn programa(&mut self) -> Vec<St> {
        self.instrucoes(true)
    }

    fn instrucoes(&mut self, topo: bool) -> Vec<St> {
        let mut v = Vec::new();
        loop {
            self.c.pular_nl();
            if self.c.no_fim() || (!topo && self.c.op("}")) {
                break;
            }
            match self.instrucao() {
                Ok(s) => v.push(s),
                Err(Falha) => {
                    if self.c.demais_erros() {
                        break;
                    }
                    self.c.sincronizar();
                }
            }
        }
        v
    }

    fn bloco(&mut self) -> R<(Vec<St>, u32)> {
        self.c.pular_nl();
        self.c.esperar_op("{")?;
        let v = self.instrucoes(false);
        let l = self.c.linha();
        self.c.esperar_op("}")?;
        Ok((v, l))
    }

    /// Bloco entre chaves ou uma instrução sozinha.
    fn corpo(&mut self) -> R<Vec<St>> {
        self.c.pular_nl();
        if self.c.op("{") {
            Ok(self.bloco()?.0)
        } else {
            Ok(vec![self.instrucao()?])
        }
    }

    fn fim(&mut self) -> R<()> {
        if self.c.aceitar_op(";") || self.c.eh_nl() || self.c.op("}") || self.c.no_fim() {
            Ok(())
        } else {
            Err(self.c.esperava("o fim da instrução"))
        }
    }

    /// Condição com ou sem parênteses.
    fn condicao(&mut self) -> R<Ex> {
        self.expressao()
    }

    fn instrucao(&mut self) -> R<St> {
        let linha = self.c.linha();
        let span = self.c.span();
        let st = |k: StK| St { k, linha, span };
        if self.eh_kw(&["var", "variavel", "const", "constante", "fixo"]) {
            let constante = !self.eh_kw(&["var", "variavel"]);
            self.c.avancar();
            let mut nomes = vec![self.c.nome()?.0];
            while self.c.aceitar_op(",") {
                nomes.push(self.c.nome()?.0);
            }
            // tipo opcional: `var x: inteiro = 1`
            if self.c.aceitar_op(":") {
                self.pular_tipo()?;
            }
            let mut valores = Vec::new();
            if self.c.aceitar_op("=") {
                valores.push(self.expressao()?);
                while self.c.aceitar_op(",") {
                    valores.push(self.expressao()?);
                }
            }
            let mut decl = Vec::new();
            let n = nomes.len();
            if valores.len() > 1 && valores.len() != n {
                return Err(self.c.esperava("um valor para cada variável"));
            }
            for (i, nome) in nomes.into_iter().enumerate() {
                let v = if valores.len() == n {
                    Some(valores[i].clone())
                } else if valores.len() == 1 && i == n - 1 {
                    Some(valores[0].clone())
                } else {
                    None
                };
                decl.push((nome, v));
            }
            self.fim()?;
            return Ok(st(StK::Var(decl, constante)));
        }
        let palavra = match &self.c.tok().k {
            TokK::Nome(n) => gandr_diagnosticos::sem_acentos(n),
            _ => String::new(),
        };
        if matches!(
            palavra.as_str(),
            "interface"
                | "abstrata"
                | "abstrato"
                | "importar"
                | "importe"
                | "extensao"
                | "mescla"
                | "tendo"
                | "enumeracao"
        ) {
            self.c.erro(
                "E1506",
                format!("`{palavra}` da outra linguagem ainda não é traduzido para Gandr"),
                span,
                "recurso não suportado",
            );
            return Err(Falha);
        }
        let k = match palavra.as_str() {
            "escreva" | "escrever" | "escrevaMesmaLinha" => {
                self.c.avancar();
                self.c.esperar_op("(")?;
                let mut args = Vec::new();
                if !self.c.op(")") {
                    args.push(self.expressao()?);
                    while self.c.aceitar_op(",") {
                        args.push(self.expressao()?);
                    }
                }
                self.c.esperar_op(")")?;
                StK::Escreva(args, palavra != "escrevaMesmaLinha")
            }
            "se" => {
                self.c.avancar();
                let cond = self.condicao()?;
                let entao = self.corpo()?;
                let mut k = 0;
                while matches!(self.c.ver(k).k, TokK::NovaLinha) {
                    k += 1;
                }
                let senao = if self.c.eh_em(k, "senao") {
                    self.c.pular_nl();
                    self.c.avancar();
                    Some(self.corpo()?)
                } else if self.c.eh_em(k, "senaose") {
                    // Égua clássico: `senãose (condição) { ... }`
                    self.c.pular_nl();
                    let linha2 = self.c.linha();
                    let span2 = self.c.span();
                    self.c.avancar();
                    let cond2 = self.condicao()?;
                    let entao2 = self.corpo()?;
                    let resto = self.resto_do_se()?;
                    Some(vec![St {
                        k: StK::Se(cond2, entao2, resto),
                        linha: linha2,
                        span: span2,
                    }])
                } else {
                    None
                };
                return Ok(st(StK::Se(cond, entao, senao)));
            }
            "enquanto" => {
                self.c.avancar();
                let cond = self.condicao()?;
                let corpo = self.corpo()?;
                return Ok(st(StK::Enquanto(cond, corpo)));
            }
            "fazer" | "faca" => {
                self.c.avancar();
                let corpo = self.corpo()?;
                self.c.pular_nl();
                self.c.esperar("enquanto", "enquanto")?;
                let cond = self.condicao()?;
                StK::Fazer(corpo, cond)
            }
            "para" => {
                self.c.avancar();
                if self.c.aceitar("cada") {
                    let (nome, _) = self.c.nome()?;
                    if !self.c.aceitar("em") && !self.c.aceitar("de") {
                        return Err(self.c.esperava("`em`"));
                    }
                    let colecao = self.expressao()?;
                    let corpo = self.corpo()?;
                    return Ok(st(StK::ParaCada(nome, colecao, corpo)));
                }
                let parenteses = self.c.aceitar_op("(");
                let inicio = if self.c.op(";") {
                    None
                } else {
                    Some(Box::new(self.instrucao_simples_ou_var()?))
                };
                self.c.esperar_op(";")?;
                let cond = if self.c.op(";") {
                    None
                } else {
                    Some(self.expressao()?)
                };
                self.c.esperar_op(";")?;
                let passo = if self.c.op(")") || self.c.op("{") {
                    None
                } else {
                    Some(Box::new(self.simples()?))
                };
                if parenteses {
                    self.c.esperar_op(")")?;
                }
                let corpo = self.corpo()?;
                return Ok(st(StK::Para(inicio, cond, passo, corpo)));
            }
            "escolha" | "escolher" => {
                self.c.avancar();
                let valor = self.condicao()?;
                self.c.pular_nl();
                self.c.esperar_op("{")?;
                let mut casos = Vec::new();
                let mut padrao = None;
                loop {
                    self.c.pular_nl();
                    if self.c.aceitar_op("}") {
                        break;
                    }
                    let linha_caso = self.c.linha();
                    let eh_padrao = self.c.aceitar("padrao");
                    let mut valores = Vec::new();
                    if !eh_padrao {
                        self.c.esperar("caso", "caso")?;
                        valores.push(self.expressao()?);
                        while self.c.aceitar_op(",") {
                            valores.push(self.expressao()?);
                        }
                    }
                    self.c.esperar_op(":")?;
                    let mut corpo = Vec::new();
                    loop {
                        self.c.pular_nl();
                        if self.c.op("}") || self.c.eh("caso") || self.c.eh("padrao") {
                            break;
                        }
                        if self.c.no_fim() {
                            return Err(self.c.esperava("`}`"));
                        }
                        if self.c.op("{") {
                            corpo.extend(self.bloco()?.0);
                            continue;
                        }
                        match self.instrucao() {
                            Ok(s) => corpo.push(s),
                            Err(Falha) => {
                                if self.c.demais_erros() {
                                    return Err(Falha);
                                }
                                self.c.sincronizar();
                            }
                        }
                    }
                    if eh_padrao {
                        padrao = Some(corpo);
                    } else if let Some(ultimo) = casos
                        .last_mut()
                        .filter(|c: &&mut (Vec<Ex>, Vec<St>, u32)| c.1.is_empty())
                    {
                        // `caso 1:` seguido de `caso 2:` junta os dois valores
                        ultimo.0.extend(valores);
                        ultimo.1 = corpo;
                    } else {
                        casos.push((valores, corpo, linha_caso));
                    }
                }
                return Ok(st(StK::Escolha(valor, casos, padrao)));
            }
            "retorna" | "retorne" | "retornar" => {
                self.c.avancar();
                let v = if self.c.op(";") || self.c.eh_nl() || self.c.op("}") {
                    None
                } else {
                    Some(self.expressao()?)
                };
                StK::Retorna(v)
            }
            "sustar" | "quebrar" | "quebre" | "pausa" => {
                self.c.avancar();
                StK::Sustar
            }
            "continua" | "continuar" => {
                self.c.avancar();
                StK::Continua
            }
            "falhar" => {
                self.c.avancar();
                StK::Falhar(self.expressao()?)
            }
            "funcao" if matches!(self.c.ver(1).k, TokK::Nome(_)) => {
                self.c.avancar();
                let (nome, _) = self.c.nome()?;
                let params = self.parametros()?;
                let (corpo, linha_fim) = self.bloco()?;
                return Ok(st(StK::Funcao(nome, params, corpo, linha_fim)));
            }
            "classe" => {
                self.c.avancar();
                let (nome, _) = self.c.nome()?;
                let pai = if self.c.aceitar("herda") {
                    let p = self.c.nome()?.0;
                    if self.c.op(",") {
                        let sp = self.c.span();
                        self.c.erro(
                            "E1506",
                            "herança de mais de uma classe não existe no Gandr",
                            sp,
                            "recurso não suportado",
                        );
                        return Err(Falha);
                    }
                    Some(p)
                } else {
                    None
                };
                self.c.pular_nl();
                self.c.esperar_op("{")?;
                let mut metodos = Vec::new();
                loop {
                    self.c.pular_nl();
                    if self.c.op("}") {
                        break;
                    }
                    if self.c.no_fim() {
                        return Err(self.c.esperava("`}`"));
                    }
                    if self.eh_kw(&["privado", "publico", "protegido"]) && self.c.ver(1).eh_op("{")
                    {
                        // seção de propriedades: os campos são descobertos pelo uso
                        self.c.avancar();
                        let mut nivel = 0;
                        loop {
                            if self.c.no_fim() {
                                break;
                            }
                            if self.c.op("{") {
                                nivel += 1;
                            } else if self.c.op("}") {
                                nivel -= 1;
                                if nivel == 0 {
                                    self.c.avancar();
                                    break;
                                }
                            }
                            self.c.avancar();
                        }
                        continue;
                    }
                    while self.eh_kw(&["privado", "publico", "protegido", "estatico", "estatica"]) {
                        self.c.avancar();
                    }
                    let linha_m = self.c.linha();
                    self.c.aceitar("funcao");
                    let (mnome, _) = self.c.nome()?;
                    if self.c.op(":") || self.c.op("=") {
                        // declaração de propriedade: os campos são descobertos pelo uso
                        while !self.c.eh_nl() && !self.c.no_fim() && !self.c.op("}") {
                            self.c.avancar();
                        }
                        continue;
                    }
                    let params = self.parametros()?;
                    let (corpo, linha_fim) = self.bloco()?;
                    metodos.push(Metodo {
                        nome: mnome,
                        params,
                        corpo,
                        linha: linha_m,
                        linha_fim,
                    });
                }
                let linha_fim = self.c.linha();
                self.c.avancar();
                return Ok(st(StK::Classe(Classe {
                    nome,
                    pai,
                    metodos,
                    linha_fim,
                })));
            }
            "tente" | "tentar" => {
                self.c.avancar();
                let (corpo, _) = self.bloco()?;
                let mut pegue = None;
                let mut finalmente = None;
                let mut k = 0;
                while matches!(self.c.ver(k).k, TokK::NovaLinha) {
                    k += 1;
                }
                if self.c.eh_em(k, "pegue") || self.c.eh_em(k, "pegar") {
                    self.c.pular_nl();
                    self.c.avancar();
                    let mut nome = None;
                    if self.c.aceitar_op("(") {
                        nome = Some(self.c.nome()?.0);
                        self.c.esperar_op(")")?;
                    }
                    let (b, _) = self.bloco()?;
                    pegue = Some((nome, b));
                }
                let mut k = 0;
                while matches!(self.c.ver(k).k, TokK::NovaLinha) {
                    k += 1;
                }
                if self.c.eh_em(k, "finalmente") {
                    self.c.pular_nl();
                    self.c.avancar();
                    finalmente = Some(self.bloco()?.0);
                }
                return Ok(st(StK::Tente(corpo, pegue, finalmente)));
            }
            _ => {
                if self.c.op("{") {
                    let (b, _) = self.bloco()?;
                    return Ok(st(StK::Bloco(b)));
                }
                self.simples()?.k
            }
        };
        self.fim()?;
        Ok(st(k))
    }

    /// O que vem depois do corpo de um `senãose`: outro `senãose`, um `senão` ou nada.
    fn resto_do_se(&mut self) -> R<Option<Vec<St>>> {
        let mut k = 0;
        while matches!(self.c.ver(k).k, TokK::NovaLinha) {
            k += 1;
        }
        if self.c.eh_em(k, "senao") {
            self.c.pular_nl();
            self.c.avancar();
            return Ok(Some(self.corpo()?));
        }
        if self.c.eh_em(k, "senaose") {
            self.c.pular_nl();
            let linha = self.c.linha();
            let span = self.c.span();
            self.c.avancar();
            let cond = self.condicao()?;
            let entao = self.corpo()?;
            let resto = self.resto_do_se()?;
            return Ok(Some(vec![St {
                k: StK::Se(cond, entao, resto),
                linha,
                span,
            }]));
        }
        Ok(None)
    }

    fn instrucao_simples_ou_var(&mut self) -> R<St> {
        let linha = self.c.linha();
        let span = self.c.span();
        if self.eh_kw(&["var", "variavel"]) {
            self.c.avancar();
            let (nome, _) = self.c.nome()?;
            self.c.esperar_op("=")?;
            let v = self.expressao()?;
            return Ok(St {
                k: StK::Var(vec![(nome, Some(v))], false),
                linha,
                span,
            });
        }
        self.simples()
    }

    fn parametros(&mut self) -> R<Vec<ParamD>> {
        self.c.esperar_op("(")?;
        let mut v = Vec::new();
        while !self.c.op(")") {
            self.c.aceitar_op("...");
            let (nome, _) = self.c.nome()?;
            if self.c.aceitar_op(":") {
                self.pular_tipo()?;
            }
            let padrao = if self.c.aceitar_op("=") {
                Some(self.expressao()?)
            } else {
                None
            };
            v.push(ParamD { nome, padrao });
            if !self.c.aceitar_op(",") {
                break;
            }
        }
        self.c.esperar_op(")")?;
        if self.c.aceitar_op(":") {
            self.pular_tipo()?;
        }
        Ok(v)
    }

    /// Atribuição, incremento ou expressão.
    pub(crate) fn simples(&mut self) -> R<St> {
        let linha = self.c.linha();
        let span = self.c.span();
        let st = |k: StK| St { k, linha, span };
        if self.c.op("++") || self.c.op("--") {
            let op = if self.c.op("++") { "+" } else { "-" };
            self.c.avancar();
            let alvo = self.unaria()?;
            return Ok(st(StK::Incr(alvo, op)));
        }
        let e = self.expressao()?;
        for (o, b) in [
            ("=", ""),
            ("+=", "+"),
            ("-=", "-"),
            ("*=", "*"),
            ("/=", "/"),
            ("%=", "%"),
            ("**=", "**"),
        ] {
            if self.c.aceitar_op(o) {
                if !matches!(e.k, ExK::Nome(_) | ExK::Indice(..) | ExK::Membro(..)) {
                    self.c.erro(
                        "E1504",
                        "não dá para atribuir a esta expressão",
                        e.span,
                        "alvo inválido",
                    );
                    return Err(Falha);
                }
                let mut v = self.expressao()?;
                if b.is_empty() && self.c.op("=") {
                    // atribuição encadeada: `a = b = c = 10`
                    let mut alvos = vec![e, v];
                    while self.c.aceitar_op("=") {
                        alvos.push(self.expressao()?);
                    }
                    v = alvos.pop().unwrap_or_else(|| ex(ExK::Nulo, span));
                    let mut sts = Vec::new();
                    let mut valor = v;
                    while let Some(alvo) = alvos.pop() {
                        if !matches!(alvo.k, ExK::Nome(_) | ExK::Indice(..) | ExK::Membro(..)) {
                            self.c.erro(
                                "E1504",
                                "não dá para atribuir a esta expressão",
                                alvo.span,
                                "alvo inválido",
                            );
                            return Err(Falha);
                        }
                        sts.push(st(StK::Atrib(alvo.clone(), "", valor)));
                        valor = alvo;
                    }
                    return Ok(st(StK::Varias(sts)));
                }
                return Ok(st(StK::Atrib(e, b, v)));
            }
        }
        if self.c.aceitar_op("++") {
            return Ok(st(StK::Incr(e, "+")));
        }
        if self.c.aceitar_op("--") {
            return Ok(st(StK::Incr(e, "-")));
        }
        Ok(st(StK::Expr(e)))
    }

    // ------------------------------------------------------------------
    // Expressões
    // ------------------------------------------------------------------

    pub(crate) fn expressao(&mut self) -> R<Ex> {
        self.ou()
    }

    fn ou(&mut self) -> R<Ex> {
        let mut a = self.e_()?;
        while self.c.aceitar("ou") || self.c.aceitar_op("||") {
            let b = self.e_()?;
            let s = juntar(a.span, b.span);
            a = ex(ExK::Binaria("ou", Box::new(a), Box::new(b)), s);
        }
        Ok(a)
    }

    fn e_(&mut self) -> R<Ex> {
        let mut a = self.nao()?;
        while self.c.aceitar("e") || self.c.aceitar_op("&&") {
            let b = self.nao()?;
            let s = juntar(a.span, b.span);
            a = ex(ExK::Binaria("e", Box::new(a), Box::new(b)), s);
        }
        Ok(a)
    }

    fn nao(&mut self) -> R<Ex> {
        let span = self.c.span();
        if self.c.aceitar("nao") || self.c.aceitar_op("!") {
            let a = self.nao()?;
            let s = juntar(span, a.span);
            return Ok(ex(ExK::Unaria("não", Box::new(a)), s));
        }
        self.comparacao()
    }

    fn comparacao(&mut self) -> R<Ex> {
        let mut a = self.bits()?;
        loop {
            let op = if self.c.op("==") {
                "=="
            } else if self.c.op("!=") {
                "!="
            } else if self.c.op("<=") {
                "<="
            } else if self.c.op(">=") {
                ">="
            } else if self.c.op("<") {
                "<"
            } else if self.c.op(">") {
                ">"
            } else if self.c.eh("em") {
                "em"
            } else {
                break;
            };
            self.c.avancar();
            let b = self.bits()?;
            let s = juntar(a.span, b.span);
            a = ex(ExK::Binaria(op, Box::new(a), Box::new(b)), s);
        }
        Ok(a)
    }

    fn bits(&mut self) -> R<Ex> {
        let mut a = self.aditiva()?;
        loop {
            let op = if self.c.op("|") {
                "|"
            } else if self.c.op("^") {
                "^"
            } else if self.c.op("&") {
                "&"
            } else if self.c.op("<<") {
                "<<"
            } else if self.c.op(">>") {
                ">>"
            } else {
                break;
            };
            self.c.avancar();
            let b = self.aditiva()?;
            let s = juntar(a.span, b.span);
            a = ex(ExK::Binaria(op, Box::new(a), Box::new(b)), s);
        }
        Ok(a)
    }

    fn aditiva(&mut self) -> R<Ex> {
        let mut a = self.multiplicativa()?;
        loop {
            let op = if self.c.op("+") {
                "+"
            } else if self.c.op("-") {
                "-"
            } else {
                break;
            };
            self.c.avancar();
            let b = self.multiplicativa()?;
            let s = juntar(a.span, b.span);
            a = ex(ExK::Binaria(op, Box::new(a), Box::new(b)), s);
        }
        Ok(a)
    }

    fn multiplicativa(&mut self) -> R<Ex> {
        let mut a = self.unaria()?;
        loop {
            let op = if self.c.op("*") {
                "*"
            } else if self.c.op("/") {
                "/"
            } else if self.c.op("\\") {
                "\\"
            } else if self.c.op("%") {
                "%"
            } else {
                break;
            };
            self.c.avancar();
            let b = self.unaria()?;
            let s = juntar(a.span, b.span);
            a = ex(ExK::Binaria(op, Box::new(a), Box::new(b)), s);
        }
        Ok(a)
    }

    fn unaria(&mut self) -> R<Ex> {
        let span = self.c.span();
        let op = if self.c.op("-") {
            "-"
        } else if self.c.op("+") {
            "+"
        } else if self.c.op("~") {
            "~"
        } else if self.c.eh("tipo") && self.c.eh_em(1, "de") {
            self.c.avancar();
            self.c.avancar();
            let a = self.unaria()?;
            let s = juntar(span, a.span);
            return Ok(ex(ExK::TipoDe(Box::new(a)), s));
        } else if self.c.eh("novo") {
            self.c.avancar();
            let a = self.potencia()?;
            let s = juntar(span, a.span);
            return Ok(ex(ExK::Novo(Box::new(a)), s));
        } else {
            return self.potencia();
        };
        self.c.avancar();
        let a = self.unaria()?;
        let s = juntar(span, a.span);
        Ok(ex(ExK::Unaria(op, Box::new(a)), s))
    }

    fn potencia(&mut self) -> R<Ex> {
        let a = self.posfixa()?;
        if self.c.aceitar_op("**") {
            let b = self.unaria()?;
            let s = juntar(a.span, b.span);
            return Ok(ex(ExK::Binaria("**", Box::new(a), Box::new(b)), s));
        }
        Ok(a)
    }

    fn posfixa(&mut self) -> R<Ex> {
        let mut a = self.primaria()?;
        loop {
            if self.c.op("(") {
                self.c.avancar();
                let mut args = Vec::new();
                self.c.pular_nl();
                if !self.c.op(")") {
                    args.push(self.expressao()?);
                    self.c.pular_nl();
                    while self.c.aceitar_op(",") {
                        self.c.pular_nl();
                        args.push(self.expressao()?);
                        self.c.pular_nl();
                    }
                }
                let fim = self.c.esperar_op(")")?;
                let s = juntar(a.span, fim.span);
                a = ex(ExK::Chamada(Box::new(a), args), s);
            } else if self.c.op("[") {
                self.c.avancar();
                let i = self.expressao()?;
                let fim = self.c.esperar_op("]")?;
                let s = juntar(a.span, fim.span);
                a = ex(ExK::Indice(Box::new(a), Box::new(i)), s);
            } else if self.c.op(".") {
                self.c.avancar();
                let (n, sn) = self.c.nome()?;
                let s = juntar(a.span, sn);
                a = ex(ExK::Membro(Box::new(a), n), s);
            } else {
                break;
            }
        }
        Ok(a)
    }

    fn primaria(&mut self) -> R<Ex> {
        let t = self.c.tok().clone();
        let span = t.span;
        match &t.k {
            TokK::Inteiro(n) | TokK::Real(n) => {
                self.c.avancar();
                Ok(ex(ExK::Numero(n.clone()), span))
            }
            TokK::Texto(s) | TokK::Caractere(s) => {
                self.c.avancar();
                Ok(ex(ExK::Texto(s.clone()), span))
            }
            TokK::Op("(") => {
                self.c.avancar();
                let e = self.expressao()?;
                self.c.esperar_op(")")?;
                Ok(e)
            }
            TokK::Op("[") => {
                self.c.avancar();
                let mut itens = Vec::new();
                self.c.pular_nl();
                while !self.c.op("]") {
                    itens.push(self.expressao()?);
                    self.c.pular_nl();
                    if !self.c.aceitar_op(",") {
                        break;
                    }
                    self.c.pular_nl();
                }
                let fim = self.c.esperar_op("]")?;
                Ok(ex(ExK::Vetor(itens), juntar(span, fim.span)))
            }
            TokK::Op("{") => {
                self.c.avancar();
                let mut pares = Vec::new();
                self.c.pular_nl();
                while !self.c.op("}") {
                    let k = self.expressao()?;
                    self.c.esperar_op(":")?;
                    self.c.pular_nl();
                    let v = self.expressao()?;
                    pares.push((k, v));
                    self.c.pular_nl();
                    if !self.c.aceitar_op(",") {
                        break;
                    }
                    self.c.pular_nl();
                }
                let fim = self.c.esperar_op("}")?;
                Ok(ex(ExK::Dicionario(pares), juntar(span, fim.span)))
            }
            TokK::Nome(n) => {
                let k = gandr_diagnosticos::sem_acentos(n);
                match k.as_str() {
                    "verdadeiro" => {
                        self.c.avancar();
                        Ok(ex(ExK::Logico(true), span))
                    }
                    "falso" => {
                        self.c.avancar();
                        Ok(ex(ExK::Logico(false), span))
                    }
                    "nulo" => {
                        self.c.avancar();
                        Ok(ex(ExK::Nulo, span))
                    }
                    "isto" => {
                        self.c.avancar();
                        Ok(ex(ExK::Isto, span))
                    }
                    "super" => {
                        self.c.avancar();
                        if self.c.aceitar_op(".") {
                            let (m, sm) = self.c.nome()?;
                            Ok(ex(ExK::Super(Some(m)), juntar(span, sm)))
                        } else {
                            Ok(ex(ExK::Super(None), span))
                        }
                    }
                    "funcao" if self.c.ver(1).eh_op("(") => {
                        self.c.avancar();
                        let params = self.parametros()?;
                        let (corpo, _) = self.bloco()?;
                        Ok(ex(ExK::Funcao(params, corpo), span))
                    }
                    _ => {
                        self.c.avancar();
                        Ok(ex(ExK::Nome(n.clone()), span))
                    }
                }
            }
            _ => Err(self.c.esperava("um valor")),
        }
    }
}

// ----------------------------------------------------------------------
// Emissão
// ----------------------------------------------------------------------

/// O que se sabe do valor de uma expressão, para decidir como somar e escrever.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tipo {
    Inteiro,
    Real,
    Texto,
    Logico,
    Vetor,
    Dicionario,
    Objeto,
    Desconhecido,
}

struct InfoClasse {
    g: String,
    pai: Option<String>,
    metodos: Vec<String>,
    campos: Vec<String>,
}

struct Emissor {
    s: Saida,
    diags: Vec<Diagnostico>,
    classes: HashMap<String, InfoClasse>,
    funcoes: HashSet<String>,
    /// Variáveis atribuídas mais de uma vez (o tipo inicial não vale para elas).
    reatribuidas: HashSet<String>,
    /// Variáveis que só guardam inteiros (ver `inteiras`).
    inteiras: HashSet<String>,
    tipos: Vec<HashMap<String, Tipo>>,
    avisos_dados: HashSet<&'static str>,
}

/// Funções globais da outra linguagem com equivalente no Gandr.
const GLOBAIS: &[&str] = &[
    "tamanho",
    "texto",
    "inteiro",
    "real",
    "numero",
    "aleatorio",
    "aleatorioEntre",
    "mapear",
    "filtrarPor",
    "ordenar",
    "somar",
    "reduzir",
    "todosEmCondicao",
    "algumEmCondicao",
    "leia",
    "ler",
    "tipo",
    "minimo",
    "maximo",
    "absoluto",
    "arredondar",
    "raiz",
    "potencia",
];

impl Emissor {
    fn aviso(&mut self, codigo: &'static str, msg: &str, span: Span, sugestao: &str) {
        if self.avisos_dados.insert(codigo) {
            self.diags.push(
                Diagnostico::aviso(codigo, msg.to_string())
                    .em(span, "aqui")
                    .sugerindo(sugestao.to_string()),
            );
        }
    }

    fn erro(&mut self, codigo: &'static str, msg: impl Into<String>, span: Span, rotulo: &str) {
        self.diags
            .push(Diagnostico::erro(codigo, msg).em(span, rotulo.to_string()));
    }

    fn tipo_var(&self, n: &str) -> Tipo {
        if self.inteiras.contains(n) {
            return Tipo::Inteiro;
        }
        if self.reatribuidas.contains(n) {
            return Tipo::Desconhecido;
        }
        for m in self.tipos.iter().rev() {
            if let Some(t) = m.get(n) {
                return *t;
            }
        }
        Tipo::Desconhecido
    }

    fn definir_tipo(&mut self, n: &str, t: Tipo) {
        if let Some(m) = self.tipos.last_mut() {
            m.insert(n.to_string(), t);
        }
    }

    fn eh_classe(&self, n: &str) -> bool {
        self.classes.contains_key(n)
    }

    /// O método existe em algum ancestral da classe.
    fn metodo_herdado(&self, classe: &str, metodo: &str) -> bool {
        let mut atual = self.classes.get(classe).and_then(|c| c.pai.clone());
        let mut passos = 0;
        while let Some(p) = atual {
            match self.classes.get(&p) {
                Some(c) => {
                    if c.metodos.iter().any(|m| m == metodo) {
                        return true;
                    }
                    atual = c.pai.clone();
                }
                None => return false,
            }
            passos += 1;
            if passos > 50 {
                return false;
            }
        }
        false
    }

    fn campo_herdado(&self, classe: &str, campo: &str) -> bool {
        let mut atual = self.classes.get(classe).and_then(|c| c.pai.clone());
        let mut passos = 0;
        while let Some(p) = atual {
            match self.classes.get(&p) {
                Some(c) => {
                    if c.campos.iter().any(|m| m == campo) {
                        return true;
                    }
                    atual = c.pai.clone();
                }
                None => return false,
            }
            passos += 1;
            if passos > 50 {
                return false;
            }
        }
        false
    }

    // -------------------------- expressões ---------------------------

    /// Uma expressão num lugar que já a delimita (argumento, valor de uma
    /// variável, condição): sem os parênteses de fora, que o Gandr dispensa.
    fn expr_solta(&mut self, e: &Ex) -> (String, Tipo) {
        let (s, t) = self.expr(e);
        (sem_parenteses_externos(s), t)
    }

    fn texto_de(&mut self, e: &Ex) -> String {
        let (s, t) = self.expr_solta(e);
        match t {
            Tipo::Texto => s,
            Tipo::Inteiro | Tipo::Logico => format!("texto({s})"),
            _ => {
                self.s.usar("_g_dl_texto");
                format!("_g_dl_texto({s})")
            }
        }
    }

    fn args(&mut self, args: &[Ex]) -> String {
        args.iter()
            .map(|a| self.expr_solta(a).0)
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn texto_interpolado(&mut self, s: &str, span: Span) -> (String, Tipo) {
        if !s.contains("${") {
            return (literal_texto(s), Tipo::Texto);
        }
        let mut partes: Vec<String> = Vec::new();
        let mut resto = s;
        while let Some(i) = resto.find("${") {
            if i > 0 {
                partes.push(literal_texto(&resto[..i]));
            }
            let depois = &resto[i + 2..];
            match depois.find('}') {
                Some(j) => {
                    let interno = &depois[..j];
                    let lex = lexico::tokenizar(interno, &CONFIG);
                    let mut a = Analisador {
                        c: Cursor::new(lex.tokens, false),
                    };
                    match a.expressao() {
                        Ok(e) if a.c.no_fim() => partes.push(self.texto_de(&e)),
                        _ => {
                            self.erro(
                                "E1504",
                                format!("expressão inválida dentro do texto: `{interno}`"),
                                span,
                                "interpolação inválida",
                            );
                        }
                    }
                    resto = &depois[j + 1..];
                }
                None => {
                    partes.push(literal_texto(&resto[i..]));
                    resto = "";
                }
            }
        }
        if !resto.is_empty() {
            partes.push(literal_texto(resto));
        }
        if partes.is_empty() {
            partes.push("\"\"".into());
        }
        (format!("({})", partes.join(" + ")), Tipo::Texto)
    }

    fn expr(&mut self, e: &Ex) -> (String, Tipo) {
        match &e.k {
            ExK::Numero(n) => {
                let t = if n.contains('.') || n.contains('e') || n.contains('E') {
                    Tipo::Real
                } else {
                    Tipo::Inteiro
                };
                (n.clone(), t)
            }
            ExK::Texto(s) => self.texto_interpolado(s, e.span),
            ExK::Logico(b) => (
                (if *b { "verdadeiro" } else { "falso" }).into(),
                Tipo::Logico,
            ),
            ExK::Nulo => ("nulo".into(), Tipo::Desconhecido),
            ExK::Nome(n) => {
                if self.eh_classe(n) {
                    let g = self.classes[n].g.clone();
                    return (g, Tipo::Desconhecido);
                }
                (nome_gandr(n), self.tipo_var(n))
            }
            ExK::Isto => ("isto".into(), Tipo::Objeto),
            ExK::Super(m) => match m {
                Some(m) => (format!("super.{}", nome_membro(m)), Tipo::Desconhecido),
                None => ("super.construtor".into(), Tipo::Desconhecido),
            },
            ExK::Vetor(itens) => {
                let partes: Vec<(String, Tipo, bool)> = itens
                    .iter()
                    .map(|i| {
                        let (s, t) = self.expr_solta(i);
                        (s, t, matches!(i.k, ExK::Nulo))
                    })
                    .collect();
                // tipos diferentes no mesmo vetor: cada elemento passa a ser `qualquer`
                let mut tipos: Vec<String> = partes
                    .iter()
                    .filter(|p| p.1 != Tipo::Desconhecido || p.2)
                    .map(|p| format!("{:?}{}", p.1, p.2))
                    .collect();
                tipos.sort();
                tipos.dedup();
                let misto = tipos.len() > 1;
                if misto {
                    self.s.usar("_g_dl_q");
                }
                let txt: Vec<String> = partes
                    .into_iter()
                    .map(|p| {
                        if misto {
                            format!("_g_dl_q({})", p.0)
                        } else {
                            p.0
                        }
                    })
                    .collect();
                (format!("[{}]", txt.join(", ")), Tipo::Vetor)
            }
            ExK::Dicionario(pares) => {
                if pares.is_empty() {
                    return ("{:}".into(), Tipo::Dicionario);
                }
                let partes: Vec<String> = pares
                    .iter()
                    .map(|(k, v)| format!("{}: {}", self.expr_solta(k).0, self.expr_solta(v).0))
                    .collect();
                (format!("{{{}}}", partes.join(", ")), Tipo::Dicionario)
            }
            ExK::Binaria(op, a, b) => self.binaria(op, a, b, e.span),
            ExK::Unaria(op, a) => {
                let (s, t) = self.expr(a);
                match *op {
                    "não" => (format!("não ({s})"), Tipo::Logico),
                    "-" => (format!("-({s})"), t),
                    "+" => (s, t),
                    _ => (format!("~({s})"), Tipo::Inteiro),
                }
            }
            ExK::TipoDe(a) => {
                let (s, _) = self.expr(a);
                self.aviso(
                    "W0155",
                    "`tipo de` dá nomes diferentes no Gandr",
                    e.span,
                    "no Gandr os números são `inteiro` ou `real`, e não `número`",
                );
                (format!("tipo de ({s})"), Tipo::Texto)
            }
            ExK::Novo(a) => match &a.k {
                ExK::Chamada(f, args) => {
                    let (sf, _) = match &f.k {
                        ExK::Nome(n) if self.eh_classe(n) => {
                            (self.classes[n].g.clone(), Tipo::Objeto)
                        }
                        _ => self.expr(f),
                    };
                    let sa = self.args(args);
                    (format!("novo {sf}({sa})"), Tipo::Objeto)
                }
                _ => {
                    let (s, _) = self.expr(a);
                    (format!("novo {s}()"), Tipo::Objeto)
                }
            },
            ExK::Funcao(params, corpo) => {
                let p = self.params(params);
                let marca = self.s.isolar();
                self.tipos.push(HashMap::new());
                for pr in params {
                    self.definir_tipo(&pr.nome, Tipo::Desconhecido);
                }
                self.instrucoes(corpo);
                self.tipos.pop();
                let linhas = self.s.desisolar(marca);
                let mut txt = format!("função({p}) {{\n");
                for l in linhas {
                    txt.push_str(&l);
                    txt.push('\n');
                }
                txt.push('}');
                (txt, Tipo::Desconhecido)
            }
            ExK::Indice(a, i) => {
                let (sa, _) = self.expr(a);
                let (si, _) = self.expr_solta(i);
                (format!("{sa}[{si}]"), Tipo::Desconhecido)
            }
            ExK::Membro(a, m) => {
                let (sa, _) = self.expr(a);
                (format!("{sa}.{}", nome_membro(m)), Tipo::Desconhecido)
            }
            ExK::Chamada(f, args) => self.chamada(f, args, e.span),
            ExK::Ternario(c, a, b) => {
                let (sc, _) = self.expr(c);
                let (sa, ta) = self.expr(a);
                let (sb, tb) = self.expr(b);
                let t = if ta == tb { ta } else { Tipo::Desconhecido };
                (format!("({sc} ? {sa} : {sb})"), t)
            }
            ExK::Nativa(n, args) => {
                let sa = self.args(args);
                (format!("{n}({sa})"), Tipo::Desconhecido)
            }
            ExK::TextoDe(a) => (self.texto_de(a), Tipo::Texto),
        }
    }

    fn binaria(&mut self, op: &'static str, a: &Ex, b: &Ex, span: Span) -> (String, Tipo) {
        let (sa, ta) = self.expr(a);
        let (sb, tb) = self.expr(b);
        let num = |x: Tipo, y: Tipo| match (x, y) {
            (Tipo::Inteiro, Tipo::Inteiro) => Tipo::Inteiro,
            (Tipo::Inteiro | Tipo::Real, Tipo::Inteiro | Tipo::Real) => Tipo::Real,
            _ => Tipo::Desconhecido,
        };
        match op {
            "+" => {
                if ta == Tipo::Texto || tb == Tipo::Texto {
                    if ta != Tipo::Texto || tb != Tipo::Texto {
                        self.aviso(
                            "W0154",
                            "texto somado com outro valor",
                            span,
                            "no Gandr, converta o valor com `texto(...)` antes de juntar com um texto",
                        );
                    }
                    let la = if ta == Tipo::Texto {
                        sa
                    } else {
                        self.texto_de(a)
                    };
                    let lb = if tb == Tipo::Texto {
                        sb
                    } else {
                        self.texto_de(b)
                    };
                    return (format!("({la} + {lb})"), Tipo::Texto);
                }
                let t = num(ta, tb);
                if t != Tipo::Desconhecido
                    || (matches!(ta, Tipo::Vetor) && matches!(tb, Tipo::Vetor))
                {
                    return (format!("({sa} + {sb})"), t);
                }
                self.s.usar("_g_dl_somar");
                (format!("_g_dl_somar({sa}, {sb})"), Tipo::Desconhecido)
            }
            "/" => {
                self.aviso(
                    "W0150",
                    "no Gandr, `/` entre inteiros é a divisão inteira, como em C# e Java",
                    span,
                    "a tradução converte um lado com `real(...)` para manter o resultado da outra linguagem; para escrever `2` em vez de `2.0`, converta com `inteiro(...)`",
                );
                if ta == Tipo::Real || tb == Tipo::Real {
                    (format!("({sa} / {sb})"), Tipo::Real)
                } else {
                    (format!("(real({sa}) / {sb})"), Tipo::Real)
                }
            }
            "\\" if ta == Tipo::Inteiro && tb == Tipo::Inteiro => {
                (format!("({sa} / {sb})"), Tipo::Inteiro)
            }
            "\\" => (format!("inteiro({sa} / {sb})"), Tipo::Inteiro),
            "-" | "*" | "%" | "**" => (format!("({sa} {op} {sb})"), num(ta, tb)),
            "e" | "ou" => (format!("({sa} {op} {sb})"), Tipo::Logico),
            "==" | "!=" | "<" | "<=" | ">" | ">=" | "em" => {
                (format!("({sa} {op} {sb})"), Tipo::Logico)
            }
            _ => (format!("({sa} {op} {sb})"), Tipo::Inteiro),
        }
    }

    fn chamada(&mut self, f: &Ex, args: &[Ex], span: Span) -> (String, Tipo) {
        match &f.k {
            ExK::Nome(n) if self.eh_classe(n) => {
                self.aviso(
                    "W0151",
                    "objeto criado sem `novo`",
                    span,
                    "no Gandr, crie objetos com `novo Classe(...)`",
                );
                let g = self.classes[n].g.clone();
                let a = self.args(args);
                (format!("novo {g}({a})"), Tipo::Objeto)
            }
            ExK::Nome(n) if !self.funcoes.contains(n) && self.tipo_var(n) == Tipo::Desconhecido => {
                if let Some(r) = self.global(n, args, span) {
                    return r;
                }
                let a = self.args(args);
                (format!("{}({a})", nome_gandr(n)), Tipo::Desconhecido)
            }
            ExK::Membro(obj, m) => {
                let (so, _) = self.expr(obj);
                let (nome, t) = self.metodo(m, span);
                let a = self.args(args);
                (format!("{so}.{nome}({a})"), t)
            }
            ExK::Super(None) => {
                let a = self.args(args);
                (format!("super.construtor({a})"), Tipo::Desconhecido)
            }
            _ => {
                let (sf, _) = self.expr(f);
                let a = self.args(args);
                (format!("{sf}({a})"), Tipo::Desconhecido)
            }
        }
    }

    fn renomeada(&mut self, de: &str, para: &str, span: Span) {
        if self.avisos_dados.insert("W0155-renomeada") {
            self.diags.push(
                Diagnostico::aviso("W0155", format!("`{de}` se chama `{para}` no Gandr"))
                    .em(span, "aqui")
                    .sugerindo(format!("use `{para}`")),
            );
        }
    }

    fn metodo(&mut self, m: &str, span: Span) -> (String, Tipo) {
        let (nome, t) = match m {
            "empilhar" => ("adicionar", Tipo::Desconhecido),
            "subtexto" => ("fatiar", Tipo::Texto),
            "maiusculo" => ("maiúsculo", Tipo::Texto),
            "minusculo" => ("minúsculo", Tipo::Texto),
            "aparar" => ("aparar", Tipo::Texto),
            "tamanho" => ("tamanho", Tipo::Inteiro),
            "juntar" => ("juntar", Tipo::Texto),
            "inclui" => ("inclui", Tipo::Logico),
            "removerUltimo" => ("removerÚltimo", Tipo::Desconhecido),
            "filtrarPor" => ("filtrar", Tipo::Vetor),
            _ => return (nome_membro(m), Tipo::Desconhecido),
        };
        if nome != m && gandr_diagnosticos::sem_acentos(nome) != m {
            self.renomeada(m, nome, span);
        }
        (nome.to_string(), t)
    }

    fn global(&mut self, n: &str, args: &[Ex], span: Span) -> Option<(String, Tipo)> {
        if !GLOBAIS.contains(&n) {
            return None;
        }
        let a = self.args(args);
        let r = match n {
            "tamanho" => (format!("tamanho({a})"), Tipo::Inteiro),
            "texto" => (format!("texto({a})"), Tipo::Texto),
            "inteiro" => (format!("inteiro({a})"), Tipo::Inteiro),
            "real" => (format!("real({a})"), Tipo::Real),
            "numero" => {
                self.renomeada("numero", "real", span);
                (format!("real({a})"), Tipo::Real)
            }
            "aleatorio" => {
                self.s.importar("aleatório");
                self.renomeada("aleatorio", "aleatório.real", span);
                ("aleatório.real()".into(), Tipo::Real)
            }
            "aleatorioEntre" => {
                self.renomeada("aleatorioEntre", "aleatório.inteiro", span);
                // Na outra linguagem o sorteio vai do menor ao maior dos dois limites,
                // sem incluir o maior; com limites iguais, dá o próprio limite.
                // Com um só argumento n, o outro limite é 0.
                let mut sa: Vec<String> = args.iter().map(|x| self.expr_solta(x).0).collect();
                if sa.len() == 1 {
                    sa.push("0".into());
                }
                let lit = |t: &str| t.trim_matches(|c| c == '(' || c == ')').parse::<i64>().ok();
                match (
                    sa.as_slice(),
                    sa.first().and_then(|t| lit(t)),
                    sa.get(1).and_then(|t| lit(t)),
                ) {
                    (_, Some(x), Some(y)) if x == y => (x.to_string(), Tipo::Inteiro),
                    (_, Some(x), Some(y)) => {
                        self.s.importar("aleatório");
                        (
                            format!("aleatório.inteiro({}, {})", x.min(y), x.max(y) - 1),
                            Tipo::Inteiro,
                        )
                    }
                    ([x, y], _, _) => {
                        self.s.usar("_g_dl_aleatorio_entre");
                        (format!("_g_dl_aleatorio_entre({x}, {y})"), Tipo::Inteiro)
                    }
                    _ => {
                        self.s.importar("aleatório");
                        (format!("aleatório.inteiro({a})"), Tipo::Inteiro)
                    }
                }
            }
            "mapear" => (format!("mapear({a})"), Tipo::Vetor),
            "filtrarPor" => {
                self.renomeada("filtrarPor", "filtrar", span);
                (format!("filtrar({a})"), Tipo::Vetor)
            }
            "ordenar" => {
                self.renomeada("ordenar", "ordenado", span);
                (format!("ordenado({a})"), Tipo::Vetor)
            }
            "somar" => (format!("somar({a})"), Tipo::Desconhecido),
            "reduzir" => (format!("reduzir({a})"), Tipo::Desconhecido),
            "todosEmCondicao" => {
                self.renomeada("todosEmCondicao", "todos", span);
                (format!("todos({a})"), Tipo::Logico)
            }
            "algumEmCondicao" => {
                self.renomeada("algumEmCondicao", "algum", span);
                (format!("algum({a})"), Tipo::Logico)
            }
            "leia" | "ler" => (format!("leia({a})"), Tipo::Texto),
            "minimo" => (format!("mínimo({a})"), Tipo::Desconhecido),
            "maximo" => (format!("máximo({a})"), Tipo::Desconhecido),
            "absoluto" => (format!("absoluto({a})"), Tipo::Desconhecido),
            "arredondar" => (format!("arredondar({a})"), Tipo::Real),
            "raiz" => (format!("raiz({a})"), Tipo::Real),
            "potencia" => (format!("potência({a})"), Tipo::Real),
            _ => return None,
        };
        Some(r)
    }

    fn params(&mut self, ps: &[ParamD]) -> String {
        ps.iter()
            .map(|p| match &p.padrao {
                Some(v) => format!("{} = {}", nome_gandr(&p.nome), self.expr_solta(v).0),
                None => nome_gandr(&p.nome),
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    // -------------------------- instruções ---------------------------

    fn instrucoes(&mut self, sts: &[St]) {
        for s in sts {
            self.instrucao(s);
        }
    }

    fn bloco(&mut self, sts: &[St]) {
        self.tipos.push(HashMap::new());
        self.instrucoes(sts);
        self.tipos.pop();
    }

    fn alvo(&mut self, e: &Ex) -> String {
        self.expr(e).0
    }

    fn instrucao(&mut self, st: &St) {
        self.s.origem = st.linha;
        match &st.k {
            StK::Var(decls, constante) => {
                for (nome, valor) in decls {
                    let g = nome_gandr(nome);
                    match valor {
                        Some(v) => {
                            let (s, t) = self.expr_solta(v);
                            self.definir_tipo(nome, t);
                            if *constante {
                                self.s.linha(format!("const {g} = {s}"));
                            } else {
                                let anot = match (&v.k, t) {
                                    (ExK::Vetor(_), _) => ": qualquer[]",
                                    (ExK::Dicionario(p), _) if !p.is_empty() => {
                                        if p.iter().all(|(k, _)| matches!(k.k, ExK::Texto(_))) {
                                            ": dicionário<texto, qualquer>"
                                        } else {
                                            ": dicionário<qualquer, qualquer>"
                                        }
                                    }
                                    (_, Tipo::Objeto) => "",
                                    _ if self.inteiras.contains(nome) => ": inteiro",
                                    _ => ": qualquer",
                                };
                                self.s.linha(format!("var {g}{anot} = {s}"));
                            }
                        }
                        None => {
                            self.definir_tipo(nome, Tipo::Desconhecido);
                            self.s.linha(format!("var {g}: qualquer = nulo"));
                        }
                    }
                }
            }
            StK::Expr(e) => {
                let (s, _) = self.expr_solta(e);
                self.s.linha(s);
            }
            StK::Atrib(alvo, op, v) => {
                if op.is_empty() {
                    let (sv, _) = self.expr_solta(v);
                    let a = self.alvo(alvo);
                    self.s.linha(format!("{a} = {sv}"));
                } else {
                    let bin = ex(
                        ExK::Binaria(op, Box::new(alvo.clone()), Box::new(v.clone())),
                        st.span,
                    );
                    let (sv, _) = self.expr_solta(&bin);
                    let a = self.alvo(alvo);
                    self.s.linha(format!("{a} = {sv}"));
                }
            }
            StK::Incr(alvo, op) => {
                let a = self.alvo(alvo);
                self.s.linha(format!("{a} {op}= 1"));
            }
            StK::Escreva(args, quebra) => {
                // inteiros, lógicos e textos saem do `escreva` do Gandr como na
                // outra linguagem; só os outros valores passam pela conversão da outra linguagem
                let partes: Vec<String> = args
                    .iter()
                    .map(|a| {
                        let (s, t) = self.expr_solta(a);
                        match t {
                            Tipo::Texto | Tipo::Inteiro | Tipo::Logico => s,
                            _ => {
                                self.s.usar("_g_dl_texto");
                                format!("_g_dl_texto({s})")
                            }
                        }
                    })
                    .collect();
                let mut l = partes.join(", ");
                if !quebra {
                    if !l.is_empty() {
                        l.push_str(", ");
                    }
                    l.push_str("fim: \"\"");
                }
                self.s.linha(format!("escreva({l})"));
            }
            StK::Se(c, entao, senao) => {
                let (sc, _) = self.expr_solta(c);
                self.s.abrir(format!("se {sc} {{"));
                self.bloco(entao);
                let mut atual = senao.clone();
                while let Some(b) = atual.take() {
                    if let [St {
                        k: StK::Se(c2, e2, s2),
                        linha,
                        ..
                    }] = b.as_slice()
                    {
                        self.s.origem = *linha;
                        let (sc2, _) = self.expr_solta(c2);
                        self.s.recuar();
                        self.s.abrir(format!("}} senão se {sc2} {{"));
                        self.bloco(e2);
                        atual = s2.clone();
                    } else {
                        self.s.recuar();
                        self.s.abrir("} senão {");
                        self.bloco(&b);
                    }
                }
                self.s.fechar("}");
            }
            StK::Enquanto(c, corpo) => {
                let (sc, _) = self.expr_solta(c);
                self.s.abrir(format!("enquanto {sc} {{"));
                self.bloco(corpo);
                self.s.fechar("}");
            }
            StK::Fazer(corpo, c) => {
                self.s.abrir("fazer {");
                self.bloco(corpo);
                let (sc, _) = self.expr_solta(c);
                self.s.fechar(format!("}} enquanto {sc}"));
            }
            StK::Para(ini, cond, passo, corpo) => {
                self.tipos.push(HashMap::new());
                let si = match ini.as_deref() {
                    Some(St {
                        k: StK::Var(d, _), ..
                    }) if d.len() == 1 && d[0].1.is_some() => {
                        let (n, v) = &d[0];
                        let (sv, t) =
                            self.expr_solta(v.as_ref().unwrap_or(&ex(ExK::Nulo, st.span)));
                        self.definir_tipo(n, t);
                        format!("var {} = {sv}", nome_gandr(n))
                    }
                    Some(s) => self.simples_txt(s),
                    None => String::new(),
                };
                let sc = cond
                    .as_ref()
                    .map(|c| self.expr_solta(c).0)
                    .unwrap_or_default();
                let sp = passo
                    .as_deref()
                    .map(|p| self.simples_txt(p))
                    .unwrap_or_default();
                self.s.abrir(format!("para ({si}; {sc}; {sp}) {{"));
                self.bloco(corpo);
                self.s.fechar("}");
                self.tipos.pop();
            }
            StK::ParaCada(n, col, corpo) => {
                let (sc, _) = self.expr_solta(col);
                self.s
                    .abrir(format!("para cada {} em {sc} {{", nome_gandr(n)));
                self.tipos.push(HashMap::new());
                self.definir_tipo(n, Tipo::Desconhecido);
                self.instrucoes(corpo);
                self.tipos.pop();
                self.s.fechar("}");
            }
            StK::Escolha(v, casos, padrao) => {
                let (sv, _) = self.expr_solta(v);
                self.s.abrir(format!("escolha {sv} {{"));
                for (valores, corpo, linha) in casos {
                    self.s.origem = *linha;
                    let vs: Vec<String> = valores.iter().map(|x| self.expr_solta(x).0).collect();
                    self.s.abrir(format!("caso {}:", vs.join(", ")));
                    self.bloco(corpo);
                    self.s.recuar();
                }
                if let Some(p) = padrao {
                    self.s.abrir("padrão:");
                    self.bloco(p);
                    self.s.recuar();
                }
                self.s.fechar("}");
            }
            StK::Retorna(v) => match v {
                Some(v) => {
                    let (s, _) = self.expr_solta(v);
                    self.s.linha(format!("retorna {s}"));
                }
                None => self.s.linha("retorna"),
            },
            StK::Sustar => self.s.linha("sustar"),
            StK::Continua => self.s.linha("continua"),
            StK::Falhar(e) => {
                let t = self.texto_de(e);
                self.s.linha(format!("falhar novo Erro({t})"));
            }
            StK::Funcao(nome, params, corpo, linha_fim) => {
                let p = self.params(params);
                self.s.linha("");
                self.s.abrir(format!("função {}({p}) {{", nome_gandr(nome)));
                self.tipos.push(HashMap::new());
                for pr in params {
                    self.definir_tipo(&pr.nome, Tipo::Desconhecido);
                }
                self.instrucoes(corpo);
                self.tipos.pop();
                self.s.origem = *linha_fim;
                self.s.fechar("}");
            }
            StK::Classe(c) => self.classe(c, st.linha),
            StK::Tente(corpo, pegue, finalmente) => {
                self.s.abrir("tente {");
                self.bloco(corpo);
                match pegue {
                    Some((nome, b)) => {
                        let n = nome.as_deref().map(nome_gandr).unwrap_or("erro".into());
                        self.s.recuar();
                        self.s.abrir(format!("}} pegue ({n}) {{"));
                        if nome.is_some() {
                            self.aviso(
                                "W0157",
                                "o erro capturado é um objeto no Gandr",
                                st.span,
                                "use `erro.mensagem` para ler a mensagem do erro",
                            );
                        }
                        self.tipos.push(HashMap::new());
                        if let Some(nm) = nome {
                            self.definir_tipo(nm, Tipo::Desconhecido);
                        }
                        self.instrucoes(b);
                        self.tipos.pop();
                    }
                    None => {
                        self.s.recuar();
                        self.s.abrir("} pegue (erro) {");
                    }
                }
                self.s.fechar("}");
                if let Some(f) = finalmente {
                    self.aviso(
                        "W0159",
                        "`finalmente` ainda não existe no Gandr",
                        st.span,
                        "o bloco foi colocado depois do `tente`; ele não roda se o `pegue` interromper o programa",
                    );
                    self.s.linha("// finalmente");
                    self.bloco(f);
                }
            }
            StK::Varias(v) => self.instrucoes(v),
            StK::ParaDe(n, ini, fim, passo, corpo) => {
                let (si, ti) = self.expr_solta(ini);
                let (sf, _) = self.expr_solta(fim);
                let sp = passo
                    .as_ref()
                    .map(|p| format!(" passo {}", self.expr_solta(p).0))
                    .unwrap_or_default();
                self.s
                    .abrir(format!("para {} de {si} até {sf}{sp} {{", nome_gandr(n)));
                self.tipos.push(HashMap::new());
                self.definir_tipo(
                    n,
                    if ti == Tipo::Real {
                        Tipo::Real
                    } else {
                        Tipo::Inteiro
                    },
                );
                self.instrucoes(corpo);
                self.tipos.pop();
                self.s.fechar("}");
            }
            StK::Bloco(b) => {
                self.s.abrir("se verdadeiro {");
                self.bloco(b);
                self.s.fechar("}");
            }
        }
    }

    /// Instrução simples (de um `para`) como texto de uma linha.
    fn simples_txt(&mut self, s: &St) -> String {
        match &s.k {
            StK::Atrib(alvo, op, v) => {
                let a = self.alvo(alvo);
                let (sv, _) = self.expr_solta(v);
                if op.is_empty() {
                    format!("{a} = {sv}")
                } else if *op == "+" || *op == "-" || *op == "*" || *op == "%" {
                    format!("{a} {op}= {sv}")
                } else {
                    let bin = ex(
                        ExK::Binaria(op, Box::new(alvo.clone()), Box::new(v.clone())),
                        s.span,
                    );
                    let (sb, _) = self.expr_solta(&bin);
                    format!("{a} = {sb}")
                }
            }
            StK::Incr(alvo, op) => {
                let a = self.alvo(alvo);
                format!("{a}{op}{op}")
            }
            StK::Expr(e) => self.expr_solta(e).0,
            StK::Var(d, _) => {
                let partes: Vec<String> = d
                    .iter()
                    .map(|(n, v)| match v {
                        Some(v) => format!("var {} = {}", nome_gandr(n), self.expr_solta(v).0),
                        None => format!("var {}: qualquer = nulo", nome_gandr(n)),
                    })
                    .collect();
                partes.join("; ")
            }
            _ => {
                self.erro(
                    "E1506",
                    "instrução não suportada no cabeçalho do `para`",
                    s.span,
                    "use uma atribuição ou um incremento",
                );
                String::new()
            }
        }
    }

    fn classe(&mut self, c: &Classe, linha: u32) {
        let info = match self.classes.get(&c.nome) {
            Some(i) => i,
            None => return,
        };
        let g = info.g.clone();
        let campos: Vec<String> = info
            .campos
            .iter()
            .filter(|f| !self.campo_herdado(&c.nome, f))
            .cloned()
            .collect();
        let pai = c
            .pai
            .as_ref()
            .map(|p| {
                let gp = self
                    .classes
                    .get(p)
                    .map(|i| i.g.clone())
                    .unwrap_or_else(|| nome_gandr(p));
                format!(" herda {gp}")
            })
            .unwrap_or_default();
        self.s.linha("");
        self.s.abrir(format!("classe {g}{pai} {{"));
        if !campos.is_empty() {
            self.aviso(
                "W0152",
                "campos de classe declarados automaticamente",
                Span { inicio: 0, fim: 0 },
                "no Gandr, declare os campos no começo da classe, como `nome: texto = \"\"`",
            );
        }
        for f in &campos {
            self.s.linha(format!("{}: qualquer = nulo", nome_gandr(f)));
        }
        for m in &c.metodos {
            self.s.origem = m.linha;
            let p = self.params(&m.params);
            let nome = if gandr_diagnosticos::sem_acentos(&m.nome) == "construtor" {
                "construtor".to_string()
            } else {
                if self.metodo_herdado(&c.nome, &m.nome) {
                    self.s.linha("@sobrescreve");
                }
                nome_gandr(&m.nome)
            };
            let retorno = if nome != "construtor" && retorna_valor(&m.corpo) {
                ": qualquer"
            } else {
                ""
            };
            self.s.abrir(format!("{nome}({p}){retorno} {{"));
            self.tipos.push(HashMap::new());
            for pr in &m.params {
                self.definir_tipo(&pr.nome, Tipo::Desconhecido);
            }
            self.instrucoes(&m.corpo);
            self.tipos.pop();
            self.s.origem = m.linha_fim;
            self.s.fechar("}");
        }
        self.s.origem = c.linha_fim.max(linha);
        self.s.fechar("}");
    }
}

// ----------------------------------------------------------------------
// Pré-análise: classes, funções e variáveis reatribuídas
// ----------------------------------------------------------------------

/// Declarações e atribuições de variáveis por nome, no programa inteiro
/// (funções e métodos incluídos), para descobrir quais só guardam inteiros.
#[derive(Default)]
struct Usos {
    valores: Vec<(String, Ex)>,
    /// Nomes que recebem algo que não é uma expressão: parâmetros, variável
    /// do `para cada`, do `pegue`, declaração sem valor.
    fora: HashSet<String>,
}

fn usos_ex(e: &Ex, u: &mut Usos) {
    match &e.k {
        ExK::Funcao(params, corpo) => {
            u.fora.extend(params.iter().map(|p| p.nome.clone()));
            usos(corpo, u);
        }
        ExK::Vetor(v) => v.iter().for_each(|x| usos_ex(x, u)),
        ExK::Dicionario(p) => p.iter().for_each(|(k, v)| {
            usos_ex(k, u);
            usos_ex(v, u);
        }),
        ExK::Binaria(_, a, b) | ExK::Indice(a, b) => {
            usos_ex(a, u);
            usos_ex(b, u);
        }
        ExK::Unaria(_, a) | ExK::Membro(a, _) | ExK::TipoDe(a) | ExK::Novo(a) => usos_ex(a, u),
        ExK::Chamada(f, args) => {
            usos_ex(f, u);
            args.iter().for_each(|x| usos_ex(x, u));
        }
        ExK::Ternario(c, a, b) => {
            usos_ex(c, u);
            usos_ex(a, u);
            usos_ex(b, u);
        }
        ExK::Nativa(_, args) => args.iter().for_each(|x| usos_ex(x, u)),
        ExK::TextoDe(a) => usos_ex(a, u),
        _ => {}
    }
}

fn usos(sts: &[St], u: &mut Usos) {
    for s in sts {
        match &s.k {
            StK::Var(d, _) => {
                for (n, v) in d {
                    match v {
                        Some(v) => {
                            u.valores.push((n.clone(), v.clone()));
                            usos_ex(v, u);
                        }
                        None => {
                            u.fora.insert(n.clone());
                        }
                    }
                }
            }
            StK::Atrib(alvo, op, v) => {
                if let ExK::Nome(n) = &alvo.k {
                    let valor = if op.is_empty() {
                        v.clone()
                    } else {
                        ex(
                            ExK::Binaria(op, Box::new(alvo.clone()), Box::new(v.clone())),
                            v.span,
                        )
                    };
                    u.valores.push((n.clone(), valor));
                }
                usos_ex(alvo, u);
                usos_ex(v, u);
            }
            StK::Incr(..) | StK::Sustar | StK::Continua => {}
            StK::Expr(e) | StK::Falhar(e) | StK::Retorna(Some(e)) => usos_ex(e, u),
            StK::Retorna(None) => {}
            StK::Escreva(args, _) => args.iter().for_each(|x| usos_ex(x, u)),
            StK::Se(c, a, b) => {
                usos_ex(c, u);
                usos(a, u);
                if let Some(b) = b {
                    usos(b, u);
                }
            }
            StK::Enquanto(c, corpo) | StK::Fazer(corpo, c) => {
                usos_ex(c, u);
                usos(corpo, u);
            }
            StK::ParaCada(n, col, corpo) => {
                u.fora.insert(n.clone());
                usos_ex(col, u);
                usos(corpo, u);
            }
            StK::Para(i, c, p, corpo) => {
                for x in [i, p].into_iter().flatten() {
                    usos(std::slice::from_ref(x), u);
                }
                if let Some(c) = c {
                    usos_ex(c, u);
                }
                usos(corpo, u);
            }
            StK::Escolha(v, casos, p) => {
                usos_ex(v, u);
                for (vs, c, _) in casos {
                    vs.iter().for_each(|x| usos_ex(x, u));
                    usos(c, u);
                }
                if let Some(p) = p {
                    usos(p, u);
                }
            }
            StK::Funcao(n, params, corpo, _) => {
                u.fora.insert(n.clone());
                u.fora.extend(params.iter().map(|p| p.nome.clone()));
                usos(corpo, u);
            }
            StK::Classe(c) => {
                u.fora.insert(c.nome.clone());
                for m in &c.metodos {
                    u.fora.extend(m.params.iter().map(|p| p.nome.clone()));
                    usos(&m.corpo, u);
                }
            }
            StK::Tente(a, b, c) => {
                usos(a, u);
                if let Some((n, b)) = b {
                    u.fora.extend(n.iter().cloned());
                    usos(b, u);
                }
                if let Some(c) = c {
                    usos(c, u);
                }
            }
            StK::Bloco(c) | StK::Varias(c) => usos(c, u),
            StK::ParaDe(n, a, b, p, corpo) => {
                u.fora.insert(n.clone());
                usos_ex(a, u);
                usos_ex(b, u);
                if let Some(p) = p {
                    usos_ex(p, u);
                }
                usos(corpo, u);
            }
        }
    }
}

/// As variáveis que só guardam inteiros: toda declaração e toda atribuição
/// dão uma conta de `+`, `-`, `*`, `\\` ou `%` entre inteiros literais e
/// outras variáveis assim. Para elas o tradutor não precisa da conversão da
/// outra linguagem ao escrever nem ao somar.
fn inteiras(programa: &[St]) -> HashSet<String> {
    fn inteira(e: &Ex, c: &HashSet<String>) -> bool {
        match &e.k {
            ExK::Numero(n) => n.bytes().all(|b| b.is_ascii_digit()),
            ExK::Nome(n) => c.contains(n),
            ExK::Unaria("-", a) => inteira(a, c),
            ExK::Binaria("+" | "-" | "*" | "\\" | "%", a, b) => inteira(a, c) && inteira(b, c),
            _ => false,
        }
    }
    let mut u = Usos::default();
    usos(programa, &mut u);
    let mut c: HashSet<String> = u
        .valores
        .iter()
        .map(|(n, _)| n.clone())
        .filter(|n| !u.fora.contains(n))
        .collect();
    loop {
        let fora: Vec<String> = u
            .valores
            .iter()
            .filter(|(n, v)| c.contains(n) && !inteira(v, &c))
            .map(|(n, _)| n.clone())
            .collect();
        if fora.is_empty() {
            return c;
        }
        for n in fora {
            c.remove(&n);
        }
    }
}

/// Procura funções anônimas dentro de uma expressão e coleta os corpos delas.
fn coletar_ex(e: &Ex, em: &mut Emissor) {
    match &e.k {
        ExK::Funcao(_, corpo) => coletar(corpo, em),
        ExK::Vetor(v) => v.iter().for_each(|x| coletar_ex(x, em)),
        ExK::Dicionario(p) => p.iter().for_each(|(k, v)| {
            coletar_ex(k, em);
            coletar_ex(v, em);
        }),
        ExK::Binaria(_, a, b) | ExK::Indice(a, b) => {
            coletar_ex(a, em);
            coletar_ex(b, em);
        }
        ExK::Unaria(_, a) | ExK::Membro(a, _) | ExK::TipoDe(a) | ExK::Novo(a) => coletar_ex(a, em),
        ExK::Chamada(f, args) => {
            coletar_ex(f, em);
            args.iter().for_each(|x| coletar_ex(x, em));
        }
        ExK::Ternario(c, a, b) => {
            coletar_ex(c, em);
            coletar_ex(a, em);
            coletar_ex(b, em);
        }
        ExK::Nativa(_, args) => args.iter().for_each(|x| coletar_ex(x, em)),
        ExK::TextoDe(a) => coletar_ex(a, em),
        _ => {}
    }
}

fn coletar(sts: &[St], em: &mut Emissor) {
    for s in sts {
        match &s.k {
            StK::Var(d, _) => d
                .iter()
                .flat_map(|(_, v)| v)
                .for_each(|v| coletar_ex(v, em)),
            StK::Expr(e) | StK::Falhar(e) | StK::Retorna(Some(e)) => coletar_ex(e, em),
            StK::Escreva(args, _) => args.iter().for_each(|x| coletar_ex(x, em)),
            StK::Classe(c) => {
                let mut campos = Vec::new();
                for m in &c.metodos {
                    campos_isto(&m.corpo, &mut campos);
                }
                em.classes.insert(
                    c.nome.clone(),
                    InfoClasse {
                        g: nome_gandr(&c.nome),
                        pai: c.pai.clone(),
                        metodos: c.metodos.iter().map(|m| m.nome.clone()).collect(),
                        campos,
                    },
                );
                for m in &c.metodos {
                    coletar(&m.corpo, em);
                }
            }
            StK::Funcao(n, _, corpo, _) => {
                em.funcoes.insert(n.clone());
                coletar(corpo, em);
            }
            StK::Atrib(alvo, _, v) => {
                if let ExK::Nome(n) = &alvo.k {
                    em.reatribuidas.insert(n.clone());
                }
                coletar_ex(v, em);
            }
            StK::Incr(alvo, _) => {
                if let ExK::Nome(n) = &alvo.k {
                    em.reatribuidas.insert(n.clone());
                }
            }
            StK::Se(_, a, b) => {
                coletar(a, em);
                if let Some(b) = b {
                    coletar(b, em);
                }
            }
            StK::Enquanto(_, c)
            | StK::Fazer(c, _)
            | StK::ParaCada(_, _, c)
            | StK::ParaDe(_, _, _, _, c)
            | StK::Bloco(c)
            | StK::Varias(c) => coletar(c, em),
            StK::Para(i, _, p, c) => {
                if let Some(i) = i {
                    coletar(std::slice::from_ref(i), em);
                }
                if let Some(p) = p {
                    coletar(std::slice::from_ref(p), em);
                }
                coletar(c, em);
            }
            StK::Escolha(_, casos, p) => {
                for (_, c, _) in casos {
                    coletar(c, em);
                }
                if let Some(p) = p {
                    coletar(p, em);
                }
            }
            StK::Tente(a, b, c) => {
                coletar(a, em);
                if let Some((_, b)) = b {
                    coletar(b, em);
                }
                if let Some(c) = c {
                    coletar(c, em);
                }
            }
            _ => {}
        }
    }
}

/// Nome de um membro (campo ou método): `construtor` fica como está.
fn nome_membro(m: &str) -> String {
    if gandr_diagnosticos::sem_acentos(m) == "construtor" {
        "construtor".to_string()
    } else {
        nome_gandr(m)
    }
}

/// O corpo tem algum `retorna` com valor (fora de funções anônimas).
fn retorna_valor(sts: &[St]) -> bool {
    sts.iter().any(|s| match &s.k {
        StK::Retorna(Some(_)) => true,
        StK::Se(_, a, b) => retorna_valor(a) || b.as_deref().is_some_and(retorna_valor),
        StK::Enquanto(_, c)
        | StK::Fazer(c, _)
        | StK::ParaCada(_, _, c)
        | StK::ParaDe(_, _, _, _, c)
        | StK::Bloco(c)
        | StK::Varias(c)
        | StK::Para(_, _, _, c) => retorna_valor(c),
        StK::Escolha(_, casos, p) => {
            casos.iter().any(|(_, c, _)| retorna_valor(c))
                || p.as_deref().is_some_and(retorna_valor)
        }
        StK::Tente(a, b, c) => {
            retorna_valor(a)
                || b.as_ref().is_some_and(|(_, b)| retorna_valor(b))
                || c.as_deref().is_some_and(retorna_valor)
        }
        _ => false,
    })
}

fn campos_isto(sts: &[St], campos: &mut Vec<String>) {
    for s in sts {
        match &s.k {
            StK::Atrib(alvo, _, _) => {
                if let ExK::Membro(obj, nome) = &alvo.k {
                    if matches!(obj.k, ExK::Isto) && !campos.contains(nome) {
                        campos.push(nome.clone());
                    }
                }
            }
            StK::Se(_, a, b) => {
                campos_isto(a, campos);
                if let Some(b) = b {
                    campos_isto(b, campos);
                }
            }
            StK::Enquanto(_, c)
            | StK::Fazer(c, _)
            | StK::ParaCada(_, _, c)
            | StK::ParaDe(_, _, _, _, c)
            | StK::Bloco(c)
            | StK::Varias(c)
            | StK::Para(_, _, _, c) => campos_isto(c, campos),
            StK::Escolha(_, casos, p) => {
                for (_, c, _) in casos {
                    campos_isto(c, campos);
                }
                if let Some(p) = p {
                    campos_isto(p, campos);
                }
            }
            StK::Tente(a, b, c) => {
                campos_isto(a, campos);
                if let Some((_, b)) = b {
                    campos_isto(b, campos);
                }
                if let Some(c) = c {
                    campos_isto(c, campos);
                }
            }
            _ => {}
        }
    }
}

pub fn traduzir(nome: &str, texto: &str) -> Traducao {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let mut a = Analisador {
        c: Cursor::new(lex.tokens, false),
    };
    a.c.diags = lex.diagnosticos;
    let programa = a.programa();
    emitir(crate::Dialeto::Compat, nome, &programa, a.c.diags)
}

/// Emite o código Gandr de um programa já analisado na árvore da outra linguagem.
/// Serve aos dialetos dinâmicos (outra linguagem, Pituguês, Potigol, Prisma, Tenda e
/// Guarani), que produzem esta mesma árvore.
pub(crate) fn emitir(
    d: crate::Dialeto,
    nome: &str,
    programa: &[St],
    mut diags: Vec<Diagnostico>,
) -> Traducao {
    if diags.iter().any(|d| d.eh_erro()) {
        return Traducao {
            codigo: String::new(),
            diagnosticos: diags,
            mapa_linhas: Vec::new(),
        };
    }
    let mut em = Emissor {
        s: Saida::new(),
        diags: Vec::new(),
        classes: HashMap::new(),
        funcoes: HashSet::new(),
        reatribuidas: HashSet::new(),
        inteiras: inteiras(programa),
        tipos: vec![HashMap::new()],
        avisos_dados: HashSet::new(),
    };
    coletar(programa, &mut em);
    let tem_qualquer = d == crate::Dialeto::Compat || usa_qualquer(programa, &em);
    if tem_qualquer {
        let msg = if d == crate::Dialeto::Compat {
            "as variáveis da outra linguagem viram `qualquer` no Gandr".to_string()
        } else {
            format!(
                "as variáveis sem tipo do {} viram `qualquer` no Gandr",
                d.nome()
            )
        };
        em.diags.push(
            Diagnostico::aviso("W0156", msg)
                .em(Span { inicio: 0, fim: 0 }, "no programa inteiro")
                .sugerindo(
                    "ao migrar, declare o tipo de cada variável, como `var idade: inteiro = 0`",
                ),
        );
    }
    em.instrucoes(programa);
    diags.append(&mut em.diags);
    let comentario = crate::comentario_inicial(d, nome);
    let (codigo, mapa_linhas) = em.s.concluir(&[], &comentario);
    if diags.iter().any(|x| x.eh_erro()) {
        return Traducao {
            codigo: String::new(),
            diagnosticos: diags,
            mapa_linhas: Vec::new(),
        };
    }
    Traducao {
        codigo,
        diagnosticos: diags,
        mapa_linhas,
    }
}

/// Alguma variável do programa vai virar `qualquer` (declarada com um valor
/// que não é só de inteiros, ou sem valor).
fn usa_qualquer(programa: &[St], em: &Emissor) -> bool {
    let mut u = Usos::default();
    usos(programa, &mut u);
    u.valores
        .iter()
        .any(|(n, _)| !em.inteiras.contains(n) && !em.classes.contains_key(n))
        || programa
            .iter()
            .any(|s| matches!(&s.k, StK::Var(d, _) if d.iter().any(|(_, v)| v.is_none())))
}
