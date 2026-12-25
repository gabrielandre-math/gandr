---
titulo: Árvores
parte: Estruturas de dados
resumo: Árvores binárias com nós de dois filhos, os três percursos recursivos, altura e a árvore binária de busca.
livro: 26-arvores
---

Uma árvore binária é feita de nós com até dois filhos, `esquerda` e
`direita`. O nó do topo é a **raiz**; os nós sem filhos são **folhas**. Uma
expressão como `(2 + 3) * 4` pode ser representada como árvore.

```gandr
classe No {
    valor: texto;
    esquerda: No? = nulo;
    direita: No? = nulo;

    construtor(valor: texto, esquerda: No? = nulo, direita: No? = nulo) {
        isto.valor = valor;
        isto.esquerda = esquerda;
        isto.direita = direita;
    }
}

@visualizar(como: "árvore")
classe Arvore {
    raiz: No? = nulo;
}

var t = novo Arvore();
t.raiz = novo No("*", novo No("+", novo No("2"), novo No("3")), novo No("4"));
desenhar(t);
```

```saida
    *
  ┌─┴─┐
  +   4
┌─┴─┐
2   3
```

`@visualizar(como: "árvore")` faz o `desenhar` mostrar a classe como árvore.

## Percursos

Visitar todos os nós é recursivo: trate o nó e chame a mesma função nos dois
filhos. A ordem em que o nó é tratado dá nome ao percurso.

```gandr
classe No {
    valor: texto;
    esquerda: No? = nulo;
    direita: No? = nulo;

    construtor(valor: texto, esquerda: No? = nulo, direita: No? = nulo) {
        isto.valor = valor;
        isto.esquerda = esquerda;
        isto.direita = direita;
    }
}

funcao preOrdem(n: No?): texto {
    se var no = n {
        retorna no.valor + " " + preOrdem(no.esquerda) + preOrdem(no.direita);
    }
    retorna "";
}

funcao emOrdem(n: No?): texto {
    se var no = n {
        retorna emOrdem(no.esquerda) + no.valor + " " + emOrdem(no.direita);
    }
    retorna "";
}

funcao posOrdem(n: No?): texto {
    se var no = n {
        retorna posOrdem(no.esquerda) + posOrdem(no.direita) + no.valor + " ";
    }
    retorna "";
}

var expr = novo No("*", novo No("+", novo No("2"), novo No("3")), novo No("4"));
escreva("pré-ordem: ", preOrdem(expr));
escreva("em ordem:  ", emOrdem(expr));
escreva("pós-ordem: ", posOrdem(expr));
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
classe No {
    valor: inteiro;
    esquerda: No? = nulo;
    direita: No? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

@visualizar(como: "árvore")
classe ABB {
    raiz: No? = nulo;

    inserir(x: inteiro) {
        isto.raiz = isto.inserirEm(isto.raiz, x);
    }

    privado inserirEm(n: No?, x: inteiro): No {
        se var no = n {
            se x < no.valor {
                no.esquerda = isto.inserirEm(no.esquerda, x);
            } senao se x > no.valor {
                no.direita = isto.inserirEm(no.direita, x);
            }
            retorna no;
        }
        retorna novo No(x);
    }

    contem(x: inteiro): logico {
        var atual = isto.raiz;
        enquanto var no = atual {
            se x == no.valor {
                retorna verdadeiro;
            }
            atual = se x < no.valor { no.esquerda } senao { no.direita };
        }
        retorna falso;
    }
}

var a = novo ABB();
para cada x em [50, 30, 70, 20, 40, 60, 80] {
    a.inserir(x);
}
desenhar(a);
escreva(a.contem(60), a.contem(65));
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

Se você esquecer o caso do nó nulo, a recursão tenta ler o campo de um nó que não existe:

```gandr erro
classe No {
    valor: inteiro;
    esquerda: No? = nulo;
    direita: No? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

funcao total(n: No?): inteiro {
    retorna n.valor + total(n.esquerda) + total(n.direita);
}

escreva(total(novo No(1)));
```

```erro
erro[E2009]: o valor pode ser nulo (No?)
  --> programa.gandr:12:13
   |
12 |     retorna n.valor + total(n.esquerda) + total(n.direita);
   |             ^ isto é No?
   |
   = explicação: antes de ler `.valor`, é preciso saber que o valor não é nulo
   = sugestão: confira com `se x != nulo { ... }`, use `x?.valor` ou desembrulhe com `x!.valor`
   = saiba mais: gandr explicar E2009

erro[E2009]: o valor pode ser nulo (No?)
  --> programa.gandr:12:29
   |
12 |     retorna n.valor + total(n.esquerda) + total(n.direita);
   |                             ^ isto é No?
   |
   = explicação: antes de ler `.esquerda`, é preciso saber que o valor não é nulo
   = sugestão: confira com `se x != nulo { ... }`, use `x?.esquerda` ou desembrulhe com `x!.esquerda`
   = saiba mais: gandr explicar E2009

erro[E2009]: o valor pode ser nulo (No?)
  --> programa.gandr:12:49
   |
12 |     retorna n.valor + total(n.esquerda) + total(n.direita);
   |                                                 ^ isto é No?
   |
   = explicação: antes de ler `.direita`, é preciso saber que o valor não é nulo
   = sugestão: confira com `se x != nulo { ... }`, use `x?.direita` ou desembrulhe com `x!.direita`
   = saiba mais: gandr explicar E2009

3 erros encontrados; o programa não foi executado.
```
