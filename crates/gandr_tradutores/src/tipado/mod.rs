//! Tradução para as linguagens com tipos declarados: Java e C#.
//!
//! O Python e o JavaScript decidem o tipo de cada valor ao rodar; o Java e o
//! C# querem o tipo escrito em cada declaração. O verificador do Gandr já
//! sabe o tipo de cada expressão, então a tradução escreve `long`, `double`,
//! `String`, `List<Long>` e as classes do programa com os nomes que o aluno
//! deu. O programa vira uma classe com o nome do arquivo: as funções do topo
//! viram métodos estáticos, as variáveis do topo que as funções usam viram
//! campos estáticos, o resto do topo vai para o `main` (o `Main` do C#) e as
//! classes, registros e enumerações ficam dentro dela.
//!
//! O que o Java e o C# não têm pronto do mesmo jeito (mostrar um valor como
//! o `escreva` do Gandr mostra, ler da entrada, as tuplas com nome, os
//! intervalos e os erros com os nomes do Gandr) fica num arquivo de apoio,
//! `Gandr.java` ou `Gandr.cs`.

mod bib;
mod expr;
mod instr;
mod nomes;
mod padroes;
mod poo;
pub(crate) mod visita;

use crate::ModuloEntrada;
use gandr_diagnosticos::{Diagnostico, Span};
use gandr_semantica::{Analise, Conversao, Ref, Tipo};
use gandr_sintaxe::ast::*;
use std::collections::{HashMap, HashSet};
use visita::No;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dialeto {
    Java,
    CSharp,
}

// Precedências (as do Java e do C#, que são iguais no que importa aqui).
pub(crate) const P_LAMBDA: u8 = 1;
pub(crate) const P_TERN: u8 = 2;
pub(crate) const P_OU: u8 = 3;
pub(crate) const P_E: u8 = 4;
pub(crate) const P_BOU: u8 = 5;
pub(crate) const P_BXOU: u8 = 6;
pub(crate) const P_BE: u8 = 7;
pub(crate) const P_IGUAL: u8 = 8;
pub(crate) const P_REL: u8 = 9;
pub(crate) const P_DESL: u8 = 10;
pub(crate) const P_SOMA: u8 = 11;
pub(crate) const P_MUL: u8 = 12;
pub(crate) const P_UN: u8 = 13;
pub(crate) const P_PRIM: u8 = 15;

/// Uma expressão traduzida.
#[derive(Debug, Clone)]
pub(crate) struct Cod {
    pub s: String,
    /// Precedência do operador mais de fora.
    pub p: u8,
    /// O valor é um `int` do Java ou do C# (literal pequeno, `size()`,
    /// `length()`): num lugar que guarda `Long` ou `object` ele precisa
    /// virar `long` antes.
    pub int: bool,
    /// O valor está em caixa (`Long`, `Double`, `Boolean`): saiu de uma
    /// coleção, de um genérico ou de uma função anônima.
    pub caixa: bool,
}

impl Cod {
    pub fn novo(s: impl Into<String>, p: u8) -> Cod {
        Cod {
            s: s.into(),
            p,
            int: false,
            caixa: false,
        }
    }
    pub fn prim(s: impl Into<String>) -> Cod {
        Cod::novo(s, P_PRIM)
    }
    pub fn int(mut self) -> Cod {
        self.int = true;
        self
    }
    pub fn caixa(mut self) -> Cod {
        self.caixa = true;
        self
    }
    /// O texto com parênteses se a precedência for menor que `min`.
    pub fn em(&self, min: u8) -> String {
        if self.p < min {
            format!("({})", self.s)
        } else {
            self.s.clone()
        }
    }
}

/// Uma classe (ou registro, enumeração, interface) de algum arquivo.
#[derive(Clone)]
pub(crate) struct InfoClasse<'a> {
    pub classe: &'a Classe,
    /// Classe principal do arquivo que declara a classe (`Geometria`).
    pub modulo: String,
}

/// Uma função ou variável do topo de outro arquivo do programa.
pub(crate) struct Externo<'a> {
    /// Classe principal do arquivo (`Geometria`).
    pub modulo: String,
    /// Nome no alvo (`áreaCírculo`, no C# `ÁreaCírculo`).
    pub nome: String,
    pub funcao: Option<&'a Funcao>,
    /// Caminho do arquivo (`<biblioteca>/algoritmos.gandr`).
    pub caminho: String,
}

/// Uma função aberta durante a tradução.
pub(crate) struct FuncaoAberta {
    /// Tipo que o `return` devolve.
    pub retorno: Tipo,
    /// Função anônima do Java (o `return` volta em caixa).
    pub anonima: bool,
}

/// Um laço aberto (para saber se `pare` está dentro de um).
pub(crate) struct Laco;

pub(crate) struct Emissor<'a> {
    pub d: Dialeto,
    pub m: &'a ModuloEntrada<'a>,
    pub a: &'a Analise,
    pub nomes: HashMap<Id, String>,
    /// Global do topo -> declaração.
    pub global_decl: HashMap<u32, Id>,
    /// Variáveis do topo que viram campos estáticos.
    pub estaticos: HashSet<Id>,
    /// Variáveis locais que funções anônimas capturam e mudam (Java: `Ref<T>`).
    pub em_ref: HashSet<Id>,
    /// Variáveis e parâmetros que o programa muda depois de declarar.
    pub mudadas: HashSet<Id>,
    /// Variáveis de `para` numérico capturadas: cada volta usa uma cópia.
    pub copias_laco: HashSet<Id>,
    /// Valores espalhados numa chamada da biblioteca (`v.adicionar(...lista)`),
    /// com `true` quando o parâmetro variádico é `qualquer` (`Object...`).
    pub espalhados: HashMap<Id, bool>,
    /// Nomes trocados por um tempo (a cópia da variável do laço).
    pub troca: HashMap<Id, String>,
    /// Parâmetros que chegam com outro tipo de número: o código de cada uso
    /// (`(double) x`).
    pub usos: HashMap<Id, Cod>,
    /// Partes de um alvo que já foram para uma variável (`v[próximo()] += 1`).
    pub lugares: HashMap<Id, Cod>,
    /// Métodos (classe e nome) que no Java devolvem o que a mãe ou a interface
    /// diz (real), e não o que a classe escreve (inteiro).
    pub alargados: HashMap<(String, String), Tipo>,
    /// Funções do programa pela declaração do nome.
    pub funcoes: HashMap<Id, &'a Funcao>,
    pub diags: Vec<Diagnostico>,
    linhas: Vec<String>,
    ind: usize,
    temp: u32,
    pub lacos: Vec<Laco>,
    /// Laços usados como valor: (quantos laços havia antes dele, rótulo).
    pub lacos_valor: Vec<(usize, Option<String>)>,
    pub abertas: Vec<FuncaoAberta>,
    /// Objeto de cada `?.` aberto.
    pub alvos: Vec<String>,
    pub classes: HashMap<String, InfoClasse<'a>>,
    /// Variante -> enumerações que a têm.
    pub variantes: HashMap<String, Vec<String>>,
    /// Classe aberta.
    pub classe_atual: Vec<String>,
    /// `Tipo::Objeto` de cada classe sem genéricos, pelo nome.
    pub tipos_de_classe: HashMap<String, Tipo>,
    /// Alvo de atribuição: o nome sai sem a conversão do estreitamento.
    pub sem_estreito: bool,
    /// Nome da classe principal (o do arquivo).
    pub principal: String,
    /// O arquivo é um módulo importado (não tem `main`; o topo vira `iniciar()`).
    pub biblioteca: bool,
    /// Classe principal de cada arquivo do programa, pelo caminho.
    pub principais: HashMap<String, String>,
    /// Funções e variáveis do topo dos outros arquivos, pelo global.
    pub externos: HashMap<u32, Externo<'a>>,
    /// Análises dos outros arquivos (os tipos dos parâmetros das funções importadas).
    pub outras: Vec<&'a Analise>,
    /// Apelidos de módulo (`importar tudo como geo`): apelido -> classe principal.
    pub apelidos_modulo: HashMap<String, String>,
    /// Campos estáticos, métodos e classes já traduzidos.
    campos: Vec<String>,
    metodos: Vec<String>,
    /// Métodos de extensão deste arquivo: global da função -> a função.
    pub extensoes: HashMap<u32, &'a Funcao>,
    tipos_internos: Vec<String>,
}

impl<'a> Emissor<'a> {
    pub fn novo(d: Dialeto, m: &'a ModuloEntrada<'a>, todos: &'a [ModuloEntrada<'a>]) -> Self {
        let mut nomeador = nomes::Nomeador::novo(d);
        nomeador.programa(m.programa);
        // a classe principal de cada arquivo: nomes diferentes entre todos
        let mut por_arquivo: Vec<Vec<&'a Classe>> = Vec::new();
        let mut nomes_classes: HashSet<String> = HashSet::new();
        for mm in todos {
            let mut v = Vec::new();
            coletar_classes(&mm.programa.instrucoes, &mut |c: &'a Classe| {
                nomes_classes.insert(c.nome.nome.clone());
                v.push(c);
            });
            por_arquivo.push(v);
        }
        let lista = nomes_principais(todos, &nomes_classes);
        let principais: HashMap<String, String> = todos
            .iter()
            .zip(lista.iter())
            .map(|(mm, p)| (mm.caminho.clone(), p.clone()))
            .collect();
        let eu = todos
            .iter()
            .position(|mm| mm.caminho == m.caminho)
            .unwrap_or(0);
        let mut classes: HashMap<String, InfoClasse<'a>> = HashMap::new();
        let mut variantes: HashMap<String, Vec<String>> = HashMap::new();
        // as classes deste arquivo primeiro: num nome repetido, vale a daqui
        let mut ordem: Vec<usize> = vec![eu];
        ordem.extend((0..todos.len()).filter(|k| *k != eu));
        for k in ordem {
            for c in &por_arquivo[k] {
                let c: &'a Classe = c;
                if c.tipo == TipoClasse::Enumeracao {
                    for v in &c.variantes {
                        variantes
                            .entry(v.nome.nome.clone())
                            .or_default()
                            .push(c.nome.nome.clone());
                    }
                }
                let info = InfoClasse {
                    classe: c,
                    modulo: lista[k].clone(),
                };
                if k != eu {
                    // o nome já qualificado (`Geometria.Ponto`) acha a mesma classe
                    classes
                        .entry(format!("{}.{}", lista[k], nomes::seguro(&c.nome.nome, d)))
                        .or_insert_with(|| info.clone());
                }
                classes.entry(c.nome.nome.clone()).or_insert(info);
            }
        }
        // `importar { Ponto como P }` e `importar tudo como geo`
        let mut apelidos_modulo = HashMap::new();
        for i in &m.programa.instrucoes {
            let InstrK::Importar(imp) = &i.tipo else {
                continue;
            };
            let Some(alvo) = m.importacoes.get(&imp.modulo) else {
                continue;
            };
            let Some(k) = todos.iter().position(|mm| &mm.caminho == alvo) else {
                continue;
            };
            match &imp.forma {
                FormaImportacao::Nomes(v) => {
                    for (orig, _, dd) in v {
                        if dd.nome == *orig {
                            continue;
                        }
                        if let Some(c) = por_arquivo[k].iter().find(|c| c.nome.nome == *orig) {
                            let info = InfoClasse {
                                classe: c,
                                modulo: lista[k].clone(),
                            };
                            classes.insert(dd.nome.clone(), info);
                        }
                    }
                }
                FormaImportacao::Tudo(dd) | FormaImportacao::Modulo(dd) => {
                    apelidos_modulo.insert(dd.nome.clone(), lista[k].clone());
                    for c in &por_arquivo[k] {
                        let info = InfoClasse {
                            classe: c,
                            modulo: lista[k].clone(),
                        };
                        classes.insert(format!("{}.{}", dd.nome, c.nome.nome), info);
                    }
                }
            }
        }
        // funções e variáveis do topo dos outros arquivos
        let mut externos = HashMap::new();
        let mut outras = Vec::new();
        for (k, mm) in todos.iter().enumerate() {
            if k == eu {
                continue;
            }
            outras.push(mm.analise);
            let mut nm = nomes::Nomeador::novo(d);
            nm.programa(mm.programa);
            let mut topo: HashMap<Id, Option<&'a Funcao>> = HashMap::new();
            for i in &mm.programa.instrucoes {
                let i = match &i.tipo {
                    InstrK::Exportar(x) => &**x,
                    _ => i,
                };
                match &i.tipo {
                    InstrK::Funcao(f) => {
                        if let Some(n) = &f.nome {
                            topo.insert(n.id, Some(&**f));
                        }
                    }
                    InstrK::Var { alvo, .. } => {
                        for dd in alvo.nomes() {
                            topo.insert(dd.id, None);
                        }
                    }
                    _ => {}
                }
            }
            for (decl, g) in &mm.analise.globais_decl {
                let Some(f) = topo.get(decl).copied() else {
                    continue;
                };
                let nome = nm.nomes.get(decl).cloned().unwrap_or_default();
                let nome = if f.is_some() {
                    poo::pascal_se(&nome, d == Dialeto::Java)
                } else {
                    nome
                };
                externos.insert(
                    *g,
                    Externo {
                        modulo: lista[k].clone(),
                        nome,
                        funcao: f,
                        caminho: mm.caminho.clone(),
                    },
                );
            }
        }
        let mut global_decl = HashMap::new();
        for (d, g) in &m.analise.globais_decl {
            global_decl.insert(*g, *d);
        }
        let mut funcoes = HashMap::new();
        visita::instrs(&m.programa.instrucoes, 0, &mut |n, _| {
            if let No::Instr(i) = n {
                if let InstrK::Funcao(f) = &i.tipo {
                    if let Some(nome) = &f.nome {
                        funcoes.insert(nome.id, &**f);
                    }
                }
            }
        });
        let mut extensoes = HashMap::new();
        for i in &m.programa.instrucoes {
            let i = match &i.tipo {
                InstrK::Exportar(x) => &**x,
                _ => i,
            };
            let InstrK::Classe(c) = &i.tipo else { continue };
            if c.tipo != TipoClasse::Extensao {
                continue;
            }
            for mb in &c.membros {
                if let MembroK::Metodo { funcao, .. } = &mb.k {
                    if let Some(g) = m.analise.extensoes.get(&funcao.id) {
                        extensoes.insert(*g, &**funcao);
                    }
                }
            }
        }
        let principal = lista[eu].clone();
        let mut e = Emissor {
            d,
            m,
            a: m.analise,
            nomes: nomeador.nomes,
            global_decl,
            estaticos: HashSet::new(),
            em_ref: HashSet::new(),
            mudadas: HashSet::new(),
            copias_laco: HashSet::new(),
            espalhados: HashMap::new(),
            troca: HashMap::new(),
            usos: HashMap::new(),
            lugares: HashMap::new(),
            alargados: todos
                .iter()
                .flat_map(|m| &m.analise.retornos_alargados)
                .map(|(k, t)| (k.clone(), t.sem_nativos()))
                .collect(),
            funcoes,
            diags: Vec::new(),
            linhas: Vec::new(),
            ind: 0,
            temp: 0,
            lacos: Vec::new(),
            lacos_valor: Vec::new(),
            abertas: Vec::new(),
            alvos: Vec::new(),
            classes,
            variantes,
            classe_atual: Vec::new(),
            principal,
            biblioteca: eu != 0,
            principais,
            externos,
            outras,
            apelidos_modulo,
            campos: Vec::new(),
            metodos: Vec::new(),
            extensoes,
            tipos_internos: Vec::new(),
            tipos_de_classe: HashMap::new(),
            sem_estreito: false,
        };
        // o tipo de cada classe pelo nome (para tipos escritos que a análise não guardou)
        fn colher(t: &Tipo, m: &mut HashMap<String, Tipo>) {
            match t {
                Tipo::Objeto(c) => {
                    let n = c.nome.split('<').next().unwrap_or(&c.nome).to_string();
                    m.entry(n).or_insert_with(|| t.clone());
                    for a in &c.args {
                        colher(a, m);
                    }
                }
                Tipo::Vetor(x) | Tipo::Opcional(x) | Tipo::Conjunto(x) | Tipo::Tarefa(x) => {
                    colher(x, m)
                }
                Tipo::Dicionario(k, v) => {
                    colher(k, m);
                    colher(v, m);
                }
                Tipo::Funcao(ps, r) => {
                    for p in ps {
                        colher(p, m);
                    }
                    colher(r, m);
                }
                Tipo::Tupla(v) => {
                    for x in v {
                        colher(x, m);
                    }
                }
                // `T` escrito num tipo: o parâmetro de tipo
                Tipo::Generico(_, n) => {
                    m.entry(n.to_string()).or_insert_with(|| t.clone());
                }
                _ => {}
            }
        }
        let mut m = HashMap::new();
        for t in e.a.tipos.values().chain(e.a.tipos_decl.values()) {
            colher(t, &mut m);
        }
        e.tipos_de_classe = m;
        e.analisar_capturas();
        e
    }

    pub fn java(&self) -> bool {
        self.d == Dialeto::Java
    }

    pub fn nome_alvo(&self) -> &'static str {
        match self.d {
            Dialeto::Java => "Java",
            Dialeto::CSharp => "C#",
        }
    }

    // ----- capturas ------------------------------------------------------------------

    /// Quais variáveis do topo viram campos estáticos, quais locais precisam de
    /// `Ref<T>` no Java e quais variáveis de laço precisam de cópia.
    fn analisar_capturas(&mut self) {
        let a = self.a;
        let mut nivel_decl: HashMap<Id, usize> = HashMap::new();
        let mut usos: Vec<(Id, usize)> = Vec::new();
        let mut mudadas: HashSet<Id> = HashSet::new();
        let mut globais_dentro: HashSet<u32> = HashSet::new();
        let mut lacos_numericos: HashSet<Id> = HashSet::new();
        let alvo_local = |e: &Expr| -> Option<Id> {
            if let ExprK::Nome(_) = &e.tipo {
                if let Some(Ref::Local(d)) = a.refs.get(&e.id) {
                    return Some(*d);
                }
            }
            None
        };
        visita::instrs(&self.m.programa.instrucoes, 0, &mut |n, nivel| match n {
            No::Instr(i) => match &i.tipo {
                InstrK::Var { alvo, .. } => {
                    for d in alvo.nomes() {
                        nivel_decl.insert(d.id, nivel);
                    }
                }
                InstrK::Funcao(f) => {
                    if let Some(nome) = &f.nome {
                        nivel_decl.insert(nome.id, nivel);
                    }
                }
                InstrK::ParaNumerico { var, .. } => {
                    nivel_decl.insert(var.id, nivel);
                    lacos_numericos.insert(var.id);
                }
                InstrK::ParaCada { alvo, .. } => {
                    for d in alvo.nomes() {
                        nivel_decl.insert(d.id, nivel);
                    }
                }
                InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } => {
                    if let Some(d) = alvo_local(alvo) {
                        mudadas.insert(d);
                    }
                }
                InstrK::Tente { pegues, .. } => {
                    for p in pegues {
                        if let Some(d) = &p.decl {
                            nivel_decl.insert(d.id, nivel);
                        }
                    }
                }
                _ => {}
            },
            No::Funcao(f) => {
                for p in &f.params {
                    nivel_decl.insert(p.decl.id, nivel + 1);
                }
            }
            No::Expr(e) => {
                if let ExprK::Nome(_) = &e.tipo {
                    match a.refs.get(&e.id) {
                        Some(Ref::Local(d)) => usos.push((*d, nivel)),
                        Some(Ref::Global(g)) if nivel > 0 => {
                            globais_dentro.insert(*g);
                        }
                        _ => {}
                    }
                }
                if let ExprK::Compreensao(c) = &e.tipo {
                    for cl in &c.clausulas {
                        if let Clausula::Para { alvo, .. } = cl {
                            for d in alvo.nomes() {
                                nivel_decl.insert(d.id, nivel + 1);
                            }
                        }
                    }
                }
            }
        });
        // variáveis do topo usadas dentro de funções, métodos e funções anônimas
        // (num módulo importado, todas: os outros arquivos podem usá-las)
        for (g, d) in &self.global_decl {
            if self.biblioteca || globais_dentro.contains(g) {
                self.estaticos.insert(*d);
            }
        }
        self.mudadas = mudadas.clone();
        for (d, nivel) in usos {
            let Some(nd) = nivel_decl.get(&d) else {
                continue;
            };
            if nivel <= *nd {
                continue;
            }
            if lacos_numericos.contains(&d) {
                self.copias_laco.insert(d);
            } else if mudadas.contains(&d) && self.java() {
                self.em_ref.insert(d);
            }
        }
    }

    // ----- saída ---------------------------------------------------------------------

    pub fn linha(&mut self, s: impl AsRef<str>) {
        let s = s.as_ref();
        if s.is_empty() {
            self.linhas.push(String::new());
        } else {
            self.linhas.push(format!("{}{s}", "    ".repeat(self.ind)));
        }
    }

    pub fn abrir(&mut self, cabecalho: impl AsRef<str>) {
        let c = cabecalho.as_ref();
        self.linha(if c.is_empty() {
            "{".to_string()
        } else {
            format!("{c} {{")
        });
        self.ind += 1;
    }

    pub fn fechar(&mut self) {
        self.ind = self.ind.saturating_sub(1);
        self.linha("}");
    }

    /// Volta um nível de indentação sem escrever nada (o `} while (...)` do `fazer`).
    pub fn fechar_sem_linha(&mut self) {
        self.ind = self.ind.saturating_sub(1);
    }

    /// Fecha um bloco e abre outro na mesma linha: `} else {`.
    pub fn emendar(&mut self, cabecalho: impl AsRef<str>) {
        self.ind = self.ind.saturating_sub(1);
        self.linha(format!("}} {} {{", cabecalho.as_ref()));
        self.ind += 1;
    }

    /// Roda `f` guardando as linhas à parte (indentação a partir de zero).
    pub fn capturar(&mut self, f: impl FnOnce(&mut Self)) -> Vec<String> {
        let linhas = std::mem::take(&mut self.linhas);
        let ind = self.ind;
        self.ind = 0;
        f(self);
        self.ind = ind;
        std::mem::replace(&mut self.linhas, linhas)
    }

    /// Bloco escrito dentro de uma expressão: `{\n ... \n}`.
    pub fn bloco_inline(&mut self, f: impl FnOnce(&mut Self)) -> String {
        let ind = self.ind;
        let linhas = self.capturar(f);
        let dentro = "    ".repeat(ind + 1);
        let fim = "    ".repeat(ind);
        let mut s = String::from("{\n");
        for l in linhas {
            if !l.is_empty() {
                s.push_str(&dentro);
                s.push_str(&l);
            }
            s.push('\n');
        }
        s.push_str(&fim);
        s.push('}');
        s
    }

    pub fn novo_temp(&mut self, base: &str) -> String {
        self.temp += 1;
        format!("{base}_{}", self.temp)
    }

    // ----- diagnósticos --------------------------------------------------------------

    pub fn erro(&mut self, codigo: &'static str, msg: String, span: Span, rot: &str) {
        let d = Diagnostico::erro(codigo, msg).em(span, rot.to_string());
        self.diags.push(d);
    }

    /// Uma construção sem tradução fiel. Devolve o comentário que entra no lugar.
    pub fn sem_traducao(&mut self, nome: &str, motivo: &str, span: Span) -> String {
        let alvo = self.nome_alvo();
        let d = Diagnostico::erro("E4001", format!("`{nome}` não tem tradução para {alvo}"))
            .em(span, "sem tradução fiel")
            .explicando(format!("`{nome}` {motivo}"))
            .sugerindo(
                "tire esta parte antes de traduzir, ou use `--forcar` para traduzir com um comentário no lugar",
            );
        self.diags.push(d);
        format!("sem tradução: {nome}")
    }

    /// Algo que o Gandr tem e esta tradução ainda não escreve.
    pub fn ainda_nao(&mut self, o_que: &str, span: Span) -> Cod {
        let alvo = self.nome_alvo();
        self.erro(
            "E4002",
            format!("{o_que} ainda não tem tradução para {alvo}"),
            span,
            "sem equivalente",
        );
        Cod::prim(self.nulo())
    }

    // ----- tipos ---------------------------------------------------------------------

    pub fn tipo(&self, e: &Expr) -> Tipo {
        if let Some(t) = self.a.tipos.get(&e.id) {
            return t.sem_nativos();
        }
        // expressões de outro arquivo (o padrão de um parâmetro importado)
        self.outras
            .iter()
            .find_map(|a| a.tipos.get(&e.id))
            .map(Tipo::sem_nativos)
            .unwrap_or(Tipo::Qualquer)
    }

    pub fn tipo_decl(&self, id: Id) -> Tipo {
        if let Some(t) = self.a.tipos_decl.get(&id) {
            return t.sem_nativos();
        }
        // parâmetros das funções importadas de outro arquivo
        self.outras
            .iter()
            .find_map(|a| a.tipos_decl.get(&id))
            .map(Tipo::sem_nativos)
            .unwrap_or(Tipo::Qualquer)
    }

    pub fn nulo(&self) -> &'static str {
        "null"
    }

    /// Nome do tipo para uma declaração (`long`, `List<Long>`).
    pub fn tj(&self, t: &Tipo) -> String {
        self.tipo_alvo(t, false)
    }

    /// Nome do tipo dentro de um genérico (`Long`, `List<Long>`).
    pub fn tjc(&self, t: &Tipo) -> String {
        self.tipo_alvo(t, true)
    }

    pub fn tipo_alvo(&self, t: &Tipo, caixa: bool) -> String {
        let java = self.java();
        let par = |a: &str, b: &str| {
            if caixa && java {
                a.to_string()
            } else {
                b.to_string()
            }
        };
        match t {
            Tipo::Inteiro => par("Long", "long"),
            Tipo::Real => par("Double", "double"),
            Tipo::Logico => {
                if java {
                    par("Boolean", "boolean")
                } else {
                    "bool".into()
                }
            }
            Tipo::Caractere => par("Character", "char"),
            Tipo::Texto => {
                if java {
                    "String".into()
                } else {
                    "string".into()
                }
            }
            Tipo::Vazio => {
                if caixa && java {
                    "Void".into()
                } else {
                    "void".into()
                }
            }
            Tipo::Nulo
            | Tipo::Qualquer
            | Tipo::Erro
            | Tipo::Var(_)
            | Tipo::Nunca
            | Tipo::Nativo(_) => {
                if java {
                    "Object".into()
                } else {
                    "object".into()
                }
            }
            Tipo::Intervalo => "Intervalo".into(),
            Tipo::Vetor(x) => format!("List<{}>", self.tjc(x)),
            Tipo::Dicionario(k, v) => {
                if java {
                    format!("Map<{}, {}>", self.tjc(k), self.tjc(v))
                } else {
                    format!("Dictionary<{}, {}>", self.tjc(k), self.tjc(v))
                }
            }
            Tipo::Conjunto(x) => {
                if java {
                    format!("Set<{}>", self.tjc(x))
                } else {
                    format!("HashSet<{}>", self.tjc(x))
                }
            }
            Tipo::Tupla(v) => {
                if java {
                    if (2..=6).contains(&v.len()) {
                        let a: Vec<String> = v.iter().map(|x| self.tjc(x)).collect();
                        format!("Tupla{}<{}>", v.len(), a.join(", "))
                    } else {
                        "Tupla".into()
                    }
                } else {
                    let a: Vec<String> = v.iter().map(|x| self.tjc(x)).collect();
                    format!("({})", a.join(", "))
                }
            }
            Tipo::Opcional(x) => {
                if java {
                    self.tjc(x)
                } else {
                    let s = self.tjc(x);
                    if eh_valor_cs(x) {
                        format!("{s}?")
                    } else {
                        s
                    }
                }
            }
            Tipo::Funcao(ps, r) => self.tipo_funcao(ps, r),
            // uma classe guardada num valor
            Tipo::Classe(c) if java => format!("Class<? extends {}>", self.nome_classe(&c.nome)),
            Tipo::Objeto(c) | Tipo::Classe(c) => {
                let mut n = self.nome_classe(&c.nome);
                if n == "Comparavel" && !self.classes.contains_key("Comparavel") {
                    n = if java { "Comparable" } else { "IComparable" }.into();
                }
                if c.args.is_empty() {
                    n
                } else {
                    let a: Vec<String> = c.args.iter().map(|x| self.tjc(x)).collect();
                    format!("{n}<{}>", a.join(", "))
                }
            }
            Tipo::Generico(_, n) => n.to_string(),
            Tipo::Grande => "BigInteger".into(),
            Tipo::Decimal => {
                if java {
                    "BigDecimal".into()
                } else {
                    "decimal".into()
                }
            }
            Tipo::Tarefa(x) => {
                if java {
                    format!("CompletableFuture<{}>", self.tjc(x))
                } else {
                    format!("Task<{}>", self.tjc(x))
                }
            }
        }
    }

    pub fn tipo_funcao(&self, ps: &[Tipo], r: &Tipo) -> String {
        let a: Vec<String> = ps.iter().map(|x| self.tjc(x)).collect();
        let vazio = matches!(r, Tipo::Vazio);
        if !self.java() {
            if vazio {
                if a.is_empty() {
                    return "Action".into();
                }
                return format!("Action<{}>", a.join(", "));
            }
            let mut a = a;
            a.push(self.tjc(r));
            return format!("Func<{}>", a.join(", "));
        }
        let rr = self.tjc(r);
        match (a.len(), vazio) {
            (0, true) => "Runnable".into(),
            (0, false) => format!("Supplier<{rr}>"),
            (1, true) => format!("Consumer<{}>", a[0]),
            (1, false) => format!("Function<{}, {rr}>", a[0]),
            (2, true) => format!("BiConsumer<{}, {}>", a[0], a[1]),
            (2, false) => format!("BiFunction<{}, {}, {rr}>", a[0], a[1]),
            (3, true) => format!("Acao3<{}>", a.join(", ")),
            (3, false) => format!("Funcao3<{}, {rr}>", a.join(", ")),
            (4, true) => format!("Acao4<{}>", a.join(", ")),
            (4, false) => format!("Funcao4<{}, {rr}>", a.join(", ")),
            _ => "Object".into(),
        }
    }

    /// Método que chama um valor de tipo função no Java (`apply`, `run`).
    pub fn metodo_funcional(&self, ps: usize, r: &Tipo) -> &'static str {
        let vazio = matches!(r, Tipo::Vazio);
        match (ps, vazio) {
            (0, true) => "run",
            (0, false) => "get",
            (_, true) => "accept",
            (_, false) => "apply",
        }
    }

    /// Valor que uma variável sem valor inicial recebe.
    pub fn valor_padrao(&self, t: &Tipo) -> String {
        match t {
            Tipo::Inteiro => "0".into(),
            Tipo::Real => "0.0".into(),
            Tipo::Logico => "false".into(),
            Tipo::Caractere => "'\\0'".into(),
            _ => "null".into(),
        }
    }

    /// Nome de uma classe do programa no alvo.
    pub fn nome_classe(&self, nome: &str) -> String {
        let base = nome.split('<').next().unwrap_or(nome).trim();
        if let Some(i) = self.classes.get(base) {
            let n = nomes::seguro(&i.classe.nome.nome, self.d);
            if i.modulo != self.principal {
                // classe de outro arquivo: fica dentro da classe principal dele
                return format!("{}.{n}", i.modulo);
            }
            return n;
        }
        let base = base.rsplit('.').next().unwrap_or(base);
        // os erros da biblioteca têm os mesmos nomes no apoio
        nomes::seguro(base, self.d)
    }

    /// Nome de uma declaração (variável, parâmetro, função).
    pub fn nome_decl(&self, d: &Decl) -> String {
        if let Some(s) = self.troca.get(&d.id) {
            return s.clone();
        }
        self.nomes
            .get(&d.id)
            .cloned()
            .unwrap_or_else(|| nomes::seguro(&d.nome, self.d))
    }

    pub fn nome_id(&self, id: Id, padrao: &str) -> String {
        if let Some(s) = self.troca.get(&id) {
            return s.clone();
        }
        self.nomes
            .get(&id)
            .cloned()
            .unwrap_or_else(|| nomes::seguro(padrao, self.d))
    }

    // ----- o programa ----------------------------------------------------------------

    pub fn traduzir(mut self) -> (String, Vec<Diagnostico>) {
        let programa = self.m.programa;
        // o topo: declarações de funções e classes vão para fora do `main`
        let mut corpo: Vec<&Instr> = Vec::new();
        for i in &programa.instrucoes {
            let i = match &i.tipo {
                InstrK::Exportar(x) => &**x,
                _ => i,
            };
            match &i.tipo {
                InstrK::Funcao(f) => {
                    let linhas = self.capturar(|s| s.funcao_estatica(f));
                    self.metodos.push(String::new());
                    self.metodos.extend(linhas);
                }
                InstrK::Classe(c) if c.tipo == TipoClasse::Extensao => {
                    // `extensão`: cada método vira um método estático da classe
                    // principal, com `isto` como primeiro parâmetro
                    for mb in &c.membros {
                        if let MembroK::Metodo { funcao, .. } = &mb.k {
                            let linhas = self.capturar(|s| s.funcao_estatica(funcao));
                            self.metodos.push(String::new());
                            self.metodos.extend(linhas);
                        }
                    }
                }
                // a classe aninhada sai dentro da que a contém
                InstrK::Classe(c) if c.externa.is_some() => {}
                InstrK::Classe(c) => {
                    let linhas = self.capturar(|s| s.classe(c));
                    self.tipos_internos.push(String::new());
                    self.tipos_internos.extend(linhas);
                }
                InstrK::Modulo(_) | InstrK::ApelidoTipo { .. } => {}
                _ => corpo.push(i),
            }
        }
        let main = self.capturar(|s| {
            s.abertas.push(FuncaoAberta {
                retorno: Tipo::Vazio,
                anonima: false,
            });
            for i in corpo {
                s.instr(i);
            }
            s.abertas.pop();
        });
        let java = self.java();
        let mut saida = Vec::new();
        let origem = format!("{}.gandr", self.m.caminho);
        if java {
            if self.biblioteca {
                saida.push(format!(
                    "// Traduzido do Gandr: o módulo {origem}, carregado por quem o importa."
                ));
            } else {
                saida.push(
                    "// Traduzido do Gandr. Para rodar: javac -encoding UTF-8 *.java && java "
                        .to_string()
                        + &self.principal,
                );
                saida.push(
                    "// Diferença: o long do Java dá a volta ao passar de 64 bits (no Gandr, é o erro E3001)."
                        .to_string(),
                );
            }
            saida.push(String::new());
            saida.push("import java.math.*;".into());
            saida.push("import java.util.*;".into());
            saida.push("import java.util.function.*;".into());
            saida.push("import java.util.stream.*;".into());
            saida.push(String::new());
            saida.push(format!("public class {} {{", self.principal));
        } else {
            if self.biblioteca {
                saida.push(format!(
                    "// Traduzido do Gandr: o módulo {origem}, carregado por quem o importa."
                ));
            } else {
                saida.push("// Traduzido do Gandr. Para rodar: dotnet run".to_string());
                saida.push(
                    "// Diferença: o long do C# dá a volta ao passar de 64 bits (no Gandr, é o erro E3001)."
                        .to_string(),
                );
            }
            saida.push(String::new());
            saida.push("using System;".into());
            saida.push("using System.Collections.Generic;".into());
            saida.push("using System.Linq;".into());
            saida.push("using System.Numerics;".into());
            saida.push(String::new());
            saida.push(format!("public class {}", self.principal));
            saida.push("{".into());
        }
        let ind = |v: &mut Vec<String>, l: &str| {
            if l.is_empty() {
                v.push(String::new());
            } else {
                v.push(format!("    {l}"));
            }
        };
        if self.biblioteca {
            // o topo do módulo roda uma vez só, no primeiro `importar`
            ind(
                &mut saida,
                if java {
                    "private static boolean iniciado;"
                } else {
                    "private static bool iniciado;"
                },
            );
        }
        for l in &self.campos {
            ind(&mut saida, l);
        }
        if !self.campos.is_empty() || self.biblioteca {
            saida.push(String::new());
        }
        if self.biblioteca {
            if java {
                ind(&mut saida, "public static void iniciar() {");
            } else {
                ind(&mut saida, "public static void Iniciar()");
                ind(&mut saida, "{");
            }
            saida.push("        if (iniciado) return;".into());
            saida.push("        iniciado = true;".into());
        } else if java {
            ind(&mut saida, "public static void main(String[] args) {");
        } else {
            ind(&mut saida, "public static void Main(string[] args)");
            ind(&mut saida, "{");
        }
        for l in &main {
            if l.is_empty() {
                saida.push(String::new());
            } else {
                saida.push(format!("        {l}"));
            }
        }
        ind(&mut saida, "}");
        for l in self.metodos.iter().chain(self.tipos_internos.iter()) {
            ind(&mut saida, l);
        }
        saida.push("}".into());
        let mut texto = saida.join("\n");
        texto.push('\n');
        if !java {
            texto = abrir_chaves_cs(&texto);
        }
        (texto, self.diags)
    }

    /// Declara um campo estático da classe principal.
    pub fn campo_estatico(&mut self, linha: String) {
        self.campos.push(linha);
    }

    /// `importar ... de "arquivo"`: o topo do outro arquivo roda aqui, uma vez só.
    pub(crate) fn importar(&mut self, imp: &Importacao, span: Span) {
        // um módulo padrão (`matemática`, `texto`...) já está no apoio
        if eh_modulo_padrao(imp) {
            return;
        }
        // `exportar { a, b como c }` sem `de`: só dá nomes ao que já está neste arquivo
        if imp.modulo.is_empty() {
            return;
        }
        let Some(alvo) = self.m.importacoes.get(&imp.modulo).cloned() else {
            self.ainda_nao("`importar`", span);
            return;
        };
        if let Some(p) = self.principais.get(&alvo).cloned() {
            let f = if self.java() { "iniciar" } else { "Iniciar" };
            self.linha(format!("{p}.{f}();"));
            return;
        }
        if let Some(nome) = alvo.strip_prefix(crate::emissor::MODULO_DA_BIBLIOTECA) {
            let lingua = self.nome_alvo();
            let d = Diagnostico::erro(
                "E4002",
                format!("o módulo `{nome}` ainda não tem tradução para {lingua}"),
            )
            .em(span, "módulo sem tradução")
            .explicando(format!(
                "o módulo `{nome}` da biblioteca do Gandr não tem equivalente no apoio da tradução"
            ))
            .sugerindo("escreva as classes e funções que o programa usa no próprio programa, ou use `--forcar` para traduzir com um comentário no lugar");
            self.diags.push(d);
            return;
        }
        let Some(p) = self.principais.get(&alvo).cloned() else {
            self.ainda_nao("`importar`", span);
            return;
        };
        let f = if self.java() { "iniciar" } else { "Iniciar" };
        self.linha(format!("{p}.{f}();"));
    }
}

/// No C#, a chave que abre um bloco fica na linha seguinte (o estilo do .NET).
fn abrir_chaves_cs(texto: &str) -> String {
    let mut r = String::new();
    for l in texto.lines() {
        let t = l.trim_end();
        if t.ends_with(" {")
            && t.trim() != "{"
            && !t.trim_start().starts_with("//")
            && !t.contains("=> {")
            && !t.ends_with("new() {")
        {
            let ind: String = l.chars().take_while(|c| *c == ' ').collect();
            let cab = &t[..t.len() - 2];
            if let Some(resto) = cab.trim_start().strip_prefix("} ") {
                r.push_str(&ind);
                r.push_str("}\n");
                r.push_str(&ind);
                r.push_str(resto);
                r.push('\n');
            } else {
                r.push_str(cab);
                r.push('\n');
            }
            r.push_str(&ind);
            r.push_str("{\n");
        } else {
            r.push_str(l);
            r.push('\n');
        }
    }
    r
}

/// Tipo de valor do C# (precisa de `?` para aceitar `null`).
pub(crate) fn eh_valor_cs(t: &Tipo) -> bool {
    matches!(
        t,
        Tipo::Inteiro
            | Tipo::Real
            | Tipo::Logico
            | Tipo::Caractere
            | Tipo::Decimal
            | Tipo::Tupla(_)
    )
}

/// Nome da classe principal: o nome do arquivo em PascalCase, sem acentos.
pub(crate) fn nome_principal(caminho: &str, classes: &HashSet<String>) -> String {
    let stem = caminho.rsplit('/').next().unwrap_or(caminho);
    let stem = gandr_diagnosticos::sem_acentos(stem);
    let mut nome = String::new();
    for parte in stem.split(|c: char| !c.is_ascii_alphanumeric()) {
        let mut cs = parte.chars();
        if let Some(c) = cs.next() {
            nome.extend(c.to_uppercase());
            nome.push_str(cs.as_str());
        }
    }
    let nome = nome
        .trim_start_matches(|c: char| c.is_ascii_digit())
        .to_string();
    let mut nome = if nome.is_empty() {
        "Programa".to_string()
    } else {
        nome
    };
    if classes.contains(&nome)
        || [
            "Gandr",
            "Erro",
            "Intervalo",
            "Ref",
            "Tupla",
            "Iterador",
            "Iteravel",
            "Object",
            "String",
            "Math",
            "System",
            "Console",
            "List",
            "Map",
            "Set",
        ]
        .contains(&nome.as_str())
    {
        nome.push_str("Programa");
    }
    nome
}

/// A classe principal de cada arquivo, na ordem de `todos`, sem nomes repetidos:
/// num nome repetido, entram as pastas (`FormasForma`) e, por fim, um número.
pub(crate) fn nomes_principais(todos: &[ModuloEntrada], classes: &HashSet<String>) -> Vec<String> {
    let mut usados: HashSet<String> = HashSet::new();
    let mut r = Vec::new();
    for mm in todos {
        let partes: Vec<&str> = mm.caminho.split('/').collect();
        let mut escolhido = None;
        for k in (0..partes.len()).rev() {
            let n = nome_principal(&partes[k..].join("_"), classes);
            if !usados.contains(&n) {
                escolhido = Some(n);
                break;
            }
        }
        let n = escolhido.unwrap_or_else(|| {
            let base = nome_principal(&mm.caminho.replace('/', "_"), classes);
            let mut k = 2;
            while usados.contains(&format!("{base}{k}")) {
                k += 1;
            }
            format!("{base}{k}")
        });
        usados.insert(n.clone());
        r.push(n);
    }
    r
}

pub(crate) fn coletar_classes<'a>(instrs: &'a [Instr], f: &mut dyn FnMut(&'a Classe)) {
    for i in instrs {
        match &i.tipo {
            InstrK::Classe(c) => f(c),
            InstrK::Exportar(x) => {
                if let InstrK::Classe(c) = &x.tipo {
                    f(c);
                }
            }
            _ => {}
        }
    }
}

/// Texto do Java e do C# entre aspas.
pub(crate) fn literal_texto(s: &str) -> String {
    let mut r = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => r.push_str("\\\""),
            '\\' => r.push_str("\\\\"),
            '\n' => r.push_str("\\n"),
            '\r' => r.push_str("\\r"),
            '\t' => r.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                r.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => r.push(c),
        }
    }
    r.push('"');
    r
}

/// Caractere entre aspas simples.
pub(crate) fn literal_caractere(c: char) -> String {
    match c {
        '\'' => "'\\''".into(),
        '\\' => "'\\\\'".into(),
        '\n' => "'\\n'".into(),
        '\r' => "'\\r'".into(),
        '\t' => "'\\t'".into(),
        '\0' => "'\\0'".into(),
        c if (c as u32) < 0x20 => format!("'\\u{:04x}'", c as u32),
        c => format!("'{c}'"),
    }
}

/// Número real escrito como o Java e o C# leem.
pub(crate) fn literal_real(x: f64, java: bool) -> String {
    if x.is_nan() {
        return if java { "Double.NaN" } else { "double.NaN" }.into();
    }
    if x.is_infinite() {
        let s = if x > 0.0 {
            "POSITIVE_INFINITY"
        } else {
            "NEGATIVE_INFINITY"
        };
        return if java {
            format!("Double.{s}")
        } else if x > 0.0 {
            "double.PositiveInfinity".into()
        } else {
            "double.NegativeInfinity".into()
        };
    }
    if x.fract() == 0.0 && x.abs() < 1e15 {
        return format!("{x:.1}");
    }
    let s = format!("{x:?}");
    if s.contains('e') && !s.contains('.') {
        // `1e20` vale nos dois, mas `1.0e20` fica mais claro
        let (m, e) = s.split_once('e').unwrap();
        return format!("{m}.0e{e}");
    }
    s
}

/// `importar matemática`: um módulo padrão, que o apoio já traz.
pub(crate) fn eh_modulo_padrao(imp: &Importacao) -> bool {
    if imp.caminho {
        return false;
    }
    let n = gandr_diagnosticos::sem_acentos(&imp.modulo);
    gandr_semantica::nativas::MODULOS_PADRAO
        .iter()
        .chain(gandr_semantica::nativas::ESPACOS.iter())
        .any(|m| gandr_diagnosticos::sem_acentos(m) == n)
}
