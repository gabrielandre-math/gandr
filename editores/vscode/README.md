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

- Realce completo para arquivos `.gandr`: palavras reservadas com e sem acento (`funcao`/`funcao`, `senao`/`senao`), textos com interpolação `${expressao}` e formato `${x:.2}`, textos de três aspas, texto cru `c"..."`, caracteres entre crases, comentários `//` e `/* */` aninhados, comentários de documentação com `@parametro` e afins, decoradores como `@teste` e a diretiva `#nivel`.
- Realce simples para os dialetos que o mesmo `gandr` executa: VisuAlg (`.alg`), Portugol (`.por`) e outra linguagem (`.compat`).
- Fechamento automático de chaves, parênteses, colchetes, aspas, crases e `/**`; recuo automático; dobras por chaves e por marcadores `// regiao` ... `// fim regiao`.
- Trechos de código em português, separados por nível da disciplina: a lista mostra só os trechos do nível do arquivo e dos níveis de baixo. O nível vem da diretiva `#nivel` do arquivo, da configuração `gandr.nivel` ou do `pacote.toml` da turma (um nível próprio da turma vale pelo `base` dele); sem nada disso, todos aparecem. Digite o começo e escolha na lista:

| Nível | Prefixo | Gera |
|---|---|---|
| `algoritmos1` | `funcao` | declaração de função com tipos |
| `algoritmos1` | `se`, `sesenão` | `se` e `se ... senao` |
| `algoritmos1` | `para`, `paracada` | `para i de 1 ate 10` e `para cada item em lista` |
| `algoritmos1` | `enquanto`, `fazer`, `repita` | os laços correspondentes |
| `algoritmos1` | `escolha` | `escolha` com `caso` e `padrao` |
| `algoritmos1` | `leia`, `vetor` | leitura de um número e declaração de vetor |
| `algoritmos1` | `@teste`, `importar`, `escreva`, `#nivel` | função de teste, importação, escrita e diretiva de nível |
| `algoritmos2` | `seta`, `recursiva` | função de seta `(x) => x` e função recursiva |
| `algoritmos2` | `matriz`, `dicionario` | as declarações correspondentes |
| `algoritmos2` | `teste`, `grupo` | testes com a biblioteca `testes` |
| `poo` | `classe`, `herda`, `estatica`, `aninhada`, `prop`, `propp` | classe com construtor, classe com herança, classe estática, classe aninhada, propriedade automática, propriedade que só a classe altera |
| `poo` | `interface`, `registro`, `enumeração` | as declarações correspondentes |
| `poo` | `tente` | `tente ... pegue ... finalmente` |
| `completo` | `qualquer` | variável sem verificação de tipo |

### Servidor de linguagem

Com `gandr lsp` rodando, o editor mostra erros, avisos e dicas enquanto você digita, e a formatação (**Gandr: Formatar** ou **Formatar documento**) usa o formatador do Gandr. Em cada diagnóstico com código aparece a ação rápida **Explicar E2001**, que abre a explicação longa ao lado.

O servidor também oferece:

- **informações ao passar o mouse**: o tipo de uma variável, a assinatura e a descrição de uma função ou método da biblioteca padrão e, para os nomes do seu programa, a declaração com o comentário de documentação logo acima dela (`/** ... */` ou linhas `//`);
- **ir para a definição** (F12) de variáveis, funções, classes, métodos e campos, inclusive em outros arquivos importados;
- **encontrar referências** (Shift+F12) e **renomear** (F2);
- **autocompletar**: palavras reservadas, funções da biblioteca com assinatura, nomes visíveis, métodos e campos depois do ponto conforme o tipo (`texto.`, `vetor.`, um objeto de classe sua), funções de um módulo (`matematica.`) e módulos depois de `importar ... de`;
- **ajuda de assinatura** ao digitar `(` e `,`;
- **estrutura do arquivo** (Ctrl+Shift+O): funções, classes com métodos e campos, variáveis globais;
- **dobras** de blocos, comentários, importações e regiões (`// regiao` ... `// fim regiao`);
- **realce semântico** (funções, métodos, parâmetros, campos, constantes e nomes da biblioteca padrão).

Arquivos de VisuAlg, Portugol Studio e outra linguagem também recebem diagnósticos: o servidor traduz o arquivo e aponta os erros na linha original.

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

Abra um arquivo `.gandr` (ou `.alg`, `.por`, `.compat`) e aperte F5: sem `launch.json`, a extensão depura o arquivo aberto. Para configurar, crie um `launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "gandr",
      "request": "launch",
      "name": "Gandr: depurar arquivo atual",
      "program": "${file}",
      "entrada": "5\n7",
      "stopOnEntry": true
    }
  ]
}
```

| Atributo | Significado |
|---|---|
| `program` | arquivo que será depurado (obrigatório) |
| `entrada` | texto que o programa lê com `leia()`, uma linha por leitura (`"5\n7"` dá duas linhas) |
| `arquivoEntrada` | arquivo cujas linhas o programa lê com `leia()` (vem depois de `entrada`, se houver os dois) |
| `stopOnEntry` | para na primeira instrução |
| `nivel` | nível da linguagem quando o arquivo não tem `#nivel` (sem ele, vale `gandr.nivel`) |
| `args` | argumentos do programa (`sistema.argumentos()`) |
| `cwd` | pasta de trabalho |

O que dá para fazer:

- **pontos de parada** por linha (um ponto numa linha sem instrução vai para a próxima linha que tem uma), com **condição** (`i == 3`, `v[i] > max e nao achou`), **contagem de passagens** (`3`, `>= 3`, `== 3`, `% 2`) e **pontos de registro** que só escrevem uma mensagem (`i vale {i}`) sem parar;
- **continuar**, **passar por cima** (F10), **entrar** (F11), **sair** (Shift+F11) e **pausar** um programa que está rodando;
- a **pilha de chamadas**, com a função, o arquivo e a linha de cada quadro;
- as **variáveis** locais e globais; vetores, dicionários, conjuntos, tuplas e objetos se abrem para mostrar o que têm dentro;
- **avaliar** no console de depuração e ao passar o mouse: nomes de variáveis visíveis, `v[i]`, `p.x`, `v.tamanho`, aritmética e comparações (sem chamar funções, para nunca mudar o programa);
- a **saída** do programa no console de depuração; um **erro de execução** aparece com a mensagem completa e o depurador para na linha do erro (motivo "exceção"), com a pilha e as variáveis daquele momento.

O depurador já atende ao aviso de pausa da máquina virtual (motivo "pausa"): quando a função `pausar()` estiver ligada à máquina, o programa vai parar ali, como num ponto de parada.

O adaptador é o próprio `gandr dap`, falando o protocolo de depuração pela entrada e saída padrão. Ele lê a entrada do programa só de `entrada` e `arquivoEntrada`: quando ela acaba, `leia()` dá o erro E3030 e o console explica como passar mais linhas.

### Painel de memória

**Gandr: Mostrar memória** roda `gandr rastrear --json` no arquivo atual e desenha, para cada passo da execução:

- a **pilha**: o quadro global e os quadros das funções, com as variáveis e seus valores (o quadro atual fica em verde);
- o **montão**: os objetos (vetores, dicionários, objetos de classe, registros), com setas saindo das variáveis que apontam para eles;
- a **saída** produzida até aquele passo, quando o rastro trouxer.

A linha do tempo na parte de cima avança e volta entre os passos (também pelas setas do teclado, Home, End e espaço para tocar). A linha do passo atual fica destacada no editor, e valores que mudaram em relação ao passo anterior ficam realçados. **Atualizar** roda o rastreamento de novo depois de editar o arquivo.

A explicação de cada passo ("linha 4: a variável `i` passou de 2 para 3") aparece logo abaixo da linha do tempo. O formato do JSON é o de `gandr rastrear --json`:

```json
{
  "arquivo": "soma.gandr",
  "saida": "texto completo",
  "erro": null,
  "truncado": false,
  "passos": [
    {
      "linha": 5, "coluna": 1, "arquivo": "soma.gandr",
      "explicacao": "linha 4: a variável `i` passou de 2 para 3",
      "saida": "texto escrito até aqui",
      "quadros": [
        { "funcao": "programa principal", "linha": 5,
          "variaveis": [ { "nome": "i", "valor": { "tipo": "inteiro", "texto": "3" } },
                         { "nome": "v", "valor": { "ref": 1 } } ] }
      ],
      "globais": [],
      "montao": {
        "1": { "tipo": "vetor", "itens": [ { "tipo": "inteiro", "texto": "1" } ] },
        "2": { "tipo": "dicionário", "entradas": [ [chave, valor] ] },
        "3": { "tipo": "Conta", "classe": "Conta", "campos": { "saldo": valor } },
        "4": { "tipo": "função", "nome": "f" }
      }
    }
  ]
}
```

O passo mostra a memória antes de executar a linha dele. Os quadros vêm do mais externo para o mais interno (o último é o atual). Um valor simples vem já escrito como no código (`{ "tipo": "texto", "texto": "\"oi\"" }`) e é desenhado assim; uma referência a um objeto do montão é `{ "ref": id }`. Quando o programa termina com erro, `erro` traz `codigo`, `mensagem`, `linha` e `coluna`, mostrados no último passo.

## Configurações

| Configuração | Padrão | Descrição |
|---|---|---|
| `gandr.caminho` | `"gandr"` | Caminho do executável. Aceita `~` e `${workspaceFolder}`. |
| `gandr.nivel` | `""` | Nível da linguagem enviado ao servidor (`algoritmos1`, `algoritmos2`, `poo`, `estruturas`, `completo` ou um nível da turma). Vazio usa a diretiva `#nivel` do arquivo. |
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

[MPL 2.0](https://github.com/gabrielandre-math/gandr/blob/main/LICENSE). Copyright (c) 2026 Gabriel André de Lima Silva.
