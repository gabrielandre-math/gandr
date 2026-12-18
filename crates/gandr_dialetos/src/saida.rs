//! Montagem do código Gandr traduzido, com o mapa de linhas e as funções
//! auxiliares que o programa traduzido precisa.

use crate::auxiliares;
use std::collections::BTreeSet;

/// Código Gandr em construção.
pub struct Saida {
    linhas: Vec<(String, u32)>,
    nivel: usize,
    /// Funções auxiliares pedidas (o nome define o código, em `auxiliares`).
    auxiliares: Vec<&'static str>,
    /// Módulos padrão que o programa traduzido importa.
    importacoes: BTreeSet<&'static str>,
    /// Linha de origem das próximas linhas emitidas.
    pub origem: u32,
    contador: usize,
}

impl Saida {
    pub fn new() -> Self {
        Saida {
            linhas: Vec::new(),
            nivel: 0,
            auxiliares: Vec::new(),
            importacoes: BTreeSet::new(),
            origem: 1,
            contador: 0,
        }
    }

    /// Emite uma linha com a indentação atual, ligada à linha de origem atual.
    /// Um texto com várias linhas vira várias linhas ligadas à mesma origem.
    pub fn linha(&mut self, texto: impl AsRef<str>) {
        let recuo = "    ".repeat(self.nivel);
        for l in texto.as_ref().split('\n') {
            if l.is_empty() {
                self.linhas.push((String::new(), self.origem));
            } else {
                self.linhas.push((format!("{recuo}{l}"), self.origem));
            }
        }
    }

    /// Começa a emitir um trecho à parte (corpo de uma função anônima),
    /// com um nível de indentação.
    pub fn isolar(&mut self) -> (usize, usize) {
        let marca = (self.linhas.len(), self.nivel);
        self.nivel = 1;
        marca
    }

    /// Termina o trecho começado em `isolar` e devolve suas linhas.
    pub fn desisolar(&mut self, marca: (usize, usize)) -> Vec<String> {
        self.nivel = marca.1;
        self.linhas.drain(marca.0..).map(|(l, _)| l).collect()
    }

    pub fn abrir(&mut self, texto: impl AsRef<str>) {
        self.linha(texto);
        self.nivel += 1;
    }

    pub fn fechar(&mut self, texto: impl AsRef<str>) {
        self.nivel = self.nivel.saturating_sub(1);
        self.linha(texto);
    }

    pub fn recuar(&mut self) {
        self.nivel = self.nivel.saturating_sub(1);
    }

    /// Pede uma função auxiliar (e as que ela usa).
    pub fn usar(&mut self, nome: &'static str) -> &'static str {
        if !self.auxiliares.contains(&nome) {
            for dep in auxiliares::dependencias(nome) {
                self.usar(dep);
            }
            for m in auxiliares::modulos(nome) {
                self.importacoes.insert(m);
            }
            self.auxiliares.push(nome);
        }
        nome
    }

    /// Alguma auxiliar usa recursos que não existem nos níveis iniciais
    /// (como `falhar`), então o programa traduzido não pode declarar nível.
    pub fn precisa_nivel_livre(&self) -> bool {
        self.auxiliares
            .iter()
            .any(|a| auxiliares::codigo(a).contains("falhar "))
    }

    pub fn importar(&mut self, modulo: &'static str) {
        self.importacoes.insert(modulo);
    }

    /// Nome novo para uma variável temporária.
    pub fn temporaria(&mut self, base: &str) -> String {
        self.contador += 1;
        format!("_g_{base}{}", self.contador)
    }

    /// Junta cabeçalho, importações, auxiliares e corpo.
    pub fn concluir(self, cabecalho: &[String], comentario: &str) -> (String, Vec<u32>) {
        let mut codigo = String::new();
        let mut mapa = Vec::new();
        // nunca duas linhas em branco seguidas
        let mut push = |linha: &str, origem: u32, codigo: &mut String| {
            if linha.is_empty() && (codigo.is_empty() || codigo.ends_with("\n\n")) {
                return;
            }
            codigo.push_str(linha);
            codigo.push('\n');
            mapa.push(origem);
        };
        for c in cabecalho {
            push(c, 1, &mut codigo);
        }
        push(comentario, 1, &mut codigo);
        for m in &self.importacoes {
            push(&format!("importar {m}"), 1, &mut codigo);
        }
        if !self.auxiliares.is_empty() {
            push("", 1, &mut codigo);
            push(
                "// Funções auxiliares para o comportamento do dialeto original.",
                1,
                &mut codigo,
            );
            for nome in &self.auxiliares {
                for l in auxiliares::codigo(nome).lines() {
                    push(l, 1, &mut codigo);
                }
            }
        }
        push("", 1, &mut codigo);
        for (l, o) in &self.linhas {
            push(l, *o, &mut codigo);
        }
        (codigo, mapa)
    }
}

impl Default for Saida {
    fn default() -> Self {
        Self::new()
    }
}

/// Texto Gandr entre aspas, com os escapes necessários.
pub fn literal_texto(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '$' => out.push_str("\\$"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\0' => out.push_str("\\0"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Tira um par de parênteses que envolve a expressão inteira, como em
/// `(a + b)`; deixa `(a + b) * (c + d)` como está. Na dúvida (textos com
/// interpolação), não mexe.
pub fn sem_parenteses_externos(s: String) -> String {
    if !s.starts_with('(') || !s.ends_with(')') || s.contains("${") {
        return s;
    }
    let b = s.as_bytes();
    let mut prof = 0usize;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            q @ (b'"' | b'`') => {
                i += 1;
                while i < b.len() && b[i] != q {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'(' => prof += 1,
            b')' => {
                prof -= 1;
                if prof == 0 && i != b.len() - 1 {
                    return s;
                }
            }
            _ => {}
        }
        i += 1;
    }
    if prof != 0 {
        return s;
    }
    s[1..s.len() - 1].to_string()
}

/// Caractere Gandr entre crases.
pub fn literal_caractere(c: char) -> String {
    match c {
        '`' => "`\\``".into(),
        '\\' => "`\\\\`".into(),
        '\n' => "`\\n`".into(),
        '\t' => "`\\t`".into(),
        '\r' => "`\\r`".into(),
        '\0' => "`\\0`".into(),
        c if (c as u32) < 0x20 => format!("`\\u{{{:x}}}`", c as u32),
        c => format!("`{c}`"),
    }
}

/// Número real escrito como literal Gandr (sempre com ponto decimal).
pub fn literal_real(s: &str) -> String {
    if s.contains('.') || s.contains('e') || s.contains('E') {
        s.to_string()
    } else {
        format!("{s}.0")
    }
}

/// Palavras que não podem ser usadas como nome no Gandr, além das reservadas.
const EVITAR: &[&str] = &[
    "cada", "de", "passo", "tipo", "como", "tudo", "escreva", "leia", "obter", "definir", "final",
    "padrão", "isto", "super",
];

/// Torna um nome do dialeto válido no Gandr sem colidir com palavras
/// reservadas, funções da biblioteca padrão ou nomes das funções auxiliares.
pub fn nome_gandr(nome: &str) -> String {
    let base = gandr_diagnosticos::sem_acentos(nome);
    let colide = gandr_sintaxe::token::palavra_reservada(nome).is_some()
        || gandr_sintaxe::token::palavra_reservada(&base.to_lowercase()).is_some()
        || EVITAR
            .iter()
            .any(|e| gandr_diagnosticos::sem_acentos(e) == base.to_lowercase())
        || gandr_semantica::NATIVAS.iter().any(|n| {
            let raiz = n.nome.split('.').next().unwrap_or(n.nome);
            gandr_diagnosticos::sem_acentos(raiz) == base
        })
        || gandr_semantica::nativas::ESPACOS
            .iter()
            .any(|e| gandr_diagnosticos::sem_acentos(e) == base)
        || gandr_diagnosticos::CLASSES_ERRO
            .iter()
            .any(|(c, _)| gandr_diagnosticos::sem_acentos(c) == base)
        || gandr_diagnosticos::CLASSES_EXTRAS
            .iter()
            .any(|c| gandr_diagnosticos::sem_acentos(c) == base)
        || base.starts_with("_g_");
    if colide {
        let novo = format!("{base}_");
        RENOMEADOS.with(|r| {
            let mut r = r.borrow_mut();
            if !r.iter().any(|(de, _)| de == nome) {
                r.push((nome.to_string(), novo.clone()));
            }
        });
        novo
    } else {
        base
    }
}

thread_local! {
    /// Nomes do programa original que `nome_gandr` trocou nesta tradução.
    static RENOMEADOS: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Começa a anotar os nomes trocados por `nome_gandr`.
pub(crate) fn limpar_renomeados() {
    RENOMEADOS.with(|r| r.borrow_mut().clear());
}

/// Os nomes trocados desde `limpar_renomeados`: (nome original, nome no Gandr).
pub(crate) fn tirar_renomeados() -> Vec<(String, String)> {
    RENOMEADOS.with(|r| std::mem::take(&mut *r.borrow_mut()))
}

#[cfg(test)]
mod testes {
    use super::sem_parenteses_externos as s;

    #[test]
    fn parenteses_de_fora() {
        assert_eq!(s("(a + b)".into()), "a + b");
        assert_eq!(s("((a + b) * c)".into()), "(a + b) * c");
        assert_eq!(s("(a + b) * (c + d)".into()), "(a + b) * (c + d)");
        assert_eq!(s("(\")\" + x)".into()), "\")\" + x");
        assert_eq!(s("(\"(\" + x) + (y)".into()), "(\"(\" + x) + (y)");
        assert_eq!(s("(`)` == c)".into()), "`)` == c");
        assert_eq!(s("f(a)".into()), "f(a)");
        assert_eq!(s("(\"${(x)}\")".into()), "(\"${(x)}\")");
    }
}
