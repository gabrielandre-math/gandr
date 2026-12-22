---
titulo: Operadores e expressões
parte: Primeiros passos
resumo: Contas, divisão inteira e resto, comparações encadeadas e os operadores lógicos e, ou e não.
livro: 02-tipos-e-operadores
---

## Aritméticos

| Operador | Faz | Exemplo | Resultado |
|---|---|---|---|
| `+` `-` `*` | soma, subtração, multiplicação | `7 * 2` | `14` |
| `/` | divisão; entre dois inteiros, inteira | `7 / 2` | `3` |
| `/` | divisão com um lado real | `7.0 / 2` | `3.5` |
| `%` | resto da divisão | `7 % 2` | `1` |
| `**` | potência | `2 ** 10` | `1024` |

```gandr
escreva(10 / 2, 7 / 2, 7.0 / 2, 7 % 2, 2 ** 10);
```

```saida
5 3 3.5 1 1024
```

Como em C# e Java, `/` entre dois inteiros corta a parte fracionária e basta
um lado real para a conta dar real. Para a média de inteiros, converta um
lado: `real(soma) / quantidade`.

`/` e `%` entre inteiros resolvem muitos exercícios de algarismos e de tempo:

```gandr
var segundos = 3725;
var horas = segundos / 3600;
var minutos = (segundos % 3600) / 60;
var resto = segundos % 60;
escreva(horas, "h", minutos, "min", resto, "s");

var n = 4721;
escreva("último algarismo:", n % 10, "sem ele:", n / 10);
```

```saida
1 h 2 min 5 s
último algarismo: 1 sem ele: 472
```

## Precedência

`**` vem antes de `*`, `/` e `%`, que vêm antes de `+` e `-`. Na dúvida,
use parênteses. `**` agrupa da direita para a esquerda, como na matemática.

```gandr
escreva(2 + 3 * 4, (2 + 3) * 4);
escreva(2 ** 3 ** 2, (2 ** 3) ** 2);
escreva(10 - 4 - 3);
```

```saida
14 20
512 64
3
```

## Comparações

`==`, `!=`, `<`, `<=`, `>` e `>=` devolvem `logico`. Textos são comparados
em ordem alfabética, com maiúsculas antes de minúsculas. As comparações podem
ser encadeadas como na matemática: `0 <= nota <= 10` quer dizer
`0 <= nota e nota <= 10`.

```gandr
var nota = 8;
escreva(nota >= 7, nota == 10, nota != 0);
escreva("abacate" < "banana", "Ana" == "ana");
escreva(0 <= nota <= 10);
```

```saida
verdadeiro falso verdadeiro
verdadeiro falso
verdadeiro
```

## Lógicos

`e`, `ou` e `nao` trabalham com `logico`. Os dois primeiros só avaliam o lado
direito quando precisam: em `x != 0 e 10 / x > 2`, a divisão nem acontece
quando `x` é zero.

```gandr
var idade = 20;
var temIngresso = falso;
escreva(idade >= 18 e temIngresso);
escreva(idade >= 18 ou temIngresso);
escreva(nao temIngresso);

var x = 0;
escreva(x != 0 e 10 / x > 2);
```

```saida
falso
verdadeiro
verdadeiro
falso
```

Ano bissexto é o exemplo clássico de expressão lógica composta:

```gandr
para ano em [2024, 1900, 2000] {
    var bissexto = ano % 4 == 0 e ano % 100 != 0 ou ano % 400 == 0;
    escreva(ano, bissexto);
}
```

```saida
2024 verdadeiro
1900 falso
2000 verdadeiro
```

## Erros comuns

Divisão inteira por zero para o programa com uma explicação:

```gandr erro
var a = 10;
var b = 0;
escreva(a / b);
```

```erro
erro[E3002]: divisão por zero
 --> programa.gandr:3:9
  |
3 | escreva(a / b);
  |         ^^^^^ o erro aconteceu aqui
  |
  = sugestão: confira se o divisor é diferente de zero antes de dividir
  = saiba mais: gandr explicar E3002
```

`e` e `ou` não funcionam com números, só com `logico`:

```gandr erro
escreva(1 e 2);
```

```erro
erro[E2011]: `e` liga condições lógicas, mas isto é inteiro
 --> programa.gandr:1:9
  |
1 | escreva(1 e 2);
  |         ^ isto é inteiro
  |
  = explicação: no Gandr, `e` e `ou` sempre produzem verdadeiro ou falso; não devolvem um dos operandos
  = saiba mais: gandr explicar E2011

erro[E2011]: `e` liga condições lógicas, mas isto é inteiro
 --> programa.gandr:1:13
  |
1 | escreva(1 e 2);
  |             ^ isto é inteiro
  |
  = explicação: no Gandr, `e` e `ou` sempre produzem verdadeiro ou falso; não devolvem um dos operandos
  = saiba mais: gandr explicar E2011

2 erros encontrados; o programa não foi executado.
```

Quem vem de C ou Java escreve `&&`, que não existe no gandr.: o certo é `e` (e `ou` no lugar de `||`).

```gandr erro
var a = verdadeiro;
escreva(a && falso)
```

```erro
erro[E1024]: `&&` não existe no Gandr
 --> programa.gandr:2:11
  |
2 | escreva(a && falso)
  |           ^^ use `e`
  |
  = sugestão: em Gandr é a palavra `e`: `x > 0 e x < 10`
  = saiba mais: gandr explicar E1024

1 erro encontrado; o programa não foi executado.
```
