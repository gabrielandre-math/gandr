//! `tarefa`, `aguardar` e `paralelo para cada`.
//!
//! Os três viram chamadas das nativas ocultas da máquina, com o trabalho
//! embrulhado numa função escondida:
//!
//! - `tarefa f(x)` passa para `(tarefa)` uma função sem parâmetros que faz a
//!   chamada inteira, para os argumentos serem calculados no outro núcleo
//!   sobre as cópias dos valores;
//! - `aguardar t` é `(aguardar)(t)`;
//! - `paralelo para cada x em v { ... }` passa para `(paralelo)` a coleção e
//!   uma função de um parâmetro com o corpo do laço. A função devolve nulo
//!   para seguir, ou `[valor]` quando um `sustar` encerra o laço; a nativa
//!   devolve o primeiro `[valor]` na ordem da coleção, ou nulo.

use super::*;

impl Compilador<'_> {
    /// Abre uma função escondida, compila o corpo com `corpo` e deixa a
    /// clausura no topo da pilha.
    fn funcao_implicita(
        &mut self,
        nome: &str,
        paralelo: Option<Option<String>>,
        aridade: u16,
        span: Span,
        corpo: impl FnOnce(&mut Self),
    ) {
        let mut est = EstadoFuncao::novo(nome);
        est.proto.aridade = aridade;
        est.proto.obrigatorios = aridade;
        est.paralelo = paralelo;
        self.funcs.push(est);
        corpo(self);
        let est = self.funcs.pop().unwrap();
        let proto = self.fechar(est);
        let pai = self.f();
        pai.proto.protos.push(Rc::new(proto));
        let idx = pai.proto.protos.len() as u32 - 1;
        self.emitir(Op::Closure(idx), span);
    }

    pub(crate) fn expr_tarefa(&mut self, chamada: &Expr, span: Span) {
        self.emitir(Op::Nativa(externo::indice_tarefa()), span);
        self.funcao_implicita("tarefa", None, 0, span, |c| {
            c.marcar(chamada.span);
            c.expr(chamada);
            c.emitir(Op::Retorna, chamada.span);
        });
        self.emitir(Op::Chama(1), span);
    }

    pub(crate) fn expr_aguardar(&mut self, t: &Expr, span: Span) {
        self.emitir(Op::Nativa(externo::indice_aguardar()), span);
        self.expr(t);
        self.emitir(Op::Chama(1), span);
    }

    /// Diz se um `sustar` ou `continua` com esse rótulo (ou sem rótulo) mira
    /// o `paralelo para cada` da função escondida em que está.
    pub(crate) fn mira_paralelo(&mut self, rotulo: Option<&Rotulo>) -> bool {
        let f = self.f();
        let Some(rot) = &f.paralelo else {
            return false;
        };
        match rotulo {
            None => f.lacos.is_empty(),
            Some(r) => {
                !f.lacos
                    .iter()
                    .any(|l| l.rotulo.as_deref() == Some(r.nome.as_str()))
                    && rot.as_deref() == Some(r.nome.as_str())
            }
        }
    }

    /// Volta do corpo paralelo com o valor do topo (`[valor]`).
    pub(crate) fn sair_do_paralelo(&mut self, span: Span) {
        if self.f().protecoes.is_empty() {
            self.emitir(Op::Retorna, span);
            return;
        }
        let t = self.novo_slot("(retorno)");
        self.emitir(Op::GuardaLocal(t), span);
        self.desfazer_protecoes(0, span);
        self.emitir(Op::CarregaLocal(t), span);
        self.emitir(Op::Retorna, span);
    }

    pub(crate) fn para_cada_paralelo(
        &mut self,
        alvo: &Alvo,
        iteravel: &Expr,
        corpo: &Bloco,
        rotulo: Option<&Rotulo>,
        span: Span,
    ) {
        self.marcar(span);
        self.emitir(Op::Nativa(externo::indice_paralelo()), span);
        self.expr(iteravel);
        if self.a.para_chaves.contains(&iteravel.id) {
            let m =
                gandr_semantica::metodo_por_nome(gandr_semantica::Receptor::Dicionario, "chaves")
                    .expect("dicionário.chaves") as u32;
            self.emitir(Op::ChamaMetodo(m, 0), iteravel.span);
        }
        let rot = rotulo.map(|r| r.nome.clone());
        self.funcao_implicita("paralelo para cada", Some(rot), 1, span, |c| {
            let item = c.novo_slot("(item)");
            c.nascer(item);
            c.emitir(Op::CarregaLocal(item), span);
            c.declarar_alvo(alvo, true);
            c.bloco(corpo);
            let fim = Span {
                inicio: corpo.span.fim.saturating_sub(1),
                fim: corpo.span.fim,
            };
            c.emitir(Op::RetornaNulo, fim);
        });
        self.emitir(Op::Chama(2), span);
        self.resultado_paralelo(span);
    }
}
