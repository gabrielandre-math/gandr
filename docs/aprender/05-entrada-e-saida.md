---
titulo: Ler e escrever
parte: Primeiros passos
resumo: leia para pedir dados, escreva com separador e fim, interpolação e formatação de números.
livro: 03-entrada-e-saida
---

## Lendo do teclado

`leia()` lê uma linha inteira como texto. Para números, use `leia.inteiro()`
e `leia.real()`, que já convertem. Todos aceitam uma mensagem, que aparece
antes da resposta.

```gandr
var nome = leia("Seu nome: ");
var idade = leia.inteiro("Sua idade: ");
escreva();
escreva("Olá,", nome + "!", "Daqui a 10 anos você terá", idade + 10);
```

```entrada
Ana
19
```

```saida
Seu nome: Sua idade:
Olá, Ana! Daqui a 10 anos você terá 29
```

A saída acima mostra as mensagens de `leia` sem as respostas, porque elas
vieram da caixa **Entrada**. No editor, quando o programa pede uma linha, o terminal espera você digitar.
A caixa **Entrada** guarda as respostas para rodar de novo sem digitar tudo.

Para ler vários números de uma linha só, como `7 8.5 9`, use `leia.inteiros()`
ou `leia.reais()`, que devolvem um vetor:

```gandr
var notas = leia.reais();
escreva("quantidade:", tamanho(notas), "soma:", somar(notas));
```

```entrada
7 8.5 9
```

```saida
quantidade: 3 soma: 24.5
```

## Interpolação

Dentro de um texto, `${expressão}` é trocado pelo valor da expressão. É o
jeito mais legível de montar frases.

```gandr
var produto = "caderno";
var preço = 12.5;
escreva("O ${produto} custa R$ ${preço}");
escreva("Dois mais dois é ${2 + 2}");
```

```saida
O caderno custa R$ 12.5
Dois mais dois é 4
```

## Casas decimais e alinhamento

`${x:.2}` mostra `x` com duas casas. A função `formatar` faz o mesmo fora do
texto, e o método `"...".formatar(...)` aceita larguras para montar tabelas:
`{:<10}` alinha à esquerda em 10 colunas e `{:>7.2}` à direita, com duas
casas.

```gandr
var média = 23.0 / 3;
escreva("média: ${média:.2}");
escreva(formatar(média, casas: 1));

escreva("{:<10}{:>8}".formatar("produto", "preço"));
escreva("{:<10}{:>8.2}".formatar("arroz", 23.9));
escreva("{:<10}{:>8.2}".formatar("café", 17.25));
```

```saida
média: 7,67
7,7
produto      preço
arroz        23,90
café         17,25
```

## Respostas inválidas

`leia.inteiro()` não aceita uma resposta que não é número: ele avisa e pede
de novo, até vir um número.

```gandr
var n = leia.inteiro("Um número: ");
escreva();
escreva("o dobro é", n * 2);
```

```entrada
doze
12
```

```saida
Um número: "doze" não é um número inteiro. Tente de novo.
Um número:
o dobro é 24
```

## Erros comuns

Quando a entrada acaba antes de o programa terminar de ler, a execução para
com um erro. Nos exercícios com correção automática, confira se o programa
lê exatamente o que o enunciado manda, nem mais, nem menos.

```gandr erro
var a = leia.inteiro();
var b = leia.inteiro();
escreva(a + b);
```

```entrada
5
```

```erro
erro[E3030]: a entrada acabou: o programa pediu um valor, mas não há mais nada para ler
 --> programa.gandr:2:9
  |
2 | var b = leia.inteiro();
  |         ^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = sugestão: se estiver rodando com entrada de arquivo, confira se ele tem uma linha para cada leitura
  = saiba mais: gandr explicar E3030
```
