# Apêndice C. VS Code e outros editores

> **Objetivos.** Configurar o VS Code (ou outro editor) para programar em
> Gandr com realce, verificação enquanto digita, depurador e painel de
> memória.

## C.1 A extensão do VS Code

A extensão fica em `editores/vscode` no repositório. Enquanto não é publicada
na loja de extensões, ela é instalada a partir do arquivo `.vsix`:

```sh
cd editores/vscode
npm install
npx @vscode/vsce package --skip-license
code --install-extension gandr-0.1.0.vsix
```

A extensão chama o executável `gandr` (apêndice A), que precisa estar no
caminho do sistema; se não estiver, informe o caminho na configuração
`gandr.caminho` da extensão.

## C.2 O que ela faz

- **Realce** de sintaxe para Gandr e para VisuAlg, Portugol Studio e outra linguagem.
- **Verificação enquanto você digita**: os mesmos erros, avisos e dicas da
  linha de comando, sublinhados no código. Passe o mouse sobre o erro para ver
  a mensagem; a ação rápida **Explicar erro** abre a explicação longa.
- **Completar e navegar**: sugestões de nomes, métodos e módulos, ir para a
  definição, achar referências, renomear, documentação ao passar o mouse.
- **Trechos prontos** por nível: digite `se`, `para`, `função`, `classe` e
  aperte Tab.
- **Executar** (Ctrl+Alt+R, ou Cmd+Alt+R no macOS) e **depurar** (F5) com
  pontos de parada (com condição, contagem de passagens e mensagem de
  registro), execução linha a linha, pilha, variáveis, expressões observadas
  e o valor de um nome ao passar o mouse.
- **Painel de memória**: o mesmo desenho de pilha, objetos e referências do
  passo a passo do editor web, ao lado do código.
- **Testes**: roda os arquivos `*.teste.gandr` da pasta. Eles também
  aparecem no Gerenciador de Testes do VS Code, em árvore por arquivo e grupo:
  rodar um teste, um grupo ou tudo, repetir os que falharam, ir até o teste e
  ver a mensagem da falha na linha onde ela aconteceu.

O nível da disciplina vale pela diretiva `#nível` no topo do arquivo; a
configuração `gandr.nivel` dá o nível padrão dos arquivos sem diretiva, e
`gandr.dicas.ativas` liga ou desliga as dicas pedagógicas.

## C.3 Outros editores

O servidor de linguagem (`gandr lsp`) e o depurador (`gandr dap`) seguem os
protocolos padrão, então qualquer editor que fale LSP e DAP funciona. O
arquivo `editores/LEIA-ME.md` traz a configuração pronta para Neovim, Helix e
Zed, e a gramática tree-sitter em `editores/tree-sitter-gandr` dá realce a
esses editores e a outras ferramentas.

Sem editor nenhum, um terminal basta: `gandr verificar` mostra os erros e
`gandr executar --passo-a-passo` dá o passo a passo no próprio terminal.

## C.4 Formatação

`gandr formatar arquivo.gandr` (ou **Formatar documento** no editor) arruma o
recuo, os espaços e as quebras de linha no estilo padrão. Todos os programas
deste livro estão nesse estilo. Usar o formatador antes de entregar um
trabalho evita discussões sobre estilo e deixa as diferenças entre versões
mais fáceis de ler.

## Resumo

- Instale a extensão pelo `.vsix` de `editores/vscode`; ela usa o executável
  `gandr`.
- Erros aparecem enquanto você digita; F5 depura; o painel de memória mostra a
  execução.
- Outros editores usam `gandr lsp`, `gandr dap` e a gramática tree-sitter.
