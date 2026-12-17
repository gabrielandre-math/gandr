---
titulo: Pilhas e filas
parte: Estruturas de dados
resumo: Pilha (o último a entrar sai primeiro) e fila (o primeiro a entrar sai primeiro), escritas à mão e as prontas do módulo estruturas.
livro: 25-pilhas-e-filas
---

Pilha e fila são vetores com uma regra de uso. Na **pilha**, só se mexe no
topo: o último que entra é o primeiro que sai, como pratos empilhados. Na
**fila**, entra-se pelo fim e sai-se pela frente, como a fila do banco.

## Pilha escrita à mão

```gandr
classe Pilha<T> {
    privado itens: T[] = [];

    empilhar(x: T) {
        isto.itens.adicionar(x);
    }

    desempilhar(): T {
        se isto.itens.vazio() {
            falhar ErroDeValor("pilha vazia");
        }
        retorna isto.itens.removerUltimo();
    }

    vazia(): logico {
        retorna isto.itens.vazio();
    }
}

funcao balanceado(expressao: texto): logico {
    var abertos = novo Pilha<caractere>();
    var par = {`)`: `(`, `]`: `[`, `}`: `{`};
    para cada c em expressao {
        se c == `(` ou c == `[` ou c == `{` {
            abertos.empilhar(c);
        } senao se c em par {
            se abertos.vazia() ou abertos.desempilhar() != par[c] {
                retorna falso;
            }
        }
    }
    retorna abertos.vazia();
}

escreva(balanceado("(a + b) * [c - {d}]"), balanceado("(a + b]"), balanceado("(("));
```

```saida
verdadeiro falso falso
```

Conferir se parênteses fecham na ordem certa é o exemplo clássico de pilha:
cada fecha precisa casar com o último que abriu.

## Fila escrita à mão

```gandr
classe Fila<T> {
    privado itens: T[] = [];

    entrar(x: T) {
        isto.itens.adicionar(x);
    }

    sair(): T {
        retorna isto.itens.remover(0);
    }

    vazia(): logico {
        retorna isto.itens.vazio();
    }
}

var atendimento = novo Fila<texto>();
para cada nome em ["Ana", "Bia", "Caio"] {
    atendimento.entrar(nome);
}
enquanto nao atendimento.vazia() {
    escreva("atendendo", atendimento.sair());
}
```

```saida
atendendo Ana
atendendo Bia
atendendo Caio
```

`remover(0)` desloca todos os outros elementos uma posição, então cada
`sair` custa proporcional ao tamanho da fila. A `Fila` pronta não tem esse
custo.

## As prontas

Com `#nivel estruturas`, o módulo `estruturas` traz `Pilha`, `Fila`, `Deque`
e `FilaCircular`, genéricas e desenháveis.

```gandr
#nivel estruturas
importar { Pilha, Fila } de estruturas;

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
```

## Erros comuns

Tirar de uma estrutura vazia:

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
