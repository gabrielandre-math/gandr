//! O que uma linha perguntou e calculou, pela árvore do programa e com os
//! valores da execução: as perguntas de uma condição, uma por uma, só até
//! onde o `e` e o `ou` precisaram olhar, e as contas que valem ser vistas
//! abertas. É daqui que o modo de assistir tira a faixa do alto e a frase.

use std::collections::HashMap;

use gandr_diagnosticos::Span;
use gandr_sintaxe::ast::{
    Expr, ExprK, Instr, InstrK, OpBin, OpCmp, OpLogico, OpUn, PadraoCaso, ParteInterp,
};
use gandr_vm::{Caixa, Retrato};

use crate::json::Json;
use crate::lsp::acoes::{percorrer, No};
use crate::partes::Montagem;
use crate::rastreio::visto_json;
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
    /// Quando ele sai de uma função pronta de número, `maximo(a, b + 1)`: o
    /// nome dela e os valores que recebeu.
    pub pronta: Option<(String, Vec<Operando>)>,
    /// As contas que ficaram dentro dele e só dizem qual casa, `q % base` em
    /// `DIGITOS[q % base]`.
    pub dentro: Vec<Operando>,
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
    /// A última pergunta decidiu a condição dela antes de o resto ser olhado.
    pub pulou: bool,
    /// As contas que não estão numa pergunta: `a + b` em `v.adicionar(a + b)`.
    pub contas: Vec<Operando>,
    pub comparacoes: usize,
    /// Das comparações, quantas usaram um valor guardado em cada tipo de estrutura.
    pub dos_dados: Vec<(&'static str, usize)>,
    /// Num `escolha`: o que foi olhado e o caso em que entrou (vazio: nenhum).
    pub caso: Option<(Operando, String)>,
    /// O valor inteiro do lado direito ou do `retorna`: `(2, 0, 1)`.
    pub deu: Option<String>,
}

/// As funções prontas em que ver o que entrou explica o que saiu.
const PRONTAS: [&str; 8] = [
    "maximo",
    "minimo",
    "absoluto",
    "raiz",
    "piso",
    "teto",
    "arredondar",
    "potencia",
];

/// O nome sem acento, como em [`PRONTAS`].
fn sem_acento(t: &str) -> String {
    t.chars()
        .map(|c| match c {
            'á' | 'ã' | 'â' => 'a',
            'í' => 'i',
            'ê' | 'é' => 'e',
            'ó' | 'õ' => 'o',
            c => c,
        })
        .collect()
}

/// Lê a linha de `trecho`. `depois` é o passo que veio em seguida, no mesmo
/// quadro: é ele que diz em que caso um `escolha` entrou.
pub(crate) fn ler(p: &Projeto, trecho: Span, m: &Montagem, depois: Option<Span>) -> Leitura {
    let mut l = Leitura {
        comparacoes: m.comparacoes,
        dos_dados: m.dos_dados.clone(),
        ..Leitura::default()
    };
    let Some(modulo) = p.modulos.iter().rfind(|x| x.base <= trecho.inicio) else {
        return l;
    };
    let e_a = |s: Span| s.inicio == trecho.inicio && s.fim == trecho.fim;
    // uma função do aluno com o nome de uma pronta é uma chamada como as outras
    let mut do_aluno = std::collections::HashSet::new();
    percorrer(&modulo.arvore.instrucoes, &mut |no| {
        if let No::Instr(Instr {
            tipo: InstrK::Funcao(f),
            ..
        }) = no
        {
            do_aluno.extend(f.nome.as_ref().map(|d| d.nome.clone()));
        }
    });
    let mut leitor = Leitor {
        m,
        l: &mut l,
        do_aluno: &do_aluno,
        parou: None,
    };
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
            let mut leitor = Leitor {
                m,
                l: &mut l,
                do_aluno: &do_aluno,
                parou: None,
            };
            leitor.valor(Papel::Retorna, e);
        }
    }
    l
}

struct Leitor<'a, 'm> {
    m: &'a Montagem<'m>,
    l: &'a mut Leitura,
    do_aluno: &'a std::collections::HashSet<String>,
    /// Quantas perguntas havia quando o `e` ou o `ou` deixou um lado de fora.
    parou: Option<usize>,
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
        self.inteira(e);
    }

    /// Uma condição inteira. Em `(a ou b) e c`, o que o `ou` pulou não é o
    /// fim dela: `c` ainda foi olhado.
    fn inteira(&mut self, e: &Expr) {
        self.parou = None;
        self.perguntar(e, false, None);
        self.l.pulou = self.parou == Some(self.l.perguntas.len());
    }

    fn valor(&mut self, papel: Papel, e: &Expr) {
        self.l.papel = papel;
        if papel != Papel::Chama {
            self.l.deu = self.m.valor(e).map(String::from);
        }
        let (dentro, _) = sem_nao(e);
        if matches!(dentro.tipo, ExprK::Logica(..) | ExprK::Comparacao(..)) {
            self.l.vale = self.m.valor(e).and_then(logico);
            self.inteira(e);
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
                    self.parou = Some(self.l.perguntas.len());
                }
            }
            ExprK::Comparacao(a, cadeia) => {
                // `0 <= i < n` são duas comparações ligadas por `e`
                let mut esq = &**a;
                let mut junta = junta;
                for (op, dir, s) in cadeia {
                    let Some(v) = self.m.anotado(*s).and_then(logico) else {
                        self.parou = Some(self.l.perguntas.len());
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
                Some(o) if !o.valor.starts_with(['"', '`', '\'']) => {
                    self.escolhas(e);
                    self.l.contas.push(o);
                }
                _ => {
                    self.recolher(a);
                    self.recolher(b);
                }
            },
            ExprK::Ternario(c, a, b) => {
                self.l.vale = self.m.valor(c).and_then(logico);
                self.inteira(c);
                self.recolher(a);
                self.recolher(b);
            }
            ExprK::Chamada { funcao, args } if self.pronta(funcao, args).is_some() => {
                self.escolhas(e);
                self.l.contas.extend(self.operando(e));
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
            ExprK::Novo { args, .. } => args.iter().for_each(|a| self.recolher(&a.valor)),
            ExprK::Vetor(xs) | ExprK::Tupla(xs) => xs.iter().for_each(|x| self.recolher(x)),
            ExprK::Unaria(_, x) | ExprK::Desembrulhar(x) => self.recolher(x),
            ExprK::Coalescencia(a, b) => {
                self.recolher(a);
                self.recolher(b);
            }
            _ => {}
        }
    }

    /// As perguntas de cada `se c { a } senao { b }` de dentro de uma conta.
    fn escolhas(&mut self, e: &Expr) {
        if let ExprK::Ternario(c, a, b) = &e.tipo {
            self.inteira(c);
            self.escolhas(a);
            self.escolhas(b);
            return;
        }
        let mut dentro = Vec::new();
        crate::lsp::refatorar::filhos(e, &mut dentro);
        for x in dentro {
            if !matches!(x.tipo, ExprK::Lambda(_)) && self.m.valor(x).is_some() {
                self.escolhas(x);
            }
        }
    }

    /// `maximo(a, b)`: o nome da função pronta e o que ela recebeu.
    fn pronta(
        &self,
        funcao: &Expr,
        args: &[gandr_sintaxe::ast::Arg],
    ) -> Option<(String, Vec<Operando>)> {
        let ExprK::Nome(nome) = &funcao.tipo else {
            return None;
        };
        let simples = sem_acento(nome);
        if !PRONTAS.contains(&simples.as_str()) || self.do_aluno.contains(nome) {
            return None;
        }
        let args: Option<Vec<_>> = args.iter().map(|a| self.operando(&a.valor)).collect();
        let args = args.filter(|xs| {
            !xs.is_empty()
                && xs.iter().all(|x| {
                    x.valor
                        .starts_with(|c: char| c == '-' || c.is_ascii_digit())
                })
        })?;
        Some((simples, args))
    }

    fn operando(&self, e: &Expr) -> Option<Operando> {
        // do `se c { a } senao { b }` só um lado foi calculado: é ele que entra na conta
        if let ExprK::Ternario(_, a, b) = &e.tipo {
            return self.operando(a).or_else(|| self.operando(b));
        }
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
        let pronta = match &e.tipo {
            ExprK::Chamada { funcao, args } => self.pronta(funcao, args),
            _ => None,
        };
        let mut dentro = Vec::new();
        match &e.tipo {
            ExprK::Indice(_, i) => {
                let mut i = &**i;
                while let ExprK::Unaria(_, x) = &i.tipo {
                    i = x;
                }
                if matches!(
                    i.tipo,
                    ExprK::Binaria(OpBin::Resto | OpBin::Div | OpBin::DivInt, ..)
                ) {
                    dentro.extend(self.operando(i));
                }
            }
            ExprK::Unaria(_, x) => dentro.extend(
                self.operando(x)
                    .filter(|o| o.conta.is_some() || o.pronta.is_some()),
            ),
            _ => {}
        }
        Some(Operando {
            com: self.m.com_indices(e).filter(|c| *c != texto),
            texto,
            valor,
            conta,
            pronta,
            dentro,
        })
    }
}

/// As funções sem nome que o programa guardou: o corpo delas e as variáveis de fora que cada uma lembra.
pub fn funcoes_json(
    p: &Projeto,
    r: &Retrato,
    corpos: &mut HashMap<(u32, u32), Option<String>>,
) -> Option<Json> {
    if r.funcoes.is_empty() {
        return None;
    }
    let mut j = Json::objeto();
    let mut ids: Vec<_> = r.funcoes.iter().collect();
    ids.sort_by_key(|(id, _)| **id);
    for (id, f) in ids {
        // (sem caixa: ela só está rodando, e nada a guarda)
        if !matches!(r.caixa(*id), None | Some(Caixa::Funcao(_)))
            || matches!(r.caixa(*id), Some(Caixa::Funcao(n)) if &**n != "anônima")
        {
            continue;
        }
        let guarda = f
            .guarda
            .iter()
            .map(|(n, v)| Json::Lista(vec![Json::from(&**n), visto_json(v)]));
        let mut uma = Json::objeto().com("guarda", Json::Lista(guarda.collect()));
        let corpo = corpos
            .entry((f.onde.inicio, f.onde.fim))
            .or_insert_with(|| corpo_da_funcao(p, f.onde));
        if let Some(c) = corpo {
            uma.inserir("codigo", c.as_str());
        }
        j.inserir(&id.to_string(), uma);
    }
    Some(j)
}

/// `x => x + n`, do código em volta de um trecho do corpo dela.
fn corpo_da_funcao(p: &Projeto, onde: Span) -> Option<String> {
    let m = p.modulos.iter().rfind(|m| m.base <= onde.inicio)?;
    let mut achada: Option<Span> = None;
    percorrer(&m.arvore.instrucoes, &mut |no| {
        if let No::Expr(e) = no {
            let dentro = e.span.inicio <= onde.inicio && onde.fim <= e.span.fim;
            if dentro && matches!(e.tipo, ExprK::Lambda(_)) {
                achada = Some(e.span);
            }
        }
    });
    let s = achada?;
    let t = m
        .fonte
        .texto
        .get((s.inicio - m.base) as usize..(s.fim - m.base) as usize)?;
    // `funcao(x) { retorna x * 2; }` é o mesmo que `x => x * 2`
    let (antes, corpo) = match t.strip_prefix("funcao").or(t.strip_prefix("função")) {
        Some(resto) => {
            let (antes, corpo) = resto.split_once('{')?;
            let corpo = corpo.trim_end().strip_suffix('}')?.trim();
            let so = corpo
                .strip_prefix("retorna ")
                .and_then(|c| c.strip_suffix(';'))
                .filter(|c| !c.contains([';', '{']));
            (
                antes,
                so.map_or_else(|| format!("{{ {corpo} }}"), String::from),
            )
        }
        None => {
            let (antes, corpo) = t.split_once("=>")?;
            (antes, corpo.to_string())
        }
    };
    // os tipos dos parâmetros ficam no código: aqui interessa a conta
    let dentro = antes.trim().trim_start_matches('(').split(')').next()?;
    let nomes: Vec<&str> = dentro
        .split(',')
        .map(|n| n.split(':').next().unwrap_or("").trim())
        .filter(|n| !n.is_empty())
        .collect();
    let corpo = corpo.split_whitespace().collect::<Vec<_>>().join(" ");
    let recebe = match nomes[..] {
        [um] => um.to_string(),
        _ => format!("({})", nomes.join(", ")),
    };
    Some(format!("{recebe} => {corpo}"))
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
    let lista = |xs: &[Operando]| Json::Lista(xs.iter().map(operando_json).collect());
    if let Some((nome, args)) = &o.pronta {
        j.inserir("pronta", nome.as_str());
        j.inserir("args", lista(args));
    }
    if !o.dentro.is_empty() {
        j.inserir("dentro", lista(&o.dentro));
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
        if !self.dos_dados.is_empty() {
            let mut d = Json::objeto();
            for (tipo, n) in &self.dos_dados {
                d.inserir(tipo, *n);
            }
            j.inserir("dosDados", d);
        }
        if let Some(v) = &self.deu {
            j.inserir("deu", v.as_str());
        }
        if let Some((o, nome)) = &self.caso {
            j.inserir("olhado", operando_json(o));
            j.inserir("caso", nome.as_str());
        }
    }
}
