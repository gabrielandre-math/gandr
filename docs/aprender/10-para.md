---
titulo: para
parte: Decisões e repetição
resumo: O laço contado, com passo, com faça ... fimpara, sobre intervalos e para cada item de uma coleção.
livro: 05-lacos
---

## Contando de um valor até outro

`para i de 1 ate 5` roda com `i` valendo 1, 2, 3, 4 e 5. Os dois extremos
entram.

```gandr
para i de 1 ate 5 {
    escreva(i, "ao quadrado é", i * i);
}
```

```saida
1 ao quadrado é 1
2 ao quadrado é 4
3 ao quadrado é 9
4 ao quadrado é 16
5 ao quadrado é 25
```

`passo` muda o incremento, inclusive para contar para trás:

```gandr
para i de 10 ate 0 passo -2 {
    escreva(i, fim: " ");
}
escreva();
```

```saida
10 8 6 4 2 0
```

## Estilo para ... faça ... fimpara

Com palavras, como no VisuAlg. `ate` e `faca` sem acento também valem.

```gandr
var soma = 0;
para i de 1 ate 100 faca
    soma += i;
fimpara
escreva("1 + 2 + ... + 100 =", soma);
```

```saida
1 + 2 + ... + 100 = 5050
```

Um corpo curto cabe numa linha só:

```gandr
para i de 1 ate 3 faca escreva("linha", i); fimpara
```

```saida
linha 1
linha 2
linha 3
```

## Sobre intervalos

`a..b` vai de `a` até `b - 1`, e `a..=b` inclui o `b`. É o jeito mais usado
para percorrer índices de vetor, porque o último índice é `tamanho - 1`.

```gandr
para i em 0..5 {
    escreva(i, fim: " ");
}
escreva();
para i em 1..=3 {
    escreva(i, fim: " ");
}
escreva();
```

```saida
0 1 2 3 4
1 2 3
```

## para cada

`para cada x em colecao` passa por cada item de um vetor, texto, conjunto ou
dicionário. Quando o índice também importa, use `enumerar()`.

```gandr
var frutas = ["maçã", "banana", "uva"];
para cada fruta em frutas {
    escreva(fruta.maiusculo());
}
para cada (i, fruta) em frutas.enumerar() {
    escreva(i + 1, fruta);
}
```

```saida
MAÇÃ
BANANA
UVA
1 maçã
2 banana
3 uva
```

## Forma de C

Quem vem de C, Java ou JavaScript pode usar a forma com três partes:

```gandr
para (var i = 0; i < 3; i++) {
    escreva("i =", i);
}
```

```saida
i = 0
i = 1
i = 2
```

## Laços dentro de laços

O laço de dentro roda inteiro a cada volta do de fora. A tabuada é o exemplo
clássico:

```gandr
para i de 1 ate 4 {
    para j de 1 ate 4 {
        escreva("{:>4}".formatar(i * j), fim: "");
    }
    escreva();
}
```

```saida
   1   2   3   4
   2   4   6   8
   3   6   9  12
   4   8  12  16
```

## Erros comuns

Usar `ate` com o tamanho do vetor passa do último índice. Prefira `0..tamanho(v)`
ou `para cada`:

```gandr erro
var v = [10, 20, 30];
para i de 0 ate tamanho(v) {
    escreva(v[i]);
}
```

```erro
erro[E3007]: posição 3 fora dos limites: o vetor tem 3 elementos (posições 0 a 2)
 --> programa.gandr:3:13
  |
3 |     escreva(v[i]);
  |             ^^^^ o erro aconteceu aqui
  |
  = sugestão: a última posição é 2, porque a contagem começa em 0
  = saiba mais: gandr explicar E3007
```

A variável do `para` só existe dentro do laço:

```gandr erro
para i de 1 ate 3 {
    escreva(i);
}
escreva(i);
```

```erro
erro[E2101]: `i` não foi definido
 --> programa.gandr:4:9
  |
4 | escreva(i);
  |         ^ nome desconhecido
  |
  = saiba mais: gandr explicar E2101

1 erro encontrado; o programa não foi executado.
```
