//! Recursos de ensino: `medir { }`, `contar operações`, `complexidade`,
//! `memória()`, `pausar()`, `ajuda()` e o método `trocar` de vetor.

use gandr_semantica::ajuda;
use gandr_semantica::Receptor;
use gandr_vm::relogio::Instante as Instant;
use gandr_vm::{
    indice_fora, Contadores, Controle, ErroExec, FnNativa, Numeracao, Resultado, Valor, Vm,
};

/// Passos que a própria função anônima de `medir { }` gasta além do bloco
/// (o retorno implícito no fim).
const SOBRA_PASSOS: u64 = 2;

pub(crate) fn nativa(nome: &str) -> Option<FnNativa> {
    Some(match nome {
        "medir" => |vm, a| {
            let f = a.first().cloned().unwrap_or(Valor::Nulo);
            let (d, ms) = medir(vm, &f, &[])?;
            Ok(vm.nova_medicao(&d, ms))
        },
        "complexidade" => |vm, a| {
            let f = a.first().cloned().unwrap_or(Valor::Nulo);
            let tamanhos = match a.get(1) {
                Some(Valor::Vetor(v)) => inteiros(&v.borrow())?,
                _ => vec![10, 100, 1000],
            };
            let mut pontos = Vec::new();
            for n in tamanhos {
                let (d, _) = medir(vm, &f, &[Valor::Inteiro(n)])?;
                pontos.push((n, operacoes(&d).0));
            }
            match estimar(&pontos) {
                Some(o) => Ok(Valor::texto(o.notacao)),
                None => Err(ErroExec::novo(
                    "E3012",
                    "complexidade: são precisos pelo menos dois tamanhos diferentes",
                )
                .sugerindo("use, por exemplo, complexidade(f, [100, 1000, 10000])")),
            }
        },
        "contarOperações" => |vm, a| {
            let valores = match a.first() {
                Some(Valor::Vetor(v)) => v.borrow().clone(),
                Some(v) => {
                    return Err(ErroExec::new_tipo(format!(
                        "contar operações: esperava um vetor de tamanhos, mas recebeu {}",
                        v.nome_tipo()
                    )))
                }
                None => Vec::new(),
            };
            let bloco = a.get(1).cloned().unwrap_or(Valor::Nulo);
            let tamanho = match a.get(2) {
                None | Some(Valor::Ausente) | Some(Valor::Nulo) => None,
                Some(f) => Some(f.clone()),
            };
            let mut linhas = Vec::new();
            for v in valores {
                let n = match &tamanho {
                    Some(f) => vm.chamar(f, std::slice::from_ref(&v))?,
                    None => v.clone(),
                };
                let n = match n {
                    Valor::Inteiro(n) => n,
                    outro => {
                        return Err(ErroExec::new_tipo(format!(
                            "contar operações: o tamanho precisa ser inteiro, mas é {}",
                            outro.nome_tipo()
                        )))
                    }
                };
                let (d, _) = medir(vm, &bloco, &[v])?;
                linhas.push((n, d));
            }
            let texto = tabela(&linhas);
            vm.escrever(&texto);
            Ok(Valor::Nulo)
        },
        "memória" => |vm, _| {
            let t = vm
                .retrato_com_destaques(&mut Numeracao::default())?
                .em_texto();
            vm.escrever(&t);
            Ok(Valor::Nulo)
        },
        "coletarCiclos" => |vm, _| {
            let c = vm.coletar_ciclos();
            Ok(Valor::Inteiro(c.liberados as i64))
        },
        "pausar" => |vm, _| {
            if let Some(mut obs) = vm.observador.take() {
                let trecho = vm.trecho_atual();
                let c = obs.pausa(vm, trecho);
                vm.observador = Some(obs);
                if c == Controle::Parar {
                    return Err(ErroExec::novo("E3022", "a execução foi interrompida"));
                }
            } else if vm.ambiente.interativo() {
                let t = vm.retrato(&mut Numeracao::default()).em_texto();
                vm.escrever(&t);
                vm.escrever("(pausado: tecle Enter para continuar)\n");
                let _ = vm.ambiente.ler_linha();
            }
            Ok(Valor::Nulo)
        },
        "ajuda" => |vm, a| {
            let t = texto_ajuda(vm, a.first());
            vm.escrever(&t);
            vm.escrever("\n");
            Ok(Valor::Nulo)
        },
        _ => return None,
    })
}

pub(crate) fn metodo(rec: Receptor, nome: &str) -> Option<FnNativa> {
    Some(match (rec, nome) {
        (Receptor::Vetor, "trocar") => |vm, a| {
            let v = match a.first() {
                Some(Valor::Vetor(v)) => v.clone(),
                _ => return Err(ErroExec::new_tipo("trocar: esperava um vetor")),
            };
            let pos = |k: usize| match a.get(k) {
                Some(Valor::Inteiro(n)) => Ok(*n),
                _ => Err(ErroExec::new_tipo(
                    "trocar: as posições precisam ser inteiras",
                )),
            };
            let (i, j) = (pos(1)?, pos(2)?);
            let mut itens = v.borrow_mut();
            let n = itens.len();
            for p in [i, j] {
                if p < 0 || p as usize >= n {
                    return Err(indice_fora(p, n, "vetor"));
                }
            }
            itens.swap(i as usize, j as usize);
            vm.contadores.trocas += 1;
            vm.contadores.acessos += 4;
            vm.contadores.atribuicoes += 2;
            Ok(Valor::Nulo)
        },
        _ => return None,
    })
}

// ----- medição -----------------------------------------------------------------------

fn diferenca(depois: Contadores, antes: Contadores) -> Contadores {
    Contadores {
        passos: depois.passos.saturating_sub(antes.passos),
        comparacoes: depois.comparacoes.saturating_sub(antes.comparacoes),
        atribuicoes: depois.atribuicoes.saturating_sub(antes.atribuicoes),
        acessos: depois.acessos.saturating_sub(antes.acessos),
        chamadas: depois.chamadas.saturating_sub(antes.chamadas),
        alocacoes: depois.alocacoes.saturating_sub(antes.alocacoes),
        trocas: depois.trocas.saturating_sub(antes.trocas),
    }
}

/// Chama `f` e devolve o que ela fez, sem contar a chamada da própria `f`.
fn medir(vm: &mut Vm, f: &Valor, args: &[Valor]) -> Resultado<(Contadores, f64)> {
    let antes = vm.contadores;
    let t0 = Instant::now();
    vm.chamar(f, args)?;
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let mut d = diferenca(vm.contadores, antes);
    if matches!(f, Valor::Funcao(_)) {
        d.chamadas = d.chamadas.saturating_sub(1);
        d.passos = d.passos.saturating_sub(SOBRA_PASSOS);
    }
    Ok((d, ms))
}

/// Operações contadas por `contar operações` e `complexidade`:
/// comparações + atribuições + acessos; se as três forem zero, os passos.
fn operacoes(c: &Contadores) -> (u64, bool) {
    let s = c.comparacoes + c.atribuicoes + c.acessos;
    if s == 0 {
        (c.passos, false)
    } else {
        (s, true)
    }
}

fn inteiros(v: &[Valor]) -> Resultado<Vec<i64>> {
    v.iter()
        .map(|x| match x {
            Valor::Inteiro(n) => Ok(*n),
            outro => Err(ErroExec::new_tipo(format!(
                "os tamanhos precisam ser inteiros, mas um deles é {}",
                outro.nome_tipo()
            ))),
        })
        .collect()
}

// ----- estimativa da ordem de crescimento --------------------------------------------

pub struct Ordem {
    pub notacao: &'static str,
    pub nome: &'static str,
}

const ORDENS: [Ordem; 7] = [
    Ordem {
        notacao: "O(1)",
        nome: "constante",
    },
    Ordem {
        notacao: "O(log n)",
        nome: "logarítmica",
    },
    Ordem {
        notacao: "O(n)",
        nome: "linear",
    },
    Ordem {
        notacao: "O(n log n)",
        nome: "linearítmica",
    },
    Ordem {
        notacao: "O(n²)",
        nome: "quadrática",
    },
    Ordem {
        notacao: "O(n³)",
        nome: "cúbica",
    },
    Ordem {
        notacao: "O(2ⁿ)",
        nome: "exponencial",
    },
];

/// ln f(n) de cada candidata.
fn log_candidata(k: usize, n: f64) -> f64 {
    let ln = n.ln();
    match k {
        0 => 0.0,
        1 => ln.ln().max(0.0),
        2 => ln,
        3 => ln + ln.ln().max(0.0),
        4 => 2.0 * ln,
        5 => 3.0 * ln,
        _ => n * std::f64::consts::LN_2,
    }
}

/// Escolhe a ordem f(n) para a qual operações / f(n) varia menos (em escala
/// logarítmica): se operações ≈ c · f(n), a razão fica quase constante.
/// Precisa de pelo menos dois tamanhos diferentes.
pub fn estimar(pontos: &[(i64, u64)]) -> Option<&'static Ordem> {
    let mut distintos: Vec<i64> = pontos.iter().map(|p| p.0).collect();
    distintos.sort_unstable();
    distintos.dedup();
    if distintos.len() < 2 {
        return None;
    }
    let mut melhor = (f64::INFINITY, 0);
    for k in 0..ORDENS.len() {
        let r: Vec<f64> = pontos
            .iter()
            .map(|&(n, ops)| {
                let n = (n.max(2)) as f64;
                (ops.max(1) as f64).ln() - log_candidata(k, n)
            })
            .collect();
        let media = r.iter().sum::<f64>() / r.len() as f64;
        let var = r.iter().map(|x| (x - media).powi(2)).sum::<f64>() / r.len() as f64;
        // Uma folga pequena favorece a ordem mais simples em caso de empate.
        if var + 1e-9 < melhor.0 {
            melhor = (var, k);
        }
    }
    Some(&ORDENS[melhor.1])
}

fn tabela(linhas: &[(i64, Contadores)]) -> String {
    let soma = linhas.iter().any(|(_, c)| operacoes(c).1);
    let ops: Vec<u64> = linhas
        .iter()
        .map(|(_, c)| {
            if soma {
                c.comparacoes + c.atribuicoes + c.acessos
            } else {
                c.passos
            }
        })
        .collect();
    let mut s = format!(
        "contar operações ({})\n",
        if soma {
            "comparações + atribuições + acessos"
        } else {
            "passos"
        }
    );
    let largura_n = linhas
        .iter()
        .map(|(n, _)| n.to_string().len())
        .max()
        .unwrap_or(1)
        .max(1);
    let largura_o = ops
        .iter()
        .map(|o| o.to_string().len())
        .max()
        .unwrap_or(1)
        .max("operações".chars().count());
    s.push_str(&format!(
        "  {:>largura_n$}  {:>largura_o$}\n",
        "n", "operações"
    ));
    let maior = ops.iter().copied().max().unwrap_or(0);
    for ((n, _), o) in linhas.iter().zip(&ops) {
        let barra = if maior == 0 {
            0
        } else {
            let b = ((*o as f64 / maior as f64) * 40.0).round() as usize;
            if *o > 0 {
                b.max(1)
            } else {
                0
            }
        };
        let linha = format!("  {n:>largura_n$}  {o:>largura_o$}  {}", "█".repeat(barra));
        s.push_str(linha.trim_end());
        s.push('\n');
    }
    let pontos: Vec<(i64, u64)> = linhas.iter().map(|(n, _)| *n).zip(ops).collect();
    match estimar(&pontos) {
        Some(o) => s.push_str(&format!(
            "ordem de crescimento estimada: {}, {}\n",
            o.notacao, o.nome
        )),
        None => {
            s.push_str("ordem de crescimento: são precisos pelo menos dois tamanhos diferentes\n")
        }
    }
    s
}

// ----- ajuda -------------------------------------------------------------------------

fn texto_ajuda(vm: &Vm, assunto: Option<&Valor>) -> String {
    match assunto {
        None | Some(Valor::Ausente) | Some(Valor::Nulo) => ajuda::geral(),
        Some(Valor::Texto(t)) => match t.strip_prefix(ajuda::MARCA) {
            Some(pronto) => pronto.to_string(),
            None => ajuda::explicar_ou_sugerir(t),
        },
        Some(Valor::Nativa(i)) => match vm.nomes_nativas.get(*i as usize) {
            Some(n) => ajuda::explicar_ou_sugerir(n),
            None => ajuda::geral(),
        },
        Some(Valor::Classe(c)) => classe(c),
        Some(Valor::Objeto(o)) if o.classe.eh_erro => ajuda_do_erro(vm, o),
        Some(Valor::Objeto(o)) => classe(&o.classe),
        Some(Valor::Funcao(f)) => {
            let p = &f.proto;
            format!(
                "{} (função do programa, {} parâmetro{})",
                p.nome,
                p.aridade,
                if p.aridade == 1 { "" } else { "s" }
            )
        }
        Some(v) => ajuda::explicar_ou_sugerir(v.nome_tipo()),
    }
}

/// `ajuda(erro)` dentro de um `pegue`: a mensagem do erro e a explicação
/// do código dele; um erro criado pelo programa mostra a mensagem e a classe.
fn ajuda_do_erro(vm: &Vm, o: &std::rc::Rc<gandr_vm::valor::Objeto>) -> String {
    let mensagem = o
        .classe
        .campos
        .iter()
        .position(|c| &**c == "mensagem")
        .and_then(|i| o.campos.borrow().get(i).cloned())
        .map(|v| match v {
            Valor::Texto(t) => t.to_string(),
            outro => vm.exibir(&outro),
        })
        .unwrap_or_default();
    let mut s = format!("{}: {mensagem}", o.classe.nome);
    match vm
        .erro_original(o)
        .and_then(|e| ajuda::explicar_codigo(e.codigo))
    {
        Some(explicacao) => {
            s.push_str("\n\n");
            s.push_str(&explicacao);
        }
        None => {
            if let Ok(t) = ajuda::explicar(&o.classe.nome) {
                s.push_str("\n\n");
                s.push_str(&t);
            }
        }
    }
    s
}

fn classe(c: &gandr_vm::ClasseRt) -> String {
    if let Ok(t) = ajuda::explicar(&c.nome) {
        return t;
    }
    let tipo = match c.tipo {
        1 => "interface",
        2 => "registro",
        3 => "enumeração",
        4 => "mescla",
        _ => "classe",
    };
    let mut s = format!("{} ({tipo} do programa)", c.nome);
    if let Some(p) = &c.pai {
        s.push_str(&format!("\n  Herda de {}.", p.nome));
    }
    if !c.campos.is_empty() {
        let cs: Vec<&str> = c.campos.iter().map(|x| &**x).collect();
        s.push_str(&format!("\n  Campos: {}", cs.join(", ")));
    }
    let mut ms: Vec<&str> = c
        .metodos
        .keys()
        .map(|x| &**x)
        .filter(|m| *m != "construtor")
        .collect();
    ms.sort_unstable();
    if !ms.is_empty() {
        s.push_str(&format!("\n  Métodos: {}", ms.join(", ")));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ordem(f: impl Fn(f64) -> f64, ns: &[i64]) -> &'static str {
        let p: Vec<(i64, u64)> = ns.iter().map(|&n| (n, f(n as f64) as u64)).collect();
        estimar(&p).unwrap().notacao
    }

    #[test]
    fn estima_as_ordens_comuns() {
        let ns = [100, 1000, 10000];
        assert_eq!(ordem(|_| 7.0, &ns), "O(1)");
        assert_eq!(ordem(|n| 3.0 * n.log2() + 2.0, &ns), "O(log n)");
        assert_eq!(ordem(|n| 3.0 * n + 5.0, &ns), "O(n)");
        assert_eq!(ordem(|n| 2.0 * n * n.log2(), &ns), "O(n log n)");
        assert_eq!(ordem(|n| n * n / 2.0 + n, &ns), "O(n²)");
        assert_eq!(ordem(|n| n * n * n, &[10, 50, 100]), "O(n³)");
        assert_eq!(ordem(|n| 2f64.powf(n), &[5, 10, 15, 20]), "O(2ⁿ)");
        assert!(estimar(&[(5, 10), (5, 12)]).is_none());
    }
}
