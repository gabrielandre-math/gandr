---
titulo: Construtor e paraTexto
parte: Orientação a objetos
resumo: Garantir um objeto válido desde a criação, parâmetros com padrão no construtor e o método paraTexto para escrever objetos.
livro: 14-classes-e-objetos
---

O construtor roda uma vez, quando o objeto é criado com `novo`. É o lugar de
receber os valores obrigatórios e de recusar os inválidos, para que nunca
exista um objeto em estado errado.

```gandr
classe Fracao {
    num: inteiro;
    den: inteiro;

    construtor(num: inteiro, den: inteiro = 1) {
        se den == 0 {
            falhar ErroDeValor("o denominador não pode ser zero");
        }
        var a, b = absoluto(num), absoluto(den);
        enquanto b != 0 {
            a, b = b, a % b;
        }
        isto.num = num / a;
        isto.den = den / a;
    }

    somar(outra: Fracao): Fracao {
        retorna novo Fracao(isto.num * outra.den + outra.num * isto.den, isto.den * outra.den);
    }

    paraTexto(): texto {
        retorna "${isto.num}/${isto.den}";
    }
}

var meio = novo Fracao(1, 2);
var terco = novo Fracao(1, 3);
escreva(meio.somar(terco), novo Fracao(6, 8), novo Fracao(5));
```

```saida
5/6 3/4 5/1
```

O construtor simplifica a fração na criação, então todo objeto `Fracao` já
está na forma reduzida. O `den: inteiro = 1` deixa criar uma fração inteira
só com o numerador.

## `paraTexto`

Sem `paraTexto`, escrever um objeto mostra só a classe e um número. Com ele,
`escreva`, `texto(obj)` e a interpolação usam o texto que você escolheu.

```gandr
classe Ponto {
    x: real;
    y: real;

    construtor(x: real, y: real) {
        isto.x = x;
        isto.y = y;
    }

    paraTexto(): texto {
        retorna "(${isto.x}, ${isto.y})";
    }
}

classe Sem {
}

var a = novo Ponto(0, 0);
var b = novo Ponto(3, 4);
escreva(a, b);
escreva("de " + texto(a) + " até ${b}");
escreva(novo Sem());
```

```saida
(0.0, 0.0) (3.0, 4.0)
de (0.0, 0.0) até (3.0, 4.0)
<Sem #3>
```

## Recusando valores inválidos

Quando o construtor falha, o objeto não chega a existir. Quem criou pode
tratar o erro com `tente`.

```gandr
classe Relogio {
    horas: inteiro;
    minutos: inteiro;

    construtor(horas: inteiro, minutos: inteiro) {
        se horas < 0 ou horas > 23 ou minutos < 0 ou minutos > 59 {
            falhar ErroDeValor("hora inválida: ${horas}:${minutos}");
        }
        isto.horas = horas;
        isto.minutos = minutos;
    }
}

tente {
    var r = novo Relogio(25, 0);
    escreva(r.horas);
} pegue (erro) {
    escreva(erro.mensagem);
}
```

```saida
hora inválida: 25:0
```

## Erros comuns

Chamar o construtor com argumentos a menos:

```gandr erro
classe Ponto {
    x: real;
    y: real;

    construtor(x: real, y: real) {
        isto.x = x;
        isto.y = y;
    }
}

var p = novo Ponto(1);
escreva(p.x);
```

```erro
erro[E2006]: `Ponto` precisa de 2 argumentos, mas recebeu 1
  --> programa.gandr:11:9
   |
11 | var p = novo Ponto(1);
   |         ^^^^^^^^^^^^^ falta `y`
   |
   = saiba mais: gandr explicar E2006

1 erro encontrado; o programa não foi executado.
```
