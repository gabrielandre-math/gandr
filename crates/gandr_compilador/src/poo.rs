//! Compilação das partes orientadas a objetos: classes, registros,
//! enumerações, extensões, `novo`, `super`, `é`, `tente`, `falhar` e `tendo`.

use super::*;
use gandr_bytecode::ClasseDesc;
use gandr_semantica::{ClasseCompilada, TesteTipo};

/// O que precisa rodar quando a execução sai de um trecho protegido sem
/// passar pelo fim dele (`retorna`, `sustar`, `continua`).
#[derive(Clone)]
pub(crate) enum Fin {
    Nada,
    Bloco(Bloco),
    Finalizar(Id, Span),
}

fn codigo_tipo(t: TipoClasse) -> u8 {
    match t {
        TipoClasse::Classe | TipoClasse::Extensao => 0,
        TipoClasse::Interface => 1,
        TipoClasse::Registro => 2,
        TipoClasse::Enumeracao => 3,
        TipoClasse::Mescla => 4,
    }
}

fn nome_metodo(tipo: TipoMetodo, f: &Funcao) -> String {
    let nome = f.nome.as_ref().map(|d| d.nome.as_str()).unwrap_or("metodo");
    match tipo {
        TipoMetodo::Obter => format!("obter {nome}"),
        TipoMetodo::Definir => format!("definir {nome}"),
        _ => nome.to_string(),
    }
}

/// Classes do topo (inclusive as exportadas).
fn classes_do_topo(instrs: &[Instr]) -> Vec<&Rc<Classe>> {
    let mut v = Vec::new();
    for i in instrs {
        match &i.tipo {
            InstrK::Classe(c) => v.push(c),
            InstrK::Exportar(dentro) => {
                if let InstrK::Classe(c) = &dentro.tipo {
                    v.push(c);
                }
            }
            _ => {}
        }
    }
    v
}

impl<'a> Compilador<'a> {
    fn texto_const(&mut self, t: &str) -> u32 {
        self.f().proto.constante(Constante::Texto(Txt::from(t)))
    }

    pub(crate) fn obtem_nome(&mut self, nome: &str, span: Span) {
        let c = self.texto_const(nome);
        self.emitir(Op::ObtemNome(c), span);
    }

    pub(crate) fn guarda_nome(&mut self, nome: &str, span: Span) {
        let c = self.texto_const(nome);
        self.emitir(Op::GuardaNome(c), span);
    }

    /// Marca a última instrução (um acesso a membro) para a máquina conferir
    /// a visibilidade, quando o objeto tem tipo `qualquer`.
    fn marcar_dinamico(&mut self, objeto: &Expr) {
        let aberto = match self.a.tipos.get(&objeto.id) {
            None => true,
            Some(Tipo::Opcional(t)) => t.eh_aberto(),
            Some(t) => t.eh_aberto(),
        };
        if aberto {
            let p = &mut self.f().proto;
            let i = p.codigo.len() as u32 - 1;
            p.dinamicos.push(i);
        }
    }

    pub(crate) fn chama_metodo_nome(&mut self, nome: &str, n: usize, span: Span) {
        let c = self.texto_const(nome);
        self.emitir(Op::ChamaMetodoNome(c, n as u8), span);
    }

    /// Cria as classes e os métodos de extensão antes do resto do programa,
    /// com as mães antes das filhas.
    pub(crate) fn definir_classes(&mut self, instrs: &[Instr]) {
        let classes = classes_do_topo(instrs);
        // extensões: cada método vira uma função guardada numa global
        for c in &classes {
            if c.tipo != TipoClasse::Extensao {
                continue;
            }
            for mb in &c.membros {
                if let MembroK::Metodo {
                    funcao,
                    sem_corpo: false,
                    ..
                } = &mb.k
                {
                    if let Some(&g) = self.a.extensoes.get(&funcao.id) {
                        self.isto.push(funcao.params.first().map(|p| p.decl.id));
                        self.funcao(funcao);
                        self.isto.pop();
                        self.emitir(Op::GuardaGlobal(g), funcao.span);
                    }
                }
            }
        }
        let mut pendentes: Vec<(&Rc<Classe>, ClasseCompilada)> = classes
            .iter()
            .filter_map(|c| self.a.classes.get(&c.id).map(|cc| (*c, cc.clone())))
            .collect();
        let globais: HashSet<u32> = pendentes.iter().map(|(_, cc)| cc.global).collect();
        let mut feitas: HashSet<u32> = HashSet::new();
        let mut ordem = Vec::new();
        while !pendentes.is_empty() {
            let pos = pendentes
                .iter()
                .position(|(_, cc)| {
                    cc.pai
                        .iter()
                        .chain(cc.interfaces.iter())
                        .chain(cc.mesclas.iter())
                        .all(|g| !globais.contains(g) || feitas.contains(g))
                })
                .unwrap_or(0);
            let (c, cc) = pendentes.remove(pos);
            feitas.insert(cc.global);
            ordem.push((c, cc));
        }
        for (c, cc) in &ordem {
            self.definir_classe(c, cc);
        }
        // campos estáticos, na ordem das declarações
        for (c, cc) in &ordem {
            for mb in &c.membros {
                if !mb.estatico {
                    continue;
                }
                if let MembroK::Campo { decl, valor, .. } = &mb.k {
                    self.emitir(Op::CarregaGlobal(cc.global), decl.span);
                    match valor {
                        Some(v) => self.expr(v),
                        None => {
                            let t = self
                                .a
                                .tipos_decl
                                .get(&decl.id)
                                .cloned()
                                .unwrap_or(Tipo::Qualquer);
                            self.valor_inicial(&t, decl.span);
                        }
                    }
                    self.guarda_nome(&decl.nome, decl.span);
                }
            }
        }
    }

    fn definir_classe(&mut self, c: &Classe, cc: &ClasseCompilada) {
        let mut desc = ClasseDesc {
            nome: Txt::from(cc.nome.as_str()),
            global: cc.global,
            tipo: codigo_tipo(c.tipo),
            pai: cc.pai,
            interfaces: cc.interfaces.clone(),
            mesclas: cc.mesclas.clone(),
            campos: cc.campos.iter().map(|s| Txt::from(s.as_str())).collect(),
            estaticos: cc.estaticos.iter().map(|s| Txt::from(s.as_str())).collect(),
            variantes: cc
                .variantes
                .iter()
                .map(|(n, cs)| {
                    (
                        Txt::from(n.as_str()),
                        cs.iter().map(|s| Txt::from(s.as_str())).collect(),
                    )
                })
                .collect(),
            abstrata: cc.abstrata,
            eh_erro: cc.eh_erro,
            decoradores: cc
                .decoradores
                .iter()
                .map(|s| Txt::from(s.as_str()))
                .collect(),
            decoradores_membros: cc
                .decoradores_membros
                .iter()
                .map(|(n, ds)| {
                    (
                        Txt::from(n.as_str()),
                        ds.iter().map(|s| Txt::from(s.as_str())).collect(),
                    )
                })
                .collect(),
            metodos: Vec::new(),
            tem_iniciar: false,
            restritos: c
                .membros
                .iter()
                .filter_map(|m| {
                    let n = match m.visibilidade {
                        Visibilidade::Publico => return None,
                        Visibilidade::Protegido => 1,
                        Visibilidade::Privado => 2,
                    };
                    Some((Txt::from(m.nome()), n))
                })
                .collect(),
            reais: c
                .membros
                .iter()
                .filter_map(|m| match &m.k {
                    MembroK::Campo { decl, .. } => Some(decl),
                    _ => None,
                })
                .filter(|d| self.a.tipos_decl.get(&d.id).is_some_and(crate::eh_real))
                .map(|d| Txt::from(d.nome.as_str()))
                .collect(),
        };
        let classe_fora = self.classe_atual.replace(cc.global);
        // valores iniciais dos campos de instância
        let campos: Vec<(&Decl, &Option<Expr>)> = c
            .membros
            .iter()
            .filter(|m| !m.estatico)
            .filter_map(|m| match &m.k {
                MembroK::Campo { decl, valor, .. } => Some((decl, valor)),
                _ => None,
            })
            .collect();
        if !campos.is_empty() {
            desc.tem_iniciar = true;
            let mut est = EstadoFuncao::novo(&format!("{}.iniciar", cc.nome));
            est.proto.aridade = 1;
            est.proto.obrigatorios = 1;
            self.funcs.push(est);
            let isto = self.novo_slot("isto");
            for (decl, valor) in campos {
                self.emitir(Op::CarregaLocal(isto), decl.span);
                match valor {
                    Some(v) => self.expr(v),
                    None => {
                        let t = self
                            .a
                            .tipos_decl
                            .get(&decl.id)
                            .cloned()
                            .unwrap_or(Tipo::Qualquer);
                        self.valor_inicial(&t, decl.span);
                    }
                }
                self.guarda_nome(&decl.nome, decl.span);
            }
            self.emitir(Op::RetornaNulo, c.span);
            let est = self.funcs.pop().unwrap();
            let proto = self.fechar(est);
            let pai = self.f();
            pai.proto.protos.push(Rc::new(proto));
            let idx = pai.proto.protos.len() as u32 - 1;
            self.emitir(Op::Closure(idx), c.span);
        }
        for mb in &c.membros {
            let MembroK::Metodo {
                tipo,
                funcao,
                sem_corpo,
            } = &mb.k
            else {
                continue;
            };
            if *sem_corpo {
                continue;
            }
            self.isto.push(if mb.estatico {
                None
            } else {
                funcao.params.first().map(|p| p.decl.id)
            });
            self.funcao(funcao);
            self.isto.pop();
            let nome = match self.a.metodos_internos.get(&funcao.id) {
                Some(interno) => interno.clone(),
                None => nome_metodo(*tipo, funcao),
            };
            desc.metodos.push((Txt::from(nome.as_str()), mb.estatico));
        }
        self.classe_atual = classe_fora;
        let p = &mut self.f().proto;
        p.classes.push(Rc::new(desc));
        let i = p.classes.len() as u32 - 1;
        self.emitir(Op::DefineClasse(i), c.nome.span);
        self.emitir(Op::GuardaGlobal(cc.global), c.nome.span);
    }

    // ----- instruções -----------------------------------------------------------

    /// Sai dos trechos protegidos de `ate` em diante (para `retorna`, `sustar`, `continua`).
    pub(crate) fn desfazer_protecoes(&mut self, ate: usize, span: Span) {
        let n = self.f().protecoes.len();
        for k in (ate..n).rev() {
            self.emitir(Op::FimTente, span);
            let fin = self.f().protecoes[k].clone();
            // enquanto roda o `finalmente`, os trechos de dentro já não valem
            let guardadas = self.f().protecoes.split_off(k);
            match &fin {
                Fin::Nada => {}
                Fin::Bloco(b) => self.bloco(b),
                Fin::Finalizar(d, s) => {
                    self.carregar_local(*d, *s);
                    self.chama_metodo_nome("finalizar", 0, *s);
                    self.emitir(Op::Pop, *s);
                }
            }
            self.f().protecoes.extend(guardadas);
        }
    }

    pub(crate) fn instr_tente(
        &mut self,
        corpo: &Bloco,
        pegues: &[Pegue],
        senao: Option<&Bloco>,
        finalmente: Option<&Bloco>,
        span: Span,
    ) {
        let fora = finalmente.map(|b| {
            let p = self.emitir(Op::Tente(0), span);
            self.f().protecoes.push(Fin::Bloco(b.clone()));
            p
        });
        let dentro = self.emitir(Op::Tente(0), span);
        self.f().protecoes.push(Fin::Nada);
        self.bloco(corpo);
        self.f().protecoes.pop();
        self.emitir(Op::FimTente, span);
        if let Some(b) = senao {
            self.bloco(b);
        }
        let mut fins = vec![self.emitir(Op::Pulo(0), span)];
        self.remendar(dentro);
        let tmp = self.novo_slot("(erro)");
        self.emitir(Op::GuardaLocal(tmp), span);
        for p in pegues {
            let g = self.a.pegues.get(&p.span.inicio).copied().unwrap_or(0);
            self.emitir(Op::CarregaLocal(tmp), p.span);
            self.emitir(Op::EClasse(g), p.span);
            self.pegue_outras_classes(p, tmp);
            let prox = self.emitir(Op::PuloSeFalso(0), p.span);
            // o erro de cada `pegue` só existe dentro dele
            let marca = self.f().abertos.len();
            if let Some(d) = &p.decl {
                self.emitir(Op::CarregaLocal(tmp), d.span);
                self.declarar(d, true);
            }
            let filtro = p.filtro.as_ref().map(|f| {
                self.expr(f);
                self.emitir(Op::PuloSeFalso(0), f.span)
            });
            self.bloco(&p.corpo);
            self.morrer_desde(marca);
            fins.push(self.emitir(Op::Pulo(0), p.span));
            self.remendar(prox);
            if let Some(f) = filtro {
                self.remendar(f);
            }
        }
        self.emitir(Op::CarregaLocal(tmp), span);
        self.emitir(Op::Relancar, span);
        for f in fins {
            self.remendar(f);
        }
        if let (Some(fora), Some(b)) = (fora, finalmente) {
            self.f().protecoes.pop();
            self.emitir(Op::FimTente, span);
            self.bloco(b);
            let fim = self.emitir(Op::Pulo(0), span);
            self.remendar(fora);
            let tmp2 = self.novo_slot("(erro)");
            self.emitir(Op::GuardaLocal(tmp2), span);
            self.bloco(b);
            self.emitir(Op::CarregaLocal(tmp2), span);
            self.emitir(Op::Relancar, span);
            self.remendar(fim);
        }
    }

    pub(crate) fn instr_tendo(&mut self, valor: &Expr, decl: &Decl, corpo: &Bloco, span: Span) {
        self.expr(valor);
        self.declarar(decl, true);
        let t = self.emitir(Op::Tente(0), span);
        self.f().protecoes.push(Fin::Finalizar(decl.id, span));
        self.bloco(corpo);
        self.f().protecoes.pop();
        self.emitir(Op::FimTente, span);
        self.carregar_local(decl.id, span);
        self.chama_metodo_nome("finalizar", 0, span);
        self.emitir(Op::Pop, span);
        let fim = self.emitir(Op::Pulo(0), span);
        self.remendar(t);
        let tmp = self.novo_slot("(erro)");
        self.emitir(Op::GuardaLocal(tmp), span);
        self.carregar_local(decl.id, span);
        self.chama_metodo_nome("finalizar", 0, span);
        self.emitir(Op::Pop, span);
        self.emitir(Op::CarregaLocal(tmp), span);
        self.emitir(Op::Relancar, span);
        self.remendar(fim);
    }

    /// Índice da variante, se o padrão do `escolha` for uma variante de enumeração.
    pub(crate) fn variante_do_padrao(&self, p: &PadraoCaso) -> Option<u32> {
        match p {
            PadraoCaso::Variante { span, .. } => self.a.padroes.get(&span.inicio).copied(),
            PadraoCaso::Valor(e) => self.a.padroes.get(&e.span.inicio).copied(),
            PadraoCaso::Intervalo { .. } | PadraoCaso::Completo(_) => None,
        }
    }

    /// Atribuição a `objeto.campo` (com ou sem operador).
    pub(crate) fn atribuir_membro(
        &mut self,
        objeto: &Expr,
        nome: &str,
        alvo: &Expr,
        op: Option<OpBin>,
        valor: &Expr,
    ) {
        if let Some(Ref::Global(g)) = self.a.refs.get(&alvo.id).copied() {
            if let Some(op) = op {
                self.emitir(Op::CarregaGlobal(g), alvo.span);
                self.operar_composto(op, valor);
            } else {
                self.expr(valor);
            }
            self.conferir_alvo(alvo);
            self.emitir(Op::GuardaGlobal(g), alvo.span);
            return;
        }
        self.expr(objeto);
        if let Some(op) = op {
            self.emitir(Op::Dup, alvo.span);
            self.obtem_nome(nome, alvo.span);
            self.marcar_dinamico(objeto);
            self.operar_composto(op, valor);
        } else {
            self.expr(valor);
        }
        self.conferir_alvo(alvo);
        self.guarda_nome(nome, alvo.span);
        self.marcar_dinamico(objeto);
    }

    // ----- expressões ----------------------------------------------------------

    /// Chamadas que só existem com classes. Devolve falso se não for o caso.
    pub(crate) fn chamada_poo(&mut self, e: &Expr, funcao: &Expr, args: &[Arg]) -> bool {
        let span = e.span;
        if let Some(&g) = self.a.chamadas_extensao.get(&e.id) {
            let ExprK::Membro { objeto, .. } = &funcao.tipo else {
                return false;
            };
            self.emitir(Op::CarregaGlobal(g), funcao.span);
            self.expr(objeto);
            let n = self.argumentos(e.id, args);
            self.emitir(Op::Chama(n as u8 + 1), span);
            return true;
        }
        match &funcao.tipo {
            ExprK::Super { nome, .. } => {
                let g = self.a.supers.get(&e.id).copied().unwrap_or(0);
                self.emitir(Op::CarregaGlobal(g), funcao.span);
                match self.isto.last().copied().flatten() {
                    Some(d) => self.carregar_local(d, funcao.span),
                    None => {
                        self.emitir(Op::Nulo, funcao.span);
                    }
                }
                let n = self.argumentos(e.id, args);
                let nome = self.a.sobrecargas.get(&e.id).unwrap_or(nome).clone();
                let c = self.texto_const(&nome);
                self.emitir(Op::ChamaSuper(c, n as u8), span);
                true
            }
            ExprK::Nome(_) => {
                let Some((g, var)) = self.a.variantes_nome.get(&funcao.id).cloned() else {
                    return false;
                };
                self.emitir(Op::CarregaGlobal(g), funcao.span);
                let n = self.argumentos(e.id, args);
                self.chama_metodo_nome(&var, n, span);
                true
            }
            ExprK::Membro { objeto, nome, .. } => {
                if self.a.refs.contains_key(&funcao.id) {
                    return false;
                }
                self.expr(objeto);
                let n = self.argumentos(e.id, args);
                let nome = self.a.sobrecargas.get(&e.id).unwrap_or(nome).clone();
                self.chama_metodo_nome(&nome, n, span);
                self.marcar_dinamico(objeto);
                true
            }
            _ => false,
        }
    }

    pub(crate) fn expr_poo(&mut self, e: &Expr) {
        let span = e.span;
        match &e.tipo {
            ExprK::Conjunto(itens) => {
                for it in itens {
                    self.expr(it);
                }
                self.emitir(Op::NovoConjunto(itens.len() as u32), span);
            }
            ExprK::Novo { args, .. } => {
                let g = self.a.novos.get(&e.id).copied().unwrap_or(0);
                self.emitir(Op::CarregaGlobal(g), span);
                let n = self.argumentos(e.id, args);
                match self.a.sobrecargas.get(&e.id).cloned() {
                    Some(nome) if nome != "construtor" => {
                        let c = self.texto_const(&nome);
                        self.emitir(Op::ChamaConstrutor(c, n as u8), span);
                    }
                    _ => {
                        self.emitir(Op::Chama(n as u8), span);
                    }
                }
            }
            ExprK::Super { .. } => {
                self.emitir(Op::Nulo, span);
            }
            ExprK::Eh { valor, negado, .. } if self.a.eh_variante.contains_key(&e.id) => {
                self.eh_variante(e, valor, *negado);
            }
            ExprK::Eh { valor, negado, .. } => {
                self.expr(valor);
                match self.a.eh.get(&e.id) {
                    Some(TesteTipo::Classe(g)) => {
                        self.emitir(Op::EClasse(*g), span);
                    }
                    Some(TesteTipo::Primitivo(t)) => {
                        self.emitir(Op::EhTipo(*t), span);
                    }
                    None => {
                        self.emitir(Op::Pop, span);
                        self.emitir(Op::Falso, span);
                    }
                }
                if *negado {
                    self.emitir(Op::Nao, span);
                }
            }
            _ => {
                self.emitir(Op::Nulo, span);
            }
        }
    }

    /// `objeto.nome` fora de chamadas: campo, acessor, estático, variante ou global de módulo.
    pub(crate) fn membro(&mut self, e: &Expr, objeto: &Expr, nome: &str) {
        let span = e.span;
        if let Some(&k) = self.a.campos_variante.get(&objeto.id) {
            self.expr(objeto);
            self.emitir(Op::CampoObjeto(k), span);
            return;
        }
        match self.a.refs.get(&e.id).copied() {
            Some(Ref::Nativa(i)) => self.nativa(i, span),
            Some(Ref::Global(g)) => {
                self.emitir(Op::CarregaGlobal(g), span);
            }
            Some(Ref::Local(d)) => self.carregar_local(d, span),
            None => {
                self.expr(objeto);
                self.obtem_nome(nome, span);
                self.marcar_dinamico(objeto);
            }
        }
    }
}
