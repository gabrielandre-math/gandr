---
titulo: Níveis e modo prova
parte: Ferramentas
resumo: Os níveis por disciplina, de algoritmos1 a completo, como declarar o nível no arquivo e o que muda no modo prova.
livro: E-niveis
---

O Gandr acompanha as disciplinas do curso. Um arquivo pode declarar o seu
nível na primeira linha, e o que for de uma disciplina mais adiante é
recusado com uma explicação. Assim, quem está em Algoritmos 1 não tropeça em
classes sem querer, e o professor sabe o que cada exercício pode usar.

| Nível | Disciplina | O que libera |
|---|---|---|
| `algoritmos1` | Algoritmos 1 | variáveis, `se`, `escolha`, laços, vetores, funções |
| `algoritmos2` | Algoritmos 2 | matrizes, dicionários, tuplas, recursão, funções anônimas |
| `poo` | Programação Orientada a Objetos | classes, herança, interfaces, genéricos, exceções |
| `estruturas` | Estruturas de Dados | os módulos `estruturas` e `algoritmos` |
| `completo` | | tudo; é o padrão quando o arquivo não declara nível |

```gandr erro
#nivel algoritmos1
funcao soma(n: inteiro): inteiro {
    se n == 0 {
        retorna 0;
    }
    retorna n + soma(n - 1);
}

escreva(soma(4));
```

```erro
erro[E2050]: recursão não faz parte de Algoritmos 1
 --> programa.gandr:6:17
  |
6 |     retorna n + soma(n - 1);
  |                 ^^^^ recurso de Algoritmos 2
  |
  = explicação: o arquivo declara `#nível algoritmos1`; recursão existe no Gandr e faz parte de Algoritmos 2
  = saiba mais: gandr explicar E2050

1 erro encontrado; o programa não foi executado.
```

A recusa diz em que disciplina o recurso entra. Sem o `#nivel`, o mesmo
programa roda:

```gandr
funcao soma(n: inteiro): inteiro {
    se n == 0 {
        retorna 0;
    }
    retorna n + soma(n - 1);
}

escreva(soma(4));
```

```saida
10
```

## Classes antes de POO

```gandr erro
#nivel algoritmos2
classe Ponto {
    x: inteiro = 0;
}

escreva(novo Ponto().x);
```

```erro
erro[E2050]: classe não faz parte de Algoritmos 2
 --> programa.gandr:2:8
  |
2 | classe Ponto {
  |        ^^^^^ recurso de Programação Orientada a Objetos
  |
  = explicação: o arquivo declara `#nível algoritmos2`; classe existe no Gandr e faz parte de Programação Orientada a Objetos
  = saiba mais: gandr explicar E2050

erro[E2050]: `novo` não faz parte de Algoritmos 2
 --> programa.gandr:6:14
  |
6 | escreva(novo Ponto().x);
  |              ^^^^^ recurso de Programação Orientada a Objetos
  |
  = explicação: o arquivo declara `#nível algoritmos2`; `novo` existe no Gandr e faz parte de Programação Orientada a Objetos
  = saiba mais: gandr explicar E2050

2 erros encontrados; o programa não foi executado.
```

## Modo prova

No modo prova, que o professor liga para a turma, o editor funciona sem
ajuda de fora: o limite de passos vem ligado, para um laço infinito não
travar a máquina, e os recursos que o professor desligar ficam de fora. Fora
do modo prova, o programa usa a máquina inteira, sem limite artificial.
