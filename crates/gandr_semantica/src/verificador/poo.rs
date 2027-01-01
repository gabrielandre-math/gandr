//! Verificação de classes, interfaces, registros, enumerações, mesclas,
//! extensões, genéricos, módulos, decoradores e exceções.
//!
//! As classes viram globais. A verificação tem duas passagens: a primeira
//! registra os nomes (para que uma classe possa citar outra declarada mais
//! abaixo) e a segunda monta os membros, na ordem das heranças.

use super::*;
use crate::nativas::MODULOS_PADRAO;
use crate::tipos::RefClasse;
use gandr_diagnosticos::{CAMPOS_MEDICAO, CLASSES_ERRO, CLASSES_EXTRAS};

/// Índices das classes embutidas (são as primeiras globais e as primeiras classes).
pub const ERRO: u32 = 0;
pub const COMPARAVEL: u32 = CLASSES_ERRO.len() as u32;
pub const ITERADOR: u32 = COMPARAVEL + 1;
pub const ITERAVEL: u32 = COMPARAVEL + 2;
pub const REFLEXAO: u32 = COMPARAVEL + 3;
pub const MEDICAO: u32 = COMPARAVEL + 4;

#[derive(Debug, Clone)]
pub struct InfoCampo {
    pub nome: String,
    pub tipo: Tipo,
    pub vis: Visibilidade,
    pub constante: bool,
    pub dona: u32,
    pub span: Span,
    pub tem_valor: bool,
    /// Propriedade automática (`x: T { obter; privado definir; }`): quem pode
    /// alterar. `None` num campo comum.
    pub escrita: Option<Visibilidade>,
}

impl InfoCampo {
    /// Os acessores de uma propriedade automática como se escrevem no editor:
    /// `{obter}`, `{obter, definir}` ou `{obter, definir privado}`. `None` num campo comum.
    pub fn acessores(&self) -> Option<String> {
        let w = self.escrita?;
        Some(if self.constante {
            "{obter}".to_string()
        } else if w == Visibilidade::Publico {
            "{obter, definir}".to_string()
        } else {
            format!("{{obter, definir {}}}", w.nome())
        })
    }
}

#[derive(Debug, Clone)]
pub struct InfoMetodo {
    pub nome: String,
    /// Assinatura sem o `isto`.
    pub sig: Rc<Assinatura>,
    pub vis: Visibilidade,
    pub abstrato: bool,
    pub final_: bool,
    pub dona: u32,
    pub obsoleto: Option<String>,
    pub span: Span,
    /// Parâmetros de tipo do próprio método.
    pub genericos: Vec<u32>,
    /// Nome do método na máquina: o próprio nome, ou o nome com os tipos dos
    /// parâmetros (`area(real)`) nas outras versões de um método sobrecarregado.
    pub interno: String,
}

#[derive(Debug, Clone)]
pub struct InfoVariante {
    pub nome: String,
    pub campos: Vec<(String, Tipo)>,
}

#[derive(Debug, Clone)]
pub struct InfoGenerico {
    pub nome: String,
    pub restricoes: Vec<Tipo>,
    pub de_funcao: bool,
}

#[derive(Debug, Clone)]
pub struct InfoExtensao {
    /// Tipo estendido (`texto`, `vetor`, `#3` para a classe 3).
    pub receptor: String,
    pub metodo: InfoMetodo,
    /// Global que guarda a função do método.
    pub global: u32,
    pub modulo: String,
}

#[derive(Debug, Clone)]
pub struct InfoClasse {
    pub nome: String,
    pub tipo: TipoClasse,
    pub genericos: Vec<u32>,
    pub pai: Option<RefClasse>,
    pub interfaces: Vec<RefClasse>,
    pub mesclas: Vec<u32>,
    pub abstrata: bool,
    pub final_: bool,
    /// Campos de instância, os herdados primeiro.
    pub campos: Vec<InfoCampo>,
    pub estaticos: Vec<InfoCampo>,
    /// Métodos de instância, inclusive herdados e os padrão das interfaces.
    pub metodos: Vec<InfoMetodo>,
    pub metodos_estaticos: Vec<InfoMetodo>,
    pub construtor: Option<InfoMetodo>,
    /// Outras versões do construtor (sobrecarga), com o nome interno de cada uma.
    pub outros_construtores: Vec<InfoMetodo>,
    pub obter: Vec<InfoMetodo>,
    pub definir: Vec<InfoMetodo>,
    pub variantes: Vec<InfoVariante>,
    pub global: u32,
    pub span: Span,
    pub eh_erro: bool,
    pub embutida: bool,
    /// 0: só o nome; 1: montando; 2: pronta.
    pub pronta: u8,
    /// `estático classe`: só membros estáticos, sem objetos.
    pub estatica: bool,
    /// Classe que contém esta (`Lista` para `Lista.No`).
    pub externa: Option<u32>,
    /// Visibilidade de uma classe aninhada.
    pub vis: Visibilidade,
}

/// O que o `x é Tipo` testa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TesteTipo {
    Classe(u32),
    /// 0 inteiro, 1 real, 2 texto, 3 lógico, 4 caractere, 5 vetor,
    /// 6 dicionário, 7 tupla, 8 conjunto, 9 nulo, 10 função.
    Primitivo(u8),
}

/// O que o compilador precisa saber de cada classe declarada no programa.
#[derive(Debug, Clone)]
pub struct ClasseCompilada {
    pub nome: String,
    pub global: u32,
    pub tipo: TipoClasse,
    pub pai: Option<u32>,
    pub interfaces: Vec<u32>,
    pub mesclas: Vec<u32>,
    /// Campos de instância declarados na própria classe, em ordem.
    pub campos: Vec<String>,
    pub estaticos: Vec<String>,
    pub variantes: Vec<(String, Vec<String>)>,
    pub abstrata: bool,
    pub eh_erro: bool,
    /// Decoradores da classe, como texto (`@entidade("x")`).
    pub decoradores: Vec<String>,
    /// Decoradores de cada membro.
    pub decoradores_membros: Vec<(String, Vec<String>)>,
}

// ----- substituição de parâmetros de tipo -------------------------------------

pub(super) fn subst(t: &Tipo, m: &HashMap<u32, Tipo>) -> Tipo {
    if m.is_empty() {
        return t.clone();
    }
    match t {
        Tipo::Generico(g, _) => m.get(g).cloned().unwrap_or_else(|| t.clone()),
        Tipo::Vetor(x) => Tipo::Vetor(Box::new(subst(x, m))),
        Tipo::Opcional(x) => Tipo::opcional(subst(x, m)),
        Tipo::Conjunto(x) => Tipo::Conjunto(Box::new(subst(x, m))),
        Tipo::Dicionario(k, v) => Tipo::Dicionario(Box::new(subst(k, m)), Box::new(subst(v, m))),
        Tipo::Tupla(v) => Tipo::Tupla(v.iter().map(|x| subst(x, m)).collect()),
        Tipo::Funcao(p, r) => Tipo::Funcao(
            p.iter().map(|x| subst(x, m)).collect(),
            Box::new(subst(r, m)),
        ),
        Tipo::Objeto(c) => Tipo::Objeto(ref_subst(c, m)),
        Tipo::Classe(c) => Tipo::Classe(ref_subst(c, m)),
        _ => t.clone(),
    }
}

pub(super) fn ref_subst(c: &RefClasse, m: &HashMap<u32, Tipo>) -> RefClasse {
    RefClasse {
        id: c.id,
        nome: c.nome.clone(),
        args: c.args.iter().map(|a| subst(a, m)).collect(),
    }
}

pub(super) fn sig_subst(s: &Assinatura, m: &HashMap<u32, Tipo>) -> Assinatura {
    Assinatura {
        params: s
            .params
            .iter()
            .map(|p| ParamSig {
                nome: p.nome.clone(),
                tipo: subst(&p.tipo, m),
                opcional: p.opcional,
                faixa: p.faixa,
            })
            .collect(),
        retorno: subst(&s.retorno, m),
        variadico: s.variadico,
    }
}

pub(super) fn metodo_subst(mt: &InfoMetodo, m: &HashMap<u32, Tipo>) -> InfoMetodo {
    if m.is_empty() {
        return mt.clone();
    }
    InfoMetodo {
        sig: Rc::new(sig_subst(&mt.sig, m)),
        ..mt.clone()
    }
}

pub(super) fn mapa(genericos: &[u32], args: &[Tipo]) -> HashMap<u32, Tipo> {
    genericos
        .iter()
        .zip(args.iter())
        .map(|(g, t)| (*g, t.clone()))
        .collect()
}

/// Ids dos parâmetros de tipo que aparecem em `t`.
pub(super) fn genericos_em(t: &Tipo, v: &mut Vec<u32>) {
    match t {
        Tipo::Generico(g, _) => {
            if !v.contains(g) {
                v.push(*g);
            }
        }
        Tipo::Vetor(x) | Tipo::Opcional(x) | Tipo::Conjunto(x) => genericos_em(x, v),
        Tipo::Dicionario(k, x) => {
            genericos_em(k, v);
            genericos_em(x, v);
        }
        Tipo::Tupla(xs) => xs.iter().for_each(|x| genericos_em(x, v)),
        Tipo::Funcao(p, r) => {
            p.iter().for_each(|x| genericos_em(x, v));
            genericos_em(r, v);
        }
        Tipo::Objeto(c) | Tipo::Classe(c) => c.args.iter().for_each(|x| genericos_em(x, v)),
        _ => {}
    }
}

/// Chave do receptor de uma extensão.
pub(super) fn chave_receptor(t: &Tipo) -> Option<String> {
    Some(match t {
        Tipo::Texto => "texto".into(),
        Tipo::Inteiro => "inteiro".into(),
        Tipo::Real => "real".into(),
        Tipo::Logico => "logico".into(),
        Tipo::Caractere => "caractere".into(),
        Tipo::Vetor(_) => "vetor".into(),
        Tipo::Dicionario(..) => "dicionario".into(),
        Tipo::Conjunto(_) => "conjunto".into(),
        Tipo::Tupla(_) => "tupla".into(),
        Tipo::Objeto(r) => format!("#{}", r.id),
        _ => return None,
    })
}

/// Texto de um decorador para a reflexão: `@obsoleto("use x")`.
pub(super) fn texto_decorador(d: &Decorador) -> String {
    let mut s = format!("@{}", d.nome);
    if !d.args.is_empty() {
        s.push('(');
        for (i, a) in d.args.iter().enumerate() {
            if i > 0 {
                s.push_str(", ");
            }
            if let Some((n, _)) = &a.nome {
                s.push_str(n);
                s.push_str(" = ");
            }
            s.push_str(&match &a.valor.tipo {
                ExprK::Texto(t) => format!("{t:?}"),
                ExprK::Inteiro(i) => i.to_string(),
                ExprK::Real(r) => r.to_string(),
                ExprK::Logico(b) => if *b { "verdadeiro" } else { "falso" }.to_string(),
                ExprK::Nome(n) => n.clone(),
                _ => "...".to_string(),
            });
        }
        s.push(')');
    }
    s
}

const DECORADORES_CONHECIDOS: &[&str] = &[
    "sobrescreve",
    "obsoleto",
    "memorizar",
    "teste",
    "pura",
    "complexidade",
    "limiteTempo",
    "visualizar",
];

fn sem_span() -> Span {
    Span { inicio: 0, fim: 0 }
}

fn param(nome: &str, tipo: Tipo, opcional: bool) -> ParamSig {
    ParamSig {
        nome: nome.into(),
        tipo,
        opcional,
        faixa: None,
    }
}

fn sig(params: Vec<ParamSig>, retorno: Tipo) -> Rc<Assinatura> {
    Rc::new(Assinatura {
        params,
        retorno,
        variadico: None,
    })
}

impl Contexto {
    fn info_embutida(&self, nome: &str, tipo: TipoClasse, global: u32) -> InfoClasse {
        InfoClasse {
            nome: nome.into(),
            tipo,
            genericos: Vec::new(),
            pai: None,
            interfaces: Vec::new(),
            mesclas: Vec::new(),
            abstrata: false,
            final_: false,
            campos: Vec::new(),
            estaticos: Vec::new(),
            metodos: Vec::new(),
            metodos_estaticos: Vec::new(),
            construtor: None,
            outros_construtores: Vec::new(),
            obter: Vec::new(),
            definir: Vec::new(),
            variantes: Vec::new(),
            global,
            span: sem_span(),
            eh_erro: false,
            embutida: true,
            pronta: 2,
            estatica: false,
            externa: None,
            vis: Visibilidade::Publico,
        }
    }

    fn metodo_embutido(nome: &str, s: Rc<Assinatura>, dona: u32, abstrato: bool) -> InfoMetodo {
        InfoMetodo {
            nome: nome.into(),
            sig: s,
            vis: Visibilidade::Publico,
            abstrato,
            final_: false,
            dona,
            obsoleto: None,
            span: sem_span(),
            genericos: Vec::new(),
            interno: nome.into(),
        }
    }

    fn novo_generico(&mut self, nome: &str) -> (u32, Tipo) {
        let id = self.genericos.len() as u32;
        self.genericos.push(InfoGenerico {
            nome: nome.into(),
            restricoes: Vec::new(),
            de_funcao: false,
        });
        (id, Tipo::Generico(id, nome.into()))
    }

    /// Registra as classes embutidas como as primeiras globais.
    pub(super) fn registrar_erros(&mut self) {
        let nomes: Vec<&str> = CLASSES_ERRO
            .iter()
            .map(|(n, _)| *n)
            .chain(CLASSES_EXTRAS.iter().copied())
            .collect();
        for (i, nome) in nomes.iter().enumerate() {
            let i = i as u32;
            let r = RefClasse {
                id: i,
                nome: (*nome).into(),
                args: Vec::new(),
            };
            self.globais.push(InfoGlobal {
                nome: nome.to_string(),
                tipo: Tipo::Classe(r),
                constante: true,
                assinatura: None,
                span: sem_span(),
            });
        }
        // classes de erro
        let erro_opc = Tipo::opcional(self.tipo_objeto_simples(ERRO, "Erro"));
        for (i, (nome, pai)) in CLASSES_ERRO.iter().enumerate() {
            let i = i as u32;
            let mut info = self.info_embutida(nome, TipoClasse::Classe, i);
            info.eh_erro = true;
            if !pai.is_empty() {
                info.pai = Some(RefClasse {
                    id: ERRO,
                    nome: "Erro".into(),
                    args: Vec::new(),
                });
            }
            for (c, t) in [
                ("mensagem", Tipo::Texto),
                ("causa", erro_opc.clone()),
                ("pilha", Tipo::Texto),
            ] {
                info.campos.push(InfoCampo {
                    nome: c.into(),
                    tipo: t,
                    vis: Visibilidade::Publico,
                    constante: false,
                    dona: ERRO,
                    span: sem_span(),
                    tem_valor: true,
                    escrita: None,
                });
            }
            info.construtor = Some(Self::metodo_embutido(
                "construtor",
                sig(
                    vec![
                        param("mensagem", Tipo::Texto, true),
                        param("causa", erro_opc.clone(), true),
                    ],
                    Tipo::Vazio,
                ),
                ERRO,
                false,
            ));
            info.metodos.push(Self::metodo_embutido(
                "paraTexto",
                sig(vec![], Tipo::Texto),
                ERRO,
                false,
            ));
            self.classes.push(info);
        }
        // Comparável<T>
        let (g, t) = self.novo_generico("T");
        let mut info = self.info_embutida("Comparavel", TipoClasse::Interface, COMPARAVEL);
        info.genericos = vec![g];
        info.metodos.push(Self::metodo_embutido(
            "comparar",
            sig(vec![param("outro", t, false)], Tipo::Inteiro),
            COMPARAVEL,
            true,
        ));
        self.classes.push(info);
        // Iterador<T>
        let (g, t) = self.novo_generico("T");
        let mut info = self.info_embutida("Iterador", TipoClasse::Interface, ITERADOR);
        info.genericos = vec![g];
        info.metodos.push(Self::metodo_embutido(
            "temProximo",
            sig(vec![], Tipo::Logico),
            ITERADOR,
            true,
        ));
        info.metodos.push(Self::metodo_embutido(
            "proximo",
            sig(vec![], t),
            ITERADOR,
            true,
        ));
        self.classes.push(info);
        // Iterável<T>
        let (g, t) = self.novo_generico("T");
        let mut info = self.info_embutida("Iteravel", TipoClasse::Interface, ITERAVEL);
        info.genericos = vec![g];
        let it = Tipo::Objeto(RefClasse {
            id: ITERADOR,
            nome: "Iterador".into(),
            args: vec![t],
        });
        info.metodos.push(Self::metodo_embutido(
            "iterador",
            sig(vec![], it),
            ITERAVEL,
            true,
        ));
        self.classes.push(info);
        // Reflexão
        let mut info = self.info_embutida("Reflexao", TipoClasse::Registro, REFLEXAO);
        let textos = Tipo::vetor(Tipo::Texto);
        let campos = [
            ("nome", Tipo::Texto),
            ("tipo", Tipo::Texto),
            ("pai", Tipo::opcional(Tipo::Texto)),
            ("campos", textos.clone()),
            ("metodos", textos.clone()),
            ("decoradores", textos.clone()),
            (
                "decoradoresDe",
                Tipo::Dicionario(Box::new(Tipo::Texto), Box::new(textos)),
            ),
        ];
        let mut params = Vec::new();
        for (c, t) in campos {
            info.campos.push(InfoCampo {
                nome: c.into(),
                tipo: t.clone(),
                vis: Visibilidade::Publico,
                constante: true,
                dona: REFLEXAO,
                span: sem_span(),
                tem_valor: false,
                escrita: None,
            });
            params.push(param(c, t, false));
        }
        info.construtor = Some(Self::metodo_embutido(
            "construtor",
            sig(params, Tipo::Vazio),
            REFLEXAO,
            false,
        ));
        self.classes.push(info);
        // Medição (resultado de `medir { }`)
        let mut info = self.info_embutida("Medicao", TipoClasse::Registro, MEDICAO);
        let mut params = Vec::new();
        for c in CAMPOS_MEDICAO {
            let t = if *c == "tempo" {
                Tipo::Real
            } else {
                Tipo::Inteiro
            };
            info.campos.push(InfoCampo {
                nome: (*c).into(),
                tipo: t.clone(),
                vis: Visibilidade::Publico,
                constante: true,
                dona: MEDICAO,
                span: sem_span(),
                tem_valor: false,
                escrita: None,
            });
            params.push(param(c, t, false));
        }
        info.construtor = Some(Self::metodo_embutido(
            "construtor",
            sig(params, Tipo::Vazio),
            MEDICAO,
            false,
        ));
        self.classes.push(info);
        self.nomes_embutidos();
    }

    fn nomes_embutidos(&mut self) {
        for i in 0..(CLASSES_ERRO.len() + CLASSES_EXTRAS.len()) {
            let nome = self.classes[i].nome.clone();
            self.por_nome.insert(nome.clone(), i as u32);
            self.classes_por_nome.insert(nome, i as u32);
        }
    }

    fn tipo_objeto_simples(&self, c: u32, nome: &str) -> Tipo {
        Tipo::Objeto(RefClasse {
            id: c,
            nome: nome.into(),
            args: Vec::new(),
        })
    }

    /// Começa a verificação de outro módulo: os nomes do topo de um módulo não
    /// valem nos outros (só o que for importado).
    pub fn novo_modulo(&mut self, chave: &str) {
        self.por_nome.clear();
        self.classes_por_nome.clear();
        self.nomes_embutidos();
        self.modulo_atual = chave.to_string();
    }

    /// Tipo de uma instância da classe `c`, com os próprios parâmetros de tipo.
    pub fn tipo_objeto(&self, c: u32) -> Tipo {
        let info = &self.classes[c as usize];
        Tipo::Objeto(RefClasse {
            id: c,
            nome: info.nome.as_str().into(),
            args: info
                .genericos
                .iter()
                .map(|g| Tipo::Generico(*g, self.genericos[*g as usize].nome.as_str().into()))
                .collect(),
        })
    }

    /// Converte uma referência para a classe ancestral `alvo`, trocando os
    /// parâmetros de tipo pelo caminho.
    pub fn converter(&self, r: &RefClasse, alvo: u32) -> Option<RefClasse> {
        if r.id == alvo {
            return Some(r.clone());
        }
        let info = self.classes.get(r.id as usize)?;
        let m = mapa(&info.genericos, &r.args);
        for sup in info.pai.iter().chain(info.interfaces.iter()) {
            if let Some(x) = self.converter(&ref_subst(sup, &m), alvo) {
                return Some(x);
            }
        }
        for &mc in &info.mesclas {
            let mr = RefClasse {
                id: mc,
                nome: self.classes[mc as usize].nome.as_str().into(),
                args: Vec::new(),
            };
            if let Some(x) = self.converter(&mr, alvo) {
                return Some(x);
            }
        }
        None
    }

    pub fn eh_subtipo(&self, a: u32, b: u32) -> bool {
        let r = RefClasse {
            id: a,
            nome: "".into(),
            args: Vec::new(),
        };
        self.converter(&r, b).is_some()
    }

    /// Ancestrais de uma classe, a própria primeiro, depois a cadeia de mães e
    /// então interfaces e mesclas.
    pub fn ancestrais(&self, c: u32) -> Vec<u32> {
        let mut v = vec![c];
        let mut i = 0;
        while i < v.len() {
            let info = &self.classes[v[i] as usize];
            let mut prox: Vec<u32> = Vec::new();
            if let Some(p) = &info.pai {
                prox.push(p.id);
            }
            prox.extend(info.interfaces.iter().map(|r| r.id));
            prox.extend(info.mesclas.iter().copied());
            for p in prox {
                if !v.contains(&p) {
                    v.push(p);
                }
            }
            i += 1;
        }
        v
    }

    pub fn ancestral_comum(&self, a: u32, b: u32) -> Option<u32> {
        self.ancestrais(a)
            .into_iter()
            .find(|&x| self.eh_subtipo(b, x))
    }
}

// ---------------------------------------------------------------------------

impl<'c> Verificador<'c> {
    // ----- genéricos ----------------------------------------------------------

    /// Torna visíveis os parâmetros de tipo de uma classe ou função. Devolve
    /// quantos foram empilhados (para `fechar_genericos`).
    pub(super) fn abrir_genericos(
        &mut self,
        dono: Id,
        params: &[ParamGenerico],
        de_funcao: bool,
    ) -> usize {
        if params.is_empty() {
            return 0;
        }
        if let Some(v) = self.genericos_de.get(&dono) {
            let v = v.clone();
            let n = v.len();
            self.genericos_visiveis.extend(v);
            return n;
        }
        if let Some(p) = params.first() {
            self.exigir_nivel(Nivel::Poo, p.span, "o uso de genéricos");
        }
        let mut criados = Vec::new();
        for p in params {
            let id = self.ctx.genericos.len() as u32;
            self.ctx.genericos.push(InfoGenerico {
                nome: p.nome.clone(),
                restricoes: Vec::new(),
                de_funcao,
            });
            let t = Tipo::Generico(id, p.nome.as_str().into());
            criados.push((p.nome.clone(), t.clone()));
            self.genericos_visiveis.push((p.nome.clone(), t));
        }
        for (p, (_, t)) in params.iter().zip(criados.clone()) {
            let Tipo::Generico(id, _) = t else { continue };
            let mut restricoes = Vec::new();
            for r in &p.restricoes {
                let rt = match r {
                    // `T: Comparável` sem argumentos quer dizer `Comparável<T>`
                    TipoAst::Nome {
                        nome, argumentos, ..
                    } if argumentos.is_empty() => match self.classe_por_nome(nome) {
                        Some(c) if self.ctx.classes[c as usize].genericos.len() == 1 => {
                            Tipo::Objeto(RefClasse {
                                id: c,
                                nome: self.ctx.classes[c as usize].nome.as_str().into(),
                                args: vec![t.clone()],
                            })
                        }
                        _ => self.tipo_de_ast(r),
                    },
                    _ => self.tipo_de_ast(r),
                };
                match &rt {
                    Tipo::Objeto(rc)
                        if self.ctx.classes[rc.id as usize].tipo == TipoClasse::Interface => {}
                    Tipo::Erro => {}
                    _ => {
                        let d = Diagnostico::erro(
                            "E2032",
                            format!("a restrição de `{}` precisa ser uma interface", p.nome),
                        )
                        .em(r.span(), format!("isto é {rt}"))
                        .sugerindo("por exemplo `<T: Comparavel>`");
                        self.erro(d);
                        continue;
                    }
                }
                restricoes.push(rt);
            }
            self.ctx.genericos[id as usize].restricoes = restricoes;
        }
        self.genericos_de.insert(dono, criados);
        params.len()
    }

    pub(super) fn fechar_genericos(&mut self, n: usize) {
        let l = self.genericos_visiveis.len();
        self.genericos_visiveis.truncate(l - n);
    }

    pub(super) fn generico_visivel(&self, nome: &str) -> Option<Tipo> {
        self.genericos_visiveis
            .iter()
            .rev()
            .find(|(n, _)| n == nome)
            .map(|(_, t)| t.clone())
    }

    fn ids_genericos(&self, dono: Id) -> Vec<u32> {
        self.genericos_de
            .get(&dono)
            .map(|v| {
                v.iter()
                    .filter_map(|(_, t)| match t {
                        Tipo::Generico(g, _) => Some(*g),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Classe pelo nome escrito (aceita `modulo.Classe`).
    /// Visibilidade efetiva de uma classe: a mais fechada entre ela e as
    /// classes de fora.
    fn vis_efetiva(&self, c: u32) -> Visibilidade {
        let mut v = Visibilidade::Publico;
        let mut atual = Some(c);
        while let Some(a) = atual {
            let i = &self.ctx.classes[a as usize];
            v = v.max(i.vis);
            atual = i.externa;
        }
        v
    }

    /// Um membro público não pode mostrar uma classe aninhada privada (nem um
    /// protegido, uma privada): quem vê o membro não poderia usar o tipo.
    fn conferir_exposicao(&mut self, c: &Classe, idx: u32) {
        let vis_classe = self.vis_efetiva(idx);
        let internas: Vec<(String, Span)> = self
            .ctx
            .classes
            .iter()
            .filter(|i| i.externa == Some(idx))
            .map(|i| {
                let curto = i.nome.rsplit('.').next().unwrap_or(&i.nome).to_string();
                (curto, i.span)
            })
            .collect();
        for mb in &c.membros {
            let nome_mb = match &mb.k {
                MembroK::Campo { decl, .. } => &decl.nome,
                MembroK::Metodo { funcao, .. } => match &funcao.nome {
                    Some(n) => &n.nome,
                    None => continue,
                },
            };
            if let Some((_, sp)) = internas.iter().find(|(n, _)| n == nome_mb) {
                let d = Diagnostico::erro(
                    "E2102",
                    format!(
                        "`{nome_mb}` já é o nome de uma classe dentro de `{}`",
                        c.nome.nome
                    ),
                )
                .em(mb.span, "nome repetido")
                .tambem(*sp, "classe aninhada")
                .sugerindo("use outro nome para o membro ou para a classe");
                self.erro(d);
            }
        }
        for mb in &c.membros {
            let vis = mb.visibilidade.max(vis_classe);
            if vis == Visibilidade::Privado {
                continue;
            }
            let (nome, tipos): (String, Vec<&TipoAst>) = match &mb.k {
                MembroK::Campo { decl, tipo, .. } => (decl.nome.clone(), tipo.iter().collect()),
                MembroK::Metodo { funcao, .. } => (
                    funcao
                        .nome
                        .as_ref()
                        .map(|n| n.nome.clone())
                        .unwrap_or_default(),
                    funcao
                        .params
                        .iter()
                        .filter_map(|p| p.tipo.as_ref())
                        .chain(funcao.retorno.iter())
                        .collect(),
                ),
            };
            let mut citados = Vec::new();
            for t in tipos {
                nomes_de_tipo(t, &mut citados);
            }
            for (n, span) in citados {
                let Some(t) = self.classe_por_nome(&n) else {
                    continue;
                };
                if self.ctx.classes[t as usize].externa.is_none() {
                    continue;
                }
                let vt = self.vis_efetiva(t);
                if vt > vis {
                    let tipo_nome = self.ctx.classes[t as usize].nome.clone();
                    let palavra_t = if vt == Visibilidade::Privado {
                        "privada"
                    } else {
                        "protegida"
                    };
                    let d = Diagnostico::erro(
                        "E2031",
                        format!(
                            "o membro {} `{nome}` usa a classe {palavra_t} `{tipo_nome}`",
                            vis.nome()
                        ),
                    )
                    .em(span, format!("classe {palavra_t}"))
                    .explicando("quem enxerga o membro precisa enxergar o tipo dele também")
                    .sugerindo(format!(
                        "deixe `{nome}` {}, ou a classe aninhada {}",
                        vt.nome(),
                        if vis == Visibilidade::Publico {
                            "publica"
                        } else {
                            "protegida"
                        }
                    ));
                    self.erro(d);
                }
            }
        }
    }

    /// Uma classe estática não implementa interfaces nem tem construtor.
    fn conferir_estatica(&mut self, c: &Classe) {
        if let Some(i) = c.interfaces.first() {
            let d = Diagnostico::erro(
                "E2032",
                format!(
                    "a classe estática `{}` não implementa interfaces",
                    c.nome.nome
                ),
            )
            .em(i.span(), "interface numa classe estática")
            .explicando("interfaces descrevem objetos, e uma classe estática não cria objetos");
            self.erro(d);
        }
        for mb in &c.membros {
            if let MembroK::Metodo {
                tipo: TipoMetodo::Construtor,
                funcao,
                ..
            } = &mb.k
            {
                let span = funcao.nome.as_ref().map(|n| n.span).unwrap_or(mb.span);
                let d = Diagnostico::erro(
                    "E2035",
                    format!("a classe estática `{}` não tem construtor", c.nome.nome),
                )
                .em(span, "construtor numa classe estática")
                .explicando(
                    "uma classe estática não cria objetos; prepare os campos com valores iniciais",
                )
                .sugerindo("tire o construtor, ou tire `estatico` da classe");
                self.erro(d);
            }
        }
    }

    pub(super) fn classe_por_nome(&self, nome: &str) -> Option<u32> {
        if let Some((m, n)) = nome.split_once('.') {
            if let Some(chave) = self.modulos_apelido.get(m) {
                let g = self.ctx.modulos.get(chave)?.iter().find(|(e, _)| e == n)?.1;
                return match &self.ctx.globais[g as usize].tipo {
                    Tipo::Classe(r) => Some(r.id),
                    _ => None,
                };
            }
            // classe aninhada: `Lista.No`
            return self.ctx.classes_por_nome.get(nome).copied();
        }
        if let Some(Simb::Local(_)) = self.procurar(nome) {
            return None;
        }
        self.ctx.classes_por_nome.get(nome).copied()
    }

    /// `Caixa<inteiro>` escrito num tipo.
    pub(super) fn tipo_classe_args(&mut self, c: u32, argumentos: &[TipoAst], span: Span) -> Tipo {
        let info = &self.ctx.classes[c as usize];
        let nome = info.nome.clone();
        let genericos = info.genericos.clone();
        if info.tipo == TipoClasse::Mescla {
            let d = Diagnostico::erro("E2013", format!("`{nome}` é uma mescla, não um tipo"))
                .em(span, "mescla")
                .explicando("mesclas só servem para acrescentar membros a classes com `mescla`");
            self.erro(d);
            return Tipo::Erro;
        }
        if argumentos.is_empty() {
            if genericos.is_empty() || self.classe_atual.contains(&c) {
                return self.ctx.tipo_objeto(c);
            }
            let nomes: Vec<String> = genericos
                .iter()
                .map(|g| self.ctx.genericos[*g as usize].nome.clone())
                .collect();
            let d = Diagnostico::erro(
                "E2013",
                format!("`{nome}` é genérica e precisa dos tipos entre < >"),
            )
            .em(span, "faltam os tipos")
            .sugerindo(format!(
                "por exemplo `{nome}<{}>`",
                vec!["inteiro"; nomes.len()].join(", ")
            ));
            self.erro(d);
            return Tipo::Erro;
        }
        if argumentos.len() != genericos.len() {
            let d = Diagnostico::erro(
                "E2013",
                format!(
                    "`{nome}` recebe {} tipo(s) entre < >, mas aqui há {}",
                    genericos.len(),
                    argumentos.len()
                ),
            )
            .em(span, "quantidade de tipos");
            self.erro(d);
            return Tipo::Erro;
        }
        let args: Vec<Tipo> = argumentos.iter().map(|a| self.tipo_de_ast(a)).collect();
        let m = mapa(&genericos, &args);
        for (k, g) in genericos.iter().enumerate() {
            let restricoes = self.ctx.genericos[*g as usize].restricoes.clone();
            for r in restricoes {
                let r = subst(&r, &m);
                if !self.satisfaz(&args[k], &r) {
                    let gn = self.ctx.genericos[*g as usize].nome.clone();
                    let d = Diagnostico::erro(
                        "E2042",
                        format!("`{gn}` de `{nome}` precisa ser {r}, mas aqui é {}", args[k]),
                    )
                    .em(argumentos[k].span(), "não atende à restrição");
                    self.erro(d);
                }
            }
        }
        Tipo::Objeto(RefClasse {
            id: c,
            nome: nome.as_str().into(),
            args,
        })
    }

    /// O tipo `t` atende à restrição (uma interface)?
    pub(super) fn satisfaz(&mut self, t: &Tipo, restr: &Tipo) -> bool {
        let t = self.res(t);
        let restr = self.res(restr);
        if t.eh_aberto() || restr.eh_aberto() {
            return true;
        }
        match (&t, &restr) {
            (Tipo::Objeto(a), Tipo::Objeto(b)) => self.objeto_atribuivel(a, b),
            (Tipo::Generico(g, _), _) => {
                let rs = self.ctx.genericos[*g as usize].restricoes.clone();
                rs.iter().any(|r| self.atribuivel(r, &restr))
            }
            (Tipo::Inteiro | Tipo::Real | Tipo::Texto | Tipo::Caractere, Tipo::Objeto(b))
                if b.id == COMPARAVEL =>
            {
                true
            }
            _ => self.atribuivel(&t, &restr),
        }
    }

    /// Instancia os parâmetros de tipo de `genericos` com variáveis novas,
    /// confere a chamada e as restrições.
    pub(super) fn chamada_generica(
        &mut self,
        e: &Expr,
        s: &Assinatura,
        genericos: &[u32],
        args: &[Arg],
        nome: &str,
    ) -> Tipo {
        if genericos.is_empty() {
            return self.verificar_args(e, s, args, nome);
        }
        let mut m = HashMap::new();
        for g in genericos {
            let v = self.nova_var();
            m.insert(*g, v);
        }
        let inst = sig_subst(s, &m);
        let r = self.verificar_args(e, &inst, args, nome);
        self.checar_restricoes(&m, e.span);
        r
    }

    pub(super) fn checar_restricoes(&mut self, m: &HashMap<u32, Tipo>, span: Span) {
        let mut ids: Vec<&u32> = m.keys().collect();
        ids.sort();
        for g in ids {
            let t = self.res(&m[g]);
            let restricoes = self.ctx.genericos[*g as usize].restricoes.clone();
            for r in restricoes {
                let r = subst(&r, m);
                if !self.satisfaz(&t, &r) {
                    let gn = self.ctx.genericos[*g as usize].nome.clone();
                    let r = self.res(&r);
                    let d = Diagnostico::erro(
                        "E2042",
                        format!("`{gn}` precisa ser {r}, mas aqui é {t}"),
                    )
                    .em(span, "não atende à restrição")
                    .sugerindo(format!("faça {t} implementar {r}"));
                    self.erro(d);
                }
            }
        }
    }

    /// Chamada de função do usuário, instanciando os genéricos dela.
    pub(super) fn chamar_com_genericos(
        &mut self,
        e: &Expr,
        s: &Assinatura,
        args: &[Arg],
        nome: &str,
    ) -> Tipo {
        let mut gs = Vec::new();
        for p in &s.params {
            genericos_em(&p.tipo, &mut gs);
        }
        genericos_em(&s.retorno, &mut gs);
        gs.retain(|g| {
            self.ctx.genericos[*g as usize].de_funcao
                && !self
                    .genericos_visiveis
                    .iter()
                    .any(|(_, t)| matches!(t, Tipo::Generico(x, _) if x == g))
        });
        self.chamada_generica(e, s, &gs, args, nome)
    }

    // ----- declaração de classes ------------------------------------------------

    fn classes_do_programa(instrs: &[Instr]) -> Vec<Rc<Classe>> {
        let mut v = Vec::new();
        for i in instrs {
            match &i.tipo {
                InstrK::Classe(c) => v.push(c.clone()),
                InstrK::Exportar(d) => {
                    if let InstrK::Classe(c) = &d.tipo {
                        v.push(c.clone());
                    }
                }
                _ => {}
            }
        }
        v
    }

    /// Primeira passagem: registra o nome de cada classe do topo.
    pub(super) fn declarar_classes(&mut self, instrs: &[Instr]) {
        for c in Self::classes_do_programa(instrs) {
            self.exigir_nivel(Nivel::Poo, c.nome.span, c.tipo.nome());
            if c.tipo == TipoClasse::Extensao {
                continue;
            }
            if let Some(&g) = self.ctx.por_nome.get(&c.nome.nome) {
                if (g as usize) < CLASSES_ERRO.len() + CLASSES_EXTRAS.len() {
                    let d = Diagnostico::erro(
                        "E2102",
                        format!("`{}` é uma classe embutida do Gandr", c.nome.nome),
                    )
                    .em(c.nome.span, "nome já usado")
                    .sugerindo("escolha outro nome");
                    self.erro(d);
                    continue;
                }
            }
            let id = self.ctx.classes.len() as u32;
            let r = RefClasse {
                id,
                nome: c.nome.nome.as_str().into(),
                args: Vec::new(),
            };
            let antes = self.a.diagnosticos.len();
            self.declarar(&c.nome, Tipo::Classe(r), true, false, false, None);
            if self.a.diagnosticos.len() > antes {
                continue; // nome repetido
            }
            let g = self.a.globais_decl[&c.nome.id];
            self.ctx.classes.push(InfoClasse {
                nome: c.nome.nome.clone(),
                tipo: c.tipo,
                genericos: Vec::new(),
                pai: None,
                interfaces: Vec::new(),
                mesclas: Vec::new(),
                abstrata: c.abstrata,
                final_: c.final_,
                campos: Vec::new(),
                estaticos: Vec::new(),
                metodos: Vec::new(),
                metodos_estaticos: Vec::new(),
                construtor: None,
                outros_construtores: Vec::new(),
                obter: Vec::new(),
                definir: Vec::new(),
                variantes: Vec::new(),
                global: g,
                span: c.nome.span,
                eh_erro: false,
                embutida: false,
                pronta: 0,
                estatica: c.estatica,
                externa: c
                    .externa
                    .as_ref()
                    .and_then(|e| self.ctx.classes_por_nome.get(e).copied()),
                vis: c.visibilidade,
            });
            self.ctx.classes_por_nome.insert(c.nome.nome.clone(), id);
            self.ids_classe.insert(c.id, id);
            // os parâmetros de tipo existem desde já (as restrições vêm na montagem)
            if !c.genericos.is_empty() {
                let n = self.abrir_genericos_sem_restricao(c.id, &c.genericos);
                self.ctx.classes[id as usize].genericos = n;
            }
        }
    }

    fn abrir_genericos_sem_restricao(&mut self, dono: Id, params: &[ParamGenerico]) -> Vec<u32> {
        let mut criados = Vec::new();
        let mut ids = Vec::new();
        for p in params {
            let id = self.ctx.genericos.len() as u32;
            self.ctx.genericos.push(InfoGenerico {
                nome: p.nome.clone(),
                restricoes: Vec::new(),
                de_funcao: false,
            });
            criados.push((p.nome.clone(), Tipo::Generico(id, p.nome.as_str().into())));
            ids.push(id);
        }
        self.genericos_de.insert(dono, criados);
        ids
    }

    /// Segunda passagem: monta os membros, mães antes das filhas.
    pub(super) fn construir_classes(&mut self, instrs: &[Instr]) {
        let classes = Self::classes_do_programa(instrs);
        let mut por_indice: HashMap<u32, Rc<Classe>> = HashMap::new();
        for c in &classes {
            if let Some(&i) = self.ids_classe.get(&c.id) {
                por_indice.insert(i, c.clone());
            }
        }
        // enumerações primeiro: o valor inicial de um campo pode usar uma
        // variante declarada mais abaixo (ou dentro da própria classe)
        for enumeracoes in [true, false] {
            for c in &classes {
                if (c.tipo == TipoClasse::Enumeracao) != enumeracoes {
                    continue;
                }
                if let Some(&i) = self.ids_classe.get(&c.id) {
                    self.construir(i, &por_indice);
                }
            }
        }
        for c in &classes {
            if c.tipo == TipoClasse::Extensao {
                self.construir_extensao(c);
            }
        }
        self.conferir_visualizar(&classes);
    }

    fn garantir(&mut self, alvo: u32, por_indice: &HashMap<u32, Rc<Classe>>, span: Span) -> bool {
        match self.ctx.classes[alvo as usize].pronta {
            2 => true,
            1 => {
                let d = Diagnostico::erro(
                    "E2032",
                    format!(
                        "a classe `{}` herda de si mesma (ciclo de herança)",
                        self.ctx.classes[alvo as usize].nome
                    ),
                )
                .em(span, "aqui o ciclo se fecha");
                self.erro(d);
                false
            }
            _ => {
                if por_indice.contains_key(&alvo) {
                    self.construir(alvo, por_indice);
                    true
                } else {
                    false
                }
            }
        }
    }

    fn resolver_superior(
        &mut self,
        t: &TipoAst,
        por_indice: &HashMap<u32, Rc<Classe>>,
    ) -> Option<RefClasse> {
        let nome = match t {
            TipoAst::Nome { nome, .. } => nome.clone(),
            _ => String::new(),
        };
        let Some(c) = self.classe_por_nome(&nome) else {
            let opcoes: Vec<String> = self.ctx.classes_por_nome.keys().cloned().collect();
            let mut d = Diagnostico::erro("E2101", format!("`{nome}` não foi definido"))
                .em(t.span(), "classe desconhecida");
            if let Some(s) = mais_parecido(&nome, opcoes.iter().map(|s| s.as_str())) {
                d = d.sugerindo(format!("você quis dizer `{s}`?"));
            }
            self.erro(d);
            return None;
        };
        if !self.garantir(c, por_indice, t.span()) {
            return None;
        }
        if self.ctx.classes[c as usize].tipo == TipoClasse::Mescla {
            return Some(RefClasse {
                id: c,
                nome: self.ctx.classes[c as usize].nome.as_str().into(),
                args: Vec::new(),
            });
        }
        match self.tipo_de_ast(t) {
            Tipo::Objeto(r) => Some(r),
            _ => None,
        }
    }

    fn construir(&mut self, idx: u32, por_indice: &HashMap<u32, Rc<Classe>>) {
        if self.ctx.classes[idx as usize].pronta != 0 {
            return;
        }
        let c = por_indice[&idx].clone();
        self.ctx.classes[idx as usize].pronta = 1;
        let nome = c.nome.nome.clone();
        // parâmetros de tipo e restrições
        let ng = self.abrir_genericos_existentes(&c);
        self.classe_atual.push(idx);
        let mut info = self.ctx.classes[idx as usize].clone();
        if c.estatica {
            self.conferir_estatica(&c);
        }
        self.conferir_exposicao(&c, idx);
        // ---- mãe
        if let Some(p) = &c.pai {
            if let Some(r) = self.resolver_superior(p, por_indice) {
                let pai = self.ctx.classes[r.id as usize].clone();
                let ok = match (c.tipo, pai.tipo) {
                    (TipoClasse::Classe, TipoClasse::Classe) if pai.estatica || c.estatica => {
                        let (msg, rotulo) = if pai.estatica {
                            (
                                format!("`{}` é estática e não pode ser herdada", pai.nome),
                                "classe estática",
                            )
                        } else {
                            (
                                format!("a classe estática `{nome}` não herda de outra classe"),
                                "herança numa classe estática",
                            )
                        };
                        let d = Diagnostico::erro("E2032", msg)
                            .em(p.span(), rotulo)
                            .explicando("uma classe estática só reúne membros estáticos; não cria objetos nem entra numa hierarquia")
                            .tambem(pai.span, "declarada aqui");
                        self.erro(d);
                        false
                    }
                    (TipoClasse::Classe, TipoClasse::Classe) => {
                        if pai.final_ {
                            let d = Diagnostico::erro(
                                "E2032",
                                format!("`{}` é final e não pode ser herdada", pai.nome),
                            )
                            .em(p.span(), "classe final")
                            .tambem(pai.span, "declarada final aqui");
                            self.erro(d);
                            false
                        } else {
                            true
                        }
                    }
                    (TipoClasse::Interface, TipoClasse::Interface) => {
                        info.interfaces.push(r.clone());
                        false
                    }
                    (_, k) => {
                        let mut d = Diagnostico::erro(
                            "E2032",
                            format!(
                                "{} `{nome}` não pode herdar de {} `{}`",
                                c.tipo.nome(),
                                k.nome(),
                                pai.nome
                            ),
                        )
                        .em(p.span(), "herança inválida");
                        if k == TipoClasse::Interface {
                            d = d.sugerindo(format!("use `implementa {}`", pai.nome));
                        } else if k == TipoClasse::Mescla {
                            d = d.sugerindo(format!("use `mescla {}`", pai.nome));
                        }
                        self.erro(d);
                        false
                    }
                };
                if ok {
                    let m = mapa(&pai.genericos, &r.args);
                    info.campos = pai
                        .campos
                        .iter()
                        .map(|f| InfoCampo {
                            tipo: subst(&f.tipo, &m),
                            ..f.clone()
                        })
                        .collect();
                    info.metodos = pai.metodos.iter().map(|x| metodo_subst(x, &m)).collect();
                    info.obter = pai.obter.iter().map(|x| metodo_subst(x, &m)).collect();
                    info.definir = pai.definir.iter().map(|x| metodo_subst(x, &m)).collect();
                    info.construtor = pai.construtor.as_ref().map(|x| metodo_subst(x, &m));
                    info.outros_construtores = pai
                        .outros_construtores
                        .iter()
                        .map(|x| metodo_subst(x, &m))
                        .collect();
                    info.eh_erro = pai.eh_erro;
                    // membros estáticos herdados (continuam pertencendo à mãe)
                    info.estaticos = pai.estaticos.clone();
                    info.metodos_estaticos = pai.metodos_estaticos.clone();
                    info.pai = Some(r);
                }
            }
        }
        // ---- interfaces
        for t in &c.interfaces {
            if let Some(r) = self.resolver_superior(t, por_indice) {
                let k = self.ctx.classes[r.id as usize].tipo;
                if k != TipoClasse::Interface {
                    let mut d = Diagnostico::erro(
                        "E2032",
                        format!(
                            "`implementa` recebe interfaces, mas `{}` é {}",
                            r.nome,
                            k.nome()
                        ),
                    )
                    .em(t.span(), "não é interface");
                    if k == TipoClasse::Classe {
                        d = d.sugerindo(format!("use `herda {}`", r.nome));
                    }
                    self.erro(d);
                } else {
                    info.interfaces.push(r);
                }
            }
        }
        // ---- mesclas
        for t in &c.mesclas {
            if let Some(r) = self.resolver_superior(t, por_indice) {
                let mescla = self.ctx.classes[r.id as usize].clone();
                if mescla.tipo != TipoClasse::Mescla {
                    let d = Diagnostico::erro(
                        "E2032",
                        format!(
                            "`mescla` recebe mesclas, mas `{}` é {}",
                            r.nome,
                            mescla.tipo.nome()
                        ),
                    )
                    .em(t.span(), "não é mescla");
                    self.erro(d);
                    continue;
                }
                for f in &mescla.campos {
                    if !info.campos.iter().any(|x| x.nome == f.nome) {
                        info.campos.push(f.clone());
                    }
                }
                for mt in &mescla.metodos {
                    info.metodos.retain(|x| x.nome != mt.nome);
                    info.metodos.push(mt.clone());
                }
                info.obter.extend(mescla.obter.iter().cloned());
                info.definir.extend(mescla.definir.iter().cloned());
                info.mesclas.push(r.id);
            }
        }
        self.ctx.classes[idx as usize].pai = info.pai.clone();
        self.ctx.classes[idx as usize].interfaces = info.interfaces.clone();
        self.ctx.classes[idx as usize].mesclas = info.mesclas.clone();
        self.ctx.classes[idx as usize].eh_erro = info.eh_erro;
        // ---- variantes da enumeração
        for v in &c.variantes {
            if info.variantes.iter().any(|x| x.nome == v.nome.nome) {
                let d = Diagnostico::erro("E2102", format!("variante `{}` repetida", v.nome.nome))
                    .em(v.nome.span, "nome repetido");
                self.erro(d);
                continue;
            }
            let campos = v
                .campos
                .iter()
                .map(|(d, t)| {
                    let tt = self.tipo_de_ast(t);
                    self.a.tipos_decl.insert(d.id, tt.clone());
                    (d.nome.clone(), tt)
                })
                .collect();
            info.variantes.push(InfoVariante {
                nome: v.nome.nome.clone(),
                campos,
            });
        }
        self.ctx.classes[idx as usize].variantes = info.variantes.clone();
        // ---- membros próprios
        let herdados: Vec<InfoMetodo> = info.metodos.clone();
        let mut decoradores_membros = Vec::new();
        let mut campos_proprios = Vec::new();
        let mut estaticos_nomes = Vec::new();
        for mb in &c.membros {
            let decs: Vec<String> = mb.decoradores.iter().map(texto_decorador).collect();
            if !decs.is_empty() {
                decoradores_membros.push((mb.nome().to_string(), decs));
            }
            match &mb.k {
                MembroK::Campo {
                    decl,
                    tipo,
                    valor,
                    constante,
                } => {
                    self.membro_campo(
                        idx,
                        &mut info,
                        mb,
                        decl,
                        tipo.as_ref(),
                        valor.as_ref(),
                        *constante,
                    );
                    if mb.estatico {
                        estaticos_nomes.push(decl.nome.clone());
                    } else {
                        campos_proprios.push(decl.nome.clone());
                    }
                }
                MembroK::Metodo {
                    tipo,
                    funcao,
                    sem_corpo,
                } => {
                    self.membro_metodo(idx, &mut info, &herdados, mb, *tipo, funcao, *sem_corpo);
                }
            }
            // atualiza aos poucos: métodos de baixo podem usar os campos de cima
            self.ctx.classes[idx as usize].campos = info.campos.clone();
            self.ctx.classes[idx as usize].estaticos = info.estaticos.clone();
            self.ctx.classes[idx as usize].metodos = info.metodos.clone();
            self.ctx.classes[idx as usize].metodos_estaticos = info.metodos_estaticos.clone();
            self.ctx.classes[idx as usize].obter = info.obter.clone();
            self.ctx.classes[idx as usize].definir = info.definir.clone();
        }
        // ---- métodos padrão das interfaces e métodos abstratos pendentes
        let mut faltando: Vec<(String, String)> = Vec::new();
        for r in info.interfaces.clone() {
            for anc in self.ctx.ancestrais(r.id) {
                let conv = self.ctx.converter(&r, anc).unwrap_or(r.clone());
                let iinfo = self.ctx.classes[anc as usize].clone();
                let m = mapa(&iinfo.genericos, &conv.args);
                for mt in &iinfo.metodos {
                    let mt = metodo_subst(mt, &m);
                    let achado = info
                        .metodos
                        .iter()
                        .find(|x| x.nome == mt.nome && mesmos_tipos(&x.sig, &mt.sig))
                        .or_else(|| info.metodos.iter().find(|x| x.nome == mt.nome));
                    match achado {
                        Some(proprio) => {
                            let (pd, md) = (proprio.dona, mt.dona);
                            let duas_interfaces = pd != idx
                                && pd != md
                                && !proprio.abstrato
                                && !mt.abstrato
                                && self.ctx.classes[pd as usize].tipo == TipoClasse::Interface
                                && self.ctx.classes[md as usize].tipo == TipoClasse::Interface
                                && !self.ctx.ancestrais(pd).contains(&md)
                                && !self.ctx.ancestrais(md).contains(&pd);
                            if duas_interfaces && c.tipo != TipoClasse::Interface {
                                let (a, b) = (
                                    self.ctx.classes[pd as usize].nome.clone(),
                                    self.ctx.classes[md as usize].nome.clone(),
                                );
                                let d = Diagnostico::erro(
                                    "E2043",
                                    format!(
                                        "`{}` vem pronto de `{a}` e de `{b}`, e não dá para saber qual usar",
                                        mt.nome
                                    ),
                                )
                                .em(c.nome.span, "dois métodos padrão com o mesmo nome")
                                .explicando("quando duas interfaces trazem o mesmo método com corpo, a classe precisa decidir")
                                .sugerindo(format!(
                                    "escreva `{}(...)` em `{nome}`, que pode combinar as duas versões",
                                    mt.nome
                                ));
                                self.erro(d);
                                continue;
                            }
                            if !proprio.abstrato || mt.abstrato {
                                let proprio = proprio.clone();
                                self.compatibilidade(&proprio, &mt, &iinfo.nome);
                            }
                        }
                        None => {
                            if !mt.abstrato || c.tipo == TipoClasse::Interface {
                                info.metodos.push(mt.clone());
                            } else {
                                faltando.push((mt.nome.clone(), iinfo.nome.clone()));
                                info.metodos.push(mt.clone());
                            }
                        }
                    }
                }
            }
        }
        let concreta = matches!(
            c.tipo,
            TipoClasse::Classe | TipoClasse::Registro | TipoClasse::Enumeracao
        ) && !c.abstrata;
        if concreta {
            for mt in &info.metodos {
                if mt.abstrato
                    && mt.dona != idx
                    && !faltando.iter().any(|(n, _)| *n == mt.nome)
                    && self.ctx.classes[mt.dona as usize].tipo != TipoClasse::Interface
                {
                    faltando.push((
                        mt.nome.clone(),
                        self.ctx.classes[mt.dona as usize].nome.clone(),
                    ));
                }
            }
            if !faltando.is_empty() && !c.estatica {
                let lista: Vec<String> = faltando
                    .iter()
                    .map(|(m, de)| format!("`{m}` (de {de})"))
                    .collect();
                let d = Diagnostico::erro(
                    "E2033",
                    format!("a classe `{nome}` não implementa: {}", lista.join(", ")),
                )
                .em(c.nome.span, "métodos sem implementação")
                .explicando("uma classe concreta precisa implementar os métodos abstratos herdados e os das interfaces")
                .sugerindo(format!(
                    "implemente os métodos, ou declare `classe abstrata {nome}`"
                ));
                self.erro(d);
            }
        }
        // ---- registro: construtor com os campos
        if c.tipo == TipoClasse::Registro {
            let params = info
                .campos
                .iter()
                .map(|f| param(&f.nome, f.tipo.clone(), f.tem_valor))
                .collect();
            info.construtor = Some(Contexto::metodo_embutido(
                "construtor",
                sig(params, Tipo::Vazio),
                idx,
                false,
            ));
        }
        // ---- construtor e super
        let construtores: Vec<Rc<Funcao>> = c
            .membros
            .iter()
            .filter_map(|m| match &m.k {
                MembroK::Metodo {
                    tipo: TipoMetodo::Construtor,
                    funcao,
                    ..
                } => Some(funcao.clone()),
                _ => None,
            })
            .collect();
        for f in construtores {
            let Some(r) = &info.pai else { break };
            let pai = &self.ctx.classes[r.id as usize];
            let pai_nome = pai.nome.clone();
            let pai_global = pai.global;
            let pai_ctor = pai.construtor.clone();
            // com sobrecarga, a versão sem parâmetros obrigatórios é a chamada sozinha
            let sem_obrigatorios = std::iter::once(pai.construtor.clone())
                .flatten()
                .chain(pai.outros_construtores.iter().cloned())
                .find(|m| m.sig.params.iter().all(|p| p.opcional));
            let chama_super = match &f.corpo {
                CorpoFuncao::Bloco(b) => b.instrucoes.iter().any(chama_super_construtor),
                _ => false,
            };
            if !chama_super {
                if let Some(pc) = pai_ctor {
                    let obrigatorios: Vec<String> = pc
                        .sig
                        .params
                        .iter()
                        .filter(|p| !p.opcional)
                        .map(|p| p.nome.clone())
                        .collect();
                    if let Some(m) = sem_obrigatorios {
                        if m.interno != "construtor" {
                            self.a.super_implicito_nome.insert(f.id, m.interno.clone());
                        }
                        self.a.super_implicito.insert(f.id, pai_global);
                    } else if obrigatorios.is_empty() {
                        self.a.super_implicito.insert(f.id, pai_global);
                    } else {
                        let d = Diagnostico::erro(
                            "E2036",
                            format!("o construtor de `{nome}` precisa chamar o de `{pai_nome}`"),
                        )
                        .em(f.nome.as_ref().unwrap().span, "construtor sem super.construtor(...)")
                        .explicando(format!(
                            "o construtor de `{pai_nome}` recebe {}, e só a classe filha sabe o que passar",
                            obrigatorios.join(", ")
                        ))
                        .sugerindo(format!(
                            "comece o construtor com `super.construtor({})`",
                            obrigatorios.join(", ")
                        ));
                        self.erro(d);
                    }
                }
            }
        }
        // ---- pronto
        info.pronta = 2;
        info.genericos = self.ctx.classes[idx as usize].genericos.clone();
        let compilada = ClasseCompilada {
            nome: nome.clone(),
            global: info.global,
            tipo: c.tipo,
            pai: info
                .pai
                .as_ref()
                .map(|r| self.ctx.classes[r.id as usize].global),
            interfaces: info
                .interfaces
                .iter()
                .map(|r| self.ctx.classes[r.id as usize].global)
                .collect(),
            mesclas: info
                .mesclas
                .iter()
                .map(|m| self.ctx.classes[*m as usize].global)
                .collect(),
            campos: campos_proprios,
            estaticos: estaticos_nomes,
            variantes: info
                .variantes
                .iter()
                .map(|v| {
                    (
                        v.nome.clone(),
                        v.campos.iter().map(|(n, _)| n.clone()).collect(),
                    )
                })
                .collect(),
            abstrata: c.abstrata || c.tipo == TipoClasse::Interface,
            eh_erro: info.eh_erro,
            decoradores: c.decoradores.iter().map(texto_decorador).collect(),
            decoradores_membros,
        };
        for d in &c.decoradores {
            self.decorador_de_classe(d);
        }
        self.ctx.classes[idx as usize] = info;
        self.a.classes.insert(c.id, compilada);
        self.classe_atual.pop();
        self.fechar_genericos(ng);
    }

    fn abrir_genericos_existentes(&mut self, c: &Classe) -> usize {
        if c.genericos.is_empty() {
            return 0;
        }
        let v = self.genericos_de.get(&c.id).cloned().unwrap_or_default();
        let n = v.len();
        self.genericos_visiveis.extend(v.clone());
        // restrições
        self.exigir_nivel(Nivel::Poo, c.genericos[0].span, "o uso de genéricos");
        for (p, (_, t)) in c.genericos.iter().zip(v) {
            let Tipo::Generico(id, _) = t else { continue };
            let mut restricoes = Vec::new();
            for r in &p.restricoes {
                let rt = match r {
                    TipoAst::Nome {
                        nome, argumentos, ..
                    } if argumentos.is_empty() => match self.classe_por_nome(nome) {
                        Some(k) if self.ctx.classes[k as usize].genericos.len() == 1 => {
                            Tipo::Objeto(RefClasse {
                                id: k,
                                nome: self.ctx.classes[k as usize].nome.as_str().into(),
                                args: vec![t.clone()],
                            })
                        }
                        _ => self.tipo_de_ast(r),
                    },
                    _ => self.tipo_de_ast(r),
                };
                restricoes.push(rt);
            }
            self.ctx.genericos[id as usize].restricoes = restricoes;
        }
        n
    }

    #[allow(clippy::too_many_arguments)]
    fn membro_campo(
        &mut self,
        idx: u32,
        info: &mut InfoClasse,
        mb: &Membro,
        decl: &Decl,
        tipo: Option<&TipoAst>,
        valor: Option<&Expr>,
        constante: bool,
    ) {
        if matches!(info.tipo, TipoClasse::Interface | TipoClasse::Enumeracao) && !mb.estatico {
            let d = Diagnostico::erro(
                "E1010",
                format!("{} não tem campos de instância", info.tipo.nome()),
            )
            .em(decl.span, "campo")
            .explicando(if info.tipo == TipoClasse::Interface {
                "interfaces só declaram métodos; os campos ficam nas classes que as implementam"
            } else {
                "os dados de uma enumeração ficam nas variantes: `Circulo(raio: real)`"
            });
            self.erro(d);
            return;
        }
        let em_estatico = self.em_estatico;
        self.em_estatico = true; // inicializadores não têm `isto`
        let t = match (tipo, valor) {
            (Some(ta), Some(v)) => {
                let t = self.tipo_de_ast(ta);
                let tv = self.valor(v, Some(&t));
                if !self.atribuivel(&tv, &t) {
                    let (a, b) = (self.res(&tv), self.res(&t));
                    let d = Diagnostico::erro(
                        "E2003",
                        format!("o campo `{}` é {b}, mas o valor inicial é {a}", decl.nome),
                    )
                    .em(v.span, format!("isto é {a}"));
                    self.erro(d);
                } else {
                    self.coagir(v, &tv, &t);
                    if let Some(f) = super::faixas::faixa_de_ast(ta) {
                        self.conferir_faixa(v, f);
                    }
                }
                t
            }
            (Some(ta), None) => self.tipo_de_ast(ta),
            (None, Some(v)) => {
                let tv = self.valor(v, None);
                let tv = self.res(&tv);
                if tv == Tipo::Nulo {
                    let d = Diagnostico::erro(
                        "E2013",
                        format!("o campo `{}` precisa de tipo", decl.nome),
                    )
                    .em(decl.span, "só `nulo` não diz o tipo")
                    .sugerindo(format!("escreva `{}: Tipo? = nulo`", decl.nome));
                    self.erro(d);
                    Tipo::Erro
                } else {
                    self.campo_sem_tipo(decl, &tv);
                    tv
                }
            }
            (None, None) => Tipo::Erro,
        };
        self.em_estatico = em_estatico;
        let t = self.res(&t);
        self.a.tipos_decl.insert(decl.id, t.clone());
        let lista = if mb.estatico {
            &info.estaticos
        } else {
            &info.campos
        };
        if let Some(antes) = lista.iter().find(|f| f.nome == decl.nome) {
            let msg = if antes.dona == idx {
                format!("o campo `{}` já foi declarado", decl.nome)
            } else {
                format!(
                    "o campo `{}` já existe em `{}`",
                    decl.nome, self.ctx.classes[antes.dona as usize].nome
                )
            };
            let d = Diagnostico::erro("E2102", msg)
                .em(decl.span, "declarado de novo aqui")
                .tambem(antes.span, "primeira declaração")
                .sugerindo("use outro nome; a classe filha já tem os campos da mãe");
            self.erro(d);
            return;
        }
        if let Some(f) = tipo.and_then(super::faixas::faixa_de_ast) {
            self.a.faixas_decl.insert(decl.id, f);
            self.ctx.faixas_campo.insert((idx, decl.nome.clone()), f);
        }
        let campo = InfoCampo {
            nome: decl.nome.clone(),
            tipo: t,
            vis: mb.visibilidade,
            constante: constante || info.tipo == TipoClasse::Registro,
            dona: idx,
            span: decl.span,
            tem_valor: valor.is_some(),
            escrita: mb
                .acessores
                .as_ref()
                .map(|a| a.definir.unwrap_or(Visibilidade::Privado)),
        };
        if mb.estatico {
            info.estaticos.push(campo);
        } else {
            info.campos.push(campo);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn membro_metodo(
        &mut self,
        idx: u32,
        info: &mut InfoClasse,
        herdados: &[InfoMetodo],
        mb: &Membro,
        tipo: TipoMetodo,
        f: &Rc<Funcao>,
        sem_corpo: bool,
    ) {
        let nome = f.nome.as_ref().unwrap().nome.clone();
        let span = f.nome.as_ref().unwrap().span;
        let ng = self.abrir_genericos(f.id, &f.genericos, true);
        let em_estatico = self.em_estatico;
        self.em_estatico = mb.estatico;
        let mut s = self.assinatura_de(f, None);
        self.em_estatico = em_estatico;
        if f.retorno.is_none() {
            if tipo == TipoMetodo::Obter {
                let d = Diagnostico::erro("E2013", format!("o `obter {nome}` precisa de tipo"))
                    .em(span, "sem tipo")
                    .sugerindo(format!(
                        "escreva `obter {nome}: texto {{ ... }}` (ou o tipo certo)"
                    ));
                self.erro(d);
                s.retorno = Tipo::Erro;
            } else {
                s.retorno = Tipo::Vazio;
            }
        }
        let s = Rc::new(s);
        self.assinaturas.insert(f.id, s.clone());
        self.fechar_genericos(ng);
        let publica = Rc::new(Assinatura {
            params: if mb.estatico {
                s.params.clone()
            } else {
                s.params[1..].to_vec()
            },
            retorno: s.retorno.clone(),
            variadico: if mb.estatico {
                s.variadico
            } else {
                s.variadico.and_then(|v| v.checked_sub(1))
            },
        });
        let mut obsoleto = None;
        let mut sobrescreve = None;
        for d in &mb.decoradores {
            match d.nome.as_str() {
                "sobrescreve" => sobrescreve = Some(d.span),
                "obsoleto" => {
                    obsoleto = Some(texto_arg(d).unwrap_or_default());
                }
                "memorizar" => {
                    let dd =
                        Diagnostico::erro("E2040", "`@memorizar` é para funções, não para métodos")
                            .em(d.span, "aqui")
                            .explicando(
                                "o resultado de um método pode depender do estado do objeto",
                            );
                    self.erro(dd);
                }
                "pura" | "complexidade" | "limiteTempo" => {
                    self.decorador_de_ensino(d, Some((idx, nome.clone())), &mb.decoradores);
                }
                "visualizar" => self.visualizar_fora_de_classe(d),
                outro => self.decorador_desconhecido(outro, d.span),
            }
        }
        let interface = info.tipo == TipoClasse::Interface;
        let abstrato = mb.abstrato || (interface && sem_corpo);
        let mut im = InfoMetodo {
            nome: nome.clone(),
            sig: publica,
            vis: mb.visibilidade,
            abstrato,
            final_: mb.final_,
            dona: idx,
            obsoleto,
            span,
            genericos: self.ids_genericos(f.id),
            interno: nome.clone(),
        };
        if abstrato && !interface && !info.abstrata {
            let d = Diagnostico::erro(
                "E2033",
                format!(
                    "o método `{nome}` é abstrato, mas a classe `{}` não é",
                    info.nome
                ),
            )
            .em(span, "método abstrato")
            .sugerindo(format!("declare `classe abstrata {}`", info.nome));
            self.erro(d);
        }
        if mb.estatico
            && tipo != TipoMetodo::Normal
            && tipo != TipoMetodo::Operador
            && !(info.estatica && tipo == TipoMetodo::Construtor)
        {
            let d = Diagnostico::erro("E1010", format!("`{nome}` não pode ser estático"))
                .em(span, "estatico");
            self.erro(d);
        }
        match tipo {
            TipoMetodo::Construtor => {
                if matches!(
                    info.tipo,
                    TipoClasse::Interface
                        | TipoClasse::Registro
                        | TipoClasse::Enumeracao
                        | TipoClasse::Mescla
                ) {
                    let d = Diagnostico::erro(
                        "E2035",
                        format!("{} não tem construtor", info.tipo.nome()),
                    )
                    .em(span, "construtor")
                    .explicando(match info.tipo {
                        TipoClasse::Registro => {
                            "registros são criados com os campos: `Ponto(x: 1, y: 2)`"
                        }
                        TipoClasse::Mescla => "os campos de uma mescla usam valores iniciais",
                        _ => "só classes têm construtor",
                    });
                    self.erro(d);
                }
                if info.construtor.as_ref().map(|c| c.dona) == Some(idx) {
                    // sobrecarga: outra versão do construtor da própria classe
                    let igual = info
                        .construtor
                        .iter()
                        .chain(info.outros_construtores.iter())
                        .find(|c| c.dona == idx && mesmos_tipos(&c.sig, &im.sig))
                        .map(|c| c.span);
                    if let Some(sp) = igual {
                        let d = Diagnostico::erro(
                            "E2102",
                            "a classe já tem um construtor com esses tipos de parâmetro",
                        )
                        .em(span, "segundo construtor")
                        .tambem(sp, "primeiro construtor")
                        .explicando("as versões de um construtor precisam diferir na quantidade ou nos tipos dos parâmetros");
                        self.erro(d);
                    } else {
                        im.interno = interno_sobrecarga("construtor", &im.sig);
                        self.a.metodos_internos.insert(f.id, im.interno.clone());
                        info.outros_construtores.push(im);
                    }
                } else {
                    // o primeiro construtor próprio esconde os herdados
                    info.construtor = Some(im);
                    info.outros_construtores.clear();
                }
            }
            TipoMetodo::Obter => {
                info.obter.retain(|x| x.nome != nome);
                info.obter.push(im);
            }
            TipoMetodo::Definir => {
                if im.sig.params.len() != 1 {
                    let d = Diagnostico::erro(
                        "E2013",
                        format!("o `definir {nome}` recebe exatamente um parâmetro"),
                    )
                    .em(span, "parâmetros");
                    self.erro(d);
                }
                info.definir.retain(|x| x.nome != nome);
                info.definir.push(im);
            }
            TipoMetodo::Normal | TipoMetodo::Operador => {
                if mb.estatico {
                    let proprios: Vec<InfoMetodo> = info
                        .metodos_estaticos
                        .iter()
                        .filter(|x| x.nome == nome && x.dona == idx)
                        .cloned()
                        .collect();
                    if let Some(p) = proprios.iter().find(|x| mesmos_tipos(&x.sig, &im.sig)) {
                        self.erro(repetido(&nome, span, p.span));
                        return;
                    }
                    if proprios.is_empty() {
                        // um estático com o mesmo nome esconde o da mãe
                        info.metodos_estaticos.retain(|x| x.nome != nome);
                    } else {
                        im.interno = interno_sobrecarga(&nome, &im.sig);
                        self.a.metodos_internos.insert(f.id, im.interno.clone());
                    }
                    info.metodos_estaticos.push(im);
                    return;
                }
                let proprios: Vec<InfoMetodo> = info
                    .metodos
                    .iter()
                    .filter(|x| x.nome == nome && x.dona == idx)
                    .cloned()
                    .collect();
                if let Some(p) = proprios.iter().find(|x| mesmos_tipos(&x.sig, &im.sig)) {
                    self.erro(repetido(&nome, span, p.span));
                    return;
                }
                if tipo == TipoMetodo::Operador {
                    self.conferir_operador(&nome, &im, span);
                }
                let herdados_nome: Vec<InfoMetodo> = herdados
                    .iter()
                    .filter(|x| x.nome == nome)
                    .cloned()
                    .collect();
                let das_interfaces = self.metodos_das_interfaces(info, &nome);
                // a versão herdada com os mesmos tipos é redefinida; com tipos
                // diferentes, o método novo é outra versão (sobrecarga), salvo
                // quando `@sobrescreve` pede a redefinição da única versão herdada
                let herdado = herdados_nome
                    .iter()
                    .find(|x| mesmos_tipos(&x.sig, &im.sig))
                    .cloned()
                    .or_else(|| {
                        (proprios.is_empty() && herdados_nome.len() == 1 && sobrescreve.is_some())
                            .then(|| herdados_nome[0].clone())
                    });
                match herdado {
                    Some(h) => {
                        let de_classe =
                            self.ctx.classes[h.dona as usize].tipo != TipoClasse::Interface;
                        if h.final_ {
                            let d = Diagnostico::erro(
                                "E2034",
                                format!("o método `{nome}` é final e não pode ser redefinido"),
                            )
                            .em(span, "redefinição")
                            .tambem(h.span, "declarado final aqui");
                            self.erro(d);
                        } else if de_classe && sobrescreve.is_none() && !h.abstrato {
                            let d = Diagnostico::erro(
                                "E2034",
                                format!(
                                    "`{nome}` redefine o método de `{}` e precisa de `@sobrescreve`",
                                    self.ctx.classes[h.dona as usize].nome
                                ),
                            )
                            .em(span, "redefinição sem @sobrescreve")
                            .explicando("a marca deixa claro que a redefinição é proposital e protege contra erros de digitação")
                            .sugerindo("escreva `@sobrescreve` na linha de cima");
                            self.erro(d);
                        }
                        let dona = self.ctx.classes[h.dona as usize].nome.clone();
                        self.compatibilidade(&im, &h, &dona);
                        im.interno = h.interno.clone();
                        info.metodos
                            .retain(|x| !(x.nome == nome && x.interno == h.interno));
                    }
                    None => {
                        if let Some(i) = das_interfaces
                            .iter()
                            .find(|x| mesmos_tipos(&x.sig, &im.sig))
                        {
                            im.interno = i.interno.clone();
                        } else if proprios
                            .iter()
                            .chain(herdados_nome.iter())
                            .chain(das_interfaces.iter())
                            .any(|x| x.interno == nome)
                        {
                            im.interno = interno_sobrecarga(&nome, &im.sig);
                        }
                        if let (Some(sp), false) = (sobrescreve, herdados_nome.is_empty()) {
                            let d = Diagnostico::erro(
                                "E2034",
                                format!("`@sobrescreve` em `{nome}`, mas nenhuma versão herdada tem esses tipos de parâmetro"),
                            )
                            .em(sp, "nada para sobrescrever")
                            .explicando("sem `@sobrescreve`, o método vira mais uma versão (sobrecarga)");
                            self.erro(d);
                        } else if let Some(sp) = sobrescreve {
                            let nas_interfaces = info.interfaces.iter().any(|r| {
                                self.ctx.ancestrais(r.id).iter().any(|a| {
                                    self.ctx.classes[*a as usize]
                                        .metodos
                                        .iter()
                                        .any(|m| m.nome == nome)
                                })
                            });
                            if !nas_interfaces {
                                let opcoes: Vec<String> =
                                    herdados.iter().map(|m| m.nome.clone()).collect();
                                let mut d = Diagnostico::erro(
                                    "E2034",
                                    format!("`@sobrescreve` em `{nome}`, mas nenhuma classe mãe tem esse método"),
                                )
                                .em(sp, "nada para sobrescrever");
                                if let Some(s) =
                                    mais_parecido(&nome, opcoes.iter().map(|s| s.as_str()))
                                {
                                    d = d.sugerindo(format!("você quis dizer `{s}`?"));
                                } else if info.pai.is_none() {
                                    d = d.explicando("a classe não herda de ninguém");
                                }
                                self.erro(d);
                            }
                        }
                    }
                }
                if im.interno != nome {
                    self.a.metodos_internos.insert(f.id, im.interno.clone());
                }
                info.metodos.push(im);
            }
        }
    }

    /// Métodos com esse nome nas interfaces da classe (com os genéricos trocados).
    fn metodos_das_interfaces(&self, info: &InfoClasse, nome: &str) -> Vec<InfoMetodo> {
        let mut v = Vec::new();
        for r in &info.interfaces {
            for anc in self.ctx.ancestrais(r.id) {
                let conv = self.ctx.converter(r, anc).unwrap_or(r.clone());
                let iinfo = &self.ctx.classes[anc as usize];
                let m = mapa(&iinfo.genericos, &conv.args);
                for mt in iinfo.metodos.iter().filter(|x| x.nome == nome) {
                    v.push(metodo_subst(mt, &m));
                }
            }
        }
        v
    }

    fn conferir_operador(&mut self, nome: &str, im: &InfoMetodo, span: Span) {
        let n = im.sig.params.len();
        let esperado = match nome {
            "operador neg" => 0,
            "operador []=" => 2,
            "operador chamar" => n,
            _ => 1,
        };
        if n != esperado {
            let d = Diagnostico::erro(
                "E2013",
                format!("`{nome}` recebe {esperado} parâmetro(s), mas aqui há {n}"),
            )
            .em(span, "parâmetros do operador");
            self.erro(d);
        }
        let ret = self.res(&im.sig.retorno);
        if matches!(nome, "operador ==" | "operador <") && ret != Tipo::Logico && !ret.eh_aberto() {
            let d = Diagnostico::erro("E2013", format!("`{nome}` precisa devolver lógico"))
                .em(span, format!("devolve {ret}"));
            self.erro(d);
        }
    }

    /// Confere se a redefinição `novo` tem a mesma forma que `antigo`.
    fn compatibilidade(&mut self, novo: &InfoMetodo, antigo: &InfoMetodo, dona: &str) {
        let mut ok = novo.sig.params.len() == antigo.sig.params.len();
        if ok {
            for (a, b) in novo.sig.params.iter().zip(antigo.sig.params.iter()) {
                if !(self.atribuivel(&b.tipo, &a.tipo) && self.atribuivel(&a.tipo, &b.tipo)) {
                    ok = false;
                }
            }
        }
        let (rn, ra) = (self.res(&novo.sig.retorno), self.res(&antigo.sig.retorno));
        if ok && !(ra == Tipo::Vazio && rn == Tipo::Vazio) && !self.atribuivel(&rn, &ra) {
            ok = false;
        }
        let sem_tipo = rn.tem_aberto() && !ra.eh_aberto() && ra != Tipo::Vazio && rn != ra;
        if ok && (sem_tipo || Conversao::entre(&rn, &ra).is_some()) {
            let classe = self.ctx.classes[novo.dona as usize].nome.to_string();
            self.a
                .retornos_alargados
                .insert((classe, novo.nome.clone()), ra.clone());
        }
        if !ok {
            let forma = |m: &InfoMetodo| {
                let ps: Vec<String> = m
                    .sig
                    .params
                    .iter()
                    .map(|p| format!("{}: {}", p.nome, p.tipo))
                    .collect();
                format!("{}({}): {}", m.nome, ps.join(", "), m.sig.retorno)
            };
            let d = Diagnostico::erro(
                "E2034",
                format!("`{}` não tem a mesma forma que em `{dona}`", novo.nome),
            )
            .em(novo.span, format!("aqui: {}", forma(novo)))
            .com_nota(format!("em {dona}: {}", forma(antigo)))
            .explicando("quem usa o tipo da mãe espera os mesmos parâmetros e o mesmo retorno");
            self.erro(d);
        }
    }

    fn decorador_desconhecido(&mut self, nome: &str, span: Span) {
        if DECORADORES_CONHECIDOS.contains(&nome) {
            return;
        }
        if let Some(s) = mais_parecido(nome, DECORADORES_CONHECIDOS.iter().copied()) {
            let d = Diagnostico::erro("E2040", format!("decorador desconhecido `@{nome}`"))
                .em(span, "nome parecido com um decorador do Gandr")
                .sugerindo(format!("você quis dizer `@{s}`?"))
                .explicando(
                    "decoradores com outros nomes são aceitos como anotações lidas por `refletir`",
                );
            self.erro(d);
        }
    }

    fn decorador_de_classe(&mut self, d: &Decorador) {
        match d.nome.as_str() {
            "sobrescreve" | "memorizar" | "obsoleto" | "pura" | "complexidade" | "limiteTempo" => {
                let dd =
                    Diagnostico::erro("E2040", format!("`@{}` não se aplica a classes", d.nome))
                        .em(d.span, "aqui");
                self.erro(dd);
            }
            outro => self.decorador_desconhecido(outro, d.span),
        }
    }

    /// Decoradores de uma função do topo.
    pub(super) fn decoradores_funcao(&mut self, f: &Funcao) {
        for d in &f.decoradores {
            match d.nome.as_str() {
                "memorizar" => {
                    self.a.memorizar.insert(f.id);
                }
                "obsoleto" => {
                    if let Some(g) = f.nome.as_ref().and_then(|n| self.a.globais_decl.get(&n.id)) {
                        let msg = texto_arg(d).unwrap_or_default();
                        self.ctx.obsoletos.insert(*g, msg);
                    }
                }
                "sobrescreve" => {
                    let dd = Diagnostico::erro("E2040", "`@sobrescreve` é para métodos de classe")
                        .em(d.span, "aqui");
                    self.erro(dd);
                }
                "pura" | "complexidade" | "limiteTempo" => {
                    let g = f.nome.as_ref().and_then(|n| self.a.globais_decl.get(&n.id));
                    let dono = g.map(|g| (*g, String::new()));
                    self.decorador_de_ensino(d, dono, &f.decoradores);
                }
                "visualizar" => self.visualizar_fora_de_classe(d),
                outro => self.decorador_desconhecido(outro, d.span),
            }
        }
    }

    pub(super) fn avisar_obsoleto(&mut self, g: u32, span: Span) {
        if let Some(msg) = self.ctx.obsoletos.get(&g).cloned() {
            let nome = self.ctx.globais[g as usize].nome.clone();
            self.obsoleto(&nome, &msg, span);
        }
    }

    pub(super) fn obsoleto(&mut self, nome: &str, msg: &str, span: Span) {
        let mut d = Diagnostico::aviso("W0107", format!("`{nome}` está obsoleto"))
            .em(span, "uso de algo obsoleto");
        if !msg.is_empty() {
            d = d.sugerindo(msg.to_string());
        }
        self.erro(d);
    }

    // ----- extensões ---------------------------------------------------------------

    fn construir_extensao(&mut self, c: &Classe) {
        let Some(alvo) = &c.alvo else { return };
        let t = self.tipo_de_ast(alvo);
        let Some(chave) = chave_receptor(&t) else {
            if t != Tipo::Erro {
                let d = Diagnostico::erro("E2013", format!("{t} não pode ser estendido"))
                    .em(alvo.span(), "tipo");
                self.erro(d);
            }
            return;
        };
        let t_isto = match &t {
            Tipo::Vetor(_) => Tipo::vetor(Tipo::Qualquer),
            Tipo::Dicionario(..) => {
                Tipo::Dicionario(Box::new(Tipo::Qualquer), Box::new(Tipo::Qualquer))
            }
            Tipo::Conjunto(_) => Tipo::Conjunto(Box::new(Tipo::Qualquer)),
            _ => t.clone(),
        };
        for mb in &c.membros {
            let MembroK::Metodo {
                funcao: f,
                sem_corpo,
                ..
            } = &mb.k
            else {
                let d = Diagnostico::erro("E1010", "extensões só têm métodos")
                    .em(mb.span, "campo numa extensão")
                    .explicando("uma extensão acrescenta métodos a um tipo que já existe; ela não muda os dados dele");
                self.erro(d);
                continue;
            };
            if *sem_corpo || mb.estatico {
                continue;
            }
            let nome = f.nome.as_ref().unwrap();
            self.alvo_extensao = Some(t_isto.clone());
            let ng = self.abrir_genericos(f.id, &f.genericos, true);
            let mut s = self.assinatura_de(f, None);
            self.fechar_genericos(ng);
            self.alvo_extensao = None;
            if f.retorno.is_none() {
                s.retorno = Tipo::Vazio;
            }
            let s = Rc::new(s);
            self.assinaturas.insert(f.id, s.clone());
            let g = self.ctx.globais.len() as u32;
            self.ctx.globais.push(InfoGlobal {
                nome: format!("{}.{}", c.nome.nome, nome.nome),
                tipo: s.tipo(),
                constante: true,
                assinatura: Some(s.clone()),
                span: nome.span,
            });
            self.a.extensoes.insert(f.id, g);
            let publica = Rc::new(Assinatura {
                params: s.params[1..].to_vec(),
                retorno: s.retorno.clone(),
                variadico: s.variadico.and_then(|v| v.checked_sub(1)),
            });
            self.ctx.extensoes.push(InfoExtensao {
                receptor: chave.clone(),
                metodo: InfoMetodo {
                    nome: nome.nome.clone(),
                    sig: publica,
                    vis: Visibilidade::Publico,
                    abstrato: false,
                    final_: false,
                    dona: u32::MAX,
                    obsoleto: None,
                    span: nome.span,
                    genericos: self.ids_genericos(f.id),
                    interno: nome.nome.clone(),
                },
                global: g,
                modulo: self.ctx.modulo_atual.clone(),
            });
        }
    }

    /// Método de extensão visível neste módulo.
    pub(super) fn extensao(&self, t: &Tipo, nome: &str) -> Option<InfoExtensao> {
        let chave = chave_receptor(t)?;
        let mut chaves = vec![chave];
        if let Tipo::Objeto(r) = t {
            for a in self.ctx.ancestrais(r.id) {
                chaves.push(format!("#{a}"));
            }
        }
        self.ctx
            .extensoes
            .iter()
            .rev()
            .find(|x| {
                x.metodo.nome == nome
                    && chaves.contains(&x.receptor)
                    && (x.modulo == self.ctx.modulo_atual
                        || self.modulos_importados.contains(&x.modulo))
            })
            .cloned()
    }

    // ----- instruções ----------------------------------------------------------------

    pub(super) fn instr_classe(&mut self, c: &Rc<Classe>) {
        if c.tipo == TipoClasse::Extensao {
            if !self.no_topo() {
                let d = Diagnostico::erro("E1010", "extensões são declaradas no topo do arquivo")
                    .em(c.nome.span, "dentro de um bloco");
                self.erro(d);
                return;
            }
            let t_isto = self.assinaturas.values().next().map(|_| ()); // só para não ficar vazio
            let _ = t_isto;
            for mb in &c.membros {
                if let MembroK::Metodo {
                    funcao: f,
                    sem_corpo: false,
                    ..
                } = &mb.k
                {
                    if let Some(s) = self.assinaturas.get(&f.id).cloned() {
                        let ng = self.abrir_genericos(f.id, &f.genericos, true);
                        self.corpo_funcao(f, &s);
                        self.fechar_genericos(ng);
                    }
                }
            }
            return;
        }
        let Some(&idx) = self.ids_classe.get(&c.id) else {
            if !self.no_topo() {
                let d = Diagnostico::erro(
                    "E1010",
                    format!(
                        "a {} `{}` precisa ser declarada no topo do arquivo",
                        c.tipo.nome(),
                        c.nome.nome
                    ),
                )
                .em(c.nome.span, "dentro de um bloco ou função")
                .explicando(
                    "classes, interfaces, registros e enumerações existem no programa inteiro",
                );
                self.erro(d);
            }
            return;
        };
        let ng = self.abrir_genericos_existentes_sem_restricao(c);
        self.classe_atual.push(idx);
        for mb in &c.membros {
            let MembroK::Metodo {
                funcao: f,
                sem_corpo,
                tipo,
            } = &mb.k
            else {
                continue;
            };
            if *sem_corpo {
                continue;
            }
            let Some(s) = self.assinaturas.get(&f.id).cloned() else {
                continue;
            };
            let ngm = self.abrir_genericos(f.id, &f.genericos, true);
            let em_estatico = self.em_estatico;
            self.em_estatico = mb.estatico;
            self.corpo_funcao(f, &s);
            self.em_estatico = em_estatico;
            self.fechar_genericos(ngm);
            if *tipo == TipoMetodo::Construtor {
                self.conferir_construtor(idx, f);
            }
        }
        self.classe_atual.pop();
        self.fechar_genericos(ng);
    }

    fn abrir_genericos_existentes_sem_restricao(&mut self, c: &Classe) -> usize {
        let v = self.genericos_de.get(&c.id).cloned().unwrap_or_default();
        let n = v.len();
        self.genericos_visiveis.extend(v);
        n
    }

    /// `super.construtor(...)` precisa ser a primeira instrução.
    fn conferir_construtor(&mut self, _idx: u32, f: &Funcao) {
        let CorpoFuncao::Bloco(b) = &f.corpo else {
            return;
        };
        for (k, i) in b.instrucoes.iter().enumerate() {
            if chama_super_construtor(i) && k > 0 {
                let d = Diagnostico::erro(
                    "E2036",
                    "`super.construtor(...)` precisa ser a primeira instrução do construtor",
                )
                .em(i.span, "chamado depois de outras instruções")
                .explicando("a parte da classe mãe é preparada antes da parte da filha");
                self.erro(d);
            }
        }
    }

    pub(super) fn instr_tente(
        &mut self,
        corpo: &Bloco,
        pegues: &[Pegue],
        senao: Option<&Bloco>,
        finalmente: Option<&Bloco>,
        span: Span,
    ) {
        self.exigir_nivel(Nivel::Poo, span, "tratamento de erros (`tente`)");
        self.bloco(corpo);
        let mut vistos: Vec<(u32, Span)> = Vec::new();
        for p in pegues {
            let classe = match &p.tipo {
                None => ERRO,
                Some(t) => self.classe_do_pegue(t),
            };
            if !p.outros_tipos.is_empty() {
                let classe = self.pegue_varios_tipos(p, classe, &mut vistos);
                self.abrir_escopo();
                if let Some(d) = &p.decl {
                    let t = self.ctx.tipo_objeto(classe);
                    self.declarar(d, t, false, true, false, None);
                }
                self.pegue_corpo(p);
                self.fechar_escopo();
                continue;
            }
            if let Some((_, antes)) = vistos.iter().find(|(c, _)| self.ctx.eh_subtipo(classe, *c)) {
                let d = Diagnostico::aviso("W0106", "este `pegue` nunca é alcançado")
                    .em(p.span, "erro já tratado acima")
                    .tambem(*antes, "este `pegue` já trata esse erro")
                    .sugerindo("coloque os `pegue` mais específicos primeiro");
                self.erro(d);
            }
            // com filtro, o `pegue` pode deixar passar o erro: os de baixo ainda servem
            if p.filtro.is_none() {
                vistos.push((classe, p.span));
            }
            self.a
                .pegues
                .insert(p.span.inicio, self.ctx.classes[classe as usize].global);
            self.abrir_escopo();
            if let Some(d) = &p.decl {
                let t = self.ctx.tipo_objeto(classe);
                self.declarar(d, t, false, true, false, None);
            }
            self.pegue_corpo(p);
            self.fechar_escopo();
        }
        if let Some(b) = senao {
            self.bloco(b);
        }
        if let Some(b) = finalmente {
            self.bloco(b);
        }
    }

    /// O filtro `quando` (uma condição, que estreita como a do `se`) e o corpo do `pegue`.
    fn pegue_corpo(&mut self, p: &Pegue) {
        let Some(f) = &p.filtro else {
            self.bloco(&p.corpo);
            return;
        };
        self.condicao(f, "pegue ... quando");
        let n = self.estreitar(f, true);
        self.bloco(&p.corpo);
        self.estreitos.truncate(self.estreitos.len() - n);
    }

    pub(super) fn instr_falhar(&mut self, e: &Expr, span: Span) {
        self.exigir_nivel(Nivel::Poo, span, "`falhar`");
        let t = self.valor(e, None);
        match self.res(&t) {
            Tipo::Objeto(r) if self.ctx.classes[r.id as usize].eh_erro => {}
            Tipo::Texto => {}
            t if t.eh_aberto() => {}
            t => {
                let d = Diagnostico::erro(
                    "E2038",
                    format!("`falhar` recebe um erro ou um texto, mas isto é {t}"),
                )
                .em(e.span, format!("isto é {t}"))
                .sugerindo("por exemplo `falhar ErroDeValor(\"mensagem\")`");
                self.erro(d);
            }
        }
    }

    pub(super) fn instr_tendo(&mut self, valor: &Expr, decl: &Decl, corpo: &Bloco, span: Span) {
        self.exigir_nivel(Nivel::Poo, span, "`tendo`");
        let t = self.valor(valor, None);
        let t = self.res(&t);
        let tem = match &t {
            Tipo::Objeto(r) => self.achar_metodo(r, "finalizar").is_some(),
            Tipo::Nativo(r) => crate::nativas::metodo_por_nome(*r, "finalizar").is_some(),
            t => t.eh_aberto(),
        };
        if !tem {
            let d = Diagnostico::erro(
                "E2009",
                format!("`tendo` precisa de um objeto com `finalizar()`, mas isto é {t}"),
            )
            .em(valor.span, format!("isto é {t}"))
            .explicando(
                "ao sair do bloco, o Gandr chama `finalizar()` do objeto, mesmo se houver erro",
            );
            self.erro(d);
        }
        self.abrir_escopo();
        self.declarar(decl, t, true, true, false, None);
        self.bloco(corpo);
        self.fechar_escopo();
    }

    pub(super) fn instr_exportar(&mut self, dentro: &Instr, span: Span) {
        if !self.no_topo() {
            let d = Diagnostico::erro("E2039", "`exportar` só vale no topo do arquivo")
                .em(span, "dentro de um bloco");
            self.erro(d);
        }
        if let InstrK::Importar(imp) = &dentro.tipo {
            self.reexportar(imp);
            return;
        }
        self.instrucao(dentro);
        let decls: Vec<Decl> = match &dentro.tipo {
            InstrK::Funcao(f) => f.nome.iter().cloned().collect(),
            InstrK::Var { alvo, .. } => alvo.nomes().into_iter().cloned().collect(),
            InstrK::Classe(c) => vec![c.nome.clone()],
            _ => {
                let d = Diagnostico::erro(
                    "E2039",
                    "só funções, variáveis e classes podem ser exportadas",
                )
                .em(dentro.span, "isto não pode ser exportado");
                self.erro(d);
                Vec::new()
            }
        };
        for d in decls {
            if let Some(&g) = self.a.globais_decl.get(&d.id) {
                self.a.exportados.push((d.nome.clone(), g));
            }
        }
    }

    pub(super) fn escolha_enum(
        &mut self,
        c: u32,
        casos: &[Caso],
        padrao: Option<&Bloco>,
        span: Span,
    ) {
        let info = self.ctx.classes[c as usize].clone();
        let mut cobertas: Vec<usize> = Vec::new();
        for caso in casos {
            let mut ligacoes: Vec<(Decl, Tipo)> = Vec::new();
            let multiplos = caso.padroes.len() > 1;
            for p in &caso.padroes {
                let (qual, nome, sp, lig): (Option<&str>, &str, Span, &[Decl]) = match p {
                    PadraoCaso::Variante {
                        qualificador,
                        nome,
                        span,
                        ligacoes,
                    } => (qualificador.as_deref(), nome, *span, ligacoes),
                    PadraoCaso::Valor(e) => match &e.tipo {
                        ExprK::Nome(n) => (None, n.as_str(), e.span, &[]),
                        ExprK::Membro { objeto, nome, .. } => match &objeto.tipo {
                            ExprK::Nome(q) => (Some(q.as_str()), nome.as_str(), e.span, &[]),
                            _ => ("?".into(), "", e.span, &[]),
                        },
                        _ => {
                            let d = Diagnostico::erro(
                                "E2037",
                                "num `escolha` sobre enumeração, os casos são variantes",
                            )
                            .em(e.span, "isto não é variante")
                            .sugerindo(format!(
                                "por exemplo `caso {}:`",
                                info.variantes
                                    .first()
                                    .map(|v| v.nome.as_str())
                                    .unwrap_or("Variante")
                            ));
                            self.erro(d);
                            self.valor(e, None);
                            continue;
                        }
                    },
                    PadraoCaso::Intervalo { inicio, .. } => {
                        let d =
                            Diagnostico::erro("E2037", "intervalos não servem para enumerações")
                                .em(inicio.span, "intervalo");
                        self.erro(d);
                        continue;
                    }
                    PadraoCaso::Completo(_) => continue,
                };
                if let Some(q) = qual {
                    if q != info.nome {
                        let d = Diagnostico::erro(
                            "E2037",
                            format!("`{q}` não é a enumeração `{}`", info.nome),
                        )
                        .em(sp, "enumeração diferente");
                        self.erro(d);
                        continue;
                    }
                }
                let Some(vi) = info.variantes.iter().position(|v| v.nome == nome) else {
                    let opcoes: Vec<&str> =
                        info.variantes.iter().map(|v| v.nome.as_str()).collect();
                    let mut d = Diagnostico::erro(
                        "E2037",
                        format!("`{}` não tem a variante `{nome}`", info.nome),
                    )
                    .em(sp, "variante desconhecida");
                    if let Some(s) = mais_parecido(nome, opcoes.iter().copied()) {
                        d = d.sugerindo(format!("você quis dizer `{s}`?"));
                    } else {
                        d = d.com_nota(format!("variantes: {}", opcoes.join(", ")));
                    }
                    self.erro(d);
                    continue;
                };
                let v = &info.variantes[vi];
                if !lig.is_empty()
                    || (matches!(p, PadraoCaso::Variante { .. }) && !v.campos.is_empty())
                {
                    if lig.len() != v.campos.len() {
                        let campos: Vec<&str> = v.campos.iter().map(|(n, _)| n.as_str()).collect();
                        let d = Diagnostico::erro(
                            "E2037",
                            format!(
                                "`{nome}` tem {} campo(s), mas o padrão dá {} nome(s)",
                                v.campos.len(),
                                lig.len()
                            ),
                        )
                        .em(sp, "quantidade de nomes")
                        .sugerindo(format!("escreva `caso {nome}({}):`", campos.join(", ")));
                        self.erro(d);
                    } else if multiplos {
                        let d = Diagnostico::erro(
                            "E2037",
                            "um caso com vários padrões não pode dar nomes aos campos",
                        )
                        .em(sp, "nomes num caso múltiplo");
                        self.erro(d);
                    } else {
                        for (dcl, (_, t)) in lig.iter().zip(v.campos.iter()) {
                            ligacoes.push((dcl.clone(), t.clone()));
                        }
                    }
                }
                if cobertas.contains(&vi) {
                    let d = Diagnostico::aviso(
                        "W0103",
                        format!("a variante `{nome}` já apareceu num caso anterior"),
                    )
                    .em(sp, "caso repetido");
                    self.erro(d);
                }
                cobertas.push(vi);
                self.a.padroes.insert(sp.inicio, vi as u32);
            }
            self.abrir_escopo();
            for (d, t) in ligacoes {
                self.declarar(&d, t, true, true, false, None);
            }
            self.bloco(&caso.corpo);
            self.fechar_escopo();
        }
        match padrao {
            Some(b) => self.bloco(b),
            None => {
                let faltam: Vec<&str> = info
                    .variantes
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !cobertas.contains(i))
                    .map(|(_, v)| v.nome.as_str())
                    .collect();
                if faltam.is_empty() {
                    marcar_exaustivo(span);
                } else {
                    let d = Diagnostico::aviso(
                        "W0105",
                        format!("o `escolha` não cobre: {}", faltam.join(", ")),
                    )
                    .em(span, "variantes sem caso")
                    .sugerindo("acrescente os casos que faltam ou um `padrao { }`");
                    self.erro(d);
                }
            }
        }
    }

    // ----- módulos ---------------------------------------------------------------------

    pub(super) fn importacoes(&mut self, instrs: &[Instr]) {
        self.importacoes_internas(instrs);
        // um nome importado não pode ser declarado de novo no mesmo arquivo
        let mut importados: Vec<(&str, Span)> = Vec::new();
        for i in instrs {
            if let InstrK::Importar(imp) = &i.tipo {
                match &imp.forma {
                    FormaImportacao::Modulo(d) | FormaImportacao::Tudo(d) => {
                        importados.push((&d.nome, d.span))
                    }
                    FormaImportacao::Nomes(nomes) => {
                        importados.extend(nomes.iter().map(|(_, _, d)| (d.nome.as_str(), d.span)))
                    }
                }
            }
        }
        if importados.is_empty() {
            return;
        }
        for i in instrs {
            let mut alvo = i;
            while let InstrK::Exportar(dentro) = &alvo.tipo {
                alvo = dentro;
            }
            let decl = match &alvo.tipo {
                InstrK::Classe(c) => Some(&c.nome),
                InstrK::Funcao(f) => f.nome.as_ref(),
                InstrK::Var {
                    alvo: Alvo::Nome(d),
                    ..
                } => Some(d),
                _ => None,
            };
            let Some(d) = decl else { continue };
            if let Some((_, s)) = importados.iter().find(|(n, _)| *n == d.nome) {
                let dd = Diagnostico::erro("E2102", format!("`{}` já foi importado", d.nome))
                    .em(d.span, "declarado de novo aqui")
                    .tambem(*s, "importado aqui")
                    .sugerindo(
                        "use outro nome, ou importe com outro nome: `importar { X como Y } de ...`",
                    );
                self.erro(dd);
            }
        }
    }

    fn importacoes_internas(&mut self, instrs: &[Instr]) {
        for i in instrs {
            let InstrK::Importar(imp) = &i.tipo else {
                continue;
            };
            let padrao = MODULOS_PADRAO
                .iter()
                .chain(ESPACOS.iter())
                .find(|m| sem_acentos(m) == sem_acentos(&imp.modulo) && !imp.caminho);
            if let Some(canon) = padrao {
                let canon: &'static str = canon;
                self.espacos_importados.insert(canon.to_string());
                match &imp.forma {
                    FormaImportacao::Modulo(d) | FormaImportacao::Tudo(d) => {
                        if sem_acentos(&d.nome) != sem_acentos(canon) {
                            self.apelidos_espaco
                                .insert(d.nome.clone(), canon.to_string());
                        }
                    }
                    FormaImportacao::Nomes(nomes) => {
                        for (n, s, d) in nomes {
                            let alvo = format!("{}.{}", sem_acentos(canon), sem_acentos(n));
                            match NATIVAS.iter().position(|x| sem_acentos(x.nome) == alvo) {
                                Some(idx) => {
                                    self.nativas_importadas.insert(d.nome.clone(), idx);
                                }
                                None => {
                                    let opcoes: Vec<&str> = NATIVAS
                                        .iter()
                                        .filter_map(|x| {
                                            x.nome
                                                .strip_prefix(canon)
                                                .and_then(|r| r.strip_prefix('.'))
                                        })
                                        .collect();
                                    let mut dd = Diagnostico::erro(
                                        "E2039",
                                        format!("`{canon}` não tem `{n}`"),
                                    )
                                    .em(*s, "nome desconhecido");
                                    if let Some(x) = mais_parecido(n, opcoes.iter().copied()) {
                                        dd = dd.sugerindo(format!("você quis dizer `{x}`?"));
                                    } else {
                                        dd = dd.com_nota(format!(
                                            "`{canon}` tem: {}",
                                            opcoes.join(", ")
                                        ));
                                    }
                                    self.erro(dd);
                                }
                            }
                        }
                    }
                }
                continue;
            }
            let embutido = (!imp.caminho)
                .then(|| gandr_padrao_gandr::modulo(&imp.modulo))
                .flatten();
            match embutido {
                Some(m) => self.exigir_nivel_embutido(m.nome, imp.span_modulo),
                None => self.exigir_nivel(Nivel::Algoritmos2, imp.span_modulo, "o uso de módulos"),
            }
            let Some(chave) = self.ctx.resolucao.get(&imp.modulo).cloned() else {
                if let Some(m) = embutido {
                    let d = Diagnostico::erro(
                        "E2039",
                        format!("o módulo `{}` não pode ser carregado aqui", m.nome),
                    )
                    .em(imp.span_modulo, "módulo da biblioteca escrito em Gandr")
                    .explicando(format!(
                        "`{}` é escrito no próprio Gandr e é carregado junto com o programa de um arquivo; esta forma de rodar (como o REPL) só tem os módulos nativos",
                        m.nome
                    ))
                    .sugerindo("escreva o programa num arquivo .gandr e rode com `gandr arquivo.gandr`");
                    self.erro(d);
                    continue;
                }
                let d = Diagnostico::erro("E2039", format!("módulo `{}` não encontrado", imp.modulo))
                    .em(imp.span_modulo, "módulo desconhecido")
                    .explicando("módulos do usuário são arquivos .gandr; escreva o caminho entre aspas, relativo a este arquivo")
                    .sugerindo(format!("por exemplo `importar \"{}.gandr\"`", imp.modulo));
                self.erro(d);
                continue;
            };
            self.modulos_importados.insert(chave.clone());
            let exportados = self.ctx.modulos.get(&chave).cloned().unwrap_or_default();
            match &imp.forma {
                FormaImportacao::Modulo(d) | FormaImportacao::Tudo(d) => {
                    self.modulos_apelido.insert(d.nome.clone(), chave.clone());
                }
                FormaImportacao::Nomes(nomes) => {
                    for (n, s, d) in nomes {
                        match super::modulos::achar_exportado(&exportados, n) {
                            Some((_, g)) => {
                                self.ctx.por_nome.insert(d.nome.clone(), *g);
                                self.globais_usadas.insert(*g);
                                if let Tipo::Classe(r) = &self.ctx.globais[*g as usize].tipo {
                                    self.ctx.classes_por_nome.insert(d.nome.clone(), r.id);
                                }
                            }
                            None => {
                                let opcoes: Vec<&str> =
                                    exportados.iter().map(|(e, _)| e.as_str()).collect();
                                let mut dd = Diagnostico::erro(
                                    "E2039",
                                    format!("`{}` não exporta `{n}`", imp.modulo),
                                )
                                .em(*s, "nome não exportado");
                                if let Some(x) = mais_parecido(n, opcoes.iter().copied()) {
                                    dd = dd.sugerindo(format!("você quis dizer `{x}`?"));
                                } else if opcoes.is_empty() {
                                    dd = dd.explicando("o módulo não exporta nada; marque com `exportar` o que pode ser usado de fora");
                                } else {
                                    dd = dd.com_nota(format!(
                                        "o módulo exporta: {}",
                                        opcoes.join(", ")
                                    ));
                                }
                                self.erro(dd);
                            }
                        }
                    }
                }
            }
        }
    }

    /// `importar { Pilha } de estruturas` antes do nível de Estruturas de
    /// Dados: o erro diz em que disciplina o módulo entra e lembra que
    /// implementar a estrutura à mão é o exercício das disciplinas anteriores.
    fn exigir_nivel_embutido(&mut self, modulo: &str, span: Span) {
        let Some(n) = self.nivel else { return };
        if n >= Nivel::Estruturas {
            return;
        }
        let d = Diagnostico::erro(
            "E2050",
            format!("o módulo `{modulo}` não faz parte de {}", n.disciplina()),
        )
        .em(span, format!("recurso de {}", Nivel::Estruturas.disciplina()))
        .explicando(format!(
            "o arquivo declara `#nivel {}`; o módulo `{modulo}` existe no Gandr e entra na disciplina de {}, depois que a turma já implementou essas estruturas à mão",
            n.nome(),
            Nivel::Estruturas.disciplina()
        ))
        .sugerindo(format!(
            "escreva a sua própria classe (é o exercício deste nível) ou declare `#nivel {}` no topo do arquivo",
            Nivel::Estruturas.nome()
        ));
        self.erro(d);
    }

    pub(super) fn exigir_importacao(&mut self, canon: &str, span: Span) {
        if matches!(
            canon,
            "matematica"
                | "tempo"
                | "arquivos"
                | "sistema"
                | "formatos"
                | "rede"
                | "estatistica"
                | "cripto"
                | "brasil"
        ) && !self.espacos_importados.contains(canon)
        {
            self.espacos_importados.insert(canon.to_string());
            let d = Diagnostico::erro("E2039", format!("o módulo `{canon}` precisa ser importado"))
                .em(span, "módulo não importado")
                .sugerindo(format!("escreva `importar {canon}` no começo do arquivo"));
            self.erro(d);
        }
    }

    /// Nome exportado por um módulo importado inteiro (`m.nome`).
    fn exportado(&mut self, objeto: &Expr, nome: &str, span: Span) -> Option<Option<u32>> {
        let ExprK::Nome(m) = &objeto.tipo else {
            return None;
        };
        if self.procurar(m).is_some() {
            return None;
        }
        let chave = self.modulos_apelido.get(m)?.clone();
        let exportados = self.ctx.modulos.get(&chave).cloned().unwrap_or_default();
        match exportados.iter().find(|(e, _)| e == nome).or_else(|| {
            let alvo = gandr_diagnosticos::sem_acentos(nome);
            exportados
                .iter()
                .find(|(e, _)| gandr_diagnosticos::sem_acentos(e) == alvo)
        }) {
            Some((_, g)) => {
                self.globais_usadas.insert(*g);
                Some(Some(*g))
            }
            None => {
                let opcoes: Vec<&str> = exportados.iter().map(|(e, _)| e.as_str()).collect();
                let mut d =
                    Diagnostico::erro("E2039", format!("o módulo `{m}` não exporta `{nome}`"))
                        .em(span, "nome não exportado");
                if let Some(x) = mais_parecido(nome, opcoes.iter().copied()) {
                    d = d.sugerindo(format!("você quis dizer `{m}.{x}`?"));
                }
                self.erro(d);
                Some(None)
            }
        }
    }

    pub(super) fn membro_de_modulo(
        &mut self,
        e: &Expr,
        objeto: &Expr,
        nome: &str,
        span: Span,
    ) -> Option<Tipo> {
        let g = self.exportado(objeto, nome, span)?;
        let Some(g) = g else { return Some(Tipo::Erro) };
        self.a.refs.insert(e.id, Ref::Global(g));
        Some(self.ctx.globais[g as usize].tipo.clone())
    }

    pub(super) fn chamada_modulo(
        &mut self,
        e: &Expr,
        funcao: &Expr,
        objeto: &Expr,
        nome: &str,
        span: Span,
        args: &[Arg],
    ) -> Option<Tipo> {
        let g = self.exportado(objeto, nome, span)?;
        let Some(g) = g else {
            for a in args {
                self.valor(&a.valor, None);
            }
            return Some(Tipo::Erro);
        };
        self.a.refs.insert(funcao.id, Ref::Global(g));
        let info = self.ctx.globais[g as usize].clone();
        self.a.tipos.insert(funcao.id, info.tipo.clone());
        if let Tipo::Classe(r) = &info.tipo {
            return Some(self.criar_por_chamada(e, r.id, args, span));
        }
        if let Some(s) = info.assinatura {
            self.avisar_obsoleto(g, span);
            return Some(self.chamar_com_genericos(e, &s, args, nome));
        }
        None
    }
}

fn texto_arg(d: &Decorador) -> Option<String> {
    match &d.args.first()?.valor.tipo {
        ExprK::Texto(t) => Some(t.to_string()),
        _ => None,
    }
}

/// A instrução é `super.construtor(...)`?
pub(super) fn chama_super_construtor(i: &Instr) -> bool {
    match &i.tipo {
        InstrK::Expr(e) => matches!(
            &e.tipo,
            ExprK::Chamada { funcao, .. } if matches!(&funcao.tipo, ExprK::Super { nome, .. } if nome == "construtor")
        ),
        _ => false,
    }
}

/// Os parâmetros das duas assinaturas têm os mesmos tipos, na mesma ordem.
pub(super) fn mesmos_tipos(a: &Assinatura, b: &Assinatura) -> bool {
    a.params.len() == b.params.len()
        && a.params
            .iter()
            .zip(&b.params)
            .all(|(x, y)| x.tipo == y.tipo)
}

/// Nome de uma versão extra de um método sobrecarregado na máquina: `area(real)`.
pub(super) fn interno_sobrecarga(nome: &str, sig: &Assinatura) -> String {
    let tipos: Vec<String> = sig.params.iter().map(|p| p.tipo.to_string()).collect();
    format!("{nome}({})", tipos.join(", "))
}

fn repetido(nome: &str, span: Span, primeiro: Span) -> Diagnostico {
    Diagnostico::erro(
        "E2102",
        format!("o método `{nome}` já foi declarado com esses tipos de parâmetro"),
    )
    .em(span, "de novo")
    .tambem(primeiro, "primeira declaração")
    .explicando(
        "as versões de um método precisam diferir na quantidade ou nos tipos dos parâmetros",
    )
}

/// Nomes de tipo citados (com o lugar), para conferir visibilidade.
fn nomes_de_tipo(t: &TipoAst, v: &mut Vec<(String, Span)>) {
    match t {
        TipoAst::Nome {
            nome,
            argumentos,
            span,
        } => {
            v.push((nome.clone(), *span));
            for a in argumentos {
                nomes_de_tipo(a, v);
            }
        }
        TipoAst::Vetor(a, _) | TipoAst::Opcional(a, _) => nomes_de_tipo(a, v),
        TipoAst::Tupla(xs, _) => {
            for a in xs {
                nomes_de_tipo(a, v);
            }
        }
        TipoAst::Funcao(ps, r, _) => {
            for a in ps {
                nomes_de_tipo(a, v);
            }
            nomes_de_tipo(r, v);
        }
    }
}
