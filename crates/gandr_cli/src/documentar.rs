//! `gandr documentar`: páginas de referência a partir dos comentários de
//! documentação (`///` e `/** */`).
//!
//! Cada arquivo vira uma página com as funções, classes, interfaces,
//! registros e enumerações dele, na ordem do código, com a assinatura, o texto
//! do comentário, os parâmetros (`@parametro`), o retorno (`@retorna`), os
//! erros (`@lança`), a complexidade (`@complexidade`), os exemplos
//! (`@exemplo`, com a saída das linhas `=>`) e as referências (`@veja`).
//! Membros privados ficam de fora, a não ser que se peça `--privados`.

use gandr_diagnosticos::Diagnostico;
use gandr_sintaxe::ast::{
    documentacao_em, Classe, Documentacao, Funcao, InstrK, Membro, MembroK, TipoMetodo,
    Visibilidade,
};
use gandr_sintaxe::lexer::tokenizar;
use gandr_sintaxe::token::Tk;
use std::collections::BTreeMap;
use std::fmt::Write;

/// O texto de um comentário de documentação, separado pelas marcas.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Doc {
    /// Parágrafos e listas antes da primeira marca.
    pub texto: String,
    pub parametros: Vec<(String, String)>,
    pub retorna: Option<String>,
    pub lanca: Vec<(String, String)>,
    pub obsoleto: Option<String>,
    pub veja: Vec<String>,
    pub complexidade: Option<String>,
    /// Código de cada `@exemplo` e a saída esperada (linhas `=>`).
    pub exemplos: Vec<(String, Option<String>)>,
}

/// Uma declaração documentada (ou um membro dela).
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// `função`, `classe`, `método`, `campo`, `construtor`...
    pub tipo: String,
    pub nome: String,
    /// Âncora na página (`Pilha.empilhar`).
    pub ancora: String,
    pub assinatura: String,
    /// `estático`, `protegido`, `abstrato`, `privado`.
    pub notas: Vec<&'static str>,
    pub doc: Option<Doc>,
    pub linha: usize,
    pub membros: Vec<Item>,
}

/// A página de um arquivo.
#[derive(Debug, Clone, PartialEq)]
pub struct Pagina {
    /// Caminho do arquivo, relativo à pasta pedida (`estruturas/pilha.gandr`).
    pub arquivo: String,
    pub itens: Vec<Item>,
}

const MARCAS: [&str; 7] = [
    "@parametro",
    "@retorna",
    "@exemplo",
    "@lança",
    "@obsoleto",
    "@veja",
    "@complexidade",
];

fn marca(l: &str) -> Option<(&'static str, &str)> {
    let l = l.trim();
    MARCAS.iter().find_map(|m| {
        let r = l.strip_prefix(m)?;
        (r.is_empty() || r.starts_with(char::is_whitespace)).then(|| (*m, r.trim()))
    })
}

fn primeira_palavra(r: &str) -> (String, String) {
    let r = r.trim();
    match r.split_once(char::is_whitespace) {
        Some((a, b)) => (a.to_string(), b.trim().to_string()),
        None => (r.to_string(), String::new()),
    }
}

fn juntar(a: &mut String, l: &str) {
    let l = l.trim();
    if l.is_empty() {
        return;
    }
    if !a.is_empty() {
        a.push(' ');
    }
    a.push_str(l);
}

/// Separa o texto de um comentário de documentação pelas marcas.
pub fn ler_doc(texto: &str) -> Doc {
    let mut d = Doc::default();
    let mut atual: Option<&'static str> = None;
    let mut corpo: Vec<&str> = Vec::new();
    let mut codigo: Vec<&str> = Vec::new();
    let mut saida: Vec<&str> = Vec::new();
    let fechar_exemplo = |d: &mut Doc, codigo: &mut Vec<&str>, saida: &mut Vec<&str>| {
        while codigo.last().is_some_and(|l| l.trim().is_empty()) {
            codigo.pop();
        }
        while codigo.first().is_some_and(|l| l.trim().is_empty()) {
            codigo.remove(0);
        }
        let recuo = codigo
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.len() - l.trim_start().len())
            .min()
            .unwrap_or(0);
        let c: Vec<&str> = codigo
            .iter()
            .map(|l| l.get(recuo..).unwrap_or(""))
            .collect();
        d.exemplos
            .push((c.join("\n"), (!saida.is_empty()).then(|| saida.join("\n"))));
        codigo.clear();
        saida.clear();
    };
    for l in texto.lines() {
        if let Some((m, resto)) = marca(l) {
            if atual == Some("@exemplo") {
                fechar_exemplo(&mut d, &mut codigo, &mut saida);
            }
            atual = Some(m);
            match m {
                "@parametro" => d.parametros.push(primeira_palavra(resto)),
                "@lança" => d.lanca.push(primeira_palavra(resto)),
                "@retorna" => d.retorna = Some(resto.to_string()),
                "@obsoleto" => d.obsoleto = Some(resto.to_string()),
                "@complexidade" => d.complexidade = Some(resto.to_string()),
                "@veja" => d.veja.extend(
                    resto
                        .split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string),
                ),
                _ => {}
            }
            continue;
        }
        match atual {
            None => corpo.push(l),
            Some("@exemplo") => {
                let t = l.trim();
                if let Some(r) = t.strip_prefix("=>") {
                    saida.push(r.strip_prefix(' ').unwrap_or(r));
                } else if !t.starts_with("```") {
                    codigo.push(l);
                }
            }
            Some("@parametro") => {
                if let Some(p) = d.parametros.last_mut() {
                    juntar(&mut p.1, l);
                }
            }
            Some("@lança") => {
                if let Some(p) = d.lanca.last_mut() {
                    juntar(&mut p.1, l);
                }
            }
            Some("@retorna") => juntar(d.retorna.get_or_insert_with(String::new), l),
            Some("@obsoleto") => juntar(d.obsoleto.get_or_insert_with(String::new), l),
            Some("@complexidade") => juntar(d.complexidade.get_or_insert_with(String::new), l),
            Some(_) => {}
        }
    }
    if atual == Some("@exemplo") {
        fechar_exemplo(&mut d, &mut codigo, &mut saida);
    }
    d.texto = corpo.join("\n").trim().to_string();
    d
}

/// Texto da declaração até o corpo, numa linha só.
fn assinatura(fonte: &str, inicio: u32, campo: bool) -> String {
    let resto = fonte.get(inicio as usize..).unwrap_or("");
    // Decoradores (`@teste`) ficam de fora.
    let mut resto = resto.trim_start();
    while resto.starts_with('@') {
        resto = resto
            .split_once('\n')
            .map(|(_, r)| r)
            .unwrap_or("")
            .trim_start();
    }
    let b = resto.as_bytes();
    let mut prof = 0i32;
    let mut fim = resto.len();
    let mut i = 0;
    let mut aspas = false;
    while i < b.len() {
        let c = b[i];
        if aspas {
            if c == b'\\' {
                i += 1;
            } else if c == b'"' {
                aspas = false;
            }
            i += 1;
            continue;
        }
        match c {
            b'"' => aspas = true,
            b'(' | b'[' => prof += 1,
            b')' | b']' => prof -= 1,
            b'{' if prof == 0 => {
                if campo {
                    // Acessores: `{ obter; definir; }` fazem parte da assinatura.
                    fim = resto[i..].find('}').map(|j| i + j + 1).unwrap_or(i);
                } else {
                    fim = i;
                }
                break;
            }
            b';' if prof == 0 => {
                fim = i;
                break;
            }
            b'=' if prof == 0 && campo && !matches!(b.get(i + 1), Some(b'=') | Some(b'>')) => {
                fim = i;
                break;
            }
            _ => {}
        }
        i += 1;
    }
    resto[..fim]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn linha_de(fonte: &str, pos: u32) -> usize {
    fonte
        .get(..(pos as usize).min(fonte.len()))
        .map(|t| t.matches('\n').count() + 1)
        .unwrap_or(1)
}

struct Leitor<'a> {
    fonte: &'a str,
    docs: &'a [Documentacao],
    privados: bool,
}

impl Leitor<'_> {
    fn doc(&self, pos: u32) -> Option<Doc> {
        documentacao_em(self.docs, pos).map(ler_doc)
    }

    fn funcao(&self, f: &Funcao, inicio: u32) -> Option<Item> {
        let nome = f.nome.as_ref()?.nome.clone();
        Some(Item {
            tipo: "função".into(),
            ancora: nome.clone(),
            nome,
            assinatura: assinatura(self.fonte, inicio, false),
            notas: Vec::new(),
            doc: self.doc(inicio),
            linha: linha_de(self.fonte, inicio),
            membros: Vec::new(),
        })
    }

    fn membro(&self, classe: &str, m: &Membro) -> Option<Item> {
        if m.visibilidade == Visibilidade::Privado && !self.privados {
            return None;
        }
        let (tipo, campo) = match &m.k {
            MembroK::Campo { .. } if m.acessores.is_some() => ("propriedade", true),
            MembroK::Campo {
                constante: true, ..
            } => ("constante", true),
            MembroK::Campo { .. } => ("campo", true),
            MembroK::Metodo { tipo, .. } => (
                match tipo {
                    TipoMetodo::Construtor => "construtor",
                    TipoMetodo::Obter | TipoMetodo::Definir => "propriedade",
                    TipoMetodo::Operador => "operador",
                    TipoMetodo::Normal => "método",
                },
                false,
            ),
        };
        let nome = m.nome().to_string();
        let mut notas = Vec::new();
        match m.visibilidade {
            Visibilidade::Privado => notas.push("privado"),
            Visibilidade::Protegido => notas.push("protegido"),
            Visibilidade::Publico => {}
        }
        if m.estatico {
            notas.push("estático");
        }
        if m.abstrato {
            notas.push("abstrato");
        }
        Some(Item {
            tipo: tipo.into(),
            ancora: format!("{classe}.{nome}"),
            nome,
            assinatura: assinatura(self.fonte, m.span.inicio, campo),
            notas,
            doc: self.doc(m.span.inicio),
            linha: linha_de(self.fonte, m.span.inicio),
            membros: Vec::new(),
        })
    }

    fn classe(&self, c: &Classe, inicio: u32) -> Option<Item> {
        if c.visibilidade == Visibilidade::Privado && !self.privados {
            return None;
        }
        let nome = c.nome.nome.clone();
        let mut membros: Vec<Item> = c
            .variantes
            .iter()
            .map(|v| Item {
                tipo: "variante".into(),
                ancora: format!("{nome}.{}", v.nome.nome),
                nome: v.nome.nome.clone(),
                assinatura: assinatura(self.fonte, v.nome.span.inicio, true)
                    .trim_end_matches(',')
                    .to_string(),
                notas: Vec::new(),
                doc: self.doc(v.nome.span.inicio),
                linha: linha_de(self.fonte, v.nome.span.inicio),
                membros: Vec::new(),
            })
            .collect();
        membros.extend(c.membros.iter().filter_map(|m| self.membro(&nome, m)));
        let mut notas = Vec::new();
        if c.visibilidade == Visibilidade::Privado {
            notas.push("privado");
        }
        Some(Item {
            tipo: c.tipo.nome().to_string(),
            ancora: nome.clone(),
            nome,
            assinatura: assinatura(self.fonte, inicio, false),
            notas,
            doc: self.doc(inicio),
            linha: linha_de(self.fonte, inicio),
            membros,
        })
    }
}

/// Lê um arquivo e monta a página dele. Devolve os erros de sintaxe, se houver.
pub fn pagina(arquivo: &str, fonte: &str, privados: bool) -> Result<Pagina, Vec<Diagnostico>> {
    let r = gandr_sintaxe::analisar(fonte);
    let erros: Vec<Diagnostico> = r.diagnosticos.into_iter().filter(|d| d.eh_erro()).collect();
    if !erros.is_empty() {
        return Err(erros);
    }
    let leitor = Leitor {
        fonte,
        docs: &r.programa.documentacao,
        privados,
    };
    let mut itens = Vec::new();
    for instr in &r.programa.instrucoes {
        let inicio = instr.span.inicio;
        let mut k = &instr.tipo;
        if let InstrK::Exportar(i) = k {
            k = &i.tipo;
        }
        let item = match k {
            InstrK::Funcao(f) => leitor.funcao(f, inicio),
            InstrK::Classe(c) => leitor.classe(c, c.span.inicio.max(inicio)),
            InstrK::Var {
                alvo, constante, ..
            } => {
                let doc = leitor.doc(inicio);
                match (alvo, doc) {
                    (gandr_sintaxe::ast::Alvo::Nome(d), Some(doc)) => Some(Item {
                        tipo: if *constante { "constante" } else { "variável" }.into(),
                        nome: d.nome.clone(),
                        ancora: d.nome.clone(),
                        assinatura: assinatura(fonte, inicio, true),
                        notas: Vec::new(),
                        doc: Some(doc),
                        linha: linha_de(fonte, inicio),
                        membros: Vec::new(),
                    }),
                    _ => None,
                }
            }
            _ => None,
        };
        itens.extend(item);
    }
    Ok(Pagina {
        arquivo: arquivo.to_string(),
        itens,
    })
}

/// Onde cada nome documentado está: nome (e `Classe.membro`) para página e âncora.
fn indice(paginas: &[Pagina]) -> BTreeMap<String, (String, String)> {
    let mut m = BTreeMap::new();
    for p in paginas {
        for i in &p.itens {
            m.entry(i.nome.clone())
                .or_insert((p.arquivo.clone(), i.ancora.clone()));
            for s in &i.membros {
                m.entry(s.ancora.clone())
                    .or_insert((p.arquivo.clone(), s.ancora.clone()));
            }
        }
    }
    m
}

/// Formato das páginas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    Html,
    Markdown,
}

impl Formato {
    pub fn extensao(self) -> &'static str {
        match self {
            Formato::Html => "html",
            Formato::Markdown => "md",
        }
    }
}

/// Caminho da página de um arquivo (`estruturas/pilha.gandr` dá `estruturas/pilha.html`).
pub fn destino(arquivo: &str, f: Formato) -> String {
    let base = arquivo.strip_suffix(".gandr").unwrap_or(arquivo);
    format!("{base}.{}", f.extensao())
}

/// Caminho relativo de `de` (uma página) para `para`.
fn relativo(de: &str, para: &str) -> String {
    let subir = de.matches('/').count();
    format!("{}{para}", "../".repeat(subir))
}

/// Todos os arquivos gerados: (caminho, conteúdo). O índice vem primeiro.
pub fn gerar(paginas: &[Pagina], f: Formato, titulo: &str) -> Vec<(String, String)> {
    let idx = indice(paginas);
    let mut saida = Vec::new();
    let nome_indice = format!("index.{}", f.extensao());
    saida.push((
        nome_indice.clone(),
        match f {
            Formato::Html => html::indice(paginas, titulo),
            Formato::Markdown => markdown::indice(paginas, titulo),
        },
    ));
    for p in paginas {
        let destino = destino(&p.arquivo, f);
        let link = |nome: &str| -> Option<String> {
            let (arq, ancora) = idx.get(nome)?;
            let alvo = if *arq == p.arquivo {
                String::new()
            } else {
                relativo(&destino, &crate::documentar::destino(arq, f))
            };
            Some(format!("{alvo}#{ancora}"))
        };
        let conteudo = match f {
            Formato::Html => html::pagina(p, titulo, &relativo(&destino, &nome_indice), &link),
            Formato::Markdown => markdown::pagina(p, &relativo(&destino, &nome_indice), &link),
        };
        saida.push((destino, conteudo));
    }
    saida
}

fn contar(paginas: &[Pagina]) -> usize {
    paginas.iter().map(|p| p.itens.len()).sum()
}

mod markdown {
    use super::*;

    fn doc(s: &mut String, d: &Doc, link: &dyn Fn(&str) -> Option<String>) {
        if let Some(o) = &d.obsoleto {
            let _ = writeln!(s, "**Obsoleto.** {o}\n");
        }
        if !d.texto.is_empty() {
            let _ = writeln!(s, "{}\n", d.texto);
        }
        if !d.parametros.is_empty() {
            s.push_str("| Parâmetro | Descrição |\n| --- | --- |\n");
            for (n, t) in &d.parametros {
                let _ = writeln!(s, "| `{n}` | {} |", t.replace('|', "\\|"));
            }
            s.push('\n');
        }
        if let Some(r) = &d.retorna {
            let _ = writeln!(s, "**Retorna:** {r}\n");
        }
        for (t, texto) in &d.lanca {
            let _ = writeln!(s, "**Lança** `{t}`: {texto}\n");
        }
        if let Some(c) = &d.complexidade {
            let _ = writeln!(s, "**Complexidade:** {c}\n");
        }
        for (codigo, esperado) in &d.exemplos {
            let _ = writeln!(s, "**Exemplo**\n\n```gandr\n{codigo}\n```\n");
            if let Some(e) = esperado {
                let _ = writeln!(s, "```text\n{e}\n```\n");
            }
        }
        if !d.veja.is_empty() {
            let v: Vec<String> = d
                .veja
                .iter()
                .map(|n| match link(n) {
                    Some(l) => format!("[`{n}`]({l})"),
                    None => format!("`{n}`"),
                })
                .collect();
            let _ = writeln!(s, "**Veja também:** {}\n", v.join(", "));
        }
    }

    fn item(s: &mut String, i: &Item, nivel: usize, link: &dyn Fn(&str) -> Option<String>) {
        let notas = if i.notas.is_empty() {
            String::new()
        } else {
            format!(", {}", i.notas.join(", "))
        };
        let _ = writeln!(
            s,
            "{} <a id=\"{}\"></a>{}\n\n{}{notas}, linha {}\n\n```gandr\n{}\n```\n",
            "#".repeat(nivel),
            i.ancora,
            i.nome,
            i.tipo,
            i.linha,
            i.assinatura
        );
        if let Some(d) = &i.doc {
            doc(s, d, link);
        }
        for m in &i.membros {
            item(s, m, nivel + 1, link);
        }
    }

    pub fn pagina(p: &Pagina, indice: &str, link: &dyn Fn(&str) -> Option<String>) -> String {
        let mut s = format!("[Índice]({indice})\n\n# {}\n\n", p.arquivo);
        if p.itens.is_empty() {
            s.push_str("Nenhuma declaração pública neste arquivo.\n");
        }
        for i in &p.itens {
            item(&mut s, i, 2, link);
        }
        s
    }

    pub fn indice(paginas: &[Pagina], titulo: &str) -> String {
        let mut s = format!(
            "# {titulo}\n\n{} arquivos, {} declarações.\n\n",
            paginas.len(),
            contar(paginas)
        );
        for p in paginas {
            let destino = destino(&p.arquivo, Formato::Markdown);
            let _ = writeln!(s, "## [{}]({destino})\n", p.arquivo);
            for i in &p.itens {
                let resumo = i
                    .doc
                    .as_ref()
                    .and_then(|d| d.texto.lines().next())
                    .unwrap_or("");
                let _ = writeln!(
                    s,
                    "- [`{}`]({destino}#{}) {}{}",
                    i.nome,
                    i.ancora,
                    i.tipo,
                    if resumo.is_empty() {
                        String::new()
                    } else {
                        format!(": {resumo}")
                    }
                );
            }
            s.push('\n');
        }
        s
    }
}

mod html {
    use super::*;

    pub fn escapar(t: &str) -> String {
        let mut s = String::with_capacity(t.len());
        for c in t.chars() {
            match c {
                '&' => s.push_str("&amp;"),
                '<' => s.push_str("&lt;"),
                '>' => s.push_str("&gt;"),
                '"' => s.push_str("&quot;"),
                _ => s.push(c),
            }
        }
        s
    }

    /// Texto com `código` entre crases.
    fn em_linha(t: &str) -> String {
        let mut s = String::new();
        for (i, parte) in t.split('`').enumerate() {
            if i % 2 == 1 {
                let _ = write!(s, "<code>{}</code>", escapar(parte));
            } else {
                s.push_str(&escapar(parte));
            }
        }
        s
    }

    /// Parágrafos (separados por linha em branco) e listas (`- item`).
    fn blocos(t: &str) -> String {
        let mut s = String::new();
        for bloco in t.split("\n\n") {
            let linhas: Vec<&str> = bloco
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect();
            if linhas.is_empty() {
                continue;
            }
            if linhas.iter().all(|l| l.starts_with("- ")) {
                s.push_str("<ul>");
                for l in linhas {
                    let _ = write!(s, "<li>{}</li>", em_linha(&l[2..]));
                }
                s.push_str("</ul>\n");
            } else {
                let _ = writeln!(s, "<p>{}</p>", em_linha(&linhas.join(" ")));
            }
        }
        s
    }

    /// Código com as cores do editor.
    pub fn realcar(codigo: &str) -> String {
        let (tokens, _) = tokenizar(codigo, 0);
        let mut s = String::new();
        let mut pos = 0usize;
        let mut anterior_ponto = false;
        for t in &tokens {
            let (a, b) = (t.span.inicio as usize, t.span.fim as usize);
            if a < pos || b > codigo.len() || a > b {
                continue;
            }
            let entre = &codigo[pos..a];
            if entre.trim_start().starts_with("//") || entre.contains("/*") {
                let _ = write!(s, "<span class=\"c\">{}</span>", escapar(entre));
            } else {
                s.push_str(&escapar(entre));
            }
            let texto = &codigo[a..b];
            let classe = match &t.tk {
                Tk::Texto(_) | Tk::TextoInterpolado(_) => Some("t"),
                Tk::Inteiro(_) | Tk::Real(_) => Some("n"),
                Tk::Nome(n) if n.chars().next().is_some_and(char::is_uppercase) => Some("y"),
                Tk::Nome(_) if !anterior_ponto && codigo[b..].trim_start().starts_with('(') => {
                    Some("f")
                }
                Tk::Nome(_) => None,
                k if k.eh_palavra_reservada() => Some("k"),
                _ => None,
            };
            anterior_ponto = texto == ".";
            match classe {
                Some(c) => {
                    let _ = write!(s, "<span class=\"{c}\">{}</span>", escapar(texto));
                }
                None => s.push_str(&escapar(texto)),
            }
            pos = b;
        }
        let resto = &codigo[pos.min(codigo.len())..];
        if resto.trim_start().starts_with("//") {
            let _ = write!(s, "<span class=\"c\">{}</span>", escapar(resto));
        } else {
            s.push_str(&escapar(resto));
        }
        s
    }

    const ESTILO: &str = r#"
:root{--fundo:#fbfaf8;--tinta:#161614;--fraco:#6b6a66;--linha:#e6e3dd;--ponto:#1f9e66;--codigo:#f3f1ec;
--k:#8a3ffc;--t:#a0522d;--n:#0b6bcb;--y:#1f7a52;--f:#3d4ed8;--c:#8c8a84}
@media (prefers-color-scheme:dark){:root{--fundo:#151513;--tinta:#f4f2ee;--fraco:#a3a19b;--linha:#2c2b28;
--ponto:#34c27f;--codigo:#1e1d1b;--k:#c4a5ff;--t:#e8a37c;--n:#7cb7ff;--y:#5fd39b;--f:#9aa6ff;--c:#77756f}}
*{box-sizing:border-box}
body{margin:0;background:var(--fundo);color:var(--tinta);font:16px/1.6 Onest,ui-sans-serif,system-ui,sans-serif}
a{color:inherit;text-decoration-color:var(--ponto);text-underline-offset:3px}
header{display:flex;align-items:baseline;gap:24px;padding:18px 32px;border-bottom:1px solid var(--linha)}
.marca{font-weight:700;font-size:20px;text-decoration:none;letter-spacing:-.02em}.marca b{color:var(--ponto)}
header nav{color:var(--fraco);font-size:14px}
.corpo{display:grid;grid-template-columns:240px minmax(0,1fr);max-width:1180px;margin:0 auto}
aside{position:sticky;top:0;align-self:start;max-height:100vh;overflow:auto;padding:28px 20px 28px 32px;font-size:14px}
aside ul{list-style:none;margin:0;padding:0}aside li{margin:2px 0}aside li li{padding-left:14px;color:var(--fraco)}
aside a{text-decoration:none}aside a:hover{text-decoration:underline}
main{padding:28px 32px 80px;min-width:0}
h1{font-size:30px;letter-spacing:-.02em;margin:8px 0 4px}h2{font-size:22px;margin:48px 0 2px}h3{font-size:17px;margin:32px 0 2px}
.tipo{color:var(--fraco);font-size:14px;margin:0 0 10px}
pre,code{font-family:"JetBrains Mono",ui-monospace,SFMono-Regular,Menlo,monospace;font-size:14px}
code{background:var(--codigo);padding:1px 5px;border-radius:4px}
pre{background:var(--codigo);padding:14px 16px;border-radius:10px;overflow:auto;line-height:1.5}
pre.assinatura{border-radius:4px}
.k{color:var(--k)}.t{color:var(--t)}.n{color:var(--n)}.y{color:var(--y)}.f{color:var(--f)}.c{color:var(--c);font-style:italic}
table{border-collapse:collapse;margin:8px 0 16px}td,th{text-align:left;padding:6px 16px 6px 0;border-bottom:1px solid var(--linha);vertical-align:top}
th{font-weight:600;font-size:14px;color:var(--fraco)}
.rotulo{font-weight:600}
.saida{color:var(--fraco)}
.membros{border-top:1px solid var(--linha);margin-top:24px}
input{width:100%;max-width:420px;font:inherit;padding:9px 12px;border:1px solid var(--linha);border-radius:8px;background:transparent;color:inherit;margin:16px 0}
.lista{list-style:none;padding:0}.lista li{padding:6px 0;border-bottom:1px solid var(--linha)}
.lista .tipo{display:inline;margin-left:8px}
@media (max-width:820px){.corpo{grid-template-columns:1fr}aside{position:static;max-height:none;padding:16px 20px 0}main{padding:16px 20px 60px}}
"#;

    fn moldura(titulo: &str, cabecalho: &str, lado: &str, conteudo: &str) -> String {
        format!(
            "<!DOCTYPE html>\n<html lang=\"pt-BR\">\n<head>\n<meta charset=\"utf-8\">\n\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
<meta name=\"generator\" content=\"gandr documentar\">\n<title>{}</title>\n<style>{ESTILO}</style>\n</head>\n<body>\n\
<header>{cabecalho}</header>\n<div class=\"corpo\">\n<aside>{lado}</aside>\n<main>\n{conteudo}</main>\n</div>\n</body>\n</html>\n",
            escapar(titulo)
        )
    }

    fn doc(s: &mut String, d: &Doc, link: &dyn Fn(&str) -> Option<String>) {
        if let Some(o) = &d.obsoleto {
            let _ = writeln!(
                s,
                "<p><span class=\"rotulo\">Obsoleto.</span> {}</p>",
                em_linha(o)
            );
        }
        s.push_str(&blocos(&d.texto));
        if !d.parametros.is_empty() {
            s.push_str("<table><tr><th>Parâmetro</th><th>Descrição</th></tr>\n");
            for (n, t) in &d.parametros {
                let _ = writeln!(
                    s,
                    "<tr><td><code>{}</code></td><td>{}</td></tr>",
                    escapar(n),
                    em_linha(t)
                );
            }
            s.push_str("</table>\n");
        }
        if let Some(r) = &d.retorna {
            let _ = writeln!(
                s,
                "<p><span class=\"rotulo\">Retorna</span> {}</p>",
                em_linha(r)
            );
        }
        for (t, texto) in &d.lanca {
            let tipo = match link(t) {
                Some(l) => format!(
                    "<a href=\"{}\"><code>{}</code></a>",
                    escapar(&l),
                    escapar(t)
                ),
                None => format!("<code>{}</code>", escapar(t)),
            };
            let _ = writeln!(
                s,
                "<p><span class=\"rotulo\">Lança</span> {tipo} {}</p>",
                em_linha(texto)
            );
        }
        if let Some(c) = &d.complexidade {
            let _ = writeln!(
                s,
                "<p><span class=\"rotulo\">Complexidade</span> {}</p>",
                em_linha(c)
            );
        }
        for (codigo, esperado) in &d.exemplos {
            let _ = writeln!(
                s,
                "<p class=\"rotulo\">Exemplo</p>\n<pre>{}</pre>",
                realcar(codigo)
            );
            if let Some(e) = esperado {
                let _ = writeln!(s, "<pre class=\"saida\">{}</pre>", escapar(e));
            }
        }
        if !d.veja.is_empty() {
            let v: Vec<String> = d
                .veja
                .iter()
                .map(|n| match link(n) {
                    Some(l) => format!(
                        "<a href=\"{}\"><code>{}</code></a>",
                        escapar(&l),
                        escapar(n)
                    ),
                    None => format!("<code>{}</code>", escapar(n)),
                })
                .collect();
            let _ = writeln!(
                s,
                "<p><span class=\"rotulo\">Veja também</span> {}</p>",
                v.join(", ")
            );
        }
    }

    fn item(s: &mut String, i: &Item, nivel: u8, link: &dyn Fn(&str) -> Option<String>) {
        let mut tipo = i.tipo.clone();
        for n in &i.notas {
            tipo.push_str(", ");
            tipo.push_str(n);
        }
        let _ = writeln!(
            s,
            "<section id=\"{}\">\n<h{nivel}>{}</h{nivel}>\n<p class=\"tipo\">{}, linha {}</p>\n<pre class=\"assinatura\">{}</pre>",
            escapar(&i.ancora),
            escapar(&i.nome),
            escapar(&tipo),
            i.linha,
            realcar(&i.assinatura)
        );
        if let Some(d) = &i.doc {
            doc(s, d, link);
        }
        if !i.membros.is_empty() {
            s.push_str("<div class=\"membros\">\n");
            for m in &i.membros {
                item(s, m, nivel + 1, link);
            }
            s.push_str("</div>\n");
        }
        s.push_str("</section>\n");
    }

    fn cabecalho(titulo: &str, indice: &str) -> String {
        format!(
            "<a class=\"marca\" href=\"{}\">gandr<b>.</b></a><nav><a href=\"{}\">{}</a></nav>",
            escapar(indice),
            escapar(indice),
            escapar(titulo)
        )
    }

    pub fn pagina(
        p: &Pagina,
        titulo: &str,
        indice: &str,
        link: &dyn Fn(&str) -> Option<String>,
    ) -> String {
        let mut lado = format!("<p><a href=\"{}\">Índice</a></p><ul>", escapar(indice));
        for i in &p.itens {
            let _ = write!(
                lado,
                "<li><a href=\"#{}\">{}</a>",
                escapar(&i.ancora),
                escapar(&i.nome)
            );
            if !i.membros.is_empty() {
                lado.push_str("<ul>");
                for m in &i.membros {
                    let _ = write!(
                        lado,
                        "<li><a href=\"#{}\">{}</a></li>",
                        escapar(&m.ancora),
                        escapar(&m.nome)
                    );
                }
                lado.push_str("</ul>");
            }
            lado.push_str("</li>");
        }
        lado.push_str("</ul>");
        let mut s = format!("<h1>{}</h1>\n", escapar(&p.arquivo));
        let _ = writeln!(
            s,
            "<p class=\"tipo\">{} declarações</p>",
            p.itens.len() + p.itens.iter().map(|i| i.membros.len()).sum::<usize>()
        );
        if p.itens.is_empty() {
            s.push_str("<p>Nenhuma declaração pública neste arquivo.</p>\n");
        }
        for i in &p.itens {
            item(&mut s, i, 2, link);
        }
        moldura(
            &format!("{} | {titulo}", p.arquivo),
            &cabecalho(titulo, indice),
            &lado,
            &s,
        )
    }

    pub fn indice(paginas: &[Pagina], titulo: &str) -> String {
        let mut lado = String::from("<ul>");
        for p in paginas {
            let _ = write!(
                lado,
                "<li><a href=\"{}\">{}</a></li>",
                escapar(&destino(&p.arquivo, Formato::Html)),
                escapar(&p.arquivo)
            );
        }
        lado.push_str("</ul>");
        let mut s = format!(
            "<h1>{}</h1>\n<p class=\"tipo\">{} arquivos, {} declarações</p>\n\
<input id=\"busca\" type=\"search\" placeholder=\"Procurar por nome\" aria-label=\"Procurar por nome\">\n<ul class=\"lista\" id=\"lista\">\n",
            escapar(titulo),
            paginas.len(),
            contar(paginas)
        );
        let mut todos: Vec<(&Pagina, &Item)> = paginas
            .iter()
            .flat_map(|p| p.itens.iter().map(move |i| (p, i)))
            .collect();
        todos.sort_by_key(|a| a.1.nome.to_lowercase());
        for (p, i) in todos {
            let resumo = i
                .doc
                .as_ref()
                .map(|d| {
                    d.texto
                        .split("\n\n")
                        .next()
                        .unwrap_or("")
                        .replace('\n', " ")
                })
                .unwrap_or_default();
            let _ = writeln!(
                s,
                "<li data-nome=\"{}\"><a href=\"{}#{}\"><code>{}</code></a><span class=\"tipo\">{} em {}</span>{}</li>",
                escapar(&i.nome.to_lowercase()),
                escapar(&destino(&p.arquivo, Formato::Html)),
                escapar(&i.ancora),
                escapar(&i.nome),
                escapar(&i.tipo),
                escapar(&p.arquivo),
                if resumo.is_empty() {
                    String::new()
                } else {
                    format!("<br>{}", em_linha(&resumo))
                }
            );
        }
        s.push_str("</ul>\n<script>\nconst b=document.getElementById('busca');\nb.addEventListener('input',()=>{const q=b.value.trim().toLowerCase();\nfor(const li of document.querySelectorAll('#lista li'))li.hidden=q!==''&&!li.dataset.nome.includes(q);});\n</script>\n");
        moldura(titulo, &cabecalho(titulo, "index.html"), &lado, &s)
    }
}

pub use html::realcar;

#[cfg(test)]
mod testes {
    use super::*;

    const FONTE: &str = r#"/// Uma pilha de inteiros.
///
/// Guarda os itens na ordem em que chegam.
/// @veja Fila
classe Pilha {
    privado itens: inteiro[] = [];

    /// Quantos itens a pilha tem.
    tamanho: inteiro { obter; }

    /// Põe um item no topo.
    /// @parametro x o item
    /// @complexidade O(1)
    /// @exemplo
    /// var p = novo Pilha();
    /// p.empilhar(3);
    /// escreva(p.itens.tamanho());
    /// => 1
    empilhar(x: inteiro) {
        isto.itens.adicionar(x);
    }
}

/// Dobra um número.
/// @parametro n o número
/// @retorna o dobro de `n`
/// @lança ErroDeValor quando `n` é negativo
função dobro(n: inteiro): inteiro {
    retorna n * 2;
}

função semDoc() { }
"#;

    #[test]
    fn le_marcas_e_exemplos() {
        let p = pagina("pilha.gandr", FONTE, false).expect("sem erros");
        let nomes: Vec<&str> = p.itens.iter().map(|i| i.nome.as_str()).collect();
        assert_eq!(nomes, ["Pilha", "dobro", "semDoc"]);
        let pilha = &p.itens[0];
        assert_eq!(pilha.assinatura, "classe Pilha");
        assert_eq!(pilha.doc.as_ref().unwrap().veja, ["Fila"]);
        let membros: Vec<(&str, &str)> = pilha
            .membros
            .iter()
            .map(|m| (m.nome.as_str(), m.tipo.as_str()))
            .collect();
        assert_eq!(
            membros,
            [("tamanho", "propriedade"), ("empilhar", "método")]
        );
        assert_eq!(pilha.membros[0].assinatura, "tamanho: inteiro { obter; }");
        let emp = pilha.membros[1].doc.as_ref().unwrap();
        assert_eq!(emp.parametros, [("x".to_string(), "o item".to_string())]);
        assert_eq!(emp.complexidade.as_deref(), Some("O(1)"));
        assert_eq!(emp.exemplos[0].1.as_deref(), Some("1"));
        assert!(emp.exemplos[0].0.starts_with("var p = novo Pilha();"));
        let dobro = &p.itens[1];
        assert_eq!(dobro.assinatura, "função dobro(n: inteiro): inteiro");
        let d = dobro.doc.as_ref().unwrap();
        assert_eq!(d.retorna.as_deref(), Some("o dobro de `n`"));
        assert_eq!(d.lanca[0].0, "ErroDeValor");
        assert!(p.itens[2].doc.is_none());
    }

    #[test]
    fn privados_so_com_pedido() {
        let p = pagina("pilha.gandr", FONTE, true).unwrap();
        assert_eq!(p.itens[0].membros[0].nome, "itens");
        assert_eq!(p.itens[0].membros[0].notas, ["privado"]);
        assert_eq!(p.itens[0].membros[0].assinatura, "privado itens: inteiro[]");
    }

    #[test]
    fn html_e_markdown() {
        let p = pagina("estruturas/pilha.gandr", FONTE, false).unwrap();
        let outros = Pagina {
            arquivo: "fila.gandr".into(),
            itens: vec![Item {
                tipo: "classe".into(),
                nome: "Fila".into(),
                ancora: "Fila".into(),
                assinatura: "classe Fila".into(),
                notas: vec![],
                doc: None,
                linha: 1,
                membros: vec![],
            }],
        };
        let paginas = [outros, p];
        let html = gerar(&paginas, Formato::Html, "Documentação");
        assert_eq!(html[0].0, "index.html");
        assert_eq!(html[2].0, "estruturas/pilha.html");
        let pg = &html[2].1;
        assert!(pg.contains("<a href=\"../fila.html#Fila\"><code>Fila</code></a>"));
        assert!(pg.contains("<section id=\"Pilha.empilhar\">"));
        assert!(pg.contains("<span class=\"k\">função</span> <span class=\"f\">dobro</span>"));
        assert!(pg.contains("o dobro de <code>n</code>"));
        assert!(pg.contains("href=\"../index.html\""));
        assert!(!pg.contains('\u{2014}'));
        assert!(html[0].1.contains("data-nome=\"semdoc\""));
        let md = gerar(&paginas, Formato::Markdown, "Documentação");
        assert_eq!(md[2].0, "estruturas/pilha.md");
        assert!(md[2].1.contains("[`Fila`](../fila.md#Fila)"));
        assert!(md[2].1.contains("| `x` | o item |"));
    }

    #[test]
    fn realce_escapa_e_marca_comentario() {
        let r = realcar("se (a < 2) { escreva(\"<b>\"); } // fim");
        assert!(r.contains("<span class=\"k\">se</span>"));
        assert!(r.contains("&lt;"));
        assert!(r.contains("<span class=\"t\">&quot;&lt;b&gt;&quot;</span>"));
        assert!(r.contains("<span class=\"c\"> // fim</span>"));
    }
}
