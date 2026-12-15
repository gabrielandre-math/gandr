//! Funções embutidas do VisuAlg e bibliotecas do Portugol Studio, traduzidas
//! para a biblioteca padrão do Gandr ou para funções auxiliares.

use crate::arvore::{Expr, Tipo};
use crate::emissor::{atomo, e, par, Emissor, E, P_ADD, P_ATOM, P_CMP, P_MUL};
use gandr_diagnosticos::Span;

/// Funções do VisuAlg que podem ser chamadas sem parênteses.
const SEM_ARGUMENTOS: &[&str] = &["pi", "rand"];

pub fn eh_visualg(n: &str) -> bool {
    SEM_ARGUMENTOS.contains(&crate::lexico::chave(n).as_str())
}

fn aridade(em: &mut Emissor, n: &str, args: &[Expr], esperado: usize, span: Span) -> bool {
    if args.len() != esperado {
        em.erro_pub(
            "E1504",
            format!(
                "`{n}` recebe {esperado} argumento(s), mas a chamada passa {}",
                args.len()
            ),
            span,
            "número de argumentos diferente",
        );
        false
    } else {
        true
    }
}

fn real(x: &E) -> String {
    x.s.clone()
}

/// Funções embutidas do VisuAlg.
pub fn visualg(em: &mut Emissor, n: &str, args: &[Expr], span: Span) -> Option<E> {
    let k = crate::lexico::chave(n);
    let aridade_esperada = match k.as_str() {
        "pi" | "rand" => 0,
        "abs" | "int" | "raizq" | "quad" | "log" | "logn" | "sen" | "cos" | "tan" | "arcsen"
        | "arccos" | "arctan" | "cotan" | "grauprad" | "radpgrau" | "compr" | "maiusc"
        | "minusc" | "asc" | "carac" | "numpcarac" | "caracpnum" | "randi" => 1,
        "exp" | "pos" => 2,
        "copia" => 3,
        _ => return None,
    };
    if !aridade(em, n, args, aridade_esperada, span) {
        return Some(atomo("nulo", Tipo::Desconhecido));
    }
    let a: Vec<E> = args.iter().map(|x| em.expr(x)).collect();
    let mat = |em: &mut Emissor, f: &str, x: &E| {
        em.importar("matemática");
        atomo(format!("matemática.{f}({})", real(x)), Tipo::Real)
    };
    let r = match k.as_str() {
        "pi" => {
            em.importar("matemática");
            atomo("matemática.pi", Tipo::Real)
        }
        "rand" => {
            em.importar("aleatório");
            atomo("aleatório.real()", Tipo::Real)
        }
        "abs" => atomo(format!("absoluto({})", a[0].s), a[0].t.clone()),
        "int" => {
            if a[0].t == Tipo::Inteiro {
                a[0].clone()
            } else {
                atomo(format!("inteiro({})", a[0].s), Tipo::Inteiro)
            }
        }
        "raizq" => atomo(format!("raiz({})", real(&a[0])), Tipo::Real),
        "quad" => atomo(format!("potência({}, 2)", real(&a[0])), Tipo::Real),
        "exp" => atomo(
            format!("potência({}, {})", real(&a[0]), real(&a[1])),
            Tipo::Real,
        ),
        "log" => mat(em, "log10", &a[0]),
        "logn" => mat(em, "log", &a[0]),
        "sen" => mat(em, "seno", &a[0]),
        "cos" => mat(em, "cosseno", &a[0]),
        "tan" => mat(em, "tangente", &a[0]),
        "arcsen" => mat(em, "arcoSeno", &a[0]),
        "arccos" => mat(em, "arcoCosseno", &a[0]),
        "arctan" => mat(em, "arcoTangente", &a[0]),
        "grauprad" => mat(em, "radianos", &a[0]),
        "radpgrau" => mat(em, "graus", &a[0]),
        "cotan" => {
            em.importar("matemática");
            e(
                format!("1.0 / matemática.tangente({})", a[0].s),
                Tipo::Real,
                P_MUL,
            )
        }
        "compr" => atomo(format!("tamanho({})", a[0].s), Tipo::Inteiro),
        "maiusc" => atomo(format!("{}.maiúsculo()", par(&a[0], P_ATOM)), Tipo::Texto),
        "minusc" => atomo(format!("{}.minúsculo()", par(&a[0], P_ATOM)), Tipo::Texto),
        "asc" => {
            em.usar("_g_vg_asc");
            atomo(format!("_g_vg_asc({})", a[0].s), Tipo::Inteiro)
        }
        "carac" => atomo(format!("texto(caractere({}))", a[0].s), Tipo::Texto),
        "numpcarac" => {
            if a[0].t == Tipo::Real {
                em.usar("_g_texto_real");
                atomo(format!("_g_texto_real({})", a[0].s), Tipo::Texto)
            } else {
                atomo(format!("texto({})", a[0].s), Tipo::Texto)
            }
        }
        "caracpnum" => {
            em.usar("_g_vg_caracpnum");
            atomo(format!("_g_vg_caracpnum({})", a[0].s), Tipo::Real)
        }
        "randi" => {
            em.importar("aleatório");
            atomo(
                format!("aleatório.inteiro(0, {} - 1)", par(&a[0], P_ADD)),
                Tipo::Inteiro,
            )
        }
        "pos" => {
            em.usar("_g_vg_pos");
            atomo(format!("_g_vg_pos({}, {})", a[0].s, a[1].s), Tipo::Inteiro)
        }
        "copia" => {
            em.usar("_g_vg_copia");
            atomo(
                format!("_g_vg_copia({}, {}, {})", a[0].s, a[1].s, a[2].s),
                Tipo::Texto,
            )
        }
        _ => return None,
    };
    Some(r)
}

/// O Portugol Studio não tem funções globais além das bibliotecas.
pub fn portugol_global(_em: &mut Emissor, _n: &str, _args: &[Expr]) -> Option<E> {
    None
}

/// Bibliotecas que o tradutor conhece, com o nome canônico.
pub const BIBLIOTECAS_PORTUGOL: &[&str] = &["Matematica", "Util", "Texto", "Tipos", "Calendario"];

/// Bibliotecas do Portugol Studio que dependem de arquivos, rede ou
/// interface gráfica.
pub const BIBLIOTECAS_NAO_SUPORTADAS: &[&str] = &[
    "Arquivos",
    "Internet",
    "Graficos",
    "Teclado",
    "Mouse",
    "Sons",
    "ServicosWeb",
    "Objetos",
    "Json",
    "Xml",
    "Rede",
];

const DIAS_COMPLETOS: &str = r#"["Domingo", "Segunda-Feira", "Terça-Feira", "Quarta-Feira", "Quinta-Feira", "Sexta-Feira", "Sábado"]"#;
const DIAS_CURTOS: &str =
    r#"["Domingo", "Segunda", "Terça", "Quarta", "Quinta", "Sexta", "Sabado"]"#;
const DIAS_ABREVIADOS: &str = r#"["Dom", "Seg", "Ter", "Qua", "Qui", "Sex", "Sab"]"#;

fn constante(lib: &str, membro: &str) -> Option<E> {
    match (lib, membro) {
        ("Matematica", "PI") => Some(atomo("matemática.pi", Tipo::Real)),
        ("Matematica", "E") => Some(atomo("matemática.e", Tipo::Real)),
        ("Calendario", m) => {
            let n = match m {
                "DIA_DOMINGO" | "MES_JANEIRO" => 1,
                "DIA_SEGUNDA_FEIRA" | "MES_FEVEREIRO" => 2,
                "DIA_TERCA_FEIRA" | "MES_MARCO" => 3,
                "DIA_QUARTA_FEIRA" | "MES_ABRIL" => 4,
                "DIA_QUINTA_FEIRA" | "MES_MAIO" => 5,
                "DIA_SEXTA_FEIRA" | "MES_JUNHO" => 6,
                "DIA_SABADO" | "MES_JULHO" => 7,
                "MES_AGOSTO" => 8,
                "MES_SETEMBRO" => 9,
                "MES_OUTUBRO" => 10,
                "MES_NOVEMBRO" => 11,
                "MES_DEZEMBRO" => 12,
                _ => return None,
            };
            Some(atomo(n.to_string(), Tipo::Inteiro))
        }
        _ => None,
    }
}

/// Membro de uma biblioteca do Portugol Studio.
pub fn portugol(em: &mut Emissor, lib: &str, membro: &str, args: Option<&[Expr]>, span: Span) -> E {
    let Some(args) = args else {
        if let Some(c) = constante(lib, membro) {
            if lib == "Matematica" {
                em.importar("matemática");
            }
            return c;
        }
        em.erro_pub(
            "E1507",
            format!("a biblioteca {lib} não tem a constante `{membro}`"),
            span,
            "membro desconhecido",
        );
        return atomo("nulo", Tipo::Desconhecido);
    };
    let a: Vec<E> = args.iter().map(|x| em.expr(x)).collect();
    let n = a.len();
    let esperado = aridade_portugol(lib, membro);
    let Some(esperado) = esperado else {
        em.erro_pub(
            "E1507",
            format!("a biblioteca {lib} não tem a função `{membro}`"),
            span,
            "função desconhecida ou ainda não suportada pelo tradutor",
        );
        return atomo("nulo", Tipo::Desconhecido);
    };
    if n != esperado {
        em.erro_pub(
            "E1504",
            format!("`{membro}` recebe {esperado} argumento(s), mas a chamada passa {n}"),
            span,
            "número de argumentos diferente",
        );
        return atomo("nulo", Tipo::Desconhecido);
    }
    let s = |i: usize| a[i].s.clone();
    let f = |em: &mut Emissor, aux: &'static str, t: Tipo| {
        em.usar(aux);
        let partes: Vec<String> = a.iter().map(|x| x.s.clone()).collect();
        atomo(format!("{aux}({})", partes.join(", ")), t)
    };
    match (lib, membro) {
        // Matematica
        ("Matematica", "potencia") => atomo(format!("potência({}, {})", s(0), s(1)), Tipo::Real),
        ("Matematica", "raiz") => f(em, "_g_ps_raiz", Tipo::Real),
        ("Matematica", "arredondar") => f(em, "_g_ps_arredondar", Tipo::Real),
        ("Matematica", "logaritmo") => {
            em.importar("matemática");
            e(
                format!("matemática.log({}) / matemática.log({})", s(0), s(1)),
                Tipo::Real,
                P_MUL,
            )
        }
        ("Matematica", "seno" | "cosseno" | "tangente") => {
            em.importar("matemática");
            atomo(format!("matemática.{membro}({})", s(0)), Tipo::Real)
        }
        ("Matematica", "valor_absoluto") => atomo(format!("absoluto({})", s(0)), a[0].t.clone()),
        ("Matematica", "maior_numero" | "menor_numero") => {
            let fun = if membro == "maior_numero" {
                "máximo"
            } else {
                "mínimo"
            };
            let t = if a[0].t == Tipo::Real || a[1].t == Tipo::Real {
                Tipo::Real
            } else {
                Tipo::Inteiro
            };
            let (x, y) = if t == Tipo::Real {
                (format!("real({})", s(0)), format!("real({})", s(1)))
            } else {
                (s(0), s(1))
            };
            atomo(format!("{fun}({x}, {y})"), t)
        }
        // Util
        ("Util", "sorteia") => {
            em.importar("aleatório");
            atomo(
                format!("aleatório.inteiro({}, {})", s(0), s(1)),
                Tipo::Inteiro,
            )
        }
        ("Util", "aguarde") => {
            em.importar("tempo");
            atomo(format!("tempo.dormir({})", s(0)), Tipo::Vazio)
        }
        ("Util", "numero_elementos" | "numero_linhas") => {
            atomo(format!("tamanho({})", s(0)), Tipo::Inteiro)
        }
        ("Util", "numero_colunas") => {
            atomo(format!("tamanho({}[0])", par(&a[0], P_ATOM)), Tipo::Inteiro)
        }
        ("Util", "tempo_decorrido") => {
            em.importar("tempo");
            atomo("tempo.milissegundos()", Tipo::Inteiro)
        }
        // Texto
        ("Texto", "numero_caracteres") => atomo(format!("tamanho({})", s(0)), Tipo::Inteiro),
        ("Texto", "caixa_alta") => {
            atomo(format!("{}.maiúsculo()", par(&a[0], P_ATOM)), Tipo::Texto)
        }
        ("Texto", "caixa_baixa") => {
            atomo(format!("{}.minúsculo()", par(&a[0], P_ATOM)), Tipo::Texto)
        }
        ("Texto", "substituir") => f(em, "_g_ps_substituir", Tipo::Texto),
        ("Texto", "preencher_a_esquerda") => f(em, "_g_ps_preencher_esquerda", Tipo::Texto),
        ("Texto", "obter_caracter") => {
            atomo(format!("{}[{}]", par(&a[0], P_ATOM), s(1)), Tipo::Caractere)
        }
        ("Texto", "posicao_texto") => f(em, "_g_ps_posicao_texto", Tipo::Inteiro),
        ("Texto", "extrair_subtexto") => atomo(
            format!("{}.fatiar({}, {})", par(&a[0], P_ATOM), s(1), s(2)),
            Tipo::Texto,
        ),
        // Tipos
        ("Tipos", "cadeia_e_inteiro") => f(em, "_g_ps_cadeia_e_inteiro", Tipo::Logico),
        ("Tipos", "cadeia_e_real") => f(em, "_g_ps_cadeia_e_real", Tipo::Logico),
        ("Tipos", "cadeia_e_logico") => {
            let x = par(&a[0], P_CMP + 1);
            e(
                format!("{x} == \"verdadeiro\" ou {x} == \"falso\""),
                Tipo::Logico,
                2,
            )
        }
        ("Tipos", "cadeia_e_caracter") => e(format!("tamanho({}) == 1", s(0)), Tipo::Logico, P_CMP),
        ("Tipos", "cadeia_para_caracter") => f(em, "_g_ps_cadeia_para_caracter", Tipo::Caractere),
        ("Tipos", "cadeia_para_inteiro") => f(em, "_g_ps_cadeia_para_inteiro", Tipo::Inteiro),
        ("Tipos", "cadeia_para_real") => atomo(format!("real({})", s(0)), Tipo::Real),
        ("Tipos", "cadeia_para_logico") => f(em, "_g_ps_cadeia_para_logico", Tipo::Logico),
        ("Tipos", "inteiro_e_caracter") => {
            let x = par(&a[0], P_CMP + 1);
            e(format!("{x} >= 0 e {x} <= 9"), Tipo::Logico, 3)
        }
        ("Tipos", "inteiro_para_cadeia") => f(em, "_g_ps_inteiro_para_cadeia", Tipo::Texto),
        ("Tipos", "inteiro_para_caracter") => f(em, "_g_ps_inteiro_para_caracter", Tipo::Caractere),
        ("Tipos", "inteiro_para_logico") => e(
            format!("{} > 0", par(&a[0], P_CMP + 1)),
            Tipo::Logico,
            P_CMP,
        ),
        ("Tipos", "inteiro_para_real") => atomo(format!("real({})", s(0)), Tipo::Real),
        ("Tipos", "caracter_e_inteiro") => {
            atomo(format!("{}.éDígito()", par(&a[0], P_ATOM)), Tipo::Logico)
        }
        ("Tipos", "caracter_e_logico") => {
            let x = format!("{}.minúsculo()", par(&a[0], P_ATOM));
            e(format!("{x} == `s` ou {x} == `n`"), Tipo::Logico, 2)
        }
        ("Tipos", "caracter_para_cadeia") => atomo(format!("texto({})", s(0)), Tipo::Texto),
        ("Tipos", "caracter_para_inteiro") => {
            em.usar("_g_ps_cadeia_para_inteiro");
            atomo(
                format!("_g_ps_cadeia_para_inteiro(texto({}), 10)", s(0)),
                Tipo::Inteiro,
            )
        }
        ("Tipos", "caracter_para_logico") => f(em, "_g_ps_caracter_para_logico", Tipo::Logico),
        ("Tipos", "logico_para_cadeia") => atomo(format!("texto({})", s(0)), Tipo::Texto),
        ("Tipos", "logico_para_inteiro") => e(format!("{} ? 1 : 0", s(0)), Tipo::Inteiro, 1),
        ("Tipos", "logico_para_caracter") => e(format!("{} ? `S` : `N`", s(0)), Tipo::Caractere, 1),
        ("Tipos", "real_para_cadeia") => atomo(format!("texto({})", s(0)), Tipo::Texto),
        ("Tipos", "real_para_inteiro") => atomo(format!("inteiro({})", s(0)), Tipo::Inteiro),
        // Calendario
        ("Calendario", "dia_semana_completo" | "dia_semana_curto" | "dia_semana_abreviado") => {
            em.usar("_g_ps_dias");
            let nomes = match membro {
                "dia_semana_completo" => DIAS_COMPLETOS,
                "dia_semana_curto" => DIAS_CURTOS,
                _ => DIAS_ABREVIADOS,
            };
            atomo(
                format!("_g_ps_dia_semana({}, {nomes}, {}, {})", s(0), s(1), s(2)),
                Tipo::Texto,
            )
        }
        ("Calendario", "dia_mes_atual" | "mes_atual" | "ano_atual") => {
            em.usar("_g_ps_data");
            let parte = match membro {
                "dia_mes_atual" => 0,
                "mes_atual" => 1,
                _ => 2,
            };
            atomo(format!("_g_ps_data({parte})"), Tipo::Inteiro)
        }
        ("Calendario", "minuto_atual" | "segundo_atual") => {
            em.usar("_g_ps_data");
            let parte = if membro == "minuto_atual" { 1 } else { 2 };
            atomo(format!("_g_ps_hora({parte})"), Tipo::Inteiro)
        }
        ("Calendario", "hora_atual") => {
            em.usar("_g_ps_data");
            let h = "_g_ps_hora(0)";
            e(
                format!("{} ? (({h} + 11) % 12 + 1) : {h}", s(0)),
                Tipo::Inteiro,
                1,
            )
        }
        ("Calendario", "milisegundo_atual") => {
            em.importar("tempo");
            e("tempo.milissegundos() % 1000", Tipo::Inteiro, P_MUL)
        }
        _ => {
            em.erro_pub(
                "E1507",
                format!("a biblioteca {lib} não tem a função `{membro}`"),
                span,
                "função desconhecida",
            );
            atomo("nulo", Tipo::Desconhecido)
        }
    }
}

fn aridade_portugol(lib: &str, membro: &str) -> Option<usize> {
    let n = match (lib, membro) {
        ("Matematica", "potencia" | "raiz" | "arredondar" | "logaritmo" | "maior_numero")
        | ("Matematica", "menor_numero") => 2,
        ("Matematica", "seno" | "cosseno" | "tangente" | "valor_absoluto") => 1,
        ("Util", "sorteia") => 2,
        ("Util", "aguarde" | "numero_elementos" | "numero_linhas" | "numero_colunas") => 1,
        ("Util", "tempo_decorrido") => 0,
        ("Texto", "numero_caracteres" | "caixa_alta" | "caixa_baixa") => 1,
        ("Texto", "obter_caracter") => 2,
        ("Texto", "substituir" | "preencher_a_esquerda" | "posicao_texto" | "extrair_subtexto") => {
            3
        }
        ("Tipos", "cadeia_e_inteiro" | "cadeia_para_inteiro" | "inteiro_para_cadeia") => 2,
        ("Tipos", m) if m.contains("_e_") || m.contains("_para_") => 1,
        ("Calendario", "dia_semana_completo" | "dia_semana_curto" | "dia_semana_abreviado") => 3,
        ("Calendario", "hora_atual") => 1,
        (
            "Calendario",
            "dia_mes_atual" | "mes_atual" | "ano_atual" | "minuto_atual" | "segundo_atual"
            | "milisegundo_atual",
        ) => 0,
        _ => return None,
    };
    Some(n)
}
