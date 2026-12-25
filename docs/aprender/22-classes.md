---
titulo: Classes e objetos
parte: Orientação a objetos
resumo: Criar uma classe com campos e métodos, instanciar com novo, usar isto e ver a classe num diagrama UML.
livro: 14-classes-e-objetos
---

Uma classe junta dados (os **campos**) e as operações sobre eles (os
**métodos**). Ela é o molde; cada objeto criado com `novo` é uma peça feita
com esse molde, com os seus próprios valores.

```gandr diagrama=classes
classe Retangulo {
    largura: real;
    altura: real;

    construtor(largura: real, altura: real) {
        isto.largura = largura;
        isto.altura = altura;
    }

    area(): real {
        retorna isto.largura * isto.altura;
    }

    perimetro(): real {
        retorna 2 * (isto.largura + isto.altura);
    }
}

var r = novo Retangulo(3, 4);
var q = novo Retangulo(5, 5);
escreva(r.area(), r.perimetro());
escreva(q.area(), q.largura);
```

```saida
12.0 14.0
25.0 5.0
```

Dentro de um método, `isto` é o objeto que recebeu a chamada. Em
`r.area()`, `isto` é `r`; em `q.area()`, é `q`.

## Campos com valor inicial

Um campo pode ter um valor inicial. Nesse caso, a classe não precisa de construtor.

```gandr
classe Contador {
    valor: inteiro = 0;

    incrementar() {
        isto.valor += 1;
    }

    zerar() {
        isto.valor = 0;
    }
}

var c = novo Contador();
c.incrementar();
c.incrementar();
escreva(c.valor);
c.zerar();
escreva(c.valor);
```

```saida
2
0
```

## Objetos dentro de objetos

Um campo pode guardar outro objeto, ou um vetor de objetos. Um carrinho de
compras tem itens; cada item calcula o próprio subtotal.

```gandr diagrama=classes
classe Item {
    nome: texto;
    preco: real;
    quantidade: inteiro;

    construtor(nome: texto, preco: real, quantidade: inteiro) {
        isto.nome = nome;
        isto.preco = preco;
        isto.quantidade = quantidade;
    }

    subtotal(): real {
        retorna isto.preco * isto.quantidade;
    }
}

classe Carrinho {
    itens: Item[] = [];

    adicionar(item: Item) {
        isto.itens.adicionar(item);
    }

    total(): real {
        var soma = 0.0;
        para cada item em isto.itens {
            soma += item.subtotal();
        }
        retorna soma;
    }
}

var carrinho = novo Carrinho();
carrinho.adicionar(novo Item("caderno", 12.5, 3));
carrinho.adicionar(novo Item("caneta", 2.0, 10));
escreva("Total: R$ ${carrinho.total():.2}");
```

```saida
Total: R$ 57,50
```

## Objetos são referências

Como os vetores, um objeto não é copiado ao ir para outra variável. As duas
variáveis apontam para o mesmo objeto, e `==` compara se é o mesmo objeto.

```gandr diagrama=memoria
classe Caixa {
    conteudo: texto = "vazia";
}

var a = novo Caixa();
var b = a;
b.conteudo = "livros";
var c = novo Caixa();
escreva(a.conteudo, a == b, a == c);
```

```saida
livros verdadeiro falso
```

## Erros comuns

Um campo escrito errado é apontado antes de rodar, com sugestão:

```gandr erro
classe Conta {
    saldo: real = 0;

    depositar(valor: real) {
        isto.sado += valor;
    }
}

var c = novo Conta();
c.depositar(10);
```

```erro
erro[E2009]: `Conta` não tem o campo `sado`
 --> programa.gandr:5:14
  |
5 |         isto.sado += valor;
  |              ^^^^ campo desconhecido
  |
  = sugestão: você quis dizer `saldo`?
  = saiba mais: gandr explicar E2009

1 erro encontrado; o programa não foi executado.
```

Esquecer o `novo` faz o nome da classe ser usado como função:

```gandr erro
classe Ponto {
    x: real = 0;
}

var p = Ponto();
escreva(p.x);
```

```erro
erro[E2035]: objetos de `Ponto` são criados com `novo`
 --> programa.gandr:5:9
  |
5 | var p = Ponto();
  |         ^^^^^ criação inválida
  |
  = sugestão: escreva `novo Ponto(...)`
  = saiba mais: gandr explicar E2035

1 erro encontrado; o programa não foi executado.
```
