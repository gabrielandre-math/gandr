# Turmas do Gandr

`gandr turmas servir` é a plataforma de turmas do próprio Gandr: o professor e
os alunos entram com e-mail e senha, sem Moodle, Canvas ou Blackboard no
meio. O servidor é um programa só, escrito no Gandr, com os dados num arquivo
SQLite (`dados/turmas.sqlite`) que não sai da máquina da faculdade.

A plataforma vai sendo montada em cinco fases. Esta página descreve o que já
está pronto:

| Fase | O que entra | Situação |
|---|---|---|
| 1 | contas, entrar e sair, senha, convites e a tela de entrada | pronta |
| 2 | turmas, alunos, código de entrada e importação da lista | pronta |
| 3 | atividades e entregas, painel aberto pela turma; o LTI saiu | pronta |
| 4 | livro de notas com pesos, nota alterada pelo professor, exportação, backup e área do aluno | pronta |
| 5 | e-mail, instituições, cópia diária, saúde do servidor, correção em processo à parte e LGPD | pronta |

## Começar pelo pacote pronto

Para dar aula na rede da sala, sem instalar nada além do pacote:

1. Pegue o `gandr-turmas` do seu sistema (Windows, macOS ou Linux), tire a
   pasta de dentro do arquivo compactado e ponha onde quiser.
2. Abra com dois cliques: `Abrir as turmas.bat` no Windows, `Abrir as
   turmas.command` no macOS, `abrir-as-turmas.sh` no Linux.
3. Na primeira vez ele pergunta seu nome e seu e-mail e abre o navegador para
   você escolher a senha. Das outras vezes, só sobe.
4. Passe aos alunos o endereço que aparece na janela, como
   `http://192.168.0.10:8080`, e o código da turma.

A pasta traz o `gandr`, o editor, os exercícios do banco e um
`LEIA-ME.txt` com o que fazer nos avisos do Windows e do macOS, no firewall e
em redes que separam os aparelhos. As contas, as turmas e as notas ficam em
`dados`, na mesma pasta, com uma cópia por dia.

Por trás está `gandr turmas iniciar`, que escreve o `turmas.toml` na primeira
vez. `--porta 8090` troca a porta, `--so-neste-computador` não aceita outros
computadores e `--sem-abrir` não abre o navegador. Com `endereco` em
`localhost`, os links levam o endereço do computador na rede, descoberto cada
vez que o servidor sobe; para um endereço fixo, escreva ele no `turmas.toml`.

O pacote fala HTTP, sem cifra: serve para uma rede em que você confia. Para
deixar as turmas na internet, siga a montagem abaixo, com HTTPS na frente.

Quem mexe no Gandr monta o pacote com
`sh crates/gandr_turmas/pacote/montar.sh`, confere com `conferir.sh`, na mesma
pasta, e roda uma aula inteira no navegador com
`node web/testes/turmas-na-rede.mjs`.

Para a primeira semana, há um [roteiro de cinco dias](turma-pequena.md) com as
tarefas, os programas e a ficha de observação.

## Montar o servidor

1. Monte o editor web (a tela de turmas vem junto):

   ```sh
   sh web/montar.sh
   ```

2. Gere a configuração e ajuste o `endereco` para o endereço público do
   servidor:

   ```sh
   gandr turmas exemplo > turmas.toml
   ```

   Para testar no próprio computador, gere o arquivo na raiz do repositório
   já com o endereço local. Ele sobe como está, com o exercício soma de
   `exemplos/exercicios`:

   ```sh
   gandr turmas exemplo --endereco http://localhost:8080 > turmas.toml
   ```

3. Crie a conta do primeiro professor. O comando mostra um link de primeiro
   acesso, que vale por 24 horas e uma vez só; quem abre o link escolhe a
   senha e já entra:

   ```sh
   gandr turmas professor --config turmas.toml --nome "Ana Souza" --email ana@faculdade.br
   ```

4. Suba o servidor:

   ```sh
   gandr turmas servir --config turmas.toml
   ```

   A raiz (`/`) leva para a tela de turmas, em `/editor/turmas.html`.

Quem esqueceu a senha pede um link novo na tela de entrar, quando o servidor
tem `[email]` (veja [E-mail](#e-mail)). Sem e-mail, o link sai pelo terminal
do servidor e vale por uma hora:

```sh
gandr turmas senha --config turmas.toml --email ana@faculdade.br
```

## Turma de demonstração

Para ver as telas cheias antes de ter uma turma de verdade, monte a turma de
demonstração. O dono é um professor que já tem conta:

```sh
gandr turmas demonstracao --config turmas.toml --professor ana@faculdade.br
```

Ela se chama "Algoritmos I, turma A (demonstração)" e usa os exercícios de
`exemplos/exercicios` (soma, prova_maior e notas), copiados para a pasta da
turma. Rode o comando da raiz do repositório ou diga a pasta em
`--exercicios`. Vêm 16 alunos fictícios e três atividades:

- **Lista 1, soma de uma lista:** encerrada, 3 tentativas e 20% de desconto
  no atraso. Tem respostas certas, erros de compilação, laço infinito, função
  proibida, segundas tentativas e uma entrega atrasada;
- **Prova 1, maior número:** peso 2, com 15 alunos, uma falta, tentativa de
  colar e saída da janela;
- **Lista 2, média da turma:** aberta, com algumas entregas e alunos travados
  no mesmo erro.

As entregas passam pela mesma correção automática do servidor. Também ficam
notas alteradas pelo professor, com o histórico, dicas e o registro da turma.

Os alunos entram com os e-mails `@demonstracao.invalid` que o comando mostra
e com uma senha que ele sorteia e imprime só nesse modo; o domínio
`.invalid` nunca recebe e-mail. Rodar de novo troca a demonstração anterior
por uma nova (com outra senha), sem duplicar. Para só apagar:

```sh
gandr turmas demonstracao --config turmas.toml --apagar
```

O comando só mexe na turma com "(demonstração)" no título e nas contas
`@demonstracao.invalid`, e se recusa a apagar se alguém de verdade entrou
nela. Se o servidor já estava rodando, suba de novo para ele ler os
exercícios da turma.

## Turmas

O professor cria a turma com nome, disciplina e período. Ela já sai com um
código de 6 letras (sem I nem O, para não confundir com 1 e 0) que vale por
14 dias. Na página da turma ele:

- copia o link `.../turmas.html#turma=KQ7X2M` ou só o código, escolhe a
  validade do próximo (7 a 180 dias), desliga as entradas sem trocar o código
  ou gera outro, o que derruba o anterior na hora;
- importa a lista da secretaria: um CSV com nome, e-mail e matrícula
  (vírgula ou ponto e vírgula, cabeçalho opcional, até 500 linhas). Quem já
  tem conta entra direto; os outros ganham um convite de 30 dias preso ao
  e-mail da lista, e a tela mostra os links para copiar um a um ou todos de
  uma vez;
- edita a matrícula de cada aluno, vê o último acesso, tira alunos da turma
  e gera para quem esqueceu a senha um link de senha nova de uma hora;
- convida outro professor para dar aula junto (link de 7 dias, que serve para
  conta nova ou para a que a pessoa já tem);
- gera a chave do app, que liga o app do Gandr do computador do professor ao
  painel desta turma. A chave aparece uma vez; o banco guarda só o resumo;
- muda nome, disciplina e período e arquiva a turma no fim do período. Na
  turma arquivada ninguém entra, o código e as chaves param e nada se apaga.

## Atividades

Na seção Atividades da turma, o professor publica:

- **Exercício**: um exercício do banco da turma (os `[[exercicio]]` do
  `turmas.toml` e os que o professor cria no painel), com título, abertura,
  prazo, nota máxima (até 1000) e limite de tentativas (0 é sem limite, até
  100) e peso na média (0 deixa fora, até 100). Depois do prazo, a atividade fecha ou aceita entrega atrasada com um
  desconto de 0 a 100% da nota. Vale a melhor tentativa: a nota é a fração
  dos testes ocultos que passaram vezes a nota máxima, menos o desconto
  quando a entrega veio atrasada.
- **Prova**: questões escolhidas do banco, com início e fim, ordem diferente
  para cada aluno e bloqueio de colar código de fora. Vale a última entrega
  de cada questão; a nota é a média das questões vezes a nota máxima. O aluno
  termina a prova quando quiser, e depois dela não entrega mais.

O título, as datas, a nota, o peso, as tentativas e o atraso mudam depois de
publicada; trocar o exercício pede outra atividade. Apagar a atividade apaga
as entregas dela e as notas alteradas nela, com o histórico. Abrir como aluno mostra a atividade como o aluno vê; o que
o professor entrega ali corrige, mas não fica guardado.

O aluno vê as atividades na página da turma, com a situação (abre em, aberta
até, prazo passou, encerrada), as tentativas feitas e a nota, e abre cada uma
no editor (`/editor/index.html?atividade=ID`). Lá ele roda os testes públicos
quantas vezes quiser e usa Entregar: a nota sai na hora, com os testes
ocultos que passaram, a melhor nota e as tentativas que restam.

As correções entram numa fila com `corretores` vagas ao mesmo tempo (seção
`[servidor]`, de 1 a 256; sem a linha, os núcleos do computador menos um). Quem chega com a fila
cheia espera a vez, sem derrubar o servidor.

## Notas

Cada aluno tem uma média de 0 a 10. Cada atividade entra com o peso que o
professor deu (1 por padrão; 0 deixa fora): a média é a soma de
`peso × nota / nota máxima` dividida pela soma dos pesos, vezes 10, com duas
casas. Uma atividade conta quando o aluno já tem nota nela ou quando ela
encerrou; encerrada sem entrega conta zero. Atividade aberta e ainda sem
entrega não puxa a média para baixo.

O professor altera uma nota na aba Notas do painel, com um motivo de 3 a 300
caracteres. A nota alterada vale no lugar da nota automática até ele voltar à
nota automática (também com motivo). Cada mudança fica no histórico com a
nota de antes, a nova, o motivo, quem mudou e quando. O aluno vê a nota que
vale e o motivo.

Da aba Notas saem:

- **Planilha do Excel** (`.xlsx`), com a aba Notas e a aba Notas alteradas pelo professor.
- **CSV** com ponto e vírgula e vírgula decimal, que o Excel em português abre
  direto: uma linha por aluno, uma coluna por atividade com o peso e a nota
  máxima no cabeçalho, a média no fim e a média da turma na última linha.
- **PDF** em A4 deitado, para imprimir e assinar; o asterisco marca a nota
  alterada pelo professor.
- **Backup da turma**: um `.zip` com `turma.json` (turma, membros,
  atividades, provas, notas, histórico, dicas), `entregas.json` com o código
  de cada entrega, as notas em CSV e na planilha, os exercícios da turma e um
  `LEIA-ME.txt`.

## Área do aluno

Na página da turma o aluno vê, além das atividades:

- **Minhas notas**: a média, a nota de cada atividade, o peso, se já conta
  na média e, quando o professor mudou a nota, o motivo.
- **Minhas entregas**: cada envio com a nota, que abre no teste de mesa do
  editor com o código entregue.
- **Dicas do professor**, quando houver.

Em Minhas turmas, **Próximos prazos** junta as atividades que ainda aceitam
entrega em todas as turmas em que a conta é aluna, pela data do prazo.

## Painel da turma

O botão Painel da turma abre `/editor/painel.html?turma=ID` com a sessão da
conta: livro de notas, atividades, alunos, onde os alunos travam, dicas,
banco de exercícios, provas, relatórios e similaridade entre respostas. As
abas Atividades e Alunos são as mesmas telas da página da turma, e funcionam
também no app do computador. Só
professores da turma entram; o app do Gandr no computador continua entrando
pela chave do app.

## Aparência da turma e fotos

Em Configurações, no painel, o professor põe a logo da escola ou da
faculdade (com uma segunda versão para o tema escuro, se a primeira sumir no
fundo escuro), escolhe a capa da turma entre as da galeria do Gandr (desenhos
feitos de estruturas de verdade: árvore de busca, ordenação, busca em largura,
pilha de chamadas, tabela da programação dinâmica e fila circular) ou envia
uma imagem e ajusta a posição, e define a cor de destaque, que pode vir da
logo. A prévia mostra a tela de entrada, o cartão na lista de turmas e o menu
do professor, no claro e no escuro. As cores de situação (erro, nota máxima,
falta corrigir) não mudam. A logo e a capa aparecem na entrada pelo código, na
lista de turmas, no topo da turma e no menu do professor.

Cada conta pode ter uma foto, opcional; sem foto aparecem as iniciais. O aluno
põe e tira a sua em Meus dados ou na turma. O professor também põe ou tira a
foto de um aluno da turma e importa várias de uma vez pela matrícula (o nome
do arquivo é a matrícula, como `2026021001.jpg`). Quem vê a foto: a própria
pessoa e os professores das turmas em que ela está. Os colegas só veem se a
turma permitir (desligado por padrão; deixe desligado em turma com menores de
idade) e o aluno quiser. A foto do professor aparece para a turma.

As imagens ficam no banco do servidor, entram na cópia diária e não saem
dele. O navegador redesenha a imagem antes de enviar (o que já tira a
localização e os outros dados escondidos e converte SVG em PNG); o servidor
só aceita PNG e JPEG, confere o tipo pelo conteúdo, limita o tamanho (foto
400 KB, logo 700 KB, capa 1,5 MB, até 4096 pixels de lado) e tira de novo os
pedaços com metadados (EXIF, XMP, IPTC, comentários e textos do PNG). A foto
aparece em Meus dados e some quando a conta é excluída.

## Entrar na turma

O aluno entra de três jeitos: pelo link ou código da turma, criando a conta
ali mesmo ou entrando com a que já tem; pelo convite da lista; ou digitando o
código em Minhas turmas. O código só faz aluno: uma conta de professor que
tenta usá-lo recebe a orientação de pedir um convite de professor.

## Convites para o servidor

Fora das turmas, o professor ainda gera convites que criam uma conta de
professor sem turma. Cada link vale por 7 dias e cria uma conta só. A lista
de convites abertos fica na página da conta.

## E-mail

Com a seção `[email]` em `turmas.toml`, o servidor manda por e-mail:

- o convite de cada pessoa da lista importada (ou o aviso de que ela entrou,
  quando já tinha conta), se o professor deixar ligado "Avisar os alunos por e-mail";
- o link de senha nova que o professor gera para um aluno;
- o convite de professor da turma, quando o professor escreve o e-mail;
- o link de senha nova pedido em "Esqueci a senha" na tela de entrar;
- o aviso de prazo, `aviso_de_prazo_horas` antes do fim (24 por padrão), só
  para quem ainda não entregou. Cada aluno recebe um aviso por atividade.

```toml
[email]
servidor = "smtp.escola.edu.br"
porta = 587
seguranca = "starttls"        # starttls, tls ou nenhuma
usuario = "turmas@escola.edu.br"
senha_ambiente = "GANDR_SMTP_SENHA"
remetente = "Turmas do Gandr <turmas@escola.edu.br>"
```

O envio usa o `curl` da máquina. A senha do SMTP nunca fica no arquivo: o
servidor lê a variável de ambiente que `senha_ambiente` nomeia. Os e-mails
entram numa fila no banco e saem em segundo plano; quem falha tenta de novo
mais tarde, e a última falha aparece em `/saude`.

Para testar sem SMTP, `modo = "arquivo"` com `pasta = "saida"` grava cada
e-mail como um arquivo `.eml` nessa pasta.

"Esqueci a senha" responde sempre a mesma coisa, exista a conta ou não. São
no máximo 3 pedidos por e-mail e 20 por endereço de rede em 15 minutos.

`senha_arquivo = "/caminho/smtp.senha"` no lugar de `senha_ambiente` lê a senha
de um arquivo que só o usuário do servidor lê.

### E-mail pela tela

Sem `[email]` no `turmas.toml`, um professor configura o e-mail em
**E-mail do servidor**, na página de turmas: escolhe Google, Microsoft 365 ou
o servidor da instituição (cada um com o que pedir à TI), preenche, salva e usa
**Testar a conexão** (confere o servidor, o usuário e a senha, sem enviar
e-mail) e **Enviar teste** para um endereço. Os erros do servidor
de e-mail aparecem em português, com o texto original entre parênteses.
**Modo de teste** grava cada e-mail como `.eml` em `dados/emails-de-teste` e
não envia nada. Com `[email]` no arquivo, a tela só mostra e testa.

Como a senha fica guardada: em `dados/segredos/smtp.senha`, com permissão 0600
numa pasta 0700, gravada num arquivo temporário e trocada de uma vez. Ela não
entra no banco, no registro de ações, nas cópias de segurança nem em nenhuma
resposta da API; a tela mostra só a data em que foi guardada. Trocar os outros
campos sem digitar a senha mantém a atual, e **Apagar a configuração** apaga o
arquivo. Na hora de enviar, o `curl` recebe a senha num arquivo de configuração
temporário (0600), nunca na linha de comando. O padrão é de 20 e-mails por
minuto, ajustável na tela.

A Microsoft anunciou o fim do usuário e senha no SMTP do Microsoft 365 no fim
de janeiro de 2027; depois disso, use o servidor da instituição.

## Mensagens

Em **Mensagens**, na mesa do professor:

- **Aviso** (sem resposta) ou **mensagem que aceita resposta**. A resposta do
  aluno chega só para os professores da turma, aqui e no e-mail deles.
- **Para**: a turma toda ou quem está numa situação (não entregou a atividade,
  entregou atrasado, sem nota, nota abaixo ou acima de um valor, não abriu a
  atividade, usou todas as tentativas, sem acessar há N dias) ou alunos
  escolhidos. Os nomes aparecem antes de enviar, cada um com um X para tirar.
- **Campos** trocam pelo dado de cada aluno: primeiro nome, nome, turma,
  atividade, prazo, link da atividade, professor, dias sem acessar, último erro,
  tentativas e nota. No assunto, entre chaves (`{atividade}`). A nota só vai no
  e-mail com **Mostrar a nota no e-mail** ligado. Se falta o dado de um aluno e
  o campo não tem texto de reserva, ele não recebe, e a prévia avisa antes.
- **Modelos**: dez prontos do Gandr (lembrete de prazo, não entregou, prazo
  prorrogado, nota publicada e outros) e os do professor, desta turma ou de
  todas. Depois de mexer num modelo, **Voltar ao original** desfaz.
- **Prévia** como o e-mail chega, no computador e no celular, claro e escuro,
  só o texto e a linha da caixa de entrada, aluno por aluno, e **Enviar um
  teste para mim**.
- O rascunho é salvo automaticamente. **Enviar** mostra quantos recebem e dá 10 segundos
  para desfazer; **Agendar** sugere hoje às 18h, amanhã e segunda às 8h ou
  outra hora, e dá para cancelar até lá.
- Cada aluno recebe a sua cópia, só com o próprio endereço. O acompanhamento
  mostra, aluno por aluno, quem leu no Gandr, o e-mail enviado, aguardando
  envio, não chegou (com o motivo em português) ou ficou sem dado, e **Reenviar
  para quem não recebeu**. Só conta como lida quando o aluno abre no Gandr.
- **Automáticas** (começam desligadas): lembrete 24 horas antes do prazo, prazo
  encerrado que aceita atraso, aluno sem acessar o Gandr há 7 dias e boas-vindas
  a quem entra. **Ver quem receberia** mostra a lista sem enviar nada. Cada
  aluno recebe no máximo 2 automáticas por dia.

O aluno vê os avisos e as mensagens na página da turma, responde onde é
permitido e abre uma conversa em **Falar com o professor**. O comentário que o
professor escreve ao dar a nota vira uma conversa na entrega.

## Notificações

O sino, na página de turmas e na coluna da mesa, mostra quantas há sem ler e
atualiza na hora (a página espera a próxima novidade). O painel do sino e a página
**Notificações** (atalho `G N` na mesa) têm Tudo, **Precisa de você** e
Arquivadas, filtros por turma e por tipo, grupos de hoje, ontem, da semana e
antes, ler e arquivar com desfazer e as teclas `J` `K` `Enter` `E` `U` e
`Shift U`. Várias do mesmo tipo juntam numa só ("5 entregas na Lista 2"), e o
clique leva ao lugar exato. Durante uma prova, o aluno só vê o que é da prova.

Do professor: mensagem ou resposta de aluno, entrega, entrega para corrigir,
erro de muitos, alerta de prova, aluno que entrou, mensagem agendada enviada,
e-mail que não chegou e mensagem automática enviada. Do aluno: aviso, mensagem,
comentário do professor, dica, atividade nova, prazo perto do fim, prazo que mudou, comprovante de
entrega e prova.

Em **Preferências**, cada tipo vai para o Gandr e o e-mail, só o Gandr, o
resumo do dia ou nada, e cada turma pode ter as suas escolhas ou ficar
silenciada. O e-mail sai se a notificação ficar 10 minutos sem ler (ou na hora,
se a pessoa preferir), espera o fim do horário de descanso (22h às 7h por
padrão), menos prazo e prova. O resumo do dia sai na hora escolhida e só se
houver algo. Mensagem de prova, prazo que mudou, comprovante de entrega e
falha de envio não desligam. O aviso do navegador só liga quando a pessoa pede.
Cada e-mail tem um link para mudar o que recebe e o cabeçalho para sair com um
clique. As notificações ficam 90 dias e entram em "Meus dados" e na exclusão
da conta.

## Instituições

Um servidor pode atender mais de uma faculdade. Cada professor pertence a uma
instituição, e cada turma fica na instituição de quem a criou. Um convite de
professor da turma não vale para um professor de outra instituição. Sem
nenhuma instituição criada, tudo funciona como antes.

```sh
gandr turmas instituicao criar --config turmas.toml --nome "UERJ"
gandr turmas instituicao listar --config turmas.toml
gandr turmas professor --config turmas.toml --nome "Ana Souza" --email ana@uerj.br --instituicao 1
```

Para um professor que já existe, `--instituicao` só troca a instituição dele.

## Cópia diária

```toml
[backup]
pasta = "dados/backups"
hora_utc = 6
manter = 14
```

Uma vez por dia, depois de `hora_utc`, o servidor copia o banco e os
exercícios criados pelo painel para uma pasta `gandr-AAAA-MM-DD` dentro de
`pasta`, e apaga as cópias mais antigas que passam de `manter`. A cópia do
banco é feita com o servidor no ar, sem travar ninguém.

Para voltar uma cópia:

1. pare o servidor;
2. copie `gandr-AAAA-MM-DD/turmas.sqlite` para `dados/turmas.sqlite` e a
   pasta `gandr-AAAA-MM-DD/exercicios` para `dados/exercicios`;
3. suba o servidor de novo.

## Saúde do servidor

`GET /saude` responde em JSON, sem precisar de sessão, para um monitor externo
ou para quem cuida da máquina:

```json
{
  "ok": true,
  "versao": "1.0.0",
  "no_ar_ha_segundos": 5400,
  "banco": true,
  "correcoes": {"ocupadas": 1, "limite": 4, "processo_a_parte": true},
  "emails": {"pendentes": 0, "falhas": 0, "enviados": 37, "ultimo_erro": null},
  "backup": {"nome": "gandr-2027-03-02", "bytes": 1843200, "copias": 14}
}
```

Com o banco fora do ar, `ok` vem `false` e o código é 503. `emails` e
`backup` vêm `null` quando a seção não está ligada.

## Correção em processo à parte

Cada entrega é corrigida num processo próprio (`gandr turmas corrigir-um`),
com limite de processador, de memória (no Linux) e de tempo. Um programa de
aluno que trava ou come a memória derruba só o próprio processo, nunca o
servidor. Os limites ficam em `[correcao]`:

```toml
[correcao]
isolar = true
cpu_segundos = 20
memoria_mb = 2048
tempo_segundos = 30
```

Passou do tempo, a entrega volta com a nota zero e o motivo.

## Privacidade e LGPD

Quem cria conta aceita os termos de uso e a política de privacidade na mesma
tela, com o texto ao alcance de um clique. O aceite fica guardado com a versão
e a data.

```toml
[privacidade]
termos = "termos.md"
politica = "privacidade.md"
contato = "privacidade@escola.edu.br"
versao = "2027-1"
```

Sem os arquivos, valem os textos que vêm com o Gandr. Ao trocar a `versao`,
todos veem os termos novos na próxima entrada e aceitam de novo.

Em Minhas turmas, o botão "Meus dados" baixa tudo o que o servidor guarda da
conta num arquivo JSON (`meus-dados.json`): a conta, as turmas, as entregas
com o código, as notas do professor, os eventos do editor, as dicas e o endereço da foto. O aluno também exclui a própria conta
ali, confirmando a senha; somem a conta, as entregas, as notas, os eventos, as
dicas, as sessões, a foto e as respostas guardadas. A conta de professor só sai pelo terminal, porque as
turmas dela têm outros alunos:

```sh
gandr turmas conta excluir --config turmas.toml --email ana@faculdade.br
```

## Registro da turma

A aba Registro do painel mostra quem mudou o que na turma e quando: atividades
publicadas, mudadas ou apagadas, alunos importados ou tirados, código novo,
chave do app, notas alteradas e arquivamento. A lista guarda as 300 ações mais
recentes.

## Segurança

- Senhas guardadas com Argon2id, com sal aleatório por conta; mínimo de 8 e
  máximo de 256 caracteres.
- Sessão de 30 dias num cookie `HttpOnly` e `SameSite=Lax`; com endereço
  `https`, o cookie se chama `__Host-gandr` e só anda por HTTPS. O banco guarda
  só o resumo SHA-256 do código da sessão, dos convites e dos links de senha.
- Todo pedido que muda algo exige `Content-Type: application/json`, a mesma
  origem do `endereco` e, com sessão aberta, o cabeçalho `X-Gandr-Csrf`.
- Cinco senhas erradas para o mesmo e-mail, ou 30 do mesmo endereço de rede,
  bloqueiam novas tentativas por 15 minutos. A resposta para e-mail
  inexistente leva o mesmo tempo da resposta para senha errada.
- Trocar a senha fecha as outras sessões da conta.
- 30 códigos de turma errados do mesmo endereço de rede bloqueiam novas
  tentativas por 15 minutos, para ninguém varrer os códigos.
- Só professores da turma mexem nela; o servidor confere o papel em cada
  pedido. Tirar um aluno nunca tira um professor, e entrar pelo código nunca
  rebaixa quem já é professor.
- Convite da lista só vale para o e-mail da lista. Um convite novo para o
  mesmo e-mail derruba o anterior.
- Atividade só abre para quem está na turma; fora do horário, sem
  tentativas ou com a prova terminada, a entrega volta recusada com o código
  E2203 e o motivo.
- A chave do app deixa de valer quando a turma é arquivada ou quando o
  professor que a gerou sai da turma.
- As respostas da API vão com `Cache-Control: no-store`, `X-Frame-Options:
  DENY` e `Referrer-Policy: no-referrer`; a tela tira o código do link da
  barra de endereço assim que o lê.

Atrás de um proxy reverso (nginx ou Caddy), o servidor lê o endereço de rede do
aluno no último item de `X-Forwarded-For`, e só quando o pedido vem do próprio
computador (`127.0.0.1` ou `::1`).

## A API

A tela usa a API em `/conta/api/`, em JSON:

| Pedido | Para quê |
|---|---|
| `GET eu` | conta da sessão e token anti-CSRF (401 sem sessão) |
| `POST entrar` `{email, senha}` | abre a sessão (429 quando bloqueado) |
| `POST sair` | fecha a sessão |
| `POST senha` `{atual, nova}` | troca a senha |
| `POST senha/esqueci` `{email}` | manda o link de senha nova por e-mail (503 sem `[email]`) |
| `GET servidor` | nome do servidor, se tem e-mail, versão dos termos e contato |
| `GET termos`, `POST termos/aceitar` | termos e política; aceita a versão atual |
| `GET dados` | baixa os dados da conta (`meus-dados.json`) |
| `POST excluir` `{senha}` | exclui a conta de aluno (403 para professor) |
| `GET convite?codigo=` | confere um convite |
| `POST convite/aceitar` `{codigo, nome, email, senha, aceito}` | cria a conta do convite |
| `GET convites`, `POST convites` `{papel, email}` | convites do professor; com `email`, manda o convite |
| `GET senha/link?codigo=`, `POST senha/link` `{codigo, senha}` | primeiro acesso e senha nova |
| `GET turmas`, `POST turmas` `{titulo, disciplina, periodo}` | turmas da conta; cria uma turma |
| `GET turmas/{id}` | detalhes e atividades: o professor recebe membros, código, convites e chaves |
| `GET turmas/{id}/atividades` | atividades; para o aluno, tentativas e nota |
| `GET turmas/{id}/minhas` | o aluno: média, notas com motivo, entregas sem o código e dicas |
| `GET turmas/{id}/entregas/{n}` | o aluno: uma entrega dele com o código (404 para a de outro) |
| `GET prazos` | atividades que ainda aceitam entrega nas turmas em que a conta é aluna |
| `GET turmas/{id}/catalogo` | exercícios que a turma pode usar (professor) |
| `POST turmas/{id}/atividades` `{tipo, exercicio, titulo, abre, prazo, nota_maxima, peso, tentativas, aceita_atraso, desconto}` | publica; na prova, `{questoes, inicio, fim, aleatoria, bloquear_colar}` |
| `POST turmas/{id}/atividades/{n}/editar`, `.../apagar` | muda ou apaga a atividade |
| `POST turmas/{id}/dados` | muda nome, disciplina e período |
| `POST turmas/{id}/codigo` `{dias}`, `POST turmas/{id}/codigo/ativo` `{ativo}` | gera outro código; liga ou desliga |
| `POST turmas/{id}/alunos/importar` `{csv, enviar}` | importa a lista; com `enviar`, manda os convites por e-mail |
| `POST turmas/{id}/alunos/matricula` `{conta, matricula}`, `.../remover` `{conta}`, `.../senha` `{conta, enviar}` | matrícula, tirar da turma, link de senha |
| `POST turmas/{id}/convite-professor` `{email}` | convite de professor da turma; com `email`, manda por e-mail |
| `POST turmas/{id}/chave-app`, `.../chave-app/apagar` `{id}` | chave do app |
| `POST turmas/{id}/arquivar` `{arquivada}` | arquiva ou desarquiva |
| `GET turma/codigo?codigo=` | confere um código (429 depois de muitos errados) |
| `POST turma/entrar` `{codigo}`, `POST turma/criar-conta` `{codigo, nome, email, senha, aceito}` | entra com a conta aberta; cria a conta de aluno |
| `POST convite/usar` `{codigo}` | usa um convite de turma com a conta aberta |

O editor fala com `/atividade/api/`, com a mesma sessão; os `POST` levam
`X-Gandr-Csrf`:

| Pedido | Para quê |
|---|---|
| `GET info?atividade=` | atividade, papel, turma, tentativas e melhor nota |
| `GET exercicio?atividade=[&questao=]` | exercício no formato do editor |
| `POST entregar?atividade=[&questao=]` | corrige o código e guarda a entrega com a nota |
| `POST evento?atividade=[&questao=]` | execução, teste, erro, colagem ou saída da janela |
| `GET dicas?atividade=` | dicas novas do professor |
| `GET prova?atividade=`, `POST prova/terminar?atividade=` | questões da prova; termina a prova |

O painel usa `/painel/api/` com a turma em `?turma=` (veja
[painel-do-professor.md](painel-do-professor.md)); `GET registro` devolve as
ações da turma.

`GET /saude` fica fora das APIs e não pede sessão.

## O `lti.toml` antigo

O Gandr deixou o LTI: `gandr lti` não existe mais e o servidor recusa a
configuração antiga com `[ferramenta]` e `[[plataforma]]`, explicando a troca
(erro E2200). Troque `[ferramenta]` por `[servidor]` e apague as
`[[plataforma]]`. O banco antigo continua valendo: as turmas e as notas que
vieram do Moodle ficam no arquivo, só para consulta.
