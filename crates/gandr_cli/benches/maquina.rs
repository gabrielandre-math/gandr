//! Medição da máquina virtual com o criterion: `cargo bench -p gandr_cli`.
//!
//! Cada programa de `benchmarks/` é compilado uma vez, fora da medição, e
//! executado numa máquina nova a cada amostra, com a saída em memória. A
//! saída de cada execução é conferida com o `.saida` do programa, para uma
//! otimização errada não passar por mais rápida. `GANDR_BENCH=trecho` mede só
//! os programas cujo nome contém o trecho.

use criterion::{criterion_group, criterion_main, Criterion};
use gandr_cli::{compilar_projeto, executar_projeto, ler_do_disco, nova_vm};
use gandr_vm::Captura;
use std::path::Path;
use std::time::Duration;

fn programas(c: &mut Criterion) {
    let pasta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks");
    let filtro = std::env::var("GANDR_BENCH").ok();
    let mut grupo = c.benchmark_group("maquina");
    grupo
        .sample_size(10)
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(4));
    for caminho in gandr_cli::desempenho::programas(&pasta, filtro.as_deref()) {
        let nome = caminho.file_stem().unwrap().to_string_lossy().to_string();
        let texto = ler_do_disco(&caminho).unwrap();
        let arquivo = caminho.file_name().unwrap().to_string_lossy().to_string();
        let projeto = match compilar_projeto(&caminho, &arquivo, &texto, &ler_do_disco) {
            Ok(p) => p,
            Err(_) => panic!("{nome} não compila"),
        };
        let esperada = std::fs::read_to_string(caminho.with_extension("saida")).ok();
        grupo.bench_function(&nome, |b| {
            b.iter(|| {
                let captura = Captura::default();
                let saida = captura.saida.clone();
                let mut vm = nova_vm(Box::new(captura));
                if let Err(e) = executar_projeto(&mut vm, &projeto) {
                    panic!("{nome}: {} {}", e.codigo, e.mensagem);
                }
                if let Some(esperada) = &esperada {
                    assert_eq!(*saida.borrow(), *esperada, "a saída de {nome} mudou");
                }
            })
        });
    }
    grupo.finish();
}

criterion_group!(maquina, programas);
criterion_main!(maquina);
