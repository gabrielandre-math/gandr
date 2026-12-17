//! Modelo do diagrama de classes, tirado da árvore sintática, e as saídas em
//! Mermaid e PlantUML.

use crate::texto::{expr, ident, tipo};
use gandr_sintaxe::ast::*;
use std::collections::{HashMap, HashSet};

/// Caixa do diagrama: uma classe do programa ou um tipo de fora citado como
/// pai ou interface (`Erro`, `Comparável<Dinheiro>`).
#[derive(Debug, Clone)]
pub struct ClasseM {
    /// Chave única (nome da classe, ou o tipo de fora escrito por inteiro).
    pub chave: String,
    /// Nome mostrado, com os parâmetros de tipo: `Pilha<T>`.
    pub titulo: String,
    pub estereotipo: Option<&'static str>,
    pub tipo: TipoClasse,
    pub abstrata: bool,
    /// Tipo que não foi declarado no programa.
    pub externa: bool,
    pub campos: Vec<MembroM>,
    pub metodos: Vec<MembroM>,
}

#[derive(Debug, Clone)]
pub struct MembroM {
    pub visibilidade: char,
    /// Texto sem o sinal de visibilidade: `saldo: Dinheiro`, `sacar(valor: Dinheiro): vazio`.
    pub texto: String,
    /// Partes do método em separado, para o Mermaid (que escreve o retorno à parte).
    pub nome_e_params: Option<(String, Option<String>)>,
    pub estatico: bool,
    pub abstrato: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoRelacao {
    Heranca,
    Implementacao,
    Mescla,
    Composicao,
    Agregacao,
    Associacao,
    /// Classe declarada dentro de outra: `de` é a de fora, `para` a de dentro.
    Aninhamento,
}

impl TipoRelacao {
    pub fn generalizacao(self) -> bool {
        matches!(
            self,
            TipoRelacao::Heranca | TipoRelacao::Implementacao | TipoRelacao::Mescla
        )
    }
}

/// Relação entre duas caixas. Nas generalizações, `de` é a filha e `para` a
/// mãe; nas outras, `de` é o todo (dono do campo) e `para` a parte.
#[derive(Debug, Clone)]
pub struct Relacao {
    pub de: usize,
    pub para: usize,
    pub tipo: TipoRelacao,
    pub rotulo: Option<String>,
    pub multiplicidade: Option<&'static str>,
}

#[derive(Debug, Default)]
pub struct Modelo {
    pub classes: Vec<ClasseM>,
    pub relacoes: Vec<Relacao>,
}

/// Todas as declarações de classe do programa, também as exportadas.
fn declaracoes(programa: &Programa) -> Vec<&Classe> {
    fn visitar<'a>(i: &'a Instr, v: &mut Vec<&'a Classe>) {
        match &i.tipo {
            InstrK::Classe(c) => v.push(c),
            InstrK::Exportar(dentro) => visitar(dentro, v),
            _ => {}
        }
    }
    let mut v = Vec::new();
    for i in &programa.instrucoes {
        visitar(i, &mut v);
    }
    v
}

fn sinal(v: Visibilidade) -> char {
    match v {
        Visibilidade::Publico => '+',
        Visibilidade::Protegido => '#',
        Visibilidade::Privado => '-',
    }
}

fn titulo_classe(c: &Classe) -> String {
    let base = if c.tipo == TipoClasse::Extensao {
        c.alvo
            .as_ref()
            .map(tipo)
            .unwrap_or_else(|| c.nome.nome.clone())
    } else {
        c.nome.nome.clone()
    };
    if c.genericos.is_empty() {
        base
    } else {
        let g: Vec<String> = c
            .genericos
            .iter()
            .map(|g| {
                if g.restricoes.is_empty() {
                    g.nome.clone()
                } else {
                    let r: Vec<String> = g.restricoes.iter().map(tipo).collect();
                    format!("{}: {}", g.nome, r.join(" + "))
                }
            })
            .collect();
        format!("{base}<{}>", g.join(", "))
    }
}

fn estereotipo(c: &Classe) -> Option<&'static str> {
    match c.tipo {
        TipoClasse::Classe if c.abstrata => Some("abstrata"),
        TipoClasse::Classe if c.estatica => Some("estática"),
        TipoClasse::Classe => None,
        TipoClasse::Interface => Some("interface"),
        TipoClasse::Registro => Some("registro"),
        TipoClasse::Enumeracao => Some("enumeração"),
        TipoClasse::Mescla => Some("mescla"),
        TipoClasse::Extensao => Some("extensão"),
    }
}

fn params(f: &Funcao, estatico: bool) -> String {
    let pular = usize::from(!estatico && f.params.first().is_some_and(|p| p.decl.nome == "isto"));
    let v: Vec<String> = f.params[pular..]
        .iter()
        .map(|p| {
            let mut s = p.decl.nome.clone();
            if let Some(t) = &p.tipo {
                s.push_str(&format!(": {}", tipo(t)));
            }
            if let Some(d) = &p.padrao {
                s.push_str(&format!(" = {}", expr(d)));
            }
            s
        })
        .collect();
    v.join(", ")
}

fn membros(c: &Classe) -> (Vec<MembroM>, Vec<MembroM>) {
    let mut campos = Vec::new();
    let mut metodos = Vec::new();
    for v in &c.variantes {
        let texto = if v.campos.is_empty() {
            v.nome.nome.clone()
        } else {
            let p: Vec<String> = v
                .campos
                .iter()
                .map(|(d, t)| format!("{}: {}", d.nome, tipo(t)))
                .collect();
            format!("{}({})", v.nome.nome, p.join(", "))
        };
        campos.push(MembroM {
            visibilidade: ' ',
            texto,
            nome_e_params: None,
            estatico: false,
            abstrato: false,
        });
    }
    for m in &c.membros {
        let vis = sinal(m.visibilidade);
        match &m.k {
            MembroK::Campo {
                decl,
                tipo: t,
                valor,
                constante,
            } => {
                let mut texto = String::new();
                if *constante && m.acessores.is_none() {
                    texto.push_str("const ");
                }
                texto.push_str(&decl.nome);
                if let Some(t) = t
                    .as_ref()
                    .map(tipo)
                    .or_else(|| valor.as_ref().and_then(tipo_do_valor))
                {
                    texto.push_str(&format!(": {t}"));
                }
                // propriedade automática: quem pode mudar fica escrito
                if let Some(a) = &m.acessores {
                    texto.push_str(match a.definir {
                        None => " {obter}",
                        Some(Visibilidade::Publico) => " {obter, definir}",
                        Some(Visibilidade::Protegido) => " {obter, definir protegido}",
                        Some(Visibilidade::Privado) => " {obter, definir privado}",
                    });
                }
                campos.push(MembroM {
                    visibilidade: vis,
                    texto,
                    nome_e_params: None,
                    estatico: m.estatico,
                    abstrato: false,
                });
            }
            MembroK::Metodo {
                tipo: tm,
                funcao,
                sem_corpo,
            } => {
                let nome = funcao
                    .nome
                    .as_ref()
                    .map(|d| d.nome.clone())
                    .unwrap_or_default();
                let ret = funcao.retorno.as_ref().map(tipo);
                let abstrato = m.abstrato || (c.tipo == TipoClasse::Interface && *sem_corpo);
                let (texto, partes) = match tm {
                    TipoMetodo::Obter | TipoMetodo::Definir => {
                        let palavra = if *tm == TipoMetodo::Obter {
                            "obter"
                        } else {
                            "definir"
                        };
                        let t = ret.clone().or_else(|| {
                            funcao.params.last().and_then(|p| p.tipo.as_ref()).map(tipo)
                        });
                        let mut s = format!("{palavra} {nome}");
                        if let Some(t) = t {
                            s.push_str(&format!(": {t}"));
                        }
                        (s, None)
                    }
                    _ => {
                        let cabeca = match tm {
                            TipoMetodo::Operador if !nome.starts_with("operador") => {
                                format!("operador {nome}")
                            }
                            _ => nome.clone(),
                        };
                        let np = format!("{cabeca}({})", params(funcao, m.estatico));
                        let s = match &ret {
                            Some(r) => format!("{np}: {r}"),
                            None => np.clone(),
                        };
                        (s, Some((np, ret.clone())))
                    }
                };
                metodos.push(MembroM {
                    visibilidade: vis,
                    texto,
                    nome_e_params: partes,
                    estatico: m.estatico,
                    abstrato,
                });
            }
        }
    }
    (campos, metodos)
}

/// Tipo de um campo sem anotação, quando o valor inicial deixa claro.
fn tipo_do_valor(e: &Expr) -> Option<String> {
    match &e.tipo {
        ExprK::Inteiro(_) => Some("inteiro".into()),
        ExprK::Real(_) => Some("real".into()),
        ExprK::Texto(_) | ExprK::Interpolacao(_) => Some("texto".into()),
        ExprK::Logico(_) => Some("logico".into()),
        ExprK::Caractere(_) => Some("caractere".into()),
        ExprK::Novo { classe, tipos, .. } => {
            if tipos.is_empty() {
                Some(classe.clone())
            } else {
                let v: Vec<String> = tipos.iter().map(tipo).collect();
                Some(format!("{classe}<{}>", v.join(", ")))
            }
        }
        ExprK::Chamada { funcao, .. } => match &funcao.tipo {
            ExprK::Nome(n) if n.starts_with(|c: char| c.is_uppercase()) => Some(n.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// Classe do programa citada por um tipo, com a multiplicidade.
fn alvo_do_tipo(
    t: &TipoAst,
    nomes: &HashMap<String, usize>,
    mult: &'static str,
) -> Option<(usize, &'static str)> {
    match t {
        TipoAst::Nome {
            nome, argumentos, ..
        } => {
            if let Some(&i) = nomes.get(nome) {
                return Some((i, mult));
            }
            // coleção genérica: o último argumento que for classe do programa
            // (num dicionário, o valor)
            argumentos
                .iter()
                .rev()
                .find_map(|a| alvo_do_tipo(a, nomes, "*"))
        }
        TipoAst::Vetor(t, _) => alvo_do_tipo(t, nomes, "*"),
        TipoAst::Opcional(t, _) => alvo_do_tipo(t, nomes, if mult == "1" { "0..1" } else { mult }),
        TipoAst::Tupla(..) | TipoAst::Funcao(..) => None,
    }
}

/// O valor cria um objeto novo (`novo X()` ou `X(...)` de um registro).
fn cria_objeto(e: &Expr, alvo: &str) -> bool {
    match &e.tipo {
        ExprK::Novo { classe, .. } => classe == alvo,
        ExprK::Chamada { funcao, .. } => matches!(&funcao.tipo, ExprK::Nome(n) if n == alvo),
        ExprK::Vetor(v) => v.iter().any(|x| cria_objeto(x, alvo)),
        _ => false,
    }
}

/// O que o construtor guarda em cada campo: `isto.campo = valor`.
fn atribuicoes_do_construtor(c: &Classe) -> HashMap<String, Vec<(Expr, bool)>> {
    let mut r: HashMap<String, Vec<(Expr, bool)>> = HashMap::new();
    for m in &c.membros {
        if let MembroK::Metodo {
            tipo: TipoMetodo::Construtor,
            funcao,
            ..
        } = &m.k
        {
            let params: HashSet<&str> =
                funcao.params.iter().map(|p| p.decl.nome.as_str()).collect();
            if let CorpoFuncao::Bloco(b) = &funcao.corpo {
                coletar_atribuicoes(&b.instrucoes, &params, &mut r);
            }
        }
    }
    r
}

fn coletar_atribuicoes(
    instrs: &[Instr],
    params: &HashSet<&str>,
    r: &mut HashMap<String, Vec<(Expr, bool)>>,
) {
    for i in instrs {
        match &i.tipo {
            InstrK::Atribuicao {
                alvo,
                valor,
                op: None,
                ..
            } => {
                if let ExprK::Membro { objeto, nome, .. } = &alvo.tipo {
                    if matches!(&objeto.tipo, ExprK::Nome(n) if n == "isto") {
                        let de_param =
                            matches!(&valor.tipo, ExprK::Nome(n) if params.contains(n.as_str()));
                        r.entry(nome.clone())
                            .or_default()
                            .push((valor.clone(), de_param));
                    }
                }
            }
            InstrK::Se { entao, senao, .. } => {
                coletar_atribuicoes(&entao.instrucoes, params, r);
                if let Some(s) = senao {
                    coletar_atribuicoes(std::slice::from_ref(s), params, r);
                }
            }
            InstrK::Bloco(b) => coletar_atribuicoes(&b.instrucoes, params, r),
            _ => {}
        }
    }
}

impl Modelo {
    pub fn de(programa: &Programa) -> Modelo {
        let decls = declaracoes(programa);
        let mut m = Modelo::default();
        let mut nomes: HashMap<String, usize> = HashMap::new();
        for c in &decls {
            let (campos, metodos) = membros(c);
            let chave = if c.tipo == TipoClasse::Extensao {
                format!("extensão {}", titulo_classe(c))
            } else {
                c.nome.nome.clone()
            };
            if c.tipo != TipoClasse::Extensao {
                nomes.insert(c.nome.nome.clone(), m.classes.len());
            }
            m.classes.push(ClasseM {
                chave,
                titulo: titulo_classe(c),
                estereotipo: estereotipo(c),
                tipo: c.tipo,
                abstrata: c.abstrata,
                externa: false,
                campos,
                metodos,
            });
        }

        // generalizações (com caixas para os tipos de fora)
        for (i, c) in decls.iter().enumerate() {
            let ligar = |m: &mut Modelo, t: &TipoAst, rel: TipoRelacao| {
                let nome_base = match t {
                    TipoAst::Nome { nome, .. } => nome.clone(),
                    _ => tipo(t),
                };
                let para = match nomes.get(&nome_base) {
                    Some(&j) => j,
                    None => {
                        let chave = tipo(t);
                        match m.classes.iter().position(|k| k.chave == chave) {
                            Some(j) => j,
                            None => {
                                let interface = rel == TipoRelacao::Implementacao;
                                m.classes.push(ClasseM {
                                    chave: chave.clone(),
                                    titulo: chave,
                                    estereotipo: match rel {
                                        TipoRelacao::Implementacao => Some("interface"),
                                        TipoRelacao::Mescla => Some("mescla"),
                                        _ => None,
                                    },
                                    tipo: if interface {
                                        TipoClasse::Interface
                                    } else {
                                        TipoClasse::Classe
                                    },
                                    abstrata: false,
                                    externa: true,
                                    campos: Vec::new(),
                                    metodos: Vec::new(),
                                });
                                m.classes.len() - 1
                            }
                        }
                    }
                };
                m.relacoes.push(Relacao {
                    de: i,
                    para,
                    tipo: rel,
                    rotulo: None,
                    multiplicidade: None,
                });
            };
            if let Some(p) = &c.pai {
                // uma interface que "herda" outra continua sendo generalização
                ligar(&mut m, p, TipoRelacao::Heranca);
            }
            for t in &c.interfaces {
                let rel = if c.tipo == TipoClasse::Interface {
                    TipoRelacao::Heranca
                } else {
                    TipoRelacao::Implementacao
                };
                ligar(&mut m, t, rel);
            }
            for t in &c.mesclas {
                ligar(&mut m, t, TipoRelacao::Mescla);
            }
        }

        // aninhamento: a de fora contém a de dentro
        for (i, c) in decls.iter().enumerate() {
            if let Some(&dona) = c.externa.as_ref().and_then(|e| nomes.get(e)) {
                m.relacoes.push(Relacao {
                    de: dona,
                    para: i,
                    tipo: TipoRelacao::Aninhamento,
                    rotulo: None,
                    multiplicidade: None,
                });
            }
        }

        // composição, agregação e associação pelos campos
        for (i, c) in decls.iter().enumerate() {
            let atrib = atribuicoes_do_construtor(c);
            let mut vistos: HashSet<(usize, String)> = HashSet::new();
            let campos = c.membros.iter().filter_map(|mb| match &mb.k {
                MembroK::Campo {
                    decl,
                    tipo: t,
                    valor,
                    ..
                } => Some((decl, t.clone(), valor.as_ref())),
                _ => None,
            });
            let variantes = c
                .variantes
                .iter()
                .flat_map(|v| v.campos.iter().map(|(d, t)| (d, Some(t.clone()), None)));
            for (decl, t, valor) in campos.chain(variantes) {
                let t = match t {
                    Some(t) => t,
                    None => match valor.and_then(tipo_do_valor) {
                        Some(nome) => TipoAst::Nome {
                            nome,
                            argumentos: Vec::new(),
                            span: decl.span,
                        },
                        None => continue,
                    },
                };
                let Some((j, mult)) = alvo_do_tipo(&t, &nomes, "1") else {
                    continue;
                };
                if !vistos.insert((j, decl.nome.clone())) {
                    continue;
                }
                let parte = &m.classes[j];
                let nome_parte = decls[j].nome.nome.as_str();
                let atribuidos = atrib.get(&decl.nome);
                let criado = valor.is_some_and(|v| cria_objeto(v, nome_parte))
                    || atribuidos
                        .is_some_and(|v| v.iter().any(|(e, _)| cria_objeto(e, nome_parte)));
                let recebido = atribuidos.is_some_and(|v| v.iter().any(|(_, p)| *p));
                let tipo_rel =
                    if matches!(parte.tipo, TipoClasse::Registro | TipoClasse::Enumeracao)
                        || c.tipo == TipoClasse::Enumeracao
                        || criado
                    {
                        TipoRelacao::Composicao
                    } else if recebido || mult == "*" {
                        TipoRelacao::Agregacao
                    } else {
                        TipoRelacao::Associacao
                    };
                m.relacoes.push(Relacao {
                    de: i,
                    para: j,
                    tipo: tipo_rel,
                    rotulo: Some(decl.nome.clone()),
                    multiplicidade: Some(mult),
                });
            }
        }
        m
    }

    /// Identificadores ASCII únicos para cada caixa.
    pub fn ids(&self) -> Vec<String> {
        let mut usados: HashMap<String, usize> = HashMap::new();
        self.classes
            .iter()
            .map(|c| {
                let base = ident(&c.chave);
                let n = usados.entry(base.clone()).or_insert(0);
                *n += 1;
                if *n == 1 {
                    base
                } else {
                    format!("{base}_{n}")
                }
            })
            .collect()
    }
}

// ---------------------------------------------------------------- Mermaid

/// Texto para dentro de um diagrama de classes do Mermaid: os sinais de
/// genérico viram `~`, como o Mermaid pede.
fn mermaid_membro(s: &str) -> String {
    s.replace(['<', '>'], "~")
        .replace('"', "'")
        .replace('{', "[")
        .replace('}', "]")
}

fn mermaid_rotulo(s: &str) -> String {
    s.replace('"', "#quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn mermaid(m: &Modelo) -> String {
    let ids = m.ids();
    let mut s = String::from("classDiagram\n");
    for (c, id) in m.classes.iter().zip(&ids) {
        s.push_str(&format!(
            "    class {id}[\"{}\"]",
            mermaid_rotulo(&c.titulo)
        ));
        let corpo = c.estereotipo.is_some() || !c.campos.is_empty() || !c.metodos.is_empty();
        if !corpo {
            s.push('\n');
            continue;
        }
        s.push_str(" {\n");
        if let Some(e) = c.estereotipo {
            s.push_str(&format!("        <<{e}>>\n"));
        }
        for f in &c.campos {
            let vis = if f.visibilidade == ' ' {
                String::new()
            } else {
                f.visibilidade.to_string()
            };
            s.push_str(&format!(
                "        {vis}{}{}\n",
                mermaid_membro(&f.texto),
                if f.estatico { "$" } else { "" }
            ));
        }
        for f in &c.metodos {
            let corpo = match &f.nome_e_params {
                Some((np, ret)) => match ret {
                    Some(r) => format!("{} {}", mermaid_membro(np), mermaid_membro(r)),
                    None => mermaid_membro(np),
                },
                // acessores aparecem como atributos
                None => mermaid_membro(&f.texto),
            };
            let marca = if f.abstrato {
                "*"
            } else if f.estatico {
                "$"
            } else {
                ""
            };
            s.push_str(&format!("        {}{corpo}{marca}\n", f.visibilidade));
        }
        s.push_str("    }\n");
    }
    for r in &m.relacoes {
        let (a, b) = (&ids[r.de], &ids[r.para]);
        let linha = match r.tipo {
            TipoRelacao::Heranca => format!("{b} <|-- {a}"),
            TipoRelacao::Implementacao => format!("{b} <|.. {a}"),
            TipoRelacao::Mescla => format!("{a} ..> {b} : «mescla»"),
            // o Mermaid não tem a âncora de aninhamento: linha com o nome
            TipoRelacao::Aninhamento => format!("{a} -- {b} : «aninhada»"),
            TipoRelacao::Composicao | TipoRelacao::Agregacao | TipoRelacao::Associacao => {
                let seta = match r.tipo {
                    TipoRelacao::Composicao => "*--",
                    TipoRelacao::Agregacao => "o--",
                    _ => "-->",
                };
                let mult = r.multiplicidade.unwrap_or("1");
                let rot = r.rotulo.as_deref().unwrap_or("");
                format!("{a} {seta} \"{mult}\" {b} : {}", mermaid_membro(rot))
            }
        };
        s.push_str(&format!("    {linha}\n"));
    }
    s
}

// ---------------------------------------------------------------- PlantUML

fn plantuml_texto(s: &str) -> String {
    s.replace('"', "'")
}

pub fn plantuml(m: &Modelo) -> String {
    let ids = m.ids();
    let mut s = String::from(
        "@startuml\n\
         skinparam backgroundColor #f4f2ee\n\
         skinparam defaultFontName Onest\n\
         skinparam classBackgroundColor #ffffff\n\
         skinparam classBorderColor #161614\n\
         skinparam classFontColor #161614\n\
         skinparam arrowColor #161614\n\
         skinparam stereotypeCBackgroundColor #1f9e66\n\
         hide empty members\n",
    );
    for (c, id) in m.classes.iter().zip(&ids) {
        let palavra = match c.tipo {
            TipoClasse::Interface => "interface",
            TipoClasse::Enumeracao => "enum",
            _ if c.abstrata => "abstract class",
            _ => "class",
        };
        // o estereótipo só aparece quando a palavra-chave não diz tudo
        let estereo = match c.estereotipo {
            Some("interface") | Some("abstrata") | None => String::new(),
            Some("enumeração") => String::new(),
            Some(e) => format!(" <<{e}>>"),
        };
        s.push_str(&format!(
            "{palavra} \"{}\" as {id}{estereo}",
            plantuml_texto(&c.titulo)
        ));
        if c.campos.is_empty() && c.metodos.is_empty() {
            s.push('\n');
            continue;
        }
        s.push_str(" {\n");
        for f in c.campos.iter().chain(&c.metodos) {
            let mut linha = String::from("  ");
            if f.estatico {
                linha.push_str("{static} ");
            }
            if f.abstrato {
                linha.push_str("{abstract} ");
            }
            if f.visibilidade != ' ' {
                linha.push(f.visibilidade);
            }
            linha.push_str(&plantuml_texto(&f.texto));
            s.push_str(&linha);
            s.push('\n');
        }
        s.push_str("}\n");
    }
    for r in &m.relacoes {
        let (a, b) = (&ids[r.de], &ids[r.para]);
        let linha = match r.tipo {
            TipoRelacao::Heranca => format!("{b} <|-- {a}"),
            TipoRelacao::Implementacao => format!("{b} <|.. {a}"),
            TipoRelacao::Mescla => format!("{a} ..> {b} : <<mescla>>"),
            TipoRelacao::Aninhamento => format!("{a} +-- {b}"),
            _ => {
                let seta = match r.tipo {
                    TipoRelacao::Composicao => "*--",
                    TipoRelacao::Agregacao => "o--",
                    _ => "-->",
                };
                let mult = r.multiplicidade.unwrap_or("1");
                let rot = r.rotulo.as_deref().unwrap_or("");
                format!("{a} {seta} \"{mult}\" {b} : {}", plantuml_texto(rot))
            }
        };
        s.push_str(&linha);
        s.push('\n');
    }
    s.push_str("@enduml\n");
    s
}
