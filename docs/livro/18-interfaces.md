# Capítulo 18. Interfaces

> **Objetivos.** Declarar contratos com `interface`; implementar várias
> interfaces numa classe; usar métodos padrão; programar para a interface em
> vez da implementação; e conhecer as interfaces da biblioteca, como
> `Comparavel` e `Iteravel`.

## 18.1 Contratos

Uma **interface** lista métodos que uma classe promete ter, sem dizer como.
Ela responde à pergunta "o que este objeto sabe fazer?", enquanto a herança
responde "o que este objeto é?". Uma classe herda de uma única mãe, mas pode
**implementar** quantas interfaces quiser.

```gandr
interface Desenhavel {
    desenhar(): texto;
}

interface Redimensionavel {
    redimensionar(fator: real);
}

classe Quadrado implementa Desenhavel, Redimensionavel {
    lado: real;

    construtor(lado: real) {
        isto.lado = lado;
    }

    desenhar(): texto {
        retorna "quadrado de lado ${isto.lado}";
    }

    redimensionar(fator: real) {
        isto.lado *= fator;
    }
}

classe Texto implementa Desenhavel {
    conteudo: texto;

    construtor(conteudo: texto) {
        isto.conteudo = conteudo;
    }

    desenhar(): texto {
        retorna "\"" + isto.conteudo + "\"";
    }
}

var q = novo Quadrado(2);
q.redimensionar(1.5);
var tela: Desenhavel[] = [q, novo Texto("olá")];
para cada d em tela {
    escreva(d.desenhar());
}
```

```saida
quadrado de lado 3.0
"olá"
```

`Quadrado` e `Texto` não têm nada em comum na herança, mas os dois são
`Desenhavel`, e o vetor `tela` aceita os dois.

Se a classe esquecer um método prometido, o Gandr acusa antes de rodar:

```gandr erro
interface Desenhavel {
    desenhar(): texto;
}

classe Circulo implementa Desenhavel {
    raio: real = 1;
}

escreva(novo Circulo().raio);
```

```erro
erro[E2033]: a classe `Circulo` não implementa: `desenhar` (de Desenhavel)
 --> programa.gandr:5:8
  |
5 | classe Circulo implementa Desenhavel {
  |        ^^^^^^^ métodos sem implementação
  |
  = explicação: uma classe concreta precisa implementar os métodos abstratos herdados e os das interfaces
  = sugestão: implemente os métodos, ou declare `classe abstrata Circulo`
  = saiba mais: gandr explicar E2033

1 erro encontrado; o programa não foi executado.
```

## 18.2 Métodos padrão

Uma interface pode trazer métodos com corpo, os **métodos padrão**, escritos
em função dos outros. Quem implementa a interface ganha esses métodos de
graça e pode sobrescrevê-los:

```gandr
interface Nomeado {
    nome(): texto;

    saudacao(): texto {
        retorna "Olá, " + isto.nome() + "!";
    }
}

classe Cliente implementa Nomeado {
    nomeCompleto: texto;

    construtor(n: texto) {
        isto.nomeCompleto = n;
    }

    nome(): texto {
        retorna isto.nomeCompleto;
    }
}

escreva(novo Cliente("Dona Maria").saudacao());
```

```saida
Olá, Dona Maria!
```

## 18.3 Programar para a interface

Uma função que recebe uma interface funciona com qualquer classe que a
implemente, inclusive classes escritas depois dela. Este é um dos conselhos
mais importantes de projeto: dependa do contrato, não da implementação.

```gandr
interface Notificador {
    enviar(destino: texto, mensagem: texto): texto;
}

classe PorEmail implementa Notificador {
    enviar(destino: texto, mensagem: texto): texto {
        retorna "e-mail para ${destino}: ${mensagem}";
    }
}

classe PorSMS implementa Notificador {
    enviar(destino: texto, mensagem: texto): texto {
        retorna "SMS para ${destino}: ${mensagem.fatiar(0, 10)}...";
    }
}

funcao avisarAtraso(n: Notificador, aluno: texto) {
    escreva(n.enviar(aluno, "o prazo do trabalho termina hoje"));
}

avisarAtraso(novo PorEmail(), "ana@exemplo.br");
avisarAtraso(novo PorSMS(), "(81) 99999-0000");
```

```saida
e-mail para ana@exemplo.br: o prazo do trabalho termina hoje
SMS para (81) 99999-0000: o prazo do...
```

Para testar `avisarAtraso` sem mandar mensagens de verdade, basta escrever
mais uma classe `NotificadorFalso` que só guarda o que receberia. O capítulo
22 chama isso de inversão de dependência.

## 18.4 Interfaces da biblioteca

Algumas interfaces fazem parte da linguagem e ligam as suas classes aos
recursos prontos.

**`Comparavel<T>`**: com o método `comparar(outro)`, que devolve um número
negativo, zero ou positivo, os objetos passam a funcionar com `ordenado`,
`maximo`, `minimo` e os operadores `<`, `>`:

```gandr
classe Versao implementa Comparavel<Versao> {
    maior: inteiro;
    menor: inteiro;

    construtor(maior: inteiro, menor: inteiro) {
        isto.maior = maior;
        isto.menor = menor;
    }

    comparar(outra: Versao): inteiro {
        se isto.maior != outra.maior {
            retorna isto.maior - outra.maior;
        }
        retorna isto.menor - outra.menor;
    }

    paraTexto(): texto {
        retorna "${isto.maior}.${isto.menor}";
    }
}

var versoes = [novo Versao(1, 10), novo Versao(1, 2), novo Versao(0, 9)];
escreva(ordenado(versoes));
escreva(maximo(versoes), novo Versao(1, 2) < novo Versao(1, 10));
```

```saida
[0.9, 1.2, 1.10]
1.10 verdadeiro
```

Repare que `1.10` ficou depois de `1.2`: comparando como números, e não como
textos, a ordem é a certa.

**`Iteravel<T>`**: com o método `iterador()`, que devolve um objeto com
`temProximo()` e `proximo()`, os objetos da classe funcionam no `para cada`:

```gandr
classe ContagemRegressiva implementa Iterador<inteiro> {
    atual: inteiro;

    construtor(inicio: inteiro) {
        isto.atual = inicio;
    }

    temProximo(): logico {
        retorna isto.atual > 0;
    }

    proximo(): inteiro {
        isto.atual -= 1;
        retorna isto.atual + 1;
    }
}

classe Foguete implementa Iteravel<inteiro> {
    iterador(): Iterador<inteiro> {
        retorna novo ContagemRegressiva(5);
    }
}

para cada n em novo Foguete() {
    escreva(n, fim: " ");
}
escreva("decolar!");
```

```saida
5 4 3 2 1 decolar!
```

**Geradores.** Escrever a classe do iterador só para contar de 5 a 1 dá
trabalho. Uma função com `produzir` faz o mesmo: cada `produzir` entrega um
item ao `para cada` e pausa a função ali; o laço pede o próximo e a função
continua de onde parou, com as variáveis como estavam. O tipo de retorno é
`Iteravel<T>`:

```gandr
funcao contagemRegressiva(inicio: inteiro): Iteravel<inteiro> {
    var atual = inicio;
    enquanto atual > 0 {
        produzir atual;
        atual -= 1;
    }
}

para cada n em contagemRegressiva(5) {
    escreva(n, fim: " ");
}
escreva("decolar!");
```

```saida
5 4 3 2 1 decolar!
```

A função só roda quando alguém pede um item, então um gerador pode não ter
fim: o laço que o percorre decide quando parar. Fora do `para cada`, o
`iterador()` do gerador dá `temProximo()` e `proximo()`:

```gandr
funcao naturais(): Iteravel<inteiro> {
    var n = 1;
    enquanto n > 0 {
        produzir n;
        n += 1;
    }
}

var soma = 0;
para cada n em naturais() {
    se n > 100 { sustar; }
    soma += n;
}
escreva(soma);

var it = naturais().iterador();
escreva(it.proximo(), it.proximo(), it.temProximo());
```

```saida
5050
1 2 verdadeiro
```

Dentro de um gerador, `retorna;` encerra os itens (sem valor), e um erro no
meio sai no `para cada` que pediu o item. Um método também pode produzir: o
capítulo 26 percorre uma árvore assim, sem montar um vetor no meio do
caminho. Pedir `proximo()` depois do último
item é o erro `E3091`. Geradores fazem parte do nível POO. Na tradução, eles
viram `yield` no Python, `function*` no JavaScript e um `Gerador<T>` no Java.

## 18.5 Interface ou classe abstrata

| | Interface | Classe abstrata |
|---|---|---|
| quantas uma classe pode ter | várias | uma |
| campos (estado) | não | sim |
| construtor | não | sim |
| métodos com corpo | sim (padrão) | sim |
| relação expressa | "sabe fazer" | "é um" |

Na dúvida, comece com uma interface: ela prende menos.

## Exercícios resolvidos

**R18.1** Uma interface `Tributavel` para itens que pagam imposto, usada por
classes sem relação entre si.

```gandr
interface Tributavel {
    valorDoImposto(): real;
}

classe Imovel implementa Tributavel {
    valorVenal: real;

    construtor(v: real) {
        isto.valorVenal = v;
    }

    valorDoImposto(): real {
        retorna isto.valorVenal * 0.01;
    }
}

classe Salario implementa Tributavel {
    bruto: real;

    construtor(b: real) {
        isto.bruto = b;
    }

    valorDoImposto(): real {
        retorna se isto.bruto > 5000 { (isto.bruto - 5000) * 0.275 } senao { 0.0 };
    }
}

var itens: Tributavel[] = [novo Imovel(300000), novo Salario(8000), novo Salario(3000)];
var total = 0.0;
para cada i em itens {
    total += i.valorDoImposto();
}
escreva("imposto total: R$ ${total:.2}");
```

```saida
imposto total: R$ 3825,00
```

## Exercícios propostos

1. Crie a interface `Forma` com `área()` e `perímetro()` e três classes que
   a implementam.
2. Faça `Aluno` implementar `Comparavel<Aluno>` pela média, e mostre o
   melhor aluno com `maximo`.
3. Crie uma classe `Intervalo` iterável que percorre os números de `a` até
   `b` de `passo` em `passo`.
4. Crie a interface `Pagamento` com `pagar(valor)` e as classes `Pix`,
   `Cartão` e `Boleto`, cada uma com uma taxa diferente.
5. Escreva uma interface com um método padrão que use dois métodos
   abstratos.

Exercícios com correção automática: `exercicios/poo/18_interfaces`.

## Resumo

- `interface` declara métodos que a classe promete; `implementa A, B` aceita
  várias.
- Métodos com corpo numa interface são padrão e podem ser sobrescritos.
- Funções que recebem interfaces funcionam com qualquer implementação.
- `Comparavel<T>` liga a classe a `ordenado`, `maximo` e aos operadores;
  `Iteravel<T>` e `Iterador<T>` ligam ao `para cada`.
