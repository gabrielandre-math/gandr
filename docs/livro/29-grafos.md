# Capítulo 29. Grafos

> **Objetivos.** Modelar problemas com grafos; representar um grafo por matriz
> e por lista de adjacência; percorrer com busca em largura e em
> profundidade; achar caminhos mínimos com Dijkstra; e conhecer a ordenação
> topológica e a árvore geradora mínima.

## 29.1 O que é um grafo

Um **grafo** é um conjunto de **vértices** ligados por **arestas**. Cidades e
estradas, pessoas e amizades, páginas e links, disciplinas e pré-requisitos:
sempre que o problema fala de coisas e das ligações entre elas, há um grafo.

- Num grafo **não dirigido**, a aresta vale nos dois sentidos (amizade); num
  **dirigido**, tem sentido (pré-requisito, link).
- Num grafo **ponderado**, cada aresta tem um **peso** (distância, custo).
- O **grau** de um vértice é o número de arestas que tocam nele.
- Um **caminho** é uma sequência de vértices ligados por arestas; um
  **ciclo** é um caminho que volta ao início.

## 29.2 Representações

**Matriz de adjacência**: com os vértices numerados de 0 a n - 1, `m[i][j]`
diz se há aresta de i a j (ou guarda o peso). Saber se uma aresta existe é
O(1), mas a matriz ocupa O(V²), mesmo que haja poucas arestas.

```gandr
var nomes = ["Ana", "Bia", "Caio", "Davi"];
var m = vetor(4, vetor(4, 0));

funcao ligar(i: inteiro, j: inteiro) {
    m[i][j] = 1;
    m[j][i] = 1;
}

ligar(0, 1);
ligar(0, 2);
ligar(1, 2);
ligar(2, 3);
desenhar(m);
para i em 0..4 {
    var amigos = [nomes[j] para cada j em 0..4 se m[i][j] == 1];
    escreva(nomes[i], "conhece", amigos);
}
```

```saida
    0   1   2   3
  ┌───┬───┬───┬───┐
0 │ 0 │ 1 │ 1 │ 0 │
  ├───┼───┼───┼───┤
1 │ 1 │ 0 │ 1 │ 0 │
  ├───┼───┼───┼───┤
2 │ 1 │ 1 │ 0 │ 1 │
  ├───┼───┼───┼───┤
3 │ 0 │ 0 │ 1 │ 0 │
  └───┴───┴───┴───┘
Ana conhece ["Bia", "Caio"]
Bia conhece ["Ana", "Caio"]
Caio conhece ["Ana", "Bia", "Davi"]
Davi conhece ["Caio"]
```

**Lista de adjacência**: para cada vértice, a lista dos vizinhos. Ocupa
O(V + E) e percorrer os vizinhos de um vértice custa o seu grau, por isso é
a representação usual para grafos esparsos (com bem menos arestas que V²).
Um dicionário de vetores resolve:

```gandr
var g: dicionario<texto, texto[]> = {};

funcao aresta(u: texto, v: texto) {
    se nao g.contem(u) {
        g[u] = [];
    }
    se nao g.contem(v) {
        g[v] = [];
    }
    g[u].adicionar(v);
    g[v].adicionar(u);
}

aresta("Ana", "Bia");
aresta("Ana", "Caio");
aresta("Bia", "Caio");
aresta("Caio", "Davi");
para cada (pessoa, vizinhos) em g {
    escreva(pessoa, "grau", tamanho(vizinhos), vizinhos);
}
```

```saida
Ana grau 2 ["Bia", "Caio"]
Bia grau 2 ["Ana", "Caio"]
Caio grau 3 ["Ana", "Bia", "Davi"]
Davi grau 1 ["Caio"]
```

A classe `Grafo` do módulo `estruturas` usa lista de adjacência, aceita
pesos e é desenhada por `desenhar`:

```gandr
#nivel estruturas
importar { Grafo } de estruturas;

var g = novo Grafo<texto>();
g.adicionarAresta("A", "B", 4);
g.adicionarAresta("A", "C", 1);
g.adicionarAresta("C", "B", 2);
g.adicionarAresta("B", "D", 5);
desenhar(g);
escreva(g.numeroDeVertices(), "vértices e", g.numeroDeArestas(), "arestas");
escreva("vizinhos de B:", g.vizinhos("B"), "peso C-B:", g.peso("C", "B"));
```

```saida
A ─── B (4.0), C (1.0)
B ─── A (4.0), C (2.0), D (5.0)
C ─── A (1.0), B (2.0)
D ─── B (5.0)
4 vértices e 4 arestas
vizinhos de B: ["A", "C", "D"] peso C-B: 2.0
```

## 29.3 Busca em largura

A **busca em largura** (BFS, do inglês *breadth-first search*) visita o
vértice de partida, depois todos os seus vizinhos, depois os vizinhos dos
vizinhos, em camadas. Uma **fila** guarda quem foi descoberto e ainda não foi
visitado, e um conjunto marca quem já foi descoberto, para não entrar duas
vezes. Cada vértice e cada aresta são vistos uma vez: O(V + E).

Num grafo sem pesos, a BFS descobre cada vértice pelo **menor número de
arestas**. Por isso ela resolve labirintos. No labirinto abaixo, `#` é
parede; cada casa livre é um vértice, ligada às vizinhas de cima, de baixo,
da esquerda e da direita:

```gandr
var mapa = [
    "S.#.....",
    ".##.###.",
    "....#...",
    ".##...#F",
];

funcao distancia(): inteiro {
    var linhas, colunas = tamanho(mapa), tamanho(mapa[0]);
    var dist = vetor(linhas, vetor(colunas, -1));
    var fila = [(0, 0)];
    dist[0][0] = 0;
    var inicio = 0;
    enquanto inicio < tamanho(fila) {
        var atual = fila[inicio];
        inicio += 1;
        var l, c = atual.0, atual.1;
        se mapa[l][c] == `F` {
            retorna dist[l][c];
        }
        para cada passo em [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            var nl, nc = l + passo.0, c + passo.1;
            se nl >= 0 e nl < linhas e nc >= 0 e nc < colunas {
                se mapa[nl][nc] != `#` e dist[nl][nc] == -1 {
                    dist[nl][nc] = dist[l][c] + 1;
                    fila.adicionar((nl, nc));
                }
            }
        }
    }
    retorna -1;
}

escreva("menor caminho:", distancia(), "passos");
```

```saida
menor caminho: 12 passos
```

O vetor `fila` com o índice `inicio` funciona como fila: entra no fim, sai do
começo, sem custo de remover.

## 29.4 Busca em profundidade

A **busca em profundidade** (DFS, *depth-first search*) segue um caminho até
não poder mais e então volta para tentar outro. A forma mais natural é
recursiva: visitar um vértice é marcá-lo e visitar cada vizinho ainda não
marcado. Também custa O(V + E).

```gandr
var g = {
    "A": ["B", "C"],
    "B": ["A", "D", "E"],
    "C": ["A", "F"],
    "D": ["B"],
    "E": ["B", "F"],
    "F": ["C", "E"],
};
var visitados: conjunto<texto> = conjunto([]);
var ordem: texto[] = [];

funcao visitar(v: texto) {
    visitados.adicionar(v);
    ordem.adicionar(v);
    para cada w em g[v] {
        se nao visitados.contem(w) {
            visitar(w);
        }
    }
}

visitar("A");
escreva("profundidade:", ordem);
```

```saida
profundidade: ["A", "B", "D", "E", "F", "C"]
```

A DFS é a base de muitos algoritmos: detectar ciclos, achar componentes
conexos, ordenação topológica, resolver quebra-cabeças por tentativa e erro.

## 29.5 Caminho mínimo com pesos: Dijkstra

Com pesos, o caminho com menos arestas pode não ser o mais curto. O
**algoritmo de Dijkstra** resolve o caso de pesos não negativos: mantém a
melhor distância conhecida até cada vértice; a cada passo, **fecha** o
vértice aberto mais próximo (a distância dele não pode mais melhorar) e
**relaxa** as arestas que saem dele: se passar por ele encurta o caminho até
um vizinho, atualiza o vizinho. Com uma fila de prioridade, custa
O((V + E) log V).

```gandr
#nivel estruturas
importar matematica;
importar { Grafo, FilaDePrioridade } de estruturas;

funcao menoresDistancias(g: Grafo<texto>, origem: texto): dicionario<texto, real> {
    var dist: dicionario<texto, real> = {};
    para cada v em g.vertices() {
        dist[v] = matematica.infinito;
    }
    dist[origem] = 0;
    var fila = novo FilaDePrioridade<texto>();
    fila.enfileirar(origem, 0);
    var fechados: conjunto<texto> = conjunto([]);
    enquanto nao fila.vazio() {
        var u = fila.desenfileirar();
        se fechados.contem(u) {
            continua;
        }
        fechados.adicionar(u);
        para cada (v, peso) em g.arestasDe(u) {
            se dist[u] + peso < dist[v] {
                dist[v] = dist[u] + peso;
                fila.enfileirar(v, dist[v]);
            }
        }
    }
    retorna dist;
}

var mapa = novo Grafo<texto>();
mapa.adicionarAresta("Recife", "Caruaru", 130);
mapa.adicionarAresta("Recife", "Goiana", 60);
mapa.adicionarAresta("Goiana", "João Pessoa", 60);
mapa.adicionarAresta("Caruaru", "Campina Grande", 150);
mapa.adicionarAresta("João Pessoa", "Campina Grande", 125);
mapa.adicionarAresta("Recife", "João Pessoa", 120);
para cada (cidade, d) em menoresDistancias(mapa, "Recife") {
    escreva(cidade, d);
}
```

```saida
Recife 0.0
Caruaru 130.0
Goiana 60.0
João Pessoa 120.0
Campina Grande 245.0
```

O módulo `algoritmos` traz `dijkstra`, `caminhoMinimo` (que devolve o
caminho), `bellmanFord` (aceita pesos negativos) e `floydWarshall` (todas as
distâncias de uma vez).

## 29.6 Ordenação topológica e árvore geradora mínima

Num grafo dirigido sem ciclos, a **ordenação topológica** põe os vértices
numa ordem em que toda aresta vai de um vértice anterior para um posterior: é
uma ordem possível de cursar disciplinas respeitando os pré-requisitos.

Num grafo não dirigido e ponderado, uma **árvore geradora mínima** liga todos
os vértices com o menor peso total, sem ciclos: é a rede de cabos mais barata
que conecta todos os prédios. O algoritmo de **Kruskal** percorre as arestas
da mais leve para a mais pesada e aceita cada uma que não fecha ciclo.

```gandr
#nivel estruturas
importar { Grafo } de estruturas;
importar { ordenacaoTopologica, kruskal, pesoTotal, caminhoMinimo } de algoritmos;

var curso = novo Grafo<texto>(verdadeiro);
curso.adicionarAresta("Algoritmos 1", "Algoritmos 2");
curso.adicionarAresta("Algoritmos 2", "Estruturas de Dados");
curso.adicionarAresta("Algoritmos 1", "POO");
curso.adicionarAresta("POO", "Estruturas de Dados");
curso.adicionarAresta("Matemática Discreta", "Estruturas de Dados");
escreva(ordenacaoTopologica(curso));

var rede = novo Grafo<texto>();
rede.adicionarAresta("A", "B", 4);
rede.adicionarAresta("A", "C", 1);
rede.adicionarAresta("B", "C", 2);
rede.adicionarAresta("B", "D", 5);
rede.adicionarAresta("C", "D", 8);
var arvore = kruskal(rede);
escreva(arvore, "custo", pesoTotal(arvore));
escreva(caminhoMinimo(rede, "A", "D"));
```

```saida
["Algoritmos 1", "Matemática Discreta", "Algoritmos 2", "POO", "Estruturas de Dados"]
[("A", "C", 1.0), ("B", "C", 2.0), ("B", "D", 5.0)] custo 8.0
["A", "C", "B", "D"]
```

## Exercícios resolvidos

**R29.1** Conte as ilhas de um mapa: grupos de `#` ligados na horizontal ou
na vertical. Cada ilha nova encontrada é apagada por uma busca em
profundidade.

```gandr
var mapa = [
    "##..#",
    "#...#",
    "..#..",
    "....#",
].mapear((linha) => linha.caracteres());

funcao apagar(l: inteiro, c: inteiro) {
    se l < 0 ou l >= tamanho(mapa) ou c < 0 ou c >= tamanho(mapa[0]) {
        retorna;
    }
    se mapa[l][c] != `#` {
        retorna;
    }
    mapa[l][c] = `.`;
    apagar(l - 1, c);
    apagar(l + 1, c);
    apagar(l, c - 1);
    apagar(l, c + 1);
}

var ilhas = 0;
para l em 0..tamanho(mapa) {
    para c em 0..tamanho(mapa[0]) {
        se mapa[l][c] == `#` {
            ilhas += 1;
            apagar(l, c);
        }
    }
}
escreva(ilhas, "ilhas");
```

```saida
4 ilhas
```

## Exercícios propostos

1. Escreva `grau(m, i)` para um grafo por matriz de adjacência.
2. Diga se um grafo não dirigido é conexo, com uma busca a partir de um
   vértice qualquer.
3. Modifique a BFS do labirinto para escrever o caminho, guardando de onde
   cada casa foi descoberta.
4. Detecte um ciclo num grafo dirigido com DFS (vértices em andamento
   marcados de cinza).
5. Diga se um grafo é bipartido (dá para pintar os vértices com duas cores
   sem arestas entre cores iguais).
6. Implemente o algoritmo de Prim e compare o resultado com `kruskal`.

Exercícios com correção automática: `exercicios/estruturas/29_grafos`.

## Resumo

- Grafos modelam ligações: vértices e arestas, dirigidas ou não, com ou sem
  pesos.
- Matriz de adjacência: aresta em O(1), memória O(V²). Lista de adjacência:
  memória O(V + E), a escolha usual.
- BFS (fila) visita em camadas e acha o caminho com menos arestas; DFS
  (recursão ou pilha) vai fundo e volta. Ambas O(V + E).
- Dijkstra acha caminhos mínimos com pesos não negativos em O((V + E) log V).
- Ordenação topológica ordena tarefas com dependências; Kruskal e Prim acham
  a árvore geradora mínima.
