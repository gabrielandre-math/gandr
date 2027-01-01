//! O Gandr no navegador.
//!
//! Esta crate junta o que o editor web precisa (verificar, executar, rastrear,
//! formatar, diagramas, traduzir dialetos e explicar erros) numa API pequena
//! que recebe textos e devolve textos JSON. Compilada para
//! `wasm32-unknown-unknown`, ela vira o `gandr.wasm` do site; as funções
//! exportadas para o JavaScript estão em [`abi`] (o protocolo está descrito
//! lá). Os testes chamam as funções Rust daqui diretamente.
//!
//! Todas as posições em JSON começam em 1. A coluna conta unidades UTF-16,
//! como os índices das strings do JavaScript, para o editor marcar o lugar
//! certo mesmo com acentos e emojis.

pub mod abi;
pub mod cenas_web;
pub mod complexidade_web;
#[cfg(not(target_arch = "wasm32"))]
pub mod despachar;
pub mod entrada_web;
pub mod projeto;
pub mod terminal;
pub mod testador_web;
pub mod uml_web;
pub mod viagem_web;

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use gandr_cli::json::Json;
use gandr_cli::rastreio::{self, OpcoesRastreio};
use gandr_cli::Projeto;
use gandr_diagnosticos::{sem_acentos, Diagnostico, Span};
use gandr_sintaxe::ast::{InstrK, MembroK, Programa};
use gandr_sintaxe::token::{ParteTexto, Tk};
use gandr_vm::Captura;

pub use cenas_web::viagem_cenas;
pub use complexidade_web::{complexidade_funcoes, complexidade_medir};
#[cfg(not(target_arch = "wasm32"))]
pub use despachar::despachar;
pub use entrada_web::executar_interativo;
pub use projeto::{Mapa, ProjetoWeb};
pub use terminal::{repl_avaliar, repl_reiniciar};
pub use testador_web::testar_projeto;
pub use uml_web::{uml_gerar, uml_tipos};
pub use viagem_web::{
    viagem_avaliar, viagem_csv, viagem_fechar, viagem_fluxo, viagem_fluxos, viagem_gravar,
    viagem_mesa, viagem_partes, viagem_passos, viagem_procurar,
};

/// Nome do arquivo do editor (aparece nas mensagens e no rastro).
pub const NOME_ARQUIVO: &str = "programa.gandr";

/// Limite de instruções da máquina quando a página não diz outro
/// (o botão Parar do editor encerra antes, se o aluno quiser).
pub const LIMITE_PADRAO: u64 = 200_000_000;

/// A partir deste limite a execução é sem limite: o editor manda
/// `Number.MAX_SAFE_INTEGER` (2^53 - 1) quando o exercício não marca um.
pub const SEM_LIMITE: u64 = 1 << 52;

/// Prepara a máquina de uma execução: o limite de passos (sem número, o
/// padrão; de [`SEM_LIMITE`] para cima, nenhum, como numa IDE) e, sem limite,
/// o código nativo (Cranelift) fora do WebAssembly, como no `gandr executar`.
/// Os resultados e os contadores são os mesmos com ou sem ele.
pub fn preparar_execucao(vm: &mut gandr_vm::Vm, limite: Option<u64>) {
    vm.limite_passos = match limite {
        None => Some(LIMITE_PADRAO),
        Some(l) if l >= SEM_LIMITE => None,
        Some(l) => Some(l),
    };
    if vm.limite_passos.is_none() {
        gandr_cli::ligar_nativo(vm);
    }
}

/// Passos gravados no rastro quando a página não diz outro número.
pub const PASSOS_PADRAO: usize = 5_000;

// ----- posições --------------------------------------------------------------------------

/// Linha (a partir de 1) e coluna em unidades UTF-16 (a partir de 1) de um byte do texto.
pub fn posicao(texto: &str, byte: u32) -> (usize, usize) {
    let mut b = (byte as usize).min(texto.len());
    while !texto.is_char_boundary(b) {
        b -= 1;
    }
    let antes = &texto[..b];
    let linha = antes.bytes().filter(|&c| c == b'\n').count() + 1;
    let inicio = antes.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let coluna = texto[inicio..b].encode_utf16().count() + 1;
    (linha, coluna)
}

fn posicao_json(texto: &str, byte: u32) -> Json {
    let (l, c) = posicao(texto, byte);
    Json::objeto().com("linha", l).com("coluna", c)
}

// ----- diagnósticos ----------------------------------------------------------------------

/// Um diagnóstico em JSON, com as posições no texto do editor:
/// `{"codigo", "severidade", "mensagem", "titulo", "arquivo", "linha", "coluna",
///   "fim": {"linha", "coluna"}, "explicacao", "sugestao", "notas",
///   "rotulos": [...], "pilha": [{"funcao", "arquivo", "linha", "coluna"}]}`.
/// Sem trecho no código, `arquivo`, `linha`, `coluna` e `fim` são `null`.
pub fn diagnostico_json(d: &Diagnostico, texto: &str) -> Json {
    diagnostico_no_mapa(d, &Mapa::unico(NOME_ARQUIVO, texto))
}

/// Como [`diagnostico_json`], para um projeto de vários arquivos: `arquivo`
/// diz em qual arquivo do projeto está cada posição.
pub fn diagnostico_no_mapa(d: &Diagnostico, mapa: &Mapa) -> Json {
    let mut j = Json::objeto()
        .com("codigo", d.codigo)
        .com("severidade", d.severidade.nome())
        .com("mensagem", d.mensagem.clone())
        .com("titulo", gandr_diagnosticos::titulo_do_codigo(d.codigo));
    match d.span_principal() {
        Some(s) => {
            let (a, l, c) = mapa.local(s.inicio);
            j.inserir("arquivo", a);
            j.inserir("linha", l);
            j.inserir("coluna", c);
            let (_, fl, fc) = mapa.local(s.fim.max(s.inicio));
            j.inserir("fim", Json::objeto().com("linha", fl).com("coluna", fc));
        }
        None => {
            j.inserir("arquivo", Json::Nulo);
            j.inserir("linha", Json::Nulo);
            j.inserir("coluna", Json::Nulo);
            j.inserir("fim", Json::Nulo);
        }
    }
    let rotulos: Vec<Json> = d
        .rotulos
        .iter()
        .map(|r| {
            let (a, l, c) = mapa.local(r.span.inicio);
            let (_, fl, fc) = mapa.local(r.span.fim.max(r.span.inicio));
            Json::objeto()
                .com("arquivo", a)
                .com("linha", l)
                .com("coluna", c)
                .com("fim", Json::objeto().com("linha", fl).com("coluna", fc))
                .com("mensagem", r.mensagem.clone())
                .com("principal", r.principal)
        })
        .collect();
    let pilha: Vec<Json> = d
        .pilha
        .iter()
        .map(|q| {
            let (a, l, c) = mapa.local(q.span.inicio);
            Json::objeto()
                .com("funcao", q.funcao.clone())
                .com("arquivo", a)
                .com("linha", l)
                .com("coluna", c)
        })
        .collect();
    j.com("explicacao", d.explicacao.clone())
        .com("sugestao", d.sugestao.clone())
        .com(
            "notas",
            Json::Lista(d.notas.iter().map(|n| Json::from(n.as_str())).collect()),
        )
        .com("rotulos", Json::Lista(rotulos))
        .com("pilha", Json::Lista(pilha))
}

fn diagnosticos_json(ds: &[Diagnostico], texto: &str) -> Json {
    diagnosticos_no_mapa(ds, &Mapa::unico(NOME_ARQUIVO, texto))
}

pub(crate) fn diagnosticos_no_mapa(ds: &[Diagnostico], mapa: &Mapa) -> Json {
    Json::Lista(ds.iter().map(|d| diagnostico_no_mapa(d, mapa)).collect())
}

// ----- compilação ------------------------------------------------------------------------

/// Compila o texto do editor como um projeto de um arquivo só.
pub fn compilar(codigo: &str) -> Result<Projeto, Vec<Diagnostico>> {
    compilar_web(&ProjetoWeb::de_um(codigo)).map_err(|(_, d)| d)
}

/// Compila o programa principal de um projeto; os `importar ... de "arquivo"`
/// leem os outros arquivos do projeto (a biblioteca padrão funciona como
/// sempre). No erro, devolve também o mapa de posições dos arquivos lidos.
pub fn compilar_web(p: &ProjetoWeb) -> Result<Projeto, (Mapa, Vec<Diagnostico>)> {
    let ler = |caminho: &Path| p.ler_arquivo(caminho);
    gandr_cli::compilar_projeto(
        Path::new(&p.principal),
        &p.principal,
        p.texto_principal(),
        &ler,
    )
    .map_err(|(modulos, d)| {
        let mapa = if modulos.is_empty() {
            Mapa::unico(&p.principal, p.texto_principal())
        } else {
            Mapa::de_modulos(&modulos)
        };
        (mapa, d)
    })
}

/// Erros, avisos e dicas do código (lista JSON de [`diagnostico_json`]).
pub fn verificar(codigo: &str) -> Json {
    verificar_projeto(&ProjetoWeb::de_um(codigo))
}

/// O servidor de linguagem para o editor: completar (inclusive depois do
/// ponto, pelo tipo), ajuda de assinatura, hover, ir para a definição e
/// renomear, as mesmas respostas do `gandr lsp`. `ativo` é o arquivo do
/// projeto onde está o cursor e `params` o JSON do pedido do protocolo sem o
/// `textDocument`. Responde `{"resultado": ...}` ou `{"erro": mensagem}`, com
/// os nomes dos arquivos do projeto no lugar dos endereços.
pub fn lsp(p: &ProjetoWeb, ativo: &str, metodo: &str, params: &str) -> Json {
    let arquivos: Vec<(String, String)> = p
        .arquivos
        .iter()
        .filter(|(n, _)| n.ends_with(".gandr"))
        .map(|(n, t)| (n.clone(), t.clone()))
        .collect();
    let params = Json::ler(params).unwrap_or_else(|_| Json::objeto());
    let ativo = projeto::normalizar_nome(ativo);
    gandr_cli::lsp::sessao::consultar(&arquivos, &ativo, metodo, params)
}

/// Erros, avisos e dicas do arquivo principal do projeto e dos arquivos que
/// ele importa (cada diagnóstico diz o `arquivo`).
pub fn verificar_projeto(p: &ProjetoWeb) -> Json {
    match compilar_web(p) {
        Ok(proj) => diagnosticos_no_mapa(&proj.avisos, &Mapa::de_modulos(&proj.modulos)),
        Err((mapa, ds)) => diagnosticos_no_mapa(&ds, &mapa),
    }
}

pub(crate) fn erro_json(mapa: &Mapa, e: &gandr_vm::ErroExec) -> Json {
    match e.span {
        Some(s) => {
            let (a, l, c) = mapa.local(s.inicio);
            Json::objeto()
                .com("codigo", e.codigo)
                .com("mensagem", e.mensagem.clone())
                .com("arquivo", a)
                .com("linha", l)
                .com("coluna", c)
        }
        None => Json::objeto()
            .com("codigo", e.codigo)
            .com("mensagem", e.mensagem.clone())
            .com("arquivo", Json::Nulo)
            .com("linha", Json::Nulo)
            .com("coluna", Json::Nulo),
    }
}

pub(crate) fn contadores_json(c: &gandr_vm::Contadores) -> Json {
    Json::objeto()
        .com("passos", c.passos)
        .com("comparacoes", c.comparacoes)
        .com("atribuicoes", c.atribuicoes)
        .com("acessos", c.acessos)
        .com("chamadas", c.chamadas)
        .com("alocacoes", c.alocacoes)
        .com("trocas", c.trocas)
}

/// Compila e roda o programa com a entrada dada (uma linha por `leia`).
/// Devolve `{"saida", "erro": null | {"codigo", "mensagem", "arquivo", "linha",
/// "coluna"}, "compilou", "diagnosticos", "contadores", "figuras"}`. O erro de
/// execução também aparece em `diagnosticos`, com explicação, sugestão e pilha.
pub fn executar(codigo: &str, entrada: &str, limite: Option<u64>) -> Json {
    executar_projeto(&ProjetoWeb::de_um(codigo), entrada, limite)
}

/// Como [`executar`], rodando o arquivo principal de um projeto. A `saida` é
/// sempre o texto, como no terminal; `figuras` diz quais trechos dela também
/// são figuras SVG (o desenho de `desenhar` e o `mostrar()` de gráficos e
/// imagens), e `web/desenhos.js` troca cada trecho pela figura.
pub fn executar_projeto(p: &ProjetoWeb, entrada: &str, limite: Option<u64>) -> Json {
    let proj = match compilar_web(p) {
        Ok(proj) => proj,
        Err((mapa, ds)) => {
            return Json::objeto()
                .com("saida", "")
                .com("erro", Json::Nulo)
                .com("compilou", false)
                .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
                .com("contadores", Json::Nulo)
        }
    };
    let _pasta = p.abrir_pasta();
    let mapa = Mapa::de_modulos(&proj.modulos);
    let mut captura = Captura::com_entrada(entrada);
    let saida = captura.saida.clone();
    let figuras = Rc::new(RefCell::new(Vec::new()));
    captura.figuras = Some(figuras.clone());
    let mut vm = gandr_cli::nova_vm(Box::new(captura));
    preparar_execucao(&mut vm, limite);
    let mut ds = proj.avisos.clone();
    let r = gandr_cli::executar_projeto(&mut vm, &proj);
    let contadores = vm.contadores;
    drop(vm);
    // E0000 é o fim pedido pelo próprio programa (sistema.sair), não um erro.
    let erro = r.err().filter(|e| e.codigo != "E0000");
    if let Some(e) = &erro {
        ds.push(e.para_diagnostico());
    }
    let saida = saida.borrow().clone();
    let figuras = figuras_json(&saida, &figuras.borrow());
    Json::objeto()
        .com("saida", saida)
        .com("erro", erro.as_ref().map(|e| erro_json(&mapa, e)))
        .com("compilou", true)
        .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
        .com("contadores", contadores_json(&contadores))
        .com("figuras", figuras)
}

/// As figuras da saída (o desenho de `desenhar`, gráficos e imagens), cada uma no lugar do seu
/// texto: `[{inicio, fim, formato, conteudo}]`, com `inicio` e `fim` contados
/// em unidades UTF-16 da `saida` (os índices de texto do JavaScript).
pub(crate) fn figuras_json(saida: &str, figuras: &[gandr_vm::Figura]) -> Json {
    let utf16 = |bytes: usize| saida.get(..bytes).map_or(0, |s| s.encode_utf16().count());
    Json::Lista(
        figuras
            .iter()
            .map(|f| {
                Json::objeto()
                    .com("inicio", utf16(f.posicao))
                    .com("fim", utf16(f.posicao + f.tamanho))
                    .com("formato", f.tipo.as_str())
                    .com("conteudo", f.conteudo.as_str())
            })
            .collect(),
    )
}

/// Roda o programa gravando cada passo (até `max_passos` passos; `0` usa
/// [`PASSOS_PADRAO`]). Devolve o rastro no formato do painel de memória
/// (`rastreio::rastro_json`) com mais dois campos: `compilou` e
/// `diagnosticos` (erros de compilação, avisos e o erro de execução).
pub fn rastrear(codigo: &str, entrada: &str, max_passos: usize) -> Json {
    rastrear_projeto(&ProjetoWeb::de_um(codigo), entrada, max_passos)
}

/// Como [`rastrear`], para o arquivo principal de um projeto. Cada passo diz
/// em que `arquivo` está.
pub fn rastrear_projeto(p: &ProjetoWeb, entrada: &str, max_passos: usize) -> Json {
    let proj = match compilar_web(p) {
        Ok(proj) => proj,
        Err((mapa, ds)) => {
            return Json::objeto()
                .com("arquivo", p.principal.as_str())
                .com("saida", "")
                .com("erro", Json::Nulo)
                .com("truncado", false)
                .com("passos", Json::Lista(Vec::new()))
                .com("compilou", false)
                .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
        }
    };
    let _pasta = p.abrir_pasta();
    let mapa = Mapa::de_modulos(&proj.modulos);
    let opcoes = OpcoesRastreio {
        maximo_passos: if max_passos == 0 {
            PASSOS_PADRAO
        } else {
            max_passos
        },
        ..Default::default()
    };
    let r = rastreio::rastrear(&proj, entrada, &opcoes);
    let mut ds = proj.avisos.clone();
    if let Some(e) = &r.erro {
        ds.push(e.para_diagnostico());
    }
    let mut j = rastreio::rastro_json(&proj, &r);
    j.inserir("erro", r.erro.as_ref().map(|e| erro_json(&mapa, e)));
    j.inserir("compilou", true);
    j.inserir("diagnosticos", diagnosticos_no_mapa(&ds, &mapa));
    j
}

/// Código formatado: `{"codigo": texto | null, "diagnosticos"}`
/// (`codigo` é `null` quando o programa tem erro de sintaxe).
pub fn formatar(codigo: &str) -> Json {
    match gandr_formatador::formatar(codigo) {
        Ok(t) => Json::objeto()
            .com("codigo", t)
            .com("diagnosticos", Json::Lista(Vec::new())),
        Err(ds) => Json::objeto()
            .com("codigo", Json::Nulo)
            .com("diagnosticos", diagnosticos_json(&ds, codigo)),
    }
}

fn arvore(codigo: &str) -> Result<Programa, Json> {
    let r = gandr_sintaxe::analisar(codigo);
    if r.diagnosticos.iter().any(|d| d.eh_erro()) {
        return Err(Json::objeto()
            .com("svg", Json::Nulo)
            .com(
                "erro",
                "o programa tem erros de sintaxe; corrija-os para desenhar o diagrama",
            )
            .com("diagnosticos", diagnosticos_json(&r.diagnosticos, codigo)));
    }
    Ok(r.programa)
}

fn svg_ok(svg: String) -> Json {
    Json::objeto()
        .com("svg", svg)
        .com("erro", Json::Nulo)
        .com("diagnosticos", Json::Lista(Vec::new()))
}

/// Diagrama de classes em SVG: `{"svg": texto | null, "erro": texto | null, "diagnosticos"}`.
pub fn diagrama_classes(codigo: &str) -> Json {
    match arvore(codigo) {
        Ok(p) => svg_ok(gandr_diagramas::diagrama_classes(
            &p,
            gandr_diagramas::Formato::Svg,
        )),
        Err(j) => j,
    }
}

/// Máximo de chamadas desenhadas na árvore de chamadas (como na linha de comando).
pub const MAXIMO_CHAMADAS: usize = 400;

/// Árvore de chamadas (recursão) de uma execução do programa principal do
/// projeto, em SVG, feita por `gandr_cli::chamadas` (a mesma de `gandr
/// diagrama chamadas`). Lê só a `entrada` dada. Resposta: `{"svg": texto |
/// null, "erro": texto | null, "diagnosticos", "chamadas", "omitidas",
/// "saida"}`.
pub fn arvore_chamadas(p: &ProjetoWeb, entrada: &str, maximo: usize) -> Json {
    let proj = match compilar_web(p) {
        Ok(proj) => proj,
        Err((mapa, ds)) => {
            return Json::objeto()
                .com("svg", Json::Nulo)
                .com(
                    "erro",
                    "o programa tem erros; corrija-os para ver a árvore de chamadas",
                )
                .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
        }
    };
    let _pasta = p.abrir_pasta();
    let maximo = if maximo == 0 { MAXIMO_CHAMADAS } else { maximo };
    match gandr_cli::chamadas::arvore_de_chamadas(&proj, entrada, maximo) {
        Ok(a) => Json::objeto()
            .com("svg", a.svg())
            .com("erro", Json::Nulo)
            .com("diagnosticos", Json::Lista(Vec::new()))
            .com("chamadas", a.nos.len().saturating_sub(1))
            .com("omitidas", a.omitidas)
            .com("saida", a.saida.as_str()),
        Err(e) => Json::objeto()
            .com("svg", Json::Nulo)
            .com("erro", format!("o programa parou com um erro: {e}"))
            .com("diagnosticos", Json::Lista(Vec::new())),
    }
}

/// Fluxograma em SVG do programa principal (`funcao` vazia) ou de uma função
/// (ou `Classe.método`). Mesmo formato de [`diagrama_classes`].
pub fn fluxograma(codigo: &str, funcao: &str) -> Json {
    let p = match arvore(codigo) {
        Ok(p) => p,
        Err(j) => return j,
    };
    let nome = Some(funcao.trim()).filter(|f| !f.is_empty());
    match gandr_diagramas::fluxograma(&p, nome, gandr_diagramas::Formato::Svg) {
        Ok(svg) => svg_ok(svg),
        Err(e) => Json::objeto()
            .com("svg", Json::Nulo)
            .com("erro", e)
            .com("diagnosticos", Json::Lista(Vec::new())),
    }
}

/// Funções e métodos declarados (para escolher o fluxograma):
/// lista de nomes, os métodos como `Classe.método`.
pub fn funcoes(codigo: &str) -> Json {
    let r = gandr_sintaxe::analisar(codigo);
    let mut nomes = Vec::new();
    for i in &r.programa.instrucoes {
        let tipo = match &i.tipo {
            InstrK::Exportar(dentro) => &dentro.tipo,
            t => t,
        };
        match tipo {
            InstrK::Funcao(f) => {
                if let Some(d) = &f.nome {
                    nomes.push(Json::from(d.nome.as_str()));
                }
            }
            InstrK::Classe(c) => {
                for m in &c.membros {
                    // um método abstrato não tem corpo para desenhar
                    if let MembroK::Metodo {
                        funcao,
                        sem_corpo: false,
                        ..
                    } = &m.k
                    {
                        if let Some(d) = &funcao.nome {
                            nomes.push(Json::from(format!("{}.{}", c.nome.nome, d.nome)));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Json::Lista(nomes)
}

/// Dialeto pelo nome (`visualg`, `portugol`, `pitugues`...) ou pela extensão (`alg`, `por`, `pitu`...).
fn dialeto(nome: &str) -> Option<gandr_dialetos::Dialeto> {
    gandr_dialetos::Dialeto::pelo_nome(nome)
}

/// Traduz um programa de um dialeto para Gandr:
/// `{"dialeto", "codigo": texto | null, "erro": texto | null, "diagnosticos"}`.
/// As posições dos diagnósticos são do programa original.
pub fn traduzir(nome_dialeto: &str, codigo: &str) -> Json {
    let Some(d) = dialeto(nome_dialeto) else {
        return Json::objeto()
            .com("dialeto", Json::Nulo)
            .com("codigo", Json::Nulo)
            .com(
                "erro",
                format!(
                    "dialeto desconhecido {nome_dialeto:?} (use {})",
                    gandr_dialetos::Dialeto::TODOS.map(|d| d.chave()).join(", ")
                ),
            )
            .com("diagnosticos", Json::Lista(Vec::new()));
    };
    let ext = d.extensoes()[0];
    let t = gandr_dialetos::traduzir(d, &format!("programa.{ext}"), codigo);
    let erro = t.tem_erros();
    Json::objeto()
        .com("dialeto", d.nome())
        .com("codigo", if erro { None } else { Some(t.codigo.clone()) })
        .com(
            "erro",
            if erro {
                Some("o programa tem erros e não foi traduzido")
            } else {
                None
            },
        )
        .com("diagnosticos", diagnosticos_json(&t.diagnosticos, codigo))
}

/// Traduz o programa principal do projeto (e os arquivos que ele importa)
/// para Python ou JavaScript: `{"alvo", "arquivos": [{"caminho", "conteudo"}],
/// "erro": texto | null, "diagnosticos"}`. Com erros, `arquivos` vem vazio.
pub fn traduzir_para(p: &ProjetoWeb, nome_alvo: &str) -> Json {
    let vazio = |erro: String, diagnosticos: Json| {
        Json::objeto()
            .com("alvo", nome_alvo)
            .com("arquivos", Json::Lista(Vec::new()))
            .com("erro", erro)
            .com("diagnosticos", diagnosticos)
    };
    let Some(alvo) = gandr_tradutores::tradutor(nome_alvo) else {
        return vazio(
            format!("linguagem desconhecida {nome_alvo:?} (use python, javascript ou java)"),
            Json::Lista(Vec::new()),
        );
    };
    let ler = |caminho: &Path| p.ler_arquivo(caminho);
    let r = gandr_cli::traducao::traduzir_arquivo(
        Path::new(&p.principal),
        alvo.as_ref(),
        &gandr_tradutores::Opcoes { forcar: false },
        &ler,
    );
    let mapa = if r.modulos.is_empty() {
        Mapa::unico(&p.principal, p.texto_principal())
    } else {
        Mapa::de_modulos(&r.modulos)
    };
    let diagnosticos = diagnosticos_no_mapa(&r.traducao.diagnosticos, &mapa);
    if r.traducao.tem_erros() {
        return vazio(
            format!("o programa não foi traduzido para {}", alvo.nome()),
            diagnosticos,
        );
    }
    let arquivos = r
        .traducao
        .arquivos
        .iter()
        .map(|a| {
            Json::objeto()
                .com("caminho", a.caminho.clone())
                .com("conteudo", a.conteudo.clone())
        })
        .collect();
    Json::objeto()
        .com("alvo", nome_alvo)
        .com("arquivos", Json::Lista(arquivos))
        .com("erro", Json::Nulo)
        .com("diagnosticos", diagnosticos)
}

/// Explicação longa de um código de erro: `{"codigo", "titulo", "explicacao"}`
/// (`titulo` e `explicacao` são `null` quando o código não existe).
pub fn explicar(codigo_erro: &str) -> Json {
    let c = codigo_erro.trim().to_uppercase();
    Json::objeto()
        .com("titulo", gandr_diagnosticos::titulo_do_codigo(&c))
        .com("explicacao", gandr_diagnosticos::explicacao_longa(&c))
        .com("codigo", c)
}

/// Onde o código chama alguma das funções `proibidas`, como função (`ordenar(v)`)
/// ou como método (`v.ordenar()`). Compara sem acentos. Olha também o código
/// das interpolações de texto. Devolve `[{"nome", "linha", "coluna", "fim"}]`.
pub fn usos_proibidos(codigo: &str, proibidas: &[String]) -> Json {
    let alvo: Vec<(String, &str)> = proibidas
        .iter()
        .map(|p| (sem_acentos(p.trim()), p.trim()))
        .filter(|(n, _)| !n.is_empty())
        .collect();
    let mut achados: Vec<(Span, String)> = Vec::new();
    procurar_chamadas(codigo, 0, &alvo, &mut achados);
    achados.sort_by_key(|(s, _)| s.inicio);
    Json::Lista(
        achados
            .into_iter()
            .map(|(s, nome)| {
                let (l, c) = posicao(codigo, s.inicio);
                Json::objeto()
                    .com("nome", nome)
                    .com("linha", l)
                    .com("coluna", c)
                    .com("fim", posicao_json(codigo, s.fim))
            })
            .collect(),
    )
}

fn procurar_chamadas(
    trecho: &str,
    base: u32,
    alvo: &[(String, &str)],
    achados: &mut Vec<(Span, String)>,
) {
    let (tokens, _) = gandr_sintaxe::tokenizar(trecho, base);
    for (i, t) in tokens.iter().enumerate() {
        match &t.tk {
            Tk::Nome(n) => {
                let chamada = matches!(tokens.get(i + 1).map(|t| &t.tk), Some(Tk::AbreParen));
                if !chamada {
                    continue;
                }
                let n = sem_acentos(n);
                if let Some((_, original)) = alvo.iter().find(|(a, _)| *a == n) {
                    achados.push((t.span, original.to_string()));
                }
            }
            Tk::TextoInterpolado(partes) => {
                for p in partes {
                    if let ParteTexto::Codigo { texto, inicio, .. } = p {
                        procurar_chamadas(texto, *inicio, alvo, achados);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Versão do Gandr compilada no `.wasm`.
pub fn versao() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod testes;
#[cfg(test)]
mod testes_cenas;
#[cfg(test)]
mod testes_desenhos;
#[cfg(test)]
mod testes_despachar;
#[cfg(test)]
mod testes_entrada;
#[cfg(test)]
mod testes_fluxo;
#[cfg(test)]
mod testes_indicios;
#[cfg(test)]
mod testes_ligados;
#[cfg(test)]
mod testes_ponteiros;
#[cfg(test)]
mod testes_projeto;
#[cfg(test)]
mod testes_quem;
#[cfg(test)]
mod testes_redes;
#[cfg(test)]
mod testes_terminal;
#[cfg(test)]
mod testes_testador;
#[cfg(test)]
mod testes_usos;
#[cfg(test)]
mod testes_viagem;
