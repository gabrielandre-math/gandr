---
titulo: Registros e enumerações
parte: Orientação a objetos
resumo: Registros como valores imutáveis com igualdade pelos campos, enumerações com variantes e escolha que confere todos os casos.
livro: 15-encapsulamento
---

## Registros

Um registro é um valor com campos nomeados. Diferente de um objeto de
classe, ele não muda depois de criado, e dois registros com os mesmos campos
são iguais.

```gandr
registro Ponto {
    x: real;
    y: real;
}

var p = Ponto(x: 1, y: 2);
var q = Ponto(x: 1, y: 2);
escreva(p, p.x);
escreva(p == q);

var r = p.com(y: 5);
escreva(r, p);
```

```saida
Ponto(x: 1.0, y: 2.0) 1.0
verdadeiro
Ponto(x: 1.0, y: 5.0) Ponto(x: 1.0, y: 2.0)
```

`p.com(y: 5)` cria uma cópia com o campo trocado; o original fica igual.
Registros servem bem para dados que só são carregados de um lado para o
outro: uma coordenada, uma data, uma linha de tabela.

## Enumerações

Uma enumeração lista os valores possíveis de um tipo. Nada fora da lista é
aceito.

```gandr
enumeracao Naipe { Copas, Espadas, Ouros, Paus }

funcao cor(n: Naipe): texto {
    escolha n {
        caso Naipe.Copas, Naipe.Ouros: retorna "vermelho";
        caso Naipe.Espadas, Naipe.Paus: retorna "preto";
    }
}

escreva(Naipe.Ouros, cor(Naipe.Ouros), cor(Naipe.Paus));
```

```saida
Ouros vermelho preto
```

## Variantes com dados

Cada variante pode carregar os seus próprios campos. O `escolha` separa as
variantes e já dá nome aos campos.

```gandr
enumeracao Forma {
    Circulo(raio: real),
    Retangulo(largura: real, altura: real),
    Ponto
}

funcao area(f: Forma): real {
    escolha f {
        caso Circulo(r): retorna 3.14159 * r * r;
        caso Retangulo(l, a): retorna l * a;
        caso Ponto: retorna 0;
    }
}

var formas = [Forma.Circulo(raio: 1), Forma.Retangulo(largura: 2, altura: 3), Forma.Ponto];
para cada f em formas {
    escreva(f, "->", area(f));
}
```

```saida
Círculo(raio: 1.0) -> 3.14159
Retângulo(largura: 2.0, altura: 3.0) -> 6.0
Ponto -> 0.0
```

Se um caso ficar de fora do `escolha`, o compilador avisa qual variante não
foi tratada.

## Erros comuns

Mudar um campo de registro:

```gandr erro
registro Ponto {
    x: real;
    y: real;
}

var p = Ponto(x: 1, y: 2);
p.x = 10;
```

```erro
erro[E2008]: os campos de um registro não mudam (`x`)
 --> programa.gandr:7:3
  |
7 | p.x = 10;
  |   ^ registro é imutável
  |
  = sugestão: crie uma cópia alterada: `p.com(x: novoValor)`
  = saiba mais: gandr explicar E2008

1 erro encontrado; o programa não foi executado.
```

Esquecer uma variante no `escolha`:

```gandr erro
enumeracao Sinal { Verde, Amarelo, Vermelho }

funcao acao(s: Sinal): texto {
    escolha s {
        caso Sinal.Verde: retorna "siga";
        caso Sinal.Vermelho: retorna "pare";
    }
}

escreva(acao(Sinal.Verde));
```

```erro
aviso[W0105]: o `escolha` não cobre: Amarelo
 --> programa.gandr:4:5
  |
4 |     escolha s {
  |     ^^^^^^^^^^^ variantes sem caso
  |
  = sugestão: acrescente os casos que faltam ou um `padrão { }`
  = saiba mais: gandr explicar W0105

erro[E2017]: a função `ação` pode terminar sem devolver texto
 --> programa.gandr:8:1
  |
8 | }
  | ^ a função pode chegar aqui sem `retorna`
  |
  = explicação: todo caminho de uma função que devolve valor precisa terminar num `retorna`
  = sugestão: acrescente um `retorna` no fim ou um `senão` que também retorne
  = saiba mais: gandr explicar E2017

1 erro encontrado; o programa não foi executado.
```
