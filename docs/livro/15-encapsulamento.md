# Capítulo 15. Encapsulamento

> **Objetivos.** Proteger o estado de um objeto com `privado` e
> `protegido`; garantir invariantes nos métodos; expor valores com acessores
> `obter` e `definir`; e usar registros para dados imutáveis.

## 15.1 O problema

Uma conta bancária não deveria ficar com saldo negativo por causa de um
"saque" que alguém escreveu direto no campo. Se qualquer parte do programa
pode mudar `conta.saldo`, nenhuma regra está garantida. **Encapsular** é
esconder o estado e permitir mudanças só por métodos que conferem as regras.

## 15.2 `privado` e `público`

Todo membro é `público` por padrão. Um membro `privado` só pode ser usado
pelos métodos da própria classe:

```gandr erro
classe Conta {
    privado saldo: real = 0;

    depositar(valor: real) {
        isto.saldo += valor;
    }
}

var c = novo Conta();
c.depositar(50);
c.saldo = 1000;
```

```erro
erro[E2031]: `saldo` é privado em `Conta`
  --> programa.gandr:11:3
   |
11 | c.saldo = 1000;
   |   ^^^^^ membro privado
   |
   = explicação: só os métodos de `Conta` podem usá-lo
   = sugestão: use um método público da classe, ou um `obter`
   = saiba mais: gandr explicar E2031

1 erro encontrado; o programa não foi executado.
```

O erro aparece antes de o programa rodar. A sugestão aponta o caminho: um
método público, ou um acessor.

## 15.3 Invariantes

Uma **invariante** é uma regra que vale sempre para os objetos da classe: "o
saldo nunca é negativo", "o mês está entre 1 e 12". Com o estado privado,
basta que cada método público a preserve. Quando alguém tenta quebrá-la, o
método **falha** com um erro (capítulo 20 detalha as exceções):

```gandr
classe Conta {
    privado saldo: real = 0;
    titular: texto;

    construtor(titular: texto) {
        isto.titular = titular;
    }

    depositar(valor: real) {
        se valor <= 0 {
            falhar ErroDeValor("o depósito precisa ser positivo");
        }
        isto.saldo += valor;
    }

    sacar(valor: real) {
        se valor > isto.saldo {
            falhar ErroDeValor("saldo insuficiente");
        }
        isto.saldo -= valor;
    }

    obter saldoAtual: real {
        retorna isto.saldo;
    }
}

var c = novo Conta("Ana");
c.depositar(100);
c.sacar(30);
escreva(c.titular, c.saldoAtual);
tente {
    c.sacar(500);
} pegue (erro) {
    escreva("não foi possível:", erro.mensagem);
}
escreva(c.saldoAtual);
```

```saida
Ana 70.0
não foi possível: saldo insuficiente
70.0
```

## 15.4 Acessores `obter` e `definir`

`obter nome: tipo { ... }` cria um valor que se lê como um campo, mas é
calculado por um método. `definir nome(v) { ... }` faz o mesmo para a
escrita. Quem usa a classe escreve `t.fahrenheit = 212` e não precisa saber
como a temperatura é guardada por dentro:

```gandr
classe Temperatura {
    privado celsius: real = 0;

    obter graus: real {
        retorna isto.celsius;
    }

    obter fahrenheit: real {
        retorna isto.celsius * 9 / 5 + 32;
    }

    definir fahrenheit(f: real) {
        isto.celsius = (f - 32) * 5 / 9;
    }
}

var t = novo Temperatura();
t.fahrenheit = 212;
escreva(t.graus, t.fahrenheit);
```

```saida
100.0 212.0
```

Um `obter` sem `definir` dá um valor só de leitura, como o `saldoAtual` da
conta: pode ser lido de fora, mas não atribuído.

### Propriedades automáticas

Quando o acessor só lê e escreve um campo, sem conta nenhuma, o par `obter`
e `definir` é repetição. A propriedade automática diz o mesmo numa linha,
como `{ get; private set; }` do C#:

```gandr
classe Conta {
    titular: texto { obter; }
    saldo: real { obter; privado definir; } = 0.0;
    limite: real { obter; definir; } = 100.0;

    construtor(titular: texto) {
        isto.titular = titular;
    }

    depositar(valor: real) {
        se valor <= 0 {
            falhar ErroDeValor("depósito precisa ser positivo");
        }
        isto.saldo += valor;
    }
}

var c = novo Conta("Ana");
c.depositar(50.0);
c.limite = 200.0;
escreva(c.titular, c.saldo, c.limite);
```

```saida
Ana 50.0 200.0
```

- `{ obter; }`: todos leem e ninguém muda depois do construtor (E2008).
- `{ obter; privado definir; }`: todos leem e só a própria classe muda
  (E2031 fora dela). `protegido definir` deixa as subclasses mudarem também.
- `{ obter; definir; }`: todos leem e mudam. Parece um campo público, mas
  o nome já está pronto para virar acessor com regra sem mudar quem usa.

Na tradução para Java cada propriedade vira um campo privado com
`getTitular()`, `getSaldo()` e `setSaldo(...)`, com a visibilidade que o
`definir` pede; em C# vira a propriedade automática `{ get; private set; }`.

## 15.5 `protegido`

`protegido` fica entre os dois: o membro é visível na classe e nas classes
que herdam dela (capítulo 16), mas não fora delas.

```gandr erro
classe Animal {
    protegido energia: inteiro = 10;
}

classe Cachorro herda Animal {
    brincar() {
        isto.energia -= 3;
    }
}

var rex = novo Cachorro();
rex.brincar();
escreva(rex.energia);
```

```erro
erro[E2031]: `energia` é protegido em `Animal`
  --> programa.gandr:13:13
   |
13 | escreva(rex.energia);
   |             ^^^^^^^ membro protegido
   |
   = explicação: só `Animal` e as classes que herdam dela podem usá-lo
   = sugestão: use um método público da classe, ou um `obter`
   = saiba mais: gandr explicar E2031

1 erro encontrado; o programa não foi executado.
```

## 15.6 Registros: dados que não mudam

Às vezes o objeto é só um conjunto de valores que não deve mudar: um ponto,
uma data, uma cor. Para isso existe o **registro**: imutável, com igualdade
por valor e um `paraTexto` pronto. Os campos são passados pelo nome:

```gandr
registro Ponto {
    x: real;
    y: real;
}

var p = Ponto(x: 1, y: 2);
var q = Ponto(x: 1, y: 2);
escreva(p, p.x);
escreva(p == q);
var r = p.com(y: 5);
escreva(r, p);
```

```saida
Ponto(x: 1.0, y: 2.0) 1.0
verdadeiro
Ponto(x: 1.0, y: 5.0) Ponto(x: 1.0, y: 2.0)
```

`p.com(y: 5)` cria uma cópia com um campo trocado; o original continua igual.
Tentar mudar um campo é erro:

```gandr erro
registro Ponto {
    x: real;
    y: real;
}

var p = Ponto(x: 1, y: 2);
p.x = 10;
```

```erro
erro[E2008]: os campos de um registro não mudam (`x`)
 --> programa.gandr:7:3
  |
7 | p.x = 10;
  |   ^ registro é imutável
  |
  = sugestão: crie uma cópia alterada: `p.com(x: novoValor)`
  = saiba mais: gandr explicar E2008

1 erro encontrado; o programa não foi executado.
```

## 15.7 Quanto esconder

Uma boa regra é começar com tudo privado e abrir só o que os usuários da
classe realmente precisam. Cada membro público é uma promessa: se ele mudar,
todo código que o usa precisa mudar junto. Métodos auxiliares, usados só por
dentro, também podem ser privados.

## Exercícios resolvidos

**R15.1** Uma classe `Relogio` que guarda horas e minutos, aceita só valores
válidos e avança minuto a minuto.

```gandr
classe Relogio {
    privado horas: inteiro = 0;
    privado minutos: inteiro = 0;

    construtor(horas: inteiro, minutos: inteiro) {
        se horas < 0 ou horas > 23 ou minutos < 0 ou minutos > 59 {
            falhar ErroDeValor("hora inválida");
        }
        isto.horas = horas;
        isto.minutos = minutos;
    }

    avancar(minutos: inteiro) {
        var total = (isto.horas * 60 + isto.minutos + minutos) % (24 * 60);
        isto.horas = total / 60;
        isto.minutos = total % 60;
    }

    paraTexto(): texto {
        var h = "${isto.horas}";
        var m = "${isto.minutos}";
        se tamanho(h) == 1 {
            h = "0" + h;
        }
        se tamanho(m) == 1 {
            m = "0" + m;
        }
        retorna h + ":" + m;
    }
}

var r = novo Relogio(23, 45);
r.avancar(30);
escreva(r);
tente {
    var invalido = novo Relogio(25, 0);
    escreva(invalido);
} pegue (erro) {
    escreva(erro.mensagem);
}
```

```saida
00:15
hora inválida
```

**R15.2** Uma `Pilha` que esconde o vetor interno e só deixa empilhar,
desempilhar e consultar o topo.

```gandr
classe PilhaDeTextos {
    privado itens: texto[] = [];

    empilhar(x: texto) {
        isto.itens.adicionar(x);
    }

    desempilhar(): texto {
        se isto.itens.vazio() {
            falhar ErroDeValor("pilha vazia");
        }
        retorna isto.itens.removerUltimo();
    }

    obter topo: texto {
        retorna isto.itens.ultimo();
    }

    obter tamanho: inteiro {
        retorna isto.itens.tamanho();
    }
}

var p = novo PilhaDeTextos();
p.empilhar("a");
p.empilhar("b");
p.empilhar("c");
escreva(p.topo, p.tamanho);
escreva(p.desempilhar(), p.desempilhar(), p.tamanho);
```

```saida
c 3
c b 1
```

## Exercícios propostos

1. Crie `ContaPoupança` com taxa de juros privada e um método que aplica os
   juros do mês.
2. Crie `Data` com campos privados e um construtor que recusa datas
   inválidas (inclusive 29 de fevereiro em ano não bissexto).
3. Transforme a `Fracao` do capítulo 14 num registro, com um método
   `simplificada()` que devolve outro registro.
4. Crie `Senha` que guarda o texto privado e só oferece `confere(tentativa)`.
5. Crie `Inventário` com um dicionário privado de produtos e quantidades e
   métodos para entrada, saída (sem deixar negativo) e consulta.

Exercícios com correção automática: `exercicios/poo/15_encapsulamento`.

## Resumo

- `privado` esconde o membro fora da classe; `protegido` o mostra também às
  subclasses; `público` é o padrão.
- Métodos públicos preservam as invariantes e falham quando alguém tenta
  quebrá-las.
- `obter` e `definir` criam acessores que se usam como campos;
  `saldo: real { obter; privado definir; }` cria a propriedade automática.
- `registro` cria valores imutáveis com igualdade por valor e `com(...)`.
