//! Tabela hash e união e busca, para o painel do passo a passo: os baldes com
//! o que caiu em cada um, a sondagem do endereçamento aberto e a floresta do
//! vetor `pai`. Valem as classes da biblioteca e as do aluno, reconhecidas
//! pelo nome da classe e dos campos.

use super::extrair::Ctx;
use super::redes::normal;
use super::{Balde, Corpo, Desenho, Elemento, Usado};
use crate::{Caixa, Txt, Visto};

/// Baldes desenhados de uma vez; numa tabela maior, os do trecho em uso.
const MAXIMO_DE_BALDES: usize = 40;
/// Entradas de um balde e nós de uma floresta desenhados de uma vez.
const MAXIMO_DE_ENTRADAS: usize = 24;
pub(super) const MAXIMO_DE_PAIS: usize = 60;

/// O campo (ou a variável) que guarda os baldes, do nome mais claro ao menos.
const BALDES: &[&str] = &[
    "baldes", "buckets", "tabela", "table", "slots", "posicoes", "casas", "entradas", "vetor",
    "itens", "dados", "chaves", "keys", "array",
];
const CHAVES: &[&str] = &["chaves", "keys", "ks"];
const VALORES: &[&str] = &["valores", "values", "vals", "vs"];
const REMOVIDOS: &[&str] = &[
    "removidos",
    "removidas",
    "apagados",
    "apagadas",
    "lapides",
    "deleted",
];
/// Os campos de uma lista que mora dentro de um balde.
const CABECA: &[&str] = &["cabeca", "inicio", "primeiro", "head", "first"];
const PAI: &[&str] = &[
    "pai",
    "pais",
    "parent",
    "parents",
    "chefe",
    "lider",
    "representante",
];

impl<'a> Ctx<'a> {
    fn vetor_do_campo(&self, id: u64, nomes: &[&str]) -> Option<(u64, &'a [Visto], &'a Txt)> {
        let Some(Caixa::Objeto { campos, .. }) = self.montao.get(&id).copied() else {
            return None;
        };
        nomes.iter().find_map(|n| {
            campos
                .iter()
                .find(|(c, _)| normal(c) == *n)
                .and_then(|(c, v)| match (v, self.caixa(v)) {
                    (Visto::Ref(i), Some(Caixa::Vetor(xs))) => Some((*i, xs.as_slice(), c)),
                    _ => None,
                })
        })
    }

    /// A tabela hash do objeto `id`, se a classe é uma.
    pub(super) fn tabela_do_objeto(&self, id: u64) -> Option<Desenho> {
        let Some(Caixa::Objeto { classe, .. }) = self.montao.get(&id).copied() else {
            return None;
        };
        let marca = self
            .formas
            .get(&**classe)
            .filter(|f| f.forma.nome == "tabela_hash");
        let n = normal(classe);
        let nome_diz = n.contains("hash") || n.contains("espalh");
        if marca.is_none() && !nome_diz {
            return None;
        }
        let campo = marca.and_then(|f| f.campo("baldes")).map(normal);
        let nomes: Vec<&str> = campo
            .iter()
            .map(|c| c.as_str())
            .chain(BALDES.iter().copied())
            .collect();
        // chaves e valores em dois vetores lado a lado
        let lado_a_lado = match (
            self.vetor_do_campo(id, CHAVES),
            self.vetor_do_campo(id, VALORES),
        ) {
            (Some(k), Some(v)) if k.1.len() == v.1.len() && marca.is_none() => Some((k, v)),
            _ => None,
        };
        let (vetor, xs, campo) = match &lado_a_lado {
            Some((k, _)) => *k,
            None => self.vetor_do_campo(id, &nomes)?,
        };
        let valores = lado_a_lado.map(|(_, (_, v, _))| v);
        let removidos = self.vetor_do_campo(id, REMOVIDOS).map(|x| x.1);
        let encadeia = matches!(
            self.classes.tipo(classe, campo),
            Some(super::reconhecer::TipoCampo::Vetor(t))
                if matches!(&**t, super::reconhecer::TipoCampo::Classe(c) if self.classes.eh_no(c))
                    || matches!(&**t, super::reconhecer::TipoCampo::Vetor(_))
        );
        let aberta = removidos.is_some() || valores.is_some() || !encadeia;
        Some(self.tabela(vetor, xs, valores, removidos, aberta, classe, campo, id))
    }

    /// A tabela hash de uma variável solta: um vetor de vetores cujo nome diz
    /// que são baldes, ou `tabela` com pares dentro.
    pub(super) fn tabela_da_variavel(
        &self,
        id: u64,
        xs: &'a [Visto],
        nome: &str,
    ) -> Option<Desenho> {
        let n = normal(nome.rsplit('.').next().unwrap_or(nome));
        let de_vetores = !xs.is_empty()
            && xs
                .iter()
                .all(|x| matches!(self.caixa(x), Some(Caixa::Vetor(_))));
        let pares = xs.iter().any(|x| match self.caixa(x) {
            Some(Caixa::Vetor(ys)) => {
                ys.iter()
                    .all(|y| matches!(self.caixa(y), Some(Caixa::Tupla(p)) if p.len() == 2))
                    && !ys.is_empty()
            }
            _ => false,
        });
        let nome_diz = ["balde", "bucket", "hash", "espalha"]
            .iter()
            .any(|p| n.contains(p));
        // `tabela` sozinho costuma ser a matriz de uma programação dinâmica
        if !de_vetores || !(nome_diz || pares && (n.contains("tabela") || n == "table")) {
            return None;
        }
        Some(self.tabela(id, xs, None, None, false, "", "", id))
    }

    /// Um vetor com o começo de uma corrente de nós em cada casa. Se duas
    /// casas levam ao mesmo nó, ele não é uma tabela de espalhamento.
    pub(super) fn tabela_de_correntes(&self, id: u64, xs: &'a [Visto]) -> Option<Desenho> {
        let mut vistos = std::collections::HashSet::new();
        for x in xs {
            let mut atual = Some(x);
            while let Some(Visto::Ref(i)) = atual {
                if !vistos.insert(*i) || vistos.len() > 400 {
                    return None;
                }
                atual = self.seguinte(*i);
            }
        }
        Some(self.tabela(id, xs, None, None, false, "", "", id))
    }

    /// Para onde o nó de uma corrente aponta: o `proximo` dele ou, com outro
    /// nome, o único campo que guarda outro da mesma classe.
    fn seguinte(&self, id: u64) -> Option<&'a Visto> {
        let c @ Caixa::Objeto { classe, campos } = self.montao.get(&id).copied()? else {
            return None;
        };
        if let Some(fio) = self.fio(classe) {
            return self.campo(c, fio);
        }
        if let Some(p) = self.papeis_de(id).and_then(|p| p.proximo.clone()) {
            return self.campo(c, &p);
        }
        let mesma = |n: &str| {
            use super::reconhecer::TipoCampo::Classe;
            matches!(self.classes.tipo(classe, n), Some(Classe(t)) if **t == **classe)
        };
        let mut ligas = campos.iter().filter(|(n, _)| mesma(n));
        let (_, v) = ligas.next()?;
        ligas.next().is_none().then_some(v)
    }

    #[allow(clippy::too_many_arguments)]
    fn tabela(
        &self,
        vetor: u64,
        xs: &'a [Visto],
        valores: Option<&'a [Visto]>,
        removidos: Option<&'a [Visto]>,
        aberta: bool,
        classe: &str,
        campo: &str,
        id: u64,
    ) -> Desenho {
        // um nó com `proximo`, uma lista ou um vetor dentro da casa é
        // encadeamento, diga o tipo o que disser
        let encadeada = !aberta
            || removidos.is_none()
                && valores.is_none()
                && xs.iter().any(|x| match (x, self.caixa(x)) {
                    (_, Some(Caixa::Vetor(_) | Caixa::Conjunto(_))) => true,
                    (Visto::Ref(i), Some(Caixa::Objeto { .. })) => {
                        self.papeis_de(*i).is_some() || self.cabeca_de(*i).is_some()
                    }
                    _ => false,
                });
        let sequencia = self.usos.and_then(|u| u.sequencias.get(&vetor));
        let foco = (0..xs.len())
            .find(|&i| self.uso_da_casa(vetor, i) > Usado::Passada)
            .unwrap_or(0);
        let (de, ate) = janela(xs.len(), foco, MAXIMO_DE_BALDES);
        let mut baldes = Vec::new();
        for (i, x) in xs.iter().enumerate().take(ate).skip(de) {
            let mut b = Balde {
                indice: Elemento::novo(i.to_string()),
                ..Default::default()
            };
            b.indice.uso = self.uso_da_casa(vetor, i);
            b.indice.nomes = self.indices_em(vetor, i);
            b.entradas = self.entradas_do_balde(x);
            if let Some(v) = valores.and_then(|v| v.get(i)) {
                if let Some(e) = b.entradas.first_mut() {
                    e.texto = format!("{}: {}", e.texto, self.resumo(v));
                }
            }
            // olhar uma entrada é estar no balde dela
            if b.entradas.iter().any(|e| e.uso == Usado::Lida) {
                b.indice.uso = b.indice.uso.max(Usado::Lida);
            }
            if !encadeada {
                let passou = sequencia.and_then(|s| s.iter().position(|c| *c == i));
                b.nota = match passou {
                    Some(k) => format!("{}ª olhada", k + 1),
                    None => String::new(),
                };
                b.apagada = b.entradas.is_empty()
                    && removidos.and_then(|r| r.get(i)).is_some_and(
                        |v| matches!(v, Visto::Simples { texto, .. } if texto == "verdadeiro"),
                    );
                for e in &mut b.entradas {
                    e.uso = e.uso.max(b.indice.uso);
                }
            }
            baldes.push(b);
        }
        Desenho {
            forma: "tabela_hash",
            titulo: if classe.is_empty() {
                "tabela hash".into()
            } else {
                classe.to_string()
            },
            id: Some(id),
            inferida: false,
            corpo: Corpo::Baldes {
                baldes,
                encadeada,
                de_nos: encadeada
                    && (matches!(self.classes.tipo(classe, campo),
                    Some(super::reconhecer::TipoCampo::Vetor(t))
                        if matches!(&**t, super::reconhecer::TipoCampo::Classe(_)))
                        // o vetor solto não diz a classe: vale o que está nele
                        || self.usos.is_some()
                            && !xs.iter().any(|x| {
                                matches!(self.caixa(x), Some(Caixa::Vetor(_) | Caixa::Conjunto(_)))
                            })),
                fora: xs.len() - (ate - de),
            },
            legenda: self.legenda.clone(),
            porque: if encadeada {
                "cada balde guarda uma lista"
            } else {
                "uma entrada por casa"
            }
            .into(),
            campos: if classe.is_empty() {
                Vec::new()
            } else {
                self.campos_simples(id)
            },
            pintura: Default::default(),
        }
    }

    /// As variáveis que indexam o vetor e valem `i` agora.
    fn indices_em(&self, vetor: u64, i: usize) -> Vec<Txt> {
        let Some(u) = self.usos else {
            return Vec::new();
        };
        let t = i.to_string();
        let nomeadas = u.nomeadas.iter().filter(|x| {
            x.estrutura == Some(vetor)
                && matches!(&x.valor, Visto::Simples { texto, tipo } if *tipo == "inteiro" && *texto == t)
        });
        let apontados = u
            .apontados
            .iter()
            .filter(|a| a.estrutura == vetor && a.eixo == 0 && a.valor == i as i64);
        let mut r: Vec<Txt> = Vec::new();
        for n in nomeadas.map(|x| &x.nome).chain(apontados.map(|a| &a.nome)) {
            if !r.contains(n) {
                r.push(n.clone());
            }
        }
        r
    }

    fn cabeca_de(&self, id: u64) -> Option<&'a Visto> {
        let c = self.montao.get(&id).copied()?;
        CABECA.iter().find_map(|n| self.campo(c, n))
    }

    /// O que a casa guarda: uma lista (vetor ou nós), uma entrada só ou nada.
    fn entradas_do_balde(&self, x: &'a Visto) -> Vec<Elemento> {
        let mut r = Vec::new();
        match (x, self.caixa(x)) {
            (Visto::Ref(id), Some(Caixa::Vetor(ys) | Caixa::Conjunto(ys))) => {
                for (k, y) in ys.iter().enumerate() {
                    let mut e = self.entrada_da_tabela(y);
                    e.uso = e.uso.max(self.uso_da_casa(*id, k));
                    r.push(e);
                }
            }
            (Visto::Ref(id), Some(Caixa::Objeto { .. })) => {
                let mut atual = match self.cabeca_de(*id) {
                    Some(v) => Some(v),
                    None => Some(x),
                };
                let mut vistos = Vec::new();
                while let Some(v @ Visto::Ref(i)) = atual {
                    if vistos.contains(i) || self.caixa(v).is_none() {
                        break;
                    }
                    vistos.push(*i);
                    r.push(self.entrada_da_tabela(v));
                    atual = self.seguinte(*i);
                }
            }
            (Visto::Simples { tipo, .. }, _) if *tipo == "nulo" => {}
            _ => r.push(self.entrada_da_tabela(x)),
        }
        if r.len() > MAXIMO_DE_ENTRADAS {
            let sobra = r.len() - MAXIMO_DE_ENTRADAS;
            r.truncate(MAXIMO_DE_ENTRADAS);
            r.push(super::extrair::reticencias(sobra));
        }
        r
    }

    /// Uma entrada: o par `(chave, valor)`, o nó com esses campos ou o valor.
    fn entrada_da_tabela(&self, x: &Visto) -> Elemento {
        let mut e = Elemento::default();
        match (x, self.caixa(x)) {
            (_, Some(Caixa::Tupla(p) | Caixa::Vetor(p))) if p.len() == 2 => {
                e.texto = format!("{}: {}", self.resumo(&p[0]), self.resumo(&p[1]));
            }
            (Visto::Ref(id), Some(c @ Caixa::Objeto { campos, .. })) => {
                e.id = Some(*id);
                let papeis = self.papeis_de(*id).unwrap_or_default();
                let achar = |nomes: &[&str]| nomes.iter().find_map(|n| self.campo(c, n));
                let mut chave = achar(&["chave", "key", "k", "nome"]);
                let mut valor = achar(&["valor", "value", "v", "dado", "info"]);
                if self.usos.is_some() && chave.is_some() && valor.is_none() {
                    // o único outro dado do nó é o que a chave guarda
                    let mut dados = campos.iter().filter(|(n, v)| {
                        matches!(v, Visto::Simples { tipo, .. } if *tipo != "nulo")
                            && !["chave", "key", "k", "nome"].contains(&normal(n).as_str())
                    });
                    valor = match (dados.next(), dados.next()) {
                        (Some((_, v)), None) => Some(v),
                        _ => None,
                    };
                }
                if self.cena && chave.is_none() && valor.is_none() {
                    // nenhum nome conhecido: o campo que diz quem é o nó e o outro dado dele
                    let nome = self.campo_que_nomeia(c, &papeis, true);
                    chave = nome.as_deref().and_then(|n| self.campo(c, n));
                    let outro = nome.as_ref().and_then(|n| self.outro_dado(c, &papeis, n));
                    if let (Some(n), Some((m, _))) = (&nome, outro) {
                        e.texto = self.par_do_no(c, n, m);
                        e.uso = self.uso_do_no(*id, &papeis);
                        return e;
                    }
                    valor = outro.map(|x| x.1);
                }
                e.texto = match (chave, valor) {
                    (Some(k), Some(v)) => format!("{}: {}", self.resumo(k), self.resumo(v)),
                    (Some(v), None) | (None, Some(v)) => self.resumo(v),
                    (None, None) => papeis
                        .valor
                        .as_deref()
                        .and_then(|n| self.campo(c, n))
                        .or_else(|| campos.first().map(|(_, v)| v))
                        .map_or_else(|| self.resumo(x), |v| self.resumo(v)),
                };
                e.uso = self.uso_do_no(*id, &papeis);
            }
            _ => e.texto = self.resumo(x),
        }
        e
    }

    // ----- união e busca -----------------------------------------------------------------

    /// A floresta de um vetor `pai`. `classe` vazia: uma variável solta.
    fn floresta(&self, vetor: u64, xs: &'a [Visto], classe: &str, id: u64) -> Option<Desenho> {
        let n = xs.len();
        let pai: Vec<i64> = xs
            .iter()
            .map(|x| match x {
                Visto::Simples { texto, tipo } if *tipo == "inteiro" => texto.parse().ok(),
                Visto::Simples { tipo, .. } if *tipo == "nulo" => Some(-1),
                _ => None,
            })
            .collect::<Option<_>>()?;
        if n == 0 && classe.is_empty() || pai.iter().any(|p| *p >= n as i64) {
            return None;
        }
        let mut itens: Vec<Elemento> = (0..n)
            .map(|i| Elemento {
                texto: i.to_string(),
                ..Default::default()
            })
            .collect();
        for (i, e) in itens.iter_mut().enumerate() {
            e.uso = self.uso_da_casa(vetor, i);
            e.nomes = self.indices_em(vetor, i);
        }
        let foi_unida = pai.iter().enumerate().any(|(i, p)| *p == i as i64);
        Some(Desenho {
            forma: if !classe.is_empty() || foi_unida {
                "união_busca"
            } else {
                "floresta"
            },
            titulo: if classe.is_empty() {
                "vetor de pais".into()
            } else {
                classe.to_string()
            },
            id: Some(id),
            inferida: true,
            corpo: Corpo::UniaoBusca {
                pai,
                itens,
                nome: "pai".into(),
            },
            legenda: self.legenda.clone(),
            porque: "a casa i guarda o pai de i".into(),
            campos: if classe.is_empty() {
                Vec::new()
            } else {
                self.campos_simples(id)
            },
            pintura: Default::default(),
        })
    }

    /// A união e busca do objeto `id`, com o número do vetor `pai`.
    pub(super) fn uniao_do_objeto(&self, id: u64) -> Option<(Desenho, u64)> {
        let Some(Caixa::Objeto { classe, .. }) = self.montao.get(&id).copied() else {
            return None;
        };
        let marca = self
            .formas
            .get(&**classe)
            .filter(|f| f.forma.nome == "união_busca");
        let campo = marca.and_then(|f| f.campo("pai")).map(normal);
        let nomes: Vec<&str> = campo
            .iter()
            .map(|c| c.as_str())
            .chain(PAI.iter().copied())
            .collect();
        let (vetor, xs, _) = self.vetor_do_campo(id, &nomes)?;
        if xs.len() > MAXIMO_DE_PAIS {
            return None;
        }
        Some((self.floresta(vetor, xs, classe, id)?, vetor))
    }

    /// A floresta de um vetor em que o programa sobe até a raiz.
    pub(super) fn floresta_do_vetor(
        &self,
        id: u64,
        xs: &'a [Visto],
        nome: &str,
    ) -> Option<Desenho> {
        if xs.len() < 2 || xs.len() > MAXIMO_DE_PAIS {
            return None;
        }
        let mut d = self.floresta(id, xs, "", id)?;
        if let Corpo::UniaoBusca { nome: n, .. } = &mut d.corpo {
            *n = nome.rsplit('.').next().unwrap_or(nome).to_string();
        }
        Some(d)
    }

    /// A floresta de uma variável chamada `pai`, `chefe`, `representante`...
    pub(super) fn uniao_da_variavel(
        &self,
        id: u64,
        xs: &'a [Visto],
        nome: &str,
    ) -> Option<Desenho> {
        let n = normal(nome.rsplit('.').next().unwrap_or(nome));
        if !PAI.contains(&n.as_str()) || xs.len() < 2 || xs.len() > MAXIMO_DE_PAIS {
            return None;
        }
        self.floresta(id, xs, "", id)
    }
}

/// O trecho de `maximo` itens em que `foco` está; o último também vem cheio.
fn janela(n: usize, foco: usize, maximo: usize) -> (usize, usize) {
    if n <= maximo {
        return (0, n);
    }
    let de = (foco / maximo * maximo).min(n - maximo);
    (de, de + maximo)
}
