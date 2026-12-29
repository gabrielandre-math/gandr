//! O que o código do programa faz com cada estrutura, para o desenho saber o
//! que ela é sem depender do nome: a matriz cujo valor em `m[a][b]` decide ir
//! de `a` para `b` é um grafo, o vetor lido em `2*i+1` é uma árvore, o vetor
//! que se sobe até a raiz é uma floresta.
//!
//! Quem lê o código é o `gandr_cli` (`indicios.rs`); aqui fica o resultado e a
//! ligação dele com os objetos de um retrato.

use std::collections::{HashMap, HashSet};

use crate::{Caixa, Retrato, Visto};

/// O pedaço de um item que diz um vértice: o lugar na tupla ou o campo.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Parte {
    Inteiro,
    Lugar(usize),
    Campo(String),
}

/// Como se chega aos vizinhos a partir do que uma casa guarda, quando eles não
/// estão num vetor dentro dela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rumo {
    /// O campo do objeto da casa que guarda os vizinhos (nenhum: a casa já é o
    /// primeiro deles).
    pub lista: Option<String>,
    /// Os vizinhos formam uma corrente, e este campo leva ao seguinte.
    pub segue: Option<String>,
    /// Que parte de cada um diz o vértice.
    pub ponta: Parte,
}

/// A rede que uma estrutura guarda.
#[derive(Debug, Clone, PartialEq)]
pub enum RedeNoCodigo {
    /// `m[a][b]` diz se há ligação de `a` para `b`.
    Matriz,
    /// `viz[a]` é a lista de quem `a` alcança, e `Parte` diz onde no item.
    Vizinhos(Parte),
    /// `ruas[a]` é o começo de uma corrente de ruas, ou `alvos[a].usa` é a
    /// lista: quem a casa `a` alcança está em objetos.
    PorObjetos(Rumo),
    /// `x = m[x][k]`: quem está em `x` passa para o que a casa diz.
    Estados,
    /// `x = d[(x, k)]`: a chave diz de onde se sai e por onde, e o valor é
    /// aonde se chega. `Parte` diz onde na chave está o lugar de saída.
    Passos(Parte),
    /// Cada item é uma ligação.
    Arestas {
        de: Parte,
        para: Parte,
        dirigida: bool,
    },
    /// `serve[a]` é a lista de quem `a` pode ter, e esses são de outra
    /// família: um desenho de dois lados. O programa guarda noutro vetor quem
    /// ficou com quem.
    DoisLados,
}

/// Que ponta de cada ligação um vetor guarda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ponta {
    pub chegada: bool,
    pub dirigida: bool,
}

/// Um trecho de alturas: das casas `ini` até `fim + falta`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Faixa {
    pub funcao: String,
    pub ini: String,
    pub fim: String,
    pub falta: i64,
    /// A variável que diz a altura do retângulo que o programa está medindo.
    pub altura: Option<String>,
    /// Ou a que guarda a maior área que ele já achou.
    pub area: Option<String>,
    /// A altura é a menor das duas pontas: o que cabe é o vão entre elas.
    pub entre: bool,
}

/// O papel de uma estrutura no programa.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Papel {
    pub rede: Option<RedeNoCodigo>,
    /// Uma árvore dentro do vetor, com a raiz nesta posição (0 ou 1).
    pub arvore: Option<usize>,
    /// Quantos filhos cada casa dela tem.
    pub ramos: Option<usize>,
    /// Até onde a árvore vai agora: a função, a variável que diz e se a casa
    /// com esse número ainda conta (`2 * i + 1 < limite`).
    pub fins: Vec<(String, String, bool)>,
    /// A árvore ocupa só um pedaço do vetor, `v[ini + 2 * p + 1]`: a função, a
    /// variável que diz onde ele começa e a que diz quantas casas ele tem.
    pub pedacos: Vec<(String, String, String, bool)>,
    /// A casa `i` guarda quem está acima de `i`, e o programa sobe até a raiz.
    pub sobe: bool,
    /// De que família são as posições e os valores: duas estruturas com o
    /// mesmo número aqui falam das mesmas coisas (`visto[v]` e `viz[v]`).
    pub posicoes: Option<usize>,
    pub valores: Option<usize>,
    /// As famílias das linhas e das colunas, numa estrutura lida em
    /// `m[i][j]`: um vetor de nomes da mesma família diz quem é cada uma.
    pub linhas: Vec<usize>,
    pub colunas: Vec<usize>,
    /// Os itens são alturas: o programa multiplica um deles pela distância
    /// entre duas posições. E os trechos que ele mede.
    pub barras: bool,
    pub faixas: Vec<Faixa>,
    /// A pilha escrita num vetor: a função e a variável que diz a última casa
    /// ocupada. O que sobrou depois dela não vale mais.
    pub topo: Option<(String, String)>,
    /// A família dos vértices da rede.
    pub vertices: Option<usize>,
    /// O programa liga sempre nos dois sentidos.
    pub duas_vias: bool,
    /// O programa troca itens de lugar nele.
    pub troca: bool,
    /// O programa pergunta se um valor está nela.
    pub consulta: bool,
    /// Cada casa guarda o começo de uma corrente de nós (os baldes de uma
    /// tabela de espalhamento).
    pub correntes: bool,
    /// O programa anda de casa em casa pelo valor delas: `v = pai[v]`.
    pub anda: bool,
    /// O programa pergunta se a casa guarda um número negativo ou nulo: é o
    /// jeito dele de dizer "ainda não".
    pub espera_negativo: bool,
    /// O mesmo, com o zero, num vetor em que ele só guarda, sem somar.
    pub espera_zero: bool,
    /// O programa escreve em casas escolhidas dela.
    pub escrita: bool,
    /// Ela só ganha itens, um por vez: é o que o programa vai escolhendo.
    pub so_ganha: bool,
    /// Depois da última casa vem a primeira: `v[(i + 1) % n]`.
    pub circular: bool,
    /// Cada casa é um nó e guarda o número de outro (`prox`, `esq`, `dir`): é
    /// uma lista ou uma árvore escrita em vetores.
    pub em_nos: bool,
    /// Nessa lista, nessa árvore ou nessa rede, o zero quer dizer "ninguém".
    pub zero_e_ninguem: bool,
    /// Uma das pontas de uma lista de ligações escrita em vetores: em
    /// `custo[origem[a]]` e `custo[destino[a]]`, a ligação `a` sai da casa de
    /// um e chega na do outro.
    pub ponta: Option<Ponta>,
    /// Os vértices começam no 0: o programa conta com eles a partir dele.
    pub do_zero: bool,
}

impl Papel {
    pub fn rumo(&self) -> Option<&Rumo> {
        match &self.rede {
            Some(RedeNoCodigo::PorObjetos(r)) => Some(r),
            _ => None,
        }
    }
}

/// O papel de cada variável e de cada campo do programa.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Indicios {
    papeis: Vec<Papel>,
    /// Pela função (vazia: fora de todas) e pelo nome.
    variaveis: HashMap<(String, String), Vec<usize>>,
    /// Pela classe e pelo nome do campo.
    campos: HashMap<(String, String), Vec<usize>>,
    /// A família de cada variável de um valor só.
    familias: HashMap<(String, String), Vec<usize>>,
    /// Das que andam pela rede, a família: não é a de um laço que só olha um
    /// por um.
    andam: HashMap<(String, String), Vec<usize>>,
    /// As que só contam: a de um laço e a que ganha um a cada volta.
    contam: HashSet<(String, String)>,
    /// Os campos que mudam depois de o objeto pronto, e se um lógico também é
    /// apagado; os que o programa compara para pôr em ordem.
    mudam: HashMap<(String, String), bool>,
    ordenam: HashSet<(String, String)>,
    /// Os campos por onde o programa anda de um objeto ao outro da mesma
    /// classe (`x = x.prox`, `isto.esq.somar()`), e os que ele escreve em par,
    /// ida e volta.
    andados: HashSet<(String, String)>,
    pares: HashSet<(String, String)>,
    /// `isto.primeiro = x.tras`: pela classe e pelo campo que guarda uma ponta
    /// da lista, por que ligação ela anda.
    pontas: HashMap<(String, String), String>,
    /// Vetores de ligações costurados andar por andar (`novo.prox[k] =
    /// p.prox[k]` e depois `p.prox[k] = novo`): os de uma lista de saltos.
    andares: HashSet<(String, String)>,
    /// Os campos que o programa vira para trás, na inversão de uma lista.
    viram: HashSet<(String, String)>,
    /// Classes em que o nó aponta para o primeiro filho e cada filho para o
    /// irmão seguinte: os dois campos.
    irmaos: HashMap<String, (String, String)>,
    /// Classes de objetos que estão em duas estruturas ao mesmo tempo: o campo
    /// que é a corrente das casas de um vetor. Os outros são da outra.
    fios: HashMap<String, String>,
    /// Os inteiros em que o programa mexe bit por bit (`m | 1 << k`), pela
    /// função e pelo nome ou pela classe e pelo campo, e as variáveis que
    /// dizem o bit.
    bits: HashMap<(String, String), Vec<String>>,
    /// Os campos que guardam uma posição que dá a volta: `isto.comeco =
    /// (isto.comeco + 1) % n`.
    da_volta: HashSet<(String, String)>,
    /// Onde mora o nó que quer dizer "ninguém": a variável de fora de todas as
    /// funções (com a classe vazia) ou a classe e o campo.
    ninguem: HashSet<(String, String)>,
}

impl Indicios {
    pub fn campo_da_volta(&mut self, classe: &str, campo: &str) {
        self.da_volta
            .insert((classe.to_string(), campo.to_string()));
    }

    /// Os campos de `classe` que guardam uma posição que dá a volta.
    pub fn voltas_da_classe<'s>(&'s self, classe: &'s str) -> impl Iterator<Item = &'s str> {
        let daqui = self.da_volta.iter().filter(move |(c, _)| c == classe);
        daqui.map(|(_, campo)| campo.as_str())
    }

    pub fn quer_dizer_ninguem(&mut self, classe: &str, nome: &str) {
        self.ninguem.insert((classe.to_string(), nome.to_string()));
    }

    /// Os nós que neste retrato querem dizer "ninguém", com o nome que o
    /// programa deu a eles.
    pub fn ninguem_no_retrato(&self, r: &Retrato) -> HashMap<u64, String> {
        let mut achados = HashMap::new();
        if self.ninguem.is_empty() {
            return achados;
        }
        let eh = |classe: &str, nome: &str| {
            let onde = (classe.to_string(), nome.to_string());
            self.ninguem.contains(&onde)
        };
        for (n, v) in &r.globais {
            if let (Visto::Ref(id), true) = (v, eh("", n)) {
                achados.insert(*id, n.to_string());
            }
        }
        if self.ninguem.iter().any(|(classe, _)| !classe.is_empty()) {
            for (_, c) in &r.montao {
                let Caixa::Objeto { classe, campos } = &**c else {
                    continue;
                };
                for (n, v) in campos {
                    if let (Visto::Ref(id), true) = (v, eh(classe, n)) {
                        achados.insert(*id, n.to_string());
                    }
                }
            }
        }
        achados
    }

    /// Os do programa e mais o caso vazio de uma enumeração de nós (`Folha`)
    /// e o objeto sem campo nenhum que vários nós dividem: cada um é um valor
    /// só na memória, e como nó juntaria ramos que não têm nada um com o outro.
    pub fn ninguem_na_cena(&self, r: &Retrato) -> HashMap<u64, String> {
        let mut achados = self.ninguem_no_retrato(r);
        let mut vazios: HashMap<u64, usize> = HashMap::new();
        for (id, c) in &r.montao {
            let Caixa::Objeto { classe, campos } = &**c else {
                continue;
            };
            if !campos.is_empty() || achados.contains_key(id) {
                continue;
            }
            if r.classes.tipo_da_ligacao(classe).is_none() {
                continue;
            }
            match classe.rsplit_once('.') {
                Some((_, caso)) if r.classes.e_o_vazio(classe) => {
                    achados.insert(*id, caso.to_string());
                }
                // `Um` e `Dois`, numa conta, são valores: cada um é um nó
                _ if r.classes.eh_variante(classe) => {}
                _ => {
                    vazios.insert(*id, 0);
                }
            }
        }
        if vazios.is_empty() {
            return achados;
        }
        for (_, c) in &r.montao {
            let Caixa::Objeto { classe, campos } = &**c else {
                continue;
            };
            for (_, v) in campos {
                let Visto::Ref(id) = v else { continue };
                let Some(n) = vazios.get_mut(id) else {
                    continue;
                };
                *n += usize::from(r.classes.tipo_da_ligacao(classe).is_some());
                if *n == 2 {
                    if let Some(Caixa::Objeto { classe, .. }) = r.caixa(*id) {
                        achados.insert(*id, classe.to_string());
                    }
                }
            }
        }
        achados
    }

    pub fn tem_voltas(&self) -> bool {
        !self.da_volta.is_empty()
    }

    /// `dono` é a função da variável ou, com um ponto na frente, a classe do
    /// campo.
    pub fn em_bits(&mut self, dono: &str, nome: &str, quais: impl IntoIterator<Item = String>) {
        let chave = (dono.to_string(), nome.to_string());
        self.bits.entry(chave).or_default().extend(quais);
    }

    pub fn bits_de(&self, dono: &str, nome: &str) -> Option<&[String]> {
        let chave = (dono.to_string(), nome.to_string());
        self.bits.get(&chave).map(Vec::as_slice)
    }

    pub fn papel(&mut self, p: Papel) -> usize {
        self.papeis.push(p);
        self.papeis.len() - 1
    }

    pub fn da_variavel(&mut self, funcao: &str, nome: &str, papel: usize) {
        let v = self
            .variaveis
            .entry((funcao.to_string(), nome.to_string()))
            .or_default();
        if !v.contains(&papel) {
            v.push(papel);
        }
    }

    pub fn da_familia(&mut self, funcao: &str, nome: &str, familia: usize, anda: bool) {
        let nome = (funcao.to_string(), nome.to_string());
        if anda {
            self.andam.entry(nome.clone()).or_default().push(familia);
        }
        self.familias.entry(nome).or_default().push(familia);
    }

    pub fn so_conta(&mut self, funcao: &str, nome: &str) {
        self.contam.insert((funcao.to_string(), nome.to_string()));
    }

    /// A variável só conta, e não segura um item da estrutura?
    pub fn conta(&self, funcao: &str, nome: &str) -> bool {
        self.contam
            .contains(&(funcao.to_string(), nome.to_string()))
    }

    /// A variável é quem anda pelos vértices desta família?
    pub fn anda(&self, funcao: &str, nome: &str, familias: &[usize]) -> bool {
        self.andam
            .get(&(funcao.to_string(), nome.to_string()))
            .is_some_and(|v| v.iter().any(|f| familias.contains(f)))
    }

    /// A variável guarda um dos valores desta família?
    pub fn eh_da_familia(&self, funcao: &str, nome: &str, familias: &[usize]) -> bool {
        self.familias
            .get(&(funcao.to_string(), nome.to_string()))
            .is_some_and(|v| v.iter().any(|f| familias.contains(f)))
    }

    pub fn campo_muda(&mut self, classe: &str, campo: &str, apaga: bool) {
        *self
            .mudam
            .entry((classe.to_string(), campo.to_string()))
            .or_default() |= apaga;
    }

    /// O campo muda depois de o objeto pronto?
    pub fn muda(&self, classe: &str, campo: &str) -> bool {
        self.mudam
            .contains_key(&(classe.to_string(), campo.to_string()))
    }

    /// O campo é um sinal que o programa liga e não desliga (`visitado`)?
    pub fn so_liga(&self, classe: &str, campo: &str) -> bool {
        self.mudam.get(&(classe.to_string(), campo.to_string())) == Some(&false)
    }

    pub fn campo_andado(&mut self, classe: &str, campo: &str) {
        self.andados.insert((classe.to_string(), campo.to_string()));
    }

    pub fn anda_por(&self, classe: &str, campo: &str) -> bool {
        self.andados
            .contains(&(classe.to_string(), campo.to_string()))
    }

    pub fn campo_em_par(&mut self, classe: &str, campo: &str) {
        self.pares.insert((classe.to_string(), campo.to_string()));
    }

    /// `x.campo = y` anda junto com `y.outro = x`: é ida e volta.
    pub fn em_par(&self, classe: &str, campo: &str) -> bool {
        self.pares
            .contains(&(classe.to_string(), campo.to_string()))
    }

    pub fn campo_ponta(&mut self, dona: &str, campo: &str, ligacao: &str) {
        self.pontas
            .entry((dona.to_string(), campo.to_string()))
            .or_insert_with(|| ligacao.to_string());
    }

    /// Por que ligação do nó a ponta guardada neste campo anda.
    pub fn ponta(&self, dona: &str, campo: &str) -> Option<&str> {
        self.pontas
            .get(&(dona.to_string(), campo.to_string()))
            .map(|s| s.as_str())
    }

    pub fn campo_vira(&mut self, classe: &str, campo: &str) {
        self.viram.insert((classe.to_string(), campo.to_string()));
    }

    /// O programa inverte a lista que anda por este campo?
    pub fn vira(&self, classe: &str, campo: &str) -> bool {
        self.viram
            .contains(&(classe.to_string(), campo.to_string()))
    }

    pub fn em_irmaos(&mut self, classe: &str, filho: &str, irmao: &str) {
        let campos = (filho.to_string(), irmao.to_string());
        self.irmaos.entry(classe.to_string()).or_insert(campos);
    }

    /// O campo do primeiro filho e o do irmão seguinte.
    pub fn irmaos(&self, classe: &str) -> Option<&(String, String)> {
        self.irmaos.get(classe)
    }

    pub fn em_fio(&mut self, classe: &str, campo: &str) {
        self.fios.insert(classe.to_string(), campo.to_string());
    }

    /// O campo que só serve à corrente de uma casa, num objeto que também está
    /// em outra estrutura.
    pub fn fio(&self, classe: &str) -> Option<&str> {
        self.fios.get(classe).map(|c| c.as_str())
    }

    pub fn campo_em_andares(&mut self, classe: &str, campo: &str) {
        self.andares.insert((classe.to_string(), campo.to_string()));
    }

    /// O campo é o vetor de ligações de uma lista de saltos?
    pub fn em_andares(&self, classe: &str, campo: &str) -> bool {
        self.andares
            .contains(&(classe.to_string(), campo.to_string()))
    }

    pub fn campo_ordena(&mut self, classe: &str, campo: &str) {
        self.ordenam.insert((classe.to_string(), campo.to_string()));
    }

    /// O programa pergunta se o campo é maior ou menor?
    pub fn ordena(&self, classe: &str, campo: &str) -> bool {
        self.ordenam
            .contains(&(classe.to_string(), campo.to_string()))
    }

    pub fn do_campo(&mut self, classe: &str, nome: &str, papel: usize) {
        let v = self
            .campos
            .entry((classe.to_string(), nome.to_string()))
            .or_default();
        if !v.contains(&papel) {
            v.push(papel);
        }
    }

    /// O que se sabe da variável `nome` da função (vazia: fora de todas).
    pub fn de(&self, funcao: &str, nome: &str) -> Vec<&Papel> {
        let quais = self.variaveis.get(&(funcao.into(), nome.into()));
        quais
            .into_iter()
            .flatten()
            .map(|&k| &self.papeis[k])
            .collect()
    }

    /// O que se sabe do campo `nome` da classe.
    pub fn de_campo(&self, classe: &str, nome: &str) -> Vec<&Papel> {
        let quais = self.campos.get(&(classe.into(), nome.into()));
        quais
            .into_iter()
            .flatten()
            .map(|&k| &self.papeis[k])
            .collect()
    }

    /// Nada no código pede um desenho além do de sempre?
    pub fn vazio(&self) -> bool {
        self.papeis.iter().all(|p| {
            p.rede.is_none()
                && p.arvore.is_none()
                && p.pedacos.is_empty()
                && !p.sobe
                && !p.correntes
                && !p.anda
                && !p.circular
                && !p.em_nos
                && p.ponta.is_none()
                && p.linhas.is_empty()
                && !p.barras
                && p.topo.is_none()
        })
    }

    /// Os papéis de cada objeto do retrato, por todos os nomes que dão nele
    /// agora: a função que o recebeu, quem a chamou, o campo que o guarda.
    pub fn no_retrato(&self, r: &Retrato) -> HashMap<u64, Vec<&Papel>> {
        let mut m: HashMap<u64, Vec<&Papel>> = HashMap::new();
        if self.vazio() {
            return m;
        }
        let mut por = |v: &Visto, quais: Option<&Vec<usize>>| {
            if let (Visto::Ref(id), Some(quais)) = (v, quais) {
                let e = m.entry(*id).or_default();
                for &k in quais {
                    let p = &self.papeis[k];
                    if !e.contains(&p) {
                        e.push(p);
                    }
                }
            }
        };
        for (i, q) in r.quadros.iter().enumerate() {
            let funcao = if i == 0 {
                ""
            } else {
                nome_da_funcao(&q.funcao)
            };
            for (n, v) in &q.variaveis {
                if matches!(v, Visto::Ref(_)) {
                    let achado = self
                        .variaveis
                        .get(&(funcao.to_string(), n.to_string()))
                        .or_else(|| self.variaveis.get(&(String::new(), n.to_string())));
                    por(v, achado);
                }
            }
        }
        for (n, v) in &r.globais {
            if matches!(v, Visto::Ref(_)) {
                por(v, self.variaveis.get(&(String::new(), n.to_string())));
            }
        }
        if !self.campos.is_empty() {
            for (_, c) in &r.montao {
                let Caixa::Objeto { classe, campos } = &**c else {
                    continue;
                };
                for (n, v) in campos {
                    if matches!(v, Visto::Ref(_)) {
                        por(v, self.campos.get(&(classe.to_string(), n.to_string())));
                    }
                }
            }
        }
        m
    }
}

/// O nome sem a classe, como o código o declara.
pub fn nome_da_funcao(funcao: &str) -> &str {
    funcao.rsplit('.').next().unwrap_or(funcao)
}
