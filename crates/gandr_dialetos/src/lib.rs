//! Dialetos do Gandr: tradutores do VisuAlg, do Portugol Studio, da outra linguagem
//! (e do Égua clássico), do Pituguês, do Potigol, do Calango, do Mapler, do
//! Portugol IPT, do BIRL, do Prisma, do Tenda e do Guarani para código Gandr
//! equivalente. O guia de cada um está em `docs/dialetos.md`.
//!
//! Cada tradutor lê o programa no dialeto original, aponta erros de sintaxe
//! no próprio arquivo do aluno e, se estiver tudo certo, produz um programa
//! Gandr que faz a mesma coisa. Quando a biblioteca padrão do Gandr não tem
//! uma função equivalente, o programa traduzido ganha funções auxiliares no
//! começo (todas com nomes começados por `_g_`).
//!
//! ```
//! use gandr_dialetos::{traduzir, Dialeto};
//!
//! let t = traduzir(
//!     Dialeto::VisuAlg,
//!     "ola.alg",
//!     "algoritmo \"ola\"\ninicio\nescreval(\"Olá\")\nfimalgoritmo\n",
//! );
//! assert!(t.diagnosticos.is_empty());
//! assert!(t.codigo.contains("escreva(\"Olá\")"));
//! ```

mod arvore;
mod auxiliares;
mod biblioteca_classica;
mod bibliotecas;
mod birl;
mod calango;
mod classico;
mod cursor;
mod compat;
mod dinamica;
mod emissor;
mod guarani;
mod ipt;
mod lexico;
mod mapler;
mod pitugues;
mod portugol;
mod potigol;
mod prisma;
mod recuo;
mod saida;
mod tenda;
mod visualg;

use emissor::{Emissor, Sabor};
use gandr_diagnosticos::Diagnostico;

/// Dialetos que o Gandr sabe traduzir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dialeto {
    /// VisuAlg (`.alg`).
    VisuAlg,
    /// Portugol Studio (`.por`).
    PortugolStudio,
    /// outra linguagem (`.compat`) e Égua clássico (`.egua`).
    Compat,
    /// Pituguês, a outra linguagem com indentação no estilo do Python (`.pitu`, `.pitugues`).
    Pitugues,
    /// Potigol (`.poti`, `.potigol`).
    Potigol,
    /// Mapler (`.mapler`).
    Mapler,
    /// Calango (`.calango`).
    Calango,
    /// Portugol IPT, do Portugol IDE (`.ipt`).
    PortugolIpt,
    /// BIRL (`.birl`), a linguagem dos bordões de academia.
    Birl,
    /// Prisma (`.prisma`), o Lua em português.
    Prisma,
    /// Tenda (`.tenda`).
    Tenda,
    /// Guarani (`.guarani`), que só tem o comando `hai`.
    Guarani,
}

impl Dialeto {
    /// Todos os dialetos, na ordem em que aparecem na documentação.
    pub const TODOS: [Dialeto; 12] = [
        Dialeto::VisuAlg,
        Dialeto::PortugolStudio,
        Dialeto::Compat,
        Dialeto::Pitugues,
        Dialeto::Potigol,
        Dialeto::Mapler,
        Dialeto::Calango,
        Dialeto::PortugolIpt,
        Dialeto::Birl,
        Dialeto::Prisma,
        Dialeto::Tenda,
        Dialeto::Guarani,
    ];

    /// Nome do dialeto para mensagens.
    pub fn nome(self) -> &'static str {
        match self {
            Dialeto::VisuAlg => "VisuAlg",
            Dialeto::PortugolStudio => "Portugol Studio",
            Dialeto::Compat => "outra linguagem",
            Dialeto::Pitugues => "Pituguês",
            Dialeto::Potigol => "Potigol",
            Dialeto::Mapler => "Mapler",
            Dialeto::Calango => "Calango",
            Dialeto::PortugolIpt => "Portugol IPT",
            Dialeto::Birl => "BIRL",
            Dialeto::Prisma => "Prisma",
            Dialeto::Tenda => "Tenda",
            Dialeto::Guarani => "Guarani",
        }
    }

    /// Nome curto, sem acentos nem espaços, usado em `--de` e em `#dialeto`.
    pub fn chave(self) -> &'static str {
        match self {
            Dialeto::VisuAlg => "visualg",
            Dialeto::PortugolStudio => "portugol",
            Dialeto::Compat => "compat",
            Dialeto::Pitugues => "pitugues",
            Dialeto::Potigol => "potigol",
            Dialeto::Mapler => "mapler",
            Dialeto::Calango => "calango",
            Dialeto::PortugolIpt => "ipt",
            Dialeto::Birl => "birl",
            Dialeto::Prisma => "prisma",
            Dialeto::Tenda => "tenda",
            Dialeto::Guarani => "guarani",
        }
    }

    /// Extensões de arquivo do dialeto, sem o ponto; a primeira é a principal.
    pub fn extensoes(self) -> &'static [&'static str] {
        match self {
            Dialeto::VisuAlg => &["alg"],
            Dialeto::PortugolStudio => &["por"],
            Dialeto::Compat => &["compat", "egua"],
            Dialeto::Pitugues => &["pitu", "pitugues"],
            Dialeto::Potigol => &["poti", "potigol"],
            Dialeto::Mapler => &["mapler"],
            Dialeto::Calango => &["calango"],
            Dialeto::PortugolIpt => &["ipt"],
            Dialeto::Birl => &["birl"],
            Dialeto::Prisma => &["prisma"],
            Dialeto::Tenda => &["tenda"],
            Dialeto::Guarani => &["guarani"],
        }
    }

    /// Dialeto pelo nome (`pitugues`, `Pituguês`, `portugol ipt`), pela chave
    /// ou por uma das extensões (`pitu`, `.poti`). Não diferencia maiúsculas
    /// nem acentos.
    pub fn pelo_nome(nome: &str) -> Option<Dialeto> {
        let n: String = gandr_diagnosticos::sem_acentos(nome.trim().trim_start_matches('.'))
            .to_lowercase()
            .chars()
            .filter(|c| !matches!(c, ' ' | '-' | '_'))
            .collect();
        let apelido = match n.as_str() {
            "portugolstudio" => Some(Dialeto::PortugolStudio),
            "egua" | "eguaclassico" => Some(Dialeto::Compat),
            "portugolipt" | "portugolide" => Some(Dialeto::PortugolIpt),
            _ => None,
        };
        apelido.or_else(|| {
            Dialeto::TODOS.into_iter().find(|d| {
                d.chave() == n
                    || gandr_diagnosticos::sem_acentos(d.nome())
                        .to_lowercase()
                        .replace(' ', "")
                        == n
                    || d.extensoes().contains(&n.as_str())
            })
        })
    }

    /// Lista dos dialetos com as extensões, para mensagens de ajuda.
    pub fn lista_para_ajuda() -> String {
        Dialeto::TODOS
            .iter()
            .map(|d| {
                let exts: Vec<String> = d.extensoes().iter().map(|e| format!(".{e}")).collect();
                format!("{} ({})", d.chave(), exts.join(", "))
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Dialeto de um arquivo pela extensão (veja [`Dialeto::extensoes`]).
pub fn dialeto_da_extensao(caminho: &str) -> Option<Dialeto> {
    let ext = caminho.rsplit_once('.')?.1.to_lowercase();
    if caminho.ends_with('/') || ext.contains('/') || ext.contains('\\') {
        return None;
    }
    Dialeto::TODOS
        .into_iter()
        .find(|d| d.extensoes().contains(&ext.as_str()))
}

/// Diretiva de dialeto na primeira linha não vazia do arquivo:
/// `#dialeto potigol`, `// dialeto: calango` ou `# dialeto: pitugues`.
///
/// Devolve o nome escrito e o trecho (em bytes) da linha da diretiva.
fn achar_diretiva(texto: &str) -> Option<(&str, std::ops::Range<usize>)> {
    let mut inicio = 0;
    for linha in texto.split_inclusive('\n') {
        let conteudo = linha.trim_end_matches(['\n', '\r']);
        let t = conteudo.trim().trim_start_matches('\u{feff}');
        if t.is_empty() {
            inicio += linha.len();
            continue;
        }
        let resto = t
            .strip_prefix("#dialeto")
            .filter(|r| r.starts_with(char::is_whitespace))
            .or_else(|| {
                let sem = t
                    .strip_prefix("//")
                    .or_else(|| t.strip_prefix('#'))?
                    .trim_start();
                sem.strip_prefix("dialeto:")
            })?;
        let nome = resto.trim();
        if nome.is_empty() {
            return None;
        }
        return Some((nome, inicio..inicio + conteudo.len()));
    }
    None
}

/// Dialeto pedido pela diretiva `#dialeto nome` (ou `// dialeto: nome`) no
/// topo do arquivo. Um nome desconhecido dá `None`.
pub fn dialeto_da_diretiva(texto: &str) -> Option<Dialeto> {
    achar_diretiva(texto).and_then(|(n, _)| Dialeto::pelo_nome(n))
}

/// Dialeto de um arquivo: a diretiva vale mais que a extensão.
pub fn dialeto_do_arquivo(caminho: &str, texto: &str) -> Option<Dialeto> {
    dialeto_da_diretiva(texto).or_else(|| dialeto_da_extensao(caminho))
}

/// Erro para uma diretiva `#dialeto` com nome desconhecido, se houver.
pub fn erro_da_diretiva(texto: &str) -> Option<Diagnostico> {
    let (nome, faixa) = achar_diretiva(texto)?;
    if Dialeto::pelo_nome(nome).is_some() || !texto[faixa.clone()].trim().starts_with("#dialeto") {
        return None;
    }
    Some(
        Diagnostico::erro("E1512", format!("o dialeto `{nome}` não existe"))
            .em(
                gandr_diagnosticos::Span::new(faixa.start, faixa.end),
                "dialeto desconhecido",
            )
            .sugerindo(format!(
                "os dialetos são: {}",
                Dialeto::TODOS.map(|d| d.chave()).join(", ")
            )),
    )
}

/// Resultado de uma tradução.
#[derive(Debug, Clone)]
pub struct Traducao {
    /// Código Gandr equivalente (vazio se a tradução encontrou erros).
    pub codigo: String,
    /// Erros de sintaxe do dialeto (com posição no texto original) e avisos de migração.
    pub diagnosticos: Vec<Diagnostico>,
    /// Para cada linha do código Gandr (contando de 0), a linha do programa
    /// original (contando de 1). Linhas geradas pelo tradutor apontam para a linha 1.
    pub mapa_linhas: Vec<u32>,
}

impl Traducao {
    /// A tradução tem algum erro (então o código não deve ser executado).
    pub fn tem_erros(&self) -> bool {
        self.diagnosticos.iter().any(|d| d.eh_erro())
    }

    /// Linha original (contando de 1) de uma linha do código Gandr (contando de 0).
    pub fn linha_original(&self, linha_gandr: usize) -> Option<u32> {
        self.mapa_linhas.get(linha_gandr).copied()
    }
}

/// Código de todas as funções auxiliares que os tradutores podem gerar
/// (usado nos testes para conferir que todas compilam).
#[doc(hidden)]
pub fn codigo_das_auxiliares() -> String {
    gandr_sintaxe::com_pontos_e_virgulas(&auxiliares::todas())
}

/// Traduz um programa de um dialeto para Gandr.
///
/// Uma diretiva `#dialeto nome` na primeira linha é tirada antes da análise
/// (a linha fica em branco, para as posições dos erros não mudarem).
pub fn traduzir(d: Dialeto, nome: &str, texto: &str) -> Traducao {
    saida::limpar_renomeados();
    let mut t = traduzir_sem_ponto_e_virgula(d, nome, texto);
    // os tradutores escrevem uma instrução por linha; o `;` de cada uma entra
    // aqui, de uma vez, sem mudar o número de linhas (o mapa continua valendo),
    // e as palavras do Gandr saem na forma oficial, sem acento
    if !t.codigo.is_empty() {
        t.codigo =
            gandr_sintaxe::migrar::sem_acento(&gandr_sintaxe::com_pontos_e_virgulas(&t.codigo));
    }
    for (de, para) in saida::tirar_renomeados() {
        if t.codigo.contains(&para) {
            t.diagnosticos.push(Diagnostico::aviso(
                "W0160",
                format!("`{de}` é uma palavra do Gandr; no código traduzido o nome virou `{para}`"),
            ));
        }
    }
    t
}

fn traduzir_sem_ponto_e_virgula(d: Dialeto, nome: &str, texto: &str) -> Traducao {
    if let Some(erro) = erro_da_diretiva(texto) {
        return Traducao {
            codigo: String::new(),
            diagnosticos: vec![erro],
            mapa_linhas: Vec::new(),
        };
    }
    let sem_diretiva;
    let texto = match achar_diretiva(texto) {
        Some((n, faixa)) if Dialeto::pelo_nome(n).is_some() => {
            let mut t = String::with_capacity(texto.len());
            t.push_str(&texto[..faixa.start]);
            t.push_str(&" ".repeat(faixa.len()));
            t.push_str(&texto[faixa.end..]);
            sem_diretiva = t;
            sem_diretiva.as_str()
        }
        _ => texto,
    };
    match d {
        Dialeto::VisuAlg => {
            let (p, diags) = visualg::analisar(texto);
            emitir(Sabor::VisuAlg, d, nome, &p, diags)
        }
        Dialeto::PortugolStudio => {
            let (p, diags) = portugol::analisar(texto);
            emitir(Sabor::Portugol, d, nome, &p, diags)
        }
        Dialeto::Compat => compat::traduzir(nome, texto),
        Dialeto::Pitugues => pitugues::traduzir(nome, texto),
        Dialeto::Potigol => potigol::traduzir(nome, texto),
        Dialeto::Prisma => prisma::traduzir(nome, texto),
        Dialeto::Tenda => tenda::traduzir(nome, texto),
        Dialeto::Guarani => guarani::traduzir(nome, texto),
        Dialeto::Calango => {
            let (p, diags) = calango::analisar(texto);
            emitir(Sabor::Calango, d, nome, &p, diags)
        }
        Dialeto::Mapler => {
            let (p, diags) = mapler::analisar(texto);
            emitir(Sabor::Mapler, d, nome, &p, diags)
        }
        Dialeto::PortugolIpt => {
            let (p, diags) = ipt::analisar(texto);
            emitir(Sabor::Ipt, d, nome, &p, diags)
        }
        Dialeto::Birl => {
            let (p, diags) = birl::analisar(texto);
            emitir(Sabor::Birl, d, nome, &p, diags)
        }
    }
}

fn comentario_inicial(d: Dialeto, nome: &str) -> String {
    let base = nome.rsplit(['/', '\\']).next().unwrap_or(nome);
    format!(
        "// Traduzido automaticamente de {base} (dialeto {}) pelo Gandr.",
        d.nome()
    )
}

fn emitir(
    sabor: Sabor,
    d: Dialeto,
    nome: &str,
    p: &arvore::Programa,
    mut diags: Vec<Diagnostico>,
) -> Traducao {
    if diags.iter().any(|x| x.eh_erro()) {
        return Traducao {
            codigo: String::new(),
            diagnosticos: diags,
            mapa_linhas: Vec::new(),
        };
    }
    let mut em = Emissor::new(sabor);
    em.programa(p);
    diags.append(&mut em.diags);
    let nivel = if Emissor::usa_poo(p) {
        "poo"
    } else {
        "algoritmos2"
    };
    let cabecalho = if em.s.precisa_nivel_livre() {
        Vec::new()
    } else {
        vec![format!("#nivel {nivel}")]
    };
    let (codigo, mapa_linhas) = em.s.concluir(&cabecalho, &comentario_inicial(d, nome));
    if diags.iter().any(|x| x.eh_erro()) {
        return Traducao {
            codigo: String::new(),
            diagnosticos: diags,
            mapa_linhas: Vec::new(),
        };
    }
    Traducao {
        codigo,
        diagnosticos: diags,
        mapa_linhas,
    }
}
