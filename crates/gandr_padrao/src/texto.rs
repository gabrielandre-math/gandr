//! Métodos de texto que contam grafemas, expressões regulares (`regex()` e os
//! métodos `corresponde`, `buscar`, `buscarTodos`, `substituirTodos` e
//! `dividir`) e os métodos de texto da seção 11.2 da especificação.

use crate::nativos::{self, CorrespV, RegexV};
use crate::regex::{ErroRegex, Regex};
use crate::{arg, int, invalida, texto, tipo_errado, v_texto};
use gandr_diagnosticos::grafemas;
use gandr_semantica::Receptor;
use gandr_vm::{exibir_real, formatar_numero, ErroExec, FnNativa, Resultado, Valor, Vm};

pub(crate) fn erro_regex(e: ErroRegex) -> ErroExec {
    if e.demorou {
        ErroExec::novo("E3071", e.mensagem)
            .sugerindo("evite quantificadores aninhados como (a+)+; escreva a+ ou use uma classe")
    } else {
        let dica = if e.mensagem.starts_with("opção") {
            "escreva só as letras das opções, juntas: regex(\"olá\", \"im\")"
        } else if e.mensagem.contains("grupo") {
            "os grupos se numeram da esquerda para a direita a partir de 1; os nomeados se escrevem (?<nome>...)"
        } else {
            "símbolos especiais como . ( [ + * ? precisam de barra invertida para valer ao pé da letra"
        };
        ErroExec::novo("E3070", format!("expressão regular inválida: {e}")).sugerindo(dica)
    }
}

/// A expressão regular de um argumento: um valor regex, ou um texto lido como padrão.
pub(crate) fn regex_de(args: &[Valor], i: usize) -> Resultado<Regex> {
    match args.get(i) {
        Some(Valor::Texto(t)) => Regex::nova(t, "").map_err(erro_regex),
        Some(v) => match nativos::como::<RegexV>(v) {
            Some(r) => Ok(r.0.clone()),
            None => Err(tipo_errado(
                "esperava uma expressão regular (regex) ou um texto com o padrão",
                v,
            )),
        },
        None => Err(ErroExec::new_tipo("faltou a expressão regular")),
    }
}

/// Para cada escalar (e para o fim), em que grafema ele está.
pub(crate) fn mapa_grafemas(t: &str) -> Vec<usize> {
    let limites = grafemas::limites(t);
    let mut mapa = Vec::with_capacity(t.len() + 1);
    let mut g = 0;
    for (b, _) in t.char_indices() {
        while g + 1 < limites.len() && limites[g + 1] <= b {
            g += 1;
        }
        mapa.push(g);
    }
    mapa.push(limites.len() - 1);
    mapa
}

/// Posição (em grafemas) do byte `b` do texto.
pub(crate) fn grafema_do_byte(t: &str, b: usize) -> i64 {
    grafemas::posicao_do_byte(t, b) as i64
}

/// Pedaço do texto entre as posições `ini` e `fim` (em grafemas; negativas contam do fim).
pub(crate) fn fatiar_texto(t: &str, ini: i64, fim: Option<i64>) -> String {
    let g = grafemas::grafemas(t);
    let n = g.len() as i64;
    let ajusta = |x: i64| if x < 0 { (n + x).max(0) } else { x.min(n) };
    let a = ajusta(ini);
    let b = fim.map(ajusta).unwrap_or(n);
    if a >= b {
        return String::new();
    }
    g[a as usize..b as usize].concat()
}

pub(crate) fn inverter_texto(t: &str) -> String {
    grafemas::grafemas(t).into_iter().rev().collect()
}

/// Tira acentos, inclusive os combinados (`e\u{301}` vira `e`).
pub(crate) fn sem_acentos(t: &str) -> String {
    let combinante = |c: char| matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF);
    t.chars()
        .filter(|c| !combinante(*c))
        .map(|c| {
            let s = c.to_string();
            let base = gandr_diagnosticos::sem_acentos(&s);
            if c.is_uppercase() {
                base.to_uppercase()
            } else {
                base
            }
        })
        .collect()
}

fn preencher(a: &[Valor], esquerda: bool, direita: bool) -> Resultado<Valor> {
    let t = texto(a, 0)?;
    let largura = int(a, 1)?;
    let p = match arg(a, 2) {
        Some(_) => texto(a, 2)?.to_string(),
        None => " ".into(),
    };
    if grafemas::contar(&p) != 1 {
        return Err(invalida(format!(
            "o preenchimento precisa ser um caractere só, mas {p:?} tem {}",
            grafemas::contar(&p)
        )));
    }
    let n = grafemas::contar(&t) as i64;
    if largura <= n {
        return Ok(Valor::Texto(t));
    }
    if largura > 10_000_000 {
        return Err(invalida("largura grande demais"));
    }
    let falta = (largura - n) as usize;
    let (e, d) = match (esquerda, direita) {
        (true, true) => (falta / 2, falta - falta / 2),
        (true, false) => (falta, 0),
        _ => (0, falta),
    };
    Ok(v_texto(format!("{}{t}{}", p.repeat(e), p.repeat(d))))
}

fn todos(a: &[Valor], f: fn(char) -> bool) -> Resultado<Valor> {
    let t = texto(a, 0)?;
    Ok(Valor::Logico(!t.is_empty() && t.chars().all(f)))
}

/// `"Olá, {}! Você tem {} anos".formatar(nome, idade)`: `{}` pega o próximo
/// valor, `{0}` um pela posição, `{:.2}` fixa as casas (com vírgula) e
/// `{:>8}`, `{:<8}`, `{:^8}` alinham numa largura. `{{` e `}}` escrevem chaves.
fn formatar(vm: &mut Vm, a: &[Valor]) -> Resultado<Valor> {
    let modelo = texto(a, 0)?;
    let valores = &a[1..];
    let c: Vec<char> = modelo.chars().collect();
    let mut s = String::new();
    let mut proximo = 0usize;
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '{' if c.get(i + 1) == Some(&'{') => {
                s.push('{');
                i += 2;
            }
            '}' if c.get(i + 1) == Some(&'}') => {
                s.push('}');
                i += 2;
            }
            '{' => {
                let Some(f) = c[i..].iter().position(|x| *x == '}') else {
                    return Err(invalida("formatar: `{` sem o `}` que fecha")
                        .sugerindo("para escrever uma chave, use {{"));
                };
                let dentro: String = c[i + 1..i + f].iter().collect();
                let (pos, espec) = match dentro.split_once(':') {
                    Some((p, e)) => (p.trim(), Some(e)),
                    None => (dentro.trim(), None),
                };
                let idx = if pos.is_empty() {
                    proximo += 1;
                    proximo - 1
                } else {
                    pos.parse::<usize>().map_err(|_| {
                        invalida(format!("formatar: {{{dentro}}} não é uma posição válida"))
                            .sugerindo(
                            "use {} para o próximo valor ou {0}, {1}... para escolher pela posição",
                        )
                    })?
                };
                let Some(v) = valores.get(idx) else {
                    return Err(invalida(format!(
                        "formatar: o modelo pede o valor {idx}, mas só {} {} passado{}",
                        valores.len(),
                        if valores.len() == 1 { "foi" } else { "foram" },
                        if valores.len() == 1 { "" } else { "s" }
                    )));
                };
                s.push_str(&aplicar_espec(vm, v, espec)?);
                i += f + 1;
            }
            '}' => {
                return Err(invalida("formatar: `}` sem o `{` que abre")
                    .sugerindo("para escrever uma chave, use }}"))
            }
            x => {
                s.push(x);
                i += 1;
            }
        }
    }
    Ok(v_texto(s))
}

fn aplicar_espec(vm: &mut Vm, v: &Valor, espec: Option<&str>) -> Resultado<String> {
    let Some(e) = espec else {
        return vm.exibir_r(v);
    };
    let mut e = e.trim();
    let mut alinhar = None;
    if let Some(c) = e.chars().next() {
        if matches!(c, '<' | '>' | '^') {
            alinhar = Some(c);
            e = &e[1..];
        }
    }
    let (largura, casas) = match e.split_once('.') {
        Some((l, c)) => (l, Some(c)),
        None => (e, None),
    };
    // `{:05}`: com 0 antes da largura, número sem alinhamento escolhido é
    // completado com zeros depois do sinal (-0042)
    let zeros = alinhar.is_none() && largura.len() > 1 && largura.starts_with('0');
    let largura: usize = if largura.is_empty() {
        0
    } else {
        largura
            .parse()
            .map_err(|_| invalida(format!("formatar: largura inválida em {{:{e}}}")))?
    };
    let mut s = match casas {
        Some(c) => {
            let c: usize = c
                .parse()
                .map_err(|_| invalida(format!("formatar: casas inválidas em {{:{e}}}")))?;
            match v.como_real() {
                Some(x) => formatar_numero(x, c.min(20)),
                None => {
                    return Err(tipo_errado(
                        "formatar: casas decimais só valem para números",
                        v,
                    ))
                }
            }
        }
        None => match v {
            Valor::Real(x) => exibir_real(*x),
            v => vm.exibir_r(v)?,
        },
    };
    let n = grafemas::contar(&s);
    if largura > n && zeros && v.como_real().is_some() {
        let falta = largura - n;
        let (sinal, resto) = match s.strip_prefix('-') {
            Some(r) => ("-", r),
            None => ("", s.as_str()),
        };
        s = format!("{sinal}{}{resto}", "0".repeat(falta));
    } else if largura > n {
        let falta = largura - n;
        let alinhar = alinhar.unwrap_or(if v.como_real().is_some() { '>' } else { '<' });
        s = match alinhar {
            '>' => format!("{}{s}", " ".repeat(falta)),
            '^' => format!(
                "{}{s}{}",
                " ".repeat(falta / 2),
                " ".repeat(falta - falta / 2)
            ),
            _ => format!("{s}{}", " ".repeat(falta)),
        };
    }
    Ok(s)
}

/// Correspondência como valor (posições em grafemas).
fn correspondencia(
    re: &Regex,
    t: &str,
    chars: &[char],
    m: &crate::regex::Correspondencia,
) -> Valor {
    let mapa = mapa_grafemas(t);
    nativos::valor(CorrespV::nova(re, chars, m, &|i| mapa[i]))
}

fn buscar(texto_alvo: &str, re: &Regex) -> Resultado<Valor> {
    let c: Vec<char> = texto_alvo.chars().collect();
    Ok(match re.buscar_em(&c, 0).map_err(erro_regex)? {
        Some(m) => correspondencia(re, texto_alvo, &c, &m),
        None => Valor::Nulo,
    })
}

fn buscar_todos_textos(texto_alvo: &str, re: &Regex) -> Resultado<Valor> {
    let c: Vec<char> = texto_alvo.chars().collect();
    let ms = re.buscar_todas(&c).map_err(erro_regex)?;
    Ok(Valor::vetor(
        ms.iter()
            .map(|m| v_texto(c[m.inicio..m.fim].iter().collect::<String>()))
            .collect(),
    ))
}

fn corresponde(texto_alvo: &str, re: &Regex) -> Resultado<Valor> {
    let c: Vec<char> = texto_alvo.chars().collect();
    Ok(Valor::Logico(
        re.corresponde_inteiro(&c).map_err(erro_regex)?,
    ))
}

/// Substitui cada correspondência por um texto (com `$1`, `${nome}`) ou pelo
/// que uma função devolve para o texto encontrado.
fn substituir_regex(vm: &mut Vm, alvo: &str, re: &Regex, novo: &Valor) -> Resultado<Valor> {
    match novo {
        Valor::Texto(m) => Ok(v_texto(re.substituir_todas(alvo, m).map_err(erro_regex)?)),
        f @ (Valor::Funcao(_) | Valor::Nativa(_) | Valor::Memo(_)) => {
            let c: Vec<char> = alvo.chars().collect();
            let ms = re.buscar_todas(&c).map_err(erro_regex)?;
            let mut s = String::new();
            let mut ultimo = 0;
            for m in &ms {
                s.extend(&c[ultimo..m.inicio]);
                let achado = v_texto(c[m.inicio..m.fim].iter().collect::<String>());
                let r = vm.chamar(f, &[achado])?;
                s.push_str(&vm.exibir_r(&r)?);
                ultimo = m.fim;
            }
            s.extend(&c[ultimo..]);
            Ok(v_texto(s))
        }
        v => Err(tipo_errado(
            "o substituto precisa ser um texto ou uma função",
            v,
        )),
    }
}

pub(crate) fn dividir_regex(alvo: &str, re: &Regex) -> Resultado<Valor> {
    Ok(Valor::vetor(
        re.dividir(alvo)
            .map_err(erro_regex)?
            .into_iter()
            .map(v_texto)
            .collect(),
    ))
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "regex" => |_, a| {
            let p = texto(a, 0)?;
            let o = match arg(a, 1) {
                Some(_) => texto(a, 1)?.to_string(),
                None => String::new(),
            };
            Ok(nativos::valor(RegexV(
                Regex::nova(&p, &o).map_err(erro_regex)?,
            )))
        },
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    use Receptor::*;
    Some(match (rec, nome) {
        (Texto, "apararInicio") => |_, a| Ok(v_texto(texto(a, 0)?.trim_start())),
        (Texto, "apararFim") => |_, a| Ok(v_texto(texto(a, 0)?.trim_end())),
        (Texto, "concatenar") => |vm, a| {
            let mut s = texto(a, 0)?.to_string();
            for x in &a[1..] {
                s.push_str(&vm.exibir_r(x)?);
            }
            Ok(v_texto(s))
        },
        (Texto, "encontrarUltimo") => |_, a| {
            let t = texto(a, 0)?;
            let p = texto(a, 1)?;
            Ok(match t.rfind(&*p) {
                Some(b) => Valor::Inteiro(grafema_do_byte(&t, b)),
                None => Valor::Nulo,
            })
        },
        (Texto, "subtexto") => |_, a| {
            let fim = arg(a, 2).map(|_| int(a, 2)).transpose()?;
            Ok(v_texto(fatiar_texto(&texto(a, 0)?, int(a, 1)?, fim)))
        },
        (Texto, "tudoMaiusculo") => |_, a| Ok(v_texto(texto(a, 0)?.to_uppercase())),
        (Texto, "tudoMinusculo") => |_, a| Ok(v_texto(texto(a, 0)?.to_lowercase())),
        (Texto, "particao") => |_, a| {
            let t = texto(a, 0)?;
            let sep = texto(a, 1)?;
            if sep.is_empty() {
                return Err(invalida("partição: o separador está vazio"));
            }
            Ok(match t.split_once(&*sep) {
                Some((x, y)) => Valor::tupla(vec![v_texto(x), Valor::Texto(sep), v_texto(y)]),
                None => Valor::tupla(vec![Valor::Texto(t), v_texto(""), v_texto("")]),
            })
        },
        (Texto, "substituirTodos") => |vm, a| {
            let t = texto(a, 0)?;
            let novo = a.get(2).cloned().unwrap_or(Valor::Nulo);
            match a.get(1) {
                Some(Valor::Texto(p)) => {
                    if p.is_empty() {
                        return Err(invalida("substituirTodos: o texto a procurar está vazio"));
                    }
                    match &novo {
                        Valor::Texto(n) => Ok(v_texto(t.replace(&**p, n))),
                        _ => {
                            // função: o padrão vira regex literal
                            let mut esc = String::new();
                            for c in p.chars() {
                                if !c.is_alphanumeric() && c != ' ' {
                                    esc.push('\\');
                                }
                                esc.push(c);
                            }
                            let re = crate::regex::Regex::nova(&esc, "").map_err(erro_regex)?;
                            substituir_regex(vm, &t, &re, &novo)
                        }
                    }
                }
                _ => {
                    let re = regex_de(a, 1)?;
                    substituir_regex(vm, &t, &re, &novo)
                }
            }
        },
        (Texto, "centralizar") => |_, a| preencher(a, true, true),
        (Texto, "preencherEsquerda") => |_, a| preencher(a, true, false),
        (Texto, "preencherDireita") => |_, a| preencher(a, false, true),
        (Texto, "eLetra") => |_, a| {
            let t = texto(a, 0)?;
            let ok = !t.is_empty()
                && grafemas::grafemas(&t)
                    .iter()
                    .all(|g| g.chars().next().is_some_and(|c| c.is_alphabetic()));
            Ok(Valor::Logico(ok))
        },
        (Texto, "eDigito") => |_, a| todos(a, |c| c.is_ascii_digit()),
        (Texto, "eEspaco") => |_, a| todos(a, char::is_whitespace),
        (Texto, "bytes") => |_, a| {
            Ok(Valor::vetor(
                texto(a, 0)?
                    .bytes()
                    .map(|b| Valor::Inteiro(b as i64))
                    .collect(),
            ))
        },
        (Texto, "escalares") => |_, a| {
            Ok(Valor::vetor(
                texto(a, 0)?.chars().map(Valor::Caractere).collect(),
            ))
        },
        (Texto, "grafemas") => |_, a| {
            Ok(Valor::vetor(
                grafemas::grafemas(&texto(a, 0)?)
                    .into_iter()
                    .map(v_texto)
                    .collect(),
            ))
        },
        (Texto, "corresponde") => |_, a| corresponde(&texto(a, 0)?, &regex_de(a, 1)?),
        (Texto, "buscar") => |_, a| buscar(&texto(a, 0)?, &regex_de(a, 1)?),
        (Texto, "buscarTodos") => |_, a| buscar_todos_textos(&texto(a, 0)?, &regex_de(a, 1)?),
        (Texto, "formatar") => formatar,
        // regex
        (Regex, "corresponde") => |_, a| corresponde(&texto(a, 1)?, &regex_de(a, 0)?),
        (Regex, "buscar") => |_, a| buscar(&texto(a, 1)?, &regex_de(a, 0)?),
        (Regex, "buscarTodos") => |_, a| {
            let re = regex_de(a, 0)?;
            let t = texto(a, 1)?;
            let c: Vec<char> = t.chars().collect();
            let ms = re.buscar_todas(&c).map_err(erro_regex)?;
            let mapa = mapa_grafemas(&t);
            Ok(Valor::vetor(
                ms.iter()
                    .map(|m| nativos::valor(CorrespV::nova(&re, &c, m, &|i| mapa[i])))
                    .collect(),
            ))
        },
        (Regex, "substituirTodos") => |vm, a| {
            let re = regex_de(a, 0)?;
            let novo = a.get(2).cloned().unwrap_or(Valor::Nulo);
            substituir_regex(vm, &texto(a, 1)?, &re, &novo)
        },
        (Regex, "dividir") => |_, a| dividir_regex(&texto(a, 1)?, &regex_de(a, 0)?),
        (Regex, "padrao") => |_, a| Ok(v_texto(regex_de(a, 0)?.padrao())),
        (Regex, "opcoes") => |_, a| Ok(v_texto(regex_de(a, 0)?.opcoes().texto())),
        (Regex, "nomes") => |_, a| {
            Ok(Valor::vetor(
                regex_de(a, 0)?
                    .nomes()
                    .iter()
                    .map(|(n, _)| v_texto(n))
                    .collect(),
            ))
        },
        // correspondência
        (Correspondencia, "texto") => {
            |_, a| nativos::com::<CorrespV, _>(a, 0, "correspondência", |m| Ok(v_texto(&m.texto)))
        }
        (Correspondencia, "inicio") => |_, a| {
            nativos::com::<CorrespV, _>(a, 0, "correspondência", |m| {
                Ok(Valor::Inteiro(m.inicio as i64))
            })
        },
        (Correspondencia, "fim") => |_, a| {
            nativos::com::<CorrespV, _>(a, 0, "correspondência", |m| {
                Ok(Valor::Inteiro(m.fim as i64))
            })
        },
        (Correspondencia, "grupo") => |_, a| {
            let qual = a.get(1).cloned().unwrap_or(Valor::Nulo);
            nativos::com::<CorrespV, _>(a, 0, "correspondência", |m| {
                let g = match &qual {
                    Valor::Nulo | Valor::Ausente => 0,
                    Valor::Inteiro(n) if *n >= 0 && (*n as usize) < m.grupos.len() => *n as usize,
                    Valor::Inteiro(n) => {
                        return Err(ErroExec::novo(
                            "E3007",
                            format!(
                                "a expressão tem {} grupo{}; o grupo {n} não existe",
                                m.grupos.len() - 1,
                                if m.grupos.len() == 2 { "" } else { "s" }
                            ),
                        ))
                    }
                    Valor::Texto(t) => match m.nomes.iter().find(|(n, _)| **n == **t) {
                        Some((_, g)) => *g,
                        None => {
                            return Err(ErroExec::novo(
                                "E3008",
                                format!("não existe grupo chamado {:?}", &**t),
                            )
                            .sugerindo("grupos nomeados se escrevem (?<nome>...)"))
                        }
                    },
                    v => return Err(tipo_errado("o grupo é escolhido por número ou por nome", v)),
                };
                Ok(match &m.grupos[g] {
                    Some(s) => v_texto(s),
                    None => Valor::Nulo,
                })
            })
        },
        (Correspondencia, "grupos") => |_, a| {
            nativos::com::<CorrespV, _>(a, 0, "correspondência", |m| {
                Ok(Valor::vetor(
                    m.grupos[1..]
                        .iter()
                        .map(|g| g.as_deref().map(v_texto).unwrap_or(Valor::Nulo))
                        .collect(),
                ))
            })
        },
        (Correspondencia, "nomeados") => |_, a| {
            nativos::com::<CorrespV, _>(a, 0, "correspondência", |m| {
                let mut d = gandr_vm::Dic::default();
                for (n, g) in &m.nomes {
                    let v = m.grupos[*g].as_deref().map(v_texto).unwrap_or(Valor::Nulo);
                    let k = v_texto(n);
                    d.inserir(gandr_vm::Chave::de(&k).unwrap(), k, v);
                }
                Ok(Valor::Dicionario(std::rc::Rc::new(
                    std::cell::RefCell::new(d),
                )))
            })
        },
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn fatias_por_grafema() {
        assert_eq!(fatiar_texto("ae\u{301}b", 1, Some(2)), "e\u{301}");
        assert_eq!(fatiar_texto("abc", -2, None), "bc");
        assert_eq!(inverter_texto("🇧🇷👍🏽a"), "a👍🏽🇧🇷");
        assert_eq!(sem_acentos("e\u{301}ção"), "ecao");
        assert_eq!(mapa_grafemas("e\u{301}x"), vec![0, 0, 1, 2]);
    }
}
