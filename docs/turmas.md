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
| 2 | turmas, alunos e convite com código para a turma | a seguir |
| 3 | atividades e entregas; a ligação com Moodle e LTI sai | depois |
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

## Convites

Dentro da tela, o professor gera links de convite para outro professor ou para
um aluno. Cada link vale por 7 dias e cria uma conta só: quem abre informa
nome, e-mail e senha. A lista de convites abertos fica na mesma tela.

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
| `GET turmas` | turmas da conta (vazio até a fase 2) |

## O `lti.toml` antigo

Até a fase 3, o mesmo servidor ainda aceita o `lti.toml` com `[ferramenta]` e
as plataformas LTI 1.3 ([lti.md](lti.md)); o lançamento passou de `/` para
`/lti`. `gandr lti servir` continua funcionando com o mesmo código.
