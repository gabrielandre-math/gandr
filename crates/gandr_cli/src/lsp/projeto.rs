//! Análise de um arquivo e dos módulos que ele importa, guardando o que o
//! servidor de linguagem e o depurador precisam: árvores, análises, o
//! contexto da verificação (globais, classes) e os diagnósticos.
//!
//! É o mesmo caminho de `compilar_projeto`, com três diferenças: a semântica
//! roda mesmo com erros de sintaxe (para o editor ainda saber tipos e
//! declarações de um arquivo pela metade), um nível pode vir de fora (a
//! configuração `gandr.nivel`) e nada se perde no fim.

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

use gandr_diagnosticos::{ordenar, Diagnostico, Span};
use gandr_semantica::{Analise, Contexto};
use gandr_sintaxe::ast::Nivel;

use crate::{modulo_de, nomes_globais, normalizar, Carregador, Modulo, Projeto};

/// Um arquivo analisado com tudo o que ele importa.
pub struct Analisado {
    /// Dependências primeiro; o arquivo principal tem base 0.
    pub modulos: Vec<Modulo>,
    /// Uma análise por módulo (`None` se a verificação daquele módulo falhou).
    pub analises: Vec<Option<Analise>>,
    pub ctx: Contexto,
    pub diagnosticos: Vec<Diagnostico>,
    /// Havia erros de sintaxe (os erros de tipo não são mostrados, para não
    /// enterrar o primeiro erro em consequências dele).
    pub erros_sintaxe: bool,
}

impl Analisado {
    /// Índice do módulo principal (o de base 0).
    pub fn principal(&self) -> usize {
        self.modulos.iter().position(|m| m.base == 0).unwrap_or(0)
    }

    /// Módulo (índice) de uma posição do projeto.
    pub fn indice_do_modulo(&self, pos: u32) -> Option<usize> {
        let m = modulo_de(&self.modulos, pos)?;
        self.modulos.iter().position(|x| x.base == m.base)
    }

    /// Caminho do arquivo de um módulo.
    pub fn caminho(&self, i: usize) -> PathBuf {
        PathBuf::from(&self.modulos[i].chave)
    }
}

/// Analisa `texto` (o arquivo `caminho`) e o que ele importa. `ler` lê os
/// outros arquivos (os abertos no editor primeiro, depois o disco).
pub fn analisar(
    caminho: &Path,
    nome: &str,
    texto: &str,
    ler: &dyn Fn(&Path) -> Option<String>,
    nivel: Option<Nivel>,
) -> Analisado {
    let caminho = normalizar(caminho);
    let raiz = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
    let (opcoes, erro_pacote) = match crate::OpcoesProjeto::do_caminho(&caminho, ler) {
        Ok(o) => (o, None),
        Err(d) => (crate::OpcoesProjeto::default(), Some(d)),
    };
    let mut c = Carregador {
        ler,
        opcoes: &opcoes,
        modulos: Vec::new(),
        feitos: HashMap::new(),
        em_andamento: Vec::new(),
        proximo_id: 0,
        proxima_base: 0,
        diags: Vec::new(),
        raiz,
        prefixo: Path::new(nome)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default(),
        estaticos: Default::default(),
        alvos_dinamicos: Default::default(),
    };
    let carregado = catch_unwind(AssertUnwindSafe(|| {
        c.carregar(&caminho, nome.to_string(), texto.to_string());
    }));
    c.marcar_dinamicos();
    let Carregador {
        mut modulos,
        mut diags,
        ..
    } = c;
    diags.extend(erro_pacote);
    if carregado.is_err() {
        diags.push(Diagnostico::erro(
            "E1000",
            "o servidor de linguagem não conseguiu analisar este arquivo",
        ));
    }
    if let Some(n) = nivel {
        for m in &mut modulos {
            if m.arvore.nivel.is_none() {
                m.arvore.nivel = Some((n, Span::default()));
            }
        }
    }
    let erros_sintaxe = diags.iter().any(|d| d.eh_erro());
    let mut ctx = Contexto::new();
    let varios = modulos.len() > 1;
    let mut analises = Vec::new();
    let mut semanticos = Vec::new();
    for m in &modulos {
        let r = catch_unwind(AssertUnwindSafe(|| {
            ctx.resolucao = m.resolucao.clone();
            if varios {
                ctx.novo_modulo(&m.chave);
            }
            let a = gandr_semantica::verificar(&m.arvore, &mut ctx);
            ctx.modulos.insert(m.chave.clone(), a.exportados.clone());
            a
        }));
        match r {
            Ok(a) => {
                let embutido = crate::eh_modulo_embutido(m);
                semanticos.extend(
                    a.diagnosticos
                        .iter()
                        .filter(|d| !embutido || d.eh_erro())
                        .cloned(),
                );
                analises.push(Some(a));
            }
            Err(_) => analises.push(None),
        }
    }
    if !erros_sintaxe {
        diags.extend(semanticos);
        crate::pacote::aplicar_niveis_proprios(&modulos, &mut diags);
    }
    ordenar(&mut diags);
    diags.dedup_by(|a, b| {
        a.codigo == b.codigo && a.mensagem == b.mensagem && a.span_principal() == b.span_principal()
    });
    Analisado {
        modulos,
        analises,
        ctx,
        diagnosticos: diags,
        erros_sintaxe,
    }
}

/// Compila uma análise sem erros num projeto pronto para rodar.
pub fn compilar(a: Analisado) -> Result<Projeto, (Vec<Modulo>, Vec<Diagnostico>)> {
    if a.diagnosticos.iter().any(|d| d.eh_erro()) || a.analises.iter().any(Option::is_none) {
        let mut d = a.diagnosticos;
        if !d.iter().any(|d| d.eh_erro()) {
            d.push(Diagnostico::erro(
                "E1000",
                "não consegui verificar o programa",
            ));
        }
        return Err((a.modulos, d));
    }
    let protos = a
        .modulos
        .iter()
        .zip(a.analises.iter())
        .map(|(m, an)| gandr_compilador::compilar(&m.arvore, an.as_ref().unwrap(), false))
        .collect();
    Ok(Projeto {
        dinamicos: crate::modulos_dinamicos(&a.modulos, &a.ctx),
        nglobais: a.ctx.globais.len(),
        nomes_globais: nomes_globais(&a.ctx),
        avisos: a.diagnosticos,
        protos,
        modulos: a.modulos,
    })
}
