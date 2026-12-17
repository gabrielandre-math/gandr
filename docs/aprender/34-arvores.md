---
titulo: Árvores
parte: Estruturas de dados
resumo: Árvores binárias com nós de dois filhos, os três percursos recursivos, altura e a árvore binária de busca.
livro: 26-arvores
---

Uma árvore binária é feita de nós com até dois filhos, `esquerda` e
`direita`. O nó do topo é a **raiz**; os nós sem filhos são **folhas**. Uma
expressão como `(2 + 3) * 4` vira uma árvore naturalmente.

```gandr
classe Nó {
    valor: texto;
    esquerda: Nó? = nulo;
    direita: Nó? = nulo;

    construtor(valor: texto, esquerda: Nó? = nulo, direita: Nó? = nulo) {
        isto.valor = valor;
        isto.esquerda = esquerda;
        isto.direita = direita;
    }
}

@visualizar(como: "árvore")
classe Árvore {
    raiz: Nó? = nulo;
}

var t = novo Árvore();
t.raiz = novo Nó("*", novo Nó("+", novo Nó("2"), novo Nó("3")), novo Nó("4"));
desenhar(t);
```

```saida
    *
  ┌─┴─┐
  +   4
┌─┴─┐
2   3
```

`@visualizar(como: "árvore")` ensina o `desenhar` a mostrar a classe como
árvore.

## Percursos

Visitar todos os nós é recursivo: trate o nó e chame a mesma função nos dois
filhos. A ordem em que o nó é tratado dá nome ao percurso.

```gandr
classe Nó {
    valor: texto;
    esquerda: Nó? = nulo;
    direita: Nó? = nulo;

    construtor(valor: texto, esquerda: Nó? = nulo, direita: Nó? = nulo) {
        isto.valor = valor;
        isto.esquerda = esquerda;
        isto.direita = direita;
    }
}

função préOrdem(n: Nó?): texto {
    se var nó = n {
        retorna nó.valor + " " + préOrdem(nó.esquerda) + préOrdem(nó.direita);
    }
    retorna "";
}

função emOrdem(n: Nó?): texto {
    se var nó = n {
        retorna emOrdem(nó.esquerda) + nó.valor + " " + emOrdem(nó.direita);
    }
    retorna "";
}

função pósOrdem(n: Nó?): texto {
    se var nó = n {
        retorna pósOrdem(nó.esquerda) + pósOrdem(nó.direita) + nó.valor + " ";
    }
    retorna "";
}

var expr = novo Nó("*", novo Nó("+", novo Nó("2"), novo Nó("3")), novo Nó("4"));
escreva("pré-ordem: ", préOrdem(expr));
escreva("em ordem:  ", emOrdem(expr));
escreva("pós-ordem: ", pósOrdem(expr));
```

```saida
pré-ordem:  * + 2 3 4
em ordem:   2 + 3 * 4
pós-ordem:  2 3 + 4 *
```

| Percurso | Ordem | Uso típico |
|---|---|---|
| pré-ordem | nó, esquerda, direita | copiar a árvore |
| em ordem | esquerda, nó, direita | listar uma árvore de busca em ordem |
| pós-ordem | esquerda, direita, nó | calcular a expressão, apagar a árvore |

## Árvore binária de busca

Numa árvore de busca, tudo à esquerda de um nó é menor que ele e tudo à
direita é maior. Para procurar, basta descer comparando: metade da árvore é
descartada a cada passo, quando ela está equilibrada.

```gandr
classe Nó {
    valor: inteiro;
    esquerda: Nó? = nulo;
    direita: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

@visualizar(como: "árvore")
classe ABB {
    raiz: Nó? = nulo;

    inserir(x: inteiro) {
        isto.raiz = isto.inserirEm(isto.raiz, x);
    }

    privado inserirEm(n: Nó?, x: inteiro): Nó {
        se var nó = n {
            se x < nó.valor {
                nó.esquerda = isto.inserirEm(nó.esquerda, x);
            } senão se x > nó.valor {
                nó.direita = isto.inserirEm(nó.direita, x);
            }
            retorna nó;
        }
        retorna novo Nó(x);
    }

    contém(x: inteiro): lógico {
        var atual = isto.raiz;
        enquanto var nó = atual {
            se x == nó.valor {
                retorna verdadeiro;
            }
            atual = se x < nó.valor { nó.esquerda } senão { nó.direita };
        }
        retorna falso;
    }
}

var a = novo ABB();
para cada x em [50, 30, 70, 20, 40, 60, 80] {
    a.inserir(x);
}
desenhar(a);
escreva(a.contém(60), a.contém(65));
```

```saida
       50
  ┌────┴────┐
  30        70
┌─┴──┐    ┌─┴──┐
20   40   60   80
verdadeiro falso
```

## Erros comuns

Esquecer o caso do nó nulo faz a recursão ler campo de nada:

```gandr erro
classe Nó {
    valor: inteiro;
    esquerda: Nó? = nulo;
    direita: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

função total(n: Nó?): inteiro {
    retorna n.valor + total(n.esquerda) + total(n.direita);
}

escreva(total(novo Nó(1)));
```

```erro
erro[E2009]: o valor pode ser nulo (Nó?)
  --> programa.gandr:12:13
   |
12 |     retorna n.valor + total(n.esquerda) + total(n.direita);
   |             ^ isto é Nó?
   |
   = explicação: antes de ler `.valor`, é preciso saber que o valor não é nulo
   = sugestão: confira com `se x != nulo { ... }`, use `x?.valor` ou desembrulhe com `x!.valor`
   = saiba mais: gandr explicar E2009

erro[E2009]: o valor pode ser nulo (Nó?)
  --> programa.gandr:12:29
   |
12 |     retorna n.valor + total(n.esquerda) + total(n.direita);
   |                             ^ isto é Nó?
   |
   = explicação: antes de ler `.esquerda`, é preciso saber que o valor não é nulo
   = sugestão: confira com `se x != nulo { ... }`, use `x?.esquerda` ou desembrulhe com `x!.esquerda`
   = saiba mais: gandr explicar E2009

erro[E2009]: o valor pode ser nulo (Nó?)
  --> programa.gandr:12:49
   |
12 |     retorna n.valor + total(n.esquerda) + total(n.direita);
   |                                                 ^ isto é Nó?
   |
   = explicação: antes de ler `.direita`, é preciso saber que o valor não é nulo
   = sugestão: confira com `se x != nulo { ... }`, use `x?.direita` ou desembrulhe com `x!.direita`
   = saiba mais: gandr explicar E2009

3 erros encontrados; o programa não foi executado.
```
