# Plugin do Gandr para as IDEs da JetBrains

Funciona no IntelliJ IDEA, PyCharm, WebStorm, CLion, GoLand, RustRover e nas
outras IDEs da plataforma IntelliJ, a partir da versão 2024.3.

| Recurso | Como |
|---|---|
| Realce de `.gandr`, `.alg`, `.por` e `.delegua` | gramáticas TextMate da extensão do VS Code (`editores/vscode/syntaxes`), entregues ao plugin TextMate da IDE |
| Ícone dos arquivos `.gandr` | `src/main/resources/icons/`, desenhado a partir de `assets/marca.png` (claro e escuro, 16 e 32 pixels) |
| Servidor de linguagem | `gandr lsp` pelo [LSP4IJ](https://github.com/redhat-developer/lsp4ij): diagnósticos, autocompletar, ir para a definição, referências, renomear, formatação, dicas no texto, lentes e realce semântico |
| Configuração de execução | tipo **Gandr** em Executar > Editar configurações: executar, executar passo a passo ou testar; o menu de contexto de um arquivo `.gandr` cria a configuração (testar, para `*.teste.gandr`) |
| Configurações | Configurações > Ferramentas > Gandr: caminho do executável e nível para arquivos sem `#nivel` |

## Estrutura

```
jetbrains/
├── build.gradle.kts         plugin IntelliJ Platform Gradle 2.x; monta o pacote TextMate
├── settings.gradle.kts
├── gradle.properties        versões da plataforma, faixa de builds aceitas, versão do LSP4IJ
├── textmate/package.json    manifesto do pacote TextMate (as gramáticas vêm de ../vscode)
└── src/main/
    ├── java/gandr/intellij/  pacote TextMate, ícone, servidor de linguagem, execução, configurações
    └── resources/
        ├── META-INF/plugin.xml, pluginIcon.svg, pluginIcon_dark.svg
        └── icons/gandr.png (e @2x, _dark)
```

O pacote TextMate não é copiado para o repositório: a tarefa `pacoteTextMate`
do Gradle junta `textmate/package.json` com `../vscode/syntaxes/*.tmLanguage.json`
e `../vscode/language-configuration*.json` e põe o resultado dentro do `.jar`.
Ao iniciar, o plugin copia o pacote para a pasta de sistema da IDE, de onde o
TextMate o lê.

### Por que não há um tipo de arquivo próprio

O realce TextMate da plataforma só vale para arquivos do tipo de arquivo do
TextMate. Um `LanguageFileType` próprio para `.gandr` tiraria o realce (e
exigiria um analisador léxico escrito em Java). Por isso o tipo de arquivo de
`.gandr` é o que o pacote TextMate registra, com o nome Gandr, e o plugin
acrescenta o ícone (`FileIconProvider`), o servidor de linguagem (associado
por padrão de nome de arquivo, `*.gandr`) e a configuração de execução. Se um
dia o plugin ganhar um analisador próprio (por exemplo, gerando um lexer a
partir da gramática tree-sitter), aí vale trocar por um tipo de arquivo
próprio.

## Construir

É preciso o JDK 21 e o Gradle 8 (ou o wrapper, que pode ser gerado com
`gradle wrapper --gradle-version 8.14.3`). Dentro de `editores/jetbrains/`:

```sh
gradle buildPlugin      # build/distributions/gandr-jetbrains-0.1.0.zip
gradle runIde           # IDE de teste com o plugin
gradle verifyPlugin     # compatibilidade com as IDEs recomendadas
```

A primeira construção baixa a plataforma IntelliJ (cerca de 1 GB) e o LSP4IJ
do Marketplace. Para mudar a versão da plataforma ou do LSP4IJ, edite
`gradle.properties`.

Nesta máquina a construção não foi feita: o Maven Central recusou as
requisições do Gradle (código 429) ao resolver o próprio plugin IntelliJ
Platform. O código usa só APIs públicas da plataforma e do LSP4IJ, mas ainda
não passou por `gradle buildPlugin` e `gradle verifyPlugin`; rode os dois antes
de distribuir.

## Instalar

Configurações > Plugins > ícone de engrenagem > **Instalar plugin do disco...**
e escolha o `.zip` de `build/distributions/`. A IDE pede para instalar o LSP4IJ
do Marketplace, se ainda não estiver instalado. Depois, confira em
Configurações > Ferramentas > Gandr o caminho do executável.

## Depurar

O LSP4IJ traz um tipo de configuração genérico, **Debug Adapter Protocol**,
que serve ao depurador do Gandr sem código a mais:

1. Executar > Editar configurações > + > **Debug Adapter Protocol**.
2. Aba **Server**: comando `gandr dap`.
3. Aba **Mappings**: padrão de arquivo `*.gandr` (e `*.alg`, `*.por`,
   `*.delegua`, se quiser).
4. Aba **Configuration**: arquivo de trabalho `$FilePath$`, modo `launch`, e os
   parâmetros:

   ```json
   {
     "type": "gandr",
     "request": "launch",
     "program": "${file}",
     "entrada": "",
     "stopOnEntry": false
   }
   ```

Os campos aceitos são os mesmos da extensão do VS Code (`program`, `entrada`,
`arquivoEntrada`, `stopOnEntry`, `semente`, `nivel`, `args`, `cwd`, `noDebug`).

## Publicar (não feito)

O plugin seria publicado no Marketplace da JetBrains. Antes: escolher a
licença do projeto, trocar `pluginIcon.svg` por um desenho vetorial (hoje ele
embute a imagem PNG da marca), rodar `gradle verifyPlugin` e criar a conta de
fornecedor. A primeira versão é enviada pela página do Marketplace (upload do
`.zip`); as seguintes, com um token pessoal:

```sh
GANDR_JETBRAINS_TOKEN=<token do Marketplace> gradle publishPlugin
```

Nada disso foi enviado.
