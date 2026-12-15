# Roteiro de Estruturas de Dados

Uma aula por arquivo, todos com `#nível estruturas`. Cada aula mostra a ideia à mão quando cabe e depois a versão da biblioteca (`importar { ... } de estruturas`, `importar tudo como alg de algoritmos`). Rode com `gandr exemplos/estruturas/01_vetores_e_complexidade.gandr`; `gandr ajuda estruturas.Pilha` mostra a documentação de uma estrutura e `gandr fonte estruturas.Pilha` mostra o código dela. As aulas chamam `desenhar(...)` para mostrar a estrutura como figura: no terminal sai um desenho em texto e no editor web sai o desenho em SVG.

| Aula | Arquivo | Assuntos |
|---|---|---|
| 1 | `01_vetores_e_complexidade.gandr` | acesso O(1), busca linear e binária, `medir`, `contar operações` |
| 2 | `02_listas_ligadas.gandr` | nó à mão, `ListaLigada`, `ListaDuplamenteLigada` |
| 3 | `03_pilhas_e_filas.gandr` | `Pilha` (notação polonesa reversa), `Fila`, `FilaCircular`, erro de pilha vazia |
| 4 | `04_recursao.gandr` | fatorial, Hanói, Fibonacci com e sem memorização, n rainhas |
| 5 | `05_arvores_binarias.gandr` | `ÁrvoreBinária`, os quatro percursos, altura e folhas |
| 6 | `06_arvore_binaria_de_busca.gandr` | `ÁrvoreBináriaDeBusca`, remoção, árvore degenerada |
| 7 | `07_arvore_avl.gandr` | `ÁrvoreAVL`, rotações, comparação com ABB e `ÁrvoreRubroNegra` |
| 8 | `08_heaps_e_filas_de_prioridade.gandr` | `Heap`, `construir`, `FilaDePrioridade`, heapsort |
| 9 | `09_tabelas_hash.gandr` | `TabelaHash` (encadeamento), redimensionamento, `TabelaHashAberta` |
| 10 | `10_grafos_e_buscas.gandr` | `Grafo`, BFS, DFS, ordenação topológica, `GrafoMatriz` |
| 11 | `11_caminhos_minimos.gandr` | Dijkstra, Bellman-Ford, Floyd-Warshall, `mostrarPassos` |
| 12 | `12_arvore_geradora.gandr` | Prim, Kruskal, `UniãoBusca` |

Os programas de `conformidade/31_estruturas` e `conformidade/32_algoritmos` cobrem cada classe e cada algoritmo, com as saídas e os erros exatos, e servem de exercícios resolvidos.
