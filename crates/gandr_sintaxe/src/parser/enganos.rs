//! Enganos de quem vem de C, Java, C#, Python ou VisuAlg.
//!
//! Quando uma instrução ou um membro de classe não pôde ser lido, as funções
//! daqui olham os símbolos em volta do erro. Se eles formam uma das escritas
//! conhecidas (`inteiro x = 5`, `1,75`, `&&`, `new Conta()`...), o erro geral
//! dá lugar a um só, com a forma certa em Gandr.

use super::*;
use crate::token::palavra_reservada;

/// O tipo do Gandr com o papel de um nome de tipo de outra linguagem (ou do
/// próprio Gandr). `void` é o texto vazio.
fn tipo_conhecido(nome: &str) -> Option<&'static str> {
    let n = gandr_diagnosticos::sem_acentos(nome).to_lowercase();
    Some(match n.as_str() {
        "inteiro" => "inteiro",
        "int" | "integer" | "long" | "short" | "byte" => "inteiro",
        "real" | "float" | "double" | "numerico" => "real",
        "decimal" => "decimal",
        "texto" | "string" | "str" | "cadeia" | "literal" => "texto",
        "caractere" | "caracter" | "char" => "caractere",
        "logico" | "bool" | "boolean" => "logico",
        "void" | "vazio" => "",
        _ => return None,
    })
}

/// Um valor inicial do tipo, para os exemplos das sugestões.
fn valor_inicial(tipo: &str) -> &'static str {
    match tipo {
        "inteiro" => "0",
        "real" => "0.0",
        "texto" => "\"\"",
        "caractere" => "' '",
        "logico" => "falso",
        _ => "nulo",
    }
}

/// `n` por cento, como o Gandr escreve.
fn real(n: i64) -> String {
    let t = format!("{}", n as f64 / 100.0);
    if t.contains('.') {
        t
    } else {
        format!("{t}.0")
    }
}

/// `inteiro x` ou `Conta[] contas`: o tipo escrito antes do nome.
struct TipoNaFrente {
    /// O tipo como o Gandr escreve.
    tipo: String,
    nome: String,
    /// Posição do nome.
    pos_nome: usize,
    inicio: Span,
}

impl Parser<'_> {
    fn tk(&self, i: usize) -> &Tk {
        &self.tokens[i.min(self.tokens.len() - 1)].tk
    }

    fn span_de(&self, i: usize) -> Span {
        self.tokens[i.min(self.tokens.len() - 1)].span
    }

    fn nome_em(&self, i: usize) -> Option<&str> {
        match self.tk(i) {
            Tk::Nome(n) => Some(n),
            _ => None,
        }
    }

    /// Texto do programa entre dois símbolos, se couber numa sugestão.
    fn trecho(&self, de: usize, ate: usize) -> Option<String> {
        if ate < de {
            return None;
        }
        let ini = self.span_de(de).inicio.saturating_sub(self.base) as usize;
        let fim = self.span_de(ate).fim.saturating_sub(self.base) as usize;
        let t = self.fonte.get(ini..fim)?;
        (t.chars().count() <= 40 && !t.contains('\n')).then(|| t.to_string())
    }

    /// O símbolo em `i` pode ser o último de um valor.
    fn termina_valor(&self, i: usize) -> bool {
        matches!(
            self.tk(i),
            Tk::Nome(_) | Tk::Inteiro(_) | Tk::Real(_) | Tk::FechaParen | Tk::FechaColchete
        )
    }

    fn colados(&self, a: usize, b: usize) -> bool {
        self.span_de(a).fim == self.span_de(b).inicio
    }

    /// Fim da instrução simples que começa em `i` (posição do `;`, da quebra
    /// de linha ou da chave que a termina).
    fn fim_da_linha(&self, mut i: usize) -> usize {
        while !matches!(
            self.tk(i),
            Tk::PontoEVirgula | Tk::NovaLinha | Tk::AbreChave | Tk::FechaChave | Tk::Fim
        ) {
            i += 1;
        }
        i
    }

    /// Lê `tipo nome` a partir de `i`. Um tipo que não é dos conhecidos só
    /// vale com inicial maiúscula (`Conta c`) e quando `classes` é verdadeiro.
    fn tipo_na_frente(&self, i: usize, classes: bool) -> Option<TipoNaFrente> {
        let escrito = self.nome_em(i)?;
        let mut tipo = match tipo_conhecido(escrito) {
            Some(t) => t.to_string(),
            None if classes && escrito.starts_with(char::is_uppercase) => escrito.to_string(),
            None => return None,
        };
        let mut j = i + 1;
        while *self.tk(j) == Tk::AbreColchete && *self.tk(j + 1) == Tk::FechaColchete {
            tipo.push_str("[]");
            j += 2;
        }
        let nome = self.nome_em(j)?.to_string();
        Some(TipoNaFrente {
            tipo,
            nome,
            pos_nome: j,
            inicio: self.span_de(i),
        })
    }

    /// `(inteiro a, inteiro b)` a partir do `(`, na ordem do Gandr.
    fn parametros_trocados(&self, abre: usize) -> String {
        let mut itens = Vec::new();
        let mut i = abre + 1;
        loop {
            match self.tk(i) {
                Tk::FechaParen => return format!("({})", itens.join(", ")),
                Tk::Virgula => i += 1,
                _ => {
                    if let Some(p) = self.tipo_na_frente(i, true) {
                        itens.push(format!("{}: {}", p.nome, p.tipo));
                        i = p.pos_nome + 1;
                    } else if let (Some(n), Tk::DoisPontos, Some(t)) =
                        (self.nome_em(i), self.tk(i + 1), self.nome_em(i + 2))
                    {
                        itens.push(format!("{n}: {t}"));
                        i += 3;
                    } else {
                        return "(...)".to_string();
                    }
                }
            }
        }
    }

    fn cabecalho(&self, t: &TipoNaFrente) -> String {
        let params = self.parametros_trocados(t.pos_nome + 1);
        if t.tipo.is_empty() {
            format!("{}{params} {{ ... }}", t.nome)
        } else {
            format!("{}{params}: {} {{ ... }}", t.nome, t.tipo)
        }
    }

    fn erro_tipo_na_frente(&self, t: &TipoNaFrente, sugestao: String) -> Diagnostico {
        Diagnostico::erro("E1025", "em Gandr o tipo vem depois do nome")
            .em(
                t.inicio.juntar(self.span_de(t.pos_nome)),
                "o tipo está na frente do nome",
            )
            .sugerindo(sugestao)
    }

    fn erro_palavra(&self, i: usize, gandr: &str, sugestao: impl Into<String>) -> Diagnostico {
        Diagnostico::erro(
            "E1024",
            format!(
                "{} não é palavra do Gandr",
                self.descrever(i).replace("o nome ", "")
            ),
        )
        .em(self.span_de(i), format!("use `{gandr}`"))
        .sugerindo(sugestao)
    }

    /// Enganos que aparecem em qualquer lugar, em volta da posição do erro.
    fn engano_no_lugar(&self, primeiro: usize) -> Option<Diagnostico> {
        let mut p = self.pos;
        while *self.tk(p) == Tk::NovaLinha {
            p += 1;
        }
        // `a && b` e `a || b`: o erro cai no segundo símbolo
        if p > primeiro && self.tk(p) == self.tk(p - 1) && self.colados(p - 1, p) {
            let (gandr, exemplo) = match self.tk(p) {
                Tk::EComercial => ("e", "x > 0 e x < 10"),
                Tk::Barrinha => ("ou", "x < 0 ou x > 10"),
                _ => ("", ""),
            };
            if !gandr.is_empty() {
                let s = self.span_de(p - 1).juntar(self.span_de(p));
                let escrito = self.trecho(p - 1, p).unwrap_or_default();
                return Some(
                    Diagnostico::erro("E1024", format!("`{escrito}` não existe no Gandr"))
                        .em(s, format!("use `{gandr}`"))
                        .sugerindo(format!("em Gandr é a palavra `{gandr}`: `{exemplo}`")),
                );
            }
        }
        if let Some(n) = self.nome_em(p) {
            let gandr = match n.to_lowercase().as_str() {
                "and" => "e",
                "or" => "ou",
                "not" => "nao",
                _ => "",
            };
            if !gandr.is_empty() && p > primeiro {
                let e = crate::estrangeiras::estrangeira(n)?;
                return Some(self.erro_palavra(p, gandr, e.sugestao));
            }
        }
        if p <= primeiro {
            return None;
        }
        // `7 div 2` e `n mod 2`, do VisuAlg e do Pascal
        if let Some(escrito) = self.nome_em(p) {
            let conta = match escrito.to_lowercase().as_str() {
                "div" => Some(("/", "`/` entre dois inteiros já dá a divisão inteira")),
                "mod" => Some(("%", "o resto da divisão é `%`")),
                _ => None,
            };
            if let (Some((op, papel)), true) = (conta, self.termina_valor(p - 1)) {
                let simples = |i: usize| match self.tk(i) {
                    Tk::Nome(_) | Tk::Inteiro(_) => self.trecho(i, i),
                    _ => None,
                };
                let exemplo = match (simples(p - 1), simples(p + 1)) {
                    (Some(a), Some(b)) if *self.tk(p.wrapping_sub(2)) != Tk::Ponto => {
                        format!("{a} {op} {b}")
                    }
                    _ => format!("a {op} b"),
                };
                return Some(
                    Diagnostico::erro("E1024", format!("`{escrito}` não é operador do Gandr"))
                        .em(self.span_de(p), format!("use `{op}`"))
                        .sugerindo(format!("{papel}: `{exemplo}`")),
                );
            }
        }
        if let Some(d) = self.engano_na_conta(p) {
            return Some(d);
        }
        // `escreva "ola"` e `leia x`: na instrução, sem os parênteses
        if p == primeiro + 1 {
            if let Some(n) = self.nome_em(primeiro) {
                let resto = self.trecho(p, self.fim_da_linha(p) - 1);
                if n == "escreva" {
                    return Some(
                        Diagnostico::erro("E1001", "faltam os parênteses do `escreva`")
                            .em(self.span_de(p), "isto vai entre parênteses")
                            .sugerindo(format!(
                                "o certo é `escreva({});`",
                                resto.unwrap_or("...".into())
                            )),
                    );
                }
                if n == "leia" {
                    let nome = resto
                        .filter(|_| self.nome_em(p).is_some())
                        .unwrap_or("x".into());
                    return Some(
                        Diagnostico::erro("E1001", "faltam os parênteses do `leia`")
                            .em(self.span_de(p), "o `leia` devolve o que foi digitado")
                            .sugerindo(format!("o certo é `{nome} = leia.inteiro();`, ou `{nome} = leia();` para um texto")),
                    );
                }
                if let Some(e) = crate::estrangeiras::estrangeira(n).filter(|e| !e.controle) {
                    return Some(
                        Diagnostico::erro("E1024", format!("`{n}` não é palavra do Gandr"))
                            .em(self.span_de(primeiro), "não existe no Gandr")
                            .sugerindo(e.sugestao),
                    );
                }
            }
        }
        // `escreva(f"valor {x}")`
        if let (Tk::Texto(_) | Tk::TextoInterpolado(_), Some("f" | "F")) =
            (self.tk(p), self.nome_em(p - 1))
        {
            if self.colados(p - 1, p) {
                return Some(
                    Diagnostico::erro("E1024", "o texto do Gandr não leva `f` na frente")
                        .em(self.span_de(p - 1), "tire o `f`")
                        .sugerindo("para pôr um valor no meio do texto use `${ }`: `escreva(\"valor ${x}\")`"),
                );
            }
        }
        // `escreva(x:5:2)`, do VisuAlg e do Pascal: o erro cai no segundo `:`
        if let (Tk::DoisPontos, Tk::DoisPontos, Tk::Inteiro(casas)) =
            (self.tk(p.wrapping_sub(2)), self.tk(p), self.tk(p + 1))
        {
            if matches!(self.nome_em(primeiro), Some("escreva" | "escreval")) {
                let valor = self.nome_em(p.wrapping_sub(3)).unwrap_or("x");
                return Some(
                    Diagnostico::erro("E1024", "o Gandr não usa `:` para escolher as casas")
                        .em(
                            self.span_de(p.wrapping_sub(2)).juntar(self.span_de(p + 1)),
                            "tire isto",
                        )
                        .sugerindo(format!(
                            "use `formatar`: `escreva(formatar({valor}, {casas}))`"
                        )),
                );
            }
        }
        // `m[0, 1]`
        if *self.tk(p) == Tk::Virgula && p >= 3 {
            let abre = (primeiro..p)
                .rev()
                .take(8)
                .find(|&i| *self.tk(i) == Tk::AbreColchete);
            if let Some(abre) = abre.filter(|&a| a > primeiro && self.nome_em(a - 1).is_some()) {
                let fecha = (p..self.fim_da_linha(p)).find(|&i| *self.tk(i) == Tk::FechaColchete);
                if let (Some(m), Some(i), Some(j)) = (
                    self.nome_em(abre - 1),
                    self.trecho(abre + 1, p - 1),
                    fecha.and_then(|f| self.trecho(p + 1, f - 1)),
                ) {
                    return Some(
                        Diagnostico::erro(
                            "E1002",
                            "cada posição da matriz vai no próprio colchete",
                        )
                        .em(self.span_de(p), "a vírgula não separa a linha da coluna")
                        .sugerindo(format!("escreva `{m}[{i}][{j}]`")),
                    );
                }
            }
        }
        // `para cada x in v`
        if *self.tk(primeiro) == Tk::Para && matches!(self.nome_em(p), Some("in" | "of" | "de")) {
            return Some(self.erro_palavra(p, "em", "em Gandr é `para cada x em v { ... }`"));
        }
        // `new Conta()`, `nova Conta()` e `Novo Conta()`
        if let (Some(antes), Some(classe)) = (self.nome_em(p - 1), self.nome_em(p)) {
            if matches!(antes.to_lowercase().as_str(), "new" | "nova" | "novo") {
                return Some(self.erro_palavra(
                    p - 1,
                    "novo",
                    format!("em Gandr o objeto é criado com `novo`: `novo {classe}(...)`"),
                ));
            }
        }
        // `funcao soma(inteiro a, inteiro b)`
        if p >= 2 && matches!(self.tk(p.wrapping_sub(2)), Tk::AbreParen | Tk::Virgula) {
            if let Some(t) = self.tipo_na_frente(p - 1, true).filter(|t| t.pos_nome == p) {
                let sug = format!("escreva o parâmetro como `{}: {}`", t.nome, t.tipo);
                return Some(self.erro_tipo_na_frente(&t, sug));
            }
        }
        // `var notas: real[5]`
        if *self.tk(p) == Tk::AbreColchete
            && *self.tk(p + 2) == Tk::FechaColchete
            && p >= 3
            && *self.tk(p.wrapping_sub(2)) == Tk::DoisPontos
        {
            if let (Some(tipo), Some(nome)) = (
                self.nome_em(p - 1).and_then(tipo_conhecido),
                self.nome_em(p.wrapping_sub(3)),
            ) {
                let nome = nome.to_string();
                return Some(self.erro_vetor_com_tamanho(p, &nome, tipo));
            }
        }
        None
    }

    /// Operadores de outras linguagens e da matemática no meio de uma conta.
    fn engano_na_conta(&self, p: usize) -> Option<Diagnostico> {
        // `x <> 3`
        if *self.tk(p) == Tk::Maior && *self.tk(p - 1) == Tk::Menor && self.colados(p - 1, p) {
            return Some(
                Diagnostico::erro("E1024", "`<>` não existe no Gandr")
                    .em(self.span_de(p - 1).juntar(self.span_de(p)), "use `!=`")
                    .sugerindo("diferente é `!=`: `x != 3`"),
            );
        }
        // `a x b`
        let comeca_valor = matches!(
            self.tk(p + 1),
            Tk::Nome(_) | Tk::Inteiro(_) | Tk::Real(_) | Tk::AbreParen
        );
        if matches!(self.nome_em(p), Some("x" | "X"))
            && self.termina_valor(p - 1)
            && comeca_valor
            && !self
                .nome_em(p - 1)
                .is_some_and(|n| tipo_conhecido(n).is_some())
        {
            let conta = match (self.trecho(p - 1, p - 1), self.trecho(p + 1, p + 1)) {
                (Some(a), Some(b)) if a != ")" && a != "]" && b != "(" => format!("{a} * {b}"),
                _ => "a * b".to_string(),
            };
            return Some(
                Diagnostico::erro("E1024", "`x` não é o sinal de vezes")
                    .em(self.span_de(p), "use `*`")
                    .sugerindo(format!("para multiplicar escreva `{conta}`")),
            );
        }
        // `p * 10%`
        if *self.tk(p - 1) == Tk::Porcento
            && matches!(
                self.tk(p),
                Tk::FechaParen
                    | Tk::PontoEVirgula
                    | Tk::Virgula
                    | Tk::Mais
                    | Tk::Asterisco
                    | Tk::Barra
                    | Tk::Fim
            )
        {
            let sugestao = match self.tk(p.wrapping_sub(2)) {
                Tk::Inteiro(n) if (0..=1000).contains(n) => {
                    format!(
                        "{n} por cento é `{}`, como em `preco * {}`",
                        real(*n),
                        real(*n)
                    )
                }
                _ => "para a porcentagem divida por `100.0`".to_string(),
            };
            return Some(
                Diagnostico::erro("E1003", "`%` é o resto da divisão, não a porcentagem")
                    .em(self.span_de(p - 1), "aqui falta um valor depois do `%`")
                    .sugerindo(sugestao),
            );
        }
        None
    }

    fn erro_vetor_com_tamanho(&self, abre: usize, nome: &str, tipo: &str) -> Diagnostico {
        let n = self.trecho(abre + 1, abre + 1).unwrap_or("10".into());
        // `inteiro[3][4]`
        if *self.tk(abre + 3) == Tk::AbreColchete && *self.tk(abre + 5) == Tk::FechaColchete {
            let m = self.trecho(abre + 4, abre + 4).unwrap_or("10".into());
            return Diagnostico::erro("E1027", "o tamanho da matriz não faz parte do tipo")
                .em(
                    self.span_de(abre).juntar(self.span_de(abre + 5)),
                    "o tamanho não vai aqui",
                )
                .sugerindo(format!(
                    "crie a matriz já com os elementos: `var {nome} = matriz({n}, {m}, {});`",
                    valor_inicial(tipo)
                ));
        }
        Diagnostico::erro("E1027", "o tamanho do vetor não faz parte do tipo")
            .em(
                self.span_de(abre).juntar(self.span_de(abre + 2)),
                "o tamanho não vai aqui",
            )
            .sugerindo(format!(
                "crie o vetor já com os elementos: `var {nome} = vetor({n}, {});`",
                valor_inicial(tipo)
            ))
    }

    /// `1,75` onde cabe um valor só.
    fn decimal_com_virgula(&self, primeiro: usize) -> Option<Diagnostico> {
        let fim = self.fim_da_linha(primeiro);
        let i = (primeiro + 1..fim).find(|&i| {
            *self.tk(i) == Tk::Virgula
                && matches!(self.tk(i - 1), Tk::Inteiro(_))
                && matches!(self.tk(i + 1), Tk::Inteiro(_))
                && self.colados(i - 1, i)
                && self.colados(i, i + 1)
                && *self.tk(i + 2) != Tk::Virgula
        })?;
        if !matches!(
            self.tk(i - 2),
            Tk::Atribui
                | Tk::Retorna
                | Tk::MaisIgual
                | Tk::MenosIgual
                | Tk::VezesIgual
                | Tk::DivIgual
        ) && self.pos != i
        {
            return None;
        }
        let escrito = self.trecho(i - 1, i + 1)?;
        Some(
            Diagnostico::erro("E1026", "número com vírgula no lugar do ponto")
                .em(
                    self.span_de(i - 1).juntar(self.span_de(i + 1)),
                    "o Gandr lê aqui dois números",
                )
                .explicando(
                    "no código, a vírgula separa valores; as casas decimais vêm depois de um ponto",
                )
                .sugerindo(format!("escreva `{}`", escrito.replace(',', "."))),
        )
    }

    /// Enganos do começo da instrução.
    fn engano_no_comeco(&self, primeiro: usize) -> Option<Diagnostico> {
        let declara = matches!(self.tk(primeiro), Tk::Var | Tk::Const);
        let funcao = *self.tk(primeiro) == Tk::Funcao;
        let i = if declara || funcao {
            primeiro + 1
        } else {
            primeiro
        };
        let palavra = match self.tk(primeiro) {
            // `const` ou `constante`, como o aluno escreveu
            Tk::Const => self.trecho(primeiro, primeiro).unwrap_or("const".into()),
            _ => "var".to_string(),
        };
        // `var x int = 5`
        if declara && self.pos == i + 1 {
            if let (Some(nome), Some(tipo)) = (
                self.nome_em(i).filter(|n| tipo_conhecido(n).is_none()),
                self.nome_em(i + 1).and_then(tipo_conhecido),
            ) {
                return Some(
                    Diagnostico::erro("E1025", "falta `:` entre o nome e o tipo")
                        .em(self.span_de(i + 1), "o tipo vem depois de `:`")
                        .sugerindo(format!("escreva `{palavra} {nome}: {tipo} = ...;`")),
                );
            }
        }
        let t = match self.tipo_na_frente(i, true) {
            Some(t) if self.pos <= t.pos_nome + 1 => t,
            _ if declara || funcao => return self.nome_partido(i),
            _ => return None,
        };
        let depois = t.pos_nome + 1;
        match self.tk(depois) {
            Tk::AbreParen => {
                let sug = format!("escreva `funcao {}`", self.cabecalho(&t));
                Some(self.erro_tipo_na_frente(&t, sug))
            }
            _ if funcao || t.tipo.is_empty() => None,
            Tk::AbreColchete if *self.tk(depois + 2) == Tk::FechaColchete => {
                let tipo = t.tipo.clone();
                Some(self.erro_vetor_com_tamanho(depois, &t.nome, &tipo))
            }
            Tk::Atribui => {
                let fim = self.fim_da_linha(depois + 1);
                let criacao = matches!(self.nome_em(depois + 1), Some("new" | "nova"));
                let de = depois + 1 + usize::from(criacao);
                let valor = match self.trecho(de, fim - 1) {
                    Some(v) if criacao => format!("novo {v}"),
                    Some(v) => v,
                    None => "...".to_string(),
                };
                let sug = format!("escreva `{palavra} {}: {} = {valor};`", t.nome, t.tipo);
                Some(self.erro_tipo_na_frente(&t, sug))
            }
            Tk::PontoEVirgula | Tk::NovaLinha | Tk::Virgula | Tk::Fim => {
                // `inteiro a, b, c;`
                let mut nomes = t.nome.clone();
                let mut j = depois;
                while let (Tk::Virgula, Some(n)) = (self.tk(j), self.nome_em(j + 1)) {
                    nomes.push_str(", ");
                    nomes.push_str(n);
                    j += 2;
                }
                let sug = format!("escreva `var {nomes}: {};`", t.tipo);
                Some(self.erro_tipo_na_frente(&t, sug))
            }
            _ => None,
        }
    }

    /// `var nota final = 7` e `var nota-final = 7`: o nome é um só.
    fn nome_partido(&self, i: usize) -> Option<Diagnostico> {
        let mut partes = vec![self.nome_em(i)?.to_string()];
        let mut j = i + 1;
        let hifen = *self.tk(j) == Tk::Menos;
        loop {
            let k = j + usize::from(hifen && *self.tk(j) == Tk::Menos);
            match self.nome_em(k) {
                Some(n) if k > j || !hifen => partes.push(n.to_string()),
                _ => break,
            }
            j = k + 1;
        }
        let fim = matches!(
            self.tk(j),
            Tk::Atribui
                | Tk::DoisPontos
                | Tk::PontoEVirgula
                | Tk::NovaLinha
                | Tk::AbreParen
                | Tk::Fim
        );
        if partes.len() < 2 || partes.len() > 5 || !fim || self.pos > j {
            return None;
        }
        let mut junto = partes[0].clone();
        for p in &partes[1..] {
            let mut letras = p.chars();
            junto.extend(letras.next().into_iter().flat_map(char::to_uppercase));
            junto.push_str(letras.as_str());
        }
        let (o_que, sublinhado) = if hifen {
            ("hífen", partes.join("_"))
        } else {
            ("espaço", partes.join("_"))
        };
        Some(
            Diagnostico::erro("E1001", format!("o nome não pode ter {o_que}"))
                .em(
                    self.span_de(i).juntar(self.span_de(j - 1)),
                    "isto precisa ser um nome só",
                )
                .sugerindo(format!("junte as palavras: `{junto}` ou `{sublinhado}`")),
        )
    }

    /// `Se`, `Var`, `Enquanto`: palavras do Gandr com maiúscula.
    fn palavra_em_maiusculas(&self, primeiro: usize) -> Option<Diagnostico> {
        let n = self.nome_em(primeiro)?;
        let minusculas = gandr_diagnosticos::sem_acentos(n).to_lowercase();
        let reservada = palavra_reservada(&minusculas)?;
        if minusculas == *n || matches!(reservada, Tk::Reservada(_)) {
            return None;
        }
        Some(self.erro_palavra(
            primeiro,
            &minusculas,
            "o Gandr diferencia maiúsculas de minúsculas, e as palavras da linguagem são em minúsculas",
        ))
    }

    /// A instrução que começa em `primeiro` deu erro: troca os erros dela por
    /// um que mostra a forma certa, quando o engano é conhecido.
    pub(super) fn engano_na_instrucao(&mut self, primeiro: usize, ndiags: usize) -> bool {
        if !self.erro_de_leitura(ndiags) {
            return false;
        }
        if self.programa_do_visualg(primeiro) {
            self.trocar_erros(
                ndiags,
                Diagnostico::erro("E1024", "isto é um programa do VisuAlg")
                    .em(self.span_de(primeiro), "começa com `algoritmo`")
                    .sugerindo("salve o arquivo com a extensão .alg: o Gandr abre e roda programas do VisuAlg direto"),
            );
            self.pos = self.tokens.len() - 1;
            return true;
        }
        // `programa { funcao inicio() { ... } }`
        if self.nome_em(primeiro) == Some("programa") && *self.tk(primeiro + 1) == Tk::AbreChave {
            self.trocar_erros(
                ndiags,
                Diagnostico::erro("E1024", "isto é um programa do Portugol Studio")
                    .em(self.span_de(primeiro), "começa com `programa`")
                    .sugerindo("salve o arquivo com a extensão .por: o Gandr abre e roda programas do Portugol Studio direto"),
            );
            self.pos = self.tokens.len() - 1;
            return true;
        }
        // `} se nao {`
        let (a, b, c) = (
            self.tk(primeiro),
            self.tk(primeiro + 1),
            self.tk(primeiro + 2),
        );
        if (a, b, c) == (&Tk::Se, &Tk::Nao, &Tk::AbreChave) {
            self.trocar_erros(
                ndiags,
                Diagnostico::erro("E1024", "`senao` é uma palavra só")
                    .em(
                        self.span_de(primeiro).juntar(self.span_de(primeiro + 1)),
                        "junte as duas",
                    )
                    .sugerindo("escreva `se x > 0 { ... } senao { ... }`"),
            );
            self.pos = primeiro + 2;
            return true;
        }
        let d = self
            .engano_no_lugar(primeiro)
            .or_else(|| self.palavra_em_maiusculas(primeiro))
            .or_else(|| self.engano_no_comeco(primeiro))
            .or_else(|| self.decimal_com_virgula(primeiro));
        match d {
            Some(d) => {
                self.trocar_erros(ndiags, d);
                true
            }
            None => {
                self.dois_pontos_do_python(ndiags);
                self.faltou_a_chave(primeiro, ndiags);
                false
            }
        }
    }

    /// O mesmo, para um membro de classe.
    pub(super) fn engano_no_membro(&mut self, primeiro: usize, ndiags: usize) -> bool {
        if !self.erro_de_leitura(ndiags) {
            return false;
        }
        let p = self.pos;
        // `funcao sacar(...)`, `metodo sacar(...)`, `def sacar(...)`
        let palavra = if *self.tk(p) == Tk::Funcao {
            Some(p)
        } else {
            (p > primeiro
                && matches!(
                    self.nome_em(p - 1).map(str::to_lowercase).as_deref(),
                    Some(
                        "metodo" | "método" | "procedimento" | "function" | "func" | "def" | "fun"
                    )
                ))
            .then(|| p - 1)
        };
        let d = if let Some((i, nome)) =
            palavra.and_then(|i| Some((i, self.nome_em(i + 1)?.to_string())))
        {
            let escrita = self.trecho(i, i).unwrap_or_default();
            Some(
                Diagnostico::erro(
                    "E1024",
                    format!("dentro da classe o método não leva `{escrita}`"),
                )
                .em(self.span_de(i), "tire esta palavra")
                .sugerindo(format!(
                    "o método começa pelo nome: `{nome}(...) {{ ... }}`"
                )),
            )
        } else if let Some(d) = self.engano_no_lugar(primeiro) {
            Some(d)
        } else {
            // `privado real saldo;` e `inteiro somar(int a)`
            (primeiro..=p)
                .find_map(|i| self.tipo_na_frente(i, true))
                .filter(|t| p <= t.pos_nome + 1)
                .map(|t| {
                    let sug = if *self.tk(t.pos_nome + 1) == Tk::AbreParen {
                        format!("escreva `{}`", self.cabecalho(&t))
                    } else {
                        format!("escreva `{}: {};`", t.nome, t.tipo)
                    };
                    self.erro_tipo_na_frente(&t, sug)
                })
        };
        match d {
            Some(d) => {
                self.trocar_erros(ndiags, d);
                true
            }
            None => false,
        }
    }

    /// Só os erros gerais de leitura dão lugar a um mais certeiro.
    fn erro_de_leitura(&self, ndiags: usize) -> bool {
        self.diags
            .get(ndiags)
            .is_some_and(|d| matches!(d.codigo, "E1001" | "E1002" | "E1003" | "E1007"))
    }

    fn trocar_erros(&mut self, ndiags: usize, d: Diagnostico) {
        self.diags.truncate(ndiags);
        self.diags.push(d);
    }

    fn programa_do_visualg(&self, primeiro: usize) -> bool {
        self.nome_em(primeiro)
            .is_some_and(|n| n.eq_ignore_ascii_case("algoritmo"))
            && matches!(self.tk(primeiro + 1), Tk::Texto(_))
    }

    /// `se x > 0:` ganha a sugestão das chaves.
    fn dois_pontos_do_python(&mut self, ndiags: usize) {
        if *self.tk(self.pos) != Tk::DoisPontos {
            return;
        }
        if let Some(d) = self.diags.get_mut(ndiags) {
            if d.sugestao.is_none() && d.mensagem.contains("`{`") {
                d.sugestao = Some(
                    "o bloco do Gandr fica entre chaves: troque `:` por `{` e feche com `}`".into(),
                );
            }
        }
    }

    /// `se (x > 7);` e o `se` ou o laço com o corpo sem chaves.
    fn faltou_a_chave(&mut self, primeiro: usize, ndiags: usize) {
        let dono = self.tk(primeiro).clone();
        if !matches!(dono, Tk::Se | Tk::Enquanto | Tk::Para) {
            return;
        }
        let dono = dono.simbolo();
        let ponto = *self.tk(self.pos) == Tk::PontoEVirgula;
        if let Some(d) = self.diags.get_mut(ndiags) {
            if d.sugestao.is_none() && d.mensagem.contains("`{`") {
                d.sugestao = Some(if ponto {
                    format!("tire este `;`: ele termina o `{dono}` antes do bloco; o certo é `{dono} ... {{ ... }}`")
                } else {
                    format!("o bloco do `{dono}` fica entre chaves, mesmo com uma linha só: `{dono} ... {{ ... }}`")
                });
            }
        }
    }

    /// Depois de um engano conhecido, continua no bloco da instrução (se ela
    /// tem um) ou na próxima, para o resto do programa não dar erros falsos.
    pub(super) fn seguir_depois_do_engano(&mut self, primeiro: usize) -> bool {
        let mut nivel = 0i32;
        let mut i = primeiro;
        loop {
            match self.tk(i) {
                Tk::AbreParen | Tk::AbreColchete => nivel += 1,
                Tk::FechaParen | Tk::FechaColchete => nivel -= 1,
                Tk::AbreChave if nivel <= 0 => break,
                Tk::AbreChave | Tk::FechaChave | Tk::Fim => return false,
                Tk::PontoEVirgula | Tk::NovaLinha if nivel <= 0 => return false,
                _ => {}
            }
            i += 1;
        }
        if i < self.pos {
            return false;
        }
        self.pos = i;
        self.ignora_nl = 0;
        self.em_funcao += 1;
        self.em_laco += 1;
        let _ = self.bloco();
        self.em_funcao -= 1;
        self.em_laco -= 1;
        true
    }
}
