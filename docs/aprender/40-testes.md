---
titulo: Testes
parte: Ferramentas
resumo: Conferir o próprio código com asserção, exemplos na documentação e arquivos de teste com afirmar, rodados por gandr testar.
livro: 06-funcoes
---

Um teste é um código que confere se a função faz o que deveria. Você roda os
testes de novo sempre que mudar alguma coisa.

## `assercao`

A forma mais simples: uma condição que precisa ser verdadeira. Se não for, o
programa para com a mensagem.

```gandr erro
funcao media(v: real[]): real {
    assercao tamanho(v) > 0, "média de vetor vazio";
    retorna somar(v) / tamanho(v);
}

escreva(media([7.0, 8.0]));
escreva(media([]));
```

```erro
erro[E3040]: asserção falhou: média de vetor vazio
 --> programa.gandr:2:5
  |
2 |     asserção tamanho(v) > 0, "média de vetor vazio";
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em média (programa.gandr:2:5)
      em principal (programa.gandr:7:9)
  = saiba mais: gandr explicar E3040
```

## Exemplos na documentação

Um comentário `///` antes da função documenta o que ela faz, e aparece no
editor quando o mouse passa sobre o nome. Um bloco `@exemplo` com linhas `=>`
vira um teste que `gandr testar` confere.

```gandr
/// Devolve o maior de dois inteiros.
/// @exemplo
/// escreva(maior(3, 8))
/// => 8
funcao maior(a: inteiro, b: inteiro): inteiro {
    retorna se a > b { a } senao { b };
}

escreva(maior(10, 4));
```

```saida
10
```

## Arquivos de teste

Testes maiores ficam num arquivo que termina em `.teste.gandr`. Cada `teste`
tem um nome e uma função; `afirmar` confere os valores.

```texto
// conta.teste.gandr
importar { teste, grupo, afirmar } de testes;
importar { Conta } de "conta.gandr";

grupo("Conta", funcao() {
    teste("depósito aumenta o saldo", funcao() {
        var c = novo Conta();
        c.depositar(50);
        afirmar.igual(c.saldo, 50.0);
    });

    teste("saque sem saldo falha", funcao() {
        var c = novo Conta();
        afirmar.lanca(ErroDeValor, funcao() { c.sacar(10); });
    });
});
```

```texto
$ gandr testar
conta.teste.gandr
  Conta
    ✓ depósito aumenta o saldo (0,0 ms)
    ✓ saque sem saldo falha (0,0 ms)

2 testes, 2 passaram (8,2 ms)
```

No editor, a aba Testes roda os arquivos `.teste.gandr` do projeto aberto e
marca cada teste em verde ou vermelho.

## O que `afirmar` confere

| Chamada | Passa quando |
|---|---|
| `afirmar.igual(a, b)` | `a == b`, comparando vetores e registros pelo conteúdo |
| `afirmar.diferente(a, b)` | `a != b` |
| `afirmar.verdadeiro(x)`, `afirmar.falso(x)` | o lógico esperado |
| `afirmar.aproximado(a, b, tolerancia: t)` | reais próximos |
| `afirmar.contem(colecao, x)` | `x` está na coleção |
| `afirmar.lanca(Tipo, f)` | chamar `f` falha com o tipo de erro |
