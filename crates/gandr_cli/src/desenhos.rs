//! Desenhos das estruturas fora da máquina: o JSON que o painel Memória do
//! editor web lê e a gravação usada por `gandr desenhar` (um desenho por
//! passo em que a estrutura muda, ou por chamada de `desenhar`).

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::rc::Rc;

use gandr_diagnosticos::Span;
use gandr_vm::desenho::cena::{self, Cena, Peca};
use gandr_vm::desenho::indicios::nome_da_funcao;
use gandr_vm::desenho::painel::{self, Conteudo, Grade, Tabela};
use gandr_vm::desenho::{self, CorNo, Desenho};
use gandr_vm::nativo::Vista;
use gandr_vm::{
    Caixa, Captura, Controle, ErroExec, LetrasVistas, ListaDaVolta, Marcas, NativoVisto, Numeracao,
    Observador, Retrato, Txt, Visto, Vm,
};

use crate::json::Json;
use crate::rastreio::{localizar, visto_json};
use crate::{nova_vm, Projeto};

fn numeros(xs: &[usize]) -> Json {
    Json::Lista(xs.iter().map(|&i| Json::from(i)).collect())
}

/// Cor do destaque mais recente de uma peça (o mesmo critério do SVG).
fn destaque(marcas: &[usize]) -> Json {
    marcas
        .last()
        .map(|&i| Json::from(desenho::cor(i)))
        .unwrap_or(Json::Nulo)
}

fn peca_json(p: &Peca) -> Json {
    match p {
        Peca::Caixa {
            x,
            y,
            largura,
            altura,
            texto,
            marcas,
            tipo,
        } => Json::objeto()
            .com("tipo", "caixa")
            .com("papel", tipo.nome())
            .com("x", *x)
            .com("y", *y)
            .com("largura", *largura)
            .com("altura", *altura)
            .com("texto", texto)
            .com("marcas", numeros(marcas))
            .com("destaque", destaque(marcas)),
        Peca::Circulo {
            cx,
            cy,
            r,
            texto,
            marcas,
            cor,
            livre,
        } => Json::objeto()
            .com("tipo", "circulo")
            .com("papel", if *livre { "livre" } else { "valor" })
            .com("cx", *cx)
            .com("cy", *cy)
            .com("r", *r)
            .com("texto", texto)
            .com("marcas", numeros(marcas))
            .com("destaque", destaque(marcas))
            .com(
                "cor",
                match cor {
                    Some(CorNo::Vermelho) => Json::from("vermelho"),
                    Some(CorNo::Preto) => Json::from("preto"),
                    None => Json::Nulo,
                },
            ),
        Peca::Linha {
            pontos,
            seta,
            seta_inicio,
            marcas,
        } => Json::objeto()
            .com("tipo", "linha")
            .com(
                "pontos",
                Json::Lista(
                    pontos
                        .iter()
                        .map(|(x, y)| Json::Lista(vec![Json::from(*x), Json::from(*y)]))
                        .collect(),
                ),
            )
            .com("seta", *seta)
            .com("setaInicio", *seta_inicio)
            .com("marcas", numeros(marcas))
            .com("destaque", destaque(marcas)),
        Peca::Texto {
            x,
            y,
            texto,
            ancora,
            pequeno,
            ativo,
        } => Json::objeto()
            .com("tipo", "texto")
            .com("x", *x)
            .com("y", *y)
            .com("texto", texto)
            .com("ancora", *ancora)
            .com("pequeno", *pequeno)
            .com("ativo", *ativo),
        Peca::Moldura {
            x,
            y,
            largura,
            altura,
            abertura,
        } => Json::objeto()
            .com("tipo", "moldura")
            .com("x", *x)
            .com("y", *y)
            .com("largura", *largura)
            .com("altura", *altura)
            .com("abertura", *abertura),
    }
}

/// A cena (peças já posicionadas em pixels) em JSON.
pub fn cena_json(c: &Cena) -> Json {
    Json::objeto()
        .com("largura", c.largura)
        .com("altura", c.altura)
        .com(
            "pecas",
            Json::Lista(
                c.pecas
                    .iter()
                    .zip(c.chaves.iter().zip(&c.usos))
                    .map(|(p, (k, uso))| {
                        let mut j = peca_json(p);
                        j.inserir("chave", k.as_str());
                        if !uso.nome().is_empty() {
                            j.inserir("uso", uso.nome());
                        }
                        j
                    })
                    .collect(),
            ),
        )
        .com(
            "legenda",
            Json::Lista(
                c.legenda
                    .iter()
                    .map(|(r, cor)| Json::objeto().com("rotulo", r).com("cor", *cor))
                    .collect(),
            ),
        )
}

/// Um desenho em JSON: `{"id", "titulo", "forma", "texto", "cena"}`.
pub fn desenho_json(d: &Desenho) -> Json {
    Json::objeto()
        .com("id", d.id)
        .com("titulo", d.titulo.clone())
        .com("forma", d.forma)
        .com("inferida", d.inferida)
        .com("texto", d.em_texto())
        .com("cena", cena_json(&cena::montar(d)))
}

/// Os desenhos das estruturas marcadas com `@visualizar` de um retrato,
/// ou `None` se não há nenhuma.
pub fn desenhos_json(r: &Retrato) -> Option<Json> {
    let ds = desenho::desenhos_do_retrato(r);
    if ds.is_empty() {
        None
    } else {
        Some(Json::Lista(ds.iter().map(desenho_json).collect()))
    }
}

/// As posições em trechos seguidos, `[de, até]`: um laço que percorreu mil
/// casas vira um par.
fn trechos(xs: &[usize], linha: Option<usize>, saida: &mut Vec<Json>) {
    let mut i = 0;
    while i < xs.len() {
        let de = xs[i];
        while i + 1 < xs.len() && xs[i + 1] == xs[i] + 1 {
            i += 1;
        }
        let par = [Json::from(de), Json::from(xs[i])];
        saida.push(Json::Lista(
            linha.map(Json::from).into_iter().chain(par).collect(),
        ));
        i += 1;
    }
}

/// As marcas de uma sequência só, em trechos `[de, até]`.
fn marcas_json(m: &Marcas<usize>) -> Json {
    let lista = |xs: &[usize]| {
        let mut v = Vec::new();
        trechos(xs, None, &mut v);
        Json::Lista(v)
    };
    Json::objeto()
        .com("lidas", lista(&m.lidas))
        .com("escritas", lista(&m.escritas))
        .com("passadas", lista(&m.passadas))
        .com("linhas", Json::Lista(Vec::new()))
}

/// Uma tabela de objetos: os campos que viram coluna, o número do objeto de
/// cada linha, as células que o passo usou (`[linha, coluna, escrita]`) e as
/// variáveis que apontam para uma linha.
fn tabela_json(r: &Retrato, t: &Tabela) -> Json {
    let textos = |xs: &[Txt]| Json::Lista(xs.iter().map(|x| Json::from(&**x)).collect());
    let mut celulas = Vec::new();
    let mut usadas = BTreeSet::new();
    for (i, id) in t.linhas.iter().enumerate() {
        let Some(id) = id else { continue };
        let mut por = |coluna: Option<usize>, escrita: bool| {
            usadas.insert(i);
            if let Some(j) = coluna {
                celulas.push(Json::Lista(vec![
                    Json::from(i),
                    Json::from(j),
                    Json::from(escrita),
                ]));
            }
        };
        let de = |nome: &str| t.colunas.iter().position(|c| **c == *nome);
        for (campo, escrita) in r.usos.campos.get(id).into_iter().flatten() {
            por(de(campo), *escrita);
        }
        if let Some(m) = r.usos.chaves.get(id) {
            for (ks, escrita) in [(&m.lidas, false), (&m.escritas, true)] {
                for k in ks {
                    if let Visto::Simples { texto, .. } = k {
                        por(de(texto.trim_matches('"')), escrita);
                    }
                }
            }
        }
    }
    let linhas: Vec<Json> = t.linhas.iter().map(|l| Json::from(*l)).collect();
    let nomes = t.nomes.iter().map(|(n, i)| {
        Json::objeto()
            .com("nome", &**n)
            .com("eixo", 0usize)
            .com("valor", *i)
    });
    Json::objeto()
        .com("classe", t.classe.as_str())
        .com("registro", r.classes.eh_registro(&t.classe))
        .com("colunas", textos(&t.colunas))
        .com("faltam", t.faltam)
        .com("linhas", Json::Lista(linhas))
        .com("celulas", Json::Lista(celulas))
        .com("nomes", Json::Lista(nomes.collect()))
}

/// Um valor da biblioteca para a página desenhar.
fn nativo_json(n: &NativoVisto) -> Json {
    let lista = |xs: &[String]| Json::Lista(xs.iter().map(|x| Json::from(x.as_str())).collect());
    let j = Json::objeto().com("tipo", n.tipo).com("curto", n.curto());
    match &n.vista {
        Vista::Campos(_) => j,
        Vista::Tabela {
            colunas,
            linhas,
            total_linhas,
            total_colunas,
        } => j
            .com("colunas", lista(colunas))
            .com(
                "linhas",
                Json::Lista(linhas.iter().map(|l| lista(l)).collect()),
            )
            .com("totalLinhas", *total_linhas)
            .com("totalColunas", *total_colunas),
        Vista::Valores { nome, itens, total } => j
            .com("nome", nome.as_str())
            .com("itens", lista(itens))
            .com("total", *total),
        Vista::Imagem {
            endereco,
            largura,
            altura,
        } => j
            .com("imagem", endereco.as_str())
            .com("largura", *largura)
            .com("altura", *altura),
    }
}

/// As marcas de uma grade: vetor (`[de, até]`) ou matriz (`[linha, de, até]`).
/// Na cena, as casas já usadas são as da volta de agora.
fn marcas_da_grade(r: &Retrato, g: &Grade, cena: bool) -> Json {
    let u = &r.usos;
    let vazia = Marcas::default();
    let do_vetor = |id: &u64| -> Option<Marcas<usize>> {
        if !cena {
            return u.casas.get(id).cloned();
        }
        let passadas = u.cena.passadas.get(id);
        if passadas.is_none() && !u.casas.contains_key(id) {
            return None;
        }
        let m = u.casas.get(id).unwrap_or(&vazia);
        Some(Marcas {
            lidas: m.lidas.clone(),
            escritas: m.escritas.clone(),
            passadas: passadas.cloned().unwrap_or_default(),
        })
    };
    let (mut lidas, mut escritas, mut passadas) = (Vec::new(), Vec::new(), Vec::new());
    let mut linhas = Vec::new();
    let mut juntar = |m: &Marcas<usize>, linha: Option<usize>| {
        trechos(&m.lidas, linha, &mut lidas);
        trechos(&m.escritas, linha, &mut escritas);
        trechos(&m.passadas, linha, &mut passadas);
    };
    if g.forma == "matriz" {
        let mut usadas = Vec::new();
        for (i, id) in g.linhas.iter().enumerate() {
            if let Some(m) = do_vetor(id) {
                juntar(&m, Some(i));
                if !m.lidas.is_empty() || !m.escritas.is_empty() {
                    usadas.push(i);
                }
            }
        }
        // `m[i]` sem a coluna: o programa pegou a linha inteira
        if let Some(m) = u.casas.get(&g.id) {
            linhas = m
                .lidas
                .iter()
                .chain(&m.escritas)
                .filter(|i| !usadas.contains(i))
                .map(|&i| Json::from(i))
                .collect();
        }
    } else if let Some(m) = do_vetor(&g.id) {
        juntar(&m, None);
    } else if let Some(m) = u.chaves.get(&g.id) {
        let montao: HashMap<u64, &Caixa> = r.montao.iter().map(|(id, c)| (*id, &**c)).collect();
        let caixa = montao.get(&g.id).copied();
        let posicoes = |ks: &[Visto]| -> Vec<usize> {
            let mut v: Vec<usize> = match caixa {
                Some(Caixa::Dicionario(xs)) => ks
                    .iter()
                    .filter_map(|k| xs.iter().position(|(c, _)| mesma_chave(&montao, c, k)))
                    .collect(),
                Some(Caixa::Conjunto(xs)) => ks
                    .iter()
                    .filter_map(|k| xs.iter().position(|c| mesma_chave(&montao, c, k)))
                    .collect(),
                _ => Vec::new(),
            };
            v.sort_unstable();
            v
        };
        juntar(
            &Marcas {
                lidas: posicoes(&m.lidas),
                escritas: posicoes(&m.escritas),
                passadas: posicoes(&m.passadas),
            },
            None,
        );
    }
    Json::objeto()
        .com("lidas", Json::Lista(lidas))
        .com("escritas", Json::Lista(escritas))
        .com("passadas", Json::Lista(passadas))
        .com("linhas", Json::Lista(linhas))
}

/// O texto que identifica uma chave: duas tuplas iguais são a mesma chave,
/// mesmo em caixas diferentes.
fn texto_de_chave(montao: &HashMap<u64, &Caixa>, v: &Visto) -> String {
    match v {
        Visto::Simples { texto, .. } => texto.clone(),
        Visto::Ref(id) => match montao.get(id) {
            Some(Caixa::Tupla(xs)) => {
                let partes: Vec<String> = xs.iter().map(|x| texto_de_chave(montao, x)).collect();
                format!("({})", partes.join(", "))
            }
            _ => format!("#{id}"),
        },
    }
}

fn mesma_chave(montao: &HashMap<u64, &Caixa>, a: &Visto, b: &Visto) -> bool {
    match (a, b) {
        (Visto::Simples { tipo, .. }, Visto::Simples { tipo: t, .. }) if tipo == t => a == b,
        _ => texto_de_chave(montao, a) == texto_de_chave(montao, b),
    }
}

/// O que só o dicionário e o conjunto têm: a chave procurada que não está
/// lá, as variáveis que servem de chave e as casas usadas dentro dos valores.
fn extras_das_chaves(r: &Retrato, g: &Grade, j: &mut Json) {
    let montao: HashMap<u64, &Caixa> = r.montao.iter().map(|(id, c)| (*id, &**c)).collect();
    let montao = &montao;
    let caixa = montao.get(&g.id).copied();
    let chaves: Vec<String> = match caixa {
        Some(Caixa::Dicionario(xs)) => xs.iter().map(|(k, _)| texto_de_chave(montao, k)).collect(),
        Some(Caixa::Conjunto(xs)) => xs.iter().map(|k| texto_de_chave(montao, k)).collect(),
        _ => return,
    };
    let lugar = |v: &Visto| {
        let t = texto_de_chave(montao, v);
        (chaves.iter().position(|c| *c == t), t)
    };
    if let Some(m) = r.usos.chaves.get(&g.id) {
        let mut faltam: Vec<String> = Vec::new();
        for (onde, t) in m.lidas.iter().map(lugar) {
            if onde.is_none() && !faltam.contains(&t) {
                faltam.push(t);
            }
        }
        if !faltam.is_empty() {
            let faltam = faltam.iter().map(|t| Json::from(t.as_str())).collect();
            j.inserir("faltam", Json::Lista(faltam));
        }
    }
    let mut nomes: Vec<Json> = Vec::new();
    let mut vistos: Vec<&Txt> = Vec::new();
    for n in &r.usos.nomeadas {
        if n.estrutura != Some(g.id) || vistos.contains(&&n.nome) {
            continue;
        }
        vistos.push(&n.nome);
        let (onde, t) = lugar(&n.valor);
        let x = Json::objeto()
            .com("nome", &*n.nome)
            .com("eixo", 0usize)
            .com("valor", onde.map_or(-1, |i| i as i64))
            .com("texto", t);
        nomes.push(x);
    }
    j.inserir("apontados", Json::Lista(nomes));
    let Some(Caixa::Dicionario(xs)) = caixa else {
        return;
    };
    let mut dentro: Vec<Json> = Vec::new();
    for (_, v) in xs {
        let Visto::Ref(id) = v else { continue };
        if r.usos.casas.contains_key(id) || r.usos.chaves.contains_key(id) {
            let interna = Grade {
                id: *id,
                forma: "vetor",
                linhas: Vec::new(),
                rede: None,
                rotulos: Vec::new(),
                nomes: Default::default(),
                barras: None,
                topo: None,
            };
            dentro.push(Json::Lista(vec![
                Json::from(*id),
                marcas_da_grade(r, &interna, false),
            ]));
        }
    }
    if !dentro.is_empty() {
        j.inserir("dentro", Json::Lista(dentro));
    }
}

/// O dicionário em que cada chave guarda um vetor é uma lista de listas com a
/// chave no lugar do número da linha: as linhas, o que a linha do código leu
/// nelas e as variáveis que dizem uma casa.
fn dicionario_aberto(r: &Retrato, g: &Grade) -> Option<Json> {
    let Some(Caixa::Dicionario(xs)) = r.caixa(g.id) else {
        return None;
    };
    let simples = |v: &Visto| matches!(v, Visto::Simples { .. });
    let tupla = |v: &Visto| match v {
        Visto::Ref(id) => matches!(r.caixa(*id), Some(Caixa::Tupla(ys)) if ys.iter().all(simples)),
        Visto::Simples { .. } => false,
    };
    // um contato com o nome e os telefones cabe numa casa
    let lista_curta = |v: &Visto| match v {
        Visto::Ref(id) => matches!(r.caixa(*id), Some(Caixa::Vetor(ys)) if ys.iter().all(simples)),
        Visto::Simples { .. } => true,
    };
    let ficha = |v: &Visto| match v {
        Visto::Ref(id) => {
            matches!(r.caixa(*id), Some(Caixa::Objeto { campos, .. }) if campos.len() < 5 && campos.iter().all(|(_, x)| lista_curta(x)))
        }
        Visto::Simples { .. } => false,
    };
    let linhas = xs.iter().map(|(_, v)| match v {
        Visto::Ref(id) => match r.caixa(*id) {
            Some(Caixa::Vetor(ys)) if ys.iter().all(|y| lista_curta(y) || tupla(y) || ficha(y)) => {
                Some(*id)
            }
            _ => None,
        },
        Visto::Simples { .. } => None,
    });
    let g = Grade {
        id: g.id,
        forma: "matriz",
        linhas: linhas.collect::<Option<_>>()?,
        rede: None,
        rotulos: Vec::new(),
        nomes: Default::default(),
        barras: None,
        topo: None,
    };
    let grade = g.linhas.iter().map(|&l| Json::from(l)).collect();
    Some(
        Json::objeto()
            .com("grade", Json::Lista(grade))
            .com("marcas", marcas_da_grade(r, &g, true))
            .com("apontados", apontados_da_grade(r, &g, true)),
    )
}

/// As variáveis que dizem uma posição da grade: `{"nome", "eixo", "valor"}`,
/// com o eixo 0 para a posição (ou a linha) e 1 para a coluna.
fn apontados_da_grade(r: &Retrato, g: &Grade, cena: bool) -> Json {
    let todos = if cena {
        &r.usos.cena.apontados
    } else {
        &r.usos.apontados
    };
    let mut v: Vec<(Txt, u8, i64)> = Vec::new();
    let mut por = |nome: &Txt, eixo: u8, valor: i64| {
        if !v.iter().any(|(n, e, _)| n == nome && *e == eixo) {
            v.push((nome.clone(), eixo, valor));
        }
    };
    let linha_de = |id: u64| g.linhas.iter().position(|l| *l == id);
    for a in todos {
        if a.estrutura == g.id {
            por(&a.nome, a.eixo, a.valor);
        } else if linha_de(a.estrutura).is_some() && a.eixo == 0 {
            por(&a.nome, 1, a.valor);
        }
    }
    // uma variável que guarda uma linha da matriz (`para linha em m`)
    for (nome, x) in r.quadros.last().iter().flat_map(|q| &q.variaveis) {
        if let Visto::Ref(id) = x {
            if let Some(i) = linha_de(*id) {
                por(nome, 0, i as i64);
            }
        }
    }
    // onde a roda de um objeto começa: ele soma a outra conta antes de virar
    // posição, mas é uma casa deste vetor
    let mut da_roda: Vec<Txt> = Vec::new();
    if let ("vetor", true, Some(Caixa::Vetor(xs))) = (g.forma, cena, r.caixa(g.id)) {
        for (nome, valor) in comecos_da_roda(r, g.id, xs.len()) {
            if !v.iter().any(|(n, ..)| *n == nome) && !r.usos.cena.de_outro.contains(&nome) {
                v.push((nome.clone(), 0, valor));
                da_roda.push(nome);
            }
        }
    }
    Json::Lista(
        v.into_iter()
            .map(|(nome, eixo, valor)| {
                let campo = da_roda.contains(&nome)
                    || cena && r.usos.cena.campos.contains(&(g.id, nome.clone()));
                let mut j = Json::objeto()
                    .com("nome", &*nome)
                    .com("eixo", usize::from(eixo))
                    .com("valor", valor);
                if campo {
                    j.inserir("campo", true);
                }
                if cena && r.usos.cena.guardados.contains(&(g.id, nome.clone())) {
                    j.inserir("guarda", true);
                }
                if cena && r.usos.cena.longe.contains(&(g.id, nome.clone())) {
                    j.inserir("longe", true);
                }
                if cena && r.usos.cena.fracos.contains(&(g.id, nome.clone())) {
                    j.inserir("limite", true);
                }
                j
            })
            .collect(),
    )
}

/// Os campos que dizem uma posição que dá a volta, quando o vetor é o único do
/// objeto que os guarda.
fn comecos_da_roda(r: &Retrato, id: u64, casas: usize) -> Vec<(Txt, i64)> {
    let ind = &r.classes.indicios;
    if !ind.tem_voltas() {
        return Vec::new();
    }
    let eh = |v: &Visto| matches!(v, Visto::Ref(x) if *x == id);
    let vetor =
        |v: &Visto| matches!(v, Visto::Ref(x) if matches!(r.caixa(*x), Some(Caixa::Vetor(_))));
    let dono = r.montao.iter().find_map(|(_, c)| match &**c {
        Caixa::Objeto { classe, campos } if campos.iter().any(|(_, v)| eh(v)) => {
            Some((classe, campos))
        }
        _ => None,
    });
    let Some((classe, campos)) =
        dono.filter(|(_, cs)| cs.iter().filter(|(_, v)| vetor(v)).count() == 1)
    else {
        return Vec::new();
    };
    let quais: Vec<&str> = ind.voltas_da_classe(classe).collect();
    let daqui = campos.iter().filter(|(n, _)| quais.contains(&&**n));
    daqui
        .filter_map(|(n, v)| match v {
            Visto::Simples { texto, .. } => {
                let k: i64 = texto.parse().ok()?;
                (0..casas as i64).contains(&k).then(|| (n.clone(), k))
            }
            Visto::Ref(_) => None,
        })
        .collect()
}

/// Um desenho do painel: o de sempre, com a frase que diz de onde veio a
/// forma e os campos simples da estrutura (`tamanho`).
fn cena_do_painel(d: &Desenho) -> Json {
    let mut j = desenho_json(d);
    let cena = cena::montar(d);
    if !cena.nomes.is_empty() {
        let nomes = cena
            .nomes
            .iter()
            .map(|(n, k)| Json::Lista(vec![Json::from(n.as_str()), Json::from(k.as_str())]));
        j.inserir("apontam", Json::Lista(nomes.collect()));
    }
    if !cena.ordem.is_empty() {
        let ordem = cena.ordem.iter().map(|k| Json::from(k.as_str()));
        j.inserir("ordem", Json::Lista(ordem.collect()));
    }
    if matches!(&d.corpo, desenho::Corpo::Arvore(a) if a.irmao.is_some()) {
        j.inserir("irmaos", true);
    }
    if !d.porque.is_empty() {
        j.inserir("porque", d.porque.as_str());
    }
    let p = &d.pintura;
    if !p.chaves.is_empty() {
        let lista =
            |xs: &[String]| Json::Lista(xs.iter().map(|x| Json::from(x.as_str())).collect());
        let nomes = |xs: &[Txt]| Json::Lista(xs.iter().map(|n| Json::from(&**n)).collect());
        let mut t = Json::objeto()
            .com("chaves", lista(&p.chaves))
            .com("ponteiros", nomes(&p.ponteiros))
            .com("andam", nomes(&p.andam));
        if let Some(v) = &p.vistos {
            t.inserir("vistos", lista(v));
        }
        if let Some(v) = &p.escolhidas {
            t.inserir("escolhidas", lista(v));
        }
        let pares = |xs: &[(Txt, String)]| {
            let par = |(n, c): &(Txt, String)| {
                Json::Lista(vec![Json::from(&**n), Json::from(c.as_str())])
            };
            Json::Lista(xs.iter().map(par).collect())
        };
        if p.dois_lados {
            t.inserir("apontam", pares(&p.apontam));
        }
        if !p.nas_ligacoes.is_empty() {
            t.inserir("nasLigacoes", pares(&p.nas_ligacoes));
        }
        if p.da_lista {
            t.inserir("daLista", true);
        }
        if p.anotados {
            t.inserir("anotados", true);
        }
        if let Some(n) = p.grupos {
            t.inserir("grupos", n);
        }
        j.inserir("pintura", t);
    }
    if let Some(n) = p.fim {
        j.inserir("fim", n);
    }
    if !d.campos.is_empty() {
        let campos = d
            .campos
            .iter()
            .map(|(n, v)| Json::Lista(vec![Json::from(&**n), Json::from(v.as_str())]));
        j.inserir("campos", Json::Lista(campos.collect()));
    }
    j
}

/// Os campos que a linha leu, `[número do objeto, campo]`: a frase diz que
/// `esq de 8 é nulo`, o que nenhuma peça do desenho mostra.
fn campos_lidos(r: &Retrato) -> Json {
    let mut v: Vec<(u64, &Txt)> = r
        .usos
        .campos
        .iter()
        .flat_map(|(id, cs)| cs.iter().map(move |(c, escrita)| (*id, c, *escrita)))
        .filter(|(.., escrita)| !escrita)
        .map(|(id, c, _)| (id, c))
        .collect();
    v.sort_unstable();
    v.truncate(12);
    Json::Lista(
        v.into_iter()
            .map(|(id, c)| Json::Lista(vec![Json::from(id), Json::from(&**c)]))
            .collect(),
    )
}

/// As estruturas do passo para o painel do editor, sem o aluno marcar nada, e
/// os números das caixas do montão que os desenhos já mostram.
pub fn painel_json(r: &Retrato) -> (Json, Json) {
    itens_json(r, painel::painel(r), false)
}

/// O mesmo, com o que o modo de assistir recebe pronto.
pub fn painel_da_cena_json(r: &Retrato) -> (Json, Json) {
    itens_json(r, painel::painel_da_cena(r), true)
}

/// As listas escritas nos laços abertos, para a cena.
pub fn listas_da_cena_json(r: &Retrato) -> Option<Json> {
    let um = |l: &ListaDaVolta| {
        let itens = l.itens.iter().map(visto_json);
        let mut j = Json::objeto()
            .com("laco", l.laco)
            .com("nome", &*l.nome)
            .com("itens", Json::Lista(itens.collect()))
            .com("onde", l.onde);
        if l.espera {
            j.inserir("espera", true);
        }
        j
    };
    let ls = &r.usos.cena.listas;
    (!ls.is_empty()).then(|| Json::Lista(ls.iter().map(um).collect()))
}

/// O intervalo de uma busca pela metade, para a cena.
pub fn retas_da_cena_json(r: &Retrato) -> Option<Json> {
    let x = r.usos.cena.retas.first()?;
    let valores = x
        .valores
        .iter()
        .map(|v| v.as_ref().map_or(Json::Nulo, visto_json));
    let mut j = Json::objeto()
        .com(
            "nomes",
            Json::Lista(x.nomes.iter().map(|n| Json::from(&**n)).collect()),
        )
        .com("valores", Json::Lista(valores.collect()));
    if x.espera {
        j.inserir("espera", true);
    }
    Some(j)
}

/// Os textos que a função de agora lê letra por letra, para a cena.
pub fn letras_da_cena_json(r: &Retrato) -> Option<Json> {
    let ls = &r.usos.cena.letras;
    let um = |t: &LetrasVistas| {
        let apontados = t.apontados.iter().map(|(n, v)| {
            let mut j = Json::objeto()
                .com("nome", &**n)
                .com("eixo", 0usize)
                .com("valor", *v);
            if t.guardados.contains(n) {
                j.inserir("guarda", true);
            }
            if t.longe.contains(n) {
                j.inserir("longe", true);
            }
            j
        });
        let mut j = Json::objeto()
            .com("nome", t.nome.as_str())
            .com("total", t.total)
            .com("marcas", marcas_json(&t.marcas))
            .com("apontados", Json::Lista(apontados.collect()));
        if let Some(t) = t.trecho {
            j.inserir("trecho", trecho_json(t));
        }
        let da_volta = |f: &str| {
            let papeis = r.classes.indicios.de(f, &t.nome);
            papeis.iter().any(|p| p.circular)
        };
        let funcao = r.quadros.last().map_or("", |q| nome_da_funcao(&q.funcao));
        if da_volta(funcao) || da_volta("") {
            j.inserir("circular", true);
        }
        j
    };
    let mut todas: Vec<Json> = ls.iter().map(um).collect();
    todas.extend(bits_da_cena(r));
    (!todas.is_empty()).then_some(Json::Lista(todas))
}

/// Os inteiros que a função de agora usa como um conjunto de bits: uma casa
/// para cada bit, a do 0 primeiro.
fn bits_da_cena(r: &Retrato) -> Vec<Json> {
    let Some(q) = r.quadros.last() else {
        return Vec::new();
    };
    let ind = &r.classes.indicios;
    let funcao = match r.quadros.len() {
        1 => "",
        _ => nome_da_funcao(&q.funcao),
    };
    let numero = |v: &Visto| match v {
        Visto::Simples { texto, tipo } if *tipo == "inteiro" => texto.parse::<u32>().ok(),
        _ => None,
    };
    let mut achados: Vec<(String, u32, &[String])> = Vec::new();
    let daqui = q.variaveis.iter().map(|x| (funcao, x));
    for (f, (n, v)) in daqui.chain(r.globais.iter().map(|x| ("", x))) {
        if let (Some(quais), Some(x)) = (ind.bits_de(f, n), numero(v)) {
            if !achados.iter().any(|a| *a.0 == **n) {
                achados.push((n.to_string(), x, quais));
            }
        }
        if let ("isto", Visto::Ref(id)) = (&**n, v) {
            let Some(Caixa::Objeto { classe, campos }) = r.caixa(*id) else {
                continue;
            };
            for (c, v) in campos {
                if let (Some(quais), Some(x)) = (ind.bits_de(&format!(".{classe}"), c), numero(v)) {
                    achados.push((format!("isto.{c}"), x, quais));
                }
            }
        }
    }
    let valor = |n: &str| {
        let achado = q
            .variaveis
            .iter()
            .chain(&r.globais)
            .find(|(m, _)| **m == *n);
        achado.and_then(|(_, v)| numero(v))
    };
    let em_json = |(nome, x, quais): (String, u32, &[String])| {
        let bits = (u32::BITS - x.leading_zeros()) as usize;
        let apontados: Vec<Json> = quais
            .iter()
            .filter_map(|k| Some((k, valor(k).filter(|v| *v < 32)?)))
            .map(|(k, v)| {
                Json::objeto()
                    .com("nome", k.as_str())
                    .com("eixo", 0usize)
                    .com("valor", v as usize)
            })
            .collect();
        Json::objeto()
            .com("nome", nome.as_str())
            .com("bits", x as usize)
            .com("total", bits)
            .com("marcas", marcas_json(&Default::default()))
            .com("apontados", Json::Lista(apontados))
    };
    achados.into_iter().map(em_json).collect()
}

/// Com que índices o programa lê a grade e, num vetor de textos que é um
/// quadro de letras, as casas dele em uso.
fn da_grade_na_cena(r: &Retrato, g: &Grade, j: &mut Json) {
    if g.forma != "vetor" {
        return;
    }
    if let Some(xs) = r.usos.cena.indices.get(&g.id) {
        j.inserir(
            "indices",
            Json::Lista(xs.iter().map(|&n| Json::from(n)).collect()),
        );
    }
    if let Some(xs) = r.usos.cena.vagas.get(&g.id) {
        let xs = xs.iter().map(|&n| Json::from(n));
        j.inserir("vagas", Json::Lista(xs.collect()));
    }
    if let Some(&k) = r.usos.cena.dobras.get(&g.id) {
        j.inserir("dobra", k);
    }
    if let Some(l) = r.usos.cena.letreiros.get(&g.id) {
        let casas = |xs: &[(usize, usize)]| {
            let uma = |&(a, b): &(usize, usize)| {
                Json::Lista(vec![Json::from(a), Json::from(b), Json::from(b)])
            };
            Json::Lista(xs.iter().map(uma).collect())
        };
        let x = Json::objeto()
            .com("lidas", casas(&l.lidas))
            .com("passadas", casas(&l.passadas));
        j.inserir("letreiro", x);
    }
}

fn trecho_json((de, ate): (i64, i64)) -> Json {
    Json::Lista(vec![Json::from(de), Json::from(ate)])
}

fn itens_json(r: &Retrato, p: painel::Painel, cena: bool) -> (Json, Json) {
    let itens = p
        .itens
        .iter()
        .map(|i| {
            let mut j = match &i.conteudo {
                Conteudo::Cena(d) => {
                    let mut j = cena_do_painel(d);
                    j.inserir("leu", campos_lidos(r));
                    if let Some((_, c)) = p.ligadas.iter().find(|(id, _)| *id == i.id) {
                        j.inserir("cobre", Json::Lista(c.iter().map(|&x| x.into()).collect()));
                    }
                    if let Some((_, rede)) = p.redes.iter().find(|(id, _)| *id == i.id) {
                        j.inserir("rede", cena_do_painel(rede));
                    }
                    if let Some((_, donos, um)) = p.de_donos.iter().find(|(id, ..)| *id == i.id) {
                        j.inserir("donos", *donos);
                        if let Some(d) = um {
                            j.inserir("doDono", cena_do_painel(d));
                        }
                    }
                    j
                }
                Conteudo::Grade(g) => {
                    let mut j = Json::objeto()
                        .com("id", g.id)
                        .com("forma", g.forma)
                        .com(
                            "grade",
                            Json::Lista(g.linhas.iter().map(|&l| Json::from(l)).collect()),
                        )
                        .com("marcas", marcas_da_grade(r, g, cena))
                        .com("apontados", apontados_da_grade(r, g, cena));
                    if g.forma == "vetor" && p.circulares.contains(&g.id) {
                        j.inserir("circular", true);
                    }
                    if let Some(d) = &g.rede {
                        j.inserir("rede", cena_do_painel(d));
                    }
                    if !g.rotulos.is_empty() {
                        let rs = g.rotulos.iter().map(|t| Json::from(t.as_str()));
                        j.inserir("rotulos", Json::Lista(rs.collect()));
                    }
                    if let Some(k) = g.topo {
                        j.inserir("topo", k);
                    }
                    if let Some(a) = &g.barras {
                        let rs = a.retangulos.iter().map(|x| {
                            let mut j = Json::objeto()
                                .com("de", x.de)
                                .com("ate", x.ate)
                                .com("altura", x.altura)
                                .com("entre", x.entre);
                            if let Some((n, v)) = &x.area {
                                j.inserir("area", format!("{n} {v}"));
                            }
                            j
                        });
                        j.inserir("barras", Json::Lista(rs.collect()));
                        let ps = a.pontas.iter().map(|(n, k)| {
                            Json::Lista(vec![Json::from(n.as_str()), Json::from(*k)])
                        });
                        j.inserir("pontas", Json::Lista(ps.collect()));
                    }
                    for (qual, ns) in ["nomesDasLinhas", "nomesDasColunas"].iter().zip(&g.nomes) {
                        if !ns.is_empty() {
                            let ns = ns.iter().map(|t| Json::from(t.as_str()));
                            j.inserir(qual, Json::Lista(ns.collect()));
                        }
                    }
                    if let Some(n) = r.usos.cena.da_vez.get(&g.id).filter(|_| cena) {
                        // num vetor as casas já lidas dizem onde o laço está
                        let nome = if matches!(g.forma, "dicionário" | "conjunto") {
                            "daVez"
                        } else {
                            "naVolta"
                        };
                        j.inserir(nome, *n);
                    }
                    if matches!(g.forma, "dicionário" | "conjunto") {
                        extras_das_chaves(r, g, &mut j);
                    }
                    if let (true, "dicionário", Some(x)) = (cena, g.forma, dicionario_aberto(r, g))
                    {
                        j.inserir("abre", x);
                    }
                    j
                }
                Conteudo::Tabela(t) => {
                    let g = Grade {
                        id: t.id,
                        forma: t.forma,
                        linhas: Vec::new(),
                        rede: None,
                        rotulos: Vec::new(),
                        nomes: Default::default(),
                        barras: None,
                        topo: None,
                    };
                    let mut j = Json::objeto()
                        .com("id", t.id)
                        .com("forma", t.forma)
                        .com("grade", Json::Lista(Vec::new()))
                        .com("marcas", marcas_da_grade(r, &g, cena))
                        .com("apontados", apontados_da_grade(r, &g, cena))
                        .com("tabela", tabela_json(r, t));
                    if let Some(d) = &t.rede {
                        j.inserir("rede", cena_do_painel(d));
                    }
                    j
                }
                Conteudo::Texto(k) => {
                    let t = &r.usos.textos[*k];
                    let letras = t.letras.iter().map(|l| Json::from(l.as_str()));
                    let apontados = t.apontados.iter().map(|(n, v)| {
                        Json::objeto()
                            .com("nome", &**n)
                            .com("eixo", 0usize)
                            .com("valor", *v)
                    });
                    Json::objeto()
                        .com("id", i.id)
                        .com("forma", "texto")
                        .com("grade", Json::Lista(Vec::new()))
                        .com("letras", Json::Lista(letras.collect()))
                        .com("marcas", marcas_json(&t.marcas))
                        .com("apontados", Json::Lista(apontados.collect()))
                }
                Conteudo::Nativo(n) => Json::objeto()
                    .com("id", i.id)
                    .com("forma", n.tipo)
                    .com("nativo", nativo_json(n)),
            };
            j.inserir(
                "nomes",
                Json::Lista(i.nomes.iter().map(|n| Json::from(n.as_str())).collect()),
            );
            if i.espera {
                j.inserir("espera", true);
            }
            let vetor = !matches!(i.conteudo, Conteudo::Cena(_));
            if let (true, Conteudo::Grade(g)) = (cena, &i.conteudo) {
                da_grade_na_cena(r, g, &mut j);
            }
            for (eixo, campo) in [(0, "trecho"), (1, "trechoColunas")] {
                if let (true, true, Some(t)) = (cena, vetor, r.usos.cena.trechos.get(&(i.id, eixo)))
                {
                    j.inserir(campo, trecho_json(*t));
                }
            }
            j
        })
        .collect();
    let mut cobertas: Vec<u64> = p.cobertas.into_iter().collect();
    cobertas.sort_unstable();
    (
        Json::Lista(itens),
        Json::Lista(cobertas.into_iter().map(Json::from).collect()),
    )
}

/// De onde veio um desenho gravado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origem {
    /// A estrutura mudou neste passo.
    Passo,
    /// O programa chamou `desenhar`.
    Chamada,
}

/// Um desenho gravado durante a execução.
#[derive(Debug, Clone)]
pub struct Gravado {
    pub origem: Origem,
    /// Número do passo (a partir de 1) em que foi feito.
    pub passo: usize,
    pub linha: usize,
    /// O trecho que ia executar.
    pub trecho: Span,
    pub desenho: Desenho,
}

/// O resultado de `gravar_desenhos`.
#[derive(Debug, Clone, Default)]
pub struct Desenhos {
    pub gravados: Vec<Gravado>,
    pub saida: String,
    pub erro: Option<ErroExec>,
    /// Passou do máximo de passos (o resto rodou sem desenhar).
    pub truncado: bool,
}

impl Desenhos {
    /// Os desenhos que valem para o comando: as chamadas de `desenhar`, se o
    /// programa fez alguma; senão, os passos em que uma estrutura mudou.
    pub fn escolhidos(&self) -> Vec<&Gravado> {
        let chamadas: Vec<&Gravado> = self
            .gravados
            .iter()
            .filter(|g| g.origem == Origem::Chamada)
            .collect();
        if chamadas.is_empty() {
            self.gravados.iter().collect()
        } else {
            chamadas
        }
    }
}

#[derive(Default)]
struct Estado {
    gravados: Vec<Gravado>,
    numeracao: Numeracao,
    /// O último texto desenhado de cada estrutura (pelo número do objeto).
    ultimo: HashMap<u64, String>,
    passos: usize,
    trecho: Span,
    truncado: bool,
}

impl Estado {
    /// Guarda o desenho das estruturas que mudaram desde a última vez.
    fn conferir(&mut self, r: &Retrato, trecho: Span) {
        let passo = self.passos;
        for d in desenho::desenhos_do_retrato(r) {
            let Some(id) = d.id else { continue };
            let texto = d.em_texto();
            if self.ultimo.get(&id) == Some(&texto) {
                continue;
            }
            self.ultimo.insert(id, texto);
            self.gravados.push(Gravado {
                origem: Origem::Passo,
                passo,
                linha: 0,
                trecho,
                desenho: d,
            });
        }
    }
}

struct Desenhista {
    estado: Rc<RefCell<Estado>>,
    maximo: usize,
}

impl Observador for Desenhista {
    fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle {
        let mut e = self.estado.borrow_mut();
        e.passos += 1;
        e.trecho = trecho;
        if e.passos > self.maximo {
            e.truncado = true;
            return Controle::Continuar;
        }
        let r = vm.retrato(&mut e.numeracao);
        e.conferir(&r, trecho);
        Controle::Continuar
    }

    fn desenho(&mut self, _vm: &Vm, d: &Desenho) {
        let mut e = self.estado.borrow_mut();
        let (passo, trecho) = (e.passos, e.trecho);
        e.gravados.push(Gravado {
            origem: Origem::Chamada,
            passo,
            linha: 0,
            trecho,
            desenho: d.clone(),
        });
    }
}

/// Executa o projeto guardando os desenhos: um a cada passo em que uma
/// estrutura marcada muda e um a cada chamada de `desenhar`.
pub fn gravar_desenhos(
    p: &Projeto,
    entrada: &str,
    maximo_passos: usize,
    limite_instrucoes: Option<u64>,
) -> Desenhos {
    let captura = Captura::com_entrada(entrada);
    let saida = captura.saida.clone();
    let estado = Rc::new(RefCell::new(Estado::default()));
    let mut vm = nova_vm(Box::new(captura));
    vm.limite_passos = limite_instrucoes;
    vm.nomes_globais = p.nomes_globais.clone();
    vm.observador = Some(Box::new(Desenhista {
        estado: estado.clone(),
        maximo: maximo_passos,
    }));
    let r = crate::executar_projeto(&mut vm, p);
    vm.observador = None;
    let mut e = estado.borrow_mut();
    // O efeito da última linha só aparece depois que o programa termina.
    if !e.truncado {
        let retrato = vm.retrato(&mut e.numeracao);
        let trecho = e.trecho;
        e.conferir(&retrato, trecho);
    }
    drop(vm);
    let saida = saida.borrow().clone();
    let mut gravados = std::mem::take(&mut e.gravados);
    for g in &mut gravados {
        g.linha = localizar(p, g.trecho).1;
    }
    Desenhos {
        gravados,
        saida,
        erro: r.err().filter(|e| e.codigo != "E0000"),
        truncado: e.truncado,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn projeto(codigo: &str) -> Projeto {
        crate::compilar_projeto(
            std::path::Path::new("t.gandr"),
            "t.gandr",
            codigo,
            &crate::ler_do_disco,
        )
        .unwrap_or_else(|_| panic!("não compilou"))
    }

    const PILHA: &str = "@visualizar(como: \"pilha\")
classe Pilha {
    itens: inteiro[] = [];
    empilhar(x: inteiro) { isto.itens.adicionar(x); }
}
var p = novo Pilha();
p.empilhar(1);
p.empilhar(2);
p.empilhar(2 + 1);
";

    #[test]
    fn um_desenho_por_mudanca() {
        let p = projeto(PILHA);
        let d = gravar_desenhos(&p, "", 10_000, None);
        assert!(d.erro.is_none());
        let textos: Vec<String> = d
            .escolhidos()
            .iter()
            .map(|g| g.desenho.em_texto())
            .collect();
        // Vazia, com 1, com 2 e com 3 itens; passos repetidos não contam.
        assert_eq!(textos.len(), 4, "{textos:?}");
        assert!(textos[3].contains("← topo"), "{}", textos[3]);
    }

    #[test]
    fn chamadas_de_desenhar_tem_prioridade() {
        let p = projeto(&format!("{PILHA}desenhar(p);\n"));
        let d = gravar_desenhos(&p, "", 10_000, None);
        let e = d.escolhidos();
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].origem, Origem::Chamada);
        assert_eq!(e[0].linha, 10);
    }

    #[test]
    fn json_do_desenho() {
        let p = projeto(&format!("{PILHA}desenhar(p);\n"));
        let d = gravar_desenhos(&p, "", 10_000, None);
        let j = desenho_json(&d.escolhidos()[0].desenho);
        assert_eq!(j.obter("forma").and_then(Json::texto), Some("pilha"));
        let cena = j.obter("cena").unwrap();
        assert!(cena.obter("largura").and_then(Json::numero).unwrap() > 0.0);
        match cena.obter("pecas") {
            Some(Json::Lista(ps)) => assert!(ps
                .iter()
                .any(|p| p.obter("texto").and_then(Json::texto) == Some("3"))),
            _ => panic!("sem peças"),
        }
    }
}
