//! Segmentação de textos em grafemas estendidos (o que a pessoa enxerga como
//! "um caractere"), seguindo as regras do anexo 29 do Unicode.
//!
//! As tabelas são escritas à mão e cobrem o que aparece em textos de aula:
//! marcas combinantes (acentos soltos como `e\u{301}`), o junta-emoji (ZWJ),
//! seletores de variação, modificadores de tom de pele, pares de indicadores
//! regionais (bandeiras), CR LF, sílabas Hangul e as marcas das escritas
//! indianas e do tailandês mais comuns. Um escalar que não está nas tabelas
//! forma um grafema sozinho.
//!
//! ```
//! use gandr_diagnosticos::grafemas;
//! assert_eq!(grafemas::contar("e\u{301}"), 1);
//! assert_eq!(grafemas::contar("👍🏽"), 1);
//! assert_eq!(grafemas::contar("🇧🇷🇵🇹"), 2);
//! ```

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cat {
    Cr,
    Lf,
    Controle,
    Estende,
    Zwj,
    Regional,
    Prefixo,
    MarcaEspacada,
    L,
    V,
    T,
    Lv,
    Lvt,
    Pictografico,
    Outro,
}

fn dentro(c: u32, faixas: &[(u32, u32)]) -> bool {
    // busca binária nas faixas ordenadas
    let mut a = 0usize;
    let mut b = faixas.len();
    while a < b {
        let m = (a + b) / 2;
        let (ini, fim) = faixas[m];
        if c < ini {
            b = m;
        } else if c > fim {
            a = m + 1;
        } else {
            return true;
        }
    }
    false
}

/// Marcas que se juntam ao escalar anterior (Grapheme_Extend e afins).
const ESTENDE: &[(u32, u32)] = &[
    (0x0300, 0x036F),
    (0x0483, 0x0489),
    (0x0591, 0x05BD),
    (0x05BF, 0x05BF),
    (0x05C1, 0x05C2),
    (0x05C4, 0x05C5),
    (0x05C7, 0x05C7),
    (0x0610, 0x061A),
    (0x064B, 0x065F),
    (0x0670, 0x0670),
    (0x06D6, 0x06DC),
    (0x06DF, 0x06E4),
    (0x06E7, 0x06E8),
    (0x06EA, 0x06ED),
    (0x0711, 0x0711),
    (0x0730, 0x074A),
    (0x07A6, 0x07B0),
    (0x07EB, 0x07F3),
    (0x0816, 0x0819),
    (0x081B, 0x0823),
    (0x0825, 0x0827),
    (0x0829, 0x082D),
    (0x0859, 0x085B),
    (0x08D3, 0x08E1),
    (0x08E3, 0x0902),
    (0x093A, 0x093A),
    (0x093C, 0x093C),
    (0x0941, 0x0948),
    (0x094D, 0x094D),
    (0x0951, 0x0957),
    (0x0962, 0x0963),
    (0x0981, 0x0981),
    (0x09BC, 0x09BC),
    (0x09BE, 0x09BE),
    (0x09C1, 0x09C4),
    (0x09CD, 0x09CD),
    (0x09D7, 0x09D7),
    (0x09E2, 0x09E3),
    (0x0A01, 0x0A02),
    (0x0A3C, 0x0A3C),
    (0x0A41, 0x0A51),
    (0x0A70, 0x0A71),
    (0x0A75, 0x0A75),
    (0x0A81, 0x0A82),
    (0x0ABC, 0x0ABC),
    (0x0AC1, 0x0AC8),
    (0x0ACD, 0x0ACD),
    (0x0B01, 0x0B01),
    (0x0B3C, 0x0B3C),
    (0x0B3E, 0x0B3F),
    (0x0B41, 0x0B44),
    (0x0B4D, 0x0B4D),
    (0x0BBE, 0x0BBE),
    (0x0BC0, 0x0BC0),
    (0x0BCD, 0x0BCD),
    (0x0BD7, 0x0BD7),
    (0x0C3E, 0x0C40),
    (0x0C46, 0x0C56),
    (0x0CBC, 0x0CBC),
    (0x0CCC, 0x0CCD),
    (0x0D41, 0x0D44),
    (0x0D4D, 0x0D4D),
    (0x0E31, 0x0E31),
    (0x0E34, 0x0E3A),
    (0x0E47, 0x0E4E),
    (0x0EB1, 0x0EB1),
    (0x0EB4, 0x0EBC),
    (0x0EC8, 0x0ECD),
    (0x0F18, 0x0F19),
    (0x0F35, 0x0F35),
    (0x0F37, 0x0F37),
    (0x0F39, 0x0F39),
    (0x0F71, 0x0F7E),
    (0x0F80, 0x0F84),
    (0x0F86, 0x0F87),
    (0x0F8D, 0x0FBC),
    (0x102D, 0x1030),
    (0x1032, 0x1037),
    (0x1039, 0x103A),
    (0x1712, 0x1714),
    (0x17B4, 0x17B5),
    (0x17B7, 0x17BD),
    (0x17C6, 0x17C6),
    (0x17C9, 0x17D3),
    (0x180B, 0x180D),
    (0x1AB0, 0x1AFF),
    (0x1DC0, 0x1DFF),
    (0x200C, 0x200C),
    (0x20D0, 0x20F0),
    (0x2CEF, 0x2CF1),
    (0x2DE0, 0x2DFF),
    (0x302A, 0x302F),
    (0x3099, 0x309A),
    (0xA66F, 0xA672),
    (0xA674, 0xA67D),
    (0xA69E, 0xA69F),
    (0xA6F0, 0xA6F1),
    (0xA8E0, 0xA8F1),
    (0xFB1E, 0xFB1E),
    (0xFE00, 0xFE0F),
    (0xFE20, 0xFE2F),
    (0xFF9E, 0xFF9F),
    (0x1D165, 0x1D165),
    (0x1D167, 0x1D169),
    (0x1D16E, 0x1D172),
    (0x1F3FB, 0x1F3FF),
    (0xE0020, 0xE007F),
    (0xE0100, 0xE01EF),
];

/// Marcas de vogal que ocupam espaço próprio mas não se separam da consoante.
const MARCA_ESPACADA: &[(u32, u32)] = &[
    (0x0903, 0x0903),
    (0x093B, 0x093B),
    (0x093E, 0x0940),
    (0x0949, 0x094C),
    (0x094E, 0x094F),
    (0x0982, 0x0983),
    (0x09BF, 0x09C0),
    (0x09C7, 0x09C8),
    (0x09CB, 0x09CC),
    (0x0A03, 0x0A03),
    (0x0A3E, 0x0A40),
    (0x0A83, 0x0A83),
    (0x0ABE, 0x0AC0),
    (0x0AC9, 0x0AC9),
    (0x0ACB, 0x0ACC),
    (0x0B02, 0x0B03),
    (0x0B40, 0x0B40),
    (0x0B47, 0x0B48),
    (0x0B4B, 0x0B4C),
    (0x0BBF, 0x0BBF),
    (0x0BC1, 0x0BC2),
    (0x0BC6, 0x0BC8),
    (0x0BCA, 0x0BCC),
    (0x0C01, 0x0C03),
    (0x0C41, 0x0C44),
    (0x0D02, 0x0D03),
    (0x0D3F, 0x0D40),
    (0x0D46, 0x0D48),
    (0x0D4A, 0x0D4C),
    (0x0E33, 0x0E33),
    (0x0EB3, 0x0EB3),
    (0x1031, 0x1031),
    (0x103B, 0x103C),
    (0x17B6, 0x17B6),
    (0x17BE, 0x17C5),
    (0x17C7, 0x17C8),
];

/// Escalares que se juntam ao seguinte (Prepend).
const PREFIXO: &[(u32, u32)] = &[
    (0x0600, 0x0605),
    (0x06DD, 0x06DD),
    (0x070F, 0x070F),
    (0x08E2, 0x08E2),
    (0x0D4E, 0x0D4E),
    (0x110BD, 0x110BD),
];

/// Emojis e símbolos pictográficos (Extended_Pictographic), aproximado por faixas.
const PICTOGRAFICO: &[(u32, u32)] = &[
    (0x00A9, 0x00A9),
    (0x00AE, 0x00AE),
    (0x203C, 0x203C),
    (0x2049, 0x2049),
    (0x2122, 0x2122),
    (0x2139, 0x2139),
    (0x2194, 0x2199),
    (0x21A9, 0x21AA),
    (0x231A, 0x231B),
    (0x2328, 0x2328),
    (0x2388, 0x2388),
    (0x23CF, 0x23CF),
    (0x23E9, 0x23F3),
    (0x23F8, 0x23FA),
    (0x24C2, 0x24C2),
    (0x25AA, 0x25AB),
    (0x25B6, 0x25B6),
    (0x25C0, 0x25C0),
    (0x25FB, 0x25FE),
    (0x2600, 0x27BF),
    (0x2934, 0x2935),
    (0x2B05, 0x2B07),
    (0x2B1B, 0x2B1C),
    (0x2B50, 0x2B50),
    (0x2B55, 0x2B55),
    (0x3030, 0x3030),
    (0x303D, 0x303D),
    (0x3297, 0x3297),
    (0x3299, 0x3299),
    (0x1F000, 0x1F1E5),
    (0x1F200, 0x1F3FA),
    (0x1F400, 0x1FAFF),
    (0x1FC00, 0x1FFFD),
];

fn categoria(ch: char) -> Cat {
    let c = ch as u32;
    match c {
        0x0D => return Cat::Cr,
        0x0A => return Cat::Lf,
        0x200D => return Cat::Zwj,
        0x1F1E6..=0x1F1FF => return Cat::Regional,
        0x1100..=0x115F | 0xA960..=0xA97C => return Cat::L,
        0x1160..=0x11A7 | 0xD7B0..=0xD7C6 => return Cat::V,
        0x11A8..=0x11FF | 0xD7CB..=0xD7FB => return Cat::T,
        0xAC00..=0xD7A3 => {
            return if (c - 0xAC00).is_multiple_of(28) {
                Cat::Lv
            } else {
                Cat::Lvt
            }
        }
        _ => {}
    }
    if c < 0x20 || (0x7F..0xA0).contains(&c) || c == 0xAD || c == 0x2028 || c == 0x2029 {
        return Cat::Controle;
    }
    if c == 0x200B
        || c == 0xFEFF
        || (0x200E..=0x200F).contains(&c)
        || (0x202A..=0x202E).contains(&c)
    {
        return Cat::Controle;
    }
    // abaixo de U+00A9 (o primeiro escalar das tabelas abaixo) só sobra o
    // caso comum: ASCII e latim sem marcas
    if c < 0xA9 {
        return Cat::Outro;
    }
    if dentro(c, ESTENDE) {
        return Cat::Estende;
    }
    if dentro(c, MARCA_ESPACADA) {
        return Cat::MarcaEspacada;
    }
    if dentro(c, PREFIXO) {
        return Cat::Prefixo;
    }
    if dentro(c, PICTOGRAFICO) {
        return Cat::Pictografico;
    }
    Cat::Outro
}

/// Posições (em bytes) onde cada grafema começa, mais o tamanho do texto no fim.
pub fn limites(texto: &str) -> Vec<usize> {
    if texto.is_ascii() {
        // em ASCII cada caractere é um grafema, menos o par CR LF (GB3)
        let b = texto.as_bytes();
        let mut r = Vec::with_capacity(b.len() + 1);
        for i in 0..b.len() {
            if !(b[i] == b'\n' && i > 0 && b[i - 1] == b'\r') {
                r.push(i);
            }
        }
        r.push(b.len());
        return r;
    }
    limites_unicode(texto)
}

/// [`limites`] pelas regras completas, para qualquer texto.
fn limites_unicode(texto: &str) -> Vec<usize> {
    let mut r = Vec::with_capacity(texto.len() + 1);
    let mut anterior: Option<Cat> = None;
    // GB11: estamos dentro de "Pictográfico Estende*" (e talvez ZWJ no fim)?
    let mut em_emoji = false;
    let mut emoji_zwj = false;
    // GB12/13: quantos indicadores regionais seguidos antes deste escalar
    let mut regionais = 0usize;
    for (i, ch) in texto.char_indices() {
        let cat = categoria(ch);
        let quebra = match anterior {
            None => true,
            Some(a) => quebra_entre(a, cat, emoji_zwj, regionais),
        };
        if quebra {
            r.push(i);
        }
        // estado para as próximas regras
        emoji_zwj = em_emoji && cat == Cat::Zwj;
        em_emoji = match cat {
            Cat::Pictografico => true,
            Cat::Estende => em_emoji,
            _ => false,
        };
        regionais = if cat == Cat::Regional {
            regionais + 1
        } else {
            0
        };
        anterior = Some(cat);
    }
    r.push(texto.len());
    r
}

fn quebra_entre(a: Cat, b: Cat, emoji_zwj: bool, regionais: usize) -> bool {
    use Cat::*;
    match (a, b) {
        (Cr, Lf) => false,                                   // GB3
        (Cr | Lf | Controle, _) => true,                     // GB4
        (_, Cr | Lf | Controle) => true,                     // GB5
        (L, L | V | Lv | Lvt) => false,                      // GB6
        (Lv | V, V | T) => false,                            // GB7
        (Lvt | T, T) => false,                               // GB8
        (_, Estende | Zwj) => false,                         // GB9
        (_, MarcaEspacada) => false,                         // GB9a
        (Prefixo, _) => false,                               // GB9b
        (Zwj, Pictografico) if emoji_zwj => false,           // GB11
        (Regional, Regional) => regionais.is_multiple_of(2), // GB12 e GB13
        _ => true,                                           // GB999
    }
}

/// Os grafemas do texto, na ordem.
pub fn grafemas(texto: &str) -> Vec<&str> {
    let l = limites(texto);
    l.windows(2).map(|w| &texto[w[0]..w[1]]).collect()
}

/// Quantidade de grafemas do texto.
pub fn contar(texto: &str) -> usize {
    if texto.is_ascii() && !texto.contains('\r') {
        return texto.len();
    }
    limites(texto).len() - 1
}

/// Posição (em grafemas) do grafema que começa no byte `byte`, ou do primeiro depois dele.
pub fn posicao_do_byte(texto: &str, byte: usize) -> usize {
    limites(texto).iter().take_while(|&&b| b < byte).count()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ascii_pelo_atalho_igual_as_regras_completas() {
        let pedacos = ["a", "\r", "\n", "\t", " ", "~", "\u{7f}", "0"];
        for a in pedacos {
            for b in pedacos {
                for c in pedacos {
                    let t = format!("{a}{b}{c}");
                    assert_eq!(limites(&t), limites_unicode(&t), "{t:?}");
                }
            }
        }
        assert_eq!(limites(""), limites_unicode(""));
    }

    #[test]
    fn exemplos_da_especificacao() {
        assert_eq!(contar("e\u{301}"), 1);
        assert_eq!(contar("👍🏽"), 1);
        assert_eq!(contar("🇧🇷"), 1);
        assert_eq!(contar("👨‍👩‍👧"), 1);
        assert_eq!(contar("ação"), 4);
        assert_eq!(contar("a\r\nb"), 3);
        assert_eq!(contar("🇧🇷🇵🇹🇦"), 3);
        assert_eq!(contar("❤️"), 1);
        assert_eq!(contar("한국어"), 3);
        assert_eq!(contar("\u{1100}\u{1161}\u{11A8}"), 1);
        assert_eq!(contar("नमस्ते"), 4);
        assert_eq!(grafemas("ae\u{301}b"), vec!["a", "e\u{301}", "b"]);
    }

    #[test]
    fn atalho_dos_escalares_baixos_confere_com_as_tabelas() {
        for t in [ESTENDE, MARCA_ESPACADA, PREFIXO, PICTOGRAFICO] {
            assert!(t.iter().all(|&(ini, _)| ini >= 0xA9));
        }
        assert_eq!(categoria('a'), Cat::Outro);
        assert_eq!(categoria('\u{A8}'), Cat::Outro);
        assert_eq!(categoria('\u{AD}'), Cat::Controle);
        assert_eq!(categoria('\u{A9}'), Cat::Pictografico);
    }

    #[test]
    fn posicoes() {
        let t = "🇧🇷x";
        assert_eq!(posicao_do_byte(t, 8), 1);
        assert_eq!(posicao_do_byte(t, 0), 0);
    }
}
