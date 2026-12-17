---
titulo: Funções
parte: Funções
resumo: Declarar funções com parâmetros e retorno, tipos, valores padrão, argumentos nomeados e escopo.
livro: 06-funcoes
---

Uma função dá nome a um trecho de código que se repete ou que merece ser
pensado separado. Ela é declarada com `funcao` (ou `funcao`) e chamada pelo
nome.

```gandr
funcao saudar(nome) {
    escreva("Olá,", nome + "!");
}

saudar("Ana");
saudar("Bruno");
```

```saida
Olá, Ana!
Olá, Bruno!
```

## Retorno

`retorna` devolve um valor e encerra a função na hora.

```gandr
funcao area(largura, altura) {
    retorna largura * altura;
}

var a = area(3, 4);
escreva(a, area(2, 5) + area(1, 1));
```

```saida
12 11
```

## Tipos nos parâmetros e no retorno

Os tipos são opcionais, mas ajudam: o compilador recusa uma chamada com o
tipo errado e confere se todos os caminhos retornam.

```gandr
funcao media(a: real, b: real): real {
    retorna (a + b) / 2;
}

funcao ePar(n: inteiro): logico {
    retorna n % 2 == 0;
}

escreva(media(7, 8.5), ePar(10));
```

```saida
7.75 verdadeiro
```

## Valores padrão e argumentos nomeados

Um parâmetro com `= valor` pode ser omitido na chamada. Na chamada, dá para
dizer o nome do parâmetro, o que permite pular os do meio e trocar a ordem.

```gandr
funcao precoFinal(preco: real, desconto: real = 0, frete: real = 10): real {
    retorna preco - preco * desconto / 100 + frete;
}

escreva(precoFinal(100));
escreva(precoFinal(100, 20));
escreva(precoFinal(100, frete: 0));
escreva(precoFinal(frete: 5, preco: 50, desconto: 10));
```

```saida
110.0
90.0
100.0
50.0
```

## Escopo

Variáveis criadas dentro de uma função só existem lá. Um parâmetro é uma
cópia do valor para números, textos e lógicos: mudar o parâmetro não muda a
variável de quem chamou.

```gandr
funcao zerar(x: inteiro) {
    x = 0;
    escreva("dentro:", x);
}

var n = 5;
zerar(n);
escreva("fora:", n);
```

```saida
dentro: 0
fora: 5
```

Vetores e objetos são diferentes: a função recebe a mesma caixa na memória,
e uma mudança feita lá aparece fora. Veja **Vetores**.

## Dividir o problema

Funções pequenas, cada uma com uma tarefa, deixam o programa mais fácil de
testar e de ler.

```gandr
funcao ePrimo(n: inteiro): logico {
    se n < 2 {
        retorna falso;
    }
    var d = 2;
    enquanto d * d <= n {
        se n % d == 0 {
            retorna falso;
        }
        d += 1;
    }
    retorna verdadeiro;
}

funcao contarPrimos(limite: inteiro): inteiro {
    var quantos = 0;
    para n de 2 ate limite {
        se ePrimo(n) {
            quantos += 1;
        }
    }
    retorna quantos;
}

escreva(contarPrimos(10), contarPrimos(100));
```

```saida
4 25
```

## Documentação com exemplo

Um comentário com `///` antes da função vira a ajuda dela no editor (passe o
mouse sobre o nome). As linhas `=>` de um `@exemplo` viram teste no
`gandr testar`.

```gandr
/// Devolve o maior de dois inteiros.
/// @exemplo
/// escreva(maior(3, 8))
/// => 8
funcao maior(a: inteiro, b: inteiro): inteiro {
    retorna se a > b { a } senao { b };
}

escreva(maior(10, 4));
```

```saida
10
```

## Erros comuns

Chamar com um argumento do tipo errado:

```gandr erro
funcao dobro(n: inteiro): inteiro {
    retorna n * 2;
}

escreva(dobro("cinco"));
```

```erro
erro[E2002]: o parâmetro `n` de `dobro` espera inteiro, mas recebeu texto
 --> programa.gandr:5:15
  |
5 | escreva(dobro("cinco"));
  |               ^^^^^^^ isto é texto
  |
  = sugestão: para converter texto em número use inteiro(valor)
  = saiba mais: gandr explicar E2002

1 erro encontrado; o programa não foi executado.
```

Uma função com tipo de retorno precisa retornar em todos os caminhos:

```gandr erro
funcao classificar(nota: real): texto {
    se nota >= 7 {
        retorna "aprovado";
    } senao se nota >= 5 {
        retorna "final";
    }
}

escreva(classificar(4));
```

```erro
erro[E2017]: a função `classificar` pode terminar sem devolver texto
 --> programa.gandr:7:1
  |
7 | }
  | ^ a função pode chegar aqui sem `retorna`
  |
  = explicação: todo caminho de uma função que devolve valor precisa terminar num `retorna`
  = sugestão: acrescente um `retorna` no fim ou um `senão` que também retorne
  = saiba mais: gandr explicar E2017

1 erro encontrado; o programa não foi executado.
```

Chamar com argumentos a menos:

```gandr erro
funcao area(largura: real, altura: real): real {
    retorna largura * altura;
}

escreva(area(3));
```

```erro
erro[E2006]: `área` precisa de 2 argumentos, mas recebeu 1
 --> programa.gandr:5:9
  |
5 | escreva(área(3));
  |         ^^^^^^^ falta `altura`
  |
  = saiba mais: gandr explicar E2006

1 erro encontrado; o programa não foi executado.
```
