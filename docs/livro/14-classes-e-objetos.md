# Capítulo 14. Classes e objetos

> **Objetivos.** Entender o que são classes e objetos; declarar campos,
> construtores e métodos; criar objetos com `novo`; usar `isto`; escrever
> `paraTexto`; e perceber que variáveis de objetos guardam referências.

## 14.1 Da função à classe

Até aqui, dados e funções viviam separados: um vetor de notas aqui, uma
função `média(notas)` ali. Quando o programa cresce, fica difícil saber que
funções servem para que dados. A **orientação a objetos** junta as duas
coisas: uma **classe** descreve um tipo de coisa, com os dados que ela guarda
(os **campos**, ou atributos) e as operações que ela sabe fazer (os
**métodos**). Cada **objeto** é um exemplar da classe, com os seus próprios
valores.

```gandr
classe Retângulo {
    largura: real;
    altura: real;

    construtor(largura: real, altura: real) {
        isto.largura = largura;
        isto.altura = altura;
    }

    área(): real {
        retorna isto.largura * isto.altura;
    }

    perímetro(): real {
        retorna 2 * (isto.largura + isto.altura);
    }
}

var r = novo Retângulo(3, 4);
var q = novo Retângulo(5, 5);
escreva(r.área(), r.perímetro());
escreva(q.área(), q.largura);
```

```saida
12.0 14.0
25.0 5.0
```

- `classe Retângulo { ... }` declara a classe, sempre no topo do arquivo.
- `largura: real` declara um campo com o seu tipo.
- O `construtor` roda quando o objeto é criado e prepara os campos.
- `isto` é o objeto que está sendo criado ou cujo método foi chamado:
  `isto.largura` é a largura **deste** retângulo.
- `novo Retângulo(3, 4)` cria um objeto e chama o construtor com os
  argumentos.
- `r.área()` chama o método `área` do objeto `r`.

Por costume, nomes de classe começam com maiúscula.

## 14.2 Valores iniciais

Um campo pode ter um valor inicial na declaração; o construtor então só
precisa preencher o resto. Uma classe sem construtor recebe um construtor
vazio:

```gandr
classe Contador {
    valor: inteiro = 0;

    incrementar() {
        isto.valor += 1;
    }

    zerar() {
        isto.valor = 0;
    }
}

var c = novo Contador();
c.incrementar();
c.incrementar();
escreva(c.valor);
c.zerar();
escreva(c.valor);
```

```saida
2
0
```

Um cuidado: na versão atual do Gandr, o valor inicial de um campo ainda não
pode chamar funções declaradas no próprio arquivo (o verificador acusa o nome
como desconhecido). Para um valor calculado por uma função sua, use o
construtor.

## 14.3 Campos que não existem

Em muitas linguagens dinâmicas, `isto.sado = 10` (com o nome errado) cria
um campo novo em silêncio. No Gandr, só existem os campos declarados:

```gandr erro
classe Conta {
    saldo: real = 0;

    depositar(valor: real) {
        isto.sado += valor;
    }
}

var c = novo Conta();
c.depositar(10);
```

```erro
erro[E2009]: `Conta` não tem o campo `sado`
 --> programa.gandr:5:14
  |
5 |         isto.sado += valor;
  |              ^^^^ campo desconhecido
  |
  = sugestão: você quis dizer `saldo`?
  = saiba mais: gandr explicar E2009

1 erro encontrado; o programa não foi executado.
```

## 14.4 `paraTexto`

`escreva(objeto)` mostra a classe e os campos. Um método `paraTexto()` muda o
que aparece:

```gandr
classe Ponto {
    x: real;
    y: real;

    construtor(x: real, y: real) {
        isto.x = x;
        isto.y = y;
    }

    distânciaAté(outro: Ponto): real {
        var dx = isto.x - outro.x;
        var dy = isto.y - outro.y;
        retorna raiz(dx * dx + dy * dy);
    }

    paraTexto(): texto {
        retorna "(${isto.x}, ${isto.y})";
    }
}

var a = novo Ponto(0, 0);
var b = novo Ponto(3, 4);
escreva(a, b);
escreva("distância:", a.distânciaAté(b));
escreva("de " + texto(a) + " até " + texto(b));
```

```saida
(0.0, 0.0) (3.0, 4.0)
distância: 5.0
de (0.0, 0.0) até (3.0, 4.0)
```

Repare que `distânciaAté` recebe outro `Ponto`: objetos podem ser
parâmetros, campos e valores de retorno como qualquer outro valor.

## 14.5 Objetos são referências

Como os vetores, objetos não são copiados na atribuição nem na passagem para
funções. Duas variáveis podem apontar para o mesmo objeto:

```gandr
classe Caixa {
    conteúdo: texto = "vazia";
}

var a = novo Caixa();
var b = a;
b.conteúdo = "livros";
escreva(a.conteúdo);
var c = novo Caixa();
escreva(a == b, a == c);
memória();
```

```saida
livros
verdadeiro falso
Pilha
  programa principal
    (sem variáveis)
Globais
  a = → #1
  b = → #1
  c = → #2
Montão
  #1 Caixa {conteúdo: "livros"}
  #2 Caixa {conteúdo: "vazia"}
```

`a == b` é verdadeiro porque as duas variáveis apontam para o mesmo objeto;
`a == c` é falso mesmo com conteúdos que poderiam ser iguais, porque são
objetos diferentes. O capítulo 17 mostra como definir uma igualdade "por
valor" com `operador ==`.

## 14.6 Objetos dentro de objetos

Um campo pode guardar outros objetos, inclusive um vetor deles. Assim se
modelam coisas compostas de partes:

```gandr
classe Item {
    nome: texto;
    preço: real;
    quantidade: inteiro;

    construtor(nome: texto, preço: real, quantidade: inteiro) {
        isto.nome = nome;
        isto.preço = preço;
        isto.quantidade = quantidade;
    }

    subtotal(): real {
        retorna isto.preço * isto.quantidade;
    }
}

classe Carrinho {
    itens: Item[] = [];

    adicionar(item: Item) {
        isto.itens.adicionar(item);
    }

    total(): real {
        var soma = 0.0;
        para cada item em isto.itens {
            soma += item.subtotal();
        }
        retorna soma;
    }
}

var carrinho = novo Carrinho();
carrinho.adicionar(novo Item("caderno", 12.5, 3));
carrinho.adicionar(novo Item("caneta", 2.0, 10));
para cada item em carrinho.itens {
    escreva("{:<8} {:>3} x {:>6.2} = {:>7.2}".formatar(item.nome, item.quantidade, item.preço, item.subtotal()));
}
escreva("Total: R$ ${carrinho.total():.2}");
```

```saida
caderno    3 x  12,50 =   37,50
caneta    10 x   2,00 =   20,00
Total: R$ 57,50
```

## 14.7 Membros estáticos

Um membro **estático** pertence à classe, não a cada objeto. É usado com o
nome da classe:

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

## Exercícios resolvidos

**R14.1** Uma classe `Termômetro` guarda leituras e informa a mínima, a
máxima e a média.

```gandr
classe Termômetro {
    leituras: real[] = [];

    registrar(t: real) {
        isto.leituras.adicionar(t);
    }

    mínima(): real {
        retorna isto.leituras.mínimo();
    }

    máxima(): real {
        retorna isto.leituras.máximo();
    }

    média(): real {
        retorna isto.leituras.média();
    }
}

var t = novo Termômetro();
para cada x em [22.5, 25.0, 19.0, 27.5] {
    t.registrar(x);
}
escreva(t.mínima(), t.máxima(), t.média());
```

```saida
19.0 27.5 23.5
```

**R14.2** Uma classe `Fração` com soma e simplificação.

```gandr
classe Fração {
    num: inteiro;
    den: inteiro;

    construtor(num: inteiro, den: inteiro) {
        var a, b = absoluto(num), absoluto(den);
        enquanto b != 0 {
            a, b = b, a % b;
        }
        isto.num = num / a;
        isto.den = den / a;
    }

    somar(outra: Fração): Fração {
        retorna novo Fração(isto.num * outra.den + outra.num * isto.den, isto.den * outra.den);
    }

    paraTexto(): texto {
        retorna "${isto.num}/${isto.den}";
    }
}

var meio = novo Fração(1, 2);
var terço = novo Fração(1, 3);
escreva(meio.somar(terço), novo Fração(6, 8));
```

```saida
5/6 3/4
```

## Exercícios propostos

1. Crie a classe `Círculo` com raio, área e perímetro.
2. Crie a classe `Lâmpada` com os métodos `ligar`, `desligar` e `estáLigada`.
3. Crie a classe `Livro` (título, autor, ano) e uma classe `Estante` com um
   vetor de livros e um método que lista os livros de um autor.
4. Crie a classe `Data` (dia, mês, ano) com um método que diz se o ano é
   bissexto e um `paraTexto` no formato `dd/mm/aaaa`.
5. Acrescente à `Fração` os métodos `multiplicar` e `éMenorQue`.

Exercícios com correção automática: `exercicios/poo/14_classes`.

## Resumo

- Uma classe declara campos (com tipo) e métodos; `novo Classe(args)` cria um
  objeto e chama o construtor.
- `isto` é o objeto atual; só existem os campos declarados.
- `paraTexto()` define como o objeto aparece em `escreva` e `texto(...)`.
- Variáveis de objetos guardam referências; `==` compara identidade, a menos
  que a classe defina `operador ==`.
- `estático` marca membros da classe, não dos objetos.
