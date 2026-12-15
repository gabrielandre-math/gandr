# Desempenho da máquina virtual

Medido com `gandr medir-desempenho --rodadas 5` (compilação em modo
`release`: `cargo build --release -p gandr_cli`). Cada programa de
`benchmarks/` é compilado uma vez e executado 5 vezes, cada vez numa
máquina nova com a saída em memória; vale o menor tempo. A coluna de passos
é a contagem de instruções da máquina (a mesma de `--medir` e de
`contar operações`): as otimizações não podem mudá-la, nem a saída.

Máquina: Intel Xeon 2,30 GHz (4 núcleos virtuais), Linux 6.18.44,
rustc 1.100.1. Os tempos variam alguns por cento de uma
medição para outra, porque a máquina é compartilhada com outros processos.

## Linha de base (15/12/2026, antes das otimizações)

| programa | mínimo (ms) | mediana (ms) | passos da máquina | saída |
|---|---:|---:|---:|---|
| coletor | 707.0 | 718.5 | 22322052 | confere |
| dicionarios | 704.4 | 711.0 | 46000059 | confere |
| estruturas | 605.8 | 625.7 | 29226618 | confere |
| fibonacci | 313.8 | 317.1 | 29617913 | confere |
| funcoes | 356.3 | 363.2 | 15200145 | confere |
| laco_enquanto | 1523.0 | 1544.3 | 193333355 | confere |
| laco_numerico | 710.8 | 724.8 | 110000017 | confere |
| ordenacao | 1148.0 | 1175.9 | 124211362 | confere |
| poo_campos | 620.1 | 625.7 | 29090738 | confere |
| poo_metodos | 467.3 | 473.4 | 22000151 | confere |
| textos | 203.3 | 208.6 | 10524501 | confere |
