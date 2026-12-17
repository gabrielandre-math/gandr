//! Tipos numéricos com tamanho: `int`, `long`, `short`, `byte`, `sbyte`,
//! `ushort`, `uint`, `float` e `double`.
//!
//! São apelidos dos tipos do Gandr com os nomes e as faixas do C#: os inteiros
//! viram `inteiro` e os de ponto flutuante viram `real`. O verificador recusa
//! uma constante que não cabe na faixa, a máquina para com erro quando um valor
//! calculado não cabe (como o C# num bloco `checked`) e os tradutores escrevem
//! o tipo de verdade em C#, Java e C.
//!
//! O mesmo código é usado pelo verificador, pela máquina e pelos tradutores,
//! então a faixa e a mensagem são as mesmas em todo lugar.

/// Um dos apelidos numéricos com tamanho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Largura {
    /// `int`: 32 bits com sinal.
    Int,
    /// `long`: 64 bits com sinal (o próprio `inteiro`).
    Long,
    /// `short`: 16 bits com sinal.
    Short,
    /// `byte`: 8 bits sem sinal, de 0 a 255 (como no C#).
    Byte,
    /// `sbyte`: 8 bits com sinal.
    SByte,
    /// `ushort`: 16 bits sem sinal.
    UShort,
    /// `uint`: 32 bits sem sinal.
    UInt,
    /// `float`: ponto flutuante de 32 bits.
    Float,
    /// `double`: ponto flutuante de 64 bits (o próprio `real`).
    Double,
}

/// Todos os apelidos, na ordem em que aparecem na documentação.
pub const LARGURAS: [Largura; 9] = [
    Largura::Int,
    Largura::Long,
    Largura::Short,
    Largura::Byte,
    Largura::SByte,
    Largura::UShort,
    Largura::UInt,
    Largura::Float,
    Largura::Double,
];

/// O maior `float` finito.
pub const FLOAT_MAXIMO: f64 = f32::MAX as f64;

impl Largura {
    /// O apelido pelo nome escrito no programa.
    pub fn do_nome(nome: &str) -> Option<Largura> {
        LARGURAS.iter().copied().find(|l| l.nome() == nome)
    }

    /// O nome escrito no programa (o mesmo do C#).
    pub fn nome(self) -> &'static str {
        match self {
            Largura::Int => "int",
            Largura::Long => "long",
            Largura::Short => "short",
            Largura::Byte => "byte",
            Largura::SByte => "sbyte",
            Largura::UShort => "ushort",
            Largura::UInt => "uint",
            Largura::Float => "float",
            Largura::Double => "double",
        }
    }

    /// Código guardado na instrução da máquina.
    pub fn codigo(self) -> u8 {
        LARGURAS.iter().position(|&l| l == self).unwrap() as u8
    }

    /// O apelido pelo código guardado na instrução.
    pub fn do_codigo(c: u8) -> Option<Largura> {
        LARGURAS.get(c as usize).copied()
    }

    /// Verdadeiro para `float` e `double`, que são apelidos de `real`.
    pub fn eh_real(self) -> bool {
        matches!(self, Largura::Float | Largura::Double)
    }

    /// O tipo do Gandr por trás do apelido.
    pub fn tipo_gandr(self) -> &'static str {
        if self.eh_real() {
            "real"
        } else {
            "inteiro"
        }
    }

    /// Faixa de um inteiro com tamanho (inclusive nas duas pontas).
    /// `long` usa a faixa inteira do `inteiro` e não precisa de conferência.
    pub fn faixa(self) -> Option<(i64, i64)> {
        match self {
            Largura::Int => Some((i32::MIN as i64, i32::MAX as i64)),
            Largura::Short => Some((i16::MIN as i64, i16::MAX as i64)),
            Largura::Byte => Some((0, u8::MAX as i64)),
            Largura::SByte => Some((i8::MIN as i64, i8::MAX as i64)),
            Largura::UShort => Some((0, u16::MAX as i64)),
            Largura::UInt => Some((0, u32::MAX as i64)),
            Largura::Long | Largura::Float | Largura::Double => None,
        }
    }

    /// Verdadeiro quando guardar um valor neste tipo precisa de conferência
    /// (`long` e `double` têm a mesma faixa do `inteiro` e do `real`).
    pub fn confere(self) -> bool {
        !matches!(self, Largura::Long | Largura::Double)
    }

    /// A faixa escrita para pessoas: "0 a 255", "-2147483648 a 2147483647".
    pub fn faixa_escrita(self) -> String {
        match self.faixa() {
            Some((a, b)) => format!("{a} a {b}"),
            None => match self {
                Largura::Float => "cerca de -3.4e38 a 3.4e38, com uns 7 dígitos".into(),
                Largura::Double => "cerca de -1.8e308 a 1.8e308, com uns 15 dígitos".into(),
                _ => format!("{} a {}", i64::MIN, i64::MAX),
            },
        }
    }

    /// Bits do tipo.
    pub fn bits(self) -> u32 {
        match self {
            Largura::Byte | Largura::SByte => 8,
            Largura::Short | Largura::UShort => 16,
            Largura::Int | Largura::UInt | Largura::Float => 32,
            Largura::Long | Largura::Double => 64,
        }
    }

    /// Verdadeiro se o inteiro cabe na faixa.
    pub fn cabe_inteiro(self, n: i64) -> bool {
        match self.faixa() {
            Some((a, b)) => n >= a && n <= b,
            None => true,
        }
    }

    /// Verdadeiro se o real cabe na faixa (`float` vai até uns 3.4e38).
    pub fn cabe_real(self, x: f64) -> bool {
        match self {
            Largura::Float => !x.is_finite() || x.abs() <= FLOAT_MAXIMO,
            _ => true,
        }
    }

    /// O valor que o C# daria sem `checked`: o inteiro dá a volta na faixa.
    pub fn volta(self, n: i64) -> i64 {
        match self {
            Largura::Int => n as i32 as i64,
            Largura::Short => n as i16 as i64,
            Largura::Byte => n as u8 as i64,
            Largura::SByte => n as i8 as i64,
            Largura::UShort => n as u16 as i64,
            Largura::UInt => n as u32 as i64,
            _ => n,
        }
    }

    /// O nome do tipo em Java. Java não tem inteiros sem sinal: `byte` (0 a
    /// 255) vira `short`, `ushort` vira `int` e `uint` vira `long`, que são os
    /// menores tipos do Java onde a faixa inteira cabe.
    pub fn java(self) -> &'static str {
        match self {
            Largura::Int => "int",
            Largura::Long => "long",
            Largura::Short => "short",
            Largura::Byte => "short",
            Largura::SByte => "byte",
            Largura::UShort => "int",
            Largura::UInt => "long",
            Largura::Float => "float",
            Largura::Double => "double",
        }
    }

    /// O nome do tipo em C (cabeçalho `stdint.h`).
    pub fn c(self) -> &'static str {
        match self {
            Largura::Int => "int32_t",
            Largura::Long => "int64_t",
            Largura::Short => "int16_t",
            Largura::Byte => "uint8_t",
            Largura::SByte => "int8_t",
            Largura::UShort => "uint16_t",
            Largura::UInt => "uint32_t",
            Largura::Float => "float",
            Largura::Double => "double",
        }
    }
}

/// Faixa de um lugar declarado com tamanho: o apelido e quantos vetores há
/// em volta dele (`byte` tem profundidade 0, `byte[]` 1, `byte[][]` 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Faixa {
    pub largura: Largura,
    pub profundidade: u8,
}

impl Faixa {
    /// A faixa dos elementos de um vetor com tamanho.
    pub fn dentro(self) -> Option<Faixa> {
        (self.profundidade > 0).then(|| Faixa {
            profundidade: self.profundidade - 1,
            ..self
        })
    }

    /// Todo valor desta faixa cabe em `outra`, então guardar daqui lá não
    /// precisa conferir (`byte` num `int`). Vetores só com a mesma faixa,
    /// porque o vetor é o mesmo: `int[]` apontando para um `byte[]` deixaria
    /// guardar 1000 no vetor de bytes.
    pub fn cabe_em(self, outra: Faixa) -> bool {
        if self == outra {
            return true;
        }
        if self.profundidade != 0 || outra.profundidade != 0 {
            return false;
        }
        match (self.largura.faixa(), outra.largura.faixa()) {
            (Some((a, b)), Some((c, d))) => c <= a && b <= d,
            // Todo inteiro de 64 bits cabe na faixa do float (até 3.4e38).
            (Some(_), None) => true,
            _ => !outra.largura.confere(),
        }
    }

    /// O tipo escrito: `byte`, `int[]`.
    pub fn escrita(self) -> String {
        format!(
            "{}{}",
            self.largura.nome(),
            "[]".repeat(self.profundidade as usize)
        )
    }
}

/// Mensagem do erro de execução quando um inteiro não cabe no tipo.
pub fn estouro_inteiro(l: Largura, n: i64) -> (String, String, String) {
    (
        format!(
            "estouro: {n} não cabe em {} ({})",
            l.nome(),
            l.faixa_escrita()
        ),
        format!(
            "{} é um inteiro de {} bits; o Gandr para em vez de guardar um valor errado, como o C# num bloco `checked`. Sem `checked`, o C# guardaria {} em silêncio",
            l.nome(),
            l.bits(),
            l.volta(n)
        ),
        format!(
            "use um tipo maior ({}) ou confira o valor antes de guardar",
            match l.bits() {
                8 => "short, int ou inteiro",
                16 => "int, long ou inteiro",
                _ => "long ou inteiro",
            }
        ),
    )
}

/// Um real como as mensagens o mostram: em notação científica quando é
/// grande demais para ler (`1e39` em vez de quarenta dígitos).
pub fn real_escrito(x: f64) -> String {
    if x.is_finite() && x.abs() >= 1e16 {
        format!("{x:e}")
    } else {
        format!("{x}")
    }
}

/// Mensagem do erro de execução quando um real não cabe no `float`.
pub fn estouro_real(x: f64) -> (String, String, String) {
    (
        format!(
            "estouro: {} não cabe em float (até cerca de 3.4e38)",
            real_escrito(x)
        ),
        "float é um real de 32 bits; o C# guardaria infinito em silêncio, e o Gandr para antes"
            .into(),
        "use double ou real, que vão até cerca de 1.8e308".into(),
    )
}

/// Verdadeiro se o literal real perde casas num `float`: o número mais curto
/// que o `float` guarda é outro. `0.1` não perde (o float mostra 0.1), mas
/// `3.14159265` perde (vira 3.1415927).
pub fn perde_casas_no_float(x: f64) -> Option<String> {
    if !x.is_finite() || x.abs() > FLOAT_MAXIMO {
        return None;
    }
    let f = x as f32;
    let escrito = format!("{f}");
    match escrito.parse::<f64>() {
        Ok(y) if y == x => None,
        _ => Some(escrito),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nomes_e_codigos_vao_e_voltam() {
        for l in LARGURAS {
            assert_eq!(Largura::do_nome(l.nome()), Some(l));
            assert_eq!(Largura::do_codigo(l.codigo()), Some(l));
        }
        assert_eq!(Largura::do_nome("longo"), None);
    }

    #[test]
    fn faixas_do_csharp() {
        assert!(Largura::Byte.cabe_inteiro(255));
        assert!(!Largura::Byte.cabe_inteiro(256));
        assert!(!Largura::Byte.cabe_inteiro(-1));
        assert!(Largura::SByte.cabe_inteiro(-128));
        assert!(!Largura::Short.cabe_inteiro(32768));
        assert!(Largura::Int.cabe_inteiro(2147483647));
        assert!(!Largura::Int.cabe_inteiro(2147483648));
        assert!(Largura::UInt.cabe_inteiro(4294967295));
        assert!(Largura::Long.cabe_inteiro(i64::MAX));
        assert_eq!(Largura::Byte.volta(300), 44);
        assert_eq!(Largura::Int.volta(4_000_000_000), -294_967_296);
    }

    #[test]
    fn casas_do_float() {
        assert_eq!(perde_casas_no_float(0.1), None);
        assert_eq!(perde_casas_no_float(2.5), None);
        assert_eq!(
            perde_casas_no_float(1.23456789),
            Some("1.2345679".to_string())
        );
        assert!(!Largura::Float.cabe_real(1e39));
        assert!(Largura::Float.cabe_real(3.0e38));
    }

    #[test]
    fn tipo_menor_cabe_no_maior() {
        let f = |largura, profundidade| Faixa {
            largura,
            profundidade,
        };
        assert!(f(Largura::Byte, 0).cabe_em(f(Largura::Int, 0)));
        assert!(f(Largura::Byte, 0).cabe_em(f(Largura::Short, 0)));
        assert!(!f(Largura::SByte, 0).cabe_em(f(Largura::Byte, 0)));
        assert!(!f(Largura::Int, 0).cabe_em(f(Largura::Short, 0)));
        assert!(f(Largura::Int, 0).cabe_em(f(Largura::Long, 0)));
        assert!(!f(Largura::Long, 0).cabe_em(f(Largura::Int, 0)));
        assert!(f(Largura::Int, 0).cabe_em(f(Largura::Float, 0)));
        assert!(f(Largura::Float, 0).cabe_em(f(Largura::Double, 0)));
        assert!(!f(Largura::Double, 0).cabe_em(f(Largura::Float, 0)));
        assert!(!f(Largura::Float, 0).cabe_em(f(Largura::Int, 0)));
        assert!(f(Largura::Byte, 1).cabe_em(f(Largura::Byte, 1)));
        assert!(!f(Largura::Byte, 1).cabe_em(f(Largura::Int, 1)));
        assert_eq!(f(Largura::Int, 2).escrita(), "int[][]");
        assert_eq!(f(Largura::Int, 2).dentro(), Some(f(Largura::Int, 1)));
        assert_eq!(f(Largura::Int, 0).dentro(), None);
    }

    #[test]
    fn mensagens_de_estouro() {
        let (msg, _, _) = estouro_inteiro(Largura::Byte, 300);
        assert!(msg.contains("300 não cabe em byte (0 a 255)"), "{msg}");
        assert_eq!(real_escrito(1e39), "1e39");
        assert_eq!(real_escrito(2.5), "2.5");
        let (msg, _, _) = estouro_real(1e39);
        assert!(msg.contains("1e39"), "{msg}");
    }
}
