---
titulo: Vetores
parte: Coleções
resumo: Guardar muitos valores numa variável, acessar por posição, percorrer, usar os métodos prontos e entender que vetores são referências.
livro: 07-vetores
---

Um vetor guarda uma sequência de valores, acessados pela posição. A primeira
posição é 0 e a última é `tamanho(v) - 1`.

```gandr
var notas = [7.5, 9.0, 6.0, 8.5];
escreva(notas[0], notas[3]);
escreva("quantidade:", tamanho(notas));

notas[2] = 6.5;
escreva(notas);
```

```saida
7.5 8.5
quantidade: 4
[7.5, 9.0, 6.5, 8.5]
```

`desenhar` mostra o vetor como caixas com as posições embaixo. Vale usar
sempre que bater a dúvida sobre o que tem dentro.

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

## Criando vetores

O tipo de um vetor de inteiros é `inteiro[]`. Um vetor vazio precisa do tipo
escrito, porque não há elemento de onde deduzir. `vetor(n, valor)` cria um
vetor com `n` posições iguais.

```gandr
var nomes: texto[] = [];
nomes.adicionar("Ana");
nomes.adicionar("Bia");

var contagem = vetor(5, 0);
contagem[2] += 1;

escreva(nomes, contagem);
```

```saida
["Ana", "Bia"] [0, 0, 1, 0, 0]
```

## Percorrendo

Quando só os valores interessam, `para cada`. Quando a posição também
importa, percorra os índices ou use `enumerar`.

```gandr
var temperaturas = [22.5, 25.0, 19.5, 28.0];

var soma = 0.0;
para cada t em temperaturas {
    soma += t;
}
escreva("média:", soma / tamanho(temperaturas));

var posMaior = 0;
para i em 1..tamanho(temperaturas) {
    se temperaturas[i] > temperaturas[posMaior] {
        posMaior = i;
    }
}
escreva("mais quente na posição", posMaior);

para cada (i, t) em temperaturas.enumerar() {
    escreva("dia", i + 1, "->", t);
}
```

```saida
média: 23.75
mais quente na posição 3
dia 1 -> 22.5
dia 2 -> 25.0
dia 3 -> 19.5
dia 4 -> 28.0
```

## Lendo um vetor

O formato mais comum de exercício: a quantidade numa linha e depois os
valores. Ou todos os valores numa linha só, com `leia.inteiros()`.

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

## Métodos

| Método | O que faz |
|---|---|
| `v.adicionar(x)` | acrescenta no fim |
| `v.inserir(i, x)` | insere na posição `i` |
| `v.remover(i)` | remove a posição `i` e devolve o valor |
| `v.removerUltimo()` | remove e devolve o último |
| `v.inclui(x)` | diz se `x` está no vetor |
| `v.indice(x)` | posição da primeira ocorrência, ou `nulo` |
| `v.contar(x)` | quantas vezes `x` aparece |
| `v.fatiar(i, j)` | vetor novo com as posições de `i` a `j - 1` |
| `v.ordenar()`, `v.inverter()` | mudam o próprio vetor |
| `v.juntar(sep)` | texto com os elementos separados por `sep` |
| `v.minimo()`, `v.maximo()`, `v.media()` | estatísticas simples |

```gandr
var v = [3, 1, 4, 1, 5, 9, 2, 6];
escreva(v.inclui(9), v.indice(4), v.contar(1));
escreva(v.fatiar(2, 5), v.minimo(), v.maximo(), somar(v));

v.inserir(0, 100);
var removido = v.remover(1);
escreva(v, "removido:", removido);

escreva(ordenado(v));
escreva(v);
```

```saida
verdadeiro 2 2
[4, 1, 5] 1 9 31
[100, 1, 4, 1, 5, 9, 2, 6] removido: 3
[1, 1, 2, 4, 5, 6, 9, 100]
[100, 1, 4, 1, 5, 9, 2, 6]
```

`ordenado(v)` devolve um vetor novo e deixa `v` como estava. `v.ordenar()`
muda o próprio `v`.

## Vetores são referências

Um número é copiado quando vai para outra variável. Um vetor não: as duas
variáveis passam a apontar para o mesmo vetor, guardado no montão. Mudar por
uma muda o que a outra vê, e o mesmo vale ao passar o vetor para uma função.

```gandr diagrama=memoria
var a = [1, 2, 3];
var b = a;
b[0] = 99;
escreva(a, b);
```

```saida
[99, 2, 3] [99, 2, 3]
```

Para ter um vetor independente, copie com `v.copiar()`.

```gandr diagrama=memoria
var original = [1, 2, 3];
var copia = original.copiar();
copia[0] = 99;
escreva(original, copia);
```

```saida
[1, 2, 3] [99, 2, 3]
```

Uma função que recebe um vetor pode mudá-lo de verdade:

```gandr
funcao dobrarTodos(v: inteiro[]) {
    para i em 0..tamanho(v) {
        v[i] *= 2;
    }
}

var numeros = [1, 2, 3];
dobrarTodos(numeros);
escreva(numeros);
```

```saida
[2, 4, 6]
```

## Erros comuns

A última posição é `tamanho - 1`. Pedir a posição seguinte para o programa e
a mensagem diz quais posições existem.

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

Um vetor guarda valores de um tipo só. Misturar é recusado antes de rodar:

```gandr erro
var idades = [19, 22];
idades.adicionar("vinte");
```

```erro
erro[E2002]: o parâmetro `itens` de `vetor.adicionar` espera inteiro, mas recebeu texto
 --> programa.gandr:2:18
  |
2 | idades.adicionar("vinte");
  |                  ^^^^^^^ isto é texto
  |
  = sugestão: para converter texto em número use inteiro(valor)
  = saiba mais: gandr explicar E2002

1 erro encontrado; o programa não foi executado.
```
