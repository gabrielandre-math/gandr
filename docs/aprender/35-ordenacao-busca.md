---
titulo: Ordenação e busca
parte: Estruturas de dados
resumo: Busca linear e binária, ordenação por bolha, seleção e inserção, intercalação, e medir para comparar quantas operações cada um faz.
livro: 12-ordenacao-e-busca
---

## Busca linear

Olha um por um até achar. Funciona em qualquer vetor, ordenado ou não.

```gandr
funcao buscaLinear(v: inteiro[], alvo: inteiro): inteiro {
    para i em 0..tamanho(v) {
        se v[i] == alvo {
            retorna i;
        }
    }
    retorna -1;
}

var v = [42, 7, 19, 3, 88, 25];
escreva(buscaLinear(v, 88), buscaLinear(v, 5));
```

```saida
4 -1
```

## Busca binária

Só funciona em vetor ordenado, e é muito mais rápida: compara com o meio e
descarta a metade onde o alvo não pode estar.

```gandr diagrama=fluxo:buscaBinária
funcao buscaBinaria(v: inteiro[], alvo: inteiro): inteiro {
    var ini, fim = 0, tamanho(v) - 1;
    enquanto ini <= fim {
        var meio = (ini + fim) / 2;
        se v[meio] == alvo {
            retorna meio;
        } senao se v[meio] < alvo {
            ini = meio + 1;
        } senao {
            fim = meio - 1;
        }
    }
    retorna -1;
}

var v = [3, 7, 19, 25, 42, 88, 91, 99];
escreva(buscaBinaria(v, 42), buscaBinaria(v, 4));
```

```saida
4 -1
```

## Medindo

`medir { ... }` conta o que o bloco fez: comparações, acessos, trocas,
chamadas. Com 1000 elementos, a diferença entre as duas buscas aparece:

```gandr
funcao buscaLinear(v: inteiro[], alvo: inteiro): inteiro {
    para i em 0..tamanho(v) {
        se v[i] == alvo {
            retorna i;
        }
    }
    retorna -1;
}

funcao buscaBinaria(v: inteiro[], alvo: inteiro): inteiro {
    var ini, fim = 0, tamanho(v) - 1;
    enquanto ini <= fim {
        var meio = (ini + fim) / 2;
        se v[meio] == alvo {
            retorna meio;
        } senao se v[meio] < alvo {
            ini = meio + 1;
        } senao {
            fim = meio - 1;
        }
    }
    retorna -1;
}

var v = [2 * i para cada i em 0..1000];
var linear = medir {
    buscaLinear(v, 1998);
};
var binaria = medir {
    buscaBinaria(v, 1998);
};
escreva("linear:", linear.comparacoes, "comparações");
escreva("binária:", binaria.comparacoes, "comparações");
```

```saida
linear: 1000 comparações
binária: 29 comparações
```

## Bolha

Compara vizinhos e troca os que estão fora de ordem. A cada passada, o maior
que sobrou vai para o fim. Se uma passada não troca nada, o vetor já está
ordenado.

```gandr
funcao bolha(v: inteiro[]) {
    var n = tamanho(v);
    para i em 0..n - 1 {
        var trocou = falso;
        para j em 0..n - 1 - i {
            se v[j] > v[j + 1] {
                v[j], v[j + 1] = v[j + 1], v[j];
                trocou = verdadeiro;
            }
        }
        escreva("passada", i + 1, ":", v);
        se nao trocou {
            sustar;
        }
    }
}

bolha([5, 1, 4, 2, 8]);
```

```saida
passada 1 : [1, 4, 2, 5, 8]
passada 2 : [1, 2, 4, 5, 8]
passada 3 : [1, 2, 4, 5, 8]
```

## Seleção

Acha o menor do que falta e coloca na próxima posição.

```gandr
funcao selecao(v: inteiro[]) {
    var n = tamanho(v);
    para i em 0..n - 1 {
        var menor = i;
        para j em i + 1..n {
            se v[j] < v[menor] {
                menor = j;
            }
        }
        se menor != i {
            v[i], v[menor] = v[menor], v[i];
        }
    }
}

var v = [29, 10, 14, 37, 13];
selecao(v);
escreva(v);
```

```saida
[10, 13, 14, 29, 37]
```

## Inserção

Pega o próximo elemento e o encaixa na parte já ordenada, empurrando os
maiores para a direita. É como ordenar cartas na mão.

```gandr
funcao insercao(v: inteiro[]) {
    para i em 1..tamanho(v) {
        var atual = v[i];
        var j = i - 1;
        enquanto j >= 0 e v[j] > atual {
            v[j + 1] = v[j];
            j -= 1;
        }
        v[j + 1] = atual;
    }
}

var v = [12, 11, 13, 5, 6];
insercao(v);
escreva(v);
```

```saida
[5, 6, 11, 12, 13]
```

## Intercalação

Divide o vetor ao meio, ordena cada metade com a mesma função e junta as duas
metades ordenadas. Faz muito menos comparações que os três anteriores em
vetores grandes.

```gandr diagrama=chamadas
funcao intercalar(a: inteiro[], b: inteiro[]): inteiro[] {
    var r: inteiro[] = [];
    var i, j = 0, 0;
    enquanto i < tamanho(a) e j < tamanho(b) {
        se a[i] <= b[j] {
            r.adicionar(a[i]);
            i += 1;
        } senao {
            r.adicionar(b[j]);
            j += 1;
        }
    }
    retorna r + a.fatiar(i, tamanho(a)) + b.fatiar(j, tamanho(b));
}

funcao ordenarPorIntercalacao(v: inteiro[]): inteiro[] {
    se tamanho(v) <= 1 {
        retorna v;
    }
    var meio = tamanho(v) / 2;
    var esquerda = ordenarPorIntercalacao(v.fatiar(0, meio));
    var direita = ordenarPorIntercalacao(v.fatiar(meio, tamanho(v)));
    retorna intercalar(esquerda, direita);
}

escreva(ordenarPorIntercalacao([38, 27, 43, 3, 9, 82, 10]));
```

```saida
[3, 9, 10, 27, 38, 43, 82]
```

## Qual usar

| Algoritmo | Comparações no pior caso | Bom quando |
|---|---|---|
| bolha | cerca de n² / 2 | só para aprender |
| seleção | cerca de n² / 2 | poucas trocas importam |
| inserção | cerca de n² / 2, mas n se já quase ordenado | vetores pequenos ou quase ordenados |
| intercalação | cerca de n log n | vetores grandes |
| `ordenar()` pronto | cerca de n log n | sempre que o exercício permitir |
