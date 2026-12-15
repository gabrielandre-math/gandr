//! Tradutor do Guarani (`.guarani`), o dialeto inacabado da outra linguagem que
//! nasceu de um encontro com comunidades indígenas.
//!
//! O Guarani só tem `hai(...)`, que escreve os valores (como o `escreva`).
//! O tradutor aceita `hai` com qualquer expressão e avisa, com o erro de
//! recurso não oferecido, sobre qualquer outra instrução.

use crate::cursor::{Cursor, Falha, R};
use crate::compat::{emitir, St, StK};
use crate::dinamica::{self, Perfil};
use crate::lexico::{self, Config};
use crate::{Dialeto, Traducao};

const CONFIG: Config = Config {
    comentario_chaves: false,
    comentario_cerquilha: false,
    comentario_barras: true,
    comentario_bloco: true,
    escapes: true,
    aspas_simples_caractere: false,
    aspas_simples: true,
    texto_multilinha: false,
    operadores: &[
        "==", "!=", "<=", ">=", "=", "+", "-", "*", "/", "%", "<", ">", "(", ")", "[", "]", ",",
        ";", ":", ".", "{", "}",
    ],
};

const PERFIL: Perfil = Perfil {
    concatenacao: false,
    tamanho: false,
    ternario_ou: false,
    tem: false,
    reservadas: &[],
};

pub fn traduzir(nome: &str, texto: &str) -> Traducao {
    let lex = lexico::tokenizar(texto, &CONFIG);
    let mut c = Cursor::new(lex.tokens, false);
    c.diags = lex.diagnosticos;
    let mut programa = Vec::new();
    loop {
        c.pular_nl();
        if c.no_fim() {
            break;
        }
        match instrucao(&mut c) {
            Ok(s) => programa.push(s),
            Err(Falha) => {
                if c.demais_erros() {
                    break;
                }
                c.sincronizar();
            }
        }
    }
    emitir(Dialeto::Guarani, nome, &programa, c.diags)
}

fn instrucao(c: &mut Cursor) -> R<St> {
    let linha = c.linha();
    let span = c.span();
    if !c.aceitar("hai") {
        let s = c.span();
        c.erro(
            "E1506",
            "o Guarani só oferece `hai` (escreva)",
            s,
            "recurso que o dialeto não oferece",
        );
        return Err(Falha);
    }
    let (args, _) = dinamica::argumentos(c, &PERFIL)?;
    c.fim_instrucao()?;
    Ok(St {
        k: StK::Escreva(args, true),
        linha,
        span,
    })
}
