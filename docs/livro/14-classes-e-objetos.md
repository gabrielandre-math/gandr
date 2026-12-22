# Capítulo 14. Classes e objetos

> **Objetivos.** Entender o que são classes e objetos; declarar campos,
> construtores e métodos; criar objetos com `novo`; usar `isto`; escrever
> `paraTexto`; e perceber que variáveis de objetos guardam referências.

## 14.1 Da função à classe

Até aqui, dados e funções viviam separados: um vetor de notas aqui, uma
função `media(notas)` ali. Quando o programa cresce, fica difícil saber que
funções servem para que dados. A **orientação a objetos** junta as duas
coisas: uma **classe** descreve um tipo de coisa, com os dados que ela guarda
(os **campos**, ou atributos) e as operações que ela sabe fazer (os
**métodos**). Cada **objeto** é um exemplar da classe, com os seus próprios
valores.

```gandr
classe Retangulo {
    largura: real;
    altura: real;

    construtor(largura: real, altura: real) {
        isto.largura = largura;
        isto.altura = altura;
    }

    area(): real {
        retorna isto.largura * isto.altura;
    }

    perimetro(): real {
        retorna 2 * (isto.largura + isto.altura);
    }
}

var r = novo Retangulo(3, 4);
var q = novo Retangulo(5, 5);
escreva(r.area(), r.perimetro());
escreva(q.area(), q.largura);
```

```saida
12.0 14.0
25.0 5.0
```

- `classe Retangulo { ... }` declara a classe, sempre no topo do arquivo.
- `largura: real` declara um campo com o seu tipo.
- O `construtor` roda quando o objeto é criado e prepara os campos.
- `isto` é o objeto que está sendo criado ou cujo método foi chamado:
  `isto.largura` é a largura **deste** retângulo. Sem o `isto`,
  `largura = largura` só copia o parâmetro nele mesmo, e o Gandr mostra o
  aviso W0115.
- `novo Retangulo(3, 4)` cria um objeto e chama o construtor com os
  argumentos.
- `r.area()` chama o método `area` do objeto `r`.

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

    distanciaAte(outro: Ponto): real {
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
escreva("distância:", a.distanciaAte(b));
escreva("de " + texto(a) + " até " + texto(b));
```

```saida
(0.0, 0.0) (3.0, 4.0)
distância: 5.0
de (0.0, 0.0) até (3.0, 4.0)
```

Repare que `distanciaAte` recebe outro `Ponto`: objetos podem ser
parâmetros, campos e valores de retorno como qualquer outro valor.

## 14.5 Objetos são referências

Como os vetores, objetos não são copiados na atribuição nem na passagem para
funções. Duas variáveis podem apontar para o mesmo objeto:

```gandr
classe Caixa {
    conteudo: texto = "vazia";
}

var a = novo Caixa();
var b = a;
b.conteudo = "livros";
escreva(a.conteudo);
var c = novo Caixa();
escreva(a == b, a == c);
memoria();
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
  #1 Caixa {conteudo: "livros"}
  #2 Caixa {conteudo: "vazia"}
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
    preco: real;
    quantidade: inteiro;

    construtor(nome: texto, preco: real, quantidade: inteiro) {
        isto.nome = nome;
        isto.preco = preco;
        isto.quantidade = quantidade;
    }

    subtotal(): real {
        retorna isto.preco * isto.quantidade;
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
    escreva("{:<8} {:>3} x {:>6.2} = {:>7.2}".formatar(item.nome, item.quantidade, item.preco, item.subtotal()));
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
    estatico quantidade: inteiro = 0;
    nome: texto;
    matricula: inteiro;

    construtor(nome: texto) {
        Aluno.quantidade += 1;
        isto.nome = nome;
        isto.matricula = 2025000 + Aluno.quantidade;
    }
}

var a = novo Aluno("Ana");
var b = novo Aluno("Bruno");
escreva(a.matricula, b.matricula, Aluno.quantidade);
```

```saida
2025001 2025002 2
```

## 14.8 Classes estáticas

Algumas classes só agrupam funções e contadores: não faz sentido criar um
objeto delas. Marcada com `estatico`, a classe não tem construtor, não
aceita `novo` e só tem membros estáticos, como `static class` do C#:

```gandr
estatico classe Conversor {
    estatico chamadas: inteiro { obter; privado definir; } = 0;

    estatico paraFahrenheit(c: real): real {
        Conversor.chamadas += 1;
        retorna c * 9 / 5 + 32;
    }
}

escreva(Conversor.paraFahrenheit(100.0));
escreva(Conversor.paraFahrenheit(0.0));
escreva(Conversor.chamadas);
```

```saida
212.0
32.0
2
```

`novo Conversor()` dá o erro E2035, e um construtor dentro dela também.
Dentro de uma classe estática todo membro já é estático, com ou sem a
palavra; escrever `estatico` em cada um deixa o código igual ao do C#, que
exige a palavra. Uma classe estática também não herda nem é herdada (E2032).

## 14.9 Classes aninhadas

Uma classe pode ser declarada dentro de outra quando só faz sentido junto
dela. O nó de uma fila é o exemplo clássico: quem usa a fila não precisa
saber que ele existe, então ele fica `privado`:

```gandr
classe Fila {
    privado classe No {
        valor: inteiro;
        proximo: No?;

        construtor(valor: inteiro) {
            isto.valor = valor;
            isto.proximo = nulo;
        }
    }

    privado inicio: No? = nulo;
    privado fim: No? = nulo;
    tamanho: inteiro { obter; privado definir; } = 0;

    entrar(v: inteiro) {
        var n = novo No(v);
        se isto.fim == nulo {
            isto.inicio = n;
        } senao {
            isto.fim!.proximo = n;
        }
        isto.fim = n;
        isto.tamanho += 1;
    }

    sair(): inteiro {
        var n = isto.inicio!;
        isto.inicio = n.proximo;
        se isto.inicio == nulo {
            isto.fim = nulo;
        }
        isto.tamanho -= 1;
        retorna n.valor;
    }
}

var f = novo Fila();
f.entrar(10);
f.entrar(20);
f.entrar(30);
escreva(f.sair(), f.tamanho);
```

```saida
10 2
```

Dentro de `Fila`, o nó se chama só `No`; a classe aninhada vê os membros
privados da de fora e a de fora vê os dela. Fora de `Fila`, `Fila.No` dá o
erro E2031, porque a classe é privada.

Uma classe aninhada `publico` é usada de fora pelo caminho completo. Também
valem enumerações, registros e interfaces aninhados:

```gandr
classe Tabuleiro {
    publico enumeracao Peca { Vazia, X, O }

    publico registro Casa { linha: inteiro, coluna: inteiro }

    privado casas: Peca[] = [];

    construtor() {
        para i de 0 ate 8 {
            isto.casas.adicionar(Peca.Vazia);
        }
    }

    jogar(c: Casa, p: Peca) {
        isto.casas[c.linha * 3 + c.coluna] = p;
    }

    pecaEm(c: Casa): Peca {
        retorna isto.casas[c.linha * 3 + c.coluna];
    }
}

var t = novo Tabuleiro();
var meio = Tabuleiro.Casa(linha: 1, coluna: 1);
t.jogar(meio, Tabuleiro.Peca.X);
escreva(t.pecaEm(meio));
```

```saida
X
```

Um erro também pode ficar dentro da classe que o lança. Ele é capturado pelo
caminho completo:

```gandr
classe Banco {
    publico classe SaldoInsuficiente herda Erro {
        faltam: real;

        construtor(faltam: real) {
            super.construtor("faltam ${faltam:.2}");
            isto.faltam = faltam;
        }
    }

    saldo: real { obter; privado definir; } = 10.0;

    sacar(v: real) {
        se v > isto.saldo {
            falhar novo SaldoInsuficiente(v - isto.saldo);
        }
        isto.saldo -= v;
    }
}

var b = novo Banco();
tente {
    b.sacar(4.0);
    b.sacar(20.0);
} pegue (erro: Banco.SaldoInsuficiente) {
    escreva("recusado:", erro.mensagem, erro.faltam, b.saldo);
}
```

```saida
recusado: faltam 14,00 14.0 6.0
```

Em Java a classe aninhada vira `static class` dentro da de fora, e em C#
uma classe aninhada comum; o caminho `Tabuleiro.Casa` é o mesmo nas três
linguagens.

## Exercícios resolvidos

**R14.1** Uma classe `Termometro` guarda leituras e informa a mínima, a
máxima e a média.

```gandr
classe Termometro {
    leituras: real[] = [];

    registrar(t: real) {
        isto.leituras.adicionar(t);
    }

    minima(): real {
        retorna isto.leituras.minimo();
    }

    maxima(): real {
        retorna isto.leituras.maximo();
    }

    media(): real {
        retorna isto.leituras.media();
    }
}

var t = novo Termometro();
para cada x em [22.5, 25.0, 19.0, 27.5] {
    t.registrar(x);
}
escreva(t.minima(), t.maxima(), t.media());
```

```saida
19.0 27.5 23.5
```

**R14.2** Uma classe `Fracao` com soma e simplificação.

```gandr
classe Fracao {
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

    somar(outra: Fracao): Fracao {
        retorna novo Fracao(isto.num * outra.den + outra.num * isto.den, isto.den * outra.den);
    }

    paraTexto(): texto {
        retorna "${isto.num}/${isto.den}";
    }
}

var meio = novo Fracao(1, 2);
var terco = novo Fracao(1, 3);
escreva(meio.somar(terco), novo Fracao(6, 8));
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
5. Acrescente à `Fracao` os métodos `multiplicar` e `éMenorQue`.

Exercícios com correção automática: `exercicios/poo/14_classes`.

## Resumo

- Uma classe declara campos (com tipo) e métodos; `novo Classe(args)` cria um
  objeto e chama o construtor.
- `isto` é o objeto atual; só existem os campos declarados.
- `paraTexto()` define como o objeto aparece em `escreva` e `texto(...)`.
- Variáveis de objetos guardam referências; `==` compara identidade, a menos
  que a classe defina `operador ==`.
- `estatico` marca membros da classe, não dos objetos; `estatico classe`
  só agrupa membros estáticos e não cria objetos.
- Uma classe declarada dentro de outra (aninhada) pode ser `privado`, só
  para a de fora, ou `publico`, usada como `Fora.Dentro`.
