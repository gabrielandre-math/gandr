//! Bloco `externo "biblioteca" { ... }`: as funções viram globais com a
//! assinatura dada; o verificador confere se os tipos cabem na FFI.

use super::*;
use crate::externo::{tipo_c, TipoC, MAX_PARAMETROS, TIPOS_ACEITOS};
use gandr_sintaxe::ast::Externo;

impl Verificador<'_> {
    /// Declara as funções do bloco (antes das instruções, como as funções comuns).
    pub(super) fn declarar_externo(&mut self, e: &Externo) {
        for f in &e.funcoes {
            let params = f
                .params
                .iter()
                .map(|p| ParamSig {
                    nome: p.decl.nome.clone(),
                    tipo: p
                        .tipo
                        .as_ref()
                        .and_then(tipo_c)
                        .map(TipoC::tipo)
                        .unwrap_or(Tipo::Erro),
                    opcional: false,
                    faixa: None,
                })
                .collect();
            let retorno = match &f.retorno {
                None => Tipo::Vazio,
                Some(t) => tipo_c(t).map(TipoC::tipo).unwrap_or(Tipo::Erro),
            };
            let sig = Rc::new(Assinatura {
                params,
                retorno,
                variadico: None,
            });
            self.assinaturas.insert(f.id, sig.clone());
            let decl = f.nome.as_ref().unwrap();
            self.declarar(decl, sig.tipo(), true, false, false, Some(sig));
        }
    }

    /// Confere o bloco no lugar dele (os erros saem uma vez só).
    pub(super) fn instr_externo(&mut self, e: &Externo, span: Span) {
        self.exigir_nivel(
            Nivel::Completo,
            span,
            "`externo` (funções de bibliotecas nativas)",
        );
        if !self.no_topo() {
            let d = Diagnostico::erro("E2191", "`externo` só pode aparecer no topo do arquivo")
                .em(span, "dentro de um bloco ou função")
                .explicando("as funções da biblioteca viram funções do arquivo inteiro, como as declaradas no topo")
                .sugerindo("mova o bloco `externo` para fora de funções e blocos");
            self.erro(d);
        }
        if e.biblioteca.trim().is_empty() {
            let d = Diagnostico::erro("E2191", "falta o nome da biblioteca")
                .em(e.span_biblioteca, "nome vazio")
                .sugerindo("escreva o nome da biblioteca, por exemplo externo \"m\" para a libm");
            self.erro(d);
        }
        for f in &e.funcoes {
            let nome = f.nome.as_ref().map(|d| d.nome.as_str()).unwrap_or("");
            if f.params.len() > MAX_PARAMETROS {
                let s = f.params[MAX_PARAMETROS].decl.span;
                let d = Diagnostico::erro(
                    "E2191",
                    format!(
                        "a função externa `{nome}` tem {} parâmetros; o máximo é {MAX_PARAMETROS}",
                        f.params.len()
                    ),
                )
                .em(s, "parâmetro a mais")
                .explicando("a chamada às bibliotecas nativas usa uma tabela fixa de formas de função, que vai até 6 argumentos")
                .sugerindo("escreva em C uma função de apoio com menos parâmetros (por exemplo recebendo uma estrutura) e declare essa");
                self.erro(d);
            }
            for p in &f.params {
                if p.padrao.is_some() || p.variadico {
                    let (o_que, por_que) = if p.variadico {
                        ("`...` (vários argumentos)", "funções como printf, que aceitam quantos argumentos vierem, não são suportadas: a tabela de chamadas precisa saber o tipo de cada argumento")
                    } else {
                        ("valor padrão", "a função em C não conhece valores padrão: ela recebe sempre todos os argumentos, um por um")
                    };
                    let d = Diagnostico::erro(
                        "E2191",
                        format!("parâmetro de função externa não pode ter {o_que}"),
                    )
                    .em(p.decl.span, format!("`{}`", p.decl.nome))
                    .explicando(por_que)
                    .sugerindo("declare cada parâmetro com o tipo, sem `= valor` nem `...`");
                    self.erro(d);
                }
                match &p.tipo {
                    None => {
                        let d = Diagnostico::erro(
                            "E2190",
                            format!("o parâmetro `{}` precisa de tipo", p.decl.nome),
                        )
                        .em(p.decl.span, "sem tipo")
                        .explicando(format!(
                            "a máquina precisa saber como passar cada argumento para o C; os tipos aceitos são {TIPOS_ACEITOS}"
                        ))
                        .sugerindo(format!("escreva por exemplo `{}: inteiro`", p.decl.nome));
                        self.erro(d);
                    }
                    Some(t) => match tipo_c(t) {
                        Some(TipoC::Vazio) | None => self.erro_tipo_externo(t, false),
                        Some(_) => {}
                    },
                }
            }
            if let Some(t) = &f.retorno {
                if tipo_c(t).is_none() {
                    self.erro_tipo_externo(t, true);
                }
            }
        }
    }

    fn erro_tipo_externo(&mut self, t: &TipoAst, retorno: bool) {
        let onde = if retorno { "retorno" } else { "parâmetro" };
        let d = Diagnostico::erro(
            "E2190",
            format!("tipo não suportado no {onde} de uma função externa"),
        )
        .em(t.span(), "este tipo não passa para o C")
        .explicando(format!(
            "na fronteira com a biblioteca nativa só passam {TIPOS_ACEITOS}: inteiro é o long long do C, inteiro32 é o int, real é o double, texto é um const char * terminado em zero e lógico é um int"
        ))
        .sugerindo("converta antes e depois da chamada, ou escreva em C uma função de apoio com esses tipos");
        self.erro(d);
    }
}
