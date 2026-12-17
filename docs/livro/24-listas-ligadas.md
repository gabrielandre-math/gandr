# Capítulo 24. Listas ligadas

> **Objetivos.** Entender a diferença entre guardar elementos lado a lado
> (vetor) e encadeados por referências (lista ligada); implementar inserção,
> busca e remoção numa lista simplesmente ligada; desenhar a lista com
> `desenhar`; conhecer as listas duplamente ligadas e circulares; e usar as
> listas do módulo `estruturas`.

## 24.1 Vetor ou lista

Num vetor, os elementos ficam lado a lado na memória. Isso torna o acesso por
posição instantâneo (O(1)), mas inserir no começo obriga a deslocar todos os
outros (O(n)). Numa **lista ligada**, cada elemento fica num **nó** que guarda
o valor e uma referência para o próximo nó. Inserir no começo é só criar um nó
e ajustar uma referência (O(1)), mas chegar à posição `i` exige andar `i` nós
(O(n)).

| Operação | Vetor | Lista ligada |
|---|---|---|
| acessar a posição `i` | O(1) | O(n) |
| inserir ou remover no início | O(n) | O(1) |
| inserir no fim | O(1) (em média) | O(1) com referência para a cauda |
| buscar um valor | O(n) | O(n) |

## 24.2 O nó

```gandr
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

`próximo: Nó?` é uma referência **opcional**: pode apontar para outro nó ou
ser `nulo`, que marca o fim da lista. O laço `enquanto var nó = atual` repete
enquanto `atual` não for nulo, e dentro dele `nó` já é um `Nó` (sem o `?`),
então `nó.valor` pode ser lido sem medo. Esquecer de tratar o nulo é o erro
mais comum com listas, e o Gandr o pega antes de rodar:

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

## 24.3 Uma lista completa

A classe `Lista` guarda a referência para o primeiro nó (a **cabeça**). A
marca `@visualizar(como: "lista")` diz ao `desenhar` como mostrar a classe:
ele procura os campos `cabeça`, `valor` e `próximo`.

```gandr
classe Nó {
    valor: inteiro;
    próximo: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

@visualizar(como: "lista")
classe Lista {
    cabeça: Nó? = nulo;
    tamanho: inteiro = 0;

    inserirNoInício(x: inteiro) {
        var n = novo Nó(x);
        n.próximo = isto.cabeça;
        isto.cabeça = n;
        isto.tamanho += 1;
    }

    inserirNoFim(x: inteiro) {
        var n = novo Nó(x);
        se isto.cabeça == nulo {
            isto.cabeça = n;
        } senão {
            var atual = isto.cabeça!;
            enquanto var próx = atual.próximo {
                atual = próx;
            }
            atual.próximo = n;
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

    remover(x: inteiro): lógico {
        se var c = isto.cabeça {
            se c.valor == x {
                isto.cabeça = c.próximo;
                isto.tamanho -= 1;
                retorna verdadeiro;
            }
            var anterior = c;
            enquanto var nó = anterior.próximo {
                se nó.valor == x {
                    anterior.próximo = nó.próximo;
                    isto.tamanho -= 1;
                    retorna verdadeiro;
                }
                anterior = nó;
            }
        }
        retorna falso;
    }
}

var l = novo Lista();
l.inserirNoFim(2);
l.inserirNoFim(3);
l.inserirNoInício(1);
l.inserirNoFim(4);
desenhar(l);
escreva(l.contém(3), l.contém(9), l.tamanho);
l.remover(3);
l.remover(1);
desenhar(l);
```

```saida
cabeça
  ↓
┌───┐   ┌───┐   ┌───┐   ┌───┐
│ 1 │──▶│ 2 │──▶│ 3 │──▶│ 4 │──▶ nulo
└───┘   └───┘   └───┘   └───┘
verdadeiro falso 4
cabeça
  ↓
┌───┐   ┌───┐
│ 2 │──▶│ 4 │──▶ nulo
└───┘   └───┘
```

Para remover um nó do meio, basta fazer o anterior "pular" o nó removido:
`anterior.próximo = nó.próximo`. O nó que ficou sem nenhuma referência é
recolhido automaticamente pela máquina.

`destacar(estrutura, rótulo, valor)` marca um nó no próximo desenho, útil
para mostrar onde um algoritmo está:

```gandr
classe Nó {
    valor: inteiro;
    próximo: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

@visualizar(como: "lista")
classe Lista {
    cabeça: Nó? = nulo;
}

var l = novo Lista();
para cada x em [30, 20, 10] {
    var n = novo Nó(x);
    n.próximo = l.cabeça;
    l.cabeça = n;
}
destacar(l, "atual", l.cabeça!.próximo);
desenhar(l);
```

```saida
cabeça
   ↓
┌────┐   ┌─────┐   ┌────┐
│ 10 │──▶│ ●20 │──▶│ 30 │──▶ nulo
└────┘   └─────┘   └────┘
● atual
```

## 24.4 Invertendo uma lista

Um exercício clássico: inverter a lista no lugar, sem criar nós novos, com
três referências (`anterior`, `atual` e `próximo`).

```gandr
classe Nó {
    valor: inteiro;
    próximo: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

@visualizar(como: "lista")
classe Lista {
    cabeça: Nó? = nulo;

    inverter() {
        var anterior: Nó? = nulo;
        var atual = isto.cabeça;
        enquanto var nó = atual {
            var seguinte = nó.próximo;
            nó.próximo = anterior;
            anterior = nó;
            atual = seguinte;
        }
        isto.cabeça = anterior;
    }
}

var l = novo Lista();
para cada x em [4, 3, 2, 1] {
    var n = novo Nó(x);
    n.próximo = l.cabeça;
    l.cabeça = n;
}
desenhar(l);
l.inverter();
desenhar(l);
```

```saida
cabeça
  ↓
┌───┐   ┌───┐   ┌───┐   ┌───┐
│ 1 │──▶│ 2 │──▶│ 3 │──▶│ 4 │──▶ nulo
└───┘   └───┘   └───┘   └───┘
cabeça
  ↓
┌───┐   ┌───┐   ┌───┐   ┌───┐
│ 4 │──▶│ 3 │──▶│ 2 │──▶│ 1 │──▶ nulo
└───┘   └───┘   └───┘   └───┘
```

## 24.5 Duplamente ligadas e circulares

Numa lista **duplamente ligada**, cada nó também aponta para o **anterior**,
e a lista guarda a **cauda**. Isso permite andar nos dois sentidos e remover
um nó conhecido em O(1), ao custo de uma referência a mais por nó. Numa lista
**circular**, o último nó aponta de volta para o primeiro.

Em `#nível estruturas`, o módulo `estruturas` traz `ListaLigada`,
`ListaDuplamenteLigada` e `ListaCircular` prontas, genéricas e desenháveis:

```gandr
#nível estruturas
importar { ListaLigada, ListaDuplamenteLigada } de estruturas;

var l = novo ListaLigada<inteiro>();
para cada x em [1, 2, 3] {
    l.inserirNoFim(x);
}
l.inserirNoInício(0);
escreva(l, "tamanho", l.tamanho(), "l[2] =", l[2]);
desenhar(l);

var d = novo ListaDuplamenteLigada<texto>();
para cada dia em ["seg", "ter", "qua"] {
    d.adicionar(dia);
}
desenhar(d);
escreva(d.paraVetorInvertido());
```

```saida
0 -> 1 -> 2 -> 3 -> nulo tamanho 4 l[2] = 2
cabeça
  ↓
┌───┐   ┌───┐   ┌───┐   ┌───┐
│ 0 │──▶│ 1 │──▶│ 2 │──▶│ 3 │──▶ nulo
└───┘   └───┘   └───┘   └───┘
        cabeça                   cauda
           ↓                       ↓
       ┌───────┐   ┌───────┐   ┌───────┐
nulo ◀─│ "seg" │◀─▶│ "ter" │◀─▶│ "qua" │─▶ nulo
       └───────┘   └───────┘   └───────┘
["qua", "ter", "seg"]
```

`gandr ajuda estruturas.ListaLigada` lista as operações, cada uma com a sua
complexidade, e `gandr fonte estruturas.ListaLigada` mostra o código, escrito
em Gandr.

## Exercícios resolvidos

**R24.1** Ache o elemento do meio de uma lista numa única passada, com dois
ponteiros: um anda de um em um, o outro de dois em dois.

```gandr
classe Nó {
    valor: inteiro;
    próximo: Nó? = nulo;

    construtor(valor: inteiro) {
        isto.valor = valor;
    }
}

função criar(valores: inteiro[]): Nó? {
    var cabeça: Nó? = nulo;
    para i de tamanho(valores) - 1 até 0 passo -1 {
        var n = novo Nó(valores[i]);
        n.próximo = cabeça;
        cabeça = n;
    }
    retorna cabeça;
}

função meio(cabeça: Nó): inteiro {
    var lento = cabeça;
    var rápido = cabeça;
    enquanto var r1 = rápido.próximo {
        se var r2 = r1.próximo {
            rápido = r2;
            lento = lento.próximo!;
        } senão {
            sustar;
        }
    }
    retorna lento.valor;
}

escreva(meio(criar([1, 2, 3, 4, 5])!));
escreva(meio(criar([10, 20, 30, 40, 50, 60, 70])!));
```

```saida
3
40
```

## Exercícios propostos

1. Acrescente à `Lista` o método `obter(i)` e um `paraTexto` no formato
   `[1, 2, 3]`.
2. Escreva `inserirOrdenado(x)`, que mantém a lista em ordem crescente.
3. Remova os valores repetidos de uma lista ordenada.
4. Intercale duas listas ordenadas numa terceira, sem criar nós novos.
5. Descubra se uma lista tem um ciclo (o último nó aponta para algum nó
   anterior), com os ponteiros lento e rápido.

Exercícios com correção automática: `exercicios/estruturas/24_listas_ligadas`.

## Resumo

- Uma lista ligada encadeia nós por referências; inserir no início é O(1),
  acessar a posição `i` é O(n).
- `próximo: Nó?` é opcional; `enquanto var nó = atual` percorre com
  segurança.
- `@visualizar(como: "lista")` e `desenhar` mostram caixas e setas;
  `destacar` marca um nó.
- O módulo `estruturas` traz listas simples, duplas e circulares prontas.
