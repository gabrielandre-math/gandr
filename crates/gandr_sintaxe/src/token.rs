use gandr_diagnosticos::Span;

/// Parte de um texto com interpolação: `"Olá, ${nome}!"`.
#[derive(Debug, Clone, PartialEq)]
pub enum ParteTexto {
    Literal(String),
    /// Código entre `${` e `}`. `inicio` é o deslocamento do código no arquivo,
    /// para que os erros dentro da interpolação apontem o lugar certo.
    /// `casas` vem do formato opcional `${valor:.2}`.
    Codigo {
        texto: String,
        inicio: u32,
        casas: Option<u8>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tk {
    // Literais e nomes
    Inteiro(i64),
    Real(f64),
    Texto(String),
    TextoInterpolado(Vec<ParteTexto>),
    Caractere(char),
    /// `r/padrão/opções`
    Regex(String, String),
    /// `123g`: inteiro grande, com os dígitos em base 10 (sem `_`).
    Grande(String),
    Nome(String),

    // Palavras reservadas (cada conceito tem um único token, com ou sem acento)
    Var,
    Const,
    Funcao,
    Retorna,
    Se,
    Senao,
    Enquanto,
    Fazer,
    Repita,
    Ate,
    Para,
    Em,
    Escolha,
    Caso,
    Padrao,
    Sustar,
    Continua,
    Verdadeiro,
    Falso,
    Nulo,
    E,
    Ou,
    Nao,
    Contem,
    Assercao,
    /// `então`, `fimpara`, `fimenquanto`, `fimse` e `fimescolha`: os blocos no
    /// estilo do VisuAlg (`se x > 0 então ... fimse`), que valem junto com as chaves.
    Entao,
    FimPara,
    FimEnquanto,
    FimSe,
    FimEscolha,
    /// Palavra reservada para fases seguintes (classe, tente, importar...).
    Reservada(String),

    // Pontuação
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

    // Operadores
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
    /// `&=`, `|=`, `^=`, `<<=`, `>>=` e `??=`.
    EIgual,
    OuBitIgual,
    XouIgual,
    DeslocaEsqIgual,
    DeslocaDirIgual,
    CoalescenciaIgual,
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

    NovaLinha,
    Fim,
}

impl Tk {
    /// Como o token aparece nas mensagens de erro.
    pub fn descricao(&self) -> String {
        match self {
            Tk::Inteiro(n) => format!("o número `{n}`"),
            Tk::Real(n) => format!("o número `{n}`"),
            Tk::Texto(_) | Tk::TextoInterpolado(_) => "um texto".into(),
            Tk::Caractere(_) => "um caractere".into(),
            Tk::Regex(..) => "um regex".into(),
            Tk::Grande(n) => format!("o número `{n}g`"),
            Tk::Nome(n) => format!("o nome `{n}`"),
            Tk::Reservada(p) => format!("a palavra reservada `{p}`"),
            Tk::NovaLinha => "o fim da linha".into(),
            Tk::Fim => "o fim do arquivo".into(),
            outro => format!("`{}`", outro.simbolo()),
        }
    }

    pub fn simbolo(&self) -> &'static str {
        match self {
            Tk::Var => "var",
            Tk::Const => "const",
            Tk::Funcao => "função",
            Tk::Retorna => "retorna",
            Tk::Se => "se",
            Tk::Senao => "senão",
            Tk::Enquanto => "enquanto",
            Tk::Fazer => "fazer",
            Tk::Repita => "repita",
            Tk::Ate => "até",
            Tk::Para => "para",
            Tk::Em => "em",
            Tk::Escolha => "escolha",
            Tk::Caso => "caso",
            Tk::Padrao => "padrão",
            Tk::Sustar => "sustar",
            Tk::Continua => "continua",
            Tk::Verdadeiro => "verdadeiro",
            Tk::Falso => "falso",
            Tk::Nulo => "nulo",
            Tk::E => "e",
            Tk::Ou => "ou",
            Tk::Nao => "não",
            Tk::Contem => "contém",
            Tk::Assercao => "asserção",
            Tk::Entao => "então",
            Tk::FimPara => "fimpara",
            Tk::FimEnquanto => "fimenquanto",
            Tk::FimSe => "fimse",
            Tk::FimEscolha => "fimescolha",
            Tk::AbreParen => "(",
            Tk::FechaParen => ")",
            Tk::AbreColchete => "[",
            Tk::FechaColchete => "]",
            Tk::AbreChave => "{",
            Tk::FechaChave => "}",
            Tk::Virgula => ",",
            Tk::Ponto => ".",
            Tk::DoisPontos => ":",
            Tk::PontoEVirgula => ";",
            Tk::SetaDupla => "=>",
            Tk::Interrogacao => "?",
            Tk::Exclamacao => "!",
            Tk::Cerquilha => "#",
            Tk::Arroba => "@",
            Tk::Reticencias => "...",
            Tk::Mais => "+",
            Tk::Menos => "-",
            Tk::Asterisco => "*",
            Tk::Barra => "/",
            Tk::BarraInvertida => "\\",
            Tk::Porcento => "%",
            Tk::Potencia => "**",
            Tk::MaisMais => "++",
            Tk::MenosMenos => "--",
            Tk::Atribui => "=",
            Tk::SetaEsquerda => "<-",
            Tk::MaisIgual => "+=",
            Tk::MenosIgual => "-=",
            Tk::VezesIgual => "*=",
            Tk::DivIgual => "/=",
            Tk::DivIntIgual => "\\=",
            Tk::ModIgual => "%=",
            Tk::PotIgual => "**=",
            Tk::EIgual => "&=",
            Tk::OuBitIgual => "|=",
            Tk::XouIgual => "^=",
            Tk::DeslocaEsqIgual => "<<=",
            Tk::DeslocaDirIgual => ">>=",
            Tk::CoalescenciaIgual => "??=",
            Tk::IgualIgual => "==",
            Tk::Diferente => "!=",
            Tk::Menor => "<",
            Tk::MenorIgual => "<=",
            Tk::Maior => ">",
            Tk::MaiorIgual => ">=",
            Tk::EComercial => "&",
            Tk::Barrinha => "|",
            Tk::Circunflexo => "^",
            Tk::Til => "~",
            Tk::DeslocaEsq => "<<",
            Tk::DeslocaDir => ">>",
            Tk::PontoPonto => "..",
            Tk::PontoPontoIgual => "..=",
            Tk::Coalescencia => "??",
            _ => "?",
        }
    }

    pub fn eh_palavra_reservada(&self) -> bool {
        matches!(
            self,
            Tk::Var
                | Tk::Const
                | Tk::Funcao
                | Tk::Retorna
                | Tk::Se
                | Tk::Senao
                | Tk::Enquanto
                | Tk::Fazer
                | Tk::Repita
                | Tk::Ate
                | Tk::Para
                | Tk::Em
                | Tk::Escolha
                | Tk::Caso
                | Tk::Padrao
                | Tk::Sustar
                | Tk::Continua
                | Tk::Verdadeiro
                | Tk::Falso
                | Tk::Nulo
                | Tk::E
                | Tk::Ou
                | Tk::Nao
                | Tk::Contem
                | Tk::Assercao
                | Tk::Entao
                | Tk::FimPara
                | Tk::FimEnquanto
                | Tk::FimSe
                | Tk::FimEscolha
                | Tk::Reservada(_)
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub tk: Tk,
    pub span: Span,
}

/// Reconhece palavras reservadas. Acentos são opcionais (`funcao` = `função`)
/// e as formas no infinitivo também valem (`retornar` = `retorna`).
pub fn palavra_reservada(texto: &str) -> Option<Tk> {
    if texto == "é" {
        return Some(Tk::Reservada("é".into()));
    }
    // quase todo nome é ASCII: sem acento para tirar, nada a copiar
    let n: std::borrow::Cow<str> = if texto.is_ascii() {
        std::borrow::Cow::Borrowed(texto)
    } else {
        std::borrow::Cow::Owned(gandr_diagnosticos::sem_acentos(texto))
    };
    Some(match n.as_ref() {
        "var" | "variavel" => Tk::Var,
        "const" | "constante" | "fixo" => Tk::Const,
        "funcao" => Tk::Funcao,
        "retorna" | "retornar" => Tk::Retorna,
        "se" => Tk::Se,
        "senao" => Tk::Senao,
        "enquanto" => Tk::Enquanto,
        "fazer" | "faca" => Tk::Fazer,
        "repita" | "repetir" => Tk::Repita,
        "ate" => Tk::Ate,
        "para" => Tk::Para,
        "em" => Tk::Em,
        "escolha" | "escolher" => Tk::Escolha,
        "caso" => Tk::Caso,
        "padrao" | "outrocaso" => Tk::Padrao,
        "sustar" => Tk::Sustar,
        "continua" | "continuar" => Tk::Continua,
        "verdadeiro" => Tk::Verdadeiro,
        "falso" => Tk::Falso,
        "nulo" => Tk::Nulo,
        "e" => Tk::E,
        "ou" => Tk::Ou,
        "nao" => Tk::Nao,
        "contem" => Tk::Contem,
        "assercao" => Tk::Assercao,
        "entao" => Tk::Entao,
        "fimpara" => Tk::FimPara,
        "fimenquanto" => Tk::FimEnquanto,
        "fimse" => Tk::FimSe,
        "fimescolha" => Tk::FimEscolha,
        "classe" | "interface" | "enumeracao" | "registro" | "extensao" | "modulo" | "novo"
        | "isto" | "super" | "herda" | "implementa" | "mescla" | "construtor" | "publico"
        | "privado" | "protegido" | "estatico" | "abstrata" | "abstrato" | "operador"
        | "estrangeira" | "tente" | "tentar" | "pegue" | "pegar" | "finalmente" | "falhar"
        | "tendo" | "importar" | "exportar" | "assincrona" | "aguardar" | "produzir" | "tarefa" => {
            Tk::Reservada(texto.to_string())
        }
        _ => return None,
    })
}

/// Quando chega cada palavra reservada que ainda não funciona (completa a
/// frase "`palavra` faz parte da especificação do Gandr e chega na ...").
pub fn fase_da_reservada(palavra: &str) -> &'static str {
    match gandr_diagnosticos::sem_acentos(palavra).as_str() {
        "assincrona" | "aguardar" | "produzir" | "tarefa" => {
            "versão que trouxer programação assíncrona (por enquanto a palavra só fica reservada)"
        }
        "estrangeira" => "versão que trouxer classes estrangeiras, no nível completo",
        _ => "próxima versão do Gandr",
    }
}
