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

/// Como o servidor manda e-mail: por SMTP (pelo `curl` da máquina) ou
/// gravando cada mensagem como `.eml` numa pasta (para testar).
#[derive(Debug, Clone, PartialEq)]
pub enum ModoEmail {
    Smtp {
        servidor: String,
        porta: u16,
        /// `starttls` (porta 587), `tls` (porta 465) ou `nenhuma` (só na
        /// rede interna).
        seguranca: String,
        usuario: Option<String>,
        /// Nome da variável de ambiente com a senha do SMTP.
        senha_ambiente: Option<String>,
        /// O arquivo com a senha, quando o e-mail foi configurado pela tela
        /// (fora do banco e da cópia de segurança; só o dono do processo lê).
        senha_arquivo: Option<PathBuf>,
    },
    Arquivo(PathBuf),
}

/// A seção `[email]`: convites, links de senha nova e avisos de prazo.
#[derive(Debug, Clone, PartialEq)]
pub struct EmailConfig {
    pub modo: ModoEmail,
    /// Quem aparece como remetente: `Turmas do Gandr <turmas@escola.edu.br>`.
    pub remetente: String,
    /// Quantas horas antes do prazo o aluno que não entregou recebe o aviso
    /// (0 desliga o aviso).
    pub aviso_de_prazo_horas: i64,
}

/// A seção `[backup]`: uma cópia por dia do banco e dos exercícios criados.
#[derive(Debug, Clone, PartialEq)]
pub struct BackupConfig {
    pub pasta: PathBuf,
    /// A hora do dia, em UTC, a partir da qual sai a cópia do dia.
    pub hora_utc: i64,
    /// Quantas cópias guardar (as mais velhas saem).
    pub manter: usize,
}

/// A seção `[correcao]`: cada correção roda num processo à parte, com
/// limites que o sistema operacional impõe.
#[derive(Debug, Clone, PartialEq)]
pub struct CorrecaoConfig {
    pub isolar: bool,
    /// Tempo de processador por correção.
    pub cpu_segundos: u64,
    /// Memória por correção (só onde o sistema aceita o limite: Linux).
    pub memoria_mb: u64,
    /// Tempo de relógio por correção; passou, o processo é encerrado.
    pub tempo_segundos: u64,
}

impl Default for CorrecaoConfig {
    fn default() -> Self {
        CorrecaoConfig {
            isolar: true,
            cpu_segundos: 20,
            memoria_mb: 2048,
            tempo_segundos: 30,
        }
    }
}

/// A seção `[privacidade]`: termos de uso e política de privacidade.
#[derive(Debug, Clone, PartialEq)]
pub struct PrivacidadeConfig {
    /// Arquivos em Markdown que substituem os textos que vêm com o Gandr.
    pub termos: Option<PathBuf>,
    pub politica: Option<PathBuf>,
    /// A quem escrever sobre os dados pessoais (o encarregado da faculdade).
    pub contato: Option<String>,
    /// Mudou a versão, todos aceitam de novo na próxima entrada.
    pub versao: String,
}

impl Default for PrivacidadeConfig {
    fn default() -> Self {
        PrivacidadeConfig {
            termos: None,
            politica: None,
            contato: None,
            versao: "1".into(),
        }
    }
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
    /// O fuso das datas nos e-mails, em minutos (padrão -180, Brasília).
    pub fuso_minutos: i64,
    pub exercicios: Vec<ExercicioConfig>,
    /// Pasta dos dados: `turmas.sqlite` e os exercícios criados
    /// pelo painel (em `exercicios/`). Padrão `dados`.
    pub dados: PathBuf,
    /// Pastas com bancos de exercícios (cada `exercicio.toml` vira um
    /// exercício, com o caminho da pasta como id).
    pub bancos: Vec<PathBuf>,
    pub ia: Option<IaConfig>,
    pub email: Option<EmailConfig>,
    pub backup: Option<BackupConfig>,
    pub correcao: CorrecaoConfig,
    pub privacidade: PrivacidadeConfig,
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
        conferir_chaves(
            &raiz,
            "raiz",
            &[
                "servidor",
                "exercicio",
                "ia",
                "email",
                "backup",
                "correcao",
                "privacidade",
            ],
        )?;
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
                "fuso",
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
        let fuso_minutos = match texto(f, nome_secao, "fuso")? {
            None => -180,
            Some(t) => crate::tempo::ler_fuso(&t)
                .ok_or_else(|| format!("`fuso` em [servidor] é como \"-03:00\", não {t:?}"))?,
        };
        let dados = caminho(texto(f, nome_secao, "dados")?.unwrap_or_else(|| "dados".into()));
        let email = match raiz.obter("email") {
            None => None,
            Some(e) => Some(ler_email(e, &caminho)?),
        };
        let backup = match raiz.obter("backup") {
            None => None,
            Some(b) => {
                conferir_chaves(b, "backup", &["pasta", "hora_utc", "manter"])?;
                Some(BackupConfig {
                    pasta: texto(b, "backup", "pasta")?
                        .map(caminho)
                        .unwrap_or_else(|| dados.join("backups")),
                    hora_utc: inteiro(b, "backup", "hora_utc", 0, 23)?.unwrap_or(6),
                    manter: inteiro(b, "backup", "manter", 1, 3650)?.unwrap_or(14) as usize,
                })
            }
        };
        let mut correcao = CorrecaoConfig::default();
        if let Some(c) = raiz.obter("correcao") {
            conferir_chaves(
                c,
                "correcao",
                &["isolar", "cpu_segundos", "memoria_mb", "tempo_segundos"],
            )?;
            match c.obter("isolar") {
                None => {}
                Some(Toml::Logico(v)) => correcao.isolar = *v,
                Some(_) => return Err("`isolar` em [correcao] precisa ser true ou false".into()),
            }
            if let Some(n) = inteiro(c, "correcao", "cpu_segundos", 1, 3600)? {
                correcao.cpu_segundos = n as u64;
            }
            if let Some(n) = inteiro(c, "correcao", "memoria_mb", 64, 1_048_576)? {
                correcao.memoria_mb = n as u64;
            }
            if let Some(n) = inteiro(c, "correcao", "tempo_segundos", 1, 3600)? {
                correcao.tempo_segundos = n as u64;
            }
        }
        let mut privacidade = PrivacidadeConfig::default();
        if let Some(pv) = raiz.obter("privacidade") {
            conferir_chaves(
                pv,
                "privacidade",
                &["termos", "politica", "contato", "versao"],
            )?;
            privacidade.termos = texto(pv, "privacidade", "termos")?.map(caminho);
            privacidade.politica = texto(pv, "privacidade", "politica")?.map(caminho);
            privacidade.contato = texto(pv, "privacidade", "contato")?
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            if let Some(v) = texto(pv, "privacidade", "versao")? {
                let v = v.trim().to_string();
                if v.is_empty() || v.len() > 40 {
                    return Err("`versao` em [privacidade] precisa ter de 1 a 40 caracteres".into());
                }
                privacidade.versao = v;
            }
        }
        Ok(Config {
            email,
            fuso_minutos,
            backup,
            correcao,
            privacidade,
            dados,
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

fn inteiro(t: &Toml, secao: &str, chave: &str, min: i64, max: i64) -> Result<Option<i64>, String> {
    match t.obter(chave) {
        None => Ok(None),
        Some(Toml::Inteiro(n)) if (min..=max).contains(n) => Ok(Some(*n)),
        Some(_) => Err(format!(
            "`{chave}` em [{secao}] precisa ser um inteiro de {min} a {max}"
        )),
    }
}

fn ler_email(e: &Toml, caminho: &dyn Fn(String) -> PathBuf) -> Result<EmailConfig, String> {
    conferir_chaves(
        e,
        "email",
        &[
            "modo",
            "servidor",
            "porta",
            "seguranca",
            "usuario",
            "senha_ambiente",
            "senha_arquivo",
            "remetente",
            "pasta",
            "aviso_de_prazo_horas",
        ],
    )?;
    let remetente = obrigatorio(e, "email", "remetente")?;
    if remetente.contains(['\r', '\n']) || !remetente.contains('@') {
        return Err(
            "`remetente` em [email] precisa ser um e-mail, como \"Turmas <turmas@escola.edu.br>\""
                .into(),
        );
    }
    let modo = match texto(e, "email", "modo")?.as_deref().unwrap_or("smtp") {
        "smtp" => {
            let seguranca = texto(e, "email", "seguranca")?.unwrap_or_else(|| "starttls".into());
            let porta_padrao = match seguranca.as_str() {
                "starttls" => 587,
                "tls" => 465,
                "nenhuma" => 25,
                outra => {
                    return Err(format!(
                        "`seguranca` em [email] é starttls, tls ou nenhuma, não {outra:?}"
                    ))
                }
            };
            let servidor = obrigatorio(e, "email", "servidor")?;
            if !servidor
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
            {
                return Err(format!(
                    "`servidor` em [email] é só o nome da máquina, como smtp.escola.edu.br, não {servidor:?}"
                ));
            }
            ModoEmail::Smtp {
                servidor,
                porta: inteiro(e, "email", "porta", 1, 65535)?.unwrap_or(porta_padrao) as u16,
                seguranca,
                usuario: texto(e, "email", "usuario")?.filter(|s| !s.trim().is_empty()),
                senha_ambiente: texto(e, "email", "senha_ambiente")?
                    .filter(|s| !s.trim().is_empty()),
                senha_arquivo: texto(e, "email", "senha_arquivo")?
                    .filter(|s| !s.trim().is_empty())
                    .map(caminho),
            }
        }
        "arquivo" => ModoEmail::Arquivo(caminho(obrigatorio(e, "email", "pasta")?)),
        outro => {
            return Err(format!(
                "`modo` em [email] é smtp ou arquivo, não {outro:?}"
            ))
        }
    };
    Ok(EmailConfig {
        modo,
        remetente,
        aviso_de_prazo_horas: inteiro(e, "email", "aviso_de_prazo_horas", 0, 24 * 14)?
            .unwrap_or(24),
    })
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
# fuso das datas nos e-mails (padrão o de Brasília)
# fuso = "-03:00"

# exercícios oferecidos; o caminho é a partir deste arquivo. O soma vem no
# repositório do Gandr: com o turmas.toml na raiz do repositório, já sobe.
[[exercicio]]
id = "soma"
arquivo = "exemplos/exercicios/soma/exercicio.toml"

# IA do painel para criar exercícios (opcional). Pela chave de API do provedor,
# lida de uma variável de ambiente, ou por um Ollama da faculdade. A entrada
# pela conta do plano (ChatGPT ou Claude) só existe no app de computador.
# [ia]
# provedor = "ollama"
# modelo = "qwen2.5-coder:14b"
# endereco = "http://127.0.0.1:11434"
# chave_ambiente = "GANDR_IA_CHAVE"

# E-mail (opcional): convites da lista de alunos, link de senha nova pedido
# na tela de entrar e aviso de prazo para quem ainda não entregou. Manda pelo
# curl da máquina; a senha do SMTP fica numa variável de ambiente.
# [email]
# servidor = "smtp.escola.edu.br"
# porta = 587
# seguranca = "starttls"
# usuario = "turmas@escola.edu.br"
# senha_ambiente = "GANDR_SMTP_SENHA"
# remetente = "Turmas do Gandr <turmas@escola.edu.br>"
# aviso_de_prazo_horas = 24

# Cópia diária (opcional) do banco e dos exercícios criados pelo painel,
# numa pasta por dia (o banco em turmas.sqlite e a pasta exercicios).
# [backup]
# pasta = "dados/backups"
# hora_utc = 6
# manter = 14

# Cada correção roda num processo à parte, com limite de processador, de
# memória (Linux) e de tempo. Valores padrão:
# [correcao]
# isolar = true
# cpu_segundos = 20
# memoria_mb = 2048
# tempo_segundos = 30

# Termos de uso e política de privacidade (LGPD). Sem os arquivos, valem os
# textos que vêm com o Gandr. Mudou a versão, todos aceitam de novo.
# [privacidade]
# termos = "termos.md"
# politica = "privacidade.md"
# contato = "privacidade@escola.edu.br"
# versao = "2027-1"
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
    fn secoes_opcionais() {
        // tira o comentário das linhas de configuração depois de [email]
        let (antes, depois) = EXEMPLO.split_at(EXEMPLO.find("# [email]").unwrap());
        let ligadas: Vec<String> = depois
            .lines()
            .map(|l| match l.strip_prefix("# ") {
                Some(t) if t.starts_with('[') || t.contains(" = ") => t.to_string(),
                _ => l.to_string(),
            })
            .collect();
        let tudo = format!("{antes}{}", ligadas.join("\n"));
        let c = Config::de_texto(&tudo, Path::new("/srv/gandr")).unwrap();
        let e = c.email.unwrap();
        assert_eq!(e.aviso_de_prazo_horas, 24);
        assert!(matches!(e.modo, ModoEmail::Smtp { porta: 587, .. }));
        let b = c.backup.unwrap();
        assert_eq!((b.hora_utc, b.manter), (6, 14));
        assert_eq!(b.pasta, PathBuf::from("/srv/gandr/dados/backups"));
        assert_eq!(c.correcao, CorrecaoConfig::default());
        assert_eq!(c.privacidade.versao, "2027-1");
        assert_eq!(
            c.privacidade.termos,
            Some(PathBuf::from("/srv/gandr/termos.md"))
        );
        // sem as seções, os padrões
        let c = Config::de_texto(EXEMPLO, Path::new(".")).unwrap();
        assert!(c.email.is_none() && c.backup.is_none());
        assert!(c.correcao.isolar);
        assert_eq!(c.privacidade.versao, "1");
        let erro = |extra: &str| {
            Config::de_texto(&format!("{EXEMPLO}\n{extra}"), Path::new(".")).unwrap_err()
        };
        assert!(erro("[email]\nservidor = \"x\"\n").contains("falta `remetente`"));
        assert!(
            erro("[email]\nservidor = \"a b\"\nremetente = \"t@x.br\"\n")
                .contains("nome da máquina")
        );
        assert!(erro("[email]\nmodo = \"pombo\"\nremetente = \"t@x.br\"\n").contains("modo"));
        assert!(erro("[correcao]\ncpu_segundos = 0\n").contains("cpu_segundos"));
        assert!(erro("[backup]\nhora_utc = 25\n").contains("hora_utc"));
        let arquivo = Config::de_texto(
            &format!("{EXEMPLO}\n[email]\nmodo = \"arquivo\"\npasta = \"saida\"\nremetente = \"t@x.br\"\naviso_de_prazo_horas = 0\n"),
            Path::new("/srv"),
        )
        .unwrap()
        .email
        .unwrap();
        assert_eq!(
            arquivo.modo,
            ModoEmail::Arquivo(PathBuf::from("/srv/saida"))
        );
        assert_eq!(arquivo.aviso_de_prazo_horas, 0);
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
