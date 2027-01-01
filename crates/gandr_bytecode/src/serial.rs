//! Gravação e leitura do bytecode em bytes, para `gandr compilar`.
//!
//! O executável gerado leva o bytecode de cada arquivo do programa junto do
//! runtime; ao iniciar, o runtime lê de volta exatamente as mesmas funções,
//! constantes, classes e mapas de posição (os erros continuam apontando linha
//! e coluna do código original).
//!
//! Formato: a assinatura `GDRB`, a versão do formato (inteiro de 32 bits,
//! pouco significativo primeiro) e depois a função principal. Inteiros sem
//! sinal vão em LEB128 (7 bits por byte), inteiros com sinal em zigue-zague
//! antes do LEB128, reais pelos 64 bits do IEEE 754 e textos com o tamanho em
//! bytes seguido do UTF-8.
//!
//! Cada instrução é um byte com o número dela na tabela de [`codec_ops!`]
//! seguido dos operandos. Quem mudar o conjunto de instruções (`Op`) precisa
//! mudar a tabela e subir [`VERSAO_FORMATO`]: as duas funções da tabela casam
//! todas as variantes, então o compilador do Rust avisa o que faltou.

use crate::Txt;
use crate::{Captura, ClasseDesc, Constante, Op, Proto};
use gandr_diagnosticos::Span;
use std::fmt;
use std::rc::Rc;

/// Assinatura do bytecode gravado.
pub const MAGICA: &[u8; 4] = b"GDRB";

/// Versão do formato. Suba sempre que a tabela de instruções ou os campos
/// gravados mudarem.
pub const VERSAO_FORMATO: u32 = 5;

/// Problema ao ler bytes que deveriam ser bytecode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroLeitura {
    pub mensagem: String,
    /// Posição (em bytes) onde a leitura parou.
    pub posicao: usize,
}

impl fmt::Display for ErroLeitura {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (byte {})", self.mensagem, self.posicao)
    }
}

impl std::error::Error for ErroLeitura {}

pub type R<T> = Result<T, ErroLeitura>;

/// Acumula bytes.
#[derive(Debug, Default)]
pub struct Escritor {
    pub bytes: Vec<u8>,
}

impl Escritor {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn u8(&mut self, v: u8) {
        self.bytes.push(v);
    }

    pub fn bool(&mut self, v: bool) {
        self.bytes.push(v as u8);
    }

    /// Inteiro sem sinal em LEB128.
    pub fn u64(&mut self, mut v: u64) {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                self.bytes.push(b);
                return;
            }
            self.bytes.push(b | 0x80);
        }
    }

    pub fn u32(&mut self, v: u32) {
        self.u64(v as u64);
    }

    pub fn u16(&mut self, v: u16) {
        self.u64(v as u64);
    }

    pub fn usize(&mut self, v: usize) {
        self.u64(v as u64);
    }

    /// Inteiro com sinal em zigue-zague e LEB128.
    pub fn i64(&mut self, v: i64) {
        self.u64(((v << 1) ^ (v >> 63)) as u64);
    }

    pub fn i32(&mut self, v: i32) {
        self.i64(v as i64);
    }

    pub fn f64(&mut self, v: f64) {
        self.bytes.extend_from_slice(&v.to_bits().to_le_bytes());
    }

    pub fn texto(&mut self, t: &str) {
        self.usize(t.len());
        self.bytes.extend_from_slice(t.as_bytes());
    }

    pub fn bytes_crus(&mut self, b: &[u8]) {
        self.usize(b.len());
        self.bytes.extend_from_slice(b);
    }

    pub fn span(&mut self, s: Span) {
        self.u32(s.inicio);
        self.u32(s.fim.wrapping_sub(s.inicio));
    }

    pub fn opcao_span(&mut self, s: Option<Span>) {
        match s {
            None => self.u8(0),
            Some(s) => {
                self.u8(1);
                self.span(s);
            }
        }
    }

    pub fn opcao_u32(&mut self, v: Option<u32>) {
        match v {
            None => self.u8(0),
            Some(v) => {
                self.u8(1);
                self.u32(v);
            }
        }
    }

    pub fn textos(&mut self, v: &[Txt]) {
        self.usize(v.len());
        for t in v {
            self.texto(t);
        }
    }

    pub fn u32s(&mut self, v: &[u32]) {
        self.usize(v.len());
        for &x in v {
            self.u32(x);
        }
    }
}

/// Lê bytes gravados por um [`Escritor`].
#[derive(Debug)]
pub struct Leitor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Leitor<'a> {
    pub fn novo(bytes: &'a [u8]) -> Self {
        Leitor { bytes, pos: 0 }
    }

    pub fn posicao(&self) -> usize {
        self.pos
    }

    pub fn restante(&self) -> usize {
        self.bytes.len() - self.pos
    }

    pub fn erro<T>(&self, mensagem: impl Into<String>) -> R<T> {
        Err(ErroLeitura {
            mensagem: mensagem.into(),
            posicao: self.pos,
        })
    }

    pub fn u8(&mut self) -> R<u8> {
        match self.bytes.get(self.pos) {
            Some(&b) => {
                self.pos += 1;
                Ok(b)
            }
            None => self.erro("os bytes acabaram antes do esperado"),
        }
    }

    pub fn bool(&mut self) -> R<bool> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            b => self.erro(format!("valor lógico inválido: {b}")),
        }
    }

    pub fn u64(&mut self) -> R<u64> {
        let mut v: u64 = 0;
        let mut desl = 0u32;
        loop {
            let b = self.u8()?;
            if desl >= 64 || (desl == 63 && b > 1) {
                return self.erro("número grande demais");
            }
            v |= ((b & 0x7f) as u64) << desl;
            if b & 0x80 == 0 {
                return Ok(v);
            }
            desl += 7;
        }
    }

    pub fn u32(&mut self) -> R<u32> {
        let v = self.u64()?;
        u32::try_from(v).or_else(|_| self.erro("número não cabe em 32 bits"))
    }

    pub fn u16(&mut self) -> R<u16> {
        let v = self.u64()?;
        u16::try_from(v).or_else(|_| self.erro("número não cabe em 16 bits"))
    }

    pub fn usize(&mut self) -> R<usize> {
        let v = self.u64()?;
        usize::try_from(v).or_else(|_| self.erro("tamanho grande demais"))
    }

    /// Um tamanho de lista: nunca maior que os bytes que restam (cada item
    /// ocupa pelo menos um byte), para bytes estragados não pedirem memória demais.
    pub fn tamanho(&mut self) -> R<usize> {
        let n = self.usize()?;
        if n > self.restante() {
            return self.erro(format!("lista de {n} itens maior que o arquivo"));
        }
        Ok(n)
    }

    pub fn i64(&mut self) -> R<i64> {
        let v = self.u64()?;
        Ok(((v >> 1) as i64) ^ -((v & 1) as i64))
    }

    pub fn i32(&mut self) -> R<i32> {
        let v = self.i64()?;
        i32::try_from(v).or_else(|_| self.erro("número não cabe em 32 bits"))
    }

    pub fn f64(&mut self) -> R<f64> {
        let b = self.fatia(8)?;
        let mut a = [0u8; 8];
        a.copy_from_slice(b);
        Ok(f64::from_bits(u64::from_le_bytes(a)))
    }

    /// Os próximos `n` bytes, sem tamanho antes.
    pub fn fatia(&mut self, n: usize) -> R<&'a [u8]> {
        if n > self.restante() {
            return self.erro("os bytes acabaram antes do esperado");
        }
        let s = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    pub fn bytes_crus(&mut self) -> R<&'a [u8]> {
        let n = self.tamanho()?;
        self.fatia(n)
    }

    pub fn texto(&mut self) -> R<Txt> {
        let n = self.tamanho()?;
        let inicio = self.pos;
        let b = self.fatia(n)?;
        match std::str::from_utf8(b) {
            Ok(t) => Ok(Txt::from(t)),
            Err(_) => Err(ErroLeitura {
                mensagem: "texto com UTF-8 inválido".into(),
                posicao: inicio,
            }),
        }
    }

    pub fn span(&mut self) -> R<Span> {
        let inicio = self.u32()?;
        let tam = self.u32()?;
        Ok(Span {
            inicio,
            fim: inicio.wrapping_add(tam),
        })
    }

    pub fn opcao_span(&mut self) -> R<Option<Span>> {
        Ok(if self.bool()? {
            Some(self.span()?)
        } else {
            None
        })
    }

    pub fn opcao_u32(&mut self) -> R<Option<u32>> {
        Ok(if self.bool()? {
            Some(self.u32()?)
        } else {
            None
        })
    }

    pub fn textos(&mut self) -> R<Vec<Txt>> {
        let n = self.tamanho()?;
        (0..n).map(|_| self.texto()).collect()
    }

    pub fn u32s(&mut self) -> R<Vec<u32>> {
        let n = self.tamanho()?;
        (0..n).map(|_| self.u32()).collect()
    }
}

/// Liga cada instrução a um número e diz como gravar e ler os operandos.
/// Os nomes depois dos dois pontos são os métodos de [`Escritor`] e
/// [`Leitor`] usados para cada operando.
macro_rules! codec_ops {
    ($( $tag:literal => $var:ident $( ( $($campo:ident : $t:ident),* ) )? ; )*) => {
        /// Grava uma instrução.
        pub fn gravar_op(e: &mut Escritor, op: &Op) {
            match *op {
                $( Op::$var $( ( $($campo),* ) )? => {
                    e.u8($tag);
                    $( $( e.$t($campo); )* )?
                } )*
            }
        }

        /// Lê uma instrução.
        pub fn ler_op(l: &mut Leitor) -> R<Op> {
            let tag = l.u8()?;
            Ok(match tag {
                $( $tag => Op::$var $( ( $( l.$t()? ),* ) )?, )*
                t => return l.erro(format!("instrução desconhecida: {t}")),
            })
        }
    };
}

codec_ops! {
    0 => Const(a: u32);
    1 => Nulo;
    2 => Verdadeiro;
    3 => Falso;
    4 => Ausente;
    5 => CarregaLocal(a: u16);
    6 => GuardaLocal(a: u16);
    7 => CarregaGlobal(a: u32);
    8 => GuardaGlobal(a: u32);
    9 => NovaCelula(a: u16);
    10 => EmCelula(a: u16);
    11 => CarregaCelula(a: u16);
    12 => GuardaCelula(a: u16);
    13 => CarregaCaptura(a: u16);
    14 => GuardaCaptura(a: u16);
    15 => Nativa(a: u32);
    16 => Pop;
    17 => Dup;
    18 => Dup2;
    19 => Soma;
    20 => Sub;
    21 => Mul;
    22 => Div;
    23 => DivInt;
    24 => Resto;
    25 => Pot;
    26 => BitE;
    27 => BitOu;
    28 => BitXou;
    29 => DeslEsq;
    30 => DeslDir;
    31 => Neg;
    32 => Nao;
    33 => BitNao;
    34 => Igual;
    35 => Diferente;
    36 => Menor;
    37 => MenorIgual;
    38 => Maior;
    39 => MaiorIgual;
    40 => Em;
    41 => Contem;
    42 => Pulo(a: u32);
    43 => PuloSeFalso(a: u32);
    44 => PuloSeVerdadeiro(a: u32);
    45 => PuloSeFalsoMantem(a: u32);
    46 => PuloSeVerdadeiroMantem(a: u32);
    47 => PuloSeNaoNulo(a: u32);
    48 => NovoVetor(a: u32);
    49 => NovoDicionario(a: u32);
    50 => NovaTupla(a: u32);
    51 => NovoIntervalo(a: bool);
    52 => NovoIntervaloPasso(a: bool);
    53 => Indice;
    54 => GuardaIndice;
    55 => CampoTupla(a: u32);
    56 => Chama(a: u8);
    57 => ChamaMetodo(a: u32, b: u8);
    58 => Closure(a: u32);
    59 => Retorna;
    60 => RetornaNulo;
    61 => SePadrao(a: u16, b: u32);
    62 => IterInicio(a: u16);
    63 => IterProximo(a: u16, b: u32);
    64 => ParaInicio(a: u16, b: u32);
    65 => ParaTesta(a: u16, b: u32);
    66 => ParaIncr(a: u16);
    67 => Interpolar(a: u32);
    68 => Formatar(a: u8);
    69 => ParaReal;
    70 => Desembrulhar;
    71 => Assercao(a: bool);
    72 => TipoDe;
    73 => EntreInclusivo;
    74 => EntreExclusivo;
    75 => DefineClasse(a: u32);
    76 => ObtemNome(a: u32);
    77 => GuardaNome(a: u32);
    78 => ChamaMetodoNome(a: u32, b: u8);
    79 => ChamaSuper(a: u32, b: u8);
    80 => CampoObjeto(a: u16);
    81 => TestaVariante(a: u16);
    82 => EClasse(a: u32);
    83 => EhTipo(a: u8);
    84 => Tente(a: u32);
    85 => FimTente;
    86 => Falhar;
    87 => Relancar;
    88 => NovoConjunto(a: u32);
    89 => Memorizar;
    90 => ContaTroca;
    91 => Fatia;
    92 => Desestruturar(a: u32, b: bool);
    93 => TestaTamanho(a: u32, b: u8);
    94 => ElementoSeq(a: i32);
    95 => RestoVetor(a: u32, b: u32);
    96 => ImportarModulo;
    97 => ChamaConstrutor(a: u32, b: u8);
    98 => ConfereFaixa(a: u8, b: u8);
    99 => Espalha;
    100 => Gerador;
    101 => Produzir;
}

fn gravar_constante(e: &mut Escritor, c: &Constante) {
    match c {
        Constante::Inteiro(n) => {
            e.u8(0);
            e.i64(*n);
        }
        Constante::Real(r) => {
            e.u8(1);
            e.f64(*r);
        }
        Constante::Texto(t) => {
            e.u8(2);
            e.texto(t);
        }
        Constante::Caractere(c) => {
            e.u8(3);
            e.u32(*c as u32);
        }
    }
}

fn ler_constante(l: &mut Leitor) -> R<Constante> {
    Ok(match l.u8()? {
        0 => Constante::Inteiro(l.i64()?),
        1 => Constante::Real(l.f64()?),
        2 => Constante::Texto(l.texto()?),
        3 => {
            let n = l.u32()?;
            match char::from_u32(n) {
                Some(c) => Constante::Caractere(c),
                None => return l.erro(format!("caractere inválido: {n}")),
            }
        }
        t => return l.erro(format!("constante desconhecida: {t}")),
    })
}

/// Pares de um nome com uma lista de nomes (variantes, decoradores dos membros).
type Pares = Vec<(Txt, Vec<Txt>)>;

fn gravar_pares_textos(e: &mut Escritor, v: &Pares) {
    e.usize(v.len());
    for (n, l) in v {
        e.texto(n);
        e.textos(l);
    }
}

fn ler_pares_textos(l: &mut Leitor) -> R<Pares> {
    let n = l.tamanho()?;
    (0..n).map(|_| Ok((l.texto()?, l.textos()?))).collect()
}

fn gravar_classe(e: &mut Escritor, c: &ClasseDesc) {
    e.texto(&c.nome);
    e.u32(c.global);
    e.u8(c.tipo);
    e.opcao_u32(c.pai);
    e.u32s(&c.interfaces);
    e.u32s(&c.mesclas);
    e.textos(&c.campos);
    e.textos(&c.estaticos);
    gravar_pares_textos(e, &c.variantes);
    e.bool(c.abstrata);
    e.bool(c.eh_erro);
    e.textos(&c.decoradores);
    gravar_pares_textos(e, &c.decoradores_membros);
    e.usize(c.metodos.len());
    for (n, estatico) in &c.metodos {
        e.texto(n);
        e.bool(*estatico);
    }
    e.bool(c.tem_iniciar);
    e.usize(c.restritos.len());
    for (n, r) in &c.restritos {
        e.texto(n);
        e.u8(*r);
    }
    e.textos(&c.reais);
}

fn ler_classe(l: &mut Leitor) -> R<ClasseDesc> {
    Ok(ClasseDesc {
        nome: l.texto()?,
        global: l.u32()?,
        tipo: l.u8()?,
        pai: l.opcao_u32()?,
        interfaces: l.u32s()?,
        mesclas: l.u32s()?,
        campos: l.textos()?,
        estaticos: l.textos()?,
        variantes: ler_pares_textos(l)?,
        abstrata: l.bool()?,
        eh_erro: l.bool()?,
        decoradores: l.textos()?,
        decoradores_membros: ler_pares_textos(l)?,
        metodos: {
            let n = l.tamanho()?;
            (0..n)
                .map(|_| Ok((l.texto()?, l.bool()?)))
                .collect::<R<_>>()?
        },
        tem_iniciar: l.bool()?,
        restritos: {
            let n = l.tamanho()?;
            (0..n)
                .map(|_| Ok((l.texto()?, l.u8()?)))
                .collect::<R<_>>()?
        },
        reais: l.textos()?,
    })
}

/// Grava uma função e as funções internas dela.
pub fn gravar_proto(e: &mut Escritor, p: &Proto) {
    e.texto(&p.nome);
    e.u16(p.aridade);
    e.u16(p.obrigatorios);
    e.bool(p.variadico);
    e.u16(p.nlocais);
    e.usize(p.codigo.len());
    for op in &p.codigo {
        gravar_op(e, op);
    }
    e.usize(p.spans.len());
    for s in &p.spans {
        e.span(*s);
    }
    e.usize(p.constantes.len());
    for c in &p.constantes {
        gravar_constante(e, c);
    }
    e.usize(p.protos.len());
    for f in &p.protos {
        gravar_proto(e, f);
    }
    e.usize(p.capturas.len());
    for c in &p.capturas {
        e.bool(c.local);
        e.u16(c.indice);
    }
    e.textos(&p.nomes_locais);
    e.usize(p.classes.len());
    for c in &p.classes {
        gravar_classe(e, c);
    }
    e.usize(p.marcas.len());
    for m in &p.marcas {
        e.opcao_span(*m);
    }
    e.opcao_span(p.proxima_marca);
    e.usize(p.vida.len());
    for &(a, b) in &p.vida {
        e.u32(a);
        e.u32(b);
    }
    e.opcao_u32(p.classe);
    e.u32s(&p.dinamicos);
    e.u64(p.reais);
}

/// Limite de funções aninhadas na leitura (bytes estragados não estouram a pilha).
const PROFUNDIDADE_MAXIMA: u32 = 500;

/// Lê uma função gravada por [`gravar_proto`].
pub fn ler_proto(l: &mut Leitor) -> R<Proto> {
    ler_proto_em(l, 0)
}

fn ler_proto_em(l: &mut Leitor, profundidade: u32) -> R<Proto> {
    if profundidade > PROFUNDIDADE_MAXIMA {
        return l.erro("funções aninhadas demais");
    }
    let nome = l.texto()?;
    let aridade = l.u16()?;
    let obrigatorios = l.u16()?;
    let variadico = l.bool()?;
    let nlocais = l.u16()?;
    let n = l.tamanho()?;
    let codigo = (0..n).map(|_| ler_op(l)).collect::<R<Vec<_>>>()?;
    let n = l.tamanho()?;
    let spans = (0..n).map(|_| l.span()).collect::<R<Vec<_>>>()?;
    let n = l.tamanho()?;
    let constantes = (0..n).map(|_| ler_constante(l)).collect::<R<Vec<_>>>()?;
    let n = l.tamanho()?;
    let protos = (0..n)
        .map(|_| ler_proto_em(l, profundidade + 1).map(Rc::new))
        .collect::<R<Vec<_>>>()?;
    let n = l.tamanho()?;
    let capturas = (0..n)
        .map(|_| {
            Ok(Captura {
                local: l.bool()?,
                indice: l.u16()?,
            })
        })
        .collect::<R<Vec<_>>>()?;
    let nomes_locais = l.textos()?;
    let n = l.tamanho()?;
    let classes = (0..n)
        .map(|_| ler_classe(l).map(Rc::new))
        .collect::<R<Vec<_>>>()?;
    let n = l.tamanho()?;
    let marcas = (0..n).map(|_| l.opcao_span()).collect::<R<Vec<_>>>()?;
    let proxima_marca = l.opcao_span()?;
    let n = l.tamanho()?;
    let vida = (0..n)
        .map(|_| Ok((l.u32()?, l.u32()?)))
        .collect::<R<Vec<_>>>()?;
    let classe = l.opcao_u32()?;
    let dinamicos = l.u32s()?;
    let reais = l.u64()?;
    let p = Proto {
        nome,
        aridade,
        obrigatorios,
        variadico,
        nlocais,
        codigo,
        spans,
        constantes,
        protos,
        capturas,
        nomes_locais,
        classes,
        marcas,
        proxima_marca,
        vida,
        classe,
        dinamicos,
        reais,
        rapido: Default::default(),
    };
    conferir(&p, l)?;
    Ok(p)
}

/// Confere o que a máquina supõe sem conferir de novo durante a execução:
/// índices de constantes, funções internas, classes e destinos de saltos.
fn conferir(p: &Proto, l: &Leitor) -> R<()> {
    let n = p.codigo.len();
    if p.spans.len() != n || p.marcas.len() != n {
        return l.erro(format!(
            "a função {} tem {} instruções mas {} posições",
            p.nome,
            n,
            p.spans.len().min(p.marcas.len())
        ));
    }
    let ruim = |o: &Op| -> bool {
        let salto = |d: u32| d as usize > n;
        match *o {
            Op::Const(c)
            | Op::ObtemNome(c)
            | Op::GuardaNome(c)
            | Op::ChamaMetodoNome(c, _)
            | Op::ChamaSuper(c, _)
            | Op::ChamaConstrutor(c, _) => c as usize >= p.constantes.len(),
            Op::Closure(f) => f as usize >= p.protos.len(),
            Op::DefineClasse(c) => c as usize >= p.classes.len(),
            Op::Pulo(d)
            | Op::PuloSeFalso(d)
            | Op::PuloSeVerdadeiro(d)
            | Op::PuloSeFalsoMantem(d)
            | Op::PuloSeVerdadeiroMantem(d)
            | Op::PuloSeNaoNulo(d)
            | Op::Tente(d) => salto(d),
            Op::SePadrao(s, d)
            | Op::IterProximo(s, d)
            | Op::ParaInicio(s, d)
            | Op::ParaTesta(s, d) => salto(d) || s >= p.nlocais,
            Op::CarregaLocal(s)
            | Op::GuardaLocal(s)
            | Op::NovaCelula(s)
            | Op::EmCelula(s)
            | Op::CarregaCelula(s)
            | Op::GuardaCelula(s)
            | Op::IterInicio(s)
            | Op::ParaIncr(s) => s >= p.nlocais,
            Op::CarregaCaptura(c) | Op::GuardaCaptura(c) => c as usize >= p.capturas.len(),
            Op::ConfereFaixa(l, _) => gandr_diagnosticos::numeros::Largura::do_codigo(l).is_none(),
            _ => false,
        }
    };
    if let Some((i, o)) = p.codigo.iter().enumerate().find(|(_, o)| ruim(o)) {
        return l.erro(format!(
            "a instrução {i} da função {} ({o:?}) aponta para fora",
            p.nome
        ));
    }
    Ok(())
}

/// O bytecode de uma função (e das internas) em bytes, com assinatura e versão.
pub fn serializar(p: &Proto) -> Vec<u8> {
    let mut e = Escritor::novo();
    e.bytes.extend_from_slice(MAGICA);
    e.bytes.extend_from_slice(&VERSAO_FORMATO.to_le_bytes());
    gravar_proto(&mut e, p);
    e.bytes
}

/// Lê o que [`serializar`] gravou.
pub fn desserializar(bytes: &[u8]) -> R<Rc<Proto>> {
    let mut l = Leitor::novo(bytes);
    ler_cabecalho(&mut l)?;
    let p = ler_proto(&mut l)?;
    if l.restante() != 0 {
        return l.erro("sobraram bytes depois do bytecode");
    }
    Ok(Rc::new(p))
}

/// Confere a assinatura e a versão no começo do bytecode gravado.
pub fn ler_cabecalho(l: &mut Leitor) -> R<()> {
    if l.fatia(4).ok() != Some(&MAGICA[..]) {
        return Err(ErroLeitura {
            mensagem: "não é bytecode do Gandr (assinatura errada)".into(),
            posicao: 0,
        });
    }
    let v = l.fatia(4)?;
    let v = u32::from_le_bytes([v[0], v[1], v[2], v[3]]);
    if v != VERSAO_FORMATO {
        return l.erro(format!(
            "bytecode na versão {v} do formato; este gandr lê a versão {VERSAO_FORMATO}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::desmontar;

    fn exemplo() -> Proto {
        let mut p = Proto {
            nome: "principal".into(),
            nlocais: 2,
            nomes_locais: vec!["a".into(), "b".into()],
            vida: vec![(0, 3), (u32::MAX, u32::MAX)],
            classe: Some(7),
            dinamicos: vec![1],
            reais: 1 | 1 << 63,
            ..Default::default()
        };
        let c = p.constante(Constante::Real(-0.0));
        let t = p.constante(Constante::Texto("olá, ação".into()));
        let k = p.constante(Constante::Caractere('ç'));
        let i = p.constante(Constante::Inteiro(i64::MIN));
        p.proxima_marca = Some(Span::new(1, 4));
        p.emitir(Op::Const(c), Span::new(1, 4));
        p.emitir(Op::Const(t), Span::new(5, 9));
        p.emitir(Op::Const(k), Span::new(5, 9));
        p.emitir(Op::Const(i), Span::new(0, 0));
        p.emitir(Op::ElementoSeq(-3), Span::new(2, 2));
        p.emitir(Op::Desestruturar(4, true), Span::new(2, 3));
        p.emitir(Op::SePadrao(1, 0), Span::new(2, 3));
        p.emitir(Op::Pulo(7), Span::new(2, 3));
        let interna = Proto {
            nome: "f".into(),
            aridade: 1,
            obrigatorios: 1,
            variadico: true,
            capturas: vec![Captura {
                local: true,
                indice: 3,
            }],
            ..Default::default()
        };
        p.protos.push(Rc::new(interna));
        p.classes.push(Rc::new(ClasseDesc {
            nome: "Ponto".into(),
            global: 3,
            tipo: 2,
            pai: Some(1),
            interfaces: vec![4, 5],
            campos: vec!["x".into(), "y".into()],
            variantes: vec![("A".into(), vec!["v".into()])],
            decoradores_membros: vec![("m".into(), vec!["@d".into()])],
            metodos: vec![("m".into(), true)],
            tem_iniciar: true,
            restritos: vec![("y".into(), 2)],
            reais: vec!["x".into()],
            ..Default::default()
        }));
        p.emitir(Op::Closure(0), Span::new(9, 12));
        p.emitir(Op::DefineClasse(0), Span::new(9, 12));
        p
    }

    #[test]
    fn ida_e_volta() {
        let p = exemplo();
        let b = serializar(&p);
        let q = desserializar(&b).unwrap();
        assert_eq!(serializar(&q), b);
        let nn = |i: u32| format!("n{i}");
        let nm = |i: u32| format!("m{i}");
        assert_eq!(desmontar(&p, &nn, &nm), desmontar(&q, &nn, &nm));
        assert_eq!(q.vida, p.vida);
        assert_eq!(q.marcas, p.marcas);
        assert_eq!(q.classes[0].restritos, p.classes[0].restritos);
        assert_eq!(q.classes[0].reais, p.classes[0].reais);
        assert_eq!(q.reais, p.reais);
        assert!(
            matches!(q.constantes[0], Constante::Real(r) if r.to_bits() == (-0.0f64).to_bits())
        );
    }

    #[test]
    fn numeros_nas_bordas() {
        let mut e = Escritor::novo();
        for v in [0i64, 1, -1, i64::MAX, i64::MIN, 63, -64, 64] {
            e.i64(v);
        }
        e.u64(u64::MAX);
        let mut l = Leitor::novo(&e.bytes);
        for v in [0i64, 1, -1, i64::MAX, i64::MIN, 63, -64, 64] {
            assert_eq!(l.i64().unwrap(), v);
        }
        assert_eq!(l.u64().unwrap(), u64::MAX);
        assert_eq!(l.restante(), 0);
    }

    #[test]
    fn bytes_estragados_dao_erro() {
        let b = serializar(&exemplo());
        assert!(desserializar(&b[..b.len() - 1]).is_err());
        assert!(desserializar(b"XXXX").is_err());
        let mut versao = b.clone();
        versao[4] = 99;
        let e = desserializar(&versao).unwrap_err();
        assert!(e.mensagem.contains("versão 99"), "{e}");
        // nenhum corte nem byte trocado derruba a leitura
        for i in 8..b.len() {
            let _ = desserializar(&b[..i]);
            let mut t = b.clone();
            t[i] ^= 0xff;
            let _ = desserializar(&t);
        }
    }

    #[test]
    fn salto_para_fora_e_recusado() {
        let mut p = Proto::default();
        p.emitir(Op::Pulo(50), Span::default());
        let e = desserializar(&serializar(&p)).unwrap_err();
        assert!(e.mensagem.contains("aponta para fora"), "{e}");
    }
}
