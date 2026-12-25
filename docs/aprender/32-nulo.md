---
titulo: Valores opcionais e nulo
parte: Erros
resumo: Tipos que podem não ter valor, como inteiro?, e as formas seguras de usá-los com ??, se var, ?. e !.
livro: 20-excecoes
---

`nulo` quer dizer "não tem valor". No Gandr ele só cabe num tipo **opcional**,
escrito com `?` no fim: `inteiro?`, `texto?`, `Aluno?`. Um `inteiro` comum
nunca é nulo, e o compilador garante isso.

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
escreva(procurar(nomes, "Bia"), procurar(nomes, "Caio"));
```

```saida
1 nulo
```

## `??`: um valor no lugar do nulo

```gandr
var nomes = ["Ana", "Bia"];
var pos = nomes.indice("Caio") ?? -1;
escreva(pos);

var apelido: texto? = nulo;
escreva("Olá,", apelido ?? "visitante");
```

```saida
-1
Olá, visitante
```

## `se var`: usar só quando tem valor

Dentro do bloco, a variável já é do tipo sem `?`.

```gandr
var notas = {"Ana": 8.5, "Bia": 9.0};

funcao notaDe(nome: texto): real? {
    se nome em notas {
        retorna notas[nome];
    }
    retorna nulo;
}

para cada nome em ["Ana", "Caio"] {
    se var n = notaDe(nome) {
        escreva(nome, "tirou", n);
    } senao {
        escreva(nome, "não fez a prova");
    }
}
```

```saida
Ana tirou 8.5
Caio não fez a prova
```

## `?.`: seguir só se não for nulo

`a?.b` dá `nulo` quando `a` é nulo, em vez de parar o programa.

```gandr
classe Endereco {
    cidade: texto;

    construtor(cidade: texto) {
        isto.cidade = cidade;
    }
}

classe Pessoa {
    nome: texto;
    endereco: Endereco? = nulo;

    construtor(nome: texto) {
        isto.nome = nome;
    }
}

var ana = novo Pessoa("Ana");
ana.endereco = novo Endereco("Recife");
var bia = novo Pessoa("Bia");

escreva(ana.endereco?.cidade, bia.endereco?.cidade);
escreva(bia.endereco?.cidade ?? "sem endereço");
```

```saida
Recife nulo
sem endereço
```

## `!`: quando você sabe que tem valor

`x!` usa o valor do opcional. Se for nulo, o programa para com uma mensagem de
erro. Use só quando o nulo seria um erro de lógica.

```gandr erro
var v = [3, 5, 8];
var posicao = v.indice(4);
escreva(posicao! * 10);
```

```erro
erro[E3010]: o valor é nulo
 --> programa.gandr:3:9
  |
3 | escreva(posição! * 10);
  |         ^^^^^^^^ o erro aconteceu aqui
  |
  = explicação: `!` afirma que o valor não é nulo, mas aqui ele era
  = sugestão: confira com `!= nulo` antes, ou use `valor ?? padrão`
  = saiba mais: gandr explicar E3010
```

## Erros comuns

Usar um opcional como se sempre tivesse valor:

```gandr erro
funcao metade(v: inteiro[]): inteiro? {
    se tamanho(v) == 0 {
        retorna nulo;
    }
    retorna v[tamanho(v) / 2];
}

escreva(metade([1, 2, 3]) + 1);
```

```erro
erro[E2001]: o operador `+` não funciona entre inteiro? e inteiro
 --> programa.gandr:8:9
  |
8 | escreva(metade([1, 2, 3]) + 1);
  |         ^^^^^^^^^^^^^^^^^   - isto é inteiro
  |         |
  |         isto é inteiro?
  |
  = saiba mais: gandr explicar E2001

1 erro encontrado; o programa não foi executado.
```

Guardar `nulo` em tipo que não é opcional:

```gandr erro
var idade: inteiro = nulo;
escreva(idade);
```

```erro
erro[E2003]: tipo incompatível na atribuição
 --> programa.gandr:1:22
  |
1 | var idade: inteiro = nulo;
  |            -------   ^^^^ este valor é nulo
  |            |
  |            a variável é inteiro
  |
  = saiba mais: gandr explicar E2003

1 erro encontrado; o programa não foi executado.
```
