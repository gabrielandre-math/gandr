//! Objetos comuns, registros, variantes com dados, funções e valores da
//! biblioteca no painel do passo a passo: um cartão para cada, com um campo
//! por linha, e uma seta de cada campo que guarda outro objeto até o cartão
//! dele. Cada objeto aparece uma vez só, então dois nomes dão no mesmo cartão
//! e um ciclo não trava.
//!
//! O que é desenhado, e em que cartão, vem de [`super::painel`].

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use super::extrair::Ctx;
use super::{Elemento, Usado};
use crate::nativo::Vista;
use crate::{Caixa, FuncaoVista, Marcas, Txt, Visto};

/// Cartões de um desenho; o resto vira "mais 5 objetos".
pub const MAXIMO_CARTOES: usize = 16;
/// Linhas de um cartão.
const MAXIMO_CAMPOS: usize = 14;
/// Itens de um vetor, tupla ou conjunto que cabem dentro do cartão.
pub const CABEM: usize = 8;
/// Pares de um dicionário que cabem dentro do cartão.
pub const CABEM_PARES: usize = 6;
/// Letras de um valor.
const LETRAS: usize = 24;

/// O que há na linha de um campo.
#[derive(Debug, Clone, PartialEq)]
pub enum NoCampo {
    /// Um valor numa casa; `livre`: ainda não há nada (nulo).
    Casa { el: Elemento, livre: bool },
    /// Um vetor, tupla ou conjunto pequeno, casa por casa.
    Casas {
        itens: Vec<Elemento>,
        indices: bool,
        /// As variáveis que dizem uma posição dele.
        apontados: Vec<(Txt, usize)>,
        vazio: &'static str,
    },
    /// Um dicionário pequeno.
    Pares(Vec<(Elemento, Elemento)>),
    /// Uma seta até o cartão desta posição.
    Liga { cartao: usize, uso: Usado },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Campo {
    pub nome: Txt,
    pub valor: NoCampo,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cartao {
    /// Número do objeto; num vetor misto, um valor solto não tem.
    pub id: Option<u64>,
    pub titulo: String,
    /// As variáveis que apontam para ele.
    pub nomes: Vec<Txt>,
    pub campos: Vec<Campo>,
    /// Campos que não couberam.
    pub faltam: usize,
    pub uso: Usado,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cartoes {
    pub cartoes: Vec<Cartao>,
    /// Os itens de um vetor, lado a lado, com a posição embaixo de cada um.
    pub em_fila: bool,
    /// Cartões que não couberam.
    pub faltam: usize,
}

/// Um objeto que vai virar cartão, com as variáveis que apontam para ele.
#[derive(Debug, Clone, Default)]
pub(super) struct Comum {
    pub id: u64,
    pub nomes: Vec<String>,
    /// Só as chamadas que esperam o alcançam.
    pub espera: bool,
}

/// Um valor em poucas letras, com reticências.
fn curto(s: &str) -> String {
    if s.chars().count() <= LETRAS {
        return s.to_string();
    }
    let mut t: String = s.chars().take(LETRAS - 1).collect();
    t.push('…');
    t
}

/// `Forma.Circulo` vira `Circulo`: dentro da enumeração, o nome da variante basta.
fn variante(classe: &str) -> Option<&str> {
    classe.rsplit_once('.').map(|(_, v)| v)
}

impl<'a> Ctx<'a> {
    /// A variante sem dados de uma enumeração, ou um objeto de classe sem
    /// campo nenhum, é um valor só: `Naipe.Copas`.
    pub(super) fn sem_dados(&self, v: &Visto) -> bool {
        matches!(self.caixa(v), Some(Caixa::Objeto { classe, campos })
            if campos.is_empty() && self.classes.eh_variante(classe))
    }

    /// Um valor que cabe numa casa: um número, um texto, uma variante sem dados.
    pub(super) fn valor_so(&self, v: &Visto) -> bool {
        matches!(v, Visto::Simples { .. })
            || self.sem_dados(v)
            || matches!(self.caixa(v), Some(Caixa::Funcao(_)))
    }

    /// Uma coleção pequena de valores que cabe inteira na linha de um campo.
    pub(super) fn cabe_no_campo(&self, c: &Caixa) -> bool {
        match c {
            Caixa::Vetor(xs) | Caixa::Tupla(xs) | Caixa::Conjunto(xs) => {
                let letras: usize = xs.iter().map(|x| self.em_casa(x).chars().count()).sum();
                xs.len() <= CABEM && letras <= 48 && xs.iter().all(|x| self.valor_so(x))
            }
            Caixa::Dicionario(xs) => {
                xs.len() <= CABEM_PARES
                    && xs.iter().all(|(k, v)| self.valor_so(k) && self.valor_so(v))
            }
            _ => false,
        }
    }

    /// O valor como aparece numa casa: o que não cabe nela diz o que é e
    /// quanto tem (`vetor de 40`), nunca o texto cru do montão.
    pub(super) fn em_casa(&self, v: &Visto) -> String {
        let quantos = |nome: &str, n: usize, vazio: &str| match n {
            0 => format!("{nome} {vazio}"),
            _ => format!("{nome} de {n}"),
        };
        let c = match v {
            Visto::Simples { texto, tipo } if *tipo == "classe" => {
                return curto(&format!("classe {texto}"))
            }
            Visto::Simples { texto, .. } => return curto(texto),
            Visto::Ref(id) => match self.montao.get(id) {
                Some(c) => *c,
                None => return "?".into(),
            },
        };
        match c {
            Caixa::Vetor(xs) => quantos("vetor", xs.len(), "vazio"),
            Caixa::Tupla(xs) => quantos("tupla", xs.len(), "vazia"),
            Caixa::Conjunto(xs) => quantos("conjunto", xs.len(), "vazio"),
            Caixa::Dicionario(xs) => quantos("dicionário", xs.len(), "vazio"),
            Caixa::Funcao(n) => format!("função {n}"),
            Caixa::Nativo(n) => n.curto(),
            Caixa::Objeto { classe, .. } if self.sem_dados(v) => curto(classe),
            Caixa::Objeto { classe, campos } => {
                // o primeiro texto diz qual objeto é melhor do que um número
                let simples = |quer: Option<&str>| {
                    campos.iter().find_map(|(_, v)| match v {
                        Visto::Simples { texto, tipo }
                            if quer.map_or(*tipo != "nulo", |q| q == *tipo) =>
                        {
                            Some(texto)
                        }
                        _ => None,
                    })
                };
                let nome = variante(classe).unwrap_or(classe);
                match simples(Some("texto")).or_else(|| simples(None)) {
                    Some(t) => curto(&format!("{nome} {t}")),
                    None => curto(nome),
                }
            }
        }
    }

    /// O nome dentro de um nó sem valor: a variante, com os dados dela que
    /// não são outros nós (`Soma`, `Num(2)`).
    pub(super) fn nome_no_no(&self, id: u64, classe: &str) -> String {
        let Some(Caixa::Objeto { campos, .. }) = self.montao.get(&id).copied() else {
            return classe.to_string();
        };
        if !self.classes.eh_variante(classe) {
            return classe.to_string();
        }
        let dados: Vec<String> = campos
            .iter()
            .filter(|(_, v)| self.valor_so(v))
            .map(|(_, v)| self.em_casa(v))
            .collect();
        let nome = variante(classe).unwrap_or(classe);
        if dados.is_empty() {
            nome.to_string()
        } else {
            format!("{nome}({})", dados.join(", "))
        }
    }

    fn casa(&self, v: &Visto, uso: Usado) -> Elemento {
        Elemento {
            texto: self.em_casa(v),
            uso,
            ..Default::default()
        }
    }

    /// O que o passo fez com o campo do objeto.
    fn uso_do_campo(&self, id: u64, campo: &str) -> Usado {
        let campos = self.usos.and_then(|u| u.campos.get(&id));
        match campos.and_then(|cs| cs.iter().find(|(c, _)| **c == *campo)) {
            Some((_, true)) => Usado::Escrita,
            Some((_, false)) => Usado::Lida,
            None => Usado::Nao,
        }
    }

    /// A linha de um campo que não leva a outro cartão. `inteiro`: a coleção
    /// não aparece em outro lugar, então pode sair casa por casa aqui.
    fn no_campo(&self, v: &Visto, uso: Usado, inteiro: bool) -> NoCampo {
        fn uso_em<T: PartialEq>(m: Option<&Marcas<T>>, x: &T) -> Usado {
            match m {
                Some(m) if m.escritas.contains(x) => Usado::Escrita,
                Some(m) if m.lidas.contains(x) => Usado::Lida,
                Some(m) if m.passadas.contains(x) => Usado::Passada,
                _ => Usado::Nao,
            }
        }
        if let (true, Visto::Ref(id), Some(c)) = (inteiro, v, self.caixa(v)) {
            let casas = self.usos.and_then(|u| u.casas.get(id));
            let chaves = self.usos.and_then(|u| u.chaves.get(id));
            match c {
                Caixa::Vetor(xs) | Caixa::Tupla(xs) => {
                    let apontados = self.usos.into_iter().flat_map(|u| &u.apontados);
                    return NoCampo::Casas {
                        itens: xs
                            .iter()
                            .enumerate()
                            .map(|(i, x)| self.casa(x, uso_em(casas, &i)))
                            .collect(),
                        indices: true,
                        apontados: apontados
                            .filter(|a| a.estrutura == *id && a.eixo == 0)
                            .filter_map(|a| {
                                let i = usize::try_from(a.valor).ok()?;
                                (i < xs.len()).then(|| (a.nome.clone(), i))
                            })
                            .collect(),
                        vazio: "vazio",
                    };
                }
                Caixa::Conjunto(xs) => {
                    return NoCampo::Casas {
                        itens: xs.iter().map(|x| self.casa(x, uso_em(chaves, x))).collect(),
                        indices: false,
                        apontados: Vec::new(),
                        vazio: "conjunto vazio",
                    }
                }
                Caixa::Dicionario(xs) => {
                    let par = |(k, v): &(Visto, Visto)| {
                        let uso = uso_em(chaves, k);
                        (self.casa(k, uso), self.casa(v, uso))
                    };
                    return if xs.is_empty() {
                        NoCampo::Casas {
                            itens: Vec::new(),
                            indices: false,
                            apontados: Vec::new(),
                            vazio: "dicionário vazio",
                        }
                    } else {
                        NoCampo::Pares(xs.iter().map(par).collect())
                    };
                }
                _ => {}
            }
        }
        NoCampo::Casa {
            livre: matches!(v, Visto::Simples { tipo, .. } if *tipo == "nulo"),
            el: self.casa(v, uso),
        }
    }

    /// O cartão de um objeto. `onde` diz o cartão de outro objeto, e `dentro`
    /// as coleções que saem casa por casa no campo.
    pub(super) fn cartao(
        &self,
        id: u64,
        onde: &HashMap<u64, usize>,
        dentro: &HashSet<u64>,
    ) -> Cartao {
        let Some(Caixa::Objeto { classe, campos }) = self.montao.get(&id).copied() else {
            return Cartao::default();
        };
        let faltam = campos.len().saturating_sub(MAXIMO_CAMPOS);
        Cartao {
            id: Some(id),
            titulo: classe.to_string(),
            campos: campos
                .iter()
                .take(MAXIMO_CAMPOS)
                .map(|(nome, v)| {
                    let uso = self.uso_do_campo(id, nome);
                    let valor = match v {
                        Visto::Ref(x) if onde.contains_key(x) => NoCampo::Liga {
                            cartao: onde[x],
                            uso,
                        },
                        Visto::Ref(x) => self.no_campo(v, uso, dentro.contains(x)),
                        _ => self.no_campo(v, uso, false),
                    };
                    Campo {
                        nome: nome.clone(),
                        valor,
                    }
                })
                .collect(),
            faltam,
            ..Default::default()
        }
    }

    /// O cartão de uma função guardada numa variável.
    pub(super) fn cartao_da_funcao(&self, id: u64, nome: &str, f: &FuncaoVista) -> Cartao {
        let mut campos = Vec::new();
        if !f.parametros.is_empty() {
            let itens = f.parametros.iter().map(|p| Elemento::novo(&**p));
            campos.push(Campo {
                nome: "recebe".into(),
                valor: NoCampo::Casas {
                    itens: itens.collect(),
                    indices: false,
                    apontados: Vec::new(),
                    vazio: "",
                },
            });
        }
        for (n, v) in f.guarda.iter().take(MAXIMO_CAMPOS) {
            campos.push(Campo {
                nome: format!("guarda {n}").into(),
                valor: self.no_campo(
                    v,
                    Usado::Nao,
                    self.caixa(v).is_some_and(|c| self.cabe_no_campo(c)),
                ),
            });
        }
        let anonima = nome.is_empty() || nome.contains(['(', '<', ' ']);
        Cartao {
            id: Some(id),
            titulo: if anonima {
                "função sem nome".into()
            } else {
                format!("função {nome}")
            },
            campos,
            faltam: f.guarda.len().saturating_sub(MAXIMO_CAMPOS),
            ..Default::default()
        }
    }

    /// O cartão de um valor da biblioteca feito de partes (uma resposta, um arquivo).
    pub(super) fn cartao_nativo(&self, id: u64, tipo: &str, vista: &Vista) -> Cartao {
        let Vista::Campos(partes) = vista else {
            return Cartao::default();
        };
        Cartao {
            id: Some(id),
            titulo: tipo.to_string(),
            campos: partes
                .iter()
                .map(|(nome, valor)| Campo {
                    nome: Txt::from(*nome),
                    valor: NoCampo::Casa {
                        el: Elemento::novo(curto(valor)),
                        livre: false,
                    },
                })
                .collect(),
            ..Default::default()
        }
    }

    /// Os itens de um vetor com objetos de classes diferentes, um cartão por item.
    pub(super) fn cartoes_em_fila(&self, id: u64, xs: &[Visto], dentro: &HashSet<u64>) -> Cartoes {
        let casas = self.usos.and_then(|u| u.casas.get(&id));
        let cartoes = xs.iter().take(MAXIMO_CARTOES).enumerate().map(|(i, x)| {
            let mut c = match (x, self.caixa(x)) {
                (Visto::Ref(id), Some(Caixa::Objeto { .. })) if !self.sem_dados(x) => {
                    self.cartao(*id, &HashMap::new(), dentro)
                }
                _ => Cartao {
                    titulo: self.em_casa(x),
                    ..Default::default()
                },
            };
            if let Some(m) = casas {
                c.uso = if m.escritas.contains(&i) {
                    Usado::Escrita
                } else if m.lidas.contains(&i) {
                    Usado::Lida
                } else if m.passadas.contains(&i) {
                    Usado::Passada
                } else {
                    Usado::Nao
                };
            }
            c
        });
        Cartoes {
            cartoes: cartoes.collect(),
            em_fila: true,
            faltam: xs.len().saturating_sub(MAXIMO_CARTOES),
        }
    }

    /// Junta os objetos ligados por algum campo, cada grupo na ordem em que
    /// se chega a eles a partir das variáveis. Devolve também o que não coube.
    pub(super) fn grupos_de_comuns(&self, comuns: &[Comum]) -> Vec<(Vec<u64>, usize)> {
        let sao: BTreeMap<u64, &Comum> = comuns.iter().map(|c| (c.id, c)).collect();
        let saem = |id: u64| -> Vec<u64> {
            match self.montao.get(&id).copied() {
                Some(Caixa::Objeto { campos, .. }) => campos
                    .iter()
                    .filter_map(|(_, v)| match v {
                        Visto::Ref(x) if sao.contains_key(x) => Some(*x),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            }
        };
        // quem é vizinho de quem, nos dois sentidos, para achar cada grupo
        let mut vizinhos: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for &a in sao.keys() {
            vizinhos.entry(a).or_default();
            for b in saem(a) {
                vizinhos.entry(a).or_default().push(b);
                vizinhos.entry(b).or_default().push(a);
            }
        }
        let mut vistos: HashSet<u64> = HashSet::new();
        let mut grupos = Vec::new();
        for &a in sao.keys() {
            if !vistos.insert(a) {
                continue;
            }
            let mut grupo = vec![a];
            let mut k = 0;
            while k < grupo.len() {
                for &b in &vizinhos[&grupo[k]] {
                    if vistos.insert(b) {
                        grupo.push(b);
                    }
                }
                k += 1;
            }
            grupo.sort_unstable();
            // primeiro os que ninguém do grupo aponta, depois os que têm nome
            let apontado: HashSet<u64> = grupo
                .iter()
                .flat_map(|&x| saem(x).into_iter().filter(move |&y| y != x))
                .collect();
            let mut raizes: Vec<u64> = grupo.clone();
            raizes.sort_by_key(|x| (apontado.contains(x), sao[x].nomes.is_empty(), *x));
            let mut ordem = Vec::new();
            let mut postos = HashSet::new();
            for r in raizes {
                let mut fila = VecDeque::from([r]);
                while let Some(x) = fila.pop_front() {
                    if postos.insert(x) {
                        ordem.push(x);
                        fila.extend(saem(x));
                    }
                }
            }
            let faltam = ordem.len().saturating_sub(MAXIMO_CARTOES);
            ordem.truncate(MAXIMO_CARTOES);
            grupos.push((ordem, faltam));
        }
        grupos
    }
}

impl Cartoes {
    /// Os cartões em texto, um por linha: `Conta { titular: "Ana", saldo: 80 }`.
    pub fn em_texto(&self) -> String {
        let juntar = |xs: &[Elemento]| {
            xs.iter()
                .map(|e| e.texto.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut s = String::new();
        for c in &self.cartoes {
            let campos: Vec<String> = c
                .campos
                .iter()
                .map(|f| {
                    let v = match &f.valor {
                        NoCampo::Casa { el, .. } => el.texto.clone(),
                        NoCampo::Casas { itens, .. } => format!("[{}]", juntar(itens)),
                        NoCampo::Pares(ps) => {
                            let ps: Vec<String> = ps
                                .iter()
                                .map(|(k, v)| format!("{}: {}", k.texto, v.texto))
                                .collect();
                            format!("{{{}}}", ps.join(", "))
                        }
                        NoCampo::Liga { cartao, .. } => self
                            .cartoes
                            .get(*cartao)
                            .map(|c| format!("→ {}", c.titulo))
                            .unwrap_or_default(),
                    };
                    format!("{}: {v}", f.nome)
                })
                .collect();
            if campos.is_empty() {
                s.push_str(&format!("{}\n", c.titulo));
            } else {
                s.push_str(&format!("{} {{ {} }}\n", c.titulo, campos.join(", ")));
            }
        }
        if self.faltam > 0 {
            s.push_str(&format!("mais {}\n", self.faltam));
        }
        s
    }
}
