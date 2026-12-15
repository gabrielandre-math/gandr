//! Módulo `brasil`: documentos (CPF, CNPJ, também o alfanumérico, CNH,
//! PIS, título de eleitor, RENAVAM, passaporte, processo judicial), CEP,
//! telefone e DDD, placas, boleto, e-mail, moeda e números por extenso,
//! estados e regiões, feriados nacionais e dias úteis.
//!
//! Os feriados móveis saem da Páscoa (algoritmo de Meeus/Jones/Butcher):
//! Carnaval 47 dias antes, Sexta-feira Santa 2 antes e Corpus Christi 60
//! depois (a biblioteca brazilian-utils, usada pela outra linguagem em TypeScript,
//! soma 70). As datas conversam com o módulo `tempo`: as funções aceitam uma
//! data dele ou um texto como "25/12/2026" e devolvem datas dele.

use crate::nativos::{como, valor, DataV};
use crate::{arg, int, real, texto, tipo_errado, v_texto};
use gandr_vm::{exibir_real, Chave, Dic, ErroExec, FnNativa, Resultado, Valor, Vm};
use std::cell::RefCell;
use std::rc::Rc;

fn erro(msg: impl Into<String>) -> ErroExec {
    ErroExec::novo("E3087", msg)
}

/// Erro de um documento mal digitado (formatar, ler a linha do boleto...).
fn erro_doc(msg: impl Into<String>) -> ErroExec {
    ErroExec::novo("E3087", msg).sugerindo(
        "confira se o valor veio inteiro; para só testar, use a função de validação (como brasil.cpfVálido), que devolve falso em vez de dar erro",
    )
}

fn digitos(t: &str) -> String {
    t.chars().filter(|c| c.is_ascii_digit()).collect()
}

fn d(c: u8) -> u32 {
    (c - b'0') as u32
}

fn todos_iguais(s: &str) -> bool {
    let b = s.as_bytes();
    b.iter().all(|x| *x == b[0])
}

fn sortear(vm: &mut Vm, n: u64) -> u64 {
    vm.proximo_aleatorio() % n
}

fn sortear_digitos(vm: &mut Vm, n: usize) -> String {
    (0..n)
        .map(|_| (b'0' + sortear(vm, 10) as u8) as char)
        .collect()
}

fn opcional_logico(a: &[Valor], i: usize, padrao: bool) -> Resultado<bool> {
    match arg(a, i) {
        None => Ok(padrao),
        Some(Valor::Logico(b)) => Ok(*b),
        Some(v) => Err(tipo_errado("esperava lógico", v)),
    }
}

fn dicionario(pares: Vec<(&str, Valor)>) -> Valor {
    let mut dic = Dic::default();
    for (k, v) in pares {
        let k = v_texto(k);
        dic.inserir(Chave::de(&k).unwrap(), k, v);
    }
    Valor::Dicionario(Rc::new(RefCell::new(dic)))
}

fn textos<'a>(v: impl IntoIterator<Item = &'a str>) -> Valor {
    Valor::vetor(v.into_iter().map(v_texto).collect())
}

// ----- CPF -------------------------------------------------------------------------

fn cpf_dv(base: &[u8]) -> u8 {
    let n = base.len() as u32 + 1;
    let s: u32 = base
        .iter()
        .enumerate()
        .map(|(i, c)| d(*c) * (n - i as u32))
        .sum();
    let r = s * 10 % 11;
    if r == 10 {
        b'0'
    } else {
        b'0' + r as u8
    }
}

fn cpf_valido(t: &str) -> bool {
    let c = digitos(t);
    let b = c.as_bytes();
    b.len() == 11 && !todos_iguais(&c) && cpf_dv(&b[..9]) == b[9] && cpf_dv(&b[..10]) == b[10]
}

fn formatar_cpf(t: &str) -> Resultado<String> {
    let c = digitos(t);
    if c.len() != 11 {
        return Err(erro_doc(format!(
            "o CPF precisa de 11 dígitos, mas {t:?} tem {}",
            c.len()
        )));
    }
    Ok(format!("{}.{}.{}-{}", &c[..3], &c[3..6], &c[6..9], &c[9..]))
}

fn gerar_cpf(vm: &mut Vm) -> String {
    loop {
        let mut b = sortear_digitos(vm, 9).into_bytes();
        let d1 = cpf_dv(&b);
        b.push(d1);
        let d2 = cpf_dv(&b);
        b.push(d2);
        let s = String::from_utf8(b).unwrap_or_default();
        if !todos_iguais(&s) {
            return s;
        }
    }
}

fn regiao_cpf(t: &str) -> Resultado<&'static str> {
    let c = digitos(t);
    if c.len() != 11 {
        return Err(erro_doc(format!(
            "o CPF precisa de 11 dígitos, mas {t:?} tem {}",
            c.len()
        )));
    }
    Ok(match c.as_bytes()[8] {
        b'0' => "RS",
        b'1' => "DF, GO, MS, MT, TO",
        b'2' => "AC, AM, AP, PA, RO, RR",
        b'3' => "CE, MA, PI",
        b'4' => "AL, PB, PE, RN",
        b'5' => "BA, SE",
        b'6' => "MG",
        b'7' => "ES, RJ",
        b'8' => "SP",
        _ => "PR, SC",
    })
}

// ----- CNPJ (numérico e alfanumérico) ----------------------------------------------

fn limpar_cnpj(t: &str) -> String {
    t.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

/// Dígito verificador do CNPJ: cada caractere vale o código ASCII menos 48
/// (0 a 9 para algarismos, 17 a 42 para A a Z), pesos 2 a 9 da direita.
fn cnpj_dv(base: &[u8]) -> u8 {
    let s: u32 = base
        .iter()
        .rev()
        .enumerate()
        .map(|(i, c)| (*c as u32 - 48) * (2 + (i as u32 % 8)))
        .sum();
    let r = s % 11;
    if r < 2 {
        b'0'
    } else {
        b'0' + (11 - r) as u8
    }
}

fn cnpj_valido(t: &str) -> bool {
    let c = limpar_cnpj(t);
    let b = c.as_bytes();
    b.len() == 14
        && b[12..].iter().all(u8::is_ascii_digit)
        && !todos_iguais(&c)
        && cnpj_dv(&b[..12]) == b[12]
        && cnpj_dv(&b[..13]) == b[13]
}

fn formatar_cnpj(t: &str) -> Resultado<String> {
    let c = limpar_cnpj(t);
    if c.len() != 14 {
        return Err(erro_doc(format!(
            "o CNPJ precisa de 14 caracteres, mas {t:?} tem {}",
            c.len()
        )));
    }
    Ok(format!(
        "{}.{}.{}/{}-{}",
        &c[..2],
        &c[2..5],
        &c[5..8],
        &c[8..12],
        &c[12..]
    ))
}

fn gerar_cnpj(vm: &mut Vm, alfanumerico: bool) -> String {
    const ALFA: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    loop {
        let mut b: Vec<u8> = if alfanumerico {
            (0..8)
                .map(|_| ALFA[sortear(vm, ALFA.len() as u64) as usize])
                .collect()
        } else {
            sortear_digitos(vm, 8).into_bytes()
        };
        if alfanumerico {
            b.extend((0..4).map(|_| ALFA[sortear(vm, ALFA.len() as u64) as usize]));
        } else {
            b.extend_from_slice(b"0001");
        }
        let d1 = cnpj_dv(&b);
        b.push(d1);
        let d2 = cnpj_dv(&b);
        b.push(d2);
        let s = String::from_utf8(b).unwrap_or_default();
        if !todos_iguais(&s) && (!alfanumerico || s.bytes().any(|c| c.is_ascii_uppercase())) {
            return s;
        }
    }
}

// ----- CNH, PIS, título, RENAVAM, processo -----------------------------------------

fn cnh_dvs(b: &[u8]) -> Option<(u8, u8)> {
    let s1: u32 = (0..9).map(|i| d(b[i]) * (9 - i as u32)).sum();
    let mut dv1 = s1 % 11;
    let mut desconto = 0i32;
    if dv1 >= 10 {
        dv1 = 0;
        desconto = 2;
    }
    let s2: u32 = (0..9).map(|i| d(b[i]) * (1 + i as u32)).sum();
    let x = (s2 % 11) as i32;
    let dv2 = if x >= 10 { 0 } else { x - desconto };
    if dv2 < 0 {
        return None;
    }
    Some((b'0' + dv1 as u8, b'0' + dv2 as u8))
}

fn cnh_valida(t: &str) -> bool {
    let c = digitos(t);
    let b = c.as_bytes();
    b.len() == 11 && !todos_iguais(&c) && cnh_dvs(b) == Some((b[9], b[10]))
}

fn pis_dv(b: &[u8]) -> u8 {
    const P: [u32; 10] = [3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let s: u32 = (0..10).map(|i| d(b[i]) * P[i]).sum();
    let r = 11 - s % 11;
    if r >= 10 {
        b'0'
    } else {
        b'0' + r as u8
    }
}

fn pis_valido(t: &str) -> bool {
    let c = digitos(t);
    let b = c.as_bytes();
    b.len() == 11 && !todos_iguais(&c) && pis_dv(b) == b[10]
}

const UF_TITULO: [&str; 28] = [
    "SP", "MG", "RJ", "RS", "BA", "PR", "CE", "PE", "SC", "GO", "MA", "PB", "PA", "ES", "PI", "RN",
    "AL", "MT", "MS", "DF", "SE", "AM", "RO", "AC", "AP", "RR", "TO", "ZZ",
];

fn titulo_dvs(b: &[u8]) -> (u8, u8) {
    let uf = d(b[8]) * 10 + d(b[9]);
    let regra = |r: u32| -> u8 {
        let v = if r == 10 {
            0
        } else if r == 0 && (uf == 1 || uf == 2) {
            1
        } else {
            r
        };
        b'0' + v as u8
    };
    let s1: u32 = (0..8).map(|i| d(b[i]) * (i as u32 + 2)).sum();
    let dv1 = regra(s1 % 11);
    let s2 = d(b[8]) * 7 + d(b[9]) * 8 + d(dv1) * 9;
    (dv1, regra(s2 % 11))
}

fn titulo_valido(t: &str) -> bool {
    let c = digitos(t);
    let b = c.as_bytes();
    if b.len() != 12 {
        return false;
    }
    let uf = d(b[8]) * 10 + d(b[9]);
    (1..=28).contains(&uf) && titulo_dvs(b) == (b[10], b[11])
}

fn renavam_dv(b: &[u8]) -> u8 {
    const P: [u32; 10] = [3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    let s: u32 = (0..10).map(|i| d(b[i]) * P[i]).sum();
    let r = s * 10 % 11;
    b'0' + if r == 10 { 0 } else { r as u8 }
}

fn renavam_valido(t: &str) -> bool {
    let c = digitos(t);
    if c.len() != 9 && c.len() != 11 {
        return false;
    }
    let c = format!("{c:0>11}");
    let b = c.as_bytes();
    !todos_iguais(&c) && renavam_dv(b) == b[10]
}

/// Resto da divisão por 97 de um número escrito em algarismos.
fn mod97(s: &str) -> u32 {
    s.bytes().fold(0, |r, c| (r * 10 + d(c)) % 97)
}

/// Os 20 dígitos do processo CNJ: NNNNNNN DD AAAA J TR OOOO.
fn processo_valido(t: &str) -> bool {
    let c = digitos(t);
    if c.len() != 20 {
        return false;
    }
    let (n, dv, resto) = (&c[..7], &c[7..9], &c[9..]);
    mod97(&format!("{n}{resto}{dv}")) == 1
}

fn processo_dv(n: &str, resto: &str) -> String {
    format!("{:02}", 98 - mod97(&format!("{n}{resto}00")))
}

// ----- CEP -------------------------------------------------------------------------

/// Faixas de CEP dos Correios: (sigla, início, fim), em milhares (5 dígitos).
const FAIXAS_CEP: [(&str, u32, u32); 31] = [
    ("SP", 1000, 19999),
    ("RJ", 20000, 28999),
    ("ES", 29000, 29999),
    ("MG", 30000, 39999),
    ("BA", 40000, 48999),
    ("SE", 49000, 49999),
    ("PE", 50000, 56999),
    ("AL", 57000, 57999),
    ("PB", 58000, 58999),
    ("RN", 59000, 59999),
    ("CE", 60000, 63999),
    ("PI", 64000, 64999),
    ("MA", 65000, 65999),
    ("PA", 66000, 68899),
    ("AP", 68900, 68999),
    ("AM", 69000, 69299),
    ("RR", 69300, 69399),
    ("AM", 69400, 69899),
    ("AC", 69900, 69999),
    ("DF", 70000, 72799),
    ("GO", 72800, 72999),
    ("DF", 73000, 73699),
    ("GO", 73700, 76799),
    ("RO", 76800, 76999),
    ("TO", 77000, 77999),
    ("MT", 78000, 78899),
    ("MS", 79000, 79999),
    ("PR", 80000, 87999),
    ("SC", 88000, 89999),
    ("RS", 90000, 99999),
    ("", 0, 0),
];

fn estado_do_cep(t: &str) -> Option<&'static str> {
    let c = digitos(t);
    if c.len() != 8 {
        return None;
    }
    let p: u32 = c[..5].parse().ok()?;
    FAIXAS_CEP
        .iter()
        .find(|(uf, a, b)| !uf.is_empty() && (*a..=*b).contains(&p))
        .map(|(uf, ..)| *uf)
}

fn formatar_cep(t: &str) -> Resultado<String> {
    let c = digitos(t);
    if c.len() != 8 {
        return Err(erro_doc(format!(
            "o CEP precisa de 8 dígitos, mas {t:?} tem {}",
            c.len()
        )));
    }
    Ok(format!("{}-{}", &c[..5], &c[5..]))
}

// ----- telefone --------------------------------------------------------------------

const DDDS: [(&str, &[u32]); 27] = [
    ("AC", &[68]),
    ("AL", &[82]),
    ("AM", &[92, 97]),
    ("AP", &[96]),
    ("BA", &[71, 73, 74, 75, 77]),
    ("CE", &[85, 88]),
    ("DF", &[61]),
    ("ES", &[27, 28]),
    ("GO", &[62, 64]),
    ("MA", &[98, 99]),
    ("MG", &[31, 32, 33, 34, 35, 37, 38]),
    ("MS", &[67]),
    ("MT", &[65, 66]),
    ("PA", &[91, 93, 94]),
    ("PB", &[83]),
    ("PE", &[81, 87]),
    ("PI", &[86, 89]),
    ("PR", &[41, 42, 43, 44, 45, 46]),
    ("RJ", &[21, 22, 24]),
    ("RN", &[84]),
    ("RO", &[69]),
    ("RR", &[95]),
    ("RS", &[51, 53, 54, 55]),
    ("SC", &[47, 48, 49]),
    ("SE", &[79]),
    ("SP", &[11, 12, 13, 14, 15, 16, 17, 18, 19]),
    ("TO", &[63]),
];

fn estado_do_ddd(ddd: u32) -> Option<&'static str> {
    DDDS.iter()
        .find(|(_, ds)| ds.contains(&ddd))
        .map(|(uf, _)| *uf)
}

fn limpar_telefone(t: &str) -> String {
    let c = digitos(t);
    if (c.len() == 12 || c.len() == 13) && c.starts_with("55") {
        c[2..].to_string()
    } else {
        c
    }
}

/// (é fixo, é celular) do número limpo.
fn tipo_telefone(t: &str) -> (bool, bool) {
    let c = limpar_telefone(t);
    let b = c.as_bytes();
    if b.len() < 10 {
        return (false, false);
    }
    let ddd = d(b[0]) * 10 + d(b[1]);
    if estado_do_ddd(ddd).is_none() {
        return (false, false);
    }
    (
        b.len() == 10 && (b'2'..=b'5').contains(&b[2]),
        b.len() == 11 && b[2] == b'9',
    )
}

fn formatar_telefone(t: &str) -> Resultado<String> {
    let c = limpar_telefone(t);
    match c.len() {
        10 => Ok(format!("({}) {}-{}", &c[..2], &c[2..6], &c[6..])),
        11 => Ok(format!("({}) {}-{}", &c[..2], &c[2..7], &c[7..])),
        n => Err(erro_doc(format!(
            "o telefone precisa de 10 ou 11 dígitos com o DDD, mas {t:?} tem {n}"
        ))),
    }
}

// ----- placa -----------------------------------------------------------------------

fn limpar_placa(t: &str) -> String {
    t.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn tipo_placa(t: &str) -> Option<&'static str> {
    let p = limpar_placa(t);
    let b = p.as_bytes();
    if b.len() != 7 || !b[..3].iter().all(u8::is_ascii_uppercase) || !b[3].is_ascii_digit() {
        return None;
    }
    if !b[5..].iter().all(u8::is_ascii_digit) {
        return None;
    }
    if b[4].is_ascii_digit() {
        Some("antiga")
    } else if b[4].is_ascii_uppercase() {
        Some("mercosul")
    } else {
        None
    }
}

fn formatar_placa(t: &str) -> Resultado<String> {
    let p = limpar_placa(t);
    match tipo_placa(&p) {
        Some("antiga") => Ok(format!("{}-{}", &p[..3], &p[3..])),
        Some(_) => Ok(p),
        None => Err(erro_doc(format!(
            "{t:?} não é uma placa (antiga ABC-1234 ou Mercosul ABC1D23)"
        ))),
    }
}

// ----- boleto ----------------------------------------------------------------------

fn mod10(s: &str) -> u8 {
    let soma: u32 = s
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, c)| {
            let p = d(c) * if i % 2 == 0 { 2 } else { 1 };
            p / 10 + p % 10
        })
        .sum();
    b'0' + ((10 - soma % 10) % 10) as u8
}

fn mod11_boleto(s: &str) -> u8 {
    let soma: u32 = s
        .bytes()
        .rev()
        .enumerate()
        .map(|(i, c)| d(c) * (2 + (i as u32 % 8)))
        .sum();
    let dv = 11 - soma % 11;
    b'0' + if dv == 0 || dv >= 10 { 1 } else { dv as u8 }
}

/// O código de barras (44 dígitos) de uma linha digitável (47 dígitos).
fn codigo_de_barras(l: &str) -> String {
    format!(
        "{}{}{}{}{}{}",
        &l[..4],
        &l[32..33],
        &l[33..47],
        &l[4..9],
        &l[10..20],
        &l[21..31]
    )
}

fn boleto_valido(t: &str) -> bool {
    let l = digitos(t);
    if l.len() != 47 {
        return false;
    }
    let b = l.as_bytes();
    if mod10(&l[..9]) != b[9] || mod10(&l[10..20]) != b[20] || mod10(&l[21..31]) != b[31] {
        return false;
    }
    let cb = codigo_de_barras(&l);
    mod11_boleto(&format!("{}{}", &cb[..4], &cb[5..])) == b[32]
}

/// Dias desde 1/1/1970 de 7/10/1997, a data base do fator de vencimento.
const BASE_FATOR: i64 = 10_141;
/// 22/2/2025, quando o fator recomeçou em 1000.
const RECOMECO_FATOR: i64 = 20_141;

fn vencimento_do_fator(fator: i64, hoje: i64) -> Option<i64> {
    if fator == 0 {
        return None;
    }
    let antigo = BASE_FATOR + fator;
    let novo = RECOMECO_FATOR + fator - 1000;
    // os dois ciclos dão o mesmo fator: vale a data mais perto de hoje
    if fator >= 1000 && (novo - hoje).abs() < (antigo - hoje).abs() {
        Some(novo)
    } else {
        Some(antigo)
    }
}

fn fator_da_data(dias: i64) -> Resultado<i64> {
    let f = if dias >= RECOMECO_FATOR {
        dias - RECOMECO_FATOR + 1000
    } else {
        dias - BASE_FATOR
    };
    if !(1..=9999).contains(&f) {
        return Err(erro(
            "o vencimento do boleto precisa ser depois de 7/10/1997",
        ));
    }
    Ok(f)
}

// ----- e-mail ----------------------------------------------------------------------

fn email_valido(t: &str) -> bool {
    let Some((nome, dominio)) = t.split_once('@') else {
        return false;
    };
    let nome_ok = !nome.is_empty()
        && nome.len() <= 64
        && !nome.starts_with('.')
        && !nome.ends_with('.')
        && !nome.contains("..")
        && nome
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._%+-".contains(c));
    let partes: Vec<&str> = dominio.split('.').collect();
    let dominio_ok = partes.len() >= 2
        && partes.iter().all(|p| {
            !p.is_empty()
                && !p.starts_with('-')
                && !p.ends_with('-')
                && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        })
        && partes
            .last()
            .is_some_and(|tld| tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic()));
    nome_ok && dominio_ok
}

// ----- moeda e números por extenso -------------------------------------------------

fn milhares(n: u64) -> String {
    let s = n.to_string();
    let mut r = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            r.push('.');
        }
        r.push(c);
    }
    r
}

fn moeda(x: f64) -> String {
    let centavos = (x.abs() * 100.0).round() as u64;
    let s = format!("R$ {},{:02}", milhares(centavos / 100), centavos % 100);
    if x < 0.0 && centavos > 0 {
        format!("-{s}")
    } else {
        s
    }
}

fn ler_moeda(t: &str) -> Option<f64> {
    let neg = t.contains('-');
    let limpo: String = t
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == ',' || *c == '.')
        .collect();
    let limpo = if limpo.contains(',') {
        limpo.replace('.', "").replace(',', ".")
    } else {
        // sem vírgula, pontos são de milhar ("1.234"), a não ser um só ponto com 1 ou 2 casas
        match limpo.rsplit_once('.') {
            Some((_, f)) if f.len() <= 2 && limpo.matches('.').count() == 1 => limpo,
            _ => limpo.replace('.', ""),
        }
    };
    let v: f64 = limpo.parse().ok()?;
    Some(if neg { -v } else { v })
}

const UNIDADES: [&str; 20] = [
    "zero",
    "um",
    "dois",
    "três",
    "quatro",
    "cinco",
    "seis",
    "sete",
    "oito",
    "nove",
    "dez",
    "onze",
    "doze",
    "treze",
    "quatorze",
    "quinze",
    "dezesseis",
    "dezessete",
    "dezoito",
    "dezenove",
];
const DEZENAS: [&str; 10] = [
    "",
    "",
    "vinte",
    "trinta",
    "quarenta",
    "cinquenta",
    "sessenta",
    "setenta",
    "oitenta",
    "noventa",
];
const CENTENAS: [&str; 10] = [
    "",
    "cento",
    "duzentos",
    "trezentos",
    "quatrocentos",
    "quinhentos",
    "seiscentos",
    "setecentos",
    "oitocentos",
    "novecentos",
];

fn feminino_palavra(p: &str) -> String {
    match p {
        "um" => "uma".into(),
        "dois" => "duas".into(),
        p if p.ends_with("entos") => format!("{}as", &p[..p.len() - 2]),
        p => p.into(),
    }
}

/// De 1 a 999 por extenso.
fn grupo(n: u64, feminino: bool) -> String {
    if n == 100 {
        return "cem".into();
    }
    let mut partes: Vec<String> = Vec::new();
    let (c, r) = (n / 100, n % 100);
    if c > 0 {
        partes.push(CENTENAS[c as usize].into());
    }
    if r > 0 {
        if r < 20 {
            partes.push(UNIDADES[r as usize].into());
        } else {
            partes.push(DEZENAS[(r / 10) as usize].into());
            if r % 10 > 0 {
                partes.push(UNIDADES[(r % 10) as usize].into());
            }
        }
    }
    let partes: Vec<String> = if feminino {
        partes.iter().map(|p| feminino_palavra(p)).collect()
    } else {
        partes
    };
    partes.join(" e ")
}

fn cardinal(n: u64, feminino: bool) -> String {
    if n == 0 {
        return "zero".into();
    }
    const ESCALAS: [(&str, &str); 6] = [
        ("", ""),
        ("mil", "mil"),
        ("milhão", "milhões"),
        ("bilhão", "bilhões"),
        ("trilhão", "trilhões"),
        ("quatrilhão", "quatrilhões"),
    ];
    let mut grupos = Vec::new();
    let mut m = n;
    while m > 0 {
        grupos.push(m % 1000);
        m /= 1000;
    }
    let mut pedacos: Vec<(String, u64)> = Vec::new();
    for (i, g) in grupos.iter().enumerate().rev() {
        if *g == 0 {
            continue;
        }
        let fem = feminino && i <= 1;
        let texto = match i {
            0 => grupo(*g, fem),
            1 if *g == 1 => "mil".to_string(),
            1 => format!("{} mil", grupo(*g, fem)),
            _ if i < ESCALAS.len() => {
                let (um, varios) = ESCALAS[i];
                format!("{} {}", grupo(*g, false), if *g == 1 { um } else { varios })
            }
            _ => {
                // quintilhões (o inteiro de 64 bits vai até 9 quintilhões)
                format!(
                    "{} {}",
                    grupo(*g, false),
                    if *g == 1 {
                        "quintilhão"
                    } else {
                        "quintilhões"
                    }
                )
            }
        };
        pedacos.push((texto, *g));
    }
    let mut s = String::new();
    let total = pedacos.len();
    for (i, (t, g)) in pedacos.iter().enumerate() {
        if i > 0 {
            // "e" antes do último grupo quando ele é menor que 100 ou centena redonda
            if i == total - 1 && (*g < 100 || g % 100 == 0) {
                s.push_str(" e ");
            } else {
                s.push(' ');
            }
        }
        s.push_str(t);
    }
    s
}

fn por_extenso(v: &Valor, feminino: bool) -> Resultado<String> {
    match v {
        Valor::Inteiro(n) => {
            let c = cardinal(n.unsigned_abs(), feminino);
            Ok(if *n < 0 { format!("menos {c}") } else { c })
        }
        Valor::Real(x) => {
            if !x.is_finite() {
                return Err(erro("número infinito não tem extenso"));
            }
            let t = exibir_real(x.abs());
            let (i, f) = t.split_once('.').unwrap_or((&t, ""));
            let inteiro: u64 = i
                .parse()
                .map_err(|_| erro(format!("{} é grande demais para escrever por extenso", t)))?;
            let mut s = cardinal(inteiro, feminino);
            if !f.is_empty() && f != "0" {
                // zeros à esquerda da parte decimal são lidos um a um: 3.05 é "três vírgula zero cinco"
                let zeros = f.len() - f.trim_start_matches('0').len();
                s.push_str(" vírgula");
                for _ in 0..zeros {
                    s.push_str(" zero");
                }
                let resto = f.trim_start_matches('0');
                if let Ok(r) = resto.parse::<u64>() {
                    s.push(' ');
                    s.push_str(&cardinal(r, false));
                }
            }
            Ok(if *x < 0.0 && inteiro + 1 > 0 && *x != 0.0 {
                format!("menos {s}")
            } else {
                s
            })
        }
        v => Err(tipo_errado("esperava um número", v)),
    }
}

fn moeda_por_extenso(x: f64) -> Resultado<String> {
    if !x.is_finite() || x.abs() >= 1e15 {
        return Err(erro("valor grande demais para escrever por extenso"));
    }
    let centavos_total = (x.abs() * 100.0).round() as u64;
    let (reais, centavos) = (centavos_total / 100, centavos_total % 100);
    let mut partes = Vec::new();
    if reais > 0 {
        let c = cardinal(reais, false);
        // "um milhão de reais", "dois bilhões de reais"
        let de = if reais % 1_000_000 == 0 { " de" } else { "" };
        partes.push(format!(
            "{c}{de} {}",
            if reais == 1 { "real" } else { "reais" }
        ));
    }
    if centavos > 0 {
        partes.push(format!(
            "{} {}",
            cardinal(centavos, false),
            if centavos == 1 { "centavo" } else { "centavos" }
        ));
    }
    let s = if partes.is_empty() {
        "zero reais".to_string()
    } else {
        partes.join(" e ")
    };
    Ok(if x < 0.0 && centavos_total > 0 {
        format!("menos {s}")
    } else {
        s
    })
}

fn ordinal(n: i64, feminino: bool) -> Resultado<String> {
    if !(1..=9999).contains(&n) {
        return Err(erro(format!(
            "o ordinal por extenso vai de 1 a 9999, mas recebeu {n}"
        )));
    }
    const U: [&str; 10] = [
        "", "primeiro", "segundo", "terceiro", "quarto", "quinto", "sexto", "sétimo", "oitavo",
        "nono",
    ];
    const D: [&str; 10] = [
        "",
        "décimo",
        "vigésimo",
        "trigésimo",
        "quadragésimo",
        "quinquagésimo",
        "sexagésimo",
        "septuagésimo",
        "octogésimo",
        "nonagésimo",
    ];
    const C: [&str; 10] = [
        "",
        "centésimo",
        "ducentésimo",
        "trecentésimo",
        "quadringentésimo",
        "quingentésimo",
        "sexcentésimo",
        "septingentésimo",
        "octingentésimo",
        "nongentésimo",
    ];
    let mut partes: Vec<String> = Vec::new();
    let m = n / 1000;
    if m == 1 {
        partes.push("milésimo".into());
    } else if m > 1 {
        // 2000º é "segundo milésimo", que tem feminino ("segunda milésima")
        partes.push(format!("{} milésimo", U[m as usize]));
    }
    for (valor, tabela) in [((n / 100) % 10, &C), ((n / 10) % 10, &D), (n % 10, &U)] {
        if valor > 0 {
            partes.push(tabela[valor as usize].into());
        }
    }
    let s = partes.join(" ");
    if !feminino {
        return Ok(s);
    }
    Ok(s.split(' ')
        .map(|p| match p.strip_suffix('o') {
            Some(r)
                if p.ends_with("imo")
                    || p.ends_with("eiro")
                    || p.ends_with("undo")
                    || p.ends_with("arto")
                    || p.ends_with("into")
                    || p.ends_with("exto")
                    || p.ends_with("avo")
                    || p.ends_with("ono") =>
            {
                format!("{r}a")
            }
            _ => p.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" "))
}

fn capitalizar(t: &str) -> String {
    const PARTICULAS: [&str; 6] = ["de", "da", "do", "das", "dos", "e"];
    t.split(' ')
        .enumerate()
        .map(|(i, p)| {
            let m = p.to_lowercase();
            if i > 0 && PARTICULAS.contains(&m.as_str()) {
                return m;
            }
            let mut cs = m.chars();
            match cs.next() {
                Some(c) => c.to_uppercase().chain(cs).collect(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// ----- estados ---------------------------------------------------------------------

/// (sigla, nome, capital, região, código IBGE), em ordem de sigla.
const ESTADOS: [(&str, &str, &str, &str, i64); 27] = [
    ("AC", "Acre", "Rio Branco", "Norte", 12),
    ("AL", "Alagoas", "Maceió", "Nordeste", 27),
    ("AM", "Amazonas", "Manaus", "Norte", 13),
    ("AP", "Amapá", "Macapá", "Norte", 16),
    ("BA", "Bahia", "Salvador", "Nordeste", 29),
    ("CE", "Ceará", "Fortaleza", "Nordeste", 23),
    ("DF", "Distrito Federal", "Brasília", "Centro-Oeste", 53),
    ("ES", "Espírito Santo", "Vitória", "Sudeste", 32),
    ("GO", "Goiás", "Goiânia", "Centro-Oeste", 52),
    ("MA", "Maranhão", "São Luís", "Nordeste", 21),
    ("MG", "Minas Gerais", "Belo Horizonte", "Sudeste", 31),
    (
        "MS",
        "Mato Grosso do Sul",
        "Campo Grande",
        "Centro-Oeste",
        50,
    ),
    ("MT", "Mato Grosso", "Cuiabá", "Centro-Oeste", 51),
    ("PA", "Pará", "Belém", "Norte", 15),
    ("PB", "Paraíba", "João Pessoa", "Nordeste", 25),
    ("PE", "Pernambuco", "Recife", "Nordeste", 26),
    ("PI", "Piauí", "Teresina", "Nordeste", 22),
    ("PR", "Paraná", "Curitiba", "Sul", 41),
    ("RJ", "Rio de Janeiro", "Rio de Janeiro", "Sudeste", 33),
    ("RN", "Rio Grande do Norte", "Natal", "Nordeste", 24),
    ("RO", "Rondônia", "Porto Velho", "Norte", 11),
    ("RR", "Roraima", "Boa Vista", "Norte", 14),
    ("RS", "Rio Grande do Sul", "Porto Alegre", "Sul", 43),
    ("SC", "Santa Catarina", "Florianópolis", "Sul", 42),
    ("SE", "Sergipe", "Aracaju", "Nordeste", 28),
    ("SP", "São Paulo", "São Paulo", "Sudeste", 35),
    ("TO", "Tocantins", "Palmas", "Norte", 17),
];

const REGIOES: [&str; 5] = ["Norte", "Nordeste", "Centro-Oeste", "Sudeste", "Sul"];

type Estado = (&'static str, &'static str, &'static str, &'static str, i64);

fn achar_estado(t: &str) -> Option<&'static Estado> {
    let alvo = gandr_diagnosticos::sem_acentos(t.trim()).to_lowercase();
    ESTADOS.iter().find(|e| {
        e.0.to_lowercase() == alvo || gandr_diagnosticos::sem_acentos(e.1).to_lowercase() == alvo
    })
}

fn estado_ou_erro(t: &str) -> Resultado<&'static Estado> {
    achar_estado(t).ok_or_else(|| {
        erro(format!("{t:?} não é a sigla nem o nome de um estado"))
            .sugerindo("use a sigla, como \"RJ\", ou o nome, como \"Rio de Janeiro\"")
    })
}

fn dic_estado(e: &Estado) -> Valor {
    dicionario(vec![
        ("sigla", v_texto(e.0)),
        ("nome", v_texto(e.1)),
        ("capital", v_texto(e.2)),
        ("região", v_texto(e.3)),
        ("código", Valor::Inteiro(e.4)),
    ])
}

// ----- datas, Páscoa e feriados ----------------------------------------------------

/// Fuso de Brasília, em minutos.
const FUSO_BRASILIA: i32 = -180;

fn dias_de_data(a: i64, m: i64, dia: i64) -> i64 {
    let a = if m <= 2 { a - 1 } else { a };
    let era = a.div_euclid(400);
    let yoe = a - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn data_de_dias(dias: i64) -> (i64, i64, i64) {
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, dd)
}

/// Uma data do módulo `tempo`, à meia-noite de Brasília.
fn data_valor(dias: i64) -> Valor {
    valor(DataV {
        ms: dias * 86_400_000 - FUSO_BRASILIA as i64 * 60_000,
        fuso_min: FUSO_BRASILIA,
    })
}

fn dias_no_mes(a: i64, m: i64) -> i64 {
    match m {
        2 if (a % 4 == 0 && a % 100 != 0) || a % 400 == 0 => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn ler_texto_data(t: &str) -> Option<i64> {
    let t = t.trim();
    let partes: Vec<&str> = t.split(['/', '-']).collect();
    if partes.len() != 3 {
        return None;
    }
    let n: Vec<i64> = partes
        .iter()
        .map(|p| p.trim().parse().ok())
        .collect::<Option<_>>()?;
    let (a, m, dd) = if partes[0].len() == 4 {
        (n[0], n[1], n[2])
    } else {
        (n[2], n[1], n[0])
    };
    if !(1..=12).contains(&m) || dd < 1 || dd > dias_no_mes(a, m) {
        return None;
    }
    Some(dias_de_data(a, m, dd))
}

/// Dias desde 1/1/1970 da data (do módulo tempo, no fuso dela, ou texto).
fn dias_arg(a: &[Valor], i: usize) -> Resultado<i64> {
    match arg(a, i) {
        Some(Valor::Texto(t)) => ler_texto_data(t).ok_or_else(|| {
            erro(format!("não consegui ler a data {:?}", &**t))
                .sugerindo("escreva como \"25/12/2026\" ou \"2026-12-25\", ou use tempo.criarData")
        }),
        Some(v) => match como::<DataV>(v) {
            Some(dt) => Ok((dt.ms + dt.fuso_min as i64 * 60_000).div_euclid(86_400_000)),
            None => Err(tipo_errado(
                "esperava uma data (do módulo tempo) ou um texto como \"25/12/2026\"",
                v,
            )),
        },
        None => Err(ErroExec::new_tipo("faltou a data")),
    }
}

fn pascoa(ano: i64) -> i64 {
    let a = ano % 19;
    let b = ano / 100;
    let c = ano % 100;
    let dd = b / 4;
    let e = b % 4;
    let f = (b + 8) / 25;
    let g = (b - f + 1) / 3;
    let h = (19 * a + b - dd - g + 15) % 30;
    let i = c / 4;
    let k = c % 4;
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let mes = (h + l - 7 * m + 114) / 31;
    let dia = (h + l - 7 * m + 114) % 31 + 1;
    dias_de_data(ano, mes, dia)
}

fn ano_valido(ano: i64) -> Resultado<()> {
    if !(1583..=9999).contains(&ano) {
        return Err(erro(format!(
            "o calendário gregoriano dos feriados vale de 1583 a 9999, mas o ano é {ano}"
        )));
    }
    Ok(())
}

/// Os feriados do ano: (dias, nome, facultativo), em ordem.
fn feriados(ano: i64) -> Vec<(i64, &'static str, bool)> {
    let p = pascoa(ano);
    let mut v = vec![
        (dias_de_data(ano, 1, 1), "Confraternização Universal", false),
        (p - 48, "Carnaval", true),
        (p - 47, "Carnaval", true),
        (p - 2, "Sexta-feira Santa", false),
        (p, "Páscoa", false),
        (dias_de_data(ano, 4, 21), "Tiradentes", false),
        (dias_de_data(ano, 5, 1), "Dia do Trabalho", false),
        (p + 60, "Corpus Christi", true),
        (dias_de_data(ano, 9, 7), "Independência do Brasil", false),
        (dias_de_data(ano, 11, 2), "Finados", false),
        (dias_de_data(ano, 11, 15), "Proclamação da República", false),
        (dias_de_data(ano, 12, 25), "Natal", false),
    ];
    if ano >= 1980 {
        v.push((dias_de_data(ano, 10, 12), "Nossa Senhora Aparecida", false));
    }
    if ano >= 2024 {
        v.push((
            dias_de_data(ano, 11, 20),
            "Dia Nacional de Zumbi e da Consciência Negra",
            false,
        ));
    }
    v.sort_by_key(|f| f.0);
    v
}

fn feriado_em(dias: i64) -> Option<&'static str> {
    let (ano, ..) = data_de_dias(dias);
    if !(1583..=9999).contains(&ano) {
        return None;
    }
    feriados(ano).into_iter().find(|f| f.0 == dias).map(|f| f.1)
}

fn dia_util(dias: i64) -> bool {
    let semana = (dias + 4).rem_euclid(7); // 0 = domingo
    semana != 0 && semana != 6 && feriado_em(dias).is_none()
}

fn dias_uteis_entre(a: i64, b: i64) -> Resultado<i64> {
    if (b - a).abs() > 3_660_000 {
        return Err(erro(
            "o intervalo entre as datas é grande demais (mais de 10 mil anos)",
        ));
    }
    let (ini, fim, sinal) = if a <= b { (a, b, 1) } else { (b, a, -1) };
    Ok(sinal * (ini..=fim).filter(|x| dia_util(*x)).count() as i64)
}

fn somar_dias_uteis(mut dias: i64, n: i64) -> Resultado<i64> {
    if n.abs() > 2_600_000 {
        return Err(erro("quantidade de dias úteis grande demais"));
    }
    let passo = n.signum();
    let mut falta = n.abs();
    while falta > 0 {
        dias += passo;
        if dia_util(dias) {
            falta -= 1;
        }
    }
    Ok(dias)
}

fn hoje(vm: &Vm) -> i64 {
    ((vm.ambiente.agora_segundos() * 1000.0) as i64 + FUSO_BRASILIA as i64 * 60_000)
        .div_euclid(86_400_000)
}

// ----- consultas na rede -----------------------------------------------------------

fn consultar_cep(vm: &mut Vm, cep: &str) -> Resultado<Valor> {
    let c = digitos(cep);
    if c.len() != 8 {
        return Err(erro_doc(format!(
            "o CEP precisa de 8 dígitos, mas {cep:?} tem {}",
            c.len()
        )));
    }
    let url = format!("https://viacep.com.br/ws/{c}/json/");
    let (estado, corpo) = crate::rede::obter_texto(vm, &url)?;
    if estado == 400 {
        return Ok(Valor::Nulo);
    }
    if estado != 200 {
        return Err(erro(format!("o ViaCEP respondeu com o estado {estado}")));
    }
    let v = crate::formatos::para_valor(crate::formatos::ler_json(&corpo)?);
    if let Valor::Dicionario(dic) = &v {
        let k = v_texto("erro");
        if dic.borrow().obter(&Chave::de(&k).unwrap()).is_some() {
            return Ok(Valor::Nulo);
        }
    }
    Ok(v)
}

fn municipios(vm: &mut Vm, uf: &str) -> Resultado<Valor> {
    let e = estado_ou_erro(uf)?;
    let url = format!(
        "https://servicodados.ibge.gov.br/api/v1/localidades/estados/{}/municipios",
        e.0
    );
    let (estado, corpo) = crate::rede::obter_texto(vm, &url)?;
    if estado != 200 {
        return Err(erro(format!(
            "o serviço do IBGE respondeu com o estado {estado}"
        )));
    }
    let mut nomes = Vec::new();
    if let Valor::Vetor(v) = crate::formatos::para_valor(crate::formatos::ler_json(&corpo)?) {
        let k = v_texto("nome");
        let ch = Chave::de(&k).unwrap();
        for m in v.borrow().iter() {
            if let Valor::Dicionario(dic) = m {
                if let Some(n) = dic.borrow().obter(&ch) {
                    nomes.push(n.clone());
                }
            }
        }
    }
    Ok(Valor::vetor(nomes))
}

fn feminino(a: &[Valor], i: usize) -> Resultado<bool> {
    match arg(a, i) {
        None => Ok(false),
        Some(_) => {
            let g = texto(a, i)?.to_lowercase();
            match g.as_str() {
                "f" | "feminino" => Ok(true),
                "m" | "masculino" => Ok(false),
                _ => Err(erro(format!("gênero desconhecido: {g:?}"))
                    .sugerindo("use \"m\" (masculino, o padrão) ou \"f\" (feminino)")),
            }
        }
    }
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "brasil.cpfVálido" => |_, a| Ok(Valor::Logico(cpf_valido(&texto(a, 0)?))),
        "brasil.formatarCpf" => |_, a| formatar_cpf(&texto(a, 0)?).map(v_texto),
        "brasil.limparCpf" => |_, a| Ok(v_texto(digitos(&texto(a, 0)?))),
        "brasil.gerarCpf" => |vm, a| {
            let c = gerar_cpf(vm);
            if opcional_logico(a, 0, false)? {
                formatar_cpf(&c).map(v_texto)
            } else {
                Ok(v_texto(c))
            }
        },
        "brasil.cpfRegião" => |_, a| regiao_cpf(&texto(a, 0)?).map(v_texto),
        "brasil.cnpjVálido" => |_, a| Ok(Valor::Logico(cnpj_valido(&texto(a, 0)?))),
        "brasil.formatarCnpj" => |_, a| formatar_cnpj(&texto(a, 0)?).map(v_texto),
        "brasil.limparCnpj" => |_, a| Ok(v_texto(limpar_cnpj(&texto(a, 0)?))),
        "brasil.gerarCnpj" => |vm, a| {
            let c = gerar_cnpj(vm, opcional_logico(a, 1, false)?);
            if opcional_logico(a, 0, false)? {
                formatar_cnpj(&c).map(v_texto)
            } else {
                Ok(v_texto(c))
            }
        },
        "brasil.cnhVálida" => |_, a| Ok(Valor::Logico(cnh_valida(&texto(a, 0)?))),
        "brasil.gerarCnh" => |vm, _| loop {
            let mut b = sortear_digitos(vm, 9).into_bytes();
            if let Some((d1, d2)) = cnh_dvs(&b) {
                b.push(d1);
                b.push(d2);
                let s = String::from_utf8(b).unwrap_or_default();
                if !todos_iguais(&s) {
                    return Ok(v_texto(s));
                }
            }
        },
        "brasil.pisVálido" => |_, a| Ok(Valor::Logico(pis_valido(&texto(a, 0)?))),
        "brasil.formatarPis" => |_, a| {
            let t = texto(a, 0)?;
            let c = digitos(&t);
            if c.len() != 11 {
                return Err(erro_doc(format!(
                    "o PIS precisa de 11 dígitos, mas {:?} tem {}",
                    &*t,
                    c.len()
                )));
            }
            Ok(v_texto(format!(
                "{}.{}.{}-{}",
                &c[..3],
                &c[3..8],
                &c[8..10],
                &c[10..]
            )))
        },
        "brasil.gerarPis" => |vm, a| loop {
            let mut b = sortear_digitos(vm, 10).into_bytes();
            let dv = pis_dv(&b);
            b.push(dv);
            let c = String::from_utf8(b).unwrap_or_default();
            if todos_iguais(&c) {
                continue;
            }
            return Ok(v_texto(if opcional_logico(a, 0, false)? {
                format!("{}.{}.{}-{}", &c[..3], &c[3..8], &c[8..10], &c[10..])
            } else {
                c
            }));
        },
        "brasil.tituloVálido" => |_, a| Ok(Valor::Logico(titulo_valido(&texto(a, 0)?))),
        "brasil.formatarTítulo" => |_, a| {
            let t = texto(a, 0)?;
            let c = digitos(&t);
            if c.len() != 12 {
                return Err(erro_doc(format!(
                    "o título de eleitor precisa de 12 dígitos, mas {:?} tem {}",
                    &*t,
                    c.len()
                )));
            }
            Ok(v_texto(format!("{} {} {}", &c[..4], &c[4..8], &c[8..])))
        },
        "brasil.gerarTítulo" => |vm, a| {
            let uf = match arg(a, 0) {
                None => sortear(vm, 27) + 1,
                Some(_) => {
                    let t = texto(a, 0)?.to_uppercase();
                    let i = UF_TITULO
                        .iter()
                        .position(|u| *u == t.as_str())
                        .ok_or_else(|| {
                            erro(format!(
                                "{t:?} não é a sigla de um estado (ou ZZ, exterior)"
                            ))
                        })?;
                    i as u64 + 1
                }
            };
            let mut b = sortear_digitos(vm, 8).into_bytes();
            b.extend_from_slice(format!("{uf:02}").as_bytes());
            let (d1, d2) = titulo_dvs(&b);
            b.push(d1);
            b.push(d2);
            Ok(v_texto(String::from_utf8(b).unwrap_or_default()))
        },
        "brasil.renavamVálido" => |_, a| Ok(Valor::Logico(renavam_valido(&texto(a, 0)?))),
        "brasil.gerarRenavam" => |vm, _| loop {
            let mut b = sortear_digitos(vm, 10).into_bytes();
            let dv = renavam_dv(&b);
            b.push(dv);
            let s = String::from_utf8(b).unwrap_or_default();
            if !todos_iguais(&s) {
                return Ok(v_texto(s));
            }
        },
        "brasil.passaporteVálido" => |_, a| {
            let t: String = texto(a, 0)?
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect::<String>()
                .to_uppercase();
            let b = t.as_bytes();
            Ok(Valor::Logico(
                b.len() == 8
                    && b[..2].iter().all(u8::is_ascii_uppercase)
                    && b[2..].iter().all(u8::is_ascii_digit),
            ))
        },
        "brasil.processoVálido" => |_, a| Ok(Valor::Logico(processo_valido(&texto(a, 0)?))),
        "brasil.formatarProcesso" => |_, a| {
            let t = texto(a, 0)?;
            let c = digitos(&t);
            if c.len() != 20 {
                return Err(erro_doc(format!(
                    "o número de processo CNJ precisa de 20 dígitos, mas {:?} tem {}",
                    &*t,
                    c.len()
                )));
            }
            Ok(v_texto(format!(
                "{}-{}.{}.{}.{}.{}",
                &c[..7],
                &c[7..9],
                &c[9..13],
                &c[13..14],
                &c[14..16],
                &c[16..]
            )))
        },
        "brasil.gerarProcesso" => |vm, a| {
            let op = |i: usize, padrao: i64| {
                arg(a, i)
                    .map(|_| int(a, i))
                    .transpose()
                    .map(|x| x.unwrap_or(padrao))
            };
            let ano = op(0, 2026)?;
            let j = op(1, 8)?;
            let tr = op(2, 19)?;
            let o = op(3, 1)?;
            if !(0..=9999).contains(&ano)
                || !(1..=9).contains(&j)
                || !(0..=99).contains(&tr)
                || !(0..=9999).contains(&o)
            {
                return Err(erro("ano (até 4 dígitos), justiça (1 a 9), tribunal (até 2 dígitos) e origem (até 4 dígitos) fora da faixa"));
            }
            let n = sortear_digitos(vm, 7);
            let resto = format!("{ano:04}{j}{tr:02}{o:04}");
            let dv = processo_dv(&n, &resto);
            Ok(v_texto(format!(
                "{n}-{dv}.{}.{}.{}.{}",
                &resto[..4],
                &resto[4..5],
                &resto[5..7],
                &resto[7..]
            )))
        },
        "brasil.cepVálido" => |_, a| Ok(Valor::Logico(estado_do_cep(&texto(a, 0)?).is_some())),
        "brasil.formatarCep" => |_, a| formatar_cep(&texto(a, 0)?).map(v_texto),
        "brasil.limparCep" => |_, a| Ok(v_texto(digitos(&texto(a, 0)?))),
        "brasil.gerarCep" => |vm, a| {
            let faixas: Vec<(u32, u32)> = match arg(a, 0) {
                None => FAIXAS_CEP
                    .iter()
                    .filter(|f| !f.0.is_empty())
                    .map(|f| (f.1, f.2))
                    .collect(),
                Some(_) => {
                    let e = estado_ou_erro(&texto(a, 0)?)?;
                    FAIXAS_CEP
                        .iter()
                        .filter(|f| f.0 == e.0)
                        .map(|f| (f.1, f.2))
                        .collect()
                }
            };
            let (ini, fim) = faixas[sortear(vm, faixas.len() as u64) as usize];
            let p = ini as u64 + sortear(vm, (fim - ini + 1) as u64);
            let s = sortear(vm, 1000);
            Ok(v_texto(format!("{p:05}-{s:03}")))
        },
        "brasil.estadoDoCep" => |_, a| {
            Ok(estado_do_cep(&texto(a, 0)?)
                .map(v_texto)
                .unwrap_or(Valor::Nulo))
        },
        "brasil.faixasDeCep" => |_, a| {
            let e = estado_ou_erro(&texto(a, 0)?)?;
            Ok(Valor::vetor(
                FAIXAS_CEP
                    .iter()
                    .filter(|f| f.0 == e.0)
                    .map(|f| v_texto(format!("{:05}-000 a {:05}-999", f.1, f.2)))
                    .collect(),
            ))
        },
        "brasil.consultarCep" => |vm, a| {
            let c = texto(a, 0)?;
            consultar_cep(vm, &c)
        },
        "brasil.telefoneVálido" => |_, a| {
            let (f, c) = tipo_telefone(&texto(a, 0)?);
            Ok(Valor::Logico(f || c))
        },
        "brasil.celularVálido" => |_, a| Ok(Valor::Logico(tipo_telefone(&texto(a, 0)?).1)),
        "brasil.fixoVálido" => |_, a| Ok(Valor::Logico(tipo_telefone(&texto(a, 0)?).0)),
        "brasil.formatarTelefone" => |_, a| formatar_telefone(&texto(a, 0)?).map(v_texto),
        "brasil.limparTelefone" => |_, a| Ok(v_texto(limpar_telefone(&texto(a, 0)?))),
        "brasil.gerarTelefone" => |vm, a| {
            let celular = opcional_logico(a, 0, false)?;
            let ddds: Vec<u32> = match arg(a, 1) {
                None => DDDS.iter().flat_map(|(_, d)| d.iter().copied()).collect(),
                Some(_) => {
                    let e = estado_ou_erro(&texto(a, 1)?)?;
                    DDDS.iter()
                        .find(|(uf, _)| *uf == e.0)
                        .map(|(_, d)| d.to_vec())
                        .unwrap_or_default()
                }
            };
            let ddd = ddds[sortear(vm, ddds.len() as u64) as usize];
            let numero = if celular {
                format!("9{}", sortear_digitos(vm, 8))
            } else {
                format!("{}{}", 2 + sortear(vm, 4), sortear_digitos(vm, 7))
            };
            formatar_telefone(&format!("{ddd}{numero}")).map(v_texto)
        },
        "brasil.dddVálido" => |_, a| {
            let n = int(a, 0)?;
            Ok(Valor::Logico(
                (0..100).contains(&n) && estado_do_ddd(n as u32).is_some(),
            ))
        },
        "brasil.estadoDoDdd" => |_, a| {
            let n = int(a, 0)?;
            Ok(if (0..100).contains(&n) {
                estado_do_ddd(n as u32).map(v_texto).unwrap_or(Valor::Nulo)
            } else {
                Valor::Nulo
            })
        },
        "brasil.ddds" => |_, a| {
            let e = estado_ou_erro(&texto(a, 0)?)?;
            Ok(Valor::vetor(
                DDDS.iter()
                    .find(|(uf, _)| *uf == e.0)
                    .map(|(_, d)| d.iter().map(|x| Valor::Inteiro(*x as i64)).collect())
                    .unwrap_or_default(),
            ))
        },
        "brasil.placaVálida" => |_, a| Ok(Valor::Logico(tipo_placa(&texto(a, 0)?).is_some())),
        "brasil.tipoDaPlaca" => |_, a| {
            Ok(tipo_placa(&texto(a, 0)?)
                .map(v_texto)
                .unwrap_or(Valor::Nulo))
        },
        "brasil.formatarPlaca" => |_, a| formatar_placa(&texto(a, 0)?).map(v_texto),
        "brasil.placaParaMercosul" => |_, a| {
            let t = texto(a, 0)?;
            let mut p = limpar_placa(&t).into_bytes();
            match tipo_placa(&t) {
                Some("antiga") => {
                    p[4] = b'A' + (p[4] - b'0');
                    Ok(v_texto(String::from_utf8(p).unwrap_or_default()))
                }
                Some(_) => Ok(v_texto(String::from_utf8(p).unwrap_or_default())),
                None => formatar_placa(&t).map(v_texto),
            }
        },
        "brasil.gerarPlaca" => |vm, a| {
            let letras: String = (0..3)
                .map(|_| (b'A' + sortear(vm, 26) as u8) as char)
                .collect();
            let n = sortear_digitos(vm, 4);
            Ok(v_texto(if opcional_logico(a, 0, false)? {
                let l = (b'A' + sortear(vm, 26) as u8) as char;
                format!("{letras}{}{l}{}", &n[..1], &n[2..])
            } else {
                format!("{letras}-{n}")
            }))
        },
        "brasil.boletoVálido" => |_, a| Ok(Valor::Logico(boleto_valido(&texto(a, 0)?))),
        "brasil.formatarBoleto" => |_, a| {
            let t = texto(a, 0)?;
            let l = digitos(&t);
            if l.len() != 47 {
                return Err(erro_doc(format!(
                    "a linha digitável do boleto precisa de 47 dígitos, mas {:?} tem {}",
                    &*t,
                    l.len()
                )));
            }
            Ok(v_texto(format!(
                "{}.{} {}.{} {}.{} {} {}",
                &l[..5],
                &l[5..10],
                &l[10..15],
                &l[15..21],
                &l[21..26],
                &l[26..32],
                &l[32..33],
                &l[33..]
            )))
        },
        "brasil.infoBoleto" => |vm, a| {
            let t = texto(a, 0)?;
            if !boleto_valido(&t) {
                return Err(erro_doc(format!(
                    "{:?} não é uma linha digitável de boleto válida",
                    &*t
                )));
            }
            let l = digitos(&t);
            let fator: i64 = l[33..37].parse().unwrap_or(0);
            let centavos: i64 = l[37..47].parse().unwrap_or(0);
            let venc = vencimento_do_fator(fator, hoje(vm))
                .map(data_valor)
                .unwrap_or(Valor::Nulo);
            Ok(dicionario(vec![
                ("banco", v_texto(&l[..3])),
                (
                    "moeda",
                    v_texto(if &l[3..4] == "9" { "real" } else { "outra" }),
                ),
                ("valor", Valor::Real(centavos as f64 / 100.0)),
                ("vencimento", venc),
                ("códigoDeBarras", v_texto(codigo_de_barras(&l))),
            ]))
        },
        "brasil.gerarBoleto" => |vm, a| {
            let centavos = match arg(a, 0) {
                None => 0,
                Some(_) => {
                    let v = real(a, 0)?;
                    if !(0.0..1e8).contains(&v) {
                        return Err(erro("o valor do boleto vai de 0 a 99.999.999,99"));
                    }
                    (v * 100.0).round() as i64
                }
            };
            let banco = arg(a, 1).map(|_| int(a, 1)).transpose()?.unwrap_or(1);
            if !(0..=999).contains(&banco) {
                return Err(erro("o código do banco tem até 3 dígitos"));
            }
            let fator = match arg(a, 2) {
                None => 0,
                Some(_) => fator_da_data(dias_arg(a, 2)?)?,
            };
            let livre = sortear_digitos(vm, 25);
            let sem_dv = format!("{banco:03}9{fator:04}{centavos:010}{livre}");
            let dv = mod11_boleto(&sem_dv) as char;
            let c1 = format!("{banco:03}9{}", &livre[..5]);
            let c2 = livre[5..15].to_string();
            let c3 = livre[15..].to_string();
            Ok(v_texto(format!(
                "{c1}{}{c2}{}{c3}{}{dv}{fator:04}{centavos:010}",
                mod10(&c1) as char,
                mod10(&c2) as char,
                mod10(&c3) as char
            )))
        },
        "brasil.emailVálido" => |_, a| Ok(Valor::Logico(email_valido(texto(a, 0)?.trim()))),
        "brasil.moeda" => |_, a| Ok(v_texto(moeda(real(a, 0)?))),
        "brasil.lerMoeda" => |_, a| {
            let t = texto(a, 0)?;
            ler_moeda(&t).map(Valor::Real).ok_or_else(|| {
                erro(format!("não consegui ler o valor em reais {:?}", &*t))
                    .sugerindo("escreva como \"R$ 1.234,56\" ou \"1234,56\"")
            })
        },
        "brasil.porExtenso" => |_, a| {
            let v = a.first().cloned().unwrap_or(Valor::Nulo);
            por_extenso(&v, feminino(a, 1)?).map(v_texto)
        },
        "brasil.moedaPorExtenso" => |_, a| moeda_por_extenso(real(a, 0)?).map(v_texto),
        "brasil.ordinal" => |_, a| ordinal(int(a, 0)?, feminino(a, 1)?).map(v_texto),
        "brasil.capitalizar" => |_, a| Ok(v_texto(capitalizar(&texto(a, 0)?))),
        "brasil.estados" => |_, _| Ok(Valor::vetor(ESTADOS.iter().map(dic_estado).collect())),
        "brasil.estado" => |_, a| {
            Ok(achar_estado(&texto(a, 0)?)
                .map(dic_estado)
                .unwrap_or(Valor::Nulo))
        },
        "brasil.siglas" => |_, _| Ok(textos(ESTADOS.iter().map(|e| e.0))),
        "brasil.regiões" => |_, _| Ok(textos(REGIOES)),
        "brasil.estadosDaRegião" => |_, a| {
            let r = texto(a, 0)?;
            let alvo = gandr_diagnosticos::sem_acentos(&r.to_lowercase()).replace(' ', "-");
            let regiao = REGIOES
                .iter()
                .find(|x| gandr_diagnosticos::sem_acentos(&x.to_lowercase()) == alvo)
                .ok_or_else(|| {
                    erro(format!("{:?} não é uma região do Brasil", &*r))
                        .sugerindo("as regiões são Norte, Nordeste, Centro-Oeste, Sudeste e Sul")
                })?;
            Ok(textos(
                ESTADOS.iter().filter(|e| e.3 == *regiao).map(|e| e.0),
            ))
        },
        "brasil.capital" => |_, a| Ok(v_texto(estado_ou_erro(&texto(a, 0)?)?.2)),
        "brasil.municípios" => |vm, a| {
            let uf = texto(a, 0)?;
            municipios(vm, &uf)
        },
        "brasil.páscoa" => |_, a| {
            let ano = int(a, 0)?;
            ano_valido(ano)?;
            Ok(data_valor(pascoa(ano)))
        },
        "brasil.feriados" => |_, a| {
            let ano = int(a, 0)?;
            ano_valido(ano)?;
            let facultativos = opcional_logico(a, 1, true)?;
            Ok(Valor::vetor(
                feriados(ano)
                    .into_iter()
                    .filter(|f| facultativos || !f.2)
                    .map(|(dias, nome, fac)| {
                        dicionario(vec![
                            ("data", data_valor(dias)),
                            ("nome", v_texto(nome)),
                            ("tipo", v_texto(if fac { "facultativo" } else { "feriado" })),
                        ])
                    })
                    .collect(),
            ))
        },
        "brasil.éFeriado" => |_, a| Ok(Valor::Logico(feriado_em(dias_arg(a, 0)?).is_some())),
        "brasil.nomeDoFeriado" => |_, a| {
            Ok(feriado_em(dias_arg(a, 0)?)
                .map(v_texto)
                .unwrap_or(Valor::Nulo))
        },
        "brasil.éDiaÚtil" => |_, a| Ok(Valor::Logico(dia_util(dias_arg(a, 0)?))),
        "brasil.diasÚteis" => {
            |_, a| dias_uteis_entre(dias_arg(a, 0)?, dias_arg(a, 1)?).map(Valor::Inteiro)
        }
        "brasil.somarDiasÚteis" => {
            |_, a| somar_dias_uteis(dias_arg(a, 0)?, int(a, 1)?).map(data_valor)
        }
        "brasil.próximoDiaÚtil" => |_, a| {
            let mut dias = dias_arg(a, 0)?;
            while !dia_util(dias) {
                dias += 1;
            }
            Ok(data_valor(dias))
        },
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pascoa_e_corpus_christi() {
        // Páscoa em 5/4/2026; Corpus Christi 60 dias depois, em 4/6/2026
        assert_eq!(data_de_dias(pascoa(2026)), (2026, 4, 5));
        assert_eq!(data_de_dias(pascoa(2026) + 60), (2026, 6, 4));
        assert_eq!(data_de_dias(pascoa(2024)), (2024, 3, 31));
        assert_eq!(data_de_dias(pascoa(2025)), (2025, 4, 20));
        assert_eq!(data_de_dias(pascoa(2000)), (2000, 4, 23));
        assert_eq!(data_de_dias(pascoa(2026) - 47), (2026, 2, 17));
    }

    #[test]
    fn documentos_conhecidos() {
        assert!(cpf_valido("529.982.247-25"));
        assert!(!cpf_valido("529.982.247-24"));
        assert!(!cpf_valido("111.111.111-11"));
        assert!(cnpj_valido("11.222.333/0001-81"));
        assert!(!cnpj_valido("11.222.333/0001-80"));
        // exemplo da Receita para o CNPJ alfanumérico
        assert!(cnpj_valido("12.ABC.345/01DE-35"));
        assert!(cnh_valida("07222993730"));
        assert!(titulo_valido("3474 3341 0230"));
        assert!(renavam_valido("49232469221"));
        assert!(processo_valido("9745577-85.2026.8.19.0001"));
        assert!(!processo_valido("9745577-86.2026.8.19.0001"));
        assert_eq!(fator_da_data(dias_de_data(2025, 2, 22)).unwrap(), 1000);
        assert_eq!(fator_da_data(dias_de_data(2025, 2, 21)).unwrap(), 9999);
    }

    #[test]
    fn numeros_por_extenso() {
        assert_eq!(cardinal(1234, false), "mil duzentos e trinta e quatro");
        assert_eq!(cardinal(2001, false), "dois mil e um");
        assert_eq!(cardinal(1100, false), "mil e cem");
        assert_eq!(cardinal(100, false), "cem");
        assert_eq!(cardinal(101, false), "cento e um");
        assert_eq!(cardinal(1_000_000, false), "um milhão");
        assert_eq!(cardinal(2_200_000, false), "dois milhões e duzentos mil");
        assert_eq!(cardinal(222, true), "duzentas e vinte e duas");
        assert_eq!(
            moeda_por_extenso(1234.5).unwrap(),
            "mil duzentos e trinta e quatro reais e cinquenta centavos"
        );
        assert_eq!(
            moeda_por_extenso(1_000_000.0).unwrap(),
            "um milhão de reais"
        );
        assert_eq!(moeda_por_extenso(0.01).unwrap(), "um centavo");
        assert_eq!(ordinal(23, false).unwrap(), "vigésimo terceiro");
        assert_eq!(ordinal(23, true).unwrap(), "vigésima terceira");
        assert_eq!(
            ordinal(2025, true).unwrap(),
            "segunda milésima vigésima quinta"
        );
    }
}
