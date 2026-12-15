//! As seções de pacote do `pacote.toml`:
//!
//! ```toml
//! [pacote]
//! nome = "cores"                    # letras minúsculas, dígitos, `-` e `_`
//! versao = "1.2.0"
//! descricao = "Cores e estilos para o terminal"
//! autores = ["Ana <ana@exemplo.com>"]
//! licenca = "MIT"                   # opcional
//! entrada = "principal.gandr"       # ponto de entrada (padrão: principal.gandr)
//! nivel = "poo"                     # nível em que os arquivos do pacote são verificados
//!
//! [dependencias]
//! texto-util = "^1.0"                                   # do registro
//! geometria = { caminho = "../geometria" }              # pasta local
//! graficos = { git = "https://github.com/ana/graficos", etiqueta = "v1.0.0" }
//! matrizes = { git = "https://github.com/ana/matrizes", commit = "3f2a9c1" }
//!
//! [dependencias-dev]                # só para os testes deste projeto
//! afirmacoes = "~0.3"
//! ```
//!
//! As outras seções do arquivo (`[turma]`, `[niveis.*]`, `[testes]`) são
//! lidas pela CLI e ignoradas aqui.

use crate::toml::{self, Toml};
use crate::versao::{Requisito, Versao};

/// Ponto de entrada quando o manifesto não diz.
pub const ENTRADA_PADRAO: &str = "principal.gandr";

/// De onde vem uma dependência.
#[derive(Debug, Clone, PartialEq)]
pub enum Origem {
    /// Do registro, com um requisito de versão.
    Registro(Requisito),
    /// Uma pasta, relativa à pasta do `pacote.toml` que a declara.
    Caminho(String),
    /// Um repositório Git (normalmente do GitHub).
    Git { url: String, referencia: RefGit },
}

/// Qual versão de um repositório Git.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefGit {
    Etiqueta(String),
    Commit(String),
    Ramo(String),
    /// O ramo principal do repositório.
    Padrao,
}

impl RefGit {
    /// Como o Git entende a referência (`git rev-parse`).
    pub fn para_git(&self) -> String {
        match self {
            RefGit::Etiqueta(e) => format!("refs/tags/{e}"),
            RefGit::Commit(c) => c.clone(),
            RefGit::Ramo(r) => format!("refs/heads/{r}"),
            RefGit::Padrao => "HEAD".into(),
        }
    }

    pub fn descricao(&self) -> String {
        match self {
            RefGit::Etiqueta(e) => format!("etiqueta {e}"),
            RefGit::Commit(c) => format!("commit {}", &c[..c.len().min(12)]),
            RefGit::Ramo(r) => format!("ramo {r}"),
            RefGit::Padrao => "ramo principal".into(),
        }
    }
}

impl Origem {
    /// O valor TOML que `gandr pacote adicionar` escreve no manifesto.
    pub fn para_toml(&self) -> String {
        match self {
            Origem::Registro(r) => texto_toml(r.texto()),
            Origem::Caminho(c) => format!("{{ caminho = {} }}", texto_toml(c)),
            Origem::Git { url, referencia } => {
                let r = match referencia {
                    RefGit::Etiqueta(e) => format!(", etiqueta = {}", texto_toml(e)),
                    RefGit::Commit(c) => format!(", commit = {}", texto_toml(c)),
                    RefGit::Ramo(b) => format!(", ramo = {}", texto_toml(b)),
                    RefGit::Padrao => String::new(),
                };
                format!("{{ git = {}{r} }}", texto_toml(url))
            }
        }
    }

    /// Descrição curta para a árvore e as mensagens.
    pub fn descricao(&self) -> String {
        match self {
            Origem::Registro(r) => r.to_string(),
            Origem::Caminho(c) => format!("caminho {c}"),
            Origem::Git { url, referencia } => format!("git {url}, {}", referencia.descricao()),
        }
    }
}

/// Texto entre aspas no formato TOML.
pub fn texto_toml(t: &str) -> String {
    let mut s = String::from("\"");
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\t' => s.push_str("\\t"),
            c => s.push(c),
        }
    }
    s.push('"');
    s
}

/// Uma dependência declarada.
#[derive(Debug, Clone, PartialEq)]
pub struct Dependencia {
    pub nome: String,
    pub origem: Origem,
}

/// As seções de pacote de um `pacote.toml`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Manifesto {
    pub nome: Option<String>,
    /// O texto da versão como está no arquivo (pode não ser uma versão
    /// válida num projeto que não é publicado; [`Manifesto::versao`] confere).
    pub versao_texto: Option<String>,
    pub descricao: Option<String>,
    pub autores: Vec<String>,
    pub licenca: Option<String>,
    pub entrada: Option<String>,
    pub nivel: Option<String>,
    pub dependencias: Vec<Dependencia>,
    pub dependencias_dev: Vec<Dependencia>,
}

/// Nomes aceitos para as seções de dependências (com e sem acento).
pub const SECOES_DEPENDENCIAS: &[&str] = &["dependencias", "dependências"];
pub const SECOES_DEPENDENCIAS_DEV: &[&str] = &[
    "dependencias-dev",
    "dependências-dev",
    "dependencias_dev",
    "dependências_dev",
];

fn obter<'a>(t: &'a Toml, chaves: &[&str]) -> Option<&'a Toml> {
    chaves.iter().find_map(|c| t.obter(c))
}

fn texto_opcional(t: &Toml, chaves: &[&str], campo: &str) -> Result<Option<String>, String> {
    match obter(t, chaves) {
        None => Ok(None),
        Some(x) => x
            .texto()
            .map(|s| Some(s.to_string()))
            .ok_or_else(|| format!("`{campo}` precisa ser um texto")),
    }
}

/// Confere um nome de pacote: começa com letra minúscula e segue com
/// letras minúsculas, dígitos, `-` ou `_` (no máximo 64 caracteres).
pub fn validar_nome(nome: &str) -> Result<(), String> {
    let mut c = nome.chars();
    let primeiro_ok = c.next().is_some_and(|x| x.is_ascii_lowercase());
    if !primeiro_ok
        || nome.len() > 64
        || !nome
            .chars()
            .all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || x == '-' || x == '_')
    {
        return Err(format!(
            "`{nome}` não serve como nome de pacote: use letras minúsculas sem acento, dígitos, `-` e `_`, começando por uma letra (como `texto-util`)"
        ));
    }
    Ok(())
}

impl Manifesto {
    /// Lê o texto de um `pacote.toml`.
    pub fn de_texto(texto: &str) -> Result<Manifesto, String> {
        let raiz = toml::ler(&texto.replace("\r\n", "\n")).map_err(|e| e.to_string())?;
        Manifesto::de_toml(&raiz)
    }

    pub fn de_toml(raiz: &Toml) -> Result<Manifesto, String> {
        let mut m = Manifesto::default();
        if let Some(p) = raiz.obter("pacote") {
            if p.pares().is_none() {
                return Err("`pacote` precisa ser uma tabela, como [pacote]".into());
            }
            m.nome = texto_opcional(p, &["nome"], "pacote.nome")?;
            m.versao_texto = texto_opcional(p, &["versao", "versão"], "pacote.versao")?;
            m.descricao = texto_opcional(p, &["descricao", "descrição"], "pacote.descricao")?;
            m.licenca = texto_opcional(p, &["licenca", "licença"], "pacote.licenca")?;
            m.entrada = texto_opcional(
                p,
                &[
                    "entrada",
                    "ponto_de_entrada",
                    "ponto-de-entrada",
                    "pontoDeEntrada",
                ],
                "pacote.entrada",
            )?;
            m.nivel = texto_opcional(p, &["nivel", "nível"], "pacote.nivel")?;
            if let Some(a) = p.obter("autores") {
                let lista = a
                    .lista()
                    .ok_or("`pacote.autores` precisa ser uma lista de textos")?;
                for x in lista {
                    m.autores.push(
                        x.texto()
                            .ok_or("`pacote.autores` precisa ser uma lista de textos")?
                            .to_string(),
                    );
                }
            }
            if let Some(e) = &m.entrada {
                if !e.ends_with(".gandr") || e.starts_with('/') || e.contains("..") {
                    return Err(format!(
                        "`pacote.entrada` é `{e}`; precisa ser um arquivo .gandr dentro da pasta do pacote"
                    ));
                }
            }
        }
        if let Some(d) = obter(raiz, SECOES_DEPENDENCIAS) {
            m.dependencias = ler_dependencias(d, "dependencias")?;
        }
        if let Some(d) = obter(raiz, SECOES_DEPENDENCIAS_DEV) {
            m.dependencias_dev = ler_dependencias(d, "dependencias-dev")?;
        }
        for d in &m.dependencias_dev {
            if m.dependencias.iter().any(|x| x.nome == d.nome) {
                return Err(format!(
                    "`{}` aparece em [dependencias] e em [dependencias-dev]; deixe só em uma",
                    d.nome
                ));
            }
        }
        Ok(m)
    }

    /// A versão do pacote, conferida.
    pub fn versao(&self) -> Result<Versao, String> {
        match &self.versao_texto {
            None => Err("falta `versao` na seção [pacote] (por exemplo versao = \"0.1.0\")".into()),
            Some(v) => Versao::ler(v).map_err(|e| format!("em `pacote.versao`: {e}")),
        }
    }

    /// O ponto de entrada (`principal.gandr` se o manifesto não disser).
    pub fn entrada(&self) -> &str {
        self.entrada.as_deref().unwrap_or(ENTRADA_PADRAO)
    }

    /// Dependências normais e, se `dev`, as de desenvolvimento.
    pub fn todas(&self, dev: bool) -> impl Iterator<Item = &Dependencia> {
        self.dependencias
            .iter()
            .chain(self.dependencias_dev.iter().filter(move |_| dev))
    }

    pub fn tem_dependencias(&self) -> bool {
        !self.dependencias.is_empty() || !self.dependencias_dev.is_empty()
    }
}

fn ler_dependencias(t: &Toml, secao: &str) -> Result<Vec<Dependencia>, String> {
    let pares = t
        .pares()
        .ok_or_else(|| format!("`{secao}` precisa ser uma tabela, como [{secao}]"))?;
    let mut v = Vec::new();
    for (nome, valor) in pares {
        let ctx = |m: String| format!("na dependência `{nome}`: {m}");
        validar_nome(nome).map_err(ctx)?;
        let origem = match valor {
            Toml::Texto(req) => Origem::Registro(Requisito::ler(req).map_err(ctx)?),
            Toml::Tabela(_) => origem_de_tabela(valor).map_err(ctx)?,
            outro => {
                return Err(ctx(format!(
                    "esperava um texto com a versão (\"^1.0\") ou uma tabela ({{ caminho = \"...\" }}), veio {}",
                    outro.nome_tipo()
                )))
            }
        };
        v.push(Dependencia {
            nome: nome.clone(),
            origem,
        });
    }
    Ok(v)
}

fn origem_de_tabela(t: &Toml) -> Result<Origem, String> {
    const CHAVES: &[&str] = &[
        "versao", "versão", "caminho", "git", "etiqueta", "tag", "commit", "ramo", "branch",
    ];
    for (k, _) in t.pares().unwrap_or(&[]) {
        if !CHAVES.contains(&k.as_str()) {
            return Err(format!(
                "campo desconhecido `{k}`; use versao, caminho, git, etiqueta, commit ou ramo"
            ));
        }
    }
    let texto = |chaves: &[&str]| -> Result<Option<String>, String> {
        match obter(t, chaves) {
            None => Ok(None),
            Some(x) => x
                .texto()
                .map(|s| Some(s.to_string()))
                .ok_or_else(|| format!("`{}` precisa ser um texto", chaves[0])),
        }
    };
    let versao = texto(&["versao", "versão"])?;
    let caminho = texto(&["caminho"])?;
    let git = texto(&["git"])?;
    let etiqueta = texto(&["etiqueta", "tag"])?;
    let commit = texto(&["commit"])?;
    let ramo = texto(&["ramo", "branch"])?;
    let quantas = [caminho.is_some(), git.is_some()]
        .iter()
        .filter(|x| **x)
        .count();
    if quantas > 1 {
        return Err("escolha `caminho` ou `git`, não os dois".into());
    }
    if let Some(c) = caminho {
        if c.trim().is_empty() {
            return Err("`caminho` está vazio".into());
        }
        return Ok(Origem::Caminho(c));
    }
    if let Some(url) = git {
        let refs = [&etiqueta, &commit, &ramo]
            .iter()
            .filter(|x| x.is_some())
            .count();
        if refs > 1 {
            return Err("use só um entre `etiqueta`, `commit` e `ramo`".into());
        }
        let referencia = if let Some(e) = etiqueta {
            RefGit::Etiqueta(e)
        } else if let Some(c) = commit {
            if c.len() < 7 || !c.chars().all(|x| x.is_ascii_hexdigit()) {
                return Err(format!(
                    "`commit` é `{c}`; escreva o código do commit em hexadecimal (pelo menos 7 caracteres)"
                ));
            }
            RefGit::Commit(c.to_lowercase())
        } else if let Some(r) = ramo {
            RefGit::Ramo(r)
        } else {
            RefGit::Padrao
        };
        return Ok(Origem::Git { url, referencia });
    }
    if etiqueta.is_some() || commit.is_some() || ramo.is_some() {
        return Err("`etiqueta`, `commit` e `ramo` só valem junto com `git`".into());
    }
    match versao {
        Some(r) => Ok(Origem::Registro(Requisito::ler(&r)?)),
        None => Err("diga de onde vem o pacote: versao, caminho ou git".into()),
    }
}

// ----- edição do texto do pacote.toml -------------------------------------------------

/// Chave TOML de uma linha `chave = valor` (sem aspas), se a linha for uma.
fn chave_da_linha(linha: &str) -> Option<String> {
    let t = linha.trim_start();
    if t.starts_with('#') || t.starts_with('[') {
        return None;
    }
    let (k, _) = t.split_once('=')?;
    Some(k.trim().trim_matches('"').trim_matches('\'').to_string())
}

/// Nome da tabela de uma linha `[nome]`.
fn cabecalho(linha: &str) -> Option<String> {
    let t = linha.trim();
    let t = t.split('#').next().unwrap_or("").trim();
    if t.starts_with("[[") {
        return Some(t.trim_matches(['[', ']']).trim().to_string());
    }
    let dentro = t.strip_prefix('[')?.strip_suffix(']')?;
    Some(dentro.trim().trim_matches('"').to_string())
}

/// Põe (ou troca) `nome = valor` na seção de dependências do texto de um
/// `pacote.toml`, sem mexer no resto (comentários, `[turma]`, `[testes]`).
/// Se o nome estiver na outra seção de dependências, sai de lá.
pub fn com_dependencia(texto: &str, nome: &str, valor: &str, dev: bool) -> String {
    let (secoes, outras) = if dev {
        (SECOES_DEPENDENCIAS_DEV, SECOES_DEPENDENCIAS)
    } else {
        (SECOES_DEPENDENCIAS, SECOES_DEPENDENCIAS_DEV)
    };
    let texto = sem_dependencia_em(texto, nome, outras).0;
    let mut linhas: Vec<String> = texto.lines().map(str::to_string).collect();
    let nova = format!("{nome} = {valor}");
    let inicio = linhas
        .iter()
        .position(|l| cabecalho(l).is_some_and(|c| secoes.contains(&c.as_str())));
    match inicio {
        None => {
            while linhas.last().is_some_and(|l| l.trim().is_empty()) {
                linhas.pop();
            }
            if !linhas.is_empty() {
                linhas.push(String::new());
            }
            linhas.push(format!("[{}]", secoes[0]));
            linhas.push(nova);
        }
        Some(i) => {
            let fim = (i + 1..linhas.len())
                .find(|&j| cabecalho(&linhas[j]).is_some())
                .unwrap_or(linhas.len());
            if let Some(j) =
                (i + 1..fim).find(|&j| chave_da_linha(&linhas[j]).as_deref() == Some(nome))
            {
                linhas[j] = nova;
            } else {
                // depois da última linha com conteúdo da seção
                let pos = (i + 1..fim)
                    .rev()
                    .find(|&j| !linhas[j].trim().is_empty())
                    .map_or(i + 1, |j| j + 1);
                linhas.insert(pos, nova);
            }
        }
    }
    let mut s = linhas.join("\n");
    s.push('\n');
    s
}

fn sem_dependencia_em(texto: &str, nome: &str, secoes: &[&str]) -> (String, bool) {
    let mut dentro = false;
    let mut tirou = false;
    let mut saida = String::new();
    for linha in texto.split_inclusive('\n') {
        if let Some(c) = cabecalho(linha) {
            dentro = secoes.contains(&c.as_str());
        } else if dentro && chave_da_linha(linha).as_deref() == Some(nome) {
            tirou = true;
            continue;
        }
        saida.push_str(linha);
    }
    (saida, tirou)
}

/// Tira `nome` das seções de dependências. Devolve o texto novo e se achou.
pub fn sem_dependencia(texto: &str, nome: &str) -> (String, bool) {
    let todas: Vec<&str> = SECOES_DEPENDENCIAS
        .iter()
        .chain(SECOES_DEPENDENCIAS_DEV)
        .copied()
        .collect();
    sem_dependencia_em(texto, nome, &todas)
}

#[cfg(test)]
mod testes {
    use super::*;

    const COMPLETO: &str = r#"
[pacote]
nome = "meu-app"
versao = "0.2.0"
descricao = "Um app"
autores = ["Ana"]
licença = "MIT"
entrada = "fonte/app.gandr"
nível = "poo"

[turma]
nome = "A"

[dependencias]
texto-util = "^1.0"
geo = { caminho = "../geo" }
graf = { git = "https://github.com/ana/graf", etiqueta = "v1.0.0" }
mat = { git = "https://github.com/ana/mat", commit = "3F2A9C1D" }
ram = { git = "https://github.com/ana/ram", ramo = "principal" }

[dependencias-dev]
afirmacoes = "~0.3"
"#;

    #[test]
    fn le_o_manifesto_completo() {
        let m = Manifesto::de_texto(COMPLETO).unwrap();
        assert_eq!(m.nome.as_deref(), Some("meu-app"));
        assert_eq!(m.versao().unwrap().to_string(), "0.2.0");
        assert_eq!(m.licenca.as_deref(), Some("MIT"));
        assert_eq!(m.entrada(), "fonte/app.gandr");
        assert_eq!(m.nivel.as_deref(), Some("poo"));
        assert_eq!(m.autores, vec!["Ana"]);
        let nomes: Vec<&str> = m.dependencias.iter().map(|d| d.nome.as_str()).collect();
        assert_eq!(nomes, ["texto-util", "geo", "graf", "mat", "ram"]);
        assert!(matches!(&m.dependencias[0].origem, Origem::Registro(r) if r.texto() == "^1.0"));
        assert_eq!(m.dependencias[1].origem, Origem::Caminho("../geo".into()));
        assert_eq!(
            m.dependencias[3].origem,
            Origem::Git {
                url: "https://github.com/ana/mat".into(),
                referencia: RefGit::Commit("3f2a9c1d".into())
            }
        );
        assert_eq!(m.dependencias_dev.len(), 1);
        assert_eq!(m.todas(false).count(), 5);
        assert_eq!(m.todas(true).count(), 6);
        // ida e volta do valor TOML de cada origem
        for d in &m.dependencias {
            let t = format!("[dependencias]\nx = {}\n", d.origem.para_toml());
            let de_novo = Manifesto::de_texto(&t).unwrap();
            assert_eq!(de_novo.dependencias[0].origem, d.origem, "{t}");
        }
    }

    #[test]
    fn manifesto_de_turma_sem_pacote_continua_valendo() {
        let m = Manifesto::de_texto("[turma]\nnome = \"A\"\n[testes]\npastas = [\"t\"]\n").unwrap();
        assert!(!m.tem_dependencias());
        assert_eq!(m.entrada(), ENTRADA_PADRAO);
        assert!(m.versao().is_err());
    }

    #[test]
    fn recusa_dependencias_mal_escritas() {
        let erro = |t: &str| Manifesto::de_texto(t).unwrap_err();
        assert!(erro("[dependencias]\nCores = \"1.0\"").contains("nome de pacote"));
        assert!(erro("[dependencias]\nx = \"^a\"").contains("inválido"));
        assert!(erro("[dependencias]\nx = 3").contains("veio inteiro"));
        assert!(
            erro("[dependencias]\nx = { caminho = \"a\", git = \"b\" }").contains("não os dois")
        );
        assert!(erro(
            "[dependencias]\nx = { git = \"b\", etiqueta = \"v1\", commit = \"abcdef0\" }"
        )
        .contains("só um"));
        assert!(
            erro("[dependencias]\nx = { git = \"b\", commit = \"xyz\" }").contains("hexadecimal")
        );
        assert!(erro("[dependencias]\nx = { etiqueta = \"v1\" }").contains("junto com `git`"));
        assert!(erro("[dependencias]\nx = { url = \"v1\" }").contains("campo desconhecido"));
        assert!(erro("[dependencias]\nx = {}").contains("de onde vem"));
        assert!(
            erro("[dependencias]\nx = \"1\"\n[dependencias-dev]\nx = \"1\"").contains("só em uma")
        );
        assert!(erro("[pacote]\nentrada = \"../fora.gandr\"").contains("dentro da pasta"));
        assert!(validar_nome("texto-util_2").is_ok());
        assert!(validar_nome("2x").is_err());
        assert!(validar_nome("Cores").is_err());
    }

    #[test]
    fn edita_o_texto_sem_mexer_no_resto() {
        let base = "# minha turma\n[pacote]\nnome = \"a\"\n\n[testes]\npastas = [\"t\"]\n";
        let t = com_dependencia(base, "cores", "\"^1.0\"", false);
        assert_eq!(
            t,
            "# minha turma\n[pacote]\nnome = \"a\"\n\n[testes]\npastas = [\"t\"]\n\n[dependencias]\ncores = \"^1.0\"\n"
        );
        let t = com_dependencia(&t, "geo", "{ caminho = \"../geo\" }", false);
        assert!(t.ends_with("[dependencias]\ncores = \"^1.0\"\ngeo = { caminho = \"../geo\" }\n"));
        // troca a versão no mesmo lugar
        let t = com_dependencia(&t, "cores", "\"^2.0\"", false);
        assert!(t.contains("cores = \"^2.0\"\ngeo"));
        // passa para dev
        let t = com_dependencia(&t, "cores", "\"^2.0\"", true);
        assert!(t.contains("[dependencias]\ngeo"));
        assert!(t.ends_with("[dependencias-dev]\ncores = \"^2.0\"\n"));
        let m = Manifesto::de_texto(&t).unwrap();
        assert_eq!(m.dependencias.len(), 1);
        assert_eq!(m.dependencias_dev.len(), 1);
        let (t, achou) = sem_dependencia(&t, "cores");
        assert!(achou);
        assert!(!t.contains("cores"));
        assert!(t.contains("[testes]\npastas"));
        assert!(!sem_dependencia(&t, "nada").1);
        // seção no meio do arquivo: a linha entra antes da próxima seção
        let meio = "[dependencias]\na = \"1.0.0\"\n\n[testes]\npastas = []\n";
        let t = com_dependencia(meio, "b", "\"^1\"", false);
        assert_eq!(
            t,
            "[dependencias]\na = \"1.0.0\"\nb = \"^1\"\n\n[testes]\npastas = []\n"
        );
    }
}
