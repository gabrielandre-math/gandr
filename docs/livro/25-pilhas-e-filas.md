# Capítulo 25. Pilhas e filas

> **Objetivos.** Conhecer os tipos abstratos pilha (o último a entrar é o
> primeiro a sair) e fila (o primeiro a entrar é o primeiro a sair);
> implementá-los com vetores e com nós; resolver problemas clássicos com eles;
> e usar `Pilha`, `Fila`, `Deque` e `FilaCircular` do módulo `estruturas`.

## 25.1 Tipos abstratos de dados

Um **tipo abstrato de dados** define as operações e o que elas fazem, sem
dizer como são implementadas. Uma pilha é qualquer coisa com `empilhar`,
`desempilhar` e `topo`, que respeite a regra "último a entrar, primeiro a
sair" (em inglês, LIFO). Uma fila tem `entrar` e `sair`, com a regra
"primeiro a entrar, primeiro a sair" (FIFO). A mesma pilha pode ser feita com
um vetor ou com nós ligados; quem usa não precisa saber.

## 25.2 Pilha com vetor

O topo da pilha é o fim do vetor, onde acrescentar e remover custam O(1).
Com `@visualizar(como: "pilha")` e o campo `itens`, `desenhar` mostra a
pilha em pé:

```gandr
@visualizar(como: "pilha")
classe Pilha<T> {
    itens: T[] = [];

    empilhar(x: T) {
        isto.itens.adicionar(x);
    }

    desempilhar(): T {
        se isto.itens.vazio() {
            falhar ErroDeValor("pilha vazia");
        }
        retorna isto.itens.removerUltimo();
    }

    topo(): T {
        retorna isto.itens.ultimo();
    }

    vazia(): logico {
        retorna isto.itens.vazio();
    }
}

var p = novo Pilha<texto>();
p.empilhar("a");
p.empilhar("b");
p.empilhar("c");
desenhar(p);
escreva(p.desempilhar(), p.topo());
```

```saida
┌─────┐
│ "c" │ ← topo
├─────┤
│ "b" │
├─────┤
│ "a" │
└─────┘
c b
```

### Aplicação: parênteses balanceados

Cada abertura é empilhada; cada fechamento precisa casar com o topo.

```gandr
funcao balanceado(expr: texto): logico {
    var pilha: caractere[] = [];
    var pares = {`)`: `(`, `]`: `[`, `}`: `{`};
    para cada c em expr {
        se c == `(` ou c == `[` ou c == `{` {
            pilha.adicionar(c);
        } senao se pares.contem(c) {
            se pilha.vazio() ou pilha.removerUltimo() != pares[c] {
                retorna falso;
            }
        }
    }
    retorna pilha.vazio();
}

para cada ex em ["(a + b) * [c - d]", "((x)", "{[()]}", "(]"] {
    escreva(ex, "->", balanceado(ex));
}
```

```saida
(a + b) * [c - d] -> verdadeiro
((x) -> falso
{[()]} -> verdadeiro
(] -> falso
```

### Aplicação: expressões pós-fixas

Na notação pós-fixa (polonesa reversa), o operador vem depois dos operandos:
`3 4 + 2 *` é `(3 + 4) * 2`. Uma pilha avalia a expressão numa passada:

```gandr
funcao avaliar(expr: texto): real {
    var pilha: real[] = [];
    para cada simbolo em expr.dividir(" ") {
        escolha simbolo {
            caso "+", "-", "*", "/": {
                var b = pilha.removerUltimo();
                var a = pilha.removerUltimo();
                escolha simbolo {
                    caso "+": pilha.adicionar(a + b);
                    caso "-": pilha.adicionar(a - b);
                    caso "*": pilha.adicionar(a * b);
                    padrao: pilha.adicionar(a / b);
                }
            }
            padrao: pilha.adicionar(real(simbolo));
        }
    }
    retorna pilha.removerUltimo();
}

escreva(avaliar("3 4 + 2 *"));
escreva(avaliar("5 1 2 + 4 * + 3 -"));
```

```saida
14.0
14.0
```

A pilha também está por trás das chamadas de função: cada chamada empilha um
quadro, e o `retorna` o desempilha (capítulo 11).

## 25.3 Fila

Uma fila feita com vetor, removendo do começo (`remover(0)`), funciona mas
custa O(n) a cada saída, porque todos os elementos andam uma posição. Duas
formas de fazer melhor:

- **fila circular**: um vetor de tamanho fixo e dois índices, `inicio` e
  `fim`, que dão a volta quando chegam ao fim do vetor;
- **fila ligada**: nós com referências para a cabeça (de onde sai) e a cauda
  (onde entra).

```gandr
classe FilaCircular {
    itens: inteiro[];
    inicio: inteiro = 0;
    quantidade: inteiro = 0;

    construtor(capacidade: inteiro) {
        isto.itens = vetor(capacidade, 0);
    }

    entrar(x: inteiro) {
        se isto.quantidade == tamanho(isto.itens) {
            falhar ErroDeValor("fila cheia");
        }
        var fim = (isto.inicio + isto.quantidade) % tamanho(isto.itens);
        isto.itens[fim] = x;
        isto.quantidade += 1;
    }

    sair(): inteiro {
        se isto.quantidade == 0 {
            falhar ErroDeValor("fila vazia");
        }
        var x = isto.itens[isto.inicio];
        isto.inicio = (isto.inicio + 1) % tamanho(isto.itens);
        isto.quantidade -= 1;
        retorna x;
    }
}

var f = novo FilaCircular(3);
f.entrar(1);
f.entrar(2);
f.entrar(3);
escreva(f.sair(), f.sair());
f.entrar(4);
f.entrar(5);
escreva(f.itens, "início:", f.inicio);
escreva(f.sair(), f.sair(), f.sair());
tente {
    f.sair();
} pegue (erro: ErroDeValor) {
    escreva(erro.mensagem);
}
```

```saida
1 2
[4, 5, 3] início: 2
3 4 5
fila vazia
```

Repare em `f.itens`: os valores 4 e 5 ocuparam as posições 0 e 1, que
tinham ficado livres. As duas operações custam O(1).

### Aplicação: simulação de atendimento

```gandr
var fila: texto[] = [];
var eventos = ["chega Ana", "chega Bia", "atende", "chega Caio", "atende", "atende", "atende"];
para cada ev em eventos {
    se ev.comecaCom("chega") {
        fila.adicionar(ev.fatiar(6, tamanho(ev)));
        escreva(ev, "| fila:", fila);
    } senao se fila.vazio() {
        escreva("ninguém para atender");
    } senao {
        escreva("atendendo", fila.remover(0), "| fila:", fila);
    }
}
```

```saida
chega Ana | fila: ["Ana"]
chega Bia | fila: ["Ana", "Bia"]
atendendo Ana | fila: ["Bia"]
chega Caio | fila: ["Bia", "Caio"]
atendendo Bia | fila: ["Caio"]
atendendo Caio | fila: []
ninguém para atender
```

## 25.4 As estruturas prontas

Em `#nivel estruturas`, o módulo `estruturas` oferece `Pilha`, `Fila`,
`Deque` (fila com as duas pontas) e `FilaCircular`, todas genéricas,
percorríveis com `para cada` e desenháveis. Tirar de uma estrutura vazia é o
erro E3009, com explicação:

```gandr
#nivel estruturas
importar { Pilha, Fila, Deque } de estruturas;

var p = novo Pilha<inteiro>();
p.empilhar(1);
p.empilhar(2);
p.empilhar(3);
desenhar(p);
escreva(p.desempilhar(), p.tamanho());

var f = novo Fila<texto>();
f.enfileirar("Ana");
f.enfileirar("Bia");
desenhar(f);
escreva(f.desenfileirar(), f.tamanho());

var d = novo Deque<inteiro>();
d.inserirNoFim(2);
d.inserirNoInicio(1);
d.inserirNoFim(3);
escreva(d);
escreva(d.removerDoInicio(), d.removerDoFim(), d);
```

```saida
┌───┐
│ 3 │ ← topo
├───┤
│ 2 │
├───┤
│ 1 │
└───┘
3 2
         ┌───────┬───────┐
frente → │ "Ana" │ "Bia" │ ← fim
         └───────┴───────┘
Ana 1
Deque[1, 2, 3]
1 3 Deque[2]
```

```gandr erro
#nivel estruturas
importar { Pilha } de estruturas;

var p = novo Pilha<inteiro>();
escreva(p.desempilhar());
```

```erro
erro[E3009]: ErroDeEstrutura: desempilhar de uma pilha vazia
 --> programa.gandr:5:9
  |
5 | escreva(p.desempilhar());
  |         ^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em desempilhar (biblioteca/estruturas.gandr:106:13)
      em principal (programa.gandr:5:9)
  = explicação: a pilha não tem nenhum elemento agora; tirar ou consultar um elemento de uma estrutura vazia é o erro de subfluxo (underflow)
  = sugestão: confira com `vazio()` antes de desempilhar
  = saiba mais: gandr explicar E3009
```

## Exercícios resolvidos

**R25.1** Converta um número decimal para qualquer base de 2 a 16 usando
uma pilha para os restos.

```gandr
funcao converter(n: inteiro, base: inteiro): texto {
    var digitos = "0123456789ABCDEF";
    var pilha: caractere[] = [];
    se n == 0 {
        retorna "0";
    }
    enquanto n > 0 {
        pilha.adicionar(digitos[n % base]);
        n = n / base;
    }
    var r = "";
    enquanto nao pilha.vazio() {
        r += texto(pilha.removerUltimo());
    }
    retorna r;
}

escreva(converter(10, 2), converter(255, 16), converter(64, 8));
```

```saida
1010 FF 100
```

## Exercícios propostos

1. Implemente a pilha com nós ligados (topo = cabeça da lista).
2. Use uma pilha para inverter as palavras de uma frase.
3. Implemente uma fila com duas pilhas, com custo amortizado O(1).
4. Converta uma expressão infixa com `+ - * /` e parênteses para pós-fixa
   (algoritmo de Dijkstra, o "pátio de manobras").
5. Simule uma impressora compartilhada: documentos chegam com número de
   páginas, e a impressora imprime uma página por minuto, em ordem de
   chegada. Mostre quando cada documento termina.

Exercícios com correção automática: `exercicios/estruturas/25_pilhas_e_filas`.

## Resumo

- Pilha: último a entrar, primeiro a sair; empilhar e desempilhar em O(1)
  no fim de um vetor.
- Fila: primeiro a entrar, primeiro a sair; a fila circular e a fila
  ligada fazem as duas operações em O(1).
- Pilhas resolvem balanceamento, expressões pós-fixas e conversão de bases;
  filas modelam atendimento e buscas em largura (capítulo 29).
- `estruturas` traz `Pilha`, `Fila`, `Deque` e `FilaCircular` prontas.
