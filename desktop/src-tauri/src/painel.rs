//! O painel do professor no app.
//!
//! No navegador o painel abre pela página da turma e fala com o servidor com a
//! sessão da conta. No app ele fala com o mesmo servidor com a chave que o
//! professor gera na página da turma (Chave do app): a chave
//! fica no cofre do sistema e as chamadas saem daqui (a página do app só fala
//! com o próprio app). Assim o professor cria exercícios com a IA da conta do
//! plano, que só existe no app, e grava direto no banco da turma.

use std::time::Duration;

use gandr_cli::ia::{self as nucleo_ia, Pedido, TipoDePedido};
use gandr_cli::json::Json;
use serde::Serialize;

use crate::ia::{self, Cofre};

/// Nome da entrada do cofre com o endereço e a chave do servidor.
const ENTRADA: &str = "painel-do-professor";

/// O endereço do servidor e a chave do app, se o professor já ligou.
fn ligado(cofre: &dyn Cofre) -> Result<Option<(String, String)>, String> {
    Ok(cofre.ler(ENTRADA)?.and_then(|t| {
        let (endereco, chave) = t.split_once('\n')?;
        Some((endereco.to_string(), chave.to_string()))
    }))
}

/// Confere o endereço: http(s), sem usuário e senha, sem o caminho do painel.
pub fn endereco_valido(texto: &str) -> Result<String, String> {
    let t = texto.trim().trim_end_matches('/');
    let resto = t
        .strip_prefix("https://")
        .or_else(|| t.strip_prefix("http://"))
        .ok_or("o endereço do servidor começa com https:// (ou http:// na rede da faculdade)")?;
    if resto.is_empty() || resto.contains('@') || resto.contains(char::is_whitespace) {
        return Err("o endereço do servidor não parece válido".into());
    }
    let t = t
        .trim_end_matches("/editor/painel.html")
        .trim_end_matches("/editor");
    Ok(t.to_string())
}

/// Confere a chave gerada pelo painel (`gandr_` e 40 letras e números).
pub fn chave_valida(texto: &str) -> Result<String, String> {
    let t = texto.trim();
    let ok = t
        .strip_prefix("gandr_")
        .is_some_and(|r| r.len() >= 20 && r.chars().all(|c| c.is_ascii_alphanumeric()));
    if ok {
        Ok(t.to_string())
    } else {
        Err("a chave do app começa com gandr_; gere outra no painel do servidor".into())
    }
}

/// A rota da API do painel, sem sair dela.
pub fn rota_valida(rota: &str) -> Result<&str, String> {
    let r = rota.trim_start_matches('/');
    let ok = !r.is_empty()
        && !r.contains("..")
        && !r.contains("://")
        && r.chars()
            .all(|c| c.is_ascii_alphanumeric() || "/-_.?=&%+".contains(c));
    if ok {
        Ok(r)
    } else {
        Err("rota do painel inválida".into())
    }
}

#[derive(Serialize)]
pub struct Resposta {
    status: u16,
    corpo: String,
}

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(320))
        .user_agent(concat!("gandr-ide/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| e.to_string())
}

async fn chamar_em(
    endereco: &str,
    chave: &str,
    metodo: &str,
    rota: &str,
    corpo: Option<String>,
) -> Result<(u16, Vec<u8>), String> {
    let url = format!("{endereco}/painel/api/{}", rota_valida(rota)?);
    let c = cliente()?;
    let mut pedido = match metodo {
        "GET" => c.get(&url),
        "POST" => c
            .post(&url)
            .header("Content-Type", "application/json; charset=utf-8")
            .body(corpo.unwrap_or_default()),
        _ => return Err("método do painel inválido".into()),
    };
    pedido = pedido.header("Authorization", format!("Bearer {chave}"));
    let r = pedido.send().await.map_err(|e| {
        if e.is_timeout() {
            format!("o servidor {endereco} demorou demais para responder")
        } else {
            format!(
                "não foi possível conectar ao servidor {endereco}. Confira o endereço e a internet"
            )
        }
    })?;
    let status = r.status().as_u16();
    let bytes = r.bytes().await.map_err(|e| e.to_string())?;
    Ok((status, bytes.to_vec()))
}

/// Liga o app ao servidor: confere a chave e guarda os dois no cofre.
pub async fn conectar(cofre: &dyn Cofre, endereco: &str, chave: &str) -> Result<String, String> {
    let endereco = endereco_valido(endereco)?;
    let chave = chave_valida(chave)?;
    let (status, corpo) = chamar_em(&endereco, &chave, "GET", "inicio", None).await?;
    let texto = String::from_utf8_lossy(&corpo).into_owned();
    if status != 200 {
        let msg = Json::ler(&texto)
            .ok()
            .and_then(|j| j.obter("erro").and_then(|e| e.texto().map(str::to_string)))
            .unwrap_or_else(|| format!("o servidor respondeu {status}"));
        return Err(msg);
    }
    cofre.gravar(ENTRADA, &format!("{endereco}\n{chave}"))?;
    Ok(texto)
}

pub fn estado(cofre: &dyn Cofre) -> String {
    match ligado(cofre) {
        Ok(Some((endereco, _))) => Json::objeto()
            .com("conectado", true)
            .com("endereco", endereco)
            .escrever(),
        Ok(None) => Json::objeto().com("conectado", false).escrever(),
        Err(e) => Json::objeto()
            .com("conectado", false)
            .com("erro", e)
            .escrever(),
    }
}

pub fn desconectar(cofre: &dyn Cofre) -> Result<(), String> {
    cofre.apagar(ENTRADA)
}

/// Uma chamada à API do painel com a chave do cofre.
pub async fn chamar(
    cofre: &dyn Cofre,
    metodo: &str,
    rota: &str,
    corpo: Option<String>,
) -> Result<Resposta, String> {
    let (endereco, chave) =
        ligado(cofre)?.ok_or("o app não está ligado a um servidor; ligue no painel")?;
    let (status, bytes) = chamar_em(&endereco, &chave, metodo, rota, corpo).await?;
    Ok(Resposta {
        status,
        corpo: String::from_utf8_lossy(&bytes).into_owned(),
    })
}

/// O corpo em bytes (para baixar o PDF e o CSV do relatório).
pub async fn baixar(cofre: &dyn Cofre, rota: &str) -> Result<Vec<u8>, String> {
    let (endereco, chave) =
        ligado(cofre)?.ok_or("o app não está ligado a um servidor; ligue no painel")?;
    let (status, bytes) = chamar_em(&endereco, &chave, "GET", rota, None).await?;
    if status != 200 {
        return Err(format!("o servidor respondeu {status}"));
    }
    Ok(bytes)
}

/// Pede um rascunho de exercício à IA escolhida no app (inclusive pela conta
/// do plano) e devolve o rascunho já arrumado, ou `{erro}`.
pub async fn ia_exercicio(estado_da_ia: &ia::Ia, pedido: &str) -> String {
    match Pedido::ler(pedido) {
        Ok(p) if p.tipo == TipoDePedido::Exercicio => {}
        Ok(_) => {
            return Json::objeto()
                .com(
                    "erro",
                    Json::objeto()
                        .com("codigo", "pedido_invalido")
                        .com("mensagem", "o painel só pede rascunhos de exercício"),
                )
                .escrever()
        }
        Err(e) => return erro_json(e),
    }
    let resposta = ia::pedir(
        &estado_da_ia.prova,
        estado_da_ia.cofre.as_ref(),
        &estado_da_ia.chatgpt,
        pedido,
    )
    .await;
    let Ok(j) = Json::ler(&resposta) else {
        return resposta;
    };
    let Some(texto) = j.obter("texto").and_then(|t| t.texto()) else {
        return resposta;
    };
    match nucleo_ia::rascunho_de_exercicio(texto) {
        Ok(r) => Json::objeto().com("rascunho", r).escrever(),
        Err(e) => erro_json(e),
    }
}

fn erro_json(e: nucleo_ia::ErroDaIa) -> String {
    Json::objeto()
        .com(
            "erro",
            Json::objeto()
                .com("codigo", e.codigo)
                .com("mensagem", e.mensagem),
        )
        .escrever()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn enderecos_chaves_e_rotas() {
        assert_eq!(
            endereco_valido(" https://gandr.faculdade.br/editor/painel.html ").unwrap(),
            "https://gandr.faculdade.br"
        );
        assert!(endereco_valido("gandr.faculdade.br").is_err());
        assert!(endereco_valido("https://a@b").is_err());
        assert!(chave_valida("gandr_abcdefghijklmnopqrstuvwxyz0123456789ABCD").is_ok());
        assert!(chave_valida("abc").is_err());
        assert_eq!(rota_valida("/turma").unwrap(), "turma");
        assert!(rota_valida("../conta/api/eu").is_err());
        assert!(rota_valida("http://outro").is_err());
        assert!(rota_valida("prova/relatorio.pdf?id=3").is_ok());
    }
}
