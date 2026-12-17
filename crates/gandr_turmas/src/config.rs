//! O arquivo `turmas.toml`: o servidor das turmas, os exercícios oferecidos
//! e a IA do painel. Caminhos relativos são relativos à pasta do próprio
//! arquivo. O `lti.toml` antigo ainda é lido: a seção se chamava
//! `[ferramenta]` e trazia as `[[plataforma]]` do LTI 1.3.

use gandr_pacotes::toml::{self, Toml};
use std::path::{Path, PathBuf};

/// Uma plataforma LTI registrada (um Moodle, um Canvas...).
#[derive(Debug, Clone, PartialEq)]
pub struct Plataforma {
    pub nome: String,
    /// `iss` dos tokens da plataforma.
    pub emissor: String,
    /// `client_id` que a plataforma deu à ferramenta.
    pub cliente: String,
    /// `deployment_id` aceitos (vazio: qualquer um).
    pub implantacoes: Vec<String>,
    /// Endereço de autorização OIDC (para onde o login redireciona).
    pub autorizacao: String,
    /// Endereço do token OAuth2 (para enviar notas).
    pub token: String,
    /// JWKS da plataforma (as chaves públicas que assinam os tokens).
    pub jwks: Option<String>,
    /// Ou a chave pública em PEM, num arquivo (no lugar do JWKS).
    pub chave_publica: Option<PathBuf>,
    /// `aud` do JWT que pede o token (padrão: o endereço do token).
    pub audiencia_token: Option<String>,
}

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
    /// Endereço público da ferramenta, sem `/` no fim (o do proxy reverso).
    pub endereco: String,
    /// Onde o servidor escuta (padrão `127.0.0.1:8080`).
    pub escutar: String,
    /// Arquivo da chave privada da ferramenta LTI (JWK, de `gandr lti
    /// chaves`); só existe com alguma `[[plataforma]]`.
    pub chave: Option<PathBuf>,
    /// Pasta do editor web montado (`web/dist`).
    pub editor: PathBuf,
    /// Pasta onde guardar as respostas entregues (opcional).
    pub entregas: Option<PathBuf>,
    pub nome: String,
    /// Exercício de um lançamento que não diz qual é.
    pub exercicio_padrao: Option<String>,
    pub plataformas: Vec<Plataforma>,
    pub exercicios: Vec<ExercicioConfig>,
    /// Pasta do painel do professor: `painel.sqlite` e os exercícios criados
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
    /// Lê o `turmas.toml` (ou o `lti.toml` antigo) do disco.
    pub fn ler(caminho: &Path) -> Result<Config, String> {
        let t = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não consegui ler {}: {e}", caminho.display()))?;
        let pasta = caminho.parent().unwrap_or(Path::new("."));
        Config::de_texto(&t, pasta)
    }

    /// Lê o texto de um `turmas.toml`; `pasta` resolve os caminhos relativos.
    pub fn de_texto(texto_toml: &str, pasta: &Path) -> Result<Config, String> {
        let raiz = toml::ler(texto_toml).map_err(|e| e.to_string())?;
        conferir_chaves(
            &raiz,
            "raiz",
            &["servidor", "ferramenta", "plataforma", "exercicio", "ia"],
        )?;
        if raiz.obter("servidor").is_some() && raiz.obter("ferramenta").is_some() {
            return Err("use só [servidor] (a seção [ferramenta] é o nome antigo dela)".into());
        }
        let nome_secao = if raiz.obter("ferramenta").is_some() {
            "ferramenta"
        } else {
            "servidor"
        };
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
                "chave",
                "editor",
                "entregas",
                "nome",
                "exercicio_padrao",
                "dados",
                "bancos",
            ],
        )?;
        let endereco = obrigatorio(f, nome_secao, "endereco")?
            .trim_end_matches('/')
            .to_string();
        endereco_valido(&endereco, "endereco")?;
        let mut plataformas = Vec::new();
        for (i, p) in raiz
            .obter("plataforma")
            .and_then(|x| x.lista())
            .unwrap_or_default()
            .iter()
            .enumerate()
        {
            let secao = format!("[plataforma] número {}", i + 1);
            conferir_chaves(
                p,
                &secao,
                &[
                    "nome",
                    "emissor",
                    "cliente",
                    "implantacoes",
                    "autorizacao",
                    "token",
                    "jwks",
                    "chave_publica",
                    "audiencia_token",
                ],
            )?;
            let implantacoes = match p.obter("implantacoes") {
                None => Vec::new(),
                Some(Toml::Lista(v)) => v
                    .iter()
                    .map(|x| match x {
                        Toml::Texto(s) => Ok(s.clone()),
                        Toml::Inteiro(n) => Ok(n.to_string()),
                        _ => Err(format!(
                            "`implantacoes` em {secao} precisa ser uma lista de textos"
                        )),
                    })
                    .collect::<Result<_, _>>()?,
                Some(Toml::Texto(s)) => vec![s.clone()],
                Some(_) => {
                    return Err(format!(
                        "`implantacoes` em {secao} precisa ser uma lista de textos"
                    ))
                }
            };
            let pl = Plataforma {
                nome: texto(p, &secao, "nome")?.unwrap_or_else(|| format!("plataforma {}", i + 1)),
                emissor: obrigatorio(p, &secao, "emissor")?,
                cliente: obrigatorio(p, &secao, "cliente")?,
                implantacoes,
                autorizacao: obrigatorio(p, &secao, "autorizacao")?,
                token: obrigatorio(p, &secao, "token")?,
                jwks: texto(p, &secao, "jwks")?,
                chave_publica: texto(p, &secao, "chave_publica")?.map(caminho),
                audiencia_token: texto(p, &secao, "audiencia_token")?,
            };
            endereco_valido(&pl.autorizacao, "autorizacao")?;
            endereco_valido(&pl.token, "token")?;
            if let Some(j) = &pl.jwks {
                endereco_valido(j, "jwks")?;
            }
            if pl.jwks.is_none() && pl.chave_publica.is_none() {
                return Err(format!(
                    "{secao} precisa de `jwks` (o endereço das chaves da plataforma) ou de `chave_publica`"
                ));
            }
            plataformas.push(pl);
        }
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
        let exercicio_padrao = texto(f, nome_secao, "exercicio_padrao")?;
        if let Some(p) = &exercicio_padrao {
            if !exercicios.iter().any(|x| &x.id == p) {
                return Err(format!(
                    "`exercicio_padrao` = {p:?}, mas nenhum [[exercicio]] tem esse id"
                ));
            }
        }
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
            chave: match texto(f, nome_secao, "chave")? {
                Some(c) => Some(caminho(c)),
                None if plataformas.is_empty() => None,
                None => Some(caminho("chaves/ferramenta.json".into())),
            },
            editor: caminho(texto(f, nome_secao, "editor")?.unwrap_or_else(|| "web/dist".into())),
            entregas: texto(f, nome_secao, "entregas")?.map(caminho),
            nome: texto(f, nome_secao, "nome")?.unwrap_or_else(|| "Gandr".into()),
            exercicio_padrao,
            plataformas,
            exercicios,
        })
    }

    /// A plataforma de um emissor (e do `client_id`, quando vem).
    pub fn plataforma(&self, emissor: &str, cliente: Option<&str>) -> Option<&Plataforma> {
        self.plataformas
            .iter()
            .find(|p| p.emissor == emissor && cliente.is_none_or(|c| c == p.cliente))
    }
}

/// Um `turmas.toml` de exemplo, comentado (`gandr turmas exemplo`).
pub const EXEMPLO: &str = r#"# Configuração do servidor de turmas do Gandr (gandr turmas servir --config turmas.toml).
# Guia passo a passo: docs/turmas.md.

[servidor]
# endereço público, o do proxy reverso com HTTPS (nginx ou Caddy)
endereco = "https://gandr.escola.edu.br"
# onde o servidor escuta; o proxy repassa para cá
escutar = "127.0.0.1:8080"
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

/// O `lti.toml` antigo, com uma plataforma LTI 1.3 (`gandr lti exemplo`).
pub const EXEMPLO_LTI: &str = r#"# Configuração da ferramenta LTI 1.3 do Gandr (gandr lti servir --config lti.toml).
# Guia passo a passo para o Moodle e o Canvas: docs/lti.md.

[ferramenta]
# endereço público, o do proxy reverso com HTTPS (nginx ou Caddy)
endereco = "https://gandr.escola.edu.br"
# onde o servidor escuta; o proxy repassa para cá
escutar = "127.0.0.1:8080"
# chave privada da ferramenta (gandr lti chaves); nunca compartilhe este arquivo
chave = "chaves/ferramenta.json"
# o editor web montado (sh web/montar.sh)
editor = "web/dist"
# cópia de cada resposta entregue (dá para rodar gandr similaridade nela)
entregas = "entregas"
# exercício de um lançamento que não diz qual é (opcional)
# exercicio_padrao = "soma"
# pasta do painel do professor: o painel.sqlite (turmas, entregas, provas) e
# os exercícios criados pelo painel; nada sai deste servidor
dados = "dados"
# bancos de exercícios inteiros (cada exercicio.toml vira um exercício)
# bancos = ["/opt/gandr/exercicios"]

[[plataforma]]
nome = "Moodle da escola"
emissor = "https://moodle.escola.edu.br"
cliente = "cole aqui o ID do cliente"
implantacoes = ["1"]
autorizacao = "https://moodle.escola.edu.br/mod/lti/auth.php"
token = "https://moodle.escola.edu.br/mod/lti/token.php"
jwks = "https://moodle.escola.edu.br/mod/lti/certs.php"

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
        assert_eq!(c.chave, None);
        assert!(c.plataformas.is_empty());
        assert_eq!(c.dados, PathBuf::from("/srv/gandr/dados"));
        assert_eq!(c.exercicios[0].id, "soma");
        assert!(Config::de_texto(
            &format!("{EXEMPLO}\n[ferramenta]\nendereco = \"http://x\"\n"),
            Path::new(".")
        )
        .unwrap_err()
        .contains("use só [servidor]"));
    }

    #[test]
    fn le_o_exemplo_lti() {
        let c = Config::de_texto(EXEMPLO_LTI, Path::new("/srv/gandr")).unwrap();
        assert_eq!(c.endereco, "https://gandr.escola.edu.br");
        assert_eq!(
            c.chave,
            Some(PathBuf::from("/srv/gandr/chaves/ferramenta.json"))
        );
        assert_eq!(c.plataformas[0].implantacoes, vec!["1".to_string()]);
        assert_eq!(c.exercicios[0].id, "soma");
        assert!(c.plataforma("https://moodle.escola.edu.br", None).is_some());
        assert!(c
            .plataforma("https://moodle.escola.edu.br", Some("outro"))
            .is_none());
    }

    #[test]
    fn erros_dizem_o_campo() {
        let sem = |trecho: &str| EXEMPLO_LTI.replace(trecho, "");
        let erro = |t: &str| Config::de_texto(t, Path::new(".")).unwrap_err();
        assert!(
            erro(&sem("endereco = \"https://gandr.escola.edu.br\"\n")).contains("falta `endereco`")
        );
        assert!(erro(&EXEMPLO_LTI.replace("jwks = ", "chave_secreta = "))
            .contains("campo desconhecido `chave_secreta`"));
        assert!(erro(&sem(
            "jwks = \"https://moodle.escola.edu.br/mod/lti/certs.php\"\n"
        ))
        .contains("`jwks`"));
        assert!(erro(&EXEMPLO_LTI.replace(
            "# exercicio_padrao = \"soma\"",
            "exercicio_padrao = \"outro\""
        ))
        .contains("nenhum [[exercicio]]"));
        assert!(erro("[servidor]\nendereco = \"ftp://x\"\n").contains("http://"));
        assert!(erro("[servidor]\n").contains("falta `endereco`"));
        assert!(erro("x = ").contains("linha 1"));
    }
}
