# Histórico de mudanças

Todas as mudanças relevantes da extensão Gandr para o VS Code ficam registradas aqui.

## 0.1.0 (não publicada)

Primeira versão.

- Linguagem `gandr` para arquivos `.gandr`, com gramática TextMate completa (palavras com e sem acento, textos com interpolação `${...}` e formato `${x:.2}`, textos de três aspas, texto cru `c"..."`, caracteres entre crases, comentários `//` e `/* */` aninhados, comentários de documentação, decoradores e diretiva `#nivel`).
- Gramática TextMate conferida contra a sintaxe atual: regex literal `r/.../i` (com classes de caracteres e opções), genéricos nas declarações (`funcao maximo<T: Comparavel>`, `classe Pilha<T>`, `tipo Par<T> = ...`), diretivas `#dicas` e `#formas` (com os códigos), níveis com hífen, inteiros grandes (`123g`), escapes nos textos de três aspas, `módulo`, `substituir`, `medir`, `contar operações`, `...resto`, o curinga `_` e nomes escritos com acentos decompostos.
- Realce simples para os dialetos VisuAlg (`.alg`), Portugol (`.por`) e outra linguagem (`.compat`).
- Configuração de linguagem: comentários, pares de chaves, fechamento automático, recuo e dobras (incluindo marcadores `// regiao` e `// fim regiao`).
- Trechos de código em português: `funcao`, `classe`, `se`, `para`, `para cada`, `enquanto`, `escolha`, `tente`, `teste` e outros, separados por nível (a lista mostra só os do nível do arquivo e os de baixo).
- Cliente do servidor de linguagem (`gandr lsp`), com as configurações `gandr.caminho`, `gandr.nivel` e `gandr.dicas.ativas`.
- Comandos: Executar arquivo, Executar passo a passo, Testar, Explicar erro, Formatar, Mostrar memória e Reiniciar servidor de linguagem.
- Ação rápida "Explicar CÓDIGO" nos diagnósticos do Gandr.
- Depurador do tipo `gandr` (`gandr dap`), com configuração `launch` (`program`, `entrada` como texto, `arquivoEntrada`, `stopOnEntry`, `nivel`, `args`, `cwd`), também para arquivos de VisuAlg, Portugol e outra linguagem.
- Painel de memória com pilha, montão, setas de referência, linha do tempo e a explicação de cada passo, a partir de `gandr rastrear --json`.
- Tarefas do tipo `gandr` (`executar` e `testar`) para o `tasks.json`.
