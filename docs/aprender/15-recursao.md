---
titulo: Recursão
parte: Funções
resumo: Funções que chamam a si mesmas, caso base, a árvore de chamadas e quando a recursão custa caro.
livro: 11-recursao
---

Uma função recursiva resolve um problema chamando a si mesma para um
pedaço menor dele. Toda recursão precisa de duas partes:

1. o **caso base**, que responde direto, sem chamar de novo;
2. o **passo**, que chama a função com um problema menor, que anda em
   direção ao caso base.

```gandr
funcao fatorial(n: inteiro): inteiro {
    se n <= 1 {
        retorna 1;          // caso base
    }
    retorna n * fatorial(n - 1);   // passo
}

escreva(fatorial(5), fatorial(10));
```

```saida
120 3628800
```

`fatorial(5)` vira `5 * fatorial(4)`, que vira `5 * 4 * fatorial(3)`, e
assim até `fatorial(1)`, que devolve 1. Aí as multiplicações acontecem na
volta.

## A árvore de chamadas

Fibonacci chama a si mesmo duas vezes. O desenho mostra cada chamada como um
nó: dá para ver que `fib(2)` é calculado várias vezes.

```gandr diagrama=chamadas
funcao fib(n: inteiro): inteiro {
    se n < 2 {
        retorna n;
    }
    retorna fib(n - 1) + fib(n - 2);
}

escreva(fib(5));
```

```saida
5
```

O número de chamadas cresce quase como 2ⁿ. Para `n = 40` são centenas de
milhões. Para resolver, guarde os resultados já calculados. O decorador
`@memorizar` faz isso automaticamente.

```gandr
@memorizar
funcao fib(n: inteiro): inteiro {
    se n < 2 {
        retorna n;
    }
    retorna fib(n - 1) + fib(n - 2);
}

escreva(fib(80));
```

```saida
23416728348467685
```

## Recursão em textos e vetores

Muitos problemas ficam curtos com recursão: o problema de tamanho n vira o
primeiro item mais o problema de tamanho n - 1.

```gandr
funcao deTrasParaFrente(t: texto): texto {
    se tamanho(t) <= 1 {
        retorna t;
    }
    retorna deTrasParaFrente(t.fatiar(1, tamanho(t))) + texto(t[0]);
}

funcao somarTodos(v: inteiro[], i: inteiro = 0): inteiro {
    se i == tamanho(v) {
        retorna 0;
    }
    retorna v[i] + somarTodos(v, i + 1);
}

escreva(deTrasParaFrente("recursão"));
escreva(somarTodos([4, 8, 15, 16, 23, 42]));
```

```saida
oãsrucer
108
```

## Torre de Hanói

Um exemplo clássico em que a recursão é a solução mais simples:

```gandr
funcao hanoi(n: inteiro, origem: texto, destino: texto, auxiliar: texto) {
    se n == 0 {
        retorna;
    }
    hanoi(n - 1, origem, auxiliar, destino);
    escreva("disco", n, "de", origem, "para", destino);
    hanoi(n - 1, auxiliar, destino, origem);
}

hanoi(3, "A", "C", "B");
```

```saida
disco 1 de A para C
disco 2 de A para B
disco 1 de C para B
disco 3 de A para C
disco 1 de B para A
disco 2 de B para C
disco 1 de A para C
```

## Erros comuns

Sem caso base, ou com um passo que não diminui o problema, a recursão não
para. O Gandr interrompe quando a pilha de chamadas fica funda demais e
mostra onde:

```gandr erro
funcao contagem(n: inteiro): inteiro {
    retorna contagem(n - 1);
}

escreva(contagem(3));
```

```erro
dica[D0006]: a recursão em `contagem` não tem caso base
 --> programa.gandr:2:13
  |
1 | funcao contagem(n: inteiro): inteiro {
  |        -------- não há `se` que pare a recursão
2 |     retorna contagem(n - 1);
  |             ^^^^^^^^^^^^^^^ chama a si mesma sempre
  |
  = explicação: toda chamada faz outra chamada, até a pilha estourar (E3020)
  = sugestão: comece com o caso base: se n <= 1 { retorna ... }
  = saiba mais: gandr explicar D0006

erro[E3020]: estouro de pilha: mais de 10000 chamadas aninhadas
 --> programa.gandr:2:13
  |
2 |     retorna contagem(n - 1);
  |             ^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em contagem (programa.gandr:2:13)
      em contagem (programa.gandr:2:13)
      em contagem (programa.gandr:2:13)
      em contagem (programa.gandr:2:13)
      em contagem (programa.gandr:2:13)
      em contagem (programa.gandr:2:13)
      em contagem (programa.gandr:2:13)
      em contagem (programa.gandr:2:13)
      ... mais 9989 chamadas iguais ou parecidas ...
      em contagem (programa.gandr:2:13)
      em contagem (programa.gandr:2:13)
      em principal (programa.gandr:5:9)
  = explicação: cada chamada que ainda não terminou ocupa espaço; uma recursão sem caso base, ou com um caso base que nunca é alcançado, cresce até este limite
  = sugestão: confira se a função recursiva sempre se aproxima do caso base
  = saiba mais: gandr explicar E3020
```
