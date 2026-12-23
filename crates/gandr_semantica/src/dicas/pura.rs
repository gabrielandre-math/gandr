//! `@pura`: a função só calcula o resultado a partir dos parâmetros. Não muda
//! variáveis de fora dela, não altera o conteúdo dos valores recebidos, não
//! escreve, não lê e não depende do relógio nem de sorteio (E2065).
//!
//! As funções do topo sem `@pura` também são analisadas, para que chamar uma
//! função auxiliar sem efeitos continue valendo dentro de uma função pura.

use super::*;
use crate::nativas::NATIVAS;

/// Métodos da biblioteca que mudam o vetor, dicionário ou conjunto.
const MUTADORES: &[&str] = &[
    "adicionar",
    "inserir",
    "remover",
    "removerUltimo",
    "removerPrimeiro",
    "ordenar",
    "limpar",
    "trocar",
];

/// Um efeito encontrado no corpo de uma função.
#[derive(Clone)]
struct Efeito {
    span: Span,
    titulo: String,
    rotulo: &'static str,
    /// Função do topo chamada aqui (o efeito depende de ela ter efeitos).
    chama: Option<u32>,
}

/// Funções com efeitos (diretos ou por chamar outra com efeitos).
fn com_efeitos(por_global: &HashMap<u32, (String, Vec<Efeito>, bool)>) -> HashSet<u32> {
    let mut com_efeito: HashSet<u32> = HashSet::new();
    loop {
        let mut mudou = false;
        for (g, (_, efs, _)) in por_global {
            if com_efeito.contains(g) {
                continue;
            }
            let tem = efs.iter().any(|e| match e.chama {
                None => true,
                Some(h) => com_efeito.contains(&h),
            });
            if tem {
                com_efeito.insert(*g);
                mudou = true;
            }
        }
        if !mudou {
            break;
        }
    }
    com_efeito
}

/// As funções do topo que só devolvem um valor: sem efeito nenhum, nem
/// `falhar`. Chamar uma delas e largar o resultado não faz nada.
pub(super) fn so_devolvem(programa: &Programa, a: &Analise) -> HashSet<u32> {
    let mut por_global = HashMap::new();
    let mut devolve = HashSet::new();
    for i in &programa.instrucoes {
        let i = match &i.tipo {
            InstrK::Exportar(x) => &**x,
            _ => i,
        };
        let InstrK::Funcao(f) = &i.tipo else { continue };
        let Some(g) = f.nome.as_ref().and_then(|d| a.globais_decl.get(&d.id)) else {
            continue;
        };
        por_global.insert(*g, (String::new(), analisar(f, a), false));
        let CorpoFuncao::Bloco(b) = &f.corpo else {
            devolve.insert(*g);
            continue;
        };
        let (mut com_valor, mut falha) = (false, false);
        cada_instr(&b.instrucoes, &mut |i| match &i.tipo {
            InstrK::Retorna(Some(_)) => com_valor = true,
            InstrK::Falhar(_) | InstrK::Tente { .. } => falha = true,
            _ => {}
        });
        if com_valor && !falha {
            devolve.insert(*g);
        }
    }
    let efeito = com_efeitos(&por_global);
    devolve.retain(|g| !efeito.contains(g));
    devolve
}

/// Os erros E2065 das funções marcadas com `@pura`.
pub(crate) fn efeitos(programa: &Programa, a: &Analise) -> Vec<Diagnostico> {
    // funções do topo, pelo índice global
    let mut topo: Vec<(u32, Rc<Funcao>)> = Vec::new();
    for i in &programa.instrucoes {
        let i = match &i.tipo {
            InstrK::Exportar(x) => &**x,
            _ => i,
        };
        if let InstrK::Funcao(f) = &i.tipo {
            if let Some(g) = f.nome.as_ref().and_then(|d| a.globais_decl.get(&d.id)) {
                topo.push((*g, f.clone()));
            }
        }
    }
    let mut por_global: HashMap<u32, (String, Vec<Efeito>, bool)> = HashMap::new();
    for (g, f) in &topo {
        let nome = f.nome.as_ref().map(|d| d.nome.clone()).unwrap_or_default();
        por_global.insert(*g, (nome, analisar(f, a), eh_pura(f)));
    }
    let com_efeito = com_efeitos(&por_global);
    let mut saida = Vec::new();
    let mut puras: Vec<(Rc<Funcao>, bool)> = Vec::new();
    juntar_puras(&programa.instrucoes, &mut puras);
    for (f, metodo) in puras {
        let nome = f.nome.as_ref().map(|d| d.nome.clone()).unwrap_or_default();
        let quem = if metodo { "o método" } else { "a função" };
        for e in analisar(&f, a) {
            let mut d = match e.chama {
                None => Diagnostico::erro(
                    "E2065",
                    format!("{quem} `{nome}` é @pura, mas {}", e.titulo),
                )
                .em(e.span, e.rotulo),
                Some(h) => {
                    if !com_efeito.contains(&h) {
                        continue;
                    }
                    let Some((outra, efs, pura)) = por_global.get(&h) else {
                        continue;
                    };
                    // a outra, se for @pura, já recebe o próprio erro
                    if *pura {
                        continue;
                    }
                    let mut d = Diagnostico::erro(
                        "E2065",
                        format!("{quem} `{nome}` é @pura, mas chama `{outra}`, que tem efeitos"),
                    )
                    .em(e.span, e.rotulo);
                    if let Some(primeiro) = efs.iter().find(|x| match x.chama {
                        None => true,
                        Some(k) => com_efeito.contains(&k),
                    }) {
                        d = d.tambem(primeiro.span, "o efeito está aqui");
                    }
                    d
                }
            };
            d = d
                .explicando(
                    "uma função @pura só calcula o resultado a partir dos parâmetros: não muda variáveis de fora dela, não altera os valores recebidos, não escreve, não lê e não depende do relógio nem de sorteio",
                )
                .sugerindo(
                    "devolva o valor calculado e deixe a mudança para quem chama, ou tire o @pura",
                );
            saida.push(d);
        }
    }
    saida
}

fn eh_pura(f: &Funcao) -> bool {
    f.decoradores.iter().any(|d| d.nome == "pura")
}

/// Funções com nome marcadas com `@pura`, em qualquer lugar (inclusive métodos).
fn juntar_puras(b: &[Instr], saida: &mut Vec<(Rc<Funcao>, bool)>) {
    for i in b {
        match &i.tipo {
            InstrK::Funcao(f) => {
                if f.nome.is_some() && eh_pura(f) {
                    saida.push((f.clone(), false));
                }
                if let CorpoFuncao::Bloco(c) = &f.corpo {
                    juntar_puras(&c.instrucoes, saida);
                }
            }
            InstrK::Classe(c) => {
                for m in &c.membros {
                    if let MembroK::Metodo { funcao, .. } = &m.k {
                        if funcao.nome.is_some() && eh_pura(funcao) {
                            saida.push((funcao.clone(), true));
                        }
                    }
                }
            }
            _ => {
                for sub in partes(i).1 {
                    juntar_puras(sub, saida);
                }
            }
        }
    }
}

/// Os efeitos do corpo de `f` (entrando nas funções internas e anônimas).
fn analisar(f: &Funcao, a: &Analise) -> Vec<Efeito> {
    // Os identificadores são dados em ordem pelo analisador: tudo o que foi
    // declarado dentro da função fica entre o primeiro identificador dela e
    // o da própria função (o último).
    let mut menor = f.id;
    if let Some(d) = &f.nome {
        menor = menor.min(d.id);
    }
    let params: HashSet<Id> = f.params.iter().map(|p| p.decl.id).collect();
    for p in &params {
        menor = menor.min(*p);
    }
    let mut ids = Vec::new();
    match &f.corpo {
        CorpoFuncao::Bloco(b) => {
            cada_instr(&b.instrucoes, &mut |i| {
                if let InstrK::Var { alvo, .. } = &i.tipo {
                    ids.extend(alvo.nomes().iter().map(|d| d.id));
                }
            });
            for i in &b.instrucoes {
                cada_expr_instr(i, true, &mut |e| ids.push(e.id));
            }
        }
        CorpoFuncao::Expr(e) => cada_expr(e, true, &mut |x| ids.push(x.id)),
    }
    for id in ids {
        menor = menor.min(id);
    }
    let mut p = Pura {
        a,
        menor,
        maior: f.id,
        params,
        saida: Vec::new(),
    };
    p.corpo(f);
    p.saida
}

struct Pura<'a> {
    a: &'a Analise,
    menor: Id,
    maior: Id,
    params: HashSet<Id>,
    saida: Vec<Efeito>,
}

/// A que o alvo de uma mudança se refere.
enum Dono {
    /// Variável da própria função (pode mudar à vontade).
    Propria,
    /// Parâmetro: trocar o valor dele é local, mudar o conteúdo não.
    Parametro,
    /// Variável de fora da função (global ou de uma função de fora).
    Fora,
}

impl Pura<'_> {
    fn corpo(&mut self, f: &Funcao) {
        for p in &f.params {
            if let Some(e) = &p.padrao {
                self.expr(e);
            }
        }
        match &f.corpo {
            CorpoFuncao::Bloco(b) => self.instrs(&b.instrucoes),
            CorpoFuncao::Expr(e) => self.expr(e),
        }
    }

    fn instrs(&mut self, b: &[Instr]) {
        for i in b {
            self.instr(i);
        }
    }

    fn instr(&mut self, i: &Instr) {
        match &i.tipo {
            InstrK::Funcao(f) => {
                self.corpo(f);
                return;
            }
            InstrK::Classe(_) => return,
            InstrK::Atribuicao { alvo, .. } | InstrK::Incremento { alvo, .. } => {
                self.mudanca(alvo);
            }
            _ => {}
        }
        let (es, bs) = partes(i);
        for e in es {
            self.expr(e);
        }
        for b in bs {
            self.instrs(b);
        }
    }

    fn dono(&self, raiz: &Expr) -> Option<Dono> {
        match self.a.refs.get(&raiz.id)? {
            Ref::Local(id) if self.params.contains(id) => Some(Dono::Parametro),
            Ref::Local(id) if *id >= self.menor && *id < self.maior => Some(Dono::Propria),
            Ref::Local(_) | Ref::Global(_) => Some(Dono::Fora),
            Ref::Nativa(_) => None,
        }
    }

    fn mudanca(&mut self, alvo: &Expr) {
        let raiz = raiz(alvo);
        let ExprK::Nome(nome) = &raiz.tipo else {
            return;
        };
        let direto = std::ptr::eq(raiz, alvo);
        let (titulo, rotulo) = match self.dono(raiz) {
            Some(Dono::Fora) => (
                format!("muda `{nome}`, que é de fora dela"),
                "muda uma variável de fora da função",
            ),
            Some(Dono::Parametro) if !direto && nome == "isto" => (
                "muda o próprio objeto".to_string(),
                "altera um campo do objeto",
            ),
            Some(Dono::Parametro) if !direto => (
                format!("altera o conteúdo do parâmetro `{nome}`"),
                "muda o valor que quem chamou passou",
            ),
            _ => return,
        };
        self.saida.push(Efeito {
            span: alvo.span,
            titulo,
            rotulo,
            chama: None,
        });
    }

    fn expr(&mut self, e: &Expr) {
        let mut achados: Vec<Efeito> = Vec::new();
        let mut lambdas: Vec<Rc<Funcao>> = Vec::new();
        cada_expr(e, false, &mut |x| match &x.tipo {
            ExprK::Chamada { .. } => self.chamada(x, &mut achados),
            ExprK::Lambda(f) => lambdas.push(f.clone()),
            _ => {}
        });
        self.saida.extend(achados);
        for f in lambdas {
            self.corpo(&f);
        }
    }

    fn chamada(&self, c: &Expr, saida: &mut Vec<Efeito>) {
        let ExprK::Chamada { funcao, .. } = &c.tipo else {
            return;
        };
        match self.a.refs.get(&funcao.id) {
            Some(Ref::Nativa(i)) => {
                let Some(n) = NATIVAS.get(*i as usize) else {
                    return;
                };
                if let Some(rotulo) = efeito_nativo(n.nome) {
                    saida.push(Efeito {
                        span: funcao.span,
                        titulo: format!("chama `{}`", n.nome),
                        rotulo,
                        chama: None,
                    });
                }
            }
            Some(Ref::Global(g)) => {
                if let ExprK::Nome(nome) = &funcao.tipo {
                    saida.push(Efeito {
                        span: funcao.span,
                        titulo: format!("chama `{nome}`"),
                        rotulo: "chama uma função com efeitos",
                        chama: Some(*g),
                    });
                }
            }
            Some(Ref::Local(_)) => {}
            None => {
                let ExprK::Membro { objeto, nome, .. } = &funcao.tipo else {
                    return;
                };
                if !MUTADORES.contains(&nome.as_str()) {
                    return;
                }
                let r = raiz(objeto);
                let ExprK::Nome(base) = &r.tipo else {
                    return;
                };
                if matches!(self.dono(r), Some(Dono::Fora | Dono::Parametro)) {
                    saida.push(Efeito {
                        span: funcao.span,
                        titulo: format!("chama `{base}.{nome}`, que muda um valor de fora dela"),
                        rotulo: "muda um valor que não foi criado na função",
                        chama: None,
                    });
                }
            }
        }
    }
}

/// O que torna uma função da biblioteca impura (ou `None` se não tem efeitos).
fn efeito_nativo(nome: &str) -> Option<&'static str> {
    let prefixo = |p: &str| nome == p || nome.starts_with(&format!("{p}."));
    if nome == "escreva" || nome == "arquivos.escrever" || nome == "arquivos.acrescentar" {
        Some("escreve")
    } else if prefixo("leia") {
        Some("lê da entrada")
    } else if prefixo("aleatorio") {
        Some("depende de sorteio")
    } else if prefixo("tempo") {
        Some("depende do relógio")
    } else if prefixo("arquivos") || prefixo("sistema") {
        Some("mexe com arquivos ou com o sistema")
    } else if nome == "memoria" || nome == "pausar" {
        Some("mostra a memória ou para a execução")
    } else {
        None
    }
}

/// A expressão de base de um alvo: `v[i].x` dá `v`.
fn raiz(e: &Expr) -> &Expr {
    match &e.tipo {
        ExprK::Indice(x, _) | ExprK::Membro { objeto: x, .. } | ExprK::CampoTupla(x, _) => raiz(x),
        _ => e,
    }
}
