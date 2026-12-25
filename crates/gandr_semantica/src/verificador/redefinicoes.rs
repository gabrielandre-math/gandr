//! Redefinição de funções globais da biblioteca: `var tamanho = 3` no topo
//! apagaria `tamanho(...)` do resto do arquivo, então só vale com
//! `substituir` escrito na frente. Aqui também fica a variável de um bloco
//! que esconde uma global (W0102).

use super::*;

/// Nomes das funções globais da biblioteca sem acento, com `true` quando
/// todas as com esse nome são apelidos da outra linguagem. Calculado uma vez só:
/// o arquivo pode ter milhares de declarações no topo.
fn nativas_sem_acento() -> &'static HashMap<String, bool> {
    static M: std::sync::OnceLock<HashMap<String, bool>> = std::sync::OnceLock::new();
    M.get_or_init(|| {
        let mut m: HashMap<String, bool> = HashMap::new();
        for n in NATIVAS.iter().filter(|n| !n.nome.contains('.')) {
            let compat = n.descricao.contains("outra linguagem");
            let e = m.entry(sem_acentos(n.nome)).or_insert(true);
            *e = *e && compat;
        }
        m
    })
}

/// Erros (E2070) e avisos (W0111) das declarações do topo do arquivo.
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
        // os apelidos da outra linguagem (`número`, `longo`, `incluído`...) são nomes
        // comuns de variável: uma variável com esse nome só esconde o apelido
        let da_biblioteca = match nativas_sem_acento().get(sem_acentos(&d.nome).as_str()) {
            Some(&so_apelido_compat) => funcao || !so_apelido_compat,
            None => false,
        };
        let exemplo = if funcao {
            format!("substituir função {}(...)", d.nome)
        } else {
            format!("substituir var {} = ...", d.nome)
        };
        if da_biblioteca && !marcada {
            saida.push(
                Diagnostico::erro(
                    "E2070",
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

/// Métodos de texto de Algoritmos 1; os outros são "texto avançado" e entram
/// em Algoritmos 2 (o aluno de Algoritmos 1 escreve `dividir`, `inverter` e
/// `encontrar` com laços).
const TEXTO_BASICO: &[&str] = &[
    "tamanho",
    "vazio",
    "maiusculo",
    "minusculo",
    "aparar",
    "inclui",
    "contem",
    "comecaCom",
    "terminaCom",
    "eNumero",
    "comparar",
];

/// O método de texto já entra em Algoritmos 1? (o autocompletar também pergunta)
pub fn metodo_de_texto_basico(nome: &str) -> bool {
    TEXTO_BASICO.contains(&sem_acentos(nome).as_str())
}

impl Verificador<'_> {
    /// `#nível algoritmos1` recusa os métodos de texto avançado.
    pub(super) fn nivel_do_metodo_de_texto(&mut self, rec: Receptor, nome: &str, span: Span) {
        if rec != Receptor::Texto || metodo_de_texto_basico(nome) {
            return;
        }
        self.exigir_nivel(
            Nivel::Algoritmos2,
            span,
            &format!("o método de texto `{nome}`"),
        );
    }
}

impl Verificador<'_> {
    /// A partir do nível poo, propriedades de classe têm o tipo escrito (o
    /// tipo inferido do valor inicial vale nos níveis de algoritmos).
    pub(super) fn campo_sem_tipo(&mut self, decl: &Decl, inferido: &Tipo) {
        if !matches!(self.nivel, Some(n) if n >= Nivel::Poo) {
            return;
        }
        let d = Diagnostico::erro(
            "E2013",
            format!("a propriedade `{}` precisa de tipo", decl.nome),
        )
        .em(decl.span, "sem tipo")
        .explicando("a partir do nível poo, propriedades de classe sempre têm o tipo escrito")
        .sugerindo(format!("escreva `{}: {inferido} = ...`", decl.nome));
        self.erro(d);
    }
}
