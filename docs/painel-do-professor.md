# Painel do professor

O painel do professor é servido pelo mesmo `gandr turmas servir` que leva o
editor aos alunos (veja [turmas.md](turmas.md)). O professor entra na tela de
turmas com e-mail e senha, abre a turma e usa **Painel da turma**
(`/editor/painel.html?turma=ID`); o aluno abre as atividades da mesma turma
no editor. Os dados ficam num SQLite no servidor da faculdade
(`dados/turmas.sqlite`) e nada sai dele.

As imagens deste guia são de uma turma de exemplo de dez alunos.

## Para o TI: o que muda no servidor

Nada além do `turmas.toml` de [turmas.md](turmas.md). O painel liga sozinho
quando a pasta `dados` existe ou pode ser criada:

```toml
[servidor]
# o turmas.sqlite (contas, turmas, entregas, provas, dicas) e os exercícios
# criados pelo painel
dados = "/var/lib/gandr/dados"
# bancos de exercícios inteiros (cada exercicio.toml vira um exercício no
# banco da turma e no painel)
bancos = ["/opt/gandr/exercicios"]
```

Faça backup da pasta `dados`: é nela que estão as contas, as entregas, as
provas e os exercícios que os professores criaram. Uma cópia de cada resposta
entregue continua indo também para a pasta `entregas`.

### IA para criar exercícios (opcional)

O professor pode pedir um rascunho de exercício a uma IA. No servidor, a IA é
a da faculdade: uma chave de API lida de uma variável de ambiente ou um
Ollama na rede interna.

```toml
[ia]
provedor = "ollama"           # ou "anthropic", "openai" e compatíveis
modelo = "qwen2.5-coder:14b"
endereco = "http://127.0.0.1:11434"
# chave_ambiente = "GANDR_IA_CHAVE"   # para os provedores com chave
```

Sem a seção `[ia]`, o painel mostra "Desligada neste servidor" e o resto
funciona igual. Todo rascunho, venha de onde vier, passa pelo corretor do
Gandr antes de ser salvo: o gabarito tem de passar em todos os testes.

Quem prefere usar a própria conta do ChatGPT ou do Claude usa o app de
computador (veja [App de computador](#app-de-computador)); a entrada pela
conta do plano só existe lá, nunca no servidor.

## Turma

Um aluno por linha e um exercício por coluna. Cada célula mostra a nota da
última entrega, quantas
tentativas, quanto tempo da primeira abertura até a primeira entrega e quando
foi a última atividade. As barras do topo de cada coluna mostram quantos já
têm a nota máxima.

![A turma no tema claro](painel-do-professor/turma-claro.png)

![A turma no tema escuro](painel-do-professor/turma-escuro.png)

Um clique no nome abre as entregas do aluno, com o código de cada uma, o
resultado de cada teste e o botão para rever a resposta no teste de mesa.

A nota de cada atividade, com prazo, desconto do atraso e limite de
tentativas, aparece para o aluno na página da turma (veja
[turmas.md](turmas.md#atividades)).

## Notas

O livro de notas da turma: um aluno por linha, uma atividade por coluna (com
a nota máxima, o peso e se está aberta ou encerrada), a média de cada aluno
de 0 a 10 e a média da turma em cada atividade. Um clique numa nota abre a
mudança à mão, que pede o motivo e fica no histórico logo abaixo, e o botão
para abrir no teste de mesa a entrega que deu a nota. O asterisco marca nota
mudada à mão.

Os botões do topo baixam a planilha do Excel, o CSV, o PDF para imprimir e o
backup da turma num `.zip`. A conta da média e o que vai em cada arquivo
estão em [turmas.md](turmas.md#notas).

## Atividades e Alunos

As mesmas seções da página da turma: publicar, mudar e apagar atividades
(com o peso na média), e a lista de alunos com matrícula, link de senha,
remover e importar a lista da secretaria. No app do computador elas falam
com o servidor pela chave do app.

## Onde a turma trava

Para um exercício: os erros que mais aparecem quando os alunos rodam o
código (com o código do erro do Gandr e quantos alunos passaram por ele), os
testes ocultos que mais falham e as linhas onde mais se erra.

![Onde a turma trava no número primo](painel-do-professor/travas-claro.png)

Embaixo, a dica para quem travou: os alunos que ainda não têm nota máxima e
caíram no erro já vêm marcados. A dica aparece no editor de cada um, junto do
exercício, e o painel mostra quantos já leram.

![A dica da professora no editor do aluno](painel-do-professor/aluno-dica-claro.png)

## Exercícios

O formulário tem o enunciado (Markdown), o código inicial, o gabarito (só o
professor vê), os testes de entrada e saída (cada um visível ou oculto), os
testes em Gandr, o tempo e a memória por teste, as funções proibidas e a
ajuda da IA que o aluno pode pedir: Nada, Pistas, Médio ou Completo.

![Criar um exercício](painel-do-professor/exercicios-claro.png)

**Conferir no corretor** roda o gabarito nos testes. **Salvar na turma** só
grava se ele passar em todos; o exercício vai para a pasta da turma em
`dados` e já aparece na lista de exercícios quando o professor publica uma
atividade na turma. Os exercícios dos `bancos` do
servidor aparecem na lista do lado; editar um deles salva uma cópia na turma.

**Escrever com IA** pede um rascunho a partir de uma descrição curta ("ler n
e dizer se é primo, sem usar vetor"). O rascunho preenche o formulário e
passa pelo corretor antes de poder ser salvo.

## Provas

Uma prova tem início, fim, as questões (exercícios da turma) e duas opções:
a ordem das questões diferente para cada aluno e recusar colagem de texto de
fora do editor. Durante a prova a ajuda da IA e o Aprender ficam desligados,
e a resposta de cada questão é entregue sozinha quando o tempo acaba.

Cada prova criada aqui vira uma atividade da turma, com a mesma janela de
horário e nota máxima 10; na página da turma o professor muda o título, as
datas e a nota. Uma prova também pode nascer na própria página da turma, em
Nova atividade.

![A prova pelo lado do aluno](painel-do-professor/aluno-prova-claro.png)

No painel, cada aluno aparece com a nota de cada questão, a nota da prova, o
tempo e o que vale olhar: saídas da janela, tentativas de colar e respostas
muito parecidas com a de outro aluno.

![A prova no painel](painel-do-professor/provas-claro.png)

![A prova no painel, tema escuro](painel-do-professor/provas-escuro.png)

As respostas parecidas aparecem lado a lado, com os trechos em comum
marcados. O Gandr compara a sequência de símbolos, então trocar o nome das
variáveis não esconde a cópia. Quando as duas respostas são tão parecidas com
o gabarito quanto uma com a outra (a solução comum do exercício), o par fica
de fora dos casos para olhar. Semelhança alta é motivo para conversar com os
alunos, não prova de cópia.

**Relatório CSV** e **Relatório PDF** baixam a mesma tabela, para arquivar ou
mandar à coordenação.

## App de computador

O app do Gandr tem o mesmo painel (no menu do projeto, o nome ao lado do
logo, **Painel do professor**), ligado ao servidor da faculdade:

1. Na página da turma, em **Chave do app**, clique em **Gerar chave**.
   O painel mostra o endereço do servidor e uma chave, que aparece só
   naquela hora.
2. No app, cole o endereço e a chave. A chave fica no cofre do sistema (o
   Acesso às Chaves no macOS, o Gerenciador de Credenciais no Windows e o
   Secret Service no Linux).

No app, **Escrever com IA** também aceita a conta do plano: o ChatGPT pela
entrada oficial da OpenAI e o Claude pelo Claude Code instalado, com o login
do próprio professor. O rascunho passa pelo corretor do mesmo jeito.

## O que o aluno vê

As atividades na página da turma e, ao abrir uma, o editor com o exercício,
o prazo, as tentativas que restam e o botão **Entregar**. Na mesma página:
Minhas notas (a média, cada nota e o motivo de uma nota mudada à mão), Minhas
entregas (que abrem no teste de mesa) e as dicas do professor. Em Minhas
turmas, os próximos prazos de todas as turmas.
