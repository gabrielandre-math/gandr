---
titulo: Exceções
parte: Erros
resumo: Tratar erros com tente e pegue, separar por tipo, senão e finalmente, lançar com falhar e criar classes de erro próprias.
livro: 20-excecoes
---

Alguns erros só aparecem com o programa rodando: um texto que não é número,
uma divisão por zero, um arquivo que não existe. `tente` executa um bloco; se
algo falhar lá dentro, o programa pula para o `pegue` em vez de parar.

```gandr
para cada t em ["42", "abc", "7"] {
    tente {
        var n = inteiro(t);
        escreva("o dobro de", n, "é", n * 2);
    } pegue (erro) {
        escreva("não consegui converter", t, ":", erro.mensagem);
    }
}
escreva("o programa continua");
```

```saida
o dobro de 42 é 84
não consegui converter abc : não dá para converter "abc" em inteiro
o dobro de 7 é 14
o programa continua
```

## Separando por tipo

Cada `pegue` pode dizer que tipo de erro trata. Com `|`, um mesmo `pegue`
aceita mais de um tipo.

```gandr
funcao testar(i: inteiro) {
    var v = [10, 20, 30];
    var d = {"a": 1};
    tente {
        escolha i {
            caso 0: escreva(v[5]);
            caso 1: escreva(10 / (i - 1));
            caso 2: escreva(d["z"]);
            padrao: escreva("tudo certo");
        }
    } pegue (erro: ErroDeIndice | ErroDeChave) {
        escreva("busca falhou:", tipo de erro);
    } pegue (erro: ErroAritmetico) {
        escreva("conta falhou:", erro.mensagem);
    }
}

para i em 0..4 {
    testar(i);
}
```

```saida
busca falhou: ErroDeIndice
conta falhou: divisão por zero
busca falhou: ErroDeChave
tudo certo
```

## `senao` e `finalmente`

O `senao` roda só quando nada falhou. O `finalmente` roda sempre, com erro ou
sem, e é o lugar de fechar o que foi aberto.

```gandr
funcao dividir(a: inteiro, b: inteiro) {
    tente {
        escreva("resultado:", a / b);
    } pegue (erro: ErroAritmetico) {
        escreva("erro:", erro.mensagem);
    } senao {
        escreva("conta feita sem problemas");
    } finalmente {
        escreva("fim da tentativa");
    }
}

dividir(10, 2);
dividir(1, 0);
```

```saida
resultado: 5
conta feita sem problemas
fim da tentativa
erro: divisão por zero
fim da tentativa
```

## Lançando com `falhar`

Uma função que recebe um valor que não faz sentido avisa quem chamou com
`falhar`. Quem chamou decide se trata ou deixa o programa parar.

```gandr
funcao raizQuadrada(x: real): real {
    se x < 0 {
        falhar ErroDeValor("não existe raiz real de número negativo");
    }
    retorna raiz(x);
}

escreva(raizQuadrada(16));
tente {
    escreva(raizQuadrada(-4));
} pegue (erro: ErroDeValor) {
    escreva("valor recusado:", erro.mensagem);
}
```

```saida
4.0
valor recusado: não existe raiz real de número negativo
```

## Erros próprios

Uma classe que herda de `Erro` pode carregar dados além da mensagem.

```gandr
classe SaldoInsuficiente herda Erro {
    faltam: real;

    construtor(faltam: real) {
        super.construtor("saldo insuficiente: faltam R$ ${faltam:.2}");
        isto.faltam = faltam;
    }
}

classe Conta {
    privado saldo: real = 100;

    sacar(valor: real) {
        se valor > isto.saldo {
            falhar novo SaldoInsuficiente(valor - isto.saldo);
        }
        isto.saldo -= valor;
    }
}

var c = novo Conta();
tente {
    c.sacar(30);
    c.sacar(100);
} pegue (erro: SaldoInsuficiente) {
    escreva(erro.mensagem);
    escreva("dá para sacar até", 70);
}
```

```saida
saldo insuficiente: faltam R$ 30,00
dá para sacar até 70
```

## Os erros prontos

| Tipo | Quando aparece |
|---|---|
| `ErroDeIndice` | posição fora do vetor ou do texto |
| `ErroDeChave` | chave que não existe no dicionário |
| `ErroAritmetico` | divisão inteira por zero e parecidos |
| `ErroDeValor` | valor que não serve, como `inteiro("abc")` |
| `Erro` | a mãe de todos; `pegue (erro)` sem tipo pega qualquer um |

## Erros comuns

Um erro que ninguém trata para o programa e mostra onde aconteceu e quais
funções foram chamadas até ali:

```gandr erro
funcao validarIdade(idade: inteiro) {
    se idade < 0 {
        falhar ErroDeValor("idade negativa: ${idade}");
    }
}

funcao cadastrar(nome: texto, idade: inteiro) {
    validarIdade(idade);
    escreva("cadastrado:", nome);
}

cadastrar("Ana", 20);
cadastrar("Bia", -3);
```

```erro
erro[E3050]: ErroDeValor: idade negativa: -3
 --> programa.gandr:3:9
  |
3 |         falhar ErroDeValor("idade negativa: ${idade}");
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em validarIdade (programa.gandr:3:9)
      em cadastrar (programa.gandr:8:5)
      em principal (programa.gandr:13:1)
  = explicação: o erro foi lançado com `falhar` e nenhum `tente ... pegue` o tratou
  = sugestão: envolva a chamada num `tente` e trate o erro num `pegue`
  = saiba mais: gandr explicar E3050
```
