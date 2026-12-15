//! A trava `pacote.trava`: as versões escolhidas pela resolução, de onde
//! vieram e a soma SHA-256 do conteúdo de cada pacote. É gerada por
//! `gandr pacote instalar` e deve ir para o controle de versão: com ela, todo
//! mundo da turma usa exatamente os mesmos pacotes.
//!
//! ```toml
//! # pacote.trava: gerado por `gandr pacote instalar`; não edite à mão.
//! versao = 1
//!
//! [[pacote]]
//! nome = "cores"
//! versao = "1.2.0"
//! origem = "registro"
//! soma = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
//! dependencias = ["texto-util"]
//! ```
//!
//! O arquivo é determinístico: pacotes em ordem de nome, dependências em
//! ordem, sem datas. Dependências de caminho não têm soma (a pasta muda
//! enquanto se trabalha nela); as do Git guardam o commit.

use crate::manifesto::texto_toml;
use crate::toml::{self, Toml};
use crate::versao::Versao;

pub const NOME_ARQUIVO: &str = "pacote.trava";

/// De onde veio um pacote travado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrigemTravada {
    Registro,
    Caminho(String),
    Git { url: String, commit: String },
}

/// Um pacote da trava.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Travado {
    pub nome: String,
    pub versao: Versao,
    pub origem: OrigemTravada,
    pub soma: Option<String>,
    pub dependencias: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Trava {
    pub pacotes: Vec<Travado>,
}

impl Trava {
    pub fn obter(&self, nome: &str) -> Option<&Travado> {
        self.pacotes.iter().find(|p| p.nome == nome)
    }

    /// O texto do arquivo (determinístico).
    pub fn para_texto(&self) -> String {
        let mut pacotes = self.pacotes.clone();
        pacotes.sort_by(|a, b| a.nome.cmp(&b.nome));
        let mut s = String::from(
            "# pacote.trava: gerado por `gandr pacote instalar`; não edite à mão.\nversao = 1\n",
        );
        for p in &pacotes {
            s.push_str("\n[[pacote]]\n");
            s.push_str(&format!("nome = {}\n", texto_toml(&p.nome)));
            s.push_str(&format!("versao = \"{}\"\n", p.versao));
            match &p.origem {
                OrigemTravada::Registro => s.push_str("origem = \"registro\"\n"),
                OrigemTravada::Caminho(c) => {
                    s.push_str("origem = \"caminho\"\n");
                    s.push_str(&format!("caminho = {}\n", texto_toml(c)));
                }
                OrigemTravada::Git { url, commit } => {
                    s.push_str("origem = \"git\"\n");
                    s.push_str(&format!("git = {}\n", texto_toml(url)));
                    s.push_str(&format!("commit = {}\n", texto_toml(commit)));
                }
            }
            if let Some(soma) = &p.soma {
                s.push_str(&format!("soma = \"{soma}\"\n"));
            }
            let mut deps = p.dependencias.clone();
            deps.sort();
            deps.dedup();
            let lista: Vec<String> = deps.iter().map(|d| texto_toml(d)).collect();
            s.push_str(&format!("dependencias = [{}]\n", lista.join(", ")));
        }
        s
    }

    pub fn de_texto(texto: &str) -> Result<Trava, String> {
        let raiz = toml::ler(&texto.replace("\r\n", "\n")).map_err(|e| e.to_string())?;
        if let Some(v) = raiz.obter("versao") {
            if v.inteiro() != Some(1) {
                return Err(
                    "esta trava foi gerada por um Gandr mais novo; atualize o gandr".into(),
                );
            }
        }
        let mut t = Trava::default();
        let lista = match raiz.obter("pacote") {
            None => return Ok(t),
            Some(Toml::Lista(l)) => l,
            Some(_) => return Err("`pacote` precisa ser um vetor de tabelas [[pacote]]".into()),
        };
        for (i, p) in lista.iter().enumerate() {
            let ctx = |m: &str| format!("no pacote {} da trava: {m}", i + 1);
            let texto = |k: &str| p.obter(k).and_then(Toml::texto).map(str::to_string);
            let nome = texto("nome").ok_or_else(|| ctx("falta `nome`"))?;
            let versao = Versao::ler(&texto("versao").ok_or_else(|| ctx("falta `versao`"))?)
                .map_err(|e| ctx(&e))?;
            let origem = match texto("origem").as_deref() {
                Some("registro") | None => OrigemTravada::Registro,
                Some("caminho") => {
                    OrigemTravada::Caminho(texto("caminho").ok_or_else(|| ctx("falta `caminho`"))?)
                }
                Some("git") => OrigemTravada::Git {
                    url: texto("git").ok_or_else(|| ctx("falta `git`"))?,
                    commit: texto("commit").ok_or_else(|| ctx("falta `commit`"))?,
                },
                Some(o) => return Err(ctx(&format!("origem desconhecida `{o}`"))),
            };
            let dependencias = p
                .obter("dependencias")
                .and_then(Toml::lista)
                .map(|l| {
                    l.iter()
                        .filter_map(Toml::texto)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            t.pacotes.push(Travado {
                nome,
                versao,
                origem,
                soma: texto("soma"),
                dependencias,
            });
        }
        Ok(t)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta_deterministica() {
        let t = Trava {
            pacotes: vec![
                Travado {
                    nome: "texto-util".into(),
                    versao: Versao::ler("1.1.0").unwrap(),
                    origem: OrigemTravada::Registro,
                    soma: Some("ab".repeat(32)),
                    dependencias: vec![],
                },
                Travado {
                    nome: "cores".into(),
                    versao: Versao::ler("2.0.0").unwrap(),
                    origem: OrigemTravada::Git {
                        url: "https://github.com/ana/cores".into(),
                        commit: "0123456789abcdef0123456789abcdef01234567".into(),
                    },
                    soma: Some("cd".repeat(32)),
                    dependencias: vec!["texto-util".into(), "geo".into()],
                },
                Travado {
                    nome: "geo".into(),
                    versao: Versao::ler("0.1.0").unwrap(),
                    origem: OrigemTravada::Caminho("../geo".into()),
                    soma: None,
                    dependencias: vec![],
                },
            ],
        };
        let texto = t.para_texto();
        assert!(texto.find("\"cores\"").unwrap() < texto.find("\"geo\"").unwrap());
        assert!(texto.contains("dependencias = [\"geo\", \"texto-util\"]"));
        let lida = Trava::de_texto(&texto).unwrap();
        assert_eq!(lida.para_texto(), texto);
        assert_eq!(lida.obter("geo").unwrap().origem, t.pacotes[2].origem);
        assert!(Trava::de_texto("versao = 2").is_err());
        assert!(Trava::de_texto("[[pacote]]\nversao = \"1.0.0\"").is_err());
        assert_eq!(Trava::de_texto("").unwrap(), Trava::default());
    }
}
