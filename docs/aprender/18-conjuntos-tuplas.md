---
titulo: Conjuntos e tuplas
parte: Coleções
resumo: Conjuntos sem repetição com união e interseção, tuplas de tamanho fixo, desestruturação e escolha com padrões.
livro: 10-dicionarios-conjuntos-e-tuplas
---

## Conjuntos

Um conjunto guarda valores sem repetição e responde rápido se um valor está
nele. As operações da matemática estão prontas.

```gandr
var c = conjunto([3, 1, 3, 2, 1]);
escreva(c, tamanho(c), c.contém(2));

var a = conjunto([1, 2, 3]);
var b = conjunto([2, 3, 4]);
escreva(a.união(b), a.interseção(b), a.diferença(b));
```

```saida
#{3, 1, 2} 3 verdadeiro
#{1, 2, 3, 4} #{2, 3} #{1}
```

Para tirar as repetições de um vetor, passe por um conjunto:

```gandr
var visitas = ["Ana", "Bia", "Ana", "Caio", "Bia"];
escreva(tamanho(conjunto(visitas)), "pessoas diferentes");
```

```saida
3 pessoas diferentes
```

## Tuplas

Uma tupla agrupa um número fixo de valores, que podem ter tipos diferentes.
Os elementos são lidos por posição com ponto (`t.0`, `t.1`) ou pelos nomes
ordinais (`t.primeiro`, `t.segundo`).

```gandr
var aluno = ("Ana", 19, 8.5);
escreva(aluno, aluno.0, aluno.segundo);
```

```saida
("Ana", 19, 8.5) Ana 19
```

## Desestruturação

`var (a, b, c) = tupla` cria várias variáveis de uma vez. É o jeito natural de
uma função devolver mais de um valor.

```gandr
função divisão(a: inteiro, b: inteiro): (inteiro, inteiro) {
    retorna (a / b, a % b);
}

var (q, r) = divisão(17, 5);
escreva("17 = 5 *", q, "+", r);

var (nome, idade, nota) = ("Bia", 22, 9.0);
escreva(nome, "tem", idade, "anos e nota", nota);
```

```saida
17 = 5 * 3 + 2
Bia tem 22 anos e nota 9.0
```

## `escolha` com padrões

O `escolha` também compara com padrões: tuplas, vetores, intervalos e
guardas com `se`. Os nomes dentro do padrão recebem os valores que casaram.

```gandr
função descrever(ponto: (inteiro, inteiro)): texto {
    escolha ponto {
        caso (0, 0): retorna "origem";
        caso (0, y): retorna "no eixo y, altura " + texto(y);
        caso (x, 0): retorna "no eixo x, em " + texto(x);
        padrão: retorna "fora dos eixos";
    }
}

função resumir(v: inteiro[]): texto {
    escolha v {
        caso []: retorna "vazio";
        caso [x]: retorna "só o " + texto(x);
        caso [primeiro, ...resto]: retorna "começa com " + texto(primeiro) + " e tem mais " + texto(tamanho(resto));
    }
}

escreva(descrever((0, 0)), "|", descrever((0, 5)), "|", descrever((3, 4)));
escreva(resumir([]), "|", resumir([7]), "|", resumir([1, 2, 3]));
```

```saida
origem | no eixo y, altura 5 | fora dos eixos
vazio | só o 7 | começa com 1 e tem mais 2
```

## Qual coleção usar

| Preciso de | Use |
|---|---|
| uma sequência em ordem, acessada por posição | vetor |
| achar um valor pela chave | dicionário |
| saber se algo já apareceu, sem repetir | conjunto |
| poucos valores de tipos diferentes juntos | tupla |

## Erros comuns

Uma tupla tem tamanho fixo. Pedir uma posição que ela não tem é recusado
antes de rodar:

```gandr erro
var p = (3, 4);
escreva(p.2);
```

```erro
erro[E2012]: a tupla tem 2 elementos; a posição 2 não existe
 --> programa.gandr:2:9
  |
2 | escreva(p.2);
  |         ^^^ posição inexistente
  |
  = nota: as posições começam em 0
  = saiba mais: gandr explicar E2012

1 erro encontrado; o programa não foi executado.
```
