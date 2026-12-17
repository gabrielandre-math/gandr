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
| 3 | atividades e entregas; a ligação com Moodle e LTI sai | a seguir |
| 4 | painel por turma, notas e área do aluno | depois |
| 5 | e-mail (SMTP), cópia de segurança, saúde do servidor e LGPD | depois |

## Começar

1. Monte o editor web (a tela de turmas vem junto):

   ```sh
   sh web/montar.sh
   ```

2. Gere a configuração e ajuste o `endereco` para o endereço público do
   servidor:

   ```sh
   gandr turmas exemplo > turmas.toml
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

Quem esqueceu a senha recebe um link novo pelo terminal do servidor, que vale
por uma hora (o envio por e-mail entra na fase 5):

```sh
gandr turmas senha --config turmas.toml --email ana@faculdade.br
```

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

O aluno entra de três jeitos: pelo link ou código da turma, criando a conta
ali mesmo ou entrando com a que já tem; pelo convite da lista; ou digitando o
código em Minhas turmas. O código só faz aluno: uma conta de professor que
tenta usá-lo recebe a orientação de pedir um convite de professor.

## Convites para o servidor

Fora das turmas, o professor ainda gera convites que criam uma conta de
professor sem turma. Cada link vale por 7 dias e cria uma conta só. A lista
de convites abertos fica na página da conta.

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
| `GET convite?codigo=` | confere um convite |
| `POST convite/aceitar` `{codigo, nome, email, senha}` | cria a conta do convite |
| `GET convites`, `POST convites` `{papel}` | convites do professor |
| `GET senha/link?codigo=`, `POST senha/link` `{codigo, senha}` | primeiro acesso e senha nova |
| `GET turmas`, `POST turmas` `{titulo, disciplina, periodo}` | turmas da conta; cria uma turma |
| `GET turmas/{id}` | detalhes: o professor recebe membros, código, convites e chaves |
| `POST turmas/{id}/dados` | muda nome, disciplina e período |
| `POST turmas/{id}/codigo` `{dias}`, `POST turmas/{id}/codigo/ativo` `{ativo}` | gera outro código; liga ou desliga |
| `POST turmas/{id}/alunos/importar` `{csv}` | importa a lista |
| `POST turmas/{id}/alunos/matricula` `{conta, matricula}`, `.../remover` `{conta}`, `.../senha` `{conta}` | matrícula, tirar da turma, link de senha |
| `POST turmas/{id}/convite-professor` | convite de professor da turma |
| `POST turmas/{id}/chave-app`, `.../chave-app/apagar` `{id}` | chave do app |
| `POST turmas/{id}/arquivar` `{arquivada}` | arquiva ou desarquiva |
| `GET turma/codigo?codigo=` | confere um código (429 depois de muitos errados) |
| `POST turma/entrar` `{codigo}`, `POST turma/criar-conta` `{codigo, nome, email, senha}` | entra com a conta aberta; cria a conta de aluno |
| `POST convite/usar` `{codigo}` | usa um convite de turma com a conta aberta |

## O `lti.toml` antigo

Até a fase 3, o mesmo servidor ainda aceita o `lti.toml` com `[ferramenta]` e
as plataformas LTI 1.3 ([lti.md](lti.md)); o lançamento passou de `/` para
`/lti`. `gandr lti servir` continua funcionando com o mesmo código.
