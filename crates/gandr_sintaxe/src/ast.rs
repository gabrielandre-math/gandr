//! Árvore sintática abstrata do Gandr.
//!
//! Cada expressão e cada declaração de nome tem um identificador numérico
//! (`Id`) único no programa. O verificador guarda o que descobre (tipos,
//! resolução de nomes, capturas) em tabelas indexadas por esse número, e o
//! compilador lê essas tabelas.

use gandr_diagnosticos::Span;
use std::rc::Rc;

pub type Id = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nivel {
    Algoritmos1,
    Algoritmos2,
    Poo,
    Estruturas,
    Completo,
}

impl Nivel {
    pub fn de_nome(nome: &str) -> Option<Nivel> {
        Some(
            match gandr_diagnosticos::sem_acentos(nome)
                .to_lowercase()
                .as_str()
            {
                "algoritmos1" => Nivel::Algoritmos1,
                "algoritmos2" => Nivel::Algoritmos2,
                "poo" => Nivel::Poo,
                "estruturas" => Nivel::Estruturas,
                "completo" => Nivel::Completo,
                _ => return None,
            },
        )
    }

    pub fn nome(self) -> &'static str {
        match self {
            Nivel::Algoritmos1 => "algoritmos1",
            Nivel::Algoritmos2 => "algoritmos2",
            Nivel::Poo => "poo",
            Nivel::Estruturas => "estruturas",
            Nivel::Completo => "completo",
        }
    }

    pub fn disciplina(self) -> &'static str {
        match self {
            Nivel::Algoritmos1 => "Algoritmos 1",
            Nivel::Algoritmos2 => "Algoritmos 2",
            Nivel::Poo => "Programação Orientada a Objetos",
            Nivel::Estruturas => "Estruturas de Dados",
            Nivel::Completo => "o nível completo",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Programa {
    pub nivel: Option<(Nivel, Span)>,
    pub instrucoes: Vec<Instr>,
    /// Comentários de documentação (`///` e `/** */`) e o trecho que cada um documenta.
    pub documentacao: Vec<Documentacao>,
    /// Dicas pedagógicas ligadas ou desligadas por `#dicas` no topo do arquivo.
    pub dicas: ConfigDicas,
    /// Declarações do topo escritas com `substituir` (redefinem uma função
    /// da biblioteca), pelo id do nome declarado.
    pub substituidos: Vec<Id>,
}

/// Um comentário de documentação. Vale para a declaração que começa entre
/// `inicio` e `fim` (a linha logo abaixo do comentário, depois dos decoradores).
#[derive(Debug, Clone, PartialEq)]
pub struct Documentacao {
    pub inicio: u32,
    pub fim: u32,
    pub texto: String,
}

impl Programa {
    /// Documentação da declaração que começa em `pos`, se houver.
    pub fn documentacao_em(&self, pos: u32) -> Option<&str> {
        documentacao_em(&self.documentacao, pos)
    }
}

/// Documentação da declaração que começa em `pos`, se houver.
pub fn documentacao_em(docs: &[Documentacao], pos: u32) -> Option<&str> {
    docs.iter()
        .find(|d| d.inicio <= pos && pos < d.fim)
        .map(|d| d.texto.as_str())
}

/// O que `#dicas ligar` e `#dicas desligar` escolheram.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConfigDicas {
    /// `#dicas desligar` sem códigos: nenhuma dica (D) aparece.
    pub desligar_todas: bool,
    /// `#dicas ligar` sem códigos: todas as dicas, inclusive as desligadas por padrão.
    pub ligar_todas: bool,
    pub desligadas: Vec<String>,
    pub ligadas: Vec<String>,
    /// `#dicas erro D0003`: códigos que passam a ser erros (o programa não roda).
    /// `"D"` sozinho vale para todas as dicas.
    pub como_erro: Vec<String>,
    /// `#dicas aviso D0003`: códigos que passam a ser avisos.
    pub como_aviso: Vec<String>,
}

impl ConfigDicas {
    /// Gravidade pedida para o código (`Some(true)`: erro; `Some(false)`: aviso).
    pub fn gravidade(&self, codigo: &str) -> Option<bool> {
        let casa =
            |c: &String| c.eq_ignore_ascii_case(codigo) || (c == "D" && codigo.starts_with('D'));
        if self.como_erro.iter().any(casa) {
            Some(true)
        } else if self.como_aviso.iter().any(casa) {
            Some(false)
        } else {
            None
        }
    }

    /// O diagnóstico de código `codigo` deve aparecer? `padrao` diz se ele
    /// aparece quando nada foi configurado.
    pub fn ativa(&self, codigo: &str, padrao: bool) -> bool {
        let igual = |c: &String| c.eq_ignore_ascii_case(codigo);
        if self.desligadas.iter().any(igual) {
            return false;
        }
        if self.ligadas.iter().any(igual) {
            return true;
        }
        if self.desligar_todas && codigo.starts_with('D') {
            return false;
        }
        if self.ligar_todas && codigo.starts_with('D') {
            return true;
        }
        padrao
    }
}

/// Um nome sendo declarado (variável, parâmetro, função).
#[derive(Debug, Clone)]
pub struct Decl {
    pub id: Id,
    pub nome: String,
    pub span: Span,
}

/// Lado esquerdo de uma declaração ou de um `para cada`: um nome ou uma tupla
/// de nomes, como em `para cada (chave, valor) em d`.
#[derive(Debug, Clone)]
pub enum Alvo {
    Nome(Decl),
    Tupla(Vec<Alvo>, Span),
    /// `[a, b, ...resto]`: os primeiros elementos de um vetor e, se houver,
    /// o resto num vetor novo.
    Vetor {
        itens: Vec<Alvo>,
        resto: Option<Decl>,
        span: Span,
    },
    /// `{nome, idade}` ou `{nome: n}`: campos de um registro ou objeto.
    Registro(Vec<CampoAlvo>, Span),
}

/// Um campo de `{nome, idade}`: o nome do campo e onde guardar o valor
/// (uma variável com o mesmo nome, outra variável ou outra desestruturação).
#[derive(Debug, Clone)]
pub struct CampoAlvo {
    pub campo: String,
    pub span: Span,
    pub alvo: Alvo,
}

impl Alvo {
    pub fn span(&self) -> Span {
        match self {
            Alvo::Nome(d) => d.span,
            Alvo::Tupla(_, s) | Alvo::Vetor { span: s, .. } | Alvo::Registro(_, s) => *s,
        }
    }

    pub fn nomes(&self) -> Vec<&Decl> {
        match self {
            Alvo::Nome(d) => vec![d],
            Alvo::Tupla(v, _) => v.iter().flat_map(|a| a.nomes()).collect(),
            Alvo::Vetor { itens, resto, .. } => itens
                .iter()
                .flat_map(|a| a.nomes())
                .chain(resto.as_ref())
                .collect(),
            Alvo::Registro(campos, _) => campos.iter().flat_map(|c| c.alvo.nomes()).collect(),
        }
    }

    /// `[...]` ou `{...}`, que precisam de um valor para separar.
    pub fn eh_desestruturacao(&self) -> bool {
        matches!(self, Alvo::Vetor { .. } | Alvo::Registro(..))
    }
}

#[derive(Debug, Clone)]
pub enum TipoAst {
    Nome {
        nome: String,
        argumentos: Vec<TipoAst>,
        span: Span,
    },
    Vetor(Box<TipoAst>, Span),
    Opcional(Box<TipoAst>, Span),
    Tupla(Vec<TipoAst>, Span),
    Funcao(Vec<TipoAst>, Box<TipoAst>, Span),
}

impl TipoAst {
    pub fn span(&self) -> Span {
        match self {
            TipoAst::Nome { span, .. }
            | TipoAst::Vetor(_, span)
            | TipoAst::Opcional(_, span)
            | TipoAst::Tupla(_, span)
            | TipoAst::Funcao(_, _, span) => *span,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Param {
    pub decl: Decl,
    pub tipo: Option<TipoAst>,
    pub padrao: Option<Expr>,
    /// `...valores: real[]`: recebe os argumentos que sobram num vetor (só o último).
    pub variadico: bool,
}

#[derive(Debug, Clone)]
pub enum CorpoFuncao {
    Bloco(Bloco),
    /// Corpo de função de seta: `(x) => x * 2`.
    Expr(Box<Expr>),
}

#[derive(Debug, Clone)]
pub struct Funcao {
    /// Identificador da função em si (usado para guardar a assinatura).
    pub id: Id,
    pub nome: Option<Decl>,
    pub params: Vec<Param>,
    pub retorno: Option<TipoAst>,
    pub corpo: CorpoFuncao,
    pub span: Span,
    pub decoradores: Vec<Decorador>,
    /// Parâmetros de tipo: `função maior<T: Comparável>(...)`.
    pub genericos: Vec<ParamGenerico>,
}

/// Parâmetro de tipo de uma classe ou função genérica, com as restrições.
#[derive(Debug, Clone)]
pub struct ParamGenerico {
    pub nome: String,
    pub span: Span,
    pub restricoes: Vec<TipoAst>,
}

#[derive(Debug, Clone)]
pub struct Bloco {
    pub instrucoes: Vec<Instr>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Rotulo {
    pub nome: String,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum PadraoCaso {
    Valor(Expr),
    /// Variante de enumeração com ligações: `caso Círculo(r):`.
    Variante {
        qualificador: Option<String>,
        nome: String,
        span: Span,
        ligacoes: Vec<Decl>,
    },
    Intervalo {
        inicio: Expr,
        fim: Expr,
        inclusivo: bool,
    },
    /// Padrão com formas além das simples (curinga, tipo, tupla, vetor,
    /// alternativas, campos por nome, padrões aninhados).
    Completo(Padrao),
}

#[derive(Debug, Clone)]
pub struct Caso {
    pub padroes: Vec<PadraoCaso>,
    /// Guarda do caso: `caso texto t se t.vazio():`.
    pub guarda: Option<Expr>,
    pub corpo: Bloco,
    pub span: Span,
}

/// Padrão do casamento de padrões (`escolha`, `se var`, `enquanto var`).
#[derive(Debug, Clone)]
pub enum Padrao {
    /// `_`: casa qualquer valor sem dar nome a ele.
    Curinga(Span),
    /// Literal (`1`, `-2.5`, `"sim"`, `'a'`, `verdadeiro`, `nulo`) ou
    /// constante qualificada (`Cor.Azul`).
    Valor(Expr),
    /// Um nome sozinho: variante sem campos da enumeração do valor, ou um
    /// nome novo que recebe o valor.
    Nome(Decl),
    /// `texto t`, `Gato g`, `Gato _`: testa o tipo e dá um nome ao valor.
    Tipo {
        tipo: TipoAst,
        decl: Option<Decl>,
        span: Span,
    },
    /// `Círculo(r)`, `Forma.Círculo(0.0)`, `Ponto(x: 0, y: b)`: variante de
    /// enumeração, registro ou objeto de classe, com padrões para os campos.
    Construtor {
        qualificador: Option<String>,
        nome: String,
        span_nome: Span,
        campos: Vec<CampoPadrao>,
        span: Span,
    },
    /// `(a, b)`
    Tupla(Vec<Padrao>, Span),
    /// `[a, b, ...resto]`: `resto` guarda a posição do `...` e o nome.
    Vetor {
        itens: Vec<Padrao>,
        resto: Option<RestoPadrao>,
        span: Span,
    },
    /// `1..10`, `'a'..='z'`
    Intervalo {
        inicio: Expr,
        fim: Expr,
        inclusivo: bool,
        span: Span,
    },
    /// `1 | 2 | 3`
    Alternativas(Vec<Padrao>, Span),
}

/// Um campo num padrão de construtor: `x: 0` (por nome) ou `0` (pela posição).
#[derive(Debug, Clone)]
pub struct CampoPadrao {
    pub nome: Option<(String, Span)>,
    pub padrao: Padrao,
}

/// `...resto` dentro de um padrão de vetor.
#[derive(Debug, Clone)]
pub struct RestoPadrao {
    /// Quantos padrões vêm antes do `...`.
    pub posicao: usize,
    pub decl: Option<Decl>,
    pub span: Span,
}

impl Padrao {
    pub fn span(&self) -> Span {
        match self {
            Padrao::Curinga(s) | Padrao::Tupla(_, s) | Padrao::Alternativas(_, s) => *s,
            Padrao::Valor(e) => e.span,
            Padrao::Nome(d) => d.span,
            Padrao::Tipo { span, .. }
            | Padrao::Construtor { span, .. }
            | Padrao::Vetor { span, .. }
            | Padrao::Intervalo { span, .. } => *span,
        }
    }

    /// Visita as expressões de dentro do padrão (literais, limites de intervalo).
    pub fn expressoes<'a>(&'a self, v: &mut Vec<&'a Expr>) {
        match self {
            Padrao::Valor(e) => v.push(e),
            Padrao::Intervalo { inicio, fim, .. } => {
                v.push(inicio);
                v.push(fim);
            }
            Padrao::Construtor { campos, .. } => {
                for c in campos {
                    c.padrao.expressoes(v);
                }
            }
            Padrao::Tupla(itens, _)
            | Padrao::Alternativas(itens, _)
            | Padrao::Vetor { itens, .. } => {
                for p in itens {
                    p.expressoes(v);
                }
            }
            Padrao::Curinga(_) | Padrao::Nome(_) | Padrao::Tipo { .. } => {}
        }
    }

    /// Nomes que o padrão pode declarar (um nome solto pode ser variante).
    pub fn nomes<'a>(&'a self, v: &mut Vec<&'a Decl>) {
        match self {
            Padrao::Nome(d) => v.push(d),
            Padrao::Tipo { decl: Some(d), .. } => v.push(d),
            Padrao::Construtor { campos, .. } => {
                for c in campos {
                    c.padrao.nomes(v);
                }
            }
            Padrao::Vetor { itens, resto, .. } => {
                for p in itens {
                    p.nomes(v);
                }
                if let Some(RestoPadrao { decl: Some(d), .. }) = resto {
                    v.push(d);
                }
            }
            Padrao::Tupla(itens, _) | Padrao::Alternativas(itens, _) => {
                for p in itens {
                    p.nomes(v);
                }
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone)]
pub struct Instr {
    pub tipo: InstrK,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum InstrK {
    Var {
        alvo: Alvo,
        anotacao: Option<TipoAst>,
        valor: Option<Expr>,
        constante: bool,
    },
    Funcao(Rc<Funcao>),
    Expr(Expr),
    Atribuicao {
        alvo: Expr,
        op: Option<OpBin>,
        valor: Expr,
        span_op: Span,
    },
    /// `i++` e `i--` (instruções, não expressões).
    Incremento {
        alvo: Expr,
        delta: i64,
    },
    Se {
        cond: Expr,
        entao: Bloco,
        senao: Option<Box<Instr>>,
    },
    Enquanto {
        cond: Expr,
        corpo: Bloco,
        rotulo: Option<Rotulo>,
    },
    Fazer {
        corpo: Bloco,
        cond: Expr,
        rotulo: Option<Rotulo>,
    },
    /// `repita { } até cond`: repete enquanto a condição for falsa.
    Repita {
        corpo: Bloco,
        cond: Expr,
        rotulo: Option<Rotulo>,
    },
    ParaNumerico {
        var: Decl,
        inicio: Expr,
        fim: Expr,
        passo: Option<Expr>,
        corpo: Bloco,
        rotulo: Option<Rotulo>,
    },
    ParaCada {
        alvo: Alvo,
        iteravel: Expr,
        corpo: Bloco,
        rotulo: Option<Rotulo>,
        /// `paralelo para cada`: as voltas se dividem entre os núcleos.
        paralelo: bool,
    },
    ParaC {
        inicio: Option<Box<Instr>>,
        cond: Option<Expr>,
        passo: Option<Box<Instr>>,
        corpo: Bloco,
        rotulo: Option<Rotulo>,
    },
    Escolha {
        valor: Expr,
        casos: Vec<Caso>,
        padrao: Option<Bloco>,
    },
    Retorna(Option<Expr>),
    /// `produzir valor;`: entrega o próximo item de um gerador e pausa a
    /// função até alguém pedir o seguinte.
    Produzir(Expr),
    Sustar(Option<Rotulo>),
    /// `sustar valor` (ou `sustar rótulo valor`): sai do laço usado como valor
    /// e dá esse valor a ele.
    SustarValor {
        valor: Expr,
        rotulo: Option<Rotulo>,
    },
    Continua(Option<Rotulo>),
    Assercao {
        cond: Expr,
        mensagem: Option<Expr>,
    },
    Bloco(Bloco),
    /// `classe`, `interface`, `registro` e `enumeração`.
    Classe(Rc<Classe>),
    Tente {
        corpo: Bloco,
        pegues: Vec<Pegue>,
        senao: Option<Bloco>,
        finalmente: Option<Bloco>,
    },
    Falhar(Expr),
    /// `tendo expr como f { ... }`: `f.finalizar()` sempre roda no fim.
    Tendo {
        valor: Expr,
        decl: Decl,
        corpo: Bloco,
    },
    Importar(Importacao),
    /// `exportar` antes de uma declaração; `exportar { a, b como c } de m`
    /// (reexportação) guarda um `Importar` dentro.
    Exportar(Box<Instr>),
    /// `tipo Matriz = real[][]`: outro nome para um tipo.
    ApelidoTipo {
        nome: String,
        span_nome: Span,
        tipo: TipoAst,
    },
    /// `se var padrão = valor { } senão { }`: o bloco roda se o valor casar
    /// com o padrão (um nome sozinho casa com qualquer valor que não seja nulo).
    SeVar {
        padrao: Padrao,
        valor: Expr,
        entao: Bloco,
        senao: Option<Box<Instr>>,
    },
    /// `enquanto var padrão = valor { }`: repete enquanto o valor casar.
    EnquantoVar {
        padrao: Padrao,
        valor: Expr,
        corpo: Bloco,
        rotulo: Option<Rotulo>,
    },
    /// `módulo nome` no topo do arquivo: diz o nome do módulo.
    Modulo(Decl),
    /// `externo "biblioteca" { função nome(a: inteiro): real }`: funções de
    /// uma biblioteca nativa (escrita em C), chamadas pela FFI.
    Externo(Externo),
    /// Instrução que não pôde ser analisada (o erro já foi registrado).
    Invalida,
}

/// Um bloco `externo`: a biblioteca e as funções dela que o programa usa.
#[derive(Debug, Clone)]
pub struct Externo {
    /// Nome da biblioteca como foi escrito (`"m"`, `"c"`, `"./libconta.so"`).
    pub biblioteca: String,
    pub span_biblioteca: Span,
    /// As funções declaradas, sem corpo.
    pub funcoes: Vec<Rc<Funcao>>,
}

#[derive(Debug, Clone)]
pub struct Pegue {
    pub decl: Option<Decl>,
    pub tipo: Option<TipoAst>,
    /// Os outros tipos de `pegue (erro: A | B | C)` (depois do primeiro).
    pub outros_tipos: Vec<TipoAst>,
    /// Filtro `quando cond` (como o `when` do C#): o `pegue` só trata o erro
    /// se a condição der verdadeiro; senão o erro segue para o próximo.
    pub filtro: Option<Expr>,
    pub corpo: Bloco,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Importacao {
    /// Nome do módulo (`geometria`, `matemática`) ou caminho entre aspas.
    pub modulo: String,
    pub caminho: bool,
    pub span_modulo: Span,
    pub forma: FormaImportacao,
}

#[derive(Debug, Clone)]
pub enum FormaImportacao {
    /// `importar geometria`: os nomes ficam em `geometria.nome`.
    Modulo(Decl),
    /// `importar tudo como g de geometria`.
    Tudo(Decl),
    /// `importar { a, b como c } de geometria`.
    Nomes(Vec<(String, Span, Decl)>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoClasse {
    Classe,
    Interface,
    Registro,
    Enumeracao,
    Mescla,
    Extensao,
}

impl TipoClasse {
    pub fn nome(self) -> &'static str {
        match self {
            TipoClasse::Classe => "classe",
            TipoClasse::Interface => "interface",
            TipoClasse::Registro => "registro",
            TipoClasse::Enumeracao => "enumeração",
            TipoClasse::Mescla => "mescla",
            TipoClasse::Extensao => "extensão",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Visibilidade {
    Publico,
    Protegido,
    Privado,
}

impl Visibilidade {
    pub fn nome(self) -> &'static str {
        match self {
            Visibilidade::Publico => "público",
            Visibilidade::Protegido => "protegido",
            Visibilidade::Privado => "privado",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Decorador {
    pub nome: String,
    pub args: Vec<Arg>,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub struct Variante {
    pub nome: Decl,
    pub campos: Vec<(Decl, TipoAst)>,
}

#[derive(Debug, Clone)]
pub struct Classe {
    pub id: Id,
    pub tipo: TipoClasse,
    pub nome: Decl,
    pub abstrata: bool,
    pub final_: bool,
    pub genericos: Vec<ParamGenerico>,
    pub pai: Option<TipoAst>,
    pub interfaces: Vec<TipoAst>,
    pub mesclas: Vec<TipoAst>,
    /// Tipo estendido por uma `extensão`.
    pub alvo: Option<TipoAst>,
    pub membros: Vec<Membro>,
    pub variantes: Vec<Variante>,
    pub decoradores: Vec<Decorador>,
    pub span: Span,
    /// `estático classe Util { ... }`: só membros estáticos, sem objetos.
    pub estatica: bool,
    /// Nome completo da classe que a contém (`Lista` em `Lista.No`). O nome
    /// da classe aninhada já vem completo (`Lista.No`).
    pub externa: Option<String>,
    /// Visibilidade de uma classe aninhada (`privado classe No`).
    pub visibilidade: Visibilidade,
}

impl Classe {
    /// Nome sem o caminho das classes externas (`No` em `Lista.No`).
    pub fn nome_curto(&self) -> &str {
        match &self.externa {
            Some(e) => self
                .nome
                .nome
                .strip_prefix(e.as_str())
                .and_then(|r| r.strip_prefix('.'))
                .unwrap_or(&self.nome.nome),
            None => &self.nome.nome,
        }
    }
}

/// `nome: tipo { obter; privado definir; }`: propriedade automática. O campo
/// guarda o valor; `definir` diz quem pode alterá-lo (`None`: só o construtor).
#[derive(Debug, Clone)]
pub struct Acessores {
    pub definir: Option<Visibilidade>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoMetodo {
    Normal,
    Construtor,
    Obter,
    Definir,
    Operador,
}

#[derive(Debug, Clone)]
pub enum MembroK {
    Campo {
        decl: Decl,
        tipo: Option<TipoAst>,
        valor: Option<Expr>,
        constante: bool,
    },
    /// Método: o primeiro parâmetro de `funcao` é `isto` (exceto nos estáticos).
    /// Um método sem corpo (abstrato ou de interface) tem corpo vazio e `sem_corpo`.
    Metodo {
        tipo: TipoMetodo,
        funcao: Rc<Funcao>,
        sem_corpo: bool,
    },
}

#[derive(Debug, Clone)]
pub struct Membro {
    pub visibilidade: Visibilidade,
    pub estatico: bool,
    pub abstrato: bool,
    pub final_: bool,
    pub padrao: bool,
    pub decoradores: Vec<Decorador>,
    pub k: MembroK,
    pub span: Span,
    /// `{ obter; definir; }` depois do tipo de um campo.
    pub acessores: Option<Acessores>,
}

impl Membro {
    pub fn nome(&self) -> &str {
        match &self.k {
            MembroK::Campo { decl, .. } => &decl.nome,
            MembroK::Metodo { funcao, .. } => &funcao.nome.as_ref().unwrap().nome,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpBin {
    Soma,
    Sub,
    Mul,
    Div,
    DivInt,
    Resto,
    Pot,
    BitE,
    BitOu,
    BitXou,
    DeslEsq,
    DeslDir,
    /// Só aparece em `x ??= valor` (atribui se `x` for nulo); nunca numa `Binaria`.
    Coalescencia,
}

impl OpBin {
    pub fn simbolo(self) -> &'static str {
        match self {
            OpBin::Soma => "+",
            OpBin::Sub => "-",
            OpBin::Mul => "*",
            OpBin::Div => "/",
            OpBin::DivInt => "\\",
            OpBin::Resto => "%",
            OpBin::Pot => "**",
            OpBin::BitE => "&",
            OpBin::BitOu => "|",
            OpBin::BitXou => "^",
            OpBin::DeslEsq => "<<",
            OpBin::DeslDir => ">>",
            OpBin::Coalescencia => "??",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpCmp {
    Igual,
    Diferente,
    Menor,
    MenorIgual,
    Maior,
    MaiorIgual,
    Em,
    NaoEm,
    Contem,
    NaoContem,
}

impl OpCmp {
    pub fn simbolo(self) -> &'static str {
        match self {
            OpCmp::Igual => "==",
            OpCmp::Diferente => "!=",
            OpCmp::Menor => "<",
            OpCmp::MenorIgual => "<=",
            OpCmp::Maior => ">",
            OpCmp::MaiorIgual => ">=",
            OpCmp::Em => "em",
            OpCmp::NaoEm => "não em",
            OpCmp::Contem => "contém",
            OpCmp::NaoContem => "não contém",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpUn {
    Neg,
    Pos,
    Nao,
    BitNao,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpLogico {
    E,
    Ou,
}

#[derive(Debug, Clone)]
pub struct Arg {
    pub nome: Option<(String, Span)>,
    pub valor: Expr,
    /// `f(...lista)`: os itens da lista vão como os valores do parâmetro com `...`.
    /// Guarda a posição das reticências.
    pub espalhar: Option<Span>,
}

#[derive(Debug, Clone)]
pub enum ParteInterp {
    Texto(String),
    Expr { expr: Expr, casas: Option<u8> },
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub id: Id,
    pub tipo: ExprK,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum ExprK {
    Inteiro(i64),
    Real(f64),
    Texto(Rc<str>),
    Interpolacao(Vec<ParteInterp>),
    Caractere(char),
    /// `r/padrão/opções`: um registro `Regex` com o padrão e as opções.
    Regex {
        padrao: Rc<str>,
        opcoes: Rc<str>,
    },
    /// `123g`: inteiro grande, com os dígitos em base 10.
    Grande(Rc<str>),
    Logico(bool),
    Nulo,
    Nome(String),
    Vetor(Vec<Expr>),
    Dicionario(Vec<(Expr, Expr)>),
    Tupla(Vec<Expr>),
    Unaria(OpUn, Box<Expr>),
    Binaria(OpBin, Box<Expr>, Box<Expr>),
    /// Comparações encadeadas: `0 <= i < n` vira uma lista.
    Comparacao(Box<Expr>, Vec<(OpCmp, Expr, Span)>),
    Logica(OpLogico, Box<Expr>, Box<Expr>),
    Ternario(Box<Expr>, Box<Expr>, Box<Expr>),
    Coalescencia(Box<Expr>, Box<Expr>),
    Chamada {
        funcao: Box<Expr>,
        args: Vec<Arg>,
    },
    Membro {
        objeto: Box<Expr>,
        nome: String,
        span_nome: Span,
    },
    Indice(Box<Expr>, Box<Expr>),
    /// `v[i:j:k]`: cada limite pode ser omitido (`v[:j]`, `v[i:]`, `v[::-1]`).
    Fatia {
        objeto: Box<Expr>,
        inicio: Option<Box<Expr>>,
        fim: Option<Box<Expr>>,
        passo: Option<Box<Expr>>,
    },
    CampoTupla(Box<Expr>, usize),
    Desembrulhar(Box<Expr>),
    /// `objeto?.resto`: se `objeto` for nulo, o resultado é nulo; senão `corpo` é
    /// avaliado com `Alvo` valendo o objeto.
    Seguro {
        objeto: Box<Expr>,
        corpo: Box<Expr>,
    },
    /// O objeto (já sem nulo) dentro do `corpo` de um `Seguro`.
    Alvo,
    Lambda(Rc<Funcao>),
    TipoDe(Box<Expr>),
    Intervalo {
        inicio: Box<Expr>,
        fim: Box<Expr>,
        inclusivo: bool,
        /// `1..10 passo 2`
        passo: Option<Box<Expr>>,
    },
    /// `#{1, 2, 3}`
    Conjunto(Vec<Expr>),
    /// `[x * x para cada x em v se x > 0]`, `{k: v para cada ...}`, `#{x para cada ...}`.
    Compreensao(Box<Compreensao>),
    /// Laço usado como valor: `para cada x em v { se x > 10 { sustar x } } senão { -1 }`.
    /// O valor é o de um `sustar valor`; se o laço termina sem `sustar`, é o do
    /// `senão` (ou nulo, sem `senão`).
    Laco {
        laco: Box<Instr>,
        senao: Option<Box<Expr>>,
    },
    /// `novo Classe(args)`
    Novo {
        classe: String,
        span_classe: Span,
        tipos: Vec<TipoAst>,
        args: Vec<Arg>,
    },
    /// `super.nome` (só aparece como função de uma chamada).
    Super {
        nome: String,
        span_nome: Span,
    },
    /// `importar("nome")` usado como valor (importação dinâmica).
    ImportarDinamico(Box<Expr>),
    /// `x é Tipo` e `x não é Tipo`.
    Eh {
        valor: Box<Expr>,
        tipo: TipoAst,
        negado: bool,
    },
    /// `tarefa f(args)`: a chamada roda em outro núcleo; o valor é a tarefa.
    Tarefa(Box<Expr>),
    /// `aguardar t`: espera a tarefa terminar e dá o resultado dela.
    Aguardar(Box<Expr>),
    /// Expressão que não pôde ser analisada (o erro já foi registrado).
    Invalida,
}

impl Expr {
    /// As duas expressões são escritas do mesmo jeito (sem contar posições)?
    /// Só considera nomes, literais simples, índices, membros e contas; o
    /// resto nunca é igual. Usado para reconhecer trocas (`v[i], v[j] = v[j], v[i]`).
    pub fn mesma_forma(&self, outra: &Expr) -> bool {
        match (&self.tipo, &outra.tipo) {
            (ExprK::Nome(a), ExprK::Nome(b)) => a == b,
            (ExprK::Inteiro(a), ExprK::Inteiro(b)) => a == b,
            (ExprK::Texto(a), ExprK::Texto(b)) => a == b,
            (ExprK::Caractere(a), ExprK::Caractere(b)) => a == b,
            (ExprK::Logico(a), ExprK::Logico(b)) => a == b,
            (ExprK::Indice(a, i), ExprK::Indice(b, j)) => a.mesma_forma(b) && i.mesma_forma(j),
            (
                ExprK::Membro {
                    objeto: a, nome: n, ..
                },
                ExprK::Membro {
                    objeto: b, nome: m, ..
                },
            ) => n == m && a.mesma_forma(b),
            (ExprK::CampoTupla(a, i), ExprK::CampoTupla(b, j)) => i == j && a.mesma_forma(b),
            (ExprK::Unaria(o, a), ExprK::Unaria(p, b)) => o == p && a.mesma_forma(b),
            (ExprK::Binaria(o, a1, a2), ExprK::Binaria(p, b1, b2)) => {
                o == p && a1.mesma_forma(b1) && a2.mesma_forma(b2)
            }
            _ => false,
        }
    }

    /// Literal constante (usado para valores padrão de parâmetros).
    pub fn eh_literal(&self) -> bool {
        match &self.tipo {
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Texto(_)
            | ExprK::Caractere(_)
            | ExprK::Logico(_)
            | ExprK::Nulo => true,
            ExprK::Unaria(OpUn::Neg, e) => matches!(e.tipo, ExprK::Inteiro(_) | ExprK::Real(_)),
            ExprK::Vetor(v) => v.is_empty(),
            _ => false,
        }
    }
}

/// Que coleção uma compreensão monta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoColecao {
    Vetor,
    Dicionario,
    Conjunto,
}

/// Compreensão: `elemento` (a chave, no dicionário) e `valor` (só no
/// dicionário) são calculados para cada combinação que passa pelas cláusulas,
/// na ordem em que foram escritas. A primeira cláusula é sempre um `para cada`.
#[derive(Debug, Clone)]
pub struct Compreensao {
    pub colecao: TipoColecao,
    pub elemento: Expr,
    pub valor: Option<Expr>,
    pub clausulas: Vec<Clausula>,
}

#[derive(Debug, Clone)]
pub enum Clausula {
    /// `para cada alvo em iteravel`
    Para { alvo: Alvo, iteravel: Expr },
    /// `se condição`
    Se(Expr),
}
