//! O que os dois alvos compartilham: nomes seguros, escopos e literais.
//!
//! O Gandr tem escopo de bloco e o Python tem escopo de função; o JavaScript
//! tem escopo de bloco (`let`), mas a variável vale no bloco inteiro, mesmo
//! antes da declaração. Para que os dois se comportem como o Gandr, uma
//! declaração ganha outro nome (`x_2`) quando o mesmo nome já está vivo num
//! bloco de fora da mesma função, ou quando a função usa esse nome para
//! falar de uma variável de fora.

use gandr_semantica::tipos::Tipo;
use gandr_semantica::{Analise, Ref};
use gandr_sintaxe::ast::*;
use std::collections::{HashMap, HashSet};

/// Escopo do topo do arquivo.
pub const MODULO: Id = u32::MAX;

pub const RESERVADAS_PY: &[&str] = &[
    "False",
    "None",
    "True",
    "and",
    "as",
    "assert",
    "async",
    "await",
    "break",
    "class",
    "continue",
    "def",
    "del",
    "elif",
    "else",
    "except",
    "finally",
    "for",
    "from",
    "global",
    "if",
    "import",
    "in",
    "is",
    "lambda",
    "nonlocal",
    "not",
    "or",
    "pass",
    "raise",
    "return",
    "try",
    "while",
    "with",
    "yield",
    "match",
    "case",
    "type", // embutidos que o código gerado usa
    "range",
    "isinstance",
    "len",
    "super",
    "float",
    "int",
    "str",
    "list",
    "dict",
    "tuple",
    "set",
    "Exception",
    "BaseException",
    "object",
    "property",
    "staticmethod",
    "classmethod",
    "print",
    "iter",
    "next",
    "self",
    "gandr",
    "importlib",
];

pub const RESERVADAS_JS: &[&str] = &[
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "if",
    "import",
    "in",
    "instanceof",
    "new",
    "null",
    "return",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
    "let",
    "static",
    "implements",
    "interface",
    "package",
    "private",
    "protected",
    "public",
    "await",
    "arguments",
    "eval",
    "undefined",
    "NaN",
    "Infinity", // embutidos que o código gerado usa
    "Number",
    "BigInt",
    "Object",
    "Array",
    "Math",
    "String",
    "Symbol",
    "console",
    "globalThis",
    "Error",
    "gandr",
    "constructor",
    "prototype",
];

/// Nome que não colide com palavras reservadas nem com o que o código gerado usa.
pub fn seguro(nome: &str, py: bool) -> String {
    let reservadas = if py { RESERVADAS_PY } else { RESERVADAS_JS };
    if reservadas.contains(&nome) {
        format!("{nome}_")
    } else {
        nome.to_string()
    }
}

/// Texto entre aspas duplas, com escapes que valem em Python e em JavaScript.
pub fn literal_texto(s: &str) -> String {
    let mut r = String::with_capacity(s.len() + 2);
    r.push('"');
    for c in s.chars() {
        match c {
            '\\' => r.push_str("\\\\"),
            '"' => r.push_str("\\\""),
            '\n' => r.push_str("\\n"),
            '\t' => r.push_str("\\t"),
            '\r' => r.push_str("\\r"),
            '\u{2028}' => r.push_str("\\u2028"),
            '\u{2029}' => r.push_str("\\u2029"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                r.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => r.push(c),
        }
    }
    r.push('"');
    r
}

/// Literal de número real que o Python e o JavaScript leem igual.
pub fn literal_real(x: f64, py: bool) -> String {
    if x.is_nan() {
        return if py {
            "float(\"nan\")".into()
        } else {
            "NaN".into()
        };
    }
    if x.is_infinite() {
        return match (py, x > 0.0) {
            (true, true) => "float(\"inf\")".into(),
            (true, false) => "float(\"-inf\")".into(),
            (false, true) => "Infinity".into(),
            (false, false) => "-Infinity".into(),
        };
    }
    let s = format!("{x:?}");
    if s.contains('.') || s.contains('e') || s.contains("inf") {
        s
    } else {
        s + ".0"
    }
}

/// Nomes de cada declaração no código gerado e, para o Python, as variáveis
/// de fora que cada função altera (`global` e `nonlocal`).
#[derive(Default)]
pub struct Nomes {
    pub decl: HashMap<Id, String>,
    pub dono: HashMap<Id, Id>,
    pub globais: HashMap<Id, Vec<String>>,
    pub nao_locais: HashMap<Id, Vec<String>>,
    /// Global (índice do verificador) declarada neste arquivo: id da declaração.
    pub global_decl: HashMap<u32, Id>,
}

impl Nomes {
    pub fn de(&self, id: Id) -> Option<&str> {
        self.decl.get(&id).map(String::as_str)
    }
}

struct Ref1 {
    escopo: Id,
    /// Escopos de dentro para fora em que o nome foi usado.
    cadeia: Vec<Id>,
    r: Ref,
    nome: String,
    atribui: bool,
}

/// Percorre a árvore duas vezes: a primeira junta as declarações e os usos
/// de cada escopo, a segunda dá os nomes de fora para dentro.
struct Escopos<'a> {
    a: &'a Analise,
    py: bool,
    fase2: bool,
    n: Nomes,
    /// Pilha de escopos (funções, laços como valor) com os blocos de cada um.
    pilha: Vec<(Id, Vec<HashSet<String>>)>,
    usos: Vec<Ref1>,
    /// Nomes (já com o nome final) que cada escopo usa para falar de algo de fora.
    externos: HashMap<Id, HashSet<String>>,
    /// Usos de nomes de fora, por escopo (antes de saber os nomes finais).
    externos_brutos: HashMap<Id, Vec<(Ref, String)>>,
    /// Declarações do parâmetro `isto` dos métodos.
    isto: HashSet<Id>,
}

pub fn calcular_nomes(p: &Programa, a: &Analise, py: bool) -> Nomes {
    let mut e = Escopos {
        a,
        py,
        fase2: false,
        n: Nomes::default(),
        pilha: vec![(MODULO, vec![HashSet::new()])],
        usos: Vec::new(),
        externos: HashMap::new(),
        externos_brutos: HashMap::new(),
        isto: HashSet::new(),
    };
    for (d, g) in &a.globais_decl {
        e.n.global_decl.insert(*g, *d);
    }
    e.instrs(&p.instrucoes);
    // o que cada escopo usa de fora, pelo nome de origem (o nome final de
    // quem está fora só é conhecido na segunda passada)
    let usos = std::mem::take(&mut e.usos);
    e.fase2 = true;
    e.pilha = vec![(MODULO, vec![HashSet::new()])];
    let mut externos_brutos: HashMap<Id, Vec<(Ref, String)>> = HashMap::new();
    for u in &usos {
        let dono = match u.r {
            Ref::Local(d) => e.n.dono.get(&d).copied(),
            Ref::Global(g) => {
                e.n.global_decl
                    .get(&g)
                    .and_then(|d| e.n.dono.get(d).copied())
                    .or(Some(MODULO))
            }
            Ref::Nativa(_) => None,
        };
        let Some(dono) = dono else { continue };
        // todo escopo da cadeia que fica dentro do dono usa o nome de fora
        for s in &u.cadeia {
            if *s == dono {
                break;
            }
            externos_brutos
                .entry(*s)
                .or_default()
                .push((u.r, u.nome.clone()));
        }
        if u.atribui && u.escopo != dono {
            let nome = match u.r {
                Ref::Local(d) => d,
                Ref::Global(g) => match e.n.global_decl.get(&g) {
                    Some(d) => *d,
                    None => continue,
                },
                Ref::Nativa(_) => continue,
            };
            let lista = if dono == MODULO {
                e.n.globais.entry(u.escopo).or_default()
            } else {
                e.n.nao_locais.entry(u.escopo).or_default()
            };
            // o nome final é resolvido depois
            lista.push(format!("\u{0}{nome}"));
        }
    }
    e.externos_brutos = externos_brutos;
    e.instrs(&p.instrucoes);
    // troca os marcadores pelos nomes finais
    let decl = e.n.decl.clone();
    for listas in [&mut e.n.globais, &mut e.n.nao_locais] {
        for v in listas.values_mut() {
            for s in v.iter_mut() {
                if let Some(id) = s.strip_prefix('\u{0}').and_then(|x| x.parse::<Id>().ok()) {
                    *s = decl.get(&id).cloned().unwrap_or_default();
                }
            }
            v.retain(|s| !s.is_empty());
            v.sort();
            v.dedup();
        }
    }
    e.n
}

impl Escopos<'_> {
    fn escopo(&self) -> Id {
        self.pilha.last().unwrap().0
    }

    fn entrar_escopo(&mut self, id: Id) {
        self.pilha.push((id, vec![HashSet::new()]));
    }

    fn sair_escopo(&mut self) {
        self.pilha.pop();
    }

    fn entrar_bloco(&mut self) {
        self.pilha.last_mut().unwrap().1.push(HashSet::new());
    }

    fn sair_bloco(&mut self) {
        self.pilha.last_mut().unwrap().1.pop();
    }

    fn declarar(&mut self, d: &Decl) {
        if !self.fase2 {
            self.n.dono.insert(d.id, self.escopo());
            return;
        }
        if self.n.decl.contains_key(&d.id) {
            return;
        }
        if self.isto.contains(&d.id) {
            let nome = if self.py { "self" } else { "this" };
            self.n.decl.insert(d.id, nome.into());
            return;
        }
        let base = seguro(&d.nome, self.py);
        let escopo = self.escopo();
        let externos = self.externos_finais(escopo);
        let vivos = &self.pilha.last().unwrap().1;
        let ocupado = |c: &str| vivos.iter().any(|b| b.contains(c)) || externos.contains(c);
        let mut nome = base.clone();
        let mut k = 2;
        while ocupado(&nome) {
            nome = format!("{base}_{k}");
            k += 1;
        }
        self.pilha
            .last_mut()
            .unwrap()
            .1
            .last_mut()
            .unwrap()
            .insert(nome.clone());
        self.n.decl.insert(d.id, nome);
    }

    /// Nomes finais das coisas de fora que o escopo usa.
    fn externos_finais(&mut self, escopo: Id) -> HashSet<String> {
        if let Some(x) = self.externos.get(&escopo) {
            return x.clone();
        }
        let mut s = HashSet::new();
        if let Some(lista) = self.externos_brutos.get(&escopo) {
            for (r, nome) in lista {
                let final_ = match r {
                    Ref::Local(d) => self.n.decl.get(d).cloned(),
                    Ref::Global(g) => match self.n.global_decl.get(g) {
                        Some(d) => self.n.decl.get(d).cloned(),
                        None => Some(seguro(nome, self.py)),
                    },
                    Ref::Nativa(_) => None,
                };
                s.insert(final_.unwrap_or_else(|| seguro(nome, self.py)));
            }
        }
        self.externos.insert(escopo, s.clone());
        s
    }

    fn usar(&mut self, e: &Expr, nome: &str, atribui: bool) {
        if self.fase2 {
            return;
        }
        if let Some(r) = self.a.refs.get(&e.id) {
            self.usos.push(Ref1 {
                escopo: self.escopo(),
                cadeia: self.pilha.iter().rev().map(|(s, _)| *s).collect(),
                r: *r,
                nome: nome.to_string(),
                atribui,
            });
        }
    }

    fn instrs(&mut self, v: &[Instr]) {
        for i in v {
            self.instr(i);
        }
    }

    fn bloco(&mut self, b: &Bloco) {
        self.entrar_bloco();
        self.instrs(&b.instrucoes);
        self.sair_bloco();
    }

    fn alvo(&mut self, a: &Alvo) {
        for d in a.nomes() {
            self.declarar(d);
        }
    }

    fn alvo_atribuicao(&mut self, e: &Expr) {
        match &e.tipo {
            ExprK::Nome(n) => self.usar(e, n, true),
            ExprK::Tupla(itens) | ExprK::Vetor(itens) => {
                for x in itens {
                    self.alvo_atribuicao(x);
                }
            }
            _ => self.expr(e),
        }
    }

    fn instr(&mut self, i: &Instr) {
        match &i.tipo {
            InstrK::Var { alvo, valor, .. } => {
                if let Some(v) = valor {
                    self.expr(v);
                }
                self.alvo(alvo);
            }
            InstrK::Funcao(f) => {
                if let Some(d) = &f.nome {
                    self.declarar(d);
                }
                self.funcao(f, false);
            }
            InstrK::Expr(e) => self.expr(e),
            InstrK::Atribuicao { alvo, valor, .. } => {
                self.expr(valor);
                self.alvo_atribuicao(alvo);
            }
            InstrK::Incremento { alvo, .. } => self.alvo_atribuicao(alvo),
            InstrK::Se { cond, entao, senao } => {
                self.expr(cond);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.instr(s);
                }
            }
            InstrK::Enquanto { cond, corpo, .. }
            | InstrK::Fazer { corpo, cond, .. }
            | InstrK::Repita { corpo, cond, .. } => {
                self.expr(cond);
                self.bloco(corpo);
            }
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                corpo,
                ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                if let Some(p) = passo {
                    self.expr(p);
                }
                self.entrar_bloco();
                self.declarar(var);
                self.bloco(corpo);
                self.sair_bloco();
            }
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                ..
            } => {
                self.expr(iteravel);
                self.entrar_bloco();
                self.alvo(alvo);
                self.bloco(corpo);
                self.sair_bloco();
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                ..
            } => {
                self.entrar_bloco();
                if let Some(x) = inicio {
                    self.instr(x);
                }
                if let Some(c) = cond {
                    self.expr(c);
                }
                if let Some(x) = passo {
                    self.instr(x);
                }
                self.bloco(corpo);
                self.sair_bloco();
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                self.expr(valor);
                for c in casos {
                    self.entrar_bloco();
                    for p in &c.padroes {
                        self.padrao_caso(p);
                    }
                    if let Some(g) = &c.guarda {
                        self.expr(g);
                    }
                    self.bloco(&c.corpo);
                    self.sair_bloco();
                }
                if let Some(b) = padrao {
                    self.bloco(b);
                }
            }
            InstrK::Retorna(e) => {
                if let Some(e) = e {
                    self.expr(e);
                }
            }
            InstrK::SustarValor { valor, .. } | InstrK::Produzir(valor) => self.expr(valor),
            InstrK::Sustar(_) | InstrK::Continua(_) => {}
            InstrK::Assercao { cond, mensagem } => {
                self.expr(cond);
                if let Some(m) = mensagem {
                    self.expr(m);
                }
            }
            InstrK::Bloco(b) => {
                // blocos sintéticos (`var a, b = ...`) não abrem escopo
                if b.span == gandr_diagnosticos::Span::new(0, 0) {
                    self.instrs(&b.instrucoes)
                } else {
                    self.bloco(b)
                }
            }
            InstrK::Classe(c) => {
                self.declarar(&c.nome);
                self.classe(c);
            }
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => {
                self.bloco(corpo);
                for p in pegues {
                    self.entrar_bloco();
                    if let Some(d) = &p.decl {
                        self.declarar(d);
                    }
                    if let Some(f) = &p.filtro {
                        self.expr(f);
                    }
                    self.bloco(&p.corpo);
                    self.sair_bloco();
                }
                if let Some(b) = senao {
                    self.bloco(b);
                }
                if let Some(b) = finalmente {
                    self.bloco(b);
                }
            }
            InstrK::Falhar(e) => self.expr(e),
            InstrK::Tendo { valor, decl, corpo } => {
                self.expr(valor);
                self.entrar_bloco();
                self.declarar(decl);
                self.bloco(corpo);
                self.sair_bloco();
            }
            InstrK::Importar(imp) => match &imp.forma {
                FormaImportacao::Modulo(d) | FormaImportacao::Tudo(d) => self.declarar(d),
                FormaImportacao::Nomes(v) => {
                    for (_, _, d) in v {
                        self.declarar(d);
                    }
                }
            },
            InstrK::Exportar(dentro) => self.instr(dentro),
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => {
                self.expr(valor);
                self.entrar_bloco();
                self.padrao(padrao);
                self.bloco(entao);
                self.sair_bloco();
                if let Some(s) = senao {
                    self.instr(s);
                }
            }
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                ..
            } => {
                self.expr(valor);
                self.entrar_bloco();
                self.padrao(padrao);
                self.bloco(corpo);
                self.sair_bloco();
            }
            InstrK::Modulo(_)
            | InstrK::ApelidoTipo { .. }
            | InstrK::Externo(_)
            | InstrK::Invalida => {}
        }
    }

    fn padrao_caso(&mut self, p: &PadraoCaso) {
        let p = gandr_semantica::padrao_de_caso(p);
        self.padrao(&p);
    }

    fn padrao(&mut self, p: &Padrao) {
        let mut exprs = Vec::new();
        p.expressoes(&mut exprs);
        for e in exprs {
            self.expr(e);
        }
        let mut nomes = Vec::new();
        p.nomes(&mut nomes);
        for d in nomes {
            self.declarar(d);
        }
    }

    fn classe(&mut self, c: &Classe) {
        for m in &c.membros {
            match &m.k {
                MembroK::Campo { valor, .. } => {
                    if let Some(v) = valor {
                        self.entrar_escopo(c.id);
                        self.expr(v);
                        self.sair_escopo();
                    }
                }
                MembroK::Metodo { funcao, .. } => self.funcao(funcao, !m.estatico),
            }
        }
    }

    fn funcao(&mut self, f: &Funcao, metodo: bool) {
        self.entrar_escopo(f.id);
        if metodo {
            if let Some(p) = f.params.first() {
                self.isto.insert(p.decl.id);
            }
        }
        // os valores padrão são calculados fora da função
        for p in &f.params {
            if let Some(v) = &p.padrao {
                self.expr(v);
            }
        }
        for p in &f.params {
            self.declarar(&p.decl);
        }
        match &f.corpo {
            CorpoFuncao::Bloco(b) => self.bloco(b),
            CorpoFuncao::Expr(e) => self.expr(e),
        }
        self.sair_escopo();
    }

    fn expr(&mut self, e: &Expr) {
        match &e.tipo {
            ExprK::Nome(n) => self.usar(e, n, false),
            ExprK::Tarefa(x) | ExprK::Aguardar(x) => self.expr(x),
            ExprK::Interpolacao(partes) => {
                for p in partes {
                    if let ParteInterp::Expr { expr, .. } = p {
                        self.expr(expr);
                    }
                }
            }
            ExprK::Vetor(v) | ExprK::Tupla(v) | ExprK::Conjunto(v) => {
                for x in v {
                    self.expr(x);
                }
            }
            ExprK::Dicionario(v) => {
                for (k, x) in v {
                    self.expr(k);
                    self.expr(x);
                }
            }
            ExprK::Unaria(_, x)
            | ExprK::CampoTupla(x, _)
            | ExprK::Desembrulhar(x)
            | ExprK::TipoDe(x)
            | ExprK::ImportarDinamico(x) => self.expr(x),
            ExprK::Eh { valor, .. } => self.expr(valor),
            ExprK::Binaria(_, a, b)
            | ExprK::Logica(_, a, b)
            | ExprK::Coalescencia(a, b)
            | ExprK::Indice(a, b) => {
                self.expr(a);
                self.expr(b);
            }
            ExprK::Comparacao(a, cadeia) => {
                self.expr(a);
                for (_, b, _) in cadeia {
                    self.expr(b);
                }
            }
            ExprK::Ternario(a, b, c) => {
                self.expr(a);
                self.expr(b);
                self.expr(c);
            }
            ExprK::Chamada { funcao, args } => {
                self.expr(funcao);
                for a in args {
                    self.expr(&a.valor);
                }
            }
            ExprK::Membro { objeto, .. } => {
                self.usar(e, "", false);
                self.expr(objeto)
            }
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => {
                self.expr(objeto);
                for x in [inicio, fim, passo].into_iter().flatten() {
                    self.expr(x);
                }
            }
            ExprK::Seguro { objeto, corpo } => {
                self.expr(objeto);
                self.expr(corpo);
            }
            ExprK::Lambda(f) => self.funcao(f, false),
            ExprK::Intervalo {
                inicio, fim, passo, ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                if let Some(p) = passo {
                    self.expr(p);
                }
            }
            ExprK::Compreensao(c) => {
                // a compreensão tem escopo próprio nos dois alvos
                self.entrar_escopo(e.id);
                for cl in &c.clausulas {
                    match cl {
                        Clausula::Para { alvo, iteravel } => {
                            self.expr(iteravel);
                            self.alvo(alvo);
                        }
                        Clausula::Se(x) => self.expr(x),
                    }
                }
                self.expr(&c.elemento);
                if let Some(v) = &c.valor {
                    self.expr(v);
                }
                self.sair_escopo();
            }
            ExprK::Laco { laco, senao } => {
                // vira uma função auxiliar (Python) ou uma função imediata (JavaScript)
                self.entrar_escopo(e.id);
                self.instr(laco);
                if let Some(s) = senao {
                    self.expr(s);
                }
                self.sair_escopo();
            }
            ExprK::Novo { args, .. } => {
                for a in args {
                    self.expr(&a.valor);
                }
            }
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Texto(_)
            | ExprK::Caractere(_)
            | ExprK::Regex { .. }
            | ExprK::Grande(_)
            | ExprK::Logico(_)
            | ExprK::Nulo
            | ExprK::Alvo
            | ExprK::Super { .. }
            | ExprK::Invalida => {}
        }
    }
}

pub fn eh_simples(e: &Expr) -> bool {
    match &e.tipo {
        ExprK::Nome(_) | ExprK::Inteiro(_) | ExprK::Real(_) | ExprK::Texto(_) => true,
        ExprK::Unaria(OpUn::Neg, x) => matches!(x.tipo, ExprK::Inteiro(_) | ExprK::Real(_)),
        ExprK::Membro { objeto, .. } => eh_simples(objeto),
        _ => false,
    }
}

/// Os métodos da biblioteca que não mudam o tamanho de quem os chama.
const SEM_MUDAR_O_TAMANHO: &[&str] = &[
    "absoluto",
    "algum",
    "arredondar",
    "chaves",
    "codigo",
    "comecaCom",
    "contar",
    "contem",
    "copiar",
    "dividir",
    "enumerar",
    "fatiar",
    "filtrar",
    "formatar",
    "inclui",
    "indice",
    "itens",
    "juntar",
    "maiusculo",
    "mapear",
    "maximo",
    "media",
    "minimo",
    "minusculo",
    "obter",
    "ordenar",
    "paraInteiro",
    "paraReal",
    "paraTexto",
    "primeiro",
    "reduzir",
    "somar",
    "tamanho",
    "terminaCom",
    "todos",
    "trocar",
    "ultimo",
    "valores",
    "vazio",
];

/// `e` vale o mesmo em todas as voltas do laço que tem este corpo? O Gandr
/// calcula o fim e o passo do `para` uma vez só, antes da primeira volta; o
/// `for` do Java e do JavaScript calcularia de novo a cada volta.
pub(crate) fn fixo_no_laco(e: &Expr, corpo: Option<&Bloco>, a: &Analise) -> bool {
    /// O que `e` lê: uma variável, um campo, ou só o tamanho de uma coleção.
    #[derive(PartialEq)]
    enum Le {
        Valor,
        Campo,
        Tamanho,
        /// O tamanho de um item (`tamanho(m[0])`).
        TamanhoDoItem,
    }
    let de_fora = |x: &Expr| match a.refs.get(&x.id) {
        Some(Ref::Local(d)) => a.capturadas.contains(d),
        _ => true,
    };
    fn ler<'x>(e: &'x Expr, a: &Analise, l: &mut Vec<(Le, &'x Expr, &'x str)>) -> bool {
        match &e.tipo {
            ExprK::Inteiro(_) | ExprK::Real(_) => true,
            ExprK::Nome(n) => {
                l.push((Le::Valor, e, n));
                true
            }
            ExprK::Unaria(OpUn::Neg, x) => ler(x, a, l),
            ExprK::Binaria(_, x, y) => ler(x, a, l) && ler(y, a, l),
            ExprK::Membro { objeto, nome, .. } => {
                l.push((Le::Campo, objeto, nome));
                matches!(objeto.tipo, ExprK::Nome(_))
            }
            ExprK::Chamada { funcao, args } => {
                let de = match (&funcao.tipo, args.as_slice()) {
                    (ExprK::Nome(f), [x])
                        if f == "tamanho"
                            && matches!(a.refs.get(&funcao.id), Some(Ref::Nativa(_))) =>
                    {
                        &x.valor
                    }
                    (ExprK::Membro { objeto, nome, .. }, [])
                        if nome == "tamanho" && a.metodos.contains_key(&e.id) =>
                    {
                        objeto
                    }
                    _ => return false,
                };
                match &de.tipo {
                    ExprK::Nome(n) => {
                        l.push((Le::Tamanho, de, n));
                        true
                    }
                    ExprK::Indice(m, i) => {
                        let ExprK::Nome(n) = &m.tipo else {
                            return false;
                        };
                        l.push((Le::TamanhoDoItem, m, n));
                        ler(i, a, l)
                    }
                    _ => false,
                }
            }
            _ => false,
        }
    }
    let mut lidos = Vec::new();
    if !ler(e, a, &mut lidos) {
        return false;
    }
    let Some(corpo) = corpo else {
        return true;
    };
    fn escreve(alvo: &Expr, lidos: &[(Le, &Expr, &str)]) -> bool {
        match &alvo.tipo {
            ExprK::Nome(n) => lidos.iter().any(|(k, _, m)| *k != Le::Campo && n == m),
            ExprK::Membro { nome, .. } => {
                lidos.iter().any(|(k, _, m)| *k == Le::Campo && nome == m)
            }
            ExprK::Tupla(v) => v.iter().any(|x| escreve(x, lidos)),
            ExprK::Indice(v, _) => {
                matches!(&v.tipo, ExprK::Nome(n)
                    if lidos.iter().any(|(k, _, m)| *k == Le::TamanhoDoItem && n == m))
            }
            _ => true,
        }
    }
    // uma função do programa pode mudar uma global, um campo ou uma coleção
    let chamada_muda = lidos.iter().any(|(k, x, _)| *k != Le::Valor || de_fora(x));
    let mut fixo = true;
    crate::tipado::visita::instrs(&corpo.instrucoes, 0, &mut |no, _| match no {
        crate::tipado::visita::No::Instr(i) => {
            if let InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } = &i.tipo {
                fixo &= !escreve(alvo, &lidos);
            }
        }
        crate::tipado::visita::No::Expr(x) if chamada_muda => match &x.tipo {
            ExprK::Chamada { funcao, .. } => {
                fixo &= match a.metodos.get(&x.id) {
                    Some(m) => {
                        let nome = gandr_semantica::nativas::METODOS[*m as usize].nome;
                        SEM_MUDAR_O_TAMANHO.contains(&nome)
                    }
                    None => matches!(a.refs.get(&funcao.id), Some(Ref::Nativa(_))),
                };
            }
            ExprK::Novo { .. } => fixo = false,
            _ => {}
        },
        _ => {}
    });
    fixo
}

/// Os métodos que põem, tiram ou mudam de lugar os itens da própria coleção.
const MUDAM_A_COLECAO: &[&str] = &[
    "adicionar",
    "definirSeAusente",
    "embaralhar",
    "empilhar",
    "encaixar",
    "inserir",
    "limpar",
    "ordenar",
    "ordenarPor",
    "remover",
    "removerPrimeiro",
    "removerUltimo",
];

/// O corpo do laço muda a coleção que ele percorre? No dicionário e no
/// conjunto, o Gandr percorre o que havia no começo; no vetor, o laço vê os
/// itens que entram e saem. O `for` das outras linguagens para com um erro ou
/// não termina.
pub(crate) fn muda_no_laco(
    alvo: &Alvo,
    colecao: &Expr,
    corpo: Option<&Bloco>,
    a: &Analise,
) -> bool {
    fn mesma(x: &Expr, y: &Expr, a: &Analise) -> bool {
        match (&x.tipo, &y.tipo) {
            (ExprK::Nome(n), ExprK::Nome(m)) => n == m && a.refs.get(&x.id) == a.refs.get(&y.id),
            (
                ExprK::Membro {
                    objeto: o, nome: n, ..
                },
                ExprK::Membro {
                    objeto: p, nome: m, ..
                },
            ) => n == m && mesma(o, p, a),
            _ => false,
        }
    }
    let Some(corpo) = corpo else {
        return false;
    };
    let vetor = matches!(
        a.tipos.get(&colecao.id),
        Some(gandr_semantica::Tipo::Vetor(_))
    );
    // `d[k] = ...` com a chave da volta não mexe no que falta percorrer
    let chave = match alvo {
        Alvo::Nome(d) => Some(&d.nome),
        Alvo::Tupla(v, _) => match v.first() {
            Some(Alvo::Nome(d)) => Some(&d.nome),
            _ => None,
        },
        _ => None,
    };
    let mut muda = false;
    crate::tipado::visita::instrs(&corpo.instrucoes, 0, &mut |no, _| match no {
        crate::tipado::visita::No::Instr(i) => {
            let (InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. }) = &i.tipo
            else {
                return;
            };
            if let (false, ExprK::Indice(c, k)) = (vetor, &alvo.tipo) {
                let da_volta = matches!(&k.tipo, ExprK::Nome(n) if Some(n) == chave);
                muda |= !da_volta && mesma(c, colecao, a);
            }
        }
        crate::tipado::visita::No::Expr(x) => {
            if let ExprK::Chamada { funcao, .. } = &x.tipo {
                if let ExprK::Membro { objeto, nome, .. } = &funcao.tipo {
                    muda |= MUDAM_A_COLECAO.contains(&nome.as_str()) && mesma(objeto, colecao, a);
                }
            }
        }
        _ => {}
    });
    muda
}

/// A expressão chama alguma função (que pode mudar algo). Só olha as contas
/// comuns numa posição de vetor.
pub fn tem_chamada(e: &Expr) -> bool {
    match &e.tipo {
        ExprK::Chamada { .. } | ExprK::Novo { .. } => true,
        ExprK::Unaria(_, x) => tem_chamada(x),
        ExprK::Binaria(_, x, y) | ExprK::Indice(x, y) => tem_chamada(x) || tem_chamada(y),
        ExprK::Membro { objeto, .. } => tem_chamada(objeto),
        ExprK::Ternario(c, x, y) => tem_chamada(c) || tem_chamada(x) || tem_chamada(y),
        ExprK::Interpolacao(ps) => ps
            .iter()
            .any(|p| matches!(p, ParteInterp::Expr { expr, .. } if tem_chamada(expr))),
        _ => false,
    }
}

/// Um valor que o programa só conhece como `Comparável`: `T: Comparável<T>` ou
/// a própria interface. Ele pode ser um objeto, um número ou um texto.
pub fn so_comparavel(t: &Tipo) -> bool {
    match t {
        Tipo::Generico(..) => true,
        Tipo::Objeto(c) => c.nome.split('<').next() == Some("Comparavel"),
        _ => false,
    }
}
