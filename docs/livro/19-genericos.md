# Capítulo 19. Genéricos

> **Objetivos.** Escrever classes e funções que funcionam com qualquer tipo,
> sem perder a verificação de tipos; usar parâmetros de tipo como `<T>`;
> restringir esses parâmetros com interfaces; e entender os tipos genéricos da
> biblioteca, como `T[]` e `dicionario<K, V>`.

## 19.1 O problema

Uma classe `PilhaDeInteiros` e uma `PilhaDeTextos` teriam o mesmo código,
mudando só o tipo. Copiar o código para cada tipo é ruim; usar `qualquer`
para aceitar tudo perde a verificação (o Gandr não saberia mais que o que sai
da pilha é um número). **Genéricos** resolvem as duas coisas: a classe recebe
o tipo como parâmetro.

## 19.2 Classes genéricas

```gandr
classe Pilha<T> {
    privado itens: T[] = [];

    empilhar(x: T) {
        isto.itens.adicionar(x);
    }

    desempilhar(): T {
        retorna isto.itens.removerUltimo();
    }

    vazia(): logico {
        retorna isto.itens.vazio();
    }

    obter tamanho: inteiro {
        retorna isto.itens.tamanho();
    }
}

var numeros = novo Pilha<inteiro>();
numeros.empilhar(10);
numeros.empilhar(20);
escreva(numeros.desempilhar() + 1);

var palavras = novo Pilha<texto>();
palavras.empilhar("gandr");
escreva(palavras.desempilhar().maiusculo(), palavras.vazia());
```

```saida
21
GANDR verdadeiro
```

`T` é um **parâmetro de tipo**: dentro da classe, ele representa o tipo que
será escolhido na criação. `Pilha<inteiro>` é uma pilha de inteiros, e o
Gandr sabe que `desempilhar()` devolve um inteiro (por isso `+ 1` funciona) e
recusa empilhar um texto nela:

```gandr erro
classe Pilha<T> {
    privado itens: T[] = [];

    empilhar(x: T) {
        isto.itens.adicionar(x);
    }
}

var numeros = novo Pilha<inteiro>();
numeros.empilhar("dez");
```

```erro
erro[E2002]: o parâmetro `x` de `empilhar` espera inteiro, mas recebeu texto
  --> programa.gandr:10:18
   |
10 | numeros.empilhar("dez");
   |                  ^^^^^ isto é texto
   |
   = sugestão: para converter texto em número use inteiro(valor)
   = saiba mais: gandr explicar E2002

1 erro encontrado; o programa não foi executado.
```

Quando os argumentos do construtor já dizem o tipo, ele pode ser omitido:

```gandr
classe Caixa<T> {
    valor: T;

    construtor(valor: T) {
        isto.valor = valor;
    }
}

var a = novo Caixa(5);
var b = novo Caixa("presente");
escreva(a.valor * 2, b.valor.tamanho());
```

```saida
10 8
```

## 19.3 Vários parâmetros de tipo

```gandr
classe Par<A, B> {
    primeiro: A;
    segundo: B;

    construtor(primeiro: A, segundo: B) {
        isto.primeiro = primeiro;
        isto.segundo = segundo;
    }

    trocado(): Par<B, A> {
        retorna novo Par(isto.segundo, isto.primeiro);
    }

    paraTexto(): texto {
        retorna "(" + texto(isto.primeiro) + ", " + texto(isto.segundo) + ")";
    }
}

var p = novo Par("idade", 19);
escreva(p, p.trocado());
```

```saida
(idade, 19) (19, idade)
```

## 19.4 Funções genéricas

Funções também podem ter parâmetros de tipo:

```gandr
funcao primeiro<T>(v: T[]): T {
    retorna v[0];
}

funcao replicar<T>(x: T, vezes: inteiro): T[] {
    var r: T[] = [];
    para i em 0..vezes {
        r.adicionar(x);
    }
    retorna r;
}

escreva(primeiro([3, 4, 5]), primeiro(["x", "y"]));
escreva(replicar("ha", 3), replicar(0, 4));
```

```saida
3 x
["ha", "ha", "ha"] [0, 0, 0, 0]
```

## 19.5 Restrições

Às vezes o código genérico precisa que o tipo saiba fazer alguma coisa: para
achar o maior de dois valores, eles precisam ser comparáveis. A **restrição**
`T: Comparavel<T>` diz isso, e o Gandr recusa tipos que não a cumprem:

```gandr
funcao maior<T: Comparavel<T>>(a: T, b: T): T {
    retorna se a > b { a } senao { b };
}

funcao maximoDe<T: Comparavel<T>>(v: T[]): T {
    var m = v[0];
    para cada x em v {
        se x > m {
            m = x;
        }
    }
    retorna m;
}

escreva(maior(3, 9), maior("abacate", "banana"));
escreva(maximoDe([4.5, 9.25, 1.0]));
```

```saida
9 banana
9.25
```

A restrição também pode ser uma classe: `classe Recinto<T: Animal>` só aceita
animais, e dentro dela os métodos de `Animal` podem ser chamados em `T`.

```gandr
classe abstrata Animal {
    abstrato som(): texto;
}

classe Gato herda Animal {
    @sobrescreve
    som(): texto {
        retorna "miau";
    }
}

classe Recinto<T: Animal> {
    moradores: T[] = [];

    abrigar(a: T) {
        isto.moradores.adicionar(a);
    }

    coro(): texto {
        retorna [a.som() para cada a em isto.moradores].juntar(" ");
    }
}

var gatil = novo Recinto<Gato>();
gatil.abrigar(novo Gato());
gatil.abrigar(novo Gato());
escreva(gatil.coro());
```

```saida
miau miau
```

## 19.6 Genéricos que você já usa

Vetores, dicionários e conjuntos são genéricos da biblioteca: `inteiro[]`,
`dicionario<texto, real>`, `conjunto<caractere>`. A partir de
`#nivel estruturas`, o módulo `estruturas` oferece `Pilha<T>`, `Fila<T>`,
`ListaLigada<T>`, `ArvoreBinariaDeBusca<T>` e outras, todas genéricas,
estudadas na parte IV.

## Exercícios resolvidos

**R19.1** Uma `Fila<T>` com um vetor interno, e um teste com dois tipos.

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
var senhas = novo Fila<inteiro>();
senhas.entrar(101);
escreva(senhas.sair() + 1);
```

```saida
atendendo Ana
atendendo Bia
atendendo Caio
102
```

`remover(0)` desloca todos os elementos, então `sair` custa O(n). O capítulo
25 mostra como fazer uma fila em que as duas operações custam O(1).

## Exercícios propostos

1. Escreva `Opcional<T>` com `temValor()`, `valor()` e `ouSenão(padrao)`.
2. Escreva a função genérica `contar<T>(v: T[], x: T): inteiro`.
3. Escreva `inverterPar<A, B>(p: Par<A, B>): Par<B, A>`.
4. Escreva `ordenarGenérico<T: Comparavel<T>>(v: T[])` pelo método da
   inserção.
5. Escreva `Cache<K, V>` com um dicionário interno e um limite de tamanho.

Exercícios com correção automática: `exercicios/poo/19_genericos`.

## Resumo

- `classe Nome<T>` e `funcao nome<T>(...)` recebem tipos como parâmetros.
- O tipo é escolhido na criação (`novo Pilha<inteiro>()`) ou deduzido dos
  argumentos.
- Restrições (`T: Comparavel<T>`, `T: Animal`) dizem o que o tipo precisa
  saber fazer.
- Os genéricos mantêm a verificação de tipos sem copiar código.
