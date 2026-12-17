//! Funções auxiliares em Gandr, colocadas no começo do programa traduzido
//! quando a biblioteca padrão não tem um equivalente direto.
//!
//! Cada auxiliar tem um nome começado por `_g_`, que nenhum programa do aluno
//! usa (os nomes do aluno que começam assim são renomeados).

struct Auxiliar {
    nome: &'static str,
    deps: &'static [&'static str],
    modulos: &'static [&'static str],
    codigo: &'static str,
}

const AUXILIARES: &[Auxiliar] = &[
    Auxiliar {
        nome: "_g_ler_caractere",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ler_caractere(): caractere {
    var linha = leia();
    se tamanho(linha) == 0 { retorna ` `; }
    retorna linha[0];
}"#,
    },
    Auxiliar {
        nome: "_g_ler_logico",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ler_logico(): lógico {
    var linha = leia().aparar().minúsculo().semAcentos();
    retorna linha == "verdadeiro" ou linha == "v" ou linha == "sim" ou linha == "s" ou linha == "1";
}"#,
    },
    Auxiliar {
        nome: "_g_texto_real",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_texto_real(x: real): texto {
    var t = texto(x);
    se t.terminaCom(".0") { retorna t.fatiar(0, tamanho(t) - 2); }
    retorna t;
}"#,
    },
    Auxiliar {
        nome: "_g_alinhar",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_alinhar(t: texto, largura: inteiro): texto {
    se tamanho(t) >= largura { retorna t; }
    retorna " ".repetir(largura - tamanho(t)) + t;
}"#,
    },
    Auxiliar {
        nome: "_g_vg_formatar",
        deps: &["_g_alinhar"],
        modulos: &[],
        codigo: r#"função _g_vg_formatar(x: real, largura: inteiro, casas: inteiro): texto {
    retorna _g_alinhar(formatar(x, casas: casas), largura);
}"#,
    },
    Auxiliar {
        nome: "_g_c_formatar",
        deps: &["_g_alinhar"],
        modulos: &[],
        codigo: r#"função _g_c_formatar(x: real, largura: inteiro, casas: inteiro): texto {
    retorna _g_alinhar(formatar(x, casas: casas).substituir(",", "."), largura);
}"#,
    },
    Auxiliar {
        nome: "_g_vg_copia",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_vg_copia(s: texto, inicio: inteiro, quantidade: inteiro): texto {
    var a = inicio - 1;
    se a < 0 { a = 0; }
    se a >= tamanho(s) { retorna ""; }
    var b = a + quantidade;
    se b > tamanho(s) { b = tamanho(s); }
    se b <= a { retorna ""; }
    retorna s.fatiar(a, b);
}"#,
    },
    Auxiliar {
        nome: "_g_vg_pos",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_vg_pos(parte: texto, s: texto): inteiro {
    var p = s.encontrar(parte);
    se p == nulo { retorna 0; }
    retorna p! + 1;
}"#,
    },
    Auxiliar {
        nome: "_g_vg_asc",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_vg_asc(s: texto): inteiro {
    se tamanho(s) == 0 { retorna 0; }
    retorna s[0].código();
}"#,
    },
    Auxiliar {
        nome: "_g_vg_caracpnum",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_vg_caracpnum(s: texto): real {
    var r = real.de(s.aparar());
    se r == nulo { retorna 0.0; }
    retorna r!;
}"#,
    },
    Auxiliar {
        nome: "_g_vg_aleatorio",
        deps: &[],
        modulos: &["aleatório"],
        codigo: r#"var _g_aleatorio = falso;
var _g_aleatorio_min = 0;
var _g_aleatorio_max = 100;
função _g_vg_aleatorio_faixa(a: inteiro, b: inteiro) {
    _g_aleatorio = verdadeiro;
    se a <= b {
        _g_aleatorio_min = a;
        _g_aleatorio_max = b;
    } senão {
        _g_aleatorio_min = b;
        _g_aleatorio_max = a;
    }
}"#,
    },
    Auxiliar {
        nome: "_g_vg_leia_inteiro",
        deps: &["_g_vg_aleatorio"],
        modulos: &["aleatório"],
        codigo: r#"função _g_vg_leia_inteiro(): inteiro {
    se _g_aleatorio { retorna aleatório.inteiro(_g_aleatorio_min, _g_aleatorio_max); }
    retorna leia.inteiro();
}"#,
    },
    Auxiliar {
        nome: "_g_vg_leia_real",
        deps: &["_g_vg_aleatorio"],
        modulos: &["aleatório"],
        codigo: r#"função _g_vg_leia_real(): real {
    se _g_aleatorio {
        var r = real(aleatório.inteiro(_g_aleatorio_min * 100, _g_aleatorio_max * 100)) / 100;
        retorna r;
    }
    retorna leia.real();
}"#,
    },
    Auxiliar {
        nome: "_g_vg_leia_texto",
        deps: &["_g_vg_aleatorio"],
        modulos: &["aleatório"],
        codigo: r#"função _g_vg_leia_texto(): texto {
    se _g_aleatorio {
        var t = "";
        para i de 1 até 5 { t += texto(caractere(aleatório.inteiro(65, 90))); }
        retorna t;
    }
    retorna leia();
}"#,
    },
    Auxiliar {
        nome: "_g_vg_leia_logico",
        deps: &["_g_vg_aleatorio", "_g_ler_logico"],
        modulos: &["aleatório"],
        codigo: r#"função _g_vg_leia_logico(): lógico {
    se _g_aleatorio { retorna aleatório.inteiro(0, 1) == 1; }
    retorna _g_ler_logico();
}"#,
    },
    Auxiliar {
        nome: "_g_ps_raiz",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_raiz(x: real, indice: real): real {
    se indice == 2.0 { retorna raiz(x); }
    retorna potência(x, 1.0 / indice);
}"#,
    },
    Auxiliar {
        nome: "_g_ps_arredondar",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_arredondar(x: real, casas: inteiro): real {
    var fator = 1.0;
    para i de 1 até casas { fator = fator * 10; }
    var y = x * fator;
    var r = real(inteiro(y));
    se y - r >= 0.5 { r = r + 1; }
    senão se r - y > 0.5 { r = r - 1; }
    retorna r / fator;
}"#,
    },
    Auxiliar {
        nome: "_g_ps_substituir",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_substituir(s: texto, procurado: texto, novo_texto: texto): texto {
    var p = s.encontrar(procurado);
    se p == nulo { retorna s; }
    var i = p!;
    retorna s.fatiar(0, i) + novo_texto + s.fatiar(i + tamanho(procurado));
}"#,
    },
    Auxiliar {
        nome: "_g_ps_preencher_esquerda",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_preencher_esquerda(c: caractere, largura: inteiro, s: texto): texto {
    se tamanho(s) >= largura { retorna s; }
    retorna texto(c).repetir(largura - tamanho(s)) + s;
}"#,
    },
    Auxiliar {
        nome: "_g_ps_posicao_texto",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_posicao_texto(s: texto, parte: texto, inicio: inteiro): inteiro {
    se inicio >= tamanho(s) { retorna -1; }
    var p = s.fatiar(inicio).encontrar(parte);
    se p == nulo { retorna -1; }
    retorna p! + inicio;
}"#,
    },
    Auxiliar {
        nome: "_g_ps_cadeia_e_inteiro",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_cadeia_e_inteiro(s: texto, base: inteiro): lógico {
    var t = s;
    se base == 16 e (t.começaCom("0x") ou t.começaCom("0X")) { t = t.fatiar(2); }
    se base == 2 e (t.começaCom("0b") ou t.começaCom("0B")) { t = t.fatiar(2); }
    se base == 10 e t.começaCom("-") { t = t.fatiar(1); }
    se tamanho(t) == 0 { retorna falso; }
    para cada c em t.caracteres() {
        var ok = falso;
        se base == 2 { ok = c == `0` ou c == `1`; }
        senão se base == 10 { ok = c.éDígito(); }
        senão { ok = c.éDígito() ou "abcdefABCDEF".contém(texto(c)); }
        se não ok { retorna falso; }
    }
    retorna verdadeiro;
}"#,
    },
    Auxiliar {
        nome: "_g_ps_cadeia_para_inteiro",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_cadeia_para_inteiro(s: texto, base: inteiro): inteiro {
    var t = s.aparar();
    var negativo = falso;
    se t.começaCom("-") {
        negativo = verdadeiro;
        t = t.fatiar(1);
    }
    se base == 16 e (t.começaCom("0x") ou t.começaCom("0X")) { t = t.fatiar(2); }
    se base == 2 e (t.começaCom("0b") ou t.começaCom("0B")) { t = t.fatiar(2); }
    se tamanho(t) == 0 { falhar ErroDeConversão("O valor '${s}' não é um número inteiro válido"); }
    var n = 0;
    para cada c em t.minúsculo().caracteres() {
        var d = -1;
        se c.éDígito() { d = c.código() - 48; }
        senão se c >= `a` e c <= `f` { d = c.código() - 87; }
        se d < 0 ou d >= base { falhar ErroDeConversão("O valor '${s}' não é um número inteiro válido"); }
        n = n * base + d;
    }
    se negativo { retorna -n; }
    retorna n;
}"#,
    },
    Auxiliar {
        nome: "_g_ps_inteiro_para_cadeia",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_inteiro_para_cadeia(n: inteiro, base: inteiro): texto {
    se base == 2 {
        var b = n.paraBinário();
        se tamanho(b) < 32 { b = "0".repetir(32 - tamanho(b)) + b; }
        retorna b;
    }
    se base == 16 {
        var h = n.paraHexadecimal().maiúsculo();
        se tamanho(h) < 8 { h = "0".repetir(8 - tamanho(h)) + h; }
        retorna h;
    }
    retorna texto(n);
}"#,
    },
    Auxiliar {
        nome: "_g_ps_cadeia_e_real",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_cadeia_e_real(s: texto): lógico {
    var t = s;
    se t.começaCom("-") { t = t.fatiar(1); }
    var partes = t.dividir(".");
    se tamanho(partes) != 2 { retorna falso; }
    para cada p em partes {
        se tamanho(p) == 0 { retorna falso; }
        para cada c em p.caracteres() {
            se não c.éDígito() { retorna falso; }
        }
    }
    retorna verdadeiro;
}"#,
    },
    Auxiliar {
        nome: "_g_ps_cadeia_para_logico",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_cadeia_para_logico(s: texto): lógico {
    var t = s.minúsculo();
    se t == "verdadeiro" { retorna verdadeiro; }
    se t == "falso" { retorna falso; }
    falhar ErroDeConversão("O valor '${s}' não é um valor lógico válido");
}"#,
    },
    Auxiliar {
        nome: "_g_ps_caracter_para_logico",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_caracter_para_logico(c: caractere): lógico {
    se c == `s` ou c == `S` { retorna verdadeiro; }
    se c == `n` ou c == `N` { retorna falso; }
    falhar ErroDeConversão("O valor '${c}' não é um valor lógico válido");
}"#,
    },
    Auxiliar {
        nome: "_g_ps_cadeia_para_caracter",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_cadeia_para_caracter(s: texto): caractere {
    se tamanho(s) != 1 { falhar ErroDeConversão("O valor '${s}' não é um caractere válido"); }
    retorna s[0];
}"#,
    },
    Auxiliar {
        nome: "_g_ps_inteiro_para_caracter",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_inteiro_para_caracter(n: inteiro): caractere {
    se n < 0 ou n > 9 { falhar ErroDeConversão("O valor '${n}' não é um caractere válido"); }
    retorna caractere(48 + n);
}"#,
    },
    Auxiliar {
        nome: "_g_ps_dias",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_ps_dia_semana(n: inteiro, nomes: texto[], alta: lógico, baixa: lógico): texto {
    se n < 1 ou n > 7 { falhar ErroDeValor("'${n}' não corresponde a um dia da semana válido."); }
    var d = nomes[n - 1];
    se alta { retorna d.maiúsculo(); }
    se baixa { retorna d.minúsculo(); }
    retorna d;
}"#,
    },
    Auxiliar {
        nome: "_g_ps_data",
        deps: &[],
        modulos: &["tempo"],
        codigo: r#"função _g_ps_data(parte: inteiro): inteiro {
    var d = tempo.data().dividir("/");
    retorna inteiro(d[parte]);
}
função _g_ps_hora(parte: inteiro): inteiro {
    var h = tempo.hora().dividir(":");
    retorna inteiro(h[parte]);
}"#,
    },
    Auxiliar {
        nome: "_g_dl_texto",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_dl_texto(x: qualquer): texto {
    var t = tipo de x;
    se t == "nulo" { retorna "nulo"; }
    se t == "real" {
        var s = texto(x);
        se s.terminaCom(".0") { retorna s.fatiar(0, tamanho(s) - 2); }
        retorna s;
    }
    se t == "vetor" {
        var partes: texto[] = [];
        para cada el em x {
            se tipo de el == "texto" {
                partes.adicionar("\"" + el + "\"");
            } senão {
                partes.adicionar(_g_dl_texto(el));
            }
        }
        retorna "[" + partes.juntar(", ") + "]";
    }
    se t == "dicionário" {
        var partes: texto[] = [];
        para cada k em x.chaves() {
            var v = x[k];
            var sv = _g_dl_texto(v);
            se tipo de v == "texto" { sv = "\"" + v + "\""; }
            partes.adicionar("\"" + texto(k) + "\": " + sv);
        }
        retorna "{" + partes.juntar(", ") + "}";
    }
    retorna texto(x);
}"#,
    },
    Auxiliar {
        nome: "_g_dl_somar",
        deps: &["_g_dl_texto"],
        modulos: &[],
        codigo: r#"função _g_dl_somar(a: qualquer, b: qualquer): qualquer {
    se tipo de a == "texto" ou tipo de b == "texto" {
        retorna _g_dl_texto(a) + _g_dl_texto(b);
    }
    retorna a + b;
}"#,
    },
    Auxiliar {
        nome: "_g_dl_aleatorio_entre",
        deps: &[],
        modulos: &["aleatório"],
        codigo: r#"função _g_dl_aleatorio_entre(a: inteiro, b: inteiro): inteiro {
    se a == b { retorna a; }
    se a > b { retorna aleatório.inteiro(b, a - 1); }
    retorna aleatório.inteiro(a, b - 1);
}"#,
    },
    Auxiliar {
        nome: "_g_dl_q",
        deps: &[],
        modulos: &[],
        codigo: r#"função _g_dl_q(x: qualquer): qualquer {
    retorna x;
}"#,
    },
];

fn achar(nome: &str) -> &'static Auxiliar {
    AUXILIARES
        .iter()
        .find(|a| a.nome == nome)
        .unwrap_or_else(|| panic!("auxiliar desconhecida: {nome}"))
}

/// Todas as auxiliares, com as importações de que precisam (para testes).
pub fn todas() -> String {
    let mut modulos: Vec<&str> = AUXILIARES
        .iter()
        .flat_map(|a| a.modulos.iter().copied())
        .collect();
    modulos.sort();
    modulos.dedup();
    let mut s: String = modulos.iter().map(|m| format!("importar {m}\n")).collect();
    for a in AUXILIARES {
        s.push_str(a.codigo);
        s.push('\n');
    }
    s
}

pub fn dependencias(nome: &str) -> &'static [&'static str] {
    achar(nome).deps
}

pub fn modulos(nome: &str) -> &'static [&'static str] {
    achar(nome).modulos
}

pub fn codigo(nome: &str) -> &'static str {
    achar(nome).codigo
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn dependencias_existem() {
        for a in AUXILIARES {
            assert!(a.nome.starts_with("_g_"));
            for d in a.deps {
                achar(d);
            }
            assert!(!a.codigo.contains('\u{2014}'));
        }
    }
}
