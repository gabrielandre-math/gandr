//! Ajuda dos módulos da biblioteca escritos em Gandr (`estruturas` e
//! `algoritmos`): o módulo, cada classe ou função exportada e cada método,
//! gerada dos comentários `///` e das anotações `@complexidade` do próprio
//! código embutido.

use super::{assinatura_metodo, do_programa, doc_recuado};
use crate::verificador::{verificar, Contexto};
use gandr_diagnosticos::sem_acentos;
use gandr_padrao_gandr::{ModuloEmbutido, MODULOS};
use gandr_sintaxe::ast::Documentacao;
use std::cell::OnceCell;
use std::rc::Rc;

/// Os módulos embutidos verificados juntos, como num programa que importa
/// todos eles.
struct Analise {
    ctx: Contexto,
    docs: Vec<Documentacao>,
    /// (módulo, nomes exportados)
    exportados: Vec<(&'static ModuloEmbutido, Vec<String>)>,
}

thread_local! {
    static ANALISE: OnceCell<Rc<Analise>> = const { OnceCell::new() };
}

fn analisar() -> Rc<Analise> {
    ANALISE.with(|a| {
        a.get_or_init(|| {
            let mut ctx = Contexto::new();
            let mut docs = Vec::new();
            let mut exportados = Vec::new();
            let (mut id, mut base) = (0, 0u32);
            let resolucao: std::collections::HashMap<String, String> = MODULOS
                .iter()
                .map(|m| (m.nome.to_string(), gandr_padrao_gandr::chave(m)))
                .collect();
            for m in MODULOS {
                let chave = gandr_padrao_gandr::chave(m);
                ctx.resolucao = resolucao.clone();
                ctx.novo_modulo(&chave);
                let r = gandr_sintaxe::analisar_modulo(m.codigo, id, base);
                id = r.proximo_id;
                base += m.codigo.len() as u32 + 1;
                let a = verificar(&r.programa, &mut ctx);
                ctx.modulos.insert(chave, a.exportados.clone());
                exportados.push((m, a.exportados.iter().map(|(n, _)| n.clone()).collect()));
                docs.extend(r.programa.documentacao);
            }
            Rc::new(Analise {
                ctx,
                docs,
                exportados,
            })
        })
        .clone()
    })
}

fn igual(a: &str, b: &str) -> bool {
    sem_acentos(a).to_lowercase() == sem_acentos(b).to_lowercase()
}

/// O nome é de um módulo embutido, ou começa com `módulo.`? Evita analisar
/// os módulos para nomes que com certeza não são deles.
fn pode_ser(nome: &str) -> bool {
    let primeiro = nome.split('.').next().unwrap_or(nome);
    MODULOS
        .iter()
        .any(|m| igual(m.nome, primeiro) || m.codigo.contains(primeiro))
}

/// Ajuda de `estruturas`, `estruturas.Pilha`, `Pilha`, `estruturas.Pilha.empilhar`
/// ou `algoritmos.ordenarPorInserção`.
pub fn explicar(nome: &str) -> Option<String> {
    if nome.is_empty() || !pode_ser(nome) {
        return None;
    }
    let partes: Vec<&str> = nome.split('.').collect();
    let a = analisar();
    let modulo = MODULOS.iter().find(|m| igual(m.nome, partes[0]));
    if let (Some(m), 1) = (modulo, partes.len()) {
        return Some(texto_modulo(&a, m));
    }
    let resto = if modulo.is_some() {
        &partes[1..]
    } else {
        &partes[..]
    };
    // o módulo que exporta o primeiro nome
    let (m, exportado) = a.exportados.iter().find_map(|(m, ns)| {
        if modulo.is_some_and(|x| !std::ptr::eq(x, *m)) {
            return None;
        }
        ns.iter()
            .find(|n| igual(n, resto[0]))
            .map(|n| (*m, n.clone()))
    })?;
    match resto {
        [_] => {
            let t = do_programa(&exportado, &a.ctx, &a.docs)?;
            let t = t.replacen(" do programa)", &format!(" do módulo {})", m.nome), 1);
            Some(format!(
                "{t}\n  Use: importar {{ {exportado} }} de {} (a partir de #nível estruturas)\n  Código: gandr fonte {}.{exportado}",
                m.nome, m.nome
            ))
        }
        [_, metodo] => texto_metodo(&a, m, &exportado, metodo),
        _ => None,
    }
}

fn texto_modulo(a: &Analise, m: &ModuloEmbutido) -> String {
    let nomes = a
        .exportados
        .iter()
        .find(|(x, _)| std::ptr::eq(*x, m))
        .map(|(_, n)| n.clone())
        .unwrap_or_default();
    let mut s = format!(
        "{} (módulo da biblioteca escrito em Gandr)\n  {}.\n",
        m.nome,
        primeira_letra_maiuscula(m.resumo)
    );
    // um exemplo representativo: a primeira classe de dados ou a primeira ordenação
    let exemplo = nomes
        .iter()
        .find(|n| n.starts_with(|c: char| c.is_uppercase()) && !n.starts_with("Iterador"))
        .or_else(|| nomes.iter().find(|n| n.starts_with("ordenar")))
        .or(nomes.first())
        .map(String::as_str)
        .unwrap_or("algo");
    s.push_str(&format!(
        "  Use a partir de #nível estruturas: importar {{ {exemplo} }} de {}, ou importar tudo como {} de {}.\n",
        m.nome,
        &m.nome[..3],
        m.nome
    ));
    s.push_str("  Conteúdo:\n");
    for n in &nomes {
        let resumo = resumo_de(a, n).unwrap_or_default();
        if resumo.is_empty() {
            s.push_str(&format!("    {n}\n"));
        } else {
            s.push_str(&format!("    {n}: {resumo}\n"));
        }
    }
    s.push_str(&format!(
        "  Veja um deles com gandr ajuda {}.{exemplo} e o código com gandr fonte {}.{exemplo}.",
        m.nome, m.nome
    ));
    s
}

/// A primeira frase da documentação de uma classe ou função exportada.
fn resumo_de(a: &Analise, nome: &str) -> Option<String> {
    let pos = a
        .ctx
        .classes
        .iter()
        .rev()
        .find(|c| !c.embutida && c.nome == nome)
        .map(|c| c.span.inicio)
        .or_else(|| {
            a.ctx
                .globais
                .iter()
                .rev()
                .find(|g| g.nome == nome)
                .map(|g| g.span.inicio)
        })?;
    let d = gandr_sintaxe::ast::documentacao_em(&a.docs, pos)?;
    let texto = d.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut frase = match texto.find(". ") {
        Some(i) => &texto[..=i],
        None => texto.as_str(),
    };
    // frase longa: fica a parte antes de `: ` ou `; ` (depois do nome)
    if frase.chars().count() > 90 {
        if let Some(i) = frase.find(": ").or_else(|| frase.find("; ")) {
            if i > 12 {
                frase = &frase[..i];
            }
        }
    }
    Some(frase.to_string())
}

fn primeira_letra_maiuscula(s: &str) -> String {
    let mut cs = s.chars();
    match cs.next() {
        Some(c) => c.to_uppercase().chain(cs).collect(),
        None => String::new(),
    }
}

fn texto_metodo(a: &Analise, m: &ModuloEmbutido, classe: &str, metodo: &str) -> Option<String> {
    let info = a
        .ctx
        .classes
        .iter()
        .rev()
        .find(|c| !c.embutida && c.nome == classe)?;
    let met = info
        .metodos
        .iter()
        .chain(info.metodos_estaticos.iter())
        .chain(info.construtor.iter())
        .find(|x| igual(&x.nome, metodo))?;
    let mut s = format!(
        "{}.{} (método de {classe}, do módulo {})\n",
        classe,
        assinatura_metodo(&a.ctx, met),
        m.nome
    );
    if let Some(d) = doc_recuado(&a.docs, met.span.inicio, 2) {
        s.push_str(&d);
        s.push('\n');
    }
    for x in a
        .ctx
        .anotacoes
        .get(&(met.dona, met.nome.clone()))
        .into_iter()
        .flatten()
    {
        s.push_str(&format!("  {x}\n"));
    }
    s.push_str(&format!("  Código: gandr fonte {}.{classe}", m.nome));
    Some(s)
}
