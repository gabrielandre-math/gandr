//! Leitor de TOML escrito do zero, só com o necessário para `exercicio.toml`
//! e `pacote.toml`: textos simples (`"..."` e `'...'`) e de várias linhas
//! (`"""..."""` e `'''...'''`), inteiros, reais, lógicos, listas, tabelas
//! (`[nome]`, `[a.b]`, chaves com ponto), tabelas na mesma linha (`{ a = 1 }`),
//! vetores de tabelas (`[[nome]]`) e comentários com `#`. Datas não são lidas.

use std::fmt;

/// Um valor TOML. As tabelas guardam os pares na ordem em que foram escritos.
#[derive(Debug, Clone, PartialEq)]
pub enum Toml {
    Texto(String),
    Inteiro(i64),
    Real(f64),
    Logico(bool),
    Lista(Vec<Toml>),
    Tabela(Vec<(String, Toml)>),
}

/// Erro de leitura, com a linha (a partir de 1).
#[derive(Debug, Clone, PartialEq)]
pub struct ErroToml {
    pub linha: usize,
    pub mensagem: String,
}

impl fmt::Display for ErroToml {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "linha {}: {}", self.linha, self.mensagem)
    }
}

impl Toml {
    /// Valor de uma chave de tabela.
    pub fn obter(&self, chave: &str) -> Option<&Toml> {
        match self {
            Toml::Tabela(v) => v.iter().find(|(k, _)| k == chave).map(|(_, x)| x),
            _ => None,
        }
    }

    pub fn texto(&self) -> Option<&str> {
        match self {
            Toml::Texto(t) => Some(t),
            _ => None,
        }
    }

    pub fn inteiro(&self) -> Option<i64> {
        match self {
            Toml::Inteiro(n) => Some(*n),
            _ => None,
        }
    }

    /// Número (inteiro ou real) como real.
    pub fn real(&self) -> Option<f64> {
        match self {
            Toml::Inteiro(n) => Some(*n as f64),
            Toml::Real(r) => Some(*r),
            _ => None,
        }
    }

    pub fn logico(&self) -> Option<bool> {
        match self {
            Toml::Logico(b) => Some(*b),
            _ => None,
        }
    }

    pub fn lista(&self) -> Option<&[Toml]> {
        match self {
            Toml::Lista(v) => Some(v),
            _ => None,
        }
    }

    pub fn pares(&self) -> Option<&[(String, Toml)]> {
        match self {
            Toml::Tabela(v) => Some(v),
            _ => None,
        }
    }

    /// Nome do tipo, para mensagens.
    pub fn nome_tipo(&self) -> &'static str {
        match self {
            Toml::Texto(_) => "texto",
            Toml::Inteiro(_) => "inteiro",
            Toml::Real(_) => "real",
            Toml::Logico(_) => "lógico",
            Toml::Lista(_) => "lista",
            Toml::Tabela(_) => "tabela",
        }
    }
}

/// Lê um documento TOML inteiro (o resultado é sempre uma tabela).
pub fn ler(texto: &str) -> Result<Toml, ErroToml> {
    let mut l = Leitor {
        c: texto.chars().collect(),
        pos: 0,
        linha: 1,
    };
    let mut raiz: Vec<(String, Toml)> = Vec::new();
    // caminho da tabela atual; `true` no segmento indica "último item do vetor de tabelas"
    let mut atual: Vec<String> = Vec::new();
    // tabelas declaradas com [nome] (não podem repetir)
    let mut declaradas: Vec<Vec<String>> = Vec::new();
    loop {
        l.pular_espacos_e_linhas();
        let Some(c) = l.olhar() else { break };
        if c == '[' {
            let vetor = l.olhar_em(1) == Some('[');
            l.avancar();
            if vetor {
                l.avancar();
            }
            l.pular_espacos();
            let caminho = l.chave_com_pontos()?;
            l.pular_espacos();
            l.esperar(']')?;
            if vetor {
                l.esperar(']')?;
            }
            l.fim_de_linha()?;
            if vetor {
                let linha = l.linha;
                let destino = navegar(&mut raiz, &caminho[..caminho.len() - 1], linha)?;
                let ultimo = caminho.last().unwrap();
                match destino.iter_mut().find(|(k, _)| k == ultimo) {
                    Some((_, Toml::Lista(v))) => v.push(Toml::Tabela(Vec::new())),
                    Some(_) => {
                        return Err(l.erro(format!(
                            "`{}` já foi definido e não é um vetor de tabelas",
                            caminho.join(".")
                        )))
                    }
                    None => {
                        destino.push((ultimo.clone(), Toml::Lista(vec![Toml::Tabela(Vec::new())])))
                    }
                }
            } else {
                if declaradas.contains(&caminho) {
                    return Err(l.erro(format!(
                        "a tabela [{}] aparece duas vezes",
                        caminho.join(".")
                    )));
                }
                declaradas.push(caminho.clone());
                let linha = l.linha;
                navegar(&mut raiz, &caminho, linha)?;
            }
            atual = caminho;
            continue;
        }
        // par chave = valor
        let chave = l.chave_com_pontos()?;
        l.pular_espacos();
        l.esperar('=')?;
        l.pular_espacos();
        let linha = l.linha;
        let valor = l.valor()?;
        l.fim_de_linha()?;
        let mut caminho = atual.clone();
        caminho.extend(chave[..chave.len() - 1].iter().cloned());
        let tabela = navegar(&mut raiz, &caminho, linha)?;
        let nome = chave.last().unwrap().clone();
        if tabela.iter().any(|(k, _)| *k == nome) {
            return Err(ErroToml {
                linha,
                mensagem: format!("a chave `{}` aparece duas vezes", chave.join(".")),
            });
        }
        tabela.push((nome, valor));
    }
    Ok(Toml::Tabela(raiz))
}

/// Desce (criando o que faltar) até a tabela do caminho. Num vetor de tabelas,
/// entra na última.
fn navegar<'a>(
    raiz: &'a mut Vec<(String, Toml)>,
    caminho: &[String],
    linha: usize,
) -> Result<&'a mut Vec<(String, Toml)>, ErroToml> {
    let mut t = raiz;
    for seg in caminho {
        let i = match t.iter().position(|(k, _)| k == seg) {
            Some(i) => i,
            None => {
                t.push((seg.clone(), Toml::Tabela(Vec::new())));
                t.len() - 1
            }
        };
        let tipo = t[i].1.nome_tipo();
        let entra = match &t[i].1 {
            Toml::Tabela(_) => true,
            Toml::Lista(v) => matches!(v.last(), Some(Toml::Tabela(_))),
            _ => false,
        };
        if !entra {
            return Err(ErroToml {
                linha,
                mensagem: format!("`{seg}` é {tipo} e não uma tabela"),
            });
        }
        t = match &mut t[i].1 {
            Toml::Tabela(v) => v,
            Toml::Lista(v) => match v.last_mut() {
                Some(Toml::Tabela(x)) => x,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
    }
    Ok(t)
}

struct Leitor {
    c: Vec<char>,
    pos: usize,
    linha: usize,
}

impl Leitor {
    fn olhar(&self) -> Option<char> {
        self.c.get(self.pos).copied()
    }

    fn olhar_em(&self, k: usize) -> Option<char> {
        self.c.get(self.pos + k).copied()
    }

    fn avancar(&mut self) -> Option<char> {
        let c = self.olhar()?;
        self.pos += 1;
        if c == '\n' {
            self.linha += 1;
        }
        Some(c)
    }

    fn comeca(&self, s: &str) -> bool {
        s.chars()
            .enumerate()
            .all(|(i, c)| self.olhar_em(i) == Some(c))
    }

    fn erro(&self, mensagem: impl Into<String>) -> ErroToml {
        ErroToml {
            linha: self.linha,
            mensagem: mensagem.into(),
        }
    }

    fn esperar(&mut self, c: char) -> Result<(), ErroToml> {
        match self.olhar() {
            Some(x) if x == c => {
                self.avancar();
                Ok(())
            }
            Some(x) => Err(self.erro(format!("esperava `{c}`, mas encontrei `{x}`"))),
            None => Err(self.erro(format!("esperava `{c}`, mas o arquivo acabou"))),
        }
    }

    fn pular_espacos(&mut self) {
        while matches!(self.olhar(), Some(' ' | '\t')) {
            self.avancar();
        }
    }

    fn pular_comentario(&mut self) {
        if self.olhar() == Some('#') {
            while !matches!(self.olhar(), None | Some('\n')) {
                self.avancar();
            }
        }
    }

    fn pular_espacos_e_linhas(&mut self) {
        loop {
            self.pular_espacos();
            self.pular_comentario();
            match self.olhar() {
                Some('\n') | Some('\r') => {
                    self.avancar();
                }
                _ => break,
            }
        }
    }

    /// Depois de um valor ou cabeçalho: só espaços e um comentário até o fim da linha.
    fn fim_de_linha(&mut self) -> Result<(), ErroToml> {
        self.pular_espacos();
        self.pular_comentario();
        match self.olhar() {
            None => Ok(()),
            Some('\n') => {
                self.avancar();
                Ok(())
            }
            Some('\r') if self.olhar_em(1) == Some('\n') => {
                self.avancar();
                self.avancar();
                Ok(())
            }
            Some(c) => Err(self.erro(format!(
                "esperava o fim da linha, mas encontrei `{c}` (cada chave fica numa linha)"
            ))),
        }
    }

    fn chave_simples(&mut self) -> Result<String, ErroToml> {
        match self.olhar() {
            Some('"') => {
                self.avancar();
                self.texto_basico()
            }
            Some('\'') => {
                self.avancar();
                self.texto_literal()
            }
            _ => {
                let inicio = self.pos;
                while matches!(self.olhar(), Some(c) if c.is_alphanumeric() || c == '_' || c == '-')
                {
                    self.avancar();
                }
                if self.pos == inicio {
                    return Err(match self.olhar() {
                        Some(c) => {
                            self.erro(format!("esperava o nome de uma chave, mas encontrei `{c}`"))
                        }
                        None => self.erro("esperava o nome de uma chave"),
                    });
                }
                Ok(self.c[inicio..self.pos].iter().collect())
            }
        }
    }

    fn chave_com_pontos(&mut self) -> Result<Vec<String>, ErroToml> {
        let mut partes = vec![self.chave_simples()?];
        loop {
            self.pular_espacos();
            if self.olhar() == Some('.') {
                self.avancar();
                self.pular_espacos();
                partes.push(self.chave_simples()?);
            } else {
                break;
            }
        }
        Ok(partes)
    }

    fn valor(&mut self) -> Result<Toml, ErroToml> {
        match self.olhar() {
            None => Err(self.erro("faltou o valor depois de `=`")),
            Some('"') => {
                if self.comeca("\"\"\"") {
                    self.pos += 3;
                    self.texto_basico_varias_linhas().map(Toml::Texto)
                } else {
                    self.avancar();
                    self.texto_basico().map(Toml::Texto)
                }
            }
            Some('\'') => {
                if self.comeca("'''") {
                    self.pos += 3;
                    self.texto_literal_varias_linhas().map(Toml::Texto)
                } else {
                    self.avancar();
                    self.texto_literal().map(Toml::Texto)
                }
            }
            Some('[') => self.lista(),
            Some('{') => self.tabela_em_linha(),
            Some('t') if self.comeca("true") => {
                self.pos += 4;
                Ok(Toml::Logico(true))
            }
            Some('f') if self.comeca("false") => {
                self.pos += 5;
                Ok(Toml::Logico(false))
            }
            Some(c) if c.is_ascii_digit() || matches!(c, '+' | '-' | 'i' | 'n') => self.numero(),
            Some(c) => Err(self.erro(format!(
                "valor inválido começando com `{c}` (textos vão entre aspas)"
            ))),
        }
    }

    fn escape(&mut self) -> Result<char, ErroToml> {
        let Some(c) = self.avancar() else {
            return Err(self.erro("o texto acabou no meio de uma sequência com \\"));
        };
        Ok(match c {
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'e' => '\u{1b}',
            '"' => '"',
            '\\' => '\\',
            'u' | 'U' => {
                let n = if c == 'u' { 4 } else { 8 };
                let mut h = String::new();
                for _ in 0..n {
                    match self.avancar() {
                        Some(d) if d.is_ascii_hexdigit() => h.push(d),
                        _ => {
                            return Err(
                                self.erro(format!("\\{c} precisa de {n} dígitos hexadecimais"))
                            )
                        }
                    }
                }
                u32::from_str_radix(&h, 16)
                    .ok()
                    .and_then(char::from_u32)
                    .ok_or_else(|| self.erro(format!("\\{c}{h} não é um caractere válido")))?
            }
            outro => return Err(self.erro(format!("sequência de escape desconhecida: \\{outro}"))),
        })
    }

    fn texto_basico(&mut self) -> Result<String, ErroToml> {
        let mut s = String::new();
        loop {
            match self.olhar() {
                None | Some('\n') => {
                    return Err(self.erro(
                        "o texto não foi fechado nesta linha (para várias linhas use \"\"\")",
                    ))
                }
                Some('"') => {
                    self.avancar();
                    return Ok(s);
                }
                Some('\\') => {
                    self.avancar();
                    s.push(self.escape()?);
                }
                Some(c) => {
                    self.avancar();
                    s.push(c);
                }
            }
        }
    }

    fn texto_literal(&mut self) -> Result<String, ErroToml> {
        let mut s = String::new();
        loop {
            match self.avancar() {
                None | Some('\n') => return Err(self.erro("o texto não foi fechado nesta linha")),
                Some('\'') => return Ok(s),
                Some(c) => s.push(c),
            }
        }
    }

    fn pular_primeira_quebra(&mut self) {
        if self.comeca("\r\n") {
            self.avancar();
            self.avancar();
        } else if self.olhar() == Some('\n') {
            self.avancar();
        }
    }

    fn texto_basico_varias_linhas(&mut self) -> Result<String, ErroToml> {
        self.pular_primeira_quebra();
        let mut s = String::new();
        loop {
            if self.comeca("\"\"\"") {
                self.pos += 3;
                // aspas a mais logo antes do fechamento fazem parte do texto
                while self.olhar() == Some('"') {
                    s.push('"');
                    self.avancar();
                }
                return Ok(s);
            }
            match self.olhar() {
                None => return Err(self.erro("o texto com \"\"\" não foi fechado")),
                Some('\\') => {
                    self.avancar();
                    // barra no fim da linha: junta com a próxima, sem os espaços
                    let mut k = 0;
                    while matches!(self.olhar_em(k), Some(' ' | '\t')) {
                        k += 1;
                    }
                    if matches!(self.olhar_em(k), Some('\n' | '\r')) {
                        while matches!(self.olhar(), Some(' ' | '\t' | '\n' | '\r')) {
                            self.avancar();
                        }
                    } else {
                        s.push(self.escape()?);
                    }
                }
                Some('\r') if self.olhar_em(1) == Some('\n') => {
                    self.avancar();
                }
                Some(c) => {
                    self.avancar();
                    s.push(c);
                }
            }
        }
    }

    fn texto_literal_varias_linhas(&mut self) -> Result<String, ErroToml> {
        self.pular_primeira_quebra();
        let mut s = String::new();
        loop {
            if self.comeca("'''") {
                self.pos += 3;
                while self.olhar() == Some('\'') {
                    s.push('\'');
                    self.avancar();
                }
                return Ok(s);
            }
            match self.avancar() {
                None => return Err(self.erro("o texto com ''' não foi fechado")),
                Some('\r') if self.olhar() == Some('\n') => {}
                Some(c) => s.push(c),
            }
        }
    }

    fn numero(&mut self) -> Result<Toml, ErroToml> {
        let inicio = self.pos;
        while matches!(self.olhar(), Some(c) if c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.' | '_'))
        {
            self.avancar();
        }
        let bruto: String = self.c[inicio..self.pos].iter().collect();
        let invalido = || ErroToml {
            linha: self.linha,
            mensagem: format!("número inválido: `{bruto}`"),
        };
        let (sinal, corpo) = match bruto.as_bytes().first() {
            Some(b'-') => (-1.0, &bruto[1..]),
            Some(b'+') => (1.0, &bruto[1..]),
            _ => (1.0, &bruto[..]),
        };
        match corpo {
            "inf" => return Ok(Toml::Real(sinal * f64::INFINITY)),
            "nan" => return Ok(Toml::Real(f64::NAN)),
            _ => {}
        }
        if corpo.starts_with('_') || corpo.ends_with('_') || corpo.contains("__") {
            return Err(invalido());
        }
        let limpo = corpo.replace('_', "");
        for (prefixo, base) in [("0x", 16), ("0o", 8), ("0b", 2)] {
            if let Some(d) = limpo.strip_prefix(prefixo) {
                if sinal < 0.0 || bruto.starts_with('+') {
                    return Err(invalido());
                }
                return i64::from_str_radix(d, base)
                    .map(Toml::Inteiro)
                    .map_err(|_| invalido());
            }
        }
        if limpo.is_empty() || !limpo.chars().next().unwrap().is_ascii_digit() {
            return Err(invalido());
        }
        let eh_real = limpo.contains(['.', 'e', 'E']);
        if eh_real {
            if limpo.starts_with('.')
                || limpo.ends_with('.')
                || limpo.contains(".e")
                || limpo.contains(".E")
            {
                return Err(invalido());
            }
            limpo
                .parse::<f64>()
                .map(|r| Toml::Real(sinal * r))
                .map_err(|_| invalido())
        } else {
            if limpo.len() > 1 && limpo.starts_with('0') {
                return Err(invalido());
            }
            let texto = if sinal < 0.0 {
                format!("-{limpo}")
            } else {
                limpo
            };
            texto
                .parse::<i64>()
                .map(Toml::Inteiro)
                .map_err(|_| invalido())
        }
    }

    fn lista(&mut self) -> Result<Toml, ErroToml> {
        self.esperar('[')?;
        let mut v = Vec::new();
        loop {
            self.pular_espacos_e_linhas();
            if self.olhar() == Some(']') {
                self.avancar();
                return Ok(Toml::Lista(v));
            }
            v.push(self.valor()?);
            self.pular_espacos_e_linhas();
            match self.olhar() {
                Some(',') => {
                    self.avancar();
                }
                Some(']') => {
                    self.avancar();
                    return Ok(Toml::Lista(v));
                }
                Some(c) => {
                    return Err(
                        self.erro(format!("esperava `,` ou `]` na lista, mas encontrei `{c}`"))
                    )
                }
                None => return Err(self.erro("a lista não foi fechada com `]`")),
            }
        }
    }

    fn tabela_em_linha(&mut self) -> Result<Toml, ErroToml> {
        self.esperar('{')?;
        let mut t: Vec<(String, Toml)> = Vec::new();
        self.pular_espacos();
        if self.olhar() == Some('}') {
            self.avancar();
            return Ok(Toml::Tabela(t));
        }
        loop {
            self.pular_espacos();
            let chave = self.chave_com_pontos()?;
            self.pular_espacos();
            self.esperar('=')?;
            self.pular_espacos();
            let linha = self.linha;
            let valor = self.valor()?;
            let destino = navegar(&mut t, &chave[..chave.len() - 1], linha)?;
            let nome = chave.last().unwrap().clone();
            if destino.iter().any(|(k, _)| *k == nome) {
                return Err(self.erro(format!("a chave `{}` aparece duas vezes", chave.join("."))));
            }
            destino.push((nome, valor));
            self.pular_espacos();
            match self.olhar() {
                Some(',') => {
                    self.avancar();
                }
                Some('}') => {
                    self.avancar();
                    return Ok(Toml::Tabela(t));
                }
                Some(c) => {
                    return Err(self.erro(format!(
                        "esperava `,` ou `}}` na tabela, mas encontrei `{c}`"
                    )))
                }
                None => return Err(self.erro("a tabela não foi fechada com `}`")),
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn valores_simples() {
        let t = ler(
            "# comentário\ntitulo = \"Soma\" # no fim\nn = 1_000\nneg = -5\nr = 2.5e3\nsim = true\nnao = false\nhex = 0xff\n",
        )
        .unwrap();
        assert_eq!(t.obter("titulo").unwrap().texto(), Some("Soma"));
        assert_eq!(t.obter("n").unwrap().inteiro(), Some(1000));
        assert_eq!(t.obter("neg").unwrap().inteiro(), Some(-5));
        assert_eq!(t.obter("r").unwrap().real(), Some(2500.0));
        assert_eq!(t.obter("sim").unwrap().logico(), Some(true));
        assert_eq!(t.obter("nao").unwrap().logico(), Some(false));
        assert_eq!(t.obter("hex").unwrap().inteiro(), Some(255));
    }

    #[test]
    fn textos() {
        let t = ler(
            "a = \"linha\\ncom \\\"aspas\\\" \\u00e9\"\nb = 'C:\\pasta'\nc = \"\"\"\nprimeira\nsegunda\n\"\"\"\nd = '''\n  cru \\n\n'''\ne = \"\"\"um \\\n    dois\"\"\"\n",
        )
        .unwrap();
        assert_eq!(
            t.obter("a").unwrap().texto(),
            Some("linha\ncom \"aspas\" é")
        );
        assert_eq!(t.obter("b").unwrap().texto(), Some("C:\\pasta"));
        assert_eq!(t.obter("c").unwrap().texto(), Some("primeira\nsegunda\n"));
        assert_eq!(t.obter("d").unwrap().texto(), Some("  cru \\n\n"));
        assert_eq!(t.obter("e").unwrap().texto(), Some("um dois"));
    }

    #[test]
    fn listas_e_tabelas() {
        let t = ler(
            "l = [1, 2,\n  3, # comentário\n]\nvazia = []\nm = [[1], [\"a\"]]\nem_linha = { x = 1, y.z = \"w\" }\n\n[tabela]\nchave = 1\n[tabela.sub]\nk = 'v'\n\n[outra]\na.b = 2\n",
        )
        .unwrap();
        assert_eq!(t.obter("l").unwrap().lista().unwrap().len(), 3);
        assert_eq!(t.obter("vazia").unwrap().lista().unwrap().len(), 0);
        assert_eq!(
            t.obter("m").unwrap().lista().unwrap()[1].lista().unwrap()[0].texto(),
            Some("a")
        );
        let el = t.obter("em_linha").unwrap();
        assert_eq!(
            el.obter("y").unwrap().obter("z").unwrap().texto(),
            Some("w")
        );
        let tb = t.obter("tabela").unwrap();
        assert_eq!(tb.obter("chave").unwrap().inteiro(), Some(1));
        assert_eq!(
            tb.obter("sub").unwrap().obter("k").unwrap().texto(),
            Some("v")
        );
        assert_eq!(
            t.obter("outra")
                .unwrap()
                .obter("a")
                .unwrap()
                .obter("b")
                .unwrap()
                .inteiro(),
            Some(2)
        );
    }

    #[test]
    fn vetor_de_tabelas() {
        let t = ler(
            "titulo = \"x\"\n[[teste]]\nnome = \"a\"\nentrada = \"2\\n3\\n\"\n\n[[teste]]\nnome = \"b\"\npeso = 2\n[teste.extra]\nk = 1\n",
        )
        .unwrap();
        let v = t.obter("teste").unwrap().lista().unwrap();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].obter("entrada").unwrap().texto(), Some("2\n3\n"));
        assert_eq!(v[1].obter("peso").unwrap().inteiro(), Some(2));
        assert_eq!(
            v[1].obter("extra").unwrap().obter("k").unwrap().inteiro(),
            Some(1)
        );
    }

    #[test]
    fn erros_com_linha() {
        let e = ler("a = 1\nb = \"aberto\n").unwrap_err();
        assert_eq!(e.linha, 2);
        let e = ler("a = 1\na = 2\n").unwrap_err();
        assert_eq!(e.linha, 2);
        assert!(e.mensagem.contains("duas vezes"));
        let e = ler("a = 1 b = 2\n").unwrap_err();
        assert_eq!(e.linha, 1);
        assert!(ler("x = sim\n").is_err());
        assert!(ler("x = 012\n").is_err());
        assert!(ler("[t]\n[t]\n").is_err());
        assert!(ler("l = [1, 2\n").is_err());
        assert!(ler("x = \"\"\"sem fim\n").is_err());
    }

    #[test]
    fn crlf_e_reais_especiais() {
        let t = ler("a = 1\r\nb = \"\"\"\r\nx\r\n\"\"\"\r\nc = -inf\r\nd = +1.5\r\n").unwrap();
        assert_eq!(t.obter("a").unwrap().inteiro(), Some(1));
        assert_eq!(t.obter("b").unwrap().texto(), Some("x\n"));
        assert_eq!(t.obter("c").unwrap().real(), Some(f64::NEG_INFINITY));
        assert_eq!(t.obter("d").unwrap().real(), Some(1.5));
    }
}
