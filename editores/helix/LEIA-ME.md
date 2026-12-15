# Gandr no Helix

Realce, recuo e objetos de texto pela gramática tree-sitter do Gandr,
servidor de linguagem (`gandr lsp`) e depurador (`gandr dap`).

## Instalar

1. Tenha o executável `gandr` no `PATH` (`gandr --versão` deve responder).
2. Junte o conteúdo de [`languages.toml`](languages.toml) ao seu
   `~/.config/helix/languages.toml` (ou ao `.helix/languages.toml` do projeto).
   Na seção `[[grammar]]`, ponha em `rev` o commit do repositório que você quer
   usar, ou troque a fonte por um clone local
   (`source = { path = "/caminho/do/gandr/editores/tree-sitter-gandr" }`).
3. Copie as consultas:

   ```sh
   mkdir -p ~/.config/helix/runtime/queries
   cp -r editores/helix/runtime/queries/gandr ~/.config/helix/runtime/queries/
   ```

4. Baixe e compile a gramática e confira:

   ```sh
   hx --grammar fetch
   hx --grammar build
   hx --health gandr
   ```

   O `hx --health gandr` deve mostrar o servidor de linguagem, o depurador e
   as consultas de realce, recuo e objetos de texto.

## O que vem

| Arquivo | Uso |
|---|---|
| `languages.toml` | linguagem `gandr` (`.gandr`), servidor de linguagem, depurador com três modelos (depurar, depurar com um arquivo de entrada, parar na primeira linha) e os dialetos `.alg`, `.por` e `.delegua` só com o servidor de linguagem |
| `runtime/queries/gandr/highlights.scm` | realce, com os nomes de captura do Helix (`@keyword.control.conditional`, `@variable.other.member`, `@constant.numeric.integer`...) |
| `runtime/queries/gandr/locals.scm` | escopos, definições e referências |
| `runtime/queries/gandr/injections.scm` | comentários e o padrão das expressões regulares (`r/.../`) |
| `runtime/queries/gandr/textobjects.scm` | `maf` e `mif` (função), `mat` e `mit` (classe), `maa` (parâmetro), `mac` (comentário), `maT` (teste), `]f` e `[f` (próxima e anterior função) |
| `runtime/queries/gandr/indents.scm` | recuo (escrito à mão, com `@indent` e `@outdent`) |

Os arquivos `highlights.scm`, `locals.scm`, `injections.scm` e
`textobjects.scm` são gerados a partir de `editores/tree-sitter-gandr/queries/`
por `node editores/gerar-consultas.js`. Não os edite aqui.

## Depurar

`<espaço> g` abre o menu de depuração; `<espaço> g l` escolhe um modelo e
inicia. Os pontos de parada ficam em `<espaço> g b`. A entrada do programa (as
linhas que `leia()` lê) vem de um arquivo, no modelo "depurar com entrada",
porque o Helix não tem onde digitar a entrada durante a depuração.

## Para entrar no Helix

Para a linguagem vir no próprio Helix, sem configuração, o caminho é um pull
request ao repositório do Helix com a entrada de `languages.toml`, as consultas
em `runtime/queries/gandr/` e a linha da tabela `book/src/generated/lang-support.md`
(gerada por `cargo xtask docgen`). Nada disso foi enviado.
