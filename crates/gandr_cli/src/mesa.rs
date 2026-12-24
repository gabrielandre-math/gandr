//! Teste de mesa: a tabela que o aluno faz no papel, uma linha para cada vez
//! que uma variável muda de valor ou o programa escreve algo.
//!
//! A tabela sai de uma reexecução determinística da viagem
//! ([`crate::viagem::Reexecucao`]): nada fica guardado entre um pedaço e
//! outro, então um programa de milhões de passos gera a tabela aos pedaços,
//! sem segurar a memória de cada passo.
//!
//! Os passos dentro da biblioteca escrita em Gandr (`estruturas`,
//! `algoritmos`) não viram linhas: o aluno chamou `p.empilhar(3)` e quer ver
//! a pilha com o 3, não as linhas de dentro de `empilhar`. O efeito dessas
//! operações aparece na linha do aluno que fez a chamada, e as variáveis
//! locais das funções da biblioteca não viram colunas.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use gandr_diagnosticos::Span;
use gandr_vm::{Caixa, Controle, Numeracao, Observador, Retrato, Visto, Vm};

use crate::rastreio::passa_de;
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

/// As estruturas da biblioteca cujo `paraTexto` o desenho sabe escrever igual
/// (o teste `teste_de_mesa_escreve_cada_estrutura_como_o_escreva` confere).
/// As outras (FilaDePrioridade, rubro-negra, conjunto...) seguem com os campos.
const ESCRITAS_PELO_DESENHO: &[&str] = &[
    "Pilha",
    "Fila",
    "Deque",
    "FilaCircular",
    "ListaLigada",
    "ListaDuplamenteLigada",
    "ListaCircular",
    "Heap",
    "ArvoreBinaria",
    "ArvoreBinariaDeBusca",
    "ArvoreAVL",
];

/// O montão de um retrato, com o texto curto das estruturas da biblioteca.
struct Leitura<'a> {
    montao: BTreeMap<u64, &'a Caixa>,
    /// Objetos das estruturas da biblioteca como o aluno as vê escritas
    /// (`Pilha[3, 5]`, `1 -> 2 -> nulo`), e não com os campos de dentro.
    curtos: BTreeMap<u64, String>,
}

impl<'a> Leitura<'a> {
    fn de(r: &'a Retrato, classes: &BTreeSet<String>) -> Self {
        let montao: BTreeMap<u64, &Caixa> = r.montao.iter().map(|(id, c)| (*id, &**c)).collect();
        let mut curtos = BTreeMap::new();
        if !classes.is_empty() {
            for (id, c) in &r.montao {
                let Caixa::Objeto { classe, .. } = &**c else {
                    continue;
                };
                if !classes.contains(&**classe) || !ESCRITAS_PELO_DESENHO.contains(&&**classe) {
                    continue;
                }
                let curto =
                    gandr_vm::desenho::desenho_do_objeto(r, *id).and_then(|d| d.em_linha(classe));
                if let Some(t) = curto {
                    curtos.insert(*id, t);
                }
            }
        }
        Leitura { montao, curtos }
    }
}

fn texto_de(v: &Visto, l: &Leitura, fundo: usize) -> String {
    match v {
        Visto::Simples { texto, .. } => texto.clone(),
        Visto::Ref(id) if l.curtos.contains_key(id) => l.curtos[id].clone(),
        Visto::Ref(id) => match l.montao.get(id) {
            None => format!("#{id}"),
            Some(_) if fundo == 0 => "[...]".to_string(),
            Some(c) => texto_da_caixa(c, l, fundo - 1),
        },
    }
}

fn lista(xs: &[Visto], l: &Leitura, fundo: usize) -> String {
    let mut partes: Vec<String> = xs
        .iter()
        .take(ITENS)
        .map(|x| texto_de(x, l, fundo))
        .collect();
    if xs.len() > ITENS {
        partes.push("...".into());
    }
    partes.join(", ")
}

fn texto_da_caixa(c: &Caixa, l: &Leitura, fundo: usize) -> String {
    match c {
        Caixa::Vetor(xs) => format!("[{}]", lista(xs, l, fundo)),
        Caixa::Tupla(xs) => format!("({})", lista(xs, l, fundo)),
        Caixa::Conjunto(xs) => format!("{{{}}}", lista(xs, l, fundo)),
        Caixa::Dicionario(xs) => {
            let partes: Vec<String> = xs
                .iter()
                .take(ITENS)
                .map(|(k, v)| format!("{}: {}", texto_de(k, l, fundo), texto_de(v, l, fundo)))
                .collect();
            format!("{{{}}}", partes.join(", "))
        }
        Caixa::Objeto { classe, campos } => {
            let partes: Vec<String> = campos
                .iter()
                .map(|(n, v)| format!("{n}: {}", texto_de(v, l, fundo)))
                .collect();
            format!("{classe}{{{}}}", partes.join(", "))
        }
        Caixa::Funcao(n) => format!("função {n}"),
        Caixa::Nativo(n) => n.curto(),
    }
}

fn grade_de(v: &Visto, l: &Leitura) -> Option<Grade> {
    let Visto::Ref(id) = v else { return None };
    let Some(Caixa::Vetor(xs)) = l.montao.get(id) else {
        return None;
    };
    if xs.len() > ITENS {
        return None;
    }
    let linhas: Option<Vec<&Vec<Visto>>> = xs
        .iter()
        .map(|x| match x {
            Visto::Ref(i) => match l.montao.get(i) {
                Some(Caixa::Vetor(ys)) if ys.len() <= ITENS => Some(ys),
                _ => None,
            },
            _ => None,
        })
        .collect();
    match linhas {
        Some(ls) if !ls.is_empty() => Some(Grade::Matriz(
            ls.iter()
                .map(|ys| ys.iter().map(|y| texto_de(y, l, PROFUNDIDADE)).collect())
                .collect(),
        )),
        _ => Some(Grade::Vetor(
            xs.iter().map(|x| texto_de(x, l, PROFUNDIDADE)).collect(),
        )),
    }
}

/// As colunas da memória num instante: as globais pelo nome, as variáveis do
/// programa principal pelo nome e as de uma função como `função.nome` (com
/// recursão, vale o quadro mais recente).
pub fn colunas(r: &Retrato) -> Vec<(String, Celula)> {
    colunas_sem(r, &BTreeSet::new(), |_| false)
}

/// Como [`colunas`], sem os quadros das funções em que `fora` diz sim (as da
/// biblioteca, pelo trecho em que estão).
fn colunas_sem(
    r: &Retrato,
    classes: &BTreeSet<String>,
    fora: impl Fn(Span) -> bool,
) -> Vec<(String, Celula)> {
    let leitura = Leitura::de(r, classes);
    let mut vistas: Vec<(String, Celula)> = Vec::new();
    let mut por_nome: BTreeMap<String, usize> = BTreeMap::new();
    let mut por = |nome: String, v: &Visto| {
        let c = Celula {
            texto: texto_de(v, &leitura, PROFUNDIDADE),
            grade: grade_de(v, &leitura),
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
        if i > 0 && fora(q.trecho) {
            continue;
        }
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

/// Onde começa cada módulo do projeto, se ele é da biblioteca embutida e as
/// classes que a biblioteca exporta (as que o aluno não declarou de novo).
#[derive(Clone)]
pub struct Biblioteca {
    inicios: Vec<(u32, bool)>,
    classes: Rc<BTreeSet<String>>,
}

impl Biblioteca {
    pub fn do_projeto(p: &Projeto) -> Self {
        let mut inicios: Vec<(u32, bool)> = p
            .modulos
            .iter()
            .map(|m| (m.base, crate::eh_modulo_embutido(m)))
            .collect();
        inicios.sort_by_key(|&(b, _)| b);
        let mut da_biblioteca = BTreeSet::new();
        let mut do_aluno = BTreeSet::new();
        for m in &p.modulos {
            let alvo = if crate::eh_modulo_embutido(m) {
                &mut da_biblioteca
            } else {
                &mut do_aluno
            };
            for nome in m.classes_declaradas() {
                alvo.insert(nome);
            }
        }
        let classes = da_biblioteca.difference(&do_aluno).cloned().collect();
        Biblioteca {
            inicios,
            classes: Rc::new(classes),
        }
    }

    /// O trecho está num módulo da biblioteca?
    pub fn contem(&self, s: Span) -> bool {
        let i = self.inicios.partition_point(|&(b, _)| b <= s.inicio);
        i > 0 && self.inicios[i - 1].1
    }

    /// O que mudou entre dois retratos do código do aluno, com a biblioteca no
    /// meio: `buffer agora vale FilaCircular[1]`. Um valor com mais de `limite`
    /// letras fica de fora da frase, porque o desenho já o mostra.
    pub fn mudou(&self, antes: &Retrato, agora: &Retrato, limite: usize) -> Vec<String> {
        // dentro da função em que o aluno está, o nome dela não precisa vir antes da variável
        let aqui = agora
            .quadros
            .iter()
            .skip(1)
            .rev()
            .find(|q| !self.contem(q.trecho));
        let aqui = aqui.map(|q| format!("{}.", q.funcao)).unwrap_or_default();
        mudancas(&self.colunas(antes), &self.colunas(agora))
            .into_iter()
            .map(|(nome, c)| {
                let nome = nome.strip_prefix(&aqui).unwrap_or(&nome);
                if passa_de(&c.texto, limite) {
                    format!("`{nome}` mudou")
                } else {
                    format!("`{nome}` agora vale {}", c.texto)
                }
            })
            .collect()
    }

    /// As colunas do retrato sem os quadros da biblioteca.
    fn colunas(&self, r: &Retrato) -> Vec<(String, Celula)> {
        colunas_sem(r, &self.classes, |s| self.contem(s))
    }
}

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
    biblioteca: Biblioteca,
}

impl Observador for Mesa {
    fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle {
        let k = self.k.get();
        self.k.set(k + 1);
        // Um passo dentro da biblioteca não vira linha: a memória só é lida
        // de novo quando a execução volta ao código do aluno, e a mudança
        // fica na linha que fez a chamada.
        if self.biblioteca.contem(trecho) {
            return Controle::Continuar;
        }
        // A linha do passo `de` compara com o passo anterior, então a
        // memória começa a ser lida um passo antes (um passo do aluno: o
        // pedaço anterior para logo depois de um).
        if k + 1 < self.de {
            return Controle::Continuar;
        }
        let agora = self.biblioteca.colunas(&vm.retrato(&mut self.numeracao));
        let escrito = self.saida.borrow().len();
        if k >= self.de {
            let anterior = self.anterior.borrow();
            // sem passo do aluno antes deste, este é o ponto de partida
            if let Some((trecho_antes, antes, escrito_antes)) = &*anterior {
                let valores = mudancas(antes, &agora);
                let saida = self
                    .saida
                    .borrow()
                    .get(*escrito_antes..escrito)
                    .unwrap_or("")
                    .to_string();
                if k > 0 && (!valores.is_empty() || !saida.is_empty()) {
                    self.linhas.borrow_mut().push(LinhaMesa {
                        passo: k,
                        trecho: *trecho_antes,
                        valores,
                        saida,
                    });
                }
            }
        }
        *self.anterior.borrow_mut() = Some((trecho, agora, escrito));
        // O pedaço para num passo do aluno, já com a linha dele, e o próximo
        // continua do passo seguinte.
        if k >= self.de && (k >= self.ate || self.linhas.borrow().len() >= self.maximo) {
            *self.parou_em.borrow_mut() = Some(k + 1);
            return Controle::Parar;
        }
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
        biblioteca: Biblioteca::do_projeto(p),
    }));
    let _ = crate::executar_projeto(&mut vm, p);
    vm.observador = None;
    let parou = *parou_em.borrow();
    // A execução acabou no intervalo: falta o efeito da última instrução
    // (com os passos da biblioteca que vieram depois dela).
    if parou.is_none() && passos.get() >= de {
        if let Some((trecho, antes, escrito)) = anterior.borrow_mut().take() {
            let mut numeracao = Numeracao::default();
            let biblioteca = Biblioteca::do_projeto(p);
            let fim = biblioteca.colunas(&vm.retrato(&mut numeracao));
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
