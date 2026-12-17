---
titulo: Listas ligadas
parte: Estruturas de dados
resumo: Nós que apontam para o próximo, percorrer com enquanto var, inserir no início e no fim e ver os ponteiros na memória.
livro: 24-listas-ligadas
---

Num vetor, os elementos ficam lado a lado. Numa lista ligada, cada elemento
fica num **nó** separado, que guarda o valor e uma referência para o próximo
nó. O último aponta para `nulo`.

```gandr diagrama=memoria
classe Nó {
    valor: inteiro;
    próximo: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

var a = novo Nó(1);
var b = novo Nó(2);
var c = novo Nó(3);
a.próximo = b;
b.próximo = c;

var atual: Nó? = a;
enquanto var nó = atual {
    escreva(nó.valor, fim: " -> ");
    atual = nó.próximo;
}
escreva("nulo");
```

```saida
1 -> 2 -> 3 -> nulo
```

`enquanto var nó = atual` repete enquanto `atual` não é nulo e já dá o nó sem
`?` dentro do bloco.

## Uma classe Lista

A lista guarda só a referência para o primeiro nó, a cabeça. Inserir no
início é trocar a cabeça; inserir no fim exige andar até o último.

```gandr diagrama=classes
classe Nó {
    valor: inteiro;
    próximo: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

classe Lista {
    privado cabeça: Nó? = nulo;
    tamanho: inteiro = 0;

    inserirNoInício(x: inteiro) {
        var n = novo Nó(x);
        n.próximo = isto.cabeça;
        isto.cabeça = n;
        isto.tamanho += 1;
    }

    inserirNoFim(x: inteiro) {
        var n = novo Nó(x);
        se var c = isto.cabeça {
            var atual = c;
            enquanto var próx = atual.próximo {
                atual = próx;
            }
            atual.próximo = n;
        } senão {
            isto.cabeça = n;
        }
        isto.tamanho += 1;
    }

    contém(x: inteiro): lógico {
        var atual = isto.cabeça;
        enquanto var nó = atual {
            se nó.valor == x {
                retorna verdadeiro;
            }
            atual = nó.próximo;
        }
        retorna falso;
    }

    paraTexto(): texto {
        var partes: texto[] = [];
        var atual = isto.cabeça;
        enquanto var nó = atual {
            partes.adicionar(texto(nó.valor));
            atual = nó.próximo;
        }
        retorna "[" + partes.juntar(" -> ") + "]";
    }
}

var l = novo Lista();
l.inserirNoFim(2);
l.inserirNoFim(3);
l.inserirNoInício(1);
escreva(l, l.tamanho, l.contém(3), l.contém(9));
```

```saida
[1 -> 2 -> 3] 3 verdadeiro falso
```

## Vetor ou lista ligada

| Operação | Vetor | Lista ligada |
|---|---|---|
| ler a posição `i` | imediato | anda `i` nós |
| inserir no início | desloca todos | imediato |
| inserir no fim | imediato | anda até o fim (ou guarda o último) |
| procurar um valor | percorre | percorre |

## Erros comuns

Ler um campo de um `Nó?` sem conferir se é nulo:

```gandr erro
classe Nó {
    valor: inteiro;
    próximo: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

var a = novo Nó(1);
escreva(a.próximo.valor);
```

```erro
erro[E2009]: o valor pode ser nulo (Nó?)
  --> programa.gandr:11:9
   |
11 | escreva(a.próximo.valor);
   |         ^^^^^^^^^ isto é Nó?
   |
   = explicação: antes de ler `.valor`, é preciso saber que o valor não é nulo
   = sugestão: confira com `se x != nulo { ... }`, use `x?.valor` ou desembrulhe com `x!.valor`
   = saiba mais: gandr explicar E2009

1 erro encontrado; o programa não foi executado.
```
