//! Formato de exercício (`exercicio.toml`, seção 12.5): leitura, o JSON
//! público para o editor web (`gandr exercicio empacotar`) e o exercício de
//! exemplo (`gandr exercicio novo`).
//!
//! ```toml
//! titulo = "Soma de dois números"
//! nivel = "algoritmos1"                 # opcional
//! enunciado = """..."""                 # ou enunciado_arquivo = "enunciado.md"
//! arquivo_inicial = """..."""           # ou arquivo_inicial_arquivo = "inicial.gandr"
//! funcoes_proibidas = ["ordenar"]       # opcional
//! desconto_funcao_proibida = 5          # opcional: sem ele, função proibida dá nota zero
//! limite_passos = 1000000               # opcional (padrão do corretor: 10 milhões)
//! limite_tempo_ms = 2000                # opcional: tempo de cada teste (padrão 2000 ms)
//! limite_memoria_mb = 256               # opcional: memória de cada teste (padrão 256 MiB)
//! testes_gandr = "testes_resposta.gandr"   # opcional
//! modo_prova = false                    # opcional: nível travado, registro em prova.log e IA desligada no editor
//! ia = "pistas"                         # opcional: até onde a IA do editor ajuda (nada, pistas, medio ou completo)
//! modulos_permitidos = ["matemática"]   # opcional: só estes módulos podem ser importados
//! pacotes_permitidos = ["cores"]        # opcional: pacotes do pacote.toml do exercício que a
//!                                       # resposta pode importar (sem a lista, nenhum)
//! peso_testes_gandr = 1                 # opcional: peso de cada teste do arquivo acima
//!
//! [[criterio]]                         # opcional: rubrica (a nota vem dos critérios)
//! nome = "Casos comuns"
//! peso = 3
//! testes = ["positivos"]                # ou sem_funcoes_proibidas, compila ou manual = true
//!
//! [[teste]]
//! nome = "positivos"
//! entrada = "2\n3\n"
//! saida = "5\n"
//! peso = 1          # opcional (1)
//! oculto = false    # opcional (falso)
//! ```

use crate::json::Json;
use crate::toml::{self, Toml};
use gandr_sintaxe::ast::Nivel;
use std::path::{Path, PathBuf};

/// Como um critério da rubrica é avaliado.
#[derive(Debug, Clone, PartialEq)]
pub enum Avaliacao {
    /// Fração (pelo peso) dos testes com estes nomes que passaram; lista
    /// vazia: todos os testes.
    Testes(Vec<String>),
    /// Tudo ou nada: a resposta não usa nenhuma função proibida.
    SemProibidas,
    /// Tudo ou nada: a resposta compila (e não foi recusada).
    Compila,
    /// O professor avalia à mão; a nota automática deixa o peso de fora.
    Manual,
}

/// Um critério da rubrica (`[[criterio]]`).
#[derive(Debug, Clone, PartialEq)]
pub struct Criterio {
    pub nome: String,
    pub peso: f64,
    pub avaliacao: Avaliacao,
}

/// Um teste de entrada e saída.
#[derive(Debug, Clone, PartialEq)]
pub struct CasoDeTeste {
    pub nome: String,
    pub entrada: String,
    pub saida: String,
    pub peso: f64,
    pub oculto: bool,
}

/// Um exercício lido de `exercicio.toml`.
#[derive(Debug, Clone)]
pub struct Exercicio {
    pub titulo: String,
    pub nivel: Option<Nivel>,
    pub enunciado: String,
    pub arquivo_inicial: String,
    pub funcoes_proibidas: Vec<String>,
    /// Pontos (de 10) descontados por usar função proibida; `None` dá nota zero.
    pub desconto_funcao_proibida: Option<f64>,
    pub limite_passos: Option<u64>,
    /// Tempo de parede de cada teste, em milissegundos.
    pub limite_tempo_ms: Option<u64>,
    /// Memória de cada teste, em MiB.
    pub limite_memoria_mb: Option<u64>,
    /// Arquivo de testes em Gandr (caminho completo) e o texto dele.
    pub testes_gandr: Option<(PathBuf, String)>,
    pub peso_testes_gandr: f64,
    /// Modo prova: o nível é travado (exatamente o do exercício) e cada
    /// correção é registrada em `prova.log` com horário e SHA-256.
    pub modo_prova: bool,
    /// Até onde a IA do editor ajuda neste exercício: `nada`, `pistas`,
    /// `medio` ou `completo` (`None`: o aluno escolhe).
    pub ia: Option<String>,
    /// Módulos que a resposta pode importar (`None`: os da biblioteca padrão,
    /// menos os recusados pelo corretor).
    pub modulos_permitidos: Option<Vec<String>>,
    /// Pacotes (declarados no `pacote.toml` da pasta do exercício) que a
    /// resposta pode importar; vazio: nenhum.
    pub pacotes_permitidos: Vec<String>,
    /// Rubrica: com critérios, a nota é a soma ponderada deles.
    pub criterios: Vec<Criterio>,
    pub testes: Vec<CasoDeTeste>,
    /// Pasta do `exercicio.toml`.
    pub pasta: PathBuf,
}

const CHAVES: &[&str] = &[
    "titulo",
    "nivel",
    "enunciado",
    "enunciado_arquivo",
    "arquivo_inicial",
    "arquivo_inicial_arquivo",
    "funcoes_proibidas",
    "desconto_funcao_proibida",
    "limite_passos",
    "limite_tempo_ms",
    "limite_memoria_mb",
    "testes_gandr",
    "peso_testes_gandr",
    "modo_prova",
    "ia",
    "modulos_permitidos",
    "pacotes_permitidos",
    "criterio",
    "teste",
];

const CHAVES_CRITERIO: &[&str] = &[
    "nome",
    "peso",
    "testes",
    "sem_funcoes_proibidas",
    "compila",
    "manual",
];

const CHAVES_TESTE: &[&str] = &["nome", "entrada", "saida", "peso", "oculto"];

fn texto_opcional(t: &Toml, chave: &str) -> Result<Option<String>, String> {
    match t.obter(chave) {
        None => Ok(None),
        Some(Toml::Texto(s)) => Ok(Some(s.clone())),
        Some(v) => Err(format!(
            "`{chave}` precisa ser um texto (entre aspas), mas é {}",
            v.nome_tipo()
        )),
    }
}

/// A tabela `[[criterio]]` (rubrica).
fn ler_criterios(
    t: &Toml,
    testes: &[CasoDeTeste],
    tem_testes_gandr: bool,
) -> Result<Vec<Criterio>, String> {
    let lista = match t.obter("criterio") {
        None => return Ok(Vec::new()),
        Some(Toml::Lista(v)) => v,
        Some(_) => return Err("os critérios da rubrica são escritos como [[criterio]]".into()),
    };
    let mut criterios = Vec::new();
    for (i, x) in lista.iter().enumerate() {
        let n = i + 1;
        let Some(pares) = x.pares() else {
            return Err("os critérios da rubrica são escritos como [[criterio]]".into());
        };
        for (k, _) in pares {
            if !CHAVES_CRITERIO.contains(&k.as_str()) {
                return Err(format!("chave desconhecida `{k}` no critério {n}"));
            }
        }
        let nome = texto_opcional(x, "nome")
            .map_err(|e| format!("critério {n}: {e}"))?
            .ok_or_else(|| format!("critério {n}: falta o `nome`"))?;
        let peso = match x.obter("peso") {
            None => 1.0,
            Some(p) => p.real().filter(|p| *p >= 0.0).ok_or_else(|| {
                format!("critério {n}: `peso` precisa ser um número maior ou igual a zero")
            })?,
        };
        let ligado = |chave: &str| -> Result<bool, String> {
            match x.obter(chave) {
                None => Ok(false),
                Some(v) => v
                    .logico()
                    .ok_or_else(|| format!("critério {n}: `{chave}` é true ou false")),
            }
        };
        let mut formas = Vec::new();
        if let Some(v) = x.obter("testes") {
            let nomes: Vec<String> = v
                .lista()
                .and_then(|l| l.iter().map(|y| y.texto().map(str::to_string)).collect())
                .ok_or_else(|| format!("critério {n}: `testes` precisa ser uma lista de textos"))?;
            if !tem_testes_gandr {
                for nt in &nomes {
                    if !testes.iter().any(|c| &c.nome == nt) {
                        return Err(format!(
                            "critério {n} (`{nome}`): não há teste chamado `{nt}`"
                        ));
                    }
                }
            }
            formas.push(Avaliacao::Testes(nomes));
        }
        if ligado("sem_funcoes_proibidas")? {
            formas.push(Avaliacao::SemProibidas);
        }
        if ligado("compila")? {
            formas.push(Avaliacao::Compila);
        }
        if ligado("manual")? {
            formas.push(Avaliacao::Manual);
        }
        let avaliacao = match formas.len() {
            1 => formas.pop().unwrap(),
            0 => return Err(format!(
                "critério {n} (`{nome}`): diga como avaliar: `testes = [...]`, `sem_funcoes_proibidas = true`, `compila = true` ou `manual = true`"
            )),
            _ => return Err(format!(
                "critério {n} (`{nome}`): use uma forma de avaliar só (testes, sem_funcoes_proibidas, compila ou manual)"
            )),
        };
        criterios.push(Criterio {
            nome,
            peso,
            avaliacao,
        });
    }
    Ok(criterios)
}

impl Exercicio {
    /// Lê `exercicio.toml` do disco (os arquivos citados nele são relativos à pasta dele).
    pub fn ler(caminho: &Path) -> Result<Exercicio, String> {
        let texto = std::fs::read_to_string(caminho).map_err(|e| {
            format!(
                "não consegui ler {}: {}",
                caminho.display(),
                gandr_diagnosticos::erro_sistema(&e)
            )
        })?;
        let pasta = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
        let pasta = if pasta.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            pasta
        };
        Exercicio::de_texto(&texto, &pasta).map_err(|e| format!("{}: {e}", caminho.display()))
    }

    /// Lê o exercício de um texto TOML; `pasta` resolve os arquivos citados.
    pub fn de_texto(texto: &str, pasta: &Path) -> Result<Exercicio, String> {
        let t = toml::ler(&texto.replace("\r\n", "\n")).map_err(|e| e.to_string())?;
        for (k, _) in t.pares().unwrap_or(&[]) {
            if !CHAVES.contains(&k.as_str()) {
                let mut m = format!("chave desconhecida `{k}`");
                if k == "testes" || k == "tests" {
                    m.push_str(" (os testes são escritos como [[teste]])");
                }
                return Err(m);
            }
        }
        let ler_arquivo = |nome: &str| -> Result<String, String> {
            std::fs::read_to_string(pasta.join(nome))
                .map(|s| s.replace("\r\n", "\n"))
                .map_err(|e| {
                    format!(
                        "não consegui ler {nome}: {}",
                        gandr_diagnosticos::erro_sistema(&e)
                    )
                })
        };
        let titulo = texto_opcional(&t, "titulo")?.ok_or("falta o `titulo` do exercício")?;
        let nivel = match texto_opcional(&t, "nivel")? {
            None => None,
            Some(n) => Some(Nivel::de_nome(&n).ok_or_else(|| {
                format!("nível desconhecido `{n}` (use algoritmos1, algoritmos2, poo, estruturas ou completo)")
            })?),
        };
        let enunciado = match (
            texto_opcional(&t, "enunciado")?,
            texto_opcional(&t, "enunciado_arquivo")?,
        ) {
            (Some(_), Some(_)) => {
                return Err("use `enunciado` ou `enunciado_arquivo`, não os dois".into())
            }
            (Some(e), None) => e,
            (None, Some(a)) => ler_arquivo(&a)?,
            (None, None) => return Err("falta o `enunciado` (ou `enunciado_arquivo`)".into()),
        };
        let arquivo_inicial = match (
            texto_opcional(&t, "arquivo_inicial")?,
            texto_opcional(&t, "arquivo_inicial_arquivo")?,
        ) {
            (Some(_), Some(_)) => {
                return Err(
                    "use `arquivo_inicial` ou `arquivo_inicial_arquivo`, não os dois".into(),
                )
            }
            (Some(e), None) => e,
            (None, Some(a)) => ler_arquivo(&a)?,
            (None, None) => String::new(),
        };
        let funcoes_proibidas = match t.obter("funcoes_proibidas") {
            None => Vec::new(),
            Some(Toml::Lista(v)) => v
                .iter()
                .map(|x| {
                    x.texto()
                        .map(str::to_string)
                        .ok_or("`funcoes_proibidas` precisa ser uma lista de textos".to_string())
                })
                .collect::<Result<_, _>>()?,
            Some(_) => return Err("`funcoes_proibidas` precisa ser uma lista de textos".into()),
        };
        let desconto_funcao_proibida = match t.obter("desconto_funcao_proibida") {
            None => None,
            Some(v) => Some(
                v.real()
                    .filter(|x| (0.0..=10.0).contains(x))
                    .ok_or("`desconto_funcao_proibida` precisa ser um número de 0 a 10")?,
            ),
        };
        let limite_passos = match t.obter("limite_passos") {
            None => None,
            Some(v) => Some(
                v.inteiro()
                    .filter(|n| *n > 0)
                    .ok_or("`limite_passos` precisa ser um inteiro positivo")?
                    as u64,
            ),
        };
        let inteiro_positivo = |chave: &str| -> Result<Option<u64>, String> {
            match t.obter(chave) {
                None => Ok(None),
                Some(v) => Ok(Some(
                    v.inteiro()
                        .filter(|n| *n > 0)
                        .ok_or(format!("`{chave}` precisa ser um inteiro positivo"))?
                        as u64,
                )),
            }
        };
        let limite_tempo_ms = inteiro_positivo("limite_tempo_ms")?;
        let limite_memoria_mb = inteiro_positivo("limite_memoria_mb")?;
        let testes_gandr = match texto_opcional(&t, "testes_gandr")? {
            None => None,
            Some(a) => {
                let texto = ler_arquivo(&a)?;
                Some((pasta.join(&a), texto))
            }
        };
        let peso_testes_gandr = match t.obter("peso_testes_gandr") {
            None => 1.0,
            Some(v) => v
                .real()
                .filter(|x| *x >= 0.0)
                .ok_or("`peso_testes_gandr` precisa ser um número maior ou igual a zero")?,
        };
        let modo_prova = match t.obter("modo_prova") {
            None => false,
            Some(v) => v.logico().ok_or("`modo_prova` é true ou false")?,
        };
        let ia = match texto_opcional(&t, "ia")? {
            None => None,
            Some(n) if matches!(n.as_str(), "nada" | "pistas" | "medio" | "completo") => Some(n),
            Some(n) => {
                return Err(format!(
                    "`ia` desconhecida `{n}` (use nada, pistas, medio ou completo)"
                ))
            }
        };
        if modo_prova && nivel.is_none() {
            return Err("no modo prova o nível é travado: escreva o `nivel` do exercício".into());
        }
        let modulos_permitidos = match t.obter("modulos_permitidos") {
            None => None,
            Some(Toml::Lista(v)) => Some(
                v.iter()
                    .map(|x| {
                        x.texto().map(str::to_string).ok_or(
                            "`modulos_permitidos` precisa ser uma lista de textos".to_string(),
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            Some(_) => return Err("`modulos_permitidos` precisa ser uma lista de textos".into()),
        };
        if let Some(lista) = &modulos_permitidos {
            for m in lista {
                if !modulo_da_biblioteca(m) {
                    return Err(format!(
                        "`modulos_permitidos`: `{m}` não é um módulo da biblioteca padrão"
                    ));
                }
            }
        }
        let pacotes_permitidos = match t.obter("pacotes_permitidos") {
            None => Vec::new(),
            Some(Toml::Lista(v)) => v
                .iter()
                .map(|x| {
                    x.texto()
                        .map(str::to_string)
                        .ok_or("`pacotes_permitidos` precisa ser uma lista de textos".to_string())
                })
                .collect::<Result<Vec<_>, _>>()?,
            Some(_) => return Err("`pacotes_permitidos` precisa ser uma lista de textos".into()),
        };
        let mut testes = Vec::new();
        match t.obter("teste") {
            None => {}
            Some(Toml::Lista(v)) => {
                for (i, x) in v.iter().enumerate() {
                    let n = i + 1;
                    let Some(pares) = x.pares() else {
                        return Err("os testes são escritos como [[teste]]".into());
                    };
                    for (k, _) in pares {
                        if !CHAVES_TESTE.contains(&k.as_str()) {
                            return Err(format!("chave desconhecida `{k}` no teste {n}"));
                        }
                    }
                    let nome = texto_opcional(x, "nome")
                        .map_err(|e| format!("teste {n}: {e}"))?
                        .unwrap_or_else(|| format!("teste {n}"));
                    let entrada = texto_opcional(x, "entrada")
                        .map_err(|e| format!("teste {n}: {e}"))?
                        .unwrap_or_default();
                    let saida = texto_opcional(x, "saida")
                        .map_err(|e| format!("teste {n}: {e}"))?
                        .ok_or_else(|| format!("teste {n} (`{nome}`): falta a `saida` esperada"))?;
                    let peso = match x.obter("peso") {
                        None => 1.0,
                        Some(p) => p.real().filter(|p| *p >= 0.0).ok_or_else(|| {
                            format!("teste {n}: `peso` precisa ser um número maior ou igual a zero")
                        })?,
                    };
                    let oculto = match x.obter("oculto") {
                        None => false,
                        Some(o) => o
                            .logico()
                            .ok_or_else(|| format!("teste {n}: `oculto` é true ou false"))?,
                    };
                    testes.push(CasoDeTeste {
                        nome,
                        entrada,
                        saida,
                        peso,
                        oculto,
                    });
                }
            }
            Some(_) => return Err("os testes são escritos como [[teste]]".into()),
        }
        let criterios = ler_criterios(&t, &testes, testes_gandr.is_some())?;
        if testes.is_empty() && testes_gandr.is_none() {
            return Err(
                "o exercício não tem testes: escreva pelo menos um [[teste]] ou `testes_gandr`"
                    .into(),
            );
        }
        Ok(Exercicio {
            titulo,
            nivel,
            enunciado,
            arquivo_inicial,
            funcoes_proibidas,
            desconto_funcao_proibida,
            limite_passos,
            limite_tempo_ms,
            limite_memoria_mb,
            testes_gandr,
            peso_testes_gandr,
            modo_prova,
            ia,
            modulos_permitidos,
            pacotes_permitidos,
            criterios,
            testes,
            pasta: pasta.to_path_buf(),
        })
    }

    /// O JSON público (formato `gandr-exercicio-1`), sem os testes ocultos.
    pub fn json_publico(&self) -> Json {
        let testes: Vec<Json> = self
            .testes
            .iter()
            .filter(|t| !t.oculto)
            .map(|t| {
                Json::objeto()
                    .com("nome", t.nome.as_str())
                    .com("entrada", t.entrada.as_str())
                    .com("saida", t.saida.as_str())
                    .com("peso", t.peso)
            })
            .collect();
        let mut j = Json::objeto()
            .com("formato", "gandr-exercicio-1")
            .com("titulo", self.titulo.as_str())
            .com("nivel", self.nivel.map(|n| n.nome()))
            .com("enunciado", self.enunciado.as_str())
            .com("arquivo_inicial", self.arquivo_inicial.as_str())
            .com(
                "funcoes_proibidas",
                Json::Lista(
                    self.funcoes_proibidas
                        .iter()
                        .map(|f| Json::from(f.as_str()))
                        .collect(),
                ),
            )
            .com("limite_passos", self.limite_passos)
            .com("testes", Json::Lista(testes));
        // Só quando ligado, para os exercícios publicados antes não mudarem.
        if self.modo_prova {
            j.inserir("modo_prova", true);
        }
        if let Some(ia) = &self.ia {
            j.inserir("ia", ia.as_str());
        }
        j
    }
}

/// JSON com recuo de dois espaços (mais fácil de ler e de revisar no git).
pub fn json_bonito(j: &Json) -> String {
    let mut s = String::new();
    escrever_bonito(j, 0, &mut s);
    s.push('\n');
    s
}

fn escrever_bonito(j: &Json, nivel: usize, s: &mut String) {
    let recuo = "  ".repeat(nivel + 1);
    let fim = "  ".repeat(nivel);
    match j {
        Json::Lista(v) if !v.is_empty() => {
            s.push_str("[\n");
            for (i, x) in v.iter().enumerate() {
                s.push_str(&recuo);
                escrever_bonito(x, nivel + 1, s);
                if i + 1 < v.len() {
                    s.push(',');
                }
                s.push('\n');
            }
            s.push_str(&fim);
            s.push(']');
        }
        Json::Objeto(v) if !v.is_empty() => {
            s.push_str("{\n");
            for (i, (k, x)) in v.iter().enumerate() {
                s.push_str(&recuo);
                s.push_str(&Json::Texto(k.clone()).escrever());
                s.push_str(": ");
                escrever_bonito(x, nivel + 1, s);
                if i + 1 < v.len() {
                    s.push(',');
                }
                s.push('\n');
            }
            s.push_str(&fim);
            s.push('}');
        }
        outro => s.push_str(&outro.escrever()),
    }
}

/// Arquivos do exercício de exemplo (`gandr exercicio novo`): caminho relativo e conteúdo.
pub fn arquivos_de_exemplo() -> Vec<(&'static str, &'static str)> {
    vec![
        ("exercicio.toml", EXEMPLO_TOML),
        ("testes_resposta.gandr", EXEMPLO_TESTES),
        ("respostas/exemplo.gandr", EXEMPLO_RESPOSTA),
    ]
}

const EXEMPLO_TOML: &str = r#"# Exercício do Gandr. Comandos úteis:
#   gandr corrigir exercicio.toml respostas/        corrige as respostas da pasta
#   gandr exercicio empacotar exercicio.toml        gera exercicio.json para o editor web

titulo = "Maior de dois números"
nivel = "algoritmos1"

enunciado = """
# Maior de dois números

Leia dois números inteiros, um por linha, e escreva o maior deles.

Exemplo:

| Entrada | Saída |
|---------|-------|
| 4 e 9   | 9     |
"""

arquivo_inicial = """
var a = leia.inteiro()
var b = leia.inteiro()
// escreva o maior aqui
"""

# Funções que a resposta não pode usar (chamada ou método com este nome).
funcoes_proibidas = ["máximo"]

# Instruções que cada execução pode usar antes de ser interrompida (laço infinito).
limite_passos = 1000000

# Testes em Gandr (módulo testes) que rodam junto com a resposta; o arquivo de
# testes importa a resposta como "resposta.gandr".
# testes_gandr = "testes_resposta.gandr"

[[teste]]
nome = "o segundo é maior"
entrada = "4\n9\n"
saida = "9\n"

[[teste]]
nome = "o primeiro é maior"
entrada = "12\n7\n"
saida = "12\n"

[[teste]]
nome = "números negativos"
entrada = "-3\n-8\n"
saida = "-3\n"
peso = 2

[[teste]]
nome = "iguais"
entrada = "5\n5\n"
saida = "5\n"
oculto = true
"#;

const EXEMPLO_TESTES: &str = r#"// Testes em Gandr para exercícios em que o aluno escreve funções.
// Para usar, escreva `testes_gandr = "testes_resposta.gandr"` no exercicio.toml e
// peça no enunciado uma função `maior(a, b)`.
importar { teste, afirmar } de testes;
importar { maior } de "resposta.gandr";

teste("maior de dois positivos", funcao() {
    afirmar.igual(maior(4, 9), 9);
});

teste("maior com negativos", funcao() {
    afirmar.igual(maior(-3, -8), -3);
});
"#;

const EXEMPLO_RESPOSTA: &str = r#"// aluno: Exemplo de Resposta
var a = leia.inteiro();
var b = leia.inteiro();
se a > b {
    escreva(a);
} senão {
    escreva(b);
}
"#;

/// Verdadeiro para os módulos da biblioteca: os nativos (`matemática`, `texto`...)
/// e os escritos em Gandr que vêm embutidos (`estruturas`, `algoritmos`).
pub(crate) fn modulo_da_biblioteca(m: &str) -> bool {
    let sm = gandr_diagnosticos::sem_acentos(m);
    gandr_semantica::nativas::MODULOS_PADRAO
        .iter()
        .any(|x| gandr_diagnosticos::sem_acentos(x) == sm)
        || gandr_padrao_gandr::MODULOS
            .iter()
            .any(|x| gandr_diagnosticos::sem_acentos(x.nome) == sm)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_o_exemplo() {
        let e = Exercicio::de_texto(EXEMPLO_TOML, Path::new(".")).unwrap();
        assert_eq!(e.titulo, "Maior de dois números");
        assert_eq!(e.nivel, Some(Nivel::Algoritmos1));
        assert_eq!(e.testes.len(), 4);
        assert_eq!(e.testes[2].peso, 2.0);
        assert!(e.testes[3].oculto);
        assert_eq!(e.funcoes_proibidas, vec!["máximo".to_string()]);
        assert_eq!(e.limite_passos, Some(1_000_000));
        assert!(e.enunciado.starts_with("# Maior"));
    }

    #[test]
    fn json_publico_sem_ocultos() {
        let e = Exercicio::de_texto(EXEMPLO_TOML, Path::new(".")).unwrap();
        let j = e.json_publico();
        assert_eq!(
            j.obter("formato").unwrap().texto(),
            Some("gandr-exercicio-1")
        );
        assert_eq!(j.obter("nivel").unwrap().texto(), Some("algoritmos1"));
        assert_eq!(j.obter("testes").unwrap().lista().unwrap().len(), 3);
        let t = &j.obter("testes").unwrap().lista().unwrap()[0];
        assert_eq!(t.obter("entrada").unwrap().texto(), Some("4\n9\n"));
        assert_eq!(t.obter("peso").unwrap().numero(), Some(1.0));
        let texto = json_bonito(&j);
        assert_eq!(Json::ler(&texto).unwrap(), j);
        assert!(texto.contains("\"peso\": 1"));
    }

    #[test]
    fn campos_opcionais_viram_nulo() {
        let e = Exercicio::de_texto(
            "titulo = \"T\"\nenunciado = \"E\"\n[[teste]]\nsaida = \"1\\n\"\n",
            Path::new("."),
        )
        .unwrap();
        let j = e.json_publico();
        assert!(j.obter("nivel").unwrap().eh_nulo());
        assert!(j.obter("limite_passos").unwrap().eh_nulo());
        assert_eq!(
            j.obter("funcoes_proibidas").unwrap().lista().unwrap().len(),
            0
        );
        assert_eq!(j.obter("arquivo_inicial").unwrap().texto(), Some(""));
        assert_eq!(e.testes[0].nome, "teste 1");
        assert!(j.obter("modo_prova").is_none());
    }

    #[test]
    fn modo_prova_vai_no_json_publico() {
        let e = Exercicio::de_texto(
            "titulo = \"T\"\nenunciado = \"E\"\nnivel = \"poo\"\nmodo_prova = true\n[[teste]]\nsaida = \"1\\n\"\n",
            Path::new("."),
        )
        .unwrap();
        assert_eq!(
            e.json_publico().obter("modo_prova").and_then(Json::logico),
            Some(true)
        );
    }

    #[test]
    fn erros_claros() {
        let erro = |t: &str| Exercicio::de_texto(t, Path::new(".")).unwrap_err();
        assert!(erro("enunciado = \"x\"\n[[teste]]\nsaida=\"1\"\n").contains("titulo"));
        assert!(erro("titulo = \"x\"\nenunciado = \"x\"\n").contains("não tem testes"));
        assert!(erro(
            "titulo = \"x\"\nenunciado = \"x\"\nnivel = \"facil\"\n[[teste]]\nsaida=\"1\"\n"
        )
        .contains("nível desconhecido"));
        assert!(
            erro("titulo = \"x\"\nenunciado = \"x\"\n[[teste]]\nentrada=\"1\"\n").contains("saida")
        );
        assert!(erro("titulo = \"x\"\nenunciado = \"x\"\ntestes = 1\n").contains("[[teste]]"));
        assert!(erro("titulo = 3\n").contains("texto"));
    }
}
