---
titulo: Funções anônimas
parte: Funções
resumo: Funções como valores, a forma curta com =>, mapear, filtrar, reduzir, ordenar por chave e fechamentos.
livro: 06-funcoes
---

Uma função também é um valor: pode ir para uma variável, ser passada para
outra função ou ser devolvida. A forma curta usa `=>`.

```gandr
var dobro = (x: inteiro) => x * 2;
var éPar = (x: inteiro) => x % 2 == 0;
escreva(dobro(21), éPar(7));
```

```saida
42 falso
```

Quando o corpo tem várias linhas, use `função` sem nome:

```gandr
var classificar = função(nota: real): texto {
    se nota >= 7 {
        retorna "aprovado";
    }
    retorna "reprovado";
};
escreva(classificar(8.5), classificar(3));
```

```saida
aprovado reprovado
```

## mapear, filtrar e reduzir

Os três métodos mais usados com funções anônimas:

- `mapear(f)` aplica `f` a cada item e devolve um vetor novo;
- `filtrar(f)` fica só com os itens em que `f` devolve verdadeiro;
- `reduzir(v, f, inicial)` junta todos os itens num valor só.

```gandr
var números = [3, 8, 5, 12, 7];
escreva(números.mapear((x) => x * x));
escreva(números.filtrar((x) => x > 5));
escreva(reduzir(números, (soma: inteiro, x: inteiro) => soma + x, 0));
```

```saida
[9, 64, 25, 144, 49]
[8, 12, 7]
35
```

## Ordenar por um critério

`ordenado(v, chave: f)` ordena pelo valor que `f` calcula para cada item. O
vetor original não muda.

```gandr
var nomes = ["bia", "Ana", "caio", "Bruno"];
escreva(ordenado(nomes));
escreva(ordenado(nomes, chave: (n: texto) => n.minúsculo()));
escreva(ordenado(nomes, chave: (n: texto) => tamanho(n)));
```

```saida
["Ana", "Bruno", "bia", "caio"]
["Ana", "bia", "Bruno", "caio"]
["bia", "Ana", "caio", "Bruno"]
```

## Funções que recebem funções

```gandr
função aplicarDuasVezes(f: (inteiro) => inteiro, x: inteiro): inteiro {
    retorna f(f(x));
}

escreva(aplicarDuasVezes((n) => n + 3, 10));
escreva(aplicarDuasVezes((n) => n * n, 3));
```

```saida
16
81
```

## Fechamentos

Uma função criada dentro de outra lembra as variáveis de onde nasceu, mesmo
depois que a de fora terminou. Isso se chama fechamento.

```gandr
função criarContador(): () => inteiro {
    var total = 0;
    retorna função(): inteiro {
        total += 1;
        retorna total;
    };
}

var próximo = criarContador();
próximo();
próximo();
escreva(próximo());

var outro = criarContador();
escreva(outro());
```

```saida
3
1
```

Cada chamada de `criarContador` cria um `total` novo, por isso os dois
contadores não se misturam.

## Erros comuns

O tipo dos parâmetros vem do uso quando dá para deduzir, como em
`números.mapear((x) => x * 2)`. Numa variável solta, escreva o tipo: com ele,
uma chamada com o tipo errado é recusada antes de rodar.

```gandr erro
var dobro = (x: inteiro) => x * 2;
escreva(dobro("dez"));
```

```erro
erro[E2002]: o argumento de `dobro` espera inteiro, mas recebeu texto
 --> programa.gandr:2:15
  |
2 | escreva(dobro("dez"));
  |               ^^^^^ isto é texto
  |
  = sugestão: para converter texto em número use inteiro(valor)
  = saiba mais: gandr explicar E2002

1 erro encontrado; o programa não foi executado.
```
