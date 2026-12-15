//! Módulos padrão (matemática, tempo, arquivos, sistema, formatos), conjuntos,
//! `comparar` e as funções de reflexão.

use crate::{arg, int, real, texto, v_texto, vetor};
use gandr_semantica::Receptor;
use gandr_vm::{exibir_real, Chave, Dic, ErroExec, FnNativa, Resultado, Valor, Vm};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

fn erro_arquivo(caminho: &str, e: std::io::Error) -> ErroExec {
    let motivo = match e.kind() {
        std::io::ErrorKind::NotFound => "o arquivo não existe".to_string(),
        std::io::ErrorKind::PermissionDenied => "sem permissão".to_string(),
        _ => e.to_string(),
    };
    ErroExec::novo(
        "E3060",
        format!("não consegui usar o arquivo \"{caminho}\": {motivo}"),
    )
    .sugerindo(
        "confira o caminho; caminhos relativos partem da pasta onde o programa foi executado",
    )
}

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

fn milhares(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut r = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            r.push('.');
        }
        r.push(c);
    }
    if n < 0 {
        format!("-{r}")
    } else {
        r
    }
}

/// Até que profundidade `formatos.json` desce (mais que isso é quase sempre
/// um defeito, e cada nível usa a pilha do Rust).
const JSON_PROFUNDIDADE: usize = 500;

/// O valor em JSON. `caminho` guarda as coleções abertas agora: uma coleção
/// que contém a si mesma não tem representação em JSON e vira erro.
fn json(v: &Valor, s: &mut String) -> Resultado<()> {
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

fn reais_br(x: f64, casas: usize) -> String {
    let s = format!("{:.*}", casas, x.abs());
    let (int, frac) = match s.split_once('.') {
        Some((a, b)) => (a.to_string(), Some(b.to_string())),
        None => (s, None),
    };
    let n: i64 = int.parse().unwrap_or(0);
    let mut r = milhares(n);
    if let Some(f) = frac {
        r.push(',');
        r.push_str(&f);
    }
    if x < 0.0 && r.chars().any(|c| c != '0' && c != ',' && c != '.') {
        r.insert(0, '-');
    }
    r
}

fn data_hora() -> (i64, i64, i64, i64, i64, i64) {
    let seg = gandr_vm::relogio::agora_segundos() as i64;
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
        "conjunto" => |_, a| novo_conjunto(vetor(a, 0)?.borrow().iter().cloned()),
        "aleatório.embaralhar" => |vm, a| {
            let v = vetor(a, 0)?;
            let n = v.borrow().len();
            for i in (1..n).rev() {
                let j = (vm.proximo_aleatorio() % (i as u64 + 1)) as usize;
                v.borrow_mut().swap(i, j);
            }
            Ok(Valor::Nulo)
        },
        "matemática.pi" => |_, _| Ok(Valor::Real(std::f64::consts::PI)),
        "matemática.e" => |_, _| Ok(Valor::Real(std::f64::consts::E)),
        "matemática.infinito" => |_, _| Ok(Valor::Real(f64::INFINITY)),
        "matemática.raiz" => |_, a| {
            let x = real(a, 0)?;
            if x < 0.0 {
                return Err(ErroExec::novo(
                    "E3003",
                    format!("raiz de número negativo ({})", exibir_real(x)),
                ));
            }
            Ok(Valor::Real(x.sqrt()))
        },
        "matemática.potência" => |_, a| real_ou_erro(real(a, 0)?.powf(real(a, 1)?), "potência"),
        "matemática.seno" => |_, a| Ok(Valor::Real(real(a, 0)?.sin())),
        "matemática.cosseno" => |_, a| Ok(Valor::Real(real(a, 0)?.cos())),
        "matemática.tangente" => |_, a| Ok(Valor::Real(real(a, 0)?.tan())),
        "matemática.arcoSeno" => |_, a| real_ou_erro(real(a, 0)?.asin(), "arcoSeno"),
        "matemática.arcoCosseno" => |_, a| real_ou_erro(real(a, 0)?.acos(), "arcoCosseno"),
        "matemática.arcoTangente" => |_, a| Ok(Valor::Real(real(a, 0)?.atan())),
        "matemática.arcoTangente2" => |_, a| Ok(Valor::Real(real(a, 0)?.atan2(real(a, 1)?))),
        "matemática.log" => |_, a| real_ou_erro(real(a, 0)?.ln(), "log"),
        "matemática.log10" => |_, a| real_ou_erro(real(a, 0)?.log10(), "log10"),
        "matemática.log2" => |_, a| real_ou_erro(real(a, 0)?.log2(), "log2"),
        "matemática.exp" => |_, a| Ok(Valor::Real(real(a, 0)?.exp())),
        "matemática.piso" => |_, a| {
            Ok(Valor::Inteiro(crate::para_inteiro(
                real(a, 0)?.floor(),
                "piso",
            )?))
        },
        "matemática.teto" => |_, a| {
            Ok(Valor::Inteiro(crate::para_inteiro(
                real(a, 0)?.ceil(),
                "teto",
            )?))
        },
        "matemática.arredondar" => |_, a| {
            let x = real(a, 0)?;
            let casas = arg(a, 1)
                .map(|_| int(a, 1))
                .transpose()?
                .unwrap_or(0)
                .clamp(0, 15);
            let f = 10f64.powi(casas as i32);
            Ok(Valor::Real((x * f).round() / f))
        },
        "matemática.absoluto" => |_, a| Ok(Valor::Real(real(a, 0)?.abs())),
        "matemática.radianos" => |_, a| Ok(Valor::Real(real(a, 0)?.to_radians())),
        "matemática.graus" => |_, a| Ok(Valor::Real(real(a, 0)?.to_degrees())),
        "matemática.mdc" => |_, a| Ok(Valor::Inteiro(mdc(int(a, 0)?, int(a, 1)?))),
        "matemática.mmc" => |_, a| {
            let (x, y) = (int(a, 0)?, int(a, 1)?);
            if x == 0 || y == 0 {
                return Ok(Valor::Inteiro(0));
            }
            (x / mdc(x, y))
                .checked_mul(y)
                .map(|n| Valor::Inteiro(n.abs()))
                .ok_or_else(gandr_vm::estouro)
        },
        "matemática.fatorial" => |_, a| {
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
        "tempo.agora" => |_, _| Ok(Valor::Real(gandr_vm::relogio::agora_segundos())),
        "tempo.milissegundos" => |vm, _| Ok(Valor::Inteiro(vm.inicio.elapsed().as_millis() as i64)),
        "tempo.dormir" => |_, a| {
            let ms = int(a, 0)?.max(0) as u64;
            gandr_vm::relogio::dormir(ms);
            Ok(Valor::Nulo)
        },
        "tempo.data" => |_, _| {
            let (y, m, d, ..) = data_hora();
            Ok(v_texto(format!("{d:02}/{m:02}/{y:04}")))
        },
        "tempo.hora" => |_, _| {
            let (.., h, mi, s) = data_hora();
            Ok(v_texto(format!("{h:02}:{mi:02}:{s:02}")))
        },
        "arquivos.ler" => |_, a| {
            let c = texto(a, 0)?;
            std::fs::read_to_string(&*c)
                .map(v_texto)
                .map_err(|e| erro_arquivo(&c, e))
        },
        "arquivos.linhas" => |_, a| {
            let c = texto(a, 0)?;
            let t = std::fs::read_to_string(&*c).map_err(|e| erro_arquivo(&c, e))?;
            Ok(Valor::vetor(t.lines().map(v_texto).collect()))
        },
        "arquivos.escrever" => |_, a| {
            let c = texto(a, 0)?;
            std::fs::write(&*c, texto(a, 1)?.as_bytes()).map_err(|e| erro_arquivo(&c, e))?;
            Ok(Valor::Nulo)
        },
        "arquivos.acrescentar" => |_, a| {
            use std::io::Write;
            let c = texto(a, 0)?;
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&*c)
                .map_err(|e| erro_arquivo(&c, e))?;
            f.write_all(texto(a, 1)?.as_bytes())
                .map_err(|e| erro_arquivo(&c, e))?;
            Ok(Valor::Nulo)
        },
        "arquivos.existe" => {
            |_, a| Ok(Valor::Logico(std::path::Path::new(&*texto(a, 0)?).exists()))
        }
        "arquivos.remover" => |_, a| {
            let c = texto(a, 0)?;
            std::fs::remove_file(&*c).map_err(|e| erro_arquivo(&c, e))?;
            Ok(Valor::Nulo)
        },
        "sistema.argumentos" => {
            |vm, _| Ok(Valor::vetor(vm.argumentos.iter().map(v_texto).collect()))
        }
        "sistema.sair" => |_, a| {
            let c = arg(a, 0).map(|_| int(a, 0)).transpose()?.unwrap_or(0);
            Err(ErroExec::novo("E0000", c.to_string()))
        },
        "sistema.variável" => |_, a| {
            Ok(std::env::var(&*texto(a, 0)?)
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
        "formatos.milhares" => |_, a| Ok(v_texto(milhares(int(a, 0)?))),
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
        (Conjunto, "adicionar") => |_, a| {
            let d = conjunto_arg(a, 0)?;
            let x = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let k = chave(&x)?;
            d.borrow_mut().inserir(k, x, Valor::Nulo);
            Ok(Valor::Nulo)
        },
        (Conjunto, "remover") => |_, a| {
            let d = conjunto_arg(a, 0)?;
            let k = chave(a.get(1).unwrap_or(&Valor::Nulo))?;
            let r = d.borrow_mut().remover(&k).is_some();
            Ok(Valor::Logico(r))
        },
        (Conjunto, "contém") => |_, a| {
            let d = conjunto_arg(a, 0)?;
            let r =
                Chave::de(a.get(1).unwrap_or(&Valor::Nulo)).is_some_and(|k| d.borrow().contem(&k));
            Ok(Valor::Logico(r))
        },
        (Conjunto, "união") => |_, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let itens: Vec<Valor> = x
                .borrow()
                .entradas
                .iter()
                .chain(y.borrow().entradas.iter())
                .map(|(k, _)| k.clone())
                .collect();
            novo_conjunto(itens)
        },
        (Conjunto, "interseção") => |_, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let y = y.borrow();
            let itens: Vec<Valor> = x
                .borrow()
                .entradas
                .iter()
                .filter(|(k, _)| Chave::de(k).is_some_and(|c| y.contem(&c)))
                .map(|(k, _)| k.clone())
                .collect();
            novo_conjunto(itens)
        },
        (Conjunto, "diferença") => |_, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let y = y.borrow();
            let itens: Vec<Valor> = x
                .borrow()
                .entradas
                .iter()
                .filter(|(k, _)| !Chave::de(k).is_some_and(|c| y.contem(&c)))
                .map(|(k, _)| k.clone())
                .collect();
            novo_conjunto(itens)
        },
        (Conjunto, "diferençaSimétrica") => |_, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let (x, y) = (x.borrow(), y.borrow());
            let so_em = |a: &Dic, b: &Dic| -> Vec<Valor> {
                a.entradas
                    .iter()
                    .filter(|(k, _)| !Chave::de(k).is_some_and(|c| b.contem(&c)))
                    .map(|(k, _)| k.clone())
                    .collect()
            };
            let mut itens = so_em(&x, &y);
            itens.extend(so_em(&y, &x));
            novo_conjunto(itens)
        },
        (Conjunto, "éSubconjunto") => |_, a| {
            let (x, y) = (conjunto_arg(a, 0)?, conjunto_arg(a, 1)?);
            let y = y.borrow();
            let r = x
                .borrow()
                .entradas
                .iter()
                .all(|(k, _)| Chave::de(k).is_some_and(|c| y.contem(&c)));
            Ok(Valor::Logico(r))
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
        (Valor::Objeto(x), Valor::Objeto(y)) => Rc::ptr_eq(x, y),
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
