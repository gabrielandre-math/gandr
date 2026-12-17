//! O arquivo `turmas.toml`: o servidor das turmas, os exercícios oferecidos
//! e a IA do painel. Caminhos relativos são relativos à pasta do próprio
//! arquivo.

use gandr_pacotes::toml::{self, Toml};
use std::path::{Path, PathBuf};

/// A IA do painel do professor, para criar exercícios: chave de API do
/// provedor (lida de uma variável de ambiente) ou um Ollama da faculdade.
#[derive(Debug, Clone, PartialEq)]
pub struct IaConfig {
    /// `ollama`, `anthropic`, `openai` ou outro da lista do editor.
    pub provedor: String,
    pub modelo: String,
    /// Endereço do provedor (vazio: o padrão dele).
    pub endereco: String,
    /// Nome da variável de ambiente com a chave (vazio: sem chave).
    pub chave_ambiente: Option<String>,
}

/// Um exercício oferecido: o identificador e o `exercicio.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct ExercicioConfig {
    pub id: String,
    pub arquivo: PathBuf,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// Endereço público do servidor, sem `/` no fim (o do proxy reverso).
    pub endereco: String,
    /// Onde o servidor escuta (padrão `127.0.0.1:8080`).
    pub escutar: String,
    /// Correções ao mesmo tempo (padrão: os núcleos da máquina menos um).
    /// As entregas que passam disso esperam a vez na fila.
    pub corretores: usize,
    /// Pasta do editor web montado (`web/dist`).
    pub editor: PathBuf,
    /// Pasta onde guardar as respostas entregues (opcional).
    pub entregas: Option<PathBuf>,
    pub nome: String,
    pub exercicios: Vec<ExercicioConfig>,
    /// Pasta dos dados: `turmas.sqlite` e os exercícios criados
    /// pelo painel (em `exercicios/`). Padrão `dados`.
    pub dados: PathBuf,
    /// Pastas com bancos de exercícios (cada `exercicio.toml` vira um
    /// exercício, com o caminho da pasta como id).
    pub bancos: Vec<PathBuf>,
    pub ia: Option<IaConfig>,
}

fn texto(t: &Toml, secao: &str, chave: &str) -> Result<Option<String>, String> {
    match t.obter(chave) {
        None => Ok(None),
        Some(Toml::Texto(s)) => Ok(Some(s.clone())),
        Some(outro) => Err(format!(
            "`{chave}` em [{secao}] precisa ser um texto, não {}",
            outro.nome_tipo()
        )),
    }
}

fn obrigatorio(t: &Toml, secao: &str, chave: &str) -> Result<String, String> {
    texto(t, secao, chave)?
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("falta `{chave}` em [{secao}]"))
}

fn conferir_chaves(t: &Toml, secao: &str, validas: &[&str]) -> Result<(), String> {
    for (k, _) in t.pares().unwrap_or_default() {
        if !validas.contains(&k.as_str()) {
            return Err(format!(
                "campo desconhecido `{k}` em [{secao}] (os campos são: {})",
                validas.join(", ")
            ));
        }
    }
    Ok(())
}

fn endereco_valido(url: &str, campo: &str) -> Result<(), String> {
    if url.starts_with("https://") || url.starts_with("http://") {
        Ok(())
    } else {
        Err(format!(
            "`{campo}` precisa ser um endereço http:// ou https://, não {url:?}"
        ))
    }
}

impl Config {
    /// Lê o `turmas.toml` do disco.
    pub fn ler(caminho: &Path) -> Result<Config, String> {
        let t = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?;
        let pasta = caminho.parent().unwrap_or(Path::new("."));
        Config::de_texto(&t, pasta)
    }

    /// Lê o texto de um `turmas.toml`; `pasta` resolve os caminhos relativos.
    pub fn de_texto(texto_toml: &str, pasta: &Path) -> Result<Config, String> {
        let raiz = toml::ler(texto_toml).map_err(|e| e.to_string())?;
        if raiz.obter("plataforma").is_some() || raiz.obter("ferramenta").is_some() {
            return Err(
                "o Gandr não usa mais o LTI (Moodle, Canvas): troque [ferramenta] por \
[servidor] e apague as [[plataforma]]; as turmas agora ficam no próprio servidor (docs/turmas.md)"
                    .into(),
            );
        }
        conferir_chaves(&raiz, "raiz", &["servidor", "exercicio", "ia"])?;
        let nome_secao = "servidor";
        let caminho = |s: String| -> PathBuf {
            let p = PathBuf::from(s);
            if p.is_absolute() {
                p
            } else {
                pasta.join(p)
            }
        };
        let f = raiz.obter(nome_secao).ok_or("falta a seção [servidor]")?;
        conferir_chaves(
            f,
            nome_secao,
            &[
                "endereco",
                "escutar",
                "corretores",
                "editor",
                "entregas",
                "nome",
                "dados",
                "bancos",
            ],
        )?;
        let endereco = obrigatorio(f, nome_secao, "endereco")?
            .trim_end_matches('/')
            .to_string();
        endereco_valido(&endereco, "endereco")?;
        let mut exercicios: Vec<ExercicioConfig> = Vec::new();
        for (i, e) in raiz
            .obter("exercicio")
            .and_then(|x| x.lista())
            .unwrap_or_default()
            .iter()
            .enumerate()
        {
            let secao = format!("[exercicio] número {}", i + 1);
            conferir_chaves(e, &secao, &["id", "arquivo"])?;
            let id = obrigatorio(e, &secao, "id")?;
            if !id
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
            {
                return Err(format!(
                    "o id {id:?} em {secao} só pode ter letras, números, - e _"
                ));
            }
            if exercicios.iter().any(|x| x.id == id) {
                return Err(format!("o exercício {id:?} aparece duas vezes"));
            }
            exercicios.push(ExercicioConfig {
                id,
                arquivo: caminho(obrigatorio(e, &secao, "arquivo")?),
            });
        }
        let corretores = match f.obter("corretores") {
            None => corretores_padrao(),
            Some(Toml::Inteiro(n)) if (1..=256).contains(n) => *n as usize,
            Some(_) => {
                return Err("`corretores` em [servidor] precisa ser um inteiro de 1 a 256".into())
            }
        };
        let bancos = match f.obter("bancos") {
            None => Vec::new(),
            Some(Toml::Lista(v)) => v
                .iter()
                .map(|x| match x {
                    Toml::Texto(s) => Ok(caminho(s.clone())),
                    _ => Err(format!(
                        "`bancos` em [{nome_secao}] precisa ser uma lista de pastas"
                    )),
                })
                .collect::<Result<_, _>>()?,
            Some(Toml::Texto(s)) => vec![caminho(s.clone())],
            Some(_) => {
                return Err(format!(
                    "`bancos` em [{nome_secao}] precisa ser uma lista de pastas"
                ))
            }
        };
        let ia = match raiz.obter("ia") {
            None => None,
            Some(i) => {
                conferir_chaves(
                    i,
                    "ia",
                    &["provedor", "modelo", "endereco", "chave_ambiente"],
                )?;
                Some(IaConfig {
                    provedor: obrigatorio(i, "ia", "provedor")?,
                    modelo: obrigatorio(i, "ia", "modelo")?,
                    endereco: texto(i, "ia", "endereco")?.unwrap_or_default(),
                    chave_ambiente: texto(i, "ia", "chave_ambiente")?
                        .filter(|s| !s.trim().is_empty()),
                })
            }
        };
        Ok(Config {
            dados: caminho(texto(f, nome_secao, "dados")?.unwrap_or_else(|| "dados".into())),
            bancos,
            ia,
            endereco,
            escutar: texto(f, nome_secao, "escutar")?.unwrap_or_else(|| "127.0.0.1:8080".into()),
            corretores,
            editor: caminho(texto(f, nome_secao, "editor")?.unwrap_or_else(|| "web/dist".into())),
            entregas: texto(f, nome_secao, "entregas")?.map(caminho),
            nome: texto(f, nome_secao, "nome")?.unwrap_or_else(|| "Gandr".into()),
            exercicios,
        })
    }
}

/// Os núcleos da máquina menos um (pelo menos um), para sobrar um para o
/// servidor atender os pedidos enquanto as correções rodam.
pub fn corretores_padrao() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get().saturating_sub(1))
        .unwrap_or(1)
        .max(1)
}

/// Um `turmas.toml` de exemplo, comentado (`gandr turmas exemplo`).
pub const EXEMPLO: &str = r#"# Configuração do servidor de turmas do Gandr (gandr turmas servir --config turmas.toml).
# Guia passo a passo: docs/turmas.md.

[servidor]
# endereço público, o do proxy reverso com HTTPS (nginx ou Caddy)
endereco = "https://gandr.escola.edu.br"
# onde o servidor escuta; o proxy repassa para cá
escutar = "127.0.0.1:8080"
# correções ao mesmo tempo; as outras entregas esperam a vez na fila
# (padrão: os núcleos da máquina menos um)
# corretores = 3
# o editor web montado (sh web/montar.sh)
editor = "web/dist"
# cópia de cada resposta entregue (dá para rodar gandr similaridade nela)
entregas = "entregas"
# contas, turmas, entregas e provas (turmas.sqlite) e os exercícios criados
# pelo painel; nada sai deste servidor
dados = "dados"
# bancos de exercícios inteiros (cada exercicio.toml vira um exercício)
# bancos = ["/opt/gandr/exercicios"]

[[exercicio]]
id = "soma"
arquivo = "exercicios/soma/exercicio.toml"

# IA do painel para criar exercícios (opcional). Pela chave de API do provedor,
# lida de uma variável de ambiente, ou por um Ollama da faculdade. A entrada
# pela conta do plano (ChatGPT ou Claude) só existe no app de computador.
# [ia]
# provedor = "ollama"
# modelo = "qwen2.5-coder:14b"
# endereco = "http://127.0.0.1:11434"
# chave_ambiente = "GANDR_IA_CHAVE"
"#;

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_exemplo() {
        let c = Config::de_texto(EXEMPLO, Path::new("/srv/gandr")).unwrap();
        assert_eq!(c.endereco, "https://gandr.escola.edu.br");
        assert_eq!(c.dados, PathBuf::from("/srv/gandr/dados"));
        assert_eq!(c.exercicios[0].id, "soma");
        assert!(c.corretores >= 1);
        let tres = EXEMPLO.replace("# corretores = 3", "corretores = 3");
        assert_eq!(
            Config::de_texto(&tres, Path::new(".")).unwrap().corretores,
            3
        );
    }

    #[test]
    fn lti_antigo_explica_a_troca() {
        let antigo = "[ferramenta]\nendereco = \"http://x\"\n\n[[plataforma]]\nnome = \"Moodle\"\n";
        let e = Config::de_texto(antigo, Path::new(".")).unwrap_err();
        assert!(e.contains("não usa mais o LTI"), "{e}");
    }

    #[test]
    fn erros_dizem_o_campo() {
        let sem = |trecho: &str| EXEMPLO.replace(trecho, "");
        let erro = |t: &str| Config::de_texto(t, Path::new(".")).unwrap_err();
        assert!(
            erro(&sem("endereco = \"https://gandr.escola.edu.br\"\n")).contains("falta `endereco`")
        );
        assert!(erro(&EXEMPLO.replace("editor = ", "editora = "))
            .contains("campo desconhecido `editora`"));
        assert!(
            erro(&EXEMPLO.replace("# corretores = 3", "corretores = 0")).contains("`corretores`")
        );
        assert!(erro("[servidor]\nendereco = \"ftp://x\"\n").contains("http://"));
        assert!(erro("[servidor]\n").contains("falta `endereco`"));
        assert!(erro("x = ").contains("linha 1"));
    }
}
