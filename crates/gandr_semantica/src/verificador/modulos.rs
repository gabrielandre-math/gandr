//! Verificação ligada a módulos: a declaração `módulo nome`.

use super::*;

impl<'c> Verificador<'c> {
    /// `módulo nome`: o nome declarado precisa ser o do arquivo.
    pub(super) fn instr_modulo(&mut self, d: &Decl) {
        let chave = self.ctx.modulo_atual.clone();
        if chave.is_empty() {
            return;
        }
        let arquivo = chave
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(&chave)
            .trim_end_matches(".gandr")
            .to_string();
        if sem_acentos(&arquivo).to_lowercase() != sem_acentos(&d.nome).to_lowercase() {
            let e = Diagnostico::erro(
                "E2039",
                format!(
                    "o arquivo declara `módulo {}`, mas se chama `{arquivo}`",
                    d.nome
                ),
            )
            .em(d.span, "nome diferente do arquivo")
            .explicando("o nome de um módulo é o nome do arquivo, sem o `.gandr`; quem importa usa esse nome")
            .sugerindo(format!("escreva `módulo {arquivo}` ou renomeie o arquivo"));
            self.erro(e);
        }
    }
}
