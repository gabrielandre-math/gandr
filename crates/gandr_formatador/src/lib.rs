//! Formatador do Gandr: reescreve um programa no estilo canônico da linguagem.
//!
//! O estilo é o dos exemplos e da suíte de conformidade: indentação de 4
//! espaços, chaves na mesma linha, um espaço em volta dos operadores binários,
//! `nome: tipo`, vírgula seguida de espaço, no máximo uma linha em branco
//! seguida, nada de espaço no fim das linhas e uma quebra de linha no fim do
//! arquivo.
//!
//! O formatador trabalha sobre os tokens do programa, com o texto original de
//! cada um, pergunta à árvore sintática o papel dos tokens ambíguos e lê os
//! comentários e as quebras de linha da árvore concreta (CST). Por isso:
//!
//! - comentários (`//`, `/* */`, de documentação) ficam onde estavam;
//! - textos, inclusive os de várias linhas e as interpolações, saem exatamente
//!   como foram escritos;
//! - a sequência de tokens do resultado é conferida contra a original antes de
//!   devolver: se algum espaço removido fizesse dois tokens colarem, o espaço
//!   volta.
//!
//! ```
//! let saida = gandr_formatador::formatar("se x>1{escreva( x )}").unwrap();
//! assert_eq!(saida, "se x > 1 { escreva(x); }\n");
//! ```

mod disposicao;
mod lacunas;
mod marcas;

use disposicao::{Disposicao, Elem, Linha};
use gandr_diagnosticos::{Diagnostico, Span};
use gandr_sintaxe::token::Tk;
use std::collections::HashSet;

/// Opções do formatador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opcoes {
    /// Largura máxima desejada de uma linha. Um bloco de uma linha que passa
    /// dela é aberto em várias linhas.
    pub largura: usize,
    /// Espaços por nível de indentação.
    pub indentacao: usize,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes {
            largura: 100,
            indentacao: 4,
        }
    }
}

/// Formata um programa com as opções padrão (largura 100, indentação 4).
///
/// Se o programa tiver erro de sintaxe, nada é formatado e os diagnósticos do
/// parser são devolvidos.
pub fn formatar(texto: &str) -> Result<String, Vec<Diagnostico>> {
    formatar_com(texto, &Opcoes::default())
}

/// Formata um programa com as opções dadas.
pub fn formatar_com(texto: &str, opcoes: &Opcoes) -> Result<String, Vec<Diagnostico>> {
    if let Some((diretiva, resto)) = separar_nivel_proprio(texto) {
        // `#nível nome` de um nível próprio da turma (pacote.toml): o
        // analisador só conhece os níveis da linguagem, então a linha sai,
        // o resto é formatado e a linha volta no topo (com a linha em branco
        // que vinha depois dela, como nas outras diretivas).
        let f = formatar_interno(&resto, opcoes)?.texto;
        let depois = &texto[texto.find(&diretiva).map_or(0, |i| i + diretiva.len())..];
        let em_branco = depois
            .split_inclusive('\n')
            .nth(1)
            .is_some_and(|l| l.trim().is_empty());
        let separador = if em_branco && !f.is_empty() {
            "\n\n"
        } else {
            "\n"
        };
        return Ok(format!("{diretiva}{separador}{f}"));
    }
    formatar_interno(texto, opcoes).map(|r| r.texto)
}

/// Se o começo do arquivo tem `#nível nome` com um nome que não é nível da
/// linguagem (um nível próprio da turma), devolve a linha e o texto com a
/// linha trocada por espaços (as posições dos erros não mudam).
fn separar_nivel_proprio(texto: &str) -> Option<(String, String)> {
    let mut pos = 0;
    for linha in texto.split_inclusive('\n') {
        let inicio = pos;
        pos += linha.len();
        let t = linha.trim();
        if t.is_empty() || t.starts_with("//") {
            continue;
        }
        let resto = t.strip_prefix('#')?;
        let mut partes = resto.split_whitespace();
        let palavra = gandr_diagnosticos::sem_acentos(partes.next().unwrap_or("")).to_lowercase();
        if palavra != "nivel" {
            continue;
        }
        let nome = partes.next()?;
        if gandr_sintaxe::ast::Nivel::de_nome(nome).is_some()
            || !nome
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
            || partes.next().is_some_and(|p| !p.starts_with("//"))
        {
            return None;
        }
        let fim = inicio + linha.trim_end_matches(['\n', '\r']).len();
        let mut b = texto.as_bytes().to_vec();
        for x in &mut b[inicio..fim] {
            *x = b' ';
        }
        return Some((t.to_string(), String::from_utf8(b).ok()?));
    }
    None
}

pub(crate) struct Resultado {
    pub texto: String,
    /// `false` se a conferência de tokens falhou e o texto original foi devolvido.
    #[allow(dead_code)]
    pub conferido: bool,
}

pub(crate) fn formatar_interno(
    texto: &str,
    opcoes: &Opcoes,
) -> Result<Resultado, Vec<Diagnostico>> {
    formatar_volta(texto, opcoes, false)
}

fn formatar_volta(
    texto: &str,
    opcoes: &Opcoes,
    segunda: bool,
) -> Result<Resultado, Vec<Diagnostico>> {
    // código de antes do `;` obrigatório sai com o `;` no fim das instruções
    let faltando = gandr_sintaxe::pontos_e_virgulas_faltando(texto);
    let migrado = gandr_sintaxe::por_pontos_e_virgulas(texto, &faltando);
    let texto = migrado.as_str();
    let (analise, cst) = gandr_sintaxe::analisar_com_cst(texto);
    if analise.diagnosticos.iter().any(|d| d.eh_erro()) {
        return Err(no_texto_original(analise.diagnosticos, &faltando));
    }
    let (tokens, diags) = gandr_sintaxe::tokenizar(texto, 0);
    if diags.iter().any(|d| d.eh_erro()) {
        return Err(no_texto_original(diags, &faltando));
    }
    if tokens
        .iter()
        .all(|t| matches!(t.tk, Tk::NovaLinha | Tk::Fim))
        && texto.trim().is_empty()
    {
        return Ok(Resultado {
            texto: String::new(),
            conferido: true,
        });
    }
    let marcas = marcas::marcar(&tokens, &analise.programa);
    let lacunas = lacunas::lacunas(&cst);
    let mut d = Disposicao {
        fonte: texto,
        tokens: &tokens,
        marcas: &marcas,
        lacunas: &lacunas,
        opcoes,
        forcar: HashSet::new(),
    };
    let linhas = d.normalizar_blocos(d.linhas_originais());
    // A cada rodada, se dois tokens colaram, força espaço em volta e tenta de novo.
    for _ in 0..256 {
        let (saida, finais) = d.montar(linhas.clone());
        match divergencia(&d, &saida, &finais, &tokens) {
            None => {
                // uma linha comprida que se abriu em várias pode pedir um `;`
                // que ela não pedia antes (o último campo de um registro): a
                // segunda volta põe, para o resultado já sair pronto
                let completo = gandr_sintaxe::com_pontos_e_virgulas(&saida);
                return if completo == saida || segunda {
                    Ok(Resultado {
                        texto: completo,
                        conferido: true,
                    })
                } else {
                    formatar_volta(&completo, opcoes, true)
                };
            }
            Some(candidatos) => match candidatos.into_iter().find(|i| !d.forcar.contains(i)) {
                Some(i) => {
                    d.forcar.insert(i);
                }
                None => break,
            },
        }
    }
    Ok(Resultado {
        texto: texto.to_string(),
        conferido: false,
    })
}

/// Os erros saem do texto que já recebeu os `;`, mas quem lê a mensagem vê o
/// que escreveu: cada posição desconta os `;` postos antes dela.
fn no_texto_original(mut diags: Vec<Diagnostico>, faltando: &[usize]) -> Vec<Diagnostico> {
    let voltar = |p: u32| {
        let p = p as usize;
        // o `;` de número k foi parar em faltando[k] + k
        let antes = faltando
            .iter()
            .enumerate()
            .take_while(|(k, f)| *f + k < p)
            .count();
        p - antes
    };
    for r in diags.iter_mut().flat_map(|d| &mut d.rotulos) {
        r.span = Span::new(voltar(r.span.inicio), voltar(r.span.fim));
    }
    diags
}

/// Compara os tokens do texto formatado com os que as linhas deveriam produzir.
/// `None`: iguais. `Some(candidatos)`: tokens (da lista original) que podem ter
/// colado num vizinho, do mais provável ao menos; vazio se espaço nenhum resolve.
fn divergencia(
    d: &Disposicao,
    saida: &str,
    linhas: &[Linha],
    originais: &[gandr_sintaxe::token::Token],
) -> Option<Vec<usize>> {
    let mut esperado: Vec<(Tk, Option<usize>)> = Vec::new();
    for l in linhas {
        for e in &l.elems {
            if let Elem::Tok(i) = e {
                if d.generico_com_atribuicao(*i) {
                    esperado.push((Tk::Maior, Some(*i)));
                    esperado.push((Tk::Atribui, Some(*i)));
                } else {
                    esperado.push((originais[*i].tk.clone(), Some(*i)));
                }
            }
        }
        if esperado.last().is_some_and(|(t, _)| *t != Tk::NovaLinha) {
            esperado.push((Tk::NovaLinha, None));
        }
    }
    esperado.push((Tk::Fim, None));
    let (obtidos, diags) = gandr_sintaxe::tokenizar(saida, 0);
    if !diags.is_empty() {
        return Some(Vec::new());
    }
    for (k, (tk, origem)) in esperado.iter().enumerate() {
        match obtidos.get(k) {
            Some(t) if mesmo_token(&t.tk, tk) => {}
            _ => {
                // o primeiro token diferente, ou um dos anteriores, colou num vizinho
                let mut candidatos: Vec<usize> = origem.iter().copied().collect();
                for j in (k.saturating_sub(2)..k).rev() {
                    if let Some(i) = esperado[j].1 {
                        candidatos.push(i);
                    }
                }
                return Some(candidatos);
            }
        }
    }
    if obtidos.len() != esperado.len() {
        return Some(Vec::new());
    }
    None
}

/// Igualdade de tokens que ignora a posição do código das interpolações (ela
/// muda quando o texto muda de lugar, sem mudar o significado).
fn mesmo_token(a: &Tk, b: &Tk) -> bool {
    use gandr_sintaxe::token::ParteTexto;
    match (a, b) {
        (Tk::TextoInterpolado(x), Tk::TextoInterpolado(y)) => {
            x.len() == y.len()
                && x.iter().zip(y).all(|(p, q)| match (p, q) {
                    (ParteTexto::Literal(l1), ParteTexto::Literal(l2)) => l1 == l2,
                    (
                        ParteTexto::Codigo {
                            texto: t1,
                            casas: c1,
                            ..
                        },
                        ParteTexto::Codigo {
                            texto: t2,
                            casas: c2,
                            ..
                        },
                    ) => t1 == t2 && c1 == c2,
                    _ => false,
                })
        }
        _ => a == b,
    }
}

#[cfg(test)]
mod testes;
