//! Lexador: transforma o texto do programa numa sequência de tokens.

use crate::token::{palavra_reservada, ParteTexto, Tk, Token};
use gandr_diagnosticos::{Diagnostico, Span};

pub struct Lexer<'a> {
    fonte: &'a str,
    chars: Vec<(usize, char)>,
    pos: usize,
    base: u32,
    pub tokens: Vec<Token>,
    pub diagnosticos: Vec<Diagnostico>,
    /// No modo sem perdas, o que não virou token (veja `tokenizar_com_trivia`).
    trivia: Option<Vec<Trivia>>,
}

/// O que fica entre os tokens e o parser não vê.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoTrivia {
    /// Espaços, tabulações, `\r` e a marca de ordem de bytes seguidos.
    Espaco,
    /// Cada `\n` (inclusive os que o modo normal junta num só `NovaLinha`).
    QuebraLinha,
    /// `// ...` até o fim da linha, sem a quebra.
    ComentarioLinha,
    /// `/* ... */`, até o fim do arquivo se não foi fechado.
    ComentarioBloco,
    /// Símbolo não reconhecido (o erro já foi registrado).
    Desconhecido,
}

/// Um pedaço do texto que não virou token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trivia {
    pub tipo: TipoTrivia,
    pub span: Span,
}

/// Separa o texto em tokens. `base` é o deslocamento do trecho no arquivo
/// (diferente de zero quando o trecho é o código de uma interpolação).
pub fn tokenizar(fonte: &str, base: u32) -> (Vec<Token>, Vec<Diagnostico>) {
    let mut lx = Lexer {
        fonte,
        chars: fonte.char_indices().collect(),
        pos: 0,
        base,
        tokens: Vec::new(),
        diagnosticos: Vec::new(),
        trivia: None,
    };
    lx.executar();
    (lx.tokens, lx.diagnosticos)
}

/// Modo sem perdas: os mesmos tokens e diagnósticos de `tokenizar`, mais a
/// trivia (espaços, quebras de linha, comentários e símbolos desconhecidos).
/// Tokens e trivia juntos cobrem o texto inteiro; a árvore concreta é montada
/// a partir deles.
pub fn tokenizar_com_trivia(fonte: &str, base: u32) -> (Vec<Token>, Vec<Trivia>, Vec<Diagnostico>) {
    let mut lx = Lexer {
        fonte,
        chars: fonte.char_indices().collect(),
        pos: 0,
        base,
        tokens: Vec::new(),
        diagnosticos: Vec::new(),
        trivia: Some(Vec::new()),
    };
    lx.executar();
    (lx.tokens, lx.trivia.unwrap_or_default(), lx.diagnosticos)
}

impl<'a> Lexer<'a> {
    fn atual(&self) -> Option<char> {
        self.chars.get(self.pos).map(|&(_, c)| c)
    }

    fn espiar(&self, n: usize) -> Option<char> {
        self.chars.get(self.pos + n).map(|&(_, c)| c)
    }

    fn byte(&self) -> usize {
        self.chars
            .get(self.pos)
            .map(|&(b, _)| b)
            .unwrap_or(self.fonte.len())
    }

    fn span(&self, inicio: usize) -> Span {
        Span::new(
            inicio + self.base as usize,
            self.byte() + self.base as usize,
        )
    }

    fn empurrar(&mut self, tk: Tk, inicio: usize) {
        let span = self.span(inicio);
        if tk == Tk::NovaLinha
            && matches!(
                self.tokens.last(),
                Some(Token {
                    tk: Tk::NovaLinha,
                    ..
                }) | None
            )
        {
            return;
        }
        self.tokens.push(Token { tk, span });
    }

    fn erro(&mut self, d: Diagnostico) {
        self.diagnosticos.push(d);
    }

    /// Guarda a trivia de `inicio` até a posição atual (só no modo sem perdas).
    fn guardar_trivia(&mut self, tipo: TipoTrivia, inicio: usize) {
        let span = self.span(inicio);
        let Some(v) = self.trivia.as_mut() else {
            return;
        };
        match v.last_mut() {
            Some(t)
                if tipo == TipoTrivia::Espaco && t.tipo == tipo && t.span.fim == span.inicio =>
            {
                t.span.fim = span.fim;
            }
            _ => v.push(Trivia { tipo, span }),
        }
    }

    fn executar(&mut self) {
        while let Some(c) = self.atual() {
            let inicio = self.byte();
            match c {
                '\n' => {
                    self.pos += 1;
                    self.guardar_trivia(TipoTrivia::QuebraLinha, inicio);
                    self.empurrar(Tk::NovaLinha, inicio);
                }
                ' ' | '\t' | '\r' | '\u{feff}' => {
                    self.pos += 1;
                    self.guardar_trivia(TipoTrivia::Espaco, inicio);
                }
                '/' if self.espiar(1) == Some('/') => {
                    while let Some(c) = self.atual() {
                        if c == '\n' {
                            break;
                        }
                        self.pos += 1;
                    }
                    self.guardar_trivia(TipoTrivia::ComentarioLinha, inicio);
                }
                '/' if self.espiar(1) == Some('*') => {
                    self.comentario_bloco();
                    self.guardar_trivia(TipoTrivia::ComentarioBloco, inicio);
                }
                '"' | '\'' => self.texto(c, false),
                'c' if self.espiar(1) == Some('"') => {
                    self.pos += 1;
                    self.texto('"', true);
                }
                '`' => self.caractere(),
                'r' if self.espiar(1) == Some('/') && self.regex() => {}
                c if c.is_ascii_digit() => self.numero(),
                c if c.is_alphabetic() || c == '_' => self.nome(),
                _ => self.simbolo(),
            }
        }
        let fim = self.fonte.len();
        let span = Span::new(fim + self.base as usize, fim + self.base as usize);
        if !matches!(
            self.tokens.last(),
            Some(Token {
                tk: Tk::NovaLinha,
                ..
            }) | None
        ) {
            self.tokens.push(Token {
                tk: Tk::NovaLinha,
                span,
            });
        }
        self.tokens.push(Token { tk: Tk::Fim, span });
    }

    fn comentario_bloco(&mut self) {
        let inicio = self.byte();
        self.pos += 2;
        let mut nivel = 1;
        while nivel > 0 {
            match (self.atual(), self.espiar(1)) {
                (None, _) => {
                    let span =
                        Span::new(inicio + self.base as usize, inicio + 2 + self.base as usize);
                    self.erro(
                        Diagnostico::erro("E0004", "comentário de bloco não foi fechado")
                            .em(span, "o comentário começa aqui")
                            .sugerindo("feche o comentário com */"),
                    );
                    return;
                }
                (Some('*'), Some('/')) => {
                    nivel -= 1;
                    self.pos += 2;
                }
                (Some('/'), Some('*')) => {
                    nivel += 1;
                    self.pos += 2;
                }
                _ => self.pos += 1,
            }
        }
    }

    /// `r/padrão/opções`. Só vale onde um valor pode começar (depois de um
    /// valor, `r/2/3` é divisão) e quando a `/` que fecha está na mesma linha,
    /// seguida só de opções conhecidas. Fora disso devolve falso e nada é lido.
    fn regex(&mut self) -> bool {
        let depois_de_valor = matches!(
            self.tokens.last().map(|t| &t.tk),
            Some(
                Tk::Inteiro(_)
                    | Tk::Real(_)
                    | Tk::Texto(_)
                    | Tk::TextoInterpolado(_)
                    | Tk::Caractere(_)
                    | Tk::Regex(..)
                    | Tk::Grande(_)
                    | Tk::Nome(_)
                    | Tk::Verdadeiro
                    | Tk::Falso
                    | Tk::Nulo
                    | Tk::FechaParen
                    | Tk::FechaColchete
                    | Tk::FechaChave
            )
        );
        // `r//` é `r` seguido de comentário; `r/*` também
        if depois_de_valor || matches!(self.espiar(2), Some('/' | '*') | None) {
            return false;
        }
        let inicio = self.byte();
        // primeiro com `/` livre dentro de `[ ]`; se a linha acabar sem fechar
        // (um `[` sem `]`), a primeira `/` fecha e o erro aponta o colchete
        let Some((padrao, mut i)) = self.corpo_regex(true).or_else(|| self.corpo_regex(false))
        else {
            return false;
        };
        let mut opcoes = String::new();
        while let Some(c) = self.espiar(i).filter(|c| c.is_alphanumeric() || *c == '_') {
            opcoes.push(c);
            i += 1;
        }
        if gandr_diagnosticos::regex::validar_opcoes(&opcoes).is_err() {
            return false;
        }
        self.pos += i;
        if let Err(msg) = gandr_diagnosticos::regex::validar_padrao(&padrao) {
            let s = self.span(inicio);
            self.erro(
                Diagnostico::erro("E0008", "regex mal escrito")
                    .em(s, msg)
                    .sugerindo("para usar um destes símbolos como caractere comum, ponha `\\` antes: `\\(`, `\\[`, `\\*`"),
            );
        }
        self.empurrar(Tk::Regex(padrao, opcoes), inicio);
        true
    }

    /// Padrão de `r/.../` (com `\/` trocado por `/`) e a posição logo depois
    /// da `/` que fecha, ou `None` se a linha acaba antes.
    fn corpo_regex(&self, classes: bool) -> Option<(String, usize)> {
        let mut i = 2;
        let mut padrao = String::new();
        let mut em_classe = false;
        loop {
            match self.espiar(i) {
                None | Some('\n') => return None,
                Some('\\') => match self.espiar(i + 1) {
                    None | Some('\n') => return None,
                    Some('/') => {
                        padrao.push('/');
                        i += 2;
                    }
                    Some(c) => {
                        padrao.push('\\');
                        padrao.push(c);
                        i += 2;
                    }
                },
                Some('/') if !em_classe => break,
                Some(c) => {
                    if c == '[' && classes {
                        em_classe = true;
                    } else if c == ']' {
                        em_classe = false;
                    }
                    padrao.push(c);
                    i += 1;
                }
            }
        }
        Some((padrao, i + 1))
    }

    fn nome(&mut self) {
        let inicio = self.byte();
        while let Some(c) = self.atual() {
            if c.is_alphanumeric() || c == '_' || crate::nfc::eh_marca(c) {
                self.pos += 1;
            } else {
                break;
            }
        }
        // `e` seguido do acento combinante vira `é`: os dois jeitos são o mesmo nome.
        let texto = crate::nfc::nfc(&self.fonte[inicio..self.byte()]);
        let tk = palavra_reservada(&texto).unwrap_or(Tk::Nome(texto));
        self.empurrar(tk, inicio);
    }

    fn numero(&mut self) {
        let inicio = self.byte();
        let prefixo = if self.atual() == Some('0') {
            match self.espiar(1) {
                Some('x') | Some('X') => Some(16),
                Some('b') | Some('B') => Some(2),
                Some('o') | Some('O') => Some(8),
                _ => None,
            }
        } else {
            None
        };
        if let Some(raiz) = prefixo {
            self.pos += 2;
            let ini_digitos = self.byte();
            while let Some(c) = self.atual() {
                if c.is_ascii_alphanumeric() || c == '_' {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            let digitos: String = self.fonte[ini_digitos..self.byte()]
                .chars()
                .filter(|&c| c != '_')
                .collect();
            match i64::from_str_radix(&digitos, raiz) {
                Ok(n) if !digitos.is_empty() => self.empurrar(Tk::Inteiro(n), inicio),
                _ => {
                    let span = self.span(inicio);
                    self.erro(
                        Diagnostico::erro("E0003", "número inválido")
                            .em(span, format!("não é um número válido na base {raiz}")),
                    );
                    self.empurrar(Tk::Inteiro(0), inicio);
                }
            }
            return;
        }

        let mut real = false;
        self.digitos();
        if self.atual() == Some('.') && self.espiar(1).is_some_and(|c| c.is_ascii_digit()) {
            real = true;
            self.pos += 1;
            self.digitos();
        }
        if matches!(self.atual(), Some('e') | Some('E')) {
            let depois = self.espiar(1);
            let depois2 = self.espiar(2);
            let tem_expoente = depois.is_some_and(|c| c.is_ascii_digit())
                || (matches!(depois, Some('+') | Some('-'))
                    && depois2.is_some_and(|c| c.is_ascii_digit()));
            if tem_expoente {
                real = true;
                self.pos += 2;
                self.digitos();
            }
        }
        let bruto: String = self.fonte[inicio..self.byte()]
            .chars()
            .filter(|&c| c != '_')
            .collect();
        // `1.500.000`: milhares com ponto (`t.0.1` é outra coisa, a tupla da tupla)
        let depois_de_ponto = matches!(self.tokens.last().map(|t| &t.tk), Some(Tk::Ponto));
        if real
            && !depois_de_ponto
            && self.atual() == Some('.')
            && self.espiar(1).is_some_and(|c| c.is_ascii_digit())
        {
            while self.atual().is_some_and(|c| {
                c.is_ascii_digit()
                    || (c == '.' && self.espiar(1).is_some_and(|d| d.is_ascii_digit()))
            }) {
                self.pos += 1;
            }
            let escrito = self.fonte[inicio..self.byte()].to_string();
            let span = self.span(inicio);
            let junto = escrito.replace('.', "");
            self.erro(
                Diagnostico::erro("E0003", "número com mais de um ponto")
                    .em(span, "o ponto só separa as casas decimais")
                    .sugerindo(format!("os milhares não levam ponto: `{junto}`")),
            );
            self.empurrar(Tk::Inteiro(junto.parse().unwrap_or(0)), inicio);
            return;
        }
        if self.atual().is_some_and(|c| c.is_alphabetic() || c == '_') {
            // `10x`, `123g`: letras grudadas no número.
            let ini_sufixo = self.byte();
            while self
                .atual()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
            {
                self.pos += 1;
            }
            let sufixo = self.fonte[ini_sufixo..self.byte()].to_string();
            if sufixo == "g" && !real {
                self.empurrar(Tk::Grande(bruto), inicio);
                return;
            }
            let span = self.span(inicio);
            // `var 1nota`: segue com o nome, para o erro ser um só
            let nome_novo = matches!(
                self.tokens.last().map(|t| &t.tk),
                Some(Tk::Var | Tk::Const | Tk::Funcao)
            );
            if nome_novo && !real && sufixo != "g" {
                self.erro(
                    Diagnostico::erro("E0003", "um nome não pode começar com número")
                        .em(span, "o número está na frente do nome")
                        .sugerindo(format!(
                            "ponha o número no fim: `{}{bruto}`",
                            sufixo.trim_matches('_')
                        )),
                );
                let nome = format!("_{bruto}{sufixo}");
                self.empurrar(Tk::Nome(nome), inicio);
                return;
            }
            let mut d =
                Diagnostico::erro("E0003", "número inválido").em(span, "letras grudadas no número");
            if sufixo == "g" {
                d = d
                    .explicando("o sufixo `g` faz um inteiroGrande, que não tem parte fracionária nem expoente")
                    .sugerindo(format!("para um número exato com casas use decimal(\"{bruto}\")"));
            } else {
                d = d.sugerindo(format!(
                    "para multiplicar, ponha o `*`: `{bruto} * {sufixo}`; se é um nome, ele não pode começar com número"
                ));
            }
            self.erro(d);
            self.empurrar(Tk::Inteiro(0), inicio);
            return;
        }
        if real {
            let v: f64 = bruto.parse().unwrap_or(0.0);
            self.empurrar(Tk::Real(v), inicio);
        } else {
            match bruto.parse::<i64>() {
                Ok(v) => self.empurrar(Tk::Inteiro(v), inicio),
                Err(_) => {
                    let span = self.span(inicio);
                    self.erro(
                        Diagnostico::erro("E0003", "número grande demais para um `inteiro`")
                            .em(span, "não cabe em 64 bits")
                            .explicando("o maior inteiro é 9223372036854775807")
                            .sugerindo(format!("para um inteiro sem limite use o sufixo g: {bruto}g; para um valor aproximado use um real: {bruto}.0")),
                    );
                    self.empurrar(Tk::Inteiro(0), inicio);
                }
            }
        }
    }

    fn digitos(&mut self) {
        while let Some(c) = self.atual() {
            if c.is_ascii_digit()
                || (c == '_' && self.espiar(1).is_some_and(|d| d.is_ascii_digit()))
            {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    /// Lê uma sequência de escape depois da barra invertida.
    fn escape(&mut self, inicio_escape: usize) -> Option<char> {
        let c = self.atual()?;
        self.pos += 1;
        Some(match c {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            '0' => '\0',
            '\\' => '\\',
            '"' => '"',
            '\'' => '\'',
            '`' => '`',
            '$' => '$',
            'e' => '\u{1b}',
            'x' => return Some(self.escape_hex(inicio_escape)),
            'u' if self.atual() == Some('{') => {
                self.pos += 1;
                let ini = self.byte();
                while self.atual().is_some_and(|c| c.is_ascii_hexdigit()) {
                    self.pos += 1;
                }
                let hex = self.fonte[ini..self.byte()].to_string();
                if self.atual() == Some('}') {
                    self.pos += 1;
                }
                match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    Some(ch) => ch,
                    None => {
                        let span = self.span(inicio_escape);
                        self.erro(
                            Diagnostico::erro("E0006", "código Unicode inválido").em(span, "aqui"),
                        );
                        '\u{fffd}'
                    }
                }
            }
            outro => {
                let span = self.span(inicio_escape);
                self.erro(
                    Diagnostico::erro(
                        "E0006",
                        format!("sequência de escape desconhecida `\\{outro}`"),
                    )
                    .em(span, "escape desconhecido")
                    .sugerindo(
                        "para uma barra invertida literal escreva \\\\, ou use texto cru: c\"...\"",
                    ),
                );
                outro
            }
        })
    }

    /// `\xNN`: exatamente dois dígitos hexadecimais, de 00 a FF (o caractere de código
    /// U+00NN: ASCII até 7F e Latin-1 depois, como `\xE9` para `é`).
    fn escape_hex(&mut self, inicio_escape: usize) -> char {
        let mut valor = 0u32;
        let mut lidos = 0;
        while lidos < 2 {
            match self.atual().and_then(|c| c.to_digit(16)) {
                Some(d) => {
                    valor = valor * 16 + d;
                    lidos += 1;
                    self.pos += 1;
                }
                None => break,
            }
        }
        if lidos < 2 {
            let span = self.span(inicio_escape);
            self.erro(
                Diagnostico::erro("E0006", "`\\x` precisa de dois dígitos hexadecimais")
                    .em(span, "escape incompleto")
                    .explicando("`\\xNN` escreve o caractere de código NN em hexadecimal, como `\\x41` para A e `\\xE9` para é")
                    .sugerindo("escreva os dois dígitos, como \\x0A, ou use \\u{...} para qualquer código"),
            );
            return '\u{fffd}';
        }
        char::from_u32(valor).unwrap_or('\u{fffd}')
    }

    fn texto(&mut self, aspas: char, cru: bool) {
        let inicio = if cru { self.byte() - 1 } else { self.byte() };
        // Texto multilinha com três aspas.
        if !cru && self.espiar(1) == Some(aspas) && self.espiar(2) == Some(aspas) {
            self.pos += 3;
            return self.texto_multilinha(aspas, inicio);
        }
        self.pos += 1;
        let mut partes: Vec<ParteTexto> = Vec::new();
        let mut atual = String::new();
        loop {
            match self.atual() {
                None | Some('\n') => {
                    let span =
                        Span::new(inicio + self.base as usize, inicio + 1 + self.base as usize);
                    self.erro(
                        Diagnostico::erro("E0002", "texto não foi fechado")
                            .em(span, "o texto começa aqui")
                            .sugerindo(format!("feche com {aspas} no fim do texto (para várias linhas use {aspas}{aspas}{aspas})")),
                    );
                    break;
                }
                Some(c) if c == aspas => {
                    self.pos += 1;
                    break;
                }
                Some('\\') if !cru => {
                    let ini = self.byte();
                    self.pos += 1;
                    if let Some(ch) = self.escape(ini) {
                        atual.push(ch);
                    }
                }
                Some('$') if !cru && self.espiar(1) == Some('{') => {
                    if !atual.is_empty() {
                        partes.push(ParteTexto::Literal(std::mem::take(&mut atual)));
                    }
                    if let Some(p) = self.interpolacao() {
                        partes.push(p);
                    }
                }
                Some(c) => {
                    atual.push(c);
                    self.pos += 1;
                }
            }
        }
        if partes.is_empty() {
            self.empurrar(Tk::Texto(atual), inicio);
        } else {
            if !atual.is_empty() {
                partes.push(ParteTexto::Literal(atual));
            }
            self.empurrar(Tk::TextoInterpolado(partes), inicio);
        }
    }

    fn texto_multilinha(&mut self, aspas: char, inicio: usize) {
        let mut bruto = String::new();
        loop {
            match self.atual() {
                None => {
                    let span =
                        Span::new(inicio + self.base as usize, inicio + 3 + self.base as usize);
                    self.erro(
                        Diagnostico::erro("E0002", "texto de várias linhas não foi fechado")
                            .em(span, "começa aqui"),
                    );
                    break;
                }
                Some(c)
                    if c == aspas
                        && self.espiar(1) == Some(aspas)
                        && self.espiar(2) == Some(aspas) =>
                {
                    self.pos += 3;
                    break;
                }
                Some('\\') => {
                    let ini = self.byte();
                    self.pos += 1;
                    if let Some(ch) = self.escape(ini) {
                        bruto.push(ch);
                    }
                }
                Some(c) => {
                    bruto.push(c);
                    self.pos += 1;
                }
            }
        }
        // Remove a primeira quebra de linha, a indentação comum e a última linha em branco.
        let corpo = bruto.strip_prefix('\n').unwrap_or(&bruto);
        let linhas: Vec<&str> = corpo.split('\n').collect();
        let indent = linhas
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.len() - l.trim_start().len())
            .min()
            .unwrap_or(0);
        let mut saida: Vec<String> = linhas
            .iter()
            .map(|l| {
                if l.len() >= indent {
                    l[indent..].to_string()
                } else {
                    l.trim_start().to_string()
                }
            })
            .collect();
        if saida.last().is_some_and(|l| l.trim().is_empty()) {
            saida.pop();
        }
        self.empurrar(Tk::Texto(saida.join("\n")), inicio);
    }

    /// Lê `${ ... }` dentro de um texto; o cursor está no `$`.
    fn interpolacao(&mut self) -> Option<ParteTexto> {
        let ini_dolar = self.byte();
        self.pos += 2;
        let ini_codigo = self.byte();
        let mut nivel = 1;
        while let Some(c) = self.atual() {
            match c {
                '{' => nivel += 1,
                '}' => {
                    nivel -= 1;
                    if nivel == 0 {
                        break;
                    }
                }
                '"' | '\'' => {
                    // pula textos aninhados
                    self.pos += 1;
                    while let Some(d) = self.atual() {
                        if d == '\\' {
                            self.pos += 1;
                        } else if d == c || d == '\n' {
                            break;
                        }
                        self.pos += 1;
                    }
                }
                '\n' => break,
                _ => {}
            }
            self.pos += 1;
        }
        let fim_codigo = self.byte();
        if self.atual() != Some('}') {
            let span = Span::new(
                ini_dolar + self.base as usize,
                ini_codigo + self.base as usize,
            );
            self.erro(
                Diagnostico::erro("E0007", "interpolação não foi fechada")
                    .em(span, "a interpolação começa aqui")
                    .sugerindo("feche com } antes do fim do texto"),
            );
            return None;
        }
        self.pos += 1;
        let mut codigo = self.fonte[ini_codigo..fim_codigo].to_string();
        if codigo.trim().is_empty() {
            let span = self.span(ini_dolar);
            self.erro(
                Diagnostico::erro("E0007", "interpolação vazia")
                    .em(span, "falta a expressão entre as chaves"),
            );
            return None;
        }
        // Formato opcional: ${valor:.2}
        let mut casas = None;
        if let Some(p) = codigo.rfind(":.") {
            let resto = &codigo[p + 2..];
            if !resto.is_empty() && resto.trim().chars().all(|c| c.is_ascii_digit()) {
                casas = resto.trim().parse::<u8>().ok();
                codigo.truncate(p);
            }
        }
        Some(ParteTexto::Codigo {
            texto: codigo,
            inicio: ini_codigo as u32 + self.base,
            casas,
        })
    }

    fn caractere(&mut self) {
        let inicio = self.byte();
        self.pos += 1;
        let mut conteudo = Vec::new();
        loop {
            match self.atual() {
                None | Some('\n') => {
                    let span = self.span(inicio);
                    self.erro(
                        Diagnostico::erro("E0005", "caractere não foi fechado")
                            .em(span, "falta a crase do fim"),
                    );
                    break;
                }
                Some('`') => {
                    self.pos += 1;
                    break;
                }
                Some('\\') => {
                    let ini = self.byte();
                    self.pos += 1;
                    if let Some(c) = self.escape(ini) {
                        conteudo.push(c);
                    }
                }
                Some(c) => {
                    conteudo.push(c);
                    self.pos += 1;
                }
            }
        }
        if conteudo.len() != 1 {
            let span = self.span(inicio);
            let mut d = Diagnostico::erro("E0005", "um caractere tem exatamente um símbolo").em(
                span,
                if conteudo.is_empty() {
                    "caractere vazio"
                } else {
                    "mais de um símbolo"
                },
            );
            if conteudo.len() > 1 {
                let texto: String = conteudo.iter().collect();
                d = d.sugerindo(format!("para texto use aspas: \"{texto}\""));
            }
            self.erro(d);
        }
        self.empurrar(
            Tk::Caractere(conteudo.first().copied().unwrap_or(' ')),
            inicio,
        );
    }

    fn simbolo(&mut self) {
        let inicio = self.byte();
        let c = self.atual().unwrap();
        let c1 = self.espiar(1);
        let c2 = self.espiar(2);
        let (tk, n) = match (c, c1, c2) {
            ('.', Some('.'), Some('.')) => (Tk::Reticencias, 3),
            ('.', Some('.'), Some('=')) => (Tk::PontoPontoIgual, 3),
            ('.', Some('.'), _) => (Tk::PontoPonto, 2),
            ('*', Some('*'), Some('=')) => (Tk::PotIgual, 3),
            ('*', Some('*'), _) => (Tk::Potencia, 2),
            ('<', Some('<'), Some('=')) => (Tk::DeslocaEsqIgual, 3),
            ('>', Some('>'), Some('=')) => (Tk::DeslocaDirIgual, 3),
            ('?', Some('?'), Some('=')) => (Tk::CoalescenciaIgual, 3),
            ('<', Some('<'), _) => (Tk::DeslocaEsq, 2),
            ('>', Some('>'), _) => (Tk::DeslocaDir, 2),
            ('&', Some('='), _) => (Tk::EIgual, 2),
            ('|', Some('='), _) => (Tk::OuBitIgual, 2),
            ('^', Some('='), _) => (Tk::XouIgual, 2),
            ('<', Some('-'), _) => (Tk::SetaEsquerda, 2),
            ('<', Some('='), _) => (Tk::MenorIgual, 2),
            ('>', Some('='), _) => (Tk::MaiorIgual, 2),
            ('=', Some('='), _) => (Tk::IgualIgual, 2),
            ('=', Some('>'), _) => (Tk::SetaDupla, 2),
            ('!', Some('='), _) => (Tk::Diferente, 2),
            ('+', Some('+'), _) => (Tk::MaisMais, 2),
            ('-', Some('-'), _) => (Tk::MenosMenos, 2),
            ('+', Some('='), _) => (Tk::MaisIgual, 2),
            ('-', Some('='), _) => (Tk::MenosIgual, 2),
            ('*', Some('='), _) => (Tk::VezesIgual, 2),
            ('/', Some('='), _) => (Tk::DivIgual, 2),
            ('\\', Some('='), _) => (Tk::DivIntIgual, 2),
            ('%', Some('='), _) => (Tk::ModIgual, 2),
            ('?', Some('?'), _) => (Tk::Coalescencia, 2),
            ('?', Some(':'), _) => (Tk::Coalescencia, 2),
            ('(', _, _) => (Tk::AbreParen, 1),
            (')', _, _) => (Tk::FechaParen, 1),
            ('[', _, _) => (Tk::AbreColchete, 1),
            (']', _, _) => (Tk::FechaColchete, 1),
            ('{', _, _) => (Tk::AbreChave, 1),
            ('}', _, _) => (Tk::FechaChave, 1),
            (',', _, _) => (Tk::Virgula, 1),
            ('.', _, _) => (Tk::Ponto, 1),
            (':', _, _) => (Tk::DoisPontos, 1),
            (';', _, _) => (Tk::PontoEVirgula, 1),
            ('?', _, _) => (Tk::Interrogacao, 1),
            ('!', _, _) => (Tk::Exclamacao, 1),
            ('#', _, _) => (Tk::Cerquilha, 1),
            ('@', _, _) => (Tk::Arroba, 1),
            ('+', _, _) => (Tk::Mais, 1),
            ('-', _, _) => (Tk::Menos, 1),
            ('*', _, _) => (Tk::Asterisco, 1),
            ('/', _, _) => (Tk::Barra, 1),
            ('\\', _, _) => (Tk::BarraInvertida, 1),
            ('%', _, _) => (Tk::Porcento, 1),
            ('=', _, _) => (Tk::Atribui, 1),
            ('<', _, _) => (Tk::Menor, 1),
            ('>', _, _) => (Tk::Maior, 1),
            ('&', _, _) => (Tk::EComercial, 1),
            ('|', _, _) => (Tk::Barrinha, 1),
            ('^', _, _) => (Tk::Circunflexo, 1),
            ('~', _, _) => (Tk::Til, 1),
            _ => {
                self.pos += 1;
                let span = self.span(inicio);
                // símbolos de matemática, comuns em texto copiado: um erro só,
                // e a leitura segue com o operador do Gandr
                let conhecido = match c {
                    '≥' => Some((Tk::MaiorIgual, ">=")),
                    '≤' => Some((Tk::MenorIgual, "<=")),
                    '≠' => Some((Tk::Diferente, "!=")),
                    '×' => Some((Tk::Asterisco, "*")),
                    '÷' => Some((Tk::Barra, "/")),
                    _ => None,
                };
                if let Some((tk, certo)) = conhecido {
                    self.erro(
                        Diagnostico::erro("E0001", format!("o símbolo `{c}` não existe no Gandr"))
                            .em(span, format!("use `{certo}`"))
                            .sugerindo(format!("no teclado, escreva `{certo}`")),
                    );
                    self.empurrar(tk, inicio);
                    return;
                }
                // `R$ 10`
                if c == '$' {
                    let com_r = self.tokens.last().is_some_and(|t| {
                        matches!(&t.tk, Tk::Nome(n) if n == "R") && t.span.fim == span.inicio
                    });
                    let span = match self.tokens.last() {
                        Some(t) if com_r => t.span.juntar(span),
                        _ => span,
                    };
                    let escrito = if com_r { "R$" } else { "$" };
                    // `$"oi {nome}"`, do C#, e `$nome`, do PHP
                    let de_fora = match self.atual() {
                        Some('"') if !com_r => {
                            let resto = &self.fonte[self.byte() + 1..];
                            let certo = resto
                                .split_once(['"', '\n'])
                                .map(|(t, _)| t)
                                .filter(|t| t.contains('{') && !t.contains([':', '$', '\\']))
                                .filter(|t| t.chars().count() <= 50)
                                .map_or("oi ${nome}".to_string(), |t| t.replace('{', "${"));
                            Some((
                                "o texto do Gandr não leva `$` na frente",
                                format!("o `$` vai junto de cada valor, dentro do texto: `\"{certo}\"`"),
                            ))
                        }
                        Some(l) if !com_r && (l.is_alphabetic() || l == '_') => Some((
                            "o nome da variável não leva `$`",
                            "escreva só o nome; o `$` só aparece dentro de um texto: `\"oi ${nome}\"`"
                                .to_string(),
                        )),
                        _ => None,
                    };
                    if let Some((mensagem, sugestao)) = de_fora {
                        self.erro(
                            Diagnostico::erro("E0001", mensagem)
                                .em(span, "tire isto")
                                .sugerindo(sugestao),
                        );
                        self.guardar_trivia(TipoTrivia::Desconhecido, inicio);
                        return;
                    }
                    self.erro(
                        Diagnostico::erro("E0001", format!("`{escrito}` não faz parte do número"))
                            .em(span, "tire isto")
                            .sugerindo("no código vai só o número: `10.50`; o `R$` entra no texto da saída: `escreva(\"R$ ${preco}\")`"),
                    );
                    if com_r {
                        self.tokens.pop();
                    }
                    self.guardar_trivia(TipoTrivia::Desconhecido, inicio);
                    return;
                }
                let mut d = Diagnostico::erro("E0001", format!("caractere inesperado `{c}`"))
                    .em(span, "o Gandr não reconhece este símbolo");
                if c == '\u{2018}' || c == '\u{2019}' || c == '\u{201c}' || c == '\u{201d}' {
                    d = d.sugerindo("estas são aspas tipográficas (de editor de texto); use aspas retas \" ou '");
                } else if crate::nfc::eh_marca(c) {
                    d = d.sugerindo("este é um acento combinante solto; ele precisa vir logo depois de uma letra, sem espaço");
                } else if c == '\u{2212}' || c == '\u{2013}' || c == '\u{2014}' {
                    d = d.sugerindo("este é um traço tipográfico; use o sinal de menos -");
                    self.erro(d);
                    self.empurrar(Tk::Menos, inicio);
                    return;
                }
                self.erro(d);
                self.guardar_trivia(TipoTrivia::Desconhecido, inicio);
                return;
            }
        };
        self.pos += n;
        self.empurrar(tk, inicio);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn tks(s: &str) -> Vec<Tk> {
        let (t, d) = tokenizar(s, 0);
        assert!(d.is_empty(), "{d:?}");
        t.into_iter().map(|t| t.tk).collect()
    }

    #[test]
    fn modo_sem_perdas_guarda_a_trivia() {
        let fonte = "x  = 1 // a\n\n/* b */ §";
        let (t, trivia, _) = tokenizar_com_trivia(fonte, 0);
        assert_eq!(t, tokenizar(fonte, 0).0);
        let tipos: Vec<(TipoTrivia, &str)> = trivia
            .iter()
            .map(|x| (x.tipo, &fonte[x.span.inicio as usize..x.span.fim as usize]))
            .collect();
        assert_eq!(
            tipos,
            [
                (TipoTrivia::Espaco, "  "),
                (TipoTrivia::Espaco, " "),
                (TipoTrivia::Espaco, " "),
                (TipoTrivia::ComentarioLinha, "// a"),
                (TipoTrivia::QuebraLinha, "\n"),
                (TipoTrivia::QuebraLinha, "\n"),
                (TipoTrivia::ComentarioBloco, "/* b */"),
                (TipoTrivia::Espaco, " "),
                (TipoTrivia::Desconhecido, "§"),
            ]
        );
    }

    #[test]
    fn numeros() {
        assert_eq!(
            tks("1_000 0xFF 0b101 2.5 2e3 1..10"),
            vec![
                Tk::Inteiro(1000),
                Tk::Inteiro(255),
                Tk::Inteiro(5),
                Tk::Real(2.5),
                Tk::Real(2000.0),
                Tk::Inteiro(1),
                Tk::PontoPonto,
                Tk::Inteiro(10),
                Tk::NovaLinha,
                Tk::Fim
            ]
        );
    }

    #[test]
    fn palavras_com_e_sem_acento() {
        assert_eq!(
            tks("funcao função senao senão nao")[..5],
            [Tk::Funcao, Tk::Funcao, Tk::Senao, Tk::Senao, Tk::Nao]
        );
        assert_eq!(tks("média")[0], Tk::Nome("média".into()));
    }

    #[test]
    fn nomes_com_marcas_combinantes_viram_nfc() {
        assert_eq!(tks("me\u{301}dia")[0], Tk::Nome("média".into()));
        assert_eq!(tks("func\u{327}a\u{303}o")[0], Tk::Funcao);
        assert_eq!(tks("se\u{301}rie")[0], tks("série")[0]);
    }

    #[test]
    fn interpolacao() {
        let t = tks("\"Olá, ${nome}! ${x:.2}\"");
        match &t[0] {
            Tk::TextoInterpolado(p) => {
                assert_eq!(p.len(), 4);
                assert_eq!(p[0], ParteTexto::Literal("Olá, ".into()));
                assert!(
                    matches!(&p[1], ParteTexto::Codigo { texto, inicio: 9, casas: None } if texto == "nome")
                );
                assert!(
                    matches!(&p[3], ParteTexto::Codigo { texto, casas: Some(2), .. } if texto == "x")
                );
            }
            outro => panic!("{outro:?}"),
        }
    }

    #[test]
    fn comentarios_aninhados_e_caractere() {
        assert_eq!(
            tks("/* a /* b */ c */ `x`"),
            vec![Tk::Caractere('x'), Tk::NovaLinha, Tk::Fim]
        );
    }

    #[test]
    fn texto_nao_fechado_da_e0002() {
        let (_, d) = tokenizar("escreva(\"oi)\n", 0);
        assert_eq!(d[0].codigo, "E0002");
    }

    #[test]
    fn literal_regex_e_divisao() {
        let r = |p: &str, o: &str| Tk::Regex(p.into(), o.into());
        assert_eq!(tks("x = r/a+b/i")[2], r("a+b", "i"));
        assert_eq!(tks("r/\\d\\/x[/]/")[0], r("\\d/x[/]", ""));
        // depois de um valor, ou com algo que não é opção, é divisão
        assert_eq!(tks("10 r/2/3")[1], Tk::Nome("r".into()));
        assert_eq!(tks("y = r/2/3")[2], Tk::Nome("r".into()));
        assert_eq!(tks("y = r/2")[2], Tk::Nome("r".into()));
        // `r//` é comentário
        assert_eq!(tks("r// nada")[0], Tk::Nome("r".into()));
        let (_, d) = tokenizar("r/(a/", 0);
        assert_eq!(d[0].codigo, "E0008");
    }

    #[test]
    fn escapes_hexadecimal_e_esc() {
        assert_eq!(
            tks("\"\\x41\\x7a\\e[0m\" `\\x21`")[..2],
            [Tk::Texto("Az\u{1b}[0m".into()), Tk::Caractere('!')]
        );
        let (_, d) = tokenizar("\"\\x4\"", 0);
        assert_eq!(d[0].codigo, "E0006");
        assert_eq!(tks("\"\\xE9\"")[0], Tk::Texto("é".into()));
        let (_, d) = tokenizar("\"\\xG1\"", 0);
        assert_eq!(d[0].codigo, "E0006");
    }

    #[test]
    fn multilinha_remove_indentacao() {
        let t = tks("\"\"\"\n    a\n      b\n    \"\"\"");
        assert_eq!(t[0], Tk::Texto("a\n  b".into()));
    }
}
