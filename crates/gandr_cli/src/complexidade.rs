//! Big O por função: o painel da IDE que mede quantas operações uma função
//! faz para cada tamanho de entrada e estima a ordem de crescimento.
//!
//! Três partes:
//!
//! - [`funcoes`] lê o programa (sem rodar) e diz, para cada função do arquivo
//!   principal, como gerar as entradas e qual é o palpite pela leitura dos
//!   laços e das chamadas recursivas.
//! - [`medir`] roda a função com entradas geradas de n = 10 a 100.000 num dos
//!   três casos (aleatória, ordenada, invertida) e conta comparações,
//!   atribuições e acessos de cada chamada, atribuindo as operações a cada
//!   função chamada (as próprias e com as chamadas).
//! - A ordem medida sai de [`gandr_padrao::ajustar`]: é um ajuste aos pontos,
//!   não uma prova, e a tela diz isso.

use crate::{executar_projeto, nova_vm, Projeto};
use gandr_bytecode::Proto;
use gandr_diagnosticos::Span;
use gandr_sintaxe::ast::{
    Arg, Bloco, CorpoFuncao, Expr, ExprK, Funcao, Instr, InstrK, OpBin, Param, Programa, TipoAst,
};
use gandr_vm::relogio::Instante as Instant;
use gandr_vm::{Captura, Contadores, Controle, Valor, Vm};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Tamanhos medidos quando a função recebe um vetor.
pub const TAMANHOS_VETOR: [i64; 9] = [10, 30, 100, 300, 1000, 3000, 10000, 30000, 100000];
/// Tamanhos quando a função só recebe inteiros: começa miúdo para que um
/// crescimento exponencial ainda deixe alguns pontos.
pub const TAMANHOS_INTEIRO: [i64; 13] = [
    4, 8, 12, 16, 20, 24, 100, 1000, 10000, 30000, 100000, 1000000, 10000000,
];
/// Passos da máquina que uma única medida pode gastar. A próxima medida de um
/// caso só roda se a anterior, crescida na mesma proporção, couber nele.
pub const ORCAMENTO_PASSOS: u64 = 200_000_000;

// ----- leitura do programa -------------------------------------------------------------

/// Como cada parâmetro recebe o seu valor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entrada {
    /// Um vetor de n inteiros distintos (aleatório, ordenado ou invertido).
    Vetor,
    /// O próprio n.
    Tamanho,
    /// 0 (início de um intervalo).
    Inicio,
    /// n - 1 (fim de um intervalo).
    Fim,
    /// n \ 2 (uma posição no meio do vetor).
    Meio,
    /// Um valor que não está no vetor (o pior caso de uma busca).
    Ausente,
}

impl Entrada {
    pub fn descricao(&self) -> &'static str {
        match self {
            Entrada::Vetor => "n inteiros distintos",
            Entrada::Tamanho => "n",
            Entrada::Inicio => "0",
            Entrada::Fim => "n - 1",
            Entrada::Meio => "n \\ 2",
            Entrada::Ausente => "-1, um valor que não está no vetor (pior caso)",
        }
    }
}

/// Os casos de entrada que uma função aceita.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caso {
    Aleatoria,
    Ordenada,
    Invertida,
    /// Só inteiros: um caso só.
    Unico,
    /// O gerador escrito pelo aluno, sem o parâmetro do caso.
    Gerada,
}

impl Caso {
    pub fn chave(self) -> &'static str {
        match self {
            Caso::Aleatoria => "aleatoria",
            Caso::Ordenada => "ordenada",
            Caso::Invertida => "invertida",
            Caso::Unico => "n",
            Caso::Gerada => "gerada",
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Caso::Aleatoria => "aleatória",
            Caso::Ordenada => "já ordenada",
            Caso::Invertida => "invertida",
            Caso::Unico => "n",
            Caso::Gerada => "gerada",
        }
    }

    /// O texto que o gerador do aluno recebe no segundo parâmetro.
    pub fn para_gerador(self) -> &'static str {
        match self {
            Caso::Ordenada => "ordenada",
            Caso::Invertida => "invertida",
            _ => "aleatória",
        }
    }

    pub fn pela_chave(c: &str) -> Option<Caso> {
        Some(match c {
            "aleatoria" => Caso::Aleatoria,
            "ordenada" => Caso::Ordenada,
            "invertida" => Caso::Invertida,
            "n" => Caso::Unico,
            "gerada" => Caso::Gerada,
            _ => return None,
        })
    }
}

/// O palpite pela leitura do código.
#[derive(Debug, Clone)]
pub struct Palpite {
    pub notacao: String,
    pub nome: String,
    /// Por que, em poucas palavras ("um laço dentro de outro").
    pub motivo: String,
    /// Linhas dos laços e chamadas que deram o palpite.
    pub linhas: Vec<usize>,
}

/// Uma função do arquivo principal, como o painel a mostra.
#[derive(Debug, Clone)]
pub struct FuncaoMedivel {
    pub nome: String,
    pub linha: usize,
    /// `(nome, tipo como escrito, como recebe o valor)`.
    pub parametros: Vec<(String, String, Option<Entrada>)>,
    /// Casos que dá para medir; vazio quando não dá para gerar as entradas.
    pub casos: Vec<Caso>,
    /// Por que não dá para medir (quando `casos` está vazio).
    pub motivo: Option<String>,
    /// Nome do gerador escrito pelo aluno (`entradaNome`), se houver.
    pub gerador: Option<String>,
    pub palpite: Palpite,
    /// Funções da biblioteca que ela (ou quem ela chama) usa: o que roda lá
    /// dentro não entra na conta.
    pub biblioteca: Vec<String>,
}

fn linha_de(texto: &str, s: Span) -> usize {
    let fim = (s.inicio as usize).min(texto.len());
    texto.as_bytes()[..fim]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

fn tipo_texto(t: &TipoAst) -> String {
    match t {
        TipoAst::Nome {
            nome, argumentos, ..
        } => {
            if argumentos.is_empty() {
                nome.clone()
            } else {
                let a: Vec<String> = argumentos.iter().map(tipo_texto).collect();
                format!("{nome}<{}>", a.join(", "))
            }
        }
        TipoAst::Vetor(t, _) => format!("{}[]", tipo_texto(t)),
        TipoAst::Opcional(t, _) => format!("{}?", tipo_texto(t)),
        TipoAst::Tupla(ts, _) => {
            let a: Vec<String> = ts.iter().map(tipo_texto).collect();
            format!("({})", a.join(", "))
        }
        TipoAst::Funcao(..) => "função".into(),
    }
}

fn sem_acento(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

/// Inteiro, vetor de inteiro (ou de um tipo genérico, medido com inteiros) ou outra coisa.
enum Tipo {
    Inteiro,
    VetorDeInteiro,
    Outro,
}

fn classificar(t: Option<&TipoAst>, genericos: &[String]) -> Tipo {
    let nome_inteiro = |t: &TipoAst| match t {
        TipoAst::Nome {
            nome, argumentos, ..
        } => argumentos.is_empty() && (nome == "inteiro" || genericos.contains(nome)),
        _ => false,
    };
    match t {
        Some(TipoAst::Nome { nome, .. }) if nome == "inteiro" => Tipo::Inteiro,
        Some(TipoAst::Vetor(dentro, _)) if nome_inteiro(dentro) => Tipo::VetorDeInteiro,
        Some(TipoAst::Nome {
            nome, argumentos, ..
        }) if nome == "vetor" && argumentos.len() == 1 && nome_inteiro(&argumentos[0]) => {
            Tipo::VetorDeInteiro
        }
        _ => Tipo::Outro,
    }
}

/// O papel de um parâmetro inteiro pelo nome.
fn papel(nome: &str, tem_vetor: bool) -> Option<Entrada> {
    let n = sem_acento(nome);
    let n = n.as_str();
    if matches!(
        n,
        "n" | "tamanho" | "tam" | "quantidade" | "qtd" | "comprimento" | "len" | "total"
    ) {
        return Some(Entrada::Tamanho);
    }
    if !tem_vetor {
        return None;
    }
    if matches!(
        n,
        "inicio" | "ini" | "esquerda" | "esq" | "lo" | "baixo" | "comeco" | "primeiro" | "de"
    ) {
        return Some(Entrada::Inicio);
    }
    if matches!(
        n,
        "fim" | "final" | "direita" | "dir" | "hi" | "alto" | "ultimo" | "ate"
    ) {
        return Some(Entrada::Fim);
    }
    if matches!(n, "posicao" | "pos" | "indice" | "i" | "k" | "meio") {
        return Some(Entrada::Meio);
    }
    Some(Entrada::Ausente)
}

fn funcoes_de(p: &Programa) -> Vec<Rc<Funcao>> {
    let mut v = Vec::new();
    for i in &p.instrucoes {
        let t = match &i.tipo {
            InstrK::Exportar(d) => &d.tipo,
            t => t,
        };
        if let InstrK::Funcao(f) = t {
            if f.nome.is_some() {
                v.push(f.clone());
            }
        }
    }
    v
}

fn nome_de(f: &Funcao) -> &str {
    f.nome.as_ref().map(|d| d.nome.as_str()).unwrap_or("")
}

fn maiuscula(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(p) => p.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

/// As funções do arquivo principal (`texto`), com as entradas e o palpite.
pub fn funcoes(texto: &str) -> Vec<FuncaoMedivel> {
    let r = gandr_sintaxe::analisar(texto);
    let todas = funcoes_de(&r.programa);
    let por_nome: HashMap<String, Rc<Funcao>> = todas
        .iter()
        .map(|f| (nome_de(f).to_string(), f.clone()))
        .collect();
    let mut leitor = Leitor {
        texto,
        funcoes: &por_nome,
        custos: HashMap::new(),
        em_curso: HashSet::new(),
    };
    let mut saida = Vec::new();
    for f in &todas {
        let nome = nome_de(f).to_string();
        if nome.starts_with("entrada") && nome.len() > "entrada".len() {
            // gerador de outra função: não aparece sozinho
            let alvo = &nome["entrada".len()..];
            let alvo_min = {
                let mut c = alvo.chars();
                c.next()
                    .map(|p| p.to_lowercase().chain(c).collect::<String>())
                    .unwrap_or_default()
            };
            if por_nome.contains_key(&alvo_min) {
                continue;
            }
        }
        let genericos: Vec<String> = f.genericos.iter().map(|g| g.nome.clone()).collect();
        let tipos: Vec<Tipo> = f
            .params
            .iter()
            .map(|p| classificar(p.tipo.as_ref(), &genericos))
            .collect();
        let vetores = tipos
            .iter()
            .filter(|t| matches!(t, Tipo::VetorDeInteiro))
            .count();
        let tem_vetor = vetores > 0;
        let mut parametros = Vec::new();
        let mut motivo = None;
        let mut tamanho_visto = false;
        for (p, t) in f.params.iter().zip(&tipos) {
            let escrito = p.tipo.as_ref().map(tipo_texto).unwrap_or_default();
            let como = match t {
                Tipo::VetorDeInteiro => Some(Entrada::Vetor),
                Tipo::Inteiro => papel(&p.decl.nome, tem_vetor),
                Tipo::Outro => None,
            };
            if como == Some(Entrada::Tamanho) {
                tamanho_visto = true;
            }
            parametros.push((p.decl.nome.clone(), escrito, como));
        }
        // só inteiros e nenhum se chama n: o primeiro recebe n
        if !tem_vetor && !tamanho_visto {
            if let Some(k) = tipos.iter().position(|t| matches!(t, Tipo::Inteiro)) {
                if parametros[k].2.is_none() {
                    parametros[k].2 = Some(Entrada::Tamanho);
                }
            }
        }
        let gerador_nome = format!("entrada{}", maiuscula(&nome));
        let gerador = por_nome.get(&gerador_nome).cloned();
        let todos_gerados = parametros.iter().all(|p| p.2.is_some());
        let tem_n = parametros
            .iter()
            .any(|p| matches!(p.2, Some(Entrada::Vetor | Entrada::Tamanho)));
        let casos = if let Some(g) = &gerador {
            if g.params.len() >= 2 {
                vec![Caso::Aleatoria, Caso::Ordenada, Caso::Invertida]
            } else {
                vec![Caso::Gerada]
            }
        } else if f.params.is_empty() {
            motivo = Some("não tem parâmetros: não há um n para crescer".to_string());
            Vec::new()
        } else if vetores > 1 {
            motivo = Some(format!(
                "recebe {vetores} vetores; escreva entrada{}(n, ordem) para dizer como gerá-los",
                maiuscula(&nome)
            ));
            Vec::new()
        } else if !todos_gerados || !tem_n {
            let sem: Vec<&str> = parametros
                .iter()
                .filter(|p| p.2.is_none())
                .map(|p| p.0.as_str())
                .collect();
            motivo = Some(format!(
                "não sei gerar {}; escreva entrada{}(n, ordem) que devolva {}",
                if sem.is_empty() {
                    "as entradas".to_string()
                } else {
                    sem.join(", ")
                },
                maiuscula(&nome),
                if f.params.len() > 1 {
                    "uma tupla com os argumentos"
                } else {
                    "o argumento"
                }
            ));
            Vec::new()
        } else if tem_vetor {
            vec![Caso::Aleatoria, Caso::Ordenada, Caso::Invertida]
        } else {
            vec![Caso::Unico]
        };
        let palpite = leitor.palpite(f);
        let mut biblioteca = Vec::new();
        leitor.biblioteca(f, &mut biblioteca, &mut HashSet::new());
        biblioteca.sort();
        biblioteca.dedup();
        saida.push(FuncaoMedivel {
            linha: linha_de(texto, f.span),
            nome,
            parametros,
            casos,
            motivo,
            gerador: gerador.map(|_| gerador_nome),
            palpite,
            biblioteca,
        });
    }
    saida
}

// ----- palpite pela leitura dos laços --------------------------------------------------

/// n^n vezes (log n)^log, ou 2ⁿ.
#[derive(Debug, Clone, Default)]
struct Custo {
    n: u32,
    log: u32,
    exp: bool,
    linhas: Vec<usize>,
    partes: Vec<String>,
}

impl Custo {
    fn chave(&self) -> (bool, u32, u32) {
        (self.exp, self.n, self.log)
    }

    fn maior(self, outro: Custo) -> Custo {
        if outro.chave() > self.chave() {
            outro
        } else {
            self
        }
    }

    fn notacao(&self) -> (String, String) {
        if self.exp {
            return ("O(2ⁿ)".into(), "exponencial".into());
        }
        let n = match self.n {
            0 => String::new(),
            1 => "n".into(),
            2 => "n²".into(),
            3 => "n³".into(),
            k => format!("n^{k}"),
        };
        let log = match self.log {
            0 => String::new(),
            1 => "log n".into(),
            k => format!("log^{k} n"),
        };
        let corpo = match (n.is_empty(), log.is_empty()) {
            (true, true) => "1".to_string(),
            (false, true) => n,
            (true, false) => log,
            (false, false) => format!("{n} {log}"),
        };
        let nome = match (self.n, self.log) {
            (0, 0) => "constante",
            (0, 1) => "logarítmica",
            (1, 0) => "linear",
            (1, 1) => "linearítmica",
            (2, 0) => "quadrática",
            (3, 0) => "cúbica",
            _ => "polinomial",
        };
        (format!("O({corpo})"), nome.into())
    }
}

struct Leitor<'a> {
    texto: &'a str,
    funcoes: &'a HashMap<String, Rc<Funcao>>,
    custos: HashMap<String, Custo>,
    em_curso: HashSet<String>,
}

/// Uma chamada recursiva achada no corpo.
struct Recursao {
    vezes: u32,
    metade: bool,
    menos: bool,
    em_laco: bool,
    linhas: Vec<usize>,
}

fn eh_dois(e: &Expr) -> bool {
    matches!(e.tipo, ExprK::Inteiro(2))
}

fn eh_um(e: &Expr) -> bool {
    matches!(e.tipo, ExprK::Inteiro(1))
}

/// A expressão divide ou multiplica por 2 (ou desloca um bit).
fn corta_pela_metade(e: &Expr) -> bool {
    let mut achou = false;
    visitar_expr(e, &mut |x| {
        if let ExprK::Binaria(op, a, b) = &x.tipo {
            match op {
                OpBin::Div | OpBin::DivInt if eh_dois(b) => achou = true,
                OpBin::Mul if eh_dois(a) || eh_dois(b) => achou = true,
                OpBin::DeslDir | OpBin::DeslEsq if eh_um(b) => achou = true,
                _ => {}
            }
        }
    });
    achou
}

/// Visita a expressão e as subexpressões (sem entrar em funções anônimas).
fn visitar_expr(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    f(e);
    let mut v = |x: &Expr| visitar_expr(x, f);
    match &e.tipo {
        ExprK::Vetor(xs) | ExprK::Tupla(xs) | ExprK::Conjunto(xs) => xs.iter().for_each(v),
        ExprK::Dicionario(ps) => {
            for (a, b) in ps {
                v(a);
                v(b);
            }
        }
        ExprK::Unaria(_, a) | ExprK::CampoTupla(a, _) | ExprK::Desembrulhar(a) => v(a),
        ExprK::TipoDe(a) | ExprK::ImportarDinamico(a) => v(a),
        ExprK::Binaria(_, a, b) | ExprK::Logica(_, a, b) | ExprK::Coalescencia(a, b) => {
            v(a);
            v(b);
        }
        ExprK::Indice(a, b) => {
            v(a);
            v(b);
        }
        ExprK::Comparacao(a, resto) => {
            v(a);
            for (_, x, _) in resto {
                v(x);
            }
        }
        ExprK::Ternario(a, b, c) => {
            v(a);
            v(b);
            v(c);
        }
        ExprK::Chamada { funcao, args } => {
            v(funcao);
            args.iter().for_each(|a: &Arg| v(&a.valor));
        }
        ExprK::Novo { args, .. } => args.iter().for_each(|a: &Arg| v(&a.valor)),
        ExprK::Membro { objeto, .. } => v(objeto),
        ExprK::Fatia {
            objeto,
            inicio,
            fim,
            passo,
        } => {
            v(objeto);
            for x in [inicio, fim, passo].into_iter().flatten() {
                v(x);
            }
        }
        ExprK::Seguro { objeto, corpo } => {
            v(objeto);
            v(corpo);
        }
        ExprK::Intervalo {
            inicio, fim, passo, ..
        } => {
            v(inicio);
            v(fim);
            if let Some(p) = passo {
                v(p);
            }
        }
        ExprK::Eh { valor, .. } => v(valor),
        _ => {}
    }
}

/// As expressões que aparecem direto na instrução (sem os blocos de dentro).
fn exprs_da_instr(i: &Instr) -> Vec<&Expr> {
    match &i.tipo {
        InstrK::Var { valor, .. } => valor.iter().collect(),
        InstrK::Expr(e) | InstrK::Falhar(e) => vec![e],
        InstrK::Atribuicao { alvo, valor, .. } => vec![alvo, valor],
        InstrK::Incremento { alvo, .. } => vec![alvo],
        InstrK::Se { cond, .. }
        | InstrK::Enquanto { cond, .. }
        | InstrK::Fazer { cond, .. }
        | InstrK::Repita { cond, .. } => vec![cond],
        InstrK::ParaNumerico {
            inicio, fim, passo, ..
        } => {
            let mut v = vec![inicio, fim];
            v.extend(passo.iter());
            v
        }
        InstrK::ParaCada { iteravel, .. } => vec![iteravel],
        InstrK::ParaC { cond, .. } => cond.iter().collect(),
        InstrK::Escolha { valor, .. } => vec![valor],
        InstrK::Retorna(e) => e.iter().collect(),
        InstrK::SustarValor { valor, .. } => vec![valor],
        InstrK::Assercao { cond, mensagem } => {
            let mut v = vec![cond];
            v.extend(mensagem.iter());
            v
        }
        InstrK::Tendo { valor, .. } | InstrK::SeVar { valor, .. } => vec![valor],
        InstrK::EnquantoVar { valor, .. } => vec![valor],
        _ => Vec::new(),
    }
}

/// Os blocos de dentro da instrução, cada um com se é corpo de laço.
fn blocos_da_instr(i: &Instr) -> Vec<(&Bloco, bool)> {
    let mut v: Vec<(&Bloco, bool)> = Vec::new();
    match &i.tipo {
        InstrK::Se { entao, senao, .. } | InstrK::SeVar { entao, senao, .. } => {
            v.push((entao, false));
            if let Some(s) = senao {
                match &s.tipo {
                    InstrK::Bloco(b) => v.push((b, false)),
                    _ => {
                        // senão se: um bloco de uma instrução só
                        return {
                            let mut w = v;
                            w.extend(blocos_da_instr(s));
                            w
                        };
                    }
                }
            }
        }
        InstrK::Enquanto { corpo, .. }
        | InstrK::Fazer { corpo, .. }
        | InstrK::Repita { corpo, .. }
        | InstrK::ParaNumerico { corpo, .. }
        | InstrK::ParaCada { corpo, .. }
        | InstrK::ParaC { corpo, .. }
        | InstrK::EnquantoVar { corpo, .. } => v.push((corpo, true)),
        InstrK::Escolha { casos, padrao, .. } => {
            for c in casos {
                v.push((&c.corpo, false));
            }
            if let Some(p) = padrao {
                v.push((p, false));
            }
        }
        InstrK::Bloco(b) | InstrK::Tendo { corpo: b, .. } => v.push((b, false)),
        InstrK::Tente {
            corpo,
            pegues,
            senao,
            finalmente,
        } => {
            v.push((corpo, false));
            for p in pegues {
                v.push((&p.corpo, false));
            }
            for b in [senao, finalmente].into_iter().flatten() {
                v.push((b, false));
            }
        }
        _ => {}
    }
    v
}

fn eh_laco(i: &Instr) -> bool {
    matches!(
        i.tipo,
        InstrK::Enquanto { .. }
            | InstrK::Fazer { .. }
            | InstrK::Repita { .. }
            | InstrK::ParaNumerico { .. }
            | InstrK::ParaCada { .. }
            | InstrK::ParaC { .. }
            | InstrK::EnquantoVar { .. }
    )
}

/// Visita todas as instruções do bloco, de fora para dentro.
fn visitar_instrs(b: &Bloco, f: &mut dyn FnMut(&Instr, bool), em_laco: bool) {
    for i in &b.instrucoes {
        f(i, em_laco);
        for (dentro, laco) in blocos_da_instr(i) {
            visitar_instrs(dentro, f, em_laco || laco);
        }
    }
}

fn nome_chamado(e: &Expr) -> Option<&str> {
    match &e.tipo {
        ExprK::Chamada { funcao, .. } => match &funcao.tipo {
            ExprK::Nome(n) => Some(n.as_str()),
            _ => None,
        },
        _ => None,
    }
}

fn corpo_de(f: &Funcao) -> Option<&Bloco> {
    match &f.corpo {
        CorpoFuncao::Bloco(b) => Some(b),
        _ => None,
    }
}

impl Leitor<'_> {
    fn linha(&self, s: Span) -> usize {
        linha_de(self.texto, s)
    }

    /// O custo de um laço: n vezes, log n se corta pela metade, 1 se os
    /// limites são números escritos.
    fn fator_do_laco(&self, i: &Instr) -> (u32, u32, &'static str) {
        if let InstrK::ParaNumerico { inicio, fim, .. } = &i.tipo {
            if matches!(inicio.tipo, ExprK::Inteiro(_)) && matches!(fim.tipo, ExprK::Inteiro(_)) {
                return (0, 0, "laço de tamanho fixo");
            }
        }
        let mut metade = false;
        for (b, _) in blocos_da_instr(i) {
            visitar_instrs(
                b,
                &mut |x, _| {
                    let valor = match &x.tipo {
                        InstrK::Var { valor: Some(v), .. } => Some(v),
                        InstrK::Atribuicao { valor, op, .. } => {
                            if matches!(op, Some(OpBin::DivInt | OpBin::Div | OpBin::Mul)) {
                                metade = true;
                            }
                            Some(valor)
                        }
                        _ => None,
                    };
                    if let Some(v) = valor {
                        if corta_pela_metade(v) {
                            metade = true;
                        }
                    }
                },
                false,
            );
        }
        if let InstrK::ParaC { passo: Some(p), .. } = &i.tipo {
            for e in exprs_da_instr(p) {
                if corta_pela_metade(e) {
                    metade = true;
                }
            }
            if let InstrK::Atribuicao {
                op: Some(OpBin::Mul | OpBin::Div | OpBin::DivInt),
                ..
            } = &p.tipo
            {
                metade = true;
            }
        }
        if metade {
            (0, 1, "laço que corta pela metade")
        } else {
            (1, 0, "laço")
        }
    }

    /// Custo de um bloco: o maior entre as instruções; chamadas recursivas
    /// (de `propria`) contam 1 aqui e entram depois.
    fn custo_bloco(&mut self, b: &Bloco, propria: &str) -> Custo {
        let mut c = Custo::default();
        for i in &b.instrucoes {
            let mut ci = Custo::default();
            for e in exprs_da_instr(i) {
                ci = ci.maior(self.custo_chamadas(e, propria));
            }
            if let InstrK::ParaC {
                inicio: Some(x),
                passo,
                ..
            } = &i.tipo
            {
                ci = ci.maior(self.custo_bloco_de_um(x, propria));
                if let Some(p) = passo {
                    ci = ci.maior(self.custo_bloco_de_um(p, propria));
                }
            }
            if eh_laco(i) {
                let (n, log, palavra) = self.fator_do_laco(i);
                let mut dentro = Custo::default();
                for (bl, _) in blocos_da_instr(i) {
                    dentro = dentro.maior(self.custo_bloco(bl, propria));
                }
                let dentro = dentro.maior(ci.clone());
                let mut linhas = vec![self.linha(i.span)];
                linhas.extend(dentro.linhas.iter().copied());
                let mut partes = vec![palavra.to_string()];
                partes.extend(dentro.partes.iter().cloned());
                ci = Custo {
                    n: dentro.n + n,
                    log: dentro.log + log,
                    exp: dentro.exp,
                    linhas,
                    partes,
                };
            } else {
                for (bl, _) in blocos_da_instr(i) {
                    ci = ci.maior(self.custo_bloco(bl, propria));
                }
            }
            c = c.maior(ci);
        }
        c
    }

    fn custo_bloco_de_um(&mut self, i: &Instr, propria: &str) -> Custo {
        let b = Bloco {
            instrucoes: vec![i.clone()],
            span: i.span,
        };
        self.custo_bloco(&b, propria)
    }

    /// O maior custo das funções do programa chamadas na expressão.
    fn custo_chamadas(&mut self, e: &Expr, propria: &str) -> Custo {
        let mut nomes = Vec::new();
        visitar_expr(e, &mut |x| {
            if let Some(n) = nome_chamado(x) {
                nomes.push((n.to_string(), x.span));
            }
        });
        let mut c = Custo::default();
        for (n, s) in nomes {
            if n == propria {
                continue;
            }
            if let Some(f) = self.funcoes.get(&n).cloned() {
                let mut cf = self.custo_funcao(&f);
                if cf.chave() > (false, 0, 0) {
                    let (notacao, _) = cf.notacao();
                    cf.partes = vec![format!("chama {n}, {notacao}")];
                    cf.linhas = vec![self.linha(s)];
                }
                c = c.maior(cf);
            }
        }
        c
    }

    fn recursao(&self, f: &Funcao) -> Recursao {
        let nome = nome_de(f).to_string();
        let mut r = Recursao {
            vezes: 0,
            metade: false,
            menos: false,
            em_laco: false,
            linhas: Vec::new(),
        };
        let Some(corpo) = corpo_de(f) else {
            return r;
        };
        // variáveis que guardam uma metade (meio = (ini + fim) \ 2)
        let mut metades: HashSet<String> = HashSet::new();
        visitar_instrs(
            corpo,
            &mut |i, _| {
                if let InstrK::Var {
                    alvo,
                    valor: Some(v),
                    ..
                } = &i.tipo
                {
                    if corta_pela_metade(v) {
                        if let gandr_sintaxe::ast::Alvo::Nome(d) = alvo {
                            metades.insert(d.nome.clone());
                        }
                    }
                }
            },
            false,
        );
        let texto = self.texto;
        visitar_instrs(
            corpo,
            &mut |i, em_laco| {
                for e in exprs_da_instr(i) {
                    visitar_expr(e, &mut |x| {
                        if nome_chamado(x) == Some(nome.as_str()) {
                            r.vezes += 1;
                            r.em_laco |= em_laco;
                            r.linhas.push(linha_de(texto, x.span));
                            if let ExprK::Chamada { args, .. } = &x.tipo {
                                for a in args {
                                    let mut usa_metade = corta_pela_metade(&a.valor);
                                    let mut subtrai = false;
                                    visitar_expr(&a.valor, &mut |y| match &y.tipo {
                                        ExprK::Nome(n) if metades.contains(n) => usa_metade = true,
                                        ExprK::Binaria(OpBin::Sub, _, _) => subtrai = true,
                                        ExprK::Fatia { .. } => usa_metade = true,
                                        _ => {}
                                    });
                                    r.metade |= usa_metade;
                                    r.menos |= subtrai && !usa_metade;
                                }
                            }
                        }
                    });
                }
            },
            false,
        );
        r
    }

    fn custo_funcao(&mut self, f: &Funcao) -> Custo {
        let nome = nome_de(f).to_string();
        if let Some(c) = self.custos.get(&nome) {
            return c.clone();
        }
        if !self.em_curso.insert(nome.clone()) {
            return Custo::default();
        }
        let trabalho = match corpo_de(f) {
            Some(b) => self.custo_bloco(b, &nome),
            None => Custo::default(),
        };
        let r = self.recursao(f);
        let c = if r.vezes == 0 {
            trabalho
        } else {
            let mut linhas = r.linhas.clone();
            linhas.extend(trabalho.linhas.iter().copied());
            let vezes = if r.vezes == 1 {
                "1 chamada recursiva".to_string()
            } else {
                format!("{} chamadas recursivas", r.vezes)
            };
            let com = if r.metade {
                " com a metade"
            } else if r.menos {
                " com n - 1"
            } else {
                ""
            };
            let mut partes = vec![format!("{vezes}{com}")];
            if trabalho.chave() > (false, 0, 0) {
                let (t, _) = trabalho.notacao();
                partes.push(format!("mais {t} em cada chamada"));
            }
            let mut c = Custo {
                linhas,
                partes,
                ..Default::default()
            };
            if r.em_laco || (!r.metade && r.vezes >= 2) {
                c.exp = true;
            } else if r.metade {
                // teorema mestre com b = 2
                let a = r.vezes;
                match (a, trabalho.n) {
                    (1, 0) => c.log = trabalho.log + 1,
                    (1, _) => {
                        c.n = trabalho.n;
                        c.log = trabalho.log;
                    }
                    (2, 0) => c.n = 1,
                    (2, 1) => {
                        c.n = 1;
                        c.log = trabalho.log + 1;
                    }
                    (2, _) => {
                        c.n = trabalho.n;
                        c.log = trabalho.log;
                    }
                    (_, k) => c.n = k.max(2),
                }
                c.exp = trabalho.exp;
            } else {
                // uma chamada com n - 1 (ou sem saber quanto diminui): n vezes o trabalho
                c.n = trabalho.n + 1;
                c.log = trabalho.log;
                c.exp = trabalho.exp;
            }
            c
        };
        self.em_curso.remove(&nome);
        self.custos.insert(nome, c.clone());
        c
    }

    fn palpite(&mut self, f: &Funcao) -> Palpite {
        let c = self.custo_funcao(f);
        let (notacao, nome) = c.notacao();
        let motivo = if c.partes.is_empty() {
            "nenhum laço nem chamada recursiva".to_string()
        } else {
            let laços = c.partes.iter().filter(|p| p.as_str() == "laço").count();
            if laços == c.partes.len() && laços >= 2 {
                match laços {
                    2 => "um laço dentro de outro".to_string(),
                    3 => "três laços, um dentro do outro".to_string(),
                    k => format!("{k} laços, um dentro do outro"),
                }
            } else if laços == 1 && c.partes.len() == 1 {
                "um laço".to_string()
            } else {
                c.partes.join(", dentro: ")
            }
        };
        let mut linhas = c.linhas.clone();
        linhas.sort_unstable();
        linhas.dedup();
        Palpite {
            notacao,
            nome,
            motivo,
            linhas,
        }
    }

    /// Nomes chamados que não são funções do programa nem variáveis locais:
    /// funções da biblioteca (inclusive nas funções que esta chama).
    fn biblioteca(&self, f: &Funcao, saida: &mut Vec<String>, vistos: &mut HashSet<String>) {
        if !vistos.insert(nome_de(f).to_string()) {
            return;
        }
        let Some(corpo) = corpo_de(f) else {
            return;
        };
        let mut locais: HashSet<String> = f
            .params
            .iter()
            .map(|p: &Param| p.decl.nome.clone())
            .collect();
        let mut chamados = Vec::new();
        let mut metodos = Vec::new();
        visitar_instrs(
            corpo,
            &mut |i, _| {
                if let InstrK::Var {
                    alvo: gandr_sintaxe::ast::Alvo::Nome(d),
                    ..
                } = &i.tipo
                {
                    locais.insert(d.nome.clone());
                }
                for e in exprs_da_instr(i) {
                    visitar_expr(e, &mut |x| {
                        if let ExprK::Chamada { funcao, .. } = &x.tipo {
                            match &funcao.tipo {
                                ExprK::Nome(n) => chamados.push(n.clone()),
                                ExprK::Membro { nome, .. } => metodos.push(nome.clone()),
                                _ => {}
                            }
                        }
                    });
                }
            },
            false,
        );
        // operações baratas que não escondem laço (tamanho, conversões)
        const BARATAS: [&str; 10] = [
            "tamanho", "inteiro", "real", "texto", "escreva", "escrever", "abs", "mínimo",
            "máximo", "trocar",
        ];
        for n in chamados {
            if let Some(g) = self.funcoes.get(&n) {
                let g = g.clone();
                self.biblioteca(&g, saida, vistos);
            } else if !locais.contains(&n) && !BARATAS.contains(&n.as_str()) {
                saida.push(format!("{n}()"));
            }
        }
        const METODOS_CAROS: [&str; 12] = [
            "ordenar",
            "ordenado",
            "inverter",
            "invertido",
            "contém",
            "contem",
            "procurar",
            "índiceDe",
            "indiceDe",
            "remover",
            "inserir",
            "copiar",
        ];
        for m in metodos {
            if METODOS_CAROS.contains(&m.as_str()) {
                saida.push(format!(".{m}()"));
            }
        }
    }
}

// ----- medição -------------------------------------------------------------------------

/// Um tamanho medido.
#[derive(Debug, Clone)]
pub struct Ponto {
    pub n: i64,
    pub contadores: Contadores,
    pub ms: f64,
}

impl Ponto {
    /// Comparações + atribuições + acessos; os passos se as três forem zero.
    pub fn operacoes(&self) -> u64 {
        operacoes(&self.contadores)
    }
}

fn operacoes(c: &Contadores) -> u64 {
    let s = c.comparacoes + c.atribuicoes + c.acessos;
    if s == 0 {
        c.passos
    } else {
        s
    }
}

/// Operações de uma função do programa em cada ponto.
#[derive(Debug, Clone)]
pub struct PorFuncao {
    pub nome: String,
    /// As que ela mesma fez, uma por ponto.
    pub proprias: Vec<u64>,
    /// Com as das funções que ela chamou.
    pub total: Vec<u64>,
    pub chamadas: Vec<u64>,
}

/// Por que um caso parou antes de 100.000.
#[derive(Debug, Clone)]
pub enum Parada {
    /// A próxima medida passaria do orçamento de passos.
    Orcamento { n: i64, previsto: u64 },
    /// A medida passou do orçamento no meio.
    Estourou { n: i64 },
    /// A função falhou nesse tamanho.
    Erro { n: i64, mensagem: String },
}

#[derive(Debug, Clone)]
pub struct Medicao {
    pub funcao: String,
    pub caso: Caso,
    pub pontos: Vec<Ponto>,
    pub parada: Option<Parada>,
    pub por_funcao: Vec<PorFuncao>,
    pub ajuste: Option<gandr_padrao::Ajuste>,
    /// O código de fora das funções falhou antes (as funções declaradas
    /// antes do erro foram medidas assim mesmo).
    pub aviso_topo: Option<String>,
}

/// Números pseudoaleatórios fixos (a mesma medida dá o mesmo resultado).
struct Sorteio(u64);

impl Sorteio {
    fn proximo(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

/// n inteiros distintos (os pares de 0 a 2n - 2) na ordem do caso.
pub fn vetor_do_caso(n: i64, caso: Caso) -> Vec<i64> {
    let mut v: Vec<i64> = (0..n).map(|k| 2 * k).collect();
    match caso {
        Caso::Invertida => v.reverse(),
        Caso::Aleatoria => {
            let mut s = Sorteio(0x9E37_79B9_7F4A_7C15 ^ n as u64);
            for i in (1..v.len()).rev() {
                let j = (s.proximo() % (i as u64 + 1)) as usize;
                v.swap(i, j);
            }
        }
        _ => {}
    }
    v
}

fn argumentos(f: &FuncaoMedivel, n: i64, caso: Caso) -> Vec<Valor> {
    f.parametros
        .iter()
        .map(|(_, _, como)| match como {
            Some(Entrada::Vetor) => Valor::vetor(
                vetor_do_caso(n, caso)
                    .into_iter()
                    .map(Valor::Inteiro)
                    .collect(),
            ),
            Some(Entrada::Tamanho) => Valor::Inteiro(n),
            Some(Entrada::Inicio) => Valor::Inteiro(0),
            Some(Entrada::Fim) => Valor::Inteiro(n - 1),
            Some(Entrada::Meio) => Valor::Inteiro(n / 2),
            Some(Entrada::Ausente) => Valor::Inteiro(-1),
            None => Valor::Nulo,
        })
        .collect()
}

/// Por função: operações próprias, com as chamadas e quantas chamadas.
type Totais = Rc<RefCell<HashMap<Rc<str>, (Contadores, Contadores, u64)>>>;

/// Atribui as operações a cada função do programa chamada.
struct Perfil {
    pilha: Vec<(Rc<str>, Contadores, Contadores)>,
    totais: Totais,
}

fn somar(a: &mut Contadores, b: &Contadores) {
    a.passos += b.passos;
    a.comparacoes += b.comparacoes;
    a.atribuicoes += b.atribuicoes;
    a.acessos += b.acessos;
    a.chamadas += b.chamadas;
    a.alocacoes += b.alocacoes;
    a.trocas += b.trocas;
}

fn menos(a: &Contadores, b: &Contadores) -> Contadores {
    Contadores {
        passos: a.passos.saturating_sub(b.passos),
        comparacoes: a.comparacoes.saturating_sub(b.comparacoes),
        atribuicoes: a.atribuicoes.saturating_sub(b.atribuicoes),
        acessos: a.acessos.saturating_sub(b.acessos),
        chamadas: a.chamadas.saturating_sub(b.chamadas),
        alocacoes: a.alocacoes.saturating_sub(b.alocacoes),
        trocas: a.trocas.saturating_sub(b.trocas),
    }
}

impl gandr_vm::Observador for Perfil {
    fn passo(&mut self, _vm: &Vm, _trecho: Span) -> Controle {
        Controle::Continuar
    }

    fn chamada(&mut self, vm: &Vm, funcao: &Proto, _argumentos: &[Valor]) {
        self.pilha
            .push((funcao.nome.clone(), vm.contadores, Contadores::default()));
    }

    fn retorno(&mut self, vm: &Vm, _valor: &Valor) {
        let Some((nome, antes, filhos)) = self.pilha.pop() else {
            return;
        };
        let total = menos(&vm.contadores, &antes);
        let proprias = menos(&total, &filhos);
        let recursiva = self.pilha.iter().any(|(n, _, _)| *n == nome);
        {
            let mut t = self.totais.borrow_mut();
            let e = t.entry(nome).or_default();
            somar(&mut e.0, &proprias);
            if !recursiva {
                somar(&mut e.1, &total);
            }
            e.2 += 1;
        }
        if let Some(pai) = self.pilha.last_mut() {
            somar(&mut pai.2, &total);
        }
    }
}

/// A função `nome` entre as globais da máquina (a última declarada com ele).
fn global(vm: &Vm, projeto: &Projeto, nome: &str) -> Option<Valor> {
    projeto
        .nomes_globais
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, n)| n.as_deref() == Some(nome))
        .map(|(i, _)| i)
        .find(|&i| matches!(vm.globais.get(i), Some(Valor::Funcao(c)) if *c.proto.nome == *nome))
        .and_then(|i| vm.globais.get(i).cloned())
}

/// Mede `funcao` (do arquivo principal, `texto`) no `caso`.
pub fn medir(
    projeto: &Projeto,
    texto: &str,
    funcao: &str,
    caso: Caso,
    orcamento: u64,
) -> Result<Medicao, String> {
    let lidas = funcoes(texto);
    let f = lidas
        .iter()
        .find(|f| f.nome == funcao)
        .ok_or_else(|| format!("não achei a função {funcao} no arquivo principal"))?;
    if f.casos.is_empty() {
        return Err(f
            .motivo
            .clone()
            .unwrap_or_else(|| "não sei gerar as entradas".into()));
    }
    if !f.casos.contains(&caso) {
        return Err(format!("{funcao} não tem o caso {}", caso.rotulo()));
    }
    let captura = Captura::com_entrada("");
    let mut vm = nova_vm(Box::new(gandr_vm::Isolado::novo(captura)));
    // o código de fora das funções roda uma vez, sem entrada, como nos testes
    vm.limite_passos = Some(1_000_000);
    let aviso_topo = match executar_projeto(&mut vm, projeto) {
        Ok(()) => None,
        Err(e) if e.codigo == "E0000" => None,
        Err(e) => Some(e.mensagem.clone()),
    };
    let alvo = global(&vm, projeto, funcao).ok_or_else(|| {
        format!("a função {funcao} não foi declarada antes do código de fora parar")
    })?;
    let gerador = match &f.gerador {
        Some(g) => Some(global(&vm, projeto, g).ok_or_else(|| {
            format!("o gerador {g} não foi declarado antes do código de fora parar")
        })?),
        None => None,
    };
    let tamanhos: &[i64] =
        if f.parametros.iter().any(|p| p.2 == Some(Entrada::Vetor)) || gerador.is_some() {
            &TAMANHOS_VETOR
        } else {
            &TAMANHOS_INTEIRO
        };
    let totais: Totais = Rc::default();
    let mut pontos: Vec<Ponto> = Vec::new();
    let mut por_ponto: Vec<HashMap<Rc<str>, (Contadores, Contadores, u64)>> = Vec::new();
    let mut parada = None;
    for &n in tamanhos {
        if let Some(ultimo) = pontos.last() {
            // previsão pela maior razão já vista entre medidas seguidas
            let razao = n as f64 / ultimo.n as f64;
            let mut fator = razao;
            for w in pontos.windows(2) {
                let r = w[1].contadores.passos.max(1) as f64 / w[0].contadores.passos.max(1) as f64;
                let g = (w[1].n as f64 / w[0].n as f64).ln();
                if g > 0.0 {
                    fator = fator.max(r.powf(razao.ln() / g));
                }
            }
            let previsto = (ultimo.contadores.passos as f64 * fator) as u64;
            if previsto > orcamento {
                parada = Some(Parada::Orcamento { n, previsto });
                break;
            }
        }
        let args = match &gerador {
            Some(g) => {
                let mut a = vec![Valor::Inteiro(n)];
                if f.casos.len() > 1 {
                    a.push(Valor::texto(caso.para_gerador()));
                }
                vm.limite_passos = None;
                vm.observador = None;
                let v = vm
                    .chamar(g, &a)
                    .map_err(|e| format!("o gerador falhou com n = {n}: {}", e.mensagem))?;
                if f.parametros.len() > 1 {
                    match v {
                        Valor::Tupla(t) => t.to_vec(),
                        outro => {
                            return Err(format!(
                                "o gerador devolveu {}, mas {funcao} recebe {} argumentos: devolva uma tupla",
                                outro.nome_tipo(),
                                f.parametros.len()
                            ))
                        }
                    }
                } else {
                    vec![v]
                }
            }
            None => argumentos(f, n, caso),
        };
        totais.borrow_mut().clear();
        vm.observador = Some(Box::new(Perfil {
            pilha: Vec::new(),
            totais: totais.clone(),
        }));
        vm.passos = 0;
        vm.limite_passos = Some(orcamento);
        let antes = vm.contadores;
        let t0 = Instant::now();
        let r = vm.chamar(&alvo, &args);
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        vm.observador = None;
        vm.limite_passos = None;
        match r {
            Ok(_) => {}
            Err(e) if e.codigo == "E3021" => {
                parada = Some(Parada::Estourou { n });
                break;
            }
            // o aluno clicou em Parar: não há medida para mostrar
            Err(e) if e.codigo == "E3022" => return Err("a medida foi interrompida".into()),
            Err(e) => {
                parada = Some(Parada::Erro {
                    n,
                    mensagem: e.mensagem.clone(),
                });
                break;
            }
        }
        let mut d = menos(&vm.contadores, &antes);
        // a chamada da própria função não é trabalho dela
        d.chamadas = d.chamadas.saturating_sub(1);
        pontos.push(Ponto {
            n,
            contadores: d,
            ms,
        });
        por_ponto.push(totais.borrow().clone());
    }
    // por função, na ordem do mais pesado no último ponto
    let mut nomes: Vec<Rc<str>> = Vec::new();
    for m in &por_ponto {
        for k in m.keys() {
            if !nomes.contains(k) {
                nomes.push(k.clone());
            }
        }
    }
    let mut por_funcao: Vec<PorFuncao> = nomes
        .iter()
        .map(|k| {
            let pega = |m: &HashMap<Rc<str>, (Contadores, Contadores, u64)>, i: usize| {
                m.get(k).map_or(0, |e| match i {
                    0 => operacoes(&e.0),
                    1 => operacoes(&e.1),
                    _ => e.2,
                })
            };
            PorFuncao {
                nome: k.to_string(),
                proprias: por_ponto.iter().map(|m| pega(m, 0)).collect(),
                total: por_ponto.iter().map(|m| pega(m, 1)).collect(),
                chamadas: por_ponto.iter().map(|m| pega(m, 2)).collect(),
            }
        })
        .collect();
    por_funcao.sort_by(|a, b| {
        b.total
            .last()
            .cmp(&a.total.last())
            .then(a.nome.cmp(&b.nome))
    });
    let ajuste = gandr_padrao::ajustar(
        &pontos
            .iter()
            .map(|p| (p.n, p.operacoes()))
            .collect::<Vec<_>>(),
    );
    Ok(Medicao {
        funcao: funcao.to_string(),
        caso,
        pontos,
        parada,
        por_funcao,
        ajuste,
        aviso_topo,
    })
}

/// A ordem estimada das operações próprias de uma função (por ponto).
pub fn ordem_das(pontos: &[Ponto], ops: &[u64]) -> Option<&'static str> {
    let ps: Vec<(i64, u64)> = pontos
        .iter()
        .map(|p| p.n)
        .zip(ops.iter().copied())
        .collect();
    gandr_padrao::ajustar(&ps).map(|a| a.ordem.notacao)
}
