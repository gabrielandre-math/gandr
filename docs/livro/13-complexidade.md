# Capítulo 13. Complexidade de algoritmos

> **Objetivos.** Medir o trabalho de um algoritmo contando operações em vez
> de segundos; usar `medir`, `contar operacoes` e `complexidade`; entender a
> notação O e as ordens de crescimento mais comuns; e prever o custo de um
> algoritmo lendo o código.

## 13.1 Por que não medir em segundos

O tempo que um programa leva depende do computador, do que mais está rodando,
da linguagem. O que não depende disso é **quantas operações** o algoritmo
faz, e principalmente **como esse número cresce** quando a entrada cresce. Um
algoritmo que faz `n²` operações vai perder, para `n` grande, de um que faz
`n log n`, em qualquer computador.

## 13.2 `medir`

`medir { bloco }` roda o bloco e devolve um registro com os contadores:

| Campo | O que conta |
|---|---|
| `comparacoes` | `==`, `<`, `>=` e companhia |
| `atribuicoes` | `x = ...`, `x += ...`, `v[i] = ...` |
| `acessos` | leituras e escritas em posições de vetor |
| `trocas` | `v[i], v[j] = v[j], v[i]` e `v.trocar(i, j)` |
| `chamadas` | chamadas de função |
| `alocacoes` | vetores, dicionários e objetos criados |
| `passos` | instruções da máquina virtual |
| `tempo` | milissegundos (varia de uma execução para outra) |

```gandr
funcao somaDosPares(v: inteiro[]): inteiro {
    var soma = 0;
    para i em 0..tamanho(v) {
        se v[i] % 2 == 0 {
            soma += v[i];
        }
    }
    retorna soma;
}

var v = [3, 8, 2, 7, 6];
var r = medir {
    escreva(somaDosPares(v));
};
escreva("comparações:", r.comparacoes);
escreva("acessos:", r.acessos);
escreva("chamadas:", r.chamadas);
```

```saida
16
comparações: 5
acessos: 8
chamadas: 1
```

`escreva(r)` mostra todos os campos de uma vez, mas inclui o tempo, que muda a
cada execução; por isso os exemplos deste livro escrevem os campos um a um.

## 13.3 `contar operacoes`

Para ver o **crescimento**, é preciso rodar o mesmo algoritmo com tamanhos
diferentes. `contar operacoes(n) para n em LISTA { bloco }` faz isso: roda o
bloco para cada `n`, conta comparações, atribuições e acessos, escreve uma
tabela com um gráfico de barras e estima a ordem de crescimento.

```gandr
funcao somarVetor(v: inteiro[]): inteiro {
    var s = 0;
    para i em 0..tamanho(v) {
        s += v[i];
    }
    retorna s;
}

var vetores = {10: vetor(10, 1), 100: vetor(100, 1), 1000: vetor(1000, 1)};
contar operacoes(n) para n em [10, 100, 1000] {
    somarVetor(vetores[n]);
}
```

```saida
contar operações (comparações + atribuições + acessos)
     n  operações
    10         32  █
   100        302  ████
  1000       3002  ████████████████████████████████████████
ordem de crescimento estimada: O(n), linear
```

Os vetores foram criados antes, fora do bloco, para que só a soma fosse
contada. Agora um algoritmo com dois laços aninhados, que compara todos os
pares de um vetor:

```gandr
funcao temRepetido(v: inteiro[]): logico {
    para i em 0..tamanho(v) {
        para j em i + 1..tamanho(v) {
            se v[i] == v[j] {
                retorna verdadeiro;
            }
        }
    }
    retorna falso;
}

var vetores = {10: [i para cada i em 0..10], 100: [i para cada i em 0..100], 1000: [i para cada i em 0..1000]};
contar operacoes(n) para n em [10, 100, 1000] {
    temRepetido(vetores[n]);
}
```

```saida
contar operações (comparações + atribuições + acessos)
     n  operações
    10        191  █
   100      19901  █
  1000    1999001  ████████████████████████████████████████
ordem de crescimento estimada: O(n²), quadrática
```

Multiplicar `n` por 10 multiplicou as operações por 100: crescimento
quadrático. E um laço que divide `n` por 2 a cada volta, como a busca
binária:

```gandr
contar operacoes(n) para n em [16, 256, 4096] {
    var k = n;
    enquanto k > 1 {
        k = k / 2;
    }
}
```

```saida
contar operações (comparações + atribuições + acessos)
     n  operações
    16         10  ███████████████
   256         18  ████████████████████████████
  4096         26  ████████████████████████████████████████
ordem de crescimento estimada: O(log n), logarítmica
```

Multiplicar `n` por 16 só somou 8 operações: crescimento logarítmico.

`complexidade(f, tamanhos)` faz a mesma estimativa sem escrever a tabela e
devolve o texto da ordem:

```gandr
funcao temRepetido(v: inteiro[]): logico {
    para i em 0..tamanho(v) {
        para j em i + 1..tamanho(v) {
            se v[i] == v[j] {
                retorna verdadeiro;
            }
        }
    }
    retorna falso;
}

funcao comConjunto(v: inteiro[]): logico {
    var vistos: conjunto<inteiro> = conjunto([]);
    para cada x em v {
        se vistos.contem(x) {
            retorna verdadeiro;
        }
        vistos.adicionar(x);
    }
    retorna falso;
}

escreva(complexidade((n: inteiro) => temRepetido([i para cada i em 0..n]), [10, 100, 1000]));
escreva(complexidade((n: inteiro) => comConjunto([i para cada i em 0..n]), [10, 100, 1000]));
```

```saida
O(n²)
O(n)
```

O mesmo problema, resolvido com um conjunto, passou de quadrático para
linear. Escolher a estrutura de dados certa é, muitas vezes, a melhor
otimização possível.

Com `gandr executar programa.gandr --grafico contagem.svg`, cada `contar
operações` também é gravado como gráfico em SVG.

## 13.4 A notação O

Dizer que um algoritmo é `O(f(n))` quer dizer que, para `n` grande, o número
de operações cresce no máximo como `f(n)`, desprezando constantes e termos
menores. `3n² + 5n + 20` é `O(n²)`: para `n = 1000`, o termo `3n²` vale três
milhões e os outros, cinco mil e vinte.

| Ordem | Nome | Exemplo | n = 1000 |
|---|---|---|---|
| O(1) | constante | acessar `v[i]` | 1 |
| O(log n) | logarítmica | busca binária | ~10 |
| O(n) | linear | busca linear, somar um vetor | 1000 |
| O(n log n) | linearítmica | intercalação, quicksort (média) | ~10 000 |
| O(n²) | quadrática | bolha, seleção, inserção | 1 000 000 |
| O(n³) | cúbica | produto de matrizes | 10⁹ |
| O(2ⁿ) | exponencial | Fibonacci recursivo ingênuo | inviável |

## 13.5 Lendo o custo no código

Algumas regras resolvem a maioria dos casos:

- instruções simples (atribuição, conta, comparação) custam O(1);
- um laço que roda `n` vezes um corpo O(1) custa O(n);
- laços aninhados multiplicam: dois laços de `n` são O(n²);
- laços em sequência somam, e vale o maior: O(n) + O(n²) é O(n²);
- um laço em que a variável é multiplicada ou dividida por uma constante
  roda O(log n) vezes;
- uma recursão que divide o problema em duas metades e faz trabalho O(n)
  para juntar (a intercalação) custa O(n log n).

Cuidado com operações que **parecem** O(1) mas não são: `v.inclui(x)` e
`v.indice(x)` percorrem o vetor (O(n)); `t1 + t2` copia os dois textos;
`v.inserir(0, x)` desloca todos os elementos. Um `inclui` dentro de um laço
transforma um algoritmo linear em quadrático. Já `conjunto.contem` e o acesso
a dicionário custam O(1) em média (capítulo 28).

## 13.6 Melhor, pior e caso médio

O mesmo algoritmo pode custar diferente para entradas do mesmo tamanho. A
ordenação por inserção num vetor já ordenado para o laço interno logo no
primeiro teste: são cerca de `2n` comparações (o teste `j >= 0` também
conta). Num vetor em ordem inversa, cada elemento desliza até o começo, e são
cerca de `n²`:

```gandr
funcao insercao(v: inteiro[]) {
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

var crescente = [i para cada i em 0..100];
var invertido = [100 - i para cada i em 0..100];
var melhor = medir {
    insercao(crescente);
};
var pior = medir {
    insercao(invertido);
};
escreva("já ordenado:", melhor.comparacoes, "comparações");
escreva("invertido:  ", pior.comparacoes, "comparações");
```

```saida
já ordenado: 198 comparações
invertido:   9999 comparações
```

Quando não se diz nada, a notação O se refere ao **pior caso**, que é a
garantia.

## 13.7 Usando todos os núcleos

A notação O diz como o trabalho cresce; ela não muda quando o computador
tem mais núcleos. Mas o tempo muda: um processador com 8 núcleos faz 8
coisas ao mesmo tempo. O Gandr tem duas formas de dividir o trabalho entre
eles.

`tarefa` antes de uma chamada roda a função em outro núcleo, e o programa
segue sem esperar. `aguardar` espera a tarefa terminar e devolve o
resultado:

```gandr
funcao ePrimo(n: inteiro): logico {
    se n < 2 { retorna falso; }
    var d = 2;
    enquanto d * d <= n {
        se n % d == 0 { retorna falso; }
        d += 1;
    }
    retorna verdadeiro;
}

funcao contarPrimos(inicio: inteiro, fim: inteiro): inteiro {
    var total = 0;
    para n em inicio..fim {
        se ePrimo(n) { total += 1; }
    }
    retorna total;
}

var a = tarefa contarPrimos(0, 50000);
var b = tarefa contarPrimos(50000, 100000);
escreva("as duas metades estão rodando");
escreva("primos abaixo de 100000:", aguardar a + aguardar b);
```

```saida
as duas metades estão rodando
primos abaixo de 100000: 9592
```

`paralelo para cada` divide as voltas de um laço entre os núcleos. O que as
voltas escrevem aparece na mesma ordem do laço comum, então o programa
escreve o mesmo com 1 núcleo ou com 16:

```gandr
funcao quadrado(n: inteiro): inteiro {
    retorna n * n;
}

paralelo para cada x em 1..6 {
    escreva(x, "ao quadrado é", quadrado(x));
}
```

```saida
1 ao quadrado é 1
2 ao quadrado é 4
3 ao quadrado é 9
4 ao quadrado é 16
5 ao quadrado é 25
```

Usado como valor, o laço devolve o que o `sustar` levar. Vale o primeiro
na ordem do laço, mesmo que outro núcleo ache um item depois dele antes:

```gandr
var nomes = ["Ana", "Bruno", "Carla", "Davi", "Elisa"];
var primeiro = paralelo para cada nome em nomes {
    se tamanho(nome) == 5 { sustar nome; }
} senao { "nenhum" };
escreva(primeiro);
```

```saida
Bruno
```

Cada núcleo trabalha com uma cópia dos dados. Por isso o corpo do laço pode
ler variáveis de fora, mas não pode mudá-las: cada núcleo mudaria a sua
cópia, e o resultado dependeria de qual terminou primeiro. O compilador
recusa (E2210):

```gandr erro
var soma = 0;
paralelo para cada x em 1..101 {
    soma += x;
}
escreva(soma);
```

Para juntar resultados, divida o trabalho em tarefas e some o que cada uma
devolve, como no primeiro exemplo. O ganho chega perto do número de núcleos
quando cada parte faz bastante conta; com partes muito pequenas, o custo de
copiar os dados entre os núcleos pode ser maior que o da conta.

## Exercícios resolvidos

**R13.1** Use `contar operacoes` para descobrir a ordem de crescimento de um
algoritmo que soma todos os elementos de uma matriz `n × n`.

```gandr
funcao somaMatriz(m: inteiro[][]): inteiro {
    var s = 0;
    para cada linha em m {
        para cada x em linha {
            s += x;
        }
    }
    retorna s;
}

var matrizes = {10: vetor(10, vetor(10, 1)), 50: vetor(50, vetor(50, 1)), 200: vetor(200, vetor(200, 1))};
contar operacoes(n) para n em [10, 50, 200] {
    somaMatriz(matrizes[n]);
}
```

```saida
contar operações (comparações + atribuições + acessos)
    n  operações
   10        212  █
   50       5052  ███
  200      80202  ████████████████████████████████████████
ordem de crescimento estimada: O(n²), quadrática
```

Em relação a `n` (o lado) é quadrático; em relação ao número de elementos
(`n²`), é linear. Sempre diga qual é o tamanho da entrada.

**R13.2** Compare duas formas de calcular `1 + 2 + ... + n`: com um laço e
com a fórmula de Gauss, `n(n + 1)/2`.

```gandr
funcao comLaco(n: inteiro): inteiro {
    var s = 0;
    para i de 1 ate n {
        s += i;
    }
    retorna s;
}

funcao comFormula(n: inteiro): inteiro {
    retorna n * (n + 1) / 2;
}

escreva(comLaco(1000), comFormula(1000));
escreva(complexidade((n: inteiro) => comLaco(n), [10, 100, 1000]));
escreva(complexidade((n: inteiro) => comFormula(n), [10, 100, 1000]));
```

```saida
500500 500500
O(n)
O(1)
```

## Exercícios propostos

1. Escreva duas funções que digam se um número é primo: uma testando todos os
   divisores até `n - 1` e outra até a raiz. Compare com `complexidade`.
2. Meça a busca linear e a binária com `contar operacoes` para tamanhos 100,
   1000 e 10000.
3. Qual a ordem de crescimento de um laço `para i de 1 ate n` com um laço
   interno `para j de 1 ate i`? Confirme com `contar operacoes`.
4. Meça a diferença entre montar um texto grande com `+` dentro de um laço e
   com `juntar` no fim.
5. Descubra, sem rodar, a ordem de crescimento de cada algoritmo dos
   capítulos 7 a 12 e confira com `complexidade`.

Exercícios com correção automática: `exercicios/algoritmos2/13_complexidade`.

## Resumo

- Meça trabalho em operações, não em segundos; o que importa é o
  crescimento.
- `medir { }` conta comparações, atribuições, acessos, trocas, chamadas e
  passos de um bloco.
- `contar operacoes(n) para n em [...] { }` mostra a tabela e estima a
  ordem; `complexidade(f, tamanhos)` devolve só a ordem.
- O(1) < O(log n) < O(n) < O(n log n) < O(n²) < O(2ⁿ).
- Laços aninhados multiplicam; em sequência, vale o maior.
- `tarefa f(x)` e `aguardar` dividem o trabalho entre os núcleos;
  `paralelo para cada` divide as voltas de um laço, sem mudar a ordem da
  saída. O tempo cai; a ordem de crescimento continua a mesma.
