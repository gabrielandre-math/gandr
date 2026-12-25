//! O que deixa o autocompletar no nível de uma IDE profissional: a ordem
//! pelo tipo esperado e pela proximidade, a importação automática de nomes
//! de outros arquivos e da biblioteca padrão, o código gerado (sobrescrever,
//! implementar, construtor e argumentos nomeados) e os modelos pós-fixos
//! (`x.se`, `x.para`, `x.var`, `x.nulo`).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use gandr_diagnosticos::sem_acentos;
use gandr_semantica::nativas::MODULOS_PADRAO;
use gandr_semantica::Receptor;
use gandr_semantica::{Tipo, NATIVAS};
use gandr_sintaxe::ast::{Nivel, TipoClasse, Visibilidade};

use super::indice::{classe_por_nome, modulo_padrao, receptor_de, Especie};
use super::recursos::{
    arquivos_vizinhos, assinatura, eh_letra, inicio_da_palavra, item, numa_linha, pilha_aberta,
    tipo_da_expressao,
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

fn txt_de(j: &Json, k: &str) -> String {
    j.obter(k).and_then(Json::texto).unwrap_or("").to_string()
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

// ----- programa pela metade ----------------------------------------------------------------

/// Acima disto (umas 2.500 linhas) o texto não é analisado de novo só para completar: a
/// resposta demoraria mais do que a próxima tecla.
const TEXTO_GRANDE: usize = 60_000;

/// Nome de mentira posto no lugar da palavra: a expressão pela metade vira uma inteira.
const NOME_DE_MENTIRA: &str = "__completar";

/// Um erro de sintaxe que atrapalha a leitura do resto (faltar `;` não atrapalha).
fn atrapalha(d: &gandr_diagnosticos::Diagnostico) -> bool {
    d.codigo.starts_with("E1") && d.codigo != "E1011"
}

/// Troca a linha por espaços, sem mudar o tamanho dela. A chave que ela abre ou fecha
/// fica, para os blocos em volta continuarem os mesmos.
fn apagar_linha(t: &mut [u8], ini: usize, fim: usize) {
    let linha = &t[ini..fim];
    let conta = |c: u8| linha.iter().filter(|x| **x == c).count();
    let (abre, fecha) = (conta(b'{'), conta(b'}'));
    let fica = match abre.cmp(&fecha) {
        std::cmp::Ordering::Greater => linha.iter().rposition(|c| *c == b'{'),
        std::cmp::Ordering::Less => linha.iter().position(|c| *c == b'}'),
        std::cmp::Ordering::Equal => None,
    };
    for (k, c) in t[ini..fim].iter_mut().enumerate() {
        if Some(k) != fica {
            *c = b' ';
        }
    }
}

/// A análise do texto como ele ficaria com a palavra do cursor escrita, sem as linhas
/// com erro de sintaxe e com os blocos abertos fechados. Só quando o texto tem erro que
/// atrapalha: é o que mantém as variáveis e os membros na lista enquanto o programa está
/// pela metade.
pub fn analise_consertada(
    s: &Servidor,
    doc: &Documento,
    palavra: usize,
    pos: usize,
) -> Option<Estado> {
    let texto = &doc.texto;
    let est = doc.estado.as_deref()?;
    if texto.len() > TEXTO_GRANDE || !est.an.erros_sintaxe {
        return None;
    }
    let ini_linha = texto[..palavra].rfind('\n').map_or(0, |i| i + 1);
    let antes = texto[ini_linha..palavra].trim();
    let no_corpo_da_classe = antes.is_empty() && classe_ao_redor(texto, palavra).is_some();
    let depois_de_valor = texto[ini_linha..palavra].ends_with(' ')
        && antes.ends_with(|c: char| eh_letra(c) || matches!(c, ')' | ']' | '"'))
        && !PEDEM_VALOR.iter().any(|p| termina_com_palavra(antes, p));
    let mentira = if no_corpo_da_classe || depois_de_valor {
        ""
    } else {
        NOME_DE_MENTIRA
    };
    let mut t = format!("{}{mentira}{}", &texto[..palavra], &texto[pos..]).into_bytes();
    let mut nova: Option<Estado> = None;
    for volta in 0..2 {
        let erros: Vec<usize> = nova
            .as_ref()
            .unwrap_or(est)
            .an
            .diagnosticos
            .iter()
            .filter(|d| atrapalha(d))
            .filter_map(|d| d.rotulos.first().map(|r| r.span.inicio as usize))
            .map(|i| match nova {
                // os erros da primeira análise estão nas posições do texto do editor
                None if i >= pos => i + mentira.len() - (pos - palavra),
                _ => i,
            })
            .filter(|i| *i <= t.len())
            .collect();
        if erros.is_empty() {
            break;
        }
        for i in erros {
            let ini = t[..i]
                .iter()
                .rposition(|c| *c == b'\n')
                .map_or(0, |k| k + 1);
            // o erro no começo da linha costuma ser da linha de cima, que ficou pela metade
            let mut alvo = ini;
            if t[ini..i].iter().all(u8::is_ascii_whitespace) {
                let mut fim = ini;
                while fim > 0 {
                    let l = t[..fim - 1]
                        .iter()
                        .rposition(|c| *c == b'\n')
                        .map_or(0, |k| k + 1);
                    if let Some(c) = t[l..fim - 1].iter().rfind(|c| !c.is_ascii_whitespace()) {
                        if !matches!(c, b';' | b'{' | b'}') {
                            alvo = l;
                        }
                        break;
                    }
                    fim = l;
                }
            }
            let fim = t[alvo..]
                .iter()
                .position(|c| *c == b'\n')
                .map_or(t.len(), |k| alvo + k);
            // a linha do cursor só some se, com o nome de mentira, ela ainda atrapalha
            if alvo != ini_linha || volta > 0 {
                apagar_linha(&mut t, alvo, fim);
            }
        }
        let limpo = String::from_utf8(t.clone()).ok()?;
        let mut inteiro = limpo.clone();
        for (c, _, _) in pilha_aberta(&limpo, limpo.len()).into_iter().rev() {
            inteiro.push_str(match c {
                b'(' => ")",
                b'[' => "]",
                _ => "\n}",
            });
        }
        nova = Some(s.analisar_texto(doc, &inteiro));
    }
    let mut nova = nova?;
    // as posições até a palavra são as do editor: `no_estado` compara com este texto
    nova.texto = format!("{}{}", &texto[..palavra], &nova.texto[palavra..]);
    Some(nova)
}

/// Depois destas palavras vem um valor.
const PEDEM_VALOR: &[&str] = &[
    "se", "enquanto", "ate", "até", "de", "em", "passo", "e", "ou", "nao", "não", "retorna",
    "retornar", "novo", "escolha", "falhar", "produzir", "contem", "contém", "senao", "senão",
    "faca", "faça", "entao", "então", "caso", "é", "tendo", "aguardar",
];

// ----- onde cabe um tipo ---------------------------------------------------------------------

/// Entre o nome declarado e a posição só há o `=` e o começo do valor?
pub fn no_proprio_valor(est: &Estado, fim_do_nome: usize, pos: usize) -> bool {
    est.texto
        .get(fim_do_nome..pos)
        .is_some_and(|t| t.contains('=') && !t.contains([';', '\n', '{']))
}

/// O cabeçalho do que abriu em `abre`: o texto da instrução até ali.
fn cabecalho_de(texto: &str, abre: usize) -> &str {
    let ini = texto[..abre]
        .rfind(['\n', ';', '{', '}'])
        .map_or(0, |i| i + 1);
    texto[ini..abre].trim()
}

fn tem_palavra(t: &str, palavras: &[&str]) -> bool {
    t.split(|c: char| !eh_letra(c))
        .any(|p| palavras.contains(&p))
}

const CORPO_DE_CLASSE: &[&str] = &[
    "classe",
    "interface",
    "registro",
    "enumeracao",
    "enumeração",
    "extensao",
    "extensão",
    "mescla",
];

/// A classe do método em que a posição está, pelas chaves ainda abertas.
pub fn classe_do_metodo(texto: &str, pos: usize) -> Option<String> {
    pilha_aberta(texto, pos)
        .iter()
        .rev()
        .filter(|(c, _, _)| *c == b'{')
        .find_map(|(_, abre, _)| {
            let mut ps = cabecalho_de(texto, *abre)
                .split(|c: char| !eh_letra(c))
                .filter(|p| !p.is_empty());
            ps.find(|p| CORPO_DE_CLASSE.contains(p))?;
            ps.find(|p| !matches!(*p, "abstrata" | "abstrato" | "final"))
                .map(str::to_string)
        })
}

/// Depois do `:` de uma variável, de um parâmetro, de um campo ou de um retorno vem um
/// tipo; depois do `:` de um `caso`, de um argumento nomeado ou de um dicionário, não.
pub fn lugar_de_tipo(texto: &str, palavra: usize) -> bool {
    let ini = texto[..palavra].rfind('\n').map_or(0, |i| i + 1);
    let linha = texto[ini..palavra].trim();
    let Some(antes) = linha.strip_suffix(':') else {
        return depois_do_generico(linha);
    };
    let comeca = linha.split(|c: char| !eh_letra(c)).next().unwrap_or("");
    if matches!(comeca, "caso" | "padrao" | "padrão" | "outrocaso") {
        return false;
    }
    // não depende do que ficou aberto nas linhas de cima
    let declara = matches!(
        comeca,
        "var" | "variavel" | "variável" | "const" | "constante" | "fixo"
    ) && !antes.contains(['=', '(', '[', '{']);
    let retorno = antes.ends_with(')') && tem_palavra(antes, &["funcao", "função"]);
    if declara || retorno {
        return true;
    }
    let pilha = pilha_aberta(texto, palavra);
    let no_corpo = |k: Option<&(u8, usize, usize)>| {
        k.is_some_and(|(c, abre, _)| {
            *c == b'{' && tem_palavra(cabecalho_de(texto, *abre), CORPO_DE_CLASSE)
        })
    };
    match pilha.last() {
        Some((b'(', abre, _)) => {
            let cab = cabecalho_de(texto, *abre);
            tem_palavra(
                cab,
                &[
                    "funcao",
                    "função",
                    "construtor",
                    "pegue",
                    "pegar",
                    "registro",
                ],
            ) || cab.is_empty()
                || cab.ends_with(['(', ',', '='])
                || no_corpo(pilha.iter().rev().nth(1)) && !cab.contains('=')
        }
        Some((b'[', _, _)) => false,
        topo => no_corpo(topo),
    }
}

/// Dentro do `<` de `Pilha<` ou de `dicionario<texto, `.
fn depois_do_generico(linha: &str) -> bool {
    let Some(i) = linha.rfind('<') else {
        return false;
    };
    let dentro = linha[i + 1..].trim();
    if !(dentro.is_empty() || dentro.ends_with(',')) || dentro.contains(['>', '(', ')', ';']) {
        return false;
    }
    let nome = &linha[inicio_da_palavra(linha, i)..i];
    nome.starts_with(char::is_uppercase) || matches!(nome, "dicionario" | "dicionário" | "conjunto")
}

// ----- enumeração no `caso` --------------------------------------------------------------------

/// Em `caso |`, as variantes da enumeração do `escolha` que ainda não têm um caso.
pub fn variantes_no_caso(doc: &Documento, est: Option<&Estado>, palavra: usize) -> Vec<Json> {
    let texto = &doc.texto;
    let ini_linha = texto[..palavra].rfind('\n').map_or(0, |i| i + 1);
    let antes = texto[ini_linha..palavra].trim();
    if antes != "caso" && !(antes.starts_with("caso ") && antes.ends_with([',', '|'])) {
        return Vec::new();
    }
    let (Some(est), Some((b'{', abre, _))) = (est, pilha_aberta(texto, palavra).last().copied())
    else {
        return Vec::new();
    };
    let ini = texto[..abre].rfind('\n').map_or(0, |i| i + 1);
    let Some(k) = texto[ini..abre].find("escolha ") else {
        return Vec::new();
    };
    let ini = ini + k + "escolha ".len();
    let fim = ini + texto[ini..abre].trim_end().len();
    let t = match tipo_da_expressao(est, texto, ini, fim) {
        Some(Tipo::Opcional(t)) => *t,
        Some(t) => t,
        None => return Vec::new(),
    };
    let Tipo::Objeto(rc) = t else {
        return Vec::new();
    };
    let Some(info) = est.an.ctx.classes.get(rc.id as usize) else {
        return Vec::new();
    };
    // os casos desta `escolha`, sem a linha do cursor
    let fim_linha = texto[palavra..]
        .find('\n')
        .map_or(texto.len(), |i| palavra + i);
    let ate = texto[fim_linha..]
        .find("\n}")
        .map_or(texto.len(), |i| fim_linha + i);
    let casos: Vec<&str> = [&texto[abre..palavra], &texto[fim_linha..ate]]
        .iter()
        .flat_map(|t| t.lines())
        .map(str::trim)
        // a linha do cursor é só `caso`
        .filter(|l| l.starts_with("caso "))
        .collect();
    let usada = |nome: &str| {
        casos.iter().any(|l| {
            l.match_indices(nome).any(|(i, _)| {
                !l[i + nome.len()..].starts_with(eh_letra) && !l[..i].ends_with(eh_letra)
            })
        })
    };
    // `caso Verde` ou `caso Cor.Verde`: segue o jeito dos casos que já estão escritos
    let com_dono = casos.is_empty() || casos.iter().any(|l| l.contains(&format!("{}.", info.nome)));
    info.variantes
        .iter()
        .filter(|v| !usada(&v.nome))
        .map(|v| {
            let n = if com_dono {
                format!("{}.{}", info.nome, v.nome)
            } else {
                v.nome.clone()
            };
            (n, v)
        })
        .enumerate()
        .map(|(i, (n, v))| {
            let j = item(&n, 20, Some(format!("variante de {}", info.nome)), None);
            let j = if v.campos.is_empty() {
                j
            } else {
                let c: Vec<&str> = v.campos.iter().map(|(n, _)| n.as_str()).collect();
                j.com("insertText", format!("{n}({})", c.join(", ")))
            };
            ordenado(j, TIPO_EXATO, i)
        })
        .collect()
}

// ----- o nível do programa ----------------------------------------------------------------------

/// O nível que o arquivo declara com `#nivel`, ou o da configuração.
pub fn nivel_de(est: Option<&Estado>) -> Option<Nivel> {
    let an = &est?.an;
    let n = an.modulos.get(an.principal())?.arvore.nivel.as_ref()?.0;
    (n < Nivel::Completo).then_some(n)
}

/// De onde vêm os itens: nomes soltos ou membros de um valor.
#[derive(Clone, Copy)]
pub enum Onde<'a> {
    Nome,
    Membro(Option<&'a Tipo>),
}

/// O primeiro nível em que o item pode ser usado.
fn nivel_do_item(j: &Json, onde: Onde) -> Nivel {
    let rotulo = j.obter("label").and_then(Json::texto).unwrap_or("");
    let detalhe = j.obter("detail").and_then(Json::texto).unwrap_or("");
    let tipo = j.obter("kind").and_then(Json::inteiro).unwrap_or(0);
    if let Onde::Membro(t) = onde {
        let r = t.and_then(receptor_de);
        let avancado = r == Some(Receptor::Texto)
            && tipo == 2
            && !gandr_semantica::metodo_de_texto_basico(rotulo);
        return if avancado || r.is_some() && detalhe.contains(": funcao(") {
            Nivel::Algoritmos2
        } else {
            Nivel::Algoritmos1
        };
    }
    match (tipo, rotulo) {
        (
            14,
            "classe" | "interface" | "registro" | "enumeracao" | "extensao" | "mescla" | "novo"
            | "isto" | "super" | "herda" | "implementa" | "construtor" | "publico" | "privado"
            | "protegido" | "estatico" | "abstrata" | "abstrato" | "final" | "operador" | "obter"
            | "definir" | "tente" | "pegue" | "finalmente" | "falhar" | "tendo" | "produzir" | "é"
            | "exportar",
        )
        | (3, "refletir") => Nivel::Poo,
        (14, "tarefa" | "aguardar" | "paralelo") | (25, "qualquer") => Nivel::Completo,
        (14, "importar" | "modulo")
        | (3 | 25, "conjunto" | "dicionario" | "tupla" | "enumerar" | "zipar")
        | (9, _) => match rotulo {
            "leia" | "inteiro" | "real" | "texto" => Nivel::Algoritmos1,
            _ => Nivel::Algoritmos2,
        },
        (7 | 8, _) if matches!(detalhe, "classe embutida" | "erro da linguagem") => Nivel::Poo,
        (3, _) if detalhe.contains(": funcao(") && !detalhe.contains("= nulo") => {
            Nivel::Algoritmos2
        }
        _ if j.obter("additionalTextEdits").is_some() => {
            if gandr_padrao_gandr::MODULOS
                .iter()
                .any(|m| detalhe.strip_prefix("de ") == Some(m.nome))
            {
                Nivel::Estruturas
            } else if detalhe.contains('.') {
                Nivel::Algoritmos2
            } else {
                Nivel::Algoritmos1
            }
        }
        _ => Nivel::Algoritmos1,
    }
}

/// As palavras e as funções soltas que o nível ainda não permite: o editor tem trechos e
/// equivalentes de outras linguagens que não passam pela lista daqui.
pub fn nomes_fora_do_nivel(nivel: Nivel, palavras: &[&str]) -> Vec<Json> {
    let palavras = palavras.iter().map(|p| item(p, 14, None, None));
    let funcoes = NATIVAS
        .iter()
        .filter(|n| !n.nome.contains('.'))
        .map(|n| item(n.nome, 3, Some(format!("{}{}", n.nome, n.assinatura)), None));
    palavras
        .chain(funcoes)
        .filter(|j| nivel_do_item(j, Onde::Nome) > nivel)
        .map(|j| Json::Texto(txt_de(&j, "label")))
        .collect()
}

/// O que o nível do programa ainda não permite vai para o fim da lista e diz de que
/// disciplina é.
pub fn fora_do_nivel(itens: &mut [Json], nivel: Option<Nivel>, onde: Onde) {
    let Some(n) = nivel else {
        return;
    };
    for j in itens.iter_mut() {
        let minimo = nivel_do_item(j, onde);
        if minimo <= n {
            continue;
        }
        let ordem = j
            .obter("sortText")
            .and_then(Json::texto)
            .unwrap_or("")
            .to_string();
        j.inserir("sortText", format!("9{ordem}"));
        j.inserir("preselect", false);
        j.inserir("gandr", Json::objeto().com("nivel", minimo.disciplina()));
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
    let (mut posicionais, nomes) = argumentos_escritos(texto, paren, palavra);
    // `escreva(a, b, separador: "")`: o primeiro parâmetro leva todos os valores soltos
    let chamada = &texto[inicio_da_palavra(texto, paren)..paren];
    let variadica = NATIVAS
        .iter()
        .find(|n| n.nome == sem_acentos(chamada))
        .and_then(|n| n.variadico);
    if let Some(k) = variadica {
        posicionais = posicionais.min(k + 1);
    }
    params
        .iter()
        .enumerate()
        .filter(|(i, (n, _))| {
            *i >= posicionais && variadica != Some(*i) && !nomes.contains(n) && !n.is_empty()
        })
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

    // estruturas e algoritmos prontos
    for m in gandr_padrao_gandr::MODULOS {
        for (nome, k) in nomes_embutidos(m.nome) {
            if vistos.contains(nome) || !comeca_parecido(nome, digitado) || !ja.insert(nome.clone())
            {
                continue;
            }
            let edicao = edicao_de_importar(doc, &importacoes, ponto, m.nome, Some(nome));
            let j = item(nome, *k, Some(format!("de {}", m.nome)), None)
                .com("additionalTextEdits", Json::Lista(vec![edicao]));
            v.push(ordenado(j, IMPORTAR, 1));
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

/// O que um módulo embutido (`estruturas`, `algoritmos`) exporta.
pub fn exportacoes_embutidas(m: &gandr_padrao_gandr::ModuloEmbutido) -> Vec<Json> {
    nomes_embutidos(m.nome)
        .iter()
        .map(|(n, k)| item(n, *k, Some(format!("de {}", m.nome)), None))
        .collect()
}

/// Nome e espécie do que cada módulo embutido exporta, lidos uma vez só.
fn nomes_embutidos(modulo: &str) -> &'static [(String, i64)] {
    type Nomes = Vec<(&'static str, Vec<(String, i64)>)>;
    static NOMES: std::sync::OnceLock<Nomes> = std::sync::OnceLock::new();
    let todos = NOMES.get_or_init(|| {
        gandr_padrao_gandr::MODULOS
            .iter()
            .map(|m| {
                let v = exportacoes(m.codigo);
                (m.nome, v.into_iter().map(|(n, k, _)| (n, k)).collect())
            })
            .collect()
    });
    todos
        .iter()
        .find(|(n, _)| *n == modulo)
        .map_or(&[], |(_, v)| v)
}

/// Os nomes que o arquivo já trouxe com `importar { ... } de modulo`.
pub fn importados(est: &Estado, so_tipos: bool) -> Vec<Json> {
    use gandr_sintaxe::ast::{FormaImportacao, InstrK};
    let ctx = &est.an.ctx;
    let modulo = &est.an.modulos[est.an.principal()];
    let mut v = Vec::new();
    for i in &modulo.arvore.instrucoes {
        let InstrK::Importar(imp) = &i.tipo else {
            continue;
        };
        let FormaImportacao::Nomes(nomes) = &imp.forma else {
            continue;
        };
        let Some(exportados) = modulo
            .resolucao
            .get(&imp.modulo)
            .and_then(|c| ctx.modulos.get(c))
        else {
            continue;
        };
        for (n, _, d) in nomes {
            let Some((_, g)) = exportados.iter().find(|(e, _)| e == n) else {
                continue;
            };
            let Some(info) = ctx.globais.get(*g as usize) else {
                continue;
            };
            let t = ctx.resolver(&info.tipo);
            let k = match &t {
                Tipo::Classe(rc) => match ctx.classes.get(rc.id as usize).map(|c| c.tipo) {
                    Some(TipoClasse::Interface) => 8,
                    Some(TipoClasse::Enumeracao) => 13,
                    Some(TipoClasse::Registro) => 22,
                    _ => 7,
                },
                Tipo::Funcao(..) => 3,
                _ => 6,
            };
            if so_tipos && matches!(k, 3 | 6) {
                continue;
            }
            v.push(item(&d.nome, k, Some(t.to_string()), None));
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
        // `x!.nome`
        if i > 1
            && b[i - 1] == b'!'
            && (eh_letra(b[i - 2] as char) || matches!(b[i - 2], b')' | b']'))
        {
            i -= 1;
        }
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
