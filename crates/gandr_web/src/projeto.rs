//! Projetos de vários arquivos no navegador.
//!
//! O editor guarda os arquivos do aluno num mapa `caminho -> texto` e manda
//! esse mapa para cá em JSON:
//!
//! ```json
//! {"principal": "programa.gandr",
//!  "arquivos": {"programa.gandr": "...", "util/listas.gandr": "..."}}
//! ```
//!
//! O carregador de módulos de `gandr_cli` já recebe a fonte dos arquivos como
//! uma função (`ler: &dyn Fn(&Path) -> Option<String>`), que na linha de
//! comando lê o disco. Aqui essa função consulta o mapa, então
//! `importar { x } de "util/listas.gandr"` funciona entre os arquivos do
//! projeto sem mudar nada fora desta crate.
//!
//! As posições dos diagnósticos de um projeto são contadas no projeto inteiro
//! (cada arquivo começa numa `base`). [`Mapa`] converte essas posições de
//! volta para arquivo, linha e coluna.

use std::collections::BTreeMap;
use std::path::Path;

use gandr_cli::json::Json;
use gandr_cli::Modulo;

use crate::{posicao, NOME_ARQUIVO};

/// Arquivos de um projeto e qual deles é o programa principal.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProjetoWeb {
    pub principal: String,
    pub arquivos: BTreeMap<String, String>,
}

/// Caminho de arquivo do projeto sem `./`, sem barras invertidas e sem `a/../`.
pub fn normalizar_nome(nome: &str) -> String {
    let mut partes: Vec<&str> = Vec::new();
    for p in nome.split(['/', '\\']) {
        match p {
            "" | "." => {}
            ".." => {
                if partes.last().is_some_and(|u| *u != "..") {
                    partes.pop();
                } else {
                    partes.push("..");
                }
            }
            p => partes.push(p),
        }
    }
    partes.join("/")
}

impl ProjetoWeb {
    /// Projeto de um arquivo só (o editor antigo, os testes e o REPL).
    pub fn de_um(codigo: &str) -> ProjetoWeb {
        let mut arquivos = BTreeMap::new();
        arquivos.insert(NOME_ARQUIVO.to_string(), codigo.to_string());
        ProjetoWeb {
            principal: NOME_ARQUIVO.to_string(),
            arquivos,
        }
    }

    /// Lê o JSON do editor. `arquivos` pode ser um objeto `{caminho: texto}`
    /// ou uma lista `[{"nome", "texto"}]`. Sem `principal`, vale o primeiro
    /// arquivo.
    pub fn ler(texto: &str) -> Result<ProjetoWeb, String> {
        let j = Json::ler(texto).map_err(|e| format!("projeto inválido: {e}"))?;
        let mut arquivos = BTreeMap::new();
        let mut primeiro = None;
        match j.obter("arquivos") {
            Some(Json::Objeto(pares)) => {
                for (nome, valor) in pares {
                    let nome = normalizar_nome(nome);
                    let texto = valor.texto().unwrap_or_default().to_string();
                    primeiro.get_or_insert_with(|| nome.clone());
                    arquivos.insert(nome, texto);
                }
            }
            Some(Json::Lista(itens)) => {
                for item in itens {
                    let Some(nome) = item.obter("nome").and_then(Json::texto) else {
                        continue;
                    };
                    let nome = normalizar_nome(nome);
                    let texto = item
                        .obter("texto")
                        .and_then(Json::texto)
                        .unwrap_or_default()
                        .to_string();
                    primeiro.get_or_insert_with(|| nome.clone());
                    arquivos.insert(nome, texto);
                }
            }
            _ => return Err("projeto inválido: falta o campo \"arquivos\"".into()),
        }
        let principal = j
            .obter("principal")
            .and_then(Json::texto)
            .map(normalizar_nome)
            .filter(|p| !p.is_empty())
            .or(primeiro)
            .ok_or("projeto sem arquivos")?;
        if !arquivos.contains_key(&principal) {
            return Err(format!(
                "o arquivo principal {principal} não está no projeto"
            ));
        }
        Ok(ProjetoWeb {
            principal,
            arquivos,
        })
    }

    /// O mesmo projeto com outro arquivo como principal (verificar o arquivo
    /// aberto no editor, rodar um arquivo de testes).
    pub fn com_principal(&self, principal: &str) -> ProjetoWeb {
        ProjetoWeb {
            principal: normalizar_nome(principal),
            arquivos: self.arquivos.clone(),
        }
    }

    /// Texto do arquivo principal.
    pub fn texto_principal(&self) -> &str {
        self.arquivos
            .get(&self.principal)
            .map(String::as_str)
            .unwrap_or_default()
    }

    /// A fonte de arquivos que o carregador de módulos usa.
    pub fn ler_arquivo(&self, caminho: &Path) -> Option<String> {
        self.arquivos
            .get(&normalizar_nome(&caminho.to_string_lossy()))
            .cloned()
    }

    /// Troca o disco pelos arquivos do projeto enquanto o que volta existir:
    /// é neles que `arquivos.ler` e `arquivos.escrever` mexem no editor.
    pub fn abrir_pasta(&self) -> gandr_vm::ambiente::UsandoPasta {
        gandr_vm::ambiente::usar_pasta(self.arquivos.clone())
    }

    /// Arquivos de teste (`*.teste.gandr`), em ordem.
    pub fn arquivos_de_teste(&self) -> Vec<&str> {
        self.arquivos
            .keys()
            .filter(|n| n.ends_with(".teste.gandr"))
            .map(String::as_str)
            .collect()
    }
}

/// Onde começa cada arquivo nas posições do projeto.
pub struct Mapa {
    arquivos: Vec<(String, u32, String)>,
}

impl Mapa {
    /// Um arquivo só, começando na posição 0.
    pub fn unico(nome: &str, texto: &str) -> Mapa {
        Mapa {
            arquivos: vec![(nome.to_string(), 0, texto.to_string())],
        }
    }

    pub fn de_modulos(modulos: &[Modulo]) -> Mapa {
        Mapa {
            arquivos: modulos
                .iter()
                .map(|m| (m.fonte.nome.clone(), m.base, m.fonte.texto.clone()))
                .collect(),
        }
    }

    /// Arquivo, linha (a partir de 1) e coluna em UTF-16 (a partir de 1) de
    /// uma posição do projeto.
    /// O texto de um arquivo do mapa.
    pub fn texto_de(&self, nome: &str) -> Option<&str> {
        self.arquivos
            .iter()
            .find(|a| a.0 == nome)
            .map(|a| a.2.as_str())
    }

    pub fn local(&self, byte: u32) -> (&str, usize, usize) {
        let achado = self
            .arquivos
            .iter()
            .filter(|(_, base, _)| *base <= byte)
            .max_by_key(|(_, base, _)| *base)
            .or(self.arquivos.first());
        match achado {
            Some((nome, base, texto)) => {
                let (l, c) = posicao(texto, byte.saturating_sub(*base));
                (nome.as_str(), l, c)
            }
            None => (NOME_ARQUIVO, 1, 1),
        }
    }

    /// `{"arquivo", "linha", "coluna"}` de uma posição.
    pub fn local_json(&self, byte: u32) -> Json {
        let (a, l, c) = self.local(byte);
        Json::objeto()
            .com("arquivo", a)
            .com("linha", l)
            .com("coluna", c)
    }
}
