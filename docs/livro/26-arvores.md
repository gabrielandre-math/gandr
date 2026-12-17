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

// a expressão (2 + 3) * 4
var t = novo Árvore();
t.raiz = novo Nó("*", novo Nó("+", novo Nó("2"), novo Nó("3")), novo Nó("4"));
desenhar(t);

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

escreva("pré-ordem: ", préOrdem(t.raiz));
escreva("em ordem:  ", emOrdem(t.raiz));
escreva("pós-ordem: ", pósOrdem(t.raiz));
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
classe Nó {
    valor: inteiro;
    esquerda: Nó? = nulo;
    direita: Nó? = nulo;

    construtor(valor: inteiro, esquerda: Nó? = nulo, direita: Nó? = nulo) {
        isto.valor = valor;
        isto.esquerda = esquerda;
        isto.direita = direita;
    }
}

função porNíveis(raiz: Nó) {
    var fila: Nó[] = [raiz];
    enquanto não fila.vazio() {
        var nó = fila.remover(0);
        escreva(nó.valor, fim: " ");
        se var esq = nó.esquerda {
            fila.adicionar(esq);
        }
        se var dir = nó.direita {
            fila.adicionar(dir);
        }
    }
    escreva();
}

função altura(n: Nó?): inteiro {
    se var nó = n {
        retorna 1 + máximo(altura(nó.esquerda), altura(nó.direita));
    }
    retorna 0;
}

var topo = novo Nó(1, novo Nó(2, novo Nó(4), novo Nó(5)), novo Nó(3, nulo, novo Nó(6)));
porNíveis(topo);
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

    emOrdem(): inteiro[] {
        var r: inteiro[] = [];
        isto.coletar(isto.raiz, r);
        retorna r;
    }

    privado coletar(n: Nó?, r: inteiro[]) {
        se var nó = n {
            isto.coletar(nó.esquerda, r);
            r.adicionar(nó.valor);
            isto.coletar(nó.direita, r);
        }
    }
}

var abb = novo ABB();
para cada x em [50, 30, 70, 20, 40, 60, 80, 35] {
    abb.inserir(x);
}
desenhar(abb);
escreva(abb.contém(35), abb.contém(55));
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
classe Nó {
    valor: inteiro;
    esquerda: Nó? = nulo;
    direita: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

função inserir(n: Nó?, x: inteiro): Nó {
    se var nó = n {
        se x < nó.valor {
            nó.esquerda = inserir(nó.esquerda, x);
        } senão {
            nó.direita = inserir(nó.direita, x);
        }
        retorna nó;
    }
    retorna novo Nó(x);
}

função emOrdem(n: Nó?): Iterável<inteiro> {
    se var nó = n {
        para cada x em emOrdem(nó.esquerda) { produzir x; }
        produzir nó.valor;
        para cada x em emOrdem(nó.direita) { produzir x; }
    }
}

var árvore: Nó? = nulo;
para cada x em [50, 30, 70, 20, 40, 60, 80, 35] {
    árvore = inserir(árvore, x);
}
para cada x em emOrdem(árvore) {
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
classe Nó {
    valor: inteiro;
    esquerda: Nó? = nulo;
    direita: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

função inserir(n: Nó?, x: inteiro): Nó {
    se var nó = n {
        se x < nó.valor {
            nó.esquerda = inserir(nó.esquerda, x);
        } senão {
            nó.direita = inserir(nó.direita, x);
        }
        retorna nó;
    }
    retorna novo Nó(x);
}

função remover(n: Nó?, x: inteiro): Nó? {
    se var nó = n {
        se x < nó.valor {
            nó.esquerda = remover(nó.esquerda, x);
        } senão se x > nó.valor {
            nó.direita = remover(nó.direita, x);
        } senão {
            se nó.esquerda == nulo {
                retorna nó.direita;
            }
            se nó.direita == nulo {
                retorna nó.esquerda;
            }
            var sucessor = nó.direita!;
            enquanto var menor = sucessor.esquerda {
                sucessor = menor;
            }
            nó.valor = sucessor.valor;
            nó.direita = remover(nó.direita, sucessor.valor);
        }
        retorna nó;
    }
    retorna nulo;
}

@visualizar(como: "árvore")
classe Árvore {
    raiz: Nó? = nulo;
}

var t = novo Árvore();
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
classe Nó {
    valor: inteiro;
    esquerda: Nó? = nulo;
    direita: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

função inserir(n: Nó?, x: inteiro): Nó {
    se var nó = n {
        se x < nó.valor {
            nó.esquerda = inserir(nó.esquerda, x);
        } senão {
            nó.direita = inserir(nó.direita, x);
        }
        retorna nó;
    }
    retorna novo Nó(x);
}

função altura(n: Nó?): inteiro {
    se var nó = n {
        retorna 1 + máximo(altura(nó.esquerda), altura(nó.direita));
    }
    retorna 0;
}

var ordenada: Nó? = nulo;
para i de 1 até 100 {
    ordenada = inserir(ordenada, i);
}
var misturada: Nó? = nulo;
var x = 1;
para i de 1 até 100 {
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
#nível estruturas
importar { ÁrvoreAVL } de estruturas;

var avl = novo ÁrvoreAVL<inteiro>();
para i de 1 até 7 {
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
classe Nó {
    valor: inteiro;
    esquerda: Nó? = nulo;
    direita: Nó? = nulo;

    construtor(valor: inteiro, esquerda: Nó? = nulo, direita: Nó? = nulo) {
        isto.valor = valor;
        isto.esquerda = esquerda;
        isto.direita = direita;
    }
}

função folhas(n: Nó?): inteiro {
    se var nó = n {
        se nó.esquerda == nulo e nó.direita == nulo {
            retorna 1;
        }
        retorna folhas(nó.esquerda) + folhas(nó.direita);
    }
    retorna 0;
}

função soma(n: Nó?): inteiro {
    se var nó = n {
        retorna nó.valor + soma(nó.esquerda) + soma(nó.direita);
    }
    retorna 0;
}

var topo = novo Nó(8, novo Nó(3, novo Nó(1), novo Nó(6)), novo Nó(10, nulo, novo Nó(14)));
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
