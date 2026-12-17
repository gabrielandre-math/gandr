//! RSA para o JWT RS256: geração de chaves (Miller e Rabin), assinatura e
//! verificação PKCS #1 v1.5 com SHA-256, chaves no formato JWK e a chave
//! pública em PEM (SubjectPublicKeyInfo), que o Moodle aceita colada.

use crate::base64;
use crate::inteiro::Natural;
use crate::json::Json;
use gandr_pacotes::soma::sha256_bytes;

/// Prefixo DER do `DigestInfo` do SHA-256 (RFC 8017, seção 9.2).
const DIGEST_INFO_SHA256: [u8; 19] = [
    0x30, 0x31, 0x30, 0x0d, 0x06, 0x09, 0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01, 0x05,
    0x00, 0x04, 0x20,
];

/// Chave pública RSA, com o identificador (`kid`) do JWKS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChavePublica {
    pub n: Natural,
    pub e: Natural,
    pub kid: Option<String>,
}

/// Chave privada RSA (com os valores do teorema chinês do resto).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChavePrivada {
    pub publica: ChavePublica,
    pub d: Natural,
    pub p: Natural,
    pub q: Natural,
    pub dp: Natural,
    pub dq: Natural,
    pub qi: Natural,
}

/// Primos pequenos para descartar candidatos antes de Miller e Rabin.
fn primos_pequenos() -> Vec<u64> {
    let mut v = Vec::new();
    let mut crivo = vec![true; 2000];
    for i in 2..crivo.len() {
        if crivo[i] {
            v.push(i as u64);
            let mut j = i * i;
            while j < crivo.len() {
                crivo[j] = false;
                j += i;
            }
        }
    }
    v
}

/// Teste de Miller e Rabin com `rodadas` bases aleatórias.
fn provavel_primo(n: &Natural, rodadas: usize) -> Result<bool, String> {
    let um = Natural::de(1);
    let n1 = n.subtrair(&um);
    let mut d = n1.clone();
    let mut s = 0;
    while d.eh_par() {
        let (q, _) = d.dividir(&Natural::de(2));
        d = q;
        s += 1;
    }
    let bytes = n.bits().div_ceil(8);
    'rodada: for _ in 0..rodadas {
        // base em [2, n - 2]
        let a = Natural::de_bytes(&crate::aleatorio::bytes(bytes)?)
            .resto(&n1.subtrair(&um))
            .somar(&Natural::de(2));
        let mut x = a.potencia_mod(&d, n);
        if x == um || x == n1 {
            continue;
        }
        for _ in 1..s {
            x = x.multiplicar(&x).resto(n);
            if x == n1 {
                continue 'rodada;
            }
        }
        return Ok(false);
    }
    Ok(true)
}

/// Um primo aleatório de exatamente `bits` bits (os dois bits mais altos
/// ligados, para o produto de dois ter o dobro de bits) com `p - 1` primo
/// com `e`.
fn primo(bits: usize, e: u64) -> Result<Natural, String> {
    let pequenos = primos_pequenos();
    loop {
        let mut b = crate::aleatorio::bytes(bits.div_ceil(8))?;
        let excesso = b.len() * 8 - bits;
        b[0] &= 0xff >> excesso;
        let mut n = Natural::de_bytes(&b);
        n.ligar_bit(bits - 1);
        n.ligar_bit(bits - 2);
        n.ligar_bit(0);
        if pequenos
            .iter()
            .any(|&p| n.resto_u64(p) == 0 && n != Natural::de(p))
        {
            continue;
        }
        if n.resto_u64(e) == 1 {
            continue;
        }
        if provavel_primo(&n, 1)? && provavel_primo(&n, 40)? {
            return Ok(n);
        }
    }
}

impl ChavePrivada {
    /// Gera um par de chaves de `bits` bits (2048 para uso real; os testes
    /// usam chaves menores para rodar depressa) com expoente 65537.
    pub fn gerar(bits: usize, kid: &str) -> Result<ChavePrivada, String> {
        if bits < 512 || !bits.is_multiple_of(2) || bits > 8192 {
            return Err(format!(
                "tamanho de chave inválido: {bits} bits (use um número par entre 512 e 8192; 2048 é o recomendado)"
            ));
        }
        let e = Natural::de(65_537);
        loop {
            let p = primo(bits / 2, 65_537)?;
            let q = primo(bits / 2, 65_537)?;
            if p == q {
                continue;
            }
            let (p, q) = if p > q { (p, q) } else { (q, p) };
            let um = Natural::de(1);
            let p1 = p.subtrair(&um);
            let q1 = q.subtrair(&um);
            let fi = p1.multiplicar(&q1);
            let Some(d) = e.inverso_mod(&fi) else {
                continue;
            };
            let Some(qi) = q.inverso_mod(&p) else {
                continue;
            };
            let n = p.multiplicar(&q);
            if n.bits() != bits {
                continue;
            }
            return Ok(ChavePrivada {
                publica: ChavePublica {
                    n,
                    e: e.clone(),
                    kid: Some(kid.to_string()),
                },
                dp: d.resto(&p1),
                dq: d.resto(&q1),
                d,
                p,
                q,
                qi,
            });
        }
    }

    /// Assina `mensagem` com RS256 (PKCS #1 v1.5 e SHA-256).
    pub fn assinar(&self, mensagem: &[u8]) -> Vec<u8> {
        let k = self.publica.tamanho();
        let em = codificar_emsa(&sha256_bytes(mensagem), k).expect("chave pequena demais");
        let m = Natural::de_bytes(&em);
        // teorema chinês do resto
        let m1 = m.potencia_mod(&self.dp, &self.p);
        let m2 = m.potencia_mod(&self.dq, &self.q);
        let m2p = m2.resto(&self.p);
        let dif = if m1 >= m2p {
            m1.subtrair(&m2p)
        } else {
            m1.somar(&self.p).subtrair(&m2p)
        };
        let h = self.qi.multiplicar(&dif).resto(&self.p);
        let s = m2.somar(&h.multiplicar(&self.q));
        // confere antes de entregar (um erro aqui vazaria a chave)
        assert_eq!(
            s.potencia_mod(&self.publica.e, &self.publica.n),
            m,
            "assinatura RSA inconsistente"
        );
        s.bytes_com(k).expect("assinatura maior que o módulo")
    }

    /// A chave no formato JWK privado (com `d`, `p`, `q`, `dp`, `dq`, `qi`).
    pub fn jwk(&self) -> Json {
        let b = |x: &Natural| Json::Texto(base64::codificar_url(&x.bytes()));
        let mut j = self.publica.jwk();
        for (k, v) in [
            ("d", &self.d),
            ("p", &self.p),
            ("q", &self.q),
            ("dp", &self.dp),
            ("dq", &self.dq),
            ("qi", &self.qi),
        ] {
            j.inserir(k, b(v));
        }
        j
    }

    /// Lê uma chave privada no formato JWK.
    pub fn de_jwk(j: &Json) -> Result<ChavePrivada, String> {
        let publica = ChavePublica::de_jwk(j)?;
        let campo = |k: &str| -> Result<Natural, String> {
            j.obter(k)
                .and_then(|x| x.texto())
                .and_then(base64::decodificar)
                .map(|b| Natural::de_bytes(&b))
                .ok_or_else(|| format!("a chave privada não tem o campo `{k}`"))
        };
        let c = ChavePrivada {
            publica,
            d: campo("d")?,
            p: campo("p")?,
            q: campo("q")?,
            dp: campo("dp")?,
            dq: campo("dq")?,
            qi: campo("qi")?,
        };
        if c.p.multiplicar(&c.q) != c.publica.n {
            return Err("a chave privada não confere: p vezes q não dá n".into());
        }
        Ok(c)
    }
}

impl ChavePublica {
    /// Tamanho do módulo em bytes.
    pub fn tamanho(&self) -> usize {
        self.n.bits().div_ceil(8)
    }

    /// Confere uma assinatura RS256.
    pub fn verificar(&self, mensagem: &[u8], assinatura: &[u8]) -> bool {
        let k = self.tamanho();
        if assinatura.len() != k || self.n.bits() < 512 {
            return false;
        }
        let s = Natural::de_bytes(assinatura);
        if s >= self.n {
            return false;
        }
        let m = s.potencia_mod(&self.e, &self.n);
        let Some(em) = m.bytes_com(k) else {
            return false;
        };
        codificar_emsa(&sha256_bytes(mensagem), k).is_some_and(|esperado| esperado == em)
    }

    /// A chave no formato JWK público.
    pub fn jwk(&self) -> Json {
        let mut j = Json::objeto()
            .com("kty", "RSA")
            .com("alg", "RS256")
            .com("use", "sig");
        if let Some(k) = &self.kid {
            j = j.com("kid", k.as_str());
        }
        j.com("n", base64::codificar_url(&self.n.bytes()))
            .com("e", base64::codificar_url(&self.e.bytes()))
    }

    /// Lê uma chave pública JWK (de um JWKS ou de uma chave privada).
    pub fn de_jwk(j: &Json) -> Result<ChavePublica, String> {
        if j.obter("kty").and_then(|k| k.texto()) != Some("RSA") {
            return Err("a chave não é RSA (`kty` diferente de \"RSA\")".into());
        }
        let campo = |k: &str| -> Result<Natural, String> {
            j.obter(k)
                .and_then(|x| x.texto())
                .and_then(base64::decodificar)
                .map(|b| Natural::de_bytes(&b))
                .ok_or_else(|| format!("a chave RSA não tem o campo `{k}`"))
        };
        Ok(ChavePublica {
            n: campo("n")?,
            e: campo("e")?,
            kid: j.obter("kid").and_then(|k| k.texto()).map(String::from),
        })
    }

    /// A chave em PEM (`-----BEGIN PUBLIC KEY-----`, SubjectPublicKeyInfo).
    pub fn pem(&self) -> String {
        let rsa = der_sequencia(&[der_inteiro(&self.n), der_inteiro(&self.e)]);
        let mut bits = vec![0u8];
        bits.extend_from_slice(&rsa);
        let algoritmo = der_sequencia(&[
            vec![
                0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01,
            ],
            vec![0x05, 0x00],
        ]);
        let spki = der_sequencia(&[algoritmo, der(0x03, &bits)]);
        let b64 = base64::codificar(&spki);
        let mut s = String::from("-----BEGIN PUBLIC KEY-----\n");
        for linha in b64.as_bytes().chunks(64) {
            s.push_str(std::str::from_utf8(linha).unwrap_or_default());
            s.push('\n');
        }
        s.push_str("-----END PUBLIC KEY-----\n");
        s
    }

    /// Lê uma chave pública em PEM: `PUBLIC KEY` (SubjectPublicKeyInfo) ou
    /// `RSA PUBLIC KEY` (PKCS #1).
    pub fn de_pem(texto: &str) -> Result<ChavePublica, String> {
        let corpo: String = texto
            .lines()
            .filter(|l| !l.starts_with("-----"))
            .collect::<Vec<_>>()
            .join("");
        let der = base64::decodificar(&corpo).ok_or("o PEM não está em Base64")?;
        let mut l = LeitorDer { b: &der, pos: 0 };
        let externo = l.elemento(0x30)?;
        let mut dentro = LeitorDer { b: externo, pos: 0 };
        let rsa: &[u8] = if dentro.b.first() == Some(&0x30) {
            // SubjectPublicKeyInfo: algoritmo e cadeia de bits
            dentro.elemento(0x30)?;
            let bits = dentro.elemento(0x03)?;
            let (zero, resto) = bits.split_first().ok_or("cadeia de bits vazia")?;
            if *zero != 0 {
                return Err("cadeia de bits com bits sobrando".into());
            }
            let mut r = LeitorDer { b: resto, pos: 0 };
            r.elemento(0x30)?
        } else {
            externo
        };
        let mut r = LeitorDer { b: rsa, pos: 0 };
        let n = Natural::de_bytes(r.elemento(0x02)?);
        let e = Natural::de_bytes(r.elemento(0x02)?);
        Ok(ChavePublica { n, e, kid: None })
    }
}

/// EMSA-PKCS1-v1_5: `00 01 FF..FF 00 DigestInfo resumo`, com `k` bytes.
fn codificar_emsa(resumo: &[u8; 32], k: usize) -> Option<Vec<u8>> {
    let t_len = DIGEST_INFO_SHA256.len() + resumo.len();
    if k < t_len + 11 {
        return None;
    }
    let mut em = vec![0x00, 0x01];
    em.extend(std::iter::repeat_n(0xff, k - t_len - 3));
    em.push(0x00);
    em.extend_from_slice(&DIGEST_INFO_SHA256);
    em.extend_from_slice(resumo);
    Some(em)
}

fn der(etiqueta: u8, conteudo: &[u8]) -> Vec<u8> {
    let mut v = vec![etiqueta];
    let n = conteudo.len();
    if n < 128 {
        v.push(n as u8);
    } else {
        let b: Vec<u8> = n
            .to_be_bytes()
            .iter()
            .copied()
            .skip_while(|x| *x == 0)
            .collect();
        v.push(0x80 | b.len() as u8);
        v.extend_from_slice(&b);
    }
    v.extend_from_slice(conteudo);
    v
}

fn der_inteiro(x: &Natural) -> Vec<u8> {
    let mut b = x.bytes();
    if b.is_empty() || b[0] & 0x80 != 0 {
        b.insert(0, 0);
    }
    der(0x02, &b)
}

fn der_sequencia(partes: &[Vec<u8>]) -> Vec<u8> {
    der(0x30, &partes.concat())
}

struct LeitorDer<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> LeitorDer<'a> {
    fn elemento(&mut self, etiqueta: u8) -> Result<&'a [u8], String> {
        let erro = || "a chave PEM não está no formato esperado (DER inválido)".to_string();
        if self.b.get(self.pos) != Some(&etiqueta) {
            return Err(erro());
        }
        let mut i = self.pos + 1;
        let primeiro = *self.b.get(i).ok_or_else(erro)?;
        i += 1;
        let n = if primeiro < 0x80 {
            primeiro as usize
        } else {
            let k = (primeiro & 0x7f) as usize;
            if k == 0 || k > 4 {
                return Err(erro());
            }
            let mut n = 0usize;
            for _ in 0..k {
                n = (n << 8) | *self.b.get(i).ok_or_else(erro)? as usize;
                i += 1;
            }
            n
        };
        let fim = i
            .checked_add(n)
            .filter(|f| *f <= self.b.len())
            .ok_or_else(erro)?;
        self.pos = fim;
        Ok(&self.b[i..fim])
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn gera_assina_e_verifica() {
        let c = ChavePrivada::gerar(768, "teste").unwrap();
        assert_eq!(c.publica.n.bits(), 768);
        let s = c.assinar(b"mensagem");
        assert!(c.publica.verificar(b"mensagem", &s));
        assert!(!c.publica.verificar(b"mensagem!", &s));
        let mut adulterada = s.clone();
        adulterada[10] ^= 1;
        assert!(!c.publica.verificar(b"mensagem", &adulterada));
        // JWK e PEM, ida e volta
        let de_volta = ChavePrivada::de_jwk(&c.jwk()).unwrap();
        assert_eq!(de_volta, c);
        let pem = c.publica.pem();
        assert!(pem.starts_with("-----BEGIN PUBLIC KEY-----\n"));
        let lida = ChavePublica::de_pem(&pem).unwrap();
        assert_eq!((lida.n, lida.e), (c.publica.n.clone(), c.publica.e.clone()));
    }

    #[test]
    fn vetor_conhecido_do_rs256() {
        // chave de exemplo da RFC 7515 (apêndice A.2) e a assinatura dela
        let jwk = Json::ler(r#"{"kty":"RSA","n":"ofgWCuLjybRlzo0tZWJjNiuSfb4p4fAkd_wWJcyQoTbji9k0l8W26mPddxHmfHQp-Vaw-4qPCJrcS2mJPMEzP1Pt0Bm4d4QlL-yRT-SFd2lZS-pCgNMsD1W_YpRPEwOWvG6b32690r2jZ47soMZo9wGzjb_7OMg0LOL-bSf63kpaSHSXndS5z5rexMdbBYUsLA9e-KXBdQOS-UTo7WTBEMa2R2CapHg665xsmtdVMTBQY4uDZlxvb3qCo5ZwKh9kG4LT6_I5IhlJH7aGhyxXFvUK-DWNmoudF8NAco9_h9iaGNj8q2ethFkMLs91kzk2PAcDTW9gb54h4FRWyuXpoQ","e":"AQAB"}"#).unwrap();
        let c = ChavePublica::de_jwk(&jwk).unwrap();
        let entrada = b"eyJhbGciOiJSUzI1NiJ9.eyJpc3MiOiJqb2UiLA0KICJleHAiOjEzMDA4MTkzODAsDQogImh0dHA6Ly9leGFtcGxlLmNvbS9pc19yb290Ijp0cnVlfQ";
        let assinatura = base64::decodificar("cC4hiUPoj9Eetdgtv3hF80EGrhuB__dzERat0XF9g2VtQgr9PJbu3XOiZj5RZmh7AAuHIm4Bh-0Qc_lF5YKt_O8W2Fp5jujGbds9uJdbF9CUAr7t1dnZcAcQjbKBYNX4BAynRFdiuB--f_nZLgrnbyTyWzO75vRK5h6xBArLIARNPvkSjtQBMHlb1L07Qe7K0GarZRmB_eSN9383LcOLn6_dO--xi12jzDwusC-eOkHWEsqtFZESc6BfI7noOPqvhJ1phCnvWh6IeYI2w9QOYEUipUTI8np6LbgGY9Fs98rqVt5AXLIhWkWywlVmtVrBp0igcN_IoypGlUPQGe77Rw").unwrap();
        assert!(c.verificar(entrada, &assinatura));
        assert!(!c.verificar(b"outra coisa", &assinatura));
    }
}
