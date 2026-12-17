//! O resto do módulo `tempo`: datas com fuso horário, durações, formatação
//! em português e cronômetro. O fuso padrão é o de Brasília (UTC-3); o Brasil
//! não tem horário de verão desde 2019, então os fusos aqui são deslocamentos
//! fixos.

use crate::nativos::{com, como, valor, CronometroV, DataV, DuracaoV, EstadoCronometro};
use crate::{arg, int, invalida, real, texto, tipo_errado, v_texto};
use gandr_semantica::Receptor;
use gandr_vm::relogio::Instante;
use gandr_vm::{ErroExec, FnNativa, Resultado, Valor, Vm};
use std::cell::RefCell;

pub(crate) const BRASILIA: i32 = -180;

const MESES: [&str; 12] = [
    "janeiro",
    "fevereiro",
    "março",
    "abril",
    "maio",
    "junho",
    "julho",
    "agosto",
    "setembro",
    "outubro",
    "novembro",
    "dezembro",
];

const DIAS: [&str; 7] = [
    "domingo",
    "segunda-feira",
    "terça-feira",
    "quarta-feira",
    "quinta-feira",
    "sexta-feira",
    "sábado",
];

/// Fusos conhecidos pelo nome (minutos a leste de UTC).
const FUSOS: [(&str, i32); 12] = [
    ("UTC", 0),
    ("Brasília", -180),
    ("São Paulo", -180),
    ("Rio de Janeiro", -180),
    ("Salvador", -180),
    ("Recife", -180),
    ("Belém", -180),
    ("Fernando de Noronha", -120),
    ("Manaus", -240),
    ("Cuiabá", -240),
    ("Porto Velho", -240),
    ("Rio Branco", -300),
];

// ----- calendário ------------------------------------------------------------------

/// Dias desde 1/1/1970 para uma data civil (algoritmo de Howard Hinnant).
fn dias_de_data(a: i64, m: i64, d: i64) -> i64 {
    let a = if m <= 2 { a - 1 } else { a };
    let era = a.div_euclid(400);
    let yoe = a - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Data civil (ano, mês, dia) para dias desde 1/1/1970.
fn data_de_dias(dias: i64) -> (i64, i64, i64) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn bissexto(a: i64) -> bool {
    (a % 4 == 0 && a % 100 != 0) || a % 400 == 0
}

fn dias_no_mes(a: i64, m: i64) -> i64 {
    match m {
        2 if bissexto(a) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Os campos de uma data, no fuso dela.
struct Campos {
    ano: i64,
    mes: i64,
    dia: i64,
    hora: i64,
    minuto: i64,
    segundo: i64,
    milis: i64,
    /// 0 = domingo.
    semana: i64,
}

fn campos(d: &DataV) -> Campos {
    let local = d.ms + d.fuso_min as i64 * 60_000;
    let dias = local.div_euclid(86_400_000);
    let resto = local.rem_euclid(86_400_000);
    let (ano, mes, dia) = data_de_dias(dias);
    Campos {
        ano,
        mes,
        dia,
        hora: resto / 3_600_000,
        minuto: resto / 60_000 % 60,
        segundo: resto / 1000 % 60,
        milis: resto % 1000,
        semana: (dias + 4).rem_euclid(7),
    }
}

fn texto_fuso(min: i32) -> String {
    if min == 0 {
        return "UTC".into();
    }
    let s = if min < 0 { '-' } else { '+' };
    let (h, m) = (min.abs() / 60, min.abs() % 60);
    if m == 0 {
        format!("UTC{s}{h}")
    } else {
        format!("UTC{s}{h}:{m:02}")
    }
}

/// Lê um fuso: horas (inteiro ou real), o nome de um lugar ou um texto como
/// "UTC-3", "-03:00" ou "+0530".
fn ler_fuso(v: Option<&Valor>) -> Resultado<i32> {
    let erro = |t: &str| {
        ErroExec::novo("E3012", format!("não conheço o fuso horário {t:?}"))
            .sugerindo("use as horas de diferença para UTC (como -3), um texto como \"UTC-3\" ou o nome de uma capital, como \"Manaus\"")
            .explicando(format!(
                "os fusos com nome são: {}",
                FUSOS.iter().map(|f| f.0).collect::<Vec<_>>().join(", ")
            ))
    };
    let min = match v {
        None => return Ok(BRASILIA),
        Some(Valor::Inteiro(h)) => h.saturating_mul(60),
        Some(Valor::Real(h)) => (h * 60.0).round() as i64,
        Some(Valor::Texto(t)) => {
            let alvo = gandr_diagnosticos::sem_acentos(t.trim()).to_lowercase();
            if let Some((_, m)) = FUSOS
                .iter()
                .find(|(n, _)| gandr_diagnosticos::sem_acentos(n).to_lowercase() == alvo)
            {
                *m as i64
            } else {
                let r = alvo
                    .strip_prefix("utc")
                    .or_else(|| alvo.strip_prefix("gmt"))
                    .unwrap_or(&alvo)
                    .trim();
                if r.is_empty() || r == "z" {
                    0
                } else {
                    ler_deslocamento(r).ok_or_else(|| erro(t))?
                }
            }
        }
        Some(v) => {
            return Err(tipo_errado(
                "o fuso precisa ser um número de horas ou um texto",
                v,
            ))
        }
    };
    if min.abs() > 14 * 60 {
        return Err(invalida(format!(
            "o fuso {} está fora da faixa de UTC-14 a UTC+14",
            texto_fuso(min.clamp(-100_000, 100_000) as i32)
        )));
    }
    Ok(min as i32)
}

/// "+3", "-03:00", "+0530", "-3:30" em minutos.
fn ler_deslocamento(r: &str) -> Option<i64> {
    let (sinal, r) = match r.as_bytes().first()? {
        b'+' => (1, &r[1..]),
        b'-' => (-1, &r[1..]),
        _ => return None,
    };
    let (h, m) = match r.split_once(':') {
        Some((h, m)) => (h, m),
        None if r.len() == 4 => r.split_at(2),
        None => (r, "0"),
    };
    let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
    (m < 60).then_some(sinal * (h * 60 + m))
}

pub(crate) fn formatar_data(d: &DataV, modelo: &str) -> String {
    let c = campos(d);
    let mut s = String::new();
    let mut resto = modelo;
    while !resto.is_empty() {
        let tokens: [(&str, String); 11] = [
            ("aaaa", format!("{:04}", c.ano)),
            ("aa", format!("{:02}", c.ano.rem_euclid(100))),
            ("mmmm", MESES[c.mes as usize - 1].to_string()),
            ("mmm", MESES[c.mes as usize - 1].chars().take(3).collect()),
            ("mm", format!("{:02}", c.mes)),
            ("dddd", DIAS[c.semana as usize].to_string()),
            ("ddd", DIAS[c.semana as usize].chars().take(3).collect()),
            ("dd", format!("{:02}", c.dia)),
            ("hh", format!("{:02}", c.hora)),
            ("mi", format!("{:02}", c.minuto)),
            ("ss", format!("{:02}", c.segundo)),
        ];
        match tokens.iter().find(|(t, _)| resto.starts_with(t)) {
            Some((t, v)) => {
                s.push_str(v);
                resto = &resto[t.len()..];
            }
            None => {
                let ch = resto.chars().next().unwrap();
                s.push(ch);
                resto = &resto[ch.len_utf8()..];
            }
        }
    }
    s
}

fn por_extenso(d: &DataV) -> String {
    let c = campos(d);
    format!(
        "{}, {} de {} de {}",
        DIAS[c.semana as usize],
        c.dia,
        MESES[c.mes as usize - 1],
        c.ano
    )
}

fn iso(d: &DataV) -> String {
    let c = campos(d);
    let fuso = if d.fuso_min == 0 {
        "Z".to_string()
    } else {
        let m = d.fuso_min.abs();
        format!(
            "{}{:02}:{:02}",
            if d.fuso_min < 0 { '-' } else { '+' },
            m / 60,
            m % 60
        )
    };
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{}",
        c.ano, c.mes, c.dia, c.hora, c.minuto, c.segundo, fuso
    )
}

fn plural(n: i64, um: &str, varios: &str) -> String {
    format!("{n} {}", if n == 1 { um } else { varios })
}

pub(crate) fn duracao_por_extenso(ms: i64) -> String {
    let neg = ms < 0;
    let ms = ms.unsigned_abs() as i64;
    let partes: Vec<String> = [
        (ms / 86_400_000, "dia", "dias"),
        (ms / 3_600_000 % 24, "hora", "horas"),
        (ms / 60_000 % 60, "minuto", "minutos"),
        (ms / 1000 % 60, "segundo", "segundos"),
        (ms % 1000, "milissegundo", "milissegundos"),
    ]
    .iter()
    .filter(|(n, ..)| *n > 0)
    .map(|(n, um, varios)| plural(*n, um, varios))
    .collect();
    let s = match partes.len() {
        0 => "0 segundos".to_string(),
        1 => partes[0].clone(),
        n => format!("{} e {}", partes[..n - 1].join(", "), partes[n - 1]),
    };
    if neg {
        format!("menos {s}")
    } else {
        s
    }
}

fn duracao_relogio(ms: i64) -> String {
    let neg = if ms < 0 { "-" } else { "" };
    let ms = ms.unsigned_abs() as i64;
    let dias = ms / 86_400_000;
    let base = format!(
        "{:02}:{:02}:{:02}",
        ms / 3_600_000 % 24,
        ms / 60_000 % 60,
        ms / 1000 % 60
    );
    let base = if ms % 1000 != 0 {
        format!("{base}.{:03}", ms % 1000)
    } else {
        base
    };
    if dias > 0 {
        format!("{neg}{dias}d {base}")
    } else {
        format!("{neg}{base}")
    }
}

// ----- construção ------------------------------------------------------------------

/// O relógio vem do ambiente: no corretor isolado, `tempo.dormir` só adianta o relógio.
fn agora_ms(vm: &Vm) -> i64 {
    (vm.ambiente.agora_segundos() * 1000.0).floor() as i64
}

fn criar(ano: i64, mes: i64, dia: i64, h: i64, mi: i64, s: i64, fuso: i32) -> Resultado<DataV> {
    if !(1..=12).contains(&mes) {
        return Err(invalida(format!("mês {mes} não existe (vai de 1 a 12)")));
    }
    if !(-9999..=9999).contains(&ano) {
        return Err(invalida(format!(
            "ano {ano} fora da faixa aceita (de -9999 a 9999)"
        )));
    }
    if dia < 1 || dia > dias_no_mes(ano, mes) {
        return Err(invalida(format!(
            "o dia {dia} não existe em {} de {ano}",
            MESES[mes as usize - 1]
        ))
        .sugerindo(format!(
            "{} de {ano} tem {} dias",
            MESES[mes as usize - 1],
            dias_no_mes(ano, mes)
        )));
    }
    if !(0..24).contains(&h) || !(0..60).contains(&mi) || !(0..60).contains(&s) {
        return Err(invalida(format!("horário inválido: {h:02}:{mi:02}:{s:02}")));
    }
    let local = ((dias_de_data(ano, mes, dia) * 24 + h) * 60 + mi) * 60 + s;
    Ok(DataV {
        ms: (local - fuso as i64 * 60) * 1000,
        fuso_min: fuso,
    })
}

/// "15/12/2026", "15/12/2026 14:30[:00]" ou "2026-12-15[T14:30:00][Z|-03:00]".
fn ler_data(t: &str, fuso_padrao: i32) -> Option<DataV> {
    let t = t.trim();
    let num = |s: &str| s.trim().parse::<i64>().ok();
    let (data, resto) = match t.find(['T', ' ']) {
        Some(i) => (&t[..i], t[i + 1..].trim()),
        None => (t, ""),
    };
    let (ano, mes, dia) = if data.contains('/') {
        let p: Vec<&str> = data.split('/').collect();
        if p.len() != 3 {
            return None;
        }
        (num(p[2])?, num(p[1])?, num(p[0])?)
    } else {
        let p: Vec<&str> = data.split('-').collect();
        if p.len() != 3 {
            return None;
        }
        (num(p[0])?, num(p[1])?, num(p[2])?)
    };
    let mut fuso = fuso_padrao;
    let mut hora = resto;
    if let Some(h) = resto.strip_suffix('Z') {
        fuso = 0;
        hora = h;
    } else if let Some(i) = resto.rfind(['+', '-']) {
        fuso = ler_deslocamento(&resto[i..])? as i32;
        hora = &resto[..i];
    }
    let (h, mi, s) = if hora.is_empty() {
        (0, 0, 0)
    } else {
        let p: Vec<&str> = hora.split(':').collect();
        match p.len() {
            2 => (num(p[0])?, num(p[1])?, 0),
            3 => (num(p[0])?, num(p[1])?, num(p[2].split('.').next()?)?),
            _ => return None,
        }
    };
    criar(ano, mes, dia, h, mi, s, fuso).ok()
}

fn data_arg(a: &[Valor], i: usize) -> Resultado<DataV> {
    com::<DataV, _>(a, i, "uma data", |d| Ok(*d))
}

fn duracao_arg(a: &[Valor], i: usize) -> Resultado<i64> {
    com::<DuracaoV, _>(a, i, "uma duração", |d| Ok(d.0))
}

fn somar_ms(d: DataV, ms: i64) -> Resultado<Valor> {
    let ms = d.ms.checked_add(ms).ok_or_else(gandr_vm::estouro)?;
    Ok(valor(DataV { ms, ..d }))
}

fn cronometro(a: &[Valor]) -> Resultado<std::rc::Rc<Box<dyn gandr_vm::ValorNativo>>> {
    crate::nativos::nativo::<CronometroV>(a, 0, "um cronômetro")
}

fn com_cronometro<R>(a: &[Valor], f: impl FnOnce(&CronometroV) -> R) -> Resultado<R> {
    let n = cronometro(a)?;
    Ok(f(n.como_any().downcast_ref::<CronometroV>().unwrap()))
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "tempo.dataHora" => |vm, a| {
            Ok(valor(DataV {
                ms: agora_ms(vm),
                fuso_min: ler_fuso(arg(a, 0))?,
            }))
        },
        "tempo.criarData" => |_, a| {
            let opc = |i: usize| {
                arg(a, i)
                    .map(|_| int(a, i))
                    .transpose()
                    .map(|x| x.unwrap_or(0))
            };
            criar(
                int(a, 0)?,
                int(a, 1)?,
                int(a, 2)?,
                opc(3)?,
                opc(4)?,
                opc(5)?,
                ler_fuso(arg(a, 6))?,
            )
            .map(valor)
        },
        "tempo.lerData" => |_, a| {
            let t = texto(a, 0)?;
            let fuso = ler_fuso(arg(a, 1))?;
            ler_data(&t, fuso).map(valor).ok_or_else(|| {
                ErroExec::novo("E3003", format!("não consegui ler a data {:?}", &*t))
                    .sugerindo("formatos aceitos: \"15/12/2026\", \"15/12/2026 14:30\" e \"2026-12-15T14:30:00-03:00\"")
            })
        },
        "tempo.duração" => |_, a| {
            let mut ms: f64 = 0.0;
            for (i, fator) in [86_400_000.0, 3_600_000.0, 60_000.0, 1000.0, 1.0]
                .iter()
                .enumerate()
            {
                if arg(a, i).is_some() {
                    ms += real(a, i)? * fator;
                }
            }
            if !ms.is_finite() || ms.abs() > 9.0e15 {
                return Err(gandr_vm::estouro());
            }
            Ok(valor(DuracaoV(ms.round() as i64)))
        },
        "tempo.cronômetro" => |_, _| {
            Ok(valor(CronometroV(RefCell::new(EstadoCronometro {
                inicio: Some(Instante::now()),
                acumulado_us: 0,
            }))))
        },
        "tempo.fusos" => |_, _| Ok(Valor::vetor(FUSOS.iter().map(|f| v_texto(f.0)).collect())),
        "tempo.nomeDoMês" => |_, a| {
            let m = int(a, 0)?;
            if !(1..=12).contains(&m) {
                return Err(invalida(format!("mês {m} não existe (vai de 1 a 12)")));
            }
            Ok(v_texto(MESES[m as usize - 1]))
        },
        "tempo.nomeDoDia" => |_, a| {
            let d = int(a, 0)?;
            if !(0..=6).contains(&d) {
                return Err(invalida(format!(
                    "dia da semana {d} não existe (vai de 0, domingo, a 6, sábado)"
                )));
            }
            Ok(v_texto(DIAS[d as usize]))
        },
        "tempo.meses" => |_, _| Ok(Valor::vetor(MESES.iter().map(v_texto).collect())),
        "tempo.diasDaSemana" => |_, _| Ok(Valor::vetor(DIAS.iter().map(v_texto).collect())),
        "tempo.éBissexto" => |_, a| Ok(Valor::Logico(bissexto(int(a, 0)?))),
        "tempo.diasNoMês" => |_, a| {
            let (ano, m) = (int(a, 0)?, int(a, 1)?);
            if !(1..=12).contains(&m) {
                return Err(invalida(format!("mês {m} não existe (vai de 1 a 12)")));
            }
            Ok(Valor::Inteiro(dias_no_mes(ano, m)))
        },
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    use Receptor::*;
    Some(match (rec, nome) {
        (Data, "ano") => |_, a| Ok(Valor::Inteiro(campos(&data_arg(a, 0)?).ano)),
        (Data, "mês") => |_, a| Ok(Valor::Inteiro(campos(&data_arg(a, 0)?).mes)),
        (Data, "dia") => |_, a| Ok(Valor::Inteiro(campos(&data_arg(a, 0)?).dia)),
        (Data, "hora") => |_, a| Ok(Valor::Inteiro(campos(&data_arg(a, 0)?).hora)),
        (Data, "minuto") => |_, a| Ok(Valor::Inteiro(campos(&data_arg(a, 0)?).minuto)),
        (Data, "segundo") => |_, a| Ok(Valor::Inteiro(campos(&data_arg(a, 0)?).segundo)),
        (Data, "milissegundo") => |_, a| Ok(Valor::Inteiro(campos(&data_arg(a, 0)?).milis)),
        (Data, "diaDaSemana") => |_, a| Ok(Valor::Inteiro(campos(&data_arg(a, 0)?).semana)),
        (Data, "diaDoAno") => |_, a| {
            let c = campos(&data_arg(a, 0)?);
            Ok(Valor::Inteiro(
                dias_de_data(c.ano, c.mes, c.dia) - dias_de_data(c.ano, 1, 1) + 1,
            ))
        },
        (Data, "nomeDoDia") => |_, a| Ok(v_texto(DIAS[campos(&data_arg(a, 0)?).semana as usize])),
        (Data, "nomeDoMês") => {
            |_, a| Ok(v_texto(MESES[campos(&data_arg(a, 0)?).mes as usize - 1]))
        }
        (Data, "fuso") => |_, a| Ok(v_texto(texto_fuso(data_arg(a, 0)?.fuso_min))),
        (Data, "noFuso") => |_, a| {
            let d = data_arg(a, 0)?;
            Ok(valor(DataV {
                ms: d.ms,
                fuso_min: ler_fuso(arg(a, 1))?,
            }))
        },
        (Data, "formatar") => |_, a| {
            let d = data_arg(a, 0)?;
            let modelo = match arg(a, 1) {
                Some(_) => texto(a, 1)?.to_string(),
                None => "dd/mm/aaaa hh:mi:ss".into(),
            };
            Ok(v_texto(formatar_data(&d, &modelo)))
        },
        (Data, "porExtenso") => |_, a| Ok(v_texto(por_extenso(&data_arg(a, 0)?))),
        (Data, "paraISO") => |_, a| Ok(v_texto(iso(&data_arg(a, 0)?))),
        (Data, "paraTexto") => |_, a| {
            Ok(v_texto(formatar_data(
                &data_arg(a, 0)?,
                "dd/mm/aaaa hh:mi:ss",
            )))
        },
        (Data, "timestamp") => |_, a| Ok(Valor::Inteiro(data_arg(a, 0)?.ms.div_euclid(1000))),
        (Data, "somar") => |_, a| somar_ms(data_arg(a, 0)?, duracao_arg(a, 1)?),
        (Data, "somarDias") => |_, a| {
            let n = int(a, 1)?;
            somar_ms(
                data_arg(a, 0)?,
                n.checked_mul(86_400_000).ok_or_else(gandr_vm::estouro)?,
            )
        },
        (Data, "somarMeses") => |_, a| {
            // mantém o dia, ou o último dia do mês quando ele não existe (31/01 + 1 mês = 28/02)
            let d = data_arg(a, 0)?;
            let c = campos(&d);
            let total = c.ano * 12 + (c.mes - 1) + int(a, 1)?;
            let (ano, mes) = (total.div_euclid(12), total.rem_euclid(12) + 1);
            let dia = c.dia.min(dias_no_mes(ano, mes));
            let mut r = criar(ano, mes, dia, c.hora, c.minuto, c.segundo, d.fuso_min)?;
            r.ms += c.milis;
            Ok(valor(r))
        },
        (Data, "subtrair") => |_, a| {
            let d = data_arg(a, 0)?;
            match a.get(1).and_then(como::<DataV>) {
                Some(o) => Ok(valor(DuracaoV(d.ms - o.ms))),
                None => somar_ms(d, -duracao_arg(a, 1)?),
            }
        },
        (Data, "comparar") => |_, a| {
            Ok(Valor::Inteiro(
                data_arg(a, 0)?.ms.cmp(&data_arg(a, 1)?.ms) as i64
            ))
        },
        (Data, "éBissexto") => |_, a| Ok(Valor::Logico(bissexto(campos(&data_arg(a, 0)?).ano))),
        // ----- duração -----
        (Duracao, "emDias") => |_, a| Ok(Valor::Real(duracao_arg(a, 0)? as f64 / 86_400_000.0)),
        (Duracao, "emHoras") => |_, a| Ok(Valor::Real(duracao_arg(a, 0)? as f64 / 3_600_000.0)),
        (Duracao, "emMinutos") => |_, a| Ok(Valor::Real(duracao_arg(a, 0)? as f64 / 60_000.0)),
        (Duracao, "emSegundos") => |_, a| Ok(Valor::Real(duracao_arg(a, 0)? as f64 / 1000.0)),
        (Duracao, "emMilissegundos") => |_, a| Ok(Valor::Inteiro(duracao_arg(a, 0)?)),
        (Duracao, "somar") => |_, a| {
            let ms = duracao_arg(a, 0)?
                .checked_add(duracao_arg(a, 1)?)
                .ok_or_else(gandr_vm::estouro)?;
            Ok(valor(DuracaoV(ms)))
        },
        (Duracao, "subtrair") => |_, a| {
            let ms = duracao_arg(a, 0)?
                .checked_sub(duracao_arg(a, 1)?)
                .ok_or_else(gandr_vm::estouro)?;
            Ok(valor(DuracaoV(ms)))
        },
        (Duracao, "multiplicar") => |_, a| {
            let ms = duracao_arg(a, 0)? as f64 * real(a, 1)?;
            if !ms.is_finite() || ms.abs() > 9.0e15 {
                return Err(gandr_vm::estouro());
            }
            Ok(valor(DuracaoV(ms.round() as i64)))
        },
        (Duracao, "formatar") => |_, a| Ok(v_texto(duracao_relogio(duracao_arg(a, 0)?))),
        (Duracao, "paraTexto") => |_, a| Ok(v_texto(duracao_por_extenso(duracao_arg(a, 0)?))),
        // ----- cronômetro -----
        (Cronometro, "parar") => |_, a| {
            com_cronometro(a, |c| {
                let mut e = c.0.borrow_mut();
                if let Some(i) = e.inicio.take() {
                    e.acumulado_us += i.elapsed().as_micros();
                }
            })?;
            Ok(Valor::Nulo)
        },
        (Cronometro, "continuar") => |_, a| {
            com_cronometro(a, |c| {
                let mut e = c.0.borrow_mut();
                if e.inicio.is_none() {
                    e.inicio = Some(Instante::now());
                }
            })?;
            Ok(Valor::Nulo)
        },
        (Cronometro, "zerar") => |_, a| {
            com_cronometro(a, |c| {
                let mut e = c.0.borrow_mut();
                e.acumulado_us = 0;
                if e.inicio.is_some() {
                    e.inicio = Some(Instante::now());
                }
            })?;
            Ok(Valor::Nulo)
        },
        (Cronometro, "decorrido") => {
            |_, a| com_cronometro(a, |c| valor(DuracaoV((c.decorrido_us() / 1000) as i64)))
        }
        (Cronometro, "milissegundos") => {
            |_, a| com_cronometro(a, |c| Valor::Inteiro((c.decorrido_us() / 1000) as i64))
        }
        (Cronometro, "segundos") => {
            |_, a| com_cronometro(a, |c| Valor::Real(c.decorrido_us() as f64 / 1e6))
        }
        (Cronometro, "rodando") => {
            |_, a| com_cronometro(a, |c| Valor::Logico(c.0.borrow().inicio.is_some()))
        }
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn calendario() {
        assert_eq!(dias_de_data(1970, 1, 1), 0);
        assert_eq!(data_de_dias(dias_de_data(2024, 2, 29)), (2024, 2, 29));
        let d = criar(2026, 12, 15, 9, 5, 0, BRASILIA).unwrap();
        assert_eq!(
            formatar_data(&d, "dddd, dd/mm/aa hh:mi"),
            "terça-feira, 15/12/26 09:05"
        );
        assert_eq!(iso(&d), "2026-12-15T09:05:00-03:00");
        assert_eq!(
            iso(&DataV {
                ms: d.ms,
                fuso_min: 0
            }),
            "2026-12-15T12:05:00Z"
        );
        assert_eq!(ler_data("2026-12-15T12:05:00Z", BRASILIA).unwrap().ms, d.ms);
        assert_eq!(ler_data("15/12/2026 09:05", BRASILIA).unwrap().ms, d.ms);
    }

    #[test]
    fn fusos_e_duracoes() {
        assert_eq!(ler_fuso(Some(&Valor::texto("manaus"))).unwrap(), -240);
        assert_eq!(ler_fuso(Some(&Valor::texto("UTC+05:30"))).unwrap(), 330);
        assert_eq!(ler_fuso(Some(&Valor::Inteiro(-3))).unwrap(), -180);
        assert_eq!(texto_fuso(-180), "UTC-3");
        assert_eq!(
            duracao_por_extenso(90_061_000),
            "1 dia, 1 hora, 1 minuto e 1 segundo"
        );
        assert_eq!(duracao_relogio(3_725_500), "01:02:05.500");
    }
}
