---
titulo: enquanto, repita e fazer
parte: Decisões e repetição
resumo: Laços que repetem enquanto uma condição vale, com o teste no começo ou no fim, com chaves ou com faça ... fimenquanto.
livro: 05-lacos
---

## enquanto

O `enquanto` testa a condição antes de cada volta. Se ela começar falsa, o
corpo não roda nenhuma vez.

```gandr diagrama=fluxo
var i = 1;
enquanto i <= 5 {
    escreva("volta", i);
    i += 1;
}
escreva("depois do laço, i vale", i);
```

```saida
volta 1
volta 2
volta 3
volta 4
volta 5
depois do laço, i vale 6
```

Toda volta precisa mudar alguma coisa que a condição testa. Sem o `i += 1`,
o laço acima nunca terminaria.

## Estilo enquanto ... faça ... fimenquanto

Com palavras, `faca` abre o corpo e `fimenquanto` fecha. `faca` sem cedilha
também vale.

```gandr
var n = 37;
var passos = 0;
enquanto n != 1 faca
    se n % 2 == 0 {
        n = n / 2;
    } senao {
        n = 3 * n + 1;
    }
    passos += 1;
fimenquanto
escreva("Collatz de 37 chega a 1 em", passos, "passos");
```

```saida
Collatz de 37 chega a 1 em 21 passos
```

## Lendo até um valor de parada

Um uso comum: ler valores até aparecer um que avisa o fim, como `-1`.

```gandr
var soma = 0.0;
var quantidade = 0;
var nota = leia.real();
enquanto nota >= 0 {
    soma += nota;
    quantidade += 1;
    nota = leia.real();
}
se quantidade > 0 {
    escreva("média de", quantidade, "notas:", formatar(soma / quantidade, casas: 2));
} senao {
    escreva("nenhuma nota");
}
```

```entrada
7.5
9
6
-1
```

```saida
média de 3 notas: 7,50
```

## repita ... até

O `repita` roda o corpo primeiro e testa depois, então roda pelo menos uma
vez. Ele **para** quando a condição fica verdadeira, o contrário do
`enquanto`.

```gandr
var segredo = 7;
var tentativas = 0;
var palpite = 0;
repita
    palpite = leia.inteiro();
    tentativas += 1;
ate palpite == segredo;
escreva("acertou em", tentativas, "tentativas");
```

```entrada
3
9
7
```

```saida
acertou em 3 tentativas
```

A mesma ideia com chaves: `repita { ... } ate condicao`.

## fazer ... enquanto

`fazer { } enquanto condicao` também testa no fim, mas continua **enquanto**
a condição vale. É o `do while` de C e Java. Serve bem para validar uma
resposta:

```gandr
var idade = 0;
fazer {
    idade = leia.inteiro("Idade (0 a 120): ");
    escreva();
} enquanto idade < 0 ou idade > 120;
escreva("idade aceita:", idade);
```

```entrada
150
-3
42
```

```saida
Idade (0 a 120):
Idade (0 a 120):
Idade (0 a 120):
idade aceita: 42
```

## Qual escolher

| Laço | Testa | Roda no mínimo | Para quando |
|---|---|---|---|
| `enquanto` | antes | 0 vezes | a condição fica falsa |
| `repita ... ate` | depois | 1 vez | a condição fica verdadeira |
| `fazer ... enquanto` | depois | 1 vez | a condição fica falsa |
| `para` | antes | 0 vezes | acabam os valores |

Quando você sabe quantas voltas são, prefira o `para`.

## Erros comuns

Um laço que não muda a variável da condição não termina. O editor não corta o
programa: o botão **Parar** interrompe a execução. No modo prova, um limite
de passos para o laço com uma mensagem.

Misturar as palavras de fechamento é apontado com a palavra que faltou:

```gandr erro
var i = 0;
enquanto i < 3 faca
    i += 1;
fimpara
```

```erro
erro[E1002]: esperava `fimenquanto`, mas encontrei `fimpara`
 --> programa.gandr:4:1
  |
2 | enquanto i < 3 faca
  | -------- `enquanto` aberto aqui
...
4 | fimpara
  | ^^^^^^^ o `enquanto` fecha com `fimenquanto`
  |
  = sugestão: troque `fimpara` por `fimenquanto`
  = saiba mais: gandr explicar E1002

1 erro encontrado; o programa não foi executado.
```
