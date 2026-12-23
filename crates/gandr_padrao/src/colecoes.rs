//! Funções globais e métodos de coleções e números que completam a seção 11
//! da especificação: conversões (`lógico`, `tupla`, `dicionário`), busca com
//! função (`encontrar`, `encontrarÍndice`...), os apelidos da outra linguagem e os
//! métodos de vetor, dicionário, tupla, inteiro e real.

use crate::{
    arg, chamar_bool, int, invalida, modulos, ordenar_por, real, tipo_errado, v_texto, vazia, vetor,
};
use gandr_semantica::Receptor;
use gandr_vm::{exibir_real, Chave, Dic, ErroExec, FnNativa, Resultado, Valor, Vm};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

fn funcao(a: &[Valor], i: usize) -> Valor {
    a.get(i).cloned().unwrap_or(Valor::Nulo)
}

/// Primeiro (ou último) elemento para o qual `f` devolve verdadeiro.
fn achar(
    vm: &mut Vm,
    itens: &[Valor],
    f: &Valor,
    do_fim: bool,
) -> Resultado<Option<(usize, Valor)>> {
    let n = itens.len();
    for k in 0..n {
        let i = if do_fim { n - 1 - k } else { k };
        if chamar_bool(vm, f, &itens[i])? {
            return Ok(Some((i, itens[i].clone())));
        }
    }
    Ok(None)
}

fn encontrar(vm: &mut Vm, v: &Valor, f: &Valor, do_fim: bool, indice: bool) -> Resultado<Valor> {
    let itens = match v {
        Valor::Vetor(x) => x.borrow().clone(),
        v => return Err(tipo_errado("esperava vetor", v)),
    };
    Ok(match achar(vm, &itens, f, do_fim)? {
        Some((i, x)) => {
            if indice {
                Valor::Inteiro(i as i64)
            } else {
                x
            }
        }
        None => Valor::Nulo,
    })
}

fn para_cada(vm: &mut Vm, v: &Valor, f: &Valor) -> Resultado<Valor> {
    let itens = match v {
        Valor::Vetor(x) => x.borrow().to_vec(),
        Valor::Conjunto(d) => d.borrow().entradas.iter().map(|(k, _)| k.clone()).collect(),
        Valor::Tupla(t) => t.to_vec(),
        v => return Err(tipo_errado("esperava vetor", v)),
    };
    let laco = crate::Laco::novo(&[f], &itens);
    for x in &itens {
        laco.chamar(vm, f, std::slice::from_ref(x))?;
    }
    Ok(Valor::Nulo)
}

/// Ordena comparando o resultado de `chave(x)`.
pub(crate) fn ordenar_com_chave(
    vm: &mut Vm,
    itens: &mut Vec<Valor>,
    chave: &Valor,
) -> Resultado<()> {
    let mut pares = Vec::with_capacity(itens.len());
    let laco = crate::Laco::novo(&[chave], itens);
    for x in itens.drain(..) {
        let k = laco.chamar(vm, chave, std::slice::from_ref(&x))?;
        pares.push(Valor::tupla(vec![k, x]));
    }
    ordenar_por(&mut pares, &mut |a, b| {
        let (Valor::Tupla(a), Valor::Tupla(b)) = (a, b) else {
            unreachable!()
        };
        modulos::comparar_vm(vm, &a[0], &b[0])
    })?;
    itens.extend(pares.into_iter().map(|p| match p {
        Valor::Tupla(t) => t[1].clone(),
        _ => unreachable!(),
    }));
    Ok(())
}

/// Maior ou menor elemento pela chave.
pub(crate) fn extremo_com_chave(
    vm: &mut Vm,
    itens: &[Valor],
    chave: &Valor,
    maior: bool,
) -> Resultado<Valor> {
    let nome = if maior { "maximo" } else { "minimo" };
    let Some(primeiro) = itens.first() else {
        return Err(vazia(nome));
    };
    let mut melhor = primeiro.clone();
    let laco = crate::Laco::novo(&[chave], itens);
    let mut chave_melhor = laco.chamar(vm, chave, std::slice::from_ref(primeiro))?;
    for x in &itens[1..] {
        let k = laco.chamar(vm, chave, std::slice::from_ref(x))?;
        let o = modulos::comparar_vm(vm, &k, &chave_melhor)?;
        if (maior && o == Ordering::Greater) || (!maior && o == Ordering::Less) {
            melhor = x.clone();
            chave_melhor = k;
        }
    }
    Ok(melhor)
}

/// Conjunto de valores para `distintos`, `união`, `interseção` e `exceto`:
/// usa o hash quando o valor tem chave e a igualdade da linguagem quando não tem.
#[derive(Default)]
struct Vistos {
    chaves: std::collections::HashSet<Chave>,
    soltos: Vec<Valor>,
}

impl Vistos {
    fn de(vm: &mut Vm, itens: &[Valor]) -> Resultado<Vistos> {
        let mut v = Vistos::default();
        for x in itens {
            v.marcar(vm, x)?;
        }
        Ok(v)
    }

    fn tem(&self, vm: &mut Vm, x: &Valor) -> Resultado<bool> {
        if let Some(k) = Chave::de(x) {
            return Ok(self.chaves.contains(&k));
        }
        for y in &self.soltos {
            if vm.igual_valores(y, x)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Marca `x` e diz se ele é novo.
    fn marcar(&mut self, vm: &mut Vm, x: &Valor) -> Resultado<bool> {
        if let Some(k) = Chave::de(x) {
            return Ok(self.chaves.insert(k));
        }
        if self.tem(vm, x)? {
            return Ok(false);
        }
        self.soltos.push(x.clone());
        Ok(true)
    }
}

/// Os itens sem repetição (pela chave, quando há uma), na ordem em que aparecem.
fn distintos(vm: &mut Vm, itens: Vec<Valor>, chave: Option<&Valor>) -> Resultado<Vec<Valor>> {
    let mut vistos = Vistos::default();
    let mut r = Vec::new();
    let laco = crate::Laco::novo(&chave.into_iter().collect::<Vec<_>>(), &itens);
    for x in itens {
        let k = match chave {
            Some(f) => laco.chamar(vm, f, std::slice::from_ref(&x))?,
            None => x.clone(),
        };
        if vistos.marcar(vm, &k)? {
            r.push(x);
        }
    }
    Ok(r)
}

/// `interseção` (`manter` verdadeiro) e `exceto` (falso), sem repetição.
fn filtrar_por_outro(vm: &mut Vm, a: &[Valor], manter: bool) -> Resultado<Valor> {
    let itens = vetor(a, 0)?.borrow().to_vec();
    let outro = vetor(a, 1)?.borrow().to_vec();
    let b = Vistos::de(vm, &outro)?;
    let mut vistos = Vistos::default();
    let mut r = Vec::new();
    for x in itens {
        if b.tem(vm, &x)? == manter && vistos.marcar(vm, &x)? {
            r.push(x);
        }
    }
    Ok(Valor::vetor(r))
}

/// `ordenadoPor` e `ordenadoPorDecrescente`: cópia ordenada, estável.
fn ordenado_por(vm: &mut Vm, a: &[Valor], decrescente: bool) -> Resultado<Valor> {
    let mut itens = vetor(a, 0)?.borrow().to_vec();
    let f = funcao(a, 1);
    if decrescente {
        // inverte, ordena de forma estável e inverte de novo: os iguais
        // mantêm a ordem original, como no OrderByDescending
        itens.reverse();
        ordenar_com_chave(vm, &mut itens, &f)?;
        itens.reverse();
    } else {
        ordenar_com_chave(vm, &mut itens, &f)?;
    }
    Ok(Valor::vetor(itens))
}

/// Quantos itens do começo passam no teste (para `pegarEnquanto` e `pularEnquanto`).
fn prefixo(vm: &mut Vm, itens: &[Valor], f: &Valor) -> Resultado<usize> {
    let mut n = 0;
    for x in itens {
        if !chamar_bool(vm, f, x)? {
            break;
        }
        n += 1;
    }
    Ok(n)
}

/// Quantidade de `pegar` e `pular`: negativa é erro, maior que o vetor vale o vetor todo.
fn quantidade(a: &[Valor], tamanho: usize, nome: &str) -> Resultado<usize> {
    let n = int(a, 1)?;
    if n < 0 {
        return Err(invalida(format!(
            "{nome}: a quantidade não pode ser negativa, mas é {n}"
        )));
    }
    Ok((n as usize).min(tamanho))
}

fn novo_dic(d: Dic) -> Valor {
    Valor::Dicionario(Rc::new(RefCell::new(d)))
}

fn chave_de(v: &Valor) -> Resultado<Chave> {
    Chave::de(v).ok_or_else(|| {
        ErroExec::new_tipo(format!(
            "{} não pode ser chave de dicionário (só valores que não mudam: números, textos, tuplas, registros)",
            v.nome_tipo()
        ))
    })
}

fn dic_arg(a: &[Valor], i: usize) -> Resultado<Rc<RefCell<Dic>>> {
    match a.get(i) {
        Some(Valor::Dicionario(d)) => Ok(d.clone()),
        Some(v) => Err(tipo_errado("esperava dicionário", v)),
        None => Err(ErroExec::new_tipo("faltou um dicionário")),
    }
}

fn tupla_arg(a: &[Valor]) -> Resultado<gandr_vm::Fina<Valor>> {
    match a.first() {
        Some(Valor::Tupla(t)) => Ok(t.clone()),
        Some(v) => Err(tipo_errado("esperava tupla", v)),
        None => Err(ErroExec::new_tipo("esperava tupla")),
    }
}

fn mdc(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a as i64
}

fn positivo(n: i64, o_que: &str) -> Resultado<usize> {
    if n <= 0 {
        return Err(invalida(format!(
            "{o_que} precisa ser maior que zero, mas é {n}"
        )));
    }
    Ok(n as usize)
}

/// Representação de um real numa base (2 ou 16), com a parte fracionária.
fn real_na_base(x: f64, base: u32) -> String {
    if !x.is_finite() {
        return exibir_real(x);
    }
    let neg = x < 0.0;
    let x = x.abs();
    let int = x.trunc();
    let mut frac = x - int;
    let mut s = if int < 1.8e19 {
        let n = int as u64;
        if base == 2 {
            format!("{n:b}")
        } else {
            format!("{n:X}")
        }
    } else {
        return exibir_real(if neg { -x } else { x });
    };
    if frac > 0.0 {
        s.push('.');
        let mut casas = 0;
        while frac > 0.0 && casas < 52 {
            frac *= base as f64;
            let d = frac.trunc() as u32;
            s.push(char::from_digit(d, base).unwrap().to_ascii_uppercase());
            frac -= d as f64;
            casas += 1;
        }
    }
    if neg {
        s.insert(0, '-');
    }
    s
}

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "logico" => |_, a| match arg(a, 0) {
            Some(Valor::Logico(b)) => Ok(Valor::Logico(*b)),
            Some(Valor::Inteiro(n)) => Ok(Valor::Logico(*n != 0)),
            Some(Valor::Texto(t)) => {
                let s = gandr_diagnosticos::sem_acentos(t.trim()).to_lowercase();
                match s.as_str() {
                    "verdadeiro" | "sim" | "v" => Ok(Valor::Logico(true)),
                    "falso" | "nao" | "f" => Ok(Valor::Logico(false)),
                    _ => Err(ErroExec::novo(
                        "E3003",
                        format!("não dá para converter {:?} em lógico", &**t),
                    )
                    .sugerindo(
                        "os textos aceitos são \"verdadeiro\", \"falso\", \"sim\" e \"não\"",
                    )),
                }
            }
            Some(v) => Err(tipo_errado(
                "lógico() converte lógicos, inteiros e textos",
                v,
            )),
            None => Err(ErroExec::novo("E3010", "lógico() de um valor nulo")),
        },
        "tupla" => |_, a| match arg(a, 0) {
            Some(Valor::Vetor(v)) => Ok(Valor::tupla(v.borrow().to_vec())),
            Some(Valor::Tupla(t)) => Ok(Valor::Tupla(t.clone())),
            Some(v) => Err(tipo_errado("tupla() recebe um vetor", v)),
            None => Ok(Valor::tupla(Vec::new())),
        },
        "dicionario" => |_, a| {
            let mut d = Dic::default();
            match arg(a, 0) {
                None => {}
                Some(Valor::Dicionario(x)) => d = x.borrow().clone(),
                Some(Valor::Vetor(v)) => {
                    for (i, p) in v.borrow().iter().enumerate() {
                        let (k, x) = match p {
                            Valor::Tupla(t) if t.len() == 2 => (t[0].clone(), t[1].clone()),
                            Valor::Vetor(t) if t.borrow().len() == 2 => {
                                let t = t.borrow();
                                (t[0].clone(), t[1].clone())
                            }
                            v => {
                                return Err(tipo_errado(
                                    &format!("dicionário() espera pares (chave, valor); o elemento {i} não é um par"),
                                    v,
                                ))
                            }
                        };
                        d.inserir(chave_de(&k)?, k, x);
                    }
                }
                Some(v) => {
                    return Err(tipo_errado(
                        "dicionário() recebe um vetor de pares (chave, valor)",
                        v,
                    ))
                }
            }
            Ok(novo_dic(d))
        },
        "ordenar" => |vm, a| {
            let v = vetor(a, 0)?;
            let mut itens = std::mem::take(&mut *v.borrow_mut());
            let r = match arg(a, 1).cloned() {
                None => crate::ordenar_natural(vm, itens.como_vec()),
                Some(f) => ordenar_por(itens.como_vec(), &mut |x, y| {
                    comparar_por_funcao(vm, &f, x, y)
                }),
            };
            *v.borrow_mut() = itens;
            r.map(|_| Valor::Vetor(v))
        },
        "encontrar" | "primeiroEmCondicao" => {
            |vm, a| encontrar(vm, &funcao(a, 0), &funcao(a, 1), false, false)
        }
        "encontrarIndice" => |vm, a| encontrar(vm, &funcao(a, 0), &funcao(a, 1), false, true),
        "encontrarUltimo" => |vm, a| encontrar(vm, &funcao(a, 0), &funcao(a, 1), true, false),
        "encontrarUltimoIndice" => |vm, a| encontrar(vm, &funcao(a, 0), &funcao(a, 1), true, true),
        "paraCada" => |vm, a| para_cada(vm, &funcao(a, 0), &funcao(a, 1)),
        "inverter" => |_, a| match arg(a, 0) {
            Some(Valor::Vetor(v)) => Ok(Valor::vetor(v.borrow().iter().rev().cloned().collect())),
            Some(Valor::Texto(t)) => Ok(v_texto(crate::texto::inverter_texto(t))),
            Some(Valor::Tupla(t)) => Ok(Valor::tupla(t.iter().rev().cloned().collect())),
            Some(v) => Err(tipo_errado("inverter recebe um vetor ou um texto", v)),
            None => Err(ErroExec::novo("E3010", "inverter de um valor nulo")),
        },
        "filtrarPor" => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let f = funcao(a, 1);
            let mut r = Vec::new();
            for x in itens {
                if chamar_bool(vm, &f, &x)? {
                    r.push(x);
                }
            }
            Ok(Valor::vetor(r))
        },
        "todosEmCondicao" => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let f = funcao(a, 1);
            for x in &itens {
                if !chamar_bool(vm, &f, x)? {
                    return Ok(Valor::Logico(false));
                }
            }
            Ok(Valor::Logico(true))
        },
        "incluido" => |vm, a| {
            let x = funcao(a, 1);
            let itens = vetor(a, 0)?.borrow().to_vec();
            for y in &itens {
                if vm.igual_valores(y, &x)? {
                    return Ok(Valor::Logico(true));
                }
            }
            Ok(Valor::Logico(false))
        },
        "aleatorioEntre" => |vm, a| {
            let (x, y) = (int(a, 0)?, int(a, 1)?);
            if x > y {
                return Err(invalida(format!(
                    "sorteio entre {x} e {y}: o mínimo é maior que o máximo"
                )));
            }
            let faixa = (y as i128 - x as i128 + 1) as u128;
            let r = (vm.proximo_aleatorio() as u128 % faixa) as i128 + x as i128;
            Ok(Valor::Inteiro(r as i64))
        },
        "longo" => |vm, a| crate::nativa("inteiro").expect("inteiro existe")(vm, a),
        "numero" => |vm, a| crate::nativa("real").expect("real existe")(vm, a),
        "aleatorio.amostra" => |vm, a| {
            let mut itens = vetor(a, 0)?.borrow().to_vec();
            let k = int(a, 1)?;
            if k < 0 || k as usize > itens.len() {
                return Err(invalida(format!(
                    "amostra de {k} elementos de um vetor com {}",
                    itens.len()
                ))
                .sugerindo("a quantidade vai de 0 até o tamanho do vetor"));
            }
            // Fisher-Yates parcial: os k primeiros viram a amostra
            let n = itens.len();
            for i in 0..k as usize {
                let j = i + (vm.proximo_aleatorio() % (n - i) as u64) as usize;
                itens.swap(i, j);
            }
            itens.truncate(k as usize);
            Ok(Valor::vetor(itens))
        },
        _ => return None,
    })
}

fn comparar_por_funcao(vm: &mut Vm, f: &Valor, x: &Valor, y: &Valor) -> Resultado<Ordering> {
    match vm.chamar(f, &[x.clone(), y.clone()])? {
        Valor::Inteiro(n) => Ok(n.cmp(&0)),
        Valor::Real(r) => Ok(r.partial_cmp(&0.0).unwrap_or(Ordering::Equal)),
        v => Err(tipo_errado(
            "o comparador precisa devolver inteiro (negativo, zero ou positivo)",
            &v,
        )),
    }
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    use Receptor::*;
    Some(match (rec, nome) {
        // ----- vetor -----
        (Vetor, "empilhar") => |_, a| {
            let v = vetor(a, 0)?;
            v.borrow_mut().extend(a[1..].iter().cloned());
            Ok(Valor::Vetor(v))
        },
        (Vetor, "concatenar") => |_, a| {
            let mut r = vetor(a, 0)?.borrow().to_vec();
            for (i, x) in a[1..].iter().enumerate() {
                match x {
                    Valor::Vetor(o) => r.extend(o.borrow().iter().cloned()),
                    v => {
                        return Err(tipo_errado(
                            &format!(
                                "concatenar junta vetores; o argumento {} não é vetor",
                                i + 1
                            ),
                            v,
                        )
                        .sugerindo("para acrescentar elementos soltos, use adicionar"))
                    }
                }
            }
            Ok(Valor::vetor(r))
        },
        (Vetor, "encaixar") => |_, a| {
            let v = vetor(a, 0)?;
            let n = v.borrow().len() as i64;
            let mut ini = int(a, 1)?;
            if ini < 0 {
                ini = (n + ini).max(0);
            }
            let ini = ini.min(n) as usize;
            let qtd = int(a, 2)?;
            if qtd < 0 {
                return Err(invalida(format!("encaixar: quantidade negativa ({qtd})")));
            }
            let fim = (ini + qtd as usize).min(n as usize);
            let novos: Vec<Valor> = a[3..].to_vec();
            let removidos: Vec<Valor> = v.borrow_mut().splice(ini..fim, novos).collect();
            Ok(Valor::vetor(removidos))
        },
        (Vetor, "filtrarPor") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let f = funcao(a, 1);
            let mut r = Vec::new();
            for x in itens {
                if chamar_bool(vm, &f, &x)? {
                    r.push(x);
                }
            }
            Ok(Valor::vetor(r))
        },
        (Vetor, "paraTupla") => |_, a| Ok(Valor::tupla(vetor(a, 0)?.borrow().to_vec())),
        (Vetor, "ordenarPor") => |vm, a| {
            let v = vetor(a, 0)?;
            let mut itens = std::mem::take(&mut *v.borrow_mut());
            let r = ordenar_com_chave(vm, itens.como_vec(), &funcao(a, 1));
            *v.borrow_mut() = itens;
            r.map(|_| Valor::Nulo)
        },
        (Vetor, "embaralhar") => |vm, a| {
            let v = vetor(a, 0)?;
            let n = v.borrow().len();
            // com semente: embaralhamento reproduzível, sem mexer no sorteio do programa
            let mut estado = match arg(a, 1) {
                Some(_) => Some((int(a, 1)? as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
                None => None,
            };
            for i in (1..n).rev() {
                let r = match &mut estado {
                    Some(x) => {
                        *x ^= *x >> 12;
                        *x ^= *x << 25;
                        *x ^= *x >> 27;
                        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
                    }
                    None => vm.proximo_aleatorio(),
                };
                let j = (r % (i as u64 + 1)) as usize;
                v.borrow_mut().swap(i, j);
            }
            Ok(Valor::Nulo)
        },
        (Vetor, "buscaBinaria") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let x = funcao(a, 1);
            let (mut lo, mut hi) = (0usize, itens.len());
            while lo < hi {
                let m = (lo + hi) / 2;
                match modulos::comparar_vm(vm, &itens[m], &x)? {
                    Ordering::Equal => return Ok(Valor::Inteiro(m as i64)),
                    Ordering::Less => lo = m + 1,
                    Ordering::Greater => hi = m,
                }
            }
            Ok(Valor::Nulo)
        },
        (Vetor, "unicos") | (Vetor, "distintos") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let mut r: Vec<Valor> = Vec::new();
            let mut vistos = std::collections::HashSet::new();
            for x in itens {
                match Chave::de(&x) {
                    Some(k) => {
                        if vistos.insert(k) {
                            r.push(x);
                        }
                    }
                    None => {
                        let mut ja = false;
                        for y in &r {
                            if vm.igual_valores(y, &x)? {
                                ja = true;
                                break;
                            }
                        }
                        if !ja {
                            r.push(x);
                        }
                    }
                }
            }
            Ok(Valor::vetor(r))
        },
        (Vetor, "distintosPor") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let f = funcao(a, 1);
            Ok(Valor::vetor(distintos(vm, itens, Some(&f))?))
        },
        (Vetor, "uniao") => |vm, a| {
            let mut itens = vetor(a, 0)?.borrow().to_vec();
            itens.extend(vetor(a, 1)?.borrow().iter().cloned());
            Ok(Valor::vetor(distintos(vm, itens, None)?))
        },
        (Vetor, "intersecao") => |vm, a| filtrar_por_outro(vm, a, true),
        (Vetor, "exceto") => |vm, a| filtrar_por_outro(vm, a, false),
        (Vetor, "ordenadoPor") => |vm, a| ordenado_por(vm, a, false),
        (Vetor, "ordenadoPorDecrescente") => |vm, a| ordenado_por(vm, a, true),
        (Vetor, "pegar") => |_, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let n = quantidade(a, itens.len(), "pegar")?;
            Ok(Valor::vetor(itens[..n].to_vec()))
        },
        (Vetor, "pular") => |_, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let n = quantidade(a, itens.len(), "pular")?;
            Ok(Valor::vetor(itens[n..].to_vec()))
        },
        (Vetor, "pegarEnquanto") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let n = prefixo(vm, &itens, &funcao(a, 1))?;
            Ok(Valor::vetor(itens[..n].to_vec()))
        },
        (Vetor, "pularEnquanto") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let n = prefixo(vm, &itens, &funcao(a, 1))?;
            Ok(Valor::vetor(itens[n..].to_vec()))
        },
        (Vetor, "maximoPor") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            extremo_com_chave(vm, &itens, &funcao(a, 1), true)
        },
        (Vetor, "minimoPor") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            extremo_com_chave(vm, &itens, &funcao(a, 1), false)
        },
        (Vetor, "contarQuando") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let f = funcao(a, 1);
            let mut n = 0;
            for x in &itens {
                if chamar_bool(vm, &f, x)? {
                    n += 1;
                }
            }
            Ok(Valor::Inteiro(n))
        },
        (Vetor, "achatar") => |_, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let mut r = Vec::new();
            for x in itens {
                match x {
                    Valor::Vetor(v) => r.extend(v.borrow().iter().cloned()),
                    outro => r.push(outro),
                }
            }
            Ok(Valor::vetor(r))
        },
        (Vetor, "mapearEAchatar") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let f = funcao(a, 1);
            let mut r = Vec::new();
            let laco = crate::Laco::novo(&[&f], &itens);
            for x in &itens {
                match laco.chamar(vm, &f, std::slice::from_ref(x))? {
                    Valor::Vetor(v) => r.extend(v.borrow().iter().cloned()),
                    outro => {
                        return Err(tipo_errado(
                            "mapearEAchatar: a função precisa devolver um vetor",
                            &outro,
                        ));
                    }
                }
            }
            Ok(Valor::vetor(r))
        },
        (Vetor, "paraDicionario") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let fk = funcao(a, 1);
            let fv = funcao(a, 2);
            let mut d = Dic::default();
            let laco = crate::Laco::novo(&[&fk, &fv], &itens);
            for x in itens {
                let k = laco.chamar(vm, &fk, std::slice::from_ref(&x))?;
                let c = chave_de(&k)?;
                if d.contem(&c) {
                    return Err(ErroExec::novo(
                        "E3012",
                        format!(
                            "paraDicionário: a chave `{}` aparece mais de uma vez",
                            vm.exibir(&k)
                        ),
                    )
                    .sugerindo("para juntar os itens de mesma chave, use `agruparPor`"));
                }
                let v = match fv {
                    Valor::Nulo => x,
                    _ => laco.chamar(vm, &fv, std::slice::from_ref(&x))?,
                };
                d.inserir(c, k, v);
            }
            Ok(novo_dic(d))
        },
        (Vetor, "agrupar") | (Vetor, "agruparPor") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let f = funcao(a, 1);
            let mut d = Dic::default();
            let laco = crate::Laco::novo(&[&f], &itens);
            for x in itens {
                let k = laco.chamar(vm, &f, std::slice::from_ref(&x))?;
                let c = chave_de(&k)?;
                match d.obter(&c) {
                    Some(Valor::Vetor(g)) => g.borrow_mut().push(x),
                    _ => d.inserir(c, k, Valor::vetor(vec![x])),
                }
            }
            Ok(novo_dic(d))
        },
        (Vetor, "janelas") => |_, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let k = positivo(int(a, 1)?, "o tamanho da janela")?;
            Ok(Valor::vetor(
                itens.windows(k).map(|w| Valor::vetor(w.to_vec())).collect(),
            ))
        },
        (Vetor, "pedacos") => |_, a| {
            let itens = vetor(a, 0)?.borrow().to_vec();
            let k = positivo(int(a, 1)?, "o tamanho do pedaço")?;
            Ok(Valor::vetor(
                itens.chunks(k).map(|w| Valor::vetor(w.to_vec())).collect(),
            ))
        },
        (Vetor, "zipar") => |_, a| {
            let x = vetor(a, 0)?;
            let y = vetor(a, 1)?;
            let r = x
                .borrow()
                .iter()
                .zip(y.borrow().iter())
                .map(|(p, q)| Valor::tupla(vec![p.clone(), q.clone()]))
                .collect();
            Ok(Valor::vetor(r))
        },
        (Vetor, "encontrar") => |vm, a| encontrar(vm, &funcao(a, 0), &funcao(a, 1), false, false),
        (Vetor, "encontrarIndice") => {
            |vm, a| encontrar(vm, &funcao(a, 0), &funcao(a, 1), false, true)
        }
        (Vetor, "encontrarUltimo") => {
            |vm, a| encontrar(vm, &funcao(a, 0), &funcao(a, 1), true, false)
        }
        (Vetor, "encontrarUltimoIndice") => {
            |vm, a| encontrar(vm, &funcao(a, 0), &funcao(a, 1), true, true)
        }
        (Vetor, "paraCada") => |vm, a| para_cada(vm, &funcao(a, 0), &funcao(a, 1)),
        // ----- dicionário -----
        (Dicionario, "mesclar") | (Dicionario, "concatenar") => |_, a| {
            let mut d = dic_arg(a, 0)?.borrow().clone();
            let outro = dic_arg(a, 1)?;
            for (k, v) in &outro.borrow().entradas {
                d.inserir(chave_de(k)?, k.clone(), v.clone());
            }
            Ok(novo_dic(d))
        },
        (Dicionario, "definirSeAusente") => |_, a| {
            let d = dic_arg(a, 0)?;
            let k = funcao(a, 1);
            let c = chave_de(&k)?;
            if let Some(v) = d.borrow().obter(&c) {
                return Ok(v.clone());
            }
            let v = funcao(a, 2);
            d.borrow_mut().inserir(c, k, v.clone());
            Ok(v)
        },
        (Dicionario, "contar") => |vm, a| {
            let x = funcao(a, 1);
            let valores: Vec<Valor> = dic_arg(a, 0)?
                .borrow()
                .entradas
                .iter()
                .map(|e| e.1.clone())
                .collect();
            let mut n = 0;
            for v in &valores {
                if vm.igual_valores(v, &x)? {
                    n += 1;
                }
            }
            Ok(Valor::Inteiro(n))
        },
        // ----- tupla -----
        (Tupla, "paraVetor") => |_, a| Ok(Valor::vetor(tupla_arg(a)?.to_vec())),
        (Tupla, "paraTexto") => |vm, a| {
            let t = Valor::Tupla(tupla_arg(a)?);
            Ok(v_texto(vm.exibir_r(&t)?))
        },
        // ----- inteiro -----
        (Inteiro, "arredondarParaBaixo")
        | (Inteiro, "arredondarParaCima")
        | (Inteiro, "truncar") => |_, a| Ok(Valor::Inteiro(int(a, 0)?)),
        (Inteiro, "arredondar") => |_, a| {
            let n = int(a, 0)?;
            let casas = arg(a, 1).map(|_| int(a, 1)).transpose()?.unwrap_or(0);
            if casas >= 0 {
                return Ok(Valor::Inteiro(n));
            }
            // casas negativas: arredonda para dezenas, centenas...
            let f = 10i128.pow((-casas).min(18) as u32);
            let x = n as i128;
            let r = (x + if x >= 0 { f / 2 } else { -(f / 2) }) / f * f;
            i64::try_from(r)
                .map(Valor::Inteiro)
                .map_err(|_| gandr_vm::estouro())
        },
        (Inteiro, "formatar") => |_, a| {
            let casas = arg(a, 1).map(|_| int(a, 1)).transpose()?;
            Ok(v_texto(match casas {
                None => int(a, 0)?.to_string(),
                Some(c) => crate::formatar_valor(int(a, 0)? as f64, Some(c.clamp(0, 20)), None),
            }))
        },
        (Inteiro, "raiz") | (Real, "raiz") => |_, a| {
            let x = real(a, 0)?;
            if x < 0.0 {
                return Err(invalida(format!("raiz de número negativo: {}", exibir_real(x)))
                    .explicando("entre os números reais, a raiz quadrada só existe para valores maiores ou iguais a zero"));
            }
            Ok(Valor::Real(x.sqrt()))
        },
        (Inteiro, "potencia") => |_, a| {
            let (b, e) = (int(a, 0)?, int(a, 1)?);
            if e < 0 {
                return Err(ErroExec::novo(
                    "E3004",
                    format!("expoente negativo em potência de inteiros: {b}.potencia({e})"),
                )
                .sugerindo("use real(b).potencia(e) para ter um resultado real"));
            }
            let e = u32::try_from(e).map_err(|_| gandr_vm::estouro())?;
            b.checked_pow(e)
                .map(Valor::Inteiro)
                .ok_or_else(gandr_vm::estouro)
        },
        (Real, "potencia") => |_, a| Ok(Valor::Real(real(a, 0)?.powf(real(a, 1)?))),
        (Inteiro, "mdc") => |_, a| Ok(Valor::Inteiro(mdc(int(a, 0)?, int(a, 1)?))),
        (Inteiro, "mmc") => |_, a| {
            let (x, y) = (int(a, 0)?, int(a, 1)?);
            if x == 0 || y == 0 {
                return Ok(Valor::Inteiro(0));
            }
            (x / mdc(x, y))
                .checked_mul(y)
                .and_then(i64::checked_abs)
                .map(Valor::Inteiro)
                .ok_or_else(gandr_vm::estouro)
        },
        (Inteiro, "eFinito") => |_, _| Ok(Valor::Logico(true)),
        (Inteiro, "eNaN") => |_, _| Ok(Valor::Logico(false)),
        (Real, "eFinito") => |_, a| Ok(Valor::Logico(real(a, 0)?.is_finite())),
        (Real, "eNaN") => |_, a| Ok(Valor::Logico(real(a, 0)?.is_nan())),
        (Inteiro, "limitar") => |_, a| {
            let (x, lo, hi) = (int(a, 0)?, int(a, 1)?, int(a, 2)?);
            if lo > hi {
                return Err(invalida(format!(
                    "limitar({lo}, {hi}): o mínimo é maior que o máximo"
                )));
            }
            Ok(Valor::Inteiro(x.clamp(lo, hi)))
        },
        (Real, "limitar") => |_, a| {
            let (x, lo, hi) = (real(a, 0)?, real(a, 1)?, real(a, 2)?);
            if lo > hi || lo.is_nan() || hi.is_nan() {
                return Err(invalida(format!(
                    "limitar({}, {}): o mínimo é maior que o máximo",
                    exibir_real(lo),
                    exibir_real(hi)
                )));
            }
            Ok(Valor::Real(x.clamp(lo, hi)))
        },
        (Real, "paraBinario") => |_, a| Ok(v_texto(real_na_base(real(a, 0)?, 2))),
        (Real, "paraHexadecimal") => |_, a| Ok(v_texto(real_na_base(real(a, 0)?, 16))),
        _ => return None,
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn bases_de_reais() {
        assert_eq!(real_na_base(2.5, 2), "10.1");
        assert_eq!(real_na_base(-0.75, 2), "-0.11");
        assert_eq!(real_na_base(255.5, 16), "FF.8");
        assert_eq!(real_na_base(3.0, 2), "11");
    }
}
