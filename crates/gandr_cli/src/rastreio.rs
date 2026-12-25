//! Rastreio: grava cada passo de uma execução (linha, pilha, globais, montão
//! e saída até ali) para o passo a passo do terminal, o painel de memória do
//! editor web e do VS Code, e a explicação em texto de cada passo.

use gandr_vm::Txt;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gandr_diagnosticos::Span;
use gandr_vm::{
    Caixa, Captura, Contadores, Controle, ErroExec, Numeracao, Observador, Retrato, Visto, Vm,
};

use crate::json::Json;
use crate::{modulo_de, nova_vm, Projeto};

/// Um passo gravado: o programa está prestes a executar `trecho`.
#[derive(Debug, Clone)]
pub struct Passo {
    pub trecho: Span,
    pub retrato: Retrato,
    /// Quantos bytes da saída já tinham sido escritos.
    pub saida: usize,
}

impl Passo {
    pub fn instante(&self) -> Instante<'_> {
        Instante {
            retrato: &self.retrato,
            trecho: self.trecho,
            saida: self.saida,
        }
    }
}

/// Uma execução gravada.
#[derive(Debug, Clone, Default)]
pub struct Rastro {
    pub passos: Vec<Passo>,
    pub saida: String,
    pub erro: Option<ErroExec>,
    /// Passou do máximo de passos gravados (o programa continuou sem gravar).
    pub truncado: bool,
    pub contadores: Contadores,
    /// Coletas de ciclos que liberaram algo.
    pub coletas: Vec<ColetaGravada>,
}

/// O coletor de ciclos liberou valores antes do passo `passo`.
#[derive(Debug, Clone)]
pub struct ColetaGravada {
    /// Índice do próximo passo gravado.
    pub passo: usize,
    pub liberados: usize,
    /// Os valores visíveis liberados, como o painel os mostrava ("No #2").
    pub valores: Vec<String>,
}

#[derive(Default)]
struct Gravacao {
    passos: Vec<Passo>,
    numeracao: Numeracao,
    truncado: bool,
    coletas: Vec<ColetaGravada>,
}

struct Gravador {
    dados: Rc<RefCell<Gravacao>>,
    saida: Rc<RefCell<String>>,
    maximo: usize,
}

impl Observador for Gravador {
    fn passo(&mut self, vm: &Vm, trecho: Span) -> Controle {
        let mut d = self.dados.borrow_mut();
        if d.passos.len() >= self.maximo {
            d.truncado = true;
            return Controle::Continuar;
        }
        let retrato = vm.retrato(&mut d.numeracao);
        let saida = self.saida.borrow().len();
        d.passos.push(Passo {
            trecho,
            retrato,
            saida,
        });
        Controle::Continuar
    }

    fn coleta(&mut self, _vm: &Vm, c: &gandr_vm::Coleta) {
        let mut d = self.dados.borrow_mut();
        let valores = c
            .valores
            .iter()
            .map(|(nome, e)| match d.numeracao.numero(*e) {
                Some(n) => format!("{nome} #{n}"),
                None => nome.to_string(),
            })
            .collect();
        let passo = d.passos.len();
        d.coletas.push(ColetaGravada {
            passo,
            liberados: c.liberados,
            valores,
        });
    }
}

/// Opções do rastreio.
#[derive(Debug, Clone)]
pub struct OpcoesRastreio {
    /// Máximo de passos gravados (o resto da execução roda sem gravar).
    pub maximo_passos: usize,
    /// Máximo de instruções da máquina (para laços infinitos).
    pub limite_instrucoes: Option<u64>,
}

impl Default for OpcoesRastreio {
    fn default() -> Self {
        OpcoesRastreio {
            maximo_passos: 10_000,
            limite_instrucoes: Some(50_000_000),
        }
    }
}

/// Executa o projeto gravando cada passo.
pub fn rastrear(p: &Projeto, entrada: &str, opcoes: &OpcoesRastreio) -> Rastro {
    let captura = Captura::com_entrada(entrada);
    let saida = captura.saida.clone();
    let dados = Rc::new(RefCell::new(Gravacao::default()));
    let mut vm = nova_vm(Box::new(captura));
    vm.limite_passos = opcoes.limite_instrucoes;
    vm.nomes_globais = p.nomes_globais.clone();
    crate::usos::ligar_vistas(&mut vm, p);
    vm.observador = Some(Box::new(Gravador {
        dados: dados.clone(),
        saida: saida.clone(),
        maximo: opcoes.maximo_passos,
    }));
    let r = crate::executar_projeto(&mut vm, p);
    let contadores = vm.contadores;
    vm.observador = None;
    drop(vm);
    let g = Rc::try_unwrap(dados)
        .map(RefCell::into_inner)
        .unwrap_or_else(|rc| {
            let mut b = rc.borrow_mut();
            Gravacao {
                passos: std::mem::take(&mut b.passos),
                numeracao: Numeracao::default(),
                truncado: b.truncado,
                coletas: std::mem::take(&mut b.coletas),
            }
        });
    let saida = saida.borrow().clone();
    Rastro {
        passos: g.passos,
        saida,
        erro: r.err().filter(|e| e.codigo != "E0000"),
        truncado: g.truncado,
        contadores,
        coletas: g.coletas,
    }
}

/// Arquivo, linha e coluna (a partir de 1) de um trecho do projeto.
pub fn localizar(p: &Projeto, trecho: Span) -> (usize, usize, usize) {
    let indice = p
        .modulos
        .iter()
        .enumerate()
        .filter(|(_, m)| m.base <= trecho.inicio)
        .max_by_key(|(_, m)| m.base)
        .map(|(i, _)| i)
        .unwrap_or(0);
    match modulo_de(&p.modulos, trecho.inicio) {
        Some(m) => {
            let pos = m.fonte.posicao(trecho.inicio.saturating_sub(m.base));
            (indice, pos.linha, pos.coluna)
        }
        None => (0, 1, 1),
    }
}

fn texto_de(v: &Visto, montao: &HashMap<u64, &Caixa>, nivel: usize) -> String {
    match v {
        Visto::Simples { texto, .. } => texto.clone(),
        Visto::Ref(id) => {
            let Some(c) = montao.get(id) else {
                return format!("#{id}");
            };
            if nivel > 1 {
                return format!("#{id}");
            }
            let lista = |xs: &[Visto]| {
                let mut partes: Vec<String> = xs
                    .iter()
                    .take(8)
                    .map(|x| texto_de(x, montao, nivel + 1))
                    .collect();
                if xs.len() > 8 {
                    partes.push("…".into());
                }
                partes.join(", ")
            };
            match c {
                Caixa::Vetor(xs) => format!("[{}]", lista(xs)),
                Caixa::Tupla(xs) => format!("({})", lista(xs)),
                Caixa::Conjunto(xs) => format!("{{{}}}", lista(xs)),
                Caixa::Dicionario(xs) => format!(
                    "{{{}}}",
                    xs.iter()
                        .take(6)
                        .map(|(k, v)| format!(
                            "{}: {}",
                            texto_de(k, montao, nivel + 1),
                            texto_de(v, montao, nivel + 1)
                        ))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                Caixa::Objeto { classe, .. } => format!("objeto {classe} #{id}"),
                Caixa::Funcao(n) => format!("função {n}"),
                Caixa::Nativo(n) => n.curto(),
            }
        }
    }
}

fn montao_de(r: &Retrato) -> HashMap<u64, &Caixa> {
    r.montao.iter().map(|(id, c)| (*id, &**c)).collect()
}

/// Um instante da execução, para a explicação: o retrato, o trecho que ia
/// executar e quantos bytes da saída já tinham sido escritos.
pub struct Instante<'a> {
    pub retrato: &'a Retrato,
    pub trecho: Span,
    pub saida: usize,
}

/// Explicação em texto do que a linha do passo `k - 1` fez (para o passo `k`),
/// no estilo "linha 5: a variável `i` passou de 2 para 3".
pub fn explicar(p: &Projeto, rastro: &Rastro, k: usize) -> String {
    explicar_ate(p, rastro, k, usize::MAX)
}

/// O mesmo, com os valores de mais de `limite` letras fora da frase.
pub fn explicar_ate(p: &Projeto, rastro: &Rastro, k: usize, limite: usize) -> String {
    let Some(atual) = rastro.passos.get(k) else {
        return String::new();
    };
    let antes = k.checked_sub(1).map(|a| rastro.passos[a].instante());
    explicar_entre(p, antes.as_ref(), &atual.instante(), &rastro.saida, limite)
}

/// Explicação do que mudou entre dois instantes seguidos (sem o anterior,
/// é o começo do programa). `saida` é a saída inteira da execução; `limite`,
/// o de `fatos_entre`.
pub fn explicar_entre(
    p: &Projeto,
    antes: Option<&Instante>,
    atual: &Instante,
    saida: &str,
    limite: usize,
) -> String {
    let Some(antes) = antes else {
        let (_, linha, _) = localizar(p, atual.trecho);
        return format!("o programa começa na linha {linha}");
    };
    let (_, linha, _) = localizar(p, antes.trecho);
    frase_da_linha(linha, &fatos_entre(antes, atual, saida, limite))
}

/// A frase de um passo a partir do que mudou nele.
pub(crate) fn frase_da_linha(linha: usize, fatos: &[String]) -> String {
    if fatos.is_empty() {
        format!("linha {linha}: executada sem mudar a memória")
    } else {
        format!("linha {linha}: {}", fatos.join("; "))
    }
}

/// `escreveu "..."`, quando o programa escreveu algo.
pub(crate) fn fato_da_saida(escrito: &str) -> Option<String> {
    let escrito = escrito.trim_end_matches('\n');
    if escrito.is_empty() {
        return None;
    }
    let curto: String = escrito.chars().take(60).collect();
    let reticencias = if escrito.chars().count() > 60 {
        "…"
    } else {
        ""
    };
    Some(format!(
        "escreveu \"{}{reticencias}\"",
        curto.replace('\n', "⏎")
    ))
}

/// O que mudou dentro dos objetos e das coleções, quando nenhuma variável
/// mudou: `conta.saldo = 80` só mexe no campo de um objeto.
fn dentro_dos_objetos(
    antes: &Retrato,
    atual: &Retrato,
    ma: &HashMap<u64, &Caixa>,
    md: &HashMap<u64, &Caixa>,
    limite: usize,
) -> Vec<String> {
    let mesmos: HashMap<u64, &Rc<Caixa>> = antes.montao.iter().map(|(i, c)| (*i, c)).collect();
    let mut fatos = Vec::new();
    for (id, c) in &atual.montao {
        let Some(velha) = mesmos.get(id) else {
            continue;
        };
        if Rc::ptr_eq(velha, c) || ***velha == **c {
            continue;
        }
        match (&***velha, &**c) {
            (Caixa::Objeto { campos: a, .. }, Caixa::Objeto { classe, campos: b }) => {
                for ((n, v), (_, w)) in a.iter().zip(b).filter(|(x, y)| x.1 != y.1) {
                    // para onde a ligação aponta: o número do objeto não ajudaria
                    if let Visto::Ref(alvo) = w {
                        if let Some(Caixa::Objeto { classe: outra, .. }) = md.get(alvo) {
                            fatos.push(format!(
                                "`{n}` de {classe} agora aponta para um objeto {outra}"
                            ));
                            continue;
                        }
                    }
                    let (v, w) = (texto_de(v, ma, 0), texto_de(w, md, 0));
                    if w == "nulo" {
                        fatos.push(format!("`{n}` de {classe} agora é nulo"));
                        continue;
                    }
                    fatos.push(if passa_de(&v, limite) || passa_de(&w, limite) || v == w {
                        format!("`{n}` de {classe} mudou")
                    } else {
                        format!("`{n}` de {classe} passou de {v} para {w}")
                    });
                }
            }
            (_, Caixa::Vetor(_)) => fatos.push("um vetor mudou".into()),
            (_, Caixa::Dicionario(_)) => fatos.push("um dicionário mudou".into()),
            (_, Caixa::Conjunto(_)) => fatos.push("um conjunto mudou".into()),
            _ => {}
        }
        if fatos.len() > 3 {
            break;
        }
    }
    if fatos.len() > 3 {
        return vec!["vários valores mudaram dentro dos objetos".into()];
    }
    fatos
}

/// O texto tem mais de `limite` letras?
pub(crate) fn passa_de(texto: &str, limite: usize) -> bool {
    texto.chars().nth(limite).is_some()
}

/// O que mudou entre dois instantes seguidos: chamadas, retornos,
/// variáveis e saída. Um valor com mais de `limite` letras fica de fora da
/// frase: no painel, quem mostra um valor grande é o desenho.
pub(crate) fn fatos_entre(
    antes: &Instante,
    atual: &Instante,
    saida: &str,
    limite: usize,
) -> Vec<String> {
    let ma = montao_de(antes.retrato);
    let md = montao_de(atual.retrato);
    let mut fatos: Vec<String> = Vec::new();
    let qa = &antes.retrato.quadros;
    let qd = &atual.retrato.quadros;
    if qd.len() > qa.len() {
        let novo = &qd[qd.len() - 1];
        let args: Vec<String> = novo
            .variaveis
            .iter()
            .map(|(n, v)| (n, texto_de(v, &md, 0)))
            .map(|(n, t)| match passa_de(&t, limite) {
                true => n.to_string(),
                false => format!("{n} = {t}"),
            })
            .collect();
        if args.is_empty() {
            fatos.push(format!("chamou `{}`", novo.funcao));
        } else {
            fatos.push(format!("chamou `{}` com {}", novo.funcao, args.join(", ")));
        }
    } else if qd.len() < qa.len() {
        let saiu = &qa[qa.len() - 1];
        fatos.push(format!("`{}` terminou e a execução voltou", saiu.funcao));
    }
    // Variáveis do quadro que continua no topo e das globais.
    let comparar = |va: &[(Txt, Visto)], vd: &[(Txt, Visto)], fatos: &mut Vec<String>| {
        for (n, v) in vd {
            let novo = texto_de(v, &md, 0);
            match va.iter().find(|(m, _)| m == n) {
                None if passa_de(&novo, limite) => fatos.push(format!("criou a variável `{n}`")),
                None => fatos.push(format!("criou a variável `{n}` com {novo}")),
                Some((_, w)) => {
                    let velho = texto_de(w, &ma, 0);
                    if velho == novo {
                        continue;
                    }
                    if passa_de(&velho, limite) || passa_de(&novo, limite) {
                        fatos.push(format!("a variável `{n}` mudou"));
                    } else {
                        fatos.push(format!("a variável `{n}` passou de {velho} para {novo}"));
                    }
                }
            }
        }
    };
    if qd.len() <= qa.len() && !qd.is_empty() {
        let i = qd.len() - 1;
        comparar(&qa[i].variaveis, &qd[i].variaveis, &mut fatos);
    }
    comparar(&antes.retrato.globais, &atual.retrato.globais, &mut fatos);
    if fatos.is_empty() {
        fatos = dentro_dos_objetos(antes.retrato, atual.retrato, &ma, &md, limite);
    }
    fatos.extend(fato_da_saida(
        saida.get(antes.saida..atual.saida).unwrap_or(""),
    ));
    fatos
}

pub(crate) fn visto_json(v: &Visto) -> Json {
    match v {
        Visto::Simples { texto, tipo } => Json::objeto().com("tipo", *tipo).com("texto", texto),
        Visto::Ref(id) => Json::objeto().com("ref", *id),
    }
}

fn variaveis_json(vs: &[(Txt, Visto)]) -> Json {
    Json::Lista(
        vs.iter()
            .map(|(n, v)| Json::objeto().com("nome", &**n).com("valor", visto_json(v)))
            .collect(),
    )
}

fn nome_do_modulo(p: &Projeto, m: usize) -> String {
    p.modulos
        .get(m)
        .map(|m| m.fonte.nome.clone())
        .unwrap_or_default()
}

/// `estruturas`, quando o módulo é da biblioteca escrita em Gandr: o código
/// dela não está no projeto do aluno.
fn biblioteca_do_modulo(p: &Projeto, m: usize) -> Option<String> {
    let m = p.modulos.get(m).filter(|m| crate::eh_modulo_embutido(m))?;
    let nome = m.chave.trim_end_matches(".gandr");
    Some(
        nome.rsplit(|c: char| !c.is_alphanumeric() && c != '_')
            .next()
            .unwrap_or(nome)
            .to_string(),
    )
}

/// Uma caixa do montão em JSON.
fn caixa_json(c: &Caixa) -> Json {
    let lista = |xs: &[Visto]| Json::Lista(xs.iter().map(visto_json).collect());
    match c {
        Caixa::Vetor(xs) => Json::objeto().com("tipo", "vetor").com("itens", lista(xs)),
        Caixa::Tupla(xs) => Json::objeto().com("tipo", "tupla").com("itens", lista(xs)),
        Caixa::Conjunto(xs) => Json::objeto()
            .com("tipo", "conjunto")
            .com("itens", lista(xs)),
        Caixa::Dicionario(xs) => Json::objeto().com("tipo", "dicionario").com(
            "entradas",
            Json::Lista(
                xs.iter()
                    .map(|(k, v)| Json::Lista(vec![visto_json(k), visto_json(v)]))
                    .collect(),
            ),
        ),
        Caixa::Objeto { classe, campos } => {
            let mut cs = Json::objeto();
            for (n, v) in campos {
                cs.inserir(n, visto_json(v));
            }
            Json::objeto()
                .com("tipo", &**classe)
                .com("classe", &**classe)
                .com("campos", cs)
        }
        Caixa::Funcao(n) => Json::objeto().com("tipo", "funcao").com("nome", &**n),
        Caixa::Nativo(n) => Json::objeto().com("tipo", n.tipo).com("curto", n.curto()),
    }
}

/// Vetores deste tamanho para cima vão pela diferença de um passo ao outro.
const VETOR_GRANDE: usize = 64;
/// O mesmo, para a cena: numa tabela de 30 por 30 cada linha é um vetor
/// pequeno, e mandar todas de novo a cada passo custava mais do que rodar o
/// programa.
const VETOR_DA_CENA: usize = 4;

/// Um vetor grande que pouco mudou desde o passo anterior:
/// `{"tipo": "vetor", "tamanho": n, "muda": [[posição, valor]...]}`. Sem isso,
/// um vetor de 50 mil posições iria inteiro em cada passo.
fn diferenca_json(antes: &Rc<Caixa>, agora: &Rc<Caixa>, minimo: usize) -> Option<Json> {
    let (Caixa::Vetor(a), Caixa::Vetor(b)) = (&**antes, &**agora) else {
        return None;
    };
    if b.len() < minimo || a.len() < minimo {
        return None;
    }
    let mut muda = Vec::new();
    if !Rc::ptr_eq(antes, agora) {
        for (i, x) in b.iter().enumerate() {
            if a.get(i) != Some(x) {
                if muda.len() > b.len() / 4 {
                    return None;
                }
                muda.push(Json::Lista(vec![Json::from(i), visto_json(x)]));
            }
        }
    }
    Some(
        Json::objeto()
            .com("tipo", "vetor")
            .com("tamanho", b.len())
            .com("muda", Json::Lista(muda)),
    )
}

/// A pilha de chamadas, sem os `pular` primeiros quadros.
fn quadros_json(p: &Projeto, r: &Retrato, pular: usize) -> Json {
    Json::Lista(
        r.quadros
            .iter()
            .enumerate()
            .skip(pular)
            .map(|(i, q)| {
                let (m, linha, _) = localizar(p, q.trecho);
                let nome = if i == 0 {
                    "programa principal".to_string()
                } else {
                    q.funcao.to_string()
                };
                let mut j = Json::objeto()
                    .com("funcao", nome)
                    .com("linha", linha)
                    .com("arquivo", nome_do_modulo(p, m))
                    .com("variaveis", variaveis_json(&q.variaveis));
                if let Some(b) = biblioteca_do_modulo(p, m) {
                    j.inserir("biblioteca", b);
                }
                j
            })
            .collect(),
    )
}

/// O retrato em JSON (o formato que o painel de memória lê). Com o retrato do
/// passo de antes, os vetores grandes vão pela diferença.
fn retrato_json(
    p: &Projeto,
    r: &Retrato,
    antes: Option<&Retrato>,
    pular: usize,
    minimo: usize,
) -> (Json, Json, Json) {
    let quadros = quadros_json(p, r, pular);
    let globais = variaveis_json(&r.globais);
    let mut montao = Json::objeto();
    for (id, c) in &r.montao {
        let velha = antes.and_then(|a| {
            let i = a.montao.binary_search_by_key(id, |(x, _)| *x).ok()?;
            Some(&a.montao[i].1)
        });
        let caixa = velha
            .and_then(|v| diferenca_json(v, c, minimo))
            .unwrap_or_else(|| caixa_json(c));
        montao.inserir(&id.to_string(), caixa);
    }
    (quadros, globais, montao)
}

/// Um passo no formato do painel de memória: onde está, a explicação, a
/// saída até ali e a memória.
/// `antes` é o retrato do passo anterior da mesma resposta (veja [`retrato_json`]).
pub fn passo_json(
    p: &Projeto,
    trecho: Span,
    saida: &str,
    explicacao: String,
    r: &Retrato,
    antes: Option<&Retrato>,
) -> Json {
    let memoria = retrato_json(p, r, antes, 0, VETOR_GRANDE);
    com_memoria(p, trecho, saida, explicacao, memoria)
}

/// Como [`passo_json`], para a cena: sem os `pular` primeiros quadros da
/// pilha, e com a diferença também nos vetores pequenos. Numa recursão de
/// milhares de chamadas, quase todos os quadros são os do passo de antes, e
/// quem lê já os tem.
pub fn passo_json_sem(
    p: &Projeto,
    trecho: Span,
    saida: &str,
    explicacao: String,
    r: &Retrato,
    antes: Option<&Retrato>,
    pular: usize,
) -> Json {
    let memoria = retrato_json(p, r, antes, pular, VETOR_DA_CENA);
    com_memoria(p, trecho, saida, explicacao, memoria)
}

fn com_memoria(
    p: &Projeto,
    trecho: Span,
    saida: &str,
    explicacao: String,
    (quadros, globais, montao): (Json, Json, Json),
) -> Json {
    let (m, linha, coluna) = localizar(p, trecho);
    let mut j = Json::objeto()
        .com("linha", linha)
        .com("coluna", coluna)
        .com("arquivo", nome_do_modulo(p, m))
        .com("explicacao", explicacao)
        .com("saida", saida)
        .com("quadros", quadros)
        .com("globais", globais)
        .com("montao", montao);
    if let Some(b) = biblioteca_do_modulo(p, m) {
        j.inserir("biblioteca", b);
    }
    j
}

/// O rastro inteiro em JSON:
/// `{"arquivo", "saida", "erro", "truncado", "contadores", "passos": [...]}`.
pub fn rastro_json(p: &Projeto, rastro: &Rastro) -> Json {
    let arquivo = p
        .modulos
        .last()
        .map(|m| m.fonte.nome.clone())
        .unwrap_or_default();
    let passos: Vec<Json> = rastro
        .passos
        .iter()
        .enumerate()
        .map(|(k, passo)| {
            let mut j = passo_json(
                p,
                passo.trecho,
                rastro.saida.get(..passo.saida).unwrap_or(""),
                explicar(p, rastro, k),
                &passo.retrato,
                None,
            );
            // Estruturas marcadas com `@visualizar`, já desenhadas.
            if let Some(ds) = crate::desenhos::desenhos_json(&passo.retrato) {
                j.inserir("desenhos", ds);
            }
            j
        })
        .collect();
    let erro = rastro.erro.as_ref().map(|e| {
        let (_, linha, coluna) = e.span.map(|s| localizar(p, s)).unwrap_or((0, 0, 0));
        Json::objeto()
            .com("codigo", e.codigo)
            .com("mensagem", e.mensagem.clone())
            .com("linha", linha)
            .com("coluna", coluna)
    });
    let c = &rastro.contadores;
    Json::objeto()
        .com("arquivo", arquivo)
        .com("saida", rastro.saida.clone())
        .com("erro", erro)
        .com("truncado", rastro.truncado)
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
        .com("passos", Json::Lista(passos))
        .com(
            "coletas",
            Json::Lista(
                rastro
                    .coletas
                    .iter()
                    .map(|c| {
                        Json::objeto()
                            .com("passo", c.passo)
                            .com("liberados", c.liberados)
                            .com(
                                "valores",
                                Json::Lista(
                                    c.valores.iter().map(|v| Json::from(v.clone())).collect(),
                                ),
                            )
                    })
                    .collect(),
            ),
        )
}

/// Uma linha que conta ao aluno o que o coletor de ciclos liberou.
pub fn explicar_coleta(c: &ColetaGravada) -> String {
    let lista = if c.valores.is_empty() {
        String::new()
    } else {
        format!(": {}", c.valores.join(", "))
    };
    let plural = if c.liberados == 1 { "valor" } else { "valores" };
    format!(
        "(o coletor de ciclos liberou {} {plural} que só seguravam uns aos outros{lista})",
        c.liberados
    )
}
