# Capítulo 9. Textos

> **Objetivos.** Tratar textos como sequências de caracteres; percorrer,
> fatiar, procurar, dividir e substituir; converter entre caracteres e
> códigos; e resolver os problemas clássicos de manipulação de textos.

## 9.1 Textos e caracteres

Um texto é uma sequência de caracteres. Como num vetor, cada caractere tem
uma posição a partir de 0, e `tamanho` diz quantos são. Um caractere sozinho
tem o tipo `caractere` e se escreve entre crases:

```gandr
var palavra = "Gandr";
escreva(palavra[0], palavra[4], tamanho(palavra));
escreva(tipo de palavra[0], palavra[0] == `G`);
```

```saida
G r 5
caractere verdadeiro
```

Diferente dos vetores, textos não mudam: não dá para trocar uma letra com `palavra[0] = ...`. Toda
operação que "muda" um texto devolve um texto novo.

O Gandr conta caracteres como uma pessoa contaria: letras acentuadas e
emojis valem um caractere cada, mesmo quando ocupam vários bytes na memória.

```gandr
escreva(tamanho("ação"), tamanho("👍🏽"));
```

```saida
4 1
```

## 9.2 Percorrendo

```gandr
var frase = "O rato roeu a roupa";
var erres = 0;
para cada c em frase {
    se c == `r` ou c == `R` {
        erres += 1;
    }
}
escreva("letras r:", erres);
```

```saida
letras r: 3
```

Cada caractere tem um código numérico (o código Unicode). `c.código()` dá o
número e `caractere(n)` faz o caminho inverso. As letras de `a` a `z` têm
códigos seguidos, o que permite fazer contas com elas:

```gandr
escreva(`a`.código(), `b`.código(), caractere(65));
var c = `e`;
escreva("posição no alfabeto:", c.código() - `a`.código() + 1);
escreva(inteiro(`7`) + 1);
```

```saida
97 98 A
posição no alfabeto: 5
8
```

`inteiro` aplicado a um caractere de dígito dá o valor do dígito.

## 9.3 Métodos de texto

| Método | O que faz |
|---|---|
| `t.maiúsculo()`, `t.minúsculo()` | troca maiúsculas e minúsculas |
| `t.aparar()` | tira os espaços do começo e do fim |
| `t.contém(parte)` | diz se `parte` aparece em `t` |
| `t.começaCom(p)`, `t.terminaCom(p)` | testa o começo e o fim |
| `t.encontrar(parte)` | posição da primeira ocorrência, ou nulo |
| `t.contar(parte)` | quantas vezes `parte` aparece |
| `t.fatiar(i, j)` | o pedaço das posições `i` a `j - 1` |
| `t.dividir(sep)` | vetor com os pedaços separados por `sep` |
| `t.substituir(a, b)` | troca todas as ocorrências de `a` por `b` |
| `t.inverter()` | o texto de trás para frente |
| `t.repetir(n)` | o texto repetido `n` vezes |
| `t.éNúmero()` | diz se o texto é um número |
| `t.semAcentos()` | tira os acentos |

```gandr
var s = "  Programação em Gandr  ";
escreva("[" + s.aparar() + "]");
var t = s.aparar();
escreva(t.maiúsculo(), t.minúsculo());
escreva(t.contém("Gandr"), t.começaCom("Pro"), t.terminaCom("!"));
escreva(t.encontrar("em"), t.encontrar("Java"));
escreva(t.fatiar(0, 11), t.semAcentos());
escreva("banana".contar("a"), "banana".substituir("a", "o"));
escreva("roma".inverter(), "ab".repetir(3), "42".éNúmero());
```

```saida
[Programação em Gandr]
PROGRAMAÇÃO EM GANDR programação em gandr
verdadeiro verdadeiro falso
12 nulo
Programação Programacao em Gandr
3 bonono
amor ababab verdadeiro
```

Em `#nível algoritmos1` só os métodos básicos (tamanho, maiúsculas, aparar,
contém, começa e termina) estão liberados; os demais entram em Algoritmos 2.

### Dividir e juntar

`dividir` e `juntar` são o par mais útil para tratar dados em texto: um
quebra o texto em pedaços, o outro cola os pedaços de volta.

```gandr
var linha = "Ana;8.5;7.0;9.5";
var partes = linha.dividir(";");
escreva(partes);
var nome = partes[0];
var soma = 0.0;
para cada nota em partes.fatiar(1, tamanho(partes)) {
    soma += real(nota);
}
escreva(nome, "média", formatar(soma / 3, casas: 2));
escreva(["2025", "12", "15"].juntar("-"));
```

```saida
["Ana", "8.5", "7.0", "9.5"]
Ana média 8,33
2025-12-15
```

## 9.4 Montando textos

Juntar textos com `+` dentro de um laço funciona, e para textos pequenos é a
forma mais clara:

```gandr
var binário = "";
var n = 13;
enquanto n > 0 {
    binário = texto(n % 2) + binário;
    n = n / 2;
}
escreva(binário);
```

```saida
1101
```

Para textos grandes, é mais eficiente acumular os pedaços num vetor e juntar
no fim, porque cada `+` cria um texto novo (o capítulo 13 mostra como medir a
diferença).

## 9.5 Comparação e ordem

Textos são comparados caractere a caractere, pelo código. Por isso
maiúsculas vêm antes das minúsculas, e `"Zebra" < "abacate"`. Para comparar
sem ligar para maiúsculas, compare as versões em minúsculas:

```gandr
escreva("Zebra" < "abacate", "zebra" < "abacate");
escreva("Ana".minúsculo() == "ANA".minúsculo());
```

```saida
verdadeiro falso
verdadeiro
```

## 9.6 Expressões regulares

Para procurar padrões (todos os números de um texto, um e-mail, uma data),
use `regex`. Os padrões seguem a sintaxe usual: `[0-9]+` é "um ou mais
algarismos", `\w+` é "uma ou mais letras ou algarismos".

```gandr
var texto1 = "Pedido 381: 3 cadernos e 12 canetas";
escreva(texto1.buscarTodos(regex("[0-9]+")));
escreva("2025-12-15".corresponde(regex("^\\d{4}-\\d{2}-\\d{2}$")));
```

```saida
["381", "3", "12"]
verdadeiro
```

`buscar` procura só a primeira ocorrência e devolve uma `Correspondência?`:
o texto achado, a posição e os grupos, ou `nulo` quando o padrão não aparece.
Como pode ser nulo, o verificador pede a conferência antes de usar, do mesmo
jeito que em qualquer outro tipo opcional.

```gandr
var data = "Entrega em 15/12/2026".buscar(regex("(\\d+)/(\\d+)/(\\d+)"));
se data != nulo {
    escreva(data.texto(), data.grupo(3));
}
escreva("sem data".buscar(regex("\\d+")));
```

```saida
15/12/2026 2026
nulo
```

## Exercícios resolvidos

**R9.1** Diga se uma frase é um palíndromo, ignorando espaços, acentos e
maiúsculas.

```gandr
função éPalíndromo(frase: texto): lógico {
    var limpo = frase.semAcentos().minúsculo().substituir(" ", "");
    retorna limpo == limpo.inverter();
}

escreva(éPalíndromo("Socorram-me subi no ônibus em Marrocos"));
escreva(éPalíndromo("A grama é amarga"));
escreva(éPalíndromo("Gandr"));
```

```saida
falso
verdadeiro
falso
```

O primeiro dá falso por causa do hífen. Melhorar a função para ignorar
pontuação fica como exercício.

**R9.2** Conte as palavras de uma frase e mostre a mais longa.

```gandr
var frase = leia();
var palavras = frase.aparar().dividir(" ");
var maisLonga = "";
var quantidade = 0;
para cada p em palavras {
    se p != "" {
        quantidade += 1;
        se tamanho(p) > tamanho(maisLonga) {
            maisLonga = p;
        }
    }
}
escreva(quantidade, "palavras; a mais longa é", maisLonga);
```

```entrada
  o  algoritmo termina   sempre
```

```saida
4 palavras; a mais longa é algoritmo
```

Espaços repetidos geram pedaços vazios na divisão, por isso o teste
`p != ""`.

**R9.3** Cifra de César: troque cada letra minúscula pela que está `k`
posições adiante no alfabeto, voltando ao início depois do `z`.

```gandr
função césar(mensagem: texto, k: inteiro): texto {
    var resultado = "";
    para cada c em mensagem {
        se c >= `a` e c <= `z` {
            var posição = (c.código() - `a`.código() + k) % 26;
            resultado += texto(caractere(`a`.código() + posição));
        } senão {
            resultado += texto(c);
        }
    }
    retorna resultado;
}

var secreto = césar("ataque ao amanhecer", 3);
escreva(secreto);
escreva(césar(secreto, 23));
```

```saida
dwdtxh dr dpdqkhfhu
ataque ao amanhecer
```

## Exercícios propostos

1. Conte as vogais e as consoantes de uma palavra.
2. Mostre as iniciais de um nome completo ("Ana Maria Souza" vira "A.M.S.").
3. Escreva uma função que diga se duas palavras são anagramas.
4. Troque cada palavra de uma frase pela mesma palavra com a primeira letra
   maiúscula.
5. Valide uma senha: pelo menos 8 caracteres, uma letra maiúscula, uma
   minúscula e um algarismo.
6. Comprima um texto contando repetições: "aaabcc" vira "a3b1c2".

Exercícios com correção automática: `exercicios/algoritmos2/09_textos`.

## Resumo

- Texto é uma sequência imutável de caracteres; `t[i]` é um `caractere`.
- `c.código()` e `caractere(n)` convertem entre caractere e código.
- `dividir` e `juntar` quebram e montam textos; `fatiar`, `encontrar`,
  `substituir` e `contar` resolvem a maioria dos problemas.
- Comparações de texto são por código: maiúsculas vêm antes.
- `regex` procura padrões com `buscarTodos` e `corresponde`.
