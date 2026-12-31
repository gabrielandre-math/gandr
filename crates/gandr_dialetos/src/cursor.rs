//! Cursor sobre a lista de tokens, com as operações comuns aos analisadores
//! sintáticos dos dialetos.

use crate::lexico::{chave, Tok, TokK};
use gandr_diagnosticos::{Diagnostico, Span};

/// Erro de análise já registrado nos diagnósticos.
#[derive(Debug)]
pub struct Falha;

pub type R<T> = Result<T, Falha>;

/// Número máximo de erros de sintaxe antes de desistir do arquivo.
const MAX_ERROS: usize = 20;

pub struct Cursor {
    pub toks: Vec<Tok>,
    pub i: usize,
    pub diags: Vec<Diagnostico>,
    /// VisuAlg: palavras-chave sem diferença de maiúsculas e acentos.
    pub ignorar_caixa: bool,
    /// Funções declaradas no meio das instruções (há programas de VisuAlg escritos assim).
    pub funcoes_internas: Vec<crate::arvore::Funcao>,
}

impl Cursor {
    pub fn new(toks: Vec<Tok>, ignorar_caixa: bool) -> Self {
        Cursor {
            toks,
            i: 0,
            diags: Vec::new(),
            ignorar_caixa,
            funcoes_internas: Vec::new(),
        }
    }

    pub fn tok(&self) -> &Tok {
        self.ver(0)
    }

    pub fn ver(&self, k: usize) -> &Tok {
        let n = self.toks.len() - 1;
        &self.toks[(self.i + k).min(n)]
    }

    pub fn avancar(&mut self) -> Tok {
        let t = self.tok().clone();
        if self.i < self.toks.len() - 1 {
            self.i += 1;
        }
        t
    }

    pub fn span(&self) -> Span {
        self.tok().span
    }

    pub fn linha(&self) -> u32 {
        self.tok().linha
    }

    pub fn no_fim(&self) -> bool {
        matches!(self.tok().k, TokK::Fim)
    }

    pub fn demais_erros(&self) -> bool {
        self.diags.iter().filter(|d| d.eh_erro()).count() >= MAX_ERROS
    }

    fn igual(&self, nome: &str, palavra: &str) -> bool {
        if self.ignorar_caixa {
            chave(nome) == palavra
        } else {
            gandr_diagnosticos::sem_acentos(nome) == palavra
        }
    }

    /// O token na posição `k` é a palavra `palavra` (escrita sem acentos).
    pub fn eh_em(&self, k: usize, palavra: &str) -> bool {
        matches!(&self.ver(k).k, TokK::Nome(n) if self.igual(n, palavra))
    }

    pub fn eh(&self, palavra: &str) -> bool {
        self.eh_em(0, palavra)
    }

    pub fn eh_algum(&self, palavras: &[&str]) -> bool {
        palavras.iter().any(|p| self.eh(p))
    }

    pub fn aceitar(&mut self, palavra: &str) -> bool {
        if self.eh(palavra) {
            self.avancar();
            true
        } else {
            false
        }
    }

    pub fn op(&self, o: &str) -> bool {
        self.tok().eh_op(o)
    }

    pub fn aceitar_op(&mut self, o: &str) -> bool {
        if self.op(o) {
            self.avancar();
            true
        } else {
            false
        }
    }

    pub fn eh_nl(&self) -> bool {
        matches!(self.tok().k, TokK::NovaLinha)
    }

    pub fn pular_nl(&mut self) {
        while self.eh_nl() || self.op(";") {
            self.avancar();
        }
    }

    pub fn erro(
        &mut self,
        codigo: &'static str,
        msg: impl Into<String>,
        span: Span,
        rotulo: impl Into<String>,
    ) {
        self.diags
            .push(Diagnostico::erro(codigo, msg).em(span, rotulo));
    }

    /// Registra "esperava X, mas encontrou Y" no token atual.
    pub fn esperava(&mut self, o_que: &str) -> Falha {
        let t = self.tok().clone();
        let achou = t.descrever();
        self.erro(
            "E1504",
            format!("esperava {o_que}, mas encontrou {achou}"),
            t.span,
            format!("aqui devia vir {o_que}"),
        );
        Falha
    }

    pub fn esperar(&mut self, palavra: &str, mostrar: &str) -> R<Tok> {
        if self.eh(palavra) {
            Ok(self.avancar())
        } else {
            Err(self.esperava(&format!("`{mostrar}`")))
        }
    }

    pub fn esperar_op(&mut self, o: &str) -> R<Tok> {
        if self.op(o) {
            Ok(self.avancar())
        } else {
            Err(self.esperava(&format!("`{o}`")))
        }
    }

    pub fn nome(&mut self) -> R<(String, Span)> {
        match &self.tok().k {
            TokK::Nome(n) => {
                let n = n.clone();
                let s = self.span();
                self.avancar();
                Ok((n, s))
            }
            _ => Err(self.esperava("um nome")),
        }
    }

    /// Fim de instrução: quebra de linha, `;` ou fim do arquivo.
    pub fn fim_instrucao(&mut self) -> R<()> {
        if self.eh_nl() || self.op(";") {
            self.pular_nl();
            Ok(())
        } else if self.no_fim() {
            Ok(())
        } else {
            Err(self.esperava("o fim da linha"))
        }
    }

    /// Pula até a próxima linha, depois de um erro.
    pub fn sincronizar(&mut self) {
        while !self.eh_nl() && !self.no_fim() {
            self.avancar();
        }
        self.pular_nl();
    }
}
