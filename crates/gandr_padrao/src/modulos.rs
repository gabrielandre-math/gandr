//! Módulos padrão (matemática, tempo, arquivos, sistema, formatos), conjuntos,
//! `comparar` e as funções de reflexão.

use crate::{arg, int, real, texto, v_texto, vetor};
use gandr_semantica::Receptor;
use gandr_vm::dispersao::usa_dispersao;
use gandr_vm::{casas_fixas, exibir_real, Chave, Dic, ErroExec, FnNativa, Resultado, Valor, Vm};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

fn conjunto_arg(a: &[Valor], i: usize) -> Resultado<Rc<RefCell<Dic>>> {
    match a.get(i) {
        Some(Valor::Conjunto(d)) => Ok(d.clone()),
        Some(v) => Err(ErroExec::new_tipo(format!(
            "esperava conjunto, mas recebeu {}",
            v.nome_tipo()
        ))),
        None => Err(ErroExec::new_tipo("faltou um conjunto")),
    }
}

fn chave(v: &Valor) -> Resultado<Chave> {
    Chave::de(v).ok_or_else(|| {
        ErroExec::new_tipo(format!(
            "{} não pode entrar num conjunto (só valores que não mudam: números, textos, tuplas, registros)",
            v.nome_tipo()
        ))
    })
}

fn novo_conjunto(itens: impl IntoIterator<Item = Valor>) -> Resultado<Valor> {
    let mut d = Dic::default();
    for x in itens {
        let k = chave(&x)?;
        d.inserir(k, x, Valor::Nulo);
    }
    Ok(Valor::Conjunto(Rc::new(RefCell::new(d))))
}

/// Conjunto novo que respeita a `dispersão()` dos objetos.
fn conjunto_com(vm: &mut Vm, itens: Vec<Valor>) -> Resultado<Valor> {
    if !itens.iter().any(usa_dispersao) {
        return novo_conjunto(itens);
    }
    let pares = itens.into_iter().map(|x| (x, Valor::Nulo)).collect();
    Ok(Valor::Conjunto(vm.dic_de_pares(pares)?))
}

fn itens_de(d: &Rc<RefCell<Dic>>) -> Vec<Valor> {
    d.borrow().entradas.iter().map(|(k, _)| k.clone()).collect()
}

/// Os itens de `de` que estão (ou não, com `dentro` falso) em `outro`.
fn filtrar(
    vm: &mut Vm,
    de: &Rc<RefCell<Dic>>,
    outro: &Rc<RefCell<Dic>>,
    dentro: bool,
) -> Resultado<Vec<Valor>> {
    let mut r = Vec::new();
    for k in itens_de(de) {
        if vm.dic_contem(outro, &k)? == dentro {
            r.push(k);
        }
    }
    Ok(r)
}

fn ordem(o: Ordering) -> Valor {
    Valor::Inteiro(match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    })
}

fn mdc(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a as i64
}

/// Os algarismos de um número sem sinal, de três em três: 1234567 é 1.234.567.
pub(crate) fn milhares(algarismos: &str) -> String {
    let mut r = String::new();
    for (i, c) in algarismos.chars().enumerate() {
        if i > 0 && (algarismos.len() - i).is_multiple_of(3) {
            r.push('.');
        }
        r.push(c);
    }
    r
}

/// Até que profundidade `formatos.json` desce (mais que isso é quase sempre
/// um defeito, e cada nível usa a pilha do Rust).
const JSON_PROFUNDIDADE: usize = 500;

/// O valor em JSON. `caminho` guarda as coleções abertas agora: uma coleção
/// que contém a si mesma não tem representação em JSON e vira erro.
pub(crate) fn json(v: &Valor, s: &mut String) -> Resultado<()> {
    json_em(v, s, &mut Vec::new())
}

fn erro_json_ciclo(v: &Valor) -> ErroExec {
    ErroExec::novo(
        "E3013",
        format!(
            "o {} contém a si mesmo (um ciclo) e não pode virar JSON",
            v.nome_tipo()
        ),
    )
    .explicando("JSON só representa árvores: um vetor, dicionário ou objeto que aparece dentro de si mesmo nunca terminaria de ser escrito")
    .sugerindo("guarde um identificador (um número ou um nome) no lugar da referência que fecha o ciclo")
}

fn json_em(v: &Valor, s: &mut String, caminho: &mut Vec<usize>) -> Resultado<()> {
    let e = match v {
        Valor::Vetor(_)
        | Valor::Tupla(_)
        | Valor::Conjunto(_)
        | Valor::Dicionario(_)
        | Valor::Objeto(_) => v.endereco(),
        _ => None,
    };
    if let Some(e) = e {
        if caminho.contains(&e) {
            return Err(erro_json_ciclo(v));
        }
        if caminho.len() >= JSON_PROFUNDIDADE {
            return Err(ErroExec::novo(
                "E3013",
                format!("o valor tem mais de {JSON_PROFUNDIDADE} níveis, um dentro do outro, e não pode virar JSON"),
            ));
        }
        caminho.push(e);
    }
    json_dentro(v, s, caminho)?;
    if e.is_some() {
        caminho.pop();
    }
    Ok(())
}

fn json_dentro(v: &Valor, s: &mut String, caminho: &mut Vec<usize>) -> Resultado<()> {
    match v {
        Valor::Nulo | Valor::Ausente => s.push_str("null"),
        Valor::Logico(b) => s.push_str(if *b { "true" } else { "false" }),
        Valor::Inteiro(n) => s.push_str(&n.to_string()),
        Valor::Real(r) => {
            if r.is_finite() {
                s.push_str(&exibir_real(*r))
            } else {
                s.push_str("null")
            }
        }
        Valor::Texto(t) => texto_json(t, s),
        Valor::Caractere(c) => texto_json(&c.to_string(), s),
        Valor::Vetor(x) => {
            let itens = x.borrow().clone();
            lista_json(&itens, s, caminho)?
        }
        Valor::Tupla(t) => lista_json(t, s, caminho)?,
        Valor::Conjunto(d) => {
            let itens: Vec<Valor> = d.borrow().entradas.iter().map(|(k, _)| k.clone()).collect();
            lista_json(&itens, s, caminho)?
        }
        Valor::Dicionario(d) => {
            let entradas = d.borrow().entradas.clone();
            s.push('{');
            for (i, (k, x)) in entradas.iter().enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                match k {
                    Valor::Texto(t) => texto_json(t, s),
                    k => texto_json(&k.exibir(&[]), s),
                }
                s.push_str(": ");
                json_em(x, s, caminho)?;
            }
            s.push('}');
        }
        Valor::Objeto(o) => {
            let nomes = o.nomes_campos();
            let campos = o.campos.borrow().clone();
            if o.classe.tipo == 3 && nomes.is_empty() {
                if let Some(i) = o.variante {
                    texto_json(&o.classe.variantes[i as usize].0, s);
                    return Ok(());
                }
            }
            s.push('{');
            for (i, (n, x)) in nomes.iter().zip(campos.iter()).enumerate() {
                if i > 0 {
                    s.push_str(", ");
                }
                texto_json(n, s);
                s.push_str(": ");
                json_em(x, s, caminho)?;
            }
            s.push('}');
        }
        Valor::Celula(c) => {
            let x = c.borrow().clone();
            json_em(&x, s, caminho)?
        }
        v => texto_json(&v.exibir(&[]), s),
    }
    Ok(())
}

fn lista_json(itens: &[Valor], s: &mut String, caminho: &mut Vec<usize>) -> Resultado<()> {
    s.push('[');
    for (i, x) in itens.iter().enumerate() {
        if i > 0 {
            s.push_str(", ");
        }
        json_em(x, s, caminho)?;
    }
    s.push(']');
    Ok(())
}

fn texto_json(t: &str, s: &mut String) {
    s.push('"');
    for c in t.chars() {
        match c {
            '"' => s.push_str("\\\""),
            '\\' => s.push_str("\\\\"),
            '\n' => s.push_str("\\n"),
            '\t' => s.push_str("\\t"),
            '\r' => s.push_str("\\r"),
            c if (c as u32) < 0x20 => s.push_str(&format!("\\u{:04x}", c as u32)),
            c => s.push(c),
        }
    }
    s.push('"');
}

pub(crate) fn reais_br(x: f64, casas: usize) -> String {
    if !x.is_finite() {
        return exibir_real(x);
    }
    let s = casas_fixas(x.abs(), casas);
    let mut r = match s.split_once('.') {
        Some((int, frac)) => format!("{},{frac}", milhares(int)),
        None => milhares(&s),
    };
    if x < 0.0 && r.contains(|c: char| c.is_ascii_digit() && c != '0') {
        r.insert(0, '-');
    }
    r
}

fn data_hora(vm: &Vm) -> (i64, i64, i64, i64, i64, i64) {
    let seg = vm.ambiente.agora_segundos() as i64;
    let dias = seg.div_euclid(86_400);
    let resto = seg.rem_euclid(86_400);
    // algoritmo de Howard Hinnant para converter dias em data civil
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d, resto / 3600, resto % 3600 / 60, resto % 60)
}

fn real_ou_erro(x: f64, o_que: &str) -> Resultado<Valor> {
    if x.is_nan() {
        Err(ErroExec::novo(
            "E3003",
            format!("{o_que}: o resultado não é um número"),
        ))
    } else {
        Ok(Valor::Real(x))
    }
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "refletir" => |vm, a| Ok(vm.refletir(a.first().unwrap_or(&Valor::Nulo))),
        "conjunto" => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            conjunto_com(vm, itens)
        },
        "aleatorio.embaralhar" => |vm, a| {
            let v = vetor(a, 0)?;
            let n = v.borrow().len();
            for i in (1..n).rev() {
                let j = (vm.proximo_aleatorio() % (i as u64 + 1)) as usize;
                v.borrow_mut().swap(i, j);
            }
            Ok(Valor::Nulo)
        },
        "matematica.pi" => |_, _| Ok(Valor::Real(std::f64::consts::PI)),
        "matematica.e" => |_, _| Ok(Valor::Real(std::f64::consts::E)),
        "matematica.infinito" => |_, _| Ok(Valor::Real(f64::INFINITY)),
        "matematica.raiz" => |_, a| {
            let x = real(a, 0)?;
            if x < 0.0 {
                return Err(ErroExec::novo(
                    "E3003",
                    format!("raiz de número negativo ({})", exibir_real(x)),
                ));
            }
            Ok(Valor::Real(x.sqrt()))
        },
        "matematica.potencia" => |_, a| real_ou_erro(real(a, 0)?.powf(real(a, 1)?), "potencia"),
        "matematica.seno" => |_, a| Ok(Valor::Real(real(a, 0)?.sin())),
        "matematica.cosseno" => |_, a| Ok(Valor::Real(real(a, 0)?.cos())),
        "matematica.tangente" => |_, a| Ok(Valor::Real(real(a, 0)?.tan())),
        "matematica.arcoSeno" => |_, a| real_ou_erro(real(a, 0)?.asin(), "arcoSeno"),
        "matematica.arcoCosseno" => |_, a| real_ou_erro(real(a, 0)?.acos(), "arcoCosseno"),
        "matematica.arcoTangente" => |_, a| Ok(Valor::Real(real(a, 0)?.atan())),
        "matematica.arcoTangente2" => |_, a| Ok(Valor::Real(real(a, 0)?.atan2(real(a, 1)?))),
        "matematica.log" => |_, a| real_ou_erro(real(a, 0)?.ln(), "log"),
        "matematica.log10" => |_, a| real_ou_erro(real(a, 0)?.log10(), "log10"),
        "matematica.log2" => |_, a| real_ou_erro(real(a, 0)?.log2(), "log2"),
        "matematica.exp" => |_, a| Ok(Valor::Real(real(a, 0)?.exp())),
        "matematica.piso" => |_, a| {
            Ok(Valor::Inteiro(crate::para_inteiro(
                real(a, 0)?.floor(),
                "piso",
            )?))
        },
        "matematica.teto" => |_, a| {
            Ok(Valor::Inteiro(crate::para_inteiro(
                real(a, 0)?.ceil(),
                "teto",
            )?))
        },
        "matematica.arredondar" => |_, a| {
            let x = real(a, 0)?;
            let casas = arg(a, 1).map(|_| int(a, 1)).transpose()?;
            Ok(Valor::Real(crate::arredondar_casas(x, casas)))
        },
        "matematica.absoluto" => |_, a| Ok(Valor::Real(real(a, 0)?.abs())),
        "matematica.radianos" => |_, a| Ok(Valor::Real(real(a, 0)?.to_radians())),
        "matematica.graus" => |_, a| Ok(Valor::Real(real(a, 0)?.to_degrees())),
        "matematica.mdc" => |_, a| Ok(Valor::Inteiro(mdc(int(a, 0)?, int(a, 1)?))),
        "matematica.mmc" => |_, a| {
            let (x, y) = (int(a, 0)?, int(a, 1)?);
            if x == 0 || y == 0 {
                return Ok(Valor::Inteiro(0));
            }
            (x / mdc(x, y))
                .checked_mul(y)
                .map(|n| Valor::Inteiro(n.abs()))
                .ok_or_else(gandr_vm::estouro)
        },
        "matematica.fatorial" => |_, a| {
            let n = int(a, 0)?;
            if n < 0 {
                return Err(ErroExec::novo("E3012", "fatorial de número negativo"));
            }
            let mut r: i64 = 1;
            for i in 2..=n {
                r = r.checked_mul(i).ok_or_else(gandr_vm::estouro)?;
            }
            Ok(Valor::Inteiro(r))
        },
        "tempo.agora" => |vm, _| Ok(Valor::Real(vm.ambiente.agora_segundos())),
        "tempo.milissegundos" => |vm, _| Ok(Valor::Inteiro(vm.inicio.elapsed().as_millis() as i64)),
        "tempo.dormir" => |vm, a| {
            let ms = int(a, 0)?.max(0) as u64;
            vm.dormir(ms)?;
            Ok(Valor::Nulo)
        },
        "tempo.data" => |vm, _| {
            let (y, m, d, ..) = data_hora(vm);
            Ok(v_texto(format!("{d:02}/{m:02}/{y:04}")))
        },
        "tempo.hora" => |vm, _| {
            let (.., h, mi, s) = data_hora(vm);
            Ok(v_texto(format!("{h:02}:{mi:02}:{s:02}")))
        },
        "arquivos.ler" => |vm, a| {
            let c = texto(a, 0)?;
            vm.ambiente.ler_arquivo(&c).map(v_texto)
        },
        "arquivos.linhas" => |vm, a| {
            let c = texto(a, 0)?;
            let t = vm.ambiente.ler_arquivo(&c)?;
            Ok(Valor::vetor(t.lines().map(v_texto).collect()))
        },
        "arquivos.escrever" => |vm, a| {
            let c = texto(a, 0)?;
            vm.ambiente.gravar_arquivo(&c, &texto(a, 1)?, false)?;
            Ok(Valor::Nulo)
        },
        "arquivos.acrescentar" => |vm, a| {
            let c = texto(a, 0)?;
            vm.ambiente.gravar_arquivo(&c, &texto(a, 1)?, true)?;
            Ok(Valor::Nulo)
        },
        "arquivos.existe" => |vm, a| Ok(Valor::Logico(vm.ambiente.existe_arquivo(&texto(a, 0)?)?)),
        "arquivos.remover" => |vm, a| {
            let c = texto(a, 0)?;
            vm.ambiente.remover_arquivo(&c)?;
            Ok(Valor::Nulo)
        },
        "sistema.argumentos" => {
            |vm, _| Ok(Valor::vetor(vm.argumentos.iter().map(v_texto).collect()))
        }
        "sistema.sair" => |_, a| {
            let c = arg(a, 0).map(|_| int(a, 0)).transpose()?.unwrap_or(0);
            Err(ErroExec::novo("E0000", c.to_string()))
        },
        "sistema.variavel" => |vm, a| {
            Ok(vm
                .ambiente
                .variavel(&texto(a, 0)?)
                .map(v_texto)
                .unwrap_or(Valor::Nulo))
        },
        "sistema.plataforma" => |_, _| {
            Ok(v_texto(match std::env::consts::OS {
                "macos" => "macos",
                "windows" => "windows",
                _ => "linux",
            }))
        },
        "formatos.json" => |_, a| {
            if arg(a, 1).is_some() {
                return crate::formatos::json_com_recuo(a);
            }
            let mut s = String::new();
            json(a.first().unwrap_or(&Valor::Nulo), &mut s)?;
            Ok(v_texto(s))
        },
        "formatos.moeda" => |_, a| Ok(v_texto(format!("R$ {}", reais_br(real(a, 0)?, 2)))),
        "formatos.porcentagem" => |_, a| {
            let x = real(a, 0)? * 100.0;
            let s = match arg(a, 1) {
                Some(_) => reais_br(x, int(a, 1)?.clamp(0, 15) as usize),
                None => exibir_real(x).replace('.', ","),
            };
            let s = s.strip_suffix(",0").map(String::from).unwrap_or(s);
            Ok(v_texto(format!("{s}%")))
        },
        "formatos.milhares" => |_, a| {
            let n = int(a, 0)?;
            let sinal = if n < 0 { "-" } else { "" };
            Ok(v_texto(format!(
                "{sinal}{}",
                milhares(&n.unsigned_abs().to_string())
            )))
        },
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    use Receptor::*;
    Some(match (rec, nome) {
        (Inteiro, "comparar") => |_, a| Ok(ordem(int(a, 0)?.cmp(&int(a, 1)?))),
        (Real, "comparar") => |_, a| {
            Ok(ordem(
                real(a, 0)?
                    .partial_cmp(&real(a, 1)?)
                    .unwrap_or(Ordering::Equal),
            ))
        },
        (Texto, "comparar") => |_, a| Ok(ordem(texto(a, 0)?.cmp(&texto(a, 1)?))),
        (Caractere, "comparar") => {
            |_, a| Ok(ordem(crate::caractere(a, 0)?.cmp(&crate::caractere(a, 1)?)))
        }
        (Conjunto, "tamanho") => {
            |_, a| Ok(Valor::Inteiro(conjunto_arg(a, 0)?.borrow().len() as i64))
        }
        (Conjunto, "vazio") => |_, a| Ok(Valor::Logico(conjunto_arg(a, 0)?.borrow().is_empty())),
        (Conjunto, "adicionar") => |vm, a| {
            let d = conjunto_arg(a, 0)?;
            let x = a.get(1).cloned().unwrap_or(Valor::Nulo);
            if usa_dispersao(&x) {
                vm.dic_inserir(&d, x, Valor::Nulo)?;
                return Ok(Valor::Nulo);
            }
            let k = chave(&x)?;
            d.borrow_mut().inserir(k, x, Valor::Nulo);
            Ok(Valor::Nulo)
        },
        (Conjunto, "remover") => |vm, a| {
            let d = conjunto_arg(a, 0)?;
            let x = a.get(1).unwrap_or(&Valor::Nulo);
            if usa_dispersao(x) {
                return Ok(Valor::Logico(vm.dic_remover(&d, x)?.is_some()));
            }
            let k = chave(x)?;
            let r = d.borrow_mut().remover(&k).is_some();
            Ok(Valor::Logico(r))
        },
        (Conjunto, "contem") => |vm, a| {
            let d = conjunto_arg(a, 0)?;
            Ok(Valor::Logico(
                vm.dic_contem(&d, a.get(1).unwrap_or(&Valor::Nulo))?,
            ))
        },
        (Conjunto, "uniao") => |vm, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let mut itens = itens_de(&x);
            itens.extend(itens_de(&y));
            conjunto_com(vm, itens)
        },
        (Conjunto, "intersecao") => |vm, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let itens = filtrar(vm, &x, &y, true)?;
            conjunto_com(vm, itens)
        },
        (Conjunto, "diferenca") => |vm, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let itens = filtrar(vm, &x, &y, false)?;
            conjunto_com(vm, itens)
        },
        (Conjunto, "diferencaSimetrica") => |vm, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let mut itens = filtrar(vm, &x, &y, false)?;
            itens.extend(filtrar(vm, &y, &x, false)?);
            conjunto_com(vm, itens)
        },
        (Conjunto, "eSubconjunto") => |vm, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let fora = filtrar(vm, &x, &y, false)?;
            Ok(Valor::Logico(fora.is_empty()))
        },
        (Conjunto, "paraVetor") => |_, a| {
            Ok(Valor::vetor(
                conjunto_arg(a, 0)?
                    .borrow()
                    .entradas
                    .iter()
                    .map(|(k, _)| k.clone())
                    .collect(),
            ))
        },
        (Conjunto, "limpar") => |_, a| {
            *conjunto_arg(a, 0)?.borrow_mut() = Dic::default();
            Ok(Valor::Nulo)
        },
        _ => return None,
    })
}

/// Usado por `mesmo`: identidade de objetos e coleções.
pub(crate) fn mesmo_objeto(a: &Valor, b: &Valor) -> Option<bool> {
    Some(match (a, b) {
        (Valor::Objeto(x), Valor::Objeto(y)) => gandr_vm::monte::Gc::ptr_eq(x, y),
        (Valor::Conjunto(x), Valor::Conjunto(y)) => Rc::ptr_eq(x, y),
        (Valor::Classe(x), Valor::Classe(y)) => Rc::ptr_eq(x, y),
        _ => return None,
    })
}

/// Comparação para ordenar que entende objetos (`comparar` ou `operador <`).
pub(crate) fn comparar_vm(vm: &mut Vm, a: &Valor, b: &Valor) -> Resultado<Ordering> {
    vm.comparar_valores(a, b)?.ok_or_else(|| {
        ErroExec::new_tipo(format!(
            "não dá para comparar {} com {}",
            a.descrever_tipo(),
            b.descrever_tipo()
        ))
        .sugerindo(
            "para ordenar objetos, a classe precisa implementar Comparável (método `comparar`)",
        )
    })
}
