//! `gandr-ponte`: o núcleo nativo do app de computador por linhas de JSON.
//!
//! Os testes do editor (web/testes/nativo.mjs) mandam as mesmas chamadas ao
//! `gandr.wasm` e a este processo e conferem que as respostas são iguais. É o
//! mesmo caminho do app em `desktop/` (gandr_web::despachar::chamar), sem a
//! janela.
//!
//! Cada linha da entrada é um pedido, como o que `web/chamadas.js` monta:
//!
//! ```text
//! {"nome": "executar", "textos": [...], "numeros": [...], "semente": 42, "perguntar": false}
//! ```
//!
//! e cada pedido recebe uma linha `{"resposta": texto}`. Com `"perguntar":
//! true`, o `leia` interativo manda `{"pedir": texto escrito até ali}` e lê
//! a resposta numa linha: `{"linha": "..."}`, `{"fim": true}` ou
//! `{"falta": true}`.

use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::rc::Rc;

use gandr_cli::json::Json;
use gandr_web::despachar::{chamar, Chamada};
use gandr_web::entrada_web::Resposta;

fn escrever(saida: &mut impl Write, j: Json) -> io::Result<()> {
    writeln!(saida, "{}", j.escrever())?;
    saida.flush()
}

fn main() -> io::Result<()> {
    let linhas = Rc::new(RefCell::new(io::stdin().lock().lines()));
    let mut saida = io::stdout().lock();
    loop {
        let Some(linha) = linhas.borrow_mut().next() else {
            return Ok(());
        };
        let linha = linha?;
        if linha.trim().is_empty() {
            continue;
        }
        let resposta = match Chamada::de_json(&linha) {
            Err(e) => Json::objeto().com("erro_interno", e).escrever(),
            Ok(c) => {
                let perguntar = Json::ler(&linha)
                    .ok()
                    .and_then(|j| j.obter("perguntar").and_then(Json::logico))
                    .unwrap_or(false);
                let pagina: Option<gandr_web::entrada_web::Pagina> = if perguntar {
                    let linhas = linhas.clone();
                    Some(Box::new(move |novo: &str| {
                        let mut out = io::stdout().lock();
                        if escrever(&mut out, Json::objeto().com("pedir", novo)).is_err() {
                            return Resposta::Fim;
                        }
                        let Some(Ok(r)) = linhas.borrow_mut().next() else {
                            return Resposta::Fim;
                        };
                        let Ok(j) = Json::ler(&r) else {
                            return Resposta::Fim;
                        };
                        if let Some(l) = j.obter("linha").and_then(Json::texto) {
                            Resposta::Linha(l.to_string())
                        } else if j.obter("falta").is_some() {
                            Resposta::Falta
                        } else {
                            Resposta::Fim
                        }
                    }))
                } else {
                    None
                };
                drop(saida);
                let r = chamar(&c, pagina);
                saida = io::stdout().lock();
                r
            }
        };
        escrever(&mut saida, Json::objeto().com("resposta", resposta))?;
    }
}
