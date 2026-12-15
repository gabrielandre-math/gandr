//! Motor de expressões regulares do Gandr, sem dependências.
//!
//! O padrão é lido para uma árvore e compilado para um programa pequeno, que
//! uma máquina de retrocesso executa sobre os escalares do texto. Recursos:
//!
//! - literais, `.`, classes `[a-z]`, `[^...]`, `\d \D \w \W \s \S` (também
//!   dentro de classes), escapes `\n \t \r \f \v \0 \xHH \u{HHHH}` e de símbolos;
//! - quantificadores gulosos `* + ? {n} {n,} {n,m}` e preguiçosos (com `?` depois);
//! - grupos com captura `( )`, sem captura `(?: )`, nomeados `(?<nome> )` e
//!   `(?P<nome> )`, referências para trás `\1` e `\k<nome>`;
//! - alternância `|`, âncoras `^ $ \A \z`, limites de palavra `\b \B`,
//!   olhar adiante `(?= )` e `(?! )`;
//! - opções `i` (ignora caixa), `m` (`^` e `$` por linha) e `s` (`.` casa `\n`).
//!
//! `\w` e `\b` entendem letras acentuadas: "ação" é uma palavra só.
//!
//! A API não depende da máquina virtual, para que o literal `r/.../` e outros
//! usos possam chamar `Regex::nova(padrao, opcoes)` diretamente: o motor fica
//! aqui, junto dos diagnósticos, para o lexador conferir o literal com as
//! mesmas regras da execução. A biblioteca padrão o reexporta como
//! `gandr_padrao::regex`.

use std::fmt;

/// Erro ao montar ou ao executar uma expressão regular.
#[derive(Debug, Clone, PartialEq)]
pub struct ErroRegex {
    pub mensagem: String,
    /// Posição (em escalares) no padrão onde o problema foi notado.
    pub posicao: Option<usize>,
    /// Verdadeiro quando a busca foi interrompida por trabalhar demais.
    pub demorou: bool,
}

impl fmt::Display for ErroRegex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.posicao {
            Some(p) => write!(f, "{} (posição {p} do padrão)", self.mensagem),
            None => write!(f, "{}", self.mensagem),
        }
    }
}

fn erro(msg: impl Into<String>, pos: usize) -> ErroRegex {
    ErroRegex {
        mensagem: msg.into(),
        posicao: Some(pos),
        demorou: false,
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Opcoes {
    /// `i`: maiúsculas e minúsculas são iguais.
    pub ignorar_caixa: bool,
    /// `m`: `^` e `$` valem no começo e no fim de cada linha.
    pub multilinha: bool,
    /// `s`: o ponto também casa com a quebra de linha.
    pub ponto_tudo: bool,
}

impl Opcoes {
    pub fn ler(texto: &str) -> Result<Opcoes, ErroRegex> {
        let mut o = Opcoes::default();
        for (i, c) in texto.chars().enumerate() {
            match c {
                'i' => o.ignorar_caixa = true,
                'm' => o.multilinha = true,
                's' => o.ponto_tudo = true,
                c => {
                    let mut e = erro(
                        format!("opção desconhecida `{c}`: as opções são i, m e s"),
                        i,
                    );
                    e.posicao = None;
                    if c == 'g' {
                        e.mensagem.push_str(
                            " (não existe `g`: use buscarTodos para achar todas as ocorrências)",
                        );
                    }
                    return Err(e);
                }
            }
        }
        Ok(o)
    }

    pub fn texto(&self) -> String {
        let mut s = String::new();
        if self.ignorar_caixa {
            s.push('i');
        }
        if self.multilinha {
            s.push('m');
        }
        if self.ponto_tudo {
            s.push('s');
        }
        s
    }
}

// ----- árvore ----------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Item {
    Faixa(char, char),
    Digito(bool),
    Palavra(bool),
    Espaco(bool),
}

#[derive(Debug, Clone, PartialEq)]
struct Classe {
    negada: bool,
    itens: Vec<Item>,
}

#[derive(Debug, Clone)]
enum No {
    Vazio,
    Literal(char),
    Qualquer,
    Classe(Classe),
    Inicio,
    Fim,
    InicioTexto,
    FimTexto,
    Limite(bool),
    Grupo(Box<No>, Option<usize>),
    Concat(Vec<No>),
    Alt(Vec<No>),
    Repete {
        no: Box<No>,
        min: u32,
        max: Option<u32>,
        guloso: bool,
    },
    Retro(usize),
    RetroNome(String, usize),
    Olhar(Box<No>, bool),
}

const MAX_REPETICAO: u32 = 1000;

struct Leitor<'a> {
    c: Vec<char>,
    i: usize,
    grupos: usize,
    nomes: &'a mut Vec<(String, usize)>,
}

impl Leitor<'_> {
    fn ver(&self) -> Option<char> {
        self.c.get(self.i).copied()
    }

    fn comer(&mut self, c: char) -> bool {
        if self.ver() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }

    fn alternativa(&mut self) -> Result<No, ErroRegex> {
        let mut ramos = vec![self.sequencia()?];
        while self.comer('|') {
            ramos.push(self.sequencia()?);
        }
        Ok(if ramos.len() == 1 {
            ramos.pop().unwrap()
        } else {
            No::Alt(ramos)
        })
    }

    fn sequencia(&mut self) -> Result<No, ErroRegex> {
        let mut itens = Vec::new();
        while let Some(c) = self.ver() {
            if c == '|' || c == ')' {
                break;
            }
            let atomo = self.atomo()?;
            let atomo = self.quantificador(atomo)?;
            itens.push(atomo);
        }
        Ok(match itens.len() {
            0 => No::Vazio,
            1 => itens.pop().unwrap(),
            _ => No::Concat(itens),
        })
    }

    fn numero(&mut self) -> Option<u32> {
        let ini = self.i;
        while self.ver().is_some_and(|c| c.is_ascii_digit()) {
            self.i += 1;
        }
        if self.i == ini {
            return None;
        }
        self.c[ini..self.i]
            .iter()
            .collect::<String>()
            .parse()
            .ok()
            .or(Some(u32::MAX))
    }

    fn quantificador(&mut self, atomo: No) -> Result<No, ErroRegex> {
        let pos = self.i;
        let (min, max) = match self.ver() {
            Some('*') => {
                self.i += 1;
                (0, None)
            }
            Some('+') => {
                self.i += 1;
                (1, None)
            }
            Some('?') => {
                self.i += 1;
                (0, Some(1))
            }
            Some('{') => {
                // {n}, {n,}, {n,m}; se não for isso, a chave é literal
                let salvo = self.i;
                self.i += 1;
                let Some(n) = self.numero() else {
                    self.i = salvo;
                    return Ok(atomo);
                };
                let m = if self.comer(',') {
                    self.numero()
                } else {
                    Some(n)
                };
                if !self.comer('}') {
                    self.i = salvo;
                    return Ok(atomo);
                }
                if let Some(m) = m {
                    if m < n {
                        return Err(erro(
                            format!("no quantificador {{{n},{m}}} o mínimo é maior que o máximo"),
                            pos,
                        ));
                    }
                }
                if n > MAX_REPETICAO || m.is_some_and(|m| m > MAX_REPETICAO) {
                    return Err(erro(
                        format!("repetição grande demais (o limite é {MAX_REPETICAO})"),
                        pos,
                    ));
                }
                (n, m)
            }
            _ => return Ok(atomo),
        };
        if matches!(
            atomo,
            No::Inicio | No::Fim | No::InicioTexto | No::FimTexto | No::Limite(_) | No::Vazio
        ) {
            return Err(erro("o quantificador não tem o que repetir", pos));
        }
        let guloso = !self.comer('?');
        if matches!(self.ver(), Some('*' | '+' | '?')) {
            return Err(erro(
                "dois quantificadores seguidos; para repetir um grupo, use parênteses",
                self.i,
            ));
        }
        Ok(No::Repete {
            no: Box::new(atomo),
            min,
            max,
            guloso,
        })
    }

    fn nome_grupo(&mut self, fim: char) -> Result<String, ErroRegex> {
        let ini = self.i;
        let mut s = String::new();
        while let Some(c) = self.ver() {
            if c == fim {
                break;
            }
            if !(c.is_alphanumeric() || c == '_') {
                return Err(erro(format!("caractere `{c}` no nome do grupo"), self.i));
            }
            s.push(c);
            self.i += 1;
        }
        if !self.comer(fim) {
            return Err(erro(
                format!("o nome do grupo não termina com `{fim}`"),
                ini,
            ));
        }
        if s.is_empty() {
            return Err(erro("o grupo nomeado está sem nome", ini));
        }
        Ok(s)
    }

    fn atomo(&mut self) -> Result<No, ErroRegex> {
        let pos = self.i;
        let c = self.ver().unwrap();
        self.i += 1;
        Ok(match c {
            '.' => No::Qualquer,
            '^' => No::Inicio,
            '$' => No::Fim,
            '[' => No::Classe(self.classe(pos)?),
            '(' => {
                let mut indice = None;
                let mut olhar = None;
                if self.comer('?') {
                    if self.comer(':') {
                    } else if self.comer('=') {
                        olhar = Some(false);
                    } else if self.comer('!') {
                        olhar = Some(true);
                    } else if self.comer('<') || (self.comer('P') && self.comer('<')) {
                        if matches!(self.ver(), Some('=' | '!')) {
                            return Err(erro("olhar para trás (?<= ) não é aceito", pos));
                        }
                        let nome = self.nome_grupo('>')?;
                        if self.nomes.iter().any(|(n, _)| *n == nome) {
                            return Err(erro(format!("dois grupos com o nome `{nome}`"), pos));
                        }
                        self.grupos += 1;
                        self.nomes.push((nome, self.grupos));
                        indice = Some(self.grupos);
                    } else {
                        return Err(erro("grupo especial desconhecido depois de `(?`", pos));
                    }
                } else {
                    self.grupos += 1;
                    indice = Some(self.grupos);
                }
                let dentro = self.alternativa()?;
                if !self.comer(')') {
                    return Err(erro("o parêntese aberto aqui não foi fechado", pos));
                }
                match olhar {
                    Some(neg) => No::Olhar(Box::new(dentro), neg),
                    None => No::Grupo(Box::new(dentro), indice),
                }
            }
            ')' => return Err(erro("parêntese fechado sem ter sido aberto", pos)),
            '*' | '+' | '?' => {
                return Err(erro(
                    format!("o quantificador `{c}` não tem o que repetir; para procurar o símbolo, escreva \\{c}"),
                    pos,
                ))
            }
            '\\' => self.escape(pos, false)?,
            c => No::Literal(c),
        })
    }

    /// Lê o que vem depois de uma barra invertida.
    fn escape(&mut self, pos: usize, em_classe: bool) -> Result<No, ErroRegex> {
        let Some(c) = self.ver() else {
            return Err(erro("barra invertida no fim do padrão", pos));
        };
        self.i += 1;
        let cl = |i: Item| {
            No::Classe(Classe {
                negada: false,
                itens: vec![i],
            })
        };
        Ok(match c {
            'd' => cl(Item::Digito(true)),
            'D' => cl(Item::Digito(false)),
            'w' => cl(Item::Palavra(true)),
            'W' => cl(Item::Palavra(false)),
            's' => cl(Item::Espaco(true)),
            'S' => cl(Item::Espaco(false)),
            'b' if !em_classe => No::Limite(true),
            'B' if !em_classe => No::Limite(false),
            'A' if !em_classe => No::InicioTexto,
            'z' | 'Z' if !em_classe => No::FimTexto,
            'n' => No::Literal('\n'),
            't' => No::Literal('\t'),
            'r' => No::Literal('\r'),
            'f' => No::Literal('\u{c}'),
            'v' => No::Literal('\u{b}'),
            '0' => No::Literal('\0'),
            'b' => No::Literal('\u{8}'),
            'x' => {
                let mut v = 0u32;
                for _ in 0..2 {
                    match self.ver().and_then(|c| c.to_digit(16)) {
                        Some(d) => {
                            v = v * 16 + d;
                            self.i += 1;
                        }
                        None => return Err(erro("\\x precisa de dois dígitos hexadecimais", pos)),
                    }
                }
                No::Literal(char::from_u32(v).unwrap_or('\0'))
            }
            'u' => {
                if !self.comer('{') {
                    return Err(erro("escreva o código assim: \\u{00E9}", pos));
                }
                let mut v = 0u32;
                let mut n = 0;
                while let Some(d) = self.ver().and_then(|c| c.to_digit(16)) {
                    v = v.saturating_mul(16).saturating_add(d);
                    self.i += 1;
                    n += 1;
                }
                if n == 0 || !self.comer('}') {
                    return Err(erro("escreva o código assim: \\u{00E9}", pos));
                }
                match char::from_u32(v) {
                    Some(c) => No::Literal(c),
                    None => return Err(erro("código Unicode inválido", pos)),
                }
            }
            '1'..='9' if !em_classe => {
                let mut n = c.to_digit(10).unwrap() as usize;
                while let Some(d) = self.ver().and_then(|c| c.to_digit(10)) {
                    n = n * 10 + d as usize;
                    self.i += 1;
                }
                No::Retro(n)
            }
            'k' if !em_classe => {
                if !self.comer('<') {
                    return Err(erro("escreva a referência assim: \\k<nome>", pos));
                }
                let nome = self.nome_grupo('>')?;
                No::RetroNome(nome, pos)
            }
            c if c.is_alphanumeric() => {
                return Err(erro(format!("escape desconhecido \\{c}"), pos));
            }
            c => No::Literal(c),
        })
    }

    fn item_classe(&mut self) -> Result<Item, ErroRegex> {
        let pos = self.i;
        let c = self.ver().unwrap();
        self.i += 1;
        if c == '\\' {
            return match self.escape(pos, true)? {
                No::Literal(c) => Ok(Item::Faixa(c, c)),
                No::Classe(mut k) => Ok(k.itens.pop().unwrap()),
                _ => Err(erro("escape inválido dentro de colchetes", pos)),
            };
        }
        Ok(Item::Faixa(c, c))
    }

    fn classe(&mut self, pos: usize) -> Result<Classe, ErroRegex> {
        let negada = self.comer('^');
        let mut itens = Vec::new();
        let mut primeiro = true;
        loop {
            match self.ver() {
                None => return Err(erro("o colchete aberto aqui não foi fechado", pos)),
                Some(']') if !primeiro => {
                    self.i += 1;
                    break;
                }
                _ => {}
            }
            primeiro = false;
            let ini = self.item_classe()?;
            if self.ver() == Some('-') && self.c.get(self.i + 1).is_some_and(|c| *c != ']') {
                self.i += 1;
                let p = self.i;
                let fim = self.item_classe()?;
                match (ini, fim) {
                    (Item::Faixa(a, _), Item::Faixa(b, _)) => {
                        if b < a {
                            return Err(erro(format!("faixa ao contrário: {a}-{b}"), p));
                        }
                        itens.push(Item::Faixa(a, b));
                    }
                    _ => return Err(erro("faixa com \\d, \\w ou \\s não tem sentido", p)),
                }
            } else {
                itens.push(ini);
            }
        }
        Ok(Classe { negada, itens })
    }
}

// ----- programa ---------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Inst {
    Char(char),
    Qualquer,
    Classe(usize),
    /// Tenta o primeiro destino; se falhar, o segundo.
    Divide(usize, usize),
    Pula(usize),
    Salva(usize),
    Inicio,
    Fim,
    InicioTexto,
    FimTexto,
    Limite(bool),
    Retro(usize),
    /// Guarda a posição num registrador (para laços que não avançam).
    Marca(usize),
    /// Falha se a posição é a mesma guardada no registrador.
    Progresso(usize),
    /// Olhar adiante: o corpo vai de pc+1 até `CasouOlhar`; depois segue em `fim`.
    Olhar {
        negado: bool,
        fim: usize,
    },
    CasouOlhar,
    Casou,
}

/// Uma correspondência: posições em escalares (índices de `char`).
#[derive(Debug, Clone, PartialEq)]
pub struct Correspondencia {
    pub inicio: usize,
    pub fim: usize,
    /// Grupos 1 em diante (o grupo 0 é a correspondência inteira).
    pub grupos: Vec<Option<(usize, usize)>>,
}

#[derive(Debug, Clone)]
pub struct Regex {
    padrao: String,
    opcoes: Opcoes,
    prog: Vec<Inst>,
    classes: Vec<Classe>,
    ngrupos: usize,
    nregs: usize,
    nomes: Vec<(String, usize)>,
}

/// Limite de passos de uma busca (por chamada), para padrões explosivos não travarem.
const MAX_PASSOS: u64 = 20_000_000;

struct Compilador<'a> {
    prog: Vec<Inst>,
    classes: Vec<Classe>,
    nregs: usize,
    nomes: &'a [(String, usize)],
    ngrupos: usize,
}

impl Compilador<'_> {
    fn emitir(&mut self, i: Inst) -> usize {
        self.prog.push(i);
        self.prog.len() - 1
    }

    fn no(&mut self, n: &No) -> Result<(), ErroRegex> {
        match n {
            No::Vazio => {}
            No::Literal(c) => {
                self.emitir(Inst::Char(*c));
            }
            No::Qualquer => {
                self.emitir(Inst::Qualquer);
            }
            No::Classe(k) => {
                let i = match self.classes.iter().position(|x| x == k) {
                    Some(i) => i,
                    None => {
                        self.classes.push(k.clone());
                        self.classes.len() - 1
                    }
                };
                self.emitir(Inst::Classe(i));
            }
            No::Inicio => {
                self.emitir(Inst::Inicio);
            }
            No::Fim => {
                self.emitir(Inst::Fim);
            }
            No::InicioTexto => {
                self.emitir(Inst::InicioTexto);
            }
            No::FimTexto => {
                self.emitir(Inst::FimTexto);
            }
            No::Limite(b) => {
                self.emitir(Inst::Limite(*b));
            }
            No::Grupo(dentro, Some(g)) => {
                self.emitir(Inst::Salva(2 * g));
                self.no(dentro)?;
                self.emitir(Inst::Salva(2 * g + 1));
            }
            No::Grupo(dentro, None) => self.no(dentro)?,
            No::Concat(v) => {
                for x in v {
                    self.no(x)?;
                }
            }
            No::Alt(ramos) => {
                let mut saltos = Vec::new();
                for (i, r) in ramos.iter().enumerate() {
                    if i + 1 < ramos.len() {
                        let d = self.emitir(Inst::Divide(0, 0));
                        self.no(r)?;
                        saltos.push(self.emitir(Inst::Pula(0)));
                        let prox = self.prog.len();
                        self.prog[d] = Inst::Divide(d + 1, prox);
                    } else {
                        self.no(r)?;
                    }
                }
                let fim = self.prog.len();
                for s in saltos {
                    self.prog[s] = Inst::Pula(fim);
                }
            }
            No::Repete {
                no,
                min,
                max,
                guloso,
            } => {
                for _ in 0..*min {
                    self.no(no)?;
                }
                match max {
                    None => {
                        // L1: Divide(L2, L3); L2: Marca; corpo; Progresso; Pula L1; L3:
                        let reg = self.nregs;
                        self.nregs += 1;
                        let l1 = self.emitir(Inst::Divide(0, 0));
                        self.emitir(Inst::Marca(reg));
                        self.no(no)?;
                        self.emitir(Inst::Progresso(reg));
                        self.emitir(Inst::Pula(l1));
                        let l3 = self.prog.len();
                        self.prog[l1] = if *guloso {
                            Inst::Divide(l1 + 1, l3)
                        } else {
                            Inst::Divide(l3, l1 + 1)
                        };
                    }
                    Some(m) => {
                        let mut saidas = Vec::new();
                        for _ in *min..*m {
                            let d = self.emitir(Inst::Divide(0, 0));
                            saidas.push(d);
                            self.no(no)?;
                        }
                        let fim = self.prog.len();
                        for d in saidas {
                            self.prog[d] = if *guloso {
                                Inst::Divide(d + 1, fim)
                            } else {
                                Inst::Divide(fim, d + 1)
                            };
                        }
                    }
                }
                if self.prog.len() > 200_000 {
                    return Err(erro("a expressão regular ficou grande demais", 0));
                }
            }
            No::Retro(n) => {
                if *n > self.ngrupos {
                    return Err(erro(
                        format!("\\{n} se refere a um grupo que não existe"),
                        0,
                    ));
                }
                self.emitir(Inst::Retro(*n));
            }
            No::RetroNome(nome, pos) => match self.nomes.iter().find(|(n, _)| n == nome) {
                Some((_, g)) => {
                    self.emitir(Inst::Retro(*g));
                }
                None => {
                    return Err(erro(format!("não existe grupo chamado `{nome}`"), *pos));
                }
            },
            No::Olhar(dentro, negado) => {
                let ini = self.emitir(Inst::Olhar {
                    negado: *negado,
                    fim: 0,
                });
                self.no(dentro)?;
                self.emitir(Inst::CasouOlhar);
                let fim = self.prog.len();
                self.prog[ini] = Inst::Olhar {
                    negado: *negado,
                    fim,
                };
            }
        }
        Ok(())
    }
}

fn minuscula(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn maiuscula(c: char) -> char {
    c.to_uppercase().next().unwrap_or(c)
}

pub(crate) fn eh_palavra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Classe {
    fn contem(&self, c: char, ignorar: bool) -> bool {
        let testa = |c: char| {
            self.itens.iter().any(|i| match *i {
                Item::Faixa(a, b) => a <= c && c <= b,
                Item::Digito(s) => c.is_ascii_digit() == s,
                Item::Palavra(s) => eh_palavra(c) == s,
                Item::Espaco(s) => c.is_whitespace() == s,
            })
        };
        let r = testa(c) || (ignorar && (testa(minuscula(c)) || testa(maiuscula(c))));
        r != self.negada
    }
}

struct Execucao<'a> {
    re: &'a Regex,
    t: &'a [char],
    passos: u64,
}

impl Execucao<'_> {
    /// Roda a partir de `pc` na posição `pos`. Devolve os registradores de quem casou.
    fn rodar(
        &mut self,
        pc: usize,
        pos: usize,
        regs: Vec<usize>,
    ) -> Result<Option<Vec<usize>>, ErroRegex> {
        const NADA: usize = usize::MAX;
        let mut pilha: Vec<(usize, usize, Vec<usize>)> = vec![(pc, pos, regs)];
        let ig = self.re.opcoes.ignorar_caixa;
        while let Some((mut pc, mut pos, mut regs)) = pilha.pop() {
            loop {
                self.passos += 1;
                if self.passos > MAX_PASSOS {
                    return Err(ErroRegex {
                        mensagem: "a expressão regular testou caminhos demais e foi interrompida"
                            .into(),
                        posicao: None,
                        demorou: true,
                    });
                }
                let t = self.t;
                let ok = match &self.re.prog[pc] {
                    Inst::Char(c) => match t.get(pos) {
                        Some(x) if x == c || (ig && minuscula(*x) == minuscula(*c)) => {
                            pos += 1;
                            true
                        }
                        _ => false,
                    },
                    Inst::Qualquer => match t.get(pos) {
                        Some('\n') if !self.re.opcoes.ponto_tudo => false,
                        Some(_) => {
                            pos += 1;
                            true
                        }
                        None => false,
                    },
                    Inst::Classe(k) => match t.get(pos) {
                        Some(x) if self.re.classes[*k].contem(*x, ig) => {
                            pos += 1;
                            true
                        }
                        _ => false,
                    },
                    Inst::Divide(a, b) => {
                        pilha.push((*b, pos, regs.clone()));
                        pc = *a;
                        continue;
                    }
                    Inst::Pula(a) => {
                        pc = *a;
                        continue;
                    }
                    Inst::Salva(s) => {
                        regs[*s] = pos;
                        true
                    }
                    Inst::Inicio => pos == 0 || (self.re.opcoes.multilinha && t[pos - 1] == '\n'),
                    Inst::Fim => pos == t.len() || (self.re.opcoes.multilinha && t[pos] == '\n'),
                    Inst::InicioTexto => pos == 0,
                    Inst::FimTexto => pos == t.len(),
                    Inst::Limite(sim) => {
                        let antes = pos > 0 && eh_palavra(t[pos - 1]);
                        let depois = pos < t.len() && eh_palavra(t[pos]);
                        (antes != depois) == *sim
                    }
                    Inst::Retro(g) => {
                        let (a, b) = (regs[2 * g], regs[2 * g + 1]);
                        if a == NADA || b == NADA {
                            // grupo que não participou casa com vazio
                            true
                        } else {
                            let n = b - a;
                            if pos + n <= t.len()
                                && (0..n).all(|k| {
                                    let (x, y) = (t[a + k], t[pos + k]);
                                    x == y || (ig && minuscula(x) == minuscula(y))
                                })
                            {
                                pos += n;
                                true
                            } else {
                                false
                            }
                        }
                    }
                    Inst::Marca(r) => {
                        regs[2 * (self.re.ngrupos + 1) + r] = pos;
                        true
                    }
                    Inst::Progresso(r) => regs[2 * (self.re.ngrupos + 1) + r] != pos,
                    Inst::Olhar { negado, fim } => {
                        let (negado, fim) = (*negado, *fim);
                        let sub = self.rodar(pc + 1, pos, regs.clone())?;
                        match (sub, negado) {
                            (Some(r), false) => {
                                regs = r;
                                pc = fim;
                                continue;
                            }
                            (None, true) => {
                                pc = fim;
                                continue;
                            }
                            _ => false,
                        }
                    }
                    Inst::CasouOlhar | Inst::Casou => {
                        if let Inst::Casou = self.re.prog[pc] {
                            regs[1] = pos;
                        }
                        return Ok(Some(regs));
                    }
                };
                if !ok {
                    break;
                }
                pc += 1;
            }
        }
        Ok(None)
    }
}

impl Regex {
    /// Monta a expressão regular. `opcoes` é um texto com as letras i, m e s.
    pub fn nova(padrao: &str, opcoes: &str) -> Result<Regex, ErroRegex> {
        let opcoes = Opcoes::ler(opcoes)?;
        let mut nomes = Vec::new();
        let mut l = Leitor {
            c: padrao.chars().collect(),
            i: 0,
            grupos: 0,
            nomes: &mut nomes,
        };
        let arvore = l.alternativa()?;
        if l.i < l.c.len() {
            return Err(erro("parêntese fechado sem ter sido aberto", l.i));
        }
        let ngrupos = l.grupos;
        let mut c = Compilador {
            prog: Vec::new(),
            classes: Vec::new(),
            nregs: 0,
            nomes: &nomes,
            ngrupos,
        };
        c.no(&arvore)?;
        c.emitir(Inst::Casou);
        Ok(Regex {
            padrao: padrao.to_string(),
            opcoes,
            prog: c.prog,
            classes: c.classes,
            ngrupos,
            nregs: c.nregs,
            nomes,
        })
    }

    pub fn padrao(&self) -> &str {
        &self.padrao
    }

    pub fn opcoes(&self) -> Opcoes {
        self.opcoes
    }

    /// Quantidade de grupos com captura (sem contar o grupo 0).
    pub fn grupos(&self) -> usize {
        self.ngrupos
    }

    /// Os grupos nomeados e seus números.
    pub fn nomes(&self) -> &[(String, usize)] {
        &self.nomes
    }

    fn tentar(
        &self,
        ex: &mut Execucao,
        inicio: usize,
    ) -> Result<Option<Correspondencia>, ErroRegex> {
        let mut regs = vec![usize::MAX; 2 * (self.ngrupos + 1) + self.nregs];
        regs[0] = inicio;
        Ok(ex.rodar(0, inicio, regs)?.map(|r| Correspondencia {
            inicio,
            fim: r[1],
            grupos: (1..=self.ngrupos)
                .map(|g| {
                    let (a, b) = (r[2 * g], r[2 * g + 1]);
                    (a != usize::MAX && b != usize::MAX).then_some((a, b))
                })
                .collect(),
        }))
    }

    /// Primeira correspondência a partir da posição `desde` (em escalares).
    pub fn buscar_em(
        &self,
        t: &[char],
        desde: usize,
    ) -> Result<Option<Correspondencia>, ErroRegex> {
        let mut ex = Execucao {
            re: self,
            t,
            passos: 0,
        };
        for i in desde..=t.len() {
            if let Some(m) = self.tentar(&mut ex, i)? {
                return Ok(Some(m));
            }
        }
        Ok(None)
    }

    /// O texto inteiro corresponde ao padrão?
    pub fn corresponde_inteiro(&self, t: &[char]) -> Result<bool, ErroRegex> {
        // tenta cada caminho do começo até achar um que termine no fim do texto
        let mut tudo = self.clone();
        let n = tudo.prog.len();
        // troca o `Casou` final por `FimTexto; Casou`
        tudo.prog[n - 1] = Inst::FimTexto;
        tudo.prog.push(Inst::Casou);
        let mut ex = Execucao {
            re: &tudo,
            t,
            passos: 0,
        };
        Ok(tudo.tentar(&mut ex, 0)?.is_some())
    }

    /// Todas as correspondências, sem sobreposição, da esquerda para a direita.
    pub fn buscar_todas(&self, t: &[char]) -> Result<Vec<Correspondencia>, ErroRegex> {
        let mut r = Vec::new();
        let mut pos = 0;
        let mut ex = Execucao {
            re: self,
            t,
            passos: 0,
        };
        while pos <= t.len() {
            let mut achou = None;
            for i in pos..=t.len() {
                if let Some(m) = self.tentar(&mut ex, i)? {
                    achou = Some(m);
                    break;
                }
            }
            let Some(m) = achou else { break };
            pos = if m.fim == m.inicio { m.fim + 1 } else { m.fim };
            r.push(m);
        }
        Ok(r)
    }

    /// Troca cada correspondência pelo `modelo`, onde `$0`, `$1`... e `${nome}`
    /// são os grupos e `$$` é um cifrão.
    pub fn substituir_todas(&self, texto: &str, modelo: &str) -> Result<String, ErroRegex> {
        let t: Vec<char> = texto.chars().collect();
        let ms = self.buscar_todas(&t)?;
        let mut s = String::new();
        let mut ultimo = 0;
        for m in &ms {
            s.extend(&t[ultimo..m.inicio]);
            s.push_str(&self.expandir(&t, m, modelo)?);
            ultimo = m.fim;
        }
        s.extend(&t[ultimo..]);
        Ok(s)
    }

    /// O modelo de substituição com os grupos de `m` no lugar de `$n` e `${nome}`.
    pub fn expandir(
        &self,
        t: &[char],
        m: &Correspondencia,
        modelo: &str,
    ) -> Result<String, ErroRegex> {
        let grupo = |g: usize| -> String {
            if g == 0 {
                return t[m.inicio..m.fim].iter().collect();
            }
            match m.grupos.get(g - 1).copied().flatten() {
                Some((a, b)) => t[a..b].iter().collect(),
                None => String::new(),
            }
        };
        let c: Vec<char> = modelo.chars().collect();
        let mut s = String::new();
        let mut i = 0;
        while i < c.len() {
            if c[i] == '$' && i + 1 < c.len() {
                if c[i + 1] == '$' {
                    s.push('$');
                    i += 2;
                    continue;
                }
                if c[i + 1].is_ascii_digit() {
                    let mut j = i + 1;
                    let mut n = 0usize;
                    while j < c.len()
                        && c[j].is_ascii_digit()
                        && n * 10 + (c[j] as usize - 48) <= self.ngrupos
                    {
                        n = n * 10 + (c[j] as usize - 48);
                        j += 1;
                    }
                    if j == i + 1 {
                        return Err(erro(
                            format!("${} se refere a um grupo que não existe", c[i + 1]),
                            i,
                        ));
                    }
                    s.push_str(&grupo(n));
                    i = j;
                    continue;
                }
                // $<nome> (e ${nome}, que dentro de um texto do Gandr precisa de \$)
                if c[i + 1] == '{' || c[i + 1] == '<' {
                    let fecha = if c[i + 1] == '{' { '}' } else { '>' };
                    if let Some(f) = c[i + 2..].iter().position(|x| *x == fecha) {
                        let nome: String = c[i + 2..i + 2 + f].iter().collect();
                        let g = match nome.parse::<usize>() {
                            Ok(n) if n <= self.ngrupos => n,
                            _ => match self.nomes.iter().find(|(n, _)| *n == nome) {
                                Some((_, g)) => *g,
                                None => {
                                    return Err(erro(
                                        format!(
                                        "não existe grupo chamado `{nome}` para ${}{nome}{fecha}",
                                        c[i + 1]
                                    ),
                                        i,
                                    ))
                                }
                            },
                        };
                        s.push_str(&grupo(g));
                        i += 3 + f;
                        continue;
                    }
                }
            }
            s.push(c[i]);
            i += 1;
        }
        Ok(s)
    }

    /// Partes do texto entre as correspondências.
    pub fn dividir(&self, texto: &str) -> Result<Vec<String>, ErroRegex> {
        let t: Vec<char> = texto.chars().collect();
        let mut partes = Vec::new();
        let mut ultimo = 0;
        for m in self.buscar_todas(&t)? {
            if m.inicio == m.fim && (m.inicio == 0 || m.inicio == t.len()) {
                continue;
            }
            partes.push(t[ultimo..m.inicio].iter().collect());
            ultimo = m.fim;
        }
        partes.push(t[ultimo..].iter().collect());
        Ok(partes)
    }
}

impl fmt::Display for Regex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // a `/` do padrão aparece como no literal, `\/`
        write!(
            f,
            "r/{}/{}",
            self.padrao.replace('/', "\\/"),
            self.opcoes.texto()
        )
    }
}

// ----- conferência da escrita (lexador e literal) -------------------------------------

/// Opções aceitas: `i` (ignora maiúsculas e minúsculas), `m` (`^` e `$` em
/// cada linha) e `s` (o ponto também pega a quebra de linha).
pub const OPCOES_REGEX: &str = "ims";

/// Confere a escrita de um padrão com o próprio motor (o literal `r/.../` é
/// conferido ao ler o programa). O erro diz o que está errado.
pub fn validar_padrao(padrao: &str) -> Result<(), String> {
    Regex::nova(padrao, "").map(|_| ()).map_err(|e| e.mensagem)
}

/// Confere as opções: só as de `OPCOES_REGEX`.
pub fn validar_opcoes(opcoes: &str) -> Result<(), String> {
    Opcoes::ler(opcoes).map(|_| ()).map_err(|e| e.mensagem)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn padroes_bem_e_mal_escritos() {
        for ok in [
            "a+b",
            "\\d{3}-\\d{4}",
            "[a-z]+",
            "(?:ab)*",
            "a|b|",
            "^$",
            "x*?",
        ] {
            assert!(validar_padrao(ok).is_ok(), "{ok}");
        }
        for erro in ["(ab", "ab)", "[a-z", "*a", "a|+", "a\\", "(*)"] {
            assert!(validar_padrao(erro).is_err(), "{erro}");
        }
        assert!(validar_opcoes("is").is_ok());
        assert!(validar_opcoes("g").is_err());
    }

    fn casa(p: &str, o: &str, t: &str) -> Option<String> {
        let r = Regex::nova(p, o).unwrap();
        let c: Vec<char> = t.chars().collect();
        r.buscar_em(&c, 0)
            .unwrap()
            .map(|m| c[m.inicio..m.fim].iter().collect())
    }

    fn inteiro(p: &str, t: &str) -> bool {
        let c: Vec<char> = t.chars().collect();
        Regex::nova(p, "").unwrap().corresponde_inteiro(&c).unwrap()
    }

    #[test]
    fn basicos() {
        assert_eq!(casa("abc", "", "xxabcx").as_deref(), Some("abc"));
        assert_eq!(casa("a.c", "", "abc").as_deref(), Some("abc"));
        assert_eq!(casa("[0-9]+", "", "tem 123 itens").as_deref(), Some("123"));
        assert_eq!(
            casa("\\d{3}-\\d{4}", "", "ligue 555-1234").as_deref(),
            Some("555-1234")
        );
        assert_eq!(casa("[^a-z ]+", "", "abc DEF").as_deref(), Some("DEF"));
        assert_eq!(casa("x*", "", "abc").as_deref(), Some(""));
        assert_eq!(casa("gato|cão", "", "um cão").as_deref(), Some("cão"));
        assert_eq!(casa("\\w+", "", "  ação!").as_deref(), Some("ação"));
    }

    #[test]
    fn gulosos_e_preguicosos() {
        assert_eq!(casa("<.+>", "", "<a><b>").as_deref(), Some("<a><b>"));
        assert_eq!(casa("<.+?>", "", "<a><b>").as_deref(), Some("<a>"));
        assert_eq!(casa("a{2,3}", "", "aaaa").as_deref(), Some("aaa"));
        assert_eq!(casa("a{2,3}?", "", "aaaa").as_deref(), Some("aa"));
        assert_eq!(casa("a{2,}", "", "aaaaa").as_deref(), Some("aaaaa"));
    }

    #[test]
    fn grupos_e_nomes() {
        let r = Regex::nova("(?<dia>\\d\\d)/(?<mes>\\d\\d)/(\\d{4})", "").unwrap();
        let t: Vec<char> = "em 25/12/2026".chars().collect();
        let m = r.buscar_em(&t, 0).unwrap().unwrap();
        assert_eq!(m.grupos.len(), 3);
        assert_eq!(r.nomes()[1], ("mes".to_string(), 2));
        assert_eq!(
            r.substituir_todas("25/12/2026", "${3}-${mes}-$1").unwrap(),
            "2026-12-25"
        );
        assert_eq!(casa("(a)(b)?c", "", "ac").as_deref(), Some("ac"));
        assert_eq!(casa("(\\w)\\1", "", "abccd").as_deref(), Some("cc"));
        assert_eq!(casa("(?<x>o)\\k<x>", "", "foo").as_deref(), Some("oo"));
    }

    #[test]
    fn ancoras_e_opcoes() {
        assert_eq!(casa("^b", "", "a\nb"), None);
        assert_eq!(casa("^b", "m", "a\nb").as_deref(), Some("b"));
        assert_eq!(casa("a$", "m", "a\nb").as_deref(), Some("a"));
        assert_eq!(casa("a.b", "", "a\nb"), None);
        assert_eq!(casa("a.b", "s", "a\nb").as_deref(), Some("a\nb"));
        assert_eq!(casa("OLÁ", "i", "olá mundo").as_deref(), Some("olá"));
        assert_eq!(casa("[a-c]+", "i", "xABCx").as_deref(), Some("ABC"));
        assert_eq!(
            casa("\\bsol\\b", "", "girassol sol").as_deref(),
            Some("sol")
        );
        assert_eq!(casa("q(?=u)", "", "qatar quero").as_deref(), Some("q"));
        assert_eq!(casa("q(?!u)", "", "quero qatar").as_deref(), Some("q"));
    }

    #[test]
    fn inteiro_e_explosivos() {
        assert!(inteiro("\\d{3}\\.\\d{3}\\.\\d{3}-\\d{2}", "123.456.789-09"));
        assert!(!inteiro("\\d+", "12a"));
        assert!(inteiro("a|ab", "ab"));
        let r = Regex::nova("(a*)*b", "").unwrap();
        let t: Vec<char> = "aaaa".chars().collect();
        assert!(r.buscar_em(&t, 0).unwrap().is_none());
        let r = Regex::nova("(a+)+c", "").unwrap();
        let t: Vec<char> = "a".repeat(40).chars().collect();
        assert!(r.buscar_em(&t, 0).unwrap_err().demorou);
    }

    #[test]
    fn erros() {
        assert!(Regex::nova("[abc", "").is_err());
        assert!(Regex::nova("(abc", "").is_err());
        assert!(Regex::nova("abc)", "").is_err());
        assert!(Regex::nova("*a", "").is_err());
        assert!(Regex::nova("a{3,1}", "").is_err());
        assert!(Regex::nova("\\q", "").is_err());
        assert!(Regex::nova("a", "g").is_err());
        assert!(Regex::nova("(a)\\2", "").is_err());
    }

    #[test]
    fn dividir_e_todas() {
        let r = Regex::nova("[,;]\\s*", "").unwrap();
        assert_eq!(r.dividir("a, b;c").unwrap(), vec!["a", "b", "c"]);
        let r = Regex::nova("\\d+", "").unwrap();
        let t: Vec<char> = "1 22 333".chars().collect();
        assert_eq!(r.buscar_todas(&t).unwrap().len(), 3);
        let r = Regex::nova("", "").unwrap();
        assert_eq!(r.dividir("abc").unwrap(), vec!["a", "b", "c"]);
    }
}
