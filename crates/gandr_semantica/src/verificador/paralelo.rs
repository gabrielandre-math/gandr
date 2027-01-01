//! `tarefa f(x)`, `aguardar t` e `paralelo para cada x em v { ... }`.
//!
//! A chamada de uma tarefa e o corpo de um `paralelo para cada` viram funções
//! escondidas que rodam em outros núcleos com uma cópia dos dados. Por isso o
//! corpo paralelo não pode mudar variáveis de fora (a mudança se perderia) nem
//! sair do laço de fora com `retorna` ou com `sustar` e `continua` de outro
//! laço.

use super::*;

/// Métodos que mudam a própria coleção (sem acentos).
const METODOS_QUE_MUDAM: [&str; 14] = [
    "adicionar",
    "inserir",
    "remover",
    "removerultimo",
    "removerprimeiro",
    "limpar",
    "empilhar",
    "embaralhar",
    "ordenar",
    "ordenarpor",
    "definirseausente",
    "trocar",
    "preencher",
    "desempilhar",
];

impl<'c> Verificador<'c> {
    /// Abre a função escondida de uma tarefa ou de um corpo paralelo.
    pub(super) fn abrir_implicita(&mut self, paralelo: bool) {
        self.funcoes.push(CtxFuncao {
            retorno: Tipo::Vazio,
            faixa_retorno: None,
            declarado: false,
            teve_retorno: false,
            teve_valor: false,
            gerador: None,
            decl: None,
            nome: if paralelo {
                "paralelo para cada".into()
            } else {
                "tarefa".into()
            },
            implicita: paralelo,
        });
        if paralelo {
            self.paralelos
                .push((self.profundidade(), self.rotulos.len(), 0..0));
        }
        self.abrir_escopo();
    }

    pub(super) fn fechar_implicita(&mut self) {
        self.fechar_escopo();
        if let Some(ctx) = self.funcoes.pop() {
            if ctx.implicita {
                self.paralelos.pop();
            }
        }
    }

    /// Os locais de `antes` em diante são o item da volta paralela.
    pub(super) fn marcar_itens_paralelos(&mut self, antes: usize) {
        let fim = self.locais.len();
        if let Some(p) = self.paralelos.last_mut() {
            p.2 = antes..fim;
        }
    }

    /// `sustar` ou `continua` que miraria um laço de fora do corpo paralelo.
    pub(super) fn saida_paralela(&mut self, rotulo: Option<&Rotulo>, palavra: &str, span: Span) {
        let Some(&(_, base, _)) = self.paralelos.last() else {
            return;
        };
        let alvo = match rotulo {
            Some(r) => self
                .rotulos
                .iter()
                .rposition(|x| x.as_deref() == Some(r.nome.as_str())),
            None => self.rotulos.len().checked_sub(1),
        };
        if matches!(alvo, Some(i) if i < base) {
            let d = Diagnostico::erro(
                "E2211",
                format!("`{palavra}` não sai de dentro de `paralelo para cada` para um laço de fora"),
            )
            .em(span, "aqui")
            .explicando("as voltas de um `paralelo para cada` rodam ao mesmo tempo em outros núcleos; elas só podem pular para a próxima volta (`continua`) ou parar o próprio laço paralelo (`sustar`)");
            self.erro(d);
        }
    }

    /// Nome da variável de fora do corpo paralelo que `alvo` mudaria, ou do
    /// item da volta quando `alvo` muda o que está dentro dele (o item é uma
    /// cópia, então a mudança também se perderia). `dentro` diz que `alvo`
    /// é parte de algo (campo, posição), e não a variável inteira.
    fn raiz_externa(&self, alvo: &Expr, dentro: bool) -> Option<(String, bool)> {
        let (limite, _, itens) = self.paralelos.last()?;
        match &alvo.tipo {
            ExprK::Nome(nome) => match self.procurar(nome) {
                Some(Simb::Local(i)) if self.locais[i].profundidade < *limite => {
                    Some((nome.clone(), false))
                }
                Some(Simb::Local(i)) if dentro && itens.contains(&i) => Some((nome.clone(), true)),
                Some(Simb::Global(_)) => Some((nome.clone(), false)),
                _ => None,
            },
            ExprK::Indice(o, _)
            | ExprK::Membro { objeto: o, .. }
            | ExprK::Fatia { objeto: o, .. }
            | ExprK::CampoTupla(o, _)
            | ExprK::Desembrulhar(o) => self.raiz_externa(o, true),
            ExprK::Tupla(itens) => itens.iter().find_map(|e| self.raiz_externa(e, dentro)),
            _ => None,
        }
    }

    fn erro_gravacao_paralela(&mut self, (nome, item): (String, bool), span: Span) {
        let d = if item {
            Diagnostico::erro(
                "E2210",
                format!("dentro de `paralelo para cada` não dá para mudar o conteúdo de `{nome}`, o item da volta"),
            )
            .em(span, "mudança aqui")
            .explicando("cada volta recebe uma cópia do item, então o que ela mudasse nele se perderia e a coleção original ficaria como estava")
            .sugerindo("para mudar os itens, use o `para cada` comum; para calcular algo a partir de cada item, guarde o resultado numa variavel declarada dentro do corpo")
        } else {
            Diagnostico::erro(
                "E2210",
                format!("dentro de `paralelo para cada` não dá para mudar `{nome}`, que é de fora do laço"),
            )
            .em(span, "mudança aqui")
            .explicando("cada volta roda em outro núcleo com uma cópia dos dados, então o que ela mudasse fora do laço se perderia")
            .sugerindo("guarde o resultado numa variável declarada dentro do corpo, ou calcule os valores com `tarefa` e junte com `aguardar`")
        };
        self.erro(d);
    }

    /// Atribuição dentro do corpo paralelo a algo de fora dele.
    pub(super) fn conferir_gravacao_paralela(&mut self, alvo: &Expr) {
        if let Some(raiz) = self.raiz_externa(alvo, false) {
            self.erro_gravacao_paralela(raiz, alvo.span);
        }
    }

    /// `v.adicionar(x)` (e outros métodos que mudam a coleção) numa coleção
    /// de fora do corpo paralelo.
    pub(super) fn conferir_metodo_paralelo(&mut self, objeto: &Expr, rec: Receptor, nome: &str) {
        if self.paralelos.is_empty() {
            return;
        }
        if !matches!(
            rec,
            Receptor::Vetor | Receptor::Dicionario | Receptor::Conjunto
        ) {
            return;
        }
        if !METODOS_QUE_MUDAM.contains(&sem_acentos(nome).as_str()) {
            return;
        }
        if let Some(raiz) = self.raiz_externa(objeto, true) {
            self.erro_gravacao_paralela(raiz, objeto.span);
        }
    }

    /// `tarefa f(x)`: o tipo é `Tarefa<T>`, com `T` o que `f` devolve.
    pub(super) fn expr_tarefa(
        &mut self,
        e: &Expr,
        chamada: &Expr,
        esperado: Option<&Tipo>,
    ) -> Tipo {
        self.exigir_nivel(Nivel::Completo, e.span, "tarefa");
        if !matches!(chamada.tipo, ExprK::Chamada { .. }) {
            let d = Diagnostico::erro("E2212", "`tarefa` precisa de uma chamada de função")
                .em(chamada.span, "isto não é uma chamada")
                .explicando(
                    "a tarefa roda a função em outro núcleo e devolve o resultado em `aguardar`",
                )
                .sugerindo("escreva a chamada inteira: `var t = tarefa calcular(v)`");
            self.erro(d);
        }
        let interno = esperado.and_then(|t| match self.res(t) {
            Tipo::Tarefa(t) => Some(*t),
            _ => None,
        });
        self.abrir_implicita(false);
        let t = self.expr(chamada, interno.as_ref());
        self.fechar_implicita();
        Tipo::Tarefa(Box::new(t))
    }

    /// `aguardar t`: espera a tarefa e dá o valor que a função devolveu.
    pub(super) fn expr_aguardar(
        &mut self,
        e: &Expr,
        tarefa: &Expr,
        esperado: Option<&Tipo>,
    ) -> Tipo {
        self.exigir_nivel(Nivel::Completo, e.span, "aguardar");
        let esperado = esperado.map(|t| Tipo::Tarefa(Box::new(t.clone())));
        let t = self.valor(tarefa, esperado.as_ref());
        match self.res(&t) {
            Tipo::Tarefa(t) => *t,
            t if t.eh_aberto() => Tipo::Qualquer,
            t => {
                let d = Diagnostico::erro(
                    "E2212",
                    format!("`aguardar` espera uma tarefa, mas isto é {t}"),
                )
                .em(tarefa.span, format!("isto é {t}"))
                .sugerindo(
                    "crie a tarefa com `var t = tarefa calcular(v)` e depois use `aguardar t`",
                );
                self.erro(d);
                Tipo::Erro
            }
        }
    }
}
