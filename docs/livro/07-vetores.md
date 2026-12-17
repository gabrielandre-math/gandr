# Capítulo 7. Vetores

> **Objetivos.** Guardar muitos valores numa só variável; acessar, percorrer,
> acrescentar e remover elementos; usar os métodos prontos dos vetores;
> entender que vetores são passados por referência; e desenhar um vetor para
> ver o que está acontecendo.

## 7.1 Muitos valores, um nome

Para guardar as notas de 40 alunos, 40 variáveis não dão. Um **vetor** é uma
sequência de valores do mesmo tipo, guardados lado a lado e acessados pela
**posição** (ou **índice**), que começa em 0:

```gandr
var notas = [7.5, 9.0, 6.0, 8.5];
escreva(notas);
escreva(notas[0], notas[3]);
escreva("quantidade:", tamanho(notas));
notas[2] = 6.5;
escreva(notas);
```

```saida
[7.5, 9.0, 6.0, 8.5]
7.5 8.5
quantidade: 4
[7.5, 9.0, 6.5, 8.5]
```

`desenhar` mostra o vetor como uma fileira de caixas com as posições
embaixo. Use-o sempre que estiver em dúvida sobre o conteúdo de um vetor:

```gandr
var v = [3, 1, 4, 1, 5];
desenhar(v);
```

```saida
┌───┬───┬───┬───┬───┐
│ 3 │ 1 │ 4 │ 1 │ 5 │
└───┴───┴───┴───┴───┘
  0   1   2   3   4
```

O tipo de um vetor de inteiros se escreve `inteiro[]`. Um vetor vazio
precisa do tipo escrito, porque o Gandr não tem como deduzi-lo:

```gandr
var nomes: texto[] = [];
nomes.adicionar("Ana");
nomes.adicionar("Bia", "Caio");
escreva(nomes, tamanho(nomes));
```

```saida
["Ana", "Bia", "Caio"] 3
```

Para criar um vetor com `n` posições iguais, use `vetor(n, valor)`:

```gandr
var contagem = vetor(5, 0);
contagem[2] += 1;
escreva(contagem);
```

```saida
[0, 0, 1, 0, 0]
```

## 7.2 Fora dos limites

A última posição de um vetor de `n` elementos é `n - 1`. Acessar além disso é
o erro mais comum com vetores, e o Gandr para e explica, em vez de ler lixo da
memória como C faria:

```gandr erro
var v = [10, 20, 30];
escreva(v[3]);
```

```erro
erro[E3007]: posição 3 fora dos limites: o vetor tem 3 elementos (posições 0 a 2)
 --> programa.gandr:2:9
  |
2 | escreva(v[3]);
  |         ^^^^ o erro aconteceu aqui
  |
  = sugestão: a última posição é 2, porque a contagem começa em 0
  = saiba mais: gandr explicar E3007
```

## 7.3 Percorrendo um vetor

Há duas formas. Quando só os valores interessam, `para cada`:

```gandr
var temperaturas = [22.5, 25.0, 19.5, 28.0];
var soma = 0.0;
para cada t em temperaturas {
    soma += t;
}
escreva("média:", soma / tamanho(temperaturas));
```

```saida
média: 23.75
```

Quando a posição também importa, percorra os índices de `0` até
`tamanho - 1` com um intervalo:

```gandr
var v = [4, 8, 15, 16, 23, 42];
var posMaior = 0;
para i em 1..tamanho(v) {
    se v[i] > v[posMaior] {
        posMaior = i;
    }
}
escreva("maior:", v[posMaior], "na posição", posMaior);
```

```saida
maior: 42 na posição 5
```

`enumerar` dá as duas coisas de uma vez, como pares (posição, valor):

```gandr
var frutas = ["maçã", "banana", "uva"];
para cada (i, fruta) em frutas.enumerar() {
    escreva(i + 1, fruta);
}
```

```saida
1 maçã
2 banana
3 uva
```

## 7.4 Lendo um vetor

O padrão mais comum em exercícios: ler a quantidade e depois os valores, um
por linha. Ou, com `leia.inteiros()`, todos de uma linha.

```gandr
var n = leia.inteiro();
var valores: inteiro[] = [];
para i de 1 ate n {
    valores.adicionar(leia.inteiro());
}
escreva("lidos:", valores);
var outros = leia.inteiros();
escreva("da mesma linha:", outros);
```

```entrada
3
10
20
30
5 6 7
```

```saida
lidos: [10, 20, 30]
da mesma linha: [5, 6, 7]
```

## 7.5 Métodos dos vetores

Vetores trazem muitas operações prontas. As mais usadas:

| Método | O que faz |
|---|---|
| `v.adicionar(x)` | acrescenta no fim |
| `v.inserir(i, x)` | insere na posição `i` |
| `v.remover(i)` | remove a posição `i` e devolve o valor |
| `v.removerUltimo()` | remove e devolve o último |
| `v.inclui(x)` | diz se `x` está no vetor |
| `v.indice(x)` | posição da primeira ocorrência (ou nulo) |
| `v.contar(x)` | quantas vezes `x` aparece |
| `v.fatiar(i, j)` | novo vetor com as posições de `i` a `j - 1` |
| `v.ordenar()` | ordena o próprio vetor |
| `v.inverter()` | inverte o próprio vetor |
| `v.juntar(sep)` | texto com os elementos separados por `sep` |
| `v.primeiro()`, `v.ultimo()` | o primeiro e o último |
| `v.minimo()`, `v.maximo()`, `v.media()` | estatísticas simples |

```gandr
var v = [3, 1, 4, 1, 5, 9, 2, 6];
escreva(v.inclui(9), v.indice(4), v.contar(1));
escreva(v.fatiar(2, 5), v.primeiro(), v.ultimo());
escreva(v.minimo(), v.maximo(), v.media(), somar(v));
v.inserir(0, 100);
var removido = v.remover(1);
escreva(v, "removido:", removido);
escreva(v.juntar(" - "));
escreva(ordenado(v), v);
v.ordenar();
escreva(v);
```

```saida
verdadeiro 2 2
[4, 1, 5] 3 6
1 9 3.875 31
[100, 1, 4, 1, 5, 9, 2, 6] removido: 3
100 - 1 - 4 - 1 - 5 - 9 - 2 - 6
[1, 1, 2, 4, 5, 6, 9, 100] [100, 1, 4, 1, 5, 9, 2, 6]
[1, 1, 2, 4, 5, 6, 9, 100]
```

Repare na diferença entre `ordenado(v)`, que devolve um vetor novo e deixa
`v` como estava, e `v.ordenar()`, que muda o próprio `v`. O capítulo 12
mostra como a ordenação funciona por dentro, e nos exercícios desse capítulo
o professor costuma proibir `ordenar`.

## 7.6 Vetores são passados por referência

Diferente de números e textos, um vetor não é copiado quando é atribuído a
outra variável ou passado a uma função: as duas variáveis passam a apontar
para o **mesmo** vetor.

```gandr
var a = [1, 2, 3];
var b = a;
b[0] = 99;
escreva(a, b);

funcao dobrarTodos(v: inteiro[]) {
    para i em 0..tamanho(v) {
        v[i] *= 2;
    }
}

dobrarTodos(a);
escreva(a);
```

```saida
[99, 2, 3] [99, 2, 3]
[198, 4, 6]
```

Quando é preciso uma cópia independente, use `v.copiar()` (ou `clonar(v)`,
que copia também o que estiver dentro):

```gandr
var original = [1, 2, 3];
var copia = original.copiar();
copia[0] = 99;
escreva(original, copia);
```

```saida
[1, 2, 3] [99, 2, 3]
```

`memoria()` mostra a situação por dentro: as duas variáveis com uma seta para
o mesmo objeto.

```gandr
var a = [1, 2];
var b = a;
memoria();
```

```saida
Pilha
  programa principal
    (sem variáveis)
Globais
  a = → #1
  b = → #1
Montão
  #1 vetor [1, 2]
```

## 7.7 Compreensões

Uma **compreensão de lista** cria um vetor a partir de outro, numa linha:
"os quadrados de n, para cada n de 1 a 5", "os pares de v".

```gandr
var quadrados = [n * n para cada n em 1..=5];
var v = [7, 2, 9, 4, 6];
var pares = [x para cada x em v se x % 2 == 0];
escreva(quadrados, pares);
```

```saida
[1, 4, 9, 16, 25] [2, 4, 6]
```

## Exercícios resolvidos

**R7.1** Leia 5 números e mostre os que estão acima da média.

```gandr
var v = leia.reais();
var media = v.media();
escreva("média:", media);
para cada x em v {
    se x > media {
        escreva(x);
    }
}
```

```entrada
4 8 15 16 23
```

```saida
média: 13.2
15.0
16.0
23.0
```

**R7.2** Inverta um vetor sem usar `inverter`, trocando o primeiro com o
último, o segundo com o penúltimo e assim por diante.

```gandr
var v = [1, 2, 3, 4, 5, 6];
var i = 0;
var j = tamanho(v) - 1;
enquanto i < j {
    v[i], v[j] = v[j], v[i];
    i += 1;
    j -= 1;
}
escreva(v);
```

```saida
[6, 5, 4, 3, 2, 1]
```

**R7.3** Conte quantas vezes cada face de um dado saiu, usando um vetor de
contadores indexado pela face.

```gandr
var lancamentos = [3, 6, 1, 3, 3, 5, 6, 2, 3, 1];
var contagem = vetor(7, 0);
para cada face em lancamentos {
    contagem[face] += 1;
}
para face de 1 ate 6 {
    escreva(face, ":", "*".repetir(contagem[face]));
}
```

```saida
1 : **
2 : *
3 : ****
4 :
5 : *
6 : **
```

## Exercícios propostos

1. Leia 10 inteiros e mostre-os na ordem inversa da leitura.
2. Leia um vetor e diga se ele está em ordem crescente.
3. Remova os elementos repetidos de um vetor, mantendo a primeira ocorrência.
4. Leia dois vetores do mesmo tamanho e mostre o produto escalar.
5. Gire um vetor uma posição para a direita (o último vira o primeiro).
6. Junte dois vetores ordenados num terceiro, também ordenado, sem usar
   `ordenar`.

Exercícios com correção automática: `exercicios/algoritmos2/07_vetores`.

## Resumo

- `[a, b, c]` cria um vetor; `v[i]` acessa a posição `i`, que vai de 0 a
  `tamanho(v) - 1`.
- `para cada x em v` percorre os valores; `para i em 0..tamanho(v)`, as
  posições; `v.enumerar()`, os dois.
- Vetores têm métodos prontos: `adicionar`, `remover`, `inclui`, `fatiar`,
  `ordenar` e muitos outros.
- Atribuir ou passar um vetor não copia: as variáveis compartilham o mesmo
  vetor. Use `copiar()` para ter uma cópia.
- `desenhar(v)` e `memoria()` mostram o que está acontecendo.
