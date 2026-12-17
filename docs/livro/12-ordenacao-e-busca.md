# Capítulo 12. Ordenação e busca

> **Objetivos.** Implementar a busca linear e a binária; implementar os
> métodos de ordenação por bolha, seleção, inserção, intercalação e rápida;
> contar comparações e trocas com `medir`; e escolher o método certo para
> cada situação.

Ordenar e buscar são os problemas mais estudados da computação, e cada
algoritmo ensina uma ideia diferente. Nos exercícios deste capítulo o
professor costuma proibir `ordenar` e `buscaBinária` prontos, porque o
objetivo é escrever os seus.

## 12.1 Busca linear

Percorrer o vetor do começo ao fim até achar o valor. Funciona com qualquer
vetor, ordenado ou não, e no pior caso olha todos os `n` elementos.

```gandr
função buscaLinear(v: inteiro[], alvo: inteiro): inteiro {
    para i em 0..tamanho(v) {
        se v[i] == alvo {
            retorna i;
        }
    }
    retorna -1;
}

var v = [42, 7, 19, 3, 88, 25];
escreva(buscaLinear(v, 88), buscaLinear(v, 5));
```

```saida
4 -1
```

Devolver `-1` é uma convenção para "não achei". Outra opção, que o Gandr
oferece, é devolver `inteiro?` (um inteiro **opcional**) e `nulo` quando não
acha; os métodos `v.índice(x)` e `t.encontrar(x)` funcionam assim.

## 12.2 Busca binária

Em um vetor **ordenado**, dá para fazer muito melhor: olhe o meio; se o alvo
for menor, descarte a metade direita; se for maior, a esquerda. Cada
comparação corta o problema pela metade, então um vetor de um milhão de
elementos precisa de no máximo 20 comparações. O capítulo 11 mostrou a versão
recursiva; esta é a iterativa:

```gandr
função buscaBinária(v: inteiro[], alvo: inteiro): inteiro {
    var ini, fim = 0, tamanho(v) - 1;
    enquanto ini <= fim {
        var meio = (ini + fim) / 2;
        se v[meio] == alvo {
            retorna meio;
        } senão se v[meio] < alvo {
            ini = meio + 1;
        } senão {
            fim = meio - 1;
        }
    }
    retorna -1;
}

var v = [3, 7, 19, 25, 42, 88, 91, 99];
escreva(buscaBinária(v, 42), buscaBinária(v, 4));
```

```saida
4 -1
```

`medir` roda um bloco e conta o que ele fez. Comparando as duas buscas num
vetor de 1000 elementos, procurando o último:

```gandr
função buscaLinear(v: inteiro[], alvo: inteiro): inteiro {
    para i em 0..tamanho(v) {
        se v[i] == alvo {
            retorna i;
        }
    }
    retorna -1;
}

função buscaBinária(v: inteiro[], alvo: inteiro): inteiro {
    var ini, fim = 0, tamanho(v) - 1;
    enquanto ini <= fim {
        var meio = (ini + fim) / 2;
        se v[meio] == alvo {
            retorna meio;
        } senão se v[meio] < alvo {
            ini = meio + 1;
        } senão {
            fim = meio - 1;
        }
    }
    retorna -1;
}

var v = [2 * i para cada i em 0..1000];
var linear = medir {
    buscaLinear(v, 1998);
};
var binária = medir {
    buscaBinária(v, 1998);
};
escreva("linear:", linear.comparações, "comparações");
escreva("binária:", binária.comparações, "comparações");
```

```saida
linear: 1000 comparações
binária: 29 comparações
```

## 12.3 Ordenação por bolha

Percorra o vetor comparando vizinhos e trocando os que estão fora de ordem.
Depois da primeira passada, o maior elemento "borbulhou" até o fim; depois da
segunda, o segundo maior; e assim por diante.

```gandr
função bolha(v: inteiro[]) {
    var n = tamanho(v);
    para i em 0..n - 1 {
        var trocou = falso;
        para j em 0..n - 1 - i {
            se v[j] > v[j + 1] {
                v[j], v[j + 1] = v[j + 1], v[j];
                trocou = verdadeiro;
            }
        }
        escreva("passada", i + 1, ":", v);
        se não trocou {
            sustar;
        }
    }
}

var v = [5, 1, 4, 2, 8];
bolha(v);
```

```saida
passada 1 : [1, 4, 2, 5, 8]
passada 2 : [1, 2, 4, 5, 8]
passada 3 : [1, 2, 4, 5, 8]
```

A variável `trocou` é uma melhoria: se uma passada inteira não trocou nada, o
vetor já está ordenado e dá para parar.

## 12.4 Ordenação por seleção

Ache o menor elemento e troque-o com o da posição 0; ache o menor do resto e
troque com o da posição 1; e assim por diante. Faz sempre o mesmo número de
comparações, mas no máximo `n - 1` trocas.

```gandr
função seleção(v: inteiro[]) {
    var n = tamanho(v);
    para i em 0..n - 1 {
        var menor = i;
        para j em i + 1..n {
            se v[j] < v[menor] {
                menor = j;
            }
        }
        se menor != i {
            v[i], v[menor] = v[menor], v[i];
        }
    }
}

var v = [29, 10, 14, 37, 13];
seleção(v);
escreva(v);
```

```saida
[10, 13, 14, 29, 37]
```

## 12.5 Ordenação por inserção

Como quem organiza cartas na mão: pegue o próximo elemento e deslize-o para a
esquerda até o lugar dele entre os já ordenados. É rápida para vetores
pequenos ou quase ordenados.

```gandr
função inserção(v: inteiro[]) {
    para i em 1..tamanho(v) {
        var atual = v[i];
        var j = i - 1;
        enquanto j >= 0 e v[j] > atual {
            v[j + 1] = v[j];
            j -= 1;
        }
        v[j + 1] = atual;
    }
}

var v = [12, 11, 13, 5, 6];
inserção(v);
escreva(v);
```

```saida
[5, 6, 11, 12, 13]
```

## 12.6 Comparando os três

Com `medir`, cada método é rodado sobre uma cópia do mesmo vetor:

```gandr
função bolha(v: inteiro[]) {
    var n = tamanho(v);
    para i em 0..n - 1 {
        para j em 0..n - 1 - i {
            se v[j] > v[j + 1] {
                v[j], v[j + 1] = v[j + 1], v[j];
            }
        }
    }
}

função seleção(v: inteiro[]) {
    var n = tamanho(v);
    para i em 0..n - 1 {
        var menor = i;
        para j em i + 1..n {
            se v[j] < v[menor] {
                menor = j;
            }
        }
        se menor != i {
            v[i], v[menor] = v[menor], v[i];
        }
    }
}

função inserção(v: inteiro[]) {
    para i em 1..tamanho(v) {
        var atual = v[i];
        var j = i - 1;
        enquanto j >= 0 e v[j] > atual {
            v[j + 1] = v[j];
            j -= 1;
        }
        v[j + 1] = atual;
    }
}

var dados = [38, 27, 43, 3, 9, 82, 10, 61, 55, 14];
var a, b, c = dados.copiar(), dados.copiar(), dados.copiar();
var rb = medir {
    bolha(a);
};
var rs = medir {
    seleção(b);
};
var ri = medir {
    inserção(c);
};
escreva("bolha:   ", rb.comparações, "comparações,", rb.trocas, "trocas");
escreva("seleção: ", rs.comparações, "comparações,", rs.trocas, "trocas");
escreva("inserção:", ri.comparações, "comparações,", ri.atribuições, "atribuições");
```

```saida
bolha:    45 comparações, 20 trocas
seleção:  54 comparações, 6 trocas
inserção: 56 comparações, 76 atribuições
```

Os três fazem da ordem de `n²` comparações no pior caso: dobrar o tamanho do
vetor quadruplica o trabalho. O capítulo 13 mede isso com `contar
operações`.

## 12.7 Intercalação (merge sort)

Divida o vetor ao meio, ordene cada metade (recursivamente) e **intercale** as
duas metades ordenadas, sempre pegando o menor dos dois primeiros. O custo
cai para `n log n`.

```gandr
função intercalar(a: inteiro[], b: inteiro[]): inteiro[] {
    var r: inteiro[] = [];
    var i, j = 0, 0;
    enquanto i < tamanho(a) e j < tamanho(b) {
        se a[i] <= b[j] {
            r.adicionar(a[i]);
            i += 1;
        } senão {
            r.adicionar(b[j]);
            j += 1;
        }
    }
    enquanto i < tamanho(a) {
        r.adicionar(a[i]);
        i += 1;
    }
    enquanto j < tamanho(b) {
        r.adicionar(b[j]);
        j += 1;
    }
    retorna r;
}

função ordenarPorIntercalação(v: inteiro[]): inteiro[] {
    se tamanho(v) <= 1 {
        retorna v;
    }
    var meio = tamanho(v) / 2;
    var esquerda = ordenarPorIntercalação(v.fatiar(0, meio));
    var direita = ordenarPorIntercalação(v.fatiar(meio, tamanho(v)));
    retorna intercalar(esquerda, direita);
}

escreva(ordenarPorIntercalação([38, 27, 43, 3, 9, 82, 10]));
```

```saida
[3, 9, 10, 27, 38, 43, 82]
```

## 12.8 Ordenação rápida (quicksort)

Escolha um **pivô**, coloque os menores que ele à esquerda e os maiores à
direita (a **partição**), e ordene cada lado recursivamente. Na média também
custa `n log n`, e na prática costuma ser o mais rápido, mas um pivô mal
escolhido (sempre o menor elemento, por exemplo, num vetor já ordenado) leva
ao pior caso de `n²`.

```gandr
função partição(v: inteiro[], ini: inteiro, fim: inteiro): inteiro {
    var pivô = v[fim];
    var i = ini - 1;
    para j em ini..fim {
        se v[j] <= pivô {
            i += 1;
            v[i], v[j] = v[j], v[i];
        }
    }
    v[i + 1], v[fim] = v[fim], v[i + 1];
    retorna i + 1;
}

função rápida(v: inteiro[], ini: inteiro, fim: inteiro) {
    se ini < fim {
        var p = partição(v, ini, fim);
        rápida(v, ini, p - 1);
        rápida(v, p + 1, fim);
    }
}

var v = [10, 80, 30, 90, 40, 50, 70];
rápida(v, 0, tamanho(v) - 1);
escreva(v);
```

```saida
[10, 30, 40, 50, 70, 80, 90]
```

## 12.9 Ordenando outras coisas

As mesmas ideias valem para textos, reais ou objetos: basta trocar a
comparação. As funções da biblioteca aceitam uma **chave**, uma função que
diz o que comparar:

```gandr
var nomes = ["Bruna", "ana", "Carlos", "bia"];
escreva(ordenado(nomes));
escreva(ordenado(nomes, chave: (n: texto) => n.minúsculo()));
var alunos = [("Ana", 8.5), ("Bia", 9.5), ("Caio", 7.0)];
var porNota = ordenado(alunos, chave: (a: (texto, real)) => -a.1);
escreva(porNota);
```

```saida
["Bruna", "Carlos", "ana", "bia"]
["ana", "bia", "Bruna", "Carlos"]
[("Bia", 9.5), ("Ana", 8.5), ("Caio", 7.0)]
```

`(n: texto) => n.minúsculo()` é uma **função anônima**: uma função sem nome,
escrita no lugar em que é usada. O capítulo 17 volta a elas.

## 12.10 Qual usar

| Método | Comparações (pior caso) | Estável | Observação |
|---|---|---|---|
| bolha | n² | sim | só didático |
| seleção | n² | não | poucas trocas |
| inserção | n² | sim | ótima para vetores pequenos ou quase ordenados |
| intercalação | n log n | sim | usa memória extra |
| rápida | n² (média n log n) | não | a mais rápida na prática |

Um método é **estável** quando mantém a ordem original dos elementos iguais,
o que importa ao ordenar por uma chave depois de outra. A partir de
`#nível estruturas`, o módulo `algoritmos` traz todos esses métodos prontos e
instrumentados, com passo a passo desenhado (capítulo 29).

## Exercícios resolvidos

**R12.1** Ordene um vetor de textos pelo tamanho, do menor para o maior,
com inserção.

```gandr
função inserçãoPorTamanho(v: texto[]) {
    para i em 1..tamanho(v) {
        var atual = v[i];
        var j = i - 1;
        enquanto j >= 0 e tamanho(v[j]) > tamanho(atual) {
            v[j + 1] = v[j];
            j -= 1;
        }
        v[j + 1] = atual;
    }
}

var palavras = ["algoritmo", "e", "dados", "de", "estrutura"];
inserçãoPorTamanho(palavras);
escreva(palavras);
```

```saida
["e", "de", "dados", "algoritmo", "estrutura"]
```

**R12.2** Conte quantas comparações a busca binária faz para achar cada um
dos valores de um vetor de 15 elementos, e mostre o máximo.

```gandr
função comparaçõesBinária(v: inteiro[], alvo: inteiro): inteiro {
    var ini, fim = 0, tamanho(v) - 1;
    var contagem = 0;
    enquanto ini <= fim {
        var meio = (ini + fim) / 2;
        contagem += 1;
        se v[meio] == alvo {
            retorna contagem;
        } senão se v[meio] < alvo {
            ini = meio + 1;
        } senão {
            fim = meio - 1;
        }
    }
    retorna contagem;
}

var v = [i * 10 para cada i em 0..15];
var custos = [comparaçõesBinária(v, x) para cada x em v];
escreva(custos);
escreva("máximo:", custos.máximo());
```

```saida
[4, 3, 4, 2, 4, 3, 4, 1, 4, 3, 4, 2, 4, 3, 4]
máximo: 4
```

Com 15 = 2⁴ - 1 elementos, nenhuma busca passa de 4 comparações.

## Exercícios propostos

1. Modifique a ordenação por seleção para ordenar em ordem decrescente.
2. Escreva a busca binária que devolve a posição da **primeira** ocorrência
   de um valor repetido.
3. Ordene um vetor de 0, 1 e 2 numa única passada (problema da bandeira
   holandesa).
4. Conte o número de inversões de um vetor (pares fora de ordem).
5. Implemente o quicksort escolhendo como pivô a mediana entre o primeiro, o
   do meio e o último.

Exercícios com correção automática: `exercicios/algoritmos2/12_ordenacao_e_busca`.

## Resumo

- Busca linear: qualquer vetor, até `n` comparações. Busca binária: vetor
  ordenado, cerca de `log₂ n` comparações.
- Bolha, seleção e inserção custam `n²`; intercalação e rápida, `n log n`
  (a rápida só na média).
- `medir { }` conta comparações, trocas, atribuições e acessos de um bloco.
- `ordenado(v, chave: f)` ordena por qualquer critério.
