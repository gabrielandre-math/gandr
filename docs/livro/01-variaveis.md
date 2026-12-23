# Capítulo 1. Primeiros programas e variáveis

> **Objetivos.** Ao fim deste capítulo você vai saber escrever e rodar um
> programa em Gandr, mostrar valores na tela com `escreva`, guardar valores
> em variáveis e constantes, e ler as mensagens que o Gandr mostra quando
> algo dá errado.

## 1.1 O primeiro programa

Um programa é uma sequência de instruções que o computador executa de cima
para baixo. O menor programa útil escreve uma mensagem na tela:

```gandr
escreva("Olá, mundo!");
```

```saida
Olá, mundo!
```

Para rodar, abra o editor web (apêndice B), escreva o programa e aperte
**Executar**: não é preciso instalar nada. Com o Gandr instalado (apêndice A),
salve o texto num arquivo com a extensão `.gandr` (por exemplo `ola.gandr`) e,
no terminal, digite `gandr ola.gandr`.

`escreva` aceita vários valores, separados por vírgula, e os escreve
separados por um espaço, terminando a linha:

```gandr
escreva("Hoje é dia", 15, "de dezembro");
escreva(2 + 3, "é a soma de", 2, "e", 3);
```

```saida
Hoje é dia 15 de dezembro
5 é a soma de 2 e 3
```

Repare que `2 + 3` foi calculado antes de ser escrito: o que vai entre os
parênteses é uma **expressão**, e `escreva` mostra o valor dela.

## 1.2 Comentários

Tudo o que vem depois de `//` até o fim da linha é um comentário: o Gandr
ignora. Comentários servem para explicar o código a quem vai lê-lo (inclusive
você, daqui a um mês). Comentários de várias linhas ficam entre `/*` e `*/`.

```gandr
// Este programa calcula a área de um retângulo.
/* As medidas estão em metros
   e a área sai em metros quadrados. */
escreva(3 * 4);   // largura vezes altura
```

```saida
12
```

## 1.3 Variáveis

Uma **variável** é um nome para um lugar da memória que guarda um valor. Ela
é criada com `var`, recebe um valor com `=` e pode mudar depois:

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

Leia `idade = idade + 1` da direita para a esquerda: primeiro o Gandr calcula
`idade + 1` com o valor atual (19), depois guarda o resultado (20) em `idade`.
O `=` não é a igualdade da matemática; é a **atribuição**. Quem vem do
pseudocódigo pode escrever `<-` no lugar de `=`, com o mesmo efeito:

```gandr
var contador <- 0;
contador <- contador + 1;
escreva(contador);
```

```saida
1
```

Para as contas mais comuns há formas curtas: `x += 3` é o mesmo que
`x = x + 3`, e o mesmo vale para `-=`, `*=`, `/=` e `%=`. `x++` soma 1 e
`x--` subtrai 1.

```gandr
var pontos = 10;
pontos += 5;
pontos *= 2;
pontos--;
escreva(pontos);
```

```saida
29
```

### Nomes

Um nome começa com uma letra (com ou sem acento) ou `_` e continua com letras,
algarismos e `_`. Maiúsculas e minúsculas são diferentes: `Nota` e `nota` são
duas variáveis. Escolha nomes que digam o que a variável guarda: `media` é
melhor que `m`, e `totalDeAlunos` é melhor que `t`. O costume no Gandr é
começar com minúscula e marcar as palavras seguintes com maiúscula.

Acentos são permitidos e o Gandr os trata com cuidado: `média` digitado com o
acento já pronto ou com o acento "combinado" (como alguns teclados fazem) é o
mesmo nome. Um nome com acento e outro sem são nomes diferentes: `média` e
`media` são duas variáveis.

As palavras da linguagem são outra história: cada uma tem também a forma sem
acento e sem cedilha, para quem digita num teclado sem esses sinais. `função`
vale `funcao`, `senão` vale `senao`, `até` vale `ate` e `faça` vale `faca`.

Algumas palavras são **reservadas** e não podem ser nomes, porque fazem parte
da linguagem: `var`, `se`, `enquanto`, `para`, `funcao`, `classe`,
`retorna` e outras. Se você tentar, o Gandr explica:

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
  = nota: `se` é uma palavra da linguagem e não pode ser usada como nome
  = sugestão: escolha outro nome
  = saiba mais: gandr explicar E1001

1 erro encontrado; o programa não foi executado.
```

## 1.4 Constantes

Um valor que não deve mudar é declarado com `const` (ou `fixo`, que é
sinônimo). Por costume, constantes têm o nome todo em maiúsculas.

```gandr
const PI = 3.14159;
var raio = 2.0;
escreva("Área do círculo:", PI * raio * raio);
```

```saida
Área do círculo: 12.56636
```

Tentar mudar uma constante é um erro que aparece antes de o programa rodar:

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

## 1.5 Atribuição múltipla

Duas variáveis podem ser criadas ou atualizadas na mesma linha. Os valores
da direita são calculados primeiro, todos, e só depois guardados. Por isso
trocar o valor de duas variáveis não precisa de uma terceira:

```gandr
var a, b = 1, 2;
escreva(a, b);
a, b = b, a;
escreva(a, b);
```

```saida
1 2
2 1
```

## 1.6 Lendo as mensagens de erro

Errar faz parte de programar. Toda mensagem do Gandr tem a mesma forma: um
código (`E2101`), o que aconteceu, o lugar exato (arquivo, linha e coluna),
o trecho do código com a parte problemática sublinhada e, quando dá, uma
sugestão. Um erro comum é usar uma variável com o nome digitado errado:

```gandr erro
var quantidade = 3;
escreva(quantidade);
escreva(quantidad * 2);
```

```erro
erro[E2101]: `quantidad` não foi definido
 --> programa.gandr:3:9
  |
3 | escreva(quantidad * 2);
  |         ^^^^^^^^^ nome desconhecido
  |
  = sugestão: você quis dizer `quantidade`?
  = saiba mais: gandr explicar E2101

1 erro encontrado; o programa não foi executado.
```

O Gandr verifica o programa inteiro **antes** de executar, e mostra todos os
erros de uma vez. Por isso a mensagem termina com "o programa não foi
executado": nenhuma linha rodou. Para ler a explicação longa de um código, com
um exemplo do erro e da correção, use `gandr explicar E2101` no terminal.

## 1.7 Níveis

O professor pode declarar, na primeira linha do arquivo, em que disciplina a
turma está. Com `#nivel algoritmos1`, o Gandr recusa recursos que só serão
vistos mais tarde (como recursão e dicionários) e diz em que disciplina eles
aparecem. Os programas deste capítulo funcionam em qualquer nível:

```gandr
#nivel algoritmos1
var mensagem = "Bem-vindo a Algoritmos 1";
escreva(mensagem);
```

```saida
Bem-vindo a Algoritmos 1
```

O apêndice E lista o que cada nível libera.

## Exercícios resolvidos

**R1.1** Escreva um programa que guarde o preço de um produto e a quantidade
comprada e mostre o total.

```gandr
var preco = 12.5;
var quantidade = 4;
var total = preco * quantidade;
escreva("Total a pagar:", total);
```

```saida
Total a pagar: 50.0
```

**R1.2** Uma variável `segundos` guarda 3725. Mostre quantas horas, minutos
e segundos isso dá. Use `/` (entre dois inteiros é a divisão inteira, que
descarta a parte fracionária) e `%` (o resto da divisão), que o capítulo 2 explica em detalhe.

```gandr
var segundos = 3725;
var horas = segundos / 3600;
var resto = segundos % 3600;
var minutos = resto / 60;
resto = resto % 60;
escreva(horas, "h", minutos, "min", resto, "s");
```

```saida
1 h 2 min 5 s
```

## Exercícios propostos

1. Escreva um programa que mostre seu nome, sua idade e sua cidade, cada um
   numa linha.
2. Crie as variáveis `base` e `altura` com valores à sua escolha e mostre a
   área do triângulo (`base * altura / 2`).
3. Sem usar uma terceira variável, troque os valores de `x` e `y` e mostre os
   valores antes e depois.
4. Escreva de propósito um programa com um nome de variável errado, rode e
   leia a mensagem. Depois rode `gandr explicar` com o código que apareceu.
5. Um retângulo tem lados 7 e 3. Guarde os lados em constantes e mostre o
   perímetro e a área.

No banco de exercícios, a pasta `exercicios/algoritmos1/01_variaveis` tem
exercícios deste capítulo com correção automática (apêndice F).

## Resumo

- `escreva(a, b, c)` mostra os valores separados por espaço e quebra a linha.
- `var nome = valor` cria uma variável; `nome = novo valor` muda o valor.
- `const NOME = valor` cria uma constante, que não pode mudar.
- `x += 1`, `x++` e companhia são atalhos para as contas mais comuns.
- O Gandr verifica o programa antes de rodar e explica cada erro com código,
  lugar e sugestão; `gandr explicar CÓDIGO` mostra a explicação longa.
