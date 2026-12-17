---
titulo: Encapsulamento
parte: Orientação a objetos
resumo: Esconder campos com privado, expor leitura com obter e escrita controlada com definir, e o que protegido muda na herança.
livro: 15-encapsulamento
---

Se qualquer parte do programa pode escrever `conta.saldo = 1000`, a regra
"saque só com saldo" não vale nada. Encapsular é esconder o campo e deixar
mexer nele só pelos métodos que conferem as regras.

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

## Métodos que guardam as regras

O campo fica `privado`. Os métodos conferem os valores antes de mudar o
estado, e um `obter` deixa ler o saldo como se fosse um campo, sem permitir
escrita.

```gandr diagrama=classes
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

No diagrama, `-` marca o que é privado e `+` o que é público.

## `obter` e `definir`

Uma propriedade pode ter as duas partes. Por fora parece um campo; por
dentro, cada leitura e escrita passa por código seu. Aqui a temperatura é
guardada em Celsius, mas pode ser lida e escrita em Fahrenheit.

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

## As três visibilidades

| Palavra | Quem enxerga |
|---|---|
| (nenhuma) | qualquer parte do programa |
| `protegido` | a própria classe e as classes filhas |
| `privado` | só a própria classe |

`protegido` deixa a classe filha usar o campo, mas continua escondido de
fora:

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

## Erros comuns

Uma propriedade só com `obter` não aceita escrita:

```gandr erro
classe Círculo {
    raio: real = 1;

    obter área: real {
        retorna 3.14159 * isto.raio * isto.raio;
    }
}

var c = novo Círculo();
c.área = 10;
```

```erro
erro[E2008]: `área` só pode ser lido
  --> programa.gandr:10:3
   |
10 | c.área = 10;
   |   ^^^^ tem `obter` mas não tem `definir`
   |
   = sugestão: acrescente `definir área(valor: Tipo) { ... }` na classe
   = saiba mais: gandr explicar E2008

1 erro encontrado; o programa não foi executado.
```
