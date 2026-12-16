//! Apelidos de tipo (`tipo Matriz = real[][]`) e o tipo `nunca`, retorno de
//! uma função que não volta (sempre falha ou nunca para).

use super::*;

thread_local! {
    /// Chamadas usadas como instrução que dão `nunca`: o bloco termina nelas.
    static CHAMADAS_NUNCA: std::cell::RefCell<HashSet<Id>> = Default::default();
}

/// Põe `novas` no lugar das marcas atuais e devolve as que estavam (veja `MarcasIsoladas`).
pub(super) fn trocar_chamadas_nunca(novas: HashSet<Id>) -> HashSet<Id> {
    CHAMADAS_NUNCA.with(|c| std::mem::replace(&mut *c.borrow_mut(), novas))
}

/// A instrução é uma chamada a uma função que devolve `nunca`?
pub(super) fn chama_nunca(e: &Expr) -> bool {
    CHAMADAS_NUNCA.with(|c| c.borrow().contains(&e.id))
}

impl<'c> Verificador<'c> {
    /// Registra os apelidos do topo do arquivo, na ordem em que aparecem
    /// (um apelido pode usar os anteriores e as classes do arquivo).
    pub(super) fn declarar_apelidos(&mut self, instrs: &[Instr]) {
        for i in instrs {
            let InstrK::ApelidoTipo {
                nome,
                span_nome,
                tipo,
            } = &i.tipo
            else {
                continue;
            };
            let ja_existe = tipo_primitivo(nome).is_some()
                || matches!(
                    sem_acentos(nome).as_str(),
                    "nunca" | "dicionario" | "vetor" | "conjunto"
                )
                || self.classe_por_nome(nome).is_some();
            if ja_existe {
                let d = Diagnostico::erro("E2063", format!("já existe um tipo chamado `{nome}`"))
                    .em(*span_nome, "este nome já é de um tipo")
                    .sugerindo("escolha outro nome para o apelido");
                self.erro(d);
                continue;
            }
            if let Some((_, antes)) = self.apelidos_tipo.get(nome) {
                let d = Diagnostico::erro("E2063", format!("o apelido `{nome}` já foi declarado"))
                    .em(*span_nome, "declarado de novo aqui")
                    .tambem(*antes, "a primeira vez");
                self.erro(d);
                continue;
            }
            let t = self.tipo_de_ast(tipo);
            if t == Tipo::Nunca {
                self.erro_nunca_fora_do_retorno(tipo.span());
            }
            self.apelidos_tipo.insert(nome.clone(), (t, *span_nome));
        }
    }

    pub(super) fn apelido(&self, nome: &str) -> Option<Tipo> {
        self.apelidos_tipo.get(nome).map(|(t, _)| t.clone())
    }

    /// `tipo X = ...` dentro de um bloco ou função.
    pub(super) fn instr_apelido(&mut self, span: Span) {
        if self.escopos.len() > 1 {
            let d = Diagnostico::erro("E2063", "apelido de tipo só pode ser declarado no topo do arquivo")
                .em(span, "dentro de um bloco")
                .explicando("o apelido vale para o arquivo inteiro, inclusive para funções e classes declaradas antes dele")
                .sugerindo("mova esta linha para fora de funções e blocos");
            self.erro(d);
        }
    }

    pub(super) fn erro_nunca_fora_do_retorno(&mut self, span: Span) {
        let d = Diagnostico::erro("E2064", "`nunca` só serve como tipo de retorno de função")
            .em(span, "aqui não cabe `nunca`")
            .explicando("`nunca` diz que a função não volta: ela sempre falha ou fica num laço sem fim; nenhum valor tem esse tipo");
        self.erro(d);
    }

    /// Chamada usada como instrução: se dá `nunca`, o resto do bloco não roda.
    pub(super) fn instrucao_expr(&mut self, e: &Expr) {
        let t = self.expr(e, None);
        if self.res(&t) == Tipo::Nunca {
            CHAMADAS_NUNCA.with(|c| c.borrow_mut().insert(e.id));
        }
    }

    /// Fim do corpo de uma função `nunca`: nenhum caminho pode chegar lá.
    pub(super) fn conferir_corpo_nunca(&mut self, nome: &str, b: &Bloco) {
        if !termina(&b.instrucoes) {
            let span_fim = Span {
                inicio: b.span.fim.saturating_sub(1),
                fim: b.span.fim,
            };
            let d = Diagnostico::erro("E2064", format!("a função `{nome}` é `nunca`, mas pode chegar ao fim"))
                .em(span_fim, "a função pode chegar aqui e voltar")
                .explicando("uma função `nunca` não volta para quem chamou: todo caminho precisa terminar num `falhar` ou num laço sem fim")
                .sugerindo("termine com `falhar Erro(\"...\")`, ou declare outro tipo de retorno");
            self.erro(d);
        }
    }

    /// `retorna` numa função `nunca`.
    pub(super) fn retorna_em_nunca(&mut self, nome: &str, span: Span) {
        let d = Diagnostico::erro(
            "E2064",
            format!("a função `{nome}` é `nunca` e não pode ter `retorna`"),
        )
        .em(span, "este `retorna` voltaria para quem chamou")
        .sugerindo("troque por `falhar`, ou declare outro tipo de retorno, como `vazio`");
        self.erro(d);
    }
}
