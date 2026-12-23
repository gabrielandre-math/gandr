---
titulo: Ler e gravar arquivos
parte: Coleções
resumo: Guardar dados num arquivo de texto, ler de novo na próxima execução e tratar arquivo que não existe.
livro: 09-textos
---

As variáveis somem quando o programa termina. Para guardar um dado de uma
execução para outra, grave num arquivo. As funções ficam no módulo `arquivos`.

```gandr
importar arquivos;

arquivos.escrever("lista.txt", "arroz\nfeijão\n");
escreva(arquivos.ler("lista.txt"));
```

```saida
arroz
feijão
```

`\n` é a quebra de linha dentro do texto. No editor, o arquivo criado aparece
no projeto, ao lado do programa, e abre numa aba. No terminal, ele fica na
pasta de onde o programa rodou.

## Escrever ou acrescentar

`escrever` começa o arquivo do zero e apaga o que havia nele. Para pôr mais
uma linha no fim, use `acrescentar`:

```gandr
importar arquivos;

arquivos.escrever("lista.txt", "arroz\n");
arquivos.acrescentar("lista.txt", "feijão\n");
arquivos.acrescentar("lista.txt", "café\n");
escreva(arquivos.linhas("lista.txt"));
```

```saida
["arroz", "feijão", "café"]
```

`arquivos.linhas` devolve um vetor com uma linha em cada posição, já sem o
`\n`.

## Um registro por linha

Um jeito comum de guardar dados é uma linha por registro, com os campos
separados por ponto e vírgula. Para ler, `dividir` separa os campos e `real`
ou `inteiro` converte o que é número:

```gandr
importar arquivos;

arquivos.escrever("notas.csv", "Ana;8.5\nBruno;6\nCarla;9\n");

var soma = 0.0;
var linhas = arquivos.linhas("notas.csv");
para cada linha em linhas {
    var campos = linha.dividir(";");
    soma += real(campos[1]);
    escreva(campos[0], "tirou", campos[1]);
}
escreva("Média:", formatar(soma / tamanho(linhas), casas: 2));
```

```saida
Ana tirou 8.5
Bruno tirou 6
Carla tirou 9
Média: 7,83
```

Um arquivo `.csv` como esse também abre numa planilha.

## Quando o arquivo ainda não existe

Na primeira execução, o arquivo que o programa quer ler não existe. Pergunte
antes com `arquivos.existe`:

```gandr
importar arquivos;

var visitas = 0;
se arquivos.existe("visitas.txt") {
    visitas = inteiro(arquivos.ler("visitas.txt"));
}
visitas += 1;
arquivos.escrever("visitas.txt", texto(visitas));
escreva("Execução número", visitas);
```

```saida
Execução número 1
```

Abra este no editor e rode três vezes: o número sobe, porque o arquivo
continua lá.

## Outras funções

| Chamada | O que faz |
|---|---|
| `arquivos.ler(nome)` | o conteúdo inteiro, num texto |
| `arquivos.linhas(nome)` | um vetor com as linhas |
| `arquivos.escrever(nome, t)` | grava `t`, no lugar do que havia |
| `arquivos.acrescentar(nome, t)` | grava `t` no fim |
| `arquivos.existe(nome)` | verdadeiro ou falso |
| `arquivos.apagar(nome)` | apaga o arquivo |
| `arquivos.listar()` | os nomes que há na pasta |

## Erros comuns

Ler um arquivo que não existe para o programa:

```gandr erro
importar arquivos;

escreva(arquivos.ler("nots.csv"));
```

```erro
erro[E3060]: não consegui usar o arquivo "nots.csv": o arquivo não existe
 --> programa.gandr:3:9
  |
3 | escreva(arquivos.ler("nots.csv"));
  |         ^^^^^^^^^^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = sugestão: confira o caminho; caminhos relativos partem da pasta onde o programa foi executado
  = saiba mais: gandr explicar E3060
```

Confira o nome, com a extensão, letra por letra.

Trocar `acrescentar` por `escrever` dentro de um laço deixa no arquivo só a
última linha, porque cada `escrever` apaga a anterior.

## Experimente

- Uma lista de tarefas que pergunta "nova tarefa?", grava e mostra todas.
- Guarde o recorde do jogo de adivinhação e avise quando ele for batido.
