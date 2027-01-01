//! Verificador: resolve nomes, confere tipos, aplica o nível da disciplina e
//! emite as dicas pedagógicas.
//!
//! O resultado (`Analise`) são tabelas indexadas pelos identificadores da
//! árvore sintática. O compilador lê essas tabelas; ele não refaz a resolução
//! de nomes de tipos nem decide conversões.

use crate::nativas::{metodo_por_nome, metodos_de, Receptor, ESPACOS, METODOS, NATIVAS};
use crate::tipos::{Conversao, Tipo};
use gandr_diagnosticos::numeros::{Faixa, Largura};
use gandr_diagnosticos::{mais_parecido, sem_acentos, Diagnostico, Span};
use gandr_sintaxe::ast::*;
use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

mod apelidos;
mod compreensao;
mod controle;
mod desestruturacao;
mod ensino;
mod exatos;
mod externo;
mod faixas;
mod laco_valor;
mod modulos;
mod padroes;
mod paralelo;
mod poo;
mod poo_expr;
mod redefinicoes;
mod sobrecarga;
mod visualizar;
pub use padroes::{chave_padrao, padrao_de_caso, InfoPadrao};
pub use poo::{
    ClasseCompilada, InfoCampo, InfoClasse, InfoExtensao, InfoGenerico, InfoMetodo, InfoVariante,
    TesteTipo,
};
pub use redefinicoes::metodo_de_texto_basico;

/// A que um nome se refere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ref {
    /// Variável local ou parâmetro, pelo identificador da declaração.
    Local(Id),
    /// Variável ou função do topo do programa.
    Global(u32),
    /// Função ou constante da biblioteca padrão (índice em `NATIVAS`).
    Nativa(u32),
}

/// De onde vem o valor de cada parâmetro numa chamada, já na ordem dos parâmetros.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FonteArg {
    Arg(usize),
    Ausente,
}

#[derive(Debug, Clone)]
pub struct ParamSig {
    pub nome: String,
    pub tipo: Tipo,
    pub opcional: bool,
    /// Faixa do tipo com tamanho do parâmetro (`b: byte`), para conferir
    /// as constantes passadas como argumento.
    pub faixa: Option<Faixa>,
}

#[derive(Debug, Clone)]
pub struct Assinatura {
    pub params: Vec<ParamSig>,
    pub retorno: Tipo,
    pub variadico: Option<usize>,
}

impl Assinatura {
    pub fn tipo(&self) -> Tipo {
        Tipo::Funcao(
            self.params.iter().map(|p| p.tipo.clone()).collect(),
            Box::new(self.retorno.clone()),
        )
    }
}

#[derive(Debug, Clone)]
pub struct InfoGlobal {
    pub nome: String,
    pub tipo: Tipo,
    pub constante: bool,
    pub assinatura: Option<Rc<Assinatura>>,
    pub span: Span,
}

enum SigNativa {
    Funcao(Rc<Assinatura>),
    Constante(Tipo),
}

/// Estado que sobrevive entre análises (o REPL analisa uma entrada por vez).
pub struct Contexto {
    pub globais: Vec<InfoGlobal>,
    por_nome: HashMap<String, u32>,
    subst: Vec<Option<Tipo>>,
    /// Assinaturas da biblioteca, lidas na primeira vez que o programa usa
    /// cada uma (ler todas na partida custava quase toda a partida).
    nativas: Vec<OnceCell<SigNativa>>,
    metodos: Vec<OnceCell<Rc<Assinatura>>>,
    /// No REPL, redeclarar um nome do topo substitui o anterior.
    pub modo_repl: bool,
    /// Pula as dicas pedagógicas (só avisos e dicas, nunca erros): os módulos
    /// embutidos da biblioteca não são código do aluno e os avisos deles não
    /// aparecem.
    pub sem_dicas: bool,
    /// Classes, interfaces, registros e enumerações de todos os módulos.
    pub classes: Vec<InfoClasse>,
    classes_por_nome: HashMap<String, u32>,
    /// Nomes exportados de cada módulo do usuário, pela chave do módulo.
    pub modulos: HashMap<String, Vec<(String, u32)>>,
    /// Como cada `importar "..."` do módulo atual se resolve (texto escrito para chave).
    pub resolucao: HashMap<String, String>,
    /// Funções marcadas com `@obsoleto`, pela global.
    obsoletos: HashMap<u32, String>,
    /// Parâmetros de tipo de classes e funções genéricas.
    pub genericos: Vec<InfoGenerico>,
    /// Métodos de extensão (`extensão texto { ... }`).
    pub extensoes: Vec<InfoExtensao>,
    /// Chave do módulo sendo verificado.
    pub modulo_atual: String,
    /// Anotações de `@pura`, `@complexidade` e `@limiteTempo` para a `ajuda`:
    /// (global da função, "") ou (global da classe, nome do método).
    pub anotacoes: HashMap<(u32, String), Vec<String>>,
    /// Comentários `///` dos módulos já verificados (as posições são do
    /// projeto inteiro), para `ajuda(Pilha)` mostrar a documentação de uma
    /// classe importada.
    pub docs_modulos: Vec<gandr_sintaxe::ast::Documentacao>,
    /// Globais declaradas com um tipo de tamanho (`int`, `byte`...), pela global.
    pub faixas_global: HashMap<u32, Faixa>,
    /// Campos declarados com um tipo de tamanho: (classe dona, nome do campo).
    pub faixas_campo: HashMap<(u32, String), Faixa>,
}

#[derive(Debug, Default)]
pub struct Analise {
    pub tipos: HashMap<Id, Tipo>,
    pub tipos_decl: HashMap<Id, Tipo>,
    pub refs: HashMap<Id, Ref>,
    /// Declarações locais capturadas por funções internas (vivem numa célula).
    pub capturadas: HashSet<Id>,
    /// Ordem dos argumentos de cada chamada (pelo id da chamada).
    pub args: HashMap<Id, Vec<FonteArg>>,
    /// Método chamado (índice em `METODOS`), pelo id da chamada.
    pub metodos: HashMap<Id, u32>,
    /// Expressões inteiras (ou `qualquer`) que devem virar real: as que vão
    /// para um lugar de tipo real.
    pub para_real: HashSet<Id>,
    /// Expressões inteiras que devem virar `inteiroGrande`.
    pub para_grande: HashSet<Id>,
    /// Expressões inteiras que devem virar `decimal`.
    pub para_decimal: HashSet<Id>,
    /// As conversões que não são de um número só (tuplas e funções), com o
    /// tipo do lugar para onde o valor vai.
    pub conversoes: HashMap<Id, (Conversao, Tipo)>,
    /// Valores sem tipo, no todo ou em parte (`qualquer[]`), que vão para um
    /// lugar com tipo: as traduções com tipos escrevem a passagem de um a outro.
    pub encaixes: HashMap<Id, Tipo>,
    /// Alguma classe do programa vai para um lugar sem tipo (`cria(Ponto)`),
    /// onde uma chamada pode criar objetos dela.
    pub classes_soltas: bool,
    /// Alguma conta tem à esquerda um valor sem tipo que pode ser objeto de uma
    /// classe com aquele operador (`v * 2`).
    pub operadores_soltos: bool,
    /// As funções que vão para um lugar sem tipo, pelo id da expressão.
    pub funcoes_soltas: HashSet<Id>,
    /// Métodos (classe e nome) que devolvem inteiro onde a mãe ou a interface
    /// diz real, com o retorno que ela diz.
    pub retornos_alargados: HashMap<(String, String), Tipo>,
    /// Declarações do topo que viraram globais, pelo id da declaração.
    pub globais_decl: HashMap<Id, u32>,
    /// `para cada x em dicionário` com um só nome percorre as chaves (pelo id do iterável).
    pub para_chaves: HashSet<Id>,
    /// Classes declaradas neste programa, pelo id da declaração da classe.
    pub classes: HashMap<Id, ClasseCompilada>,
    /// `novo Classe(...)`: global da classe, pelo id da expressão.
    pub novos: HashMap<Id, u32>,
    /// `super.m(...)`: global da classe mãe, pelo id da chamada.
    pub supers: HashMap<Id, u32>,
    /// Variante de enumeração usada sem o nome da enumeração: (global, variante).
    pub variantes_nome: HashMap<Id, (u32, String)>,
    /// Padrões de variante do `escolha`, pelo início do trecho: índice da variante.
    pub padroes: HashMap<u32, u32>,
    /// `x é Tipo`, pelo id da expressão.
    pub eh: HashMap<Id, TesteTipo>,
    /// Classe de cada `pegue (e: Tipo)`, pelo início do trecho do `pegue`.
    pub pegues: HashMap<u32, u32>,
    /// Demais classes de um `pegue (e: A | B)`, pelo início do trecho do `pegue`.
    pub pegues_extra: HashMap<u32, Vec<u32>>,
    /// Padrões completos (`escolha`, `se var`, `enquanto var`), pelo trecho de cada nó.
    pub padroes_completos: HashMap<(u32, u32), InfoPadrao>,
    /// `x é Variante`, pelo id da expressão: global da enumeração, variante e
    /// se é preciso testar a classe antes (valor que pode não ser da enumeração).
    pub eh_variante: HashMap<Id, (u32, u32, bool)>,
    /// Campo de variante lido depois de `x é Variante`: posição do campo, pelo id do objeto.
    pub campos_variante: HashMap<Id, u16>,
    /// `importar("nome")`: chave do módulo no carregador, pelo id da expressão.
    pub importacoes_dinamicas: HashMap<Id, String>,
    /// Nomes exportados pelo módulo: (nome, global).
    pub exportados: Vec<(String, u32)>,
    /// Funções com `@memorizar`, pelo id da função.
    pub memorizar: HashSet<Id>,
    /// Construtores que precisam chamar o da classe mãe antes do corpo (pelo id da função).
    pub super_implicito: HashMap<Id, u32>,
    /// Nome interno do construtor da mãe chamado sozinho, quando não é o
    /// `construtor` (a versão sem parâmetros de um construtor sobrecarregado).
    pub super_implicito_nome: HashMap<Id, String>,
    /// Nome interno do método ou construtor escolhido entre as versões de uma
    /// sobrecarga, pelo id da chamada (ou do `novo`).
    pub sobrecargas: HashMap<Id, String>,
    /// Nome interno de cada método declarado que é uma versão extra de uma
    /// sobrecarga, pelo id da função.
    pub metodos_internos: HashMap<Id, String>,
    /// Declarações (variáveis, parâmetros e campos) com um tipo de tamanho
    /// (`int`, `byte`, `float`...), pelo id da declaração.
    pub faixas_decl: HashMap<Id, Faixa>,
    /// Valores que a máquina confere antes de guardar num lugar com tamanho,
    /// pelo id da expressão do valor.
    pub faixas_valor: HashMap<Id, Faixa>,
    /// Alvos de `x += v`, `x++` e de tuplas com tamanho: a máquina confere o
    /// valor novo antes de guardar, pelo id do alvo.
    pub faixas_alvo: HashMap<Id, Faixa>,
    /// Campo com tamanho lido ou alterado, pelo id da expressão `obj.campo`.
    pub faixas_membro: HashMap<Id, Faixa>,
    /// Tipo de retorno com tamanho, pelo id da função.
    pub faixas_retorno: HashMap<Id, Faixa>,
    /// Métodos de extensão declarados: global da função, pelo id da função.
    pub extensoes: HashMap<Id, u32>,
    /// Chamadas de métodos de extensão: global da função, pelo id da chamada.
    pub chamadas_extensao: HashMap<Id, u32>,
    /// `ajuda(Classe)` ou `ajuda(função)` do programa: o texto já pronto, pelo id da chamada.
    pub ajudas: HashMap<Id, String>,
    pub diagnosticos: Vec<Diagnostico>,
    pub nivel: Option<Nivel>,
}

const BASE_GENERICO: u32 = u32::MAX - 32;

impl Default for Contexto {
    fn default() -> Self {
        Self::new()
    }
}

impl Contexto {
    pub fn new() -> Self {
        let mut ctx = Contexto {
            globais: Vec::new(),
            por_nome: HashMap::new(),
            subst: Vec::new(),
            nativas: Vec::new(),
            metodos: Vec::new(),
            modo_repl: false,
            sem_dicas: false,
            classes: Vec::new(),
            classes_por_nome: HashMap::new(),
            modulos: HashMap::new(),
            resolucao: HashMap::new(),
            obsoletos: HashMap::new(),
            genericos: Vec::new(),
            extensoes: Vec::new(),
            modulo_atual: String::new(),
            anotacoes: HashMap::new(),
            docs_modulos: Vec::new(),
            faixas_global: HashMap::new(),
            faixas_campo: HashMap::new(),
        };
        ctx.registrar_erros();
        ctx.nativas.resize_with(NATIVAS.len(), OnceCell::new);
        ctx.metodos.resize_with(METODOS.len(), OnceCell::new);
        ctx
    }

    /// Assinatura da função nativa `idx`, lida na primeira vez.
    fn nativa(&self, idx: usize) -> &SigNativa {
        self.nativas[idx].get_or_init(|| ler_nativa(idx))
    }

    /// Assinatura do método embutido `idx`, lida na primeira vez.
    fn metodo_sig(&self, idx: usize) -> Rc<Assinatura> {
        self.metodos[idx].get_or_init(|| ler_metodo(idx)).clone()
    }

    pub fn tipo_global(&self, nome: &str) -> Option<Tipo> {
        let i = *self.por_nome.get(nome)?;
        Some(resolver_com(&self.subst, &self.globais[i as usize].tipo))
    }

    pub fn resolver(&self, t: &Tipo) -> Tipo {
        resolver_com(&self.subst, t)
    }
}

/// Texto comparado com número: quase sempre um valor lido com `leia()`.
fn sugestao_texto_e_numero(d: Diagnostico, a: &Tipo, b: &Tipo) -> Diagnostico {
    let numero = match (a, b) {
        (Tipo::Texto, n) | (n, Tipo::Texto) if n.eh_numerico() => n,
        _ => return d,
    };
    if d.sugestao.is_some() {
        return d;
    }
    let tipo = if *numero == Tipo::Inteiro {
        "inteiro"
    } else {
        "real"
    };
    d.sugerindo(format!(
        "se o texto veio do teclado, leia já o número com `leia.{tipo}(...)`; para converter um texto use {tipo}(valor)"
    ))
}

/// Uma chamada `leia(...)`, que devolve texto.
fn eh_leitura(valor: &Expr) -> bool {
    matches!(&valor.tipo, ExprK::Chamada { funcao, .. }
        if matches!(&funcao.tipo, ExprK::Nome(n) if n == "leia"))
}

/// `var n: inteiro = leia()` com o valor direto do teclado: a correção é ler já
/// o número, e não converter o texto depois.
fn sugestao_leitura(mut d: Diagnostico, valor: &Expr, para: &Tipo) -> Diagnostico {
    let metodo = match para {
        Tipo::Inteiro => "leia.inteiro",
        Tipo::Real => "leia.real",
        _ => return d,
    };
    if eh_leitura(valor) {
        d.sugestao = Some(format!("para ler um número do teclado use `{metodo}(...)`"));
    }
    d
}

fn ler_nativa(idx: usize) -> SigNativa {
    let n = &NATIVAS[idx];
    if let Some(t) = n.assinatura.strip_prefix(':') {
        SigNativa::Constante(ler_tipo(t.trim()))
    } else {
        SigNativa::Funcao(Rc::new(ler_assinatura(n.assinatura, n.variadico)))
    }
}

fn ler_metodo(idx: usize) -> Rc<Assinatura> {
    let m = &METODOS[idx];
    Rc::new(ler_assinatura(m.assinatura, m.variadico))
}

fn ler_assinatura(texto: &str, variadico: Option<usize>) -> Assinatura {
    let fonte = format!("função f{texto} {{}}");
    let r = gandr_sintaxe::analisar(&fonte);
    assert!(
        r.diagnosticos.is_empty(),
        "assinatura nativa inválida: {texto}: {:?}",
        r.diagnosticos
    );
    let InstrK::Funcao(f) = &r.programa.instrucoes[0].tipo else {
        unreachable!()
    };
    Assinatura {
        params: f
            .params
            .iter()
            .map(|p| ParamSig {
                nome: p.decl.nome.clone(),
                tipo: tipo_fixo(p.tipo.as_ref().expect("parâmetro nativo sem tipo")),
                opcional: p.padrao.is_some(),
                faixa: None,
            })
            .collect(),
        retorno: f.retorno.as_ref().map(tipo_fixo).unwrap_or(Tipo::Vazio),
        variadico,
    }
}

fn ler_tipo(texto: &str) -> Tipo {
    let fonte = format!("var x: {texto}");
    let r = gandr_sintaxe::analisar(&fonte);
    let InstrK::Var {
        anotacao: Some(t), ..
    } = &r.programa.instrucoes[0].tipo
    else {
        unreachable!()
    };
    tipo_fixo(t)
}

/// Converte tipos escritos nas assinaturas nativas (sem erros possíveis).
fn tipo_fixo(t: &TipoAst) -> Tipo {
    match t {
        TipoAst::Nome {
            nome, argumentos, ..
        } => {
            if nome.len() == 1 && nome.chars().next().unwrap().is_ascii_uppercase() {
                return Tipo::Var(BASE_GENERICO + (nome.as_bytes()[0] - b'A') as u32);
            }
            match tipo_primitivo(nome) {
                Some(t) => t,
                None if sem_acentos(nome) == "dicionario" => Tipo::Dicionario(
                    Box::new(tipo_fixo(&argumentos[0])),
                    Box::new(tipo_fixo(&argumentos[1])),
                ),
                None if nome == "conjunto" => Tipo::Conjunto(Box::new(tipo_fixo(&argumentos[0]))),
                None if nome == "Medicao" => Tipo::Objeto(crate::tipos::RefClasse {
                    id: poo::MEDICAO,
                    nome: nome.as_str().into(),
                    args: Vec::new(),
                }),
                None if Receptor::por_nome_tipo(nome).is_some() => {
                    Tipo::Nativo(Receptor::por_nome_tipo(nome).unwrap())
                }
                None => panic!("tipo desconhecido na assinatura: {nome}"),
            }
        }
        TipoAst::Vetor(t, _) => Tipo::vetor(tipo_fixo(t)),
        TipoAst::Opcional(t, _) => Tipo::opcional(tipo_fixo(t)),
        TipoAst::Tupla(v, _) => Tipo::Tupla(v.iter().map(tipo_fixo).collect()),
        TipoAst::Funcao(p, r, _) => {
            Tipo::Funcao(p.iter().map(tipo_fixo).collect(), Box::new(tipo_fixo(r)))
        }
    }
}

fn tipo_primitivo(nome: &str) -> Option<Tipo> {
    Some(match sem_acentos(nome).as_str() {
        "inteiro" => Tipo::Inteiro,
        "real" | "numero" => Tipo::Real,
        "logico" => Tipo::Logico,
        "caractere" => Tipo::Caractere,
        "texto" => Tipo::Texto,
        "vazio" => Tipo::Vazio,
        "qualquer" => Tipo::Qualquer,
        "intervalo" => Tipo::Intervalo,
        "nunca" => Tipo::Nunca,
        "inteiroGrande" | "longo" => Tipo::Grande,
        "decimal" => Tipo::Decimal,
        "int" | "long" | "short" | "byte" | "sbyte" | "ushort" | "uint" => Tipo::Inteiro,
        "float" | "double" => Tipo::Real,
        _ => return None,
    })
}

fn resolver_com(subst: &[Option<Tipo>], t: &Tipo) -> Tipo {
    match t {
        Tipo::Var(v) => match subst.get(*v as usize).and_then(|x| x.as_ref()) {
            Some(t) => resolver_com(subst, t),
            None => t.clone(),
        },
        Tipo::Vetor(t) => Tipo::Vetor(Box::new(resolver_com(subst, t))),
        Tipo::Opcional(t) => Tipo::opcional(resolver_com(subst, t)),
        Tipo::Conjunto(t) => Tipo::Conjunto(Box::new(resolver_com(subst, t))),
        Tipo::Tarefa(t) => Tipo::Tarefa(Box::new(resolver_com(subst, t))),
        Tipo::Dicionario(k, v) => Tipo::Dicionario(
            Box::new(resolver_com(subst, k)),
            Box::new(resolver_com(subst, v)),
        ),
        Tipo::Tupla(v) => Tipo::Tupla(v.iter().map(|t| resolver_com(subst, t)).collect()),
        Tipo::Funcao(p, r) => Tipo::Funcao(
            p.iter().map(|t| resolver_com(subst, t)).collect(),
            Box::new(resolver_com(subst, r)),
        ),
        Tipo::Objeto(c) if !c.args.is_empty() => Tipo::Objeto(crate::tipos::RefClasse {
            id: c.id,
            nome: c.nome.clone(),
            args: c.args.iter().map(|t| resolver_com(subst, t)).collect(),
        }),
        t => t.clone(),
    }
}

/// O tipo (já resolvido) usa a variável de tipo `v` em algum lugar?
fn contem_var(t: &Tipo, v: u32) -> bool {
    match t {
        Tipo::Var(w) => *w == v,
        Tipo::Vetor(t) | Tipo::Opcional(t) | Tipo::Conjunto(t) | Tipo::Tarefa(t) => {
            contem_var(t, v)
        }
        Tipo::Dicionario(k, x) => contem_var(k, v) || contem_var(x, v),
        Tipo::Tupla(ts) => ts.iter().any(|t| contem_var(t, v)),
        Tipo::Funcao(ps, r) => ps.iter().any(|t| contem_var(t, v)) || contem_var(r, v),
        Tipo::Objeto(c) => c.args.iter().any(|t| contem_var(t, v)),
        _ => false,
    }
}

fn receptor_de(t: &Tipo) -> Option<Receptor> {
    Some(match t {
        Tipo::Texto => Receptor::Texto,
        Tipo::Caractere => Receptor::Caractere,
        Tipo::Inteiro => Receptor::Inteiro,
        Tipo::Real => Receptor::Real,
        Tipo::Vetor(_) => Receptor::Vetor,
        Tipo::Dicionario(..) => Receptor::Dicionario,
        Tipo::Tupla(_) => Receptor::Tupla,
        Tipo::Intervalo => Receptor::Intervalo,
        Tipo::Conjunto(_) => Receptor::Conjunto,
        Tipo::Nativo(r) => *r,
        _ => return None,
    })
}

// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Simb {
    Local(usize),
    Global(u32),
}

struct Local {
    decl: Id,
    nome: String,
    tipo: Tipo,
    constante: bool,
    laco: bool,
    profundidade: u32,
    usada: bool,
    eh_param: bool,
    span: Span,
    assinatura: Option<Rc<Assinatura>>,
}

struct CtxFuncao {
    retorno: Tipo,
    /// Tipo de retorno escrito com tamanho (`int`, `byte`...).
    faixa_retorno: Option<Faixa>,
    declarado: bool,
    teve_retorno: bool,
    /// Algum `retorna` tem um valor de verdade (não o de uma função sem retorno).
    teve_valor: bool,
    decl: Option<Id>,
    nome: String,
    /// Corpo de `paralelo para cada` ou chamada de `tarefa`: vira uma função
    /// escondida que roda em outro núcleo.
    implicita: bool,
    /// Gerador (tem `produzir`): o tipo de cada item produzido.
    gerador: Option<Tipo>,
}

struct Verificador<'c> {
    ctx: &'c mut Contexto,
    a: Analise,
    escopos: Vec<HashMap<String, Simb>>,
    locais: Vec<Local>,
    funcoes: Vec<CtxFuncao>,
    /// `paralelo para cada` abertos: profundidade de função do corpo e posição
    /// do laço em `rotulos` (as variáveis e os laços de fora ficam abaixo).
    /// Corpos de `paralelo para cada` abertos: profundidade do corpo, quantos
    /// rótulos havia fora e os locais que são o item da volta.
    paralelos: Vec<(u32, usize, std::ops::Range<usize>)>,
    rotulos: Vec<Option<String>>,
    /// Laços usados como valor sendo verificados (`var r = para ... { sustar x }`).
    lacos_valor: Vec<laco_valor::LacoValor>,
    /// `tipo Nome = ...` do topo do arquivo.
    apelidos_tipo: HashMap<String, (Tipo, Span)>,
    assinaturas: HashMap<Id, Rc<Assinatura>>,
    /// Funções sem tipo de retorno escrito cujo corpo ainda não foi lido.
    sem_corpo_visto: Vec<(Id, Tipo)>,
    globais_usadas: HashSet<u32>,
    globais_novas: Vec<u32>,
    /// Variáveis criadas com `leia()`, que são texto (para a sugestão de ler número).
    lidos_como_texto: std::collections::HashSet<String>,
    /// Variáveis de blocos que já fecharam, com o lugar da declaração.
    fechadas: HashMap<String, Span>,
    /// Declarações citadas por um erro de uso antes da hora.
    citadas: std::collections::HashSet<Span>,
    /// Nomes que receberam valor sem o `var`, e quantas funções em volta.
    sem_var: std::collections::HashSet<(String, usize)>,
    /// O último nome chamado como função sem estar declarado.
    nome_de_funcao: Option<Span>,
    /// Nomes usados sem existir: nome, lugar e quantas funções em volta.
    sem_definicao: Vec<(String, Span, usize)>,
    nivel: Option<Nivel>,
    /// Classes cujos métodos estão sendo verificados (a de dentro por último).
    classe_atual: Vec<u32>,
    /// Tipos estreitados por `se x é C` e `se x != nulo`.
    estreitos: Vec<(String, Tipo)>,
    /// `x é Variante` em vigor: (posição em `estreitos`, nome, classe, variante).
    estreitos_variante: Vec<(usize, String, u32, u32)>,
    /// Tipo do objeto de cada `?.` aberto.
    alvos: Vec<Tipo>,
    /// Módulos padrão importados (nome canônico) e apelidos (`tudo como m`).
    espacos_importados: HashSet<String>,
    apelidos_espaco: HashMap<String, String>,
    /// Funções padrão importadas pelo nome (`importar { pi } de matemática`).
    nativas_importadas: HashMap<String, usize>,
    /// Módulos do usuário importados inteiros: nome usado para chave.
    modulos_apelido: HashMap<String, String>,
    /// Estamos dentro de um método estático (sem `isto`).
    em_estatico: bool,
    /// Classe de cada declaração de classe deste programa (pelo id da declaração).
    ids_classe: HashMap<Id, u32>,
    /// Parâmetros de tipo visíveis (o de dentro por último).
    genericos_visiveis: Vec<(String, Tipo)>,
    /// Parâmetros de tipo já criados para cada classe ou função genérica.
    genericos_de: HashMap<Id, Vec<(String, Tipo)>>,
    /// Módulos do usuário importados por este módulo (para as extensões).
    modulos_importados: HashSet<String>,
    /// Tipo de `isto` nos métodos de uma extensão.
    alvo_extensao: Option<Tipo>,
    /// Comentários de documentação (`///`) do programa, para a `ajuda`.
    docs: Vec<gandr_sintaxe::ast::Documentacao>,
    /// Argumentos `...lista` já conferidos por uma assinatura (pelo id do valor).
    espalhos_tratados: HashSet<Id>,
    /// Valores que vão para um lugar de outro tipo (ver `coagir`).
    coercoes: Vec<(Id, Tipo, Tipo)>,
    /// Tipo do parâmetro do último operador de classe conferido.
    param_operador: Option<Tipo>,
}

/// Nome curto de um argumento espalhado, para as mensagens.
fn nome_do_valor(e: &Expr) -> String {
    match &e.tipo {
        ExprK::Nome(n) => n.clone(),
        ExprK::Membro { nome, .. } => nome.clone(),
        _ => "lista".into(),
    }
}

/// Verifica um programa inteiro.
pub fn verificar(programa: &Programa, ctx: &mut Contexto) -> Analise {
    let _marcas = MarcasIsoladas::novas();
    let docs = ctx
        .docs_modulos
        .iter()
        .chain(programa.documentacao.iter())
        .cloned()
        .collect();
    let mut v = Verificador {
        ctx,
        a: Analise::default(),
        escopos: vec![HashMap::new()],
        locais: Vec::new(),
        funcoes: Vec::new(),
        paralelos: Vec::new(),
        rotulos: Vec::new(),
        lacos_valor: Vec::new(),
        apelidos_tipo: HashMap::new(),
        assinaturas: HashMap::new(),
        sem_corpo_visto: Vec::new(),
        globais_usadas: HashSet::new(),
        globais_novas: Vec::new(),
        lidos_como_texto: Default::default(),
        fechadas: HashMap::new(),
        citadas: Default::default(),
        sem_definicao: Vec::new(),
        nome_de_funcao: None,
        sem_var: Default::default(),
        nivel: programa.nivel.map(|n| n.0),
        classe_atual: Vec::new(),
        estreitos: Vec::new(),
        estreitos_variante: Vec::new(),
        alvos: Vec::new(),
        espacos_importados: HashSet::new(),
        apelidos_espaco: HashMap::new(),
        nativas_importadas: HashMap::new(),
        modulos_apelido: HashMap::new(),
        em_estatico: false,
        ids_classe: HashMap::new(),
        genericos_visiveis: Vec::new(),
        genericos_de: HashMap::new(),
        modulos_importados: HashSet::new(),
        alvo_extensao: None,
        docs,
        espalhos_tratados: HashSet::new(),
        coercoes: Vec::new(),
        param_operador: None,
    };
    v.a.nivel = v.nivel;
    v.importacoes(&programa.instrucoes);
    v.declarar_classes(&programa.instrucoes);
    v.declarar_apelidos(&programa.instrucoes);
    v.construir_classes(&programa.instrucoes);
    v.declarar_funcoes(&programa.instrucoes);
    v.instrucoes(&programa.instrucoes);
    v.fechar_escopo();
    if !v.ctx.modo_repl {
        v.ctx
            .docs_modulos
            .extend(programa.documentacao.iter().cloned());
    }
    if !v.ctx.modo_repl {
        for g in std::mem::take(&mut v.globais_novas) {
            let info = &v.ctx.globais[g as usize];
            if !v.globais_usadas.contains(&g)
                && !v.citadas.contains(&info.span)
                && !info.nome.starts_with('_')
                && info.assinatura.is_none()
                && !matches!(info.tipo, Tipo::Classe(_))
                && !v.a.exportados.iter().any(|(_, e)| *e == g)
            {
                let d = Diagnostico::aviso(
                    "W0101",
                    format!("a variável `{}` nunca é usada", info.nome),
                )
                .em(info.span, "declarada aqui")
                .sugerindo("se for proposital, comece o nome com _");
                v.a.diagnosticos.push(d);
            }
        }
    }
    // Resolve as variáveis de tipo de todas as tabelas.
    let subst = &v.ctx.subst;
    for t in v.a.tipos.values_mut() {
        *t = resolver_com(subst, t);
    }
    for t in v.a.tipos_decl.values_mut() {
        *t = resolver_com(subst, t);
    }
    for (id, de, para) in std::mem::take(&mut v.coercoes) {
        let (de, para) = (resolver_com(subst, &de), resolver_com(subst, &para));
        v.a.classes_soltas |= matches!(de, Tipo::Classe(_)) && para.eh_aberto();
        if matches!(de, Tipo::Funcao(..)) && para.eh_aberto() {
            v.a.funcoes_soltas.insert(id);
        }
        match Conversao::entre(&de, &para) {
            Some(Conversao::Real) => {
                v.a.para_real.insert(id);
                if de.eh_aberto() && para == Tipo::Real {
                    v.a.encaixes.insert(id, para);
                }
            }
            Some(Conversao::Grande) => {
                v.a.para_grande.insert(id);
            }
            Some(Conversao::Decimal) => {
                v.a.para_decimal.insert(id);
            }
            Some(c) => {
                v.a.conversoes.insert(id, (c, para));
            }
            None if !para.eh_aberto() && (de.tem_aberto() || para.tem_aberto()) && de != para => {
                v.a.encaixes.insert(id, para);
            }
            None => {}
        }
    }
    let modo_repl = v.ctx.modo_repl;
    let sem_dicas = v.ctx.sem_dicas;
    let mut a = v.a;
    a.diagnosticos.extend(redefinicoes::redefinicoes(programa));
    // Dicas pedagógicas: só em programas sem erros, e nunca no REPL.
    let sem_erros = !a
        .diagnosticos
        .iter()
        .any(|d| d.severidade == gandr_diagnosticos::Severidade::Erro);
    if sem_erros && !modo_repl {
        // uso antes da atribuição (erro) só depois de os tipos estarem certos
        let erros = crate::dicas::fluxo::antes_de_atribuir(programa, &a);
        a.diagnosticos.extend(erros);
        let impuras = crate::dicas::pura::efeitos(programa, &a);
        if impuras.is_empty() && !sem_dicas {
            let novas = crate::dicas::procurar(programa, &a);
            a.diagnosticos.extend(novas);
        }
        a.diagnosticos.extend(impuras);
    }
    // `#dicas desligar CÓDIGO` esconde avisos e dicas.
    a.diagnosticos.retain(|d| {
        d.severidade == gandr_diagnosticos::Severidade::Erro
            || crate::dicas::ativa(&programa.dicas, d.codigo)
    });
    // `#dicas erro CÓDIGO` e `#dicas aviso CÓDIGO` mudam a gravidade.
    for d in &mut a.diagnosticos {
        if d.severidade == gandr_diagnosticos::Severidade::Erro {
            continue;
        }
        match programa.dicas.gravidade(d.codigo) {
            Some(true) => d.severidade = gandr_diagnosticos::Severidade::Erro,
            Some(false) => d.severidade = gandr_diagnosticos::Severidade::Aviso,
            None => {}
        }
    }
    a
}

impl<'c> Verificador<'c> {
    // ----- utilidades de tipo -------------------------------------------------

    fn nova_var(&mut self) -> Tipo {
        self.ctx.subst.push(None);
        Tipo::Var(self.ctx.subst.len() as u32 - 1)
    }

    fn res(&self, t: &Tipo) -> Tipo {
        resolver_com(&self.ctx.subst, t)
    }

    fn ligar(&mut self, v: u32, t: Tipo) {
        if let Tipo::Var(w) = t {
            if w == v {
                return;
            }
        }
        self.ctx.subst[v as usize] = Some(t);
    }

    fn unificar(&mut self, a: &Tipo, b: &Tipo) -> bool {
        let a = self.res(a);
        let b = self.res(b);
        match (&a, &b) {
            (Tipo::Var(v), t) | (t, Tipo::Var(v)) => {
                // `v.adicionar(v)`: o tipo de `v` teria de conter ele mesmo, sem
                // fim; os elementos ficam `qualquer`, como em `v: qualquer[]`
                let t = if a != b && contem_var(t, *v) {
                    Tipo::Qualquer
                } else {
                    t.clone()
                };
                self.ligar(*v, t);
                true
            }
            (Tipo::Qualquer | Tipo::Erro | Tipo::Nunca, _)
            | (_, Tipo::Qualquer | Tipo::Erro | Tipo::Nunca) => true,
            (Tipo::Vetor(x), Tipo::Vetor(y))
            | (Tipo::Opcional(x), Tipo::Opcional(y))
            | (Tipo::Conjunto(x), Tipo::Conjunto(y))
            | (Tipo::Tarefa(x), Tipo::Tarefa(y)) => self.unificar(x, y),
            (Tipo::Dicionario(k1, v1), Tipo::Dicionario(k2, v2)) => {
                self.unificar(k1, k2) && self.unificar(v1, v2)
            }
            (Tipo::Tupla(x), Tipo::Tupla(y)) => {
                x.len() == y.len() && x.iter().zip(y.iter()).all(|(a, b)| self.unificar(a, b))
            }
            (Tipo::Funcao(p1, r1), Tipo::Funcao(p2, r2)) => {
                p1.len() == p2.len()
                    && p1.iter().zip(p2.iter()).all(|(a, b)| self.unificar(a, b))
                    && self.unificar(r1, r2)
            }
            (Tipo::Objeto(x), Tipo::Objeto(y)) if x.id == y.id => {
                x.args.len() == y.args.len()
                    && x.args
                        .iter()
                        .zip(y.args.iter())
                        .all(|(a, b)| self.unificar(a, b))
            }
            _ => a == b,
        }
    }

    /// Pode um valor do tipo `de` ser guardado onde se espera `para`?
    fn atribuivel(&mut self, de: &Tipo, para: &Tipo) -> bool {
        let de = self.res(de);
        let para = self.res(para);
        match (&de, &para) {
            (Tipo::Qualquer | Tipo::Erro | Tipo::Nunca, _) | (_, Tipo::Qualquer | Tipo::Erro) => {
                true
            }
            (Tipo::Nulo, Tipo::Var(v)) => {
                let n = self.nova_var();
                self.ligar(*v, Tipo::opcional(n));
                true
            }
            (Tipo::Var(_), _) | (_, Tipo::Var(_)) => self.unificar(&de, &para),
            (Tipo::Inteiro, Tipo::Real | Tipo::Grande | Tipo::Decimal) => true,
            (Tipo::Nulo, Tipo::Opcional(_)) => true,
            (Tipo::Opcional(a), Tipo::Opcional(b)) => self.atribuivel(a, b),
            (_, Tipo::Opcional(b)) => self.atribuivel(&de, b),
            (Tipo::Vetor(a), Tipo::Vetor(b)) => self.unificar(a, b),
            (Tipo::Dicionario(..), Tipo::Dicionario(..)) => self.unificar(&de, &para),
            (Tipo::Tupla(a), Tipo::Tupla(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| self.atribuivel(x, y))
            }
            (Tipo::Funcao(p1, r1), Tipo::Funcao(p2, r2)) => {
                p1.len() == p2.len()
                    && p1.iter().zip(p2.iter()).all(|(a, b)| self.atribuivel(b, a))
                    && (**r2 == Tipo::Vazio || self.atribuivel(r1, r2))
            }
            (Tipo::Objeto(a), Tipo::Objeto(b)) => self.objeto_atribuivel(a, b),
            (Tipo::Conjunto(a), Tipo::Conjunto(b)) => self.unificar(a, b),
            (Tipo::Tarefa(a), Tipo::Tarefa(b)) => self.atribuivel(a, b),
            (Tipo::Generico(..), _) | (_, Tipo::Generico(..)) => {
                de == para || self.generico_atribuivel(&de, &para)
            }
            _ => de == para,
        }
    }

    /// Tipo comum a dois valores (elementos de vetor, lados de `? :`, retornos).
    fn unir(&mut self, a: &Tipo, b: &Tipo) -> Option<Tipo> {
        let a = self.res(a);
        let b = self.res(b);
        match (&a, &b) {
            _ if a == b => Some(a),
            (Tipo::Erro, _) | (_, Tipo::Erro) => Some(Tipo::Erro),
            (Tipo::Qualquer, _) | (_, Tipo::Qualquer) => Some(Tipo::Qualquer),
            (Tipo::Inteiro, Tipo::Real) | (Tipo::Real, Tipo::Inteiro) => Some(Tipo::Real),
            (Tipo::Nulo, t) | (t, Tipo::Nulo) => Some(Tipo::opcional(t.clone())),
            (Tipo::Opcional(x), t) | (t, Tipo::Opcional(x)) => {
                let i = self.unir(x, t)?;
                Some(Tipo::opcional(i))
            }
            (Tipo::Objeto(x), Tipo::Objeto(y)) => {
                let c = self.ctx.ancestral_comum(x.id, y.id)?;
                Some(self.ctx.tipo_objeto(c))
            }
            _ => {
                if self.unificar(&a, &b) {
                    Some(self.res(&a))
                } else {
                    None
                }
            }
        }
    }

    /// O tipo de uma função (ou constante) da biblioteca usada como valor, e se
    /// ela é função. Cada uso tem as variáveis dele: `var f = maximo` não prende
    /// o tipo de outro uso de `maximo`.
    fn tipo_de_nativa(&mut self, idx: usize) -> (Tipo, bool) {
        let (mut t, funcao) = match self.ctx.nativa(idx) {
            SigNativa::Constante(t) => (t.clone(), false),
            SigNativa::Funcao(s) => (s.tipo(), true),
        };
        if let (Tipo::Funcao(p, _), "maximo" | "minimo") = (&mut t, NATIVAS[idx].nome) {
            // com um argumento só, ele é o vetor: `linhas.mapear(maximo)`
            p[0] = Tipo::vetor(p[0].clone());
        }
        (self.instanciar(&t, &mut HashMap::new()), funcao)
    }

    fn instanciar(&mut self, t: &Tipo, ligados: &mut HashMap<u32, Tipo>) -> Tipo {
        match t {
            Tipo::Var(v) if *v >= BASE_GENERICO => {
                if let Some(t) = ligados.get(v) {
                    return t.clone();
                }
                let n = self.nova_var();
                ligados.insert(*v, n.clone());
                n
            }
            Tipo::Vetor(t) => Tipo::vetor(self.instanciar(t, ligados)),
            Tipo::Conjunto(t) => Tipo::Conjunto(Box::new(self.instanciar(t, ligados))),
            Tipo::Tarefa(t) => Tipo::Tarefa(Box::new(self.instanciar(t, ligados))),
            Tipo::Opcional(t) => Tipo::opcional(self.instanciar(t, ligados)),
            Tipo::Dicionario(k, v) => Tipo::Dicionario(
                Box::new(self.instanciar(k, ligados)),
                Box::new(self.instanciar(v, ligados)),
            ),
            Tipo::Tupla(v) => Tipo::Tupla(v.iter().map(|t| self.instanciar(t, ligados)).collect()),
            Tipo::Funcao(p, r) => Tipo::Funcao(
                p.iter().map(|t| self.instanciar(t, ligados)).collect(),
                Box::new(self.instanciar(r, ligados)),
            ),
            t => t.clone(),
        }
    }

    fn instanciar_sig(&mut self, s: &Assinatura, ligados: &mut HashMap<u32, Tipo>) -> Assinatura {
        Assinatura {
            params: s
                .params
                .iter()
                .map(|p| ParamSig {
                    nome: p.nome.clone(),
                    tipo: self.instanciar(&p.tipo, ligados),
                    opcional: p.opcional,
                    faixa: p.faixa,
                })
                .collect(),
            retorno: self.instanciar(&s.retorno, ligados),
            variadico: s.variadico,
        }
    }

    /// O valor de `e`, do tipo `de`, vai para um lugar do tipo `para`. Se ele
    /// muda no caminho (inteiro que vira real) só se sabe no fim, com todos os
    /// tipos resolvidos: o segundo `retorna` de uma função pode alargar o tipo
    /// do primeiro.
    fn coagir(&mut self, e: &Expr, de: &Tipo, para: &Tipo) {
        self.coagir_id(e.id, de, para);
    }

    fn coagir_id(&mut self, id: Id, de: &Tipo, para: &Tipo) {
        let pode = match para {
            Tipo::Real
            | Tipo::Grande
            | Tipo::Decimal
            | Tipo::Opcional(_)
            | Tipo::Tupla(_)
            | Tipo::Funcao(..)
            | Tipo::Var(_) => true,
            Tipo::Qualquer => {
                matches!(de, Tipo::Funcao(..) | Tipo::Var(_) | Tipo::Classe(_))
            }
            _ => de.tem_aberto() || para.tem_aberto(),
        };
        if pode {
            self.coercoes.push((id, de.clone(), para.clone()));
        }
    }

    /// O resultado de uma chamada de tipo real que pode vir inteiro: o método
    /// que implementa uma interface pode devolver inteiro onde ela pede real, e
    /// `somar` de um vetor vazio dá 0.
    fn resultado_real(&mut self, e: &Expr, t: &Tipo) {
        self.coagir_id(e.id, &Tipo::Qualquer, t);
    }

    fn erro(&mut self, d: Diagnostico) {
        self.a.diagnosticos.push(d);
    }

    fn exigir_nivel(&mut self, minimo: Nivel, span: Span, recurso: &str) {
        if let Some(n) = self.nivel {
            if n < minimo {
                let d = Diagnostico::erro(
                    "E2050",
                    format!("{recurso} não faz parte de {}", n.disciplina()),
                )
                .em(span, format!("recurso de {}", minimo.disciplina()))
                .explicando(format!(
                    "o arquivo declara `#nivel {}`; {recurso} existe no Gandr e faz parte de {}",
                    n.nome(),
                    minimo.disciplina()
                ));
                self.erro(d);
            }
        }
    }

    // ----- escopos -----------------------------------------------------------

    fn profundidade(&self) -> u32 {
        self.funcoes.len() as u32
    }

    fn no_topo(&self) -> bool {
        self.escopos.len() == 1 && self.funcoes.is_empty()
    }

    fn abrir_escopo(&mut self) {
        self.escopos.push(HashMap::new());
    }

    fn fechar_escopo(&mut self) {
        let escopo = self.escopos.pop().unwrap();
        let mut avisos = Vec::new();
        for s in escopo.values() {
            if let Simb::Local(i) = s {
                let l = &self.locais[*i];
                self.fechadas.insert(l.nome.clone(), l.span);
                if !l.usada
                    && !self.citadas.contains(&l.span)
                    && !l.nome.starts_with('_')
                    && !l.laco
                    && !l.eh_param
                    && l.assinatura.is_none()
                {
                    avisos.push((
                        l.span,
                        Diagnostico::aviso(
                            "W0101",
                            format!("a variável `{}` nunca é usada", l.nome),
                        )
                        .em(l.span, "declarada aqui")
                        .sugerindo("se for proposital, comece o nome com _"),
                    ));
                }
            }
        }
        avisos.sort_by_key(|(s, _)| s.inicio);
        for (_, d) in avisos {
            self.erro(d);
        }
    }

    fn procurar(&self, nome: &str) -> Option<Simb> {
        for e in self.escopos.iter().rev() {
            if let Some(s) = e.get(nome) {
                return Some(*s);
            }
        }
        self.ctx.por_nome.get(nome).map(|g| Simb::Global(*g))
    }

    /// `escreva(soma); var soma = 10;`: o erro do uso passa a dizer que a
    /// variável vem depois.
    fn criada_depois(&mut self, d: &Decl) {
        let prof = self.funcoes.len();
        let Some(i) = self
            .sem_definicao
            .iter()
            .position(|(n, _, p)| *n == d.nome && *p == prof)
        else {
            return;
        };
        let (nome, uso, _) = self.sem_definicao.remove(i);
        if let Some(x) = self
            .a
            .diagnosticos
            .iter_mut()
            .find(|x| x.codigo == "E2101" && x.rotulos.first().is_some_and(|r| r.span == uso))
        {
            x.explicacao = Some("o programa roda de cima para baixo".into());
            x.sugestao = Some(format!("ponha o `var {nome} = ...` antes desta linha"));
            x.rotulos.truncate(1);
            x.rotulos[0].mensagem = "usada antes de existir".into();
            let novo = x.clone().tambem(d.span, "só é criada aqui");
            *x = novo;
        }
        self.citadas.insert(d.span);
    }

    /// Marca como usada a variável que um erro já citou: o aviso "nunca é
    /// usada" ao lado dele só confundiria.
    fn marcar_usada(&mut self, nome: &str) {
        match self.procurar(nome) {
            Some(Simb::Local(i)) => self.locais[i].usada = true,
            Some(Simb::Global(g)) => {
                self.globais_usadas.insert(g);
            }
            None => {}
        }
    }

    fn nomes_visiveis(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .escopos
            .iter()
            .flat_map(|e| e.keys().cloned())
            .collect();
        v.extend(self.ctx.por_nome.keys().cloned());
        v.extend(
            NATIVAS
                .iter()
                .filter(|n| !n.nome.contains('.'))
                .map(|n| n.nome.to_string()),
        );
        v
    }

    #[allow(clippy::too_many_arguments)]
    fn declarar(
        &mut self,
        d: &Decl,
        tipo: Tipo,
        constante: bool,
        laco: bool,
        eh_param: bool,
        assinatura: Option<Rc<Assinatura>>,
    ) {
        self.a.tipos_decl.insert(d.id, tipo.clone());
        if !laco && !eh_param {
            self.criada_depois(d);
        }
        if self.no_topo() && !laco && !eh_param {
            if let Some(&g) = self.ctx.por_nome.get(&d.nome) {
                if !self.ctx.modo_repl && self.globais_novas.contains(&g) {
                    let anterior = self.ctx.globais[g as usize].span;
                    let dd = Diagnostico::erro("E2102", format!("`{}` já foi declarado", d.nome))
                        .em(d.span, "declarado de novo aqui")
                        .tambem(anterior, "primeira declaração")
                        .sugerindo(
                            "para mudar o valor, tire o `var`; para outra variável, use outro nome",
                        );
                    self.erro(dd);
                    self.a.globais_decl.insert(d.id, g);
                    return;
                }
            }
            let g = self.ctx.globais.len() as u32;
            self.ctx.globais.push(InfoGlobal {
                nome: d.nome.clone(),
                tipo,
                constante,
                assinatura,
                span: d.span,
            });
            self.ctx.por_nome.insert(d.nome.clone(), g);
            self.globais_novas.push(g);
            self.a.globais_decl.insert(d.id, g);
            return;
        }
        let escopo_atual = self.escopos.last().unwrap();
        if let Some(Simb::Local(i)) = escopo_atual.get(&d.nome) {
            let anterior = self.locais[*i].span;
            let dd = Diagnostico::erro(
                "E2102",
                format!("`{}` já foi declarado neste bloco", d.nome),
            )
            .em(d.span, "declarado de novo aqui")
            .tambem(anterior, "primeira declaração")
            .sugerindo("para mudar o valor, tire o `var`");
            self.erro(dd);
        } else if !laco && !eh_param {
            // Aviso quando esconde outra variável local da mesma função.
            let prof = self.profundidade();
            let esconde = self.escopos[..self.escopos.len() - 1]
                .iter()
                .rev()
                .find_map(|e| match e.get(&d.nome) {
                    Some(Simb::Local(i)) if self.locais[*i].profundidade == prof => {
                        Some(self.locais[*i].span)
                    }
                    _ => None,
                })
                .or_else(|| self.global_escondida(&d.nome));
            if let Some(s) = esconde {
                let dd = Diagnostico::aviso(
                    "W0102",
                    format!("`{}` esconde outra variável com o mesmo nome", d.nome),
                )
                .em(d.span, "nova variável")
                .tambem(s, "a de fora")
                .sugerindo("use outro nome, ou tire o `var` se queria mudar a de fora");
                self.erro(dd);
            }
        }
        let i = self.locais.len();
        self.locais.push(Local {
            decl: d.id,
            nome: d.nome.clone(),
            tipo,
            constante,
            laco,
            profundidade: self.profundidade(),
            usada: false,
            eh_param,
            span: d.span,
            assinatura,
        });
        self.escopos
            .last_mut()
            .unwrap()
            .insert(d.nome.clone(), Simb::Local(i));
    }

    // ----- tipos escritos ------------------------------------------------------

    fn tipo_de_ast(&mut self, t: &TipoAst) -> Tipo {
        match t {
            TipoAst::Nome {
                nome,
                argumentos,
                span,
            } => {
                let base = sem_acentos(nome);
                if base == "dicionario" {
                    self.exigir_nivel(Nivel::Algoritmos2, *span, "dicionario");
                    if argumentos.len() != 2 {
                        if argumentos.is_empty() {
                            let k = self.nova_var();
                            let v = self.nova_var();
                            return Tipo::Dicionario(Box::new(k), Box::new(v));
                        }
                        self.erro(
                            Diagnostico::erro(
                                "E2013",
                                "dicionário recebe dois tipos: chave e valor",
                            )
                            .em(*span, "aqui")
                            .sugerindo("por exemplo dicionário<texto, inteiro>"),
                        );
                        return Tipo::Erro;
                    }
                    let k = self.tipo_de_ast(&argumentos[0]);
                    let v = self.tipo_de_ast(&argumentos[1]);
                    return Tipo::Dicionario(Box::new(k), Box::new(v));
                }
                if base == "vetor" && argumentos.len() == 1 {
                    let t = self.tipo_de_ast(&argumentos[0]);
                    return self.tipo_vetor(t, *span);
                }
                if base == "conjunto" {
                    self.exigir_nivel(Nivel::Algoritmos2, *span, "conjunto");
                    let t = match argumentos.first() {
                        Some(a) => self.tipo_de_ast(a),
                        None => self.nova_var(),
                    };
                    return Tipo::Conjunto(Box::new(t));
                }
                if argumentos.is_empty() {
                    if let Some(t) = self.generico_visivel(nome) {
                        return t;
                    }
                    if let Some(t) = self.apelido(nome) {
                        return t;
                    }
                }
                if let Some(c) = self.classe_por_nome(nome) {
                    self.conferir_aninhada(c, *span);
                    return self.tipo_classe_args(c, argumentos, *span);
                }
                if nome.as_str() == "Tarefa" {
                    self.exigir_nivel(Nivel::Completo, *span, "tarefa");
                    let t = match argumentos.first() {
                        Some(a) => self.tipo_de_ast(a),
                        None => self.nova_var(),
                    };
                    return Tipo::Tarefa(Box::new(t));
                }
                // objetos da biblioteca (`Arquivo`, `Data`, `Tabela`...); uma
                // classe do programa com o mesmo nome vem antes, acima.
                if argumentos.is_empty() {
                    if let Some(r) = Receptor::por_nome_tipo(nome) {
                        return Tipo::Nativo(r);
                    }
                }
                if !argumentos.is_empty() {
                    self.erro(
                        Diagnostico::erro("E2013", format!("`{nome}` não recebe tipos entre < >"))
                            .em(*span, "aqui"),
                    );
                }
                match tipo_primitivo(nome) {
                    Some(Tipo::Qualquer) => {
                        self.exigir_nivel(Nivel::Completo, *span, "o tipo `qualquer`");
                        Tipo::Qualquer
                    }
                    Some(t) => t,
                    None => {
                        let candidatos = [
                            "inteiro",
                            "real",
                            "logico",
                            "caractere",
                            "texto",
                            "vazio",
                            "qualquer",
                            "intervalo",
                            "dicionario",
                            "inteiroGrande",
                            "decimal",
                            "int",
                            "long",
                            "short",
                            "byte",
                            "sbyte",
                            "ushort",
                            "uint",
                            "float",
                            "double",
                        ];
                        let mut d =
                            Diagnostico::erro("E2013", format!("tipo desconhecido `{nome}`"))
                                .em(*span, "tipo desconhecido");
                        let de_fora = match sem_acentos(nome).to_lowercase().as_str() {
                            "string" | "str" | "cadeia" | "literal" => Some("texto"),
                            "char" | "caracter" | "character" => Some("caractere"),
                            "bool" | "boolean" | "booleano" => Some("logico"),
                            "integer" | "numero" => Some("inteiro"),
                            "numerico" | "number" => Some("real"),
                            _ => None,
                        };
                        let nativos = Receptor::TODOS[9..].iter().map(|r| r.nome_tipo());
                        if let Some(t) = de_fora {
                            d = d.sugerindo(format!("em Gandr o tipo é `{t}`"));
                        } else if let Some(s) =
                            mais_parecido(nome, candidatos.into_iter().chain(nativos))
                        {
                            d = d.sugerindo(format!("você quis dizer `{s}`?"));
                        } else if matches!(
                            base.as_str(),
                            "integer" | "string" | "bool" | "boolean" | "char" | "ulong"
                        ) {
                            d = d.explicando("os tipos do Gandr têm nomes em português: inteiro, real, texto, lógico, caractere; dos nomes do C#, só os numéricos com tamanho existem como apelidos (int, long, short, byte, sbyte, ushort, uint, float e double)");
                        }
                        self.erro(d);
                        Tipo::Erro
                    }
                }
            }
            TipoAst::Vetor(t, span) => {
                let t = self.tipo_de_ast(t);
                self.tipo_vetor(t, *span)
            }
            TipoAst::Opcional(t, _) => {
                let t = self.tipo_de_ast(t);
                Tipo::opcional(t)
            }
            TipoAst::Tupla(v, span) => {
                self.exigir_nivel(Nivel::Algoritmos2, *span, "tupla");
                Tipo::Tupla(v.iter().map(|t| self.tipo_de_ast(t)).collect())
            }
            TipoAst::Funcao(p, r, span) => {
                self.exigir_nivel(Nivel::Algoritmos2, *span, "função como valor");
                let p = p.iter().map(|t| self.tipo_de_ast(t)).collect();
                let r = self.tipo_de_ast(r);
                Tipo::Funcao(p, Box::new(r))
            }
        }
    }

    fn tipo_vetor(&mut self, t: Tipo, span: Span) -> Tipo {
        if matches!(t, Tipo::Vetor(_)) {
            self.exigir_nivel(Nivel::Algoritmos2, span, "matriz (vetor de vetores)");
        }
        Tipo::vetor(t)
    }

    // ----- instruções ------------------------------------------------------------

    /// Declara antes as funções de um bloco, para que possam ser chamadas antes
    /// da linha em que aparecem (e uma chamar a outra).
    fn declarar_funcoes(&mut self, instrs: &[Instr]) {
        for i in instrs {
            let f = match &i.tipo {
                InstrK::Funcao(f) => f,
                InstrK::Externo(e) => {
                    self.declarar_externo(e);
                    continue;
                }
                InstrK::Exportar(d) => match &d.tipo {
                    InstrK::Funcao(f) => f,
                    _ => continue,
                },
                _ => continue,
            };
            let n = self.abrir_genericos(f.id, &f.genericos, true);
            let sig = Rc::new(self.assinatura_de(f, None));
            self.fechar_genericos(n);
            self.assinaturas.insert(f.id, sig.clone());
            if matches!(sig.retorno, Tipo::Var(_)) {
                self.sem_corpo_visto.push((f.id, sig.retorno.clone()));
            }
            let decl = f.nome.as_ref().unwrap();
            self.declarar(decl, sig.tipo(), true, false, false, Some(sig));
            self.decoradores_funcao(f);
        }
    }

    fn instrucoes(&mut self, instrs: &[Instr]) {
        let mut inalcancavel = false;
        let mut avisou = false;
        for i in instrs {
            if inalcancavel && !avisou && !matches!(i.tipo, InstrK::Funcao(_) | InstrK::Invalida) {
                let d = Diagnostico::aviso("W0104", "código inalcançável")
                    .em(i.span, "esta instrução nunca executa")
                    .explicando(
                        "ela vem depois de um `retorna`, `sustar` ou `continua` no mesmo bloco",
                    );
                self.erro(d);
                avisou = true;
            }
            self.instrucao(i);
            if matches!(
                i.tipo,
                InstrK::Retorna(_)
                    | InstrK::Sustar(_)
                    | InstrK::SustarValor { .. }
                    | InstrK::Continua(_)
            ) {
                inalcancavel = true;
            }
        }
    }

    fn bloco(&mut self, b: &Bloco) {
        self.abrir_escopo();
        self.declarar_funcoes(&b.instrucoes);
        self.instrucoes(&b.instrucoes);
        self.fechar_escopo();
    }

    pub(crate) fn condicao(&mut self, e: &Expr, onde: &str) {
        let t = self.valor(e, Some(&Tipo::Logico));
        let t = self.res(&t);
        if t != Tipo::Logico && !t.eh_aberto() {
            let mut d = Diagnostico::erro(
                "E2010",
                format!("a condição do `{onde}` precisa ser lógica, mas é {t}"),
            )
            .em(e.span, format!("isto é {t}"));
            d = match t {
                Tipo::Vetor(_) | Tipo::Texto | Tipo::Dicionario(..) => {
                    d.sugerindo("para testar se tem elementos use `nao x.vazio()`")
                }
                Tipo::Inteiro | Tipo::Real => {
                    d.sugerindo("compare explicitamente, por exemplo `x != 0`")
                }
                Tipo::Opcional(_) => d.sugerindo("compare com nulo: `x != nulo`"),
                _ => match &e.tipo {
                    // `x => 3`: o Gandr leu uma função anônima
                    ExprK::Lambda(f) => {
                        if let [p] = f.params.as_slice() {
                            self.marcar_usada(&p.decl.nome);
                        }
                        d.mensagem = "`=>` não compara".into();
                        d.rotulos[0].mensagem = "`=>` cria uma função anônima".into();
                        self.erro(d.sugerindo("maior ou igual é `>=`, com o `=` depois"));
                        return;
                    }
                    _ => d,
                },
            };
            d = d.explicando("no Gandr, só verdadeiro e falso servem de condição; números, textos e vetores não são convertidos para lógico automaticamente");
            self.erro(d);
        }
    }

    fn instrucao(&mut self, i: &Instr) {
        match &i.tipo {
            InstrK::Var {
                alvo,
                anotacao,
                valor,
                constante,
            } => self.decl_var(alvo, anotacao.as_ref(), valor.as_ref(), *constante, i.span),
            InstrK::Funcao(f) => {
                let sig = self
                    .assinaturas
                    .get(&f.id)
                    .cloned()
                    .unwrap_or_else(|| Rc::new(self.assinatura_de(f, None)));
                let n = self.abrir_genericos(f.id, &f.genericos, true);
                self.corpo_funcao(f, &sig);
                self.fechar_genericos(n);
            }
            InstrK::Expr(e) => self.instrucao_expr(e),
            InstrK::ApelidoTipo { .. } => self.instr_apelido(i.span),
            InstrK::Externo(e) => self.instr_externo(e, i.span),
            InstrK::Atribuicao {
                alvo,
                op,
                valor,
                span_op,
            } => self.atribuicao(alvo, *op, valor, *span_op),
            InstrK::Incremento { alvo, .. } => {
                let t = self.alvo_atribuicao(alvo);
                let t = self.res(&t);
                if let Some(f) = self.faixa_de_expr(alvo) {
                    if f.largura.confere() {
                        self.a.faixas_alvo.insert(alvo.id, f);
                    }
                }
                if !t.eh_numerico() && !t.eh_aberto() && !exatos::eh_exato(&t) {
                    let d = Diagnostico::erro(
                        "E2001",
                        format!("`++` e `--` funcionam com números, mas isto é {t}"),
                    )
                    .em(alvo.span, format!("isto é {t}"));
                    self.erro(d);
                }
            }
            InstrK::Se { cond, entao, senao } => {
                self.condicao(cond, "se");
                let n = self.estreitar(cond, true);
                self.bloco(entao);
                self.estreitos.truncate(self.estreitos.len() - n);
                if let Some(s) = senao {
                    let n = self.estreitar(cond, false);
                    self.instrucao(s);
                    self.estreitos.truncate(self.estreitos.len() - n);
                }
            }
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => {
                self.abrir_escopo();
                self.casar_se_var(padrao, valor, i.span, "se");
                self.bloco(entao);
                self.fechar_escopo();
                if let Some(s) = senao {
                    self.instrucao(s);
                }
            }
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                rotulo,
            } => {
                self.abrir_escopo();
                self.casar_se_var(padrao, valor, i.span, "enquanto");
                self.laco(corpo, rotulo);
                self.fechar_escopo();
            }
            InstrK::Modulo(d) => self.instr_modulo(d),
            InstrK::Enquanto {
                cond,
                corpo,
                rotulo,
            } => {
                self.condicao(cond, "enquanto");
                let n = self.estreitar(cond, true);
                self.laco(corpo, rotulo);
                self.estreitos.truncate(self.estreitos.len() - n);
            }
            InstrK::Fazer {
                corpo,
                cond,
                rotulo,
            } => {
                self.laco(corpo, rotulo);
                self.condicao(cond, "fazer ... enquanto");
            }
            InstrK::Repita {
                corpo,
                cond,
                rotulo,
            } => {
                self.laco(corpo, rotulo);
                self.condicao(cond, "repita ... até");
            }
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                corpo,
                rotulo,
            } => {
                for e in [Some(inicio), Some(fim), passo.as_ref()]
                    .into_iter()
                    .flatten()
                {
                    let t = self.valor(e, Some(&Tipo::Inteiro));
                    let t = self.res(&t);
                    if t != Tipo::Inteiro && !t.eh_aberto() {
                        let d = Diagnostico::erro(
                            "E2001",
                            format!("o `para ... de ... ate` conta com inteiros, mas isto é {t}"),
                        )
                        .em(e.span, format!("isto é {t}"))
                        .sugerindo(
                            "para percorrer reais, use `enquanto`; para converter, use inteiro(x)",
                        );
                        self.erro(d);
                    }
                }
                if passo.is_none() {
                    if let (ExprK::Inteiro(a), ExprK::Inteiro(b)) = (&inicio.tipo, &fim.tipo) {
                        if a > b {
                            let d = Diagnostico::aviso("W0103", "o laço não executa nenhuma vez")
                                .em(
                                    inicio.span.juntar(fim.span),
                                    format!("{a} é maior que {b} e o passo é 1"),
                                )
                                .sugerindo("para contar para baixo, escreva `passo -1`");
                            self.erro(d);
                        }
                    }
                }
                if let Some(p) = passo {
                    if let ExprK::Inteiro(0) = p.tipo {
                        let d = Diagnostico::erro("E3006", "o passo do `para` não pode ser zero")
                            .em(p.span, "com passo zero o laço nunca termina");
                        self.erro(d);
                    }
                }
                self.abrir_escopo();
                self.declarar(var, Tipo::Inteiro, false, true, false, None);
                self.laco(corpo, rotulo);
                self.fechar_escopo();
            }
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                rotulo,
                paralelo,
            } => {
                if *paralelo {
                    self.exigir_nivel(Nivel::Completo, i.span, "paralelo para cada");
                }
                let t = self.valor(iteravel, None);
                let t = self.res(&t);
                let elem = match &t {
                    Tipo::Vetor(e) => (**e).clone(),
                    Tipo::Texto => Tipo::Caractere,
                    Tipo::Intervalo => Tipo::Inteiro,
                    Tipo::Conjunto(e) => (**e).clone(),
                    Tipo::Objeto(r) => self.elemento_iteravel(r, iteravel.span),
                    Tipo::Nativo(Receptor::Tabela) => {
                        Tipo::Dicionario(Box::new(Tipo::Texto), Box::new(Tipo::Qualquer))
                    }
                    Tipo::Nativo(Receptor::Serie) => Tipo::Qualquer,
                    Tipo::Dicionario(k, _) if matches!(alvo, Alvo::Nome(_)) => {
                        self.a.para_chaves.insert(iteravel.id);
                        (**k).clone()
                    }
                    Tipo::Dicionario(k, v) => Tipo::Tupla(vec![(**k).clone(), (**v).clone()]),
                    t if t.eh_aberto() => Tipo::Qualquer,
                    t => {
                        let mut d = Diagnostico::erro(
                            "E2014",
                            format!("não dá para percorrer {t} com `para cada`"),
                        )
                        .em(iteravel.span, format!("isto é {t}"))
                        .explicando(
                            "`para cada` percorre vetores, textos, dicionários e intervalos",
                        );
                        if matches!(t, Tipo::Inteiro) {
                            d = d.sugerindo("para contar de 0 a n-1, use `para i em 0..n`");
                        }
                        self.erro(d);
                        Tipo::Erro
                    }
                };
                if *paralelo {
                    self.abrir_implicita(true);
                    let antes = self.locais.len();
                    self.declarar_alvo(alvo, elem, false, true);
                    self.marcar_itens_paralelos(antes);
                    self.laco(corpo, rotulo);
                    self.fechar_implicita();
                } else {
                    self.abrir_escopo();
                    self.declarar_alvo(alvo, elem, false, true);
                    self.laco(corpo, rotulo);
                    self.fechar_escopo();
                }
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                rotulo,
            } => {
                self.abrir_escopo();
                if let Some(i) = inicio {
                    self.instrucao(i);
                }
                if let Some(c) = cond {
                    self.condicao(c, "para");
                }
                if let Some(p) = passo {
                    self.instrucao(p);
                }
                self.laco(corpo, rotulo);
                self.fechar_escopo();
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                let tv = self.valor(valor, None);
                let eh_enum = matches!(self.res(&tv), Tipo::Objeto(r)
                    if self.ctx.classes[r.id as usize].tipo == TipoClasse::Enumeracao);
                let nome_solto = casos.iter().any(|c| {
                    c.padroes.iter().any(|p| {
                        matches!(
                            p,
                            PadraoCaso::Valor(Expr {
                                tipo: ExprK::Nome(_),
                                ..
                            })
                        )
                    })
                });
                if Self::escolha_completa(casos) || (nome_solto && !eh_enum) {
                    self.escolha_geral(&tv, casos, padrao.as_ref(), i.span);
                    return;
                }
                if let Tipo::Objeto(r) = self.res(&tv) {
                    if self.ctx.classes[r.id as usize].tipo == TipoClasse::Enumeracao {
                        self.escolha_enum(r.id, casos, padrao.as_ref(), i.span);
                        return;
                    }
                }
                for c in casos {
                    for p in &c.padroes {
                        match p {
                            PadraoCaso::Valor(e) => {
                                self.caso_constante(e, &tv);
                            }
                            PadraoCaso::Intervalo { inicio, fim, .. } => {
                                self.caso_constante(inicio, &tv);
                                self.caso_constante(fim, &tv);
                            }
                            PadraoCaso::Completo(_) => {}
                            PadraoCaso::Variante { span, nome, .. } => {
                                let t = self.res(&tv);
                                if !t.eh_aberto() {
                                    let d = Diagnostico::erro(
                                        "E2037",
                                        format!("`caso {nome}(...)` casa variantes de enumeração, mas o valor é {t}"),
                                    )
                                    .em(*span, "padrão de variante");
                                    self.erro(d);
                                }
                            }
                        }
                    }
                    self.bloco(&c.corpo);
                }
                if let Some(p) = padrao {
                    self.bloco(p);
                }
            }
            InstrK::Retorna(valor) => self.retorna(valor.as_ref(), i.span),
            InstrK::Produzir(valor) => self.produzir(valor, i.span),
            InstrK::SustarValor { valor, rotulo } => {
                self.saida_paralela(rotulo.as_ref(), "sustar", i.span);
                self.sustar_com_valor(valor, rotulo.as_ref());
                if let Some(r) = rotulo {
                    if !self
                        .rotulos
                        .iter()
                        .any(|x| x.as_deref() == Some(r.nome.as_str()))
                    {
                        let d = Diagnostico::erro(
                            "E2101",
                            format!("não existe laço com o rótulo `{}`", r.nome),
                        )
                        .em(r.span, "rótulo desconhecido");
                        self.erro(d);
                    }
                }
            }
            InstrK::Sustar(r) | InstrK::Continua(r) => {
                let palavra = if matches!(i.tipo, InstrK::Sustar(_)) {
                    "sustar"
                } else {
                    "continua"
                };
                self.saida_paralela(r.as_ref(), palavra, i.span);
                if matches!(i.tipo, InstrK::Sustar(_)) {
                    self.sustar_sem_valor(r.as_ref());
                }
                if let Some(r) = r {
                    if !self
                        .rotulos
                        .iter()
                        .any(|x| x.as_deref() == Some(r.nome.as_str()))
                    {
                        let d = Diagnostico::erro(
                            "E2101",
                            format!("não existe laço com o rótulo `{}`", r.nome),
                        )
                        .em(r.span, "rótulo desconhecido");
                        self.erro(d);
                    }
                }
            }
            InstrK::Assercao { cond, mensagem } => {
                self.condicao(cond, "assercao");
                if let Some(m) = mensagem {
                    self.valor(m, Some(&Tipo::Texto));
                }
            }
            InstrK::Bloco(b) => {
                if b.span == Span::new(0, 0) {
                    // declaração múltipla (`var a, b = 1, 2`): mesmo escopo
                    self.instrucoes(&b.instrucoes);
                } else {
                    self.bloco(b);
                }
            }
            InstrK::Classe(c) => self.instr_classe(c),
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => self.instr_tente(corpo, pegues, senao.as_ref(), finalmente.as_ref(), i.span),
            InstrK::Falhar(e) => self.instr_falhar(e, i.span),
            InstrK::Tendo { valor, decl, corpo } => self.instr_tendo(valor, decl, corpo, i.span),
            InstrK::Importar(_) => {}
            InstrK::Exportar(dentro) => self.instr_exportar(dentro, i.span),
            InstrK::Invalida => {}
        }
    }

    fn laco(&mut self, corpo: &Bloco, rotulo: &Option<Rotulo>) {
        self.rotulos.push(rotulo.as_ref().map(|r| r.nome.clone()));
        self.bloco(corpo);
        self.rotulos.pop();
    }

    fn caso_constante(&mut self, e: &Expr, tv: &Tipo) {
        let constante = match &e.tipo {
            ExprK::Unaria(OpUn::Neg, x) => matches!(x.tipo, ExprK::Inteiro(_) | ExprK::Real(_)),
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Texto(_)
            | ExprK::Caractere(_)
            | ExprK::Logico(_) => true,
            _ => false,
        };
        let t = self.valor(e, None);
        if !constante {
            let d = Diagnostico::erro("E2024", "o valor do `caso` precisa ser constante")
                .em(e.span, "isto não é um valor fixo");
            self.erro(d);
            return;
        }
        let tr = self.res(&t);
        let tvr = self.res(tv);
        let compativel = tvr.eh_aberto() || tr == tvr || (tr.eh_numerico() && tvr.eh_numerico());
        if !compativel {
            let d = Diagnostico::erro(
                "E2005",
                format!("o `escolha` compara {tvr}, mas este caso é {tr}"),
            )
            .em(e.span, format!("isto é {tr}"));
            self.erro(d);
        }
    }

    fn declarar_alvo(&mut self, alvo: &Alvo, tipo: Tipo, constante: bool, laco: bool) {
        match alvo {
            Alvo::Nome(d) => self.declarar(d, tipo, constante, laco, false, None),
            Alvo::Tupla(itens, span) => {
                self.exigir_nivel(Nivel::Algoritmos2, *span, "desestruturar tupla");
                let t = self.res(&tipo);
                match t {
                    Tipo::Tupla(ts) if ts.len() == itens.len() => {
                        for (a, t) in itens.iter().zip(ts) {
                            self.declarar_alvo(a, t, constante, laco);
                        }
                    }
                    t if t.eh_aberto() => {
                        for a in itens {
                            self.declarar_alvo(a, Tipo::Qualquer, constante, laco);
                        }
                    }
                    t => {
                        let d = Diagnostico::erro(
                            "E2003",
                            format!("não dá para separar {t} em {} nomes", itens.len()),
                        )
                        .em(*span, format!("{} nomes", itens.len()))
                        .explicando(
                            "só tuplas com o mesmo número de elementos podem ser separadas assim",
                        );
                        self.erro(d);
                        for a in itens {
                            self.declarar_alvo(a, Tipo::Erro, constante, laco);
                        }
                    }
                }
            }
            Alvo::Vetor { itens, resto, span } => {
                self.desestruturar_vetor(itens, resto.as_ref(), *span, tipo, constante, laco)
            }
            Alvo::Registro(campos, span) => {
                self.desestruturar_registro(campos, *span, tipo, constante, laco)
            }
        }
    }

    fn decl_var(
        &mut self,
        alvo: &Alvo,
        anotacao: Option<&TipoAst>,
        valor: Option<&Expr>,
        constante: bool,
        span: Span,
    ) {
        if let Alvo::Nome(d) = alvo {
            if valor.is_some_and(eh_leitura) {
                self.lidos_como_texto.insert(d.nome.clone());
            } else {
                self.lidos_como_texto.remove(&d.nome);
            }
        }
        let mut t_anot = anotacao.map(|t| self.tipo_de_ast(t));
        let faixa = anotacao.and_then(faixas::faixa_de_ast);
        if let (Some(Tipo::Nunca), Some(a)) = (&t_anot, anotacao) {
            self.erro_nunca_fora_do_retorno(a.span());
            t_anot = Some(Tipo::Erro);
        }
        let t_val = valor.map(|v| self.valor(v, t_anot.as_ref()));
        let tipo = match (t_anot, t_val) {
            (Some(a), Some(v)) => {
                let e = valor.unwrap();
                if !self.atribuivel(&v, &a) {
                    let (vr, ar) = (self.res(&v), self.res(&a));
                    let mut d = Diagnostico::erro("E2003", "tipo incompatível na atribuição")
                        .em(e.span, format!("este valor é {vr}"))
                        .tambem(anotacao.unwrap().span(), format!("a variável é {ar}"));
                    d = self.sugestao_conversao(d, &vr, &ar);
                    d = sugestao_leitura(d, e, &ar);
                    self.erro(d);
                } else {
                    self.coagir(e, &v, &a);
                    if let Some(f) = faixa {
                        self.conferir_faixa(e, f);
                    }
                }
                a
            }
            (Some(a), None) => a,
            (None, Some(v)) => match self.res(&v) {
                Tipo::Nulo => {
                    let n = self.nova_var();
                    Tipo::opcional(n)
                }
                _ => v,
            },
            (None, None) => {
                let d = Diagnostico::erro(
                    "E2021",
                    "a variável precisa de um tipo ou de um valor inicial",
                )
                .em(alvo.span(), "sem tipo e sem valor")
                .sugerindo(format!(
                    "escreva `var {}: inteiro` ou `var {} = 0`",
                    nome_alvo(alvo),
                    nome_alvo(alvo)
                ));
                self.erro(d);
                let _ = span;
                Tipo::Erro
            }
        };
        self.declarar_alvo(alvo, tipo, constante, false);
        if let Alvo::Nome(d) = alvo {
            self.registrar_faixa(d, faixa);
        }
    }

    fn sugestao_conversao(&self, d: Diagnostico, de: &Tipo, para: &Tipo) -> Diagnostico {
        match (de, para) {
            (Tipo::Real, Tipo::Inteiro) => d
                .explicando("real não é convertido para inteiro automaticamente, porque perderia a parte fracionária")
                .sugerindo("para descartar a fração use inteiro(valor); para arredondar use inteiro(arredondar(valor))"),
            (Tipo::Texto, Tipo::Inteiro) => d.sugerindo("para converter texto em número use inteiro(valor)"),
            (Tipo::Texto, Tipo::Real) => d.sugerindo("para converter texto em número use real(valor)"),
            (Tipo::Real | Tipo::Texto, Tipo::Decimal) => d
                .explicando("real e texto não são convertidos para decimal automaticamente; escreva a conversão no código")
                .sugerindo("converta com decimal(valor), por exemplo decimal(\"19.90\")"),
            (Tipo::Real | Tipo::Texto | Tipo::Decimal, Tipo::Grande) => d.sugerindo("converta com inteiroGrande(valor)"),
            (Tipo::Grande, Tipo::Inteiro) => d
                .explicando("inteiroGrande não é convertido para inteiro automaticamente, porque o valor pode não caber em 64 bits")
                .sugerindo("converta com inteiro(valor), que para com E3001 se não couber"),
            (Tipo::Decimal, Tipo::Inteiro) => d
                .explicando("decimal não é convertido para inteiro automaticamente, porque perderia as casas depois da vírgula")
                .sugerindo("converta com inteiro(valor), que descarta as casas"),
            (Tipo::Grande | Tipo::Decimal, Tipo::Real) => d.sugerindo("converta com real(valor), que dá o real mais próximo"),
            (Tipo::Texto, Tipo::Caractere) => d.sugerindo("um caractere fica entre aspas simples: 'a'"),
            (Tipo::Inteiro | Tipo::Real | Tipo::Logico | Tipo::Caractere, Tipo::Texto) => d.sugerindo("para converter em texto use texto(valor)"),
            (Tipo::Vetor(a), Tipo::Vetor(b)) if **a == Tipo::Inteiro && **b == Tipo::Real => d.explicando(
                "vetores não trocam de tipo: se um inteiro[] pudesse ser usado como real[], alguém poderia guardar 2.5 num vetor que deveria ter só inteiros",
            ),
            (Tipo::Opcional(_), _) => d.explicando("o valor pode ser nulo").sugerindo("use `valor ?? padrao` ou desembrulhe com `valor!`"),
            _ => d,
        }
    }

    fn alvo_atribuicao(&mut self, alvo: &Expr) -> Tipo {
        self.conferir_gravacao_paralela(alvo);
        match &alvo.tipo {
            ExprK::Tupla(alvos) => {
                let t = Tipo::Tupla(alvos.iter().map(|a| self.alvo_atribuicao(a)).collect());
                self.a.tipos.insert(alvo.id, t.clone());
                t
            }
            ExprK::Nome(nome) => match self.procurar(nome) {
                Some(Simb::Local(i)) => {
                    let (constante, laco, decl, prof, tipo, span) = {
                        let l = &self.locais[i];
                        (
                            l.constante,
                            l.laco,
                            l.decl,
                            l.profundidade,
                            l.tipo.clone(),
                            l.span,
                        )
                    };
                    if prof < self.profundidade() {
                        self.a.capturadas.insert(decl);
                    }
                    self.a.refs.insert(alvo.id, Ref::Local(decl));
                    if constante || laco {
                        let mut d = Diagnostico::erro(
                            "E2020",
                            format!("`{nome}` não pode receber outro valor"),
                        )
                        .em(alvo.span, "atribuição aqui")
                        .tambem(
                            span,
                            if laco {
                                "variável controlada pelo laço"
                            } else {
                                "declarado como constante"
                            },
                        );
                        if laco {
                            d = d.sugerindo("quem muda a variável do `para` é o próprio laço; use `passo` ou um `enquanto`");
                        }
                        self.erro(d);
                    }
                    self.a.tipos.insert(alvo.id, tipo.clone());
                    tipo
                }
                Some(Simb::Global(g)) => {
                    let info = self.ctx.globais[g as usize].clone();
                    self.a.refs.insert(alvo.id, Ref::Global(g));
                    if info.constante {
                        let o_que = if info.assinatura.is_some() {
                            "é uma função"
                        } else {
                            "declarado como constante"
                        };
                        let d = Diagnostico::erro(
                            "E2020",
                            format!("`{nome}` não pode receber outro valor"),
                        )
                        .em(alvo.span, "atribuição aqui")
                        .tambem(info.span, o_que);
                        self.erro(d);
                    }
                    self.a.tipos.insert(alvo.id, info.tipo.clone());
                    info.tipo
                }
                None => {
                    self.nome_nao_definido(nome, alvo.span, true);
                    Tipo::Erro
                }
            },
            ExprK::Indice(obj, idx) => {
                let to = self.valor(obj, None);
                let to = self.res(&to);
                let t = match &to {
                    Tipo::Texto => {
                        let d = Diagnostico::erro(
                            "E2012",
                            "textos não podem ser alterados por posição",
                        )
                        .em(alvo.span, "texto é imutável")
                        .sugerindo("monte um texto novo, por exemplo com fatiar() e +");
                        self.erro(d);
                        Tipo::Erro
                    }
                    Tipo::Objeto(r) => self.indice_objeto_atribuir(r, idx, obj.span),
                    Tipo::Nativo(Receptor::Tabela) => {
                        // tabela["coluna"] = valores cria ou troca a coluna.
                        let ti = self.valor(idx, Some(&Tipo::Texto));
                        let ti = self.res(&ti);
                        if !ti.eh_aberto() && ti != Tipo::Texto {
                            let d = Diagnostico::erro(
                                "E2012",
                                "numa tabela, só se atribui uma coluna inteira pelo nome",
                            )
                            .em(idx.span, format!("isto é {ti}"))
                            .sugerindo("escreva `tabela[\"coluna\"] = [valores]`");
                            self.erro(d);
                        }
                        Tipo::Qualquer
                    }
                    _ => self.tipo_indice(&to, idx, obj.span),
                };
                self.a.tipos.insert(alvo.id, t.clone());
                t
            }
            ExprK::Membro {
                objeto,
                nome,
                span_nome,
            } => {
                let t = self.alvo_membro(objeto, nome, *span_nome);
                self.a.tipos.insert(alvo.id, t.clone());
                self.notar_faixa_membro(alvo, objeto, nome);
                t
            }
            _ => Tipo::Erro,
        }
    }

    fn atribuicao(&mut self, alvo: &Expr, op: Option<OpBin>, valor: &Expr, span_op: Span) {
        if op == Some(OpBin::Coalescencia) {
            return self.atribuicao_coalescencia(alvo, valor, span_op);
        }
        let ta = self.alvo_atribuicao(alvo);
        let tv = self.valor(valor, Some(&ta));
        let resultado = match op {
            None => tv.clone(),
            Some(op) => {
                if let ExprK::Nome(n) = &alvo.tipo {
                    self.marcar_uso(n);
                }
                let t = self.tipo_binario(op, &ta, &tv, alvo.span, valor.span, span_op);
                if let Some(p) = self.param_operador.take() {
                    self.coagir(valor, &tv, &p);
                }
                t
            }
        };
        if !self.atribuivel(&resultado, &ta) {
            let (rr, ar) = (self.res(&resultado), self.res(&ta));
            let msg = if op.is_some() {
                format!("o resultado é {rr}, mas a variável é {ar}")
            } else {
                "tipo incompatível na atribuição".to_string()
            };
            let mut d = Diagnostico::erro("E2003", msg)
                .em(valor.span, format!("este valor é {}", self.res(&tv)))
                .tambem(alvo.span, format!("isto é {ar}"));
            d = self.sugestao_conversao(d, &rr, &ar);
            d = sugestao_leitura(d, valor, &ar);
            self.erro(d);
        } else if op.is_none() {
            self.coagir(valor, &tv, &ta);
            if let Some(f) = self.faixa_de_expr(alvo) {
                self.conferir_faixa(valor, f);
            }
        } else if let Some(f) = self.faixa_de_expr(alvo) {
            if f.largura.confere() {
                self.a.faixas_alvo.insert(alvo.id, f);
            }
        }
        if let ExprK::Tupla(alvos) = &alvo.tipo {
            for a in alvos {
                if let Some(f) = self.faixa_de_expr(a) {
                    if f.largura.confere() {
                        self.a.faixas_alvo.insert(a.id, f);
                    }
                }
            }
        }
    }

    /// `x ??= v`: guarda `v` em `x` só se `x` for nulo. `x` precisa ser opcional.
    fn atribuicao_coalescencia(&mut self, alvo: &Expr, valor: &Expr, span_op: Span) {
        let ta = self.alvo_atribuicao(alvo);
        if let ExprK::Nome(n) = &alvo.tipo {
            self.marcar_uso(n);
        }
        let ta = self.res(&ta);
        let dentro = match &ta {
            Tipo::Opcional(t) => (**t).clone(),
            t if t.eh_aberto() => t.clone(),
            t => {
                let d = Diagnostico::erro(
                    "E2068",
                    format!("`??=` precisa de um valor opcional, mas isto é {t}"),
                )
                .em(alvo.span, format!("isto é {t} e nunca é nulo"))
                .tambem(span_op, "só guarda o valor quando o lado esquerdo é nulo")
                .explicando("`x ??= v` é o mesmo que `se x == nulo { x = v }`; um valor que não é opcional nunca é nulo")
                .sugerindo("declare a variável como opcional, por exemplo `var x: inteiro? = nulo`, ou use `=`");
                self.erro(d);
                self.valor(valor, None);
                return;
            }
        };
        let tv = self.valor(valor, Some(&ta));
        if self.atribuivel(&tv, &dentro) {
            self.coagir(valor, &tv, &dentro);
            if let Some(f) = self.faixa_de_expr(alvo) {
                self.conferir_faixa(valor, f);
            }
        } else if !self.atribuivel(&tv, &ta) {
            let rv = self.res(&tv);
            let mut d = Diagnostico::erro("E2003", "tipo incompatível na atribuição")
                .em(valor.span, format!("este valor é {rv}"))
                .tambem(alvo.span, format!("isto é {ta}"));
            d = self.sugestao_conversao(d, &rv, &dentro);
            self.erro(d);
        }
    }

    fn marcar_uso(&mut self, nome: &str) {
        match self.procurar(nome) {
            Some(Simb::Local(i)) => self.locais[i].usada = true,
            Some(Simb::Global(g)) => {
                self.globais_usadas.insert(g);
            }
            None => {}
        }
    }

    /// `Iterável<T>`.
    fn tipo_iteravel(&self, t: Tipo) -> Tipo {
        Tipo::Objeto(crate::tipos::RefClasse {
            id: poo::ITERAVEL,
            nome: "Iteravel".into(),
            args: vec![t],
        })
    }

    /// Tipo de cada item de um gerador, tirado do retorno `Iterável<T>` ou
    /// `Iterador<T>` (E2213 com outro retorno).
    fn item_do_gerador(&mut self, f: &Funcao, sig: &Assinatura, nome: &str) -> Tipo {
        match self.res(&sig.retorno) {
            Tipo::Objeto(r)
                if (r.id == poo::ITERAVEL || r.id == poo::ITERADOR) && r.args.len() == 1 =>
            {
                r.args[0].clone()
            }
            Tipo::Erro | Tipo::Qualquer => Tipo::Qualquer,
            r => {
                let span = f
                    .retorno
                    .as_ref()
                    .map(|t| t.span())
                    .or(f.nome.as_ref().map(|d| d.span))
                    .unwrap_or_default();
                // o `iterador()` que a interface Iteravel pede devolve um Iterador
                let tipo = if nome == "iterador" {
                    "Iterador"
                } else {
                    "Iteravel"
                };
                let d = Diagnostico::erro(
                    "E2213",
                    format!("`{nome}` tem `produzir`, então devolve `{tipo}<T>`, não {r}"),
                )
                .em(span, "tipo de retorno de um gerador")
                .explicando("uma função com `produzir` entrega os itens um de cada vez para quem a percorre com `para cada`")
                .sugerindo(format!("declare o retorno como `{tipo}<inteiro>` (com o tipo dos itens)"));
                self.erro(d);
                Tipo::Erro
            }
        }
    }

    fn produzir(&mut self, valor: &Expr, span: Span) {
        self.exigir_nivel(Nivel::Poo, span, "gerador (`produzir`)");
        let Some(ctx) = self.funcoes.last() else {
            self.valor(valor, None);
            return;
        };
        if ctx.implicita {
            let d = Diagnostico::erro("E2213", "`produzir` não sai de dentro de `paralelo para cada`")
                .em(span, "aqui")
                .explicando("as voltas de um `paralelo para cada` rodam ao mesmo tempo em outros núcleos, numa função à parte")
                .sugerindo("percorra com um `para cada` comum para produzir os itens em ordem");
            self.erro(d);
            self.valor(valor, None);
            return;
        }
        let item = ctx.gerador.clone().unwrap_or(Tipo::Qualquer);
        let nome = ctx.nome.clone();
        let t = self.valor(valor, Some(&item));
        match self.res(&item) {
            Tipo::Var(_) => {
                self.unificar(&item, &t);
            }
            _ if self.atribuivel(&t, &item) => self.coagir(valor, &t, &item),
            r => {
                let tr = self.res(&t);
                let mut d = Diagnostico::erro(
                    "E2004",
                    format!("o gerador `{nome}` produz {r}, mas este valor é {tr}"),
                )
                .em(valor.span, format!("isto é {tr}"));
                d = self.sugestao_conversao(d, &tr, &r);
                self.erro(d);
            }
        }
    }

    fn retorna(&mut self, valor: Option<&Expr>, span: Span) {
        let Some(ctx) = self.funcoes.last() else {
            if let Some(v) = valor {
                self.valor(v, None);
            }
            return;
        };
        if ctx.implicita {
            let d = Diagnostico::erro(
                "E2211",
                "`retorna` não sai de dentro de `paralelo para cada`",
            )
            .em(span, "aqui")
            .explicando("as voltas de um `paralelo para cada` rodam ao mesmo tempo em outros núcleos, então nenhuma delas pode encerrar a função de fora")
            .sugerindo("use `sustar valor` com o laço usado como valor: `var achou = paralelo para cada x em v { se ok(x) { sustar x } } senao { -1 }`");
            self.erro(d);
            if let Some(v) = valor {
                self.valor(v, None);
            }
            return;
        }
        if ctx.gerador.is_some() {
            if let Some(v) = valor {
                let d = Diagnostico::erro(
                    "E2213",
                    format!("`{}` é um gerador: `retorna` encerra sem valor", ctx.nome),
                )
                .em(v.span, "um gerador não devolve valor com `retorna`")
                .explicando("quem usa o gerador recebe os itens de cada `produzir`; `retorna;` só avisa que acabaram")
                .sugerindo("troque por `produzir valor;` e, se quiser parar ali, escreva `retorna;` na linha seguinte");
                self.erro(d);
                self.valor(v, None);
            }
            return;
        }
        let (retorno, declarado, nome) = (ctx.retorno.clone(), ctx.declarado, ctx.nome.clone());
        self.funcoes.last_mut().unwrap().teve_retorno = true;
        if self.res(&retorno) == Tipo::Nunca {
            self.retorna_em_nunca(&nome, span);
            if let Some(v) = valor {
                self.valor(v, None);
            }
            return;
        }
        match valor {
            Some(v) => {
                let tv = self.valor(v, if declarado { Some(&retorno) } else { None });
                if self.res(&tv) != Tipo::Vazio {
                    self.funcoes.last_mut().unwrap().teve_valor = true;
                }
                if !declarado {
                    self.coagir(v, &tv, &retorno);
                }
                let r = self.res(&retorno);
                if r == Tipo::Vazio {
                    let d = Diagnostico::erro(
                        "E2004",
                        format!("a função `{nome}` não devolve valor, mas este `retorna` tem um"),
                    )
                    .em(v.span, "valor devolvido")
                    .sugerindo("declare o tipo de retorno, por exemplo `funcao f(): inteiro`");
                    self.erro(d);
                } else if declarado || !matches!(r, Tipo::Var(_)) {
                    if declarado {
                        if !self.atribuivel(&tv, &retorno) {
                            let tvr = self.res(&tv);
                            let mut d = Diagnostico::erro(
                                "E2004",
                                format!("a função `{nome}` devolve {r}, mas este valor é {tvr}"),
                            )
                            .em(v.span, format!("isto é {tvr}"));
                            d = self.sugestao_conversao(d, &tvr, &r);
                            self.erro(d);
                        } else {
                            self.coagir(v, &tv, &retorno);
                            self.conferir_faixa_retorno(v);
                        }
                    } else if let Some(u) = self.unir(&retorno, &tv) {
                        // o tipo inferido se alarga (inteiro com real vira real)
                        if let Tipo::Var(_) = self.res(&retorno) {
                        } else if self.res(&retorno) != u {
                            let e = self.funcoes.last().unwrap().retorno.clone();
                            if let Tipo::Var(var) = e {
                                self.ctx.subst[var as usize] = Some(u);
                            }
                        }
                    } else {
                        let tvr = self.res(&tv);
                        let d = Diagnostico::erro(
                            "E2004",
                            format!("a função `{nome}` já devolveu {r} e agora devolve {tvr}"),
                        )
                        .em(v.span, format!("isto é {tvr}"))
                        .sugerindo("todos os `retorna` de uma função devolvem o mesmo tipo");
                        self.erro(d);
                    }
                } else {
                    let tvr = self.res(&tv);
                    if tvr == Tipo::Vazio {
                        return;
                    }
                    let tvr = if tvr == Tipo::Nulo {
                        let n = self.nova_var();
                        Tipo::opcional(n)
                    } else {
                        tvr
                    };
                    self.unificar(&retorno, &tvr);
                }
            }
            None => {
                let r = self.res(&retorno);
                match r {
                    Tipo::Vazio => {}
                    Tipo::Var(v) => self.ligar(v, Tipo::Vazio),
                    r => {
                        let d = Diagnostico::erro(
                            "E2004",
                            format!(
                                "a função `{nome}` devolve {r}, mas este `retorna` não tem valor"
                            ),
                        )
                        .em(span, "falta o valor");
                        self.erro(d);
                    }
                }
            }
        }
    }

    // ----- funções ---------------------------------------------------------------

    fn assinatura_de(&mut self, f: &Funcao, esperado: Option<&Tipo>) -> Assinatura {
        let esperado = esperado.map(|t| self.res(t));
        let (esperados, ret_esperado) = match &esperado {
            Some(Tipo::Funcao(p, r)) if p.len() == f.params.len() => {
                (Some(p.clone()), Some((**r).clone()))
            }
            _ => (None, None),
        };
        let mut params = Vec::new();
        let mut variadico = None;
        for (i, p) in f.params.iter().enumerate() {
            if p.variadico {
                params.push(self.param_variadico(p));
                variadico = Some(i);
                continue;
            }
            if i == 0 && p.decl.nome == "isto" && p.tipo.is_none() {
                if let Some(t) = &self.alvo_extensao {
                    params.push(ParamSig {
                        nome: "isto".into(),
                        tipo: t.clone(),
                        opcional: false,
                        faixa: None,
                    });
                    continue;
                }
                if let Some(&c) = self.classe_atual.last() {
                    params.push(ParamSig {
                        nome: "isto".into(),
                        tipo: self.ctx.tipo_objeto(c),
                        opcional: false,
                        faixa: None,
                    });
                    continue;
                }
            }
            let tipo = match &p.tipo {
                Some(t) => {
                    let tt = self.tipo_de_ast(t);
                    if tt == Tipo::Nunca {
                        self.erro_nunca_fora_do_retorno(t.span());
                    }
                    tt
                }
                None => match &esperados {
                    Some(e) => e[i].clone(),
                    None => {
                        if matches!(self.nivel, Some(n) if n >= Nivel::Poo) {
                            let d = Diagnostico::erro(
                                "E2013",
                                format!("o parâmetro `{}` precisa de tipo", p.decl.nome),
                            )
                            .em(p.decl.span, "sem tipo")
                            .explicando(
                                "a partir do nível poo, parâmetros sempre têm o tipo escrito",
                            )
                            .sugerindo(format!(
                                "escreva `{}: inteiro` (ou o tipo certo)",
                                p.decl.nome
                            ));
                            self.erro(d);
                        }
                        Tipo::Qualquer
                    }
                },
            };
            params.push(ParamSig {
                nome: p.decl.nome.clone(),
                tipo,
                opcional: p.padrao.is_some(),
                faixa: p.tipo.as_ref().and_then(faixas::faixa_de_ast),
            });
        }
        let retorno = match &f.retorno {
            Some(t) => self.tipo_de_ast(t),
            None => match ret_esperado {
                Some(r) if !matches!(r, Tipo::Vazio) => r,
                // sem nenhum `retorna valor` no corpo, a função não devolve
                // nada: assim uma chamada recursiva antes do fim do corpo já
                // sabe o tipo (não precisa de E2023)
                _ if crate::dicas::tem_produzir(f) => {
                    let t = self.nova_var();
                    self.tipo_iteravel(t)
                }
                _ if crate::dicas::sem_retorno_com_valor(f) => Tipo::Vazio,
                _ => self.nova_var(),
            },
        };
        Assinatura {
            params,
            retorno,
            variadico,
        }
    }

    /// `...nome: T[]`: na assinatura o parâmetro tem o tipo de cada argumento
    /// (`T`) e é opcional, porque pode não receber nenhum.
    fn param_variadico(&mut self, p: &Param) -> ParamSig {
        let elemento = match &p.tipo {
            None => Tipo::Qualquer,
            Some(t) => match self.tipo_de_ast(t) {
                Tipo::Vetor(e) => *e,
                t if t.eh_aberto() => Tipo::Qualquer,
                t => {
                    let d = Diagnostico::erro(
                        "E2067",
                        format!(
                            "o parâmetro variádico `{}` precisa ser um vetor, mas é {t}",
                            p.decl.nome
                        ),
                    )
                    .em(p.decl.span, format!("declarado como {t}"))
                    .explicando("os argumentos que sobram chegam juntos num vetor")
                    .sugerindo(format!("escreva `...{}: {t}[]`", p.decl.nome));
                    self.erro(d);
                    Tipo::Erro
                }
            },
        };
        ParamSig {
            nome: p.decl.nome.clone(),
            tipo: elemento,
            opcional: true,
            faixa: p
                .tipo
                .as_ref()
                .and_then(faixas::faixa_de_ast)
                .and_then(|f| f.dentro()),
        }
    }

    fn corpo_funcao(&mut self, f: &Funcao, sig: &Rc<Assinatura>) {
        let nome = f
            .nome
            .as_ref()
            .map(|d| d.nome.clone())
            .unwrap_or_else(|| "anônima".into());
        // valores padrão
        for (p, ps) in f.params.iter().zip(&sig.params) {
            if let Some(padrao) = &p.padrao {
                let literal = padrao.eh_literal()
                    || matches!(&padrao.tipo, ExprK::Unaria(OpUn::Neg, x) if matches!(x.tipo, ExprK::Inteiro(_) | ExprK::Real(_)));
                if !literal {
                    let d = Diagnostico::erro("E2019", "o valor padrão precisa ser constante")
                        .em(padrao.span, "isto não é um literal");
                    self.erro(d);
                }
                let t = self.valor(padrao, Some(&ps.tipo));
                if !self.atribuivel(&t, &ps.tipo) {
                    let (tr, pr) = (self.res(&t), self.res(&ps.tipo));
                    let d = Diagnostico::erro(
                        "E2003",
                        format!("o valor padrão é {tr}, mas o parâmetro é {pr}"),
                    )
                    .em(padrao.span, format!("isto é {tr}"));
                    self.erro(d);
                } else {
                    self.coagir(padrao, &t, &ps.tipo);
                    if let Some(f) = p.tipo.as_ref().and_then(faixas::faixa_de_ast) {
                        self.conferir_constantes(padrao, f);
                    }
                }
            }
        }
        let declarado = f.retorno.is_some();
        let faixa_retorno = f.retorno.as_ref().and_then(faixas::faixa_de_ast);
        if let Some(fr) = faixa_retorno {
            self.a.faixas_retorno.insert(f.id, fr);
        }
        let gerador = crate::dicas::tem_produzir(f).then(|| self.item_do_gerador(f, sig, &nome));
        self.funcoes.push(CtxFuncao {
            retorno: sig.retorno.clone(),
            faixa_retorno,
            declarado,
            teve_retorno: false,
            teve_valor: false,
            decl: f.nome.as_ref().map(|d| d.id),
            nome: nome.clone(),
            implicita: false,
            gerador: gerador.clone(),
        });
        let rotulos = std::mem::take(&mut self.rotulos);
        // os laços de dentro desta função começam do zero em `rotulos`
        let paralelos = self.paralelos.clone();
        for p in &mut self.paralelos {
            p.1 = 0;
        }
        let lacos_valor = std::mem::take(&mut self.lacos_valor);
        self.abrir_escopo();
        for (p, ps) in f.params.iter().zip(&sig.params) {
            let t = if p.variadico {
                Tipo::Vetor(Box::new(ps.tipo.clone()))
            } else {
                ps.tipo.clone()
            };
            self.declarar(&p.decl, t, false, false, true, None);
            self.registrar_faixa(&p.decl, p.tipo.as_ref().and_then(faixas::faixa_de_ast));
        }
        self.sem_corpo_visto.retain(|(id, _)| *id != f.id);
        match &f.corpo {
            CorpoFuncao::Bloco(b) => {
                self.declarar_funcoes(&b.instrucoes);
                self.instrucoes(&b.instrucoes);
                let r = self.res(&sig.retorno);
                if gerador.is_some() {
                    // o gerador termina quando o corpo chega ao fim
                } else if let Tipo::Var(v) = r {
                    let com_valor = self.funcoes.last().is_some_and(|c| c.teve_valor);
                    // `retorna outra(x)`: quem diz o tipo é o corpo da outra, que vem depois
                    let espera_outra = self
                        .sem_corpo_visto
                        .iter()
                        .any(|(_, t)| self.res(t) == Tipo::Var(v));
                    if !com_valor {
                        self.ligar(v, Tipo::Vazio);
                    } else if !espera_outra {
                        // `retorna somar(x)` com `x` sem tipo: há um valor, só não se sabe qual
                        self.ligar(v, Tipo::Qualquer);
                    }
                } else if r == Tipo::Nunca {
                    self.conferir_corpo_nunca(&nome, b);
                } else if r != Tipo::Vazio && !r.eh_aberto() && !termina(&b.instrucoes) {
                    let span_fim = Span {
                        inicio: b.span.fim.saturating_sub(1),
                        fim: b.span.fim,
                    };
                    let d = Diagnostico::erro("E2017", format!("a função `{nome}` pode terminar sem devolver {r}"))
                        .em(span_fim, "a função pode chegar aqui sem `retorna`")
                        .explicando("todo caminho de uma função que devolve valor precisa terminar num `retorna`")
                        .sugerindo("acrescente um `retorna` no fim ou um `senao` que também retorne");
                    self.erro(d);
                }
            }
            CorpoFuncao::Expr(e) => {
                let t = self.valor(e, Some(&sig.retorno));
                let r = self.res(&sig.retorno);
                if matches!(r, Tipo::Var(_)) {
                    self.unificar(&sig.retorno, &t);
                } else if !self.atribuivel(&t, &sig.retorno) {
                    let tr = self.res(&t);
                    let d = Diagnostico::erro(
                        "E2004",
                        format!("esta função devolve {r}, mas a expressão é {tr}"),
                    )
                    .em(e.span, format!("isto é {tr}"));
                    self.erro(d);
                } else {
                    self.coagir(e, &t, &sig.retorno);
                    self.conferir_faixa_retorno(e);
                }
            }
        }
        self.fechar_escopo();
        self.rotulos = rotulos;
        self.lacos_valor = lacos_valor;
        self.paralelos = paralelos;
        self.funcoes.pop();
    }

    // ----- expressões --------------------------------------------------------------

    /// Expressão usada como valor: não pode ser `vazio`.
    fn valor(&mut self, e: &Expr, esperado: Option<&Tipo>) -> Tipo {
        let t = self.expr(e, esperado);
        if self.res(&t) == Tipo::Vazio {
            let d = Diagnostico::erro("E2022", "isto não produz valor")
                .em(e.span, "o resultado é vazio")
                .explicando("a função chamada aqui não tem `retorna` com valor, então não há o que guardar ou usar");
            self.erro(d);
            return Tipo::Erro;
        }
        t
    }

    fn expr(&mut self, e: &Expr, esperado: Option<&Tipo>) -> Tipo {
        let t = self.expr_k(e, esperado);
        self.a.tipos.insert(e.id, t.clone());
        t
    }

    fn expr_k(&mut self, e: &Expr, esperado: Option<&Tipo>) -> Tipo {
        match &e.tipo {
            ExprK::Inteiro(_) => Tipo::Inteiro,
            ExprK::Real(_) => Tipo::Real,
            ExprK::Texto(_) => Tipo::Texto,
            ExprK::Caractere(_) => Tipo::Caractere,
            // o mesmo valor de `regex(...)`
            ExprK::Regex { .. } => Tipo::Nativo(Receptor::Regex),
            ExprK::Grande(_) => Tipo::Grande,
            ExprK::Logico(_) => Tipo::Logico,
            ExprK::Nulo => Tipo::Nulo,
            ExprK::ImportarDinamico(arg) => self.importar_dinamico(e, arg),
            ExprK::Interpolacao(partes) => {
                for p in partes {
                    if let ParteInterp::Expr { expr, casas } = p {
                        let t = self.valor(expr, None);
                        let t = self.res(&t);
                        if casas.is_some() && !t.eh_numerico() && !t.eh_aberto() {
                            let d = Diagnostico::erro(
                                "E2001",
                                format!("o formato `:.N` é para números, mas isto é {t}"),
                            )
                            .em(expr.span, format!("isto é {t}"));
                            self.erro(d);
                        }
                    }
                }
                Tipo::Texto
            }
            ExprK::Nome(nome) => self.nome(nome, e),
            ExprK::Vetor(itens) => {
                let elem_esperado = match esperado.map(|t| self.res(t)) {
                    Some(Tipo::Vetor(t)) => Some(*t),
                    // onde se espera `qualquer` (dados.tabela, por exemplo), o
                    // vetor pode misturar tipos: [8.5, "oi"] vira qualquer[]
                    Some(Tipo::Qualquer) => Some(Tipo::Qualquer),
                    _ => None,
                };
                if itens.is_empty() {
                    return Tipo::vetor(elem_esperado.unwrap_or_else(|| self.nova_var()));
                }
                let mut tipo: Option<Tipo> = elem_esperado.clone();
                let mut tipos = Vec::new();
                for it in itens {
                    let t = self.valor(it, elem_esperado.as_ref());
                    if matches!(self.res(&t), Tipo::Vetor(_)) {
                        self.exigir_nivel(Nivel::Algoritmos2, e.span, "matriz (vetor de vetores)");
                    }
                    tipos.push(t.clone());
                    tipo = match tipo {
                        None => Some(t),
                        Some(atual) => match self.unir(&atual, &t) {
                            Some(u) if elem_esperado.is_none() || self.atribuivel(&t, &atual) => {
                                Some(u)
                            }
                            _ => {
                                let (a, b) = (self.res(&atual), self.res(&t));
                                let d = Diagnostico::erro("E2015", "elementos de tipos diferentes no mesmo vetor")
                                    .em(it.span, format!("isto é {b}"))
                                    .tambem(itens[0].span, format!("os anteriores são {a}"))
                                    .explicando("um vetor guarda elementos de um único tipo")
                                    .sugerindo("para guardar valores de tipos diferentes juntos, use uma tupla: (1, \"um\")");
                                self.erro(d);
                                return Tipo::vetor(Tipo::Erro);
                            }
                        },
                    };
                }
                let elem = tipo.unwrap();
                for (it, t) in itens.iter().zip(&tipos) {
                    self.coagir(it, t, &elem);
                }
                Tipo::vetor(elem)
            }
            ExprK::Dicionario(pares) => {
                self.exigir_nivel(Nivel::Algoritmos2, e.span, "dicionario");
                let (ke, ve) = match esperado.map(|t| self.res(t)) {
                    Some(Tipo::Dicionario(k, v)) => (Some(*k), Some(*v)),
                    // onde se espera `qualquer`, os valores podem ter tipos
                    // diferentes (as colunas de dados.tabela, por exemplo)
                    Some(Tipo::Qualquer) => (None, Some(Tipo::Qualquer)),
                    _ => (None, None),
                };
                let k = ke.clone().unwrap_or_else(|| self.nova_var());
                let v = ve.clone().unwrap_or_else(|| self.nova_var());
                for (ck, cv) in pares {
                    let tk = self.valor(ck, Some(&k));
                    let tv = self.valor(cv, Some(&v));
                    if self.res(&tk) == Tipo::Real {
                        let d = Diagnostico::erro("E2018", "reais não podem ser chaves de dicionário")
                            .em(ck.span, "chave real")
                            .explicando("reais são aproximados, então duas chaves que parecem iguais podem ser diferentes")
                            .sugerindo("use inteiro ou texto como chave");
                        self.erro(d);
                    }
                    let okk = if ke.is_some() {
                        self.atribuivel(&tk, &k)
                    } else {
                        self.unificar(&tk, &k)
                    };
                    if !okk {
                        let (a, b) = (self.res(&k), self.res(&tk));
                        let d = Diagnostico::erro(
                            "E2015",
                            "chaves de tipos diferentes no mesmo dicionário",
                        )
                        .em(ck.span, format!("isto é {b}, as outras chaves são {a}"));
                        self.erro(d);
                    }
                    let okv = if ve.is_some() {
                        self.atribuivel(&tv, &v)
                    } else {
                        match self.unir(&v, &tv) {
                            Some(u) => {
                                if let Tipo::Var(var) = v {
                                    if self.ctx.subst[var as usize].is_some() {
                                        self.ctx.subst[var as usize] = Some(u);
                                    }
                                }
                                true
                            }
                            None => false,
                        }
                    };
                    if !okv {
                        let (a, b) = (self.res(&v), self.res(&tv));
                        let d = Diagnostico::erro(
                            "E2015",
                            "valores de tipos diferentes no mesmo dicionário",
                        )
                        .em(cv.span, format!("isto é {b}, os outros valores são {a}"));
                        self.erro(d);
                    } else {
                        self.coagir(cv, &tv, &v);
                    }
                }
                Tipo::Dicionario(Box::new(k), Box::new(v))
            }
            ExprK::Tupla(itens) => {
                self.exigir_nivel(Nivel::Algoritmos2, e.span, "tupla");
                let esperados = match esperado.map(|t| self.res(t)) {
                    Some(Tipo::Tupla(v)) if v.len() == itens.len() => Some(v),
                    _ => None,
                };
                Tipo::Tupla(
                    itens
                        .iter()
                        .enumerate()
                        .map(|(i, it)| {
                            let esp = esperados.as_ref().map(|v| v[i].clone());
                            let t = self.valor(it, esp.as_ref());
                            if let Some(es) = &esp {
                                let (de, para) = (self.res(&t), self.res(es));
                                if Conversao::entre(&de, &para).is_some() {
                                    self.coagir(it, &t, es);
                                    return para;
                                }
                            }
                            t
                        })
                        .collect(),
                )
            }
            ExprK::Unaria(op, x) => {
                let t = self.valor(x, None);
                let tr = self.res(&t);
                match op {
                    OpUn::Neg | OpUn::Pos => {
                        if tr.eh_numerico() || tr.eh_aberto() || exatos::eh_exato(&tr) {
                            tr
                        } else if let (OpUn::Neg, Tipo::Objeto(r)) = (op, &tr) {
                            self.negar_objeto(r, x.span)
                        } else {
                            self.erro_operador(op_un_simbolo(*op), &tr, x.span);
                            Tipo::Erro
                        }
                    }
                    OpUn::Nao => {
                        if tr != Tipo::Logico && !tr.eh_aberto() {
                            let d = Diagnostico::erro(
                                "E2011",
                                format!("`nao` funciona com lógicos, mas isto é {tr}"),
                            )
                            .em(x.span, format!("isto é {tr}"));
                            self.erro(d);
                        }
                        Tipo::Logico
                    }
                    OpUn::BitNao => {
                        if tr != Tipo::Inteiro && !tr.eh_aberto() {
                            self.erro_operador("~", &tr, x.span);
                        }
                        Tipo::Inteiro
                    }
                }
            }
            ExprK::Binaria(op, a, b) => {
                let ta = self.valor(a, None);
                let tb = self.valor(b, None);
                let s = Span {
                    inicio: a.span.fim,
                    fim: b.span.inicio,
                };
                let antes = self.a.diagnosticos.len();
                let t = self.tipo_binario(*op, &ta, &tb, a.span, b.span, s);
                if let Some(p) = self.param_operador.take() {
                    self.coagir(b, &tb, &p);
                }
                self.sugerir_leitura_de_numero(antes, (a, &ta), (b, &tb));
                self.soma_de_lidos(*op, a, b, s);
                t
            }
            ExprK::Comparacao(primeiro, cadeia) => {
                let mut ta = self.valor(primeiro, None);
                let mut sa = primeiro.span;
                for (op, b, span_op) in cadeia {
                    let tb = self.valor(b, None);
                    self.texto_sem_aspas(b, &ta);
                    self.comparacao(*op, &ta, &tb, sa, b.span, *span_op);
                    ta = tb;
                    sa = b.span;
                }
                Tipo::Logico
            }
            ExprK::Logica(op, a, b) => {
                let mut estreitados = 0;
                for (k, x) in [a, b].into_iter().enumerate() {
                    if k == 1 {
                        estreitados = self.estreitar(a, *op == OpLogico::E);
                    }
                    let t = self.valor(x, Some(&Tipo::Logico));
                    let t = self.res(&t);
                    if t != Tipo::Logico && !t.eh_aberto() {
                        let nome = if *op == OpLogico::E { "e" } else { "ou" };
                        let d = Diagnostico::erro("E2011", format!("`{nome}` liga condições lógicas, mas isto é {t}"))
                            .em(x.span, format!("isto é {t}"))
                            .explicando("no Gandr, `e` e `ou` sempre produzem verdadeiro ou falso; não devolvem um dos operandos");
                        // `x == 1 ou 2`
                        let repetir = match (&a.tipo, k) {
                            (ExprK::Comparacao(p, c), 1) if c.len() == 1 => {
                                match (&p.tipo, &x.tipo) {
                                    (ExprK::Nome(n), ExprK::Inteiro(v)) => {
                                        let op = c[0].0.simbolo();
                                        let antes = match c[0].1.tipo {
                                            ExprK::Inteiro(u) => u.to_string(),
                                            _ => "...".into(),
                                        };
                                        Some(format!("repita a comparação: `{n} {op} {antes} {nome} {n} {op} {v}`"))
                                    }
                                    _ => Some(format!(
                                        "repita a comparação inteira depois do `{nome}`"
                                    )),
                                }
                            }
                            _ => None,
                        };
                        let d = match repetir {
                            Some(s) => d.sugerindo(s),
                            None => d,
                        };
                        self.erro(d);
                    }
                }
                self.estreitos.truncate(self.estreitos.len() - estreitados);
                Tipo::Logico
            }
            ExprK::Ternario(c, a, b) => {
                self.condicao(c, "? :");
                let ta = self.valor(a, esperado);
                let tb = self.valor(b, esperado);
                match self.unir(&ta, &tb) {
                    Some(t) => {
                        self.coagir(a, &ta, &t);
                        self.coagir(b, &tb, &t);
                        t
                    }
                    None => {
                        let (x, y) = (self.res(&ta), self.res(&tb));
                        let d = Diagnostico::erro(
                            "E2001",
                            "os dois lados do `? :` têm tipos diferentes",
                        )
                        .em(a.span, format!("isto é {x}"))
                        .tambem(b.span, format!("isto é {y}"));
                        self.erro(d);
                        Tipo::Erro
                    }
                }
            }
            ExprK::Coalescencia(a, b) => {
                let ta = self.valor(a, None);
                let ta = self.res(&ta);
                let interno = match &ta {
                    Tipo::Opcional(t) => (**t).clone(),
                    Tipo::Nulo => self.nova_var(),
                    t if t.eh_aberto() => t.clone(),
                    t => {
                        let d = Diagnostico::aviso(
                            "W0104",
                            format!(
                                "`??` só faz sentido com valores que podem ser nulo, e isto é {t}"
                            ),
                        )
                        .em(b.span, "nunca é usado");
                        self.erro(d);
                        t.clone()
                    }
                };
                let tb = self.valor(b, Some(&interno));
                match self.unir(&interno, &tb) {
                    Some(t) => {
                        self.coagir(a, &ta, &Tipo::opcional(t.clone()));
                        self.coagir(b, &tb, &t);
                        t
                    }
                    None => {
                        let (x, y) = (self.res(&interno), self.res(&tb));
                        let d = Diagnostico::erro(
                            "E2001",
                            format!("o padrão do `??` é {y}, mas o valor é {x}?"),
                        )
                        .em(b.span, format!("isto é {y}"));
                        self.erro(d);
                        Tipo::Erro
                    }
                }
            }
            ExprK::Chamada { funcao, args } => {
                let t = self.chamada(e, funcao, args, esperado);
                self.conferir_espalhos(args);
                t
            }
            ExprK::Membro {
                objeto,
                nome,
                span_nome,
            } => {
                if let Some(idx) = self.nativa_de_espaco(objeto, nome) {
                    self.a.refs.insert(e.id, Ref::Nativa(idx as u32));
                    let (t, funcao) = self.tipo_de_nativa(idx);
                    if funcao {
                        self.exigir_nivel(Nivel::Algoritmos2, e.span, "função como valor");
                    }
                    return t;
                }
                if let ExprK::Nome(ns) = &objeto.tipo {
                    if self.eh_espaco(ns) {
                        let ns_canon = self.espaco_canonico(ns);
                        let opcoes: Vec<&str> = NATIVAS
                            .iter()
                            .filter_map(|n| {
                                n.nome
                                    .strip_prefix(ns_canon)
                                    .and_then(|r| r.strip_prefix('.'))
                            })
                            .collect();
                        let mut d = Diagnostico::erro("E2009", format!("`{ns}` não tem `{nome}`"))
                            .em(*span_nome, "nome desconhecido");
                        if let Some(s) = mais_parecido(nome, opcoes.iter().copied()) {
                            d = d.sugerindo(format!("você quis dizer `{ns}.{s}`?"));
                        } else if !opcoes.is_empty() {
                            d = d.com_nota(format!("`{ns}` tem: {}", opcoes.join(", ")));
                        }
                        self.erro(d);
                        return Tipo::Erro;
                    }
                }
                if let Some(t) = self.membro_de_modulo(e, objeto, nome, *span_nome) {
                    return t;
                }
                let to = self.valor(objeto, None);
                let to = self.res(&to);
                if to.eh_aberto() {
                    return Tipo::Qualquer;
                }
                // classe aninhada: `Mapa.Ponto`
                if let Tipo::Classe(r) = &to {
                    let completo = format!("{}.{nome}", r.nome);
                    if let Some(&c) = self.ctx.classes_por_nome.get(&completo) {
                        let g = self.ctx.classes[c as usize].global;
                        self.globais_usadas.insert(g);
                        self.a.refs.insert(e.id, Ref::Global(g));
                        self.conferir_aninhada(c, *span_nome);
                        return self.ctx.globais[g as usize].tipo.clone();
                    }
                }
                if let Some(t) = self.membro_poo(&to, objeto, nome, *span_nome) {
                    self.notar_faixa_membro(e, objeto, nome);
                    return t;
                }
                if let Tipo::Nativo(r) = &to {
                    if let Some(t) = crate::nativas::campo_nativo(*r, nome) {
                        return t;
                    }
                }
                if let (Tipo::Tupla(v), Some(i)) = (&to, gandr_diagnosticos::ordinal(nome)) {
                    if let Some(t) = v.get(i) {
                        return t.clone();
                    }
                    let d = Diagnostico::erro(
                        "E2012",
                        format!("a tupla tem {} elementos; não existe o {nome}", v.len()),
                    )
                    .em(*span_nome, "posição inexistente");
                    self.erro(d);
                    return Tipo::Erro;
                }
                let mut d = Diagnostico::erro("E2009", format!("{to} não tem o campo `{nome}`"))
                    .em(*span_nome, "campo desconhecido");
                if let Tipo::Opcional(_) = to {
                    d = Diagnostico::erro("E2009", format!("o valor pode ser nulo ({to})"))
                        .em(objeto.span, format!("isto é {to}"))
                        .explicando(format!("antes de ler `.{nome}`, é preciso saber que o valor não é nulo"))
                        .sugerindo(format!("confira com `se x != nulo {{ ... }}`, use `x?.{nome}` ou desembrulhe com `x!.{nome}`"));
                }
                if let Some(r) = receptor_de(&to) {
                    if matches!(
                        nome.to_lowercase().as_str(),
                        "length" | "size" | "len" | "count"
                    ) {
                        d = d.sugerindo("para saber quantos são, use `.tamanho()`".to_string());
                    }
                    if metodo_por_nome(r, nome).is_some() {
                        d = Diagnostico::erro(
                            "E2009",
                            format!("`{nome}` é um método e precisa de parênteses"),
                        )
                        .em(*span_nome, "falta ()")
                        .sugerindo(format!("escreva `{nome}()`"));
                    }
                }
                self.erro(d);
                Tipo::Erro
            }
            ExprK::Indice(obj, idx) => {
                let to = self.valor(obj, None);
                let to = self.res(&to);
                self.tipo_indice(&to, idx, obj.span)
            }
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => self.tipo_fatia(objeto, [inicio, fim, passo]),
            ExprK::CampoTupla(obj, i) => {
                let to = self.valor(obj, None);
                match self.res(&to) {
                    Tipo::Tupla(v) => match v.get(*i) {
                        Some(t) => t.clone(),
                        None => {
                            let d = Diagnostico::erro(
                                "E2012",
                                format!(
                                    "a tupla tem {} elementos; a posição {i} não existe",
                                    v.len()
                                ),
                            )
                            .em(e.span, "posição inexistente")
                            .com_nota("as posições começam em 0");
                            self.erro(d);
                            Tipo::Erro
                        }
                    },
                    t if t.eh_aberto() => Tipo::Qualquer,
                    t => {
                        let d = Diagnostico::erro(
                            "E2012",
                            format!("`.{i}` acessa posições de tupla, mas isto é {t}"),
                        )
                        .em(obj.span, format!("isto é {t}"));
                        self.erro(d);
                        Tipo::Erro
                    }
                }
            }
            ExprK::Seguro { objeto, corpo } => {
                let t = self.valor(objeto, None);
                let interno = match self.res(&t) {
                    Tipo::Opcional(t) => *t,
                    t if t.eh_aberto() => t,
                    Tipo::Nulo => Tipo::Erro,
                    t => {
                        let d = Diagnostico::aviso(
                            "W0104",
                            format!(
                                "`?.` só faz sentido com valores que podem ser nulo, e isto é {t}"
                            ),
                        )
                        .em(objeto.span, "nunca é nulo")
                        .sugerindo("use `.` simples");
                        self.erro(d);
                        t
                    }
                };
                self.alvos.push(interno);
                let tc = self.valor(corpo, None);
                self.alvos.pop();
                Tipo::opcional(self.res(&tc))
            }
            ExprK::Alvo => self.alvos.last().cloned().unwrap_or(Tipo::Erro),
            ExprK::Desembrulhar(x) => {
                let t = self.valor(x, None);
                match self.res(&t) {
                    Tipo::Opcional(t) => *t,
                    t if t.eh_aberto() => t,
                    Tipo::Nulo => Tipo::Erro,
                    t => t,
                }
            }
            ExprK::Lambda(f) => {
                self.exigir_nivel(Nivel::Algoritmos2, e.span, "função anônima");
                let sig = Rc::new(self.assinatura_de(f, esperado));
                self.corpo_funcao(f, &sig);
                sig.tipo()
            }
            ExprK::TipoDe(x) => {
                self.valor(x, None);
                Tipo::Texto
            }
            ExprK::Intervalo {
                inicio, fim, passo, ..
            } => {
                for x in [Some(inicio), Some(fim), passo.as_ref()]
                    .into_iter()
                    .flatten()
                {
                    let t = self.valor(x, Some(&Tipo::Inteiro));
                    let t = self.res(&t);
                    if t != Tipo::Inteiro && !t.eh_aberto() {
                        let d = Diagnostico::erro(
                            "E2001",
                            format!("intervalos são de inteiros, mas isto é {t}"),
                        )
                        .em(x.span, format!("isto é {t}"));
                        self.erro(d);
                    }
                }
                Tipo::Intervalo
            }
            ExprK::Conjunto(itens) => self.expr_conjunto(e, itens, esperado),
            ExprK::Compreensao(c) => self.tipo_compreensao(e, c, esperado),
            ExprK::Laco { laco, senao } => self.tipo_laco(laco, senao.as_deref(), esperado),
            ExprK::Tarefa(c) => self.expr_tarefa(e, c, esperado),
            ExprK::Aguardar(t) => self.expr_aguardar(e, t, esperado),
            ExprK::Novo {
                classe,
                span_classe,
                tipos,
                args,
            } => {
                let t = self.expr_novo(e, classe, *span_classe, tipos, args);
                self.conferir_espalhos(args);
                t
            }
            ExprK::Super { span_nome, .. } => {
                let d = Diagnostico::erro("E2036", "`super.metodo` precisa ser chamado")
                    .em(*span_nome, "falta (...)");
                self.erro(d);
                Tipo::Erro
            }
            ExprK::Eh {
                valor,
                tipo,
                negado: _,
            } => self.expr_eh(e, valor, tipo),
            ExprK::Invalida => Tipo::Erro,
        }
    }

    fn eh_espaco(&self, nome: &str) -> bool {
        self.procurar(nome).is_none()
            && (self.apelidos_espaco.contains_key(nome)
                || ESPACOS.iter().any(|e| sem_acentos(e) == sem_acentos(nome)))
    }

    /// Nome canônico do espaço (`matematica` ou um apelido viram `matemática`).
    fn espaco_canonico(&self, nome: &str) -> &'static str {
        let alvo = match self.apelidos_espaco.get(nome) {
            Some(n) => sem_acentos(n),
            None => sem_acentos(nome),
        };
        ESPACOS.iter().find(|e| sem_acentos(e) == alvo).unwrap()
    }

    fn nativa_de_espaco(&mut self, objeto: &Expr, nome: &str) -> Option<usize> {
        let ExprK::Nome(ns) = &objeto.tipo else {
            return None;
        };
        if !self.eh_espaco(ns) {
            return None;
        }
        let canon = self.espaco_canonico(ns);
        self.exigir_importacao(canon, objeto.span);
        let alvo = format!("{}.{}", sem_acentos(canon), sem_acentos(nome));
        NATIVAS.iter().position(|n| sem_acentos(n.nome) == alvo)
    }

    fn nome(&mut self, nome: &str, e: &Expr) -> Tipo {
        match self.procurar(nome) {
            Some(Simb::Local(i)) => {
                let prof = self.profundidade();
                let l = &mut self.locais[i];
                l.usada = true;
                let (decl, lp, tipo) = (l.decl, l.profundidade, l.tipo.clone());
                if lp < prof {
                    self.a.capturadas.insert(decl);
                }
                self.a.refs.insert(e.id, Ref::Local(decl));
                self.verificar_recursao(decl, e.span);
                self.estreito(nome).unwrap_or(tipo)
            }
            Some(Simb::Global(g)) => {
                self.globais_usadas.insert(g);
                self.a.refs.insert(e.id, Ref::Global(g));
                let decl = self
                    .a
                    .globais_decl
                    .iter()
                    .find(|(_, v)| **v == g)
                    .map(|(k, _)| *k);
                if let Some(d) = decl {
                    self.verificar_recursao(d, e.span);
                }
                let t = self.ctx.globais[g as usize].tipo.clone();
                self.estreito(nome).unwrap_or(t)
            }
            None => {
                if let Some(t) = self.nome_extra(nome, e) {
                    return t;
                }
                if let Some(idx) = crate::nativas::nativa_por_nome(nome) {
                    if !NATIVAS[idx].nome.contains('.') {
                        self.a.refs.insert(e.id, Ref::Nativa(idx as u32));
                        return self.tipo_de_nativa(idx).0;
                    }
                }
                if self.eh_espaco(nome) {
                    let d = Diagnostico::erro(
                        "E2009",
                        format!("`{nome}` é um grupo de funções e não um valor"),
                    )
                    .em(e.span, "falta escolher a função")
                    .sugerindo(format!("por exemplo `{nome}.inteiro(1, 6)`"));
                    self.erro(d);
                    return Tipo::Erro;
                }
                self.nome_nao_definido(nome, e.span, false);
                Tipo::Erro
            }
        }
    }

    fn verificar_recursao(&mut self, decl: Id, span: Span) {
        if self.funcoes.iter().any(|f| f.decl == Some(decl)) {
            self.exigir_nivel(Nivel::Algoritmos2, span, "recursão");
        }
    }

    fn nome_nao_definido(&mut self, nome: &str, span: Span, atribuicao: bool) {
        let mut d = Diagnostico::erro("E2101", format!("`{nome}` não foi definido"))
            .em(span, "nome desconhecido");
        let visiveis = self.nomes_visiveis();
        let alvo = sem_acentos(nome);
        // `total = 10;` sem o `var`: os outros usos são o mesmo erro
        let prof = self.funcoes.len();
        if !atribuicao && self.sem_var.contains(&(nome.to_string(), prof)) {
            return;
        }
        if atribuicao {
            self.sem_var.insert((nome.to_string(), prof));
        }
        self.sem_definicao
            .push((nome.to_string(), span, self.funcoes.len()));
        // só muda o acento ou a maiúscula de uma variável do programa
        let minusculas = alvo.to_lowercase();
        let igual = visiveis
            .iter()
            .find(|v| self.procurar(v).is_some() && sem_acentos(v).to_lowercase() == minusculas);
        if let Some(v) = igual {
            let v = v.clone();
            let motivo = if sem_acentos(&v) == alvo {
                "o acento faz parte do nome"
            } else {
                "maiúsculas e minúsculas fazem parte do nome"
            };
            d = d
                .explicando(format!("{motivo}: `{nome}` e `{v}` são nomes diferentes"))
                .sugerindo(format!("você quis dizer `{v}`?"));
            self.marcar_usada(&v);
            self.erro(d);
            return;
        }
        if let Some(&onde) = self.fechadas.get(nome) {
            let aviso = |x: &Diagnostico| {
                x.codigo == "W0101" && x.rotulos.first().is_some_and(|r| r.span == onde)
            };
            self.a.diagnosticos.retain(|x| !aviso(x));
            d = d
                .tambem(onde, "criada aqui, dentro de um bloco")
                .explicando(format!(
                    "`{nome}` só existe entre as chaves do bloco em que foi criada"
                ))
                .sugerindo(format!(
                    "crie a variável antes do bloco, com `var {nome} = ...`, e só mude o valor dentro dele"
                ));
            self.erro(d);
            return;
        }
        let mut donos: Vec<&str> = Vec::new();
        for m in METODOS.iter().filter(|m| sem_acentos(m.nome) == alvo) {
            if !donos.contains(&m.receptor.nome()) {
                donos.push(m.receptor.nome());
            }
        }
        if !atribuicao && !donos.is_empty() {
            let metodo = METODOS
                .iter()
                .find(|m| sem_acentos(m.nome) == alvo)
                .map(|m| m.nome)
                .unwrap_or(nome);
            let quem = match donos.as_slice() {
                [um] => format!("de {um}"),
                [inicio @ .., ultimo] => format!("de {} e {ultimo}", inicio.join(", ")),
                [] => unreachable!(),
            };
            d = d
                .explicando(format!("`{metodo}` existe, mas é um método {quem}: ele vem depois do valor e de um ponto"))
                .sugerindo(format!("escreva o valor antes do ponto, por exemplo `{}.{metodo}()`", match donos[0] {
                    "vetor" => "notas",
                    "texto" => "nome",
                    "dicionario" => "agenda",
                    "caractere" => "letra",
                    _ => "x",
                }));
        } else if let Some(e) = gandr_sintaxe::estrangeiras::estrangeira(nome) {
            // palavra de outra linguagem: a do Gandr vale mais que um nome parecido
            d = d.sugerindo(e.sugestao);
        } else if let Some(s) = mais_parecido(nome, visiveis.iter().map(String::as_str))
            .filter(|_| nome.chars().count() > 1)
        {
            let s = s.to_string();
            self.marcar_usada(&s);
            d = d.sugerindo(format!("você quis dizer `{s}`?"));
        } else if atribuicao {
            d = d.sugerindo(format!("para criar a variável, escreva `var {nome} = ...`"));
        } else if self.nome_de_funcao == Some(span) {
            d = d.sugerindo(format!(
                "confira o nome da função; para criar uma, escreva `funcao {nome}(...) {{ ... }}`"
            ));
        } else {
            d = d.sugerindo(format!(
                "se é um texto, ponha entre aspas: `\"{nome}\"`; se é uma variável, crie antes com `var {nome} = ...`"
            ));
        }
        self.erro(d);
    }

    fn tipo_indice(&mut self, to: &Tipo, idx: &Expr, span_obj: Span) -> Tipo {
        match to {
            Tipo::Vetor(t) => {
                self.indice_inteiro(idx);
                (**t).clone()
            }
            Tipo::Texto => {
                self.indice_inteiro(idx);
                Tipo::Caractere
            }
            Tipo::Dicionario(k, v) => {
                let ti = self.valor(idx, Some(k));
                if !self.atribuivel(&ti, k) {
                    let (a, b) = (self.res(&ti), self.res(k));
                    let d = Diagnostico::erro(
                        "E2012",
                        format!("as chaves deste dicionário são {b}, mas o índice é {a}"),
                    )
                    .em(idx.span, format!("isto é {a}"));
                    self.erro(d);
                }
                (**v).clone()
            }
            Tipo::Tupla(_) => {
                self.valor(idx, None);
                let d = Diagnostico::erro("E2012", "tuplas não são acessadas com [ ]")
                    .em(span_obj, "tupla")
                    .sugerindo("use a posição com ponto: t.0, t.1");
                self.erro(d);
                Tipo::Erro
            }
            t if t.eh_aberto() => {
                self.valor(idx, None);
                Tipo::Qualquer
            }
            Tipo::Objeto(r) => self.indice_objeto(r, idx, span_obj),
            Tipo::Nativo(Receptor::Tabela) => {
                // tabela["coluna"] é a série; tabela[i] é a linha; um vetor
                // de nomes ou de lógicos escolhe colunas ou filtra linhas.
                let ti = self.valor(idx, None);
                match self.res(&ti) {
                    Tipo::Texto => Tipo::Nativo(Receptor::Serie),
                    Tipo::Inteiro => {
                        Tipo::Dicionario(Box::new(Tipo::Texto), Box::new(Tipo::Qualquer))
                    }
                    _ => Tipo::Nativo(Receptor::Tabela),
                }
            }
            Tipo::Nativo(Receptor::Serie) => {
                self.indice_inteiro(idx);
                Tipo::Qualquer
            }
            t => {
                self.valor(idx, None);
                let d = Diagnostico::erro("E2012", format!("{t} não pode ser acessado com [ ]"))
                    .em(span_obj, format!("isto é {t}"))
                    .explicando("[ ] acessa posições de vetores e textos e chaves de dicionários");
                self.erro(d);
                Tipo::Erro
            }
        }
    }

    /// Tipo de `objeto[inicio:fim:passo]`: vetor dá vetor, texto dá texto e
    /// tupla dá tupla (com os tipos exatos quando os limites são literais).
    fn tipo_fatia(&mut self, objeto: &Expr, limites: [&Option<Box<Expr>>; 3]) -> Tipo {
        let to = self.valor(objeto, None);
        let to = self.res(&to);
        for l in limites.iter().copied().flatten() {
            self.indice_inteiro(l);
        }
        match to {
            Tipo::Vetor(_) | Tipo::Texto => to,
            Tipo::Tupla(ref itens) => {
                let literal = |l: &Option<Box<Expr>>| -> Option<Option<i64>> {
                    match l.as_deref() {
                        None => Some(None),
                        Some(e) => inteiro_literal(e).map(Some),
                    }
                };
                match (
                    literal(limites[0]),
                    literal(limites[1]),
                    literal(limites[2]),
                ) {
                    (Some(i), Some(j), Some(k)) if k != Some(0) => {
                        let pos = posicoes_fatia(itens.len() as i64, i, j, k.unwrap_or(1));
                        Tipo::Tupla(pos.into_iter().map(|p| itens[p].clone()).collect())
                    }
                    _ => Tipo::Qualquer,
                }
            }
            t if t.eh_aberto() => Tipo::Qualquer,
            t => {
                let d = Diagnostico::erro("E2060", format!("{t} não pode ser fatiado com [i:j]"))
                    .em(objeto.span, format!("isto é {t}"))
                    .com_nota("fatias funcionam com vetores, textos e tuplas");
                self.erro(d);
                Tipo::Erro
            }
        }
    }

    fn indice_inteiro(&mut self, idx: &Expr) {
        let t = self.valor(idx, Some(&Tipo::Inteiro));
        let t = self.res(&t);
        if t != Tipo::Inteiro && !t.eh_aberto() {
            let mut d =
                Diagnostico::erro("E2012", format!("a posição precisa ser inteiro, mas é {t}"))
                    .em(idx.span, format!("isto é {t}"));
            if t == Tipo::Real {
                d = d.sugerindo("converta com inteiro(x)");
            }
            self.erro(d);
        }
    }

    fn erro_operador(&mut self, op: &str, t: &Tipo, span: Span) {
        let d = Diagnostico::erro("E2001", format!("o operador `{op}` não funciona com {t}"))
            .em(span, format!("isto é {t}"));
        self.erro(d);
    }

    /// `resposta == s`: do outro lado há um texto, então faltaram as aspas.
    fn texto_sem_aspas(&mut self, e: &Expr, outro: &Tipo) {
        let ExprK::Nome(n) = &e.tipo else { return };
        if self.res(outro) != Tipo::Texto || self.fechadas.contains_key(n) {
            return;
        }
        if let Some(d) = self.a.diagnosticos.last_mut() {
            if d.codigo == "E2101" && d.rotulos.first().is_some_and(|r| r.span == e.span) {
                d.explicacao = None;
                d.sugestao = Some(format!(
                    "para comparar com um texto, ponha as aspas: `\"{n}\"`"
                ));
            }
        }
    }

    /// `a + b` com os dois vindos do `leia()`: junta os textos, não soma.
    fn soma_de_lidos(&mut self, op: OpBin, a: &Expr, b: &Expr, s: Span) {
        let lido = |x: &Expr| match &x.tipo {
            ExprK::Nome(n) => {
                let m = sem_acentos(n).to_lowercase();
                self.lidos_como_texto.contains(n)
                    && !["nome", "texto", "palavra", "frase", "letra", "titulo"]
                        .iter()
                        .any(|p| m.contains(p))
            }
            _ => eh_leitura(x),
        };
        if op != OpBin::Soma || !lido(a) || !lido(b) {
            return;
        }
        let nome = match (&a.tipo, &b.tipo) {
            (ExprK::Nome(n), _) | (_, ExprK::Nome(n)) => n.as_str(),
            _ => "n",
        };
        let d = Diagnostico::aviso("W0119", "isto junta dois textos, não soma")
            .em(a.span.juntar(b.span), "os dois lados vieram do `leia()`")
            .explicando("o `leia()` devolve texto, e o `+` entre textos junta um no outro: \"2\" e \"3\" viram \"23\"")
            .sugerindo(format!("para somar, leia já os números: `var {nome} = leia.inteiro();`"));
        let _ = s;
        self.erro(d);
    }

    /// `leia() + 1`, ou `n + 1` com `var n = leia()`: a conta não deu porque o
    /// que veio do teclado é texto, e o certo é ler já o número.
    fn sugerir_leitura_de_numero(
        &mut self,
        antes: usize,
        (a, ta): (&Expr, &Tipo),
        (b, tb): (&Expr, &Tipo),
    ) {
        if self.a.diagnosticos.len() == antes {
            return;
        }
        let (ta, tb) = (self.res(ta), self.res(tb));
        let (texto, numero) = match (&ta, &tb) {
            (Tipo::Texto, n) if n.eh_numerico() => (a, n),
            (n, Tipo::Texto) if n.eh_numerico() => (b, n),
            _ => return,
        };
        let metodo = if *numero == Tipo::Real {
            "leia.real"
        } else {
            "leia.inteiro"
        };
        let sugestao = match &texto.tipo {
            _ if eh_leitura(texto) => {
                format!("`leia()` devolve texto; para ler um número use `{metodo}()`")
            }
            ExprK::Nome(n) if self.lidos_como_texto.contains(n) => format!(
                "`{n}` veio do `leia()`, que devolve texto; leia já o número: `var {n} = {metodo}();`"
            ),
            _ => return,
        };
        if let Some(d) = self
            .a
            .diagnosticos
            .last_mut()
            .filter(|d| d.codigo == "E2001")
        {
            d.sugestao = Some(sugestao);
        }
    }

    fn tipo_binario(
        &mut self,
        op: OpBin,
        ta: &Tipo,
        tb: &Tipo,
        sa: Span,
        sb: Span,
        sop: Span,
    ) -> Tipo {
        if op == OpBin::DivInt {
            let d = Diagnostico::aviso("W0113", "`\\` é a forma antiga da divisão inteira")
                .em(sop, "troque por `/`")
                .explicando("como em C# e Java, `/` entre dois inteiros já dá a divisão inteira (7 / 2 é 3)")
                .sugerindo("escreva `/`; para o resultado real, converta um lado: real(a) / b");
            self.a.diagnosticos.push(d);
        }
        let a = self.res(ta);
        let b = self.res(tb);
        if a == Tipo::Erro || b == Tipo::Erro {
            return Tipo::Erro;
        }
        if let Tipo::Objeto(r) = &a {
            if let Some(t) = self.operador_objeto(r, op.simbolo(), &b, sb) {
                return t;
            }
        }
        // um lado esquerdo sem tipo pode ser objeto de uma classe com esse operador
        if a.eh_aberto() && self.operador_declarado(op.simbolo()) {
            self.a.operadores_soltos = true;
            return Tipo::Qualquer;
        }
        let aberto = a.eh_aberto() || b.eh_aberto();
        let numeros = |x: &Tipo| x.eh_numerico() || x.eh_aberto();
        let resultado = match op {
            _ if exatos::tipo_conta(op, &a, &b).is_some() => {
                exatos::tipo_conta(op, &a, &b).flatten()
            }
            OpBin::Soma => match (&a, &b) {
                (Tipo::Texto, Tipo::Texto) => Some(Tipo::Texto),
                (Tipo::Texto, t) | (t, Tipo::Texto) if t.eh_aberto() => Some(Tipo::Texto),
                (Tipo::Vetor(_), Tipo::Vetor(_)) => self.unir(&a, &b),
                _ if numeros(&a) && numeros(&b) => Some(aritmetica(&a, &b)),
                _ => None,
            },
            OpBin::Sub | OpBin::Mul => {
                if numeros(&a) && numeros(&b) {
                    Some(aritmetica(&a, &b))
                } else {
                    None
                }
            }
            // como em C# e Java: inteiro / inteiro é inteiro; com um real, real
            OpBin::Div => {
                if numeros(&a) && numeros(&b) {
                    Some(aritmetica(&a, &b))
                } else {
                    None
                }
            }
            OpBin::DivInt => match (&a, &b) {
                (Tipo::Inteiro, Tipo::Inteiro) => Some(Tipo::Inteiro),
                _ if aberto && numeros(&a) && numeros(&b) => Some(Tipo::Inteiro),
                _ => None,
            },
            OpBin::Resto | OpBin::Pot => {
                if numeros(&a) && numeros(&b) {
                    Some(aritmetica(&a, &b))
                } else {
                    None
                }
            }
            OpBin::BitE | OpBin::BitOu | OpBin::BitXou | OpBin::DeslEsq | OpBin::DeslDir => {
                let int = |x: &Tipo| *x == Tipo::Inteiro || x.eh_aberto();
                if int(&a) && int(&b) {
                    Some(Tipo::Inteiro)
                } else {
                    None
                }
            }
            // `x ??= v`: conferido em `atribuicao_coalescencia`.
            OpBin::Coalescencia => Some(a.clone()),
        };
        match resultado {
            Some(t) => t,
            None => {
                let mut d = Diagnostico::erro(
                    "E2001",
                    format!("o operador `{}` não funciona entre {a} e {b}", op.simbolo()),
                )
                .em(sa, format!("isto é {a}"))
                .tambem(sb, format!("isto é {b}"));
                let _ = sop;
                match (op, &a, &b) {
                    (OpBin::Soma, Tipo::Texto, _) | (OpBin::Soma, _, Tipo::Texto) => {
                        d = d.sugerindo("para juntar texto com outro valor, use interpolação: \"total: ${x}\", ou texto(x)");
                    }
                    (OpBin::DivInt, _, _) => {
                        d = d.explicando("`\\` é a forma antiga da divisão inteira e só funciona entre inteiros; use `/`");
                    }
                    (OpBin::Soma, Tipo::Vetor(_), _) => {
                        d = d.sugerindo("para acrescentar um elemento use v.adicionar(x)");
                    }
                    _ => {}
                }
                let d = self.explicar_conta_exata(d, op, &a, &b);
                self.erro(d);
                Tipo::Erro
            }
        }
    }

    fn comparacao(&mut self, op: OpCmp, ta: &Tipo, tb: &Tipo, sa: Span, sb: Span, sop: Span) {
        let a = self.res(ta);
        let b = self.res(tb);
        if a == Tipo::Erro || b == Tipo::Erro {
            return;
        }
        let aberto = a.eh_aberto() || b.eh_aberto();
        match op {
            OpCmp::Igual | OpCmp::Diferente => {
                if aberto {
                    return;
                }
                let ok = (a.eh_numerico() && b.eh_numerico())
                    || exatos::comparaveis(&a, &b)
                    || matches!(
                        (&a, &b),
                        (Tipo::Nulo, Tipo::Opcional(_))
                            | (Tipo::Opcional(_), Tipo::Nulo)
                            | (Tipo::Nulo, Tipo::Nulo)
                    )
                    || self.unir(&a, &b).is_some()
                        && !matches!((&a, &b), (Tipo::Nulo, _) | (_, Tipo::Nulo));
                if !ok {
                    let mut d = Diagnostico::erro(
                        "E2005",
                        format!("comparação entre tipos diferentes: {a} e {b}"),
                    )
                    .em(sa, format!("isto é {a}"))
                    .tambem(sb, format!("isto é {b}"))
                    .explicando(
                        "o resultado seria sempre o mesmo, o que quase sempre indica um engano",
                    );
                    if matches!(
                        (&a, &b),
                        (Tipo::Texto, Tipo::Inteiro | Tipo::Real)
                            | (Tipo::Inteiro | Tipo::Real, Tipo::Texto)
                    ) {
                        d = d.sugerindo("converta antes: inteiro(t) ou texto(n)");
                    } else if matches!(
                        (&a, &b),
                        (Tipo::Texto, Tipo::Caractere) | (Tipo::Caractere, Tipo::Texto)
                    ) {
                        d = d.sugerindo("caracteres usam crase: `a`; textos usam aspas: \"a\"");
                    }
                    let mut d = exatos::explicar_comparacao(d, &a, &b);
                    d = sugestao_texto_e_numero(d, &a, &b);
                    self.erro(d);
                } else if a == Tipo::Real || b == Tipo::Real {
                    let d = Diagnostico::dica("D0001", "comparação exata de reais")
                        .em(sop, "reais são aproximados")
                        .explicando("0.1 + 0.2 == 0.3 dá falso")
                        .sugerindo("compare com tolerância: absoluto(a - b) < 0.000001");
                    self.erro(d);
                }
            }
            OpCmp::Menor | OpCmp::MenorIgual | OpCmp::Maior | OpCmp::MaiorIgual => {
                if aberto || self.ordenaveis_poo(&a, &b, sa) {
                    return;
                }
                let nativos_ordenaveis = matches!(
                    (&a, &b),
                    (Tipo::Nativo(x), Tipo::Nativo(y))
                        if x == y && matches!(x, Receptor::Data | Receptor::Duracao | Receptor::Fracao)
                );
                if !nativos_ordenaveis && !ordenaveis(&a, &b) {
                    let d = Diagnostico::erro("E2005", format!("o operador `{}` não compara {a} com {b}", op.simbolo()))
                        .em(sa, format!("isto é {a}"))
                        .tambem(sb, format!("isto é {b}"))
                        .explicando("<, <=, > e >= comparam números entre si, textos entre si, caracteres entre si e tuplas elemento a elemento");
                    let d = exatos::explicar_comparacao(d, &a, &b);
                    self.erro(sugestao_texto_e_numero(d, &a, &b));
                }
            }
            OpCmp::Em | OpCmp::NaoEm | OpCmp::Contem | OpCmp::NaoContem => {
                let (item, colecao, si, sc) = if matches!(op, OpCmp::Em | OpCmp::NaoEm) {
                    (a, b, sa, sb)
                } else {
                    (b, a, sb, sa)
                };
                let elem = match &colecao {
                    Tipo::Vetor(t) => Some((**t).clone()),
                    Tipo::Texto => {
                        if matches!(item, Tipo::Caractere) {
                            Some(Tipo::Caractere)
                        } else {
                            Some(Tipo::Texto)
                        }
                    }
                    Tipo::Dicionario(k, _) => Some((**k).clone()),
                    Tipo::Intervalo => Some(Tipo::Inteiro),
                    Tipo::Conjunto(t) => Some((**t).clone()),
                    t if t.eh_aberto() => return,
                    _ => None,
                };
                match elem {
                    None => {
                        let d = Diagnostico::erro(
                            "E2014",
                            format!(
                                "`{}` procura em coleções, mas isto é {colecao}",
                                op.simbolo()
                            ),
                        )
                        .em(sc, format!("isto é {colecao}"));
                        self.erro(d);
                    }
                    Some(t) => {
                        if !item.eh_aberto() && !self.atribuivel(&item, &t) {
                            let d = Diagnostico::erro(
                                "E2005",
                                format!("procurando {item} numa coleção de {t}"),
                            )
                            .em(si, format!("isto é {item}"))
                            .tambem(sc, format!("os elementos são {t}"));
                            self.erro(d);
                        }
                    }
                }
            }
        }
    }

    // ----- chamadas -------------------------------------------------------------------

    fn chamada(&mut self, e: &Expr, funcao: &Expr, args: &[Arg], esperado: Option<&Tipo>) -> Tipo {
        let _ = esperado;
        // função de espaço de nomes: leia.inteiro(...)
        if let ExprK::Membro {
            objeto,
            nome,
            span_nome,
        } = &funcao.tipo
        {
            if let Some(idx) = self.nativa_de_espaco(objeto, nome) {
                self.a.refs.insert(funcao.id, Ref::Nativa(idx as u32));
                return self.chamada_nativa(e, idx, args, funcao.span);
            }
            if let ExprK::Nome(ns) = &objeto.tipo {
                if self.eh_espaco(ns) {
                    let t = self.expr(funcao, None);
                    for a in args {
                        self.valor(&a.valor, None);
                    }
                    return t;
                }
            }
            if let Some(t) = self.chamada_modulo(e, funcao, objeto, nome, *span_nome, args) {
                return t;
            }
            if self.classe_do_caminho(funcao).is_some() {
                if let Some(t) = self.chamada_classe(e, funcao, args) {
                    return t;
                }
            }
            return self.chamada_metodo(e, objeto, nome, *span_nome, args);
        }
        if let ExprK::Super { nome, span_nome } = &funcao.tipo {
            return self.chamada_super(e, nome, *span_nome, args);
        }
        if let Some(t) = self.chamada_classe(e, funcao, args) {
            return t;
        }
        // função nativa ou função declarada (tem nomes de parâmetros e padrões)
        if let ExprK::Nome(nome) = &funcao.tipo {
            match self.procurar(nome) {
                None => {
                    self.nome_de_funcao = Some(funcao.span);
                    if let Some(&idx) = self.nativas_importadas.get(nome) {
                        self.a.refs.insert(funcao.id, Ref::Nativa(idx as u32));
                        self.a.tipos.insert(funcao.id, Tipo::Qualquer);
                        return self.chamada_nativa(e, idx, args, funcao.span);
                    }
                    if let Some(idx) = crate::nativas::nativa_por_nome(nome) {
                        if matches!(self.ctx.nativa(idx), SigNativa::Funcao(_))
                            && !NATIVAS[idx].nome.contains('.')
                        {
                            self.a.refs.insert(funcao.id, Ref::Nativa(idx as u32));
                            self.a.tipos.insert(funcao.id, Tipo::Qualquer);
                            return self.chamada_nativa(e, idx, args, funcao.span);
                        }
                    }
                }
                Some(s) => {
                    let sig = match s {
                        Simb::Local(i) => self.locais[i].assinatura.clone(),
                        Simb::Global(g) => self.ctx.globais[g as usize].assinatura.clone(),
                    };
                    if let Some(sig) = sig {
                        let tf = self.expr(funcao, None);
                        let _ = tf;
                        if let Simb::Global(g) = s {
                            self.avisar_obsoleto(g, funcao.span);
                        }
                        let r = self.res(&sig.retorno);
                        if matches!(r, Tipo::Var(_))
                            && self
                                .funcoes
                                .iter()
                                .any(|f| Some(f.nome.as_str()) == Some(nome.as_str()))
                        {
                            let d = Diagnostico::erro("E2023", format!("`{nome}` chama a si mesma antes de o Gandr saber o que ela devolve"))
                                .em(funcao.span, "chamada recursiva")
                                .sugerindo(format!("declare o tipo de retorno: `funcao {nome}(...): inteiro`"));
                            self.erro(d);
                            self.verificar_args(e, &sig, args, nome);
                            return Tipo::Erro;
                        }
                        return self.chamar_com_genericos(e, &sig, args, nome);
                    }
                }
            }
        }
        // valor de tipo função
        let tf = self.valor(funcao, None);
        match self.res(&tf) {
            Tipo::Funcao(params, ret) => {
                let sig = Assinatura {
                    params: params
                        .iter()
                        .enumerate()
                        .map(|(i, t)| ParamSig {
                            nome: format!("#{i}"),
                            tipo: t.clone(),
                            opcional: false,
                            faixa: None,
                        })
                        .collect(),
                    retorno: *ret,
                    variadico: None,
                };
                let nome = match &funcao.tipo {
                    ExprK::Nome(n) => n.clone(),
                    _ => "funcao".into(),
                };
                self.verificar_args(e, &sig, args, &nome)
            }
            Tipo::Objeto(r) => self.chamar_objeto(e, &r, args, funcao.span),
            t if t.eh_aberto() => {
                let ordem = (0..args.len()).map(FonteArg::Arg).collect();
                self.a.args.insert(e.id, ordem);
                for a in args {
                    let t = self.valor(&a.valor, None);
                    self.coagir(&a.valor, &t, &Tipo::Qualquer);
                }
                Tipo::Qualquer
            }
            t => {
                let mut d = Diagnostico::erro("E2008", format!("isto não é uma função; é {t}"))
                    .em(funcao.span, format!("isto é {t}"));
                if matches!(t, Tipo::Vetor(_) | Tipo::Texto | Tipo::Dicionario(..)) {
                    let nome = match &funcao.tipo {
                        ExprK::Nome(n) => n.as_str(),
                        _ => "v",
                    };
                    let pos = match args.first().map(|a| &a.valor.tipo) {
                        Some(ExprK::Inteiro(n)) => n.to_string(),
                        Some(ExprK::Nome(n)) => n.clone(),
                        _ => "0".into(),
                    };
                    d = d.sugerindo(format!(
                        "para pegar um elemento use colchetes: `{nome}[{pos}]`"
                    ));
                }
                self.erro(d);
                for a in args {
                    self.valor(&a.valor, None);
                }
                Tipo::Erro
            }
        }
    }

    fn chamada_nativa(&mut self, e: &Expr, idx: usize, args: &[Arg], span: Span) -> Tipo {
        let SigNativa::Funcao(sig) = self.ctx.nativa(idx) else {
            let d = Diagnostico::erro(
                "E2008",
                format!("`{}` é uma constante, não uma função", NATIVAS[idx].nome),
            )
            .em(span, "sem parênteses");
            self.erro(d);
            return Tipo::Erro;
        };
        let sig = sig.clone();
        let desde = self.coercoes.len();
        let t = self.chamada_nativa_com(e, idx, &sig, args, span);
        // a função que vai para `escreva(f)` só é mostrada, nunca chamada
        for c in &mut self.coercoes[desde..] {
            if matches!(c.1, Tipo::Funcao(..)) && args.iter().any(|a| a.valor.id == c.0) {
                if let Tipo::Qualquer = c.2 {
                    c.1 = Tipo::Erro;
                }
            }
        }
        t
    }

    fn chamada_nativa_com(
        &mut self,
        e: &Expr,
        idx: usize,
        sig: &Assinatura,
        args: &[Arg],
        span: Span,
    ) -> Tipo {
        let nome = NATIVAS[idx].nome;
        let mut ligados = HashMap::new();
        let inst = self.instanciar_sig(sig, &mut ligados);
        match nome {
            "ajuda" => {
                let r = self.verificar_args(e, &inst, args, nome);
                if let [a] = args {
                    let alvo = match &a.valor.tipo {
                        ExprK::Nome(n)
                            if !matches!(self.a.refs.get(&a.valor.id), Some(Ref::Local(_))) =>
                        {
                            Some(n.clone())
                        }
                        ExprK::Texto(t) => Some(t.to_string()),
                        _ => None,
                    };
                    let classe = match self.a.tipos.get(&a.valor.id).map(|t| self.res(t)) {
                        Some(Tipo::Objeto(r)) => Some(r.nome.to_string()),
                        _ => None,
                    };
                    let texto = alvo
                        .and_then(|n| crate::ajuda::do_programa(&n, self.ctx, &self.docs))
                        .or_else(|| {
                            classe.and_then(|n| crate::ajuda::do_programa(&n, self.ctx, &self.docs))
                        });
                    if let Some(t) = texto {
                        self.a.ajudas.insert(e.id, t);
                    }
                }
                return r;
            }
            "refletir" => {
                self.exigir_nivel(Nivel::Poo, span, "`refletir`");
                self.verificar_args(e, &inst, args, nome);
                return self.ctx.tipo_objeto(poo::REFLEXAO);
            }
            "maximo" | "minimo" => {
                if args.iter().any(|a| a.nome.is_some()) {
                    // máximo(vetor, chave: f): compara pelo resultado de f
                    let sig = ler_assinatura("(valores: T[], chave: funcao(T): U): T", None);
                    let mut ligados = HashMap::new();
                    let inst = self.instanciar_sig(&sig, &mut ligados);
                    return self.verificar_args(e, &inst, args, nome);
                }
                if let Some(a) = args.iter().find(|a| a.espalhar.is_some()) {
                    // máximo(...v): o mesmo que máximo(v), com os itens soltos
                    if args.len() > 1 {
                        let d = Diagnostico::erro(
                            "E2007",
                            format!("`{nome}(...lista)` recebe só a lista espalhada"),
                        )
                        .em(a.espalhar.unwrap().juntar(a.valor.span), "aqui")
                        .sugerindo(format!(
                            "junte os valores numa lista só: `{nome}(...[a, b].concatenar(lista))`"
                        ));
                        self.erro(d);
                        for a in args {
                            self.espalhos_tratados.insert(a.valor.id);
                            self.valor(&a.valor, None);
                        }
                        return Tipo::Erro;
                    }
                    self.espalhos_tratados.insert(a.valor.id);
                }
                if args.len() == 1 && args[0].nome.is_none() {
                    let t = self.valor(&args[0].valor, None);
                    self.a.args.insert(e.id, vec![FonteArg::Arg(0)]);
                    return match self.res(&t) {
                        Tipo::Vetor(el) => {
                            self.exigir_comparavel(&el, args[0].valor.span);
                            *el
                        }
                        t if t.eh_aberto() => Tipo::Qualquer,
                        t => {
                            let d = Diagnostico::erro("E2002", format!("`{nome}` recebe um vetor ou dois ou mais valores, mas recebeu {t}"))
                                .em(args[0].valor.span, format!("isto é {t}"));
                            self.erro(d);
                            Tipo::Erro
                        }
                    };
                }
                if args.is_empty() {
                    let d = Diagnostico::erro(
                        "E2006",
                        format!("`{nome}` precisa de pelo menos um argumento"),
                    )
                    .em(e.span, "sem argumentos");
                    self.erro(d);
                    return Tipo::Erro;
                }
                let mut tipo: Option<Tipo> = None;
                let mut tipos = Vec::new();
                for a in args {
                    let t = self.valor(&a.valor, None);
                    tipos.push(t.clone());
                    tipo = match tipo {
                        None => Some(t),
                        Some(x) => match self.unir(&x, &t) {
                            Some(u) => Some(u),
                            None => {
                                let (p, q) = (self.res(&x), self.res(&t));
                                let d = Diagnostico::erro("E2002", format!("`{nome}` compara valores do mesmo tipo, mas recebeu {p} e {q}")).em(a.valor.span, format!("isto é {q}"));
                                self.erro(d);
                                Some(Tipo::Erro)
                            }
                        },
                    };
                }
                self.a
                    .args
                    .insert(e.id, (0..args.len()).map(FonteArg::Arg).collect());
                let t = tipo.unwrap();
                for (a, de) in args.iter().zip(&tipos) {
                    self.coagir(&a.valor, de, &t);
                }
                self.exigir_comparavel(&t, e.span);
                return self.res(&t);
            }
            "tamanho" => {
                let r = self.verificar_args(e, &inst, args, nome);
                if let Some(a) = args.first() {
                    let t = self.a.tipos.get(&a.valor.id).cloned().unwrap_or(Tipo::Erro);
                    let t = self.res(&t);
                    if !matches!(
                        t,
                        Tipo::Texto
                            | Tipo::Vetor(_)
                            | Tipo::Dicionario(..)
                            | Tipo::Tupla(_)
                            | Tipo::Intervalo
                            | Tipo::Conjunto(_)
                    ) && !t.eh_aberto()
                    {
                        let d = Diagnostico::erro("E2002", format!("`tamanho` mede textos, vetores, dicionários, conjuntos, tuplas e intervalos, mas recebeu {t}"))
                            .em(a.valor.span, format!("isto é {t}"));
                        self.erro(d);
                    }
                }
                return r;
            }
            "absoluto" | "somar" => {
                let r = self.verificar_args(e, &inst, args, nome);
                let r = self.res(&r);
                let exato = exatos::eh_exato(&r);
                if !r.eh_numerico() && !r.eh_aberto() && !exato {
                    if let Some(a) = args.first() {
                        let d = Diagnostico::erro(
                            "E2002",
                            format!("`{nome}` funciona com números, mas recebeu {r}"),
                        )
                        .em(a.valor.span, "aqui");
                        self.erro(d);
                    }
                    return Tipo::Erro;
                }
                self.resultado_real(e, &r);
                return r;
            }
            "inteiro" | "real" | "texto" | "inteiroGrande" | "longo" | "decimal" | "int"
            | "long" | "short" | "byte" | "sbyte" | "ushort" | "uint" | "float" | "double" => {
                let r = self.verificar_args(e, &inst, args, nome);
                // `byte(300)`: a constante não cabe, como o CS0221 do C#.
                if let (Some(l), Some(a)) = (Largura::do_nome(nome), args.first()) {
                    if l.confere() {
                        self.conferir_constantes(
                            &a.valor,
                            Faixa {
                                largura: l,
                                profundidade: 0,
                            },
                        );
                    }
                }
                let nome_base = match Largura::do_nome(nome) {
                    Some(l) if l.eh_real() => "real",
                    Some(_) => "inteiro",
                    None => nome,
                };
                if let Some(a) = args.first() {
                    let t = self.a.tipos.get(&a.valor.id).cloned().unwrap_or(Tipo::Erro);
                    let t = self.res(&t);
                    let aceita = match nome_base {
                        "texto" => true,
                        "inteiro" => matches!(
                            t,
                            Tipo::Inteiro
                                | Tipo::Real
                                | Tipo::Texto
                                | Tipo::Caractere
                                | Tipo::Logico
                        ),
                        _ => matches!(t, Tipo::Inteiro | Tipo::Real | Tipo::Texto),
                    } || exatos::eh_exato(&t);
                    if !aceita && !t.eh_aberto() {
                        let d = Diagnostico::erro(
                            "E2002",
                            format!("não dá para converter {t} em {nome}"),
                        )
                        .em(a.valor.span, format!("isto é {t}"));
                        self.erro(d);
                    }
                }
                return r;
            }
            _ => {}
        }
        self.verificar_args(e, &inst, args, nome)
    }

    fn exigir_comparavel(&mut self, t: &Tipo, span: Span) {
        let t = self.res(t);
        if matches!(t, Tipo::Objeto(_) | Tipo::Generico(..)) {
            self.ordenaveis_poo(&t, &t, span);
            return;
        }
        if !(t.eh_numerico()
            || exatos::eh_exato(&t)
            || matches!(t, Tipo::Texto | Tipo::Caractere)
            || t.eh_aberto())
        {
            let d = Diagnostico::erro(
                "E2002",
                format!("{t} não tem ordem para achar máximo ou mínimo"),
            )
            .em(span, "aqui");
            self.erro(d);
        }
    }

    fn raiz_com_erro(&self, e: &Expr) -> bool {
        let mut raiz = e;
        while let ExprK::Membro { objeto, .. } | ExprK::Indice(objeto, _) = &raiz.tipo {
            raiz = objeto;
        }
        self.a
            .diagnosticos
            .iter()
            .any(|d| d.codigo == "E2101" && d.rotulos.first().is_some_and(|r| r.span == raiz.span))
    }

    fn chamada_metodo(
        &mut self,
        e: &Expr,
        objeto: &Expr,
        nome: &str,
        span_nome: Span,
        args: &[Arg],
    ) -> Tipo {
        let to = self.valor(objeto, None);
        let to = self.res(&to);
        if to.eh_aberto() {
            // despacho em tempo de execução: escolhe qualquer método com esse nome
            let alvo = sem_acentos(nome);
            match METODOS.iter().position(|m| sem_acentos(m.nome) == alvo) {
                Some(i) => {
                    self.a.metodos.insert(e.id, i as u32);
                }
                // função exportada por um módulo, chamada pelo objeto de `importar("nome")`
                None if self.exportado_por_modulo(nome) => {}
                // o começo da expressão já deu erro (`System.out.println`)
                None if self.raiz_com_erro(objeto) => {}
                None => {
                    let d =
                        Diagnostico::erro("E2009", format!("nenhum tipo tem o método `{nome}`"))
                            .em(span_nome, "método desconhecido");
                    self.erro(d);
                }
            }
            self.a
                .args
                .insert(e.id, (0..args.len()).map(FonteArg::Arg).collect());
            for a in args {
                // o tipo do parâmetro só se sabe ao rodar: vetores e
                // dicionários literais podem misturar tipos aqui
                let t = self.valor(&a.valor, Some(&Tipo::Qualquer));
                self.coagir(&a.valor, &t, &Tipo::Qualquer);
            }
            return Tipo::Qualquer;
        }
        if let Some(t) = self.chamada_metodo_poo(e, &to, objeto, nome, span_nome, args) {
            return t;
        }
        let rec = match receptor_de(&to) {
            Some(r) => r,
            None => {
                let mut d = Diagnostico::erro("E2009", format!("{to} não tem métodos"))
                    .em(objeto.span, format!("isto é {to}"));
                if let Tipo::Opcional(_) = to {
                    d = Diagnostico::erro("E2009", format!("o valor pode ser nulo ({to})"))
                        .em(objeto.span, format!("isto é {to}"))
                        .explicando(format!(
                            "antes de chamar `.{nome}()`, é preciso saber que o valor não é nulo"
                        ))
                        .sugerindo(format!(
                            "confira com `se x != nulo {{ ... }}`, use `x?.{nome}()` ou desembrulhe com `x!.{nome}()`"
                        ));
                }
                self.erro(d);
                for a in args {
                    self.valor(&a.valor, None);
                }
                return Tipo::Erro;
            }
        };
        let Some(idx) = metodo_por_nome(rec, nome) else {
            let opcoes: Vec<&str> = metodos_de(rec).map(|m| m.nome).collect();
            let mut d =
                Diagnostico::erro("E2009", format!("{} não tem o método `{nome}`", rec.nome()))
                    .em(span_nome, "método desconhecido");
            let do_gandr = gandr_sintaxe::estrangeiras::metodo_estrangeiro(nome)
                .filter(|g| opcoes.contains(g));
            if let Some(g) = do_gandr {
                d = d.sugerindo(format!("em Gandr este método se chama `{g}`"));
            } else if let Some(s) = mais_parecido(nome, opcoes.iter().copied()) {
                d = d.sugerindo(format!("você quis dizer `{s}`?"));
            } else {
                d = d.com_nota(format!("métodos de {}: {}", rec.nome(), opcoes.join(", ")));
            }
            self.erro(d);
            for a in args {
                self.valor(&a.valor, None);
            }
            return Tipo::Erro;
        };
        self.a.metodos.insert(e.id, idx as u32);
        self.conferir_metodo_paralelo(objeto, rec, nome);
        self.nivel_do_metodo_de_texto(rec, nome, span_nome);
        let sig = self.ctx.metodo_sig(idx);
        let mut ligados = HashMap::new();
        let g = |c: u8| BASE_GENERICO + (c - b'A') as u32;
        match &to {
            Tipo::Vetor(t) => {
                ligados.insert(g(b'T'), (**t).clone());
            }
            Tipo::Dicionario(k, v) => {
                ligados.insert(g(b'K'), (**k).clone());
                ligados.insert(g(b'V'), (**v).clone());
            }
            Tipo::Conjunto(t) => {
                ligados.insert(g(b'T'), (**t).clone());
            }
            _ => {}
        }
        // só com a chave, o dicionário guarda os próprios itens do vetor
        if let (Tipo::Vetor(t), "paraDicionario", [_]) = (&to, METODOS[idx].nome, args) {
            ligados.insert(g(b'V'), (**t).clone());
        }
        let inst = self.instanciar_sig(&sig, &mut ligados);
        let nome_completo = format!("{}.{}", rec.nome(), METODOS[idx].nome);
        let r = self.verificar_args(e, &inst, args, &nome_completo);
        if rec == Receptor::Vetor {
            self.conferir_faixa_metodo(objeto, METODOS[idx].nome, args);
        }
        if rec == Receptor::Dicionario && METODOS[idx].nome == "obter" && args.len() == 2 {
            // com valor para chave ausente, o resultado nunca é nulo
            if let Tipo::Opcional(t) = self.res(&r) {
                return *t;
            }
        }
        if matches!(METODOS[idx].nome, "somar" | "media" | "maximo" | "minimo") {
            self.resultado_real(e, &r);
            if let Tipo::Vetor(t) = &to {
                let t = self.res(t);
                let ok = if METODOS[idx].nome == "maximo" || METODOS[idx].nome == "minimo" {
                    t.eh_numerico() || matches!(t, Tipo::Texto | Tipo::Caractere) || t.eh_aberto()
                } else {
                    t.eh_numerico() || t.eh_aberto()
                };
                if !ok {
                    let d = Diagnostico::erro(
                        "E2009",
                        format!("`{}` não funciona com vetores de {t}", METODOS[idx].nome),
                    )
                    .em(span_nome, "aqui");
                    self.erro(d);
                }
            }
        }
        r
    }

    /// Confere os argumentos contra a assinatura e registra a ordem deles.
    fn verificar_args(
        &mut self,
        e: &Expr,
        sig: &Assinatura,
        args: &[Arg],
        nome_funcao: &str,
    ) -> Tipo {
        // `leia(a, b)`, do VisuAlg e do Portugol
        let nomes: Vec<&str> = args
            .iter()
            .filter_map(|a| match &a.valor.tipo {
                ExprK::Nome(n) => Some(n.as_str()),
                _ => None,
            })
            .collect();
        if nome_funcao == "leia" && args.len() > 1 && nomes.len() == args.len() {
            for n in &nomes {
                self.marcar_usada(n);
            }
            let cada: Vec<String> = nomes
                .iter()
                .take(3)
                .map(|n| format!("{n} = leia.inteiro();"))
                .collect();
            let d = Diagnostico::erro("E2006", "o `leia` lê um valor por vez")
                .em(
                    args[0].valor.span.juntar(args[args.len() - 1].valor.span),
                    "o valor não vai para dentro destas variáveis",
                )
                .sugerindo(format!(
                    "o `leia` devolve o que foi digitado: `{}`",
                    cada.join(" ")
                ));
            self.erro(d);
            return Tipo::Texto;
        }
        let mut ordem: Vec<Option<FonteArg>> = Vec::new();
        let mut extras: Vec<usize> = Vec::new();
        let n = sig.params.len();
        let mut visto_nomeado = false;
        let mut erro = false;
        let mut por_param: Vec<Option<usize>> = vec![None; n];
        let mut posicional = 0usize;
        let mut espalho: Option<usize> = None;
        for (i, a) in args.iter().enumerate() {
            if let Some(ret) = a.espalhar {
                if visto_nomeado {
                    let d = Diagnostico::erro(
                        "E2007",
                        "argumento sem nome depois de argumento com nome",
                    )
                    .em(
                        ret.juntar(a.valor.span),
                        "a lista espalhada precisa vir antes dos que têm nome",
                    );
                    self.erro(d);
                    self.espalhos_tratados.insert(a.valor.id);
                    self.valor(&a.valor, None);
                    erro = true;
                    continue;
                }
                if !self.espalho_cabe(a, ret, sig, posicional, &extras, espalho, nome_funcao) {
                    erro = true;
                    continue;
                }
                espalho = Some(i);
                extras.push(i);
                continue;
            }
            if let (Some(k), None) = (espalho, &a.nome) {
                let d = Diagnostico::erro(
                    "E2007",
                    format!("argumento depois de `...{}`", nome_do_valor(&args[k].valor)),
                )
                .em(a.valor.span, "sobra depois da lista espalhada")
                .explicando("a lista espalhada preenche o parâmetro com `...` até o fim; o que vem depois só entra com nome");
                self.erro(d);
                self.valor(&a.valor, None);
                erro = true;
                continue;
            }
            match &a.nome {
                None => {
                    if visto_nomeado {
                        let d = Diagnostico::erro(
                            "E2007",
                            "argumento sem nome depois de argumento com nome",
                        )
                        .em(
                            a.valor.span,
                            "este argumento precisa vir antes dos que têm nome",
                        );
                        self.erro(d);
                        erro = true;
                        continue;
                    }
                    match sig.variadico {
                        Some(v) if posicional >= v => extras.push(i),
                        _ => {
                            if posicional < n {
                                por_param[posicional] = Some(i);
                                posicional += 1;
                            } else {
                                let d = Diagnostico::erro("E2006", format!("`{nome_funcao}` recebe no máximo {n} argumento{}, mas recebeu {}", if n == 1 { "" } else { "s" }, args.len()))
                                    .em(a.valor.span, "argumento a mais");
                                // `classe Conta { Conta(s: real) { ... } }`
                                let como_no_java = n == 0
                                    && self.ctx.classes.iter().any(|c| {
                                        c.nome == nome_funcao
                                            && c.metodos.iter().any(|m| m.nome == nome_funcao)
                                    });
                                let d = if como_no_java {
                                    d.explicando(format!("o método `{nome_funcao}` tem o nome da classe, mas não é o construtor"))
                                        .sugerindo("no Gandr o construtor se chama `construtor`: `construtor(saldo: real) { ... }`")
                                } else {
                                    d
                                };
                                self.erro(d);
                                erro = true;
                            }
                        }
                    }
                }
                Some((nome, span)) => {
                    visto_nomeado = true;
                    let alvo = sem_acentos(nome);
                    match sig.params.iter().position(|p| sem_acentos(&p.nome) == alvo) {
                        Some(p) if Some(p) == sig.variadico => {
                            let d = Diagnostico::erro("E2007", format!("`{nome}` recebe vários valores e não pode ser passado pelo nome")).em(*span, "aqui");
                            self.erro(d);
                            erro = true;
                        }
                        Some(p) if por_param[p].is_some() => {
                            let d = Diagnostico::erro(
                                "E2007",
                                format!("o parâmetro `{nome}` recebeu dois valores"),
                            )
                            .em(*span, "repetido");
                            self.erro(d);
                            erro = true;
                        }
                        Some(p) => por_param[p] = Some(i),
                        None => {
                            let mut d = Diagnostico::erro(
                                "E2007",
                                format!("`{nome_funcao}` não tem parâmetro chamado `{nome}`"),
                            )
                            .em(*span, "nome desconhecido");
                            let nomes: Vec<&str> = sig
                                .params
                                .iter()
                                .map(|p| p.nome.as_str())
                                .filter(|n| !n.starts_with('#'))
                                .collect();
                            if let Some(s) = mais_parecido(nome, nomes.iter().copied()) {
                                d = d.sugerindo(format!("você quis dizer `{s}`?"));
                            } else if !nomes.is_empty() {
                                d = d.com_nota(format!("parâmetros: {}", nomes.join(", ")));
                            }
                            self.erro(d);
                            erro = true;
                        }
                    }
                }
            }
        }
        // tipos
        // Funções anônimas por último: os outros argumentos fixam os tipos
        // genéricos que os parâmetros delas vão receber.
        for rodada in [false, true] {
            for (p, origem) in sig.params.iter().zip(por_param.iter()) {
                if let Some(i) = origem {
                    let lambda = matches!(args[*i].valor.tipo, ExprK::Lambda(_));
                    if lambda == rodada {
                        self.argumento(&args[*i].valor, &p.tipo, &p.nome, nome_funcao);
                        if let Some(f) = p.faixa {
                            self.conferir_constantes(&args[*i].valor, f);
                        }
                    }
                }
            }
        }
        if let Some(v) = sig.variadico {
            let tipo = sig.params[v].tipo.clone();
            let faixa = sig.params[v].faixa;
            for i in &extras {
                if Some(*i) == espalho {
                    let lista = Tipo::Vetor(Box::new(tipo.clone()));
                    self.argumento(&args[*i].valor, &lista, &sig.params[v].nome, nome_funcao);
                    continue;
                }
                self.argumento(&args[*i].valor, &tipo, &sig.params[v].nome, nome_funcao);
                if let Some(f) = faixa {
                    self.conferir_constantes(&args[*i].valor, f);
                }
            }
        }
        // faltando
        let faltando: Vec<&str> = sig
            .params
            .iter()
            .enumerate()
            .filter(|(i, p)| por_param[*i].is_none() && !p.opcional && Some(*i) != sig.variadico)
            .map(|(_, p)| p.nome.as_str())
            .collect();
        if !faltando.is_empty() && !erro {
            let lista = faltando
                .iter()
                .map(|n| {
                    if n.starts_with('#') {
                        "um valor".to_string()
                    } else {
                        format!("`{n}`")
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            let obrig = sig.params.iter().filter(|p| !p.opcional).count();
            let d = Diagnostico::erro(
                "E2006",
                format!(
                    "`{nome_funcao}` precisa de {obrig} argumento{}, mas recebeu {}",
                    if obrig == 1 { "" } else { "s" },
                    args.len()
                ),
            )
            .em(e.span, format!("falta {lista}"));
            self.erro(d);
        }
        if sig.variadico == Some(0)
            && !sig.params[0].opcional
            && extras.is_empty()
            && por_param[0].is_none()
            && nome_funcao != "escreva"
        {
            let d = Diagnostico::erro(
                "E2006",
                format!("`{nome_funcao}` precisa de pelo menos um argumento"),
            )
            .em(e.span, "sem argumentos");
            self.erro(d);
        }
        // ordem final
        match sig.variadico {
            Some(v) => {
                for (i, origem) in por_param.iter().enumerate().take(v) {
                    ordem.push(Some(origem.map(FonteArg::Arg).unwrap_or(FonteArg::Ausente)));
                    let _ = i;
                }
                if let Some(i) = por_param[v] {
                    ordem.push(Some(FonteArg::Arg(i)));
                }
                for i in &extras {
                    ordem.push(Some(FonteArg::Arg(*i)));
                }
                for origem in por_param.iter().skip(v + 1) {
                    ordem.push(Some(origem.map(FonteArg::Arg).unwrap_or(FonteArg::Ausente)));
                }
            }
            None => {
                for origem in &por_param {
                    ordem.push(Some(origem.map(FonteArg::Arg).unwrap_or(FonteArg::Ausente)));
                }
                // tira os ausentes do fim (a função completa sozinha)
                while matches!(ordem.last(), Some(Some(FonteArg::Ausente))) {
                    ordem.pop();
                }
            }
        }
        self.a
            .args
            .insert(e.id, ordem.into_iter().flatten().collect());
        sig.retorno.clone()
    }

    /// `f(...lista)`: confere se a lista espalhada cai inteira no parâmetro com `...`.
    #[allow(clippy::too_many_arguments)]
    fn espalho_cabe(
        &mut self,
        a: &Arg,
        ret: Span,
        sig: &Assinatura,
        posicional: usize,
        extras: &[usize],
        anterior: Option<usize>,
        nome_funcao: &str,
    ) -> bool {
        let lista = nome_do_valor(&a.valor);
        let falha = |d: Diagnostico| d.em(ret.juntar(a.valor.span), "aqui");
        let d = if a.nome.is_some() {
            Some(
                falha(Diagnostico::erro("E2007", "um argumento com nome não pode ser espalhado"))
                    .explicando("`...` passa os itens de uma lista para o parâmetro que recebe vários valores, que não tem nome na chamada"),
            )
        } else if anterior.is_some() {
            Some(falha(Diagnostico::erro(
                "E2007",
                "só uma lista pode ser espalhada por chamada",
            )))
        } else {
            match sig.variadico {
                None => {
                    let d = falha(Diagnostico::erro(
                        "E2007",
                        format!("`{nome_funcao}` não tem parâmetro com `...` para receber `...{lista}`"),
                    ))
                    .explicando("`...` numa chamada só serve para o parâmetro que recebe vários valores, como `funcao soma(...numeros: inteiro[])`");
                    let um_vetor = matches!(sig.params.as_slice(), [p] if matches!(self.res(&p.tipo), Tipo::Vetor(_)));
                    Some(if um_vetor {
                        d.sugerindo(format!(
                            "passe a lista sem as reticências: `{nome_funcao}({lista})`"
                        ))
                    } else {
                        let nomes: Vec<&str> = sig
                            .params
                            .iter()
                            .map(|p| p.nome.as_str())
                            .filter(|n| !n.starts_with('#'))
                            .collect();
                        if nomes.is_empty() {
                            d
                        } else {
                            d.com_nota(format!(
                                "`{nome_funcao}` recebe {}, um valor cada",
                                nomes.join(", ")
                            ))
                        }
                    })
                }
                Some(v) if posicional < v => {
                    let faltam: Vec<String> = sig.params[posicional..v]
                        .iter()
                        .map(|p| format!("`{}`", p.nome))
                        .collect();
                    Some(
                        falha(Diagnostico::erro(
                            "E2007",
                            format!("`...{lista}` chegou antes de {}", faltam.join(", ")),
                        ))
                        .explicando("a lista espalhada vai para o parâmetro com `...`; os parâmetros antes dele recebem um valor cada"),
                    )
                }
                Some(v) if !extras.is_empty() => {
                    let p = &sig.params[v].nome;
                    Some(
                        falha(Diagnostico::erro(
                            "E2007",
                            format!("`...{lista}` precisa receber `{p}` inteiro, sem valores soltos antes"),
                        ))
                        .explicando("como no `params` do C#, a lista espalhada toma o lugar de todos os valores do parâmetro com `...`")
                        .sugerindo(format!("junte antes numa lista só: `...[a, b].concatenar({lista})`")),
                    )
                }
                Some(_) => None,
            }
        };
        self.espalhos_tratados.insert(a.valor.id);
        match d {
            Some(d) => {
                self.erro(d);
                self.valor(&a.valor, None);
                false
            }
            None => true,
        }
    }

    /// Reticências que nenhuma assinatura aceitou (chamada de valor dinâmico,
    /// de módulo de fora, de objeto chamável...).
    fn conferir_espalhos(&mut self, args: &[Arg]) {
        for a in args {
            if let Some(ret) = a.espalhar {
                if !self.espalhos_tratados.remove(&a.valor.id) {
                    let d = Diagnostico::erro("E2007", "aqui não dá para espalhar uma lista")
                        .em(ret, "`...` sem parâmetro variádico para receber")
                        .explicando("`...lista` só vale numa chamada a função ou método cuja assinatura tem um parâmetro com `...`");
                    self.erro(d);
                }
            }
        }
    }

    fn argumento(&mut self, valor: &Expr, tipo: &Tipo, nome_param: &str, nome_funcao: &str) {
        let t = self.valor(valor, Some(tipo));
        if !self.atribuivel(&t, tipo) {
            let (tr, pr) = (self.res(&t), self.res(tipo));
            let quem = if nome_param.starts_with('#') {
                "o argumento".to_string()
            } else {
                format!("o parâmetro `{nome_param}`")
            };
            let mut d = Diagnostico::erro(
                "E2002",
                format!("{quem} de `{nome_funcao}` espera {pr}, mas recebeu {tr}"),
            )
            .em(valor.span, format!("isto é {tr}"));
            d = self.sugestao_conversao(d, &tr, &pr);
            if let (true, ExprK::Nome(n)) = (nome_funcao == "leia", &valor.tipo) {
                // `leia(n)`, como no VisuAlg
                let metodo = match tr {
                    Tipo::Real => "leia.real",
                    _ => "leia.inteiro",
                };
                d.mensagem = format!("o `leia` não guarda o valor em `{n}`");
                if let Some(r) = d.rotulos.first_mut() {
                    r.mensagem = "entre parênteses vai a pergunta, um texto".into();
                }
                d.sugestao = Some(format!(
                    "o `leia` devolve o que foi digitado: `{n} = {metodo}();`"
                ));
            }
            self.erro(d);
        } else {
            self.coagir(valor, &t, tipo);
        }
    }
}

fn aritmetica(a: &Tipo, b: &Tipo) -> Tipo {
    match (a, b) {
        (Tipo::Inteiro, Tipo::Inteiro) => Tipo::Inteiro,
        (Tipo::Real, _) | (_, Tipo::Real) => Tipo::Real,
        _ => Tipo::Qualquer,
    }
}

fn op_un_simbolo(op: OpUn) -> &'static str {
    match op {
        OpUn::Neg => "-",
        OpUn::Pos => "+",
        OpUn::Nao => "nao",
        OpUn::BitNao => "~",
    }
}

fn nome_alvo(a: &Alvo) -> String {
    match a {
        Alvo::Nome(d) => d.nome.clone(),
        Alvo::Tupla(..) | Alvo::Vetor { .. } | Alvo::Registro(..) => "x".into(),
    }
}

thread_local! {
    /// Trechos de `escolha` sobre enumeração que cobrem todas as variantes.
    static EXAUSTIVOS: std::cell::RefCell<HashSet<u32>> = Default::default();
}

/// Cada `verificar` começa com as marcas vazias e devolve as de quem o chamou ao terminar. Sem isso, uma
/// verificação herdava as marcas da anterior na mesma thread (o editor web verifica um programa atrás do
/// outro): um `escolha` completo num programa fazia outro, na mesma posição, parecer completo.
struct MarcasIsoladas {
    exaustivos: HashSet<u32>,
    nunca: HashSet<Id>,
}

impl MarcasIsoladas {
    fn novas() -> Self {
        MarcasIsoladas {
            exaustivos: EXAUSTIVOS.with(|e| std::mem::take(&mut *e.borrow_mut())),
            nunca: apelidos::trocar_chamadas_nunca(HashSet::new()),
        }
    }
}

impl Drop for MarcasIsoladas {
    fn drop(&mut self) {
        let exaustivos = std::mem::take(&mut self.exaustivos);
        EXAUSTIVOS.with(|e| *e.borrow_mut() = exaustivos);
        apelidos::trocar_chamadas_nunca(std::mem::take(&mut self.nunca));
    }
}

fn marcar_exaustivo(span: Span) {
    EXAUSTIVOS.with(|e| e.borrow_mut().insert(span.inicio));
}

/// Todo caminho do bloco termina em `retorna`?
fn termina(instrs: &[Instr]) -> bool {
    instrs.iter().any(|i| match &i.tipo {
        InstrK::Retorna(_) | InstrK::Falhar(_) => true,
        InstrK::Expr(e) => apelidos::chama_nunca(e),
        InstrK::Escolha {
            casos,
            padrao: None,
            ..
        } => {
            EXAUSTIVOS.with(|e| e.borrow().contains(&i.span.inicio))
                && casos.iter().all(|c| termina(&c.corpo.instrucoes))
        }
        InstrK::Tente {
            corpo,
            pegues,
            senao,
            finalmente,
        } => {
            finalmente.as_ref().is_some_and(|f| termina(&f.instrucoes))
                || ((termina(&corpo.instrucoes)
                    || senao.as_ref().is_some_and(|s| termina(&s.instrucoes)))
                    && pegues.iter().all(|p| termina(&p.corpo.instrucoes)))
        }
        InstrK::Tendo { corpo, .. } => termina(&corpo.instrucoes),
        InstrK::Se {
            entao,
            senao: Some(s),
            ..
        } => termina(&entao.instrucoes) && termina(std::slice::from_ref(s)),
        InstrK::Bloco(b) => termina(&b.instrucoes),
        InstrK::Escolha {
            casos,
            padrao: Some(p),
            ..
        } => casos.iter().all(|c| termina(&c.corpo.instrucoes)) && termina(&p.instrucoes),
        InstrK::Enquanto { cond, corpo, .. } => {
            matches!(cond.tipo, ExprK::Logico(true)) && !tem_sustar(&corpo.instrucoes)
        }
        InstrK::Fazer { corpo, cond, .. } => {
            termina(&corpo.instrucoes)
                || (matches!(cond.tipo, ExprK::Logico(true)) && !tem_sustar(&corpo.instrucoes))
        }
        InstrK::Repita { corpo, .. } => termina(&corpo.instrucoes),
        _ => false,
    })
}

fn tem_sustar(instrs: &[Instr]) -> bool {
    instrs.iter().any(|i| match &i.tipo {
        InstrK::Sustar(_) | InstrK::SustarValor { .. } => true,
        InstrK::Se { entao, senao, .. } => {
            tem_sustar(&entao.instrucoes)
                || senao
                    .as_ref()
                    .is_some_and(|s| tem_sustar(std::slice::from_ref(s)))
        }
        InstrK::Bloco(b) => tem_sustar(&b.instrucoes),
        InstrK::Escolha { casos, padrao, .. } => {
            casos.iter().any(|c| tem_sustar(&c.corpo.instrucoes))
                || padrao.as_ref().is_some_and(|p| tem_sustar(&p.instrucoes))
        }
        // sustar dentro de laço interno sem rótulo para nele
        InstrK::Enquanto { corpo, .. }
        | InstrK::Fazer { corpo, .. }
        | InstrK::Repita { corpo, .. }
        | InstrK::ParaNumerico { corpo, .. }
        | InstrK::ParaCada { corpo, .. }
        | InstrK::ParaC { corpo, .. } => tem_sustar_rotulado(&corpo.instrucoes),
        _ => false,
    })
}

fn tem_sustar_rotulado(instrs: &[Instr]) -> bool {
    instrs.iter().any(|i| match &i.tipo {
        InstrK::Sustar(Some(_))
        | InstrK::SustarValor {
            rotulo: Some(_), ..
        } => true,
        InstrK::Se { entao, senao, .. } => {
            tem_sustar_rotulado(&entao.instrucoes)
                || senao
                    .as_ref()
                    .is_some_and(|s| tem_sustar_rotulado(std::slice::from_ref(s)))
        }
        InstrK::Bloco(b) => tem_sustar_rotulado(&b.instrucoes),
        _ => false,
    })
}

/// `<`, `<=`, `>` e `>=` valem entre números, textos, caracteres, lógicos e tuplas
/// (comparadas elemento a elemento, como no dicionário).
fn ordenaveis(a: &Tipo, b: &Tipo) -> bool {
    match (a, b) {
        (a, b) if a.eh_numerico() && b.eh_numerico() => true,
        (a, b) if exatos::comparaveis(a, b) => true,
        (Tipo::Texto, Tipo::Texto)
        | (Tipo::Caractere, Tipo::Caractere)
        | (Tipo::Logico, Tipo::Logico) => true,
        (Tipo::Tupla(x), Tipo::Tupla(y)) => {
            x.len() == y.len()
                && x.iter()
                    .zip(y)
                    .all(|(p, q)| ordenaveis(p, q) || p.eh_aberto() || q.eh_aberto())
        }
        _ => false,
    }
}

/// Valor de um literal inteiro, aceitando o menos unário (`-1`).
fn inteiro_literal(e: &Expr) -> Option<i64> {
    match &e.tipo {
        ExprK::Inteiro(n) => Some(*n),
        ExprK::Unaria(OpUn::Neg, x) => inteiro_literal(x).and_then(i64::checked_neg),
        _ => None,
    }
}

/// Posições de uma fatia com limites conhecidos, nas mesmas regras da VM.
fn posicoes_fatia(n: i64, inicio: Option<i64>, fim: Option<i64>, passo: i64) -> Vec<usize> {
    let ajustar = |p: i64, baixo: i64, alto: i64| {
        let p = if p < 0 { p.saturating_add(n) } else { p };
        p.clamp(baixo, alto)
    };
    let mut saida = Vec::new();
    if passo > 0 {
        let (mut k, j) = (
            inicio.map_or(0, |p| ajustar(p, 0, n)),
            fim.map_or(n, |p| ajustar(p, 0, n)),
        );
        while k < j {
            saida.push(k as usize);
            k = k.saturating_add(passo);
        }
    } else {
        let mut k = inicio.map_or(n - 1, |p| ajustar(p, -1, n - 1));
        let j = fim.map_or(-1, |p| ajustar(p, -1, n - 1));
        while k > j {
            saida.push(k as usize);
            k = k.saturating_add(passo);
        }
    }
    saida
}

#[cfg(test)]
mod testes_assinaturas {
    use super::*;

    /// As assinaturas agora são lidas só quando usadas: este teste lê todas,
    /// como a partida fazia, para que uma assinatura errada não passe.
    #[test]
    fn todas_as_assinaturas_da_biblioteca_sao_validas() {
        let ctx = Contexto::new();
        for i in 0..NATIVAS.len() {
            ctx.nativa(i);
        }
        for i in 0..METODOS.len() {
            ctx.metodo_sig(i);
        }
    }
}
