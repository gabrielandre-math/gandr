//! Propriedades do formatador conferidas em todos os programas de `exemplos/` e
//! `conformidade/`:
//!
//! - idempotência: formatar duas vezes dá o mesmo que formatar uma;
//! - significado: o programa formatado tem a mesma árvore sintática (sem contar
//!   posições) e produz a mesma saída;
//! - comentários: todos continuam lá, na mesma ordem;
//! - estabilidade: arquivos já no estilo canônico quase não mudam.

use gandr_formatador::formatar;
use gandr_sintaxe::token::Tk;
use std::path::{Path, PathBuf};

fn coletar(dir: &Path, saida: &mut Vec<PathBuf>) {
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    v.sort();
    for p in v {
        if p.is_dir() {
            coletar(&p, saida);
        } else if p.extension().is_some_and(|e| e == "gandr") {
            saida.push(p);
        }
    }
}

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn arquivos(pasta: &str) -> Vec<PathBuf> {
    let mut v = Vec::new();
    coletar(&raiz().join(pasta), &mut v);
    v
}

fn todos() -> Vec<PathBuf> {
    let mut v = arquivos("exemplos");
    v.extend(arquivos("conformidade"));
    v
}

fn ler(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}

/// Comentários do programa, na ordem, como aparecem no texto.
fn comentarios(texto: &str) -> Vec<String> {
    let (tokens, _) = gandr_sintaxe::tokenizar(texto, 0);
    let mut v = Vec::new();
    let mut fim = 0usize;
    let mut pontos: Vec<usize> = tokens
        .iter()
        .filter(|t| !matches!(t.tk, Tk::NovaLinha | Tk::Fim))
        .flat_map(|t| [t.span.inicio as usize, t.span.fim as usize])
        .collect();
    pontos.push(texto.len());
    for par in pontos.chunks(2) {
        let lacuna = &texto[fim..par[0]];
        let mut resto = lacuna;
        while let Some(p) = resto.find('/') {
            let r = &resto[p..];
            if r.starts_with("//") {
                let f = r.find('\n').unwrap_or(r.len());
                v.push(r[..f].trim_end().to_string());
                resto = &r[f..];
            } else if r.starts_with("/*") {
                let f = r.find("*/").map(|x| x + 2).unwrap_or(r.len());
                let c: Vec<&str> = r[..f].lines().map(|l| l.trim_end()).collect();
                v.push(c.join("\n"));
                resto = &r[f..];
            } else {
                resto = &r[1..];
            }
        }
        if par.len() > 1 {
            fim = par[1];
        }
    }
    v
}

/// A árvore sintática em texto, sem as posições (que mudam com a formatação).
fn arvore_sem_posicoes(texto: &str) -> String {
    let r = gandr_sintaxe::analisar(texto);
    let s = format!("{:?}", r.programa);
    let mut saida = String::with_capacity(s.len());
    let mut resto = s.as_str();
    while let Some(p) = resto.find("Span { inicio: ") {
        saida.push_str(&resto[..p]);
        let depois = &resto[p..];
        let f = depois.find('}').unwrap() + 1;
        resto = &depois[f..];
    }
    saida.push_str(resto);
    // posição do código das interpolações
    let mut limpo = String::new();
    for (k, pedaco) in saida.split("inicio: ").enumerate() {
        if k == 0 {
            limpo.push_str(pedaco);
        } else {
            let digitos = pedaco.chars().take_while(|c| c.is_ascii_digit()).count();
            limpo.push_str(&pedaco[digitos..]);
        }
    }
    limpo
}

#[test]
fn idempotente_em_todos_os_arquivos() {
    let mut formatados = 0;
    let mut com_erro = Vec::new();
    for p in todos() {
        let texto = ler(&p);
        match formatar(&texto) {
            Ok(uma) => {
                let duas = formatar(&uma).expect("a saída do formatador sempre analisa");
                assert_eq!(uma, duas, "{} não é idempotente", p.display());
                formatados += 1;
            }
            Err(_) => com_erro.push(p),
        }
    }
    // os únicos que não formatam são os que têm erro de sintaxe de propósito
    // (e por isso têm o arquivo `.erros` com os diagnósticos esperados)
    for p in &com_erro {
        assert!(
            p.with_extension("erros").exists(),
            "{} não formatou",
            p.display()
        );
    }
    println!(
        "{formatados} formatados, {} com erro de sintaxe",
        com_erro.len()
    );
    assert!(formatados >= 370, "formatados: {formatados}");
}

#[test]
fn mesma_arvore_e_mesmos_comentarios() {
    for p in todos() {
        let texto = ler(&p);
        let Ok(saida) = formatar(&texto) else {
            continue;
        };
        assert_eq!(
            arvore_sem_posicoes(&texto),
            arvore_sem_posicoes(&saida),
            "{}: a árvore mudou",
            p.display()
        );
        assert_eq!(
            comentarios(&texto),
            comentarios(&saida),
            "{}: os comentários mudaram",
            p.display()
        );
    }
}

#[test]
fn programas_formatados_produzem_a_mesma_saida() {
    let mut comparados = 0;
    for p in arquivos("conformidade") {
        let texto = ler(&p);
        let Ok(saida) = formatar(&texto) else {
            continue;
        };
        let entrada = std::fs::read_to_string(p.with_extension("entrada")).unwrap_or_default();
        let passos = texto
            .lines()
            .next()
            .and_then(|l| l.trim().strip_prefix("// passos:"))
            .and_then(|n| n.trim().parse().ok())
            .unwrap_or(200_000_000);
        let nome = p.file_name().unwrap().to_string_lossy().to_string();
        let antes = gandr_cli::rodar(&nome, &texto, &entrada, Some(passos));
        let depois = gandr_cli::rodar(&nome, &saida, &entrada, Some(passos));
        assert_eq!(antes.codigos(), depois.codigos(), "{}", p.display());
        if antes.ok() {
            assert_eq!(antes.saida, depois.saida, "{}", p.display());
            comparados += 1;
        }
    }
    assert!(comparados >= 230, "comparados: {comparados}");
    println!("{comparados} programas com a mesma saída");
}

#[test]
fn arquivos_bem_formatados_quase_nao_mudam() {
    let mut mudaram = Vec::new();
    let mut total = 0;
    for p in todos() {
        let texto = ler(&p);
        let Ok(saida) = formatar(&texto) else {
            continue;
        };
        total += 1;
        if saida != texto {
            mudaram.push(p.strip_prefix(raiz()).unwrap_or(&p).display().to_string());
        }
    }
    println!("{} de {total} arquivos mudam: {mudaram:?}", mudaram.len());
    // hoje mudam 5: dois blocos de uma linha que passam de 100 colunas e um bloco
    // com código na linha da `{` e da `}` (exemplos/poo/banco.gandr e a cópia dele
    // na conformidade, e conformidade/13_interfaces/agregacao.gandr), um arquivo
    // com quebras de linha CRLF (31_felipe_rezende.gandr) e o `q/2/5` sem espaços
    // de conformidade/29_expressoes/regex_literal.gandr, que testa o lexador
    assert!(mudaram.len() <= 5, "{mudaram:?}");
}

/// Cada programa sem os `;` do fim das linhas e com um erro na última: o erro
/// aparece onde está, e não tantas colunas adiante quantos `;` faltavam.
#[test]
fn erro_no_lugar_certo_mesmo_sem_ponto_e_virgula() {
    let mut conferidos = 0;
    for p in todos() {
        let original = ler(&p).replace("\r\n", "\n");
        let sem: String = original
            .lines()
            .map(|l| format!("{}\n", l.strip_suffix(';').unwrap_or(l)))
            .collect();
        if sem == original || formatar(&sem).is_err() {
            continue;
        }
        let quebrado = format!("{sem}escreva(1)😀\n");
        let erros = formatar(&quebrado).unwrap_err();
        let primeiro = erros.iter().find(|d| d.eh_erro()).unwrap();
        assert_eq!(
            primeiro.span_principal().unwrap().inicio as usize,
            quebrado.rfind('😀').unwrap(),
            "{}: {primeiro:#?}",
            p.display()
        );
        conferidos += 1;
    }
    assert!(conferidos >= 300, "conferidos: {conferidos}");
}
