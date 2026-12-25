# Capítulo 2. Tipos e operadores

> **Objetivos.** Conhecer os tipos básicos do Gandr (inteiro, real, texto,
> caractere, lógico e nulo), fazer contas com os operadores aritméticos,
> comparar valores, combinar condições com `e`, `ou` e `nao`, e converter um
> tipo em outro de forma explícita.

## 2.1 Todo valor tem um tipo

O tipo diz que espécie de valor uma variável guarda e o que se pode fazer com
ele. Somar dois números faz sentido; somar um número e um nome, não. O
operador `tipo de` mostra o tipo de qualquer valor:

```gandr
escreva(tipo de 42);
escreva(tipo de 3.5);
escreva(tipo de "Gandr");
escreva(tipo de `a`);
escreva(tipo de verdadeiro);
escreva(tipo de nulo);
```

```saida
inteiro
real
texto
caractere
lógico
nulo
```

| Tipo | Exemplos | Para que serve |
|---|---|---|
| `inteiro` | `0`, `-7`, `1_000_000` | contagens, posições, idades |
| `real` | `3.14`, `-0.5`, `1e3` | medidas, médias, dinheiro aproximado |
| `texto` | `"Ana"`, `""` | nomes, frases, qualquer sequência de caracteres |
| `caractere` | `` `a` ``, `` `7` `` | um único símbolo |
| `logico` | `verdadeiro`, `falso` | respostas de sim ou não |
| `nulo` | `nulo` | a ausência de valor |

Repare que o real se escreve com **ponto** no código (`3.5`), como em quase
todas as linguagens. Na entrada do usuário (capítulo 3) a vírgula também é
aceita, e `formatar` escreve com vírgula, como se faz no Brasil.

Quando uma variável é criada com um valor, o Gandr deduz o tipo. Também dá
para escrever o tipo, depois de dois pontos. Uma vez definido, o tipo não
muda: uma variável inteira não passa a guardar um texto.

```gandr erro
var idade: inteiro = 19;
idade = "dezenove";
escreva(idade);
```

```erro
erro[E2003]: tipo incompatível na atribuição
 --> programa.gandr:2:9
  |
2 | idade = "dezenove";
  | -----   ^^^^^^^^^^ este valor é texto
  | |
  | isto é inteiro
  |
  = sugestão: para converter texto em número use inteiro(valor)
  = saiba mais: gandr explicar E2003

1 erro encontrado; o programa não foi executado.
```

## 2.2 Operadores aritméticos

| Operador | Significado | Exemplo | Resultado |
|---|---|---|---|
| `+` | soma | `7 + 2` | `9` |
| `-` | subtração | `7 - 2` | `5` |
| `*` | multiplicação | `7 * 2` | `14` |
| `/` | divisão (inteira entre dois inteiros) | `7 / 2` | `3` |
| `/` | divisão com um lado real | `7.0 / 2` | `3.5` |
| `%` | resto da divisão | `7 % 2` | `1` |
| `**` | potência | `2 ** 10` | `1024` |

```gandr
escreva(10 / 2, 7 / 2, 7.0 / 2, 7 % 2, 2 ** 10);
escreva(-7 / 2, -7 % 2);
```

```saida
5 3 3.5 1 1024
-3 -1
```

A divisão funciona como em C# e Java: `/` entre dois inteiros dá o
quociente inteiro (`7 / 2` é `3`) e basta um lado ser real para o resultado
ser real (`7.0 / 2` é `3.5`). Para dividir duas variáveis inteiras com
resultado real, converta uma delas: `real(soma) / quantidade`. A divisão
inteira corta a parte fracionária em direção ao zero, e o resto tem o sinal
do dividendo, por isso `-7 / 2` é `-3` e `-7 % 2` é `-1`. Programas antigos
que usam `\` para a divisão inteira ainda funcionam, com o aviso W0113
sugerindo `/`.

Guardar a divisão numa variável `real` não traz as casas de volta: em
`var media: real = 7 / 2;` a conta dá `3` e só depois vira `3.0`. O Gandr
roda o programa e mostra o aviso W0116 com a correção.

O resto é muito usado: `n % 2 == 0` diz se `n` é par, `n % 10` é o último
algarismo de `n` e `n / 10` é `n` sem o último algarismo.

```gandr
var n = 4721;
escreva("último algarismo:", n % 10);
escreva("sem o último:", n / 10);
escreva("é par?", n % 2 == 0);
```

```saida
último algarismo: 1
sem o último: 472
é par? falso
```

### Precedência

Como na matemática, a potência vem antes da multiplicação e da divisão, que
vêm antes da soma e da subtração. Na dúvida, use parênteses: eles deixam o
código mais claro e não custam nada.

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

A potência agrupa da direita para a esquerda (`2 ** 3 ** 2` é `2 ** 9`); os
demais operadores, da esquerda para a direita.

### Inteiro com real

Numa conta entre inteiro e real, o inteiro vira real e o resultado é real.
Essa é a única conversão automática do Gandr:

```gandr
var preco = 2.5;
var quantidade = 4;
escreva(preco * quantidade, 1 + 2.5);
```

```saida
10.0 3.5
```

### Limites dos números

O inteiro tem 64 bits: vai de -9223372036854775808 a 9223372036854775807. Se
uma conta passar disso, o Gandr para com uma mensagem. Em C e Java, a conta
daria um resultado errado sem nenhum aviso:

```gandr erro
var grande = inteiro.maximo;
escreva(grande + 1);
```

```erro
erro[E3001]: estouro de inteiro: o resultado não cabe em 64 bits
 --> programa.gandr:2:9
  |
2 | escreva(grande + 1);
  |         ^^^^^^^^^^ o erro aconteceu aqui
  |
  = explicação: inteiros do Gandr vão de -9223372036854775808 a 9223372036854775807; o Gandr para em vez de dar um resultado errado
  = sugestão: se precisa de números maiores, use inteiroGrande (literal com sufixo g, como 10g) ou real (perde precisão)
  = saiba mais: gandr explicar E3001
```

Para números maiores existe o `inteiroGrande`, escrito com o sufixo `g`, que
não tem limite:

```gandr
escreva(2g ** 100);
```

```saida
1267650600228229401496703205376
```

Os reais são aproximados, como em toda linguagem: `0.1 + 0.2` não dá
exatamente `0.3`. O Gandr avisa quando você compara reais com `==` e sugere
comparar com uma tolerância:

```gandr
escreva(0.1 + 0.2);
var diferenca = absoluto((0.1 + 0.2) - 0.3);
escreva(diferenca < 0.000001);
```

```saida
0.30000000000000004
verdadeiro
```

Dividir por zero é erro. Com inteiros a mensagem é esta:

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

### Tipos com tamanho, como em C#

Quem vai seguir para C# ou Java encontra `int`, `long`, `byte`, `float` e
`double`. O Gandr aceita esses nomes para você escrever como lá. Eles não são
tipos novos: os inteiros continuam `inteiro` e os reais continuam `real`, só
que com a faixa do tipo de C# conferida.

| Tipo | Bits | Faixa | Guardado como |
|---|---|---|---|
| `byte` | 8 | 0 a 255 | `inteiro` |
| `sbyte` | 8 | -128 a 127 | `inteiro` |
| `short` | 16 | -32768 a 32767 | `inteiro` |
| `ushort` | 16 | 0 a 65535 | `inteiro` |
| `int` | 32 | -2147483648 a 2147483647 | `inteiro` |
| `uint` | 32 | 0 a 4294967295 | `inteiro` |
| `long` | 64 | a mesma do `inteiro` | `inteiro` |
| `float` | 32 | até 3.4e38, cerca de 7 dígitos | `real` |
| `double` | 64 | a mesma do `real` | `real` |

```gandr
var cor: byte = 200;
var temperatura: float = 21.5;
var passos: int = 1500;
escreva(cor, temperatura, passos);
escreva(byte.maximo, short.minimo, int.maximo);
```

```saida
200 21.5 1500
255 -32768 2147483647
```

Uma constante que não cabe no tipo é erro antes de rodar, como no C#:

```gandr erro
var cor: byte = 300;
escreva(cor);
```

```erro
erro[E2105]: 300 não cabe em byte (0 a 255)
 --> programa.gandr:1:17
  |
1 | var cor: byte = 300;
  |                 ^^^ fora da faixa de byte
  |
  = explicação: byte é um inteiro de 8 bits; o C# também recusa esta constante (CS0031)
  = sugestão: use um tipo maior, como short (ou inteiro)
  = saiba mais: gandr explicar E2105

1 erro encontrado; o programa não foi executado.
```

Um valor calculado ao rodar é conferido quando é guardado. O C# daria a volta
na faixa sem avisar (200 + 100 num `byte` vira 44). O Gandr para e mostra o
número que o C# guardaria:

```gandr erro
var cor: byte = 200;
cor = cor + 100;
escreva(cor);
```

```erro
erro[E3026]: estouro: 300 não cabe em byte (0 a 255)
 --> programa.gandr:2:7
  |
2 | cor = cor + 100;
  |       ^^^^^^^^^ o erro aconteceu aqui
  |
  = explicação: byte é um inteiro de 8 bits; o Gandr para em vez de guardar um valor errado, como o C# num bloco `checked`. Sem `checked`, o C# guardaria 44 sem avisar
  = sugestão: use um tipo maior (short, int ou inteiro) ou confira o valor antes de guardar
  = saiba mais: gandr explicar E3026
```

A conferência vale para variáveis, parâmetros, campos, retornos e elementos de
vetor. As contas no meio do caminho são feitas com os 64 bits do `inteiro`: só o valor
guardado precisa caber. Um `byte` guardado num `int` não é conferido de novo,
porque sempre cabe.

O `float` do Gandr guarda o número com a precisão do `real`, mas o C# e o Java
guardariam só cerca de 7 dígitos. Por isso um literal com casas demais dá o
aviso W0114, que lembra o que o programa traduzido perderia:

```gandr
var pi: float = 3.14159265358979;
escreva(pi);
```

```saida
3.14159265358979
```

Para converter, use o nome do tipo como função. A conversão corta a fração,
como `inteiro(...)`, e confere a faixa:

```gandr
escreva(byte(65.9), int(7.2), float(3));
```

```saida
65 7 3.0
```

No editor, o hover de uma variável `byte` mostra a faixa, o completar depois
de `:` lista os tipos com tamanho, e a lâmpada de uma constante fora da faixa
troca o tipo pelo próximo maior.

## 2.3 Funções matemáticas

Algumas funções de uso comum estão sempre disponíveis, e os números também
têm métodos, chamados com ponto:

```gandr
escreva(absoluto(-3), minimo(3, 8), maximo(3, 8));
escreva(raiz(16), arredondar(2.567, 2), arredondar(2.5));
escreva((3.9).truncar(), (17).ePrimo(), (12).ePar());
```

```saida
3 3 8
4.0 2.57 3.0
3 verdadeiro verdadeiro
```

O módulo `matematica` (capítulo 6 mostra como importar módulos) tem
trigonometria, logaritmos, combinatória e muito mais.

## 2.4 Comparações

As comparações dão um valor lógico:

| Operador | Significado |
|---|---|
| `==` | igual |
| `!=` | diferente |
| `<` `<=` | menor, menor ou igual |
| `>` `>=` | maior, maior ou igual |

```gandr
var nota = 7.5;
escreva(nota >= 7, nota == 10, nota != 0);
escreva("abacate" < "banana", "Ana" == "ana");
escreva(0 <= nota <= 10);
```

```saida
verdadeiro falso verdadeiro
verdadeiro falso
verdadeiro
```

Textos são comparados em ordem de dicionário, e maiúsculas são diferentes de
minúsculas. A última linha mostra uma comodidade do Gandr: comparações
encadeadas funcionam como na matemática, `0 <= nota <= 10` quer dizer
"`nota` está entre 0 e 10".

## 2.5 Operadores lógicos

`e`, `ou` e `nao` combinam valores lógicos:

| `a` | `b` | `a e b` | `a ou b` | `nao a` |
|---|---|---|---|---|
| verdadeiro | verdadeiro | verdadeiro | verdadeiro | falso |
| verdadeiro | falso | falso | verdadeiro | falso |
| falso | verdadeiro | falso | verdadeiro | verdadeiro |
| falso | falso | falso | falso | verdadeiro |

```gandr
var idade = 20;
var temIngresso = falso;
escreva(idade >= 18 e temIngresso);
escreva(idade >= 18 ou temIngresso);
escreva(nao temIngresso);
```

```saida
falso
verdadeiro
verdadeiro
```

`e` e `ou` são avaliados em **curto-circuito**: se o lado esquerdo de `e` é
falso, o direito nem é calculado, porque o resultado já é falso. Isso permite
escrever `b != 0 e a / b > 2` sem medo de dividir por zero. A ordem é `nao`,
depois `e`, depois `ou`.

## 2.6 Textos

Textos se juntam com `+`, e `tamanho` conta os caracteres:

```gandr
var nome = "Gandr";
var saudacao = "Olá, " + nome + "!";
escreva(saudacao, tamanho(saudacao));
escreva(nome.maiusculo(), nome.minusculo());
```

```saida
Olá, Gandr! 11
GANDR gandr
```

Para colocar valores no meio de um texto, a interpolação com `${ }` é mais
prática do que muitos `+`:

```gandr
var produto = "caderno";
var preco = 12.5;
escreva("O ${produto} custa R$ ${preco:.2}");
escreva("Dois mais dois é ${2 + 2}");
```

```saida
O caderno custa R$ 12,50
Dois mais dois é 4
```

O `:.2` depois da expressão pede duas casas decimais, com vírgula. O
capítulo 9 é inteiro sobre textos.

## 2.7 Conversões

O Gandr não converte tipos escondido (fora o inteiro que vira real numa
conta mista). Para converter, chame a função com o nome do tipo:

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

`inteiro(3.9)` descarta a fração (dá 3); para arredondar, use
`arredondar` antes. Guardar um real numa variável inteira sem converter é
erro, e a mensagem diz as duas saídas possíveis:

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

## Exercícios resolvidos

**R2.1** Converta uma temperatura de Celsius para Fahrenheit
(`F = C × 9 / 5 + 32`).

```gandr
var celsius = 25.0;
var fahrenheit = celsius * 9 / 5 + 32;
escreva(celsius, "°C =", fahrenheit, "°F");
```

```saida
25.0 °C = 77.0 °F
```

**R2.2** Some os algarismos de um número de três algarismos.

```gandr
var n = 583;
var centenas = n / 100;
var dezenas = (n / 10) % 10;
var unidades = n % 10;
escreva("soma dos algarismos:", centenas + dezenas + unidades);
```

```saida
soma dos algarismos: 16
```

**R2.3** Um ano é bissexto se é divisível por 4 e não por 100, ou se é
divisível por 400. Escreva a condição para 2024, 1900 e 2000.

```gandr
var a1, a2, a3 = 2024, 1900, 2000;
escreva(a1 % 4 == 0 e a1 % 100 != 0 ou a1 % 400 == 0);
escreva(a2 % 4 == 0 e a2 % 100 != 0 ou a2 % 400 == 0);
escreva(a3 % 4 == 0 e a3 % 100 != 0 ou a3 % 400 == 0);
```

```saida
verdadeiro
falso
verdadeiro
```

## Exercícios propostos

1. Calcule a média de três notas guardadas em variáveis e mostre com duas
   casas decimais.
2. Dado um número de segundos, mostre-o no formato horas, minutos e segundos.
3. Escreva uma expressão lógica que diga se um número está fora do intervalo
   de 10 a 20.
4. Calcule o valor de uma prestação com juros simples: `total = capital × (1 +
   taxa × meses)`, dividido pelo número de meses.
5. Mostre quanto dá `inteiro.maximo / 2` e explique por que `inteiro.máximo *
   2` é um erro.

Exercícios com correção automática: `exercicios/algoritmos1/02_tipos_e_operadores`.

## Resumo

- Tipos básicos: `inteiro`, `real`, `texto`, `caractere`, `logico` e `nulo`.
- `/` entre dois inteiros é a divisão inteira, como em C# e Java; com um lado real, dá real. `%` é o resto.
- Comparações dão lógico e podem ser encadeadas: `0 <= x <= 10`.
- `e`, `ou` e `nao` combinam condições, com curto-circuito.
- Conversões são explícitas: `inteiro(...)`, `real(...)`, `texto(...)`.
- Estouro de inteiro e divisão por zero param o programa com explicação.
- `int`, `long`, `short`, `byte`, `float` e `double` são os nomes de C#: guardam `inteiro` ou `real` e conferem a faixa do tipo.
