//! Módulo `dados`: tabela de dados no estilo do pandas, com colunas tipadas,
//! séries (colunas soltas) e agrupamentos.
//!
//! A tabela guarda as colunas lado a lado (`Tab`), cada uma um vetor de
//! valores do Gandr, e o ausente é `nulo`. Quase todas as operações devolvem
//! uma tabela nova; só `tabela["coluna"] = valores` muda a própria tabela.
//! O CSV e o JSON reaproveitam o leitor e o escritor do módulo `formatos`.

use crate::formatos::{self, Arv};
use crate::modulos::comparar_vm;
use crate::nativos::{com, como};
use crate::{arg, chamar_bool, int, real, somar_valores, texto, v_texto};
use gandr_diagnosticos::{mais_parecido, sem_acentos};
use gandr_semantica::Receptor;
use gandr_vm::nativo::{Vista, VISTA_COLUNAS, VISTA_LINHAS, VISTA_VALORES};
use gandr_vm::{
    casas_fixas, exibir_real, Chave, Dic, ErroExec, FnNativa, Resultado, Valor, ValorNativo, Vm,
};
use std::any::Any;
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

// ----- a tabela ----------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct Tab {
    pub nomes: Vec<String>,
    pub cols: Vec<Vec<Valor>>,
    /// Quantas linhas (guardado à parte para a tabela sem colunas).
    pub n: usize,
}

pub(crate) fn erro_dados(msg: impl Into<String>) -> ErroExec {
    ErroExec::novo("E3089", msg.into())
}

fn ausente(v: &Valor) -> bool {
    matches!(v, Valor::Nulo | Valor::Ausente)
}

/// Uma coluna que mistura inteiros e reais vira toda real.
fn normalizar(mut vals: Vec<Valor>) -> Vec<Valor> {
    let tem_real = vals.iter().any(|v| matches!(v, Valor::Real(_)));
    let so_numeros = vals
        .iter()
        .all(|v| ausente(v) || matches!(v, Valor::Real(_) | Valor::Inteiro(_)));
    if tem_real && so_numeros {
        for v in &mut vals {
            if let Valor::Inteiro(n) = v {
                *v = Valor::Real(*n as f64);
            }
        }
    }
    for v in &mut vals {
        if matches!(v, Valor::Ausente) {
            *v = Valor::Nulo;
        }
    }
    vals
}

/// O tipo de uma coluna: inteiro, real, texto, lógico ou qualquer.
fn tipo_de(vals: &[Valor]) -> &'static str {
    let mut tipo: Option<&'static str> = None;
    for v in vals.iter().filter(|v| !ausente(v)) {
        let t = match v {
            Valor::Inteiro(_) => "inteiro",
            Valor::Real(_) => "real",
            Valor::Texto(_) | Valor::Caractere(_) => "texto",
            Valor::Logico(_) => "lógico",
            _ => return "qualquer",
        };
        match tipo {
            None => tipo = Some(t),
            Some(a) if a == t => {}
            Some(a) if (a == "inteiro" && t == "real") || (a == "real" && t == "inteiro") => {
                tipo = Some("real")
            }
            Some(_) => return "qualquer",
        }
    }
    tipo.unwrap_or("qualquer")
}

fn numerica(vals: &[Valor]) -> bool {
    matches!(tipo_de(vals), "inteiro" | "real") && vals.iter().any(|v| !ausente(v))
}

fn chave_texto(k: &str) -> Valor {
    v_texto(k)
}

fn novo_dic(pares: Vec<(&str, Valor)>) -> Valor {
    let mut d = Dic::default();
    for (k, v) in pares {
        let kv = chave_texto(k);
        d.inserir(Chave::de(&kv).unwrap(), kv, v);
    }
    Valor::Dicionario(Rc::new(RefCell::new(d)))
}

/// Uma chave para comparar valores de grupos e junções (1 e 1.0 casam).
fn chave_de(v: &Valor) -> String {
    match v {
        Valor::Inteiro(n) => format!("n{n}"),
        Valor::Real(r) if r.fract() == 0.0 && r.abs() < 9e15 => format!("n{}", *r as i64),
        Valor::Real(r) => format!("r{}", r.to_bits()),
        Valor::Texto(t) => format!("t{t}"),
        Valor::Caractere(c) => format!("t{c}"),
        Valor::Logico(b) => format!("l{b}"),
        Valor::Nulo | Valor::Ausente => "0".into(),
        v => format!("o{}", v.exibir_literal(&[])),
    }
}

fn chave_composta(vs: &[Valor]) -> String {
    vs.iter().map(chave_de).collect::<Vec<_>>().join("\u{1}")
}

impl Tab {
    fn com_nomes(nomes: Vec<String>) -> Tab {
        let cols = vec![Vec::new(); nomes.len()];
        Tab { nomes, cols, n: 0 }
    }

    fn posicao(&self, nome: &str) -> Option<usize> {
        self.nomes.iter().position(|c| c == nome)
    }

    fn pos(&self, nome: &str) -> Resultado<usize> {
        self.posicao(nome).ok_or_else(|| self.sem_coluna(nome))
    }

    fn sem_coluna(&self, nome: &str) -> ErroExec {
        let e = ErroExec::novo("E3008", format!("a tabela não tem a coluna \"{nome}\""));
        let lista = self
            .nomes
            .iter()
            .map(|n| format!("\"{n}\""))
            .collect::<Vec<_>>()
            .join(", ");
        if self.nomes.is_empty() {
            return e.sugerindo("a tabela não tem nenhuma coluna");
        }
        match mais_parecido(nome, self.nomes.iter().map(|s| s.as_str())) {
            Some(s) => e.sugerindo(format!("você quis dizer \"{s}\"? As colunas são {lista}")),
            None => e.sugerindo(format!("as colunas são {lista}")),
        }
    }

    fn linha(&self, i: usize) -> Valor {
        novo_dic(
            self.nomes
                .iter()
                .zip(&self.cols)
                .map(|(n, c)| (n.as_str(), c[i].clone()))
                .collect(),
        )
    }

    fn posicao_linha(&self, i: i64) -> Resultado<usize> {
        let j = if i < 0 { i + self.n as i64 } else { i };
        if j < 0 || j >= self.n as i64 {
            return Err(fora(i, self.n, "a tabela", "linha"));
        }
        Ok(j as usize)
    }

    /// Tabela com as linhas de `idx`, na ordem dada.
    fn tomar(&self, idx: &[usize]) -> Tab {
        Tab {
            nomes: self.nomes.clone(),
            cols: self
                .cols
                .iter()
                .map(|c| idx.iter().map(|&i| c[i].clone()).collect())
                .collect(),
            n: idx.len(),
        }
    }

    /// Põe (ou troca) uma coluna; o tamanho já foi conferido.
    fn por_coluna(&mut self, nome: &str, vals: Vec<Valor>) {
        let vals = normalizar(vals);
        if self.nomes.is_empty() {
            self.n = vals.len();
        }
        match self.posicao(nome) {
            Some(i) => self.cols[i] = vals,
            None => {
                self.nomes.push(nome.to_string());
                self.cols.push(vals);
            }
        }
    }

    fn selecionar(&self, nomes: &[String]) -> Resultado<Tab> {
        let mut t = Tab {
            n: self.n,
            ..Tab::default()
        };
        for n in nomes {
            let i = self.pos(n)?;
            t.nomes.push(n.clone());
            t.cols.push(self.cols[i].clone());
        }
        Ok(t)
    }

    fn acrescentar_linha(&mut self, vals: Vec<Valor>) {
        for (c, v) in self.cols.iter_mut().zip(vals) {
            c.push(v);
        }
        self.n += 1;
    }

    fn normalizar_todas(mut self) -> Tab {
        self.cols = self.cols.into_iter().map(normalizar).collect();
        self
    }
}

/// Posição fora da tabela ou da série (E3007, o mesmo erro dos vetores).
fn fora(i: i64, n: usize, quem: &str, item: &str) -> ErroExec {
    let faixa = match n {
        0 => format!("{quem} está vazia"),
        1 => format!("{quem} tem 1 {item} (posição 0)"),
        n => format!(
            "{quem} tem {n} {item}{} (posições 0 a {})",
            if item == "valor" { "es" } else { "s" },
            n - 1
        ),
    };
    ErroExec::novo("E3007", format!("posição {i} fora dos limites: {faixa}"))
        .sugerindo("posições negativas contam do fim: -1 é a última")
}

// ----- construção ----------------------------------------------------------------------

/// Os valores de um vetor, tupla ou série.
pub(crate) fn valores_de(v: &Valor) -> Option<Vec<Valor>> {
    match v {
        Valor::Vetor(x) => Some(x.borrow().to_vec()),
        Valor::Tupla(t) => Some(t.to_vec()),
        Valor::Intervalo(f) => {
            let (a, b, inclusivo) = **f;
            let fim = if inclusivo { b.saturating_add(1) } else { b };
            (fim.saturating_sub(a) <= 10_000_000).then(|| (a..fim).map(Valor::Inteiro).collect())
        }
        v => como::<SerieV>(v).map(|s| s.vals.clone()),
    }
}

fn nome_chave(k: &Valor) -> String {
    match k {
        Valor::Texto(t) => t.to_string(),
        k => k.exibir(&[]),
    }
}

/// Os campos de um registro: dicionário ou objeto (registro, classe).
fn campos(v: &Valor) -> Option<Vec<(String, Valor)>> {
    match v {
        Valor::Dicionario(d) => Some(
            d.borrow()
                .entradas
                .iter()
                .map(|(k, x)| (nome_chave(k), x.clone()))
                .collect(),
        ),
        Valor::Objeto(o) => {
            let nomes = o.nomes_campos();
            let vals = o.campos.borrow().clone();
            Some(
                nomes
                    .iter()
                    .zip(vals)
                    .map(|(n, x)| (n.to_string(), x))
                    .collect(),
            )
        }
        _ => None,
    }
}

fn de_registros(regs: &[Valor]) -> Resultado<Tab> {
    let mut t = Tab::default();
    let mut lidos = Vec::with_capacity(regs.len());
    for (i, r) in regs.iter().enumerate() {
        let c = campos(r).ok_or_else(|| {
            erro_dados(format!(
                "o elemento {i} é {}, mas os outros são registros (dicionários ou objetos)",
                r.nome_tipo()
            ))
        })?;
        for (n, _) in &c {
            if t.posicao(n).is_none() {
                t.nomes.push(n.clone());
                t.cols.push(Vec::new());
            }
        }
        lidos.push(c);
    }
    for c in lidos {
        let mut linha = vec![Valor::Nulo; t.nomes.len()];
        for (n, v) in c {
            if let Some(i) = t.posicao(&n) {
                linha[i] = v;
            }
        }
        t.acrescentar_linha(linha);
    }
    Ok(t.normalizar_todas())
}

fn de_linhas(linhas: &[Valor], nomes: Option<Vec<String>>) -> Resultado<Tab> {
    let largura = valores_de(&linhas[0]).map_or(0, |l| l.len());
    let nomes = nomes.unwrap_or_else(|| (0..largura).map(|i| i.to_string()).collect());
    let mut t = Tab::com_nomes(nomes);
    for (i, l) in linhas.iter().enumerate() {
        let vals = match l {
            Valor::Vetor(_) | Valor::Tupla(_) => valores_de(l).unwrap_or_default(),
            v => {
                return Err(erro_dados(format!(
                    "a linha {i} é {}, mas a primeira é um vetor",
                    v.nome_tipo()
                )))
            }
        };
        if vals.len() != t.nomes.len() {
            return Err(erro_dados(format!(
                "a linha {i} tem {} valores, mas a tabela tem {} colunas",
                vals.len(),
                t.nomes.len()
            )));
        }
        t.acrescentar_linha(vals);
    }
    Ok(t.normalizar_todas())
}

fn de_colunas(d: &Dic) -> Resultado<Tab> {
    let mut n: Option<usize> = None;
    for (_, v) in &d.entradas {
        if let Some(vals) = valores_de(v) {
            match n {
                None => n = Some(vals.len()),
                Some(m) if m != vals.len() => {
                    return Err(erro_dados(format!(
                        "as colunas têm tamanhos diferentes: {m} e {}",
                        vals.len()
                    ))
                    .sugerindo("todas as colunas precisam do mesmo número de valores"))
                }
                _ => {}
            }
        }
    }
    let n = n.unwrap_or(1);
    let mut t = Tab {
        n,
        ..Tab::default()
    };
    for (k, v) in &d.entradas {
        let vals = valores_de(v).unwrap_or_else(|| vec![v.clone(); n]);
        t.nomes.push(nome_chave(k));
        t.cols.push(normalizar(vals));
    }
    Ok(t)
}

fn nomes_de(v: Option<&Valor>) -> Resultado<Option<Vec<String>>> {
    let Some(v) = v else { return Ok(None) };
    match v {
        Valor::Texto(t) => Ok(Some(vec![t.to_string()])),
        v => match valores_de(v) {
            Some(vals) => vals
                .iter()
                .map(|x| match x {
                    Valor::Texto(t) => Ok(t.to_string()),
                    x => Err(ErroExec::new_tipo(format!(
                        "os nomes de colunas precisam ser textos, mas recebeu {}",
                        x.nome_tipo()
                    ))),
                })
                .collect::<Resultado<Vec<_>>>()
                .map(Some),
            None => Err(ErroExec::new_tipo(format!(
                "esperava o nome de uma coluna ou um vetor de nomes, mas recebeu {}",
                v.nome_tipo()
            ))),
        },
    }
}

pub(crate) fn tab_de(origem: Option<&Valor>, nomes: Option<Vec<String>>) -> Resultado<Tab> {
    let t = match origem {
        None => return Ok(Tab::com_nomes(nomes.unwrap_or_default())),
        Some(Valor::Dicionario(d)) => de_colunas(&d.borrow())?,
        Some(Valor::Vetor(x)) => {
            let itens = x.borrow().clone();
            match itens.first() {
                None => return Ok(Tab::com_nomes(nomes.unwrap_or_default())),
                Some(Valor::Vetor(_) | Valor::Tupla(_)) => return de_linhas(&itens, nomes),
                Some(_) => de_registros(&itens)?,
            }
        }
        Some(v) => {
            if let Some(t) = como::<TabelaV>(v) {
                t.0.borrow().clone()
            } else if let Some(s) = como::<SerieV>(v) {
                let nome = if s.nome.is_empty() {
                    "valores"
                } else {
                    &s.nome
                };
                let mut t = Tab::default();
                t.por_coluna(nome, s.vals.clone());
                t
            } else {
                return Err(
                    erro_dados(format!("não sei fazer uma tabela de {}", v.nome_tipo()))
                        .sugerindo("use um dicionário de colunas ou um vetor de registros"),
                );
            }
        }
    };
    match nomes {
        Some(n) => t.selecionar(&n),
        None => Ok(t),
    }
}

/// Converte uma célula de CSV: vazia vira nulo, números viram números,
/// verdadeiro e falso viram lógicos, o resto fica texto.
fn celula_csv(s: String) -> Valor {
    let t = s.trim();
    if t.is_empty() {
        return Valor::Nulo;
    }
    match formatos::numero_de(t) {
        Some(Arv::Inteiro(n)) => return Valor::Inteiro(n),
        Some(Arv::Real(r)) => return Valor::Real(r),
        _ => {}
    }
    match t {
        "verdadeiro" => Valor::Logico(true),
        "falso" => Valor::Logico(false),
        _ => v_texto(s),
    }
}

fn de_csv(t: &str, sep: char) -> Resultado<Tab> {
    let mut linhas = formatos::ler_csv(t, sep)?;
    while linhas
        .last()
        .is_some_and(|l| l.len() == 1 && l[0].is_empty())
    {
        linhas.pop();
    }
    if linhas.is_empty() {
        return Ok(Tab::default());
    }
    let cab = linhas.remove(0);
    let mut tab = Tab::com_nomes(cab);
    for (i, l) in linhas.into_iter().enumerate() {
        if l.len() == 1 && l[0].is_empty() {
            continue;
        }
        if l.len() > tab.nomes.len() {
            return Err(erro_dados(format!(
                "a linha {} do CSV tem {} células, mas o cabeçalho tem {}",
                i + 2,
                l.len(),
                tab.nomes.len()
            ))
            .sugerindo("confira o separador e as aspas dessa linha"));
        }
        let mut vals: Vec<Valor> = l.into_iter().map(celula_csv).collect();
        vals.resize(tab.nomes.len(), Valor::Nulo);
        tab.acrescentar_linha(vals);
    }
    Ok(tab.normalizar_todas())
}

fn para_csv(t: &Tab, sep: char) -> String {
    let mut s = String::new();
    let linha = |s: &mut String, cel: Vec<String>| {
        s.push_str(&cel.join(&sep.to_string()));
        s.push('\n');
    };
    linha(
        &mut s,
        t.nomes
            .iter()
            .map(|n| formatos::celula_csv(&Arv::Texto(n.clone()), sep))
            .collect(),
    );
    for i in 0..t.n {
        linha(
            &mut s,
            t.cols
                .iter()
                .map(|c| formatos::celula_csv(&formatos::de_valor(&c[i]), sep))
                .collect(),
        );
    }
    s
}

fn para_json(t: &Tab) -> String {
    let linhas = (0..t.n)
        .map(|i| {
            Arv::Mapa(
                t.nomes
                    .iter()
                    .zip(&t.cols)
                    .map(|(n, c)| (n.clone(), formatos::de_valor(&c[i])))
                    .collect(),
            )
        })
        .collect();
    let mut s = String::new();
    formatos::escrever_json(&Arv::Lista(linhas), Some(2), 0, &mut s);
    s
}

fn de_json(t: &str) -> Resultado<Tab> {
    let v = formatos::para_valor(formatos::ler_json(t)?);
    match &v {
        Valor::Vetor(_) | Valor::Dicionario(_) => tab_de(Some(&v), None),
        v => Err(erro_dados(format!(
            "o JSON tem {}, mas a tabela precisa de uma lista de objetos ou de um objeto de colunas",
            v.nome_tipo()
        ))),
    }
}

// ----- exibição ------------------------------------------------------------------------

/// Quantas casas decimais mostrar numa coluna de reais (de 1 a 6).
fn casas_coluna(vals: &[Valor]) -> usize {
    let mut casas = 1;
    for v in vals {
        if let Valor::Real(r) = v {
            if faixa_normal(*r) {
                let s = casas_fixas(*r, 6);
                let t = s.trim_end_matches('0');
                casas = casas.max(t.split('.').nth(1).map_or(0, |x| x.len()));
            }
        }
    }
    casas
}

fn faixa_normal(r: f64) -> bool {
    r.is_finite() && r.abs() < 1e15 && (r == 0.0 || r.abs() >= 1e-6)
}

fn texto_celula(v: &Valor, casas: usize) -> String {
    match v {
        Valor::Nulo | Valor::Ausente => "nulo".into(),
        Valor::Real(r) if faixa_normal(*r) => {
            let s = casas_fixas(*r, casas);
            if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
                s[1..].to_string()
            } else {
                s
            }
        }
        Valor::Real(r) => exibir_real(*r),
        v => v.exibir(&[]),
    }
}

fn largura(s: &str) -> usize {
    s.chars().count()
}

/// Uma coluna já em texto: cabeçalho, células e se alinha à direita.
struct ColunaTexto {
    cab: String,
    cels: Vec<String>,
    direita: bool,
}

fn alinhar(colunas: &[ColunaTexto]) -> String {
    let larguras: Vec<usize> = colunas
        .iter()
        .map(|c| {
            c.cels
                .iter()
                .map(|s| largura(s))
                .chain([largura(&c.cab)])
                .max()
                .unwrap_or(0)
        })
        .collect();
    let n = colunas.first().map_or(0, |c| c.cels.len());
    let celula = |s: &str, l: usize, direita: bool| {
        let falta = l.saturating_sub(largura(s));
        if direita {
            format!("{}{s}", " ".repeat(falta))
        } else {
            format!("{s}{}", " ".repeat(falta))
        }
    };
    let mut linhas = Vec::with_capacity(n + 1);
    let montar = |cels: Vec<String>| cels.join("  ").trim_end().to_string();
    linhas.push(montar(
        colunas
            .iter()
            .zip(&larguras)
            .map(|(c, &l)| celula(&c.cab, l, c.direita))
            .collect(),
    ));
    for i in 0..n {
        linhas.push(montar(
            colunas
                .iter()
                .zip(&larguras)
                .map(|(c, &l)| celula(&c.cels[i], l, c.direita))
                .collect(),
        ));
    }
    linhas.join("\n")
}

/// As posições a mostrar: todas, ou o começo e o fim (`None` é a linha "...").
fn posicoes(n: usize, inteira: bool) -> Vec<Option<usize>> {
    if inteira || n <= 20 {
        (0..n).map(Some).collect()
    } else {
        (0..5)
            .map(Some)
            .chain([None])
            .chain((n - 5..n).map(Some))
            .collect()
    }
}

fn renderizar(t: &Tab, inteira: bool) -> String {
    if t.nomes.is_empty() {
        return format!("tabela vazia ({} linhas, nenhuma coluna)", t.n);
    }
    let pos = posicoes(t.n, inteira);
    let mut colunas = vec![ColunaTexto {
        cab: String::new(),
        cels: pos
            .iter()
            .map(|p| p.map_or("...".into(), |i| i.to_string()))
            .collect(),
        direita: true,
    }];
    for (nome, c) in t.nomes.iter().zip(&t.cols) {
        let casas = casas_coluna(c);
        colunas.push(ColunaTexto {
            cab: nome.clone(),
            cels: pos
                .iter()
                .map(|p| p.map_or("...".into(), |i| texto_celula(&c[i], casas)))
                .collect(),
            direita: matches!(tipo_de(c), "inteiro" | "real"),
        });
    }
    let mut s = alinhar(&colunas);
    if t.n == 0 {
        s.push_str("\n(nenhuma linha)");
    } else if pos.len() < t.n {
        s.push_str(&format!("\n[{} linhas x {} colunas]", t.n, t.nomes.len()));
    }
    s
}

fn renderizar_serie(s: &SerieV, inteira: bool) -> String {
    let pos = posicoes(s.vals.len(), inteira);
    let casas = casas_coluna(&s.vals);
    let tipo = tipo_de(&s.vals);
    let colunas = [
        ColunaTexto {
            cab: String::new(),
            cels: pos
                .iter()
                .map(|p| p.map_or("...".into(), |i| i.to_string()))
                .collect(),
            direita: true,
        },
        ColunaTexto {
            cab: String::new(),
            cels: pos
                .iter()
                .map(|p| p.map_or("...".into(), |i| texto_celula(&s.vals[i], casas)))
                .collect(),
            direita: matches!(tipo, "inteiro" | "real"),
        },
    ];
    let corpo = alinhar(&colunas);
    // a primeira linha é o cabeçalho vazio
    let corpo = corpo.split_once('\n').map_or("", |x| x.1);
    let mut rodape = Vec::new();
    if !s.nome.is_empty() {
        rodape.push(format!("nome: {}", s.nome));
    }
    if pos.len() < s.vals.len() || s.vals.is_empty() {
        rodape.push(format!("tamanho: {}", s.vals.len()));
    }
    rodape.push(format!("tipo: {tipo}"));
    if corpo.is_empty() {
        rodape.join(", ")
    } else {
        format!("{corpo}\n{}", rodape.join(", "))
    }
}

// ----- estatística ---------------------------------------------------------------------

fn numeros(vals: &[Valor], o_que: &str) -> Resultado<Vec<f64>> {
    vals.iter()
        .filter(|v| !ausente(v))
        .map(|v| {
            v.como_real().ok_or_else(|| {
                ErroExec::new_tipo(format!(
                    "{o_que} precisa de números, mas achou {}",
                    v.nome_tipo()
                ))
            })
        })
        .collect()
}

fn media(x: &[f64]) -> Option<f64> {
    (!x.is_empty()).then(|| x.iter().sum::<f64>() / x.len() as f64)
}

fn variancia(x: &[f64]) -> Option<f64> {
    if x.len() < 2 {
        return None;
    }
    let m = media(x)?;
    Some(x.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / (x.len() - 1) as f64)
}

/// Quantil com interpolação linear (o mesmo do pandas e do numpy).
fn quantil(x: &[f64], q: f64) -> Option<f64> {
    if x.is_empty() {
        return None;
    }
    let mut v = x.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    let p = q * (v.len() - 1) as f64;
    let (i, f) = (p.floor() as usize, p - p.floor());
    Some(if i + 1 < v.len() {
        v[i] + (v[i + 1] - v[i]) * f
    } else {
        v[i]
    })
}

fn real_ou_nulo(r: Option<f64>) -> Valor {
    r.map_or(Valor::Nulo, Valor::Real)
}

fn extremo(vm: &mut Vm, vals: &[Valor], maior: bool) -> Resultado<Valor> {
    let mut melhor: Option<&Valor> = None;
    for v in vals.iter().filter(|v| !ausente(v)) {
        melhor = Some(match melhor {
            None => v,
            Some(m) => {
                let o = comparar_vm(vm, v, m)?;
                if (maior && o == Ordering::Greater) || (!maior && o == Ordering::Less) {
                    v
                } else {
                    m
                }
            }
        });
    }
    Ok(melhor.cloned().unwrap_or(Valor::Nulo))
}

const AGREGACOES: &[&str] = &[
    "soma",
    "media",
    "mediana",
    "minimo",
    "maximo",
    "contagem",
    "desvioPadrao",
    "variancia",
    "primeiro",
    "ultimo",
];

/// Aplica uma agregação (pelo nome, ou uma função que recebe o vetor).
fn agregar(vm: &mut Vm, regra: &Valor, vals: &[Valor]) -> Resultado<Valor> {
    let nome = match regra {
        Valor::Texto(t) => t.to_string(),
        f => return vm.chamar(f, &[Valor::vetor(vals.to_vec())]),
    };
    let presentes: Vec<Valor> = vals.iter().filter(|v| !ausente(v)).cloned().collect();
    Ok(match sem_acentos(&nome).to_lowercase().as_str() {
        "soma" => somar_valores(&presentes)?,
        "media" => real_ou_nulo(media(&numeros(vals, "a média")?)),
        "mediana" => real_ou_nulo(quantil(&numeros(vals, "a mediana")?, 0.5)),
        "minimo" => extremo(vm, vals, false)?,
        "maximo" => extremo(vm, vals, true)?,
        "contagem" => Valor::Inteiro(presentes.len() as i64),
        "desviopadrao" => {
            real_ou_nulo(variancia(&numeros(vals, "o desvio padrão")?).map(f64::sqrt))
        }
        "variancia" => real_ou_nulo(variancia(&numeros(vals, "a variância")?)),
        "primeiro" => presentes.first().cloned().unwrap_or(Valor::Nulo),
        "ultimo" => presentes.last().cloned().unwrap_or(Valor::Nulo),
        _ => {
            let e = erro_dados(format!("não conheço a agregação \"{nome}\""));
            return Err(match mais_parecido(&nome, AGREGACOES.iter().copied()) {
                Some(s) => e.sugerindo(format!("você quis dizer \"{s}\"?")),
                None => e.sugerindo(format!("as agregações são {}", AGREGACOES.join(", "))),
            });
        }
    })
}

fn nome_regra(regra: &Valor) -> String {
    match regra {
        Valor::Texto(t) => t.to_string(),
        _ => "função".into(),
    }
}

// ----- valores do Gandr ----------------------------------------------------------------

#[derive(Debug)]
pub struct TabelaV(pub RefCell<Tab>);

impl ValorNativo for TabelaV {
    fn valores(&self) -> Vec<Valor> {
        self.0
            .try_borrow()
            .map(|t| t.cols.iter().flatten().cloned().collect())
            .unwrap_or_default()
    }
    fn receptor(&self) -> u8 {
        Receptor::Tabela as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "tabela"
    }
    fn exibir(&self) -> String {
        renderizar(&self.0.borrow(), false)
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        let t = self.0.borrow();
        let n = t.n.min(VISTA_LINHAS);
        Some(Vista::Tabela {
            colunas: t.nomes.iter().take(VISTA_COLUNAS).cloned().collect(),
            linhas: (0..n)
                .map(|i| {
                    let cs = t.cols.iter().take(VISTA_COLUNAS);
                    cs.map(|c| c[i].exibir_literal(&[])).collect()
                })
                .collect(),
            total_linhas: t.n,
            total_colunas: t.cols.len(),
        })
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
    fn itens(&self) -> Option<Vec<Valor>> {
        let t = self.0.borrow();
        Some((0..t.n).map(|i| t.linha(i)).collect())
    }
    fn indice(&self, i: &Valor) -> Option<Resultado<Valor>> {
        let t = self.0.borrow();
        Some(match i {
            Valor::Texto(nome) => t.pos(nome).map(|p| valor_serie(nome, t.cols[p].clone())),
            Valor::Inteiro(n) => t.posicao_linha(*n).map(|p| t.linha(p)),
            v => match valores_de(v) {
                Some(vals) if vals.iter().all(|x| matches!(x, Valor::Logico(_))) => {
                    if vals.len() != t.n {
                        Err(erro_dados(format!(
                            "o filtro tem {} lógicos, mas a tabela tem {} linhas",
                            vals.len(),
                            t.n
                        )))
                    } else {
                        let idx: Vec<usize> = (0..t.n)
                            .filter(|&k| matches!(vals[k], Valor::Logico(true)))
                            .collect();
                        Ok(valor_tabela(t.tomar(&idx)))
                    }
                }
                _ => nomes_de(Some(v))
                    .and_then(|n| t.selecionar(&n.unwrap_or_default()))
                    .map(valor_tabela),
            },
        })
    }
    fn guardar(&self, i: &Valor, v: Valor) -> Option<Resultado<()>> {
        let Valor::Texto(nome) = i else {
            return Some(Err(ErroExec::new_tipo(format!(
                "para pôr uma coluna use tabela[\"nome\"] = valores (recebeu {} entre os colchetes)",
                i.nome_tipo()
            ))));
        };
        let mut t = self.0.borrow_mut();
        Some(valores_coluna(&t, &v).map(|vals| t.por_coluna(nome, vals)))
    }
}

pub(crate) fn valor_tabela(t: Tab) -> Valor {
    Valor::nativo(TabelaV(RefCell::new(t)))
}

/// Os valores de uma coluna nova: vetor ou série do tamanho certo, ou um
/// valor só (repetido em todas as linhas).
fn valores_coluna(t: &Tab, v: &Valor) -> Resultado<Vec<Valor>> {
    match valores_de(v) {
        Some(vals) => {
            if !t.nomes.is_empty() && vals.len() != t.n {
                return Err(erro_dados(format!(
                    "a coluna nova tem {} valores, mas a tabela tem {} linhas",
                    vals.len(),
                    t.n
                ))
                .sugerindo("passe um valor para cada linha, ou um valor só para repetir"));
            }
            Ok(vals)
        }
        None => Ok(vec![v.clone(); t.n.max(usize::from(t.nomes.is_empty()))]),
    }
}

#[derive(Debug, Clone)]
pub struct SerieV {
    pub nome: String,
    pub vals: Vec<Valor>,
}

impl ValorNativo for SerieV {
    fn valores(&self) -> Vec<Valor> {
        self.vals.clone()
    }
    fn receptor(&self) -> u8 {
        Receptor::Serie as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "série"
    }
    fn exibir(&self) -> String {
        renderizar_serie(self, false)
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        Some(Vista::Valores {
            nome: self.nome.clone(),
            itens: self
                .vals
                .iter()
                .take(VISTA_VALORES)
                .map(|v| v.exibir_literal(&[]))
                .collect(),
            total: self.vals.len(),
        })
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
    fn itens(&self) -> Option<Vec<Valor>> {
        Some(self.vals.clone())
    }
    fn indice(&self, i: &Valor) -> Option<Resultado<Valor>> {
        Some(match i {
            Valor::Inteiro(n) => posicao_serie(self, *n).map(|p| self.vals[p].clone()),
            v => Err(ErroExec::new_tipo(format!(
                "a posição numa série é um inteiro, mas recebeu {}",
                v.nome_tipo()
            ))),
        })
    }
}

fn posicao_serie(s: &SerieV, i: i64) -> Resultado<usize> {
    let n = s.vals.len();
    let j = if i < 0 { i + n as i64 } else { i };
    if j < 0 || j >= n as i64 {
        return Err(fora(i, n, "a série", "valor"));
    }
    Ok(j as usize)
}

pub(crate) fn valor_serie(nome: &str, vals: Vec<Valor>) -> Valor {
    Valor::nativo(SerieV {
        nome: nome.to_string(),
        vals: normalizar(vals),
    })
}

#[derive(Debug)]
pub struct AgrupamentoV {
    tab: Tab,
    chaves: Vec<String>,
    grupos: Vec<(Vec<Valor>, Vec<usize>)>,
}

impl ValorNativo for AgrupamentoV {
    fn valores(&self) -> Vec<Valor> {
        self.grupos
            .iter()
            .flat_map(|(v, _)| v.iter().cloned())
            .collect()
    }
    fn receptor(&self) -> u8 {
        Receptor::Agrupamento as u8
    }
    fn nome_tipo(&self) -> &'static str {
        "agrupamento"
    }
    fn exibir(&self) -> String {
        format!(
            "<agrupamento por {}: {} grupo{}>",
            self.chaves.join(", "),
            self.grupos.len(),
            if self.grupos.len() == 1 { "" } else { "s" }
        )
    }
    fn tem_vista(&self) -> bool {
        true
    }
    fn vista(&self) -> Option<Vista> {
        let mut colunas = self.chaves.clone();
        colunas.truncate(VISTA_COLUNAS - 1);
        colunas.push("linhas".into());
        let quantas = colunas.len() - 1;
        Some(Vista::Tabela {
            colunas,
            linhas: self
                .grupos
                .iter()
                .take(VISTA_LINHAS)
                .map(|(k, linhas)| {
                    let mut l: Vec<String> = k
                        .iter()
                        .take(quantas)
                        .map(|v| v.exibir_literal(&[]))
                        .collect();
                    l.push(linhas.len().to_string());
                    l
                })
                .collect(),
            total_linhas: self.grupos.len(),
            total_colunas: self.chaves.len() + 1,
        })
    }
    fn como_any(&self) -> &dyn Any {
        self
    }
}

fn agrupar(t: &Tab, chaves: Vec<String>) -> Resultado<AgrupamentoV> {
    let pos: Vec<usize> = chaves.iter().map(|c| t.pos(c)).collect::<Resultado<_>>()?;
    let mut grupos: Vec<(Vec<Valor>, Vec<usize>)> = Vec::new();
    let mut indice: HashMap<String, usize> = HashMap::new();
    #[allow(clippy::needless_range_loop)]
    for i in 0..t.n {
        let k: Vec<Valor> = pos.iter().map(|&p| t.cols[p][i].clone()).collect();
        let ck = chave_composta(&k);
        match indice.get(&ck) {
            Some(&g) => grupos[g].1.push(i),
            None => {
                indice.insert(ck, grupos.len());
                grupos.push((k, vec![i]));
            }
        }
    }
    Ok(AgrupamentoV {
        tab: t.clone(),
        chaves,
        grupos,
    })
}

impl AgrupamentoV {
    /// Tabela com as colunas-chave e uma linha por grupo.
    fn base(&self) -> Tab {
        let mut t = Tab::com_nomes(self.chaves.clone());
        for (k, _) in &self.grupos {
            t.acrescentar_linha(k.clone());
        }
        t
    }

    /// Aplica as regras (coluna, regra, nome da coluna no resultado).
    fn aplicar(&self, vm: &mut Vm, regras: &[(usize, Valor, String)]) -> Resultado<Tab> {
        let mut r = self.base();
        for (c, regra, nome) in regras {
            let mut vals = Vec::with_capacity(self.grupos.len());
            for (_, linhas) in &self.grupos {
                let grupo: Vec<Valor> = linhas
                    .iter()
                    .map(|&i| self.tab.cols[*c][i].clone())
                    .collect();
                vals.push(agregar(vm, regra, &grupo)?);
            }
            r.por_coluna(nome, vals);
        }
        Ok(r.normalizar_todas())
    }

    /// A mesma agregação em todas as colunas que não são chave.
    fn em_todas(&self, vm: &mut Vm, nome: &str, so_numericas: bool) -> Resultado<Tab> {
        let regras: Vec<(usize, Valor, String)> = self
            .tab
            .nomes
            .iter()
            .enumerate()
            .filter(|(_, n)| !self.chaves.contains(n))
            .filter(|(i, _)| {
                let c = &self.tab.cols[*i];
                if so_numericas {
                    numerica(c)
                } else {
                    tipo_de(c) != "qualquer" && c.iter().any(|v| !ausente(v))
                }
            })
            .map(|(i, n)| (i, v_texto(nome), n.clone()))
            .collect();
        self.aplicar(vm, &regras)
    }
}

// ----- funções do módulo ----------------------------------------------------------------

fn separador(a: &[Valor], i: usize) -> Resultado<char> {
    match arg(a, i) {
        None => Ok(','),
        Some(Valor::Caractere(c)) => Ok(*c),
        Some(Valor::Texto(t)) if t.chars().count() == 1 => Ok(t.chars().next().unwrap()),
        Some(v) => Err(crate::tipo_errado(
            "o separador precisa ser um único caractere",
            v,
        )),
    }
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "dados.tabela" => |_, a| tab_de(arg(a, 0), nomes_de(arg(a, 1))?).map(valor_tabela),
        "dados.serie" => |_, a| {
            let v = a.first().unwrap_or(&Valor::Nulo);
            let vals = valores_de(v).ok_or_else(|| {
                ErroExec::new_tipo(format!(
                    "a série precisa de um vetor de valores, mas recebeu {}",
                    v.nome_tipo()
                ))
            })?;
            let nome = match arg(a, 1) {
                Some(_) => texto(a, 1)?.to_string(),
                None => como::<SerieV>(v)
                    .map(|s| s.nome.clone())
                    .unwrap_or_default(),
            };
            Ok(valor_serie(&nome, vals))
        },
        "dados.lerCsv" => |vm, a| {
            let t = vm.ambiente.ler_arquivo(&texto(a, 0)?)?;
            de_csv(&t, separador(a, 1)?).map(valor_tabela)
        },
        "dados.deCsv" => |_, a| de_csv(&texto(a, 0)?, separador(a, 1)?).map(valor_tabela),
        "dados.lerJson" => |vm, a| {
            let t = vm.ambiente.ler_arquivo(&texto(a, 0)?)?;
            de_json(&t).map(valor_tabela)
        },
        "dados.deJson" => |_, a| de_json(&texto(a, 0)?).map(valor_tabela),
        "dados.concatenar" => |_, a| {
            let lista = crate::vetor(a, 0)?.borrow().clone();
            let mut r = Tab::default();
            let tabs: Vec<Tab> = lista
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    como::<TabelaV>(v)
                        .map(|t| t.0.borrow().clone())
                        .ok_or_else(|| {
                            ErroExec::new_tipo(format!(
                                "o elemento {i} é {}, mas concatenar junta tabelas",
                                v.nome_tipo()
                            ))
                        })
                })
                .collect::<Resultado<_>>()?;
            for t in &tabs {
                for n in &t.nomes {
                    if r.posicao(n).is_none() {
                        r.nomes.push(n.clone());
                        r.cols.push(vec![Valor::Nulo; r.n]);
                    }
                }
                for i in 0..t.n {
                    let linha = r
                        .nomes
                        .iter()
                        .map(|n| t.posicao(n).map_or(Valor::Nulo, |p| t.cols[p][i].clone()))
                        .collect();
                    r.acrescentar_linha(linha);
                }
            }
            Ok(valor_tabela(r.normalizar_todas()))
        },
        _ => return None,
    })
}

// ----- métodos da tabela -----------------------------------------------------------------

/// Uma cópia da tabela do receptor (para não segurar o empréstimo enquanto
/// uma função do aluno roda).
fn tab(a: &[Valor]) -> Resultado<Tab> {
    com::<TabelaV, _>(a, 0, "tabela", |t| Ok(t.0.borrow().clone()))
}

fn com_tab<R>(a: &[Valor], f: impl FnOnce(&Tab) -> Resultado<R>) -> Resultado<R> {
    com::<TabelaV, _>(a, 0, "tabela", |t| f(&t.0.borrow()))
}

fn n_opcional(a: &[Valor], i: usize, padrao: i64) -> Resultado<usize> {
    Ok(arg(a, i)
        .map(|_| int(a, i))
        .transpose()?
        .unwrap_or(padrao)
        .max(0) as usize)
}

fn tipos(t: &Tab) -> Valor {
    novo_dic(
        t.nomes
            .iter()
            .zip(&t.cols)
            .map(|(n, c)| (n.as_str(), v_texto(tipo_de(c))))
            .collect(),
    )
}

fn info(t: &Tab) -> String {
    let colunas = [
        ColunaTexto {
            cab: "coluna".into(),
            cels: t.nomes.clone(),
            direita: false,
        },
        ColunaTexto {
            cab: "tipo".into(),
            cels: t.cols.iter().map(|c| tipo_de(c).to_string()).collect(),
            direita: false,
        },
        ColunaTexto {
            cab: "não ausentes".into(),
            cels: t
                .cols
                .iter()
                .map(|c| c.iter().filter(|v| !ausente(v)).count().to_string())
                .collect(),
            direita: true,
        },
    ];
    format!(
        "tabela com {} linha{} e {} coluna{}\n{}",
        t.n,
        if t.n == 1 { "" } else { "s" },
        t.nomes.len(),
        if t.nomes.len() == 1 { "" } else { "s" },
        alinhar(&colunas)
    )
}

fn ordenar(vm: &mut Vm, t: &Tab, nomes: &[String], dec: &[bool]) -> Resultado<Tab> {
    let pos: Vec<usize> = nomes.iter().map(|n| t.pos(n)).collect::<Resultado<_>>()?;
    let mut idx: Vec<Valor> = (0..t.n).map(|i| Valor::Inteiro(i as i64)).collect();
    let linha = |v: &Valor| match v {
        Valor::Inteiro(i) => *i as usize,
        _ => 0,
    };
    crate::ordenar_por(&mut idx, &mut |x, y| {
        let (i, j) = (linha(x), linha(y));
        for (k, &p) in pos.iter().enumerate() {
            let (a, b) = (&t.cols[p][i], &t.cols[p][j]);
            let o = match (ausente(a), ausente(b)) {
                (true, true) => Ordering::Equal,
                (true, false) => return Ok(Ordering::Greater),
                (false, true) => return Ok(Ordering::Less),
                _ => {
                    let o = comparar_vm(vm, a, b)?;
                    if dec[k] {
                        o.reverse()
                    } else {
                        o
                    }
                }
            };
            if o != Ordering::Equal {
                return Ok(o);
            }
        }
        Ok(Ordering::Equal)
    })?;
    Ok(t.tomar(&idx.iter().map(linha).collect::<Vec<_>>()))
}

fn decrescentes(v: Option<&Valor>, n: usize) -> Resultado<Vec<bool>> {
    match v {
        None => Ok(vec![false; n]),
        Some(Valor::Logico(b)) => Ok(vec![*b; n]),
        Some(v) => {
            let vals = valores_de(v).unwrap_or_default();
            if vals.len() != n || !vals.iter().all(|x| matches!(x, Valor::Logico(_))) {
                return Err(ErroExec::new_tipo(format!(
                    "decrescente precisa ser um lógico ou um vetor com {n} lógicos (um por coluna)"
                )));
            }
            Ok(vals
                .iter()
                .map(|x| matches!(x, Valor::Logico(true)))
                .collect())
        }
    }
}

fn juntar(t: &Tab, o: &Tab, chaves: &[String], como: &str) -> Resultado<Tab> {
    let pe: Vec<usize> = chaves.iter().map(|c| t.pos(c)).collect::<Resultado<_>>()?;
    let pd: Vec<usize> = chaves.iter().map(|c| o.pos(c)).collect::<Resultado<_>>()?;
    let (manter_esq, manter_dir) = match sem_acentos(como).to_lowercase().as_str() {
        "interna" | "inner" => (false, false),
        "esquerda" | "left" => (true, false),
        "direita" | "right" => (false, true),
        "externa" | "outer" => (true, true),
        _ => {
            return Err(erro_dados(format!("não conheço a junção \"{como}\""))
                .sugerindo("use \"interna\", \"esquerda\", \"direita\" ou \"externa\""))
        }
    };
    let chave_linha = |tb: &Tab, pos: &[usize], i: usize| -> Option<String> {
        let k: Vec<Valor> = pos.iter().map(|&p| tb.cols[p][i].clone()).collect();
        (!k.iter().any(ausente)).then(|| chave_composta(&k))
    };
    let mut indice: HashMap<String, Vec<usize>> = HashMap::new();
    for j in 0..o.n {
        if let Some(k) = chave_linha(o, &pd, j) {
            indice.entry(k).or_default().push(j);
        }
    }
    let resto_e: Vec<usize> = (0..t.nomes.len()).filter(|i| !pe.contains(i)).collect();
    let resto_d: Vec<usize> = (0..o.nomes.len()).filter(|i| !pd.contains(i)).collect();
    let nome = |n: &String, outro: &Tab, sufixo: &str| {
        if outro.posicao(n).is_some() && !chaves.contains(n) {
            format!("{n}{sufixo}")
        } else {
            n.clone()
        }
    };
    let mut nomes: Vec<String> = chaves.to_vec();
    nomes.extend(resto_e.iter().map(|&i| nome(&t.nomes[i], o, "_x")));
    nomes.extend(resto_d.iter().map(|&i| nome(&o.nomes[i], t, "_y")));
    let mut r = Tab::com_nomes(nomes);
    let mut usadas = vec![false; o.n];
    let monta = |i: Option<usize>, j: Option<usize>| -> Vec<Valor> {
        let mut l: Vec<Valor> = (0..chaves.len())
            .map(|k| match (i, j) {
                (Some(i), _) => t.cols[pe[k]][i].clone(),
                (None, Some(j)) => o.cols[pd[k]][j].clone(),
                _ => Valor::Nulo,
            })
            .collect();
        l.extend(
            resto_e
                .iter()
                .map(|&c| i.map_or(Valor::Nulo, |i| t.cols[c][i].clone())),
        );
        l.extend(
            resto_d
                .iter()
                .map(|&c| j.map_or(Valor::Nulo, |j| o.cols[c][j].clone())),
        );
        l
    };
    for i in 0..t.n {
        let pares = chave_linha(t, &pe, i).and_then(|k| indice.get(&k));
        match pares {
            Some(js) => {
                for &j in js {
                    usadas[j] = true;
                    r.acrescentar_linha(monta(Some(i), Some(j)));
                }
            }
            None if manter_esq => r.acrescentar_linha(monta(Some(i), None)),
            None => {}
        }
    }
    if manter_dir {
        for (j, usada) in usadas.iter().enumerate() {
            if !usada {
                r.acrescentar_linha(monta(None, Some(j)));
            }
        }
    }
    Ok(r.normalizar_todas())
}

fn descrever(t: &Tab) -> Resultado<Tab> {
    let numericas: Vec<usize> = (0..t.nomes.len())
        .filter(|&i| numerica(&t.cols[i]))
        .collect();
    if numericas.is_empty() {
        // só textos: contagem, valores distintos, o mais comum e quantas vezes
        let mut r = Tab::default();
        r.por_coluna(
            "estatística",
            ["contagem", "distintos", "mais comum", "frequência"]
                .iter()
                .map(v_texto)
                .collect(),
        );
        for (n, c) in t.nomes.iter().zip(&t.cols) {
            let presentes: Vec<&Valor> = c.iter().filter(|v| !ausente(v)).collect();
            let mut contagem: Vec<(String, &Valor, i64)> = Vec::new();
            for v in &presentes {
                let k = chave_de(v);
                match contagem.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.2 += 1,
                    None => contagem.push((k, v, 1)),
                }
            }
            let mais = contagem.iter().max_by_key(|e| e.2).map(|e| (e.1, e.2));
            let primeira_mais = contagem
                .iter()
                .find(|e| Some(e.2) == mais.map(|m| m.1))
                .map(|e| e.1.clone());
            r.por_coluna(
                n,
                vec![
                    Valor::Inteiro(presentes.len() as i64),
                    Valor::Inteiro(contagem.len() as i64),
                    primeira_mais.unwrap_or(Valor::Nulo),
                    mais.map_or(Valor::Nulo, |m| Valor::Inteiro(m.1)),
                ],
            );
        }
        return Ok(r);
    }
    let mut r = Tab::default();
    r.por_coluna(
        "estatística",
        [
            "contagem",
            "média",
            "desvio padrão",
            "mínimo",
            "25%",
            "50%",
            "75%",
            "máximo",
        ]
        .iter()
        .map(v_texto)
        .collect(),
    );
    for i in numericas {
        let x = numeros(&t.cols[i], "descrever")?;
        let mut v = vec![Valor::Real(x.len() as f64)];
        v.push(real_ou_nulo(media(&x)));
        v.push(real_ou_nulo(variancia(&x).map(f64::sqrt)));
        v.push(real_ou_nulo(quantil(&x, 0.0)));
        for q in [0.25, 0.5, 0.75] {
            v.push(real_ou_nulo(quantil(&x, q)));
        }
        v.push(real_ou_nulo(quantil(&x, 1.0)));
        r.por_coluna(&t.nomes[i], v);
    }
    Ok(r)
}

fn dinamica(
    vm: &mut Vm,
    t: &Tab,
    indice: &str,
    colunas: &str,
    valores: &str,
    regra: &Valor,
) -> Resultado<Tab> {
    let (pi, pc, pv) = (t.pos(indice)?, t.pos(colunas)?, t.pos(valores)?);
    let unicos = |p: usize| {
        let mut vistos: Vec<(String, Valor)> = Vec::new();
        for v in &t.cols[p] {
            let k = chave_de(v);
            if !vistos.iter().any(|e| e.0 == k) {
                vistos.push((k, v.clone()));
            }
        }
        vistos
    };
    let (linhas, cols) = (unicos(pi), unicos(pc));
    let mut r = Tab::default();
    r.por_coluna(indice, linhas.iter().map(|e| e.1.clone()).collect());
    for (kc, vc) in &cols {
        let mut vals = Vec::with_capacity(linhas.len());
        for (kl, _) in &linhas {
            let grupo: Vec<Valor> = (0..t.n)
                .filter(|&i| chave_de(&t.cols[pi][i]) == *kl && chave_de(&t.cols[pc][i]) == *kc)
                .map(|i| t.cols[pv][i].clone())
                .collect();
            vals.push(if grupo.is_empty() && !matches!(regra, Valor::Texto(t) if sem_acentos(t).to_lowercase() == "contagem") {
                Valor::Nulo
            } else {
                agregar(vm, regra, &grupo)?
            });
        }
        r.por_coluna(&nome_chave(vc), vals);
    }
    Ok(r)
}

fn metodo_tabela(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "formato" | "forma" => |_, a| {
            com_tab(a, |t| {
                Ok(Valor::tupla(vec![
                    Valor::Inteiro(t.n as i64),
                    Valor::Inteiro(t.nomes.len() as i64),
                ]))
            })
        },
        "tamanho" => |_, a| com_tab(a, |t| Ok(Valor::Inteiro(t.n as i64))),
        "colunas" => |_, a| {
            com_tab(a, |t| {
                Ok(Valor::vetor(t.nomes.iter().map(v_texto).collect()))
            })
        },
        "tipos" => |_, a| com_tab(a, |t| Ok(tipos(t))),
        "info" => |_, a| com_tab(a, |t| Ok(v_texto(info(t)))),
        "cabeca" => |_, a| {
            let n = n_opcional(a, 1, 5)?;
            com_tab(a, |t| {
                let idx: Vec<usize> = (0..t.n.min(n)).collect();
                Ok(valor_tabela(t.tomar(&idx)))
            })
        },
        "cauda" => |_, a| {
            let n = n_opcional(a, 1, 5)?;
            com_tab(a, |t| {
                let idx: Vec<usize> = (t.n.saturating_sub(n)..t.n).collect();
                Ok(valor_tabela(t.tomar(&idx)))
            })
        },
        "coluna" | "obter" => |_, a| {
            let n = texto(a, 1)?;
            com_tab(a, |t| t.pos(&n).map(|p| valor_serie(&n, t.cols[p].clone())))
        },
        "linha" | "obterLinha" => |_, a| {
            let i = int(a, 1)?;
            com_tab(a, |t| t.posicao_linha(i).map(|p| t.linha(p)))
        },
        "registros" => |_, a| {
            com_tab(a, |t| {
                Ok(Valor::vetor((0..t.n).map(|i| t.linha(i)).collect()))
            })
        },
        "paraDicionario" => |_, a| {
            com_tab(a, |t| {
                Ok(novo_dic(
                    t.nomes
                        .iter()
                        .zip(&t.cols)
                        .map(|(n, c)| (n.as_str(), Valor::vetor(c.clone())))
                        .collect(),
                ))
            })
        },
        "selecionar" => |_, a| {
            let n = nomes_de(arg(a, 1))?.unwrap_or_default();
            com_tab(a, |t| t.selecionar(&n).map(valor_tabela))
        },
        "fatiar" => |_, a| {
            let ini = int(a, 1)?;
            let fim = arg(a, 2).map(|_| int(a, 2)).transpose()?;
            com_tab(a, |t| {
                let n = t.n as i64;
                let neg = |x: i64| if x < 0 { x + n } else { x };
                let (i, f) = crate::indice_fatia(t.n, neg(ini), fim.map(neg));
                Ok(valor_tabela(t.tomar(&(i..f).collect::<Vec<_>>())))
            })
        },
        "filtrar" => |vm, a| {
            let f = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let t = tab(a)?;
            let mut idx = Vec::new();
            for i in 0..t.n {
                if chamar_bool(vm, &f, &t.linha(i))? {
                    idx.push(i);
                }
            }
            Ok(valor_tabela(t.tomar(&idx)))
        },
        "ordenar" => |vm, a| {
            let nomes = nomes_de(arg(a, 1))?.unwrap_or_default();
            let dec = decrescentes(arg(a, 2), nomes.len())?;
            let t = tab(a)?;
            ordenar(vm, &t, &nomes, &dec).map(valor_tabela)
        },
        "agrupar" => |_, a| {
            let nomes = nomes_de(arg(a, 1))?.unwrap_or_default();
            com_tab(a, |t| agrupar(t, nomes)).map(Valor::nativo)
        },
        "juntar" => |_, a| {
            let outra = com::<TabelaV, _>(a, 1, "tabela", |o| Ok(o.0.borrow().clone()))?;
            let chaves = nomes_de(arg(a, 2))?.unwrap_or_default();
            let como = match arg(a, 3) {
                Some(_) => texto(a, 3)?.to_string(),
                None => "interna".into(),
            };
            com_tab(a, |t| juntar(t, &outra, &chaves, &como)).map(valor_tabela)
        },
        "novaColuna" => |vm, a| {
            let nome = texto(a, 1)?;
            let v = a.get(2).cloned().unwrap_or(Valor::Nulo);
            let mut t = tab(a)?;
            let vals = if matches!(v, Valor::Funcao(_) | Valor::Nativa(_) | Valor::Memo(_)) {
                let mut r = Vec::with_capacity(t.n);
                for i in 0..t.n {
                    r.push(vm.chamar(&v, &[t.linha(i)])?);
                }
                r
            } else {
                valores_coluna(&t, &v)?
            };
            t.por_coluna(&nome, vals);
            Ok(valor_tabela(t))
        },
        "removerColunas" => |_, a| {
            let nomes = nomes_de(arg(a, 1))?.unwrap_or_default();
            com_tab(a, |t| {
                for n in &nomes {
                    t.pos(n)?;
                }
                let ficam: Vec<String> = t
                    .nomes
                    .iter()
                    .filter(|n| !nomes.contains(n))
                    .cloned()
                    .collect();
                t.selecionar(&ficam).map(valor_tabela)
            })
        },
        "renomear" => |_, a| {
            let d = crate::dic(a, 1)?.borrow().clone();
            com_tab(a, |t| {
                let mut r = t.clone();
                for (k, v) in &d.entradas {
                    let p = t.pos(&nome_chave(k))?;
                    r.nomes[p] = nome_chave(v);
                }
                Ok(valor_tabela(r))
            })
        },
        "contarAusentes" => |_, a| {
            com_tab(a, |t| {
                Ok(novo_dic(
                    t.nomes
                        .iter()
                        .zip(&t.cols)
                        .map(|(n, c)| {
                            (
                                n.as_str(),
                                Valor::Inteiro(c.iter().filter(|v| ausente(v)).count() as i64),
                            )
                        })
                        .collect(),
                ))
            })
        },
        "removerAusentes" => |_, a| {
            let nomes = nomes_de(arg(a, 1))?;
            com_tab(a, |t| {
                let pos: Vec<usize> = match &nomes {
                    Some(n) => n.iter().map(|c| t.pos(c)).collect::<Resultado<_>>()?,
                    None => (0..t.nomes.len()).collect(),
                };
                let idx: Vec<usize> = (0..t.n)
                    .filter(|&i| !pos.iter().any(|&p| ausente(&t.cols[p][i])))
                    .collect();
                Ok(valor_tabela(t.tomar(&idx)))
            })
        },
        "preencherAusentes" => |_, a| {
            let v = a.get(1).cloned().unwrap_or(Valor::Nulo);
            com_tab(a, |t| {
                let mut r = t.clone();
                match &v {
                    Valor::Dicionario(d) => {
                        for (k, x) in &d.borrow().entradas {
                            let p = t.pos(&nome_chave(k))?;
                            for c in &mut r.cols[p] {
                                if ausente(c) {
                                    *c = x.clone();
                                }
                            }
                        }
                    }
                    x => {
                        for col in &mut r.cols {
                            for c in col.iter_mut() {
                                if ausente(c) {
                                    *c = x.clone();
                                }
                            }
                        }
                    }
                }
                Ok(valor_tabela(r.normalizar_todas()))
            })
        },
        "descrever" => |_, a| com_tab(a, descrever).map(valor_tabela),
        "dinamica" => |vm, a| {
            let (i, c, v) = (texto(a, 1)?, texto(a, 2)?, texto(a, 3)?);
            let regra = arg(a, 4).cloned().unwrap_or_else(|| v_texto("soma"));
            let t = tab(a)?;
            dinamica(vm, &t, &i, &c, &v, &regra).map(valor_tabela)
        },
        "amostra" => |vm, a| {
            let n = int(a, 1)?;
            let t = tab(a)?;
            if n < 0 || n as usize > t.n {
                return Err(erro_dados(format!(
                    "não dá para sortear {n} linhas de uma tabela com {}",
                    t.n
                )));
            }
            let mut idx: Vec<usize> = (0..t.n).collect();
            for i in 0..n as usize {
                let j = i + (vm.proximo_aleatorio() % (t.n - i) as u64) as usize;
                idx.swap(i, j);
            }
            idx.truncate(n as usize);
            Ok(valor_tabela(t.tomar(&idx)))
        },
        "copiar" => |_, a| tab(a).map(valor_tabela),
        "paraTexto" => |_, a| com_tab(a, |t| Ok(v_texto(renderizar(t, true)))),
        "mostrar" => |vm, a| {
            let s = com_tab(a, |t| Ok(renderizar(t, true)))?;
            vm.ambiente.escrever(&format!("{s}\n"));
            Ok(Valor::Nulo)
        },
        "paraCsv" => |_, a| {
            let sep = separador(a, 1)?;
            com_tab(a, |t| Ok(v_texto(para_csv(t, sep))))
        },
        "salvarCsv" => |vm, a| {
            let c = texto(a, 1)?;
            let sep = separador(a, 2)?;
            let s = com_tab(a, |t| Ok(para_csv(t, sep)))?;
            vm.ambiente.gravar_arquivo(&c, &s, false)?;
            Ok(Valor::Nulo)
        },
        "paraJson" => |_, a| com_tab(a, |t| Ok(v_texto(para_json(t)))),
        "salvarJson" => |vm, a| {
            let c = texto(a, 1)?;
            let s = com_tab(a, |t| Ok(para_json(t)))?;
            vm.ambiente.gravar_arquivo(&c, &s, false)?;
            Ok(Valor::Nulo)
        },
        _ => return None,
    })
}

// ----- métodos da série ------------------------------------------------------------------

fn serie(a: &[Valor]) -> Resultado<SerieV> {
    com::<SerieV, _>(a, 0, "série", |s| Ok(s.clone()))
}

fn nova_serie(s: &SerieV, vals: Vec<Valor>) -> Valor {
    valor_serie(&s.nome, vals)
}

fn estatistica(
    a: &[Valor],
    o_que: &str,
    f: impl FnOnce(&[f64]) -> Option<f64>,
) -> Resultado<Valor> {
    let s = serie(a)?;
    let x = numeros(&s.vals, o_que)?;
    Ok(real_ou_nulo(f(&x)))
}

fn descrever_serie(vm: &mut Vm, s: &SerieV) -> Resultado<Valor> {
    if !numerica(&s.vals) {
        let presentes = s.vals.iter().filter(|v| !ausente(v)).count();
        let minimo = extremo(vm, &s.vals, false)?;
        let maximo = extremo(vm, &s.vals, true)?;
        return Ok(novo_dic(vec![
            ("contagem", Valor::Inteiro(presentes as i64)),
            ("mínimo", minimo),
            ("máximo", maximo),
        ]));
    }
    let x = numeros(&s.vals, "descrever")?;
    Ok(novo_dic(vec![
        ("contagem", Valor::Inteiro(x.len() as i64)),
        ("média", real_ou_nulo(media(&x))),
        ("desvio padrão", real_ou_nulo(variancia(&x).map(f64::sqrt))),
        ("mínimo", real_ou_nulo(quantil(&x, 0.0))),
        ("25%", real_ou_nulo(quantil(&x, 0.25))),
        ("50%", real_ou_nulo(quantil(&x, 0.5))),
        ("75%", real_ou_nulo(quantil(&x, 0.75))),
        ("máximo", real_ou_nulo(quantil(&x, 1.0))),
    ]))
}

fn metodo_serie(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "nome" => |_, a| serie(a).map(|s| v_texto(s.nome)),
        "tipo" => |_, a| serie(a).map(|s| v_texto(tipo_de(&s.vals))),
        "tamanho" => |_, a| serie(a).map(|s| Valor::Inteiro(s.vals.len() as i64)),
        "valores" | "paraVetor" => |_, a| serie(a).map(|s| Valor::vetor(s.vals)),
        "obter" => |_, a| {
            let s = serie(a)?;
            posicao_serie(&s, int(a, 1)?).map(|p| s.vals[p].clone())
        },
        "contagem" => |_, a| {
            serie(a).map(|s| Valor::Inteiro(s.vals.iter().filter(|v| !ausente(v)).count() as i64))
        },
        "soma" => |_, a| {
            let s = serie(a)?;
            numeros(&s.vals, "a soma")?;
            let presentes: Vec<Valor> = s.vals.into_iter().filter(|v| !ausente(v)).collect();
            somar_valores(&presentes)
        },
        "media" => |_, a| estatistica(a, "a média", media),
        "mediana" => |_, a| estatistica(a, "a mediana", |x| quantil(x, 0.5)),
        "variancia" => |_, a| estatistica(a, "a variância", variancia),
        "desvioPadrao" => {
            |_, a| estatistica(a, "o desvio padrão", |x| variancia(x).map(f64::sqrt))
        }
        "quantil" => |_, a| {
            let q = real(a, 1)?;
            if !(0.0..=1.0).contains(&q) {
                return Err(erro_dados(format!(
                    "o quantil vai de 0 a 1 (recebeu {})",
                    exibir_real(q)
                )));
            }
            estatistica(a, "o quantil", |x| quantil(x, q))
        },
        "minimo" => |vm, a| {
            let s = serie(a)?;
            extremo(vm, &s.vals, false)
        },
        "maximo" => |vm, a| {
            let s = serie(a)?;
            extremo(vm, &s.vals, true)
        },
        "unicos" => |_, a| {
            let s = serie(a)?;
            let mut vistos = Vec::new();
            let mut r = Vec::new();
            for v in s.vals {
                let k = chave_de(&v);
                if !vistos.contains(&k) {
                    vistos.push(k);
                    r.push(v);
                }
            }
            Ok(Valor::vetor(r))
        },
        "contarValores" => |_, a| {
            let s = serie(a)?;
            let mut contagem: Vec<(String, Valor, i64)> = Vec::new();
            for v in s.vals.into_iter().filter(|v| !ausente(v)) {
                let k = chave_de(&v);
                match contagem.iter_mut().find(|e| e.0 == k) {
                    Some(e) => e.2 += 1,
                    None => contagem.push((k, v, 1)),
                }
            }
            contagem.sort_by_key(|x| std::cmp::Reverse(x.2));
            Ok(Valor::vetor(
                contagem
                    .into_iter()
                    .map(|(_, v, n)| Valor::tupla(vec![v, Valor::Inteiro(n)]))
                    .collect(),
            ))
        },
        "contarAusentes" => |_, a| {
            serie(a).map(|s| Valor::Inteiro(s.vals.iter().filter(|v| ausente(v)).count() as i64))
        },
        "removerAusentes" => |_, a| {
            let s = serie(a)?;
            let vals = s.vals.iter().filter(|v| !ausente(v)).cloned().collect();
            Ok(nova_serie(&s, vals))
        },
        "preencherAusentes" => |_, a| {
            let s = serie(a)?;
            let x = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let vals = s
                .vals
                .iter()
                .map(|v| if ausente(v) { x.clone() } else { v.clone() })
                .collect();
            Ok(nova_serie(&s, vals))
        },
        "mapear" => |vm, a| {
            let s = serie(a)?;
            let f = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let mut r = Vec::with_capacity(s.vals.len());
            for v in &s.vals {
                r.push(vm.chamar(&f, std::slice::from_ref(v))?);
            }
            Ok(nova_serie(&s, r))
        },
        "filtrar" => |vm, a| {
            let s = serie(a)?;
            let f = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let mut r = Vec::new();
            for v in &s.vals {
                if chamar_bool(vm, &f, v)? {
                    r.push(v.clone());
                }
            }
            Ok(nova_serie(&s, r))
        },
        "ordenar" => |vm, a| {
            let s = serie(a)?;
            let dec = matches!(arg(a, 1), Some(Valor::Logico(true)));
            let mut vals = s.vals.clone();
            crate::ordenar_por(&mut vals, &mut |x, y| {
                Ok(match (ausente(x), ausente(y)) {
                    (true, true) => Ordering::Equal,
                    (true, false) => Ordering::Greater,
                    (false, true) => Ordering::Less,
                    _ => {
                        let o = comparar_vm(vm, x, y)?;
                        if dec {
                            o.reverse()
                        } else {
                            o
                        }
                    }
                })
            })?;
            Ok(nova_serie(&s, vals))
        },
        "cabeca" => |_, a| {
            let s = serie(a)?;
            let n = n_opcional(a, 1, 5)?.min(s.vals.len());
            Ok(nova_serie(&s, s.vals[..n].to_vec()))
        },
        "cauda" => |_, a| {
            let s = serie(a)?;
            let n = n_opcional(a, 1, 5)?.min(s.vals.len());
            Ok(nova_serie(&s, s.vals[s.vals.len() - n..].to_vec()))
        },
        "descrever" => |vm, a| {
            let s = serie(a)?;
            descrever_serie(vm, &s)
        },
        "paraTexto" => |_, a| serie(a).map(|s| v_texto(renderizar_serie(&s, true))),
        _ => return None,
    })
}

// ----- métodos do agrupamento --------------------------------------------------------------

fn com_grupo<R>(a: &[Valor], f: impl FnOnce(&AgrupamentoV) -> Resultado<R>) -> Resultado<R> {
    com::<AgrupamentoV, _>(a, 0, "agrupamento", f)
}

fn nativo_grupo(a: &[Valor]) -> Resultado<Rc<Box<dyn ValorNativo>>> {
    crate::nativos::nativo::<AgrupamentoV>(a, 0, "agrupamento")
}

fn agregacao_simples(vm: &mut Vm, a: &[Valor], nome: &str, so_numericas: bool) -> Resultado<Valor> {
    let g = nativo_grupo(a)?;
    let g = g.como_any().downcast_ref::<AgrupamentoV>().unwrap();
    g.em_todas(vm, nome, so_numericas).map(valor_tabela)
}

fn metodo_agrupamento(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "soma" => |vm, a| agregacao_simples(vm, a, "soma", true),
        "media" => |vm, a| agregacao_simples(vm, a, "media", true),
        "mediana" => |vm, a| agregacao_simples(vm, a, "mediana", true),
        "minimo" => |vm, a| agregacao_simples(vm, a, "minimo", false),
        "maximo" => |vm, a| agregacao_simples(vm, a, "maximo", false),
        "contagem" => |_, a| {
            com_grupo(a, |g| {
                let mut t = g.base();
                t.por_coluna(
                    "contagem",
                    g.grupos
                        .iter()
                        .map(|(_, l)| Valor::Inteiro(l.len() as i64))
                        .collect(),
                );
                Ok(valor_tabela(t))
            })
        },
        "agregar" => |vm, a| {
            let d = crate::dic(a, 1)?.borrow().clone();
            let g = nativo_grupo(a)?;
            let g = g.como_any().downcast_ref::<AgrupamentoV>().unwrap();
            let mut regras = Vec::new();
            for (k, v) in &d.entradas {
                let col = nome_chave(k);
                let p = g.tab.pos(&col)?;
                match v {
                    Valor::Vetor(_) | Valor::Tupla(_) => {
                        let lista = valores_de(v).unwrap_or_default();
                        let varias = lista.len() > 1;
                        for r in lista {
                            let n = if varias {
                                format!("{col}_{}", nome_regra(&r))
                            } else {
                                col.clone()
                            };
                            regras.push((p, r, n));
                        }
                    }
                    r => regras.push((p, r.clone(), col.clone())),
                }
            }
            g.aplicar(vm, &regras).map(valor_tabela)
        },
        "tamanho" => |_, a| com_grupo(a, |g| Ok(Valor::Inteiro(g.grupos.len() as i64))),
        "chaves" => |_, a| {
            com_grupo(a, |g| {
                Ok(Valor::vetor(
                    g.grupos
                        .iter()
                        .map(|(k, _)| {
                            if k.len() == 1 {
                                k[0].clone()
                            } else {
                                Valor::tupla(k.clone())
                            }
                        })
                        .collect(),
                ))
            })
        },
        "grupo" => |_, a| {
            let k = a.get(1).cloned().unwrap_or(Valor::Nulo);
            com_grupo(a, |g| {
                let alvo = match &k {
                    Valor::Tupla(t) if g.chaves.len() > 1 => chave_composta(t),
                    v => chave_composta(std::slice::from_ref(v)),
                };
                g.grupos
                    .iter()
                    .find(|(c, _)| chave_composta(c) == alvo)
                    .map(|(_, l)| valor_tabela(g.tab.tomar(l)))
                    .ok_or_else(|| {
                        ErroExec::novo("E3008", format!("não há o grupo {}", k.exibir_literal(&[])))
                            .sugerindo("veja os grupos com chaves()")
                    })
            })
        },
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    match rec {
        Receptor::Tabela => metodo_tabela(nome),
        Receptor::Serie => metodo_serie(nome),
        Receptor::Agrupamento => metodo_agrupamento(nome),
        _ => None,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn exemplo() -> Tab {
        de_csv(
            "nome,turma,nota\nAna,A,8.5\nBia,B,7\nCaio,A,\nDani,B,9.25\n",
            ',',
        )
        .unwrap()
    }

    #[test]
    fn csv_tipa_as_colunas() {
        let t = exemplo();
        assert_eq!(t.n, 4);
        assert_eq!(tipo_de(&t.cols[2]), "real");
        assert!(matches!(t.cols[2][1], Valor::Real(r) if r == 7.0));
        assert!(matches!(t.cols[2][2], Valor::Nulo));
        assert_eq!(
            para_csv(&t, ','),
            "nome,turma,nota\nAna,A,8.5\nBia,B,7.0\nCaio,A,\nDani,B,9.25\n"
        );
    }

    #[test]
    fn exibicao_alinhada() {
        let t = exemplo();
        assert_eq!(
            renderizar(&t, true),
            "   nome  turma  nota\n0  Ana   A      8.50\n1  Bia   B      7.00\n2  Caio  A      nulo\n3  Dani  B      9.25"
        );
    }

    #[test]
    fn estatisticas() {
        let x = [1.0, 2.0, 3.0, 4.0];
        assert_eq!(quantil(&x, 0.5), Some(2.5));
        assert_eq!(quantil(&x, 0.25), Some(1.75));
        assert!((variancia(&x).unwrap() - 1.6666666666666667).abs() < 1e-12);
    }

    #[test]
    fn juntar_esquerda() {
        let t = exemplo();
        let o = de_csv("turma,prof\nA,Rui\n", ',').unwrap();
        let r = juntar(&t, &o, &["turma".to_string()], "esquerda").unwrap();
        assert_eq!(r.nomes, ["turma", "nome", "nota", "prof"]);
        assert!(matches!(r.cols[3][1], Valor::Nulo));
        let r = juntar(&t, &o, &["turma".to_string()], "interna").unwrap();
        assert_eq!(r.n, 2);
    }
}
