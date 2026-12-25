//! Linha do tempo e teste de mesa do editor, para programas de milhões de
//! passos.
//!
//! `rastrear_projeto` devolve todos os passos de uma vez e por isso só grava
//! os primeiros milhares. Aqui a execução é gravada uma vez
//! ([`gandr_cli::viagem`]: onde está cada passo e o que já tinha sido escrito)
//! e fica guardada numa variável de thread, como a sessão do terminal. A
//! página pede só os passos que vai mostrar; a memória de cada um sai de uma
//! reexecução determinística. No navegador, a gravação vive no trabalhador de
//! execução; no app de computador, no canal de execução.

use std::cell::{OnceCell, RefCell};
use std::collections::{HashMap, HashSet};

use gandr_vm::desenho::painel::formas_do_programa;
use gandr_vm::desenho::reconhecer::FormasDasClasses;
use gandr_vm::{Caixa, Retrato};
use std::rc::Rc;

use gandr_cli::desenhos::painel_json;
use gandr_cli::fluxo_vivo::{Contador, Fluxos};
use gandr_cli::json::Json;
use gandr_cli::mesa::{self, Biblioteca, Celula, Grade, LinhaMesa};
use gandr_cli::rastreio::{localizar, passo_json};
use gandr_cli::viagem::{self, OpcoesViagem, Viagem};
use gandr_cli::Projeto;

use crate::projeto::ProjetoWeb;
use crate::{compilar_web, diagnosticos_no_mapa, erro_json, Mapa, LIMITE_PADRAO};

/// Passos gravados quando a página não diz quantos. Cada passo gravado ocupa
/// poucos bytes (onde está e quanto já foi escrito).
pub const PASSOS_VIAGEM: usize = 2_000_000;
/// Máximo de passos devolvidos de uma vez por `viagem_passos`.
pub const PASSOS_POR_PEDIDO: usize = 64;
/// Máximo de linhas do teste de mesa por pedido.
pub const LINHAS_POR_PEDIDO: usize = 500;
/// Passos lidos por pedido do teste de mesa, mesmo sem achar linhas.
pub const PASSOS_POR_PEDACO: usize = 100_000;
/// Máximo de linhas do arquivo CSV.
pub const LINHAS_CSV: usize = 100_000;

pub(crate) struct Sessao {
    pub(crate) viagem: Viagem<Rc<Projeto>>,
    /// Os fluxogramas vivos já montados, um por função.
    fluxos: RefCell<Fluxos>,
    /// As contagens do quadro com todos os fluxogramas (um contador só).
    contador: RefCell<Contador>,
    /// As funções do quadro, na ordem em que a execução entra nelas.
    ordem: RefCell<Option<Vec<String>>>,
    /// A forma dos nós de cada classe, para o modo de assistir.
    formas: OnceCell<FormasDasClasses>,
}

/// Retratos olhados para saber a forma de cada estrutura.
const AMOSTRA: usize = 48;

impl Sessao {
    /// As formas valem para a execução inteira: um passo no meio de uma troca
    /// não faz a árvore virar outra coisa.
    pub(crate) fn com_formas(&self, r: &Retrato) {
        let formas = self.formas.get_or_init(|| {
            let mut amostra = self.viagem.amostra(AMOSTRA);
            for a in &mut amostra {
                a.classes = r.classes.clone();
            }
            formas_do_programa(&r.classes, amostra.iter())
        });
        if r.classes.formas.borrow().is_empty() {
            r.classes.formas.borrow_mut().clone_from(formas);
        }
    }
}

thread_local! {
    static SESSAO: RefCell<Option<Sessao>> = const { RefCell::new(None) };
}

fn sem_gravacao() -> Json {
    Json::objeto().com(
        "erro_interno",
        "não há gravação: rode o passo a passo de novo",
    )
}

pub(crate) fn com_sessao(f: impl FnOnce(&Sessao) -> Json) -> Json {
    SESSAO.with(|s| match &*s.borrow() {
        Some(sessao) => f(sessao),
        None => sem_gravacao(),
    })
}

/// Grava a execução do arquivo principal do projeto e guarda a gravação.
/// Responde como `rastrear_projeto`, sem os passos e com `total` (quantos
/// passos foram gravados).
pub fn viagem_gravar(p: &ProjetoWeb, entrada: &str, max_passos: usize) -> Json {
    SESSAO.with(|s| *s.borrow_mut() = None);
    let proj = match compilar_web(p) {
        Ok(proj) => proj,
        Err((mapa, ds)) => {
            return Json::objeto()
                .com("arquivo", p.principal.as_str())
                .com("saida", "")
                .com("erro", Json::Nulo)
                .com("truncado", false)
                .com("total", 0)
                .com("compilou", false)
                .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa))
        }
    };
    let _pasta = p.abrir_pasta();
    let mapa = Mapa::de_modulos(&proj.modulos);
    let opcoes = OpcoesViagem {
        maximo_passos: if max_passos == 0 {
            PASSOS_VIAGEM
        } else {
            max_passos
        },
        limite_instrucoes: Some(LIMITE_PADRAO),
        janela: 256,
        ..Default::default()
    };
    let v = viagem::gravar(Rc::new(proj), entrada, &opcoes);
    let mut ds = v.projeto().avisos.clone();
    if let Some(e) = &v.erro {
        ds.push(e.para_diagnostico());
    }
    let c = &v.contadores;
    let b = Biblioteca::do_projeto(v.projeto());
    let primeiro = v
        .marcos
        .iter()
        .position(|m| !b.contem(m.trecho))
        .unwrap_or(0);
    let arquivo = v
        .projeto()
        .modulos
        .last()
        .map(|m| m.fonte.nome.clone())
        .unwrap_or_default();
    let j = Json::objeto()
        .com("arquivo", arquivo)
        .com("saida", v.saida.clone())
        .com("erro", v.erro.as_ref().map(|e| erro_json(&mapa, e)))
        .com("truncado", v.truncado)
        .com("total", v.total())
        // a biblioteca importada arma as constantes dela antes da primeira linha do aluno
        .com("primeiro", primeiro)
        .com(
            "contadores",
            Json::objeto()
                .com("passos", c.passos)
                .com("comparacoes", c.comparacoes)
                .com("atribuicoes", c.atribuicoes)
                .com("acessos", c.acessos)
                .com("chamadas", c.chamadas)
                .com("alocacoes", c.alocacoes),
        )
        .com("compilou", true)
        .com("diagnosticos", diagnosticos_no_mapa(&ds, &mapa));
    SESSAO.with(|s| {
        *s.borrow_mut() = Some(Sessao {
            viagem: v,
            fluxos: RefCell::new(Fluxos::default()),
            contador: RefCell::new(Contador::default()),
            ordem: RefCell::new(None),
            formas: OnceCell::new(),
        })
    });
    j
}

/// Os passos `de`, `de + 1`... (até [`PASSOS_POR_PEDIDO`]) no formato do
/// painel de memória, cada um com o número `passo`. Do segundo em diante, um
/// vetor grande vem só com o que mudou (`tamanho` e `muda`); a página o
/// completa com o do passo anterior.
pub fn viagem_passos(de: usize, quantos: usize) -> Json {
    com_sessao(|s| {
        let v = &s.viagem;
        let p = v.projeto();
        let ate = de
            .saturating_add(quantos.clamp(1, PASSOS_POR_PEDIDO))
            .min(v.total());
        let b = Biblioteca::do_projeto(p);
        // os vizinhos no código do aluno: andar um passo não entra na biblioteca
        let mut anteriores = Vec::new();
        let mut ultimo = v.vizinho_do_aluno(&b, de, true);
        for (k, m) in v.marcos.iter().enumerate().take(ate).skip(de) {
            anteriores.push(ultimo);
            if !b.contem(m.trecho) {
                ultimo = Some(k);
            }
        }
        let mut proximos = Vec::new();
        let mut depois = if ate > de {
            v.vizinho_do_aluno(&b, ate - 1, false)
        } else {
            None
        };
        for k in (de..ate).rev() {
            proximos.push(depois);
            if !b.contem(v.marcos[k].trecho) {
                depois = Some(k);
            }
        }
        proximos.reverse();
        let mut antes: Option<Retrato> = None;
        let passos: Vec<Json> = (de..ate)
            .filter_map(|k| {
                let r = v.retrato_com_usos(k)?;
                let mut j = passo_json(
                    p,
                    v.marcos[k].trecho,
                    v.saida_ate(k),
                    v.explicar_ao_aluno(&b, k, anteriores[k - de]),
                    &r,
                    antes.as_ref(),
                );
                let (desenhos, cobertas) = painel_json(&r);
                j.inserir("desenhos", desenhos);
                j.inserir("cobertas", cobertas);
                if r.usos.comparou {
                    j.inserir("comparou", true);
                }
                if r.usos.demais {
                    j.inserir("usosDemais", true);
                }
                j.inserir("passo", k);
                if let Some(a) = anteriores[k - de] {
                    j.inserir("anterior", a);
                }
                if let Some(a) = proximos[k - de] {
                    j.inserir("proximo", a);
                }
                antes = Some(r);
                Some(j)
            })
            .collect();
        Json::objeto()
            .com("total", v.total())
            .com("passos", Json::Lista(passos))
    })
}

fn celula_json(c: &Celula) -> Json {
    let lista = |xs: &[String]| Json::Lista(xs.iter().map(|x| Json::from(x.as_str())).collect());
    let mut j = Json::objeto().com("texto", c.texto.as_str());
    match &c.grade {
        Some(Grade::Vetor(xs)) => j.inserir(
            "grade",
            Json::objeto().com("tipo", "vetor").com("itens", lista(xs)),
        ),
        Some(Grade::Matriz(ls)) => j.inserir(
            "grade",
            Json::objeto()
                .com("tipo", "matriz")
                .com("linhas", Json::Lista(ls.iter().map(|l| lista(l)).collect())),
        ),
        None => {}
    }
    j
}

fn linha_json(p: &Projeto, l: &LinhaMesa) -> Json {
    let (m, linha, _) = localizar(p, l.trecho);
    Json::objeto()
        .com("passo", l.passo)
        .com("linha", linha)
        .com(
            "arquivo",
            p.modulos
                .get(m)
                .map(|m| m.fonte.nome.clone())
                .unwrap_or_default(),
        )
        .com(
            "valores",
            Json::Lista(
                l.valores
                    .iter()
                    .map(|(n, c)| {
                        let mut j = celula_json(c);
                        j.inserir("coluna", n.as_str());
                        j
                    })
                    .collect(),
            ),
        )
        .com("saida", l.saida.as_str())
}

/// Linhas do teste de mesa a partir do passo `de` (até `maximo` linhas ou
/// [`PASSOS_POR_PEDACO`] passos). `proximo` diz de onde pedir o resto
/// (`null`: acabou).
pub fn viagem_mesa(de: usize, maximo: usize) -> Json {
    com_sessao(|s| {
        let v = &s.viagem;
        let p = v.projeto();
        let ate = de.saturating_add(PASSOS_POR_PEDACO);
        let maximo = if maximo == 0 {
            LINHAS_POR_PEDIDO
        } else {
            maximo.min(LINHAS_POR_PEDIDO)
        };
        let pedaco = mesa::mesa_entre(p, v.reexecucao(), de, ate, maximo);
        Json::objeto()
            .com(
                "linhas",
                Json::Lista(pedaco.linhas.iter().map(|l| linha_json(p, l)).collect()),
            )
            .com(
                "proximo",
                pedaco.proximo.map(Json::from).unwrap_or(Json::Nulo),
            )
    })
}

/// Um campo do CSV, entre aspas quando precisa.
fn campo(t: &str) -> String {
    if t.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", t.replace('"', "\"\""))
    } else {
        t.to_string()
    }
}

/// O teste de mesa inteiro em CSV: `passo,linha,<variáveis>,saída`, cada
/// valor só na linha em que mudou, como no papel. Responde
/// `{"csv", "linhas", "completo"}`.
pub fn viagem_csv() -> Json {
    com_sessao(|s| {
        let v = &s.viagem;
        let p = v.projeto();
        let pedaco = mesa::mesa_entre(p, v.reexecucao(), 0, usize::MAX, LINHAS_CSV);
        let mut colunas: Vec<&str> = Vec::new();
        for l in &pedaco.linhas {
            for (n, _) in &l.valores {
                if !colunas.contains(&n.as_str()) {
                    colunas.push(n);
                }
            }
        }
        let mut csv = String::from("passo,linha");
        for c in &colunas {
            csv.push(',');
            csv.push_str(&campo(c));
        }
        csv.push_str(",saída\n");
        for l in &pedaco.linhas {
            let (_, linha, _) = localizar(p, l.trecho);
            csv.push_str(&format!("{},{linha}", l.passo));
            for c in &colunas {
                csv.push(',');
                if let Some((_, cel)) = l.valores.iter().find(|(n, _)| n == c) {
                    csv.push_str(&campo(&cel.texto));
                }
            }
            csv.push(',');
            csv.push_str(&campo(&l.saida));
            csv.push('\n');
        }
        Json::objeto()
            .com("csv", csv)
            .com("linhas", pedaco.linhas.len())
            .com("completo", pedaco.proximo.is_none())
    })
}

fn lista_de_contagens(xs: &[Option<u64>]) -> Json {
    Json::Lista(
        xs.iter()
            .map(|x| x.map(Json::from).unwrap_or(Json::Nulo))
            .collect(),
    )
}

/// O fluxograma vivo no passo `passo`: o da função que está rodando, ou o
/// da função `funcao` (`"Classe.método"`) do mesmo arquivo. Responde
/// `{"passo", "chave", "titulo", "svg", "nos", "arestas", "atual"}`; o `svg`
/// só vem quando a `chave` é outra que `tenho` (a página já tem o desenho).
/// `nos` e `arestas` trazem as contagens na ordem dos `data-no` e
/// `data-aresta` do desenho (`null`: sem contagem).
pub fn viagem_fluxo(passo: usize, funcao: &str, tenho: &str) -> Json {
    com_sessao(|s| {
        let v = &s.viagem;
        let p = v.projeto();
        if v.marcos.is_empty() {
            return Json::objeto().com("erro", "a execução não deu nenhum passo");
        }
        let k = passo.min(v.marcos.len() - 1);
        let pos = v.marcos[k].trecho.inicio;
        let forcada = Some(funcao).filter(|f| !f.is_empty());
        let mut fluxos = s.fluxos.borrow_mut();
        let f = match fluxos.de(p, pos, forcada) {
            Ok(f) => f,
            Err(e) => return Json::objeto().com("passo", k).com("erro", e),
        };
        let mut c = f.contar(&v.marcos, k);
        // Depois do último passo (a página mostra o fim da execução como um
        // passo a mais): o programa principal chegou ao Fim.
        if passo >= v.marcos.len() && f.principal() && v.erro.is_none() && !v.truncado {
            c.atual = f.fim();
        }
        let mut j = Json::objeto()
            .com("passo", k)
            .com("chave", f.chave.as_str())
            .com("titulo", f.titulo.as_str());
        if f.chave != tenho {
            j.inserir("svg", f.svg.as_str());
        }
        j.com("nos", lista_de_contagens(&c.nos))
            .com("arestas", lista_de_contagens(&c.arestas))
            .com("atual", c.atual.map(Json::from).unwrap_or(Json::Nulo))
    })
}

/// O nome da função de uma chave `"<arquivo>:<função>"` (vazio: o programa
/// principal).
fn funcao_da_chave(chave: &str) -> &str {
    chave.rsplit_once(':').map_or("", |(_, f)| f)
}

/// O quadro de um quadro da pilha é desta chave? O primeiro é o programa
/// principal; os outros, pelo nome (`método` ou `Classe.método`).
fn quadro_e_da_chave(i: usize, nome: &str, chave: &str) -> bool {
    let f = funcao_da_chave(chave);
    if i == 0 {
        return f.is_empty();
    }
    !f.is_empty()
        && (f == nome || f.ends_with(&format!(".{nome}")) || nome.ends_with(&format!(".{f}")))
}

/// Todos os fluxogramas da gravação no passo `passo`, para o quadro que
/// mostra as funções lado a lado. Responde
/// `{"passo", "ativa", "pilha", "fluxos"}`: `ativa` é a chave da função
/// que está rodando; `pilha`, do programa principal à função ativa, traz
/// `{"chave", "no", "vezes"}` (o nó em que cada quadro está e quantos
/// quadros seguidos da mesma função, na recursão); `fluxos`, na ordem em
/// que a execução entra em cada função, traz `{"chave", "titulo", "svg",
/// "nos", "arestas", "atual", "esperando", "quadro"}` (ou `"erro"`).
/// `esperando` são os nós das chamadas que ainda não voltaram; `quadro`, o
/// índice do quadro mais alto da pilha desta função (`null`: fora da pilha).
/// O `svg` só vem para as chaves que não estão em `tenho` (uma por linha).
pub fn viagem_fluxos(passo: usize, tenho: &str) -> Json {
    com_sessao(|s| {
        let v = &s.viagem;
        let p = v.projeto();
        let total = v.marcos.len();
        if total == 0 {
            return Json::objeto().com("erro", "a execução não deu nenhum passo");
        }
        let k = passo.min(total - 1);
        let final_ = passo >= total;
        let mut fluxos = s.fluxos.borrow_mut();
        let mut cont = s.contador.borrow_mut();
        let ordem = s
            .ordem
            .borrow_mut()
            .get_or_insert_with(|| fluxos.ordem(p, &v.marcos))
            .clone();
        let ativa = fluxos
            .chave_de(p, v.marcos[k].trecho.inicio)
            .unwrap_or_default();
        // A pilha do passo: (chave, posição, nome do quadro). No passo final
        // só sobra o programa principal.
        let mut quadros: Vec<(String, u32, String)> = Vec::new();
        if !final_ {
            if let Some(r) = v.retrato(k) {
                for q in &r.quadros {
                    if let Some(c) = fluxos.chave_de(p, q.trecho.inicio) {
                        quadros.push((c, q.trecho.inicio, q.funcao.to_string()));
                    }
                }
            }
        }
        if quadros.is_empty() {
            quadros.push((ativa.clone(), v.marcos[k].trecho.inicio, String::new()));
        }
        let tem: HashSet<&str> = tenho.lines().filter(|l| !l.is_empty()).collect();
        let n = quadros.len();
        let mut pilha: Vec<Json> = Vec::new();
        let mut lista: Vec<Json> = Vec::new();
        for chave in &ordem {
            let f = match fluxos.de(p, 0, Some(chave)) {
                Ok(f) => f,
                Err(e) => {
                    lista.push(Json::objeto().com("chave", chave.as_str()).com("erro", e));
                    continue;
                }
            };
            let mut c = f.contar_com(&mut cont, &v.marcos, k);
            if final_ && f.principal() && v.erro.is_none() && !v.truncado {
                c.atual = f.fim();
            }
            if *chave != ativa {
                c.atual = None;
            }
            let mut esperando: Vec<usize> = Vec::new();
            let mut quadro = Json::Nulo;
            for (i, (qc, pos, nome)) in quadros.iter().enumerate() {
                if qc != chave {
                    continue;
                }
                if i + 1 < n {
                    if let Some(no) = f.no_em(*pos) {
                        if !esperando.contains(&no) {
                            esperando.push(no);
                        }
                    }
                }
                if quadro_e_da_chave(i, nome, chave) || (i == 0 && n == 1) {
                    quadro = Json::from(i);
                }
            }
            let mut j = Json::objeto()
                .com("chave", chave.as_str())
                .com("titulo", f.titulo.as_str());
            if !tem.contains(chave.as_str()) {
                j.inserir("svg", f.svg.as_str());
            }
            lista.push(
                j.com("nos", lista_de_contagens(&c.nos))
                    .com("arestas", lista_de_contagens(&c.arestas))
                    .com("atual", c.atual.map(Json::from).unwrap_or(Json::Nulo))
                    .com(
                        "esperando",
                        Json::Lista(esperando.into_iter().map(Json::from).collect()),
                    )
                    .com("quadro", quadro),
            );
        }
        // a pilha com as recursões juntas (fat, fat, fat: uma entrada, 3 vezes)
        let mut i = 0;
        while i < n {
            let c = &quadros[i].0;
            let mut fim = i + 1;
            while fim < n && quadros[fim].0 == *c {
                fim += 1;
            }
            // o nó da entrada mais funda: a chamada que ainda não voltou, ou a atual
            let ultimo = fim - 1;
            let no = if ultimo + 1 < n {
                fluxos
                    .de(p, 0, Some(c))
                    .ok()
                    .and_then(|f| f.no_em(quadros[ultimo].1))
            } else {
                None
            };
            pilha.push(
                Json::objeto()
                    .com("chave", c.as_str())
                    .com("no", no.map(Json::from).unwrap_or(Json::Nulo))
                    .com("vezes", fim - i),
            );
            i = fim;
        }
        Json::objeto()
            .com("passo", k)
            .com("ativa", ativa.as_str())
            .com("pilha", Json::Lista(pilha))
            .com("fluxos", Json::Lista(lista))
    })
}

/// Uma linha marcada para parar, com o que o editor pediu para ela.
struct Alvo {
    /// Os bytes que a linha ocupa, em cada módulo com aquele nome.
    faixas: Vec<(u32, u32)>,
    /// Só para quando a expressão dá verdadeiro.
    condicao: Option<String>,
    /// Só para quando o número de passagens bate (`3`, `>= 3`, `== 3`, `% 2`).
    contagem: Option<String>,
    /// Ponto de registro: escreve a mensagem e não para.
    registro: Option<String>,
}

impl Alvo {
    fn simples(&self) -> bool {
        self.condicao.is_none() && self.contagem.is_none() && self.registro.is_none()
    }
}

/// Lê as linhas marcadas: `"<linha>\t<arquivo>"`, e depois, também
/// separados por tabulação e opcionais, a condição, a contagem e a mensagem
/// de registro.
fn ler_alvos(p: &Projeto, alvos: &str) -> Vec<Alvo> {
    let mut r = Vec::new();
    for l in alvos.lines() {
        let mut partes = l.split('\t');
        let (Some(linha), Some(arquivo)) = (partes.next(), partes.next()) else {
            continue;
        };
        let Ok(linha) = linha.trim().parse::<usize>() else {
            continue;
        };
        let mut opcional = || {
            partes
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(String::from)
        };
        let (condicao, contagem, registro) = (opcional(), opcional(), opcional());
        let mut faixas = Vec::new();
        for m in p.modulos.iter().filter(|m| m.fonte.nome == arquivo) {
            if linha == 0 || linha > m.fonte.total_linhas() {
                continue;
            }
            let texto = &m.fonte.texto;
            let inicio = texto
                .split_inclusive('\n')
                .take(linha - 1)
                .map(str::len)
                .sum::<usize>();
            let fim = inicio + m.fonte.linha(linha).len();
            faixas.push((m.base + inicio as u32, m.base + fim as u32));
        }
        if !faixas.is_empty() {
            r.push(Alvo {
                faixas,
                condicao,
                contagem,
                registro,
            });
        }
    }
    r
}

/// O próximo passo depois de `de` (ou o anterior, com `para_tras`) em que a
/// execução para: uma linha marcada em `alvos` ou logo depois de um
/// `pausar()`. Cada linha de `alvos` é `"<linha>\t<arquivo>"`, com três
/// campos opcionais depois: a condição (uma expressão lógica sobre as
/// variáveis daquele passo), a contagem de passagens e a mensagem de um ponto
/// de registro (`i = {i}`), que não para. Condição, contagem e registro valem
/// a cada vez que a execução entra na linha.
///
/// Sem parada no caminho, para no último passo (ou no primeiro). Responde
/// `{"passo", "motivo", "registros"}`, com o motivo `linha`, `pausar`,
/// `erro` (a condição não pôde ser avaliada; o texto vem em `mensagem`),
/// `fim` ou `inicio`. `registros` traz as mensagens dos pontos de registro
/// entre `de` e a parada, indo para a frente: `[{"passo", "texto"}]`.
pub fn viagem_procurar(de: usize, para_tras: bool, alvos: &str) -> Json {
    use gandr_cli::dap::avaliar::{avaliar, verdade, Escopo};
    use gandr_cli::dap::{contagem_vale, interpolar};

    com_sessao(|s| {
        let v = &s.viagem;
        let total = v.marcos.len();
        if total == 0 {
            return Json::objeto().com("passo", Json::Nulo).com("motivo", "fim");
        }
        let alvos = ler_alvos(v.projeto(), alvos);
        let dentro = |a: &Alvo, k: usize| {
            let q = v.marcos[k].trecho.inicio;
            a.faixas.iter().any(|&(x, y)| x <= q && q <= y)
        };
        let pausas: HashSet<usize> = v.pausas.iter().copied().collect();
        let mut registros = Vec::new();
        let mut erro = None;
        // Pontos só de linha: basta olhar os passos do caminho.
        let achado = if alvos.iter().all(Alvo::simples) {
            let parada = |k: usize| {
                if pausas.contains(&k) {
                    Some("pausar")
                } else if alvos.iter().any(|a| dentro(a, k)) {
                    Some("linha")
                } else {
                    None
                }
            };
            // Voltando do passo final (o virtual, depois do último gravado),
            // o último passo gravado também conta.
            if para_tras {
                (0..de.min(total))
                    .rev()
                    .find_map(|k| parada(k).map(|m| (k, m)))
            } else {
                (de.saturating_add(1)..total).find_map(|k| parada(k).map(|m| (k, m)))
            }
        } else {
            // Com condição, contagem ou registro, a execução é lida desde o
            // começo: as passagens são contadas desde o primeiro passo, e a
            // memória de cada passagem sai da reexecução.
            let mut acertos = vec![0u64; alvos.len()];
            let mut ultimo: Option<(usize, &'static str)> = None;
            let ate = if para_tras { de.min(total) } else { total };
            let mut achado = None;
            for k in 0..ate {
                let mut motivo = pausas.contains(&k).then_some("pausar");
                let mut retrato = None;
                for (i, a) in alvos.iter().enumerate() {
                    if !dentro(a, k) {
                        continue;
                    }
                    if a.simples() {
                        motivo.get_or_insert("linha");
                        continue;
                    }
                    // só a entrada na linha conta como passagem
                    if k > 0 && dentro(a, k - 1) {
                        continue;
                    }
                    let r = retrato.get_or_insert_with(|| v.retrato(k).unwrap_or_default());
                    let montao: HashMap<u64, Caixa> = r
                        .montao
                        .iter()
                        .map(|(id, c)| (*id, (**c).clone()))
                        .collect();
                    let escopo = Escopo {
                        locais: r
                            .quadros
                            .last()
                            .map(|q| q.variaveis.as_slice())
                            .unwrap_or(&[]),
                        globais: r.globais.as_slice(),
                        montao: &montao,
                    };
                    if let Some(c) = &a.condicao {
                        match avaliar(c, &escopo).and_then(|x| verdade(&x)) {
                            Ok(true) => {}
                            Ok(false) => continue,
                            Err(e) => {
                                if k > de || para_tras {
                                    erro.get_or_insert(format!("erro na condição `{c}`: {e}"));
                                    motivo = Some("erro");
                                }
                                continue;
                            }
                        }
                    }
                    acertos[i] += 1;
                    if let Some(c) = &a.contagem {
                        match contagem_vale(c, acertos[i]) {
                            Ok(true) => {}
                            Ok(false) => continue,
                            Err(e) => {
                                erro.get_or_insert(e);
                                motivo = Some("erro");
                                continue;
                            }
                        }
                    }
                    match &a.registro {
                        Some(m) => {
                            if !para_tras && k > de {
                                registros.push(
                                    Json::objeto()
                                        .com("passo", k)
                                        .com("texto", interpolar(m, &escopo)),
                                );
                            }
                        }
                        None => {
                            if motivo != Some("erro") {
                                motivo = Some("linha");
                            }
                        }
                    }
                }
                let Some(m) = motivo else { continue };
                if para_tras {
                    ultimo = Some((k, m));
                } else if k > de {
                    achado = Some((k, m));
                    break;
                }
            }
            if para_tras {
                ultimo
            } else {
                achado
            }
        };
        let (k, motivo) = achado.unwrap_or(if para_tras {
            (0, "inicio")
        } else {
            (total - 1, "fim")
        });
        let mut r = Json::objeto()
            .com("passo", k)
            .com("motivo", motivo)
            .com("registros", Json::Lista(registros));
        if motivo == "erro" {
            if let Some(e) = erro {
                r = r.com("mensagem", e);
            }
        }
        r
    })
}

/// O valor de cada expressão (uma por linha de `expressoes`) no passo `k`,
/// para o painel de observação e para o valor que aparece sob o mouse. Só
/// lê a memória: nomes, campos, índices, `tamanho`, contas, comparações e
/// `e`, `ou`, `não`, sem chamar funções. Responde
/// `{"passo", "valores": [{"expressao", "valor"} ou {"expressao", "erro"}]}`.
pub fn viagem_avaliar(k: usize, expressoes: &str) -> Json {
    use gandr_cli::dap::avaliar::{avaliar, mostrar, Escopo};

    com_sessao(|s| {
        let v = &s.viagem;
        let total = v.marcos.len();
        let k = k.min(total.saturating_sub(1));
        let r = v.retrato(k).unwrap_or_default();
        let montao: HashMap<u64, Caixa> = r
            .montao
            .iter()
            .map(|(id, c)| (*id, (**c).clone()))
            .collect();
        let escopo = Escopo {
            locais: r
                .quadros
                .last()
                .map(|q| q.variaveis.as_slice())
                .unwrap_or(&[]),
            globais: r.globais.as_slice(),
            montao: &montao,
        };
        let valores = expressoes
            .lines()
            .map(str::trim)
            .filter(|e| !e.is_empty())
            .map(|e| {
                let o = Json::objeto().com("expressao", e);
                match avaliar(e, &escopo) {
                    Ok(x) => o.com("valor", mostrar(&x, &montao)),
                    Err(erro) => o.com("erro", erro),
                }
            })
            .collect();
        Json::objeto()
            .com("passo", k)
            .com("valores", Json::Lista(valores))
    })
}

/// A conta por partes do que rodou até o passo `k`: `{"passo", "contas":
/// [{"arquivo", "linha", "coluna", "partes": [{"texto", "com", "valor"}]}]}`.
/// `com` é o pedaço com os valores no lugar dos nomes (nulo se não muda nada).
pub fn viagem_partes(k: usize) -> Json {
    com_sessao(|s| {
        let mapa = Mapa::de_modulos(&s.viagem.projeto().modulos);
        let b = Biblioteca::do_projeto(s.viagem.projeto());
        let contas = s
            .viagem
            .contas(&b, k)
            .into_iter()
            .map(|c| {
                let partes = c
                    .partes
                    .into_iter()
                    .map(|p| {
                        Json::objeto()
                            .com("texto", p.texto)
                            .com("com", p.com)
                            .com("valor", p.valor)
                    })
                    .collect();
                mapa.local_json(c.trecho.inicio)
                    .com("partes", Json::Lista(partes))
            })
            .collect();
        Json::objeto()
            .com("passo", k)
            .com("contas", Json::Lista(contas))
    })
}

/// Esquece a gravação.
pub fn viagem_fechar() {
    SESSAO.with(|s| *s.borrow_mut() = None);
}
