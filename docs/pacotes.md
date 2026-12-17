# Pacotes

Um pacote é uma pasta com um `pacote.toml` e arquivos `.gandr`. Um projeto
declara no `pacote.toml` os pacotes que usa, `gandr pacote instalar` baixa
cada um para o cache e grava a `pacote.trava` com as versões escolhidas, e
o programa importa o pacote pelo nome:

```gandr
importar { média, situação } de "boletim";
importar { conceito } de "boletim/conceitos";
```

O exemplo completo está em [`exemplos/pacotes`](../exemplos/pacotes): o
pacote `boletim` (com testes) e o projeto `app`, que o usa por caminho.

## Criar um pacote

```
gandr pacote novo cores
```

cria a pasta `cores/` com `pacote.toml`, `principal.gandr` (o ponto de
entrada) e um teste em `testes/`. O nome do pacote começa com letra
minúscula e usa só letras minúsculas sem acento, algarismos, `-` e `_`
(até 64 caracteres).

```toml
[pacote]
nome = "cores"
versao = "1.2.0"
descricao = "Nomes de cores para os exemplos"
autores = ["Ana Souza"]
licenca = "MIT"                  # opcional
entrada = "principal.gandr"      # o arquivo de `importar ... de "cores"`
nivel = "algoritmos2"            # opcional: o nível dos arquivos do pacote

[dependencias]
texto-util = "^1.0"

[dependencias-dev]               # só para os testes e exemplos do pacote
apoio = { caminho = "../apoio" }
```

As chaves também valem com acento (`versão`, `descrição`, `licença`,
`nível`, `dependências`), e `ponto_de_entrada` é sinônimo de `entrada`.
O mesmo arquivo continua aceitando as seções da turma (`[turma]`,
`[niveis.nome]`, `[testes]`): um `pacote.toml` pode ser ao mesmo tempo o da
turma e o de um projeto com dependências.

Os outros arquivos da pasta do ponto de entrada são submódulos:
`importar { tons } de "cores/paleta"` carrega `paleta.gandr`. Os arquivos
de um pacote são verificados no nível que o pacote declara (ou no nível
completo), não no nível de quem importa: um pacote pode usar classes por
dentro e ser usado por um programa de Algoritmos 2.

## Dependências

| Forma | Exemplo | Significado |
|---|---|---|
| versão completa | `"1.2.0"` | exatamente 1.2.0 |
| versão parcial | `"1.2"`, `"1"` | 1.2.x, 1.x.x |
| `^` | `"^1.2.0"` | compatível: de 1.2.0 até antes de 2.0.0 (`^0.3.1` vai até antes de 0.4.0) |
| `~` | `"~1.2.0"` | correções: de 1.2.0 até antes de 1.3.0 |
| comparações | `">=1.0, <2.0"` | todas as condições |
| intervalo | `"1.0.0 - 1.4.0"` | de uma versão até outra, inclusive |
| alternativas | `"^1.0 \|\| ^3.0"` | uma ou outra |
| qualquer | `"*"`, `"1.x"` | qualquer versão (da série) |
| caminho | `{ caminho = "../cores" }` | a pasta, sem registro nem soma |
| Git | `{ git = "https://github.com/ana/cores", etiqueta = "v1.2.0" }` | uma etiqueta; também `commit = "a1b2c3d"` ou `ramo = "principal"` |

Versões de pré-lançamento (`2.0.0-beta.1`) só entram quando o requisito cita
uma pré-versão da mesma série, como `"^2.0.0-beta.1"`.

A resolução escolhe uma versão por pacote, a mais nova que atende a todos os
pedidos, e volta atrás quando uma escolha leva a um beco sem saída. Quando
não há saída, a mensagem diz quem pede o quê:

```
erro: não há versão de `base` que atenda a todos os pedidos ao mesmo tempo:
  velho 1.0.0 pede base ^1
  novo 1.0.0 pede base ^2
versões que existem: 1.0.0, 2.0.0
```

## A trava

`pacote.trava` guarda o resultado da resolução: para cada pacote, a versão,
a origem (registro, caminho ou Git com o commit) e a soma SHA-256 do
conteúdo. É gerada pelo `gandr pacote`, sai sempre igual para a mesma
resolução (pacotes em ordem alfabética) e deve ser guardada junto com o
código: quem clonar o projeto instala exatamente as mesmas versões.

`gandr pacote instalar` respeita a trava e só resolve de novo o que o
`pacote.toml` mudou. `gandr pacote atualizar [nomes]` escolhe as versões mais
novas que o `pacote.toml` aceita. `gandr pacote instalar --congelado` falha se
a trava precisar mudar (para a integração contínua).

## Comandos

| Comando | O que faz |
|---|---|
| `gandr pacote novo <nome>` | cria a pasta de um pacote |
| `gandr pacote adicionar <nome>[@versão]` | declara e instala (`--git url` com `--etiqueta`, `--commit` ou `--ramo`; `--caminho pasta`; `--dev`) |
| `gandr pacote remover <nome>` | tira do `pacote.toml` e da trava |
| `gandr pacote instalar [--congelado]` | baixa o que falta e grava a trava |
| `gandr pacote atualizar [nomes]` | passa para as versões mais novas aceitas |
| `gandr pacote árvore` | mostra as dependências em árvore |
| `gandr pacote buscar <termo>` | procura no registro pelo nome e pela descrição |
| `gandr pacote empacotar` | confere o pacote e gera `alvo/pacote/<nome>-<versão>.tar.gz` e a entrada do índice |
| `gandr pacote publicar [--registro endereço]` | publica a versão (veja abaixo) |

`gandr pacotes ...` e os nomes sem acento (`arvore`) também valem. Sem
versão, `adicionar` escolhe a mais nova do registro e grava `^versão`;
`nome@1.2.0` também grava `^1.2.0`, e `nome@~1.2` grava o requisito como
foi escrito.

## Erros ao importar

| Código | Quando |
|---|---|
| E2170 | o pacote não está no `pacote.toml` de quem importa (por exemplo, é dependência de outro pacote) |
| E2171 | está declarado, mas não instalado: falta rodar `gandr pacote instalar` |
| E2172 | a versão da trava não atende mais ao `pacote.toml` |
| E2039 | o submódulo não existe na pasta do pacote |

`gandr explicar E2170` mostra a explicação longa de cada um.

## O registro

Um registro é uma pasta, ou um repositório Git com o mesmo conteúdo:

```
registro/
  registro.toml                        nome e descrição (opcional)
  indice/cores.toml                    as versões de `cores`
  arquivos/cores/cores-1.2.0.tar.gz    o arquivo de cada versão
```

Cada arquivo do índice tem uma tabela `[[versao]]` por versão publicada:

```toml
nome = "cores"

[[versao]]
versao = "1.2.0"
soma = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"
descricao = "Nomes de cores para os exemplos"
dependencias = { texto-util = "^1.0" }
arquivo = "arquivos/cores/cores-1.2.0.tar.gz"
```

- `soma` é o SHA-256 do conteúdo do pacote: um tar sem compressão com os
  arquivos em ordem, sem dono, data nem permissões. Assim a soma não depende
  de quem empacotou nem de quando. `gandr pacote empacotar` calcula a soma e
  escreve a entrada pronta em `alvo/pacote/<nome>-<versão>.indice.toml`.
- `arquivo` aponta para o `.tar.gz` ou para uma pasta com os arquivos do
  pacote (útil para montar um registro à mão).
- No lugar de `arquivo`, `git = "url"` e `etiqueta = "v1.2.0"` apontam para
  uma etiqueta de um repositório; a soma confere o que foi baixado.
- `retirada = true` tira a versão das escolhas novas sem quebrar as travas
  que já a usam.
- Arquivos que começam com `.`, a pasta `alvo/`, a pasta `correcao/` e a
  `pacote.trava` do próprio pacote ficam fora do pacote.

Versões publicadas não mudam: publicar de novo a mesma versão é recusado, e
uma soma que não confere impede a instalação.

### Qual registro

1. a variável `GANDR_REGISTRO` (uma pasta ou o endereço de um repositório);
2. a chave `registro = "..."` de `~/.gandr/config.toml`;
3. o registro padrão, `https://github.com/gabrielandre-math/gandr-registro`.

O registro padrão é um repositório GitHub de índice, no formato acima, que
ainda precisa ser criado. Enquanto ele não existir, use um registro local
(`GANDR_REGISTRO=/caminho/da/pasta`) ou dependências de caminho e Git.

Endereços que começam com `https://`, `http://`, `ssh://`, `git://`,
`git@` ou `file://` são repositórios Git, lidos com o `git` do sistema (que
precisa estar instalado). Qualquer outro endereço é uma pasta.

### Publicar

Num registro que é uma pasta, `gandr pacote publicar` grava o `.tar.gz` e a
entrada do índice direto nela. Num registro Git, o Gandr não envia nada:
prepara em `alvo/publicar/` os arquivos que mudam (o índice com a versão
nova e o `.tar.gz`) e explica como abrir um pedido de junção (PR) no
repositório do índice. Quando o PR é aceito, `gandr pacote adicionar` já
acha a versão nova.

Antes de publicar, o Gandr confere que o pacote tem nome, versão e ponto de
entrada, que todas as dependências vêm do registro (dependências de caminho
e Git não podem ser publicadas) e que elas existem nele.

## O cache

Os pacotes baixados ficam em `~/.gandr/pacotes/<nome>/<versão>/` (no
Windows, `%USERPROFILE%\.gandr\pacotes`), os repositórios Git em
`~/.gandr/git/` e as cópias de registros Git em `~/.gandr/registros/`.
`GANDR_CASA=/outra/pasta` troca a pasta inteira. O cache pode ser apagado a
qualquer hora: `gandr pacote instalar` baixa de novo e confere as somas.

## No corretor

Por padrão o corretor recusa qualquer importação de arquivo (E2131). Um
exercício pode liberar pacotes: com o `pacote.toml` na pasta do exercício
declarando as dependências, a chave

```toml
pacotes_permitidos = ["cores"]
```

do `exercicio.toml` deixa a resposta importar `cores` (e os submódulos
dele). Os outros pacotes continuam recusados, e a caixa de areia só lê os
arquivos dos pacotes. O mesmo vale no modo prova.

## No editor

O servidor de linguagem resolve os pacotes pelo `pacote.toml` e pela trava
do projeto aberto: os erros E2170 a E2172 aparecem no `importar`, e ir para
a definição abre o arquivo dentro do pacote (no cache ou na pasta da
dependência de caminho).
