//! Mais recursos do servidor de linguagem: ações de código (correções
//! rápidas tiradas das sugestões dos diagnósticos), dicas no texto (tipos
//! inferidos e nomes de parâmetros), lentes de código (executar e testar),
//! símbolos da pasta de trabalho e a atualização dos `importar` quando um
//! arquivo é renomeado ou movido.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use gandr_diagnosticos::{sem_acentos, Diagnostico, Span};
use gandr_semantica::{Tipo, METODOS, NATIVAS};
use gandr_sintaxe::ast::*;

use super::indice::{Alvo, Especie};
use super::texto::{caminho_da_uri, uri_do_caminho, Linhas};
use super::{Documento, Estado, Resposta, Servidor};
use crate::json::Json;

// ----- percorrer a árvore ---------------------------------------------------------------

/// Um nó visitado: instrução ou expressão.
pub(crate) enum No<'a> {
    Instr(&'a Instr),
    Expr(&'a Expr),
}

/// Visita todas as instruções e expressões, de fora para dentro.
pub(crate) fn percorrer<'a>(instrucoes: &'a [Instr], f: &mut dyn FnMut(No<'a>)) {
    for i in instrucoes {
        instrucao(i, f);
    }
}

fn bloco<'a>(b: &'a Bloco, f: &mut dyn FnMut(No<'a>)) {
    percorrer(&b.instrucoes, f);
}

fn funcao<'a>(fu: &'a Funcao, f: &mut dyn FnMut(No<'a>)) {
    for p in &fu.params {
        if let Some(e) = &p.padrao {
            expr(e, f);
        }
    }
    match &fu.corpo {
        CorpoFuncao::Bloco(b) => bloco(b, f),
        CorpoFuncao::Expr(e) => expr(e, f),
    }
}

fn instrucao<'a>(i: &'a Instr, f: &mut dyn FnMut(No<'a>)) {
    f(No::Instr(i));
    match &i.tipo {
        InstrK::Var { valor: Some(v), .. } => expr(v, f),
        InstrK::Funcao(fu) => funcao(fu, f),
        InstrK::Expr(e) | InstrK::Falhar(e) => expr(e, f),
        InstrK::Atribuicao { alvo, valor, .. } => {
            expr(alvo, f);
            expr(valor, f);
        }
        InstrK::Incremento { alvo, .. } => expr(alvo, f),
        InstrK::Se { cond, entao, senao } => {
            expr(cond, f);
            bloco(entao, f);
            if let Some(s) = senao {
                instrucao(s, f);
            }
        }
        InstrK::Enquanto { cond, corpo, .. }
        | InstrK::Fazer { cond, corpo, .. }
        | InstrK::Repita { cond, corpo, .. } => {
            expr(cond, f);
            bloco(corpo, f);
        }
        InstrK::SeVar {
            valor,
            entao,
            senao,
            ..
        } => {
            expr(valor, f);
            bloco(entao, f);
            if let Some(s) = senao {
                instrucao(s, f);
            }
        }
        InstrK::EnquantoVar { valor, corpo, .. } => {
            expr(valor, f);
            bloco(corpo, f);
        }
        InstrK::ParaNumerico {
            inicio,
            fim,
            passo,
            corpo,
            ..
        } => {
            expr(inicio, f);
            expr(fim, f);
            if let Some(p) = passo {
                expr(p, f);
            }
            bloco(corpo, f);
        }
        InstrK::ParaCada {
            iteravel, corpo, ..
        } => {
            expr(iteravel, f);
            bloco(corpo, f);
        }
        InstrK::ParaC {
            inicio,
            cond,
            passo,
            corpo,
            ..
        } => {
            if let Some(x) = inicio {
                instrucao(x, f);
            }
            if let Some(c) = cond {
                expr(c, f);
            }
            if let Some(x) = passo {
                instrucao(x, f);
            }
            bloco(corpo, f);
        }
        InstrK::Escolha {
            valor,
            casos,
            padrao,
        } => {
            expr(valor, f);
            for c in casos {
                bloco(&c.corpo, f);
            }
            if let Some(b) = padrao {
                bloco(b, f);
            }
        }
        InstrK::Retorna(Some(e)) => expr(e, f),
        InstrK::Assercao { cond, mensagem } => {
            expr(cond, f);
            if let Some(m) = mensagem {
                expr(m, f);
            }
        }
        InstrK::Bloco(b) => bloco(b, f),
        InstrK::Classe(c) => {
            for m in &c.membros {
                match &m.k {
                    MembroK::Campo { valor: Some(v), .. } => expr(v, f),
                    MembroK::Metodo { funcao: fu, .. } => funcao(fu, f),
                    _ => {}
                }
            }
        }
        InstrK::Tente {
            corpo,
            pegues,
            senao,
            finalmente,
        } => {
            bloco(corpo, f);
            for p in pegues {
                if let Some(x) = &p.filtro {
                    expr(x, f);
                }
                bloco(&p.corpo, f);
            }
            for b in [senao, finalmente].into_iter().flatten() {
                bloco(b, f);
            }
        }
        InstrK::Tendo { valor, corpo, .. } => {
            expr(valor, f);
            bloco(corpo, f);
        }
        InstrK::Exportar(d) => instrucao(d, f),
        _ => {}
    }
}

fn expr<'a>(e: &'a Expr, f: &mut dyn FnMut(No<'a>)) {
    f(No::Expr(e));
    match &e.tipo {
        ExprK::Interpolacao(partes) => {
            for p in partes {
                if let ParteInterp::Expr { expr: x, .. } = p {
                    expr(x, f);
                }
            }
        }
        ExprK::Vetor(xs) | ExprK::Tupla(xs) | ExprK::Conjunto(xs) => {
            for x in xs {
                expr(x, f);
            }
        }
        ExprK::Dicionario(pares) => {
            for (k, v) in pares {
                expr(k, f);
                expr(v, f);
            }
        }
        ExprK::Unaria(_, x)
        | ExprK::CampoTupla(x, _)
        | ExprK::Desembrulhar(x)
        | ExprK::TipoDe(x)
        | ExprK::Eh { valor: x, .. } => expr(x, f),
        ExprK::Binaria(_, a, b)
        | ExprK::Logica(_, a, b)
        | ExprK::Coalescencia(a, b)
        | ExprK::Indice(a, b)
        | ExprK::Intervalo {
            inicio: a, fim: b, ..
        }
        | ExprK::Seguro {
            objeto: a,
            corpo: b,
        } => {
            expr(a, f);
            expr(b, f);
        }
        ExprK::Comparacao(a, resto) => {
            expr(a, f);
            for (_, x, _) in resto {
                expr(x, f);
            }
        }
        ExprK::Ternario(a, b, c) => {
            expr(a, f);
            expr(b, f);
            expr(c, f);
        }
        ExprK::Chamada { funcao: fu, args } => {
            expr(fu, f);
            for a in args {
                expr(&a.valor, f);
            }
        }
        ExprK::Novo { args, .. } => {
            for a in args {
                expr(&a.valor, f);
            }
        }
        ExprK::Membro { objeto, .. } => expr(objeto, f),
        ExprK::Lambda(fu) => funcao(fu, f),
        _ => {}
    }
}

// ----- ações de código ------------------------------------------------------------------

/// Uma troca no texto: de `ini` a `fim` (bytes), põe `novo`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Troca {
    pub ini: usize,
    pub fim: usize,
    pub novo: String,
}

/// O primeiro trecho entre crases de um texto.
fn entre_crases(s: &str) -> Option<&str> {
    let a = s.find('`')?;
    let resto = &s[a + 1..];
    let b = resto.find('`')?;
    Some(&resto[..b])
}

fn eh_nome(s: &str) -> bool {
    let mut cs = s.chars();
    cs.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && cs.all(|c| c.is_alphanumeric() || c == '_')
}

/// Correções que a sugestão de um diagnóstico permite aplicar sem dúvida:
/// título e trocas. `texto` é o arquivo em que o diagnóstico está.
pub fn correcoes(d: &Diagnostico, texto: &str) -> Vec<(String, Vec<Troca>)> {
    let Some(span) = d.span_principal() else {
        return Vec::new();
    };
    let (ini, fim) = (span.inicio as usize, span.fim as usize);
    let Some(atual) = texto.get(ini..fim) else {
        return Vec::new();
    };
    let sug = d.sugestao.as_deref().unwrap_or("");
    let mut v = Vec::new();
    let trocar = |novo: String| Troca { ini, fim, novo };
    if d.codigo == gandr_sintaxe::E_PONTO_E_VIRGULA {
        v.push((
            "Pôr `;` no fim da instrução".into(),
            vec![Troca {
                ini: fim,
                fim,
                novo: ";".into(),
            }],
        ));
    } else if let Some(resto) = sug.strip_prefix("você quis dizer ") {
        if let Some(alvo) = entre_crases(resto) {
            // `modulo.nome` ou `super.nome` quando o trecho é só o nome.
            let alvo = if !atual.contains('.') && alvo.contains('.') {
                alvo.rsplit('.').next().unwrap_or(alvo)
            } else {
                alvo
            };
            let alvo = if !atual.starts_with('@') {
                alvo.trim_start_matches('@')
            } else {
                alvo
            };
            if !alvo.is_empty() && alvo != atual {
                v.push((
                    format!("Trocar por `{alvo}`"),
                    vec![trocar(alvo.to_string())],
                ));
            }
        }
    } else if let Some(resto) = sug.strip_prefix("em Gandr este método se chama ") {
        if let Some(alvo) = entre_crases(resto) {
            v.push((
                format!("Trocar por `{alvo}`"),
                vec![trocar(alvo.to_string())],
            ));
        }
    } else if sug == "para comparar use ==" && atual == "=" {
        v.push(("Trocar `=` por `==`".into(), vec![trocar("==".into())]));
    } else if let Some(real) = sug.strip_prefix("use um real: ") {
        v.push((format!("Escrever `{real}`"), vec![trocar(real.to_string())]));
    } else if sug == "se for proposital, comece o nome com _" && eh_nome(atual) {
        v.push((
            format!("Renomear para `_{atual}`"),
            vec![Troca {
                ini,
                fim: ini,
                novo: "_".into(),
            }],
        ));
    } else if let Some(resto) = sug.strip_prefix("escreva `isto.") {
        let nome = resto.trim_end_matches('`');
        if nome == atual {
            v.push((
                format!("Escrever `isto.{nome}`"),
                vec![trocar(format!("isto.{nome}"))],
            ));
        }
    } else if sug.starts_with("para criar a variável, escreva `var ") && eh_nome(atual) {
        v.push((
            format!("Declarar `{atual}` com `var`"),
            vec![Troca {
                ini,
                fim: ini,
                novo: "var ".into(),
            }],
        ));
    } else if let Some(resto) = sug.strip_prefix("escreva `importar ") {
        if let Some(modulo) = resto.strip_suffix("` no começo do arquivo") {
            v.push((
                format!("Importar `{modulo}`"),
                vec![Troca {
                    ini: 0,
                    fim: 0,
                    novo: format!("importar {modulo};\n"),
                }],
            ));
        }
    } else if let Some(resto) = sug.strip_prefix("para texto use aspas: ") {
        v.push((format!("Escrever {resto}"), vec![trocar(resto.to_string())]));
    } else if d.codigo == "W0117" {
        // o trecho do aviso para antes do `;`: ele não pode dobrar
        let ja_tem = texto[fim..].trim_start_matches(' ').starts_with(';');
        sem_efeito(sug, atual, &mut |titulo, novo| {
            let novo = match novo.strip_suffix(';') {
                Some(n) if ja_tem => n.to_string(),
                _ => novo,
            };
            v.push((titulo, vec![trocar(novo)]));
        });
    } else if let Some(certo) = sug
        .strip_prefix("a potência é `**`: ")
        .and_then(entre_crases)
        .filter(|_| atual.matches('^').count() == 1)
    {
        if certo != "x ** 2" || atual.trim_start().starts_with("x ") {
            v.push((
                "Trocar `^` por `**`".into(),
                vec![trocar(certo.to_string())],
            ));
        }
    } else if d.codigo == "W0122" {
        // `"Oi {nome}"`: põe o `$` na frente de cada chave com o nome sugerido
        if let Some(nome) = sug
            .strip_prefix("escreva `${")
            .and_then(|r| r.split('}').next())
        {
            let alvo = format!("{{{nome}}}");
            let trocas: Vec<Troca> = atual
                .match_indices(&alvo)
                .filter(|(p, _)| !atual[..*p].ends_with('$'))
                .map(|(p, _)| Troca {
                    ini: ini + p,
                    fim: ini + p,
                    novo: "$".into(),
                })
                .collect();
            if !trocas.is_empty() {
                v.push((format!("Escrever `${{{nome}}}`"), trocas));
            }
        }
    } else if d.codigo == "E2105" || d.codigo == "W0114" {
        // `var b: byte = 300;`: troca o tipo escrito na mesma linha pelo maior;
        // `var pi: float = 3.14159265;`: troca float por double
        let maior = if d.codigo == "W0114" {
            Some("double")
        } else {
            sug.strip_prefix("use um tipo maior, como ")
                .and_then(|r| r.split_whitespace().next())
                .or_else(|| {
                    sug.strip_prefix("use ")
                        .and_then(|r| r.split_whitespace().next())
                })
        };
        let atual_tipo = if d.codigo == "W0114" {
            Some("float")
        } else {
            d.mensagem
                .split_once(" não cabe em ")
                .and_then(|(_, r)| r.split_whitespace().next())
        };
        if let (Some(maior), Some(tipo)) = (maior, atual_tipo) {
            let linha = texto[..ini].rfind('\n').map_or(0, |p| p + 1);
            let antes = &texto[linha..ini];
            let achado = antes.rmatch_indices(tipo).find(|(p, _)| {
                let antes_ok = antes[..*p].trim_end().ends_with(':');
                let depois = antes[p + tipo.len()..].chars().next();
                antes_ok && !depois.is_some_and(|c| c.is_alphanumeric() || c == '_')
            });
            if let Some((p, _)) = achado {
                v.push((
                    format!("Trocar `{tipo}` por `{maior}`"),
                    vec![Troca {
                        ini: linha + p,
                        fim: linha + p + tipo.len(),
                        novo: maior.to_string(),
                    }],
                ));
            }
        }
    }
    if v.is_empty() {
        v = super::consertos::consertar(d, texto, ini, fim);
    }
    v
}

/// W0117, a linha que não faz nada: mostrar o valor com `escreva`, guardar numa
/// variável, chamar a função ou trocar o `==` por `=`, conforme a sugestão.
fn sem_efeito(sug: &str, atual: &str, por: &mut dyn FnMut(String, String)) {
    let corpo = atual.trim_end().trim_end_matches(';').trim_end();
    if corpo.is_empty() || corpo.contains('\n') && corpo.contains("//") {
        return;
    }
    if sug.starts_with("para chamar a função") {
        por(format!("Chamar `{corpo}()`"), format!("{corpo}();"));
        return;
    }
    if sug.starts_with("para guardar o valor use um `=` só") {
        if let Some((a, b)) = corpo.split_once("==") {
            let (a, b) = (a.trim(), b.trim());
            por("Trocar `==` por `=`".into(), format!("{a} = {b};"));
        }
    }
    por(
        "Mostrar com `escreva(...)`".into(),
        format!("escreva({corpo});"),
    );
    if let Some(certo) = sug
        .strip_prefix("para guardar o resultado, ")
        .and_then(entre_crases)
    {
        por(format!("Escrever `{certo}`"), certo.to_string());
    } else if corpo.contains('(') && !corpo.starts_with(['"', '\'']) {
        por(
            "Guardar numa variável".into(),
            format!("var resultado = {corpo};"),
        );
    }
}

fn json_trocas(doc: &Documento, trocas: &[Troca]) -> Json {
    Json::Lista(
        trocas
            .iter()
            .map(|t| {
                Json::objeto()
                    .com("range", doc.linhas.json_intervalo(&doc.texto, t.ini, t.fim))
                    .com("newText", t.novo.as_str())
            })
            .collect(),
    )
}

fn intervalo_em_bytes(doc: &Documento, p: &Json) -> (usize, usize) {
    let r = p.obter("range");
    let a = super::texto::byte_de(&doc.texto, &doc.linhas, r.and_then(|r| r.obter("start")));
    let b = super::texto::byte_de(&doc.texto, &doc.linhas, r.and_then(|r| r.obter("end")));
    (a.min(b), a.max(b))
}

/// `textDocument/codeAction`: correções rápidas dos diagnósticos do trecho.
pub fn acoes(s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = doc.estado.as_deref() else {
        return Ok(Json::Lista(Vec::new()));
    };
    let (a, b) = intervalo_em_bytes(doc, p);
    let only: Vec<String> = p
        .obter("context")
        .and_then(|c| c.obter("only"))
        .and_then(Json::lista)
        .map(|l| l.iter().filter_map(Json::texto).map(String::from).collect())
        .unwrap_or_default();
    let quer_correcao = only.is_empty() || only.iter().any(|o| o == "quickfix");
    // Só o cursor: as correções valem para a linha inteira.
    let (da, db) = if a == b {
        (
            super::refatorar::inicio_da_linha(&doc.texto, a),
            super::refatorar::fim_da_linha(&doc.texto, a),
        )
    } else {
        (a, b)
    };
    let do_cliente: Vec<&Json> = p
        .obter("context")
        .and_then(|c| c.obter("diagnostics"))
        .and_then(Json::lista)
        .map(|l| l.iter().collect())
        .unwrap_or_default();
    let principal = est.an.principal();
    // As correções de erro vêm primeiro, depois as de criar a partir do uso e
    // por fim as de aviso e dica (a variável sem uso não passa à frente do erro).
    let mut v = Vec::new();
    let mut de_aviso = Vec::new();
    for d in &est.an.diagnosticos {
        let Some(s) = d.span_principal() else {
            continue;
        };
        if est.an.indice_do_modulo(s.inicio) != Some(principal) {
            continue;
        }
        if !quer_correcao || (s.fim as usize) < da || (s.inicio as usize) > db {
            continue;
        }
        let ligados: Vec<Json> = do_cliente
            .iter()
            .filter(|j| j.obter("code").and_then(Json::texto) == Some(d.codigo))
            .map(|j| (*j).clone())
            .collect();
        for (k, (titulo, trocas)) in correcoes(d, &doc.texto).into_iter().enumerate() {
            let mut mudancas = Json::objeto();
            mudancas.inserir(&doc.uri, json_trocas(doc, &trocas));
            let mut acao = Json::objeto()
                .com("title", titulo)
                .com("kind", "quickfix")
                .com("isPreferred", k == 0)
                .com("edit", Json::objeto().com("changes", mudancas));
            if !ligados.is_empty() {
                acao = acao.com("diagnostics", Json::Lista(ligados.clone()));
            }
            if d.severidade == gandr_diagnosticos::Severidade::Erro {
                v.push(acao);
            } else {
                de_aviso.push(acao);
            }
        }
    }
    let mut refat = super::refatorar::acoes(doc, est, a, b, &only);
    recusar_se_usado_fora(s, doc, est, a, &mut refat);
    let n_correcoes = refat
        .iter()
        .take_while(|j| j.obter("kind").and_then(Json::texto) == Some("quickfix"))
        .count();
    let resto = refat.split_off(n_correcoes);
    v.extend(refat);
    v.extend(de_aviso);
    v.extend(resto);
    Ok(Json::Lista(v))
}

/// Refatorações que apagam uma declaração ou mudam a assinatura dela só
/// reescrevem o arquivo aberto. Se outros arquivos da pasta usam a
/// declaração, elas aparecem desligadas, com os arquivos no motivo.
fn arriscada(titulo: &str) -> bool {
    (titulo.starts_with("Embutir ") && !titulo.ends_with("nesta chamada"))
        || (titulo.starts_with("Apagar `") && titulo.ends_with("com segurança"))
        || titulo.starts_with("Mover parâmetro")
        || (titulo.starts_with("Adicionar ") && titulo.contains("parâmetro"))
        || titulo.starts_with("Mudar assinatura")
}

fn recusar_se_usado_fora(s: &Servidor, doc: &Documento, est: &Estado, a: usize, v: &mut [Json]) {
    let titulo = |j: &Json| {
        j.obter("title")
            .and_then(Json::texto)
            .unwrap_or("")
            .to_string()
    };
    if !v.iter().any(|j| arriscada(&titulo(j))) {
        return;
    }
    let Some(d) = super::refatorar::decl_afetada(doc, est, a) else {
        return;
    };
    let fora = super::uso::outros_arquivos(s, doc, est, d);
    if fora.is_empty() {
        return;
    }
    let motivo = motivo_usado_fora(est, d, &fora);
    for j in v.iter_mut() {
        if arriscada(&titulo(j)) {
            let mut n = Json::objeto()
                .com("title", titulo(j).as_str())
                .com("disabled", Json::objeto().com("reason", motivo.as_str()));
            if let Some(k) = j.obter("kind").cloned() {
                n = n.com("kind", k);
            }
            *j = n;
        }
    }
}

/// "`area` também é usada em formas.gandr e tela.gandr; ..."
pub(super) fn motivo_usado_fora(est: &Estado, d: u32, fora: &[String]) -> String {
    let nome = est
        .indice
        .decls
        .get(&d)
        .map(|x| x.nome.as_str())
        .unwrap_or("");
    let lista = match fora {
        [um] => um.clone(),
        [resto @ .., ultimo] => format!("{} e {ultimo}", resto.join(", ")),
        [] => String::new(),
    };
    format!("`{nome}` também é usado em {lista}; esta refatoração só muda o arquivo aberto")
}

// ----- dicas no texto -------------------------------------------------------------------

/// Nomes dos parâmetros de uma assinatura `(a: inteiro, b: texto = "x"): r`.
fn nomes_da_assinatura(assinatura: &str) -> Vec<String> {
    let Some(corpo) = assinatura.trim().strip_prefix('(') else {
        return Vec::new();
    };
    // A seta dos tipos de função não fecha nada.
    let corpo = corpo.replace("=>", "→");
    let mut nivel = 0i32;
    let mut atual = String::new();
    let mut partes = Vec::new();
    for c in corpo.chars() {
        match c {
            '(' | '[' | '<' => nivel += 1,
            ']' | '>' => nivel -= 1,
            ')' if nivel == 0 => break,
            ')' => nivel -= 1,
            ',' if nivel == 0 => {
                partes.push(std::mem::take(&mut atual));
                continue;
            }
            _ => {}
        }
        atual.push(c);
    }
    if !atual.trim().is_empty() {
        partes.push(atual);
    }
    partes
        .iter()
        .map(|p| {
            p.split([':', '='])
                .next()
                .unwrap_or("")
                .trim()
                .trim_start_matches("...")
                .to_string()
        })
        .filter(|n| eh_nome(n))
        .collect()
}

/// Os parâmetros de quem é chamado no trecho `pos` (o nome da função).
fn parametros_do_alvo(est: &Estado, pos: u32) -> Option<(Vec<String>, Option<usize>)> {
    let o = est.indice.no_ponto(pos)?;
    match &o.alvo {
        Alvo::Nativa(i) => {
            let n = NATIVAS.get(*i)?;
            Some((nomes_da_assinatura(n.assinatura), n.variadico))
        }
        Alvo::MetodoNativo(i) => {
            let m = METODOS.get(*i)?;
            Some((nomes_da_assinatura(m.assinatura), m.variadico))
        }
        Alvo::Decl(p) => {
            let d = est.indice.decls.get(p)?;
            match d.especie {
                Especie::Funcao | Especie::Metodo | Especie::Construtor => {
                    let m = &est.an.modulos[d.modulo];
                    let ini = d.inteiro.inicio.saturating_sub(m.base) as usize;
                    let fim =
                        (d.inteiro.fim.saturating_sub(m.base) as usize).min(m.fonte.texto.len());
                    let texto = m.fonte.texto.get(ini..fim)?;
                    let a = texto.find('(')?;
                    Some((nomes_da_assinatura(&texto[a..]), None))
                }
                Especie::Classe(_) => {
                    let c = super::indice::classe_por_nome(&est.an.ctx, &d.nome)?;
                    let info = &est.an.ctx.classes[c as usize];
                    let sig = &info.construtor.as_ref()?.sig;
                    Some((sig.params.iter().map(|p| p.nome.clone()).collect(), None))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// Um tipo que vale mostrar (nada de tipos desconhecidos).
fn tipo_mostravel(t: &Tipo) -> Option<String> {
    let s = t.to_string();
    if s.is_empty() || s.contains('?') && s.len() == 1 || matches!(t, Tipo::Erro | Tipo::Qualquer) {
        return None;
    }
    Some(s)
}

fn dica(doc: &Documento, pos: usize, rotulo: String, tipo: i64, antes: bool) -> Json {
    let mut j = Json::objeto()
        .com("position", doc.linhas.json_posicao(&doc.texto, pos))
        .com("label", rotulo)
        .com("kind", tipo);
    if antes {
        j = j.com("paddingRight", true);
    } else {
        j = j.com("paddingLeft", false);
    }
    j
}

/// O tipo da variável já está escrito no valor: `novo Conta()`, um literal
/// ou um vetor de literais.
fn tipo_evidente(valor: &Expr) -> bool {
    match &valor.tipo {
        ExprK::Novo { .. } => true,
        ExprK::Vetor(v) => !v.is_empty() && v.iter().all(tipo_evidente),
        _ => valor.eh_literal() && !matches!(valor.tipo, ExprK::Nulo | ExprK::Vetor(_)),
    }
}

/// Argumento que não mostra o que é: literal, `nulo` ou função anônima.
fn arg_sem_nome_obvio(valor: &Expr) -> bool {
    valor.eh_literal() || matches!(valor.tipo, ExprK::Lambda(_))
}

/// `textDocument/inlayHint`: o tipo inferido de cada `var` sem tipo
/// escrito e o nome do parâmetro antes de cada argumento sem nome.
pub fn dicas_no_texto(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = doc.estado.as_deref() else {
        return Ok(Json::Lista(Vec::new()));
    };
    let (a, b) = intervalo_em_bytes(doc, p);
    let (a, b) = if a == b { (0, doc.texto.len()) } else { (a, b) };
    let principal = est.an.principal();
    let m = &est.an.modulos[principal];
    let analise = est.an.analises.get(principal).and_then(|x| x.as_ref());
    let mut dicas: Vec<(usize, Json)> = Vec::new();
    let dentro = |s: Span| (s.inicio as usize) >= a && (s.fim as usize) <= b;
    percorrer(&m.arvore.instrucoes, &mut |no| match no {
        No::Instr(i) => {
            if let InstrK::Var {
                alvo,
                anotacao: None,
                valor: Some(valor),
                ..
            } = &i.tipo
            {
                // Tipo evidente no próprio texto (`novo Conta()`, `3`, `"oi"`): sem dica.
                if tipo_evidente(valor) {
                    return;
                }
                for d in alvo.nomes() {
                    if !dentro(d.span) || d.nome.starts_with('_') {
                        continue;
                    }
                    let tipo = analise
                        .and_then(|an| an.tipos_decl.get(&d.id))
                        .and_then(tipo_mostravel);
                    if let Some(t) = tipo {
                        let pos = d.span.fim as usize;
                        dicas.push((pos, dica(doc, pos, format!(": {t}"), 1, false)));
                    }
                }
            }
        }
        No::Expr(e) => {
            let (pos_nome, args) = match &e.tipo {
                ExprK::Chamada { funcao, args } => match &funcao.tipo {
                    ExprK::Nome(_) => (funcao.span.inicio, args),
                    ExprK::Membro { span_nome, .. } => (span_nome.inicio, args),
                    _ => return,
                },
                ExprK::Novo {
                    span_classe, args, ..
                } => (span_classe.inicio, args),
                _ => return,
            };
            if args.is_empty() || !dentro(e.span) {
                return;
            }
            let Some((nomes, variadico)) = parametros_do_alvo(est, pos_nome) else {
                return;
            };
            // Um só parâmetro óbvio (como `dobro(x)`) não ganha dica.
            if nomes.len() < 2 {
                return;
            }
            for (k, arg) in args.iter().enumerate() {
                if arg.nome.is_some() {
                    break;
                }
                let Some(nome) = nomes.get(k) else { break };
                // `escreva(a, b, c)`: os valores soltos não têm nome a mostrar.
                if variadico.is_some_and(|v| k >= v) {
                    break;
                }
                // Como no Rider: o nome aparece onde o argumento não diz o que
                // é (um literal, `nulo` ou uma função anônima).
                if !arg_sem_nome_obvio(&arg.valor) {
                    continue;
                }
                let escrito = doc
                    .texto
                    .get(arg.valor.span.inicio as usize..arg.valor.span.fim as usize)
                    .unwrap_or("");
                if sem_acentos(escrito).eq_ignore_ascii_case(&sem_acentos(nome))
                    || escrito.ends_with(&format!(".{nome}"))
                {
                    continue;
                }
                let pos = arg.valor.span.inicio as usize;
                dicas.push((pos, dica(doc, pos, format!("{nome}:"), 2, true)));
            }
        }
    });
    dicas.sort_by_key(|(p, _)| *p);
    Ok(Json::Lista(dicas.into_iter().map(|(_, j)| j).collect()))
}

// ----- lentes de código -----------------------------------------------------------------

fn lente(doc: &Documento, pos: usize, titulo: &str, comando: &str, args: Vec<Json>) -> Json {
    Json::objeto()
        .com("range", doc.linhas.json_intervalo(&doc.texto, pos, pos))
        .com(
            "command",
            Json::objeto()
                .com("title", titulo)
                .com("command", comando)
                .com("arguments", Json::Lista(args)),
        )
}

/// O nome de um teste declarado com `teste("nome", ...)` ou `testes.teste(...)`.
fn nome_do_teste(e: &Expr) -> Option<&str> {
    let ExprK::Chamada { funcao, args } = &e.tipo else {
        return None;
    };
    let eh_teste = match &funcao.tipo {
        ExprK::Nome(n) => n == "teste" || n == "testeParametrizado",
        ExprK::Membro { nome, .. } => nome == "teste" || nome == "parametrizado",
        _ => false,
    };
    if !eh_teste {
        return None;
    }
    match &args.first()?.valor.tipo {
        ExprK::Texto(t) => Some(t),
        _ => None,
    }
}

/// `textDocument/codeLens`: "Executar" no topo de um programa; "Rodar os
/// testes" no topo de um arquivo de testes e "Rodar teste" em cada teste.
pub fn lentes(_s: &Servidor, doc: &Documento, _p: &Json) -> Resposta {
    let uri = Json::from(doc.uri.as_str());
    let eh_teste = doc.nome().ends_with(".teste.gandr");
    let mut v = Vec::new();
    if !eh_teste {
        v.push(lente(
            doc,
            0,
            "▶ Executar",
            "gandr.executar",
            vec![uri.clone()],
        ));
        v.push(lente(
            doc,
            0,
            "Passo a passo",
            "gandr.executarPassoAPasso",
            vec![uri.clone()],
        ));
        return Ok(Json::Lista(v));
    }
    v.push(lente(
        doc,
        0,
        "▶ Rodar os testes do arquivo",
        "gandr.testar",
        vec![uri.clone()],
    ));
    let Some(est) = doc.estado.as_deref() else {
        return Ok(Json::Lista(v));
    };
    let m = &est.an.modulos[est.an.principal()];
    let mut testes: Vec<(usize, String)> = Vec::new();
    percorrer(&m.arvore.instrucoes, &mut |no| match no {
        No::Expr(e) => {
            if let Some(n) = nome_do_teste(e) {
                testes.push((e.span.inicio as usize, n.to_string()));
            }
        }
        No::Instr(i) => {
            if let InstrK::Funcao(f) = &i.tipo {
                if f.decoradores.iter().any(|d| d.nome == "teste") {
                    if let Some(n) = &f.nome {
                        testes.push((i.span.inicio as usize, n.nome.clone()));
                    }
                }
            }
        }
    });
    for (pos, nome) in testes {
        v.push(lente(
            doc,
            pos,
            "▶ Rodar teste",
            "gandr.testar",
            vec![uri.clone(), Json::from(nome.as_str())],
        ));
    }
    Ok(Json::Lista(v))
}

// ----- símbolos da pasta de trabalho ----------------------------------------------------

/// Um símbolo achado num arquivo: nome, tipo LSP, trecho e a classe dona.
struct Simbolo {
    nome: String,
    tipo: i64,
    span: Span,
    dono: Option<String>,
}

fn simbolos_do_texto(texto: &str) -> Vec<Simbolo> {
    let r = gandr_sintaxe::analisar(&sem_nivel_proprio(texto));
    let mut v = Vec::new();
    for i in &r.programa.instrucoes {
        let mut i = i;
        while let InstrK::Exportar(d) = &i.tipo {
            i = d;
        }
        match &i.tipo {
            InstrK::Funcao(f) => {
                if let Some(n) = &f.nome {
                    v.push(Simbolo {
                        nome: n.nome.clone(),
                        tipo: 12,
                        span: n.span,
                        dono: None,
                    });
                }
            }
            InstrK::Var {
                alvo, constante, ..
            } => {
                for d in alvo.nomes() {
                    v.push(Simbolo {
                        nome: d.nome.clone(),
                        tipo: if *constante { 14 } else { 13 },
                        span: d.span,
                        dono: None,
                    });
                }
            }
            InstrK::Classe(c) => {
                let tipo = match c.tipo {
                    TipoClasse::Interface => 11,
                    TipoClasse::Enumeracao => 10,
                    TipoClasse::Registro => 23,
                    _ => 5,
                };
                v.push(Simbolo {
                    nome: c.nome.nome.clone(),
                    tipo,
                    span: c.nome.span,
                    dono: None,
                });
                for m in &c.membros {
                    let (nome, span, tipo) = match &m.k {
                        MembroK::Campo { decl, .. } => (decl.nome.clone(), decl.span, 8),
                        MembroK::Metodo { funcao, .. } => match &funcao.nome {
                            Some(n) if n.nome == "construtor" => (n.nome.clone(), n.span, 9),
                            Some(n) => (n.nome.clone(), n.span, 6),
                            None => continue,
                        },
                    };
                    v.push(Simbolo {
                        nome,
                        tipo,
                        span,
                        dono: Some(c.nome.nome.clone()),
                    });
                }
                for va in &c.variantes {
                    v.push(Simbolo {
                        nome: va.nome.nome.clone(),
                        tipo: 22,
                        span: va.nome.span,
                        dono: Some(c.nome.nome.clone()),
                    });
                }
            }
            _ => {}
        }
    }
    v
}

/// Apaga a linha `#nível nome` de um nível próprio (mesmo tamanho em bytes).
fn sem_nivel_proprio(texto: &str) -> String {
    texto
        .split_inclusive('\n')
        .map(|l| {
            let t = l.trim_start();
            let proprio = (t.starts_with("#nível ") || t.starts_with("#nivel "))
                && gandr_sintaxe::ast::Nivel::de_nome(t.split_whitespace().nth(1).unwrap_or(""))
                    .is_none();
            if proprio {
                l.chars()
                    .map(|c| match c {
                        '\n' | '\r' => c.to_string(),
                        _ => " ".repeat(c.len_utf8()),
                    })
                    .collect()
            } else {
                l.to_string()
            }
        })
        .collect()
}

/// Os arquivos `.gandr` das pastas de trabalho (no máximo `limite`).
pub(crate) fn arquivos_da_pasta(raizes: &[PathBuf], limite: usize) -> Vec<PathBuf> {
    fn visitar(p: &Path, saida: &mut Vec<PathBuf>, limite: usize, fundo: usize) {
        if saida.len() >= limite || fundo > 10 {
            return;
        }
        let Ok(ler) = std::fs::read_dir(p) else {
            return;
        };
        let mut itens: Vec<PathBuf> = ler.flatten().map(|e| e.path()).collect();
        itens.sort();
        for c in itens {
            let nome = c
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if nome.starts_with('.') || nome == "target" || nome == "node_modules" {
                continue;
            }
            if c.is_dir() {
                visitar(&c, saida, limite, fundo + 1);
            } else if nome.ends_with(".gandr") {
                saida.push(c);
            }
            if saida.len() >= limite {
                return;
            }
        }
    }
    let mut v = Vec::new();
    for r in raizes {
        visitar(r, &mut v, limite, 0);
    }
    v
}

/// O nome bate com a busca? Sem acentos nem maiúsculas; as letras da busca
/// aparecem em ordem no nome.
fn bate(nome: &str, busca: &str) -> bool {
    let n = sem_acentos(nome).to_lowercase();
    let mut cs = n.chars();
    sem_acentos(busca)
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .all(|b| cs.any(|c| c == b))
}

/// Os textos para os símbolos e as importações: os documentos abertos
/// valem mais que o disco.
pub(super) fn textos_da_pasta(s: &Servidor) -> Vec<(PathBuf, String)> {
    let abertos: HashMap<PathBuf, String> = s
        .docs
        .values()
        .filter(|d| d.idioma == super::Idioma::Gandr)
        .filter_map(|d| Some((crate::normalizar(&caminho_da_uri(&d.uri)?), d.texto.clone())))
        .collect();
    let mut v: Vec<(PathBuf, String)> = Vec::new();
    let mut vistos = std::collections::HashSet::new();
    for p in arquivos_da_pasta(&s.raizes, 2000) {
        let p = crate::normalizar(&p);
        let texto = match abertos.get(&p) {
            Some(t) => t.clone(),
            None => match std::fs::read_to_string(&p) {
                Ok(t) => t.replace("\r\n", "\n"),
                Err(_) => continue,
            },
        };
        vistos.insert(p.clone());
        v.push((p, texto));
    }
    for (p, t) in abertos {
        if !vistos.contains(&p) {
            v.push((p, t));
        }
    }
    v
}

/// `workspace/symbol`: funções, classes, membros e variáveis do topo de
/// todos os arquivos da pasta de trabalho (e dos abertos).
pub fn simbolos_da_pasta(s: &Servidor, p: &Json) -> Resposta {
    let busca = p.obter("query").and_then(Json::texto).unwrap_or("");
    let mut v = Vec::new();
    for (caminho, texto) in textos_da_pasta(s) {
        let linhas = Linhas::new(&texto);
        let uri = uri_do_caminho(&caminho);
        for sim in simbolos_do_texto(&texto) {
            if !bate(&sim.nome, busca) {
                continue;
            }
            let mut j = Json::objeto()
                .com("name", sim.nome.as_str())
                .com("kind", sim.tipo)
                .com(
                    "location",
                    Json::objeto().com("uri", uri.as_str()).com(
                        "range",
                        linhas.json_intervalo(
                            &texto,
                            sim.span.inicio as usize,
                            sim.span.fim as usize,
                        ),
                    ),
                );
            if let Some(d) = sim.dono {
                j = j.com("containerName", d);
            }
            v.push(j);
            if v.len() >= 1000 {
                return Ok(Json::Lista(v));
            }
        }
    }
    Ok(Json::Lista(v))
}

// ----- renomear arquivos ----------------------------------------------------------------

/// Caminho de `para` visto da pasta `de`, com `/`.
fn relativo(de: &Path, para: &Path) -> String {
    let a: Vec<Component> = de.components().collect();
    let b: Vec<Component> = para.components().collect();
    let comum = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut partes: Vec<String> = Vec::new();
    for _ in comum..a.len() {
        partes.push("..".into());
    }
    for c in &b[comum..] {
        partes.push(c.as_os_str().to_string_lossy().to_string());
    }
    partes.join("/")
}

/// O texto do import novo para um arquivo que foi para `novo`.
fn texto_do_import(imp: &Importacao, dir: &Path, novo: &Path) -> String {
    let mut rel = relativo(dir, novo);
    let original_tem_extensao = imp.modulo.ends_with(".gandr");
    if !original_tem_extensao {
        if let Some(sem) = rel.strip_suffix(".gandr") {
            rel = sem.to_string();
        }
    }
    let mesmo_dir_e_nome = !rel.contains('/') && eh_nome(&rel);
    match (&imp.forma, imp.caminho) {
        // `importar util`: o nome do módulo também é o nome usado no código.
        (FormaImportacao::Modulo(d), false) => {
            if mesmo_dir_e_nome && rel == d.nome {
                rel
            } else {
                format!("tudo como {} de \"{rel}\"", d.nome)
            }
        }
        (_, false) if mesmo_dir_e_nome => rel,
        _ => format!("\"{rel}\""),
    }
}

/// As trocas nos `importar` de um arquivo (em `caminho`) quando os arquivos
/// de `mudancas` (velho -> novo) mudam de lugar. Se o próprio arquivo mudou,
/// os imports relativos dele são refeitos a partir da pasta nova.
pub fn trocas_de_imports(
    caminho: &Path,
    texto: &str,
    mudancas: &[(PathBuf, PathBuf)],
) -> Vec<Troca> {
    let r = gandr_sintaxe::analisar(&sem_nivel_proprio(texto));
    let dir_velho = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
    let novo_do_proprio = mudancas
        .iter()
        .find(|(v, _)| v == caminho)
        .map(|(_, n)| n.clone());
    let dir_novo = novo_do_proprio
        .as_ref()
        .and_then(|n| n.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| dir_velho.clone());
    let mut v = Vec::new();
    for i in &r.programa.instrucoes {
        let mut i = i;
        while let InstrK::Exportar(d) = &i.tipo {
            i = d;
        }
        let InstrK::Importar(imp) = &i.tipo else {
            continue;
        };
        if !imp.caminho && crate::eh_padrao(&imp.modulo) {
            continue;
        }
        let alvo = crate::caminho_do_import(&imp.modulo, &dir_velho);
        let destino = mudancas
            .iter()
            .find(|(v, _)| *v == alvo)
            .map(|(_, n)| n.clone());
        let destino = match destino {
            Some(d) => d,
            None if dir_novo != dir_velho => alvo,
            None => continue,
        };
        let novo = texto_do_import(imp, &dir_novo, &destino);
        let (ini, fim) = (
            imp.span_modulo.inicio as usize,
            imp.span_modulo.fim as usize,
        );
        if texto.get(ini..fim) != Some(novo.as_str()) {
            v.push(Troca { ini, fim, novo });
        }
    }
    v
}

/// `workspace/willRenameFiles`: atualiza os `importar` dos arquivos da pasta
/// (e dos próprios arquivos movidos) antes de o editor renomear.
pub fn renomear_arquivos(s: &Servidor, p: &Json) -> Resposta {
    let mut mudancas: Vec<(PathBuf, PathBuf)> = Vec::new();
    for f in p.obter("files").and_then(Json::lista).unwrap_or(&[]) {
        let velho = f
            .obter("oldUri")
            .and_then(Json::texto)
            .and_then(caminho_da_uri);
        let novo = f
            .obter("newUri")
            .and_then(Json::texto)
            .and_then(caminho_da_uri);
        if let (Some(v), Some(n)) = (velho, novo) {
            if v.extension().is_some_and(|e| e == "gandr") || v.is_dir() {
                mudancas.push((crate::normalizar(&v), crate::normalizar(&n)));
            }
        }
    }
    // Uma pasta renomeada move todos os arquivos dentro dela.
    let textos = textos_da_pasta(s);
    let mut expandidas = Vec::new();
    for (v, n) in &mudancas {
        if v.extension().is_some_and(|e| e == "gandr") {
            expandidas.push((v.clone(), n.clone()));
        } else {
            for (c, _) in &textos {
                if let Ok(resto) = c.strip_prefix(v) {
                    expandidas.push((c.clone(), n.join(resto)));
                }
            }
        }
    }
    if expandidas.is_empty() {
        return Ok(Json::Nulo);
    }
    let mut mudancas_json = Json::objeto();
    let mut alguma = false;
    for (caminho, texto) in &textos {
        let trocas = trocas_de_imports(caminho, texto, &expandidas);
        if trocas.is_empty() {
            continue;
        }
        let linhas = Linhas::new(texto);
        let edicoes = Json::Lista(
            trocas
                .iter()
                .map(|t| {
                    Json::objeto()
                        .com("range", linhas.json_intervalo(texto, t.ini, t.fim))
                        .com("newText", t.novo.as_str())
                })
                .collect(),
        );
        // A edição vale para o arquivo ainda no lugar velho.
        mudancas_json.inserir(&uri_do_caminho(caminho), edicoes);
        alguma = true;
    }
    if !alguma {
        return Ok(Json::Nulo);
    }
    Ok(Json::objeto().com("changes", mudancas_json))
}

#[cfg(test)]
mod testes {
    use super::*;
    use gandr_diagnosticos::Diagnostico;

    fn diag(texto: &str, trecho: &str, sugestao: &str) -> (Diagnostico, String) {
        let ini = texto.find(trecho).unwrap() as u32;
        let d = Diagnostico::erro("E2001", "x")
            .em(
                Span {
                    inicio: ini,
                    fim: ini + trecho.len() as u32,
                },
                "aqui",
            )
            .sugerindo(sugestao);
        (d, texto.to_string())
    }

    fn aplicar(texto: &str, trocas: &[Troca]) -> String {
        let mut t = texto.to_string();
        let mut ts = trocas.to_vec();
        ts.sort_by_key(|x| std::cmp::Reverse(x.ini));
        for x in ts {
            t.replace_range(x.ini..x.fim, &x.novo);
        }
        t
    }

    #[test]
    fn correcoes_das_sugestoes() {
        let casos = [
            (
                "escreva(tamnho(v));",
                "tamnho",
                "você quis dizer `tamanho`?",
                "escreva(tamanho(v));",
            ),
            ("se x = 1 { }", "=", "para comparar use ==", "se x == 1 { }"),
            (
                "var y = 0;\n",
                "y",
                "se for proposital, comece o nome com _",
                "var _y = 0;\n",
            ),
            (
                "total = 3;\n",
                "total",
                "para criar a variável, escreva `var total = ...`",
                "var total = 3;\n",
            ),
            (
                "v.tamanh()",
                "tamanh",
                "você quis dizer `vetor.tamanho`?",
                "v.tamanho()",
            ),
            (
                "v.Where(x => x > 1)",
                "Where",
                "em Gandr este método se chama `filtrar`",
                "v.filtrar(x => x > 1)",
            ),
            (
                "escreva(raiz(2));",
                "raiz",
                "escreva `importar matemática` no começo do arquivo",
                "importar matemática;\nescreva(raiz(2));",
            ),
        ];
        for (texto, trecho, sug, esperado) in casos {
            let (d, t) = diag(texto, trecho, sug);
            let c = correcoes(&d, &t);
            assert_eq!(c.len(), 1, "{texto}");
            assert_eq!(aplicar(&t, &c[0].1), esperado);
        }
        let (d, t) = diag("x", "x", "use uma condição que mude");
        assert!(correcoes(&d, &t).is_empty());
    }

    #[test]
    fn tipo_maior_para_constante_fora_da_faixa() {
        let caso = |texto: &str, trecho: &str, msg: &str, sug: &str| {
            let ini = texto.find(trecho).unwrap() as u32;
            let d = Diagnostico::erro("E2105", msg)
                .em(
                    Span {
                        inicio: ini,
                        fim: ini + trecho.len() as u32,
                    },
                    "aqui",
                )
                .sugerindo(sug);
            correcoes(&d, texto).first().map(|c| aplicar(texto, &c.1))
        };
        assert_eq!(
            caso(
                "var b: byte = 300;\n",
                "300",
                "300 não cabe em byte (0 a 255)",
                "use um tipo maior, como short (ou inteiro)"
            )
            .as_deref(),
            Some("var b: short = 300;\n")
        );
        assert_eq!(
            caso(
                "var x: float = 1e39;\n",
                "1e39",
                "1e39 não cabe em float (cerca de -3.4e38 a 3.4e38, com uns 7 dígitos)",
                "use double ou real"
            )
            .as_deref(),
            Some("var x: double = 1e39;\n")
        );
        let ini = 16;
        let d = Diagnostico::aviso("W0114", "float guarda cerca de 7 dígitos")
            .em(
                Span {
                    inicio: ini,
                    fim: ini + 10,
                },
                "aqui",
            )
            .sugerindo("use double (ou real) quando precisar de todas as casas");
        let texto = "var pi: float = 3.14159265;\n";
        let c = correcoes(&d, texto);
        assert_eq!(aplicar(texto, &c[0].1), "var pi: double = 3.14159265;\n");
        // o tipo está na declaração da função, não na linha da chamada
        assert_eq!(
            caso(
                "f(300);\n",
                "300",
                "300 não cabe em byte (0 a 255)",
                "use um tipo maior, como short (ou inteiro)"
            ),
            None
        );
    }

    #[test]
    fn lampada_poe_o_ponto_e_virgula() {
        let texto = "var x = 1\nescreva(x)\n";
        let r = gandr_sintaxe::analisar(texto);
        let mut t = texto.to_string();
        let mut ds: Vec<_> = r
            .diagnosticos
            .iter()
            .filter(|d| d.codigo == gandr_sintaxe::E_PONTO_E_VIRGULA)
            .collect();
        assert_eq!(ds.len(), 2);
        ds.reverse();
        for d in ds {
            let c = correcoes(d, &t);
            assert_eq!(c[0].0, "Pôr `;` no fim da instrução");
            t = aplicar(&t, &c[0].1);
        }
        assert_eq!(t, "var x = 1;\nescreva(x);\n");
    }

    #[test]
    fn nomes_dos_parametros() {
        assert_eq!(
            nomes_da_assinatura("(mínimo: inteiro, máximo: inteiro): inteiro"),
            vec!["mínimo", "máximo"]
        );
        assert_eq!(
            nomes_da_assinatura("(f: (T) => R, v: T[] = []): R[]"),
            vec!["f", "v"]
        );
        assert!(nomes_da_assinatura(": real").is_empty());
    }

    #[test]
    fn imports_seguem_o_arquivo() {
        let raiz = PathBuf::from("/p");
        let principal = raiz.join("principal.gandr");
        let texto = "importar { a } de \"util\";\nimportar geo;\nimportar matemática;\nimportar tudo como x de \"sub/y.gandr\";\n";
        let mudancas = vec![
            (raiz.join("util.gandr"), raiz.join("lib/util.gandr")),
            (raiz.join("geo.gandr"), raiz.join("geometria.gandr")),
            (raiz.join("sub/y.gandr"), raiz.join("y.gandr")),
        ];
        let t = trocas_de_imports(&principal, texto, &mudancas);
        let novo = aplicar(texto, &t);
        assert_eq!(
            novo,
            "importar { a } de \"lib/util\";\nimportar tudo como geo de \"geometria\";\nimportar matemática;\nimportar tudo como x de \"y.gandr\";\n"
        );
        // O próprio arquivo muda de pasta: os imports relativos são refeitos.
        let mudancas = vec![(principal.clone(), raiz.join("app/principal.gandr"))];
        let t = trocas_de_imports(&principal, "importar { a } de \"util\";\n", &mudancas);
        assert_eq!(
            aplicar("importar { a } de \"util\";\n", &t),
            "importar { a } de \"../util\";\n"
        );
        assert_eq!(
            relativo(Path::new("/a/b"), Path::new("/a/c/d.gandr")),
            "../c/d.gandr"
        );
    }

    #[test]
    fn busca_de_simbolos() {
        assert!(bate("calcularMédia", "media"));
        assert!(bate("calcularMédia", "cm"));
        assert!(!bate("soma", "x"));
        let s = simbolos_do_texto("função soma(a: inteiro): inteiro { retorna a; }\nclasse Conta {\n    saldo: real;\n    depositar(v: real) { }\n}\n");
        let nomes: Vec<&str> = s.iter().map(|x| x.nome.as_str()).collect();
        assert_eq!(nomes, vec!["soma", "Conta", "saldo", "depositar"]);
        assert_eq!(s[3].dono.as_deref(), Some("Conta"));
    }
}
