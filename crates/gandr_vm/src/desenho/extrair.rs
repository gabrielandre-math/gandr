//! Do retrato ao desenho: lê as caixas do montão conforme a forma do
//! `@visualizar` (os nomes dos campos vêm das opções) e marca os destaques.
//! Estruturas com ciclos (lista circular, grafos) não travam: cada nó é
//! visitado uma vez e o tamanho desenhado tem limite.

use crate::Txt;
use std::collections::{BTreeSet, HashMap};

use gandr_diagnosticos::sem_acentos;
use gandr_diagnosticos::visualizar::Visualizar;

use super::reconhecer::Classes;
use super::{mapa_montao, Aresta, Arvore, CorNo, Corpo, Desenho, Elemento, No, Usado};
use crate::{Caixa, Retrato, UsosVistos, Visto};

/// Máximo de itens de um vetor, nós de uma lista ou árvore e vértices de um
/// grafo; o que passa vira um elemento de reticências.
pub const MAXIMO: usize = 100;

/// Os desenhos de todos os objetos do retrato marcados com `@visualizar`,
/// em ordem de número.
pub fn desenhos_do_retrato(r: &Retrato) -> Vec<Desenho> {
    if r.visualizar.is_empty() {
        return Vec::new();
    }
    let mut v = Vec::new();
    for (id, c) in &r.montao {
        if let Caixa::Objeto { classe, .. } = &**c {
            let marcada = r
                .visualizar
                .iter()
                .any(|(n, f)| n == classe && f.forma.nome != "nó");
            if marcada {
                if let Some(d) = desenho_do_objeto(r, *id) {
                    v.push(d);
                }
            }
        }
    }
    v
}

/// O desenho do objeto `id` do retrato (uma estrutura marcada, um vetor, uma
/// tupla, um conjunto ou um dicionário).
pub fn desenho_do_objeto(r: &Retrato, id: u64) -> Option<Desenho> {
    let mut ctx = Ctx::novo(r);
    ctx.destacar(r, id);
    ctx.desenho(id)
}

impl<'a> Ctx<'a> {
    pub(super) fn novo(r: &'a Retrato) -> Ctx<'a> {
        Ctx {
            montao: mapa_montao(r),
            ninguem: r.classes.indicios.ninguem_no_retrato(r),
            idades: &r.idades,
            formas: r.visualizar.iter().map(|(n, f)| (&**n, &**f)).collect(),
            classes: &r.classes,
            usos: None,
            no_ar: None,
            cena: false,
            papeis_da_classe: Default::default(),
            campos_chave: Default::default(),
            associacoes: Default::default(),
            legenda: Vec::new(),
            destaques: Vec::new(),
        }
    }

    /// Troca os destaques pelos de `destacar` da estrutura `id`.
    pub(super) fn destacar(&mut self, r: &Retrato, id: u64) {
        self.legenda.clear();
        self.destaques.clear();
        for (e, rotulo, v) in &r.destaques {
            if *e != id {
                continue;
            }
            // Um rótulo sem nada para destacar (nulo, vetor vazio) fica de fora,
            // até da legenda.
            let valores: Vec<Visto> = match v {
                Visto::Simples { tipo, .. } if *tipo == "nulo" => Vec::new(),
                Visto::Ref(x) => match self.montao.get(x) {
                    Some(Caixa::Vetor(xs)) | Some(Caixa::Conjunto(xs)) => xs.clone(),
                    _ => vec![v.clone()],
                },
                _ => vec![v.clone()],
            };
            if valores.is_empty() {
                continue;
            }
            let i = match self.legenda.iter().position(|x| x == rotulo) {
                Some(i) => i,
                None => {
                    self.legenda.push(rotulo.clone());
                    self.legenda.len() - 1
                }
            };
            self.destaques
                .extend(valores.into_iter().map(|item| (i, item)));
        }
    }

    pub(super) fn desenho(&self, id: u64) -> Option<Desenho> {
        let ctx = self;
        let caixa = *ctx.montao.get(&id)?;
        let mut inferida = false;
        let (forma, titulo, corpo) = match caixa {
            Caixa::Objeto { classe, .. } => {
                let f = *ctx.formas.get(&**classe)?;
                inferida = f.inferida;
                let corpo = ctx.corpo_da_forma(f, caixa)?;
                (f.forma.nome, format!("{classe} #{id}"), corpo)
            }
            Caixa::Vetor(xs) => {
                let matriz = !xs.is_empty()
                    && xs.iter().all(|x| match x {
                        Visto::Ref(i) => matches!(ctx.montao.get(i), Some(Caixa::Vetor(_))),
                        _ => false,
                    });
                if matriz {
                    (
                        "matriz",
                        format!("matriz #{id}"),
                        Corpo::Matriz(ctx.linhas(xs)),
                    )
                } else {
                    (
                        "vetor",
                        format!("vetor #{id}"),
                        Corpo::Vetor {
                            itens: ctx.itens_de(xs, true),
                            indices: true,
                        },
                    )
                }
            }
            Caixa::Tupla(xs) => (
                "tupla",
                format!("tupla #{id}"),
                Corpo::Vetor {
                    itens: ctx.itens_de(xs, true),
                    indices: true,
                },
            ),
            Caixa::Conjunto(xs) => (
                "conjunto",
                format!("conjunto #{id}"),
                Corpo::Vetor {
                    itens: ctx.itens_de(xs, false),
                    indices: false,
                },
            ),
            Caixa::Dicionario(xs) => (
                "dicionário",
                format!("dicionário #{id}"),
                Corpo::Tabela(ctx.pares(xs)),
            ),
            Caixa::Funcao(_) | Caixa::Nativo(_) => return None,
        };
        Some(Desenho {
            forma,
            titulo,
            id: Some(id),
            inferida,
            corpo,
            legenda: ctx.legenda.clone(),
            porque: String::new(),
            campos: Vec::new(),
            pintura: Default::default(),
        })
    }
}

pub(super) struct Ctx<'a> {
    pub(super) montao: HashMap<u64, &'a Caixa>,
    /// O nó que o programa usa no lugar do nulo (`x != NADA`).
    pub(super) ninguem: HashMap<u64, String>,
    /// Em que ordem os objetos foram criados, por identificador.
    pub(super) idades: &'a [(u64, u64)],
    pub(super) formas: HashMap<&'a str, &'a Visualizar>,
    pub(super) classes: &'a Classes,
    /// O que o passo leu e escreveu, só no painel do passo a passo.
    pub(super) usos: Option<&'a UsosVistos>,
    /// Os nós que nenhuma variável segura ainda, no Assistir.
    pub(super) no_ar: Option<&'a crate::NoAr>,
    /// Para o modo de assistir, que mostra no nó o que o programa decide por ele.
    pub(super) cena: bool,
    /// Os papéis dos campos, um por classe (numa lista de 50 mil nós, a conta
    /// é a mesma para todos).
    pub(super) papeis_da_classe: super::ligados::PapeisDaClasse<'a>,
    /// Por classe, o campo que repete a chave do dicionário que guarda o
    /// objeto: `mapa[chave] = novo Entrada(chave, valor)`.
    pub(super) campos_chave: std::cell::OnceCell<HashMap<&'a str, &'a str>>,
    /// Os objetos desta classe, na lista de um da outra, são ligações dele?
    pub(super) associacoes: std::cell::RefCell<HashMap<(String, String), bool>>,
    pub(super) legenda: Vec<Txt>,
    /// Valores destacados (vetores já abertos), com o índice do rótulo.
    destaques: Vec<(usize, Visto)>,
}

/// Um texto curto: até 16 caracteres, com reticências.
fn curto(s: String) -> String {
    if s.chars().count() <= 16 {
        return s;
    }
    let mut t: String = s.chars().take(15).collect();
    t.push('…');
    t
}

/// Rótulos de vértices e de nós de árvore dispensam as aspas dos textos.
pub(super) fn sem_aspas(t: &str) -> String {
    match t.strip_prefix('"').and_then(|x| x.strip_suffix('"')) {
        Some(x) if !x.is_empty() && !x.contains('"') => x.to_string(),
        _ => t.to_string(),
    }
}

pub(super) fn normal(s: &str) -> String {
    sem_acentos(s).to_lowercase().replace('_', "")
}

/// Os nomes comuns dos inteiros que uma pilha ou uma fila guarda ao lado do
/// vetor.
const TOPO: &[&str] = &[
    "topo",
    "top",
    "cume",
    "indicetopo",
    "postopo",
    "indicedotopo",
    "ultimo",
];
const QUANTOS: &[&str] = &[
    "quantidade",
    "tamanho",
    "qtd",
    "qtde",
    "quantos",
    "total",
    "size",
    "count",
    "length",
    "n",
];
const CAPACIDADE: &[&str] = &["capacidade", "maximo", "max", "capacity", "limite", "cap"];
const COMECO: &[&str] = &[
    "inicio", "frente", "comeco", "primeiro", "head", "front", "cabeca", "ini", "first", "start",
];
const FIM: &[&str] = &[
    "fim", "tras", "final", "ultimo", "tail", "rear", "back", "cauda", "last", "end", "traseira",
];

/// O trecho `[de, até)` de um vetor de `n` itens em volta da posição `i`.
fn perto_de(i: i64, antes: i64, depois: i64, n: usize) -> (usize, usize) {
    let n = n as i64;
    let de = (i - antes).clamp(0, n);
    let ate = (i + depois + 1).clamp(de, n);
    (de as usize, ate as usize)
}

pub(super) fn inteiro(v: &Visto) -> Option<i64> {
    match v {
        Visto::Simples { texto, tipo } if *tipo == "inteiro" => texto.parse().ok(),
        _ => None,
    }
}

pub(super) fn reticencias(sobra: usize) -> Elemento {
    Elemento {
        texto: format!("… +{sobra}"),
        resto: true,
        ..Default::default()
    }
}

impl<'a> Ctx<'a> {
    pub(super) fn caixa(&self, v: &Visto) -> Option<&'a Caixa> {
        match v {
            Visto::Ref(id) => self.montao.get(id).copied(),
            _ => None,
        }
    }

    /// O valor em poucas letras (`3`, `"ana"`, `[1, 2]`, `Ponto #4`).
    pub(super) fn resumo(&self, v: &Visto) -> String {
        curto(self.resumo_em(v, 0))
    }

    fn resumo_em(&self, v: &Visto, nivel: usize) -> String {
        let id = match v {
            Visto::Simples { texto, .. } => return texto.clone(),
            Visto::Ref(id) => *id,
        };
        let Some(c) = self.montao.get(&id) else {
            return format!("#{id}");
        };
        // no painel, o objeto diz quem é (`Aluno "Ana"`) em vez do número
        if self.usos.is_some() && matches!(c, Caixa::Objeto { .. }) {
            return self.em_casa(v);
        }
        if nivel > 0 {
            return match c {
                Caixa::Objeto { classe, .. } => format!("{classe} #{id}"),
                _ => "…".into(),
            };
        }
        let lista = |xs: &[Visto]| {
            let mut p: Vec<String> = xs
                .iter()
                .take(4)
                .map(|x| self.resumo_em(x, nivel + 1))
                .collect();
            if xs.len() > 4 {
                p.push("…".into());
            }
            p.join(", ")
        };
        match c {
            Caixa::Vetor(xs) => format!("[{}]", lista(xs)),
            Caixa::Tupla(xs) => format!("({})", lista(xs)),
            Caixa::Conjunto(xs) => format!("{{{}}}", lista(xs)),
            Caixa::Dicionario(xs) => format!(
                "{{{}}}",
                xs.iter()
                    .take(3)
                    .map(|(k, v)| format!(
                        "{}: {}",
                        self.resumo_em(k, nivel + 1),
                        self.resumo_em(v, nivel + 1)
                    ))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Caixa::Objeto { classe, .. } => format!("{classe} #{id}"),
            Caixa::Funcao(n) => format!("função {n}"),
            Caixa::Nativo(n) => n.curto(),
        }
    }

    /// Campo de um objeto pelo nome (sem diferença de acento, se o nome exato faltar).
    pub(super) fn campo(&self, c: &'a Caixa, nome: &str) -> Option<&'a Visto> {
        let Caixa::Objeto { campos, .. } = c else {
            return None;
        };
        if let Some((_, v)) = campos.iter().find(|(n, _)| &**n == nome) {
            return Some(v);
        }
        let alvo = sem_acentos(nome);
        campos
            .iter()
            .find(|(n, _)| sem_acentos(n) == alvo)
            .map(|(_, v)| v)
    }

    fn tem_campo(&self, c: &Caixa, nome: &str) -> bool {
        let Caixa::Objeto { campos, .. } = c else {
            return false;
        };
        let alvo = sem_acentos(nome);
        campos.iter().any(|(n, _)| sem_acentos(n) == alvo)
    }

    /// Nome do campo do nó para a opção: o da estrutura; se ela usa o
    /// padrão e a classe do nó tem `@visualizar(como: "nó", ...)`, o do nó.
    pub(super) fn nome_no(&self, f: &Visualizar, no: &Caixa, opcao: &str) -> Option<String> {
        let da_estrutura = f.campo(opcao).map(str::to_string);
        let padrao = f
            .forma
            .opcao(opcao)
            .map(|o| o.padrao)
            .filter(|p| !p.is_empty());
        let usa_padrao = da_estrutura.as_deref() == padrao;
        if usa_padrao {
            if let Caixa::Objeto { classe, .. } = no {
                if let Some(fn_) = self.formas.get(&**classe) {
                    if fn_.forma.nome == "nó" {
                        if let Some(c) = fn_.campo(opcao) {
                            return Some(c.to_string());
                        }
                    }
                }
            }
        }
        da_estrutura
    }

    // ----- destaques -----------------------------------------------------------------

    fn marcas_indice(&self, i: usize) -> Vec<usize> {
        self.destaques
            .iter()
            .filter(|(_, v)| inteiro(v) == Some(i as i64))
            .map(|(m, _)| *m)
            .collect()
    }

    fn marcas_ref(&self, id: u64) -> Vec<usize> {
        self.destaques
            .iter()
            .filter(|(_, v)| *v == Visto::Ref(id))
            .map(|(m, _)| *m)
            .collect()
    }

    /// Destaques pelo valor: o mesmo texto (`7`, `"A"`) ou a mesma seta.
    fn marcas_valor(&self, v: &Visto, inteiros: bool) -> Vec<usize> {
        let texto = self.resumo(v);
        self.destaques
            .iter()
            .filter(|(_, d)| match d {
                Visto::Ref(_) => d == v,
                Visto::Simples { tipo, .. } => {
                    (inteiros || *tipo != "inteiro") && self.resumo(d) == texto
                }
            })
            .map(|(m, _)| *m)
            .collect()
    }

    fn juntar(a: &mut Vec<usize>, b: Vec<usize>) {
        for x in b {
            if !a.contains(&x) {
                a.push(x);
            }
        }
        a.sort_unstable();
    }

    // ----- sequências ----------------------------------------------------------------

    /// Itens de um vetor. Com `indices`, um inteiro destacado é uma posição.
    fn itens_de(&self, xs: &[Visto], indices: bool) -> Vec<Elemento> {
        let mut v = Vec::new();
        for (i, x) in xs.iter().enumerate() {
            if i == MAXIMO - 1 && xs.len() > MAXIMO {
                v.push(reticencias(xs.len() - i));
                break;
            }
            v.push(self.item(i, x, indices));
        }
        v
    }

    /// O item da posição `i` de um vetor.
    pub(super) fn item(&self, i: usize, x: &Visto, indices: bool) -> Elemento {
        let mut marcas = if indices {
            self.marcas_indice(i)
        } else {
            Vec::new()
        };
        Self::juntar(&mut marcas, self.marcas_valor(x, !indices));
        Elemento {
            texto: self.resumo(x),
            marcas,
            // só objetos de classe guardam o número entre uma reexecução
            // e outra; tuplas e vetores dentro do vetor vão pelo valor
            id: match x {
                Visto::Ref(id) if matches!(self.caixa(x), Some(Caixa::Objeto { .. })) => Some(*id),
                _ => None,
            },
            ..Default::default()
        }
    }

    fn itens(&self, v: Option<&Visto>, indices: bool) -> Vec<Elemento> {
        let mut itens = match v.and_then(|v| self.caixa(v)) {
            Some(Caixa::Vetor(xs)) | Some(Caixa::Tupla(xs)) => self.itens_de(xs, indices),
            _ => Vec::new(),
        };
        if let Some(Visto::Ref(id)) = v {
            self.vestir(*id, &mut itens);
        }
        itens
    }

    /// Põe nos itens do vetor `id` o que o passo fez com cada casa e as
    /// variáveis que dizem uma posição dele.
    pub(super) fn vestir(&self, id: u64, itens: &mut [Elemento]) {
        let Some(u) = self.usos else { return };
        if let Some(m) = u.casas.get(&id) {
            for (casas, uso) in [
                (&m.passadas, Usado::Passada),
                (&m.lidas, Usado::Lida),
                (&m.escritas, Usado::Escrita),
            ] {
                for &i in casas {
                    if let Some(e) = itens.get_mut(i).filter(|e| !e.resto) {
                        e.uso = e.uso.max(uso);
                    }
                }
            }
        }
        for a in u.apontados.iter().filter(|a| a.estrutura == id) {
            let i = usize::try_from(a.valor).ok();
            if let Some(e) = i.and_then(|i| itens.get_mut(i)).filter(|e| !e.resto) {
                if !e.nomes.contains(&a.nome) {
                    e.nomes.push(a.nome.clone());
                }
            }
        }
    }

    fn linhas(&self, xs: &[Visto]) -> Vec<Vec<Elemento>> {
        let mut linhas = Vec::new();
        for (i, x) in xs.iter().enumerate().take(MAXIMO) {
            let itens = match self.caixa(x) {
                Some(Caixa::Vetor(ys)) | Some(Caixa::Tupla(ys)) => ys.clone(),
                _ => Vec::new(),
            };
            let mut linha = Vec::new();
            for (j, y) in itens.iter().enumerate().take(MAXIMO) {
                let mut marcas: Vec<usize> = self
                    .destaques
                    .iter()
                    .filter(|(_, d)| self.par_de_inteiros(d) == Some((i as i64, j as i64)))
                    .map(|(m, _)| *m)
                    .collect();
                Self::juntar(&mut marcas, self.marcas_valor(y, false));
                linha.push(Elemento {
                    texto: self.resumo(y),
                    marcas,
                    ..Default::default()
                });
            }
            linhas.push(linha);
        }
        linhas
    }

    fn par_de_inteiros(&self, v: &Visto) -> Option<(i64, i64)> {
        match self.caixa(v)? {
            Caixa::Tupla(xs) if xs.len() == 2 => Some((inteiro(&xs[0])?, inteiro(&xs[1])?)),
            _ => None,
        }
    }

    fn pares(&self, xs: &[(Visto, Visto)]) -> Vec<(Elemento, Elemento)> {
        xs.iter()
            .take(MAXIMO)
            .map(|(k, v)| {
                let marcas = self.marcas_valor(k, true);
                (
                    Elemento {
                        texto: self.resumo(k),
                        marcas: marcas.clone(),
                        ..Default::default()
                    },
                    Elemento {
                        texto: self.resumo(v),
                        marcas,
                        ..Default::default()
                    },
                )
            })
            .collect()
    }

    // ----- formas --------------------------------------------------------------------

    fn corpo_da_forma(&self, f: &Visualizar, c: &'a Caixa) -> Option<Corpo> {
        let campo = |opcao: &str| f.campo(opcao).and_then(|n| self.campo(c, n));
        if self.usos.is_some() {
            if let Some(corpo) = self.corpo_do_passo(f, c, campo("itens")) {
                return Some(corpo);
            }
        }
        Some(match f.forma.nome {
            "pilha" => Corpo::Pilha(self.itens(campo("itens"), true)),
            "fila" => Corpo::Fila {
                itens: self.itens(campo("itens"), true),
                deque: false,
            },
            "deque" => Corpo::Fila {
                itens: self.itens(campo("itens"), true),
                deque: true,
            },
            "fila_circular" => {
                let numero = |o: &str| campo(o).and_then(inteiro).unwrap_or(0).max(0) as usize;
                Corpo::FilaCircular {
                    itens: self.itens(campo("itens"), true),
                    inicio: numero("inicio"),
                    quantidade: numero("quantidade"),
                }
            }
            "heap" => Corpo::Heap(self.itens(campo("itens"), true)),
            "lista" | "lista_dupla" => self.lista(f, c),
            "árvore" => Corpo::Arvore(self.arvore(f, campo("raiz"))),
            "tabela_hash" => Corpo::Hash(self.baldes(campo("baldes"))),
            "grafo" => self.grafo(campo("adjacencia"), campo("dirigido")),
            "união_busca" => {
                let pai: Vec<i64> = match campo("pai").and_then(|v| self.caixa(v)) {
                    Some(Caixa::Vetor(xs)) => xs
                        .iter()
                        .take(MAXIMO)
                        .map(|x| inteiro(x).unwrap_or(-1))
                        .collect(),
                    _ => Vec::new(),
                };
                let itens = (0..pai.len())
                    .map(|i| Elemento {
                        texto: i.to_string(),
                        marcas: self.marcas_indice(i),
                        ..Default::default()
                    })
                    .collect();
                Corpo::UniaoBusca {
                    pai,
                    itens,
                    nome: "pai".into(),
                }
            }
            "matriz" => match campo("dados").and_then(|v| self.caixa(v)) {
                Some(Caixa::Vetor(xs)) => Corpo::Matriz(self.linhas(xs)),
                _ => Corpo::Matriz(Vec::new()),
            },
            _ => return None,
        })
    }

    // ----- pilha, fila e heap no passo a passo -----------------------------------------

    /// A pilha, a fila, o deque e o heap no painel: só a parte em uso de uma
    /// estrutura grande, e os lugares do vetor quando a classe guarda em
    /// inteiros onde ela começa, onde termina ou quantos tem.
    fn corpo_do_passo(&self, f: &Visualizar, c: &'a Caixa, itens: Option<&Visto>) -> Option<Corpo> {
        let Some(Visto::Ref(id)) = itens else {
            return None;
        };
        let Some(Caixa::Vetor(xs)) = self.montao.get(id).copied() else {
            return None;
        };
        let Caixa::Objeto { classe, campos } = c else {
            return None;
        };
        let n = xs.len();
        let campo_inteiro = |nomes: &[&str]| -> Option<(&Txt, i64)> {
            nomes.iter().find_map(|a| {
                campos
                    .iter()
                    .find(|(c, _)| normal(c) == *a)
                    .and_then(|(c, v)| inteiro(v).map(|v| (c, v)))
            })
        };
        let em_uso = self.em_uso(*id);
        let conta = campo_inteiro(QUANTOS).map(|(_, q)| q);
        let fixo = campo_inteiro(CAPACIDADE).is_some() || conta.is_some_and(|q| q != n as i64);
        // um rótulo do campo na posição que ele diz, sem repetir o que o
        // código já mostrou que é índice deste vetor
        let nomear = |itens: &mut [Elemento], nome: &str, i: i64| {
            let achado = itens
                .iter_mut()
                .find(|e| !e.resto && e.indice.map(|x| x as i64) == Some(i));
            if let Some(e) = achado {
                if !e.nomes.iter().any(|x| **x == *nome) {
                    e.nomes.insert(0, Txt::from(nome));
                }
            }
        };
        match f.forma.nome {
            "pilha" => {
                let topo = campo_inteiro(TOPO);
                // `itens[topo] = x; topo++`: o topo é a próxima casa livre
                let livre = topo.is_some_and(|(nome, _)| self.classes.comeca_em_zero(classe, nome));
                let ultimo = match (topo, conta) {
                    (Some((_, t)), _) => t - i64::from(livre),
                    (None, Some(q)) if fixo => q - 1,
                    _ => n as i64 - 1,
                };
                let perto = perto_de(ultimo, 9, 2, n);
                let mut itens = self.itens_do_passo(*id, xs, &[perto], &em_uso, 14);
                if topo.is_none() && !fixo {
                    // a pilha que cresce e diminui não tem lugar vago nem
                    // posição que interesse
                    itens.iter_mut().for_each(|e| e.indice = None);
                    if let Some(e) = itens.last_mut() {
                        e.nomes.insert(0, Txt::from("topo"));
                    }
                    return Some(Corpo::Pilha(itens));
                }
                self.vagar(&mut itens, |i| i as i64 > ultimo);
                if let Some((nome, t)) = topo {
                    nomear(&mut itens, nome, t);
                    // a pilha cheia: a próxima casa livre já fica de fora
                    if livre && t >= n as i64 && itens.last().is_some_and(|e| !e.resto) {
                        itens.push(Elemento {
                            livre: true,
                            nomes: vec![nome.clone()],
                            ..Default::default()
                        });
                    }
                    if t < 0 {
                        itens.insert(
                            0,
                            Elemento {
                                livre: true,
                                nomes: vec![nome.clone()],
                                ..Default::default()
                            },
                        );
                    }
                }
                Some(Corpo::Pilha(itens))
            }
            "fila" | "deque" | "fila_circular" => {
                let nome_circular = normal(classe).contains("circular");
                let da_marca = f.forma.nome == "fila_circular";
                let (comeco, fim) = if da_marca {
                    let numero = |o: &str| {
                        f.campo(o)
                            .and_then(|n| self.campo(c, n))
                            .and_then(inteiro)
                            .unwrap_or(0)
                            .max(0)
                    };
                    let (i, q) = (numero("inicio"), numero("quantidade"));
                    if n == 0 {
                        return None;
                    }
                    let ultimo = (i + q.min(n as i64) - 1).rem_euclid(n as i64);
                    let fim = (q > 0).then_some(("fim", ultimo));
                    (Some(("frente", i.rem_euclid(n as i64))), fim)
                } else {
                    let par = |(c, v): (&'_ Txt, i64)| (c.to_string(), v);
                    let (a, b) = (campo_inteiro(COMECO).map(par), campo_inteiro(FIM).map(par));
                    return self.lugares_da_fila(
                        *id,
                        xs,
                        &em_uso,
                        [a, b],
                        conta,
                        fixo,
                        nome_circular,
                        f.forma.nome == "deque",
                    );
                };
                let quantos = f
                    .campo("quantidade")
                    .and_then(|n| self.campo(c, n))
                    .and_then(inteiro)
                    .unwrap_or(0);
                let i = comeco.map_or(0, |x| x.1);
                let pontas = [
                    perto_de(i, 1, 4, n),
                    perto_de(fim.map_or(i, |x| x.1), 4, 1, n),
                ];
                let mut itens = self.itens_do_passo(*id, xs, &pontas, &em_uso, 16);
                self.vagar(&mut itens, |k| {
                    (k as i64 - i).rem_euclid(n as i64) >= quantos
                });
                for (nome, i) in fim.into_iter().chain(comeco) {
                    nomear(&mut itens, nome, i);
                }
                Some(Corpo::Lugares {
                    itens,
                    circular: true,
                })
            }
            "heap" => {
                if n <= 31 {
                    let itens = self.itens_do_passo(*id, xs, &[], &em_uso, 31);
                    return Some(Corpo::Heap(itens));
                }
                // o alto da árvore e, para cada posição usada, o caminho até
                // a raiz, o irmão e os filhos
                let mut quais: BTreeSet<usize> = (0..7).collect();
                for &i in &em_uso {
                    quais.extend([2 * i + 1, 2 * i + 2].iter().filter(|f| **f < n));
                    let mut x = i;
                    while x > 0 {
                        quais.insert(x);
                        let irmao = if x % 2 == 1 { x + 1 } else { x - 1 };
                        if irmao < n {
                            quais.insert(irmao);
                        }
                        x = (x - 1) / 2;
                    }
                }
                // um nó só não vale um aviso: ele mesmo ocupa o lugar
                let folhas: Vec<usize> = quais
                    .iter()
                    .flat_map(|i| [2 * i + 1, 2 * i + 2])
                    .filter(|f| *f < n && 2 * f + 1 >= n)
                    .collect();
                quais.extend(folhas);
                let quais: Vec<(usize, usize)> = quais.into_iter().map(|i| (i, i + 1)).collect();
                Some(Corpo::Heap(self.itens_do_passo(*id, xs, &quais, &[], 0)))
            }
            _ => None,
        }
    }

    /// Uma fila (ou deque) num vetor. Sem inteiros que digam as pontas, os
    /// itens em ordem; com eles, cada lugar do vetor na posição dele.
    #[allow(clippy::too_many_arguments)]
    fn lugares_da_fila(
        &self,
        id: u64,
        xs: &[Visto],
        em_uso: &[usize],
        pontas: [Option<(String, i64)>; 2],
        conta: Option<i64>,
        fixo: bool,
        nome_circular: bool,
        deque: bool,
    ) -> Option<Corpo> {
        let n = xs.len();
        let [comeco, fim] = pontas;
        if comeco.is_none() && fim.is_none() && !fixo {
            let trechos = [(0, 6.min(n)), (n.saturating_sub(3), n)];
            let mut itens = self.itens_do_passo(id, xs, &trechos, em_uso, 14);
            itens.iter_mut().for_each(|e| e.indice = None);
            let comeco = if deque { "inicio" } else { "frente" };
            if let Some(e) = itens.last_mut() {
                e.nomes.insert(0, Txt::from("fim"));
            }
            if let Some(e) = itens.first_mut() {
                e.nomes.insert(0, Txt::from(comeco));
            }
            return Some(Corpo::Fila { itens, deque });
        }
        if n == 0 {
            return None;
        }
        let circular = nome_circular || comeco.is_some() && conta.is_some();
        let i = comeco.as_ref().map_or(0, |x| x.1);
        let ultimo = match (&fim, conta) {
            (Some((_, f)), _) => *f,
            (None, Some(q)) => i + q - 1,
            _ => n as i64 - 1,
        };
        let trechos = [perto_de(i, 1, 4, n), perto_de(ultimo, 4, 1, n)];
        let mut itens = self.itens_do_passo(id, xs, &trechos, em_uso, 16);
        self.vagar(&mut itens, |k| {
            let k = k as i64;
            match conta {
                Some(q) if circular => (k - i).rem_euclid(n as i64) >= q,
                Some(q) => k < i || k >= i + q,
                // sem a conta, `fim` antes de `inicio` numa fila circular pode
                // ser fila cheia, vazia ou que deu a volta: só os nomes falam
                None if ultimo < i && circular => ultimo + 1 != i && k > ultimo && k < i,
                None => k < i || k > ultimo,
            }
        });
        for (nome, i) in fim.into_iter().chain(comeco) {
            if let Some(e) = itens
                .iter_mut()
                .find(|e| !e.resto && e.indice.map(|x| x as i64) == Some(i))
            {
                if !e.nomes.iter().any(|x| **x == *nome) {
                    e.nomes.insert(0, Txt::from(nome));
                }
            }
        }
        Some(Corpo::Lugares { itens, circular })
    }

    /// As posições do vetor que o passo usou ou que uma variável diz; se
    /// forem muitas, as das pontas.
    pub(super) fn em_uso(&self, id: u64) -> Vec<usize> {
        let Some(u) = self.usos else {
            return Vec::new();
        };
        let mut v: Vec<usize> = u
            .casas
            .get(&id)
            .into_iter()
            .flat_map(|m| m.lidas.iter().chain(&m.escritas).copied())
            .chain(
                u.apontados
                    .iter()
                    .filter(|a| a.estrutura == id)
                    .filter_map(|a| usize::try_from(a.valor).ok()),
            )
            .collect();
        v.sort_unstable();
        v.dedup();
        if v.len() > 8 {
            v.drain(4..v.len() - 4);
        }
        v
    }

    /// Os itens de um vetor para o painel, com a posição de cada um. Até
    /// `cabem`, todos; acima disso, os `trechos` e a volta das posições em
    /// uso, e no lugar do que falta, quantos são.
    pub(super) fn itens_do_passo(
        &self,
        id: u64,
        xs: &[Visto],
        trechos: &[(usize, usize)],
        em_uso: &[usize],
        cabem: usize,
    ) -> Vec<Elemento> {
        let n = xs.len();
        let mut mostra: Vec<(usize, usize)> = if n <= cabem {
            vec![(0, n)]
        } else {
            let volta = em_uso
                .iter()
                .filter(|&&i| i < n)
                .map(|&i| (i.saturating_sub(1), (i + 2).min(n)));
            trechos.iter().copied().chain(volta).collect()
        };
        mostra.retain(|(a, b)| a < b);
        mostra.sort_unstable();
        let mut itens: Vec<Elemento> = Vec::new();
        let mut ate = 0;
        let por = |de: usize, fim: usize, itens: &mut Vec<Elemento>| {
            for (k, x) in xs[de..fim].iter().enumerate() {
                let mut e = self.item(de + k, x, true);
                e.indice = Some(de + k);
                itens.push(e);
            }
        };
        for (de, fim) in mostra.into_iter().chain([(n, n)]) {
            // um item só não vale um aviso: ele mesmo ocupa o lugar
            if de > ate + 1 {
                itens.push(Elemento {
                    indice: Some(de),
                    ..Elemento::fora(de - ate)
                });
                ate = de;
            }
            if fim > ate {
                por(ate, fim, &mut itens);
                ate = fim;
            } else if de > ate {
                por(ate, de, &mut itens);
                ate = de;
            }
        }
        self.vestir_por_posicao(id, &mut itens);
        itens
    }

    /// Como [`Ctx::vestir`], para itens que sabem a posição que têm.
    pub(super) fn vestir_por_posicao(&self, id: u64, itens: &mut [Elemento]) {
        let Some(u) = self.usos else { return };
        let marcas = u.casas.get(&id);
        for e in itens.iter_mut().filter(|e| !e.resto) {
            let Some(i) = e.indice else { continue };
            if let Some(m) = marcas {
                e.uso = if m.escritas.contains(&i) {
                    Usado::Escrita
                } else if m.lidas.contains(&i) {
                    Usado::Lida
                } else if m.passadas.contains(&i) {
                    Usado::Passada
                } else {
                    Usado::Nao
                };
            }
            for a in u.apontados.iter().filter(|a| a.estrutura == id) {
                if usize::try_from(a.valor) == Ok(i) && !e.nomes.contains(&a.nome) {
                    e.nomes.push(a.nome.clone());
                }
            }
        }
    }

    /// Marca os lugares vagos; o que ficou guardado neles continua à vista,
    /// apagado, porque continua na memória.
    fn vagar(&self, itens: &mut [Elemento], vago: impl Fn(usize) -> bool) {
        for e in itens.iter_mut().filter(|e| !e.resto) {
            if e.indice.is_some_and(&vago) {
                e.livre = true;
                if e.texto == "nulo" {
                    e.texto.clear();
                }
            }
        }
    }

    /// Um nó de lista ou árvore: o texto do valor e as marcas.
    pub(super) fn elemento_no(&self, id: u64, no: &'a Caixa, valor: Option<&Visto>) -> Elemento {
        let mut marcas = self.marcas_ref(id);
        let texto = match valor {
            Some(v) => {
                Self::juntar(&mut marcas, self.marcas_valor(v, true));
                self.resumo(v)
            }
            None => match no {
                Caixa::Objeto { classe, .. } => format!("{classe} #{id}"),
                _ => format!("#{id}"),
            },
        };
        Elemento {
            texto,
            marcas,
            id: Some(id),
            ..Default::default()
        }
    }

    fn lista(&self, f: &Visualizar, c: &'a Caixa) -> Corpo {
        let dupla = f.forma.nome == "lista_dupla";
        let inicio = f.campo("inicio").unwrap_or("cabeca").to_string();
        let mut nos = Vec::new();
        let mut indice: HashMap<u64, usize> = HashMap::new();
        let mut volta = None;
        let mut atual = self.campo(c, &inicio).cloned();
        while let Some(Visto::Ref(id)) = atual {
            if let Some(&i) = indice.get(&id) {
                volta = Some(i);
                break;
            }
            if nos.len() == MAXIMO - 1 {
                nos.push(reticencias(1));
                break;
            }
            let Some(no) = self.montao.get(&id).copied() else {
                break;
            };
            let valor = self
                .nome_no(f, no, "valor")
                .and_then(|n| self.campo(no, &n));
            indice.insert(id, nos.len());
            nos.push(self.elemento_no(id, no, valor));
            atual = self
                .nome_no(f, no, "proximo")
                .and_then(|n| self.campo(no, &n))
                .cloned();
        }
        let fim = if dupla {
            let nome = f.campo("fim").unwrap_or("cauda").to_string();
            let alvo = match self.campo(c, &nome) {
                Some(Visto::Ref(id)) => indice.get(id).copied(),
                _ => None,
            };
            self.tem_campo(c, &nome).then_some((nome, alvo))
        } else {
            None
        };
        Corpo::Lista {
            nos,
            dupla,
            volta,
            inicio,
            fim,
            passeio: None,
        }
    }

    fn arvore(&self, f: &Visualizar, raiz: Option<&Visto>) -> Arvore {
        let mut arv = Arvore {
            binaria: true,
            ..Default::default()
        };
        let mut vistos: HashMap<u64, usize> = HashMap::new();
        if let Some(Visto::Ref(id)) = raiz {
            let r = self.no_arvore(f, *id, &mut arv, &mut vistos, 0);
            arv.raizes.push(r);
        }
        arv
    }

    fn no_arvore(
        &self,
        f: &Visualizar,
        id: u64,
        arv: &mut Arvore,
        vistos: &mut HashMap<u64, usize>,
        profundidade: usize,
    ) -> usize {
        let indice = arv.nos.len();
        if vistos.contains_key(&id) {
            arv.nos.push(No {
                el: Elemento::novo(format!("↺ #{id}")),
                filhos: Vec::new(),
                uso_ligacao: Usado::Nao,
            });
            return indice;
        }
        if arv.nos.len() >= MAXIMO || profundidade > 40 {
            arv.nos.push(No {
                el: reticencias(1),
                filhos: Vec::new(),
                uso_ligacao: Usado::Nao,
            });
            return indice;
        }
        vistos.insert(id, indice);
        let Some(no) = self.montao.get(&id).copied() else {
            arv.nos.push(No {
                el: Elemento::novo(format!("#{id}")),
                filhos: Vec::new(),
                uso_ligacao: Usado::Nao,
            });
            return indice;
        };
        let valor = self
            .nome_no(f, no, "valor")
            .and_then(|n| self.campo(no, &n));
        let mut el = self.elemento_no(id, no, valor);
        el.texto = sem_aspas(&el.texto);
        if let Some(nome) = self.nome_no(f, no, "rotulo") {
            if let Some(v) = self.campo(no, &nome) {
                let t = sem_aspas(&self.resumo(v));
                let limpo = sem_acentos(t.trim_matches('"')).to_lowercase();
                el.cor = match limpo.as_str() {
                    "vermelho" | "vermelha" | "rubro" => Some(CorNo::Vermelho),
                    "preto" | "preta" | "negro" => Some(CorNo::Preto),
                    _ => None,
                };
                el.rotulo = Some(t);
            }
        }
        arv.nos.push(No {
            el,
            filhos: Vec::new(),
            uso_ligacao: Usado::Nao,
        });
        let nome_filhos = self.nome_no(f, no, "filhos");
        let filhos_vetor = nome_filhos
            .as_deref()
            .and_then(|n| self.campo(no, n))
            .and_then(|v| match self.caixa(v) {
                Some(Caixa::Vetor(xs)) => Some(xs.clone()),
                _ => None,
            });
        let filhos: Vec<Option<u64>> = match filhos_vetor {
            Some(xs) => {
                arv.binaria = false;
                xs.iter()
                    .filter_map(|x| match x {
                        Visto::Ref(i) => Some(Some(*i)),
                        _ => None,
                    })
                    .collect()
            }
            None => ["esquerda", "direita"]
                .iter()
                .map(
                    |o| match self.nome_no(f, no, o).and_then(|n| self.campo(no, &n)) {
                        Some(Visto::Ref(i)) => Some(*i),
                        _ => None,
                    },
                )
                .collect(),
        };
        let mut lugares = Vec::new();
        for filho in filhos {
            lugares.push(filho.map(|i| self.no_arvore(f, i, arv, vistos, profundidade + 1)));
        }
        arv.nos[indice].filhos = lugares;
        indice
    }

    /// As entradas de um balde: pares viram `chave: valor`; nós com
    /// `chave` e `valor` também, seguindo `próximo` se houver.
    fn baldes(&self, v: Option<&Visto>) -> Vec<(Elemento, Vec<Elemento>)> {
        let Some(Caixa::Vetor(baldes)) = v.and_then(|v| self.caixa(v)) else {
            return Vec::new();
        };
        let mut r = Vec::new();
        for (i, b) in baldes.iter().enumerate().take(MAXIMO) {
            let rotulo = Elemento {
                texto: i.to_string(),
                marcas: self.marcas_indice(i),
                ..Default::default()
            };
            let mut entradas = Vec::new();
            match self.caixa(b) {
                Some(Caixa::Vetor(xs)) => {
                    for x in xs.iter().take(MAXIMO) {
                        self.entrada(x, &mut entradas);
                    }
                }
                Some(Caixa::Objeto { .. }) => self.entrada(b, &mut entradas),
                _ => {}
            }
            r.push((rotulo, entradas));
        }
        r
    }

    fn entrada(&self, x: &Visto, saida: &mut Vec<Elemento>) {
        match self.caixa(x) {
            Some(Caixa::Tupla(xs)) if xs.len() == 2 => {
                let mut marcas = self.marcas_valor(&xs[0], true);
                Self::juntar(&mut marcas, self.marcas_valor(x, true));
                saida.push(Elemento {
                    texto: format!("{}: {}", self.resumo(&xs[0]), self.resumo(&xs[1])),
                    marcas,
                    ..Default::default()
                });
            }
            Some(no @ Caixa::Objeto { .. }) => {
                let mut atual = Some(x.clone());
                let mut vistos = Vec::new();
                let mut no = no;
                while let Some(Visto::Ref(id)) = atual {
                    if vistos.contains(&id) || vistos.len() >= MAXIMO {
                        break;
                    }
                    vistos.push(id);
                    if let Some(c) = self.montao.get(&id) {
                        no = c;
                    }
                    let mut marcas = self.marcas_ref(id);
                    let texto = match (self.campo(no, "chave"), self.campo(no, "valor")) {
                        (Some(k), Some(v)) => {
                            Self::juntar(&mut marcas, self.marcas_valor(k, true));
                            format!("{}: {}", self.resumo(k), self.resumo(v))
                        }
                        (None, Some(v)) => {
                            Self::juntar(&mut marcas, self.marcas_valor(v, true));
                            self.resumo(v)
                        }
                        (Some(k), None) => {
                            Self::juntar(&mut marcas, self.marcas_valor(k, true));
                            self.resumo(k)
                        }
                        (None, None) => self.resumo(&Visto::Ref(id)),
                    };
                    saida.push(Elemento {
                        texto,
                        marcas,
                        id: Some(id),
                        ..Default::default()
                    });
                    atual = self.campo(no, "proximo").cloned();
                }
            }
            _ => saida.push(Elemento {
                texto: self.resumo(x),
                marcas: self.marcas_valor(x, true),
                ..Default::default()
            }),
        }
    }

    /// O índice do vértice com o texto de `v` (criado se ainda não existe).
    fn vertice(
        &self,
        v: &Visto,
        vertices: &mut Vec<Elemento>,
        por_texto: &mut HashMap<String, usize>,
    ) -> usize {
        let t = self.resumo(v);
        if let Some(&i) = por_texto.get(&t) {
            return i;
        }
        let mut marcas = self.marcas_valor(v, true);
        let id = match v {
            Visto::Ref(id) => {
                Self::juntar(&mut marcas, self.marcas_ref(*id));
                Some(*id)
            }
            _ => None,
        };
        vertices.push(Elemento {
            texto: sem_aspas(&t),
            marcas,
            id,
            ..Default::default()
        });
        por_texto.insert(t, vertices.len() - 1);
        vertices.len() - 1
    }

    fn grafo(&self, adj: Option<&Visto>, dirigido: Option<&Visto>) -> Corpo {
        let mut vertices: Vec<Elemento> = Vec::new();
        let mut por_texto: HashMap<String, usize> = HashMap::new();
        let mut brutas: Vec<(usize, usize, Option<String>)> = Vec::new();
        if let Some(Caixa::Dicionario(xs)) = adj.and_then(|v| self.caixa(v)) {
            for (k, _) in xs.iter().take(MAXIMO) {
                self.vertice(k, &mut vertices, &mut por_texto);
            }
            for (k, vs) in xs.iter().take(MAXIMO) {
                let de = self.vertice(k, &mut vertices, &mut por_texto);
                let vizinhos = match self.caixa(vs) {
                    Some(Caixa::Vetor(ys)) | Some(Caixa::Conjunto(ys)) => ys.clone(),
                    _ => Vec::new(),
                };
                for y in vizinhos.iter().take(MAXIMO) {
                    let (alvo, peso) = match self.caixa(y) {
                        Some(Caixa::Tupla(p)) if p.len() == 2 => {
                            (p[0].clone(), Some(self.resumo(&p[1])))
                        }
                        _ => (y.clone(), None),
                    };
                    if vertices.len() >= MAXIMO && !por_texto.contains_key(&self.resumo(&alvo)) {
                        continue;
                    }
                    let para = self.vertice(&alvo, &mut vertices, &mut por_texto);
                    brutas.push((de, para, peso));
                }
            }
        }
        // Todas as arestas com peso 1 (o padrão do `Grafo` do módulo
        // `estruturas`, que guarda sempre o peso): o grafo não é ponderado e
        // os pesos não aparecem.
        let um = |p: &Option<String>| matches!(p.as_deref(), Some("1" | "1.0"));
        if !brutas.is_empty() && brutas.iter().all(|(_, _, p)| um(p)) {
            for b in &mut brutas {
                b.2 = None;
            }
        }
        let simetrico = brutas
            .iter()
            .all(|(a, b, p)| brutas.iter().any(|(c, d, q)| c == b && d == a && p == q));
        let dirigido = match dirigido {
            Some(Visto::Simples { texto, .. }) if texto == "verdadeiro" => true,
            Some(Visto::Simples { texto, .. }) if texto == "falso" => false,
            _ => !simetrico,
        };
        let mut arestas: Vec<Aresta> = Vec::new();
        for (de, para, peso) in brutas {
            if !dirigido {
                if let Some(a) = arestas
                    .iter_mut()
                    .find(|a| a.de == para && a.para == de && a.peso == peso)
                {
                    a.dupla = true;
                    continue;
                }
            }
            arestas.push(Aresta {
                de,
                para,
                peso,
                pontas: Default::default(),
                marcas: Vec::new(),
                dupla: false,
                uso: Usado::Nao,
            });
        }
        // Destaques de arestas: um par (u, v).
        for (m, d) in &self.destaques {
            let Some(Caixa::Tupla(xs)) = self.caixa(d) else {
                continue;
            };
            if xs.len() != 2 {
                continue;
            }
            let (u, v) = (self.resumo(&xs[0]), self.resumo(&xs[1]));
            let (Some(&iu), Some(&iv)) = (por_texto.get(&u), por_texto.get(&v)) else {
                continue;
            };
            for a in arestas.iter_mut() {
                let mesma =
                    (a.de == iu && a.para == iv) || (!dirigido && a.de == iv && a.para == iu);
                if mesma && !a.marcas.contains(m) {
                    a.marcas.push(*m);
                }
            }
        }
        Corpo::Grafo {
            vertices,
            arestas,
            dirigido,
        }
    }
}
