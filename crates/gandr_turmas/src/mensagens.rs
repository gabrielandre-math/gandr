//! As mensagens do professor: o aviso para a turma, a mensagem para um grupo
//! ou um aluno e a conversa (ligada a uma entrega ou aberta pelo aluno).
//!
//! O texto fica guardado como uma lista de blocos (parágrafo, lista, código)
//! com pedaços dentro (texto com negrito ou itálico, link e campo). O campo é
//! uma peça, como `{primeiro_nome}`, que vira o dado de cada aluno na hora de
//! sair; sem o dado, vale o texto reserva, e sem reserva a mensagem não sai
//! para esse aluno até o professor resolver.
//!
//! Cada destinatário recebe a sua cópia, com só o próprio endereço no `Para`.
//! Nada de imagem escondida para saber se abriu: o que o professor vê é se a
//! mensagem foi lida dentro do Gandr.

use crate::banco::{erro, Banco};
use crate::json::Json;
use crate::tempo;
use rusqlite::{params, OptionalExtension};
use std::collections::HashMap;

/// Os campos que o professor pode pôr no texto, com o nome na tela.
pub const CAMPOS: &[(&str, &str)] = &[
    ("primeiro_nome", "Primeiro nome"),
    ("nome", "Nome completo"),
    ("turma", "Turma"),
    ("atividade", "Atividade"),
    ("prazo", "Prazo"),
    ("link", "Link da atividade"),
    ("professor", "Professor"),
    ("dias_sem_abrir", "Dias sem abrir"),
    ("ultimo_erro", "Último erro"),
    ("tentativas", "Tentativas usadas"),
    ("nota", "Nota"),
];

/// As situações para escolher a quem mandar.
pub const SITUACOES: &[(&str, &str, bool)] = &[
    // (id, nome na tela, precisa de atividade)
    ("turma", "Turma toda", false),
    ("nao_entregou", "Não entregou", true),
    ("atrasado", "Entregou atrasado", true),
    ("sem_nota", "Ainda sem nota", true),
    ("nota_abaixo", "Nota abaixo de", true),
    ("nota_acima", "Nota acima de", true),
    ("nao_abriu", "Não abriu a atividade", true),
    ("tentativas", "Usou todas as tentativas", true),
    ("erro", "Teve um erro", false),
    ("sem_abrir", "Não abre o Gandr há", false),
    ("escolhidos", "Alunos escolhidos", false),
];

/// Quem recebe, com os dados que os campos usam.
#[derive(Debug, Clone, PartialEq)]
pub struct Destinatario {
    pub conta: i64,
    pub nome: String,
    pub email: String,
    pub nota: Option<f64>,
    pub maximo: f64,
    pub tentativas: i64,
    pub visto: Option<i64>,
    pub ultimo_erro: Option<String>,
}

impl Destinatario {
    pub fn json(&self) -> Json {
        Json::objeto()
            .com("conta", self.conta)
            .com("nome", self.nome.as_str())
            .com("email", self.email.as_str())
            .com(
                "sem_email",
                self.email.trim().to_lowercase().ends_with(".invalid"),
            )
    }
}

/// A atividade da mensagem, para os campos atividade, prazo e link.
#[derive(Debug, Clone, Default)]
pub struct AtividadeDaMensagem {
    pub id: i64,
    pub titulo: String,
    pub prazo: Option<i64>,
}

/// O que vale para a mensagem toda: o servidor, a turma e quem manda.
#[derive(Debug, Clone, Default)]
pub struct Contexto {
    pub endereco: String,
    pub servidor: String,
    pub fuso: i64,
    pub turma_id: String,
    pub turma: String,
    pub cor: String,
    pub logo: Option<String>,
    pub professor: String,
    pub atividade: Option<AtividadeDaMensagem>,
    pub nota_no_email: bool,
}

impl Contexto {
    pub fn link_da_turma(&self) -> String {
        format!(
            "{}/editor/turmas.html#abrir={}",
            self.endereco.trim_end_matches('/'),
            self.turma_id
        )
    }
    pub fn link_da_atividade(&self) -> Option<String> {
        self.atividade.as_ref().map(|a| {
            format!(
                "{}/editor/?atividade={}",
                self.endereco.trim_end_matches('/'),
                a.id
            )
        })
    }
}

const DIAS: [&str; 7] = [
    "quinta", "sexta", "sábado", "domingo", "segunda", "terça", "quarta",
];

/// "sexta, 28/12 às 22:49", no fuso do servidor.
pub fn prazo_por_extenso(s: i64, fuso: i64) -> String {
    let local = s + fuso * 60;
    let dia = DIAS[local.div_euclid(86_400).rem_euclid(7) as usize];
    let (_, mes, d, h, mi, _, _) = tempo::civil(local);
    format!("{dia}, {d:02}/{mes:02} às {h:02}:{mi:02}")
}

fn num(x: f64) -> String {
    let t = format!("{x:.1}");
    t.trim_end_matches(".0").replace('.', ",")
}

/// Os valores dos campos para um aluno (o campo sem dado não entra).
pub fn dados_de(d: &Destinatario, ctx: &Contexto, agora: i64) -> HashMap<&'static str, String> {
    let mut m = HashMap::new();
    m.insert("nome", d.nome.clone());
    if let Some(p) = d.nome.split_whitespace().next() {
        m.insert("primeiro_nome", p.to_string());
    }
    m.insert("turma", ctx.turma.clone());
    m.insert("professor", ctx.professor.clone());
    if let Some(a) = &ctx.atividade {
        m.insert("atividade", a.titulo.clone());
        if let Some(p) = a.prazo {
            m.insert("prazo", prazo_por_extenso(p, ctx.fuso));
        }
        if let Some(l) = ctx.link_da_atividade() {
            m.insert("link", l);
        }
        m.insert("tentativas", d.tentativas.to_string());
        if ctx.nota_no_email {
            if let Some(n) = d.nota {
                m.insert("nota", format!("{} de {}", num(n), num(d.maximo)));
            }
        }
    }
    if let Some(v) = d.visto {
        m.insert("dias_sem_abrir", ((agora - v).max(0) / 86_400).to_string());
    }
    if let Some(e) = &d.ultimo_erro {
        m.insert("ultimo_erro", e.clone());
    }
    m
}

pub fn escapar(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Confere a lista de blocos que veio da tela: só os tipos conhecidos, com
/// limites de tamanho, e links só http(s) e mailto.
pub fn validar_corpo(j: &Json) -> Result<Json, String> {
    let blocos = j
        .lista()
        .ok_or("o texto da mensagem veio num formato desconhecido")?;
    if blocos.len() > 200 {
        return Err("a mensagem passou de 200 blocos".into());
    }
    let pedacos = |l: Option<&Json>| -> Result<Json, String> {
        let mut saida = Vec::new();
        for p in l.and_then(Json::lista).unwrap_or(&[]) {
            let t = p.obter("t").and_then(Json::texto).unwrap_or("");
            let v: String = p
                .obter("v")
                .and_then(Json::texto)
                .unwrap_or("")
                .chars()
                .take(5000)
                .collect();
            match t {
                "texto" => saida.push(
                    Json::objeto()
                        .com("t", "texto")
                        .com("v", v)
                        .com("b", p.obter("b").and_then(Json::logico).unwrap_or(false))
                        .com("i", p.obter("i").and_then(Json::logico).unwrap_or(false)),
                ),
                "link" => {
                    let href = p
                        .obter("href")
                        .and_then(Json::texto)
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    let ok = href.starts_with("https://")
                        || href.starts_with("http://")
                        || href.starts_with("mailto:");
                    if !ok || href.len() > 2000 {
                        return Err("o link precisa começar com https://".into());
                    }
                    saida.push(
                        Json::objeto()
                            .com("t", "link")
                            .com("v", v)
                            .com("href", href),
                    );
                }
                "campo" => {
                    let nome = p.obter("nome").and_then(Json::texto).unwrap_or("");
                    if !CAMPOS.iter().any(|(c, _)| *c == nome) {
                        return Err(format!("campo desconhecido: {nome}"));
                    }
                    let reserva: String = p
                        .obter("reserva")
                        .and_then(Json::texto)
                        .unwrap_or("")
                        .chars()
                        .take(200)
                        .collect();
                    saida.push(
                        Json::objeto()
                            .com("t", "campo")
                            .com("nome", nome)
                            .com("reserva", reserva),
                    );
                }
                _ => {}
            }
        }
        Ok(Json::Lista(saida))
    };
    let mut saida = Vec::new();
    for b in blocos {
        match b.obter("t").and_then(Json::texto).unwrap_or("p") {
            "lista" => {
                let mut itens = Vec::new();
                for i in b
                    .obter("itens")
                    .and_then(Json::lista)
                    .unwrap_or(&[])
                    .iter()
                    .take(100)
                {
                    itens.push(pedacos(Some(i))?);
                }
                saida.push(
                    Json::objeto()
                        .com("t", "lista")
                        .com("itens", Json::Lista(itens)),
                );
            }
            "codigo" => {
                let texto: String = b
                    .obter("texto")
                    .and_then(Json::texto)
                    .unwrap_or("")
                    .chars()
                    .take(8000)
                    .collect();
                saida.push(Json::objeto().com("t", "codigo").com("texto", texto));
            }
            _ => saida.push(
                Json::objeto()
                    .com("t", "p")
                    .com("c", pedacos(b.obter("c"))?),
            ),
        }
    }
    Ok(Json::Lista(saida))
}

/// O texto puro de um corpo (para a busca, a linha da caixa de entrada e o
/// aviso da plataforma), com os campos pelo nome.
pub fn resumo_do_corpo(corpo: &Json) -> String {
    let mut s = String::new();
    for b in corpo.lista().unwrap_or(&[]) {
        let linha = |l: Option<&Json>| -> String {
            l.and_then(Json::lista)
                .unwrap_or(&[])
                .iter()
                .map(|p| match p.obter("t").and_then(Json::texto) {
                    Some("campo") => {
                        let n = p.obter("nome").and_then(Json::texto).unwrap_or("");
                        CAMPOS
                            .iter()
                            .find(|(c, _)| *c == n)
                            .map(|(_, t)| format!("[{t}]"))
                            .unwrap_or_default()
                    }
                    _ => p.obter("v").and_then(Json::texto).unwrap_or("").to_string(),
                })
                .collect()
        };
        match b.obter("t").and_then(Json::texto) {
            Some("lista") => {
                for i in b.obter("itens").and_then(Json::lista).unwrap_or(&[]) {
                    s += &format!("- {}\n", linha(Some(i)));
                }
            }
            Some("codigo") => {
                s += &format!("{}\n", b.obter("texto").and_then(Json::texto).unwrap_or(""))
            }
            _ => s += &format!("{}\n", linha(b.obter("c"))),
        }
    }
    s.trim().to_string()
}

/// As palavras da linguagem, para colorir o código no e-mail.
const PALAVRAS: &[&str] = &[
    "var",
    "const",
    "se",
    "senao",
    "senão",
    "enquanto",
    "para",
    "de",
    "ate",
    "até",
    "passo",
    "faca",
    "faça",
    "funcao",
    "função",
    "retorne",
    "classe",
    "novo",
    "verdadeiro",
    "falso",
    "nulo",
    "e",
    "ou",
    "nao",
    "não",
    "pare",
    "continue",
    "escolha",
    "caso",
];

fn colorir_linha(l: &str) -> String {
    let mut s = String::new();
    let cs: Vec<char> = l.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c == '/' && cs.get(i + 1) == Some(&'/') {
            let resto: String = cs[i..].iter().collect();
            s += &format!(
                "<span style=\"color:#8a8578;font-style:italic\">{}</span>",
                escapar(&resto)
            );
            break;
        }
        if c == '"' {
            let mut j = i + 1;
            while j < cs.len() && cs[j] != '"' {
                j += 1;
            }
            let t: String = cs[i..(j + 1).min(cs.len())].iter().collect();
            s += &format!("<span style=\"color:#1f9e66\">{}</span>", escapar(&t));
            i = j + 1;
            continue;
        }
        if c.is_ascii_digit() {
            let mut j = i;
            while j < cs.len() && (cs[j].is_ascii_digit() || cs[j] == '.') {
                j += 1;
            }
            let t: String = cs[i..j].iter().collect();
            s += &format!("<span style=\"color:#b5532c\">{t}</span>");
            i = j;
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let mut j = i;
            while j < cs.len() && (cs[j].is_alphanumeric() || cs[j] == '_') {
                j += 1;
            }
            let t: String = cs[i..j].iter().collect();
            if PALAVRAS.contains(&t.as_str()) {
                s += &format!(
                    "<span style=\"color:#6d3fc0;font-weight:600\">{}</span>",
                    escapar(&t)
                );
            } else if cs.get(j) == Some(&'(') {
                s += &format!("<span style=\"color:#2563c9\">{}</span>", escapar(&t));
            } else {
                s += &escapar(&t);
            }
            i = j;
            continue;
        }
        s += &escapar(&c.to_string());
        i += 1;
    }
    s
}

/// O corpo em HTML (só o miolo) e em texto puro, com os dados do aluno. Os
/// campos sem dado e sem reserva vêm na lista de erro.
pub fn renderizar(
    corpo: &Json,
    dados: &HashMap<&'static str, String>,
) -> Result<(String, String), Vec<String>> {
    let mut faltam = Vec::new();
    let mut html = String::new();
    let mut texto = String::new();
    let pedacos = |l: Option<&Json>, faltam: &mut Vec<String>| -> (String, String) {
        let (mut h, mut t) = (String::new(), String::new());
        for p in l.and_then(Json::lista).unwrap_or(&[]) {
            let v = p.obter("v").and_then(Json::texto).unwrap_or("");
            match p.obter("t").and_then(Json::texto) {
                Some("link") => {
                    let href = p.obter("href").and_then(Json::texto).unwrap_or("");
                    let rotulo = if v.trim().is_empty() { href } else { v };
                    h += &format!(
                        "<a href=\"{}\" style=\"color:#1f7a52;text-decoration:underline\">{}</a>",
                        escapar(href),
                        escapar(rotulo)
                    );
                    t += &if rotulo == href {
                        href.to_string()
                    } else {
                        format!("{rotulo} ({href})")
                    };
                }
                Some("campo") => {
                    let nome = p.obter("nome").and_then(Json::texto).unwrap_or("");
                    let reserva = p.obter("reserva").and_then(Json::texto).unwrap_or("");
                    match dados.get(nome).filter(|x| !x.trim().is_empty()) {
                        Some(x) => {
                            if nome == "link" {
                                h += &format!(
                                    "<a href=\"{0}\" style=\"color:#1f7a52\">{0}</a>",
                                    escapar(x)
                                );
                            } else {
                                h += &escapar(x);
                            }
                            t += x;
                        }
                        None if !reserva.is_empty() => {
                            h += &escapar(reserva);
                            t += reserva;
                        }
                        None => {
                            if !faltam.iter().any(|f| f == nome) {
                                faltam.push(nome.to_string());
                            }
                        }
                    }
                }
                _ => {
                    let mut x = escapar(v).replace('\n', "<br>");
                    if p.obter("i").and_then(Json::logico) == Some(true) {
                        x = format!("<em>{x}</em>");
                    }
                    if p.obter("b").and_then(Json::logico) == Some(true) {
                        x = format!("<strong>{x}</strong>");
                    }
                    h += &x;
                    t += v;
                }
            }
        }
        (h, t)
    };
    for b in corpo.lista().unwrap_or(&[]) {
        match b.obter("t").and_then(Json::texto) {
            Some("lista") => {
                html += "<ul style=\"margin:0 0 16px;padding-left:22px\">";
                for i in b.obter("itens").and_then(Json::lista).unwrap_or(&[]) {
                    let (h, t) = pedacos(Some(i), &mut faltam);
                    html += &format!("<li style=\"margin:0 0 6px\">{h}</li>");
                    texto += &format!("- {t}\n");
                }
                html += "</ul>";
                texto += "\n";
            }
            Some("codigo") => {
                let c = b.obter("texto").and_then(Json::texto).unwrap_or("");
                let linhas: Vec<String> = c.lines().map(colorir_linha).collect();
                html += &format!(
                    "<pre class=\"g-codigo\" style=\"margin:0 0 16px;padding:14px 16px;border-radius:10px;background:#f5f3ee;border:1px solid #e3dfd7;font:13px/1.6 'JetBrains Mono',Menlo,Consolas,monospace;color:#161614;white-space:pre-wrap;word-break:break-word\">{}</pre>",
                    linhas.join("\n")
                );
                texto += &format!("{c}\n\n");
            }
            _ => {
                let (h, t) = pedacos(b.obter("c"), &mut faltam);
                html += &format!(
                    "<p style=\"margin:0 0 16px\">{}</p>",
                    if h.is_empty() { "&nbsp;".into() } else { h }
                );
                texto += &format!("{t}\n\n");
            }
        }
    }
    if faltam.is_empty() {
        Ok((html, texto.trim_end().to_string()))
    } else {
        Err(faltam)
    }
}

/// A página do e-mail: tabela de 600 px, a faixa na cor da turma com a logo,
/// o título, o texto, o botão e o rodapé que diz por que a pessoa recebeu.
/// `escuro`: força as cores do tema escuro (para a prévia).
pub fn pagina_html(
    ctx: &Contexto,
    titulo: &str,
    pre: &str,
    miolo: &str,
    botao: Option<(&str, &str)>,
    rodape: &str,
    escuro: bool,
) -> String {
    let cor = if ctx.cor.starts_with('#') && ctx.cor.len() == 7 {
        ctx.cor.as_str()
    } else {
        "#1f9e66"
    };
    let logo = ctx
        .logo
        .as_ref()
        .map(|l| {
            format!(
                "<img src=\"{}\" alt=\"\" height=\"32\" style=\"display:block;height:32px;width:auto;max-width:220px;border:0;padding:4px;border-radius:6px;background:transparent\">",
                escapar(l)
            )
        })
        .unwrap_or_else(|| format!("<span style=\"font:700 18px Onest,Helvetica,Arial,sans-serif;color:#161614\" class=\"g-tinta\">gandr<span style=\"color:{cor}\">.</span></span>"));
    let botao_html = botao
        .map(|(t, l)| {
            format!(
                "<table role=\"presentation\" cellpadding=\"0\" cellspacing=\"0\" style=\"margin:8px 0 4px\"><tr><td style=\"border-radius:9px;background:{cor}\"><a href=\"{}\" style=\"display:inline-block;padding:12px 20px;font:600 15px Onest,Helvetica,Arial,sans-serif;color:#ffffff;text-decoration:none;border-radius:9px\">{}</a></td></tr></table>",
                escapar(l),
                escapar(t)
            )
        })
        .unwrap_or_default();
    let classe = if escuro { " class=\"g-escuro\"" } else { "" };
    format!(
        r#"<!DOCTYPE html>
<html lang="pt-BR"{classe}>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<meta name="supported-color-schemes" content="light dark">
<title>{titulo_e}</title>
<style>
body{{margin:0;padding:0;background:#f1eee8}}
a{{color:#1f7a52}}
@media (max-width:620px){{.g-caixa{{width:100%!important;border-radius:0!important}}.g-miolo{{padding:22px 20px!important}}}}
@media (prefers-color-scheme:dark){{
body,.g-fundo{{background:#121211!important}}
.g-caixa{{background:#1b1b19!important;border-color:#2a2926!important}}
.g-tinta,.g-miolo,.g-miolo p,.g-miolo li,.g-titulo{{color:#ece9e3!important}}
.g-mudo{{color:#a8a399!important}}
.g-codigo{{background:#121211!important;border-color:#2a2926!important;color:#ece9e3!important}}
.g-faixa{{background:#24221f!important}}
a{{color:#5fd39b!important}}
}}
.g-escuro body,.g-escuro .g-fundo{{background:#121211!important}}
.g-escuro .g-caixa{{background:#1b1b19!important;border-color:#2a2926!important}}
.g-escuro .g-tinta,.g-escuro .g-miolo,.g-escuro .g-miolo p,.g-escuro .g-miolo li,.g-escuro .g-titulo{{color:#ece9e3!important}}
.g-escuro .g-mudo{{color:#a8a399!important}}
.g-escuro .g-codigo{{background:#121211!important;border-color:#2a2926!important;color:#ece9e3!important}}
.g-escuro .g-faixa{{background:#24221f!important}}
.g-escuro a{{color:#5fd39b!important}}
</style>
</head>
<body>
<div style="display:none;max-height:0;overflow:hidden;opacity:0">{pre_e}</div>
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" class="g-fundo" style="background:#f1eee8">
<tr><td align="center" style="padding:28px 12px">
<table role="presentation" width="600" cellpadding="0" cellspacing="0" class="g-caixa" style="width:600px;max-width:600px;background:#fffefb;border:1px solid #e3dfd7;border-radius:14px;overflow:hidden">
<tr><td class="g-faixa" style="padding:18px 28px;background:#f7f5f0;border-bottom:3px solid {cor}">{logo}</td></tr>
<tr><td class="g-miolo" style="padding:28px 32px 26px;font:16px/1.6 Onest,Helvetica,Arial,sans-serif;color:#161614">
<p class="g-mudo" style="margin:0 0 6px;font-size:13px;color:#6f6a60">{turma_e}</p>
<h1 class="g-titulo" style="margin:0 0 18px;font-size:22px;line-height:1.25;font-weight:650;color:#161614">{titulo_e}</h1>
{miolo}
{botao_html}
</td></tr>
<tr><td style="padding:18px 32px 24px;border-top:1px solid #e3dfd7;font:13px/1.5 Onest,Helvetica,Arial,sans-serif;color:#6f6a60" class="g-mudo">{rodape}</td></tr>
</table>
</td></tr>
</table>
</body>
</html>"#,
        titulo_e = escapar(titulo),
        pre_e = escapar(pre),
        turma_e = escapar(&ctx.turma),
    )
}

/// Uma mensagem guardada.
#[derive(Debug, Clone)]
pub struct Guardada {
    pub id: i64,
    pub turma: String,
    pub autor: i64,
    pub autor_nome: String,
    pub tipo: String,
    pub assunto: String,
    pub pre: String,
    pub corpo: Json,
    pub destino: Json,
    pub atividade: Option<i64>,
    pub estado: String,
    pub sai: Option<i64>,
    pub criada: i64,
    pub atualizada: i64,
    pub enviada: Option<i64>,
    pub fixada: bool,
    /// A atividade da entrega comentada, quando a mensagem é o retorno de
    /// uma nota (vira uma conversa ligada à entrega).
    pub entrega: Option<i64>,
    pub nota_no_email: bool,
    pub responder: bool,
}

impl Guardada {
    pub fn json(&self) -> Json {
        let o = |v: Option<i64>| v.map(Json::from).unwrap_or(Json::Nulo);
        Json::objeto()
            .com("id", self.id)
            .com("turma", self.turma.as_str())
            .com("autor", self.autor)
            .com("autor_nome", self.autor_nome.as_str())
            .com("tipo", self.tipo.as_str())
            .com("assunto", self.assunto.as_str())
            .com("pre", self.pre.as_str())
            .com("corpo", self.corpo.clone())
            .com("destino", self.destino.clone())
            .com("atividade", o(self.atividade))
            .com("estado", self.estado.as_str())
            .com("sai", o(self.sai))
            .com("criada", self.criada)
            .com("atualizada", self.atualizada)
            .com("enviada", o(self.enviada))
            .com("fixada", self.fixada)
            .com("entrega", o(self.entrega))
            .com("nota_no_email", self.nota_no_email)
            .com("responder", self.responder)
            .com("resumo", resumo_do_corpo(&self.corpo))
    }
}

const COLUNAS: &str = "m.id, m.turma, m.autor, COALESCE(c.nome, ''), m.tipo, m.assunto, m.pre, m.corpo, m.destino, m.atividade,
    m.estado, m.sai, m.criada, m.atualizada, m.enviada, m.fixada, m.entrega, m.nota_no_email, m.responder";

fn guardada_da_linha(r: &rusqlite::Row) -> rusqlite::Result<Guardada> {
    Ok(Guardada {
        id: r.get(0)?,
        turma: r.get(1)?,
        autor: r.get(2)?,
        autor_nome: r.get(3)?,
        tipo: r.get(4)?,
        assunto: r.get(5)?,
        pre: r.get(6)?,
        corpo: Json::ler(&r.get::<_, String>(7)?).unwrap_or(Json::Lista(vec![])),
        destino: Json::ler(&r.get::<_, String>(8)?).unwrap_or(Json::objeto()),
        atividade: r.get(9)?,
        estado: r.get(10)?,
        sai: r.get(11)?,
        criada: r.get(12)?,
        atualizada: r.get(13)?,
        enviada: r.get(14)?,
        fixada: r.get::<_, i64>(15)? != 0,
        entrega: r.get(16)?,
        nota_no_email: r.get::<_, i64>(17)? != 0,
        responder: r.get::<_, i64>(18)? != 0,
    })
}

/// O e-mail do servidor configurado pela tela (a senha fica num arquivo à
/// parte; aqui só a data em que foi gravada).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EmailDaTela {
    /// `smtp` ou `arquivo` (modo de teste: grava os e-mails numa pasta).
    pub modo: String,
    pub servidor: Option<String>,
    pub porta: Option<i64>,
    pub seguranca: Option<String>,
    pub usuario: Option<String>,
    pub remetente: String,
    pub responder_para: Option<String>,
    pub ritmo: i64,
    pub senha_quando: Option<i64>,
    pub atualizado: i64,
    pub por: String,
}

/// Os modelos que vêm com o Gandr: (id, nome, assunto, texto com campos entre
/// chaves). `{primeiro_nome}` vira peça de campo ao abrir na tela.
pub const MODELOS_PRONTOS: &[(&str, &str, &str, &str)] = &[
    ("lembrete", "Lembrete de prazo", "{atividade} fecha {prazo}", "Olá, {primeiro_nome}.\n\nA {atividade} fecha {prazo}. Ainda dá tempo: abra pelo link e entregue.\n\n{link}"),
    ("nao_entregou", "Não entregou", "{atividade}: ainda sem a sua entrega", "Olá, {primeiro_nome}.\n\nAinda não recebi a sua entrega da {atividade}. Se travou em alguma parte, me escreva por aqui que eu ajudo.\n\n{link}"),
    ("prorrogado", "Prazo prorrogado", "Novo prazo da {atividade}", "Olá, {primeiro_nome}.\n\nO prazo da {atividade} mudou para {prazo}.\n\n{link}"),
    ("nota", "Nota publicada", "Sua nota da {atividade} saiu", "Olá, {primeiro_nome}.\n\nA nota da {atividade} já está no Gandr, com o retorno de cada teste."),
    ("comentario", "Comentário na entrega", "Um retorno sobre a sua {atividade}", "Olá, {primeiro_nome}.\n\nDeixei um comentário na sua entrega da {atividade}. Você pode responder por lá."),
    ("boas_vindas", "Boas-vindas à turma", "Boas-vindas à {turma}", "Olá, {primeiro_nome}.\n\nBoas-vindas à {turma}. As atividades aparecem no Gandr com o prazo e a nota sai na hora, pelos testes. Qualquer dúvida, me escreva por aqui."),
    ("sumido", "Faz tempo que você não aparece", "Sentimos sua falta na {turma}", "Olá, {primeiro_nome}.\n\nFaz {dias_sem_abrir} dias que você não abre o Gandr. Se algo estiver atrapalhando, me conte. Dá para recuperar."),
    ("prova_marcada", "Prova marcada", "Prova da {turma} marcada", "Olá, {primeiro_nome}.\n\nA {atividade} está marcada para {prazo}. Ela abre no editor, no horário, e a nota sai pelos testes."),
    ("prova_amanha", "Prova amanhã", "A {atividade} é amanhã", "Olá, {primeiro_nome}.\n\nLembrete: a {atividade} é {prazo}. Chegue alguns minutos antes para abrir o editor com calma."),
    ("dica", "Dica do professor", "Uma dica para a {atividade}", "Olá, {primeiro_nome}.\n\nVi que muita gente parou no mesmo ponto da {atividade}. Uma dica: "),
];

/// Um texto com `{campo}` vira a lista de blocos (cada linha em branco
/// separa parágrafos).
pub fn corpo_de_texto(texto: &str) -> Json {
    let mut blocos = Vec::new();
    for par in texto.split("\n\n") {
        let mut pedacos = Vec::new();
        let mut resto = par;
        while let Some(i) = resto.find('{') {
            if let Some(j) = resto[i..].find('}') {
                let nome = &resto[i + 1..i + j];
                if CAMPOS.iter().any(|(c, _)| *c == nome) {
                    if i > 0 {
                        pedacos.push(Json::objeto().com("t", "texto").com("v", &resto[..i]));
                    }
                    let reserva = if nome == "primeiro_nome" { "aluno" } else { "" };
                    pedacos.push(
                        Json::objeto()
                            .com("t", "campo")
                            .com("nome", nome)
                            .com("reserva", reserva),
                    );
                    resto = &resto[i + j + 1..];
                    continue;
                }
            }
            break;
        }
        if !resto.is_empty() {
            pedacos.push(Json::objeto().com("t", "texto").com("v", resto));
        }
        blocos.push(Json::objeto().com("t", "p").com("c", Json::Lista(pedacos)));
    }
    Json::Lista(blocos)
}

/// As quatro mensagens automáticas: (id, nome, quando, modelo).
pub const REGRAS: &[(&str, &str, &str, &str)] = &[
    (
        "lembrete",
        "Lembrete antes do prazo",
        "24 horas antes do prazo, para quem ainda não entregou",
        "lembrete",
    ),
    (
        "prazo_passou",
        "Passou do prazo, ainda aceita",
        "quando o prazo passa e a atividade ainda aceita entrega atrasada",
        "nao_entregou",
    ),
    (
        "sumido",
        "Sumiu da turma",
        "quando o aluno passa 7 dias sem abrir o Gandr",
        "sumido",
    ),
    (
        "boas_vindas",
        "Boas-vindas",
        "quando o aluno entra na turma",
        "boas_vindas",
    ),
];

/// Quantas automáticas cada aluno recebe por dia, no máximo.
pub const TETO_DE_AUTOMATICAS: i64 = 2;

impl Banco {
    /// Grava o rascunho (novo ou o mesmo, enquanto é rascunho).
    pub fn salvar_mensagem(
        &self,
        id: Option<i64>,
        turma: &str,
        autor: i64,
        j: &Json,
        agora: i64,
    ) -> Result<i64, String> {
        let tipo = match j.obter("tipo").and_then(Json::texto).unwrap_or("mensagem") {
            t @ ("aviso" | "mensagem" | "conversa") => t,
            _ => return Err("tipo: aviso, mensagem ou conversa".into()),
        };
        let assunto: String = j
            .obter("assunto")
            .and_then(Json::texto)
            .unwrap_or("")
            .trim()
            .chars()
            .take(200)
            .collect();
        let pre: String = j
            .obter("pre")
            .and_then(Json::texto)
            .unwrap_or("")
            .trim()
            .chars()
            .take(200)
            .collect();
        let corpo = validar_corpo(j.obter("corpo").unwrap_or(&Json::Lista(vec![])))?;
        let destino = j
            .obter("destino")
            .cloned()
            .unwrap_or(Json::objeto().com("tipo", "turma"));
        let atividade = j.obter("atividade").and_then(Json::inteiro);
        let fixada = j.obter("fixada").and_then(Json::logico).unwrap_or(false) as i64;
        let nota = j
            .obter("nota_no_email")
            .and_then(Json::logico)
            .unwrap_or(false) as i64;
        let responder = j.obter("responder").and_then(Json::logico).unwrap_or(false) as i64;
        let entrega = j.obter("entrega").and_then(Json::inteiro);
        let c = self.c();
        match id {
            Some(id) => {
                let n = c
                    .execute(
                        "UPDATE mensagem SET tipo = ?3, assunto = ?4, pre = ?5, corpo = ?6, destino = ?7, atividade = ?8,
                                fixada = ?9, nota_no_email = ?10, responder = ?11, atualizada = ?12
                         WHERE id = ?1 AND turma = ?2 AND estado = 'rascunho'",
                        params![id, turma, tipo, assunto, pre, corpo.escrever(), destino.escrever(), atividade, fixada, nota, responder, agora],
                    )
                    .map_err(erro)?;
                if n == 0 {
                    return Err(
                        "esta mensagem já saiu ou está agendada; cancele o envio para editar"
                            .into(),
                    );
                }
                Ok(id)
            }
            None => {
                c.execute(
                    "INSERT INTO mensagem (turma, autor, tipo, assunto, pre, corpo, destino, atividade, estado, criada, atualizada,
                                           fixada, entrega, nota_no_email, responder)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'rascunho', ?9, ?9, ?10, ?11, ?12, ?13)",
                    params![turma, autor, tipo, assunto, pre, corpo.escrever(), destino.escrever(), atividade, agora, fixada, entrega, nota, responder],
                )
                .map_err(erro)?;
                Ok(c.last_insert_rowid())
            }
        }
    }

    pub fn mensagem(&self, id: i64) -> Option<Guardada> {
        self.c()
            .query_row(
                &format!("SELECT {COLUNAS} FROM mensagem m LEFT JOIN conta c ON c.id = m.autor WHERE m.id = ?1"),
                [id],
                guardada_da_linha,
            )
            .optional()
            .ok()
            .flatten()
    }

    /// As mensagens do professor na turma, com quantos receberam, leram e
    /// quantos e-mails falharam.
    pub fn mensagens_da_turma(&self, turma: &str) -> Json {
        let lista: Vec<Guardada> = {
            let c = self.c();
            c.prepare(&format!(
                "SELECT {COLUNAS} FROM mensagem m LEFT JOIN conta c ON c.id = m.autor
                 WHERE m.turma = ?1
                 ORDER BY COALESCE(m.enviada, m.sai, m.atualizada) DESC LIMIT 500"
            ))
            .and_then(|mut q| {
                q.query_map([turma], guardada_da_linha)
                    .map(|l| l.filter_map(Result::ok).collect())
            })
            .unwrap_or_default()
        };
        let itens: Vec<Json> = lista
            .iter()
            .map(|m| {
                let (para, lidas, falhas, respostas) = self.numeros_da_mensagem(m.id);
                m.json()
                    .com("para", para)
                    .com("lidas", lidas)
                    .com("falhas", falhas)
                    .com("respostas", respostas)
            })
            .collect();
        Json::objeto().com("mensagens", Json::Lista(itens))
    }

    fn numeros_da_mensagem(&self, id: i64) -> (i64, i64, i64, i64) {
        let c = self.c();
        let n = |sql: &str| -> i64 { c.query_row(sql, [id], |r| r.get(0)).unwrap_or(0) };
        (
            n("SELECT COUNT(*) FROM mensagem_para WHERE mensagem = ?1"),
            n("SELECT COUNT(*) FROM mensagem_para WHERE mensagem = ?1 AND lida IS NOT NULL"),
            n("SELECT COUNT(*) FROM email WHERE mensagem = ?1 AND enviado IS NULL AND proxima IS NULL AND pulado IS NULL"),
            n("SELECT COUNT(*) FROM resposta WHERE mensagem = ?1"),
        )
    }

    /// Agenda a saída (`sai` no futuro; agora + poucos segundos é o "Enviar"
    /// com tempo para desfazer).
    pub fn agendar_mensagem(
        &self,
        id: i64,
        turma: &str,
        sai: i64,
        agora: i64,
    ) -> Result<(), String> {
        let n = self
            .c()
            .execute(
                "UPDATE mensagem SET estado = 'agendada', sai = ?3, atualizada = ?4 WHERE id = ?1 AND turma = ?2 AND estado IN ('rascunho', 'agendada')",
                params![id, turma, sai, agora],
            )
            .map_err(erro)?;
        if n == 0 {
            return Err("esta mensagem já saiu".into());
        }
        Ok(())
    }

    /// Volta para rascunho (desfazer o envio ou cancelar o agendamento).
    pub fn cancelar_mensagem(&self, id: i64, turma: &str, agora: i64) -> Result<(), String> {
        let n = self
            .c()
            .execute(
                "UPDATE mensagem SET estado = 'rascunho', sai = NULL, atualizada = ?3 WHERE id = ?1 AND turma = ?2 AND estado = 'agendada'",
                params![id, turma, agora],
            )
            .map_err(erro)?;
        if n == 0 {
            return Err("tarde demais: a mensagem já saiu".into());
        }
        Ok(())
    }

    /// Apaga um rascunho (as enviadas ficam no registro).
    pub fn apagar_rascunho(&self, id: i64, turma: &str) -> Result<(), String> {
        let n = self
            .c()
            .execute(
                "DELETE FROM mensagem WHERE id = ?1 AND turma = ?2 AND estado = 'rascunho'",
                params![id, turma],
            )
            .map_err(erro)?;
        if n == 0 {
            return Err("só rascunho pode ser apagado; as enviadas ficam no registro".into());
        }
        Ok(())
    }

    /// As agendadas cuja hora chegou: passam para `enviando` (uma vez só).
    pub fn mensagens_na_vez(&self, agora: i64) -> Vec<i64> {
        let c = self.c();
        let ids: Vec<i64> = c
            .prepare("SELECT id FROM mensagem WHERE estado = 'agendada' AND sai <= ?1 ORDER BY sai")
            .and_then(|mut q| {
                q.query_map([agora], |r| r.get(0))
                    .map(|l| l.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        ids.into_iter()
            .filter(|id| {
                c.execute(
                    "UPDATE mensagem SET estado = 'enviando' WHERE id = ?1 AND estado = 'agendada'",
                    [id],
                )
                .unwrap_or(0)
                    == 1
            })
            .collect()
    }

    pub fn mensagem_enviada(&self, id: i64, agora: i64) {
        let _ = self.c().execute(
            "UPDATE mensagem SET estado = 'enviada', enviada = ?2 WHERE id = ?1",
            params![id, agora],
        );
    }

    /// Anota quem recebeu, com a notificação e o e-mail de cada um.
    pub fn anotar_destinatario(
        &self,
        mensagem: i64,
        conta: i64,
        notificacao: Option<i64>,
        email: Option<i64>,
        falta: Option<&str>,
    ) {
        let _ = self.c().execute(
            "INSERT OR REPLACE INTO mensagem_para (mensagem, conta, notificacao, email, falta) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![mensagem, conta, notificacao, email, falta],
        );
    }

    /// Marca a mensagem como lida pelo aluno (abriu dentro do Gandr).
    pub fn ler_mensagem(&self, mensagem: i64, conta: i64, agora: i64) {
        let c = self.c();
        let _ = c.execute(
            "UPDATE mensagem_para SET lida = ?3 WHERE mensagem = ?1 AND conta = ?2 AND lida IS NULL",
            params![mensagem, conta, agora],
        );
        let _ = c.execute(
            "UPDATE notificacao SET lida = ?3 WHERE conta = ?2 AND lida IS NULL AND id IN
               (SELECT notificacao FROM mensagem_para WHERE mensagem = ?1 AND conta = ?2)",
            params![mensagem, conta, agora],
        );
    }

    /// Para cada destinatário: lida no Gandr, a situação do e-mail e o motivo
    /// da falha.
    pub fn acompanhamento(&self, mensagem: i64) -> Json {
        let c = self.c();
        let itens: Vec<Json> = c
            .prepare(
                "SELECT p.conta, COALESCE(c.nome, ''), COALESCE(c.email, ''), p.lida, p.falta,
                        e.id, e.enviado, e.proxima, e.erro, e.pulado, e.tentativas,
                        (SELECT COUNT(*) FROM resposta r WHERE r.mensagem = p.mensagem AND r.aluno = p.conta)
                 FROM mensagem_para p LEFT JOIN conta c ON c.id = p.conta LEFT JOIN email e ON e.id = p.email
                 WHERE p.mensagem = ?1 ORDER BY c.nome COLLATE NOCASE",
            )
            .and_then(|mut q| {
                q.query_map([mensagem], |r| {
                    let email_id: Option<i64> = r.get(5)?;
                    let enviado: Option<i64> = r.get(6)?;
                    let proxima: Option<i64> = r.get(7)?;
                    let erro_txt: Option<String> = r.get(8)?;
                    let pulado: Option<i64> = r.get(9)?;
                    let tentativas: i64 = r.get(10).unwrap_or(0);
                    let falta: Option<String> = r.get(4)?;
                    let endereco: String = r.get(2)?;
                    let estado = if falta.is_some() {
                        "faltou_dado"
                    } else if email_id.is_none() {
                        if endereco.ends_with(".invalid") { "sem_email" } else { "so_plataforma" }
                    } else if enviado.is_some() {
                        "enviado"
                    } else if pulado.is_some() {
                        "lido_antes"
                    } else if proxima.is_none() {
                        "falhou"
                    } else if tentativas > 0 {
                        "nova_tentativa"
                    } else {
                        "na_fila"
                    };
                    Ok(Json::objeto()
                        .com("conta", r.get::<_, i64>(0)?)
                        .com("nome", r.get::<_, String>(1)?)
                        .com("email", endereco)
                        .com("lida", r.get::<_, Option<i64>>(3)?.map(Json::from).unwrap_or(Json::Nulo))
                        .com("estado", estado)
                        .com("falta", falta.map(Json::from).unwrap_or(Json::Nulo))
                        .com("quando", enviado.or(proxima).map(Json::from).unwrap_or(Json::Nulo))
                        .com("erro", erro_txt.map(|e| Json::from(crate::email::traduzir_erro_smtp(&e))).unwrap_or(Json::Nulo))
                        .com("respostas", r.get::<_, i64>(11)?))
                })
                .map(|l| l.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        Json::Lista(itens)
    }

    /// Os e-mails que falharam de uma mensagem voltam para a fila agora.
    pub fn reenviar_falhas(&self, mensagem: i64, agora: i64) -> Result<usize, String> {
        self.c()
            .execute(
                "UPDATE email SET proxima = ?2, tentativas = 0, erro = NULL
                 WHERE mensagem = ?1 AND enviado IS NULL AND proxima IS NULL AND pulado IS NULL",
                params![mensagem, agora],
            )
            .map_err(erro)
    }

    /// Uma resposta no fio de um aluno (`aluno`: de quem é o fio).
    pub fn responder(
        &self,
        mensagem: i64,
        aluno: i64,
        autor: i64,
        texto: &str,
        agora: i64,
    ) -> Result<i64, String> {
        let texto = texto.trim();
        if texto.is_empty() {
            return Err("escreva a resposta".into());
        }
        if texto.chars().count() > 5000 {
            return Err("a resposta passou de 5.000 caracteres".into());
        }
        let c = self.c();
        c.execute(
            "INSERT INTO resposta (mensagem, aluno, autor, texto, criada) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![mensagem, aluno, autor, texto, agora],
        )
        .map_err(erro)?;
        Ok(c.last_insert_rowid())
    }

    /// O fio de um aluno numa mensagem.
    pub fn fio(&self, mensagem: i64, aluno: i64) -> Json {
        let c = self.c();
        let itens: Vec<Json> = c
            .prepare(
                "SELECT r.id, r.autor, COALESCE(c.nome, ''), r.texto, r.criada FROM resposta r LEFT JOIN conta c ON c.id = r.autor
                 WHERE r.mensagem = ?1 AND r.aluno = ?2 ORDER BY r.id",
            )
            .and_then(|mut q| {
                q.query_map(params![mensagem, aluno], |r| {
                    Ok(Json::objeto()
                        .com("id", r.get::<_, i64>(0)?)
                        .com("autor", r.get::<_, i64>(1)?)
                        .com("nome", r.get::<_, String>(2)?)
                        .com("texto", r.get::<_, String>(3)?)
                        .com("criada", r.get::<_, i64>(4)?))
                })
                .map(|l| l.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        Json::Lista(itens)
    }

    /// Se a conta pode ver a mensagem: é professora da turma, escreveu ou
    /// recebeu.
    pub fn pode_ver_mensagem(&self, m: &Guardada, conta: i64) -> bool {
        if m.autor == conta || self.papel_na_turma(&m.turma, conta).as_deref() == Some("professor")
        {
            return true;
        }
        self.c()
            .query_row(
                "SELECT 1 FROM mensagem_para WHERE mensagem = ?1 AND conta = ?2",
                params![m.id, conta],
                |_| Ok(()),
            )
            .optional()
            .ok()
            .flatten()
            .is_some()
    }

    /// O que o aluno recebeu na turma (e as conversas que ele abriu), da
    /// mais nova para a mais velha, os avisos fixados primeiro.
    pub fn mensagens_do_aluno(&self, turma: &str, conta: i64) -> Json {
        let lista: Vec<(Guardada, Option<i64>)> = {
            let c = self.c();
            c.prepare(&format!(
                "SELECT {COLUNAS}, p.lida FROM mensagem m LEFT JOIN conta c ON c.id = m.autor
                 LEFT JOIN mensagem_para p ON p.mensagem = m.id AND p.conta = ?2
                 WHERE m.turma = ?1 AND m.estado = 'enviada' AND (p.conta IS NOT NULL OR m.autor = ?2)
                 ORDER BY m.fixada DESC, m.enviada DESC LIMIT 200"
            ))
            .and_then(|mut q| q.query_map(params![turma, conta], |r| Ok((guardada_da_linha(r)?, r.get(19)?))).map(|l| l.filter_map(Result::ok).collect()))
            .unwrap_or_default()
        };
        let itens: Vec<Json> = lista
            .into_iter()
            .map(|(m, lida)| {
                let fio = self.fio(m.id, conta);
                let n = fio.lista().map(|l| l.len()).unwrap_or(0) as i64;
                let lida = if m.autor == conta {
                    Some(m.criada)
                } else {
                    lida
                };
                m.json()
                    .com("lida", lida.map(Json::from).unwrap_or(Json::Nulo))
                    .com("respostas", n)
                    .com("fio", fio)
            })
            .collect();
        Json::objeto().com("mensagens", Json::Lista(itens))
    }

    /// Os modelos da turma e do professor, depois dos prontos.
    pub fn modelos(&self, turma: &str, conta: i64) -> Json {
        let mut itens: Vec<Json> = MODELOS_PRONTOS
            .iter()
            .map(|(id, nome, assunto, texto)| {
                Json::objeto()
                    .com("id", format!("pronto:{id}"))
                    .com("nome", *nome)
                    .com(
                        "assunto",
                        corpo_de_texto(assunto)
                            .lista()
                            .and_then(|l| l.first().cloned())
                            .unwrap_or(Json::Nulo),
                    )
                    .com("corpo", corpo_de_texto(texto))
                    .com("pronto", true)
            })
            .collect();
        let c = self.c();
        let meus: Vec<Json> = c
            .prepare("SELECT id, nome, assunto, corpo, turma FROM modelo WHERE (turma = ?1 OR (turma IS NULL AND dono = ?2)) ORDER BY nome")
            .and_then(|mut q| {
                q.query_map(params![turma, conta], |r| {
                    Ok(Json::objeto()
                        .com("id", format!("meu:{}", r.get::<_, i64>(0)?))
                        .com("nome", r.get::<_, String>(1)?)
                        .com("assunto", corpo_de_texto(&r.get::<_, String>(2)?).lista().and_then(|l| l.first().cloned()).unwrap_or(Json::Nulo))
                        .com("corpo", Json::ler(&r.get::<_, String>(3)?).unwrap_or(Json::Lista(vec![])))
                        .com("da_turma", r.get::<_, Option<String>>(4)?.is_some())
                        .com("pronto", false))
                })
                .map(|l| l.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        itens.extend(meus);
        Json::objeto().com("modelos", Json::Lista(itens))
    }

    /// Guarda um modelo do professor (da turma ou só dele).
    #[allow(clippy::too_many_arguments)]
    pub fn salvar_modelo(
        &self,
        turma: &str,
        conta: i64,
        nome: &str,
        assunto: &str,
        corpo: &Json,
        da_turma: bool,
        agora: i64,
    ) -> Result<i64, String> {
        let nome: String = nome.trim().chars().take(80).collect();
        if nome.is_empty() {
            return Err("dê um nome ao modelo".into());
        }
        let corpo = validar_corpo(corpo)?;
        let c = self.c();
        c.execute(
            "INSERT INTO modelo (dono, turma, nome, assunto, corpo, criado) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![conta, da_turma.then_some(turma), nome, assunto, corpo.escrever(), agora],
        )
        .map_err(erro)?;
        Ok(c.last_insert_rowid())
    }

    pub fn apagar_modelo(&self, turma: &str, conta: i64, id: i64) -> Result<(), String> {
        self.c()
            .execute(
                "DELETE FROM modelo WHERE id = ?1 AND (turma = ?2 OR dono = ?3)",
                params![id, turma, conta],
            )
            .map(|_| ())
            .map_err(erro)
    }

    /// As regras automáticas da turma, com o texto (o do modelo, se o
    /// professor não mudou) e as últimas execuções.
    pub fn regras(&self, turma: &str) -> Json {
        let itens: Vec<Json> = REGRAS
            .iter()
            .map(|(id, nome, quando, modelo)| {
                let (ligada, assunto, corpo): (bool, Option<String>, Option<String>) = self
                    .c()
                    .query_row(
                        "SELECT ligada, assunto, corpo FROM regra WHERE turma = ?1 AND tipo = ?2",
                        params![turma, id],
                        |r| Ok((r.get::<_, i64>(0)? != 0, r.get(1)?, r.get(2)?)),
                    )
                    .optional()
                    .ok()
                    .flatten()
                    .unwrap_or((false, None, None));
                let pronto = MODELOS_PRONTOS.iter().find(|m| m.0 == *modelo).unwrap();
                let enviadas: i64 = self
                    .c()
                    .query_row(
                        "SELECT COUNT(*) FROM regra_envio WHERE turma = ?1 AND tipo = ?2",
                        params![turma, id],
                        |r| r.get(0),
                    )
                    .unwrap_or(0);
                let ultima: Option<i64> = self
                    .c()
                    .query_row(
                        "SELECT MAX(quando) FROM regra_envio WHERE turma = ?1 AND tipo = ?2",
                        params![turma, id],
                        |r| r.get(0),
                    )
                    .ok()
                    .flatten();
                Json::objeto()
                    .com("id", *id)
                    .com("nome", *nome)
                    .com("quando", *quando)
                    .com("ligada", ligada)
                    .com("assunto", assunto.unwrap_or_else(|| pronto.2.to_string()))
                    .com(
                        "corpo",
                        corpo
                            .and_then(|c| Json::ler(&c).ok())
                            .unwrap_or_else(|| corpo_de_texto(pronto.3)),
                    )
                    .com("enviadas", enviadas)
                    .com("ultima", ultima.map(Json::from).unwrap_or(Json::Nulo))
            })
            .collect();
        Json::objeto()
            .com("regras", Json::Lista(itens))
            .com("teto", TETO_DE_AUTOMATICAS)
    }

    pub fn salvar_regra(
        &self,
        turma: &str,
        tipo: &str,
        j: &Json,
        agora: i64,
    ) -> Result<(), String> {
        if !REGRAS.iter().any(|r| r.0 == tipo) {
            return Err("regra desconhecida".into());
        }
        let ligada = j.obter("ligada").and_then(Json::logico);
        let assunto = j
            .obter("assunto")
            .and_then(Json::texto)
            .map(|s| s.trim().chars().take(200).collect::<String>());
        let corpo = match j.obter("corpo") {
            Some(c) => Some(validar_corpo(c)?.escrever()),
            None => None,
        };
        let c = self.c();
        c.execute(
            "INSERT INTO regra (turma, tipo, ligada, assunto, corpo, desde) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (turma, tipo) DO UPDATE SET ligada = COALESCE(?3, ligada), assunto = COALESCE(?4, assunto),
                 corpo = COALESCE(?5, corpo), desde = CASE WHEN ?3 = 1 AND ligada = 0 THEN ?6 ELSE desde END",
            params![turma, tipo, ligada.map(|l| l as i64), assunto, corpo, agora],
        )
        .map(|_| ())
        .map_err(erro)
    }

    /// As regras ligadas: (turma, tipo, assunto, corpo, desde).
    #[allow(clippy::type_complexity)]
    pub fn regras_ligadas(&self) -> Vec<(String, String, Option<String>, Option<String>, i64)> {
        let c = self.c();
        c.prepare("SELECT r.turma, r.tipo, r.assunto, r.corpo, r.desde FROM regra r JOIN turma t ON t.id = r.turma WHERE r.ligada = 1 AND t.arquivada IS NULL")
            .and_then(|mut q| q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map(|l| l.filter_map(Result::ok).collect()))
            .unwrap_or_default()
    }

    /// Se a regra já mandou para este aluno (nesta atividade).
    pub fn regra_ja_mandou(&self, turma: &str, tipo: &str, conta: i64, atividade: i64) -> bool {
        self.c()
            .query_row(
                "SELECT 1 FROM regra_envio WHERE turma = ?1 AND tipo = ?2 AND conta = ?3 AND atividade = ?4",
                params![turma, tipo, conta, atividade],
                |_| Ok(()),
            )
            .optional()
            .ok()
            .flatten()
            .is_some()
    }

    /// Quantas automáticas o aluno recebeu nas últimas 24 horas.
    pub fn automaticas_do_dia(&self, conta: i64, agora: i64) -> i64 {
        self.c()
            .query_row(
                "SELECT COUNT(*) FROM regra_envio WHERE conta = ?1 AND quando > ?2",
                params![conta, agora - 86_400],
                |r| r.get(0),
            )
            .unwrap_or(0)
    }

    pub fn anotar_regra(&self, turma: &str, tipo: &str, conta: i64, atividade: i64, agora: i64) {
        let _ = self.c().execute(
            "INSERT OR IGNORE INTO regra_envio (turma, tipo, conta, atividade, quando) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![turma, tipo, conta, atividade, agora],
        );
    }

    /// Os alunos da turma com os dados de uma atividade (ou sem atividade),
    /// tirados da mesa do professor.
    pub fn alunos_para_mensagem(
        &self,
        turma: &str,
        atividade: Option<i64>,
        agora: i64,
    ) -> Vec<(Destinatario, Json)> {
        let mesa = self.mesa(turma, agora);
        let vazio: [Json; 0] = [];
        let atividades = mesa
            .obter("atividades")
            .and_then(Json::lista)
            .unwrap_or(&vazio);
        let k = atividade.and_then(|id| {
            atividades
                .iter()
                .position(|a| a.obter("id").and_then(Json::inteiro) == Some(id))
        });
        let maximo = k
            .and_then(|k| atividades[k].obter("nota_maxima").and_then(Json::numero))
            .unwrap_or(10.0);
        let alunos = mesa.obter("alunos").and_then(Json::lista).unwrap_or(&vazio);
        let celulas = mesa
            .obter("celulas")
            .and_then(Json::lista)
            .unwrap_or(&vazio);
        let estados = mesa
            .obter("estados")
            .and_then(Json::lista)
            .unwrap_or(&vazio);
        let vistos = mesa.obter("vistos");
        alunos
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let conta = a.obter("conta").and_then(Json::inteiro).unwrap_or(0);
                let cel = k
                    .and_then(|k| {
                        celulas
                            .get(i)
                            .and_then(Json::lista)
                            .and_then(|l| l.get(k))
                            .cloned()
                    })
                    .unwrap_or(Json::objeto());
                let est = k
                    .and_then(|k| {
                        estados
                            .get(i)
                            .and_then(Json::lista)
                            .and_then(|l| l.get(k))
                            .cloned()
                    })
                    .unwrap_or(Json::objeto());
                let ultimo_erro = estados
                    .get(i)
                    .and_then(Json::lista)
                    .unwrap_or(&vazio)
                    .iter()
                    .filter_map(|e| {
                        e.obter("erro")
                            .and_then(|x| x.obter("codigo"))
                            .and_then(Json::texto)
                    })
                    .next_back()
                    .map(String::from);
                let d = Destinatario {
                    conta,
                    nome: a
                        .obter("nome")
                        .and_then(Json::texto)
                        .unwrap_or("")
                        .to_string(),
                    email: a
                        .obter("email")
                        .and_then(Json::texto)
                        .unwrap_or("")
                        .to_string(),
                    nota: cel.obter("nota").and_then(Json::numero),
                    maximo,
                    tentativas: cel.obter("tentativas").and_then(Json::inteiro).unwrap_or(0),
                    visto: vistos
                        .and_then(|v| v.obter(&format!("conta:{conta}")))
                        .and_then(Json::inteiro),
                    ultimo_erro,
                };
                let extra = Json::objeto()
                    .com("estado", est.obter("estado").cloned().unwrap_or(Json::Nulo))
                    .com(
                        "atrasada",
                        est.obter("atrasada").cloned().unwrap_or(Json::Nulo),
                    )
                    .com(
                        "erros",
                        Json::Lista(
                            estados
                                .get(i)
                                .and_then(Json::lista)
                                .unwrap_or(&vazio)
                                .iter()
                                .filter_map(|e| {
                                    e.obter("erro").and_then(|x| x.obter("codigo")).cloned()
                                })
                                .collect(),
                        ),
                    )
                    .com(
                        "limite",
                        k.and_then(|k| atividades[k].obter("tentativas").and_then(Json::inteiro))
                            .unwrap_or(0),
                    );
                (d, extra)
            })
            .collect()
    }

    /// Quem recebe, pela situação escolhida. A lista é calculada na hora
    /// (no envio agendado, de novo na hora de sair).
    pub fn destinatarios(
        &self,
        turma: &str,
        destino: &Json,
        atividade: Option<i64>,
        agora: i64,
    ) -> Vec<Destinatario> {
        let tipo = destino
            .obter("tipo")
            .and_then(Json::texto)
            .unwrap_or("turma");
        let valor = destino.obter("valor").and_then(Json::numero).unwrap_or(0.0);
        let codigo = destino.obter("codigo").and_then(Json::texto).unwrap_or("");
        let ids = |nome: &str| -> Vec<i64> {
            destino
                .obter(nome)
                .and_then(Json::lista)
                .unwrap_or(&[])
                .iter()
                .filter_map(Json::inteiro)
                .collect()
        };
        let escolhidos = ids("contas");
        let tirados = ids("tirados");
        self.alunos_para_mensagem(turma, atividade, agora)
            .into_iter()
            .filter(|(d, x)| {
                let estado = x.obter("estado").and_then(Json::texto).unwrap_or("");
                let entregou = matches!(estado, "completa" | "parcial" | "avaliar");
                match tipo {
                    "turma" => true,
                    "escolhidos" => escolhidos.contains(&d.conta),
                    "nao_entregou" => atividade.is_some() && !entregou,
                    "atrasado" => {
                        entregou && x.obter("atrasada").and_then(Json::logico) == Some(true)
                    }
                    "sem_nota" => atividade.is_some() && d.nota.is_none(),
                    "nota_abaixo" => d.nota.is_some_and(|n| n < valor),
                    "nota_acima" => d.nota.is_some_and(|n| n > valor),
                    "nao_abriu" => atividade.is_some() && estado == "nao_abriu",
                    "tentativas" => {
                        let lim = x.obter("limite").and_then(Json::inteiro).unwrap_or(0);
                        lim > 0 && d.tentativas >= lim
                    }
                    "erro" => x
                        .obter("erros")
                        .and_then(Json::lista)
                        .unwrap_or(&[])
                        .iter()
                        .any(|e| e.texto() == Some(codigo)),
                    "sem_abrir" => d
                        .visto
                        .is_none_or(|v| agora - v >= (valor.max(1.0) as i64) * 86_400),
                    _ => false,
                }
            })
            .map(|(d, _)| d)
            .filter(|d| !tirados.contains(&d.conta))
            .collect()
    }

    /// O e-mail configurado pela tela, se houver.
    pub fn email_da_tela(&self) -> Option<EmailDaTela> {
        self.c()
            .query_row(
                "SELECT modo, servidor, porta, seguranca, usuario, remetente, responder_para, ritmo, senha_quando, atualizado, por
                 FROM email_tela WHERE id = 1",
                [],
                |r| {
                    Ok(EmailDaTela {
                        modo: r.get(0)?,
                        servidor: r.get(1)?,
                        porta: r.get(2)?,
                        seguranca: r.get(3)?,
                        usuario: r.get(4)?,
                        remetente: r.get(5)?,
                        responder_para: r.get(6)?,
                        ritmo: r.get(7)?,
                        senha_quando: r.get(8)?,
                        atualizado: r.get(9)?,
                        por: r.get(10)?,
                    })
                },
            )
            .optional()
            .ok()
            .flatten()
    }

    pub fn gravar_email_da_tela(&self, e: &EmailDaTela) -> Result<(), String> {
        self.c()
            .execute(
                "INSERT INTO email_tela (id, modo, servidor, porta, seguranca, usuario, remetente, responder_para, ritmo, senha_quando, atualizado, por)
                 VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                 ON CONFLICT (id) DO UPDATE SET modo = ?1, servidor = ?2, porta = ?3, seguranca = ?4, usuario = ?5, remetente = ?6,
                     responder_para = ?7, ritmo = ?8, senha_quando = ?9, atualizado = ?10, por = ?11",
                params![e.modo, e.servidor, e.porta, e.seguranca, e.usuario, e.remetente, e.responder_para, e.ritmo, e.senha_quando, e.atualizado, e.por],
            )
            .map(|_| ())
            .map_err(erro)
    }

    pub fn apagar_email_da_tela(&self) -> Result<(), String> {
        self.c()
            .execute("DELETE FROM email_tela", [])
            .map(|_| ())
            .map_err(erro)
    }

    /// As mensagens com e-mails que falharam de vez e ainda não avisadas ao
    /// professor: (mensagem, quantos). Marca como avisadas.
    pub fn falhas_novas_de_mensagens(&self) -> Vec<(i64, i64)> {
        let c = self.c();
        let v: Vec<(i64, i64)> = c
            .prepare(
                "SELECT mensagem, COUNT(*) FROM email WHERE mensagem IS NOT NULL AND enviado IS NULL AND proxima IS NULL
                   AND pulado IS NULL AND avisado IS NULL GROUP BY mensagem",
            )
            .and_then(|mut q| q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map(|l| l.filter_map(Result::ok).collect()))
            .unwrap_or_default();
        let _ = c.execute(
            "UPDATE email SET avisado = 1 WHERE mensagem IS NOT NULL AND enviado IS NULL AND proxima IS NULL AND pulado IS NULL AND avisado IS NULL",
            [],
        );
        v
    }

    /// Tudo o que a conta escreveu e recebeu, para "meus dados".
    pub fn mensagens_da_conta(&self, conta: i64) -> Json {
        let c = self.c();
        let recebidas: Vec<Json> = c
            .prepare(
                "SELECT m.assunto, m.enviada, p.lida FROM mensagem_para p JOIN mensagem m ON m.id = p.mensagem WHERE p.conta = ?1 ORDER BY m.enviada",
            )
            .and_then(|mut q| {
                q.query_map([conta], |r| {
                    Ok(Json::objeto()
                        .com("assunto", r.get::<_, String>(0)?)
                        .com("enviada", r.get::<_, Option<i64>>(1)?.map(Json::from).unwrap_or(Json::Nulo))
                        .com("lida", r.get::<_, Option<i64>>(2)?.map(Json::from).unwrap_or(Json::Nulo)))
                })
                .map(|l| l.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        let respostas: Vec<Json> = c
            .prepare("SELECT texto, criada FROM resposta WHERE autor = ?1 ORDER BY id")
            .and_then(|mut q| {
                q.query_map([conta], |r| {
                    Ok(Json::objeto()
                        .com("texto", r.get::<_, String>(0)?)
                        .com("criada", r.get::<_, i64>(1)?))
                })
                .map(|l| l.filter_map(Result::ok).collect())
            })
            .unwrap_or_default();
        Json::objeto()
            .com("recebidas", Json::Lista(recebidas))
            .com("respostas", Json::Lista(respostas))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ctx() -> Contexto {
        Contexto {
            endereco: "https://turmas.exemplo.br".into(),
            servidor: "Turmas".into(),
            fuso: -180,
            turma_id: "t1".into(),
            turma: "Algoritmos I".into(),
            cor: "#6d3fc0".into(),
            logo: None,
            professor: "Gabriel André".into(),
            atividade: Some(AtividadeDaMensagem {
                id: 3,
                titulo: "Lista 2".into(),
                prazo: Some(1_798_000_000),
            }),
            nota_no_email: false,
        }
    }

    fn aluno() -> Destinatario {
        Destinatario {
            conta: 7,
            nome: "Ana Souza".into(),
            email: "ana@exemplo.test".into(),
            nota: Some(8.5),
            maximo: 10.0,
            tentativas: 2,
            visto: None,
            ultimo_erro: None,
        }
    }

    #[test]
    fn campos_viram_dados_e_reserva() {
        let corpo = corpo_de_texto(
            "Olá, {primeiro_nome}.\n\nA {atividade} fecha {prazo}. Sua nota: {nota}",
        );
        let dados = dados_de(&aluno(), &ctx(), 0);
        // a nota não vai no e-mail sem o professor ligar: falta o campo
        let r = renderizar(&corpo, &dados);
        assert_eq!(r.unwrap_err(), vec!["nota".to_string()]);
        let mut c = ctx();
        c.nota_no_email = true;
        let (html, texto) = renderizar(&corpo, &dados_de(&aluno(), &c, 0)).unwrap();
        assert!(
            texto.starts_with("Olá, Ana.\n\nA Lista 2 fecha "),
            "{texto}"
        );
        assert!(texto.ends_with("Sua nota: 8,5 de 10"), "{texto}");
        assert!(html.contains("<p style"));
        // sem nome, vale a reserva "aluno"
        let mut sem = aluno();
        sem.nome = String::new();
        let (_, t) = renderizar(
            &corpo_de_texto("Olá, {primeiro_nome}."),
            &dados_de(&sem, &ctx(), 0),
        )
        .unwrap();
        assert_eq!(t, "Olá, aluno.");
    }

    #[test]
    fn corpo_recusa_link_estranho_e_escapa_html() {
        let j = Json::ler(r#"[{"t":"p","c":[{"t":"link","v":"x","href":"javascript:alert(1)"}]}]"#)
            .unwrap();
        assert!(validar_corpo(&j).is_err());
        let j = Json::ler(r#"[{"t":"p","c":[{"t":"texto","v":"<script>","b":true}]},{"t":"codigo","texto":"escreva(\"oi\") // fim"}]"#).unwrap();
        let c = validar_corpo(&j).unwrap();
        let (html, _) = renderizar(&c, &HashMap::new()).unwrap();
        assert!(html.contains("<strong>&lt;script&gt;</strong>"));
        assert!(html.contains("&quot;oi&quot;"));
        let pagina = pagina_html(
            &ctx(),
            "Título",
            "pré",
            &html,
            Some(("Abrir no Gandr", "https://turmas.exemplo.br/x")),
            "rodapé",
            false,
        );
        assert!(pagina.contains("prefers-color-scheme:dark"));
        assert!(
            !pagina.contains("<img"),
            "sem logo e sem imagem de rastreio"
        );
    }

    #[test]
    fn prazo_com_dia_da_semana() {
        // 1970-01-01 era quinta; 01/01/1970 00:00 UTC no fuso -180 é quarta 21:00
        assert_eq!(prazo_por_extenso(0, -180), "quarta, 31/12 às 21:00");
        assert_eq!(
            prazo_por_extenso(86_400 * 2 + 3600 * 15, 0),
            "sábado, 03/01 às 15:00"
        );
    }
}
