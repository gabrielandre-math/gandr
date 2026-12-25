---
titulo: Tipos de dados
parte: Primeiros passos
resumo: inteiro, real, texto, caractere, lógico e nulo, como saber o tipo de um valor e como converter.
livro: 02-tipos-e-operadores
---

Todo valor tem um tipo, e o tipo diz o que dá para fazer com ele. O Gandr
confere os tipos antes de rodar: se você somar um texto com um número sem
converter, o erro aparece antes de o programa começar.

| Tipo | Exemplos | Para quê |
|---|---|---|
| `inteiro` | `42`, `-7`, `1_000_000` | contagens, índices, anos |
| `real` | `3.5`, `0.1`, `2e3` | medidas, médias, dinheiro aproximado |
| `texto` | `"gandr"`, `'olá'` | nomes, frases, linhas lidas |
| `caractere` | `` `a` ``, `` `7` `` | uma letra só, entre crases |
| `logico` | `verdadeiro`, `falso` | respostas de sim ou não |
| `nulo` | `nulo` | ausência de valor, só em tipos opcionais |

`tipo de` mostra o tipo de qualquer valor:

```gandr
escreva(tipo de 42);
escreva(tipo de 3.5);
escreva(tipo de "Gandr");
escreva(tipo de `a`);
escreva(tipo de verdadeiro);
```

```saida
inteiro
real
texto
caractere
lógico
```

## inteiro e real

`inteiro` guarda números sem parte decimal, com 64 bits (até
`inteiro.maximo`, perto de 9,2 quintilhões). `real` é ponto flutuante de 64
bits, o `double` de C e Java. Uma conta que mistura os dois dá `real`.

```gandr
var preco = 2.5;
var quantidade = 4;
escreva(preco * quantidade, 1 + 2.5);
escreva(inteiro.maximo);
```

```saida
10.0 3.5
9223372036854775807
```

Se a conta passar do limite do `inteiro`, o programa para e explica o erro.
Para números maiores existe `inteiroGrande`, com o
sufixo `g`:

```gandr
escreva(2g ** 100);
```

```saida
1267650600228229401496703205376
```

Como em qualquer linguagem, o `real` arredonda na base 2. Por isso nunca
compare reais com `==` depois de contas:

```gandr
escreva(0.1 + 0.2);
escreva(absoluto((0.1 + 0.2) - 0.3) < 0.000001);
```

```saida
0.30000000000000004
verdadeiro
```

## Conversões

As funções com o nome do tipo convertem. `real` aceita vírgula ou ponto, e
`inteiro` de um real corta a parte decimal.

```gandr
escreva(inteiro("12") + 1);
escreva(real("3,5") * 2);
escreva(texto(42) + "!");
escreva(inteiro(3.9), inteiro(arredondar(3.9)));
```

```saida
13
7.0
42!
3 4
```

Converter um texto que não é número para `inteiro` é um erro de execução
(`ErroDeValor`), que dá para tratar com `tente`. Veja **Exceções**.

## Erros comuns

Guardar um `real` num `inteiro` exige conversão explícita, para ninguém
perder a parte decimal sem perceber:

```gandr erro
var total: inteiro = 7.0 / 2;
escreva(total);
```

```erro
erro[E2003]: tipo incompatível na atribuição
 --> programa.gandr:1:22
  |
1 | var total: inteiro = 7.0 / 2;
  |            -------   ^^^^^^^ este valor é real
  |            |
  |            a variável é inteiro
  |
  = explicação: real não é convertido para inteiro automaticamente, porque perderia a parte fracionária
  = sugestão: para descartar a fração use inteiro(valor); para arredondar use inteiro(arredondar(valor))
  = saiba mais: gandr explicar E2003

1 erro encontrado; o programa não foi executado.
```

Somar texto com número também:

```gandr erro
var idade = 19;
escreva("idade: " + idade);
```

```erro
erro[E2001]: o operador `+` não funciona entre texto e inteiro
 --> programa.gandr:2:9
  |
2 | escreva("idade: " + idade);
  |         ^^^^^^^^^   ----- isto é inteiro
  |         |
  |         isto é texto
  |
  = sugestão: para juntar texto com outro valor, use interpolação: "total: ${x}", ou texto(x)
  = saiba mais: gandr explicar E2001

1 erro encontrado; o programa não foi executado.
```

A saída é converter (`texto(idade)`) ou usar interpolação:
`"idade: ${idade}"`.
