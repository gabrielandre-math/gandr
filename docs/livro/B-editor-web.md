# Apêndice B. O editor web

> **Objetivos.** Usar o editor do Gandr no navegador para escrever, executar,
> depurar e entregar exercícios, sem instalar nada.

## B.1 O que é

O editor web é um site estático: o compilador e a máquina virtual do Gandr
foram compilados para WebAssembly e rodam dentro do navegador. Nenhum código é
enviado a um servidor; tudo fica no seu computador. Funciona em qualquer
navegador atual, inclusive em computadores de laboratório sem permissão de
instalação.

O endereço é
[gabrielandre-math.github.io/gandr/editor](https://gabrielandre-math.github.io/gandr/editor/).

Para ter o seu próprio, o professor (ou você mesmo) monta o site com
`sh web/montar.sh` e o serve com `python3 web/servir.py`; o arquivo
`web/LEIA-ME.md` do repositório explica os detalhes e como hospedar.

## B.2 A tela

- **Arquivos**: cada projeto pode ter vários arquivos, em abas. Um arquivo
  importa outro com `importar { x } de "outro"`. Os projetos ficam guardados
  no navegador e podem ser exportados como `.zip`.
- **Exercícios**: os exercícios deste livro, por capítulo. Cada um abre com o
  enunciado ao lado do código, é corrigido na hora e fica marcado quando você
  resolve.
- **Exemplos**: programas prontos separados por nível (Algoritmos 1,
  Algoritmos 2, POO, padrões de projeto, testes).
- **Problemas**: o código é verificado enquanto você digita; cada erro aparece
  sublinhado e na lista de problemas. O botão **Explicar** mostra a mesma
  explicação de `gandr explicar`.
- **Executar**: roda o programa. O `leia` lê primeiro o campo de entrada e,
  quando ele acaba, pergunta na própria saída, como num terminal.
- **Passo a passo**: a execução vira uma linha do tempo. As setas do teclado
  avançam e voltam; o painel de memória mostra a pilha de chamadas, as
  variáveis, os objetos e as referências entre eles, destacando o que mudou.
- **Pontos de parada**: clique ao lado do número da linha (ou F9) para marcar
  um ponto de parada. F8 vai até o próximo e Shift+F8 volta ao anterior. Com o
  botão direito na marca (ou Shift+F9), você define uma **condição**
  (`i == 3`), uma **contagem** (`3`, `>= 3`, `== 3` ou `% 2`) ou um
  **registro** (`i = {i}, total = {total}`). Com um registro, o programa
  escreve a mensagem e continua, e as mensagens aparecem em Registros, no
  painel de memória. A condição e a contagem valem a partir do começo da
  execução, mesmo quando você volta alguns passos.
- **Observar**: no painel de memória, escreva expressões (`total / n`,
  `v[i]`, `conta.saldo`) e veja o valor delas em cada passo. Com o mouse
  parado num nome do código, o valor dele no passo aparece em cima da
  explicação; com um trecho selecionado, o valor do trecho.
- **Desenhos**: `desenhar(valor)` vira uma figura na saída, e as classes com
  `@visualizar` aparecem desenhadas no painel de memória a cada passo, o que
  ajuda muito nos capítulos de estruturas de dados.
- **Terminal**: o modo interativo, como `gandr repl`.
- **Histórico local**: no menu de cada aba (ou na paleta, "Histórico local
  do arquivo"), as versões que o arquivo teve enquanto você editava, uma por
  minuto de mudança, guardadas no próprio navegador ou no app. Escolher uma
  versão mostra lado a lado o que mudou até agora, só as mudanças ou o
  arquivo inteiro; **Restaurar esta versão** volta o arquivo (o texto de antes
  fica guardado como uma versão e Ctrl+Z desfaz).
- **Testes**: roda os arquivos `*.teste.gandr` do projeto e mostra a árvore
  arquivo, grupo e teste, com o tempo de cada um. Clicar no nome vai até o
  teste; a seta ao lado roda só aquele teste, grupo ou arquivo, e o resto da
  árvore fica como estava. **Repetir falhas** roda de novo só o que falhou, e
  **Só falhas** esconde o que passou.
- **Ver em Python/JS**: mostra o arquivo traduzido (apêndice G).
- **Formatar**, **Diagrama de classes**, **Fluxograma** e **Árvore de
  chamadas**: as mesmas ferramentas da linha de comando.
- **Aprender**: a linguagem em tópicos curtos, do primeiro programa às
  estruturas de dados, com busca (sem precisar de acento) e o livro inteiro
  para consulta. Abre pelo botão Aprender no topo, pela tecla F1 ou pela
  paleta (Ctrl+K). Cada exemplo tem **Rodar**, que executa ali mesmo e diz se
  a saída bate com a do texto, e **Abrir no editor**, que copia o exemplo
  para um projeto novo. Os exemplos de classes, de memória e de fluxo vêm com
  o diagrama ao lado.

## B.3 Compartilhar

O botão de compartilhar gera um link com o código comprimido dentro do próprio
endereço. Quem abre o link vê o mesmo programa, sem conta e sem servidor. É a
forma mais simples de mandar uma dúvida para o professor ou um exemplo para um
colega.

## B.4 Exercícios

O professor distribui um exercício como um link com o parâmetro `exercicio`
apontando para um arquivo `.json` gerado por `gandr exercicio empacotar`
(apêndice F). O editor mostra o enunciado, carrega o código inicial, roda os
testes públicos a cada execução e marca o uso de funções proibidas. Quando
terminar, use **Baixar resposta** e entregue o arquivo pelo ambiente da
disciplina; o professor corrige todas as respostas de uma vez com
`gandr corrigir`, que inclui os testes ocultos.

## B.5 Ajuda da IA

A IA é opcional e vem desligada. Ela explica, não resolve: são três pedidos
fixos, sem conversa livre.

- **Explicar com IA**, embaixo da caixa de erro e da explicação do Gandr em
  Problemas: o que o erro quer dizer neste programa.
- **Explicar**, junto da seleção: selecione um trecho com pelo menos três
  letras e, quando o mouse sobe, aparece o botão Explicar na ponta da
  seleção. A explicação abre num balão ao lado das linhas e acompanha o
  trecho enquanto você escreve; Esc fecha. O botão some ao digitar, ao mexer
  na seleção e com Esc, e não aparece com várias seleções. Alt+E, o
  Explicar trecho do rodapé e a paleta fazem o mesmo.
- **Pedir uma dica**, no painel do exercício: o próximo passo, sem a
  resposta.

Em Preferências, na parte **Ajuda da IA**, escolha o provedor e o nível de
ajuda. Assim que o provedor está pronto (chave guardada, conta
conectada ou Ollama aberto), a lista de modelos é carregada automaticamente e o recomendado
fica escolhido; se nenhum modelo foi escolhido ainda, o primeiro pedido faz o
mesmo, sem passar por Preferências. Na lista, **Outro modelo...** abre um
campo para digitar o nome. Nos modelos que pensam antes de responder (a linha
GPT-5 e o3 no ChatGPT e na OpenAI, os Claude a partir da linha 3.7 na
Anthropic), aparece também o **Esforço do modelo**: mais esforço demora mais e
gasta mais do plano ou da conta. O modelo e o esforço também mudam no rodapé
do balão da resposta, e a troca pede a mesma ajuda de novo. Quando falta algo
que só Preferências resolve, o balão mostra o motivo e o botão **Abrir
Preferências da IA**, que já abre nessa parte.

| Nível | O que a resposta traz |
|---|---|
| Pistas | só perguntas e pistas, sem código |
| Médio | a explicação e o caminho, com uma linha de código no máximo |
| Completo | a explicação inteira, com o trecho corrigido quando ajudar |

O nível é garantido também depois da resposta: no Pistas, qualquer bloco de
código que o modelo mande é retirado antes de aparecer. Num exercício, a
instrução proíbe a solução em qualquer nível.

Os provedores são o **Ollama**, que roda no seu computador e não manda nada
para fora, a **Anthropic** (Claude) e, pela API compatível com a da OpenAI, a
**OpenAI**, o **Gemini**, a **Mistral**, a **DeepSeek**, o **Grok**, a
**Groq**, o **OpenRouter** e qualquer outro serviço compatível com endereço
próprio. O endereço precisa começar com `https://`, ou com `http://` só para
um serviço neste computador (`127.0.0.1` ou `localhost`).

Com um provedor de fora, antes do primeiro envio a tela diz o que sai do
computador (o arquivo aberto e o erro, o trecho ou o enunciado) e para onde.
No app de computador, a chave fica no cofre do sistema (Chaves do macOS,
Gerenciador de Credenciais do Windows, o chaveiro do Linux) e o envio é feito
pelo próprio app; no navegador, a chave fica só na memória da aba e some ao
recarregar.

Cada provedor aparece com a sua marca. No app de computador, o plano que você já
paga vem primeiro, sem chave:

- **ChatGPT**: o botão **Continuar com o ChatGPT** abre o navegador na página
  de entrada da OpenAI. Depois que você entra, o app guarda só o token de
  renovação no cofre do sistema; o de acesso fica na memória. **Sair** revoga
  a entrada, e **Gerenciar uso** abre a página de uso do seu plano.
- **Claude Code**: o app chama o Claude Code instalado no seu computador, com
  o login que você fez nele (`claude` e depois `/login`). O app não vê nem
  guarda o token do Claude; o uso conta no limite do seu plano.

No navegador, dá para usar a chave de API, o Ollama e também o plano, desde que
o app do Gandr esteja aberto no mesmo computador:

1. Abra o app do Gandr.
2. No editor do navegador, clique em **Conectar**. Se o navegador perguntar se
   a página pode acessar este computador, permita.
3. A página mostra um código de quatro números. Confira se é o mesmo na janela
   do app e clique em **Permitir**.

Depois disso, a página usa as contas do app, sem receber a sua senha nem o
token delas. Funciona no Chrome, no Edge e no Firefox. O Safari não deixa a página
falar com o app; nele, o botão **Abrir no app** leva o programa que está na
tela para lá. O app abre o código e pergunta antes de rodar.

Num exercício com `modo_prova = true` (apêndice F), a ajuda não existe: os
botões não são montados, o app recusa qualquer envio antes de abrir conexão e
anota em `prova.log` que a IA estava desligada. Um teste do app confirma que,
no modo prova, nenhuma conexão sai dele.

## B.6 Sem internet

Depois da primeira visita, o editor abre e funciona sem internet: rodar,
corrigir exercícios, ler o livro e o passo a passo. Só a ajuda da IA e as
atividades de turma precisam dela. Quando sai uma versão nova, o editor é
atualizado automaticamente ao abrir. Se você já estiver digitando, aparece um
aviso e a atualização espera você aceitar. O seu código continua no navegador
nos dois casos.

## B.7 Limitações

- O módulo `arquivos` lê e grava os arquivos do projeto, que aparecem em abas
  (.txt, .csv). O disco do computador fica fora do alcance do programa.
- Pacotes de terceiros (apêndice H) ainda não são resolvidos pelo editor web;
  importar entre os arquivos do projeto funciona.
- O `leia` interativo espera a resposta sem reexecutar o programa só quando o
  site é servido com os cabeçalhos de isolamento (`web/servir.py` faz isso);
  sem eles, o editor reexecuta o programa com a resposta digitada.

## Resumo

- O editor web roda o Gandr inteiro no navegador, sem instalação.
- Passo a passo, painel de memória e desenhos são as ferramentas mais úteis
  para entender o que o programa faz.
- Exercícios chegam por link e voltam como arquivo de resposta.
- A ajuda da IA explica erros, trechos e dá dicas, com o nível escolhido, e
  desaparece no modo prova.
