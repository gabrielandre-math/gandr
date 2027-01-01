//! Tipos que uma função de biblioteca nativa (`externo`) pode receber e
//! devolver, e a assinatura em C que o compilador grava para a chamada.
//!
//! A chamada não usa libffi: a máquina converte o ponteiro da função para um
//! tipo de função do Rust escolhido numa tabela pelas classes dos argumentos
//! (inteiro ou real) e do retorno. Por isso o conjunto é pequeno e fixo:
//!
//! | Gandr       | C              | código |
//! |-------------|----------------|--------|
//! | `inteiro`   | `long long`    | `I`    |
//! | `inteiro32` | `int`          | `i`    |
//! | `real`      | `double`       | `F`    |
//! | `texto`     | `const char *` | `T`    |
//! | `lógico`    | `int` (0 ou 1) | `L`    |
//! | `vazio`     | `void`         | `V`    |
//!
//! No máximo [`MAX_PARAMETROS`] parâmetros, sem valores padrão nem `...`.

use crate::tipos::Tipo;
use gandr_diagnosticos::sem_acentos;
use gandr_sintaxe::ast::{Funcao, TipoAst};

/// Mais parâmetros que isso a tabela de chamadas não cobre.
pub const MAX_PARAMETROS: usize = 6;

/// Um tipo de C aceito na fronteira com a biblioteca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoC {
    Inteiro64,
    Inteiro32,
    Real,
    Texto,
    Logico,
    Vazio,
}

impl TipoC {
    pub fn codigo(self) -> char {
        match self {
            TipoC::Inteiro64 => 'I',
            TipoC::Inteiro32 => 'i',
            TipoC::Real => 'F',
            TipoC::Texto => 'T',
            TipoC::Logico => 'L',
            TipoC::Vazio => 'V',
        }
    }

    pub fn de_codigo(c: char) -> Option<TipoC> {
        Some(match c {
            'I' => TipoC::Inteiro64,
            'i' => TipoC::Inteiro32,
            'F' => TipoC::Real,
            'T' => TipoC::Texto,
            'L' => TipoC::Logico,
            'V' => TipoC::Vazio,
            _ => return None,
        })
    }

    /// O tipo que o programa Gandr vê.
    pub fn tipo(self) -> Tipo {
        match self {
            TipoC::Inteiro64 | TipoC::Inteiro32 => Tipo::Inteiro,
            TipoC::Real => Tipo::Real,
            TipoC::Texto => Tipo::Texto,
            TipoC::Logico => Tipo::Logico,
            TipoC::Vazio => Tipo::Vazio,
        }
    }

    /// O tipo em C (para mensagens e documentação).
    pub fn nome_c(self) -> &'static str {
        match self {
            TipoC::Inteiro64 => "long long",
            TipoC::Inteiro32 => "int",
            TipoC::Real => "double",
            TipoC::Texto => "const char *",
            TipoC::Logico => "int",
            TipoC::Vazio => "void",
        }
    }
}

/// Os tipos aceitos, para as mensagens de erro.
pub const TIPOS_ACEITOS: &str = "inteiro, inteiro32, real, texto e lógico (e vazio no retorno)";

/// O tipo de C de uma anotação, se for um dos aceitos.
pub fn tipo_c(t: &TipoAst) -> Option<TipoC> {
    let TipoAst::Nome {
        nome, argumentos, ..
    } = t
    else {
        return None;
    };
    if !argumentos.is_empty() {
        return None;
    }
    Some(match sem_acentos(nome).as_str() {
        "inteiro" => TipoC::Inteiro64,
        "inteiro32" => TipoC::Inteiro32,
        "real" => TipoC::Real,
        "texto" => TipoC::Texto,
        "logico" => TipoC::Logico,
        "vazio" | "nada" => TipoC::Vazio,
        _ => return None,
    })
}

/// Assinatura em códigos: os parâmetros, `>` e o retorno (`FF>F` para
/// `pow(double, double): double`). Tipos não aceitos viram `?` (o
/// verificador já deu erro antes).
pub fn assinatura_c(f: &Funcao) -> String {
    let mut s: String = f
        .params
        .iter()
        .map(|p| {
            p.tipo
                .as_ref()
                .and_then(tipo_c)
                .map(TipoC::codigo)
                .unwrap_or('?')
        })
        .collect();
    s.push('>');
    s.push(match &f.retorno {
        None => 'V',
        Some(t) => tipo_c(t).map(TipoC::codigo).unwrap_or('?'),
    });
    s
}

/// Funções da máquina que o compilador usa para as funções externas. Não
/// ficam em `NATIVAS` (o programa não as chama pelo nome); entram logo depois
/// delas na tabela da máquina, na ordem daqui.
///
/// - `(externo carregar)(biblioteca, nomes)`: abre a biblioteca e procura os
///   símbolos, no lugar do bloco `externo` (os erros saem na linha dele).
/// - `(externo chamar)(biblioteca, nome, assinatura, args...)`: chama.
/// - `(tarefa)(f)`: roda a função sem argumentos `f` (a chamada de
///   `tarefa f(x)`) em outro núcleo e devolve a tarefa.
/// - `(aguardar)(t)`: espera a tarefa e devolve o valor.
/// - `(paralelo)(itens, corpo)`: `paralelo para cada`; `corpo` recebe um
///   item e devolve nulo, ou `[valor]` num `sustar`.
pub const NATIVAS_OCULTAS: [&str; 6] = [
    "(externo carregar)",
    "(externo chamar)",
    "(tarefa)",
    "(aguardar)",
    "(paralelo)",
    "escreva",
];

/// Posição de `(externo carregar)` na tabela de funções da máquina.
pub fn indice_carregar() -> u32 {
    crate::NATIVAS.len() as u32
}

/// Posição de `(externo chamar)` na tabela de funções da máquina.
pub fn indice_chamar() -> u32 {
    crate::NATIVAS.len() as u32 + 1
}

/// Posição de `(tarefa)` na tabela de funções da máquina.
pub fn indice_tarefa() -> u32 {
    crate::NATIVAS.len() as u32 + 2
}

/// Posição de `(aguardar)` na tabela de funções da máquina.
pub fn indice_aguardar() -> u32 {
    crate::NATIVAS.len() as u32 + 3
}

/// Posição de `(paralelo)` na tabela de funções da máquina.
pub fn indice_paralelo() -> u32 {
    crate::NATIVAS.len() as u32 + 4
}

/// Posição da `escreva` guardada num valor sem tipo. A de uma chamada escrita no
/// programa recebe sempre `separador` e `fim` nos dois últimos argumentos; esta
/// recebe só os valores.
pub fn indice_escreva_solta() -> u32 {
    crate::NATIVAS.len() as u32 + 5
}
