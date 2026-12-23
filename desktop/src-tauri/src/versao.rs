//! Aviso de versão nova. Uma vez por dia o app pergunta ao GitHub qual é o
//! lançamento mais recente, e a página mostra um aviso quando ele é mais novo.
//!
//! O pedido é um HEAD na página pública de lançamentos, sem corpo, sem
//! cookies e sem nada do aluno: nem o código, nem a conta, nem a versão
//! instalada. A resposta é um desvio para a etiqueta (`.../tag/v1.0.1`), e só
//! esse número é lido. Nada é baixado nem instalado sozinho. No modo prova o
//! pedido nem sai, e a chave das Preferências desliga de vez.

use std::time::Duration;

use crate::ia::Prova;

/// A página do lançamento mais recente, que também é a que o aviso abre.
pub const PAGINA: &str = "https://github.com/gabrielandre-math/gandr/releases/latest";

type Versao = (u32, u32, u32);

/// "1.2.3" ou "v1.2.3". Uma versão de teste ("1.2.3-beta") não conta.
fn ler_versao(t: &str) -> Option<Versao> {
    let mut partes = t.strip_prefix('v').unwrap_or(t).split('.');
    let mut numero = || {
        let p = partes.next()?;
        (!p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
            .then(|| p.parse().ok())
            .flatten()
    };
    let v = (numero()?, numero()?, numero()?);
    partes.next().is_none().then_some(v)
}

/// A versão do desvio, se for mais nova que a instalada.
fn mais_nova(desvio: &str, instalada: &str) -> Option<String> {
    let etiqueta = desvio.split("/releases/tag/").nth(1)?;
    let (a, b, c) = ler_versao(etiqueta)?;
    ((a, b, c) > ler_versao(instalada)?).then(|| format!("{a}.{b}.{c}"))
}

/// A versão nova, ou `None` se não há, se o modo prova está ligado ou se a rede falhou.
pub async fn procurar(prova: &Prova, pagina: &str, instalada: &str) -> Option<String> {
    if prova.ativa() {
        return None;
    }
    let cliente = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(10))
        .user_agent("gandr")
        .build()
        .ok()?;
    let r = cliente.head(pagina).send().await.ok()?;
    let desvio = r.headers().get("location")?.to_str().ok()?;
    mais_nova(desvio, instalada)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// Um servidor que responde uma vez com um desvio e devolve o pedido que recebeu.
    fn servidor(desvio: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let s = TcpListener::bind("127.0.0.1:0").unwrap();
        let endereco = format!("http://{}/releases/latest", s.local_addr().unwrap());
        let t = std::thread::spawn(move || {
            let (mut c, _) = s.accept().unwrap();
            let mut b = [0u8; 4096];
            let n = c.read(&mut b).unwrap();
            write!(
                c,
                "HTTP/1.1 302 Found\r\nLocation: {desvio}\r\nContent-Length: 0\r\n\r\n"
            )
            .unwrap();
            String::from_utf8_lossy(&b[..n]).into_owned()
        });
        (endereco, t)
    }

    #[test]
    fn compara_as_versoes_por_numero() {
        let d = |v: &str| format!("https://github.com/x/gandr/releases/tag/{v}");
        assert_eq!(mais_nova(&d("v1.0.1"), "1.0.0"), Some("1.0.1".into()));
        assert_eq!(mais_nova(&d("v1.10.0"), "1.9.9"), Some("1.10.0".into()));
        for v in [
            "v1.0.0",
            "v0.2.0",
            "v1.1.0-beta",
            "v1.1",
            "v1.1.0/../x",
            "v",
        ] {
            assert_eq!(mais_nova(&d(v), "1.0.0"), None, "{v}");
        }
        assert_eq!(
            mais_nova("https://github.com/x/gandr/releases", "1.0.0"),
            None
        );
    }

    #[test]
    fn o_pedido_nao_leva_nada_do_aluno() {
        let (endereco, t) = servidor("https://github.com/x/gandr/releases/tag/v9.0.0");
        let prova = Prova::nova(false, None);
        let r = tauri::async_runtime::block_on(procurar(&prova, &endereco, "1.0.0"));
        assert_eq!(r, Some("9.0.0".into()));
        let pedido = t.join().unwrap().to_lowercase();
        let mut linhas = pedido.trim_end().lines();
        assert_eq!(linhas.next(), Some("head /releases/latest http/1.1"));
        let mut nomes: Vec<&str> = linhas.filter_map(|l| l.split(':').next()).collect();
        nomes.sort_unstable();
        assert_eq!(nomes, ["accept", "host", "user-agent"], "{pedido}");
        assert!(pedido.contains("user-agent: gandr\r\n"), "{pedido}");
    }

    #[test]
    fn no_modo_prova_nenhum_pedido_sai() {
        let s = TcpListener::bind("127.0.0.1:0").unwrap();
        s.set_nonblocking(true).unwrap();
        let endereco = format!("http://{}/", s.local_addr().unwrap());
        let prova = Prova::nova(true, None);
        let r = tauri::async_runtime::block_on(procurar(&prova, &endereco, "1.0.0"));
        assert_eq!(r, None);
        assert!(s.accept().is_err());
    }
}
