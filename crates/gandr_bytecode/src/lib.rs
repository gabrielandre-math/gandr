//! Bytecode do Gandr.
//!
//! A máquina virtual é de pilha: as instruções tiram operandos do topo e
//! empilham o resultado. As variáveis locais vivem em posições fixas do quadro
//! da função (`CarregaLocal`/`GuardaLocal`), as globais numa tabela da VM.
//! Variáveis capturadas por funções internas vivem numa célula compartilhada.
//!
//! Os saltos usam o endereço absoluto da instrução de destino.

use gandr_diagnosticos::Span;
use std::fmt::Write as _;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub enum Constante {
    Inteiro(i64),
    Real(f64),
    Texto(Rc<str>),
    Caractere(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    // valores
    Const(u32),
    Nulo,
    Verdadeiro,
    Falso,
    /// Argumento não informado; a função usa o valor padrão do parâmetro.
    Ausente,
    // variáveis
    CarregaLocal(u16),
    GuardaLocal(u16),
    CarregaGlobal(u32),
    GuardaGlobal(u32),
    /// Coloca uma célula nova (com nulo) na posição local.
    NovaCelula(u16),
    /// Troca o valor da posição local por uma célula que o contém.
    EmCelula(u16),
    CarregaCelula(u16),
    GuardaCelula(u16),
    CarregaCaptura(u16),
    GuardaCaptura(u16),
    /// Empilha uma função da biblioteca padrão.
    Nativa(u32),
    Pop,
    Dup,
    /// Duplica os dois valores do topo (para `v[i] += x`).
    Dup2,
    // aritmética
    Soma,
    Sub,
    Mul,
    Div,
    DivInt,
    Resto,
    Pot,
    BitE,
    BitOu,
    BitXou,
    DeslEsq,
    DeslDir,
    Neg,
    Nao,
    BitNao,
    // comparação
    Igual,
    Diferente,
    Menor,
    MenorIgual,
    Maior,
    MaiorIgual,
    /// item, coleção -> lógico
    Em,
    /// coleção, item -> lógico
    Contem,
    // saltos
    Pulo(u32),
    PuloSeFalso(u32),
    PuloSeVerdadeiro(u32),
    /// Salta mantendo o valor se for falso; senão o descarta (`e`).
    PuloSeFalsoMantem(u32),
    /// Salta mantendo o valor se for verdadeiro; senão o descarta (`ou`).
    PuloSeVerdadeiroMantem(u32),
    /// Salta mantendo o valor se não for nulo; senão o descarta (`??`).
    PuloSeNaoNulo(u32),
    // estruturas
    NovoVetor(u32),
    NovoDicionario(u32),
    NovaTupla(u32),
    NovoIntervalo(bool),
    Indice,
    /// coleção, índice, valor -> (nada)
    GuardaIndice,
    CampoTupla(u32),
    // funções
    Chama(u8),
    ChamaMetodo(u32, u8),
    Closure(u32),
    Retorna,
    RetornaNulo,
    /// Se a posição local recebeu `Ausente`, segue para calcular o padrão;
    /// senão salta.
    SePadrao(u16, u32),
    // laços
    /// Transforma o topo num iterador e o guarda na posição local.
    IterInicio(u16),
    /// Empilha o próximo elemento do iterador da posição, ou salta no fim.
    IterProximo(u16, u32),
    /// Laço numérico: contador em `p`, fim em `p+1`, passo em `p+2`.
    /// Confere o passo e salta se o laço não deve executar.
    ParaInicio(u16, u32),
    /// Salta se o contador passou do fim.
    ParaTesta(u16, u32),
    ParaIncr(u16),
    // diversos
    Interpolar(u32),
    /// Formata o número do topo com N casas, com vírgula decimal.
    Formatar(u8),
    ParaReal,
    Desembrulhar,
    /// Com mensagem (true) ou sem.
    Assercao(bool),
    TipoDe,
    /// `escolha` com intervalo: valor, início, fim -> lógico.
    EntreInclusivo,
    EntreExclusivo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Captura {
    /// true: posição local da função que cria a closure; false: captura dela.
    pub local: bool,
    pub indice: u16,
}

#[derive(Debug, Default)]
pub struct Proto {
    pub nome: Rc<str>,
    pub aridade: u16,
    /// Parâmetros iniciais sem valor padrão.
    pub obrigatorios: u16,
    pub nlocais: u16,
    pub codigo: Vec<Op>,
    pub spans: Vec<Span>,
    pub constantes: Vec<Constante>,
    pub protos: Vec<Rc<Proto>>,
    pub capturas: Vec<Captura>,
    /// Nomes das posições locais (para o desmontador e mensagens).
    pub nomes_locais: Vec<Rc<str>>,
}

impl Proto {
    pub fn emitir(&mut self, op: Op, span: Span) -> usize {
        self.codigo.push(op);
        self.spans.push(span);
        self.codigo.len() - 1
    }

    pub fn constante(&mut self, c: Constante) -> u32 {
        if let Some(i) = self.constantes.iter().position(|x| match (x, &c) {
            (Constante::Real(a), Constante::Real(b)) => a.to_bits() == b.to_bits(),
            _ => *x == c,
        }) {
            return i as u32;
        }
        self.constantes.push(c);
        self.constantes.len() as u32 - 1
    }

    /// Corrige o destino de um salto já emitido.
    pub fn remendar(&mut self, pos: usize, destino: usize) {
        let d = destino as u32;
        self.codigo[pos] = match self.codigo[pos] {
            Op::Pulo(_) => Op::Pulo(d),
            Op::PuloSeFalso(_) => Op::PuloSeFalso(d),
            Op::PuloSeVerdadeiro(_) => Op::PuloSeVerdadeiro(d),
            Op::PuloSeFalsoMantem(_) => Op::PuloSeFalsoMantem(d),
            Op::PuloSeVerdadeiroMantem(_) => Op::PuloSeVerdadeiroMantem(d),
            Op::PuloSeNaoNulo(_) => Op::PuloSeNaoNulo(d),
            Op::SePadrao(s, _) => Op::SePadrao(s, d),
            Op::IterProximo(s, _) => Op::IterProximo(s, d),
            Op::ParaInicio(s, _) => Op::ParaInicio(s, d),
            Op::ParaTesta(s, _) => Op::ParaTesta(s, d),
            op => panic!("remendar: {op:?} não é salto"),
        };
    }

    pub fn aqui(&self) -> usize {
        self.codigo.len()
    }
}

fn nome_op(op: &Op) -> (&'static str, String) {
    use Op::*;
    let s = |x: &str| x.to_string();
    match *op {
        Const(i) => ("CONST", format!("#{i}")),
        Nulo => ("NULO", s("")),
        Verdadeiro => ("VERDADEIRO", s("")),
        Falso => ("FALSO", s("")),
        Ausente => ("AUSENTE", s("")),
        CarregaLocal(i) => ("CARREGA_LOCAL", format!("{i}")),
        GuardaLocal(i) => ("GUARDA_LOCAL", format!("{i}")),
        CarregaGlobal(i) => ("CARREGA_GLOBAL", format!("{i}")),
        GuardaGlobal(i) => ("GUARDA_GLOBAL", format!("{i}")),
        NovaCelula(i) => ("NOVA_CELULA", format!("{i}")),
        EmCelula(i) => ("EM_CELULA", format!("{i}")),
        CarregaCelula(i) => ("CARREGA_CELULA", format!("{i}")),
        GuardaCelula(i) => ("GUARDA_CELULA", format!("{i}")),
        CarregaCaptura(i) => ("CARREGA_CAPTURA", format!("{i}")),
        GuardaCaptura(i) => ("GUARDA_CAPTURA", format!("{i}")),
        Nativa(i) => ("NATIVA", format!("{i}")),
        Pop => ("DESCARTA", s("")),
        Dup => ("DUPLICA", s("")),
        Dup2 => ("DUPLICA_2", s("")),
        Soma => ("SOMA", s("")),
        Sub => ("SUBTRAI", s("")),
        Mul => ("MULTIPLICA", s("")),
        Div => ("DIVIDE", s("")),
        DivInt => ("DIVIDE_INTEIRO", s("")),
        Resto => ("RESTO", s("")),
        Pot => ("POTENCIA", s("")),
        BitE => ("BIT_E", s("")),
        BitOu => ("BIT_OU", s("")),
        BitXou => ("BIT_XOU", s("")),
        DeslEsq => ("DESLOCA_ESQ", s("")),
        DeslDir => ("DESLOCA_DIR", s("")),
        Neg => ("NEGA", s("")),
        Nao => ("NAO", s("")),
        BitNao => ("BIT_NAO", s("")),
        Igual => ("IGUAL", s("")),
        Diferente => ("DIFERENTE", s("")),
        Menor => ("MENOR", s("")),
        MenorIgual => ("MENOR_IGUAL", s("")),
        Maior => ("MAIOR", s("")),
        MaiorIgual => ("MAIOR_IGUAL", s("")),
        Em => ("EM", s("")),
        Contem => ("CONTEM", s("")),
        Pulo(d) => ("PULA", format!("-> {d}")),
        PuloSeFalso(d) => ("PULA_SE_FALSO", format!("-> {d}")),
        PuloSeVerdadeiro(d) => ("PULA_SE_VERDADEIRO", format!("-> {d}")),
        PuloSeFalsoMantem(d) => ("PULA_SE_FALSO_MANTEM", format!("-> {d}")),
        PuloSeVerdadeiroMantem(d) => ("PULA_SE_VERDADEIRO_MANTEM", format!("-> {d}")),
        PuloSeNaoNulo(d) => ("PULA_SE_NAO_NULO", format!("-> {d}")),
        NovoVetor(n) => ("NOVO_VETOR", format!("{n}")),
        NovoDicionario(n) => ("NOVO_DICIONARIO", format!("{n}")),
        NovaTupla(n) => ("NOVA_TUPLA", format!("{n}")),
        NovoIntervalo(inc) => (
            "NOVO_INTERVALO",
            s(if inc { "inclusivo" } else { "exclusivo" }),
        ),
        Indice => ("INDICE", s("")),
        GuardaIndice => ("GUARDA_INDICE", s("")),
        CampoTupla(i) => ("CAMPO_TUPLA", format!("{i}")),
        Chama(n) => ("CHAMA", format!("{n}")),
        ChamaMetodo(m, n) => ("CHAMA_METODO", format!("m{m} {n}")),
        Closure(p) => ("CLOSURE", format!("função {p}")),
        Retorna => ("RETORNA", s("")),
        RetornaNulo => ("RETORNA_NULO", s("")),
        SePadrao(l, d) => ("SE_PADRAO", format!("{l} -> {d}")),
        IterInicio(l) => ("ITER_INICIO", format!("{l}")),
        IterProximo(l, d) => ("ITER_PROXIMO", format!("{l} -> {d}")),
        ParaInicio(l, d) => ("PARA_INICIO", format!("{l} -> {d}")),
        ParaTesta(l, d) => ("PARA_TESTA", format!("{l} -> {d}")),
        ParaIncr(l) => ("PARA_INCREMENTA", format!("{l}")),
        Interpolar(n) => ("INTERPOLA", format!("{n}")),
        Formatar(c) => ("FORMATA", format!("{c} casas")),
        ParaReal => ("PARA_REAL", s("")),
        Desembrulhar => ("DESEMBRULHA", s("")),
        Assercao(m) => ("ASSERCAO", s(if m { "com mensagem" } else { "" })),
        TipoDe => ("TIPO_DE", s("")),
        EntreInclusivo => ("ENTRE_INCLUSIVO", s("")),
        EntreExclusivo => ("ENTRE_EXCLUSIVO", s("")),
    }
}

/// Texto legível do bytecode de uma função e das funções internas.
pub fn desmontar(
    p: &Proto,
    nome_nativa: &dyn Fn(u32) -> String,
    nome_metodo: &dyn Fn(u32) -> String,
) -> String {
    let mut s = String::new();
    desmontar_em(&mut s, p, nome_nativa, nome_metodo);
    s
}

fn desmontar_em(s: &mut String, p: &Proto, nn: &dyn Fn(u32) -> String, nm: &dyn Fn(u32) -> String) {
    let _ = writeln!(
        s,
        "== função {} (parâmetros: {}, locais: {}) ==",
        p.nome, p.aridade, p.nlocais
    );
    for (i, op) in p.codigo.iter().enumerate() {
        let (nome, arg) = nome_op(op);
        let comentario = match *op {
            Op::Const(c) => match &p.constantes[c as usize] {
                Constante::Inteiro(n) => n.to_string(),
                Constante::Real(r) => format!("{r:?}"),
                Constante::Texto(t) => format!("{t:?}"),
                Constante::Caractere(c) => format!("`{c}`"),
            },
            Op::CarregaLocal(l)
            | Op::GuardaLocal(l)
            | Op::NovaCelula(l)
            | Op::EmCelula(l)
            | Op::CarregaCelula(l)
            | Op::GuardaCelula(l) => p
                .nomes_locais
                .get(l as usize)
                .map(|n| n.to_string())
                .unwrap_or_default(),
            Op::Nativa(n) => nn(n),
            Op::ChamaMetodo(m, _) => nm(m),
            Op::Closure(f) => p.protos[f as usize].nome.to_string(),
            _ => String::new(),
        };
        if comentario.is_empty() {
            let _ = writeln!(s, "{i:5}  {nome:<26} {arg}");
        } else {
            let _ = writeln!(s, "{i:5}  {nome:<26} {arg:<12} ; {comentario}");
        }
    }
    for f in &p.protos {
        s.push('\n');
        desmontar_em(s, f, nn, nm);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn constantes_nao_se_repetem() {
        let mut p = Proto::default();
        let a = p.constante(Constante::Inteiro(1));
        let b = p.constante(Constante::Inteiro(1));
        let c = p.constante(Constante::Real(1.0));
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn desmonta_em_portugues() {
        let mut p = Proto {
            nome: "principal".into(),
            ..Default::default()
        };
        let c = p.constante(Constante::Texto("oi".into()));
        p.emitir(Op::Nativa(0), Span::default());
        p.emitir(Op::Const(c), Span::default());
        p.emitir(Op::Chama(1), Span::default());
        let t = desmontar(&p, &|_| "escreva".into(), &|_| String::new());
        assert!(t.contains("CHAMA"));
        assert!(t.contains("\"oi\""));
        assert!(t.contains("escreva"));
    }
}
