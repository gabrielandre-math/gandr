//! Mudar a assinatura de uma função, método ou construtor: renomear,
//! reordenar, tirar e acrescentar parâmetros, mudar tipos, padrões e o
//! retorno, e reescrever todas as chamadas do projeto de acordo.
//!
//! As ações rápidas (mover um parâmetro, acrescentar o parâmetro que sobra
//! numa chamada) usam o mesmo motor que o diálogo do editor
//! (`gandr/assinatura` e `gandr/mudarAssinatura`).

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gandr_semantica::Tipo;
use gandr_sintaxe::ast::*;

use super::super::acoes::Troca;
use super::super::indice::{Alvo, Especie};
use super::super::texto::byte_de;
use super::super::{Documento, Resposta, Servidor, PARAMETROS_INVALIDOS};
use super::arvore::visitar;
use super::*;

/// O pedido não pode ser atendido como está (o editor mostra a mensagem).
const RECUSADO: i64 = -32803;

/// Um parâmetro da assinatura nova.
#[derive(Clone, Debug)]
pub struct ParamNovo {
    /// Posição do parâmetro antigo que este continua (sem o `isto`), ou nenhum se é novo.
    pub de: Option<usize>,
    pub nome: String,
    /// Tipo escrito; vazio é sem anotação.
    pub tipo: String,
    pub padrao: Option<String>,
    /// Valor que as chamadas passam a dar (só para os novos).
    pub valor: Option<String>,
}

/// Uma declaração cuja assinatura muda.
#[derive(Clone, Copy)]
struct Dona<'a> {
    m: usize,
    f: &'a Funcao,
    classe: Option<&'a Classe>,
    construtor: bool,
}

impl<'a> Dona<'a> {
    fn nome(&self) -> &'a str {
        self.f.nome.as_ref().map(|d| d.nome.as_str()).unwrap_or("")
    }

    fn params(&self) -> &'a [Param] {
        parametros(self.f)
    }

    fn rotulo(&self) -> String {
        match (self.construtor, self.classe) {
            (true, Some(cl)) => format!("o construtor de {}", cl.nome.nome),
            (false, Some(cl)) => format!("`{}.{}`", cl.nome.nome, self.nome()),
            _ => format!("`{}`", self.nome()),
        }
    }
}

/// A declaração com o nome na posição global `p`.
fn dona_por_decl<'a>(c: &Ctx<'a>, p: u32) -> Option<Dona<'a>> {
    for (m, md) in c.est.an.modulos.iter().enumerate() {
        let mut r = None;
        visitar(&md.arvore.instrucoes, &mut |pilha| {
            if r.is_some() {
                return;
            }
            let Some(No::F(f)) = pilha.last() else { return };
            if f.nome.as_ref().map(|d| d.span.inicio) != Some(p) {
                return;
            }
            let classe = match pilha.len().checked_sub(2).map(|i| pilha[i]) {
                Some(No::C(cl)) => Some(cl),
                _ => None,
            };
            let tipo = classe.and_then(|cl| {
                cl.membros.iter().find_map(|x| match &x.k {
                    MembroK::Metodo { funcao, tipo, .. } if funcao.span == f.span => Some(*tipo),
                    _ => None,
                })
            });
            match tipo {
                None if classe.is_none() => {
                    r = Some(Dona {
                        m,
                        f,
                        classe: None,
                        construtor: false,
                    })
                }
                Some(t @ (TipoMetodo::Normal | TipoMetodo::Construtor)) => {
                    r = Some(Dona {
                        m,
                        f,
                        classe,
                        construtor: t == TipoMetodo::Construtor,
                    })
                }
                _ => {}
            }
        });
        if r.is_some() {
            return r;
        }
    }
    None
}

/// A declaração dona do nome no cursor: o nome da função, de uma chamada a
/// ela, ou de um dos parâmetros dela.
fn dona_no_cursor<'a>(c: &Ctx<'a>, a: usize) -> Option<(Dona<'a>, Option<usize>)> {
    let (p, d) = c.decl_em(a as u32)?;
    match d.especie {
        Especie::Funcao | Especie::Metodo | Especie::Construtor => {
            Some((dona_por_decl(c, p)?, None))
        }
        Especie::Parametro => {
            let mut achou = None;
            for md in &c.est.an.modulos {
                visitar(&md.arvore.instrucoes, &mut |pilha| {
                    if let Some(No::F(f)) = pilha.last() {
                        if let Some(i) = parametros(f).iter().position(|x| x.decl.span.inicio == p)
                        {
                            if let Some(n) = &f.nome {
                                achou = Some((n.span.inicio, i));
                            }
                        }
                    }
                });
            }
            let (fp, i) = achou?;
            Some((dona_por_decl(c, fp)?, Some(i)))
        }
        Especie::Classe(_) => {
            // `novo Classe(...)`: o construtor dela.
            let mut achou = None;
            for md in &c.est.an.modulos {
                visitar(&md.arvore.instrucoes, &mut |pilha| {
                    if let Some(No::C(cl)) = pilha.last() {
                        if cl.nome.span.inicio == p {
                            for mb in &cl.membros {
                                if let MembroK::Metodo {
                                    tipo: TipoMetodo::Construtor,
                                    funcao,
                                    ..
                                } = &mb.k
                                {
                                    achou = funcao.nome.as_ref().map(|n| n.span.inicio);
                                }
                            }
                        }
                    }
                });
            }
            Some((dona_por_decl(c, achou?)?, None))
        }
        _ => None,
    }
}

// ----- família de métodos --------------------------------------------------------------------

/// Nome da classe mãe escrito em `herda`.
fn nome_da_mae(cl: &Classe) -> Option<&str> {
    match cl.pai.as_ref()? {
        TipoAst::Nome { nome, .. } => Some(nome.as_str()),
        _ => None,
    }
}

/// O método e as versões dele na hierarquia: a mais alta que o declara e
/// todas as das filhas, que precisam mudar juntas.
fn familia<'a>(c: &Ctx<'a>, d: Dona<'a>) -> Vec<Dona<'a>> {
    let (Some(cl), false) = (d.classe, d.construtor) else {
        return vec![d];
    };
    let nome = d.nome();
    let mut classes: Vec<(usize, &'a Classe)> = Vec::new();
    for (m, md) in c.est.an.modulos.iter().enumerate() {
        visitar(&md.arvore.instrucoes, &mut |p| {
            if let Some(No::C(x)) = p.last() {
                classes.push((m, *x));
            }
        });
    }
    let por_nome: HashMap<&str, (usize, &'a Classe)> = classes
        .iter()
        .map(|(m, x)| (x.nome.nome.as_str(), (*m, *x)))
        .collect();
    let metodo = |x: &'a Classe| -> Option<&'a Rc<Funcao>> {
        x.membros.iter().find_map(|mb| match &mb.k {
            MembroK::Metodo {
                funcao,
                tipo: TipoMetodo::Normal,
                ..
            } if !mb.estatico && funcao.nome.as_ref().map(|n| n.nome.as_str()) == Some(nome) => {
                Some(funcao)
            }
            _ => None,
        })
    };
    // Sobe até a mais alta que declara o método.
    let mut raiz = cl.nome.nome.as_str();
    let mut atual = cl;
    let mut vistos = HashSet::new();
    while let Some(mae) = nome_da_mae(atual).and_then(|n| por_nome.get(n)) {
        if !vistos.insert(mae.1.nome.nome.as_str()) {
            break;
        }
        if metodo(mae.1).is_some() {
            raiz = mae.1.nome.nome.as_str();
        }
        atual = mae.1;
    }
    // Todas as descendentes da raiz (ela inclusive).
    let descende = |x: &'a Classe| {
        let mut y = x;
        let mut passos = 0;
        loop {
            if y.nome.nome == raiz {
                return true;
            }
            match nome_da_mae(y).and_then(|n| por_nome.get(n)) {
                Some((_, z)) if passos < 64 => {
                    y = z;
                    passos += 1;
                }
                _ => return false,
            }
        }
    };
    let mut v = Vec::new();
    for (m, x) in &classes {
        if descende(x) {
            if let Some(f) = metodo(x) {
                v.push(Dona {
                    m: *m,
                    f,
                    classe: Some(*x),
                    construtor: false,
                });
            }
        }
    }
    if v.is_empty() {
        vec![d]
    } else {
        v
    }
}

// ----- chamadas ------------------------------------------------------------------------------

/// Uma chamada a reescrever.
struct Chamada<'a> {
    m: usize,
    /// Trecho da chamada inteira, no texto do módulo.
    span: (usize, usize),
    args: &'a [Arg],
    /// Entre os parênteses dos argumentos (sem eles), ou o ponto onde entram `(...)`.
    dentro: (usize, usize),
    sem_parenteses: bool,
    /// A declaração que a chamada alcança (os nomes dos argumentos nomeados vêm dela).
    alvo: Dona<'a>,
}

/// Posição do `)` que fecha o `(` em `abre`, pulando textos e caracteres.
fn fecha(texto: &str, abre: usize) -> Option<usize> {
    let b = texto.as_bytes();
    let mut prof = 0i32;
    let mut i = abre;
    while i < b.len() {
        match b[i] {
            b'"' | b'\'' => {
                let q = b[i];
                i += 1;
                while i < b.len() && b[i] != q {
                    if b[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            b'(' | b'[' | b'{' => prof += 1,
            b')' | b']' | b'}' => {
                prof -= 1;
                if prof == 0 {
                    return (b[i] == b')').then_some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn chamada_de<'a>(
    texto: &str,
    base: usize,
    m: usize,
    e: &'a Expr,
    depois: usize,
    args: &'a [Arg],
    alvo: Dona<'a>,
) -> Option<Chamada<'a>> {
    let ini = e.span.inicio as usize - base;
    let fim = e.span.fim as usize - base;
    let resto = texto.get(depois..fim)?;
    match resto.find('(') {
        Some(i) => {
            let abre = depois + i;
            let f = fecha(texto, abre)?;
            Some(Chamada {
                m,
                span: (ini, fim),
                args,
                dentro: (abre + 1, f),
                sem_parenteses: false,
                alvo,
            })
        }
        None => Some(Chamada {
            m,
            span: (ini, fim),
            args,
            dentro: (fim, fim),
            sem_parenteses: true,
            alvo,
        }),
    }
}

/// Todas as chamadas da família, em todos os módulos. Um uso sem chamar é recusado.
fn chamadas<'a>(c: &Ctx<'a>, fam: &[Dona<'a>]) -> Result<Vec<Chamada<'a>>, String> {
    let base = fam[0];
    // Usos pelo índice: posição global do nome usado -> declaração alcançada.
    let mut usos: HashMap<u32, Dona<'a>> = HashMap::new();
    if !base.construtor {
        for d in fam {
            let Some(n) = &d.f.nome else { continue };
            for o in c.est.indice.do_alvo(&Alvo::Decl(n.span.inicio)) {
                if !o.eh_decl {
                    usos.insert(o.span.inicio, *d);
                }
            }
        }
    }
    let nomes_da_familia: HashSet<&str> = fam
        .iter()
        .filter_map(|d| d.classe.map(|x| x.nome.nome.as_str()))
        .collect();
    let classe_base = base.classe.map(|x| x.nome.nome.as_str());
    let mut v = Vec::new();
    let mut achados = HashSet::new();
    for (m, md) in c.est.an.modulos.iter().enumerate() {
        let texto = c.texto_de(m);
        let mb = md.base as usize;
        let mut falha = None;
        visitar(&md.arvore.instrucoes, &mut |pilha| {
            let Some(No::E(e)) = pilha.last() else { return };
            let classe_em_volta = pilha.iter().rev().find_map(|n| match n {
                No::C(x) => Some(*x),
                _ => None,
            });
            match &e.tipo {
                ExprK::Chamada { funcao, args } => {
                    let usado = match &funcao.tipo {
                        ExprK::Nome(_) => usos
                            .get(&funcao.span.inicio)
                            .map(|d| (funcao.span.inicio, *d)),
                        ExprK::Membro { span_nome, .. } => {
                            usos.get(&span_nome.inicio).map(|d| (span_nome.inicio, *d))
                        }
                        ExprK::Super { nome, span_nome } => {
                            let mae = classe_em_volta.and_then(nome_da_mae);
                            if base.construtor
                                && nome == "construtor"
                                && mae.is_some()
                                && mae == classe_base
                            {
                                Some((span_nome.inicio, base))
                            } else if !base.construtor
                                && nome == base.nome()
                                && mae.is_some_and(|n| nomes_da_familia.contains(n))
                            {
                                Some((
                                    span_nome.inicio,
                                    usos.get(&span_nome.inicio).copied().unwrap_or(base),
                                ))
                            } else {
                                None
                            }
                        }
                        _ => None,
                    };
                    if let Some((pos, alvo)) = usado {
                        achados.insert(pos);
                        let depois = funcao.span.fim as usize - mb;
                        match chamada_de(texto, mb, m, e, depois, args, alvo) {
                            Some(ch) => v.push(ch),
                            None => falha = Some(e.span),
                        }
                    }
                }
                ExprK::Novo {
                    classe,
                    span_classe,
                    args,
                    ..
                } if base.construtor && Some(classe.as_str()) == classe_base => {
                    let depois = span_classe.fim as usize - mb;
                    match chamada_de(texto, mb, m, e, depois, args, base) {
                        Some(ch) => v.push(ch),
                        None => falha = Some(e.span),
                    }
                }
                _ => {}
            }
        });
        if let Some(s) = falha {
            let linha = texto[..(s.inicio as usize - mb).min(texto.len())]
                .matches('\n')
                .count()
                + 1;
            return Err(format!("não consegui ler a chamada da linha {linha}"));
        }
    }
    // O que sobrou nos usos não é chamada: passar a função como valor.
    if let Some(&pos) = usos.keys().filter(|p| !achados.contains(p)).min() {
        let (m, off) = c.local(pos).unwrap_or((c.principal, 0));
        let texto = c.texto_de(m);
        let linha = texto[..off.min(texto.len())].matches('\n').count() + 1;
        let arquivo = c.est.an.caminho(m);
        let arquivo = arquivo
            .file_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_default();
        return Err(format!(
            "{} é usado como valor na linha {linha} de {arquivo}; esse uso não tem argumentos para ajustar",
            base.rotulo()
        ));
    }
    Ok(v)
}

// ----- trocas --------------------------------------------------------------------------------

/// Trocas por módulo, que podem conter outras (a mais externa engole as de dentro).
#[derive(Default)]
struct Trocas(HashMap<usize, Vec<Troca>>);

impl Trocas {
    fn pôr(&mut self, m: usize, t: Troca) {
        let v = self.0.entry(m).or_default();
        v.retain(|x| !(t.ini <= x.ini && x.fim <= t.fim && (t.ini, t.fim) != (x.ini, x.fim)));
        v.push(t);
    }

    /// O texto de `a..b` do módulo com as trocas de dentro aplicadas.
    fn texto(&self, texto: &str, m: usize, a: usize, b: usize) -> String {
        let dentro: Vec<Troca> = self
            .0
            .get(&m)
            .map(|v| {
                v.iter()
                    .filter(|t| a <= t.ini && t.fim <= b)
                    .map(|t| Troca {
                        ini: t.ini - a,
                        fim: t.fim - a,
                        novo: t.novo.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        aplicar(&texto[a..b], &dentro)
    }
}

/// Texto escrito de um parâmetro (`nome: tipo = padrão`).
fn trecho_param(texto: &str, base: usize, p: &Param) -> (usize, usize) {
    let mut fim = p.decl.span.fim;
    if let Some(t) = &p.tipo {
        fim = fim.max(t.span().fim);
    }
    if let Some(d) = &p.padrao {
        fim = fim.max(d.span.fim);
    }
    (
        p.decl.span.inicio as usize - base,
        (fim as usize - base).min(texto.len()),
    )
}

fn tipo_de_param(texto: &str, base: usize, p: &Param) -> String {
    p.tipo
        .as_ref()
        .map(|t| texto[t.span().inicio as usize - base..t.span().fim as usize - base].to_string())
        .unwrap_or_default()
}

fn padrao_de_param(texto: &str, base: usize, p: &Param) -> Option<String> {
    p.padrao
        .as_ref()
        .map(|e| texto[e.span.inicio as usize - base..e.span.fim as usize - base].to_string())
}

/// A assinatura antiga como parâmetros novos que não mudam nada.
fn atuais(c: &Ctx, d: &Dona) -> Vec<ParamNovo> {
    let texto = c.texto_de(d.m);
    let base = c.est.an.modulos[d.m].base as usize;
    d.params()
        .iter()
        .enumerate()
        .map(|(i, p)| ParamNovo {
            de: Some(i),
            nome: p.decl.nome.clone(),
            tipo: tipo_de_param(texto, base, p),
            padrao: padrao_de_param(texto, base, p),
            valor: None,
        })
        .collect()
}

fn identificador_valido(n: &str) -> bool {
    let mut cs = n.chars();
    matches!(cs.next(), Some(ch) if ch.is_alphabetic() || ch == '_')
        && cs.all(|ch| ch.is_alphanumeric() || ch == '_')
        && gandr_sintaxe::token::palavra_reservada(n).is_none()
}

/// Muda a assinatura da declaração `d` (e da família dela) para `novos` e,
/// se dado, o retorno. Devolve as trocas por módulo.
fn mudar(
    c: &Ctx,
    d: Dona,
    novos: &[ParamNovo],
    retorno: Option<&str>,
) -> Result<Vec<(usize, Vec<Troca>)>, String> {
    let antigos = d.params();
    if antigos.iter().any(|p| p.variadico) || novos.iter().any(|p| p.nome.starts_with("...")) {
        return Err(format!(
            "{} recebe vários valores no último parâmetro; mude essa assinatura à mão",
            d.rotulo()
        ));
    }
    // Validação.
    let mut nomes = HashSet::new();
    let mut com_padrao = false;
    for p in novos {
        if !identificador_valido(&p.nome) {
            return Err(format!("`{}` não serve como nome de parâmetro", p.nome));
        }
        if p.nome == "isto" {
            return Err("`isto` não pode ser parâmetro".into());
        }
        if !nomes.insert(p.nome.as_str()) {
            return Err(format!("o parâmetro `{}` aparece duas vezes", p.nome));
        }
        if let Some(i) = p.de {
            if i >= antigos.len() {
                return Err(format!("não existe o parâmetro {} para manter", i + 1));
            }
        }
        let padrao = p.padrao.as_deref().is_some_and(|x| !x.trim().is_empty());
        if com_padrao && !padrao {
            return Err(format!(
                "`{}` não tem valor padrão e vem depois de um que tem; ponha antes dos que têm valor padrão",
                p.nome
            ));
        }
        com_padrao |= padrao;
    }
    let fam = familia(c, d);
    let lista_chamadas = chamadas(c, &fam)?;
    let mut trocas = Trocas::default();

    // 1. Os corpos: renomear os parâmetros que mudaram de nome; um que sai não pode estar em uso.
    for x in &fam {
        let params = x.params();
        for (i, p) in params.iter().enumerate() {
            let usos = c.usos(p.decl.span.inicio);
            match novos.iter().find(|n| n.de == Some(i)) {
                None if !usos.is_empty() => {
                    return Err(format!(
                        "`{}` ainda é usado no corpo de {}; tire o uso antes de tirar o parâmetro",
                        p.decl.nome,
                        x.rotulo()
                    ));
                }
                Some(n) if n.nome != antigos[i].decl.nome && n.nome != p.decl.nome => {
                    for u in usos {
                        if let Some((m, off)) = c.local(u.inicio) {
                            trocas.pôr(
                                m,
                                Troca {
                                    ini: off,
                                    fim: off + (u.fim - u.inicio) as usize,
                                    novo: n.nome.clone(),
                                },
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // 2. As declarações.
    for x in &fam {
        let texto = c.texto_de(x.m);
        let base = c.est.an.modulos[x.m].base as usize;
        let params = x.params();
        let nome = x.f.nome.as_ref().ok_or("declaração sem nome")?;
        let depois = nome.span.fim as usize - base;
        let abre = texto[depois..]
            .find('(')
            .map(|i| i + depois)
            .ok_or("não achei os parênteses da declaração")?;
        let f = fecha(texto, abre).ok_or("não achei o fim dos parâmetros")?;
        let partes: Vec<String> = novos
            .iter()
            .map(|n| {
                if let Some(i) = n.de {
                    let p = &params[i];
                    let tipo = tipo_de_param(texto, base, p);
                    let padrao = padrao_de_param(texto, base, p);
                    let antigo = &antigos[i];
                    let mesmo_nome = n.nome == antigo.decl.nome;
                    let base_tipo =
                        tipo_de_param(c.texto_de(d.m), c.est.an.modulos[d.m].base as usize, antigo);
                    let base_padrao = padrao_de_param(
                        c.texto_de(d.m),
                        c.est.an.modulos[d.m].base as usize,
                        antigo,
                    );
                    if mesmo_nome && n.tipo == base_tipo && n.padrao == base_padrao {
                        let (a, b) = trecho_param(texto, base, p);
                        return texto[a..b].to_string();
                    }
                    let nome = if mesmo_nome {
                        p.decl.nome.clone()
                    } else {
                        n.nome.clone()
                    };
                    let tipo = if n.tipo == base_tipo {
                        tipo
                    } else {
                        n.tipo.clone()
                    };
                    let padrao = if n.padrao == base_padrao {
                        padrao
                    } else {
                        n.padrao.clone()
                    };
                    escrever_param(&nome, &tipo, padrao.as_deref())
                } else {
                    escrever_param(&n.nome, &n.tipo, n.padrao.as_deref())
                }
            })
            .collect();
        // Métodos guardam o `isto` implícito: não está escrito, então a lista é só a dos parâmetros.
        trocas.pôr(
            x.m,
            Troca {
                ini: abre + 1,
                fim: f,
                novo: partes.join(", "),
            },
        );
        if let Some(r) = retorno {
            let r = r.trim();
            match &x.f.retorno {
                Some(t) => {
                    let (ta, tb) = (
                        t.span().inicio as usize - base,
                        t.span().fim as usize - base,
                    );
                    if r.is_empty() {
                        trocas.pôr(
                            x.m,
                            Troca {
                                ini: f + 1,
                                fim: tb,
                                novo: String::new(),
                            },
                        );
                    } else if texto[ta..tb] != *r {
                        trocas.pôr(
                            x.m,
                            Troca {
                                ini: ta,
                                fim: tb,
                                novo: r.to_string(),
                            },
                        );
                    }
                }
                None if !r.is_empty() && !x.construtor => {
                    trocas.pôr(
                        x.m,
                        Troca {
                            ini: f + 1,
                            fim: f + 1,
                            novo: format!(": {r}"),
                        },
                    );
                }
                _ => {}
            }
        }
    }

    // 3. As chamadas, das de dentro para as de fora.
    let mut ordem: Vec<&Chamada> = lista_chamadas.iter().collect();
    ordem.sort_by_key(|ch| ch.span.1 - ch.span.0);
    for ch in ordem {
        let texto = c.texto_de(ch.m);
        let nomes_alvo: Vec<&str> = ch
            .alvo
            .params()
            .iter()
            .map(|p| p.decl.nome.as_str())
            .collect();
        // Argumento de cada parâmetro antigo, e os posicionais que sobram.
        let mut mapa: Vec<Option<usize>> = vec![None; antigos.len()];
        let mut sobras = Vec::new();
        let mut k = 0;
        for (ai, a) in ch.args.iter().enumerate() {
            match &a.nome {
                Some((n, _)) => {
                    if let Some(i) = nomes_alvo.iter().position(|x| x == n) {
                        mapa[i] = Some(ai);
                    }
                }
                None => {
                    if k < mapa.len() {
                        mapa[k] = Some(ai);
                    } else {
                        sobras.push(ai);
                    }
                    k += 1;
                }
            }
        }
        let texto_arg = |ai: usize| {
            let s = ch.args[ai].valor.span;
            let mb = c.est.an.modulos[ch.m].base as usize;
            trocas.texto(texto, ch.m, s.inicio as usize - mb, s.fim as usize - mb)
        };
        let mut sobra = sobras.into_iter();
        let mut saida = Vec::new();
        let mut nomeado = false;
        for n in novos {
            let valor = match n.de {
                Some(i) => match mapa[i] {
                    Some(ai) => Some(texto_arg(ai)),
                    // Omitido: vale o padrão antigo; se o novo não tem padrão, ele vai escrito.
                    None if n.padrao.is_none() => antigos[i].padrao.as_ref().map(|_| {
                        padrao_de_param(
                            c.texto_de(d.m),
                            c.est.an.modulos[d.m].base as usize,
                            &antigos[i],
                        )
                        .unwrap_or_default()
                    }),
                    None => None,
                },
                None => match sobra.next() {
                    Some(ai) => Some(texto_arg(ai)),
                    None => n.valor.clone().filter(|v| !v.trim().is_empty()),
                },
            };
            match valor {
                Some(v) if nomeado => saida.push(format!("{}: {v}", n.nome)),
                Some(v) => saida.push(v),
                None if n.padrao.as_deref().is_some_and(|x| !x.trim().is_empty()) => nomeado = true,
                None => {
                    return Err(format!(
                        "falta o valor de `{}` nas chamadas; dê um valor para elas ou um padrão",
                        n.nome
                    ))
                }
            }
        }
        let novo = saida.join(", ");
        let t = if ch.sem_parenteses {
            if novo.is_empty() {
                continue;
            }
            Troca {
                ini: ch.dentro.0,
                fim: ch.dentro.1,
                novo: format!("({novo})"),
            }
        } else {
            Troca {
                ini: ch.dentro.0,
                fim: ch.dentro.1,
                novo,
            }
        };
        if texto[t.ini..t.fim] != t.novo {
            trocas.pôr(ch.m, t);
        }
    }
    let mut r: Vec<(usize, Vec<Troca>)> = trocas
        .0
        .into_iter()
        .filter(|(_, v)| !v.is_empty())
        .collect();
    r.sort_by_key(|(m, _)| *m);
    Ok(r)
}

fn escrever_param(nome: &str, tipo: &str, padrao: Option<&str>) -> String {
    let mut s = nome.to_string();
    if !tipo.trim().is_empty() {
        s.push_str(": ");
        s.push_str(tipo.trim());
    }
    if let Some(p) = padrao.filter(|p| !p.trim().is_empty()) {
        s.push_str(" = ");
        s.push_str(p.trim());
    }
    s
}

/// Valor neutro de um tipo, para as chamadas que não passavam o parâmetro novo.
fn neutro(t: Option<&Tipo>) -> &'static str {
    match t {
        Some(Tipo::Inteiro) => "0",
        Some(Tipo::Real) => "0.0",
        Some(Tipo::Texto) => "\"\"",
        Some(Tipo::Logico) => "falso",
        Some(Tipo::Caractere) => "' '",
        Some(Tipo::Vetor(_)) => "[]",
        _ => "nulo",
    }
}

// ----- ações rápidas -------------------------------------------------------------------------

fn acao(c: &Ctx, titulo: String, trocas: Vec<(usize, Vec<Troca>)>) -> Acao {
    let mut a = Acao::nova(titulo, "refactor.rewrite", c.principal, Vec::new());
    a.trocas = trocas;
    a
}

pub fn acoes(c: &Ctx, a: usize) -> Vec<Acao> {
    let mut v = Vec::new();
    let Some((d, param)) = dona_no_cursor(c, a) else {
        return v;
    };
    if let Some(i) = param {
        let n = d.params().len();
        let nome = &d.params()[i].decl.nome;
        for (j, lado) in [(i.wrapping_sub(1), "esquerda"), (i + 1, "direita")] {
            if j >= n {
                continue;
            }
            let mut novos = atuais(c, &d);
            novos.swap(i, j);
            if let Ok(t) = mudar(c, d, &novos, None) {
                v.push(acao(
                    c,
                    format!("Mover parâmetro `{nome}` para a {lado}"),
                    t,
                ));
            }
        }
    }
    v
}

/// "Adicionar parâmetro" a partir de uma chamada com argumentos a mais (E2006).
pub fn sobras(c: &Ctx, la: usize, lb: usize) -> Vec<Acao> {
    let mut v = Vec::new();
    for diag in &c.est.an.diagnosticos {
        if diag.codigo != "E2006" {
            continue;
        }
        let Some(s) = diag.span_principal() else {
            continue;
        };
        if (s.fim as usize) < la
            || (s.inicio as usize) > lb
            || c.local(s.inicio).map(|x| x.0) != Some(c.principal)
        {
            continue;
        }
        let mut achou = None;
        visitar(c.arvore, &mut |p| {
            if let Some(No::E(e)) = p.last() {
                if let ExprK::Chamada { funcao, args } = &e.tipo {
                    if args.iter().any(|x| x.valor.span == s) {
                        achou = Some((*e, &**funcao, args.as_slice()));
                    }
                }
            }
        });
        let Some((_, funcao, args)) = achou else {
            continue;
        };
        let pos = match &funcao.tipo {
            ExprK::Nome(_) => funcao.span.inicio,
            ExprK::Membro { span_nome, .. } => span_nome.inicio,
            _ => continue,
        };
        let Some((dp, _)) = c.decl_em(pos) else {
            continue;
        };
        let Some(d) = dona_por_decl(c, dp) else {
            continue;
        };
        let mut novos = atuais(c, &d);
        let posicionais: Vec<&Arg> = args.iter().filter(|x| x.nome.is_none()).collect();
        let extras = &posicionais[d.params().len().min(posicionais.len())..];
        if extras.is_empty() || novos.iter().any(|x| x.padrao.is_some()) {
            continue;
        }
        let donos: Vec<Arg> = extras.iter().map(|x| (*x).clone()).collect();
        let sugeridos = super::criar::params_dos_args(c, &donos);
        let mut usados: HashSet<String> = novos.iter().map(|x| x.nome.clone()).collect();
        for (x, (nome, tipo)) in extras.iter().zip(sugeridos) {
            let mut n = nome.clone();
            let mut k = 2;
            while !usados.insert(n.clone()) {
                n = format!("{nome}{k}");
                k += 1;
            }
            let t = super::criar::tipo_do_argumento(c, &x.valor);
            novos.push(ParamNovo {
                de: None,
                nome: n,
                tipo,
                padrao: None,
                valor: Some(neutro(t.as_ref()).to_string()),
            });
        }
        let titulo = if extras.len() == 1 {
            format!(
                "Adicionar o parâmetro `{}` em {}",
                novos.last().unwrap().nome,
                d.rotulo()
            )
        } else {
            format!("Adicionar {} parâmetros em {}", extras.len(), d.rotulo())
        };
        if let Ok(t) = mudar(c, d, &novos, None) {
            let mut a = acao(c, titulo, t);
            a.tipo = "quickfix";
            a.preferida = true;
            v.push(a);
        }
    }
    v
}

/// A declaração que uma refatoração no cursor mudaria (a função dona de um
/// parâmetro, por exemplo), para saber se outros arquivos a usam.
pub fn decl_afetada(doc: &Documento, est: &Estado, a: usize) -> Option<u32> {
    let c = Ctx::novo(doc, est);
    if let Some((d, _)) = dona_no_cursor(&c, a) {
        if let Some(n) = &d.f.nome {
            return Some(n.span.inicio);
        }
    }
    c.decl_em(a as u32).map(|(p, _)| p)
}

/// A ação que abre o diálogo de mudar a assinatura (um comando do editor).
pub fn comando(c: &Ctx, a: usize) -> Option<Json> {
    let (d, _) = dona_no_cursor(c, a)?;
    let titulo = format!("Mudar assinatura de {}...", d.rotulo());
    let (l, col) = c.doc.linhas.posicao(c.texto, a);
    let pos = Json::objeto()
        .com("line", l as i64)
        .com("character", col as i64);
    Some(
        Json::objeto()
            .com("title", titulo.as_str())
            .com("kind", "refactor.rewrite")
            .com(
                "command",
                Json::objeto()
                    .com("title", titulo.as_str())
                    .com("command", "gandr.mudarAssinatura")
                    .com(
                        "arguments",
                        Json::Lista(vec![Json::from(c.doc.uri.as_str()), pos]),
                    ),
            ),
    )
}

// ----- pedidos do editor ---------------------------------------------------------------------

fn param_json(p: &ParamNovo) -> Json {
    let mut j = Json::objeto()
        .com("nome", p.nome.as_str())
        .com("tipo", p.tipo.as_str());
    if let Some(x) = &p.padrao {
        j = j.com("padrao", x.as_str());
    }
    j
}

/// `gandr/assinatura`: a assinatura no cursor, para o diálogo.
pub fn assinatura_atual(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = doc.estado.as_deref() else {
        return Ok(Json::Nulo);
    };
    let c = Ctx::novo(doc, est);
    let a = byte_de(&doc.texto, &doc.linhas, p.obter("position"));
    let Some((d, _)) = dona_no_cursor(&c, a) else {
        return Err((
            RECUSADO,
            "o cursor não está numa função, método ou construtor".into(),
        ));
    };
    let texto = c.texto_de(d.m);
    let base = c.est.an.modulos[d.m].base as usize;
    let retorno = d
        .f
        .retorno
        .as_ref()
        .map(|t| texto[t.span().inicio as usize - base..t.span().fim as usize - base].to_string())
        .unwrap_or_default();
    let fam = familia(&c, d);
    let mut j = Json::objeto()
        .com("nome", d.nome())
        .com("rotulo", d.rotulo().as_str())
        .com("construtor", d.construtor)
        .com("retorno", retorno.as_str())
        .com(
            "parametros",
            Json::Lista(atuais(&c, &d).iter().map(param_json).collect()),
        )
        .com("versoes", fam.len() as i64);
    if d.params().iter().any(|x| x.variadico) {
        j = j.com(
            "aviso",
            "o último parâmetro recebe vários valores; essa assinatura muda à mão",
        );
    }
    match chamadas(&c, &fam) {
        Ok(v) => j = j.com("chamadas", v.len() as i64),
        Err(e) => j = j.com("aviso", e.as_str()),
    }
    Ok(j)
}

/// `gandr/mudarAssinatura`: as edições do projeto para a assinatura nova.
pub fn mudar_assinatura(s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = doc.estado.as_deref() else {
        return Err((RECUSADO, "o arquivo ainda não foi analisado".into()));
    };
    let c = Ctx::novo(doc, est);
    let a = byte_de(&doc.texto, &doc.linhas, p.obter("position"));
    let Some((d, _)) = dona_no_cursor(&c, a) else {
        return Err((
            RECUSADO,
            "o cursor não está numa função, método ou construtor".into(),
        ));
    };
    if let Some(n) = &d.f.nome {
        let fora = super::super::uso::outros_arquivos(s, doc, est, n.span.inicio);
        if !fora.is_empty() {
            return Err((
                RECUSADO,
                super::super::acoes::motivo_usado_fora(est, n.span.inicio, &fora),
            ));
        }
    }
    let Some(lista) = p.obter("parametros").and_then(Json::lista) else {
        return Err((PARAMETROS_INVALIDOS, "falta a lista de parâmetros".into()));
    };
    let texto_de = |j: &Json, k: &str| j.obter(k).and_then(Json::texto).map(str::to_string);
    let novos: Vec<ParamNovo> = lista
        .iter()
        .map(|j| ParamNovo {
            de: j.obter("de").and_then(Json::inteiro).map(|x| x as usize),
            nome: texto_de(j, "nome").unwrap_or_default().trim().to_string(),
            tipo: texto_de(j, "tipo").unwrap_or_default(),
            padrao: texto_de(j, "padrao").filter(|x| !x.trim().is_empty()),
            valor: texto_de(j, "valor").filter(|x| !x.trim().is_empty()),
        })
        .collect();
    let retorno = texto_de(p, "retorno");
    match mudar(&c, d, &novos, retorno.as_deref()) {
        Ok(t) => {
            let a = acao(&c, "Mudar assinatura".into(), t);
            Ok(a.json(&c).obter("edit").cloned().unwrap_or(Json::Nulo))
        }
        Err(e) => Err((RECUSADO, e)),
    }
}
