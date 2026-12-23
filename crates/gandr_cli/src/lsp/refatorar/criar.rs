//! Criar a partir do uso: uma função, classe, método ou campo que ainda não
//! existe vira declaração com os parâmetros tirados dos argumentos.

use std::collections::HashSet;

use gandr_diagnosticos::Span;
use gandr_semantica::Tipo;
use gandr_sintaxe::ast::*;

use super::super::acoes::Troca;
use super::arvore::visitar;
use super::extrair::nome_para;
use super::*;

/// Corpo de algo criado a partir do uso.
const CORPO: &str = "falhar novo Erro(\"ainda não implementado\")";

/// Erros de nome ou membro desconhecido nas linhas `la..lb` do arquivo aberto.
fn faltas(c: &Ctx, la: usize, lb: usize) -> Vec<(&'static str, Span)> {
    let mut v = Vec::new();
    for d in &c.est.an.diagnosticos {
        let cod = match d.codigo {
            "E2101" => "E2101",
            "E2009" => "E2009",
            _ => continue,
        };
        let Some(s) = d.span_principal() else {
            continue;
        };
        if (s.fim as usize) < la || (s.inicio as usize) > lb {
            continue;
        }
        if c.local(s.inicio).map(|x| x.0) != Some(c.principal) {
            continue;
        }
        v.push((cod, s));
    }
    v
}

pub fn acoes(c: &Ctx, la: usize, lb: usize) -> Vec<Acao> {
    let faltas = faltas(c, la, lb);
    if faltas.is_empty() {
        return Vec::new();
    }
    let tem = |cod: &str, s: Span| {
        faltas
            .iter()
            .any(|(k, f)| *k == cod && f.inicio <= s.inicio && s.fim <= f.fim)
    };
    let mut v = Vec::new();
    visitar(c.arvore, &mut |p| {
        let Some(No::E(e)) = p.last() else { return };
        let pai = p.len().checked_sub(2).and_then(|i| p.get(i));
        match &e.tipo {
            ExprK::Chamada { funcao, args } => match &funcao.tipo {
                ExprK::Nome(n) if tem("E2101", funcao.span) => {
                    v.extend(criar_funcao(c, p, e, n, args));
                }
                ExprK::Membro {
                    objeto,
                    nome,
                    span_nome,
                } if tem("E2009", *span_nome) => {
                    v.extend(criar_metodo(c, p, e, objeto, nome, args));
                }
                _ => {}
            },
            ExprK::Novo {
                classe,
                span_classe,
                args,
                ..
            } if tem("E2101", *span_classe) => {
                v.extend(criar_classe(c, classe, args));
            }
            ExprK::Membro {
                objeto,
                nome,
                span_nome,
            } if tem("E2009", *span_nome) => {
                // A chamada já foi tratada acima: aqui só o uso como valor ou alvo.
                let chamado = matches!(pai, Some(No::E(x))
                    if matches!(&x.tipo, ExprK::Chamada { funcao, .. } if funcao.span == e.span));
                if !chamado {
                    v.extend(criar_campo(c, p, e, objeto, nome));
                }
            }
            _ => {}
        }
    });
    // Corrigem um erro: vêm antes das correções de aviso (variável sem uso etc.).
    for a in &mut v {
        a.preferida = true;
    }
    v
}

// ----- parâmetros ----------------------------------------------------------------------------

/// Parâmetros tirados dos argumentos de uma chamada: nomes sem repetir e o tipo de cada um.
pub(super) fn params_dos_args(c: &Ctx, args: &[Arg]) -> Vec<(String, String)> {
    let mut usados = HashSet::new();
    args.iter()
        .map(|a| {
            let t = tipo_do_argumento(c, &a.valor);
            let base = match (&a.nome, &a.valor.tipo) {
                (Some((n, _)), _) => n.clone(),
                (None, ExprK::Nome(n)) if n != "isto" => n.clone(),
                (None, ExprK::Membro { nome, .. }) => nome.clone(),
                _ => nome_para(&a.valor, c.trecho(a.valor.span), t.as_ref()),
            };
            let mut nome = base.clone();
            let mut i = 2;
            while !usados.insert(nome.clone()) {
                nome = format!("{base}{i}");
                i += 1;
            }
            (nome, tipo_escrito(t.as_ref()))
        })
        .collect()
}

/// Tipo de um argumento; quando a análise parou antes dele (argumento a
/// mais), o de um literal ainda se sabe.
pub(super) fn tipo_do_argumento(c: &Ctx, e: &Expr) -> Option<Tipo> {
    c.tipo_de(e).or(match &e.tipo {
        ExprK::Inteiro(_) => Some(Tipo::Inteiro),
        ExprK::Real(_) => Some(Tipo::Real),
        ExprK::Texto(_) | ExprK::Interpolacao(_) => Some(Tipo::Texto),
        ExprK::Logico(_) => Some(Tipo::Logico),
        ExprK::Caractere(_) => Some(Tipo::Caractere),
        _ => None,
    })
}

fn lista_params(ps: &[(String, String)]) -> String {
    ps.iter()
        .map(|(n, t)| format!("{n}: {t}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Tipo de retorno pelo lugar da chamada: nenhum quando ela é uma instrução sozinha.
fn retorno_pelo_uso(c: &Ctx, p: &[No], e: &Expr) -> Option<String> {
    let qualquer = || Some("qualquer".to_string());
    let Some(pai) = p.len().checked_sub(2).and_then(|i| p.get(i)) else {
        return qualquer();
    };
    match pai {
        No::I(i) => match &i.tipo {
            InstrK::Expr(x) if x.span == e.span => None,
            InstrK::Var {
                anotacao: Some(t), ..
            } => Some(c.trecho(t.span()).to_string()),
            InstrK::Se { .. } | InstrK::Enquanto { .. } => Some("logico".into()),
            _ => qualquer(),
        },
        No::E(x) => match &x.tipo {
            ExprK::Logica(..) | ExprK::Unaria(OpUn::Nao, _) => Some("logico".into()),
            ExprK::Interpolacao(_) => Some("texto".into()),
            ExprK::Binaria(op, a, b) if !matches!(op, OpBin::Coalescencia) => {
                let outro = if a.span == e.span { b } else { a };
                match c.tipo_de(outro) {
                    Some(t @ (Tipo::Inteiro | Tipo::Real | Tipo::Texto)) => Some(t.to_string()),
                    _ => qualquer(),
                }
            }
            ExprK::Comparacao(a, resto) => {
                let outro = if a.span == e.span {
                    resto.first().map(|r| &r.1)
                } else {
                    Some(&**a)
                };
                outro
                    .and_then(|o| c.tipo_de(o))
                    .map(|t| t.to_string())
                    .or_else(qualquer)
            }
            _ => qualquer(),
        },
        _ => qualquer(),
    }
}

// ----- função --------------------------------------------------------------------------------

/// Quebras para separar com uma linha vazia o que entra no fim do arquivo.
fn antes_do_fim(texto: &str) -> &'static str {
    if texto.is_empty() || texto.ends_with("\n\n") {
        ""
    } else if texto.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    }
}

fn criar_funcao(c: &Ctx, p: &[No], e: &Expr, nome: &str, args: &[Arg]) -> Option<Acao> {
    let ps = params_dos_args(c, args);
    let ret = retorno_pelo_uso(c, p, e)
        .map(|t| format!(": {t}"))
        .unwrap_or_default();
    let u = unidade(c.texto);
    let cabeca = format!("função {nome}({}){ret} {{\n", lista_params(&ps));
    // Depois da função do topo que contém o uso; senão, no fim do arquivo.
    let topo = c
        .arvore
        .iter()
        .find(|i| i.span.inicio <= e.span.inicio && e.span.inicio < i.span.fim);
    let (ins, antes) = match topo {
        Some(i) if matches!(i.tipo, InstrK::Funcao(_)) => {
            let fim = fim_da_linha(c.texto, i.span.fim as usize);
            if fim >= c.texto.len() {
                (c.texto.len(), "\n\n")
            } else {
                (fim + 1, "\n")
            }
        }
        _ => (c.texto.len(), antes_do_fim(c.texto)),
    };
    let novo = format!("{antes}{cabeca}{u}{CORPO}{FIM}\n}}\n");
    let desloc = antes.len() + cabeca.len() + u.len();
    Some(
        Acao::nova(
            format!("Criar função `{nome}`"),
            "quickfix",
            c.principal,
            vec![Troca {
                ini: ins,
                fim: ins,
                novo,
            }],
        )
        .com_cursor(0, desloc, CORPO.len()),
    )
}

// ----- classe --------------------------------------------------------------------------------

fn criar_classe(c: &Ctx, nome: &str, args: &[Arg]) -> Option<Acao> {
    let ps = params_dos_args(c, args);
    let u = unidade(c.texto);
    let mut s = format!("classe {nome} {{\n");
    for (n, t) in &ps {
        s.push_str(&format!("{u}{n}: {t}{FIM}\n"));
    }
    if !ps.is_empty() {
        s.push_str(&format!("\n{u}construtor({}) {{\n", lista_params(&ps)));
        for (n, _) in &ps {
            s.push_str(&format!("{u}{u}isto.{n} = {n}{FIM}\n"));
        }
        s.push_str(&format!("{u}}}\n"));
    }
    s.push_str("}\n");
    let antes = antes_do_fim(c.texto);
    let ins = c.texto.len();
    let desloc = antes.len() + "classe ".len();
    Some(
        Acao::nova(
            format!("Criar classe `{nome}`"),
            "quickfix",
            c.principal,
            vec![Troca {
                ini: ins,
                fim: ins,
                novo: format!("{antes}{s}"),
            }],
        )
        .com_cursor(0, desloc, nome.len()),
    )
}

// ----- método e campo ------------------------------------------------------------------------

/// A classe do usuário dona de um receptor: (módulo, declaração, acesso estático).
fn classe_do_receptor<'a>(c: &Ctx<'a>, objeto: &Expr) -> Option<(usize, &'a Classe, bool)> {
    let t = c.analise?.tipos.get(&objeto.id)?;
    let (rc, estatico) = match c.est.an.ctx.resolver(t) {
        Tipo::Objeto(rc) => (rc, false),
        Tipo::Classe(rc) => (rc, true),
        _ => return None,
    };
    let nome = c.est.an.ctx.classes.get(rc.id as usize)?.nome.clone();
    for (m, modulo) in c.est.an.modulos.iter().enumerate() {
        let mut achou = None;
        visitar(&modulo.arvore.instrucoes, &mut |p| {
            if let Some(No::C(cl)) = p.last() {
                if cl.nome.nome == nome
                    && matches!(cl.tipo, TipoClasse::Classe | TipoClasse::Registro)
                {
                    achou = Some(*cl);
                }
            }
        });
        if let Some(cl) = achou {
            return Some((m, cl, estatico));
        }
    }
    None
}

/// Recuo dos membros da classe `cl` no texto do módulo de base `base`.
fn recuo_dos_membros(texto: &str, base: usize, cl: &Classe) -> String {
    let u = unidade(texto);
    cl.membros
        .first()
        .map(|x| recuo(texto, x.span.inicio as usize - base).to_string())
        .unwrap_or_else(|| format!("{}{u}", recuo(texto, cl.span.inicio as usize - base)))
}

fn criar_metodo(
    c: &Ctx,
    p: &[No],
    e: &Expr,
    objeto: &Expr,
    nome: &str,
    args: &[Arg],
) -> Option<Acao> {
    let (m, cl, estatico) = classe_do_receptor(c, objeto)?;
    let texto = c.texto_de(m);
    let base = c.est.an.modulos[m].base as usize;
    let fecha = (cl.span.fim as usize).checked_sub(1 + base)?;
    if !comeca_linha(texto, fecha) {
        return None;
    }
    let ins = inicio_da_linha(texto, fecha);
    let r = recuo_dos_membros(texto, base, cl);
    let ant = texto[inicio_da_linha(texto, ins.saturating_sub(1))..ins].trim();
    let quebra = if ant.is_empty() || ant.ends_with('{') {
        ""
    } else {
        "\n"
    };
    let u = unidade(texto);
    let ps = params_dos_args(c, args);
    let ret = retorno_pelo_uso(c, p, e)
        .map(|t| format!(": {t}"))
        .unwrap_or_default();
    let prefixo = if estatico { "estático " } else { "" };
    let cabeca = format!("{r}{prefixo}{nome}({}){ret} {{\n", lista_params(&ps));
    let novo = format!("{quebra}{cabeca}{r}{u}{CORPO}{FIM}\n{r}}}\n");
    let mut a = Acao::nova(
        format!("Criar método `{nome}` em {}", cl.nome.nome),
        "quickfix",
        m,
        vec![Troca {
            ini: ins,
            fim: ins,
            novo,
        }],
    );
    if m == c.principal {
        a = a.com_cursor(
            0,
            quebra.len() + cabeca.len() + r.len() + u.len(),
            CORPO.len(),
        );
    }
    Some(a)
}

fn criar_campo(c: &Ctx, p: &[No], e: &Expr, objeto: &Expr, nome: &str) -> Option<Acao> {
    let (m, cl, estatico) = classe_do_receptor(c, objeto)?;
    let texto = c.texto_de(m);
    let base = c.est.an.modulos[m].base as usize;
    // O tipo vem do valor, quando o campo é alvo de uma atribuição.
    let pai = p.len().checked_sub(2).and_then(|i| p.get(i));
    let tipo = match pai {
        Some(No::I(i)) => match &i.tipo {
            InstrK::Atribuicao { alvo, valor, .. } if alvo.span == e.span => c.tipo_de(valor),
            _ => None,
        },
        _ => None,
    };
    let tipo = tipo_escrito(tipo.as_ref());
    let r = recuo_dos_membros(texto, base, cl);
    // Depois do último campo; sem campos, logo depois da abertura da classe.
    let ultimo_campo = cl
        .membros
        .iter()
        .rfind(|x| matches!(x.k, MembroK::Campo { .. }));
    let (pos, depois) = match ultimo_campo {
        Some(x) => (
            (fim_da_linha(texto, x.span.fim as usize - base) + 1).min(texto.len()),
            "",
        ),
        None => {
            let ini = cl.span.inicio as usize - base;
            let abre = texto[ini..].find('{')? + ini;
            let pos = (fim_da_linha(texto, abre) + 1).min(texto.len());
            (pos, if cl.membros.is_empty() { "" } else { "\n" })
        }
    };
    let prefixo = if estatico { "estático " } else { "" };
    let mut linha = format!("{r}{prefixo}{nome}: {tipo}{FIM}\n{depois}");
    // a classe inteira numa linha: o campo entra logo depois da `{`
    let fim_da_classe = cl.span.fim as usize - base;
    let mut pos = pos;
    let mut r = r;
    if pos >= fim_da_classe {
        let ini = cl.span.inicio as usize - base;
        pos = texto[ini..].find('{')? + ini + 1;
        r = " ".into();
        linha = format!(" {prefixo}{nome}: {tipo}{FIM}");
    }
    let mut a = Acao::nova(
        format!("Criar campo `{nome}` em {}", cl.nome.nome),
        "quickfix",
        m,
        vec![Troca {
            ini: pos,
            fim: pos,
            novo: linha,
        }],
    );
    if m == c.principal {
        a = a.com_cursor(0, r.len() + prefixo.len() + nome.len() + 2, tipo.len());
    }
    Some(a)
}
