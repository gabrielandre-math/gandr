//! Desestruturação de vetor (`var [a, b, ...resto] = v`) e de registro ou
//! objeto (`var {nome, idade} = pessoa`).

use super::*;

impl<'c> Verificador<'c> {
    pub(super) fn desestruturar_vetor(
        &mut self,
        itens: &[Alvo],
        resto: Option<&Decl>,
        span: Span,
        tipo: Tipo,
        constante: bool,
        laco: bool,
    ) {
        self.exigir_nivel(Nivel::Algoritmos2, span, "desestruturar vetor");
        let elem = match self.res(&tipo) {
            Tipo::Vetor(t) => *t,
            t if t.eh_aberto() => Tipo::Qualquer,
            t => {
                let d = Diagnostico::erro("E2062", format!("{t} não pode ser separado com `[ ]`"))
                    .em(span, "isto separa um vetor")
                    .explicando(
                        "`var [a, b, ...resto] = v` pega os primeiros elementos de um vetor",
                    )
                    .sugerindo(match t {
                        Tipo::Tupla(_) => "para tuplas use parênteses: `var (a, b) = t`",
                        Tipo::Objeto(_) => "para campos use chaves: `var {nome, idade} = r`",
                        _ => "o valor à direita do `=` precisa ser um vetor",
                    });
                self.erro(d);
                Tipo::Erro
            }
        };
        for a in itens {
            self.declarar_alvo(a, elem.clone(), constante, laco);
        }
        if let Some(r) = resto {
            let t = match elem {
                Tipo::Erro => Tipo::Erro,
                e => Tipo::Vetor(Box::new(e)),
            };
            self.declarar(r, t, constante, laco, false, None);
        }
    }

    pub(super) fn desestruturar_registro(
        &mut self,
        campos: &[CampoAlvo],
        span: Span,
        tipo: Tipo,
        constante: bool,
        laco: bool,
    ) {
        self.exigir_nivel(Nivel::Algoritmos2, span, "desestruturar registro");
        let t = self.res(&tipo);
        let objeto = matches!(t, Tipo::Objeto(_));
        if !objeto && !t.eh_aberto() {
            let d = Diagnostico::erro(
                "E2062",
                format!("{t} não tem campos para separar com `{{ }}`"),
            )
            .em(span, "isto separa campos de um registro ou objeto")
            .explicando("`var {nome, idade} = pessoa` lê os campos `nome` e `idade` de `pessoa`")
            .sugerindo(match t {
                Tipo::Vetor(_) => "para vetores use colchetes: `var [a, b] = v`",
                Tipo::Tupla(_) => "para tuplas use parênteses: `var (a, b) = t`",
                _ => "o valor à direita do `=` precisa ser um registro ou um objeto",
            });
            self.erro(d);
        }
        // `membro_poo` não olha a expressão do objeto; uma vazia basta
        let vazio = Expr {
            id: Id::MAX,
            tipo: ExprK::Invalida,
            span,
        };
        for c in campos {
            let tc = if objeto {
                self.membro_poo(&t, &vazio, &c.campo, c.span)
                    .unwrap_or(Tipo::Erro)
            } else if t.eh_aberto() {
                Tipo::Qualquer
            } else {
                Tipo::Erro
            };
            self.declarar_alvo(&c.alvo, tc, constante, laco);
        }
    }
}
