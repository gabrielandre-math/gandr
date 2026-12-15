<!-- Trecho para o README principal. Quem coordena decide onde encaixar. -->

## Editores: servidor de linguagem e depurador

O executável `gandr` traz um servidor de linguagem e um depurador próprios, sem dependências externas:

```bash
gandr lsp    # servidor de linguagem (LSP) pela entrada e saída padrão
gandr dap    # depurador (DAP) pela entrada e saída padrão
```

O **servidor de linguagem** mostra erros, avisos e dicas enquanto você digita (com o código do erro, a explicação e a sugestão), e oferece informações ao passar o mouse, ir para a definição (inclusive em arquivos importados), referências, renomear, autocompletar (palavras reservadas, biblioteca padrão, métodos depois do ponto, módulos depois de `importar ... de`), ajuda de assinatura, estrutura do arquivo, formatação, dobras e realce semântico. Arquivos de VisuAlg (`.alg`), Portugol Studio (`.por`) e outra linguagem (`.compat`) também recebem diagnósticos.

O **depurador** roda o programa passo a passo: pontos de parada com condição, contagem de passagens e mensagens de registro; continuar, passar por cima, entrar, sair e pausar; pilha de chamadas; variáveis locais e globais, com vetores, dicionários e objetos abertos; avaliação de expressões simples; a saída do programa no console; e, num erro de execução, a mensagem completa com a parada na linha do erro. A entrada que `leia()` consome vem do atributo `entrada` (texto) ou `arquivoEntrada` (arquivo) da configuração.

A extensão do VS Code em `editores/vscode` usa os dois. Para Neovim, Helix e Zed, veja os exemplos de configuração em [`editores/LEIA-ME.md`](editores/LEIA-ME.md#servidor-de-linguagem-e-depurador-outros-editores).
