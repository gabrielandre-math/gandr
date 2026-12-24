//! O que uma linha perguntou e calculou, pela árvore do programa e com os
//! valores da execução: as perguntas de uma condição, uma por uma, só até
//! onde o `e` e o `ou` precisaram olhar, e as contas que valem ser vistas
//! abertas. É daqui que o modo de assistir tira a faixa do alto e a frase.

use gandr_diagnosticos::Span;
use gandr_sintaxe::ast::{
    Expr, ExprK, InstrK, OpBin, OpCmp, OpLogico, OpUn, PadraoCaso, ParteInterp,
};

use crate::json::Json;
use crate::lsp::acoes::{percorrer, No};
use crate::partes::Montagem;
use crate::Projeto;

/// Mais perguntas e contas que isto numa linha não cabem na tela.
const MAXIMO: usize = 12;

/// O que a linha é: diz o que a resposta de uma condição quer dizer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Papel {
    Se {
        senao: bool,
    },
    Enquanto,
    /// `fazer { } enquanto cond`
    Faz,
    /// `repita { } ate cond`
    Ate,
    Escolha,
    Retorna,
    Guarda,
    /// Uma chamada sozinha na linha: `v.adicionar(a + b)`.
    Chama,
    #[default]
    Outro,
}

impl Papel {
    fn nome(self) -> &'static str {
        match self {
            Papel::Se { .. } => "se",
            Papel::Enquanto => "enquanto",
            Papel::Faz => "faz",
            Papel::Ate => "ate",
            Papel::Escolha => "escolha",
            Papel::Retorna => "retorna",
            Papel::Guarda => "guarda",
            Papel::Chama => "chama",
            Papel::Outro => "outro",
        }
    }
}

/// Um valor da conta: como está no código e quanto valia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Operando {
    pub texto: String,
    /// O mesmo com os valores nos índices: `v[3]`.
    pub com: Option<String>,
    pub valor: String,
    /// Quando ele mesmo é uma conta: `a + b`.
    pub conta: Option<Box<Calculo>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Calculo {
    pub op: &'static str,
    pub esq: Operando,
    pub dir: Operando,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dito {
    /// `a < b`, com o símbolo já virado quando o `nao` estava na frente dela.
    Compara(Calculo),
    /// `fila.contem(x)`, `ehPrimo(n)`: de quem é, o nome e os argumentos.
    Chama {
        dono: Option<String>,
        /// O valor de um dono que não guarda itens: o texto de `letra.eNumero()`.
        valor: Option<String>,
        nome: String,
        args: Vec<Operando>,
    },
    /// `visitado[v]`, `achou`: um lógico guardado.
    Vale(Operando),
}

/// Uma pergunta da condição, do jeito que ela foi respondida.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pergunta {
    /// `e` ou `ou`: o que a liga à anterior.
    pub junta: Option<&'static str>,
    /// Tinha um `nao` na frente: a condição quer o contrário da resposta.
    pub nega: bool,
    pub dito: Dito,
    /// A resposta da pergunta, sem o `nao`.
    pub sim: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Leitura {
    pub papel: Papel,
    pub perguntas: Vec<Pergunta>,
    /// Quanto deu a condição inteira.
    pub vale: Option<bool>,
    /// O `e` ou o `ou` decidiu antes de olhar tudo.
    pub pulou: bool,
    /// As contas que não estão numa pergunta: `a + b` em `v.adicionar(a + b)`.
    pub contas: Vec<Operando>,
    pub comparacoes: usize,
    /// Num `escolha`: o que foi olhado e o caso em que entrou (vazio: nenhum).
    pub caso: Option<(Operando, String)>,
}

/// Lê a linha de `trecho`. `depois` é o passo que veio em seguida, no mesmo
/// quadro: é ele que diz em que caso um `escolha` entrou.
pub(crate) fn ler(p: &Projeto, trecho: Span, m: &Montagem, depois: Option<Span>) -> Leitura {
    let mut l = Leitura {
        comparacoes: m.comparacoes,
        ..Leitura::default()
    };
    let Some(modulo) = p.modulos.iter().rfind(|x| x.base <= trecho.inicio) else {
        return l;
    };
    let e_a = |s: Span| s.inicio == trecho.inicio && s.fim == trecho.fim;
    let mut leitor = Leitor { m, l: &mut l };
    percorrer(&modulo.arvore.instrucoes, &mut |no| {
        let No::Instr(i) = no else { return };
        // o fim do laço se olha num passo só dele: a condição, e não a instrução
        match &i.tipo {
            InstrK::Fazer { cond, .. } if e_a(cond.span) => leitor.condicao(Papel::Faz, cond),
            InstrK::Repita { cond, .. } if e_a(cond.span) => leitor.condicao(Papel::Ate, cond),
            InstrK::ParaC { cond: Some(c), .. } if e_a(c.span) => {
                leitor.condicao(Papel::Enquanto, c);
            }
            _ => {}
        }
        if !e_a(i.span) {
            return;
        }
        match &i.tipo {
            InstrK::Se { cond, senao, .. } => {
                let senao = senao.is_some();
                leitor.condicao(Papel::Se { senao }, cond);
            }
            InstrK::Enquanto { cond, .. } => leitor.condicao(Papel::Enquanto, cond),
            InstrK::Retorna(Some(e)) => leitor.valor(Papel::Retorna, e),
            InstrK::Var { valor: Some(e), .. } | InstrK::Atribuicao { valor: e, .. } => {
                leitor.valor(Papel::Guarda, e);
            }
            InstrK::Expr(e) => leitor.valor(Papel::Chama, e),
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                leitor.l.papel = Papel::Escolha;
                leitor.recolher(valor);
                let Some(olhado) = leitor.operando(valor) else {
                    return;
                };
                let dentro =
                    |s: Span| depois.is_some_and(|d| d.inicio >= s.inicio && d.fim <= s.fim);
                let caso = casos.iter().find(|c| dentro(c.corpo.span));
                let nome = caso.map_or_else(String::new, |c| {
                    let ate = c
                        .guarda
                        .as_ref()
                        .map_or(c.corpo.span.inicio, |g| g.span.fim);
                    let t = m.codigo(Span {
                        inicio: c.span.inicio,
                        fim: ate,
                    });
                    let t = t.trim_start_matches("caso").trim();
                    t.trim_end_matches(['{', ':', ' ']).to_string()
                });
                let nome = if nome.is_empty() && padrao.as_ref().is_some_and(|b| dentro(b.span)) {
                    "padrao".to_string()
                } else {
                    nome
                };
                // `caso 1..5`, `caso Circulo(r)`: o nome vai como está no código
                let simples = caso.is_none_or(|c| {
                    c.padroes
                        .iter()
                        .all(|p| !matches!(p, PadraoCaso::Completo(_)))
                });
                if simples {
                    leitor.l.caso = Some((olhado, nome));
                }
            }
            _ => {}
        }
    });
    // o corpo de uma função de seta: `(a, b) => a < b`
    if l.papel == Papel::Outro {
        let mut corpo = None;
        percorrer(&modulo.arvore.instrucoes, &mut |no| {
            if let No::Expr(e) = no {
                if corpo.is_none() && e_a(e.span) {
                    corpo = Some(e);
                }
            }
        });
        if let Some(e) = corpo {
            Leitor { m, l: &mut l }.valor(Papel::Retorna, e);
        }
    }
    l
}

struct Leitor<'a, 'm> {
    m: &'a Montagem<'m>,
    l: &'a mut Leitura,
}

/// `(e)` e `nao nao e`: a expressão de dentro e se sobrou um `nao`.
fn sem_nao(mut e: &Expr) -> (&Expr, bool) {
    let mut nega = false;
    while let ExprK::Unaria(OpUn::Nao, x) = &e.tipo {
        nega = !nega;
        e = x;
    }
    (e, nega)
}

/// Um texto, uma letra ou um número: o que se escreve no lugar do nome.
fn simples(v: &str) -> Option<String> {
    v.starts_with(|c: char| c == '"' || c == '`' || c == '-' || c.is_ascii_digit())
        .then(|| v.to_string())
}

fn logico(v: &str) -> Option<bool> {
    match v {
        "verdadeiro" => Some(true),
        "falso" => Some(false),
        _ => None,
    }
}

impl Leitor<'_, '_> {
    fn condicao(&mut self, papel: Papel, e: &Expr) {
        self.l.papel = papel;
        self.l.vale = self.m.valor(e).and_then(logico);
        self.perguntar(e, false, None);
    }

    fn valor(&mut self, papel: Papel, e: &Expr) {
        self.l.papel = papel;
        let (dentro, _) = sem_nao(e);
        if matches!(dentro.tipo, ExprK::Logica(..) | ExprK::Comparacao(..)) {
            self.l.vale = self.m.valor(e).and_then(logico);
            self.perguntar(e, false, None);
        } else {
            self.recolher(e);
        }
    }

    /// As perguntas de uma condição, na ordem em que foram respondidas.
    fn perguntar(&mut self, e: &Expr, nega: bool, junta: Option<&'static str>) {
        let (e, nao) = sem_nao(e);
        let nega = nega != nao;
        let Some(sim) = self.m.valor(e).and_then(logico) else {
            return;
        };
        if self.l.perguntas.len() >= MAXIMO {
            return;
        }
        match &e.tipo {
            ExprK::Logica(op, a, b) => {
                // `nao (a e b)` é `nao a ou nao b`
                let liga = match (op, nega) {
                    (OpLogico::E, false) | (OpLogico::Ou, true) => "e",
                    _ => "ou",
                };
                self.perguntar(a, nega, junta);
                if self.m.valor(b).is_some() {
                    self.perguntar(b, nega, Some(liga));
                } else {
                    self.l.pulou = true;
                }
            }
            ExprK::Comparacao(a, cadeia) => {
                // `0 <= i < n` são duas comparações ligadas por `e`
                let mut esq = &**a;
                let mut junta = junta;
                for (op, dir, s) in cadeia {
                    let Some(v) = self.m.anotado(*s).and_then(logico) else {
                        self.l.pulou = true;
                        break;
                    };
                    let (Some(x), Some(y)) = (self.operando(esq), self.operando(dir)) else {
                        break;
                    };
                    let dito = match op {
                        OpCmp::Em | OpCmp::NaoEm => Dito::Chama {
                            valor: simples(&y.valor),
                            dono: Some(y.texto),
                            nome: "contem".into(),
                            args: vec![x],
                        },
                        OpCmp::Contem | OpCmp::NaoContem => Dito::Chama {
                            valor: simples(&x.valor),
                            dono: Some(x.texto),
                            nome: "contem".into(),
                            args: vec![y],
                        },
                        _ => Dito::Compara(Calculo {
                            op: op.simbolo(),
                            esq: x,
                            dir: y,
                        }),
                    };
                    let virado = matches!(op, OpCmp::NaoEm | OpCmp::NaoContem);
                    self.l.perguntas.push(Pergunta {
                        junta,
                        nega: nega != virado,
                        dito,
                        sim: v != virado,
                    });
                    junta = Some(if nega { "ou" } else { "e" });
                    esq = dir;
                }
            }
            ExprK::Chamada { funcao, args } => {
                let (dono, valor, nome) = match &funcao.tipo {
                    ExprK::Membro { objeto, nome, .. } => (
                        Some(self.m.codigo(objeto.span)),
                        self.m.valor(objeto).and_then(simples),
                        nome.clone(),
                    ),
                    _ => (None, None, self.m.codigo(funcao.span)),
                };
                let args = args.iter().filter_map(|a| self.operando(&a.valor));
                let dito = Dito::Chama {
                    dono,
                    valor,
                    nome,
                    args: args.collect(),
                };
                self.l.perguntas.push(Pergunta {
                    junta,
                    nega,
                    dito,
                    sim,
                });
            }
            // `enquanto verdadeiro` não pergunta nada
            ExprK::Logico(_) => {}
            _ => {
                if let Some(o) = self.operando(e) {
                    self.l.perguntas.push(Pergunta {
                        junta,
                        nega,
                        dito: Dito::Vale(o),
                        sim,
                    });
                }
            }
        }
    }

    /// As contas de uma expressão, da esquerda para a direita, sem as dos
    /// índices: `j + 1` em `v[j + 1]` só diz qual casa.
    fn recolher(&mut self, e: &Expr) {
        if self.l.contas.len() >= MAXIMO || self.m.valor(e).is_none() {
            return;
        }
        match &e.tipo {
            ExprK::Binaria(_, a, b) => match self.operando(e) {
                // juntar textos não é conta de número: o que importa está dentro
                Some(o) if !o.valor.starts_with(['"', '`', '\'']) => self.l.contas.push(o),
                _ => {
                    self.recolher(a);
                    self.recolher(b);
                }
            },
            ExprK::Ternario(c, a, b) => {
                self.l.vale = self.m.valor(c).and_then(logico);
                self.perguntar(c, false, None);
                self.recolher(a);
                self.recolher(b);
            }
            ExprK::Chamada { funcao, args } => {
                if let ExprK::Membro { objeto, .. } = &funcao.tipo {
                    self.recolher(objeto);
                }
                for a in args {
                    self.recolher(&a.valor);
                }
            }
            ExprK::Indice(o, i) => {
                self.recolher(o);
                // `DIGITOS[q % base]`: aqui a conta é o que se quer ver
                let mut i = &**i;
                while let ExprK::Unaria(_, x) = &i.tipo {
                    i = x;
                }
                if matches!(
                    i.tipo,
                    ExprK::Binaria(OpBin::Resto | OpBin::Div | OpBin::DivInt, ..)
                ) {
                    self.recolher(i);
                }
            }
            ExprK::Interpolacao(partes) => {
                for x in partes {
                    if let ParteInterp::Expr { expr, .. } = x {
                        self.recolher(expr);
                    }
                }
            }
            ExprK::Vetor(xs) | ExprK::Tupla(xs) => xs.iter().for_each(|x| self.recolher(x)),
            ExprK::Unaria(_, x) | ExprK::Desembrulhar(x) => self.recolher(x),
            ExprK::Coalescencia(a, b) => {
                self.recolher(a);
                self.recolher(b);
            }
            _ => {}
        }
    }

    fn operando(&self, e: &Expr) -> Option<Operando> {
        let valor = self.m.valor(e)?.to_string();
        let texto = self.m.codigo(e.span);
        let conta = match &e.tipo {
            ExprK::Binaria(op, a, b) => Some(Box::new(Calculo {
                op: op.simbolo(),
                esq: self.operando(a)?,
                dir: self.operando(b)?,
            })),
            _ => None,
        };
        Some(Operando {
            com: self.m.com_indices(e).filter(|c| *c != texto),
            texto,
            valor,
            conta,
        })
    }
}

fn operando_json(o: &Operando) -> Json {
    let mut j = Json::objeto()
        .com("texto", o.texto.as_str())
        .com("valor", o.valor.as_str());
    if let Some(c) = &o.com {
        j.inserir("com", c.as_str());
    }
    if let Some(c) = &o.conta {
        j.inserir("conta", calculo_json(c));
    }
    j
}

fn calculo_json(c: &Calculo) -> Json {
    Json::objeto()
        .com("esq", operando_json(&c.esq))
        .com("op", c.op)
        .com("dir", operando_json(&c.dir))
}

fn pergunta_json(p: &Pergunta) -> Json {
    let mut j = match &p.dito {
        Dito::Compara(c) => calculo_json(c),
        Dito::Vale(o) => Json::objeto().com("vale", operando_json(o)),
        Dito::Chama {
            dono,
            valor,
            nome,
            args,
        } => Json::objeto()
            .com("dono", dono.clone())
            .com("valor", valor.clone())
            .com("chama", nome.as_str())
            .com(
                "args",
                Json::Lista(args.iter().map(operando_json).collect()),
            ),
    };
    if let Some(x) = p.junta {
        j.inserir("junta", x);
    }
    if p.nega {
        j.inserir("nega", true);
    }
    j.inserir("sim", p.sim);
    j
}

impl Leitura {
    /// Acrescenta à conta da linha o que a cena mostra dela.
    pub fn em_json(&self, j: &mut Json) {
        j.inserir("papel", self.papel.nome());
        if self.papel == (Papel::Se { senao: true }) {
            j.inserir("senao", true);
        }
        if !self.perguntas.is_empty() {
            let ps = self.perguntas.iter().map(pergunta_json);
            j.inserir("perguntas", Json::Lista(ps.collect()));
        }
        if let Some(v) = self.vale {
            j.inserir("vale", v);
        }
        if self.pulou {
            j.inserir("pulou", true);
        }
        if !self.contas.is_empty() {
            let cs = self.contas.iter().map(operando_json);
            j.inserir("calculos", Json::Lista(cs.collect()));
        }
        if self.comparacoes > 0 {
            j.inserir("comparacoes", self.comparacoes);
        }
        if let Some((o, nome)) = &self.caso {
            j.inserir("olhado", operando_json(o));
            j.inserir("caso", nome.as_str());
        }
    }
}
