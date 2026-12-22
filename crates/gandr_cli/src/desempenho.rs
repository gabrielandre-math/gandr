//! `gandr medir-desempenho`: mede o tempo da máquina virtual em programas
//! típicos (os arquivos `.gandr` da pasta `benchmarks/`).
//!
//! Cada programa é compilado uma vez e executado várias rodadas, cada uma
//! numa máquina nova, com a saída capturada em memória. O tempo que vale é o
//! mínimo das rodadas (o menos afetado por outros processos da máquina); a
//! mediana aparece ao lado. A saída de cada rodada é comparada com o arquivo
//! `.saida` do programa, quando ele existe, e a contagem de passos da máquina
//! (a mesma de `--medir` e `contar operações`) aparece na tabela: uma
//! otimização não pode mudar nenhuma das duas.

use crate::{compilar_projeto, executar_projeto, ler_do_disco, nova_vm};
use gandr_vm::Captura;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// Resultado de um programa.
#[derive(Debug, Clone)]
pub struct Medida {
    pub nome: String,
    /// Tempo de cada rodada, em milissegundos.
    pub tempos: Vec<f64>,
    /// Instruções executadas pela máquina numa rodada.
    pub passos: u64,
    /// A saída bateu com o `.saida` (None: não há `.saida`).
    pub saida_confere: Option<bool>,
    /// Erro de compilação ou de execução, se houve.
    pub erro: Option<String>,
}

impl Medida {
    pub fn minimo(&self) -> f64 {
        self.tempos.iter().copied().fold(f64::INFINITY, f64::min)
    }

    pub fn mediana(&self) -> f64 {
        let mut t = self.tempos.clone();
        t.sort_by(|a, b| a.total_cmp(b));
        match t.len() {
            0 => f64::NAN,
            n if n % 2 == 1 => t[n / 2],
            n => (t[n / 2 - 1] + t[n / 2]) / 2.0,
        }
    }
}

/// Os programas da pasta, em ordem de nome (só os que contêm `filtro`).
pub fn programas(pasta: &Path, filtro: Option<&str>) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(pasta)
        .map(|it| {
            it.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "gandr"))
                .filter(|p| {
                    filtro.is_none_or(|f| {
                        p.file_stem()
                            .is_some_and(|n| n.to_string_lossy().contains(f))
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}

/// Compila `caminho` e o executa `rodadas` vezes.
pub fn medir(caminho: &Path, rodadas: usize) -> Medida {
    let nome = caminho
        .file_stem()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut m = Medida {
        nome,
        tempos: Vec::new(),
        passos: 0,
        saida_confere: None,
        erro: None,
    };
    let texto = ler_do_disco(caminho).unwrap_or_default();
    let arquivo = caminho
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let projeto = match compilar_projeto(caminho, &arquivo, &texto, &ler_do_disco) {
        Ok(p) => p,
        Err((_, d)) => {
            m.erro = Some(
                d.first()
                    .map(|d| format!("{}: {}", d.codigo, d.mensagem))
                    .unwrap_or_default(),
            );
            return m;
        }
    };
    let esperada = std::fs::read_to_string(caminho.with_extension("saida"))
        .ok()
        // o git no Windows pode trocar as quebras de linha do arquivo
        .map(|t| t.replace("\r\n", "\n"));
    for _ in 0..rodadas.max(1) {
        let captura = Captura::default();
        let saida = captura.saida.clone();
        let mut vm = nova_vm(Box::new(captura));
        let inicio = Instant::now();
        let r = executar_projeto(&mut vm, &projeto);
        let ms = inicio.elapsed().as_secs_f64() * 1000.0;
        m.passos = vm.contadores.passos;
        drop(vm);
        if let Err(e) = r {
            m.erro = Some(format!("{}: {}", e.codigo, e.mensagem));
            return m;
        }
        m.tempos.push(ms);
        if let Some(esperada) = &esperada {
            let confere = *saida.borrow() == *esperada;
            m.saida_confere = Some(m.saida_confere.unwrap_or(true) && confere);
        }
    }
    m
}

/// Tabela em Markdown (a mesma de `benchmarks/RESULTADOS.md`).
pub fn tabela(medidas: &[Medida]) -> String {
    let mut s = String::from(
        "| programa | mínimo (ms) | mediana (ms) | passos da máquina | saída |\n\
         |---|---:|---:|---:|---|\n",
    );
    for m in medidas {
        let saida = match (&m.erro, m.saida_confere) {
            (Some(e), _) => format!("erro: {e}"),
            (None, Some(true)) => "confere".to_string(),
            (None, Some(false)) => "DIFERENTE".to_string(),
            (None, None) => "sem .saida".to_string(),
        };
        if m.tempos.is_empty() {
            s.push_str(&format!("| {} | | | | {saida} |\n", m.nome));
        } else {
            s.push_str(&format!(
                "| {} | {:.1} | {:.1} | {} | {saida} |\n",
                m.nome,
                m.minimo(),
                m.mediana(),
                m.passos
            ));
        }
    }
    s
}

pub const AJUDA: &str = "\
uso: gandr medir-desempenho [pasta] [--rodadas <n>] [--só <trecho do nome>]

Executa cada programa .gandr da pasta (padrão: benchmarks) várias vezes
(padrão: 5 rodadas), cada vez numa máquina nova, e mostra o menor tempo, a
mediana, os passos da máquina e se a saída confere com o arquivo .saida.
";

/// Lê os argumentos e roda a medição. Devolve o código de saída: 0 se todos
/// os programas rodaram e as saídas conferem.
pub fn cmd(args: &[String]) -> u8 {
    let mut pasta = PathBuf::from("benchmarks");
    let mut rodadas = 5usize;
    let mut filtro: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--rodadas" => {
                match args.get(i + 1).and_then(|n| n.parse::<usize>().ok()) {
                    Some(n) if n > 0 => rodadas = n,
                    _ => {
                        eprintln!("erro: --rodadas precisa de um número maior que zero");
                        return 64;
                    }
                }
                i += 1;
            }
            "--só" | "--so" => {
                let Some(f) = args.get(i + 1) else {
                    eprintln!("erro: --só precisa de um trecho do nome do programa");
                    return 64;
                };
                filtro = Some(f.clone());
                i += 1;
            }
            "--ajuda" | "-h" => {
                print!("{AJUDA}");
                return 0;
            }
            a if a.starts_with('-') => {
                eprintln!("erro: opção desconhecida {a:?}\n");
                eprint!("{AJUDA}");
                return 64;
            }
            a => pasta = PathBuf::from(a),
        }
        i += 1;
    }
    let lista = programas(&pasta, filtro.as_deref());
    if lista.is_empty() {
        eprintln!(
            "erro: nenhum programa .gandr em {}",
            pasta.to_string_lossy()
        );
        return 64;
    }
    let mut medidas = Vec::new();
    for p in &lista {
        let m = medir(p, rodadas);
        eprintln!(
            "{:<20} {:>9.1} ms",
            m.nome,
            if m.tempos.is_empty() {
                f64::NAN
            } else {
                m.minimo()
            }
        );
        medidas.push(m);
    }
    print!("{}", tabela(&medidas));
    let ok = medidas
        .iter()
        .all(|m| m.erro.is_none() && m.saida_confere != Some(false));
    if ok {
        0
    } else {
        1
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mediana_e_minimo() {
        let m = Medida {
            nome: "x".into(),
            tempos: vec![3.0, 1.0, 2.0, 10.0],
            passos: 0,
            saida_confere: None,
            erro: None,
        };
        assert_eq!(m.minimo(), 1.0);
        assert_eq!(m.mediana(), 2.5);
    }

    #[test]
    fn mede_programa_da_pasta_de_desempenho() {
        let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks");
        let lista = programas(&pasta, Some("fibonacci"));
        assert_eq!(lista.len(), 1);
        let m = medir(&lista[0], 1);
        assert!(m.erro.is_none(), "{:?}", m.erro);
        assert_eq!(m.saida_confere, Some(true));
        assert!(m.passos > 1_000_000);
        assert!(tabela(&[m]).contains("| fibonacci |"));
    }
}
