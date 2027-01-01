//! O emissor comum aos dois alvos. As diferenças de sintaxe ficam em
//! métodos pequenos (`abrir`, `fechar`, `senao_se`) e em ramos `if self.py`.
//!
//! O Python recebe blocos por indentação; o JavaScript, chaves. Inteiros do
//! Gandr viram `int` no Python e `BigInt` no JavaScript (onde `1n` e `1.0`
//! são valores de tipos diferentes, como `inteiro` e `real` no Gandr).

mod expr;
mod instr;
mod padroes;
mod poo;

use crate::comum::{self, Nomes};
use crate::ModuloEntrada;
use gandr_diagnosticos::{Diagnostico, Span};
use gandr_semantica::{Analise, Tipo};
use gandr_sintaxe::ast::*;
use std::collections::{HashMap, HashSet};

/// Começo do caminho de um módulo da biblioteca escrito em Gandr
/// (`estruturas`, `algoritmos`), como o carregador o chama.
pub const MODULO_DA_BIBLIOTECA: &str = "<biblioteca>/";

/// Funções da biblioteca sem tradução fiel em nenhum alvo.
pub const SEM_TRADUCAO: &[(&str, &str)] = &[
    (
        "medir",
        "conta operações da máquina do Gandr, que não existe no alvo",
    ),
    (
        "contarOperacoes",
        "conta operações da máquina do Gandr, que não existe no alvo",
    ),
    (
        "complexidade",
        "mede operações da máquina do Gandr, que não existe no alvo",
    ),
    (
        "memoria",
        "mostra a memória da máquina do Gandr, que não existe no alvo",
    ),
    (
        "coletarCiclos",
        "roda o coletor de ciclos da máquina do Gandr",
    ),
    (
        "pausar",
        "para o rastreio passo a passo do Gandr, que não existe no alvo",
    ),
    ("ajuda", "mostra a documentação embutida do Gandr"),
    (
        "desenhar",
        "desenha a estrutura com o motor de desenhos do Gandr, que não existe no alvo",
    ),
    (
        "destacar",
        "guarda destaques para os desenhos do Gandr, que não existem no alvo",
    ),
    (
        "refletir",
        "descreve as classes como a máquina do Gandr as guarda",
    ),
];

/// Informação de cada laço aberto.
pub(crate) struct Laco {
    pub rotulo: Option<String>,
    /// Variável que avisa os laços de fora que um `sustar rótulo` saiu (Python).
    pub bandeira_sustar: Option<String>,
    /// Variável que avisa os laços de fora que um `continua rótulo` pulou (Python).
    pub bandeira_continua: Option<String>,
    /// O que o Python precisa fazer antes de `continue` (passo do `para` em
    /// forma de C, condição do `fazer`/`repita`).
    pub continua: Continua,
    /// Laço usado como valor: `sustar` vira `return`.
    pub valor: bool,
    /// Tamanho de `capturas_laco` quando o laço abriu.
    pub capturas: usize,
}

#[derive(Clone)]
pub(crate) enum Continua {
    Simples,
    /// Linhas do passo do `para (...; ...; passo)`.
    Passo(Vec<String>),
    /// Condição para continuar (fazer: `cond`; repita: `não cond`).
    Condicao(String),
}

/// Uma classe declarada em algum arquivo do programa.
pub(crate) struct InfoClasse<'a> {
    pub classe: &'a Classe,
}

pub(crate) struct Emissor<'a> {
    pub py: bool,
    pub m: &'a ModuloEntrada<'a>,
    pub a: &'a Analise,
    pub n: Nomes,
    pub diags: Vec<Diagnostico>,
    linhas: Vec<String>,
    ind: usize,
    /// Quantas instruções (não comentários) já saíram, para o `pass` do Python.
    instrucoes: usize,
    temp: u32,
    pub lacos: Vec<Laco>,
    /// Objeto de cada `?.` aberto.
    pub alvos: Vec<String>,
    /// Partes de um alvo que já foram para uma variável (`v[próximo()] += 1`).
    pub lugares: HashMap<Id, String>,
    /// Funções (e laços como valor) abertas, para `global`/`nonlocal`.
    pub funcoes: Vec<Id>,
    /// Classe aberta: nome e se tem classe mãe.
    pub classe_atual: Vec<(String, bool)>,
    /// Instruções que uma expressão precisa antes da instrução atual
    /// (funções auxiliares do Python), já indentadas a partir de zero.
    pre: Vec<String>,
    /// Classes de todos os arquivos, pelo nome.
    pub classes: HashMap<String, InfoClasse<'a>>,
    /// Variantes de enumeração: nome da variante -> nome da enumeração.
    pub variantes: HashMap<String, Vec<String>>,
    /// Funções de extensão: id da função -> nome no alvo.
    pub extensoes: HashMap<u32, String>,
    /// Usa `importlib` (importação dinâmica no Python).
    pub usa_importlib: bool,
    /// Variáveis de laço (Python) capturadas por funções anônimas: no Gandr
    /// cada volta tem a sua, então a função recebe o valor da volta.
    pub capturas_laco: Vec<(Id, String)>,
    /// Métodos que uma classe escreve com retorno inteiro onde a mãe ou a
    /// interface diz real.
    pub alargados: HashSet<String>,
    /// Alguma classe do programa vai para um lugar sem tipo: as chamadas de um
    /// valor sem tipo podem criar objetos.
    pub classes_soltas: bool,
    /// Algum `v * 2` com `v` sem tipo pode chamar o operador de uma classe: o
    /// parâmetro `real` dele recebe um inteiro, que vira real na entrada.
    pub operadores_soltos: bool,
    /// Alguma classe do programa tem `operador chamar`: no JavaScript um objeto
    /// não se chama como função, então a chamada de um valor sem tipo confere.
    pub chamaveis: bool,
    /// Funções do topo de todos os arquivos, pelo global.
    pub funcoes_globais: HashMap<u32, &'a Funcao>,
    /// O que vem depois de uma classe aninhada (campos estáticos, variantes):
    /// sai depois da classe de fora inteira, com o nome completo.
    pub depois_aninhadas: Vec<String>,
}

impl<'a> Emissor<'a> {
    pub fn novo(py: bool, m: &'a ModuloEntrada<'a>, todos: &'a [ModuloEntrada<'a>]) -> Self {
        let n = comum::calcular_nomes(m.programa, m.analise, py);
        let mut classes = HashMap::new();
        let mut variantes: HashMap<String, Vec<String>> = HashMap::new();
        for mm in todos {
            coletar_classes(&mm.programa.instrucoes, &mut |c: &'a Classe| {
                if c.tipo == TipoClasse::Enumeracao {
                    for v in &c.variantes {
                        variantes
                            .entry(v.nome.nome.clone())
                            .or_default()
                            .push(c.nome.nome.clone());
                    }
                }
                classes.insert(c.nome.nome.clone(), InfoClasse { classe: c });
            });
        }
        let mut em = Emissor {
            py,
            m,
            a: m.analise,
            n,
            diags: Vec::new(),
            linhas: Vec::new(),
            ind: 0,
            instrucoes: 0,
            temp: 0,
            lacos: Vec::new(),
            alvos: Vec::new(),
            lugares: HashMap::new(),
            funcoes: Vec::new(),
            classe_atual: Vec::new(),
            pre: Vec::new(),
            classes,
            variantes,
            extensoes: HashMap::new(),
            usa_importlib: false,
            capturas_laco: Vec::new(),
            alargados: todos
                .iter()
                .flat_map(|m| m.analise.retornos_alargados.keys())
                .map(|(_, metodo)| metodo.clone())
                .collect(),
            classes_soltas: todos.iter().any(|m| m.analise.classes_soltas),
            operadores_soltos: todos.iter().any(|m| m.analise.operadores_soltos),
            chamaveis: false,
            funcoes_globais: todos.iter().flat_map(funcoes_do_topo).collect(),
            depois_aninhadas: Vec::new(),
        };
        let mut nomes = em.classes.keys();
        em.chamaveis = nomes.any(|c| em.classe_tem_operador(c, "operador chamar"));
        em
    }

    // ----- saída -----------------------------------------------------------------------

    pub fn linha(&mut self, s: impl AsRef<str>) {
        self.despejar_pre();
        self.instrucoes += 1;
        let ind = "    ".repeat(self.ind);
        self.linhas.push(format!("{ind}{}", s.as_ref()));
    }

    pub fn comentario(&mut self, s: impl AsRef<str>) {
        let ind = "    ".repeat(self.ind);
        let marca = if self.py { "#" } else { "//" };
        for l in s.as_ref().lines() {
            self.linhas
                .push(format!("{ind}{marca} {l}").trim_end().to_string());
        }
    }

    pub fn vazia(&mut self) {
        if self.linhas.last().is_some_and(|l| !l.is_empty()) {
            self.linhas.push(String::new());
        }
    }

    fn despejar_pre(&mut self) {
        if self.pre.is_empty() {
            return;
        }
        let pre = std::mem::take(&mut self.pre);
        let ind = "    ".repeat(self.ind);
        for l in pre {
            if l.is_empty() {
                self.linhas.push(l);
            } else {
                self.linhas.push(format!("{ind}{l}"));
            }
        }
    }

    /// Guarda linhas para antes da próxima instrução.
    pub fn antes(&mut self, linhas: Vec<String>) {
        self.pre.extend(linhas);
    }

    /// Roda `f` com uma saída vazia e devolve as linhas que ele escreveu
    /// (indentadas a partir de zero).
    pub fn capturar(&mut self, f: impl FnOnce(&mut Self)) -> Vec<String> {
        let linhas = std::mem::take(&mut self.linhas);
        let ind = self.ind;
        let pre = std::mem::take(&mut self.pre);
        self.ind = 0;
        f(self);
        self.despejar_pre();
        self.ind = ind;
        self.pre = pre;
        std::mem::replace(&mut self.linhas, linhas)
    }

    /// Abre um bloco: `cabecalho:` no Python, `cabecalho {` no JavaScript.
    pub fn abrir(&mut self, cabecalho: impl AsRef<str>) -> usize {
        if self.py {
            self.linha(format!("{}:", cabecalho.as_ref()));
        } else if cabecalho.as_ref().is_empty() {
            self.linha("{");
        } else {
            self.linha(format!("{} {{", cabecalho.as_ref()));
        }
        self.ind += 1;
        self.instrucoes
    }

    /// Fecha o bloco aberto por `abrir` (que devolveu `marca`).
    pub fn fechar(&mut self, marca: usize) {
        if self.py && self.instrucoes == marca {
            self.linha("pass");
        }
        self.ind -= 1;
        if !self.py {
            self.linha("}");
        }
    }

    /// Fecha um bloco e abre o próximo da mesma cadeia (`elif`/`else`).
    pub fn emendar(&mut self, marca: usize, cabecalho: impl AsRef<str>) -> usize {
        if self.py {
            if self.instrucoes == marca {
                self.linha("pass");
            }
            self.ind -= 1;
            self.abrir(cabecalho)
        } else {
            self.ind -= 1;
            self.linha(format!("}} {} {{", cabecalho.as_ref()));
            self.ind += 1;
            self.instrucoes
        }
    }

    /// `if cond` no formato do alvo.
    pub fn se(&mut self, cond: &str) -> String {
        if self.py {
            format!("if {cond}")
        } else {
            format!("if ({})", sem_parenteses(cond))
        }
    }

    pub fn senao_se(&mut self, cond: &str) -> String {
        if self.py {
            format!("elif {cond}")
        } else {
            format!("else if ({})", sem_parenteses(cond))
        }
    }

    pub fn fim_instr(&self) -> &'static str {
        if self.py {
            ""
        } else {
            ";"
        }
    }

    pub fn indentacao(&self) -> usize {
        self.ind
    }

    pub fn tem_pre(&self) -> bool {
        !self.pre.is_empty()
    }

    pub fn novo_temp(&mut self, base: &str) -> String {
        self.temp += 1;
        format!("_{base}{}", self.temp)
    }

    pub fn nulo(&self) -> &'static str {
        if self.py {
            "None"
        } else {
            "null"
        }
    }

    pub fn verdadeiro(&self) -> &'static str {
        if self.py {
            "True"
        } else {
            "true"
        }
    }

    // ----- diagnósticos ----------------------------------------------------------------

    pub fn erro(&mut self, codigo: &'static str, msg: String, span: Span, rot: &str) {
        let d = Diagnostico::erro(codigo, msg).em(span, rot.to_string());
        self.diags.push(d);
    }

    /// Uma construção sem tradução fiel. Devolve o comentário que entra no lugar.
    pub fn sem_traducao(&mut self, nome: &str, motivo: &str, span: Span) -> String {
        let alvo = if self.py { "Python" } else { "JavaScript" };
        let d = Diagnostico::erro("E4001", format!("`{nome}` não tem tradução para {alvo}"))
            .em(span, "sem tradução fiel")
            .explicando(format!("`{nome}` {motivo}"))
            .sugerindo(
                "tire esta parte antes de traduzir, ou use `--forcar` para traduzir com um comentário no lugar",
            );
        self.diags.push(d);
        format!("sem tradução: {nome}")
    }

    // ----- tipos -----------------------------------------------------------------------

    pub fn tipo(&self, e: &Expr) -> Tipo {
        self.a
            .tipos
            .get(&e.id)
            .map(Tipo::sem_nativos)
            .unwrap_or(Tipo::Erro)
    }

    pub fn eh_inteiro(&self, e: &Expr) -> bool {
        matches!(self.tipo(e), Tipo::Inteiro | Tipo::Grande) && !self.a.para_real.contains(&e.id)
    }

    pub fn eh_real(&self, e: &Expr) -> bool {
        match self.tipo(e) {
            Tipo::Real => true,
            Tipo::Inteiro | Tipo::Qualquer => self.a.para_real.contains(&e.id),
            _ => false,
        }
    }

    pub fn eh_numero(&self, e: &Expr) -> bool {
        self.eh_inteiro(e) || self.eh_real(e)
    }

    pub fn eh_texto(&self, e: &Expr) -> bool {
        matches!(self.tipo(e), Tipo::Texto)
    }

    /// O valor tem tipo que o JavaScript compara com `===`?
    /// Nome da classe do tipo de `e`, se for um objeto de classe do programa.
    pub fn classe_de(&self, e: &Expr) -> Option<String> {
        match self.tipo(e) {
            Tipo::Objeto(r) => Some(r.nome.to_string()),
            Tipo::Opcional(t) => match *t {
                Tipo::Objeto(r) => Some(r.nome.to_string()),
                _ => None,
            },
            _ => None,
        }
    }

    /// A classe (do programa) tem um método com esse nome (operador incluído)?
    pub fn classe_tem_operador(&self, classe: &str, op: &str) -> bool {
        self.operador_da_classe(classe, op).is_some()
    }

    /// A função que redefine o operador `op` na classe (ou num ancestral).
    pub fn operador_da_classe(&self, classe: &str, op: &str) -> Option<&'a Funcao> {
        let mut atual = Some(classe.to_string());
        let mut voltas = 0;
        while let Some(c) = atual {
            voltas += 1;
            if voltas > 50 {
                break;
            }
            let info = self.classes.get(&c)?;
            for m in &info.classe.membros {
                if let MembroK::Metodo {
                    tipo: TipoMetodo::Operador,
                    funcao,
                    ..
                } = &m.k
                {
                    if funcao.nome.as_ref().is_some_and(|d| d.nome == op) {
                        return Some(funcao);
                    }
                }
            }
            atual = info.classe.pai.as_ref().and_then(nome_tipo);
        }
        None
    }

    /// O primeiro parâmetro do operador redefinido é `real`?
    pub fn operador_quer_real(&self, classe: &str, op: &str) -> bool {
        self.operador_da_classe(classe, op).is_some_and(|f| {
            // o primeiro parâmetro guardado é o próprio objeto (sem tipo)
            f.params.iter().find(|p| p.tipo.is_some()).and_then(|p| p.tipo.as_ref()).is_some_and(
                |t| matches!(t, TipoAst::Nome { nome, argumentos, .. } if nome == "real" && argumentos.is_empty()),
            )
        })
    }

    /// Valor inicial de uma variável declarada sem valor.
    pub fn valor_padrao(&mut self, t: Option<&Tipo>) -> String {
        let py = self.py;
        match t {
            Some(Tipo::Inteiro) | Some(Tipo::Grande) => {
                if py {
                    "0".into()
                } else {
                    "0n".into()
                }
            }
            Some(Tipo::Real) => "0.0".into(),
            Some(Tipo::Texto) => "\"\"".into(),
            Some(Tipo::Logico) => if py { "False" } else { "false" }.into(),
            Some(Tipo::Caractere) => "gandr.Caractere(\"\\x00\")".into(),
            Some(Tipo::Vetor(_)) => "[]".into(),
            Some(Tipo::Dicionario(..)) => {
                if py {
                    "{}".into()
                } else {
                    "gandr.dicionario()".into()
                }
            }
            Some(Tipo::Conjunto(_)) => "gandr.conjunto()".into(),
            _ => self.nulo().into(),
        }
    }

    pub fn tipo_decl(&self, id: Id) -> Option<Tipo> {
        self.a.tipos_decl.get(&id).map(Tipo::sem_nativos)
    }

    // ----- nomes -----------------------------------------------------------------------

    /// Nome de uma declaração no alvo.
    pub fn nome_decl(&self, d: &Decl) -> String {
        self.n
            .de(d.id)
            .map(str::to_string)
            .unwrap_or_else(|| comum::seguro(&d.nome, self.py))
    }

    /// Nome de um atributo (campo, método) no alvo.
    pub fn atributo(&self, nome: &str) -> String {
        if self.py && PALAVRAS_PY.contains(&nome) {
            format!("{nome}_")
        } else {
            nome.to_string()
        }
    }

    /// Nome de uma classe do Gandr usada pelo nome (`ErroDeValor` vem do apoio).
    pub fn nome_classe(&self, nome: &str) -> String {
        if embutida(nome) {
            format!("gandr.{nome}")
        } else if let Some((m, n)) = nome.split_once('.') {
            format!("{}.{}", comum::seguro(m, self.py), self.atributo(n))
        } else {
            self.nome_global_texto(nome)
        }
    }

    /// Nome de algo do topo deste arquivo (ou importado) pelo texto.
    pub fn nome_global_texto(&self, nome: &str) -> String {
        comum::seguro(nome, self.py)
    }

    // ----- módulo ----------------------------------------------------------------------

    pub fn traduzir(mut self) -> (String, Vec<Diagnostico>) {
        if let Some((nivel, span)) = &self.m.programa.nivel {
            let d = Diagnostico::aviso(
                "W0401",
                format!("o nível `{}` não vale no código traduzido", nivel.nome()),
            )
            .em(*span, "ignorado na tradução")
            .explicando("os níveis limitam os recursos que o Gandr aceita; a linguagem de destino não tem essa ideia, então a linha some da tradução");
            self.diags.push(d);
        }
        self.registrar_extensoes();
        self.cabecalho();
        let instrs = &self.m.programa.instrucoes;
        // importações no topo, depois funções e classes: o Gandr deixa usar
        // antes de declarar
        let (importacoes, outras): (Vec<&Instr>, Vec<&Instr>) =
            instrs.iter().partition(|i| eh_importacao(i));
        for i in &importacoes {
            self.instr(i);
        }
        if !importacoes.is_empty() {
            self.vazia();
        }
        let (decls, resto): (Vec<&Instr>, Vec<&Instr>) =
            outras.into_iter().partition(|i| eh_declaracao(i));
        let decls = ordenar_classes(decls);
        let tem_decls = !decls.is_empty();
        for i in decls {
            self.instr(i);
            self.vazia();
        }
        if tem_decls && !resto.is_empty() {
            self.vazia();
        }
        for i in resto {
            self.instr(i);
        }
        self.despejar_pre();
        while self.linhas.last().is_some_and(|l| l.is_empty()) {
            self.linhas.pop();
        }
        let mut texto = self.linhas.join("\n");
        texto.push('\n');
        if self.usa_importlib {
            texto = texto.replacen(
                "import gandr_apoio as gandr\n",
                "import importlib\nimport gandr_apoio as gandr\n",
                1,
            );
        }
        (texto, self.diags)
    }

    fn cabecalho(&mut self) {
        let origem = format!("{}.gandr", self.m.caminho);
        if self.py {
            self.comentario(format!(
                "Traduzido do Gandr ({origem}) por `gandr traduzir --para python`.\n\
                 As funções da biblioteca do Gandr ficam em gandr_apoio.py, com os mesmos nomes.\n\
                 Diferença: os inteiros do Python não têm limite (no Gandr, passar de 64 bits é o erro E3001)."
            ));
            // módulos em subpastas também acham o apoio, porque o Python
            // procura na pasta do programa principal
            self.linha("import gandr_apoio as gandr");
        } else {
            self.comentario(format!(
                "Traduzido do Gandr ({origem}) por `gandr traduzir --para javascript`.\n\
                 Os inteiros do Gandr viram BigInt (1n) e os reais viram Number (1.0), para que os\n\
                 dois tipos continuem diferentes. As funções da biblioteca ficam em gandr_apoio.js.\n\
                 Diferença: BigInt não tem limite (no Gandr, passar de 64 bits é o erro E3001)."
            ));
            let profundidade = self.m.caminho.matches('/').count();
            let caminho = if profundidade == 0 {
                "./gandr_apoio.js".to_string()
            } else {
                format!("{}gandr_apoio.js", "../".repeat(profundidade))
            };
            self.linha(format!("import * as gandr from \"{caminho}\";"));
        }
        self.vazia();
    }

    /// Caminho de import de outro módulo do programa.
    pub fn caminho_modulo(&mut self, texto: &str, span: Span) -> Option<String> {
        let alvo = self.m.importacoes.get(texto).cloned()?;
        // módulos da biblioteca escritos em Gandr (`estruturas`, `algoritmos`)
        if let Some(nome) = alvo.strip_prefix(MODULO_DA_BIBLIOTECA) {
            let lingua = if self.py { "Python" } else { "JavaScript" };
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
            self.comentario(format!("sem tradução: importar de {nome}"));
            return None;
        }
        if self.py {
            let partes: Vec<&str> = alvo.split('/').collect();
            if partes.iter().any(|p| !eh_identificador(p)) {
                self.erro(
                    "E4002",
                    format!("o caminho `{alvo}` não vira um nome de módulo do Python"),
                    span,
                    "caminho sem tradução",
                );
                return None;
            }
            Some(partes.join("."))
        } else {
            let de = self.m.caminho.matches('/').count();
            let prefixo = if de == 0 {
                "./".to_string()
            } else {
                "../".repeat(de)
            };
            Some(format!("{prefixo}{alvo}.js"))
        }
    }
}

/// Palavras-chave do Python que não podem ser nome de atributo.
const PALAVRAS_PY: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
    "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];

pub fn embutida(nome: &str) -> bool {
    gandr_diagnosticos::CLASSES_ERRO
        .iter()
        .any(|(n, _)| *n == nome)
        || gandr_diagnosticos::CLASSES_EXTRAS.contains(&nome)
}

pub fn eh_identificador(s: &str) -> bool {
    let mut cs = s.chars();
    matches!(cs.next(), Some(c) if c.is_alphabetic() || c == '_')
        && cs.all(|c| c.is_alphanumeric() || c == '_')
}

/// Tira um par de parênteses que envolve a expressão inteira.
pub fn sem_parenteses(s: &str) -> &str {
    let b = s.as_bytes();
    if b.len() < 2 || b[0] != b'(' || b[b.len() - 1] != b')' {
        return s;
    }
    let mut prof = 0i32;
    let mut aspas: Option<char> = None;
    let mut escape = false;
    for (i, c) in s.char_indices() {
        if let Some(q) = aspas {
            if escape {
                escape = false;
            } else if c == '\\' {
                escape = true;
            } else if c == q {
                aspas = None;
            }
            continue;
        }
        match c {
            '"' | '\'' | '`' => aspas = Some(c),
            '(' => prof += 1,
            ')' => {
                prof -= 1;
                if prof == 0 && i != s.len() - 1 {
                    return s;
                }
            }
            _ => {}
        }
    }
    &s[1..s.len() - 1]
}

pub fn nome_tipo(t: &TipoAst) -> Option<String> {
    match t {
        TipoAst::Nome { nome, .. } => Some(nome.clone()),
        _ => None,
    }
}

/// `importar ...` (ou `exportar { ... } de ...`, que também importa).
fn eh_importacao(i: &Instr) -> bool {
    match &i.tipo {
        InstrK::Importar(_) => true,
        // `exportar { a }` sem `de` fica no lugar: os nomes precisam existir antes
        InstrK::Exportar(dentro) => {
            matches!(&dentro.tipo, InstrK::Importar(imp) if !imp.modulo.is_empty())
        }
        _ => false,
    }
}

fn eh_declaracao(i: &Instr) -> bool {
    match &i.tipo {
        InstrK::Funcao(_) | InstrK::Classe(_) => true,
        InstrK::Exportar(dentro) => eh_declaracao(dentro),
        _ => false,
    }
}

fn classe_de_instr(i: &Instr) -> Option<&Classe> {
    match &i.tipo {
        InstrK::Classe(c) => Some(c),
        InstrK::Exportar(dentro) => classe_de_instr(dentro),
        _ => None,
    }
}

/// Classes antes das que herdam delas (o alvo precisa da mãe já definida).
fn ordenar_classes(decls: Vec<&Instr>) -> Vec<&Instr> {
    let nomes: Vec<Option<String>> = decls
        .iter()
        .map(|i| classe_de_instr(i).map(|c| c.nome.nome.clone()))
        .collect();
    // as aninhadas saem dentro da classe de fora: o que elas herdam conta
    // como dependência da classe do topo
    let raiz = |n: &str| n.split('.').next().unwrap_or(n).to_string();
    let deps_de = |c: &Classe| -> Vec<String> {
        c.pai
            .iter()
            .chain(c.interfaces.iter())
            .chain(c.mesclas.iter())
            .filter_map(nome_tipo)
            .collect()
    };
    let aninhadas: Vec<&Classe> = decls
        .iter()
        .filter_map(|i| classe_de_instr(i))
        .filter(|c| c.externa.is_some())
        .collect();
    let deps = |i: &Instr| -> Vec<String> {
        let Some(c) = classe_de_instr(i) else {
            return Vec::new();
        };
        let mut v = deps_de(c);
        for a in aninhadas
            .iter()
            .filter(|a| raiz(&a.nome.nome) == c.nome.nome)
        {
            v.extend(
                deps_de(a)
                    .iter()
                    .map(|d| raiz(d))
                    .filter(|d| *d != c.nome.nome),
            );
        }
        v
    };
    let mut feitos: HashSet<usize> = HashSet::new();
    let mut ordem = Vec::new();
    fn visitar<'x>(
        k: usize,
        decls: &[&'x Instr],
        nomes: &[Option<String>],
        deps: &dyn Fn(&Instr) -> Vec<String>,
        feitos: &mut HashSet<usize>,
        ordem: &mut Vec<&'x Instr>,
        prof: usize,
    ) {
        if feitos.contains(&k) || prof > 100 {
            return;
        }
        feitos.insert(k);
        for d in deps(decls[k]) {
            if let Some(j) = nomes.iter().position(|n| n.as_deref() == Some(d.as_str())) {
                visitar(j, decls, nomes, deps, feitos, ordem, prof + 1);
            }
        }
        ordem.push(decls[k]);
    }
    // funções primeiro (só definem), depois as classes em ordem de herança
    for (k, i) in decls.iter().enumerate() {
        match classe_de_instr(i) {
            None => {
                feitos.insert(k);
                ordem.push(*i);
            }
            Some(c) if c.externa.is_some() => {
                feitos.insert(k);
            }
            _ => {}
        }
    }
    for k in 0..decls.len() {
        visitar(k, &decls, &nomes, &deps, &mut feitos, &mut ordem, 0);
    }
    ordem
}

fn funcoes_do_topo<'a>(m: &'a ModuloEntrada<'a>) -> Vec<(u32, &'a Funcao)> {
    let mut v = Vec::new();
    for i in &m.programa.instrucoes {
        let i = match &i.tipo {
            InstrK::Exportar(dentro) => &dentro.tipo,
            i => i,
        };
        if let InstrK::Funcao(f) = i {
            let g = f
                .nome
                .as_ref()
                .and_then(|n| m.analise.globais_decl.get(&n.id));
            v.extend(g.map(|g| (*g, &**f)));
        }
    }
    v
}

/// O tipo escrito é `real` ou `real?`.
fn escrito_real(t: &Option<TipoAst>) -> bool {
    let t = match t {
        Some(TipoAst::Opcional(t, _)) => Some(&**t),
        t => t.as_ref(),
    };
    matches!(t, Some(TipoAst::Nome { nome, .. }) if nome == "real")
}

fn coletar_classes<'a>(instrs: &'a [Instr], f: &mut dyn FnMut(&'a Classe)) {
    for i in instrs {
        match &i.tipo {
            InstrK::Classe(c) => f(c),
            InstrK::Exportar(dentro) => coletar_classes(std::slice::from_ref(&**dentro), f),
            _ => {}
        }
    }
}
