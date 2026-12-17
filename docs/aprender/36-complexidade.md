---
titulo: Complexidade
parte: Estruturas de dados
resumo: Medir o custo de um algoritmo em operações, ver como ele cresce com contar operações e ler a notação O no código.
livro: 13-complexidade
---

Medir em segundos engana: o mesmo programa roda em tempos diferentes em cada
computador. O que não muda é **quantas operações** ele faz, e principalmente
como esse número cresce quando a entrada cresce.

## `contar operacoes`

Roda o bloco para vários tamanhos e mostra uma tabela com o número de
operações e o crescimento estimado.

```gandr
funcao somarVetor(v: inteiro[]): inteiro {
    var s = 0;
    para i em 0..tamanho(v) {
        s += v[i];
    }
    retorna s;
}

var vetores = {10: vetor(10, 1), 100: vetor(100, 1), 1000: vetor(1000, 1)};
contar operacoes(n) para n em [10, 100, 1000] {
    somarVetor(vetores[n]);
}
```

```saida
contar operações (comparações + atribuições + acessos)
     n  operações
    10         32  █
   100        302  ████
  1000       3002  ████████████████████████████████████████
ordem de crescimento estimada: O(n), linear
```

Dez vezes mais elementos, dez vezes mais operações: crescimento linear,
**O(n)**.

## Laços dentro de laços

Comparar cada elemento com todos os outros cresce com o quadrado: dez vezes
mais elementos, cem vezes mais operações.

```gandr
funcao temRepetido(v: inteiro[]): logico {
    para i em 0..tamanho(v) {
        para j em i + 1..tamanho(v) {
            se v[i] == v[j] {
                retorna verdadeiro;
            }
        }
    }
    retorna falso;
}

var vetores = {10: [i para cada i em 0..10], 100: [i para cada i em 0..100], 1000: [i para cada i em 0..1000]};
contar operacoes(n) para n em [10, 100, 1000] {
    temRepetido(vetores[n]);
}
```

```saida
contar operações (comparações + atribuições + acessos)
     n  operações
    10        191  █
   100      19901  █
  1000    1999001  ████████████████████████████████████████
ordem de crescimento estimada: O(n²), quadrática
```

## Dividir pela metade

Um laço que divide o problema por dois a cada volta cresce muito devagar:
**O(log n)**.

```gandr
contar operacoes(n) para n em [16, 256, 4096] {
    var k = n;
    enquanto k > 1 {
        k = k / 2;
    }
}
```

```saida
contar operações (comparações + atribuições + acessos)
     n  operações
    16         10  ███████████████
   256         18  ████████████████████████████
  4096         26  ████████████████████████████████████████
ordem de crescimento estimada: O(log n), logarítmica
```

## Trocando o algoritmo

A mesma pergunta, "tem repetido?", fica linear com um conjunto, que responde
`contem` sem percorrer. `complexidade` dá o veredito direto:

```gandr
funcao comLacos(v: inteiro[]): logico {
    para i em 0..tamanho(v) {
        para j em i + 1..tamanho(v) {
            se v[i] == v[j] {
                retorna verdadeiro;
            }
        }
    }
    retorna falso;
}

funcao comConjunto(v: inteiro[]): logico {
    var vistos: conjunto<inteiro> = conjunto([]);
    para cada x em v {
        se vistos.contem(x) {
            retorna verdadeiro;
        }
        vistos.adicionar(x);
    }
    retorna falso;
}

escreva(complexidade((n: inteiro) => comLacos([i para cada i em 0..n]), [10, 100, 1000]));
escreva(complexidade((n: inteiro) => comConjunto([i para cada i em 0..n]), [10, 100, 1000]));
```

```saida
O(n²)
O(n)
```

## Lendo o custo no código

| Forma no código | Custo |
|---|---|
| conta, atribuição, acesso `v[i]` | O(1) |
| um laço de 0 até n | O(n) |
| laço que divide por 2 a cada volta | O(log n) |
| dois laços aninhados até n | O(n²) |
| ordenar com `ordenar()` | O(n log n) |
| recursão que chama duas vezes sem guardar resultados | pode chegar a O(2ⁿ) |

No editor, o painel de complexidade mostra essa estimativa para cada função
do programa.
