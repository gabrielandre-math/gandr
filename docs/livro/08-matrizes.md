# Capítulo 8. Matrizes

> **Objetivos.** Representar tabelas com vetores de vetores; criar, ler,
> percorrer e desenhar matrizes; e resolver problemas clássicos com elas:
> somas por linha e coluna, diagonais, transposta e produto de matrizes.

## 8.1 Vetores de vetores

Uma **matriz** é uma tabela com linhas e colunas. No Gandr ela é um vetor
cujos elementos são vetores, todos do mesmo tamanho: cada vetor interno é uma
linha. O elemento da linha `i`, coluna `j`, é `m[i][j]`, com as duas
contagens começando em 0.

```gandr
var m = [
    [1, 2, 3],
    [4, 5, 6],
];
escreva(m);
escreva(m[1][2], m[0][0]);
escreva("linhas:", tamanho(m), "colunas:", tamanho(m[0]));
desenhar(m);
```

```saida
[[1, 2, 3], [4, 5, 6]]
6 1
linhas: 2 colunas: 3
    0   1   2
  ┌───┬───┬───┐
0 │ 1 │ 2 │ 3 │
  ├───┼───┼───┤
1 │ 4 │ 5 │ 6 │
  └───┴───┴───┘
```

O tipo de uma matriz de inteiros é `inteiro[][]`.

## 8.2 Criando uma matriz

Para criar uma matriz de `l` linhas e `c` colunas cheia de zeros, crie cada
linha separadamente. A compreensão de lista faz isso numa linha:

```gandr
var l, c = 3, 4;
var zeros = [vetor(c, 0) para cada i em 0..l];
zeros[1][2] = 7;
desenhar(zeros);
```

```saida
    0   1   2   3
  ┌───┬───┬───┬───┐
0 │ 0 │ 0 │ 0 │ 0 │
  ├───┼───┼───┼───┤
1 │ 0 │ 0 │ 7 │ 0 │
  ├───┼───┼───┼───┤
2 │ 0 │ 0 │ 0 │ 0 │
  └───┴───┴───┴───┘
```

`vetor(l, vetor(c, 0))` também funciona: `vetor` copia o valor inicial para
cada posição, então as linhas são independentes. Em Python, o parecido
`[[0] * c] * l` cria `l` referências para **a mesma** linha, e mudar uma muda
todas, um erro clássico que vale conhecer se você for traduzir programas
(apêndice G).

```gandr
var tabela = vetor(2, vetor(3, 0));
tabela[0][0] = 9;
escreva(tabela);
```

```saida
[[9, 0, 0], [0, 0, 0]]
```

## 8.3 Percorrendo

Dois laços aninhados: o de fora percorre as linhas, o de dentro as colunas.

```gandr
var m = [[3, 8, 1], [6, 2, 9], [4, 7, 5]];
para i em 0..tamanho(m) {
    var somaLinha = 0;
    para j em 0..tamanho(m[i]) {
        somaLinha += m[i][j];
    }
    escreva("linha", i, "soma", somaLinha);
}
para j em 0..tamanho(m[0]) {
    var somaColuna = 0;
    para i em 0..tamanho(m) {
        somaColuna += m[i][j];
    }
    escreva("coluna", j, "soma", somaColuna);
}
```

```saida
linha 0 soma 12
linha 1 soma 17
linha 2 soma 16
coluna 0 soma 13
coluna 1 soma 17
coluna 2 soma 15
```

Para mostrar a matriz como tabela, escreva cada linha com os valores
alinhados:

```gandr
var m = [[1, 20, 3], [400, 5, 60]];
para cada linha em m {
    para cada x em linha {
        escreva("{:>5}".formatar(x), fim: "");
    }
    escreva();
}
```

```saida
    1   20    3
  400    5   60
```

## 8.4 Lendo uma matriz

O formato mais comum: a primeira linha diz as dimensões, e cada linha
seguinte traz uma linha da matriz.

```gandr
var dimensoes = leia.inteiros();
var linhas = dimensoes[0];
var m: inteiro[][] = [];
para i de 1 ate linhas {
    m.adicionar(leia.inteiros());
}
desenhar(m);
```

```entrada
2 3
1 2 3
4 5 6
```

```saida
    0   1   2
  ┌───┬───┬───┐
0 │ 1 │ 2 │ 3 │
  ├───┼───┼───┤
1 │ 4 │ 5 │ 6 │
  └───┴───┴───┘
```

## 8.5 Matrizes quadradas e diagonais

Numa matriz quadrada `n × n`, a **diagonal principal** tem os elementos em que
a linha é igual à coluna (`m[i][i]`), e a **secundária** aqueles em que
`i + j == n - 1`.

```gandr
var m = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
var n = tamanho(m);
var principal, secundaria = 0, 0;
para i em 0..n {
    principal += m[i][i];
    secundaria += m[i][n - 1 - i];
}
escreva("principal:", principal, "secundária:", secundaria);
```

```saida
principal: 15 secundária: 15
```

## 8.6 Transposta e produto

A **transposta** troca linhas por colunas: o elemento `(i, j)` vai para
`(j, i)`.

```gandr
funcao transposta(m: inteiro[][]): inteiro[][] {
    var linhas, colunas = tamanho(m), tamanho(m[0]);
    var t = [vetor(linhas, 0) para cada j em 0..colunas];
    para i em 0..linhas {
        para j em 0..colunas {
            t[j][i] = m[i][j];
        }
    }
    retorna t;
}

desenhar(transposta([[1, 2, 3], [4, 5, 6]]));
```

```saida
    0   1
  ┌───┬───┐
0 │ 1 │ 4 │
  ├───┼───┤
1 │ 2 │ 5 │
  ├───┼───┤
2 │ 3 │ 6 │
  └───┴───┘
```

O **produto** de uma matriz `a` (`l × k`) por `b` (`k × c`) é a matriz
`l × c` em que cada elemento é a soma dos produtos da linha de `a` pela
coluna de `b`. São três laços aninhados, então o custo cresce com o cubo do
tamanho (capítulo 13):

```gandr
funcao produto(a: inteiro[][], b: inteiro[][]): inteiro[][] {
    var l, k, c = tamanho(a), tamanho(b), tamanho(b[0]);
    var r = [vetor(c, 0) para cada i em 0..l];
    para i em 0..l {
        para j em 0..c {
            para x em 0..k {
                r[i][j] += a[i][x] * b[x][j];
            }
        }
    }
    retorna r;
}

escreva(produto([[1, 2], [3, 4]], [[5, 6], [7, 8]]));
```

```saida
[[19, 22], [43, 50]]
```

## Exercícios resolvidos

**R8.1** Leia uma matriz 3 × 3 e diga se ela é simétrica (igual à sua
transposta).

```gandr
var m: inteiro[][] = [];
para i de 1 ate 3 {
    m.adicionar(leia.inteiros());
}
var simetrica = verdadeiro;
para i em 0..3 {
    para j em 0..3 {
        se m[i][j] != m[j][i] {
            simetrica = falso;
        }
    }
}
escreva(se simetrica { "simétrica" } senao { "não simétrica" });
```

```entrada
1 7 3
7 4 5
3 5 6
```

```saida
simétrica
```

**R8.2** Mostre o triângulo de Pascal com 6 linhas, guardando cada linha
numa matriz.

```gandr
var pascal: inteiro[][] = [];
para i em 0..6 {
    var linha = vetor(i + 1, 1);
    para j em 1..i {
        linha[j] = pascal[i - 1][j - 1] + pascal[i - 1][j];
    }
    pascal.adicionar(linha);
}
para cada linha em pascal {
    escreva(linha.juntar(" "));
}
```

```saida
1
1 1
1 2 1
1 3 3 1
1 4 6 4 1
1 5 10 10 5 1
```

**R8.3** Num tabuleiro de jogo da velha, diga se o jogador `X` venceu
numa linha, coluna ou diagonal.

```gandr
var t = [
    ["X", "O", "X"],
    ["O", "X", "O"],
    ["O", "X", "X"],
];
var venceu = falso;
para i em 0..3 {
    se t[i][0] == "X" e t[i][1] == "X" e t[i][2] == "X" {
        venceu = verdadeiro;
    }
    se t[0][i] == "X" e t[1][i] == "X" e t[2][i] == "X" {
        venceu = verdadeiro;
    }
}
se t[0][0] == "X" e t[1][1] == "X" e t[2][2] == "X" {
    venceu = verdadeiro;
}
se t[0][2] == "X" e t[1][1] == "X" e t[2][0] == "X" {
    venceu = verdadeiro;
}
escreva("X venceu?", venceu);
```

```saida
X venceu? verdadeiro
```

## Exercícios propostos

1. Leia uma matriz e mostre o maior elemento e sua posição.
2. Some duas matrizes do mesmo tamanho.
3. Diga se uma matriz quadrada é a identidade.
4. Mostre a matriz girada 90 graus no sentido horário.
5. Leia as notas de 4 alunos em 3 provas e mostre a média de cada aluno e de
   cada prova.

Exercícios com correção automática: `exercicios/algoritmos2/08_matrizes`.

## Resumo

- Uma matriz é um vetor de linhas; `m[i][j]` é a linha `i`, coluna `j`.
- Crie linhas independentes: `[vetor(c, 0) para cada i em 0..l]`.
- Laços aninhados percorrem linhas e colunas; `desenhar(m)` mostra a tabela.
- Diagonal principal: `m[i][i]`; secundária: `m[i][n - 1 - i]`.
