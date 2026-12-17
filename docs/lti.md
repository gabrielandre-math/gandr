# Gandr no Moodle, no Canvas e no Blackboard (LTI 1.3)

Com `gandr lti servir`, o editor web do Gandr abre dentro de uma atividade da
plataforma de ensino. O aluno clica na atividade, o editor aparece já com o
exercício (enunciado, código inicial e testes públicos), ele resolve, testa e
clica em **Entregar**. O servidor corrige a resposta com o mesmo corretor do
`gandr corrigir` (caixa de areia, testes ocultos, funções proibidas, rubrica)
e manda a nota para o livro de notas da plataforma. O professor escolhe o
exercício de cada atividade numa lista (Deep Linking).

Tudo é feito pelo próprio Gandr, sem bibliotecas: o login OIDC, a conferência
do id_token (JWT assinado com RS256, conferido com a chave pública da
plataforma), o envio da nota pelo Assignment and Grade Services (AGS, com
token OAuth2 pedido com um JWT assinado pela chave da ferramenta) e o Deep
Linking. Qualquer plataforma com LTI 1.3 serve; este guia mostra o Moodle e o
Canvas passo a passo.

O professor que abre uma atividade do Gandr cai no painel da turma, servido
pelo mesmo servidor: veja [painel-do-professor.md](painel-do-professor.md).

## Como funciona

```
aluno ──> plataforma ──(1) login OIDC──────────> /lti/login
                     <─(2) redireciona para a autorização da plataforma
          plataforma ──(3) id_token assinado───> /lti/lancar
                                                 confere assinatura, iss, aud,
                                                 exp, nonce, state, deployment_id
aluno <──────────────────(4) editor com o exercício (/editor/)
aluno ──(5) Entregar───────────────────────────> /lti/entregar
                                                 corrige com o corretor do Gandr
          plataforma <─(6) token OAuth2 + nota (AGS)
```

Endereços da ferramenta (troque `https://gandr.escola.edu.br` pelo seu):

| Para quê | Endereço |
|---|---|
| URL da ferramenta, redirecionamento e Deep Linking | `https://gandr.escola.edu.br/lti/lancar` |
| Início do login (OIDC) | `https://gandr.escola.edu.br/lti/login` |
| Chaves públicas da ferramenta (JWKS) | `https://gandr.escola.edu.br/.well-known/jwks.json` |
| Configuração pronta para o Canvas | `https://gandr.escola.edu.br/lti/canvas.json` |
| Página com todos esses endereços | `https://gandr.escola.edu.br/` |

## 1. Preparar o servidor

Você precisa de uma máquina com um nome na internet (ou na rede da escola)
que a plataforma e os alunos alcancem, com HTTPS. O `gandr lti servir` fala
HTTP puro e fica atrás de um proxy reverso (nginx ou Caddy) que cuida do
certificado: as plataformas só aceitam ferramentas em `https://`.

1. Instale o Gandr e monte o editor web:

   ```
   sh web/montar.sh
   ```

   O editor fica em `web/dist/`.

2. Instale o programa `curl` (`apt install curl`, `dnf install curl`...). O
   servidor usa o curl para falar `https://` com a plataforma (buscar as
   chaves públicas dela, pedir o token e enviar as notas).

3. Gere as chaves da ferramenta, numa pasta só sua:

   ```
   mkdir -p /srv/gandr && cd /srv/gandr
   gandr lti chaves
   ```

   Isso cria `chaves/ferramenta.json` (a chave privada, só o dono do arquivo
   lê; nunca compartilhe nem coloque no git), `chaves/ferramenta.pem` e
   `chaves/jwks.json` (a chave pública, que a plataforma usa para conferir as
   notas enviadas). O servidor também publica a chave pública em
   `/.well-known/jwks.json`, que é o jeito mais simples de cadastrá-la.

4. Prepare os exercícios, um `exercicio.toml` por exercício (veja
   [`testes-e-corretor.md`](testes-e-corretor.md)). Por exemplo,
   `/srv/gandr/exercicios/soma/exercicio.toml`.

5. Crie o `lti.toml` a partir do exemplo comentado:

   ```
   gandr lti exemplo > lti.toml
   ```

   Preencha a seção `[ferramenta]` agora; a `[[plataforma]]` você completa
   depois de cadastrar a ferramenta na plataforma (passos 2 e 3 abaixo).

   ```toml
   [ferramenta]
   endereco = "https://gandr.escola.edu.br"   # o endereço público, o do proxy
   escutar = "127.0.0.1:8080"                  # onde o servidor escuta
   chave = "chaves/ferramenta.json"
   editor = "/opt/gandr/web/dist"
   entregas = "entregas"                       # cópia de cada resposta entregue
   # exercicio_padrao = "soma"                 # para atividades sem exercício

   [[exercicio]]
   id = "soma"                                 # letras, números, - e _
   arquivo = "exercicios/soma/exercicio.toml"

   [[exercicio]]
   id = "media"
   arquivo = "exercicios/media/exercicio.toml"
   ```

   Caminhos relativos são relativos à pasta do `lti.toml`.

6. Configure o proxy reverso. Com o **Caddy**, que tira o certificado sozinho:

   ```
   gandr.escola.edu.br {
       reverse_proxy 127.0.0.1:8080
   }
   ```

   Com o **nginx** (certificado do Let's Encrypt, por exemplo com o certbot):

   ```nginx
   server {
       listen 443 ssl http2;
       server_name gandr.escola.edu.br;
       ssl_certificate     /etc/letsencrypt/live/gandr.escola.edu.br/fullchain.pem;
       ssl_certificate_key /etc/letsencrypt/live/gandr.escola.edu.br/privkey.pem;

       client_max_body_size 4m;
       location / {
           proxy_pass http://127.0.0.1:8080;
           proxy_set_header Host $host;
           proxy_set_header X-Forwarded-Proto https;
           proxy_read_timeout 60s;
       }
   }
   ```

   Não coloque cabeçalhos `X-Frame-Options` nem `frame-ancestors` que
   impeçam a página de abrir dentro de um quadro: o Moodle e o Canvas mostram
   a ferramenta dentro da página da atividade.

7. Suba o servidor. Para testar:

   ```
   gandr lti servir --config lti.toml
   ```

   Para deixar rodando, um serviço do systemd
   (`/etc/systemd/system/gandr-lti.service`):

   ```ini
   [Unit]
   Description=Gandr LTI 1.3
   After=network.target

   [Service]
   User=gandr
   WorkingDirectory=/srv/gandr
   ExecStart=/usr/local/bin/gandr lti servir --config /srv/gandr/lti.toml
   Restart=on-failure

   [Install]
   WantedBy=multi-user.target
   ```

   ```
   systemctl enable --now gandr-lti
   journalctl -u gandr-lti -f      # uma linha por lançamento e por entrega
   ```

   Abra `https://gandr.escola.edu.br/` no navegador: a página mostra os
   endereços para cadastrar a ferramenta e a lista de exercícios.

## 2. Moodle (4.x)

### Cadastrar a ferramenta (administrador)

1. **Administração do site > Plugins > Módulos de atividade > Ferramenta
   externa > Gerenciar ferramentas > configurar uma ferramenta manualmente**
   (os nomes exatos dos campos variam um pouco entre versões e traduções).
2. Preencha:

   | Campo | Valor |
   |---|---|
   | Nome da ferramenta | Gandr |
   | URL da ferramenta | `https://gandr.escola.edu.br/lti/lancar` |
   | Versão LTI | LTI 1.3 |
   | Tipo de chave pública | URL do conjunto de chaves (Keyset URL) |
   | Conjunto de chaves públicas | `https://gandr.escola.edu.br/.well-known/jwks.json` |
   | URL de início de login | `https://gandr.escola.edu.br/lti/login` |
   | URI(s) de redirecionamento | `https://gandr.escola.edu.br/lti/lancar` |
   | Uso da configuração da ferramenta | Mostrar no seletor de atividades e como ferramenta pré-configurada |
   | Contêiner de lançamento padrão | Incorporar (ou Nova janela) |
   | Suporta Deep Linking (Content-Item Message) | marcado |
   | URL de seleção de conteúdo | `https://gandr.escola.edu.br/lti/lancar` |

3. Em **Serviços**, em *IMS LTI Assignment and Grade Services*, escolha
   "Usar este serviço para sincronização de notas e gerenciamento de colunas".
4. Em **Privacidade**: "Compartilhar o nome de quem lança com a ferramenta":
   Sempre (o nome aparece no arquivo da entrega e no relatório); "Aceitar
   notas da ferramenta": Sempre.
5. Salve. Na lista de ferramentas, clique no ícone de detalhes da
   configuração (a lista com marcadores) do Gandr. O Moodle mostra:

   | Moodle mostra | Vai no `lti.toml` |
   |---|---|
   | ID da plataforma (Platform ID) | `emissor` |
   | ID do cliente (Client ID) | `cliente` |
   | ID de implantação (Deployment ID) | `implantacoes` |
   | URL do conjunto de chaves públicas | `jwks` |
   | URL do token de acesso | `token` |
   | URL de solicitação de autenticação | `autorizacao` |

6. Complete o `lti.toml` e reinicie o servidor:

   ```toml
   [[plataforma]]
   nome = "Moodle da escola"
   emissor = "https://moodle.escola.edu.br"
   cliente = "Xy7kQ2pLmN4vR8s"
   implantacoes = ["3"]
   autorizacao = "https://moodle.escola.edu.br/mod/lti/auth.php"
   token = "https://moodle.escola.edu.br/mod/lti/token.php"
   jwks = "https://moodle.escola.edu.br/mod/lti/certs.php"
   ```

### Criar uma atividade (professor)

1. No curso, **Ativar edição > Adicionar uma atividade ou recurso > Gandr**
   (ou Ferramenta externa > Gandr).
2. Clique em **Selecionar conteúdo**: abre a lista de exercícios do
   `lti.toml`. Escolha um; o Moodle preenche o título, o parâmetro
   `exercicio` e a nota máxima (10).
3. Em **Nota**, confira o tipo "Ponto" e a nota máxima. Salve.

Sem o Deep Linking, dá para dizer o exercício à mão: em **Mostrar mais... >
Parâmetros personalizados**, escreva `exercicio=soma` (o `id` do
`lti.toml`).

O aluno clica na atividade, resolve e clica em **Entregar**; a nota aparece
no livro de notas do Moodle, com o resumo da correção como comentário. Cada
nova entrega substitui a nota anterior.

## 3. Canvas

### Cadastrar a ferramenta (administrador)

1. **Admin > (sua conta) > Developer Keys > + Developer Key > + LTI Key**.
2. Em **Method**, escolha **Enter URL** e cole
   `https://gandr.escola.edu.br/lti/canvas.json` (ou escolha **Paste JSON** e
   cole o conteúdo desse endereço). Em **Redirect URIs**, coloque
   `https://gandr.escola.edu.br/lti/lancar`. Dê um nome à chave (Gandr) e
   salve.
3. Na lista de chaves, mude o estado da nova chave para **ON** e copie o
   número da coluna *Details* (o Client ID).
4. **Admin > (sua conta) > Settings > Apps > View App Configurations > + App**,
   **Configuration Type: By Client ID**, cole o Client ID e instale.
5. Na lista de apps, clique na engrenagem do Gandr > **Deployment Id** e copie.
6. Complete o `lti.toml` e reinicie o servidor. No Canvas da Instructure
   (na nuvem):

   ```toml
   [[plataforma]]
   nome = "Canvas da escola"
   emissor = "https://canvas.instructure.com"
   cliente = "10000000000123"
   implantacoes = ["456:abc123def456"]
   autorizacao = "https://sso.canvaslms.com/api/lti/authorize_redirect"
   token = "https://escola.instructure.com/login/oauth2/token"
   jwks = "https://sso.canvaslms.com/api/lti/security/jwks"
   ```

   Num Canvas de testes, o emissor é `https://canvas.test.instructure.com` (ou
   `https://canvas.beta.instructure.com`). Num Canvas instalado pela própria
   escola, use `https://<seu canvas>/api/lti/authorize_redirect`,
   `https://<seu canvas>/login/oauth2/token` e
   `https://<seu canvas>/api/lti/security/jwks`, com o emissor configurado
   nele (o padrão é `https://canvas.instructure.com`).

### Criar uma tarefa (professor)

1. **Assignments > + Assignment**. Em **Submission Type**, escolha **External
   Tool** e clique em **Find**; escolha Gandr e, na lista, o exercício.
2. Confira os pontos (Points) e publique.

O Canvas mostra o editor na página da tarefa; a nota de cada entrega vai para
o Gradebook.

## 4. Blackboard Learn

O Blackboard cadastra ferramentas LTI 1.3 pelo portal de desenvolvedores da
Anthology: registre uma aplicação com os mesmos endereços da tabela do
começo (login, redirecionamento e JWKS da ferramenta) e o administrador do
Blackboard da escola a habilita com o Application ID. Na `[[plataforma]]`,
`cliente` é o Application ID, `implantacoes` é o Deployment ID que o
Blackboard da escola mostra, e `emissor`, `autorizacao`, `token` e `jwks` são
os endereços que o portal mostra na página da aplicação (o emissor do
Blackboard costuma ser `https://blackboard.com`).

## 5. Entregas, segurança e problemas comuns

- **Cópia das entregas.** Com `entregas = "entregas"`, cada entrega é
  guardada em `entregas/<id do exercício>/<nome-do-aluno>-<código>.gandr`,
  com as linhas `// exercício:` e `// aluno:` no começo. A pasta serve direto
  para `gandr corrigir exercicio.toml entregas/soma/` (relatórios completos,
  planilha) e para `gandr similaridade entregas/soma/`.
- **O que o servidor confere** em cada lançamento: a assinatura do id_token
  com a chave pública da plataforma (só RS256; `none` e algoritmos simétricos
  são recusados), o emissor (`iss`), o cliente (`aud` e `azp`), a validade
  (`exp`, com 5 minutos de tolerância de relógio), o `nonce` (cada um vale uma
  vez), o `state` do login (vale uma vez e por 10 minutos, e também é
  conferido pelo cookie quando o navegador o envia), a versão 1.3.0 e o
  `deployment_id`. A sessão do aluno dura 8 horas; depois disso basta abrir a
  atividade de novo.
- **Lançamento recusado** (página com `erro[E2201]`): a mensagem diz o que não
  bateu. Os casos comuns são `emissor`, `cliente` ou `implantacoes` diferentes
  do que a plataforma mostra, o relógio do servidor errado (use NTP) ou um
  lançamento antigo reaberto pelo botão Voltar do navegador.
- **Nota não enviada** (`erro[E2202]` no editor): a correção aparece para o
  aluno, mas a nota não chegou à plataforma. Confira se o serviço de notas
  está ligado na ferramenta, se a atividade tem nota, se a plataforma tem a
  chave pública da ferramenta e se o servidor alcança a plataforma (com o
  curl instalado). A resposta fica guardada e o aluno pode entregar de novo.
- **`lti.toml` inválido** (`erro[E2200]`): a mensagem diz o campo.
  `gandr explicar E2200`, `E2201` e `E2202` explicam cada erro.
- **Trocar a chave da ferramenta.** `gandr lti chaves --substituir` gera
  outra; quem usa o endereço `/.well-known/jwks.json` não precisa mudar nada
  na plataforma, quem colou a chave PEM precisa colar a nova.

O fluxo inteiro é testado sem internet em
[`crates/gandr_turmas/tests/plataforma_falsa.rs`](../crates/gandr_turmas/tests/plataforma_falsa.rs):
uma plataforma falsa gera as próprias chaves, assina os id_tokens, confere o
JWT com que a ferramenta pede o token e guarda a nota recebida.
