# Apêndice D. Mensagens de erro e `gandr explicar`

> **Objetivos.** Ler uma mensagem de erro do Gandr do começo ao fim; conhecer
> as famílias de códigos; usar `gandr explicar` e `gandr ajuda`; e reconhecer
> os erros mais comuns de quem está começando.

## D.1 Anatomia de uma mensagem

O Gandr verifica o programa inteiro antes de executar. Quando acha um
problema, a mensagem tem sempre as mesmas partes:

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

1. **Gravidade e código**: `erro[E2001]`. O código é fixo; o mesmo problema
   tem sempre o mesmo código, em qualquer computador.
2. **Título**: o que está errado, em uma frase.
3. **Local**: arquivo, linha e coluna (`programa.gandr:2:9`).
4. **Trecho**: a linha com o problema, com marcas embaixo do que importa. A
   marca principal (`^^^`) aponta o culpado; as secundárias (`---`) dão
   contexto.
5. **Sugestão**: como corrigir, quando há uma correção provável.
6. **Saiba mais**: o comando que mostra a explicação longa.

Quando há vários erros, todos aparecem, na ordem do arquivo, e o programa não
roda até que todos sejam corrigidos. Corrija sempre o **primeiro** antes: às
vezes um erro causa outros mais adiante.

## D.2 `gandr explicar`

A explicação longa de cada código mostra o porquê da regra, um exemplo errado
e o certo:

```texto
$ gandr explicar E2001
E2001: operação com tipos que não combinam

Cada operador aceita certos tipos. `+` soma números, junta textos e junta
vetores, mas não mistura texto com número. O Gandr não converte valores
escondido; a conversão é sempre explícita. A única exceção é inteiro com real,
em que o inteiro vira real (1 + 2.5 dá 3.5).

Errado:
    escreva("Total: " + total)

Certo:
    escreva("Total: ${total}")
    escreva("Total: " + texto(total))
```

`gandr explicar --todos` lista todos os códigos com o título. No editor web e
no VS Code, o botão **Explicar** mostra o mesmo texto. Para dúvidas sobre uma
função ou método (não um erro), use `gandr ajuda`, por exemplo
`gandr ajuda texto.dividir` ou `gandr ajuda escreva`.

## D.3 As famílias de códigos

| Família | Quando aparece | Exemplos |
|---|---|---|
| `E0...` léxico | o texto nem forma palavras válidas | texto sem aspas de fechamento, caractere estranho |
| `E1...` sintaxe | as palavras não formam instruções | bloco sem `}`, `se x = 3` |
| `E2...` significado e tipos | as instruções não fazem sentido | nome não definido, tipos que não combinam, recurso acima do nível |
| `E3...` execução | o programa rodou e algo deu errado | posição fora do vetor, divisão por zero, laço sem fim |
| `E4...` tradução | `gandr traduzir --para` não tem tradução fiel | apêndice G |
| `W0...` avisos | o programa roda, mas algo parece engano | variável nunca usada, código inalcançável |
| `D0...` dicas | sugestões didáticas de estilo e de lógica | comparar reais com `==`, recursão sem caso base |

Os erros `E0`, `E1` e `E2` aparecem antes de executar (o programa não roda).
Os `E3` aparecem durante a execução, com a pilha de chamadas. Avisos e dicas
não impedem a execução.

## D.4 Erros comuns de quem está começando

**Nome digitado errado.** O Gandr sugere o nome parecido que existe:

```gandr erro
var nome = "Ana";
escreva("Olá,", nome);
escreva("Tchau, " + nomee);
```

```erro
erro[E2101]: `nomee` não foi definido
 --> programa.gandr:3:21
  |
3 | escreva("Tchau, " + nomee);
  |                     ^^^^^ nome desconhecido
  |
  = sugestão: você quis dizer `nome`?
  = saiba mais: gandr explicar E2101

1 erro encontrado; o programa não foi executado.
```

**Escrever como em C, C# ou Java.** O tipo na frente do nome, `new`, `&&` e
a vírgula nas casas decimais têm mensagem própria, com a linha já corrigida:

```gandr erro
inteiro idade = 20;
var altura = 1,75;
```

```erro
erro[E1025]: em Gandr o tipo vem depois do nome
 --> programa.gandr:1:1
  |
1 | inteiro idade = 20;
  | ^^^^^^^^^^^^^ o tipo está na frente do nome
  |
  = sugestão: escreva `var idade: inteiro = 20;`
  = saiba mais: gandr explicar E1025

erro[E1026]: número com vírgula no lugar do ponto
 --> programa.gandr:2:14
  |
2 | var altura = 1,75;
  |              ^^^^ o Gandr lê aqui dois números
  |
  = explicação: no código, a vírgula separa valores; as casas decimais vêm depois de um ponto
  = sugestão: escreva `1.75`
  = saiba mais: gandr explicar E1026

2 erros encontrados; o programa não foi executado.
```

**Usar uma variável antes de declará-la.** Toda variável nasce com `var` (ou
`const`):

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

**Texto e caractere.** Aspas fazem textos; crases fazem caracteres. Um
caractere de um texto (`s[0]`) é um caractere:

```gandr erro
var s = "casa";
se s[0] == "c" {
    escreva("começa com c");
}
```

```erro
erro[E2005]: comparação entre tipos diferentes: caractere e texto
 --> programa.gandr:2:4
  |
2 | se s[0] == "c" {
  |    ^^^^    --- isto é texto
  |    |
  |    isto é caractere
  |
  = explicação: o resultado seria sempre o mesmo, o que quase sempre indica um engano
  = sugestão: caracteres usam crase: `a`; textos usam aspas: "a"
  = saiba mais: gandr explicar E2005

1 erro encontrado; o programa não foi executado.
```

**Chamar uma função com o número errado de argumentos:**

```gandr erro
funcao area(base: real, altura: real): real {
    retorna base * altura / 2;
}

escreva(area(3));
```

```erro
erro[E2006]: `area` precisa de 2 argumentos, mas recebeu 1
 --> programa.gandr:5:9
  |
5 | escreva(area(3));
  |         ^^^^^^^ falta `altura`
  |
  = saiba mais: gandr explicar E2006

1 erro encontrado; o programa não foi executado.
```

**Esquecer de devolver o valor.** Uma função com tipo de retorno precisa
retornar em todos os caminhos:

```gandr erro
funcao sinal(n: inteiro): texto {
    se n > 0 {
        retorna "positivo";
    } senao se n < 0 {
        retorna "negativo";
    }
}

escreva(sinal(0));
```

```erro
erro[E2017]: a função `sinal` pode terminar sem devolver texto
 --> programa.gandr:7:1
  |
7 | }
  | ^ a função pode chegar aqui sem `retorna`
  |
  = explicação: todo caminho de uma função que devolve valor precisa terminar num `retorna`
  = sugestão: acrescente um `retorna` no fim ou um `senao` que também retorne
  = saiba mais: gandr explicar E2017

1 erro encontrado; o programa não foi executado.
```

**Posição fora do vetor.** Um erro de execução mostra onde aconteceu e a pilha
de chamadas até ali:

```gandr erro
funcao ultimo(v: inteiro[]): inteiro {
    retorna v[tamanho(v)];
}

escreva(ultimo([4, 8, 15]));
```

```erro
erro[E3007]: posição 3 fora dos limites: o vetor tem 3 elementos (posições 0 a 2)
 --> programa.gandr:2:13
  |
2 |     retorna v[tamanho(v)];
  |             ^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em ultimo (programa.gandr:2:13)
      em principal (programa.gandr:5:9)
  = sugestão: a última posição é 2, porque a contagem começa em 0
  = saiba mais: gandr explicar E3007
```

**Divisão por zero:**

```gandr erro
var notas: real[] = [];
var media = notas.somar() / tamanho(notas);
escreva(media);
```

```erro
erro[E3002]: divisão por zero
 --> programa.gandr:2:13
  |
2 | var media = notas.somar() / tamanho(notas);
  |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = sugestão: confira se o divisor é diferente de zero antes de dividir
  = saiba mais: gandr explicar E3002
```

**Recurso de outro nível.** Com `#nivel`, o professor limita a linguagem ao
que a disciplina já viu (apêndice E):

```gandr erro
#nivel algoritmos1

funcao fatorial(n: inteiro): inteiro {
    se n <= 1 {
        retorna 1;
    }
    retorna n * fatorial(n - 1);
}

escreva(fatorial(5));
```

```erro
erro[E2050]: recursão não faz parte de Algoritmos 1
 --> programa.gandr:7:17
  |
7 |     retorna n * fatorial(n - 1);
  |                 ^^^^^^^^ recurso de Algoritmos 2
  |
  = explicação: o arquivo declara `#nivel algoritmos1`; recursão existe no Gandr e faz parte de Algoritmos 2
  = saiba mais: gandr explicar E2050

1 erro encontrado; o programa não foi executado.
```

## D.5 Avisos e dicas

Avisos e dicas aparecem na saída de erro, mas o programa roda normalmente:

```gandr
var lado = 4;
var altura = 7;
escreva(lado * lado);
```

```saida
16
```

```erro
aviso[W0101]: a variável `altura` nunca é usada
 --> programa.gandr:2:5
  |
2 | var altura = 7;
  |     ^^^^^^ declarada aqui
  |
  = sugestão: se for proposital, comece o nome com _
  = saiba mais: gandr explicar W0101
```

```gandr
var total = 0.1 + 0.2;
se total == 0.3 {
    escreva("igual");
} senao {
    escreva("diferente");
}
```

```saida
diferente
```

```erro
dica[D0001]: comparação exata de reais
 --> programa.gandr:2:10
  |
2 | se total == 0.3 {
  |          ^^ reais são aproximados
  |
  = explicação: 0.1 + 0.2 == 0.3 dá falso
  = sugestão: compare com tolerância: absoluto(a - b) < 0.000001
  = saiba mais: gandr explicar D0001
```

Para um aviso proposital (um parâmetro que a função não usa, por exemplo),
comece o nome com `_`.

## D.6 Erros dentro do programa

Erros de execução podem ser tratados com `tente` e `pegue` (capítulo 20). O
objeto do erro tem a `mensagem`, a mesma que apareceria no terminal:

```gandr
var v = [1, 2, 3];
tente {
    escreva(v[5]);
} pegue (erro) {
    escreva("deu errado:", erro.mensagem);
}
```

```saida
deu errado: posição 5 fora dos limites: o vetor tem 3 elementos (posições 0 a 2)
```

## Resumo

- Leia a mensagem inteira: código, local, trecho e sugestão.
- Corrija o primeiro erro primeiro.
- `gandr explicar CÓDIGO` explica qualquer erro; `gandr ajuda nome`
  documenta funções e métodos.
- `E0`/`E1`/`E2` impedem a execução; `E3` acontecem durante ela; avisos e
  dicas só alertam.
