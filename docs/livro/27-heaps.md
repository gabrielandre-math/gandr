# Capítulo 27. Heaps e filas de prioridade

> **Objetivos.** Entender o heap binário como árvore guardada num vetor;
> implementar a inserção (subir) e a remoção do topo (descer); usar heaps
> como filas de prioridade; e ordenar com o heapsort.

## 27.1 A ideia

Uma **fila de prioridade** é uma fila em que sai primeiro não quem chegou
primeiro, mas quem tem maior urgência: o pronto-socorro atende o caso mais
grave, o sistema operacional roda o processo mais importante. As operações
são inserir com uma prioridade e remover o mais urgente. Com um vetor
ordenado, inserir custa O(n); com um vetor desordenado, remover custa O(n).
O **heap** faz as duas em O(log n).

Um **heap mínimo** é uma árvore binária com duas propriedades:

- **forma**: todos os níveis estão cheios, menos talvez o último, que é
  preenchido da esquerda para a direita;
- **ordem**: cada pai é menor ou igual aos seus filhos. Logo, o menor de
  todos está na raiz.

Por causa da forma, o heap cabe num vetor sem referências: a raiz fica na
posição 0, e os filhos do nó `i` ficam em `2i + 1` e `2i + 2`; o pai de `i`
fica em `(i - 1) / 2`. `@visualizar(como: "heap")` desenha a árvore e o vetor
juntos:

```gandr
@visualizar(como: "heap")
classe Heap {
    itens: inteiro[] = [];
}

var h = novo Heap();
h.itens = [1, 3, 2, 7, 4, 9, 5];
desenhar(h);
```

```saida
      1
  ┌───┴───┐
  3       2
┌─┴─┐   ┌─┴─┐
7   4   9   5

┌───┬───┬───┬───┬───┬───┬───┐
│ 1 │ 3 │ 2 │ 7 │ 4 │ 9 │ 5 │
└───┴───┴───┴───┴───┴───┴───┘
  0   1   2   3   4   5   6
```

## 27.2 Inserir: subir

O novo valor entra no fim do vetor (respeitando a forma) e **sobe**, trocando
de lugar com o pai enquanto for menor que ele. Como a árvore tem altura
log₂ n, são no máximo log₂ n trocas.

## 27.3 Remover o topo: descer

O topo sai; o último elemento vai para a raiz e **desce**, trocando com o
menor dos filhos enquanto for maior que ele.

```gandr
@visualizar(como: "heap")
classe HeapMínimo {
    itens: inteiro[] = [];

    inserir(x: inteiro) {
        isto.itens.adicionar(x);
        var i = tamanho(isto.itens) - 1;
        enquanto i > 0 {
            var pai = (i - 1) / 2;
            se isto.itens[i] >= isto.itens[pai] {
                sustar;
            }
            isto.itens.trocar(i, pai);
            i = pai;
        }
    }

    removerTopo(): inteiro {
        var topo = isto.itens[0];
        var último = isto.itens.removerÚltimo();
        se não isto.itens.vazio() {
            isto.itens[0] = último;
            var i = 0;
            var n = tamanho(isto.itens);
            enquanto verdadeiro {
                var menor = i;
                var esq, dir = 2 * i + 1, 2 * i + 2;
                se esq < n e isto.itens[esq] < isto.itens[menor] {
                    menor = esq;
                }
                se dir < n e isto.itens[dir] < isto.itens[menor] {
                    menor = dir;
                }
                se menor == i {
                    sustar;
                }
                isto.itens.trocar(i, menor);
                i = menor;
            }
        }
        retorna topo;
    }

    vazio(): lógico {
        retorna isto.itens.vazio();
    }
}

var h = novo HeapMínimo();
para cada x em [5, 3, 8, 1, 9, 2] {
    h.inserir(x);
}
desenhar(h);
var saída: inteiro[] = [];
enquanto não h.vazio() {
    saída.adicionar(h.removerTopo());
}
escreva(saída);
```

```saida
      1
  ┌───┴───┐
  3       2
┌─┴─┐   ┌─┘
5   9   8

┌───┬───┬───┬───┬───┬───┐
│ 1 │ 3 │ 2 │ 5 │ 9 │ 8 │
└───┴───┴───┴───┴───┴───┘
  0   1   2   3   4   5
[1, 2, 3, 5, 8, 9]
```

Os valores saíram em ordem crescente: inserir tudo num heap e tirar um por um
é o **heapsort**, um método O(n log n) que pode ser feito no próprio vetor,
sem memória extra.

## 27.4 Construir um heap em O(n)

Inserir `n` valores um a um custa O(n log n). Mas um vetor qualquer pode
virar heap mais depressa: basta fazer cada pai **descer**, do último pai até
a raiz. A maioria dos nós está perto das folhas e desce pouco, e a soma dá
O(n). O método `construir` da biblioteca faz isso.

## 27.5 Filas de prioridade prontas

Em `#nível estruturas`, o módulo `estruturas` traz `Heap` (mínimo ou máximo,
com comparador opcional) e `FilaDePrioridade`, em que cada valor entra com
uma prioridade:

```gandr
#nível estruturas
importar { Heap, FilaDePrioridade } de estruturas;

var h = novo Heap<inteiro>("máximo");
h.construir([4, 10, 3, 5, 1]);
desenhar(h);
escreva(h.removerTopo(), h.removerTopo());

var pronto = novo FilaDePrioridade<texto>();
pronto.enfileirar("torção no tornozelo", 3);
pronto.enfileirar("parada cardíaca", 1);
pronto.enfileirar("febre alta", 2);
pronto.enfileirar("corte pequeno", 4);
enquanto não pronto.vazio() {
    escreva("atendendo:", pronto.desenfileirar());
}
```

```saida
    10
  ┌─┴─┐
  5   3
┌─┴─┐
4   1

┌────┬────┬────┬────┬────┐
│ 10 │ 5  │ 3  │ 4  │ 1  │
└────┴────┴────┴────┴────┘
   0    1    2    3    4
10 5
atendendo: parada cardíaca
atendendo: febre alta
atendendo: torção no tornozelo
atendendo: corte pequeno
```

Na `FilaDePrioridade`, sai primeiro a **menor** prioridade (como "prioridade
1" num chamado); com `"máximo"` no construtor, sai a maior.

## Exercícios resolvidos

**R27.1** Ache os `k` maiores elementos de um vetor grande mantendo um heap
mínimo de tamanho `k`: quem não for maior que o topo não entra.

```gandr
#nível estruturas
importar { Heap } de estruturas;

função maiores(v: inteiro[], k: inteiro): inteiro[] {
    var h = novo Heap<inteiro>();
    para cada x em v {
        se h.tamanho() < k {
            h.inserir(x);
        } senão se x > h.topo() {
            h.removerTopo();
            h.inserir(x);
        }
    }
    retorna h.emOrdem();
}

escreva(maiores([12, 3, 45, 7, 89, 23, 56, 1, 34, 67], 3));
```

```saida
[56, 67, 89]
```

O custo é O(n log k), bem menos que ordenar tudo (O(n log n)) quando `k` é
pequeno.

## Exercícios propostos

1. Transforme o `HeapMínimo` deste capítulo num heap máximo trocando só as
   comparações.
2. Implemente o heapsort no próprio vetor, sem criar outro vetor.
3. Intercale `k` vetores ordenados usando um heap com o primeiro de cada um.
4. Calcule a mediana de uma sequência à medida que os números chegam, com um
   heap máximo e um mínimo.
5. Simule um escalonador de processos: cada processo tem nome, prioridade e
   duração; mostre a ordem de execução.

Exercícios com correção automática: `exercicios/estruturas/27_heaps`.

## Resumo

- Um heap é uma árvore completa em que cada pai vem antes dos filhos; o
  topo é o menor (ou o maior).
- No vetor, os filhos de `i` estão em `2i + 1` e `2i + 2`.
- Inserir sobe e remover o topo desce: O(log n) cada; construir de um vetor
  custa O(n).
- Heaps implementam filas de prioridade e o heapsort.
