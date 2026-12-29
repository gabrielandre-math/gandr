//! Listas, árvores e grafos feitos de objetos que apontam uns para os outros,
//! para o painel do passo a passo: a estrutura inteira num desenho só, com os
//! nós que ainda não entraram (ou acabaram de sair), as variáveis em cima dos
//! nós que elas apontam e o que o passo leu e escreveu.
//!
//! A forma vem de [`super::reconhecer`].

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use gandr_diagnosticos::visualizar::Visualizar;

use super::extrair::{normal, sem_aspas, Ctx};
use super::reconhecer::{
    abre_em_dois, em_correntes, forma_dos_nos, muda_de_corrente, papeis, para_frente, so_voltam,
    vai_sem_volta, FormaDosNos, Liga, Papeis, TipoCampo,
};
use super::{Aresta, Arvore, CorNo, Corpo, Desenho, Elemento, No, NoDeLista, Passeio, Seta, Usado};
use crate::{Caixa, Txt, Visto};

/// Nós de lista e de árvore que cabem inteiros no desenho; acima disso, só o
/// começo, o fim e a volta dos que o passo usa.
const MAXIMO_LISTA: usize = 40;
const MAXIMO_ARVORE: usize = 64;
/// Ligações olhadas para decidir a forma de um grupo de nós.
const AMOSTRA: usize = 400;

/// Os papéis dos campos já calculados, por classe.
pub(super) type PapeisDaClasse<'a> = RefCell<HashMap<&'a str, DaClasse>>;

#[derive(Default)]
pub(super) struct DaClasse {
    /// Os campos cujo tipo declarado basta para dizer o papel.
    sabidos: Vec<bool>,
    papeis: Option<Rc<Papeis>>,
    /// Não tem ligação, mas é filha de quem tem (`Numero`, numa conta).
    folha: bool,
}

/// Chaves de um nó desenhadas uma a uma.
const CHAVES_NO_NO: usize = 12;
/// Campos de um nó de árvore que valem ficar à vista, ao lado dele.
const ROTULOS: &[&str] = &[
    "altura",
    "alt",
    "height",
    "h",
    "fb",
    "fator",
    "balanceamento",
    "fatorbalanceamento",
    "fatordebalanceamento",
    "balanco",
    "balance",
    "cor",
    "color",
];

/// Um objeto que guarda o começo de uma estrutura ligada (`cabeca`, `raiz`).
#[derive(Debug, Clone, Default)]
pub(super) struct Dona {
    pub id: u64,
    pub nomes: Vec<String>,
    pub espera: bool,
    /// Os campos que guardam um nó, com o nó de agora.
    pub entradas: Vec<(Txt, Option<u64>)>,
}

/// Uma variável que aponta direto para um nó.
#[derive(Debug, Clone)]
pub(super) struct Solto {
    pub no: u64,
    pub nome: String,
    pub espera: bool,
    /// É global ou de uma função que espera a de agora terminar.
    pub de_fora: bool,
}

/// Um desenho pronto, com o que ele cobre do montão.
pub(super) struct Ligada {
    pub id: u64,
    pub nomes: Vec<String>,
    pub espera: bool,
    pub desenho: Desenho,
    pub cobre: Vec<u64>,
}

/// Um número estável, longe dos números dos objetos, para o desenho dos nós
/// de uma classe que não estão em nenhuma estrutura.
pub(super) fn numero_da_familia(classe: &str) -> u64 {
    let soma = classe
        .bytes()
        .fold(7u64, |h, b| (h * 31 + u64::from(b)) % 1_000_000_007);
    (1 << 40) + soma
}

/// Conjuntos que se juntam (união e busca).
#[derive(Default)]
struct Grupos(HashMap<u64, u64>);

impl Grupos {
    fn achar(&mut self, x: u64) -> u64 {
        let p = *self.0.entry(x).or_insert(x);
        if p == x {
            return x;
        }
        let r = self.achar(p);
        self.0.insert(x, r);
        r
    }

    fn unir(&mut self, a: u64, b: u64) {
        let (a, b) = (self.achar(a), self.achar(b));
        self.0.insert(a.max(b), a.min(b));
    }
}

impl<'a> Ctx<'a> {
    /// Os papéis dos campos do objeto `id` (nenhum, se não é um nó).
    pub(super) fn papeis_de(&self, id: u64) -> Option<Rc<Papeis>> {
        let Some(Caixa::Objeto { classe, campos }) = self.montao.get(&id).copied() else {
            return None;
        };
        let mut guardados = self.papeis_da_classe.borrow_mut();
        let da_classe = guardados.entry(&**classe).or_insert_with(|| DaClasse {
            sabidos: campos
                .iter()
                .map(|(n, _)| match self.classes.tipo(classe, n) {
                    Some(TipoCampo::Classe(c)) => self.classes.conhece(c),
                    Some(TipoCampo::Vetor(t) | TipoCampo::Dicionario(t)) => {
                        !matches!(**t, TipoCampo::Vetor(_))
                    }
                    _ => false,
                })
                .collect(),
            papeis: None,
            folha: self.cena
                && self.classes.conhece(classe)
                && self.classes.tipo_da_ligacao(classe).is_some(),
        });
        let folha = da_classe.folha;
        // o papel de um campo sem tipo depende do que ele guarda agora
        let igual_para_todos = campos
            .iter()
            .zip(&da_classe.sabidos)
            .all(|((_, v), sabido)| *sabido || matches!(v, Visto::Simples { .. }));
        if igual_para_todos {
            if let Some(p) = &da_classe.papeis {
                let no = folha || p.eh_no() && !self.eh_ficha(classe, p, campos.len());
                return no.then(|| p.clone());
            }
        }
        let forma = self.formas.get(&**classe).copied();
        let p = papeis(classe, campos, self.classes, forma, |v| self.caixa(v));
        let p = Rc::new(match self.fio(classe) {
            Some(c) => p.sem(c),
            None => p,
        });
        if igual_para_todos {
            da_classe.papeis = Some(p.clone());
        }
        (folha || p.eh_no() && !self.eh_ficha(classe, &p, campos.len())).then_some(p)
    }

    /// O campo que só serve à corrente de um balde, num objeto que também está
    /// noutra estrutura (só no modo de assistir).
    pub(super) fn fio(&self, classe: &str) -> Option<&'a str> {
        let classes: &'a super::reconhecer::Classes = self.classes;
        classes.indicios.fio(classe).filter(|_| self.cena)
    }

    /// Um objeto com dados próprios é um cartão, a não ser que o programa ande
    /// de um a outro pelas ligações dele: aí é um nó.
    fn eh_ficha(&self, classe: &str, p: &Papeis, campos: usize) -> bool {
        p.eh_ficha(campos)
            && self.fio(classe).is_none()
            && !(self.cena
                && p.outras
                    .iter()
                    .any(|c| self.classes.indicios.anda_por(classe, c)))
    }

    /// As ligações do nó, na ordem dos campos, só para nós que existem.
    fn ligas_de(&self, id: u64, p: &Papeis) -> Vec<Liga> {
        let Some(Caixa::Objeto { campos, .. }) = self.montao.get(&id).copied() else {
            return Vec::new();
        };
        let idade = |x: u64| {
            let i = self.idades.binary_search_by_key(&x, |(id, _)| *id);
            i.map_or(x, |i| self.idades[i].1)
        };
        let mut r = Vec::new();
        let mut por = |v: &Visto, campo: &Txt| {
            if let Visto::Ref(para) = v {
                let ha = !self.ninguem.contains_key(para);
                if ha && matches!(self.montao.get(para), Some(Caixa::Objeto { .. })) {
                    r.push(Liga {
                        de: id,
                        para: *para,
                        para_mais_novo: idade(*para) > idade(id),
                        campo: campo.to_string(),
                    });
                }
            }
        };
        for (nome, v) in campos {
            if !p.eh_ligacao(nome) {
                continue;
            }
            match self.caixa(v) {
                Some(Caixa::Vetor(xs) | Caixa::Conjunto(xs) | Caixa::Tupla(xs)) => {
                    xs.iter().for_each(|x| por(x, nome));
                }
                Some(Caixa::Dicionario(xs)) => xs.iter().for_each(|(_, x)| por(x, nome)),
                _ => por(v, nome),
            }
        }
        r
    }

    /// Os nós a que as ligações deste levam.
    pub(super) fn vizinhos_do_no(&self, id: u64, p: &Papeis) -> Vec<u64> {
        self.ligas_de(id, p).into_iter().map(|l| l.para).collect()
    }

    /// O uso do valor de um nó: os campos que não são ligações.
    pub(super) fn uso_do_no(&self, id: u64, p: &Papeis) -> Usado {
        let Some(u) = self.usos else {
            return Usado::Nao;
        };
        let mut uso = if u.objetos.passadas.contains(&id) {
            Usado::Passada
        } else {
            Usado::Nao
        };
        for (campo, escrita) in u.campos.get(&id).into_iter().flatten() {
            if !p.eh_ligacao(campo) {
                uso = uso.max(if *escrita {
                    Usado::Escrita
                } else {
                    Usado::Lida
                });
            }
        }
        uso
    }

    /// O uso de uma ligação do nó.
    fn uso_da_ligacao(&self, id: u64, campo: &str) -> Usado {
        self.usos
            .and_then(|u| u.campos.get(&id))
            .into_iter()
            .flatten()
            .filter(|(c, _)| **c == *campo)
            .map(|(_, escrita)| {
                if *escrita {
                    Usado::Escrita
                } else {
                    Usado::Lida
                }
            })
            .max()
            .unwrap_or_default()
    }

    fn no_do_passo(&self, id: u64, g: &Grupo<'_>) -> Elemento {
        let Some(no) = self.montao.get(&id).copied() else {
            return Elemento::novo("?");
        };
        let p = &g.papeis[&id];
        let campo_do_valor = match self.cena {
            // na trie, quem nomeia o nó é a letra que leva a ele, e não um
            // número que muda
            true if !g.chaves.is_empty() => self
                .campo_que_nomeia(no, p, g.lista)
                .filter(|c| !self.classes.indicios.muda(classe_de(no), c)),
            true => self.campo_que_nomeia(no, p, g.lista),
            false => p.valor.clone(),
        };
        let valor = campo_do_valor.as_deref().and_then(|n| self.campo(no, n));
        let mut el = self.elemento_no(id, no, valor);
        // a chave e, junto, o que o nó guarda
        let guarda = p.valor.as_ref().filter(|c| {
            g.lista && self.cena && Some(*c) != campo_do_valor.as_ref() && valor.is_some()
        });
        if let Some(v @ Visto::Simples { tipo, .. }) = guarda.and_then(|n| self.campo(no, n)) {
            if *tipo != "nulo" {
                el.texto = format!("{}: {}", el.texto, self.resumo(v));
            }
        } else if let (true, true, Some(c)) = (g.lista, self.cena, &campo_do_valor) {
            // o número que o programa compara para achar o lugar dele
            // em nós de classes diferentes, o número de cada um é de um campo
            // diferente: ele vai com o nome, na linha de baixo
            let classe = classe_de(no);
            let de_outra = |t: String| t != classe;
            let com_irmas = self.classes.tipo_da_ligacao(classe).is_some_and(de_outra);
            let mudam = match g.mistura || com_irmas {
                true => self.os_que_mudam(no, p, c),
                false => Vec::new(),
            };
            if !mudam.is_empty() {
                el.texto = format!("{}\n{}", el.texto, mudam.join(" "));
            } else if let Some(n) = self.campo_que_decide(no, c) {
                el.texto = format!("{n}: {}", el.texto);
            } else if let Some((m, _)) = self.outro_dado(no, p, c) {
                el.texto = self.par_do_no(no, c, m);
            } else if let Some(t) = valor.and_then(|v| self.o_que_ele_compara(no, v)) {
                el.texto = format!("{}\n{t}", el.texto);
            }
        }
        if self.cena && valor.is_none() {
            // a trie guarda a letra em quem aponta para o nó, não nele; sem
            // dado nenhum, o nó é a classe dele, ou o campo que leva a ele
            el.texto = match g.chaves.get(&id) {
                Some(t) => t.clone(),
                None if !g.chaves.is_empty() => String::new(),
                None if g.mistura || g.lista => nome_curto_da_classe(no),
                None => {
                    let chega = g.ligas.iter().find(|l| l.para == id);
                    let sozinho = || match g.papeis.len() {
                        1 => nome_curto_da_classe(no),
                        _ => String::new(),
                    };
                    chega.map_or_else(sozinho, |l| l.campo.clone())
                }
            };
        } else if valor.is_none() {
            if let Caixa::Objeto { classe, .. } = no {
                el.texto = self.nome_no_no(id, classe);
            }
        }
        if let (true, true, Some(t)) = (g.lista, self.cena, self.de_quem_e(no, p)) {
            el.texto = format!("{}\n{t}", el.texto);
        }
        // o bloco de uma lista que guarda vários valores: uma casa para cada
        if let (true, true, Some(Visto::Ref(v))) = (g.lista, self.cena, valor) {
            if let Some(Caixa::Vetor(xs)) = self.montao.get(v).copied() {
                if xs.len() <= CHAVES_NO_NO {
                    self.por_casas(&mut el, *v, xs);
                }
            }
        }
        if !g.lista {
            el.texto = sem_aspas(&el.texto);
            // a raiz de uma trie não tem letra: um círculo vazio diz melhor
            if el.texto == "\"\"" {
                el.texto.clear();
            }
            // a página da árvore B: uma casa para cada chave
            if let Some(Visto::Ref(v)) = valor {
                if let Some(Caixa::Vetor(xs)) = self.montao.get(v).copied() {
                    if xs.len() <= CHAVES_NO_NO {
                        self.por_casas(&mut el, *v, xs);
                    }
                }
            }
            if self.cena && self.classes.conhece(classe_de(no)) {
                let em_grafo = !p.filhos.is_empty() && g.chaves.is_empty();
                match g.apelidos.get(&id) {
                    Some(a) => {
                        el.texto = a.texto.clone();
                        let fora: Vec<&str> = a.campos.iter().map(|c| c.as_str()).collect();
                        self.etiquetar(&mut el, no, &fora, em_grafo);
                        if let Some(l) = &a.linha {
                            el.rotulo = Some(match el.rotulo.take() {
                                Some(r) => format!("{l}\n{r}"),
                                None => l.clone(),
                            });
                            el.anotado = true;
                        }
                    }
                    None => {
                        let fora: Vec<&str> = campo_do_valor.as_deref().into_iter().collect();
                        self.etiquetar(&mut el, no, &fora, em_grafo);
                    }
                }
                // `Ze` e `Lu` são os dois um nome: só a classe diz o que cada um faz
                if g.com_classe && valor.is_some() {
                    let classe = nome_curto_da_classe(no);
                    el.rotulo = Some(match el.rotulo.take() {
                        Some(r) => format!("{classe}\n{r}"),
                        None => classe,
                    });
                    el.anotado = true;
                }
            } else {
                self.anotar_rotulo(&mut el, no, p);
            }
        }
        el.uso = self.uso_do_no(id, p);
        el.nomes = g.nomes.get(&id).cloned().unwrap_or_default();
        el
    }

    /// `j.time = grande`: o nó aponta direto para quem guarda a lista dele, e
    /// o programa troca esse dono. O nome dele é o texto que ele tem ou o do
    /// primeiro nó que ele guarda.
    fn de_quem_e(&self, no: &Caixa, p: &Papeis) -> Option<String> {
        let Caixa::Objeto { classe, campos } = no else {
            return None;
        };
        let de_no = |t: Option<&TipoCampo>| matches!(t, Some(TipoCampo::Classe(c)) if self.classes.aparentadas(classe, c));
        campos.iter().find_map(|(campo, v)| {
            if p.eh_ligacao(campo) || !self.classes.indicios.muda(classe, campo) {
                return None;
            }
            let Some(Caixa::Objeto {
                classe: dono,
                campos: dele,
            }) = self.caixa(v)
            else {
                return None;
            };
            let guarda = |(c, _): &&(Txt, Visto)| de_no(self.classes.tipo(dono, c));
            let primeiro = dele.iter().find(guarda)?;
            let texto = |cs: &[(Txt, Visto)]| {
                let textos = cs
                    .iter()
                    .find(|(_, v)| matches!(v, Visto::Simples { tipo, .. } if *tipo == "texto"));
                textos.map(|(_, v)| sem_aspas(&self.resumo(v)))
            };
            let nome = texto(dele).or_else(|| match self.caixa(&primeiro.1)? {
                Caixa::Objeto { campos, .. } => texto(campos),
                _ => None,
            })?;
            Some(format!("{} {nome}", nome_curto(campo)))
        })
    }

    /// Uma casa para cada valor do vetor que o nó guarda.
    fn por_casas(&self, el: &mut Elemento, vetor: u64, xs: &'a [Visto]) {
        el.celulas = xs
            .iter()
            .enumerate()
            .map(|(i, x)| Elemento {
                indice: Some(i),
                ..self.item(i, x, true)
            })
            .collect();
        self.vestir_por_posicao(vetor, &mut el.celulas);
        if xs.is_empty() {
            el.livre = true;
            el.texto.clear();
        }
    }

    /// O campo que diz quem o nó é. Numa árvore em que se desce comparando o
    /// `cpf`, é o cpf, e não o nome; e um sinal de sim ou não nunca é.
    pub(super) fn campo_que_nomeia(&self, no: &Caixa, p: &Papeis, lista: bool) -> Option<String> {
        let Caixa::Objeto { classe, campos } = no else {
            return None;
        };
        if let Some(c) = self.campo_chave(classe) {
            return Some(c.to_string());
        }
        let atual = p.valor.as_deref();
        let logico = |c: &str| {
            campos.iter().any(|(n, v)| {
                **n == *c && matches!(v, Visto::Simples { tipo, .. } if *tipo == "lógico")
            })
        };
        let ordena = |c: &str| self.classes.indicios.ordena(classe, c);
        if !lista && p.esquerda.is_some() && !atual.is_some_and(ordena) {
            let achado = campos.iter().find(|(c, v)| {
                ordena(c)
                    && !self.classes.indicios.muda(classe, c)
                    && matches!(v, Visto::Simples { tipo, .. } if *tipo != "lógico")
            });
            if let Some((c, _)) = achado {
                return Some(c.to_string());
            }
        }
        // `chave` e `valor`: quem não muda é que diz qual nó é
        let muda = |c: &str| self.classes.indicios.muda(classe, c);
        let fixo = || {
            campos.iter().find(|(c, v)| {
                !muda(c)
                    && !p.eh_ligacao(c)
                    && matches!(v, Visto::Simples { tipo, .. } if !matches!(*tipo, "lógico" | "nulo"))
            })
        };
        let fica = p.valor.clone().filter(|c| !logico(c));
        if fica.as_ref().is_none_or(|c| muda(c)) {
            if let Some((c, _)) = fixo() {
                return Some(c.to_string());
            }
        }
        fica
    }

    /// O número que o programa compara para pôr os nós em ordem, quando não é
    /// o que já está escrito no nó.
    pub(super) fn campo_que_decide(&self, no: &Caixa, nome: &str) -> Option<String> {
        let Caixa::Objeto { classe, campos } = no else {
            return None;
        };
        let ordena = |c: &str| self.classes.indicios.ordena(classe, c);
        if ordena(nome) {
            return None;
        }
        campos.iter().find_map(|(c, v)| match v {
            Visto::Simples { texto, tipo }
                if ordena(c) && matches!(*tipo, "inteiro" | "real") && **c != *nome =>
            {
                Some(texto.clone())
            }
            _ => None,
        })
    }

    /// Os números do nó que o programa muda, cada um com o nome do campo.
    fn os_que_mudam(&self, no: &Caixa, p: &Papeis, nome: &str) -> Vec<String> {
        let Caixa::Objeto { classe, campos } = no else {
            return Vec::new();
        };
        let muda = |c: &str| *c != *nome && !p.eh_ligacao(c);
        campos
            .iter()
            .filter(|(c, _)| muda(c) && self.classes.indicios.muda(classe, c))
            .filter_map(|(c, v)| match v {
                Visto::Simples { texto, tipo } if matches!(*tipo, "inteiro" | "real") => {
                    Some(format!("{c} {texto}"))
                }
                _ => None,
            })
            .collect()
    }

    /// O que o nó guarda além de `nome`: o único outro número ou texto dele
    /// ou, com mais de um, o que muda enquanto o programa roda.
    pub(super) fn outro_dado(
        &self,
        no: &'a Caixa,
        p: &Papeis,
        nome: &str,
    ) -> Option<(&'a Txt, &'a Visto)> {
        let Caixa::Objeto { classe, campos } = no else {
            return None;
        };
        if !self.classes.conhece(classe) {
            return None;
        }
        let dados: Vec<&(Txt, Visto)> = campos
            .iter()
            .filter(|(c, v)| {
                **c != *nome
                    && !p.eh_ligacao(c)
                    && matches!(v, Visto::Simples { tipo, .. } if !matches!(*tipo, "nulo" | "lógico"))
            })
            .collect();
        match dados.as_slice() {
            [(c, v)] => Some((c, v)),
            _ => dados
                .iter()
                .find(|(c, _)| self.classes.indicios.muda(classe, c))
                .map(|(c, v)| (c, v)),
        }
    }

    /// Dois dados do mesmo nó, na mesma casa. Dois números vêm na ordem em que
    /// a classe os declara (`1: 5` para `col` e `val`); quando é o segundo que o
    /// programa compara para achar o lugar do nó, cada um vai com o nome.
    pub(super) fn par_do_no(&self, no: &'a Caixa, nome: &str, outro: &str) -> String {
        let Caixa::Objeto { classe, campos } = no else {
            return String::new();
        };
        let onde = |n: &str| campos.iter().position(|(c, _)| **c == *n);
        let numero = |n: &str| matches!(self.campo(no, n), Some(Visto::Simples { tipo, .. }) if matches!(*tipo, "inteiro" | "real"));
        let texto = |n: &str| {
            self.campo(no, n)
                .map_or_else(String::new, |v| self.resumo(v))
        };
        if !numero(nome) || !numero(outro) {
            return format!("{}: {}", texto(nome), texto(outro));
        }
        let (a, b) = match onde(outro) < onde(nome) {
            true => (outro, nome),
            false => (nome, outro),
        };
        let ordena = |c: &str| self.classes.indicios.ordena(classe, c);
        match ordena(b) && !ordena(a) {
            true => format!("{a} {} {b} {}", texto(a), texto(b)),
            false => format!("{}: {}", texto(a), texto(b)),
        }
    }

    /// `q.prox.v.urgencia >= v.urgencia`: o nó só leva o carro, e é um campo do
    /// carro que o programa compara para achar o lugar.
    fn o_que_ele_compara(&self, no: &Caixa, levado: &Visto) -> Option<String> {
        let Some(Caixa::Objeto { classe, campos }) = self.caixa(levado) else {
            return None;
        };
        let nome = self.nome_da_ficha(campos);
        campos.iter().find_map(|(c, v)| match v {
            Visto::Simples { texto, tipo }
                if self.classes.indicios.ordena(classe, c)
                    && matches!(*tipo, "inteiro" | "real")
                    && nome != Some(&**c)
                    && classe_de(no) != &**classe =>
            {
                Some(format!("{} {texto}", nome_curto(c)))
            }
            _ => None,
        })
    }

    /// O campo que dá nome a um objeto que não é nó: o primeiro texto dele ou,
    /// sem nenhum, o primeiro valor.
    fn nome_da_ficha(&self, campos: &'a [(Txt, Visto)]) -> Option<&'a str> {
        let do_tipo = |t: &str| {
            campos
                .iter()
                .find(|(_, v)| matches!(v, Visto::Simples { tipo, .. } if *tipo == t))
        };
        let primeiro = || {
            campos
                .iter()
                .find(|(_, v)| matches!(v, Visto::Simples { .. }))
        };
        do_tipo("texto").or_else(primeiro).map(|(c, _)| &**c)
    }

    /// Quando um campo só não diz qual nó é: o trecho que ele cobre (`0 a 7`,
    /// se os filhos dividem o do pai) ou, entre irmãos com o mesmo valor, os
    /// dois campos que os separam (`(4, 0)`).
    fn apelidos(
        &self,
        nos: &[u64],
        papeis: &HashMap<u64, Rc<Papeis>>,
        ligas: &[Liga],
        lados: Option<(&str, &str)>,
    ) -> HashMap<u64, Apelido> {
        let mut r = HashMap::new();
        let numeros = |id: u64| -> Vec<(&'a Txt, i64)> {
            let Some(Caixa::Objeto { classe, campos }) = self.montao.get(&id).copied() else {
                return Vec::new();
            };
            campos
                .iter()
                .filter(|(c, _)| !self.classes.indicios.muda(classe, c))
                .filter_map(|(c, v)| match v {
                    Visto::Simples { texto, tipo } if *tipo == "inteiro" => {
                        Some((c, texto.parse().ok()?))
                    }
                    _ => None,
                })
                .collect()
        };
        let valor = |id: u64, c: &str| {
            let v = self.campo(self.montao.get(&id).copied()?, c)?;
            matches!(v, Visto::Simples { .. }).then(|| sem_aspas(&self.resumo(v)))
        };
        if let Some((e, d)) = lados {
            let com_dois: Vec<(u64, u64, u64)> = nos
                .iter()
                .filter_map(|n| Some((*n, self.seguir(*n, e)?, self.seguir(*n, d)?)))
                .collect();
            let Some(&(primeiro, ..)) = com_dois.first() else {
                return r;
            };
            let ns = numeros(primeiro);
            let par = ns.iter().enumerate().find_map(|(i, (a, _))| {
                ns[i + 1..].iter().find_map(|(b, _)| {
                    let serve = com_dois.iter().all(|(n, x, y)| {
                        valor(*n, a) == valor(*x, a)
                            && valor(*n, b) == valor(*y, b)
                            && valor(*x, b) != valor(*y, b)
                    });
                    serve.then_some((*a, *b))
                })
            });
            let Some((a, b)) = par else { return r };
            for n in nos {
                let Some(Caixa::Objeto { campos, .. }) = self.montao.get(n).copied() else {
                    continue;
                };
                let (Some(x), Some(y)) = (valor(*n, a), valor(*n, b)) else {
                    continue;
                };
                let trecho = if x == y { x } else { format!("{x} a {y}") };
                let outro = campos.iter().find(|(c, v)| {
                    *c != *a
                        && *c != *b
                        && matches!(v, Visto::Simples { tipo, .. } if matches!(*tipo, "inteiro" | "real"))
                });
                let mut campos = vec![a.to_string(), b.to_string()];
                let (texto, linha) = match outro.and_then(|(c, _)| Some((c, valor(*n, c)?))) {
                    Some((c, t)) => {
                        campos.push(c.to_string());
                        (t, Some(trecho))
                    }
                    None => (trecho, None),
                };
                r.insert(
                    *n,
                    Apelido {
                        texto,
                        campos,
                        linha,
                    },
                );
            }
            return r;
        }
        // irmãos: os filhos do mesmo nó
        let mut filhos: HashMap<u64, Vec<u64>> = HashMap::new();
        for l in ligas {
            filhos.entry(l.de).or_default().push(l.para);
        }
        let nome = |id: u64| {
            let no = self.montao.get(&id).copied()?;
            self.campo_que_nomeia(no, papeis.get(&id)?, false)
        };
        let par = filhos.values().filter(|fs| fs.len() > 2).find_map(|fs| {
            let c = nome(fs[0])?;
            let textos: Vec<Option<String>> = fs.iter().map(|f| valor(*f, &c)).collect();
            let repete = textos
                .iter()
                .enumerate()
                .any(|(i, t)| textos[..i].contains(t));
            if !repete {
                return None;
            }
            let outro = numeros(fs[0]).into_iter().find(|(d, _)| {
                let juntos: HashSet<(Option<String>, Option<String>)> =
                    fs.iter().map(|f| (valor(*f, &c), valor(*f, d))).collect();
                **d != *c && juntos.len() == fs.len()
            })?;
            Some((c, outro.0.to_string()))
        });
        if let Some((c, d)) = par {
            for n in nos {
                if let (Some(x), Some(y)) = (valor(*n, &c), valor(*n, &d)) {
                    r.insert(
                        *n,
                        Apelido {
                            texto: format!("({x}, {y})"),
                            campos: vec![c.clone(), d.clone()],
                            linha: None,
                        },
                    );
                }
            }
        }
        r
    }

    /// O campo da classe que é também a chave do dicionário em que os objetos
    /// dela estão guardados.
    fn campo_chave(&self, classe: &str) -> Option<&'a str> {
        let achar = || {
            let mut m: HashMap<&'a str, Vec<&'a str>> = HashMap::new();
            for c in self.montao.values() {
                let Caixa::Dicionario(xs) = c else { continue };
                for (k, v) in xs.iter().take(64) {
                    let Some(Caixa::Objeto { classe, campos }) = self.caixa(v) else {
                        break;
                    };
                    let iguais: Vec<&str> = campos
                        .iter()
                        .filter(|(_, x)| x == k)
                        .map(|(n, _)| &**n)
                        .collect();
                    m.entry(classe)
                        .and_modify(|v| v.retain(|n| iguais.contains(n)))
                        .or_insert(iguais);
                }
            }
            m.into_iter()
                .filter_map(|(c, v)| Some((c, *v.first()?)))
                .collect()
        };
        self.campos_chave.get_or_init(achar).get(classe).copied()
    }

    /// Os campos simples que decidem o algoritmo, ao lado do nó: os que mudam
    /// enquanto o programa roda (`cor`, `nivel`, `altura`) e, quando são
    /// poucos, os outros. Uma cor pinta o nó; um sinal só aparece ligado.
    /// Num grafo, o sinal de visitado já é a cor do vértice.
    pub(super) fn etiquetar(&self, el: &mut Elemento, no: &Caixa, fora: &[&str], em_grafo: bool) {
        let Caixa::Objeto { classe, campos } = no else {
            return;
        };
        let muda = |c: &str| self.classes.indicios.muda(classe, c);
        let simples: Vec<(&Txt, &str, &str)> = campos
            .iter()
            .filter(|(c, _)| !fora.contains(&&**c))
            .filter_map(|(c, v)| match v {
                Visto::Simples { texto, tipo } if *tipo != "nulo" => {
                    Some((c, self.limite(v).unwrap_or(texto.as_str()), *tipo))
                }
                // a opção de uma enumeração é um valor, como um número
                Visto::Ref(i) => match self.montao.get(i).copied() {
                    Some(Caixa::Objeto { classe, .. })
                        if self.cena
                            && self.classes.e_o_vazio(classe)
                            && self.ninguem.contains_key(i) =>
                    {
                        None
                    }
                    Some(Caixa::Objeto { classe, campos }) if campos.is_empty() => {
                        let (_, opcao) = classe.rsplit_once('.')?;
                        Some((c, opcao, "opção"))
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let poucos = simples.iter().filter(|(.., t)| *t != "lógico").count() <= 3;
        let mut linhas: Vec<(bool, String)> = Vec::new();
        for (c, texto, tipo) in simples {
            let n = normal(c);
            if *tipo == *"lógico" {
                let sim = texto == "verdadeiro";
                if n.contains("vermelh") || n.contains("rubr") || n == "red" {
                    el.cor = Some(if sim { CorNo::Vermelho } else { CorNo::Preto });
                } else if n.contains("negr") || n.contains("pret") {
                    el.cor = Some(if sim { CorNo::Preto } else { CorNo::Vermelho });
                } else if sim && !(em_grafo && self.classes.indicios.so_liga(classe, c)) {
                    linhas.push((muda(c), nome_curto(c)));
                }
                continue;
            }
            let texto = sem_aspas(texto);
            // num grafo `Preto` é quem já acabou, e não a cor de uma rubro-negra
            if let Some(cor) = cor_escrita(&texto).filter(|_| !em_grafo) {
                el.cor = Some(cor);
                continue;
            }
            if (muda(c) || poucos) && !texto.is_empty() && texto != "\"\"" {
                let curto: String = match texto.chars().count() {
                    0..=10 => texto,
                    _ => texto.chars().take(9).chain(['…']).collect(),
                };
                linhas.push((muda(c), format!("{} {curto}", nome_curto(c))));
            }
        }
        // uma lista curta de dados dentro do nó (os pontos do quadro, a
        // posição do lugar)
        for (c, v) in campos {
            let Visto::Ref(i) = v else { continue };
            let Some(Caixa::Vetor(xs) | Caixa::Tupla(xs)) = self.montao.get(i).copied() else {
                continue;
            };
            let de_dados = |x: &Visto| match self.caixa(x) {
                None => true,
                Some(Caixa::Tupla(ys)) => ys.iter().all(|y| matches!(y, Visto::Simples { .. })),
                _ => false,
            };
            // as vagas dos filhos de uma folha não são dados dela
            let vagas = xs
                .iter()
                .all(|x| matches!(x, Visto::Simples { tipo, .. } if *tipo == "nulo"));
            if fora.contains(&&**c) || vagas || !xs.iter().all(de_dados) {
                continue;
            }
            let inteiro: Vec<String> = xs.iter().map(|x| self.resumo(x)).collect();
            let inteiro = inteiro.join(" ");
            let nome = nome_curto(c);
            let cabe = inteiro.chars().count() <= 18 && !inteiro.contains('…');
            // ao lado de outros campos, os números soltos não dizem de quem são
            let texto = match cabe {
                true if !linhas.is_empty() => format!("{nome} {inteiro}"),
                true => inteiro,
                false => format!("{} {}", nome_curto(c), xs.len()),
            };
            linhas.push((true, texto));
        }
        // não cabem todos: ficam os que mudam
        if linhas.len() > 3 {
            linhas.sort_by_key(|(m, _)| !m);
            linhas.truncate(3);
        }
        if !linhas.is_empty() {
            let linhas: Vec<String> = linhas.into_iter().map(|(_, l)| l).collect();
            el.rotulo = Some(linhas.join("\n"));
            el.anotado = true;
        }
    }

    /// O campo aponta para um só nó da mesma classe e muda enquanto o programa
    /// anda: de onde ele veio.
    fn eh_escolha(&self, no: u64, campo: &str) -> bool {
        let Some(Caixa::Objeto { classe, .. }) = self.montao.get(&no).copied() else {
            return false;
        };
        self.classes.indicios.muda(classe, campo)
            && !matches!(
                self.classes.tipo(classe, campo),
                Some(TipoCampo::Vetor(_) | TipoCampo::Dicionario(_))
            )
    }

    /// Num grafo de objetos, quem já foi visitado (o sinal que o programa
    /// liga) e a ligação por onde cada um foi alcançado (o campo que aponta
    /// para outro vértice).
    pub(super) fn pintura_dos_nos(&self, d: &super::Desenho) -> super::Pintura {
        let mut p = super::Pintura::default();
        let Corpo::Grafo {
            vertices, arestas, ..
        } = &d.corpo
        else {
            return p;
        };
        let ids: Vec<Option<u64>> = vertices.iter().map(|v| v.id).collect();
        let tem = |a: u64, b: u64| {
            arestas
                .iter()
                .any(|x| ids[x.de] == Some(a) && ids[x.para] == Some(b))
        };
        for id in ids.iter().flatten() {
            p.chaves.push(format!("o{id}"));
            let Some(Caixa::Objeto { classe, campos }) = self.montao.get(id).copied() else {
                continue;
            };
            for (c, v) in campos {
                match v {
                    Visto::Simples { texto, tipo }
                        if *tipo == "lógico" && self.classes.indicios.so_liga(classe, c) =>
                    {
                        let vistos = p.vistos.get_or_insert_with(Vec::new);
                        if texto == "verdadeiro" && !vistos.contains(&format!("o{id}")) {
                            vistos.push(format!("o{id}"));
                        }
                    }
                    Visto::Ref(de) if self.eh_escolha(*id, c) => {
                        let par = if tem(*de, *id) {
                            (*de, *id)
                        } else if tem(*id, *de) {
                            (*id, *de)
                        } else {
                            continue;
                        };
                        p.escolhidas
                            .get_or_insert_with(Vec::new)
                            .push(format!("o{}>o{}", par.0, par.1));
                    }
                    _ => {}
                }
            }
        }
        p
    }

    /// Por que chave cada nó é alcançado, num dicionário de filhos ou num
    /// vetor com um lugar por letra.
    fn chaves_dos_filhos(
        &self,
        nos: &[u64],
        papeis: &HashMap<u64, Rc<Papeis>>,
    ) -> HashMap<u64, String> {
        let mut r = HashMap::new();
        let vagas = self.filhos_em_vagas(nos, papeis);
        for n in nos {
            let Some(c @ Caixa::Objeto { .. }) = self.montao.get(n).copied() else {
                continue;
            };
            for f in &papeis[n].filhos {
                match self.campo(c, f).and_then(|v| self.caixa(v)) {
                    Some(Caixa::Dicionario(xs)) => {
                        for (k, v) in xs {
                            if let Visto::Ref(i) = v {
                                let t = sem_aspas(&self.resumo(k));
                                r.insert(*i, t.trim_matches('`').to_string());
                            }
                        }
                    }
                    Some(Caixa::Vetor(xs)) if xs.len() == 26 => {
                        for (k, v) in xs.iter().enumerate() {
                            if let Visto::Ref(i) = v {
                                r.insert(*i, char::from(b'a' + k as u8).to_string());
                            }
                        }
                    }
                    Some(Caixa::Vetor(xs)) if vagas => {
                        for (k, v) in xs.iter().enumerate() {
                            if let Visto::Ref(i) = v {
                                r.insert(*i, k.to_string());
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        r
    }

    /// Os filhos têm lugar marcado, `filhos[digito]`, com nulo em quem falta, e
    /// nenhum campo fixo diz qual nó é qual: quem diz é o número do lugar.
    fn filhos_em_vagas(&self, nos: &[u64], papeis: &HashMap<u64, Rc<Papeis>>) -> bool {
        let nulo = |x: &Visto| matches!(x, Visto::Simples { tipo, .. } if *tipo == "nulo");
        let mut casas = None;
        let mut falta = false;
        for n in nos {
            let (Some(no), [f]) = (self.montao.get(n).copied(), papeis[n].filhos.as_slice()) else {
                return false;
            };
            let Some(Caixa::Vetor(xs)) = self.campo(no, f).and_then(|v| self.caixa(v)) else {
                return false;
            };
            let classe = classe_de(no);
            let nomeia = self.campo_que_nomeia(no, &papeis[n], false);
            let fixo = nomeia.is_some_and(|c| !self.classes.indicios.muda(classe, &c));
            if fixo || papeis[n].ligacoes().next().is_some() {
                return false;
            }
            if xs.len() < 2 || casas.is_some_and(|k| k != xs.len()) {
                return false;
            }
            casas = Some(xs.len());
            falta |= xs.iter().any(nulo);
        }
        falta
    }

    /// O que vai ao lado do nó de uma árvore: o campo que a marca da classe
    /// diz, a altura ou o fator que ele guarda, ou o nome de um sinal ligado
    /// (`fim`, na última letra de uma palavra da trie).
    fn anotar_rotulo(&self, el: &mut Elemento, no: &Caixa, p: &Papeis) {
        let Caixa::Objeto { campos, .. } = no else {
            return;
        };
        let logico = |v: &Visto| match v {
            Visto::Simples { texto, tipo } if *tipo == "lógico" => Some(texto == "verdadeiro"),
            _ => None,
        };
        let do_campo = |c: &str| campos.iter().find(|(n, _)| **n == *c);
        let marcado = p.rotulo.as_deref().and_then(do_campo);
        let achado = marcado.or_else(|| {
            campos.iter().find(|(c, v)| {
                p.valor.as_deref() != Some(&**c)
                    && matches!(v, Visto::Simples { .. })
                    && ROTULOS.contains(&&*normal(c))
            })
        });
        match achado {
            Some((_, v)) if logico(v).is_none() => self.rotular(el, v),
            _ => {
                let vermelho = campos.iter().find_map(|(c, v)| {
                    let n = normal(c);
                    (n.contains("vermelh") || n.contains("red"))
                        .then(|| logico(v))
                        .flatten()
                });
                if let Some(v) = vermelho {
                    el.cor = Some(if v { CorNo::Vermelho } else { CorNo::Preto });
                    return;
                }
                el.rotulo = campos
                    .iter()
                    .find(|(c, v)| p.valor.as_deref() != Some(&**c) && logico(v) == Some(true))
                    .map(|(c, _)| c.to_string());
            }
        }
    }

    /// O nome do campo que aparece como número ao lado dos nós, para a
    /// legenda da forma dizer o que ele é.
    fn campo_do_rotulo(&self, id: u64, p: &Papeis) -> Option<String> {
        let Some(Caixa::Objeto { campos, .. }) = self.montao.get(&id).copied() else {
            return None;
        };
        let (c, v) = campos.iter().find(|(c, _)| {
            p.rotulo.as_deref() == Some(&**c)
                || p.valor.as_deref() != Some(&**c) && ROTULOS.contains(&&*normal(c))
        })?;
        matches!(v, Visto::Simples { tipo, .. } if *tipo == "inteiro" || *tipo == "real")
            .then(|| c.to_string())
    }

    /// Monta os desenhos das estruturas ligadas a partir de quem guarda o
    /// começo delas e das variáveis que apontam para nós soltos.
    pub(super) fn ligadas(&self, donas: Vec<Dona>, soltos: Vec<Solto>) -> Vec<Ligada> {
        // todos os nós alcançados e as ligações entre eles
        let mut papeis: HashMap<u64, Rc<Papeis>> = HashMap::new();
        let mut ligas: BTreeMap<u64, Vec<Liga>> = BTreeMap::new();
        let mut fila: Vec<u64> = donas
            .iter()
            .flat_map(|d| d.entradas.iter().filter_map(|(_, x)| *x))
            .chain(soltos.iter().map(|s| s.no))
            .collect();
        let mut grupos = Grupos::default();
        while let Some(id) = fila.pop() {
            if ligas.contains_key(&id) {
                continue;
            }
            let p = self.papeis_de(id).unwrap_or_default();
            let ls = self.ligas_de(id, &p);
            grupos.achar(id);
            for l in &ls {
                grupos.unir(id, l.para);
                fila.push(l.para);
            }
            papeis.insert(id, p);
            ligas.insert(id, ls);
        }
        for d in &donas {
            let nos: Vec<u64> = d.entradas.iter().filter_map(|(_, x)| *x).collect();
            for x in &nos {
                grupos.unir(nos[0], *x);
            }
        }
        let familia = |id: u64| match self.montao.get(&id) {
            Some(Caixa::Objeto { classe, .. }) => Some(&**classe),
            _ => None,
        };
        // filhos de uma classe só, ligados pelo tipo dela, são da mesma família
        let parentes = |a: &str, b: &str| {
            let de = |c: &str| self.classes.tipo_da_ligacao(c).filter(|_| self.cena);
            self.classes.aparentadas(a, b) || de(a).is_some_and(|t| de(b) == Some(t))
        };
        // de quem é cada grupo de nós
        let mut do_grupo: BTreeMap<u64, Vec<&Dona>> = BTreeMap::new();
        let mut vazias: Vec<&Dona> = Vec::new();
        for d in &donas {
            match d.entradas.iter().find_map(|(_, x)| *x) {
                Some(x) => do_grupo.entry(grupos.achar(x)).or_default().push(d),
                None => vazias.push(d),
            }
        }
        // Os nós que nenhuma estrutura alcança (um recém-criado, um que acabou
        // de sair, a parte ainda não invertida) vão para o desenho dela: a do
        // método que está rodando ou, fora de métodos, a única da família.
        // Sem estrutura nenhuma (`var cabeca: No?`), todos os nós da mesma
        // família ficam num desenho só.
        let desta = |d: &&&Dona| d.nomes.iter().any(|n| n == "isto");
        let raizes: BTreeSet<u64> = ligas.keys().map(|&n| grupos.achar(n)).collect();
        let mut sem_dona: Vec<u64> = Vec::new();
        let aqui_em = |r: u64, grupos: &mut Grupos| {
            soltos.iter().any(|s| !s.espera && grupos.achar(s.no) == r)
        };
        // As peças que só as chamadas em espera seguram: a estrutura nova que
        // elas montam. O nó que a de agora acabou de criar é mais uma delas, e
        // não um pedaço da velha.
        let em_obra: Vec<u64> = match self.cena {
            true => raizes
                .iter()
                .copied()
                .filter(|r| !do_grupo.contains_key(r) && !aqui_em(*r, &mut grupos))
                .collect(),
            false => Vec::new(),
        };
        for r in raizes {
            if do_grupo.contains_key(&r) {
                continue;
            }
            let Some(classe) = familia(r) else { continue };
            let aqui = aqui_em(r, &mut grupos)
                && !em_obra
                    .iter()
                    .any(|&o| familia(o).is_some_and(|c| parentes(classe, c)));
            let das_donas: Vec<u64> = do_grupo
                .iter()
                .filter(|(&g, _)| familia(g).is_some_and(|c| parentes(classe, c)))
                .map(|(&g, _)| g)
                .collect();
            let do_metodo = das_donas
                .iter()
                .find(|g| do_grupo[g].iter().any(|d| desta(&d)));
            let da_familia: Vec<&Dona> = vazias
                .iter()
                .copied()
                .filter(|d| {
                    !d.espera
                        && self
                            .classe_do_no(d.id)
                            .is_some_and(|c| parentes(classe, &c))
                })
                .collect();
            let vazia = da_familia
                .iter()
                .find(desta)
                .or(match da_familia.as_slice() {
                    [d] if das_donas.is_empty() => Some(d),
                    _ => None,
                });
            match (do_metodo, vazia, das_donas.as_slice()) {
                (Some(&g), ..) | (None, None, &[g]) if aqui => grupos.unir(g, r),
                (None, Some(d), _) if aqui => {
                    vazias.retain(|x| x.id != d.id);
                    do_grupo.insert(r, vec![d]);
                }
                _ => {
                    let outro = sem_dona
                        .iter()
                        .copied()
                        .find(|&o| familia(o).is_some_and(|c| parentes(classe, c)));
                    match outro {
                        Some(o) => grupos.unir(o, r),
                        None => sem_dona.push(r),
                    }
                }
            }
        }
        let mut nos_do_grupo: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for &n in ligas.keys() {
            nos_do_grupo.entry(grupos.achar(n)).or_default().push(n);
        }
        let do_grupo: HashMap<u64, Vec<&Dona>> = do_grupo
            .into_iter()
            .map(|(g, ds)| (grupos.achar(g), ds))
            .collect();

        let mut saida = Vec::new();
        for (g, nos) in nos_do_grupo {
            let ds = do_grupo.get(&g).cloned().unwrap_or_default();
            let mut l = self.grupo(&nos, &ligas, &papeis, &ds, &soltos);
            if ds.is_empty() {
                if self.cena {
                    // filhos de classes diferentes: vale o tipo das ligações
                    if let Some(t) = self.classes.tipo_da_ligacao(&l.desenho.titulo) {
                        l.desenho.titulo = t;
                    }
                }
                // sem um objeto que a guarde, o desenho é da família: o número
                // não pode ser o de um nó, que pode sair de um passo para o outro
                l.id = numero_da_familia(&l.desenho.titulo);
                l.desenho.id = Some(l.id);
            }
            saida.push(l);
        }
        for d in vazias {
            saida.push(self.vazia(d));
        }
        saida
    }

    /// A classe do nó que a dona guarda, pelo tipo declarado do campo.
    fn classe_do_no(&self, dona: u64) -> Option<String> {
        let Some(Caixa::Objeto { classe, campos }) = self.montao.get(&dona).copied() else {
            return None;
        };
        campos
            .iter()
            .find_map(|(n, _)| self.classes.no_do_campo(classe, n))
    }

    fn forma_explicita(&self, dona: u64) -> Option<&'a Visualizar> {
        match self.montao.get(&dona).copied() {
            Some(Caixa::Objeto { classe, .. }) => self.formas.get(&**classe).copied(),
            _ => None,
        }
    }

    /// Uma estrutura que ainda não tem nenhum nó.
    fn vazia(&self, d: &Dona) -> Ligada {
        let f = self.forma_explicita(d.id);
        let classe_no = self.classe_do_no(d.id);
        let (forma, porque) = match (f, &classe_no) {
            (Some(f), _) if !f.inferida => (forma_do_nome(f), String::new()),
            (_, Some(c)) => {
                let campos = self.classes.campos_vazios(c);
                let p = papeis(
                    c,
                    &campos,
                    self.classes,
                    self.formas.get(&**c).copied(),
                    |_| None,
                );
                let (f, porque) = match self.pelo_codigo(c, &[&p], &[], Some(d)) {
                    Some(f) => (f, String::new()),
                    None => forma_dos_nos(&[&p], &[]),
                };
                // a que ela tem com nós dentro
                match self.cena {
                    true => (self.forma_do_programa(c, 0, f), porque),
                    false => (f, porque),
                }
            }
            (Some(f), None) => (forma_do_nome(f), String::new()),
            _ => (FormaDosNos::Ligados, String::new()),
        };
        let campo = d
            .entradas
            .first()
            .map(|(c, _)| c.to_string())
            .unwrap_or_default();
        let corpo = match &forma {
            FormaDosNos::Lista { .. }
            | FormaDosNos::ListaDupla { .. }
            | FormaDosNos::Andares { .. } => Corpo::Lista {
                nos: Vec::new(),
                dupla: matches!(forma, FormaDosNos::ListaDupla { .. }),
                volta: None,
                inicio: campo,
                fim: None,
                passeio: Some(Passeio::default()),
            },
            FormaDosNos::Binaria { .. } | FormaDosNos::Arvore | FormaDosNos::Irmaos { .. } => {
                Corpo::Arvore(Arvore::default())
            }
            _ => Corpo::Grafo {
                vertices: Vec::new(),
                arestas: Vec::new(),
                dirigido: true,
            },
        };
        Ligada {
            id: d.id,
            nomes: d.nomes.clone(),
            espera: d.espera,
            desenho: self.pronto(Some(d), d.id, &forma, corpo, porque),
            cobre: vec![d.id],
        }
    }

    fn pronto(
        &self,
        dona: Option<&Dona>,
        id: u64,
        forma: &FormaDosNos,
        corpo: Corpo,
        porque: String,
    ) -> Desenho {
        let classe = |id: u64| match self.montao.get(&id) {
            Some(Caixa::Objeto { classe, .. }) => classe.to_string(),
            _ => String::new(),
        };
        Desenho {
            forma: forma.nome(),
            titulo: classe(dona.map_or(id, |d| d.id)),
            id: Some(id),
            inferida: !porque.is_empty(),
            corpo,
            legenda: self.legenda.clone(),
            porque,
            campos: dona.map(|d| self.campos_simples(d.id)).unwrap_or_default(),
            pintura: Default::default(),
        }
    }

    /// Os campos de um objeto que são um valor só (`tamanho`, `nome`).
    pub(super) fn campos_simples(&self, id: u64) -> Vec<(Txt, String)> {
        match self.montao.get(&id).copied() {
            Some(Caixa::Objeto { campos, .. }) => campos
                .iter()
                .filter_map(|(n, v)| match v {
                    Visto::Simples { texto, tipo } if *tipo != "nulo" => {
                        Some((n.clone(), texto.clone()))
                    }
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Um grupo de nós ligados, com ou sem um objeto que guarde o começo.
    fn grupo(
        &self,
        nos: &[u64],
        ligas: &BTreeMap<u64, Vec<Liga>>,
        papeis: &HashMap<u64, Rc<Papeis>>,
        donas: &[&Dona],
        soltos: &[Solto],
    ) -> Ligada {
        // a dona principal: a que a marca ou o nome diz que é a estrutura; as
        // outras (um cursor, um iterador) viram nomes em cima dos nós
        let dona = donas.iter().copied().min_by_key(|d| {
            let peso = match self.forma_explicita(d.id) {
                Some(f) if !f.inferida => 0,
                Some(_) => 1,
                None => 2,
            };
            (d.espera, peso, d.id)
        });
        let explicita = dona
            .and_then(|d| self.forma_explicita(d.id))
            .filter(|f| !f.inferida);
        let mut papeis: HashMap<u64, Rc<Papeis>> = nos
            .iter()
            .map(|n| (*n, papeis.get(n).cloned().unwrap_or_default()))
            .collect();
        if let Some(f) = explicita {
            // os nós de uma classe dividem os papéis: a marca muda uma vez só
            let mut mudados: HashMap<*const Papeis, Rc<Papeis>> = HashMap::new();
            for id in nos {
                let (Some(p), Some(no)) = (papeis.get_mut(id), self.montao.get(id).copied()) else {
                    continue;
                };
                let novo = mudados.entry(Rc::as_ptr(p)).or_insert_with(|| {
                    let mut q = (**p).clone();
                    self.papeis_da_marca(f, no, &mut q);
                    Rc::new(q)
                });
                *p = novo.clone();
            }
        }
        let mut nomes: HashMap<u64, Vec<Txt>> = HashMap::new();
        let mut nomear = |no: u64, nome: String| {
            let v = nomes.entry(no).or_default();
            if !v.iter().any(|x| **x == *nome) {
                v.push(Txt::from(nome));
            }
        };
        for d in dona.into_iter().chain(donas.iter().copied()) {
            let principal = dona.is_some_and(|x| x.id == d.id);
            for (campo, x) in &d.entradas {
                if let Some(x) = x.as_ref().filter(|_| !campo.is_empty()) {
                    if principal {
                        nomear(*x, campo.to_string());
                    } else if !d.espera {
                        nomear(*x, format!("{}.{campo}", d.nomes.first().map_or("", |n| n)));
                    }
                }
            }
        }
        let do_grupo: HashSet<u64> = nos.iter().copied().collect();
        let daqui: Vec<&Solto> = soltos.iter().filter(|s| do_grupo.contains(&s.no)).collect();
        for s in daqui.iter().filter(|s| !s.espera && !s.nome.is_empty()) {
            nomear(s.no, s.nome.clone());
        }
        // `isto` só interessa quando nada mais diz qual é o nó; no Assistir ele
        // é onde a recursão está agora
        for v in nomes.values_mut() {
            if v.len() > 1 && !self.cena {
                v.retain(|n| &**n != "isto");
            }
        }

        let todas: Vec<Liga> = nos
            .iter()
            .flat_map(|n| ligas.get(n).into_iter().flatten().cloned())
            .collect();
        let mut distintos: Vec<&Papeis> = Vec::new();
        for n in nos {
            let p = &papeis[n];
            if !distintos
                .iter()
                .any(|q| std::ptr::eq(*q, &**p) || **q == **p)
            {
                distintos.push(p);
            }
        }
        // a forma de uma estrutura grande se decide pelos primeiros nós
        let amostra = &todas[..todas.len().min(AMOSTRA)];
        let classe = self.montao.get(&nos[0]).map_or("", |c| classe_de(c));
        let (forma, mut porque) = match explicita {
            Some(f) => match forma_do_nome(f) {
                FormaDosNos::Ligados => forma_dos_nos(&distintos, amostra),
                f => (f.com_campos(&distintos), String::new()),
            },
            None => match self.pelo_codigo(classe, &distintos, amostra, dona) {
                Some(f) => (f, String::new()),
                None => forma_dos_nos(&distintos, amostra),
            },
        };
        let forma = match explicita.is_none() && self.cena {
            true => self.forma_do_programa(classe, nos.len(), forma),
            false => forma,
        };
        let entrada = |opcao: &str| {
            let f = dona.and_then(|d| self.forma_explicita(d.id));
            let campo = f.and_then(|f| f.campo(opcao));
            dona?
                .entradas
                .iter()
                .find(|(c, x)| x.is_some() && campo == Some(&**c))
                .and_then(|(_, x)| *x)
        };
        let entradas: Vec<u64> = dona
            .into_iter()
            .flat_map(|d| d.entradas.iter().filter_map(|(_, x)| *x))
            .collect();
        let chaves = match self.cena {
            true => self.chaves_dos_filhos(nos, &papeis),
            false => HashMap::new(),
        };
        let g = Grupo {
            apelidos: HashMap::new(),
            mistura: false,
            com_classe: false,
            chaves: &chaves,
            papeis: &papeis,
            nomes: &nomes,
            lista: matches!(
                forma,
                FormaDosNos::Lista { .. }
                    | FormaDosNos::ListaDupla { .. }
                    | FormaDosNos::Andares { .. }
                    | FormaDosNos::Correntes { .. }
            ),
            ligas: &todas,
            de_fora: comecos_de_fora(&daqui),
            guardados: if self.cena {
                let solto = |no| {
                    self.no_ar
                        .is_some_and(|x| x.soltos.iter().any(|(id, _)| *id == no))
                };
                let sem_nome = daqui.iter().filter(|s| s.nome.is_empty() && !solto(s.no));
                sem_nome.map(|s| s.no).collect()
            } else {
                Vec::new()
            },
            esperam: daqui.iter().filter(|s| s.espera).map(|s| s.no).collect(),
            duas_casas: self.cena
                && forma == FormaDosNos::Arvore
                && nos
                    .iter()
                    .all(|n| self.duas_casas(*n, &papeis[n]).is_some()),
        };
        let mistura = nos
            .iter()
            .any(|n| self.montao.get(n).map_or("", |c| classe_de(c)) != classe);
        let apelidos = match (&forma, self.cena && !mistura) {
            (FormaDosNos::Binaria { esquerda, direita }, true) => {
                self.apelidos(nos, &papeis, &todas, Some((esquerda, direita)))
            }
            (FormaDosNos::Arvore | FormaDosNos::Irmaos { .. }, true) if chaves.is_empty() => {
                self.apelidos(nos, &papeis, &todas, None)
            }
            _ => HashMap::new(),
        };
        // dois nós de classes diferentes com o mesmo campo no lugar do nome
        let mut do_nome: HashMap<String, &str> = HashMap::new();
        let com_classe = mistura
            && self.cena
            && nos.iter().any(|n| {
                let Some(no) = self.montao.get(n).copied() else {
                    return false;
                };
                let campo = self.campo_que_nomeia(no, &papeis[n], g.lista);
                let c = classe_de(no);
                campo.is_some_and(|f| *do_nome.entry(f).or_insert(c) != c)
            });
        let g = Grupo {
            apelidos,
            mistura,
            com_classe,
            ..g
        };
        let corpo = match &forma {
            FormaDosNos::Andares { proximos } => self
                .lista_de_saltos(nos, &g, proximos)
                .unwrap_or_else(|| self.nos_ligados(nos, &g, false)),
            FormaDosNos::Correntes { proximo, abaixo } => self
                .correntes(nos, &g, proximo, abaixo)
                .unwrap_or_else(|| self.nos_ligados(nos, &g, true)),
            FormaDosNos::Lista { proximo } => {
                self.lista_do_passo(nos, &g, proximo, None, entrada("inicio"), &entradas)
            }
            FormaDosNos::ListaDupla { proximo, anterior } => self.lista_do_passo(
                nos,
                &g,
                proximo,
                Some(anterior),
                entrada("inicio"),
                &entradas,
            ),
            FormaDosNos::Binaria { esquerda, direita } => self.arvore_do_passo(
                nos,
                &g,
                Some((esquerda, direita)),
                entrada("raiz"),
                &entradas,
            ),
            FormaDosNos::Arvore => self.arvore_do_passo(nos, &g, None, entrada("raiz"), &entradas),
            FormaDosNos::Irmaos { irmao, .. } => {
                let mut corpo = self.arvore_do_passo(nos, &g, None, entrada("raiz"), &entradas);
                if let Corpo::Arvore(a) = &mut corpo {
                    a.irmao = Some(irmao.clone());
                }
                corpo
            }
            FormaDosNos::Grafo => self.nos_ligados(nos, &g, false),
            FormaDosNos::Ligados => self.nos_ligados(nos, &g, true),
        };
        if matches!(
            forma,
            FormaDosNos::Binaria { .. } | FormaDosNos::Arvore | FormaDosNos::Irmaos { .. }
        ) {
            if let Some(c) = self.campo_do_rotulo(nos[0], &papeis[&nos[0]]) {
                let sep = if porque.is_empty() { "" } else { ", " };
                porque.push_str(&format!("{sep}`{c}` ao lado do nó"));
            }
        }
        let id = dona.map_or(nos[0], |d| d.id);
        let mut cobre = nos.to_vec();
        cobre.extend(dona.map(|d| d.id));
        // as coleções de filhos e de vizinhos já aparecem como ligações
        for n in nos {
            if let Some(Caixa::Objeto { campos, .. }) = self.montao.get(n).copied() {
                for (c, v) in campos {
                    if papeis[n].filhos.iter().any(|f| **f == **c) {
                        if let Visto::Ref(i) = v {
                            cobre.push(*i);
                        }
                    }
                }
            }
        }
        let espera = match dona {
            Some(d) => d.espera && daqui.iter().all(|s| s.espera),
            None => daqui.iter().all(|s| s.espera),
        };
        let nomes_do_item = match dona {
            Some(d) => d.nomes.clone(),
            None => Vec::new(),
        };
        let mut desenho = self.pronto(dona, id, &forma, corpo, porque);
        desenho.inferida = explicita.is_none();
        if self.cena {
            desenho.pintura = self.pintura_dos_nos(&desenho);
        }
        Ligada {
            id,
            nomes: nomes_do_item,
            espera,
            desenho,
            cobre,
        }
    }

    /// Uma estrutura tem a mesma forma do começo ao fim: a árvore que fica com
    /// um nó em dois lugares no meio de uma troca continua árvore. Vale a forma
    /// que ela tem na maior parte da execução, com mais peso quando está maior.
    fn forma_do_programa(&self, classe: &str, nos: usize, daqui: FormaDosNos) -> FormaDosNos {
        let chave = self.classes.tipo_da_ligacao(classe);
        let chave = chave.unwrap_or_else(|| classe.to_string());
        if let Some(votos) = self.classes.votos.borrow_mut().as_mut() {
            if nos > 1 {
                let v = votos.entry(chave).or_default();
                match v.iter_mut().find(|(f, _)| *f == daqui) {
                    Some((_, n)) => *n += nos * nos,
                    None => v.push((daqui.clone(), nos * nos)),
                }
            }
            return daqui;
        }
        let formas = self.classes.formas.borrow();
        formas.get(&chave).cloned().unwrap_or(daqui)
    }

    /// Duas ligações de nome qualquer, quando os dados deste passo ainda não
    /// dizem o que são: ida e volta, se o código as escreve em par; senão, os
    /// dois lados de uma árvore. A forma não muda enquanto ela cresce.
    fn pelo_codigo(
        &self,
        classe: &str,
        papeis: &[&Papeis],
        ligas: &[Liga],
        dona: Option<&Dona>,
    ) -> Option<FormaDosNos> {
        let ([p], true) = (papeis, self.cena) else {
            return None;
        };
        let ind = &self.classes.indicios;
        if let Some((filho, irmao)) = ind.irmaos(classe) {
            if p.eh_ligacao(filho) && p.eh_ligacao(irmao) {
                return Some(FormaDosNos::Irmaos {
                    filho: filho.clone(),
                    irmao: irmao.clone(),
                });
            }
        }
        if let ([f], true) = (p.filhos.as_slice(), p.outras.is_empty()) {
            if ind.em_andares(classe, f) {
                return Some(FormaDosNos::Andares {
                    proximos: f.clone(),
                });
            }
        }
        if let Some(f) = self.por_dois_campos(classe, p, ligas) {
            return Some(f);
        }
        if let Some(f) = self.lados_que_voltam(classe, p, ligas) {
            return Some(f);
        }
        if let Some(f) = self.sobe_e_desce(classe, p, ligas) {
            return Some(f);
        }
        // só um dos dois tem um nome conhecido (`seg` e `ant`)
        let sem_lados = p.filhos.is_empty()
            && [&p.esquerda, &p.direita, &p.pai]
                .iter()
                .all(|x| x.is_none());
        let par = |a: &String, b: &String| {
            (sem_lados && ind.em_par(classe, a) && ind.em_par(classe, b)).then(|| {
                FormaDosNos::ListaDupla {
                    proximo: a.clone(),
                    anterior: b.clone(),
                }
            })
        };
        match (&p.proximo, &p.anterior, p.outras.as_slice()) {
            (Some(a), None, [b]) | (None, Some(b), [a]) => return par(a, b),
            _ => {}
        }
        let nomeadas = [&p.proximo, &p.anterior, &p.esquerda, &p.direita, &p.pai];
        let ([a, b], true, true) = (
            p.outras.as_slice(),
            p.filhos.is_empty(),
            nomeadas.iter().all(|x| x.is_none()),
        ) else {
            return None;
        };
        if ind.em_par(classe, a) && ind.em_par(classe, b) {
            // o começo é o primeiro campo que a dona declara, e a lista anda
            // por onde o programa a segue a partir dele
            let pela_ponta = dona
                .and_then(|d| Some((d, self.montao.get(&d.id)?)))
                .and_then(|(d, c)| {
                    let campos = d.entradas.iter();
                    campos
                        .filter_map(|(f, _)| ind.ponta(classe_de(c), f))
                        .next()
                });
            let (a, b) = match pela_ponta {
                Some(liga) if liga == b => (b, a),
                Some(_) => (a, b),
                // sem uma ponta que diga, do nó mais antigo para o mais novo
                None => para_frente(a, b, ligas),
            };
            return Some(FormaDosNos::ListaDupla {
                proximo: a.clone(),
                anterior: b.clone(),
            });
        }
        let mut chegam: HashSet<u64> = HashSet::new();
        let uma_so = ligas
            .iter()
            .all(|l| l.de != l.para && chegam.insert(l.para));
        (uma_so && (ind.anda_por(classe, a) || ind.anda_por(classe, b))).then(|| {
            FormaDosNos::Binaria {
                esquerda: a.clone(),
                direita: b.clone(),
            }
        })
    }

    /// `esq` e `dir` são os lados de uma árvore, a não ser que um seja a volta
    /// do outro: `x.dir.esq` é `x`. Aí é uma fila, com a esquerda à esquerda.
    fn lados_que_voltam(&self, classe: &str, p: &Papeis, ligas: &[Liga]) -> Option<FormaDosNos> {
        let todas: Vec<&String> = p.ligacoes().collect();
        let com_lado = p.esquerda.is_some() || p.direita.is_some();
        let ([a, b], true, true, true) = (
            todas.as_slice(),
            p.filhos.is_empty(),
            p.pai.is_none(),
            com_lado,
        ) else {
            return None;
        };
        let ind = &self.classes.indicios;
        let par = ind.em_par(classe, a) && ind.em_par(classe, b);
        let fila = par && !abre_em_dois(a, b, ligas) && !vai_sem_volta(a, b, ligas);
        if !(fila || so_voltam(a, b, ligas)) {
            return None;
        }
        let tras = |c: &String| p.esquerda.as_ref() == Some(c) || p.anterior.as_ref() == Some(c);
        let frente = |c: &String| p.direita.as_ref() == Some(c) || p.proximo.as_ref() == Some(c);
        let vira = tras(a) || frente(b);
        let (a, b) = if vira { (b, a) } else { (a, b) };
        Some(FormaDosNos::ListaDupla {
            proximo: a.to_string(),
            anterior: b.to_string(),
        })
    }

    /// `acima` tem nome de quem leva ao pai, mas quem só desce para um é uma
    /// fila: os dois campos são a ida e a volta dela.
    fn sobe_e_desce(&self, classe: &str, p: &Papeis, ligas: &[Liga]) -> Option<FormaDosNos> {
        let volta = p.pai.as_ref()?;
        let mut outras = p.ligacoes().filter(|c| *c != volta);
        let (Some(desce), None, true) = (outras.next(), outras.next(), p.filhos.is_empty()) else {
            return None;
        };
        let ind = &self.classes.indicios;
        let par = ind.em_par(classe, volta) && ind.em_par(classe, desce);
        (par || so_voltam(desce, volta, ligas)).then(|| FormaDosNos::ListaDupla {
            proximo: desce.clone(),
            anterior: volta.clone(),
        })
    }

    /// O que duas ligações são pelo que os dados mostram, e não pelo nome delas:
    /// fileiras que descem de uma para a outra, ou os lados de uma árvore.
    fn por_dois_campos(&self, classe: &str, p: &Papeis, ligas: &[Liga]) -> Option<FormaDosNos> {
        if !p.filhos.is_empty() || p.pai.is_some() || p.esquerda.is_some() && p.direita.is_some() {
            return None;
        }
        let primeira = ligas.first()?.de;
        let Some(Caixa::Objeto { campos, .. }) = self.montao.get(&primeira).copied() else {
            return None;
        };
        let campos: Vec<&str> = campos.iter().map(|(n, _)| &**n).collect();
        let campos: Vec<&str> = campos.into_iter().filter(|n| p.eh_ligacao(n)).collect();
        let [a, b] = campos[..] else {
            return None;
        };
        if muda_de_corrente(a, b, ligas) {
            let quantas = |c: &str| ligas.iter().filter(|l| l.campo == c).count();
            let deita = match &p.proximo {
                Some(x) => x == b,
                None => quantas(b) > quantas(a),
            };
            let (a, b) = if deita { (b, a) } else { (a, b) };
            return Some(FormaDosNos::Correntes {
                proximo: a.to_string(),
                abaixo: b.to_string(),
            });
        }
        let ind = &self.classes.indicios;
        let em_par = ind.em_par(classe, a) || ind.em_par(classe, b);
        (p.proximo.is_some() && p.anterior.is_some() && !em_par && abre_em_dois(a, b, ligas)).then(
            || FormaDosNos::Binaria {
                esquerda: a.to_string(),
                direita: b.to_string(),
            },
        )
    }

    /// Os papéis que o `@visualizar` da estrutura (ou do nó) dá aos campos.
    fn papeis_da_marca(&self, f: &Visualizar, no: &'a Caixa, p: &mut Papeis) {
        let campo = |o: &str| {
            let n = self.nome_no(f, no, o)?;
            let Caixa::Objeto { campos, .. } = no else {
                return None;
            };
            self.campo(no, &n)?;
            let alvo = gandr_diagnosticos::sem_acentos(&n);
            campos
                .iter()
                .find(|(c, _)| **c == *n || gandr_diagnosticos::sem_acentos(c) == alvo)
                .map(|(c, _)| c.to_string())
        };
        for (o, lugar) in [
            ("proximo", &mut p.proximo),
            ("anterior", &mut p.anterior),
            ("esquerda", &mut p.esquerda),
            ("direita", &mut p.direita),
            ("valor", &mut p.valor),
            ("rotulo", &mut p.rotulo),
        ] {
            if let Some(c) = campo(o) {
                p.outras.retain(|x| *x != c);
                *lugar = Some(c);
            }
        }
    }

    // ----- lista ---------------------------------------------------------------------

    fn seguir(&self, id: u64, campo: &str) -> Option<u64> {
        match self.campo(self.montao.get(&id).copied()?, campo)? {
            Visto::Ref(x) if self.ninguem.contains_key(x) => None,
            Visto::Ref(x) if matches!(self.montao.get(x), Some(Caixa::Objeto { .. })) => Some(*x),
            _ => None,
        }
    }

    #[allow(clippy::too_many_lines)]
    fn lista_do_passo(
        &self,
        nos: &[u64],
        g: &Grupo<'_>,
        proximo: &str,
        anterior: Option<&str>,
        inicio: Option<u64>,
        entradas: &[u64],
    ) -> Corpo {
        // a sequência de um nó até o nulo, um nó repetido ou um já posto
        let andar = |de: u64, postos: &HashSet<u64>| -> Vec<u64> {
            let mut v = Vec::new();
            let mut vistos = HashSet::new();
            let mut x = Some(de);
            while let Some(id) = x {
                if postos.contains(&id) || !vistos.insert(id) {
                    break;
                }
                v.push(id);
                x = self.seguir(id, proximo);
            }
            v
        };
        let livre = HashSet::new();
        let maior = |xs: &mut dyn Iterator<Item = u64>| {
            xs.take(24)
                .map(|x| (andar(x, &livre).len(), std::cmp::Reverse(x)))
                .max()
                .map(|(_, x)| x.0)
        };
        let chegam: HashSet<u64> = g
            .ligas
            .iter()
            .filter(|l| l.campo == proximo && l.de != l.para)
            .map(|l| l.para)
            .collect();
        let mut livres: Vec<u64> = nos
            .iter()
            .copied()
            .filter(|n| !chegam.contains(n))
            .collect();
        // `cabeca[0]` e `cabeca[1]`: as listas ficam na ordem das casas
        let casa = |n: &u64| {
            let nomes = g.nomes.get(n).into_iter().flatten();
            nomes.filter(|t| t.ends_with(']')).min().cloned()
        };
        livres.sort_by_cached_key(casa);
        // o começo: o campo da estrutura; sem ela, a variável que guarda a
        // lista fora desta função; na falta dela, o nó em que ninguém chega
        // que leva à sequência mais comprida
        let cabeca = inicio
            .or_else(|| maior(&mut entradas.iter().copied()))
            .or_else(|| g.de_fora.first().copied())
            .or_else(|| maior(&mut livres.iter().copied()))
            .unwrap_or(nos[0]);
        // numa roda sem dona não há começo: fica na frente quem nasceu
        // primeiro, e é o ponteiro que anda, não a roda
        let roda = andar(cabeca, &livre);
        let fecha = roda.last().and_then(|u| self.seguir(*u, proximo)) == Some(cabeca);
        let cabeca = match self.cena && fecha && inicio.is_none() && entradas.is_empty() {
            true => roda.iter().copied().min().unwrap_or(cabeca),
            false => cabeca,
        };
        let sequencia = andar(cabeca, &livre);
        let ultimo = *sequencia.last().expect("tem a cabeça");
        let lugar: HashMap<u64, usize> =
            sequencia.iter().enumerate().map(|(i, n)| (*n, i)).collect();
        let volta = self
            .seguir(ultimo, proximo)
            .and_then(|x| lugar.get(&x).copied());

        // as outras sequências, com o nó em que cada uma termina
        let mut postos: HashSet<u64> = sequencia.iter().copied().collect();
        let mut outras: Vec<(Vec<u64>, Option<u64>)> = Vec::new();
        for n in livres.iter().chain(nos).copied() {
            if postos.contains(&n) {
                continue;
            }
            let v = andar(n, &postos);
            postos.extend(&v);
            let alvo = v.last().and_then(|u| self.seguir(*u, proximo));
            outras.push((v, alvo));
            if postos.len() == nos.len() {
                break;
            }
        }

        // A fila de cima. Quem aponta para a cabeça (o nó que vai entrar no
        // começo, o que acabou de sair de lá) já fica na frente dela. Com a
        // cabeça sozinha e o resto da lista solto, é a inversão: a parte
        // pronta aponta para a esquerda e o resto continua à direita.
        let sozinha = sequencia.len() == 1 && volta.is_none();
        // numa lista dupla, quem saiu continua apontando para ela, e na frente
        // pareceria ligado: a roda não tem frente, e fora dela quem entrou agora
        // ainda não tem ninguém antes
        let saiu = |v: &[u64]| {
            self.cena
                && anterior.is_some_and(|a| {
                    volta.is_some()
                        || v.iter()
                            .any(|n| self.seguir(*n, a).is_some_and(|x| lugar.contains_key(&x)))
                })
        };
        let prefixo = outras
            .iter()
            .position(|(v, alvo)| *alvo == Some(cabeca) && !saiu(v));
        let resto = outras
            .iter()
            .position(|(v, alvo)| alvo.is_none() && (prefixo.is_some() || v.len() > 1));
        // dois pedaços soltos também existem enquanto as listas são montadas
        let vira = !self.cena || {
            let classe = self.montao.get(&cabeca).map_or("", |c| classe_de(c));
            self.classes.indicios.vira(classe, proximo)
        };
        let invertendo = anterior.is_none() && sozinha && resto.is_some() && vira;
        let mut fila: Vec<(u64, bool, bool)> = Vec::new();
        let mut usadas: Vec<usize> = Vec::new();
        if invertendo {
            fila.push((cabeca, true, false));
            if let Some(p) = prefixo {
                fila.extend(outras[p].0.iter().rev().map(|n| (*n, true, true)));
                usadas.push(p);
            }
            if let Some(r) = resto {
                fila.extend(outras[r].0.iter().map(|n| (*n, false, true)));
                usadas.push(r);
            }
        } else {
            if let Some(p) = prefixo {
                fila.extend(outras[p].0.iter().map(|n| (*n, false, true)));
                usadas.push(p);
            }
            fila.extend(sequencia.iter().map(|n| (*n, false, false)));
        }

        // o que cabe: numa lista comprida, o começo, o fim e a volta dos nós
        // que o passo usou ou que têm nome
        let mut m = MontagemDaLista::default();
        let mut andares = vec![fila];
        for (i, (v, _)) in outras.iter().enumerate() {
            if !usadas.contains(&i) {
                andares.push(v.iter().map(|n| (*n, false, true)).collect());
            }
        }
        for (andar, fila) in andares.iter().enumerate().take(12) {
            let em_uso: Vec<usize> = fila
                .iter()
                .enumerate()
                .filter(|(_, (n, ..))| {
                    g.nomes.contains_key(n) || self.usos.is_some_and(|u| u.campos.contains_key(n))
                })
                .map(|(i, _)| i)
                .collect();
            let maximo = if andar == 0 { MAXIMO_LISTA } else { 12 };
            for (de, ate, mostra) in trechos_da_fila(fila.len(), &em_uso, maximo) {
                if mostra {
                    for &(id, virado, fora) in &fila[de..ate] {
                        m.lugar.insert(id, m.nos.len());
                        m.ids.push(Some(id));
                        m.nos.push(NoDeLista {
                            el: self.no_do_passo(id, g),
                            andar,
                            virado,
                            fora,
                        });
                    }
                } else {
                    for (id, ..) in &fila[de..ate] {
                        m.lugar.insert(*id, m.nos.len());
                    }
                    m.ids.push(None);
                    m.nos.push(NoDeLista {
                        el: Elemento::fora(ate - de),
                        andar,
                        virado: fila[de].1,
                        fora: fila[de].2,
                    });
                }
            }
        }
        for i in 0..m.nos.len() {
            let Some(id) = m.ids[i] else {
                // depois do que ficou de fora vem o próximo do mesmo andar
                if m.nos.get(i + 1).is_some_and(|n| n.andar == m.nos[i].andar) {
                    m.setas.push(Seta {
                        de: i,
                        para: Some(i + 1),
                        ..Default::default()
                    });
                }
                continue;
            };
            for (campo, para_tras) in [(Some(proximo), false), (anterior, true)] {
                let Some(campo) = campo else { continue };
                let para = self
                    .seguir(id, campo)
                    .and_then(|x| m.lugar.get(&x).copied());
                m.setas.push(Seta {
                    de: i,
                    para,
                    anterior: para_tras,
                    uso: self.uso_da_ligacao(id, campo),
                });
            }
        }

        // a mesma lista na ordem de seguir, para o desenho em texto
        let da_sequencia: Vec<&NoDeLista> =
            m.nos.iter().filter(|n| n.andar == 0 && !n.fora).collect();
        Corpo::Lista {
            volta: volta.and_then(|v| {
                let id = Some(sequencia[v]);
                da_sequencia.iter().position(|n| n.el.id == id)
            }),
            nos: da_sequencia.into_iter().map(|n| n.el.clone()).collect(),
            dupla: anterior.is_some(),
            inicio: g
                .nomes
                .get(&cabeca)
                .and_then(|v| v.first())
                .map(|n| n.to_string())
                .unwrap_or_default(),
            fim: None,
            passeio: Some(Passeio {
                lado_a_lado: self.cena,
                nos: m.nos,
                setas: m.setas,
                ..Default::default()
            }),
        }
    }

    /// A lista de saltos: os nós numa fila só, na ordem das ligações, cada um
    /// com um andar por casa do vetor de próximos. Um nó que ainda está sendo
    /// costurado já fica entre quem ele aponta e quem aponta para ele.
    fn lista_de_saltos(&self, nos: &[u64], g: &Grupo<'_>, proximos: &str) -> Option<Corpo> {
        let daqui: HashSet<u64> = nos.iter().copied().collect();
        let mut saem: HashMap<u64, Vec<(Option<u64>, Usado)>> = HashMap::new();
        let mut chegam: HashMap<u64, Vec<u64>> = HashMap::new();
        for &n in nos {
            let v @ Visto::Ref(vetor) = self.campo(self.montao.get(&n).copied()?, proximos)? else {
                return None;
            };
            let Some(Caixa::Vetor(xs)) = self.caixa(v) else {
                return None;
            };
            for (k, x) in xs.iter().enumerate() {
                let para = match x {
                    Visto::Ref(x) if daqui.contains(x) => Some(*x),
                    _ => None,
                };
                if let Some(p) = para {
                    chegam.entry(p).or_default().push(n);
                }
                saem.entry(n)
                    .or_default()
                    .push((para, self.uso_da_casa(*vetor, k)));
            }
        }
        let alto = |n: &u64| saem.get(n).map_or(0, |v| v.len());
        let liga = |n: &u64| {
            saem.get(n)
                .is_some_and(|v| v.iter().any(|(p, _)| p.is_some()))
        };
        // o começo é o nó mais alto em que ninguém chega
        let cabeca = nos
            .iter()
            .copied()
            .filter(|n| !chegam.contains_key(n))
            .max_by_key(|n| (alto(n), std::cmp::Reverse(*n)))?;
        let mut ordem: Vec<u64> = Vec::new();
        let mut postos: HashSet<u64> = HashSet::new();
        let mut pilha: Vec<(u64, bool)> = Vec::new();
        let embaixo = std::iter::successors(Some(cabeca), |n| saem.get(n)?.first()?.0);
        let fila: Vec<u64> = embaixo
            .take(nos.len())
            .chain(
                nos.iter()
                    .copied()
                    .filter(|n| liga(n) || chegam.contains_key(n)),
            )
            .collect();
        for n in fila {
            pilha.push((n, false));
            while let Some((n, pronto)) = pilha.pop() {
                if pronto {
                    ordem.push(n);
                } else if postos.insert(n) {
                    // antes dele, quem aponta para ele
                    pilha.push((n, true));
                    pilha.extend(chegam.get(&n).into_iter().flatten().map(|x| (*x, false)));
                }
            }
        }
        let na_fila = ordem.len();
        // uma ligação para trás não é de uma lista de saltos
        let em_ordem = |ordem: &[u64]| {
            let lugar: HashMap<u64, usize> =
                ordem.iter().enumerate().map(|(i, n)| (*n, i)).collect();
            ordem.iter().all(|n| {
                let ligas = saem.get(n).into_iter().flatten();
                ligas
                    .into_iter()
                    .all(|(p, _)| p.is_none_or(|p| lugar.get(&p) > lugar.get(n)))
            })
        };
        // o que ainda não entrou na fila de baixo já fica na coluna que terá:
        // com os valores em ordem, eles dizem qual é
        let embaixo: Vec<u64> = std::iter::successors(Some(cabeca), |n| saem.get(n)?.first()?.0)
            .take(nos.len())
            .collect();
        if embaixo.len() < na_fila {
            if let Some(o) = self.pelos_valores(&embaixo, &ordem, g) {
                if em_ordem(&o) {
                    ordem = o;
                }
            }
        }
        ordem.extend(nos.iter().copied().filter(|n| !postos.contains(n)));
        if ordem.len() > MAXIMO_LISTA || !em_ordem(&ordem) {
            return None;
        }
        let lugar: HashMap<u64, usize> = ordem.iter().enumerate().map(|(i, n)| (*n, i)).collect();
        let nos: Vec<NoDeLista> = ordem
            .iter()
            .enumerate()
            .map(|(i, n)| NoDeLista {
                el: self.no_do_passo(*n, g),
                andar: usize::from(i >= na_fila),
                virado: false,
                fora: i >= na_fila,
            })
            .collect();
        let torres = ordem
            .iter()
            .enumerate()
            .map(|(de, n)| {
                let ligas = saem.get(n).into_iter().flatten();
                ligas
                    .map(|(p, uso)| Seta {
                        de,
                        para: p.map(|p| lugar[&p]),
                        anterior: false,
                        uso: *uso,
                    })
                    .collect()
            })
            .collect();
        Some(Corpo::Lista {
            nos: nos
                .iter()
                .filter(|n| !n.fora)
                .map(|n| n.el.clone())
                .collect(),
            dupla: false,
            volta: None,
            inicio: String::new(),
            fim: None,
            passeio: Some(Passeio {
                lado_a_lado: self.cena,
                nos,
                setas: Vec::new(),
                torres,
                colunas: Vec::new(),
            }),
        })
    }

    /// Os nós de `ordem` com os que não estão em `embaixo` no lugar que o valor
    /// deles diz, quando a fila de baixo está em ordem crescente depois do
    /// começo (que pode ser uma sentinela).
    fn pelos_valores(&self, embaixo: &[u64], ordem: &[u64], g: &Grupo<'_>) -> Option<Vec<u64>> {
        let valor = |n: u64| {
            let t = self.no_do_passo(n, g).texto;
            (t.replace(',', ".").parse::<f64>().ok(), t)
        };
        let antes = |a: &(Option<f64>, String), b: &(Option<f64>, String)| match (a.0, b.0) {
            (Some(x), Some(y)) => x < y,
            _ => a.1 < b.1,
        };
        let mut fila: Vec<(u64, (Option<f64>, String))> =
            embaixo.iter().map(|n| (*n, valor(*n))).collect();
        if fila.len() < 2 || !fila[1..].windows(2).all(|p| !antes(&p[1].1, &p[0].1)) {
            return None;
        }
        for &n in ordem.iter().filter(|n| !embaixo.contains(n)) {
            let v = valor(n);
            let depois = fila[1..].iter().position(|(_, x)| antes(&v, x));
            fila.insert(depois.map_or(fila.len(), |k| k + 1), (n, v));
        }
        Some(fila.into_iter().map(|(n, _)| n).collect())
    }

    /// As fileiras de nós que uma segunda ligação une na vertical. O nó sem
    /// ligação nenhuma espera embaixo, depois da última coluna.
    fn correntes(&self, nos: &[u64], g: &Grupo<'_>, anda: &str, desce: &str) -> Option<Corpo> {
        if nos.len() > MAXIMO_LISTA {
            return None;
        }
        let mut lugar = em_correntes(anda, desce, g.ligas)?;
        let fileiras = lugar.values().map(|p| p.0 + 1).max().unwrap_or(0);
        let depois = lugar.values().map(|p| p.1 + 1).max().unwrap_or(0);
        let soltos: Vec<u64> = nos
            .iter()
            .copied()
            .filter(|n| !lugar.contains_key(n))
            .collect();
        for (coluna, n) in (depois..).zip(&soltos) {
            lugar.insert(*n, (fileiras, coluna));
        }
        // duas sequências do mesmo andar que se encontrariam: a segunda desce
        let mut ordem: Vec<u64> = nos.to_vec();
        ordem.sort_by_key(|n| (lugar[n], *n));
        let mut vistos: HashSet<(usize, usize)> = HashSet::new();
        if !ordem.iter().all(|n| vistos.insert(lugar[n])) {
            return None;
        }
        let indice: HashMap<u64, usize> = ordem.iter().enumerate().map(|(i, n)| (*n, i)).collect();
        let lista: Vec<NoDeLista> = ordem
            .iter()
            .map(|n| NoDeLista {
                el: self.no_do_passo(*n, g),
                andar: lugar[n].0,
                virado: false,
                fora: soltos.contains(n),
            })
            .collect();
        let setas = g
            .ligas
            .iter()
            .filter(|l| l.campo == anda || l.campo == desce)
            .map(|l| Seta {
                de: indice[&l.de],
                para: Some(indice[&l.para]),
                anterior: l.campo == desce,
                uso: self.uso_da_ligacao(l.de, &l.campo),
            })
            .collect();
        Some(Corpo::Lista {
            nos: lista.iter().map(|n| n.el.clone()).collect(),
            dupla: false,
            volta: None,
            inicio: String::new(),
            fim: None,
            passeio: Some(Passeio {
                lado_a_lado: true,
                nos: lista,
                setas,
                torres: Vec::new(),
                colunas: ordem.iter().map(|n| lugar[n].1).collect(),
            }),
        })
    }

    // ----- árvore --------------------------------------------------------------------

    /// O vetor de duas casas em que o nó guarda os filhos, e quem está em cada
    /// uma: a 0 é o lado esquerdo e a 1, o direito.
    fn duas_casas(&self, id: u64, p: &Papeis) -> Option<(u64, [Option<u64>; 2])> {
        let ([campo], None) = (
            p.filhos.as_slice(),
            p.ligacoes().find(|c| p.pai.as_ref() != Some(c)),
        ) else {
            return None;
        };
        let v = self.campo(self.montao.get(&id).copied()?, campo)?;
        let (Visto::Ref(vetor), Some(Caixa::Vetor(xs))) = (v, self.caixa(v)) else {
            return None;
        };
        let no = |x: &Visto| match x {
            Visto::Ref(x) if self.ninguem.contains_key(x) => Some(None),
            Visto::Ref(x) => Some(Some(*x)),
            Visto::Simples { tipo, .. } if *tipo == "nulo" => Some(None),
            Visto::Simples { .. } => None,
        };
        match xs.as_slice() {
            [e, d] => Some((*vetor, [no(e)?, no(d)?])),
            _ => None,
        }
    }

    /// Os filhos do nó, na ordem do desenho: numa binária, o da esquerda e o
    /// da direita, mesmo nulos.
    fn filhos_de(&self, id: u64, g: &Grupo<'_>, lados: Option<(&String, &String)>) -> Vec<Filho> {
        if let (true, Some(casas)) = (g.duas_casas, self.duas_casas(id, &g.papeis[&id])) {
            let uso = |i: usize| {
                let m = self.usos.and_then(|u| u.casas.get(&casas.0));
                match m {
                    Some(m) if m.escritas.contains(&i) => Usado::Escrita,
                    Some(m) if m.lidas.contains(&i) => Usado::Lida,
                    _ => Usado::Nao,
                }
            };
            let dois = casas.1.into_iter().enumerate();
            return dois.map(|(i, no)| Filho { no, uso: uso(i) }).collect();
        }
        if let Some((e, d)) = lados {
            return [e, d]
                .into_iter()
                .map(|c| Filho {
                    no: self.seguir(id, c),
                    uso: self.uso_da_ligacao(id, c),
                })
                .collect();
        }
        let Some(Caixa::Objeto { campos, classe }) = self.montao.get(&id).copied() else {
            return Vec::new();
        };
        let p = &g.papeis[&id];
        if let Some((filho, irmao)) = self.classes.indicios.irmaos(classe).filter(|_| self.cena) {
            // os irmãos em fila são todos filhos dele, cada um com o uso da
            // ligação que leva até ele
            let mut r: Vec<Filho> = Vec::new();
            let mut vistos = HashSet::from([id]);
            let mut agora = (id, filho);
            while let Some(x) = self.seguir(agora.0, agora.1) {
                if !vistos.insert(x) {
                    break;
                }
                r.push(Filho {
                    no: Some(x),
                    uso: self.uso_da_ligacao(agora.0, agora.1),
                });
                agora = (x, irmao);
            }
            return r;
        }
        let no = |v: &Visto| match v {
            Visto::Ref(x) if self.ninguem.contains_key(x) => None,
            Visto::Ref(x) if matches!(self.montao.get(x), Some(Caixa::Objeto { .. })) => Some(*x),
            _ => None,
        };
        let mut r: Vec<Filho> = Vec::new();
        let mut por = |v: &Visto, uso: Usado| {
            if let Some(x) = no(v) {
                r.push(Filho { no: Some(x), uso });
            }
        };
        let uso_em = |lida: bool, escrita: bool| match (escrita, lida) {
            (true, _) => Usado::Escrita,
            (_, true) => Usado::Lida,
            _ => Usado::Nao,
        };
        for (nome, v) in campos {
            if !p.eh_ligacao(nome) || p.pai.as_deref() == Some(&**nome) {
                continue;
            }
            // numa coleção, só a casa que o passo usou acende
            match (v, self.caixa(v)) {
                (
                    Visto::Ref(c),
                    Some(Caixa::Vetor(xs) | Caixa::Conjunto(xs) | Caixa::Tupla(xs)),
                ) => {
                    let m = self.usos.and_then(|u| u.casas.get(c));
                    for (i, x) in xs.iter().enumerate() {
                        let tem = |v: &Vec<usize>| v.contains(&i);
                        por(
                            x,
                            m.map_or(Usado::Nao, |m| uso_em(tem(&m.lidas), tem(&m.escritas))),
                        );
                    }
                }
                (Visto::Ref(c), Some(Caixa::Dicionario(xs))) => {
                    let m = self.usos.and_then(|u| u.chaves.get(c));
                    for (k, x) in xs {
                        let tem = |v: &Vec<Visto>| v.contains(k);
                        por(
                            x,
                            m.map_or(Usado::Nao, |m| uso_em(tem(&m.lidas), tem(&m.escritas))),
                        );
                    }
                }
                _ => por(v, self.uso_da_ligacao(id, nome)),
            }
        }
        r
    }

    fn arvore_do_passo(
        &self,
        nos: &[u64],
        g: &Grupo<'_>,
        lados: Option<(&String, &String)>,
        raiz: Option<u64>,
        entradas: &[u64],
    ) -> Corpo {
        let mut filhos: HashMap<u64, Vec<Filho>> = nos
            .iter()
            .map(|n| (*n, self.filhos_de(*n, g, lados)))
            .collect();
        let mut pai: HashMap<u64, u64> = HashMap::new();
        for n in nos {
            for f in filhos[n].iter().filter_map(|f| f.no) {
                pai.entry(f).or_insert(*n);
            }
        }
        // o nó que uma chamada aberta monta para um campo já fica no lugar dele
        for (de, campo, para) in self.no_ar.map_or(&[][..], |x| &x.prometidos) {
            let acima = std::iter::successors(Some(*de), |x| pai.get(x).copied());
            if pai.contains_key(para)
                || !filhos.contains_key(para)
                || acima.take(nos.len() + 1).any(|x| x == *para)
            {
                continue;
            }
            let Some(fs) = filhos.get_mut(de) else {
                continue;
            };
            let f = Filho {
                no: Some(*para),
                uso: Usado::Espera,
            };
            match lados {
                Some((e, _)) => {
                    let lugar = &mut fs[usize::from(**e != **campo)];
                    if lugar.no.is_some() {
                        continue;
                    }
                    *lugar = f;
                }
                None => fs.push(f),
            }
            pai.insert(*para, *de);
        }
        // no meio de uma rotação, a raiz guardada já desceu: o desenho começa
        // no nó mais alto, e o nome mostra onde a raiz ainda aponta
        let subir = |de: u64| -> u64 {
            let mut vistos = HashSet::from([de]);
            let mut x = de;
            while let Some(&p) = pai.get(&x) {
                if !vistos.insert(p) {
                    return de;
                }
                x = p;
            }
            x
        };
        // uma floresta guardada num vetor fica na ordem das casas dele
        let em_casas = g
            .guardados
            .iter()
            .copied()
            .filter(|n| filhos.contains_key(n));
        let em_casas: Vec<u64> = em_casas.map(subir).collect();
        let varias = em_casas.iter().any(|r| *r != em_casas[0]);
        let comecos: Vec<u64> = em_casas
            .into_iter()
            .filter(|_| varias)
            .chain(raiz)
            .chain(entradas.iter().copied())
            .chain(g.de_fora.iter().copied())
            .map(subir)
            .chain(nos.iter().copied().filter(|n| !pai.contains_key(n)))
            .chain(nos.iter().copied())
            .collect();
        let recorte = (nos.len() > MAXIMO_ARVORE)
            .then(|| self.recorte_da_arvore(nos, g, &filhos, &pai, &comecos));

        let mut a = Arvore {
            binaria: lados.is_some() || g.duas_casas,
            do_passo: true,
            ..Default::default()
        };
        let mut vistos: HashSet<u64> = HashSet::new();
        let mut voltas: Vec<(usize, u64, Usado)> = Vec::new();
        for r in comecos {
            if vistos.contains(&r) || recorte.as_ref().is_some_and(|c| !c.mostra.contains(&r)) {
                continue;
            }
            // pilha explícita: uma árvore torta tem um nível por nó
            vistos.insert(r);
            a.nos.push(No {
                el: self.no_do_passo(r, g),
                ..Default::default()
            });
            a.raizes.push(a.nos.len() - 1);
            let mut fila = std::collections::VecDeque::from([(r, a.nos.len() - 1)]);
            while let Some((id, i)) = fila.pop_front() {
                let mut lugares = Vec::new();
                let mut fora = 0;
                for f in &filhos[&id] {
                    let Some(no) = f.no else {
                        lugares.push(None);
                        continue;
                    };
                    let mut uso = f.uso;
                    if uso != Usado::Espera
                        && g.esperam.contains(&id)
                        && (g.esperam.contains(&no) || g.nomes.contains_key(&no))
                    {
                        // a chamada deste nó espera a do filho: é o caminho
                        // que a recursão fez para chegar até aqui
                        uso = uso.max(Usado::Passada);
                    }
                    if vistos.contains(&no) && self.cena {
                        // um nó é desenhado uma vez só: quem também aponta para
                        // ele ganha uma seta até lá
                        voltas.push((i, no, uso));
                        lugares.push(None);
                        continue;
                    }
                    if vistos.contains(&no) {
                        // já está no desenho: fica o lugar tracejado, com o
                        // valor dele, sem repetir o nó
                        let el = self.no_do_passo(no, g);
                        a.nos.push(No {
                            el: Elemento {
                                texto: el.texto,
                                livre: true,
                                ..Default::default()
                            },
                            uso_ligacao: uso,
                            filhos: Vec::new(),
                        });
                        lugares.push(Some(a.nos.len() - 1));
                        continue;
                    }
                    let Some(c) = &recorte else {
                        lugares.push(Some(self.por_no(
                            no,
                            g,
                            &mut a,
                            &mut vistos,
                            uso,
                            &mut fila,
                        )));
                        continue;
                    };
                    if c.mostra.contains(&no) {
                        lugares.push(Some(self.por_no(
                            no,
                            g,
                            &mut a,
                            &mut vistos,
                            uso,
                            &mut fila,
                        )));
                        continue;
                    }
                    let quantos = c.tamanho.get(&no).copied().unwrap_or(1);
                    let abaixo = c.atalho.get(&no).copied().filter(|x| !vistos.contains(x));
                    if abaixo.is_none() && lados.is_none() {
                        fora += quantos;
                        continue;
                    }
                    // um trecho do caminho que não cabe: quantos são, e o
                    // caminho continua no nó em uso mais abaixo
                    let salta = abaixo.map_or(0, |x| c.tamanho.get(&x).copied().unwrap_or(0));
                    a.nos.push(No {
                        el: Elemento::fora(quantos.saturating_sub(salta).max(1)),
                        ..Default::default()
                    });
                    let k = a.nos.len() - 1;
                    lugares.push(Some(k));
                    if let Some(x) = abaixo {
                        let f = self.por_no(x, g, &mut a, &mut vistos, Usado::Nao, &mut fila);
                        a.nos[k].filhos = if lados.is_some() {
                            vec![Some(f), None]
                        } else {
                            vec![Some(f)]
                        };
                    }
                }
                if fora > 0 {
                    a.nos.push(No {
                        el: Elemento::fora(fora),
                        ..Default::default()
                    });
                    lugares.push(Some(a.nos.len() - 1));
                }
                a.nos[i].filhos = lugares;
            }
        }
        // quem ainda não é filho de ninguém já pode apontar para um irmão
        if self.cena {
            for &r in &a.raizes {
                let Some(id) = a.nos[r].el.id else { continue };
                let classe = self.montao.get(&id).map_or("", |c| classe_de(c));
                let Some((_, irmao)) = self.classes.indicios.irmaos(classe) else {
                    continue;
                };
                if let Some(x) = self.seguir(id, irmao) {
                    voltas.push((r, x, self.uso_da_ligacao(id, irmao)));
                }
            }
        }
        for (de, no, uso) in voltas {
            let Some(para) = a.nos.iter().position(|n| n.el.id == Some(no)) else {
                continue;
            };
            // a volta para o próprio pai já está dita pela ligação que desce;
            // numa árvore de dois lados ela ocupa o lugar de um filho
            if lados.is_some() || !a.nos[para].filhos.contains(&Some(de)) {
                a.voltas.push((de, para, uso));
            }
        }
        Corpo::Arvore(a)
    }

    fn por_no(
        &self,
        id: u64,
        g: &Grupo<'_>,
        a: &mut Arvore,
        vistos: &mut HashSet<u64>,
        uso_ligacao: Usado,
        fila: &mut std::collections::VecDeque<(u64, usize)>,
    ) -> usize {
        vistos.insert(id);
        a.nos.push(No {
            el: self.no_do_passo(id, g),
            uso_ligacao,
            filhos: Vec::new(),
        });
        fila.push_back((id, a.nos.len() - 1));
        a.nos.len() - 1
    }

    /// Numa árvore grande: o alto dela e o caminho até cada nó em uso, com o
    /// irmão e os filhos.
    fn recorte_da_arvore(
        &self,
        nos: &[u64],
        g: &Grupo<'_>,
        filhos: &HashMap<u64, Vec<Filho>>,
        pai: &HashMap<u64, u64>,
        comecos: &[u64],
    ) -> Recorte {
        let mut r = Recorte::default();
        let de = |n: u64| filhos[&n].iter().filter_map(|f| f.no);
        // o alto: três níveis, até trinta nós
        let mut nivel: Vec<u64> = comecos.first().copied().into_iter().collect();
        for _ in 0..3 {
            let mut seguinte = Vec::new();
            for n in nivel {
                if r.mostra.len() < 30 && r.mostra.insert(n) {
                    seguinte.extend(de(n).take(12));
                }
            }
            nivel = seguinte;
        }
        let mut em_uso: Vec<u64> = nos
            .iter()
            .copied()
            .filter(|n| {
                g.nomes.contains_key(n) || self.usos.is_some_and(|u| u.campos.contains_key(n))
            })
            .collect();
        if em_uso.len() > 8 {
            em_uso.drain(4..em_uso.len() - 4);
        }
        for n in em_uso {
            r.mostra.extend(de(n).take(12));
            let mut caminho = vec![n];
            let mut vistos = HashSet::from([n]);
            while let Some(&p) = pai.get(&caminho[caminho.len() - 1]) {
                if !vistos.insert(p) {
                    break;
                }
                caminho.push(p);
            }
            let perto = 10.min(caminho.len());
            for (i, x) in caminho.iter().enumerate() {
                if i < perto {
                    r.mostra.insert(*x);
                    if i < 2 {
                        if let Some(p) = pai.get(x) {
                            r.mostra.extend(de(*p).take(12));
                        }
                    }
                } else if !r.mostra.contains(x) {
                    r.atalho.insert(*x, caminho[perto - 1]);
                }
            }
        }
        // quantos nós há de cada um para baixo, de baixo para cima
        let mut ordem: Vec<u64> = Vec::new();
        let mut vistos: HashSet<u64> = HashSet::new();
        for c in comecos {
            let mut pilha = vec![*c];
            while let Some(n) = pilha.pop() {
                if vistos.insert(n) {
                    ordem.push(n);
                    pilha.extend(de(n));
                }
            }
        }
        for n in ordem.iter().rev() {
            let t = 1 + de(*n)
                .filter(|f| pai.get(f) == Some(n))
                .map(|f| r.tamanho.get(&f).copied().unwrap_or(0))
                .sum::<usize>();
            r.tamanho.insert(*n, t);
        }
        // um nó só não vale um aviso: ele mesmo ocupa o lugar
        let sozinhos: Vec<u64> = r
            .mostra
            .iter()
            .flat_map(|n| {
                let fora: Vec<u64> = de(*n).filter(|f| !r.mostra.contains(f)).collect();
                let cabem = fora.len() <= 2;
                fora.into_iter()
                    .filter(|f| cabem && r.tamanho.get(f) == Some(&1))
                    .collect::<Vec<_>>()
            })
            .collect();
        r.mostra.extend(sozinhos);
        r
    }

    // ----- nós ligados e grafos ------------------------------------------------------

    /// Os objetos como vértices e as ligações como arestas; com `com_nomes`,
    /// cada aresta leva o nome do campo.
    fn nos_ligados(&self, nos: &[u64], g: &Grupo<'_>, com_nomes: bool) -> Corpo {
        let indice: HashMap<u64, usize> = nos.iter().enumerate().map(|(i, n)| (*n, i)).collect();
        let mut vertices: Vec<Elemento> = nos.iter().map(|n| self.no_do_passo(*n, g)).collect();
        vertices.iter_mut().for_each(super::redes::tirar_repetidos);
        // a casa lida da lista de vizinhos é a ligação que a linha olhou
        let mut olhadas: HashMap<(u64, u64), Usado> = HashMap::new();
        for &n in nos {
            for lista in &g.papeis[&n].filhos {
                let Some(v @ Visto::Ref(id)) =
                    self.montao.get(&n).and_then(|c| self.campo(c, lista))
                else {
                    continue;
                };
                if let Some(Caixa::Vetor(xs)) = self.caixa(v) {
                    for (k, x) in xs.iter().enumerate() {
                        let mut uso = self.uso_da_casa(*id, k);
                        if self.laco_em(*id, x) {
                            uso = uso.max(Usado::Lida);
                        }
                        if let Visto::Ref(x) = x {
                            olhadas.insert((n, *x), uso);
                        }
                        if uso == Usado::Lida {
                            let e = &mut vertices[indice[&n]];
                            e.uso = e.uso.max(uso);
                        }
                    }
                }
            }
        }
        let mut arestas: Vec<Aresta> = Vec::new();
        // `veioDe` num grafo de vizinhos não é mais uma ligação: é a escolhida
        let ligas: Vec<&Liga> = g
            .ligas
            .iter()
            .filter(|l| com_nomes || !self.cena || !self.eh_escolha(l.de, &l.campo))
            .collect();
        let pares: HashSet<(u64, u64)> = ligas.iter().map(|l| (l.de, l.para)).collect();
        let dirigido = com_nomes || !ligas.iter().all(|l| pares.contains(&(l.para, l.de)));
        for l in ligas {
            let (Some(&de), Some(&para)) = (indice.get(&l.de), indice.get(&l.para)) else {
                continue;
            };
            let uso = match olhadas.get(&(l.de, l.para)) {
                Some(uso) => *uso,
                None => self.uso_da_ligacao(l.de, &l.campo),
            };
            if let Some(a) = arestas
                .iter_mut()
                .find(|a| !dirigido && a.de == para && a.para == de)
            {
                a.dupla = true;
                a.uso = a.uso.max(uso);
                continue;
            }
            // duas ligações entre os mesmos nós dividem a linha
            if let Some(a) = arestas.iter_mut().find(|a| a.de == de && a.para == para) {
                if let Some(p) = a.peso.as_mut().filter(|p| **p != l.campo) {
                    p.push_str(", ");
                    p.push_str(&l.campo);
                }
                a.uso = a.uso.max(uso);
                continue;
            }
            arestas.push(Aresta {
                de,
                para,
                peso: com_nomes.then(|| l.campo.clone()),
                pontas: Default::default(),
                marcas: Vec::new(),
                dupla: false,
                uso,
            });
        }
        let (vertices, arestas) = super::redes::recortar(vertices, arestas);
        Corpo::Grafo {
            vertices,
            arestas,
            dirigido,
        }
    }

    /// Um `para cada` que percorre a coleção `lista` está no item `x`?
    fn laco_em(&self, lista: u64, x: &Visto) -> bool {
        self.usos.into_iter().flat_map(|u| &u.voltas).any(|v| {
            v.sobre == Some(lista) && v.chave.is_none() && v.nomes.iter().any(|(_, _, y)| y == x)
        })
    }

    /// O rótulo ao lado do nó, ou a cor dele quando o rótulo é uma cor.
    pub(super) fn rotular(&self, el: &mut Elemento, v: &Visto) {
        let t = sem_aspas(&self.resumo(v));
        let limpo = gandr_diagnosticos::sem_acentos(t.trim_matches('"')).to_lowercase();
        el.cor = match limpo.as_str() {
            "vermelho" | "vermelha" | "rubro" => Some(CorNo::Vermelho),
            "preto" | "preta" | "negro" => Some(CorNo::Preto),
            _ => None,
        };
        el.rotulo = Some(t);
    }
}

/// A classe do nó, sem o nome da enumeração de que ela é uma variante.
fn nome_curto_da_classe(no: &Caixa) -> String {
    let c = classe_de(no);
    c.rsplit('.').next().unwrap_or(c).to_string()
}

fn classe_de(c: &Caixa) -> &str {
    match c {
        Caixa::Objeto { classe, .. } => classe,
        _ => "",
    }
}

/// `fimDePalavra` ao lado de cada nó não cabe: a primeira palavra diz.
fn nome_curto(c: &str) -> String {
    if c.chars().count() <= 10 {
        return c.to_string();
    }
    let fim = c
        .char_indices()
        .skip(3)
        .find(|(_, l)| l.is_uppercase() || *l == '_')
        .map_or(c.len(), |(i, _)| i);
    c[..fim].to_string()
}

fn cor_escrita(t: &str) -> Option<CorNo> {
    match gandr_diagnosticos::sem_acentos(t).to_lowercase().as_str() {
        "vermelho" | "vermelha" | "rubro" | "rubra" => Some(CorNo::Vermelho),
        "preto" | "preta" | "negro" | "negra" => Some(CorNo::Preto),
        _ => None,
    }
}

/// Um filho de um nó de árvore, com o que o passo fez com a ligação.
struct Filho {
    no: Option<u64>,
    uso: Usado,
}

/// A parte de uma árvore grande que vai para o desenho.
#[derive(Default)]
struct Recorte {
    mostra: HashSet<u64>,
    /// De um nó que ficou de fora para o que aparece mais abaixo, no caminho
    /// até um nó em uso.
    atalho: HashMap<u64, u64>,
    tamanho: HashMap<u64, usize>,
}

#[derive(Default)]
struct MontagemDaLista {
    nos: Vec<NoDeLista>,
    /// O objeto de cada nó (nenhum: nós que ficaram de fora).
    ids: Vec<Option<u64>>,
    /// Onde cada objeto está em `nos`, ou o aviso que fala dele.
    lugar: HashMap<u64, usize>,
    setas: Vec<Seta>,
}

/// Os trechos `(de, até, aparece)` de uma fila de `n` nós.
fn trechos_da_fila(n: usize, em_uso: &[usize], maximo: usize) -> Vec<(usize, usize, bool)> {
    if n <= maximo {
        return vec![(0, n, true)];
    }
    let mut mostra = vec![(0, 3), (n - 2, n)];
    let pontas = em_uso.iter().take(3).chain(em_uso.iter().rev().take(3));
    for &i in pontas {
        // de oito em oito: a janela só muda quando o ponteiro sai dela
        let bloco = i / 8 * 8;
        mostra.push((bloco.saturating_sub(1), (bloco + 9).min(n)));
    }
    if em_uso.is_empty() {
        mostra.push((0, 8));
    }
    mostra.sort_unstable();
    let mut v: Vec<(usize, usize, bool)> = Vec::new();
    let mut ate = 0;
    for (de, fim) in mostra {
        if de > ate + 1 {
            v.push((ate, de, false));
            ate = de;
        }
        if fim > ate {
            v.push((ate, fim, true));
            ate = fim;
        }
    }
    v
}

/// O que o desenho de um grupo precisa saber dos nós.
/// Como chamar um nó que um campo só não diz qual é.
struct Apelido {
    texto: String,
    /// Os campos que já estão ditos.
    campos: Vec<String>,
    /// O que mais vai ao lado, na frente das etiquetas.
    linha: Option<String>,
}

struct Grupo<'g> {
    /// Os nós que um campo só não nomeia.
    apelidos: HashMap<u64, Apelido>,
    /// Há nós de classes diferentes.
    mistura: bool,
    /// O que está escrito no nó não diz de que classe ele é.
    com_classe: bool,
    /// A letra de cada nó de uma trie (só no modo de assistir).
    chaves: &'g HashMap<u64, String>,
    papeis: &'g HashMap<u64, Rc<Papeis>>,
    nomes: &'g HashMap<u64, Vec<Txt>>,
    lista: bool,
    ligas: &'g [Liga],
    /// Nós de variáveis globais e das funções que esperam, a que mais parece
    /// o começo primeiro.
    de_fora: Vec<u64>,
    /// Os nós que uma coleção guarda, na ordem das casas.
    guardados: Vec<u64>,
    /// Nós das chamadas que esperam: o caminho da recursão.
    esperam: HashSet<u64>,
    /// Todo nó guarda os filhos num vetor de duas casas.
    duas_casas: bool,
}

/// Os nós que as variáveis de fora da função apontam, com os de nome de
/// começo (`cabeca`, `raiz`, `head`) na frente.
fn comecos_de_fora(soltos: &[&Solto]) -> Vec<u64> {
    const NOMES: &[&str] = &[
        "cabeca", "raiz", "head", "root", "inicio", "topo", "frente", "primeiro", "lista", "arvore",
    ];
    let mut v: Vec<(bool, u64)> = soltos
        .iter()
        .filter(|s| s.de_fora)
        .map(|s| (!NOMES.contains(&&*normal(&s.nome)), s.no))
        .collect();
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|x| x.1).collect()
}

fn forma_do_nome(f: &Visualizar) -> FormaDosNos {
    match f.forma.nome {
        "lista" => FormaDosNos::Lista {
            proximo: f.campo("proximo").unwrap_or("proximo").to_string(),
        },
        "lista_dupla" => FormaDosNos::ListaDupla {
            proximo: f.campo("proximo").unwrap_or("proximo").to_string(),
            anterior: f.campo("anterior").unwrap_or("anterior").to_string(),
        },
        "árvore" => FormaDosNos::Arvore,
        _ => FormaDosNos::Ligados,
    }
}

impl FormaDosNos {
    /// A forma da marca com os nomes de campo que os nós têm de verdade.
    fn com_campos(self, papeis: &[&Papeis]) -> FormaDosNos {
        let achar =
            |f: &dyn Fn(&Papeis) -> Option<&String>| papeis.iter().find_map(|p| f(p)).cloned();
        match self {
            FormaDosNos::Lista { proximo } => FormaDosNos::Lista {
                proximo: achar(&|p| p.proximo.as_ref()).unwrap_or(proximo),
            },
            FormaDosNos::ListaDupla { proximo, anterior } => FormaDosNos::ListaDupla {
                proximo: achar(&|p| p.proximo.as_ref()).unwrap_or(proximo),
                anterior: achar(&|p| p.anterior.as_ref()).unwrap_or(anterior),
            },
            FormaDosNos::Arvore => {
                let (e, d) = (
                    achar(&|p| p.esquerda.as_ref()),
                    achar(&|p| p.direita.as_ref()),
                );
                match (e, d) {
                    (Some(esquerda), Some(direita)) => FormaDosNos::Binaria { esquerda, direita },
                    _ => FormaDosNos::Arvore,
                }
            }
            f => f,
        }
    }

    pub fn nome(&self) -> &'static str {
        match self {
            FormaDosNos::Lista { .. }
            | FormaDosNos::Andares { .. }
            | FormaDosNos::Correntes { .. } => "lista",
            FormaDosNos::ListaDupla { .. } => "lista_dupla",
            FormaDosNos::Binaria { .. } | FormaDosNos::Arvore | FormaDosNos::Irmaos { .. } => {
                "árvore"
            }
            FormaDosNos::Grafo => "grafo",
            FormaDosNos::Ligados => "nós ligados",
        }
    }
}
