# Capítulo 18. Interfaces

> **Objetivos.** Declarar contratos com `interface`; implementar várias
> interfaces numa classe; usar métodos padrão; programar para a interface em
> vez da implementação; e conhecer as interfaces da biblioteca, como
> `Comparável` e `Iterável`.

## 18.1 Contratos

Uma **interface** lista métodos que uma classe promete ter, sem dizer como.
Ela responde à pergunta "o que este objeto sabe fazer?", enquanto a herança
responde "o que este objeto é?". Uma classe herda de uma única mãe, mas pode
**implementar** quantas interfaces quiser.

```gandr
interface Desenhável {
    desenhar(): texto;
}

interface Redimensionável {
    redimensionar(fator: real);
}

classe Quadrado implementa Desenhável, Redimensionável {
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

classe Texto implementa Desenhável {
    conteúdo: texto;

    construtor(conteúdo: texto) {
        isto.conteúdo = conteúdo;
    }

    desenhar(): texto {
        retorna "\"" + isto.conteúdo + "\"";
    }
}

var q = novo Quadrado(2);
q.redimensionar(1.5);
var tela: Desenhável[] = [q, novo Texto("olá")];
para cada d em tela {
    escreva(d.desenhar());
}
```

```saida
quadrado de lado 3.0
"olá"
```

`Quadrado` e `Texto` não têm nada em comum na herança, mas os dois são
`Desenhável`, e o vetor `tela` aceita os dois.

Se a classe esquecer um método prometido, o Gandr acusa antes de rodar:

```gandr erro
interface Desenhável {
    desenhar(): texto;
}

classe Círculo implementa Desenhável {
    raio: real = 1;
}

escreva(novo Círculo().raio);
```

```erro
erro[E2033]: a classe `Círculo` não implementa: `desenhar` (de Desenhável)
 --> programa.gandr:5:8
  |
5 | classe Círculo implementa Desenhável {
  |        ^^^^^^^ métodos sem implementação
  |
  = explicação: uma classe concreta precisa implementar os métodos abstratos herdados e os das interfaces
  = sugestão: implemente os métodos, ou declare `classe abstrata Círculo`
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

    saudação(): texto {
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

escreva(novo Cliente("Dona Maria").saudação());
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

função avisarAtraso(n: Notificador, aluno: texto) {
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

**`Comparável<T>`**: com o método `comparar(outro)`, que devolve um número
negativo, zero ou positivo, os objetos passam a funcionar com `ordenado`,
`máximo`, `mínimo` e os operadores `<`, `>`:

```gandr
classe Versão implementa Comparável<Versão> {
    maior: inteiro;
    menor: inteiro;

    construtor(maior: inteiro, menor: inteiro) {
        isto.maior = maior;
        isto.menor = menor;
    }

    comparar(outra: Versão): inteiro {
        se isto.maior != outra.maior {
            retorna isto.maior - outra.maior;
        }
        retorna isto.menor - outra.menor;
    }

    paraTexto(): texto {
        retorna "${isto.maior}.${isto.menor}";
    }
}

var versões = [novo Versão(1, 10), novo Versão(1, 2), novo Versão(0, 9)];
escreva(ordenado(versões));
escreva(máximo(versões), novo Versão(1, 2) < novo Versão(1, 10));
```

```saida
[0.9, 1.2, 1.10]
1.10 verdadeiro
```

Repare que `1.10` ficou depois de `1.2`: comparando como números, e não como
textos, a ordem é a certa.

**`Iterável<T>`**: com o método `iterador()`, que devolve um objeto com
`temPróximo()` e `próximo()`, os objetos da classe funcionam no `para cada`:

```gandr
classe ContagemRegressiva implementa Iterador<inteiro> {
    atual: inteiro;

    construtor(início: inteiro) {
        isto.atual = início;
    }

    temPróximo(): lógico {
        retorna isto.atual > 0;
    }

    próximo(): inteiro {
        isto.atual -= 1;
        retorna isto.atual + 1;
    }
}

classe Foguete implementa Iterável<inteiro> {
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
`Iterável<T>`:

```gandr
função contagemRegressiva(início: inteiro): Iterável<inteiro> {
    var atual = início;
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
`iterador()` do gerador dá `temPróximo()` e `próximo()`:

```gandr
função naturais(): Iterável<inteiro> {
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
escreva(it.próximo(), it.próximo(), it.temPróximo());
```

```saida
5050
1 2 verdadeiro
```

Dentro de um gerador, `retorna;` encerra os itens (sem valor), e um erro no
meio sai no `para cada` que pediu o item. Um método também pode produzir: o
capítulo 26 percorre uma árvore assim, sem montar um vetor no meio do
caminho. Pedir `próximo()` depois do último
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

**R18.1** Uma interface `Tributável` para itens que pagam imposto, usada por
classes sem relação entre si.

```gandr
interface Tributável {
    valorDoImposto(): real;
}

classe Imóvel implementa Tributável {
    valorVenal: real;

    construtor(v: real) {
        isto.valorVenal = v;
    }

    valorDoImposto(): real {
        retorna isto.valorVenal * 0.01;
    }
}

classe Salário implementa Tributável {
    bruto: real;

    construtor(b: real) {
        isto.bruto = b;
    }

    valorDoImposto(): real {
        retorna se isto.bruto > 5000 { (isto.bruto - 5000) * 0.275 } senão { 0.0 };
    }
}

var itens: Tributável[] = [novo Imóvel(300000), novo Salário(8000), novo Salário(3000)];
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
2. Faça `Aluno` implementar `Comparável<Aluno>` pela média, e mostre o
   melhor aluno com `máximo`.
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
- `Comparável<T>` liga a classe a `ordenado`, `máximo` e aos operadores;
  `Iterável<T>` e `Iterador<T>` ligam ao `para cada`.
