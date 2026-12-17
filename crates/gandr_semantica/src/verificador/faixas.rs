//! Tipos numéricos com tamanho (`int`, `long`, `short`, `byte`, `sbyte`,
//! `ushort`, `uint`, `float` e `double`).
//!
//! São apelidos de `inteiro` e `real` com a faixa do C#. Cada lugar declarado
//! com um deles (variável, parâmetro, campo, retorno e elemento de vetor)
//! guarda a faixa ao lado do tipo. Ao guardar um valor ali:
//!
//! - uma constante fora da faixa é um erro (E2105), como o CS0031 do C#;
//! - um real escrito com mais casas do que o `float` guarda ganha um aviso
//!   (W0114);
//! - qualquer outro valor é marcado para a máquina conferir antes de guardar
//!   (`faixas_valor`, ou `faixas_alvo` em `x += v` e `x++`), e o estouro vira
//!   o erro E3026, como num bloco `checked` do C#.
//!
//! Um valor que já vem de um lugar com a mesma faixa não é conferido de novo.

use super::*;
use gandr_diagnosticos::numeros::{perde_casas_no_float, real_escrito, Largura};

/// Faixa de um tipo escrito: `byte`, `int[]`, `short?`, `float[][]`.
pub(super) fn faixa_de_ast(t: &TipoAst) -> Option<Faixa> {
    match t {
        TipoAst::Nome {
            nome, argumentos, ..
        } if argumentos.is_empty() => Largura::do_nome(nome).map(|largura| Faixa {
            largura,
            profundidade: 0,
        }),
        TipoAst::Vetor(t, _) => faixa_de_ast(t).map(|f| Faixa {
            profundidade: f.profundidade + 1,
            ..f
        }),
        TipoAst::Opcional(t, _) => faixa_de_ast(t),
        _ => None,
    }
}

/// Constante numérica escrita direto no programa (`300`, `-5`, `3.14`).
enum Constante {
    Inteiro(i64),
    Real(f64),
}

fn constante(e: &Expr) -> Option<Constante> {
    match &e.tipo {
        ExprK::Inteiro(n) => Some(Constante::Inteiro(*n)),
        ExprK::Real(x) => Some(Constante::Real(*x)),
        ExprK::Unaria(OpUn::Neg, x) => match constante(x)? {
            Constante::Inteiro(n) => n.checked_neg().map(Constante::Inteiro),
            Constante::Real(x) => Some(Constante::Real(-x)),
        },
        _ => None,
    }
}

impl<'c> Verificador<'c> {
    /// Guarda a faixa de uma declaração (e da global, se for do topo).
    pub(super) fn registrar_faixa(&mut self, d: &Decl, f: Option<Faixa>) {
        let Some(f) = f else { return };
        self.a.faixas_decl.insert(d.id, f);
        if let Some(&g) = self.a.globais_decl.get(&d.id) {
            self.ctx.faixas_global.insert(g, f);
        }
    }

    /// Faixa que a expressão tem pela declaração do lugar de onde vem.
    pub(super) fn faixa_de_expr(&self, e: &Expr) -> Option<Faixa> {
        match &e.tipo {
            ExprK::Nome(_) => match self.a.refs.get(&e.id)? {
                Ref::Local(d) => self.a.faixas_decl.get(d).copied(),
                Ref::Global(g) => self.ctx.faixas_global.get(g).copied(),
                Ref::Nativa(_) => None,
            },
            ExprK::Indice(c, _) => self.faixa_de_expr(c).and_then(Faixa::dentro),
            ExprK::Membro { .. } => self.a.faixas_membro.get(&e.id).copied(),
            ExprK::Desembrulhar(x) => self.faixa_de_expr(x),
            ExprK::Chamada { funcao, .. } => match &funcao.tipo {
                ExprK::Nome(n) if matches!(self.a.refs.get(&funcao.id), Some(Ref::Nativa(_))) => {
                    Largura::do_nome(n).map(|largura| Faixa {
                        largura,
                        profundidade: 0,
                    })
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// Faixa do campo `objeto.nome`, se ele foi declarado com tamanho.
    pub(super) fn faixa_do_campo(&self, objeto: &Expr, nome: &str) -> Option<Faixa> {
        let t = self.res(self.a.tipos.get(&objeto.id)?);
        let (lista, _) = match &t {
            Tipo::Objeto(r) => (&self.ctx.classes.get(r.id as usize)?.campos, r.id),
            Tipo::Classe(r) => (&self.ctx.classes.get(r.id as usize)?.estaticos, r.id),
            _ => return None,
        };
        let f = lista.iter().find(|f| f.nome == nome)?;
        self.ctx
            .faixas_campo
            .get(&(f.dona, nome.to_string()))
            .copied()
    }

    /// Anota a faixa do campo lido ou alterado em `obj.campo`.
    pub(super) fn notar_faixa_membro(&mut self, e: &Expr, objeto: &Expr, nome: &str) {
        if let Some(f) = self.faixa_do_campo(objeto, nome) {
            self.a.faixas_membro.insert(e.id, f);
        }
    }

    /// Valor guardado num lugar com tamanho: confere as constantes agora e
    /// marca o resto para a máquina conferir ao rodar.
    pub(super) fn conferir_faixa(&mut self, valor: &Expr, f: Faixa) {
        if !f.largura.confere() || self.faixa_de_expr(valor).is_some_and(|g| g.cabe_em(f)) {
            return;
        }
        if !self.conferir_constantes(valor, f) {
            self.a.faixas_valor.insert(valor.id, f);
        }
    }

    /// Confere as constantes de um valor guardado num lugar com tamanho e
    /// devolve verdadeiro quando o valor inteiro já foi conferido (uma
    /// constante, ou um vetor literal só de constantes).
    pub(super) fn conferir_constantes(&mut self, valor: &Expr, f: Faixa) -> bool {
        if !f.largura.confere() {
            return true;
        }
        if f.profundidade > 0 {
            return match &valor.tipo {
                ExprK::Vetor(itens) => {
                    let dentro = f.dentro().unwrap();
                    let mut todos = true;
                    for it in itens {
                        if !self.conferir_constantes(it, dentro) {
                            todos = false;
                        }
                    }
                    todos
                }
                ExprK::Nulo => true,
                _ => false,
            };
        }
        let l = f.largura;
        match constante(valor) {
            Some(Constante::Inteiro(n)) if !l.eh_real() => {
                if !l.cabe_inteiro(n) {
                    let d = Diagnostico::erro(
                        "E2105",
                        format!("{n} não cabe em {} ({})", l.nome(), l.faixa_escrita()),
                    )
                    .em(valor.span, format!("fora da faixa de {}", l.nome()))
                    .explicando(format!(
                        "{} é um inteiro de {} bits; o C# também recusa esta constante (CS0031)",
                        l.nome(),
                        l.bits()
                    ))
                    .sugerindo(sugestao_tipo_maior(n));
                    self.erro(d);
                }
                true
            }
            Some(Constante::Inteiro(_)) => true,
            Some(Constante::Real(x)) if l == Largura::Float => {
                if !l.cabe_real(x) {
                    let d = Diagnostico::erro(
                        "E2105",
                        format!(
                            "{} não cabe em float ({})",
                            real_escrito(x),
                            l.faixa_escrita()
                        ),
                    )
                    .em(valor.span, "fora da faixa de float")
                    .explicando("float é um real de 32 bits; o C# também recusa esta constante")
                    .sugerindo("use double ou real");
                    self.erro(d);
                } else if let Some(fica) = perde_casas_no_float(x) {
                    let d = Diagnostico::aviso(
                        "W0114",
                        format!("float guarda cerca de 7 dígitos; em C#, {x} vira {fica}"),
                    )
                    .em(valor.span, format!("em C# seria {fica}"))
                    .explicando("o Gandr guarda o float com a precisão do real, mas o programa traduzido para C# ou Java perde as últimas casas")
                    .sugerindo("use double (ou real) quando precisar de todas as casas");
                    self.erro(d);
                }
                true
            }
            Some(Constante::Real(_)) => true,
            None => false,
        }
    }

    /// `retorna v` numa função com retorno de tamanho. Um vetor devolvido só
    /// tem as constantes conferidas: os elementos já passaram pelas
    /// conferências de quem os guardou.
    pub(super) fn conferir_faixa_retorno(&mut self, v: &Expr) {
        let Some(f) = self.funcoes.last().and_then(|c| c.faixa_retorno) else {
            return;
        };
        if f.profundidade == 0 {
            self.conferir_faixa(v, f);
        } else {
            self.conferir_constantes(v, f);
        }
    }

    /// `v.adicionar(x)`, `v.empilhar(x)` e `v.inserir(i, x)` num vetor com
    /// tamanho conferem os elementos novos.
    pub(super) fn conferir_faixa_metodo(&mut self, objeto: &Expr, metodo: &str, args: &[Arg]) {
        let Some(f) = self.faixa_de_expr(objeto).and_then(Faixa::dentro) else {
            return;
        };
        let itens: &[Arg] = match metodo {
            "adicionar" | "empilhar" => args,
            "inserir" if args.len() == 2 => &args[1..],
            _ => return,
        };
        for a in itens {
            self.conferir_faixa(&a.valor, f);
        }
    }
}

fn sugestao_tipo_maior(n: i64) -> String {
    let maior = [Largura::Short, Largura::UShort, Largura::Int, Largura::UInt]
        .into_iter()
        .find(|l| l.cabe_inteiro(n));
    match maior {
        Some(l) => format!("use um tipo maior, como {} (ou inteiro)", l.nome()),
        None => "use long ou inteiro, que têm 64 bits".into(),
    }
}
