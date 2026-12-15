# Integrações com editores

Esta pasta reúne o suporte do Gandr fora do compilador:

| Pasta | O que é |
|---|---|
| [`tree-sitter-gandr/`](tree-sitter-gandr/) | Gramática tree-sitter do Gandr, com consultas de realce, escopos, recuo, dobras e injeções. Serve ao Neovim, Helix, Zed, Emacs, GitHub e qualquer ferramenta que use tree-sitter. |
| [`vscode/`](vscode/) | Extensão do VS Code: realce TextMate, cliente do servidor de linguagem (`gandr lsp`), depurador (`gandr dap`), comandos de execução e testes, explicação de erros e painel de memória. |

As duas partes só leem código Gandr; o servidor de linguagem, o adaptador de depuração e o rastreamento (`gandr lsp`, `gandr dap`, `gandr rastrear`) ficam no executável `gandr`, escrito em Rust nos `crates/` do repositório.

## tree-sitter-gandr

### Estrutura

```
tree-sitter-gandr/
├── grammar.js          a gramática (fonte de verdade)
├── src/scanner.c       analisador externo: fim de instrução por quebra de linha,
│                       comentários aninhados, conteúdo de textos e textos de três aspas
├── src/parser.c        analisador gerado (não editar)
├── src/grammar.json    gerado
├── src/node-types.json gerado
├── src/tree_sitter/    cabeçalhos gerados
├── queries/            highlights, locals, indents, folds e injections (.scm)
├── test/corpus/        testes da gramática (entrada e árvore esperada)
├── tree-sitter.json    configuração no formato atual do tree-sitter
└── package.json
```

A gramática cobre a linguagem inteira da especificação (`docs/especificacao.md`) e do parser em `crates/gandr_sintaxe`: diretivas `#nível` e `#paradigma`, declarações de variáveis e constantes (inclusive múltiplas e com desestruturação), funções, funções de seta (`x => x * 2`, `(a: inteiro, b) => a + b`), funções anônimas, classes, interfaces, mesclas, registros, enumerações com variantes e métodos, extensões, genéricos, decoradores, acessores `obter`/`definir`, sobrecarga de operadores (incluindo `[]`, `[]=` e `chamar`), blocos `privado { }`, importação e exportação, todas as instruções (`se`, `enquanto`, `fazer`, `repita`, `para`, `para cada`, `para` no estilo C, `escolha`, `tente`, `tendo`, laços rotulados, `sustar`, `continua`, `asserção`, `falhar`) e as expressões com a precedência da seção 2.5 (comparações encadeadas, `em`, `não em`, `contém`, `é`, `tipo de`, `??`, `?:`, `?.`, `!`, intervalos, ternário e `se` como valor). Textos aceitam interpolação `${expressão}` com formato (`${x:.2}`), sequências de escape, textos de três aspas, texto cru `c"..."` e caracteres entre crases. Comentários `//` e `/* */` aninhados.

Palavras reservadas com variantes sem acento ou no infinitivo (`função`/`funcao`, `senão`/`senao`, `retorna`/`retornar`, `faça`/`faca`/`fazer`...) viram o mesmo nó, com o nome da forma canônica, e palavras contextuais (`de`, `cada`, `passo`, `tipo`, `obter`, `definir`, `final`...) continuam valendo como nomes fora do seu contexto, como no compilador.

Os nomes dos nós e dos campos estão em português (`declaracao_funcao`, `instrucao_se`, `expressao_binaria`, campos `nome`, `condicao`, `consequencia`, `alternativa`...). As consultas usam os nomes de captura usuais do Neovim e do Helix (`@keyword.conditional`, `@function.call`, `@variable.member`...).

### Gerar o analisador

É preciso o Node.js e um compilador C. Dentro de `tree-sitter-gandr/`:

```sh
npm install           # instala o tree-sitter-cli (versão 0.27)
npx tree-sitter generate
```

ou, com os atalhos do `package.json`: `npm run gerar`.

O `src/parser.c` gerado fica no repositório, como é costume entre gramáticas tree-sitter: assim editores e ferramentas usam a gramática sem precisar do `tree-sitter-cli`. Ele é grande (cerca de 4,7 MB, 160 mil linhas) porque a linguagem tem muitas palavras reservadas e variantes; o `.gitattributes` o marca como gerado para não poluir diferenças e estatísticas. Sempre que mudar o `grammar.js` ou o `src/scanner.c`, gere de novo e inclua os arquivos de `src/` no mesmo commit.

### Testar

```sh
npx tree-sitter test                       # testes de test/corpus (npm run testar)
npx tree-sitter parse ../../exemplos/ola.gandr
npx tree-sitter parse -q -s '../../conformidade/**/*.gandr' '../../exemplos/**/*.gandr'
```

O último comando (`npm run analisar-tudo`, em shells com aspas simples) analisa todos os programas de `conformidade/` e `exemplos/` e mostra quantos saem sem nós `ERROR`.

Situação atual:

- `tree-sitter test`: 42 de 42 casos passam.
- `exemplos/`: 26 de 26 arquivos sem erro.
- `conformidade/`: 355 de 359 arquivos sem erro. Os 4 restantes são programas com erro de sintaxe proposital, que o próprio compilador também rejeita: `08_erros_compilacao/078_atribuicao_em_condicao.gandr` (`se x = 1`), `079_bloco_nao_fechado.gandr`, `080_texto_nao_fechado.gandr` e `16_operadores_iteradores/operador_invalido.gandr` (`operador e(...)`).

Ao mudar a gramática, rode as três verificações. Para atualizar as árvores esperadas do corpus depois de conferir que estão certas, use `npx tree-sitter test --update`.

### Consultas

| Arquivo | Uso |
|---|---|
| `queries/highlights.scm` | realce; padrões específicos primeiro, nomes genéricos por último |
| `queries/locals.scm` | escopos, definições e referências |
| `queries/indents.scm` | recuo (capturas `@indent.begin`, `@indent.end`, `@indent.branch`) |
| `queries/folds.scm` | dobras |
| `queries/injections.scm` | comentários (`jsdoc` para `/** */`, `comment` para os demais) |

Para conferir uma consulta contra um arquivo: `npx tree-sitter query queries/highlights.scm ../../exemplos/ola.gandr`.

### Usar no Neovim

Com o nvim-treesitter, registre o analisador apontando para esta pasta e copie (ou ligue) `queries/` para `queries/gandr/` no seu `runtimepath`:

```lua
vim.filetype.add({ extension = { gandr = 'gandr' } })
require('nvim-treesitter.parsers').get_parser_configs().gandr = {
  install_info = {
    url = 'https://github.com/gabrielandre-math/gandr',
    location = 'editores/tree-sitter-gandr',
    files = { 'src/parser.c', 'src/scanner.c' },
    branch = 'main',
  },
  filetype = 'gandr',
}
```

No Helix, a configuração equivalente vai no `languages.toml` (`[[grammar]]` com `source = { git = "...", subpath = "editores/tree-sitter-gandr" }`) e as consultas em `runtime/queries/gandr/`.

## vscode

### Estrutura

```
vscode/
├── package.json                     manifesto da extensão
├── extension.js                     ativação, cliente LSP, comandos, depurador, tarefas
├── lib/painel-memoria.js            painel de memória (lado da extensão)
├── lib/painel-explicacao.js         painel do "Explicar erro"
├── media/                           ícones, CSS e o script do painel de memória
├── syntaxes/                        gramáticas TextMate (gandr, visualg, portugol, delegua)
├── snippets/gandr.json              trechos em português
├── language-configuration*.json     comentários, pares, recuo e dobras
├── README.md                        documentação da extensão
└── CHANGELOG.md
```

JavaScript puro, sem etapa de compilação; a única dependência de execução é o `vscode-languageclient`.

### Instalar dependências, verificar e empacotar

Dentro de `vscode/`:

```sh
npm install
npm run verificar                          # node --check em todos os .js
npx @vscode/vsce package --skip-license    # ou npm run empacotar
```

O resultado é `gandr-0.1.0.vsix`, que pode ser instalado com **Extensões: Instalar do VSIX...** ou `code --install-extension gandr-0.1.0.vsix`. O `--skip-license` é necessário enquanto o projeto não tiver um arquivo de licença. O `.vsix` e a pasta `node_modules/` não vão para o repositório (veja `vscode/.gitignore`). A extensão está marcada como `"private": true` e não deve ser publicada no Marketplace por enquanto.

Para testar sem empacotar, abra `vscode/` no VS Code e aperte F5 (configuração **Executar extensão**).

### O que a extensão espera do executável

| Recurso | Comando |
|---|---|
| Servidor de linguagem | `gandr lsp` falando LSP pela entrada e saída padrão; recebe `{ "nivel": ..., "dicas": { "ativas": ... } }` em `initializationOptions` |
| Depurador | `gandr dap` falando DAP pela entrada e saída padrão; configuração `launch` com `program`, `entrada`, `stopOnEntry`, `args` e `cwd` |
| Executar | `gandr executar ARQUIVO` (também para `.alg`, `.por` e `.delegua`) |
| Passo a passo | `gandr executar --passo-a-passo ARQUIVO` |
| Testes | `gandr testar` na pasta do projeto, ou `gandr testar CAMINHO` |
| Explicar erro | `gandr explicar CÓDIGO` e `gandr explicar --todos` (linhas `CÓDIGO  título`) |
| Painel de memória | `gandr rastrear --json ARQUIVO`, imprimindo o rastro na saída padrão |
| Verificação do executável | `gandr --versão` |

O formato do JSON do rastro está documentado no `vscode/README.md` e no começo de `vscode/media/memoria.js`; o painel é tolerante a pequenas variações enquanto o formato definitivo não é fechado.

## Licença

A licença do Gandr ainda não foi escolhida. Até lá, nenhuma das duas partes deve ser publicada em registros públicos (npm, crates.io, Marketplace do VS Code ou Open VSX).
