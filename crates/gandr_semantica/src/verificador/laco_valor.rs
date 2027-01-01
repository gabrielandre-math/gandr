//! Laços usados como valor: `var achou = para cada x em v { se x > 10 { sustar x } } senão { -1 }`.

use super::*;

/// Um laço usado como valor que está sendo verificado.
pub(super) struct LacoValor {
    /// Posição do laço na pilha de rótulos (`Verificador::rotulos`).
    indice: usize,
    /// Os `sustar valor` que saem dele.
    tipos: Vec<(Tipo, Span, Id)>,
    /// Algum `sustar` sem valor sai dele (o valor é nulo).
    nulo: bool,
    esperado: Option<Tipo>,
}

impl<'c> Verificador<'c> {
    pub(super) fn tipo_laco(
        &mut self,
        laco: &Instr,
        senao: Option<&Expr>,
        esperado: Option<&Tipo>,
    ) -> Tipo {
        let esperado = esperado.map(|t| match self.res(t) {
            Tipo::Opcional(t) => *t,
            t => t,
        });
        self.lacos_valor.push(LacoValor {
            indice: self.rotulos.len(),
            tipos: Vec::new(),
            nulo: false,
            esperado: esperado.clone(),
        });
        self.instrucao(laco);
        let lv = self.lacos_valor.pop().expect("laço usado como valor");
        let (mut tipos, mut nulo) = (lv.tipos, lv.nulo);
        match senao {
            Some(s) => {
                let t = self.valor(s, esperado.as_ref());
                tipos.push((t, s.span, s.id));
            }
            None => nulo = true,
        }
        let mut r: Option<Tipo> = None;
        for (t, span, _) in &tipos {
            r = match r {
                None => Some(t.clone()),
                Some(a) => match self.unir(&a, t) {
                    Some(u) => Some(u),
                    None => {
                        let (a, b) = (self.res(&a), self.res(t));
                        let d = Diagnostico::erro(
                            "E2061",
                            format!("o laço dá valores de tipos diferentes: {a} e {b}"),
                        )
                        .em(*span, format!("isto é {b}"))
                        .explicando("todos os `sustar valor` e o `senao` de um laço usado como valor precisam dar o mesmo tipo");
                        self.erro(d);
                        return Tipo::Erro;
                    }
                },
            };
        }
        let r = r.unwrap_or(Tipo::Nulo);
        for (t, _, id) in &tipos {
            self.coagir_id(*id, t, &r);
        }
        if nulo {
            Tipo::opcional(r)
        } else {
            r
        }
    }

    /// Qual entrada de `lacos_valor` um `sustar` (com ou sem rótulo) interrompe.
    fn laco_valor_alvo(&self, rotulo: Option<&Rotulo>) -> Option<usize> {
        let i = match rotulo {
            None => self.rotulos.len().checked_sub(1)?,
            Some(r) => self
                .rotulos
                .iter()
                .rposition(|x| x.as_deref() == Some(r.nome.as_str()))?,
        };
        self.lacos_valor.iter().rposition(|l| l.indice == i)
    }

    pub(super) fn sustar_com_valor(&mut self, valor: &Expr, rotulo: Option<&Rotulo>) {
        match self.laco_valor_alvo(rotulo) {
            Some(k) => {
                let esperado = self.lacos_valor[k].esperado.clone();
                let t = self.valor(valor, esperado.as_ref());
                self.lacos_valor[k].tipos.push((t, valor.span, valor.id));
            }
            None => {
                self.valor(valor, None);
                let mut d = Diagnostico::erro(
                    "E2061",
                    "`sustar` com valor só funciona num laço usado como valor",
                )
                .em(valor.span, "este valor não tem para onde ir")
                .sugerindo(
                    "guarde o laço numa variável: `var r = para cada x em v { ... sustar x }`",
                );
                if let ExprK::Nome(n) = &valor.tipo {
                    d = d.com_nota(format!(
                        "se `{n}` era um rótulo, nenhum laço em volta tem esse nome"
                    ));
                }
                self.erro(d);
            }
        }
    }

    /// `sustar` sem valor num laço usado como valor: o valor do laço é nulo.
    pub(super) fn sustar_sem_valor(&mut self, rotulo: Option<&Rotulo>) {
        if let Some(k) = self.laco_valor_alvo(rotulo) {
            self.lacos_valor[k].nulo = true;
        }
    }
}
