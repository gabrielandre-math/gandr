//! O que deixa o autocompletar no nível de uma IDE profissional: a ordem
//! pelo tipo esperado e pela proximidade, a importação automática de nomes
//! de outros arquivos e da biblioteca padrão, o código gerado (sobrescrever,
//! implementar, construtor e argumentos nomeados) e os modelos pós-fixos
//! (`x.se`, `x.para`, `x.var`, `x.nulo`).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use gandr_diagnosticos::sem_acentos;
use gandr_semantica::nativas::MODULOS_PADRAO;
use gandr_semantica::{Tipo, NATIVAS};
use gandr_sintaxe::ast::{TipoClasse, Visibilidade};

use super::indice::{classe_por_nome, modulo_padrao, Especie};
use super::recursos::{
    arquivos_vizinhos, assinatura, eh_letra, inicio_da_palavra, item, numa_linha, pilha_aberta,
};
use super::{Documento, Estado, Idioma, Servidor};
use crate::json::Json;

// ----- ordem -----------------------------------------------------------------------------

/// Categorias da ordem, da mais provável para a menos provável.
pub const TIPO_EXATO: u8 = 0;
pub const TIPO_COMPATIVEL: u8 = 1;
pub const ARGUMENTO: u8 = 1;
pub const LOCAL: u8 = 2;
pub const DO_ARQUIVO: u8 = 3;
pub const BIBLIOTECA: u8 = 4;
pub const QUALIFICADO: u8 = 5;
pub const PALAVRA: u8 = 6;
pub const IMPORTAR: u8 = 7;
pub const POSFIXO: u8 = 8;

/// Chave de ordem do item: categoria, distância e o próprio nome.
pub fn chave(cat: u8, dist: usize, rotulo: &str) -> String {
    format!(
        "{cat}{:07}{}",
        dist.min(9_999_999),
        sem_acentos(rotulo).to_lowercase()
    )
}

pub fn ordenado(mut j: Json, cat: u8, dist: usize) -> Json {
    let r = j
        .obter("label")
        .and_then(Json::texto)
        .unwrap_or("")
        .to_string();
    j.inserir("sortText", chave(cat, dist, &r));
    j
}

fn categoria(j: &Json) -> u8 {
    j.obter("sortText")
        .and_then(Json::texto)
        .and_then(|s| s.as_bytes().first())
        .map(|b| b.saturating_sub(b'0'))
        .unwrap_or(9)
}

// ----- trechos com campos ----------------------------------------------------------------

/// Tira os campos de um trecho (`${1:nome}` vira `nome`) para editores sem trechos.
pub fn sem_campos(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        if c[i] == '\\' && i + 1 < c.len() {
            r.push(c[i + 1]);
            i += 2;
            continue;
        }
        if c[i] == '$' {
            if c.get(i + 1) == Some(&'{') {
                let mut j = i + 2;
                while j < c.len() && c[j].is_ascii_digit() {
                    j += 1;
                }
                if c.get(j) == Some(&':') {
                    let mut nivel = 1;
                    let mut k = j + 1;
                    while k < c.len() {
                        match c[k] {
                            '{' => nivel += 1,
                            '}' => {
                                nivel -= 1;
                                if nivel == 0 {
                                    break;
                                }
                            }
                            _ => {}
                        }
                        k += 1;
                    }
                    r.push_str(&sem_campos(&c[j + 1..k].iter().collect::<String>()));
                    i = k + 1;
                    continue;
                }
                if c.get(j) == Some(&'}') {
                    i = j + 1;
                    continue;
                }
            } else if c.get(i + 1).is_some_and(|d| d.is_ascii_digit()) {
                i += 1;
                while i < c.len() && c[i].is_ascii_digit() {
                    i += 1;
                }
                continue;
            }
        }
        r.push(c[i]);
        i += 1;
    }
    r
}

/// Põe o texto a inserir no item, como trecho quando o editor sabe usá-los.
fn com_insercao(mut j: Json, trecho: &str, snippets: bool) -> Json {
    if snippets {
        j.inserir("insertText", trecho);
        j.inserir("insertTextFormat", 2);
    } else {
        j.inserir("insertText", sem_campos(trecho));
        j.inserir("insertTextFormat", 1);
    }
    j
}

fn com_edicao(
    mut j: Json,
    doc: &Documento,
    ini: usize,
    fim: usize,
    trecho: &str,
    snippets: bool,
) -> Json {
    let novo = if snippets {
        trecho.to_string()
    } else {
        sem_campos(trecho)
    };
    j.inserir(
        "textEdit",
        Json::objeto()
            .com("range", doc.linhas.json_intervalo(&doc.texto, ini, fim))
            .com("newText", novo),
    );
    j.inserir("insertTextFormat", if snippets { 2 } else { 1 });
    j
}

/// Escapa `$`, `}` e `\` de um texto que entra num trecho.
fn literal(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(c, '$' | '}' | '\\') {
            r.push('\\');
        }
        r.push(c);
    }
    r
}

// ----- tipo esperado ---------------------------------------------------------------------

/// Parâmetros da chamada aberta no cursor: (nome, tipo) de cada um.
fn parametros(s: &Servidor, doc: &Documento, p: &Json) -> Vec<(String, String)> {
    let Ok(r) = assinatura(s, doc, p) else {
        return Vec::new();
    };
    let Some(sig) = r
        .obter("signatures")
        .and_then(Json::lista)
        .and_then(|v| v.first())
    else {
        return Vec::new();
    };
    sig.obter("parameters")
        .and_then(Json::lista)
        .unwrap_or(&[])
        .iter()
        .filter_map(|x| x.obter("label").and_then(Json::texto))
        .map(|l| {
            let l = l.trim_start_matches("...");
            match l.split_once(':') {
                Some((n, t)) => {
                    let t = t.split(" = ").next().unwrap_or(t);
                    (n.trim().to_string(), t.trim().to_string())
                }
                None => (l.trim().to_string(), String::new()),
            }
        })
        .collect()
}

/// Argumentos já escritos na chamada aberta: (posicionais, nomes já usados).
fn argumentos_escritos(texto: &str, paren: usize, palavra: usize) -> (usize, Vec<String>) {
    let corpo = &texto[paren + 1..palavra];
    let mut partes = Vec::new();
    let mut nivel = 0i32;
    let mut atual = String::new();
    let mut aspas = false;
    for c in corpo.chars() {
        match c {
            '"' => aspas = !aspas,
            '(' | '[' | '{' if !aspas => nivel += 1,
            ')' | ']' | '}' if !aspas => nivel -= 1,
            ',' if nivel == 0 && !aspas => {
                partes.push(std::mem::take(&mut atual));
                continue;
            }
            _ => {}
        }
        atual.push(c);
    }
    let mut posicionais = 0;
    let mut nomes = Vec::new();
    for p in &partes {
        match nome_do_argumento(p) {
            Some(n) => nomes.push(n),
            None => posicionais += 1,
        }
    }
    (posicionais, nomes)
}

/// `frete: 0` dá `frete`.
fn nome_do_argumento(arg: &str) -> Option<String> {
    let a = arg.trim();
    let (n, resto) = a.split_once(':')?;
    let n = n.trim();
    (!n.is_empty() && n.chars().all(eh_letra) && !resto.starts_with(':')).then(|| n.to_string())
}

fn termina_com_palavra(t: &str, p: &str) -> bool {
    t.ends_with(p)
        && !t[..t.len() - p.len()]
            .chars()
            .next_back()
            .is_some_and(eh_letra)
}

/// Tipo do nome simples visível na posição.
fn tipo_do_nome(est: &Estado, nome: &str, pos: usize) -> Option<String> {
    est.indice
        .visiveis(est.an.principal(), pos as u32)
        .into_iter()
        .find(|d| d.nome == nome)
        .and_then(|d| d.tipo.as_ref())
        .filter(|t| !matches!(t, Tipo::Erro))
        .map(|t| t.to_string())
}

/// O tipo que cabe na posição (`var x: real = |`, argumento, `retorna |`, `se |`).
pub fn tipo_esperado(
    s: &Servidor,
    doc: &Documento,
    p: &Json,
    est: Option<&Estado>,
    palavra: usize,
    pos_est: usize,
) -> Option<String> {
    let texto = &doc.texto;
    let ini_linha = texto[..palavra].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let antes = &texto[ini_linha..palavra];
    let t = antes.trim_end();
    let linha = t.trim_start();

    // argumento de uma chamada
    if let Some((paren, _)) = pilha_aberta(texto, palavra)
        .last()
        .filter(|(c, _, _)| *c == b'(')
        .map(|(_, p, v)| (*p, *v))
    {
        let ultimo = texto[paren + 1..palavra]
            .rsplit(',')
            .next()
            .unwrap_or("")
            .trim();
        let params = parametros(s, doc, p);
        if let Some(n) = nome_do_argumento(&format!("{ultimo} ")) {
            if ultimo.ends_with(':') {
                return params
                    .iter()
                    .find(|(x, _)| *x == n)
                    .map(|(_, t)| t.clone())
                    .filter(|t| !t.is_empty());
            }
        }
        if ultimo.is_empty() {
            let (posicionais, nomes) = argumentos_escritos(texto, paren, palavra);
            if nomes.is_empty() {
                return params
                    .get(posicionais)
                    .map(|(_, t)| t.clone())
                    .filter(|t| !t.is_empty());
            }
            return None;
        }
    }

    // retorna |
    if termina_com_palavra(t, "retorna") || termina_com_palavra(t, "retornar") {
        let est = est?;
        let d = est
            .indice
            .decls
            .values()
            .filter(|d| matches!(d.especie, Especie::Funcao | Especie::Metodo))
            .filter(|d| d.inteiro.inicio as usize <= pos_est && pos_est <= d.inteiro.fim as usize)
            .min_by_key(|d| d.inteiro.fim - d.inteiro.inicio)?;
        return match &d.tipo {
            Some(Tipo::Funcao(_, r)) if !matches!(**r, Tipo::Vazio | Tipo::Erro) => {
                Some(r.to_string())
            }
            _ => None,
        };
    }

    // condições
    for kw in ["se", "enquanto", "nao", "e", "ou"] {
        if termina_com_palavra(t, kw) {
            return Some("logico".into());
        }
    }
    if termina_com_palavra(t, "ate") {
        if linha.starts_with("para") {
            return Some("inteiro".into());
        }
        return Some("logico".into());
    }

    // comparação: o tipo do outro lado
    for op in ["==", "!="] {
        if let Some(esq) = t.strip_suffix(op) {
            let esq = esq.trim_end();
            let ini = inicio_da_palavra(esq, esq.len());
            return est.and_then(|e| tipo_do_nome(e, &esq[ini..], pos_est));
        }
    }

    // atribuição
    if let Some(esq) = t.strip_suffix('=') {
        let esq = esq.trim_end_matches(['+', '-', '*', '/', '%']).trim_end();
        if esq.ends_with(['=', '<', '>', '!']) {
            return None;
        }
        let decl = esq.trim_start();
        for kw in ["var ", "const "] {
            if let Some(resto) = decl.strip_prefix(kw) {
                if let Some((_, tipo)) = resto.split_once(':') {
                    let tipo = tipo.trim();
                    return (!tipo.is_empty()).then(|| tipo.to_string());
                }
                return None;
            }
        }
        if decl.chars().all(eh_letra) {
            return est.and_then(|e| tipo_do_nome(e, decl, pos_est));
        }
    }
    None
}

fn normal(t: &str) -> String {
    sem_acentos(t)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

/// 2: o tipo é o esperado; 1: cabe (inteiro onde se espera real, T em T?); 0: não cabe.
fn combina(esperado: &str, tipo: &str) -> u8 {
    let e = normal(esperado);
    let t = normal(tipo);
    if e.is_empty() || t.is_empty() || e == "qualquer" {
        return 0;
    }
    if e == t {
        return 2;
    }
    let base = e.trim_end_matches('?');
    if base != e && (t == base || t == "nulo") {
        return 2;
    }
    if (base == "real" || base == "decimal") && t == "inteiro" {
        return 1;
    }
    if base == "texto" && t == "caractere" {
        return 1;
    }
    if base.starts_with("funcao(") && t.starts_with("funcao(") {
        return 1;
    }
    0
}

/// Tipo do valor que o item dá: o do nome ou o retorno da função.
fn tipo_do_item(j: &Json, funcao: bool) -> Option<String> {
    let k = j.obter("kind").and_then(Json::inteiro)?;
    let r = j.obter("label").and_then(Json::texto)?;
    match r {
        "verdadeiro" | "falso" if k == 14 => return Some("logico".into()),
        "nulo" if k == 14 => return Some("nulo".into()),
        _ => {}
    }
    let d = j.obter("detail").and_then(Json::texto)?;
    match k {
        // a função do programa vale por ela mesma quando se espera uma função
        3 if funcao && d.starts_with("funcao(") => Some(d.to_string()),
        2 | 3 => {
            let i = d.rfind("): ")?;
            Some(d[i + 3..].to_string())
        }
        5 | 6 | 10 | 21 => {
            if let Some(resto) = d.strip_prefix(r) {
                if let Some(t) = resto.strip_prefix(':') {
                    return Some(t.trim().to_string());
                }
            }
            Some(d.to_string())
        }
        _ => None,
    }
}

/// Sobe para o começo da lista os itens do tipo esperado e marca o melhor.
pub fn pelo_tipo(itens: &mut [Json], esperado: Option<&str>) {
    let Some(e) = esperado else {
        return;
    };
    let funcao = normal(e).starts_with("funcao(");
    for j in itens.iter_mut() {
        if funcao && matches!(j.obter("kind").and_then(Json::inteiro), Some(2 | 3)) {
            // o editor escreve só o nome, sem os parênteses da chamada
            j.inserir("gandr", Json::objeto().com("semChamada", true));
        }
        if categoria(j) >= IMPORTAR {
            continue;
        }
        let Some(t) = tipo_do_item(j, funcao) else {
            continue;
        };
        let nota = combina(e, &t);
        if nota == 0 {
            continue;
        }
        let atual = j
            .obter("sortText")
            .and_then(Json::texto)
            .unwrap_or("9")
            .to_string();
        let cat = if nota == 2 {
            TIPO_EXATO
        } else {
            TIPO_COMPATIVEL
        };
        // dentro do tipo certo, a ordem de antes (locais, arquivo, biblioteca)
        j.inserir("sortText", format!("{cat}{atual}"));
    }
    let melhor = itens
        .iter()
        .enumerate()
        .filter(|(_, j)| categoria(j) == TIPO_EXATO)
        .min_by(|a, b| {
            let sa = a.1.obter("sortText").and_then(Json::texto).unwrap_or("");
            let sb = b.1.obter("sortText").and_then(Json::texto).unwrap_or("");
            sa.cmp(sb)
        })
        .map(|(i, _)| i);
    if let Some(i) = melhor {
        itens[i].inserir("preselect", true);
    }
}

// ----- argumentos nomeados ---------------------------------------------------------------

/// `frete:` para cada parâmetro ainda não passado, no começo de um argumento.
pub fn argumentos_nomeados(s: &Servidor, doc: &Documento, p: &Json, palavra: usize) -> Vec<Json> {
    let texto = &doc.texto;
    let Some((paren, _)) = pilha_aberta(texto, palavra)
        .last()
        .filter(|(c, _, _)| *c == b'(')
        .map(|(_, p, v)| (*p, *v))
    else {
        return Vec::new();
    };
    let ultimo = texto[paren + 1..palavra].rsplit(',').next().unwrap_or("");
    if !ultimo.trim().is_empty() {
        return Vec::new();
    }
    let params = parametros(s, doc, p);
    if params.len() < 2 {
        return Vec::new();
    }
    let (posicionais, nomes) = argumentos_escritos(texto, paren, palavra);
    params
        .iter()
        .enumerate()
        .filter(|(i, (n, _))| *i >= posicionais && !nomes.contains(n) && !n.is_empty())
        .map(|(i, (n, t))| {
            let r = format!("{n}:");
            let j = item(
                &r,
                10,
                Some(if t.is_empty() {
                    "argumento nomeado".into()
                } else {
                    format!("argumento nomeado: {t}")
                }),
                None,
            )
            .com("insertText", format!("{n}: "))
            .com("filterText", n.as_str());
            ordenado(j, ARGUMENTO, i)
        })
        .collect()
}

// ----- importação automática -------------------------------------------------------------

/// Um nome exportado por um arquivo: (nome, espécie do item, detalhe).
type Exportadas = std::sync::Arc<Vec<(String, i64, String)>>;

/// As exportações de um arquivo do disco, guardadas enquanto o arquivo não
/// muda (o autocompletar olha a pasta inteira a cada letra).
fn exportacoes_do_disco(caminho: &Path) -> Option<Exportadas> {
    use std::sync::{Mutex, OnceLock};
    type Guardadas = HashMap<PathBuf, (std::time::SystemTime, u64, Exportadas)>;
    static CACHE: OnceLock<Mutex<Guardadas>> = OnceLock::new();
    let meta = std::fs::metadata(caminho).ok()?;
    let marca = (meta.modified().ok()?, meta.len());
    let cache = CACHE.get_or_init(Default::default);
    if let Ok(c) = cache.lock() {
        if let Some((m, n, e)) = c.get(caminho) {
            if (*m, *n) == marca {
                return Some(e.clone());
            }
        }
    }
    let texto = std::fs::read_to_string(caminho).ok()?;
    let e: Exportadas = std::sync::Arc::new(exportacoes(&texto));
    if let Ok(mut c) = cache.lock() {
        c.insert(caminho.to_path_buf(), (marca.0, marca.1, e.clone()));
    }
    Some(e)
}

fn exportacoes(texto: &str) -> Vec<(String, i64, String)> {
    let mut v = Vec::new();
    for l in texto.lines() {
        let Some(mut resto) = l.trim().strip_prefix("exportar ") else {
            continue;
        };
        resto = resto.trim_start();
        loop {
            let antes = resto;
            for m in ["abstrata ", "abstrato ", "final ", "assíncrona "] {
                if let Some(r) = resto.strip_prefix(m) {
                    resto = r.trim_start();
                }
            }
            if antes == resto {
                break;
            }
        }
        let nome_ate = |r: &str| -> String { r.chars().take_while(|c| eh_letra(*c)).collect() };
        let cabeca = resto.trim_end().trim_end_matches('{').trim_end();
        if let Some(r) = resto.strip_prefix("função ") {
            let n = nome_ate(r.trim_start());
            if !n.is_empty() {
                v.push((n, 3, numa_linha(cabeca)));
            }
            continue;
        }
        let mut achou = false;
        for (kw, k) in [
            ("classe ", 7),
            ("interface ", 8),
            ("enumeração ", 13),
            ("registro ", 22),
            ("mescla ", 7),
        ] {
            if let Some(r) = resto.strip_prefix(kw) {
                let n = nome_ate(r.trim_start());
                if !n.is_empty() {
                    v.push((n, k, numa_linha(cabeca)));
                }
                achou = true;
                break;
            }
        }
        if achou {
            continue;
        }
        for (kw, k) in [("const ", 21), ("var ", 6)] {
            if let Some(r) = resto.strip_prefix(kw) {
                let r = r.trim_start();
                let n = nome_ate(r);
                if !n.is_empty() {
                    let tipo = r[n.len()..]
                        .trim_start()
                        .strip_prefix(':')
                        .map(|t| t.split('=').next().unwrap_or("").trim().to_string())
                        .unwrap_or_default();
                    v.push((n, k, tipo));
                }
            }
        }
        if let Some(r) = resto.strip_prefix('{') {
            let lista = r.split('}').next().unwrap_or("");
            for parte in lista.split(',') {
                let n = match parte.split_once(" como ") {
                    Some((_, b)) => b.trim(),
                    None => parte.trim(),
                };
                if !n.is_empty() && n.chars().all(eh_letra) {
                    v.push((n.to_string(), 6, String::new()));
                }
            }
        }
    }
    v
}

/// Uma linha `importar ...` do arquivo: (início, fim, texto).
fn linhas_de_importar(texto: &str) -> Vec<(usize, usize, &str)> {
    let mut v = Vec::new();
    let mut ini = 0;
    for l in texto.split_inclusive('\n') {
        let sem = l.trim_end_matches('\n');
        if sem.trim_start().starts_with("importar ") {
            v.push((ini, ini + sem.len(), sem));
        }
        ini += l.len();
    }
    v
}

fn nome_de_modulo(s: &str) -> String {
    sem_acentos(s.trim().trim_matches('"').trim_end_matches(".gandr")).to_lowercase()
}

/// Como o arquivo já importa o módulo: `Tudo(apelido)`, `Nomes(posição do `}`)` ou nada.
enum JaImporta {
    Tudo(String),
    Nomes(usize, Vec<String>),
    Nada,
}

#[cfg(test)]
fn como_importa(texto: &str, modulo: &str) -> JaImporta {
    como_importa_em(&linhas_de_importar(texto), modulo)
}

/// `como_importa` sobre as linhas de `importar` já separadas (o arquivo pode
/// ser grande: são separadas uma vez por pedido).
fn como_importa_em(linhas: &[(usize, usize, &str)], modulo: &str) -> JaImporta {
    let alvo = nome_de_modulo(modulo);
    for &(ini, _, l) in linhas {
        let resto = l.trim_start().trim_start_matches("importar ").trim();
        let resto = resto.strip_suffix(';').unwrap_or(resto).trim_end();
        if let Some(lista) = resto.strip_prefix('{') {
            if let Some((dentro, depois)) = lista.split_once('}') {
                if let Some(m) = depois.trim().strip_prefix("de ") {
                    if nome_de_modulo(m) == alvo {
                        let fecha = l.find('}').unwrap_or(0);
                        let antes_fecha = l[..fecha].trim_end().len();
                        let nomes = dentro
                            .split(',')
                            .map(|x| match x.split_once(" como ") {
                                Some((_, b)) => b.trim().to_string(),
                                None => x.trim().to_string(),
                            })
                            .collect();
                        return JaImporta::Nomes(ini + antes_fecha, nomes);
                    }
                }
            }
            continue;
        }
        if let Some(r) = resto.strip_prefix("tudo como ") {
            if let Some((apelido, m)) = r.split_once(" de ") {
                if nome_de_modulo(m) == alvo {
                    return JaImporta::Tudo(apelido.trim().to_string());
                }
            }
            continue;
        }
        let (m, apelido) = match resto.split_once(" como ") {
            Some((m, a)) => (m.trim(), a.trim()),
            None => (resto, resto),
        };
        if nome_de_modulo(m) == alvo {
            return JaImporta::Tudo(apelido.trim_matches('"').to_string());
        }
    }
    JaImporta::Nada
}

/// Onde entra uma linha nova de `importar`: depois das diretivas e importações do topo.
fn ponto_de_importacao(texto: &str) -> usize {
    let mut ini = 0;
    let mut ponto = 0;
    for l in texto.split_inclusive('\n') {
        let t = l.trim();
        if t.starts_with('#') || t.starts_with("importar ") || t.starts_with("módulo ") {
            ponto = ini + l.len();
        } else if !(t.is_empty() || t.starts_with("//")) {
            break;
        }
        ini += l.len();
    }
    ponto
}

/// Edição que traz `nome` de `modulo` (aspas para os arquivos do projeto).
fn edicao_de_importar(
    doc: &Documento,
    importacoes: &[(usize, usize, &str)],
    ponto: usize,
    modulo: &str,
    nome: Option<&str>,
) -> Json {
    let texto = &doc.texto;
    let (ini, novo) = match (como_importa_em(importacoes, modulo), nome) {
        (JaImporta::Nomes(fecha, _), Some(n)) => (fecha, format!(", {n}")),
        (_, Some(n)) => {
            let p = ponto;
            let quebra = if p > 0 && !texto[..p].ends_with('\n') {
                "\n"
            } else {
                ""
            };
            (p, format!("{quebra}importar {{ {n} }} de {modulo};\n"))
        }
        (_, None) => {
            let p = ponto;
            let quebra = if p > 0 && !texto[..p].ends_with('\n') {
                "\n"
            } else {
                ""
            };
            (p, format!("{quebra}importar {modulo};\n"))
        }
    };
    Json::objeto()
        .com("range", doc.linhas.json_intervalo(texto, ini, ini))
        .com("newText", novo)
}

fn comeca_parecido(nome: &str, digitado: &str) -> bool {
    let a = sem_acentos(nome).to_lowercase();
    let b = sem_acentos(digitado).to_lowercase();
    match b.chars().next() {
        Some(c) => a.starts_with(c),
        None => false,
    }
}

/// Nomes de outros arquivos do projeto e da biblioteca que ainda não vieram para cá.
pub fn importaveis(
    s: &Servidor,
    doc: &Documento,
    palavra: usize,
    pos: usize,
    vistos: &HashSet<String>,
) -> Vec<Json> {
    let texto = &doc.texto;
    let digitado = &texto[palavra..pos];
    if digitado.is_empty() {
        return Vec::new();
    }
    let mut v = Vec::new();
    let mut ja = HashSet::new();
    let importacoes = linhas_de_importar(texto);
    let ponto = ponto_de_importacao(texto);

    // arquivos do projeto
    let caminho = doc.caminho();
    let pasta = caminho
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let mut fontes: Vec<(String, Exportadas)> = Vec::new();
    let mut nomes_vistos = HashSet::new();
    for d in s.docs.values() {
        if d.uri == doc.uri || d.idioma != Idioma::Gandr {
            continue;
        }
        let c = d.caminho();
        let Ok(rel) = c.strip_prefix(&pasta) else {
            continue;
        };
        let rel = rel.with_extension("").to_string_lossy().replace('\\', "/");
        if nomes_vistos.insert(rel.clone()) {
            fontes.push((rel, std::sync::Arc::new(exportacoes(&d.texto))));
        }
    }
    for rel in arquivos_vizinhos(doc) {
        if nomes_vistos.contains(&rel) {
            continue;
        }
        if let Some(e) = exportacoes_do_disco(&pasta.join(format!("{rel}.gandr"))) {
            nomes_vistos.insert(rel.clone());
            fontes.push((rel, e));
        }
    }
    for (rel, exportadas) in fontes {
        let modulo = format!("\"{rel}\"");
        let ja_importa = como_importa_em(&importacoes, &modulo);
        for (nome, k, det) in exportadas.iter().cloned() {
            if vistos.contains(&nome) || !comeca_parecido(&nome, digitado) {
                continue;
            }
            let mut j = item(
                &nome,
                k,
                Some(if det.is_empty() {
                    format!("de \"{rel}\"")
                } else {
                    format!("{det}  de \"{rel}\"")
                }),
                None,
            );
            match &ja_importa {
                JaImporta::Tudo(apelido) => {
                    j = j
                        .com("insertText", format!("{apelido}.{nome}"))
                        .com("filterText", nome.as_str());
                    v.push(ordenado(j, QUALIFICADO, 0));
                }
                JaImporta::Nomes(_, nomes) if nomes.contains(&nome) => {
                    if ja.insert(nome.clone()) {
                        v.push(ordenado(j, DO_ARQUIVO, 0));
                    }
                }
                _ => {
                    if !ja.insert(nome.clone()) {
                        continue;
                    }
                    j = j.com(
                        "additionalTextEdits",
                        Json::Lista(vec![edicao_de_importar(
                            doc,
                            &importacoes,
                            ponto,
                            &modulo,
                            Some(&nome),
                        )]),
                    );
                    v.push(ordenado(j, IMPORTAR, 0));
                }
            }
        }
    }

    // módulos da biblioteca padrão
    for m in MODULOS_PADRAO {
        let prefixo = format!("{m}.");
        let ja_importa = como_importa_em(&importacoes, m);
        for n in NATIVAS.iter() {
            let Some(nome) = n.nome.strip_prefix(&prefixo) else {
                continue;
            };
            if vistos.contains(nome) || !comeca_parecido(nome, digitado) {
                continue;
            }
            let k = if n.assinatura.starts_with(':') { 21 } else { 3 };
            let det = format!("{m}.{nome}{}", n.assinatura);
            let mut j = item(nome, k, Some(det), Some(n.descricao.to_string()));
            match &ja_importa {
                JaImporta::Tudo(apelido) => {
                    j = j
                        .com("insertText", format!("{apelido}.{nome}"))
                        .com("filterText", nome);
                    v.push(ordenado(j, QUALIFICADO, 0));
                }
                JaImporta::Nomes(_, nomes) if nomes.iter().any(|x| x == nome) => {
                    v.push(ordenado(j, DO_ARQUIVO, 0));
                }
                JaImporta::Nomes(..) => {
                    j = j.com(
                        "additionalTextEdits",
                        Json::Lista(vec![edicao_de_importar(
                            doc,
                            &importacoes,
                            ponto,
                            m,
                            Some(nome),
                        )]),
                    );
                    v.push(ordenado(j, IMPORTAR, 0));
                }
                JaImporta::Nada => {
                    j = j
                        .com("insertText", format!("{m}.{nome}"))
                        .com("filterText", nome)
                        .com(
                            "additionalTextEdits",
                            Json::Lista(vec![edicao_de_importar(
                                doc,
                                &importacoes,
                                ponto,
                                m,
                                None,
                            )]),
                        );
                    v.push(ordenado(j, IMPORTAR, 1));
                }
            }
        }
    }
    v
}

// ----- código gerado dentro de uma classe ------------------------------------------------

fn tipo_em_texto(est: &Estado, t: &Tipo) -> String {
    est.an.ctx.resolver(t).to_string()
}

/// A classe cujo corpo contém a posição, se a posição está entre os membros.
fn classe_ao_redor(texto: &str, palavra: usize) -> Option<String> {
    let pilha = pilha_aberta(texto, palavra);
    let (c, abre, _) = *pilha.last()?;
    if c != b'{' {
        return None;
    }
    let ini = texto[..abre].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let cab = &texto[ini..abre];
    let palavras: Vec<&str> = cab.split_whitespace().collect();
    let i = palavras
        .iter()
        .position(|p| matches!(*p, "classe" | "registro"))?;
    let nome: String = palavras
        .get(i + 1)?
        .chars()
        .take_while(|c| eh_letra(*c))
        .collect();
    (!nome.is_empty()).then_some(nome)
}

fn assinatura_em_texto(est: &Estado, sig: &gandr_semantica::Assinatura) -> (String, Vec<String>) {
    let mut ps = Vec::new();
    let mut nomes = Vec::new();
    for (i, p) in sig.params.iter().enumerate() {
        let var = if sig.variadico == Some(i) { "..." } else { "" };
        ps.push(format!("{var}{}: {}", p.nome, tipo_em_texto(est, &p.tipo)));
        nomes.push(p.nome.clone());
    }
    let ret = est.an.ctx.resolver(&sig.retorno);
    let cab = if matches!(ret, Tipo::Vazio) {
        format!("({})", ps.join(", "))
    } else {
        format!("({}): {ret}", ps.join(", "))
    };
    (cab, nomes)
}

/// Itens que escrevem um membro: sobrescrever, implementar e o construtor.
pub fn membros_a_gerar(
    doc: &Documento,
    est: Option<&Estado>,
    palavra: usize,
    snippets: bool,
) -> Vec<Json> {
    let texto = &doc.texto;
    let ini_linha = texto[..palavra].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let recuo = &texto[ini_linha..palavra];
    if !recuo.chars().all(char::is_whitespace) {
        return Vec::new();
    }
    let Some(est) = est else {
        return Vec::new();
    };
    let Some(nome_classe) = classe_ao_redor(texto, palavra) else {
        return Vec::new();
    };
    let ctx = &est.an.ctx;
    let Some(id) = classe_por_nome(ctx, &nome_classe) else {
        return Vec::new();
    };
    let info = &ctx.classes[id as usize];
    if info.tipo == TipoClasse::Interface {
        return Vec::new();
    }
    let linha_de_cima = texto[..ini_linha.saturating_sub(1)]
        .rsplit('\n')
        .next()
        .unwrap_or("")
        .trim();
    let ja_marcado = linha_de_cima == "@sobrescreve";
    let dentro = format!("{recuo}    ");
    let mut v = Vec::new();
    let mut feitos: HashSet<String> = info
        .metodos
        .iter()
        .filter(|m| m.dona == id)
        .map(|m| m.interno.clone())
        .collect();

    // cada versão de um método sobrecarregado é oferecida à parte (o nome interno distingue)
    let mut gerar = |m: &gandr_semantica::InfoMetodo, implementar: bool, v: &mut Vec<Json>| {
        if !feitos.insert(m.interno.clone()) || m.final_ || !m.genericos.is_empty() {
            return;
        }
        if m.vis == Visibilidade::Privado {
            return;
        }
        let (cab, nomes) = assinatura_em_texto(est, &m.sig);
        let dona = &ctx.classes[m.dona as usize].nome;
        let vazio = matches!(ctx.resolver(&m.sig.retorno), Tipo::Vazio);
        let corpo = if m.abstrato || implementar {
            "${0}".to_string()
        } else {
            let chamada = format!("super.{}({})", m.nome, nomes.join(", "));
            if vazio {
                format!("${{1:{}}};", literal(&chamada))
            } else {
                format!("${{1:retorna {}}};", literal(&chamada))
            }
        };
        let marca = if ja_marcado {
            String::new()
        } else {
            format!("@sobrescreve\n{recuo}")
        };
        let trecho = format!(
            "{marca}{}{} {{\n{dentro}{corpo}\n{recuo}}}",
            m.nome,
            literal(&cab)
        );
        let verbo = if m.abstrato || implementar {
            "implementar"
        } else {
            "sobrescrever"
        };
        let j = item(
            &format!("{}{cab}", m.nome),
            2,
            Some(format!("{verbo} {dona}.{}", m.nome)),
            None,
        )
        .com("filterText", m.nome.as_str());
        let j = com_insercao(j, &trecho, snippets);
        v.push(ordenado(j, TIPO_EXATO, 0));
    };

    for m in &info.metodos {
        if m.dona != id {
            gerar(m, false, &mut v);
        }
    }
    for r in &info.interfaces {
        for a in ctx.ancestrais(r.id) {
            for m in &ctx.classes[a as usize].metodos {
                gerar(m, true, &mut v);
            }
        }
    }

    // construtor com os campos
    let tem_construtor = info.construtor.as_ref().is_some_and(|c| c.dona == id);
    if !tem_construtor && info.tipo != TipoClasse::Registro {
        let mut params: Vec<String> = Vec::new();
        let mut usados = HashSet::new();
        let mut linhas = Vec::new();
        if let Some(pai) = &info.pai {
            if let Some(c) = &ctx.classes[pai.id as usize].construtor {
                let mut args = Vec::new();
                for p in &c.sig.params {
                    if usados.insert(p.nome.clone()) {
                        params.push(format!("{}: {}", p.nome, tipo_em_texto(est, &p.tipo)));
                    }
                    args.push(p.nome.clone());
                }
                linhas.push(format!("super.construtor({});", args.join(", ")));
            }
        }
        for c in info.campos.iter().filter(|c| c.dona == id && !c.tem_valor) {
            if usados.insert(c.nome.clone()) {
                params.push(format!("{}: {}", c.nome, tipo_em_texto(est, &c.tipo)));
            }
            linhas.push(format!("isto.{} = {};", c.nome, c.nome));
        }
        let cab = format!("({})", params.join(", "));
        let corpo = if linhas.is_empty() {
            format!("{dentro}${{0}}")
        } else {
            let l: Vec<String> = linhas
                .iter()
                .map(|l| format!("{dentro}{}", literal(l)))
                .collect();
            format!("{}${{0}}", l.join("\n"))
        };
        let trecho = format!("construtor{} {{\n{corpo}\n{recuo}}}", literal(&cab));
        let det = if linhas.is_empty() {
            "gerar construtor".to_string()
        } else {
            "gerar construtor com os campos".to_string()
        };
        let j =
            item(&format!("construtor{cab}"), 4, Some(det), None).com("filterText", "construtor");
        let j = com_insercao(j, &trecho, snippets);
        v.push(ordenado(j, TIPO_EXATO, 1));
    }
    v
}

// ----- modelos pós-fixos -----------------------------------------------------------------

/// Começo da expressão que termina em `fim` (nomes, pontos, chamadas, índices, textos).
pub fn inicio_da_expressao(texto: &str, fim: usize) -> usize {
    let b = texto.as_bytes();
    let mut i = fim;
    loop {
        let antes = i;
        // fecha parênteses e colchetes
        while i > 0 && matches!(b[i - 1], b')' | b']') {
            let mut nivel = 0i32;
            let mut j = i;
            while j > 0 {
                j -= 1;
                match b[j] {
                    b')' | b']' => nivel += 1,
                    b'(' | b'[' => {
                        nivel -= 1;
                        if nivel == 0 {
                            break;
                        }
                    }
                    b'\n' => return fim,
                    _ => {}
                }
            }
            if nivel != 0 {
                return i;
            }
            i = j;
        }
        if i > 0 && b[i - 1] == b'"' {
            let mut j = i - 1;
            while j > 0 && b[j - 1] != b'"' {
                if b[j - 1] == b'\n' {
                    return fim;
                }
                j -= 1;
            }
            if j == 0 {
                return i;
            }
            i = j - 1;
        }
        let ini = inicio_da_palavra(texto, i);
        i = ini;
        if i > 0 && b[i - 1] == b'.' && !(i > 1 && b[i - 2] == b'.') {
            i -= 1;
            if i > 0 && b[i - 1] == b'?' {
                i -= 1;
            }
            continue;
        }
        if i == antes {
            break;
        }
        // depois de um nome pode vir só um ponto (continua) ou o fim
        break;
    }
    i
}

/// `x.se`, `x.para`, `x.var` e os outros, para a expressão antes do ponto.
pub fn posfixos(
    doc: &Documento,
    ponto: usize,
    pos: usize,
    tipo: Option<&Tipo>,
    snippets: bool,
) -> Vec<Json> {
    let texto = &doc.texto;
    let ini = inicio_da_expressao(texto, ponto);
    if ini >= ponto {
        return Vec::new();
    }
    let ini_linha = texto[..ponto].rfind('\n').map(|i| i + 1).unwrap_or(0);
    if ini < ini_linha {
        return Vec::new();
    }
    let expr = &texto[ini..ponto];
    if modulo_padrao(expr).is_some() {
        return Vec::new();
    }
    if matches!(tipo, Some(Tipo::Classe(_))) {
        return Vec::new();
    }
    let recuo: String = texto[ini_linha..]
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect();
    let dentro = format!("{recuo}    ");
    let e = literal(expr);
    let t = tipo.map(|t| match t {
        Tipo::Opcional(_) => "opcional",
        Tipo::Logico => "lógico",
        Tipo::Vetor(_)
        | Tipo::Dicionario(..)
        | Tipo::Conjunto(_)
        | Tipo::Texto
        | Tipo::Intervalo => "percorrível",
        Tipo::Qualquer | Tipo::Erro => "",
        _ => "outro",
    });
    let livre = matches!(t, None | Some(""));
    let mut v = Vec::new();
    let mut por = |rotulo: &str, det: &str, trecho: String, cabe: bool| {
        if !cabe {
            return;
        }
        let j = item(rotulo, 15, Some(det.to_string()), None);
        let j = com_edicao(j, doc, ini, pos, &trecho, snippets);
        v.push(ordenado(j, POSFIXO, 0));
    };
    let logico = livre || t == Some("lógico");
    let opcional = livre || t == Some("opcional") || t == Some("outro");
    let percorrivel = livre || t == Some("percorrível");
    por(
        "se",
        "se expr { }",
        format!("se {e} {{\n{dentro}${{0}}\n{recuo}}}"),
        logico,
    );
    por("não", "não expr", format!("não {e}"), logico);
    por(
        "enquanto",
        "enquanto expr { }",
        format!("enquanto {e} {{\n{dentro}${{0}}\n{recuo}}}"),
        logico,
    );
    por(
        "nulo",
        "se expr == nulo { }",
        format!("se {e} == nulo {{\n{dentro}${{0}}\n{recuo}}}"),
        opcional,
    );
    por(
        "naonulo",
        "se expr != nulo { }",
        format!("se {e} != nulo {{\n{dentro}${{0}}\n{recuo}}}"),
        opcional,
    );
    por(
        "para",
        "para cada item em expr { }",
        format!("para cada ${{1:item}} em {e} {{\n{dentro}${{0}}\n{recuo}}}"),
        percorrivel,
    );
    let nome = sugestao_de_nome(expr, tipo);
    por(
        "var",
        "var nome = expr;",
        format!("var ${{1:{nome}}} = {e};"),
        true,
    );
    por("escreva", "escreva(expr);", format!("escreva({e});"), true);
    por("retorna", "retorna expr;", format!("retorna {e};"), true);
    v
}

/// Nome para a variável de `x.var`: `obterNome()` dá `nome`, `pessoas[0]` dá `pessoa`.
pub(super) fn sugestao_de_nome(expr: &str, tipo: Option<&Tipo>) -> String {
    let base: String = expr
        .rsplit('.')
        .next()
        .unwrap_or(expr)
        .chars()
        .take_while(|c| eh_letra(*c))
        .collect();
    let mut n = base.clone();
    for p in ["obter", "pegar", "calcular", "ler"] {
        if let Some(r) = base.strip_prefix(p) {
            if r.chars().next().is_some_and(char::is_uppercase) {
                let mut cs = r.chars();
                let primeira = cs.next().unwrap().to_lowercase().to_string();
                n = format!("{primeira}{}", cs.as_str());
            }
        }
    }
    if n.is_empty() || n.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        n = match tipo {
            Some(Tipo::Objeto(c)) => {
                let mut cs = c.nome.chars();
                match cs.next() {
                    Some(p) => format!("{}{}", p.to_lowercase(), cs.as_str()),
                    None => "valor".into(),
                }
            }
            _ => "valor".into(),
        };
    }
    if expr.ends_with(']') && n.ends_with('s') && n.len() > 2 {
        n.pop();
    }
    n
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn campos_saem_do_trecho() {
        assert_eq!(sem_campos("se x {\n    ${0}\n}"), "se x {\n    \n}");
        assert_eq!(sem_campos("var ${1:nome} = x;"), "var nome = x;");
        assert_eq!(sem_campos("${1:retorna super.f(a)}"), "retorna super.f(a)");
        assert_eq!(sem_campos("a \\$ b $0"), "a $ b ");
    }

    #[test]
    fn exportacoes_do_arquivo() {
        let t = "exportar função dobro(x: inteiro): inteiro {\n}\nexportar classe Ponto {\n}\nexportar const LIMITE: inteiro = 3;\nexportar { a, b como c };\n";
        let v: Vec<String> = exportacoes(t).into_iter().map(|x| x.0).collect();
        assert_eq!(v, ["dobro", "Ponto", "LIMITE", "a", "c"]);
    }

    #[test]
    fn importacao_existente() {
        let t = "#nível poo\nimportar { a } de \"util\";\nimportar matemática;\n\nvar x = 1;\n";
        assert!(matches!(como_importa(t, "\"util\""), JaImporta::Nomes(_, ref n) if n == &["a"]));
        assert!(
            matches!(como_importa(t, "matemática"), JaImporta::Tudo(ref a) if a == "matemática")
        );
        assert!(matches!(como_importa(t, "texto"), JaImporta::Nada));
        assert_eq!(&t[ponto_de_importacao(t)..], "\nvar x = 1;\n");
    }

    #[test]
    fn expressao_antes_do_ponto() {
        let t = "    escreva(a.b(1, 2)[0].c";
        let fim = t.len();
        assert_eq!(&t[inicio_da_expressao(t, fim)..fim], "a.b(1, 2)[0].c");
        let t = "var x = \"olá\"";
        assert_eq!(&t[inicio_da_expressao(t, t.len())..], "\"olá\"");
    }

    #[test]
    fn nomes_sugeridos() {
        assert_eq!(sugestao_de_nome("p.obterNome()", None), "nome");
        assert_eq!(sugestao_de_nome("pessoas[0]", None), "pessoa");
        assert_eq!(sugestao_de_nome("1 + 2", None), "valor");
    }

    #[test]
    fn tipos_que_combinam() {
        assert_eq!(combina("real", "inteiro"), 1);
        assert_eq!(combina("lógico", "logico"), 2);
        assert_eq!(combina("Ponto?", "nulo"), 2);
        assert_eq!(combina("texto", "inteiro"), 0);
    }
}
