//! Tradutor do Potigol (`.poti`, `.potigol`), a linguagem de Leonardo
//! Lucena (IFRN) com jeito de Scala: valores imutáveis (`x = 10`), variáveis
//! com `var` e `:=`, blocos que terminam em `fim`, funções de uma linha
//! (`dobro(x: Inteiro) = x * 2`) e o último valor de uma função como
//! resultado.
//!
//! O tradutor monta a mesma árvore da outra linguagem e usa o emissor dela. O que é
//! próprio do Potigol vira Gandr antes da emissão:
//!
//! - listas começam em 1 (`lista[1]` é o primeiro), então os índices descem 1;
//! - `{x}` dentro de um texto é interpolação;
//! - propriedades sem parênteses (`lista.tamanho`, `nome.maiúsculo`) viram
//!   as funções e os métodos do Gandr;
//! - `se` e `escolha` também são valores (`x = se a > b então a senão b fim`);
//! - nos métodos de um `tipo`, os campos aparecem sem `isto.`.

use crate::cursor::{Cursor, Falha, R};
use crate::compat::{emitir, ex, Analisador, Classe, Ex, ExK, Metodo, ParamD, St, StK};
use crate::lexico::{self, Config, Tok, TokK};
use crate::{Dialeto, Traducao};
use gandr_diagnosticos::{sem_acentos, Span};
use std::collections::HashSet;

const CONFIG: Config = Config {
    comentario_chaves: false,
    comentario_cerquilha: true,
    comentario_barras: false,
    comentario_bloco: false,
    escapes: true,
    aspas_simples_caractere: false,
    aspas_simples: true,
    texto_multilinha: false,
    operadores: &[
        "**", ":=", "=>", "==", "!=", "<>", "<=", ">=", "+", "-", "*", "/", "%", "^", "=", "<",
        ">", "(", ")", "[", "]", "{", "}", ",", ";", ":", ".", "|",
    ],
};

/// Palavras que terminam um bloco.
const FIM_DE_BLOCO: &[&str] = &["fim", "senao", "senaose", "caso"];

pub fn traduzir(nome: &str, texto: &str) -> Traducao {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let toks = preparar(lex.tokens);
    let mut p = Poti {
        a: Analisador {
            c: Cursor::new(toks, false),
        },
        temporarias: 0,
    };
    p.a.c.diags = lex.diagnosticos;
    let mut programa = p.instrucoes(&[]);
    // o último valor de uma função é o resultado dela
    let mut com_valor = HashSet::new();
    for _ in 0..3 {
        resultado_final(&mut programa, &mut com_valor);
    }
    let mut sem_parametros = HashSet::new();
    metodos_sem_parametros(&programa, &mut sem_parametros);
    ajustar_corpo(&mut programa, &sem_parametros);
    emitir(Dialeto::Potigol, nome, &programa, p.a.c.diags)
}

/// Troca os operadores em palavra (`div`, `mod`) e os do Potigol pelos da
/// outra linguagem, e marca a interpolação dos textos.
fn preparar(toks: Vec<Tok>) -> Vec<Tok> {
    toks.into_iter()
        .map(|mut t| {
            t.k = match t.k {
                TokK::Nome(n) if n == "div" => TokK::Op("\\"),
                TokK::Nome(n) if n == "mod" => TokK::Op("%"),
                TokK::Op("^") => TokK::Op("**"),
                TokK::Op("<>") => TokK::Op("!="),
                TokK::Texto(s) => TokK::Texto(interpolar(&s)),
                k => k,
            };
            t
        })
        .collect()
}

fn interpolar(s: &str) -> String {
    s.replace('{', "${")
}

struct Poti {
    a: Analisador,
    temporarias: usize,
}

fn st(k: StK, linha: u32, span: Span) -> St {
    St { k, linha, span }
}

impl Poti {
    fn c(&mut self) -> &mut Cursor {
        &mut self.a.c
    }

    fn kw(&self) -> String {
        match &self.a.c.tok().k {
            TokK::Nome(n) => sem_acentos(n).to_lowercase(),
            _ => String::new(),
        }
    }

    fn terminou(&self, fim: &[&str]) -> bool {
        self.a.c.no_fim() || fim.iter().any(|f| self.a.c.eh(f))
    }

    fn instrucoes(&mut self, fim: &[&str]) -> Vec<St> {
        let mut v = Vec::new();
        loop {
            self.c().pular_nl();
            if self.terminou(fim) {
                break;
            }
            if fim.is_empty() && self.a.c.eh_algum(FIM_DE_BLOCO) {
                // `fim` sobrando no programa principal
                let s = self.a.c.span();
                let t = self.a.c.tok().descrever();
                self.c().erro(
                    "E1504",
                    format!("{t} sem um bloco aberto"),
                    s,
                    "não há bloco para terminar aqui",
                );
                self.c().sincronizar();
                continue;
            }
            match self.instrucao() {
                Ok(s) => v.push(s),
                Err(Falha) => {
                    if self.a.c.demais_erros() {
                        break;
                    }
                    self.c().sincronizar();
                }
            }
        }
        v
    }

    /// Fim de instrução: quebra de linha, `;`, o fim do arquivo ou uma
    /// palavra que fecha o bloco (`fim`, `senão`...), que pode vir na mesma linha.
    fn fim(&mut self) -> R<()> {
        if self.c().aceitar_op(";") || self.a.c.eh_nl() || self.terminou(FIM_DE_BLOCO) {
            Ok(())
        } else {
            Err(self.c().esperava("o fim da linha"))
        }
    }

    fn esperar_fim(&mut self) -> R<u32> {
        self.c().pular_nl();
        let linha = self.a.c.linha();
        self.c().esperar("fim", "fim")?;
        Ok(linha)
    }

    fn pular_tipo(&mut self) -> R<()> {
        self.c().nome()?;
        if self.c().aceitar_op("[") {
            let mut nivel = 1;
            while nivel > 0 && !self.a.c.no_fim() {
                if self.a.c.op("[") {
                    nivel += 1;
                } else if self.a.c.op("]") {
                    nivel -= 1;
                }
                self.c().avancar();
            }
        }
        Ok(())
    }

    // --------------------------- valores -----------------------------

    /// Uma expressão em lugar de valor: aceita também `se` e `escolha`.
    fn valor(&mut self) -> R<Ex> {
        let span = self.a.c.span();
        if self.a.c.eh("se") {
            let s = self.se()?;
            return self.como_valor(s, span);
        }
        if self.a.c.eh("escolha") {
            let s = self.escolha()?;
            return self.como_valor(s, span);
        }
        self.a.expressao()
    }

    /// `se` e `escolha` usados como valor: cada ramo precisa ser um valor só.
    fn como_valor(&mut self, s: St, span: Span) -> R<Ex> {
        fn ramo(sts: &[St]) -> Option<Ex> {
            match sts {
                [St {
                    k: StK::Expr(e), ..
                }] => Some(e.clone()),
                _ => None,
            }
        }
        let falha = |c: &mut Cursor| {
            c.erro(
                "E1506",
                "`se` ou `escolha` como valor precisa de um valor só em cada ramo",
                span,
                "cada ramo deve ser uma expressão",
            );
            Falha
        };
        match s.k {
            StK::Se(cond, entao, senao) => {
                let (Some(a), Some(b)) = (
                    ramo(&entao),
                    match senao.as_deref() {
                        Some(
                            [St {
                                k: k @ StK::Se(..),
                                linha,
                                span,
                            }],
                        ) => {
                            let interno = St {
                                k: k.clone(),
                                linha: *linha,
                                span: *span,
                            };
                            Some(self.como_valor(interno, span.to_owned())?)
                        }
                        Some(b) => ramo(b),
                        None => Some(ex(ExK::Nulo, span)),
                    },
                ) else {
                    return Err(falha(self.c()));
                };
                Ok(ex(
                    ExK::Ternario(Box::new(cond), Box::new(a), Box::new(b)),
                    span,
                ))
            }
            StK::Escolha(valor, casos, padrao) => {
                let mut atual = match padrao.as_deref() {
                    Some(p) => ramo(p).ok_or_else(|| falha(self.c()))?,
                    None => ex(ExK::Nulo, span),
                };
                for (valores, corpo, _) in casos.into_iter().rev() {
                    let v = ramo(&corpo).ok_or_else(|| falha(self.c()))?;
                    let mut cond: Option<Ex> = None;
                    for x in valores {
                        let igual = ex(
                            ExK::Binaria("==", Box::new(valor.clone()), Box::new(x)),
                            span,
                        );
                        cond = Some(match cond {
                            None => igual,
                            Some(c) => ex(ExK::Binaria("ou", Box::new(c), Box::new(igual)), span),
                        });
                    }
                    let cond = cond.unwrap_or_else(|| ex(ExK::Logico(false), span));
                    atual = ex(
                        ExK::Ternario(Box::new(cond), Box::new(v), Box::new(atual)),
                        span,
                    );
                }
                Ok(atual)
            }
            _ => Err(falha(self.c())),
        }
    }

    // -------------------------- instruções ---------------------------

    fn instrucao(&mut self) -> R<St> {
        let linha = self.a.c.linha();
        let span = self.a.c.span();
        let palavra = self.kw();
        let k = match palavra.as_str() {
            "var" => {
                self.c().avancar();
                let mut nomes = vec![self.c().nome()?.0];
                while self.c().aceitar_op(",") {
                    nomes.push(self.c().nome()?.0);
                }
                if self.c().aceitar_op(":") {
                    self.pular_tipo()?;
                }
                if !self.c().aceitar_op(":=") && !self.c().aceitar_op("=") {
                    return Err(self.c().esperava("`:=` e o valor inicial"));
                }
                let valores = self.valores(nomes.len())?;
                StK::Var(
                    nomes
                        .into_iter()
                        .zip(valores.into_iter().map(Some))
                        .collect(),
                    false,
                )
            }
            "escreva" | "imprima" => {
                self.c().avancar();
                let mut args = vec![self.valor()?];
                while self.c().aceitar_op(",") {
                    args.push(self.valor()?);
                }
                StK::Escreva(args, palavra == "escreva")
            }
            "se" => return self.se(),
            "escolha" => return self.escolha(),
            "enquanto" => {
                self.c().avancar();
                let cond = self.a.expressao()?;
                self.c().aceitar("faca");
                let corpo = self.instrucoes(&["fim"]);
                self.esperar_fim()?;
                return Ok(st(StK::Enquanto(cond, corpo), linha, span));
            }
            "para" => return self.para(),
            "retorne" | "retorna" => {
                self.c().avancar();
                let v = if self.a.c.eh_nl() || self.a.c.no_fim() || self.terminou(FIM_DE_BLOCO) {
                    None
                } else {
                    Some(self.valor()?)
                };
                StK::Retorna(v)
            }
            "pare" | "interrompa" => {
                self.c().avancar();
                StK::Sustar
            }
            "tipo" => return self.tipo(),
            _ => {
                if let TokK::Nome(_) = self.a.c.tok().k {
                    if self.a.c.ver(1).eh_op("(") && self.eh_definicao() {
                        return self.funcao();
                    }
                    if self.a.c.ver(1).eh_op(",") {
                        return self.paralela(linha, span);
                    }
                    if self.a.c.ver(1).eh_op(":") {
                        // `x: Inteiro = 10`
                        let (n, _) = self.c().nome()?;
                        self.c().avancar();
                        self.pular_tipo()?;
                        self.c().esperar_op("=")?;
                        let v = self.valor()?;
                        self.fim()?;
                        return Ok(st(StK::Var(vec![(n, Some(v))], true), linha, span));
                    }
                }
                let e = self.a.expressao()?;
                if self.c().aceitar_op(":=") {
                    let v = self.valor()?;
                    StK::Atrib(e, "", v)
                } else if self.a.c.op("=") {
                    self.c().avancar();
                    let v = self.valor()?;
                    match e.k {
                        ExK::Nome(n) => StK::Var(vec![(n, Some(v))], true),
                        _ => StK::Atrib(e, "", v),
                    }
                } else {
                    StK::Expr(e)
                }
            }
        };
        self.fim()?;
        Ok(st(k, linha, span))
    }

    /// Lista de valores separados por vírgula: um para cada nome, ou um só
    /// para todos.
    fn valores(&mut self, n: usize) -> R<Vec<Ex>> {
        let mut v = vec![self.valor()?];
        while self.c().aceitar_op(",") {
            v.push(self.valor()?);
        }
        if v.len() == 1 && n > 1 {
            let x = v[0].clone();
            v = vec![x; n];
        }
        if v.len() != n {
            return Err(self.c().esperava("um valor para cada nome"));
        }
        Ok(v)
    }

    /// `a, b = 1, 2` declara; `a, b := b, a` troca, com valores provisórios
    /// para que a troca não perca nada.
    fn paralela(&mut self, linha: u32, span: Span) -> R<St> {
        let mut alvos = vec![self.a.expressao()?];
        while self.c().aceitar_op(",") {
            alvos.push(self.a.expressao()?);
        }
        let declarar = if self.c().aceitar_op("=") {
            true
        } else {
            self.c().esperar_op(":=")?;
            false
        };
        let valores = self.valores(alvos.len())?;
        self.fim()?;
        if declarar {
            let mut nomes = Vec::new();
            for (a, v) in alvos.into_iter().zip(valores) {
                match a.k {
                    ExK::Nome(n) => nomes.push((n, Some(v))),
                    _ => {
                        self.c().erro(
                            "E1504",
                            "só nomes podem ser declarados com `=`",
                            a.span,
                            "use `:=` para mudar um valor",
                        );
                        return Err(Falha);
                    }
                }
            }
            return Ok(st(StK::Var(nomes, true), linha, span));
        }
        let mut sts = Vec::new();
        let mut temps = Vec::new();
        for v in valores {
            self.temporarias += 1;
            let t = format!("_g_troca{}", self.temporarias);
            sts.push(st(StK::Var(vec![(t.clone(), Some(v))], true), linha, span));
            temps.push(t);
        }
        for (a, t) in alvos.into_iter().zip(temps) {
            let s = a.span;
            sts.push(st(StK::Atrib(a, "", ex(ExK::Nome(t), s)), linha, span));
        }
        Ok(st(StK::Varias(sts), linha, span))
    }

    fn se(&mut self) -> R<St> {
        let linha = self.a.c.linha();
        let span = self.a.c.span();
        self.c().avancar();
        let cond = self.a.expressao()?;
        self.c().pular_nl();
        self.c().esperar("entao", "então")?;
        let entao = self.instrucoes(FIM_DE_BLOCO);
        self.c().pular_nl();
        let senao = if self.a.c.eh("senaose") || (self.a.c.eh("senao") && self.a.c.eh_em(1, "se")) {
            if self.a.c.eh("senao") {
                self.c().avancar();
            }
            // o `senãose` faz o papel do `se` seguinte e divide o mesmo `fim`
            return Ok(st(
                StK::Se(cond, entao, Some(vec![self.se()?])),
                linha,
                span,
            ));
        } else if self.c().aceitar("senao") {
            let b = self.instrucoes(FIM_DE_BLOCO);
            Some(b)
        } else {
            None
        };
        self.esperar_fim()?;
        Ok(st(StK::Se(cond, entao, senao), linha, span))
    }

    fn escolha(&mut self) -> R<St> {
        let linha = self.a.c.linha();
        let span = self.a.c.span();
        self.c().avancar();
        let valor = self.a.expressao()?;
        let mut casos = Vec::new();
        let mut padrao = None;
        loop {
            self.c().pular_nl();
            if !self.a.c.eh("caso") {
                break;
            }
            let linha_caso = self.a.c.linha();
            self.c().avancar();
            if self.a.c.eh("_") {
                self.c().avancar();
                self.c().esperar_op("=>")?;
                padrao = Some(self.instrucoes(FIM_DE_BLOCO));
                continue;
            }
            let mut valores = vec![self.a.expressao()?];
            while self.c().aceitar_op(",") || self.c().aceitar_op("|") {
                valores.push(self.a.expressao()?);
            }
            if self.a.c.eh("se") {
                let s = self.a.c.span();
                self.c().erro(
                    "E1506",
                    "`caso` com condição (`caso x se ...`) ainda não é traduzido para Gandr",
                    s,
                    "recurso não suportado",
                );
                return Err(Falha);
            }
            self.c().esperar_op("=>")?;
            let corpo = self.instrucoes(FIM_DE_BLOCO);
            casos.push((valores, corpo, linha_caso));
        }
        self.esperar_fim()?;
        Ok(st(StK::Escolha(valor, casos, padrao), linha, span))
    }

    fn para(&mut self) -> R<St> {
        let linha = self.a.c.linha();
        let span = self.a.c.span();
        self.c().avancar();
        // vários geradores: `para i de 1 até 3, j de 1 até 2 faça`
        let mut geradores = Vec::new();
        loop {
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
                geradores.push((var, Some((ini, fim, passo)), None));
            } else {
                self.c().esperar("em", "em")?;
                let col = self.a.expressao()?;
                geradores.push((var, None, Some(col)));
            }
            if !self.c().aceitar_op(",") {
                break;
            }
        }
        if self.a.c.eh("gere") {
            let s = self.a.c.span();
            self.c().erro(
                "E1506",
                "`para ... gere` ainda não é traduzido para Gandr",
                s,
                "recurso não suportado",
            );
            return Err(Falha);
        }
        self.c().esperar("faca", "faça")?;
        let mut corpo = self.instrucoes(&["fim"]);
        self.esperar_fim()?;
        for (var, faixa, col) in geradores.into_iter().rev() {
            let k = match (faixa, col) {
                (Some((ini, fim, passo)), _) => StK::ParaDe(var, ini, fim, passo, corpo),
                (None, Some(c)) => StK::ParaCada(var, c, corpo),
                (None, None) => unreachable!(),
            };
            corpo = vec![st(k, linha, span)];
        }
        Ok(corpo
            .pop()
            .unwrap_or_else(|| st(StK::Varias(Vec::new()), linha, span)))
    }

    /// `nome(...)` começa a definição de uma função se depois do `)` vem
    /// `=` ou `:` (o tipo do resultado), ou se os parâmetros têm tipo
    /// (`nome(x: Inteiro)` seguido de um bloco).
    fn eh_definicao(&self) -> bool {
        let mut k = 2;
        let mut nivel = 1;
        let mut tem_tipo = false;
        loop {
            let t = self.a.c.ver(k);
            match &t.k {
                TokK::Fim => return false,
                TokK::Op("(") | TokK::Op("[") => nivel += 1,
                TokK::Op(")") | TokK::Op("]") => {
                    nivel -= 1;
                    if nivel == 0 {
                        break;
                    }
                }
                TokK::Op(":") if nivel == 1 => tem_tipo = true,
                _ => {}
            }
            k += 1;
        }
        let depois = self.a.c.ver(k + 1);
        depois.eh_op("=") || depois.eh_op(":") || (tem_tipo && matches!(depois.k, TokK::NovaLinha))
    }

    fn parametros(&mut self) -> R<Vec<ParamD>> {
        self.c().esperar_op("(")?;
        let mut v = Vec::new();
        while !self.a.c.op(")") {
            let (nome, _) = self.c().nome()?;
            if self.c().aceitar_op(":") {
                self.pular_tipo()?;
            }
            v.push(ParamD { nome, padrao: None });
            if !self.c().aceitar_op(",") {
                break;
            }
        }
        self.c().esperar_op(")")?;
        Ok(v)
    }

    /// Cabeça e corpo de uma função (ou de um método): `= valor` ou bloco até `fim`.
    fn corpo_de_funcao(&mut self) -> R<(Vec<ParamD>, Vec<St>, u32)> {
        let params = self.parametros()?;
        if self.c().aceitar_op(":") {
            self.pular_tipo()?;
        }
        if self.a.c.op("=") {
            self.c().avancar();
            self.c().pular_nl();
            let linha = self.a.c.linha();
            let span = self.a.c.span();
            let v = self.valor()?;
            self.fim()?;
            return Ok((params, vec![st(StK::Retorna(Some(v)), linha, span)], linha));
        }
        let corpo = self.instrucoes(&["fim"]);
        let fim = self.esperar_fim()?;
        Ok((params, corpo, fim))
    }

    fn funcao(&mut self) -> R<St> {
        let linha = self.a.c.linha();
        let span = self.a.c.span();
        let (nome, _) = self.c().nome()?;
        let (params, corpo, fim) = self.corpo_de_funcao()?;
        Ok(st(StK::Funcao(nome, params, corpo, fim), linha, span))
    }

    /// `tipo Nome` com campos (`x: Inteiro`, `var y: Real`) e métodos, até `fim`.
    fn tipo(&mut self) -> R<St> {
        let linha = self.a.c.linha();
        let span = self.a.c.span();
        self.c().avancar();
        let (nome, _) = self.c().nome()?;
        if self.a.c.op("=") {
            self.c().erro(
                "E1506",
                "apelido de tipo (`tipo Nome = ...`) ainda não é traduzido para Gandr",
                span,
                "recurso não suportado",
            );
            return Err(Falha);
        }
        let mut campos: Vec<String> = Vec::new();
        let mut metodos: Vec<Metodo> = Vec::new();
        loop {
            self.c().pular_nl();
            if self.a.c.eh("fim") || self.a.c.no_fim() {
                break;
            }
            let linha_m = self.a.c.linha();
            self.c().aceitar("var");
            let (n, _) = self.c().nome()?;
            if self.c().aceitar_op(":") {
                self.pular_tipo()?;
                campos.push(n);
                self.fim()?;
                continue;
            }
            if !self.a.c.op("(") {
                return Err(self
                    .c()
                    .esperava("`:` e o tipo do campo, ou `(` de um método"));
            }
            let (params, corpo, linha_fim) = self.corpo_de_funcao()?;
            metodos.push(Metodo {
                nome: n,
                params,
                corpo,
                linha: linha_m,
                linha_fim,
            });
        }
        let linha_fim = self.esperar_fim()?;
        // os campos aparecem sem `isto.` nos métodos
        let membros: HashSet<String> = campos
            .iter()
            .cloned()
            .chain(metodos.iter().map(|m| m.nome.clone()))
            .collect();
        for m in &mut metodos {
            let mut sombra: HashSet<String> = m.params.iter().map(|p| p.nome.clone()).collect();
            com_isto_corpo(&mut m.corpo, &membros, &mut sombra);
        }
        // o construtor recebe os campos na ordem em que foram declarados
        let corpo = campos
            .iter()
            .map(|c| {
                st(
                    StK::Atrib(
                        ex(ExK::Membro(Box::new(ex(ExK::Isto, span)), c.clone()), span),
                        "",
                        ex(ExK::Nome(c.clone()), span),
                    ),
                    linha,
                    span,
                )
            })
            .collect();
        metodos.insert(
            0,
            Metodo {
                nome: "construtor".into(),
                params: campos
                    .iter()
                    .map(|c| ParamD {
                        nome: c.clone(),
                        padrao: None,
                    })
                    .collect(),
                corpo,
                linha,
                linha_fim: linha,
            },
        );
        Ok(st(
            StK::Classe(Classe {
                nome,
                pai: None,
                metodos,
                linha_fim,
            }),
            linha,
            span,
        ))
    }
}

// ----------------------------------------------------------------------
// Campos sem `isto.` dentro dos métodos de um `tipo`
// ----------------------------------------------------------------------

fn com_isto_corpo(corpo: &mut [St], membros: &HashSet<String>, sombra: &mut HashSet<String>) {
    for s in corpo {
        visitar_st(s, &mut |e| com_isto(e, membros, sombra));
        if let StK::Var(d, _) = &s.k {
            for (n, _) in d {
                sombra.insert(n.clone());
            }
        }
    }
}

fn com_isto(e: &mut Ex, membros: &HashSet<String>, sombra: &HashSet<String>) {
    match &mut e.k {
        ExK::Nome(n) if membros.contains(n.as_str()) && !sombra.contains(n.as_str()) => {
            let n = n.clone();
            e.k = ExK::Membro(Box::new(ex(ExK::Isto, e.span)), n);
        }
        ExK::Texto(t) if t.contains("${") => {
            *t = isto_no_texto(t, &|n| membros.contains(n) && !sombra.contains(n));
        }
        _ => {}
    }
}

/// Nas interpolações `${...}` de um texto, põe `isto.` antes dos nomes que
/// são campos (os que não vêm depois de um ponto).
fn isto_no_texto(t: &str, eh_membro: &dyn Fn(&str) -> bool) -> String {
    let mut out = String::new();
    let mut resto = t;
    while let Some(i) = resto.find("${") {
        out.push_str(&resto[..i + 2]);
        resto = &resto[i + 2..];
        let fim = resto.find('}').unwrap_or(resto.len());
        let dentro = &resto[..fim];
        let mut nome = String::new();
        let mut anterior = ' ';
        let mut pronto = String::new();
        let fechar = |nome: &mut String, anterior: char, pronto: &mut String| {
            if !nome.is_empty() {
                if anterior != '.' && eh_membro(nome) {
                    pronto.push_str("isto.");
                }
                pronto.push_str(nome);
                nome.clear();
            }
        };
        let mut antes_do_nome = ' ';
        for c in dentro.chars() {
            if c.is_alphanumeric() || c == '_' {
                if nome.is_empty() {
                    antes_do_nome = anterior;
                }
                nome.push(c);
            } else {
                fechar(&mut nome, antes_do_nome, &mut pronto);
                pronto.push(c);
            }
            anterior = c;
        }
        fechar(&mut nome, antes_do_nome, &mut pronto);
        out.push_str(&pronto);
        resto = &resto[fim..];
    }
    out.push_str(resto);
    out
}

// ----------------------------------------------------------------------
// Visitas na árvore
// ----------------------------------------------------------------------

/// Chama `f` em cada expressão de uma instrução (de fora para dentro: o
/// pai antes dos filhos) e desce nos blocos.
fn visitar_st(s: &mut St, f: &mut dyn FnMut(&mut Ex)) {
    match &mut s.k {
        StK::Var(d, _) => d
            .iter_mut()
            .filter_map(|(_, v)| v.as_mut())
            .for_each(|v| visitar_ex(v, f)),
        StK::Expr(e) | StK::Falhar(e) | StK::Retorna(Some(e)) => visitar_ex(e, f),
        StK::Atrib(a, _, v) => {
            visitar_ex(a, f);
            visitar_ex(v, f);
        }
        StK::Incr(a, _) => visitar_ex(a, f),
        StK::Escreva(args, _) => args.iter_mut().for_each(|a| visitar_ex(a, f)),
        StK::Se(c, a, b) => {
            visitar_ex(c, f);
            a.iter_mut().for_each(|s| visitar_st(s, f));
            if let Some(b) = b {
                b.iter_mut().for_each(|s| visitar_st(s, f));
            }
        }
        StK::Enquanto(c, corpo) | StK::Fazer(corpo, c) | StK::ParaCada(_, c, corpo) => {
            visitar_ex(c, f);
            corpo.iter_mut().for_each(|s| visitar_st(s, f));
        }
        StK::ParaDe(_, a, b, p, corpo) => {
            visitar_ex(a, f);
            visitar_ex(b, f);
            if let Some(p) = p {
                visitar_ex(p, f);
            }
            corpo.iter_mut().for_each(|s| visitar_st(s, f));
        }
        StK::Escolha(v, casos, p) => {
            visitar_ex(v, f);
            for (vs, corpo, _) in casos {
                vs.iter_mut().for_each(|x| visitar_ex(x, f));
                corpo.iter_mut().for_each(|s| visitar_st(s, f));
            }
            if let Some(p) = p {
                p.iter_mut().for_each(|s| visitar_st(s, f));
            }
        }
        StK::Funcao(_, _, corpo, _) | StK::Bloco(corpo) | StK::Varias(corpo) => {
            corpo.iter_mut().for_each(|s| visitar_st(s, f))
        }
        StK::Classe(c) => {
            for m in &mut c.metodos {
                m.corpo.iter_mut().for_each(|s| visitar_st(s, f));
            }
        }
        StK::Tente(a, b, c) => {
            a.iter_mut().for_each(|s| visitar_st(s, f));
            if let Some((_, b)) = b {
                b.iter_mut().for_each(|s| visitar_st(s, f));
            }
            if let Some(c) = c {
                c.iter_mut().for_each(|s| visitar_st(s, f));
            }
        }
        StK::Para(..) | StK::Retorna(None) | StK::Sustar | StK::Continua => {}
    }
}

fn visitar_ex(e: &mut Ex, f: &mut dyn FnMut(&mut Ex)) {
    f(e);
    match &mut e.k {
        ExK::Vetor(v) => v.iter_mut().for_each(|x| visitar_ex(x, f)),
        ExK::Dicionario(p) => p.iter_mut().for_each(|(k, v)| {
            visitar_ex(k, f);
            visitar_ex(v, f);
        }),
        ExK::Binaria(_, a, b) | ExK::Indice(a, b) => {
            visitar_ex(a, f);
            visitar_ex(b, f);
        }
        ExK::Unaria(_, a) | ExK::Membro(a, _) | ExK::TipoDe(a) | ExK::Novo(a) | ExK::TextoDe(a) => {
            visitar_ex(a, f)
        }
        ExK::Chamada(g, args) => {
            // num método chamado, o nome do método não é uma propriedade
            match &mut g.k {
                ExK::Membro(obj, _) => visitar_ex(obj, f),
                _ => visitar_ex(g, f),
            }
            args.iter_mut().for_each(|x| visitar_ex(x, f));
        }
        ExK::Ternario(c, a, b) => {
            visitar_ex(c, f);
            visitar_ex(a, f);
            visitar_ex(b, f);
        }
        ExK::Nativa(_, args) => args.iter_mut().for_each(|x| visitar_ex(x, f)),
        ExK::Funcao(_, corpo) => corpo.iter_mut().for_each(|s| visitar_st(s, f)),
        _ => {}
    }
}

// ----------------------------------------------------------------------
// O último valor como resultado
// ----------------------------------------------------------------------

/// Nas funções e métodos, uma expressão solta no fim do corpo (ou no fim de
/// cada ramo de um `se` ou `escolha` no fim) vira `retorna`. Uma chamada
/// solta só vira resultado se a função chamada devolve valor (`com_valor`
/// cresce a cada passada).
fn resultado_final(sts: &mut [St], com_valor: &mut HashSet<String>) {
    for s in sts.iter_mut() {
        match &mut s.k {
            StK::Funcao(n, _, corpo, _) => {
                if cauda(corpo, com_valor) {
                    com_valor.insert(n.clone());
                }
                resultado_final(corpo, com_valor);
            }
            StK::Classe(c) => {
                for m in &mut c.metodos {
                    if m.nome != "construtor" && cauda(&mut m.corpo, com_valor) {
                        com_valor.insert(m.nome.clone());
                    }
                }
            }
            _ => {}
        }
    }
}

/// O corpo tem `retorne` com valor, mesmo dentro de blocos.
fn tem_retorno(sts: &[St]) -> bool {
    sts.iter().any(|s| match &s.k {
        StK::Retorna(Some(_)) => true,
        StK::Se(_, a, b) => tem_retorno(a) || b.as_deref().is_some_and(tem_retorno),
        StK::Enquanto(_, c) | StK::ParaCada(_, _, c) | StK::ParaDe(_, _, _, _, c) => tem_retorno(c),
        StK::Escolha(_, casos, p) => {
            casos.iter().any(|c| tem_retorno(&c.1)) || p.as_deref().is_some_and(tem_retorno)
        }
        _ => false,
    })
}

/// Faz do último valor do corpo o resultado; diz se o corpo devolve valor.
fn cauda(corpo: &mut [St], com_valor: &HashSet<String>) -> bool {
    let devolve = tem_retorno(corpo);
    let Some(ultima) = corpo.last_mut() else {
        return devolve;
    };
    let virou = match &mut ultima.k {
        StK::Expr(e) => {
            let chamada_sem_valor = match &e.k {
                ExK::Chamada(f, _) => match &f.k {
                    ExK::Nome(n) | ExK::Membro(_, n) => !com_valor.contains(n),
                    _ => false,
                },
                _ => false,
            };
            if chamada_sem_valor {
                false
            } else {
                let e = e.clone();
                ultima.k = StK::Retorna(Some(e));
                true
            }
        }
        StK::Se(_, a, b) => {
            let x = cauda(a, com_valor);
            let y = b.as_mut().is_some_and(|b| cauda(b, com_valor));
            x || y
        }
        StK::Escolha(_, casos, p) => {
            let mut algum = false;
            for (_, c, _) in casos.iter_mut() {
                algum |= cauda(c, com_valor);
            }
            if let Some(p) = p {
                algum |= cauda(p, com_valor);
            }
            algum
        }
        StK::Retorna(Some(_)) => true,
        _ => false,
    };
    devolve || virou
}

// ----------------------------------------------------------------------
// Índices a partir de 1, propriedades e nomes da biblioteca
// ----------------------------------------------------------------------

/// Métodos sem parâmetros dos `tipo`s: no Potigol se chamam sem parênteses.
fn metodos_sem_parametros(sts: &[St], saida: &mut HashSet<String>) {
    for s in sts {
        if let StK::Classe(c) = &s.k {
            for m in &c.metodos {
                if m.params.is_empty() && m.nome != "construtor" {
                    saida.insert(m.nome.clone());
                }
            }
        }
    }
}

fn ajustar_corpo(sts: &mut [St], sem_parametros: &HashSet<String>) {
    for s in sts {
        visitar_st(s, &mut |e| ajustar(e, sem_parametros));
    }
}

fn menos_um(i: Ex) -> Ex {
    let span = i.span;
    if let ExK::Numero(n) = &i.k {
        if let Ok(v) = n.parse::<i64>() {
            return ex(ExK::Numero((v - 1).to_string()), span);
        }
    }
    ex(
        ExK::Binaria(
            "-",
            Box::new(i),
            Box::new(ex(ExK::Numero("1".into()), span)),
        ),
        span,
    )
}

fn chamada(nome: &str, args: Vec<Ex>, span: Span) -> ExK {
    ExK::Chamada(Box::new(ex(ExK::Nome(nome.into()), span)), args)
}

fn metodo(obj: Ex, nome: &str, args: Vec<Ex>, span: Span) -> ExK {
    ExK::Chamada(
        Box::new(ex(ExK::Membro(Box::new(obj), nome.into()), span)),
        args,
    )
}

fn ajustar(e: &mut Ex, sem_parametros: &HashSet<String>) {
    let span = e.span;
    let k = std::mem::replace(&mut e.k, ExK::Nulo);
    e.k = match k {
        // `lista[1]` é o primeiro elemento no Potigol
        ExK::Indice(a, i) => ExK::Indice(a, Box::new(menos_um(*i))),
        // métodos com parênteses que mudam de nome
        ExK::Chamada(f, args) => match f.k {
            ExK::Membro(obj, m) => {
                let obj = *obj;
                match (sem_acentos(&m).as_str(), args.len()) {
                    ("contem", 1) => metodo(obj, "inclui", args, span),
                    ("junte", _) => metodo(obj, "juntar", args, span),
                    ("divida", _) => metodo(obj, "dividir", args, span),
                    ("pegue", 1) => {
                        let mut a = vec![ex(ExK::Numero("0".into()), span)];
                        a.extend(args);
                        metodo(obj, "fatiar", a, span)
                    }
                    ("descarte", 1) => metodo(obj, "fatiar", args, span),
                    ("posicao", 1) => ExK::Binaria(
                        "+",
                        Box::new(ex(metodo(obj, "índice", args, span), span)),
                        Box::new(ex(ExK::Numero("1".into()), span)),
                    ),
                    _ => ExK::Chamada(Box::new(ex(ExK::Membro(Box::new(obj), m), f.span)), args),
                }
            }
            ExK::Nome(n) if n == "abs" => chamada("absoluto", args, span),
            fk => ExK::Chamada(
                Box::new(Ex {
                    k: fk,
                    span: f.span,
                }),
                args,
            ),
        },
        // método sem parâmetros chamado sem parênteses
        ExK::Membro(obj, p) if sem_parametros.contains(&p) => {
            ExK::Chamada(Box::new(ex(ExK::Membro(obj, p), span)), vec![])
        }
        // propriedades sem parênteses
        ExK::Membro(obj, p) => {
            let obj = *obj;
            match sem_acentos(&p).as_str() {
                "tamanho" => chamada("tamanho", vec![obj], span),
                "texto" => chamada("texto", vec![obj], span),
                "inteiro" => chamada("inteiro", vec![obj], span),
                "real" => chamada("real", vec![obj], span),
                "maiusculo" => metodo(obj, "maiúsculo", vec![], span),
                "minusculo" => metodo(obj, "minúsculo", vec![], span),
                "inverta" | "invertida" => ExK::Nativa("inverter", vec![obj]),
                "ordene" | "ordenada" => ExK::Nativa("ordenado", vec![obj]),
                "cabeca" | "primeiro" => {
                    ExK::Indice(Box::new(obj), Box::new(ex(ExK::Numero("0".into()), span)))
                }
                "cauda" => metodo(obj, "fatiar", vec![ex(ExK::Numero("1".into()), span)], span),
                "ultimo" => metodo(obj, "último", vec![], span),
                "vazia" | "vazio" => ExK::Binaria(
                    "==",
                    Box::new(ex(chamada("tamanho", vec![obj], span), span)),
                    Box::new(ex(ExK::Numero("0".into()), span)),
                ),
                _ => ExK::Membro(Box::new(obj), p),
            }
        }
        // `"{lista.tamanho}"`: as partes da interpolação também se ajustam
        ExK::Texto(t) if t.contains("${") => interpolacao(t, span),
        // `leia_inteiro` e a família
        ExK::Nome(n) if n.starts_with("leia_") => {
            let leia = ex(chamada("leia", vec![], span), span);
            match n.as_str() {
                "leia_inteiro" => chamada("inteiro", vec![leia], span),
                "leia_real" => chamada("real", vec![leia], span),
                "leia_texto" => leia.k,
                _ => ExK::Nome(n),
            }
        }
        k => k,
    };
}

/// Desmonta `"a ${x} b"` em `"a " + texto(x) + " b"`, para que os valores
/// dentro do texto passem pelos mesmos ajustes do resto do programa. Se
/// alguma parte não puder ser lida, o texto fica como estava (e o erro sai
/// na emissão, que lê a interpolação de novo).
fn interpolacao(t: String, span: Span) -> ExK {
    let cs: Vec<char> = t.chars().collect();
    let mut partes: Vec<Ex> = Vec::new();
    let mut literal = String::new();
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '$' && cs.get(i + 1) == Some(&'{') {
            let mut nivel = 1;
            let mut j = i + 2;
            while j < cs.len() {
                match cs[j] {
                    '{' => nivel += 1,
                    '}' => {
                        nivel -= 1;
                        if nivel == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            if j >= cs.len() {
                return ExK::Texto(t);
            }
            let fonte: String = cs[i + 2..j].iter().collect();
            let Some(mut valor) = valor_interpolado(&fonte) else {
                return ExK::Texto(t);
            };
            if !literal.is_empty() {
                partes.push(ex(ExK::Texto(std::mem::take(&mut literal)), span));
            }
            visitar_ex(&mut valor, &mut |e| e.span = span);
            partes.push(ex(ExK::TextoDe(Box::new(valor)), span));
            i = j + 1;
            continue;
        }
        literal.push(cs[i]);
        i += 1;
    }
    if !literal.is_empty() {
        partes.push(ex(ExK::Texto(literal), span));
    }
    let mut partes = partes.into_iter();
    let Some(mut acc) = partes.next() else {
        return ExK::Texto(String::new());
    };
    for p in partes {
        acc = ex(ExK::Binaria("+", Box::new(acc), Box::new(p)), span);
    }
    acc.k
}

fn valor_interpolado(fonte: &str) -> Option<Ex> {
    let lex = lexico::tokenizar(fonte, &CONFIG);
    if !lex.diagnosticos.is_empty() {
        return None;
    }
    let mut a = Analisador {
        c: Cursor::new(preparar(lex.tokens), false),
    };
    let e = a.expressao().ok()?;
    if !a.c.no_fim() || !a.c.diags.is_empty() {
        return None;
    }
    Some(e)
}
