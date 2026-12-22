//! UML 2.5 de um projeto: os diagramas que saem do código (pelo
//! `gandr_diagramas::uml`) e os que saem de uma execução: sequência,
//! comunicação, objetos, máquina de estados e tempo.
//!
//! A execução é observada uma vez: cada chamada de método vira uma mensagem
//! entre objetos, cada objeto uma linha de vida, e cada troca de valor de um
//! campo de enumeração uma transição de estado. Registros e enumerações são
//! valores, então cada tipo deles vira uma só linha de vida.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gandr_bytecode::Proto;
use gandr_diagnosticos::Span;
use gandr_diagramas::uml::{
    self, largura_texto, Diagrama, Ligacao, Linha, Mensagem, No, Origem, Tipo, CABECA_VIDA,
};
use gandr_vm::{Captura, Controle, ErroExec, Observador, Valor, Vm};

use crate::{eh_modulo_embutido, nova_vm, Projeto};

/// Pedido de um diagrama.
#[derive(Debug, Clone, Default)]
pub struct Pedido {
    /// Função, método (`Classe.método` ou só o nome), classe ou
    /// `Classe.campo`, conforme o diagrama.
    pub foco: Option<String>,
    /// Entrada que o programa lê.
    pub entrada: String,
    /// Máximo de mensagens observadas.
    pub maximo: usize,
}

const MAXIMO_PADRAO: usize = 300;

/// Gera o diagrama `tipo` do projeto.
pub fn gerar(p: &Projeto, tipo: Tipo, pedido: &Pedido) -> Result<Diagrama, String> {
    let principal = p
        .modulos
        .iter()
        .rev()
        .find(|m| !eh_modulo_embutido(m))
        .ok_or("o projeto não tem arquivos")?;
    let titulo = principal
        .fonte
        .nome
        .rsplit('/')
        .next()
        .unwrap_or("programa")
        .trim_end_matches(".gandr")
        .to_string();
    let foco = pedido.foco.as_deref().filter(|f| !f.trim().is_empty());
    let pasta = principal
        .fonte
        .nome
        .rfind('/')
        .map_or("", |i| &principal.fonte.nome[..=i])
        .to_string();
    let modulos: Vec<uml::Modulo> = p
        .modulos
        .iter()
        .filter(|m| !eh_modulo_embutido(m))
        .map(|m| uml::Modulo {
            nome: m
                .fonte
                .nome
                .strip_prefix(pasta.as_str())
                .unwrap_or(&m.fonte.nome)
                .trim_end_matches(".gandr")
                .trim_start_matches("./")
                .to_string(),
            arquivo: m.fonte.nome.rsplit('/').next().unwrap_or("").to_string(),
            programa: &m.arvore,
            principal: std::ptr::eq(m, principal),
        })
        .collect();
    let programa = &principal.arvore;
    Ok(match tipo {
        Tipo::Classes => uml::classes(programa, &titulo),
        Tipo::Pacotes => uml::pacotes(&modulos, &titulo),
        Tipo::Componentes => uml::componentes(&modulos, &titulo),
        Tipo::EstruturaComposta => uml::estrutura_composta(programa, foco, &titulo),
        Tipo::Implantacao => uml::implantacao(&modulos, &titulo),
        Tipo::Perfil => uml::perfil(programa, &titulo),
        Tipo::CasosDeUso => {
            uml::casos_de_uso(programa, &principal.fonte.texto, principal.base, &titulo)
        }
        Tipo::Atividade => uml::atividade(programa, foco, &titulo)?,
        Tipo::VisaoGeral => uml::visao_geral(programa, &titulo)?,
        Tipo::Sequencia | Tipo::Comunicacao | Tipo::Objetos | Tipo::Estados | Tipo::Tempo => {
            let t = observar(p, pedido)?;
            let mut d = match tipo {
                Tipo::Sequencia => sequencia(&t, foco, &titulo),
                Tipo::Comunicacao => comunicacao(&t, foco, &titulo),
                Tipo::Objetos => t.objetos.clone(),
                Tipo::Estados => estados(&t, foco, &titulo),
                _ => tempo(&t, foco, &titulo),
            };
            d.titulo = titulo;
            if let Some(e) = &t.erro {
                d.avisos.push(format!("o programa parou com um erro: {e}"));
            }
            if t.omitidas > 0 {
                d.avisos.push(format!(
                    "{} chamadas ficaram de fora (o limite é {})",
                    t.omitidas, t.maximo
                ));
            }
            d
        }
    })
}

// ===== observação ==================================================================

/// Quem participa das mensagens.
#[derive(Debug, Clone)]
struct Participante {
    /// Nome mostrado: `ana: ContaCorrente`, `:Dinheiro`, `:programa`.
    nome: String,
    classe: String,
    objeto: Option<u64>,
}

#[derive(Debug, Clone)]
struct Chamada {
    de: usize,
    para: usize,
    rotulo: String,
    criacao: bool,
    resultado: Option<String>,
    falha: Option<String>,
    filhos: Vec<usize>,
    /// Nome do método (para achar o foco).
    metodo: String,
    classe: String,
}

#[derive(Debug, Clone)]
struct Mudanca {
    objeto: usize,
    classe: String,
    campo: String,
    de: Option<String>,
    para: String,
    gatilho: String,
    /// Posição na ordem das chamadas.
    instante: usize,
}

#[derive(Debug, Default)]
struct Traco {
    participantes: Vec<Participante>,
    chamadas: Vec<Chamada>,
    /// Chamadas feitas direto pelo programa principal.
    raizes: Vec<usize>,
    mudancas: Vec<Mudanca>,
    /// Estados possíveis de cada enumeração.
    variantes: HashMap<String, Vec<String>>,
    objetos: Diagrama,
    omitidas: usize,
    maximo: usize,
    erro: Option<String>,
}

struct Quadro {
    profundidade: usize,
    /// Índice da chamada (None: suprimida, dentro da biblioteca ou de `iniciar`).
    chamada: Option<usize>,
    participante: usize,
    /// Receptor e os valores dos campos de enumeração na entrada.
    receptor: Option<gandr_vm::monte::Gc>,
    enums: Vec<(String, String)>,
    construtor: bool,
    /// Chamada a um método da biblioteca embutida (as de dentro ficam de fora).
    embutido: bool,
}

impl Quadro {
    fn vazio(profundidade: usize, participante: usize) -> Quadro {
        Quadro {
            profundidade,
            chamada: None,
            participante,
            receptor: None,
            enums: Vec::new(),
            construtor: false,
            embutido: false,
        }
    }
}

struct Coletor {
    t: Rc<RefCell<Traco>>,
    pilha: Vec<Quadro>,
    /// Trechos dos módulos embutidos (início, fim).
    embutidos: Vec<(u32, u32)>,
    por_objeto: HashMap<u64, usize>,
    por_valor: HashMap<String, usize>,
    ultimo_erro: Option<String>,
}

fn encurtar(t: String) -> String {
    if t.chars().count() > 34 {
        format!("{}...", t.chars().take(32).collect::<String>())
    } else {
        t
    }
}

fn nome_variante(o: &gandr_vm::valor::Objeto) -> Option<String> {
    let v = o.variante?;
    o.classe.variantes.get(v as usize).map(|x| x.0.to_string())
}

/// Campos de enumeração de um objeto: (campo, variante atual).
fn campos_enum(o: &gandr_vm::valor::Objeto) -> Vec<(String, String)> {
    let nomes = o.nomes_campos();
    let campos = o.campos.borrow();
    nomes
        .iter()
        .zip(campos.iter())
        .filter_map(|(n, v)| match v {
            Valor::Objeto(e) if e.classe.tipo == 3 => {
                nome_variante(e).map(|var| (n.to_string(), var))
            }
            _ => None,
        })
        .collect()
}

impl Coletor {
    fn participante_do_objeto(&mut self, o: &gandr_vm::monte::Gc) -> usize {
        let valor = matches!(o.classe.tipo, 2 | 3);
        let chave_valor = o.classe.nome.to_string();
        if valor {
            if let Some(&i) = self.por_valor.get(&chave_valor) {
                return i;
            }
        } else if let Some(&i) = self.por_objeto.get(&o.id) {
            return i;
        }
        let mut t = self.t.borrow_mut();
        let i = t.participantes.len();
        t.participantes.push(Participante {
            nome: format!(":{}", o.classe.nome),
            classe: o.classe.nome.to_string(),
            objeto: (!valor).then_some(o.id),
        });
        if o.classe.tipo == 3 {
            t.variantes.insert(
                o.classe.nome.to_string(),
                o.classe.variantes.iter().map(|v| v.0.to_string()).collect(),
            );
        }
        drop(t);
        if valor {
            self.por_valor.insert(chave_valor, i);
        } else {
            self.por_objeto.insert(o.id, i);
        }
        i
    }

    fn participante_da_classe(&mut self, c: &gandr_vm::valor::ClasseRt) -> usize {
        let valor = matches!(c.tipo, 2 | 3);
        let chave = if valor {
            c.nome.to_string()
        } else {
            format!("classe {}", c.nome)
        };
        if let Some(&i) = self.por_valor.get(&chave) {
            return i;
        }
        let mut t = self.t.borrow_mut();
        let i = t.participantes.len();
        t.participantes.push(Participante {
            nome: if valor {
                format!(":{}", c.nome)
            } else {
                c.nome.to_string()
            },
            classe: c.nome.to_string(),
            objeto: None,
        });
        drop(t);
        self.por_valor.insert(chave, i);
        i
    }

    fn embutido(&self, f: &Proto) -> bool {
        f.spans.iter().find(|s| s.inicio > 0).is_some_and(|s| {
            self.embutidos
                .iter()
                .any(|&(a, b)| s.inicio >= a && s.inicio < b)
        })
    }

    /// Fecha quadros que saíram por exceção (não avisaram o retorno).
    fn podar(&mut self, d: usize) {
        while self.pilha.len() > 1 && self.pilha.last().unwrap().profundidade >= d {
            let q = self.pilha.pop().unwrap();
            if let (Some(c), Some(e)) = (q.chamada, &self.ultimo_erro) {
                let mut t = self.t.borrow_mut();
                if t.chamadas[c].falha.is_none() {
                    t.chamadas[c].falha = Some(e.clone());
                }
            }
            self.fechar(q, None);
        }
    }

    fn fechar(&mut self, q: Quadro, valor: Option<String>) {
        let mut t = self.t.borrow_mut();
        if let Some(c) = q.chamada {
            if valor.is_some() {
                t.chamadas[c].resultado = valor;
            }
        }
        // transições de estado do receptor
        if let (Some(o), Some(c)) = (&q.receptor, q.chamada) {
            let agora = campos_enum(o);
            let instante = t.chamadas.len();
            let gatilho = if q.construtor {
                String::new()
            } else {
                t.chamadas[c].metodo.clone()
            };
            let objeto = q.participante;
            for (campo, novo) in agora {
                let antes = q
                    .enums
                    .iter()
                    .find(|(c, _)| *c == campo)
                    .map(|x| x.1.clone());
                if q.construtor || antes.as_ref() != Some(&novo) {
                    if let Some(Valor::Objeto(e)) = o.campo(&campo) {
                        t.variantes.insert(
                            e.classe.nome.to_string(),
                            e.classe.variantes.iter().map(|v| v.0.to_string()).collect(),
                        );
                        let classe_enum = e.classe.nome.to_string();
                        t.variantes
                            .entry(format!("{}.{campo}", o.classe.nome))
                            .or_insert_with(|| vec![classe_enum]);
                    }
                    t.mudancas.push(Mudanca {
                        objeto,
                        classe: o.classe.nome.to_string(),
                        campo,
                        de: if q.construtor { None } else { antes },
                        para: novo,
                        gatilho: gatilho.clone(),
                        instante,
                    });
                }
            }
        }
    }
}

impl Observador for Coletor {
    fn valores(&self) -> Vec<Valor> {
        self.pilha
            .iter()
            .filter_map(|q| q.receptor.clone().map(Valor::Objeto))
            .collect()
    }
    fn passo(&mut self, _vm: &Vm, _t: Span) -> Controle {
        Controle::Continuar
    }

    fn chamada(&mut self, vm: &Vm, f: &Proto, argumentos: &[Valor]) {
        let d = vm.profundidade();
        self.podar(d);
        let topo = self.pilha.last().unwrap();
        let caller = topo.participante;
        let pai_chamada = topo.chamada;
        let nome = f.nome.to_string();
        // dentro de `iniciar`, de uma chamada suprimida ou da biblioteca embutida,
        // as chamadas ficam de fora
        let suprimido = self.pilha.len() > 1 && (topo.chamada.is_none() || topo.embutido);
        let cheio = {
            let t = self.t.borrow();
            t.chamadas.len() >= t.maximo
        };
        if suprimido || nome.ends_with(".iniciar") || cheio {
            if cheio && !suprimido {
                self.t.borrow_mut().omitidas += 1;
            }
            self.pilha.push(Quadro::vazio(d, caller));
            return;
        }
        let metodo = f.nomes_locais.first().is_some_and(|n| &**n == "isto");
        let receptor = match (metodo, argumentos.first()) {
            (true, Some(Valor::Objeto(o))) => Some(o.clone()),
            _ => None,
        };
        let construtor = nome == "construtor";
        let ja_conhecido = receptor
            .as_ref()
            .is_some_and(|o| self.por_objeto.contains_key(&o.id));
        // método estático: a linha de vida é a própria classe (registros e
        // enumerações dividem a linha com os valores do tipo)
        let estatica = match (&receptor, f.classe) {
            (None, Some(g)) if !metodo && &*f.nome != "anônima" => {
                match vm.globais.get(g as usize) {
                    Some(Valor::Classe(c)) => Some(c.clone()),
                    _ => None,
                }
            }
            _ => None,
        };
        let para = match (&receptor, &estatica) {
            (Some(o), _) => self.participante_do_objeto(o),
            (None, Some(c)) => self.participante_da_classe(c),
            _ => 0,
        };
        let args: Vec<String> = argumentos
            .iter()
            .skip(usize::from(receptor.is_some()))
            .map(|v| encurtar(vm.exibir(v)))
            .collect();
        let classe = receptor
            .as_ref()
            .map(|o| o.classe.nome.to_string())
            .or_else(|| estatica.as_ref().map(|c| c.nome.to_string()))
            .unwrap_or_default();
        let rotulo = if construtor {
            format!("{classe}({})", args.join(", "))
        } else {
            format!("{nome}({})", args.join(", "))
        };
        let enums = receptor.as_deref().map(campos_enum).unwrap_or_default();
        let criacao =
            construtor && !ja_conhecido && receptor.as_ref().is_some_and(|o| o.classe.tipo == 0);
        let mut t = self.t.borrow_mut();
        let id = t.chamadas.len();
        t.chamadas.push(Chamada {
            de: caller,
            para,
            rotulo,
            criacao,
            resultado: None,
            falha: None,
            filhos: Vec::new(),
            metodo: nome,
            classe,
        });
        match pai_chamada {
            Some(pai) => t.chamadas[pai].filhos.push(id),
            None => t.raizes.push(id),
        }
        drop(t);
        let embutido = self.embutido(f);
        self.pilha.push(Quadro {
            profundidade: d,
            chamada: Some(id),
            participante: para,
            receptor,
            enums,
            construtor,
            embutido,
        });
    }

    fn retorno(&mut self, vm: &Vm, valor: &Valor) {
        let d = vm.profundidade() + 1;
        while self.pilha.len() > 1 {
            let topo = self.pilha.last().unwrap();
            if topo.profundidade > d {
                let q = self.pilha.pop().unwrap();
                self.fechar(q, None);
                continue;
            }
            if topo.profundidade == d {
                let q = self.pilha.pop().unwrap();
                let texto = match valor {
                    Valor::Nulo => None,
                    v => Some(encurtar(vm.exibir(v))),
                };
                if q.construtor {
                    self.fechar(q, None);
                } else {
                    self.fechar(q, texto);
                }
            }
            break;
        }
    }

    fn erro(&mut self, vm: &Vm, erro: &ErroExec, _tratado: bool) {
        let d = vm.profundidade();
        let classe = erro
            .valor
            .as_ref()
            .and_then(|v| match v {
                Valor::Objeto(o) => Some(o.classe.nome.to_string()),
                _ => None,
            })
            .unwrap_or_else(|| "erro".into());
        self.ultimo_erro = Some(classe.clone());
        let mut t = self.t.borrow_mut();
        if let Some(q) = self
            .pilha
            .iter()
            .rev()
            .find(|q| q.profundidade <= d && q.chamada.is_some())
        {
            let c = q.chamada.unwrap();
            if t.chamadas[c].falha.is_none() {
                t.chamadas[c].falha = Some(classe);
            }
        }
    }
}

/// Roda o programa observando as chamadas.
fn observar(p: &Projeto, pedido: &Pedido) -> Result<Traco, String> {
    let maximo = if pedido.maximo == 0 {
        MAXIMO_PADRAO
    } else {
        pedido.maximo
    };
    let t = Rc::new(RefCell::new(Traco {
        maximo,
        participantes: vec![Participante {
            nome: ":programa".into(),
            classe: "programa".into(),
            objeto: None,
        }],
        ..Traco::default()
    }));
    let embutidos = p
        .modulos
        .iter()
        .filter(|m| eh_modulo_embutido(m))
        .map(|m| (m.base, m.base + m.fonte.texto.len() as u32 + 1))
        .collect();
    let mut vm = nova_vm(Box::new(Captura::com_entrada(&pedido.entrada)));
    vm.limite_passos = Some(50_000_000);
    vm.observador = Some(Box::new(Coletor {
        t: t.clone(),
        pilha: vec![Quadro::vazio(0, 0)],
        embutidos,
        por_objeto: HashMap::new(),
        por_valor: HashMap::new(),
        ultimo_erro: None,
    }));
    let r = crate::executar_projeto(&mut vm, p);
    vm.observador = None;
    if let Err(e) = &r {
        if e.codigo != "E0000" {
            t.borrow_mut().erro = Some(e.mensagem.clone());
        }
    }
    // nomes das variáveis globais que guardam os objetos
    let nomes: Vec<(String, Valor)> = vm
        .globais
        .iter()
        .enumerate()
        .filter_map(|(i, v)| {
            let n = p.nomes_globais.get(i)?.as_ref()?;
            Some((n.to_string(), v.clone()))
        })
        .collect();
    {
        let mut tr = t.borrow_mut();
        for (nome, v) in &nomes {
            if let Valor::Objeto(o) = v {
                if let Some(pt) = tr
                    .participantes
                    .iter_mut()
                    .find(|pt| pt.objeto == Some(o.id) && pt.nome.starts_with(':'))
                {
                    pt.nome = format!("{nome}: {}", o.classe.nome);
                }
            }
        }
        // anônimos da mesma classe ganham um número
        let mut contagem: HashMap<String, usize> = HashMap::new();
        for pt in tr
            .participantes
            .iter()
            .filter(|pt| pt.objeto.is_some() && pt.nome.starts_with(':'))
        {
            *contagem.entry(pt.classe.clone()).or_default() += 1;
        }
        let mut vistos: HashMap<String, usize> = HashMap::new();
        for pt in tr.participantes.iter_mut() {
            if pt.objeto.is_some() && pt.nome.starts_with(':') && contagem[&pt.classe] > 1 {
                let k = vistos.entry(pt.classe.clone()).or_default();
                *k += 1;
                pt.nome = format!(":{} {k}", pt.classe);
            }
        }
        tr.objetos = objetos(&vm, &nomes);
    }
    drop(vm);
    Rc::try_unwrap(t)
        .map(RefCell::into_inner)
        .map_err(|_| "a observação ainda estava em uso".to_string())
}

// ===== objetos =====================================================================

fn objetos(vm: &Vm, globais: &[(String, Valor)]) -> Diagrama {
    const MAXIMO: usize = 30;
    let mut d = Diagrama::novo(Tipo::Objetos, "", Origem::Execucao);
    let mut ids: HashMap<u64, usize> = HashMap::new();
    let mut fila: Vec<(gandr_vm::monte::Gc, String)> = Vec::new();
    for (nome, v) in globais {
        if nome.starts_with('_') {
            continue;
        }
        match v {
            Valor::Objeto(o) if matches!(o.classe.tipo, 0 | 2) && !o.classe.eh_erro => {
                fila.push((o.clone(), nome.clone()));
            }
            Valor::Vetor(itens) => {
                for (i, x) in itens.borrow().iter().enumerate() {
                    if let Valor::Objeto(o) = x {
                        if o.classe.tipo == 0 {
                            fila.push((o.clone(), format!("{nome}[{i}]")));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let mut arestas: Vec<(usize, usize)> = Vec::new();
    let mut k = 0;
    while k < fila.len() && d.nos.len() < MAXIMO {
        let (o, nome) = fila[k].clone();
        k += 1;
        if ids.contains_key(&o.id) {
            continue;
        }
        let indice = d.nos.len();
        ids.insert(o.id, indice);
        let mut linhas = Vec::new();
        let campos = o.campos.borrow().clone();
        let mut ligar: Vec<(gandr_vm::monte::Gc, String)> = Vec::new();
        for (c, v) in o.nomes_campos().iter().zip(campos.iter()) {
            match v {
                Valor::Objeto(x) if x.classe.tipo == 0 => ligar.push((x.clone(), c.to_string())),
                Valor::Vetor(itens)
                    if itens
                        .borrow()
                        .iter()
                        .any(|x| matches!(x, Valor::Objeto(o) if o.classe.tipo == 0)) =>
                {
                    let itens = itens.borrow();
                    linhas.push(Linha::de(format!("{c} = {} itens", itens.len())));
                    for (i, x) in itens.iter().enumerate() {
                        if let Valor::Objeto(x) = x {
                            if x.classe.tipo == 0 {
                                ligar.push((x.clone(), format!("{c}[{i}]")));
                            }
                        }
                    }
                }
                v => linhas.push(Linha::de(format!("{c} = {}", encurtar(vm.exibir(v))))),
            }
        }
        let rotulo = if nome.is_empty() {
            format!(":{}", o.classe.nome)
        } else {
            format!("{nome}: {}", o.classe.nome)
        };
        let mut n = No {
            id: format!("o{indice}"),
            forma: "objeto".into(),
            nome: rotulo,
            sublinhado: true,
            secoes: vec![linhas],
            ..No::default()
        };
        n.l = uml::largura_caixa(&n.nome, None, &n.secoes);
        n.a = uml::altura_caixa(false, &n.secoes);
        d.nos.push(n);
        for (x, papel) in ligar {
            fila.push((x.clone(), String::new()));
            d.ligacoes.push(Ligacao {
                id: format!("l{}", d.ligacoes.len()),
                tipo: "ligacao_objeto".into(),
                de: format!("o{indice}"),
                para: format!("#{}", x.id),
                mult_para: Some(papel),
                ..Ligacao::default()
            });
        }
    }
    // destinos guardados pelo id do objeto
    d.ligacoes.retain_mut(|g| {
        let id: u64 = g.para[1..].parse().unwrap_or(u64::MAX);
        match ids.get(&id) {
            Some(&i) => {
                arestas.push((g.de[1..].parse().unwrap_or(0), i));
                g.para = format!("o{i}");
                true
            }
            None => false,
        }
    });
    if d.nos.is_empty() {
        d.avisos
            .push("nenhuma variável global guardava um objeto no fim da execução".into());
    }
    if fila.len() > MAXIMO {
        d.avisos.push(format!(
            "só os primeiros {MAXIMO} objetos entraram no diagrama"
        ));
    }
    let tamanhos: Vec<(f64, f64)> = d.nos.iter().map(|n| (n.l, n.a)).collect();
    let c = uml::dispor_camadas(&tamanhos, &arestas, &arestas, 40.0, 70.0, false);
    for (n, (x, y)) in d.nos.iter_mut().zip(c.posicoes) {
        n.x = x;
        n.y = y;
    }
    for (g, p) in d.ligacoes.iter_mut().zip(c.passagens) {
        g.pontos = p;
    }
    d.ancorar(40.0);
    d
}

// ===== sequência ===================================================================

/// A chamada que o foco pede: `sacar`, `Conta.sacar` ou `ContaCorrente.sacar`.
fn achar_foco(t: &Traco, foco: &str) -> Option<usize> {
    // `sacar#2`: a segunda chamada de `sacar`
    if let Some((f, n)) = foco.rsplit_once('#') {
        if let Ok(n) = n.trim().parse::<usize>() {
            let (classe, metodo) = match f.rsplit_once('.') {
                Some((c, m)) => (Some(c), m),
                None => (None, f),
            };
            return t
                .chamadas
                .iter()
                .enumerate()
                .filter(|(_, c)| c.metodo == metodo && classe.is_none_or(|k| c.classe == k))
                .nth(n.max(1) - 1)
                .map(|(i, _)| i);
        }
    }
    let (classe, metodo) = match foco.rsplit_once('.') {
        Some((c, m)) => (Some(c), m),
        None => (None, foco),
    };
    let alvo = if metodo == "construtor" {
        "construtor"
    } else {
        metodo
    };
    let casa = |c: &Chamada| c.metodo == alvo && classe.is_none_or(|k| c.classe == k);
    // uma chamada feita pelo programa principal mostra quem pediu; depois,
    // qualquer uma
    t.chamadas
        .iter()
        .position(|c| casa(c) && c.de == 0)
        .or_else(|| t.chamadas.iter().position(casa))
        .or_else(|| t.chamadas.iter().position(|c| c.metodo == alvo))
}

fn raizes(t: &Traco, foco: Option<&str>, d: &mut Diagrama) -> Vec<usize> {
    if let Some(f) = foco {
        match achar_foco(t, f) {
            Some(i) => return vec![i],
            None => d.avisos.push(format!(
                "o programa não chamou `{f}`; o diagrama mostra a execução inteira"
            )),
        }
    }
    t.raizes.clone()
}

const PASSO: f64 = 34.0;

fn sequencia(t: &Traco, foco: Option<&str>, titulo: &str) -> Diagrama {
    let mut d = Diagrama::novo(Tipo::Sequencia, titulo, Origem::Execucao);
    let raizes = raizes(t, foco, &mut d);
    // ordem dos participantes: quem chama a primeira raiz, depois pela aparição
    /// O que o percurso das chamadas vai juntando para o desenho.
    #[derive(Default)]
    struct Roteiro {
        y: f64,
        ordem: Vec<usize>,
        /// de, para, rótulo, tipo, y
        eventos: Vec<(usize, usize, String, &'static str, f64)>,
        /// participante, y0, y1, nível
        ativacoes: Vec<(usize, f64, f64, usize)>,
        criados: HashMap<usize, f64>,
        abertas: HashMap<usize, usize>,
    }
    fn visitar(t: &Traco, c: usize, r: &mut Roteiro) {
        let Roteiro {
            y,
            ordem,
            eventos,
            criados,
            abertas,
            ..
        } = r;
        let ch = &t.chamadas[c];
        for p in [ch.de, ch.para] {
            if !ordem.contains(&p) {
                ordem.push(p);
            }
        }
        let tipo = if ch.criacao { "criacao" } else { "mensagem" };
        if ch.criacao {
            criados.insert(ch.para, *y);
        }
        eventos.push((ch.de, ch.para, ch.rotulo.clone(), tipo, *y));
        let proprio = ch.de == ch.para;
        let inicio = if proprio {
            *y + 18.0
        } else if ch.criacao {
            *y + CABECA_VIDA / 2.0
        } else {
            *y
        };
        let nivel = *abertas.get(&ch.para).unwrap_or(&0);
        *abertas.entry(ch.para).or_default() += 1;
        *y += PASSO;
        if proprio {
            *y += 16.0;
        }
        for &f in &ch.filhos {
            visitar(t, f, r);
        }
        let Roteiro {
            y,
            eventos,
            ativacoes,
            abertas,
            ..
        } = r;
        let volta = match (&ch.falha, &ch.resultado) {
            (Some(e), _) => Some(format!("falha: {e}")),
            (None, Some(r)) if !ch.criacao => Some(r.clone()),
            _ => None,
        };
        let fim = if let Some(r) = volta {
            if proprio {
                *y - 10.0
            } else {
                eventos.push((ch.para, ch.de, r, "resposta", *y));
                let f = *y;
                *y += PASSO;
                f
            }
        } else {
            (*y - PASSO / 2.0).max(inicio + 16.0)
        };
        if ch.para != 0 {
            ativacoes.push((ch.para, inicio, fim.max(inicio + 16.0), nivel));
        }
        *abertas.get_mut(&ch.para).unwrap() -= 1;
    }
    let mut roteiro = Roteiro {
        y: CABECA_VIDA + 36.0,
        ..Roteiro::default()
    };
    for &r in &raizes {
        visitar(t, r, &mut roteiro);
    }
    let Roteiro {
        y,
        ordem,
        eventos,
        ativacoes,
        criados,
        ..
    } = roteiro;
    if eventos.is_empty() {
        d.avisos
            .push("a execução não chamou nenhum método nem função do programa".into());
        return d;
    }
    let fundo = y + 10.0;
    // larguras e centros
    let larg: Vec<f64> = ordem
        .iter()
        .map(|&p| {
            (largura_texto(&t.participantes[p].nome, 13.0) + 28.0)
                .max(96.0)
                .ceil()
        })
        .collect();
    let pos = |p: usize| ordem.iter().position(|&x| x == p).unwrap();
    let mut centro = vec![0.0f64; ordem.len()];
    for i in 1..ordem.len() {
        centro[i] = centro[i - 1] + (larg[i - 1] + larg[i]) / 2.0 + 40.0;
    }
    for _ in 0..2 {
        for (de, para, rot, tipo, _) in &eventos {
            let mut w = largura_texto(rot, 12.0) + 34.0;
            if *tipo == "criacao" {
                // a seta termina na caixa da cabeça, não no meio da linha
                w += larg[pos(*para)] / 2.0;
            }
            let (a, b) = (pos(*de), pos(*para));
            if a == b {
                if a + 1 < ordem.len() && centro[a + 1] - centro[a] < w + 30.0 {
                    let falta = w + 30.0 - (centro[a + 1] - centro[a]);
                    for c in centro.iter_mut().skip(a + 1) {
                        *c += falta;
                    }
                }
                continue;
            }
            let (i, j) = (a.min(b), a.max(b));
            if centro[j] - centro[i] < w {
                let falta = w - (centro[j] - centro[i]);
                for c in centro.iter_mut().skip(j) {
                    *c += falta;
                }
            }
        }
    }
    for (k, &p) in ordem.iter().enumerate() {
        let topo = criados.get(&p).map_or(0.0, |y| y - CABECA_VIDA / 2.0);
        d.nos.push(No {
            id: format!("v{p}"),
            forma: "linha_vida".into(),
            nome: t.participantes[p].nome.clone(),
            x: centro[k] - larg[k] / 2.0,
            y: topo,
            l: larg[k],
            a: fundo - topo,
            ..No::default()
        });
    }
    for (k, (p, y0, y1, nivel)) in ativacoes.iter().enumerate() {
        let c = centro[pos(*p)];
        d.nos.push(No {
            id: format!("a{k}"),
            forma: "ativacao".into(),
            pai: Some(format!("v{p}")),
            x: c - 6.0 + *nivel as f64 * 6.0,
            y: *y0,
            l: 12.0,
            a: y1 - y0,
            ..No::default()
        });
    }
    for (k, (de, para, rot, tipo, y)) in eventos.into_iter().enumerate() {
        let mut g = Ligacao::nova(
            format!("m{k}"),
            tipo,
            &format!("v{de}"),
            &format!("v{para}"),
        )
        .com_rotulo(rot);
        g.y = Some(y);
        d.ligacoes.push(g);
    }
    d.ancorar(40.0);
    d
}

/// Texto do diagrama de sequência para o Mermaid (`sequenceDiagram`).
pub fn sequencia_mermaid(d: &Diagrama) -> String {
    let mut s = String::from("sequenceDiagram\n");
    let vidas: Vec<&No> = d
        .nos
        .iter()
        .filter(|n| n.forma.starts_with("linha_vida"))
        .collect();
    let alias = |id: &str| id.replace(['-', '.'], "_");
    let criados: Vec<&str> = d
        .ligacoes
        .iter()
        .filter(|g| g.tipo == "criacao")
        .map(|g| g.para.as_str())
        .collect();
    for v in &vidas {
        if !criados.contains(&v.id.as_str()) {
            s.push_str(&format!("    participant {} as {}\n", alias(&v.id), v.nome));
        }
    }
    // eventos ordenados pela altura: mensagens, depois ativações que começam,
    // depois as que terminam
    let mut ev: Vec<(f64, u8, String)> = Vec::new();
    for g in &d.ligacoes {
        let Some(y) = g.y else { continue };
        let seta = match g.tipo.as_str() {
            "resposta" => "-->>",
            "assincrona" => "-)",
            _ => "->>",
        };
        let mut linha = String::new();
        if g.tipo == "criacao" {
            if let Some(v) = d.no(&g.para) {
                linha.push_str(&format!(
                    "    create participant {} as {}\n",
                    alias(&v.id),
                    v.nome
                ));
            }
        }
        linha.push_str(&format!(
            "    {}{seta}{}: {}\n",
            alias(&g.de),
            alias(&g.para),
            g.rotulo.as_deref().unwrap_or("").replace(';', ",")
        ));
        ev.push((y, 1, linha));
    }
    for a in d.nos.iter().filter(|n| n.forma == "ativacao") {
        let Some(p) = &a.pai else { continue };
        ev.push((a.y, 2, format!("    activate {}\n", alias(p))));
        ev.push((a.y + a.a, 0, format!("    deactivate {}\n", alias(p))));
    }
    ev.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    // um "deactivate" na mesma altura da resposta vem depois dela
    let mut i = 0;
    while i + 1 < ev.len() {
        if ev[i].1 == 0 && ev[i + 1].1 == 1 && (ev[i].0 - ev[i + 1].0).abs() < 0.5 {
            ev.swap(i, i + 1);
        }
        i += 1;
    }
    for (_, _, l) in ev {
        s.push_str(&l);
    }
    s
}

// ===== comunicação =================================================================

fn comunicacao(t: &Traco, foco: Option<&str>, titulo: &str) -> Diagrama {
    const MAX_POR_LIGACAO: usize = 4;
    let mut d = Diagrama::novo(Tipo::Comunicacao, titulo, Origem::Execucao);
    let mut raizes = raizes(t, foco, &mut d);
    // a execução inteira num diagrama de comunicação vira um novelo: sem foco,
    // fica a chamada do programa com mais mensagens dentro
    if foco.is_none() && raizes.len() > 1 {
        fn tamanho(t: &Traco, c: usize) -> usize {
            1 + t.chamadas[c]
                .filhos
                .iter()
                .map(|&f| tamanho(t, f))
                .sum::<usize>()
        }
        if let Some(&maior) = raizes
            .iter()
            .max_by_key(|&&r| (tamanho(t, r), std::cmp::Reverse(r)))
        {
            let ch = &t.chamadas[maior];
            let nome = if ch.classe.is_empty() {
                ch.metodo.clone()
            } else {
                format!("{}.{}", ch.classe, ch.metodo)
            };
            d.avisos.push(format!(
                "mostrando a chamada com mais mensagens, `{nome}`; escolha outra no foco"
            ));
            raizes = vec![maior];
        }
    }
    let mut ordem: Vec<usize> = Vec::new();
    /// Par de objetos, as mensagens entre eles e quantas foram em cada sentido.
    type Par = ((usize, usize), Vec<Mensagem>, [usize; 2]);
    let mut pares: Vec<Par> = Vec::new();
    fn numerar(t: &Traco, c: usize, numero: String, ordem: &mut Vec<usize>, pares: &mut Vec<Par>) {
        let ch = &t.chamadas[c];
        for p in [ch.de, ch.para] {
            if !ordem.contains(&p) {
                ordem.push(p);
            }
        }
        let chave = (ch.de.min(ch.para), ch.de.max(ch.para));
        let texto = format!("{numero}: {}", ch.rotulo);
        let k = match pares.iter().position(|x| x.0 == chave) {
            Some(k) => k,
            None => {
                pares.push((chave, Vec::new(), [0, 0]));
                pares.len() - 1
            }
        };
        let ida = ch.de == chave.0;
        let neste_sentido = pares[k].1.iter().filter(|m| m.ida == ida).count();
        if neste_sentido < MAX_POR_LIGACAO {
            pares[k].1.push(Mensagem { texto, ida });
        } else {
            pares[k].2[usize::from(!ida)] += 1;
        }
        for (i, &f) in ch.filhos.iter().enumerate() {
            numerar(t, f, format!("{numero}.{}", i + 1), ordem, pares);
        }
    }
    for (i, &r) in raizes.iter().enumerate() {
        numerar(t, r, format!("{}", i + 1), &mut ordem, &mut pares);
    }
    if ordem.is_empty() {
        d.avisos
            .push("a execução não chamou nenhum método nem função do programa".into());
        return d;
    }
    // em círculo, o primeiro à esquerda
    let n = ordem.len();
    let raio = (90.0 * n as f64).clamp(170.0, 520.0);
    for (k, &p) in ordem.iter().enumerate() {
        let nome = t.participantes[p].nome.clone();
        let l = (largura_texto(&nome, 13.0) + 32.0).max(100.0).ceil();
        let ang = std::f64::consts::PI + k as f64 * 2.0 * std::f64::consts::PI / n as f64;
        let (cx, cy) = (raio * ang.cos(), raio * 0.62 * ang.sin());
        d.nos.push(No {
            id: format!("v{p}"),
            forma: "objeto".into(),
            nome,
            x: cx - l / 2.0,
            y: cy - 20.0,
            l,
            a: 40.0,
            ..No::default()
        });
    }
    for (k, ((a, b), mut ms, resto)) in pares.into_iter().enumerate() {
        for (i, r) in resto.into_iter().enumerate() {
            if r > 0 {
                ms.push(Mensagem {
                    texto: format!("e mais {r}"),
                    ida: i == 0,
                });
            }
        }
        d.ligacoes.push(Ligacao {
            id: format!("l{k}"),
            tipo: "ligacao_objeto".into(),
            de: format!("v{a}"),
            para: format!("v{b}"),
            mensagens: ms,
            ..Ligacao::default()
        });
    }
    d.ancorar(60.0);
    d
}

// ===== estados e tempo =============================================================

/// (classe, campo) escolhido: pelo foco (`Classe`, `Classe.campo` ou o nome da
/// enumeração) ou o que mais mudou.
fn par_de_estados(t: &Traco, foco: Option<&str>) -> Option<(String, String)> {
    let mut contagem: Vec<((String, String), usize)> = Vec::new();
    for m in &t.mudancas {
        let chave = (m.classe.clone(), m.campo.clone());
        match contagem.iter_mut().find(|x| x.0 == chave) {
            Some(x) => x.1 += 1,
            None => contagem.push((chave, 1)),
        }
    }
    if let Some(f) = foco {
        let (c, campo) = match f.split_once('.') {
            Some((c, k)) => (c, Some(k)),
            None => (f, None),
        };
        let enum_de = |k: &(String, String)| {
            t.variantes
                .get(&format!("{}.{}", k.0, k.1))
                .and_then(|v| v.first())
                .cloned()
        };
        if let Some(x) = contagem.iter().find(|x| {
            (x.0 .0 == c && campo.is_none_or(|k| x.0 .1 == k))
                || enum_de(&x.0).as_deref() == Some(c)
        }) {
            return Some(x.0.clone());
        }
    }
    contagem.sort_by_key(|c| std::cmp::Reverse(c.1));
    contagem.first().map(|x| x.0.clone())
}

fn variantes_do_par(t: &Traco, par: &(String, String)) -> Vec<String> {
    t.variantes
        .get(&format!("{}.{}", par.0, par.1))
        .and_then(|v| v.first())
        .and_then(|e| t.variantes.get(e))
        .cloned()
        .unwrap_or_default()
}

fn sem_estados(d: &mut Diagrama) {
    d.avisos.push(
        "nenhum objeto teve um campo de enumeração durante a execução; os estados vêm de um campo cujo tipo é uma enumeração (veja exemplos/poo/biblioteca.gandr)"
            .into(),
    );
}

fn estados(t: &Traco, foco: Option<&str>, titulo: &str) -> Diagrama {
    let mut d = Diagrama::novo(Tipo::Estados, titulo, Origem::Execucao);
    let Some(par) = par_de_estados(t, foco) else {
        sem_estados(&mut d);
        return d;
    };
    let mut nomes = variantes_do_par(t, &par);
    let mudancas: Vec<&Mudanca> = t
        .mudancas
        .iter()
        .filter(|m| m.classe == par.0 && m.campo == par.1)
        .collect();
    for m in &mudancas {
        for e in m.de.iter().chain([&m.para]) {
            if !nomes.contains(e) {
                nomes.push(e.clone());
            }
        }
    }
    let visitados: Vec<&String> = mudancas
        .iter()
        .flat_map(|m| m.de.iter().chain([&m.para]))
        .collect();
    let nao: Vec<&String> = nomes.iter().filter(|n| !visitados.contains(n)).collect();
    if !nao.is_empty() {
        d.avisos.push(format!(
            "estados que esta execução não visitou: {}",
            nao.iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    d.nos.push(No {
        id: "ini".into(),
        forma: "inicial".into(),
        l: 24.0,
        a: 24.0,
        ..No::default()
    });
    for (k, nome) in nomes.iter().enumerate() {
        d.nos.push(No {
            id: format!("e{k}"),
            forma: "estado".into(),
            nome: nome.clone(),
            l: (largura_texto(nome, 13.0) + 48.0).max(120.0).ceil(),
            a: 48.0,
            ..No::default()
        });
    }
    let indice = |nome: &str| nomes.iter().position(|n| n == nome).unwrap() + 1;
    let mut trans: Vec<(usize, usize, String)> = Vec::new();
    for m in &mudancas {
        let de = m.de.as_deref().map_or(0, indice);
        let para = indice(&m.para);
        let rot = if de == 0 {
            String::new()
        } else {
            m.gatilho.clone()
        };
        if !trans.iter().any(|x| x.0 == de && x.1 == para && x.2 == rot) {
            trans.push((de, para, rot));
        }
    }
    // gatilhos iguais entre os mesmos estados ficam numa ligação só
    let mut juntas: Vec<(usize, usize, Vec<String>)> = Vec::new();
    for (de, para, rot) in trans {
        match juntas.iter_mut().find(|x| x.0 == de && x.1 == para) {
            Some(x) => {
                if !rot.is_empty() {
                    x.2.push(rot)
                }
            }
            None => juntas.push((de, para, if rot.is_empty() { vec![] } else { vec![rot] })),
        }
    }
    let arestas: Vec<(usize, usize)> = juntas.iter().map(|x| (x.0, x.1)).collect();
    for (k, (de, para, rots)) in juntas.iter().enumerate() {
        d.ligacoes.push(
            Ligacao::nova(
                format!("t{k}"),
                "transicao",
                &d.nos[*de].id.clone(),
                &d.nos[*para].id.clone(),
            )
            .com_rotulo(rots.join(", ")),
        );
    }
    let tamanhos: Vec<(f64, f64)> = d.nos.iter().map(|n| (n.l, n.a)).collect();
    let acima: Vec<(usize, usize)> = arestas.iter().copied().filter(|(a, b)| a != b).collect();
    let c = uml::dispor_camadas(&tamanhos, &acima, &[], 90.0, 80.0, false);
    for (n, (x, y)) in d.nos.iter_mut().zip(c.posicoes) {
        n.x = x;
        n.y = y;
    }
    afastar_paralelas(&mut d);
    d.ancorar(40.0);
    d
}

/// Ligações de ida e volta entre os mesmos dois nós ganham uma curva para cada
/// lado, para não ficarem uma em cima da outra.
fn afastar_paralelas(d: &mut Diagrama) {
    let centros: HashMap<String, (f64, f64)> = d
        .nos
        .iter()
        .map(|n| (n.id.clone(), (n.x + n.l / 2.0, n.y + n.a / 2.0)))
        .collect();
    let pares: Vec<(String, String)> = d
        .ligacoes
        .iter()
        .map(|g| (g.de.clone(), g.para.clone()))
        .collect();
    for g in &mut d.ligacoes {
        if g.de == g.para || !g.pontos.is_empty() {
            continue;
        }
        let volta = pares.iter().any(|(a, b)| *a == g.para && *b == g.de);
        let atravessa = {
            let (a, b) = (centros[&g.de], centros[&g.para]);
            d_atravessa(&centros, &g.de, &g.para, a, b)
        };
        if !volta && !atravessa {
            continue;
        }
        let (a, b) = (centros[&g.de], centros[&g.para]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = (dx * dx + dy * dy).sqrt().max(1.0);
        let desvio = if atravessa && !volta { 70.0 } else { 26.0 };
        let (nx, ny) = (-dy / len * desvio, dx / len * desvio);
        g.pontos = vec![((a.0 + b.0) / 2.0 + nx, (a.1 + b.1) / 2.0 + ny)];
    }
}

/// A reta entre dois nós passa pelo centro de outro nó?
fn d_atravessa(
    centros: &HashMap<String, (f64, f64)>,
    de: &str,
    para: &str,
    a: (f64, f64),
    b: (f64, f64),
) -> bool {
    centros.iter().any(|(id, &(cx, cy))| {
        if id == de || id == para {
            return false;
        }
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = dx * dx + dy * dy;
        if len2 < 1.0 {
            return false;
        }
        let u = ((cx - a.0) * dx + (cy - a.1) * dy) / len2;
        if !(0.05..=0.95).contains(&u) {
            return false;
        }
        let (px, py) = (a.0 + u * dx, a.1 + u * dy);
        ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() < 22.0
    })
}

/// Texto do diagrama de estados para o Mermaid (`stateDiagram-v2`).
pub fn estados_mermaid(d: &Diagrama) -> String {
    let mut s = String::from("stateDiagram-v2\n");
    let nome = |id: &str| -> String {
        match d.no(id) {
            Some(n) if n.forma == "inicial" || n.forma == "final" => "[*]".into(),
            Some(n) => n.nome.replace(' ', "_"),
            None => id.into(),
        }
    };
    for g in &d.ligacoes {
        let r = g
            .rotulo
            .as_deref()
            .map(|r| format!(" : {r}"))
            .unwrap_or_default();
        s.push_str(&format!("    {} --> {}{r}\n", nome(&g.de), nome(&g.para)));
    }
    s
}

fn tempo(t: &Traco, foco: Option<&str>, titulo: &str) -> Diagrama {
    const MAX_LINHAS: usize = 5;
    let mut d = Diagrama::novo(Tipo::Tempo, titulo, Origem::Execucao);
    let Some(par) = par_de_estados(t, foco) else {
        sem_estados(&mut d);
        return d;
    };
    let nomes = variantes_do_par(t, &par);
    let mudancas: Vec<&Mudanca> = t
        .mudancas
        .iter()
        .filter(|m| m.classe == par.0 && m.campo == par.1)
        .collect();
    let mut objetos: Vec<usize> = Vec::new();
    for m in &mudancas {
        if !objetos.contains(&m.objeto) {
            objetos.push(m.objeto);
        }
    }
    if objetos.len() > MAX_LINHAS {
        d.avisos.push(format!(
            "{} objetos mudaram de estado; o diagrama mostra os {MAX_LINHAS} primeiros",
            objetos.len()
        ));
        objetos.truncate(MAX_LINHAS);
    }
    let ultimo = mudancas
        .iter()
        .map(|m| m.instante)
        .max()
        .unwrap_or(1)
        .max(1) as f64;
    let escala = (640.0 / ultimo).clamp(10.0, 60.0);
    let largura = 120.0 + 12.0 + ultimo * escala + 90.0;
    let mut y = 0.0;
    for (k, &o) in objetos.iter().enumerate() {
        let estados: Vec<Linha> = nomes.iter().map(|n| Linha::de(n.clone())).collect();
        let mut serie = Vec::new();
        let mut eventos = Vec::new();
        for m in mudancas.iter().filter(|m| m.objeto == o) {
            let e = nomes.iter().position(|n| *n == m.para).unwrap_or(0);
            serie.push((m.instante as f64 * escala, e));
            eventos.push(Linha::de(m.gatilho.clone()));
        }
        let a = 34.0 + nomes.len().max(1) as f64 * 28.0 + 26.0;
        d.nos.push(No {
            id: format!("l{k}"),
            forma: "linha_tempo".into(),
            nome: t.participantes[o].nome.clone(),
            secoes: vec![estados, eventos],
            serie,
            x: 0.0,
            y,
            l: largura,
            a,
            ..No::default()
        });
        y += a + 14.0;
    }
    d.ancorar(40.0);
    d
}
