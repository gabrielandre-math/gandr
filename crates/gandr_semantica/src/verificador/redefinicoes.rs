//! Redefinição de funções globais da biblioteca: `var tamanho = 3` no topo
//! apagaria `tamanho(...)` do resto do arquivo, então só vale com
//! `substituir` escrito na frente. Aqui também fica a variável de um bloco
//! que esconde uma global (W0102).

use super::*;

/// Erros (E2064) e avisos (W0111) das declarações do topo do arquivo.
pub(super) fn redefinicoes(programa: &Programa) -> Vec<Diagnostico> {
    let mut saida = Vec::new();
    // as exportadas ficam de fora: quem importa escolhe o nome (`util.somar`)
    for i in &programa.instrucoes {
        let (d, funcao) = match &i.tipo {
            InstrK::Var {
                alvo: Alvo::Nome(d),
                ..
            } => (d, false),
            InstrK::Funcao(f) => match &f.nome {
                Some(d) => (d, true),
                None => continue,
            },
            _ => continue,
        };
        let marcada = programa.substituidos.contains(&d.id);
        let da_biblioteca = NATIVAS
            .iter()
            .any(|n| !n.nome.contains('.') && sem_acentos(n.nome) == sem_acentos(&d.nome));
        let exemplo = if funcao {
            format!("substituir função {}(...)", d.nome)
        } else {
            format!("substituir var {} = ...", d.nome)
        };
        if da_biblioteca && !marcada {
            saida.push(
                Diagnostico::erro(
                    "E2064",
                    format!("`{}` é uma função da biblioteca", d.nome),
                )
                .em(d.span, "redefine a função da biblioteca")
                .explicando(format!(
                    "depois desta declaração, `{}(...)` deixaria de chamar a função da biblioteca em todo o arquivo",
                    d.nome
                ))
                .sugerindo(format!(
                    "use outro nome; se a troca é de propósito, escreva `{exemplo}`"
                )),
            );
        } else if marcada && !da_biblioteca {
            saida.push(
                Diagnostico::aviso(
                    "W0111",
                    format!("`substituir` sem função da biblioteca chamada `{}`", d.nome),
                )
                .em(d.span, "nada a substituir")
                .sugerindo(
                    "tire o `substituir`; ele só serve para redefinir funções da biblioteca",
                ),
            );
        }
    }
    saida
}

impl Verificador<'_> {
    /// Uma variável nova num bloco (do topo do arquivo ou de uma função) com o
    /// nome de uma variável global deste arquivo a esconde: devolve onde a
    /// global foi declarada. Parâmetros e variáveis de laço não contam.
    pub(super) fn global_escondida(&self, nome: &str) -> Option<Span> {
        if self.ctx.modo_repl {
            return None;
        }
        let g = *self.ctx.por_nome.get(nome)?;
        let info = &self.ctx.globais[g as usize];
        let variavel = info.assinatura.is_none() && !matches!(info.tipo, Tipo::Classe(_));
        (variavel && self.globais_novas.contains(&g)).then_some(info.span)
    }
}
