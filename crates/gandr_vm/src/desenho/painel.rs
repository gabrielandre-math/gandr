//! O que o painel do editor desenha em cada passo, sem o aluno marcar nada:
//! as estruturas que as variáveis alcançam, cada uma com o nome que tem no
//! programa.
//!
//! Vetor, matriz, tupla, conjunto e dicionário saem como [`Item::Grade`]: a
//! página desenha as casas a partir do próprio montão, uma faixa por vez se
//! forem muitas. As outras formas saem como [`Desenho`], com as peças já
//! dispostas.

use std::collections::{HashMap, HashSet};

use super::extrair::desenho_do_objeto;
use super::{mapa_montao, Desenho};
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
    let mut m = Montador {
        r,
        montao: mapa_montao(r),
        posicao: HashMap::new(),
        vistos: HashSet::new(),
        p: Painel::default(),
    };
    let n = r.quadros.len();
    if let Some(q) = r.quadros.last() {
        for (nome, v) in &q.variaveis {
            m.visitar(v, nome, 0, false);
        }
    }
    for (nome, v) in &r.globais {
        m.visitar(v, nome, 0, false);
    }
    for q in r.quadros[..n.saturating_sub(1)].iter().rev() {
        for (nome, v) in &q.variaveis {
            m.visitar(v, nome, 0, true);
        }
    }
    let mut p = m.p;
    // sempre na mesma ordem, a de criação: o desenho não pula de lugar
    // quando uma função começa ou termina
    p.itens.sort_by_key(|i| (i.espera, i.id));
    p
}

struct Montador<'a> {
    r: &'a Retrato,
    montao: HashMap<u64, &'a Caixa>,
    /// Onde cada estrutura está em `p.itens`.
    posicao: HashMap<u64, usize>,
    vistos: HashSet<u64>,
    p: Painel,
}

impl<'a> Montador<'a> {
    fn caixa(&self, v: &Visto) -> Option<(u64, &'a Caixa)> {
        match v {
            Visto::Ref(id) => self.montao.get(id).map(|c| (*id, *c)),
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
            Caixa::Objeto { campos, .. } => {
                if self.marcada(c) {
                    if let Some(d) = desenho_do_objeto(self.r, id) {
                        self.por(id, nome, espera, Conteudo::Cena(Box::new(d)));
                        return;
                    }
                }
                if fundura < FUNDURA {
                    for (campo, v) in campos {
                        self.visitar(v, &format!("{nome}.{campo}"), fundura + 1, espera);
                    }
                }
            }
            Caixa::Funcao(_) => {}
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
