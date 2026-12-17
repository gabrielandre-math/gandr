# Capítulo 16. Herança

> **Objetivos.** Criar classes a partir de outras com `herda`; chamar o
> construtor e os métodos da classe mãe com `super`; sobrescrever métodos com
> `@sobrescreve`; usar classes abstratas; e saber quando a herança não é a
> melhor escolha.

## 16.1 "É um"

Um estudante **é uma** pessoa; um círculo **é uma** forma. Quando uma classe
é um caso particular de outra, ela pode **herdar** os campos e os métodos da
mais geral e acrescentar ou trocar o que for diferente. A classe geral se
chama **mãe** (ou superclasse); a particular, **filha** (ou subclasse).

```gandr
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
escreva(ana.nome, ana é Pessoa, ana é Estudante);
```

```saida
Sou Ana, tenho 19 anos
Ana está estudando Computação
Ana verdadeiro verdadeiro
```

- `classe Estudante herda Pessoa` faz `Estudante` ter tudo o que `Pessoa`
  tem.
- `super.construtor(nome, idade)` chama o construtor da mãe, que cuida dos
  campos dela. Deve ser a primeira coisa do construtor da filha.
- `ana é Pessoa` testa se o objeto é daquela classe ou de uma filha dela.

O Gandr tem herança **simples**: cada classe herda de no máximo uma. Para
reaproveitar comportamento de várias fontes, há as interfaces (capítulo 18) e
as mesclas.

## 16.2 Sobrescrevendo métodos

A filha pode trocar a implementação de um método da mãe. A marca
`@sobrescreve` é obrigatória e serve de proteção: se o nome estiver errado e
nada for sobrescrito, o Gandr acusa.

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

`super.apresentar()` chama a versão da mãe, para não repetir o código dela.

Esquecendo a marca:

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

E errando o nome:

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

## 16.3 Classes abstratas

Algumas classes existem só para serem herdadas: não faz sentido criar uma
"forma" que não é nenhuma forma em particular. Uma classe **abstrata** não
pode ser instanciada e pode ter métodos **abstratos**, sem corpo, que cada
filha é obrigada a escrever:

```gandr
classe abstrata Forma {
    abstrato área(): real;

    abstrato nome(): texto;

    descrever(): texto {
        retorna "${isto.nome()} de área ${formatar(isto.área(), casas: 2)}";
    }
}

classe Círculo herda Forma {
    raio: real;

    construtor(raio: real) {
        isto.raio = raio;
    }

    @sobrescreve
    área(): real {
        retorna 3.14159 * isto.raio * isto.raio;
    }

    @sobrescreve
    nome(): texto {
        retorna "círculo";
    }
}

classe Quadrado herda Forma {
    lado: real;

    construtor(lado: real) {
        isto.lado = lado;
    }

    @sobrescreve
    área(): real {
        retorna isto.lado * isto.lado;
    }

    @sobrescreve
    nome(): texto {
        retorna "quadrado";
    }
}

escreva(novo Círculo(1).descrever());
escreva(novo Quadrado(3).descrever());
```

```saida
círculo de área 3,14
quadrado de área 9,00
```

Repare que `descrever` foi escrito uma vez só, na mãe, e chama `área` e
`nome`, que cada filha implementa do seu jeito. Esse é o começo do
polimorfismo (capítulo 17).

```gandr erro
classe abstrata Forma {
    abstrato área(): real;
}

var f: Forma = novo Forma();
escreva(f.área());
```

```erro
erro[E2035]: a classe `Forma` é abstrata e não cria objetos
 --> programa.gandr:5:21
  |
5 | var f: Forma = novo Forma();
  |                     ^^^^^ criação inválida
  |
  = sugestão: crie um objeto de uma classe que herda de `Forma`
  = saiba mais: gandr explicar E2035

1 erro encontrado; o programa não foi executado.
```

## 16.4 Cadeias de herança

Uma filha pode ser mãe de outra. Os campos e métodos se acumulam pela cadeia,
e `super` sempre se refere à mãe imediata:

```gandr
classe Veículo {
    rodas: inteiro;

    construtor(rodas: inteiro) {
        isto.rodas = rodas;
    }

    descrição(): texto {
        retorna "veículo com ${isto.rodas} rodas";
    }
}

classe Carro herda Veículo {
    construtor() {
        super.construtor(4);
    }

    @sobrescreve
    descrição(): texto {
        retorna "carro, " + super.descrição();
    }
}

classe Táxi herda Carro {
    @sobrescreve
    descrição(): texto {
        retorna "táxi, " + super.descrição();
    }
}

escreva(novo Táxi().descrição());
```

```saida
táxi, carro, veículo com 4 rodas
```

## 16.5 Herança ou composição

Herança cria uma ligação forte: toda mudança na mãe afeta as filhas. Use
herança só quando a relação "é um" for verdadeira **sempre**. Quando a
relação é "tem um" (um carro **tem um** motor), prefira **composição**: um
campo com o outro objeto.

Um exemplo clássico de herança errada: um `Quadrado` herdando de
`Retângulo`. Matematicamente, todo quadrado é um retângulo, mas se
`Retângulo` tem `mudarLargura`, um quadrado que muda só a largura deixa de ser
quadrado. O capítulo 22 volta a esse problema (princípio da substituição de
Liskov).

```gandr
classe Motor {
    potência: inteiro;

    construtor(potência: inteiro) {
        isto.potência = potência;
    }

    ligar(): texto {
        retorna "motor de ${isto.potência} cv ligado";
    }
}

classe Carro {
    modelo: texto;
    motor: Motor;

    construtor(modelo: texto, motor: Motor) {
        isto.modelo = modelo;
        isto.motor = motor;
    }

    partir(): texto {
        retorna isto.modelo + ": " + isto.motor.ligar();
    }
}

escreva(novo Carro("Fusca", novo Motor(50)).partir());
```

```saida
Fusca: motor de 50 cv ligado
```

## Exercícios resolvidos

**R16.1** Funcionários: todo funcionário tem nome e salário-base; o gerente
recebe um bônus de 20%, e o vendedor, 5% das vendas.

```gandr
classe Funcionário {
    nome: texto;
    salárioBase: real;

    construtor(nome: texto, salárioBase: real) {
        isto.nome = nome;
        isto.salárioBase = salárioBase;
    }

    salário(): real {
        retorna isto.salárioBase;
    }
}

classe Gerente herda Funcionário {
    @sobrescreve
    salário(): real {
        retorna isto.salárioBase * 1.2;
    }
}

classe Vendedor herda Funcionário {
    vendas: real = 0;

    @sobrescreve
    salário(): real {
        retorna isto.salárioBase + isto.vendas * 0.05;
    }
}

var g = novo Gerente("Ana", 5000);
var v = novo Vendedor("Bruno", 2000);
v.vendas = 30000;
var f = novo Funcionário("Caio", 3000);
para cada pessoa em [g, v, f] {
    escreva("{:<6} R$ {:>9.2}".formatar(pessoa.nome, pessoa.salário()));
}
```

```saida
Ana    R$   6000,00
Bruno  R$   3500,00
Caio   R$   3000,00
```

O vetor `[g, v, f]` tem o tipo `Funcionário[]`, e cada elemento responde a
`salário()` com a versão da sua própria classe.

## Exercícios propostos

1. Crie `Animal` com `som()` e as filhas `Cachorro`, `Gato` e `Vaca`.
2. Crie `ContaBancária` e a filha `ContaEspecial`, que permite saldo negativo
   até um limite.
3. Crie a hierarquia abstrata `Forma` com `Triângulo`, `Retângulo` e
   `Círculo` e calcule a área total de um vetor de formas.
4. Crie `Produto` e a filha `ProdutoPerecível`, com data de validade e um
   desconto quando faltar pouco para vencer.
5. Reescreva um exemplo de herança deste capítulo usando composição e compare.

Exercícios com correção automática: `exercicios/poo/16_heranca`.

## Resumo

- `classe Filha herda Mãe` reaproveita campos e métodos; a herança é
  simples.
- `super.construtor(...)` e `super.método()` chamam a versão da mãe.
- `@sobrescreve` é obrigatório ao trocar um método da mãe e pega erros de
  nome.
- `classe abstrata` não é instanciada; `abstrato` obriga as filhas a
  implementar o método.
- Herança é para "é um"; para "tem um", use composição.
