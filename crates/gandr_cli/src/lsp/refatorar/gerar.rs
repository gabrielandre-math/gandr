//! Gerar construtor, `paraTexto()`, igualdade e dispersão numa classe, e
//! completar os casos que faltam num `escolha`.

use gandr_diagnosticos::Span;
use gandr_semantica::Tipo;
use gandr_sintaxe::ast::*;

use super::super::acoes::Troca;
use super::super::indice::classe_por_nome;
use super::arvore::visitar;
use super::*;

/// Módulo grande primo para a dispersão (cabe folgado num inteiro de 64 bits).
const PRIMO: &str = "1000000007";

/// A classe mais funda que contém `a`.
fn classe_em<'a>(c: &Ctx<'a>, a: usize) -> Option<&'a Classe> {
    let mut r = None;
    visitar(c.arvore, &mut |p| {
        if let Some(No::C(cl)) = p.last() {
            if cl.span.inicio as usize <= a && a < cl.span.fim as usize {
                r = Some(*cl);
            }
        }
    });
    r
}

/// Campo de instância escrito na classe: (nome, tipo escrito, tem valor, constante).
struct Campo {
    nome: String,
    tipo: String,
    tipo_sem: Option<Tipo>,
    tem_valor: bool,
}

fn campos(c: &Ctx, cl: &Classe) -> Vec<Campo> {
    let info =
        classe_por_nome(&c.est.an.ctx, &cl.nome.nome).map(|i| &c.est.an.ctx.classes[i as usize]);
    cl.membros
        .iter()
        .filter(|m| !m.estatico)
        .filter_map(|m| match &m.k {
            MembroK::Campo {
                decl,
                tipo,
                valor,
                constante,
            } if !*constante => {
                let t = info
                    .and_then(|i| i.campos.iter().find(|f| f.nome == decl.nome))
                    .map(|f| c.est.an.ctx.resolver(&f.tipo));
                let escrito = match tipo {
                    Some(t) => c.trecho(t.span()).to_string(),
                    None => tipo_escrito(t.as_ref()),
                };
                Some(Campo {
                    nome: decl.nome.clone(),
                    tipo: escrito,
                    tipo_sem: t,
                    tem_valor: valor.is_some(),
                })
            }
            _ => None,
        })
        .collect()
}

/// Onde pôr um membro novo: na linha vazia do cursor dentro da classe (fora dos
/// membros) ou antes do `}` que fecha a classe. Devolve (posição, recuo, quebra antes).
fn lugar_do_membro(c: &Ctx, cl: &Classe, a: usize) -> (usize, usize, String) {
    let u = unidade(c.texto);
    let r_classe = recuo(c.texto, cl.span.inicio as usize).to_string();
    let r = cl
        .membros
        .first()
        .map(|m| recuo(c.texto, m.span.inicio as usize).to_string())
        .unwrap_or(format!("{r_classe}{u}"));
    let la = inicio_da_linha(c.texto, a);
    let lb = fim_da_linha(c.texto, a);
    let vazia = c.texto[la..lb].trim().is_empty();
    let fora = !cl
        .membros
        .iter()
        .any(|m| (m.span.inicio as usize) <= a && a <= m.span.fim as usize);
    if vazia && fora && la > cl.span.inicio as usize && lb < cl.span.fim as usize {
        return (la, (lb + 1).min(c.texto.len()), r);
    }
    let fecha = (cl.span.fim as usize).saturating_sub(1);
    let i = inicio_da_linha(c.texto, fecha);
    (i, i, r)
}

/// Texto de um membro novo com recuo `r`, terminado em quebra de linha (e
/// separado por linha vazia do que vem antes, se for o caso).
fn membro(c: &Ctx, ins: usize, r: &str, linhas: &[String]) -> String {
    let mut s = String::new();
    // Linha vazia antes, se a anterior não for vazia nem a abertura da classe.
    if ins > 0 {
        let ant_ini = inicio_da_linha(c.texto, ins - 1);
        let ant = c.texto[ant_ini..ins].trim();
        if !ant.is_empty() && !ant.ends_with('{') {
            s.push('\n');
        }
    }
    for l in linhas {
        if l.is_empty() {
            s.push('\n');
        } else {
            s.push_str(r);
            s.push_str(l);
            s.push('\n');
        }
    }
    s
}

fn dentro_do_corpo(f: &Funcao, a: usize) -> bool {
    let s = match &f.corpo {
        CorpoFuncao::Bloco(b) => b.span,
        CorpoFuncao::Expr(e) => e.span,
    };
    s.inicio as usize <= a && a < s.fim as usize
}

fn tem_metodo(cl: &Classe, nome: &str) -> bool {
    cl.membros.iter().any(|m| match &m.k {
        MembroK::Metodo { funcao, .. } => funcao.nome.as_ref().is_some_and(|d| d.nome == nome),
        _ => false,
    })
}

fn tem_construtor(cl: &Classe) -> bool {
    cl.membros.iter().any(|m| {
        matches!(
            &m.k,
            MembroK::Metodo {
                tipo: TipoMetodo::Construtor,
                ..
            }
        )
    })
}

fn tem_igualdade(c: &Ctx, cl: &Classe) -> bool {
    cl.membros.iter().any(|m| {
        matches!(
            &m.k,
            MembroK::Metodo {
                tipo: TipoMetodo::Operador,
                ..
            }
        ) && c.trecho(m.span).replace(' ', "").contains("operador==")
    })
}

/// O pai declara (ou herda) o método `nome`?
fn pai_tem(c: &Ctx, cl: &Classe, nome: &str) -> bool {
    let Some(i) = classe_por_nome(&c.est.an.ctx, &cl.nome.nome) else {
        return false;
    };
    let Some(pai) = &c.est.an.ctx.classes[i as usize].pai else {
        return false;
    };
    c.est.an.ctx.classes[pai.id as usize]
        .metodos
        .iter()
        .any(|m| m.nome == nome)
}

pub fn acoes(c: &Ctx, a: usize) -> Vec<Acao> {
    let Some(cl) = classe_em(c, a) else {
        return Vec::new();
    };
    if !matches!(cl.tipo, TipoClasse::Classe) {
        return Vec::new();
    }
    // Não dentro do corpo de um método.
    let em_metodo = cl
        .membros
        .iter()
        .any(|m| matches!(&m.k, MembroK::Metodo { funcao, .. } if dentro_do_corpo(funcao, a)));
    if em_metodo {
        return Vec::new();
    }
    let (ins, fim, r) = lugar_do_membro(c, cl, a);
    let u = unidade(c.texto);
    let fs = campos(c, cl);
    let nome = &cl.nome.nome;
    let mut v = Vec::new();

    if !tem_construtor(cl) {
        let sem_valor: Vec<&Campo> = fs.iter().filter(|f| !f.tem_valor).collect();
        let escolhidos: Vec<&Campo> = if sem_valor.is_empty() {
            fs.iter().collect()
        } else {
            sem_valor
        };
        // Parâmetros do construtor da mãe.
        let mut pais: Vec<(String, String)> = Vec::new();
        if let Some(i) = classe_por_nome(&c.est.an.ctx, nome) {
            if let Some(pai) = &c.est.an.ctx.classes[i as usize].pai {
                if let Some(k) = &c.est.an.ctx.classes[pai.id as usize].construtor {
                    for p in &k.sig.params {
                        pais.push((
                            p.nome.clone(),
                            tipo_escrito(Some(&c.est.an.ctx.resolver(&p.tipo))),
                        ));
                    }
                }
            }
        }
        if !escolhidos.is_empty() || !pais.is_empty() {
            let params: Vec<String> = pais
                .iter()
                .map(|(n, t)| format!("{n}: {t}"))
                .chain(
                    escolhidos
                        .iter()
                        .filter(|f| !pais.iter().any(|p| p.0 == f.nome))
                        .map(|f| format!("{}: {}", f.nome, f.tipo)),
                )
                .collect();
            let mut linhas = vec![format!("construtor({}) {{", params.join(", "))];
            if !pais.is_empty() {
                let args: Vec<&str> = pais.iter().map(|p| p.0.as_str()).collect();
                linhas.push(format!("{u}super.construtor({}){FIM}", args.join(", ")));
            }
            for f in escolhidos
                .iter()
                .filter(|f| !pais.iter().any(|p| p.0 == f.nome))
            {
                linhas.push(format!("{u}isto.{0} = {0}{FIM}", f.nome));
            }
            linhas.push("}".into());
            v.push(Acao::nova(
                "Gerar construtor",
                "source.generate",
                c.principal,
                vec![Troca {
                    ini: ins,
                    fim,
                    novo: membro(c, ins, &r, &linhas),
                }],
            ));
        }
    }

    if !tem_metodo(cl, "paraTexto") {
        let partes: Vec<String> = fs
            .iter()
            .map(|f| format!("{0}: ${{isto.{0}}}", f.nome))
            .collect();
        let mut linhas = Vec::new();
        if pai_tem(c, cl, "paraTexto") {
            linhas.push("@sobrescreve".to_string());
        }
        linhas.push("paraTexto(): texto {".into());
        linhas.push(format!("{u}retorna \"{nome}({})\"{FIM}", partes.join(", ")));
        linhas.push("}".into());
        v.push(Acao::nova(
            "Gerar paraTexto()",
            "source.generate",
            c.principal,
            vec![Troca {
                ini: ins,
                fim,
                novo: membro(c, ins, &r, &linhas),
            }],
        ));
    }

    if !tem_igualdade(c, cl) && !tem_metodo(cl, "dispersao") && !fs.is_empty() {
        let mut linhas = Vec::new();
        let cmp: Vec<String> = fs
            .iter()
            .map(|f| format!("isto.{0} == outro.{0}", f.nome))
            .collect();
        linhas.push(format!("operador ==(outro: {nome}): lógico {{"));
        linhas.push(format!("{u}retorna {}{FIM}", cmp.join(" e ")));
        linhas.push("}".into());
        linhas.push(String::new());
        if pai_tem(c, cl, "dispersao") {
            linhas.push("@sobrescreve".to_string());
        }
        linhas.push("dispersão(): inteiro {".into());
        linhas.push(format!("{u}var h = 17{FIM}"));
        for f in &fs {
            linhas.push(format!("{u}h = (h * 31 + {}) % {PRIMO}{FIM}", termo(f)));
        }
        linhas.push(format!("{u}retorna h{FIM}"));
        linhas.push("}".into());
        v.push(Acao::nova(
            "Gerar igualdade e dispersão",
            "source.generate",
            c.principal,
            vec![Troca {
                ini: ins,
                fim,
                novo: membro(c, ins, &r, &linhas),
            }],
        ));
    }
    v
}

/// Parte da dispersão de um campo (um inteiro não negativo).
fn termo(f: &Campo) -> String {
    let x = format!("isto.{}", f.nome);
    let bytes = |e: &str| format!("{e}.bytes().reduzir((a, b) => (a * 31 + b) % {PRIMO}, 0)");
    match &f.tipo_sem {
        Some(Tipo::Inteiro) => format!("({x} % {PRIMO} + {PRIMO}) % {PRIMO}"),
        Some(Tipo::Logico) => format!("(se {x} {{ 1 }} senão {{ 0 }})"),
        Some(Tipo::Texto) => bytes(&x),
        _ => bytes(&format!("texto({x})")),
    }
}

// ----- casos do escolha -----------------------------------------------------------------------

pub fn casos_do_escolha(c: &Ctx, la: usize, lb: usize) -> Vec<Acao> {
    let mut v = Vec::new();
    for d in &c.est.an.diagnosticos {
        if d.codigo != "W0105" {
            continue;
        }
        let Some(s) = d.span_principal() else {
            continue;
        };
        if (s.fim as usize) < la
            || (s.inicio as usize) > lb
            || c.local(s.inicio).map(|x| x.0) != Some(c.principal)
        {
            continue;
        }
        if let Some(a) = completar_escolha(c, s) {
            v.push(a);
        }
    }
    v
}

fn completar_escolha(c: &Ctx, s: Span) -> Option<Acao> {
    let mut achou = None;
    visitar(c.arvore, &mut |p| {
        if let Some(No::I(i)) = p.last() {
            if let InstrK::Escolha { .. } = i.tipo {
                if i.span.inicio <= s.inicio && s.fim <= i.span.fim {
                    achou = Some(*i);
                }
            }
        }
    });
    let i = achou?;
    let InstrK::Escolha { valor, casos, .. } = &i.tipo else {
        return None;
    };
    let t = c.tipo_de(valor).or_else(|| {
        c.analise
            .and_then(|a| a.tipos.get(&valor.id))
            .map(|t| c.est.an.ctx.resolver(t))
    })?;
    let Tipo::Objeto(rc) = t else {
        return None;
    };
    let info = &c.est.an.ctx.classes[rc.id as usize];
    let mut feitos = std::collections::HashSet::new();
    let mut qualificador = info.nome.clone();
    for caso in casos {
        for p in &caso.padroes {
            if let PadraoCaso::Variante {
                qualificador: q,
                nome,
                ..
            } = p
            {
                feitos.insert(nome.clone());
                if let Some(q) = q {
                    qualificador = q.clone();
                }
            }
        }
    }
    let faltam: Vec<_> = info
        .variantes
        .iter()
        .filter(|x| !feitos.contains(&x.nome))
        .collect();
    if faltam.is_empty() {
        return None;
    }
    let u = unidade(c.texto);
    let r = casos
        .first()
        .map(|k| recuo(c.texto, k.span.inicio as usize).to_string())
        .unwrap_or_else(|| format!("{}{u}", recuo(c.texto, i.span.inicio as usize)));
    let fecha = (i.span.fim as usize).saturating_sub(1);
    let ins = inicio_da_linha(c.texto, fecha);
    if !comeca_linha(c.texto, fecha) {
        return None;
    }
    let mut novo = String::new();
    for x in &faltam {
        let lig = if x.campos.is_empty() {
            String::new()
        } else {
            format!(
                "({})",
                x.campos
                    .iter()
                    .map(|(n, _)| n.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        novo.push_str(&format!("{r}caso {qualificador}.{}{lig}:\n", x.nome));
    }
    let titulo = if faltam.len() == 1 {
        format!("Adicionar o caso {}", faltam[0].nome)
    } else {
        format!("Adicionar os {} casos que faltam", faltam.len())
    };
    let mut a = Acao::nova(
        titulo,
        "quickfix",
        c.principal,
        vec![Troca {
            ini: ins,
            fim: ins,
            novo,
        }],
    );
    a.preferida = true;
    Some(a)
}
