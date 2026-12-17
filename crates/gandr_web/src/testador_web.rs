//! A aba Testes do editor: roda os arquivos `*.teste.gandr` do projeto.
//!
//! Faz no navegador o mesmo que `gandr testar` (em `gandr_cli::testes`), que
//! lê o disco e mede o tempo com o relógio do sistema. Aqui os arquivos vêm
//! do [`ProjetoWeb`] e cada arquivo de testes roda como programa principal do
//! projeto, com o módulo `testes` no modo coleta. `afirmar.saída` roda outro
//! arquivo do projeto (caminho relativo à pasta do arquivo de testes).

use std::rc::Rc;

use gandr_cli::json::Json;
use gandr_padrao::testador::{self as modulo, Configuracao, ResultadoTeste, Situacao};
use gandr_sintaxe::ast::InstrK;
use gandr_vm::{Captura, Valor};

use crate::projeto::normalizar_nome;
use crate::{compilar_web, diagnosticos_no_mapa, erro_json, Mapa, ProjetoWeb, LIMITE_PADRAO};

/// Funções do topo do arquivo marcadas com `@teste` (como na linha de comando).
fn funcoes_com_teste(texto: &str) -> Vec<String> {
    let r = gandr_sintaxe::analisar(texto);
    let mut nomes = Vec::new();
    for i in &r.programa.instrucoes {
        let mut alvo = &i.tipo;
        while let InstrK::Exportar(dentro) = alvo {
            alvo = &dentro.tipo;
        }
        if let InstrK::Funcao(f) = alvo {
            if f.decoradores.iter().any(|d| d.nome == "teste") {
                if let Some(n) = &f.nome {
                    nomes.push(n.nome.clone());
                }
            }
        }
    }
    nomes
}

/// Pasta de um caminho do projeto ("" para a raiz).
fn pasta_de(caminho: &str) -> &str {
    caminho.rfind('/').map(|i| &caminho[..i]).unwrap_or("")
}

/// `afirmar.saída`: roda `programa` (relativo a `pasta`) com `entrada`.
fn executar_outro(
    projeto: &ProjetoWeb,
    pasta: &str,
    programa: &str,
    entrada: &str,
) -> Result<String, String> {
    let caminho = if pasta.is_empty() {
        normalizar_nome(programa)
    } else {
        normalizar_nome(&format!("{pasta}/{programa}"))
    };
    if !projeto.arquivos.contains_key(&caminho) {
        return Err(format!("não encontrei o programa {programa} no projeto"));
    }
    let falhou = |codigo: &str, mensagem: &str| {
        format!("o programa {programa} parou com o erro {codigo}: {mensagem}")
    };
    let proj = match compilar_web(&projeto.com_principal(&caminho)) {
        Ok(p) => p,
        Err((_, ds)) => {
            let d = ds.iter().find(|d| d.eh_erro());
            return Err(d.map_or_else(
                || format!("o programa {programa} não compilou"),
                |d| falhou(d.codigo, &d.mensagem),
            ));
        }
    };
    let captura = Captura::com_entrada(entrada);
    let saida = captura.saida.clone();
    let mut vm = gandr_cli::nova_vm(Box::new(captura));
    vm.limite_passos = Some(LIMITE_PADRAO);
    if let Err(e) = gandr_cli::executar_projeto(&mut vm, &proj) {
        if e.codigo != "E0000" {
            return Err(falhou(e.codigo, &e.mensagem));
        }
    }
    let s = saida.borrow().clone();
    Ok(s)
}

fn situacao(s: Situacao) -> &'static str {
    match s {
        Situacao::Passou => "passou",
        Situacao::Falhou => "falhou",
        Situacao::Pulado => "pulado",
    }
}

fn teste_json(r: &ResultadoTeste, mapa: &Mapa) -> Json {
    let mut j = Json::objeto()
        .com("nome", r.nome.as_str())
        .com(
            "grupos",
            Json::Lista(r.grupos.iter().map(|g| Json::from(g.as_str())).collect()),
        )
        .com("nome_completo", r.nome_completo())
        .com("situacao", situacao(r.situacao))
        .com("mensagem", r.mensagem.as_deref())
        .com("codigo", r.codigo)
        .com("saida", r.saida.as_str())
        .com("duracao_ms", r.duracao.as_secs_f64() * 1000.0);
    if let Some(t) = r.local {
        let (arquivo, linha, _) = mapa.local(t.inicio);
        let linha = mapa
            .texto_de(arquivo)
            .map_or(linha, |x| modulo::linha_da_declaracao(x, linha, &r.nome));
        j = j.com("local_arquivo", arquivo).com("local_linha", linha);
    }
    if let Some(t) = r.trecho {
        let (arquivo, linha, coluna) = mapa.local(t.inicio);
        j = j
            .com("arquivo", arquivo)
            .com("linha", linha)
            .com("coluna", coluna);
    }
    j
}

/// Roda os testes de um arquivo do projeto.
/// Devolve o JSON do arquivo, as contagens (passou, falhou, pulado) e se o
/// arquivo não compilou ou parou fora de um teste.
fn testar_arquivo(
    projeto: &ProjetoWeb,
    arquivo: &str,
    filtro: Option<&str>,
    limite: u64,
) -> (Json, [usize; 3], bool) {
    let base = Json::objeto().com("arquivo", arquivo);
    let p = projeto.com_principal(arquivo);
    let proj = match compilar_web(&p) {
        Ok(proj) => proj,
        Err((mapa, ds)) => {
            let j = base
                .com("compilou", false)
                .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
                .com("erro", Json::Nulo)
                .com("testes", Json::Lista(Vec::new()));
            return (j, [0; 3], true);
        }
    };
    let mapa = Mapa::de_modulos(&proj.modulos);
    let captura = Captura::default();
    let saida = captura.saida.clone();
    let mut vm = gandr_cli::nova_vm(Box::new(captura));
    let copia = Rc::new(projeto.clone());
    let pasta = pasta_de(arquivo).to_string();
    modulo::configurar(Configuracao {
        coletar: true,
        filtro: filtro.map(str::to_string),
        saida: Some(saida.clone()),
        passos_por_teste: Some(limite),
        executor: Some(Box::new(move |programa: &str, entrada: &str| {
            executar_outro(&copia, &pasta, programa, entrada)
        })),
    });
    // o código de fora dos testes também tem limite
    vm.limite_passos = Some(limite);
    let mut erro = None;
    if let Err(e) = gandr_cli::executar_projeto(&mut vm, &proj) {
        if e.codigo != "E0000" {
            erro = Some(erro_json(&mapa, &e));
        }
    }
    for nome in funcoes_com_teste(p.texto_principal()) {
        let achada = proj
            .nomes_globais
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, n)| n.as_deref() == Some(nome.as_str()))
            .map(|(i, _)| i)
            .find(
                |&i| matches!(vm.globais.get(i), Some(Valor::Funcao(c)) if *c.proto.nome == *nome),
            );
        if let Some(i) = achada {
            modulo::registrar(&nome, vm.globais[i].clone());
        }
    }
    modulo::executar_coletados(&mut vm);
    let resultados = modulo::resultados();
    modulo::reiniciar();
    drop(vm);
    let mut contagem = [0; 3];
    for r in &resultados {
        contagem[match r.situacao {
            Situacao::Passou => 0,
            Situacao::Falhou => 1,
            Situacao::Pulado => 2,
        }] += 1;
    }
    let parou = erro.is_some();
    let j = base
        .com("compilou", true)
        .com("diagnosticos", diagnosticos_no_mapa(&proj.avisos, &mapa))
        .com("erro", erro)
        .com(
            "testes",
            Json::Lista(resultados.iter().map(|r| teste_json(r, &mapa)).collect()),
        );
    (j, contagem, parou)
}

/// Roda todos os `*.teste.gandr` do projeto (ou só `apenas`, se vier).
/// `filtro` escolhe os testes cujo nome completo contém o texto; `limite` é o
/// limite de instruções de cada teste (`None`: 10 milhões).
///
/// Resposta: `{"arquivos": [{arquivo, compilou, diagnosticos, erro, testes:
/// [{nome, grupos, nome_completo, situacao, mensagem, codigo, saida,
/// duracao_ms, arquivo?, linha?, coluna?}]}], "passou", "falhou", "pulado",
/// "com_erro"}`. `com_erro` conta os arquivos que não compilaram ou pararam
/// fora de um teste.
pub fn testar_projeto(
    projeto: &ProjetoWeb,
    apenas: Option<&str>,
    filtro: Option<&str>,
    limite: Option<u64>,
) -> Json {
    let limite = limite.unwrap_or(10_000_000);
    let filtro = filtro.filter(|f| !f.is_empty());
    let alvos: Vec<String> = match apenas.filter(|a| !a.is_empty()) {
        Some(a) => vec![normalizar_nome(a)],
        None => projeto
            .arquivos_de_teste()
            .into_iter()
            .map(String::from)
            .collect(),
    };
    let mut total = [0usize; 3];
    let mut com_erro = 0usize;
    let mut arquivos = Vec::new();
    for a in &alvos {
        let (j, contagem, parou) = testar_arquivo(projeto, a, filtro, limite);
        for (t, c) in total.iter_mut().zip(contagem) {
            *t += c;
        }
        com_erro += usize::from(parou);
        arquivos.push(j);
    }
    Json::objeto()
        .com("arquivos", Json::Lista(arquivos))
        .com("passou", total[0])
        .com("falhou", total[1])
        .com("pulado", total[2])
        .com("com_erro", com_erro)
}
