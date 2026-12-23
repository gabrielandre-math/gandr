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
classe No {
    valor: inteiro;
    proximo: No? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

var a = novo No(1);
var b = novo No(2);
var c = novo No(3);
a.proximo = b;
b.proximo = c;

var atual: No? = a;
enquanto var no = atual {
    escreva(no.valor, fim: " -> ");
    atual = no.proximo;
}
escreva("nulo");
```

```saida
1 -> 2 -> 3 -> nulo
```

`enquanto var no = atual` repete enquanto `atual` não é nulo e já dá o nó sem
`?` dentro do bloco.

## Uma classe Lista

A lista guarda só a referência para o primeiro nó, a cabeça. Inserir no
início é trocar a cabeça; inserir no fim exige andar até o último.

```gandr diagrama=classes
classe No {
    valor: inteiro;
    proximo: No? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

classe Lista {
    privado cabeca: No? = nulo;
    tamanho: inteiro = 0;

    inserirNoInicio(x: inteiro) {
        var n = novo No(x);
        n.proximo = isto.cabeca;
        isto.cabeca = n;
        isto.tamanho += 1;
    }

    inserirNoFim(x: inteiro) {
        var n = novo No(x);
        se var c = isto.cabeca {
            var atual = c;
            enquanto var prox = atual.proximo {
                atual = prox;
            }
            atual.proximo = n;
        } senao {
            isto.cabeca = n;
        }
        isto.tamanho += 1;
    }

    contem(x: inteiro): logico {
        var atual = isto.cabeca;
        enquanto var no = atual {
            se no.valor == x {
                retorna verdadeiro;
            }
            atual = no.proximo;
        }
        retorna falso;
    }

    paraTexto(): texto {
        var partes: texto[] = [];
        var atual = isto.cabeca;
        enquanto var no = atual {
            partes.adicionar(texto(no.valor));
            atual = no.proximo;
        }
        retorna "[" + partes.juntar(" -> ") + "]";
    }
}

var l = novo Lista();
l.inserirNoFim(2);
l.inserirNoFim(3);
l.inserirNoInicio(1);
escreva(l, l.tamanho, l.contem(3), l.contem(9));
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

Ler um campo de um `No?` sem conferir se é nulo:

```gandr erro
classe No {
    valor: inteiro;
    proximo: No? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

var a = novo No(1);
escreva(a.proximo.valor);
```

```erro
erro[E2009]: o valor pode ser nulo (No?)
  --> programa.gandr:11:9
   |
11 | escreva(a.proximo.valor);
   |         ^^^^^^^^^ isto é No?
   |
   = explicação: antes de ler `.valor`, é preciso saber que o valor não é nulo
   = sugestão: confira com `se x != nulo { ... }`, use `x?.valor` ou desembrulhe com `x!.valor`
   = saiba mais: gandr explicar E2009

1 erro encontrado; o programa não foi executado.
```
