//! Tradução de programas Gandr para outras linguagens (Python 3 e JavaScript).
//!
//! A tradução trabalha sobre a árvore já verificada: o verificador diz o tipo
//! de cada expressão, a que declaração cada nome se refere e qual método da
//! biblioteca cada chamada usa. Com isso o tradutor escolhe a operação certa
//! no alvo (divisão inteira, inteiros como `BigInt` no JavaScript, igualdade
//! estrutural) e chama as funções da biblioteca pelo mesmo nome que elas têm
//! no Gandr, num pequeno módulo de apoio gerado junto (`gandr_apoio.py` ou
//! `gandr_apoio.js`).
//!
//! Construções sem tradução fiel (`medir`, `contar operações`, `memória()`,
//! `pausar()`, desenhos) dão o erro E4001; com a opção `forçar` a tradução
//! sai assim mesmo, com um comentário no lugar.

use gandr_diagnosticos::Diagnostico;
use gandr_semantica::Analise;
use gandr_sintaxe::ast::Programa;
use std::collections::HashMap;

mod biblioteca;
mod comum;
mod emissor;
mod java;
mod javascript;
mod python;
mod tipado;

pub use biblioteca::{implementada, IMPLEMENTADAS};
pub use java::{CSharp, Java};
pub use javascript::JavaScript;
pub use python::Python;

/// Um arquivo `.gandr` do programa, já verificado.
pub struct ModuloEntrada<'a> {
    /// Caminho relativo à pasta do programa principal, sem a extensão e com
    /// `/` entre as pastas: `principal`, `_modulos/geometria`.
    pub caminho: String,
    pub programa: &'a Programa,
    pub analise: &'a Analise,
    /// Texto de cada `importar` do arquivo (como o aluno escreveu) e o
    /// caminho do módulo que ele carrega, no formato de [`ModuloEntrada::caminho`].
    pub importacoes: HashMap<String, String>,
    /// Texto do arquivo, para os trechos dos diagnósticos.
    pub texto: &'a str,
    /// Posição do arquivo entre todos (as posições dos trechos começam aqui).
    pub base: u32,
}

/// Opções da tradução.
#[derive(Debug, Clone, Default)]
pub struct Opcoes {
    /// Traduz mesmo com construções sem tradução fiel, deixando um
    /// comentário no lugar (`gandr traduzir --forçar`).
    pub forcar: bool,
}

/// Um arquivo gerado pela tradução.
#[derive(Debug, Clone, PartialEq)]
pub struct ArquivoGerado {
    /// Caminho relativo à pasta de saída, com `/`.
    pub caminho: String,
    pub conteudo: String,
}

/// Resultado de uma tradução.
#[derive(Debug, Default)]
pub struct Traducao {
    /// Os módulos traduzidos (o principal primeiro) e o módulo de apoio.
    pub arquivos: Vec<ArquivoGerado>,
    pub diagnosticos: Vec<Diagnostico>,
}

impl Traducao {
    /// Algum erro impediu a tradução (sem `forçar`)?
    pub fn tem_erros(&self) -> bool {
        self.diagnosticos.iter().any(|d| d.eh_erro())
    }

    /// O arquivo traduzido do programa principal.
    pub fn principal(&self) -> Option<&ArquivoGerado> {
        self.arquivos.first()
    }
}

/// Uma linguagem de destino.
pub trait Tradutor {
    /// Nome da linguagem para o aluno: `Python`, `JavaScript`.
    fn nome(&self) -> &'static str;
    /// Extensão dos arquivos gerados, sem o ponto.
    fn extensao(&self) -> &'static str;
    /// O módulo de apoio, com as funções da biblioteca do Gandr.
    fn apoio(&self) -> ArquivoGerado;
    /// O alvo traduz também os módulos da biblioteca escritos em Gandr
    /// (`estruturas`, `algoritmos`), como os módulos do aluno.
    fn traduz_biblioteca(&self) -> bool {
        false
    }
    /// Arquivos extras que o alvo precisa (o `package.json` do JavaScript).
    fn extras(&self) -> Vec<ArquivoGerado> {
        Vec::new()
    }
    /// Traduz um arquivo. `todos` são todos os arquivos do programa (para
    /// achar o que cada `importar` carrega).
    fn traduzir_modulo(
        &self,
        modulo: &ModuloEntrada,
        todos: &[ModuloEntrada],
        opcoes: &Opcoes,
        diags: &mut Vec<Diagnostico>,
    ) -> ArquivoGerado;
}

/// O tradutor de uma linguagem pelo nome (`python`, `javascript`, `js`).
pub fn tradutor(nome: &str) -> Option<Box<dyn Tradutor>> {
    match gandr_diagnosticos::sem_acentos(nome)
        .to_lowercase()
        .as_str()
    {
        "python" | "py" | "python3" => Some(Box::new(Python)),
        "javascript" | "js" | "node" => Some(Box::new(JavaScript)),
        "java" => Some(Box::new(Java)),
        // o C# entra quando o apoio (`Gandr.cs`) estiver completo
        "csharp" | "c#" | "cs" | "c-sharp" if cfg!(test) => Some(Box::new(CSharp)),
        _ => None,
    }
}

/// Traduz todos os arquivos de um programa (o principal primeiro).
pub fn traduzir(alvo: &dyn Tradutor, modulos: &[ModuloEntrada], opcoes: &Opcoes) -> Traducao {
    let mut t = Traducao::default();
    for m in modulos {
        let a = alvo.traduzir_modulo(m, modulos, opcoes, &mut t.diagnosticos);
        t.arquivos.push(a);
    }
    t.arquivos.push(alvo.apoio());
    t.arquivos.extend(alvo.extras());
    if opcoes.forcar {
        // com `forçar`, o que seria erro vira aviso: a tradução sai assim mesmo
        for d in &mut t.diagnosticos {
            if d.eh_erro() {
                d.severidade = gandr_diagnosticos::Severidade::Aviso;
            }
        }
    }
    t
}
