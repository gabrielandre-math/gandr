---
titulo: Sorteio e jogo de adivinhação
parte: Decisões e repetição
resumo: Sortear números e itens com o módulo aleatorio e montar um jogo em que o programa esconde um número.
livro: 05-lacos
---

O sorteio fica no módulo `aleatorio`. A linha `importar aleatorio;`, no
começo do programa, deixa usar o que há nele. `aleatorio.inteiro(1, 6)`
sorteia um número de 1 a 6, com os dois incluídos.

```gandr
importar aleatorio;

var dado = aleatorio.inteiro(1, 6);
escreva("Saiu", dado);
```

```saida
Saiu 5
```

Nesta página o sorteio sai sempre igual, para a resposta bater com o texto.
Abra o programa no editor e rode mais de uma vez: lá o número muda a cada
execução.

## Outros sorteios

| Chamada | O que devolve |
|---|---|
| `aleatorio.inteiro(a, b)` | um inteiro de `a` a `b` |
| `aleatorio.real()` | um real de 0 até perto de 1 |
| `aleatorio.escolher(lista)` | um item da lista |
| `aleatorio.semente(n)` | nada; faz os sorteios se repetirem |

Uma chance de 30% é testar se `aleatorio.real() < 0.3`.

## O mesmo sorteio de novo

Quando o programa tem um defeito, é difícil achar o problema se os números
mudam toda hora. Com `aleatorio.semente`, a sequência de sorteios é sempre a
mesma. O número da semente pode ser qualquer um:

```gandr
importar aleatorio;

aleatorio.semente(42);
var a = aleatorio.inteiro(1, 100);
aleatorio.semente(42);
var b = aleatorio.inteiro(1, 100);
escreva(a == b);
```

```saida
verdadeiro
```

Tire a semente quando o programa estiver pronto.

## Jogo de adivinhação

O programa esconde um número de 1 a 100 e responde a cada palpite se o número
é maior ou menor. O laço termina no acerto.

```gandr
importar aleatorio;

var segredo = aleatorio.inteiro(1, 100);
var tentativas = 0;
var palpite = 0;

escreva("Pensei em um número de 1 a 100.");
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
Pensei em um número de 1 a 100.
Seu palpite: É menor.
Seu palpite: É maior.
Seu palpite: É maior.
Seu palpite: É menor.
Seu palpite: É menor.
Seu palpite: É maior.
Seu palpite: Acertou em 7 tentativas!
```

`palpite` começa em 0, que nunca é o número escondido, para o laço rodar pelo
menos uma vez.

Chutando sempre o meio do que sobrou, sete palpites bastam: 100 números viram
50, depois 25, e assim até sobrar um. Essa ideia é a busca binária, que volta
em Ordenação e busca.

## Erros comuns

Sortear dentro do laço troca o número escondido a cada palpite, e o jogador
nunca chega lá. O sorteio fica antes do `enquanto`:

```gandr
importar aleatorio;

aleatorio.semente(1);
var segredo = aleatorio.inteiro(1, 3);
var voltas = 0;
para palpite de 1 ate 3 {
    voltas += 1;
    se palpite == segredo {
        sustar;
    }
}
escreva(voltas == segredo);
```

```saida
verdadeiro
```

## Experimente

- Dê só sete tentativas e, no fim, mostre qual era o número.
- Jogue dois dados mil vezes e conte quantas vezes a soma deu 7.
