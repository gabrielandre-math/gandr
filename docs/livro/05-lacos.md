# Capítulo 5. Laços de repetição

> **Objetivos.** Repetir instruções com `enquanto`, `fazer ... enquanto`,
> `repita ... ate` e `para`; usar contadores, acumuladores e sentinelas;
> interromper laços com `sustar` e `continua`; sortear números; e evitar
> laços infinitos.

## 5.1 `enquanto`

O `enquanto` repete um bloco enquanto a condição for verdadeira. A condição é
testada **antes** de cada volta; se for falsa logo de início, o bloco não roda
nenhuma vez.

```gandr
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

Três coisas fazem um laço funcionar: a variável de controle começa com um
valor (`i = 1`), a condição é testada (`i <= 5`) e o corpo muda a variável
(`i += 1`). Esquecer a última dá um **laço infinito**. O Gandr avisa antes de
rodar quando percebe que a condição nunca muda (veja a seção 5.7); no modo
prova e no corretor há um limite de passos que interrompe o programa. Fora
disso o programa roda até o fim, então o melhor é conferir as três partes
sempre.

### O estilo `enquanto ... faca ... fimenquanto`

Com palavras, como no VisuAlg: `faca` abre o corpo e `fimenquanto` fecha.
`faca` sem cedilha também vale.

```gandr
var i = 1;
enquanto i <= 3 faca
    escreva("volta", i);
    i += 1;
fimenquanto
```

```saida
volta 1
volta 2
volta 3
```

### Contadores e acumuladores

Um **contador** soma 1 a cada vez que algo acontece; um **acumulador** soma
valores. Os dois começam em zero, fora do laço.

```gandr
var n = 1;
var soma = 0;
var pares = 0;
enquanto n <= 10 {
    soma += n;
    se n % 2 == 0 {
        pares += 1;
    }
    n += 1;
}
escreva("soma:", soma, "pares:", pares);
```

```saida
soma: 55 pares: 5
```

### Sentinela

Quando não se sabe quantos valores virão, combina-se um valor especial, a
**sentinela**, que marca o fim. Aqui, as notas terminam com um número
negativo:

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
8
6,5
9
-1
```

```saida
média de 3 notas: 7,83
```

Repare na leitura antes do laço e no fim do corpo: assim a sentinela nunca
entra na soma.

## 5.2 `fazer ... enquanto` e `repita ... ate`

Às vezes o bloco precisa rodar pelo menos uma vez, como ao pedir um valor até
ele ser válido. `fazer { } enquanto condicao` testa a condição **depois** do
bloco:

```gandr
var idade = 0;
fazer {
    idade = leia.inteiro("Idade (0 a 120): ");
    escreva();
} enquanto idade < 0 ou idade > 120;
escreva("Idade aceita:", idade);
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
Idade aceita: 42
```

`repita { } ate condicao` é a forma do VisuAlg e do Portugol: repete **até**
a condição ficar verdadeira (é o contrário do `enquanto`).

```gandr
var tentativas = 0;
var segredo = 7;
var palpite = 0;
repita {
    palpite = leia.inteiro();
    tentativas += 1;
} ate palpite == segredo;
escreva("Acertou em", tentativas, "tentativas");
```

```entrada
3
9
7
```

```saida
Acertou em 3 tentativas
```

## 5.3 `para`

Quando o número de voltas é conhecido, o `para` junta as três partes do laço
numa linha só. `para i de 1 ate 5` conta de 1 a 5, **incluindo** o 5, como no
pseudocódigo:

```gandr
para i de 1 ate 5 {
    escreva(i, "ao quadrado é", i * i);
}
```

```saida
1 ao quadrado é 1
2 ao quadrado é 4
3 ao quadrado é 9
4 ao quadrado é 16
5 ao quadrado é 25
```

`passo` muda o incremento, inclusive para contar de trás para frente. O
`para ... de ... ate` conta com inteiros; para avançar de 0,25 em 0,25, use
um `enquanto`.

```gandr
para i de 10 ate 0 passo -2 {
    escreva(i, fim: " ");
}
escreva();
```

```saida
10 8 6 4 2 0
```

Outra forma usa um **intervalo**: `0..5` vai de 0 a 4 (o fim fica de fora),
e `0..=5` inclui o 5. Essa forma combina com as posições de vetores, que
começam em 0 (capítulo 7).

```gandr
para i em 0..5 {
    escreva(i, fim: " ");
}
escreva();
para i em 1..=3 {
    escreva(i, fim: " ");
}
escreva();
```

```saida
0 1 2 3 4
1 2 3
```

A variável do `para` só existe dentro do laço. Depois dele, o nome está livre
de novo (em muitas linguagens a variável "vaza" e causa confusão).

Quem vem de C ou Java pode usar a forma clássica, com as três partes entre
parênteses:

```gandr
para (var i = 0; i < 3; i++) {
    escreva("i =", i);
}
```

```saida
i = 0
i = 1
i = 2
```

### O estilo `para ... faca ... fimpara`

O `para` com `de ... ate` também tem a forma com palavras. `ate` e `faca`
sem acento valem.

```gandr
var soma = 0;
para i de 1 ate 100 faca
    soma += i;
fimpara
escreva("soma de 1 a 100:", soma);
```

```saida
soma de 1 a 100: 5050
```

### Percorrendo um texto

`para cada` percorre os elementos de uma coleção, um por vez. Num texto, os
elementos são os caracteres:

```gandr
var vogais = 0;
para cada letra em "programação" {
    se letra == `a` ou letra == `e` ou letra == `i` ou letra == `o` ou letra == `u` ou letra == `ã` {
        vogais += 1;
    }
}
escreva("vogais:", vogais);
```

```saida
vogais: 5
```

## 5.4 `sustar` e `continua`

`sustar` sai do laço na hora; `continua` pula para a próxima volta.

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

// os números de 1 a 10 que não são múltiplos de 3
para i de 1 ate 10 {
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

## 5.5 Laços aninhados

Um laço dentro de outro roda o de dentro inteiro a cada volta do de fora.
A tabuada é o exemplo clássico:

```gandr
para i de 1 ate 4 {
    para j de 1 ate 4 {
        escreva("{:>4}".formatar(i * j), fim: "");
    }
    escreva();
}
```

```saida
   1   2   3   4
   2   4   6   8
   3   6   9  12
   4   8  12  16
```

Com laços aninhados, `sustar` sai só do laço mais interno. Para sair dos dois
de uma vez, dê um **rótulo** ao laço de fora:

```gandr
externo: para i de 1 ate 9 {
    para j de 1 ate 9 {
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

## 5.6 Sorteio: o jogo de adivinhação

Jogos, simulações e testes precisam de números sorteados. No Gandr eles vêm
do módulo `aleatorio`. Um **módulo** é um conjunto de funções prontas que só
entra no programa quando você pede, com `importar` na primeira linha (o
capítulo 6 volta ao assunto).

```gandr
importar aleatorio;

para jogada de 1 ate 5 {
    escreva(aleatorio.inteiro(1, 6), fim: " ");
}
escreva();
```

```saida
5 5 6 1 4
```

`aleatorio.inteiro(a, b)` sorteia um inteiro de `a` até `b`, com os dois
incluídos. No seu computador os números serão outros, e mudam a cada
execução. `aleatorio.real()` devolve um real de 0 até perto de 1, útil para
chances: `se aleatorio.real() < 0.3` acontece em cerca de 30% das vezes.

Com o sorteio e o `enquanto`, dá para fazer o jogo em que o programa esconde
um número e responde a cada palpite:

```gandr
importar aleatorio;

var segredo = aleatorio.inteiro(1, 100);
var palpite = 0;
var tentativas = 0;

enquanto palpite != segredo {
    palpite = leia.inteiro("Seu palpite: ");
    tentativas += 1;
    se palpite < segredo {
        escreva("É maior.");
    } senao se palpite > segredo {
        escreva("É menor.");
    }
}
escreva("Acertou em", tentativas, "tentativas!");
```

```entrada
50
25
37
43
40
38
39
```

```saida
Seu palpite: É menor.
Seu palpite: É maior.
Seu palpite: É maior.
Seu palpite: É menor.
Seu palpite: É menor.
Seu palpite: É maior.
Seu palpite: Acertou em 7 tentativas!
```

Dois detalhes fazem o jogo funcionar. O sorteio fica **antes** do laço: lá
dentro, o número mudaria a cada palpite. E `palpite` começa em 0, um valor que
nunca é sorteado, para a condição ser verdadeira na primeira volta.

Chutar sempre o meio do que sobrou resolve em sete palpites, no máximo: a cada
resposta, metade dos números sai da conta. O capítulo 12 usa a mesma ideia na
busca binária.

Quando o programa tem um defeito, números diferentes a cada execução
atrapalham a procura. `aleatorio.semente(42)`, logo depois do `importar`, faz
a sequência de sorteios sair sempre igual (qualquer número serve). Tire a
linha quando terminar.

## 5.7 Quando o laço não termina

Este programa esquece de mudar `i` dentro do laço:

```gandr
var i = 0;
var voltas = 0;
enquanto i < 10 {
    voltas += 1;
    se voltas == 1000 {
        escreva("passou de mil voltas: falta mudar i");
        sustar;
    }
}
```

```saida
passou de mil voltas: falta mudar i
```

Aqui o próprio programa se protegeu com um contador. Sem ele, o Gandr já
avisa antes de rodar, com a dica D0005 ("o laço não altera a variável da
condição"). No editor, o botão Parar interrompe o programa a qualquer
momento. No corretor automático, no modo prova ou com
`gandr executar --passos 100000`, a execução para com o erro E3021 ("o programa passou de 100000 passos e foi
interrompido"), apontando a linha em que estava.

## Exercícios resolvidos

**R5.1** Leia um número inteiro positivo e diga se ele é primo.

```gandr
var n = leia.inteiro();
var primo = n >= 2;
var d = 2;
enquanto primo e d * d <= n {
    se n % d == 0 {
        primo = falso;
    }
    d += 1;
}
se primo {
    escreva(n, "é primo");
} senao {
    escreva(n, "não é primo");
}
```

```entrada
221
```

```saida
221 não é primo
```

Basta testar divisores até a raiz de `n`: se `n = a × b` com `a <= b`, então
`a × a <= n`.

**R5.2** Mostre os 10 primeiros termos da sequência de Fibonacci.

```gandr
var a, b = 0, 1;
para i de 1 ate 10 {
    escreva(a, fim: " ");
    a, b = b, a + b;
}
escreva();
```

```saida
0 1 1 2 3 5 8 13 21 34
```

**R5.3** Leia um número e mostre-o com os algarismos invertidos.

```gandr
var n = leia.inteiro();
var invertido = 0;
enquanto n > 0 {
    invertido = invertido * 10 + n % 10;
    n = n / 10;
}
escreva(invertido);
```

```entrada
12345
```

```saida
54321
```

**R5.4** Desenhe um triângulo de asteriscos com a altura lida.

```gandr
var altura = leia.inteiro();
para linha de 1 ate altura {
    escreva("*".repetir(linha));
}
```

```entrada
4
```

```saida
*
**
***
****
```

## Exercícios propostos

1. Mostre a tabuada de um número lido, de 1 a 10.
2. Leia números até aparecer o zero e mostre o maior e o menor.
3. Calcule o fatorial de um número lido.
4. Leia um número e mostre a soma dos seus algarismos.
5. Mostre todos os números primos entre 1 e 100.
6. No jogo de adivinhação da seção 5.6, dê só sete tentativas e, se a pessoa
   não acertar, mostre qual era o número.
7. Jogue dois dados mil vezes e mostre quantas vezes a soma deu 7.

Exercícios com correção automática: `exercicios/algoritmos1/05_lacos`.

## Resumo

- `enquanto c { }` testa antes; `fazer { } enquanto c` e `repita { } ate c`
  testam depois e rodam pelo menos uma vez.
- `para i de 1 ate n` inclui o `n`; `para i em 0..n` não inclui; `passo`
  muda o incremento.
- `para cada x em colecao` percorre os elementos.
- `sustar` sai do laço, `continua` pula para a próxima volta; rótulos
  permitem sair de laços aninhados.
- `importar aleatorio` traz o sorteio: `aleatorio.inteiro(1, 6)` joga um dado.
- Contador, acumulador e sentinela são os padrões mais usados.
