# Capítulo 26. Árvores

> **Objetivos.** Entender a terminologia de árvores (raiz, filhos, folhas,
> altura); percorrer árvores binárias em pré-ordem, em ordem, pós-ordem e
> por níveis; implementar a árvore binária de busca com inserção, busca e
> remoção; entender por que o balanceamento importa; e desenhar árvores.

## 26.1 Terminologia

Uma **árvore** é uma estrutura hierárquica: um nó especial, a **raiz**, e
cada nó com zero ou mais **filhos**. Nós sem filhos são **folhas**. A
**altura** é o número de níveis do caminho mais longo da raiz até uma folha.
Pastas de um computador, o sumário de um livro e a árvore de chamadas de uma
recursão são árvores. Numa árvore **binária**, cada nó tem no máximo dois
filhos: o **esquerdo** e o **direito**.

## 26.2 Árvore binária e percursos

Com `@visualizar(como: "árvore")` e os campos `raiz`, `valor`, `esquerda` e
`direita`, `desenhar` mostra a árvore de cima para baixo:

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

// a expressão (2 + 3) * 4
var t = novo Arvore();
t.raiz = novo No("*", novo No("+", novo No("2"), novo No("3")), novo No("4"));
desenhar(t);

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

escreva("pré-ordem: ", preOrdem(t.raiz));
escreva("em ordem:  ", emOrdem(t.raiz));
escreva("pós-ordem: ", posOrdem(t.raiz));
```

```saida
    *
  ┌─┴─┐
  +   4
┌─┴─┐
2   3
pré-ordem:  * + 2 3 4
em ordem:   2 + 3 * 4
pós-ordem:  2 3 + 4 *
```

Os três percursos visitam todos os nós, recursivamente, e diferem só no
momento em que o nó é visitado em relação aos filhos: antes (pré), entre
(em ordem) ou depois (pós). A pós-ordem de uma árvore de expressão dá a
notação pós-fixa do capítulo 25.

O percurso **por níveis** (em largura) usa uma fila:

```gandr
classe No {
    valor: inteiro;
    esquerda: No? = nulo;
    direita: No? = nulo;

    construtor(valor: inteiro, esquerda: No? = nulo, direita: No? = nulo) {
        isto.valor = valor;
        isto.esquerda = esquerda;
        isto.direita = direita;
    }
}

funcao porNiveis(raiz: No) {
    var fila: No[] = [raiz];
    enquanto nao fila.vazio() {
        var no = fila.remover(0);
        escreva(no.valor, fim: " ");
        se var esq = no.esquerda {
            fila.adicionar(esq);
        }
        se var dir = no.direita {
            fila.adicionar(dir);
        }
    }
    escreva();
}

funcao altura(n: No?): inteiro {
    se var no = n {
        retorna 1 + maximo(altura(no.esquerda), altura(no.direita));
    }
    retorna 0;
}

var topo = novo No(1, novo No(2, novo No(4), novo No(5)), novo No(3, nulo, novo No(6)));
porNiveis(topo);
escreva("altura:", altura(topo));
```

```saida
1 2 3 4 5 6
altura: 3
```

## 26.3 Árvore binária de busca

Uma **árvore binária de busca** (ABB) mantém uma regra em todos os nós: os
valores à esquerda são menores, e os da direita, maiores. A busca então
desce por um caminho só, descartando uma subárvore a cada passo, como a busca
binária faz com o vetor.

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

    emOrdem(): inteiro[] {
        var r: inteiro[] = [];
        isto.coletar(isto.raiz, r);
        retorna r;
    }

    privado coletar(n: No?, r: inteiro[]) {
        se var no = n {
            isto.coletar(no.esquerda, r);
            r.adicionar(no.valor);
            isto.coletar(no.direita, r);
        }
    }
}

var abb = novo ABB();
para cada x em [50, 30, 70, 20, 40, 60, 80, 35] {
    abb.inserir(x);
}
desenhar(abb);
escreva(abb.contem(35), abb.contem(55));
escreva(abb.emOrdem());
```

```saida
       50
  ┌────┴────┐
  30        70
┌─┴──┐    ┌─┴──┐
20   40   60   80
   ┌─┘
   35
verdadeiro falso
[20, 30, 35, 40, 50, 60, 70, 80]
```

O percurso em ordem de uma ABB sai **ordenado**: inserir tudo numa ABB e
percorrer em ordem é um método de ordenação.

O `emOrdem` acima monta o vetor inteiro antes de devolver. Com um gerador
(capítulo 18), o percurso entrega um valor de cada vez, e quem percorre pode
parar no meio sem visitar o resto da árvore:

```gandr
classe No {
    valor: inteiro;
    esquerda: No? = nulo;
    direita: No? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

funcao inserir(n: No?, x: inteiro): No {
    se var no = n {
        se x < no.valor {
            no.esquerda = inserir(no.esquerda, x);
        } senao {
            no.direita = inserir(no.direita, x);
        }
        retorna no;
    }
    retorna novo No(x);
}

funcao emOrdem(n: No?): Iteravel<inteiro> {
    se var no = n {
        para cada x em emOrdem(no.esquerda) { produzir x; }
        produzir no.valor;
        para cada x em emOrdem(no.direita) { produzir x; }
    }
}

var arvore: No? = nulo;
para cada x em [50, 30, 70, 20, 40, 60, 80, 35] {
    arvore = inserir(arvore, x);
}
para cada x em emOrdem(arvore) {
    se x > 50 { sustar; }
    escreva(x, fim: " ");
}
escreva();
```

```saida
20 30 35 40 50 
```

### Remoção

Remover uma folha é fácil; um nó com um filho só é trocado pelo filho. Um nó
com dois filhos é trocado pelo **sucessor** (o menor valor da subárvore
direita), que depois é removido de lá:

```gandr
classe No {
    valor: inteiro;
    esquerda: No? = nulo;
    direita: No? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

funcao inserir(n: No?, x: inteiro): No {
    se var no = n {
        se x < no.valor {
            no.esquerda = inserir(no.esquerda, x);
        } senao {
            no.direita = inserir(no.direita, x);
        }
        retorna no;
    }
    retorna novo No(x);
}

funcao remover(n: No?, x: inteiro): No? {
    se var no = n {
        se x < no.valor {
            no.esquerda = remover(no.esquerda, x);
        } senao se x > no.valor {
            no.direita = remover(no.direita, x);
        } senao {
            se no.esquerda == nulo {
                retorna no.direita;
            }
            se no.direita == nulo {
                retorna no.esquerda;
            }
            var sucessor = no.direita!;
            enquanto var menor = sucessor.esquerda {
                sucessor = menor;
            }
            no.valor = sucessor.valor;
            no.direita = remover(no.direita, sucessor.valor);
        }
        retorna no;
    }
    retorna nulo;
}

@visualizar(como: "árvore")
classe Arvore {
    raiz: No? = nulo;
}

var t = novo Arvore();
para cada x em [50, 30, 70, 20, 40, 60, 80] {
    t.raiz = inserir(t.raiz, x);
}
t.raiz = remover(t.raiz, 30);
t.raiz = remover(t.raiz, 50);
desenhar(t);
```

```saida
      60
  ┌───┴────┐
  40       70
┌─┘        └─┐
20           80
```

## 26.4 Balanceamento

Busca, inserção e remoção numa ABB custam O(altura). Numa árvore
**balanceada**, a altura é cerca de log₂ n; mas inserir valores já ordenados
cria uma árvore que é, na prática, uma lista, com altura n:

```gandr
classe No {
    valor: inteiro;
    esquerda: No? = nulo;
    direita: No? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

funcao inserir(n: No?, x: inteiro): No {
    se var no = n {
        se x < no.valor {
            no.esquerda = inserir(no.esquerda, x);
        } senao {
            no.direita = inserir(no.direita, x);
        }
        retorna no;
    }
    retorna novo No(x);
}

funcao altura(n: No?): inteiro {
    se var no = n {
        retorna 1 + maximo(altura(no.esquerda), altura(no.direita));
    }
    retorna 0;
}

var ordenada: No? = nulo;
para i de 1 ate 100 {
    ordenada = inserir(ordenada, i);
}
var misturada: No? = nulo;
var x = 1;
para i de 1 ate 100 {
    x = (x * 37) % 101;
    misturada = inserir(misturada, x);
}
escreva("inserindo em ordem: altura", altura(ordenada));
escreva("inserindo misturado: altura", altura(misturada));
```

```saida
inserindo em ordem: altura 100
inserindo misturado: altura 11
```

As árvores **AVL** e **rubro-negras** resolvem isso: depois de cada
inserção, elas fazem **rotações** que mantêm a altura em O(log n). O módulo
`estruturas` tem as duas, e `desenhar` mostra as rotações acontecendo:

```gandr
#nivel estruturas
importar { ArvoreAVL } de estruturas;

var avl = novo ArvoreAVL<inteiro>();
para i de 1 ate 7 {
    avl.inserir(i);
}
desenhar(avl);
escreva("altura:", avl.altura());
```

```saida
            4 (3)
      ┌───────┴───────┐
    2 (2)           6 (2)
  ┌───┴───┐       ┌───┴───┐
1 (1)   3 (1)   5 (1)   7 (1)
altura: 3
```

Os mesmos sete valores em ordem, que numa ABB simples dariam altura 7,
ficaram numa árvore perfeita de altura 3.

## Exercícios resolvidos

**R26.1** Conte as folhas de uma árvore e some os valores dos nós.

```gandr
classe No {
    valor: inteiro;
    esquerda: No? = nulo;
    direita: No? = nulo;

    construtor(valor: inteiro, esquerda: No? = nulo, direita: No? = nulo) {
        isto.valor = valor;
        isto.esquerda = esquerda;
        isto.direita = direita;
    }
}

funcao folhas(n: No?): inteiro {
    se var no = n {
        se no.esquerda == nulo e no.direita == nulo {
            retorna 1;
        }
        retorna folhas(no.esquerda) + folhas(no.direita);
    }
    retorna 0;
}

funcao soma(n: No?): inteiro {
    se var no = n {
        retorna no.valor + soma(no.esquerda) + soma(no.direita);
    }
    retorna 0;
}

var topo = novo No(8, novo No(3, novo No(1), novo No(6)), novo No(10, nulo, novo No(14)));
escreva("folhas:", folhas(topo), "soma:", soma(topo));
```

```saida
folhas: 3 soma: 42
```

## Exercícios propostos

1. Ache o menor e o maior valor de uma ABB.
2. Diga se uma árvore binária é uma ABB válida.
3. Conte quantos nós de uma árvore têm exatamente um filho.
4. Mostre os valores de uma ABB que estão entre `a` e `b`, em ordem,
   visitando o mínimo de nós possível.
5. Construa uma ABB balanceada a partir de um vetor ordenado (a raiz é o
   elemento do meio).

Exercícios com correção automática: `exercicios/estruturas/26_arvores`.

## Resumo

- Árvores têm raiz, filhos e folhas; a altura é o caminho mais longo.
- Pré-ordem, em ordem e pós-ordem são recursivos; o percurso por níveis usa
  uma fila.
- Numa ABB, menores à esquerda e maiores à direita; busca, inserção e
  remoção custam O(altura), e o percurso em ordem sai ordenado.
- Sem balanceamento a altura pode chegar a n; AVL e rubro-negra garantem
  O(log n).
