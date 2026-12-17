//! Tradução para Java (17 ou mais novo) e C# (10 ou mais novo): o código
//! sai com tipos, classes, registros e enumerações do próprio alvo.

use crate::tipado::{Dialeto, Emissor};
use crate::{ArquivoGerado, ModuloEntrada, Opcoes, Tradutor};
use gandr_diagnosticos::Diagnostico;

pub struct Java;
pub struct CSharp;

/// A biblioteca de apoio do Java.
pub const APOIO_JAVA: &str = include_str!("apoio/Gandr.java");
/// A biblioteca de apoio do C#.
pub const APOIO_CS: &str = include_str!("apoio/Gandr.cs");

impl Tradutor for Java {
    fn nome(&self) -> &'static str {
        "Java"
    }

    fn extensao(&self) -> &'static str {
        "java"
    }

    fn traduz_biblioteca(&self) -> bool {
        true
    }

    fn apoio(&self) -> ArquivoGerado {
        ArquivoGerado {
            caminho: "Gandr.java".into(),
            conteudo: APOIO_JAVA.into(),
        }
    }

    fn traduzir_modulo(
        &self,
        modulo: &ModuloEntrada,
        todos: &[ModuloEntrada],
        _opcoes: &Opcoes,
        diags: &mut Vec<Diagnostico>,
    ) -> ArquivoGerado {
        let em = Emissor::novo(Dialeto::Java, modulo, todos);
        let principal = em.principal.clone();
        let (texto, d) = em.traduzir();
        diags.extend(d);
        ArquivoGerado {
            // todos os arquivos na mesma pasta: `javac *.java` compila o programa inteiro
            caminho: format!("{principal}.java"),
            conteudo: texto,
        }
    }
}

impl Tradutor for CSharp {
    fn nome(&self) -> &'static str {
        "C#"
    }

    fn extensao(&self) -> &'static str {
        "cs"
    }

    fn traduz_biblioteca(&self) -> bool {
        true
    }

    fn apoio(&self) -> ArquivoGerado {
        ArquivoGerado {
            caminho: "Gandr.cs".into(),
            conteudo: APOIO_CS.into(),
        }
    }

    fn extras(&self) -> Vec<ArquivoGerado> {
        vec![ArquivoGerado {
            caminho: "Programa.csproj".into(),
            conteudo: concat!(
                "<Project Sdk=\"Microsoft.NET.Sdk\">\n",
                "  <PropertyGroup>\n",
                "    <OutputType>Exe</OutputType>\n",
                "    <TargetFramework>net8.0</TargetFramework>\n",
                "    <Nullable>disable</Nullable>\n",
                "    <ImplicitUsings>enable</ImplicitUsings>\n",
                "    <RollForward>Major</RollForward>\n",
                "  </PropertyGroup>\n",
                "</Project>\n"
            )
            .into(),
        }]
    }

    fn traduzir_modulo(
        &self,
        modulo: &ModuloEntrada,
        todos: &[ModuloEntrada],
        _opcoes: &Opcoes,
        diags: &mut Vec<Diagnostico>,
    ) -> ArquivoGerado {
        let em = Emissor::novo(Dialeto::CSharp, modulo, todos);
        let principal = em.principal.clone();
        let (texto, d) = em.traduzir();
        diags.extend(d);
        ArquivoGerado {
            caminho: format!("{principal}.cs"),
            conteudo: texto,
        }
    }
}
