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
├── lib/trechos.js                   trechos prontos por nível (e lib/trechos.teste.js)
├── media/                           ícones, CSS e o script do painel de memória
├── syntaxes/                        gramáticas TextMate (gandr, visualg, portugol, delegua)
├── snippets/<nível>.json            trechos em português, um arquivo por nível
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
| Depurador | `gandr dap` falando DAP pela entrada e saída padrão; configuração `launch` com `program`, `entrada` (texto), `arquivoEntrada`, `stopOnEntry`, `nivel`, `args` e `cwd` |
| Executar | `gandr executar ARQUIVO` (também para `.alg`, `.por` e `.delegua`) |
| Passo a passo | `gandr executar --passo-a-passo ARQUIVO` |
| Testes | `gandr testar` na pasta do projeto, ou `gandr testar CAMINHO` |
| Explicar erro | `gandr explicar CÓDIGO` e `gandr explicar --todos` (linhas `CÓDIGO  título`) |
| Painel de memória | `gandr rastrear --json ARQUIVO`, imprimindo o rastro na saída padrão |
| Verificação do executável | `gandr --versão` |

O formato do JSON do rastro está documentado no `vscode/README.md` e no começo de `vscode/media/memoria.js`; o painel também aceita pequenas variações.

## Servidor de linguagem e depurador (outros editores)

O servidor de linguagem (`gandr lsp`) e o depurador (`gandr dap`) são comandos do próprio executável `gandr`, escritos em Rust só com a biblioteca padrão (`crates/gandr_cli/src/lsp.rs`, `crates/gandr_cli/src/lsp/` e `crates/gandr_cli/src/dap.rs`). Os dois falam pela entrada e saída padrão, com mensagens no formato `Content-Length`, e servem a qualquer editor que fale LSP e DAP, não só ao VS Code.

### O que o servidor de linguagem faz

| Recurso | Método LSP |
|---|---|
| Diagnósticos (erros, avisos e dicas D0xxx) com código, explicação, sugestão e link; posições em UTF-16, certas com acentos | `textDocument/publishDiagnostics` |
| Erros dentro de um arquivo importado aparecem no `importar` que o traz, com a localização exata ao lado | `relatedInformation` |
| Arquivos `.alg`, `.por` e `.delegua`: diagnósticos da tradução e do código traduzido, na linha original | idem |
| Tipo de uma variável, assinatura e descrição de funções e métodos da biblioteca, declaração e comentário de documentação dos nomes do programa | `textDocument/hover` |
| Ir para a definição (variáveis, funções, classes, métodos, campos, variantes), inclusive em outro arquivo do projeto | `textDocument/definition` |
| Referências e renomear | `textDocument/references`, `textDocument/prepareRename`, `textDocument/rename` |
| Autocompletar: palavras reservadas, biblioteca com assinatura, nomes visíveis, membros depois do ponto pelo tipo do receptor, funções de módulos, módulos e arquivos depois de `importar ... de` | `textDocument/completion` |
| Ajuda de assinatura | `textDocument/signatureHelp` |
| Estrutura: funções, classes com métodos e campos, globais | `textDocument/documentSymbol` |
| Formatação com o formatador do Gandr | `textDocument/formatting` |
| Dobras | `textDocument/foldingRange` |
| Realce semântico | `textDocument/semanticTokens/full` |
| Correções rápidas tiradas das sugestões dos diagnósticos: nome parecido, `=` no lugar de `==`, real em vez de inteiro, `_` em variável sem uso, `var` em atribuição a nome novo, `isto.` em campo, `importar` do módulo que falta | `textDocument/codeAction` |
| Dicas no texto: tipo inferido das variáveis sem tipo escrito e nome do parâmetro antes de cada argumento posicional (funções do programa, da biblioteca e construtores) | `textDocument/inlayHint` |
| Lentes "Executar" e "Passo a passo" no topo do programa; em `*.teste.gandr`, "Rodar os testes do arquivo" e "Rodar teste" em cada teste (comandos `gandr.executar`, `gandr.executarPassoAPasso` e `gandr.testar`, este com o nome do teste como filtro) | `textDocument/codeLens` |
| Símbolos de todos os arquivos `.gandr` da pasta de trabalho (abertos ou não), com busca sem acentos e por letras em ordem | `workspace/symbol` |
| Renomear ou mover um arquivo ou pasta atualiza os `importar` que apontam para ele, e os imports relativos do próprio arquivo movido | `workspace/willRenameFiles` |

Sincronização: documento inteiro (`didOpen`, `didChange`, `didClose`, `didSave`). Opções em `initializationOptions` (ou na seção `gandr` de `workspace/didChangeConfiguration`):

```json
{ "nivel": "algoritmos1", "dicas": { "ativas": true }, "linkExplicacao": "https://exemplo/erros#{codigo}" }
```

`nivel` vale para arquivos sem a diretiva `#nível`; `dicas.ativas` falso esconde as dicas; `linkExplicacao` troca o endereço do link de cada diagnóstico (`{codigo}` vira o código em minúsculas, `{CODIGO}` em maiúsculas).

### O que o depurador faz

`launch` com `program` (obrigatório), `entrada` (o texto que `leia()` lê, uma linha por leitura), `arquivoEntrada` (um arquivo com essas linhas), `stopOnEntry`, `nivel`, `args`, `cwd` e `noDebug`. Pontos de parada por linha com condição, contagem de passagens e mensagens de registro; `continue`, `next`, `stepIn`, `stepOut`, `pause`; pilha de chamadas com função, arquivo e linha; escopos Locais e Globais; vetores, dicionários, conjuntos, tuplas e objetos expansíveis; `evaluate` de nomes visíveis e expressões simples sem chamadas de função; saída do programa em eventos `output`; erro de execução com a mensagem completa e parada com motivo `exception` (com `exceptionInfo`); o aviso de pausa da máquina virtual (o de `pausar()`) para com motivo `pause`; `terminated` e `exited` no fim.

Filtros de erro (`setExceptionBreakpoints`): "Erros não tratados" (`naoTratadas`, ligado por padrão) para no erro que encerraria o programa, no lugar onde ele aconteceu, com a pilha e as variáveis daquele momento; "Todos os erros" (`todas`) para também nos erros que um `tente ... pegue` vai tratar, antes de o `pegue` começar (`exceptionInfo` diz `breakMode` `always` para esses e `unhandled` para os outros). Sem nenhum filtro o programa roda até o fim e o erro só aparece no console.

Mudar variáveis (`setVariable`): locais e globais, com um valor simples (número, texto, caractere ou lógico) do mesmo tipo da variável; o valor pode ser uma expressão com as variáveis visíveis (`soma * 2`). Um inteiro serve para uma variável real. A mudança vale a partir da próxima instrução.

Voltar no tempo (`stepBack` e `reverseContinue`): o depurador grava a linha de cada passo e, para mostrar um passo antigo, reexecuta o programa do início com a mesma entrada, a mesma semente de números aleatórios (`semente` no `launch`, ou uma sorteada), os mesmos argumentos e as mesmas variáveis mudadas, guardando os retratos de uma janela de passos em volta. `reverseContinue` volta até o ponto de parada anterior (sem olhar condição nem contagem) ou até o começo. Vendo o passado, `next`, `stepIn`, `stepOut` e `continue` andam pelos passos gravados; ao chegar no presente o programa segue de verdade. No passado as variáveis só podem ser vistas, não mudadas. O relógio (`tempo.milissegundos`) não é repetido.

### Neovim

Servidor de linguagem (Neovim 0.11 ou mais novo, sem plugins):

```lua
vim.filetype.add({ extension = { gandr = 'gandr', alg = 'visualg', por = 'portugol', delegua = 'delegua' } })

vim.lsp.config('gandr', {
  cmd = { 'gandr', 'lsp' },
  filetypes = { 'gandr', 'visualg', 'portugol', 'delegua' },
  root_markers = { 'gandr.toml', '.git' },
  init_options = { nivel = '', dicas = { ativas = true } },
})
vim.lsp.enable('gandr')
```

Em versões anteriores, o mesmo com `vim.lsp.start({ name = 'gandr', cmd = { 'gandr', 'lsp' }, root_dir = vim.fs.root(0, { '.git' }) })` num `autocmd` de `FileType gandr`.

Depurador, com o nvim-dap:

```lua
local dap = require('dap')
dap.adapters.gandr = { type = 'executable', command = 'gandr', args = { 'dap' } }
dap.configurations.gandr = {
  {
    type = 'gandr',
    request = 'launch',
    name = 'Depurar arquivo atual',
    program = '${file}',
    entrada = '',           -- por exemplo '5\n7'
    stopOnEntry = false,
  },
}
```

### Helix

No `languages.toml` (em `~/.config/helix/` ou na pasta `.helix/` do projeto):

```toml
[language-server.gandr]
command = "gandr"
args = ["lsp"]
config = { nivel = "", dicas = { ativas = true } }

[[language]]
name = "gandr"
scope = "source.gandr"
file-types = ["gandr"]
roots = ["gandr.toml", ".git"]
comment-token = "//"
block-comment-tokens = { start = "/*", end = "*/" }
indent = { tab-width = 4, unit = "    " }
language-servers = ["gandr"]

[language.debugger]
name = "gandr"
transport = "stdio"
command = "gandr"
args = ["dap"]

[[language.debugger.templates]]
name = "depurar"
request = "launch"
completion = [{ name = "arquivo", completion = "filename", default = "." }]
args = { program = "{0}", entrada = "" }
```

O realce vem da gramática tree-sitter (veja a seção acima). No Helix, `config` vai para o servidor como `initializationOptions`.

### Zed

No `settings.json` do Zed, depois de instalar uma extensão que registre a linguagem Gandr (com a gramática tree-sitter desta pasta), aponte o servidor para o executável:

```json
{
  "lsp": {
    "gandr": {
      "binary": { "path": "gandr", "arguments": ["lsp"] },
      "initialization_options": { "nivel": "", "dicas": { "ativas": true } }
    }
  },
  "languages": {
    "Gandr": { "language_servers": ["gandr"], "tab_size": 4 }
  }
}
```

Para depurar no Zed, um `.zed/debug.json` no projeto:

```json
[
  {
    "label": "Gandr: depurar arquivo atual",
    "adapter": "gandr",
    "request": "launch",
    "program": "$ZED_FILE",
    "entrada": "",
    "stopOnEntry": false
  }
]
```

O Zed só conhece adaptadores registrados por extensões; a extensão da linguagem precisa declarar o adaptador `gandr` com o comando `gandr dap`.

### Testar à mão

Os dois comandos podem ser exercitados sem editor, mandando mensagens pela entrada padrão. Por exemplo, com Python:

```python
import json, subprocess
p = subprocess.Popen(["gandr", "lsp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
def enviar(m):
    b = json.dumps(m).encode()
    p.stdin.write(b"Content-Length: %d\r\n\r\n" % len(b) + b); p.stdin.flush()
enviar({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"capabilities": {}}})
print(p.stdout.readline(), p.stdout.readline(), p.stdout.read(800))
```

Os testes automáticos estão em `crates/gandr_cli/tests/lsp.rs` (o servidor no mesmo processo, conversando por mensagens) e `crates/gandr_cli/tests/dap.rs` (o executável `gandr dap` num processo filho, como um editor faria).

### Limitações conhecidas

- Referências e renomear valem para os arquivos alcançados pelos `importar` do arquivo aberto; um arquivo que importa o atual, mas não é importado por ele, não entra. Apelidos (`importar { a como b }`), argumentos nomeados e métodos sobrescritos em subclasses não são renomeados juntos.
- O autocompletar depois do ponto depende de o restante do arquivo ser analisável; num arquivo com erro de sintaxe grave ele usa o tipo declarado da variável.
- O depurador não lê a entrada pelo console de depuração: as linhas de `leia()` vêm de `entrada` e `arquivoEntrada`.
- Num ponto de parada numa linha que é um laço inteiro (`enquanto x < 3 { x += 1 }`), o depurador para uma vez por entrada na linha, não a cada volta.
- Num programa muito longo, os retratos da memória são espaçados para não deixar a execução lenta; se um erro acontecer nessa fase, as variáveis mostradas podem ser de alguns passos antes (o console avisa).
- A função `pausar()` ainda não está ligada à máquina virtual nesta versão; o depurador já trata o aviso dela (`Observador::pausa`) e vai parar ali quando ela estiver.
- Num arquivo de dialeto, o depurador roda o código traduzido; linhas geradas pelo tradutor aparecem na linha 1 do arquivo original. Os erros mostram a linha e o texto do arquivo original, com a linha traduzida numa nota quando ela difere.

## Licença

A licença do Gandr ainda não foi escolhida. Até lá, nenhuma das duas partes deve ser publicada em registros públicos (npm, crates.io, Marketplace do VS Code ou Open VSX).
