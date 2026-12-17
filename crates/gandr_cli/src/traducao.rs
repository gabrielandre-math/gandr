//! `gandr traduzir arquivo.gandr --para python|javascript`: carrega o programa
//! e os módulos que ele importa, verifica cada arquivo e entrega as árvores
//! verificadas ao tradutor (`gandr_tradutores`).

use std::collections::HashMap;
use std::path::Path;

use gandr_diagnosticos::{ordenar, Diagnostico};
use gandr_semantica::{Analise, Contexto};
use gandr_tradutores::{ModuloEntrada, Opcoes, Traducao};

use crate::{normalizar, pacote, Carregador, Modulo, OpcoesProjeto};

/// Resultado de `traduzir_arquivo`: a tradução (ou os erros do programa) e os
/// arquivos carregados, para mostrar os diagnósticos no arquivo certo.
pub struct Traduzido {
    pub traducao: Traducao,
    pub modulos: Vec<Modulo>,
}

/// Traduz o programa em `caminho` (e os módulos que ele importa) para `alvo`
/// (`python` ou `javascript`). Erros de sintaxe ou de tipo do programa vêm em
/// `traducao.diagnosticos`, sem arquivos.
pub fn traduzir_arquivo(
    caminho: &Path,
    alvo: &dyn gandr_tradutores::Tradutor,
    opcoes: &Opcoes,
    ler: &dyn Fn(&Path) -> Option<String>,
) -> Traduzido {
    let Some(texto) = ler(caminho) else {
        return Traduzido {
            traducao: Traducao {
                arquivos: Vec::new(),
                diagnosticos: vec![Diagnostico::erro(
                    "E2039",
                    format!("não consegui ler {}", caminho.display()),
                )],
            },
            modulos: Vec::new(),
        };
    };
    let nome = caminho
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let projeto = match OpcoesProjeto::do_caminho(caminho, ler) {
        Ok(p) => p,
        Err(d) => {
            return Traduzido {
                traducao: Traducao {
                    arquivos: Vec::new(),
                    diagnosticos: vec![d],
                },
                modulos: Vec::new(),
            }
        }
    };
    let (modulos, analises, avisos) = match verificar(caminho, &nome, &texto, ler, &projeto) {
        Ok(r) => r,
        Err((modulos, diagnosticos)) => {
            return Traduzido {
                traducao: Traducao {
                    arquivos: Vec::new(),
                    diagnosticos,
                },
                modulos,
            }
        }
    };
    let raiz = normalizar(caminho)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    // os arquivos de um pacote podem estar fora da pasta do programa (no
    // cache ou em outra pasta): na tradução eles ficam em `pacotes/<nome>/`
    let relativo = |chave: &str| -> String {
        let p = Path::new(chave);
        if let Some(no_pacote) = projeto.pacotes.nome_no_pacote(p) {
            let r = Path::new("pacotes").join(no_pacote).with_extension("");
            return r.to_string_lossy().replace('\\', "/");
        }
        let r = p.strip_prefix(&raiz).unwrap_or(p).with_extension("");
        r.to_string_lossy().replace('\\', "/")
    };
    // os módulos da biblioteca escritos em Gandr (`estruturas`, `algoritmos`)
    // são traduzidos junto só nos alvos que sabem (o Java); nos outros o
    // `importar` deles dá E4002 no código do aluno
    let entradas: Vec<ModuloEntrada> = modulos
        .iter()
        .zip(analises.iter())
        .filter(|(m, _)| alvo.traduz_biblioteca() || !crate::eh_modulo_embutido(m))
        .map(|(m, a)| ModuloEntrada {
            caminho: relativo(&m.chave),
            programa: &m.arvore,
            analise: a,
            importacoes: m
                .resolucao
                .iter()
                .map(|(t, c)| (t.clone(), relativo(c)))
                .collect::<HashMap<_, _>>(),
            texto: &m.fonte.texto,
            base: m.base,
        })
        .collect();
    // o principal primeiro (o carregador guarda as dependências antes)
    let mut ordem: Vec<usize> = (0..entradas.len()).collect();
    ordem.sort_by_key(|&i| entradas[i].base != 0);
    let entradas: Vec<ModuloEntrada> = {
        let mut v: Vec<Option<ModuloEntrada>> = entradas.into_iter().map(Some).collect();
        ordem.iter().filter_map(|&i| v[i].take()).collect()
    };
    let mut traducao = gandr_tradutores::traduzir(alvo, &entradas, opcoes);
    let mut diagnosticos = avisos;
    diagnosticos.append(&mut traducao.diagnosticos);
    traducao.diagnosticos = diagnosticos;
    drop(entradas);
    Traduzido { traducao, modulos }
}

/// Resultado de `gerar_c`: o C (se deu certo), os diagnósticos e os
/// arquivos carregados, para mostrar os diagnósticos no arquivo certo.
pub struct GeradoC {
    pub c: Option<String>,
    pub diagnosticos: Vec<Diagnostico>,
    pub modulos: Vec<Modulo>,
}

/// `gandr compilar --para c`: verifica o programa (um arquivo só) e gera o C
/// pelo back-end `gandr_c`. As construções fora do subconjunto dão E4101,
/// E4102 ou E4103.
pub fn gerar_c(caminho: &Path, ler: &dyn Fn(&Path) -> Option<String>) -> GeradoC {
    let falha = |d: Diagnostico| GeradoC {
        c: None,
        diagnosticos: vec![d],
        modulos: Vec::new(),
    };
    let Some(texto) = ler(caminho) else {
        return falha(Diagnostico::erro(
            "E2039",
            format!("não consegui ler {}", caminho.display()),
        ));
    };
    let nome = caminho
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let projeto = match OpcoesProjeto::do_caminho(caminho, ler) {
        Ok(p) => p,
        Err(d) => return falha(d),
    };
    let (modulos, analises, avisos) = match verificar(caminho, &nome, &texto, ler, &projeto) {
        Ok(r) => r,
        Err((modulos, diagnosticos)) => {
            return GeradoC {
                c: None,
                diagnosticos,
                modulos,
            }
        }
    };
    let mut diagnosticos = avisos;
    // o principal é o que começa na posição 0 (o carregador guarda as
    // dependências antes, com posições depois dele)
    let Some(i) = modulos.iter().position(|m| m.base == 0) else {
        return GeradoC {
            c: None,
            diagnosticos,
            modulos,
        };
    };
    let m = &modulos[i];
    let entrada = gandr_c::Entrada {
        programa: &m.arvore,
        analise: &analises[i],
        texto: &m.fonte.texto,
        base: m.base,
        arquivo: &nome,
    };
    let c = match gandr_c::gerar(&entrada) {
        Ok(c) => Some(c),
        Err(mut d) => {
            diagnosticos.append(&mut d);
            None
        }
    };
    GeradoC {
        c,
        diagnosticos,
        modulos,
    }
}

type Verificado = (Vec<Modulo>, Vec<Analise>, Vec<Diagnostico>);

/// Carrega e verifica os arquivos, como `compilar_projeto_com`, mas guarda as
/// análises (a tradução precisa delas) e não gera bytecode.
fn verificar(
    caminho: &Path,
    nome: &str,
    texto: &str,
    ler: &dyn Fn(&Path) -> Option<String>,
    opcoes: &OpcoesProjeto,
) -> Result<Verificado, (Vec<Modulo>, Vec<Diagnostico>)> {
    let caminho = &normalizar(caminho);
    let raiz = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut c = Carregador {
        ler,
        opcoes,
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
    c.carregar(caminho, nome.to_string(), texto.to_string());
    c.marcar_dinamicos();
    let Carregador {
        modulos, mut diags, ..
    } = c;
    if diags.iter().any(|d| d.eh_erro()) {
        ordenar(&mut diags);
        return Err((modulos, diags));
    }
    let mut ctx = Contexto::new();
    let varios = modulos.len() > 1;
    let mut analises = Vec::new();
    for m in &modulos {
        ctx.resolucao = m.resolucao.clone();
        if varios {
            ctx.novo_modulo(&m.chave);
        }
        let a = gandr_semantica::verificar(&m.arvore, &mut ctx);
        ctx.modulos.insert(m.chave.clone(), a.exportados.clone());
        // avisos e dicas dos módulos embutidos não são do aluno
        let embutido = crate::eh_modulo_embutido(m);
        diags.extend(
            a.diagnosticos
                .iter()
                .filter(|d| !embutido || d.eh_erro())
                .cloned(),
        );
        analises.push(a);
    }
    pacote::aplicar_niveis_proprios(&modulos, &mut diags);
    ordenar(&mut diags);
    diags.dedup_by(|a, b| {
        a.codigo == b.codigo && a.mensagem == b.mensagem && a.span_principal() == b.span_principal()
    });
    if diags.iter().any(|d| d.eh_erro()) {
        return Err((modulos, diags));
    }
    Ok((modulos, analises, diags))
}
