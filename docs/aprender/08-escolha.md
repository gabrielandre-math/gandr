---
titulo: escolha
parte: Decisões e repetição
resumo: Escolher um caminho pelo valor de uma expressão, com vários valores por caso, intervalos e guardas.
livro: 04-condicionais
---

`escolha` compara um valor com uma lista de casos e roda o primeiro que
combina. É o `switch` de C e Java, sem a necessidade de `break`: cada caso
termina sozinho.

```gandr
var dia = 3;
escolha dia {
    caso 1: escreva("domingo");
    caso 2, 3, 4, 5, 6: escreva("dia de aula");
    caso 7: escreva("sábado");
    padrão: escreva("dia inválido");
}
```

```saida
dia de aula
```

Um caso pode ter várias linhas, entre chaves:

```gandr
var opção = "s";
escolha opção {
    caso "s", "S": {
        escreva("salvando...");
        escreva("pronto");
    }
    caso "n", "N": escreva("nada foi salvo");
    padrão: escreva("responda s ou n");
}
```

```saida
salvando...
pronto
```

## Intervalos e guardas

Um caso pode ser um intervalo (`9..=10` inclui o 10) ou ter uma guarda com
`se`, que dá nome ao valor e testa uma condição.

```gandr
função conceito(nota: inteiro): texto {
    escolha nota {
        caso 9..=10: retorna "A";
        caso 7..=8: retorna "B";
        caso 5..=6: retorna "C";
        caso n se n < 0 ou n > 10: retorna "inválida";
        padrão: retorna "D";
    }
}

escreva(conceito(10), conceito(7), conceito(3), conceito(12));
```

```saida
A B D inválida
```

## Estilo VisuAlg

Sem chaves, os casos ficam em linhas próprias, `outrocaso` faz o papel de
`padrão` e `fimescolha` fecha. Os dois pontos depois do caso são opcionais.

```gandr
var mês = 2;
escolha mês
    caso 12, 1, 2
        escreva("verão");
    caso 3, 4, 5
        escreva("outono");
    caso 6, 7, 8
        escreva("inverno");
    outrocaso
        escreva("primavera");
fimescolha
```

```saida
verão
```

## Erros comuns

Os casos precisam ter o mesmo tipo do valor escolhido:

```gandr erro
var x = 1;
escolha x {
    caso "um": escreva("um");
    padrão: escreva("outro");
}
```

```erro
erro[E2005]: o `escolha` compara inteiro, mas este caso é texto
 --> programa.gandr:3:10
  |
3 |     caso "um": escreva("um");
  |          ^^^^ isto é texto
  |
  = saiba mais: gandr explicar E2005

1 erro encontrado; o programa não foi executado.
```

Sem `padrão`, um valor que nenhum caso cobre não faz nada. O editor mostra
uma dica nesse caso, porque quase sempre é esquecimento.
