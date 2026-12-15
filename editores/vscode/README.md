# Gandr para VS Code

Suporte à linguagem **Gandr**, a linguagem de programação em português feita para ensinar: realce de sintaxe, diagnósticos e formatação pelo servidor de linguagem, depurador, execução passo a passo, testes, explicação dos códigos de erro e um painel que desenha a memória do programa.

A extensão é fina: todo o trabalho fica no executável `gandr`. Ela só liga o editor aos comandos dele.

## Requisitos

O executável `gandr` precisa estar instalado. Se ele estiver no `PATH`, nada mais é necessário; senão, informe o caminho na configuração `gandr.caminho`.

Os recursos usam estes comandos do `gandr`:

| Recurso | Comando |
|---|---|
| Servidor de linguagem | `gandr lsp` (stdio) |
| Depurador | `gandr dap` (stdio) |
| Executar arquivo | `gandr executar ARQUIVO` |
| Executar passo a passo | `gandr executar --passo-a-passo ARQUIVO` |
| Testar | `gandr testar` |
| Explicar erro | `gandr explicar CÓDIGO` e `gandr explicar --todos` |
| Mostrar memória | `gandr rastrear --json ARQUIVO` |

Se a sua versão do `gandr` ainda não tiver algum desses comandos, só o recurso correspondente deixa de funcionar; o realce, os trechos e os outros comandos continuam.

## Recursos

### Realce e edição

- Realce completo para arquivos `.gandr`: palavras reservadas com e sem acento (`função`/`funcao`, `senão`/`senao`), textos com interpolação `${expressão}` e formato `${x:.2}`, textos de três aspas, texto cru `c"..."`, caracteres entre crases, comentários `//` e `/* */` aninhados, comentários de documentação com `@parametro` e afins, decoradores como `@teste` e a diretiva `#nível`.
- Realce simples para os dialetos que o mesmo `gandr` executa: VisuAlg (`.alg`), Portugol (`.por`) e outra linguagem (`.compat`).
- Fechamento automático de chaves, parênteses, colchetes, aspas, crases e `/**`; recuo automático; dobras por chaves e por marcadores `// região` ... `// fim região`.
- Trechos de código em português. Digite o começo e escolha na lista:

| Prefixo | Gera |
|---|---|
| `função` | declaração de função com tipos |
| `seta` | função de seta `(x) => x` |
| `classe`, `herda` | classe com construtor, classe com herança |
| `interface`, `registro`, `enumeração` | as declarações correspondentes |
| `se`, `sesenão` | `se` e `se ... senão` |
| `para`, `paracada` | `para i de 1 até 10` e `para cada item em lista` |
| `enquanto`, `fazer`, `repita` | os laços correspondentes |
| `escolha` | `escolha` com `caso` e `padrão` |
| `tente` | `tente ... pegue ... finalmente` |
| `teste`, `grupo`, `@teste` | testes com a biblioteca `testes` |
| `importar`, `escreva`, `#nível` | importação, escrita e diretiva de nível |

### Servidor de linguagem

Com `gandr lsp` rodando, o editor mostra erros, avisos e dicas enquanto você digita, e a formatação (**Gandr: Formatar** ou **Formatar documento**) usa o formatador do Gandr. Em cada diagnóstico com código aparece a ação rápida **Explicar E2001**, que abre a explicação longa ao lado.

### Comandos

Todos ficam na paleta de comandos (Ctrl+Shift+P), na categoria **Gandr**:

| Comando | O que faz |
|---|---|
| **Gandr: Executar arquivo** | Salva e executa o arquivo atual num terminal (também no botão ▶ do editor e em Ctrl+Alt+R). Funciona com `.gandr`, `.alg`, `.por` e `.compat`. |
| **Gandr: Executar passo a passo** | Executa com `--passo-a-passo`, instrução por instrução. |
| **Gandr: Testar** | Roda `gandr testar` na pasta do projeto (ou na pasta ou arquivo escolhido no explorador). |
| **Gandr: Explicar erro** | Pede um código (sugere o do erro sob o cursor e lista todos os códigos conhecidos) e mostra a explicação num painel. |
| **Gandr: Formatar** | Formata o documento pelo servidor de linguagem. |
| **Gandr: Mostrar memória** | Abre o painel de memória do arquivo atual. |
| **Gandr: Reiniciar servidor de linguagem** | Para e inicia de novo o `gandr lsp`. |

Os comandos de execução viram tarefas do VS Code, então também podem ser usados no `tasks.json`:

```json
{
  "version": "2.0.0",
  "tasks": [
    { "type": "gandr", "comando": "executar", "arquivo": "${file}", "label": "executar" },
    { "type": "gandr", "comando": "testar", "label": "testar", "group": "test" }
  ]
}
```

### Depurador

Abra um arquivo `.gandr` e aperte F5: sem `launch.json`, a extensão depura o arquivo aberto. Para configurar, crie um `launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "gandr",
      "request": "launch",
      "name": "Gandr: executar arquivo atual",
      "program": "${file}",
      "entrada": "${workspaceFolder}/entrada.txt",
      "stopOnEntry": true
    }
  ]
}
```

| Atributo | Significado |
|---|---|
| `program` | arquivo `.gandr` que será executado (obrigatório) |
| `entrada` | arquivo lido como entrada do programa, no lugar do teclado (opcional) |
| `stopOnEntry` | para na primeira linha |
| `args` | argumentos do programa (`sistema.argumentos()`) |
| `cwd` | pasta de trabalho |

O adaptador é o próprio `gandr dap`, falando o protocolo de depuração pela entrada e saída padrão.

### Painel de memória

**Gandr: Mostrar memória** roda `gandr rastrear --json` no arquivo atual e desenha, para cada passo da execução:

- a **pilha**: o quadro global e os quadros das funções, com as variáveis e seus valores (o quadro atual fica em verde);
- o **montão**: os objetos (vetores, dicionários, objetos de classe, registros), com setas saindo das variáveis que apontam para eles;
- a **saída** produzida até aquele passo, quando o rastro trouxer.

A linha do tempo na parte de cima avança e volta entre os passos (também pelas setas do teclado, Home, End e espaço para tocar). A linha do passo atual fica destacada no editor, e valores que mudaram em relação ao passo anterior ficam realçados. **Atualizar** roda o rastreamento de novo depois de editar o arquivo.

O formato do JSON ainda é provisório; o painel aceita este formato e pequenas variações:

```json
{
  "passos": [
    {
      "linha": 4,
      "quadros": [
        { "funcao": "somar", "linha": 4,
          "variaveis": [ { "nome": "v", "valor": { "ref": "1" } }, { "nome": "i", "valor": 2 } ] }
      ],
      "globais": [ { "nome": "total", "valor": 10 } ],
      "montao": { "1": { "tipo": "vetor", "elementos": [1, 2, 3] } },
      "saida": "texto escrito até aqui"
    }
  ]
}
```

Os quadros vêm do mais externo para o mais interno (o último é o atual). Uma referência a um objeto do montão é escrita como `{ "ref": id }` (também valem `referencia`, `$ref` e `id`). Objetos com `elementos`, `itens` ou `valores` são desenhados como células indexadas; `campos` ou `atributos` viram linhas nome e valor; `pares` (lista de `[chave, valor]`) é usado para dicionários; os demais campos aparecem como linhas.

## Configurações

| Configuração | Padrão | Descrição |
|---|---|---|
| `gandr.caminho` | `"gandr"` | Caminho do executável. Aceita `~` e `${workspaceFolder}`. |
| `gandr.nivel` | `""` | Nível da linguagem enviado ao servidor (`algoritmos1`, `algoritmos2`, `poo`, `estruturas`, `completo` ou um nível da turma). Vazio usa a diretiva `#nível` do arquivo. |
| `gandr.dicas.ativas` | `true` | Mostra as dicas didáticas (códigos `D0000`) além de erros e avisos. |
| `gandr.trace.server` | `"off"` | Registra a conversa com o servidor de linguagem no canal de saída **Gandr**. |

O servidor recebe `gandr.nivel` e `gandr.dicas.ativas` nas opções de inicialização (`{ "nivel": ..., "dicas": { "ativas": ... } }`) e também pela seção `gandr` da configuração. Mudar qualquer uma delas reinicia o servidor.

## Desenvolvimento

A extensão é JavaScript puro, sem etapa de compilação.

```sh
npm install            # instala vscode-languageclient e o empacotador
npm run verificar      # confere a sintaxe dos arquivos .js
npm run empacotar      # gera gandr-0.1.0.vsix
```

Para testar sem empacotar, abra esta pasta no VS Code e aperte F5 (Executar extensão), ou instale o `.vsix` com **Extensões: Instalar do VSIX...**.

## Licença

A licença do Gandr ainda não foi definida. Veja o `LEIA-ME.md` da pasta `editores/` do repositório.
