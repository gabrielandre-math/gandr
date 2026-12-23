# Capítulo 20. Exceções

> **Objetivos.** Tratar erros com `tente`, `pegue`, `senao` e `finalmente`;
> lançar erros com `falhar`; conhecer a hierarquia de erros da biblioteca;
> criar classes de erro próprias; e decidir quando usar exceções e quando
> usar valores de retorno.

## 20.1 Quando algo dá errado

Um programa encontra situações que não pode resolver sozinho: o usuário
digitou letras onde se esperava um número, um arquivo não existe, um saque é
maior que o saldo. Sem tratamento, o programa para com a mensagem de erro.
Com **exceções**, o ponto onde o problema é descoberto **lança** um erro, e um
ponto mais acima, que sabe o que fazer, o **captura**.

```gandr
var entradas = ["42", "abc", "7"];
para cada t em entradas {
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

O bloco `tente` roda normalmente; se uma instrução falhar, o resto do bloco é
pulado e o `pegue` roda, com o erro na variável entre parênteses (o nome não
pode ser `e`, que é o operador lógico; `erro` é o costume).

## 20.2 A hierarquia de erros

Todo erro é um objeto de uma classe que herda de `Erro`. As mais comuns:

| Classe | Quando acontece |
|---|---|
| `ErroDeConversao` | `inteiro("abc")` |
| `ErroAritmetico` | divisão por zero, estouro |
| `ErroDeIndice` | posição fora do vetor |
| `ErroDeChave` | chave ausente no dicionário |
| `ErroDeValor` | valor inválido para a operação |
| `ErroDeTipo` | valor do tipo errado |
| `ErroDeArquivo` | arquivo que não existe ou não abre |

Um `pegue` pode escolher a classe; vários `pegue` são testados em ordem, e o
primeiro compatível trata o erro:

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

`pegue (erro: A | B)` trata duas classes no mesmo bloco.

Com arquivos (seção 9.6), o `tente` cobre o que `arquivos.existe` não vê, como
um arquivo apagado entre a pergunta e a leitura:

```gandr
importar arquivos;

funcao carregar(nome: texto): texto[] {
    tente {
        retorna arquivos.linhas(nome);
    } pegue (erro: ErroDeArquivo) {
        escreva("não consegui abrir", nome);
        retorna [];
    }
}

escreva(tamanho(carregar("turma.csv")), "linhas");
```

```saida
não consegui abrir turma.csv
0 linhas
```

## 20.3 `senao` e `finalmente`

O bloco `senao` roda quando o `tente` termina **sem** erro; o `finalmente`
roda **sempre**, com ou sem erro, e é o lugar de liberar recursos (fechar um
arquivo, por exemplo).

```gandr
funcao dividir(a: inteiro, b: inteiro) {
    tente {
        var r = a / b;
        escreva("resultado:", r);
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

## 20.4 Lançando erros com `falhar`

Os seus métodos também podem lançar erros, quando recebem algo que não podem
aceitar. Lançar um erro é melhor do que devolver um valor "estranho" que quem
chamou pode esquecer de conferir:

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

Um erro que ninguém captura sobe pelas funções até o programa principal e
encerra o programa, com a mensagem e a pilha de chamadas:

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

```saida
cadastrado: Ana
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

## 20.5 Erros próprios

Uma classe que herda de `Erro` (ou de uma das filhas) cria um tipo de erro
específico do seu programa, que pode carregar informações extras:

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
    escreva("sugestão: sacar até", 100 - 30, "ou depositar", erro.faltam);
}
```

```saida
saldo insuficiente: faltam R$ 30,00
sugestão: sacar até 70 ou depositar 30.0
```

Às vezes o tipo não basta para decidir: um erro de rede com código 503 vale
uma nova tentativa, um com código 404 não. `quando`, depois do `pegue`, filtra
o erro por uma condição (como o `when` do C#). Se a condição for falsa, o
`pegue` é pulado e o erro segue para o próximo, como se aquele bloco não
existisse:

```gandr
classe ErroDeRede herda Erro {
    codigo: inteiro;

    construtor(codigo: inteiro) {
        super.construtor("código ${codigo}");
        isto.codigo = codigo;
    }
}

para codigo em [503, 404, 401] {
    tente {
        falhar novo ErroDeRede(codigo);
    } pegue (erro: ErroDeRede) quando erro.codigo >= 500 {
        escreva("servidor fora do ar, tentar de novo");
    } pegue (erro: ErroDeRede) quando erro.codigo == 404 {
        escreva("endereço não existe");
    } pegue (erro) {
        escreva("outro erro:", erro.mensagem);
    }
}
```

```saida
servidor fora do ar, tentar de novo
endereço não existe
outro erro: código 401
```

O filtro já enxerga `erro` com o tipo do `pegue`, por isso `erro.codigo` vale
ali. Um `pegue` com `quando` não esconde os de baixo, porque pode deixar o erro
passar.

## 20.6 Asserções

`assercao condicao, "mensagem"` confere uma condição que **deve** ser sempre
verdadeira se o programa estiver certo. Se não for, é um erro de programação,
e o programa para:

```gandr erro
funcao media(v: real[]): real {
    assercao tamanho(v) > 0, "média de vetor vazio";
    retorna somar(v) / tamanho(v);
}

escreva(media([7.0, 8.0]));
escreva(media([]));
```

```saida
7.5
```

```erro
erro[E3040]: asserção falhou: média de vetor vazio
 --> programa.gandr:2:5
  |
2 |     assercao tamanho(v) > 0, "média de vetor vazio";
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em media (programa.gandr:2:5)
      em principal (programa.gandr:7:9)
  = saiba mais: gandr explicar E3040
```

Use asserções para erros de quem escreveu o código; use `falhar` com uma
classe de erro para situações que podem acontecer de verdade (entrada
inválida, recurso indisponível).

## 20.7 Exceção ou valor de retorno

Exceções são para situações **excepcionais**. Quando "não achar" é um
resultado normal, um valor opcional (`inteiro?`, que pode ser `nulo`) costuma
ser mais claro:

```gandr
funcao procurar(nomes: texto[], alvo: texto): inteiro? {
    para i em 0..tamanho(nomes) {
        se nomes[i] == alvo {
            retorna i;
        }
    }
    retorna nulo;
}

var nomes = ["Ana", "Bia"];
var pos = procurar(nomes, "Caio");
escreva(pos ?? -1);
se var p = procurar(nomes, "Bia") {
    escreva("Bia está na posição", p);
}
```

```saida
-1
Bia está na posição 1
```

`a ?? b` dá `a`, ou `b` se `a` for nulo; `se var p = ...` entra no bloco só
quando o valor não é nulo, já com `p` do tipo `inteiro`.

## Exercícios resolvidos

**R20.1** Leia números até "fim", ignorando as linhas inválidas, e mostre a
soma e quantas linhas foram ignoradas.

```gandr
var soma = 0;
var ignoradas = 0;
var linha = leia();
enquanto linha != "fim" {
    tente {
        soma += inteiro(linha);
    } pegue (erro: ErroDeConversao) {
        ignoradas += 1;
    }
    linha = leia();
}
escreva("soma:", soma, "ignoradas:", ignoradas);
```

```entrada
10
vinte
5
3,5
fim
```

```saida
soma: 15 ignoradas: 2
```

## Exercícios propostos

1. Escreva `lerInteiroPositivo()` que lança `ErroDeValor` para números
   negativos, e um programa que trata o erro pedindo de novo.
2. Crie a classe de erro `NotaInválida` com o valor recebido, e use-a numa
   classe `Boletim`.
3. Escreva uma função que divide dois números lidos e trata separadamente a
   conversão inválida e a divisão por zero.
4. Mostre a ordem em que `tente`, `pegue`, `senao` e `finalmente` rodam em
   três cenários: sem erro, com erro tratado e com erro não tratado.
5. Reescreva uma função que devolve `-1` para "não achei" usando `inteiro?`.

Exercícios com correção automática: `exercicios/poo/20_excecoes`.

## Resumo

- `tente { } pegue (erro: Classe) { } senao { } finalmente { }` trata erros;
  `finalmente` roda sempre.
- `falhar ErroDeValor("...")` lança um erro; sem tratamento, ele sobe até
  encerrar o programa com a pilha de chamadas.
- Classes que herdam de `Erro` criam erros próprios com dados extras.
- `pegue (erro: Classe) quando condicao` só pega o erro quando a condição é
  verdadeira; senão ele segue para o próximo `pegue`.
- `assercao` confere erros de programação; opcionais (`T?`, `??`,
  `se var`) servem para ausências normais.
