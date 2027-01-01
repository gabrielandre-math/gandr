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

pub mod rapido;
pub mod registros;
pub mod serial;
pub mod txt;

pub use txt::Txt;

#[derive(Debug, Clone, PartialEq)]
pub enum Constante {
    Inteiro(i64),
    Real(f64),
    Texto(Txt),
    Caractere(char),
}

/// Bit na contagem de argumentos de uma chamada com `...lista`: a contagem
/// de verdade é a dos outros bits somada aos itens que [`Op::Espalha`] pôs na pilha.
pub const ESPALHADA: u8 = 0x80;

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
    /// início, fim, passo -> intervalo com passo (`1..10 passo 2`); o bool diz se é `..=`.
    NovoIntervaloPasso(bool),
    Indice,
    /// coleção, índice, valor -> (nada)
    GuardaIndice,
    CampoTupla(u32),
    // funções
    /// vetor -> os itens do vetor, um por vez (`f(...lista)`). A chamada
    /// seguinte leva o bit [`ESPALHADA`] na contagem e soma os itens a ela.
    Espalha,
    Chama(u8),
    ChamaMetodo(u32, u8),
    Closure(u32),
    Retorna,
    RetornaNulo,
    /// Primeira instrução de um gerador (função com `produzir`): chamar a
    /// função cria o gerador em vez de rodar o corpo. Rodando, não faz nada.
    Gerador,
    /// valor -> (nada): entrega o valor a quem pediu o próximo item e pausa
    /// o gerador logo depois desta instrução.
    Produzir,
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
    /// Cria a classe descrita em `classes[i]` com as closures do topo da pilha
    /// (o `iniciar`, se houver, e os métodos na ordem da descrição).
    DefineClasse(u32),
    /// objeto -> membro com o nome da constante (campo, acessor, estático, variante).
    ObtemNome(u32),
    /// objeto, valor -> (guarda no membro com o nome da constante).
    GuardaNome(u32),
    /// receptor, args... -> resultado do método com o nome da constante.
    ChamaMetodoNome(u32, u8),
    /// classe mãe, isto, args... -> resultado da versão da mãe.
    ChamaSuper(u32, u8),
    /// classe, args... -> objeto criado pela versão do construtor com o nome
    /// da constante (construtor sobrecarregado: `construtor(real)`).
    ChamaConstrutor(u32, u8),
    /// valor -> o mesmo valor, depois de conferir que ele cabe no tipo com
    /// tamanho (`int`, `byte`, `float`...) de código `a` (ver
    /// `gandr_diagnosticos::numeros::Largura`). Com profundidade `b` maior que
    /// zero o valor é um vetor e todos os elementos são conferidos.
    ConfereFaixa(u8, u8),
    /// objeto -> campo pela posição (campos de variantes no `escolha`).
    CampoObjeto(u16),
    /// valor -> lógico: é a variante de número `n`?
    TestaVariante(u16),
    /// valor -> lógico: é objeto da classe guardada na global (ou de uma filha)?
    EClasse(u32),
    /// valor -> lógico: é do tipo primitivo de código `n`?
    EhTipo(u8),
    /// Começa um `tente`: um erro desvia para o destino com o erro na pilha.
    Tente(u32),
    /// Fim da parte protegida do `tente`.
    FimTente,
    /// erro ou texto -> (falha com ele).
    Falhar,
    /// erro -> (falha de novo com o mesmo erro).
    Relancar,
    /// itens... -> conjunto
    NovoConjunto(u32),
    /// função -> a mesma função, lembrando os resultados (`@memorizar`).
    Memorizar,
    /// Conta uma troca de dois elementos de um vetor (`v[i], v[j] = v[j], v[i]`),
    /// para `medir` e `contar operações`. Não mexe na pilha.
    ContaTroca,
    /// coleção, início, fim, passo -> fatia (`v[i:j:k]`; nulo onde o limite foi omitido).
    Fatia,
    /// vetor -> [resto] elemento(n-1) ... elemento0 (`var [a, b, ...resto] = v`).
    /// Sem resto, o vetor precisa ter exatamente n elementos; com resto, pelo menos n.
    Desestruturar(u32, bool),
    /// valor -> lógico: tem o tamanho pedido? Tipo 0: vetor com exatamente
    /// `n` elementos; 1: vetor com pelo menos `n`; 2: tupla com `n` elementos.
    TestaTamanho(u32, u8),
    /// vetor -> elemento na posição (negativa: contada do fim; -1 é o último).
    ElementoSeq(i32),
    /// vetor -> novo vetor sem os `a` primeiros e os `b` últimos elementos.
    RestoVetor(u32, u32),
    /// chave do módulo -> objeto com os nomes que ele exporta (`importar("nome")`).
    /// O topo do módulo roda na primeira vez.
    ImportarModulo,
}

/// Descrição de uma classe para `DefineClasse`.
#[derive(Debug, Default)]
pub struct ClasseDesc {
    pub nome: Txt,
    pub global: u32,
    /// 0 classe, 1 interface, 2 registro, 3 enumeração, 4 mescla.
    pub tipo: u8,
    pub pai: Option<u32>,
    pub interfaces: Vec<u32>,
    pub mesclas: Vec<u32>,
    /// Campos de instância declarados na própria classe.
    pub campos: Vec<Txt>,
    pub estaticos: Vec<Txt>,
    pub variantes: Vec<(Txt, Vec<Txt>)>,
    pub abstrata: bool,
    pub eh_erro: bool,
    pub decoradores: Vec<Txt>,
    pub decoradores_membros: Vec<(Txt, Vec<Txt>)>,
    /// Métodos na ordem das closures na pilha: (nome, estático).
    pub metodos: Vec<(Txt, bool)>,
    /// Há uma closure que dá os valores iniciais dos campos (vem antes dos métodos).
    pub tem_iniciar: bool,
    /// Membros declarados na própria classe que não são públicos:
    /// (nome, 1 protegido ou 2 privado). A máquina confere quando o valor
    /// tem tipo `qualquer` e o verificador não pôde conferir.
    pub restritos: Vec<(Txt, u8)>,
    /// Campos (de instância e estáticos) declarados `real` na própria classe.
    pub reais: Vec<Txt>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Captura {
    /// true: posição local da função que cria a closure; false: captura dela.
    pub local: bool,
    pub indice: u16,
}

#[derive(Debug, Default)]
pub struct Proto {
    pub nome: Txt,
    pub aridade: u16,
    /// Parâmetros iniciais sem valor padrão.
    pub obrigatorios: u16,
    /// O último parâmetro recebe num vetor os argumentos que sobram (`...nome`).
    pub variadico: bool,
    pub nlocais: u16,
    pub codigo: Vec<Op>,
    pub spans: Vec<Span>,
    pub constantes: Vec<Constante>,
    pub protos: Vec<Rc<Proto>>,
    pub capturas: Vec<Captura>,
    /// Nomes das posições locais (para o desmontador e mensagens).
    pub nomes_locais: Vec<Txt>,
    /// Classes criadas por `DefineClasse`.
    pub classes: Vec<Rc<ClasseDesc>>,
    /// Para cada instrução: o trecho da instrução do programa que começa nela
    /// (uma linha do código, para o rastreio, o depurador e a cobertura).
    pub marcas: Vec<Option<Span>>,
    /// A próxima instrução emitida recebe esta marca.
    pub proxima_marca: Option<Span>,
    /// Para cada posição local: de que instrução a que instrução a variável
    /// existe para quem lê o programa (`u32::MAX` no início: nunca aparece).
    pub vida: Vec<(u32, u32)>,
    /// Global da classe em cujo corpo esta função foi escrita (métodos e as
    /// funções dentro deles), para conferir `privado` e `protegido`.
    pub classe: Option<u32>,
    /// Instruções de acesso a membro (em ordem) cujo objeto tem tipo
    /// `qualquer`: só nelas a máquina confere a visibilidade.
    pub dinamicos: Vec<u32>,
    /// Parâmetros de tipo `real` (ou `real?`, ou `...real[]`), um bit por
    /// posição: o inteiro que chega ali vira real na entrada da chamada. Nas
    /// chamadas que o verificador vê ele já chega real; isto vale para as
    /// feitas por um valor sem tipo.
    pub reais: u64,
    /// Código rápido derivado de `codigo` na primeira execução (veja
    /// [`rapido`]); não faz parte do bytecode serializado.
    pub rapido: std::cell::OnceCell<rapido::Rapido>,
}

impl Proto {
    pub fn emitir(&mut self, op: Op, span: Span) -> usize {
        self.codigo.push(op);
        self.spans.push(span);
        self.marcas.push(self.proxima_marca.take());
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
            Op::Tente(_) => Op::Tente(d),
            op => panic!("remendar: {op:?} não é salto"),
        };
    }

    pub fn aqui(&self) -> usize {
        self.codigo.len()
    }

    /// O código rápido da função (derivado na primeira chamada).
    #[inline]
    pub fn rapido(&self) -> &rapido::Rapido {
        self.rapido.get_or_init(|| rapido::traduzir(self))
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
        NovoIntervaloPasso(inc) => (
            "NOVO_INTERVALO_PASSO",
            s(if inc { "inclusivo" } else { "exclusivo" }),
        ),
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
        Gerador => ("GERADOR", s("")),
        Produzir => ("PRODUZIR", s("")),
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
        DefineClasse(i) => ("DEFINE_CLASSE", format!("{i}")),
        ObtemNome(c) => ("OBTEM_MEMBRO", format!("#{c}")),
        GuardaNome(c) => ("GUARDA_MEMBRO", format!("#{c}")),
        ChamaMetodoNome(c, n) => ("CHAMA_METODO_NOME", format!("#{c} {n}")),
        ChamaSuper(c, n) => ("CHAMA_SUPER", format!("#{c} {n}")),
        ChamaConstrutor(c, n) => ("CHAMA_CONSTRUTOR", format!("#{c} {n}")),
        Espalha => ("ESPALHA", s("")),
        ConfereFaixa(l, p) => (
            "CONFERE_FAIXA",
            format!(
                "{}{}",
                gandr_diagnosticos::numeros::Largura::do_codigo(l).map_or("?", |l| l.nome()),
                "[]".repeat(p as usize)
            ),
        ),
        CampoObjeto(i) => ("CAMPO_OBJETO", format!("{i}")),
        TestaVariante(i) => ("TESTA_VARIANTE", format!("{i}")),
        EClasse(g) => ("E_CLASSE", format!("{g}")),
        EhTipo(t) => ("E_TIPO", format!("{t}")),
        Tente(d) => ("TENTE", format!("-> {d}")),
        FimTente => ("FIM_TENTE", s("")),
        Falhar => ("FALHA", s("")),
        Relancar => ("RELANCA", s("")),
        NovoConjunto(n) => ("NOVO_CONJUNTO", format!("{n}")),
        Memorizar => ("MEMORIZA", s("")),
        ContaTroca => ("CONTA_TROCA", s("")),
        Fatia => ("FATIA", s("")),
        Desestruturar(n, r) => (
            "DESESTRUTURA",
            if r {
                format!("{n} +resto")
            } else {
                format!("{n}")
            },
        ),
        TestaTamanho(n, t) => ("TESTA_TAMANHO", format!("{n} {t}")),
        ElementoSeq(i) => ("ELEMENTO_SEQ", format!("{i}")),
        RestoVetor(a, b) => ("RESTO_VETOR", format!("{a} {b}")),
        ImportarModulo => ("IMPORTA_MODULO", s("")),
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
            Op::ObtemNome(c)
            | Op::GuardaNome(c)
            | Op::ChamaMetodoNome(c, _)
            | Op::ChamaSuper(c, _)
            | Op::ChamaConstrutor(c, _) => match &p.constantes[c as usize] {
                Constante::Texto(t) => t.to_string(),
                _ => String::new(),
            },
            Op::DefineClasse(i) => p.classes[i as usize].nome.to_string(),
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
