---
titulo: Dicionários
parte: Coleções
resumo: Associar chaves a valores, consultar com segurança, percorrer pares e contar ocorrências.
livro: 10-dicionarios-conjuntos-e-tuplas
---

Um vetor associa posições a valores. Um dicionário associa chaves a valores:
nomes a telefones, palavras a contagens, códigos a produtos.

```gandr
var idades = {"Ana": 19, "Bia": 22};
idades["Caio"] = 20;
escreva(idades);
escreva(idades["Ana"], tamanho(idades));

idades["Ana"] = 20;
escreva(idades["Ana"]);
```

```saida
{"Ana": 19, "Bia": 22, "Caio": 20}
19 3
20
```

Atribuir a uma chave nova cria o par. Atribuir a uma chave que já existe troca
o valor. O dicionário guarda a ordem em que as chaves entraram.

## Consultando sem erro

Ler uma chave que não existe para o programa. Há duas formas de se prevenir:
perguntar antes com `em` (ou `contem`), ou usar `obter` com um valor padrão.

```gandr
var estoque = {"caneta": 10, "caderno": 4};
escreva("lápis" em estoque, estoque.contem("caneta"));
escreva(estoque.obter("lápis", 0));
```

```saida
falso verdadeiro
0
```

## Percorrendo

`para cada (chave, valor) em d` anda pelos pares. `chaves()` e `valores()`
devolvem vetores.

```gandr
var precos = {"arroz": 23.9, "feijão": 8.5, "café": 17.25};
para cada (produto, preco) em precos {
    escreva("{:<8}{:>7.2}".formatar(produto, preco));
}
escreva(precos.chaves());
escreva("total:", formatar(somar(precos.valores()), casas: 2));

precos.remover("café");
escreva(precos);
```

```saida
arroz     23,90
feijão     8,50
café      17,25
["arroz", "feijão", "café"]
total: 49,65
{"arroz": 23.9, "feijão": 8.5}
```

## Contando ocorrências

É o uso mais comum. Um dicionário vazio precisa do tipo,
`dicionario<texto, inteiro>`, pelo mesmo motivo do vetor vazio.

```gandr
var frase = "o gato e o rato e o pato";
var contagem: dicionario<texto, inteiro> = {};
para cada palavra em frase.dividir(" ") {
    contagem[palavra] = contagem.obter(palavra, 0) + 1;
}
escreva(contagem);
```

```saida
{"o": 3, "gato": 1, "e": 2, "rato": 1, "pato": 1}
```

## Agrupando

O valor pode ser um vetor. Assim se agrupam itens por uma característica.

```gandr
var alunos = [("Ana", "Noite"), ("Bia", "Manhã"), ("Caio", "Noite"), ("Davi", "Manhã")];
var porTurno: dicionario<texto, texto[]> = {};
para cada (nome, turno) em alunos {
    se nao (turno em porTurno) {
        porTurno[turno] = [];
    }
    porTurno[turno].adicionar(nome);
}
escreva(porTurno);
```

```saida
{"Noite": ["Ana", "Caio"], "Manhã": ["Bia", "Davi"]}
```

## Erros comuns

Ler uma chave que não existe:

```gandr erro
var estoque = {"caneta": 10};
escreva(estoque["lápis"]);
```

```erro
erro[E3008]: a chave "lápis" não existe no dicionário
 --> programa.gandr:2:9
  |
2 | escreva(estoque["lápis"]);
  |         ^^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = sugestão: confira antes com `chave em d`, ou use `d.obter(chave, padrão)`
  = saiba mais: gandr explicar E3008
```
