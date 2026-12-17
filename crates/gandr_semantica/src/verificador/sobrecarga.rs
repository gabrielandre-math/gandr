//! Sobrecarga: escolha, entre as versões de um método ou construtor, da que
//! serve aos argumentos da chamada, como no C#. Uma versão vence a outra
//! quando cada argumento casa com ela pelo menos tão bem e algum casa melhor:
//! o tipo igual vence uma conversão (`inteiro` para `real`), a classe mais
//! próxima vence a mãe, e um tipo conhecido vence `qualquer`.

use super::poo::*;
use super::*;

/// Tipo de cada argumento, calculado antes da escolha, e o nome, se houver.
struct ArgVisto {
    nome: Option<String>,
    tipo: Tipo,
    lambda: bool,
    /// `...lista`: só cabe inteira no parâmetro variádico.
    espalhado: bool,
}

impl<'c> Verificador<'c> {
    /// Escolhe a versão; com uma só, devolve ela sem olhar os argumentos
    /// (os erros saem como antes, de `verificar_args`). Sem versão que sirva,
    /// ou com duas igualmente boas, mostra o erro, confere os argumentos sem
    /// tipo esperado e devolve `None`.
    pub(super) fn escolher_versao(
        &mut self,
        e: &Expr,
        versoes: Vec<InfoMetodo>,
        args: &[Arg],
        exibido: &str,
        span: Span,
    ) -> Option<InfoMetodo> {
        if versoes.len() <= 1 {
            return versoes.into_iter().next();
        }
        let vistos = self.tipos_dos_argumentos(args);
        let mut aplicaveis: Vec<(InfoMetodo, Vec<u32>)> = Vec::new();
        for v in &versoes {
            if let Some(custos) = self.custos(&v.sig, &vistos) {
                aplicaveis.push((v.clone(), custos));
            }
        }
        let melhores: Vec<usize> = (0..aplicaveis.len())
            .filter(|&i| {
                (0..aplicaveis.len()).all(|j| i == j || !domina(&aplicaveis[j].1, &aplicaveis[i].1))
            })
            .collect();
        if melhores.len() == 1 {
            let mt = aplicaveis.swap_remove(melhores[0]).0;
            self.a.sobrecargas.insert(e.id, mt.interno.clone());
            return Some(mt);
        }
        let tipos_args: Vec<String> = vistos
            .iter()
            .map(|a| {
                if a.lambda {
                    "função".to_string()
                } else {
                    self.res(&a.tipo).to_string()
                }
            })
            .collect();
        let d = if aplicaveis.is_empty() {
            let lista: Vec<String> = versoes
                .iter()
                .map(|v| assinatura_exibida(exibido, v))
                .collect();
            Diagnostico::erro(
                "E2104",
                format!(
                    "nenhuma versão de `{exibido}` recebe ({})",
                    tipos_args.join(", ")
                ),
            )
            .em(span, "argumentos sem versão")
            .com_nota(format!("versões: {}", lista.join(", ")))
            .sugerindo("confira a quantidade e os tipos dos argumentos")
        } else {
            let a = assinatura_exibida(exibido, &aplicaveis[melhores[0]].0);
            let b = assinatura_exibida(exibido, &aplicaveis[melhores[1]].0);
            Diagnostico::erro(
                "E2103",
                format!("a chamada serve tanto a `{a}` quanto a `{b}`, e nenhuma é melhor"),
            )
            .em(span, "chamada ambígua")
            .explicando(format!(
                "os argumentos são ({}) e casam igualmente bem com as duas versões",
                tipos_args.join(", ")
            ))
            .sugerindo("converta um argumento para o tipo da versão desejada, como `real(x)`")
        };
        self.erro(d);
        for a in args {
            self.valor(&a.valor, None);
        }
        None
    }

    /// Calcula o tipo de cada argumento sem deixar rastro: os erros e as
    /// ligações de variáveis de tipo voltam ao que eram (a conferência de
    /// verdade vem depois, com o tipo esperado da versão escolhida).
    fn tipos_dos_argumentos(&mut self, args: &[Arg]) -> Vec<ArgVisto> {
        let n_diag = self.a.diagnosticos.len();
        let subst = self.ctx.subst.clone();
        let mut v = Vec::new();
        for a in args {
            let lambda = matches!(a.valor.tipo, ExprK::Lambda(_));
            let tipo = if lambda {
                Tipo::Qualquer
            } else {
                let t = self.valor(&a.valor, None);
                self.res(&t)
            };
            v.push(ArgVisto {
                nome: a.nome.as_ref().map(|(n, _)| n.clone()),
                tipo,
                lambda,
                espalhado: a.espalhar.is_some(),
            });
        }
        self.a.diagnosticos.truncate(n_diag);
        self.ctx.subst = subst;
        v
    }

    /// Custo de cada parâmetro da versão (menor é melhor), ou `None` se a
    /// versão não aceita os argumentos. O último número conta se a versão
    /// precisou dos valores padrão ou do variádico, que perdem no empate.
    fn custos(&mut self, sig: &Assinatura, args: &[ArgVisto]) -> Option<Vec<u32>> {
        let n = sig.params.len();
        let mut por_param: Vec<Option<usize>> = vec![None; n];
        let mut extras: Vec<usize> = Vec::new();
        let mut posicional = 0usize;
        for (i, a) in args.iter().enumerate() {
            if a.espalhado {
                match sig.variadico {
                    Some(v) if posicional == v && extras.is_empty() && a.nome.is_none() => {
                        extras.push(i);
                        continue;
                    }
                    _ => return None,
                }
            }
            if extras.iter().any(|&k| args[k].espalhado) && a.nome.is_none() {
                return None;
            }
            match &a.nome {
                None => match sig.variadico {
                    Some(v) if posicional >= v => extras.push(i),
                    _ => {
                        if posicional >= n {
                            return None;
                        }
                        por_param[posicional] = Some(i);
                        posicional += 1;
                    }
                },
                Some(nome) => {
                    let alvo = sem_acentos(nome);
                    let p = sig
                        .params
                        .iter()
                        .position(|p| sem_acentos(&p.nome) == alvo)?;
                    if por_param[p].is_some() || Some(p) == sig.variadico {
                        return None;
                    }
                    por_param[p] = Some(i);
                }
            }
        }
        let mut custos = Vec::new();
        let mut padroes = 0u32;
        for (k, p) in sig.params.iter().enumerate() {
            match por_param[k] {
                Some(i) => custos.push(self.custo(&args[i], &p.tipo)?),
                None if Some(k) == sig.variadico => padroes += 1,
                None if p.opcional => padroes += 1,
                None => return None,
            }
        }
        if let Some(v) = sig.variadico {
            // o tipo do variádico na assinatura já é o de cada valor
            let el = sig.params[v].tipo.clone();
            for i in extras {
                let para = if args[i].espalhado {
                    Tipo::Vetor(Box::new(el.clone()))
                } else {
                    el.clone()
                };
                custos.push(self.custo(&args[i], &para)?);
            }
        }
        custos.push(padroes);
        Some(custos)
    }

    fn custo(&mut self, a: &ArgVisto, para: &Tipo) -> Option<u32> {
        let para = self.res(para);
        if a.lambda {
            return match para {
                Tipo::Funcao(..) => Some(0),
                Tipo::Qualquer | Tipo::Var(_) | Tipo::Generico(..) => Some(3),
                _ => None,
            };
        }
        let de = self.res(&a.tipo);
        if de == para {
            return Some(0);
        }
        let subst = self.ctx.subst.clone();
        let ok = self.atribuivel(&de, &para);
        self.ctx.subst = subst;
        if !ok {
            return None;
        }
        Some(match (&de, &para) {
            (Tipo::Qualquer | Tipo::Erro | Tipo::Nunca, _) => 3,
            (_, Tipo::Qualquer | Tipo::Erro) => 6,
            (Tipo::Var(_) | Tipo::Generico(..), _) | (_, Tipo::Var(_) | Tipo::Generico(..)) => 4,
            (Tipo::Objeto(x), Tipo::Objeto(y)) => {
                let anc = self.ctx.ancestrais(x.id);
                1 + anc.iter().position(|c| *c == y.id).unwrap_or(anc.len()) as u32
            }
            (Tipo::Inteiro, Tipo::Real) => 1,
            (Tipo::Inteiro, _) => 2,
            (_, Tipo::Opcional(_)) => 2,
            _ => 1,
        })
    }
}

/// `a` é melhor que `b`: não perde em nenhum argumento e ganha em algum.
fn domina(a: &[u32], b: &[u32]) -> bool {
    if a.len() != b.len() {
        // o variádico muda a quantidade: compara só o número final
        return a.last() < b.last();
    }
    a.iter().zip(b).all(|(x, y)| x <= y) && a.iter().zip(b).any(|(x, y)| x < y)
}

/// `area(largura: real, altura: real)`, para as mensagens.
pub(super) fn assinatura_exibida(nome: &str, m: &InfoMetodo) -> String {
    let ps: Vec<String> = m
        .sig
        .params
        .iter()
        .map(|p| {
            if p.nome.starts_with('#') {
                p.tipo.to_string()
            } else {
                format!("{}: {}", p.nome, p.tipo)
            }
        })
        .collect();
    format!("{nome}({})", ps.join(", "))
}
