---
titulo: Membros estáticos
parte: Orientação a objetos
resumo: Campos e métodos que pertencem à classe e não a cada objeto, como contadores e funções utilitárias.
livro: 14-classes-e-objetos
---

Um campo comum existe uma vez em cada objeto. Um campo `estático` existe uma
vez só, na classe, e é lido pelo nome dela: `Aluno.quantidade`.

```gandr
classe Aluno {
    estático quantidade: inteiro = 0;
    nome: texto;
    matrícula: inteiro;

    construtor(nome: texto) {
        Aluno.quantidade += 1;
        isto.nome = nome;
        isto.matrícula = 2025000 + Aluno.quantidade;
    }
}

var a = novo Aluno("Ana");
var b = novo Aluno("Bruno");
escreva(a.matrícula, b.matrícula, Aluno.quantidade);
```

```saida
2025001 2025002 2
```

## Métodos estáticos

Um método `estático` não tem `isto`: ele não age sobre um objeto. Serve para
funções que fazem sentido junto da classe, como conversões e formas
alternativas de criar objetos.

```gandr
classe Temperatura {
    celsius: real;

    construtor(celsius: real) {
        isto.celsius = celsius;
    }

    estático deFahrenheit(f: real): Temperatura {
        retorna novo Temperatura((f - 32) * 5 / 9);
    }

    estático média(lista: Temperatura[]): real {
        retorna somar([t.celsius para cada t em lista]) / tamanho(lista);
    }
}

var dia = [novo Temperatura(20), novo Temperatura(30), Temperatura.deFahrenheit(77)];
escreva(dia[2].celsius, Temperatura.média(dia));
```

```saida
25.0 25.0
```

## Constantes da classe

Um valor que nunca muda e vale para todos os objetos fica bem como estático
constante.

```gandr
classe Círculo {
    estático const PI_APROX: real = 3.14;
    raio: real;

    construtor(raio: real) {
        isto.raio = raio;
    }

    área(): real {
        retorna Círculo.PI_APROX * isto.raio * isto.raio;
    }
}

escreva(novo Círculo(10).área());
```

```saida
314.0
```

## Erros comuns

Um método estático não tem objeto, então `isto` não existe ali:

```gandr erro
classe Contador {
    valor: inteiro = 0;

    estático zerar() {
        isto.valor = 0;
    }
}

Contador.zerar();
```

```erro
erro[E2041]: métodos estáticos não têm `isto`
 --> programa.gandr:5:9
  |
5 |         isto.valor = 0;
  |         ^^^^ aqui não há objeto
  |
  = explicação: `isto` é o objeto cujo método está rodando
  = saiba mais: gandr explicar E2041

1 erro encontrado; o programa não foi executado.
```
