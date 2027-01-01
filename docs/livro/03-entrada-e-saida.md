# Capítulo 3. Entrada e saída

> **Objetivos.** Ler valores digitados pelo usuário com `leia` e suas
> variações, escrever resultados bem formatados com `escreva`, `formatar` e a
> interpolação de textos, e testar programas com entrada vinda de um arquivo.

## 3.1 O modelo entrada, processamento, saída

Quase todo programa de Algoritmos 1 segue o mesmo roteiro: **lê** dados,
**calcula** alguma coisa e **mostra** o resultado. Até aqui os dados estavam
escritos no próprio código. Agora eles virão de quem usa o programa.

## 3.2 Lendo textos e números

`leia()` espera o usuário digitar uma linha e devolve o que foi digitado, como
texto. O texto entre parênteses é a pergunta mostrada antes (o **prompt**):

```gandr
var nome = leia("Qual é o seu nome? ");
escreva("Olá,", nome);
```

```entrada
Beatriz
```

```saida
Qual é o seu nome? Olá, Beatriz
```

Nos exemplos deste livro a entrada aparece num bloco separado, e a saída
mostra só o que o programa escreve. Por isso a resposta digitada não aparece
depois da pergunta, e a linha seguinte começa logo depois dela. No terminal,
o que você digita aparece na tela normalmente.

Para ler números, use `leia.inteiro` e `leia.real`. Eles já convertem o que
foi digitado e, se o usuário digitar algo que não é número, explicam o erro
e perguntam de novo:

```gandr
var idade = leia.inteiro("Idade: ");
escreva();
var altura = leia.real("Altura em metros: ");
escreva();
escreva("Daqui a 10 anos você terá", idade + 10, "anos");
escreva("Sua altura em centímetros:", altura * 100);
```

```entrada
dezenove
19
1,72
```

```saida
Idade: "dezenove" não é um número inteiro. Tente de novo.
Idade:
Altura em metros:
Daqui a 10 anos você terá 29 anos
Sua altura em centímetros: 172.0
```

O primeiro `escreva()` sem nada serve só para quebrar a linha depois da
resposta. Repare que `leia.real` aceitou `1,72` com vírgula, como se escreve
no Brasil (o ponto também vale).

### Vários números na mesma linha

`leia.inteiros()` e `leia.reais()` leem uma linha inteira com vários números
separados por espaço e devolvem um vetor (capítulo 7):

```gandr
var notas = leia.reais("Digite as notas: ");
escreva();
escreva("Você digitou", tamanho(notas), "notas");
escreva("A primeira é", notas[0], "e a soma é", somar(notas));
```

```entrada
7 8,5 9
```

```saida
Digite as notas:
Você digitou 3 notas
A primeira é 7.0 e a soma é 24.5
```

### Quando a entrada acaba

Se o programa pede um valor e não há mais nada para ler (por exemplo, quando
a entrada vem de um arquivo com linhas de menos), o Gandr para com uma
mensagem clara:

```gandr erro
var a = leia.inteiro();
var b = leia.inteiro();
escreva(a + b);
```

```entrada
5
```

```erro
erro[E3030]: a entrada acabou: o programa pediu um valor, mas não há mais nada para ler
 --> programa.gandr:2:9
  |
2 | var b = leia.inteiro();
  |         ^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = sugestão: se estiver rodando com entrada de arquivo, confira se ele tem uma linha para cada leitura
  = saiba mais: gandr explicar E3030
```

## 3.3 Escrevendo com capricho

`escreva` separa os valores com um espaço e termina a linha. As duas coisas
podem ser trocadas com os parâmetros nomeados `separador` e `fim`:

```gandr
escreva("10", "12", "2025", separador: "/");
escreva("Carregando", fim: "");
escreva("...", fim: "");
escreva(" pronto");
```

```saida
10/12/2025
Carregando... pronto
```

### Quebrar a linha no meio do texto

Cada `escreva` já termina a linha. Para quebrar também no meio de um texto,
escreva `\n` no lugar da quebra. Para alinhar em colunas, `\t` avança até a
próxima parada de tabulação:

```gandr
escreva("Lista de compras\narroz\nfeijão");
escreva("item\tpreço\narroz\t23.90");
```

```saida
Lista de compras
arroz
feijão
item	preço
arroz	23.90
```

A barra invertida avisa que a próxima letra é especial. Para mostrar uma
barra de verdade, escreva duas: `"C:\\notas"`.

**Quem vem do VisuAlg** está acostumado com dois comandos: `escreva`, que
continua na mesma linha, e `escreval`, que quebra. No Gandr há um só:

| VisuAlg | Gandr |
|---|---|
| `escreval("oi")` | `escreva("oi");` |
| `escreva("oi")` | `escreva("oi", fim: "");` |

O `fim: ""` também serve para montar uma linha aos poucos, dentro de um laço
(capítulo 5):

```gandr
para i de 1 ate 5 {
    escreva(i, fim: " ");
}
escreva();
escreva("fim da contagem");
```

```saida
1 2 3 4 5
fim da contagem
```

O `escreva()` sem nada dentro termina a linha que ficou aberta.

### Casas decimais

Um real é escrito com todas as casas necessárias, e com ponto. Para mostrar
dinheiro ou médias, use `formatar`, que arredonda e usa vírgula. Quando o
número fica bem no meio, o 5 sobe, como na conta feita no papel: com uma
casa, 8.25 vira 8,3.

```gandr
var media = 20.0 / 3;
escreva(media);
escreva(formatar(media, casas: 2));
escreva(formatar(1234567.891, casas: 2));
escreva(formatar(8.25, casas: 1));
```

```saida
6.666666666666667
6,67
1234567,89
8,3
```

### Interpolação

Dentro de um texto, `${expressao}` é trocado pelo valor da expressão. Depois
de dois pontos vem o formato: `.2` pede duas casas decimais.

```gandr
var item = "café";
var quantidade = 3;
var preco = 4.5;
escreva("${quantidade} x ${item} = R$ ${quantidade * preco:.2}");
```

```saida
3 x café = R$ 13,50
```

### Tabelas alinhadas

O método `formatar` dos textos troca cada `{}` por um valor, na ordem. Dentro
das chaves, `>8` alinha à direita numa largura de 8 caracteres, `<8` à
esquerda e `^8` no centro. É o jeito de fazer tabelas que ficam alinhadas:

```gandr
escreva("{:<10}{:>8}".formatar("Produto", "Preço"));
escreva("{:<10}{:>8.2}".formatar("Arroz", 23.9));
escreva("{:<10}{:>8.2}".formatar("Feijão", 8.5));
escreva("{:<10}{:>8.2}".formatar("Café", 17.25));
```

```saida
Produto      Preço
Arroz        23,90
Feijão        8,50
Café         17,25
```

## 3.4 Entrada vinda de um arquivo

Testar um programa digitando os mesmos valores toda vez cansa. Escreva a
entrada num arquivo, uma resposta por linha, e rode:

```
gandr executar media.gandr --entrada entrada.txt
```

É assim que o corretor automático testa os exercícios (apêndice F): cada
teste é uma entrada e a saída esperada. Por isso, nos exercícios com
correção automática, escreva **exatamente** o que o enunciado pede, sem
textos a mais.

## Exercícios resolvidos

**R3.1** Leia duas notas e mostre a média com uma casa decimal.

```gandr
var n1 = leia.real();
var n2 = leia.real();
var media = (n1 + n2) / 2;
escreva("Média: ${media:.1}");
```

```entrada
7,5
8
```

```saida
Média: 7,8
```

**R3.2** Leia o preço de um produto e o percentual de desconto e mostre o
valor do desconto e o preço final.

```gandr
var preco = leia.real();
var percentual = leia.real();
var desconto = preco * percentual / 100;
escreva("Desconto: R$ ${desconto:.2}");
escreva("A pagar: R$ ${preco - desconto:.2}");
```

```entrada
80
15
```

```saida
Desconto: R$ 12,00
A pagar: R$ 68,00
```

**R3.3** Leia um valor em reais e mostre quantas notas de 50, 20, 10 e
moedas de 1 real são necessárias, usando o menor número de cédulas.

```gandr
var valor = leia.inteiro();
var n50 = valor / 50;
valor = valor % 50;
var n20 = valor / 20;
valor = valor % 20;
var n10 = valor / 10;
valor = valor % 10;
escreva("50:", n50, "| 20:", n20, "| 10:", n10, "| 1:", valor);
```

```entrada
187
```

```saida
50: 3 | 20: 1 | 10: 1 | 1: 7
```

## Exercícios propostos

1. Leia o raio de um círculo e mostre a área e o perímetro com duas casas.
2. Leia uma distância em quilômetros e o consumo de um carro (km por litro) e
   mostre quantos litros serão gastos.
3. Leia três números numa linha só (`leia.inteiros`) e mostre a soma e a
   média.
4. Leia o nome e o salário de um funcionário e mostre uma linha no formato
   `Nome.......: Ana` e outra `Salário....: R$ 2.500,00`, alinhadas.
5. Escreva um arquivo de entrada para o R3.3 e rode o programa com
   `--entrada`.

Exercícios com correção automática: `exercicios/algoritmos1/03_entrada_e_saida`.

## Resumo

- `leia("pergunta")` devolve texto; `leia.inteiro()` e `leia.real()` devolvem
  números e perguntam de novo se a resposta não for um número.
- `leia.inteiros()` e `leia.reais()` leem vários números de uma linha.
- `escreva` termina a linha; com `fim: ""` ele continua na mesma linha.
- `\n` quebra a linha no meio do texto e `\t` avança uma tabulação.
- `escreva` aceita `separador:` e `fim:`.
- `formatar(x, casas: 2)`, `"${x:.2}"` e `"{:>8.2}".formatar(x)` controlam
  casas decimais e alinhamento.
- `gandr executar programa.gandr --entrada arquivo.txt` lê a entrada de um
  arquivo, como o corretor automático.
