# Reconhecimento do Gandr pelo GitHub (Linguist)

O GitHub decide a linguagem de cada arquivo, a barra de linguagens do
repositório e o realce das páginas de código com o
[Linguist](https://github.com/github-linguist/linguist). Hoje os arquivos
`.gandr` aparecem como texto sem realce. Este documento reúne o que seria
enviado ao Linguist para mudar isso. **Nada foi enviado**: a decisão e o envio
são do dono do projeto.

## Antes de enviar

O Linguist só aceita uma linguagem nova quando:

1. **Ela é usada.** A extensão precisa aparecer em centenas de repositórios
   distintos no GitHub (a regra atual fala em pelo menos 200 repositórios
   únicos, de usuários diferentes, contados pela busca de código, sem contar
   os do próprio autor). Enquanto o Gandr estiver nas turmas de origem, isso
   ainda não acontece; o pedido seria recusado.
2. **A gramática tem licença.** O realce vem de uma gramática TextMate, e o
   Linguist exige uma licença livre reconhecida no repositório da gramática.
   O repositório do Gandr ainda não tem licença.
3. **Há amostras reais**, com licença compatível, em `samples/Gandr/`.

Até lá, o que se pode fazer neste repositório é o `.gitattributes` (veja o
fim deste documento).

## O que seria enviado

Um pull request ao `github-linguist/linguist` com três partes.

### 1. Entrada em `lib/linguist/languages.yml`

Em ordem alfabética, entre as linguagens vizinhas:

```yaml
Gandr:
  type: programming
  color: "#1f9e66"
  extensions:
  - ".gandr"
  tm_scope: source.gandr
  ace_mode: text
  language_id: 0
```

- `color`: o verde do ponto da marca (`assets/marca.png`).
- `language_id`: não se escolhe à mão; o script `script/update-ids` do
  Linguist preenche o número.
- `ace_mode: text`: o editor web do GitHub (Ace) não tem modo para o Gandr.
- Só `.gandr`. As extensões dos dialetos (`.alg`, `.por`, `.compat`) são de
  outras linguagens (VisuAlg, Portugol Studio, outra linguagem) e não devem ser
  reivindicadas pelo Gandr.

### 2. Gramática

O Linguist guarda as gramáticas como submódulos em `vendor/grammars/`. Com o
repositório do Linguist clonado:

```sh
script/add-grammar https://github.com/gabrielandre-math/gandr
```

O script acha a gramática TextMate em
`editores/vscode/syntaxes/gandr.tmLanguage.json` (escopo `source.gandr`),
registra o submódulo e atualiza `grammars.yml` e `vendor/README.md`. Se o
script reclamar das outras gramáticas do mesmo repositório (VisuAlg, Portugol,
outra linguagem), a alternativa é um repositório separado só com a gramática do Gandr
(por exemplo `gandr-tmlanguage`), com a mesma licença.

A gramática tree-sitter (`editores/tree-sitter-gandr`) não entra no Linguist:
o GitHub usa tree-sitter só para algumas linguagens escolhidas por ele (para
navegação de código), sem processo público de inclusão. O arquivo
`editores/tree-sitter-gandr/queries/tags.scm` já deixa a gramática pronta para
isso.

### 3. Amostras em `samples/Gandr/`

Arquivos que mostram a linguagem de verdade, de tamanhos variados, para o
classificador bayesiano do Linguist. Sugestão, todos de `exemplos/`:

| Amostra | De onde | O que mostra |
|---|---|---|
| `tabuada.gandr` | `exemplos/tabuada.gandr` | o básico: `leia`, `para`, interpolação |
| `algoritmos.gandr` | `exemplos/algoritmos.gandr` | funções com tipos, vetores, laços |
| `banco.gandr` | `exemplos/poo/banco.gandr` | classes, herança, `tente ... pegue` |
| `zoologico.gandr` | `exemplos/poo/zoologico.gandr` | interfaces, classes abstratas, mesclas, genéricos |
| `arvore_avl.gandr` | `exemplos/estruturas/07_arvore_avl.gandr` | diretiva `#nivel`, estruturas encadeadas, recursão |
| `calculadora.teste.gandr` | `exemplos/testes/calculadora.teste.gandr` | testes com `grupo`, `teste` e `afirmar` |

O Linguist pede que as amostras tenham licença que permita a redistribuição;
com a licença do projeto escolhida, os exemplos servem.

### Conferência local antes do pull request

Com Ruby e o repositório do Linguist clonado, depois das três partes:

```sh
bundle install
bundle exec rake samples
bundle exec rake test
bundle exec bin/github-linguist --breakdown /caminho/do/gandr
```

O último comando deve contar os arquivos `.gandr` como Gandr.

## O que já vale neste repositório

O Linguist respeita o `.gitattributes` do próprio repositório. Já existe
`editores/tree-sitter-gandr/.gitattributes`, que marca o `src/parser.c` e os
outros arquivos gerados como `linguist-generated` (eles somem das estatísticas
e das diferenças). Enquanto o Gandr não estiver no Linguist, não há como dar o
nome Gandr aos arquivos `.gandr`: `linguist-language` só aceita linguagens que
o Linguist já conhece. Uma opção para a barra de linguagens não mostrar só
Rust, C e JavaScript seria marcar como `linguist-vendored` as pastas de
editores que não são o foco do projeto; isso fica a critério do dono do
projeto e não foi feito.
