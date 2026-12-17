//! Fluxograma: grafo de controle tirado da árvore sintática e a saída em
//! Mermaid (`flowchart TD`).

use crate::texto::{encurtar, expr, instrucao, tipo};
use gandr_sintaxe::ast::*;
use std::fmt::Write;

/// Tamanho máximo de um rótulo antes de ser encurtado.
const MAX_ROTULO: usize = 60;
/// Quantas instruções simples seguidas cabem numa só caixa.
const MAX_LINHAS: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forma {
    /// Início e fim (cantos arredondados).
    Terminal,
    /// Ação comum (retângulo).
    Processo,
    /// Pergunta com saídas `sim` e `não` (losango).
    Decisao,
    /// `leia` e `escreva` (paralelogramo).
    EntradaSaida,
    /// Chamada de função ou método (retângulo com barras laterais).
    Chamada,
    /// `falhar` (bandeira).
    Falha,
}

#[derive(Debug, Clone)]
pub struct No {
    pub forma: Forma,
    /// Uma linha por instrução.
    pub linhas: Vec<String>,
    /// Onde começa cada instrução do nó no código (a marca que a máquina
    /// avisa ao observador): o passo que começa num desses pontos está neste nó.
    pub posicoes: Vec<u32>,
    /// De onde sai a contagem de execuções do nó (fluxograma vivo).
    pub conta: Conta,
    /// Nas decisões com desvio, o rótulo de cada ramo na ordem da cobertura
    /// (`sim`, `não` ou os casos do `escolha`).
    pub ramos: Vec<String>,
}

/// De onde sai quantas vezes um nó rodou, com as contagens da cobertura.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Conta {
    /// Nó sem instrução própria (início, fim, `tente`).
    #[default]
    Nenhuma,
    /// Quantas vezes a instrução que começa nesta posição rodou.
    Marca(u32),
    /// Quantas vezes o desvio desta posição foi avaliado.
    Desvio(u32),
    /// Quantas vezes o ramo `n` do desvio desta posição foi tomado.
    Ramo(u32, usize),
}

#[derive(Debug, Clone)]
pub struct Aresta {
    pub de: usize,
    pub para: usize,
    pub rotulo: Option<String>,
    /// A aresta é o ramo `n` do desvio da posição dada.
    pub ramo: Option<(u32, usize)>,
}

#[derive(Debug, Default)]
pub struct Grafo {
    pub nos: Vec<No>,
    pub arestas: Vec<Aresta>,
}

/// Saída ainda sem destino: nó de origem e o rótulo da aresta.
type Pendente = (usize, Option<String>);

struct Laco {
    rotulo: Option<String>,
    sustar: Vec<Pendente>,
    continuar: Vec<Pendente>,
}

struct Construtor {
    g: Grafo,
    lacos: Vec<Laco>,
    /// Saídas por `falhar` dentro de cada `tente` aberto.
    tratadores: Vec<Vec<Pendente>>,
    retornos: Vec<Pendente>,
    erros: Vec<Pendente>,
    /// Posições e contagem do próximo nó criado (ver [`Construtor::marcar`]).
    posicoes: Vec<u32>,
    conta: Conta,
    ramos: Vec<String>,
}

/// Onde fica a marca de uma instrução (a das declarações exportadas e dos
/// blocos fica na instrução de dentro), como a cobertura conta.
pub fn inicio_marcado(i: &Instr) -> u32 {
    match &i.tipo {
        InstrK::Exportar(dentro) => inicio_marcado(dentro),
        InstrK::Bloco(b) => b
            .instrucoes
            .first()
            .map(inicio_marcado)
            .unwrap_or(i.span.inicio),
        _ => i.span.inicio,
    }
}

fn sim() -> Option<String> {
    Some("sim".into())
}
fn nao() -> Option<String> {
    Some("não".into())
}

/// Nome da função chamada, quando a expressão é uma chamada.
fn chamada(e: &Expr) -> Option<String> {
    match &e.tipo {
        ExprK::Chamada { funcao, .. } => Some(match &funcao.tipo {
            ExprK::Nome(n) => n.clone(),
            ExprK::Membro { objeto, nome, .. } => match &objeto.tipo {
                ExprK::Nome(o) => format!("{o}.{nome}"),
                _ => nome.clone(),
            },
            ExprK::Super { nome, .. } => format!("super.{nome}"),
            _ => String::new(),
        }),
        ExprK::Seguro { corpo, .. } => chamada(corpo),
        _ => None,
    }
}

fn eh_entrada_saida(nome: &str) -> bool {
    nome == "escreva" || nome == "leia" || nome.starts_with("leia.")
}

/// A expressão lê do teclado em algum lugar (`var n = leia.inteiro()`).
fn le_entrada(e: &Expr) -> bool {
    if chamada(e).is_some_and(|n| eh_entrada_saida(&n)) {
        return true;
    }
    match &e.tipo {
        ExprK::Chamada { funcao, args } => {
            le_entrada(funcao) || args.iter().any(|a| le_entrada(&a.valor))
        }
        ExprK::Binaria(_, a, b) | ExprK::Logica(_, a, b) | ExprK::Coalescencia(a, b) => {
            le_entrada(a) || le_entrada(b)
        }
        ExprK::Unaria(_, a) | ExprK::Desembrulhar(a) => le_entrada(a),
        ExprK::Membro { objeto, .. } => le_entrada(objeto),
        _ => false,
    }
}

/// Forma de uma instrução simples.
fn forma_simples(i: &Instr) -> Forma {
    match &i.tipo {
        InstrK::Expr(e) => match chamada(e) {
            Some(n) if eh_entrada_saida(&n) => Forma::EntradaSaida,
            Some(_) => Forma::Chamada,
            None => Forma::Processo,
        },
        InstrK::Var { valor: Some(v), .. } | InstrK::Atribuicao { valor: v, .. }
            if le_entrada(v) =>
        {
            Forma::EntradaSaida
        }
        _ => Forma::Processo,
    }
}

fn padrao_texto(p: &PadraoCaso) -> String {
    match p {
        PadraoCaso::Valor(e) => expr(e),
        PadraoCaso::Variante {
            qualificador,
            nome,
            ligacoes,
            ..
        } => {
            let mut s = match qualificador {
                Some(q) => format!("{q}.{nome}"),
                None => nome.clone(),
            };
            if !ligacoes.is_empty() {
                let v: Vec<&str> = ligacoes.iter().map(|d| d.nome.as_str()).collect();
                s.push_str(&format!("({})", v.join(", ")));
            }
            s
        }
        PadraoCaso::Intervalo {
            inicio,
            fim,
            inclusivo,
        } => format!(
            "{}{}{}",
            expr(inicio),
            if *inclusivo { "..=" } else { ".." },
            expr(fim)
        ),
        PadraoCaso::Completo(p) => padrao_completo(p),
    }
}

/// Texto de um padrão completo, para o rótulo do caso.
fn padrao_completo(p: &Padrao) -> String {
    let lista = |v: &[Padrao]| v.iter().map(padrao_completo).collect::<Vec<_>>().join(", ");
    match p {
        Padrao::Curinga(_) => "_".into(),
        Padrao::Valor(e) => expr(e),
        Padrao::Nome(d) => d.nome.clone(),
        Padrao::Tipo { tipo, decl, .. } => {
            let t = match tipo {
                TipoAst::Nome { nome, .. } => nome.clone(),
                _ => "?".into(),
            };
            match decl {
                Some(d) => format!("{t} {}", d.nome),
                None => format!("{t} _"),
            }
        }
        Padrao::Construtor {
            qualificador,
            nome,
            campos,
            ..
        } => {
            let v: Vec<String> = campos
                .iter()
                .map(|c| match &c.nome {
                    Some((n, _)) => format!("{n}: {}", padrao_completo(&c.padrao)),
                    None => padrao_completo(&c.padrao),
                })
                .collect();
            match qualificador {
                Some(q) => format!("{q}.{nome}({})", v.join(", ")),
                None => format!("{nome}({})", v.join(", ")),
            }
        }
        Padrao::Tupla(v, _) => format!("({})", lista(v)),
        Padrao::Vetor { itens, resto, .. } => {
            let mut v: Vec<String> = itens.iter().map(padrao_completo).collect();
            if let Some(r) = resto {
                let n = r.decl.as_ref().map(|d| d.nome.as_str()).unwrap_or("_");
                v.insert(r.posicao.min(v.len()), format!("...{n}"));
            }
            format!("[{}]", v.join(", "))
        }
        Padrao::Intervalo {
            inicio,
            fim,
            inclusivo,
            ..
        } => format!(
            "{}{}{}",
            expr(inicio),
            if *inclusivo { "..=" } else { ".." },
            expr(fim)
        ),
        Padrao::Alternativas(v, _) => v
            .iter()
            .map(padrao_completo)
            .collect::<Vec<_>>()
            .join(" | "),
    }
}

impl Construtor {
    fn novo() -> Construtor {
        Construtor {
            g: Grafo::default(),
            lacos: Vec::new(),
            tratadores: Vec::new(),
            retornos: Vec::new(),
            erros: Vec::new(),
            posicoes: Vec::new(),
            conta: Conta::Nenhuma,
            ramos: Vec::new(),
        }
    }

    /// O próximo nó criado fica com estas posições e esta contagem.
    fn marcar(&mut self, posicoes: Vec<u32>, conta: Conta) {
        self.posicoes = posicoes;
        self.conta = conta;
    }

    /// O próximo nó criado é a decisão do desvio em `pos`, com estes ramos.
    fn desvio(&mut self, pos: u32, ramos: &[&str]) {
        self.marcar(vec![pos], Conta::Desvio(pos));
        self.ramos = ramos.iter().map(|r| r.to_string()).collect();
    }

    fn no(&mut self, forma: Forma, linhas: Vec<String>, entrada: Vec<Pendente>) -> usize {
        let id = self.g.nos.len();
        let linhas = linhas
            .into_iter()
            .map(|l| {
                if l.trim().is_empty() {
                    "...".to_string()
                } else {
                    encurtar(&l, MAX_ROTULO)
                }
            })
            .collect();
        let posicoes = std::mem::take(&mut self.posicoes);
        let conta = std::mem::take(&mut self.conta);
        let ramos = std::mem::take(&mut self.ramos);
        self.g.nos.push(No {
            forma,
            linhas,
            posicoes,
            conta,
            ramos,
        });
        self.ligar(entrada, id);
        id
    }

    fn ligar(&mut self, entrada: Vec<Pendente>, para: usize) {
        for (de, rotulo) in entrada {
            self.g.arestas.push(Aresta {
                de,
                para,
                rotulo,
                ramo: None,
            });
        }
    }

    /// Uma lista de instruções em sequência; as instruções simples seguidas de
    /// mesma forma dividem uma caixa.
    fn bloco(&mut self, instrs: &[Instr], mut entrada: Vec<Pendente>) -> Vec<Pendente> {
        let mut acumulado: Vec<String> = Vec::new();
        let mut posicoes: Vec<u32> = Vec::new();
        let mut forma_acumulada = Forma::Processo;
        for i in instrs {
            if entrada.is_empty() && acumulado.is_empty() {
                // código depois de retorna, sustar ou falhar
                break;
            }
            if let Some(forma) = self.simples(i) {
                let linha = instrucao(i);
                let agrupavel = matches!(forma, Forma::Processo | Forma::EntradaSaida);
                if !acumulado.is_empty()
                    && (!agrupavel || forma != forma_acumulada || acumulado.len() >= MAX_LINHAS)
                {
                    self.marcar_grupo(std::mem::take(&mut posicoes));
                    let n = self.no(forma_acumulada, std::mem::take(&mut acumulado), entrada);
                    entrada = vec![(n, None)];
                }
                if agrupavel {
                    forma_acumulada = forma;
                    acumulado.push(linha);
                    posicoes.push(inicio_marcado(i));
                } else {
                    self.marcar_grupo(vec![inicio_marcado(i)]);
                    let n = self.no(forma, vec![linha], entrada);
                    entrada = vec![(n, None)];
                }
                continue;
            }
            if !acumulado.is_empty() {
                self.marcar_grupo(std::mem::take(&mut posicoes));
                let n = self.no(forma_acumulada, std::mem::take(&mut acumulado), entrada);
                entrada = vec![(n, None)];
            }
            entrada = self.instrucao(i, entrada);
        }
        if !acumulado.is_empty() {
            self.marcar_grupo(posicoes);
            let n = self.no(forma_acumulada, acumulado, entrada);
            entrada = vec![(n, None)];
        }
        entrada
    }

    /// Um nó de instruções simples: conta pela primeira delas.
    fn marcar_grupo(&mut self, posicoes: Vec<u32>) {
        let conta = posicoes
            .first()
            .map_or(Conta::Nenhuma, |&p| Conta::Marca(p));
        self.marcar(posicoes, conta);
    }

    /// Forma da instrução, se ela vira uma caixa simples.
    fn simples(&self, i: &Instr) -> Option<Forma> {
        match &i.tipo {
            InstrK::Var { .. }
            | InstrK::Expr(_)
            | InstrK::Produzir(_)
            | InstrK::Atribuicao { .. }
            | InstrK::Incremento { .. } => Some(forma_simples(i)),
            InstrK::Exportar(dentro) if matches!(dentro.tipo, InstrK::Var { .. }) => {
                Some(forma_simples(dentro))
            }
            _ => None,
        }
    }

    fn laco_aberto(&mut self, rotulo: &Option<Rotulo>) {
        self.lacos.push(Laco {
            rotulo: rotulo.as_ref().map(|r| r.nome.clone()),
            sustar: Vec::new(),
            continuar: Vec::new(),
        });
    }

    fn laco_alvo(&mut self, rotulo: &Option<Rotulo>) -> Option<&mut Laco> {
        match rotulo {
            Some(r) => self
                .lacos
                .iter_mut()
                .rev()
                .find(|l| l.rotulo.as_deref() == Some(r.nome.as_str())),
            None => self.lacos.last_mut(),
        }
    }

    /// Envia saídas para o tratador de erros mais próximo.
    fn lancar(&mut self, saidas: Vec<Pendente>) {
        match self.tratadores.last_mut() {
            Some(t) => t.extend(saidas),
            None => self.erros.extend(saidas),
        }
    }

    fn instrucao(&mut self, i: &Instr, entrada: Vec<Pendente>) -> Vec<Pendente> {
        match &i.tipo {
            InstrK::Se { cond, entao, senao } => {
                self.desvio(i.span.inicio, &["sim", "não"]);
                let d = self.no(Forma::Decisao, vec![format!("{}?", expr(cond))], entrada);
                let mut saidas = self.bloco(&entao.instrucoes, vec![(d, sim())]);
                match senao {
                    Some(s) => saidas.extend(self.instrucao(s, vec![(d, nao())])),
                    None => saidas.push((d, nao())),
                }
                saidas
            }
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => {
                let rotulo = format!("{} casa {}?", expr(valor), padrao_completo(padrao));
                self.marcar(vec![i.span.inicio], Conta::Marca(i.span.inicio));
                let d = self.no(Forma::Decisao, vec![rotulo], entrada);
                let mut saidas = self.bloco(&entao.instrucoes, vec![(d, sim())]);
                match senao {
                    Some(s) => saidas.extend(self.instrucao(s, vec![(d, nao())])),
                    None => saidas.push((d, nao())),
                }
                saidas
            }
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                rotulo,
            } => {
                let texto = format!("{} casa {}?", expr(valor), padrao_completo(padrao));
                self.marcar(vec![i.span.inicio], Conta::Marca(i.span.inicio));
                let d = self.no(Forma::Decisao, vec![texto], entrada);
                self.laco_aberto(rotulo);
                let fim = self.bloco(&corpo.instrucoes, vec![(d, sim())]);
                let laco = self.lacos.pop().expect("laço aberto");
                self.ligar(fim, d);
                self.ligar(laco.continuar, d);
                let mut saidas = vec![(d, nao())];
                saidas.extend(laco.sustar);
                saidas
            }
            InstrK::Bloco(b) => self.bloco(&b.instrucoes, entrada),
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                let mut ramos: Vec<String> = casos.iter().map(rotulo_caso).collect();
                ramos.push(if padrao.is_some() { "padrão" } else { "outro" }.into());
                self.marcar(vec![i.span.inicio], Conta::Desvio(i.span.inicio));
                self.ramos = ramos;
                let d = self.no(
                    Forma::Decisao,
                    vec![format!("escolha {}", expr(valor))],
                    entrada,
                );
                let mut saidas = Vec::new();
                for c in casos {
                    let rotulo = rotulo_caso(c);
                    saidas.extend(self.bloco(&c.corpo.instrucoes, vec![(d, Some(rotulo))]));
                }
                match padrao {
                    Some(p) => {
                        saidas.extend(self.bloco(&p.instrucoes, vec![(d, Some("padrão".into()))]))
                    }
                    None => saidas.push((d, Some("outro".into()))),
                }
                saidas
            }
            InstrK::Enquanto {
                cond,
                corpo,
                rotulo,
            } => {
                self.desvio(i.span.inicio, &["sim", "não"]);
                let d = self.no(Forma::Decisao, vec![format!("{}?", expr(cond))], entrada);
                self.laco_aberto(rotulo);
                let fim = self.bloco(&corpo.instrucoes, vec![(d, sim())]);
                let laco = self.lacos.pop().expect("laço aberto");
                self.ligar(fim, d);
                self.ligar(laco.continuar, d);
                let mut saidas = vec![(d, nao())];
                saidas.extend(laco.sustar);
                saidas
            }
            InstrK::Fazer {
                corpo,
                cond,
                rotulo,
            }
            | InstrK::Repita {
                corpo,
                cond,
                rotulo,
            } => {
                let repete_com = matches!(i.tipo, InstrK::Fazer { .. });
                let primeiro = self.g.nos.len();
                self.laco_aberto(rotulo);
                let fim = self.bloco(&corpo.instrucoes, entrada.clone());
                let laco = self.lacos.pop().expect("laço aberto");
                let corpo_vazio = self.g.nos.len() == primeiro;
                let pergunta = if repete_com {
                    format!("{}?", expr(cond))
                } else {
                    format!("até {}?", expr(cond))
                };
                let mut chegada = fim;
                chegada.extend(laco.continuar);
                if corpo_vazio {
                    chegada.extend(entrada);
                }
                let d = self.no(Forma::Decisao, vec![pergunta], chegada);
                let alvo = if corpo_vazio { d } else { primeiro };
                let (volta, sai) = if repete_com {
                    (sim(), nao())
                } else {
                    (nao(), sim())
                };
                self.g.arestas.push(Aresta {
                    de: d,
                    para: alvo,
                    rotulo: volta,
                    ramo: None,
                });
                let mut saidas = vec![(d, sai)];
                saidas.extend(laco.sustar);
                saidas
            }
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                corpo,
                rotulo,
            } => {
                let v = &var.nome;
                let pos = i.span.inicio;
                self.marcar(Vec::new(), Conta::Ramo(pos, 1));
                let ini = self.no(
                    Forma::Processo,
                    vec![format!("{v} = {}", expr(inicio))],
                    entrada,
                );
                let negativo = matches!(
                    passo.as_ref().map(|p| &p.tipo),
                    Some(ExprK::Unaria(OpUn::Neg, _))
                ) || matches!(passo.as_ref().map(|p| &p.tipo), Some(ExprK::Inteiro(n)) if *n < 0);
                let op = if negativo { ">=" } else { "<=" };
                self.desvio(pos, &["sim", "não"]);
                let d = self.no(
                    Forma::Decisao,
                    vec![format!("{v} {op} {}?", expr(fim))],
                    vec![(ini, None)],
                );
                self.laco_aberto(rotulo);
                let fim_corpo = self.bloco(&corpo.instrucoes, vec![(d, sim())]);
                let laco = self.lacos.pop().expect("laço aberto");
                let mut chegada = fim_corpo;
                chegada.extend(laco.continuar);
                let texto_passo = match passo {
                    None => format!("{v}++"),
                    Some(p) => format!("{v} += {}", expr(p)),
                };
                self.marcar(Vec::new(), Conta::Ramo(pos, 0));
                let p = self.no(Forma::Processo, vec![texto_passo], chegada);
                self.ligar(vec![(p, None)], d);
                let mut saidas = vec![(d, nao())];
                saidas.extend(laco.sustar);
                saidas
            }
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                rotulo,
                paralelo,
            } => {
                self.desvio(i.span.inicio, &["sim", "não"]);
                let d = self.no(
                    Forma::Decisao,
                    vec![format!(
                        "{}próximo {} de {}?",
                        if *paralelo { "(em paralelo) " } else { "" },
                        crate::texto::alvo_texto(alvo),
                        expr(iteravel)
                    )],
                    entrada,
                );
                self.laco_aberto(rotulo);
                let fim = self.bloco(&corpo.instrucoes, vec![(d, sim())]);
                let laco = self.lacos.pop().expect("laço aberto");
                self.ligar(fim, d);
                self.ligar(laco.continuar, d);
                let mut saidas = vec![(d, nao())];
                saidas.extend(laco.sustar);
                saidas
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                rotulo,
            } => {
                let entrada = match inicio {
                    Some(ini) => {
                        self.marcar_grupo(vec![inicio_marcado(ini)]);
                        let n = self.no(Forma::Processo, vec![instrucao(ini)], entrada);
                        vec![(n, None)]
                    }
                    None => entrada,
                };
                let pergunta = match cond {
                    Some(c) => format!("{}?", expr(c)),
                    None => "verdadeiro?".into(),
                };
                match cond {
                    Some(c) => self.desvio(c.span.inicio, &["sim", "não"]),
                    None => self.marcar(Vec::new(), Conta::Nenhuma),
                }
                let d = self.no(Forma::Decisao, vec![pergunta], entrada);
                self.laco_aberto(rotulo);
                let fim = self.bloco(&corpo.instrucoes, vec![(d, sim())]);
                let laco = self.lacos.pop().expect("laço aberto");
                let mut chegada = fim;
                chegada.extend(laco.continuar);
                match passo {
                    Some(p) => {
                        self.marcar_grupo(vec![inicio_marcado(p)]);
                        let n = self.no(Forma::Processo, vec![instrucao(p)], chegada);
                        self.ligar(vec![(n, None)], d);
                    }
                    None => self.ligar(chegada, d),
                }
                let mut saidas = vec![(d, nao())];
                saidas.extend(laco.sustar);
                saidas
            }
            InstrK::Retorna(_) => {
                self.marcar_grupo(vec![i.span.inicio]);
                let n = self.no(Forma::Processo, vec![instrucao(i)], entrada);
                self.retornos.push((n, None));
                Vec::new()
            }
            InstrK::Sustar(r) => {
                match self.laco_alvo(r) {
                    Some(l) => l.sustar.extend(entrada),
                    None => return entrada,
                }
                Vec::new()
            }
            // só aparece dentro de um laço usado como valor, que o diagrama
            // mostra como parte da expressão em volta
            InstrK::SustarValor { .. } => entrada,
            InstrK::Continua(r) => {
                match self.laco_alvo(r) {
                    Some(l) => l.continuar.extend(entrada),
                    None => return entrada,
                }
                Vec::new()
            }
            InstrK::Falhar(_) => {
                self.marcar_grupo(vec![i.span.inicio]);
                let n = self.no(Forma::Falha, vec![instrucao(i)], entrada);
                self.lancar(vec![(n, Some("erro".into()))]);
                Vec::new()
            }
            InstrK::Assercao { cond, mensagem } => {
                self.marcar_grupo(vec![i.span.inicio]);
                let d = self.no(Forma::Decisao, vec![format!("{}?", expr(cond))], entrada);
                let texto = match mensagem {
                    Some(m) => format!("falhar {}", expr(m)),
                    None => "falhar (asserção)".into(),
                };
                let f = self.no(Forma::Falha, vec![texto], vec![(d, nao())]);
                self.lancar(vec![(f, Some("erro".into()))]);
                vec![(d, sim())]
            }
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => {
                let marco = self.no(Forma::Processo, vec!["tente".into()], entrada);
                self.tratadores.push(Vec::new());
                let mut saidas = self.bloco(&corpo.instrucoes, vec![(marco, None)]);
                let lancados = self.tratadores.pop().unwrap_or_default();
                if let Some(s) = senao {
                    saidas = self.bloco(&s.instrucoes, saidas);
                }
                if pegues.is_empty() {
                    // sem pegue: o erro passa pelo finalmente e segue adiante
                    saidas.extend(lancados);
                } else if !lancados.is_empty() {
                    let mut chegada = lancados;
                    for (k, p) in pegues.iter().enumerate() {
                        let ultimo = k + 1 == pegues.len();
                        let nome = p.decl.as_ref().map(|d| d.nome.clone());
                        let alvo = nome.clone().unwrap_or_else(|| "erro".into());
                        let pergunta = match (&p.tipo, &p.filtro) {
                            (Some(t), Some(f)) => {
                                Some(format!("{alvo} é {} e {}?", tipo(t), expr(f)))
                            }
                            (Some(t), None) => Some(format!("{alvo} é {}?", tipo(t))),
                            (None, Some(f)) => Some(format!("{}?", expr(f))),
                            (None, None) => None,
                        };
                        match pergunta {
                            Some(pergunta) => {
                                let d = self.no(Forma::Decisao, vec![pergunta], chegada);
                                saidas.extend(self.bloco(&p.corpo.instrucoes, vec![(d, sim())]));
                                if ultimo {
                                    self.lancar(vec![(d, nao())]);
                                    chegada = Vec::new();
                                } else {
                                    chegada = vec![(d, nao())];
                                }
                            }
                            None => {
                                let rotulo = match &nome {
                                    Some(n) => format!("pegue ({n})"),
                                    None => "pegue".into(),
                                };
                                let n = self.no(Forma::Processo, vec![rotulo], chegada);
                                saidas.extend(self.bloco(&p.corpo.instrucoes, vec![(n, None)]));
                                break;
                            }
                        }
                    }
                }
                match finalmente {
                    Some(f) if !saidas.is_empty() => {
                        let n = self.no(Forma::Processo, vec!["finalmente".into()], saidas);
                        self.bloco(&f.instrucoes, vec![(n, None)])
                    }
                    _ => saidas,
                }
            }
            InstrK::Tendo { valor, decl, corpo } => {
                self.marcar_grupo(vec![i.span.inicio]);
                let n = self.no(
                    Forma::Processo,
                    vec![format!("tendo {} como {}", expr(valor), decl.nome)],
                    entrada,
                );
                let fim = self.bloco(&corpo.instrucoes, vec![(n, None)]);
                if fim.is_empty() {
                    return fim;
                }
                let f = self.no(
                    Forma::Chamada,
                    vec![format!("{}.finalizar()", decl.nome)],
                    fim,
                );
                vec![(f, None)]
            }
            InstrK::Exportar(dentro) => self.instrucao(dentro, entrada),
            // declarações não fazem parte do fluxo
            InstrK::Funcao(_)
            | InstrK::Classe(_)
            | InstrK::Importar(_)
            | InstrK::ApelidoTipo { .. }
            | InstrK::Externo(_)
            | InstrK::Modulo(_)
            | InstrK::Invalida => entrada,
            InstrK::Var { .. }
            | InstrK::Expr(_)
            | InstrK::Produzir(_)
            | InstrK::Atribuicao { .. }
            | InstrK::Incremento { .. } => {
                self.marcar_grupo(vec![inicio_marcado(i)]);
                let n = self.no(forma_simples(i), vec![instrucao(i)], entrada);
                vec![(n, None)]
            }
        }
    }
}

/// O rótulo de um caso do `escolha` (o mesmo da aresta).
fn rotulo_caso(c: &Caso) -> String {
    let v: Vec<String> = c.padroes.iter().map(padrao_texto).collect();
    let mut rotulo = v.join(", ");
    if let Some(g) = &c.guarda {
        rotulo = format!("{rotulo} se {}", expr(g));
    }
    encurtar(&rotulo, 30)
}

/// O nome (como [`construir`] aceita) da função ou método declarado no nível
/// de cima do programa que contém a posição `pos`; `None` no programa principal.
pub fn funcao_em(programa: &Programa, pos: u32) -> Option<String> {
    let dentro = |s: &gandr_diagnosticos::Span| s.inicio <= pos && pos < s.fim;
    fn olhar(i: &Instr, dentro: &dyn Fn(&gandr_diagnosticos::Span) -> bool) -> Option<String> {
        match &i.tipo {
            InstrK::Exportar(d) => olhar(d, dentro),
            InstrK::Funcao(f) if dentro(&f.span) || dentro(&i.span) => {
                f.nome.as_ref().map(|d| d.nome.clone())
            }
            InstrK::Classe(c) if dentro(&i.span) => c.membros.iter().find_map(|m| match &m.k {
                MembroK::Metodo {
                    funcao,
                    sem_corpo: false,
                    ..
                } if dentro(&m.span) || dentro(&funcao.span) => funcao
                    .nome
                    .as_ref()
                    .map(|d| format!("{}.{}", c.nome.nome, d.nome)),
                _ => None,
            }),
            _ => None,
        }
    }
    programa.instrucoes.iter().find_map(|i| olhar(i, &dentro))
}

/// Procura uma função pelo nome: no programa, dentro de classes (`Classe.método`
/// ou só `método`).
pub fn achar_funcao<'a>(programa: &'a Programa, nome: &str) -> Option<(String, &'a Funcao)> {
    fn em<'a>(i: &'a Instr, nome: &str, achado: &mut Option<(String, &'a Funcao)>) {
        if achado.is_some() {
            return;
        }
        match &i.tipo {
            InstrK::Funcao(f) if f.nome.as_ref().is_some_and(|d| d.nome == nome) => {
                *achado = Some((nome.to_string(), f));
            }
            InstrK::Exportar(d) => em(d, nome, achado),
            InstrK::Classe(c) => {
                let (classe, metodo) = match nome.split_once('.') {
                    Some((c, m)) => (Some(c), m),
                    None => (None, nome),
                };
                if classe.is_some_and(|k| k != c.nome.nome) {
                    return;
                }
                for m in &c.membros {
                    if let MembroK::Metodo {
                        funcao,
                        sem_corpo: false,
                        ..
                    } = &m.k
                    {
                        if funcao.nome.as_ref().is_some_and(|d| d.nome == metodo) {
                            *achado = Some((format!("{}.{metodo}", c.nome.nome), funcao));
                            return;
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let mut achado = None;
    // funções soltas têm preferência sobre métodos de mesmo nome
    for i in &programa.instrucoes {
        if matches!(i.tipo, InstrK::Funcao(_) | InstrK::Exportar(_)) {
            em(i, nome, &mut achado);
        }
    }
    if achado.is_none() {
        for i in &programa.instrucoes {
            em(i, nome, &mut achado);
        }
    }
    achado
}

pub fn construir(programa: &Programa, nome_funcao: Option<&str>) -> Result<Grafo, String> {
    let mut c = Construtor::novo();
    let saidas = match nome_funcao {
        None => {
            let inicio = c.no(Forma::Terminal, vec!["Início".into()], Vec::new());
            c.bloco(&programa.instrucoes, vec![(inicio, None)])
        }
        Some(nome) => {
            let (titulo, f) = achar_funcao(programa, nome)
                .ok_or_else(|| format!("a função '{nome}' não foi encontrada no programa"))?;
            let params: Vec<&str> = f
                .params
                .iter()
                .map(|p| p.decl.nome.as_str())
                .filter(|n| *n != "isto")
                .collect();
            let inicio = c.no(
                Forma::Terminal,
                vec![format!("Início: {titulo}({})", params.join(", "))],
                Vec::new(),
            );
            match &f.corpo {
                CorpoFuncao::Bloco(b) => c.bloco(&b.instrucoes, vec![(inicio, None)]),
                CorpoFuncao::Expr(e) => {
                    let n = c.no(
                        Forma::Processo,
                        vec![format!("retorna {}", expr(e))],
                        vec![(inicio, None)],
                    );
                    vec![(n, None)]
                }
            }
        }
    };
    let mut chegada = saidas;
    chegada.append(&mut c.retornos);
    c.no(Forma::Terminal, vec!["Fim".into()], chegada);
    if !c.erros.is_empty() {
        let erros = std::mem::take(&mut c.erros);
        c.no(Forma::Terminal, vec!["Erro".into()], erros);
    }
    let mut g = c.g;
    for a in &mut g.arestas {
        let no = &g.nos[a.de];
        if let (Conta::Desvio(pos), Some(r)) = (no.conta, &a.rotulo) {
            a.ramo = no.ramos.iter().position(|x| x == r).map(|n| (pos, n));
        }
    }
    Ok(g)
}

// ---------------------------------------------------------------- Mermaid

/// Texto entre aspas num rótulo do Mermaid, com as entidades que ele aceita.
fn rotulo_mermaid(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => r.push_str("#quot;"),
            '#' => r.push_str("#35;"),
            '<' => r.push_str("#lt;"),
            '>' => r.push_str("#gt;"),
            '&' => r.push_str("#amp;"),
            '|' => r.push_str("#124;"),
            c => r.push(c),
        }
    }
    r
}

pub fn mermaid(g: &Grafo) -> String {
    let mut s = String::from("flowchart TD\n");
    for (i, n) in g.nos.iter().enumerate() {
        let texto: Vec<String> = n.linhas.iter().map(|l| rotulo_mermaid(l)).collect();
        let texto = texto.join("<br/>");
        let (a, b) = match n.forma {
            Forma::Terminal => ("([", "])"),
            Forma::Processo => ("[", "]"),
            Forma::Decisao => ("{", "}"),
            Forma::EntradaSaida => ("[/", "/]"),
            Forma::Chamada => ("[[", "]]"),
            Forma::Falha => (">", "]"),
        };
        let _ = writeln!(s, "    n{i}{a}\"{texto}\"{b}");
    }
    for a in &g.arestas {
        match &a.rotulo {
            Some(r) => {
                let _ = writeln!(
                    s,
                    "    n{} -->|\"{}\"| n{}",
                    a.de,
                    rotulo_mermaid(r),
                    a.para
                );
            }
            None => {
                let _ = writeln!(s, "    n{} --> n{}", a.de, a.para);
            }
        }
    }
    let classes = [
        (
            Forma::Terminal,
            "terminal",
            "fill:#1f9e66,stroke:#161614,color:#ffffff",
        ),
        (
            Forma::Decisao,
            "decisao",
            "fill:#f4f2ee,stroke:#1f9e66,color:#161614",
        ),
        (
            Forma::EntradaSaida,
            "es",
            "fill:#ffffff,stroke:#1f9e66,color:#161614",
        ),
        (
            Forma::Falha,
            "falha",
            "fill:#ffffff,stroke:#161614,color:#161614,stroke-dasharray:4 3",
        ),
    ];
    for (forma, nome, estilo) in classes {
        let ids: Vec<String> = g
            .nos
            .iter()
            .enumerate()
            .filter(|(_, n)| n.forma == forma)
            .map(|(i, _)| format!("n{i}"))
            .collect();
        if !ids.is_empty() {
            let _ = writeln!(s, "    classDef {nome} {estilo}");
            let _ = writeln!(s, "    class {} {nome}", ids.join(","));
        }
    }
    s
}
