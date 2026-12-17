---
titulo: Textos
parte: Primeiros passos
resumo: Índices, tamanho, os métodos mais usados, dividir e juntar, e caracteres.
livro: 09-textos
---

Um `texto` é uma sequência de caracteres. Ele não muda: os métodos devolvem
um texto novo e deixam o original como estava.

```gandr
var palavra = "Gandr";
escreva(palavra[0], palavra[4], tamanho(palavra));
escreva(palavra.maiusculo(), palavra.minusculo(), palavra);
```

```saida
G r 5
GANDR gandr Gandr
```

`tamanho` conta o que uma pessoa contaria: `"ação"` tem 4 caracteres, mesmo
que o til ocupe mais bytes.

## Métodos mais usados

```gandr
var t = "  Programação em Gandr  ".aparar();
escreva("[" + t + "]");
escreva(t.contem("Gandr"), t.comecaCom("Pro"), t.terminaCom("!"));
escreva(t.encontrar("em"), t.encontrar("Java"));
escreva(t.fatiar(0, 11), t.semAcentos());
escreva("banana".contar("a"), "banana".substituir("a", "o"));
escreva("roma".inverter(), "ab".repetir(3), "42".eNumero());
```

```saida
[Programação em Gandr]
verdadeiro verdadeiro falso
12 nulo
Programação Programacao em Gandr
3 bonono
amor ababab verdadeiro
```

`encontrar` devolve a posição, ou `nulo` quando não acha (veja **Valores
ausentes**). `fatiar(inicio, fim)`
inclui o início e para antes do fim.

## Dividir e juntar

`dividir` quebra um texto num vetor, e `juntar` faz o caminho de volta. É o
par usado para ler linhas como `Ana;8.5;7.0`.

```gandr
var partes = "Ana;8.5;7.0;9.5".dividir(";");
escreva(partes);
var soma = 0.0;
para cada nota em partes.fatiar(1, tamanho(partes)) {
    soma += real(nota);
}
escreva(partes[0], "média", formatar(soma / 3, casas: 2));
escreva(["2026", "12", "16"].juntar("-"));
```

```saida
["Ana", "8.5", "7.0", "9.5"]
Ana média 8,33
2026-12-16
```

## Percorrendo letra por letra

`para cada` passa por cada caractere. Um caractere é escrito entre crases.

```gandr
var vogais = 0;
para cada letra em "programação".semAcentos() {
    se letra em "aeiou" {
        vogais += 1;
    }
}
escreva("vogais:", vogais);
```

```saida
vogais: 5
```

`codigo()` dá o número Unicode de um caractere, e `caractere(n)` faz o
contrário. Com isso dá para fazer a cifra de César:

```gandr
funcao cesar(mensagem: texto, k: inteiro): texto {
    var resultado = "";
    para cada c em mensagem {
        se `a` <= c <= `z` {
            var posicao = (c.codigo() - `a`.codigo() + k) % 26;
            resultado += texto(caractere(`a`.codigo() + posicao));
        } senao {
            resultado += texto(c);
        }
    }
    retorna resultado;
}

escreva(cesar("ataque ao amanhecer", 3));
```

```saida
dwdtxh dr dpdqkhfhu
```

## Erros comuns

Texto não muda. Atribuir a uma posição é recusado:

```gandr erro
var nome = "gandr";
nome[0] = `G`;
```

```erro
erro[E2012]: textos não podem ser alterados por posição
 --> programa.gandr:2:1
  |
2 | nome[0] = `G`;
  | ^^^^^^^ texto é imutável
  |
  = sugestão: monte um texto novo, por exemplo com fatiar() e +
  = saiba mais: gandr explicar E2012

1 erro encontrado; o programa não foi executado.
```

O jeito é montar outro texto: `nome = "G" + nome.fatiar(1, tamanho(nome))`.

Aspas simples fazem texto, e não caractere. Para comparar com um
caractere, use crases:

```gandr erro
var c = "gandr"[0];
escreva(c == "g");
```

```erro
erro[E2005]: comparação entre tipos diferentes: caractere e texto
 --> programa.gandr:2:9
  |
2 | escreva(c == "g");
  |         ^    --- isto é texto
  |         |
  |         isto é caractere
  |
  = explicação: o resultado seria sempre o mesmo, o que quase sempre indica um engano
  = sugestão: caracteres usam crase: `a`; textos usam aspas: "a"
  = saiba mais: gandr explicar E2005

1 erro encontrado; o programa não foi executado.
```
