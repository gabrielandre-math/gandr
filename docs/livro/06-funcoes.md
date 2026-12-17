# Capítulo 6. Funções

> **Objetivos.** Dividir um programa em funções; declarar parâmetros, tipos e
> valores de retorno; usar valores padrão e argumentos nomeados; entender o
> escopo das variáveis; e usar funções prontas de módulos como `matemática`.

## 6.1 Por que funções

Um programa grande escrito numa sequência só fica difícil de ler, de testar e
de corrigir. Uma **função** dá nome a um pedaço do programa, que pode ser
chamado quantas vezes for preciso. Você já usou várias: `escreva`, `leia`,
`raiz`, `tamanho`. Agora vai escrever as suas.

```gandr
função saudar(nome) {
    escreva("Olá,", nome + "!");
}

saudar("Ana");
saudar("Bruno");
```

```saida
Olá, Ana!
Olá, Bruno!
```

`nome` é um **parâmetro**: uma variável que recebe, a cada chamada, o valor
passado (o **argumento**).

## 6.2 Retorno

Uma função pode calcular um valor e devolvê-lo com `retorna`. Quem chamou usa
o valor como qualquer outro:

```gandr
função área(largura, altura) {
    retorna largura * altura;
}

var a = área(3, 4);
escreva(a, área(2, 5) + área(1, 1));
```

```saida
12 11
```

`retorna` encerra a função na hora. Uma função pode ter vários `retorna`, um
em cada caminho:

```gandr
função sinal(x) {
    se x > 0 {
        retorna "positivo";
    }
    se x < 0 {
        retorna "negativo";
    }
    retorna "zero";
}

escreva(sinal(5), sinal(-2), sinal(0));
```

```saida
positivo negativo zero
```

Funções sem `retorna` (como `saudar`) são chamadas às vezes de
**procedimentos**: fazem alguma coisa, mas não devolvem valor.

## 6.3 Tipos nos parâmetros e no retorno

Em Algoritmos 1 os tipos podem ser omitidos, mas escrevê-los documenta a
função e deixa o Gandr achar erros antes de rodar. O tipo do retorno vem
depois dos parênteses:

```gandr
função média(a: real, b: real): real {
    retorna (a + b) / 2;
}

escreva(média(7, 8.5));
```

```saida
7.75
```

Repare que `7` foi aceito num parâmetro real (o inteiro vira real, como nas
contas). O contrário não acontece:

```gandr erro
função dobro(n: inteiro): inteiro {
    retorna n * 2;
}

escreva(dobro("cinco"));
```

```erro
erro[E2002]: o parâmetro `n` de `dobro` espera inteiro, mas recebeu texto
 --> programa.gandr:5:15
  |
5 | escreva(dobro("cinco"));
  |               ^^^^^^^ isto é texto
  |
  = sugestão: para converter texto em número use inteiro(valor)
  = saiba mais: gandr explicar E2002

1 erro encontrado; o programa não foi executado.
```

Esquecer um `retorna` num dos caminhos também é detectado:

```gandr erro
função classificar(nota: real): texto {
    se nota >= 7 {
        retorna "aprovado";
    } senão se nota >= 5 {
        retorna "final";
    }
}

escreva(classificar(4));
```

```erro
erro[E2017]: a função `classificar` pode terminar sem devolver texto
 --> programa.gandr:7:1
  |
7 | }
  | ^ a função pode chegar aqui sem `retorna`
  |
  = explicação: todo caminho de uma função que devolve valor precisa terminar num `retorna`
  = sugestão: acrescente um `retorna` no fim ou um `senão` que também retorne
  = saiba mais: gandr explicar E2017

1 erro encontrado; o programa não foi executado.
```

A partir de POO (apêndice E), os tipos dos parâmetros passam a ser
obrigatórios.

## 6.4 Valores padrão e argumentos nomeados

Um parâmetro pode ter um valor padrão, usado quando o argumento é omitido.
Na chamada, os argumentos podem ser passados pelo nome, em qualquer ordem:

```gandr
função preçoFinal(preço: real, desconto: real = 0, frete: real = 10): real {
    retorna preço - preço * desconto / 100 + frete;
}

escreva(preçoFinal(100));
escreva(preçoFinal(100, 20));
escreva(preçoFinal(100, frete: 0));
escreva(preçoFinal(frete: 5, preço: 50, desconto: 10));
```

```saida
110.0
90.0
100.0
50.0
```

### Quantos argumentos quiser

O último parâmetro pode começar com `...`: ele recebe num vetor todos os
argumentos que sobram, como o `params` do C# e o `...` do Java. Quando os
valores já estão num vetor, `...` na chamada espalha o vetor nesse
parâmetro:

```gandr
função média(...notas: real[]): real {
    se notas.vazio() {
        retorna 0;
    }
    retorna notas.somar() / notas.tamanho();
}

escreva(média(7, 8.5, 10));
var turma = [6.0, 9.0];
escreva(média(...turma));
escreva(média());
```

```saida
8.5
7.5
0.0
```

A lista espalhada ocupa o parâmetro com `...` inteiro: ela vem por último
entre os argumentos sem nome, depois dos parâmetros comuns, e não pode ter
valores soltos antes dela. Para juntar valores e uma lista, junte antes:
`média(...[5.0].concatenar(turma))`.

## 6.5 Escopo

Uma variável criada dentro de uma função só existe ali dentro, e cada chamada
tem as suas. Parâmetros também são locais. Por isso duas funções podem usar o
mesmo nome sem conflito:

```gandr
função somaAté(n: inteiro): inteiro {
    var total = 0;
    para i de 1 até n {
        total += i;
    }
    retorna total;
}

var total = 1000;
escreva(somaAté(4), total);
```

```saida
10 1000
```

O `total` de fora não mudou: o de dentro da função é outro. Variáveis criadas
fora de qualquer função (as **globais**) podem ser lidas dentro das funções,
mas evite depender delas: uma função que só usa os parâmetros é mais fácil de
entender e de testar.

### Passagem de valores

Números, textos e lógicos são passados por **valor**: a função recebe uma
cópia, e mudar o parâmetro não muda a variável de quem chamou.

```gandr
função zerar(x: inteiro) {
    x = 0;
    escreva("dentro:", x);
}

var n = 5;
zerar(n);
escreva("fora:", n);
```

```saida
dentro: 0
fora: 5
```

Vetores e objetos se comportam de outro jeito, como veremos no capítulo 7.

## 6.6 Funções que chamam funções

Funções pequenas, cada uma com uma tarefa, combinam-se em funções maiores.
Isso é **decomposição**, a técnica mais importante para escrever programas
grandes:

```gandr
função éPrimo(n: inteiro): lógico {
    se n < 2 {
        retorna falso;
    }
    var d = 2;
    enquanto d * d <= n {
        se n % d == 0 {
            retorna falso;
        }
        d += 1;
    }
    retorna verdadeiro;
}

função contarPrimos(limite: inteiro): inteiro {
    var quantos = 0;
    para n de 2 até limite {
        se éPrimo(n) {
            quantos += 1;
        }
    }
    retorna quantos;
}

escreva(contarPrimos(10), contarPrimos(100));
```

```saida
4 25
```

## 6.7 Módulos

Funções prontas que não são de uso geral ficam em **módulos**, que precisam
ser importados. O módulo `matemática` tem constantes e funções de cálculo:

```gandr
importar matemática;

escreva(formatar(matemática.pi, casas: 4));
escreva(matemática.fatorial(5), matemática.mdc(12, 18));
escreva(formatar(matemática.seno(matemática.pi / 2), casas: 1));
```

```saida
3,1416
120 6
1,0
```

Algumas funções de módulo devolvem um **objeto** com tipo próprio, como a
fração de `matemática.fração`, o arquivo de `arquivos.abrir`, a data de
`tempo.dataHora` ou a tabela de `dados.tabela`. O tipo tem nome (`Fração`,
`Arquivo`, `Data`, `Tabela`) e pode ser escrito numa declaração; o verificador
confere os métodos chamados e os argumentos de cada um, e o editor lista os
métodos do objeto depois do ponto.

```gandr
importar matemática;

var metade: Fração = matemática.fração(1, 2);
var terço = matemática.fração(1, 3);
escreva(metade.somar(terço), metade > terço);
```

```saida
5/6 verdadeiro
```

`gandr ajuda matemática` lista tudo o que o módulo tem. O apêndice H mostra
como dividir um programa em vários arquivos (seus próprios módulos) e como
usar pacotes.

## 6.8 Documentando e testando funções

Um comentário com três barras `///` logo antes da função é a documentação
dela: aparece no editor quando o mouse passa sobre o nome e em
`gandr ajuda`. Um bloco `@exemplo` com linhas `=>` vira um teste que o
comando `gandr testar` confere:

```gandr
/// Devolve o maior de dois inteiros.
/// @exemplo
/// escreva(maior(3, 8))
/// => 8
função maior(a: inteiro, b: inteiro): inteiro {
    retorna se a > b { a } senão { b };
}

escreva(maior(10, 4));
```

```saida
10
```

As outras marcas descrevem a função para quem vai usá-la: `@parametro nome
texto` para cada parâmetro, `@retorna`, `@lança TipoDoErro quando`,
`@complexidade`, `@veja outraFunção` e `@obsoleto`. Com elas, o comando

```text
gandr documentar . --saida docs-gandr
```

gera uma página por arquivo, no estilo da documentação do C# e do Java: a
assinatura de cada função, classe, campo e método, o texto do comentário, a
tabela de parâmetros, os exemplos com a saída e links para o que `@veja`
cita. O índice (`docs-gandr/index.html`) tem uma busca por nome. Com
`--formato markdown`, as páginas saem em Markdown; os membros `privado` só
entram com `--privados`.

## Exercícios resolvidos

**R6.1** Escreva a função `fatorial(n)` e mostre os fatoriais de 0 a 5.

```gandr
função fatorial(n: inteiro): inteiro {
    var resultado = 1;
    para i de 2 até n {
        resultado *= i;
    }
    retorna resultado;
}

para n de 0 até 5 {
    escreva(n, "! =", fatorial(n));
}
```

```saida
0 ! = 1
1 ! = 1
2 ! = 2
3 ! = 6
4 ! = 24
5 ! = 120
```

**R6.2** Escreva `mdc(a, b)` pelo algoritmo de Euclides e use-a para
simplificar a fração 84/36.

```gandr
função mdc(a: inteiro, b: inteiro): inteiro {
    enquanto b != 0 {
        a, b = b, a % b;
    }
    retorna a;
}

var numerador, denominador = 84, 36;
var d = mdc(numerador, denominador);
escreva("${numerador}/${denominador} = ${numerador / d}/${denominador / d}");
```

```saida
84/36 = 7/3
```

**R6.3** Escreva uma função que leia um inteiro dentro de um intervalo,
perguntando de novo enquanto o valor estiver fora.

```gandr
função lerEntre(mínimo: inteiro, máximo: inteiro): inteiro {
    var valor = leia.inteiro();
    enquanto valor < mínimo ou valor > máximo {
        escreva("Digite um valor entre", mínimo, "e", máximo);
        valor = leia.inteiro();
    }
    retorna valor;
}

var mês = lerEntre(1, 12);
escreva("Mês escolhido:", mês);
```

```entrada
13
0
4
```

```saida
Digite um valor entre 1 e 12
Digite um valor entre 1 e 12
Mês escolhido: 4
```

## Exercícios propostos

1. Escreva `éPar(n)` que devolve um lógico e use-a para contar os pares de 1
   a 50.
2. Escreva `celsiusParaFahrenheit(c)` e mostre uma tabela de 0 a 100 graus,
   de 10 em 10.
3. Escreva `elevar(base, expoente)` com um laço, sem usar `**`. (O nome
   `potência` já é de uma função da biblioteca: redefini-lo dá o erro E2070.)
4. Escreva `somaDosDivisores(n)` e use-a para achar os números perfeitos até
   1000 (um número é perfeito quando é igual à soma dos seus divisores menores
   que ele).
5. Escreva `desenharLinha(tamanho, símbolo = "-")` e use-a para emoldurar um
   título.

Exercícios com correção automática: `exercicios/algoritmos1/06_funcoes`.

## Resumo

- `função nome(parâmetros) { }` declara uma função; `retorna valor` devolve
  um resultado e encerra a função.
- Tipos nos parâmetros e no retorno (`a: real): real`) documentam e deixam o
  Gandr achar erros antes de rodar.
- Parâmetros podem ter valor padrão, e argumentos podem ser nomeados.
- Variáveis de dentro da função são locais; números e textos são passados por
  valor.
- `importar matemática` dá acesso às funções do módulo.
