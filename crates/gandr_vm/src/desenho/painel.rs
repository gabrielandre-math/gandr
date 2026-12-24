//! O que o painel do editor desenha em cada passo, sem o aluno marcar nada:
//! as estruturas que as variáveis alcançam, cada uma com o nome que tem no
//! programa.
//!
//! Vetor, matriz, tupla, conjunto e dicionário saem como [`Item::Grade`]: a
//! página desenha as casas a partir do próprio montão, uma faixa por vez se
//! forem muitas. As outras formas saem como [`Desenho`], com as peças já
//! dispostas.

use std::collections::{HashMap, HashSet};

use super::extrair::Ctx;
use super::ligados::{Dona, Solto};
use super::Desenho;
use crate::{Caixa, Retrato, Visto};

/// Campos seguidos a partir de uma variável (`loja.estoque.itens`).
const FUNDURA: usize = 4;
/// Camadas de um vetor de matrizes desenhadas uma a uma.
const CAMADAS: usize = 12;

/// Vetor, matriz, tupla, conjunto ou dicionário.
#[derive(Debug, Clone, PartialEq)]
pub struct Grade {
    pub id: u64,
    pub forma: &'static str,
    /// Os números dos vetores de cada linha, numa matriz.
    pub linhas: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Conteudo {
    Grade(Grade),
    Cena(Box<Desenho>),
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
}

/// O que desenhar do retrato.
pub fn painel(r: &Retrato) -> Painel {
    let mut ctx = Ctx::novo(r);
    ctx.usos = Some(&r.usos);
    let mut m = Montador {
        r,
        ctx,
        donas: Vec::new(),
        soltos: Vec::new(),
        posicao: HashMap::new(),
        vistos: HashSet::new(),
        global: false,
        p: Painel::default(),
    };
    let n = r.quadros.len();
    if let Some(q) = r.quadros.last() {
        for (nome, v) in &q.variaveis {
            m.visitar(v, nome, 0, false);
        }
    }
    m.global = true;
    for (nome, v) in &r.globais {
        m.visitar(v, nome, 0, false);
    }
    for q in r.quadros[..n.saturating_sub(1)].iter().rev() {
        for (nome, v) in &q.variaveis {
            m.visitar(v, nome, 0, true);
        }
    }
    m.ligadas();
    let mut p = m.p;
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

struct Montador<'a> {
    r: &'a Retrato,
    ctx: Ctx<'a>,
    donas: Vec<Dona>,
    soltos: Vec<Solto>,
    /// Onde cada estrutura está em `p.itens`.
    posicao: HashMap<u64, usize>,
    vistos: HashSet<u64>,
    /// As variáveis visitadas agora são as globais.
    global: bool,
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
            return;
        }
        let grade = |forma, linhas| Conteudo::Grade(Grade { id, forma, linhas });
        match c {
            Caixa::Vetor(xs) if self.eh_matriz(xs) => {
                // um vetor de matrizes: uma grade por camada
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
                self.por(id, nome, espera, grade("matriz", linhas));
            }
            Caixa::Vetor(_) => self.por(id, nome, espera, grade("vetor", Vec::new())),
            Caixa::Tupla(_) => self.por(id, nome, espera, grade("tupla", Vec::new())),
            Caixa::Conjunto(_) => self.por(id, nome, espera, grade("conjunto", Vec::new())),
            Caixa::Dicionario(_) => self.por(id, nome, espera, grade("dicionário", Vec::new())),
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
                    if let Some(mut d) = self.ctx.desenho(id) {
                        d.campos = self.ctx.campos_simples(id);
                        if d.inferida {
                            d.porque = "pelo nome da classe e dos campos".into();
                        }
                        self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
                        return;
                    }
                }
                if fundura < FUNDURA {
                    for (campo, v) in campos {
                        let no = matches!(v, Visto::Ref(i) if self.ctx.papeis_de(*i).is_some());
                        if !no {
                            self.visitar(v, &format!("{nome}.{campo}"), fundura + 1, espera);
                        }
                    }
                }
            }
            Caixa::Funcao(_) => {}
        }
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
                let declarado = self.r.classes.no_do_campo(classe, nome).is_some();
                (no.is_some() || marcado || declarado).then(|| (nome.clone(), no))
            })
            .collect()
    }

    /// As listas, árvores e grafos feitos de objetos ligados.
    fn ligadas(&mut self) {
        let donas = std::mem::take(&mut self.donas);
        let soltos = std::mem::take(&mut self.soltos);
        for l in self.ctx.ligadas(donas, soltos) {
            self.p.cobertas.extend(&l.cobre);
            self.posicao.insert(l.id, self.p.itens.len());
            self.p.itens.push(Item {
                id: l.id,
                nomes: l.nomes,
                espera: l.espera,
                conteudo: Conteudo::Cena(Box::new(l.desenho)),
            });
        }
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
