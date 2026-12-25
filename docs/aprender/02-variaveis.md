---
titulo: Variáveis e constantes
parte: Primeiros passos
resumo: var cria uma variável, const cria um valor que não muda, e o tipo pode ser escrito ou deduzido.
livro: 01-variaveis
---

Uma variável é um nome para um valor que o programa guarda. Ela é criada
com `var`, recebe um valor com `=` e pode mudar depois.

```gandr
var nome = "Ana";
var idade = 19;
escreva(nome, "tem", idade, "anos");
idade = idade + 1;
escreva("No ano que vem,", nome, "terá", idade);
```

```saida
Ana tem 19 anos
No ano que vem, Ana terá 20
```

A seta `<-`, comum em pseudocódigo e no VisuAlg, é o mesmo que `=`:

```gandr
var contador <- 0;
contador <- contador + 1;
escreva(contador);
```

```saida
1
```

## Tipo escrito ou deduzido

Quando você escreve `var idade = 19`, o Gandr deduz que `idade` é um
`inteiro`. Também dá para escrever o tipo depois de dois pontos. Isso ajuda
quem lê e faz o compilador recusar um valor de outro tipo:

```gandr
var altura: real = 1.72;
var curso: texto = "Computação";
var matriculado: logico = verdadeiro;
escreva(curso, altura, matriculado);
```

```saida
Computação 1.72 verdadeiro
```

Uma variável com tipo escrito pode ser criada sem valor e receber o valor
depois. Se ela for lida antes disso, vale o padrão do tipo (`0`, `""` ou
`falso`), e o editor mostra uma dica, porque quase sempre isso é um esquecimento.

```gandr
var media: real;
var nota1, nota2 = 7.0, 9.0;
media = (nota1 + nota2) / 2;
escreva("média:", media);
```

```saida
média: 8.0
```

## Atalhos de atribuição

```gandr
var pontos = 10;
pontos += 5;    // pontos = pontos + 5
pontos *= 2;    // pontos = pontos * 2
pontos--;       // pontos = pontos - 1
escreva(pontos);
```

```saida
29
```

`++` e `--` só podem ser usados como instrução: `i++` numa linha funciona, mas
`v[i++]` não.

## Várias variáveis de uma vez

```gandr
var a, b = 1, 2;
escreva(a, b);
a, b = b, a;      // troca os valores sem variável auxiliar
escreva(a, b);
```

```saida
1 2
2 1
```

## Constantes

Um valor que não deve mudar é declarado com `const`. Por costume, o nome vai
em maiúsculas.

```gandr
const PI = 3.14159;
var raio = 2.0;
escreva("Área do círculo:", PI * raio * raio);
```

```saida
Área do círculo: 12.56636
```

## Nomes

Um nome começa com letra ou `_` e pode ter letras, algarismos e `_`. Acentos
valem (`preço`, `acao`). Maiúsculas e minúsculas são diferentes: `nota` e
`Nota` são duas variáveis. O costume é escrever variáveis e funções em
`camelCase` (`notaFinal`) e classes com a primeira letra maiúscula
(`ContaCorrente`).

## Erros comuns

Mudar uma constante é recusado antes de o programa rodar:

```gandr erro
const LIMITE = 100;
LIMITE = 200;
escreva(LIMITE);
```

```erro
erro[E2020]: `LIMITE` não pode receber outro valor
 --> programa.gandr:2:1
  |
1 | const LIMITE = 100;
  |       ------ declarado como constante
2 | LIMITE = 200;
  | ^^^^^^ atribuição aqui
  |
  = saiba mais: gandr explicar E2020

1 erro encontrado; o programa não foi executado.
```

Um valor de outro tipo numa variável com tipo também:

```gandr erro
var idade: inteiro = 19;
idade = "dezenove";
escreva(idade);
```

```erro
erro[E2003]: tipo incompatível na atribuição
 --> programa.gandr:2:9
  |
2 | idade = "dezenove";
  | -----   ^^^^^^^^^^ este valor é texto
  | |
  | isto é inteiro
  |
  = sugestão: para converter texto em número use inteiro(valor)
  = saiba mais: gandr explicar E2003

1 erro encontrado; o programa não foi executado.
```

Usar uma variável com o nome digitado errado traz a sugestão do nome certo:

```gandr erro
var quantidade = 3;
escreva(quantidad * 2);
```

```erro
aviso[W0101]: a variável `quantidade` nunca é usada
 --> programa.gandr:1:5
  |
1 | var quantidade = 3;
  |     ^^^^^^^^^^ declarada aqui
  |
  = sugestão: se for proposital, comece o nome com _
  = saiba mais: gandr explicar W0101

erro[E2101]: `quantidad` não foi definido
 --> programa.gandr:2:9
  |
2 | escreva(quantidad * 2);
  |         ^^^^^^^^^ nome desconhecido
  |
  = sugestão: você quis dizer `quantidade`?
  = saiba mais: gandr explicar E2101

1 erro encontrado; o programa não foi executado.
```

Palavras reservadas, como `se`, `para` e `classe`, não servem de nome:

```gandr erro
var se = 3
```

```erro
erro[E1001]: esperava um nome, mas encontrei `se`
 --> programa.gandr:1:5
  |
1 | var se = 3
  |     ^^ esperava um nome aqui
  |
  = saiba mais: gandr explicar E1001

1 erro encontrado; o programa não foi executado.
```
