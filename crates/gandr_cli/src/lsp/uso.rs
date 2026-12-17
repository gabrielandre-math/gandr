//! Usos de uma declaração no projeto inteiro: no arquivo aberto, nos módulos
//! que ele importa e nos arquivos da pasta que importam o módulo dela (direta
//! ou indiretamente). É o que deixa "encontrar usos" e "renomear" cobrirem
//! todos os arquivos.
//!
//! Uma declaração é achada em outra análise pela chave do módulo (o caminho)
//! e pela distância do nome ao começo do módulo, que não muda de uma análise
//! para outra. Só são analisados os arquivos em que o nome aparece como
//! palavra; as análises ficam guardadas enquanto nenhum texto envolvido mudar.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use super::indice::{Alvo, Especie};
use super::texto::{uri_do_caminho, Linhas};
use super::{Documento, Estado, Servidor};
use crate::json::Json;

/// Uma ocorrência achada, já com o arquivo e o trecho no arquivo.
pub struct Uso {
    pub uri: String,
    /// Caminho do arquivo (chave do módulo).
    pub chave: String,
    pub eh_decl: bool,
    pub range: Json,
}

/// A declaração pode ser usada fora do próprio módulo?
fn visivel_fora(est: &Estado, d: u32) -> bool {
    let Some(info) = est.indice.decls.get(&d) else {
        return false;
    };
    if info.especie == Especie::Parametro {
        return false;
    }
    if info.classe.is_some() {
        return true;
    }
    let m = &est.an.modulos[info.modulo];
    let fim_do_modulo = m.base as usize + m.fonte.texto.len();
    info.escopo.inicio <= m.base + 1 && info.escopo.fim as usize + 1 >= fim_do_modulo
}

/// O texto tem o nome como palavra inteira?
pub(super) fn tem_palavra(texto: &str, nome: &str) -> bool {
    if nome.is_empty() {
        return false;
    }
    let letra = |c: char| c.is_alphanumeric() || c == '_';
    let mut i = 0;
    while let Some(k) = texto[i..].find(nome) {
        let a = i + k;
        let b = a + nome.len();
        let antes = texto[..a].chars().next_back().is_some_and(letra);
        let depois = texto[b..].chars().next().is_some_and(letra);
        if !antes && !depois {
            return true;
        }
        i = a + nome.len().max(1);
        while !texto.is_char_boundary(i) {
            i += 1;
        }
    }
    false
}

/// Guarda os usos de `alvo` numa análise, sem repetir trechos já vistos.
fn juntar(
    est: &Estado,
    alvo: &Alvo,
    uri_principal: Option<&str>,
    vistos: &mut HashSet<(String, usize)>,
    saida: &mut Vec<Uso>,
) {
    for o in est.indice.do_alvo(alvo) {
        let Some(i) = est.an.indice_do_modulo(o.span.inicio) else {
            continue;
        };
        let m = &est.an.modulos[i];
        if super::super::eh_modulo_embutido(m) {
            continue;
        }
        let ini = o.span.inicio.saturating_sub(m.base) as usize;
        let fim = o.span.fim.saturating_sub(m.base) as usize;
        if !vistos.insert((m.chave.clone(), ini)) {
            continue;
        }
        let uri = match uri_principal {
            Some(u) if i == est.an.principal() => u.to_string(),
            _ => uri_do_caminho(&est.an.caminho(i)),
        };
        let texto = &m.fonte.texto;
        saida.push(Uso {
            uri,
            chave: m.chave.clone(),
            eh_decl: o.eh_decl,
            range: Linhas::new(texto).json_intervalo(texto, ini, fim),
        });
    }
}

/// Todos os usos de `alvo` (a declaração e as referências) no projeto.
pub fn usos_no_projeto(s: &Servidor, doc: &Documento, est: &Estado, alvo: &Alvo) -> Vec<Uso> {
    let mut vistos = HashSet::new();
    let mut v = Vec::new();
    juntar(est, alvo, Some(&doc.uri), &mut vistos, &mut v);
    if let Alvo::Decl(d) = *alvo {
        for (outro, alvo2) in outras_analises(s, est, d) {
            juntar(&outro, &alvo2, None, &mut vistos, &mut v);
        }
    }
    v
}

/// Análises de outros arquivos da pasta que enxergam a declaração `d` de
/// `est`, cada uma com o alvo da mesma declaração nas posições dela.
pub fn outras_analises(s: &Servidor, est: &Estado, d: u32) -> Vec<(Rc<Estado>, Alvo)> {
    let mut v = Vec::new();
    if !visivel_fora(est, d) {
        return v;
    }
    let Some(i) = est.an.indice_do_modulo(d) else {
        return v;
    };
    let alvo_m = &est.an.modulos[i];
    let chave = alvo_m.chave.clone();
    let distancia = d - alvo_m.base;
    let nome = est
        .indice
        .decls
        .get(&d)
        .map(|x| x.nome.clone())
        .unwrap_or_default();
    let ja: HashSet<PathBuf> = est
        .an
        .modulos
        .iter()
        .map(|m| PathBuf::from(&m.chave))
        .collect();
    for (caminho, texto) in super::acoes::textos_da_pasta(s) {
        if ja.contains(&caminho) || !tem_palavra(&texto, &nome) {
            continue;
        }
        let outro = s.analise_do_arquivo(&caminho, &texto);
        let Some(m) = outro.an.modulos.iter().find(|m| m.chave == chave) else {
            continue;
        };
        let alvo2 = Alvo::Decl(m.base + distancia);
        v.push((outro, alvo2));
    }
    v
}

/// Arquivos (além do aberto) em que a declaração é usada.
pub fn outros_arquivos(s: &Servidor, doc: &Documento, est: &Estado, decl: u32) -> Vec<String> {
    let principal = est.an.modulos[est.an.principal()].chave.clone();
    let mut v: Vec<String> = usos_no_projeto(s, doc, est, &Alvo::Decl(decl))
        .into_iter()
        .filter(|u| !u.eh_decl && u.chave != principal)
        .map(|u| {
            Path::new(&u.chave)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or(u.chave)
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Uma análise guardada ainda vale se nenhum dos textos dela mudou.
pub(super) fn ainda_vale(est: &Estado, ler: &dyn Fn(&Path) -> Option<String>) -> bool {
    est.an.modulos.iter().all(|m| {
        super::super::eh_modulo_embutido(m)
            || ler(Path::new(&m.chave)).is_none_or(|t| t == m.fonte.texto)
    })
}

pub(super) type Guardadas = std::cell::RefCell<std::collections::HashMap<PathBuf, Rc<Estado>>>;
