//! Teste de mesa: a tabela que o aluno faz no papel, uma linha para cada vez
//! que uma variável muda de valor ou o programa escreve algo.
//!
//! A tabela sai de uma reexecução determinística da viagem
//! ([`crate::viagem::Reexecucao`]): nada fica guardado entre um pedaço e
//! outro, então um programa de milhões de passos gera a tabela aos pedaços,
//! sem segurar a memória de cada passo.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use gandr_diagnosticos::Span;
use gandr_vm::{Caixa, Controle, Numeracao, Observador, Retrato, Visto, Vm};

use crate::viagem::Reexecucao;
use crate::Projeto;

/// Até que profundidade um valor dentro de outro aparece por extenso.
const PROFUNDIDADE: usize = 3;
/// Itens de um vetor mostrados antes das reticências.
const ITENS: usize = 64;

/// O valor de uma variável numa célula da tabela.
#[derive(Debug, Clone, PartialEq)]
pub struct Celula {
    /// Como o valor aparece no código: `3`, `"oi"`, `[1, 2, 3]`.
    pub texto: String,
    /// Vetores (e vetores de vetores) também vão como grade, para o editor
    /// desenhar as casas e destacar a que mudou.
    pub grade: Option<Grade>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Grade {
    Vetor(Vec<String>),
    Matriz(Vec<Vec<String>>),
}

/// Uma linha da tabela: o que a linha de código do passo anterior mudou.
#[derive(Debug, Clone)]
pub struct LinhaMesa {
    /// O passo em que a mudança já aparece na memória (contado de 0).
    pub passo: usize,
    /// O trecho que causou a mudança (o passo anterior).
    pub trecho: Span,
    /// Só as colunas que mudaram, na ordem em que aparecem na memória.
    pub valores: Vec<(String, Celula)>,
    /// O que o programa escreveu nesse intervalo.
    pub saida: String,
}

/// Um pedaço da tabela.
#[derive(Debug, Clone)]
pub struct PedacoMesa {
    pub linhas: Vec<LinhaMesa>,
    /// Passo de onde continuar; `None` quando a execução acabou.
    pub proximo: Option<usize>,
}

fn texto_de(v: &Visto, montao: &BTreeMap<u64, &Caixa>, fundo: usize) -> String {
    match v {
        Visto::Simples { texto, .. } => texto.clone(),
        Visto::Ref(id) => match montao.get(id) {
            None => format!("#{id}"),
            Some(_) if fundo == 0 => "[...]".to_string(),
            Some(c) => texto_da_caixa(c, montao, fundo - 1),
        },
    }
}

fn lista(xs: &[Visto], montao: &BTreeMap<u64, &Caixa>, fundo: usize) -> String {
    let mut partes: Vec<String> = xs
        .iter()
        .take(ITENS)
        .map(|x| texto_de(x, montao, fundo))
        .collect();
    if xs.len() > ITENS {
        partes.push("...".into());
    }
    partes.join(", ")
}

fn texto_da_caixa(c: &Caixa, montao: &BTreeMap<u64, &Caixa>, fundo: usize) -> String {
    match c {
        Caixa::Vetor(xs) => format!("[{}]", lista(xs, montao, fundo)),
        Caixa::Tupla(xs) => format!("({})", lista(xs, montao, fundo)),
        Caixa::Conjunto(xs) => format!("{{{}}}", lista(xs, montao, fundo)),
        Caixa::Dicionario(xs) => {
            let partes: Vec<String> = xs
                .iter()
                .take(ITENS)
                .map(|(k, v)| {
                    format!(
                        "{}: {}",
                        texto_de(k, montao, fundo),
                        texto_de(v, montao, fundo)
                    )
                })
                .collect();
            format!("{{{}}}", partes.join(", "))
        }
        Caixa::Objeto { classe, campos } => {
            let partes: Vec<String> = campos
                .iter()
                .map(|(n, v)| format!("{n}: {}", texto_de(v, montao, fundo)))
                .collect();
            format!("{classe}{{{}}}", partes.join(", "))
        }
        Caixa::Funcao(n) => format!("função {n}"),
    }
}

fn grade_de(v: &Visto, montao: &BTreeMap<u64, &Caixa>) -> Option<Grade> {
    let Visto::Ref(id) = v else { return None };
    let Some(Caixa::Vetor(xs)) = montao.get(id) else {
        return None;
    };
    if xs.len() > ITENS {
        return None;
    }
    let linhas: Option<Vec<&Vec<Visto>>> = xs
        .iter()
        .map(|x| match x {
            Visto::Ref(i) => match montao.get(i) {
                Some(Caixa::Vetor(ys)) if ys.len() <= ITENS => Some(ys),
                _ => None,
            },
            _ => None,
        })
        .collect();
    match linhas {
        Some(ls) if !ls.is_empty() => Some(Grade::Matriz(
            ls.iter()
                .map(|ys| {
                    ys.iter()
                        .map(|y| texto_de(y, montao, PROFUNDIDADE))
                        .collect()
                })
                .collect(),
        )),
        _ => Some(Grade::Vetor(
            xs.iter()
                .map(|x| texto_de(x, montao, PROFUNDIDADE))
                .collect(),
        )),
    }
}

/// As colunas da memória num instante: as globais pelo nome, as variáveis do
/// programa principal pelo nome e as de uma função como `função.nome` (com
/// recursão, vale o quadro mais recente).
pub fn colunas(r: &Retrato) -> Vec<(String, Celula)> {
    let montao: BTreeMap<u64, &Caixa> = r.montao.iter().map(|(id, c)| (*id, c)).collect();
    let mut vistas: Vec<(String, Celula)> = Vec::new();
    let mut por_nome: BTreeMap<String, usize> = BTreeMap::new();
    let mut por = |nome: String, v: &Visto| {
        let c = Celula {
            texto: texto_de(v, &montao, PROFUNDIDADE),
            grade: grade_de(v, &montao),
        };
        match por_nome.get(&nome) {
            Some(&i) => vistas[i].1 = c,
            None => {
                por_nome.insert(nome.clone(), vistas.len());
                vistas.push((nome, c));
            }
        }
    };
    for (n, v) in &r.globais {
        por(n.to_string(), v);
    }
    for (i, q) in r.quadros.iter().enumerate() {
        for (n, v) in &q.variaveis {
            let nome = if i == 0 {
                n.to_string()
            } else {
                format!("{}.{n}", q.funcao)
            };
            por(nome, v);
        }
    }
    vistas
}

fn mudancas(antes: &[(String, Celula)], agora: &[(String, Celula)]) -> Vec<(String, Celula)> {
    let velhos: BTreeMap<&str, &Celula> = antes.iter().map(|(n, c)| (n.as_str(), c)).collect();
    agora
        .iter()
        .filter(|(n, c)| velhos.get(n.as_str()) != Some(&c))
        .cloned()
        .collect()
}

type Anterior = Option<(Span, Vec<(String, Celula)>, usize)>;

struct Mesa {
    k: Rc<Cell<usize>>,
    de: usize,
    ate: usize,
    maximo: usize,
    numeracao: Numeracao,
    saida: Rc<RefCell<String>>,
    anterior: Rc<RefCell<Anterior>>,
    linhas: Rc<RefCell<Vec<LinhaMesa>>>,
    parou_em: Rc<RefCell<Option<usize>>>,
}

impl Observador for Mesa {
    fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle {
        let k = self.k.get();
        self.k.set(k + 1);
        if k > self.ate || self.linhas.borrow().len() >= self.maximo {
            *self.parou_em.borrow_mut() = Some(k);
            return Controle::Parar;
        }
        // A linha do passo `de` compara com o passo anterior, então a
        // memória começa a ser lida um passo antes.
        if k + 1 < self.de {
            return Controle::Continuar;
        }
        let agora = colunas(&vm.retrato(&mut self.numeracao));
        let escrito = self.saida.borrow().len();
        if k >= self.de {
            let anterior = self.anterior.borrow();
            let (trecho_antes, antes, escrito_antes) = match &*anterior {
                Some((t, a, e)) => (*t, a.as_slice(), *e),
                None => (trecho, &[][..], 0),
            };
            let valores = mudancas(antes, &agora);
            let saida = self
                .saida
                .borrow()
                .get(escrito_antes..escrito)
                .unwrap_or("")
                .to_string();
            if k > 0 && (!valores.is_empty() || !saida.is_empty()) {
                self.linhas.borrow_mut().push(LinhaMesa {
                    passo: k,
                    trecho: trecho_antes,
                    valores,
                    saida,
                });
            }
        }
        *self.anterior.borrow_mut() = Some((trecho, agora, escrito));
        Controle::Continuar
    }
}

/// As linhas da tabela entre os passos `de` e `ate` (inclusive), até
/// `maximo` linhas. Quando a execução acaba no intervalo, a última linha diz
/// o que a última instrução escreveu e mudou.
pub fn mesa_entre(p: &Projeto, r: &Reexecucao, de: usize, ate: usize, maximo: usize) -> PedacoMesa {
    let saida = Rc::new(RefCell::new(String::new()));
    let linhas = Rc::new(RefCell::new(Vec::new()));
    let parou_em = Rc::new(RefCell::new(None));
    let anterior = Rc::new(RefCell::new(None));
    let passos = Rc::new(Cell::new(0));
    let maximo = maximo.max(1);
    let mut vm = r.maquina(p, saida.clone());
    vm.observador = Some(Box::new(Mesa {
        k: passos.clone(),
        de,
        ate,
        maximo,
        numeracao: Numeracao::default(),
        saida: saida.clone(),
        anterior: anterior.clone(),
        linhas: linhas.clone(),
        parou_em: parou_em.clone(),
    }));
    let _ = crate::executar_projeto(&mut vm, p);
    vm.observador = None;
    let parou = *parou_em.borrow();
    // A execução acabou no intervalo: falta o efeito da última instrução.
    if parou.is_none() && passos.get() > de {
        if let Some((trecho, antes, escrito)) = anterior.borrow_mut().take() {
            let mut numeracao = Numeracao::default();
            let fim = colunas(&vm.retrato(&mut numeracao));
            // Só as variáveis que ainda existem (as locais já saíram).
            let valores: Vec<(String, Celula)> = mudancas(&antes, &fim)
                .into_iter()
                .filter(|(n, _)| antes.iter().any(|(a, _)| a == n))
                .collect();
            let resto = saida.borrow().get(escrito..).unwrap_or("").to_string();
            if (!valores.is_empty() || !resto.is_empty()) && linhas.borrow().len() < maximo {
                linhas.borrow_mut().push(LinhaMesa {
                    passo: passos.get(),
                    trecho,
                    valores,
                    saida: resto,
                });
            }
        }
    }
    drop(vm);
    let linhas = Rc::try_unwrap(linhas)
        .map(RefCell::into_inner)
        .unwrap_or_else(|rc| rc.borrow().clone());
    PedacoMesa {
        linhas,
        proximo: parou,
    }
}
