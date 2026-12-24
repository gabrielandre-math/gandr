//! Listas, árvores e grafos feitos de objetos que apontam uns para os outros,
//! para o painel do passo a passo: a estrutura inteira num desenho só, com os
//! nós que ainda não entraram (ou acabaram de sair), as variáveis em cima dos
//! nós que elas apontam e o que o passo leu e escreveu.
//!
//! A forma vem de [`super::reconhecer`].

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use gandr_diagnosticos::visualizar::Visualizar;

use super::extrair::{sem_aspas, Ctx};
use super::reconhecer::{forma_dos_nos, papeis, FormaDosNos, Liga, Papeis};
use super::{Aresta, Arvore, CorNo, Corpo, Desenho, Elemento, No, Passeio, Ramo, Usado};
use crate::{Caixa, Txt, Visto};

/// Nós de uma estrutura desenhados de uma vez.
pub const MAXIMO_NOS: usize = 300;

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
}

/// Um desenho pronto, com o que ele cobre do montão.
pub(super) struct Ligada {
    pub id: u64,
    pub nomes: Vec<String>,
    pub espera: bool,
    pub desenho: Desenho,
    pub cobre: Vec<u64>,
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
    pub(super) fn papeis_de(&self, id: u64) -> Option<Papeis> {
        let Some(Caixa::Objeto { classe, campos }) = self.montao.get(&id).copied() else {
            return None;
        };
        let forma = self.formas.get(&**classe).copied();
        let p = papeis(classe, campos, self.classes, forma, |v| self.caixa(v));
        p.eh_no().then_some(p)
    }

    /// As ligações do nó, na ordem dos campos, só para nós que existem.
    fn ligas_de(&self, id: u64, p: &Papeis) -> Vec<Liga> {
        let Some(Caixa::Objeto { campos, .. }) = self.montao.get(&id).copied() else {
            return Vec::new();
        };
        let mut r = Vec::new();
        let mut por = |v: &Visto, campo: &Txt| {
            if let Visto::Ref(para) = v {
                if matches!(self.montao.get(para), Some(Caixa::Objeto { .. })) {
                    r.push(Liga {
                        de: id,
                        para: *para,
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
        let valor = p.valor.as_deref().and_then(|n| self.campo(no, n));
        let mut el = self.elemento_no(id, no, valor);
        if valor.is_none() {
            if let Caixa::Objeto { classe, .. } = no {
                el.texto = classe.to_string();
            }
        }
        if !g.lista {
            el.texto = sem_aspas(&el.texto);
            if let Some(v) = p.rotulo.as_deref().and_then(|n| self.campo(no, n)) {
                self.rotular(&mut el, v);
            }
        }
        el.uso = self.uso_do_no(id, p);
        el.nomes = g.nomes.get(&id).cloned().unwrap_or_default();
        el
    }

    /// Monta os desenhos das estruturas ligadas a partir de quem guarda o
    /// começo delas e das variáveis que apontam para nós soltos.
    pub(super) fn ligadas(&self, donas: Vec<Dona>, soltos: Vec<Solto>) -> Vec<Ligada> {
        // todos os nós alcançados e as ligações entre eles
        let mut papeis: HashMap<u64, Papeis> = HashMap::new();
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
        // de quem é cada grupo de nós
        let mut do_grupo: BTreeMap<u64, Vec<&Dona>> = BTreeMap::new();
        let mut vazias: Vec<&Dona> = Vec::new();
        for d in &donas {
            match d.entradas.iter().find_map(|(_, x)| *x) {
                Some(x) => do_grupo.entry(grupos.achar(x)).or_default().push(d),
                None => vazias.push(d),
            }
        }
        // um nó sozinho da mesma família vai para o desenho da única dona
        let raizes: BTreeSet<u64> = ligas.keys().map(|&n| grupos.achar(n)).collect();
        for r in raizes {
            if do_grupo.contains_key(&r) {
                continue;
            }
            let Some(classe) = familia(r) else { continue };
            let das_donas: Vec<u64> = do_grupo
                .keys()
                .copied()
                .filter(|&g| familia(g).is_some_and(|c| self.classes.aparentadas(classe, c)))
                .collect();
            let aqui = soltos.iter().any(|s| !s.espera && grupos.achar(s.no) == r);
            let mut candidatas = vazias.iter().filter(|d| {
                !d.espera
                    && self
                        .classe_do_no(d.id)
                        .is_some_and(|c| self.classes.aparentadas(classe, &c))
            });
            match das_donas.as_slice() {
                [g] if aqui => grupos.unir(*g, r),
                [] if aqui => {
                    if let (Some(d), None) = (candidatas.next().copied(), candidatas.next()) {
                        vazias.retain(|x| x.id != d.id);
                        do_grupo.insert(r, vec![d]);
                    }
                }
                _ => {}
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
            saida.push(self.grupo(&nos, &ligas, &papeis, &ds, &soltos));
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
                forma_dos_nos(&[&p], &[])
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
            FormaDosNos::Lista { .. } | FormaDosNos::ListaDupla { .. } => Corpo::Lista {
                nos: Vec::new(),
                dupla: matches!(forma, FormaDosNos::ListaDupla { .. }),
                volta: None,
                inicio: campo,
                fim: None,
                passeio: Some(Passeio::default()),
            },
            FormaDosNos::Binaria { .. } | FormaDosNos::Arvore => Corpo::Arvore(Arvore::default()),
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
        papeis: &HashMap<u64, Papeis>,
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
        let mut papeis: HashMap<u64, Papeis> = nos
            .iter()
            .map(|n| (*n, papeis.get(n).cloned().unwrap_or_default()))
            .collect();
        if let Some(f) = explicita {
            for (id, p) in &mut papeis {
                if let Some(no) = self.montao.get(id).copied() {
                    self.papeis_da_marca(f, no, p);
                }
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
        for s in daqui.iter().filter(|s| !s.espera) {
            nomear(s.no, s.nome.clone());
        }
        // `isto` só interessa quando nada mais diz qual é o nó
        for v in nomes.values_mut() {
            if v.len() > 1 {
                v.retain(|n| &**n != "isto");
            }
        }

        let todas: Vec<Liga> = nos
            .iter()
            .flat_map(|n| ligas.get(n).into_iter().flatten().cloned())
            .collect();
        let mut distintos: Vec<&Papeis> = Vec::new();
        for n in nos {
            if !distintos.contains(&&papeis[n]) {
                distintos.push(&papeis[n]);
            }
        }
        let (forma, porque) = match explicita {
            Some(f) => match forma_do_nome(f) {
                FormaDosNos::Ligados => forma_dos_nos(&distintos, &todas),
                f => (f.com_campos(&distintos), String::new()),
            },
            None => forma_dos_nos(&distintos, &todas),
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
        let g = Grupo {
            papeis: &papeis,
            nomes: &nomes,
            lista: matches!(
                forma,
                FormaDosNos::Lista { .. } | FormaDosNos::ListaDupla { .. }
            ),
            ligas: &todas,
        };
        let corpo = match &forma {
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
            FormaDosNos::Grafo => self.nos_ligados(nos, &g, false),
            FormaDosNos::Ligados => self.nos_ligados(nos, &g, true),
        };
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
        Ligada {
            id,
            nomes: nomes_do_item,
            espera,
            desenho: self.pronto(dona, id, &forma, corpo, porque),
            cobre,
        }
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
            Visto::Ref(x) if matches!(self.montao.get(x), Some(Caixa::Objeto { .. })) => Some(*x),
            _ => None,
        }
    }

    fn lista_do_passo(
        &self,
        nos: &[u64],
        g: &Grupo<'_>,
        proximo: &str,
        anterior: Option<&str>,
        inicio: Option<u64>,
        entradas: &[u64],
    ) -> Corpo {
        let andar = |de: u64| -> Vec<u64> {
            let mut v = Vec::new();
            let mut x = Some(de);
            while let Some(id) = x {
                if v.contains(&id) || v.len() >= MAXIMO_NOS {
                    break;
                }
                v.push(id);
                x = self.seguir(id, proximo);
            }
            v
        };
        // o começo: o campo da estrutura ou, sem ela, o nó em que ninguém
        // chega que leva à sequência mais comprida (o mais antigo no empate)
        let chegam: HashSet<u64> = g
            .ligas
            .iter()
            .filter(|l| l.campo == proximo && l.de != l.para)
            .map(|l| l.para)
            .collect();
        let maior = |xs: &mut dyn Iterator<Item = u64>| {
            xs.map(|x| (andar(x).len(), std::cmp::Reverse(x)))
                .max()
                .map(|(_, x)| x.0)
        };
        let livres: Vec<u64> = nos
            .iter()
            .copied()
            .filter(|n| !chegam.contains(n))
            .collect();
        let cabeca = inicio
            .or_else(|| maior(&mut entradas.iter().copied()))
            .or_else(|| maior(&mut livres.iter().copied()))
            .unwrap_or(nos[0]);
        let sequencia = andar(cabeca);
        let lugar: HashMap<u64, usize> =
            sequencia.iter().enumerate().map(|(i, n)| (*n, i)).collect();
        let ultimo = *sequencia.last().expect("tem a cabeça");
        let depois = self.seguir(ultimo, proximo);
        let volta = depois.and_then(|x| lugar.get(&x).copied());
        let mut elementos: Vec<Elemento> =
            sequencia.iter().map(|n| self.no_do_passo(*n, g)).collect();
        if volta.is_none() && depois.is_some() {
            // passou do que cabe no desenho: conta o que falta
            let mut faltam = 0usize;
            let mut vistos: HashSet<u64> = sequencia.iter().copied().collect();
            let mut x = depois;
            while let Some(id) = x {
                if !vistos.insert(id) {
                    break;
                }
                faltam += 1;
                x = self.seguir(id, proximo);
            }
            elementos.push(super::extrair::reticencias(faltam));
        }
        let mut postos: HashSet<u64> = sequencia.iter().copied().collect();
        let mut ramos = Vec::new();
        let resto: Vec<u64> = livres
            .iter()
            .chain(nos)
            .copied()
            .filter(|n| !postos.contains(n))
            .collect();
        if volta.is_some() || depois.is_none() {
            for n in resto {
                if postos.contains(&n) {
                    continue;
                }
                let mut ramo = Ramo::default();
                let mut x = Some(n);
                while let Some(id) = x {
                    if let Some(i) = lugar.get(&id) {
                        ramo.alvo = Some(*i);
                        break;
                    }
                    if !postos.insert(id) {
                        break;
                    }
                    ramo.nos.push(self.no_do_passo(id, g));
                    x = self.seguir(id, proximo);
                }
                ramos.push(ramo);
            }
        }
        let anteriores = anterior
            .map(|a| {
                sequencia
                    .iter()
                    .map(|n| self.seguir(*n, a).and_then(|x| lugar.get(&x).copied()))
                    .collect()
            })
            .unwrap_or_default();
        Corpo::Lista {
            nos: elementos,
            dupla: anterior.is_some(),
            volta,
            inicio: g
                .nomes
                .get(&cabeca)
                .and_then(|v| v.first())
                .map(|n| n.to_string())
                .unwrap_or_default(),
            fim: None,
            passeio: Some(Passeio {
                ramos,
                anteriores,
                setas: sequencia
                    .iter()
                    .map(|n| self.uso_da_ligacao(*n, proximo))
                    .collect(),
            }),
        }
    }

    // ----- árvore --------------------------------------------------------------------

    fn arvore_do_passo(
        &self,
        nos: &[u64],
        g: &Grupo<'_>,
        lados: Option<(&String, &String)>,
        raiz: Option<u64>,
        entradas: &[u64],
    ) -> Corpo {
        let mut a = Arvore {
            binaria: lados.is_some(),
            ..Default::default()
        };
        let mut vistos: HashMap<u64, usize> = HashMap::new();
        let filhos_de = |id: u64| -> Vec<(Option<u64>, String)> {
            match lados {
                Some((e, d)) => vec![
                    (self.seguir(id, e), e.clone()),
                    (self.seguir(id, d), d.clone()),
                ],
                None => {
                    let pai = g.papeis[&id].pai.as_deref();
                    g.ligas
                        .iter()
                        .filter(|l| l.de == id && pai != Some(&*l.campo))
                        .map(|l| (Some(l.para), l.campo.clone()))
                        .collect()
                }
            }
        };
        let chegam: HashSet<u64> = nos
            .iter()
            .flat_map(|n| filhos_de(*n).into_iter().filter_map(|(x, _)| x))
            .collect();
        let livres = nos.iter().copied().filter(|n| !chegam.contains(n));
        let comecos: Vec<u64> = raiz
            .into_iter()
            .chain(entradas.iter().copied().filter(|n| !chegam.contains(n)))
            .chain(livres)
            .chain(nos.iter().copied())
            .collect();
        for r in comecos {
            if vistos.contains_key(&r) {
                continue;
            }
            // pilha explícita: uma árvore torta tem um nível por nó
            let indice = self.por_no(r, g, &mut a, &mut vistos, Usado::Nao);
            a.raizes.push(indice);
            let mut fila = std::collections::VecDeque::from([(r, indice)]);
            while let Some((id, i)) = fila.pop_front() {
                let mut lugares = Vec::new();
                for (filho, campo) in filhos_de(id) {
                    let Some(f) = filho else {
                        lugares.push(None);
                        continue;
                    };
                    let uso = self.uso_da_ligacao(id, &campo);
                    if vistos.contains_key(&f) {
                        // já está no desenho: uma volta, sem repetir o nó
                        let mut el = self.no_do_passo(f, g);
                        el.texto = format!("↺ {}", el.texto);
                        el.id = None;
                        el.nomes.clear();
                        el.uso = Usado::Nao;
                        a.nos.push(No {
                            el,
                            uso_ligacao: uso,
                            filhos: Vec::new(),
                        });
                        lugares.push(Some(a.nos.len() - 1));
                    } else if a.nos.len() >= MAXIMO_NOS {
                        a.nos.push(No {
                            el: super::extrair::reticencias(self.abaixo(f, &filhos_de, &vistos)),
                            uso_ligacao: Usado::Nao,
                            filhos: Vec::new(),
                        });
                        lugares.push(Some(a.nos.len() - 1));
                    } else {
                        let k = self.por_no(f, g, &mut a, &mut vistos, uso);
                        lugares.push(Some(k));
                        fila.push_back((f, k));
                    }
                }
                a.nos[i].filhos = lugares;
            }
        }
        Corpo::Arvore(a)
    }

    fn por_no(
        &self,
        id: u64,
        g: &Grupo<'_>,
        a: &mut Arvore,
        vistos: &mut HashMap<u64, usize>,
        uso_ligacao: Usado,
    ) -> usize {
        vistos.insert(id, a.nos.len());
        a.nos.push(No {
            el: self.no_do_passo(id, g),
            uso_ligacao,
            filhos: Vec::new(),
        });
        a.nos.len() - 1
    }

    /// Quantos nós há de `id` para baixo.
    fn abaixo(
        &self,
        id: u64,
        filhos: &dyn Fn(u64) -> Vec<(Option<u64>, String)>,
        vistos: &HashMap<u64, usize>,
    ) -> usize {
        let mut contados = HashSet::new();
        let mut fila = vec![id];
        while let Some(x) = fila.pop() {
            if !vistos.contains_key(&x) && contados.insert(x) {
                fila.extend(filhos(x).into_iter().filter_map(|(f, _)| f));
            }
        }
        contados.len()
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
        let pares: HashSet<(u64, u64)> = g.ligas.iter().map(|l| (l.de, l.para)).collect();
        let dirigido = com_nomes || !g.ligas.iter().all(|l| pares.contains(&(l.para, l.de)));
        for l in g.ligas {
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

/// O que o desenho de um grupo precisa saber dos nós.
struct Grupo<'g> {
    papeis: &'g HashMap<u64, Papeis>,
    nomes: &'g HashMap<u64, Vec<Txt>>,
    lista: bool,
    ligas: &'g [Liga],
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
            FormaDosNos::Lista { .. } => "lista",
            FormaDosNos::ListaDupla { .. } => "lista_dupla",
            FormaDosNos::Binaria { .. } | FormaDosNos::Arvore => "árvore",
            FormaDosNos::Grafo => "grafo",
            FormaDosNos::Ligados => "nós ligados",
        }
    }
}
