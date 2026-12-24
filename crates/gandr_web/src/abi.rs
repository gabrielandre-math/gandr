//! Funções exportadas para o JavaScript (sem bibliotecas de ligação).
//!
//! # Protocolo
//!
//! Os textos atravessam a fronteira pela memória linear do WebAssembly,
//! sempre em UTF-8:
//!
//! 1. Para mandar um texto, o JavaScript pede espaço com `alocar(n)`, copia
//!    os `n` bytes para lá e passa o par `(ponteiro, n)` à função. O texto
//!    continua sendo do JavaScript: depois da chamada ele devolve o espaço
//!    com `liberar(ponteiro, n)`.
//! 2. Toda função que responde com texto devolve um ponteiro `r` para um
//!    bloco que começa com o tamanho `n` do texto (4 bytes, inteiro sem sinal,
//!    little-endian) seguido dos `n` bytes UTF-8. O JavaScript lê o texto e
//!    devolve o bloco com `liberar(r, 4 + n)`.
//! 3. Números vão como `f64` (o tipo de número do JavaScript); valores
//!    negativos ou zero querem dizer "use o padrão".
//!
//! Funções (todas respondem JSON, como as funções de mesmo nome em [`crate`]):
//!
//! | exportação | argumentos |
//! |---|---|
//! | `verificar` | código |
//! | `executar` | código, entrada, limite de instruções (`f64`) |
//! | `rastrear` | código, entrada, máximo de passos (`f64`) |
//! | `formatar` | código |
//! | `diagrama_classes` | código |
//! | `fluxograma` | código, função (vazia: programa principal) |
//! | `funcoes` | código |
//! | `traduzir` | dialeto, código |
//! | `traduzir_projeto` | projeto, linguagem (`python`, `javascript` ou `java`) |
//! | `explicar` | código do erro |
//! | `usos_proibidos` | código, lista JSON de nomes |
//! | `versao` | (nada) |
//! | `verificar_projeto` | projeto |
//! | `lsp` | projeto, arquivo ativo, método do protocolo, parâmetros (JSON) |
//! | `executar_projeto` | projeto, entrada, limite (`f64`) |
//! | `rastrear_projeto` | projeto, entrada, máximo de passos (`f64`) |
//! | `executar_interativo` | projeto, entrada, respostas (lista JSON), perguntar (`f64`, 1 = sim), limite (`f64`) |
//! | `repl_avaliar` | trecho digitado no terminal, limite (`f64`) |
//! | `repl_reiniciar` | (nada; responde `{}`) |
//! | `viagem_gravar` | projeto, entrada, máximo de passos (`f64`) |
//! | `viagem_passos` | primeiro passo (`f64`), quantos (`f64`) |
//! | `viagem_mesa` | primeiro passo (`f64`), máximo de linhas (`f64`) |
//! | `viagem_csv` | (nada) |
//! | `viagem_fluxo` | função (vazia: a que está rodando), chave do desenho que a página já tem, passo (`f64`) |
//! | `viagem_fluxos` | chaves dos desenhos que a página já tem (uma por linha), passo (`f64`) |
//! | `viagem_procurar` | linhas marcadas (`linha\tarquivo`, e opcionais `\tcondição\tcontagem\tregistro`, por linha), passo de partida (`f64`), para trás (`f64`, 1 = sim) |
//! | `viagem_avaliar` | expressões (uma por linha), passo (`f64`) |
//! | `viagem_partes` | passo (`f64`) |
//! | `viagem_cenas` | primeiro passo (`f64`), quantos (`f64`) |
//! | `viagem_fechar` | (nada; responde `{}`) |
//! | `arvore_chamadas` | projeto, entrada, máximo de chamadas (`f64`) |
//! | `complexidade_funcoes` | projeto |
//! | `complexidade_medir` | projeto, função, caso (`aleatoria`, `ordenada`, `invertida`, `n`, `gerada`) |
//! | `uml_tipos` | (nada) |
//! | `uml_gerar` | projeto, diagrama (`sequencia`, `classes`...), foco (método, `Classe.método`, `sacar#2`, classe ou `Classe.campo`), entrada |
//! | `ia_provedores` | (nada) |
//! | `ia_requisicao` | pedido da ajuda da IA (JSON, ver `gandr_cli::ia`) |
//! | `ia_resposta` | provedor, nível, corpo da resposta HTTP, status (`f64`), já insistiu (`f64`, 1: sim) |
//! | `ia_modelos_requisicao` | provedor, endereço |
//! | `ia_modelos_resposta` | provedor, corpo, status (`f64`) |
//! | `ia_sem_conexao` | provedor, endereço, demorou (`f64`, 1: sim) |
//! | `testar_projeto` | projeto, arquivo de testes (vazio: todos), filtro, limite por teste (`f64`) |
//!
//! Um "projeto" é o JSON `{"principal": caminho, "arquivos": {caminho: texto}}`
//! descrito em [`crate::projeto`]. Se ele não puder ser lido, a resposta é
//! `{"erro_interno": mensagem}`.
//!
//! `executar_interativo` é a única que usa funções importadas:
//! `gandr.pedir_linha(texto, n, buf, cap) -> i32`, chamada quando o programa
//! pede uma linha que não está na entrada (veja [`crate::entrada_web`]). A
//! página recebe o que o programa escreveu desde o último pedido, escreve a
//! resposta em `buf` (até `cap` bytes) e devolve o tamanho, ou -1 para "fim da
//! entrada" e -2 para "ainda não há resposta" (modo de reexecução). Com
//! `definir_transmissao(1)`, ela também chama `gandr.transmitir(tipo, texto,
//! n)` com a saída aos pedaços (0 texto, 1 eco de resposta, 2 figura em JSON)
//! e `gandr.agora_ms() -> f64` para saber há quanto tempo mandou o último.
//!
//! Antes de executar ou rastrear, a página informa a hora e a semente do
//! aleatório com `definir_relogio(ms)` e `definir_semente(s)` (no navegador
//! não existe relógio do sistema para o Rust ler).

use std::alloc::{alloc, dealloc, Layout};

use gandr_cli::json::Json;

fn layout(n: usize) -> Layout {
    // Layout de bytes com alinhamento 1 sempre é válido para tamanhos razoáveis.
    Layout::from_size_align(n.max(1), 1).expect("tamanho de bloco inválido")
}

/// Reserva `n` bytes e devolve o endereço (nunca nulo, mesmo para `n = 0`).
#[no_mangle]
pub extern "C" fn alocar(n: usize) -> *mut u8 {
    // SAFETY: o layout tem tamanho maior que zero.
    let p = unsafe { alloc(layout(n)) };
    if p.is_null() {
        std::alloc::handle_alloc_error(layout(n));
    }
    p
}

/// Devolve um bloco reservado por `alocar(n)` ou recebido como resposta.
///
/// # Safety
///
/// `ptr` precisa ter vindo de `alocar(n)` (ou ser uma resposta de tamanho
/// `n = 4 + tamanho do texto`) e não pode ser usado depois.
#[no_mangle]
pub unsafe extern "C" fn liberar(ptr: *mut u8, n: usize) {
    if !ptr.is_null() {
        dealloc(ptr, layout(n));
    }
}

/// Lê um texto UTF-8 que o JavaScript copiou para a memória.
///
/// # Safety
///
/// `(ptr, n)` precisa apontar para `n` bytes válidos.
unsafe fn texto<'a>(ptr: *const u8, n: usize) -> std::borrow::Cow<'a, str> {
    if ptr.is_null() || n == 0 {
        return std::borrow::Cow::Borrowed("");
    }
    String::from_utf8_lossy(std::slice::from_raw_parts(ptr, n))
}

/// Monta o bloco de resposta: 4 bytes de tamanho e o texto.
fn responder(s: &str) -> *mut u8 {
    let n = s.len();
    let p = alocar(4 + n);
    // SAFETY: o bloco tem 4 + n bytes.
    unsafe {
        std::ptr::copy_nonoverlapping((n as u32).to_le_bytes().as_ptr(), p, 4);
        std::ptr::copy_nonoverlapping(s.as_ptr(), p.add(4), n);
    }
    p
}

fn responder_json(j: Json) -> *mut u8 {
    responder(&j.escrever())
}

fn numero(x: f64) -> Option<u64> {
    if x.is_finite() && x >= 1.0 {
        Some(x as u64)
    } else {
        None
    }
}

/// # Safety
/// `(c, cn)` precisa apontar para `cn` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn verificar(c: *const u8, cn: usize) -> *mut u8 {
    responder_json(crate::verificar(&texto(c, cn)))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn executar(
    c: *const u8,
    cn: usize,
    e: *const u8,
    en: usize,
    limite: f64,
) -> *mut u8 {
    responder_json(crate::executar(
        &texto(c, cn),
        &texto(e, en),
        numero(limite),
    ))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn rastrear(
    c: *const u8,
    cn: usize,
    e: *const u8,
    en: usize,
    max_passos: f64,
) -> *mut u8 {
    let max = numero(max_passos).unwrap_or(0) as usize;
    responder_json(crate::rastrear(&texto(c, cn), &texto(e, en), max))
}

/// # Safety
/// `(c, cn)` precisa apontar para `cn` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn formatar(c: *const u8, cn: usize) -> *mut u8 {
    responder_json(crate::formatar(&texto(c, cn)))
}

/// # Safety
/// `(c, cn)` precisa apontar para `cn` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn diagrama_classes(c: *const u8, cn: usize) -> *mut u8 {
    responder_json(crate::diagrama_classes(&texto(c, cn)))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn fluxograma(c: *const u8, cn: usize, f: *const u8, fl: usize) -> *mut u8 {
    responder_json(crate::fluxograma(&texto(c, cn), &texto(f, fl)))
}

/// # Safety
/// `(c, cn)` precisa apontar para `cn` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn funcoes(c: *const u8, cn: usize) -> *mut u8 {
    responder_json(crate::funcoes(&texto(c, cn)))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn traduzir(d: *const u8, dn: usize, c: *const u8, cn: usize) -> *mut u8 {
    responder_json(crate::traduzir(&texto(d, dn), &texto(c, cn)))
}

/// # Safety
/// `(c, cn)` precisa apontar para `cn` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn explicar(c: *const u8, cn: usize) -> *mut u8 {
    responder_json(crate::explicar(&texto(c, cn)))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn usos_proibidos(
    c: *const u8,
    cn: usize,
    l: *const u8,
    ln: usize,
) -> *mut u8 {
    let nomes: Vec<String> = Json::ler(&texto(l, ln))
        .ok()
        .and_then(|j| {
            j.lista().map(|xs| {
                xs.iter()
                    .filter_map(|x| x.texto().map(String::from))
                    .collect()
            })
        })
        .unwrap_or_default();
    responder_json(crate::usos_proibidos(&texto(c, cn), &nomes))
}

#[no_mangle]
pub extern "C" fn versao() -> *mut u8 {
    responder(crate::versao())
}

/// Hora atual em milissegundos desde 1970 (o `Date.now()` do JavaScript).
/// No computador não faz nada: o relógio do sistema é usado.
#[no_mangle]
pub extern "C" fn definir_relogio(ms: f64) {
    #[cfg(target_arch = "wasm32")]
    gandr_vm::relogio::definir_agora_ms(ms);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = ms;
}

/// Liga (`1`) ou desliga (`0`) a saída em fluxo de `executar_interativo`: o
/// que o programa escreve vai à página durante a execução pela função
/// importada `gandr.transmitir(tipo, texto, n)` (veja `entrada_web`).
#[no_mangle]
pub extern "C" fn definir_transmissao(ligada: f64) {
    crate::entrada_web::definir_transmissao(ligada >= 1.0);
}

/// Semente do aleatório das próximas execuções. No computador não faz nada.
#[no_mangle]
pub extern "C" fn definir_semente(s: f64) {
    #[cfg(target_arch = "wasm32")]
    gandr_vm::relogio::definir_semente(gandr_vm::relogio::misturar(s.abs() as u64));
    #[cfg(not(target_arch = "wasm32"))]
    let _ = s;
}

/// Lê o projeto mandado pelo JavaScript ou responde `{"erro_interno"}`.
///
/// # Safety
/// `(p, n)` precisa apontar para `n` bytes válidos.
unsafe fn projeto(p: *const u8, n: usize) -> Result<crate::ProjetoWeb, *mut u8> {
    crate::ProjetoWeb::ler(&texto(p, n))
        .map_err(|e| responder_json(Json::objeto().com("erro_interno", e)))
}

/// # Safety
/// `(p, pn)` precisa apontar para `pn` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn verificar_projeto(p: *const u8, pn: usize) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => responder_json(crate::verificar_projeto(&pr)),
        Err(r) => r,
    }
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn lsp(
    p: *const u8,
    pn: usize,
    a: *const u8,
    an: usize,
    m: *const u8,
    mn: usize,
    q: *const u8,
    qn: usize,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => responder_json(crate::lsp(&pr, &texto(a, an), &texto(m, mn), &texto(q, qn))),
        Err(r) => r,
    }
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn traduzir_projeto(
    p: *const u8,
    pn: usize,
    a: *const u8,
    an: usize,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => responder_json(crate::traduzir_para(&pr, &texto(a, an))),
        Err(r) => r,
    }
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn executar_projeto(
    p: *const u8,
    pn: usize,
    e: *const u8,
    en: usize,
    limite: f64,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => responder_json(crate::executar_projeto(&pr, &texto(e, en), numero(limite))),
        Err(r) => r,
    }
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn rastrear_projeto(
    p: *const u8,
    pn: usize,
    e: *const u8,
    en: usize,
    max_passos: f64,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => {
            let max = numero(max_passos).unwrap_or(0) as usize;
            responder_json(crate::rastrear_projeto(&pr, &texto(e, en), max))
        }
        Err(r) => r,
    }
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn testar_projeto(
    p: *const u8,
    pn: usize,
    a: *const u8,
    an: usize,
    f: *const u8,
    fl: usize,
    limite: f64,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => {
            let apenas = texto(a, an);
            let filtro = texto(f, fl);
            responder_json(crate::testar_projeto(
                &pr,
                Some(apenas.as_ref()),
                Some(filtro.as_ref()),
                numero(limite),
            ))
        }
        Err(r) => r,
    }
}

/// # Safety
/// `(t, tn)` precisa apontar para `tn` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn repl_avaliar(t: *const u8, tn: usize, limite: f64) -> *mut u8 {
    responder_json(crate::repl_avaliar(&texto(t, tn), numero(limite)))
}

fn indice(x: f64) -> usize {
    if x.is_finite() && x > 0.0 {
        x as usize
    } else {
        0
    }
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn viagem_gravar(
    p: *const u8,
    pn: usize,
    e: *const u8,
    en: usize,
    max: f64,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => responder_json(crate::viagem_gravar(&pr, &texto(e, en), indice(max))),
        Err(r) => r,
    }
}

#[no_mangle]
pub extern "C" fn viagem_passos(de: f64, quantos: f64) -> *mut u8 {
    responder_json(crate::viagem_passos(indice(de), indice(quantos)))
}

#[no_mangle]
pub extern "C" fn viagem_cenas(de: f64, quantos: f64) -> *mut u8 {
    responder_json(crate::viagem_cenas(indice(de), indice(quantos)))
}

#[no_mangle]
pub extern "C" fn viagem_partes(passo: f64) -> *mut u8 {
    responder_json(crate::viagem_partes(indice(passo)))
}

#[no_mangle]
pub extern "C" fn viagem_mesa(de: f64, maximo: f64) -> *mut u8 {
    responder_json(crate::viagem_mesa(indice(de), indice(maximo)))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn viagem_fluxo(
    f: *const u8,
    fl: usize,
    t: *const u8,
    tl: usize,
    passo: f64,
) -> *mut u8 {
    responder_json(crate::viagem_fluxo(
        indice(passo),
        &texto(f, fl),
        &texto(t, tl),
    ))
}

/// # Safety
/// `(t, tl)` precisa apontar para `tl` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn viagem_fluxos(t: *const u8, tl: usize, passo: f64) -> *mut u8 {
    responder_json(crate::viagem_fluxos(indice(passo), &texto(t, tl)))
}

/// # Safety
/// `(a, an)` precisa apontar para `an` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn viagem_procurar(a: *const u8, an: usize, de: f64, tras: f64) -> *mut u8 {
    responder_json(crate::viagem_procurar(
        indice(de),
        tras >= 1.0,
        &texto(a, an),
    ))
}

/// # Safety
/// `(e, en)` precisa apontar para `en` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn viagem_avaliar(e: *const u8, en: usize, passo: f64) -> *mut u8 {
    responder_json(crate::viagem_avaliar(indice(passo), &texto(e, en)))
}

#[no_mangle]
pub extern "C" fn viagem_csv() -> *mut u8 {
    responder_json(crate::viagem_csv())
}

#[no_mangle]
pub extern "C" fn viagem_fechar() -> *mut u8 {
    crate::viagem_fechar();
    responder_json(Json::objeto())
}

#[no_mangle]
pub extern "C" fn repl_reiniciar() -> *mut u8 {
    crate::repl_reiniciar();
    responder_json(Json::objeto())
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn executar_interativo(
    p: *const u8,
    pn: usize,
    e: *const u8,
    en: usize,
    r: *const u8,
    rn: usize,
    perguntar: f64,
    limite: f64,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => {
            let respostas: Vec<String> = Json::ler(&texto(r, rn))
                .ok()
                .and_then(|j| {
                    j.lista().map(|xs| {
                        xs.iter()
                            .filter_map(|x| x.texto().map(String::from))
                            .collect()
                    })
                })
                .unwrap_or_default();
            responder_json(crate::executar_interativo(
                &pr,
                &texto(e, en),
                &respostas,
                perguntar >= 1.0,
                numero(limite),
            ))
        }
        Err(r) => r,
    }
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn arvore_chamadas(
    p: *const u8,
    pn: usize,
    e: *const u8,
    en: usize,
    maximo: f64,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => {
            let max = numero(maximo).unwrap_or(0) as usize;
            responder_json(crate::arvore_chamadas(&pr, &texto(e, en), max))
        }
        Err(r) => r,
    }
}

/// # Safety
/// `(p, pn)` precisa apontar para `pn` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn complexidade_funcoes(p: *const u8, pn: usize) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => responder_json(crate::complexidade_funcoes(&pr)),
        Err(r) => r,
    }
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn complexidade_medir(
    p: *const u8,
    pn: usize,
    f: *const u8,
    fl: usize,
    c: *const u8,
    cl: usize,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => responder_json(crate::complexidade_medir(&pr, &texto(f, fl), &texto(c, cl))),
        Err(r) => r,
    }
}

/// Os 14 diagramas da UML 2.5.
#[no_mangle]
pub extern "C" fn uml_tipos() -> *mut u8 {
    responder_json(crate::uml_tipos())
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn uml_gerar(
    p: *const u8,
    pn: usize,
    t: *const u8,
    tl: usize,
    f: *const u8,
    fl: usize,
    e: *const u8,
    el: usize,
) -> *mut u8 {
    match projeto(p, pn) {
        Ok(pr) => responder_json(crate::uml_gerar(
            &pr,
            &texto(t, tl),
            &texto(f, fl),
            &texto(e, el),
        )),
        Err(r) => r,
    }
}

/// Os provedores da ajuda da IA.
#[no_mangle]
pub extern "C" fn ia_provedores() -> *mut u8 {
    responder_json(gandr_cli::ia::provedores_json())
}

/// # Safety
/// `(p, pn)` precisa apontar para `pn` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn ia_requisicao(p: *const u8, pn: usize) -> *mut u8 {
    responder(&gandr_cli::ia::requisicao_json(&texto(p, pn)))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn ia_resposta(
    p: *const u8,
    pn: usize,
    n: *const u8,
    nn: usize,
    c: *const u8,
    cn: usize,
    status: f64,
    insistiu: f64,
) -> *mut u8 {
    responder(&gandr_cli::ia::resposta_json(
        &texto(p, pn),
        &texto(n, nn),
        &texto(c, cn),
        status,
        insistiu >= 1.0,
    ))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn ia_modelos_requisicao(
    p: *const u8,
    pn: usize,
    e: *const u8,
    en: usize,
) -> *mut u8 {
    responder(&gandr_cli::ia::requisicao_modelos_json(
        &texto(p, pn),
        &texto(e, en),
    ))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn ia_modelos_resposta(
    p: *const u8,
    pn: usize,
    c: *const u8,
    cn: usize,
    status: f64,
) -> *mut u8 {
    responder(&gandr_cli::ia::modelos_json(
        &texto(p, pn),
        &texto(c, cn),
        status,
    ))
}

/// # Safety
/// Cada par `(ptr, n)` precisa apontar para `n` bytes válidos.
#[no_mangle]
pub unsafe extern "C" fn ia_sem_conexao(
    p: *const u8,
    pn: usize,
    e: *const u8,
    en: usize,
    demorou: f64,
) -> *mut u8 {
    responder(&gandr_cli::ia::sem_conexao_json(
        &texto(p, pn),
        &texto(e, en),
        demorou >= 1.0,
    ))
}
