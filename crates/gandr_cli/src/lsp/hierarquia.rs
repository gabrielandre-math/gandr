//! Ir para a implementação, hierarquia de tipos e hierarquia de chamadas.
//!
//! Os itens das hierarquias levam em `data` a chave do módulo e a distância
//! do nome ao começo dele, para o pedido seguinte (supertipos, subtipos,
//! chamadas) achar a mesma declaração em qualquer análise. Subtipos,
//! implementações e chamadas que chegam buscam também nos arquivos da pasta
//! que usam os nomes envolvidos.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use gandr_diagnosticos::Span;
use gandr_semantica::Tipo;
use gandr_sintaxe::ast::{MembroK, TipoAst, TipoClasse};

use super::indice::{Alvo, Especie};
use super::refatorar::{visitar, No};
use super::texto::{byte_de, caminho_da_uri, uri_do_caminho, Linhas};
use super::uso::{outras_analises, tem_palavra};
use super::{Documento, Estado, Resposta, Servidor};
use crate::json::Json;

/// Uma análise e o endereço do arquivo principal dela, quando é um
/// documento aberto (o endereço que o editor usa).
type Analise = (Rc<Estado>, Option<String>);

/// Identidade de uma declaração entre análises: chave do módulo e distância.
type Chave = (String, u32);

fn chave_de(est: &Estado, d: u32) -> Option<Chave> {
    let i = est.an.indice_do_modulo(d)?;
    let m = &est.an.modulos[i];
    Some((m.chave.clone(), d - m.base))
}

fn decl_de(est: &Estado, k: &Chave) -> Option<u32> {
    let m = est.an.modulos.iter().find(|m| m.chave == k.0)?;
    Some(m.base + k.1)
}

fn uri_de_modulo(est: &Estado, i: usize, uri_principal: Option<&str>) -> String {
    match uri_principal {
        Some(u) if i == est.an.principal() => u.to_string(),
        _ => uri_do_caminho(&est.an.caminho(i)),
    }
}

fn intervalo(est: &Estado, i: usize, s: Span) -> Json {
    let m = &est.an.modulos[i];
    let t = &m.fonte.texto;
    let a = s.inicio.saturating_sub(m.base) as usize;
    let b = s.fim.saturating_sub(m.base) as usize;
    Linhas::new(t).json_intervalo(t, a.min(t.len()), b.min(t.len()))
}

fn tipo_lsp(e: Especie) -> i64 {
    match e {
        Especie::Classe(TipoClasse::Interface) => 11,
        Especie::Classe(TipoClasse::Enumeracao) => 10,
        Especie::Classe(TipoClasse::Registro) => 23,
        Especie::Classe(_) => 5,
        Especie::Metodo => 6,
        Especie::Construtor => 9,
        Especie::Campo => 8,
        _ => 12,
    }
}

fn eh_chamavel(e: Especie) -> bool {
    matches!(e, Especie::Funcao | Especie::Metodo | Especie::Construtor)
}

/// Item de hierarquia (o mesmo formato serve para tipos e chamadas).
fn item(est: &Estado, uri_principal: Option<&str>, d: u32) -> Option<Json> {
    let info = est.indice.decls.get(&d)?;
    let i = info.modulo;
    let m = &est.an.modulos[i];
    if crate::eh_modulo_embutido(m) {
        return None;
    }
    let arquivo = Path::new(&m.chave)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let detalhe = match &info.classe {
        Some(c) => format!("{c} em {arquivo}"),
        None => arquivo,
    };
    Some(
        Json::objeto()
            .com("name", info.nome.as_str())
            .com("kind", tipo_lsp(info.especie))
            .com("detail", detalhe.as_str())
            .com("uri", uri_de_modulo(est, i, uri_principal))
            .com("range", intervalo(est, i, info.inteiro))
            .com("selectionRange", intervalo(est, i, info.span))
            .com(
                "data",
                Json::objeto()
                    .com("chave", m.chave.as_str())
                    .com("d", (d - m.base) as i64),
            ),
    )
}

/// Item do código solto de um arquivo (quem chama fora de qualquer função).
fn item_do_arquivo(est: &Estado, i: usize, uri_principal: Option<&str>) -> Json {
    let m = &est.an.modulos[i];
    let t = &m.fonte.texto;
    let nome = Path::new(&m.chave)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let tudo = Linhas::new(t).json_intervalo(t, 0, t.len());
    let zero = Linhas::new(t).json_intervalo(t, 0, 0);
    Json::objeto()
        .com("name", nome.as_str())
        .com("kind", 1)
        .com("detail", "código do arquivo")
        .com("uri", uri_de_modulo(est, i, uri_principal))
        .com("range", tudo)
        .com("selectionRange", zero)
        .com(
            "data",
            Json::objeto()
                .com("chave", m.chave.as_str())
                .com("arquivo", true),
        )
}

/// A análise e a declaração de um item vindo do editor.
fn de_item(s: &Servidor, p: &Json) -> Option<(Analise, Result<u32, usize>)> {
    let it = p.obter("item")?;
    let uri = it.obter("uri").and_then(Json::texto)?;
    let data = it.obter("data")?;
    let chave = data.obter("chave").and_then(Json::texto)?.to_string();
    let analise: Analise = match s.docs.get(uri).and_then(|d| d.estado.clone()) {
        Some(e) => (e, Some(uri.to_string())),
        None => {
            let caminho = crate::normalizar(&caminho_da_uri(uri)?);
            let texto = match s.docs.get(uri) {
                Some(d) => d.texto.clone(),
                None => crate::ler_do_disco(&caminho)?,
            };
            (s.analise_do_arquivo(&caminho, &texto), None)
        }
    };
    let est = &analise.0;
    let i = est.an.modulos.iter().position(|m| m.chave == chave)?;
    if data.obter("arquivo").and_then(Json::logico) == Some(true) {
        return Some((analise, Err(i)));
    }
    let d = est.an.modulos[i].base + data.obter("d").and_then(Json::inteiro)? as u32;
    est.indice.decls.get(&d)?;
    Some((analise, Ok(d)))
}

fn decl_no_cursor(doc: &Documento, est: &Estado, p: &Json) -> Option<u32> {
    let pos = byte_de(&doc.texto, &doc.linhas, p.obter("position")) as u32;
    match est.indice.no_ponto(pos)?.alvo {
        Alvo::Decl(d) => Some(d),
        _ => None,
    }
}

// ----- classes ---------------------------------------------------------------------------

struct Cl {
    /// Índice da análise no universo.
    a: usize,
    d: u32,
    chave: Chave,
    nome: String,
    pais: Vec<Chave>,
    /// Métodos declarados: nome e posição do nome.
    metodos: Vec<(String, u32)>,
}

/// As classes (de todo tipo) dos módulos do usuário de uma análise.
fn classes_de(est: &Estado, a: usize, saida: &mut Vec<Cl>, vistas: &mut HashSet<Chave>) {
    for (k, m) in est.an.modulos.iter().enumerate() {
        if crate::eh_modulo_embutido(m) {
            continue;
        }
        let analise = est.an.analises.get(k).and_then(Option::as_ref);
        visitar(&m.arvore.instrucoes, &mut |pilha| {
            let Some(No::C(c)) = pilha.last() else {
                return;
            };
            let d = c.nome.span.inicio;
            let Some(chave) = chave_de(est, d) else {
                return;
            };
            if !vistas.insert(chave.clone()) {
                return;
            }
            let pais = c
                .pai
                .iter()
                .chain(&c.interfaces)
                .chain(&c.mesclas)
                .filter_map(|t| match t {
                    TipoAst::Nome { span, .. } => match est.indice.no_ponto(span.inicio)?.alvo {
                        Alvo::Decl(p) => chave_de(est, p),
                        _ => None,
                    },
                    _ => None,
                })
                .collect();
            let metodos = c
                .membros
                .iter()
                .filter_map(|mb| match &mb.k {
                    MembroK::Metodo { funcao, .. } => {
                        let n = funcao.nome.as_ref()?;
                        // o nome interno distingue as versões de um método sobrecarregado
                        let interno = analise
                            .and_then(|x| x.metodos_internos.get(&funcao.id))
                            .cloned()
                            .unwrap_or_else(|| n.nome.clone());
                        Some((interno, n.span.inicio))
                    }
                    _ => None,
                })
                .collect();
            saida.push(Cl {
                a,
                d,
                chave,
                nome: c.nome.nome.clone(),
                pais,
                metodos,
            });
        });
    }
}

/// A análise de partida e as dos arquivos da pasta que usam a classe ou os
/// descendentes dela (a busca cresce até parar de achar arquivos).
fn universo(s: &Servidor, base: Analise, nome: &str) -> (Vec<Analise>, Vec<Cl>) {
    let mut vistas = HashSet::new();
    let mut cls = Vec::new();
    classes_de(&base.0, 0, &mut cls, &mut vistas);
    let mut usados: HashSet<PathBuf> = base
        .0
        .an
        .modulos
        .iter()
        .map(|m| PathBuf::from(&m.chave))
        .collect();
    let mut ests = vec![base];
    let textos = super::acoes::textos_da_pasta(s);
    let mut nomes: HashSet<String> = HashSet::from([nome.to_string()]);
    loop {
        // descendentes já conhecidos também puxam arquivos
        loop {
            let antes = nomes.len();
            let por_chave: HashMap<&Chave, &str> =
                cls.iter().map(|c| (&c.chave, c.nome.as_str())).collect();
            let novos: Vec<String> = cls
                .iter()
                .filter(|c| {
                    c.pais
                        .iter()
                        .any(|p| por_chave.get(p).is_some_and(|n| nomes.contains(*n)))
                })
                .map(|c| c.nome.clone())
                .collect();
            nomes.extend(novos);
            if nomes.len() == antes {
                break;
            }
        }
        let mut achou = false;
        for (caminho, texto) in &textos {
            if usados.contains(caminho) || !nomes.iter().any(|n| tem_palavra(texto, n)) {
                continue;
            }
            let e = s.analise_do_arquivo(caminho, texto);
            usados.insert(caminho.clone());
            usados.extend(e.an.modulos.iter().map(|m| PathBuf::from(&m.chave)));
            classes_de(&e, ests.len(), &mut cls, &mut vistas);
            ests.push((e, None));
            achou = true;
        }
        if !achou {
            break;
        }
    }
    (ests, cls)
}

/// Descendentes (filhos, netos...) de uma classe.
fn descendentes<'c>(cls: &'c [Cl], raiz: &Chave, so_filhos: bool) -> Vec<&'c Cl> {
    let mut v: Vec<&Cl> = Vec::new();
    let mut fila = vec![raiz.clone()];
    let mut vistos = HashSet::from([raiz.clone()]);
    while let Some(k) = fila.pop() {
        for c in cls.iter().filter(|c| c.pais.contains(&k)) {
            if vistos.insert(c.chave.clone()) {
                v.push(c);
                if !so_filhos {
                    fila.push(c.chave.clone());
                }
            }
        }
    }
    v
}

/// A classe de uma declaração: ela mesma, a dona de um membro ou a do tipo
/// de uma variável.
fn classe_da_decl(est: &Estado, d: u32) -> Option<u32> {
    let info = est.indice.decls.get(&d)?;
    let nome = match (&info.especie, &info.classe, &info.tipo) {
        (Especie::Classe(_), _, _) => return Some(d),
        (_, Some(c), _) => c.clone(),
        (_, _, Some(Tipo::Objeto(r))) => r.nome.to_string(),
        _ => return None,
    };
    est.indice
        .decls
        .iter()
        .filter(|(_, x)| matches!(x.especie, Especie::Classe(_)) && x.nome == nome)
        .map(|(k, _)| *k)
        .min()
}

// ----- implementação ---------------------------------------------------------------------

/// `textDocument/implementation`: as classes que herdam ou implementam a do
/// cursor, ou os métodos que sobrescrevem o do cursor.
pub fn implementacao(s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = doc.estado.clone() else {
        return Ok(Json::Nulo);
    };
    let Some(d) = decl_no_cursor(doc, &est, p) else {
        return Ok(Json::Lista(Vec::new()));
    };
    let Some(info) = est.indice.decls.get(&d) else {
        return Ok(Json::Lista(Vec::new()));
    };
    let metodo = match info.especie {
        Especie::Classe(_) => None,
        Especie::Metodo => Some(info.nome.clone()),
        _ => return Ok(Json::Lista(Vec::new())),
    };
    let Some(cd) = classe_da_decl(&est, d) else {
        return Ok(Json::Lista(Vec::new()));
    };
    let Some(raiz) = chave_de(&est, cd) else {
        return Ok(Json::Lista(Vec::new()));
    };
    let nome = est.indice.decls[&cd].nome.clone();
    let (ests, cls) = universo(s, (est.clone(), Some(doc.uri.clone())), &nome);
    // a versão exata do método no cursor (pelo nome interno, quando sobrecarregado)
    let metodo = metodo.map(|n| {
        cls.iter()
            .flat_map(|c| c.metodos.iter())
            .find(|(_, p)| *p == info.span.inicio)
            .map(|(m, _)| m.clone())
            .unwrap_or(n)
    });
    let mut v = Vec::new();
    for c in descendentes(&cls, &raiz, false) {
        let (e, uri) = &ests[c.a];
        let alvo = match &metodo {
            None => Some(c.d),
            Some(n) => c.metodos.iter().find(|(m, _)| m == n).map(|(_, p)| *p),
        };
        let Some(alvo) = alvo else { continue };
        let Some(i) = e.an.indice_do_modulo(alvo) else {
            continue;
        };
        let Some(info) = e.indice.decls.get(&alvo) else {
            continue;
        };
        v.push(
            Json::objeto()
                .com("uri", uri_de_modulo(e, i, uri.as_deref()))
                .com("range", intervalo(e, i, info.span)),
        );
    }
    Ok(Json::Lista(v))
}

// ----- hierarquia de tipos ---------------------------------------------------------------

pub fn preparar_tipos(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = doc.estado.as_deref() else {
        return Ok(Json::Nulo);
    };
    let Some(cd) = decl_no_cursor(doc, est, p).and_then(|d| classe_da_decl(est, d)) else {
        return Ok(Json::Nulo);
    };
    Ok(match item(est, Some(&doc.uri), cd) {
        Some(i) => Json::Lista(vec![i]),
        None => Json::Nulo,
    })
}

pub fn supertipos(s: &Servidor, p: &Json) -> Resposta {
    let Some(((est, uri), Ok(d))) = de_item(s, p) else {
        return Ok(Json::Nulo);
    };
    let mut cls = Vec::new();
    classes_de(&est, 0, &mut cls, &mut HashSet::new());
    let Some(c) = cls.iter().find(|c| c.d == d) else {
        return Ok(Json::Lista(Vec::new()));
    };
    let v = c
        .pais
        .iter()
        .filter_map(|k| item(&est, uri.as_deref(), decl_de(&est, k)?))
        .collect();
    Ok(Json::Lista(v))
}

pub fn subtipos(s: &Servidor, p: &Json) -> Resposta {
    let Some(((est, uri), Ok(d))) = de_item(s, p) else {
        return Ok(Json::Nulo);
    };
    let (Some(raiz), Some(info)) = (chave_de(&est, d), est.indice.decls.get(&d)) else {
        return Ok(Json::Nulo);
    };
    let nome = info.nome.clone();
    let (ests, cls) = universo(s, (est, uri), &nome);
    let v = descendentes(&cls, &raiz, true)
        .into_iter()
        .filter_map(|c| {
            let (e, u) = &ests[c.a];
            item(e, u.as_deref(), c.d)
        })
        .collect();
    Ok(Json::Lista(v))
}

// ----- hierarquia de chamadas ------------------------------------------------------------

pub fn preparar_chamadas(_s: &Servidor, doc: &Documento, p: &Json) -> Resposta {
    let Some(est) = doc.estado.as_deref() else {
        return Ok(Json::Nulo);
    };
    let Some(d) = decl_no_cursor(doc, est, p) else {
        return Ok(Json::Nulo);
    };
    if !est
        .indice
        .decls
        .get(&d)
        .is_some_and(|i| eh_chamavel(i.especie))
    {
        return Ok(Json::Nulo);
    }
    Ok(match item(est, Some(&doc.uri), d) {
        Some(i) => Json::Lista(vec![i]),
        None => Json::Nulo,
    })
}

/// O nome é chamado ali (vem um `(` depois)? Tira os imports e os usos como valor.
fn eh_chamada(est: &Estado, s: Span) -> bool {
    let Some(i) = est.an.indice_do_modulo(s.inicio) else {
        return false;
    };
    let m = &est.an.modulos[i];
    let fim = s.fim.saturating_sub(m.base) as usize;
    m.fonte
        .texto
        .get(fim..)
        .is_some_and(|r| r.trim_start_matches([' ', '\t']).starts_with('('))
}

/// A função (ou método, ou construtor) mais justa em volta de uma posição.
fn funcao_em_volta(est: &Estado, pos: u32) -> Option<u32> {
    est.indice
        .decls
        .iter()
        .filter(|(_, x)| eh_chamavel(x.especie))
        .filter(|(_, x)| x.inteiro.inicio <= pos && pos < x.inteiro.fim)
        .min_by_key(|(_, x)| x.inteiro.fim - x.inteiro.inicio)
        .map(|(k, _)| *k)
}

pub fn chamadas_que_chegam(s: &Servidor, p: &Json) -> Resposta {
    let Some(((est, uri), Ok(d))) = de_item(s, p) else {
        return Ok(Json::Nulo);
    };
    let mut analises: Vec<(Rc<Estado>, Option<String>, Alvo)> =
        vec![(est.clone(), uri.clone(), Alvo::Decl(d))];
    for (e, a) in outras_analises(s, &est, d) {
        analises.push((e, None, a));
    }
    // quem chama -> (item, trechos)
    let mut grupos: Vec<(Chave, Json, Vec<Json>)> = Vec::new();
    let mut vistos: HashSet<(String, u32)> = HashSet::new();
    for (e, u, alvo) in &analises {
        for o in e
            .indice
            .do_alvo(alvo)
            .filter(|o| !o.eh_decl && eh_chamada(e, o.span))
        {
            let Some(i) = e.an.indice_do_modulo(o.span.inicio) else {
                continue;
            };
            let m = &e.an.modulos[i];
            if crate::eh_modulo_embutido(m)
                || !vistos.insert((m.chave.clone(), o.span.inicio - m.base))
            {
                continue;
            }
            let (chave, it) = match funcao_em_volta(e, o.span.inicio) {
                Some(f) => match (chave_de(e, f), item(e, u.as_deref(), f)) {
                    (Some(k), Some(it)) => (k, it),
                    _ => continue,
                },
                None => (
                    (m.chave.clone(), u32::MAX),
                    item_do_arquivo(e, i, u.as_deref()),
                ),
            };
            let trecho = intervalo(e, i, o.span);
            match grupos.iter_mut().find(|(k, _, _)| *k == chave) {
                Some((_, _, v)) => v.push(trecho),
                None => grupos.push((chave, it, vec![trecho])),
            }
        }
    }
    let v = grupos
        .into_iter()
        .map(|(_, it, r)| {
            Json::objeto()
                .com("from", it)
                .com("fromRanges", Json::Lista(r))
        })
        .collect();
    Ok(Json::Lista(v))
}

pub fn chamadas_que_saem(s: &Servidor, p: &Json) -> Resposta {
    let Some(((est, uri), quem)) = de_item(s, p) else {
        return Ok(Json::Nulo);
    };
    let (i, dentro) = match quem {
        Ok(d) => {
            let info = &est.indice.decls[&d];
            (info.modulo, info.inteiro)
        }
        Err(i) => {
            let m = &est.an.modulos[i];
            (
                i,
                Span {
                    inicio: m.base,
                    fim: m.base + m.fonte.texto.len() as u32,
                },
            )
        }
    };
    let solto = quem.is_err();
    let mut grupos: Vec<(u32, Vec<Json>)> = Vec::new();
    for o in &est.indice.ocorrencias {
        if o.eh_decl
            || o.span.inicio < dentro.inicio
            || o.span.fim > dentro.fim
            || !eh_chamada(&est, o.span)
        {
            continue;
        }
        let Alvo::Decl(t) = o.alvo else { continue };
        if !est
            .indice
            .decls
            .get(&t)
            .is_some_and(|x| eh_chamavel(x.especie))
        {
            continue;
        }
        if solto && funcao_em_volta(&est, o.span.inicio).is_some() {
            continue;
        }
        let trecho = intervalo(&est, i, o.span);
        match grupos.iter_mut().find(|(k, _)| *k == t) {
            Some((_, v)) => v.push(trecho),
            None => grupos.push((t, vec![trecho])),
        }
    }
    let v = grupos
        .into_iter()
        .filter_map(|(t, r)| {
            Some(
                Json::objeto()
                    .com("to", item(&est, uri.as_deref(), t)?)
                    .com("fromRanges", Json::Lista(r)),
            )
        })
        .collect();
    Ok(Json::Lista(v))
}
