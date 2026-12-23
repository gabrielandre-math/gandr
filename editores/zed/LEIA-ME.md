# Extensão do Gandr para o Zed

Realce, recuo, estrutura do arquivo, pares de delimitadores e objetos de texto
pela gramática tree-sitter do Gandr; servidor de linguagem (`gandr lsp`);
depurador (`gandr dap`); botões de executar o programa e rodar cada teste.

## Estrutura

```
zed/
├── extension.toml                 manifesto: gramática, servidor de linguagem e depurador
├── Cargo.toml                     parte em Rust (fora do workspace do Gandr)
├── src/lib.rs                     acha o executável e monta os comandos lsp e dap
├── debug_adapter_schemas/gandr.json   campos da configuração de depuração
└── languages/gandr/
    ├── config.toml                nome, extensão .gandr, comentários, pares
    ├── highlights.scm             gerado (nomes de captura do Zed, ordem invertida)
    ├── injections.scm             gerado
    ├── textobjects.scm            gerado (.around e .inside)
    ├── brackets.scm, indents.scm, outline.scm, runnables.scm   escritos à mão
    └── tasks.json                 tarefas dos botões de executar e testar
```

Os arquivos marcados como gerados saem de `editores/tree-sitter-gandr/queries/`
por `node editores/gerar-consultas.js`. Não os edite aqui.

A parte em Rust depende da crate `zed_extension_api` (0.7), que é dependência
da extensão, não do Gandr: o `Cargo.toml` tem uma tabela `[workspace]` própria,
então o `cargo` do repositório não a enxerga, e o `Cargo.lock` e a pasta
`target/` ficam fora do controle de versão. O Gandr continua sem dependências
externas.

## Instalar para desenvolvimento

1. Tenha o executável `gandr` no `PATH`, ou indique o caminho no
   `settings.json` do Zed (veja abaixo).
2. Tenha o Rust instalado pelo `rustup` (o Zed compila a extensão para
   WebAssembly e instala o alvo que precisar).
3. Em `extension.toml`, a seção `[grammars.gandr]` aponta para o repositório e
   um commit publicado. Para testar uma gramática que ainda não foi publicada,
   troque temporariamente por um clone local:

   ```toml
   [grammars.gandr]
   repository = "file:///caminho/do/gandr"
   rev = "<commit local que tem a gramática>"
   path = "editores/tree-sitter-gandr"
   ```

4. No Zed: paleta de comandos, **zed: install dev extension**, e escolha a
   pasta `editores/zed`.

## Configurar

No `settings.json` do Zed (tudo opcional):

```json
{
  "lsp": {
    "gandr": {
      "binary": { "path": "/caminho/do/gandr" },
      "initialization_options": { "nivel": "algoritmos1", "dicas": { "ativas": true } }
    }
  },
  "languages": {
    "Gandr": { "tab_size": 4, "format_on_save": "on" }
  }
}
```

`binary.arguments`, se dado, substitui o `["lsp"]` padrão.

## Depurar

A extensão registra o adaptador `gandr`. O painel de depuração oferece
"novo cenário" a partir do arquivo atual; para cenários fixos, crie
`.zed/debug.json` no projeto:

```json
[
  {
    "label": "Gandr: depurar arquivo atual",
    "adapter": "gandr",
    "request": "launch",
    "program": "$ZED_FILE",
    "entrada": "5\n7",
    "stopOnEntry": false
  }
]
```

Os campos aceitos (`program`, `entrada`, `arquivoEntrada`, `stopOnEntry`,
`semente`, `nivel`, `args`, `cwd`, `noDebug`) estão em
`debug_adapter_schemas/gandr.json`.

## Executar e testar

Na margem aparecem botões de executar: na primeira linha do arquivo
(`gandr executar` e `gandr executar --passo-a-passo`) e em cada teste, tanto
nas funções marcadas com `@teste` quanto em `teste("nome", funcao() { ... })`
(`gandr testar ARQUIVO --filtro NOME`). A tarefa "gandr testar (projeto)" roda
todos os testes da pasta do projeto.

## Conferir sem o Zed

```sh
cd editores/zed
cargo check          # baixa a zed_extension_api do crates.io
cargo clippy -- -D warnings
```

## Publicar (não feito)

As extensões do Zed são publicadas por pull request ao repositório
`zed-industries/extensions`. O registro exige uma licença aceita:
confira se a MPL 2.0 está na lista dele. Quando o `rev` do `extension.toml` apontar para um commit
publicado, o dono do projeto roda:

```sh
git clone https://github.com/zed-industries/extensions
cd extensions
git submodule add https://github.com/gabrielandre-math/gandr.git extensions/gandr
```

e acrescenta ao `extensions.toml`:

```toml
[gandr]
submodule = "extensions/gandr"
path = "editores/zed"
version = "0.1.0"
```

depois `pnpm sort-extensions`, commit e pull request. Nada disso foi enviado.
