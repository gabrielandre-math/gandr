//! Árvore comum ao VisuAlg e ao Portugol Studio.
//!
//! Os dois dialetos são imperativos e têm tipos declarados, então os dois
//! analisadores produzem esta mesma árvore e um só emissor (`emissor.rs`)
//! escreve o código Gandr.

use gandr_diagnosticos::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum Tipo {
    Inteiro,
    Real,
    Texto,
    Caractere,
    Logico,
    Vazio,
    /// Vetor com o tipo do elemento e o número de dimensões.
    Vetor(Box<Tipo>, usize),
    Registro(String),
    Desconhecido,
}

impl Tipo {
    pub fn eh_numero(&self) -> bool {
        matches!(self, Tipo::Inteiro | Tipo::Real)
    }

    pub fn eh_textual(&self) -> bool {
        matches!(self, Tipo::Texto | Tipo::Caractere)
    }
}

/// Uma dimensão de vetor: posição inicial (só no VisuAlg) e quantidade de elementos.
#[derive(Debug, Clone)]
pub struct Dim {
    pub base: Option<Expr>,
    pub tamanho: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub k: ExprK,
    pub span: Span,
    pub linha: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bin {
    Soma,
    Sub,
    Mul,
    Div,
    DivInt,
    Resto,
    Pot,
    Igual,
    Dif,
    Menor,
    MenorIg,
    Maior,
    MaiorIg,
    E,
    Ou,
    Xou,
    BitE,
    BitOu,
    BitXou,
    Shl,
    Shr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Un {
    Neg,
    Mais,
    Nao,
    BitNao,
}

#[derive(Debug, Clone)]
pub enum ExprK {
    Inteiro(i64),
    Real(String),
    Texto(String),
    Caractere(char),
    Logico(bool),
    Nome(String),
    /// `v[i]`, `m[i, j]` (VisuAlg) ou `m[i][j]` (Portugol, aninhado).
    Indice(Box<Expr>, Vec<Expr>),
    Campo(Box<Expr>, String),
    Chamada(String, Vec<Expr>),
    /// Membro de biblioteca do Portugol Studio: biblioteca canônica, membro e,
    /// se for chamada, os argumentos.
    Biblioteca(String, String, Option<Vec<Expr>>),
    Binaria(Bin, Box<Expr>, Box<Expr>),
    Unaria(Un, Box<Expr>),
    /// Inicialização `{1, 2, 3}` do Portugol Studio.
    Lista(Vec<Expr>),
}

impl Expr {
    pub fn novo(k: ExprK, span: Span, linha: u32) -> Expr {
        Expr { k, span, linha }
    }

    pub fn inteiro_literal(&self) -> Option<i64> {
        match &self.k {
            ExprK::Inteiro(n) => Some(*n),
            ExprK::Unaria(Un::Neg, e) => e.inteiro_literal().map(|n| -n),
            _ => None,
        }
    }

    pub fn eh_alvo(&self) -> bool {
        matches!(
            self.k,
            ExprK::Nome(_) | ExprK::Indice(..) | ExprK::Campo(..)
        )
    }
}

#[derive(Debug, Clone)]
pub struct ArgEscreva {
    pub valor: Expr,
    pub largura: Option<Expr>,
    pub casas: Option<Expr>,
}

#[derive(Debug, Clone)]
pub enum ValorCaso {
    Um(Expr),
    Faixa(Expr, Expr),
}

#[derive(Debug, Clone)]
pub struct Caso {
    pub valores: Vec<ValorCaso>,
    pub corpo: Vec<Instr>,
    pub linha: u32,
}

#[derive(Debug, Clone)]
pub struct Instr {
    pub k: InstrK,
    pub span: Span,
    pub linha: u32,
}

#[derive(Debug, Clone)]
pub enum InstrK {
    Decl(Vec<DeclVar>),
    Atrib(Expr, Expr),
    AtribOp(Expr, Bin, Expr),
    Incremento(Expr, i64),
    Escreva {
        args: Vec<ArgEscreva>,
        quebra: bool,
    },
    Leia(Vec<Expr>),
    Se(Expr, Vec<Instr>, Option<Vec<Instr>>),
    Enquanto(Expr, Vec<Instr>),
    FacaEnquanto(Vec<Instr>, Expr),
    RepitaAte(Vec<Instr>, Expr),
    ParaVg {
        var: Expr,
        inicio: Expr,
        fim: Expr,
        passo: Option<Expr>,
        corpo: Vec<Instr>,
    },
    ParaC {
        inicio: Option<Box<Instr>>,
        condicao: Option<Expr>,
        passo: Option<Box<Instr>>,
        corpo: Vec<Instr>,
    },
    Escolha {
        valor: Expr,
        casos: Vec<Caso>,
        padrao: Option<Vec<Instr>>,
    },
    Interrompa,
    Retorne(Option<Expr>),
    Expressao(Expr),
    Limpa,
    /// `aleatorio` do VisuAlg: `None` desliga; `Some(None)` liga com a faixa padrão.
    Aleatorio(Option<Option<(Expr, Expr)>>),
    /// Comando do dialeto sem efeito no Gandr (timer, pausa, eco...).
    Ignorado(String),
}

#[derive(Debug, Clone)]
pub struct DeclVar {
    pub nome: String,
    pub tipo: Tipo,
    pub dims: Vec<Dim>,
    pub valor: Option<Expr>,
    pub constante: bool,
    pub span: Span,
    pub linha: u32,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub nome: String,
    pub tipo: Tipo,
    pub por_ref: bool,
}

#[derive(Debug, Clone)]
pub struct Funcao {
    pub nome: String,
    pub params: Vec<Param>,
    pub retorno: Tipo,
    pub locais: Vec<DeclVar>,
    pub corpo: Vec<Instr>,
    pub linha: u32,
    pub linha_fim: u32,
}

#[derive(Debug, Clone)]
pub struct Registro {
    pub nome: String,
    pub campos: Vec<DeclVar>,
    pub linha: u32,
}

#[derive(Debug, Clone)]
pub struct Biblioteca {
    /// Nome canônico: Matematica, Util, Texto, Tipos, Calendario...
    pub nome: String,
    pub apelido: String,
}

#[derive(Debug, Clone, Default)]
pub struct Programa {
    pub registros: Vec<Registro>,
    pub globais: Vec<DeclVar>,
    pub funcoes: Vec<Funcao>,
    pub principal: Vec<Instr>,
    /// Portugol Studio: o programa começa chamando `inicio()`.
    pub chamar_inicio: bool,
    pub bibliotecas: Vec<Biblioteca>,
    pub linha_fim: u32,
}
