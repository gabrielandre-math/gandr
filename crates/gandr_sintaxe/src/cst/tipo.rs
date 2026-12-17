//! Os tipos dos elementos da árvore concreta: cada token e cada nó tem um
//! `TipoSintaxe`. Tokens e nós dividem o mesmo enum (como no rowan), para que
//! a árvore verde guarde um único número por elemento.

use crate::ast::{ExprK, InstrK};
use crate::token::Tk;

/// Tipo de um token ou de um nó da árvore concreta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u16)]
pub enum TipoSintaxe {
    // ----- trivia: o que o parser não vê, mas a árvore guarda -----
    /// Espaços, tabulações, `\r` e a marca de ordem de bytes.
    Espaco,
    /// Uma quebra de linha (`\n`).
    QuebraLinha,
    /// `// ...` até o fim da linha (sem a quebra).
    ComentarioLinha,
    /// `/* ... */`, que pode ter várias linhas e ser aninhado.
    ComentarioBloco,

    // ----- tokens -----
    /// Símbolo que o lexador não reconheceu (já houve um diagnóstico).
    Desconhecido,
    Inteiro,
    Real,
    Texto,
    TextoInterpolado,
    Caractere,
    /// `r/padrão/opções`.
    Regex,
    /// `123g` (inteiro grande).
    Grande,
    Nome,
    PalavraVar,
    PalavraConst,
    PalavraFuncao,
    PalavraRetorna,
    PalavraSe,
    PalavraSenao,
    PalavraEnquanto,
    PalavraFazer,
    PalavraRepita,
    PalavraAte,
    PalavraPara,
    PalavraEm,
    PalavraEscolha,
    PalavraCaso,
    PalavraPadrao,
    PalavraSustar,
    PalavraContinua,
    PalavraVerdadeiro,
    PalavraFalso,
    PalavraNulo,
    PalavraE,
    PalavraOu,
    PalavraNao,
    PalavraContem,
    PalavraAssercao,
    /// `então` e os fechamentos no estilo do VisuAlg (`fimpara`, `fimse`...).
    PalavraEntao,
    PalavraFimPara,
    PalavraFimEnquanto,
    PalavraFimSe,
    PalavraFimEscolha,
    /// `classe`, `novo`, `tente`, `importar`... (o texto diz qual).
    PalavraReservada,
    AbreParen,
    FechaParen,
    AbreColchete,
    FechaColchete,
    AbreChave,
    FechaChave,
    Virgula,
    Ponto,
    DoisPontos,
    PontoEVirgula,
    SetaDupla,
    Interrogacao,
    Exclamacao,
    Cerquilha,
    Arroba,
    Reticencias,
    Mais,
    Menos,
    Asterisco,
    Barra,
    BarraInvertida,
    Porcento,
    Potencia,
    MaisMais,
    MenosMenos,
    Atribui,
    SetaEsquerda,
    MaisIgual,
    MenosIgual,
    VezesIgual,
    DivIgual,
    DivIntIgual,
    ModIgual,
    PotIgual,
    IgualIgual,
    Diferente,
    Menor,
    MenorIgual,
    Maior,
    MaiorIgual,
    EComercial,
    Barrinha,
    Circunflexo,
    Til,
    DeslocaEsq,
    DeslocaDir,
    PontoPonto,
    PontoPontoIgual,
    Coalescencia,
    EIgual,
    OuBitIgual,
    XouIgual,
    DeslocaEsqIgual,
    DeslocaDirIgual,
    CoalescenciaIgual,

    // ----- nós -----
    /// A raiz: o arquivo inteiro, com a trivia do começo e do fim.
    Arquivo,
    /// Trecho que o parser não conseguiu analisar.
    Erro,
    /// `#nível poo`, `#dicas desligar D0003`.
    Diretiva,
    DeclVar,
    DeclFuncao,
    DeclClasse,
    Importacao,
    Exportacao,
    /// Membro de classe que não é campo nem método (variante, bloco de visibilidade).
    Membro,
    Campo,
    Metodo,
    ListaParametros,
    Parametro,
    ListaArgumentos,
    Tipo,
    Bloco,
    CasoEscolha,
    ComandoExpr,
    Atribuicao,
    Incremento,
    ComandoSe,
    ComandoEnquanto,
    ComandoFazer,
    ComandoRepita,
    ComandoPara,
    ComandoEscolha,
    ComandoRetorna,
    ComandoProduzir,
    ComandoSustar,
    ComandoContinua,
    ComandoAssercao,
    ComandoTente,
    ComandoFalhar,
    ComandoTendo,
    /// `tipo Nome = Tipo`.
    DeclApelido,
    /// `externo "biblioteca" { função ... }`.
    DeclExterno,
    /// `módulo nome` no topo do arquivo.
    DeclModulo,
    ExprLiteral,
    ExprInterpolacao,
    ExprNome,
    ExprParenteses,
    ExprVetor,
    ExprDicionario,
    ExprConjunto,
    ExprTupla,
    ExprUnaria,
    ExprBinaria,
    ExprComparacao,
    ExprLogica,
    ExprTernario,
    ExprCoalescencia,
    ExprChamada,
    ExprMembro,
    ExprIndice,
    ExprCampoTupla,
    ExprDesembrulhar,
    ExprSeguro,
    ExprLambda,
    ExprTipoDe,
    ExprIntervalo,
    ExprNovo,
    ExprSuper,
    ExprEh,
    ExprFatia,
    ExprCompreensao,
    /// Laço usado como valor (`var x = enquanto ... { sustar valor }`).
    ExprLaco,
    /// `importar("nome")` usado como valor.
    ExprImportar,
}

impl TipoSintaxe {
    /// Espaço, quebra de linha ou comentário.
    pub fn eh_trivia(self) -> bool {
        matches!(
            self,
            TipoSintaxe::Espaco
                | TipoSintaxe::QuebraLinha
                | TipoSintaxe::ComentarioLinha
                | TipoSintaxe::ComentarioBloco
        )
    }

    /// Comentário de linha ou de bloco.
    pub fn eh_comentario(self) -> bool {
        matches!(
            self,
            TipoSintaxe::ComentarioLinha | TipoSintaxe::ComentarioBloco
        )
    }

    /// Tipo de nó (os demais são tipos de token).
    pub fn eh_no(self) -> bool {
        self >= TipoSintaxe::Arquivo
    }

    /// Nó de expressão.
    pub fn eh_expressao(self) -> bool {
        self >= TipoSintaxe::ExprLiteral
    }

    /// O tipo do token que o lexador produziu. `NovaLinha` e `Fim` não viram
    /// tokens da árvore: as quebras de linha entram como trivia.
    pub fn de_token(tk: &Tk) -> Option<TipoSintaxe> {
        use TipoSintaxe as T;
        Some(match tk {
            Tk::Inteiro(_) => T::Inteiro,
            Tk::Real(_) => T::Real,
            Tk::Texto(_) => T::Texto,
            Tk::TextoInterpolado(_) => T::TextoInterpolado,
            Tk::Caractere(_) => T::Caractere,
            Tk::Regex(..) => T::Regex,
            Tk::Grande(_) => T::Grande,
            Tk::Nome(_) => T::Nome,
            Tk::Var => T::PalavraVar,
            Tk::Const => T::PalavraConst,
            Tk::Funcao => T::PalavraFuncao,
            Tk::Retorna => T::PalavraRetorna,
            Tk::Se => T::PalavraSe,
            Tk::Senao => T::PalavraSenao,
            Tk::Enquanto => T::PalavraEnquanto,
            Tk::Fazer => T::PalavraFazer,
            Tk::Repita => T::PalavraRepita,
            Tk::Ate => T::PalavraAte,
            Tk::Para => T::PalavraPara,
            Tk::Em => T::PalavraEm,
            Tk::Escolha => T::PalavraEscolha,
            Tk::Caso => T::PalavraCaso,
            Tk::Padrao => T::PalavraPadrao,
            Tk::Sustar => T::PalavraSustar,
            Tk::Continua => T::PalavraContinua,
            Tk::Verdadeiro => T::PalavraVerdadeiro,
            Tk::Falso => T::PalavraFalso,
            Tk::Nulo => T::PalavraNulo,
            Tk::E => T::PalavraE,
            Tk::Ou => T::PalavraOu,
            Tk::Nao => T::PalavraNao,
            Tk::Contem => T::PalavraContem,
            Tk::Assercao => T::PalavraAssercao,
            Tk::Entao => T::PalavraEntao,
            Tk::FimPara => T::PalavraFimPara,
            Tk::FimEnquanto => T::PalavraFimEnquanto,
            Tk::FimSe => T::PalavraFimSe,
            Tk::FimEscolha => T::PalavraFimEscolha,
            Tk::Reservada(_) => T::PalavraReservada,
            Tk::AbreParen => T::AbreParen,
            Tk::FechaParen => T::FechaParen,
            Tk::AbreColchete => T::AbreColchete,
            Tk::FechaColchete => T::FechaColchete,
            Tk::AbreChave => T::AbreChave,
            Tk::FechaChave => T::FechaChave,
            Tk::Virgula => T::Virgula,
            Tk::Ponto => T::Ponto,
            Tk::DoisPontos => T::DoisPontos,
            Tk::PontoEVirgula => T::PontoEVirgula,
            Tk::SetaDupla => T::SetaDupla,
            Tk::Interrogacao => T::Interrogacao,
            Tk::Exclamacao => T::Exclamacao,
            Tk::Cerquilha => T::Cerquilha,
            Tk::Arroba => T::Arroba,
            Tk::Reticencias => T::Reticencias,
            Tk::Mais => T::Mais,
            Tk::Menos => T::Menos,
            Tk::Asterisco => T::Asterisco,
            Tk::Barra => T::Barra,
            Tk::BarraInvertida => T::BarraInvertida,
            Tk::Porcento => T::Porcento,
            Tk::Potencia => T::Potencia,
            Tk::MaisMais => T::MaisMais,
            Tk::MenosMenos => T::MenosMenos,
            Tk::Atribui => T::Atribui,
            Tk::SetaEsquerda => T::SetaEsquerda,
            Tk::MaisIgual => T::MaisIgual,
            Tk::MenosIgual => T::MenosIgual,
            Tk::VezesIgual => T::VezesIgual,
            Tk::DivIgual => T::DivIgual,
            Tk::DivIntIgual => T::DivIntIgual,
            Tk::ModIgual => T::ModIgual,
            Tk::PotIgual => T::PotIgual,
            Tk::IgualIgual => T::IgualIgual,
            Tk::Diferente => T::Diferente,
            Tk::Menor => T::Menor,
            Tk::MenorIgual => T::MenorIgual,
            Tk::Maior => T::Maior,
            Tk::MaiorIgual => T::MaiorIgual,
            Tk::EComercial => T::EComercial,
            Tk::Barrinha => T::Barrinha,
            Tk::Circunflexo => T::Circunflexo,
            Tk::Til => T::Til,
            Tk::DeslocaEsq => T::DeslocaEsq,
            Tk::DeslocaDir => T::DeslocaDir,
            Tk::PontoPonto => T::PontoPonto,
            Tk::PontoPontoIgual => T::PontoPontoIgual,
            Tk::Coalescencia => T::Coalescencia,
            Tk::EIgual => T::EIgual,
            Tk::OuBitIgual => T::OuBitIgual,
            Tk::XouIgual => T::XouIgual,
            Tk::DeslocaEsqIgual => T::DeslocaEsqIgual,
            Tk::DeslocaDirIgual => T::DeslocaDirIgual,
            Tk::CoalescenciaIgual => T::CoalescenciaIgual,
            Tk::NovaLinha | Tk::Fim => return None,
        })
    }

    /// O nó de uma expressão da AST. `Alvo` (o objeto implícito de um `?.`)
    /// não tem texto próprio e não vira nó.
    pub fn de_expressao(e: &ExprK) -> Option<TipoSintaxe> {
        use TipoSintaxe as T;
        Some(match e {
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Texto(_)
            | ExprK::Caractere(_)
            | ExprK::Logico(_)
            | ExprK::Regex { .. }
            | ExprK::Grande(_)
            | ExprK::Nulo => T::ExprLiteral,
            ExprK::Interpolacao(_) => T::ExprInterpolacao,
            ExprK::Nome(_) => T::ExprNome,
            ExprK::Vetor(_) => T::ExprVetor,
            ExprK::Dicionario(_) => T::ExprDicionario,
            ExprK::Tupla(_) => T::ExprTupla,
            ExprK::Unaria(..) | ExprK::Tarefa(_) | ExprK::Aguardar(_) => T::ExprUnaria,
            ExprK::Binaria(..) => T::ExprBinaria,
            ExprK::Comparacao(..) => T::ExprComparacao,
            ExprK::Logica(..) => T::ExprLogica,
            ExprK::Ternario(..) => T::ExprTernario,
            ExprK::Coalescencia(..) => T::ExprCoalescencia,
            ExprK::Chamada { .. } => T::ExprChamada,
            ExprK::Membro { .. } => T::ExprMembro,
            ExprK::Indice(..) => T::ExprIndice,
            ExprK::CampoTupla(..) => T::ExprCampoTupla,
            ExprK::Desembrulhar(_) => T::ExprDesembrulhar,
            ExprK::Seguro { .. } => T::ExprSeguro,
            ExprK::Alvo => return None,
            ExprK::Lambda(_) => T::ExprLambda,
            ExprK::TipoDe(_) => T::ExprTipoDe,
            ExprK::Intervalo { .. } => T::ExprIntervalo,
            ExprK::Conjunto(_) => T::ExprConjunto,
            ExprK::Novo { .. } => T::ExprNovo,
            ExprK::Super { .. } => T::ExprSuper,
            ExprK::Eh { .. } => T::ExprEh,
            ExprK::Fatia { .. } => T::ExprFatia,
            ExprK::Compreensao(_) => T::ExprCompreensao,
            ExprK::Laco { .. } => T::ExprLaco,
            ExprK::ImportarDinamico(_) => T::ExprImportar,
            ExprK::Invalida => T::Erro,
        })
    }

    /// O nó de uma instrução da AST. A instrução que é só um bloco não ganha
    /// nó próprio: o nó `Bloco` já cobre o mesmo trecho.
    pub fn de_instrucao(i: &InstrK) -> Option<TipoSintaxe> {
        use TipoSintaxe as T;
        Some(match i {
            InstrK::Var { .. } => T::DeclVar,
            InstrK::Funcao(_) => T::DeclFuncao,
            InstrK::Expr(_) => T::ComandoExpr,
            InstrK::Atribuicao { .. } => T::Atribuicao,
            InstrK::Incremento { .. } => T::Incremento,
            InstrK::Se { .. } | InstrK::SeVar { .. } => T::ComandoSe,
            InstrK::Enquanto { .. } | InstrK::EnquantoVar { .. } => T::ComandoEnquanto,
            InstrK::Fazer { .. } => T::ComandoFazer,
            InstrK::Repita { .. } => T::ComandoRepita,
            InstrK::ParaNumerico { .. } | InstrK::ParaCada { .. } | InstrK::ParaC { .. } => {
                T::ComandoPara
            }
            InstrK::Escolha { .. } => T::ComandoEscolha,
            InstrK::Retorna(_) => T::ComandoRetorna,
            InstrK::Produzir(_) => T::ComandoProduzir,
            InstrK::Sustar(_) | InstrK::SustarValor { .. } => T::ComandoSustar,
            InstrK::ApelidoTipo { .. } => T::DeclApelido,
            InstrK::Externo(_) => T::DeclExterno,
            InstrK::Continua(_) => T::ComandoContinua,
            InstrK::Assercao { .. } => T::ComandoAssercao,
            InstrK::Bloco(_) => return None,
            InstrK::Classe(_) => T::DeclClasse,
            InstrK::Tente { .. } => T::ComandoTente,
            InstrK::Falhar(_) => T::ComandoFalhar,
            InstrK::Tendo { .. } => T::ComandoTendo,
            InstrK::Importar(_) => T::Importacao,
            InstrK::Exportar(_) => T::Exportacao,
            InstrK::Modulo(_) => T::DeclModulo,
            InstrK::Invalida => T::Erro,
        })
    }
}
