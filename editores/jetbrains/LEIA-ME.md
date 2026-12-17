# Plugin do Gandr para as IDEs da JetBrains

Funciona no Rider, IntelliJ IDEA, PyCharm, WebStorm, CLion, GoLand, RustRover
e nas outras IDEs da plataforma IntelliJ, a partir da versão 2024.3, sem teto
de versão. O CI compila o plugin, roda os testes dentro de uma IDE sem tela e
confere a compatibilidade com a última versão do Rider e do IntelliJ IDEA.

| Recurso | Como |
|---|---|
| Realce de `.gandr`, `.alg`, `.por` e `.delegua` | gramáticas TextMate da extensão do VS Code (`editores/vscode/syntaxes`), entregues ao plugin TextMate da IDE |
| Ícone dos arquivos `.gandr` | `src/main/resources/icons/`, desenhado a partir de `assets/marca.png` (claro e escuro, 16 e 32 pixels) |
| Servidor de linguagem | `gandr lsp` pelo [LSP4IJ](https://github.com/redhat-developer/lsp4ij): diagnósticos, autocompletar, correções e refatorações no Alt+Enter (extrair variável, função e constante, embutir, envolver com se/para/tente, gerar construtor...), renomear com Shift+F6, ir para a definição, referências, formatação, dicas no texto, lentes e realce semântico |
| Configuração de execução | tipo **Gandr** em Executar > Editar configurações: executar, executar passo a passo ou testar; o menu de contexto de um arquivo `.gandr` cria a configuração (testar, para `*.teste.gandr`) |
| Configurações | Configurações > Ferramentas > Gandr: caminho do executável e nível para arquivos sem `#nível` |

## Estrutura

```
jetbrains/
├── build.gradle.kts         plugin IntelliJ Platform Gradle 2.x; monta o pacote TextMate
├── settings.gradle.kts
├── gradle.properties        versão da plataforma, primeiro build aceito, versão do LSP4IJ
├── gradlew, gradle/wrapper/ Gradle 9 (baixado na primeira execução)
├── textmate/package.json    manifesto do pacote TextMate (as gramáticas vêm de ../vscode)
└── src/
    ├── main/java/gandr/intellij/  pacote TextMate, ícone, servidor de linguagem, execução, configurações
    ├── main/resources/
    │   ├── META-INF/plugin.xml, pluginIcon.svg, pluginIcon_dark.svg
    │   └── icons/gandr.png (e @2x, _dark)
    └── test/java/gandr/intellij/  testes dentro de uma IDE sem tela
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

É preciso o JDK 21. O Gradle vem pelo wrapper (`./gradlew`, Gradle 9).
Dentro de `editores/jetbrains/`:

```sh
./gradlew buildPlugin      # build/distributions/gandr-jetbrains-0.1.0.zip
./gradlew test             # testes dentro de uma IDE sem tela
./gradlew verifyPlugin     # compatibilidade (padrão: a plataforma de compilação)
./gradlew verifyPlugin -PidesVerificar=RD:2026.3,IU:2026.3
./gradlew runIde           # IDE de teste com o plugin
```

A primeira construção baixa a plataforma IntelliJ (cerca de 1 GB) e o LSP4IJ
do Marketplace. Para mudar a versão da plataforma ou do LSP4IJ, edite
`gradle.properties`.

Os testes ficam em `src/test`: `GandrPluginTest` confere o pacote TextMate, o
realce das palavras-chave, o ícone, o servidor registrado no LSP4IJ e os
comandos de execução; `GandrServidorRealTest` abre o `gandr lsp` pela conexão
do plugin e pede diagnóstico, correção, refatoração, renomear e autocompletar
pela mesma biblioteca (lsp4j) que o LSP4IJ usa. Ele precisa da variável
`GANDR_EXECUTAVEL` com o caminho do executável; sem ela, avisa e não roda.

No CI (job "plugin para Rider e IntelliJ"), o `.zip` fica guardado como
artefato `plugin-jetbrains` de cada execução.

## Instalar

1. Configurações > Plugins > Marketplace: instale o **LSP4IJ** (da Red Hat).
   Se pular este passo, a IDE oferece instalar quando você escolher o `.zip`.
2. Configurações > Plugins > ícone de engrenagem > **Instalar plugin do
   disco...** e escolha o `.zip`. Reinicie a IDE.
3. Configurações > Ferramentas > Gandr: caminho do executável `gandr`, se ele
   não estiver no PATH que a IDE enxerga (no macOS, uma IDE aberta pelo Dock
   não lê o PATH do terminal; use o caminho completo, por exemplo
   `/Users/voce/.cargo/bin/gandr`).

O servidor de linguagem aparece em Visualizar > Janelas de ferramentas >
Language Servers (do LSP4IJ), com o registro da conversa, se precisar
conferir.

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
