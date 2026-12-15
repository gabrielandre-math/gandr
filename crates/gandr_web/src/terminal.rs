//! Terminal interativo (REPL) do editor web.
//!
//! Faz o mesmo que `gandr repl` na linha de comando: cada trecho digitado é
//! compilado no mesmo contexto (as declarações continuam valendo) e roda na
//! mesma máquina virtual; o valor de uma expressão aparece logo abaixo. A
//! sessão fica guardada aqui dentro, numa variável de thread: no navegador, o
//! trabalhador do terminal mantém a instância do `.wasm` viva entre um trecho
//! e outro. Os comandos `:ajuda` e `:limpar` ficam na página.

use std::cell::RefCell;
use std::rc::Rc;

use gandr_cli::json::Json;
use gandr_semantica::Contexto;
use gandr_vm::{Captura, Valor, Vm};

use crate::{diagnosticos_no_mapa, erro_json, Mapa, LIMITE_PADRAO};

/// Nome do "arquivo" dos diagnósticos do terminal.
pub const NOME_TERMINAL: &str = "terminal";

struct Sessao {
    ctx: Contexto,
    vm: Vm,
    saida: Rc<RefCell<String>>,
    proximo_id: u32,
}

impl Sessao {
    fn nova() -> Sessao {
        let mut ctx = Contexto::new();
        ctx.modo_repl = true;
        let captura = Captura::default();
        let saida = captura.saida.clone();
        Sessao {
            ctx,
            vm: gandr_cli::nova_vm(Box::new(captura)),
            saida,
            proximo_id: 0,
        }
    }
}

thread_local! {
    static SESSAO: RefCell<Option<Sessao>> = const { RefCell::new(None) };
}

/// Quantos `{`, `(` e `[` ficaram abertos (fora de textos e comentários).
/// Com algum aberto, o trecho continua na linha seguinte.
pub fn aberturas(t: &str) -> i32 {
    let mut n = 0;
    let mut chars = t.chars().peekable();
    let mut em_texto: Option<char> = None;
    while let Some(c) = chars.next() {
        if let Some(q) = em_texto {
            if c == '\\' {
                chars.next();
            } else if c == q {
                em_texto = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => em_texto = Some(c),
            '/' if chars.peek() == Some(&'/') => {
                for c in chars.by_ref() {
                    if c == '\n' {
                        break;
                    }
                }
            }
            '{' | '(' | '[' => n += 1,
            '}' | ')' | ']' => n -= 1,
            _ => {}
        }
    }
    n
}

/// Como o terminal mostra um valor: textos entre aspas, o resto como `escreva`.
fn exibir(v: &Valor, vm: &Vm) -> String {
    match v {
        Valor::Texto(t) => format!("{:?}", &**t),
        Valor::Caractere(c) => format!("'{c}'"),
        v => vm.exibir(v),
    }
}

/// Avalia um trecho no terminal. Resposta: `{"incompleto": true}` se ainda
/// há blocos abertos; senão `{"incompleto": false, "saida", "valor" (texto ou
/// null), "diagnosticos", "erro"}`.
pub fn repl_avaliar(texto: &str, limite: Option<u64>) -> Json {
    if aberturas(texto) > 0 {
        return Json::objeto().com("incompleto", true);
    }
    SESSAO.with(|s| {
        let mut s = s.borrow_mut();
        let sessao = s.get_or_insert_with(Sessao::nova);
        let mapa = Mapa::unico(NOME_TERMINAL, texto);
        let resposta = Json::objeto().com("incompleto", false);
        match gandr_cli::compilar_com(texto, &mut sessao.ctx, sessao.proximo_id, true) {
            Err(ds) => {
                sessao.proximo_id += 1_000_000;
                resposta
                    .com("saida", "")
                    .com("valor", Json::Nulo)
                    .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
                    .com("erro", Json::Nulo)
            }
            Ok((c, prox)) => {
                sessao.proximo_id = prox;
                sessao.vm.limite_passos = Some(limite.unwrap_or(LIMITE_PADRAO));
                sessao.vm.passos = 0;
                let r = gandr_cli::executar(&mut sessao.vm, &c);
                let saida = std::mem::take(&mut *sessao.saida.borrow_mut());
                let mut ds = c.avisos.clone();
                let (valor, erro) = match r {
                    Ok(Valor::Nulo) => (Json::Nulo, Json::Nulo),
                    Ok(v) => (Json::from(exibir(&v, &sessao.vm)), Json::Nulo),
                    Err(e) if e.codigo == "E0000" => (Json::Nulo, Json::Nulo),
                    Err(e) => {
                        ds.push(e.para_diagnostico());
                        (Json::Nulo, erro_json(&mapa, &e))
                    }
                };
                resposta
                    .com("saida", saida)
                    .com("valor", valor)
                    .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
                    .com("erro", erro)
            }
        }
    })
}

/// Esquece tudo o que foi declarado no terminal (`:limpar`).
pub fn repl_reiniciar() {
    SESSAO.with(|s| *s.borrow_mut() = None);
}
