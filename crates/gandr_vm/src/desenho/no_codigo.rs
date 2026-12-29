//! O desenho das estruturas que o código revela pelo uso (veja
//! [`indicios`](super::indicios)): o grafo guardado em matriz, em lista de
//! listas ou em lista de ligações, e a árvore guardada num vetor. Só o modo de
//! assistir usa; o painel do passo a passo segue os nomes, como sempre.

use std::collections::{HashMap, HashSet};

use super::cena::chaves_de;
use super::extrair::{sem_aspas, Ctx};
use super::indicios::{nome_da_funcao, Papel, Parte, RedeNoCodigo, Rumo};
use super::redes::{liga, normal, Rede, NOME_DO_VERTICE, PESO};
use super::{Arvore, Corpo, Desenho, Elemento, No, Pintura, Usado};
use crate::{Caixa, QuadroVisto, Retrato, Txt, Visto};

/// Mais do que isto vira um novelo que ninguém segue.
const VERTICES: usize = 26;
const LIGACOES: usize = 70;
/// Nós da árvore de um vetor desenhados de uma vez: cinco andares.
const NOS: usize = 31;
/// Os nós de uma árvore em que os valores não andam têm um número próprio,
/// longe dos números dos objetos.
const DAS_CASAS: u64 = 1 << 42;

pub(super) type Papeis<'p> = HashMap<u64, Vec<&'p Papel>>;

/// As estruturas que falam dos mesmos vértices.
#[derive(Default)]
struct Companheiras {
    nomes: Option<(u64, Vec<String>)>,
    /// Quem já foi visitado, pelo número ou pelo texto.
    vistos: Option<HashSet<String>>,
    /// De onde o programa chegou em cada vértice.
    pais: Option<Vec<(String, String)>>,
    /// Quantas casas elas têm.
    casas: usize,
    /// Quem já foi alcançado, quando só um vetor de números o diz.
    pelo_numero: Option<HashSet<String>>,
    /// O número que cada vetor guarda para cada vértice (`dist`, `cor`): o
    /// objeto do montão e o texto de cada chave.
    notas: Vec<(u64, Vec<(String, String)>)>,
    /// Os itens que o programa foi escolhendo entre as ligações.
    escolhidos: Option<Vec<Visto>>,
    /// Quantas raízes tem a floresta que junta os vértices em grupos.
    grupos: Option<usize>,
}

/// Vetores de números que cabem embaixo de cada vértice.
const NOTAS: usize = 2;

/// Um número que quer dizer "ainda não".
fn ainda_nao(v: &Visto) -> bool {
    match v {
        Visto::Simples { texto, tipo } => {
            *tipo == "nulo" || texto.starts_with('-') || texto.contains("infinit")
        }
        Visto::Ref(_) => false,
    }
}

/// Quem não é vértice nenhum: `-1`, nulo e, se o programa o usa assim, o zero.
fn ninguem(v: &Visto, zero: bool) -> bool {
    ainda_nao(v) || zero && inteiro(v) == Some(0)
}

fn numero_ou_nada(v: &Visto) -> bool {
    matches!(v, Visto::Simples { tipo, .. } if matches!(*tipo, "inteiro" | "real" | "nulo"))
}

fn inteiro(v: &Visto) -> Option<i64> {
    match v {
        Visto::Simples { texto, tipo } if *tipo == "inteiro" => texto.parse().ok(),
        _ => None,
    }
}

fn posicao(v: &Visto, n: usize) -> Option<usize> {
    inteiro(v)
        .and_then(|i| usize::try_from(i).ok())
        .filter(|i| *i < n)
}

fn eh_tipo(v: &Visto, qual: &str) -> bool {
    matches!(v, Visto::Simples { tipo, .. } if *tipo == qual)
}

fn numero(i: usize) -> Visto {
    Visto::Simples {
        texto: i.to_string(),
        tipo: "inteiro",
    }
}

impl<'a> Ctx<'a> {
    pub(super) fn parte<'v>(&self, x: &'v Visto, p: &Parte) -> Option<&'v Visto>
    where
        'a: 'v,
    {
        match (p, self.caixa(x)) {
            (Parte::Inteiro, _) => Some(x),
            (Parte::Lugar(k), Some(Caixa::Tupla(xs) | Caixa::Vetor(xs))) => xs.get(*k),
            (Parte::Campo(n), Some(Caixa::Objeto { campos, .. })) => {
                campos.iter().find(|(c, _)| **c == **n).map(|(_, v)| v)
            }
            _ => None,
        }
    }

    /// O peso de um item que não é só um vértice.
    fn peso_do_item<'v>(&self, x: &'v Visto, pontas: &[&Parte]) -> Option<&'v Visto>
    where
        'a: 'v,
    {
        let conta = |v: &Visto| eh_tipo(v, "inteiro") || eh_tipo(v, "real");
        match self.caixa(x)? {
            Caixa::Tupla(xs) | Caixa::Vetor(xs) => xs
                .iter()
                .enumerate()
                .find(|(k, v)| !pontas.contains(&&Parte::Lugar(*k)) && conta(v))
                .map(|(_, v)| v),
            Caixa::Objeto { campos, .. } => {
                let livre = |c: &str| {
                    !pontas
                        .iter()
                        .any(|p| matches!(p, Parte::Campo(n) if n == c))
                };
                let de_peso = PESO.iter().find_map(|n| {
                    campos
                        .iter()
                        .find(|(c, v)| normal(c) == *n && livre(c) && conta(v))
                });
                de_peso
                    .or_else(|| campos.iter().find(|(c, v)| livre(c) && conta(v)))
                    .map(|(_, v)| v)
            }
            _ => None,
        }
    }

    /// O que um vetor (ou dicionário) com um número por vértice conta sobre
    /// eles: o número, quem já foi alcançado e quem é o chefe de quem.
    fn anotar_companheira(
        &self,
        r: &mut Companheiras,
        x: u64,
        papeis: &[&Papel],
        pares: &[(String, &Visto)],
    ) {
        if pares.is_empty() || !pares.iter().all(|(_, v)| numero_ou_nada(v)) {
            return;
        }
        if papeis.iter().any(|p| p.sobe) {
            let raiz = |(k, v): &&(String, &Visto)| {
                ainda_nao(v) || matches!(v, Visto::Simples { texto, .. } if texto == k)
            };
            r.grupos.get_or_insert(pares.iter().filter(raiz).count());
            return;
        }
        let sabe = |f: fn(&Papel) -> bool| papeis.iter().any(|p| f(p));
        let feitos: Option<HashSet<String>> = if sabe(|p| p.espera_negativo) {
            let ja = pares.iter().filter(|(_, v)| !ainda_nao(v));
            Some(ja.map(|(k, _)| k.clone()).collect())
        } else if sabe(|p| p.espera_zero && p.escrita) {
            let ja = pares
                .iter()
                .filter(|(_, v)| !matches!(v, Visto::Simples { texto, .. } if eh_zero(texto)));
            Some(ja.map(|(k, _)| k.clone()).collect())
        } else {
            None
        };
        if let Some(feitos) = feitos {
            r.pelo_numero.get_or_insert(feitos);
        }
        // quem é filho de quem já é a ligação acesa
        let de_pai = papeis.iter().any(|p| p.posicoes == p.valores);
        if !de_pai && sabe(|p| p.escrita) {
            let textos = pares.iter().map(|(k, v)| {
                // um número negativo só quer dizer "ainda não" quando o
                // programa pergunta por ele
                let vale = !sabe(|p| p.espera_negativo)
                    && matches!(v, Visto::Simples { tipo, texto } if *tipo != "nulo" && !texto.contains("infinit"));
                let t = match ainda_nao(v) && !vale {
                    true => "?".to_string(),
                    false => match self.limite(v) {
                        Some(t) => t.to_string(),
                        None => self.resumo(v),
                    },
                };
                (k.clone(), t)
            });
            r.notas.push((x, textos.collect()));
        }
    }

    /// Os textos de um vetor, quando cada um é o nome de uma posição só.
    fn nomes_do_vetor(&self, ys: &[Visto]) -> Option<Vec<String>> {
        let nomes = ys.iter().map(|y| match y {
            Visto::Simples { tipo, .. } if *tipo == "texto" => sem_aspas(&self.resumo(y)),
            _ => {
                let t = self.resumo(y);
                let letra = t.strip_prefix('`').and_then(|t| t.strip_suffix('`'));
                letra.unwrap_or(&t).to_string()
            }
        });
        let nomes: Vec<String> = nomes.collect();
        let sem_repetir: HashSet<&String> = nomes.iter().collect();
        (sem_repetir.len() == nomes.len()).then_some(nomes)
    }

    /// O nome de cada linha (ou de cada coluna) de uma tabela: o do vetor de
    /// textos que o programa lê na mesma posição.
    pub(super) fn nomes_das_posicoes(
        &self,
        familias: &[usize],
        n: usize,
        todos: &Papeis<'_>,
    ) -> Option<Vec<String>> {
        let mut achados: Vec<Vec<String>> = Vec::new();
        for (x, papeis) in todos {
            let daqui = |p: &&Papel| p.posicoes.is_some_and(|f| familias.contains(&f));
            if !papeis.iter().any(daqui) || papeis.iter().any(|p| p.troca || p.escrita) {
                continue;
            }
            let Some(Caixa::Vetor(ys)) = self.montao.get(x).copied() else {
                continue;
            };
            let texto = |y: &Visto| eh_tipo(y, "texto") || eh_tipo(y, "caractere");
            if n > 1 && ys.len() == n && ys.iter().all(texto) {
                achados.push(self.nomes_do_vetor(ys)?);
            }
        }
        // dois vetores de nomes: não se sabe qual vale
        achados.pop().filter(|_| achados.is_empty())
    }

    fn companheiras(
        &self,
        topo: Option<&QuadroVisto>,
        id: u64,
        familias: &[usize],
        n: usize,
        todos: &Papeis<'_>,
    ) -> Companheiras {
        let mut r = Companheiras::default();
        let ligacoes: Option<usize> = todos
            .get(&id)
            .and_then(|ps| {
                ps.iter()
                    .find(|p| matches!(p.rede, Some(RedeNoCodigo::Arestas { .. })))
            })
            .and_then(|p| p.valores);
        let mut ids: Vec<&u64> = todos.keys().filter(|x| **x != id).collect();
        // de dois vetores que dizem o mesmo (o `pai` desta busca e o da
        // anterior), vale o que a função de agora tem na mão, ou o mais novo
        let na_mao: HashSet<u64> = topo
            .into_iter()
            .flat_map(|q| &q.variaveis)
            .filter_map(|(_, v)| match v {
                Visto::Ref(id) => Some(*id),
                _ => None,
            })
            .collect();
        ids.sort_by_key(|x| (!na_mao.contains(x), std::cmp::Reverse(**x)));
        let daqui = |f: Option<usize>| f.is_some_and(|f| familias.contains(&f));
        for x in ids {
            let papeis = &todos[x];
            let por_posicao = papeis.iter().any(|p| daqui(p.posicoes));
            let por_valor = papeis.iter().any(|p| daqui(p.valores));
            if ligacoes.is_some() && papeis.iter().any(|p| p.valores == ligacoes && p.so_ganha) {
                if let Some(Caixa::Vetor(ys)) = self.montao.get(x).copied() {
                    r.escolhidos.get_or_insert(ys.clone());
                }
                continue;
            }
            if !por_posicao && !por_valor {
                continue;
            }
            match self.montao.get(x).copied() {
                Some(Caixa::Vetor(ys)) if por_posicao && !ys.is_empty() => {
                    r.casas = r.casas.max(ys.len());
                    if n > 0 && ys.len() != n {
                        continue;
                    }
                    if ys
                        .iter()
                        .all(|y| eh_tipo(y, "texto") || eh_tipo(y, "caractere"))
                    {
                        // os nomes não mudam no meio: os do vetor mais antigo
                        if let Some(nomes) = self.nomes_do_vetor(ys) {
                            if r.nomes.as_ref().is_none_or(|(outro, _)| x < outro) {
                                r.nomes = Some((*x, nomes));
                            }
                        }
                    } else if ys.iter().all(|y| eh_tipo(y, "lógico")) {
                        let vistos = r.vistos.get_or_insert_with(HashSet::new);
                        for (i, y) in ys.iter().enumerate() {
                            if matches!(y, Visto::Simples { texto, .. } if texto == "verdadeiro") {
                                vistos.insert(i.to_string());
                            }
                        }
                    } else if por_valor
                        && papeis
                            .iter()
                            .all(|p| p.rede.is_none() && !p.sobe && !p.so_ganha)
                    {
                        let pais = ys.iter().enumerate().filter_map(|(i, y)| {
                            posicao(y, ys.len())
                                .filter(|p| *p != i)
                                .map(|p| (p.to_string(), i.to_string()))
                        });
                        r.pais.get_or_insert(pais.collect());
                    }
                    if papeis.iter().all(|p| p.rede.is_none() && !p.so_ganha) {
                        let pares: Vec<(String, &Visto)> = ys
                            .iter()
                            .enumerate()
                            .map(|(i, y)| (i.to_string(), y))
                            .collect();
                        self.anotar_companheira(&mut r, *x, papeis, &pares);
                    }
                }
                Some(Caixa::Conjunto(ys)) if por_valor => {
                    let vistos = r.vistos.get_or_insert_with(HashSet::new);
                    vistos.extend(ys.iter().map(|y| sem_aspas(&self.texto_de_chave(y))));
                }
                Some(Caixa::Dicionario(ys)) if por_posicao && !ys.is_empty() => {
                    let texto = |v: &Visto| sem_aspas(&self.texto_de_chave(v));
                    if ys.iter().all(|(_, v)| eh_tipo(v, "lógico")) {
                        let vistos = r.vistos.get_or_insert_with(HashSet::new);
                        vistos.extend(
                            ys.iter()
                                .filter(|(_, v)| texto(v) == "verdadeiro")
                                .map(|(k, _)| texto(k)),
                        );
                    } else if por_valor && papeis.iter().all(|p| p.rede.is_none()) {
                        let pais = ys.iter().map(|(k, v)| (texto(v), texto(k)));
                        r.pais.get_or_insert(pais.collect());
                    } else {
                        let pares: Vec<(String, &Visto)> =
                            ys.iter().map(|(k, v)| (texto(k), v)).collect();
                        self.anotar_companheira(&mut r, *x, papeis, &pares);
                    }
                }
                Some(Caixa::Vetor(ys))
                    if por_valor && papeis.iter().any(|p| p.consulta && !p.troca) =>
                {
                    let vistos = r.vistos.get_or_insert_with(HashSet::new);
                    vistos.extend(ys.iter().map(|y| sem_aspas(&self.texto_de_chave(y))));
                }
                _ => {}
            }
        }
        if r.vistos.is_none() {
            r.vistos = r.pelo_numero.take();
        }
        r.notas.sort_by_key(|n| n.0);
        r.notas.truncate(NOTAS);
        r
    }

    /// `inteiro.maximo` e `inteiro.minimo` pelo nome: por extenso eles não
    /// cabem embaixo de um nó.
    pub(super) fn limite(&self, v: &Visto) -> Option<&'static str> {
        match v {
            Visto::Simples { texto, tipo } if self.cena && *tipo == "inteiro" => {
                match texto.parse::<i64>() {
                    Ok(i64::MAX) => Some("máximo"),
                    Ok(i64::MIN) => Some("mínimo"),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Como o programa chama a estrutura agora.
    pub(super) fn nome_dela(&self, r: &Retrato, id: u64) -> Option<String> {
        let eh = |v: &Visto| matches!(v, Visto::Ref(i) if *i == id);
        let nos_quadros = r.quadros.iter().rev().flat_map(|q| &q.variaveis);
        let achado = nos_quadros
            .chain(&r.globais)
            .find(|(_, v)| eh(v))
            .map(|(n, _)| n.to_string());
        achado.or_else(|| {
            r.montao.iter().find_map(|(_, c)| match &**c {
                Caixa::Objeto { campos, .. } => campos
                    .iter()
                    .find(|(_, v)| eh(v))
                    .map(|(n, _)| n.to_string()),
                _ => None,
            })
        })
    }

    /// Embaixo de cada vértice, o número que os outros vetores guardam para
    /// ele: `dist 4`.
    fn notas_nos_vertices(
        &self,
        r: &Retrato,
        com: &Companheiras,
        d: &mut Desenho,
        pelo_numero: bool,
    ) {
        let Corpo::Grafo { vertices, .. } = &mut d.corpo else {
            return;
        };
        for (id, textos) in &com.notas {
            let Some(nome) = self.nome_dela(r, *id) else {
                continue;
            };
            for (i, v) in vertices.iter_mut().enumerate().filter(|(_, v)| !v.resto) {
                let k = match pelo_numero {
                    true => i.to_string(),
                    false => v.texto.clone(),
                };
                let Some((_, t)) = textos.iter().find(|(c, _)| *c == k) else {
                    continue;
                };
                let linha = format!("{nome} {t}");
                v.rotulo = Some(match v.rotulo.take() {
                    Some(r) if v.anotado => format!("{r}\n{linha}"),
                    _ => linha,
                });
                v.anotado = true;
            }
        }
    }

    /// Cada casa diz qual é a próxima, e o programa anda por elas: `c =
    /// prox[c]`, `x = chefe[x]`. O desenho é o do caminho: uma seta de cada
    /// uma para a que ela guarda. Se as casas já são os vértices de um grafo do
    /// programa, é nele que o caminho aparece.
    pub(super) fn caminho_do_papel(
        &self,
        r: &Retrato,
        id: u64,
        c: &'a Caixa,
        todos: &Papeis<'_>,
    ) -> Option<Desenho> {
        let papeis = todos.get(&id)?;
        let papel = papeis.iter().find(|p| p.anda)?;
        // a floresta de um vetor tem desenho próprio; a de um dicionário é esta
        let floresta = papel.sobe && matches!(c, Caixa::Vetor(_));
        if floresta || papel.arvore.is_some() || papel.rede.is_some() {
            return None;
        }
        let familia = papel.posicoes?;
        // um caminho só por família: o de quem veio primeiro
        let antes = |(outro, ps): (&u64, &Vec<&Papel>)| {
            *outro < id && ps.iter().any(|p| p.anda && p.posicoes == Some(familia))
        };
        if todos.iter().any(antes) {
            return None;
        }
        let de_rede = |p: &&Papel| {
            p.vertices == Some(familia)
                || p.sobe && p.posicoes == Some(familia)
                || p.ponta.is_some() && p.valores == Some(familia)
        };
        let da_biblioteca = r.visualizar.iter().any(|(_, f)| f.forma.nome == "grafo");
        let outros = todos.iter().filter(|(outro, _)| **outro != id);
        if da_biblioteca || outros.flat_map(|(_, ps)| ps).any(de_rede) {
            return None;
        }
        let mut rede = Rede {
            porque: "cada casa diz qual é a próxima".into(),
            dirigida: Some(true),
            ..Default::default()
        };
        let familias = [familia];
        let com;
        match c {
            Caixa::Vetor(xs) => {
                if xs.len() < 3 || xs.len() > VERTICES || !xs.iter().all(numero_ou_nada) {
                    return None;
                }
                com = self.companheiras(r.quadros.last(), id, &familias, xs.len(), todos);
                self.numerados(id, xs.len(), &mut rede);
                for (i, x) in xs.iter().enumerate() {
                    if let Some(p) = posicao(x, xs.len()) {
                        rede.arestas.push((i, p, None, self.uso_da_casa(id, i)));
                    }
                }
            }
            Caixa::Dicionario(xs) => {
                let partes = |v: &Visto| self.partes_de_um_estado(v);
                let serve = |v: &Visto| matches!(v, Visto::Simples { .. }) || partes(v).is_some();
                if xs.len() < 2
                    || xs.len() >= VERTICES
                    || !xs.iter().all(|(k, v)| serve(k) && serve(v))
                {
                    return None;
                }
                // `(linha, coluna)`: o lugar de cada um é a casa do mapa
                let de_mapa = |p: &&Papel| !p.linhas.is_empty() && !p.colunas.is_empty();
                let tem_mapa = todos.values().flatten().any(de_mapa);
                if tem_mapa && xs.iter().any(|(k, _)| partes(k).is_some()) {
                    return None;
                }
                com = self.companheiras(r.quadros.last(), id, &familias, 0, todos);
                for (k, _) in xs {
                    self.vertice_da_rede(k, &mut rede);
                }
                for (k, v) in xs {
                    if ainda_nao(v) || matches!(v, Visto::Simples { texto, .. } if texto == "\"\"")
                    {
                        continue;
                    }
                    let (de, para) = (
                        self.vertice_da_rede(k, &mut rede),
                        self.vertice_da_rede(v, &mut rede),
                    );
                    rede.arestas.push((de, para, None, Usado::Nao));
                }
                // de um estado feito de várias partes, só os valores: `0, 1`
                for x in xs.iter().flat_map(|(k, v)| [k, v]) {
                    if let Some(t) = partes(x) {
                        let i = rede.por_texto[&self.texto_de_chave(x)];
                        rede.vertices[i].texto = t;
                        rede.vertices[i].id = None;
                    }
                }
            }
            _ => return None,
        }
        // só pares, cada um a volta do outro (`[` e o `]` dele): ninguém anda
        let ida: HashSet<(usize, usize)> = rede.arestas.iter().map(|a| (a.0, a.1)).collect();
        if rede.vertices.len() < 3 && ida.iter().all(|(a, b)| ida.contains(&(*b, *a))) {
            return None;
        }
        if let (true, Some((_, nomes))) = (rede.por_numero, &com.nomes) {
            for (v, n) in rede.vertices.iter_mut().zip(nomes) {
                v.texto = n.clone();
            }
        }
        let pelo_numero = rede.por_numero;
        let mut d = self.desenho_da_rede(id, rede, None);
        d.pintura = self.pintar(r, &d, &com, &familias, pelo_numero);
        // as ligações já são as do vetor: nenhuma foi escolhida
        d.pintura.escolhidas = None;
        self.notas_nos_vertices(r, &com, &mut d, pelo_numero);
        Some(d)
    }

    /// Um estado da busca numa tupla ou num registro, `(cidade, vales)`: os
    /// valores dele, se são todos simples.
    fn partes_de_um_estado(&self, v: &Visto) -> Option<String> {
        let partes: Vec<&Visto> = match self.caixa(v)? {
            Caixa::Tupla(xs) => xs.iter().collect(),
            Caixa::Objeto { classe, campos } if self.classes.eh_registro(classe) => {
                campos.iter().map(|(_, x)| x).collect()
            }
            _ => return None,
        };
        let simples = |x: &&Visto| matches!(x, Visto::Simples { .. });
        (partes.len() > 1 && partes.iter().all(simples)).then(|| {
            let textos = partes.iter().map(|x| sem_aspas(&self.resumo(x)));
            textos.collect::<Vec<_>>().join(", ")
        })
    }

    /// De um lado quem escolhe, do outro o que cada um pode ter; a ligação de
    /// quem já ficou com quem é a escolhida.
    fn dois_lados(
        &self,
        r: &Retrato,
        id: u64,
        xs: &'a [Visto],
        papel: &Papel,
        todos: &Papeis<'_>,
    ) -> Option<Desenho> {
        let (esquerda, direita) = (papel.posicoes?, papel.vertices?);
        let antes = |(outro, ps): (&u64, &Vec<&Papel>)| {
            *outro < id && ps.iter().any(|p| p.rede == Some(RedeNoCodigo::DoisLados))
        };
        if xs.len() < 2 || todos.iter().any(antes) {
            return None;
        }
        let mut pares: Vec<(usize, usize)> = Vec::new();
        for (de, x) in xs.iter().enumerate() {
            let Some(Caixa::Vetor(ys) | Caixa::Conjunto(ys)) = self.caixa(x) else {
                return None;
            };
            for y in ys {
                pares.push((de, posicao(y, VERTICES)?));
            }
        }
        // os vetores dos dois lados: os nomes, quem já foi olhado e os pares
        let mut ids: Vec<&u64> = todos.keys().collect();
        ids.sort_unstable();
        let vetor = |x: &u64| match self.montao.get(x).copied() {
            Some(Caixa::Vetor(ys)) if !ys.is_empty() => Some(ys),
            _ => None,
        };
        let de_lado = |x: &u64, f: usize| todos[x].iter().any(|p| p.posicoes == Some(f));
        let maior = pares.iter().map(|p| p.1 + 1).max()?;
        let casas = ids.iter().filter(|x| de_lado(x, direita));
        let casas = casas.filter_map(|x| vetor(x)).map(Vec::len).max();
        let m = casas.unwrap_or(0).max(maior);
        let n = xs.len();
        if n + m > VERTICES {
            return None;
        }
        let nomes = |f: usize, quantos: usize| -> Option<Vec<String>> {
            ids.iter().filter(|x| de_lado(x, f)).find_map(|x| {
                let ys = vetor(x).filter(|ys| ys.len() == quantos)?;
                let textos = ys.iter().all(|y| eh_tipo(y, "texto"));
                textos.then(|| ys.iter().map(|y| sem_aspas(&self.resumo(y))).collect())
            })
        };
        let numeros = |quantos: usize| (0..quantos).map(|i| i.to_string()).collect();
        let da_esquerda: Vec<String> = nomes(esquerda, n).unwrap_or_else(|| numeros(n));
        let da_direita: Vec<String> = nomes(direita, m).unwrap_or_else(|| numeros(m));
        let mut rede = Rede {
            porque: "de um lado cada casa, do outro o que ela guarda".into(),
            dirigida: Some(true),
            ..Default::default()
        };
        for (i, t) in da_esquerda.iter().chain(&da_direita).enumerate() {
            rede.vertices.push(Elemento {
                texto: t.clone(),
                ..Default::default()
            });
            rede.por_texto.insert(format!("lado {i}"), i);
        }
        for (de, para) in &pares {
            rede.arestas.push((*de, n + para, None, Usado::Nao));
        }
        let mut d = self.desenho_da_rede(id, rede, None);
        let Corpo::Grafo { vertices, .. } = &d.corpo else {
            return None;
        };
        let chaves = chaves_de("g", vertices);
        let mut p = Pintura::default();
        for x in ids {
            let Some(ys) = vetor(x) else { continue };
            let lado = [(esquerda, 0, direita, n), (direita, n, esquerda, 0)]
                .into_iter()
                .find(|(f, ..)| de_lado(x, *f));
            let Some((_, base, outro, na_outra)) = lado else {
                continue;
            };
            if ys.iter().all(|y| eh_tipo(y, "lógico")) {
                let ja = ys.iter().enumerate().filter(
                    |(_, y)| matches!(y, Visto::Simples { texto, .. } if texto == "verdadeiro"),
                );
                let ja = ja.filter_map(|(i, _)| chaves.get(base + i).cloned());
                p.vistos.get_or_insert_with(Vec::new).extend(ja);
            } else if todos[x]
                .iter()
                .any(|p| p.escrita && p.valores == Some(outro))
                && p.escolhidas.is_none()
            {
                let ligada = ys.iter().enumerate().filter_map(|(i, y)| {
                    let (a, b) = (base + i, na_outra + posicao(y, VERTICES)?);
                    let (a, b) = (chaves.get(a.min(b))?, chaves.get(a.max(b))?);
                    Some(format!("{a}>{b}"))
                });
                p.escolhidas = Some(ligada.collect());
            }
        }
        // as variáveis de agora, cada uma do lado de que ela fala
        let indicios = &self.classes.indicios;
        let topo = r.quadros.len().saturating_sub(1);
        let quadro = r.quadros.last();
        let funcao = quadro
            .filter(|_| topo > 0)
            .map_or("", |q| nome_da_funcao(&q.funcao));
        let daqui = quadro.into_iter().flat_map(|q| &q.variaveis);
        let daqui = daqui.map(|(nome, v)| (funcao, nome, v));
        for (f, nome, v) in daqui.chain(r.globais.iter().map(|(nome, v)| ("", nome, v))) {
            let Some(k) = posicao(v, VERTICES) else {
                continue;
            };
            for (lado, base, quantos) in [(esquerda, 0, n), (direita, n, m)] {
                let novo = !p.apontam.iter().any(|(x, _)| x == nome);
                if novo && k < quantos && indicios.eh_da_familia(f, nome, &[lado]) {
                    p.apontam.push((nome.clone(), chaves[base + k].clone()));
                }
            }
        }
        p.chaves = chaves;
        p.dois_lados = true;
        d.pintura = p;
        Some(d)
    }

    /// O grafo que o código diz que `id` guarda.
    pub(super) fn rede_do_papel(
        &self,
        r: &Retrato,
        id: u64,
        xs: &'a [Visto],
        todos: &Papeis<'_>,
    ) -> Option<Desenho> {
        let papeis = todos.get(&id)?;
        if papeis.iter().any(|p| p.ponta.is_some_and(|p| !p.chegada)) {
            return self.rede_das_pontas(r, id, xs, todos);
        }
        let papel = papeis.iter().find(|p| p.rede.is_some())?;
        let familias: Vec<usize> = papeis.iter().filter_map(|p| p.vertices).collect();
        let quantos = match papel.rede {
            Some(RedeNoCodigo::Arestas { .. }) => 0,
            _ => xs.len(),
        };
        if papel.rede == Some(RedeNoCodigo::DoisLados) {
            return self.dois_lados(r, id, xs, papel, todos);
        }
        let com = self.companheiras(r.quadros.last(), id, &familias, quantos, todos);
        let mut rede = match papel.rede.as_ref()? {
            RedeNoCodigo::DoisLados | RedeNoCodigo::Passos(_) => return None,
            RedeNoCodigo::Matriz => self.rede_da_matriz(id, xs)?,
            RedeNoCodigo::Vizinhos(p) => self.rede_dos_vizinhos(id, xs, p, papel.zero_e_ninguem)?,
            RedeNoCodigo::PorObjetos(rumo) => {
                let casas = xs.iter().enumerate().map(|(i, x)| (numero(i), x)).collect();
                self.rede_por_objetos(casas, rumo, Some(id))?
            }
            RedeNoCodigo::Estados => self.rede_dos_estados(id, xs, papel.zero_e_ninguem)?,
            RedeNoCodigo::Arestas { de, para, dirigida } => {
                let mut rede =
                    self.rede_das_ligacoes(r, id, xs, (de, para), (com.casas, papel.do_zero))?;
                rede.dirigida = Some(*dirigida);
                rede
            }
        };
        if papel.duas_vias {
            rede.dirigida = Some(false);
        }
        if rede.vertices.len() > VERTICES || rede.arestas.len() > LIGACOES {
            return None;
        }
        if let (true, Some((_, nomes))) = (rede.por_numero, &com.nomes) {
            for (v, n) in rede.vertices.iter_mut().zip(nomes) {
                v.texto = n.clone();
            }
        }
        let pelo_numero = rede.por_numero;
        let ligas = std::mem::take(&mut rede.ligas);
        let mut d = self.desenho_da_rede(id, rede, None);
        d.pintura = self.pintar(r, &d, &com, &familias, pelo_numero);
        // a variável que guarda uma rua tem o nome escrito na ligação que ela é
        let vs = r.quadros.last().into_iter().flat_map(|q| &q.variaveis);
        for (nome, v) in vs.chain(&r.globais) {
            let Visto::Ref(x) = v else { continue };
            let chaves = &d.pintura.chaves;
            let ponta = |k: usize| chaves.get(k).cloned();
            let par = ligas
                .get(x)
                .and_then(|(a, b)| Some((ponta(*a)?, ponta(*b)?)));
            let novo = !d.pintura.nas_ligacoes.iter().any(|(n, _)| n == nome);
            if let (Some((a, b)), true) = (par, novo) {
                let liga = (nome.clone(), format!("{a}>{b}"));
                d.pintura.nas_ligacoes.push(liga);
            }
        }
        if let RedeNoCodigo::Arestas { de, para, .. } = papel.rede.as_ref()? {
            d.pintura.da_lista = true;
            if let Some(itens) = &com.escolhidos {
                d.pintura.escolhidas = Some(self.ligacoes_dos_itens(&d, itens, (de, para)));
            }
        }
        self.notas_nos_vertices(r, &com, &mut d, pelo_numero);
        Some(d)
    }

    /// O grafo em que os vizinhos estão em objetos: a corrente de ruas que
    /// começa na casa, ou a lista que é um campo do objeto dela. Um vizinho que
    /// ainda não tem casa só ganha a ligação quando chegar.
    fn rede_por_objetos(
        &self,
        casas: Vec<(Visto, &'a Visto)>,
        rumo: &Rumo,
        vetor: Option<u64>,
    ) -> Option<Rede> {
        if casas.is_empty() || casas.len() > VERTICES {
            return None;
        }
        let mut rede = Rede {
            porque: "de cada um saem ligações para quem ele guarda".into(),
            por_numero: vetor.is_some(),
            ..Default::default()
        };
        for (i, (k, casa)) in casas.iter().enumerate() {
            let v = self.vertice_da_rede(k, &mut rede);
            if let (Some(lista), Visto::Ref(id)) = (&rumo.lista, casa) {
                rede.vertices[v] = self.vertice_com_lista(*id, k, lista, vetor.is_some());
            }
            if let Some(vetor) = vetor {
                rede.vertices[v].uso = rede.vertices[v].uso.max(self.uso_da_casa(vetor, i));
            }
        }
        for (de, (_, casa)) in casas.iter().enumerate() {
            let comeco = match &rumo.lista {
                None => *casa,
                Some(l) => self.parte(casa, &Parte::Campo(l.clone()))?,
            };
            if let Some(segue) = &rumo.segue {
                let mut atual = Some(comeco);
                let mut vistos: Vec<u64> = Vec::new();
                while let Some(x @ Visto::Ref(id)) = atual {
                    if vistos.contains(id) || vistos.len() > LIGACOES {
                        return None;
                    }
                    vistos.push(*id);
                    rede.vizinhancas.insert(*id, de);
                    let uso = self
                        .papeis_de(*id)
                        .map_or(Usado::Nao, |p| self.uso_do_no(*id, &p));
                    self.ligar_ao_vizinho(de, x, &rumo.ponta, Some(segue), uso, &mut rede)?;
                    atual = self.parte(x, &Parte::Campo(segue.clone()));
                }
                continue;
            }
            let Visto::Ref(l) = comeco else { continue };
            rede.vizinhancas.insert(*l, de);
            match self.caixa(comeco)? {
                Caixa::Vetor(ys) | Caixa::Conjunto(ys) => {
                    for (i, y) in ys.iter().enumerate() {
                        let uso = self.uso_da_casa(*l, i);
                        self.ligar_ao_vizinho(de, y, &rumo.ponta, None, uso, &mut rede)?;
                    }
                }
                // `saidas["norte"] = "cozinha"`: a chave vai escrita na ligação
                Caixa::Dicionario(ys) => {
                    let usos = self.usos_das_chaves(*l);
                    for (k, y) in ys {
                        let uso = usos.get(&self.texto_de_chave(k)).copied();
                        let quem = self.parte(y, &rumo.ponta)?;
                        if let Some(&para) = rede.por_texto.get(&self.texto_de_chave(quem)) {
                            let nome = sem_aspas(&self.resumo(k));
                            let uso = uso.unwrap_or_default();
                            rede.arestas.push((de, para, Some(nome), uso));
                        }
                    }
                }
                _ => return None,
            }
        }
        // o vetor em que cada objeto está na casa com o número dele não liga ninguém
        let sozinhas = rede.arestas.iter().all(|a| a.0 == a.1);
        if !rede.arestas.is_empty() && sozinhas {
            return None;
        }
        Some(rede)
    }

    fn ligar_ao_vizinho(
        &self,
        de: usize,
        item: &Visto,
        ponta: &Parte,
        segue: Option<&String>,
        uso: Usado,
        rede: &mut Rede,
    ) -> Option<()> {
        let quem = self.parte(item, ponta)?;
        if self.colecao(quem) {
            return None;
        }
        let elo = segue.map(|s| Parte::Campo(s.clone()));
        let fora: Vec<&Parte> = [Some(ponta), elo.as_ref()].into_iter().flatten().collect();
        let peso = self.peso_do_item(item, &fora).map(|p| self.resumo(p));
        if let Some(&para) = rede.por_texto.get(&self.texto_de_chave(quem)) {
            rede.arestas.push((de, para, peso, uso));
            if let Visto::Ref(id) = item {
                rede.ligas.insert(*id, (de, para));
            }
        }
        Some(())
    }

    /// O objeto de uma casa como vértice: o nome dele (ou a chave) e, embaixo,
    /// o que mais ele guarda, sem a lista que já são as ligações.
    fn vertice_com_lista(&self, id: u64, chave: &Visto, lista: &str, numero: bool) -> Elemento {
        let mut e = self.vertice_objeto(id);
        let (Some(no), Some(Caixa::Objeto { campos, .. })) =
            (self.montao.get(&id).copied(), self.montao.get(&id).copied())
        else {
            return e;
        };
        let nome = NOME_DO_VERTICE.iter().find_map(|n| {
            let mut quais = campos
                .iter()
                .filter(|(c, v)| normal(c) == *n && eh_tipo(v, "texto"));
            quais.next()
        });
        let mut fora: Vec<&str> = vec![lista];
        // (0 de distancia no vertice 0 nao e o numero dele escrito de novo)
        let igual = |v: &Visto| !numero && v == chave;
        fora.extend(campos.iter().filter(|(_, v)| igual(v)).map(|(c, _)| &**c));
        e.texto = sem_aspas(&self.resumo(chave));
        if let (true, Some((c, v))) = (numero, nome) {
            fora.push(c);
            e.texto = sem_aspas(&self.resumo(v));
        }
        (e.rotulo, e.anotado) = (None, false);
        self.etiquetar(&mut e, no, &fora, true);
        e
    }

    /// O grafo que o código diz que o dicionário guarda: cada chave com a lista
    /// de quem ela alcança, na forma que o programa deu a cada item.
    pub(super) fn rede_do_dicionario(
        &self,
        id: u64,
        xs: &'a [(Visto, Visto)],
        todos: &Papeis<'_>,
    ) -> Option<Desenho> {
        let papeis = todos.get(&id)?;
        if let Some((papel, rumo)) = papeis.iter().find_map(|p| Some((p, p.rumo()?))) {
            let casas = xs.iter().map(|(k, x)| (k.clone(), x)).collect();
            let mut rede = self.rede_por_objetos(casas, rumo, None)?;
            if papel.duas_vias {
                rede.dirigida = Some(false);
            }
            return Some(self.desenho_da_rede(id, rede, None));
        }
        let (papel, ponta) = papeis.iter().find_map(|p| match &p.rede {
            Some(RedeNoCodigo::Vizinhos(ponta)) => Some((p, ponta)),
            _ => None,
        })?;
        let mut rede = Rede {
            porque: "cada chave guarda os vizinhos dela".into(),
            ..Default::default()
        };
        if let Parte::Lugar(k) = ponta {
            rede.no_par = *k;
        }
        for (k, _) in xs {
            self.vertice_da_rede(k, &mut rede);
        }
        for (k, vs) in xs {
            let de = rede.por_texto[&self.texto_de_chave(k)];
            let (Visto::Ref(l), Some(Caixa::Vetor(ys) | Caixa::Conjunto(ys))) =
                (vs, self.caixa(vs))
            else {
                return None;
            };
            rede.vizinhancas.insert(*l, de);
            for (i, y) in ys.iter().enumerate() {
                let quem = self.parte(y, ponta)?;
                if self.colecao(quem) {
                    return None;
                }
                let peso = self.peso_do_item(y, &[ponta]).map(|p| self.resumo(p));
                let para = self.vertice_da_rede(quem, &mut rede);
                rede.arestas.push((de, para, peso, self.uso_da_casa(*l, i)));
            }
        }
        if rede.arestas.is_empty()
            || rede.vertices.len() > VERTICES
            || rede.arestas.len() > LIGACOES
        {
            return None;
        }
        if papel.duas_vias {
            rede.dirigida = Some(false);
        }
        Some(self.desenho_da_rede(id, rede, None))
    }

    /// O grafo de um dicionário em que a chave diz de onde se sai e por onde,
    /// `ir[(estado, letra)]`: uma ligação por chave, com o resto dela escrito.
    pub(super) fn rede_dos_passos(
        &self,
        r: &Retrato,
        id: u64,
        c: &'a Caixa,
        todos: &Papeis<'_>,
    ) -> Option<Desenho> {
        let Caixa::Dicionario(xs) = c else {
            return None;
        };
        let papeis = todos.get(&id)?;
        let parte = papeis.iter().find_map(|p| match &p.rede {
            Some(RedeNoCodigo::Passos(parte)) => Some(parte),
            _ => None,
        })?;
        let mut passos: Vec<(&Visto, &Visto, String)> = Vec::new();
        for (k, para) in xs {
            let de = self.parte(k, parte)?;
            if !matches!((de, para), (Visto::Simples { .. }, Visto::Simples { .. })) {
                return None;
            }
            let resto: Vec<&Visto> = match self.caixa(k)? {
                Caixa::Tupla(ps) => {
                    let fora = ps.iter().enumerate();
                    let fora = fora.filter(|(i, _)| Parte::Lugar(*i) != *parte);
                    fora.map(|(_, p)| p).collect()
                }
                Caixa::Objeto { campos, .. } => {
                    let fora = campos.iter();
                    let fora = fora.filter(|(n, _)| Parte::Campo(n.to_string()) != *parte);
                    fora.map(|(_, p)| p).collect()
                }
                _ => return None,
            };
            let por_onde: Vec<String> = resto
                .iter()
                .map(|p| {
                    let t = self.resumo(p);
                    let letra = t.strip_prefix('`').and_then(|t| t.strip_suffix('`'));
                    sem_aspas(letra.unwrap_or(&t))
                })
                .collect();
            passos.push((de, para, por_onde.join(", ")));
        }
        let mut rede = Rede {
            porque: "a chave diz de onde se sai e por onde".into(),
            dirigida: Some(true),
            ..Default::default()
        };
        let pontas = || passos.iter().flat_map(|(a, b, _)| [*a, *b]);
        let numeros: Option<Vec<usize>> = pontas()
            .map(|v| usize::try_from(inteiro(v)?).ok())
            .collect();
        let maior = numeros.as_ref().and_then(|ns| ns.iter().max());
        match maior.filter(|n| **n < VERTICES) {
            // os estados se numeram um depois do outro: o de agora já é um deles
            Some(n) => (0..=*n).for_each(|i| {
                self.vertice_da_rede(&numero(i), &mut rede);
            }),
            None => pontas().for_each(|v| {
                self.vertice_da_rede(v, &mut rede);
            }),
        }
        rede.por_numero = maior.is_some_and(|n| *n < VERTICES);
        let usos = self.usos_das_chaves(id);
        for ((de, para, por_onde), (k, _)) in passos.into_iter().zip(xs) {
            let de = self.vertice_da_rede(de, &mut rede);
            let para = self.vertice_da_rede(para, &mut rede);
            let uso = usos.get(&self.texto_de_chave(k)).copied();
            let ligacao = (de, para, Some(por_onde), uso.unwrap_or_default());
            rede.arestas.push(ligacao);
        }
        if rede.arestas.is_empty()
            || rede.vertices.len() > VERTICES
            || rede.arestas.len() > LIGACOES
        {
            return None;
        }
        let familias: Vec<usize> = papeis.iter().filter_map(|p| p.vertices).collect();
        let com = self.companheiras(r.quadros.last(), id, &familias, 0, todos);
        let mut d = self.desenho_da_rede(id, rede, None);
        d.pintura = self.pintar(r, &d, &com, &familias, false);
        self.notas_nos_vertices(r, &com, &mut d, false);
        Some(d)
    }

    /// As chaves das ligações que estes itens dizem.
    fn ligacoes_dos_itens(
        &self,
        d: &Desenho,
        itens: &[Visto],
        (de, para): (&Parte, &Parte),
    ) -> Vec<String> {
        let Corpo::Grafo {
            vertices, arestas, ..
        } = &d.corpo
        else {
            return Vec::new();
        };
        let chaves = chaves_de("g", vertices);
        let onde = |v: &Visto| {
            let t = sem_aspas(&self.texto_de_chave(v));
            vertices.iter().position(|q| q.texto == t)
        };
        itens
            .iter()
            .filter_map(|x| {
                let (a, b) = (onde(self.parte(x, de)?)?, onde(self.parte(x, para)?)?);
                let liga = arestas
                    .iter()
                    .find(|x| (x.de, x.para) == (a, b) || (x.de, x.para) == (b, a))?;
                Some(format!("{}>{}", chaves[liga.de], chaves[liga.para]))
            })
            .collect()
    }

    /// A pintura de um grafo que já tinha desenho próprio.
    pub(super) fn pintura_do_grafo(
        &self,
        r: &Retrato,
        id: u64,
        d: &mut Desenho,
        todos: &Papeis<'_>,
    ) -> Pintura {
        let familias: Vec<usize> = todos
            .get(&id)
            .into_iter()
            .flatten()
            .filter_map(|p| p.vertices)
            .collect();
        if familias.is_empty() {
            return Pintura::default();
        }
        let n = match self.montao.get(&id) {
            Some(Caixa::Vetor(xs)) => xs.len(),
            _ => 0,
        };
        let com = self.companheiras(r.quadros.last(), id, &familias, n, todos);
        let p = self.pintar(r, d, &com, &familias, false);
        self.notas_nos_vertices(r, &com, d, false);
        p
    }

    /// O que já foi visitado e por onde, com as chaves das peças. Com
    /// `pelo_numero`, o vértice é o número do lugar dele, e não o texto.
    fn pintar(
        &self,
        r: &Retrato,
        d: &Desenho,
        com: &Companheiras,
        familias: &[usize],
        pelo_numero: bool,
    ) -> Pintura {
        let Corpo::Grafo {
            vertices, arestas, ..
        } = &d.corpo
        else {
            return Pintura::default();
        };
        let chaves = chaves_de("g", vertices);
        let quem: Vec<String> = vertices
            .iter()
            .enumerate()
            .map(|(i, v)| match pelo_numero {
                true => i.to_string(),
                false => v.texto.clone(),
            })
            .collect();
        let vistos = com.vistos.as_ref().map(|vistos| {
            let mut v: Vec<String> = (0..quem.len())
                .filter(|i| vistos.contains(&quem[*i]))
                .map(|i| chaves[i].clone())
                .collect();
            v.sort();
            v
        });
        let escolhidas = com.pais.as_ref().map(|pais| {
            let onde = |t: &String| quem.iter().position(|q| q == t);
            let tem = |a: usize, b: usize| arestas.iter().any(|x| x.de == a && x.para == b);
            pais.iter()
                .filter_map(|(p, f)| {
                    let (p, f) = (onde(p)?, onde(f)?);
                    let (a, b) = if tem(p, f) {
                        (p, f)
                    } else if tem(f, p) {
                        (f, p)
                    } else {
                        return None;
                    };
                    Some(format!("{}>{}", chaves[a], chaves[b]))
                })
                .collect()
        });
        // as variáveis que dizem um vértice, na função que está rodando
        let indicios = &self.classes.indicios;
        let topo = r.quadros.len().saturating_sub(1);
        let funcao = match r.quadros.last() {
            Some(q) if topo > 0 => nome_da_funcao(&q.funcao),
            _ => "",
        };
        let do_quadro = r.quadros.last().into_iter().flat_map(|q| &q.variaveis);
        let mut ponteiros: Vec<Txt> = Vec::new();
        let mut andam: Vec<Txt> = Vec::new();
        let daqui = do_quadro.map(|(n, _)| (funcao, n));
        for (f, n) in daqui.chain(r.globais.iter().map(|(n, _)| ("", n))) {
            if indicios.eh_da_familia(f, n, familias) && !ponteiros.contains(n) {
                ponteiros.push(n.clone());
                if indicios.anda(f, n, familias) {
                    andam.push(n.clone());
                }
            }
        }
        Pintura {
            vistos,
            escolhidas,
            ponteiros,
            andam,
            chaves,
            grupos: com.grupos,
            anotados: !com.notas.is_empty(),
            ..Default::default()
        }
    }

    fn numerados(&self, id: u64, n: usize, rede: &mut Rede) {
        rede.por_numero = true;
        for i in 0..n {
            self.vertice_da_rede(&numero(i), rede);
            rede.vertices[i].uso = self.uso_da_casa(id, i);
        }
    }

    /// `estado = m[estado][entrada]`: uma seta de cada linha para a que a casa
    /// guarda, com a coluna escrita nela quando toda linha tem as mesmas.
    fn rede_dos_estados(&self, id: u64, xs: &'a [Visto], zero_e_ninguem: bool) -> Option<Rede> {
        let mut rede = self.rede_dos_vizinhos(id, xs, &Parte::Inteiro, zero_e_ninguem)?;
        let linha = |x: &Visto| match self.caixa(x) {
            Some(Caixa::Vetor(ys)) => Some(ys.len()),
            _ => None,
        };
        // a chave de um dicionário já está escrita na ligação
        let Some(colunas) = linha(xs.first()?) else {
            return Some(rede);
        };
        if !xs.iter().all(|x| linha(x) == Some(colunas)) {
            return Some(rede);
        }
        rede.dirigida = Some(true);
        rede.porque = "a casa da linha i diz para onde ir de i".into();
        let mut colunas = Vec::new();
        for x in xs {
            let Some(Caixa::Vetor(ys)) = self.caixa(x) else {
                return None;
            };
            let com_alguem = ys.iter().enumerate();
            let com_alguem = com_alguem.filter(|(_, y)| !ninguem(y, zero_e_ninguem));
            colunas.extend(com_alguem.map(|(k, _)| k.to_string()));
        }
        for ((_, _, peso, _), coluna) in rede.arestas.iter_mut().zip(colunas) {
            *peso = Some(coluna);
        }
        Some(rede)
    }

    /// A lista de ligações com um vetor para cada ponta: `origem[a]`,
    /// `destino[a]` e, num terceiro, o peso.
    fn rede_das_pontas(
        &self,
        r: &Retrato,
        id: u64,
        saem: &'a [Visto],
        todos: &Papeis<'_>,
    ) -> Option<Desenho> {
        let papel = todos[&id].iter().find(|p| p.ponta.is_some())?;
        let (ligacoes, vertices) = (papel.posicoes?, papel.valores?);
        let vetor = |x: &u64| match self.montao.get(x).copied() {
            Some(Caixa::Vetor(ys)) if ys.len() == saem.len() => Some(ys),
            _ => None,
        };
        let mut ids: Vec<&u64> = todos.keys().filter(|x| **x != id).collect();
        ids.sort_unstable();
        let chegada = |x: &&&u64| {
            let ps = &todos[**x];
            ps.iter().any(|p| p.ponta.is_some_and(|p| p.chegada))
        };
        let chega = **ids.iter().find(chegada)?;
        let chegam = vetor(&chega)?;
        let do_peso = |x: &&&u64| {
            todos[**x]
                .iter()
                .any(|p| p.posicoes == Some(ligacoes) && p.ponta.is_none())
        };
        let peso = ids.iter().filter(do_peso).find_map(|x| {
            let ys = vetor(x)?;
            let conta = |y: &Visto| eh_tipo(y, "inteiro") || eh_tipo(y, "real");
            ys.iter().all(conta).then_some((**x, ys))
        });
        let familias = [vertices];
        let com = self.companheiras(r.quadros.last(), id, &familias, 0, todos);
        let pontas = saem.iter().chain(chegam.iter());
        let maior = pontas.map(inteiro).collect::<Option<Vec<i64>>>()?;
        let maior = maior.into_iter().max()?;
        let n = (usize::try_from(maior).ok()? + 1).max(com.casas);
        if n > VERTICES || saem.len() > LIGACOES {
            return None;
        }
        let mut rede = Rede {
            porque: "cada casa é uma ligação".into(),
            dirigida: Some(papel.ponta?.dirigida),
            ..Default::default()
        };
        self.numerados(0, n, &mut rede);
        for (k, (a, b)) in saem.iter().zip(chegam).enumerate() {
            let peso = peso.map(|(_, ys)| self.resumo(&ys[k]));
            let uso = self.uso_da_casa(id, k).max(self.uso_da_casa(chega, k));
            rede.arestas
                .push((posicao(a, n)?, posicao(b, n)?, peso, uso));
        }
        if let Some((_, nomes)) = &com.nomes {
            for (v, t) in rede.vertices.iter_mut().zip(nomes) {
                v.texto = t.clone();
            }
        }
        let mut d = self.desenho_da_rede(id, rede, None);
        d.pintura = self.pintar(r, &d, &com, &familias, true);
        d.pintura.da_lista = true;
        self.notas_nos_vertices(r, &com, &mut d, true);
        if let (Some(a), Some(b)) = (self.nome_dela(r, id), self.nome_dela(r, chega)) {
            d.titulo = format!("{a} e {b}");
        }
        Some(d)
    }

    fn rede_da_matriz(&self, id: u64, xs: &'a [Visto]) -> Option<Rede> {
        if !self.quadrada(xs) {
            return None;
        }
        let mut linhas: Vec<(u64, &'a [Visto])> = Vec::new();
        for x in xs {
            let (Visto::Ref(l), Some(Caixa::Vetor(ys))) = (x, self.caixa(x)) else {
                return None;
            };
            linhas.push((*l, ys));
        }
        let serve = |y: &Visto| matches!(y, Visto::Simples { tipo, .. } if matches!(*tipo, "inteiro" | "real" | "lógico" | "nulo"));
        if !linhas.iter().all(|(_, ys)| ys.iter().all(serve)) {
            return None;
        }
        let textos = || {
            linhas.iter().enumerate().flat_map(|(i, (_, ys))| {
                ys.iter().enumerate().filter_map(move |(j, y)| match y {
                    Visto::Simples { texto, .. } if i != j => Some(texto.as_str()),
                    _ => None,
                })
            })
        };
        let sem_caminho = sem_caminho(textos());
        // com outra marca para "não há ligação", o zero é um peso
        let zero_vale = sem_caminho.is_some() || textos().any(|t| !liga(t) && !eh_zero(t));
        let mut rede = Rede {
            porque: "a casa da linha i e da coluna j liga i a j".into(),
            ..Default::default()
        };
        self.numerados(id, xs.len(), &mut rede);
        for (de, (l, ys)) in linhas.iter().enumerate() {
            rede.vizinhancas.insert(*l, de);
            for (para, y) in ys.iter().enumerate() {
                let Visto::Simples { texto, tipo } = y else {
                    return None;
                };
                let zero = eh_zero(texto) && *tipo != "lógico";
                let ha = if zero {
                    zero_vale && de != para
                } else {
                    liga(texto) && sem_caminho != Some(texto.as_str())
                };
                if ha {
                    let peso = (*tipo != "lógico").then(|| texto.clone());
                    rede.arestas
                        .push((de, para, peso, self.uso_da_casa(*l, para)));
                }
            }
        }
        Some(rede)
    }

    fn rede_dos_vizinhos(
        &self,
        id: u64,
        xs: &'a [Visto],
        ponta: &Parte,
        zero_e_ninguem: bool,
    ) -> Option<Rede> {
        let mut rede = Rede {
            porque: "a casa i guarda os vizinhos de i".into(),
            ..Default::default()
        };
        self.numerados(id, xs.len(), &mut rede);
        if let Parte::Lugar(k) = ponta {
            rede.no_par = *k;
        }
        for (de, x) in xs.iter().enumerate() {
            // `filho[s]['a'] = 3`: a chave vai escrita na ligação
            if let (Visto::Ref(l), Some(Caixa::Dicionario(ys))) = (x, self.caixa(x)) {
                rede.vizinhancas.insert(*l, de);
                for (k, y) in ys {
                    let para = posicao(y, xs.len())?;
                    let nome = sem_aspas(&self.resumo(k));
                    rede.arestas.push((de, para, Some(nome), Usado::Nao));
                }
                continue;
            }
            let (Visto::Ref(l), Some(Caixa::Vetor(ys) | Caixa::Conjunto(ys))) = (x, self.caixa(x))
            else {
                return None;
            };
            rede.vizinhancas.insert(*l, de);
            for (k, y) in ys.iter().enumerate() {
                if *ponta == Parte::Inteiro && ninguem(y, zero_e_ninguem) {
                    continue;
                }
                let para = posicao(self.parte(y, ponta)?, xs.len())?;
                let peso = self.peso_do_item(y, &[ponta]).map(|p| self.resumo(p));
                rede.arestas.push((de, para, peso, self.uso_da_casa(*l, k)));
            }
        }
        Some(rede)
    }

    /// O grafo de uma lista de ligações. Ele é o do conjunto delas: trocar
    /// duas de lugar na lista não mexe no desenho, nem a que está na mão do
    /// programa no meio da troca some.
    fn rede_das_ligacoes(
        &self,
        r: &Retrato,
        id: u64,
        xs: &'a [Visto],
        (de, para): (&Parte, &Parte),
        (casas, do_zero): (usize, bool),
    ) -> Option<Rede> {
        let modelo = xs.first()?;
        let mesma_forma = |v: &Visto| match (self.caixa(modelo), self.caixa(v)) {
            (Some(Caixa::Tupla(a)), Some(Caixa::Tupla(b))) => a.len() == b.len(),
            (Some(Caixa::Objeto { classe: a, .. }), Some(Caixa::Objeto { classe: b, .. })) => {
                a == b
            }
            _ => false,
        };
        let do_quadro = r.quadros.last().into_iter().flat_map(|q| &q.variaveis);
        let na_mao: Vec<u64> = do_quadro
            .chain(&r.globais)
            .filter(|(_, v)| mesma_forma(v))
            .filter_map(|(_, v)| match v {
                Visto::Ref(i) => Some(*i),
                _ => None,
            })
            .collect();
        let mut itens: Vec<(u64, Usado)> = Vec::new();
        for (k, x) in xs.iter().enumerate() {
            let Visto::Ref(i) = x else { return None };
            let uso = self.uso_da_casa(id, k);
            match itens.iter_mut().find(|(j, _)| j == i) {
                Some((_, u)) => *u = (*u).max(uso),
                None => itens.push((*i, uso)),
            }
        }
        let pontas = |i: u64| {
            let x = Visto::Ref(i);
            Some((self.parte(&x, de)?.clone(), self.parte(&x, para)?.clone()))
        };
        for i in &na_mao {
            // a mesma ligação, copiada para uma variável, ainda é a da lista
            let igual = |j: u64| j == *i || pontas(j).is_some_and(|p| Some(p) == pontas(*i));
            match itens.iter_mut().find(|(j, _)| igual(*j)) {
                Some((_, u)) => *u = Usado::Lida,
                None => itens.push((*i, Usado::Lida)),
            }
        }
        // `para (a, b) em ligacoes`: a da vez, pelas duas pontas
        let voltas = self.usos.into_iter().flat_map(|u| &u.voltas);
        let da_vez: Vec<(&Visto, &Visto)> = voltas
            .filter(|v| v.sobre == Some(id))
            .filter_map(|v| {
                let ponta = |p: &Parte| {
                    let achada = v.nomes.iter().find(|(k, ..)| match (k, p) {
                        (Some(k), Parte::Lugar(j)) => k == j,
                        _ => false,
                    });
                    achada.map(|(_, _, x)| x)
                };
                Some((ponta(de)?, ponta(para)?))
            })
            .collect();
        let mut lidas: Vec<(Visto, Visto, Option<String>, Usado)> = Vec::new();
        for (i, uso) in itens {
            let x = Visto::Ref(i);
            let (a, b) = (self.parte(&x, de)?.clone(), self.parte(&x, para)?.clone());
            if self.colecao(&a) || self.colecao(&b) || eh_tipo(&a, "nulo") || eh_tipo(&b, "nulo") {
                return None;
            }
            let peso = self.peso_do_item(&x, &[de, para]).map(|p| self.resumo(p));
            // a mesma ligação duas vezes: é uma lista de pedidos, não um grafo
            if lidas.iter().any(|(c, d, ..)| *c == a && *d == b) {
                return None;
            }
            let uso = if da_vez.contains(&(&a, &b)) {
                Usado::Lida
            } else {
                uso
            };
            lidas.push((a, b, peso, uso));
        }
        let numeros = lidas
            .iter()
            .all(|(a, b, ..)| inteiro(a).is_some() && inteiro(b).is_some());
        let mut rede = Rede {
            porque: "cada casa é uma ligação".into(),
            por_numero: numeros,
            ..Default::default()
        };
        if numeros {
            let maior = lidas
                .iter()
                .flat_map(|(a, b, ..)| [inteiro(a), inteiro(b)])
                .flatten()
                .max()?;
            let menor = lidas
                .iter()
                .flat_map(|(a, b, ..)| [inteiro(a), inteiro(b)])
                .flatten()
                .min()?;
            let n = (usize::try_from(maior).ok()? + 1).max(casas);
            if menor < 0 || n > VERTICES {
                return None;
            }
            // quem conta de 1 não tem o zero: o vértice é o texto dele
            let comeca = usize::from(menor > 0 && !do_zero);
            rede.por_numero = comeca == 0;
            for i in comeca..n {
                self.vertice_da_rede(&numero(i), &mut rede);
            }
        } else {
            let mut nomes: Vec<&Visto> = lidas.iter().flat_map(|(a, b, ..)| [a, b]).collect();
            nomes.sort_by_cached_key(|v| self.texto_de_chave(v));
            for v in nomes {
                self.vertice_da_rede(v, &mut rede);
            }
        }
        for (a, b, peso, uso) in lidas {
            let de = self.vertice_da_rede(&a, &mut rede);
            let para = self.vertice_da_rede(&b, &mut rede);
            rede.arestas.push((de, para, peso, uso));
        }
        rede.arestas.sort_by_key(|(a, b, ..)| (*a, *b));
        Some(rede)
    }

    // ----- a árvore de um vetor ---------------------------------------------------------

    /// A árvore que o vetor guarda: os filhos de `i` em `2i + 1` e `2i + 2`
    /// ou, com a raiz na casa 1, em `2i` e `2i + 1`.
    pub(super) fn arvore_do_papel(
        &self,
        id: u64,
        xs: &'a [Visto],
        (base, ramos): (usize, usize),
        troca: bool,
        fim: Option<usize>,
    ) -> Option<Desenho> {
        if xs.len() <= base {
            return None;
        }
        let n = xs.len() - base;
        let mut itens = if n <= NOS || base > 0 {
            let mut v: Vec<Elemento> = xs
                .iter()
                .enumerate()
                .skip(base)
                .take(NOS)
                .map(|(i, x)| Elemento {
                    indice: Some(i),
                    ..self.item(i, x, true)
                })
                .collect();
            self.vestir_por_posicao(id, &mut v);
            v
        } else {
            self.itens_do_passo(id, xs, &[(0, 15)], &self.em_uso(id), NOS)
        };
        for e in itens.iter_mut().filter(|e| !e.resto) {
            let Some(i) = e.indice else { continue };
            e.texto = self.quem_e(&xs[i]);
            // a árvore se arruma por um campo que não é o nome: ele vai junto
            if let Some((decide, outros)) = self.so_numeros(&xs[i]) {
                e.texto = decide;
                e.rotulo = (!outros.is_empty()).then_some(outros);
                e.anotado = e.rotulo.is_some();
                if !troca {
                    e.id = Some(DAS_CASAS + id * 1024 + i as u64);
                }
                e.indice = Some(i - base);
                continue;
            }
            let decidem = self.o_que_decide(&xs[i], &e.texto);
            let decidem: Vec<_> = decidem.into_iter().chain(self.usado(&xs[i])).collect();
            if !decidem.is_empty() {
                let linhas: Vec<String> = decidem
                    .iter()
                    .map(|(nome, valor)| format!("{} {valor}", nome.trim_end_matches('_')))
                    .collect();
                e.rotulo = Some(linhas.join("\n"));
                e.anotado = true;
            }
            if !troca {
                e.id = Some(DAS_CASAS + id * 1024 + i as u64);
            }
            e.indice = Some(i - base);
        }
        // o que ficou depois do fim que o programa usa agora já saiu da árvore:
        // o lugar fica, tracejado
        let fim = fim.filter(|_| troca && self.cena);
        if let Some(fim) = fim {
            for e in itens.iter_mut().filter(|e| !e.resto) {
                e.livre = e.indice.is_some_and(|i| i + base >= fim);
            }
        }
        let mut a = if ramos == 2 {
            Arvore::de_heap(&itens)
        } else {
            de_ramos(&itens, ramos)
        };
        podar(&mut a, xs, base);
        Some(Desenho {
            forma: "árvore",
            titulo: "árvore no vetor".into(),
            id: Some(id),
            inferida: true,
            corpo: Corpo::Arvore(a),
            legenda: Vec::new(),
            porque: match (base, ramos) {
                (0, 2) => "os filhos da casa i estão em 2i + 1 e 2i + 2".into(),
                (_, 2) => "os filhos da casa i estão em 2i e 2i + 1".into(),
                _ => format!("os filhos da casa i vão de {ramos}i + 1 a {ramos}i + {ramos}"),
            },
            campos: Vec::new(),
            pintura: Pintura {
                fim,
                ..Default::default()
            },
        })
    }

    /// Um objeto só com números, `(linha, coluna, altura)`, não tem nome: quem
    /// vai no nó é o que o programa compara, e os outros ficam ao lado.
    fn so_numeros(&self, v: &Visto) -> Option<(String, String)> {
        let Caixa::Objeto { classe, campos } = self.caixa(v).filter(|_| self.cena)? else {
            return None;
        };
        let conta = |v: &Visto| eh_tipo(v, "inteiro") || eh_tipo(v, "real");
        let com_nome = |c: &str| NOME_DO_VERTICE.contains(&normal(c).as_str());
        if campos.len() < 2 || !campos.iter().all(|(c, v)| conta(v) && !com_nome(c)) {
            return None;
        }
        let ind = &self.classes.indicios;
        let decide = campos.iter().find(|(c, _)| ind.ordena(classe, c))?;
        let outros = campos.iter().filter(|(c, _)| *c != decide.0).take(3);
        let outros: Vec<String> = outros
            .map(|(c, v)| format!("{} {}", c.trim_end_matches('_'), self.resumo(v)))
            .collect();
        let sep = if outros.iter().all(|t| t.chars().count() < 5) {
            ", "
        } else {
            "\n"
        };
        Some((self.resumo(&decide.1), outros.join(sep)))
    }

    /// Os campos que o programa compara para pôr os objetos em ordem, menos o
    /// que os nomeia (`texto`): o segundo é o que desempata.
    fn o_que_decide(&self, v: &Visto, texto: &str) -> Vec<(String, String)> {
        let Some(Caixa::Objeto { classe, campos }) = self.caixa(v) else {
            return Vec::new();
        };
        let ind = &self.classes.indicios;
        let quais = |serve: &dyn Fn(&str) -> bool| -> Vec<(String, String)> {
            let campos = campos.iter().filter_map(|(c, v)| match v {
                Visto::Simples { texto: t, tipo }
                    if matches!(*tipo, "inteiro" | "real") && serve(c) && t != texto =>
                {
                    Some((c.to_string(), t.clone()))
                }
                _ => None,
            });
            campos.collect()
        };
        let mut r = quais(&|c| ind.ordena(classe, c));
        if self.cena && !r.is_empty() {
            // e o que o programa gasta em cada um: `falta 3`
            r.extend(quais(&|c| !ind.ordena(classe, c) && ind.muda(classe, c)));
        }
        r.truncate(if self.cena { 2 } else { 1 });
        r
    }

    /// O objeto que este usa sem ser dono (o carro de um aluguel), com o nome
    /// dele: vem de uma lista de outra classe, e o campo não troca de objeto.
    fn usado(&self, v: &Visto) -> Option<(String, String)> {
        let Caixa::Objeto { classe, campos } = self.caixa(v).filter(|_| self.cena)? else {
            return None;
        };
        campos.iter().find_map(|(c, v)| {
            let (Visto::Ref(id), no) = (v, self.caixa(v)?) else {
                return None;
            };
            Some((c.to_string(), self.nome_do_usado(classe, c, *id, no)?))
        })
    }

    fn nome_do_usado(&self, classe: &str, campo: &str, id: u64, no: &Caixa) -> Option<String> {
        let Caixa::Objeto {
            classe: outra,
            campos,
        } = no
        else {
            return None;
        };
        let p = self.papeis_de(id)?;
        let de_lista = p.proximo.is_some() && p.esquerda.is_none() && p.filhos.is_empty();
        if !de_lista
            || self.classes.indicios.muda(classe, campo)
            || self.classes.aparentadas(classe, outra)
        {
            return None;
        }
        let nome = NOME_DO_VERTICE
            .iter()
            .find_map(|n| {
                campos
                    .iter()
                    .find(|(c, v)| normal(c) == *n && eh_tipo(v, "texto"))
            })
            .or_else(|| campos.iter().find(|(_, v)| eh_tipo(v, "texto")))?;
        let nome = sem_aspas(&self.resumo(&nome.1));
        (!nome.is_empty()).then_some(nome)
    }

    /// Tudo o que `v` guarda é um objeto que ele usa, fora de qualquer lista
    /// agora: o nome dele escrito no nó já o mostra.
    pub(super) fn so_usa(&self, v: &Visto) -> bool {
        let Some(Caixa::Objeto { classe, campos }) = self.caixa(v).filter(|_| self.cena) else {
            return false;
        };
        let nos = campos.iter().filter_map(|(c, v)| {
            let (Visto::Ref(id), no) = (v, self.caixa(v)?) else {
                return None;
            };
            Some((&**c, *id, no, self.papeis_de(*id)?))
        });
        nos.clone().count() == 1
            && nos.into_iter().all(|(c, id, no, p)| {
                self.nome_do_usado(classe, c, id, no).is_some()
                    && self.vizinhos_do_no(id, &p).is_empty()
            })
    }

    /// Um valor em poucas letras; um objeto, pelo texto ou número que o
    /// identifica.
    pub(super) fn quem_e(&self, v: &Visto) -> String {
        let Some(Caixa::Objeto { campos, .. }) = self.caixa(v) else {
            return self.resumo(v);
        };
        let simples = |v: &Visto| matches!(v, Visto::Simples { tipo, .. } if !matches!(*tipo, "nulo" | "lógico"));
        NOME_DO_VERTICE
            .iter()
            .find_map(|n| campos.iter().find(|(c, v)| normal(c) == *n && simples(v)))
            .or_else(|| campos.iter().find(|(_, v)| eh_tipo(v, "texto")))
            .or_else(|| campos.iter().find(|(_, v)| simples(v)))
            .map_or_else(|| self.resumo(v), |(_, v)| sem_aspas(&self.resumo(v)))
    }
}

fn eh_zero(t: &str) -> bool {
    matches!(t, "0" | "0.0" | "-0.0")
}

/// O número que quer dizer "sem caminho" (`999`, `1000000`): o maior de todos,
/// repetido e longe dos outros.
fn sem_caminho<'t>(textos: impl Iterator<Item = &'t str>) -> Option<&'t str> {
    let mut v: Vec<(f64, &str)> = textos
        .filter_map(|t| Some((t.replace('_', "").parse::<f64>().ok()?, t)))
        .filter(|(x, _)| x.is_finite() && *x > 0.0)
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (maior, texto) = *v.first()?;
    let vezes = v.iter().filter(|(x, _)| *x == maior).count();
    let outro = v.iter().map(|x| x.0).find(|x| *x < maior)?;
    (vezes > 1 && maior >= 99.0 && maior >= outro * 9.0).then_some(texto)
}

/// Um vetor feito maior do que a árvore tem casas que ninguém preencheu: a
/// folha que ainda vale zero (ou nulo) só fica se a irmã dela tem valor.
/// A árvore de um vetor em que cada casa tem `ramos` filhos.
fn de_ramos(itens: &[Elemento], ramos: usize) -> Arvore {
    let postos: Vec<&Elemento> = itens.iter().take_while(|e| !e.resto).collect();
    let n = postos.len();
    let mut nos: Vec<No> = postos
        .into_iter()
        .map(|e| No {
            el: e.clone(),
            ..Default::default()
        })
        .collect();
    for i in 0..n {
        let filhos = ramos * i + 1..=ramos * i + ramos;
        nos[i].filhos = filhos.filter(|f| *f < n).map(Some).collect();
        for f in nos[i].filhos.clone().into_iter().flatten() {
            let juntos = nos[i].el.uso.min(nos[f].el.uso);
            if juntos >= Usado::Lida {
                nos[f].uso_ligacao = juntos;
            }
        }
    }
    Arvore {
        raizes: if n > 0 { vec![0] } else { Vec::new() },
        nos,
        do_passo: true,
        ..Default::default()
    }
}

/// A casa que um vetor novo tem, antes de alguém escrever nela.
fn vazia(v: &Visto) -> bool {
    match v {
        Visto::Simples { texto, .. } => {
            eh_zero(texto) || matches!(texto.as_str(), "nulo" | "-1" | "\"\"")
        }
        Visto::Ref(_) => false,
    }
}

fn podar(a: &mut Arvore, xs: &[Visto], base: usize) {
    // só quando sobra bastante no fim
    let sobra = xs.iter().rev().take_while(|v| vazia(v)).count();
    if sobra < 3 {
        return;
    }
    fn cheio(nos: &mut Vec<No>, i: usize, vazio: &dyn Fn(&Elemento) -> bool) -> bool {
        let filhos = nos[i].filhos.clone();
        let mut algum = false;
        for f in filhos.iter().flatten() {
            algum |= cheio(nos, *f, vazio);
        }
        if !algum {
            nos[i].filhos.iter_mut().for_each(|f| *f = None);
        }
        algum || !vazio(&nos[i].el)
    }
    let vazio =
        |e: &Elemento| e.resto || e.indice.is_none_or(|i| xs.get(i + base).is_none_or(vazia));
    if let Some(&r) = a.raizes.first() {
        cheio(&mut a.nos, r, &vazio);
    }
}
