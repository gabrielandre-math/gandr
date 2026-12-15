//! Compreensões de vetor, dicionário e conjunto:
//! `[x * x para cada x em 0..10 se x % 2 == 0]`.

use super::*;

impl<'c> Verificador<'c> {
    pub(super) fn tipo_compreensao(
        &mut self,
        e: &Expr,
        c: &Compreensao,
        esperado: Option<&Tipo>,
    ) -> Tipo {
        self.exigir_nivel(Nivel::Algoritmos2, e.span, "compreensão");
        let (el_esp, val_esp) = match (c.colecao, esperado.map(|t| self.res(t))) {
            (TipoColecao::Vetor, Some(Tipo::Vetor(t)))
            | (TipoColecao::Conjunto, Some(Tipo::Conjunto(t))) => (Some(*t), None),
            (TipoColecao::Dicionario, Some(Tipo::Dicionario(k, v))) => (Some(*k), Some(*v)),
            _ => (None, None),
        };
        self.abrir_escopo();
        for cl in &c.clausulas {
            match cl {
                Clausula::Para { alvo, iteravel } => {
                    let elem = self.elemento_de(alvo, iteravel);
                    self.declarar_alvo(alvo, elem, false, true);
                }
                Clausula::Se(cond) => self.condicao(cond, "se"),
            }
        }
        let el = self.valor_esperado(&c.elemento, el_esp);
        let r = match c.colecao {
            TipoColecao::Vetor => Tipo::Vetor(Box::new(el)),
            TipoColecao::Conjunto => Tipo::Conjunto(Box::new(el)),
            TipoColecao::Dicionario => {
                let v = match &c.valor {
                    Some(v) => self.valor_esperado(v, val_esp),
                    None => Tipo::Erro,
                };
                Tipo::Dicionario(Box::new(el), Box::new(v))
            }
        };
        self.fechar_escopo();
        r
    }

    /// Tipo de `e`; se havia um tipo esperado e o valor cabe nele, fica o esperado
    /// (com a conversão de inteiro para real, se precisar).
    fn valor_esperado(&mut self, e: &Expr, esperado: Option<Tipo>) -> Tipo {
        let t = self.valor(e, esperado.as_ref());
        match esperado {
            Some(esp) if self.atribuivel(&t, &esp) => {
                self.coagir(e, &t, &esp);
                esp
            }
            _ => t,
        }
    }

    /// Tipo de cada valor que `para cada alvo em iteravel` produz (as mesmas
    /// regras do laço `para cada`).
    fn elemento_de(&mut self, alvo: &Alvo, iteravel: &Expr) -> Tipo {
        let t = self.valor(iteravel, None);
        match self.res(&t) {
            Tipo::Vetor(e) | Tipo::Conjunto(e) => *e,
            Tipo::Texto => Tipo::Caractere,
            Tipo::Intervalo => Tipo::Inteiro,
            Tipo::Objeto(r) => self.elemento_iteravel(&r, iteravel.span),
            Tipo::Dicionario(k, _) if matches!(alvo, Alvo::Nome(_)) => {
                self.a.para_chaves.insert(iteravel.id);
                *k
            }
            Tipo::Dicionario(k, v) => Tipo::Tupla(vec![*k, *v]),
            t if t.eh_aberto() => Tipo::Qualquer,
            t => {
                let d = Diagnostico::erro(
                    "E2014",
                    format!("não dá para percorrer {t} com `para cada`"),
                )
                .em(iteravel.span, format!("isto é {t}"))
                .explicando("`para cada` percorre vetores, textos, dicionários e intervalos");
                self.erro(d);
                Tipo::Erro
            }
        }
    }
}
