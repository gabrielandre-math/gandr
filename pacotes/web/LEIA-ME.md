# Pacote `web`

Um framework web pequeno, escrito em Gandr sobre o servidor HTTP do módulo
`rede` (`rede.servirHttp`). Serve para a disciplina de POO e para trabalhos
de fim de curso que precisam de uma página ou de uma API simples: rotas com
parâmetros, respostas em texto, HTML e JSON, modelos de página, arquivos
estáticos, intermediários (middleware), formulários e sessões por cookie.

O código inteiro está nesta pasta, em dois arquivos que o aluno consegue ler:
`principal.gandr` (aplicação, rotas, requisição e resposta) e
`modelos.gandr` (os modelos de página).

## Instalação

No `pacote.toml` do projeto:

```toml
[dependencias]
web = "^0.1"                                  # do registro, quando publicado
# web = { caminho = "../gandr/pacotes/web" }  # ou a pasta, sem registro
```

Depois, `gandr pacote instalar` na pasta do projeto.

## Primeiro exemplo

```gandr
importar { Aplicacao, Requisicao, Resposta, html, json, textoSimples } de "web";

var app = novo Aplicacao();

app.obter("/", req => textoSimples("Olá, mundo!"));

app.obter("/olá/:nome", funcao(req: Requisicao): Resposta {
    retorna html("<h1>Olá, ${req.parametro("nome")}!</h1>");
});

app.obter("/api/soma", funcao(req: Requisicao): Resposta {
    var a = inteiro(req.valorDaConsulta("a", "0"));
    var b = inteiro(req.valorDaConsulta("b", "0"));
    retorna json({"a": a, "b": b, "soma": a + b});
});

app.ouvir(8080);
```

`gandr principal.gandr` sobe o servidor em `http://127.0.0.1:8080`. Ctrl+C
para. Com `app.ouvir(8080, 10)` ele para sozinho depois de dez requisições.

## Rotas

| Método da aplicação | Método HTTP |
|---|---|
| `app.obter(molde, tratador)` | GET (e HEAD, sem o corpo) |
| `app.enviar(molde, tratador)` | POST |
| `app.atualizar(molde, tratador)` | PUT |
| `app.modificar(molde, tratador)` | PATCH |
| `app.remover(molde, tratador)` | DELETE |
| `app.rota(metodo, molde, tratador)` | qualquer outro |

O tratador é uma função `funcao(Requisicao): Resposta`. No molde, um pedaço
que começa com `:` é um parâmetro (`/alunos/:id` casa com `/alunos/7` e
`req.parametro("id")` dá `"7"`), e um `*` no fim pega o resto do caminho
(`/arquivos/*` com `/arquivos/a/b.txt` dá `req.parametro("*") == "a/b.txt"`).
As rotas são testadas na ordem em que foram declaradas. Um caminho que casa
com uma rota de outro método dá 405; um que não casa com nada dá 404, com a
página de `app.nãoEncontrado` (que pode ser trocada).

Os métodos de rota devolvem a própria aplicação, então dá para encadear:

```gandr
app.obter("/", inicio)
   .obter("/sobre", sobre);
```

## A requisição

| Campo ou método | O que é |
|---|---|
| `req.metodo`, `req.caminho` | `"GET"`, `"/alunos/7"` |
| `req.parametro(nome, seAusente)` | parâmetro da rota |
| `req.valorDaConsulta(nome, seAusente)` e `req.consulta` | o que vem depois do `?` |
| `req.cabecalho(nome, seAusente)` e `req.cabecalhos` | cabeçalhos (nome sem diferença de maiúsculas) |
| `req.corpo` | o corpo, em texto |
| `req.formulário()` | os campos de um formulário HTML (`application/x-www-form-urlencoded`) |
| `req.json()` | o corpo lido como JSON |
| `req.cookies` | os cookies que o navegador mandou |
| `req.sessao` | os dados da sessão do visitante (veja Sessões) |
| `req.dados` | um dicionário livre para os intermediários passarem dados às rotas |

## A resposta

| Função | Resposta |
|---|---|
| `textoSimples(t, estado = 200)` | texto simples |
| `html(t, estado = 200)` | página HTML |
| `json(valor, estado = 200)` | JSON de um dicionário, vetor ou outro valor |
| `redirecionar(endereco, estado = 303)` | manda o navegador para outro endereço |
| `páginaDeErro(estado, mensagem)` | página de erro simples, em HTML |
| `novo Resposta(corpo, estado)` | qualquer outra |

`resposta.comCabecalho(nome, valor)` acrescenta um cabeçalho e
`resposta.definirCookie(nome, valor, idadeMáxima)` pede ao navegador que
guarde um cookie (um por resposta). Um erro não tratado dentro de uma rota
vira a página 500 com a mensagem do erro, e o servidor continua de pé.

## Modelos de página

`modelo(texto, dados)` troca as marcas do texto pelos dados:

| Marca | Resultado |
|---|---|
| `{{ nome }}` | o valor, com `<`, `>`, `&` e as aspas escapados para HTML |
| `{{{ nome }}}` | o valor como está (para HTML já pronto e confiável) |
| `{{ aluno.nome }}` | um campo dentro de outro dicionário |
| `{{# lista }}...{{/ lista }}` | repete o trecho para cada item; dentro dele os campos do item valem como nomes e `{{ . }}` é o próprio item. Com um lógico, o trecho aparece só se for verdadeiro |
| `{{^ lista }}...{{/ lista }}` | o trecho aparece se a lista estiver vazia, o valor for falso ou não existir |
| `{{! comentário }}` | nada |

```gandr
importar { modelo } de "web/modelos";

var pagina = "<ul>{{# alunos }}<li>{{ nome }}: {{ nota }}</li>{{/ alunos }}</ul>";
escreva(modelo(pagina, {"alunos": [{"nome": "Ana", "nota": 9.5}]}));
// <ul><li>Ana: 9.5</li></ul>
```

O escape do `{{ }}` impede que um texto digitado pelo visitante vire
marcação ou código na página (injeção de HTML). Use `{{{ }}}` só com HTML que
o próprio programa montou.

## Arquivos estáticos

```gandr
app.servirEstaticos("/estatico", "publico");
```

responde `/estatico/estilo.css` com o arquivo `publico/estilo.css`. A pasta é
relativa à pasta de onde o programa roda. O tipo do conteúdo vem da extensão
(html, css, js, json, svg, txt, md). Caminhos com `..` ou pedaços que começam
com ponto são recusados (403). Os arquivos são lidos como texto: imagens e
outros arquivos binários ainda não são servidos.

## Intermediários

Um intermediário recebe a requisição e uma função que chama o próximo da
fila (ou a rota, no fim dela):

```gandr
app.usar(funcao(req: Requisicao, proximo: funcao(): Resposta): Resposta {
    var r = proximo();                  // roda o resto da fila
    retorna r.comCabecalho("X-Feito-Com", "Gandr");
});

app.usar(funcao(req: Requisicao, proximo: funcao(): Resposta): Resposta {
    se req.caminho.comecaCom("/admin") e req.sessao.obter("usuário", nulo) == nulo {
        retorna redirecionar("/entrar");  // responde sem chamar o próximo
    }
    retorna proximo();
});
```

Eles rodam na ordem em que foram acrescentados. `app.registrar = verdadeiro`
escreve uma linha por requisição (método, caminho e estado).

## Sessões

```gandr
app.usarSessoes();
app.obter("/visitas", funcao(req: Requisicao): Resposta {
    var n: inteiro = req.sessao.obter("n", 0);
    req.sessao["n"] = n + 1;
    retorna textoSimples("visita número ${n + 1}");
});
```

`req.sessao` é um dicionário que fica na memória do servidor, um por
visitante. Na primeira resposta em que algo é guardado na sessão, o
visitante recebe o cookie `gandr_sessao` com um identificador de 16 bytes
aleatórios seguros. As sessões somem quando o servidor para; para guardar
dados de verdade, use arquivos (`arquivos`, `formatos.json`) ou um banco.

## Testar sem rede

`app.simular(metodo, endereco, corpo, cabecalhos)` passa pelas mesmas
sessões, intermediários e rotas que uma requisição de verdade, sem abrir
porta nenhuma:

```gandr
var r = app.simular("POST", "/notas", "aluno=Ana&nota=9.5");
escreva(r.estado, r.cabecalhos, r.texto());
```

É assim que os testes deste pacote rodam (`gandr testar` nesta pasta) e que
uma aplicação web funciona no corretor e no editor web, onde a rede não está
disponível.

## Exemplo completo

[`exemplos/web`](../../exemplos/web) tem uma lista de tarefas com páginas
HTML e formulários, uma API em JSON, um intermediário, sessões para o aviso
de "tarefa adicionada" e um arquivo CSS:

```
cd exemplos/web
gandr pacote instalar
gandr principal.gandr -- --porta=8080
```

Sem `--porta`, o programa mostra uma sequência de requisições simuladas.

## Limites

- Uma requisição por vez (o servidor do módulo `rede` é sequencial) e
  `Connection: close` em todas as respostas.
- Só HTTP, sem TLS: para publicar na internet, ponha o programa atrás de um
  proxy reverso (nginx, Caddy) que cuide do https.
- Arquivos estáticos só de texto e um cookie por resposta.

## Publicação

O pacote está pronto para o registro, mas não foi publicado. Para conferir e
gerar o arquivo:

```
cd pacotes/web
gandr testar
gandr pacote empacotar
```

O segundo comando confere o `pacote.toml` e gera
`alvo/pacote/web-0.1.0.tar.gz` e a entrada do índice
(`alvo/pacote/web-0.1.0.indice.toml`). Quando o registro padrão existir, o
dono do projeto publica com:

```
gandr pacote publicar --registro <endereço do registro>
```

Num registro Git, o comando só prepara os arquivos do pedido de junção (veja
[`docs/pacotes.md`](../../docs/pacotes.md)); nada é enviado sem que alguém
abra o pedido.
