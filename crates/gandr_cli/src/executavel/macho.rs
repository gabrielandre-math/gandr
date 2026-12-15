//! O mínimo de Mach-O (o formato de executável do macOS) para anexar a carga
//! de `gandr compilar` de um jeito que o `codesign` aceite.
//!
//! O macOS em processadores Apple só roda executáveis assinados, e a
//! assinatura precisa ser o último bloco do arquivo, dentro do segmento
//! `__LINKEDIT`. Por isso a carga não pode simplesmente ir para o fim:
//!
//! 1. a assinatura antiga (`LC_CODE_SIGNATURE`) sai, com os bytes dela;
//! 2. a carga e o trailer entram no fim do `__LINKEDIT`, que cresce para
//!    cobri-los;
//! 3. quem gera o executável assina de novo com `codesign -s - arquivo`
//!    (assinatura ad hoc), que põe a assinatura nova logo depois do trailer.
//!
//! Ao iniciar, o runtime procura o trailer no fim do arquivo; não achando,
//! procura logo antes do começo da assinatura (`dataoff` do
//! `LC_CODE_SIGNATURE`). Só os executáveis de 64 bits com a ordem de bytes
//! do Intel e do ARM (os que o Rust gera) são tratados; binários universais
//! (várias arquiteturas num arquivo) dão erro com a explicação.

const MH_MAGIC_64: u32 = 0xfeed_facf;
const FAT_MAGIC: u32 = 0xcafe_babe;
const LC_SEGMENT_64: u32 = 0x19;
const LC_CODE_SIGNATURE: u32 = 0x1d;
/// Página de 16 KiB (a maior que o macOS usa; serve também para 4 KiB).
const PAGINA: u64 = 0x4000;

fn u32_em(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

fn u64_em(b: &[u8], i: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(i..i + 8)?.try_into().ok()?))
}

fn por_u32(b: &mut [u8], i: usize, v: u32) {
    b[i..i + 4].copy_from_slice(&v.to_le_bytes());
}

fn por_u64(b: &mut [u8], i: usize, v: u64) {
    b[i..i + 8].copy_from_slice(&v.to_le_bytes());
}

/// O arquivo começa como um Mach-O de 64 bits (ou universal)?
pub fn eh_macho(b: &[u8]) -> bool {
    matches!(u32_em(b, 0), Some(MH_MAGIC_64))
        || b.get(..4)
            .map(|m| u32::from_be_bytes(m.try_into().unwrap()))
            == Some(FAT_MAGIC)
}

/// Comandos de carga que interessam.
#[derive(Debug, Default)]
struct Comandos {
    /// Posição do comando do segmento `__LINKEDIT`.
    linkedit: Option<usize>,
    /// Posição e tamanho do comando da assinatura.
    assinatura: Option<(usize, usize)>,
    /// Onde terminam os comandos de carga.
    fim: usize,
}

fn comandos(b: &[u8]) -> Result<Comandos, String> {
    if u32_em(b, 0) != Some(MH_MAGIC_64) {
        return Err(
            "o runtime é um binário universal do macOS (várias arquiteturas); use o gandr de uma arquitetura só (lipo -thin arm64 ou x86_64)"
                .to_string(),
        );
    }
    let ncmds = u32_em(b, 16).ok_or("cabeçalho Mach-O curto")? as usize;
    let mut pos = 32usize;
    let mut c = Comandos::default();
    for _ in 0..ncmds {
        let cmd = u32_em(b, pos).ok_or("comando de carga fora do arquivo")?;
        let tam = u32_em(b, pos + 4).ok_or("comando de carga fora do arquivo")? as usize;
        if tam < 8 || pos + tam > b.len() {
            return Err("comando de carga com tamanho inválido".to_string());
        }
        match cmd {
            LC_SEGMENT_64 if b.get(pos + 8..pos + 18) == Some(b"__LINKEDIT") => {
                c.linkedit = Some(pos)
            }
            LC_CODE_SIGNATURE => c.assinatura = Some((pos, tam)),
            _ => {}
        }
        pos += tam;
    }
    c.fim = pos;
    Ok(c)
}

/// Onde termina a carga num executável assinado: o começo da assinatura.
pub fn fim_da_carga(b: &[u8]) -> Option<usize> {
    let c = comandos(b).ok()?;
    let (pos, _) = c.assinatura?;
    let inicio = u32_em(b, pos + 8)? as usize;
    // o codesign alinha o começo da assinatura em 16 bytes; a carga já
    // termina alinhada, mas por garantia olha os 15 bytes anteriores
    (0..16).map(|k| inicio.saturating_sub(k)).find(|&f| {
        f >= 8
            && b.get(f.saturating_sub(super::TAMANHO_TRAILER)..f)
                .is_some_and(|t| t.starts_with(super::MAGICA_TRAILER))
    })
}

/// O runtime Mach-O com a carga no fim do `__LINKEDIT`, sem assinatura.
pub fn anexar(runtime: &[u8], carga: &[u8], trailer: &[u8]) -> Result<Vec<u8>, String> {
    let c = comandos(runtime)?;
    let link = c
        .linkedit
        .ok_or("o runtime Mach-O não tem o segmento __LINKEDIT")?;
    let mut b = runtime.to_vec();
    if let Some((pos, tam)) = c.assinatura {
        let inicio = u32_em(&b, pos + 8).ok_or("assinatura inválida")? as usize;
        if inicio > b.len() {
            return Err("a assinatura do runtime aponta para fora do arquivo".to_string());
        }
        b.truncate(inicio);
        // tira o comando: os seguintes andam para trás e o fim vira zeros
        b.copy_within(pos + tam..c.fim, pos);
        for x in &mut b[c.fim - tam..c.fim] {
            *x = 0;
        }
        let ncmds = u32_em(&b, 16).unwrap();
        let tamcmds = u32_em(&b, 20).unwrap();
        por_u32(&mut b, 16, ncmds - 1);
        por_u32(&mut b, 20, tamcmds - tam as u32);
    }
    // a posição do __LINKEDIT muda se a assinatura vinha antes dele
    let link = match c.assinatura {
        Some((pos, tam)) if pos < link => link - tam,
        _ => link,
    };
    let fileoff = u64_em(&b, link + 40).ok_or("segmento inválido")?;
    if fileoff as usize > b.len() {
        return Err("o segmento __LINKEDIT começa fora do arquivo".to_string());
    }
    // zeros antes da carga para o fim (e o começo da assinatura nova) ficar
    // alinhado em 16 bytes
    let total = b.len() + carga.len() + trailer.len();
    let enchimento = (16 - total % 16) % 16;
    b.resize(b.len() + enchimento, 0);
    b.extend_from_slice(carga);
    b.extend_from_slice(trailer);
    let tamanho = b.len() as u64 - fileoff;
    por_u64(&mut b, link + 48, tamanho);
    por_u64(&mut b, link + 32, tamanho.div_ceil(PAGINA) * PAGINA);
    Ok(b)
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um Mach-O mínimo: cabeçalho, um __TEXT, o __LINKEDIT e a assinatura.
    fn exemplo(com_assinatura: bool) -> Vec<u8> {
        let mut b = vec![0u8; 32];
        por_u32(&mut b, 0, MH_MAGIC_64);
        let mut cmds = Vec::new();
        let seg = |nome: &[u8], fileoff: u64, filesize: u64| {
            let mut s = vec![0u8; 72];
            por_u32(&mut s, 0, LC_SEGMENT_64);
            por_u32(&mut s, 4, 72);
            s[8..8 + nome.len()].copy_from_slice(nome);
            por_u64(&mut s, 40, fileoff);
            por_u64(&mut s, 48, filesize);
            s
        };
        cmds.extend(seg(b"__TEXT", 0, 256));
        cmds.extend(seg(
            b"__LINKEDIT",
            256,
            if com_assinatura { 64 } else { 32 },
        ));
        let mut n = 2;
        if com_assinatura {
            let mut a = vec![0u8; 16];
            por_u32(&mut a, 0, LC_CODE_SIGNATURE);
            por_u32(&mut a, 4, 16);
            por_u32(&mut a, 8, 288);
            por_u32(&mut a, 12, 32);
            cmds.extend(a);
            n += 1;
        }
        por_u32(&mut b, 16, n);
        por_u32(&mut b, 20, cmds.len() as u32);
        b.extend(cmds);
        b.resize(288, 0x11);
        if com_assinatura {
            b.resize(320, 0xAA);
        }
        b
    }

    #[test]
    fn tira_a_assinatura_e_cresce_o_linkedit() {
        let r = exemplo(true);
        assert!(eh_macho(&r));
        let carga = b"carga do programa";
        let t = super::super::trailer(carga);
        let exe = anexar(&r, carga, &t).unwrap();
        assert_eq!(exe.len() % 16, 0);
        let c = comandos(&exe).unwrap();
        assert!(c.assinatura.is_none());
        assert_eq!(u32_em(&exe, 16), Some(2));
        let link = c.linkedit.unwrap();
        assert_eq!(u64_em(&exe, link + 48), Some(exe.len() as u64 - 256));
        assert!(
            !exe[288..].contains(&0xAA),
            "os bytes da assinatura antiga saíram"
        );
        assert_eq!(super::super::achar_carga(&exe).unwrap().unwrap(), carga);
    }

    #[test]
    fn acha_a_carga_antes_da_assinatura_nova() {
        let carga = b"outra carga";
        let t = super::super::trailer(carga);
        let mut exe = anexar(&exemplo(false), carga, &t).unwrap();
        // simula o codesign: comando novo e assinatura depois da carga
        let fim = exe.len();
        let c = comandos(&exe).unwrap();
        let mut a = vec![0u8; 16];
        por_u32(&mut a, 0, LC_CODE_SIGNATURE);
        por_u32(&mut a, 4, 16);
        por_u32(&mut a, 8, fim as u32);
        por_u32(&mut a, 12, 48);
        exe[c.fim..c.fim + 16].copy_from_slice(&a);
        por_u32(&mut exe, 16, 3);
        exe.resize(fim + 48, 0xEE);
        assert_eq!(fim_da_carga(&exe), Some(fim));
        assert_eq!(super::super::achar_carga(&exe).unwrap().unwrap(), carga);
    }

    #[test]
    fn universal_da_erro_claro() {
        let mut b = vec![0u8; 64];
        b[..4].copy_from_slice(&FAT_MAGIC.to_be_bytes());
        assert!(eh_macho(&b));
        let e = anexar(&b, b"x", &[0; 64]).unwrap_err();
        assert!(e.contains("universal"));
    }
}
