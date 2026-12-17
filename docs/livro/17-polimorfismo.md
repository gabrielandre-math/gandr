# Capítulo 17. Polimorfismo

> **Objetivos.** Tratar objetos de classes diferentes pela interface comum;
> entender a escolha do método em tempo de execução; testar e estreitar tipos
> com `é`; sobrecarregar operadores; e usar funções como valores, que são
> outra forma de polimorfismo.

## 17.1 Uma chamada, vários comportamentos

**Polimorfismo** ("muitas formas") é a possibilidade de escrever um código
que funciona com objetos de vários tipos, desde que todos saibam responder às
mesmas mensagens. Uma variável do tipo `Animal` pode guardar um `Cachorro` ou
um `Gato`; quando se chama `a.som()`, o método que roda é o da classe do
objeto, decidido na hora da execução.

```gandr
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

classe Vaca herda Animal {
    @sobrescreve
    som(): texto {
        retorna "muuu";
    }
}

var bichos: Animal[] = [novo Cachorro("Rex"), novo Gato("Mimi"), novo Vaca("Mimosa")];
para cada b em bichos {
    escreva(b.falar());
}
```

```saida
Rex faz au au
Mimi faz miau
Mimosa faz muuu
```

O laço não sabe, nem precisa saber, que animais existem. Para acrescentar um
`Pato`, basta escrever a classe: nenhuma linha do laço muda. Compare com a
alternativa sem polimorfismo, uma cadeia de `se tipo == "cachorro" ... senão
se tipo == "gato" ...` que precisaria ser editada a cada animal novo, em
todos os lugares onde aparece.

## 17.2 Testando o tipo com `é`

Pela variável `Animal`, só os métodos de `Animal` podem ser chamados, mesmo
que o objeto seja um `Gato` com métodos a mais. O Gandr recusa e sugere testar
o tipo antes:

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

Dentro de `se a é Gato { }`, o Gandr sabe que `a` é um gato e libera os
métodos dele (o tipo é **estreitado**):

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
    } senão {
        escreva("não é gato:", tipo de a);
    }
}
```

```saida
gato: rrrr
não é gato: Peixe
```

Use `é` com moderação: se o código está cheio de testes de tipo, quase sempre
o comportamento deveria estar num método sobrescrito.

## 17.3 Sobrecarga de operadores

Uma classe pode definir o que os operadores significam para os seus objetos,
com `operador +`, `operador ==`, `operador <` e outros. Com `==` e `<`
definidos, `!=`, `>`, `<=` e `>=` vêm de graça:

```gandr
classe Dinheiro {
    centavos: inteiro;

    construtor(reais: inteiro, centavos: inteiro = 0) {
        isto.centavos = reais * 100 + centavos;
    }

    operador +(outro: Dinheiro): Dinheiro {
        retorna novo Dinheiro(0, isto.centavos + outro.centavos);
    }

    operador ==(outro: Dinheiro): lógico {
        retorna isto.centavos == outro.centavos;
    }

    operador <(outro: Dinheiro): lógico {
        retorna isto.centavos < outro.centavos;
    }

    paraTexto(): texto {
        var c = isto.centavos % 100;
        var resto = se c < 10 { "0" + texto(c) } senão { texto(c) };
        retorna "R$ ${isto.centavos / 100},${resto}";
    }
}

var a = novo Dinheiro(10, 50);
var b = novo Dinheiro(5, 75);
escreva(a + b);
escreva(a == novo Dinheiro(10, 50), a < b, a >= b);
var carteira = [novo Dinheiro(3), a, b];
escreva(ordenado(carteira));
```

```saida
R$ 16,25
verdadeiro falso verdadeiro
[R$ 3,00, R$ 5,75, R$ 10,50]
```

Guardar o dinheiro em centavos inteiros evita os erros de arredondamento dos
reais, um cuidado que todo sistema financeiro toma. E `ordenado` funcionou
sozinho, porque usa o `operador <` da classe.

## 17.4 Funções como valores

Funções também são valores: podem ser guardadas em variáveis, passadas como
argumento e devolvidas por outras funções. Isso dá outro tipo de
polimorfismo, sem classes: uma função que recebe "o que fazer" como
parâmetro.

```gandr
var dobro = (x: inteiro) => x * 2;
var éPar = (x: inteiro) => x % 2 == 0;

var números = [1, 2, 3, 4, 5, 6];
escreva(números.mapear(dobro));
escreva(números.filtrar(éPar));
escreva(reduzir(números, (a: inteiro, b: inteiro) => a + b, 0));

função aplicarDuasVezes(f: função(inteiro): inteiro, x: inteiro): inteiro {
    retorna f(f(x));
}

escreva(aplicarDuasVezes(dobro, 5));
escreva(aplicarDuasVezes((x: inteiro) => x + 10, 5));
```

```saida
[2, 4, 6, 8, 10, 12]
[2, 4, 6]
21
20
25
```

- `(x: inteiro) => x * 2` é uma **função anônima** (ou lambda).
- `mapear` aplica a função a cada elemento; `filtrar` fica com os elementos
  para os quais ela dá verdadeiro; `reduzir` combina todos num valor só.
- O tipo de uma função se escreve `função(inteiro): inteiro`.

Uma função criada dentro de outra se lembra das variáveis de onde nasceu,
mesmo depois que a de fora terminou. Isso se chama **fechamento**:

```gandr
função criarContador(): função(): inteiro {
    var n = 0;
    retorna função(): inteiro {
        n += 1;
        retorna n;
    };
}

var c1 = criarContador();
var c2 = criarContador();
c1();
c1();
escreva(c1(), c2());
```

```saida
3 1
```

## Exercícios resolvidos

**R17.1** Uma folha de pagamento com tipos diferentes de funcionários,
somada por polimorfismo.

```gandr
classe abstrata Funcionário {
    nome: texto;

    construtor(nome: texto) {
        isto.nome = nome;
    }

    abstrato pagamento(): real;
}

classe Mensalista herda Funcionário {
    salário: real = 0;

    @sobrescreve
    pagamento(): real {
        retorna isto.salário;
    }
}

classe Horista herda Funcionário {
    horas: inteiro = 0;
    valorHora: real = 0;

    @sobrescreve
    pagamento(): real {
        retorna isto.horas * isto.valorHora;
    }
}

var ana = novo Mensalista("Ana");
ana.salário = 4500;
var beto = novo Horista("Beto");
beto.horas = 120;
beto.valorHora = 25;
var folha: Funcionário[] = [ana, beto];
var total = 0.0;
para cada f em folha {
    escreva("{:<5} {:>9.2}".formatar(f.nome, f.pagamento()));
    total += f.pagamento();
}
escreva("total {:>9.2}".formatar(total));
```

```saida
Ana     4500,00
Beto    3000,00
total   7500,00
```

**R17.2** Uma calculadora em que as operações ficam num dicionário de
funções.

```gandr
tipo Operação = função(real, real): real;

var operações: dicionário<texto, Operação> = {
    "+": (a: real, b: real) => a + b,
    "-": (a: real, b: real) => a - b,
    "*": (a: real, b: real) => a * b,
    "/": (a: real, b: real) => a / b,
};

para cada expressão em ["6 * 7", "10 - 4", "9 / 2", "2 ^ 3"] {
    var p = expressão.dividir(" ");
    se operações.contém(p[1]) {
        escreva(expressão, "=", operações[p[1]](real(p[0]), real(p[2])));
    } senão {
        escreva(expressão, ": operação desconhecida");
    }
}
```

```saida
6 * 7 = 42.0
10 - 4 = 6.0
9 / 2 = 4.5
2 ^ 3 : operação desconhecida
```

`tipo Operação = ...` dá um nome a um tipo, o que deixa declarações longas
mais legíveis.

## Exercícios propostos

1. Crie a hierarquia `Forma` com `área()` e mostre a forma de maior área de
   um vetor.
2. Crie a classe `Vetor2D` com `+`, `-`, `*` (por um número) e `==`.
3. Crie `Pessoa` com `operador <` pela idade e ordene um vetor de pessoas.
4. Escreva `compor(f, g)` que devolve a função `x => f(g(x))`.
5. Implemente `meuMapear(v, f)` e `meuFiltrar(v, f)` sem usar os prontos.

Exercícios com correção automática: `exercicios/poo/17_polimorfismo`.

## Resumo

- Uma variável do tipo da mãe aceita objetos das filhas; o método que roda é
  o da classe do objeto.
- `x é Classe` testa o tipo e estreita a variável dentro do `se`.
- `operador +`, `operador ==` e `operador <` dão significado aos operadores;
  `ordenado` usa o `<` da classe.
- Funções são valores: lambdas, `mapear`, `filtrar`, `reduzir` e
  fechamentos.
