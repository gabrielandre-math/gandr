---
titulo: Interfaces
parte: Orientação a objetos
resumo: Contratos de métodos que classes sem parentesco podem cumprir, métodos padrão e as interfaces prontas Comparável e Iterável.
livro: 18-interfaces
---

Uma interface é um contrato: uma lista de métodos que a classe promete ter.
Classes sem nenhum parentesco podem cumprir a mesma interface, e uma classe
pode cumprir várias.

```gandr diagrama=classes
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

classe Rótulo implementa Desenhável {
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
var tela: Desenhável[] = [q, novo Rótulo("olá")];
para cada d em tela {
    escreva(d.desenhar());
}
```

```saida
quadrado de lado 3.0
"olá"
```

## Programando para a interface

Uma função que recebe a interface funciona com qualquer classe que a cumpra,
inclusive as que ainda nem foram escritas.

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

função avisarPrazo(n: Notificador, aluno: texto) {
    escreva(n.enviar(aluno, "o prazo do trabalho termina hoje"));
}

avisarPrazo(novo PorEmail(), "Ana");
avisarPrazo(novo PorSMS(), "Bruno");
```

```saida
e-mail para Ana: o prazo do trabalho termina hoje
SMS para Bruno: o prazo do...
```

## Métodos padrão

Um método com corpo dentro da interface vem pronto para quem a implementa.
A classe só escreve o que falta.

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

## Interfaces prontas

`Comparável<T>` pede um método `comparar` que devolve negativo, zero ou
positivo. Com ele, `<`, `>`, `ordenado` e `máximo` passam a funcionar.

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

`Iterável<T>` faz o objeto funcionar num `para cada`:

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

## Interface ou classe abstrata

| | Interface | Classe abstrata |
|---|---|---|
| Campos | não tem | tem |
| Quantas uma classe usa | várias | uma só |
| Relação | "sabe fazer" | "é um" |

## Erros comuns

Prometer a interface e esquecer um método:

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
