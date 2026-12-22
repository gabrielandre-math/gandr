//! O `pacote.toml` de um projeto ou de uma turma.
//!
//! ```toml
//! [pacote]
//! nome = "lista-3"
//! versao = "0.1.0"
//!
//! [turma]
//! nome = "Algoritmos 1, turma A"
//! nivel = "sem-ordenar"          # nível dos programas desta pasta (opcional)
//!
//! [niveis.sem-ordenar]           # um nível próprio do professor
//! base = "algoritmos1"           # parte de um nível da linguagem
//! descricao = "Lista de ordenação: escreva a sua."
//! permitidos = ["recursão"]      # recursos liberados mesmo acima da base
//! proibidos = ["ordenar", "ordenarPor"]   # funções e métodos recusados
//!
//! [dependencias]                 # pacotes usados (veja docs/pacotes.md)
//! cores = "^1.2"
//!
//! [testes]
//! pastas = ["testes"]            # onde `gandr testar` procura sem argumentos
//! limite_tempo_ms = 2000         # tempo máximo de cada teste
//! passos = 1000000               # instruções máximas de cada teste
//! ```
//!
//! O arquivo vale para os programas da pasta dele e das subpastas: o
//! compilador procura o `pacote.toml` mais próximo subindo as pastas.

use std::path::{Path, PathBuf};

use gandr_diagnosticos::{sem_acentos, Diagnostico};
use gandr_sintaxe::ast::Nivel;

use crate::toml::{self, Toml};

/// Um nível criado pelo professor no `pacote.toml` da turma.
#[derive(Debug, Clone, PartialEq)]
pub struct NivelProprio {
    pub nome: String,
    pub base: Nivel,
    pub descricao: Option<String>,
    /// Recursos liberados mesmo acima da base (os nomes das mensagens E2050,
    /// como `recursão` ou `dicionário`).
    pub permitidos: Vec<String>,
    /// Funções e métodos recusados (`ordenar`, `vetor.ordenar`).
    pub proibidos: Vec<String>,
}

/// Configuração da seção `[testes]`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ConfigTestes {
    pub pastas: Vec<String>,
    pub limite_tempo_ms: Option<u64>,
    pub passos: Option<u64>,
}

/// O que interessa de um `pacote.toml`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pacote {
    /// Pasta onde o `pacote.toml` está.
    pub pasta: PathBuf,
    pub nome: Option<String>,
    pub turma: Option<String>,
    /// Nível padrão dos programas da turma.
    pub nivel: Option<String>,
    pub niveis: Vec<NivelProprio>,
    pub testes: ConfigTestes,
    /// As seções `[pacote]`, `[dependencias]` e `[dependencias-dev]`.
    pub manifesto: gandr_pacotes::manifesto::Manifesto,
    /// `[permissões] ffi = true`: os programas do projeto podem chamar
    /// bibliotecas nativas (`externo`), como com `--permitir-ffi`.
    pub ffi: bool,
}

/// Mesma comparação de nomes que a diretiva `#nível` (sem acentos nem maiúsculas).
pub fn mesmo_nome(a: &str, b: &str) -> bool {
    sem_acentos(a).to_lowercase() == sem_acentos(b).to_lowercase()
}

fn lista_de_textos(t: Option<&Toml>, campo: &str) -> Result<Vec<String>, String> {
    match t {
        None => Ok(Vec::new()),
        Some(Toml::Lista(v)) => v
            .iter()
            .map(|x| {
                x.texto()
                    .map(str::to_string)
                    .ok_or_else(|| format!("`{campo}` precisa ser uma lista de textos"))
            })
            .collect(),
        Some(_) => Err(format!("`{campo}` precisa ser uma lista de textos")),
    }
}

fn obter<'a>(t: &'a Toml, chaves: &[&str]) -> Option<&'a Toml> {
    chaves.iter().find_map(|c| t.obter(c))
}

fn inteiro_positivo(t: Option<&Toml>, campo: &str) -> Result<Option<u64>, String> {
    match t {
        None => Ok(None),
        Some(x) => match x.inteiro() {
            Some(n) if n > 0 => Ok(Some(n as u64)),
            _ => Err(format!("`{campo}` precisa ser um inteiro maior que zero")),
        },
    }
}

impl Pacote {
    /// Lê o texto de um `pacote.toml` que está em `pasta`.
    pub fn de_texto(texto: &str, pasta: &Path) -> Result<Pacote, String> {
        let raiz = toml::ler(texto).map_err(|e| e.to_string())?;
        let mut p = Pacote {
            pasta: pasta.to_path_buf(),
            manifesto: gandr_pacotes::manifesto::Manifesto::de_toml(&raiz)?,
            ..Default::default()
        };
        if let Some(pac) = raiz.obter("pacote") {
            p.nome = pac.obter("nome").and_then(Toml::texto).map(str::to_string);
        }
        if let Some(t) = raiz.obter("turma") {
            p.turma = t.obter("nome").and_then(Toml::texto).map(str::to_string);
            p.nivel = obter(t, &["nivel", "nível"])
                .map(|n| {
                    n.texto()
                        .map(str::to_string)
                        .ok_or("`turma.nivel` precisa ser um texto")
                })
                .transpose()?;
        }
        if let Some(niveis) = obter(&raiz, &["niveis", "níveis"]) {
            let Some(pares) = niveis.pares() else {
                return Err("`niveis` precisa ser uma tabela, como [niveis.meu-nivel]".into());
            };
            for (nome, t) in pares {
                let ctx = |m: String| format!("no nível `{nome}`: {m}");
                if Nivel::de_nome(nome).is_some() {
                    return Err(ctx(format!(
                        "`{nome}` já é um nível da linguagem; escolha outro nome"
                    )));
                }
                let base_nome = t.obter("base").and_then(Toml::texto).ok_or_else(|| {
                    ctx("falta `base` (por exemplo base = \"algoritmos1\")".into())
                })?;
                let base = Nivel::de_nome(base_nome).ok_or_else(|| {
                    ctx(format!(
                        "base desconhecida `{base_nome}`; use algoritmos1, algoritmos2, poo, estruturas ou completo"
                    ))
                })?;
                p.niveis.push(NivelProprio {
                    nome: nome.clone(),
                    base,
                    descricao: obter(t, &["descricao", "descrição"])
                        .and_then(Toml::texto)
                        .map(str::to_string),
                    permitidos: lista_de_textos(t.obter("permitidos"), "permitidos")
                        .map_err(ctx)?,
                    proibidos: lista_de_textos(t.obter("proibidos"), "proibidos").map_err(ctx)?,
                });
            }
        }
        if let Some(n) = &p.nivel {
            if Nivel::de_nome(n).is_none() && p.nivel_proprio(n).is_none() {
                return Err(format!(
                    "`turma.nivel` é `{n}`, que não é um nível da linguagem nem um dos [niveis] do arquivo"
                ));
            }
        }
        if let Some(t) = obter(&raiz, &["permissoes", "permissões"]) {
            if let Some(f) = t.obter("ffi") {
                p.ffi = f
                    .logico()
                    .ok_or("`permissoes.ffi` precisa ser verdadeiro ou falso (true ou false)")?;
            }
        }
        if let Some(t) = raiz.obter("testes") {
            p.testes = ConfigTestes {
                pastas: lista_de_textos(t.obter("pastas"), "testes.pastas")?,
                limite_tempo_ms: inteiro_positivo(
                    obter(t, &["limite_tempo_ms", "limite_tempo"]),
                    "testes.limite_tempo_ms",
                )?,
                passos: inteiro_positivo(t.obter("passos"), "testes.passos")?,
            };
        }
        Ok(p)
    }

    /// O projeto deixa chamar bibliotecas nativas (`externo`)?
    pub fn permite_ffi(&self) -> bool {
        self.ffi
    }

    pub fn nivel_proprio(&self, nome: &str) -> Option<&NivelProprio> {
        self.niveis.iter().find(|n| mesmo_nome(&n.nome, nome))
    }
}

/// Procura o `pacote.toml` mais próximo, subindo a partir da pasta de
/// `caminho`. `Ok(None)` se não houver; `Err` se houver um inválido.
pub fn achar(
    caminho: &Path,
    ler: &dyn Fn(&Path) -> Option<String>,
) -> Result<Option<Pacote>, (PathBuf, String)> {
    let inicio = if caminho.is_dir() {
        caminho.to_path_buf()
    } else {
        caminho.parent().map(Path::to_path_buf).unwrap_or_default()
    };
    let inicio = if inicio.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        inicio
    };
    let absoluto = gandr_pacotes::caminho_real(&inicio).unwrap_or(inicio);
    let mut pasta: Option<&Path> = Some(&absoluto);
    while let Some(p) = pasta {
        let arq = p.join("pacote.toml");
        if let Some(t) = ler(&arq) {
            return Pacote::de_texto(&t, p).map(Some).map_err(|m| (arq, m));
        }
        pasta = p.parent();
    }
    Ok(None)
}

/// Diagnóstico de um `pacote.toml` inválido.
pub fn diagnostico_invalido(arq: &Path, mensagem: &str) -> Diagnostico {
    Diagnostico::erro("E2151", format!("pacote.toml inválido: {mensagem}"))
        .explicando(format!("arquivo {}", arq.display()))
        .sugerindo("rode `gandr novo turma pasta` para ver um exemplo completo")
}

/// Nível que vale para um arquivo.
#[derive(Debug, Clone, PartialEq)]
pub enum NivelEfetivo {
    /// O que o próprio arquivo declarar com `#nível` (ou nenhum).
    DoArquivo,
    Linguagem(Nivel),
    Proprio(NivelProprio),
}

/// Resolve um nome de nível: da linguagem ou do pacote.
pub fn resolver_nivel(nome: &str, pacote: Option<&Pacote>) -> Option<NivelEfetivo> {
    if let Some(n) = Nivel::de_nome(nome) {
        return Some(NivelEfetivo::Linguagem(n));
    }
    pacote
        .and_then(|p| p.nivel_proprio(nome))
        .map(|n| NivelEfetivo::Proprio(n.clone()))
}

/// A linha `#nível nome` do começo do arquivo: o trecho (em bytes) da
/// linha e o nome.
fn diretiva_nivel(texto: &str) -> Option<(std::ops::Range<usize>, String)> {
    let mut pos = 0;
    for linha in texto.split_inclusive('\n') {
        let inicio = pos;
        pos += linha.len();
        let t = linha.trim();
        if t.is_empty() || t.starts_with("//") {
            continue;
        }
        let resto = t.strip_prefix('#')?;
        let mut partes = resto.split_whitespace();
        let palavra = partes.next().unwrap_or("");
        if mesmo_nome(palavra, "nivel") {
            let nome = partes.next()?.to_string();
            let fim = inicio + linha.trim_end_matches(['\n', '\r']).len();
            return Some((inicio..fim, nome));
        }
    }
    None
}

/// Prepara o texto de um arquivo para a análise: devolve o texto a analisar
/// (a linha `#nível` de um nível próprio vira espaços, porque o analisador
/// só conhece os níveis da linguagem; as posições não mudam) e o nível
/// que vale para o arquivo.
pub fn preparar<'a>(
    texto: &'a str,
    forcado: Option<&str>,
    pacote: Option<&Pacote>,
) -> (std::borrow::Cow<'a, str>, NivelEfetivo) {
    let dir = diretiva_nivel(texto);
    let apagar = |faixa: std::ops::Range<usize>| {
        let mut b = texto.as_bytes().to_vec();
        for x in &mut b[faixa] {
            *x = b' ';
        }
        std::borrow::Cow::Owned(String::from_utf8(b).unwrap_or_else(|_| texto.to_string()))
    };
    // linha `#nível` com um nome que só o pacote conhece
    let propria = dir
        .as_ref()
        .and_then(|(faixa, nome)| match resolver_nivel(nome, pacote) {
            Some(NivelEfetivo::Proprio(n)) => Some((faixa.clone(), n)),
            _ => None,
        });
    let texto_analise = match &propria {
        Some((faixa, _)) => apagar(faixa.clone()),
        None => std::borrow::Cow::Borrowed(texto),
    };
    if let Some(f) = forcado {
        let n = resolver_nivel(f, pacote).unwrap_or(NivelEfetivo::DoArquivo);
        return (texto_analise, n);
    }
    if let Some((_, n)) = propria {
        return (texto_analise, NivelEfetivo::Proprio(n));
    }
    if dir.is_some() {
        return (texto_analise, NivelEfetivo::DoArquivo);
    }
    let n = pacote
        .and_then(|p| p.nivel.as_deref())
        .and_then(|n| resolver_nivel(n, pacote))
        .unwrap_or(NivelEfetivo::DoArquivo);
    (texto_analise, n)
}

/// Aplica os níveis próprios depois da verificação: libera os recursos
/// `permitidos` (tira os E2050 deles) e recusa os `proibidos` (E2150).
pub fn aplicar_niveis_proprios(modulos: &[crate::Modulo], diags: &mut Vec<Diagnostico>) {
    let normal = |s: &str| sem_acentos(&s.replace('`', "")).to_lowercase();
    diags.retain(|d| {
        if d.codigo != "E2050" {
            return true;
        }
        let Some(pos) = d.span_principal().map(|s| s.inicio) else {
            return true;
        };
        let Some(m) = crate::modulo_de(modulos, pos) else {
            return true;
        };
        let Some(n) = &m.nivel_proprio else {
            return true;
        };
        let recurso = normal(d.mensagem.split(" não faz parte").next().unwrap_or(""));
        !n.permitidos.iter().any(|p| {
            let p = normal(p);
            !p.is_empty() && recurso.contains(&p)
        })
    });
    for m in modulos {
        let Some(n) = &m.nivel_proprio else { continue };
        if n.proibidos.is_empty() {
            continue;
        }
        // `vetor.ordenar` vale como `ordenar`
        let nomes: Vec<String> = n
            .proibidos
            .iter()
            .map(|p| p.rsplit('.').next().unwrap_or(p).to_string())
            .collect();
        for (nome, span) in crate::corretor::usos_proibidos(&m.arvore, &nomes) {
            let mut d = Diagnostico::erro(
                "E2150",
                format!("`{nome}` está proibido no nível `{}`", n.nome),
            )
            .em(span, "proibido pelo professor neste nível")
            .explicando(format!(
                "o nível `{}` vem do pacote.toml da turma e recusa: {}",
                n.nome,
                n.proibidos.join(", ")
            ))
            .sugerindo("escreva essa parte com laços, comparações e variáveis");
            if let Some(desc) = &n.descricao {
                d = d.com_nota(desc.clone());
            }
            diags.push(d);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const TURMA: &str = r#"
[turma]
nome = "A"
nivel = "sem-ordenar"

[niveis.sem-ordenar]
base = "algoritmos1"
proibidos = ["ordenar"]
permitidos = ["recursão"]

[testes]
pastas = ["t"]
limite_tempo_ms = 500
passos = 1000
"#;

    #[test]
    fn le_turma_niveis_e_testes() {
        let p = Pacote::de_texto(TURMA, Path::new("/x")).unwrap();
        assert_eq!(p.turma.as_deref(), Some("A"));
        assert_eq!(p.nivel.as_deref(), Some("sem-ordenar"));
        let n = p.nivel_proprio("Sem-Ordenar").unwrap();
        assert_eq!(n.base, Nivel::Algoritmos1);
        assert_eq!(n.proibidos, vec!["ordenar"]);
        assert_eq!(
            p.testes,
            ConfigTestes {
                pastas: vec!["t".into()],
                limite_tempo_ms: Some(500),
                passos: Some(1000)
            }
        );
    }

    #[test]
    fn recusa_pacotes_mal_escritos() {
        let erro = |t: &str| Pacote::de_texto(t, Path::new(".")).unwrap_err();
        assert!(erro("[niveis.x]\nproibidos = []").contains("falta `base`"));
        assert!(erro("[niveis.x]\nbase = \"mestrado\"").contains("base desconhecida"));
        assert!(erro("[niveis.poo]\nbase = \"poo\"").contains("já é um nível"));
        assert!(erro("[turma]\nnivel = \"nada\"").contains("`turma.nivel`"));
        assert!(erro("[niveis.x]\nbase = \"poo\"\nproibidos = [1]").contains("lista de textos"));
        assert!(erro("[testes]\npassos = 0").contains("maior que zero"));
    }

    #[test]
    fn prepara_o_texto_sem_mudar_posicoes() {
        let p = Pacote::de_texto(TURMA, Path::new(".")).unwrap();
        let texto = "// lista 3\n#nível sem-ordenar\nescreva(1);\n";
        let (t, n) = preparar(texto, None, Some(&p));
        assert_eq!(t.len(), texto.len());
        assert!(t.starts_with("// lista 3\n "));
        assert!(t.ends_with("\nescreva(1);\n"));
        assert!(matches!(n, NivelEfetivo::Proprio(ref x) if x.nome == "sem-ordenar"));
        // nível da linguagem no arquivo: o texto fica igual
        let (t, n) = preparar("#nível poo\n", None, Some(&p));
        assert_eq!(t, "#nível poo\n");
        assert_eq!(n, NivelEfetivo::DoArquivo);
        // sem #nível: o padrão da turma
        let (_, n) = preparar("escreva(1);\n", None, Some(&p));
        assert!(matches!(n, NivelEfetivo::Proprio(_)));
        // imposto de fora vale sobre o do arquivo
        let (_, n) = preparar("#nível sem-ordenar\n", Some("poo"), Some(&p));
        assert_eq!(n, NivelEfetivo::Linguagem(Nivel::Poo));
        let (_, n) = preparar("escreva(1);\n", None, None);
        assert_eq!(n, NivelEfetivo::DoArquivo);
    }

    #[test]
    fn acha_o_pacote_subindo_as_pastas() {
        let ler = |p: &Path| -> Option<String> {
            (p == Path::new("/turma/pacote.toml")).then(|| TURMA.to_string())
        };
        let p = achar(Path::new("/turma/lista/um.gandr"), &ler)
            .unwrap()
            .unwrap();
        assert_eq!(p.pasta, Path::new("/turma"));
        assert!(achar(Path::new("/outra/um.gandr"), &ler).unwrap().is_none());
        let ruim = |_: &Path| Some("[niveis.x]".to_string());
        assert!(achar(Path::new("/a/b.gandr"), &ruim).is_err());
    }
}
