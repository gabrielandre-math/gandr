---
titulo: Primeiro programa
parte: Primeiros passos
resumo: Como um programa em gandr. é escrito e rodado, o que o escreva faz e como deixar comentários.
livro: 01-variaveis
---

Um programa em gandr. é um arquivo de texto com a extensão `.gandr`. As
instruções rodam de cima para baixo. Não existe função `principal`: o
arquivo já é o programa. Cada instrução termina com `;`, como em C# e
Java. Se faltar, o editor sublinha o lugar e a lâmpada (`Alt Enter`) põe o
`;` para você.

```gandr
escreva("Olá, mundo!");
```

```saida
Olá, mundo!
```

Para rodar, aperte **Executar** no editor (ou `Ctrl Enter`). No terminal, o
mesmo arquivo roda com `gandr executar ola.gandr`.

## Escrevendo vários valores

O `escreva` aceita quantos valores você quiser, separados por vírgula. Ele
põe um espaço entre eles e pula de linha no fim.

```gandr
escreva("Hoje é dia", 16, "de dezembro");
escreva(2 + 3, "é a soma de", 2, "e", 3);
escreva();
escreva("a linha de cima ficou em branco");
```

```saida
Hoje é dia 16 de dezembro
5 é a soma de 2 e 3

a linha de cima ficou em branco
```

Dois parâmetros nomeados mudam esse comportamento: `separador` troca o espaço
e `fim` troca a quebra de linha.

```gandr
escreva("10", "12", "2026", separador: "/");
escreva("carregando", fim: "");
escreva("...");
```

```saida
10/12/2026
carregando...
```

## Quebra de linha

O `escreva` já quebra a linha no fim. Dentro do texto, `\n` quebra onde você
quiser e `\t` avança uma tabulação, como em C, Java e Python.

```gandr
escreva("bom\ndia");
escreva("nome\tnota");
escreva("Ana\t9.5");
```

```saida
bom
dia
nome	nota
Ana	9.5
```

No VisuAlg, `escreva` fica na mesma linha e `escreval` quebra. No Gandr o
`escreval` é o próprio `escreva`, e para ficar na mesma linha se usa
`fim: ""`.

## Comentários

Comentários são ignorados pelo programa e servem para quem lê o código.
`//` comenta até o fim da linha; `/* ... */` comenta um trecho com várias
linhas.

```gandr
// Calcula a área de um retângulo de 3 por 4 metros.
/* A largura e a altura estão em metros,
   e a área sai em metros quadrados. */
escreva(3 * 4);   // largura vezes altura
```

```saida
12
```

## Acentos são opcionais

As palavras do gandr. têm acento, como em `funcao`, `senao` e `ate`, mas a
forma sem acento e sem cedilha também vale: `funcao`, `senao`, `ate`,
`faca`. Os nomes da biblioteca seguem a mesma regra (`maiusculo()` e
`maiusculo()` são o mesmo método). As duas formas podem se misturar no mesmo
arquivo, e o formatador não troca uma pela outra.

```gandr
funcao gritar(frase) {
    retorna frase.maiusculo() + "!";
}

escreva(gritar("sem acento também vale"));
```

```saida
SEM ACENTO TAMBÉM VALE!
```

## Erros comuns

Texto precisa de aspas. Sem elas, o gandr. procura uma variável com aquele
nome e avisa que ela não existe:

```gandr erro
escreva(Ola);
```

```erro
erro[E2101]: `Ola` não foi definido
 --> programa.gandr:1:9
  |
1 | escreva(Ola);
  |         ^^^ nome desconhecido
  |
  = saiba mais: gandr explicar E2101

1 erro encontrado; o programa não foi executado.
```

Aspas abertas e não fechadas também são apontadas, com a linha e a coluna:

```gandr erro
escreva("Olá)
```

```erro
erro[E0002]: texto não foi fechado
 --> programa.gandr:1:9
  |
1 | escreva("Olá)
  |         ^ o texto começa aqui
  |
  = sugestão: feche com " no fim do texto (para várias linhas use """)
  = saiba mais: gandr explicar E0002

erro[E1002]: esperava `)`, mas encontrei o fim do arquivo
 --> programa.gandr:2:1
  |
1 | escreva("Olá)
  |        - `(` aberto aqui
2 | 
  | ^ esperava `)` aqui
  |
  = saiba mais: gandr explicar E1002

2 erros encontrados; o programa não foi executado.
```
