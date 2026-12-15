# Gandr no Sublime Text

Realce (a mesma gramática TextMate da extensão do VS Code), comentários,
recuo, lista de símbolos, sistema de construção e, com o pacote
[LSP](https://packagecontrol.io/packages/LSP), o servidor de linguagem
`gandr lsp`.

| Arquivo | Uso |
|---|---|
| `Gandr.tmLanguage` | realce de `.gandr` (gerado por `node editores/gerar-consultas.js` a partir de `editores/vscode/syntaxes/gandr.tmLanguage.json`; não edite aqui) |
| `Comentarios.tmPreferences` | `Ctrl+/` comenta com `//`, `Ctrl+Shift+/` com `/* */` |
| `Recuo.tmPreferences` | recuo depois de `{`, `(`, `[` e `caso ...:` |
| `Simbolos.tmPreferences` | funções e tipos em **Ir para símbolo** (`Ctrl+R`) |
| `Gandr.sublime-build` | `Ctrl+B` executa o arquivo (`gandr executar`); variantes Testar, Testar o projeto e Verificar; os erros (`--> arquivo:linha:coluna`) são clicáveis |

## Instalar

Copie (ou ligue) esta pasta para a pasta de pacotes do Sublime Text, com o
nome `Gandr`:

```sh
# Linux
ln -s "$PWD/editores/sublime" ~/.config/sublime-text/Packages/Gandr
# macOS
ln -s "$PWD/editores/sublime" ~/Library/Application\ Support/Sublime\ Text/Packages/Gandr
```

No Windows, a pasta fica em `%APPDATA%\Sublime Text\Packages\Gandr`
(**Preferences > Browse Packages...** abre o lugar certo).

O sistema de construção roda o programa no painel de saída, que não aceita
digitação: para programas que usam `leia()`, rode no terminal ou passe
`--entrada arquivo.txt` (crie uma variante própria em
**Tools > Build System > New Build System...**).

## Servidor de linguagem

Instale o pacote **LSP** pelo Package Control e acrescente em
**Preferences > Package Settings > LSP > Settings**:

```json
{
  "clients": {
    "gandr": {
      "enabled": true,
      "command": ["gandr", "lsp"],
      "selector": "source.gandr",
      "initializationOptions": { "nivel": "", "dicas": { "ativas": true } }
    }
  }
}
```

Diagnósticos, autocompletar, ir para a definição, referências, renomear,
formatação, dicas no texto e ações rápidas passam a funcionar nos arquivos
`.gandr`.

O depurador (`gandr dap`) não tem um cliente pronto no Sublime Text: o pacote
Debugger só aceita adaptadores registrados por código Python. Use o VS Code,
o Neovim, o Helix, o Zed ou uma IDE da JetBrains para depurar.

## Publicar (não feito)

O Package Control lista pacotes que ficam num repositório próprio, com tags de
versão. Quando o projeto tiver licença, o dono do projeto pode criar o
repositório `gandr-sublime` com o conteúdo desta pasta, marcar a versão
(`git tag 0.1.0`) e abrir um pull request ao `wbond/package_control_channel`
acrescentando a entrada em `repository/g.json`:

```json
{
  "name": "Gandr",
  "details": "https://github.com/gabrielandre-math/gandr-sublime",
  "labels": ["language syntax", "build system"],
  "releases": [{ "sublime_text": ">=3092", "tags": true }]
}
```

Nada disso foi enviado.
