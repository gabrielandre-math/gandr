---
titulo: Módulos
parte: Ferramentas
resumo: Usar os módulos prontos com importar, dividir o programa em arquivos com exportar e conhecer os módulos estruturas e algoritmos.
livro: 06-funcoes
---

Muitas funções prontas ficam em **módulos**, que você traz para o programa com
`importar`. O nome do módulo vira um prefixo.

```gandr
importar matematica;

escreva(formatar(matematica.pi, casas: 4));
escreva(matematica.fatorial(5), matematica.mdc(12, 18));
```

```saida
3,1416
120 6
```

Também dá para trazer só alguns nomes, sem prefixo:

```gandr
importar { fatorial, mdc } de matematica;

escreva(fatorial(6), mdc(40, 64));
```

```saida
720 8
```

## Seus próprios arquivos

Um programa grande fica melhor dividido. Cada arquivo é um módulo, e só o que
tem `exportar` fica visível para quem importa. O resto é interno do arquivo.

```gandr modulo=geometria.gandr
const PI_APROX = 3.14159;

exportar funcao areaDoCirculo(r: real): real {
    retorna PI_APROX * r * r;
}

exportar funcao areaDoRetangulo(l: real, a: real): real {
    retorna l * a;
}
```

```gandr
importar { areaDoCirculo, areaDoRetangulo } de "geometria.gandr";

escreva(areaDoCirculo(2), areaDoRetangulo(3, 4));
```

```saida
12.56636 12.0
```

O primeiro bloco é o arquivo `geometria.gandr`; o segundo é o programa
principal, na mesma pasta. No editor, cada arquivo é uma aba do projeto.

## Módulos prontos

| Módulo | Para quê |
|---|---|
| `matematica` | constantes, trigonometria, fatorial, mdc, primos |
| `estatistica` | média, mediana, desvio padrão |
| `aleatorio` | sorteios repetíveis com semente |
| `datas` | datas, horas e diferenças |
| `arquivos` | ler e gravar arquivos |
| `estruturas` | `Pilha`, `Fila`, `ListaLigada`, `ArvoreAVL`, `Heap`, `Grafo` e outras |
| `algoritmos` | buscas e ordenações prontas, com contagem de operações |
| `testes` | `teste`, `grupo` e os ganchos para escrever testes |

`gandr ajuda matematica` (ou o painel de ajuda do editor) lista tudo o que um
módulo oferece.

## Erros comuns

Usar um nome que o arquivo não exportou:

```gandr modulo=geometria.gandr
const PI_APROX = 3.14159;

exportar funcao areaDoCirculo(r: real): real {
    retorna PI_APROX * r * r;
}
```

```gandr erro
importar { PI_APROX } de "geometria.gandr";

escreva(PI_APROX);
```

```erro
erro[E2039]: `geometria.gandr` não exporta `PI_APROX`
 --> programa.gandr:1:12
  |
1 | importar { PI_APROX } de "geometria.gandr";
  |            ^^^^^^^^ nome não exportado
  |
  = nota: o módulo exporta: areaDoCirculo
  = saiba mais: gandr explicar E2039

erro[E2101]: `PI_APROX` não foi definido
 --> programa.gandr:3:9
  |
3 | escreva(PI_APROX);
  |         ^^^^^^^^ nome desconhecido
  |
  = saiba mais: gandr explicar E2101

2 erros encontrados; o programa não foi executado.
```
