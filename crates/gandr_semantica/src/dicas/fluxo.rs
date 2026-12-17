//! Uso de uma variável antes de ela receber valor (E2069), por análise de fluxo.
//!
//! Só vale para variáveis declaradas sem valor cujo tipo não tem valor padrão
//! (objetos, funções, conjuntos): lidas antes de uma atribuição, elas valem
//! `nulo` e o programa quebra na execução. Os tipos com padrão (`inteiro`,
//! `texto`, vetores...) continuam com a dica D0002.
//!
//! O estado em cada ponto é o conjunto de variáveis com certeza atribuídas;
//! `None` marca um ponto aonde a execução não chega (depois de `retorna`).

use super::*;

type Estado = Option<HashSet<Chave>>;

/// Erros de uso antes da atribuição no programa inteiro.
pub(crate) fn antes_de_atribuir(programa: &Programa, a: &Analise) -> Vec<Diagnostico> {
    let mut f = Fluxo {
        a,
        candidatas: HashMap::new(),
        avisadas: HashSet::new(),
        saida: Vec::new(),
        saidas: Vec::new(),
    };
    f.corpo(&programa.instrucoes);
    f.saida
}

/// O tipo deixa a variável com um valor que pode ser usado antes da primeira atribuição?
fn tem_padrao(t: &Tipo) -> bool {
    !matches!(
        t,
        Tipo::Objeto(_)
            | Tipo::Classe(_)
            | Tipo::Funcao(..)
            | Tipo::Conjunto(_)
            | Tipo::Generico(..)
    )
}

/// Funções, métodos e funções anônimas declarados diretamente no bloco.
fn funcoes_de(b: &[Instr]) -> Vec<Rc<Funcao>> {
    let mut fs = Vec::new();
    cada_instr(b, &mut |i| {
        match &i.tipo {
            InstrK::Funcao(f) => fs.push(f.clone()),
            InstrK::Classe(c) => {
                for m in &c.membros {
                    if let MembroK::Metodo { funcao, .. } = &m.k {
                        fs.push(funcao.clone());
                    }
                }
            }
            _ => {}
        }
        for e in partes(i).0 {
            cada_expr(e, false, &mut |x| {
                if let ExprK::Lambda(f) = &x.tipo {
                    fs.push(f.clone());
                }
            });
        }
    });
    fs
}

fn juntar(a: Estado, b: Estado) -> Estado {
    match (a, b) {
        (None, x) | (x, None) => x,
        (Some(x), Some(y)) => Some(x.intersection(&y).copied().collect()),
    }
}

struct Fluxo<'a> {
    a: &'a Analise,
    /// Variáveis acompanhadas: nome e onde foram declaradas.
    candidatas: HashMap<Chave, (String, Span)>,
    avisadas: HashSet<Chave>,
    saida: Vec<Diagnostico>,
    /// Um por laço aberto: o estado nos `sustar` dele (`None`: nenhum ainda).
    saidas: Vec<Option<Estado>>,
}

impl Fluxo<'_> {
    /// Analisa um corpo e, depois, cada função declarada dentro dele.
    fn corpo(&mut self, b: &[Instr]) {
        self.candidatas.clear();
        let excluir = nomes_em_funcoes_internas(b);
        self.seq(b, Some(HashSet::new()), &excluir);
        for f in funcoes_de(b) {
            self.corpo(corpo(&f));
        }
    }

    fn chave_decl(&self, d: &Decl) -> Chave {
        match self.a.globais_decl.get(&d.id) {
            Some(g) => Chave::Global(*g),
            None => Chave::Local(d.id),
        }
    }

    fn chave_nome(&self, e: &Expr) -> Option<Chave> {
        match self.a.refs.get(&e.id)? {
            Ref::Local(id) => Some(Chave::Local(*id)),
            Ref::Global(g) => Some(Chave::Global(*g)),
            Ref::Nativa(_) => None,
        }
    }

    fn atribuir(&self, alvo: &Expr, st: &mut Estado) {
        if let (Some(k), Some(s)) = (self.chave_nome(alvo), st.as_mut()) {
            s.insert(k);
        }
    }

    /// Confere as leituras de uma expressão (sem entrar em funções anônimas).
    fn ler(&mut self, e: &Expr, st: &Estado) {
        let Some(s) = st else {
            return;
        };
        let mut nomes = Vec::new();
        cada_expr(e, false, &mut |x| {
            if let ExprK::Nome(_) = &x.tipo {
                nomes.push((x.id, x.span));
            }
        });
        for (id, span) in nomes {
            let k = match self.a.refs.get(&id) {
                Some(Ref::Local(d)) => Chave::Local(*d),
                Some(Ref::Global(g)) => Chave::Global(*g),
                _ => continue,
            };
            let Some((nome, decl)) = self.candidatas.get(&k).cloned() else {
                continue;
            };
            if s.contains(&k) || !self.avisadas.insert(k) {
                continue;
            }
            self.saida.push(
                Diagnostico::erro("E2069", format!("`{nome}` é usada antes de receber um valor"))
                    .em(span, "usada aqui")
                    .tambem(decl, "declarada sem valor")
                    .explicando(format!(
                        "o tipo de `{nome}` não tem valor padrão; até a primeira atribuição ela vale nulo, e o programa pararia aqui"
                    ))
                    .sugerindo(format!(
                        "dê um valor na declaração (`var {nome} = ...`) ou atribua antes de usar em todos os caminhos"
                    )),
            );
        }
    }

    /// Corpo de um laço: o estado no fim e o estado nos `sustar` dele.
    fn laco(
        &mut self,
        b: &Bloco,
        st: Estado,
        excluir: &HashSet<String>,
    ) -> (Estado, Option<Estado>) {
        self.saidas.push(None);
        let fim = self.bloco(b, st, excluir);
        let sustar = self.saidas.pop().flatten();
        (fim, sustar)
    }

    fn bloco(&mut self, b: &Bloco, st: Estado, excluir: &HashSet<String>) -> Estado {
        self.seq(&b.instrucoes, st, excluir)
    }

    fn seq(&mut self, b: &[Instr], mut st: Estado, excluir: &HashSet<String>) -> Estado {
        for i in b {
            st = self.instr(i, st, excluir);
        }
        st
    }

    fn instr(&mut self, i: &Instr, st: Estado, excluir: &HashSet<String>) -> Estado {
        let mut st = st;
        match &i.tipo {
            InstrK::Var {
                alvo: Alvo::Nome(d),
                valor: None,
                ..
            } => {
                let sem_padrao = self.a.tipos_decl.get(&d.id).is_some_and(|t| !tem_padrao(t));
                if sem_padrao && !excluir.contains(&d.nome) {
                    let k = self.chave_decl(d);
                    self.candidatas.insert(k, (d.nome.clone(), d.span));
                    if let Some(s) = st.as_mut() {
                        s.remove(&k);
                    }
                }
                st
            }
            InstrK::Atribuicao {
                alvo,
                op: None,
                valor,
                ..
            } if matches!(alvo.tipo, ExprK::Nome(_)) => {
                self.ler(valor, &st);
                self.atribuir(alvo, &mut st);
                st
            }
            InstrK::Se { cond, entao, senao } => {
                self.ler(cond, &st);
                let a = self.bloco(entao, st.clone(), excluir);
                let b = match senao {
                    Some(s) => self.instr(s, st, excluir),
                    None => st,
                };
                juntar(a, b)
            }
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => {
                self.ler(valor, &st);
                let mut es = Vec::new();
                padrao.expressoes(&mut es);
                for e in es {
                    self.ler(e, &st);
                }
                let a = self.bloco(entao, st.clone(), excluir);
                let b = match senao {
                    Some(s) => self.instr(s, st, excluir),
                    None => st,
                };
                juntar(a, b)
            }
            InstrK::Enquanto { cond, corpo, .. } => {
                self.ler(cond, &st);
                let (_, sustar) = self.laco(corpo, st.clone(), excluir);
                // `enquanto verdadeiro` só sai por `sustar`: vale o estado neles
                if matches!(cond.tipo, ExprK::Logico(true)) {
                    sustar.unwrap_or(None)
                } else {
                    st
                }
            }
            InstrK::Fazer { corpo, cond, .. } | InstrK::Repita { corpo, cond, .. } => {
                // o corpo roda pelo menos uma vez
                let (fim, sustar) = self.laco(corpo, st, excluir);
                self.ler(cond, &fim);
                match sustar {
                    Some(s) => juntar(fim, s),
                    None => fim,
                }
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                ..
            } => {
                if let Some(x) = inicio {
                    st = self.instr(x, st, excluir);
                }
                if let Some(c) = cond {
                    self.ler(c, &st);
                }
                let (fim, _) = self.laco(corpo, st.clone(), excluir);
                if let Some(x) = passo {
                    self.instr(x, fim, excluir);
                }
                st
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                self.ler(valor, &st);
                let mut r: Estado = None;
                for c in casos {
                    let mut es = Vec::new();
                    for p in &c.padroes {
                        match p {
                            PadraoCaso::Valor(e) => es.push(e),
                            PadraoCaso::Intervalo { inicio, fim, .. } => {
                                es.push(inicio);
                                es.push(fim);
                            }
                            PadraoCaso::Variante { .. } => {}
                            PadraoCaso::Completo(p) => p.expressoes(&mut es),
                        }
                    }
                    es.extend(c.guarda.iter());
                    for e in es {
                        self.ler(e, &st);
                    }
                    let fim = self.bloco(&c.corpo, st.clone(), excluir);
                    r = juntar_caso(r, fim);
                }
                let fim = match padrao {
                    Some(p) => self.bloco(p, st.clone(), excluir),
                    None => st,
                };
                juntar_caso(r, fim)
            }
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => {
                let mut ok = self.bloco(corpo, st.clone(), excluir);
                if let Some(s) = senao {
                    ok = self.bloco(s, ok, excluir);
                }
                // o erro pode acontecer antes de qualquer atribuição do `tente`
                let mut r = ok;
                for p in pegues {
                    if let Some(f) = &p.filtro {
                        self.ler(f, &st);
                    }
                    let fim = self.bloco(&p.corpo, st.clone(), excluir);
                    r = juntar_caso(r, fim);
                }
                match finalmente {
                    Some(f) => {
                        self.bloco(f, st, excluir);
                        self.bloco(f, r, excluir)
                    }
                    None => r,
                }
            }
            InstrK::Retorna(e) => {
                if let Some(e) = e {
                    self.ler(e, &st);
                }
                None
            }
            InstrK::Falhar(e) => {
                self.ler(e, &st);
                None
            }
            InstrK::Sustar(None) => {
                if let Some(top) = self.saidas.last_mut() {
                    *top = Some(match top.take() {
                        Some(x) => juntar(x, st),
                        None => st,
                    });
                }
                None
            }
            InstrK::Sustar(_) | InstrK::Continua(_) => None,
            InstrK::Bloco(b) => self.bloco(b, st, excluir),
            InstrK::ParaNumerico {
                inicio,
                fim,
                passo,
                corpo,
                ..
            } => {
                self.ler(inicio, &st);
                self.ler(fim, &st);
                if let Some(p) = passo {
                    self.ler(p, &st);
                }
                self.laco(corpo, st.clone(), excluir);
                st
            }
            InstrK::ParaCada {
                iteravel, corpo, ..
            } => {
                self.ler(iteravel, &st);
                self.laco(corpo, st.clone(), excluir);
                st
            }
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                ..
            } => {
                self.ler(valor, &st);
                let mut es = Vec::new();
                padrao.expressoes(&mut es);
                for e in es {
                    self.ler(e, &st);
                }
                self.laco(corpo, st.clone(), excluir);
                st
            }
            InstrK::Exportar(x) => self.instr(x, st, excluir),
            InstrK::Funcao(_) | InstrK::Classe(_) => st,
            _ => {
                // demais instruções: as leituras contam; o que os blocos internos
                // atribuem não vale depois (eles podem não rodar)
                let (es, bs) = partes(i);
                for e in es {
                    self.ler(e, &st);
                }
                for b in bs {
                    self.seq(b, st.clone(), excluir);
                }
                st
            }
        }
    }
}

/// Junta os fins dos ramos de um `escolha` ou de um `tente`; `None` (nenhum ramo
/// visto ainda, ou ramo que não termina) não restringe.
fn juntar_caso(a: Estado, b: Estado) -> Estado {
    juntar(a, b)
}
