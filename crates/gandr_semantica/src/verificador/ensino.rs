//! Decoradores de ensino: `@pura`, `@complexidade("O(n)")` e
//! `@limiteTempo("2s")`. Aqui ficam a conferência dos argumentos (E2066) e
//! as anotações que a `ajuda` mostra; o efeito de `@pura` é conferido depois
//! da verificação (dicas/pura.rs) e o limite de tempo vale no `gandr testar`.

use super::*;

impl Verificador<'_> {
    /// Confere um decorador de ensino. `dono` diz de quem é a anotação para a
    /// `ajuda`: (global da função, "") ou (global da classe, nome do método).
    pub(super) fn decorador_de_ensino(
        &mut self,
        d: &Decorador,
        dono: Option<(u32, String)>,
        decoradores: &[Decorador],
    ) {
        let anotacao = match d.nome.as_str() {
            "pura" => {
                if !d.args.is_empty() {
                    let dd = Diagnostico::erro("E2066", "`@pura` não recebe argumentos")
                        .em(d.span, "aqui")
                        .sugerindo("escreva só `@pura` antes da função");
                    self.erro(dd);
                    return;
                }
                "Pura: não muda nada fora dela, não escreve e não lê.".to_string()
            }
            "complexidade" => match crate::decoradores::complexidade(d) {
                Some(n) => format!("Complexidade: {n}."),
                None => {
                    let dd = Diagnostico::erro(
                        "E2066",
                        "`@complexidade` espera a notação O entre aspas",
                    )
                    .em(d.span, "argumento inválido")
                    .explicando(
                        "a complexidade é escrita como texto, com `O(`, `Θ(` ou `Ω(` e os parênteses fechados",
                    )
                    .sugerindo("escreva, por exemplo, `@complexidade(\"O(n log n)\")`");
                    self.erro(dd);
                    return;
                }
            },
            "limiteTempo" => {
                let Some(limite) = crate::decoradores::limite_de_tempo(d) else {
                    let dd = Diagnostico::erro(
                        "E2066",
                        "`@limiteTempo` espera um tempo positivo",
                    )
                    .em(d.span, "argumento inválido")
                    .explicando(
                        "o limite é um texto com a unidade (`\"2s\"`, `\"500ms\"`) ou um número de segundos",
                    )
                    .sugerindo("escreva, por exemplo, `@limiteTempo(\"2s\")`");
                    self.erro(dd);
                    return;
                };
                if !decoradores.iter().any(|x| x.nome == "teste") {
                    let dd =
                        Diagnostico::aviso("W0112", "`@limiteTempo` só vale para funções de teste")
                            .em(d.span, "sem `@teste`, o limite não é aplicado")
                            .sugerindo("marque a função com `@teste` e rode `gandr testar`");
                    self.erro(dd);
                }
                format!(
                    "Limite de tempo nos testes: {}.",
                    crate::decoradores::mostrar_duracao(limite)
                )
            }
            _ => return,
        };
        if let Some(chave) = dono {
            self.ctx.anotacoes.entry(chave).or_default().push(anotacao);
        }
    }
}
