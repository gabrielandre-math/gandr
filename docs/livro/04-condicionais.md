# Capítulo 4. Condicionais

> **Objetivos.** Fazer o programa tomar decisões com `se`, `senao se` e
> `senao`, escolher entre muitos casos com `escolha`, usar o `se` como
> expressão e reconhecer os erros mais comuns em condições.

## 4.1 O `se`

Até agora todo programa executava todas as linhas, sempre. Com `se`, um
bloco só roda quando a condição é verdadeira:

```gandr
var temperatura = leia.real();
se temperatura > 37.5 {
    escreva("Febre");
}
escreva("Fim da consulta");
```

```entrada
38,2
```

```saida
Febre
Fim da consulta
```

A condição é qualquer expressão lógica, e o bloco fica entre chaves `{ }`.
As chaves são obrigatórias, mesmo para uma linha só: assim não existe a
dúvida de onde o bloco termina.

## 4.2 `senao` e `senao se`

`senao` dá o caminho para quando a condição é falsa, e `senao se` encadeia
novas condições. Só o primeiro bloco cuja condição é verdadeira roda:

```gandr
var nota = leia.real();
se nota >= 7 {
    escreva("Aprovado");
} senao se nota >= 5 {
    escreva("Prova final");
} senao {
    escreva("Reprovado");
}
```

```entrada
5,5
```

```saida
Prova final
```

Repare que o segundo teste não precisa dizer `nota < 7`: se chegou ali, é
porque o primeiro falhou. Ordenar os testes do mais restrito ao menos
restrito deixa as condições curtas.

### Condições compostas

```gandr
var idade = 70;
var estudante = falso;
se idade < 12 ou idade >= 65 ou estudante {
    escreva("Meia entrada");
} senao {
    escreva("Inteira");
}
```

```saida
Meia entrada
```

### `se` dentro de `se`

Blocos podem conter outros blocos. Use com moderação: muitos níveis deixam o
código difícil de ler, e quase sempre dá para reescrever com `e` ou com
`senao se`.

```gandr
var a, b, c = 3, 9, 5;
se a >= b {
    se a >= c {
        escreva("maior:", a);
    } senao {
        escreva("maior:", c);
    }
} senao {
    se b >= c {
        escreva("maior:", b);
    } senao {
        escreva("maior:", c);
    }
}
```

```saida
maior: 9
```

### O estilo `se ... entao ... fimse`

O mesmo `se` pode ser escrito com palavras, como no VisuAlg e no Portugol:
`entao` abre o bloco, `senao` troca de caminho e `fimse` fecha. As formas sem
acento (`entao`, `senao`) também valem, e os dois estilos convivem no mesmo
arquivo.

```gandr
var idade = 17;
se idade >= 18 entao
    escreva("pode votar e dirigir");
senao
    escreva("faltam", 18 - idade, "ano(s)");
fimse
```

```saida
faltam 1 ano(s)
```

Nesse estilo o `senao` não encadeia: um `se` dentro do `senao` tem o próprio
`fimse`. Para muitos caminhos, as chaves com `senao se` ficam mais curtas.

## 4.3 O `se` como expressão

Quando o objetivo é só escolher um valor, o `se` pode ser usado como
expressão: o valor é a última expressão do bloco escolhido.

```gandr
var x = -4;
var valorAbsoluto = se x >= 0 { x } senao { -x };
var paridade = se x % 2 == 0 { "par" } senao { "ímpar" };
escreva(valorAbsoluto, paridade);
```

```saida
4 par
```

## 4.4 `escolha`

Quando uma mesma variável é comparada com vários valores fixos, `escolha` é
mais claro do que uma fila de `senao se`. Cada `caso` pode ter vários valores
separados por vírgula, e `padrao` pega todo o resto. Só um caso roda; não
existe a "queda" para o caso seguinte que pega tanta gente em C e Java.

```gandr
var dia = leia.inteiro();
escolha dia {
    caso 1, 7: escreva("Fim de semana");
    caso 2, 3, 4, 5, 6: escreva("Dia útil");
    padrao: escreva("Dia inválido");
}
```

```entrada
7
```

```saida
Fim de semana
```

Funciona também com textos:

```gandr
var comando = "sair";
escolha comando {
    caso "ajuda": escreva("Comandos: ajuda, sair");
    caso "sair", "fim": escreva("Até logo");
    padrao: escreva("Comando desconhecido");
}
```

```saida
Até logo
```

Um caso com mais de uma linha usa chaves:

```gandr
var opcao = 2;
escolha opcao {
    caso 1: {
        escreva("Cadastrar");
        escreva("Digite os dados");
    }
    caso 2: {
        escreva("Listar");
        escreva("Nenhum registro");
    }
    padrao: escreva("Opção inválida");
}
```

```saida
Listar
Nenhum registro
```

A partir de Algoritmos 2, o `escolha` aceita intervalos (`caso 4..=9:`),
condições extras (`caso n se n < 0:`) e padrões mais ricos, vistos no
capítulo 10.

## 4.5 Erros comuns

**Usar `=` no lugar de `==`.** Em muitas linguagens isso compila e dá um erro
difícil de achar. No Gandr, atribuição não é expressão, e a mensagem explica:

```gandr erro
var x = 3;
se x = 3 {
    escreva("três");
}
```

```erro
erro[E1005]: atribuição dentro de condição
 --> programa.gandr:2:6
  |
2 | se x = 3 {
  |      ^ isto atribui, não compara
  |
  = sugestão: para comparar use ==
  = saiba mais: gandr explicar E1005

1 erro encontrado; o programa não foi executado.
```

**Comparar reais com `==`.** Como vimos no capítulo 2, reais são aproximados.
O Gandr mostra uma dica (não é erro, o programa roda):

```gandr
var total = 0.1 + 0.2;
se absoluto(total - 0.3) < 0.000001 {
    escreva("igual, com tolerância");
}
```

```saida
igual, com tolerância
```

**Condição que não é lógica.** Em C, `se (n)` testa se `n` é diferente de
zero. No Gandr a condição precisa ser lógica, e a comparação fica escrita:

```gandr erro
var n = 5;
se n {
    escreva("diferente de zero");
}
```

```erro
erro[E2010]: a condição do `se` precisa ser lógica, mas é inteiro
 --> programa.gandr:2:4
  |
2 | se n {
  |    ^ isto é inteiro
  |
  = explicação: no Gandr, só verdadeiro e falso servem de condição; números, textos e vetores não são convertidos para lógico automaticamente
  = sugestão: compare explicitamente, por exemplo `x != 0`
  = saiba mais: gandr explicar E2010

1 erro encontrado; o programa não foi executado.
```

## Exercícios resolvidos

**R4.1** Leia três lados e diga se formam um triângulo e de que tipo
(equilátero, isósceles ou escaleno).

```gandr
var lados = leia.inteiros();
var a, b, c = lados[0], lados[1], lados[2];
se a + b <= c ou a + c <= b ou b + c <= a {
    escreva("não forma triângulo");
} senao se a == b e b == c {
    escreva("equilátero");
} senao se a == b ou a == c ou b == c {
    escreva("isósceles");
} senao {
    escreva("escaleno");
}
```

```entrada
5 5 8
```

```saida
isósceles
```

**R4.2** Calcule o IMC (peso dividido pela altura ao quadrado) e mostre a
classificação: abaixo de 18,5 "abaixo do peso", até 25 "normal", até 30
"sobrepeso" e acima disso "obesidade".

```gandr
var peso = leia.real();
var altura = leia.real();
var imc = peso / (altura * altura);
var categoria = se imc < 18.5 {
    "abaixo do peso"
} senao se imc < 25 {
    "normal"
} senao se imc < 30 {
    "sobrepeso"
} senao {
    "obesidade"
};
escreva("IMC ${imc:.1}: ${categoria}");
```

```entrada
82
1,75
```

```saida
IMC 26,8: sobrepeso
```

**R4.3** Leia dois números e um operador (`+`, `-`, `*` ou `/`) e mostre o
resultado, recusando a divisão por zero.

```gandr
var a = leia.real();
var op = leia();
var b = leia.real();
escolha op {
    caso "+": escreva(a + b);
    caso "-": escreva(a - b);
    caso "*": escreva(a * b);
    caso "/": {
        se b == 0 {
            escreva("divisão por zero");
        } senao {
            escreva(a / b);
        }
    }
    padrao: escreva("operador inválido");
}
```

```entrada
9
/
0
```

```saida
divisão por zero
```

## Exercícios propostos

1. Leia um número inteiro e diga se é positivo, negativo ou zero.
2. Leia um ano e diga se é bissexto.
3. Leia três números e mostre-os em ordem crescente, sem usar `ordenar`.
4. Leia o número de um mês (1 a 12) e mostre quantos dias ele tem (considere
   fevereiro com 28).
5. Uma loja dá 10% de desconto em compras acima de R$ 100 e 20% acima de
   R$ 500. Leia o valor da compra e mostre quanto o cliente paga.

Exercícios com correção automática: `exercicios/algoritmos1/04_condicionais`.

## Resumo

- `se condicao { } senao se outra { } senao { }`: só o primeiro bloco
  verdadeiro roda; as chaves são obrigatórias.
- `var x = se c { a } senao { b }` escolhe um valor.
- `escolha valor { caso 1, 2: ... padrao: ... }` compara com valores fixos,
  sem queda para o caso seguinte.
- A condição precisa ser lógica; `=` não serve para comparar.
