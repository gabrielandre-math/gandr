---
titulo: Genéricos
parte: Orientação a objetos
resumo: Classes e funções com parâmetro de tipo, como Pilha<T> e Par<A, B>, e restrições como T: Comparável<T>.
livro: 19-genericos
---

Uma pilha de inteiros e uma pilha de textos têm o mesmo código; só muda o
tipo guardado. Com genéricos, a classe recebe esse tipo como parâmetro, `T`,
e continua conferindo os tipos.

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

Como `numeros` é uma `Pilha<inteiro>`, `desempilhar()` devolve `inteiro`, e a
conta `+ 1` é aceita sem conversão.

## Tipo deduzido

Quando o construtor recebe um valor do tipo `T`, não é preciso escrever o
tipo entre `< >`: ele vem do argumento.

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

## Funções genéricas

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

## Restrições

`T: Comparavel<T>` diz que só servem tipos que sabem se comparar. Assim o
`>` dentro da função é permitido.

```gandr
funcao maior<T: Comparavel<T>>(a: T, b: T): T {
    retorna se a > b { a } senao { b };
}

escreva(maior(3, 9), maior("abacate", "banana"), maior(2.5, 1.0));
```

```saida
9 banana 2.5
```

## Erros comuns

Guardar o tipo errado numa classe genérica:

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
10 | números.empilhar("dez");
   |                  ^^^^^ isto é texto
   |
   = sugestão: para converter texto em número use inteiro(valor)
   = saiba mais: gandr explicar E2002

1 erro encontrado; o programa não foi executado.
```
