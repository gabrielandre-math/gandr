//! O painel UML: a lista dos 14 diagramas e a geração de um deles a partir do
//! projeto (do código ou de uma execução). O diagrama volta como o texto JSON
//! `gandr-uml` (ver `gandr_diagramas::uml::json`), o mesmo que o editor grava.

use gandr_cli::json::Json;
use gandr_cli::uml::{self, Pedido};
use gandr_diagramas::uml::{desenhar, Tipo, TIPOS};

use crate::{compilar_web, diagnosticos_no_mapa, ProjetoWeb};

/// `{"tipos": [{id, nome, moldura, execucao}]}` na ordem da especificação:
/// os sete estruturais e depois os sete comportamentais.
pub fn uml_tipos() -> Json {
    Json::objeto().com(
        "tipos",
        Json::Lista(
            TIPOS
                .iter()
                .map(|t| {
                    Json::objeto()
                        .com("id", t.id())
                        .com("nome", t.nome())
                        .com("moldura", t.moldura())
                        .com("execucao", t.da_execucao())
                })
                .collect(),
        ),
    )
}

/// `{"compilou": true, "diagrama": texto JSON, "svg": o desenho, "erro": null}`, ou
/// `{"compilou": false, "diagnosticos": [...], "erro": ...}`.
pub fn uml_gerar(p: &ProjetoWeb, tipo: &str, foco: &str, entrada: &str) -> Json {
    let Some(t) = Tipo::de_id(tipo) else {
        return Json::objeto()
            .com("compilou", true)
            .com("erro", format!("diagrama desconhecido: {tipo}"));
    };
    let _pasta = p.abrir_pasta();
    let proj = match compilar_web(p) {
        Ok(proj) => proj,
        Err((mapa, ds)) => {
            return Json::objeto()
                .com("compilou", false)
                .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
                .com(
                    "erro",
                    "o programa tem erros: corrija antes de gerar o diagrama",
                )
        }
    };
    let pedido = Pedido {
        foco: (!foco.trim().is_empty()).then(|| foco.trim().to_string()),
        entrada: entrada.to_string(),
        maximo: 0,
    };
    match uml::gerar(&proj, t, &pedido) {
        Ok(d) => Json::objeto()
            .com("compilou", true)
            .com("diagrama", d.json())
            .com("svg", desenhar(&d, true))
            .com("erro", Json::Nulo),
        Err(e) => Json::objeto().com("compilou", true).com("erro", e),
    }
}
