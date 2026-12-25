//! Diagnósticos do Gandr.
//!
//! Todo erro, aviso ou dica tem um código fixo (`E2001`, `W0101`, `D0001`),
//! posição exata (linha e coluna), trecho sublinhado, explicação e, quando
//! possível, sugestão de correção. O mesmo tipo é usado pelo verificador, pela
//! máquina virtual e por todas as ferramentas, então a mensagem é igual na
//! linha de comando, nos testes e no editor.

mod catalogo;
mod fonte;
pub mod grafemas;
pub mod numeros;
pub mod regex;
mod render;
mod sistema;
pub mod visualizar;

pub use catalogo::{explicacao_longa, titulo_do_codigo, CODIGOS};
pub use fonte::{Fonte, Posicao, Span};
pub use render::{renderizar_json, renderizar_terminal, Estilo};
pub use sistema::erro_sistema;

/// Gravidade de um diagnóstico.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severidade {
    /// Dica pedagógica (código `D`).
    Dica,
    /// Aviso (código `W`): o programa roda, mas algo parece errado.
    Aviso,
    /// Erro (códigos `E`): o programa não roda.
    Erro,
}

impl Severidade {
    pub fn nome(self) -> &'static str {
        match self {
            Severidade::Dica => "dica",
            Severidade::Aviso => "aviso",
            Severidade::Erro => "erro",
        }
    }
}

/// Um trecho marcado no código, com uma mensagem curta.
#[derive(Debug, Clone, PartialEq)]
pub struct Rotulo {
    pub span: Span,
    pub mensagem: String,
    /// O rótulo principal é sublinhado com `^`; os secundários com `-`.
    pub principal: bool,
}

/// Um quadro da pilha de chamadas, usado nos erros de execução.
#[derive(Debug, Clone, PartialEq)]
pub struct Quadro {
    pub funcao: String,
    pub span: Span,
}

/// Um diagnóstico completo.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostico {
    pub codigo: &'static str,
    pub severidade: Severidade,
    pub mensagem: String,
    pub rotulos: Vec<Rotulo>,
    pub explicacao: Option<String>,
    pub sugestao: Option<String>,
    pub notas: Vec<String>,
    pub pilha: Vec<Quadro>,
}

impl Diagnostico {
    fn novo(codigo: &'static str, severidade: Severidade, mensagem: impl Into<String>) -> Self {
        Diagnostico {
            codigo,
            severidade,
            mensagem: mensagem.into(),
            rotulos: Vec::new(),
            explicacao: None,
            sugestao: None,
            notas: Vec::new(),
            pilha: Vec::new(),
        }
    }

    pub fn erro(codigo: &'static str, mensagem: impl Into<String>) -> Self {
        Self::novo(codigo, Severidade::Erro, mensagem)
    }

    pub fn aviso(codigo: &'static str, mensagem: impl Into<String>) -> Self {
        Self::novo(codigo, Severidade::Aviso, mensagem)
    }

    pub fn dica(codigo: &'static str, mensagem: impl Into<String>) -> Self {
        Self::novo(codigo, Severidade::Dica, mensagem)
    }

    /// Marca o trecho principal.
    pub fn em(mut self, span: Span, mensagem: impl Into<String>) -> Self {
        self.rotulos.push(Rotulo {
            span,
            mensagem: mensagem.into(),
            principal: true,
        });
        self
    }

    /// Marca um trecho secundário.
    pub fn tambem(mut self, span: Span, mensagem: impl Into<String>) -> Self {
        self.rotulos.push(Rotulo {
            span,
            mensagem: mensagem.into(),
            principal: false,
        });
        self
    }

    pub fn explicando(mut self, texto: impl Into<String>) -> Self {
        self.explicacao = Some(texto.into());
        self
    }

    pub fn sugerindo(mut self, texto: impl Into<String>) -> Self {
        self.sugestao = Some(texto.into());
        self
    }

    pub fn com_nota(mut self, texto: impl Into<String>) -> Self {
        self.notas.push(texto.into());
        self
    }

    /// Posição do rótulo principal (ou do primeiro rótulo), usada para ordenar.
    pub fn span_principal(&self) -> Option<Span> {
        self.rotulos
            .iter()
            .find(|r| r.principal)
            .or_else(|| self.rotulos.first())
            .map(|r| r.span)
    }

    pub fn eh_erro(&self) -> bool {
        self.severidade == Severidade::Erro
    }
}

/// Ordena diagnósticos pela posição no arquivo, como o aluno lê o código.
pub fn ordenar(diags: &mut [Diagnostico]) {
    diags.sort_by_key(|d| d.span_principal().map(|s| s.inicio).unwrap_or(u32::MAX));
}

/// Distância de edição (Levenshtein) entre dois textos, contada em caracteres.
pub fn distancia_edicao(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut anterior: Vec<usize> = (0..=b.len()).collect();
    let mut atual = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        atual[0] = i;
        for j in 1..=b.len() {
            let custo = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            atual[j] = (anterior[j] + 1)
                .min(atual[j - 1] + 1)
                .min(anterior[j - 1] + custo);
        }
        std::mem::swap(&mut anterior, &mut atual);
    }
    anterior[b.len()]
}

/// Posição (a partir de 0) de um nome ordinal: `primeiro` é 0, `décimo` é 9.
/// Usado no acesso a tuplas por nome (`t.segundo`).
pub fn ordinal(nome: &str) -> Option<usize> {
    const ORDINAIS: [&str; 10] = [
        "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "setimo", "oitavo", "nono",
        "decimo",
    ];
    let n = sem_acentos(nome);
    ORDINAIS.iter().position(|o| *o == n)
}

/// O mesmo nome, com ou sem acento (`parametro` e `parâmetro`).
pub fn mesmo_nome(a: &str, b: &str) -> bool {
    a == b || ((!a.is_ascii() || !b.is_ascii()) && sem_acentos(a) == sem_acentos(b))
}

/// Remove acentos de letras latinas comuns, para comparar `media` com `média`.
pub fn sem_acentos(texto: &str) -> String {
    // quase todo nome já vem sem acento
    if texto.is_ascii() {
        return texto.to_string();
    }
    texto
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'É' | 'È' | 'Ê' | 'Ë' => 'E',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
            'ç' => 'c',
            'Ç' => 'C',
            outro => outro,
        })
        .collect()
}

/// Escolhe, entre os candidatos, o nome mais parecido com `alvo`
/// ("você quis dizer ...?"). Diferenças só de acento contam como iguais.
pub fn mais_parecido<'a>(
    alvo: &str,
    candidatos: impl IntoIterator<Item = &'a str>,
) -> Option<&'a str> {
    let alvo_norm = sem_acentos(alvo).to_lowercase();
    let limite = match alvo.chars().count() {
        0..=2 => 1,
        3..=5 => 2,
        _ => 3,
    };
    let mut melhor: Option<(&str, usize)> = None;
    for c in candidatos {
        if c == alvo {
            continue;
        }
        let d = distancia_edicao(&alvo_norm, &sem_acentos(c).to_lowercase());
        if d <= limite && melhor.is_none_or(|(_, md)| d < md) {
            melhor = Some((c, d));
        }
    }
    melhor.map(|(c, _)| c)
}

/// Classes de erro embutidas, na ordem em que viram globais (a mesma no
/// verificador e na máquina virtual). Cada uma traz o nome da classe mãe.
pub const CLASSES_ERRO: &[(&str, &str)] = &[
    ("Erro", ""),
    ("ErroDeValor", "Erro"),
    ("ErroDeTipo", "Erro"),
    ("ErroDeIndice", "Erro"),
    ("ErroDeChave", "Erro"),
    ("ErroDeConversao", "Erro"),
    ("ErroAritmetico", "Erro"),
    ("ErroDeNulo", "Erro"),
    ("ErroDeArquivo", "Erro"),
    ("ErroDeAssercao", "Erro"),
    ("ErroDeEstouroDePilha", "Erro"),
    ("ErroNaoImplementado", "Erro"),
];

/// Campos de todo objeto de erro, nesta ordem.
pub const CAMPOS_ERRO: &[&str] = &["mensagem", "causa", "pilha"];

/// Interfaces e registros embutidos, que vêm logo depois das classes de erro
/// entre as globais (a mesma ordem no verificador e na máquina virtual).
pub const CLASSES_EXTRAS: &[&str] = &["Comparavel", "Iterador", "Iteravel", "Reflexao", "Medicao"];

/// Campos do registro `Reflexão` devolvido por `refletir`, nesta ordem.
pub const CAMPOS_REFLEXAO: &[&str] = &[
    "nome",
    "tipo",
    "pai",
    "campos",
    "metodos",
    "decoradores",
    "decoradoresDe",
];

/// Campos do registro `Medição` devolvido por `medir { }`, nesta ordem.
/// Todos são inteiros, menos `tempo` (milissegundos, real).
pub const CAMPOS_MEDICAO: &[&str] = &[
    "comparacoes",
    "trocas",
    "atribuicoes",
    "acessos",
    "chamadas",
    "alocacoes",
    "passos",
    "tempo",
];

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn distancia_basica() {
        assert_eq!(distancia_edicao("soma", "some"), 1);
        assert_eq!(distancia_edicao("", "abc"), 3);
        assert_eq!(distancia_edicao("média", "media"), 1);
    }

    #[test]
    fn sugere_nome_com_acento() {
        let nomes = ["média", "total", "contador"];
        assert_eq!(mais_parecido("media", nomes), Some("média"));
        assert_eq!(mais_parecido("contdor", nomes), Some("contador"));
        assert_eq!(mais_parecido("xyz", nomes), None);
    }
}
