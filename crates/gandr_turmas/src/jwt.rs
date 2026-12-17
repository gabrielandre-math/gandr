//! JSON Web Tokens (RFC 7519) assinados com RS256 (RFC 7515).
//!
//! Só RS256 é aceito: um token com `alg` `none`, `HS256` ou qualquer outro é
//! recusado antes de olhar a assinatura (a confusão de algoritmos é o ataque
//! clássico contra JWT).

use crate::base64;
use crate::json::Json;
use crate::rsa::{ChavePrivada, ChavePublica};

/// Um token já conferido: o cabeçalho e as declarações.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub cabecalho: Json,
    pub declaracoes: Json,
}

/// Assina as declarações com a chave da ferramenta (o `kid` vai no cabeçalho).
pub fn assinar(declaracoes: &Json, chave: &ChavePrivada) -> String {
    let mut cab = Json::objeto().com("alg", "RS256").com("typ", "JWT");
    if let Some(k) = &chave.publica.kid {
        cab = cab.com("kid", k.as_str());
    }
    let entrada = format!(
        "{}.{}",
        base64::codificar_url(cab.escrever().as_bytes()),
        base64::codificar_url(declaracoes.escrever().as_bytes())
    );
    let s = chave.assinar(entrada.as_bytes());
    format!("{entrada}.{}", base64::codificar_url(&s))
}

/// Lê o cabeçalho sem conferir nada (para saber o `kid` e buscar a chave).
pub fn cabecalho(token: &str) -> Result<Json, String> {
    let primeiro = token.split('.').next().unwrap_or_default();
    let b = base64::decodificar(primeiro).ok_or("o cabeçalho do token não está em Base64")?;
    let t = String::from_utf8(b).map_err(|_| "o cabeçalho do token não é texto")?;
    Json::ler(&t).map_err(|e| format!("o cabeçalho do token não é JSON: {e}"))
}

/// Confere a assinatura RS256 de `token` com uma das `chaves` (a do `kid`
/// do cabeçalho; sem `kid`, qualquer uma) e devolve o conteúdo. As
/// declarações (`iss`, `aud`, `exp`...) são conferidas por quem chama.
pub fn conferir(token: &str, chaves: &[ChavePublica]) -> Result<Token, String> {
    let partes: Vec<&str> = token.split('.').collect();
    if partes.len() != 3 {
        return Err("o token não tem as três partes de um JWT".into());
    }
    let cab = cabecalho(token)?;
    match cab.obter("alg").and_then(|a| a.texto()) {
        Some("RS256") => {}
        Some(outro) => return Err(format!("algoritmo {outro:?} recusado (só RS256)")),
        None => return Err("o token não diz o algoritmo (`alg`)".into()),
    }
    let kid = cab.obter("kid").and_then(|k| k.texto());
    let candidatas: Vec<&ChavePublica> = match kid {
        Some(k) => chaves
            .iter()
            .filter(|c| c.kid.as_deref() == Some(k))
            .collect(),
        None => chaves.iter().collect(),
    };
    if candidatas.is_empty() {
        return Err(match kid {
            Some(k) => format!("nenhuma chave da plataforma tem o kid {k:?}"),
            None => "a plataforma não publicou nenhuma chave".into(),
        });
    }
    let assinatura =
        base64::decodificar(partes[2]).ok_or("a assinatura do token não está em Base64")?;
    let entrada = format!("{}.{}", partes[0], partes[1]);
    if !candidatas
        .iter()
        .any(|c| c.verificar(entrada.as_bytes(), &assinatura))
    {
        return Err("a assinatura do token não confere com a chave da plataforma".into());
    }
    let corpo = base64::decodificar(partes[1]).ok_or("o corpo do token não está em Base64")?;
    let corpo = String::from_utf8(corpo).map_err(|_| "o corpo do token não é texto")?;
    let declaracoes = Json::ler(&corpo).map_err(|e| format!("o corpo do token não é JSON: {e}"))?;
    Ok(Token {
        cabecalho: cab,
        declaracoes,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn assina_confere_e_recusa_outros_algoritmos() {
        let c = ChavePrivada::gerar(768, "k1").unwrap();
        let outra = ChavePrivada::gerar(768, "k2").unwrap();
        let d = Json::objeto().com("iss", "eu").com("n", 3.0);
        let t = assinar(&d, &c);
        let chaves = vec![outra.publica.clone(), c.publica.clone()];
        let lido = conferir(&t, &chaves).unwrap();
        assert_eq!(lido.declaracoes, d);
        assert_eq!(
            lido.cabecalho.obter("kid").and_then(|k| k.texto()),
            Some("k1")
        );
        // assinado pela outra chave, com o kid da primeira
        let falso = assinar(
            &d,
            &ChavePrivada {
                publica: ChavePublica {
                    kid: Some("k1".into()),
                    ..outra.publica.clone()
                },
                ..outra.clone()
            },
        );
        assert!(conferir(&falso, &chaves)
            .unwrap_err()
            .contains("não confere"));
        // alg none
        let partes: Vec<&str> = t.split('.').collect();
        let nenhum = format!(
            "{}.{}.",
            base64::codificar_url(b"{\"alg\":\"none\"}"),
            partes[1]
        );
        assert!(conferir(&nenhum, &chaves).unwrap_err().contains("recusado"));
        // corpo trocado
        let trocado = format!(
            "{}.{}.{}",
            partes[0],
            base64::codificar_url(b"{\"iss\":\"outro\"}"),
            partes[2]
        );
        assert!(conferir(&trocado, &chaves).is_err());
        assert!(conferir("abc", &chaves).is_err());
    }
}
