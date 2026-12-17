---
titulo: Compreensões
parte: Coleções
resumo: Criar vetores, conjuntos e dicionários numa linha a partir de outra coleção, com filtro opcional.
livro: 07-vetores
---

Uma compreensão cria uma coleção a partir de outra numa linha só. Ela se lê
quase como a frase da matemática: "os quadrados de n, para cada n de 1 a 5".

```gandr
var quadrados = [n * n para cada n em 1..=5];
escreva(quadrados);
```

```saida
[1, 4, 9, 16, 25]
```

O laço equivalente faz a mesma coisa em mais linhas:

```gandr
var quadrados: inteiro[] = [];
para cada n em 1..=5 {
    quadrados.adicionar(n * n);
}
escreva(quadrados);
```

```saida
[1, 4, 9, 16, 25]
```

## Com filtro

Um `se` no fim deixa passar só os elementos que cumprem a condição.

```gandr
var notas = [7.5, 4.0, 9.0, 5.5, 6.0, 3.5];
var aprovadas = [n para cada n em notas se n >= 6];
var arredondadas = [arredondar(n) para cada n em notas];
escreva(aprovadas, arredondadas);
```

```saida
[7.5, 9.0, 6.0] [8.0, 4.0, 9.0, 6.0, 6.0, 4.0]
```

## Com textos

```gandr
var nomes = ["ana", "bruno", "carla", "davi"];
var iniciais = [n[0].maiúsculo() para cada n em nomes];
var longos = [n para cada n em nomes se tamanho(n) > 4];
escreva(iniciais.juntar(""), longos);
```

```saida
ABCD ["bruno", "carla"]
```

## Matrizes

Uma compreensão dentro de outra monta uma matriz. Aqui, a tabuada de 1 a 3:

```gandr
var tabuada = [[i * j para cada j em 1..=5] para cada i em 1..=3];
desenhar(tabuada);
```

```saida
    0    1    2    3    4
  ┌────┬────┬────┬────┬────┐
0 │ 1  │ 2  │ 3  │ 4  │ 5  │
  ├────┼────┼────┼────┼────┤
1 │ 2  │ 4  │ 6  │ 8  │ 10 │
  ├────┼────┼────┼────┼────┤
2 │ 3  │ 6  │ 9  │ 12 │ 15 │
  └────┴────┴────┴────┴────┘
```

## Quando não usar

Se a regra do filtro ou da transformação passa de uma linha, um laço comum
fica mais fácil de ler. Compreensão é para o caso curto.
