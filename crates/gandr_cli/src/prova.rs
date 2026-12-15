//! Modo prova do corretor: o resumo criptográfico (SHA-256) de cada resposta
//! e o registro das execuções (`prova.log`), com horário, para conferir
//! depois que a resposta corrigida é a mesma que o aluno entregou.

use crate::corretor::Correcao;
use std::time::{SystemTime, UNIX_EPOCH};

/// SHA-256 de `dados`, em hexadecimal minúsculo (o mesmo do módulo `cripto`).
pub fn sha256(dados: &[u8]) -> String {
    gandr_padrao::hashes::sha256_hex(dados)
}

/// Data e hora (UTC) de `segundos` desde 1970, como `2026-12-15T13:45:02Z`.
pub fn horario_utc(segundos: i64) -> String {
    let dias = segundos.div_euclid(86_400);
    let resto = segundos.rem_euclid(86_400);
    // algoritmo de Howard Hinnant: dias desde 1970 para data civil
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        resto / 3600,
        resto % 3600 / 60,
        resto % 60
    )
}

/// Agora, em segundos desde 1970.
pub fn agora() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Cabeçalho do registro (gravado quando o arquivo é criado).
pub const CABECALHO: &str = "horario\taluno\tarquivo\tsha256\tnota\ttestes\n";

/// Uma linha do registro para a correção `c`, feita no horário `quando`.
pub fn linha_de_registro(c: &Correcao, quando: i64) -> String {
    let limpo = |t: &str| t.replace(['\t', '\n', '\r'], " ");
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}/{}\n",
        horario_utc(quando),
        limpo(&c.aluno),
        limpo(&c.arquivo),
        c.hash.as_deref().unwrap_or("-"),
        crate::corretor::numero_br(c.nota).replace(',', "."),
        c.passados(),
        c.total()
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sha256_dos_vetores_conhecidos() {
        assert_eq!(
            sha256(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        let mil: Vec<u8> = vec![b'a'; 1000];
        assert_eq!(sha256(&mil).len(), 64);
    }

    #[test]
    fn horario_em_utc() {
        assert_eq!(horario_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(horario_utc(1_765_806_302), "2025-12-15T13:45:02Z");
        assert_eq!(horario_utc(951_782_400), "2000-02-29T00:00:00Z");
    }
}
