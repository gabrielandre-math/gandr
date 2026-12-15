//! A diretiva `#formas`, que escolhe entre as formas imperativa (`retorna`,
//! `escolha`) e infinitiva (`retornar`, `escolher`) das palavras reservadas.
//! Sem a diretiva, as duas valem.

use super::*;

/// Pares (imperativa, infinitiva), sem acentos.
const PARES: &[(&str, &str)] = &[
    ("retorna", "retornar"),
    ("escolha", "escolher"),
    ("repita", "repetir"),
    ("continua", "continuar"),
    ("tente", "tentar"),
    ("pegue", "pegar"),
    ("faca", "fazer"),
];

/// A forma pedida para a palavra: como ela deveria ser escrita.
fn trocar(palavra: &str, imperativa: bool) -> Option<&'static str> {
    let p = gandr_diagnosticos::sem_acentos(palavra);
    PARES.iter().find_map(|(imp, inf)| match imperativa {
        true if p == *inf => Some(*imp),
        false if p == *imp => Some(*inf),
        _ => None,
    })
}

/// Como mostrar a forma sugerida (com o acento que ela tem).
fn com_acento(p: &str) -> &str {
    match p {
        "faca" => "faça",
        _ => p,
    }
}

impl Parser<'_> {
    /// `#formas imperativa`, `#formas infinitiva` ou `#formas ambas`. Confere
    /// o arquivo inteiro de uma vez (os tokens já estão todos lidos).
    pub(super) fn diretiva_formas(&mut self) {
        let modo = match self.olhar().clone() {
            Tk::Nome(n) => gandr_diagnosticos::sem_acentos(&n),
            _ => String::new(),
        };
        let imperativa = match modo.as_str() {
            "imperativa" => true,
            "infinitiva" => false,
            "ambas" => {
                self.avancar();
                return;
            }
            _ => {
                let s = self.tokens[self.pos].span;
                self.diags.push(
                    Diagnostico::erro("E1007", "`#formas` espera `imperativa`, `infinitiva` ou `ambas`")
                        .em(s, "forma desconhecida")
                        .sugerindo("escreva `#formas imperativa` para `retorna`, `escolha`, `tente`... ou `#formas infinitiva` para `retornar`, `escolher`, `tentar`..."),
                );
                self.sincronizar();
                return;
            }
        };
        self.avancar();
        let mut erros = Vec::new();
        for t in &self.tokens {
            let palavra_reservada = matches!(
                t.tk,
                Tk::Retorna
                    | Tk::Escolha
                    | Tk::Repita
                    | Tk::Continua
                    | Tk::Fazer
                    | Tk::Reservada(_)
            );
            if !palavra_reservada {
                continue;
            }
            let ini = (t.span.inicio - self.base) as usize;
            let fim = (t.span.fim - self.base) as usize;
            let Some(escrito) = self.fonte.get(ini..fim) else {
                continue;
            };
            let Some(certa) = trocar(escrito, imperativa) else {
                continue;
            };
            let certa = com_acento(certa);
            let (pedida, usada) = if imperativa {
                ("imperativa", "no infinitivo")
            } else {
                ("infinitiva", "no imperativo")
            };
            erros.push(
                Diagnostico::erro(
                    "E1020",
                    format!("`{escrito}` está {usada}, mas o arquivo pede a forma {pedida}"),
                )
                .em(t.span, format!("escreva `{certa}`"))
                .explicando(format!(
                    "a diretiva `#formas {pedida}` no topo do arquivo aceita só uma das formas de cada palavra"
                ))
                .sugerindo(format!("troque por `{certa}`, ou apague a diretiva para aceitar as duas formas")),
            );
        }
        self.diags.extend(erros);
    }
}

impl Parser<'_> {
    /// `#dicas erro D0003, W0101` e `#dicas aviso D0005`: muda a gravidade dos
    /// códigos (e os liga, se estavam desligados por padrão). Sem códigos,
    /// vale para todas as dicas D, que ficam todas ligadas.
    pub(super) fn dicas_gravidade(&mut self) {
        let erro = self.eh_palavra("erro");
        self.avancar();
        let mut codigos = Vec::new();
        loop {
            match self.tokens[self.pos].tk.clone() {
                Tk::Nome(c) => {
                    let s = self.avancar().span;
                    let c = c.to_uppercase();
                    let conhecido = (c.starts_with('D') || c.starts_with('W'))
                        && gandr_diagnosticos::titulo_do_codigo(&c).is_some();
                    if conhecido {
                        codigos.push(c);
                    } else {
                        self.diags.push(
                            Diagnostico::erro("E1007", format!("código de dica desconhecido `{c}`"))
                                .em(s, "não é uma dica (D) nem um aviso (W)")
                                .sugerindo("só dicas e avisos mudam de gravidade; veja os códigos com `gandr explicar D0003`"),
                        );
                    }
                }
                Tk::Virgula => {
                    self.avancar();
                }
                _ => break,
            }
        }
        if codigos.is_empty() {
            codigos.push("D".to_string());
            self.dicas.ligar_todas = true;
        } else {
            self.dicas.ligadas.extend(codigos.iter().cloned());
        }
        let alvo = if erro {
            &mut self.dicas.como_erro
        } else {
            &mut self.dicas.como_aviso
        };
        alvo.extend(codigos);
    }
}
