//! Os recursos do servidor de linguagem: diagnósticos, hover, definição,
//! referências, renomeação, autocompletar, assinatura, símbolos, formatação
//! e tokens semânticos (dobras e seleção por intervalo ficam em `estrutura`).

use std::collections::HashSet;
use std::path::Path;

use gandr_diagnosticos::{sem_acentos, Diagnostico, Severidade, Span};
use gandr_dialetos::{traduzir, Dialeto};
use gandr_semantica::nativas::{metodos_de, MODULOS_PADRAO};
use gandr_semantica::{Tipo, METODOS, NATIVAS};
use gandr_sintaxe::ast::*;

use super::indice::{classe_por_nome, membro_do_tipo, modulo_padrao, receptor_de, Alvo, Especie};
use super::texto::{byte_de, uri_do_caminho, Linhas};
use super::{Documento, Estado, Opcoes, Resposta, Servidor, PARAMETROS_INVALIDOS};
use crate::json::Json;

// ----- utilidades ------------------------------------------------------------------------

fn posicao(doc: &Documento, p: &Json) -> usize {
    byte_de(&doc.texto, &doc.linhas, p.obter("position"))
}

fn estado(doc: &Documento) -> Option<&Estado> {
    doc.estado.as_deref()
}

/// Endereço do arquivo de um módulo.
fn uri_do_modulo(est: &Estado, doc: &Documento, i: usize) -> String {
    if i == est.an.principal() {
        doc.uri.clone()
    } else {
        uri_do_caminho(&est.an.caminho(i))
    }
}

/// `{"uri", "range"}` de um trecho do projeto.
fn localizacao(est: &Estado, doc: &Documento, s: Span) -> Option<Json> {
    let i = est.an.indice_do_modulo(s.inicio)?;
    let m = &est.an.modulos[i];
    let texto = &m.fonte.texto;
    let linhas = Linhas::new(texto);
    let ini = s.inicio.saturating_sub(m.base) as usize;
    let fim = s.fim.saturating_sub(m.base) as usize;
    Some(
        Json::objeto()
            .com("uri", uri_do_modulo(est, doc, i))
            .com("range", linhas.json_intervalo(texto, ini, fim)),
    )
}

pub(super) fn eh_letra(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Junta espaços repetidos (para mostrar um cabeçalho de declaração numa linha).
pub(super) fn numa_linha(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Texto de uma declaração até o corpo (`{` ou `=>` fora de parênteses).
fn cabecalho(texto: &str) -> String {
    let mut nivel = 0i32;
    let mut aspas = false;
    let b = texto.as_bytes();
    for (i, c) in texto.char_indices() {
        match c {
            '"' => aspas = !aspas,
            _ if aspas => {}
            '(' | '[' | '<' => nivel += 1,
            ')' | ']' | '>' if !(c == '>' && i > 0 && b[i - 1] == b'=') => nivel -= 1,
            '{' if nivel <= 0 => return numa_linha(&texto[..i]),
            '=' if nivel <= 0 && b.get(i + 1) == Some(&b'>') => {
                return numa_linha(&texto[..i]);
            }
            '\n' if nivel <= 0 && i > 0 => {
                // sem chave na primeira linha: uma declaração sem corpo
                let resto = texto[i..].trim_start();
                if !resto.starts_with('{') {
                    return numa_linha(&texto[..i]);
                }
            }
            _ => {}
        }
    }
    numa_linha(texto)
}

/// Comentário de documentação logo acima da linha de `ini` (`/** */` ou linhas `//`).
pub fn comentario_doc(texto: &str, ini: usize) -> Option<String> {
    let antes = texto.get(..ini.min(texto.len()))?;
    let inicio_linha = antes.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let linhas: Vec<&str> = texto[..inicio_linha].lines().collect();
    let mut k = linhas.len();
    // pula decoradores (`@teste`)
    while k > 0 && linhas[k - 1].trim_start().starts_with('@') {
        k -= 1;
    }
    if k == 0 {
        return None;
    }
    let ultima = linhas[k - 1].trim();
    let mut corpo: Vec<String> = Vec::new();
    if ultima.ends_with("*/") {
        let mut j = k;
        while j > 0 {
            j -= 1;
            let l = linhas[j].trim();
            corpo.push(l.to_string());
            if l.starts_with("/*") {
                break;
            }
        }
        corpo.reverse();
        let limpo: Vec<String> = corpo
            .iter()
            .map(|l| {
                let l = l.trim_start_matches("/**").trim_start_matches("/*");
                let l = l.strip_suffix("*/").unwrap_or(l).trim();
                let l = l.strip_prefix('*').unwrap_or(l);
                l.strip_prefix(' ').unwrap_or(l).trim_end().to_string()
            })
            .collect();
        let t = limpo.join("\n").trim().to_string();
        return (!t.is_empty()).then_some(t);
    }
    if ultima.starts_with("//") {
        let mut j = k;
        while j > 0 && linhas[j - 1].trim_start().starts_with("//") {
            j -= 1;
            let l = linhas[j].trim_start().trim_start_matches('/');
            corpo.push(l.strip_prefix(' ').unwrap_or(l).trim_end().to_string());
        }
        corpo.reverse();
        let t = corpo.join("\n").trim().to_string();
        return (!t.is_empty()).then_some(t);
    }
    None
}

fn tipo_util(t: &Option<Tipo>) -> Option<String> {
    match t {
        Some(Tipo::Erro) | None => None,
        Some(t) => Some(t.to_string()),
    }
}

fn bloco_codigo(s: &str) -> String {
    format!("```gandr\n{s}\n```")
}

fn assinatura_nativa(nome: &str, assinatura: &str) -> String {
    if let Some(t) = assinatura.strip_prefix(':') {
        format!("const {nome}: {}", t.trim())
    } else {
        format!("função {nome}{assinatura}")
    }
}

/// Texto em Markdown que descreve o alvo de um nome.
fn descrever(est: &Estado, alvo: &Alvo) -> Option<String> {
    match alvo {
        Alvo::Decl(p) => {
            let d = est.indice.decls.get(p)?;
            let m = &est.an.modulos[d.modulo];
            let texto = &m.fonte.texto;
            let ini = d.inteiro.inicio.saturating_sub(m.base) as usize;
            let fim = (d.inteiro.fim.saturating_sub(m.base) as usize).min(texto.len());
            let trecho = texto.get(ini..fim).unwrap_or("");
            // tipo com tamanho (`byte`, `float[]`...): mostra o nome escrito
            let faixa = d
                .faixa
                .or_else(|| {
                    let classe = d.classe.as_deref()?;
                    let id = est.an.ctx.classes.iter().position(|c| c.nome == classe)?;
                    est.an
                        .ctx
                        .faixas_campo
                        .get(&(id as u32, d.nome.clone()))
                        .copied()
                })
                .filter(|_| {
                    matches!(
                        d.especie,
                        Especie::Variavel
                            | Especie::Constante
                            | Especie::Parametro
                            | Especie::Campo
                    )
                });
            let tipo = match faixa {
                Some(f) => Some(f.escrita()),
                None => tipo_util(&d.tipo),
            };
            let cab = match d.especie {
                Especie::Variavel | Especie::Constante | Especie::Parametro => {
                    let palavra = match d.especie {
                        Especie::Variavel => "var",
                        Especie::Constante => "const",
                        _ => "parâmetro",
                    };
                    match &tipo {
                        Some(t) => format!("{palavra} {}: {t}", d.nome),
                        None => format!("{palavra} {}", d.nome),
                    }
                }
                Especie::Funcao | Especie::Metodo | Especie::Construtor => {
                    let mut c = cabecalho(trecho);
                    let sem_retorno = !c.contains("):") && !c.contains(") :");
                    if let (true, Some(Tipo::Funcao(_, r))) = (sem_retorno, &d.tipo) {
                        if !matches!(**r, Tipo::Vazio | Tipo::Erro | Tipo::Var(_)) {
                            c.push_str(&format!(": {r}"));
                        }
                    }
                    match &d.classe {
                        Some(k) => format!("// {} de {k}\n{c}", d.especie.nome()),
                        None => c,
                    }
                }
                Especie::Classe(_) => cabecalho(trecho),
                Especie::Campo => {
                    let dono = d.classe.as_deref().unwrap_or("?");
                    let acessores = est_ctx_acessores(&est.an.ctx, dono, &d.nome);
                    let est = if d.estatico { "estático " } else { "" };
                    let palavra = if acessores.is_some() {
                        "propriedade"
                    } else {
                        "campo"
                    };
                    let fim = acessores.map(|a| format!(" {a}")).unwrap_or_default();
                    match &tipo {
                        Some(t) => format!("// {palavra} {est}de {dono}\n{}: {t}{fim}", d.nome),
                        None => format!("// {palavra} {est}de {dono}\n{}{fim}", d.nome),
                    }
                }
                Especie::Variante => {
                    format!("{}.{}", d.classe.as_deref().unwrap_or("?"), d.nome)
                }
                Especie::Modulo => format!("módulo {}", d.nome),
            };
            let mut s = bloco_codigo(&cab);
            if let Some(f) = faixa {
                let l = f.largura;
                s.push_str(&format!(
                    "\n\n`{}`: {} de {} bits, {}. {}",
                    l.nome(),
                    if l.eh_real() { "real" } else { "inteiro" },
                    l.bits(),
                    l.faixa_escrita(),
                    if l.confere() {
                        format!(
                            "Guardado como `{}`; um valor fora da faixa para o programa com E3026.",
                            l.tipo_gandr()
                        )
                    } else {
                        format!("O mesmo que `{}`.", l.tipo_gandr())
                    }
                ));
            }
            if let Some(doc) = comentario_doc(texto, ini) {
                s.push_str("\n\n");
                s.push_str(&doc);
            }
            if d.modulo != est.an.principal() {
                s.push_str(&format!("\n\n*declarado em {}*", m.fonte.nome));
            }
            Some(s)
        }
        Alvo::Nativa(i) => {
            let n = NATIVAS.get(*i)?;
            Some(format!(
                "{}\n\n{}\n\n*biblioteca padrão*",
                bloco_codigo(&assinatura_nativa(n.nome, n.assinatura)),
                n.descricao
            ))
        }
        Alvo::MetodoNativo(i) => {
            let m = METODOS.get(*i)?;
            Some(format!(
                "{}\n\n{}",
                bloco_codigo(&format!(
                    "// método de {}\n{}{}",
                    m.receptor.nome(),
                    m.nome,
                    m.assinatura
                )),
                m.descricao
            ))
        }
        Alvo::Modulo(m) => {
            let n = NATIVAS
                .iter()
                .filter(|x| x.nome.starts_with(&format!("{m}.")))
                .count();
            let espécie = if MODULOS_PADRAO.contains(m) {
                "módulo da biblioteca padrão"
            } else {
                "espaço de nomes embutido"
            };
            Some(format!(
                "{}\n\n{espécie} com {n} funções e constantes",
                bloco_codigo(&format!("módulo {m}"))
            ))
        }
        Alvo::SoTipo(t) => Some(bloco_codigo(&format!("isto: {t}"))),
    }
}

// ----- diagnósticos ----------------------------------------------------------------------

fn severidade(s: Severidade) -> i64 {
    match s {
        Severidade::Erro => 1,
        Severidade::Aviso => 2,
        // as dicas são para ler, então aparecem como informação (e não como "hint",
        // que o VS Code quase esconde)
        Severidade::Dica => 3,
    }
}

fn mensagem_completa(d: &Diagnostico) -> String {
    let mut m = d.mensagem.clone();
    if let Some(r) = d.rotulos.iter().find(|r| r.principal) {
        if !r.mensagem.is_empty() && r.mensagem != "aqui" {
            m.push_str(&format!(" ({})", r.mensagem));
        }
    }
    if let Some(e) = &d.explicacao {
        m.push('\n');
        m.push_str(e);
    }
    if let Some(s) = &d.sugestao {
        m.push_str("\nsugestão: ");
        m.push_str(s);
    }
    for n in &d.notas {
        m.push_str("\nnota: ");
        m.push_str(n);
    }
    if !d.codigo.is_empty() {
        m.push_str(&format!("\nsaiba mais: gandr explicar {}", d.codigo));
    }
    m
}

fn link(opcoes: &Opcoes, codigo: &str) -> String {
    opcoes
        .link
        .replace("{codigo}", &codigo.to_lowercase())
        .replace("{CODIGO}", codigo)
}

fn diag_base(d: &Diagnostico, intervalo: Json, opcoes: &Opcoes) -> Json {
    let mut j = Json::objeto()
        .com("range", intervalo)
        .com("severity", severidade(d.severidade))
        .com("source", "gandr");
    if !d.codigo.is_empty() {
        j = j.com("code", d.codigo).com(
            "codeDescription",
            Json::objeto().com("href", link(opcoes, d.codigo)),
        );
    }
    // variável nunca usada: o editor mostra o nome apagado
    if d.codigo == "W0101" {
        j = j.com("tags", Json::Lista(vec![Json::from(1)]));
    }
    j
}

/// Diagnósticos de um documento Gandr, com posições em UTF-16.
pub fn diagnosticos(doc: &Documento, est: &Estado, opcoes: &Opcoes) -> Vec<Json> {
    let principal = est.an.principal();
    let mut v = Vec::new();
    for d in &est.an.diagnosticos {
        if !opcoes.dicas && d.severidade == Severidade::Dica {
            continue;
        }
        let span = d.span_principal().unwrap_or_default();
        let modulo = est.an.indice_do_modulo(span.inicio).unwrap_or(principal);
        let mut relacionados = Vec::new();
        for r in d.rotulos.iter().filter(|r| !r.principal) {
            if let Some(l) = localizacao(est, doc, r.span) {
                let msg = if r.mensagem.is_empty() {
                    "veja também".to_string()
                } else {
                    r.mensagem.clone()
                };
                relacionados.push(Json::objeto().com("location", l).com("message", msg));
            }
        }
        let (intervalo, mensagem) = if modulo == principal {
            (
                doc.linhas
                    .json_intervalo(&doc.texto, span.inicio as usize, span.fim as usize),
                mensagem_completa(d),
            )
        } else {
            // erro dentro de um módulo importado: aparece no `importar`
            let m = &est.an.modulos[modulo];
            let pos = m.fonte.posicao(span.inicio.saturating_sub(m.base));
            if let Some(l) = localizacao(est, doc, span) {
                relacionados.push(
                    Json::objeto()
                        .com("location", l)
                        .com("message", "o erro está aqui"),
                );
            }
            let alvo = importacao_de(est, modulo).unwrap_or_default();
            (
                doc.linhas
                    .json_intervalo(&doc.texto, alvo.inicio as usize, alvo.fim as usize),
                format!(
                    "em {}, linha {}: {}",
                    m.fonte.nome,
                    pos.linha,
                    mensagem_completa(d)
                ),
            )
        };
        let mut j = diag_base(d, intervalo, opcoes).com("message", mensagem);
        if !relacionados.is_empty() {
            j = j.com("relatedInformation", Json::Lista(relacionados));
        }
        v.push(j);
    }
    v
}

/// O `importar` do arquivo principal que leva ao módulo (ou o primeiro `importar`).
fn importacao_de(est: &Estado, modulo: usize) -> Option<Span> {
    let p = &est.an.modulos[est.an.principal()];
    let chave = &est.an.modulos[modulo].chave;
    let mut primeiro = None;
    for i in &p.arvore.instrucoes {
        if let InstrK::Importar(imp) = &i.tipo {
            primeiro.get_or_insert(imp.span_modulo);
            if p.resolucao.get(&imp.modulo) == Some(chave) {
                return Some(imp.span_modulo);
            }
        }
    }
    primeiro
}

/// Diagnósticos de um arquivo de dialeto: os da tradução e, se ela deu certo,
/// os erros do código Gandr traduzido levados à linha original.
pub fn diagnosticos_dialeto(doc: &Documento, dialeto: Dialeto, opcoes: &Opcoes) -> Vec<Json> {
    let t = traduzir(dialeto, &doc.nome(), &doc.texto);
    let mut v = Vec::new();
    for d in &t.diagnosticos {
        if !opcoes.dicas && d.severidade == Severidade::Dica {
            continue;
        }
        let s = d.span_principal().unwrap_or_default();
        let intervalo = doc
            .linhas
            .json_intervalo(&doc.texto, s.inicio as usize, s.fim as usize);
        v.push(diag_base(d, intervalo, opcoes).com("message", mensagem_completa(d)));
    }
    if t.tem_erros() || t.codigo.is_empty() {
        return v;
    }
    if let Err(erros) = crate::compilar(&t.codigo) {
        let dt = crate::dialeto::Dialetal::de(&doc.nome(), &doc.texto, &t);
        for d in erros.iter().filter(|d| d.eh_erro()) {
            let d = dt.no_original(d);
            let s = d.span_principal().unwrap_or_default();
            let intervalo =
                doc.linhas
                    .json_intervalo(&doc.texto, s.inicio as usize, s.fim as usize);
            v.push(diag_base(&d, intervalo, opcoes).com("message", mensagem_completa(&d)));
        }
    }
    v
}

// ----- hover, definição, referências, renomear -------------------------------------------

pub fn hover(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = estado(doc) else {
        return Ok(Json::Nulo);
    };
    let pos = posicao(doc, p) as u32;
    let Some(o) = est.indice.no_ponto(pos) else {
        return Ok(Json::Nulo);
    };
    let Some(texto) = descrever(est, &o.alvo) else {
        return Ok(Json::Nulo);
    };
    Ok(Json::objeto()
        .com(
            "contents",
            Json::objeto().com("kind", "markdown").com("value", texto),
        )
        .com(
            "range",
            doc.linhas
                .json_intervalo(&doc.texto, o.span.inicio as usize, o.span.fim as usize),
        ))
}

pub fn definicao(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = estado(doc) else {
        return Ok(Json::Nulo);
    };
    let pos = posicao(doc, p) as u32;
    let Some(o) = est.indice.no_ponto(pos) else {
        return Ok(Json::Nulo);
    };
    let Alvo::Decl(d) = o.alvo else {
        return Ok(Json::Nulo);
    };
    let Some(info) = est.indice.decls.get(&d) else {
        return Ok(Json::Nulo);
    };
    Ok(localizacao(est, doc, info.span).unwrap_or(Json::Nulo))
}

pub fn referencias(s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = estado(doc) else {
        return Ok(Json::Nulo);
    };
    let pos = posicao(doc, p) as u32;
    let Some(o) = est.indice.no_ponto(pos) else {
        return Ok(Json::Lista(Vec::new()));
    };
    let com_decl = p
        .obter("context")
        .and_then(|c| c.obter("includeDeclaration"))
        .and_then(Json::logico)
        .unwrap_or(true);
    let alvo = o.alvo.clone();
    if matches!(alvo, Alvo::SoTipo(_)) {
        return Ok(Json::Lista(Vec::new()));
    }
    let v: Vec<Json> = super::uso::usos_no_projeto(s, doc, est, &alvo)
        .into_iter()
        .filter(|u| com_decl || !u.eh_decl)
        .map(|u| Json::objeto().com("uri", u.uri).com("range", u.range))
        .collect();
    Ok(Json::Lista(v))
}

fn alvo_renomeavel<'a>(
    est: &'a Estado,
    doc: &Documento,
    p: &Json,
) -> Result<(&'a super::indice::Ocorrencia, u32), (i64, String)> {
    let pos = posicao(doc, p) as u32;
    let Some(o) = est.indice.no_ponto(pos) else {
        return Err((
            PARAMETROS_INVALIDOS,
            "não há um nome para renomear aqui".into(),
        ));
    };
    match o.alvo {
        Alvo::Decl(d) => Ok((o, d)),
        Alvo::Nativa(_) | Alvo::MetodoNativo(_) | Alvo::Modulo(_) => Err((
            PARAMETROS_INVALIDOS,
            "nomes da biblioteca padrão não podem ser renomeados".into(),
        )),
        Alvo::SoTipo(_) => Err((PARAMETROS_INVALIDOS, "`isto` não pode ser renomeado".into())),
    }
}

pub fn preparar_renomear(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = estado(doc) else {
        return Ok(Json::Nulo);
    };
    let (o, _) = alvo_renomeavel(est, doc, p)?;
    let nome = doc
        .texto
        .get(o.span.inicio as usize..o.span.fim as usize)
        .unwrap_or("");
    Ok(Json::objeto()
        .com(
            "range",
            doc.linhas
                .json_intervalo(&doc.texto, o.span.inicio as usize, o.span.fim as usize),
        )
        .com("placeholder", nome))
}

/// Um nome válido do Gandr (letras, dígitos e `_`, sem começar com dígito,
/// e que não seja palavra reservada).
fn nome_valido(n: &str) -> bool {
    let mut cs = n.chars();
    match cs.next() {
        Some(c) if c.is_alphabetic() || c == '_' => {}
        _ => return false,
    }
    cs.all(eh_letra) && gandr_sintaxe::token::palavra_reservada(n).is_none()
}

pub fn renomear(s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = estado(doc) else {
        return Ok(Json::Nulo);
    };
    let novo = p.obter("newName").and_then(Json::texto).unwrap_or("");
    if !nome_valido(novo) {
        return Err((
            PARAMETROS_INVALIDOS,
            format!("`{novo}` não é um nome válido no Gandr"),
        ));
    }
    let (o, _) = alvo_renomeavel(est, doc, p)?;
    let alvo = o.alvo.clone();
    let mut mudancas = Json::objeto();
    let mut por_uri: Vec<(String, Vec<Json>)> = Vec::new();
    for u in super::uso::usos_no_projeto(s, doc, est, &alvo) {
        let edicao = Json::objeto().com("range", u.range).com("newText", novo);
        match por_uri.iter_mut().find(|(x, _)| *x == u.uri) {
            Some((_, v)) => v.push(edicao),
            None => por_uri.push((u.uri, vec![edicao])),
        }
    }
    for (u, v) in por_uri {
        mudancas.inserir(&u, Json::Lista(v));
    }
    Ok(Json::objeto().com("changes", mudancas))
}

// ----- autocompletar ---------------------------------------------------------------------

/// O cursor vem logo depois de `pegue` ou de `pegue (erro: T)`, onde cabe o filtro
/// `quando`.
fn depois_do_pegue(antes: &str) -> bool {
    let linha = antes.rsplit('\n').next().unwrap_or("").trim_end();
    let fim_pegue = |t: &str| {
        (t.ends_with("pegue") || t.ends_with("pegar"))
            && !t[..t.len() - 5]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_')
    };
    if fim_pegue(linha) {
        return true;
    }
    let Some(sem) = linha.strip_suffix(')') else {
        return false;
    };
    match sem.rfind('(') {
        Some(i) => fim_pegue(sem[..i].trim_end()),
        None => false,
    }
}

const PALAVRAS: &[&str] = &[
    "var",
    "const",
    "funcao",
    "retorna",
    "produzir",
    "se",
    "senao",
    "entao",
    "fimse",
    "enquanto",
    "fimenquanto",
    "faca",
    "fazer",
    "repita",
    "ate",
    "para",
    "cada",
    "de",
    "em",
    "passo",
    "fimpara",
    "escolha",
    "fimescolha",
    "caso",
    "padrao",
    "outrocaso",
    "sustar",
    "continua",
    "verdadeiro",
    "falso",
    "nulo",
    "e",
    "ou",
    "nao",
    "contem",
    "assercao",
    "classe",
    "interface",
    "enumeracao",
    "registro",
    "mescla",
    "extensao",
    "novo",
    "isto",
    "super",
    "herda",
    "implementa",
    "construtor",
    "publico",
    "privado",
    "protegido",
    "estatico",
    "abstrata",
    "abstrato",
    "final",
    "operador",
    "obter",
    "definir",
    "tente",
    "pegue",
    "finalmente",
    "falhar",
    "tendo",
    "como",
    "importar",
    "exportar",
    "tudo",
    "é",
    "tipo",
    "modulo",
    "tarefa",
    "aguardar",
    "paralelo",
    "medir",
];

const TIPOS_BASICOS: &[&str] = &[
    "inteiro",
    "real",
    "logico",
    "caractere",
    "texto",
    "vazio",
    "dicionario",
    "conjunto",
    "decimal",
    "inteiroGrande",
    "qualquer",
];

pub(super) fn item(rotulo: &str, tipo: i64, detalhe: Option<String>, doc: Option<String>) -> Json {
    let mut j = Json::objeto().com("label", rotulo).com("kind", tipo);
    if let Some(d) = detalhe {
        j = j.com("detail", d);
    }
    if let Some(d) = doc {
        j = j.com(
            "documentation",
            Json::objeto().com("kind", "markdown").com("value", d),
        );
    }
    j
}

fn tipo_item(e: Especie) -> i64 {
    match e {
        Especie::Variavel | Especie::Parametro => 6,
        Especie::Constante => 21,
        Especie::Funcao => 3,
        Especie::Classe(TipoClasse::Interface) => 8,
        Especie::Classe(TipoClasse::Enumeracao) => 13,
        Especie::Classe(TipoClasse::Registro) => 22,
        Especie::Classe(_) => 7,
        Especie::Campo => 5,
        Especie::Metodo => 2,
        Especie::Construtor => 4,
        Especie::Variante => 20,
        Especie::Modulo => 9,
    }
}

/// Os acessores de uma propriedade automática da classe `dono`, para o flutuante.
fn est_ctx_acessores(ctx: &gandr_semantica::Contexto, dono: &str, nome: &str) -> Option<String> {
    let c = ctx.classes.iter().find(|c| c.nome == dono)?;
    c.campos
        .iter()
        .chain(&c.estaticos)
        .find(|f| f.nome == nome)?
        .acessores()
}

/// O tipo de um campo e, numa propriedade automática, os acessores: `real {obter, definir privado}`.
fn detalhe_campo(ctx: &gandr_semantica::Contexto, c: &gandr_semantica::InfoCampo) -> String {
    let t = ctx.resolver(&c.tipo).to_string();
    match c.acessores() {
        Some(a) => format!("{t} {a}"),
        None => t,
    }
}

/// Itens para `objeto.` conforme o tipo do objeto.
/// Só entram os que se podem usar na posição `pos` do texto de `est`: um membro
/// privado aparece dentro da classe dele, e um protegido também nas filhas.
fn membros_do_tipo(est: &Estado, t: &Tipo, pos: usize) -> Vec<Json> {
    let ctx = &est.an.ctx;
    let dentro = classes_em(est, pos);
    let ve = |dona: u32, vis: Visibilidade| {
        vis == Visibilidade::Publico
            || dentro.contains(&dona)
            || (vis == Visibilidade::Protegido && dentro.iter().any(|&c| ctx.eh_subtipo(c, dona)))
    };
    let mut v = Vec::new();
    let mut vistos = HashSet::new();
    match t {
        Tipo::Objeto(rc) => {
            if let Some(info) = ctx.classes.get(rc.id as usize) {
                for c in info.campos.iter().filter(|c| ve(c.dona, c.vis)) {
                    if vistos.insert(c.nome.clone()) {
                        v.push(item(
                            &c.nome,
                            if c.escrita.is_some() { 10 } else { 5 },
                            Some(detalhe_campo(ctx, c)),
                            None,
                        ));
                    }
                }
                let ms: Vec<_> = info
                    .metodos
                    .iter()
                    .chain(&info.obter)
                    .filter(|m| ve(m.dona, m.vis))
                    .collect();
                metodos_com_versoes(ctx, &ms, &mut vistos, &mut v);
            }
        }
        Tipo::Classe(rc) => {
            if let Some(info) = ctx.classes.get(rc.id as usize) {
                for c in info.estaticos.iter().filter(|c| ve(c.dona, c.vis)) {
                    if vistos.insert(c.nome.clone()) {
                        v.push(item(
                            &c.nome,
                            if c.escrita.is_some() { 10 } else { 5 },
                            Some(detalhe_campo(ctx, c)),
                            None,
                        ));
                    }
                }
                let ms: Vec<_> = info
                    .metodos_estaticos
                    .iter()
                    .filter(|m| ve(m.dona, m.vis))
                    .collect();
                metodos_com_versoes(ctx, &ms, &mut vistos, &mut v);
                for va in &info.variantes {
                    v.push(item(&va.nome, 20, None, None));
                }
                // as classes aninhadas que se veem de fora: `Mapa.Ponto`, `Mapa.Direcao`
                for a in &ctx.classes {
                    if a.externa == Some(rc.id) && ve(rc.id, a.vis) {
                        let curto = a.nome.rsplit('.').next().unwrap_or(&a.nome);
                        if vistos.insert(curto.to_string()) {
                            let especie = match a.tipo {
                                TipoClasse::Interface => 8,
                                TipoClasse::Enumeracao => 13,
                                TipoClasse::Registro => 22,
                                _ => 7,
                            };
                            v.push(item(curto, especie, Some(a.nome.clone()), None));
                        }
                    }
                }
            }
        }
        Tipo::Opcional(t) => return membros_do_tipo(est, t, pos),
        Tipo::Nativo(r) => {
            for (nome, tc) in gandr_semantica::nativas::campos_nativos(*r) {
                if vistos.insert(nome.to_string()) {
                    v.push(item(nome, 5, Some(tc.to_string()), None));
                }
            }
        }
        _ => {}
    }
    if let Some(r) = receptor_de(t) {
        for m in metodos_de(r) {
            if vistos.insert(m.nome.to_string()) {
                v.push(item(
                    m.nome,
                    2,
                    Some(format!("{}{}", m.nome, m.assinatura)),
                    Some(m.descricao.to_string()),
                ));
            }
        }
    }
    v
}

/// As classes que envolvem a posição, da mais de dentro para a de fora.
fn classes_em(est: &Estado, pos: usize) -> Vec<u32> {
    let principal = est.an.principal();
    let pos = pos as u32;
    let mut v: Vec<(u32, u32)> = est
        .indice
        .decls
        .values()
        .filter(|d| matches!(d.especie, Especie::Classe(_)) && d.modulo == principal)
        .filter(|d| d.inteiro.inicio <= pos && pos <= d.inteiro.fim)
        .filter_map(|d| {
            let dona = |c: &gandr_semantica::InfoClasse| {
                !c.embutida && (c.span == d.span || c.span == d.inteiro)
            };
            let id = est.an.ctx.classes.iter().position(dona)?;
            Some((d.inteiro.fim - d.inteiro.inicio, id as u32))
        })
        .collect();
    v.sort();
    v.into_iter().map(|(_, id)| id).collect()
}

/// Um item por nome de método; quando há sobrecarga, o detalhe diz quantas versões
/// existem e a documentação lista todas.
fn metodos_com_versoes(
    ctx: &gandr_semantica::Contexto,
    ms: &[&gandr_semantica::InfoMetodo],
    vistos: &mut HashSet<String>,
    v: &mut Vec<Json>,
) {
    for m in ms {
        if !vistos.insert(m.nome.clone()) {
            continue;
        }
        let versoes: Vec<&&gandr_semantica::InfoMetodo> =
            ms.iter().filter(|o| o.nome == m.nome).collect();
        let tipo = ctx.resolver(&m.sig.tipo()).to_string();
        if versoes.len() == 1 {
            v.push(item(&m.nome, 2, Some(tipo), None));
            continue;
        }
        let extra = versoes.len() - 1;
        let detalhe = if extra == 1 {
            format!("{tipo} (+1 versão)")
        } else {
            format!("{tipo} (+{extra} versões)")
        };
        let lista: Vec<String> = versoes
            .iter()
            .map(|o| format!("- `{}{}`", o.nome, assinatura_de(&o.sig)))
            .collect();
        let doc = format!("Versões:\n{}", lista.join("\n"));
        v.push(item(&m.nome, 2, Some(detalhe), Some(doc)));
    }
}

/// Funções e constantes de um módulo ou espaço da biblioteca padrão.
fn nativas_do_espaco(m: &str) -> Vec<Json> {
    let prefixo = format!("{m}.");
    NATIVAS
        .iter()
        .filter_map(|n| {
            let resto = n.nome.strip_prefix(&prefixo)?;
            let (tipo, det) = if n.assinatura.starts_with(':') {
                (21, format!("{resto}{}", n.assinatura))
            } else {
                (3, format!("{resto}{}", n.assinatura))
            };
            Some(item(resto, tipo, Some(det), Some(n.descricao.to_string())))
        })
        .collect()
}

/// Nomes exportados por um módulo do usuário.
fn exportados(est: &Estado, chave: &str) -> Vec<Json> {
    let ctx = &est.an.ctx;
    ctx.modulos
        .get(chave)
        .map(|v| {
            v.iter()
                .map(|(n, g)| {
                    let t = ctx.globais.get(*g as usize).map(|i| ctx.resolver(&i.tipo));
                    let k = match &t {
                        Some(Tipo::Funcao(..)) => 3,
                        Some(Tipo::Classe(_)) => 7,
                        _ => 6,
                    };
                    item(n, k, t.map(|t| t.to_string()), None)
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Início da palavra que termina em `pos`.
pub(super) fn inicio_da_palavra(texto: &str, pos: usize) -> usize {
    let mut i = pos.min(texto.len());
    while i > 0 && !texto.is_char_boundary(i) {
        i -= 1;
    }
    let antes = &texto[..i];
    for (j, c) in antes.char_indices().rev() {
        if !eh_letra(c) {
            return j + c.len_utf8();
        }
    }
    0
}

/// As letras de `digitado` aparecem em `rotulo` nessa ordem (sem olhar
/// maiúsculas nem acentos)?
pub(super) fn letras_em_ordem(rotulo: &str, digitado: &str) -> bool {
    if rotulo.is_ascii() && digitado.is_ascii() {
        let mut r = rotulo.bytes();
        return digitado
            .bytes()
            .all(|c| r.any(|x| x.eq_ignore_ascii_case(&c)));
    }
    let r = sem_acentos(rotulo).to_lowercase();
    let mut r = r.chars();
    sem_acentos(digitado)
        .to_lowercase()
        .chars()
        .all(|c| r.any(|x| x == c))
}

fn resposta_lista(itens: Vec<Json>) -> Json {
    Json::objeto()
        .com("isIncomplete", false)
        .com("items", Json::Lista(itens))
}

/// Arquivos `.gandr` da pasta do documento (para `importar ... de`).
pub(super) fn arquivos_vizinhos(doc: &Documento) -> Vec<String> {
    let caminho = doc.caminho();
    let Some(pasta) = caminho.parent() else {
        return Vec::new();
    };
    let mut v = Vec::new();
    let mut ver = |dir: &Path, prefixo: &str| {
        if let Ok(ls) = std::fs::read_dir(dir) {
            for e in ls.flatten() {
                let p = e.path();
                if p.extension().is_some_and(|x| x == "gandr") && p != caminho {
                    if let Some(s) = p.file_stem() {
                        v.push(format!("{prefixo}{}", s.to_string_lossy()));
                    }
                }
            }
        }
    };
    ver(pasta, "");
    if let Ok(ls) = std::fs::read_dir(pasta) {
        for e in ls.flatten() {
            let p = e.path();
            if p.is_dir() {
                let nome = e.file_name().to_string_lossy().to_string();
                if !nome.starts_with('.') && nome != "target" && nome != "node_modules" {
                    ver(&p, &format!("{nome}/"));
                }
            }
        }
    }
    v.sort();
    v
}

pub fn completar(s: &Servidor, doc: &Documento, p: &Json, opcoes: &Opcoes) -> Json {
    use super::completar as c;
    let snippets = opcoes.snippets;
    if doc.idioma != super::Idioma::Gandr {
        return Json::Nulo;
    }
    let pos = posicao(doc, p);
    let texto = &doc.texto;
    let palavra = inicio_da_palavra(texto, pos);
    let ini_linha = texto[..palavra].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let linha = &texto[ini_linha..pos];
    let antes_palavra = &texto[ini_linha..palavra];

    // importar ... de |
    let t = linha.trim_start();
    if t.starts_with("importar") {
        let semi = antes_palavra.trim_end();
        let aspas = antes_palavra.ends_with('"');
        let apos_de = semi
            .strip_suffix('"')
            .unwrap_or(semi)
            .trim_end()
            .ends_with(" de");
        let so_importar = semi.trim_start() == "importar";
        if apos_de || so_importar {
            let mut v = Vec::new();
            if !aspas {
                for m in MODULOS_PADRAO {
                    v.push(item(m, 9, Some("biblioteca padrão".into()), None));
                }
                for m in gandr_padrao_gandr::MODULOS {
                    v.push(item(
                        m.nome,
                        9,
                        Some("biblioteca padrão".into()),
                        Some(m.resumo.into()),
                    ));
                }
            }
            if apos_de {
                for a in arquivos_vizinhos(doc) {
                    let mut it = item(&a, 17, Some(format!("{a}.gandr")), None);
                    if !aspas {
                        it = it.com("insertText", format!("\"{a}\""));
                    }
                    v.push(it);
                }
            } else {
                v.push(item(
                    "tudo",
                    14,
                    Some("importar tudo como nome de módulo".into()),
                    None,
                ));
            }
            return resposta_lista(v);
        }
        // importar { | } de módulo
        if let (Some(a), None) = (linha.find('{'), linha.find('}')) {
            let resto_linha = &texto[pos..];
            let fim = resto_linha.find('\n').unwrap_or(resto_linha.len());
            let depois = &resto_linha[..fim];
            if a < linha.len() {
                if let Some(i) = depois.find(" de ") {
                    let m = depois[i + 4..].trim().trim_matches('"');
                    if let Some(canon) = modulo_padrao(m) {
                        return resposta_lista(nativas_do_espaco(canon));
                    }
                    if let Some(e) = gandr_padrao_gandr::modulo(m) {
                        return resposta_lista(c::exportacoes_embutidas(e));
                    }
                    if let Some(est) = estado(doc) {
                        let alvo = format!("{}.gandr", m.trim_end_matches(".gandr"));
                        if let Some(md) = est
                            .an
                            .modulos
                            .iter()
                            .find(|x| x.chave.replace('\\', "/").ends_with(&alvo))
                        {
                            return resposta_lista(exportados(est, &md.chave.clone()));
                        }
                    }
                }
                // ainda sem o `de`: o que os módulos embutidos têm, com o nome de cada um
                return resposta_lista(
                    gandr_padrao_gandr::MODULOS
                        .iter()
                        .flat_map(c::exportacoes_embutidas)
                        .collect(),
                );
            }
        }
    }

    let conserto = c::analise_consertada(s, doc, palavra, pos);
    let consertada = conserto.as_ref();

    // objeto.|
    if antes_palavra.ends_with('.') && !antes_palavra.ends_with("..") {
        let (membros, tipo) = completar_membro(s, doc, palavra, pos, consertada);
        let mut v: Vec<Json> = membros
            .into_iter()
            .enumerate()
            .map(|(i, j)| c::ordenado(j, c::DO_ARQUIVO, i))
            .collect();
        v.extend(c::posfixos(doc, palavra - 1, pos, tipo.as_ref(), snippets));
        let ini_expr = c::inicio_da_expressao(texto, palavra - 1);
        let est = consertada.or(estado(doc));
        let ini_e = est.map_or(ini_expr, |e| no_estado(e, texto, ini_expr));
        let esperado = c::tipo_esperado(s, doc, p, est, ini_expr, ini_e);
        c::pelo_tipo(&mut v, esperado.as_deref());
        c::fora_do_nivel(
            &mut v,
            c::nivel_de(estado(doc)),
            c::Onde::Membro(tipo.as_ref()),
        );
        return resposta_lista(v);
    }

    // nomes
    let mut v = Vec::new();
    let mut vistos = HashSet::new();
    let depois_de_novo = antes_palavra.trim_end().ends_with("novo");
    let depois_de_dois_pontos = c::lugar_de_tipo(texto, palavra);
    let est = consertada.or(estado(doc));
    // a análise pode ser de um texto um pouco mais velho (o servidor não
    // espera a nova para completar): as posições dela vêm de `no_estado`
    let palavra_e = est.map_or(palavra, |e| no_estado(e, texto, palavra));
    let pos_e = est.map_or(pos, |e| no_estado(e, texto, pos));
    if depois_do_pegue(antes_palavra) {
        // `pegue (erro: T) quando ...`: o filtro é o que mais cabe aqui
        let doc_q = "Só pega o erro quando a condição for verdadeira; se não, o erro segue para o próximo `pegue` (como o `when` do C#).";
        let j = item(
            "quando",
            14,
            Some("filtro do pegue".into()),
            Some(doc_q.into()),
        );
        vistos.insert("quando".to_string());
        v.push(c::ordenado(j, c::TIPO_EXATO, 0));
    }
    if !depois_de_novo && !depois_de_dois_pontos {
        v.extend(c::membros_a_gerar(doc, est, palavra, snippets));
        v.extend(c::variantes_no_caso(doc, est, palavra));
        v.extend(c::argumentos_nomeados(s, doc, p, palavra));
    }
    if let Some(est) = est {
        let principal = est.an.principal();
        for d in est.indice.visiveis(principal, palavra_e as u32) {
            if d.span.inicio as usize >= palavra_e && d.span.inicio as usize <= pos_e {
                continue; // a própria palavra sendo digitada
            }
            if matches!(d.especie, Especie::Variavel | Especie::Constante)
                && c::no_proprio_valor(est, d.span.fim as usize, palavra_e)
            {
                continue; // `var x = |`: o x ainda não existe
            }
            if depois_de_novo && !matches!(d.especie, Especie::Classe(_)) {
                continue;
            }
            // dentro de `Mapa`, a classe aninhada `Mapa.Ponto` é só `Ponto`
            let nome = match d.nome.rsplit_once('.') {
                Some((fora, curto))
                    if est.indice.decls.values().any(|f| {
                        f.nome == fora
                            && matches!(f.especie, Especie::Classe(_))
                            && (f.inteiro.inicio..=f.inteiro.fim).contains(&(palavra_e as u32))
                    }) =>
                {
                    curto
                }
                _ => &d.nome,
            };
            if vistos.insert(nome.to_string()) {
                let ini = d.span.inicio as usize;
                let (cat, dist) = match d.especie {
                    Especie::Variavel | Especie::Constante | Especie::Parametro
                        if ini < palavra_e && d.escopo.inicio > 0 =>
                    {
                        (c::LOCAL, palavra_e - ini)
                    }
                    _ => (c::DO_ARQUIVO, 0),
                };
                let j = item(nome, tipo_item(d.especie), tipo_util(&d.tipo), None);
                v.push(c::ordenado(j, cat, dist));
            }
        }
        for j in c::importados(est, depois_de_novo || depois_de_dois_pontos) {
            let n = j.obter("label").and_then(Json::texto).unwrap_or("");
            if vistos.insert(n.to_string()) {
                v.push(c::ordenado(j, c::DO_ARQUIVO, 0));
            }
        }
        for cl in &est.an.ctx.classes {
            if cl.eh_erro && cl.embutida && vistos.insert(cl.nome.clone()) {
                let j = item(&cl.nome, 7, Some("erro da linguagem".into()), None);
                v.push(c::ordenado(j, c::BIBLIOTECA, 1));
            }
            if !cl.eh_erro && cl.embutida && vistos.insert(cl.nome.clone()) {
                let j = item(&cl.nome, 7, Some("classe embutida".into()), None);
                v.push(c::ordenado(j, c::BIBLIOTECA, 0));
            }
        }
    }
    if depois_de_novo {
        c::fora_do_nivel(&mut v, c::nivel_de(estado(doc)), c::Onde::Nome);
        return resposta_lista(v);
    }
    if depois_de_dois_pontos {
        for t in TIPOS_BASICOS {
            if vistos.insert(t.to_string()) {
                let j = item(t, 25, Some("tipo".into()), None);
                v.push(c::ordenado(j, c::DO_ARQUIVO, 0));
            }
        }
        // tipos com tamanho do C#: logo depois dos tipos do Gandr
        for l in gandr_diagnosticos::numeros::LARGURAS {
            if vistos.insert(l.nome().to_string()) {
                let j = item(
                    l.nome(),
                    25,
                    Some(format!("tipo com tamanho: {}", l.tipo_gandr())),
                    Some(format!(
                        "`{}` do C#: {} bits, {}. No Gandr é um `{}` conferido: guardar um valor fora da faixa para o programa com E3026.",
                        l.nome(),
                        l.bits(),
                        l.faixa_escrita(),
                        l.tipo_gandr()
                    )),
                );
                v.push(c::ordenado(j, c::DO_ARQUIVO, 1));
            }
        }
        // as classes sem objeto nenhum para guardar não cabem num tipo, nem as funções
        v.retain(|j| {
            !matches!(
                j.obter("kind").and_then(Json::inteiro),
                Some(2 | 3 | 5 | 6 | 9 | 21)
            )
        });
        v.push(c::ordenado(item("funcao", 14, None, None), c::PALAVRA, 0));
        c::fora_do_nivel(&mut v, c::nivel_de(estado(doc)), c::Onde::Nome);
        return resposta_lista(v);
    }
    let digitado = &texto[palavra..pos];
    for n in NATIVAS.iter().filter(|n| !n.nome.contains('.')) {
        if vistos.insert(n.nome.to_string()) && letras_em_ordem(n.nome, digitado) {
            let (k, det) = if n.assinatura.starts_with(':') {
                (21, format!("{}{}", n.nome, n.assinatura))
            } else {
                (3, format!("{}{}", n.nome, n.assinatura))
            };
            let j = item(n.nome, k, Some(det), Some(n.descricao.to_string()));
            v.push(c::ordenado(j, c::BIBLIOTECA, 0));
        }
    }
    for e in gandr_semantica::nativas::ESPACOS {
        if vistos.insert(e.to_string()) {
            let j = item(e, 9, Some("espaço de nomes".into()), None);
            v.push(c::ordenado(j, c::QUALIFICADO, 0));
        }
    }
    for m in MODULOS_PADRAO {
        vistos.insert(m.to_string());
    }
    for pl in PALAVRAS {
        if vistos.insert(pl.to_string()) && letras_em_ordem(pl, digitado) {
            v.push(c::ordenado(item(pl, 14, None, None), c::PALAVRA, 0));
        }
    }
    v.extend(c::importaveis(s, doc, palavra, pos, &vistos));
    // só o que pode combinar com o que já foi digitado (as letras em ordem):
    // num projeto grande a lista inteira tem milhares de nomes, e o editor
    // filtra o resto sozinho conforme a palavra cresce
    if !digitado.is_empty() {
        v.retain(|j| {
            let r = j
                .obter("filterText")
                .or_else(|| j.obter("label"))
                .and_then(Json::texto)
                .unwrap_or("");
            letras_em_ordem(r, digitado)
        });
    }
    let esperado = c::tipo_esperado(s, doc, p, est, palavra, palavra_e);
    c::pelo_tipo(&mut v, esperado.as_deref());
    let nivel = c::nivel_de(estado(doc));
    c::fora_do_nivel(&mut v, nivel, c::Onde::Nome);
    let r = resposta_lista(v);
    match nivel {
        Some(n) => r.com(
            "gandr",
            Json::objeto().com(
                "foraDoNivel",
                Json::Lista(c::nomes_fora_do_nivel(n, PALAVRAS)),
            ),
        ),
        None => r,
    }
}

fn completar_membro(
    s: &Servidor,
    doc: &Documento,
    palavra: usize,
    pos: usize,
    consertada: Option<&Estado>,
) -> (Vec<Json>, Option<Tipo>) {
    let texto = &doc.texto;
    let ponto = palavra - 1;
    // nome simples antes do ponto
    let ini_nome = inicio_da_palavra(texto, ponto);
    let nome = &texto[ini_nome..ponto];
    let encadeado = texto[..ini_nome].ends_with('.');
    if !encadeado {
        if let Some(m) = modulo_padrao(nome) {
            let eh_variavel = estado(doc).is_some_and(|e| {
                e.indice
                    .visiveis(e.an.principal(), no_estado(e, texto, palavra) as u32)
                    .iter()
                    .any(|d| d.nome == nome)
            });
            if !eh_variavel {
                return (nativas_do_espaco(m), None);
            }
        }
    }
    // o tipo do objeto pelos nomes da análise que já existe (a mais nova,
    // mesmo que de um texto um pouco mais velho, e a última sem erro de
    // sintaxe): responde sem analisar o arquivo de novo
    for est in [consertada, doc.estado.as_deref(), doc.bom.as_deref()]
        .into_iter()
        .flatten()
    {
        if let Some(r) = membros_pela_analise(est, texto, ponto) {
            return r;
        }
    }
    // análise com um nome de mentira no lugar da palavra: dá o tipo exato do objeto
    let mut t2 = String::with_capacity(texto.len() + 20);
    t2.push_str(&texto[..palavra]);
    t2.push_str("__completar");
    t2.push_str(&texto[pos..]);
    let nova;
    let est2 = match consertada {
        // o texto consertado já tem o nome de mentira neste lugar
        Some(e) => e,
        None => {
            nova = s.analisar_texto(doc, &t2);
            &nova
        }
    };
    let mut visto: Option<Tipo> = None;
    if let Some(t) = est2.indice.receptores.get(&(palavra as u32)) {
        if !matches!(t, Tipo::Erro) {
            visto = Some(t.clone());
            let v = membros_do_tipo(est2, t, palavra);
            if !v.is_empty() {
                return (v, visto);
            }
        }
    }
    // módulo do usuário importado inteiro
    for est in [Some(est2), estado(doc)].into_iter().flatten() {
        let principal = est.an.principal();
        if let Some(d) = est
            .indice
            .visiveis(principal, no_estado(est, texto, palavra) as u32)
            .into_iter()
            .find(|d| d.nome == nome)
        {
            if d.especie == Especie::Modulo {
                if let Some(chave) = est.indice.apelidos.get(&d.span.inicio) {
                    return (exportados(est, chave), None);
                }
            }
            if let Some(t) = &d.tipo {
                let v = membros_do_tipo(est, t, no_estado(est, texto, palavra));
                if !v.is_empty() {
                    return (v, Some(t.clone()));
                }
            }
        }
    }
    (Vec::new(), visto)
}

/// Posição no texto que a análise `est` viu correspondente a `pos` no texto
/// atual: igual antes do trecho mudado, deslocada depois dele e o começo do
/// trecho dentro dele.
pub(super) fn no_estado(est: &Estado, atual: &str, pos: usize) -> usize {
    let velho = est.texto.as_bytes();
    let novo = atual.as_bytes();
    if velho.len() == novo.len() && velho == novo {
        return pos;
    }
    let prefixo = velho.iter().zip(novo).take_while(|(a, b)| a == b).count();
    if pos <= prefixo {
        return pos;
    }
    let max_sufixo = velho.len().min(novo.len()) - prefixo;
    let sufixo = velho
        .iter()
        .rev()
        .zip(novo.iter().rev())
        .take(max_sufixo)
        .take_while(|(a, b)| a == b)
        .count();
    if pos >= novo.len() - sufixo {
        pos + velho.len() - novo.len()
    } else {
        prefixo
    }
}

/// Os pedaços de `a.b(x)[i].c`: o nome de cada um e os `(` e `[` depois dele.
fn pedacos_da_expressao(expr: &str) -> Option<Vec<(&str, Vec<u8>)>> {
    let b = expr.as_bytes();
    let mut v = Vec::new();
    let mut i = 0;
    loop {
        let ini = i;
        while i < b.len() && (b[i] == b'_' || b[i].is_ascii_alphanumeric() || b[i] >= 0x80) {
            i += 1;
        }
        if i == ini {
            return None;
        }
        let nome = &expr[ini..i];
        let mut sufixos = Vec::new();
        while i < b.len() && matches!(b[i], b'(' | b'[') {
            sufixos.push(b[i]);
            let mut nivel = 0i32;
            loop {
                match b.get(i)? {
                    b'(' | b'[' => nivel += 1,
                    b')' | b']' => nivel -= 1,
                    b'"' => {
                        i += 1;
                        while *b.get(i)? != b'"' {
                            i += 1;
                        }
                    }
                    _ => {}
                }
                i += 1;
                if nivel == 0 {
                    break;
                }
            }
        }
        v.push((nome, sufixos));
        if i < b.len() && matches!(b[i], b'?' | b'!') {
            i += 1;
        }
        if i == b.len() {
            return Some(v);
        }
        if b[i] != b'.' {
            return None;
        }
        i += 1;
    }
}

/// O tipo depois de chamar (`(`) ou indexar (`[`).
fn depois_do_sufixo(t: Tipo, s: u8) -> Option<Tipo> {
    let t = match t {
        Tipo::Opcional(t) => *t,
        t => t,
    };
    match (s, t) {
        (b'(', Tipo::Funcao(_, r)) => Some(*r),
        (b'(', Tipo::Classe(rc)) => Some(Tipo::Objeto(rc)),
        (b'[', Tipo::Vetor(e)) => Some(*e),
        (b'[', Tipo::Dicionario(_, v)) => Some(*v),
        (b'[', Tipo::Texto) => Some(Tipo::Caractere),
        _ => None,
    }
}

/// O tipo escrito numa assinatura da biblioteca (`texto[]`, `inteiro?`). `T` é o
/// elemento do vetor (ou o valor do dicionário) e `K` a chave.
fn tipo_escrito(s: &str, base: Option<&Tipo>) -> Option<Tipo> {
    let s = s.trim();
    if let Some(r) = s.strip_suffix("[]") {
        return Some(Tipo::Vetor(Box::new(
            tipo_escrito(r, base).unwrap_or(Tipo::Qualquer),
        )));
    }
    if let Some(r) = s.strip_suffix('?') {
        return Some(Tipo::Opcional(Box::new(tipo_escrito(r, base)?)));
    }
    Some(match s {
        "texto" => Tipo::Texto,
        "inteiro" => Tipo::Inteiro,
        "real" => Tipo::Real,
        "logico" => Tipo::Logico,
        "caractere" => Tipo::Caractere,
        "intervalo" => Tipo::Intervalo,
        "T" | "V" => match base? {
            Tipo::Vetor(e) | Tipo::Conjunto(e) | Tipo::Dicionario(_, e) => (**e).clone(),
            _ => return None,
        },
        "K" => match base? {
            Tipo::Dicionario(k, _) => (**k).clone(),
            _ => return None,
        },
        _ => return None,
    })
}

/// O que devolve uma função ou um método da biblioteca com esta assinatura.
fn retorno_escrito(assinatura: &str, base: Option<&Tipo>) -> Option<Tipo> {
    let i = assinatura.rfind("): ")?;
    tipo_escrito(&assinatura[i + 3..], base)
}

/// A classe em volta da posição: pelos trechos da análise ou, num programa pela
/// metade, pelo cabeçalho da chave que ainda está aberta.
fn tipo_da_classe_em_volta(est: &Estado, texto: &str, pos: usize) -> Option<Tipo> {
    let ctx = &est.an.ctx;
    let id = match super::completar::classe_do_metodo(texto, pos)
        .and_then(|n| super::indice::classe_por_nome(ctx, &n))
    {
        Some(id) => id,
        None => *classes_em(est, no_estado(est, texto, pos)).first()?,
    };
    let global = ctx.classes.get(id as usize)?.global;
    match &ctx.globais.get(global as usize)?.tipo {
        Tipo::Classe(rc) | Tipo::Objeto(rc) => Some(Tipo::Objeto(rc.clone())),
        _ => None,
    }
}

/// A classe como valor (`Conta.total`), pelo nome.
fn tipo_da_classe(ctx: &gandr_semantica::Contexto, nome: &str) -> Option<Tipo> {
    let id = super::indice::classe_por_nome(ctx, nome)?;
    let global = ctx.classes.get(id as usize)?.global;
    match &ctx.globais.get(global as usize)?.tipo {
        t @ Tipo::Classe(rc) if rc.id == id => Some(t.clone()),
        _ => None,
    }
}

/// O tipo de `a.b(x)[i]`, seguindo os nomes que a análise conhece, sem analisar
/// de novo. `None` quando a expressão foge do que dá para seguir assim.
pub(super) fn tipo_da_expressao(est: &Estado, texto: &str, ini: usize, fim: usize) -> Option<Tipo> {
    let expr = texto.get(ini..fim)?;
    if expr.len() > 1 && expr.starts_with('"') && expr[1..].find('"') == Some(expr.len() - 2) {
        return Some(Tipo::Texto);
    }
    let pedacos = pedacos_da_expressao(expr)?;
    let pos_e = no_estado(est, texto, ini) as u32;
    let principal = est.an.principal();
    let ctx = &est.an.ctx;
    let (primeiro, sufixos) = pedacos.first()?;
    let mut resto = &pedacos[1..];
    let mut t = if *primeiro == "isto" {
        tipo_da_classe_em_volta(est, texto, ini)?
    } else if *primeiro == "super" {
        let Tipo::Objeto(rc) = tipo_da_classe_em_volta(est, texto, ini)? else {
            return None;
        };
        Tipo::Objeto(ctx.classes.get(rc.id as usize)?.pai.clone()?)
    } else if let Some(d) = est
        .indice
        .visiveis(principal, pos_e)
        .into_iter()
        .find(|d| d.nome == *primeiro)
    {
        if d.especie == Especie::Modulo {
            return None;
        }
        match &d.tipo {
            Some(t) => t.clone(),
            None => tipo_da_classe(ctx, &d.nome)?,
        }
    } else if let Some(t) = tipo_da_classe(ctx, primeiro) {
        t
    } else {
        // função da biblioteca: `leia()`, `leia.inteiro()`, `aleatorio.escolher(v)`
        let (nome, chamada) = match (sufixos.is_empty(), resto.split_first()) {
            (true, Some(((m, s), r))) => {
                resto = r;
                (format!("{}.{m}", modulo_padrao(primeiro)?), s)
            }
            _ => (sem_acentos(primeiro), sufixos),
        };
        let n = NATIVAS.iter().find(|n| n.nome == nome)?;
        let (_, outros) = chamada.split_first().filter(|(c, _)| **c == b'(')?;
        let mut t = retorno_escrito(n.assinatura, None)?;
        for s in outros {
            t = depois_do_sufixo(t, *s)?;
        }
        return tipo_dos_pedacos(ctx, t, resto);
    };
    for s in sufixos {
        t = depois_do_sufixo(t, *s)?;
    }
    tipo_dos_pedacos(ctx, t, resto)
}

fn tipo_dos_pedacos(
    ctx: &gandr_semantica::Contexto,
    mut t: Tipo,
    pedacos: &[(&str, Vec<u8>)],
) -> Option<Tipo> {
    for (nome, sufixos) in pedacos {
        let base = match t {
            Tipo::Opcional(t) => *t,
            t => t,
        };
        let mut sufixos = sufixos.as_slice();
        t = match membro_do_tipo(ctx, &base, nome) {
            Some((_, _, tm, _, _)) => tm,
            None => {
                let m = metodos_de(receptor_de(&base)?).find(|m| m.nome == sem_acentos(nome))?;
                let (_, outros) = sufixos.split_first().filter(|(c, _)| **c == b'(')?;
                sufixos = outros;
                retorno_escrito(m.assinatura, Some(&base))?
            }
        };
        for s in sufixos {
            t = depois_do_sufixo(t, *s)?;
        }
    }
    Some(ctx.resolver(&t))
}

/// Membros para `expressão.` a partir dos nomes que a análise conhece, sem
/// analisar de novo. `None` quando a expressão foge do que dá para seguir
/// assim (o autocompletar então analisa o texto de verdade).
fn membros_pela_analise(
    est: &Estado,
    texto: &str,
    ponto: usize,
) -> Option<(Vec<Json>, Option<Tipo>)> {
    let ini = super::completar::inicio_da_expressao(texto, ponto);
    let expr = texto.get(ini..ponto)?;
    let pos_e = no_estado(est, texto, ini);
    if expr.chars().all(eh_letra) {
        let modulo = est
            .indice
            .visiveis(est.an.principal(), pos_e as u32)
            .into_iter()
            .find(|d| d.nome == expr && d.especie == Especie::Modulo);
        if let Some(d) = modulo {
            let chave = est.indice.apelidos.get(&d.span.inicio)?;
            return Some((exportados(est, chave), None));
        }
    }
    let t = tipo_da_expressao(est, texto, ini, ponto)?;
    if matches!(
        t,
        Tipo::Generico(..) | Tipo::Var(_) | Tipo::Erro | Tipo::Qualquer | Tipo::Nulo | Tipo::Nunca
    ) {
        return None;
    }
    let mut ver_de = pos_e;
    if expr == "isto" || expr == "super" {
        // numa classe ainda sem o `}`, a posição pode ficar fora do trecho dela: o
        // último lugar dela diz o que é privado e já se pode usar
        if let Some(Tipo::Objeto(dona)) = tipo_da_classe_em_volta(est, texto, ini) {
            let span = est.an.ctx.classes[dona.id as usize].span;
            let fim = est
                .indice
                .decls
                .values()
                .find(|d| {
                    matches!(d.especie, Especie::Classe(_)) && (d.span == span || d.inteiro == span)
                })
                .map(|d| d.inteiro.fim as usize);
            ver_de = fim.map_or(pos_e, |f| f.min(pos_e));
        }
    }
    let mut v = membros_do_tipo(est, &t, ver_de);
    if expr == "super" {
        // antes do resto: é a primeira linha do construtor da filha
        if let Tipo::Objeto(rc) = &t {
            if let Some(c) = est
                .an
                .ctx
                .classes
                .get(rc.id as usize)
                .and_then(|c| c.construtor.as_ref())
            {
                let sig = format!("construtor{}", assinatura_de(&c.sig));
                v.insert(0, item("construtor", 2, Some(sig), None));
            }
        }
        v.retain(|j| j.obter("kind").and_then(Json::inteiro) == Some(2));
    }
    if v.is_empty() {
        return None;
    }
    Some((v, Some(t)))
}

// ----- ajuda de assinatura ---------------------------------------------------------------

/// Chamada aberta na posição: (posição do `(`, número de vírgulas antes do cursor).
fn chamada_aberta(texto: &str, pos: usize) -> Option<(usize, usize)> {
    let (c, p, virgulas) = *pilha_aberta(texto, pos).last()?;
    (c == b'(').then_some((p, virgulas))
}

/// Parênteses, colchetes e chaves abertos antes da posição, fora de textos e
/// comentários: (caractere, posição, vírgulas dentro dele).
pub(super) fn pilha_aberta(texto: &str, pos: usize) -> Vec<(u8, usize, usize)> {
    let b = texto.as_bytes();
    let pos = pos.min(b.len());
    let mut pilha: Vec<(u8, usize, usize)> = Vec::new();
    let mut i = 0;
    while i < pos {
        let c = b[i];
        match c {
            b'/' if b.get(i + 1) == Some(&b'/') => {
                while i < pos && b[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                let mut nivel = 0;
                while i < pos {
                    if b[i] == b'/' && b.get(i + 1) == Some(&b'*') {
                        nivel += 1;
                        i += 2;
                        continue;
                    }
                    if b[i] == b'*' && b.get(i + 1) == Some(&b'/') {
                        nivel -= 1;
                        i += 2;
                        if nivel == 0 {
                            break;
                        }
                        continue;
                    }
                    i += 1;
                }
                continue;
            }
            b'"' => {
                i += 1;
                while i < pos && b[i] != b'"' && b[i] != b'\n' {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'`' => {
                i += 1;
                while i < pos && b[i] != b'`' && b[i] != b'\n' {
                    i += 1;
                }
            }
            b'(' | b'[' | b'{' => pilha.push((c, i, 0)),
            b')' | b']' | b'}' => {
                pilha.pop();
            }
            b',' => {
                if let Some(t) = pilha.last_mut() {
                    t.2 += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    pilha
}

/// Divide `(a: T, b: U = nulo): R` em parâmetros e retorno.
fn partes_da_assinatura(a: &str) -> (Vec<String>, String) {
    let a = a.trim();
    let Some(corpo) = a.strip_prefix('(') else {
        return (Vec::new(), String::new());
    };
    let mut nivel = 0i32;
    let mut atual = String::new();
    let mut params = Vec::new();
    let mut resto = "";
    for (i, c) in corpo.char_indices() {
        match c {
            '(' | '[' | '<' => nivel += 1,
            ']' | '>' => nivel -= 1,
            ')' if nivel == 0 => {
                resto = &corpo[i + 1..];
                break;
            }
            ')' => nivel -= 1,
            ',' if nivel == 0 => {
                params.push(atual.trim().to_string());
                atual.clear();
                continue;
            }
            _ => {}
        }
        atual.push(c);
    }
    if !atual.trim().is_empty() {
        params.push(atual.trim().to_string());
    }
    let retorno = resto.trim().trim_start_matches(':').trim().to_string();
    (params, retorno)
}

fn assinatura_json(
    nome: &str,
    assin: &str,
    doc: Option<&str>,
    ativo: usize,
    variadico: bool,
) -> Json {
    let (params, retorno) = partes_da_assinatura(assin);
    let rotulo = if retorno.is_empty() {
        format!("{nome}({})", params.join(", "))
    } else {
        format!("{nome}({}): {retorno}", params.join(", "))
    };
    let ativo = if variadico && !params.is_empty() {
        ativo.min(params.len() - 1)
    } else {
        ativo
    };
    let mut j = Json::objeto().com("label", rotulo).com(
        "parameters",
        Json::Lista(
            params
                .iter()
                .map(|p| Json::objeto().com("label", p.as_str()))
                .collect(),
        ),
    );
    if let Some(d) = doc {
        j = j.com(
            "documentation",
            Json::objeto().com("kind", "markdown").com("value", d),
        );
    }
    Json::objeto()
        .com("signatures", Json::Lista(vec![j]))
        .com("activeSignature", 0)
        .com("activeParameter", ativo)
}

pub fn assinatura(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let pos = posicao(doc, p);
    let texto = &doc.texto;
    let Some((paren, ativo)) = chamada_aberta(texto, pos) else {
        return Ok(Json::Nulo);
    };
    let fim_nome = texto[..paren].trim_end().len();
    let ini_nome = inicio_da_palavra(texto, fim_nome);
    let nome = &texto[ini_nome..fim_nome];
    if nome.is_empty() {
        return Ok(Json::Nulo);
    }
    let antes = texto[..ini_nome].trim_end();
    let est = estado(doc);
    // o nome já analisado: a ocorrência diz exatamente o que é chamado
    if let Some(est) = est {
        if let Some(o) = est.indice.no_ponto(ini_nome as u32) {
            if let Some(r) = assinatura_do_alvo(est, &o.alvo, nome, ativo) {
                return Ok(r);
            }
        }
    }
    // novo Classe(
    if antes.ends_with("novo") {
        if let Some(est) = est {
            if let Some(c) = classe_por_nome(&est.an.ctx, nome) {
                let info = &est.an.ctx.classes[c as usize];
                return Ok(assinaturas_json(nome, &construtores_de(info), None, ativo));
            }
        }
        return Ok(Json::Nulo);
    }
    // objeto.metodo(
    if texto[..ini_nome].ends_with('.') {
        let fim_obj = ini_nome - 1;
        let ini_obj = inicio_da_palavra(texto, fim_obj);
        let obj = &texto[ini_obj..fim_obj];
        if let Some(m) = modulo_padrao(obj) {
            let alvo = sem_acentos(&format!("{m}.{nome}"));
            if let Some(n) = NATIVAS.iter().find(|n| sem_acentos(n.nome) == alvo) {
                return Ok(assinatura_json(
                    nome,
                    n.assinatura,
                    Some(n.descricao),
                    ativo,
                    n.variadico.is_some(),
                ));
            }
        }
        let Some(est) = est else {
            return Ok(Json::Nulo);
        };
        // tipo do objeto: pela análise (se a chamada já estava lá) ou pela variável
        let mut tipo = est.indice.receptores.get(&(ini_nome as u32)).cloned();
        if tipo.is_none() {
            tipo = est
                .indice
                .visiveis(est.an.principal(), ini_nome as u32)
                .into_iter()
                .find(|d| d.nome == obj)
                .and_then(|d| d.tipo.clone());
            if obj == "isto" {
                tipo = tipo_de_isto(est, ini_nome as u32);
            }
        }
        let Some(t) = tipo else { return Ok(Json::Nulo) };
        if let Some((span, _, tm, _, _)) = membro_do_tipo(&est.an.ctx, &t, nome) {
            let doc_m = est.indice.decls.get(&span.inicio).and_then(|d| {
                let m = &est.an.modulos[d.modulo];
                comentario_doc(
                    &m.fonte.texto,
                    d.inteiro.inicio.saturating_sub(m.base) as usize,
                )
            });
            let versoes: Vec<String> = metodo_info(&est.an.ctx, &t, nome)
                .iter()
                .map(assinatura_de)
                .collect();
            if !versoes.is_empty() {
                return Ok(assinaturas_json(nome, &versoes, doc_m.as_deref(), ativo));
            }
            let _ = tm;
            return Ok(Json::Nulo);
        }
        if let Some(r) = receptor_de(&t) {
            if let Some(i) = gandr_semantica::metodo_por_nome(r, nome) {
                let m = &METODOS[i];
                return Ok(assinatura_json(
                    nome,
                    m.assinatura,
                    Some(m.descricao),
                    ativo,
                    m.variadico.is_some(),
                ));
            }
        }
        return Ok(Json::Nulo);
    }
    // função do usuário
    if let Some(est) = est {
        if let Some(d) = est
            .indice
            .visiveis(est.an.principal(), ini_nome as u32)
            .into_iter()
            .find(|d| d.nome == nome && d.especie == Especie::Funcao)
        {
            let m = &est.an.modulos[d.modulo];
            let ini = d.inteiro.inicio.saturating_sub(m.base) as usize;
            let fim = (d.inteiro.fim.saturating_sub(m.base) as usize).min(m.fonte.texto.len());
            let cab = cabecalho(&m.fonte.texto[ini..fim]);
            if let Some(a) = cab.find('(') {
                let doc_f = comentario_doc(&m.fonte.texto, ini);
                return Ok(assinatura_json(
                    nome,
                    &cab[a..],
                    doc_f.as_deref(),
                    ativo,
                    false,
                ));
            }
        }
        if let Some(c) = classe_por_nome(&est.an.ctx, nome) {
            let info = &est.an.ctx.classes[c as usize];
            if let Some(m) = &info.construtor {
                return Ok(assinatura_json(
                    nome,
                    &assinatura_de(&m.sig),
                    None,
                    ativo,
                    false,
                ));
            }
        }
    }
    // o mesmo nome noutro ponto do arquivo (num `importar`, por exemplo)
    if let Some(est) = est {
        let achado = est
            .indice
            .ocorrencias
            .iter()
            .filter(|o| (o.span.fim as usize) <= texto.len() && matches!(o.alvo, Alvo::Decl(_)))
            .filter(|o| texto.get(o.span.inicio as usize..o.span.fim as usize) == Some(nome))
            .min_by_key(|o| (o.span.inicio as i64 - ini_nome as i64).abs());
        if let Some(o) = achado {
            if let Some(r) = assinatura_do_alvo(est, &o.alvo, nome, ativo) {
                return Ok(r);
            }
        }
    }
    if let Some(i) = gandr_semantica::nativa_por_nome(nome) {
        let n = &NATIVAS[i];
        if !n.assinatura.starts_with(':') {
            return Ok(assinatura_json(
                n.nome,
                n.assinatura,
                Some(n.descricao),
                ativo,
                n.variadico.is_some(),
            ));
        }
    }
    Ok(Json::Nulo)
}

/// Várias versões (sobrecarga): uma assinatura para cada, com a ativa sendo a primeira
/// que ainda aceita o parâmetro em que o cursor está.
fn assinaturas_json(nome: &str, assins: &[String], doc: Option<&str>, ativo: usize) -> Json {
    if assins.len() <= 1 {
        let a = assins.first().map(String::as_str).unwrap_or("()");
        return assinatura_json(nome, a, doc, ativo, false);
    }
    let mut lista = Vec::new();
    let mut ativa = None;
    for (i, a) in assins.iter().enumerate() {
        let (params, retorno) = partes_da_assinatura(a);
        if ativa.is_none() && (params.len() > ativo || (ativo == 0 && params.is_empty())) {
            ativa = Some(i);
        }
        let rotulo = if retorno.is_empty() {
            format!("{nome}({})", params.join(", "))
        } else {
            format!("{nome}({}): {retorno}", params.join(", "))
        };
        let mut j = Json::objeto().com("label", rotulo).com(
            "parameters",
            Json::Lista(
                params
                    .iter()
                    .map(|p| Json::objeto().com("label", p.as_str()))
                    .collect(),
            ),
        );
        if let Some(d) = doc {
            j = j.com(
                "documentation",
                Json::objeto().com("kind", "markdown").com("value", d),
            );
        }
        lista.push(j);
    }
    Json::objeto()
        .com("signatures", Json::Lista(lista))
        .com("activeSignature", ativa.unwrap_or(0))
        .com("activeParameter", ativo)
}

/// As assinaturas de todos os construtores da classe, na ordem em que foram declarados.
fn construtores_de(info: &gandr_semantica::InfoClasse) -> Vec<String> {
    let mut v: Vec<String> = info
        .construtor
        .iter()
        .chain(info.outros_construtores.iter())
        .map(|m| assinatura_de(&m.sig))
        .collect();
    if v.is_empty() {
        v.push("()".into());
    }
    v
}

fn assinatura_do_alvo(est: &Estado, alvo: &Alvo, nome: &str, ativo: usize) -> Option<Json> {
    match alvo {
        Alvo::Nativa(i) => {
            let n = NATIVAS.get(*i)?;
            if n.assinatura.starts_with(':') {
                return None;
            }
            Some(assinatura_json(
                nome,
                n.assinatura,
                Some(n.descricao),
                ativo,
                n.variadico.is_some(),
            ))
        }
        Alvo::MetodoNativo(i) => {
            let m = METODOS.get(*i)?;
            Some(assinatura_json(
                nome,
                m.assinatura,
                Some(m.descricao),
                ativo,
                m.variadico.is_some(),
            ))
        }
        Alvo::Decl(p) => {
            let d = est.indice.decls.get(p)?;
            let m = &est.an.modulos[d.modulo];
            let texto = &m.fonte.texto;
            let ini = d.inteiro.inicio.saturating_sub(m.base) as usize;
            let fim = (d.inteiro.fim.saturating_sub(m.base) as usize).min(texto.len());
            let doc = comentario_doc(texto, ini);
            match d.especie {
                Especie::Metodo | Especie::Construtor => {
                    let versoes = versoes_na_classe(est, d.inteiro.inicio, &d.nome, d.especie);
                    if versoes.len() > 1 {
                        return Some(assinaturas_json(nome, &versoes, doc.as_deref(), ativo));
                    }
                    let cab = cabecalho(texto.get(ini..fim)?);
                    let a = cab.find('(')?;
                    Some(assinatura_json(
                        nome,
                        &cab[a..],
                        doc.as_deref(),
                        ativo,
                        false,
                    ))
                }
                Especie::Funcao => {
                    let cab = cabecalho(texto.get(ini..fim)?);
                    let a = cab.find('(')?;
                    Some(assinatura_json(
                        nome,
                        &cab[a..],
                        doc.as_deref(),
                        ativo,
                        false,
                    ))
                }
                Especie::Classe(_) => {
                    let c = classe_por_nome(&est.an.ctx, &d.nome)?;
                    let info = &est.an.ctx.classes[c as usize];
                    Some(assinaturas_json(
                        nome,
                        &construtores_de(info),
                        doc.as_deref(),
                        ativo,
                    ))
                }
                _ => match &d.tipo {
                    // variável que guarda uma função
                    Some(Tipo::Funcao(ps, r)) => {
                        let ps: Vec<String> = ps.iter().map(|t| t.to_string()).collect();
                        let a = format!("({}): {r}", ps.join(", "));
                        Some(assinatura_json(nome, &a, None, ativo, false))
                    }
                    _ => None,
                },
            }
        }
        _ => None,
    }
}

fn tipo_de_isto(est: &Estado, pos: u32) -> Option<Tipo> {
    // a classe cujo corpo contém a posição
    est.indice
        .decls
        .values()
        .filter(|d| {
            matches!(d.especie, Especie::Classe(_))
                && d.inteiro.inicio <= pos
                && pos <= d.inteiro.fim
        })
        .max_by_key(|d| d.inteiro.inicio)
        .and_then(|d| classe_por_nome(&est.an.ctx, &d.nome))
        .map(|c| est.an.ctx.tipo_objeto(c))
}

/// Todas as versões do método (mais de uma quando ele é sobrecarregado).
fn metodo_info(
    ctx: &gandr_semantica::Contexto,
    t: &Tipo,
    nome: &str,
) -> Vec<gandr_semantica::Assinatura> {
    let (lista, estatico) = match t {
        Tipo::Objeto(rc) => match ctx.classes.get(rc.id as usize) {
            Some(c) => (c, false),
            None => return Vec::new(),
        },
        Tipo::Classe(rc) => match ctx.classes.get(rc.id as usize) {
            Some(c) => (c, true),
            None => return Vec::new(),
        },
        _ => return Vec::new(),
    };
    let ms = if estatico {
        &lista.metodos_estaticos
    } else {
        &lista.metodos
    };
    ms.iter()
        .filter(|m| m.nome == nome || sem_acentos(&m.nome) == sem_acentos(nome))
        .map(|m| (*m.sig).clone())
        .collect()
}

/// As versões de um método ou construtor declarado dentro de uma classe.
fn versoes_na_classe(est: &Estado, pos: u32, nome: &str, especie: Especie) -> Vec<String> {
    let Some(Tipo::Objeto(rc)) = tipo_de_isto(est, pos) else {
        return Vec::new();
    };
    let Some(info) = est.an.ctx.classes.get(rc.id as usize) else {
        return Vec::new();
    };
    if especie == Especie::Construtor {
        return construtores_de(info);
    }
    let alvo = sem_acentos(nome);
    let de_instancia: Vec<String> = info
        .metodos
        .iter()
        .filter(|m| sem_acentos(&m.nome) == alvo)
        .map(|m| assinatura_de(&m.sig))
        .collect();
    if !de_instancia.is_empty() {
        return de_instancia;
    }
    info.metodos_estaticos
        .iter()
        .filter(|m| sem_acentos(&m.nome) == alvo)
        .map(|m| assinatura_de(&m.sig))
        .collect()
}

fn assinatura_de(a: &gandr_semantica::Assinatura) -> String {
    let ps: Vec<String> = a
        .params
        .iter()
        .map(|p| {
            if p.opcional {
                format!("{}: {} = …", p.nome, p.tipo)
            } else {
                format!("{}: {}", p.nome, p.tipo)
            }
        })
        .collect();
    if matches!(a.retorno, Tipo::Vazio) {
        format!("({})", ps.join(", "))
    } else {
        format!("({}): {}", ps.join(", "), a.retorno)
    }
}

// ----- símbolos do documento -------------------------------------------------------------

fn simbolo(
    doc: &Documento,
    nome: &str,
    detalhe: Option<String>,
    tipo: i64,
    todo: Span,
    sel: Span,
    filhos: Vec<Json>,
) -> Json {
    let todo = todo.juntar(sel);
    let mut j = Json::objeto()
        .com("name", nome)
        .com("kind", tipo)
        .com(
            "range",
            doc.linhas
                .json_intervalo(&doc.texto, todo.inicio as usize, todo.fim as usize),
        )
        .com(
            "selectionRange",
            doc.linhas
                .json_intervalo(&doc.texto, sel.inicio as usize, sel.fim as usize),
        );
    if let Some(d) = detalhe {
        j = j.com("detail", d);
    }
    if !filhos.is_empty() {
        j = j.com("children", Json::Lista(filhos));
    }
    j
}

pub fn simbolos(_s: &Servidor, doc: &Documento, _p: &Json) -> Resposta {
    let Some(est) = estado(doc) else {
        return Ok(Json::Lista(Vec::new()));
    };
    let m = &est.an.modulos[est.an.principal()];
    let tipo_de = |id: Id| est.indice_tipo(id);
    let mut v = Vec::new();
    for i in &m.arvore.instrucoes {
        let mut i = i;
        while let InstrK::Exportar(d) = &i.tipo {
            i = d;
        }
        match &i.tipo {
            InstrK::Funcao(f) => {
                if let Some(n) = &f.nome {
                    let det = doc
                        .texto
                        .get(f.span.inicio as usize..f.span.fim as usize)
                        .map(cabecalho);
                    v.push(simbolo(doc, &n.nome, det, 12, i.span, n.span, Vec::new()));
                }
            }
            InstrK::Var {
                alvo, constante, ..
            } => {
                for d in alvo.nomes() {
                    let k = if *constante { 14 } else { 13 };
                    v.push(simbolo(
                        doc,
                        &d.nome,
                        tipo_de(d.id),
                        k,
                        i.span,
                        d.span,
                        Vec::new(),
                    ));
                }
            }
            InstrK::Classe(c) if c.externa.is_none() => {
                let todas = classes_do_modulo(&m.arvore.instrucoes);
                v.push(simbolo_classe(doc, &todas, c, i.span, &tipo_de));
            }
            _ => {}
        }
    }
    Ok(Json::Lista(v))
}

/// As classes do módulo com o trecho da declaração (a aninhada fica no nível de cima da árvore,
/// com `externa` apontando a de fora).
fn classes_do_modulo(instrucoes: &[Instr]) -> Vec<(&Classe, Span)> {
    let mut v = Vec::new();
    for i in instrucoes {
        let mut i = i;
        while let InstrK::Exportar(d) = &i.tipo {
            i = d;
        }
        if let InstrK::Classe(c) = &i.tipo {
            v.push((&**c, i.span));
        }
    }
    v
}

/// O símbolo de uma classe com os membros e as classes aninhadas como filhos.
fn simbolo_classe(
    doc: &Documento,
    todas: &[(&Classe, Span)],
    c: &Classe,
    span: Span,
    tipo_de: &dyn Fn(Id) -> Option<String>,
) -> Json {
    let mut filhos = Vec::new();
    for va in &c.variantes {
        filhos.push(simbolo(
            doc,
            &va.nome.nome,
            None,
            22,
            va.nome.span,
            va.nome.span,
            Vec::new(),
        ));
    }
    for mb in &c.membros {
        match &mb.k {
            MembroK::Campo { decl, .. } => {
                let det = match &mb.acessores {
                    Some(a) => {
                        let t = tipo_de(decl.id).unwrap_or_default();
                        let d = match a.definir {
                            None => "obter".to_string(),
                            Some(Visibilidade::Publico) => "obter, definir".to_string(),
                            Some(w) => format!("obter, definir {}", w.nome()),
                        };
                        Some(format!("{t} {{{d}}}").trim_start().to_string())
                    }
                    None => tipo_de(decl.id),
                };
                let k = if mb.acessores.is_some() { 7 } else { 8 };
                filhos.push(simbolo(
                    doc,
                    &decl.nome,
                    det,
                    k,
                    mb.span,
                    decl.span,
                    Vec::new(),
                ));
            }
            MembroK::Metodo { tipo, funcao, .. } => {
                if let Some(n) = &funcao.nome {
                    let k = if *tipo == TipoMetodo::Construtor {
                        9
                    } else {
                        6
                    };
                    let det = doc
                        .texto
                        .get(funcao.span.inicio as usize..funcao.span.fim as usize)
                        .map(cabecalho);
                    filhos.push(simbolo(doc, &n.nome, det, k, mb.span, n.span, Vec::new()));
                }
            }
        }
    }
    for (a, sp) in todas {
        if a.externa.as_deref() == Some(c.nome.nome.as_str()) {
            filhos.push(simbolo_classe(doc, todas, a, *sp, tipo_de));
        }
    }
    let k = match c.tipo {
        TipoClasse::Interface => 11,
        TipoClasse::Enumeracao => 10,
        TipoClasse::Registro => 23,
        _ => 5,
    };
    let det = if c.estatica {
        format!("estática {}", c.tipo.nome())
    } else {
        c.tipo.nome().to_string()
    };
    simbolo(doc, c.nome_curto(), Some(det), k, span, c.nome.span, filhos)
}

impl Estado {
    fn indice_tipo(&self, id: Id) -> Option<String> {
        let a = self.an.analises.get(self.an.principal())?.as_ref()?;
        tipo_util(&a.tipos_decl.get(&id).map(|t| self.an.ctx.resolver(t)))
    }
}

// ----- formatação -------------------------------------------------------------------------

pub fn formatar(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    if doc.idioma != super::Idioma::Gandr {
        return Ok(Json::Nulo);
    }
    let tab = p
        .obter("options")
        .and_then(|o| o.obter("tabSize"))
        .and_then(Json::inteiro)
        .filter(|n| (1..=16).contains(n))
        .unwrap_or(4) as usize;
    let opcoes = gandr_formatador::Opcoes {
        indentacao: tab,
        ..Default::default()
    };
    match gandr_formatador::formatar_com(&doc.texto, &opcoes) {
        Ok(novo) if novo != doc.texto => Ok(Json::Lista(vec![Json::objeto()
            .com(
                "range",
                doc.linhas.json_intervalo(&doc.texto, 0, doc.texto.len()),
            )
            .com("newText", novo)])),
        Ok(_) => Ok(Json::Lista(Vec::new())),
        // com erro de sintaxe não há o que formatar (os erros já aparecem nos diagnósticos)
        Err(_) => Ok(Json::Lista(Vec::new())),
    }
}

// ----- tokens semânticos -----------------------------------------------------------------

pub const TIPOS_DE_TOKEN: &[&str] = &[
    "namespace",
    "class",
    "enum",
    "interface",
    "struct",
    "parameter",
    "variable",
    "property",
    "enumMember",
    "function",
    "method",
];

pub const MODIFICADORES_DE_TOKEN: &[&str] = &["declaration", "readonly", "defaultLibrary"];

pub fn tokens_semanticos(_s: &Servidor, doc: &Documento, _p: &Json) -> Resposta {
    let Some(est) = estado(doc) else {
        return Ok(Json::objeto().com("data", Json::Lista(Vec::new())));
    };
    let fim_principal = doc.texto.len() as u32;
    let mut dados: Vec<Json> = Vec::new();
    let (mut linha_ant, mut col_ant) = (0usize, 0usize);
    let mut ultimo_fim = 0u32;
    for o in &est.indice.ocorrencias {
        if o.span.fim > fim_principal || o.span.inicio < ultimo_fim {
            continue;
        }
        let (tipo, mut mods) = match &o.alvo {
            Alvo::Decl(p) => match est.indice.decls.get(p).map(|d| d.especie) {
                Some(Especie::Variavel) => (6, 0),
                Some(Especie::Constante) => (6, 2),
                Some(Especie::Parametro) => (5, 0),
                Some(Especie::Funcao) => (9, 0),
                Some(Especie::Classe(TipoClasse::Interface)) => (3, 0),
                Some(Especie::Classe(TipoClasse::Enumeracao)) => (2, 0),
                Some(Especie::Classe(TipoClasse::Registro)) => (4, 0),
                Some(Especie::Classe(_)) => (1, 0),
                Some(Especie::Campo) => (7, 0),
                Some(Especie::Metodo) | Some(Especie::Construtor) => (10, 0),
                Some(Especie::Variante) => (8, 0),
                Some(Especie::Modulo) => (0, 0),
                None => continue,
            },
            Alvo::Nativa(i) => {
                if NATIVAS
                    .get(*i)
                    .is_some_and(|n| n.assinatura.starts_with(':'))
                {
                    (6, 2 | 4)
                } else {
                    (9, 4)
                }
            }
            Alvo::MetodoNativo(_) => (10, 4),
            Alvo::Modulo(_) => (0, 4),
            Alvo::SoTipo(_) => continue,
        };
        if o.eh_decl {
            mods |= 1;
        }
        let (ini, fim) = (o.span.inicio as usize, o.span.fim as usize);
        let Some(trecho) = doc.texto.get(ini..fim) else {
            continue;
        };
        if trecho.contains('\n') {
            continue;
        }
        let (linha, col) = doc.linhas.posicao(&doc.texto, ini);
        let tamanho: usize = trecho.chars().map(char::len_utf16).sum();
        let dl = linha - linha_ant;
        let dc = if dl == 0 { col - col_ant } else { col };
        for n in [dl, dc, tamanho, tipo, mods] {
            dados.push(Json::from(n));
        }
        linha_ant = linha;
        col_ant = col;
        ultimo_fim = o.span.fim;
    }
    Ok(Json::objeto().com("data", Json::Lista(dados)))
}
