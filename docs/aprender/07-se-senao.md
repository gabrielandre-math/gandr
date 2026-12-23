---
titulo: se e senão
parte: Decisões e repetição
resumo: Decidir o que rodar com se, senão e senão se, com chaves ou no estilo se ... então ... fimse.
livro: 04-condicionais
---

O `se` roda um bloco só quando a condição é verdadeira. O `senao` é o
caminho contrário. A condição não precisa de parênteses.

```gandr
var nota = 6.5;
se nota >= 7 {
    escreva("aprovado");
} senao {
    escreva("não passou direto");
}
```

```saida
não passou direto
```

## senão se

Para mais de dois caminhos, encadeie com `senao se`. As condições são
testadas de cima para baixo, e só o primeiro bloco verdadeiro roda.

```gandr diagrama=fluxo
var nota = 5.5;
se nota >= 7 {
    escreva("aprovado");
} senao se nota >= 5 {
    escreva("prova final");
} senao {
    escreva("reprovado");
}
```

```saida
prova final
```

Como a ordem importa, a segunda condição não precisa repetir `nota < 7`: se
chegou ali, a primeira já deu falso.

## Estilo se ... então ... fimse

O mesmo `se` pode ser escrito com palavras, como no VisuAlg e no Portugol.
`entao` abre o bloco e `fimse` fecha. As formas sem acento (`entao`,
`senao`) também valem, e os dois estilos convivem no mesmo arquivo.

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
`fimse`.

```gandr
var temperatura = 31;
se temperatura < 15 entao
    escreva("frio");
senao
    se temperatura < 28 entao
        escreva("agradável");
    senao
        escreva("quente");
    fimse
fimse
```

```saida
quente
```

## se como expressão

Quando cada caminho só produz um valor, o `se` pode ficar do lado direito do
`=`. Cada bloco termina com o valor, sem `retorna`.

```gandr
var n = -4;
var sinal = se n > 0 { "positivo" } senao se n < 0 { "negativo" } senao { "zero" };
escreva(n, "é", sinal);

var desconto = se n < 0 { 0.1 } senao { 0.0 };
escreva(desconto);
```

```saida
-4 é negativo
0.1
```

## Condições compostas

Junte condições com `e`, `ou` e `nao`. A comparação encadeada deixa faixas
mais legíveis.

```gandr
var hora = 14;
var feriado = falso;
se 8 <= hora < 18 e nao feriado {
    escreva("aberto");
} senao {
    escreva("fechado");
}
```

```saida
aberto
```

## Erros comuns

A condição precisa ser `logico`. Um número sozinho não vale como condição,
como em C:

```gandr erro
var quantidade = 3;
se quantidade {
    escreva("tem itens");
}
```

```erro
erro[E2010]: a condição do `se` precisa ser lógica, mas é inteiro
 --> programa.gandr:2:4
  |
2 | se quantidade {
  |    ^^^^^^^^^^ isto é inteiro
  |
  = explicação: no Gandr, só verdadeiro e falso servem de condição; números, textos e vetores não viram lógico sozinhos
  = sugestão: compare explicitamente, por exemplo `x != 0`
  = saiba mais: gandr explicar E2010

1 erro encontrado; o programa não foi executado.
```

`=` é atribuição, e não comparação. Para comparar, use `==`:

```gandr erro
var x = 2;
se x = 2 {
    escreva("dois");
}
```

```erro
erro[E1005]: atribuição dentro de condição
 --> programa.gandr:2:6
  |
2 | se x = 2 {
  |      ^ isto atribui, não compara
  |
  = sugestão: para comparar use ==
  = saiba mais: gandr explicar E1005

1 erro encontrado; o programa não foi executado.
```

No estilo de palavras, esquecer o `fimse` é apontado no lugar onde o bloco
abriu:

```gandr erro
var x = 2;
se x > 1 entao
    escreva("maior");
escreva("fim");
```

```erro
erro[E1002]: faltou `fimse` para fechar o `se`
 --> programa.gandr:5:1
  |
2 | se x > 1 entao
  | -- `se` aberto aqui
...
5 | 
  | ^ o arquivo acabou aqui
  |
  = sugestão: acrescente `fimse` no fim do bloco
  = saiba mais: gandr explicar E1002

1 erro encontrado; o programa não foi executado.
```
