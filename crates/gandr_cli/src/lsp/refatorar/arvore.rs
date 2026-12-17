//! Caminhada pela árvore com a pilha dos ancestrais de cada nó.

use gandr_diagnosticos::Span;
use gandr_sintaxe::ast::*;

/// Um nó da árvore.
#[derive(Clone, Copy)]
pub enum No<'a> {
    I(&'a Instr),
    E(&'a Expr),
    B(&'a Bloco),
    F(&'a Funcao),
    C(&'a Classe),
}

impl No<'_> {
    pub fn span(&self) -> Span {
        match self {
            No::I(i) => i.span,
            No::E(e) => e.span,
            No::B(b) => b.span,
            No::F(f) => f.span,
            No::C(c) => c.span,
        }
    }
}

/// Visita cada nó, de fora para dentro, com a pilha `[raiz, ..., nó]`.
pub fn visitar<'a>(instrucoes: &'a [Instr], f: &mut dyn FnMut(&[No<'a>])) {
    let mut v = Visita {
        pilha: Vec::new(),
        f,
    };
    v.instrs(instrucoes);
}

struct Visita<'a, 'f> {
    pilha: Vec<No<'a>>,
    f: &'f mut dyn FnMut(&[No<'a>]),
}

impl<'a> Visita<'a, '_> {
    fn entrar(&mut self, n: No<'a>) {
        self.pilha.push(n);
        (self.f)(&self.pilha);
    }

    fn sair(&mut self) {
        self.pilha.pop();
    }

    fn instrs(&mut self, v: &'a [Instr]) {
        for i in v {
            self.instr(i);
        }
    }

    fn bloco(&mut self, b: &'a Bloco) {
        self.entrar(No::B(b));
        self.instrs(&b.instrucoes);
        self.sair();
    }

    fn funcao(&mut self, fu: &'a Funcao) {
        self.entrar(No::F(fu));
        for p in &fu.params {
            if let Some(e) = &p.padrao {
                self.expr(e);
            }
        }
        match &fu.corpo {
            CorpoFuncao::Bloco(b) => self.bloco(b),
            CorpoFuncao::Expr(e) => self.expr(e),
        }
        self.sair();
    }

    fn opt(&mut self, e: &'a Option<Expr>) {
        if let Some(e) = e {
            self.expr(e);
        }
    }

    fn instr(&mut self, i: &'a Instr) {
        self.entrar(No::I(i));
        match &i.tipo {
            InstrK::Var { valor, .. } => self.opt(valor),
            InstrK::Funcao(fu) => self.funcao(fu),
            InstrK::Expr(e) | InstrK::Falhar(e) => self.expr(e),
            InstrK::Atribuicao { alvo, valor, .. } => {
                self.expr(alvo);
                self.expr(valor);
            }
            InstrK::Incremento { alvo, .. } => self.expr(alvo),
            InstrK::Se { cond, entao, senao } => {
                self.expr(cond);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.instr(s);
                }
            }
            InstrK::Enquanto { cond, corpo, .. } => {
                self.expr(cond);
                self.bloco(corpo);
            }
            InstrK::Fazer { cond, corpo, .. } | InstrK::Repita { cond, corpo, .. } => {
                self.bloco(corpo);
                self.expr(cond);
            }
            InstrK::ParaNumerico {
                inicio,
                fim,
                passo,
                corpo,
                ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                self.opt(passo);
                self.bloco(corpo);
            }
            InstrK::ParaCada {
                iteravel, corpo, ..
            } => {
                self.expr(iteravel);
                self.bloco(corpo);
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                ..
            } => {
                if let Some(x) = inicio {
                    self.instr(x);
                }
                self.opt(cond);
                if let Some(x) = passo {
                    self.instr(x);
                }
                self.bloco(corpo);
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                self.expr(valor);
                for c in casos {
                    for p in &c.padroes {
                        match p {
                            PadraoCaso::Valor(e) => self.expr(e),
                            PadraoCaso::Intervalo { inicio, fim, .. } => {
                                self.expr(inicio);
                                self.expr(fim);
                            }
                            _ => {}
                        }
                    }
                    self.opt(&c.guarda);
                    self.bloco(&c.corpo);
                }
                if let Some(b) = padrao {
                    self.bloco(b);
                }
            }
            InstrK::Retorna(e) => self.opt(e),
            InstrK::SustarValor { valor, .. } => self.expr(valor),
            InstrK::Assercao { cond, mensagem } => {
                self.expr(cond);
                self.opt(mensagem);
            }
            InstrK::Bloco(b) => self.bloco(b),
            InstrK::Classe(c) => {
                self.entrar(No::C(c));
                for m in &c.membros {
                    match &m.k {
                        MembroK::Campo { valor, .. } => self.opt(valor),
                        MembroK::Metodo { funcao, .. } => self.funcao(funcao),
                    }
                }
                self.sair();
            }
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => {
                self.bloco(corpo);
                for p in pegues {
                    if let Some(f) = &p.filtro {
                        self.expr(f);
                    }
                    self.bloco(&p.corpo);
                }
                for b in [senao, finalmente].into_iter().flatten() {
                    self.bloco(b);
                }
            }
            InstrK::Tendo { valor, corpo, .. } => {
                self.expr(valor);
                self.bloco(corpo);
            }
            InstrK::Exportar(d) => self.instr(d),
            InstrK::SeVar {
                valor,
                entao,
                senao,
                ..
            } => {
                self.expr(valor);
                self.bloco(entao);
                if let Some(s) = senao {
                    self.instr(s);
                }
            }
            InstrK::EnquantoVar { valor, corpo, .. } => {
                self.expr(valor);
                self.bloco(corpo);
            }
            _ => {}
        }
        self.sair();
    }

    fn expr(&mut self, e: &'a Expr) {
        self.entrar(No::E(e));
        match &e.tipo {
            ExprK::Interpolacao(partes) => {
                for p in partes {
                    if let ParteInterp::Expr { expr, .. } = p {
                        self.expr(expr);
                    }
                }
            }
            ExprK::Vetor(xs) | ExprK::Tupla(xs) | ExprK::Conjunto(xs) => {
                for x in xs {
                    self.expr(x);
                }
            }
            ExprK::Dicionario(pares) => {
                for (k, v) in pares {
                    self.expr(k);
                    self.expr(v);
                }
            }
            ExprK::Unaria(_, x)
            | ExprK::CampoTupla(x, _)
            | ExprK::Desembrulhar(x)
            | ExprK::TipoDe(x)
            | ExprK::Eh { valor: x, .. }
            | ExprK::ImportarDinamico(x)
            | ExprK::Tarefa(x)
            | ExprK::Aguardar(x) => self.expr(x),
            ExprK::Binaria(_, a, b)
            | ExprK::Logica(_, a, b)
            | ExprK::Coalescencia(a, b)
            | ExprK::Indice(a, b)
            | ExprK::Seguro {
                objeto: a,
                corpo: b,
            } => {
                self.expr(a);
                self.expr(b);
            }
            ExprK::Intervalo {
                inicio, fim, passo, ..
            } => {
                self.expr(inicio);
                self.expr(fim);
                if let Some(p) = passo {
                    self.expr(p);
                }
            }
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => {
                self.expr(objeto);
                for x in [inicio, fim, passo].into_iter().flatten() {
                    self.expr(x);
                }
            }
            ExprK::Comparacao(a, resto) => {
                self.expr(a);
                for (_, x, _) in resto {
                    self.expr(x);
                }
            }
            ExprK::Ternario(a, b, c) => {
                self.expr(a);
                self.expr(b);
                self.expr(c);
            }
            ExprK::Chamada { funcao, args } => {
                self.expr(funcao);
                for a in args {
                    self.expr(&a.valor);
                }
            }
            ExprK::Novo { args, .. } => {
                for a in args {
                    self.expr(&a.valor);
                }
            }
            ExprK::Membro { objeto, .. } => self.expr(objeto),
            ExprK::Lambda(fu) => self.funcao(fu),
            ExprK::Compreensao(c) => {
                for cl in &c.clausulas {
                    match cl {
                        Clausula::Para { iteravel, .. } => self.expr(iteravel),
                        Clausula::Se(x) => self.expr(x),
                    }
                }
                self.expr(&c.elemento);
                self.opt(&c.valor);
            }
            ExprK::Laco { laco, senao } => {
                self.instr(laco);
                if let Some(s) = senao {
                    self.expr(s);
                }
            }
            _ => {}
        }
        self.sair();
    }
}

/// Índice, na pilha, da instrução que é item de um bloco (ou do topo): a
/// mais de dentro que contém o último nó.
pub fn instrucao_de_bloco(pilha: &[No]) -> Option<usize> {
    (0..pilha.len())
        .rev()
        .find(|&k| matches!(pilha[k], No::I(_)) && (k == 0 || matches!(pilha[k - 1], No::B(_))))
}

/// A lista de instruções que contém a instrução `k` da pilha (o bloco pai ou o topo).
pub fn lista_de<'a>(pilha: &[No<'a>], k: usize, topo: &'a [Instr]) -> &'a [Instr] {
    if k == 0 {
        topo
    } else if let No::B(b) = pilha[k - 1] {
        &b.instrucoes
    } else {
        &[]
    }
}
