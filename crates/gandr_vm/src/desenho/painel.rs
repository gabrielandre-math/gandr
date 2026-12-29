//! O que o painel do editor desenha em cada passo, sem o aluno marcar nada:
//! as estruturas que as variáveis alcançam, cada uma com o nome que tem no
//! programa.
//!
//! Vetor, matriz, tupla, conjunto e dicionário saem como [`Item::Grade`]: a
//! página desenha as casas a partir do próprio montão, uma faixa por vez se
//! forem muitas. Objetos da mesma classe num vetor saem como [`Tabela`], e o
//! texto que o programa percorre como [`Conteudo::Texto`]; a página também os
//! desenha. As outras formas saem como [`Desenho`], com as peças já dispostas.

use std::collections::{HashMap, HashSet};

use super::cartoes::{Cartoes, Comum};
use super::extrair::Ctx;
use super::indicios::{nome_da_funcao, Parte, RedeNoCodigo};
use super::ligados::{Dona, Solto};
use super::no_codigo::Papeis;
use super::nos_em_vetores::NosEmVetores;
use super::reconhecer::{FormasDasClasses, TipoCampo};
use super::redes::Semente;
use super::{Corpo, Desenho};
use crate::nativo::Vista;
use crate::{Caixa, NativoVisto, Retrato, Txt, Visto};
use std::rc::Rc;

/// Campos seguidos a partir de uma variável (`loja.estoque.itens`).
const FUNDURA: usize = 4;
/// Camadas de um vetor de matrizes desenhadas uma a uma.
const CAMADAS: usize = 12;
/// Colunas de uma tabela de objetos.
const COLUNAS: usize = 6;
/// Objetos comuns seguidos de um passo; os outros ficam sem cartão.
const COMUNS: usize = 200;
/// Os textos não têm número no montão: ganham um a partir daqui, pelo nome,
/// longe dos números dos objetos.
const DOS_TEXTOS: u64 = 1 << 40;

/// Vetor, matriz, tupla, conjunto ou dicionário.
#[derive(Debug, Clone, PartialEq)]
pub struct Grade {
    pub id: u64,
    pub forma: &'static str,
    /// Os números dos vetores de cada linha, numa matriz.
    pub linhas: Vec<u64>,
    /// O grafo que a matriz de adjacência ou a lista de arestas forma,
    /// mostrado ao lado das casas.
    pub rede: Option<Box<Desenho>>,
    /// O nome de cada linha e coluna (os vértices), no lugar dos números.
    pub rotulos: Vec<String>,
    /// Na cena, o nome de cada linha e o de cada coluna, quando um vetor de
    /// textos do programa os guarda.
    pub nomes: [Vec<String>; 2],
    /// Na cena, um vetor de alturas: os retângulos que o programa mede.
    pub barras: Option<Alturas>,
    /// Na cena, a última casa ocupada de uma pilha escrita num vetor (`-1`:
    /// está vazia).
    pub topo: Option<i64>,
}

/// O que o programa mede num vetor de alturas agora: os retângulos, e as
/// variáveis que dizem onde eles começam e acabam.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Alturas {
    pub retangulos: Vec<Retangulo>,
    pub pontas: Vec<(String, usize)>,
}

/// Um retângulo por cima das barras `de` até `ate`.
#[derive(Debug, Clone, PartialEq)]
pub struct Retangulo {
    pub de: usize,
    pub ate: usize,
    pub altura: f64,
    /// Vai de uma parede à outra, e não por cima das barras todas.
    pub entre: bool,
    /// A variável que guarda a área dele, se é o maior até agora.
    pub area: Option<(String, String)>,
}

/// Objetos com os mesmos campos dentro de um vetor (ou de um dicionário,
/// conjunto, tupla): uma linha para cada, uma coluna por campo.
#[derive(Debug, Clone, PartialEq)]
pub struct Tabela {
    pub id: u64,
    /// `vetor`, `dicionário`, `conjunto` ou `tupla`.
    pub forma: &'static str,
    /// A classe dos objetos (vazia: tuplas ou dicionários).
    pub classe: String,
    pub colunas: Vec<Txt>,
    /// Campos que não couberam.
    pub faltam: usize,
    /// O número do objeto de cada linha (`None`: nulo).
    pub linhas: Vec<Option<u64>>,
    /// As variáveis que apontam para uma linha (`para aluno em turma`).
    pub nomes: Vec<(Txt, usize)>,
    /// O grafo que ela guarda, se é uma lista de arestas.
    pub rede: Option<Box<Desenho>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Conteudo {
    Grade(Grade),
    Cena(Box<Desenho>),
    Tabela(Tabela),
    /// Um texto percorrido letra por letra: a posição dele em
    /// `usos.textos` do retrato.
    Texto(usize),
    /// Um valor da biblioteca que a página desenha (tabela de dados, imagem).
    Nativo(Rc<NativoVisto>),
}

/// Uma estrutura do painel.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub id: u64,
    /// Como o programa a chama agora: `notas`, `turma.alunos`. Mais de um,
    /// quando duas variáveis dão na mesma estrutura.
    pub nomes: Vec<String>,
    /// Só as chamadas que esperam a de cima terminar a alcançam.
    pub espera: bool,
    pub conteudo: Conteudo,
}

/// As estruturas de um passo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Painel {
    pub itens: Vec<Item>,
    /// Caixas do montão que os desenhos já mostram por inteiro.
    pub cobertas: HashSet<u64>,
    /// No modo de assistir, o que cada lista ou árvore de nós cobriu: quem
    /// tem um desenho próprio para ela devolve essas caixas.
    pub ligadas: Vec<(u64, Vec<u64>)>,
    /// No modo de assistir, os desenhos com uma lista para cada nó de outra
    /// estrutura: quantos donos há e, se um deles está em uso, só a parte dele.
    pub de_donos: Vec<(u64, usize, Option<Box<Desenho>>)>,
    /// No modo de assistir, os vetores em que o programa dá a volta: depois da
    /// última casa vem a primeira.
    pub circulares: HashSet<u64>,
    /// No modo de assistir, o grafo que uma tabela de correntes guarda, ao lado
    /// dela.
    pub redes: Vec<(u64, Box<Desenho>)>,
}

/// O que desenhar do retrato.
pub fn painel(r: &Retrato) -> Painel {
    montar(r, false)
}

/// O que o modo de assistir recebe desenhado: as coleções como estão e as
/// estruturas da biblioteca. Os objetos do programa ele mesmo desenha.
pub fn painel_da_cena(r: &Retrato) -> Painel {
    montar(r, true)
}

/// A forma que os nós de cada classe têm na maior parte destes retratos.
pub fn formas_do_programa<'r>(
    classes: &super::reconhecer::Classes,
    retratos: impl Iterator<Item = &'r Retrato>,
) -> FormasDasClasses {
    *classes.votos.borrow_mut() = Some(HashMap::new());
    for r in retratos {
        montar(r, true);
    }
    classes.apurar()
}

fn montar(r: &Retrato, cena: bool) -> Painel {
    let mut ctx = Ctx::novo(r);
    ctx.usos = Some(&r.usos);
    ctx.cena = cena;
    if cena {
        ctx.ninguem = r.classes.indicios.ninguem_na_cena(r);
    }
    ctx.no_ar = cena.then_some(&r.no_ar);
    let mut m = Montador {
        r,
        ctx,
        donas: Vec::new(),
        soltos: Vec::new(),
        sementes: Vec::new(),
        posicao: HashMap::new(),
        vistos: HashSet::new(),
        global: false,
        dona: None,
        comuns: Vec::new(),
        caminhos: HashMap::new(),
        dentro: HashSet::new(),
        em_tabela: HashSet::new(),
        em_fila: Vec::new(),
        da_recursao: HashSet::new(),
        cena,
        papeis: if cena {
            r.classes.indicios.no_retrato(r)
        } else {
            HashMap::new()
        },
        em_vetores: Vec::new(),
        nas_ligacoes: HashSet::new(),
        p: Painel::default(),
    };
    m.em_vetores = m.ctx.nos_em_vetores(r, &m.papeis);
    // a cena não mostra o construtor por dentro: enquanto ele roda, quem fala é
    // a linha que criou o objeto, com o que ela já tem pronto
    // (só o de um nó: a estrutura que se arruma no próprio construtor aparece)
    let de_no = |q: &crate::QuadroVisto| {
        let isto = q.variaveis.iter().find(|(nome, _)| **nome == *"isto");
        match isto {
            Some((_, Visto::Ref(id))) if m.ctx.papeis_de(*id).is_some() => Some(*id),
            _ => None,
        }
    };
    let em_obra = r.quadros.iter().skip(1).rev();
    let em_obra = em_obra.take_while(|q| cena && &*q.funcao == "construtor");
    let mut em_obra: Vec<u64> = em_obra.map_while(de_no).collect();
    // um construtor que cria os filhos por dentro é o algoritmo, e não um detalhe:
    // há outro aberto embaixo dele, ou ele já tem um filho que não recebeu
    let fez_dentro = |id: &u64| {
        let recebeu = r.quadros.last().map_or(&[][..], |q| &q.variaveis);
        let filho = |v: &Visto| {
            matches!(v, Visto::Ref(f) if m.ctx.papeis_de(*f).is_some())
                && !recebeu.iter().any(|(_, x)| x == v)
        };
        matches!(m.ctx.montao.get(id), Some(Caixa::Objeto { campos, .. })
            if campos.iter().any(|(_, v)| filho(v)))
    };
    if em_obra.iter().any(|id| *id != em_obra[0] || fez_dentro(id)) {
        em_obra.clear();
    }
    let quadros = &r.quadros[..r.quadros.len() - em_obra.len()];
    let n = quadros.len();
    if let Some(q) = quadros.last() {
        for (nome, v) in &q.variaveis {
            m.visitar(v, nome, 0, false);
        }
    }
    // uma função escrita dentro de outra usa o vetor dela: ele é de quem está
    // rodando, e não só de quem espera
    let nomeada = quadros.last().filter(|q| cena && &*q.funcao != "anônima");
    let usa = nomeada
        .and_then(|q| r.funcoes.get(&q.valor?))
        .map_or(&[][..], |f| &f.guarda);
    for (nome, v) in usa {
        m.visitar(v, nome, 0, false);
    }
    m.global = true;
    for (nome, v) in &r.globais {
        m.visitar(v, nome, 0, false);
    }
    for q in quadros[..n.saturating_sub(1)].iter().rev() {
        // a chamada de agora pode ter só um nulo na mão: a estrutura que as
        // outras da mesma recursão percorrem continua à vista
        let da_recursao = quadros.last().is_some_and(|t| t.funcao == q.funcao);
        for (nome, v) in &q.variaveis {
            if let (true, true, Visto::Ref(id)) = (cena, da_recursao, v) {
                m.da_recursao.insert(*id);
            }
            m.visitar(v, nome, 0, true);
        }
    }
    if cena {
        // as chamadas de fora primeiro: os pedaços soltos ficam na ordem em
        // que a recursão desce
        m.global = false;
        for (id, _) in &r.no_ar.soltos {
            m.visitar(&Visto::Ref(*id), "", 0, false);
        }
        for (nome, v) in r.quadros[n..].iter().flat_map(|q| &q.variaveis) {
            if matches!(v, Visto::Ref(id) if **nome != *"isto" && m.ctx.papeis_de(*id).is_some()) {
                m.visitar(v, "", 0, false);
            }
        }
        m.ligadas();
    } else {
        m.campos_dos_comuns();
        m.cartoes();
        m.ligadas();
        m.textos();
        // uma variante sem dados é um valor: ela aparece onde estiver guardada
        for (id, _) in &r.montao {
            if m.ctx.sem_dados(&Visto::Ref(*id)) {
                m.p.cobertas.insert(*id);
            }
        }
    }
    // `a.usa` também se chega pela variável `a`: fica só a que tem nome próprio
    let repete =
        |i: &Item| m.nas_ligacoes.contains(&i.id) && i.nomes.iter().all(|n| n.contains(['.', '[']));
    m.p.itens.retain(|i| !repete(i));
    let mut p = m.p;
    let da_volta = m
        .papeis
        .iter()
        .filter(|(_, ps)| ps.iter().any(|p| p.circular));
    p.circulares = da_volta.map(|(id, _)| *id).collect();
    // sempre na mesma ordem, a de criação: o desenho não pula de lugar
    // quando uma função começa ou termina
    p.itens.sort_by_key(|i| (i.espera, i.id));
    for i in &mut p.itens {
        if i.nomes.len() > 1 {
            i.nomes.retain(|n| n != "isto");
        }
    }
    p
}

/// Nós de uma coleção que vão para o desenho; numa maior, só os que têm nome.
const GUARDADOS: usize = 40;
/// Objetos de uma coleção que ganham, cada um, o desenho da lista ou da árvore que guardam.
const DONAS: usize = 6;

struct Montador<'a> {
    r: &'a Retrato,
    ctx: Ctx<'a>,
    donas: Vec<Dona>,
    soltos: Vec<Solto>,
    /// Quem chega nos vértices de um grafo com arestas em objetos.
    sementes: Vec<Semente>,
    /// Onde cada estrutura está em `p.itens`.
    posicao: HashMap<u64, usize>,
    vistos: HashSet<u64>,
    /// As variáveis visitadas agora são as globais.
    global: bool,
    /// O objeto cujo campo está sendo visitado.
    dona: Option<u64>,
    /// Os objetos sem forma própria, que viram cartões.
    comuns: Vec<Comum>,
    /// O caminho até cada um deles (`loja.estoque`) e a distância.
    caminhos: HashMap<u64, (String, usize)>,
    /// As coleções que saem casa por casa dentro de um cartão.
    dentro: HashSet<u64>,
    /// Os objetos que já são uma linha de tabela.
    em_tabela: HashSet<u64>,
    /// Vetores com objetos de classes diferentes.
    em_fila: Vec<u64>,
    /// O que as chamadas que esperam da mesma função têm na mão (só no modo
    /// de assistir).
    da_recursao: HashSet<u64>,
    /// Só o que o modo de assistir não desenha sozinho.
    cena: bool,
    /// O que o código faz com cada estrutura (só no modo de assistir).
    papeis: Papeis<'a>,
    /// As listas e árvores guardadas em vetores.
    em_vetores: Vec<NosEmVetores>,
    /// As listas que já são as ligações de um grafo.
    nas_ligacoes: HashSet<u64>,
    p: Painel,
}

impl<'a> Montador<'a> {
    fn caixa(&self, v: &Visto) -> Option<(u64, &'a Caixa)> {
        match v {
            Visto::Ref(id) => self.ctx.montao.get(id).map(|c| (*id, *c)),
            _ => None,
        }
    }

    fn eh_vetor(&self, v: &Visto) -> bool {
        matches!(self.caixa(v), Some((_, Caixa::Vetor(_))))
    }

    fn eh_matriz(&self, xs: &[Visto]) -> bool {
        !xs.is_empty() && xs.iter().all(|x| self.eh_vetor(x))
    }

    fn por(&mut self, id: u64, nome: &str, espera: bool, conteudo: Conteudo) {
        self.posicao.insert(id, self.p.itens.len());
        self.p.cobertas.insert(id);
        self.p.itens.push(Item {
            id,
            nomes: vec![nome.to_string()],
            espera,
            conteudo,
        });
    }

    fn visitar(&mut self, v: &Visto, nome: &str, fundura: usize, espera: bool) {
        let Some((id, c)) = self.caixa(v) else { return };
        if self.ctx.ninguem.contains_key(&id) {
            return;
        }
        if let Some(&i) = self.posicao.get(&id) {
            // outro nome da mesma estrutura, na função que está rodando
            let item = &mut self.p.itens[i];
            if fundura == 0 && (item.espera || !espera) && !item.nomes.iter().any(|n| n == nome) {
                item.nomes.push(nome.to_string());
            }
            return;
        }
        if !self.vistos.insert(id) {
            if let Some(d) = self.donas.iter_mut().find(|d| d.id == id) {
                if fundura == 0 && (d.espera || !espera) && !d.nomes.iter().any(|n| n == nome) {
                    d.nomes.push(nome.to_string());
                }
            }
            if let Some(c) = self.comuns.iter_mut().find(|c| c.id == id) {
                if fundura == 0 && (c.espera || !espera) && !c.nomes.iter().any(|n| n == nome) {
                    c.nomes.push(nome.to_string());
                }
            }
            return;
        }
        if self.com_forma_propria(v, id, c, nome, espera) {
            return;
        }
        if self.cena {
            self.visitar_para_a_cena(v, id, c, nome, fundura, espera);
            return;
        }
        if self.colecao(id, c, nome, fundura, espera) {
            return;
        }
        let rede = self.ctx.grafo_da_grade(v, nome, self.dona).map(Box::new);
        let grade = |forma, linhas| {
            Conteudo::Grade(Grade {
                id,
                forma,
                linhas,
                rede,
                rotulos: Vec::new(),
                nomes: Default::default(),
                barras: None,
                topo: None,
            })
        };
        match c {
            Caixa::Vetor(xs) if self.eh_matriz(xs) => {
                // um vetor de matrizes: uma grade por camada
                let camadas = xs.iter().all(|x| match self.caixa(x) {
                    Some((_, Caixa::Vetor(ys))) => self.eh_matriz(ys),
                    _ => false,
                });
                if camadas {
                    self.p.cobertas.insert(id);
                    for (k, x) in xs.iter().enumerate().take(CAMADAS) {
                        self.visitar(x, &format!("{nome}[{k}]"), fundura + 1, espera);
                    }
                    return;
                }
                let linhas: Vec<u64> = xs
                    .iter()
                    .filter_map(|x| self.caixa(x).map(|(i, _)| i))
                    .collect();
                self.p.cobertas.extend(&linhas);
                self.por(id, nome, espera, grade("matriz", linhas));
            }
            Caixa::Vetor(_) => self.por(id, nome, espera, grade("vetor", Vec::new())),
            Caixa::Tupla(_) => self.por(id, nome, espera, grade("tupla", Vec::new())),
            Caixa::Conjunto(_) => self.por(id, nome, espera, grade("conjunto", Vec::new())),
            Caixa::Dicionario(_) => {
                // o que cada chave guarda aparece dentro do próprio dicionário
                self.cobrir(v, 1);
                self.por(id, nome, espera, grade("dicionário", Vec::new()));
            }
            Caixa::Objeto { classe, campos } => {
                if self.ctx.papeis_de(id).is_some() {
                    self.vistos.remove(&id);
                    self.soltos.push(Solto {
                        no: id,
                        nome: nome.to_string(),
                        espera,
                        de_fora: self.global || espera,
                    });
                    return;
                }
                let entradas = self.entradas(classe, campos);
                let entradas_vazias = entradas.is_empty();
                if !entradas_vazias {
                    self.donas.push(Dona {
                        id,
                        nomes: vec![nome.to_string()],
                        espera,
                        entradas,
                    });
                } else if self.marcada(c) {
                    self.ctx.destacar(self.r, id);
                    if let Some(mut d) = self.ctx.desenho(id) {
                        d.campos = self.ctx.campos_simples(id);
                        self.cobrir_tudo(id);
                        self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
                        return;
                    }
                }
                if entradas_vazias {
                    // sem forma própria: um cartão, com os campos vistos depois
                    // (o que uma variável aponta direto já tem desenho)
                    if self.comuns.len() < COMUNS && !self.ctx.sem_dados(v) {
                        self.comuns.push(Comum {
                            id,
                            nomes: if fundura == 0 {
                                vec![nome.to_string()]
                            } else {
                                Vec::new()
                            },
                            espera,
                        });
                        self.caminhos.insert(id, (nome.to_string(), fundura));
                    }
                } else {
                    self.campos(id, campos, nome, fundura, espera);
                }
            }
            Caixa::Funcao(n) => {
                if let Some(f) = self.r.funcoes.get(&id) {
                    let cartao = self.ctx.cartao_da_funcao(id, n, f);
                    let d = self.desenho("função", id, String::new(), vec![cartao]);
                    self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
                    for (n, v) in &f.guarda {
                        let cabe = self
                            .caixa(v)
                            .is_some_and(|(_, c)| self.ctx.cabe_no_campo(c));
                        match self.caixa(v) {
                            Some((i, _)) if cabe => {
                                self.p.cobertas.insert(i);
                            }
                            _ if fundura < FUNDURA => {
                                self.visitar(v, &format!("{nome}.{n}"), fundura + 1, espera);
                            }
                            _ => {}
                        }
                    }
                }
            }
            Caixa::Nativo(n) => {
                let conteudo = match &n.vista {
                    Vista::Campos(_) => {
                        let cartao = self.ctx.cartao_nativo(id, n.tipo, &n.vista);
                        Conteudo::Cena(Box::new(self.desenho(
                            n.tipo,
                            id,
                            String::new(),
                            vec![cartao],
                        )))
                    }
                    _ => Conteudo::Nativo(n.clone()),
                };
                self.por(id, nome, espera, conteudo);
            }
        }
    }

    fn visitar_para_a_cena(
        &mut self,
        v: &Visto,
        id: u64,
        c: &'a Caixa,
        nome: &str,
        fundura: usize,
        espera: bool,
    ) {
        let rede = self
            .rede_pelo_uso(id, c)
            .or_else(|| self.ctx.grafo_da_grade(v, nome, self.dona))
            .map(Box::new);
        let grade = |forma, linhas| {
            Conteudo::Grade(Grade {
                id,
                forma,
                linhas,
                rede,
                rotulos: Vec::new(),
                nomes: Default::default(),
                barras: None,
                topo: None,
            })
        };
        let forma = match c {
            Caixa::Vetor(xs) if self.eh_matriz(xs) => {
                let camadas = xs.iter().all(|x| match self.caixa(x) {
                    Some((_, Caixa::Vetor(ys))) => self.eh_matriz(ys),
                    _ => false,
                });
                if camadas {
                    for (k, x) in xs.iter().enumerate().take(CAMADAS) {
                        self.visitar(x, &format!("{nome}[{k}]"), fundura + 1, espera);
                    }
                    return;
                }
                let linhas: Vec<u64> = xs
                    .iter()
                    .filter_map(|x| self.caixa(x).map(|(i, _)| i))
                    .collect();
                self.p.cobertas.extend(&linhas);
                let nomes = self.nomes_da_matriz(id, xs);
                let mut g = grade("matriz", linhas);
                if let Conteudo::Grade(g) = &mut g {
                    g.nomes = nomes;
                }
                self.por(id, nome, espera, g);
                return;
            }
            Caixa::Vetor(_) => "vetor",
            Caixa::Tupla(_) => "tupla",
            Caixa::Conjunto(_) => "conjunto",
            Caixa::Dicionario(_) => "dicionário",
            Caixa::Objeto { classe, campos } => {
                if self.ctx.papeis_de(id).is_some() {
                    self.vistos.remove(&id);
                    self.soltos.push(Solto {
                        no: id,
                        nome: nome.to_string(),
                        espera,
                        de_fora: self.global || espera,
                    });
                    return;
                }
                let entradas = self.entradas(classe, campos);
                if !entradas.is_empty() {
                    self.donas.push(Dona {
                        id,
                        nomes: vec![nome.to_string()],
                        espera,
                        entradas,
                    });
                } else if self.marcada(c) {
                    self.ctx.destacar(self.r, id);
                    if let Some(d) = self.ctx.desenho(id) {
                        self.cobrir_tudo(id);
                        self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
                        return;
                    }
                }
                if fundura < FUNDURA {
                    for (campo, v) in campos {
                        // o nó que o campo segura já leva o nome do campo
                        let no = matches!(v, Visto::Ref(i) if self.ctx.papeis_de(*i).is_some());
                        if no && self.donas.last().is_some_and(|d| d.id == id) {
                            continue;
                        }
                        self.visitar(v, &format!("{nome}.{campo}"), fundura + 1, espera);
                    }
                }
                return;
            }
            Caixa::Funcao(_) | Caixa::Nativo(_) => return,
        };
        let mut grade = grade(forma, Vec::new());
        if let (Conteudo::Grade(g), Caixa::Vetor(xs)) = (&mut grade, c) {
            g.barras = self.retangulos(id, xs);
            g.topo = self.topo_do_vetor(id).filter(|k| *k < xs.len() as i64);
        }
        self.por(id, nome, espera, grade);
        self.nos_guardados(c, espera);
        self.donas_guardadas(id, c, nome, espera);
    }

    /// Os objetos de uma coleção que guardam, cada um, a sua lista ou árvore:
    /// cada estrutura tem o nome da casa em que o dono dela mora.
    fn donas_guardadas(&mut self, vetor: u64, c: &'a Caixa, nome: &str, espera: bool) {
        let casas: Vec<(String, &Visto)> = match c {
            Caixa::Vetor(xs) if xs.len() <= DONAS => {
                let casa = |(k, v)| (format!("{nome}[{k}]"), v);
                xs.iter().enumerate().map(casa).collect()
            }
            Caixa::Dicionario(xs) if xs.len() <= DONAS => xs
                .iter()
                .filter_map(|(k, v)| match k {
                    Visto::Simples { texto, .. } => Some((format!("{nome}[{texto}]"), v)),
                    _ => None,
                })
                .collect(),
            _ => return,
        };
        // num heap, o nó já diz qual objeto ele usa
        let em_arvore = self
            .papeis
            .get(&vetor)
            .into_iter()
            .flatten()
            .any(|p| p.arvore.is_some());
        let (ditos, casas): (Vec<_>, Vec<_>) = casas
            .into_iter()
            .partition(|(_, v)| em_arvore && self.ctx.so_usa(v));
        for (_, v) in ditos {
            if let Visto::Ref(id) = v {
                self.cobrir_tudo(*id);
            }
        }
        let donas: Vec<_> = casas
            .into_iter()
            .filter_map(|(casa, v)| match self.caixa(v) {
                Some((id, Caixa::Objeto { classe, campos }))
                    if self.ctx.papeis_de(id).is_none() =>
                {
                    let entradas = self.entradas(classe, campos);
                    (!entradas.is_empty()).then_some((id, casa, entradas))
                }
                _ => None,
            })
            .collect();
        for (id, casa, entradas) in donas {
            if let Some(d) = self.donas.iter_mut().find(|d| d.id == id) {
                if !d.nomes.contains(&casa) {
                    d.nomes.push(casa);
                }
            } else if self.vistos.insert(id) {
                self.donas.push(Dona {
                    id,
                    nomes: vec![casa],
                    espera,
                    entradas,
                });
            }
        }
    }

    /// Os nós que só uma coleção guarda (a floresta de árvores de Huffman, a
    /// pilha de nós) vão para o mesmo desenho dos que têm variável: uma classe
    /// não aparece de dois jeitos.
    fn nos_guardados(&mut self, c: &'a Caixa, espera: bool) {
        let itens: Vec<&Visto> = match c {
            Caixa::Vetor(xs) | Caixa::Conjunto(xs) | Caixa::Tupla(xs) => xs.iter().collect(),
            Caixa::Dicionario(xs) => xs.iter().map(|(_, v)| v).collect(),
            _ => return,
        };
        if itens.len() > GUARDADOS {
            return;
        }
        for v in itens {
            match self.caixa(v) {
                Some((no, _)) if self.ctx.ninguem.contains_key(&no) => {}
                Some((no, Caixa::Objeto { .. })) if self.ctx.papeis_de(no).is_some() => {
                    self.soltos.push(Solto {
                        no,
                        nome: String::new(),
                        espera,
                        de_fora: false,
                    });
                }
                Some((_, c @ Caixa::Tupla(_))) => self.nos_guardados(c, espera),
                _ => {}
            }
        }
    }

    /// Quem é cada linha e cada coluna: `times[i]` ao lado de `gols[i][j]`.
    fn nomes_da_matriz(&self, id: u64, xs: &[Visto]) -> [Vec<String>; 2] {
        let largura = |x: &Visto| match self.caixa(x) {
            Some((_, Caixa::Vetor(ys))) => ys.len(),
            _ => 0,
        };
        let papeis = self.papeis.get(&id).into_iter().flatten();
        let (mut linhas, mut colunas) = (Vec::new(), Vec::new());
        for p in papeis.clone() {
            linhas.extend(&p.linhas);
            colunas.extend(&p.colunas);
        }
        let colunas_dela = xs.first().map_or(0, largura);
        let dois_lados = papeis
            .clone()
            .any(|p| p.rede == Some(super::indicios::RedeNoCodigo::DoisLados));
        let certa = xs.iter().all(|x| largura(x) == colunas_dela);
        let nomes = |fs: &[usize], n: usize| {
            let achados = self.ctx.nomes_das_posicoes(fs, n, &self.papeis);
            achados.filter(|_| certa).unwrap_or_default()
        };
        let r = [nomes(&linhas, xs.len()), nomes(&colunas, colunas_dela)];
        // numa tabela quadrada os dois lados costumam ser as mesmas coisas: um
        // só com nome parece engano
        match r.iter().filter(|n| !n.is_empty()).count() {
            1 if xs.len() == colunas_dela && !dois_lados => Default::default(),
            _ => r,
        }
    }

    fn topo_do_vetor(&self, id: u64) -> Option<i64> {
        let (funcao, nome) = self.papeis.get(&id)?.iter().find_map(|p| p.topo.as_ref())?;
        let eh = |(i, q): &(usize, &crate::QuadroVisto)| {
            let dela = if *i == 0 {
                ""
            } else {
                nome_da_funcao(&q.funcao)
            };
            dela == funcao
        };
        let quadro = self.r.quadros.iter().enumerate().rev().find(eh);
        let fora = self.r.globais.iter().filter(|_| funcao.is_empty());
        let mut todas = quadro
            .into_iter()
            .flat_map(|(_, q)| &q.variaveis)
            .chain(fora);
        match &todas.find(|(n, _)| **n == **nome)?.1 {
            Visto::Simples { texto, .. } => texto.parse().ok(),
            Visto::Ref(_) => None,
        }
    }

    /// Os retângulos medidos agora, num vetor de alturas. Nulo: os itens dele
    /// não são alturas.
    fn retangulos(&self, id: u64, xs: &[Visto]) -> Option<Alturas> {
        let papel = self.papeis.get(&id)?.iter().find(|p| p.barras)?;
        let numero = |v: &Visto| match v {
            Visto::Simples { texto, tipo } if matches!(*tipo, "inteiro" | "real") => {
                texto.parse::<f64>().ok()
            }
            _ => None,
        };
        let alturas: Vec<f64> = xs.iter().map(numero).collect::<Option<_>>()?;
        if alturas.len() < 2 || alturas.iter().any(|x| *x < 0.0) {
            return None;
        }
        let q = self.r.quadros.last();
        let raso = self.r.quadros.len() < 2;
        let funcao = q.map_or("", |q| if raso { "" } else { nome_da_funcao(&q.funcao) });
        let valor = |nome: &str| {
            let fora = self.r.globais.iter().filter(|_| raso);
            let mut todas = q.into_iter().flat_map(|q| &q.variaveis).chain(fora);
            let v = todas.find(|(n, _)| **n == *nome)?;
            Some((numero(&v.1)?, &v.1))
        };
        let medir = |f: &super::indicios::Faixa| {
            let ini = valor(&f.ini)?.0 as i64;
            // `b - a` é o vão entre as paredes `a` e `b`, sem faltar nenhuma
            let falta = f.falta + i64::from(f.entre);
            let fim = valor(&f.fim)?.0 as i64 + falta;
            let (de, ate) = (usize::try_from(ini).ok()?, usize::try_from(fim).ok()?);
            let trecho = alturas.get(de..=ate)?;
            let menor = match f.entre {
                true => trecho.first()?.min(*trecho.last()?),
                false => trecho.iter().copied().reduce(f64::min)?,
            };
            let largura = trecho.len() - usize::from(f.entre);
            if largura == 0 {
                return None;
            }
            if let Some(h) = &f.altura {
                let altura = valor(h)?.0;
                // a altura pode ser ainda a do trecho de antes
                return (altura == menor && altura > 0.0).then_some(Retangulo {
                    de,
                    ate,
                    altura,
                    entre: f.entre,
                    area: None,
                });
            }
            let nome = f.area.as_ref()?;
            let (area, v) = valor(nome)?;
            (area > 0.0 && area == menor * largura as f64).then(|| Retangulo {
                de,
                ate,
                altura: menor,
                entre: f.entre,
                area: Some((nome.clone(), self.ctx.resumo(v))),
            })
        };
        let daqui = || papel.faixas.iter().filter(|f| f.funcao == funcao);
        let mut r = Alturas {
            retangulos: daqui().filter_map(medir).collect(),
            ..Default::default()
        };
        for nome in daqui().flat_map(|f| [&f.ini, &f.fim]) {
            let onde = valor(nome).and_then(|(x, _)| usize::try_from(x as i64).ok());
            if let Some(k) = onde.filter(|_| r.pontas.iter().all(|(n, _)| n != nome)) {
                r.pontas.push((nome.clone(), k));
            }
        }
        Some(r)
    }

    /// O grafo ou a árvore que o código revela numa coleção que o nome não diz.
    fn rede_pelo_uso(&self, id: u64, c: &'a Caixa) -> Option<Desenho> {
        if let Some(g) = self.em_vetores.iter().find(|g| g.vetores.contains(&id)) {
            return g.desenho.clone().filter(|_| g.primeiro == id);
        }
        let Caixa::Vetor(xs) = c else {
            let passos = self.ctx.rede_dos_passos(self.r, id, c, &self.papeis);
            return passos.or_else(|| self.ctx.caminho_do_papel(self.r, id, c, &self.papeis));
        };
        self.ctx
            .rede_do_papel(self.r, id, xs, &self.papeis)
            .or_else(|| self.ctx.caminho_do_papel(self.r, id, c, &self.papeis))
            .or_else(|| {
                let papeis = self.papeis.get(&id)?;
                if let Some(d) = self.arvore_do_pedaco(id, xs) {
                    return Some(d);
                }
                let (base, ramos) = papeis.iter().find_map(|p| Some((p.arvore?, p.ramos?)))?;
                let troca = papeis.iter().any(|p| p.troca);
                // só vale o fim que a função de agora conhece
                let raso = self.r.quadros.len() < 2;
                let q = self.r.quadros.last();
                let funcao = q
                    .filter(|_| !raso)
                    .map_or("", |q| nome_da_funcao(&q.funcao));
                let fins = papeis.iter().flat_map(|p| &p.fins);
                let fim = fins.into_iter().find_map(|(f, v, inclui)| {
                    // o tamanho guardado fora das funções vale em todas elas
                    let fora = self.r.globais.iter().filter(|_| f.is_empty());
                    let daqui = q.into_iter().flat_map(|q| &q.variaveis);
                    let mut vs = daqui.filter(|_| f == funcao).chain(fora);
                    match &vs.find(|(n, _)| **n == **v)?.1 {
                        Visto::Simples { texto, .. } => {
                            let n: usize = texto.parse().ok()?;
                            Some(n + usize::from(*inclui))
                        }
                        _ => None,
                    }
                });
                self.ctx.arvore_do_papel(id, xs, (base, ramos), troca, fim)
            })
    }

    /// A árvore que mora num pedaço do vetor, enquanto a função que cuida dele
    /// (ou quem a chamou) está aberta.
    fn arvore_do_pedaco(&self, id: u64, xs: &'a [Visto]) -> Option<Desenho> {
        let pedacos: Vec<_> = self.papeis[&id].iter().flat_map(|p| &p.pedacos).collect();
        let mut achados: Vec<(usize, usize)> = Vec::new();
        for q in self.r.quadros.iter().skip(1).rev() {
            let funcao = nome_da_funcao(&q.funcao);
            let valor = |nome: &str| {
                let v = q.variaveis.iter().find(|(n, _)| **n == *nome)?;
                match &v.1 {
                    Visto::Simples { texto, .. } => texto.parse::<usize>().ok(),
                    Visto::Ref(_) => None,
                }
            };
            let daqui = pedacos.iter().filter(|(f, ..)| f == funcao);
            let mut daqui: Vec<(usize, usize)> = daqui
                .filter_map(|(_, ini, n, inclui)| {
                    let ini = valor(ini)?;
                    Some((ini, ini + valor(n)? + usize::from(*inclui)))
                })
                .collect();
            daqui.sort_unstable();
            achados.extend(daqui);
        }
        // o fim de agora é o da chamada de cima; o pedaço inteiro, o maior
        let (ini, fim) = *achados.first()?;
        let ate = achados.iter().filter(|x| x.0 == ini).map(|x| x.1).max()?;
        if ate > xs.len() || ate < ini + 2 {
            return None;
        }
        let mut d = self
            .ctx
            .arvore_do_papel(id, &xs[..ate], (ini, 2), true, Some(fim))?;
        d.porque = "os filhos da casa ini + p estão em ini + 2p + 1 e ini + 2p + 2".into();
        Some(d)
    }

    /// Um objeto sem desenho próprio (nem nó, nem estrutura, nem variante sem
    /// dados)? É o que vira cartão ou linha de tabela.
    fn comum(&self, v: &Visto) -> bool {
        let Some((id, c @ Caixa::Objeto { classe, campos })) = self.caixa(v) else {
            return false;
        };
        let proprio = self.ctx.sem_dados(v)
            || self.ctx.papeis_de(id).is_some()
            || !self.entradas(classe, campos).is_empty()
            || self.marcada(c);
        !proprio
    }

    /// Uma estrutura com desenho próprio (pilha, lista, árvore)?
    fn estrutura(&self, v: &Visto) -> bool {
        match self.caixa(v) {
            Some((id, c @ Caixa::Objeto { classe, campos })) => {
                self.ctx.papeis_de(id).is_none()
                    && (self.marcada(c) || !self.entradas(classe, campos).is_empty())
            }
            _ => false,
        }
    }

    /// As coleções de objetos: tabela, se os objetos têm os mesmos campos;
    /// cartões em fila, se são de classes diferentes; cada uma no seu desenho,
    /// se são estruturas. Diz se resolveu.
    fn colecao(&mut self, id: u64, c: &'a Caixa, nome: &str, fundura: usize, espera: bool) -> bool {
        let r = self.r;
        let (forma, itens): (_, Vec<&'a Visto>) = match c {
            Caixa::Vetor(xs) => ("vetor", xs.iter().collect()),
            Caixa::Tupla(xs) => ("tupla", xs.iter().collect()),
            Caixa::Conjunto(xs) => ("conjunto", xs.iter().collect()),
            Caixa::Dicionario(xs) => ("dicionário", xs.iter().map(|(_, v)| v).collect()),
            _ => return false,
        };
        // só números e textos: a grade já mostra tudo
        if fundura >= FUNDURA || !itens.iter().any(|v| matches!(v, Visto::Ref(_))) {
            return false;
        }
        // o nome de um item, para o que é desenhado à parte
        let nome_de = |ctx: &Ctx, i: usize| match c {
            Caixa::Dicionario(xs) => format!("{nome}[{}]", ctx.em_casa(&xs[i].0)),
            _ => format!("{nome}[{i}]"),
        };
        let nulo = |v: &Visto| matches!(v, Visto::Simples { tipo, .. } if *tipo == "nulo");
        let cheios: Vec<(usize, &'a Visto)> = itens
            .iter()
            .enumerate()
            .filter(|(_, v)| !nulo(v))
            .map(|(i, v)| (i, *v))
            .collect();
        if cheios.iter().all(|(_, v)| self.estrutura(v)) {
            // torres = [Pilha, Pilha, Pilha]: cada pilha com o nome `torres[0]`
            for (i, v) in cheios.iter().take(CAMADAS) {
                let n = nome_de(&self.ctx, *i);
                self.visitar(v, &n, fundura + 1, espera);
            }
            // com todas à vista, a grade só repetiria o nome delas
            let todas = forma == "vetor" && cheios.len() == itens.len() && itens.len() <= CAMADAS;
            if todas {
                self.p.cobertas.insert(id);
            }
            return todas;
        }
        if let Some((classe, colunas)) = self.mesmos_campos(&cheios) {
            let linhas: Vec<Option<u64>> = itens
                .iter()
                .map(|v| self.caixa(v).map(|(i, _)| i))
                .collect();
            let faltam = colunas.len().saturating_sub(COLUNAS);
            let mut nomes: Vec<(Txt, usize)> = Vec::new();
            let do_quadro = r.quadros.last().into_iter().flat_map(|q| &q.variaveis);
            for (n, v) in do_quadro.chain(&r.globais) {
                let Visto::Ref(x) = v else { continue };
                if let Some(i) = linhas.iter().position(|l| *l == Some(*x)) {
                    if !nomes.iter().any(|(m, _)| m == n) {
                        nomes.push((n.clone(), i));
                    }
                }
            }
            if nomes.iter().any(|(n, _)| &**n != "isto") {
                nomes.retain(|(n, _)| &**n != "isto");
            }
            for l in linhas.iter().flatten() {
                self.em_tabela.insert(*l);
                self.vistos.insert(*l);
                self.p.cobertas.insert(*l);
                self.cobrir_pequenas(*l);
            }
            let t = Tabela {
                id,
                forma,
                classe,
                colunas: colunas.into_iter().take(COLUNAS).collect(),
                faltam,
                linhas,
                nomes,
                rede: self
                    .ctx
                    .grafo_da_grade(&Visto::Ref(id), nome, self.dona)
                    .map(Box::new),
            };
            let poucas = t.linhas.len() <= CAMADAS;
            self.por(id, nome, espera, Conteudo::Tabela(t));
            // o que uma célula só resume (outro objeto, um vetor grande) é
            // desenhado à parte, se as linhas são poucas
            for (i, v) in cheios {
                let Some((_, linha)) = self.caixa(v) else {
                    continue;
                };
                let n = if poucas {
                    nome_de(&self.ctx, i)
                } else {
                    String::new()
                };
                let dentro: Vec<(&Visto, String)> = match linha {
                    Caixa::Objeto { campos, .. } => campos
                        .iter()
                        .map(|(c, x)| (x, format!("{n}.{c}")))
                        .collect(),
                    Caixa::Tupla(xs) => xs
                        .iter()
                        .enumerate()
                        .map(|(k, x)| (x, format!("{n}.{k}")))
                        .collect(),
                    Caixa::Dicionario(xs) => xs
                        .iter()
                        .map(|(k, x)| (x, format!("{n}[{}]", self.ctx.em_casa(k))))
                        .collect(),
                    _ => Vec::new(),
                };
                for (x, n) in dentro {
                    let Some((i, c)) = self.caixa(x) else {
                        continue;
                    };
                    if self.ctx.cabe_no_campo(c) || self.ctx.papeis_de(i).is_some() {
                        continue;
                    }
                    if poucas {
                        self.visitar(x, &n, fundura + 1, espera);
                    } else {
                        self.p.cobertas.insert(i);
                    }
                }
            }
            return true;
        }
        if cheios.iter().any(|(_, v)| self.comum(v)) {
            if forma == "vetor" {
                self.em_fila.push(id);
                // o lugar dele já fica marcado, para outro nome achar o desenho
                self.por(
                    id,
                    nome,
                    espera,
                    Conteudo::Grade(Grade {
                        id,
                        forma,
                        linhas: Vec::new(),
                        rede: None,
                        rotulos: Vec::new(),
                        nomes: Default::default(),
                        barras: None,
                        topo: None,
                    }),
                );
                return true;
            }
            for (i, v) in cheios.iter().take(CAMADAS) {
                let n = nome_de(&self.ctx, *i);
                self.visitar(v, &n, fundura + 1, espera);
            }
            return false;
        }
        // vetores e dicionários que não cabem na casa do item ganham desenho
        let matriz = matches!(c, Caixa::Vetor(xs) if self.eh_matriz(xs));
        if !matriz {
            for (i, v) in cheios.iter().take(CAMADAS) {
                let cabe = match self.caixa(v) {
                    Some((_, c)) => self.ctx.cabe_no_campo(c),
                    None => true,
                };
                if !cabe && !matches!(self.caixa(v), Some((_, Caixa::Objeto { .. }))) {
                    let n = nome_de(&self.ctx, *i);
                    self.visitar(v, &n, fundura + 1, espera);
                } else if let Some((i, _)) = self.caixa(v) {
                    self.p.cobertas.insert(i);
                }
            }
        }
        false
    }

    /// O que uma estrutura guarda aparece no desenho dela, com o nome de cada
    /// item: nada de dentro volta como caixa solta.
    fn cobrir_tudo(&mut self, id: u64) {
        let mut fila = vec![id];
        let mut vistas = HashSet::new();
        while let Some(id) = fila.pop() {
            if !vistas.insert(id) {
                continue;
            }
            self.p.cobertas.insert(id);
            let Some(c) = self.ctx.montao.get(&id).copied() else {
                continue;
            };
            let mut por = |v: &Visto| {
                if let Visto::Ref(x) = v {
                    fila.push(*x);
                }
            };
            match c {
                Caixa::Vetor(xs) | Caixa::Tupla(xs) | Caixa::Conjunto(xs) => {
                    xs.iter().for_each(&mut por)
                }
                Caixa::Dicionario(xs) => xs.iter().for_each(|(k, v)| {
                    por(k);
                    por(v);
                }),
                Caixa::Objeto { campos, .. } => campos.iter().for_each(|(_, v)| por(v)),
                Caixa::Funcao(_) | Caixa::Nativo(_) => {}
            }
        }
    }

    /// As coleções pequenas que saem dentro da própria linha da tabela.
    fn cobrir_pequenas(&mut self, id: u64) {
        let valores: Vec<&Visto> = match self.ctx.montao.get(&id).copied() {
            Some(Caixa::Objeto { campos, .. }) => campos.iter().map(|(_, v)| v).collect(),
            Some(Caixa::Dicionario(xs)) => xs.iter().map(|(_, v)| v).collect(),
            Some(Caixa::Tupla(xs)) => xs.iter().collect(),
            _ => Vec::new(),
        };
        for v in valores {
            if let Some((i, c)) = self.caixa(v) {
                if self.ctx.cabe_no_campo(c) {
                    self.p.cobertas.insert(i);
                }
            }
        }
    }

    /// Se todos os itens são objetos comuns da mesma classe, tuplas do mesmo
    /// tamanho ou dicionários com chaves de texto, a classe e as colunas.
    fn mesmos_campos(&self, itens: &[(usize, &'a Visto)]) -> Option<(String, Vec<Txt>)> {
        let caixas: Vec<&Caixa> = itens
            .iter()
            .map(|(_, v)| self.caixa(v).map(|(_, c)| c))
            .collect::<Option<_>>()?;
        match caixas[0] {
            Caixa::Objeto { classe, campos } => {
                // a classe diz quase tudo: olhar os campos de cada um dos milhares
                // de objetos de um vetor deixaria o passo lento
                let iguais = itens.iter().take(64).all(|(_, v)| self.comum(v))
                    && caixas
                        .iter()
                        .all(|c| matches!(c, Caixa::Objeto { classe: c, .. } if c == classe));
                (iguais && !campos.is_empty()).then(|| {
                    (
                        classe.to_string(),
                        campos.iter().map(|(n, _)| n.clone()).collect(),
                    )
                })
            }
            Caixa::Tupla(xs) if !xs.is_empty() => {
                let n = xs.len();
                caixas
                    .iter()
                    .all(|c| matches!(c, Caixa::Tupla(ys) if ys.len() == n))
                    .then(|| {
                        let colunas = (0..n).map(|i| Txt::from(i.to_string())).collect();
                        (String::new(), colunas)
                    })
            }
            Caixa::Dicionario(_) => {
                let mut colunas: Vec<Txt> = Vec::new();
                for c in &caixas {
                    let Caixa::Dicionario(xs) = c else {
                        return None;
                    };
                    for (k, _) in xs {
                        let Visto::Simples { texto, tipo } = k else {
                            return None;
                        };
                        if *tipo != "texto" {
                            return None;
                        }
                        let k = Txt::from(super::extrair::sem_aspas(texto));
                        if !colunas.contains(&k) {
                            colunas.push(k);
                        }
                    }
                }
                // registros têm as mesmas chaves; se cada um tem as suas, não
                // são colunas
                let cheias: usize = caixas
                    .iter()
                    .map(|c| match c {
                        Caixa::Dicionario(xs) => xs.len(),
                        _ => 0,
                    })
                    .sum();
                (!colunas.is_empty() && cheias * 2 > colunas.len() * caixas.len())
                    .then_some((String::new(), colunas))
            }
            _ => None,
        }
    }

    /// Os campos dos objetos comuns: a coleção pequena sai no próprio cartão,
    /// o resto ganha o seu desenho. Um campo pode levar a outro objeto comum,
    /// que entra no fim da fila.
    fn campos_dos_comuns(&mut self) {
        let mut k = 0;
        while k < self.comuns.len() {
            let (id, espera) = (self.comuns[k].id, self.comuns[k].espera);
            k += 1;
            let Some(Caixa::Objeto { campos, .. }) = self.ctx.montao.get(&id).copied() else {
                continue;
            };
            let (caminho, fundura) = self.caminhos[&id].clone();
            for (campo, v) in campos {
                let Some((x, c)) = self.caixa(v) else {
                    continue;
                };
                let outro = self.comum(v);
                if !outro && !self.vistos.contains(&x) && self.ctx.cabe_no_campo(c) {
                    self.dentro.insert(x);
                    self.p.cobertas.insert(x);
                    continue;
                }
                let no = self.ctx.papeis_de(x).is_some();
                // uma corrente de objetos segue até o fim; o resto, só perto
                if outro || (!no && fundura < FUNDURA) {
                    self.visitar(v, &format!("{caminho}.{campo}"), fundura + 1, espera);
                }
            }
        }
    }

    fn desenho(
        &self,
        forma: &'static str,
        id: u64,
        titulo: String,
        cartoes: Vec<super::cartoes::Cartao>,
    ) -> Desenho {
        Desenho {
            forma,
            titulo: if titulo.is_empty() {
                cartoes
                    .first()
                    .map(|c| c.titulo.clone())
                    .unwrap_or_default()
            } else {
                titulo
            },
            id: Some(id),
            inferida: false,
            corpo: Corpo::Cartoes(Cartoes {
                cartoes,
                ..Default::default()
            }),
            legenda: Vec::new(),
            porque: String::new(),
            campos: Vec::new(),
            pintura: Default::default(),
        }
    }

    /// Os cartões dos objetos comuns que não são linha de tabela, um desenho
    /// para cada grupo de objetos ligados.
    fn cartoes(&mut self) {
        let mut comuns = std::mem::take(&mut self.comuns);
        comuns.retain(|c| !self.em_tabela.contains(&c.id));
        for (ordem, faltam) in self.ctx.grupos_de_comuns(&comuns) {
            let onde: HashMap<u64, usize> =
                ordem.iter().enumerate().map(|(i, x)| (*x, i)).collect();
            let de = |id: u64| comuns.iter().find(|c| c.id == id);
            let mut cartoes = Vec::new();
            for &id in &ordem {
                let mut c = self.ctx.cartao(id, &onde, &self.dentro);
                let mut nomes = de(id).map(|c| c.nomes.clone()).unwrap_or_default();
                if nomes.len() > 1 {
                    nomes.retain(|n| n != "isto");
                }
                c.nomes = nomes.into_iter().map(Txt::from).collect();
                cartoes.push(c);
                self.p.cobertas.insert(id);
            }
            // o nome do desenho é o de quem está na frente
            let primeiro = ordem
                .iter()
                .find(|x| de(**x).is_some_and(|c| !c.nomes.is_empty() && !c.espera))
                .or(ordem.first())
                .copied()
                .unwrap_or_default();
            let mut nomes = de(primeiro).map(|c| c.nomes.clone()).unwrap_or_default();
            if nomes.is_empty() {
                nomes.push(self.caminhos[&primeiro].0.clone());
            }
            let espera = ordem.iter().all(|x| de(*x).is_none_or(|c| c.espera));
            let classe = cartoes
                .get(onde[&primeiro])
                .map(|c| c.titulo.clone())
                .unwrap_or_default();
            let forma = if self.r.classes.eh_registro(&classe) {
                "registro"
            } else if self.r.classes.eh_variante(&classe) {
                "enumeração"
            } else {
                "objeto"
            };
            // o número do desenho é o do objeto mais antigo: ele não muda
            // quando um novo entra no grupo
            let id = ordem.iter().copied().min().unwrap_or_default();
            let mut d = self.desenho(forma, id, classe, cartoes);
            if let Corpo::Cartoes(c) = &mut d.corpo {
                c.faltam = faltam;
            }
            self.p.itens.push(Item {
                id,
                nomes,
                espera,
                conteudo: Conteudo::Cena(Box::new(d)),
            });
        }
        // os vetores mistos, agora que se sabe o que cada campo mostra
        for id in std::mem::take(&mut self.em_fila) {
            let Some(Caixa::Vetor(xs)) = self.ctx.montao.get(&id).copied() else {
                continue;
            };
            for x in xs {
                if let Some((i, Caixa::Objeto { campos, .. })) = self.caixa(x) {
                    self.p.cobertas.insert(i);
                    for (_, v) in campos {
                        if let Some((j, c)) = self.caixa(v) {
                            if self.ctx.cabe_no_campo(c) {
                                self.dentro.insert(j);
                                self.p.cobertas.insert(j);
                            }
                        }
                    }
                }
            }
            let fila = self.ctx.cartoes_em_fila(id, xs, &self.dentro);
            let mut d = self.desenho("vetor", id, format!("vetor de {}", xs.len()), Vec::new());
            d.corpo = Corpo::Cartoes(fila);
            if let Some(&i) = self.posicao.get(&id) {
                self.p.itens[i].conteudo = Conteudo::Cena(Box::new(d));
            }
        }
    }

    /// Os textos que a função que está rodando percorre letra por letra.
    fn textos(&mut self) {
        for (i, t) in self.r.usos.textos.iter().enumerate() {
            let conta = t
                .nome
                .bytes()
                .fold(7u64, |h, b| (h * 31 + u64::from(b)) % 1_000_003);
            self.p.itens.push(Item {
                id: DOS_TEXTOS + conta,
                nomes: vec![t.nome.clone()],
                espera: false,
                conteudo: Conteudo::Texto(i),
            });
        }
    }

    fn campos(
        &mut self,
        id: u64,
        campos: &[(crate::Txt, Visto)],
        nome: &str,
        fundura: usize,
        espera: bool,
    ) {
        if fundura >= FUNDURA {
            return;
        }
        let de_fora = self.dona.replace(id);
        for (campo, v) in campos {
            let no = matches!(v, Visto::Ref(i) if self.ctx.papeis_de(*i).is_some());
            if !no {
                self.visitar(v, &format!("{nome}.{campo}"), fundura + 1, espera);
            }
        }
        self.dona = de_fora;
    }

    /// Os vetores, tuplas, conjuntos e dicionários dentro do valor já
    /// aparecem no desenho dele.
    fn cobrir(&mut self, v: &Visto, fundura: usize) {
        let Some((_, c)) = self.caixa(v) else { return };
        let dentro: Vec<&Visto> = match c {
            Caixa::Vetor(xs) | Caixa::Tupla(xs) | Caixa::Conjunto(xs) => xs.iter().collect(),
            Caixa::Dicionario(xs) => xs.iter().flat_map(|(k, x)| [k, x]).collect(),
            _ => return,
        };
        for x in dentro {
            if let Some((
                i,
                Caixa::Vetor(_) | Caixa::Tupla(_) | Caixa::Conjunto(_) | Caixa::Dicionario(_),
            )) = self.caixa(x)
            {
                self.p.cobertas.insert(i);
                if fundura > 0 {
                    self.cobrir(x, fundura - 1);
                }
            }
        }
    }

    /// Grafo, tabela hash e união e busca, da biblioteca ou do aluno, com
    /// classe ou numa variável solta.
    fn com_forma_propria(
        &mut self,
        v: &Visto,
        id: u64,
        c: &'a Caixa,
        nome: &str,
        espera: bool,
    ) -> bool {
        let vertices = self.ctx.vertices_da_colecao(v, nome, self.dona);
        if let Some(&primeiro) = vertices.first() {
            if self.ctx.eh_vertice_com_arestas(primeiro) {
                self.sementes.push(Semente {
                    colecao: Some(id),
                    nome: nome.to_string(),
                    espera,
                    vertices,
                });
            } else {
                // sem nome de campo: os vértices não ganham um rótulo por isso
                let vazio = crate::Txt::from("");
                self.donas.push(Dona {
                    id,
                    nomes: vec![nome.to_string()],
                    espera,
                    entradas: vertices.iter().map(|v| (vazio.clone(), Some(*v))).collect(),
                });
            }
            return true;
        }
        if self.ctx.eh_vertice_com_arestas(id) {
            self.vistos.remove(&id);
            self.sementes.push(Semente {
                colecao: None,
                nome: nome.to_string(),
                espera,
                vertices: vec![id],
            });
            return true;
        }
        if self.grafo_de_objetos(id, c, nome, espera) {
            return true;
        }
        let mut d = match c {
            Caixa::Dicionario(xs) => self
                .ctx
                .grafo_de(v, nome, self.dona)
                .or_else(|| self.ctx.rede_do_dicionario(id, xs, &self.papeis)),
            Caixa::Vetor(xs) => self
                .ctx
                .tabela_da_variavel(id, xs, nome)
                .or_else(|| self.correntes_pelo_uso(id, xs))
                .or_else(|| match self.de_ligacoes(id) {
                    true => None,
                    false => self.ctx.grafo_de(v, nome, self.dona),
                })
                .or_else(|| match self.cena {
                    true => self.floresta_pelo_uso(id, xs, nome),
                    false => self.ctx.uniao_da_variavel(id, xs, nome),
                }),
            Caixa::Objeto { .. } if self.ctx.papeis_de(id).is_none() => {
                return self.objeto_com_forma(id, c, nome, espera);
            }
            _ => None,
        };
        if let Some(mut d) = d.take() {
            if self.cena && d.forma == "grafo" {
                d.pintura = self.ctx.pintura_do_grafo(self.r, id, &mut d, &self.papeis);
            }
            self.cobrir(v, 2);
            // o item de um dicionário de vizinhos já é a ligação
            let das_ligacoes = match &d.corpo {
                Corpo::Grafo { vertices, .. } => vertices.iter().all(|v| v.id.is_none()),
                _ => false,
            };
            if self.cena && (das_ligacoes || matches!(d.corpo, Corpo::Baldes { .. })) {
                self.cobrir_tudo(id);
            }
            if let (Corpo::Baldes { .. }, Caixa::Vetor(xs), true) =
                (&d.corpo, c, self.rumo(id).is_some())
            {
                let rede = self.ctx.rede_do_papel(self.r, id, xs, &self.papeis);
                self.p.redes.extend(rede.map(|r| (id, Box::new(r))));
            }
            self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
            return true;
        }
        false
    }

    fn rumo(&self, id: u64) -> Option<&'a super::indicios::Rumo> {
        self.papeis.get(&id)?.iter().find_map(|p| p.rumo())
    }

    /// Os objetos de uma coleção que dizem, cada um, de quem ele precisa pela
    /// chave ou pela posição: o desenho é o do grafo, com o que cada um guarda
    /// embaixo dele.
    fn grafo_de_objetos(&mut self, id: u64, c: &'a Caixa, nome: &str, espera: bool) -> bool {
        let Some(rumo) = self.rumo(id) else {
            return false;
        };
        // no vetor de correntes, a tabela dele continua ao lado do grafo
        if rumo.lista.is_none() && matches!(c, Caixa::Vetor(_)) {
            return false;
        }
        let d = match c {
            Caixa::Dicionario(xs) => self.ctx.rede_do_dicionario(id, xs, &self.papeis),
            Caixa::Vetor(xs) => self.ctx.rede_do_papel(self.r, id, xs, &self.papeis),
            _ => None,
        };
        let Some(mut d) = d else { return false };
        if matches!(c, Caixa::Dicionario(_)) {
            d.pintura = self.ctx.pintura_do_grafo(self.r, id, &mut d, &self.papeis);
        }
        // a lista de cada um já são as ligações dele
        let lista = Parte::Campo(rumo.lista.clone().unwrap_or_default());
        let casas: Vec<&Visto> = match c {
            Caixa::Dicionario(xs) => xs.iter().map(|(_, v)| v).collect(),
            Caixa::Vetor(xs) => xs.iter().collect(),
            _ => Vec::new(),
        };
        let listas = casas.into_iter().filter_map(|v| self.ctx.parte(v, &lista));
        let listas = listas.filter_map(|v| self.caixa(v)).map(|(i, _)| i);
        self.nas_ligacoes.extend(listas.collect::<Vec<_>>());
        self.cobrir_tudo(id);
        self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
        true
    }

    /// O código diz que cada item da coleção é uma ligação?
    fn de_ligacoes(&self, id: u64) -> bool {
        let papeis = self.papeis.get(&id);
        papeis.is_some_and(|ps| {
            ps.iter()
                .any(|p| matches!(p.rede, Some(RedeNoCodigo::Arestas { .. })))
        })
    }

    /// O vetor em que o programa sobe de casa em casa até a raiz. Um vetor
    /// chamado `pai` que só guarda de onde a busca veio continua um vetor.
    fn floresta_pelo_uso(&self, id: u64, xs: &'a [Visto], nome: &str) -> Option<Desenho> {
        let papeis = self.papeis.get(&id)?;
        papeis.iter().any(|p| p.sobe).then_some(())?;
        self.ctx.floresta_do_vetor(id, xs, nome)
    }

    /// O vetor em que cada casa é o começo de uma corrente de nós.
    fn correntes_pelo_uso(&self, id: u64, xs: &'a [Visto]) -> Option<Desenho> {
        let papeis = self.papeis.get(&id)?;
        papeis.iter().any(|p| p.correntes).then_some(())?;
        self.ctx.tabela_de_correntes(id, xs)
    }

    fn vetor_que_sobe(&self, campos: &'a [(Txt, Visto)]) -> Option<(u64, &'a [Visto], String)> {
        campos.iter().find_map(|(n, v)| match self.caixa(v) {
            Some((i, Caixa::Vetor(xs)))
                if self.papeis.get(&i)?.iter().any(|p| p.sobe) && xs.len() > 1 =>
            {
                Some((i, xs.as_slice(), n.to_string()))
            }
            _ => None,
        })
    }

    fn objeto_com_forma(&mut self, id: u64, c: &'a Caixa, nome: &str, espera: bool) -> bool {
        let Caixa::Objeto { classe, campos } = c else {
            return false;
        };
        if let Some(d) = self.ctx.tabela_do_objeto(id) {
            // as peças dos baldes também estão numa árvore que começa noutro
            // campo: cada estrutura tem o desenho dela
            let entradas = self.entradas(classe, campos);
            let em_duas = |(campo, _): &(Txt, Option<u64>)| self.guarda_em_duas(classe, campo);
            if entradas.iter().any(em_duas) {
                self.donas.push(Dona {
                    id,
                    nomes: vec![nome.to_string()],
                    espera,
                    entradas,
                });
                self.campos(id, campos, nome, 1, espera);
                return true;
            }
            for (_, v) in campos {
                if let Some((i, Caixa::Vetor(_))) = self.caixa(v) {
                    self.p.cobertas.insert(i);
                    self.cobrir(v, 2);
                }
            }
            if let Corpo::Baldes { baldes, .. } = &d.corpo {
                let nos = baldes.iter().flat_map(|b| &b.entradas);
                self.p.cobertas.extend(nos.filter_map(|e| e.id));
            }
            self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
            return true;
        }
        let forma = self.ctx.formas.get(&**classe).copied();
        let qual = forma.map_or("", |f| f.forma.nome);
        if let Some((vetor, xs, campo)) = self.vetor_que_sobe(campos) {
            // o que decide é o que o programa faz com o campo, não o nome dele
            if let Some(mut d) = self.floresta_pelo_uso(vetor, xs, &campo) {
                d.id = Some(id);
                d.titulo = classe.to_string();
                d.campos = self.ctx.campos_simples(id);
                self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
                self.p.cobertas.insert(vetor);
                self.vistos.insert(vetor);
                self.campos(id, campos, nome, 1, espera);
                return true;
            }
        }
        let do_programa = self.cena && self.r.classes.conhece(classe);
        if qual == "união_busca" && !(do_programa && forma.is_some_and(|f| f.inferida)) {
            if let Some((d, vetor)) = self.ctx.uniao_do_objeto(id) {
                self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
                self.p.cobertas.insert(vetor);
                self.vistos.insert(vetor);
                self.campos(id, campos, nome, 1, espera);
                return true;
            }
        }
        if !matches!(qual, "grafo" | "matriz") {
            return false;
        }
        let opcao = if qual == "grafo" {
            "adjacencia"
        } else {
            "dados"
        };
        let Some(v) = forma
            .and_then(|f| f.campo(opcao))
            .and_then(|n| self.ctx.campo(c, n))
        else {
            return false;
        };
        let conteudo = if let Some(mut d) = self.ctx.grafo_de(v, "grafo", Some(id)) {
            if let (true, Some((i, _))) = (self.cena, self.caixa(v)) {
                d.pintura = self.ctx.pintura_do_grafo(self.r, i, &mut d, &self.papeis);
            }
            d.id = Some(id);
            d.campos = self.ctx.campos_simples(id);
            if forma.is_some_and(|f| !f.inferida) {
                d.porque.clear();
            }
            Conteudo::Cena(Box::new(d))
        } else {
            let nome = if qual == "grafo" { "grafo" } else { "" };
            let Some(d) = self.ctx.grafo_da_grade(v, nome, Some(id)) else {
                return false;
            };
            let Some((dados, Caixa::Vetor(xs))) = self.caixa(v) else {
                return false;
            };
            let linhas: Vec<u64> = xs
                .iter()
                .filter_map(|x| self.caixa(x).map(|(i, _)| i))
                .collect();
            Conteudo::Grade(Grade {
                id: dados,
                forma: "matriz",
                rotulos: self.ctx.rotulos_de(id, linhas.len()).unwrap_or_default(),
                nomes: Default::default(),
                barras: None,
                topo: None,
                linhas,
                rede: Some(Box::new(d)),
            })
        };
        if let Some((i, _)) = self.caixa(v) {
            self.p.cobertas.insert(i);
            self.vistos.insert(i);
            self.cobrir(v, 2);
        }
        // os nomes dos vértices já estão nas linhas e colunas
        if let Conteudo::Grade(g) = &conteudo {
            if !g.rotulos.is_empty() {
                for (_, v) in campos {
                    if let Some((i, Caixa::Vetor(ys))) = self.caixa(v) {
                        if ys.len() == g.rotulos.len() {
                            self.p.cobertas.insert(i);
                        }
                    }
                }
            }
        }
        self.por(id, nome, espera, conteudo);
        true
    }

    /// Os campos que guardam um nó de lista, árvore ou grafo, com o nó de
    /// agora (nenhum, enquanto a estrutura está vazia).
    fn entradas(
        &self,
        classe: &str,
        campos: &[(crate::Txt, Visto)],
    ) -> Vec<(crate::Txt, Option<u64>)> {
        let forma = self.ctx.formas.get(classe);
        campos
            .iter()
            .filter_map(|(nome, v)| {
                let no = match v {
                    // o nó que quer dizer "ninguém" é a estrutura vazia
                    Visto::Ref(i) if self.ctx.ninguem.contains_key(i) => None,
                    Visto::Ref(i) => self.ctx.papeis_de(*i).map(|_| *i),
                    _ => None,
                };
                let marcado = forma.is_some_and(|f| {
                    matches!(f.forma.nome, "lista" | "lista_dupla" | "árvore")
                        && ["inicio", "raiz", "fim"]
                            .iter()
                            .any(|o| f.campo(o) == Some(&**nome))
                        && matches!(v, Visto::Simples { tipo, .. } if *tipo == "nulo")
                });
                let declarado = self.r.classes.no_do_campo(classe, nome).is_some()
                    || self.guarda_em_duas(classe, nome);
                (no.is_some() || marcado || declarado).then(|| (nome.clone(), no))
            })
            .collect()
    }

    /// O campo leva a um objeto que também está na corrente de um balde?
    fn guarda_em_duas(&self, classe: &str, campo: &str) -> bool {
        matches!(self.r.classes.tipo(classe, campo), Some(TipoCampo::Classe(c)) if self.ctx.fio(c).is_some())
    }

    /// As listas, árvores e grafos feitos de objetos ligados.
    fn ligadas(&mut self) {
        for l in self
            .ctx
            .redes_de_objetos(&std::mem::take(&mut self.sementes))
        {
            self.p.cobertas.extend(&l.cobre);
            self.posicao.insert(l.id, self.p.itens.len());
            self.p.itens.push(Item {
                id: l.id,
                nomes: l.nomes,
                espera: l.espera,
                conteudo: Conteudo::Cena(Box::new(l.desenho)),
            });
        }
        let donas = std::mem::take(&mut self.donas);
        let mut soltos = std::mem::take(&mut self.soltos);
        // quem aponta para uma entrada de tabela hash vira um nome nela
        soltos.retain(|s| !self.nomear_entrada(s));
        let presas = match self.cena {
            true => self.presas_aos_nos(&donas, &mut soltos),
            false => Vec::new(),
        };
        let todos = if presas.is_empty() {
            Vec::new()
        } else {
            soltos.clone()
        };
        for l in self.ctx.ligadas(donas, soltos) {
            let antes = self.cena.then(|| self.p.cobertas.clone());
            for id in &l.cobre {
                self.cobrir_tudo(*id);
            }
            if let Some(antes) = antes {
                let mut novas: Vec<u64> = self.p.cobertas.difference(&antes).copied().collect();
                // quem está preso a um nó de outro desenho já podia estar coberto por ele
                let daqui: HashSet<u64> = l.cobre.iter().copied().collect();
                let das_presas = || {
                    let nomes = todos.iter().skip(todos.len() - presas.len());
                    presas
                        .iter()
                        .zip(nomes)
                        .filter(|(x, _)| daqui.contains(&x.1))
                };
                // o nó que só leva o outro (a fila de jogos) não é dono: a floresta fica inteira
                let mut donos: Vec<u64> = das_presas()
                    .filter(|(_, s)| !s.nome.is_empty())
                    .map(|(x, _)| x.0)
                    .collect();
                donos.dedup();
                if donos.len() > 1 {
                    let um = self.dono_em_uso(&donos).and_then(|dono| {
                        let ficam = todos.iter().enumerate().filter(|(i, s)| {
                            daqui.contains(&s.no)
                                && match i.checked_sub(todos.len() - presas.len()) {
                                    Some(k) => presas[k].0 == dono,
                                    None => true,
                                }
                        });
                        let ficam = ficam.map(|(_, s)| s.clone()).collect();
                        self.ctx.ligadas(Vec::new(), ficam).into_iter().next()
                    });
                    self.p
                        .de_donos
                        .push((l.id, donos.len(), um.map(|l| Box::new(l.desenho))));
                }
                if das_presas().next().is_some() {
                    novas.extend(l.cobre.iter().filter(|id| antes.contains(id)));
                }
                novas.sort_unstable();
                self.p.ligadas.push((l.id, novas));
            }
            self.posicao.insert(l.id, self.p.itens.len());
            let a_vista = l.cobre.iter().any(|id| self.da_recursao.contains(id));
            self.p.itens.push(Item {
                id: l.id,
                nomes: l.nomes,
                espera: l.espera && !a_vista,
                conteudo: Conteudo::Cena(Box::new(l.desenho)),
            });
        }
    }

    /// Uma lista ou uma árvore que começa num campo de um nó de outra estrutura
    /// (os recados de cada contato, o jogo que espera na fila) também é
    /// desenhada, desde a cabeça, com o nome do dono dela. Devolve cada
    /// dono com a cabeça da dele, na ordem em que entraram em `soltos`.
    fn presas_aos_nos(&self, donas: &[Dona], soltos: &mut Vec<Solto>) -> Vec<(u64, u64)> {
        let ctx = &self.ctx;
        let classe_de = |id: u64| match ctx.montao.get(&id) {
            Some(Caixa::Objeto { classe, .. }) => Some(&**classe),
            _ => None,
        };
        let das_donas = donas.iter().flat_map(|d| {
            d.entradas
                .iter()
                .filter_map(|(_, x)| Some(((*x)?, d.espera)))
        });
        let mut fila: Vec<(u64, bool)> = das_donas
            .chain(soltos.iter().map(|s| (s.no, s.espera)))
            .collect();
        // as fichas de uma tabela de espalhamento também são nós com dono
        for i in &self.p.itens {
            if let Conteudo::Cena(d) = &i.conteudo {
                if let Corpo::Baldes { baldes, .. } = &d.corpo {
                    let nos = baldes.iter().flat_map(|b| &b.entradas);
                    fila.extend(nos.filter_map(|e| Some((e.id?, i.espera))));
                }
            }
        }
        // o que a função de agora alcança vem antes do que só as que esperam alcançam
        fila.sort_by_key(|(_, espera)| *espera);
        let mut fila = std::collections::VecDeque::from(fila);
        let mut vistos: HashSet<u64> = HashSet::new();
        let mut presas: Vec<(u64, u64)> = Vec::new();
        while let Some((id, espera)) = fila.pop_front() {
            let Some(p) = ctx.papeis_de(id).filter(|_| vistos.insert(id)) else {
                continue;
            };
            let (Some(no @ Caixa::Objeto { classe, campos }), true) =
                (ctx.montao.get(&id).copied(), presas.len() < GUARDADOS)
            else {
                continue;
            };
            fila.extend(ctx.vizinhos_do_no(id, &p).into_iter().map(|x| (x, espera)));
            let de_fora: Vec<(&Txt, u64)> = campos
                .iter()
                .filter(|(c, _)| !p.eh_ligacao(c))
                .filter_map(|(c, v)| match v {
                    Visto::Ref(x) if !ctx.ninguem.contains_key(x) => Some((c, *x)),
                    _ => None,
                })
                .filter(|(_, x)| {
                    // um valor (o caso de uma enumeração, uma equipe) não leva a
                    // ninguém; e quem aponta de volta para o dono já diz de quem é
                    let anda = ctx.papeis_de(*x).is_some_and(|p| p.ligacoes().next().is_some());
                    let do_dono = |t: &TipoCampo| match t {
                        TipoCampo::Classe(c) => **c == **classe,
                        TipoCampo::Vetor(t) | TipoCampo::Dicionario(t) => {
                            matches!(&**t, TipoCampo::Classe(c) if **c == **classe)
                        }
                        _ => false,
                    };
                    let volta = matches!(ctx.montao.get(x), Some(Caixa::Objeto { classe: outra, campos })
                        if campos.iter().any(|(c, _)| ctx.classes.tipo(outra, c).is_some_and(do_dono)));
                    let outra = classe_de(*x).is_some_and(|c| !ctx.classes.aparentadas(classe, c));
                    anda && outra && !volta
                })
                .collect();
            let nomeia = ctx.campo_que_nomeia(no, &p, false);
            for (k, (campo, x)) in de_fora.iter().enumerate() {
                if nomeia.as_deref() != Some(&***campo) && de_fora[..k].iter().any(|(_, y)| y == x)
                {
                    continue;
                }
                let quem = nomeia
                    .as_deref()
                    .filter(|n| *n != &***campo)
                    .and_then(|n| ctx.campo(no, n))
                    .map(|v| super::extrair::sem_aspas(&ctx.resumo(v)));
                let nome = match quem {
                    // o nó só leva o outro: a ordem da fila já diz de quem ele é
                    None => String::new(),
                    Some(_) if k > 0 => campo.to_string(),
                    Some(q) if de_fora.len() > 1 => q,
                    Some(q) => format!("{q}.{campo}"),
                };
                presas.push((id, *x));
                fila.push_back((*x, espera));
                soltos.push(Solto {
                    no: *x,
                    nome,
                    espera,
                    de_fora: false,
                });
            }
        }
        presas
    }

    /// Dos donos de uma lista cada um, aquele de que a linha de agora fala: o
    /// do método, o de uma variável ou o que ela leu.
    fn dono_em_uso(&self, donos: &[u64]) -> Option<u64> {
        let r = self.r;
        let quadro = r.quadros.last();
        let fora = r.globais.iter().filter(|_| r.quadros.len() < 2);
        let vs = quadro.into_iter().flat_map(|q| &q.variaveis).chain(fora);
        let mut na_mao: Vec<(bool, u64)> = vs
            .filter_map(|(n, v)| match v {
                Visto::Ref(id) if donos.contains(id) => Some((**n != *"isto", *id)),
                _ => None,
            })
            .collect();
        na_mao.sort_by_key(|x| x.0);
        let usados = r.usos.objetos.escritas.iter().chain(&r.usos.objetos.lidas);
        let mut usados = usados.copied().filter(|id| donos.contains(id));
        na_mao.first().map(|x| x.1).or_else(|| usados.next())
    }

    fn nomear_entrada(&mut self, s: &Solto) -> bool {
        for i in &mut self.p.itens {
            let Conteudo::Cena(d) = &mut i.conteudo else {
                continue;
            };
            let Corpo::Baldes { baldes, .. } = &mut d.corpo else {
                continue;
            };
            let no = baldes
                .iter_mut()
                .flat_map(|b| &mut b.entradas)
                .find(|e| e.id == Some(s.no));
            let em_duas = matches!(self.ctx.montao.get(&s.no), Some(Caixa::Objeto { classe, .. }) if self.ctx.fio(classe).is_some());
            if let Some(e) = no {
                let nome = crate::Txt::from(s.nome.as_str());
                if !s.espera && !matches!(&*s.nome, "" | "isto") && !e.nomes.contains(&nome) {
                    e.nomes.push(nome);
                }
                return !em_duas;
            }
        }
        false
    }

    /// A classe do objeto tem uma forma com desenho próprio?
    fn marcada(&self, c: &Caixa) -> bool {
        let Caixa::Objeto { classe, .. } = c else {
            return false;
        };
        self.r
            .visualizar
            .iter()
            .any(|(n, f)| n == classe && f.forma.nome != "nó")
    }
}
