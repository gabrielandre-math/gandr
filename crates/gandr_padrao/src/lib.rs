//! Biblioteca padrão do Gandr.
//!
//! As assinaturas (tipos, parâmetros, descrições) ficam em
//! `gandr_semantica::nativas`; aqui ficam as implementações, ligadas pelo nome.
//! O teste `toda_assinatura_tem_implementacao` garante que nenhuma falte.

mod arquivos;
mod brasil;
mod colecoes;
mod cripto;
mod dados;
mod desenhos;
mod ensino;
pub use ensino::{ajustar, estimar, ordens, valor_da_ordem, Ajuste, Ordem};
use gandr_vm::Txt;
mod estatistica;
mod exatos;
mod externo;
mod formatos;
mod grafico;
pub mod hashes;
mod imagens;
mod matematica;
mod modulos;
mod nativos;
mod numeros;
mod png;
mod rede;
/// O motor de expressões regulares (fica em `gandr_diagnosticos`, onde o
/// lexador também o usa para conferir o literal `r/.../`).
pub use gandr_diagnosticos::regex;
mod tempo;
pub mod testador;
mod texto;

use gandr_semantica::{Receptor, METODOS, NATIVAS};
use gandr_vm::{
    exibir_real, formatar_numero, Ambiente, Chave, DefMetodo, Dic, ErroExec, FnNativa, Lista,
    Resultado, Valor, Vm,
};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

/// Cria uma máquina virtual com toda a biblioteca padrão instalada.
pub fn nova_vm(ambiente: Box<dyn Ambiente>) -> Vm {
    let vm = Vm::new(nativas(), metodos(), ambiente);
    testador::nova_execucao(vm.monte.id());
    vm
}

/// As funções da biblioteca, na ordem de `NATIVAS`, seguidas das ocultas
/// que o compilador usa para os blocos `externo`.
pub fn nativas() -> Vec<(&'static str, FnNativa)> {
    let mut v: Vec<(&'static str, FnNativa)> = NATIVAS
        .iter()
        .map(|n| {
            (
                n.nome,
                nativa(n.nome)
                    .or_else(|| ensino::nativa(n.nome))
                    .or_else(|| nativa_nova(n.nome))
                    .or_else(|| exatos::nativa(n.nome))
                    .or_else(|| numeros::nativa(n.nome))
                    .unwrap_or_else(|| panic!("nativa sem implementação: {}", n.nome)),
            )
        })
        .collect();
    v.extend(externo::ocultas());
    v
}

pub fn metodos() -> Vec<DefMetodo> {
    METODOS
        .iter()
        .map(|m| DefMetodo {
            receptor: m.receptor as u8,
            nome: m.nome,
            f: metodo(m.receptor, m.nome)
                .or_else(|| ensino::metodo(m.receptor, m.nome))
                .or_else(|| metodo_novo(m.receptor, m.nome))
                .unwrap_or_else(|| {
                    panic!("método sem implementação: {}.{}", m.receptor.nome(), m.nome)
                }),
        })
        .collect()
}

/// Funções dos módulos de biblioteca separados por assunto.
fn nativa_nova(nome: &str) -> Option<FnNativa> {
    colecoes::nativa(nome)
        .or_else(|| texto::nativa(nome))
        .or_else(|| matematica::nativa(nome))
        .or_else(|| tempo::nativa(nome))
        .or_else(|| formatos::nativa(nome))
        .or_else(|| arquivos::nativa(nome))
        .or_else(|| estatistica::nativa(nome))
        .or_else(|| cripto::nativa(nome))
        .or_else(|| rede::nativa(nome))
        .or_else(|| brasil::nativa(nome))
        .or_else(|| desenhos::nativa(nome))
        .or_else(|| imagens::nativa(nome))
        .or_else(|| dados::nativa(nome))
        .or_else(|| grafico::nativa(nome))
}

fn metodo_novo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    texto::metodo(rec, nome)
        .or_else(|| colecoes::metodo(rec, nome))
        .or_else(|| matematica::metodo(rec, nome))
        .or_else(|| tempo::metodo(rec, nome))
        .or_else(|| arquivos::metodo(rec, nome))
        .or_else(|| rede::metodo(rec, nome))
        .or_else(|| imagens::metodo(rec, nome))
        .or_else(|| dados::metodo(rec, nome))
        .or_else(|| grafico::metodo(rec, nome))
}

// ----- utilidades ------------------------------------------------------------------

fn arg(args: &[Valor], i: usize) -> Option<&Valor> {
    match args.get(i) {
        None | Some(Valor::Ausente) | Some(Valor::Nulo) => None,
        Some(v) => Some(v),
    }
}

fn tipo_errado(o_que: &str, v: &Valor) -> ErroExec {
    ErroExec::new_tipo(format!("{o_que}, mas recebeu {}", v.nome_tipo()))
}

fn int(args: &[Valor], i: usize) -> Resultado<i64> {
    match arg(args, i) {
        Some(Valor::Inteiro(n)) => Ok(*n),
        Some(v) => Err(tipo_errado("esperava inteiro", v)),
        None => Err(ErroExec::new_tipo("faltou um argumento inteiro")),
    }
}

fn real(args: &[Valor], i: usize) -> Resultado<f64> {
    match arg(args, i) {
        Some(v) => v
            .como_real()
            .ok_or_else(|| tipo_errado("esperava número", v)),
        None => Err(ErroExec::new_tipo("faltou um argumento numérico")),
    }
}

fn texto(args: &[Valor], i: usize) -> Resultado<Txt> {
    match arg(args, i) {
        Some(Valor::Texto(t)) => Ok(t.clone()),
        Some(v) => Err(tipo_errado("esperava texto", v)),
        None => Err(ErroExec::new_tipo("faltou um argumento de texto")),
    }
}

fn vetor(args: &[Valor], i: usize) -> Resultado<Rc<RefCell<Lista>>> {
    match arg(args, i) {
        Some(Valor::Vetor(v)) => Ok(v.clone()),
        Some(v) => Err(tipo_errado("esperava vetor", v)),
        None => Err(ErroExec::new_tipo("faltou um vetor")),
    }
}

fn dic(args: &[Valor], i: usize) -> Resultado<Rc<RefCell<Dic>>> {
    match arg(args, i) {
        Some(Valor::Dicionario(d)) => Ok(d.clone()),
        Some(v) => Err(tipo_errado("esperava dicionário", v)),
        None => Err(ErroExec::new_tipo("faltou um dicionário")),
    }
}

fn caractere(args: &[Valor], i: usize) -> Resultado<char> {
    match arg(args, i) {
        Some(Valor::Caractere(c)) => Ok(*c),
        Some(v) => Err(tipo_errado("esperava caractere", v)),
        None => Err(ErroExec::new_tipo("faltou um caractere")),
    }
}

fn logico(v: Valor) -> Resultado<bool> {
    match v {
        Valor::Logico(b) => Ok(b),
        v => Err(tipo_errado("a função passada precisa devolver lógico", &v)),
    }
}

fn vazia(o_que: &str) -> ErroExec {
    ErroExec::novo("E3009", format!("{o_que}: a coleção está vazia"))
        .sugerindo("confira com `.vazio()` antes")
}

fn invalida(msg: impl Into<String>) -> ErroExec {
    ErroExec::novo("E3012", msg)
}

fn v_texto(s: impl AsRef<str>) -> Valor {
    Valor::texto(s.as_ref())
}

fn ok_vazio() -> Resultado<Valor> {
    Ok(Valor::Nulo)
}

fn para_inteiro(x: f64, o_que: &str) -> Resultado<i64> {
    if x.is_finite() && (-9.223_372_036_854_776e18..9.223_372_036_854_776e18).contains(&x) {
        Ok(x as i64)
    } else {
        Err(ErroExec::novo(
            "E3003",
            format!("{o_que}: {} não cabe num inteiro", exibir_real(x)),
        ))
    }
}

fn ler_texto_inteiro(t: &str) -> Option<i64> {
    let t = t.trim().replace('_', "");
    let t = t.strip_prefix('+').unwrap_or(&t);
    t.parse::<i64>().ok()
}

fn ler_texto_real(t: &str) -> Option<f64> {
    let t = t.trim();
    if t.is_empty() {
        return None;
    }
    // aceita vírgula decimal: "3,5"
    let t = if t.contains(',') && !t.contains('.') {
        t.replace(',', ".")
    } else {
        t.to_string()
    };
    let t = t.strip_prefix('+').unwrap_or(&t);
    if t.chars().any(|c| c.is_alphabetic() && c != 'e' && c != 'E') {
        return None;
    }
    t.parse::<f64>().ok()
}

/// Cópia profunda (vetores, dicionários, conjuntos e tuplas novos em todos
/// os níveis; ciclos continuam ciclos na cópia).
fn clonar_profundo(v: &Valor) -> Valor {
    v.clonar_profundo()
}

/// Ordenação estável (merge sort) com comparação que pode falhar.
///
/// Faz as mesmas comparações, na mesma ordem, que a intercalação de cima
/// para baixo (metade esquerda, metade direita, depois junta tirando da
/// direita só quando ela é menor), o que importa quando a comparação chama
/// código do programa. Ordena posições num só vetor auxiliar e só no fim
/// move os valores; num erro, `v` fica como estava.
fn ordenar_por(
    v: &mut Vec<Valor>,
    cmp: &mut dyn FnMut(&Valor, &Valor) -> Resultado<Ordering>,
) -> Resultado<()> {
    let n = v.len();
    if n < 2 {
        return Ok(());
    }
    let mut pos: Vec<usize> = (0..n).collect();
    let mut aux = vec![0usize; n];
    intercalar_posicoes(&mut pos, &mut aux, v, cmp)?;
    let mut tirar: Vec<Option<Valor>> = std::mem::take(v).into_iter().map(Some).collect();
    *v = pos
        .iter()
        .map(|&i| tirar[i].take().expect("posição repetida na ordenação"))
        .collect();
    Ok(())
}

fn intercalar_posicoes(
    pos: &mut [usize],
    aux: &mut [usize],
    v: &[Valor],
    cmp: &mut dyn FnMut(&Valor, &Valor) -> Resultado<Ordering>,
) -> Resultado<()> {
    let n = pos.len();
    if n < 2 {
        return Ok(());
    }
    let meio = n / 2;
    intercalar_posicoes(&mut pos[..meio], &mut aux[..meio], v, cmp)?;
    intercalar_posicoes(&mut pos[meio..], &mut aux[meio..], v, cmp)?;
    aux.copy_from_slice(pos);
    let (esq, dir) = aux.split_at(meio);
    let (mut i, mut j) = (0, 0);
    for lugar in pos.iter_mut() {
        let tira_dir = match (esq.get(i), dir.get(j)) {
            (Some(&a), Some(&b)) => cmp(&v[b], &v[a])? == Ordering::Less,
            (Some(_), None) => false,
            _ => true,
        };
        if tira_dir {
            *lugar = dir[j];
            j += 1;
        } else {
            *lugar = esq[i];
            i += 1;
        }
    }
    Ok(())
}

/// Ordena pela ordem natural dos valores (`<`). Vetores só de inteiros, só
/// de reais sem NaN ou só de textos não chamam código do programa e vão
/// pela ordenação do Rust, que dá o mesmo resultado que [`ordenar_por`];
/// o resto (objetos com `comparar`, misturas) vai por ela.
pub(crate) fn ordenar_natural(vm: &mut Vm, v: &mut Vec<Valor>) -> Resultado<()> {
    if v.iter().all(|x| matches!(x, Valor::Inteiro(_))) {
        v.sort_unstable_by_key(|x| match x {
            Valor::Inteiro(n) => *n,
            _ => 0,
        });
        return Ok(());
    }
    if v.iter().all(|x| matches!(x, Valor::Real(r) if !r.is_nan())) {
        v.sort_by(|a, b| a.comparar(b).unwrap_or(Ordering::Equal));
        return Ok(());
    }
    if v.iter().all(|x| matches!(x, Valor::Texto(_))) {
        v.sort_by(|a, b| a.comparar(b).unwrap_or(Ordering::Equal));
        return Ok(());
    }
    ordenar_por(v, &mut |a, b| modulos::comparar_vm(vm, a, b))
}

fn somar_valores(itens: &[Valor]) -> Resultado<Valor> {
    if let Some(r) = gandr_vm::exatos::somar(itens) {
        return r;
    }
    let mut int: i64 = 0;
    let mut r: f64 = 0.0;
    let mut eh_real = false;
    for x in itens {
        match x {
            Valor::Inteiro(n) if !eh_real => {
                int = int.checked_add(*n).ok_or_else(gandr_vm::estouro)?
            }
            Valor::Inteiro(n) => r += *n as f64,
            Valor::Real(x) => {
                if !eh_real {
                    eh_real = true;
                    r = int as f64;
                }
                r += x;
            }
            v => return Err(tipo_errado("somar precisa de números", v)),
        }
    }
    Ok(if eh_real {
        Valor::Real(r)
    } else {
        Valor::Inteiro(int)
    })
}

fn extremo(vm: &mut Vm, itens: &[Valor], maior: bool, nome: &str) -> Resultado<Valor> {
    let mut melhor = itens.first().ok_or_else(|| vazia(nome))?;
    for x in &itens[1..] {
        let o = modulos::comparar_vm(vm, x, melhor)?;
        if (maior && o == Ordering::Greater) || (!maior && o == Ordering::Less) {
            melhor = x;
        }
    }
    Ok(melhor.clone())
}

fn indice_fatia(n: usize, ini: i64, fim: Option<i64>) -> (usize, usize) {
    let lim = |x: i64| x.clamp(0, n as i64) as usize;
    let a = lim(ini);
    let b = fim.map(lim).unwrap_or(n);
    if a > b {
        (a, a)
    } else {
        (a, b)
    }
}

fn ler(vm: &mut Vm, mensagem: Option<&Valor>) -> Resultado<String> {
    if let Some(m) = mensagem {
        let t = vm.exibir_r(m)?;
        vm.escrever(&t);
    }
    vm.ambiente.ler_linha().ok_or_else(|| {
        ErroExec::novo("E3030", "a entrada acabou: o programa pediu um valor, mas não há mais nada para ler")
            .sugerindo("se estiver rodando com entrada de arquivo, confira se ele tem uma linha para cada leitura")
    })
}

fn chamar_bool(vm: &mut Vm, f: &Valor, x: &Valor) -> Resultado<bool> {
    let r = vm.chamar(f, std::slice::from_ref(x))?;
    logico(r)
}

fn eh_primo(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    if n < 4 {
        return true;
    }
    if n % 2 == 0 || n % 3 == 0 {
        return false;
    }
    let mut i: i64 = 5;
    while i.saturating_mul(i) <= n {
        if n % i == 0 || n % (i + 2) == 0 {
            return false;
        }
        i += 6;
    }
    true
}

fn arredondar_casas(x: f64, casas: Option<i64>) -> f64 {
    match casas {
        None | Some(0) => x.round(),
        Some(c) => {
            let f = 10f64.powi(c.clamp(-15, 15) as i32);
            (x * f).round() / f
        }
    }
}

fn formatar_valor(x: f64, casas: Option<i64>, largura: Option<i64>) -> String {
    let s = match casas {
        Some(c) => formatar_numero(x, c.clamp(0, 20) as usize),
        None => exibir_real(x).replace('.', ","),
    };
    match largura {
        Some(l) if (l as usize) > s.chars().count() => {
            format!("{}{s}", " ".repeat(l as usize - s.chars().count()))
        }
        _ => s,
    }
}

// ----- funções globais ----------------------------------------------------------------

fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "escreva" => |vm, args| {
            let n = args.len().saturating_sub(2);
            let sep = match arg(args, n) {
                Some(Valor::Texto(t)) => t.to_string(),
                _ => " ".into(),
            };
            let fim = match arg(args, n + 1) {
                Some(Valor::Texto(t)) => t.to_string(),
                _ => "\n".into(),
            };
            let mut s = String::new();
            for (i, v) in args[..n].iter().enumerate() {
                if i > 0 {
                    s.push_str(&sep);
                }
                s.push_str(&vm.exibir_r(v)?);
            }
            s.push_str(&fim);
            vm.escrever(&s);
            ok_vazio()
        },
        "leia" => |vm, args| Ok(v_texto(ler(vm, arg(args, 0))?)),
        "leia.inteiro" => |vm, args| loop {
            let l = ler(vm, arg(args, 0))?;
            match ler_texto_inteiro(&l) {
                Some(n) => return Ok(Valor::Inteiro(n)),
                None => vm.escrever(&format!(
                    "\"{}\" não é um número inteiro. Tente de novo.\n",
                    l.trim()
                )),
            }
        },
        "leia.real" => |vm, args| loop {
            let l = ler(vm, arg(args, 0))?;
            match ler_texto_real(&l) {
                Some(x) => return Ok(Valor::Real(x)),
                None => vm.escrever(&format!(
                    "\"{}\" não é um número. Tente de novo.\n",
                    l.trim()
                )),
            }
        },
        "leia.inteiros" => |vm, args| loop {
            let l = ler(vm, arg(args, 0))?;
            let partes: Option<Vec<Valor>> = l
                .split(|c: char| c.is_whitespace() || c == ',' || c == ';')
                .filter(|p| !p.is_empty())
                .map(|p| ler_texto_inteiro(p).map(Valor::Inteiro))
                .collect();
            match partes {
                Some(v) => return Ok(Valor::vetor(v)),
                None => {
                    vm.escrever("Digite números inteiros separados por espaço. Tente de novo.\n")
                }
            }
        },
        "leia.reais" => |vm, args| loop {
            let l = ler(vm, arg(args, 0))?;
            let partes: Option<Vec<Valor>> = l
                .split(|c: char| c.is_whitespace() || c == ';')
                .filter(|p| !p.is_empty())
                .map(|p| ler_texto_real(p).map(Valor::Real))
                .collect();
            match partes {
                Some(v) => return Ok(Valor::vetor(v)),
                None => vm.escrever("Digite números separados por espaço. Tente de novo.\n"),
            }
        },
        "tamanho" => |_, args| {
            Ok(Valor::Inteiro(match arg(args, 0) {
                Some(Valor::Texto(t)) => gandr_diagnosticos::grafemas::contar(t) as i64,
                Some(Valor::Vetor(v)) => v.borrow().len() as i64,
                Some(Valor::Dicionario(d)) | Some(Valor::Conjunto(d)) => d.borrow().len() as i64,
                Some(Valor::Tupla(t)) => t.len() as i64,
                Some(Valor::Intervalo(f)) => tamanho_intervalo(f.0, f.1, f.2),
                Some(Valor::Extra(e)) if passo_de(e).is_some() => passo_de(e).unwrap().tamanho(),
                Some(v) => return Err(tipo_errado("tamanho mede textos e coleções", v)),
                None => return Err(ErroExec::novo("E3010", "tamanho de um valor nulo")),
            }))
        },
        "texto" => |vm, args| Ok(v_texto(vm.exibir_r(args.first().unwrap_or(&Valor::Nulo))?)),
        "inteiro" => |_, args| match arg(args, 0) {
            Some(Valor::Inteiro(n)) => Ok(Valor::Inteiro(*n)),
            Some(Valor::Real(x)) => Ok(Valor::Inteiro(para_inteiro(x.trunc(), "inteiro()")?)),
            Some(Valor::Logico(b)) => Ok(Valor::Inteiro(*b as i64)),
            Some(Valor::Caractere(c)) => c
                .to_digit(10)
                .map(|d| Valor::Inteiro(d as i64))
                .ok_or_else(|| {
                    ErroExec::novo("E3003", format!("o caractere `{c}` não é um dígito"))
                        .sugerindo("para o código Unicode use c.codigo()")
                }),
            Some(Valor::Texto(t)) => ler_texto_inteiro(t).map(Valor::Inteiro).ok_or_else(|| {
                let mut e = ErroExec::novo(
                    "E3003",
                    format!("não dá para converter {:?} em inteiro", &**t),
                );
                e = if ler_texto_real(t).is_some() {
                    e.sugerindo("o texto tem parte fracionária; use inteiro(real(t))")
                } else {
                    e.sugerindo("use inteiro.de(t), que devolve nulo em vez de parar o programa")
                };
                e
            }),
            Some(v) if exatos::eh_exato(v) => exatos::inteiro_de(v),
            Some(v) => Err(tipo_errado(
                "inteiro() converte números, textos, caracteres e lógicos",
                v,
            )),
            None => Err(ErroExec::novo("E3010", "inteiro() de um valor nulo")),
        },
        "inteiro.de" => |_, args| {
            Ok(ler_texto_inteiro(&texto(args, 0)?)
                .map(Valor::Inteiro)
                .unwrap_or(Valor::Nulo))
        },
        "inteiro.maximo" => |_, _| Ok(Valor::Inteiro(i64::MAX)),
        "inteiro.minimo" => |_, _| Ok(Valor::Inteiro(i64::MIN)),
        "real" => |_, args| match arg(args, 0) {
            Some(Valor::Inteiro(n)) => Ok(Valor::Real(*n as f64)),
            Some(Valor::Real(x)) => Ok(Valor::Real(*x)),
            Some(Valor::Texto(t)) => ler_texto_real(t).map(Valor::Real).ok_or_else(|| {
                ErroExec::novo("E3003", format!("não dá para converter {:?} em real", &**t))
                    .sugerindo("use real.de(t), que devolve nulo em vez de parar o programa")
            }),
            Some(v) if exatos::eh_exato(v) => exatos::real_de(v),
            Some(v) => Err(tipo_errado("real() converte números e textos", v)),
            None => Err(ErroExec::novo("E3010", "real() de um valor nulo")),
        },
        "real.de" => |_, args| {
            Ok(ler_texto_real(&texto(args, 0)?)
                .map(Valor::Real)
                .unwrap_or(Valor::Nulo))
        },
        "caractere" => |_, args| {
            let n = int(args, 0)?;
            u32::try_from(n)
                .ok()
                .and_then(char::from_u32)
                .map(Valor::Caractere)
                .ok_or_else(|| {
                    ErroExec::novo("E3003", format!("{n} não é um código de caractere válido"))
                })
        },
        "formatar" => |_, args| {
            let x = real(args, 0)?;
            let casas = arg(args, 1).map(|_| int(args, 1)).transpose()?;
            let largura = arg(args, 2).map(|_| int(args, 2)).transpose()?;
            Ok(v_texto(formatar_valor(x, casas, largura)))
        },
        "maximo" | "minimo" => {
            if nome == "maximo" {
                |vm, args| extremos(vm, args, true)
            } else {
                |vm, args| extremos(vm, args, false)
            }
        }
        "somar" => |_, args| somar_valores(&vetor(args, 0)?.borrow()),
        "absoluto" => |_, args| match arg(args, 0) {
            Some(Valor::Inteiro(n)) => n
                .checked_abs()
                .map(Valor::Inteiro)
                .ok_or_else(gandr_vm::estouro),
            Some(Valor::Real(x)) => Ok(Valor::Real(x.abs())),
            Some(v) if exatos::eh_exato(v) => exatos::absoluto_de(v),
            Some(v) => Err(tipo_errado("absoluto precisa de número", v)),
            None => Err(ErroExec::novo("E3010", "absoluto de um valor nulo")),
        },
        "arredondar" => |_, args| {
            let casas = arg(args, 1).map(|_| int(args, 1)).transpose()?;
            Ok(Valor::Real(arredondar_casas(real(args, 0)?, casas)))
        },
        "raiz" => |_, args| {
            let x = real(args, 0)?;
            if x < 0.0 {
                return Err(invalida(format!("raiz de número negativo: {}", exibir_real(x)))
                    .explicando("entre os números reais, a raiz quadrada só existe para valores maiores ou iguais a zero")
                    .sugerindo("confira o sinal antes, ou use raiz(absoluto(x)) se for isso que você quer"));
            }
            Ok(Valor::Real(x.sqrt()))
        },
        "potencia" => |_, args| Ok(Valor::Real(real(args, 0)?.powf(real(args, 1)?))),
        "vetor" => |vm, args| {
            let n = int(args, 0)?;
            if n < 0 {
                return Err(invalida(format!("tamanho negativo para vetor: {n}")));
            }
            if n > 100_000_000 {
                return Err(invalida(format!("vetor grande demais: {n} elementos")));
            }
            vm.reservar(n as usize * std::mem::size_of::<Valor>())?;
            let v = args.get(1).cloned().unwrap_or(Valor::Nulo);
            Ok(Valor::vetor((0..n).map(|_| clonar_profundo(&v)).collect()))
        },
        "intervalo" => |_, args| Ok(Valor::intervalo(int(args, 0)?, int(args, 1)?, false)),
        "ordenado" => |vm, args| {
            let mut v = vetor(args, 0)?.borrow().to_vec();
            match arg(args, 1).cloned() {
                Some(chave) => colecoes::ordenar_com_chave(vm, &mut v, &chave)?,
                None => ordenar_natural(vm, &mut v)?,
            }
            Ok(Valor::vetor(v))
        },
        "mapear" => |vm, args| mapear(vm, &vetor(args, 0)?, args.get(1).unwrap_or(&Valor::Nulo)),
        "filtrar" => |vm, args| filtrar(vm, &vetor(args, 0)?, args.get(1).unwrap_or(&Valor::Nulo)),
        "reduzir" => |vm, args| {
            reduzir(
                vm,
                &vetor(args, 0)?,
                args.get(1).unwrap_or(&Valor::Nulo),
                args.get(2).cloned().unwrap_or(Valor::Nulo),
            )
        },
        "algum" => |vm, args| {
            let v = vetor(args, 0)?.borrow().clone();
            for x in &v {
                if chamar_bool(vm, &args[1], x)? {
                    return Ok(Valor::Logico(true));
                }
            }
            Ok(Valor::Logico(false))
        },
        "todos" => |vm, args| {
            let v = vetor(args, 0)?.borrow().clone();
            for x in &v {
                if !chamar_bool(vm, &args[1], x)? {
                    return Ok(Valor::Logico(false));
                }
            }
            Ok(Valor::Logico(true))
        },
        "enumerar" => |_, args| {
            let v = vetor(args, 0)?;
            let r = v
                .borrow()
                .iter()
                .enumerate()
                .map(|(i, x)| Valor::tupla(vec![Valor::Inteiro(i as i64), x.clone()]))
                .collect();
            Ok(Valor::vetor(r))
        },
        "zipar" => |_, args| {
            let a = vetor(args, 0)?;
            let b = vetor(args, 1)?;
            let r = a
                .borrow()
                .iter()
                .zip(b.borrow().iter())
                .map(|(x, y)| Valor::tupla(vec![x.clone(), y.clone()]))
                .collect();
            Ok(Valor::vetor(r))
        },
        "clonar" => |_, args| Ok(clonar_profundo(args.first().unwrap_or(&Valor::Nulo))),
        "mesmo" => |_, args| {
            let (a, b) = (
                args.first().unwrap_or(&Valor::Nulo),
                args.get(1).unwrap_or(&Valor::Nulo),
            );
            if let Some(r) = modulos::mesmo_objeto(a, b) {
                return Ok(Valor::Logico(r));
            }
            Ok(Valor::Logico(match (a, b) {
                (Valor::Vetor(x), Valor::Vetor(y)) => Rc::ptr_eq(x, y),
                (Valor::Dicionario(x), Valor::Dicionario(y)) => Rc::ptr_eq(x, y),
                (Valor::Tupla(x), Valor::Tupla(y)) => gandr_vm::Fina::ptr_eq(x, y),
                (Valor::Funcao(x), Valor::Funcao(y)) => Rc::ptr_eq(x, y),
                _ => a.igual(b),
            }))
        },
        "aleatorio.inteiro" => |vm, args| {
            let (a, b) = (int(args, 0)?, int(args, 1)?);
            if a > b {
                return Err(invalida(format!(
                    "sorteio entre {a} e {b}: o mínimo é maior que o máximo"
                )));
            }
            let faixa = (b as i128 - a as i128 + 1) as u128;
            let r = (vm.proximo_aleatorio() as u128 % faixa) as i128 + a as i128;
            Ok(Valor::Inteiro(r as i64))
        },
        "aleatorio.real" => |vm, _| {
            Ok(Valor::Real(
                (vm.proximo_aleatorio() >> 11) as f64 / (1u64 << 53) as f64,
            ))
        },
        "aleatorio.escolher" => |vm, args| {
            let v = vetor(args, 0)?;
            let n = v.borrow().len();
            if n == 0 {
                return Err(vazia("aleatorio.escolher"));
            }
            let i = (vm.proximo_aleatorio() % n as u64) as usize;
            let r = v.borrow()[i].clone();
            Ok(r)
        },
        "aleatorio.semente" => |vm, args| {
            let s = int(args, 0)? as u64;
            vm.aleatorio = s.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            ok_vazio()
        },
        _ => return modulos::nativa(nome).or_else(|| testador::nativa(nome)),
    })
}

/// O intervalo com passo guardado num `Valor::Extra`, se for um.
fn passo_de(e: &gandr_vm::extra::Extra) -> Option<gandr_vm::extra::Passo> {
    match e {
        gandr_vm::extra::Extra::Passo(p) => Some(*p),
        _ => None,
    }
}

fn tamanho_intervalo(a: i64, b: i64, inc: bool) -> i64 {
    let n = b as i128 - a as i128 + inc as i128;
    n.clamp(0, i64::MAX as i128) as i64
}

fn extremos(vm: &mut Vm, args: &[Valor], maior: bool) -> Resultado<Valor> {
    let nome = if maior { "maximo" } else { "minimo" };
    if let [Valor::Vetor(v), f @ (Valor::Funcao(_) | Valor::Nativa(_))] = args {
        let itens = v.borrow().clone();
        return colecoes::extremo_com_chave(vm, &itens, f, maior);
    }
    if let [Valor::Vetor(v)] = args {
        let itens = v.borrow().clone();
        return extremo(vm, &itens, maior, nome);
    }
    extremo(vm, args, maior, nome)
}

/// `mapear`, `filtrar` e `reduzir` sobre os itens de um vetor, com as
/// chamadas seguidas de [`Vm::chamar_seguidas`].
struct Percurso<'a> {
    itens: &'a [Valor],
    i: usize,
    modo: Modo,
    r: Vec<Valor>,
    acc: Option<Valor>,
    /// A função, os itens, o acumulado e os resultados que não são números:
    /// o monte pode coletar durante as chamadas.
    guarda: gandr_vm::monte::Segura,
}

/// Chamadas de funções do programa num laço de uma nativa com o monte livre
/// para coletar: a guarda segura as funções, os itens percorridos e tudo o
/// que as chamadas devolvem enquanto a nativa roda.
pub(crate) struct Laco {
    guarda: gandr_vm::monte::Segura,
}

impl Laco {
    pub(crate) fn novo(funcoes: &[&Valor], itens: &[Valor]) -> Laco {
        let mut vs = Vec::with_capacity(funcoes.len() + itens.len());
        vs.extend(funcoes.iter().map(|f| (*f).clone()));
        vs.extend(itens.iter().filter(|v| com_objetos(v)).cloned());
        Laco {
            guarda: gandr_vm::monte::Segura::novo(vs),
        }
    }

    pub(crate) fn chamar(&self, vm: &mut Vm, f: &Valor, args: &[Valor]) -> Resultado<Valor> {
        let v = vm.chamar_livre(f, args)?;
        if com_objetos(&v) {
            self.guarda.guardar(v.clone());
        }
        Ok(v)
    }
}

/// Lugar do acumulado na guarda do percurso.
const LUGAR_ACC: usize = 2;

/// Um valor que pode segurar objetos do monte.
fn com_objetos(v: &Valor) -> bool {
    !matches!(
        v,
        Valor::Nulo | Valor::Inteiro(_) | Valor::Real(_) | Valor::Logico(_) | Valor::Texto(_)
    )
}

#[derive(Clone, Copy)]
enum Modo {
    Mapear,
    Filtrar,
    Reduzir,
}

impl gandr_vm::acelerador::Seguidas for Percurso<'_> {
    fn proximos(&mut self, args: &mut Vec<Valor>) -> bool {
        let Some(x) = self.itens.get(self.i) else {
            return false;
        };
        self.i += 1;
        if let Modo::Reduzir = self.modo {
            args.push(self.acc.take().unwrap_or(Valor::Nulo));
        }
        args.push(match x {
            Valor::Inteiro(n) => Valor::Inteiro(*n),
            Valor::Real(n) => Valor::Real(*n),
            x => x.clone(),
        });
        true
    }

    fn receber(&mut self, v: Valor) -> Resultado<()> {
        match self.modo {
            Modo::Mapear => {
                if com_objetos(&v) {
                    self.guarda.guardar(v.clone());
                }
                self.r.push(v)
            }
            Modo::Filtrar => {
                if logico(v)? {
                    self.r.push(self.itens[self.i - 1].clone());
                }
            }
            Modo::Reduzir => {
                if com_objetos(&v) {
                    self.guarda.trocar(LUGAR_ACC, v.clone());
                }
                self.acc = Some(v)
            }
        }
        Ok(())
    }

    fn livre(&self) -> bool {
        true
    }

    fn lote(&mut self) -> Option<gandr_vm::acelerador::Lote<'_>> {
        use gandr_vm::acelerador::ModoLote;
        Some(gandr_vm::acelerador::Lote {
            itens: self.itens,
            i: &mut self.i,
            modo: match self.modo {
                Modo::Mapear => ModoLote::Mapear,
                Modo::Filtrar => ModoLote::Filtrar,
                Modo::Reduzir => ModoLote::Reduzir,
            },
            r: &mut self.r,
            acc: &mut self.acc,
        })
    }
}

fn percorrer(
    vm: &mut Vm,
    v: &Rc<RefCell<Lista>>,
    f: &Valor,
    modo: Modo,
    acc: Option<Valor>,
) -> Resultado<(Vec<Valor>, Option<Valor>)> {
    let copia = Valor::vetor(v.borrow().to_vec());
    let guarda = gandr_vm::monte::Segura::novo(vec![
        f.clone(),
        copia.clone(),
        acc.clone().unwrap_or(Valor::Nulo),
    ]);
    let Valor::Vetor(lista) = &copia else {
        unreachable!("Valor::vetor dá um vetor")
    };
    let itens = lista.borrow();
    let r = match modo {
        Modo::Mapear => Vec::with_capacity(itens.len()),
        _ => Vec::new(),
    };
    let mut p = Percurso {
        itens: &itens,
        i: 0,
        modo,
        r,
        acc,
        guarda,
    };
    vm.chamar_seguidas(f, &mut p)?;
    Ok((p.r, p.acc))
}

fn mapear(vm: &mut Vm, v: &Rc<RefCell<Lista>>, f: &Valor) -> Resultado<Valor> {
    Ok(Valor::vetor(percorrer(vm, v, f, Modo::Mapear, None)?.0))
}

fn filtrar(vm: &mut Vm, v: &Rc<RefCell<Lista>>, f: &Valor) -> Resultado<Valor> {
    Ok(Valor::vetor(percorrer(vm, v, f, Modo::Filtrar, None)?.0))
}

fn reduzir(vm: &mut Vm, v: &Rc<RefCell<Lista>>, f: &Valor, inicial: Valor) -> Resultado<Valor> {
    Ok(percorrer(vm, v, f, Modo::Reduzir, Some(inicial))?
        .1
        .unwrap_or(Valor::Nulo))
}

// ----- métodos ------------------------------------------------------------------------

fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    use Receptor::*;
    Some(match (rec, nome) {
        // texto
        (Texto, "tamanho") => |_, a| {
            Ok(Valor::Inteiro(
                gandr_diagnosticos::grafemas::contar(&texto(a, 0)?) as i64,
            ))
        },
        (Texto, "vazio") => |_, a| Ok(Valor::Logico(texto(a, 0)?.is_empty())),
        (Texto, "maiusculo") => |_, a| {
            let t = texto(a, 0)?;
            Ok(if t.is_ascii() {
                Valor::Texto(Txt::de_ascii(&t, |b| b.to_ascii_uppercase()))
            } else {
                v_texto(t.to_uppercase())
            })
        },
        (Texto, "minusculo") => |_, a| {
            let t = texto(a, 0)?;
            Ok(if t.is_ascii() {
                Valor::Texto(Txt::de_ascii(&t, |b| b.to_ascii_lowercase()))
            } else {
                v_texto(t.to_lowercase())
            })
        },
        (Texto, "aparar") => |_, a| Ok(v_texto(texto(a, 0)?.trim())),
        (Texto, "dividir") => |_, a| {
            let t = texto(a, 0)?;
            let partes: Vec<Valor> = match arg(a, 1) {
                None => t.split_whitespace().map(v_texto).collect(),
                Some(Valor::Texto(_)) => {
                    let sep = texto(a, 1)?;
                    if sep.is_empty() {
                        gandr_diagnosticos::grafemas::grafemas(&t)
                            .into_iter()
                            .map(v_texto)
                            .collect()
                    } else {
                        t.split(&*sep).map(v_texto).collect()
                    }
                }
                Some(_) => return texto::dividir_regex(&t, &texto::regex_de(a, 1)?),
            };
            Ok(Valor::vetor(partes))
        },
        (Texto, "inclui") | (Texto, "contem") => {
            |_, a| Ok(Valor::Logico(texto(a, 0)?.contains(&*texto(a, 1)?)))
        }
        (Texto, "comecaCom") => |_, a| Ok(Valor::Logico(texto(a, 0)?.starts_with(&*texto(a, 1)?))),
        (Texto, "terminaCom") => |_, a| Ok(Valor::Logico(texto(a, 0)?.ends_with(&*texto(a, 1)?))),
        (Texto, "substituir") => |_, a| {
            let antigo = texto(a, 1)?;
            if antigo.is_empty() {
                return Err(invalida("substituir: o texto a procurar está vazio"));
            }
            Ok(v_texto(texto(a, 0)?.replace(&*antigo, &texto(a, 2)?)))
        },
        (Texto, "fatiar") => |_, a| {
            let fim = arg(a, 2).map(|_| int(a, 2)).transpose()?;
            Ok(v_texto(texto::fatiar_texto(&texto(a, 0)?, int(a, 1)?, fim)))
        },
        (Texto, "caracteres") => |_, a| {
            Ok(Valor::vetor(
                gandr_diagnosticos::grafemas::grafemas(&texto(a, 0)?)
                    .into_iter()
                    .map(gandr_vm::valor_de_grafema)
                    .collect(),
            ))
        },
        (Texto, "repetir") => |_, a| {
            let n = int(a, 1)?;
            if n < 0 {
                return Err(invalida(format!(
                    "repetir um número negativo de vezes: {n}"
                )));
            }
            let t = texto(a, 0)?;
            if (t.len() as u128) * (n as u128) > 100_000_000 {
                return Err(invalida("o texto repetido ficaria grande demais"));
            }
            Ok(v_texto(t.repeat(n as usize)))
        },
        (Texto, "inverter") => |_, a| Ok(v_texto(texto::inverter_texto(&texto(a, 0)?))),
        (Texto, "encontrar") => |_, a| {
            let t = texto(a, 0)?;
            let p = texto(a, 1)?;
            Ok(match t.find(&*p) {
                Some(b) => Valor::Inteiro(texto::grafema_do_byte(&t, b)),
                None => Valor::Nulo,
            })
        },
        (Texto, "contar") => |_, a| {
            let p = texto(a, 1)?;
            if p.is_empty() {
                return Err(invalida("contar: o texto a procurar está vazio"));
            }
            Ok(Valor::Inteiro(texto(a, 0)?.matches(&*p).count() as i64))
        },
        (Texto, "linhas") => |_, a| Ok(Valor::vetor(texto(a, 0)?.lines().map(v_texto).collect())),
        (Texto, "eNumero") => |_, a| Ok(Valor::Logico(ler_texto_real(&texto(a, 0)?).is_some())),
        (Texto, "semAcentos") => |_, a| Ok(v_texto(texto::sem_acentos(&texto(a, 0)?))),
        // caractere
        (Caractere, "eLetra") => |_, a| Ok(Valor::Logico(caractere(a, 0)?.is_alphabetic())),
        (Caractere, "eDigito") => |_, a| Ok(Valor::Logico(caractere(a, 0)?.is_ascii_digit())),
        (Caractere, "eEspaco") => |_, a| Ok(Valor::Logico(caractere(a, 0)?.is_whitespace())),
        (Caractere, "maiusculo") => |_, a| {
            let c = caractere(a, 0)?;
            Ok(Valor::Caractere(c.to_uppercase().next().unwrap_or(c)))
        },
        (Caractere, "minusculo") => |_, a| {
            let c = caractere(a, 0)?;
            Ok(Valor::Caractere(c.to_lowercase().next().unwrap_or(c)))
        },
        (Caractere, "codigo") => |_, a| Ok(Valor::Inteiro(caractere(a, 0)? as i64)),
        // inteiro
        (Inteiro, "ePar") => |_, a| Ok(Valor::Logico(int(a, 0)? % 2 == 0)),
        (Inteiro, "eImpar") => |_, a| Ok(Valor::Logico(int(a, 0)? % 2 != 0)),
        (Inteiro, "ePrimo") => |_, a| Ok(Valor::Logico(eh_primo(int(a, 0)?))),
        (Inteiro, "absoluto") => |_, a| {
            int(a, 0)?
                .checked_abs()
                .map(Valor::Inteiro)
                .ok_or_else(gandr_vm::estouro)
        },
        (Inteiro, "paraBinario") => |_, a| {
            let n = int(a, 0)?;
            Ok(v_texto(if n < 0 {
                format!("-{:b}", n.unsigned_abs())
            } else {
                format!("{n:b}")
            }))
        },
        (Inteiro, "paraHexadecimal") => |_, a| {
            let n = int(a, 0)?;
            Ok(v_texto(if n < 0 {
                format!("-{:X}", n.unsigned_abs())
            } else {
                format!("{n:X}")
            }))
        },
        // real
        (Real, "arredondar") => |_, a| {
            let casas = arg(a, 1).map(|_| int(a, 1)).transpose()?;
            Ok(Valor::Real(arredondar_casas(real(a, 0)?, casas)))
        },
        (Real, "arredondarParaBaixo") => |_, a| {
            Ok(Valor::Inteiro(para_inteiro(
                real(a, 0)?.floor(),
                "arredondarParaBaixo",
            )?))
        },
        (Real, "arredondarParaCima") => |_, a| {
            Ok(Valor::Inteiro(para_inteiro(
                real(a, 0)?.ceil(),
                "arredondarParaCima",
            )?))
        },
        (Real, "truncar") => |_, a| {
            Ok(Valor::Inteiro(para_inteiro(
                real(a, 0)?.trunc(),
                "truncar",
            )?))
        },
        (Real, "absoluto") => |_, a| Ok(Valor::Real(real(a, 0)?.abs())),
        (Real, "formatar") => |_, a| {
            let casas = arg(a, 1).map(|_| int(a, 1)).transpose()?;
            Ok(v_texto(formatar_valor(real(a, 0)?, casas, None)))
        },
        // vetor
        (Vetor, "tamanho") => |_, a| Ok(Valor::Inteiro(vetor(a, 0)?.borrow().len() as i64)),
        (Vetor, "vazio") => |_, a| Ok(Valor::Logico(vetor(a, 0)?.borrow().is_empty())),
        (Vetor, "adicionar") => |vm, a| {
            // devolve o próprio vetor, para encadear: v.adicionar(1).adicionar(2)
            let v = vetor(a, 0)?;
            let coube = {
                let mut itens = v.borrow_mut();
                let coube = itens.abrir_espaco(a.len() - 1);
                if coube {
                    itens.extend(a[1..].iter().cloned());
                }
                coube
            };
            if !coube {
                return Err(vm.erro_sem_memoria());
            }
            Ok(Valor::Vetor(v))
        },
        (Vetor, "inserir") => |_, a| {
            let v = vetor(a, 0)?;
            let p = int(a, 1)?;
            let n = v.borrow().len();
            if p < 0 || p as usize > n {
                return Err(ErroExec::novo("E3007", format!("posição {p} inválida para inserir: o vetor tem {n} elementos (posições 0 a {n})")));
            }
            v.borrow_mut()
                .insert(p as usize, a.get(2).cloned().unwrap_or(Valor::Nulo));
            ok_vazio()
        },
        (Vetor, "remover") => |_, a| {
            let v = vetor(a, 0)?;
            let p = int(a, 1)?;
            let n = v.borrow().len();
            if p < 0 || p as usize >= n {
                return Err(ErroExec::novo(
                    "E3007",
                    format!("posição {p} fora dos limites: o vetor tem {n} elementos"),
                ));
            }
            let r = v.borrow_mut().remove(p as usize);
            Ok(r)
        },
        (Vetor, "removerUltimo") => |_, a| {
            vetor(a, 0)?
                .borrow_mut()
                .pop()
                .ok_or_else(|| vazia("removerUltimo"))
        },
        (Vetor, "removerPrimeiro") => |_, a| {
            let v = vetor(a, 0)?;
            if v.borrow().is_empty() {
                return Err(vazia("removerPrimeiro"));
            }
            let r = v.borrow_mut().remove(0);
            Ok(r)
        },
        (Vetor, "inclui") | (Vetor, "contem") => |vm, a| {
            let x = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let itens = vetor(a, 0)?.borrow().clone();
            for y in &itens {
                if vm.igual_valores(y, &x)? {
                    return Ok(Valor::Logico(true));
                }
            }
            Ok(Valor::Logico(false))
        },
        (Vetor, "indice") => |vm, a| {
            let x = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let itens = vetor(a, 0)?.borrow().clone();
            for (i, y) in itens.iter().enumerate() {
                if vm.igual_valores(y, &x)? {
                    return Ok(Valor::Inteiro(i as i64));
                }
            }
            Ok(Valor::Nulo)
        },
        (Vetor, "contar") => |vm, a| {
            let x = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let itens = vetor(a, 0)?.borrow().clone();
            let mut n = 0;
            for y in &itens {
                if vm.igual_valores(y, &x)? {
                    n += 1;
                }
            }
            Ok(Valor::Inteiro(n))
        },
        (Vetor, "inverter") => |_, a| {
            Ok(Valor::vetor(
                vetor(a, 0)?.borrow().iter().rev().cloned().collect(),
            ))
        },
        (Vetor, "ordenar") => |vm, a| {
            let v = vetor(a, 0)?;
            let mut itens = std::mem::take(&mut *v.borrow_mut());
            let r = match arg(a, 1).cloned() {
                None => ordenar_natural(vm, itens.como_vec()),
                Some(f) => ordenar_por(itens.como_vec(), &mut |x, y| match vm
                    .chamar(&f, &[x.clone(), y.clone()])?
                {
                    Valor::Inteiro(n) => Ok(n.cmp(&0)),
                    Valor::Real(r) => Ok(r.partial_cmp(&0.0).unwrap_or(Ordering::Equal)),
                    v => Err(tipo_errado(
                        "o comparador precisa devolver inteiro (negativo, zero ou positivo)",
                        &v,
                    )),
                }),
            };
            *v.borrow_mut() = itens;
            r.map(|_| Valor::Nulo)
        },
        (Vetor, "juntar") => |vm, a| {
            let sep = match arg(a, 1) {
                Some(_) => texto(a, 1)?.to_string(),
                None => ", ".into(),
            };
            let v = vetor(a, 0)?;
            // só números, textos e afins: direto do vetor, sem copiá-lo
            {
                let itens = v.borrow();
                let mut s = String::with_capacity(itens.len() * (sep.len() + 8));
                let simples = itens.iter().enumerate().all(|(i, x)| {
                    if i > 0 {
                        s.push_str(&sep);
                    }
                    gandr_vm::valor::exibir_simples_em(&mut s, x)
                });
                if simples {
                    return Ok(v_texto(s));
                }
            }
            let itens = v.borrow().clone();
            let mut s = String::new();
            for (i, x) in itens.iter().enumerate() {
                if i > 0 {
                    s.push_str(&sep);
                }
                if !gandr_vm::valor::exibir_simples_em(&mut s, x) {
                    s.push_str(&vm.exibir_r(x)?);
                }
            }
            Ok(v_texto(s))
        },
        (Vetor, "primeiro") => |_, a| {
            vetor(a, 0)?
                .borrow()
                .first()
                .cloned()
                .ok_or_else(|| vazia("primeiro"))
        },
        (Vetor, "ultimo") => |_, a| {
            vetor(a, 0)?
                .borrow()
                .last()
                .cloned()
                .ok_or_else(|| vazia("ultimo"))
        },
        (Vetor, "copiar") => |_, a| Ok(Valor::vetor(vetor(a, 0)?.borrow().to_vec())),
        (Vetor, "limpar") => |_, a| {
            vetor(a, 0)?.borrow_mut().clear();
            ok_vazio()
        },
        (Vetor, "fatiar") => |_, a| {
            let v = vetor(a, 0)?;
            let fim = arg(a, 2).map(|_| int(a, 2)).transpose()?;
            let n = v.borrow().len();
            let (i, j) = indice_fatia(n, int(a, 1)?, fim);
            let r = v.borrow()[i..j].to_vec();
            Ok(Valor::vetor(r))
        },
        (Vetor, "mapear") => |vm, a| mapear(vm, &vetor(a, 0)?, a.get(1).unwrap_or(&Valor::Nulo)),
        (Vetor, "filtrar") => |vm, a| filtrar(vm, &vetor(a, 0)?, a.get(1).unwrap_or(&Valor::Nulo)),
        (Vetor, "reduzir") => |vm, a| {
            reduzir(
                vm,
                &vetor(a, 0)?,
                a.get(1).unwrap_or(&Valor::Nulo),
                a.get(2).cloned().unwrap_or(Valor::Nulo),
            )
        },
        (Vetor, "somar") => |_, a| somar_valores(&vetor(a, 0)?.borrow()),
        (Vetor, "maximo") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().clone();
            extremo(vm, &itens, true, "maximo")
        },
        (Vetor, "minimo") => |vm, a| {
            let itens = vetor(a, 0)?.borrow().clone();
            extremo(vm, &itens, false, "minimo")
        },
        (Vetor, "media") => |_, a| {
            let v = vetor(a, 0)?;
            let v = v.borrow();
            if v.is_empty() {
                return Err(vazia("media"));
            }
            let s = somar_valores(&v)?.como_real().unwrap_or(0.0);
            Ok(Valor::Real(s / v.len() as f64))
        },
        (Vetor, "enumerar") => |_, a| {
            let v = vetor(a, 0)?;
            let r = v
                .borrow()
                .iter()
                .enumerate()
                .map(|(i, x)| Valor::tupla(vec![Valor::Inteiro(i as i64), x.clone()]))
                .collect();
            Ok(Valor::vetor(r))
        },
        (Vetor, "algum") => |vm, a| {
            let v = vetor(a, 0)?.borrow().clone();
            for x in &v {
                if chamar_bool(vm, &a[1], x)? {
                    return Ok(Valor::Logico(true));
                }
            }
            Ok(Valor::Logico(false))
        },
        (Vetor, "todos") => |vm, a| {
            let v = vetor(a, 0)?.borrow().clone();
            for x in &v {
                if !chamar_bool(vm, &a[1], x)? {
                    return Ok(Valor::Logico(false));
                }
            }
            Ok(Valor::Logico(true))
        },
        // dicionário
        (Dicionario, "tamanho") => |_, a| Ok(Valor::Inteiro(dic(a, 0)?.borrow().len() as i64)),
        (Dicionario, "vazio") => |_, a| Ok(Valor::Logico(dic(a, 0)?.borrow().is_empty())),
        (Dicionario, "chaves") => |_, a| {
            Ok(Valor::vetor(
                dic(a, 0)?
                    .borrow()
                    .entradas
                    .iter()
                    .map(|e| e.0.clone())
                    .collect(),
            ))
        },
        (Dicionario, "valores") => |_, a| {
            Ok(Valor::vetor(
                dic(a, 0)?
                    .borrow()
                    .entradas
                    .iter()
                    .map(|e| e.1.clone())
                    .collect(),
            ))
        },
        (Dicionario, "itens") => |_, a| {
            Ok(Valor::vetor(
                dic(a, 0)?
                    .borrow()
                    .entradas
                    .iter()
                    .map(|(k, v)| Valor::tupla(vec![k.clone(), v.clone()]))
                    .collect(),
            ))
        },
        (Dicionario, "contem") => |vm, a| {
            let k = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let d = dic(a, 0)?;
            Ok(Valor::Logico(vm.dic_contem(&d, &k)?))
        },
        (Dicionario, "obter") => |vm, a| {
            let k = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let d = dic(a, 0)?;
            let r = if gandr_vm::dispersao::usa_dispersao(&k) {
                vm.dic_obter(&d, &k)?
            } else {
                Chave::de(&k).and_then(|c| d.borrow().obter(&c).cloned())
            };
            Ok(r.unwrap_or_else(|| a.get(2).cloned().unwrap_or(Valor::Nulo)))
        },
        (Dicionario, "remover") => |vm, a| {
            let k = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let d = dic(a, 0)?;
            let r = if gandr_vm::dispersao::usa_dispersao(&k) {
                vm.dic_remover(&d, &k)?
            } else {
                Chave::de(&k).and_then(|c| d.borrow_mut().remover(&c))
            };
            Ok(Valor::Logico(r.is_some()))
        },
        (Dicionario, "limpar") => |_, a| {
            dic(a, 0)?.borrow_mut().limpar();
            ok_vazio()
        },
        // tupla e intervalo
        (Tupla, "tamanho") => |_, a| match a.first() {
            Some(Valor::Tupla(t)) => Ok(Valor::Inteiro(t.len() as i64)),
            _ => Err(ErroExec::new_tipo("esperava tupla")),
        },
        (Intervalo, "paraVetor") => |_, a| match a.first() {
            Some(Valor::Intervalo(f)) => {
                let (x, y, inc) = **f;
                let n = tamanho_intervalo(x, y, inc);
                if n > 100_000_000 {
                    return Err(invalida("intervalo grande demais para virar vetor"));
                }
                Ok(Valor::vetor(
                    (0..n).map(|i| Valor::Inteiro(x + i)).collect(),
                ))
            }
            Some(Valor::Extra(e)) if passo_de(e).is_some() => {
                let p = passo_de(e).unwrap();
                let n = p.tamanho();
                if n > 100_000_000 {
                    return Err(invalida("intervalo grande demais para virar vetor"));
                }
                Ok(Valor::vetor(
                    (0..n).map(|i| Valor::Inteiro(p.n_esimo(i))).collect(),
                ))
            }
            _ => Err(ErroExec::new_tipo("esperava intervalo")),
        },
        (Intervalo, "tamanho") => |_, a| match a.first() {
            Some(Valor::Intervalo(f)) => Ok(Valor::Inteiro(tamanho_intervalo(f.0, f.1, f.2))),
            Some(Valor::Extra(e)) if passo_de(e).is_some() => {
                Ok(Valor::Inteiro(passo_de(e).unwrap().tamanho()))
            }
            _ => Err(ErroExec::new_tipo("esperava intervalo")),
        },
        _ => return modulos::metodo(rec, nome),
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    /// A intercalação antiga, que movia os valores: a nova tem de fazer as
    /// mesmas comparações, na mesma ordem, e chegar ao mesmo vetor.
    fn ordenar_antigo(
        v: &mut Vec<Valor>,
        cmp: &mut dyn FnMut(&Valor, &Valor) -> Resultado<Ordering>,
    ) -> Resultado<()> {
        if v.len() < 2 {
            return Ok(());
        }
        let mut dir = v.split_off(v.len() / 2);
        ordenar_antigo(v, cmp)?;
        ordenar_antigo(&mut dir, cmp)?;
        let esq = std::mem::take(v);
        let mut i = esq.into_iter().peekable();
        let mut j = dir.into_iter().peekable();
        loop {
            match (i.peek(), j.peek()) {
                (Some(a), Some(b)) => {
                    if cmp(b, a)? == Ordering::Less {
                        v.push(j.next().unwrap());
                    } else {
                        v.push(i.next().unwrap());
                    }
                }
                (Some(_), None) => v.push(i.next().unwrap()),
                (None, Some(_)) => v.push(j.next().unwrap()),
                (None, None) => break,
            }
        }
        Ok(())
    }

    fn par(chave: i64, ordem: i64) -> Valor {
        Valor::Tupla(vec![Valor::Inteiro(chave), Valor::Inteiro(ordem)].into())
    }

    fn chave(v: &Valor) -> i64 {
        match v {
            Valor::Tupla(t) => match t[0] {
                Valor::Inteiro(n) => n,
                _ => 0,
            },
            _ => 0,
        }
    }

    #[test]
    fn ordenar_por_compara_na_mesma_ordem_que_antes() {
        let mut semente: u64 = 7;
        for n in [0usize, 1, 2, 3, 5, 8, 13, 64, 100, 257] {
            let mut v = Vec::new();
            for k in 0..n {
                semente = semente
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                v.push(par((semente >> 33) as i64 % 10, k as i64));
            }
            let mut a = v.clone();
            let mut b = v;
            let mut vistos_a = Vec::new();
            let mut vistos_b = Vec::new();
            ordenar_por(&mut a, &mut |x, y| {
                vistos_a.push((x.exibir(&[]), y.exibir(&[])));
                Ok(chave(x).cmp(&chave(y)))
            })
            .unwrap();
            ordenar_antigo(&mut b, &mut |x, y| {
                vistos_b.push((x.exibir(&[]), y.exibir(&[])));
                Ok(chave(x).cmp(&chave(y)))
            })
            .unwrap();
            assert_eq!(vistos_a, vistos_b, "n = {n}");
            let ea: Vec<_> = a.iter().map(|x| x.exibir(&[])).collect();
            let eb: Vec<_> = b.iter().map(|x| x.exibir(&[])).collect();
            assert_eq!(ea, eb, "n = {n}");
        }
    }

    #[test]
    fn ordenar_por_com_erro_deixa_o_vetor_como_estava() {
        let v: Vec<Valor> = (0..20).map(|k| par((k * 7) % 5, k)).collect();
        let antes: Vec<_> = v.iter().map(|x| x.exibir(&[])).collect();
        let mut w = v.clone();
        let mut vezes = 0;
        let r = ordenar_por(&mut w, &mut |x, y| {
            vezes += 1;
            if vezes == 15 {
                return Err(ErroExec::new_tipo("falhou"));
            }
            Ok(chave(x).cmp(&chave(y)))
        });
        assert!(r.is_err());
        let depois: Vec<_> = w.iter().map(|x| x.exibir(&[])).collect();
        assert_eq!(depois, antes);
    }

    #[test]
    fn toda_assinatura_tem_implementacao() {
        assert_eq!(
            nativas().len(),
            NATIVAS.len() + gandr_semantica::externo::NATIVAS_OCULTAS.len()
        );
        assert_eq!(metodos().len(), METODOS.len());
    }

    #[test]
    fn leitura_aceita_virgula() {
        assert_eq!(ler_texto_real("3,5"), Some(3.5));
        assert_eq!(ler_texto_real(" 2.25 "), Some(2.25));
        assert_eq!(ler_texto_real("abc"), None);
        assert_eq!(ler_texto_inteiro("+42"), Some(42));
        assert_eq!(ler_texto_inteiro("1_000"), Some(1000));
    }

    #[test]
    fn formatacao_brasileira() {
        assert_eq!(formatar_valor(1.23456, Some(2), None), "1,23");
        assert_eq!(formatar_valor(2.5, None, None), "2,5");
        assert_eq!(formatar_valor(7.0, Some(1), Some(6)), "   7,0");
    }

    #[test]
    fn primos() {
        let p: Vec<i64> = (0..30).filter(|n| eh_primo(*n)).collect();
        assert_eq!(p, vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }
}
