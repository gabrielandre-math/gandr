//! A lista e a árvore que o programa guarda em vetores: `prox[i]` diz quem vem
//! depois do nó `i`, `esq[i]` e `dir[i]` quem são os filhos dele, e `chave[i]`
//! o que ele guarda. Cada casa vira um nó, e o desenho é o mesmo dos nós feitos
//! de objetos. Quem diz que os vetores são isso é o código (`em_nos`, em
//! [`indicios`](super::indicios)).

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::extrair::{sem_aspas, Ctx};
use super::indicios::{nome_da_funcao, Papel};
use super::ligados::Solto;
use super::no_codigo::Papeis;
use super::reconhecer::{Classes, TipoCampo};
use super::{Corpo, Desenho, Elemento};
use crate::{Caixa, Retrato, Txt, Visto};

/// Mais do que isto não cabe na tela de um jeito que dê para seguir.
const NOS: usize = 40;
/// Mais do que isto, o vetor é o dos baldes de uma tabela, ou o das saídas de
/// cada vértice.
const COMECOS: usize = 6;
/// O número de cada nó, longe dos números dos objetos.
const DOS_NOS: u64 = 1 << 43;

/// Os vetores que formam uma estrutura só.
struct Grupo<'a> {
    familia: usize,
    casas: usize,
    /// Os que guardam o número de outro nó, e os que guardam o que ele tem.
    ligacoes: Vec<(u64, String, &'a [Visto])>,
    dados: Vec<(u64, String, &'a [Visto])>,
    zero_e_ninguem: bool,
}

/// O que se achou de uma família de vetores.
pub(super) struct NosEmVetores {
    /// O vetor que leva o desenho junto dele.
    pub primeiro: u64,
    pub vetores: Vec<u64>,
    /// Nenhum, enquanto a estrutura não tem nó.
    pub desenho: Option<Desenho>,
}

impl Grupo<'_> {
    /// O nó que o número diz.
    fn no(&self, v: &Visto) -> Option<usize> {
        let Visto::Simples { texto, tipo } = v else {
            return None;
        };
        let i: usize = texto.parse().ok().filter(|_| *tipo == "inteiro")?;
        (i < self.casas && !(self.zero_e_ninguem && i == 0 && !self.usada(0))).then_some(i)
    }

    /// Alguém escreveu nesta casa? `0`, `-1`, `""` e nulo são o que um vetor
    /// novo tem.
    fn usada(&self, i: usize) -> bool {
        let vale = |v: &Visto| match v {
            Visto::Simples { texto, .. } => !matches!(
                texto.as_str(),
                "0" | "0.0" | "-1" | "\"\"" | "nulo" | "falso"
            ),
            Visto::Ref(_) => true,
        };
        let todos = self.ligacoes.iter().chain(&self.dados);
        todos.filter_map(|(.., xs)| xs.get(i)).any(vale)
    }

    fn id(&self, i: usize) -> u64 {
        DOS_NOS + self.ligacoes[0].0 * 4096 + i as u64
    }

    fn casa_de(&self, id: u64) -> usize {
        ((id - DOS_NOS) % 4096) as usize
    }
}

impl<'a> Ctx<'a> {
    /// As listas e árvores guardadas em vetores neste passo.
    pub(super) fn nos_em_vetores(&self, r: &Retrato, todos: &Papeis<'_>) -> Vec<NosEmVetores> {
        let mut grupos: BTreeMap<usize, Vec<u64>> = BTreeMap::new();
        for (id, ps) in todos {
            if let Some(f) = ps.iter().find(|p| p.em_nos).and_then(|p| p.posicoes) {
                grupos.entry(f).or_default().push(*id);
            }
        }
        let mut saida = Vec::new();
        for (familia, mut ids) in grupos {
            ids.sort_unstable();
            let Some(g) = self.grupo_de_vetores(r, familia, &ids, todos) else {
                continue;
            };
            // sem uma forma certa, cada vetor segue o caminho dele
            if let Some(desenho) = self.desenho_do_grupo(r, &g, todos) {
                saida.push(NosEmVetores {
                    primeiro: ids[0],
                    desenho,
                    vetores: ids,
                });
            }
        }
        saida
    }

    fn grupo_de_vetores(
        &self,
        r: &Retrato,
        familia: usize,
        ids: &[u64],
        todos: &Papeis<'_>,
    ) -> Option<Grupo<'a>> {
        let vetor = |id: &u64| match self.montao.get(id).copied() {
            Some(Caixa::Vetor(xs)) => {
                let simples = xs.iter().all(|x| matches!(x, Visto::Simples { .. }));
                simples.then_some((*id, self.nome_dela(r, *id)?, xs.as_slice()))
            }
            _ => None,
        };
        let ligacoes: Vec<_> = ids.iter().map(vetor).collect::<Option<_>>()?;
        let casas = ligacoes[0].2.len();
        let nomes: BTreeSet<&String> = ligacoes.iter().map(|l| &l.1).collect();
        if casas == 0 || casas > 4096 || nomes.len() < ligacoes.len() {
            return None;
        }
        let iguais = ligacoes.iter().all(|l| l.2.len().abs_diff(casas) <= 1);
        if !iguais || ligacoes.len() > 4 {
            return None;
        }
        let do_no = |ps: &[&Papel]| {
            ps.iter()
                .any(|p| p.posicoes == Some(familia) && !p.em_nos && p.rede.is_none())
        };
        let mut dos_dados: Vec<&u64> = todos
            .iter()
            .filter(|(id, ps)| !ids.contains(id) && do_no(ps))
            .map(|(id, _)| id)
            .collect();
        dos_dados.sort_unstable();
        let dados = dos_dados.into_iter().filter_map(vetor);
        let dados = dados.filter(|d| d.2.len().abs_diff(casas) <= 1).collect();
        Some(Grupo {
            familia,
            casas,
            zero_e_ninguem: todos[&ids[0]].iter().any(|p| p.zero_e_ninguem),
            ligacoes,
            dados,
        })
    }

    /// Quem o programa tem na mão: a variável, o nó e se ela é da função de
    /// agora, de uma que espera ou de fora de todas.
    fn na_mao(
        &self,
        r: &Retrato,
        g: &Grupo<'_>,
        todos: &Papeis<'_>,
    ) -> (Vec<(Solto, bool)>, bool) {
        let ind = &self.classes.indicios;
        let mut v: Vec<(Solto, bool)> = Vec::new();
        // uma variável que existe o programa inteiro guarda o começo?
        let mut guarda = false;
        let topo = r.quadros.len().saturating_sub(1);
        let mut por = |dono: &str, nome: &str, x: &Visto, espera: bool, de_fora: bool| {
            if !ind.eh_da_familia(dono, nome, &[g.familia]) {
                return;
            }
            let conta = ind.conta(dono, nome);
            guarda |= !conta && (dono.is_empty() || dono.starts_with('.'));
            if let Some(i) = g.no(x) {
                let s = Solto {
                    no: g.id(i),
                    nome: nome.to_string(),
                    espera,
                    de_fora,
                };
                v.push((s, conta));
            }
        };
        for (n, x) in &r.globais {
            por("", n, x, false, true);
        }
        for (_, c) in &r.montao {
            if let Caixa::Objeto { classe, campos } = &**c {
                for (n, x) in campos {
                    por(&format!(".{classe}"), n, x, false, true);
                }
            }
        }
        let comecos = self.comecos_guardados(r, g, todos);
        guarda |= !comecos.is_empty();
        v.extend(comecos.into_iter().map(|s| (s, false)));
        let mut por = |dono: &str, nome: &str, x: &Visto, espera: bool, de_fora: bool| {
            if !ind.eh_da_familia(dono, nome, &[g.familia]) {
                return;
            }
            let conta = ind.conta(dono, nome);
            guarda |= !conta && (dono.is_empty() || dono.starts_with('.'));
            if let Some(i) = g.no(x) {
                let s = Solto {
                    no: g.id(i),
                    nome: nome.to_string(),
                    espera,
                    de_fora,
                };
                v.push((s, conta));
            }
        };
        for (k, q) in r.quadros.iter().enumerate().rev() {
            let funcao = if k == 0 {
                ""
            } else {
                nome_da_funcao(&q.funcao)
            };
            for (n, x) in &q.variaveis {
                por(funcao, n, x, k < topo && k > 0, k < topo);
            }
        }
        (v, guarda)
    }

    /// `cabeca[qual]`: cada casa de um vetor (ou de um dicionário) guarda o
    /// começo de uma lista. São tantas listas quantas casas.
    fn comecos_guardados(&self, r: &Retrato, g: &Grupo<'_>, todos: &Papeis<'_>) -> Vec<Solto> {
        let guarda = |ps: &[&Papel]| {
            let diz_no = |p: &Papel| p.valores == Some(g.familia) && p.posicoes != p.valores;
            ps.iter()
                .any(|p| diz_no(p) && p.escrita && !p.em_nos && p.rede.is_none())
        };
        let mut ids: Vec<&u64> = todos.keys().filter(|id| guarda(&todos[id])).collect();
        ids.sort_unstable();
        let mut v: Vec<Solto> = Vec::new();
        for id in ids {
            let Some(nome) = self.nome_dela(r, *id) else {
                continue;
            };
            let casas: Vec<(String, &Visto)> = match self.montao.get(id).copied() {
                Some(Caixa::Vetor(xs)) => {
                    let casas = xs.iter().enumerate();
                    casas.map(|(i, x)| (i.to_string(), x)).collect()
                }
                Some(Caixa::Dicionario(xs)) => {
                    xs.iter().map(|(k, x)| (self.resumo(k), x)).collect()
                }
                _ => continue,
            };
            if casas.len() > COMECOS {
                continue;
            }
            v.extend(casas.into_iter().filter_map(|(casa, x)| {
                Some(Solto {
                    no: g.id(g.no(x)?),
                    nome: format!("{nome}[{casa}]"),
                    espera: false,
                    de_fora: true,
                })
            }));
        }
        v
    }

    fn desenho_do_grupo(
        &self,
        r: &Retrato,
        g: &Grupo<'_>,
        todos: &Papeis<'_>,
    ) -> Option<Option<Desenho>> {
        let (na_mao, guarda) = self.na_mao(r, g, todos);
        // os nós a que se chega a partir das variáveis; sem uma que guarde o
        // começo, todas as casas já usadas
        let mut fila: Vec<usize> = match guarda {
            true => na_mao
                .iter()
                .filter(|(_, conta)| !conta)
                .map(|(s, _)| g.casa_de(s.no))
                .collect(),
            false => (0..g.casas).filter(|i| g.usada(*i)).collect(),
        };
        let mut nos: BTreeSet<usize> = BTreeSet::new();
        while let Some(i) = fila.pop() {
            if nos.insert(i) {
                let daqui = g.ligacoes.iter().filter_map(|(.., xs)| g.no(xs.get(i)?));
                fila.extend(daqui);
            }
        }
        if nos.is_empty() {
            return Some(None);
        }
        if nos.len() > NOS {
            return None;
        }

        // as casas como objetos, para o desenho ser o dos nós feitos de objetos
        let classe = format!("casas {}", g.familia);
        let mut classes = Classes::default();
        let de_no = || TipoCampo::Classe(classe.clone());
        let campos = g.ligacoes.iter().map(|l| (l.1.clone(), de_no()));
        let dados = g.dados.iter().map(|d| (d.1.clone(), TipoCampo::Outro));
        classes.declarar(&classe, Vec::new(), campos.chain(dados).collect());
        let nulo = || Visto::Simples {
            texto: "nulo".into(),
            tipo: "nulo",
        };
        let mut r2 = Retrato::default();
        for &i in &nos {
            let mut campos: Vec<(Txt, Visto)> = Vec::new();
            for (_, n, xs) in &g.ligacoes {
                let para = xs.get(i).and_then(|x| g.no(x));
                campos.push((
                    Txt::from(n.as_str()),
                    para.map_or_else(nulo, |p| Visto::Ref(g.id(p))),
                ));
            }
            for (_, n, xs) in &g.dados {
                let v = xs.get(i).cloned().unwrap_or_else(nulo);
                campos.push((Txt::from(n.as_str()), v));
            }
            let caixa = Caixa::Objeto {
                classe: Txt::from(classe.as_str()),
                campos,
            };
            r2.montao.push((g.id(i), Rc::new(caixa)));
        }
        for (id, n, _) in g.ligacoes.iter().chain(&g.dados) {
            let Some(m) = self.usos.and_then(|u| u.casas.get(id)) else {
                continue;
            };
            for (casas, escrita) in [(&m.lidas, false), (&m.escritas, true)] {
                for i in casas.iter().filter(|i| nos.contains(i)) {
                    let usos = r2.usos.campos.entry(g.id(*i)).or_default();
                    usos.push((Txt::from(n.as_str()), escrita));
                }
            }
        }
        // a forma que vale é a que os vetores têm na maior parte da execução
        *classes.votos.borrow_mut() = self.classes.votos.borrow_mut().take();
        classes
            .formas
            .borrow_mut()
            .clone_from(&self.classes.formas.borrow());
        r2.classes = Rc::new(classes);

        let soltos: Vec<Solto> = na_mao
            .into_iter()
            .map(|(s, _)| s)
            .filter(|s| nos.contains(&g.casa_de(s.no)))
            .collect();
        // com o começo guardado, quem não tem nome é alcançado pelas ligações
        let sem_nome = nos.iter().filter(|_| !guarda).map(|&i| Solto {
            no: g.id(i),
            nome: String::new(),
            espera: true,
            de_fora: false,
        });
        let soltos = soltos.into_iter().chain(sem_nome).collect();
        let mut ctx = Ctx::novo(&r2);
        ctx.usos = Some(&r2.usos);
        ctx.cena = true;
        let feito = ctx.ligadas(Vec::new(), soltos).into_iter().next();
        *self.classes.votos.borrow_mut() = r2.classes.votos.borrow_mut().take();
        let mut d = feito?.desenho;

        let tem_dados = !g.dados.is_empty();
        let numerar_na_fila = |e: &mut Elemento| {
            let Some(id) = e.id else { return };
            let i = g.casa_de(id);
            e.texto = match e.texto.as_str() {
                _ if !tem_dados => i.to_string(),
                "\"\"" | "" | "nulo" => i.to_string(),
                t => format!("{i}: {t}"),
            };
        };
        match &mut d.corpo {
            Corpo::Lista { nos, passeio, .. } => {
                nos.iter_mut().for_each(numerar_na_fila);
                let do_passo = passeio.iter_mut().flat_map(|p| &mut p.nos);
                do_passo.for_each(|n| numerar_na_fila(&mut n.el));
            }
            Corpo::Arvore(a) => {
                for no in &mut a.nos {
                    let Some(id) = no.el.id else { continue };
                    let i = g.casa_de(id);
                    if !tem_dados {
                        no.el.texto = i.to_string();
                        continue;
                    }
                    let casa = format!("casa {i}");
                    no.el.rotulo = Some(match no.el.rotulo.take() {
                        Some(r) => format!("{casa}\n{r}"),
                        None => casa,
                    });
                    no.el.anotado = true;
                }
            }
            // sem uma forma certa, os vetores dizem melhor
            _ => return None,
        }
        let nomes: Vec<String> = g.ligacoes.iter().map(|l| sem_aspas(&l.1)).collect();
        d.titulo = match nomes.split_last() {
            Some((u, r)) if !r.is_empty() => format!("{} e {u}", r.join(", ")),
            _ => nomes.concat(),
        };
        Some(Some(d))
    }
}
