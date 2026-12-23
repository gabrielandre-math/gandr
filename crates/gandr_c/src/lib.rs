//! Back-end C do Gandr: transforma um programa (já verificado) em C legível.
//!
//! Cada função do Gandr vira uma função em C com o mesmo nome (sem acentos)
//! e cada instrução vem depois de um comentário com a linha do programa. As
//! instruções do topo vão para `main`, e as variáveis do topo viram
//! variáveis globais. O arquivo gerado é um só: começa com o apoio
//! (`runtime.c`, que conta estouro de inteiro, divisão por zero, posição
//! fora do vetor e escreve os valores como o Gandr) e depois vem o programa.
//!
//! O subconjunto aceito (docs/compilacao.md):
//!
//! - tipos `inteiro`, `real`, `lógico`, `caractere`, `texto` e vetores
//!   deles (também vetores de vetores);
//! - variáveis, atribuições (também `+=` e companhia, `i++`), `se`,
//!   `enquanto`, `faça ... enquanto`, `repita ... até`, `para i de a até b`,
//!   `para (início; condição; passo)`, `para cada x em vetor, texto ou
//!   intervalo`, `escolha` com valores e faixas, `sustar` e `continua` (com
//!   rótulos);
//! - funções no topo do arquivo, com recursão e parâmetros com valor padrão
//!   literal;
//! - as contas, comparações (também encadeadas) e a interpolação de textos;
//! - parte da biblioteca: `escreva`, `leia` (e `leia.inteiro`,
//!   `leia.real`), `tamanho`, `texto`, `inteiro`, `real`, `absoluto`,
//!   `raiz`, `potência`, `máximo` e `mínimo` de dois números, algumas
//!   funções de `matemática` e alguns métodos de vetores e textos.
//!
//! - classes e interfaces, com herança, métodos redefinidos, membros
//!   estáticos e propriedades (veja [`classes`]).
//!
//! O resto (classes genéricas, registros, dicionários, funções anônimas, exceções,
//! módulos...) dá o erro E4101, E4102 ou E4103 apontando onde está.

mod classes;
mod expr;
mod instr;
mod ordem;

use gandr_diagnosticos::{sem_acentos, Diagnostico, Span};
use gandr_semantica::{Analise, Ref, Tipo};
use gandr_sintaxe::ast::*;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;
use std::rc::Rc;

/// O apoio que vai no começo de todo arquivo gerado.
pub const APOIO: &str = include_str!("runtime.c");

/// O programa a gerar: um arquivo só, já verificado sem erros.
pub struct Entrada<'a> {
    pub programa: &'a Programa,
    pub analise: &'a Analise,
    /// Texto do arquivo, para as linhas nos comentários.
    pub texto: &'a str,
    /// Posição do arquivo entre todos (os trechos começam aqui).
    pub base: u32,
    /// Nome do arquivo, para as posições dos erros de execução.
    pub arquivo: &'a str,
}

/// O C do programa inteiro, ou os erros das construções fora do subconjunto.
pub fn gerar(e: &Entrada) -> Result<String, Vec<Diagnostico>> {
    let mut g = Gerador::novo(e);
    g.programa(&e.programa.instrucoes);
    if !g.erros.is_empty() {
        g.erros
            .sort_by_key(|d| d.rotulos.first().map(|r| r.span.inicio));
        return Err(g.erros);
    }
    Ok(g.montar())
}

/// Uma função do topo: o nome em C e a declaração.
struct FuncaoC {
    nome: String,
    funcao: Rc<Funcao>,
}

struct Gerador<'a> {
    e: &'a Entrada<'a>,
    a: &'a Analise,
    erros: Vec<Diagnostico>,
    /// Funções do topo, pela global.
    funcoes: HashMap<u32, FuncaoC>,
    /// Variáveis do topo, pela global: nome em C.
    globais: HashMap<u32, String>,
    /// Declarações das variáveis globais.
    decl_globais: String,
    /// Protótipos e corpos das funções.
    prototipos: String,
    corpos: String,
    /// Funções de apoio geradas para escrever vetores, pela chave do tipo.
    exibidores: BTreeMap<String, String>,
    /// Ordem em que as funções de apoio ficaram prontas (dependências antes).
    ordem_apoio: Vec<String>,
    /// Nomes em C das variáveis locais, pela declaração.
    locais: HashMap<Id, String>,
    /// Nomes já usados na função atual (e os globais).
    usados: HashSet<String>,
    nomes_globais: HashSet<String>,
    /// Corpo da função sendo gerada.
    saida: String,
    /// Variáveis que guardam valores na ordem do Gandr (vão no alto do corpo).
    declaracoes: String,
    /// O que cada função e método faz além de devolver o valor.
    efeitos: HashMap<Id, ordem::Efeito>,
    nivel: usize,
    /// Última linha comentada (para não repetir o comentário).
    ultima_linha: usize,
    temporarios: usize,
    /// Rótulos dos laços abertos (nome no Gandr), do mais externo ao atual.
    rotulos: Vec<Option<String>>,
    /// Tipo de retorno da função atual (no `main`, nenhum).
    retorno: Option<Tipo>,
    inicio_linhas: Vec<usize>,
    /// Classes do programa com tradução, pelo nome no Gandr.
    classes: HashMap<String, classes::ClasseC>,
    /// Nomes delas na ordem do programa.
    ordem_classes: Vec<String>,
    /// Funções geradas para as classes (escolha do método pela classe do
    /// objeto, criação e teste de tipo), pela classe e pelo papel.
    despachos: HashMap<(String, String), String>,
    corpos_despacho: String,
    /// Tipo que cada método devolve, pela função.
    retornos: HashMap<Id, Tipo>,
    /// Tipo escrito de cada parâmetro de método (a análise só guarda os dos
    /// métodos com corpo).
    params_ast: HashMap<Id, Tipo>,
    /// Declarações das classes (`enum`, `typedef` e `struct`).
    structs: String,
}

/// Palavras do C e nomes do apoio que um nome do programa não pode usar.
const RESERVADOS: &[&str] = &[
    "auto", "break", "case", "char", "const", "continue", "default", "do", "double", "else",
    "enum", "extern", "float", "for", "goto", "if", "inline", "int", "long", "register",
    "restrict", "return", "short", "signed", "sizeof", "static", "struct", "switch", "typedef",
    "union", "unsigned", "void", "volatile", "while", "bool", "true", "false", "main", "errno",
    "stdin", "stdout", "stderr", "NULL", "abs", "exit", "printf", "puts", "malloc", "free",
    "strlen", "sqrt", "pow", "floor", "ceil", "fabs", "log", "exp", "sin", "cos", "tan", "fmod",
    "isnan", "isinf", "assert", "time", "rand", "y0", "y1", "j0", "j1", "index", "signal",
];

impl<'a> Gerador<'a> {
    fn novo(e: &'a Entrada<'a>) -> Self {
        let mut inicio_linhas = vec![0];
        for (i, b) in e.texto.bytes().enumerate() {
            if b == b'\n' {
                inicio_linhas.push(i + 1);
            }
        }
        Gerador {
            e,
            a: e.analise,
            erros: Vec::new(),
            funcoes: HashMap::new(),
            globais: HashMap::new(),
            decl_globais: String::new(),
            prototipos: String::new(),
            corpos: String::new(),
            exibidores: BTreeMap::new(),
            ordem_apoio: Vec::new(),
            locais: HashMap::new(),
            usados: HashSet::new(),
            nomes_globais: HashSet::new(),
            saida: String::new(),
            declaracoes: String::new(),
            efeitos: HashMap::new(),
            nivel: 0,
            ultima_linha: 0,
            temporarios: 0,
            rotulos: Vec::new(),
            retorno: None,
            inicio_linhas,
            classes: HashMap::new(),
            ordem_classes: Vec::new(),
            despachos: HashMap::new(),
            corpos_despacho: String::new(),
            retornos: HashMap::new(),
            params_ast: HashMap::new(),
            structs: String::new(),
        }
    }

    // ----- erros --------------------------------------------------------------------

    /// Construção fora do subconjunto (E4101).
    fn fora(&mut self, span: Span, o_que: &str) {
        let d = Diagnostico::erro(
            "E4101",
            format!("{o_que} não está no subconjunto do back-end C"),
        )
        .em(span, "sem tradução para C")
        .explicando("o back-end C traduz um subconjunto do Gandr: tipos básicos, textos, vetores, classes, funções do topo, recursão e as estruturas de controle; a lista completa está em docs/compilacao.md")
        .sugerindo("para o programa inteiro, gere o executável com gandr compilar (sem --para c)");
        self.erros.push(d);
    }

    /// Tipo sem representação em C (E4102).
    fn tipo_fora(&mut self, span: Span, t: &Tipo) {
        let d = Diagnostico::erro(
            "E4102",
            format!("o tipo `{t}` não está no subconjunto do back-end C"),
        )
        .em(span, "este valor não tem representação no C gerado")
        .explicando("o C gerado conhece inteiro (int64_t), real (double), lógico (bool), caractere, texto (char * em UTF-8), objetos das classes do programa e vetores desses tipos")
        .sugerindo("para o programa inteiro, gere o executável com gandr compilar (sem --para c)");
        self.erros.push(d);
    }

    /// Função ou método da biblioteca sem versão em C (E4103).
    fn biblioteca_fora(&mut self, span: Span, nome: &str) {
        let d = Diagnostico::erro(
            "E4103",
            format!("`{nome}` ainda não tem versão no back-end C"),
        )
        .em(span, "função da biblioteca sem tradução")
        .explicando("o C gerado traz só uma parte da biblioteca padrão; a lista do que existe está em docs/compilacao.md")
        .sugerindo("escreva a conta com as construções básicas, ou gere o executável com gandr compilar (sem --para c)");
        self.erros.push(d);
    }

    // ----- posições -----------------------------------------------------------------

    /// Linha (desde 1) e coluna (desde 1, em caracteres) de uma posição.
    fn linha_coluna(&self, pos: u32) -> (usize, usize) {
        let p = (pos.saturating_sub(self.e.base) as usize).min(self.e.texto.len());
        let l = match self.inicio_linhas.binary_search(&p) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let ini = self.inicio_linhas[l];
        let col = self.e.texto[ini..p].chars().count() + 1;
        (l + 1, col)
    }

    /// `"arquivo:linha:coluna"` como literal de C, para os erros de execução.
    fn onde(&self, span: Span) -> String {
        let (l, c) = self.linha_coluna(span.inicio);
        literal_c(&format!("{}:{l}:{c}", self.e.arquivo))
    }

    fn texto_da_linha(&self, linha: usize) -> &str {
        let ini = self.inicio_linhas[linha - 1];
        let fim = self
            .inicio_linhas
            .get(linha)
            .copied()
            .unwrap_or(self.e.texto.len());
        self.e.texto[ini..fim].trim()
    }

    // ----- saída --------------------------------------------------------------------

    fn linha(&mut self, s: &str) {
        for _ in 0..self.nivel {
            self.saida.push_str("    ");
        }
        self.saida.push_str(s);
        self.saida.push('\n');
    }

    /// Comentário com a linha do programa antes da instrução.
    fn comentar(&mut self, span: Span) {
        if span.fim <= span.inicio {
            return;
        }
        let (l, _) = self.linha_coluna(span.inicio);
        if l == self.ultima_linha {
            return;
        }
        self.ultima_linha = l;
        let t = self.texto_da_linha(l).replace("*/", "* /");
        self.linha(&format!("/* {l}: {t} */"));
    }

    fn temporario(&mut self, base: &str) -> String {
        self.temporarios += 1;
        format!("{base}{}", self.temporarios)
    }

    // ----- nomes --------------------------------------------------------------------

    /// Nome do programa como identificador de C (sem acentos, sem colidir).
    fn nome_c(&mut self, nome: &str, global: bool) -> String {
        let base = identificador(nome);
        let mut n = base.clone();
        let mut i = 2;
        while self.usados.contains(&n) || self.nomes_globais.contains(&n) {
            n = format!("{base}_{i}");
            i += 1;
        }
        if global {
            self.nomes_globais.insert(n.clone());
        } else {
            self.usados.insert(n.clone());
        }
        n
    }

    fn declarar_local(&mut self, d: &Decl) -> String {
        let n = self.nome_c(&d.nome, false);
        self.locais.insert(d.id, n.clone());
        n
    }

    // ----- tipos --------------------------------------------------------------------

    fn tipo_decl(&self, d: &Decl) -> Tipo {
        self.a
            .tipos_decl
            .get(&d.id)
            .or(self.params_ast.get(&d.id))
            .cloned()
            .unwrap_or(Tipo::Erro)
    }

    fn tipo_expr(&self, e: &Expr) -> Tipo {
        self.a.tipos.get(&e.id).cloned().unwrap_or(Tipo::Erro)
    }

    /// O tipo em C, ou erro E4102 em `span`.
    fn tipo_c(&mut self, t: &Tipo, span: Span) -> String {
        if let Some(c) = self.classe_de(t) {
            return format!("{} *", self.classes[c].c);
        }
        // um vetor de objetos precisa que a classe dos itens tenha tradução
        let mut dentro = t;
        while let Tipo::Vetor(el) = dentro {
            dentro = el;
        }
        if classes::eh_objeto(dentro) && self.classe_de(dentro).is_none() {
            self.tipo_fora(span, dentro);
            return "void *".into();
        }
        match tipo_c(t) {
            Some(s) => s.to_string(),
            None => {
                self.tipo_fora(span, t);
                "int".into()
            }
        }
    }

    /// Expressão de C que escreve `x` (do tipo `t`) como o Gandr escreve.
    /// `dentro`: dentro de um vetor (textos entre aspas).
    fn exibir(&mut self, x: &str, t: &Tipo, dentro: bool) -> String {
        match t {
            Tipo::Inteiro => format!("gd_exibir_i({x})"),
            Tipo::Real => format!("gd_exibir_r({x})"),
            Tipo::Logico => format!("gd_exibir_l({x})"),
            Tipo::Caractere if dentro => format!("gd_citar_c({x})"),
            Tipo::Caractere => format!("gd_car_texto({x})"),
            Tipo::Texto if dentro => format!("gd_citar_t({x})"),
            Tipo::Texto => x.to_string(),
            Tipo::Vetor(el) => {
                let f = self.exibidor_vetor(el);
                format!("{f}({x})")
            }
            t if classes::eh_objeto(t) => format!("gd_exibir_objeto({x})"),
            _ => format!("\"?\" /* {x} */"),
        }
    }

    /// Guarda uma função de apoio já completa (as que ela usa vêm antes).
    fn apoio_pronto(&mut self, chave: String, f: String) {
        self.exibidores.insert(chave.clone(), f);
        self.ordem_apoio.push(chave);
    }

    /// Gera (uma vez) a função que escreve um vetor de `el`.
    fn exibidor_vetor(&mut self, el: &Tipo) -> String {
        let chave = format!("vetor_{}", chave_tipo(el));
        let nome = format!("gd_exibir_{chave}");
        if self.exibidores.contains_key(&chave) {
            return nome;
        }
        self.exibidores.insert(chave.clone(), String::new());
        let campo = celula(el).unwrap_or('i');
        let item = self.exibir(&format!("v->d[i].{campo}"), el, true);
        let mut f = String::new();
        let _ = writeln!(f, "/* escreve um vetor como o Gandr: [1, 2, 3] */");
        let _ = writeln!(f, "static gd_texto {nome}(gd_vetor *v) {{");
        let _ = writeln!(f, "    gd_buf b = {{0}};");
        let _ = writeln!(f, "    int64_t i;");
        let _ = writeln!(f, "    gd_buf_txt(&b, \"[\");");
        let _ = writeln!(f, "    for (i = 0; i < v->n; i++) {{");
        let _ = writeln!(f, "        if (i > 0) gd_buf_txt(&b, \", \");");
        let _ = writeln!(f, "        gd_buf_txt(&b, {item});");
        let _ = writeln!(f, "    }}");
        let _ = writeln!(f, "    gd_buf_txt(&b, \"]\");");
        let _ = writeln!(f, "    return gd_buf_fim(&b);");
        let _ = writeln!(f, "}}");
        self.apoio_pronto(chave, f);
        nome
    }

    /// Valor inicial de uma variável declarada sem valor.
    fn valor_inicial(&mut self, t: &Tipo, span: Span) -> String {
        match t {
            Tipo::Inteiro => "0".into(),
            Tipo::Real => "0.0".into(),
            Tipo::Logico => "false".into(),
            Tipo::Caractere => "' '".into(),
            Tipo::Texto => "\"\"".into(),
            Tipo::Vetor(el) if celula(el).is_some() => "gd_vetor_novo(0)".into(),
            t if self.classe_de(t).is_some() => "NULL".into(),
            t => {
                self.tipo_fora(span, t);
                "0".into()
            }
        }
    }

    // ----- o programa ---------------------------------------------------------------

    fn programa(&mut self, instrs: &[Instr]) {
        // primeiro os nomes do topo: classes, funções e variáveis
        self.registrar_classes(instrs);
        // `var a, b = 1, 2` no topo chega como um bloco sem lugar no texto
        let topo = instrs.iter().flat_map(|i| match &i.tipo {
            InstrK::Bloco(b) if b.span.inicio == 0 && b.span.fim == 0 => b.instrucoes.iter(),
            _ => std::slice::from_ref(i).iter(),
        });
        for i in topo {
            match &i.tipo {
                InstrK::Funcao(f) => {
                    let d = f.nome.as_ref().unwrap();
                    let nome = self.nome_c(&d.nome, true);
                    if let Some(&g) = self.a.globais_decl.get(&d.id) {
                        self.funcoes.insert(
                            g,
                            FuncaoC {
                                nome,
                                funcao: f.clone(),
                            },
                        );
                    }
                }
                InstrK::Var {
                    alvo: Alvo::Nome(d),
                    ..
                } => {
                    if let Some(&g) = self.a.globais_decl.get(&d.id) {
                        if !self.globais.contains_key(&g) {
                            let nome = self.nome_c(&d.nome, true);
                            let t = self.tipo_decl(d);
                            let tc = self.tipo_c(&t, d.span);
                            let _ = writeln!(self.decl_globais, "static {} {nome};", junto(&tc));
                            self.globais.insert(g, nome);
                        }
                    }
                }
                _ => {}
            }
        }
        // as funções
        self.medir_efeitos();
        let mut ordem: Vec<u32> = self.funcoes.keys().copied().collect();
        ordem.sort_by_key(|g| self.funcoes[g].funcao.span.inicio);
        for g in ordem {
            let nome = self.funcoes[&g].nome.clone();
            let f = self.funcoes[&g].funcao.clone();
            self.funcao(&nome, &f, None);
        }
        self.gerar_classes();
        // o topo, em main
        self.usados.clear();
        self.saida.clear();
        self.ultima_linha = 0;
        self.retorno = None;
        self.nivel = 1;
        for i in instrs {
            if matches!(i.tipo, InstrK::Funcao(_)) {
                continue;
            }
            self.instrucao(i);
        }
        self.nivel = 0;
        let corpo = self.corpo_pronto();
        let despachos = std::mem::take(&mut self.corpos_despacho);
        self.corpos.push_str(&despachos);
        let exibidor = self.exibidor_de_objetos();
        self.corpos.push_str(&exibidor);
        let _ = writeln!(self.corpos, "int main(void) {{\n    gd_comecar();");
        self.corpos.push_str(&corpo);
        let _ = writeln!(self.corpos, "    return 0;\n}}");
        self.structs = self.declaracoes_de_classes();
    }

    /// Uma função do topo, ou um método da classe `metodo` (com `isto` no
    /// primeiro parâmetro).
    fn funcao(&mut self, nome: &str, f: &Funcao, metodo: Option<&str>) {
        self.usados.clear();
        self.saida.clear();
        self.ultima_linha = 0;
        self.rotulos.clear();
        let Some(ret) = self.tipo_retorno(f) else {
            self.fora(f.span, "esta função");
            return;
        };
        if !f.genericos.is_empty() {
            self.fora(f.span, "função genérica");
        }
        if metodo.is_none() && !f.decoradores.is_empty() {
            self.fora(f.span, "função com decoradores");
        }
        let ret_c = match ret {
            Tipo::Vazio | Tipo::Nunca => "void".to_string(),
            ref t => self.tipo_c(t, f.span),
        };
        let mut params = Vec::new();
        let mut com_faixa = Vec::new();
        for (i, p) in f.params.iter().enumerate() {
            if let (0, Some(classe)) = (i, metodo) {
                let n = self.declarar_local(&p.decl);
                params.push(format!("{} *{n}", self.classes[classe].c));
                continue;
            }
            if p.variadico {
                self.fora(p.decl.span, "parâmetro com `...`");
            }
            let t = self.tipo_decl(&p.decl);
            let tc = self.tipo_c(&t, p.decl.span);
            let n = self.declarar_local(&p.decl);
            params.push(format!("{} {n}", junto(&tc)));
            if let Some(&fx) = self.a.faixas_decl.get(&p.decl.id) {
                if fx.profundidade == 0 && !p.variadico {
                    com_faixa.push((n, fx, p.decl.span));
                }
            }
        }
        let params = if params.is_empty() {
            "void".to_string()
        } else {
            params.join(", ")
        };
        let cabeca = format!("static {} {nome}({params})", junto(&ret_c));
        // um método que o programa não chama não dá aviso no compilador de C
        let _ = match metodo {
            Some(_) => writeln!(self.prototipos, "GD_APOIO {};", &cabeca["static ".len()..]),
            None => writeln!(self.prototipos, "{cabeca};"),
        };
        self.retorno = Some(ret);
        self.nivel = 1;
        self.super_implicito(f);
        // parâmetros de tipo com tamanho: o valor que chega é conferido
        for (n, fx, span) in com_faixa {
            let x = self.com_faixa(fx, &n, span);
            if x != n {
                self.linha(&format!("{n} = {x};"));
            }
        }
        match &f.corpo {
            CorpoFuncao::Bloco(b) => self.instrucoes(&b.instrucoes),
            CorpoFuncao::Expr(e) => {
                self.comentar(e.span);
                let v = self.expr(e);
                if matches!(self.retorno, Some(Tipo::Vazio) | Some(Tipo::Nunca)) {
                    self.linha(&format!("{v};"));
                } else {
                    let v = self.converter(e, v, self.retorno.clone().as_ref());
                    self.linha(&format!("return {v};"));
                }
            }
        }
        self.nivel = 0;
        // a linha do nome: antes dela pode haver um `@sobrescreve`
        let inicio = f.nome.as_ref().map_or(f.span, |d| d.span).inicio;
        let (l, _) = self.linha_coluna(inicio);
        let corpo = self.corpo_pronto();
        let _ = writeln!(
            self.corpos,
            "/* {l}: {} */",
            self.texto_da_linha(l)
                .trim_end_matches('{')
                .trim()
                .replace("*/", "* /")
        );
        let _ = writeln!(self.corpos, "{cabeca} {{");
        self.corpos.push_str(&corpo);
        if !matches!(self.retorno, Some(Tipo::Vazio) | Some(Tipo::Nunca)) {
            // o verificador garante o retorno; isto só cala o compilador de C
            let _ = writeln!(
                self.corpos,
                "    gd_falhar(\"E3099\", {}, \"a função terminou sem retornar\");",
                self.onde(f.span)
            );
        }
        let _ = writeln!(self.corpos, "}}\n");
        self.retorno = None;
    }

    fn montar(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "/* Gerado por gandr compilar --para c a partir de {}.\n * Compile com: cc -std=c99 -O2 -o programa programa.c -lm */\n",
            self.e.arquivo.replace("*/", "* /")
        );
        s.push_str(APOIO);
        s.push('\n');
        if !self.structs.is_empty() {
            s.push_str(&self.structs);
            s.push('\n');
        }
        for f in self.ordem_apoio.iter().map(|c| &self.exibidores[c]) {
            s.push_str(f);
            s.push('\n');
        }
        if !self.decl_globais.is_empty() {
            s.push_str("/* variáveis do topo do programa */\n");
            s.push_str(&self.decl_globais);
            s.push('\n');
        }
        if !self.prototipos.is_empty() {
            s.push_str(&self.prototipos);
            s.push('\n');
        }
        s.push_str(&self.corpos);
        s
    }

    /// Nome em C de uma variável ou função, pela referência do verificador.
    fn nome_ref(&self, r: Option<&Ref>) -> Option<String> {
        match r? {
            Ref::Local(id) => self.locais.get(id).cloned(),
            Ref::Global(g) => self
                .globais
                .get(g)
                .cloned()
                .or_else(|| self.funcoes.get(g).map(|f| f.nome.clone())),
            Ref::Nativa(_) => None,
        }
    }
}

/// O tipo em C de um tipo do Gandr, se estiver no subconjunto.
fn tipo_c(t: &Tipo) -> Option<&'static str> {
    Some(match t {
        Tipo::Inteiro => "int64_t",
        Tipo::Real => "double",
        Tipo::Logico => "bool",
        Tipo::Caractere => "gd_car",
        Tipo::Texto => "gd_texto",
        Tipo::Vetor(el) if celula(el).is_some() => "gd_vetor *",
        Tipo::Vazio => "void",
        _ => return None,
    })
}

/// O campo de `gd_cel` que guarda um elemento do tipo.
fn celula(t: &Tipo) -> Option<char> {
    Some(match t {
        Tipo::Inteiro => 'i',
        Tipo::Real => 'r',
        Tipo::Logico => 'l',
        Tipo::Caractere => 'c',
        Tipo::Texto => 't',
        Tipo::Vetor(el) if celula(el).is_some() => 'v',
        t if classes::eh_objeto(t) => 'o',
        _ => return None,
    })
}

/// Um nome do Gandr como identificador de C: sem acentos e fora das palavras
/// do C.
fn identificador(nome: &str) -> String {
    let mut base: String = sem_acentos(nome)
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if base.is_empty() || base.starts_with(|c: char| c.is_ascii_digit()) {
        base.insert(0, '_');
    }
    if base.to_lowercase().starts_with("gd_") || RESERVADOS.contains(&base.as_str()) {
        base.push('_');
    }
    base
}

fn chave_tipo(t: &Tipo) -> String {
    match t {
        Tipo::Vetor(el) => format!("vetor_{}", chave_tipo(el)),
        t => celula(t).unwrap_or('x').to_string(),
    }
}

/// `"gd_vetor *"` + nome fica `gd_vetor *nome`.
fn junto(tc: &str) -> String {
    if tc.ends_with('*') {
        tc.to_string()
    } else {
        format!("{tc} ")
    }
    .trim_end()
    .to_string()
}

/// Um texto como literal de C (UTF-8, com escapes).
fn literal_c(s: &str) -> String {
    let mut r = String::from("\"");
    let mut hex_antes = false;
    for b in s.bytes() {
        let continua_hex = hex_antes && b.is_ascii_hexdigit();
        hex_antes = false;
        match b {
            b'"' => r.push_str("\\\""),
            b'\\' => r.push_str("\\\\"),
            b'\n' => r.push_str("\\n"),
            b'\t' => r.push_str("\\t"),
            b'\r' => r.push_str("\\r"),
            b'?' => r.push_str("\\?"),
            0x20..=0x7e if !continua_hex => r.push(b as char),
            0x20..=0x7e => {
                // um dígito hexadecimal logo depois de \xNN entraria no escape
                r.push_str("\"\"");
                r.push(b as char);
            }
            _ => {
                let _ = write!(r, "\\x{b:02x}");
                hex_antes = true;
            }
        }
    }
    r.push('"');
    r
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn literal_de_c_escapa_sem_juntar_digitos_ao_escape() {
        assert_eq!(literal_c("oi \"x\"\n"), "\"oi \\\"x\\\"\\n\"");
        // "é" seguido de "a": o "a" não pode virar parte de \xa9
        assert_eq!(literal_c("éa"), "\"\\xc3\\xa9\"\"a\"");
        assert_eq!(literal_c("??="), "\"\\?\\?=\"");
    }

    #[test]
    fn tipos_e_celulas() {
        let m = Tipo::Vetor(Box::new(Tipo::Vetor(Box::new(Tipo::Real))));
        assert_eq!(tipo_c(&m), Some("gd_vetor *"));
        assert_eq!(celula(&m), Some('v'));
        assert_eq!(chave_tipo(&m), "vetor_vetor_r");
        assert_eq!(tipo_c(&Tipo::Qualquer), None);
        assert_eq!(junto("gd_vetor *"), "gd_vetor *");
        assert_eq!(junto("int64_t"), "int64_t");
    }
}
