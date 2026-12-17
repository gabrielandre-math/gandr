# Capítulo 11. Recursão

> **Objetivos.** Entender funções que chamam a si mesmas; identificar o caso
> base e o passo recursivo; acompanhar a pilha de chamadas; reconhecer
> quando a recursão é natural (Hanói, busca binária, permutações) e quando
> ela desperdiça trabalho (Fibonacci ingênuo).

## 11.1 Uma função que chama a si mesma

Muitas definições da matemática usam a própria coisa que definem. O fatorial
é o exemplo clássico: `0! = 1` e `n! = n × (n - 1)!`. Em Gandr a definição
vira código quase sem mudar:

```gandr
função fatorial(n: inteiro): inteiro {
    se n == 0 {
        retorna 1;
    }
    retorna n * fatorial(n - 1);
}

escreva(fatorial(5), fatorial(10));
```

```saida
120 3628800
```

Toda função recursiva tem duas partes:

- o **caso base**, que responde direto, sem chamar a função de novo
  (`n == 0`);
- o **passo recursivo**, que resolve o problema usando a resposta de um
  problema **menor** (`fatorial(n - 1)`).

Se o problema não diminuir a cada chamada, ou o caso base nunca for
alcançado, as chamadas se acumulam até estourar a pilha. O Gandr avisa antes
de rodar, quando não acha um caso base, e para com uma mensagem quando a
pilha estoura:

```gandr erro
função fatorial(n: inteiro): inteiro {
    retorna n * fatorial(n - 1);
}

escreva(fatorial(5));
```

```erro
dica[D0006]: a recursão em `fatorial` não tem caso base
 --> programa.gandr:2:17
  |
1 | função fatorial(n: inteiro): inteiro {
  |        -------- não há `se` que pare a recursão
2 |     retorna n * fatorial(n - 1);
  |                 ^^^^^^^^^^^^^^^ chama a si mesma sempre
  |
  = explicação: toda chamada faz outra chamada, até a pilha estourar (E3020)
  = sugestão: comece com o caso base: se n <= 1 { retorna ... }
  = saiba mais: gandr explicar D0006

erro[E3020]: estouro de pilha: mais de 10000 chamadas aninhadas
 --> programa.gandr:2:17
  |
2 |     retorna n * fatorial(n - 1);
  |                 ^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em fatorial (programa.gandr:2:17)
      em fatorial (programa.gandr:2:17)
      em fatorial (programa.gandr:2:17)
      em fatorial (programa.gandr:2:17)
      em fatorial (programa.gandr:2:17)
      em fatorial (programa.gandr:2:17)
      em fatorial (programa.gandr:2:17)
      em fatorial (programa.gandr:2:17)
      ... mais 9989 chamadas iguais ou parecidas ...
      em fatorial (programa.gandr:2:17)
      em fatorial (programa.gandr:2:17)
      em principal (programa.gandr:5:9)
  = explicação: cada chamada que ainda não terminou ocupa espaço; uma recursão sem caso base, ou com um caso base que nunca é alcançado, cresce até este limite
  = sugestão: confira se a função recursiva sempre se aproxima do caso base
  = saiba mais: gandr explicar E3020
```

Recursão faz parte de Algoritmos 2: num arquivo com `#nível algoritmos1`, ela
é recusada com o erro E2050.

## 11.2 A pilha de chamadas

Cada chamada que ainda não terminou ocupa um **quadro** na pilha, com os seus
próprios parâmetros e variáveis. `fatorial(3)` espera `fatorial(2)`, que
espera `fatorial(1)`, que espera `fatorial(0)`. Só então as respostas voltam,
na ordem inversa. Mostrar a entrada e a saída de cada chamada, com recuo,
deixa isso visível:

```gandr
função fatorial(n: inteiro, nível: inteiro = 0): inteiro {
    var recuo = "  ".repetir(nível);
    escreva(recuo + "fatorial(" + texto(n) + ")");
    var resultado = 1;
    se n > 0 {
        resultado = n * fatorial(n - 1, nível + 1);
    }
    escreva(recuo + "devolve " + texto(resultado));
    retorna resultado;
}

fatorial(3);
```

```saida
fatorial(3)
  fatorial(2)
    fatorial(1)
      fatorial(0)
      devolve 1
    devolve 1
  devolve 2
devolve 6
```

Duas ferramentas mostram o mesmo sem mudar o código: `memória()` dentro da
função escreve todos os quadros da pilha naquele momento, e
`gandr diagrama chamadas programa.gandr` desenha a árvore de chamadas da
execução. Para o Fibonacci da seção 11.4, com `fib(4)`, o diagrama em texto
(`--formato texto`) é:

```
fib(4) = 3
  fib(3) = 2
    fib(2) = 1
      fib(1) = 1
      fib(0) = 0
    fib(1) = 1
  fib(2) = 1
    fib(1) = 1
    fib(0) = 0
```

```gandr
função contagem(n: inteiro) {
    se n == 0 {
        memória();
        retorna;
    }
    contagem(n - 1);
}

contagem(2);
```

```saida
Pilha
  contagem
    n = 0
  contagem
    n = 1
  contagem
    n = 2
  programa principal
    (sem variáveis)
```

## 11.3 Pensando recursivamente

O segredo é **confiar** que a chamada recursiva funciona para o problema
menor, e só pensar em como usar a resposta dela. Alguns exemplos:

```gandr
// soma dos elementos: o primeiro mais a soma do resto
função somaVetor(v: inteiro[], início: inteiro = 0): inteiro {
    se início == tamanho(v) {
        retorna 0;
    }
    retorna v[início] + somaVetor(v, início + 1);
}

// potência rápida: x^n = (x^(n/2))^2, vezes x se n for ímpar
função potênciaRápida(x: inteiro, n: inteiro): inteiro {
    se n == 0 {
        retorna 1;
    }
    var metade = potênciaRápida(x, n / 2);
    se n % 2 == 0 {
        retorna metade * metade;
    }
    retorna metade * metade * x;
}

// texto invertido: o último caractere seguido do resto invertido
função inverterTexto(t: texto): texto {
    se tamanho(t) <= 1 {
        retorna t;
    }
    retorna inverterTexto(t.fatiar(1, tamanho(t))) + texto(t[0]);
}

escreva(somaVetor([4, 8, 15, 16, 23, 42]));
escreva(potênciaRápida(2, 30), potênciaRápida(3, 5));
escreva(inverterTexto("recursão"));
```

```saida
108
1073741824 243
oãsrucer
```

`potênciaRápida` faz só cerca de log₂(n) chamadas, porque divide o expoente por 2 a
cada vez. Para `n = 30`, são 5 níveis em vez de 30 multiplicações.

## 11.4 Quando a recursão desperdiça

A sequência de Fibonacci também tem uma definição recursiva: `fib(0) = 0`,
`fib(1) = 1` e `fib(n) = fib(n - 1) + fib(n - 2)`. A tradução direta funciona,
mas recalcula os mesmos valores muitas vezes, como o diagrama da seção 11.2
mostra (`fib(2)` aparece duas vezes já para `n = 4`). Contando as chamadas:

```gandr
var chamadas = 0;

função fib(n: inteiro): inteiro {
    chamadas += 1;
    se n < 2 {
        retorna n;
    }
    retorna fib(n - 1) + fib(n - 2);
}

para cada n em [10, 15, 20] {
    chamadas = 0;
    var resultado = fib(n);
    escreva("fib(${n}) = ${resultado} com ${chamadas} chamadas");
}
```

```saida
fib(10) = 55 com 177 chamadas
fib(15) = 610 com 1973 chamadas
fib(20) = 6765 com 21891 chamadas
```

O número de chamadas cresce exponencialmente. A correção é guardar os valores
já calculados (**memorização**) num dicionário:

```gandr
var memo: dicionário<inteiro, inteiro> = {};

função fib(n: inteiro): inteiro {
    se n < 2 {
        retorna n;
    }
    se memo.contém(n) {
        retorna memo[n];
    }
    var resultado = fib(n - 1) + fib(n - 2);
    memo[n] = resultado;
    retorna resultado;
}

escreva(fib(50), fib(90));
```

```saida
12586269025 2880067194370816120
```

Ou simplesmente usar um laço, como no capítulo 5. Recursão é uma ferramenta,
não uma obrigação.

## 11.5 Torres de Hanói

Mover `n` discos da torre A para a C, usando B como apoio, sem nunca pôr um
disco maior sobre um menor. A solução iterativa é difícil de achar; a
recursiva cabe em três linhas: mova `n - 1` discos para B, mova o maior para
C, e mova os `n - 1` de B para C.

```gandr
função hanói(n: inteiro, origem: texto, destino: texto, apoio: texto) {
    se n == 0 {
        retorna;
    }
    hanói(n - 1, origem, apoio, destino);
    escreva("mova o disco", n, "de", origem, "para", destino);
    hanói(n - 1, apoio, destino, origem);
}

hanói(3, "A", "C", "B");
```

```saida
mova o disco 1 de A para C
mova o disco 2 de A para B
mova o disco 1 de C para B
mova o disco 3 de A para C
mova o disco 1 de B para A
mova o disco 2 de B para C
mova o disco 1 de A para C
```

São `2ⁿ - 1` movimentos: 7 para 3 discos, mais de um milhão para 20.

## 11.6 Busca binária recursiva

Num vetor **ordenado**, compare o alvo com o elemento do meio: se for menor,
procure só na metade esquerda; se for maior, só na direita. Cada passo
descarta metade do vetor.

```gandr
função buscaBinária(v: inteiro[], alvo: inteiro, ini: inteiro, fim: inteiro): inteiro {
    se ini > fim {
        retorna -1;
    }
    var meio = (ini + fim) / 2;
    se v[meio] == alvo {
        retorna meio;
    }
    se alvo < v[meio] {
        retorna buscaBinária(v, alvo, ini, meio - 1);
    }
    retorna buscaBinária(v, alvo, meio + 1, fim);
}

var v = [2, 5, 8, 12, 16, 23, 38, 56, 72, 91];
escreva(buscaBinária(v, 23, 0, tamanho(v) - 1));
escreva(buscaBinária(v, 7, 0, tamanho(v) - 1));
```

```saida
5
-1
```

## Exercícios resolvidos

**R11.1** Gere todas as permutações das letras de um texto.

```gandr
função permutações(t: texto): texto[] {
    se tamanho(t) <= 1 {
        retorna [t];
    }
    var resultado: texto[] = [];
    para i em 0..tamanho(t) {
        var resto = t.fatiar(0, i) + t.fatiar(i + 1, tamanho(t));
        para cada p em permutações(resto) {
            resultado.adicionar(texto(t[i]) + p);
        }
    }
    retorna resultado;
}

escreva(permutações("abc"));
```

```saida
["abc", "acb", "bac", "bca", "cab", "cba"]
```

**R11.2** Some os algarismos de um número recursivamente.

```gandr
função somaAlgarismos(n: inteiro): inteiro {
    se n < 10 {
        retorna n;
    }
    retorna n % 10 + somaAlgarismos(n / 10);
}

escreva(somaAlgarismos(98765));
```

```saida
35
```

**R11.3** Conte de quantas maneiras dá para subir uma escada de `n` degraus
dando passos de 1 ou 2 degraus.

```gandr
var memo: dicionário<inteiro, inteiro> = {};

função maneiras(n: inteiro): inteiro {
    se n <= 1 {
        retorna 1;
    }
    se não memo.contém(n) {
        memo[n] = maneiras(n - 1) + maneiras(n - 2);
    }
    retorna memo[n];
}

para cada n em [1, 2, 3, 4, 10, 40] {
    escreva(n, "degraus:", maneiras(n));
}
```

```saida
1 degraus: 1
2 degraus: 2
3 degraus: 3
4 degraus: 5
10 degraus: 89
40 degraus: 165580141
```

O último passo é de 1 degrau (sobram `n - 1`) ou de 2 (sobram `n - 2`):
é o Fibonacci disfarçado.

## Exercícios propostos

1. Escreva `mdc(a, b)` recursivo pelo algoritmo de Euclides.
2. Escreva uma função recursiva que diga se um texto é palíndromo.
3. Mostre um número inteiro em binário recursivamente.
4. Ache o maior elemento de um vetor recursivamente.
5. Gere todos os subconjuntos de um vetor.
6. Resolva o problema das 8 rainhas e mostre a primeira solução.

Exercícios com correção automática: `exercicios/algoritmos2/11_recursao`.

## Resumo

- Uma função recursiva tem caso base e passo recursivo, que sempre se
  aproxima do caso base.
- Cada chamada ocupa um quadro na pilha; recursão sem fim estoura a pilha
  (E3020).
- `memória()` e `gandr diagrama chamadas` mostram a pilha e a árvore de
  chamadas.
- Recursão que recalcula os mesmos valores fica exponencial; memorização ou
  um laço resolvem.
