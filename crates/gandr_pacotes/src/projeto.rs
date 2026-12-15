//! As operações sobre um projeto: instalar, adicionar, remover, atualizar,
//! mostrar a árvore, empacotar e publicar.
//!
//! Onde ficam as coisas:
//!
//! - `~/.gandr/` (a "casa"; `GANDR_CASA` troca a pasta): no Windows,
//!   `%USERPROFILE%\.gandr`.
//! - `~/.gandr/pacotes/<nome>/<versão>/`: pacotes do registro, já abertos.
//! - `~/.gandr/git/repos/`: cópias espelho dos repositórios Git.
//! - `~/.gandr/git/pacotes/<nome>/<commit>/`: o conteúdo de cada commit usado.
//! - `~/.gandr/registros/`: cópias dos registros remotos.
//! - `~/.gandr/config.toml`: `registro = "endereço"` troca o registro padrão.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Component, Path, PathBuf};

use crate::arquivo::{self, Arquivos};
use crate::git::Git;
use crate::manifesto::{self, Dependencia, Manifesto, Origem};
use crate::registro::{self, FonteVersao, Registro, VersaoIndice};
use crate::resolver::{self, Candidato, Fonte, Pedido};
use crate::trava::{OrigemTravada, Trava, Travado, NOME_ARQUIVO};
use crate::versao::{Requisito, Versao};

/// Nome do arquivo que marca um pacote aberto no cache (guarda a soma).
const MARCA: &str = ".gandr-soma";

/// A pasta de dados do Gandr.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Casa {
    pub raiz: PathBuf,
}

impl Casa {
    /// `GANDR_CASA`, ou `.gandr` na pasta do usuário.
    pub fn detectar() -> Casa {
        let raiz = std::env::var_os("GANDR_CASA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".gandr")))
            .or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join(".gandr")))
            .unwrap_or_else(|| PathBuf::from(".gandr"));
        Casa { raiz }
    }

    pub fn pasta_pacote(&self, nome: &str, versao: &Versao) -> PathBuf {
        self.raiz
            .join("pacotes")
            .join(nome)
            .join(versao.to_string())
    }

    pub fn pasta_git(&self, nome: &str, commit: &str) -> PathBuf {
        self.raiz
            .join("git")
            .join("pacotes")
            .join(nome)
            .join(commit)
    }

    pub fn git(&self) -> Git {
        Git::novo(&self.raiz)
    }

    /// O registro configurado: `GANDR_REGISTRO`, a chave `registro` de
    /// `~/.gandr/config.toml` ou o [`registro::REGISTRO_PADRAO`].
    pub fn endereco_registro(&self) -> String {
        if let Some(r) = std::env::var_os("GANDR_REGISTRO").filter(|r| !r.is_empty()) {
            return r.to_string_lossy().to_string();
        }
        std::fs::read_to_string(self.raiz.join("config.toml"))
            .ok()
            .and_then(|t| crate::toml::ler(&t).ok())
            .and_then(|t| {
                t.obter("registro")
                    .and_then(|r| r.texto().map(str::to_string))
            })
            .unwrap_or_else(|| registro::REGISTRO_PADRAO.to_string())
    }
}

/// Normaliza `a/./b` e `a/x/../b` sem tocar no disco.
pub fn normalizar(p: &Path) -> PathBuf {
    let mut r = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                if !r.pop() {
                    r.push("..");
                }
            }
            c => r.push(c),
        }
    }
    r
}

/// Caminho de `para` visto de `de` (os dois absolutos e normalizados).
pub fn relativo(de: &Path, para: &Path) -> String {
    let a: Vec<Component> = de.components().collect();
    let b: Vec<Component> = para.components().collect();
    let comum = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let mut partes: Vec<String> = vec!["..".to_string(); a.len() - comum];
    partes.extend(
        b[comum..]
            .iter()
            .map(|c| c.as_os_str().to_string_lossy().to_string()),
    );
    if partes.is_empty() {
        ".".into()
    } else {
        partes.join("/")
    }
}

fn absoluto(p: &Path) -> PathBuf {
    let p = std::fs::canonicalize(p).unwrap_or_else(|_| {
        std::env::current_dir()
            .map(|d| d.join(p))
            .unwrap_or_else(|_| p.to_path_buf())
    });
    normalizar(&p)
}

/// Onde está, no disco, um pacote da trava.
pub fn pasta_do_travado(casa: &Casa, projeto: &Path, t: &Travado) -> PathBuf {
    match &t.origem {
        OrigemTravada::Registro => casa.pasta_pacote(&t.nome, &t.versao),
        OrigemTravada::Caminho(c) => normalizar(&projeto.join(c)),
        OrigemTravada::Git { commit, .. } => casa.pasta_git(&t.nome, commit),
    }
}

/// Lê o `pacote.toml` de uma pasta.
/// "(pedida pelo projeto)" ou "(pedida por cores 1.0.0)".
fn pedida_por(quem: &str) -> String {
    match quem.strip_prefix("o ") {
        Some(resto) => format!("(pedida pelo {resto})"),
        None => format!("(pedida por {quem})"),
    }
}

pub fn ler_manifesto(pasta: &Path) -> Result<(Manifesto, String), String> {
    let arq = pasta.join("pacote.toml");
    let texto = std::fs::read_to_string(&arq).map_err(|_| {
        format!(
            "não achei {}; crie um com `gandr pacote novo <nome>` ou `gandr novo projeto <pasta>`",
            arq.display()
        )
    })?;
    let m = Manifesto::de_texto(&texto).map_err(|e| format!("{}: {e}", arq.display()))?;
    Ok((m, texto))
}

/// Lê a `pacote.trava` de uma pasta (vazia se não houver).
pub fn ler_trava(pasta: &Path) -> Result<Trava, String> {
    match std::fs::read_to_string(pasta.join(NOME_ARQUIVO)) {
        Ok(t) => Trava::de_texto(&t).map_err(|e| format!("pacote.trava inválida: {e}")),
        Err(_) => Ok(Trava::default()),
    }
}

/// O pacote do registro já está aberto no cache com esta soma?
fn no_cache(pasta: &Path, soma: &str) -> bool {
    std::fs::read_to_string(pasta.join(MARCA)).is_ok_and(|s| s.trim() == soma)
}

/// Grava os arquivos de um pacote numa pasta do cache (troca o que havia).
fn guardar(pasta: &Path, arquivos: &Arquivos, soma: &str) -> Result<(), String> {
    let temporaria = pasta.with_extension("parcial");
    let _ = std::fs::remove_dir_all(&temporaria);
    arquivo::gravar_em(&temporaria, arquivos)?;
    std::fs::write(temporaria.join(MARCA), soma).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_dir_all(pasta);
    if let Some(pai) = pasta.parent() {
        std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
    }
    std::fs::rename(&temporaria, pasta)
        .map_err(|e| format!("não consegui gravar {}: {e}", pasta.display()))
}

/// O que atualizar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Atualizar {
    /// Nada: a trava manda (só resolve o que mudou no manifesto).
    Nada,
    Todos,
    Alguns(Vec<String>),
}

impl Atualizar {
    fn inclui(&self, nome: &str) -> bool {
        match self {
            Atualizar::Nada => false,
            Atualizar::Todos => true,
            Atualizar::Alguns(v) => v.iter().any(|n| n == nome),
        }
    }
}

/// O resultado de uma instalação.
#[derive(Debug, Clone)]
pub struct Instalacao {
    pub trava: Trava,
    /// A trava mudou (e foi gravada).
    pub mudou: bool,
    /// Uma linha por pacote baixado ou aberto agora.
    pub baixados: Vec<String>,
}

/// Uma dependência de caminho ou do Git, já lida.
#[derive(Debug, Clone)]
struct Fixo {
    nome: String,
    versao: Versao,
    origem: OrigemTravada,
    soma: Option<String>,
    manifesto: Manifesto,
    pasta: PathBuf,
}

struct FonteProjeto<'a> {
    fixos: &'a BTreeMap<String, Fixo>,
    casa: &'a Casa,
    atualizar_registro: bool,
    registro: Option<Registro>,
    indice: HashMap<String, Vec<VersaoIndice>>,
}

impl FonteProjeto<'_> {
    fn registro(&mut self) -> Result<&Registro, String> {
        if self.registro.is_none() {
            let endereco = self.casa.endereco_registro();
            let r = Registro::abrir(&endereco, &self.casa.raiz, self.atualizar_registro)
                .map_err(|e| format!("não consegui abrir o registro {endereco}: {e}"))?;
            self.registro = Some(r);
        }
        Ok(self.registro.as_ref().unwrap())
    }
}

impl Fonte for FonteProjeto<'_> {
    fn versoes(&mut self, nome: &str) -> Result<Vec<Candidato>, String> {
        if let Some(f) = self.fixos.get(nome) {
            return Ok(vec![Candidato {
                versao: f.versao.clone(),
                dependencias: f
                    .manifesto
                    .dependencias
                    .iter()
                    .filter_map(|d| match &d.origem {
                        Origem::Registro(r) => Some((d.nome.clone(), r.clone())),
                        _ => None,
                    })
                    .collect(),
                retirada: false,
            }]);
        }
        let versoes = self.registro()?.versoes(nome)?;
        let candidatos = versoes
            .iter()
            .map(|v| Candidato {
                versao: v.versao.clone(),
                dependencias: v.dependencias.clone(),
                retirada: v.retirada,
            })
            .collect();
        self.indice.insert(nome.to_string(), versoes);
        Ok(candidatos)
    }
}

/// Lê as dependências de caminho e do Git (e as delas), que não passam pela
/// resolução: cada uma tem uma versão só.
fn ler_fixos(
    projeto: &Path,
    manifesto: &Manifesto,
    trava: &Trava,
    casa: &Casa,
    atualizar: &Atualizar,
) -> Result<BTreeMap<String, Fixo>, String> {
    let mut fixos: BTreeMap<String, Fixo> = BTreeMap::new();
    let mut fila: Vec<(PathBuf, Dependencia, String)> = manifesto
        .todas(true)
        .map(|d| (projeto.to_path_buf(), d.clone(), "o projeto".to_string()))
        .collect();
    let git = casa.git();
    while let Some((dono, dep, quem)) = fila.pop() {
        let fixo = match &dep.origem {
            Origem::Registro(_) => continue,
            Origem::Caminho(c) => {
                let pasta = normalizar(&dono.join(c));
                let (m, _) = ler_manifesto(&pasta).map_err(|e| {
                    format!(
                        "a dependência `{}` {} aponta para {}: {e}",
                        dep.nome,
                        pedida_por(&quem),
                        pasta.display()
                    )
                })?;
                let versao = match &m.versao_texto {
                    Some(_) => m
                        .versao()
                        .map_err(|e| format!("{}: {e}", pasta.display()))?,
                    None => Versao::nova(0, 0, 0),
                };
                Fixo {
                    nome: dep.nome.clone(),
                    versao,
                    origem: OrigemTravada::Caminho(relativo(projeto, &pasta)),
                    soma: None,
                    manifesto: m,
                    pasta,
                }
            }
            Origem::Git { url, referencia } => {
                let travado = trava.obter(&dep.nome).and_then(|t| match &t.origem {
                    OrigemTravada::Git { url: u, commit } if u == url => Some(commit.clone()),
                    _ => None,
                });
                let commit_pedido = match referencia {
                    manifesto::RefGit::Commit(c) => Some(c.clone()),
                    _ => None,
                };
                let usar_trava = travado.filter(|c| {
                    !atualizar.inclui(&dep.nome)
                        && commit_pedido.as_ref().is_none_or(|p| c.starts_with(p))
                });
                let commit = match usar_trava {
                    Some(c) => c,
                    None => git.commit(url, referencia, atualizar.inclui(&dep.nome))?.1,
                };
                let pasta = casa.pasta_git(&dep.nome, &commit);
                let arquivos = if pasta.join(MARCA).exists() {
                    None
                } else {
                    let espelho = match git.commit_guardado(url, &commit) {
                        Some(e) => e,
                        None => git.commit(url, referencia, true)?.0,
                    };
                    Some(git.arquivos(&espelho, &commit)?)
                };
                let soma = match &arquivos {
                    Some(a) => {
                        let s = arquivo::soma_do_conteudo(a);
                        guardar(&pasta, a, &s)?;
                        s
                    }
                    None => std::fs::read_to_string(pasta.join(MARCA))
                        .map_err(|e| e.to_string())?
                        .trim()
                        .to_string(),
                };
                let (m, _) = ler_manifesto(&pasta).map_err(|_| {
                    format!(
                        "o repositório {url} ({}) não tem pacote.toml na raiz; não é um pacote Gandr",
                        referencia.descricao()
                    )
                })?;
                let versao = m.versao().map_err(|e| format!("{url}: {e}"))?;
                Fixo {
                    nome: dep.nome.clone(),
                    versao,
                    origem: OrigemTravada::Git {
                        url: url.clone(),
                        commit,
                    },
                    soma: Some(soma),
                    manifesto: m,
                    pasta,
                }
            }
        };
        if let Some(nome_real) = &fixo.manifesto.nome {
            if nome_real != &dep.nome {
                return Err(format!(
                    "a dependência `{}` {} é o pacote `{nome_real}`; use o mesmo nome no pacote.toml",
                    dep.nome,
                    pedida_por(&quem)
                ));
            }
        }
        if let Some(outro) = fixos.get(&dep.nome) {
            if outro.origem != fixo.origem {
                return Err(format!(
                    "`{}` vem de dois lugares diferentes ({} e {}); escolha um",
                    dep.nome,
                    descrever_origem(&outro.origem),
                    descrever_origem(&fixo.origem)
                ));
            }
            continue;
        }
        let quem_novo = format!("{} {}", fixo.nome, fixo.versao);
        for d in &fixo.manifesto.dependencias {
            fila.push((fixo.pasta.clone(), d.clone(), quem_novo.clone()));
        }
        fixos.insert(dep.nome.clone(), fixo);
    }
    Ok(fixos)
}

fn descrever_origem(o: &OrigemTravada) -> String {
    match o {
        OrigemTravada::Registro => "o registro".into(),
        OrigemTravada::Caminho(c) => format!("a pasta {c}"),
        OrigemTravada::Git { url, commit } => {
            format!("{url} no commit {}", &commit[..commit.len().min(12)])
        }
    }
}

/// A trava atual já atende ao manifesto, e está tudo no cache? Devolve a
/// trava só com os pacotes alcançáveis (para `remover` não deixar sobras).
fn trava_basta(projeto: &Path, manifesto: &Manifesto, trava: &Trava, casa: &Casa) -> Option<Trava> {
    let mut alcancados: BTreeSet<String> = BTreeSet::new();
    let mut fila: Vec<(PathBuf, Dependencia)> = manifesto
        .todas(true)
        .map(|d| (projeto.to_path_buf(), d.clone()))
        .collect();
    while let Some((dono, d)) = fila.pop() {
        let do_projeto = dono == projeto;
        let t = trava.obter(&d.nome)?;
        let ok = match (&d.origem, &t.origem) {
            (Origem::Registro(r), OrigemTravada::Registro) => r.aceita(&t.versao),
            (Origem::Caminho(c), OrigemTravada::Caminho(tc)) => {
                relativo(projeto, &normalizar(&dono.join(c))) == *tc
            }
            (Origem::Git { url, referencia }, OrigemTravada::Git { url: u, commit }) => {
                url == u
                    && match referencia {
                        manifesto::RefGit::Commit(c) => commit.starts_with(c.as_str()),
                        _ => true,
                    }
            }
            // um pacote pede pelo registro o que o projeto trouxe de uma pasta ou do Git
            (Origem::Registro(r), _) => !do_projeto && r.aceita(&t.versao),
            _ => false,
        };
        if !ok {
            return None;
        }
        if !alcancados.insert(d.nome.clone()) {
            continue;
        }
        let pasta = pasta_do_travado(casa, projeto, t);
        match &t.origem {
            OrigemTravada::Registro | OrigemTravada::Git { .. } => {
                if !no_cache(&pasta, t.soma.as_deref()?) {
                    return None;
                }
            }
            OrigemTravada::Caminho(_) => {}
        }
        // as dependências do pacote, como o manifesto dele diz hoje
        let (m, _) = ler_manifesto(&pasta).ok()?;
        if let OrigemTravada::Caminho(_) = t.origem {
            let v = m.versao().unwrap_or(Versao::nova(0, 0, 0));
            if v != t.versao {
                return None;
            }
        }
        let mut nomes: Vec<String> = m.dependencias.iter().map(|x| x.nome.clone()).collect();
        nomes.sort();
        let mut travados = t.dependencias.clone();
        travados.sort();
        if nomes != travados {
            return None;
        }
        for x in &m.dependencias {
            fila.push((pasta.clone(), x.clone()));
        }
    }
    Some(Trava {
        pacotes: trava
            .pacotes
            .iter()
            .filter(|p| alcancados.contains(&p.nome))
            .cloned()
            .collect(),
    })
}

/// Resolve as dependências do projeto, baixa o que faltar para o cache e
/// grava a trava. Com `congelado`, falha se a trava precisar mudar (para a
/// integração contínua).
pub fn instalar(
    projeto: &Path,
    casa: &Casa,
    atualizar: &Atualizar,
    congelado: bool,
) -> Result<Instalacao, String> {
    let projeto = absoluto(projeto);
    let (manifesto, _) = ler_manifesto(&projeto)?;
    let antiga = ler_trava(&projeto)?;
    let texto_antigo = std::fs::read_to_string(projeto.join(NOME_ARQUIVO)).ok();
    let mut baixados = Vec::new();
    let basta = trava_basta(&projeto, &manifesto, &antiga, casa);
    const CONGELADO: &str = "a pacote.trava precisa mudar para atender ao pacote.toml, mas --congelado não deixa; rode `gandr pacote instalar` e guarde a trava nova";
    if congelado && basta.is_none() {
        // sem a trava ou o cache completos, ao menos cada dependência direta
        // tem de estar na trava, com uma versão que o pacote.toml aceita
        let faltando = manifesto.todas(true).find(|d| match antiga.obter(&d.nome) {
            None => true,
            Some(t) => match (&d.origem, &t.origem) {
                (Origem::Registro(r), OrigemTravada::Registro) => !r.aceita(&t.versao),
                (Origem::Caminho(_), OrigemTravada::Caminho(_)) => false,
                (Origem::Git { .. }, OrigemTravada::Git { .. }) => false,
                _ => true,
            },
        });
        if let Some(d) = faltando {
            return Err(format!("{CONGELADO} (`{}` não bate com a trava)", d.nome));
        }
    }
    let nova = match (atualizar, basta) {
        (Atualizar::Nada, Some(t)) => t,
        _ => resolver_e_baixar(
            &projeto,
            &manifesto,
            &antiga,
            casa,
            atualizar,
            &mut baixados,
        )?,
    };
    let texto = nova.para_texto();
    let vazia_antes = texto_antigo.is_none() && nova.pacotes.is_empty();
    let mudou = !vazia_antes && texto_antigo.as_deref() != Some(texto.as_str());
    if mudou {
        if congelado {
            return Err(CONGELADO.into());
        }
        std::fs::write(projeto.join(NOME_ARQUIVO), &texto)
            .map_err(|e| format!("não consegui gravar a pacote.trava: {e}"))?;
    }
    Ok(Instalacao {
        trava: nova,
        mudou,
        baixados,
    })
}

fn resolver_e_baixar(
    projeto: &Path,
    manifesto: &Manifesto,
    antiga: &Trava,
    casa: &Casa,
    atualizar: &Atualizar,
    baixados: &mut Vec<String>,
) -> Result<Trava, String> {
    let fixos = ler_fixos(projeto, manifesto, antiga, casa, atualizar)?;
    let mut pedidos: Vec<Pedido> = Vec::new();
    for d in manifesto.todas(true) {
        let requisito = match &d.origem {
            Origem::Registro(r) => r.clone(),
            _ => match fixos.get(&d.nome) {
                Some(f) => Requisito::ler(&format!("={}", f.versao)).map_err(|e| e.to_string())?,
                None => continue,
            },
        };
        pedidos.push(Pedido {
            nome: d.nome.clone(),
            requisito,
            quem: "o projeto".into(),
        });
    }
    let preferidas: HashMap<String, Versao> = antiga
        .pacotes
        .iter()
        .filter(|p| !atualizar.inclui(&p.nome))
        .map(|p| (p.nome.clone(), p.versao.clone()))
        .collect();
    let mut fonte = FonteProjeto {
        fixos: &fixos,
        casa,
        atualizar_registro: *atualizar != Atualizar::Nada,
        registro: None,
        indice: HashMap::new(),
    };
    let solucao =
        resolver::resolver(pedidos, &mut fonte, &preferidas).map_err(|f| f.to_string())?;
    let git = casa.git();
    let mut nova = Trava::default();
    for (nome, cand) in &solucao {
        if let Some(f) = fixos.get(nome) {
            nova.pacotes.push(Travado {
                nome: nome.clone(),
                versao: f.versao.clone(),
                origem: f.origem.clone(),
                soma: f.soma.clone(),
                dependencias: f
                    .manifesto
                    .dependencias
                    .iter()
                    .map(|d| d.nome.clone())
                    .collect(),
            });
            continue;
        }
        let vi = fonte
            .indice
            .get(nome)
            .and_then(|v| v.iter().find(|x| x.versao == cand.versao))
            .cloned()
            .ok_or_else(|| format!("o índice não tem {nome} {}", cand.versao))?;
        if let Some(t) = antiga.obter(nome) {
            if t.versao == vi.versao && t.origem == OrigemTravada::Registro {
                if let Some(s) = &t.soma {
                    if s != &vi.soma {
                        return Err(format!(
                            "a soma de {nome} {} na pacote.trava não confere com a do registro; a versão publicada pode ter sido trocada (confira antes de apagar a trava)",
                            vi.versao
                        ));
                    }
                }
            }
        }
        let pasta = casa.pasta_pacote(nome, &vi.versao);
        if !no_cache(&pasta, &vi.soma) {
            let registro = fonte.registro()?;
            let arquivos = registro.baixar(nome, &vi, &git)?;
            guardar(&pasta, &arquivos, &vi.soma)?;
            baixados.push(format!("{nome} {}", vi.versao));
        }
        nova.pacotes.push(Travado {
            nome: nome.clone(),
            versao: vi.versao.clone(),
            origem: OrigemTravada::Registro,
            soma: Some(vi.soma.clone()),
            dependencias: vi.dependencias.iter().map(|(n, _)| n.clone()).collect(),
        });
    }
    Ok(nova)
}

/// Lê `nome@versão`: o requisito, se veio. Uma versão completa vira `^versão`.
pub fn ler_nome_e_versao(texto: &str) -> Result<(String, Option<Requisito>), String> {
    let (nome, req) = match texto.split_once('@') {
        Some((n, r)) => (n, Some(r)),
        None => (texto, None),
    };
    manifesto::validar_nome(nome)?;
    let req = match req {
        None => None,
        Some(r) => Some(match Versao::ler(r) {
            Ok(v) => Requisito::compativel(&v),
            Err(_) => Requisito::ler(r)?,
        }),
    };
    Ok((nome.to_string(), req))
}

/// Põe uma dependência no `pacote.toml` e instala. Sem origem, usa a versão
/// mais nova do registro. Se a instalação falhar, o arquivo volta ao que era.
pub fn adicionar(
    projeto: &Path,
    casa: &Casa,
    nome: &str,
    origem: Option<Origem>,
    dev: bool,
) -> Result<(String, Instalacao), String> {
    manifesto::validar_nome(nome)?;
    let projeto = absoluto(projeto);
    let (_, texto) = ler_manifesto(&projeto)?;
    let origem = match origem {
        Some(o) => o,
        None => {
            let endereco = casa.endereco_registro();
            let r = Registro::abrir(&endereco, &casa.raiz, true)
                .map_err(|e| format!("não consegui abrir o registro {endereco}: {e}"))?;
            let mais_nova = r
                .versoes(nome)?
                .into_iter()
                .filter(|v| !v.retirada && !v.versao.eh_pre())
                .map(|v| v.versao)
                .max()
                .ok_or_else(|| {
                    format!(
                        "o pacote `{nome}` não está no registro {endereco}; confira o nome com `gandr pacote buscar`"
                    )
                })?;
            Origem::Registro(Requisito::compativel(&mais_nova))
        }
    };
    let novo = manifesto::com_dependencia(&texto, nome, &origem.para_toml(), dev);
    Manifesto::de_texto(&novo)?;
    trocar_e_instalar(
        &projeto,
        casa,
        &texto,
        &novo,
        &Atualizar::Alguns(vec![nome.into()]),
    )
    .map(|i| (format!("{nome} = {}", origem.para_toml()), i))
}

/// Tira uma dependência do `pacote.toml` e atualiza a trava.
pub fn remover(projeto: &Path, casa: &Casa, nome: &str) -> Result<Instalacao, String> {
    let projeto = absoluto(projeto);
    let (_, texto) = ler_manifesto(&projeto)?;
    let (novo, achou) = manifesto::sem_dependencia(&texto, nome);
    if !achou {
        return Err(format!("`{nome}` não é uma dependência deste projeto"));
    }
    trocar_e_instalar(&projeto, casa, &texto, &novo, &Atualizar::Nada)
}

fn trocar_e_instalar(
    projeto: &Path,
    casa: &Casa,
    antigo: &str,
    novo: &str,
    atualizar: &Atualizar,
) -> Result<Instalacao, String> {
    let arq = projeto.join("pacote.toml");
    let trava_antiga = std::fs::read(projeto.join(NOME_ARQUIVO)).ok();
    std::fs::write(&arq, novo)
        .map_err(|e| format!("não consegui gravar {}: {e}", arq.display()))?;
    match instalar(projeto, casa, atualizar, false) {
        Ok(i) => Ok(i),
        Err(e) => {
            let _ = std::fs::write(&arq, antigo);
            match trava_antiga {
                Some(t) => {
                    let _ = std::fs::write(projeto.join(NOME_ARQUIVO), t);
                }
                None => {
                    let _ = std::fs::remove_file(projeto.join(NOME_ARQUIVO));
                }
            }
            Err(e)
        }
    }
}

/// A árvore de dependências do projeto, a partir do manifesto e da trava.
pub fn arvore(projeto: &Path) -> Result<String, String> {
    let projeto = absoluto(projeto);
    let (m, _) = ler_manifesto(&projeto)?;
    let mut trava = ler_trava(&projeto)?;
    completar_caminhos(&projeto, &projeto, &m, &mut trava);
    let nome = m.nome.clone().unwrap_or_else(|| {
        projeto
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "projeto".into())
    });
    let mut s = match &m.versao_texto {
        Some(v) => format!("{nome} {v}\n"),
        None => format!("{nome}\n"),
    };
    let raizes: Vec<(String, bool)> = m
        .dependencias
        .iter()
        .map(|d| (d.nome.clone(), false))
        .chain(m.dependencias_dev.iter().map(|d| (d.nome.clone(), true)))
        .collect();
    let mut mostrados = BTreeSet::new();
    let n = raizes.len();
    for (i, (dep, dev)) in raizes.iter().enumerate() {
        galho(&trava, dep, *dev, "", i + 1 == n, &mut mostrados, &mut s);
    }
    if n == 0 {
        s.push_str("(sem dependências)\n");
    }
    Ok(s)
}

/// Põe na trava (só para mostrar) as dependências de caminho que ela ainda
/// não tem: essas não precisam ser instaladas.
fn completar_caminhos(projeto: &Path, dono: &Path, m: &Manifesto, trava: &mut Trava) {
    for d in m.todas(dono == projeto) {
        let Origem::Caminho(c) = &d.origem else {
            continue;
        };
        if trava.obter(&d.nome).is_some() {
            continue;
        }
        let pasta = normalizar(&dono.join(c));
        let Ok((dm, _)) = ler_manifesto(&pasta) else {
            continue;
        };
        trava.pacotes.push(Travado {
            nome: d.nome.clone(),
            versao: dm.versao().unwrap_or(Versao::nova(0, 0, 0)),
            origem: OrigemTravada::Caminho(relativo(projeto, &pasta)),
            soma: None,
            dependencias: dm.dependencias.iter().map(|x| x.nome.clone()).collect(),
        });
        completar_caminhos(projeto, &pasta, &dm, trava);
    }
}

fn galho(
    trava: &Trava,
    nome: &str,
    dev: bool,
    prefixo: &str,
    ultimo: bool,
    mostrados: &mut BTreeSet<String>,
    s: &mut String,
) {
    let marca = if ultimo { "└── " } else { "├── " };
    let dev_txt = if dev { " (dev)" } else { "" };
    let Some(t) = trava.obter(nome) else {
        s.push_str(&format!(
            "{prefixo}{marca}{nome}{dev_txt} (não instalado: rode `gandr pacote instalar`)\n"
        ));
        return;
    };
    let origem = match &t.origem {
        OrigemTravada::Registro => String::new(),
        OrigemTravada::Caminho(c) => format!(" (caminho {c})"),
        OrigemTravada::Git { url, commit } => {
            format!(" (git {url} @ {})", &commit[..commit.len().min(7)])
        }
    };
    let repetido = !mostrados.insert(nome.to_string());
    let rep = if repetido && !t.dependencias.is_empty() {
        " (*)"
    } else {
        ""
    };
    s.push_str(&format!(
        "{prefixo}{marca}{nome} {}{origem}{dev_txt}{rep}\n",
        t.versao
    ));
    if repetido {
        return;
    }
    let novo_prefixo = format!("{prefixo}{}", if ultimo { "    " } else { "│   " });
    let n = t.dependencias.len();
    for (i, d) in t.dependencias.iter().enumerate() {
        galho(trava, d, false, &novo_prefixo, i + 1 == n, mostrados, s);
    }
}

/// Um pacote pronto para o registro.
#[derive(Debug, Clone)]
pub struct Empacotado {
    pub nome: String,
    pub versao: Versao,
    pub arquivos: Arquivos,
    pub tar_gz: Vec<u8>,
    /// A entrada do índice (com `arquivo` apontando para o lugar padrão).
    pub indice: VersaoIndice,
}

/// Confere o pacote da pasta e monta o arquivo e a entrada do índice.
pub fn empacotar(pasta: &Path) -> Result<Empacotado, String> {
    let pasta = absoluto(pasta);
    let (m, _) = ler_manifesto(&pasta)?;
    let nome = m
        .nome
        .clone()
        .ok_or("falta `nome` na seção [pacote] do pacote.toml")?;
    manifesto::validar_nome(&nome)?;
    let versao = m.versao()?;
    let mut dependencias = Vec::new();
    for d in &m.dependencias {
        match &d.origem {
            Origem::Registro(r) => dependencias.push((d.nome.clone(), r.clone())),
            outra => {
                return Err(format!(
                    "a dependência `{}` vem de {}; um pacote do registro só pode depender de outros pacotes do registro",
                    d.nome,
                    outra.descricao()
                ))
            }
        }
    }
    let arquivos = arquivo::ler_pasta(&pasta)?;
    let entrada = m.entrada();
    if !arquivos.iter().any(|(r, _)| r == entrada) {
        return Err(format!(
            "o ponto de entrada `{entrada}` não existe na pasta do pacote (mude `entrada` no pacote.toml)"
        ));
    }
    let soma = arquivo::soma_do_conteudo(&arquivos);
    let tar_gz = arquivo::tar_gz(&arquivos);
    let indice = VersaoIndice {
        versao: versao.clone(),
        soma,
        descricao: m.descricao.clone(),
        dependencias,
        fonte: FonteVersao::Arquivo(registro::caminho_do_arquivo(&nome, &versao)),
        retirada: false,
    };
    Ok(Empacotado {
        nome,
        versao,
        arquivos,
        tar_gz,
        indice,
    })
}

/// O que `publicar` fez.
#[derive(Debug, Clone)]
pub enum Publicacao {
    /// Registro local: o arquivo e o índice já estão na pasta do registro.
    Local { indice: PathBuf, arquivo: PathBuf },
    /// Registro remoto: os arquivos foram preparados em `pasta`; falta o
    /// pedido de junção (PR) no repositório do índice, que o usuário abre.
    Preparada {
        pasta: PathBuf,
        arquivos: Vec<String>,
        aviso: Option<String>,
    },
}

/// Publica o pacote da pasta no registro de `endereco`. Num registro remoto,
/// nada é enviado: os arquivos ficam prontos em `alvo/publicar/`.
pub fn publicar(pasta: &Path, casa: &Casa, endereco: &str) -> Result<Publicacao, String> {
    let pasta = absoluto(pasta);
    let e = empacotar(&pasta)?;
    let rel_indice = registro::caminho_no_indice(&e.nome);
    let rel_arquivo = registro::caminho_do_arquivo(&e.nome, &e.versao);
    let checar = |r: &Registro| -> Result<String, String> {
        let atuais = r.versoes(&e.nome)?;
        if atuais.iter().any(|v| v.versao == e.versao) {
            return Err(format!(
                "{} {} já está publicado no registro; versões publicadas não mudam, aumente a versão no pacote.toml",
                e.nome, e.versao
            ));
        }
        for (d, req) in &e.indice.dependencias {
            let vs = r.versoes(d)?;
            if !vs.iter().any(|v| req.aceita(&v.versao)) {
                return Err(format!(
                    "a dependência `{d} {req}` não está no registro; publique-a antes"
                ));
            }
        }
        Ok(std::fs::read_to_string(r.raiz.join(&rel_indice))
            .unwrap_or_else(|_| registro::cabecalho_do_indice(&e.nome)))
    };
    let juntar = |atual: &str| -> String {
        let mut t = atual.to_string();
        if !t.ends_with('\n') {
            t.push('\n');
        }
        t.push('\n');
        t.push_str(&e.indice.para_texto());
        t
    };
    if !registro::eh_remoto(endereco) {
        let r = Registro::abrir(endereco, &casa.raiz, false)?;
        let atual = checar(&r)?;
        let destino_arquivo = r.raiz.join(&rel_arquivo);
        let destino_indice = r.raiz.join(&rel_indice);
        for p in [&destino_arquivo, &destino_indice] {
            if let Some(pai) = p.parent() {
                std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
            }
        }
        std::fs::write(&destino_arquivo, &e.tar_gz).map_err(|e| e.to_string())?;
        std::fs::write(&destino_indice, juntar(&atual)).map_err(|e| e.to_string())?;
        return Ok(Publicacao::Local {
            indice: destino_indice,
            arquivo: destino_arquivo,
        });
    }
    // remoto: só prepara
    let (atual, aviso) = match Registro::abrir(endereco, &casa.raiz, true) {
        Ok(r) => (checar(&r)?, None),
        Err(erro) => (
            registro::cabecalho_do_indice(&e.nome),
            Some(format!(
                "não consegui ler o registro agora ({erro}); preparei o índice só com esta versão, confira antes de abrir o pedido"
            )),
        ),
    };
    let saida = pasta.join("alvo").join("publicar");
    let _ = std::fs::remove_dir_all(&saida);
    let arquivos: Arquivos = vec![
        (rel_indice.clone(), juntar(&atual).into_bytes()),
        (rel_arquivo.clone(), e.tar_gz.clone()),
    ];
    arquivo::gravar_em(&saida, &arquivos)?;
    Ok(Publicacao::Preparada {
        pasta: saida,
        arquivos: vec![rel_indice, rel_arquivo],
        aviso,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caminhos_relativos() {
        assert_eq!(relativo(Path::new("/a/b"), Path::new("/a/c/d")), "../c/d");
        assert_eq!(relativo(Path::new("/a/b"), Path::new("/a/b/x")), "x");
        assert_eq!(relativo(Path::new("/a/b"), Path::new("/a/b")), ".");
        assert_eq!(normalizar(Path::new("/a/b/../c/./d")), Path::new("/a/c/d"));
    }

    #[test]
    fn nome_e_versao() {
        assert_eq!(ler_nome_e_versao("cores").unwrap(), ("cores".into(), None));
        let (_, r) = ler_nome_e_versao("cores@1.2.0").unwrap();
        assert_eq!(r.unwrap().texto(), "^1.2.0");
        let (_, r) = ler_nome_e_versao("cores@~1.2").unwrap();
        assert_eq!(r.unwrap().texto(), "~1.2");
        assert!(ler_nome_e_versao("Cores").is_err());
        assert!(ler_nome_e_versao("cores@abc").is_err());
    }
}
