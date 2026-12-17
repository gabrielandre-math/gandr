//! Relógio: segundos desde 1970 e datas ISO 8601 (para o `timestamp` das
//! notas), sem bibliotecas.

use std::time::{SystemTime, UNIX_EPOCH};

/// Segundos desde 1º de janeiro de 1970 (UTC).
pub fn agora() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// A data civil de um instante: ano, mês, dia, hora, minuto, segundo e dia
/// da semana (0 é domingo).
pub fn civil(segundos: i64) -> (i64, i64, i64, i64, i64, i64, i64) {
    let dias = segundos.div_euclid(86_400);
    let resto = segundos.rem_euclid(86_400);
    // algoritmo de Howard Hinnant (dias para data civil)
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    let semana = (dias + 4).rem_euclid(7);
    (y, m, d, resto / 3600, resto % 3600 / 60, resto % 60, semana)
}

/// `2026-12-15T13:45:00Z` a partir dos segundos desde 1970.
pub fn iso8601(segundos: i64) -> String {
    let (y, m, d, h, mi, s, _) = civil(segundos);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// `2026-12-15`, o dia em UTC (nome dos arquivos de backup).
pub fn dia(segundos: i64) -> String {
    iso8601(segundos)[..10].to_string()
}

/// A data do cabeçalho `Date` de um e-mail: `Tue, 15 Dec 2026 13:45:00 +0000`.
pub fn rfc2822(segundos: i64) -> String {
    const SEMANA: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MESES: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (y, m, d, h, mi, s, w) = civil(segundos);
    format!(
        "{}, {d:02} {} {y:04} {h:02}:{mi:02}:{s:02} +0000",
        SEMANA[w as usize],
        MESES[(m - 1) as usize]
    )
}

/// `15/12/2026 às 10:45` no fuso dado em minutos (-180 é o de Brasília).
pub fn data_hora(segundos: i64, fuso_minutos: i64) -> String {
    let (y, m, d, h, mi, _, _) = civil(segundos + fuso_minutos * 60);
    format!("{d:02}/{m:02}/{y:04} às {h:02}:{mi:02}")
}

/// `-03:00` vira -180 minutos; `+05:30`, 330.
pub fn ler_fuso(texto: &str) -> Option<i64> {
    let t = texto.trim();
    let (sinal, resto) = match t.as_bytes().first()? {
        b'-' => (-1, &t[1..]),
        b'+' => (1, &t[1..]),
        _ => return None,
    };
    let (h, m) = resto.split_once(':')?;
    if h.len() != 2 || m.len() != 2 {
        return None;
    }
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    (h <= 14 && m < 60).then_some(sinal * (h * 60 + m))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn datas_conhecidas() {
        assert_eq!(iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso8601(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso8601(1_796_000_000), "2026-11-30T00:53:20Z");
        assert_eq!(dia(1_796_000_000), "2026-11-30");
        assert_eq!(rfc2822(0), "Thu, 01 Jan 1970 00:00:00 +0000");
        assert_eq!(rfc2822(1_796_000_000), "Mon, 30 Nov 2026 00:53:20 +0000");
        assert_eq!(data_hora(1_796_000_000, -180), "29/11/2026 às 21:53");
    }

    #[test]
    fn fusos() {
        assert_eq!(ler_fuso("-03:00"), Some(-180));
        assert_eq!(ler_fuso("+05:30"), Some(330));
        assert_eq!(ler_fuso("+00:00"), Some(0));
        for ruim in ["", "03:00", "-3:00", "-03:60", "-15:00", "x"] {
            assert_eq!(ler_fuso(ruim), None, "{ruim}");
        }
    }
}
