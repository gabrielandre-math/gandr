//! Nomes das variáveis no Java e no C#.
//!
//! O Gandr deixa um bloco de dentro esconder uma variável de fora com o mesmo
//! nome (com o aviso W0102). O Java e o C# não deixam: uma variável local não
//! pode ter o nome de outra que ainda vale no mesmo método, nem dentro de uma
//! função anônima. No C# a regra vale até para uma variável de fora
//! declarada depois do bloco. Aqui cada declaração ganha um nome que não
//! colide (`x`, `x2`, `x3`), e as palavras reservadas ganham `_` no fim (Java)
//! ou `@` na frente (C#).

use super::Dialeto;
use gandr_sintaxe::ast::*;
use std::collections::{HashMap, HashSet};

pub(crate) const RESERVADAS_JAVA: &[&str] = &[
    "abstract",
    "assert",
    "boolean",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "class",
    "const",
    "continue",
    "default",
    "do",
    "double",
    "else",
    "enum",
    "extends",
    "final",
    "finally",
    "float",
    "for",
    "goto",
    "if",
    "implements",
    "import",
    "instanceof",
    "int",
    "interface",
    "long",
    "native",
    "new",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "short",
    "static",
    "strictfp",
    "super",
    "switch",
    "synchronized",
    "this",
    "throw",
    "throws",
    "transient",
    "try",
    "void",
    "volatile",
    "while",
    "true",
    "false",
    "null",
    "var",
    "record",
    "yield",
    "sealed",
    "permits",
    "_",
    "args",
    "Gandr",
    "System",
    "Math",
    "List",
    "Map",
    "Set",
    "Objects",
    "Arrays",
    "Collections",
    "String",
    "Long",
    "Double",
    "Integer",
    "Character",
    "Boolean",
    "Object",
    "Intervalo",
    "Ref",
    "Tupla2",
    "Tupla3",
    "Tupla4",
    "Tupla5",
    "Tupla6",
    "ArrayList",
    "LinkedHashMap",
    "LinkedHashSet",
    "Optional",
    "Comparator",
    "Function",
    "Supplier",
    "Consumer",
    "Runnable",
    "BiFunction",
    "BiConsumer",
    "BigInteger",
    "BigDecimal",
];

pub(crate) const RESERVADAS_CS: &[&str] = &[
    "abstract",
    "as",
    "base",
    "bool",
    "break",
    "byte",
    "case",
    "catch",
    "char",
    "checked",
    "class",
    "const",
    "continue",
    "decimal",
    "default",
    "delegate",
    "do",
    "double",
    "else",
    "enum",
    "event",
    "explicit",
    "extern",
    "false",
    "finally",
    "fixed",
    "float",
    "for",
    "foreach",
    "goto",
    "if",
    "implicit",
    "in",
    "int",
    "interface",
    "internal",
    "is",
    "lock",
    "long",
    "namespace",
    "new",
    "null",
    "object",
    "operator",
    "out",
    "override",
    "params",
    "private",
    "protected",
    "public",
    "readonly",
    "ref",
    "return",
    "sbyte",
    "sealed",
    "short",
    "sizeof",
    "stackalloc",
    "static",
    "string",
    "struct",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "uint",
    "ulong",
    "unchecked",
    "unsafe",
    "ushort",
    "using",
    "virtual",
    "void",
    "volatile",
    "while",
    "value",
    "var",
    "record",
    "args",
    "_",
];

const OUTROS_CS: &[&str] = &[
    "Gandr",
    "Console",
    "Math",
    "List",
    "Dictionary",
    "HashSet",
    "String",
    "Object",
    "Intervalo",
    "Func",
    "Action",
    "Enumerable",
    "BigInteger",
    "Task",
];

/// Nome que não colide com palavras do Java ou do C#.
pub(crate) fn seguro(nome: &str, d: Dialeto) -> String {
    match d {
        Dialeto::Java => {
            if RESERVADAS_JAVA.contains(&nome) {
                format!("{nome}_")
            } else {
                nome.to_string()
            }
        }
        Dialeto::CSharp => {
            if nome == "_" || nome == "args" || nome == "value" || nome == "var" || nome == "record"
            {
                format!("{nome}_")
            } else if RESERVADAS_CS.contains(&nome) {
                format!("@{nome}")
            } else if OUTROS_CS.contains(&nome) {
                format!("{nome}_")
            } else {
                nome.to_string()
            }
        }
    }
}

pub(crate) struct Nomeador {
    d: Dialeto,
    pub nomes: HashMap<Id, String>,
    /// Escopos abertos do método atual, com os nomes finais.
    escopos: Vec<HashSet<String>>,
}

impl Nomeador {
    pub fn novo(d: Dialeto) -> Self {
        Nomeador {
            d,
            nomes: HashMap::new(),
            escopos: vec![HashSet::new()],
        }
    }

    fn declarar(&mut self, decl: &Decl) {
        let base = seguro(&decl.nome, self.d);
        let ocupado = |s: &str, esc: &[HashSet<String>]| {
            let n = esc.len();
            esc[..n.saturating_sub(1)].iter().any(|e| e.contains(s))
        };
        let mut nome = base.clone();
        let mut k = 2;
        while ocupado(&nome, &self.escopos) {
            nome = format!("{base}{k}");
            k += 1;
        }
        if let Some(e) = self.escopos.last_mut() {
            e.insert(nome.clone());
        }
        self.nomes.insert(decl.id, nome);
    }

    fn abrir(&mut self, nomes: impl IntoIterator<Item = String>) {
        self.escopos.push(nomes.into_iter().collect());
    }

    fn fechar(&mut self) {
        self.escopos.pop();
    }

    /// Um método novo: começa sem nomes de fora.
    fn quadro(&mut self, f: impl FnOnce(&mut Self)) {
        let salvos = std::mem::replace(&mut self.escopos, vec![HashSet::new()]);
        f(self);
        self.escopos = salvos;
    }

    pub fn programa(&mut self, p: &Programa) {
        // o `main`: as declarações do topo são o primeiro escopo
        self.escopos = vec![HashSet::new()];
        self.bloco_direto(&p.instrucoes, true);
    }

    fn nomes_diretos(&self, v: &[Instr]) -> Vec<String> {
        let mut r = Vec::new();
        for i in v {
            match &i.tipo {
                InstrK::Var { alvo, .. } => {
                    for d in alvo.nomes() {
                        r.push(seguro(&d.nome, self.d));
                    }
                }
                InstrK::Funcao(f) => {
                    if let Some(n) = &f.nome {
                        r.push(seguro(&n.nome, self.d));
                    }
                }
                InstrK::Exportar(x) => match &x.tipo {
                    InstrK::Var { alvo, .. } => {
                        for d in alvo.nomes() {
                            r.push(seguro(&d.nome, self.d));
                        }
                    }
                    InstrK::Funcao(f) => {
                        if let Some(n) = &f.nome {
                            r.push(seguro(&n.nome, self.d));
                        }
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        r
    }

    fn bloco_direto(&mut self, v: &[Instr], topo: bool) {
        let diretos = self.nomes_diretos(v);
        if topo {
            if let Some(e) = self.escopos.last_mut() {
                e.extend(diretos);
            }
            self.instrs(v, true);
        } else {
            self.abrir(diretos);
            self.instrs(v, false);
            self.fechar();
        }
    }

    fn bloco(&mut self, b: &Bloco) {
        self.bloco_direto(&b.instrucoes, false);
    }

    fn instrs(&mut self, v: &[Instr], topo: bool) {
        for i in v {
            self.instr(i, topo);
        }
    }

    fn funcao(&mut self, f: &Funcao, metodo: bool) {
        let corpo = |s: &mut Self| {
            let params: Vec<String> = f
                .params
                .iter()
                .filter(|p| !(metodo && p.decl.nome == "isto"))
                .map(|p| seguro(&p.decl.nome, s.d))
                .collect();
            s.abrir(params);
            for p in &f.params {
                if metodo && p.decl.nome == "isto" {
                    s.nomes.insert(p.decl.id, "this".into());
                    continue;
                }
                if let Some(e) = &p.padrao {
                    s.expr(e);
                }
                s.declarar(&p.decl);
            }
            match &f.corpo {
                CorpoFuncao::Bloco(b) => s.bloco(b),
                CorpoFuncao::Expr(e) => s.expr(e),
            }
            s.fechar();
        };
        corpo(self);
    }

    fn instr(&mut self, i: &Instr, topo: bool) {
        match &i.tipo {
            InstrK::Var { alvo, valor, .. } => {
                if let Some(v) = valor {
                    self.expr(v);
                }
                for d in alvo.nomes() {
                    if topo {
                        self.nomes.insert(d.id, seguro(&d.nome, self.d));
                    } else {
                        self.declarar(d);
                    }
                }
            }
            InstrK::Funcao(f) => {
                if let Some(n) = &f.nome {
                    if topo {
                        self.nomes.insert(n.id, seguro(&n.nome, self.d));
                    } else {
                        // função de dentro de outra: vira uma variável local
                        self.declarar(n);
                    }
                }
                if topo {
                    self.quadro(|s| s.funcao(f, false));
                } else {
                    self.abrir(Vec::new());
                    self.funcao(f, false);
                    self.fechar();
                }
            }
            InstrK::Exportar(x) => self.instr(x, topo),
            InstrK::Expr(e) => self.expr(e),
            InstrK::Atribuicao { alvo, valor, .. } => {
                self.expr(alvo);
                self.expr(valor);
            }
            InstrK::Incremento { alvo, .. } => self.expr(alvo),
            InstrK::Se { cond, entao, senao } => {
                self.expr(cond);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.instr(s, false);
                }
            }
            InstrK::Enquanto { cond, corpo, .. } => {
                self.expr(cond);
                self.bloco(corpo);
            }
            InstrK::Fazer { corpo, cond, .. } | InstrK::Repita { corpo, cond, .. } => {
                self.bloco(corpo);
                self.expr(cond);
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
                self.abrir([seguro(&var.nome, self.d)]);
                self.declarar(var);
                self.bloco(corpo);
                self.fechar();
            }
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                ..
            } => {
                self.expr(iteravel);
                let dd = self.d;
                self.abrir(alvo.nomes().iter().map(|d| seguro(&d.nome, dd)));
                for d in alvo.nomes() {
                    self.declarar(d);
                }
                self.bloco(corpo);
                self.fechar();
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                ..
            } => {
                self.abrir(Vec::new());
                if let Some(x) = inicio {
                    self.instr(x, false);
                }
                if let Some(c) = cond {
                    self.expr(c);
                }
                if let Some(p) = passo {
                    self.instr(p, false);
                }
                self.bloco(corpo);
                self.fechar();
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                self.expr(valor);
                for c in casos {
                    self.abrir(Vec::new());
                    for p in &c.padroes {
                        self.padrao_caso(p);
                    }
                    if let Some(g) = &c.guarda {
                        self.expr(g);
                    }
                    self.bloco(&c.corpo);
                    self.fechar();
                }
                if let Some(b) = padrao {
                    self.bloco(b);
                }
            }
            InstrK::Retorna(Some(e)) | InstrK::Falhar(e) => self.expr(e),
            InstrK::SustarValor { valor, .. } => self.expr(valor),
            InstrK::Assercao { cond, mensagem } => {
                self.expr(cond);
                if let Some(m) = mensagem {
                    self.expr(m);
                }
            }
            InstrK::Bloco(b) => self.bloco(b),
            InstrK::Classe(c) => self.classe(c),
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => {
                self.bloco(corpo);
                for p in pegues {
                    self.abrir(Vec::new());
                    if let Some(d) = &p.decl {
                        self.declarar(d);
                    }
                    if let Some(f) = &p.filtro {
                        self.expr(f);
                    }
                    self.bloco(&p.corpo);
                    self.fechar();
                }
                if let Some(b) = senao {
                    self.bloco(b);
                }
                if let Some(b) = finalmente {
                    self.bloco(b);
                }
            }
            InstrK::Tendo { valor, decl, corpo } => {
                self.expr(valor);
                self.abrir(Vec::new());
                self.declarar(decl);
                self.bloco(corpo);
                self.fechar();
            }
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => {
                self.expr(valor);
                self.abrir(Vec::new());
                self.padrao(padrao);
                self.bloco(entao);
                self.fechar();
                if let Some(s) = senao {
                    self.instr(s, false);
                }
            }
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                ..
            } => {
                self.expr(valor);
                self.abrir(Vec::new());
                self.padrao(padrao);
                self.bloco(corpo);
                self.fechar();
            }
            InstrK::Importar(imp) => match &imp.forma {
                FormaImportacao::Modulo(d) | FormaImportacao::Tudo(d) => {
                    self.nomes.insert(d.id, seguro(&d.nome, self.d));
                }
                FormaImportacao::Nomes(v) => {
                    for (_, _, d) in v {
                        self.nomes.insert(d.id, seguro(&d.nome, self.d));
                    }
                }
            },
            _ => {}
        }
    }

    fn classe(&mut self, c: &Classe) {
        if c.tipo == TipoClasse::Extensao {
            // os métodos viram funções do topo: `Texto_gritar(isto)`
            let alvo = c.alvo.as_ref().map(nome_alvo).unwrap_or_default();
            for m in &c.membros {
                if let MembroK::Metodo { funcao, .. } = &m.k {
                    if let Some(n) = &funcao.nome {
                        let nome = format!("{alvo}_{}", n.nome);
                        self.nomes.insert(n.id, seguro(&nome, self.d));
                    }
                    self.quadro(|s| s.funcao(funcao, false));
                }
            }
            return;
        }
        for m in &c.membros {
            match &m.k {
                MembroK::Campo { valor: Some(v), .. } => self.quadro(|s| s.expr(v)),
                MembroK::Metodo { funcao, .. } => {
                    self.quadro(|s| s.funcao(funcao, !m.estatico));
                }
                _ => {}
            }
        }
    }

    fn padrao_caso(&mut self, p: &PadraoCaso) {
        match p {
            PadraoCaso::Valor(e) => self.expr(e),
            PadraoCaso::Variante { ligacoes, .. } => {
                for d in ligacoes {
                    self.declarar(d);
                }
            }
            PadraoCaso::Intervalo { inicio, fim, .. } => {
                self.expr(inicio);
                self.expr(fim);
            }
            PadraoCaso::Completo(p) => self.padrao(p),
        }
    }

    fn padrao(&mut self, p: &Padrao) {
        match p {
            Padrao::Valor(e) => self.expr(e),
            Padrao::Nome(d) => self.declarar(d),
            Padrao::Tipo { decl: Some(d), .. } => self.declarar(d),
            Padrao::Construtor { campos, .. } => {
                for c in campos {
                    self.padrao(&c.padrao);
                }
            }
            Padrao::Tupla(v, _) | Padrao::Alternativas(v, _) => {
                for x in v {
                    self.padrao(x);
                }
            }
            Padrao::Vetor { itens, resto, .. } => {
                for x in itens {
                    self.padrao(x);
                }
                if let Some(RestoPadrao { decl: Some(d), .. }) = resto {
                    self.declarar(d);
                }
            }
            _ => {}
        }
    }

    fn alvo(&mut self, a: &Alvo) {
        for d in a.nomes() {
            self.declarar(d);
        }
    }

    fn expr(&mut self, e: &Expr) {
        match &e.tipo {
            ExprK::Lambda(f) => {
                self.abrir(Vec::new());
                self.funcao(f, false);
                self.fechar();
            }
            ExprK::Compreensao(c) => {
                self.abrir(Vec::new());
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
                self.fechar();
            }
            ExprK::Laco { laco, senao } => {
                self.abrir(Vec::new());
                self.instr(laco, false);
                if let Some(s) = senao {
                    self.expr(s);
                }
                self.fechar();
            }
            _ => {
                let mut filhos: Vec<&Expr> = Vec::new();
                super::visita::expr(e, 0, &mut |n, _| {
                    if let super::visita::No::Expr(x) = n {
                        filhos.push(x);
                    }
                });
                // o primeiro é a própria expressão; as de dentro de funções
                // anônimas e compreensões vêm pela recursão acima
                let mut pular: HashSet<Id> = HashSet::new();
                for x in filhos.into_iter().skip(1) {
                    if pular.contains(&x.id) {
                        continue;
                    }
                    if matches!(
                        x.tipo,
                        ExprK::Lambda(_) | ExprK::Compreensao(_) | ExprK::Laco { .. }
                    ) {
                        super::visita::expr(x, 0, &mut |n, _| {
                            if let super::visita::No::Expr(y) = n {
                                pular.insert(y.id);
                            }
                        });
                        self.expr(x);
                    }
                }
            }
        }
    }
}

/// O tipo estendido, para o nome das funções: `Texto`, `InteiroVetor`.
fn nome_alvo(t: &TipoAst) -> String {
    match t {
        TipoAst::Nome { nome, .. } => {
            let n = gandr_diagnosticos::sem_acentos(nome);
            let mut c = n.chars();
            match c.next() {
                Some(p) => p.to_uppercase().chain(c).collect(),
                None => String::new(),
            }
        }
        TipoAst::Vetor(x, _) => format!("{}Vetor", nome_alvo(x)),
        TipoAst::Opcional(x, _) => format!("{}Opcional", nome_alvo(x)),
        _ => "Tipo".into(),
    }
}
