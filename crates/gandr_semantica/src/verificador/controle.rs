//! Verificação de formas de controle: `pegue` com vários tipos de erro.

use super::poo::ERRO;
use super::*;

impl<'c> Verificador<'c> {
    /// A classe de erro de um tipo do `pegue` (ou `Erro`, depois de avisar).
    pub(super) fn classe_do_pegue(&mut self, t: &TipoAst) -> u32 {
        let tt = self.tipo_de_ast(t);
        match tt {
            Tipo::Objeto(r) if self.ctx.classes[r.id as usize].eh_erro => r.id,
            Tipo::Erro => ERRO,
            outro => {
                let d = Diagnostico::erro(
                    "E2038",
                    format!("`pegue` recebe classes de erro, mas {outro} não é erro"),
                )
                .em(t.span(), "não herda de Erro")
                .sugerindo("declare `classe MeuErro herda Erro { }`");
                self.erro(d);
                ERRO
            }
        }
    }

    /// `pegue (erro: A | B)`: guarda as classes, avisa das já tratadas e
    /// devolve a classe da variável (a ancestral comum mais próxima).
    pub(super) fn pegue_varios_tipos(
        &mut self,
        p: &Pegue,
        primeira: u32,
        vistos: &mut Vec<(u32, Span)>,
    ) -> u32 {
        let mut classes = vec![(
            primeira,
            p.tipo.as_ref().map(|t| t.span()).unwrap_or(p.span),
        )];
        for t in &p.outros_tipos {
            let c = self.classe_do_pegue(t);
            classes.push((c, t.span()));
        }
        for (i, &(c, s)) in classes.iter().enumerate() {
            if let Some(&(_, antes)) = classes[..i]
                .iter()
                .find(|(x, _)| self.ctx.eh_subtipo(c, *x))
            {
                let nome = self.ctx.classes[c as usize].nome.clone();
                let d = Diagnostico::aviso("W0106", format!("`{nome}` já está neste `pegue`"))
                    .em(s, "erro repetido")
                    .tambem(antes, "esta classe já cobre esse erro")
                    .sugerindo("tire o tipo repetido");
                self.erro(d);
            } else if let Some(&(_, antes)) =
                vistos.iter().find(|(x, _)| self.ctx.eh_subtipo(c, *x))
            {
                let nome = self.ctx.classes[c as usize].nome.clone();
                let d = Diagnostico::aviso("W0106", format!("`{nome}` nunca chega a este `pegue`"))
                    .em(s, "erro já tratado acima")
                    .tambem(antes, "este `pegue` já trata esse erro")
                    .sugerindo("coloque os `pegue` mais específicos primeiro");
                self.erro(d);
            }
        }
        if p.filtro.is_none() {
            for &(c, _) in &classes {
                vistos.push((c, p.span));
            }
        }
        let globais: Vec<u32> = classes
            .iter()
            .map(|(c, _)| self.ctx.classes[*c as usize].global)
            .collect();
        self.a.pegues.insert(p.span.inicio, globais[0]);
        self.a
            .pegues_extra
            .insert(p.span.inicio, globais[1..].to_vec());
        // a variável tem o tipo da ancestral comum que é erro
        self.ctx
            .ancestrais(primeira)
            .into_iter()
            .find(|&a| {
                self.ctx.classes[a as usize].eh_erro
                    && classes.iter().all(|(c, _)| self.ctx.eh_subtipo(*c, a))
            })
            .unwrap_or(ERRO)
    }
}
