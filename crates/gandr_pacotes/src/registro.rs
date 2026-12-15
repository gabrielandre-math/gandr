//! O registro de pacotes: um índice com um arquivo por pacote, numa pasta
//! ou num repositório Git.
//!
//! ```text
//! registro/
//!   registro.toml                       nome e descrição do registro (opcional)
//!   indice/cores.toml                   as versões publicadas de `cores`
//!   arquivos/cores/cores-1.2.0.tar.gz   o arquivo de cada versão
//! ```
//!
//! Cada arquivo do índice lista as versões, uma tabela `[[versao]]` por
//! versão publicada, na ordem em que foram publicadas:
//!
//! ```toml
//! nome = "cores"
//!
//! [[versao]]
//! versao = "1.2.0"
//! soma = "9f86d0..."                  # SHA-256 do conteúdo (veja `arquivo`)
//! descricao = "Cores e estilos para o terminal"
//! dependencias = { texto-util = "^1.0" }
//! arquivo = "arquivos/cores/cores-1.2.0.tar.gz"
//! ```
//!
//! `arquivo` também pode apontar para uma pasta com os arquivos do pacote
//! (útil para montar um registro à mão). No lugar de `arquivo`, uma versão pode apontar para uma etiqueta de um
//! repositório Git (`git = "https://github.com/ana/cores"` e
//! `etiqueta = "v1.2.0"`): a soma confere o conteúdo baixado. `retirada = true`
//! tira a versão das escolhas novas sem quebrar travas que já a usam.
//!
//! Versões publicadas não mudam: publicar de novo a mesma versão é recusado.

use std::path::{Path, PathBuf};

use crate::arquivo::{self, Arquivos};
use crate::git::Git;
use crate::manifesto::{texto_toml, validar_nome, RefGit};
use crate::toml::{self, Toml};
use crate::versao::{Requisito, Versao};

/// Endereço do registro padrão: um repositório GitHub de índice, no formato
/// acima, que o projeto Gandr mantém (as versões chegam por pedidos de
/// junção, os PRs). Pode ser trocado pela variável `GANDR_REGISTRO` ou pela
/// chave `registro` de `~/.gandr/config.toml`.
pub const REGISTRO_PADRAO: &str = "https://github.com/gabrielandre-math/gandr-registro";

/// De onde vem o arquivo de uma versão publicada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FonteVersao {
    /// Caminho relativo à raiz do registro.
    Arquivo(String),
    /// Uma etiqueta de um repositório Git.
    Git { url: String, etiqueta: String },
}

/// Uma versão de um pacote no índice.
#[derive(Debug, Clone, PartialEq)]
pub struct VersaoIndice {
    pub versao: Versao,
    pub soma: String,
    pub descricao: Option<String>,
    pub dependencias: Vec<(String, Requisito)>,
    pub fonte: FonteVersao,
    pub retirada: bool,
}

impl VersaoIndice {
    /// O bloco `[[versao]]` desta versão, como vai no arquivo do índice.
    pub fn para_texto(&self) -> String {
        let mut s = String::from("[[versao]]\n");
        s.push_str(&format!("versao = \"{}\"\n", self.versao));
        s.push_str(&format!("soma = \"{}\"\n", self.soma));
        if let Some(d) = &self.descricao {
            s.push_str(&format!("descricao = {}\n", texto_toml(d)));
        }
        let deps: Vec<String> = self
            .dependencias
            .iter()
            .map(|(n, r)| format!("{n} = {}", texto_toml(r.texto())))
            .collect();
        s.push_str(&format!("dependencias = {{ {} }}\n", deps.join(", ")).replace("{  }", "{}"));
        match &self.fonte {
            FonteVersao::Arquivo(a) => s.push_str(&format!("arquivo = {}\n", texto_toml(a))),
            FonteVersao::Git { url, etiqueta } => {
                s.push_str(&format!("git = {}\n", texto_toml(url)));
                s.push_str(&format!("etiqueta = {}\n", texto_toml(etiqueta)));
            }
        }
        if self.retirada {
            s.push_str("retirada = true\n");
        }
        s
    }
}

/// O arquivo do índice de um pacote.
pub fn caminho_no_indice(nome: &str) -> String {
    format!("indice/{nome}.toml")
}

/// O arquivo `.tar.gz` de uma versão, dentro do registro.
pub fn caminho_do_arquivo(nome: &str, versao: &Versao) -> String {
    format!("arquivos/{nome}/{nome}-{versao}.tar.gz")
}

/// Cabeçalho de um arquivo de índice novo.
pub fn cabecalho_do_indice(nome: &str) -> String {
    format!("# Índice do pacote `{nome}` no registro do Gandr: uma tabela [[versao]] por versão.\nnome = {}\n", texto_toml(nome))
}

/// Lê o arquivo do índice de um pacote.
pub fn ler_indice(texto: &str, nome: &str) -> Result<Vec<VersaoIndice>, String> {
    let ctx = |m: String| format!("no índice de `{nome}`: {m}");
    let raiz = toml::ler(&texto.replace("\r\n", "\n")).map_err(|e| ctx(e.to_string()))?;
    let lista = match raiz.obter("versao") {
        None => return Ok(Vec::new()),
        Some(Toml::Lista(l)) => l,
        Some(_) => return Err(ctx("`versao` precisa ser [[versao]]".into())),
    };
    let mut v = Vec::new();
    for item in lista {
        let texto = |k: &str| item.obter(k).and_then(Toml::texto).map(str::to_string);
        let versao = Versao::ler(&texto("versao").ok_or_else(|| ctx("falta `versao`".into()))?)
            .map_err(ctx)?;
        let ctxv = |m: &str| ctx(format!("versão {versao}: {m}"));
        let soma = texto("soma").ok_or_else(|| ctxv("falta `soma`"))?;
        let mut dependencias = Vec::new();
        if let Some(d) = item.obter("dependencias").and_then(Toml::pares) {
            for (n, r) in d {
                let r = r
                    .texto()
                    .ok_or_else(|| ctxv("as dependências do índice são textos de versão"))?;
                dependencias.push((n.clone(), Requisito::ler(r).map_err(|e| ctxv(&e))?));
            }
        }
        let fonte = match (texto("arquivo"), texto("git"), texto("etiqueta")) {
            (Some(a), _, _) => {
                if !arquivo::caminho_seguro(&a) {
                    return Err(ctxv("`arquivo` precisa ser um caminho dentro do registro"));
                }
                FonteVersao::Arquivo(a)
            }
            (None, Some(url), Some(etiqueta)) => FonteVersao::Git { url, etiqueta },
            _ => return Err(ctxv("falta `arquivo` (ou `git` com `etiqueta`)")),
        };
        v.push(VersaoIndice {
            versao,
            soma,
            descricao: texto("descricao"),
            dependencias,
            fonte,
            retirada: item.obter("retirada").and_then(Toml::logico) == Some(true),
        });
    }
    Ok(v)
}

/// Um registro aberto: uma pasta com o índice (o próprio registro local ou a
/// cópia de um registro remoto).
pub struct Registro {
    /// O endereço como o usuário escreveu.
    pub endereco: String,
    /// Pasta com `indice/` e `arquivos/`.
    pub raiz: PathBuf,
    pub remoto: bool,
}

/// O endereço é de um registro remoto (repositório Git)?
pub fn eh_remoto(endereco: &str) -> bool {
    ["https://", "http://", "git@", "ssh://", "git://", "file://"]
        .iter()
        .any(|p| endereco.starts_with(p))
}

impl Registro {
    /// Abre o registro: uma pasta é usada direto; um endereço remoto é
    /// clonado (ou atualizado, se `atualizar`) em `~/.gandr/registros/`.
    pub fn abrir(endereco: &str, casa: &Path, atualizar: bool) -> Result<Registro, String> {
        if !eh_remoto(endereco) {
            let raiz = PathBuf::from(endereco);
            if !raiz.is_dir() {
                return Err(format!(
                    "o registro {endereco} não existe (a variável GANDR_REGISTRO aponta para uma pasta que não existe?)"
                ));
            }
            return Ok(Registro {
                endereco: endereco.to_string(),
                raiz,
                remoto: false,
            });
        }
        let git = Git {
            pasta: casa.join("registros"),
        };
        let espelho = git.espelho(endereco)?;
        if atualizar {
            git.buscar_novidades(&espelho)?;
        }
        // uma cópia de trabalho do ramo principal, regravada a cada abertura
        let (_, commit) = git.commit(endereco, &RefGit::Padrao, false)?;
        let raiz = espelho.with_extension("copia");
        let marca = raiz.join(".commit");
        if std::fs::read_to_string(&marca).ok().as_deref() != Some(commit.as_str()) {
            let _ = std::fs::remove_dir_all(&raiz);
            let d = espelho.to_string_lossy().to_string();
            let tar = std::process::Command::new("git")
                .args(["--git-dir", &d, "archive", "--format=tar", &commit])
                .output()
                .map_err(|e| format!("não consegui rodar o git: {e}"))?;
            let arquivos = arquivo::ler_tar(&tar.stdout)?;
            arquivo::gravar_em(&raiz, &arquivos)?;
            std::fs::write(&marca, &commit).map_err(|e| e.to_string())?;
        }
        Ok(Registro {
            endereco: endereco.to_string(),
            raiz,
            remoto: true,
        })
    }

    /// As versões publicadas de um pacote (vazio se não houver).
    pub fn versoes(&self, nome: &str) -> Result<Vec<VersaoIndice>, String> {
        if validar_nome(nome).is_err() {
            return Ok(Vec::new());
        }
        match std::fs::read_to_string(self.raiz.join(caminho_no_indice(nome))) {
            Ok(t) => ler_indice(&t, nome),
            Err(_) => Ok(Vec::new()),
        }
    }

    /// Nomes de todos os pacotes do índice, em ordem.
    pub fn nomes(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(self.raiz.join("indice"))
            .map(|d| {
                d.flatten()
                    .filter_map(|e| {
                        let n = e.file_name().to_string_lossy().to_string();
                        n.strip_suffix(".toml").map(str::to_string)
                    })
                    .collect()
            })
            .unwrap_or_default();
        v.sort();
        v
    }

    /// Pacotes cujo nome ou descrição contém o termo (sem diferenciar
    /// maiúsculas nem acentos): nome e a versão mais nova.
    pub fn buscar(&self, termo: &str) -> Vec<(String, VersaoIndice)> {
        let t = sem_acentos(termo).to_lowercase();
        let mut achados = Vec::new();
        for nome in self.nomes() {
            let Ok(versoes) = self.versoes(&nome) else {
                continue;
            };
            let Some(mais_nova) = versoes
                .iter()
                .filter(|v| !v.retirada)
                .max_by(|a, b| a.versao.cmp(&b.versao))
            else {
                continue;
            };
            let descricao = mais_nova.descricao.clone().unwrap_or_default();
            if t.is_empty()
                || nome.contains(&t)
                || sem_acentos(&descricao).to_lowercase().contains(&t)
            {
                achados.push((nome, mais_nova.clone()));
            }
        }
        achados
    }

    /// Os arquivos de uma versão, conferidos pela soma.
    pub fn baixar(&self, nome: &str, v: &VersaoIndice, git: &Git) -> Result<Arquivos, String> {
        let arquivos = match &v.fonte {
            FonteVersao::Arquivo(rel) => {
                let p = self.raiz.join(rel);
                if p.is_dir() {
                    // a versão pode ser uma pasta com os arquivos do pacote
                    let a = arquivo::ler_pasta(&p)
                        .map_err(|e| format!("não consegui ler {}: {e}", p.display()))?;
                    return self.conferir(nome, v, a);
                }
                let bytes = std::fs::read(&p).map_err(|e| {
                    format!(
                        "o registro não tem o arquivo de {nome} {} ({}): {e}",
                        v.versao,
                        p.display()
                    )
                })?;
                arquivo::filtrar(arquivo::ler_tar_gz(&bytes)?)
            }
            FonteVersao::Git { url, etiqueta } => {
                let (espelho, commit) =
                    git.commit(url, &RefGit::Etiqueta(etiqueta.clone()), false)?;
                git.arquivos(&espelho, &commit)?
            }
        };
        self.conferir(nome, v, arquivos)
    }

    fn conferir(
        &self,
        nome: &str,
        v: &VersaoIndice,
        arquivos: Arquivos,
    ) -> Result<Arquivos, String> {
        let soma = arquivo::soma_do_conteudo(&arquivos);
        if soma != v.soma {
            return Err(format!(
                "a soma de {nome} {} não confere: o índice diz {} e o conteúdo baixado dá {soma}; o pacote pode ter sido alterado",
                v.versao, v.soma
            ));
        }
        Ok(arquivos)
    }
}

/// Tira os acentos das letras do português (para a busca).
pub fn sem_acentos(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
            'é' | 'ê' | 'è' | 'ë' => 'e',
            'É' | 'Ê' | 'È' | 'Ë' => 'E',
            'í' | 'î' | 'ì' | 'ï' => 'i',
            'Í' | 'Î' | 'Ì' | 'Ï' => 'I',
            'ó' | 'ô' | 'õ' | 'ò' | 'ö' => 'o',
            'Ó' | 'Ô' | 'Õ' | 'Ò' | 'Ö' => 'O',
            'ú' | 'û' | 'ù' | 'ü' => 'u',
            'Ú' | 'Û' | 'Ù' | 'Ü' => 'U',
            'ç' => 'c',
            'Ç' => 'C',
            c => c,
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn indice_de_ida_e_volta() {
        let v = VersaoIndice {
            versao: Versao::ler("1.2.0").unwrap(),
            soma: "ab".repeat(32),
            descricao: Some("Cores \"vivas\"".into()),
            dependencias: vec![("texto-util".into(), Requisito::ler("^1.0").unwrap())],
            fonte: FonteVersao::Arquivo(caminho_do_arquivo("cores", &Versao::nova(1, 2, 0))),
            retirada: false,
        };
        let mut w = v.clone();
        w.versao = Versao::nova(2, 0, 0);
        w.dependencias.clear();
        w.fonte = FonteVersao::Git {
            url: "https://github.com/ana/cores".into(),
            etiqueta: "v2.0.0".into(),
        };
        w.retirada = true;
        let texto = format!(
            "{}\n{}\n{}",
            cabecalho_do_indice("cores"),
            v.para_texto(),
            w.para_texto()
        );
        assert!(texto.contains("dependencias = {}\n"));
        let lidas = ler_indice(&texto, "cores").unwrap();
        assert_eq!(lidas, vec![v, w]);
        assert!(ler_indice("[[versao]]\nversao = \"1.0.0\"", "x")
            .unwrap_err()
            .contains("falta `soma`"));
        assert!(ler_indice(
            "[[versao]]\nversao = \"1.0.0\"\nsoma = \"a\"\narquivo = \"../x\"",
            "x"
        )
        .unwrap_err()
        .contains("dentro do registro"));
        assert!(eh_remoto("https://github.com/a/b"));
        assert!(eh_remoto("file:///tmp/registro"));
        assert!(!eh_remoto("/tmp/registro"));
        assert!(!eh_remoto("C:\\registro"));
    }
}
