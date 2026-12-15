//! Analisador sintático do Portugol Studio (`.por`).

use crate::arvore::*;
use crate::bibliotecas::{BIBLIOTECAS_NAO_SUPORTADAS, BIBLIOTECAS_PORTUGOL};
use crate::cursor::{Cursor, Falha, R};
use crate::lexico::{self, Config, TokK};
use gandr_diagnosticos::{Diagnostico, Span};
use std::collections::HashMap;

const CONFIG: Config = Config {
    comentario_cerquilha: false,
    comentario_barras: true,
    comentario_chaves: false,
    comentario_bloco: true,
    escapes: true,
    aspas_simples_caractere: true,
    aspas_simples: true,
    texto_multilinha: false,
    operadores: &[
        "-->", "<<=", ">>=", "++", "--", "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "==",
        "!=", "<=", ">=", "<<", ">>", "&&", "||", "+", "-", "*", "/", "%", "=", "<", ">", "(", ")",
        "[", "]", "{", "}", ",", ";", ":", ".", "&", "|", "^", "~", "!", "?",
    ],
};

const TIPOS: &[&str] = &["inteiro", "real", "cadeia", "caracter", "logico", "vazio"];

struct Analisador {
    c: Cursor,
    /// apelido -> nome canônico da biblioteca
    libs: HashMap<String, String>,
}

pub fn analisar(texto: &str) -> (Programa, Vec<Diagnostico>) {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let mut c = Cursor::new(lex.tokens, false);
    c.diags = lex.diagnosticos;
    let mut a = Analisador {
        c,
        libs: HashMap::new(),
    };
    let mut p = Programa {
        chamar_inicio: true,
        ..Programa::default()
    };
    let _ = a.programa(&mut p);
    (p, a.c.diags)
}

fn tipo_de(n: &str) -> Option<Tipo> {
    Some(match gandr_diagnosticos::sem_acentos(n).as_str() {
        "inteiro" => Tipo::Inteiro,
        "real" => Tipo::Real,
        "cadeia" => Tipo::Texto,
        "caracter" | "caractere" => Tipo::Caractere,
        "logico" => Tipo::Logico,
        "vazio" => Tipo::Vazio,
        _ => return None,
    })
}

fn bin(op: Bin, a: Expr, b: Expr) -> Expr {
    let span = Span {
        inicio: a.span.inicio,
        fim: b.span.fim,
    };
    let linha = a.linha;
    Expr::novo(ExprK::Binaria(op, Box::new(a), Box::new(b)), span, linha)
}

fn instr(k: InstrK, span: Span, linha: u32) -> Instr {
    Instr { k, span, linha }
}

impl Analisador {
    fn programa(&mut self, p: &mut Programa) -> R<()> {
        let c = &mut self.c;
        c.pular_nl();
        c.esperar("programa", "programa")?;
        c.pular_nl();
        c.esperar_op("{")?;
        loop {
            self.c.pular_nl();
            if self.c.op("}") {
                p.linha_fim = self.c.linha();
                self.c.avancar();
                break;
            }
            if self.c.no_fim() {
                return Err(self.c.esperava("`}`"));
            }
            let r = if self.c.eh("inclua") {
                self.inclusao(p)
            } else if self.c.eh("funcao") {
                self.funcao().map(|f| p.funcoes.push(f))
            } else if self.eh_tipo() || self.c.eh("const") {
                self.declaracao().map(|mut d| p.globais.append(&mut d))
            } else {
                Err(self.c.esperava("`funcao`, `inclua` ou uma declaração"))
            };
            if r.is_err() {
                self.sincronizar_topo();
            }
            if self.c.demais_erros() {
                return Err(Falha);
            }
        }
        self.c.pular_nl();
        if !self.c.no_fim() {
            let _ = self.c.esperava("o fim do arquivo");
        }
        Ok(())
    }

    /// Depois de um erro no nível do programa, pula até a próxima função.
    fn sincronizar_topo(&mut self) {
        let mut nivel = 0i32;
        loop {
            if self.c.no_fim() {
                return;
            }
            if nivel == 0 && (self.c.eh("funcao") || self.c.eh("inclua")) {
                return;
            }
            if self.c.op("{") {
                nivel += 1;
            } else if self.c.op("}") {
                if nivel == 0 {
                    return;
                }
                nivel -= 1;
            }
            self.c.avancar();
        }
    }

    fn eh_tipo(&self) -> bool {
        TIPOS.iter().any(|t| self.c.eh(t))
    }

    fn inclusao(&mut self, p: &mut Programa) -> R<()> {
        self.c.esperar("inclua", "inclua")?;
        self.c.esperar("biblioteca", "biblioteca")?;
        let (nome, span) = self.c.nome()?;
        let apelido = if self.c.aceitar_op("-->") {
            self.c.nome()?.0
        } else {
            nome.clone()
        };
        let canonico = gandr_diagnosticos::sem_acentos(&nome);
        if BIBLIOTECAS_PORTUGOL.contains(&canonico.as_str()) {
            self.libs.insert(apelido.clone(), canonico.clone());
            p.bibliotecas.push(Biblioteca {
                nome: canonico,
                apelido,
            });
        } else if BIBLIOTECAS_NAO_SUPORTADAS.contains(&canonico.as_str()) {
            self.c.diags.push(
                Diagnostico::erro(
                    "E1508",
                    format!("a biblioteca {nome} não é suportada pelo Gandr"),
                )
                .em(span, "biblioteca não suportada")
                .com_nota(
                    "o tradutor aceita as bibliotecas Matematica, Util, Texto, Tipos e Calendario",
                ),
            );
        } else {
            self.c.diags.push(
                Diagnostico::erro("E1508", format!("a biblioteca {nome} não existe"))
                    .em(span, "biblioteca desconhecida"),
            );
        }
        self.c.aceitar_op(";");
        Ok(())
    }

    fn tipo(&mut self) -> R<Tipo> {
        let (n, s) = self.c.nome()?;
        match tipo_de(&n) {
            Some(t) => Ok(t),
            None => {
                self.c.erro(
                    "E1504",
                    format!("`{n}` não é um tipo"),
                    s,
                    "esperava um tipo",
                );
                Err(Falha)
            }
        }
    }

    /// `[const] tipo a [= 1], v[3] = {1, 2, 3}`
    fn declaracao(&mut self) -> R<Vec<DeclVar>> {
        let constante = self.c.aceitar("const");
        let tipo = self.tipo()?;
        let mut v = Vec::new();
        loop {
            let linha = self.c.linha();
            let (nome, span) = self.c.nome()?;
            let mut dims = Vec::new();
            while self.c.aceitar_op("[") {
                let tamanho = if self.c.op("]") {
                    None
                } else {
                    Some(self.expressao()?)
                };
                self.c.esperar_op("]")?;
                dims.push(Dim {
                    base: None,
                    tamanho,
                });
            }
            let valor = if self.c.aceitar_op("=") {
                Some(self.valor_inicial()?)
            } else {
                None
            };
            v.push(DeclVar {
                nome,
                tipo: tipo.clone(),
                dims,
                valor,
                constante,
                span,
                linha,
            });
            if !self.c.aceitar_op(",") {
                break;
            }
        }
        self.c.aceitar_op(";");
        Ok(v)
    }

    fn valor_inicial(&mut self) -> R<Expr> {
        if self.c.op("{") {
            let span = self.c.span();
            let linha = self.c.linha();
            self.c.avancar();
            let mut itens = Vec::new();
            self.c.pular_nl();
            while !self.c.op("}") {
                itens.push(self.valor_inicial()?);
                self.c.pular_nl();
                if !self.c.aceitar_op(",") {
                    break;
                }
                self.c.pular_nl();
            }
            self.c.pular_nl();
            self.c.esperar_op("}")?;
            return Ok(Expr::novo(ExprK::Lista(itens), span, linha));
        }
        self.expressao()
    }

    fn funcao(&mut self) -> R<Funcao> {
        let linha = self.c.linha();
        self.c.esperar("funcao", "funcao")?;
        let mut retorno = Tipo::Vazio;
        let mut dims_ret = 0;
        if self.eh_tipo() {
            retorno = self.tipo()?;
            while self.c.op("[") && self.c.ver(1).eh_op("]") {
                self.c.avancar();
                self.c.avancar();
                dims_ret += 1;
            }
        }
        let retorno = crate::emissor::tipo_com_dims(&retorno, dims_ret);
        let (nome, _) = self.c.nome()?;
        self.c.esperar_op("(")?;
        let mut params = Vec::new();
        while !self.c.op(")") {
            let t = self.tipo()?;
            let por_ref = self.c.aceitar_op("&");
            let (n, _) = self.c.nome()?;
            let mut dims = 0;
            while self.c.aceitar_op("[") {
                if !self.c.op("]") {
                    let _ = self.expressao()?;
                }
                self.c.esperar_op("]")?;
                dims += 1;
            }
            params.push(Param {
                nome: n,
                tipo: crate::emissor::tipo_com_dims(&t, dims),
                por_ref: por_ref && dims == 0,
            });
            if !self.c.aceitar_op(",") {
                break;
            }
        }
        self.c.esperar_op(")")?;
        self.c.pular_nl();
        let (corpo, linha_fim) = self.bloco()?;
        Ok(Funcao {
            nome,
            params,
            retorno,
            locais: Vec::new(),
            corpo,
            linha,
            linha_fim,
        })
    }

    /// `{ instruções }`; devolve também a linha do `}`.
    fn bloco(&mut self) -> R<(Vec<Instr>, u32)> {
        self.c.esperar_op("{")?;
        let mut v = Vec::new();
        loop {
            self.c.pular_nl();
            if self.c.op("}") {
                let l = self.c.linha();
                self.c.avancar();
                return Ok((v, l));
            }
            if self.c.no_fim() {
                return Err(self.c.esperava("`}`"));
            }
            match self.instrucao() {
                Ok(mut i) => v.append(&mut i),
                Err(Falha) => {
                    if self.c.demais_erros() {
                        return Err(Falha);
                    }
                    self.c.sincronizar();
                }
            }
        }
    }

    /// Bloco entre chaves ou uma instrução sozinha.
    fn corpo(&mut self) -> R<Vec<Instr>> {
        self.c.pular_nl();
        if self.c.op("{") {
            Ok(self.bloco()?.0)
        } else {
            self.instrucao()
        }
    }

    fn instrucao(&mut self) -> R<Vec<Instr>> {
        let span = self.c.span();
        let linha = self.c.linha();
        if self.eh_tipo() || self.c.eh("const") {
            let d = self.declaracao()?;
            return Ok(vec![instr(InstrK::Decl(d), span, linha)]);
        }
        let palavra = match &self.c.tok().k {
            TokK::Nome(n) => gandr_diagnosticos::sem_acentos(n),
            _ => String::new(),
        };
        let i = match palavra.as_str() {
            "escreva" => {
                self.c.avancar();
                self.c.esperar_op("(")?;
                let mut args = Vec::new();
                if !self.c.op(")") {
                    loop {
                        let valor = self.expressao()?;
                        args.push(ArgEscreva {
                            valor,
                            largura: None,
                            casas: None,
                        });
                        if !self.c.aceitar_op(",") {
                            break;
                        }
                    }
                }
                self.c.esperar_op(")")?;
                instr(
                    InstrK::Escreva {
                        args,
                        quebra: false,
                    },
                    span,
                    linha,
                )
            }
            "leia" => {
                self.c.avancar();
                self.c.esperar_op("(")?;
                let mut alvos = vec![self.expressao()?];
                while self.c.aceitar_op(",") {
                    alvos.push(self.expressao()?);
                }
                self.c.esperar_op(")")?;
                instr(InstrK::Leia(alvos), span, linha)
            }
            "limpa" => {
                self.c.avancar();
                self.c.esperar_op("(")?;
                self.c.esperar_op(")")?;
                instr(InstrK::Limpa, span, linha)
            }
            "se" => {
                self.c.avancar();
                self.c.esperar_op("(")?;
                let cond = self.expressao()?;
                self.c.esperar_op(")")?;
                let entao = self.corpo()?;
                // `senao` pode vir na linha seguinte
                let mut k = 0;
                while matches!(self.c.ver(k).k, TokK::NovaLinha) {
                    k += 1;
                }
                let senao = if self.c.eh_em(k, "senao") {
                    self.c.pular_nl();
                    self.c.avancar();
                    Some(self.corpo()?)
                } else {
                    None
                };
                return Ok(vec![instr(InstrK::Se(cond, entao, senao), span, linha)]);
            }
            "enquanto" => {
                self.c.avancar();
                self.c.esperar_op("(")?;
                let cond = self.expressao()?;
                self.c.esperar_op(")")?;
                let corpo = self.corpo()?;
                return Ok(vec![instr(InstrK::Enquanto(cond, corpo), span, linha)]);
            }
            "faca" => {
                self.c.avancar();
                let corpo = self.corpo()?;
                self.c.pular_nl();
                self.c.esperar("enquanto", "enquanto")?;
                self.c.esperar_op("(")?;
                let cond = self.expressao()?;
                self.c.esperar_op(")")?;
                instr(InstrK::FacaEnquanto(corpo, cond), span, linha)
            }
            "para" => {
                self.c.avancar();
                self.c.esperar_op("(")?;
                let inicio = if self.c.op(";") {
                    None
                } else if self.eh_tipo() {
                    let s2 = self.c.span();
                    let l2 = self.c.linha();
                    let d = self.declaracao_para()?;
                    Some(Box::new(instr(InstrK::Decl(d), s2, l2)))
                } else {
                    Some(Box::new(self.simples()?))
                };
                self.c.esperar_op(";")?;
                let condicao = if self.c.op(";") {
                    None
                } else {
                    Some(self.expressao()?)
                };
                self.c.esperar_op(";")?;
                let passo = if self.c.op(")") {
                    None
                } else {
                    Some(Box::new(self.simples()?))
                };
                self.c.esperar_op(")")?;
                let corpo = self.corpo()?;
                return Ok(vec![instr(
                    InstrK::ParaC {
                        inicio,
                        condicao,
                        passo,
                        corpo,
                    },
                    span,
                    linha,
                )]);
            }
            "escolha" => {
                self.c.avancar();
                self.c.esperar_op("(")?;
                let valor = self.expressao()?;
                self.c.esperar_op(")")?;
                self.c.pular_nl();
                self.c.esperar_op("{")?;
                let mut casos = Vec::new();
                let mut padrao = None;
                loop {
                    self.c.pular_nl();
                    if self.c.op("}") {
                        self.c.avancar();
                        break;
                    }
                    let linha_caso = self.c.linha();
                    self.c.esperar("caso", "caso")?;
                    let contrario = self.c.aceitar("contrario");
                    let mut valores = Vec::new();
                    if !contrario {
                        valores.push(ValorCaso::Um(self.expressao()?));
                        while self.c.aceitar_op(",") {
                            valores.push(ValorCaso::Um(self.expressao()?));
                        }
                    }
                    self.c.esperar_op(":")?;
                    let mut corpo = Vec::new();
                    loop {
                        self.c.pular_nl();
                        if self.c.op("}") || self.c.eh("caso") || self.c.no_fim() {
                            break;
                        }
                        match self.instrucao() {
                            Ok(mut i) => corpo.append(&mut i),
                            Err(Falha) => {
                                if self.c.demais_erros() {
                                    return Err(Falha);
                                }
                                self.c.sincronizar();
                            }
                        }
                    }
                    if contrario {
                        padrao = Some(corpo);
                    } else {
                        casos.push(Caso {
                            valores,
                            corpo,
                            linha: linha_caso,
                        });
                    }
                }
                return Ok(vec![instr(
                    InstrK::Escolha {
                        valor,
                        casos,
                        padrao,
                    },
                    span,
                    linha,
                )]);
            }
            "pare" => {
                self.c.avancar();
                instr(InstrK::Interrompa, span, linha)
            }
            "retorne" => {
                self.c.avancar();
                let v = if self.c.op(";") || self.c.eh_nl() || self.c.op("}") {
                    None
                } else {
                    Some(self.expressao()?)
                };
                instr(InstrK::Retorne(v), span, linha)
            }
            _ => self.simples()?,
        };
        if !self.c.aceitar_op(";") && !self.c.eh_nl() && !self.c.op("}") && !self.c.no_fim() {
            return Err(self.c.esperava("o fim da instrução"));
        }
        Ok(vec![i])
    }

    /// Declaração no início de um `para`: `inteiro i = 0`.
    fn declaracao_para(&mut self) -> R<Vec<DeclVar>> {
        let tipo = self.tipo()?;
        let linha = self.c.linha();
        let (nome, span) = self.c.nome()?;
        let valor = if self.c.aceitar_op("=") {
            Some(self.expressao()?)
        } else {
            None
        };
        Ok(vec![DeclVar {
            nome,
            tipo,
            dims: Vec::new(),
            valor,
            constante: false,
            span,
            linha,
        }])
    }

    /// Atribuição, incremento ou chamada.
    fn simples(&mut self) -> R<Instr> {
        let span = self.c.span();
        let linha = self.c.linha();
        if self.c.op("++") || self.c.op("--") {
            let d = if self.c.op("++") { 1 } else { -1 };
            self.c.avancar();
            let alvo = self.posfixa()?;
            return Ok(instr(InstrK::Incremento(alvo, d), span, linha));
        }
        let alvo = self.posfixa()?;
        let ops = [
            ("+=", Bin::Soma),
            ("-=", Bin::Sub),
            ("*=", Bin::Mul),
            ("/=", Bin::Div),
            ("%=", Bin::Resto),
            ("&=", Bin::BitE),
            ("|=", Bin::BitOu),
            ("^=", Bin::BitXou),
            ("<<=", Bin::Shl),
            (">>=", Bin::Shr),
        ];
        if self.c.aceitar_op("=") {
            let v = self.expressao()?;
            return Ok(instr(InstrK::Atrib(alvo, v), span, linha));
        }
        for (o, b) in ops {
            if self.c.aceitar_op(o) {
                let v = self.expressao()?;
                return Ok(instr(InstrK::AtribOp(alvo, b, v), span, linha));
            }
        }
        if self.c.aceitar_op("++") {
            return Ok(instr(InstrK::Incremento(alvo, 1), span, linha));
        }
        if self.c.aceitar_op("--") {
            return Ok(instr(InstrK::Incremento(alvo, -1), span, linha));
        }
        if matches!(
            alvo.k,
            ExprK::Chamada(..) | ExprK::Biblioteca(_, _, Some(_))
        ) {
            return Ok(instr(InstrK::Expressao(alvo), span, linha));
        }
        Err(self.c.esperava("`=`"))
    }

    // ------------------------------------------------------------------
    // Expressões
    // ------------------------------------------------------------------

    fn expressao(&mut self) -> R<Expr> {
        let mut a = self.e_logico()?;
        while self.c.aceitar("ou") || self.c.aceitar_op("||") {
            let b = self.e_logico()?;
            a = bin(Bin::Ou, a, b);
        }
        Ok(a)
    }

    fn e_logico(&mut self) -> R<Expr> {
        let mut a = self.bit_ou()?;
        while self.c.aceitar("e") || self.c.aceitar_op("&&") {
            let b = self.bit_ou()?;
            a = bin(Bin::E, a, b);
        }
        Ok(a)
    }

    fn bit_ou(&mut self) -> R<Expr> {
        let mut a = self.bit_xou()?;
        while self.c.aceitar_op("|") {
            let b = self.bit_xou()?;
            a = bin(Bin::BitOu, a, b);
        }
        Ok(a)
    }

    fn bit_xou(&mut self) -> R<Expr> {
        let mut a = self.bit_e()?;
        while self.c.aceitar_op("^") {
            let b = self.bit_e()?;
            a = bin(Bin::BitXou, a, b);
        }
        Ok(a)
    }

    fn bit_e(&mut self) -> R<Expr> {
        let mut a = self.igualdade()?;
        while self.c.op("&") && !matches!(self.c.ver(1).k, TokK::Op("&")) {
            self.c.avancar();
            let b = self.igualdade()?;
            a = bin(Bin::BitE, a, b);
        }
        Ok(a)
    }

    fn igualdade(&mut self) -> R<Expr> {
        let mut a = self.relacional()?;
        loop {
            let op = if self.c.op("==") {
                Bin::Igual
            } else if self.c.op("!=") {
                Bin::Dif
            } else {
                break;
            };
            self.c.avancar();
            let b = self.relacional()?;
            a = bin(op, a, b);
        }
        Ok(a)
    }

    fn relacional(&mut self) -> R<Expr> {
        let mut a = self.deslocamento()?;
        loop {
            let op = if self.c.op("<=") {
                Bin::MenorIg
            } else if self.c.op(">=") {
                Bin::MaiorIg
            } else if self.c.op("<") {
                Bin::Menor
            } else if self.c.op(">") {
                Bin::Maior
            } else {
                break;
            };
            self.c.avancar();
            let b = self.deslocamento()?;
            a = bin(op, a, b);
        }
        Ok(a)
    }

    fn deslocamento(&mut self) -> R<Expr> {
        let mut a = self.aditiva()?;
        loop {
            let op = if self.c.op("<<") {
                Bin::Shl
            } else if self.c.op(">>") {
                Bin::Shr
            } else {
                break;
            };
            self.c.avancar();
            let b = self.aditiva()?;
            a = bin(op, a, b);
        }
        Ok(a)
    }

    fn aditiva(&mut self) -> R<Expr> {
        let mut a = self.multiplicativa()?;
        loop {
            let op = if self.c.op("+") {
                Bin::Soma
            } else if self.c.op("-") {
                Bin::Sub
            } else {
                break;
            };
            self.c.avancar();
            let b = self.multiplicativa()?;
            a = bin(op, a, b);
        }
        Ok(a)
    }

    fn multiplicativa(&mut self) -> R<Expr> {
        let mut a = self.unaria()?;
        loop {
            let op = if self.c.op("*") {
                Bin::Mul
            } else if self.c.op("/") {
                Bin::Div
            } else if self.c.op("%") {
                Bin::Resto
            } else {
                break;
            };
            self.c.avancar();
            let b = self.unaria()?;
            a = bin(op, a, b);
        }
        Ok(a)
    }

    fn unaria(&mut self) -> R<Expr> {
        let span = self.c.span();
        let linha = self.c.linha();
        let op = if self.c.op("-") {
            Un::Neg
        } else if self.c.op("+") {
            Un::Mais
        } else if self.c.eh("nao") || self.c.op("!") {
            Un::Nao
        } else if self.c.op("~") {
            Un::BitNao
        } else {
            return self.posfixa();
        };
        self.c.avancar();
        let a = self.unaria()?;
        let span = Span {
            inicio: span.inicio,
            fim: a.span.fim,
        };
        Ok(Expr::novo(ExprK::Unaria(op, Box::new(a)), span, linha))
    }

    fn argumentos(&mut self) -> R<(Vec<Expr>, Span)> {
        self.c.esperar_op("(")?;
        let mut args = Vec::new();
        if !self.c.op(")") {
            args.push(self.expressao()?);
            while self.c.aceitar_op(",") {
                args.push(self.expressao()?);
            }
        }
        let fim = self.c.esperar_op(")")?;
        Ok((args, fim.span))
    }

    fn posfixa(&mut self) -> R<Expr> {
        let mut a = self.primaria()?;
        while self.c.op("[") {
            self.c.avancar();
            let i = self.expressao()?;
            let fim = self.c.esperar_op("]")?;
            let span = Span {
                inicio: a.span.inicio,
                fim: fim.span.fim,
            };
            let linha = a.linha;
            a = Expr::novo(ExprK::Indice(Box::new(a), vec![i]), span, linha);
        }
        Ok(a)
    }

    fn primaria(&mut self) -> R<Expr> {
        let t = self.c.tok().clone();
        let span = t.span;
        let linha = t.linha;
        let k = match &t.k {
            TokK::Inteiro(n) => {
                self.c.avancar();
                match n.parse::<i64>() {
                    Ok(v) => ExprK::Inteiro(v),
                    Err(_) => {
                        self.c.erro(
                            "E1510",
                            "número grande demais",
                            span,
                            "não cabe num inteiro",
                        );
                        ExprK::Inteiro(0)
                    }
                }
            }
            TokK::Real(n) => {
                self.c.avancar();
                ExprK::Real(n.clone())
            }
            TokK::Texto(s) => {
                self.c.avancar();
                ExprK::Texto(s.clone())
            }
            TokK::Caractere(s) => {
                self.c.avancar();
                let mut it = s.chars();
                match (it.next(), it.next()) {
                    (Some(ch), None) => ExprK::Caractere(ch),
                    _ => ExprK::Texto(s.clone()),
                }
            }
            TokK::Op("(") => {
                self.c.avancar();
                let e = self.expressao()?;
                self.c.esperar_op(")")?;
                return Ok(e);
            }
            TokK::Nome(n) => {
                let k = gandr_diagnosticos::sem_acentos(n);
                if k == "verdadeiro" || k == "falso" {
                    self.c.avancar();
                    ExprK::Logico(k == "verdadeiro")
                } else if let Some(lib) = self.libs.get(n).cloned() {
                    self.c.avancar();
                    self.c.esperar_op(".")?;
                    let (membro, s2) = self.c.nome()?;
                    if self.c.op("(") {
                        let (args, fim) = self.argumentos()?;
                        return Ok(Expr::novo(
                            ExprK::Biblioteca(lib, membro, Some(args)),
                            Span {
                                inicio: span.inicio,
                                fim: fim.fim,
                            },
                            linha,
                        ));
                    }
                    return Ok(Expr::novo(
                        ExprK::Biblioteca(lib, membro, None),
                        Span {
                            inicio: span.inicio,
                            fim: s2.fim,
                        },
                        linha,
                    ));
                } else if self.c.ver(1).eh_op(".") {
                    self.c.erro(
                        "E1508",
                        format!("`{n}` não é uma biblioteca incluída"),
                        span,
                        "inclua a biblioteca com `inclua biblioteca`",
                    );
                    return Err(Falha);
                } else {
                    self.c.avancar();
                    if self.c.op("(") {
                        let (args, fim) = self.argumentos()?;
                        return Ok(Expr::novo(
                            ExprK::Chamada(n.clone(), args),
                            Span {
                                inicio: span.inicio,
                                fim: fim.fim,
                            },
                            linha,
                        ));
                    }
                    ExprK::Nome(n.clone())
                }
            }
            _ => return Err(self.c.esperava("um valor")),
        };
        Ok(Expr::novo(k, span, linha))
    }
}
