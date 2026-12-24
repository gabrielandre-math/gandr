//! Do retrato ao desenho: lê as caixas do montão conforme a forma do
//! `@visualizar` (os nomes dos campos vêm das opções) e marca os destaques.
//! Estruturas com ciclos (lista circular, grafos) não travam: cada nó é
//! visitado uma vez e o tamanho desenhado tem limite.

use crate::Txt;
use std::collections::HashMap;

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
            formas: r.visualizar.iter().map(|(n, f)| (&**n, &**f)).collect(),
            classes: &r.classes,
            usos: None,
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
        })
    }
}

pub(super) struct Ctx<'a> {
    pub(super) montao: HashMap<u64, &'a Caixa>,
    pub(super) formas: HashMap<&'a str, &'a Visualizar>,
    pub(super) classes: &'a Classes,
    /// O que o passo leu e escreveu, só no painel do passo a passo.
    pub(super) usos: Option<&'a UsosVistos>,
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

fn inteiro(v: &Visto) -> Option<i64> {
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
            let mut marcas = if indices {
                self.marcas_indice(i)
            } else {
                Vec::new()
            };
            Self::juntar(&mut marcas, self.marcas_valor(x, !indices));
            v.push(Elemento {
                texto: self.resumo(x),
                marcas,
                // só objetos de classe guardam o número entre uma reexecução
                // e outra; tuplas e vetores dentro do vetor vão pelo valor
                id: match x {
                    Visto::Ref(id) if matches!(self.caixa(x), Some(Caixa::Objeto { .. })) => {
                        Some(*id)
                    }
                    _ => None,
                },
                ..Default::default()
            });
        }
        v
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
                Corpo::UniaoBusca { pai, itens }
            }
            "matriz" => match campo("dados").and_then(|v| self.caixa(v)) {
                Some(Caixa::Vetor(xs)) => Corpo::Matriz(self.linhas(xs)),
                _ => Corpo::Matriz(Vec::new()),
            },
            _ => return None,
        })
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
