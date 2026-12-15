//! Dialetos do Gandr: tradutores do VisuAlg, do Portugol Studio e da outra linguagem
//! para código Gandr equivalente.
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
mod bibliotecas;
mod cursor;
mod compat;
mod emissor;
mod lexico;
mod portugol;
mod saida;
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
    /// outra linguagem (`.compat` e `.egua`).
    Compat,
}

impl Dialeto {
    /// Nome do dialeto para mensagens.
    pub fn nome(self) -> &'static str {
        match self {
            Dialeto::VisuAlg => "VisuAlg",
            Dialeto::PortugolStudio => "Portugol Studio",
            Dialeto::Compat => "outra linguagem",
        }
    }
}

/// Dialeto de um arquivo pela extensão: `.alg`, `.por`, `.compat` e `.egua`.
pub fn dialeto_da_extensao(caminho: &str) -> Option<Dialeto> {
    let ext = caminho.rsplit_once('.')?.1.to_lowercase();
    if caminho.ends_with('/') || ext.contains('/') || ext.contains('\\') {
        return None;
    }
    match ext.as_str() {
        "alg" => Some(Dialeto::VisuAlg),
        "por" => Some(Dialeto::PortugolStudio),
        "compat" | "egua" => Some(Dialeto::Compat),
        _ => None,
    }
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
    auxiliares::todas()
}

/// Traduz um programa de um dialeto para Gandr.
pub fn traduzir(d: Dialeto, nome: &str, texto: &str) -> Traducao {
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
        vec![format!("#nível {nivel}")]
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
