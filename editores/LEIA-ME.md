# Integrações com editores

Esta pasta reúne o suporte do Gandr fora do compilador. O servidor de
linguagem, o adaptador de depuração e o rastreamento (`gandr lsp`, `gandr dap`,
`gandr rastrear`) ficam no executável `gandr`, escrito em Rust nos `crates/` do
repositório; os pacotes daqui só ligam cada editor a ele e trazem o realce.

## Editores

| Editor | Pasta | Realce | Servidor de linguagem | Depurador | Executar e testar | Instalação |
|---|---|---|---|---|---|---|
| VS Code (e VSCodium, Cursor) | [`vscode/`](vscode/) | TextMate | sim | sim | comandos, lentes, tarefas | [abaixo](#vscode) |
| Neovim 0.10+ | [`neovim/`](neovim/) | tree-sitter | `vim.lsp.config` ou nvim-lspconfig | nvim-dap | `:GandrExecutar`, `:GandrTestar` | [`neovim/doc/gandr.txt`](neovim/doc/gandr.txt) |
| Helix | [`helix/`](helix/) | tree-sitter | sim | sim (modelos) | (terminal) | [`helix/LEIA-ME.md`](helix/LEIA-ME.md) |
| Zed | [`zed/`](zed/) | tree-sitter | sim (extensão em Rust) | sim | botões na margem e tarefas | [`zed/LEIA-ME.md`](zed/LEIA-ME.md) |
| IntelliJ IDEA, PyCharm e demais IDEs da JetBrains | [`jetbrains/`](jetbrains/) | TextMate (a gramática do VS Code) | LSP4IJ | LSP4IJ (configuração genérica de DAP) | configuração de execução | [`jetbrains/LEIA-ME.md`](jetbrains/LEIA-ME.md) |
| Sublime Text | [`sublime/`](sublime/) | TextMate (a gramática do VS Code) | pacote LSP | não | sistema de construção | [`sublime/LEIA-ME.md`](sublime/LEIA-ME.md) |
| Emacs 27+ | [`emacs/`](emacs/) | expressões regulares ou tree-sitter (29+) | eglot | dape | `C-c C-c`, `C-c C-t` | [`emacs/LEIA-ME.md`](emacs/LEIA-ME.md) |
| GitHub | [`../docs/linguist.md`](../docs/linguist.md) | (Linguist) | | | | o que seria enviado ao Linguist |

Todos precisam do executável `gandr` no `PATH` (ou do caminho nas opções de
cada pacote) para o servidor de linguagem, o depurador e os comandos. Os
arquivos de dialetos (`.alg`, `.por`, `.delegua`) também vão para o servidor de
linguagem no VS Code, Neovim, Helix, JetBrains e Emacs (com realce no VS Code,
JetBrains e Sublime Text). Os dialetos novos (`.pitu`, `.poti`, `.calango`,
`.mapler`, `.ipt`, `.birl`, `.prisma`, `.tenda`, `.guarani`) rodam e se
traduzem pelo `gandr`, mas nenhum pacote os associa ao Gandr: o editor os trata
como texto.

### Fontes únicas

Para não haver cópias que se desencontram:

- A gramática tree-sitter e as consultas ficam em `tree-sitter-gandr/`. As
  cópias por editor (Neovim, Helix, Zed), que diferem na ordem dos padrões e
  nos nomes das capturas, e a gramática do Sublime Text são geradas por:

  ```sh
  node editores/gerar-consultas.js             # escreve as cópias
  node editores/gerar-consultas.js --conferir  # falha se alguma estiver velha
  ```

  Rode depois de mudar `tree-sitter-gandr/queries/` ou
  `vscode/syntaxes/gandr.tmLanguage.json`, e inclua as cópias no commit.
- A gramática TextMate fica em `vscode/syntaxes/`. O plugin da JetBrains a
  copia na hora de construir; o Sublime Text usa a cópia gerada acima.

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
├── queries/            highlights, locals, indents, folds, injections, textobjects e tags (.scm)
├── test/corpus/        testes da gramática (entrada e árvore esperada)
├── test/conformidade.js  analisa conformidade/ e exemplos/ e confere os erros esperados
├── tree-sitter.json    configuração no formato atual do tree-sitter
└── package.json
```

A gramática cobre a linguagem inteira da especificação (`docs/especificacao.md`) e do parser em `crates/gandr_sintaxe`: diretivas `#nível` (inclusive níveis do professor com hífen), `#paradigma`, `#dicas` e `#formas`, declarações de variáveis e constantes (inclusive múltiplas e com desestruturação), funções, funções de seta (`x => x * 2`, `(a: inteiro, b) => a + b`), funções anônimas, classes, interfaces, mesclas, registros, enumerações com variantes e métodos, extensões, genéricos, decoradores, acessores `obter`/`definir`, sobrecarga de operadores (incluindo `[]`, `[]=` e `chamar`), blocos `privado { }`, importação e exportação, módulos (`módulo nome`, `importar(...)` dinâmico), apelidos de tipo (`tipo Par = (inteiro, inteiro)`), `substituir`, todas as instruções (`se`, `enquanto`, `fazer`, `repita`, `para`, `para cada`, `para` no estilo C, `escolha` com casamento de padrões, `se var` e `enquanto var` com padrão, `tente`, `tendo`, laços rotulados, laço como valor com `senão`, `sustar`, `continua`, `asserção`, `falhar`, `contar operações`) e as expressões com a precedência da seção 2.5 (comparações encadeadas, `em`, `não em`, `contém`, `é`, `tipo de`, `??`, `?:`, `?.`, `!`, intervalos com `passo`, fatias `v[1:3]`, compreensões de vetor, dicionário e conjunto, `medir { }`, ternário e `se` como valor). Padrões de desestruturação e de `caso`: tuplas, vetores com `...resto`, registros, construtores (`Círculo(r)`), tipos (`inteiro n`), intervalos, alternativas com `|` e guardas `se`. Regex literal `r/.../i`, com o padrão injetado como `regex`. Textos aceitam interpolação `${expressão}` com formato (`${x:.2}`), sequências de escape, textos de três aspas, texto cru `c"..."` e caracteres entre crases. Comentários `//` e `/* */` aninhados.

Palavras reservadas com variantes sem acento ou no infinitivo (`função`/`funcao`, `senão`/`senao`, `retorna`/`retornar`, `faça`/`faca`/`fazer`...) viram o mesmo nó, com o nome da forma canônica, e palavras contextuais (`de`, `cada`, `passo`, `tipo`, `obter`, `definir`, `final`...) continuam valendo como nomes fora do seu contexto, como no compilador.

Os nomes dos nós e dos campos estão em português (`declaracao_funcao`, `instrucao_se`, `expressao_binaria`, campos `nome`, `condicao`, `consequencia`, `alternativa`...). As consultas usam os nomes de captura usuais do Neovim e do Helix (`@keyword.conditional`, `@function.call`, `@variable.member`...).

### Gerar o analisador

É preciso o Node.js e um compilador C. Dentro de `tree-sitter-gandr/`:

```sh
npm install           # instala o tree-sitter-cli (versão 0.27)
npx tree-sitter generate
```

ou, com os atalhos do `package.json`: `npm run gerar`.

O `src/parser.c` gerado fica no repositório, como é costume entre gramáticas tree-sitter: assim editores e ferramentas usam a gramática sem precisar do `tree-sitter-cli`. Ele é grande (cerca de 10,5 MB, 340 mil linhas) porque a linguagem tem muitas palavras reservadas e variantes; o `.gitattributes` o marca como gerado para não poluir diferenças e estatísticas. Sempre que mudar o `grammar.js` ou o `src/scanner.c`, gere de novo e inclua os arquivos de `src/` no mesmo commit.

### Testar

```sh
npx tree-sitter test                       # testes de test/corpus (npm run testar)
npx tree-sitter parse ../../exemplos/ola.gandr
npx tree-sitter parse -q -s '../../conformidade/**/*.gandr' '../../exemplos/**/*.gandr'
```

O último comando (`npm run analisar-tudo`, em shells com aspas simples) analisa todos os programas de `conformidade/` e `exemplos/` e mostra quantos saem sem nós `ERROR`.

Para conferir todos os programas de uma vez, com a lista dos que têm erro de sintaxe proposital:

```sh
node test/conformidade.js             # npm run conformidade
node test/conformidade.js --gramatica # sem o tree-sitter-cli: só confere o grammar.js
```

Situação atual:

- `tree-sitter test`: 62 de 62 casos passam (o 62º é o bloco `externo`).
- `test/conformidade.js`: 749 de 760 programas de `conformidade/` e `exemplos/` sem erro. Os 11 restantes são programas com erro de sintaxe proposital, que o próprio compilador também rejeita (`078_atribuicao_em_condicao`, `079_bloco_nao_fechado`, `080_texto_nao_fechado`, `operador_invalido`, `palavras_estrangeiras_sintaxe`, `tendo_sem_como`, `acento_solto`, `desestruturacao_resto`, `inteiro_grande_fracao`, `regex_mal_escrito` e `externo_sintaxe`); os programas dos dialetos não são `.gandr` e ficam de fora; o script falha se um deles passar a ser aceito ou se outro programa ganhar erro.
- `externo` é palavra reservada só antes de um texto (`externo "m" { ... }`); como nome de variável ou rótulo continua valendo, igual no compilador.
- Limitação conhecida: depois de `sustar`, um nome sozinho é lido como o valor do laço (`sustar total`), não como rótulo; `sustar externo (a, b)` vira chamada. O compilador decide pelo contexto, a gramática não tem como.

Ao mudar a gramática, rode as verificações. Para atualizar as árvores esperadas do corpus depois de conferir que estão certas, use `npx tree-sitter test --update`.

### Consultas

| Arquivo | Uso |
|---|---|
| `queries/highlights.scm` | realce; padrões específicos primeiro (vale o primeiro que casa, como no tree-sitter e no Helix) |
| `queries/locals.scm` | escopos, definições e referências |
| `queries/indents.scm` | recuo (capturas `@indent.begin`, `@indent.end`, `@indent.branch`) |
| `queries/folds.scm` | dobras |
| `queries/injections.scm` | comentários (`jsdoc` para `/** */`, `comment` para os demais) e o padrão das regex literais (`regex`) |
| `queries/textobjects.scm` | objetos de texto: função, classe, parâmetro, laço, condição, chamada, bloco, atribuição, retorno, comentário e teste (`.outer`/`.inner`) |
| `queries/tags.scm` | definições e referências no formato do `tree-sitter tags` (navegação por símbolos) |

Para conferir uma consulta contra um arquivo: `npx tree-sitter query queries/highlights.scm ../../exemplos/ola.gandr`.

### Usar nos editores

O Neovim, o Helix e o Zed usam esta gramática pelos pacotes de `neovim/`, `helix/` e `zed/`, que já trazem as consultas no formato de cada um. O Emacs 29 a usa pelo `gandr-ts-mode` (`emacs/`).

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

### Outros editores

Os pacotes de `neovim/`, `helix/`, `zed/`, `jetbrains/`, `sublime/` e `emacs/` já ligam o servidor de linguagem e, onde o editor tem cliente de DAP, o depurador; veja a [tabela no começo](#editores). Para um editor sem pacote, basta configurar o comando `gandr lsp` (e `gandr dap`) com as opções acima; a raiz do projeto é a pasta com `pacote.toml`.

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

## Publicação

Nada destes pacotes foi publicado. A extensão do Zed (`zed/extension.toml`) e o `helix/languages.toml` apontam a gramática por um commit (`rev`): antes de instalar ou publicar, troque pelo commit do ramo principal que tem a gramática atual (com o bloco `externo`). A licença do Gandr ainda não foi escolhida, e todos os registros abaixo exigem uma; cada pacote também está marcado para não ser publicado por engano (`"private": true` no VS Code e no tree-sitter-gandr, `publish = false` na extensão do Zed). Quando o dono do projeto decidir publicar, os comandos são:

| Pacote | Onde | Comando (não rodado) |
|---|---|---|
| VS Code | Marketplace do VS Code | em `vscode/`, tirar `"private": true` e o `--skip-license` e rodar `npx @vscode/vsce publish` (com um token do Azure DevOps em `VSCE_PAT`) |
| VS Code | Open VSX (VSCodium, Cursor) | em `vscode/`, `npx ovsx publish gandr-0.1.0.vsix -p <token>` |
| tree-sitter-gandr | npm | em `tree-sitter-gandr/`, tirar `"private": true` e rodar `npm publish` (o campo `files` do `package.json` já limita o que vai) |
| tree-sitter-gandr | crates.io | exigiria um `Cargo.toml` com as ligações em Rust (`tree-sitter init` gera); fora do workspace do Gandr |
| Zed | registro de extensões do Zed | pull request ao `zed-industries/extensions` com o submódulo e a entrada em `extensions.toml` ([`zed/LEIA-ME.md`](zed/LEIA-ME.md#publicar-não-feito)) |
| JetBrains | Marketplace da JetBrains | em `jetbrains/`, `GANDR_JETBRAINS_TOKEN=<token> gradle publishPlugin` (a primeira versão pelo site) |
| Neovim | (sem registro central) | os gerenciadores instalam do GitHub; nada a enviar |
| Helix | repositório do Helix | pull request com a entrada de `languages.toml` e as consultas ([`helix/LEIA-ME.md`](helix/LEIA-ME.md)) |
| Sublime Text | Package Control | repositório próprio com tags e pull request ao `wbond/package_control_channel` ([`sublime/LEIA-ME.md`](sublime/LEIA-ME.md)) |
| Emacs | MELPA | pull request ao `melpa/melpa` com a receita `gandr-mode` ([`emacs/LEIA-ME.md`](emacs/LEIA-ME.md)) |
| GitHub | Linguist | pull request ao `github-linguist/linguist` ([`../docs/linguist.md`](../docs/linguist.md)) |

## Licença

A licença do Gandr ainda não foi escolhida. Até lá, nenhum destes pacotes deve ser publicado em registros públicos.
