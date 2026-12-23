---
titulo: Herança
parte: Orientação a objetos
resumo: Criar uma classe a partir de outra com herda, chamar o construtor da mãe com super e sobrescrever métodos com @sobrescreve.
livro: 16-heranca
---

Quando uma classe é um caso particular de outra (todo estudante é uma
pessoa), ela pode **herdar**: recebe os campos e métodos da mãe e acrescenta
os seus.

```gandr diagrama=classes
classe Pessoa {
    nome: texto;
    idade: inteiro;

    construtor(nome: texto, idade: inteiro) {
        isto.nome = nome;
        isto.idade = idade;
    }

    apresentar(): texto {
        retorna "Sou ${isto.nome}, tenho ${isto.idade} anos";
    }
}

classe Estudante herda Pessoa {
    curso: texto;

    construtor(nome: texto, idade: inteiro, curso: texto) {
        super.construtor(nome, idade);
        isto.curso = curso;
    }

    estudar(): texto {
        retorna isto.nome + " está estudando " + isto.curso;
    }
}

var ana = novo Estudante("Ana", 19, "Computação");
escreva(ana.apresentar());
escreva(ana.estudar());
escreva(ana é Pessoa, ana é Estudante);
```

```saida
Sou Ana, tenho 19 anos
Ana está estudando Computação
verdadeiro verdadeiro
```

`super.construtor(...)` chama o construtor da mãe, que preenche os campos
dela. No diagrama, a seta com ponta vazada aponta da filha para a mãe.

## Sobrescrevendo um método

A filha pode trocar um método herdado por uma versão sua. O `@sobrescreve`
é obrigatório: ele deixa claro que a troca é de propósito, e o compilador
avisa se o nome não bater com nenhum método da mãe. Dentro da versão nova,
`super.metodo()` chama a original.

```gandr
classe Pessoa {
    nome: texto;

    construtor(nome: texto) {
        isto.nome = nome;
    }

    apresentar(): texto {
        retorna "Sou " + isto.nome;
    }
}

classe Professor herda Pessoa {
    disciplina: texto;

    construtor(nome: texto, disciplina: texto) {
        super.construtor(nome);
        isto.disciplina = disciplina;
    }

    @sobrescreve
    apresentar(): texto {
        retorna super.apresentar() + " e ensino " + isto.disciplina;
    }
}

escreva(novo Pessoa("Bia").apresentar());
escreva(novo Professor("Carlos", "Algoritmos").apresentar());
```

```saida
Sou Bia
Sou Carlos e ensino Algoritmos
```

## Quando herdar

Herança cabe quando a frase "toda B é uma A" é verdadeira e a filha pode ser
usada em qualquer lugar onde a mãe é esperada. Quando a relação é "B tem uma
A" (um carro tem um motor), o certo é um campo, não herança.

## Erros comuns

Trocar um método herdado sem `@sobrescreve`:

```gandr erro
classe A {
    falar(): texto {
        retorna "A";
    }
}

classe B herda A {
    falar(): texto {
        retorna "B";
    }
}

escreva(novo B().falar());
```

```erro
erro[E2034]: `falar` redefine o método de `A` e precisa de `@sobrescreve`
 --> programa.gandr:8:5
  |
8 |     falar(): texto {
  |     ^^^^^ redefinição sem @sobrescreve
  |
  = explicação: a marca deixa claro que a redefinição é proposital e protege contra erros de digitação
  = sugestão: escreva `@sobrescreve` na linha de cima
  = saiba mais: gandr explicar E2034

1 erro encontrado; o programa não foi executado.
```

Marcar `@sobrescreve` num nome que a mãe não tem, por erro de digitação:

```gandr erro
classe A {
    falar(): texto {
        retorna "A";
    }
}

classe B herda A {
    @sobrescreve
    fala(): texto {
        retorna "B";
    }
}

escreva(novo B().fala());
```

```erro
erro[E2034]: `@sobrescreve` em `fala`, mas nenhuma classe mãe tem esse método
 --> programa.gandr:8:5
  |
8 |     @sobrescreve
  |     ^^^^^^^^^^^^ nada para sobrescrever
  |
  = sugestão: você quis dizer `falar`?
  = saiba mais: gandr explicar E2034

1 erro encontrado; o programa não foi executado.
```
