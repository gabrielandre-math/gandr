# Capítulo 17. Polimorfismo

> **Objetivos.** Tratar objetos de classes diferentes pela interface comum;
> entender a escolha do método em tempo de execução; testar e estreitar tipos
> com `é`; sobrecarregar operadores, métodos e construtores; e usar funções
> como valores, que são outra forma de polimorfismo.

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
    } senao {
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
definidos, `!=`, `>`, `<=` e `>=` vêm de graça. O `operador -` sem parâmetro
é o sinal na frente do objeto, como em `-v`:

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
        var c = isto.centavos % 100;
        var resto = se c < 10 { "0" + texto(c) } senao { texto(c) };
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
sem nenhum código a mais, porque usa o `operador <` da classe.

## 17.4 Sobrecarga de métodos

Uma classe pode ter vários métodos com o mesmo nome, desde que os tipos dos
parâmetros sejam diferentes. Os construtores também: é assim que se cria um
quadrado com um lado só e um retângulo com dois, como em C# e Java.

```gandr
classe Retangulo {
    largura: real;
    altura: real;

    construtor(lado: real) {
        isto.largura = lado;
        isto.altura = lado;
    }

    construtor(largura: real, altura: real) {
        isto.largura = largura;
        isto.altura = altura;
    }

    area(): real {
        retorna isto.largura * isto.altura;
    }

    escalar(fator: real): Retangulo {
        retorna novo Retangulo(isto.largura * fator, isto.altura * fator);
    }

    escalar(fx: real, fy: real): Retangulo {
        retorna novo Retangulo(isto.largura * fx, isto.altura * fy);
    }
}

var q = novo Retangulo(3.0);
var r = novo Retangulo(2.0, 5.0);
escreva(q.area(), r.area());
escreva(q.escalar(2.0).area(), r.escalar(2.0, 0.5).area());
```

```saida
9.0 10.0
36.0 10.0
```

Quem escolhe a versão é o verificador, antes de o programa rodar, olhando os
tipos dos argumentos. Quando mais de uma versão serve, ganha a que pede menos
conversões: um `inteiro` vai direto para a versão de `inteiro`, e só vai para
a de `real` se não houver outra.

```gandr
classe Impressora {
    mostrar(x: inteiro) { escreva("inteiro: ${x}"); }
    mostrar(x: real) { escreva("real: ${x}"); }
    mostrar(x: texto) { escreva("texto: ${x}"); }
}

var p = novo Impressora();
p.mostrar(7);
p.mostrar(7.5);
p.mostrar("sete");
```

```saida
inteiro: 7
real: 7.5
texto: sete
```

Duas situações dão erro, ambas antes de rodar. Se nenhuma versão aceita os
argumentos, o erro E2104 lista as versões que existem. Se duas servem igualmente
bem, como `f(real, inteiro)` e `f(inteiro, real)` chamadas com `f(1, 2)`, a
chamada é ambígua (E2103), e basta converter um argumento, como em `f(real(1), 2)`,
para dizer qual versão você quer. Declarar duas versões com os mesmos tipos é
o erro E2102.

O tipo do retorno não conta: dois métodos que só diferem no retorno são a mesma
versão. Uma classe filha pode sobrescrever uma das versões da mãe com
`@sobrescreve`, e a versão sobrescrita é a que tem os mesmos tipos.

## 17.5 Funções como valores

Funções também são valores: podem ser guardadas em variáveis, passadas como
argumento e devolvidas por outras funções. Isso dá outro tipo de
polimorfismo, sem classes: uma função que recebe "o que fazer" como
parâmetro.

```gandr
var dobro = (x: inteiro) => x * 2;
var ePar = (x: inteiro) => x % 2 == 0;

var numeros = [1, 2, 3, 4, 5, 6];
escreva(numeros.mapear(dobro));
escreva(numeros.filtrar(ePar));
escreva(reduzir(numeros, (a: inteiro, b: inteiro) => a + b, 0));

funcao aplicarDuasVezes(f: funcao(inteiro): inteiro, x: inteiro): inteiro {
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
- O tipo de uma função se escreve `funcao(inteiro): inteiro`.

Uma função criada dentro de outra continua usando as variáveis da função de
fora, mesmo depois que ela terminou. Isso se chama **fechamento**:

```gandr
funcao criarContador(): funcao(): inteiro {
    var n = 0;
    retorna funcao(): inteiro {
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

**Consultas em cadeia.** Os métodos de vetor que recebem uma função
devolvem um vetor novo, então dá para encadear uma consulta inteira, como no
LINQ do C# e nas streams do Java:

```gandr
classe Aluno {
    nome: texto;
    turma: texto;
    nota: real;

    construtor(nome: texto, turma: texto, nota: real) {
        isto.nome = nome;
        isto.turma = turma;
        isto.nota = nota;
    }
}

var alunos = [
    novo Aluno("Ana", "A", 9.5),
    novo Aluno("Bruno", "B", 6.0),
    novo Aluno("Carla", "A", 7.5),
    novo Aluno("Davi", "B", 8.0),
    novo Aluno("Eva", "A", 5.5)
];

var aprovados = alunos
    .filtrar(a => a.nota >= 7)
    .ordenadoPorDecrescente(a => a.nota)
    .mapear(a => a.nome);
escreva(aprovados);

var porTurma = alunos.agruparPor(a => a.turma);
para cada turma em porTurma.chaves() {
    var notas = porTurma[turma].mapear(a => a.nota);
    escreva(turma, notas.media());
}

escreva(alunos.maximoPor(a => a.nota).nome);
escreva(alunos.contarQuando(a => a.nota < 7), "abaixo de 7");
escreva(alunos.mapear(a => a.turma).distintos());
```

```saida
["Ana", "Davi", "Carla"]
A 7.5
B 7.0
Ana
2 abaixo de 7
["A", "B"]
```

| C# (LINQ) | Java (streams) | Gandr |
|---|---|---|
| `Where` | `filter` | `filtrar` |
| `Select` | `map` | `mapear` |
| `SelectMany` | `flatMap` | `mapearEAchatar` |
| `OrderBy`, `OrderByDescending` | `sorted` | `ordenadoPor`, `ordenadoPorDecrescente` |
| `GroupBy` | `groupingBy` | `agruparPor` |
| `Distinct`, `DistinctBy` | `distinct` | `distintos`, `distintosPor` |
| `Take`, `Skip` | `limit`, `skip` | `pegar`, `pular` |
| `TakeWhile`, `SkipWhile` | `takeWhile`, `dropWhile` | `pegarEnquanto`, `pularEnquanto` |
| `MaxBy`, `MinBy` | `max`, `min` com comparador | `maximoPor`, `minimoPor` |
| `Count(f)` | `filter(f).count()` | `contarQuando` |
| `Any`, `All` | `anyMatch`, `allMatch` | `algum`, `todos` |
| `Union`, `Intersect`, `Except` | sem equivalente direto | `uniao`, `intersecao`, `exceto` |
| `ToDictionary` | `toMap` | `paraDicionario` |
| `Aggregate` | `reduce` | `reduzir` |

`ordenadoPor` devolve uma cópia ordenada; `ordenarPor` ordena o próprio vetor.
Se você escrever o nome do C# ou do Java, o verificador diz qual é o do Gandr:
`v.Where(...)` dá E2009 com a sugestão `filtrar`, e o editor troca com um
clique.

## Exercícios resolvidos

**R17.1** Uma folha de pagamento com tipos diferentes de funcionários,
somada por polimorfismo.

```gandr
classe abstrata Funcionario {
    nome: texto;

    construtor(nome: texto) {
        isto.nome = nome;
    }

    abstrato pagamento(): real;
}

classe Mensalista herda Funcionario {
    salario: real = 0;

    @sobrescreve
    pagamento(): real {
        retorna isto.salario;
    }
}

classe Horista herda Funcionario {
    horas: inteiro = 0;
    valorHora: real = 0;

    @sobrescreve
    pagamento(): real {
        retorna isto.horas * isto.valorHora;
    }
}

var ana = novo Mensalista("Ana");
ana.salario = 4500;
var beto = novo Horista("Beto");
beto.horas = 120;
beto.valorHora = 25;
var folha: Funcionario[] = [ana, beto];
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
tipo Operacao = funcao(real, real): real;

var operacoes: dicionario<texto, Operacao> = {
    "+": (a: real, b: real) => a + b,
    "-": (a: real, b: real) => a - b,
    "*": (a: real, b: real) => a * b,
    "/": (a: real, b: real) => a / b,
};

para cada expressao em ["6 * 7", "10 - 4", "9 / 2", "2 ^ 3"] {
    var p = expressao.dividir(" ");
    se operacoes.contem(p[1]) {
        escreva(expressao, "=", operacoes[p[1]](real(p[0]), real(p[2])));
    } senao {
        escreva(expressao, ": operação desconhecida");
    }
}
```

```saida
6 * 7 = 42.0
10 - 4 = 6.0
9 / 2 = 4.5
2 ^ 3 : operação desconhecida
```

`tipo Operacao = ...` dá um nome a um tipo, o que deixa declarações longas
mais legíveis.

## Exercícios propostos

1. Crie a hierarquia `Forma` com `area()` e mostre a forma de maior área de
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
- Métodos e construtores podem ter várias versões com tipos de parâmetro
  diferentes; o verificador escolhe a que pede menos conversões e acusa a
  chamada ambígua (E2103) ou sem versão (E2104).
- Funções são valores: lambdas, `mapear`, `filtrar`, `reduzir` e
  fechamentos.
