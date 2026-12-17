---
titulo: sustar e continua
parte: Decisões e repetição
resumo: Sair de um laço antes da hora, pular uma volta e sair de dois laços de uma vez com rótulos.
livro: 05-lacos
---

`sustar` sai do laço na hora. `continua` pula o resto da volta atual e vai
para a próxima. Valem em todos os laços.

```gandr
// o primeiro múltiplo de 7 maior que 50
var n = 51;
enquanto verdadeiro {
    se n % 7 == 0 {
        sustar;
    }
    n += 1;
}
escreva(n);

// de 1 a 10, sem os múltiplos de 3
para i de 1 até 10 {
    se i % 3 == 0 {
        continua;
    }
    escreva(i, fim: " ");
}
escreva();
```

```saida
56
1 2 4 5 7 8 10
```

## Rótulos

Um `sustar` sozinho sai só do laço mais de dentro. Para sair dos dois, dê um
nome ao laço de fora e use `sustar nome`:

```gandr
externo: para i de 1 até 9 {
    para j de 1 até 9 {
        se i * j == 42 {
            escreva("achei:", i, "x", j);
            sustar externo;
        }
    }
}
```

```saida
achei: 6 x 7
```

## Quando usar

Um laço com `sustar` no meio às vezes fica mais claro com a condição no
próprio laço. Compare: `enquanto n % 7 != 0 { n += 1 }` faz o mesmo que o
primeiro exemplo em uma linha. Use `sustar` quando a saída depende de algo
que só se sabe no meio da volta, como achar um item numa busca.

## Erros comuns

`sustar` fora de um laço não tem de onde sair:

```gandr erro
var x = 3;
se x > 2 {
    sustar;
}
```

```erro
erro[E1006]: `sustar` fora de um laço
 --> programa.gandr:3:5
  |
3 |     sustar;
  |     ^^^^^^ não há laço para interromper
  |
  = saiba mais: gandr explicar E1006

1 erro encontrado; o programa não foi executado.
```

Quem vem de outras linguagens escreve `break`. O gandr. aponta a palavra
certa:

```gandr erro
para i de 1 até 3 {
    break;
}
```

```erro
erro[E2101]: `break` não foi definido
 --> programa.gandr:2:5
  |
2 |     break;
  |     ^^^^^ nome desconhecido
  |
  = sugestão: em Gandr o laço é interrompido com `sustar`
  = saiba mais: gandr explicar E2101

1 erro encontrado; o programa não foi executado.
```
