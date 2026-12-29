//! Desenhos de estruturas de dados (seção 12.2 da especificação): a pilha em
//! pé, a lista como caixas e setas, a árvore como árvore, o grafo como grafo,
//! o heap como árvore e vetor, a tabela hash com os baldes.
//!
//! O desenho sai de um [`Retrato`] da memória (o mesmo do passo a passo, do
//! `memória()` e do painel do editor), então funciona em qualquer passo da
//! linha do tempo sem rodar código do programa. O caminho é:
//!
//! 1. [`extrair`]: as caixas do montão viram um [`Desenho`] (o que desenhar:
//!    elementos, ligações, destaques), conforme a forma do `@visualizar`.
//! 2. [`texto`]: o desenho em caracteres Unicode para o terminal.
//! 3. [`cena`]: o desenho disposto em pixels, como uma lista de peças
//!    (caixas, círculos, linhas, textos) que vira SVG aqui e que o editor web
//!    desenha com as cores dele.

mod baldes;
pub mod cartoes;
pub mod cena;
mod disposicao;
mod extrair;
pub mod indicios;
mod ligados;
mod no_codigo;
mod nos_em_vetores;
pub mod painel;
pub mod reconhecer;
mod redes;
pub mod texto;

use crate::Txt;
use std::collections::HashMap;
use std::rc::Rc;

use gandr_diagnosticos::visualizar::Visualizar;

use crate::observar::{desembrulhar, endereco_de};
use crate::valor::{ClasseRt, Valor};
use crate::{Caixa, ErroExec, Numeracao, Resultado, Retrato, Visto, Vm};

pub use extrair::{desenho_do_objeto, desenhos_do_retrato};

/// Marcas dos rótulos de destaque no desenho em texto, na ordem da legenda.
pub const MARCAS: &[char] = &['●', '◆', '■', '▲', '★', '◉', '✚', '✦'];

/// Cores dos rótulos de destaque no SVG, na ordem da legenda.
pub const CORES: &[&str] = &[
    "#e8a33d", "#3d8be8", "#d6457a", "#8a5cd6", "#2aa198", "#b58900", "#6c71c4", "#cb4b16",
];

/// A marca de texto do rótulo `i`.
pub fn marca(i: usize) -> char {
    MARCAS[i % MARCAS.len()]
}

/// A cor do rótulo `i`.
pub fn cor(i: usize) -> &'static str {
    CORES[i % CORES.len()]
}

/// Um elemento desenhado: um item de vetor, um nó, um vértice.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Elemento {
    /// O valor como aparece no desenho (`3`, `"ana"`, `[1, 2]`).
    pub texto: String,
    /// Texto extra do nó (o `rotulo` da árvore, como a altura na AVL).
    pub rotulo: Option<String>,
    /// O rótulo diz campos do nó (`nivel 2`), um por linha, e aparece também
    /// num vértice de grafo (só no modo de assistir).
    pub anotado: bool,
    /// Cor própria do nó: o rótulo `cor` da rubro-negra (`"vermelho"`, `"preto"`).
    pub cor: Option<CorNo>,
    /// Índices dos rótulos de destaque que pintam o elemento.
    pub marcas: Vec<usize>,
    /// Número do objeto do montão, quando o elemento é um nó.
    pub id: Option<u64>,
    /// Elemento de reticências (o que não coube).
    pub resto: bool,
    /// O que o passo fez com ele (só no painel do passo a passo).
    pub uso: Usado,
    /// As variáveis e os campos que apontam para ele (`atual`, `cabeca`).
    pub nomes: Vec<Txt>,
    /// A posição no vetor de onde ele veio, quando o desenho não mostra todos
    /// ou quando o número dela interessa (só no painel).
    pub indice: Option<usize>,
    /// Um lugar que a estrutura não usa agora, ou um nó que já aparece em
    /// outra parte do desenho (só no painel).
    pub livre: bool,
    /// Os valores de um nó que guarda vários, como as chaves de uma página da
    /// árvore B (só no painel).
    pub celulas: Vec<Elemento>,
}

/// O que o passo fez com um pedaço do desenho. As três cores são as mesmas em
/// toda estrutura: em uso agora, mudou agora, já usada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Usado {
    #[default]
    Nao,
    /// A ligação ainda não existe: a chamada que vai fazê-la não terminou.
    Espera,
    /// Usada desde que o laço (ou a primeira chamada da função) começou.
    Passada,
    /// Lida pela linha que acabou de rodar.
    Lida,
    /// Escrita pela linha que acabou de rodar.
    Escrita,
}

impl Usado {
    /// O nome no JSON do painel (vazio: sem uso).
    pub fn nome(self) -> &'static str {
        match self {
            Usado::Nao => "",
            Usado::Espera => "espera",
            Usado::Passada => "passada",
            Usado::Lida => "lida",
            Usado::Escrita => "escrita",
        }
    }
}

impl Elemento {
    pub fn novo(texto: impl Into<String>) -> Elemento {
        Elemento {
            texto: texto.into(),
            ..Default::default()
        }
    }

    /// O que ficou de fora do desenho: `mais 240`.
    pub fn fora(quantos: usize) -> Elemento {
        Elemento {
            texto: format!("mais {quantos}"),
            resto: true,
            livre: true,
            ..Default::default()
        }
    }

    /// O texto com as marcas de destaque na frente e o rótulo depois.
    pub fn texto_marcado(&self) -> String {
        let mut s: String = self.marcas.iter().map(|&i| marca(i)).collect();
        s.push_str(&self.texto);
        if let Some(c) = self.cor {
            s.push_str(match c {
                CorNo::Vermelho => " (V)",
                CorNo::Preto => " (P)",
            });
        } else if let Some(r) = &self.rotulo {
            s.push_str(&format!(" ({r})"));
        }
        s
    }
}

/// Cor de um nó de árvore rubro-negra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorNo {
    Vermelho,
    Preto,
}

/// Uma árvore (ou floresta) já lida: nós e, para cada nó, os filhos.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Arvore {
    pub nos: Vec<No>,
    pub raizes: Vec<usize>,
    /// Árvore binária: cada nó tem dois lugares (esquerda e direita), mesmo vazios.
    pub binaria: bool,
    /// Desenhada no passo a passo: com lugar para os nomes das variáveis.
    pub do_passo: bool,
    /// Os filhos de um nó estão em fila: ele aponta para o primeiro, e cada um
    /// para o irmão seguinte. Valem o nome desta ligação e a largura dele.
    pub irmao: Option<String>,
    /// Ligações para um nó que já tem o lugar dele: de quem, para quem e o uso.
    pub voltas: Vec<(usize, usize, Usado)>,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct No {
    pub el: Elemento,
    /// O uso da ligação que vem do pai.
    pub uso_ligacao: Usado,
    /// Os filhos (na binária, `[esquerda, direita]`, com `None` no lugar vazio).
    pub filhos: Vec<Option<usize>>,
}

impl Arvore {
    /// A árvore implícita de um heap: os filhos de `i` estão em `2i+1` e `2i+2`.
    /// Nos itens com posição própria (o painel de um heap grande), um filho
    /// que ficou de fora vira um nó que diz quantos há dali para baixo.
    pub fn de_heap(itens: &[Elemento]) -> Arvore {
        let do_passo = itens.iter().any(|e| e.indice.is_some());
        if do_passo {
            return Arvore::de_heap_do_passo(itens);
        }
        let n = itens.iter().take_while(|e| !e.resto).count();
        let nos = (0..n)
            .map(|i| No {
                el: itens[i].clone(),
                uso_ligacao: Usado::Nao,
                filhos: [2 * i + 1, 2 * i + 2]
                    .iter()
                    .map(|&f| (f < n).then_some(f))
                    .collect(),
            })
            .collect();
        Arvore {
            irmao: None,
            nos,
            raizes: if n > 0 { vec![0] } else { Vec::new() },
            binaria: true,
            do_passo: false,
            voltas: Vec::new(),
        }
    }

    fn de_heap_do_passo(itens: &[Elemento]) -> Arvore {
        // quantos o vetor tem: os que aparecem mais os que ficaram de fora
        let total = itens
            .iter()
            .map(|e| match e.indice {
                Some(i) if e.resto => i,
                Some(i) => i + 1,
                None => 0,
            })
            .max()
            .unwrap_or(0);
        let mut nos: Vec<No> = Vec::new();
        let mut lugar: HashMap<usize, usize> = HashMap::new();
        for e in itens.iter().filter(|e| !e.resto) {
            let Some(i) = e.indice else { continue };
            lugar.insert(i, nos.len());
            nos.push(No {
                el: e.clone(),
                ..Default::default()
            });
        }
        let abaixo = |i: usize| -> usize {
            let (mut de, mut ate, mut n) = (i, i + 1, 0);
            while de < total {
                n += ate.min(total) - de;
                (de, ate) = (2 * de + 1, 2 * ate + 1);
            }
            n
        };
        let mut postos: Vec<usize> = lugar.keys().copied().collect();
        postos.sort_unstable();
        for i in postos {
            let mut filhos = Vec::new();
            for f in [2 * i + 1, 2 * i + 2] {
                filhos.push(match lugar.get(&f) {
                    _ if f >= total => None,
                    Some(&k) => {
                        // pai e filho usados na mesma linha: a comparação ou a
                        // troca aparece na ligação entre eles
                        let juntos = nos[k].el.uso.min(nos[lugar[&i]].el.uso);
                        if juntos >= Usado::Lida {
                            nos[k].uso_ligacao = juntos;
                        }
                        Some(k)
                    }
                    None => {
                        nos.push(No {
                            el: Elemento::fora(abaixo(f)),
                            ..Default::default()
                        });
                        Some(nos.len() - 1)
                    }
                });
            }
            nos[lugar[&i]].filhos = filhos;
        }
        Arvore {
            irmao: None,
            raizes: lugar.get(&0).copied().into_iter().collect(),
            nos,
            binaria: true,
            do_passo: true,
            voltas: Vec::new(),
        }
    }

    /// A floresta de uma união e busca: `pai[i] == i` (ou negativo) é raiz.
    pub fn de_pais(pai: &[i64], elementos: &[Elemento]) -> Arvore {
        let n = pai.len();
        let raiz = |i: usize| pai[i] < 0 || pai[i] as usize == i || pai[i] as usize >= n;
        let mut nos: Vec<No> = (0..n)
            .map(|i| No {
                el: elementos
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| Elemento::novo(i.to_string())),
                uso_ligacao: Usado::Nao,
                filhos: Vec::new(),
            })
            .collect();
        let mut raizes = Vec::new();
        for i in 0..n {
            if raiz(i) {
                raizes.push(i);
            } else {
                nos[pai[i] as usize].filhos.push(Some(i));
            }
        }
        // Um ciclo nos pais (sem raiz) não deixa nó de fora: o menor de cada
        // ciclo vira raiz.
        let mut alcancado = vec![false; n];
        let mut pilha: Vec<usize> = raizes.clone();
        while let Some(i) = pilha.pop() {
            if std::mem::replace(&mut alcancado[i], true) {
                continue;
            }
            pilha.extend(nos[i].filhos.iter().flatten().copied());
        }
        for i in 0..n {
            if !alcancado[i] {
                raizes.push(i);
                for (p, no) in nos.iter_mut().enumerate() {
                    if p != i {
                        no.filhos.retain(|f| *f != Some(i));
                    }
                }
                let mut pilha = vec![i];
                while let Some(j) = pilha.pop() {
                    if std::mem::replace(&mut alcancado[j], true) {
                        continue;
                    }
                    pilha.extend(nos[j].filhos.iter().flatten().copied());
                }
            }
        }
        Arvore {
            irmao: None,
            nos,
            raizes,
            binaria: false,
            do_passo: false,
            voltas: Vec::new(),
        }
    }
}

/// Uma aresta de grafo, entre os vértices `de` e `para` (índices).
#[derive(Debug, Clone, PartialEq)]
pub struct Aresta {
    pub de: usize,
    pub para: usize,
    pub peso: Option<String>,
    /// O que a ligação diz para quem sai de `de` e para quem sai de `para`:
    /// a porta que é `leste` de um lado é `oeste` do outro.
    pub pontas: [String; 2],
    pub marcas: Vec<usize>,
    /// Num grafo não dirigido, a aresta apareceu nos dois sentidos.
    pub dupla: bool,
    pub uso: Usado,
}

/// Um nó de lista no painel do passo a passo.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NoDeLista {
    pub el: Elemento,
    /// 0: a fila de cima, que tem a sequência que começa na cabeça. Os outros
    /// (um nó recém-criado, um que acabou de sair) ficam embaixo, cada
    /// sequência no seu andar.
    pub andar: usize,
    /// O `proximo` dele leva para a esquerda: a parte já invertida da lista.
    pub virado: bool,
    /// Não se chega nele a partir da cabeça.
    pub fora: bool,
}

/// O que um nó de lista guarda numa ligação.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Seta {
    pub de: usize,
    /// O nó de chegada (`None`: nulo).
    pub para: Option<usize>,
    /// É o `anterior` da lista dupla.
    pub anterior: bool,
    pub uso: Usado,
}

/// O que só o painel do passo a passo sabe de uma lista ligada: todos os nós,
/// na ordem do desenho, e cada ligação como está guardada.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Passeio {
    pub nos: Vec<NoDeLista>,
    pub setas: Vec<Seta>,
    /// Numa lista de saltos, as ligações de cada nó, do andar 0 para cima
    /// (vazio nas outras listas).
    pub torres: Vec<Vec<Seta>>,
    /// Em duas direções (`seguinte` e `abaixo`), a coluna de cada nó; o andar
    /// dele é a fileira, e as setas `anterior` são as que descem (vazio nas
    /// outras listas).
    pub colunas: Vec<usize>,
    /// Os nós soltos dividem as linhas (no modo de assistir).
    pub lado_a_lado: bool,
}

/// Um balde da tabela hash, como o painel do passo a passo o mostra.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Balde {
    /// O número do balde, com as variáveis que o dizem.
    pub indice: Elemento,
    pub entradas: Vec<Elemento>,
    /// O que o passo fez com ele, na sondagem (`2ª olhada`).
    pub nota: String,
    /// Aqui havia uma entrada que foi removida (a lápide).
    pub apagada: bool,
}

/// O que um desenho mostra, conforme a forma.
#[derive(Debug, Clone, PartialEq)]
pub enum Corpo {
    /// Vetor (com índices), tupla ou conjunto (sem índices).
    Vetor {
        itens: Vec<Elemento>,
        indices: bool,
    },
    /// Pilha: o topo é o último item.
    Pilha(Vec<Elemento>),
    /// Fila (frente é o primeiro) ou deque (início e fim).
    Fila {
        itens: Vec<Elemento>,
        deque: bool,
    },
    /// Fila num vetor de tamanho fixo, com inteiros que dizem as pontas: cada
    /// lugar na posição dele (só no painel).
    Lugares {
        itens: Vec<Elemento>,
        /// Depois do último lugar vem o primeiro.
        circular: bool,
    },
    /// Fila circular: os lugares do vetor de capacidade fixa, a posição da
    /// frente e quantos lugares, a partir dela e dando a volta, estão ocupados.
    FilaCircular {
        itens: Vec<Elemento>,
        inicio: usize,
        quantidade: usize,
    },
    /// Lista ligada. `volta`: o último nó aponta de volta para este (ciclo).
    Lista {
        nos: Vec<Elemento>,
        dupla: bool,
        volta: Option<usize>,
        /// Nome do campo do começo (`cabeça`) e do fim (`cauda`), se houver.
        inicio: String,
        fim: Option<(String, Option<usize>)>,
        /// Fora do painel, vazio: a lista sai como está guardada.
        passeio: Option<Passeio>,
    },
    Arvore(Arvore),
    /// Heap: desenhado como árvore e como vetor.
    Heap(Vec<Elemento>),
    /// Tabela hash: cada balde (o índice) com o que guarda (vazio: balde vazio).
    Hash(Vec<(Elemento, Vec<Elemento>)>),
    /// Tabela hash do painel do passo a passo, com encadeamento ou aberta.
    Baldes {
        baldes: Vec<Balde>,
        encadeada: bool,
        /// As entradas são nós, e uma variável pode apontar para elas.
        de_nos: bool,
        /// Baldes que não couberam.
        fora: usize,
    },
    Grafo {
        vertices: Vec<Elemento>,
        arestas: Vec<Aresta>,
        dirigido: bool,
    },
    /// União e busca: o vetor `pai` e a floresta que ele forma.
    UniaoBusca {
        pai: Vec<i64>,
        itens: Vec<Elemento>,
        /// Como o programa chama o vetor.
        nome: String,
    },
    Matriz(Vec<Vec<Elemento>>),
    /// Dicionário: pares chave e valor.
    Tabela(Vec<(Elemento, Elemento)>),
    /// Objetos, registros, funções: um cartão para cada, ligados por setas.
    Cartoes(cartoes::Cartoes),
}

/// Um desenho pronto para virar texto, SVG ou JSON.
#[derive(Debug, Clone, PartialEq)]
pub struct Desenho {
    /// Nome da forma (`"pilha"`, `"árvore"`, `"vetor"`).
    pub forma: &'static str,
    /// Título curto: a classe e o número do objeto (`Pilha #3`).
    pub titulo: String,
    /// Número do objeto desenhado no retrato.
    pub id: Option<u64>,
    /// A forma veio dos nomes dos campos (a classe não tem `@visualizar`).
    pub inferida: bool,
    pub corpo: Corpo,
    /// Rótulos de destaque, na ordem das marcas e cores.
    pub legenda: Vec<Txt>,
    /// Como o editor descobriu a forma, numa frase curta (vazia: a classe diz
    /// com `@visualizar` ou o tipo não deixa dúvida).
    pub porque: String,
    /// Campos simples da estrutura que o desenho não mostra (`tamanho`).
    pub campos: Vec<(Txt, String)>,
    pub pintura: Pintura,
}

/// O que o modo de assistir pinta num grafo, tirado das outras estruturas do
/// programa: quem o vetor `visto` diz que foi visitado, a ligação que o vetor
/// `veio` guarda.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Pintura {
    /// As chaves dos vértices visitados (nenhuma estrutura diz: `None`).
    pub vistos: Option<Vec<String>>,
    /// As chaves das ligações escolhidas.
    pub escolhidas: Option<Vec<String>>,
    /// As variáveis de agora que dizem um vértice.
    pub ponteiros: Vec<Txt>,
    /// Dessas, as que andam por ele.
    pub andam: Vec<Txt>,
    /// A chave de cada vértice, na ordem do número dele.
    pub chaves: Vec<String>,
    /// O grafo é o de uma lista de ligações: quem está em jogo é um item dela.
    pub da_lista: bool,
    /// Em quantos grupos o programa já juntou os vértices, quando uma floresta
    /// o diz.
    pub grupos: Option<usize>,
    /// Cada vértice mostra um número do programa: o que ele é não se confunde
    /// com por onde o programa passou.
    pub anotados: bool,
    /// Numa árvore dentro de um vetor, quantas casas ainda são dela.
    pub fim: Option<usize>,
    /// Os vértices são de dois lados, com números que se repetem: que variável
    /// está em que vértice.
    pub dois_lados: bool,
    /// A ligação que cada variável de agora guarda: `r` é uma rua.
    pub nas_ligacoes: Vec<(Txt, String)>,
    pub apontam: Vec<(Txt, String)>,
}

/// Os lugares ocupados de uma fila circular com `capacidade` lugares.
pub fn ocupados(capacidade: usize, inicio: usize, quantidade: usize) -> Vec<bool> {
    let mut v = vec![false; capacidade];
    if capacidade > 0 {
        for k in 0..quantidade.min(capacidade) {
            v[(inicio + k) % capacidade] = true;
        }
    }
    v
}

impl Desenho {
    /// O desenho em texto Unicode (caixas e setas).
    pub fn em_texto(&self) -> String {
        texto::desenhar(self)
    }

    /// O desenho em SVG.
    pub fn em_svg(&self) -> String {
        cena::montar(self).em_svg()
    }

    /// O desenho numa linha, como o `paraTexto` das estruturas da biblioteca
    /// escreve (`Pilha[1, 2]`, `1 -> 2 -> nulo`, `ÁrvoreBinária(4(2, 6))`).
    /// `None` nas formas que não cabem numa linha (grafo, tabela hash...).
    pub fn em_linha(&self, classe: &str) -> Option<String> {
        let juntar = |xs: &mut dyn Iterator<Item = &Elemento>, sep: &str| -> String {
            xs.map(|e| {
                if e.resto {
                    "...".to_string()
                } else {
                    e.texto.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(sep)
        };
        match &self.corpo {
            Corpo::Pilha(xs) | Corpo::Heap(xs) | Corpo::Fila { itens: xs, .. } => {
                Some(format!("{classe}[{}]", juntar(&mut xs.iter(), ", ")))
            }
            Corpo::FilaCircular {
                itens,
                inicio,
                quantidade,
            } => {
                let cap = itens.len();
                let ordem = (0..(*quantidade).min(cap)).map(|k| &itens[(inicio + k) % cap.max(1)]);
                Some(format!(
                    "{classe}[{}]",
                    juntar(&mut ordem.into_iter(), ", ")
                ))
            }
            Corpo::Lista {
                nos, dupla, volta, ..
            } => Some(if *dupla {
                if nos.is_empty() {
                    "(lista vazia)".to_string()
                } else {
                    juntar(&mut nos.iter(), " <-> ")
                }
            } else if let Some(v) = volta {
                if nos.is_empty() {
                    "(lista circular vazia)".to_string()
                } else {
                    let alvo = nos.get(*v).map(|e| e.texto.as_str()).unwrap_or("");
                    format!("{} -> (volta ao {alvo})", juntar(&mut nos.iter(), " -> "))
                }
            } else {
                let mut t = juntar(&mut nos.iter(), " -> ");
                if !t.is_empty() {
                    t.push_str(" -> ");
                }
                t + "nulo"
            }),
            Corpo::Arvore(a) if a.binaria => {
                fn par(a: &Arvore, i: usize) -> String {
                    let no = &a.nos[i];
                    let valor = if no.el.resto {
                        "...".to_string()
                    } else {
                        no.el.texto.clone()
                    };
                    if no.filhos.iter().all(Option::is_none) {
                        return valor;
                    }
                    let lado = |k: usize| match no.filhos.get(k).copied().flatten() {
                        Some(f) => par(a, f),
                        None => "-".to_string(),
                    };
                    format!("{valor}({}, {})", lado(0), lado(1))
                }
                let dentro = a.raizes.first().map(|&r| par(a, r)).unwrap_or_default();
                Some(format!("{classe}({dentro})"))
            }
            _ => None,
        }
    }
}

/// Guarda em `lista` a forma de `@visualizar` da classe (ou de uma mãe), se
/// ainda não estiver lá.
pub(crate) fn anotar_forma(classe: &Rc<ClasseRt>, lista: &mut Vec<(Txt, Rc<Visualizar>)>) {
    if lista.iter().any(|(n, _)| *n == classe.nome) {
        return;
    }
    if let Some(v) = forma_da_classe(classe) {
        lista.push((classe.nome.clone(), Rc::new(v)));
    }
}

/// A forma de `@visualizar` de uma classe; sem decorador próprio, a da mãe;
/// sem nenhum dos dois, a que os nomes da classe e dos campos indicam
/// (`Visualizar::inferir`), para a estrutura que o aluno escreveu aparecer
/// desenhada mesmo sem o decorador.
pub fn forma_da_classe(classe: &ClasseRt) -> Option<Visualizar> {
    declarada(classe).or_else(|| {
        if !matches!(classe.tipo, 0 | 2) {
            return None;
        }
        let campos: Vec<&str> = classe.campos.iter().map(|c| &**c).collect();
        Visualizar::inferir(&classe.nome, &campos)
    })
}

fn declarada(classe: &ClasseRt) -> Option<Visualizar> {
    for d in &classe.decoradores {
        if d.starts_with("@visualizar") {
            return Visualizar::de_texto(d);
        }
    }
    classe.pai.as_deref().and_then(declarada)
}

/// Pode desenhar este valor? Vetores, tuplas, conjuntos, dicionários e
/// objetos de classes marcadas com `@visualizar` (menos `"nó"`).
pub fn desenhavel(v: &Valor) -> bool {
    match desembrulhar(v) {
        Valor::Vetor(_) | Valor::Tupla(_) | Valor::Conjunto(_) | Valor::Dicionario(_) => true,
        Valor::Objeto(o) => forma_da_classe(&o.classe).is_some_and(|f| f.forma.nome != "nó"),
        _ => false,
    }
}

impl Vm {
    /// Desenha um valor (`desenhar(valor)`): monta um retrato só com o que o
    /// valor alcança, junta os destaques (`destaques()` da estrutura, se
    /// houver, e os guardados por `destacar`, que são gastos aqui) e extrai o
    /// desenho.
    pub fn desenho_de_valor(&mut self, valor: &Valor) -> Resultado<Desenho> {
        let valor = desembrulhar(valor);
        if !desenhavel(&valor) {
            return Err(erro_nao_desenhavel(&valor));
        }
        let mut extras: Vec<(Txt, Valor)> = Vec::new();
        if let Valor::Objeto(o) = &valor {
            if let Some(f) = o.classe.metodos.get("destaques").cloned() {
                let r = self.chamar(&f, std::slice::from_ref(&valor))?;
                if let Valor::Dicionario(d) = desembrulhar(&r) {
                    for (k, v) in d.borrow().entradas.iter() {
                        let rotulo: Txt = match k {
                            Valor::Texto(t) => t.clone(),
                            outro => Txt::from(outro.exibir(&self.nomes_nativas)),
                        };
                        extras.push((rotulo, v.clone()));
                    }
                }
            }
        }
        let alvo = endereco_de(&valor);
        let mut restantes = Vec::new();
        for (e, rotulo, v) in std::mem::take(&mut self.destaques) {
            if endereco_de(&desembrulhar(&e)) == alvo {
                extras.push((rotulo, v));
            } else {
                restantes.push((e, rotulo, v));
            }
        }
        self.destaques = restantes;
        let mut numeracao = Numeracao::default();
        let mut pendentes = Vec::new();
        let raiz = self.ver(&valor, &mut numeracao, &mut pendentes);
        // Os valores destacados entram no retrato também (um nó fora da
        // estrutura não é pintado, mas um vetor de nós precisa das caixas).
        let mut vistos_extras = Vec::new();
        for (rotulo, v) in &extras {
            let visto = self.ver(v, &mut numeracao, &mut pendentes);
            vistos_extras.push((rotulo.clone(), visto));
        }
        let mut r = Retrato::default();
        r.montao = self.caixas(pendentes, &mut numeracao, &mut r.visualizar);
        let Visto::Ref(id) = raiz else {
            return Err(erro_nao_desenhavel(&valor));
        };
        for (rotulo, visto) in vistos_extras {
            r.destaques.push((id, rotulo, visto));
        }
        extrair::desenho_do_objeto(&r, id).ok_or_else(|| erro_nao_desenhavel(&valor))
    }

    /// O retrato de `memória()`: o de sempre, com os destaques que o método
    /// `destaques()` de cada estrutura marcada devolve agora.
    pub fn retrato_com_destaques(&mut self, numeracao: &mut Numeracao) -> Resultado<Retrato> {
        let mut r = self.retrato(numeracao);
        if r.visualizar.is_empty() {
            return Ok(r);
        }
        for e in self.estruturas_com_destaques() {
            let Some(id) = endereco_de(&e).and_then(|a| numeracao.numero(a)) else {
                continue;
            };
            let Valor::Objeto(o) = &e else { continue };
            let Some(f) = o.classe.metodos.get("destaques").cloned() else {
                continue;
            };
            let d = self.chamar(&f, std::slice::from_ref(&e))?;
            if let Valor::Dicionario(d) = desembrulhar(&d) {
                for (k, v) in d.borrow().entradas.iter() {
                    let rotulo: Txt = match k {
                        Valor::Texto(t) => t.clone(),
                        outro => Txt::from(outro.exibir(&self.nomes_nativas)),
                    };
                    r.destaques
                        .push((id, rotulo, self.visto_sem_seguir(v, numeracao)));
                }
            }
        }
        Ok(r)
    }

    /// Objetos alcançáveis pelas variáveis de classes marcadas com
    /// `@visualizar` que têm o método `destaques()`.
    fn estruturas_com_destaques(&self) -> Vec<Valor> {
        let mut vistos = std::collections::HashSet::new();
        let mut pilha: Vec<Valor> = self
            .pilha
            .iter()
            .chain(self.globais.iter())
            .cloned()
            .collect();
        let mut achados = Vec::new();
        while let Some(v) = pilha.pop() {
            let v = desembrulhar(&v);
            let Some(e) = endereco_de(&v) else { continue };
            if !vistos.insert(e) {
                continue;
            }
            match &v {
                Valor::Vetor(x) => pilha.extend(x.borrow().iter().cloned()),
                Valor::Tupla(x) => pilha.extend(x.iter().cloned()),
                Valor::Conjunto(d) | Valor::Dicionario(d) => {
                    for (k, w) in d.borrow().entradas.iter() {
                        pilha.push(k.clone());
                        pilha.push(w.clone());
                    }
                }
                Valor::Objeto(o) => {
                    pilha.extend(o.campos.borrow().iter().cloned());
                    if o.classe.metodos.contains_key("destaques") && desenhavel(&v) {
                        achados.push(v.clone());
                    }
                }
                _ => {}
            }
        }
        achados
    }

    /// Guarda um destaque para o próximo desenho de `estrutura`
    /// (`destacar(estrutura, rótulo, valor)`); valor nulo apaga o rótulo.
    pub fn destacar(&mut self, estrutura: Valor, rotulo: Txt, valor: Valor) {
        let alvo = endereco_de(&desembrulhar(&estrutura));
        self.destaques
            .retain(|(e, r, _)| !(endereco_de(&desembrulhar(e)) == alvo && *r == rotulo));
        if !matches!(valor, Valor::Nulo) {
            self.destaques.push((estrutura, rotulo, valor));
        }
    }
}

/// Erro E3082: o valor não tem desenho.
pub fn erro_nao_desenhavel(v: &Valor) -> ErroExec {
    let (msg, sugestao) = match v {
        Valor::Objeto(o) => (
            format!(
                "desenhar: a classe `{}` não tem um desenho (falta o decorador @visualizar)",
                o.classe.nome
            ),
            format!(
                "marque a classe com a forma dela, por exemplo `@visualizar(como: \"lista\")` antes de `classe {}`",
                o.classe.nome
            ),
        ),
        outro => (
            format!("desenhar: não há desenho para {}", outro.nome_tipo()),
            "desenhe um vetor, uma tupla, um conjunto, um dicionário ou um objeto de classe marcada com @visualizar".to_string(),
        ),
    };
    ErroExec::novo("E3082", msg).sugerindo(sugestao)
}

/// Mapa do montão de um retrato pelo número de cada caixa.
pub(crate) fn mapa_montao(r: &Retrato) -> HashMap<u64, &Caixa> {
    r.montao.iter().map(|(id, c)| (*id, &**c)).collect()
}
