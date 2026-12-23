//! A ordem das contas. O Gandr calcula os operandos e os argumentos da
//! esquerda para a direita; no C a ordem é livre, e o gcc costuma ir da
//! direita para a esquerda: `Compra(leia.real(), leia.inteiro())` leria a
//! entrada trocada. Quando a ordem muda o resultado, os valores vão antes
//! para variáveis: `(valor1 = gd_leia_real(...), Compra(valor1, gd_leia_inteiro(...)))`.
//! Contas que não dependem da ordem (`fib(n - 1) + fib(n - 2)`) ficam como estão.

use super::*;
use gandr_semantica::{METODOS, NATIVAS};

/// O que calcular uma expressão faz além de dar o valor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Efeito {
    /// Lê a entrada, escreve ou sorteia.
    mundo: bool,
    /// Muda uma variável global, um campo ou uma posição de vetor.
    altera: bool,
    /// Lê uma variável global, um campo ou uma posição de vetor.
    le: bool,
}

impl Efeito {
    const TUDO: Efeito = Efeito {
        mundo: true,
        altera: true,
        le: true,
    };

    pub(crate) fn altera(self) -> bool {
        self.altera
    }

    pub(crate) fn puro(self) -> bool {
        self == Efeito::default()
    }

    fn com(self, o: Efeito) -> Efeito {
        Efeito {
            mundo: self.mundo || o.mundo,
            altera: self.altera || o.altera,
            le: self.le || o.le,
        }
    }

    /// Trocar a ordem dos dois pode mudar o resultado.
    fn depende(self, o: Efeito) -> bool {
        (self.mundo && o.mundo) || (self.altera && (o.altera || o.le)) || (self.le && o.altera)
    }
}

/// Um valor já traduzido, com o tipo dele em C.
pub(crate) struct Operando {
    pub(crate) x: String,
    pub(crate) tipo: String,
    pub(crate) efeito: Efeito,
}

impl Gerador<'_> {
    /// O efeito de cada função e método do programa, até nada mais mudar.
    pub(crate) fn medir_efeitos(&mut self) {
        let mut todas: Vec<(Rc<Funcao>, bool)> = self
            .funcoes
            .values()
            .map(|f| (f.funcao.clone(), false))
            .collect();
        for c in self.classes.values() {
            todas.extend(
                c.funcoes()
                    .map(|(chave, f)| (f, chave.starts_with("construtor"))),
            );
        }
        loop {
            let mut mudou = false;
            for (f, construtor) in &todas {
                let novo = match &f.corpo {
                    CorpoFuncao::Expr(e) => self.efeito(e),
                    CorpoFuncao::Bloco(b) => self.efeito_do_bloco(b, *construtor),
                };
                if self.efeitos.get(&f.id) != Some(&novo) {
                    self.efeitos.insert(f.id, novo);
                    mudou = true;
                }
            }
            if !mudou {
                return;
            }
        }
    }

    fn efeito_do_bloco(&self, b: &Bloco, construtor: bool) -> Efeito {
        b.instrucoes.iter().fold(Efeito::default(), |s, i| {
            s.com(self.efeito_da_instrucao(i, construtor))
        })
    }

    fn efeito_da_instrucao(&self, i: &Instr, construtor: bool) -> Efeito {
        let bloco = |b: &Bloco| self.efeito_do_bloco(b, construtor);
        let ex = |e: &Expr| self.efeito(e);
        let nada = Efeito::default();
        match &i.tipo {
            InstrK::Var { valor, .. } => valor.as_ref().map_or(nada, ex),
            InstrK::Expr(e) => ex(e),
            InstrK::Atribuicao { alvo, valor, .. } => {
                self.efeito_do_alvo(alvo, construtor).com(ex(valor))
            }
            InstrK::Incremento { alvo, .. } => self.efeito_do_alvo(alvo, construtor),
            InstrK::Se { cond, entao, senao } => {
                let s = senao
                    .as_ref()
                    .map_or(nada, |s| self.efeito_da_instrucao(s, construtor));
                ex(cond).com(bloco(entao)).com(s)
            }
            InstrK::Enquanto { cond, corpo, .. }
            | InstrK::Fazer { cond, corpo, .. }
            | InstrK::Repita { cond, corpo, .. } => ex(cond).com(bloco(corpo)),
            InstrK::ParaNumerico {
                inicio,
                fim,
                passo,
                corpo,
                ..
            } => {
                let p = passo.as_ref().map_or(nada, ex);
                ex(inicio).com(ex(fim)).com(p).com(bloco(corpo))
            }
            InstrK::ParaCada {
                iteravel, corpo, ..
            } => ex(iteravel)
                .com(bloco(corpo))
                .com(Efeito { le: true, ..nada }),
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                ..
            } => {
                let de = |i: &Option<Box<Instr>>| {
                    i.as_ref()
                        .map_or(nada, |i| self.efeito_da_instrucao(i, construtor))
                };
                de(inicio)
                    .com(de(passo))
                    .com(cond.as_ref().map_or(nada, ex))
                    .com(bloco(corpo))
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                let mut s = ex(valor).com(padrao.as_ref().map_or(nada, bloco));
                for c in casos {
                    s = s
                        .com(bloco(&c.corpo))
                        .com(c.guarda.as_ref().map_or(nada, ex));
                }
                s
            }
            InstrK::Retorna(e) => e.as_ref().map_or(nada, ex),
            InstrK::Assercao { cond, .. } => ex(cond),
            InstrK::Bloco(b) => bloco(b),
            InstrK::Falhar(_) | InstrK::Sustar(_) | InstrK::Continua(_) => nada,
            _ => Efeito::TUDO,
        }
    }

    fn efeito_do_alvo(&self, alvo: &Expr, construtor: bool) -> Efeito {
        match &alvo.tipo {
            ExprK::Nome(_) => match self.a.refs.get(&alvo.id) {
                Some(Ref::Local(_)) => Efeito::default(),
                _ => Efeito {
                    altera: true,
                    ..Efeito::default()
                },
            },
            // o construtor arma um objeto que ninguém viu ainda
            ExprK::Membro { objeto, .. }
                if construtor && matches!(&objeto.tipo, ExprK::Nome(n) if n == "isto") =>
            {
                Efeito::default()
            }
            ExprK::Indice(o, i) => self.efeito(o).com(self.efeito(i)).com(Efeito {
                altera: true,
                ..Efeito::default()
            }),
            _ => Efeito::TUDO,
        }
    }

    /// O efeito dos métodos que respondem por `chave`, em qualquer classe.
    fn efeito_do_metodo(&self, chave: &str) -> Efeito {
        let mut s = Efeito::default();
        for c in self.classes.values() {
            for (k, f) in c.funcoes() {
                if k == chave {
                    s = s.com(self.efeitos.get(&f.id).copied().unwrap_or_default());
                }
            }
        }
        s
    }

    pub(crate) fn efeito(&self, e: &Expr) -> Efeito {
        let nada = Efeito::default();
        let le = Efeito { le: true, ..nada };
        let todos = |xs: &[Expr]| xs.iter().fold(nada, |s, x| s.com(self.efeito(x)));
        match &e.tipo {
            ExprK::Inteiro(_)
            | ExprK::Real(_)
            | ExprK::Texto(_)
            | ExprK::Caractere(_)
            | ExprK::Logico(_)
            | ExprK::Nulo => nada,
            ExprK::Nome(_) => match self.a.refs.get(&e.id) {
                Some(Ref::Global(_)) => le,
                _ => nada,
            },
            ExprK::Interpolacao(ps) => ps.iter().fold(nada, |s, p| match p {
                ParteInterp::Expr { expr, .. } => s.com(self.efeito(expr)),
                ParteInterp::Texto(_) => s,
            }),
            ExprK::Vetor(xs) => todos(xs),
            ExprK::Unaria(_, x) | ExprK::TipoDe(x) | ExprK::Desembrulhar(x) => self.efeito(x),
            ExprK::Eh { valor, .. } => self.efeito(valor),
            ExprK::Binaria(_, x, y) | ExprK::Logica(_, x, y) | ExprK::Coalescencia(x, y) => {
                self.efeito(x).com(self.efeito(y))
            }
            ExprK::Comparacao(x, r) => r
                .iter()
                .fold(self.efeito(x), |s, (_, y, _)| s.com(self.efeito(y))),
            ExprK::Ternario(c, x, y) => self.efeito(c).com(self.efeito(x)).com(self.efeito(y)),
            ExprK::Indice(o, i) => self.efeito(o).com(self.efeito(i)).com(le),
            ExprK::Membro { objeto, nome, .. } => match self.a.refs.get(&e.id) {
                Some(_) => nada,
                None => self
                    .efeito(objeto)
                    .com(le)
                    .com(self.efeito_do_metodo(&format!("obter {nome}"))),
            },
            ExprK::Novo { args, .. } => {
                let chave = self.a.sobrecargas.get(&e.id).map_or("construtor", |s| s);
                self.efeito_dos_args(args).com(self.efeito_do_metodo(chave))
            }
            ExprK::Chamada { funcao, args } => {
                let s = self.efeito_dos_args(args);
                if let Some(&m) = self.a.metodos.get(&e.id) {
                    let muda = matches!(
                        METODOS[m as usize].nome,
                        "adicionar" | "removerUltimo" | "trocar"
                    );
                    let o = match &funcao.tipo {
                        ExprK::Membro { objeto, .. } => self.efeito(objeto),
                        _ => nada,
                    };
                    return s.com(o).com(Efeito {
                        altera: muda,
                        le: true,
                        mundo: false,
                    });
                }
                match (self.a.refs.get(&funcao.id), &funcao.tipo) {
                    (Some(Ref::Nativa(i)), _) => {
                        let n = NATIVAS[*i as usize].nome;
                        let mundo = ["leia", "escreva", "aleatorio"]
                            .iter()
                            .any(|p| n.starts_with(p));
                        s.com(Efeito { mundo, ..le })
                    }
                    (Some(Ref::Global(g)), _) => match self.funcoes.get(g) {
                        Some(f) => {
                            s.com(self.efeitos.get(&f.funcao.id).copied().unwrap_or_default())
                        }
                        None => Efeito::TUDO,
                    },
                    (None, ExprK::Membro { objeto, nome, .. }) => {
                        let chave = self.a.sobrecargas.get(&e.id).unwrap_or(nome);
                        s.com(self.efeito(objeto)).com(self.efeito_do_metodo(chave))
                    }
                    (_, ExprK::Super { nome, .. }) => {
                        let chave = self.a.sobrecargas.get(&e.id).unwrap_or(nome);
                        s.com(self.efeito_do_metodo(chave))
                    }
                    _ => Efeito::TUDO,
                }
            }
            _ => Efeito::TUDO,
        }
    }

    fn efeito_dos_args(&self, args: &[Arg]) -> Efeito {
        args.iter()
            .fold(Efeito::default(), |s, a| s.com(self.efeito(&a.valor)))
    }

    /// Um operando a partir da expressão do Gandr e do C dela.
    pub(crate) fn operando(&mut self, e: &Expr, x: String, tipo: &Tipo) -> Operando {
        let efeito = self.efeito(e);
        let tipo = if efeito.puro() {
            String::new() // nunca vai para uma variável
        } else {
            self.tipo_c(tipo, e.span)
        };
        Operando { x, tipo, efeito }
    }

    /// Os valores na ordem do Gandr: o começo que os calcula antes (vazio
    /// quando a ordem não importa) e o que usar no lugar de cada um.
    pub(crate) fn ordenar(&mut self, ops: Vec<Operando>) -> (String, Vec<String>) {
        let n = ops.len();
        // um valor que depende de outro mais adiante é calculado antes dele
        let mut antes = vec![false; n];
        for i in (0..n).rev() {
            antes[i] = (i + 1..n).any(|j| ops[i].efeito.depende(ops[j].efeito));
        }
        let mut comeco = String::new();
        let mut v = Vec::new();
        for (o, antes) in ops.into_iter().zip(antes) {
            if antes {
                let t = self.temporario("valor");
                self.declaracoes
                    .push_str(&format!("    {} {t};\n", junto(&o.tipo)));
                comeco.push_str(&format!("{t} = {}, ", o.x));
                v.push(t);
            } else {
                v.push(o.x);
            }
        }
        (comeco, v)
    }

    /// `(valor1 = ..., f(valor1, ...))`, ou só a chamada.
    pub(crate) fn depois_de(comeco: &str, x: String) -> String {
        if comeco.is_empty() {
            x
        } else {
            format!("({comeco}{x})")
        }
    }

    /// O corpo pronto, com as variáveis de [`Gerador::ordenar`] no alto.
    pub(crate) fn corpo_pronto(&mut self) -> String {
        let mut s = std::mem::take(&mut self.declaracoes);
        s.push_str(&std::mem::take(&mut self.saida));
        s
    }
}
