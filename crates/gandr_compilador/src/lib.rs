//! Compilador do Gandr: transforma a árvore sintática, já verificada, em
//! bytecode para a máquina virtual de pilha.
//!
//! Decisões que vêm prontas do verificador (`Analise`): a que cada nome se
//! refere, quais variáveis são capturadas por funções internas, a ordem dos
//! argumentos de cada chamada, o método escolhido e onde inteiro vira real.

use gandr_bytecode::{Captura, Constante, Op, Proto, Txt, ESPALHADA};
use gandr_diagnosticos::Span;
use gandr_semantica::{externo, Analise, Conversao, FonteArg, Ref, Tipo, NATIVAS};
use gandr_sintaxe::ast::*;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

mod compreensao;
mod desestruturacao;
mod laco_valor;
mod padroes;
mod paralelo;
mod poo;
use poo::Fin;

struct Laco {
    rotulo: Option<String>,
    continuas: Vec<usize>,
    sustars: Vec<usize>,
    /// Trechos protegidos (`tente`, `tendo`) já abertos quando o laço começou.
    protecoes: usize,
}

struct EstadoFuncao {
    proto: Proto,
    slots: HashMap<Id, u16>,
    capturas: Vec<(Id, Captura)>,
    lacos: Vec<Laco>,
    pre_criadas: HashSet<Id>,
    protecoes: Vec<Fin>,
    /// Posições locais declaradas e ainda no escopo (para `Proto::vida`).
    abertos: Vec<u16>,
    lacos_valor: Vec<laco_valor::LacoValor>,
    /// Corpo de `paralelo para cada` (com o rótulo do laço, se houver): o
    /// `continua` do laço volta da função e o `sustar` volta com `[valor]`.
    paralelo: Option<Option<String>>,
}

impl EstadoFuncao {
    fn novo(nome: &str) -> Self {
        EstadoFuncao {
            proto: Proto {
                nome: Txt::from(nome),
                ..Default::default()
            },
            slots: HashMap::new(),
            capturas: Vec::new(),
            lacos: Vec::new(),
            pre_criadas: HashSet::new(),
            protecoes: Vec::new(),
            abertos: Vec::new(),
            lacos_valor: Vec::new(),
            paralelo: None,
        }
    }
}

pub struct Compilador<'a> {
    a: &'a Analise,
    funcs: Vec<EstadoFuncao>,
    /// No REPL, o valor da última expressão é devolvido para ser mostrado.
    devolver_ultima: bool,
    /// Declaração do `isto` de cada método sendo compilado.
    isto: Vec<Option<Id>>,
    /// Global da classe cujo corpo está sendo compilado.
    classe_atual: Option<u32>,
    /// Posição local que guarda o objeto de cada `?.` aberto.
    alvos: Vec<u16>,
}

/// Compila um programa. `devolver_ultima`: o REPL quer o valor da última
/// expressão.
pub fn compilar(programa: &Programa, analise: &Analise, devolver_ultima: bool) -> Rc<Proto> {
    let mut c = Compilador {
        a: analise,
        funcs: vec![EstadoFuncao::novo("principal")],
        devolver_ultima,
        isto: Vec::new(),
        classe_atual: None,
        alvos: Vec::new(),
    };
    c.topo(&programa.instrucoes);
    let f = c.funcs.pop().unwrap();
    Rc::new(c.fechar(f))
}

impl<'a> Compilador<'a> {
    fn f(&mut self) -> &mut EstadoFuncao {
        self.funcs.last_mut().unwrap()
    }

    fn emitir(&mut self, op: Op, span: Span) -> usize {
        self.f().proto.emitir(op, span)
    }

    fn aqui(&mut self) -> usize {
        self.f().proto.aqui()
    }

    fn remendar(&mut self, pos: usize) {
        let d = self.aqui();
        self.f().proto.remendar(pos, d);
    }

    fn constante(&mut self, c: Constante, span: Span) {
        let i = self.f().proto.constante(c);
        self.emitir(Op::Const(i), span);
    }

    fn novo_slot(&mut self, nome: &str) -> u16 {
        let p = &mut self.f().proto;
        let s = p.nlocais;
        p.nlocais += 1;
        p.nomes_locais.push(Txt::from(nome));
        p.vida.push((u32::MAX, u32::MAX));
        s
    }

    /// A próxima instrução emitida começa uma linha do programa (rastreio,
    /// depurador e cobertura param nela).
    fn marcar(&mut self, span: Span) {
        self.f().proto.proxima_marca = Some(span);
    }

    /// A variável da posição passa a existir a partir daqui.
    fn nascer(&mut self, s: u16) {
        let aqui = self.aqui() as u32;
        let f = self.f();
        if let Some(v) = f.proto.vida.get_mut(s as usize) {
            if v.0 == u32::MAX {
                v.0 = aqui;
                f.abertos.push(s);
            }
        }
    }

    /// Fecha o escopo das variáveis declaradas depois de `marca`.
    fn morrer_desde(&mut self, marca: usize) {
        let aqui = self.aqui() as u32;
        let f = self.f();
        for s in f.abertos.split_off(marca.min(f.abertos.len())) {
            if let Some(v) = f.proto.vida.get_mut(s as usize) {
                v.1 = aqui;
            }
        }
    }

    fn slot_de(&mut self, d: &Decl) -> u16 {
        if let Some(s) = self.f().slots.get(&d.id) {
            return *s;
        }
        let s = self.novo_slot(&d.nome);
        self.f().slots.insert(d.id, s);
        s
    }

    fn fechar(&mut self, mut f: EstadoFuncao) -> Proto {
        let fim = f.proto.codigo.len() as u32;
        for s in f.abertos.drain(..) {
            if let Some(v) = f.proto.vida.get_mut(s as usize) {
                v.1 = fim;
            }
        }
        f.proto.proxima_marca = None;
        f.proto.capturas = f.capturas.iter().map(|(_, c)| *c).collect();
        f.proto.classe = self.classe_atual;
        f.proto
    }

    fn capturada(&self, id: Id) -> bool {
        self.a.capturadas.contains(&id)
    }

    // ----- nomes ---------------------------------------------------------------

    /// Índice da captura de `decl` na função de nível `nivel` (criando a
    /// cadeia de capturas pelas funções intermediárias).
    fn resolver_captura(&mut self, nivel: usize, decl: Id) -> Option<u16> {
        if nivel == 0 {
            return None;
        }
        if let Some(i) = self.funcs[nivel]
            .capturas
            .iter()
            .position(|(d, _)| *d == decl)
        {
            return Some(i as u16);
        }
        let cap = if let Some(s) = self.funcs[nivel - 1].slots.get(&decl) {
            Captura {
                local: true,
                indice: *s,
            }
        } else {
            let i = self.resolver_captura(nivel - 1, decl)?;
            Captura {
                local: false,
                indice: i,
            }
        };
        self.funcs[nivel].capturas.push((decl, cap));
        Some(self.funcs[nivel].capturas.len() as u16 - 1)
    }

    fn carregar_local(&mut self, decl: Id, span: Span) {
        if let Some(s) = self.f().slots.get(&decl).copied() {
            let op = if self.capturada(decl) {
                Op::CarregaCelula(s)
            } else {
                Op::CarregaLocal(s)
            };
            self.emitir(op, span);
            return;
        }
        let nivel = self.funcs.len() - 1;
        match self.resolver_captura(nivel, decl) {
            Some(i) => {
                self.emitir(Op::CarregaCaptura(i), span);
            }
            None => {
                self.emitir(Op::Nulo, span);
            }
        }
    }

    fn guardar_local(&mut self, decl: Id, span: Span) {
        if let Some(s) = self.f().slots.get(&decl).copied() {
            let op = if self.capturada(decl) {
                Op::GuardaCelula(s)
            } else {
                Op::GuardaLocal(s)
            };
            self.emitir(op, span);
            return;
        }
        let nivel = self.funcs.len() - 1;
        if let Some(i) = self.resolver_captura(nivel, decl) {
            self.emitir(Op::GuardaCaptura(i), span);
        } else {
            self.emitir(Op::Pop, span);
        }
    }

    /// Guarda o valor do topo numa variável que está sendo declarada.
    fn declarar(&mut self, d: &Decl, nova_celula: bool) {
        if let Some(g) = self.a.globais_decl.get(&d.id) {
            self.emitir(Op::GuardaGlobal(*g), d.span);
            return;
        }
        let s = self.slot_de(d);
        if self.capturada(d.id) {
            if nova_celula && !self.f().pre_criadas.contains(&d.id) {
                self.emitir(Op::NovaCelula(s), d.span);
            }
            self.emitir(Op::GuardaCelula(s), d.span);
        } else {
            self.emitir(Op::GuardaLocal(s), d.span);
        }
        self.nascer(s);
    }

    fn declarar_alvo(&mut self, alvo: &Alvo, nova_celula: bool) {
        match alvo {
            Alvo::Nome(d) => self.declarar(d, nova_celula),
            Alvo::Tupla(itens, span) => {
                let t = self.novo_slot("(tupla)");
                self.emitir(Op::GuardaLocal(t), *span);
                for (i, a) in itens.iter().enumerate() {
                    self.emitir(Op::CarregaLocal(t), a.span());
                    self.emitir(Op::CampoTupla(i as u32), a.span());
                    self.declarar_alvo(a, nova_celula);
                }
            }
            Alvo::Vetor { itens, resto, span } => {
                self.desestruturar_vetor(itens, resto.as_ref(), *span, nova_celula)
            }
            Alvo::Registro(campos, span) => self.desestruturar_registro(campos, *span, nova_celula),
        }
    }

    // ----- blocos e instruções -------------------------------------------------------

    fn topo(&mut self, instrs: &[Instr]) {
        self.preparar_bloco(instrs);
        self.definir_classes(instrs);
        let n = instrs.len();
        for (i, ins) in instrs.iter().enumerate() {
            if self.devolver_ultima && i + 1 == n {
                if let InstrK::Expr(e) = &ins.tipo {
                    let vazio = matches!(self.a.tipos.get(&e.id), Some(Tipo::Vazio));
                    if !vazio {
                        self.expr(e);
                        self.emitir(Op::Retorna, e.span);
                        return;
                    }
                }
            }
            self.instrucao(ins);
        }
        self.emitir(Op::RetornaNulo, Span::default());
    }

    /// Cria as células das variáveis capturadas e as funções do bloco antes
    /// das instruções (funções podem ser chamadas antes de onde aparecem).
    fn preparar_bloco(&mut self, instrs: &[Instr]) {
        let mut decls = Vec::new();
        coletar_decls(instrs, &mut decls);
        for d in decls {
            if self.capturada(d.id) && !self.a.globais_decl.contains_key(&d.id) {
                let s = self.slot_de(d);
                self.emitir(Op::NovaCelula(s), d.span);
                self.f().pre_criadas.insert(d.id);
            }
        }
        for ins in instrs {
            let ins = match &ins.tipo {
                InstrK::Exportar(dentro) => dentro,
                _ => ins,
            };
            if let InstrK::Funcao(f) = &ins.tipo {
                self.funcao(f);
                let d = f.nome.as_ref().unwrap();
                self.declarar(d, false);
            }
            if let InstrK::Externo(e) = &ins.tipo {
                for f in &e.funcoes {
                    self.funcao_externa(f, &e.biblioteca);
                    let d = f.nome.as_ref().unwrap();
                    self.declarar(d, false);
                }
            }
        }
    }

    fn bloco(&mut self, b: &Bloco) {
        let marca = self.f().abertos.len();
        self.preparar_bloco(&b.instrucoes);
        for i in &b.instrucoes {
            self.instrucao(i);
        }
        self.morrer_desde(marca);
    }

    fn valor_inicial(&mut self, t: &Tipo, span: Span) {
        match t {
            Tipo::Inteiro => self.constante(Constante::Inteiro(0), span),
            Tipo::Real => self.constante(Constante::Real(0.0), span),
            Tipo::Texto => self.constante(Constante::Texto(Txt::from("")), span),
            Tipo::Caractere => self.constante(Constante::Caractere(' '), span),
            Tipo::Logico => {
                self.emitir(Op::Falso, span);
            }
            Tipo::Vetor(_) => {
                self.emitir(Op::NovoVetor(0), span);
            }
            Tipo::Dicionario(..) => {
                self.emitir(Op::NovoDicionario(0), span);
            }
            Tipo::Tupla(v) => {
                for t in v {
                    self.valor_inicial(t, span);
                }
                self.emitir(Op::NovaTupla(v.len() as u32), span);
            }
            _ => {
                self.emitir(Op::Nulo, span);
            }
        }
    }

    fn instrucao(&mut self, i: &Instr) {
        // `var a, b = 1, 2` chega como um bloco sem escopo próprio
        let declara = match &i.tipo {
            InstrK::Var { .. } | InstrK::Importar(_) | InstrK::Exportar(_) => true,
            InstrK::Bloco(b) => b.span == Span::new(0, 0),
            _ => false,
        };
        if !matches!(
            i.tipo,
            InstrK::Funcao(_)
                | InstrK::Classe(_)
                | InstrK::Importar(_)
                | InstrK::Exportar(_)
                | InstrK::Bloco(_)
                | InstrK::ApelidoTipo { .. }
                | InstrK::Invalida
        ) {
            self.marcar(i.span);
        }
        let marca = self.f().abertos.len();
        self.instrucao_interna(i);
        if !declara {
            self.morrer_desde(marca);
        }
    }

    fn instrucao_interna(&mut self, i: &Instr) {
        let span = i.span;
        match &i.tipo {
            InstrK::Var { alvo, valor, .. } => {
                match valor {
                    Some(v) => self.expr(v),
                    None => {
                        let t = match alvo {
                            Alvo::Nome(d) => self
                                .a
                                .tipos_decl
                                .get(&d.id)
                                .cloned()
                                .unwrap_or(Tipo::Qualquer),
                            Alvo::Tupla(..) | Alvo::Vetor { .. } | Alvo::Registro(..) => {
                                Tipo::Qualquer
                            }
                        };
                        self.valor_inicial(&t, span);
                    }
                }
                self.declarar_alvo(alvo, true);
            }
            InstrK::Funcao(_) => {} // já criada em preparar_bloco
            InstrK::Expr(e) => {
                self.expr(e);
                self.emitir(Op::Pop, span);
            }
            InstrK::Atribuicao {
                alvo, op, valor, ..
            } => self.atribuicao(alvo, *op, valor),
            InstrK::Incremento { alvo, delta } => {
                let um = Expr {
                    id: Id::MAX,
                    tipo: ExprK::Inteiro(delta.abs()),
                    span: alvo.span,
                };
                let op = if *delta > 0 { OpBin::Soma } else { OpBin::Sub };
                self.atribuicao(alvo, Some(op), &um);
            }
            InstrK::Se { cond, entao, senao } => {
                self.expr(cond);
                let pf = self.emitir(Op::PuloSeFalso(0), cond.span);
                self.bloco(entao);
                match senao {
                    Some(s) => {
                        let pfim = self.emitir(Op::Pulo(0), span);
                        self.remendar(pf);
                        self.instrucao(s);
                        self.remendar(pfim);
                    }
                    None => self.remendar(pf),
                }
            }
            InstrK::SeVar {
                padrao,
                valor,
                entao,
                senao,
            } => self.se_var(padrao, valor, entao, senao.as_deref()),
            InstrK::EnquantoVar {
                padrao,
                valor,
                corpo,
                rotulo,
            } => self.enquanto_var(padrao, valor, corpo, rotulo, span),
            InstrK::Modulo(_) => {}
            InstrK::Enquanto {
                cond,
                corpo,
                rotulo,
            } => {
                let inicio = self.aqui();
                self.expr(cond);
                let pf = self.emitir(Op::PuloSeFalso(0), cond.span);
                self.abrir_laco(rotulo);
                self.bloco(corpo);
                self.emitir(Op::Pulo(inicio as u32), span);
                self.remendar(pf);
                self.fechar_laco(inicio);
            }
            InstrK::Fazer {
                corpo,
                cond,
                rotulo,
            } => {
                let inicio = self.aqui();
                self.abrir_laco(rotulo);
                self.bloco(corpo);
                let teste = self.aqui();
                self.marcar(cond.span);
                self.expr(cond);
                self.emitir(Op::PuloSeVerdadeiro(inicio as u32), cond.span);
                self.fechar_laco(teste);
            }
            InstrK::Repita {
                corpo,
                cond,
                rotulo,
            } => {
                let inicio = self.aqui();
                self.abrir_laco(rotulo);
                self.bloco(corpo);
                let teste = self.aqui();
                self.marcar(cond.span);
                self.expr(cond);
                self.emitir(Op::PuloSeFalso(inicio as u32), cond.span);
                self.fechar_laco(teste);
            }
            InstrK::ParaNumerico {
                var,
                inicio,
                fim,
                passo,
                corpo,
                rotulo,
            } => {
                let c = self.novo_slot("(contador)");
                self.novo_slot("(fim)");
                self.novo_slot("(passo)");
                self.expr(inicio);
                self.emitir(Op::GuardaLocal(c), inicio.span);
                self.expr(fim);
                self.emitir(Op::GuardaLocal(c + 1), fim.span);
                match passo {
                    Some(p) => self.expr(p),
                    None => self.constante(Constante::Inteiro(1), span),
                }
                self.emitir(Op::GuardaLocal(c + 2), span);
                self.emitir(Op::ParaInicio(c, 0), span);
                let laco = self.aqui();
                self.marcar(span);
                let pfim = self.emitir(Op::ParaTesta(c, 0), span);
                self.emitir(Op::CarregaLocal(c), var.span);
                self.declarar(var, true);
                self.abrir_laco(rotulo);
                self.bloco(corpo);
                let incr = self.aqui();
                self.emitir(Op::ParaIncr(c), span);
                self.emitir(Op::Pulo(laco as u32), span);
                self.remendar(pfim);
                self.fechar_laco(incr);
            }
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                rotulo,
                paralelo: true,
            } => self.para_cada_paralelo(alvo, iteravel, corpo, rotulo.as_ref(), span),
            InstrK::ParaCada {
                alvo,
                iteravel,
                corpo,
                rotulo,
                ..
            } => {
                let it = self.novo_slot("(iterador)");
                self.iteravel(alvo, iteravel);
                self.emitir(Op::IterInicio(it), iteravel.span);
                let laco = self.aqui();
                self.marcar(span);
                let pfim = self.emitir(Op::IterProximo(it, 0), span);
                self.declarar_alvo(alvo, true);
                self.abrir_laco(rotulo);
                self.bloco(corpo);
                self.emitir(Op::Pulo(laco as u32), span);
                self.remendar(pfim);
                self.fechar_laco(laco);
            }
            InstrK::ParaC {
                inicio,
                cond,
                passo,
                corpo,
                rotulo,
            } => {
                if let Some(i) = inicio {
                    self.instrucao(i);
                }
                let laco = self.aqui();
                let pf = cond.as_ref().map(|c| {
                    self.marcar(c.span);
                    self.expr(c);
                    self.emitir(Op::PuloSeFalso(0), c.span)
                });
                self.abrir_laco(rotulo);
                self.bloco(corpo);
                let cont = self.aqui();
                if let Some(p) = passo {
                    self.instrucao(p);
                }
                self.emitir(Op::Pulo(laco as u32), span);
                if let Some(pf) = pf {
                    self.remendar(pf);
                }
                self.fechar_laco(cont);
            }
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } if self.escolha_completa(casos) => self.escolha_geral(valor, casos, padrao.as_ref()),
            InstrK::Escolha {
                valor,
                casos,
                padrao,
            } => {
                let t = self.novo_slot("(escolha)");
                self.expr(valor);
                self.emitir(Op::GuardaLocal(t), valor.span);
                let mut fins = Vec::new();
                for c in casos {
                    let mut para_corpo = Vec::new();
                    for p in &c.padroes {
                        if let Some(vi) = self.variante_do_padrao(p) {
                            self.emitir(Op::CarregaLocal(t), c.span);
                            self.emitir(Op::TestaVariante(vi as u16), c.span);
                            para_corpo.push(self.emitir(Op::PuloSeVerdadeiro(0), c.span));
                            continue;
                        }
                        match p {
                            PadraoCaso::Valor(e) => {
                                self.emitir(Op::CarregaLocal(t), e.span);
                                self.expr(e);
                                self.emitir(Op::Igual, e.span);
                            }
                            PadraoCaso::Variante { .. } | PadraoCaso::Completo(_) => {
                                self.emitir(Op::Falso, c.span);
                            }
                            PadraoCaso::Intervalo {
                                inicio,
                                fim,
                                inclusivo,
                            } => {
                                self.emitir(Op::CarregaLocal(t), inicio.span);
                                self.expr(inicio);
                                self.expr(fim);
                                self.emitir(
                                    if *inclusivo {
                                        Op::EntreInclusivo
                                    } else {
                                        Op::EntreExclusivo
                                    },
                                    inicio.span.juntar(fim.span),
                                );
                            }
                        }
                        para_corpo.push(self.emitir(Op::PuloSeVerdadeiro(0), c.span));
                    }
                    let proximo = self.emitir(Op::Pulo(0), c.span);
                    for p in para_corpo {
                        self.remendar(p);
                    }
                    if let [PadraoCaso::Variante { ligacoes, .. }] = c.padroes.as_slice() {
                        for (k, d) in ligacoes.iter().enumerate() {
                            self.emitir(Op::CarregaLocal(t), d.span);
                            self.emitir(Op::CampoObjeto(k as u16), d.span);
                            self.declarar(d, true);
                        }
                    }
                    self.bloco(&c.corpo);
                    fins.push(self.emitir(Op::Pulo(0), c.span));
                    self.remendar(proximo);
                }
                if let Some(p) = padrao {
                    self.bloco(p);
                }
                for f in fins {
                    self.remendar(f);
                }
            }
            InstrK::Retorna(v) => {
                let protegido = !self.f().protecoes.is_empty();
                match v {
                    Some(v) if protegido => {
                        self.expr(v);
                        let t = self.novo_slot("(retorno)");
                        self.emitir(Op::GuardaLocal(t), span);
                        self.desfazer_protecoes(0, span);
                        self.emitir(Op::CarregaLocal(t), span);
                        self.emitir(Op::Retorna, span);
                    }
                    Some(v) => {
                        self.expr(v);
                        self.emitir(Op::Retorna, span);
                    }
                    None => {
                        self.desfazer_protecoes(0, span);
                        self.emitir(Op::RetornaNulo, span);
                    }
                }
            }
            InstrK::Produzir(v) => {
                self.expr(v);
                self.emitir(Op::Produzir, span);
            }
            InstrK::SustarValor { valor, rotulo } if self.mira_paralelo(rotulo.as_ref()) => {
                self.expr(valor);
                self.emitir(Op::NovoVetor(1), span);
                self.sair_do_paralelo(span);
            }
            InstrK::Sustar(r) if self.mira_paralelo(r.as_ref()) => {
                self.emitir(Op::Nulo, span);
                self.emitir(Op::NovoVetor(1), span);
                self.sair_do_paralelo(span);
            }
            InstrK::Continua(r) if self.mira_paralelo(r.as_ref()) => {
                self.desfazer_protecoes(0, span);
                self.emitir(Op::RetornaNulo, span);
            }
            InstrK::SustarValor { valor, rotulo } => {
                self.sustar_valor(valor, rotulo.as_ref(), span);
            }
            InstrK::Sustar(r) if self.sustar_laco_valor(r.as_ref(), span) => {}
            InstrK::Sustar(r) | InstrK::Continua(r) => {
                let eh_sustar = matches!(i.tipo, InstrK::Sustar(_));
                let f = self.f();
                let idx_laco = match r {
                    Some(r) => f
                        .lacos
                        .iter()
                        .rposition(|l| l.rotulo.as_deref() == Some(r.nome.as_str())),
                    None => f.lacos.len().checked_sub(1),
                };
                if let Some(il) = idx_laco {
                    let ate = self.f().lacos[il].protecoes;
                    self.desfazer_protecoes(ate, span);
                }
                let pos = self.emitir(Op::Pulo(0), span);
                let f = self.f();
                let idx = match r {
                    Some(r) => f
                        .lacos
                        .iter()
                        .rposition(|l| l.rotulo.as_deref() == Some(r.nome.as_str())),
                    None => f.lacos.len().checked_sub(1),
                };
                if let Some(idx) = idx {
                    if eh_sustar {
                        f.lacos[idx].sustars.push(pos);
                    } else {
                        f.lacos[idx].continuas.push(pos);
                    }
                }
            }
            InstrK::Assercao { cond, mensagem } => {
                self.expr(cond);
                if let Some(m) = mensagem {
                    self.expr(m);
                }
                self.emitir(Op::Assercao(mensagem.is_some()), span);
            }
            InstrK::Bloco(b) => {
                if b.span == Span::new(0, 0) {
                    for i in &b.instrucoes {
                        self.instrucao(i);
                    }
                } else {
                    self.bloco(b);
                }
            }
            InstrK::Classe(_) | InstrK::Importar(_) => {}
            InstrK::Exportar(dentro) => match &dentro.tipo {
                InstrK::Funcao(_) | InstrK::Classe(_) => {}
                _ => self.instrucao(dentro),
            },
            InstrK::Tente {
                corpo,
                pegues,
                senao,
                finalmente,
            } => self.instr_tente(corpo, pegues, senao.as_ref(), finalmente.as_ref(), span),
            InstrK::Falhar(e) => {
                self.expr(e);
                self.emitir(Op::Falhar, span);
            }
            InstrK::Tendo { valor, decl, corpo } => self.instr_tendo(valor, decl, corpo, span),
            InstrK::Invalida => {}
            InstrK::ApelidoTipo { .. } => {}
            InstrK::Externo(e) => self.carregar_externo(e, span),
        }
    }

    fn abrir_laco(&mut self, rotulo: &Option<Rotulo>) {
        let protecoes = self.f().protecoes.len();
        self.f().lacos.push(Laco {
            rotulo: rotulo.as_ref().map(|r| r.nome.clone()),
            continuas: Vec::new(),
            sustars: Vec::new(),
            protecoes,
        });
    }

    fn fechar_laco(&mut self, alvo_continua: usize) {
        let l = self.f().lacos.pop().unwrap();
        let fim = self.aqui();
        for p in l.continuas {
            self.f().proto.remendar(p, alvo_continua);
        }
        for p in l.sustars {
            self.f().proto.remendar(p, fim);
        }
    }

    /// `v[i], v[j] = v[j], v[i]` num vetor: conta como uma troca (`medir`).
    fn eh_troca_de_vetor(&self, alvos: &[Expr], valor: &Expr) -> bool {
        let ExprK::Tupla(valores) = &valor.tipo else {
            return false;
        };
        let ([a, b], [x, y]) = (alvos, valores.as_slice()) else {
            return false;
        };
        let (ExprK::Indice(va, ia), ExprK::Indice(vb, ib)) = (&a.tipo, &b.tipo) else {
            return false;
        };
        let eh_vetor = matches!(
            self.a.tipos.get(&va.id),
            Some(Tipo::Vetor(_)) | Some(Tipo::Qualquer) | None
        );
        eh_vetor
            && va.mesma_forma(vb)
            && !ia.mesma_forma(ib)
            && x.mesma_forma(b)
            && y.mesma_forma(a)
    }

    fn atribuicao(&mut self, alvo: &Expr, op: Option<OpBin>, valor: &Expr) {
        match &alvo.tipo {
            ExprK::Tupla(alvos) => {
                let troca = self.eh_troca_de_vetor(alvos, valor);
                // avalia todos os valores antes de atribuir (a, b = b, a troca)
                self.expr(valor);
                let tmp = self.novo_slot("(tupla)");
                self.emitir(Op::GuardaLocal(tmp), valor.span);
                for (i, a) in alvos.iter().enumerate() {
                    match &a.tipo {
                        ExprK::Indice(c, ix) => {
                            self.expr(c);
                            self.expr(ix);
                            self.emitir(Op::CarregaLocal(tmp), a.span);
                            self.emitir(Op::CampoTupla(i as u32), a.span);
                            self.conferir_alvo(a);
                            self.emitir(Op::GuardaIndice, a.span);
                        }
                        ExprK::Membro { objeto, nome, .. } if !self.a.refs.contains_key(&a.id) => {
                            self.expr(objeto);
                            self.emitir(Op::CarregaLocal(tmp), a.span);
                            self.emitir(Op::CampoTupla(i as u32), a.span);
                            self.conferir_alvo(a);
                            self.guarda_nome(nome, a.span);
                        }
                        _ => {
                            self.emitir(Op::CarregaLocal(tmp), a.span);
                            self.emitir(Op::CampoTupla(i as u32), a.span);
                            self.conferir_alvo(a);
                            match self.a.refs.get(&a.id) {
                                Some(Ref::Local(d)) => self.guardar_local(*d, a.span),
                                Some(Ref::Global(g)) => {
                                    self.emitir(Op::GuardaGlobal(*g), a.span);
                                }
                                _ => {
                                    self.emitir(Op::Pop, a.span);
                                }
                            }
                        }
                    }
                }
                if troca {
                    self.emitir(Op::ContaTroca, alvo.span);
                }
            }
            ExprK::Indice(c, i) => {
                self.expr(c);
                self.expr(i);
                if let Some(op) = op {
                    self.emitir(Op::Dup2, alvo.span);
                    self.emitir(Op::Indice, alvo.span);
                    self.operar_composto(op, valor);
                } else {
                    self.expr(valor);
                }
                self.conferir_alvo(alvo);
                self.emitir(Op::GuardaIndice, alvo.span);
            }
            ExprK::Membro { objeto, nome, .. } => {
                self.atribuir_membro(objeto, nome, alvo, op, valor)
            }
            _ => {
                if let Some(op) = op {
                    self.expr(alvo);
                    self.operar_composto(op, valor);
                } else {
                    self.expr(valor);
                }
                self.conferir_alvo(alvo);
                match self.a.refs.get(&alvo.id) {
                    Some(Ref::Local(d)) => self.guardar_local(*d, alvo.span),
                    Some(Ref::Global(g)) => {
                        self.emitir(Op::GuardaGlobal(*g), alvo.span);
                    }
                    _ => {
                        self.emitir(Op::Pop, alvo.span);
                    }
                }
            }
        }
    }

    /// Com o valor atual do alvo no topo, calcula o novo valor de `alvo op= valor`.
    /// Em `??=`, o valor só é calculado se o atual for nulo.
    pub(crate) fn operar_composto(&mut self, op: OpBin, valor: &Expr) {
        if op == OpBin::Coalescencia {
            let p = self.emitir(Op::PuloSeNaoNulo(0), valor.span);
            self.expr(valor);
            self.remendar(p);
        } else {
            self.expr(valor);
            self.emitir(op_bin(op), valor.span);
        }
    }

    // ----- funções ---------------------------------------------------------------

    fn funcao(&mut self, f: &Funcao) {
        let nome = f
            .nome
            .as_ref()
            .map(|d| d.nome.as_str())
            .unwrap_or("anônima");
        let mut est = EstadoFuncao::novo(nome);
        est.proto.aridade = f.params.len() as u16;
        est.proto.obrigatorios = f
            .params
            .iter()
            .take_while(|p| p.padrao.is_none() && !p.variadico)
            .count() as u16;
        est.proto.variadico = f.params.last().is_some_and(|p| p.variadico);
        for (i, p) in f.params.iter().take(64).enumerate() {
            let real = match self.a.tipos_decl.get(&p.decl.id) {
                Some(Tipo::Vetor(t)) if p.variadico => **t == Tipo::Real,
                t => t.is_some_and(eh_real),
            };
            est.proto.reais |= u64::from(real) << i;
        }
        self.funcs.push(est);
        if gandr_semantica::dicas::tem_produzir(f) {
            self.emitir(Op::Gerador, f.span);
        }
        for p in &f.params {
            let s = self.slot_de(&p.decl);
            self.nascer(s);
        }
        for p in &f.params {
            if let Some(padrao) = &p.padrao {
                let s = self.slot_de(&p.decl);
                let pulo = self.emitir(Op::SePadrao(s, 0), padrao.span);
                self.expr(padrao);
                self.emitir(Op::GuardaLocal(s), padrao.span);
                self.remendar(pulo);
            }
        }
        // Parâmetros com tamanho (`b: byte`): o argumento pode vir de
        // qualquer lugar (uma função guardada numa variável, por exemplo),
        // então a conferência fica na entrada da função. Vetores não são
        // percorridos aqui, para a chamada continuar O(1).
        for p in &f.params {
            if let Some(fx) = self.a.faixas_decl.get(&p.decl.id).copied() {
                if fx.largura.confere() && fx.profundidade == 0 && !p.variadico {
                    let s = self.slot_de(&p.decl);
                    self.emitir(Op::CarregaLocal(s), p.decl.span);
                    self.emitir(Op::ConfereFaixa(fx.largura.codigo(), 0), p.decl.span);
                    self.emitir(Op::Pop, p.decl.span);
                }
            }
        }
        for p in &f.params {
            if self.capturada(p.decl.id) {
                let s = self.slot_de(&p.decl);
                self.emitir(Op::EmCelula(s), p.decl.span);
            }
        }
        if let (Some(&g), Some(isto)) = (self.a.super_implicito.get(&f.id), f.params.first()) {
            self.emitir(Op::CarregaGlobal(g), f.span);
            self.carregar_local(isto.decl.id, f.span);
            let nome = self
                .a
                .super_implicito_nome
                .get(&f.id)
                .cloned()
                .unwrap_or_else(|| "construtor".to_string());
            self.chama_super_construtor(&nome, f.span);
        }
        match &f.corpo {
            CorpoFuncao::Bloco(b) => {
                self.bloco(b);
                let fim = Span {
                    inicio: b.span.fim.saturating_sub(1),
                    fim: b.span.fim,
                };
                self.emitir(Op::RetornaNulo, fim);
            }
            CorpoFuncao::Expr(e) => {
                self.marcar(e.span);
                self.expr(e);
                self.emitir(Op::Retorna, e.span);
            }
        }
        let est = self.funcs.pop().unwrap();
        let proto = self.fechar(est);
        let pai = self.f();
        pai.proto.protos.push(Rc::new(proto));
        let idx = pai.proto.protos.len() as u32 - 1;
        self.emitir(Op::Closure(idx), f.span);
        if self.a.memorizar.contains(&f.id) {
            self.emitir(Op::Memorizar, f.span);
        }
    }

    /// Função de um bloco `externo`: um proto que repassa os argumentos para
    /// `(externo chamar)` com a biblioteca, o símbolo e a assinatura em C.
    fn funcao_externa(&mut self, f: &Funcao, biblioteca: &str) {
        let nome = f.nome.as_ref().map(|d| d.nome.as_str()).unwrap_or("");
        let mut est = EstadoFuncao::novo(nome);
        est.proto.aridade = f.params.len() as u16;
        est.proto.obrigatorios = f.params.len() as u16;
        self.funcs.push(est);
        for p in &f.params {
            let s = self.slot_de(&p.decl);
            self.nascer(s);
        }
        let span = f.span;
        self.marcar(span);
        self.emitir(Op::Nativa(externo::indice_chamar()), span);
        self.constante(Constante::Texto(Txt::from(biblioteca)), span);
        self.constante(Constante::Texto(Txt::from(nome)), span);
        let assinatura = externo::assinatura_c(f);
        self.constante(Constante::Texto(Txt::from(assinatura.as_str())), span);
        for p in &f.params {
            let s = self.slot_de(&p.decl);
            self.emitir(Op::CarregaLocal(s), p.decl.span);
        }
        self.emitir(Op::Chama(3 + f.params.len() as u8), span);
        self.emitir(Op::Retorna, span);
        let est = self.funcs.pop().unwrap();
        let proto = self.fechar(est);
        let pai = self.f();
        pai.proto.protos.push(Rc::new(proto));
        let idx = pai.proto.protos.len() as u32 - 1;
        self.emitir(Op::Closure(idx), f.span);
    }

    /// O bloco `externo` no lugar dele: abre a biblioteca e procura os
    /// símbolos agora, para os erros apontarem para a declaração.
    fn carregar_externo(&mut self, e: &Externo, span: Span) {
        self.emitir(Op::Nativa(externo::indice_carregar()), span);
        self.constante(Constante::Texto(Txt::from(e.biblioteca.as_str())), span);
        for f in &e.funcoes {
            let nome = f.nome.as_ref().map(|d| d.nome.as_str()).unwrap_or("");
            self.constante(Constante::Texto(Txt::from(nome)), span);
        }
        self.emitir(Op::NovoVetor(e.funcoes.len() as u32), span);
        self.emitir(Op::Chama(2), span);
        self.emitir(Op::Pop, span);
    }

    fn chama_super_construtor(&mut self, nome: &str, span: Span) {
        let c = self.f().proto.constante(Constante::Texto(Txt::from(nome)));
        self.emitir(Op::ChamaSuper(c, 0), span);
        self.emitir(Op::Pop, span);
    }

    // ----- expressões ------------------------------------------------------------

    fn expr(&mut self, e: &Expr) {
        // inteiro guardado onde se espera inteiroGrande ou decimal
        let exato = if self.a.para_grande.contains(&e.id) {
            Some("inteiroGrande")
        } else if self.a.para_decimal.contains(&e.id) {
            Some("decimal")
        } else {
            None
        };
        if let Some(nome) = exato {
            self.emitir(Op::Nativa(indice_nativa(nome)), e.span);
        }
        self.expr_k(e);
        if exato.is_some() {
            self.emitir(Op::Chama(1), e.span);
        }
        if self.a.para_real.contains(&e.id) {
            self.emitir(Op::ParaReal, e.span);
        } else if let Some((c, _)) = self
            .a
            .conversoes
            .get(&e.id)
            .filter(|(c, _)| falta_converter(c))
        {
            let nome = match &e.tipo {
                ExprK::Nome(n) | ExprK::Membro { nome: n, .. } => n,
                _ => "anônima",
            };
            self.converter(&c.clone(), nome, e.span);
        }
        if let Some(f) = self.a.faixas_valor.get(&e.id).copied() {
            self.emitir(Op::ConfereFaixa(f.largura.codigo(), f.profundidade), e.span);
        }
    }

    /// Troca o valor do topo pelo mesmo valor no tipo do lugar para onde ele vai.
    fn converter(&mut self, c: &Conversao, nome: &str, span: Span) {
        match c {
            Conversao::Real => {
                self.emitir(Op::ParaReal, span);
            }
            Conversao::Grande | Conversao::Decimal => {
                let tmp = self.novo_slot("(valor)");
                self.emitir(Op::GuardaLocal(tmp), span);
                let nativa = match c {
                    Conversao::Grande => "inteiroGrande",
                    _ => "decimal",
                };
                self.emitir(Op::Nativa(indice_nativa(nativa)), span);
                self.emitir(Op::CarregaLocal(tmp), span);
                self.emitir(Op::Chama(1), span);
            }
            Conversao::Opcional(c) => {
                let cheio = self.emitir(Op::PuloSeNaoNulo(0), span);
                self.emitir(Op::Nulo, span);
                let fim = self.emitir(Op::Pulo(0), span);
                self.remendar(cheio);
                self.converter(c, nome, span);
                self.remendar(fim);
            }
            Conversao::Tupla(itens) => {
                let tmp = self.novo_slot("(tupla)");
                self.emitir(Op::GuardaLocal(tmp), span);
                for (i, c) in itens.iter().enumerate() {
                    self.emitir(Op::CarregaLocal(tmp), span);
                    self.emitir(Op::CampoTupla(i as u32), span);
                    if let Some(c) = c {
                        self.converter(c, nome, span);
                    }
                }
                self.emitir(Op::NovaTupla(itens.len() as u32), span);
            }
            Conversao::Funcao(params, retorno) => {
                let tmp = self.novo_slot("(função)");
                self.emitir(Op::GuardaLocal(tmp), span);
                let mut est = EstadoFuncao::novo(nome);
                est.proto.aridade = params.len() as u16;
                est.proto.obrigatorios = params.len() as u16;
                est.proto.capturas = vec![Captura {
                    local: true,
                    indice: tmp,
                }];
                self.funcs.push(est);
                self.emitir(Op::CarregaCaptura(0), span);
                for (i, _) in params.iter().enumerate() {
                    self.novo_slot(&format!("#{i}"));
                }
                for (i, c) in params.iter().enumerate() {
                    self.emitir(Op::CarregaLocal(i as u16), span);
                    if let Some(c) = c.as_ref().filter(|c| **c != Conversao::Real) {
                        self.converter(c, nome, span);
                    }
                }
                self.emitir(Op::Chama(params.len() as u8), span);
                if let Some(c) = retorno {
                    self.converter(c, nome, span);
                }
                self.emitir(Op::Retorna, span);
                let mut est = self.funcs.pop().unwrap();
                let capturas = std::mem::take(&mut est.proto.capturas);
                let mut proto = self.fechar(est);
                proto.capturas = capturas;
                let pai = self.f();
                pai.proto.protos.push(Rc::new(proto));
                let idx = pai.proto.protos.len() as u32 - 1;
                self.emitir(Op::Closure(idx), span);
            }
        }
    }

    /// Confere a faixa do valor no topo da pilha antes de guardá-lo num alvo
    /// com tipo com tamanho (`b += 1`, `b++`, `a, b = ...`).
    fn conferir_alvo(&mut self, alvo: &Expr) {
        if let Some(f) = self.a.faixas_alvo.get(&alvo.id).copied() {
            self.emitir(
                Op::ConfereFaixa(f.largura.codigo(), f.profundidade),
                alvo.span,
            );
        }
    }

    fn nativa(&mut self, i: u32, span: Span) {
        match NATIVAS[i as usize].nome {
            "inteiro.maximo" => self.constante(Constante::Inteiro(i64::MAX), span),
            "inteiro.minimo" => self.constante(Constante::Inteiro(i64::MIN), span),
            "matematica.pi" => self.constante(Constante::Real(std::f64::consts::PI), span),
            "matematica.e" => self.constante(Constante::Real(std::f64::consts::E), span),
            "matematica.infinito" => self.constante(Constante::Real(f64::INFINITY), span),
            nome if limite_de_tipo(nome).is_some() => {
                let c = limite_de_tipo(nome).expect("conferido acima");
                self.constante(c, span)
            }
            _ => {
                self.emitir(Op::Nativa(i), span);
            }
        }
    }

    fn expr_k(&mut self, e: &Expr) {
        let span = e.span;
        match &e.tipo {
            ExprK::Inteiro(n) => self.constante(Constante::Inteiro(*n), span),
            ExprK::Real(r) => self.constante(Constante::Real(*r), span),
            ExprK::Texto(t) => self.constante(Constante::Texto(Txt::from(t)), span),
            ExprK::Caractere(c) => self.constante(Constante::Caractere(*c), span),
            ExprK::Regex { padrao, opcoes } => {
                // o mesmo que `regex(padrão, opções)`
                let i = NATIVAS
                    .iter()
                    .position(|n| n.nome == "regex")
                    .expect("nativa regex") as u32;
                self.emitir(Op::Nativa(i), span);
                self.constante(Constante::Texto(Txt::from(padrao)), span);
                self.constante(Constante::Texto(Txt::from(opcoes)), span);
                self.emitir(Op::Chama(2), span);
            }
            ExprK::Grande(n) => {
                // o mesmo que `inteiroGrande("123")`
                self.emitir(Op::Nativa(indice_nativa("inteiroGrande")), span);
                self.constante(Constante::Texto(Txt::from(n)), span);
                self.emitir(Op::Chama(1), span);
            }
            ExprK::Logico(b) => {
                self.emitir(if *b { Op::Verdadeiro } else { Op::Falso }, span);
            }
            ExprK::ImportarDinamico(_) => {
                // a verificação já trocou o nome escrito pela chave do módulo
                let chave = self.a.importacoes_dinamicas.get(&e.id).cloned();
                self.constante(Constante::Texto(Txt::from(chave.unwrap_or_default())), span);
                self.emitir(Op::ImportarModulo, span);
            }
            ExprK::Nulo => {
                self.emitir(Op::Nulo, span);
            }
            ExprK::Interpolacao(partes) => {
                for p in partes {
                    match p {
                        ParteInterp::Texto(t) => {
                            self.constante(Constante::Texto(Txt::from(t.as_str())), span)
                        }
                        ParteInterp::Expr { expr, casas } => {
                            self.expr(expr);
                            if let Some(c) = casas {
                                self.emitir(Op::Formatar(*c), expr.span);
                            }
                        }
                    }
                }
                self.emitir(Op::Interpolar(partes.len() as u32), span);
            }
            ExprK::Nome(_) => match self.a.refs.get(&e.id).copied() {
                Some(Ref::Local(d)) => self.carregar_local(d, span),
                Some(Ref::Global(g)) => {
                    self.emitir(Op::CarregaGlobal(g), span);
                }
                Some(Ref::Nativa(i)) => {
                    let solta = self.a.funcoes_soltas.contains(&e.id);
                    if solta && NATIVAS[i as usize].nome == "escreva" {
                        self.emitir(Op::Nativa(externo::indice_escreva_solta()), span);
                    } else {
                        self.nativa(i, span)
                    }
                }
                None => match self.a.variantes_nome.get(&e.id).cloned() {
                    Some((g, var)) => {
                        self.emitir(Op::CarregaGlobal(g), span);
                        self.obtem_nome(&var, span);
                    }
                    None => {
                        self.emitir(Op::Nulo, span);
                    }
                },
            },
            ExprK::Vetor(itens) => {
                for it in itens {
                    self.expr(it);
                }
                self.emitir(Op::NovoVetor(itens.len() as u32), span);
            }
            ExprK::Dicionario(pares) => {
                for (k, v) in pares {
                    self.expr(k);
                    self.expr(v);
                }
                self.emitir(Op::NovoDicionario(pares.len() as u32), span);
            }
            ExprK::Tupla(itens) => {
                for it in itens {
                    self.expr(it);
                }
                self.emitir(Op::NovaTupla(itens.len() as u32), span);
            }
            ExprK::Unaria(op, x) => {
                self.expr(x);
                match op {
                    OpUn::Neg => {
                        self.emitir(Op::Neg, span);
                    }
                    OpUn::Pos => {}
                    OpUn::Nao => {
                        self.emitir(Op::Nao, span);
                    }
                    OpUn::BitNao => {
                        self.emitir(Op::BitNao, span);
                    }
                }
            }
            ExprK::Binaria(op, a, b) => {
                self.expr(a);
                self.expr(b);
                self.emitir(op_bin(*op), span);
            }
            ExprK::Comparacao(primeiro, cadeia) => {
                self.expr(primeiro);
                let temp = if cadeia.len() > 1 {
                    Some(self.novo_slot("(comparação)"))
                } else {
                    None
                };
                let mut saidas = Vec::new();
                for (i, (op, b, sop)) in cadeia.iter().enumerate() {
                    if i > 0 {
                        self.emitir(Op::CarregaLocal(temp.unwrap()), b.span);
                    }
                    self.expr(b);
                    if i + 1 < cadeia.len() {
                        self.emitir(Op::Dup, b.span);
                        self.emitir(Op::GuardaLocal(temp.unwrap()), b.span);
                    }
                    let s = *sop;
                    match op {
                        OpCmp::Igual => self.emitir(Op::Igual, s),
                        OpCmp::Diferente => self.emitir(Op::Diferente, s),
                        OpCmp::Menor => self.emitir(Op::Menor, s),
                        OpCmp::MenorIgual => self.emitir(Op::MenorIgual, s),
                        OpCmp::Maior => self.emitir(Op::Maior, s),
                        OpCmp::MaiorIgual => self.emitir(Op::MaiorIgual, s),
                        OpCmp::Em => self.emitir(Op::Em, s),
                        OpCmp::NaoEm => {
                            self.emitir(Op::Em, s);
                            self.emitir(Op::Nao, s)
                        }
                        OpCmp::Contem => self.emitir(Op::Contem, s),
                        OpCmp::NaoContem => {
                            self.emitir(Op::Contem, s);
                            self.emitir(Op::Nao, s)
                        }
                    };
                    if i + 1 < cadeia.len() {
                        saidas.push(self.emitir(Op::PuloSeFalsoMantem(0), s));
                    }
                }
                for p in saidas {
                    self.remendar(p);
                }
            }
            ExprK::Logica(op, a, b) => {
                self.expr(a);
                let p = self.emitir(
                    if *op == OpLogico::E {
                        Op::PuloSeFalsoMantem(0)
                    } else {
                        Op::PuloSeVerdadeiroMantem(0)
                    },
                    span,
                );
                self.expr(b);
                self.remendar(p);
            }
            ExprK::Ternario(c, a, b) => {
                self.expr(c);
                let pf = self.emitir(Op::PuloSeFalso(0), c.span);
                self.expr(a);
                let pfim = self.emitir(Op::Pulo(0), span);
                self.remendar(pf);
                self.expr(b);
                self.remendar(pfim);
            }
            ExprK::Coalescencia(a, b) => {
                self.expr(a);
                let p = self.emitir(Op::PuloSeNaoNulo(0), span);
                self.expr(b);
                self.remendar(p);
            }
            ExprK::Chamada { funcao, args } => {
                if let Some(m) = self.a.metodos.get(&e.id).copied() {
                    let ExprK::Membro { objeto, .. } = &funcao.tipo else {
                        unreachable!()
                    };
                    self.expr(objeto);
                    let n = self.argumentos(e.id, args);
                    self.emitir(Op::ChamaMetodo(m, n as u8), span);
                    return;
                }
                if let Some(t) = self.a.ajudas.get(&e.id) {
                    // `ajuda(Classe)`: o verificador já montou o texto (tipos e documentação).
                    let t: Rc<str> = format!("{}{t}", gandr_semantica::ajuda::MARCA).into();
                    self.expr(funcao);
                    self.constante(Constante::Texto(Txt::from(t)), span);
                    self.emitir(Op::Chama(1), span);
                    return;
                }
                if self.chamada_poo(e, funcao, args) {
                    return;
                }
                match self.a.refs.get(&funcao.id).copied() {
                    Some(Ref::Nativa(i)) if matches!(funcao.tipo, ExprK::Membro { .. }) => {
                        self.nativa(i, funcao.span)
                    }
                    _ => self.expr(funcao),
                }
                let n = self.argumentos(e.id, args);
                // `Classe(args)` com o construtor sobrecarregado
                match self.a.sobrecargas.get(&e.id).cloned() {
                    Some(nome) if nome != "construtor" => {
                        let c = self.f().proto.constante(Constante::Texto(Txt::from(nome)));
                        self.emitir(Op::ChamaConstrutor(c, n as u8), span);
                    }
                    _ => {
                        self.emitir(Op::Chama(n as u8), span);
                    }
                }
            }
            ExprK::Membro { objeto, nome, .. } => self.membro(e, objeto, nome),
            ExprK::Conjunto(_) | ExprK::Novo { .. } | ExprK::Super { .. } | ExprK::Eh { .. } => {
                self.expr_poo(e)
            }
            ExprK::Indice(c, i) => {
                self.expr(c);
                self.expr(i);
                self.emitir(Op::Indice, span);
            }
            ExprK::Compreensao(c) => self.compreensao(c, span),
            ExprK::Laco { laco, senao } => self.laco_valor(laco, senao.as_deref(), span),
            ExprK::Fatia {
                objeto,
                inicio,
                fim,
                passo,
            } => {
                self.expr(objeto);
                for l in [inicio, fim, passo] {
                    match l {
                        Some(e) => self.expr(e),
                        None => {
                            self.emitir(Op::Nulo, span);
                        }
                    }
                }
                self.emitir(Op::Fatia, span);
            }
            ExprK::CampoTupla(t, i) => {
                self.expr(t);
                self.emitir(Op::CampoTupla(*i as u32), span);
            }
            ExprK::Seguro { objeto, corpo } => {
                self.expr(objeto);
                let p = self.emitir(Op::PuloSeNaoNulo(0), span);
                self.emitir(Op::Nulo, span);
                let fim = self.emitir(Op::Pulo(0), span);
                self.remendar(p);
                let tmp = self.novo_slot("(?.)");
                self.emitir(Op::GuardaLocal(tmp), span);
                self.alvos.push(tmp);
                self.expr(corpo);
                self.alvos.pop();
                self.remendar(fim);
            }
            ExprK::Alvo => {
                let tmp = *self.alvos.last().expect("`?.` sem objeto");
                self.emitir(Op::CarregaLocal(tmp), span);
            }
            ExprK::Desembrulhar(x) => {
                self.expr(x);
                self.emitir(Op::Desembrulhar, span);
            }
            ExprK::Lambda(f) => self.funcao(f),
            ExprK::TipoDe(x) => {
                self.expr(x);
                self.emitir(Op::TipoDe, span);
            }
            ExprK::Intervalo {
                inicio,
                fim,
                inclusivo,
                passo,
            } => {
                self.expr(inicio);
                self.expr(fim);
                match passo {
                    Some(k) => {
                        self.expr(k);
                        self.emitir(Op::NovoIntervaloPasso(*inclusivo), span);
                    }
                    None => {
                        self.emitir(Op::NovoIntervalo(*inclusivo), span);
                    }
                }
            }
            ExprK::Tarefa(c) => self.expr_tarefa(c, span),
            ExprK::Aguardar(t) => self.expr_aguardar(t, span),
            ExprK::Invalida => {
                self.emitir(Op::Nulo, span);
            }
        }
    }

    /// Põe os argumentos na pilha e devolve a contagem da chamada: com
    /// `...lista`, os itens só se conhecem ao executar, e a contagem leva o
    /// bit `ESPALHADA` (os itens são somados a ela pela máquina).
    fn argumentos(&mut self, id: Id, args: &[Arg]) -> usize {
        match self.a.args.get(&id) {
            Some(ordem) => {
                let ordem = ordem.clone();
                let mut n = 0;
                let mut espalhada = false;
                for f in &ordem {
                    match f {
                        FonteArg::Arg(i) => {
                            self.expr(&args[*i].valor);
                            if let Some(s) = args[*i].espalhar {
                                self.emitir(Op::Espalha, s);
                                espalhada = true;
                                continue;
                            }
                        }
                        FonteArg::Ausente => {
                            self.emitir(Op::Ausente, Span::default());
                        }
                    }
                    n += 1;
                }
                if espalhada {
                    n | ESPALHADA as usize
                } else {
                    n
                }
            }
            None => {
                for a in args {
                    self.expr(&a.valor);
                }
                args.len()
            }
        }
    }
}

fn op_bin(op: OpBin) -> Op {
    match op {
        OpBin::Soma => Op::Soma,
        OpBin::Sub => Op::Sub,
        OpBin::Mul => Op::Mul,
        OpBin::Div => Op::Div,
        OpBin::DivInt => Op::DivInt,
        OpBin::Resto => Op::Resto,
        OpBin::Pot => Op::Pot,
        OpBin::BitE => Op::BitE,
        OpBin::BitOu => Op::BitOu,
        OpBin::BitXou => Op::BitXou,
        OpBin::DeslEsq => Op::DeslEsq,
        OpBin::DeslDir => Op::DeslDir,
        OpBin::Coalescencia => unreachable!("`??` só aparece em `??=`, que usa operar_composto"),
    }
}

/// Declarações diretas de um bloco (incluindo `var a, b = ...`).
fn coletar_decls<'b>(instrs: &'b [Instr], saida: &mut Vec<&'b Decl>) {
    for i in instrs {
        match &i.tipo {
            InstrK::Var { alvo, .. } => saida.extend(alvo.nomes()),
            InstrK::Funcao(f) => saida.extend(f.nome.iter()),
            InstrK::Externo(e) => saida.extend(e.funcoes.iter().filter_map(|f| f.nome.as_ref())),
            InstrK::Exportar(dentro) => coletar_decls(std::slice::from_ref(&**dentro), saida),
            InstrK::Bloco(b) if b.span == Span::new(0, 0) => coletar_decls(&b.instrucoes, saida),
            _ => {}
        }
    }
}

/// Falta converter algo? O parâmetro `real` a máquina converte, na entrada da
/// chamada.
fn falta_converter(c: &Conversao) -> bool {
    match c {
        Conversao::Funcao(params, retorno) => {
            retorno.is_some() || params.iter().flatten().any(|c| *c != Conversao::Real)
        }
        Conversao::Tupla(itens) => itens.iter().flatten().any(falta_converter),
        Conversao::Opcional(c) => falta_converter(c),
        _ => true,
    }
}

/// `real` ou `real?`.
pub(crate) fn eh_real(t: &Tipo) -> bool {
    match t {
        Tipo::Opcional(t) => **t == Tipo::Real,
        t => *t == Tipo::Real,
    }
}

/// Posição de uma função nativa em `NATIVAS`, pelo nome.
fn indice_nativa(nome: &str) -> u32 {
    NATIVAS
        .iter()
        .position(|n| n.nome == nome)
        .unwrap_or_else(|| panic!("nativa {nome}")) as u32
}

/// `int.máximo`, `byte.mínimo`, `float.máximo`...: os limites dos tipos com
/// tamanho viram constantes na compilação.
fn limite_de_tipo(nome: &str) -> Option<Constante> {
    use gandr_diagnosticos::numeros::Largura;
    let (tipo, ponta) = nome.split_once('.')?;
    let l = Largura::do_nome(tipo)?;
    let maximo = match ponta {
        "maximo" => true,
        "minimo" => false,
        _ => return None,
    };
    Some(match l {
        Largura::Long => Constante::Inteiro(if maximo { i64::MAX } else { i64::MIN }),
        Largura::Float => Constante::Real(if maximo {
            f32::MAX as f64
        } else {
            f32::MIN as f64
        }),
        Largura::Double => Constante::Real(if maximo { f64::MAX } else { f64::MIN }),
        _ => {
            let (a, b) = l.faixa()?;
            Constante::Inteiro(if maximo { b } else { a })
        }
    })
}
