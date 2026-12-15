//! Tradutor do Pituguês (`.pitu`, `.pitugues`): a outra linguagem com a sintaxe do
//! Python, em que a indentação marca os blocos.
//!
//! O analisador léxico é o comum (com `#` como comentário) e os blocos vêm
//! das marcas de recuo de [`crate::recuo`]. As expressões e as atribuições
//! são as da outra linguagem, então a árvore é a mesma da outra linguagem e o emissor também.
//!
//! Como no Python, `x = 1` declara a variável na primeira atribuição. O
//! tradutor descobre essas declarações depois da análise (veja
//! [`declarar_corpo`]): a primeira atribuição no corpo vira `var`; se ela
//! fica dentro de um bloco (um `se`, um laço), a declaração sobe para antes
//! desse bloco, porque no Gandr a variável de um bloco não existe fora dele.

use crate::cursor::{Cursor, Falha, R};
use crate::compat::{emitir, ex, juntar, Analisador, Classe, Ex, ExK, Metodo, ParamD, St, StK};
use crate::lexico::{self, Config, Tok, TokK, FIM_RECUO, RECUO};
use crate::{recuo, Dialeto, Traducao};
use gandr_diagnosticos::Span;
use std::collections::HashSet;

const CONFIG: Config = Config {
    comentario_chaves: false,
    comentario_cerquilha: true,
    comentario_barras: true,
    comentario_bloco: false,
    escapes: true,
    aspas_simples_caractere: false,
    aspas_simples: true,
    texto_multilinha: false,
    operadores: &[
        "**=", "**", "+=", "-=", "*=", "/=", "%=", "==", "!=", "<=", ">=", "<<", ">>", "->", "+",
        "-", "*", "/", "\\", "%", "=", "<", ">", "(", ")", "[", "]", "{", "}", ",", ";", ":", ".",
        "&", "|", "^", "~", "!",
    ],
};

pub fn traduzir(nome: &str, texto: &str) -> Traducao {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let mut diags = lex.diagnosticos;
    let toks = recuo::com_blocos(lex.tokens, texto, &mut diags);
    let toks = textos_f(toks)
        .into_iter()
        .map(|mut t| {
            if let TokK::Nome(n) = &t.k {
                let novo = match n.as_str() {
                    "Verdadeiro" => Some("verdadeiro"),
                    "Falso" => Some("falso"),
                    "Nulo" => Some("nulo"),
                    _ => None,
                };
                if let Some(novo) = novo {
                    t.k = TokK::Nome(novo.into());
                }
            }
            t
        })
        .collect();
    let mut p = Pit {
        a: Analisador {
            c: Cursor::new(toks, false),
        },
    };
    p.a.c.diags = diags;
    let mut programa = p.instrucoes(true);
    declarar_implicitas(&mut programa);
    let mut diags = p.a.c.diags;
    ordenar(&mut diags);
    emitir(Dialeto::Pitugues, nome, &programa, diags)
}

/// `intervalo(fim)`, `intervalo(início, fim)` ou `intervalo(início, fim,
/// passo)`, como o `range` do Python: o fim fica de fora. Vira o `para` com
/// fim incluído, um passo antes do fim (um depois, com passo negativo).
fn intervalo(e: &Ex) -> Option<(Ex, Ex, Option<Ex>)> {
    let ExK::Chamada(f, args) = &e.k else {
        return None;
    };
    if !matches!(&f.k, ExK::Nome(n) if n == "intervalo") {
        return None;
    }
    let num = |n: &str| ex(ExK::Numero(n.into()), e.span);
    let (ini, fim, passo) = match args.as_slice() {
        [fim] => (num("0"), fim.clone(), None),
        [ini, fim] => (ini.clone(), fim.clone(), None),
        [ini, fim, passo] => (ini.clone(), fim.clone(), Some(passo.clone())),
        _ => return None,
    };
    let negativo = matches!(passo.as_ref().map(|p| &p.k), Some(ExK::Unaria("-", _)))
        || matches!(passo.as_ref().map(|p| &p.k), Some(ExK::Numero(n)) if n.starts_with('-'));
    let ajuste = if negativo { "+" } else { "-" };
    let fim = match &fim.k {
        ExK::Numero(n) if n.parse::<i64>().is_ok() => {
            let v = n.parse::<i64>().unwrap_or(0);
            num(&(if negativo { v + 1 } else { v - 1 }).to_string())
        }
        _ => ex(
            ExK::Binaria(ajuste, Box::new(fim.clone()), Box::new(num("1"))),
            fim.span,
        ),
    };
    Some((ini, fim, passo))
}

/// Os erros do recuo e os da análise saem em passos diferentes; o aluno
/// lê melhor na ordem do arquivo.
pub(crate) fn ordenar(diags: &mut [gandr_diagnosticos::Diagnostico]) {
    diags.sort_by_key(|d| d.rotulos.first().map_or(0, |r| r.span.inicio));
}

/// `f"Olá, {nome}"`: o `f` colado no texto vira interpolação `${nome}`.
fn textos_f(toks: Vec<Tok>) -> Vec<Tok> {
    let mut saida: Vec<Tok> = Vec::with_capacity(toks.len());
    let mut it = toks.into_iter().peekable();
    while let Some(t) = it.next() {
        let eh_f = matches!(&t.k, TokK::Nome(n) if n == "f" || n == "F");
        if eh_f {
            if let Some(prox) = it.peek() {
                if let TokK::Texto(s) = &prox.k {
                    if prox.span.inicio == t.span.fim {
                        let s = converter_f(s);
                        let span = juntar(t.span, prox.span);
                        let linha = t.linha;
                        it.next();
                        saida.push(Tok {
                            k: TokK::Texto(s),
                            span,
                            linha,
                        });
                        continue;
                    }
                }
            }
        }
        saida.push(t);
    }
    saida
}

fn converter_f(s: &str) -> String {
    let mut out = String::new();
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        match cs[i] {
            '{' if cs.get(i + 1) == Some(&'{') => {
                out.push('{');
                i += 2;
            }
            '}' if cs.get(i + 1) == Some(&'}') => {
                out.push('}');
                i += 2;
            }
            '{' => {
                out.push_str("${");
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

struct Pit {
    a: Analisador,
}

fn st(k: StK, linha: u32, span: Span) -> St {
    St { k, linha, span }
}

impl Pit {
    fn c(&mut self) -> &mut Cursor {
        &mut self.a.c
    }

    fn kw(&self) -> String {
        match &self.a.c.tok().k {
            TokK::Nome(n) => gandr_diagnosticos::sem_acentos(n),
            _ => String::new(),
        }
    }

    fn instrucoes(&mut self, topo: bool) -> Vec<St> {
        let mut v = Vec::new();
        loop {
            self.c().pular_nl();
            if self.a.c.no_fim() || (!topo && self.a.c.op(FIM_RECUO)) {
                break;
            }
            if self.a.c.op(FIM_RECUO) {
                // sobra de um erro anterior
                self.c().avancar();
                continue;
            }
            match self.instrucao() {
                Ok(s) => v.push(s),
                Err(Falha) => {
                    if self.a.c.demais_erros() {
                        break;
                    }
                    self.sincronizar();
                }
            }
        }
        v
    }

    /// Depois de um erro: pula o resto da linha e, se um bloco recuado vem
    /// em seguida, pula o bloco inteiro (ele pertencia à linha com erro).
    fn sincronizar(&mut self) {
        while !self.a.c.eh_nl() && !self.a.c.no_fim() && !self.a.c.op(FIM_RECUO) {
            if self.a.c.op(RECUO) {
                break;
            }
            self.c().avancar();
        }
        self.c().pular_nl();
        if self.a.c.op(RECUO) {
            let mut nivel = 0usize;
            loop {
                if self.a.c.no_fim() {
                    break;
                }
                if self.a.c.op(RECUO) {
                    nivel += 1;
                } else if self.a.c.op(FIM_RECUO) {
                    nivel -= 1;
                    if nivel == 0 {
                        self.c().avancar();
                        break;
                    }
                }
                self.c().avancar();
            }
        }
    }

    /// `:` e o bloco recuado nas linhas seguintes, ou uma instrução na mesma linha.
    fn bloco(&mut self) -> R<(Vec<St>, u32)> {
        self.c().esperar_op(":")?;
        if !self.a.c.eh_nl() {
            let s = self.instrucao()?;
            let l = s.linha;
            return Ok((vec![s], l));
        }
        self.c().pular_nl();
        if !self.a.c.op(RECUO) {
            return Err(self.c().esperava("um bloco recuado na linha seguinte"));
        }
        self.c().avancar();
        let v = self.instrucoes(false);
        let fim = self.ultima_linha();
        if !self.c().aceitar_op(FIM_RECUO) && !self.a.c.no_fim() {
            return Err(self.c().esperava("o fim do bloco"));
        }
        Ok((v, fim))
    }

    /// Linha do último token antes do atual (fim de um bloco).
    fn ultima_linha(&self) -> u32 {
        let c = &self.a.c;
        let mut i = c.i;
        while i > 0 {
            i -= 1;
            if !matches!(c.toks[i].k, TokK::NovaLinha) {
                return c.toks[i].linha;
            }
        }
        c.linha()
    }

    fn fim(&mut self) -> R<()> {
        if self.c().aceitar_op(";")
            || self.a.c.eh_nl()
            || self.a.c.op(FIM_RECUO)
            || self.a.c.no_fim()
        {
            Ok(())
        } else {
            Err(self.c().esperava("o fim da linha"))
        }
    }

    /// Há `palavra` depois das quebras de linha?
    fn adiante(&self, palavra: &str) -> Option<usize> {
        let mut k = 0;
        while matches!(self.a.c.ver(k).k, TokK::NovaLinha) {
            k += 1;
        }
        self.a.c.eh_em(k, palavra).then_some(k)
    }

    fn pular_ate(&mut self, k: usize) {
        for _ in 0..k {
            self.c().avancar();
        }
    }

    /// Uma expressão, com o `se` do Python como expressão:
    /// `valor se condição senão outro`.
    fn expr(&mut self) -> R<Ex> {
        let e = self.a.expressao()?;
        self.talvez_ternario(e)
    }

    fn talvez_ternario(&mut self, e: Ex) -> R<Ex> {
        if !self.a.c.eh("se") {
            return Ok(e);
        }
        self.c().avancar();
        let cond = self.a.expressao()?;
        self.c().esperar("senao", "senão")?;
        let outro = self.expr()?;
        let span = juntar(e.span, outro.span);
        Ok(ex(
            ExK::Ternario(Box::new(cond), Box::new(e), Box::new(outro)),
            span,
        ))
    }

    fn argumentos(&mut self) -> R<Vec<Ex>> {
        self.c().esperar_op("(")?;
        let mut args = Vec::new();
        if !self.a.c.op(")") {
            args.push(self.expr()?);
            while self.c().aceitar_op(",") {
                args.push(self.expr()?);
            }
        }
        self.c().esperar_op(")")?;
        Ok(args)
    }

    fn parametros(&mut self) -> R<Vec<ParamD>> {
        self.c().esperar_op("(")?;
        let mut v = Vec::new();
        while !self.a.c.op(")") {
            let (nome, _) = self.c().nome()?;
            if self.c().aceitar_op(":") {
                self.a.pular_tipo()?;
            }
            let padrao = if self.c().aceitar_op("=") {
                Some(self.a.expressao()?)
            } else {
                None
            };
            v.push(ParamD { nome, padrao });
            if !self.c().aceitar_op(",") {
                break;
            }
        }
        self.c().esperar_op(")")?;
        if self.c().aceitar_op("->") {
            self.a.pular_tipo()?;
        }
        Ok(v)
    }

    fn se(&mut self) -> R<St> {
        let linha = self.a.c.linha();
        let span = self.a.c.span();
        self.c().avancar();
        let cond = self.a.expressao()?;
        let (entao, _) = self.bloco()?;
        let senao = if let Some(k) = self.adiante("senaose") {
            self.pular_ate(k);
            Some(vec![self.se()?])
        } else if let Some(k) = self.adiante("senao") {
            if self.a.c.eh_em(k + 1, "se") {
                self.pular_ate(k + 1);
                Some(vec![self.se()?])
            } else {
                self.pular_ate(k + 1);
                Some(self.bloco()?.0)
            }
        } else {
            None
        };
        Ok(st(StK::Se(cond, entao, senao), linha, span))
    }

    fn instrucao(&mut self) -> R<St> {
        let linha = self.a.c.linha();
        let span = self.a.c.span();
        if self.a.c.op(RECUO) {
            let s = self.a.c.span();
            self.a.c.diags.push(
                gandr_diagnosticos::Diagnostico::erro("E1511", "indentação inesperada")
                    .em(s, "esta linha está mais recuada que a anterior")
                    .sugerindo(
                        "só recue a linha que vem depois de outra terminada em `:` (como `se x > 0:`)",
                    ),
            );
            self.c().avancar();
            let _ = self.instrucoes(false);
            self.c().aceitar_op(FIM_RECUO);
            return Err(Falha);
        }
        let palavra = self.kw();
        let k = match palavra.as_str() {
            "var" | "variavel" | "const" | "constante" | "fixo" => {
                let constante = !matches!(palavra.as_str(), "var" | "variavel");
                self.c().avancar();
                let mut nomes = vec![self.c().nome()?.0];
                while self.c().aceitar_op(",") {
                    nomes.push(self.c().nome()?.0);
                }
                if self.c().aceitar_op(":") {
                    self.a.pular_tipo()?;
                }
                let mut valores = Vec::new();
                if self.c().aceitar_op("=") {
                    valores.push(self.expr()?);
                    while self.c().aceitar_op(",") {
                        valores.push(self.expr()?);
                    }
                }
                let n = nomes.len();
                if valores.len() > 1 && valores.len() != n {
                    return Err(self.c().esperava("um valor para cada variável"));
                }
                let decl = nomes
                    .into_iter()
                    .enumerate()
                    .map(|(i, nome)| {
                        let v = if valores.len() == n {
                            Some(valores[i].clone())
                        } else if valores.len() == 1 && i == n - 1 {
                            Some(valores[0].clone())
                        } else {
                            None
                        };
                        (nome, v)
                    })
                    .collect();
                StK::Var(decl, constante)
            }
            "escreva" | "imprima" | "escrever" | "imprimir" if self.a.c.ver(1).eh_op("(") => {
                self.c().avancar();
                StK::Escreva(self.argumentos()?, true)
            }
            "se" => return self.se(),
            "enquanto" => {
                self.c().avancar();
                let cond = self.a.expressao()?;
                let (corpo, _) = self.bloco()?;
                return Ok(st(StK::Enquanto(cond, corpo), linha, span));
            }
            "para" => {
                self.c().avancar();
                self.c().aceitar("cada");
                let (var, _) = self.c().nome()?;
                if self.c().aceitar("de") {
                    let ini = self.a.expressao()?;
                    self.c().esperar("ate", "até")?;
                    let fim = self.a.expressao()?;
                    let passo = if self.c().aceitar("passo") {
                        Some(self.a.expressao()?)
                    } else {
                        None
                    };
                    let (corpo, _) = self.bloco()?;
                    return Ok(st(StK::ParaDe(var, ini, fim, passo, corpo), linha, span));
                }
                self.c().esperar("em", "em")?;
                let colecao = self.a.expressao()?;
                let (corpo, _) = self.bloco()?;
                if let Some((ini, fim, passo)) = intervalo(&colecao) {
                    return Ok(st(StK::ParaDe(var, ini, fim, passo, corpo), linha, span));
                }
                return Ok(st(StK::ParaCada(var, colecao, corpo), linha, span));
            }
            "fazer" | "faca" => {
                self.c().avancar();
                let (corpo, _) = self.bloco()?;
                self.c().pular_nl();
                self.c().esperar("enquanto", "enquanto")?;
                let cond = self.a.expressao()?;
                StK::Fazer(corpo, cond)
            }
            "escolha" | "escolher" => {
                self.c().avancar();
                let valor = self.a.expressao()?;
                self.c().esperar_op(":")?;
                self.c().pular_nl();
                if !self.c().aceitar_op(RECUO) {
                    return Err(self.c().esperava("os casos num bloco recuado"));
                }
                let mut casos: Vec<(Vec<Ex>, Vec<St>, u32)> = Vec::new();
                let mut padrao = None;
                loop {
                    self.c().pular_nl();
                    if self.c().aceitar_op(FIM_RECUO) || self.a.c.no_fim() {
                        break;
                    }
                    let linha_caso = self.a.c.linha();
                    if self.c().aceitar("padrao") {
                        padrao = Some(self.bloco()?.0);
                        continue;
                    }
                    self.c().esperar("caso", "caso")?;
                    let mut valores = vec![self.a.expressao()?];
                    while self.c().aceitar_op(",") {
                        valores.push(self.a.expressao()?);
                    }
                    let (corpo, _) = self.bloco()?;
                    casos.push((valores, corpo, linha_caso));
                }
                return Ok(st(StK::Escolha(valor, casos, padrao), linha, span));
            }
            "retorna" | "retorne" | "retornar" => {
                self.c().avancar();
                let v = if self.a.c.op(";")
                    || self.a.c.eh_nl()
                    || self.a.c.op(FIM_RECUO)
                    || self.a.c.no_fim()
                {
                    None
                } else {
                    Some(self.expr()?)
                };
                StK::Retorna(v)
            }
            "sustar" | "quebrar" | "quebre" | "pausa" | "pare" => {
                self.c().avancar();
                StK::Sustar
            }
            "continua" | "continuar" | "continue" => {
                self.c().avancar();
                StK::Continua
            }
            "passe" | "passar" => {
                self.c().avancar();
                StK::Varias(Vec::new())
            }
            "falhar" | "levantar" => {
                self.c().avancar();
                StK::Falhar(self.a.expressao()?)
            }
            "funcao" if matches!(self.a.c.ver(1).k, TokK::Nome(_)) => {
                self.c().avancar();
                let (nome, _) = self.c().nome()?;
                let params = self.parametros()?;
                let (corpo, linha_fim) = self.bloco()?;
                return Ok(st(StK::Funcao(nome, params, corpo, linha_fim), linha, span));
            }
            "classe" => return self.classe(),
            "tente" | "tentar" => {
                self.c().avancar();
                let (corpo, _) = self.bloco()?;
                let mut pegue = None;
                let mut finalmente = None;
                if let Some(k) = self.adiante("pegue").or_else(|| self.adiante("pegar")) {
                    self.pular_ate(k + 1);
                    let mut nome = None;
                    if self.c().aceitar_op("(") {
                        nome = Some(self.c().nome()?.0);
                        self.c().esperar_op(")")?;
                    } else if matches!(self.a.c.tok().k, TokK::Nome(_)) {
                        nome = Some(self.c().nome()?.0);
                    }
                    let (b, _) = self.bloco()?;
                    pegue = Some((nome, b));
                }
                if let Some(k) = self.adiante("finalmente") {
                    self.pular_ate(k + 1);
                    finalmente = Some(self.bloco()?.0);
                }
                return Ok(st(StK::Tente(corpo, pegue, finalmente), linha, span));
            }
            "importar" | "importe" | "de" | "tendo" | "interface" => {
                self.c().erro(
                    "E1506",
                    format!("`{palavra}` do Pituguês ainda não é traduzido para Gandr"),
                    span,
                    "recurso não suportado",
                );
                return Err(Falha);
            }
            _ => match self.a.simples()?.k {
                StK::Atrib(alvo, op, v) => StK::Atrib(alvo, op, self.talvez_ternario(v)?),
                outro => outro,
            },
        };
        self.fim()?;
        Ok(st(k, linha, span))
    }

    fn classe(&mut self) -> R<St> {
        let linha = self.a.c.linha();
        let span = self.a.c.span();
        self.c().avancar();
        let (nome, _) = self.c().nome()?;
        let mut pai = None;
        if self.c().aceitar_op("(") {
            if !self.a.c.op(")") {
                pai = Some(self.c().nome()?.0);
                if self.a.c.op(",") {
                    let s = self.a.c.span();
                    self.c().erro(
                        "E1506",
                        "herança de mais de uma classe não existe no Gandr",
                        s,
                        "recurso não suportado",
                    );
                    return Err(Falha);
                }
            }
            self.c().esperar_op(")")?;
        } else if self.c().aceitar("herda") {
            pai = Some(self.c().nome()?.0);
        }
        self.c().esperar_op(":")?;
        self.c().pular_nl();
        if !self.c().aceitar_op(RECUO) {
            return Err(self.c().esperava("o corpo da classe num bloco recuado"));
        }
        let mut metodos: Vec<Metodo> = Vec::new();
        let mut iniciais: Vec<St> = Vec::new();
        loop {
            self.c().pular_nl();
            if self.a.c.op(FIM_RECUO) || self.a.c.no_fim() {
                break;
            }
            let linha_m = self.a.c.linha();
            let span_m = self.a.c.span();
            if self.c().aceitar("passe") {
                continue;
            }
            self.c().aceitar("funcao");
            let (mnome, sn) = self.c().nome()?;
            if self.a.c.op(":") || self.a.c.op("=") {
                // campo: `nome: tipo` ou `nome = valor`
                if self.c().aceitar_op(":") {
                    self.a.pular_tipo()?;
                }
                if self.c().aceitar_op("=") {
                    let v = self.a.expressao()?;
                    let alvo = ex(ExK::Membro(Box::new(ex(ExK::Isto, sn)), mnome.clone()), sn);
                    iniciais.push(st(StK::Atrib(alvo, "", v), linha_m, span_m));
                }
                self.fim()?;
                continue;
            }
            let mut params = self.parametros()?;
            if params.first().is_some_and(|p| p.nome == "isto") {
                params.remove(0);
            }
            let (corpo, linha_fim) = self.bloco()?;
            metodos.push(Metodo {
                nome: mnome,
                params,
                corpo,
                linha: linha_m,
                linha_fim,
            });
        }
        let linha_fim = self.ultima_linha();
        self.c().aceitar_op(FIM_RECUO);
        if !iniciais.is_empty() {
            match metodos
                .iter_mut()
                .find(|m| gandr_diagnosticos::sem_acentos(&m.nome) == "construtor")
            {
                Some(m) => {
                    let mut corpo = iniciais;
                    corpo.append(&mut m.corpo);
                    m.corpo = corpo;
                }
                None => metodos.insert(
                    0,
                    Metodo {
                        nome: "construtor".into(),
                        params: Vec::new(),
                        corpo: iniciais,
                        linha,
                        linha_fim: linha,
                    },
                ),
            }
        }
        Ok(st(
            StK::Classe(Classe {
                nome,
                pai,
                metodos,
                linha_fim,
            }),
            linha,
            span,
        ))
    }
}

// ----------------------------------------------------------------------
// Declarações implícitas (`x = 1` declara `x`)
// ----------------------------------------------------------------------

/// Transforma a primeira atribuição de cada nome novo do programa num
/// `var` (os dialetos sem declaração: Pituguês, Prisma e Tenda).
pub(crate) fn declarar_implicitas(programa: &mut Vec<St>) {
    let mut globais = HashSet::new();
    nomes_do_topo(programa, &mut globais);
    let mut conhecidos = HashSet::new();
    declarar_corpo(programa, &mut conhecidos, &HashSet::new(), &globais);
}

/// Nomes atribuídos no programa fora de funções e classes, mais os nomes
/// das funções e das classes: são as variáveis globais.
fn nomes_do_topo(sts: &[St], saida: &mut HashSet<String>) {
    for s in sts {
        match &s.k {
            StK::Funcao(n, ..) => {
                saida.insert(n.clone());
            }
            StK::Classe(c) => {
                saida.insert(c.nome.clone());
            }
            _ => {
                let mut v = Vec::new();
                atribuidos(std::slice::from_ref(s), &mut v);
                saida.extend(v);
            }
        }
    }
}

/// Nomes que recebem `=` (ou são declarados) nas instruções, em ordem, sem
/// entrar em funções e classes.
fn atribuidos(sts: &[St], v: &mut Vec<String>) {
    for s in sts {
        match &s.k {
            StK::Atrib(alvo, "", _) => {
                if let ExK::Nome(n) = &alvo.k {
                    if !v.contains(n) {
                        v.push(n.clone());
                    }
                }
            }
            StK::Var(d, _) => {
                for (n, _) in d {
                    if !v.contains(n) {
                        v.push(n.clone());
                    }
                }
            }
            StK::Varias(c) => atribuidos(c, v),
            _ => {
                for b in blocos(s) {
                    atribuidos(b, v);
                }
            }
        }
    }
}

/// Os blocos de instruções dentro de uma instrução (sem funções e classes).
fn blocos(s: &St) -> Vec<&Vec<St>> {
    match &s.k {
        StK::Se(_, a, b) => {
            let mut v = vec![a];
            if let Some(b) = b {
                v.push(b);
            }
            v
        }
        StK::Enquanto(_, c)
        | StK::Fazer(c, _)
        | StK::ParaCada(_, _, c)
        | StK::ParaDe(_, _, _, _, c)
        | StK::Para(_, _, _, c)
        | StK::Bloco(c) => vec![c],
        StK::Escolha(_, casos, p) => {
            let mut v: Vec<&Vec<St>> = casos.iter().map(|c| &c.1).collect();
            if let Some(p) = p {
                v.push(p);
            }
            v
        }
        StK::Tente(a, b, c) => {
            let mut v = vec![a];
            if let Some((_, b)) = b {
                v.push(b);
            }
            if let Some(c) = c {
                v.push(c);
            }
            v
        }
        _ => Vec::new(),
    }
}

fn blocos_mut(s: &mut St) -> Vec<&mut Vec<St>> {
    match &mut s.k {
        StK::Se(_, a, b) => {
            let mut v = vec![a];
            if let Some(b) = b {
                v.push(b);
            }
            v
        }
        StK::Enquanto(_, c)
        | StK::Fazer(c, _)
        | StK::ParaCada(_, _, c)
        | StK::ParaDe(_, _, _, _, c)
        | StK::Para(_, _, _, c)
        | StK::Bloco(c)
        | StK::Varias(c) => vec![c],
        StK::Escolha(_, casos, p) => {
            let mut v: Vec<&mut Vec<St>> = casos.iter_mut().map(|c| &mut c.1).collect();
            if let Some(p) = p {
                v.push(p);
            }
            v
        }
        StK::Tente(a, b, c) => {
            let mut v = vec![a];
            if let Some((_, b)) = b {
                v.push(b);
            }
            if let Some(c) = c {
                v.push(c);
            }
            v
        }
        _ => Vec::new(),
    }
}

/// Transforma a primeira atribuição de cada nome novo num `var`.
///
/// `conhecidos` são os nomes já declarados neste corpo; `de_fora`, os nomes
/// visíveis de fora (globais, vistos de dentro de uma função): atribuir a
/// eles muda a variável de fora, como na outra linguagem.
pub(crate) fn declarar_corpo(
    corpo: &mut Vec<St>,
    conhecidos: &mut HashSet<String>,
    de_fora: &HashSet<String>,
    globais: &HashSet<String>,
) {
    let mut i = 0;
    while i < corpo.len() {
        let novo =
            |n: &str, conhecidos: &HashSet<String>| !conhecidos.contains(n) && !de_fora.contains(n);
        // atribuição simples a um nome novo vira declaração
        let troca = match &corpo[i].k {
            StK::Atrib(alvo, "", v) => match &alvo.k {
                ExK::Nome(n) if novo(n, conhecidos) => Some((n.clone(), v.clone())),
                _ => None,
            },
            _ => None,
        };
        if let Some((n, v)) = troca {
            conhecidos.insert(n.clone());
            corpo[i].k = StK::Var(vec![(n, Some(v))], false);
            i += 1;
            continue;
        }
        match &mut corpo[i].k {
            StK::Var(d, _) => {
                for (n, v) in d.iter_mut() {
                    conhecidos.insert(n.clone());
                    if let Some(v) = v {
                        declarar_ex(v, conhecidos, de_fora, globais);
                    }
                }
                i += 1;
                continue;
            }
            StK::Funcao(n, params, c, _) => {
                conhecidos.insert(n.clone());
                funcao_interna(params, c, conhecidos, de_fora, globais);
                i += 1;
                continue;
            }
            StK::Classe(cl) => {
                conhecidos.insert(cl.nome.clone());
                for m in &mut cl.metodos {
                    funcao_interna(&m.params, &mut m.corpo, conhecidos, de_fora, globais);
                }
                i += 1;
                continue;
            }
            _ => {}
        }
        // nomes atribuídos pela primeira vez dentro de um bloco: declarados antes dele
        let mut dentro = Vec::new();
        for b in blocos(&corpo[i]) {
            atribuidos(b, &mut dentro);
        }
        let faltam: Vec<String> = dentro
            .into_iter()
            .filter(|n| novo(n, conhecidos))
            .filter(|n| !declarado_no_bloco(&corpo[i], n))
            .collect();
        if !faltam.is_empty() {
            let (linha, span) = (corpo[i].linha, corpo[i].span);
            for n in &faltam {
                conhecidos.insert(n.clone());
            }
            let decl = St {
                k: StK::Var(faltam.into_iter().map(|n| (n, None)).collect(), false),
                linha,
                span,
            };
            corpo.insert(i, decl);
            i += 1;
        }
        // as expressões (funções anônimas) e os blocos internos
        expressoes_da_instrucao(&mut corpo[i], conhecidos, de_fora, globais);
        let laco = match &corpo[i].k {
            StK::ParaCada(n, ..) | StK::ParaDe(n, ..) => Some(n.clone()),
            _ => None,
        };
        let pegue = match &corpo[i].k {
            StK::Tente(_, Some((Some(n), _)), _) => Some(n.clone()),
            _ => None,
        };
        let mut internos = conhecidos.clone();
        internos.extend(laco);
        internos.extend(pegue);
        for b in blocos_mut(&mut corpo[i]) {
            let mut k = internos.clone();
            declarar_corpo(b, &mut k, de_fora, globais);
        }
        i += 1;
    }
}

/// O nome é declarado com `var` dentro de algum bloco da instrução (então
/// não precisa subir).
fn declarado_no_bloco(s: &St, n: &str) -> bool {
    blocos(s).iter().any(|b| {
        b.iter().any(|x| match &x.k {
            StK::Var(d, _) => d.iter().any(|(m, _)| m == n),
            _ => declarado_no_bloco(x, n),
        })
    })
}

fn funcao_interna(
    params: &[ParamD],
    corpo: &mut Vec<St>,
    conhecidos: &HashSet<String>,
    de_fora: &HashSet<String>,
    globais: &HashSet<String>,
) {
    let mut fora: HashSet<String> = de_fora.clone();
    fora.extend(globais.iter().cloned());
    fora.extend(conhecidos.iter().cloned());
    let mut locais: HashSet<String> = params.iter().map(|p| p.nome.clone()).collect();
    for p in params {
        fora.remove(&p.nome);
    }
    declarar_corpo(corpo, &mut locais, &fora, globais);
}

fn expressoes_da_instrucao(
    s: &mut St,
    conhecidos: &HashSet<String>,
    de_fora: &HashSet<String>,
    globais: &HashSet<String>,
) {
    let mut f = |e: &mut Ex| declarar_ex(e, conhecidos, de_fora, globais);
    match &mut s.k {
        StK::Expr(e) | StK::Falhar(e) | StK::Retorna(Some(e)) => f(e),
        StK::Atrib(a, _, v) => {
            f(a);
            f(v);
        }
        StK::Escreva(args, _) => args.iter_mut().for_each(f),
        StK::Se(c, ..) | StK::Enquanto(c, _) | StK::Fazer(_, c) | StK::ParaCada(_, c, _) => f(c),
        StK::ParaDe(_, a, b, p, _) => {
            f(a);
            f(b);
            if let Some(p) = p {
                f(p);
            }
        }
        StK::Escolha(v, casos, _) => {
            f(v);
            for (vs, _, _) in casos {
                vs.iter_mut().for_each(&mut f);
            }
        }
        _ => {}
    }
}

/// Funções anônimas dentro de uma expressão também têm corpo próprio.
fn declarar_ex(
    e: &mut Ex,
    conhecidos: &HashSet<String>,
    de_fora: &HashSet<String>,
    globais: &HashSet<String>,
) {
    match &mut e.k {
        ExK::Funcao(params, corpo) => {
            let params = params.clone();
            funcao_interna(&params, corpo, conhecidos, de_fora, globais);
        }
        ExK::Vetor(v) => v
            .iter_mut()
            .for_each(|x| declarar_ex(x, conhecidos, de_fora, globais)),
        ExK::Dicionario(p) => p.iter_mut().for_each(|(k, v)| {
            declarar_ex(k, conhecidos, de_fora, globais);
            declarar_ex(v, conhecidos, de_fora, globais);
        }),
        ExK::Binaria(_, a, b) | ExK::Indice(a, b) => {
            declarar_ex(a, conhecidos, de_fora, globais);
            declarar_ex(b, conhecidos, de_fora, globais);
        }
        ExK::Unaria(_, a) | ExK::Membro(a, _) | ExK::TipoDe(a) | ExK::Novo(a) => {
            declarar_ex(a, conhecidos, de_fora, globais)
        }
        ExK::Chamada(f, args) => {
            declarar_ex(f, conhecidos, de_fora, globais);
            args.iter_mut()
                .for_each(|x| declarar_ex(x, conhecidos, de_fora, globais));
        }
        ExK::Ternario(c, a, b) => {
            declarar_ex(c, conhecidos, de_fora, globais);
            declarar_ex(a, conhecidos, de_fora, globais);
            declarar_ex(b, conhecidos, de_fora, globais);
        }
        _ => {}
    }
}
