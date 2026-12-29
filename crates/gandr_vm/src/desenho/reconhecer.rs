//! Que forma têm os objetos que o aluno ligou uns aos outros, sem depender
//! dos nomes que ele escolheu.
//!
//! Três sinais, nesta ordem: o `@visualizar` da classe; os nomes dos campos
//! (`proximo`, `esquerda`, `filhos`...); e, quando os nomes não dizem, o tipo
//! dos campos e o jeito como os objetos estão ligados neste passo. Um campo
//! do tipo da própria classe é uma ligação. Uma ligação só faz uma lista; duas
//! que voltam uma na outra, uma lista dupla; duas que só descem, uma árvore.
//! Se nada disso é certo, sobra o desenho neutro: os objetos e as ligações,
//! cada uma com o nome do campo.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use gandr_diagnosticos::sem_acentos;
use gandr_diagnosticos::visualizar::Visualizar;

use crate::{Caixa, Visto};

/// O tipo de um campo, só até onde o desenho precisa saber.
#[derive(Debug, Clone, PartialEq)]
pub enum TipoCampo {
    /// Uma classe do programa (anulável ou não).
    Classe(String),
    Vetor(Box<TipoCampo>),
    /// O tipo dos valores.
    Dicionario(Box<TipoCampo>),
    Outro,
}

/// Em cada classe, quantas vezes os retratos do programa mostraram cada forma.
pub type Votos = HashMap<String, Vec<(FormaDosNos, usize)>>;

/// O que o código declara: os campos de cada classe e de quem ela herda.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Classes {
    campos: HashMap<String, Vec<(String, TipoCampo)>>,
    /// A classe mãe e as interfaces.
    acima: HashMap<String, Vec<String>>,
    registros: HashSet<String>,
    /// As variantes das enumerações, com o nome inteiro (`Forma.Circulo`).
    variantes: HashSet<String>,
    /// Os campos inteiros que começam em 0, por classe: numa pilha vazia, um
    /// topo assim é a próxima casa livre, e não o último item.
    comecam_em_zero: HashSet<(String, String)>,
    /// O que o código faz com cada estrutura.
    pub indicios: super::indicios::Indicios,
    /// A forma que os nós de cada classe têm na maior parte da execução.
    pub formas: RefCell<FormasDasClasses>,
    /// Enquanto se aprende: quantas vezes cada forma apareceu.
    pub votos: RefCell<Option<Votos>>,
}

pub type FormasDasClasses = HashMap<String, FormaDosNos>;

impl Classes {
    /// A forma mais votada de cada classe.
    pub fn apurar(&self) -> FormasDasClasses {
        let votos = self.votos.borrow_mut().take().unwrap_or_default();
        votos
            .into_iter()
            .filter_map(|(c, v)| Some((c, v.into_iter().max_by_key(|(_, n)| *n)?.0)))
            .collect()
    }

    pub fn declarar(&mut self, nome: &str, acima: Vec<String>, campos: Vec<(String, TipoCampo)>) {
        self.campos.insert(nome.to_string(), campos);
        self.acima.insert(nome.to_string(), acima);
    }

    pub fn marcar_zero(&mut self, classe: &str, campo: &str) {
        let k = (classe.to_string(), campo.to_string());
        self.comecam_em_zero.insert(k);
    }

    pub(super) fn comeca_em_zero(&self, classe: &str, campo: &str) -> bool {
        self.comecam_em_zero
            .contains(&(classe.to_string(), campo.to_string()))
    }

    /// A classe foi declarada com `registro`.
    pub fn marcar_registro(&mut self, nome: &str) {
        self.registros.insert(nome.to_string());
    }

    pub fn eh_registro(&self, nome: &str) -> bool {
        self.registros.contains(nome)
    }

    pub fn marcar_variante(&mut self, nome: &str) {
        self.variantes.insert(nome.to_string());
    }

    pub fn eh_variante(&self, nome: &str) -> bool {
        self.variantes.contains(nome)
    }

    /// O caso é o único da enumeração que não guarda nada (`Folha`): ele é o
    /// lugar vazio, e não um valor como os outros.
    pub fn e_o_vazio(&self, nome: &str) -> bool {
        let Some((mae, _)) = nome.rsplit_once('.') else {
            return false;
        };
        let sem_dados = |v: &&String| {
            v.rsplit_once('.').is_some_and(|(m, _)| m == mae)
                && self.campos.get(*v).is_none_or(|c| c.is_empty())
        };
        self.eh_variante(nome) && self.variantes.iter().filter(sem_dados).count() == 1
    }

    pub fn conhece(&self, nome: &str) -> bool {
        self.campos.contains_key(nome)
    }

    /// O tipo declarado do campo, na classe ou em quem ela herda.
    pub fn tipo(&self, classe: &str, campo: &str) -> Option<&TipoCampo> {
        let mut fila = vec![classe.to_string()];
        let mut vistas = HashSet::new();
        while let Some(c) = fila.pop() {
            if !vistas.insert(c.clone()) {
                continue;
            }
            if let Some((_, t)) = self
                .campos
                .get(&c)
                .and_then(|cs| cs.iter().find(|(n, _)| n == campo))
            {
                return Some(t);
            }
            fila.extend(self.acima.get(&c).into_iter().flatten().cloned());
            // a variante de uma enumeração: `Expr.Soma`
            if let Some((mae, _)) = c.rsplit_once('.') {
                fila.push(mae.to_string());
            }
        }
        None
    }

    /// Os campos da classe, com os herdados antes, todos ainda nulos.
    pub fn campos_vazios(&self, classe: &str) -> Vec<(crate::Txt, Visto)> {
        let mut r = Vec::new();
        for mae in self.acima.get(classe).into_iter().flatten() {
            r.extend(self.campos_vazios(mae));
        }
        let nulo = Visto::Simples {
            texto: "nulo".into(),
            tipo: "nulo",
        };
        for (n, _) in self.campos.get(classe).into_iter().flatten() {
            r.push((crate::Txt::from(n.as_str()), nulo.clone()));
        }
        r
    }

    /// Um objeto da classe se liga a outros como ele?
    pub fn eh_no(&self, classe: &str) -> bool {
        let liga = |t: &TipoCampo| matches!(t, TipoCampo::Classe(c) if self.conhece(c) && self.aparentadas(classe, c));
        self.todas_acima(classe).iter().any(|c| {
            self.campos.get(c).into_iter().flatten().any(|(_, t)| {
                liga(t) || matches!(t, TipoCampo::Vetor(x) | TipoCampo::Dicionario(x) if liga(x))
            })
        }) && {
            let campos = self.campos_vazios(classe);
            !papeis(classe, &campos, self, None, |_| None).eh_ficha(campos.len())
        }
    }

    /// O tipo das ligações da família de nós a que a classe pertence, mesmo
    /// que ela não tenha ligação nenhuma: `Expr`, para um `Numero` que só
    /// aparece como filho de uma `Conta`.
    pub fn tipo_da_ligacao(&self, classe: &str) -> Option<String> {
        let acima = self.todas_acima(classe);
        let mut achados: Vec<&String> = self
            .campos
            .iter()
            .filter(|(k, _)| self.eh_no(k))
            .flat_map(|(_, campos)| campos)
            .filter_map(|(_, t)| match t {
                TipoCampo::Classe(c) => Some(c),
                TipoCampo::Vetor(t) | TipoCampo::Dicionario(t) => match &**t {
                    TipoCampo::Classe(c) => Some(c),
                    _ => None,
                },
                _ => None,
            })
            .filter(|c| self.conhece(c) && acima.contains(*c) && !self.so_de_valores(c))
            .collect();
        achados.sort_by_key(|c| (self.todas_acima(c).len(), (*c).clone()));
        achados.first().map(|c| c.to_string())
    }

    /// Uma enumeração em que nenhum caso leva a outro objeto dela: `Inseriu(1,
    /// "leite")` é um valor que o nó guarda, e não outro nó.
    fn so_de_valores(&self, classe: &str) -> bool {
        let dela = |k: &str| k.rsplit_once('.').is_some_and(|(mae, _)| mae == classe);
        let mut casos = self.campos.keys().filter(|k| dela(k)).peekable();
        casos.peek().is_some() && !casos.any(|k| self.eh_no(k))
    }

    /// A classe do nó que o campo guarda, se o tipo dele é um nó.
    pub fn no_do_campo(&self, classe: &str, campo: &str) -> Option<String> {
        match self.tipo(classe, campo)? {
            TipoCampo::Classe(c) if self.eh_no(c) => Some(c.clone()),
            _ => None,
        }
    }

    fn todas_acima(&self, classe: &str) -> HashSet<String> {
        let mut fila = vec![classe.to_string()];
        let mut vistas = HashSet::new();
        while let Some(c) = fila.pop() {
            if !vistas.insert(c.clone()) {
                continue;
            }
            fila.extend(self.acima.get(&c).into_iter().flatten().cloned());
            if let Some((mae, _)) = c.rsplit_once('.') {
                if self.conhece(mae) {
                    fila.push(mae.to_string());
                }
            }
        }
        vistas
    }

    /// Um campo do tipo `outra` pode guardar outro objeto como o da
    /// `classe`? É a própria classe, uma de quem ela herda (ou interface que
    /// ela implementa) ou uma que herda dela.
    pub fn aparentadas(&self, classe: &str, outra: &str) -> bool {
        classe == outra
            || self.todas_acima(classe).contains(outra)
            || self.todas_acima(outra).contains(classe)
    }
}

fn normal(s: &str) -> String {
    sem_acentos(s).to_lowercase().replace(['_', ' '], "")
}

const PROXIMO: &[&str] = &[
    "proximo", "proxima", "prox", "next", "seguinte", "sucessor", "depois", "elo",
];
const ANTERIOR: &[&str] = &["anterior", "ant", "prev", "previous", "antecessor", "antes"];
/// Nomes que só querem dizer "o de trás" ao lado de outra ligação: sozinho,
/// `volta` pode ser o `proximo` de uma roda.
const PARA_TRAS: &[&str] = &["volta", "atras", "tras", "detras", "recua"];
const ESQUERDA: &[&str] = &[
    "esquerda",
    "esquerdo",
    "esq",
    "left",
    "filhoesquerdo",
    "filhoesquerda",
    "filhoesq",
    "noesquerdo",
    "noesq",
    "subesquerda",
    "menor",
    "menores",
    "sim",
];
const DIREITA: &[&str] = &[
    "direita",
    "direito",
    "dir",
    "right",
    "filhodireito",
    "filhodireita",
    "filhodir",
    "nodireito",
    "nodir",
    "subdireita",
    "maior",
    "maiores",
    "nao",
];
const PAI: &[&str] = &["pai", "parent", "acima", "chefe", "superior", "gerente"];
const VALOR: &[&str] = &[
    "valor",
    "dado",
    "info",
    "informacao",
    "conteudo",
    "item",
    "elemento",
    "chave",
    "val",
    "data",
    "key",
    "value",
    "nome",
    "rotulo",
    "letra",
    "numero",
    "texto",
    "titulo",
    "id",
];
/// Coleções de nós que são ligações de grafo, não filhos.
const VIZINHOS: &[&str] = &[
    "vizinhos",
    "adjacentes",
    "adjacencia",
    "adjacencias",
    "adj",
    "arestas",
    "ligacoes",
    "conexoes",
    "amigos",
    "neighbors",
    "rotas",
    "caminhos",
];

/// O que cada campo de um objeto que se liga a outros da mesma família faz.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Papeis {
    pub proximo: Option<String>,
    pub anterior: Option<String>,
    pub esquerda: Option<String>,
    pub direita: Option<String>,
    pub pai: Option<String>,
    /// Coleções (vetor, conjunto, dicionário) de objetos da família.
    pub filhos: Vec<String>,
    /// Ligações cujo nome não diz o papel.
    pub outras: Vec<String>,
    /// O campo mostrado dentro do nó.
    pub valor: Option<String>,
    pub rotulo: Option<String>,
}

impl Papeis {
    /// Os campos que guardam um objeto da família (sem as coleções).
    pub fn ligacoes(&self) -> impl Iterator<Item = &String> {
        [
            &self.proximo,
            &self.anterior,
            &self.esquerda,
            &self.direita,
            &self.pai,
        ]
        .into_iter()
        .flatten()
        .chain(&self.outras)
    }

    /// Um objeto com dados próprios que por acaso aponta para outro como ele
    /// (`Pessoa` com nome, idade e `amiga`): num nó de lista só um valor
    /// apareceria, então ele vai para um cartão com todos os campos. O nome
    /// da ligação ou do valor (`proximo`, `dado`) diz que é um nó.
    pub fn eh_ficha(&self, campos: usize) -> bool {
        const DE_NO: &[&str] = &["valor", "dado", "info", "conteudo", "item", "chave", "val"];
        let papeis = [
            &self.proximo,
            &self.anterior,
            &self.esquerda,
            &self.direita,
            &self.pai,
        ];
        self.filhos.is_empty()
            && !self.outras.is_empty()
            && papeis.iter().all(|p| p.is_none())
            && campos >= self.outras.len() + 2
            && !self
                .valor
                .as_deref()
                .is_some_and(|v| DE_NO.contains(&normal(v).as_str()))
    }

    /// Os mesmos papéis sem este campo, que é de outra estrutura.
    pub(super) fn sem(mut self, campo: &str) -> Papeis {
        for lugar in [
            &mut self.proximo,
            &mut self.anterior,
            &mut self.esquerda,
            &mut self.direita,
            &mut self.pai,
        ] {
            if lugar.as_deref() == Some(campo) {
                *lugar = None;
            }
        }
        self.outras.retain(|c| c != campo);
        self
    }

    pub fn eh_no(&self) -> bool {
        self.ligacoes().next().is_some() || !self.filhos.is_empty()
    }

    pub fn eh_ligacao(&self, campo: &str) -> bool {
        self.ligacoes().any(|c| c == campo) || self.filhos.iter().any(|c| c == campo)
    }
}

/// Os papéis dos campos do objeto. `dono` diz a classe de um valor, se ele
/// for um objeto; `forma` é a que o `@visualizar` ou os nomes deram.
pub fn papeis<'a>(
    classe: &str,
    campos: &'a [(crate::Txt, Visto)],
    classes: &Classes,
    forma: Option<&Visualizar>,
    caixa: impl Fn(&Visto) -> Option<&'a Caixa>,
) -> Papeis {
    let mut p = Papeis::default();
    let da_familia = |v: &Visto| matches!(caixa(v), Some(Caixa::Objeto { classe: c, .. }) if classes.aparentadas(classe, c));
    let mut simples = Vec::new();
    for (nome, v) in campos {
        let declarado = classes.tipo(classe, nome);
        let classe_da_familia =
            |t: &TipoCampo| matches!(t, TipoCampo::Classe(c) if classes.aparentadas(classe, c));
        let sabido = matches!(declarado, Some(TipoCampo::Classe(c)) if classes.conhece(c));
        let liga = declarado.is_some_and(classe_da_familia) || !sabido && da_familia(v);
        let muitos = match declarado {
            Some(TipoCampo::Vetor(t) | TipoCampo::Dicionario(t)) => {
                classe_da_familia(t)
                    || matches!(&**t, TipoCampo::Vetor(_)) && coleta(caixa(v), &da_familia)
            }
            _ => coleta(caixa(v), &da_familia),
        };
        if liga {
            let n = normal(nome);
            let tem = |xs: &[&str]| xs.contains(&n.as_str());
            let lugar = if tem(PROXIMO) {
                &mut p.proximo
            } else if tem(ANTERIOR) {
                &mut p.anterior
            } else if tem(ESQUERDA) {
                &mut p.esquerda
            } else if tem(DIREITA) {
                &mut p.direita
            } else if tem(PAI) {
                &mut p.pai
            } else {
                p.outras.push(nome.to_string());
                continue;
            };
            if lugar.is_none() {
                *lugar = Some(nome.to_string());
            } else {
                p.outras.push(nome.to_string());
            }
        } else if muitos {
            p.filhos.push(nome.to_string());
        } else {
            simples.push((nome.to_string(), v));
        }
    }
    // duas ligações, e o nome de uma diz que ela volta: a outra é a que segue
    let de_tras = p
        .outras
        .iter()
        .position(|n| PARA_TRAS.contains(&normal(n).as_str()));
    if let (Some(k), None, None, None) = (de_tras, &p.anterior, &p.esquerda, &p.direita) {
        match (p.proximo.is_some(), p.outras.len()) {
            (true, 1) => p.anterior = p.outras.pop(),
            (false, 2) => {
                p.anterior = Some(p.outras.remove(k));
                p.proximo = p.outras.pop();
            }
            _ => {}
        }
    }
    // o que a marca da classe diz vence
    if let Some(f) = forma.filter(|f| f.forma.nome == "nó" && !f.inferida) {
        let nomeado = |o: &str| {
            f.campo(o)
                .and_then(|c| campos.iter().find(|(n, _)| normal(n) == normal(c)))
                .map(|(n, _)| n.to_string())
        };
        for (o, lugar) in [
            ("proximo", &mut p.proximo),
            ("anterior", &mut p.anterior),
            ("esquerda", &mut p.esquerda),
            ("direita", &mut p.direita),
            ("valor", &mut p.valor),
            ("rotulo", &mut p.rotulo),
        ] {
            if let Some(c) = nomeado(o) {
                p.outras.retain(|x| *x != c);
                *lugar = Some(c);
            }
        }
    }
    if p.valor.is_none() {
        p.valor = VALOR
            .iter()
            .find_map(|a| simples.iter().find(|(n, _)| normal(n) == *a))
            .or_else(|| {
                // na falta de um nome conhecido, o primeiro que não é um lógico
                simples
                    .iter()
                    .find(|(_, v)| !matches!(v, Visto::Simples { tipo, .. } if *tipo == "lógico"))
            })
            .or_else(|| simples.first())
            .map(|(n, _)| n.clone());
    }
    p
}

/// Uma coleção com pelo menos um item, todos da família?
fn coleta(c: Option<&Caixa>, da_familia: &impl Fn(&Visto) -> bool) -> bool {
    match c {
        Some(Caixa::Vetor(xs) | Caixa::Conjunto(xs) | Caixa::Tupla(xs)) => {
            !xs.is_empty()
                && xs.iter().all(|x| {
                    da_familia(x) || matches!(x, Visto::Simples { tipo, .. } if *tipo == "nulo")
                })
                && xs.iter().any(da_familia)
        }
        Some(Caixa::Dicionario(xs)) => !xs.is_empty() && xs.iter().all(|(_, v)| da_familia(v)),
        _ => false,
    }
}

/// A forma de um grupo de nós ligados, com os campos que ela segue.
#[derive(Debug, Clone, PartialEq)]
pub enum FormaDosNos {
    /// Lista de saltos: cada nó guarda um vetor de próximos, um por andar.
    Andares {
        proximos: String,
    },
    Lista {
        proximo: String,
    },
    /// Correntes em fileiras, com uma segunda ligação que desce de uma para a
    /// outra: a lista de saltos feita de nós, a malha de nós.
    Correntes {
        proximo: String,
        abaixo: String,
    },
    ListaDupla {
        proximo: String,
        anterior: String,
    },
    Binaria {
        esquerda: String,
        direita: String,
    },
    /// Qualquer número de filhos, na ordem dos campos.
    Arvore,
    /// O nó aponta para o primeiro filho, e cada filho para o irmão seguinte.
    Irmaos {
        filho: String,
        irmao: String,
    },
    /// Nós com vizinhos: um grafo.
    Grafo,
    /// O desenho neutro: cada ligação com o nome do campo.
    Ligados,
}

/// Uma ligação de um nó a outro neste passo.
#[derive(Debug, Clone, PartialEq)]
pub struct Liga {
    pub de: u64,
    pub para: u64,
    /// Quem ela aponta foi criado depois de quem a tem.
    pub para_mais_novo: bool,
    pub campo: String,
}

/// A forma e de que campos ela veio, para dizer ao aluno (`ligada por
/// \`proximo\``).
///
/// `papeis` é o de cada classe de nó do grupo; `ligas`, todas as ligações.
pub fn forma_dos_nos(papeis: &[&Papeis], ligas: &[Liga]) -> (FormaDosNos, String) {
    let f = decidir(papeis, ligas);
    let mut campos: Vec<&str> = Vec::new();
    match &f {
        FormaDosNos::Lista { proximo } => campos.push(proximo),
        FormaDosNos::ListaDupla { proximo, anterior } => campos.extend([&**proximo, anterior]),
        FormaDosNos::Correntes { proximo, abaixo } => campos.extend([&**proximo, abaixo]),
        FormaDosNos::Irmaos { filho, irmao } => campos.extend([&**filho, irmao]),
        FormaDosNos::Binaria { esquerda, direita } => campos.extend([&**esquerda, direita]),
        _ => {
            for p in papeis {
                for c in p.ligacoes().chain(&p.filhos) {
                    if !campos.contains(&&**c) {
                        campos.push(c);
                    }
                }
            }
        }
    }
    let campos: Vec<String> = campos.iter().map(|c| format!("`{c}`")).collect();
    let porque = match campos.split_last() {
        None => String::new(),
        Some((u, [])) => format!("ligação por {u}"),
        Some((u, r)) => format!("ligação por {} e {u}", r.join(", ")),
    };
    (f, porque)
}

fn decidir(papeis: &[&Papeis], ligas: &[Liga]) -> FormaDosNos {
    use FormaDosNos::*;
    let campo = |f: &dyn Fn(&Papeis) -> Option<&String>| papeis.iter().find_map(|p| f(p)).cloned();
    let proximo = campo(&|p| p.proximo.as_ref());
    let anterior = campo(&|p| p.anterior.as_ref());
    let esquerda = campo(&|p| p.esquerda.as_ref());
    let direita = campo(&|p| p.direita.as_ref());
    let mut pai = campo(&|p| p.pai.as_ref());
    let mut outras: Vec<String> = Vec::new();
    let mut colecoes: Vec<String> = Vec::new();
    for p in papeis {
        for (de, para) in [(&p.outras, &mut outras), (&p.filhos, &mut colecoes)] {
            for c in de {
                if !para.contains(c) {
                    para.push(c.clone());
                }
            }
        }
    }
    let nomeadas = [&proximo, &anterior, &esquerda, &direita]
        .iter()
        .filter(|x| x.is_some())
        .count();
    if pai.is_none() && nomeadas + outras.len() + 2 * colecoes.len() > 2 {
        // um campo que sempre volta para quem aponta para o nó
        // (de todos os campos, é o que mais nós usam)
        let usam = |c: &str| ligas.iter().filter(|l| l.campo == c).count();
        let candidato = (0..outras.len())
            .filter(|&i| volta_ao_pai(&outras[i], ligas))
            .max_by_key(|&i| usam(&outras[i]));
        if let Some(i) = candidato {
            if outras
                .iter()
                .all(|o| *o == outras[i] || usam(o) < usam(&outras[i]))
            {
                pai = Some(outras.remove(i));
            }
        }
    }
    let volta = pai.as_deref().is_some_and(|p| volta_ao_pai(p, ligas));
    if nomeadas + colecoes.len() == 0 && outras.len() < 2 && !volta {
        // `pai` e `mae`, ou só `chefe`: não há descida de que ele seja a volta
        match (pai.take(), outras.is_empty()) {
            (Some(_), true) => return Ligados,
            (Some(p), false) => outras.insert(0, p),
            _ => {}
        }
    }
    let descem: Vec<&Liga> = ligas
        .iter()
        .filter(|l| pai.as_deref() != Some(&*l.campo))
        .collect();
    let so_desce = arvore(&descem);
    if !colecoes.is_empty() {
        let vizinhos = colecoes.iter().any(|c| VIZINHOS.contains(&&*normal(c)));
        return if so_desce && !vizinhos { Arvore } else { Grafo };
    }
    match (&proximo, &anterior, &esquerda, &direita) {
        (Some(p), None, None, None) if outras.is_empty() => return Lista { proximo: p.clone() },
        (Some(p), Some(a), None, None) if outras.is_empty() => {
            return ListaDupla {
                proximo: p.clone(),
                anterior: a.clone(),
            }
        }
        (None, None, Some(e), Some(d)) if outras.is_empty() => {
            return Binaria {
                esquerda: e.clone(),
                direita: d.clone(),
            }
        }
        _ => {}
    }
    let mut todas: Vec<String> = [proximo, esquerda, direita, anterior]
        .into_iter()
        .flatten()
        .collect();
    todas.extend(outras);
    match todas.as_slice() {
        // muitos apontando para o mesmo (todos para o chefe) não é uma lista
        [_] if muitos_no_mesmo(&descem) => Ligados,
        [a] => Lista { proximo: a.clone() },
        [a, b] if inversos(a, b, ligas) => {
            let (p, q) = para_frente(a, b, ligas);
            ListaDupla {
                proximo: p.clone(),
                anterior: q.clone(),
            }
        }
        [a, b] if so_desce && com_dois_filhos(&descem) => Binaria {
            esquerda: a.clone(),
            direita: b.clone(),
        },
        _ if so_desce && (papeis.len() > 1 || com_dois_filhos(&descem)) => Arvore,
        _ => Ligados,
    }
}

/// Um nó recebe uma ligação de cada campo, e as fileiras de um continuam em
/// ordem quando o outro desce de uma para a outra?
pub(super) fn muda_de_corrente(a: &str, b: &str, ligas: &[Liga]) -> bool {
    let chegam = |c: &str| -> HashSet<u64> {
        let daqui = ligas.iter().filter(|l| l.campo == c);
        daqui.map(|l| l.para).collect()
    };
    !chegam(a).is_disjoint(&chegam(b)) && em_correntes(a, b, ligas).is_some()
}

/// A fileira e a coluna de cada nó ligado: as ligações `anda` correm na
/// fileira, e as `desce` ficam na vertical. Nada quando os nós não formam isso.
pub(super) fn em_correntes(
    anda: &str,
    desce: &str,
    ligas: &[Liga],
) -> Option<HashMap<u64, (usize, usize)>> {
    // cada nó recebe no máximo uma de cada campo
    let mut vindas: HashSet<(&str, u64)> = HashSet::new();
    let mut nos: Vec<u64> = Vec::new();
    for l in ligas.iter().filter(|l| l.campo == anda || l.campo == desce) {
        if l.de == l.para || !vindas.insert((&l.campo, l.para)) {
            return None;
        }
        nos.extend([l.de, l.para]);
    }
    nos.sort_unstable();
    nos.dedup();
    // os nós que `junta` liga formam um grupo só, e `separa` leva de um grupo
    // para um que vem depois: o número é o do caminho mais comprido até ele
    let numerar = |junta: &str, separa: &str| -> Option<HashMap<u64, usize>> {
        let mut grupo: HashMap<u64, u64> = nos.iter().map(|n| (*n, *n)).collect();
        let vai: HashMap<u64, u64> = ligas
            .iter()
            .filter(|l| l.campo == junta)
            .map(|l| (l.de, l.para))
            .collect();
        let chegam: HashSet<u64> = vai.values().copied().collect();
        let mut postos = 0;
        for n in nos.iter().filter(|n| !chegam.contains(n)) {
            let mut x = Some(*n);
            while let Some(id) = x {
                grupo.insert(id, *n);
                postos += 1;
                x = vai.get(&id).copied();
            }
        }
        if postos < nos.len() {
            return None;
        }
        let passa: Vec<(u64, u64)> = ligas
            .iter()
            .filter(|l| l.campo == separa)
            .map(|l| (grupo[&l.de], grupo[&l.para]))
            .collect();
        let mut espera: HashMap<u64, usize> = HashMap::new();
        let mut saem: HashMap<u64, Vec<u64>> = HashMap::new();
        for (de, para) in &passa {
            *espera.entry(*para).or_default() += 1;
            saem.entry(*de).or_default().push(*para);
        }
        let mut lugar: HashMap<u64, usize> = HashMap::new();
        let comecos = nos
            .iter()
            .filter(|n| grupo[n] == **n && !espera.contains_key(n));
        let mut fila: Vec<u64> = comecos.copied().collect();
        let mut prontos = 0;
        while let Some(g) = fila.pop() {
            prontos += 1;
            let k = *lugar.entry(g).or_default();
            for para in saem.get(&g).into_iter().flatten() {
                let q = lugar.entry(*para).or_default();
                *q = (*q).max(k + 1);
                let e = espera.get_mut(para)?;
                *e -= 1;
                if *e == 0 {
                    fila.push(*para);
                }
            }
        }
        let grupos: HashSet<u64> = grupo.values().copied().collect();
        (prontos == grupos.len()).then(|| nos.iter().map(|n| (*n, lugar[&grupo[n]])).collect())
    };
    let fileira = numerar(anda, desce)?;
    let coluna = numerar(desce, anda)?;
    Some(nos.iter().map(|n| (*n, (fileira[n], coluna[n]))).collect())
}

/// Três ou mais nós apontam para um só, ou isso acontece em mais de um lugar?
/// Ao tirar um nó de uma lista, dois apontam para o mesmo por um instante.
fn muitos_no_mesmo(ligas: &[&Liga]) -> bool {
    let mut n: HashMap<u64, usize> = HashMap::new();
    for l in ligas {
        *n.entry(l.para).or_default() += 1;
    }
    n.values().any(|&k| k > 2) || n.values().filter(|&&k| k > 1).count() > 1
}

/// Cada nó tem no máximo uma ligação chegando, e nenhuma dá a volta?
fn arvore(ligas: &[&Liga]) -> bool {
    let mut pai: HashMap<u64, u64> = HashMap::new();
    for l in ligas {
        if l.de == l.para || pai.insert(l.para, l.de).is_some() {
            return false;
        }
    }
    for &no in pai.keys() {
        let mut x = no;
        for _ in 0..=pai.len() {
            match pai.get(&x) {
                Some(&p) if p == no => return false,
                Some(&p) => x = p,
                None => break,
            }
        }
    }
    true
}

fn com_dois_filhos(ligas: &[&Liga]) -> bool {
    let mut n: HashMap<u64, usize> = HashMap::new();
    for l in ligas {
        *n.entry(l.de).or_default() += 1;
    }
    n.values().any(|&k| k >= 2)
}

/// Dois campos que o nome diz que são ida e volta, mas que os dados mostram que
/// são os dois lados de uma árvore: ninguém volta, e alguém leva a dois.
pub(super) fn abre_em_dois(a: &str, b: &str, ligas: &[Liga]) -> bool {
    let todas: Vec<&Liga> = ligas.iter().collect();
    !inversos(a, b, ligas) && arvore(&todas) && com_dois_filhos(&todas)
}

/// `a` e `b` são ida e volta: existe um par, e nenhum caso em contrário.
fn inversos(a: &str, b: &str, ligas: &[Liga]) -> bool {
    let por: HashSet<(u64, u64, &str)> = ligas.iter().map(|l| (l.de, l.para, &*l.campo)).collect();
    ligas
        .iter()
        .filter(|l| l.campo == a)
        .any(|l| l.de != l.para && por.contains(&(l.para, l.de, b)))
}

/// Toda ligação de um dos dois campos tem a volta pelo outro, e há mais de uma?
pub(super) fn so_voltam(a: &str, b: &str, ligas: &[Liga]) -> bool {
    let por: HashSet<(u64, u64, &str)> = ligas.iter().map(|l| (l.de, l.para, &*l.campo)).collect();
    let outro = |c: &str| if c == a { b } else { a };
    ligas.len() > 1
        && ligas
            .iter()
            .all(|l| l.de != l.para && por.contains(&(l.para, l.de, outro(&l.campo))))
}

/// Um nó a que outro leva vai a um terceiro que não volta para ele: numa fila,
/// só no meio de uma troca. Aquele a que ninguém leva é o que saiu dela.
pub(super) fn vai_sem_volta(a: &str, b: &str, ligas: &[Liga]) -> bool {
    let por: HashSet<(u64, u64, &str)> = ligas.iter().map(|l| (l.de, l.para, &*l.campo)).collect();
    let chegam: HashSet<u64> = ligas.iter().map(|l| l.para).collect();
    let outro = |c: &str| if c == a { b } else { a };
    ligas
        .iter()
        .any(|l| chegam.contains(&l.de) && !por.contains(&(l.para, l.de, outro(&l.campo))))
}

/// Dos dois campos de uma lista dupla, qual anda para a frente: o que leva do
/// nó mais antigo ao mais novo na maior parte das ligações.
pub(super) fn para_frente<'a>(
    a: &'a String,
    b: &'a String,
    ligas: &[Liga],
) -> (&'a String, &'a String) {
    let sobe = |c: &str| {
        ligas
            .iter()
            .filter(|l| l.campo == c)
            .map(|l| if l.para_mais_novo { 1i64 } else { -1 })
            .sum::<i64>()
    };
    if sobe(b) > sobe(a) {
        (b, a)
    } else {
        (a, b)
    }
}

/// O campo só aponta para quem aponta para o nó por outro campo?
fn volta_ao_pai(campo: &str, ligas: &[Liga]) -> bool {
    let mut algum = false;
    for l in ligas.iter().filter(|l| l.campo == campo) {
        let mut chegam = ligas
            .iter()
            .filter(|x| x.campo != campo && x.para == l.de)
            .peekable();
        // o nó novo já sabe quem é o pai, que ainda não o guardou
        if chegam.peek().is_none() {
            continue;
        }
        algum = true;
        if !chegam.any(|x| x.de == l.para) {
            return false;
        }
    }
    algum
}

#[cfg(test)]
mod testes {
    use super::*;

    fn liga(de: u64, campo: &str, para: u64) -> Liga {
        Liga {
            de,
            para,
            para_mais_novo: para > de,
            campo: campo.into(),
        }
    }

    fn dois(a: &str, b: &str) -> Papeis {
        Papeis {
            outras: vec![a.into(), b.into()],
            ..Default::default()
        }
    }

    #[test]
    fn uma_ligacao_de_qualquer_nome_e_uma_lista() {
        let p = Papeis {
            outras: vec!["vagao".into()],
            ..Default::default()
        };
        let (f, porque) = forma_dos_nos(&[&p], &[]);
        assert_eq!(
            f,
            FormaDosNos::Lista {
                proximo: "vagao".into()
            }
        );
        assert!(porque.contains("vagao"));
    }

    #[test]
    fn duas_ligacoes_sem_nome_conhecido_sao_decididas_pelos_dados() {
        let p = dois("a", "b");
        // ida e volta
        let (f, _) = forma_dos_nos(&[&p], &[liga(1, "a", 2), liga(2, "b", 1), liga(2, "a", 3)]);
        assert_eq!(
            f,
            FormaDosNos::ListaDupla {
                proximo: "a".into(),
                anterior: "b".into()
            }
        );
        // dois filhos, ninguém volta
        let (f, _) = forma_dos_nos(&[&p], &[liga(1, "a", 2), liga(1, "b", 3)]);
        assert!(matches!(f, FormaDosNos::Binaria { .. }));
        // pode ser qualquer coisa: o desenho neutro
        let (f, _) = forma_dos_nos(&[&p], &[liga(1, "a", 2)]);
        assert_eq!(f, FormaDosNos::Ligados);
        // dois caminhos até o mesmo nó
        let (f, _) = forma_dos_nos(&[&p], &[liga(1, "a", 2), liga(1, "b", 3), liga(2, "a", 3)]);
        assert_eq!(f, FormaDosNos::Ligados);
    }

    #[test]
    fn duas_correntes_ficam_em_fileiras_com_quem_desce_na_mesma_coluna() {
        // 1 -> 3 em cima; 11 -> 12 -> 13 embaixo
        let ls = [
            liga(1, "vai", 3),
            liga(1, "cai", 11),
            liga(3, "cai", 13),
            liga(11, "vai", 12),
            liga(12, "vai", 13),
        ];
        assert!(muda_de_corrente("vai", "cai", &ls));
        let p = em_correntes("vai", "cai", &ls).unwrap();
        assert_eq!((p[&1], p[&3]), ((0, 0), (0, 2)));
        assert_eq!((p[&11], p[&12], p[&13]), ((1, 0), (1, 1), (1, 2)));
        // quem desce trocado de ordem não forma fileiras
        let ls = [
            liga(1, "vai", 3),
            liga(1, "cai", 13),
            liga(3, "cai", 11),
            liga(11, "vai", 12),
            liga(12, "vai", 13),
        ];
        assert!(!muda_de_corrente("vai", "cai", &ls));
    }

    #[test]
    fn dois_lados_que_ninguem_volta_sao_uma_arvore() {
        assert!(abre_em_dois(
            "antes",
            "depois",
            &[liga(1, "antes", 2), liga(1, "depois", 3)]
        ));
        let volta = [
            liga(1, "depois", 2),
            liga(2, "antes", 1),
            liga(2, "depois", 3),
        ];
        assert!(!abre_em_dois("antes", "depois", &volta));
    }

    #[test]
    fn muitos_com_o_mesmo_chefe_nao_e_lista() {
        let p = Papeis {
            outras: vec!["lider".into()],
            ..Default::default()
        };
        let ls = [
            liga(2, "lider", 1),
            liga(3, "lider", 1),
            liga(4, "lider", 1),
        ];
        assert_eq!(forma_dos_nos(&[&p], &ls).0, FormaDosNos::Ligados);
        // dois no mesmo é só um nó saindo da lista
        assert!(matches!(
            forma_dos_nos(&[&p], &ls[..2]).0,
            FormaDosNos::Lista { .. }
        ));
    }

    #[test]
    fn arvore_com_ligacao_para_o_pai() {
        let p = Papeis {
            outras: vec!["x".into(), "y".into(), "sobe".into()],
            ..Default::default()
        };
        let (f, _) = forma_dos_nos(
            &[&p],
            &[
                liga(1, "x", 2),
                liga(1, "y", 3),
                liga(2, "sobe", 1),
                liga(3, "sobe", 1),
            ],
        );
        assert_eq!(
            f,
            FormaDosNos::Binaria {
                esquerda: "x".into(),
                direita: "y".into()
            }
        );
    }

    #[test]
    fn familia_por_heranca_e_por_variante() {
        let mut c = Classes::default();
        c.declarar("Componente", vec![], vec![]);
        c.declarar("Pasta", vec!["Componente".into()], vec![]);
        c.declarar("Arquivo", vec!["Componente".into()], vec![]);
        c.declarar("Expr", vec![], vec![]);
        c.declarar("Pessoa", vec![], vec![]);
        assert!(c.aparentadas("Pasta", "Componente"));
        assert!(!c.aparentadas("Pasta", "Arquivo"));
        assert!(c.aparentadas("Expr.Soma", "Expr"));
        assert!(!c.aparentadas("Pessoa", "Pasta"));
    }
}
