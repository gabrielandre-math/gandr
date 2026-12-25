---
titulo: Polimorfismo e classes abstratas
parte: Orientação a objetos
resumo: Tratar objetos de classes diferentes pela classe mãe, classes e métodos abstratos, testar o tipo com é e sobrecarregar operadores.
livro: 17-polimorfismo
---

Polimorfismo é chamar o mesmo método em objetos de classes diferentes, e cada
classe ter a sua versão dele. Quem chama não precisa saber qual classe é.

```gandr diagrama=classes
classe abstrata Animal {
    nome: texto;

    construtor(nome: texto) {
        isto.nome = nome;
    }

    abstrato som(): texto;

    falar(): texto {
        retorna isto.nome + " faz " + isto.som();
    }
}

classe Cachorro herda Animal {
    @sobrescreve
    som(): texto {
        retorna "au au";
    }
}

classe Gato herda Animal {
    @sobrescreve
    som(): texto {
        retorna "miau";
    }
}

var bichos: Animal[] = [novo Cachorro("Rex"), novo Gato("Mimi")];
para cada b em bichos {
    escreva(b.falar());
}
```

```saida
Rex faz au au
Mimi faz miau
```

`Animal` é **abstrata**: não faz sentido criar um animal genérico, só
cachorros e gatos. O método `som` é **abstrato**: não tem corpo, e toda
filha concreta é obrigada a escrevê-lo.

## Testando o tipo com `é`

Pela variável da mãe só se chamam métodos da mãe. Para usar um método que só
a filha tem, teste antes com `é`. Dentro do `se`, a variável já é tratada
como a filha.

```gandr
classe Animal {
    som(): texto {
        retorna "...";
    }
}

classe Gato herda Animal {
    ronronar(): texto {
        retorna "rrrr";
    }
}

classe Peixe herda Animal {
}

para cada a em [novo Gato(), novo Peixe()] {
    se a é Gato {
        escreva("gato:", a.ronronar());
    } senao {
        escreva("não é gato:", tipo de a);
    }
}
```

```saida
gato: rrrr
não é gato: Peixe
```

## Operadores nas suas classes

Uma classe pode definir `+`, `==`, `<` e outros. `!=`, `>`, `<=` e `>=` saem
de `==` e `<`, e `ordenado` passa a funcionar com os objetos.

```gandr
classe Dinheiro {
    centavos: inteiro;

    construtor(reais: inteiro, centavos: inteiro = 0) {
        isto.centavos = reais * 100 + centavos;
    }

    operador +(outro: Dinheiro): Dinheiro {
        retorna novo Dinheiro(0, isto.centavos + outro.centavos);
    }

    operador ==(outro: Dinheiro): logico {
        retorna isto.centavos == outro.centavos;
    }

    operador <(outro: Dinheiro): logico {
        retorna isto.centavos < outro.centavos;
    }

    paraTexto(): texto {
        retorna "R$ " + formatar(real(isto.centavos) / 100, casas: 2);
    }
}

var a = novo Dinheiro(10, 50);
var b = novo Dinheiro(5, 75);
escreva(a + b);
escreva(a == novo Dinheiro(10, 50), a < b, a >= b);
escreva(ordenado([novo Dinheiro(3), a, b]));
```

```saida
R$ 16,25
verdadeiro falso verdadeiro
[R$ 3,00, R$ 5,75, R$ 10,50]
```

## Erros comuns

Chamar pela variável da mãe um método que só a filha tem:

```gandr erro
classe Animal {
    som(): texto {
        retorna "...";
    }
}

classe Gato herda Animal {
    ronronar(): texto {
        retorna "rrrr";
    }
}

var a: Animal = novo Gato();
escreva(a.ronronar());
```

```erro
erro[E2009]: `Animal` não tem o método `ronronar`
  --> programa.gandr:14:11
   |
14 | escreva(a.ronronar());
   |           ^^^^^^^^ método desconhecido
   |
   = explicação: a variável é do tipo `Animal`; mesmo que o objeto seja um `Gato`, só os métodos de `Animal` podem ser chamados por ela
   = sugestão: teste o tipo antes: `se a é Gato { a.ronronar(...) }`
   = saiba mais: gandr explicar E2009

1 erro encontrado; o programa não foi executado.
```

Criar objeto de classe abstrata:

```gandr erro
classe abstrata Forma {
    abstrato area(): real;
}

escreva(novo Forma());
```

```erro
erro[E2035]: a classe `Forma` é abstrata e não cria objetos
 --> programa.gandr:5:14
  |
5 | escreva(novo Forma());
  |              ^^^^^ criação inválida
  |
  = sugestão: crie um objeto de uma classe que herda de `Forma`
  = saiba mais: gandr explicar E2035

1 erro encontrado; o programa não foi executado.
```
