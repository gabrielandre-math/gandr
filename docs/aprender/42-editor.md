---
titulo: Usando o editor
parte: Ferramentas
resumo: Rodar, ver a execução passo a passo, a memória, os diagramas de classes, fluxo e chamadas, a complexidade e esta seção Aprender.
livro: B-editor-web
---

O editor do Gandr roda no navegador e no aplicativo de computador, com o
mesmo compilador da linha de comando. Nada é enviado para servidor: o
programa roda na sua máquina.

## Rodar

`Ctrl+Enter` roda o programa. A saída aparece no terminal embaixo; o que o
programa lê com `leia` sai do campo de entrada ao lado, ou é perguntado no
próprio terminal. Erros aparecem como balões na linha, com o botão
Explicar.

## Passo a passo

As setas avançam e voltam um passo. A linha atual fica marcada, as
variáveis aparecem no painel ao lado e o teste de mesa monta a tabela com o
valor de cada variável a cada passo. A linha do tempo embaixo deixa pular
para qualquer momento da execução.

`F9` marca uma parada na linha do cursor (ou clique ao lado do número) e `F8`
vai até a próxima; `Shift+F8` volta. Com o botão direito na marca, ou
`Shift+F9`, a parada ganha uma condição (`i == 3`), a passagem em que vale
(`>= 3`) ou uma mensagem de registro (`i = {i}`), que escreve sem parar. Em
Observar, no painel de memória, as expressões que você escrever mostram o
valor a cada passo, e o mouse parado num nome mostra o valor dele.

Cada arquivo guarda as versões salvas no próprio navegador. Em Histórico
local, no menu da aba, você compara qualquer versão com o texto atual, lado a
lado, e restaura a que quiser; `Ctrl+Z` desfaz a restauração.

## Memória

A aba Memória desenha a pilha de chamadas à esquerda e o montão à direita,
com setas das variáveis para os vetores e objetos. É o jeito mais rápido de
entender referências: duas setas para a mesma caixa querem dizer o mesmo
objeto.

```gandr diagrama=memoria
var a = [1, 2];
var b = a;
var c = a.copiar();
b.adicionar(3);
escreva(a, b, c);
```

```saida
[1, 2, 3] [1, 2, 3] [1, 2]
```

## Diagramas

| Diagrama | Mostra |
|---|---|
| Classes | as classes do programa em UML, com campos, métodos, herança e associações |
| Fluxo | o fluxograma do programa ou de uma função |
| Chamadas | a árvore de chamadas de uma execução, útil em recursão |
| Complexidade | a ordem de crescimento estimada de cada função |

```gandr diagrama=fluxo
var n = 7;
se n % 2 == 0 {
    escreva(n, "é par");
} senao {
    escreva(n, "é ímpar");
}
```

```saida
7 é ímpar
```

## Aprender

Esta seção abre pelo botão Aprender no topo, pela paleta de comandos
(`Ctrl+K`) ou pela tecla `F1`. Cada exemplo tem os botões Rodar, que executa
ali mesmo e compara com a saída esperada, e Abrir no editor, que copia o
exemplo para um projeto novo onde dá para mudar e experimentar. A busca, com
`/`, encontra tópicos por qualquer palavra, com ou sem acento.
