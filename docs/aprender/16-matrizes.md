---
titulo: Matrizes
parte: Coleções
resumo: Vetores de vetores para tabelas e grades, criação, percurso com dois laços, leitura, diagonais e transposta.
livro: 08-matrizes
---

Uma matriz é um vetor em que cada elemento é outro vetor: uma linha. O
primeiro índice escolhe a linha, o segundo a coluna.

```gandr
var m = [
    [1, 2, 3],
    [4, 5, 6],
];
escreva(m[0][2], m[1][0]);
m[1][1] = 50;
desenhar(m);
```

```saida
3 4
    0    1    2
  ┌────┬────┬────┐
0 │ 1  │ 2  │ 3  │
  ├────┼────┼────┤
1 │ 4  │ 50 │ 6  │
  └────┴────┴────┘
```

## Criando com tamanho

`vetor(linhas, vetor(colunas, 0))` cria a grade. Cada linha é uma cópia
independente, então mudar uma posição não afeta as outras linhas.

```gandr
var l, c = 3, 4;
var grade = vetor(l, vetor(c, 0));
grade[1][2] = 7;
escreva(grade);
```

```saida
[[0, 0, 0, 0], [0, 0, 7, 0], [0, 0, 0, 0]]
```

## Percorrendo

Dois laços aninhados: o de fora anda pelas linhas, o de dentro pelas colunas
da linha atual.

```gandr
var notas = [
    [7.0, 8.5, 6.0],
    [9.0, 9.5, 10.0],
    [5.0, 6.5, 7.5],
];

para i em 0..tamanho(notas) {
    var soma = 0.0;
    para j em 0..tamanho(notas[i]) {
        soma += notas[i][j];
    }
    escreva("aluno", i + 1, "média", formatar(soma / tamanho(notas[i]), casas: 2));
}
```

```saida
aluno 1 média 7,17
aluno 2 média 9,50
aluno 3 média 6,33
```

Com `para cada` dá para pegar a linha inteira de uma vez:

```gandr
var m = [[1, 2], [3, 4], [5, 6]];
para cada linha em m {
    escreva(linha.juntar(" "), "| soma", somar(linha));
}
```

```saida
1 2 | soma 3
3 4 | soma 7
5 6 | soma 11
```

## Lendo uma matriz

Primeiro as dimensões, depois uma linha da matriz por linha da entrada.

```gandr
var (l, c) = (leia.inteiro(), leia.inteiro());
var m: inteiro[][] = [];
para i em 0..l {
    m.adicionar(leia.inteiros());
}
escreva(l, "x", c, "->", m);
```

```entrada
2
3
1 2 3
4 5 6
```

```saida
2 x 3 -> [[1, 2, 3], [4, 5, 6]]
```

## Diagonais e transposta

Numa matriz quadrada, a diagonal principal é onde `i == j`. A transposta
troca linhas por colunas: o elemento `[i][j]` vai para `[j][i]`.

```gandr
var m = [
    [1, 2, 3],
    [4, 5, 6],
    [7, 8, 9],
];

var principal = 0;
var secundária = 0;
para i em 0..3 {
    principal += m[i][i];
    secundária += m[i][2 - i];
}
escreva("diagonais:", principal, secundária);

var t = vetor(3, vetor(3, 0));
para i em 0..3 {
    para j em 0..3 {
        t[j][i] = m[i][j];
    }
}
escreva(t);
```

```saida
diagonais: 15 15
[[1, 4, 7], [2, 5, 8], [3, 6, 9]]
```

## Erros comuns

Trocar a ordem dos índices em matriz que não é quadrada sai da grade:

```gandr erro
var m = [[1, 2, 3], [4, 5, 6]];
escreva(m[2][0]);
```

```erro
erro[E3007]: posição 2 fora dos limites: o vetor tem 2 elementos (posições 0 a 1)
 --> programa.gandr:2:9
  |
2 | escreva(m[2][0]);
  |         ^^^^ o erro aconteceu aqui
  |
  = sugestão: a última posição é 1, porque a contagem começa em 0
  = saiba mais: gandr explicar E3007
```
