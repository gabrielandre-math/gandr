//! Exemplos da documentação como testes: cada bloco `@exemplo` de um comentário
//! de documentação vira um teste de `gandr testar`.
//!
//! ```text
//! /// Dobra um número.
//! /// @exemplo
//! /// escreva(dobro(4))
//! /// => 8
//! função dobro(n: inteiro): inteiro { retorna n * 2 }
//! ```
//!
//! O código do exemplo roda depois do código do arquivo (assim enxerga as
//! funções e classes dele). As linhas que começam com `=>` dizem o que o
//! exemplo deve escrever; sem elas, o exemplo só precisa rodar sem erro.

use crate::testes::{caminho_visivel, OpcoesTestes, ResultadoArquivo, TesteRodado};
use crate::{compilar_projeto, executar_projeto, ler_do_disco, nova_vm};
use gandr_padrao::testador::{
    comparar_saidas, descrever_diferenca, Comparacao, ResultadoTeste, Situacao,
};
use gandr_vm::Captura;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Marcas que encerram o bloco de um exemplo.
const MARCAS: [&str; 7] = [
    "@parametro",
    "@retorna",
    "@exemplo",
    "@lança",
    "@obsoleto",
    "@veja",
    "@complexidade",
];

/// Um bloco `@exemplo` tirado de um comentário de documentação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exemplo {
    /// O que o comentário documenta (`dobro`), ou `linha N` se não deu para saber.
    pub alvo: String,
    /// Linha (a partir de 1) da declaração documentada.
    pub linha: usize,
    pub codigo: String,
    /// Saída esperada (linhas `=>`), se houver.
    pub esperado: Option<String>,
}

fn eh_marca(l: &str) -> bool {
    MARCAS.iter().any(|m| {
        l.strip_prefix(m)
            .is_some_and(|r| r.is_empty() || r.starts_with(char::is_whitespace))
    })
}

/// Nome do que começa na linha (`função dobro(...)` dá `dobro`).
fn nome_declarado(linha: &str) -> Option<String> {
    let mut palavras = linha.split(|c: char| !(c.is_alphanumeric() || c == '_'));
    let chaves = [
        "funcao",
        "classe",
        "interface",
        "registro",
        "enumeracao",
        "var",
        "const",
    ];
    while let Some(p) = palavras.next() {
        if chaves.contains(&gandr_diagnosticos::sem_acentos(p).as_str()) {
            return palavras.find(|p| !p.is_empty()).map(str::to_string);
        }
    }
    None
}

/// Os exemplos de um texto, na ordem em que aparecem.
pub fn extrair(texto: &str) -> Vec<Exemplo> {
    let r = gandr_sintaxe::analisar(texto);
    let mut exemplos = Vec::new();
    for d in &r.programa.documentacao {
        let inicio = (d.inicio as usize).min(texto.len());
        let linha = texto[..inicio].matches('\n').count() + 1;
        let declaracao = texto[inicio..].lines().next().unwrap_or("");
        let alvo = nome_declarado(declaracao).unwrap_or_else(|| format!("linha {linha}"));
        let linhas: Vec<&str> = d.texto.lines().collect();
        let mut i = 0;
        while i < linhas.len() {
            if !linhas[i].trim_start().starts_with("@exemplo") || !eh_marca(linhas[i].trim()) {
                i += 1;
                continue;
            }
            i += 1;
            let mut codigo: Vec<&str> = Vec::new();
            let mut esperado: Vec<&str> = Vec::new();
            while i < linhas.len() && !eh_marca(linhas[i].trim()) {
                let l = linhas[i];
                let t = l.trim();
                if let Some(resto) = t.strip_prefix("=>") {
                    esperado.push(resto.strip_prefix(' ').unwrap_or(resto));
                } else if !t.starts_with("```") {
                    codigo.push(l);
                }
                i += 1;
            }
            while codigo.last().is_some_and(|l| l.trim().is_empty()) {
                codigo.pop();
            }
            exemplos.push(Exemplo {
                alvo: alvo.clone(),
                linha,
                codigo: codigo.join("\n"),
                esperado: (!esperado.is_empty()).then(|| esperado.join("\n")),
            });
        }
    }
    exemplos
}

/// Roda um texto como se fosse o arquivo `caminho`. Devolve a saída e o erro, se houver.
fn rodar(caminho: &Path, texto: &str, limite: u64) -> (String, Option<(&'static str, String)>) {
    let nome = caminho.to_string_lossy().to_string();
    match compilar_projeto(caminho, &nome, texto, &ler_do_disco) {
        Err((_, diags)) => {
            let d = diags.iter().find(|d| d.eh_erro());
            (
                String::new(),
                d.map(|d| (d.codigo, d.mensagem.clone()))
                    .or(Some(("E0000", String::from("não compilou")))),
            )
        }
        Ok(p) => {
            let captura = Captura::default();
            let saida = captura.saida.clone();
            let mut vm = nova_vm(Box::new(captura));
            vm.limite_passos = Some(limite);
            let erro = match executar_projeto(&mut vm, &p) {
                Err(e) if e.codigo != "E0000" => Some((e.codigo, e.mensagem.clone())),
                _ => None,
            };
            drop(vm);
            let s = saida.borrow().clone();
            (s, erro)
        }
    }
}

/// Os arquivos com exemplos nos alvos: arquivos `.gandr` comuns (não os de
/// teste) cujos comentários de documentação têm `@exemplo`.
pub fn achar_arquivos(alvos: &[String]) -> Vec<PathBuf> {
    fn pasta(p: &Path, saida: &mut Vec<PathBuf>) {
        let Ok(ler) = std::fs::read_dir(p) else {
            return;
        };
        let mut entradas: Vec<PathBuf> = ler.flatten().map(|e| e.path()).collect();
        entradas.sort();
        for e in entradas {
            let nome = e
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            if e.is_dir() {
                if !nome.starts_with('.') && nome != "target" && nome != "node_modules" {
                    pasta(&e, saida);
                }
            } else {
                saida.push(e);
            }
        }
    }
    let mut candidatos = Vec::new();
    if alvos.is_empty() {
        pasta(Path::new("."), &mut candidatos);
    }
    for a in alvos {
        let p = Path::new(a);
        if p.is_dir() {
            pasta(p, &mut candidatos);
        } else {
            candidatos.push(p.to_path_buf());
        }
    }
    candidatos.retain(|p| {
        let nome = p.to_string_lossy();
        nome.ends_with(".gandr")
            && !crate::testes::eh_arquivo_de_teste(p)
            && ler_do_disco(p).is_some_and(|t| t.contains("@exemplo"))
    });
    let mut vistos = std::collections::HashSet::new();
    candidatos.retain(|p| vistos.insert(p.clone()));
    candidatos
}

/// O arquivo usa o módulo `testes` ou marca funções com `@teste`?
pub fn usa_testes(p: &Path) -> bool {
    ler_do_disco(p).is_some_and(|t| t.contains("de testes") || t.contains("@teste"))
}

fn resultado(nome: String) -> ResultadoTeste {
    ResultadoTeste {
        grupos: vec![String::from("exemplos")],
        nome,
        situacao: Situacao::Passou,
        mensagem: None,
        codigo: None,
        trecho: None,
        duracao: Duration::ZERO,
        saida: String::new(),
        local: None,
    }
}

/// Roda os exemplos da documentação de um arquivo.
pub fn testar_arquivo(caminho: &Path, opcoes: &OpcoesTestes) -> ResultadoArquivo {
    let inicio = Instant::now();
    let visivel = caminho_visivel(caminho);
    let Some(texto) = ler_do_disco(caminho) else {
        return ResultadoArquivo {
            arquivo: visivel.clone(),
            testes: Vec::new(),
            erro: Some(format!("não consegui ler o arquivo {visivel}")),
            duracao: inicio.elapsed(),
        };
    };
    let abs = gandr_pacotes::caminho_real(caminho).unwrap_or_else(|_| caminho.to_path_buf());
    let limite = opcoes.passos_por_teste.unwrap_or(10_000_000);
    let exemplos = extrair(&texto);
    // o que o arquivo escreve sozinho, para separar do que o exemplo escreve
    let saida_base = if exemplos.is_empty() {
        String::new()
    } else {
        match rodar(&abs, &texto, limite) {
            (s, None) => s,
            (_, Some((codigo, msg))) => {
                return ResultadoArquivo {
                    arquivo: visivel,
                    testes: Vec::new(),
                    erro: Some(format!(
                        "erro[{codigo}]: {msg} (o arquivo precisa rodar sem erro para os exemplos rodarem)\n"
                    )),
                    duracao: inicio.elapsed(),
                };
            }
        }
    };
    let mut testes = Vec::new();
    let mut contagem = std::collections::HashMap::<String, usize>::new();
    for ex in &exemplos {
        let n = contagem.entry(ex.alvo.clone()).or_default();
        *n += 1;
        let nome = if exemplos.iter().filter(|e| e.alvo == ex.alvo).count() > 1 {
            format!("exemplo {} de {}", n, ex.alvo)
        } else {
            format!("exemplo de {}", ex.alvo)
        };
        let completo = format!("exemplos > {nome}");
        if let Some(f) = &opcoes.filtro {
            if !completo.contains(f.as_str()) {
                continue;
            }
        }
        let comeco = Instant::now();
        let mut r = resultado(nome);
        // O exemplo do comentário é como uma linha do REPL: o `;` é opcional.
        let codigo = gandr_sintaxe::com_pontos_e_virgulas(&ex.codigo);
        let programa = format!("{texto}\n{codigo}\n");
        let (saida, erro) = rodar(&abs, &programa, limite);
        let obtida = saida.strip_prefix(saida_base.as_str()).unwrap_or(&saida);
        if let Some((codigo, msg)) = erro {
            r.situacao = Situacao::Falhou;
            r.codigo = Some(codigo);
            r.mensagem = Some(format!("o exemplo parou com o erro {codigo}: {msg}"));
        } else if let Some(esperado) = &ex.esperado {
            let c = comparar_saidas(obtida, esperado);
            if matches!(c, Comparacao::Diferente { .. }) {
                r.situacao = Situacao::Falhou;
                r.codigo = Some("E3040");
                r.mensagem = Some(format!(
                    "o exemplo não escreveu o que a documentação diz: {}",
                    descrever_diferenca(&c)
                ));
            }
        }
        r.saida = obtida.to_string();
        r.duracao = comeco.elapsed();
        testes.push(TesteRodado {
            resultado: r,
            local: Some((visivel.clone(), ex.linha)),
            declaracao: Some((visivel.clone(), ex.linha)),
        });
    }
    ResultadoArquivo {
        arquivo: visivel,
        testes,
        erro: None,
        duracao: inicio.elapsed(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn extrai_codigo_e_saida() {
        let texto = "/// Dobra.\n/// @exemplo\n/// escreva(dobro(4))\n/// => 8\n/// @retorna o dobro\nfunção dobro(n: inteiro): inteiro { retorna n * 2; }\n";
        let ex = extrair(texto);
        assert_eq!(ex.len(), 1);
        assert_eq!(ex[0].alvo, "dobro");
        assert_eq!(ex[0].linha, 6);
        assert_eq!(ex[0].codigo, "escreva(dobro(4))");
        assert_eq!(ex[0].esperado.as_deref(), Some("8"));
    }

    #[test]
    fn bloco_sem_saida_e_cercas() {
        let texto = "/**\n * Uma classe.\n * @exemplo\n * ```\n * var p = Ponto()\n * ```\n */\nclasse Ponto { }\n";
        let ex = extrair(texto);
        assert_eq!(ex.len(), 1);
        assert_eq!(ex[0].alvo, "Ponto");
        assert_eq!(ex[0].codigo, "var p = Ponto()");
        assert_eq!(ex[0].esperado, None);
    }

    #[test]
    fn marcas_parecidas_nao_encerram() {
        assert!(eh_marca("@exemplo"));
        assert!(eh_marca("@retorna o valor"));
        assert!(!eh_marca("@exemplos"));
    }
}
