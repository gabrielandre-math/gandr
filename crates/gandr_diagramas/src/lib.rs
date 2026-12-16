//! Diagramas tirados de programas Gandr.
//!
//! - [`diagrama_classes`]: diagrama de classes UML em Mermaid, PlantUML ou SVG,
//!   com classes, interfaces, mesclas, registros, enumerações e genéricos, e as
//!   relações de herança, implementação, mescla, composição, agregação e
//!   associação (estas três deduzidas dos tipos dos campos).
//! - [`fluxograma`]: fluxograma do programa principal ou de uma função, em
//!   Mermaid (`flowchart TD`) ou SVG.
//!
//! O SVG é gerado aqui mesmo, sem programas de fora.
//!
//! ```
//! use gandr_diagramas::{diagrama_classes, fluxograma, Formato};
//!
//! let r = gandr_sintaxe::analisar(
//!     "classe Animal { nome: texto }\nclasse Gato herda Animal { }\nescreva(\"oi\")",
//! );
//! let classes = diagrama_classes(&r.programa, Formato::Mermaid);
//! assert!(classes.contains("Animal <|-- Gato"));
//! let fluxo = fluxograma(&r.programa, None, Formato::Mermaid).unwrap();
//! assert!(fluxo.starts_with("flowchart TD"));
//! ```

mod camadas;
mod classes;
mod classes_svg;
pub mod fluxo;
mod fluxo_svg;
mod svg;
mod texto;
pub mod uml;

use gandr_sintaxe::ast::Programa;

/// Formato de saída de um diagrama.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Formato {
    /// Texto para o Mermaid (`classDiagram` ou `flowchart TD`).
    Mermaid,
    /// Texto para o PlantUML (só para o diagrama de classes).
    PlantUml,
    /// Imagem SVG pronta.
    Svg,
}

impl Formato {
    /// Lê o nome de um formato: `mermaid`, `plantuml` ou `svg`.
    pub fn de_nome(nome: &str) -> Option<Formato> {
        match nome.to_lowercase().as_str() {
            "mermaid" | "mmd" => Some(Formato::Mermaid),
            "plantuml" | "puml" => Some(Formato::PlantUml),
            "svg" => Some(Formato::Svg),
            _ => None,
        }
    }

    /// Extensão de arquivo usual do formato.
    pub fn extensao(self) -> &'static str {
        match self {
            Formato::Mermaid => "mmd",
            Formato::PlantUml => "puml",
            Formato::Svg => "svg",
        }
    }
}

/// Diagrama de classes de todas as classes, interfaces, mesclas, registros e
/// enumerações declarados no programa.
pub fn diagrama_classes(programa: &Programa, formato: Formato) -> String {
    let modelo = classes::Modelo::de(programa);
    match formato {
        Formato::Mermaid => classes::mermaid(&modelo),
        Formato::PlantUml => classes::plantuml(&modelo),
        Formato::Svg => classes_svg::desenhar(&modelo),
    }
}

/// Fluxograma do programa principal (`nome_funcao` vazio) ou de uma função.
/// Métodos podem ser pedidos como `Classe.método` ou só pelo nome.
///
/// Dá erro quando a função não existe ou quando o formato é PlantUML.
pub fn fluxograma(
    programa: &Programa,
    nome_funcao: Option<&str>,
    formato: Formato,
) -> Result<String, String> {
    if formato == Formato::PlantUml {
        return Err("o fluxograma sai em Mermaid ou SVG; PlantUML não é aceito".into());
    }
    let grafo = fluxo::construir(programa, nome_funcao)?;
    Ok(match formato {
        Formato::Svg => fluxo_svg::desenhar(&grafo),
        _ => fluxo::mermaid(&grafo),
    })
}

/// Fluxograma em SVG para acompanhar a execução: o grafo (com as posições e
/// as contagens de cada nó) e o desenho com os lugares das contagens.
pub fn fluxograma_vivo(
    programa: &Programa,
    nome_funcao: Option<&str>,
) -> Result<(fluxo::Grafo, String), String> {
    let grafo = fluxo::construir(programa, nome_funcao)?;
    let svg = fluxo_svg::desenhar_com(&grafo, true);
    Ok((grafo, svg))
}

#[cfg(test)]
mod testes;
