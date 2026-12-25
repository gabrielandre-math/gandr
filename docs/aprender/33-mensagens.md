---
titulo: Lendo mensagens de erro
parte: Erros
resumo: As partes de uma mensagem do Gandr, as famílias de códigos, avisos e dicas, e como pedir a explicação longa.
livro: D-mensagens-de-erro
---

O Gandr confere o programa inteiro antes de rodar. Quando acha um problema,
a mensagem tem sempre as mesmas partes, na mesma ordem.

```gandr erro
var idade = 20;
escreva("Ano que vem: " + idade + 1);
```

```erro
erro[E2001]: o operador `+` não funciona entre texto e inteiro
 --> programa.gandr:2:9
  |
2 | escreva("Ano que vem: " + idade + 1);
  |         ^^^^^^^^^^^^^^^   ----- isto é inteiro
  |         |
  |         isto é texto
  |
  = sugestão: para juntar texto com outro valor, use interpolação: "total: ${x}", ou texto(x)
  = saiba mais: gandr explicar E2001

1 erro encontrado; o programa não foi executado.
```

| Parte | No exemplo |
|---|---|
| Gravidade e código | `erro[E2001]`: o mesmo problema tem sempre o mesmo código |
| Título | o que está errado, em uma frase |
| Local | arquivo, linha e coluna: `programa.gandr:2:9` |
| Trecho | a linha, com `^^^` no erro e `---` no que tem relação com ele |
| Sugestão | a correção provável, quando há uma |
| Saiba mais | o comando com a explicação longa |

A correção aqui é a interpolação, que converte o número automaticamente:

```gandr
var idade = 20;
escreva("Ano que vem: ${idade + 1}");
```

```saida
Ano que vem: 21
```

## As famílias de códigos

| Família | Quando aparece | Exemplo |
|---|---|---|
| `E0` léxico | o texto tem algo que o Gandr não reconhece | texto sem aspas de fechamento |
| `E1` sintaxe | as palavras não formam instruções | bloco sem `}` |
| `E2` significado e tipos | as instruções não fazem sentido | nome não definido, tipos que não combinam |
| `E3` execução | o programa rodou e algo deu errado | posição fora do vetor |
| `W0` avisos | roda, mas parece engano | variável nunca usada |
| `D0` dicas | sugestões didáticas | comparar reais com `==` |

Os erros `E0`, `E1` e `E2` impedem o programa de rodar. Os `E3` aparecem
durante a execução e mostram por onde o programa passou. Avisos e dicas não
impedem nada.

## Vários erros de uma vez

Todos aparecem, na ordem do arquivo. Comece sempre pelo primeiro, porque às
vezes ele causa os outros.

```gandr erro
total = 10;
escreva(total);
```

```erro
erro[E2101]: `total` não foi definido
 --> programa.gandr:1:1
  |
1 | total = 10;
  | ^^^^^ nome desconhecido
  |
  = sugestão: para criar a variável, escreva `var total = ...`
  = saiba mais: gandr explicar E2101

erro[E2101]: `total` não foi definido
 --> programa.gandr:2:9
  |
2 | escreva(total);
  |         ^^^^^ nome desconhecido
  |
  = saiba mais: gandr explicar E2101

2 erros encontrados; o programa não foi executado.
```

## Erros de execução

Um `E3` traz a pilha de chamadas: em que função o erro aconteceu e quem a
chamou.

```gandr erro
funcao media(v: real[]): real {
    retorna somar(v) / tamanho(v);
}

funcao relatorio(turmas: real[][]) {
    para cada t em turmas {
        escreva(formatar(media(t), casas: 1));
    }
}

relatorio([[7.0, 8.0], []]);
```

```erro
erro[E3002]: divisão por zero
 --> programa.gandr:2:13
  |
2 |     retorna somar(v) / tamanho(v);
  |             ^^^^^^^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em média (programa.gandr:2:13)
      em relatório (programa.gandr:7:26)
      em principal (programa.gandr:11:1)
  = sugestão: confira se o divisor é diferente de zero antes de dividir
  = saiba mais: gandr explicar E3002
```

## Dicas

Uma dica aparece junto da saída, sem parar o programa. Esta vem de comparar
números reais com `==`:

```texto
dica[D0001]: comparação exata de reais
 --> programa.gandr:2:6
  |
2 | se a == 0.3 { escreva("igual") }
  |      ^^ reais são aproximados
  |
  = explicação: 0.1 + 0.2 == 0.3 dá falso
  = sugestão: compare com tolerância: absoluto(a - b) < 0.000001
```

## A explicação longa

Cada código tem uma explicação com o porquê da regra, um exemplo errado e o
certo. No editor, o botão Explicar no balão do erro mostra o texto. No
terminal:

```texto
$ gandr explicar E3007
E3007: índice fora dos limites

Vetores e textos começam no índice 0 e vão até tamanho - 1. Um vetor de 3
elementos tem os índices 0, 1 e 2.

Errado:
    para i de 0 até v.tamanho() { escreva(v[i]) }

Certo:
    para i de 0 até v.tamanho() - 1 { escreva(v[i]) }
    para cada x em v { escreva(x) }
```

`gandr explicar --todos` lista todos os códigos. Para dúvidas sobre uma
função, `gandr ajuda texto.dividir` mostra a assinatura e exemplos.
