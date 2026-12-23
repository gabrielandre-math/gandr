# Apêndice H. Módulos e pacotes

> **Objetivos.** Dividir um programa em vários arquivos; usar os módulos da
> biblioteca padrão; e criar, usar e distribuir pacotes.

## H.1 Módulos da biblioteca

Funções básicas como `escreva`, `tamanho` e `raiz` estão sempre disponíveis.
O resto da biblioteca fica em **módulos**, que o programa importa. Há três
formas de importar:

```gandr
importar matematica;
importar { mdc, ePrimo } de matematica;
importar estatistica como est;

escreva(matematica.raiz(2.0));
escreva(mdc(84, 36), ePrimo(97));
escreva(est.media([7.0, 8.0, 9.5]), est.mediana([3.0, 1.0, 2.0]));
```

```saida
1.4142135623730951
12 verdadeiro
8.166666666666666 2.0
```

- `importar matematica` traz o módulo inteiro; os nomes são usados com o
  prefixo (`matematica.raiz`).
- `importar { mdc, ePrimo } de matematica` traz só os nomes listados, sem
  prefixo.
- `importar estatistica como est` dá um apelido ao módulo.

`gandr ajuda matematica` lista o conteúdo de um módulo, e `gandr ajuda
matemática.mdc` explica uma funcao. Entre os módulos estão `matemática`,
`tempo`, `aleatorio`, `arquivos`, `sistema`, `formatos`,
`estatistica`, `brasil`, `dados`, `imagens`, `grafico`, `rede`, `cripto`,
`testes` e, a partir de `#nivel estruturas`, `estruturas` e `algoritmos`.

## H.2 Dividindo o seu programa em arquivos

Um programa maior fica mais fácil de ler e testar em vários arquivos. Cada
arquivo é um módulo: o que ele **exporta** pode ser importado pelos outros,
pelo caminho entre aspas (sem a extensão, ou com ela).

Arquivo `geometria.gandr`:

```texto
exportar const PI = 3.14159;

exportar funcao areaDoCirculo(raio: real): real {
    retorna PI * raio * raio;
}

funcao auxiliar(): inteiro {      // não exportada: só existe aqui dentro
    retorna 42;
}
```

Arquivo `principal.gandr`, na mesma pasta:

```texto
importar { areaDoCirculo } de "geometria";
importar tudo como geo de "geometria";

escreva(areaDoCirculo(2.0));
escreva(geo.PI);
```

`gandr principal.gandr` carrega `geometria.gandr` uma vez só, mesmo que vários
arquivos o importem. Um nome não exportado não pode ser importado: o erro (E2039)
diz que o módulo não o exporta e lista o que ele exporta. Subpastas entram no caminho:
`importar { media } de "util/estatisticas"`.

Os testes de um módulo ficam num arquivo `geometria.teste.gandr`, que importa
o módulo e usa o módulo `testes`; `gandr testar` roda todos.

## H.3 Pacotes

Um **pacote** é uma pasta com um `pacote.toml` e arquivos `.gandr`, pensada
para ser usada por outros projetos. `gandr pacote novo cores` cria o esqueleto:

```toml
[pacote]
nome = "cores"
versao = "1.2.0"
descricao = "Nomes de cores para os exemplos"
autores = ["Ana Souza"]
entrada = "principal.gandr"
nivel = "algoritmos2"
```

O arquivo de `entrada` é o que se importa com `importar { ... } de "cores"`;
os outros arquivos da pasta são submódulos (`de "cores/paleta"`). Os arquivos
do pacote são verificados no nível que o pacote declara, não no de quem
importa: um pacote pode usar classes por dentro e servir a um programa de
Algoritmos 2.

## H.4 Usando pacotes num projeto

O projeto declara as dependências no seu próprio `pacote.toml`:

```toml
[dependencias]
cores = "^1.2"                                   # de um registro
boletim = { caminho = "../boletim" }             # de uma pasta
graficos = { git = "https://github.com/ana/graficos", etiqueta = "v0.3.0" }
```

`gandr pacote instalar` resolve as versões (`^1.2` aceita de 1.2.0 até antes
de 2.0.0), baixa o que falta para o cache e grava a `pacote.trava`, com a
versão exata e a soma SHA-256 de cada pacote, para que todos da equipe usem o
mesmo código. Os outros comandos: `gandr pacote adicionar nome`, `remover`,
`atualizar`, `arvore` (quem depende de quem) e `buscar`.

## H.5 O pacote `web`

O repositório traz em `pacotes/web` um pequeno framework web escrito em Gandr,
útil para trabalhos de POO e de fim de curso: rotas com parâmetros, respostas
em texto, HTML e JSON, modelos de página, arquivos estáticos, formulários e
sessões. Um servidor mínimo:

```texto
importar { Aplicacao, Requisicao, Resposta, json, textoSimples } de "web";

var app = novo Aplicacao();
app.obter("/", req => textoSimples("Olá, mundo!"));
app.obter("/api/soma", funcao(req: Requisicao): Resposta {
    var a = inteiro(req.valorDaConsulta("a", "0"));
    var b = inteiro(req.valorDaConsulta("b", "0"));
    retorna json({"a": a, "b": b, "soma": a + b});
});
app.ouvir(8080);
```

O exemplo completo (uma lista de tarefas com formulários e sessão) está em
`exemplos/web`, e o `LEIA-ME.md` do pacote documenta cada classe. Como todo
pacote, o código está escrito em Gandr e pode ser lido inteiro.

## H.6 Publicar

`gandr pacote empacotar` confere o pacote e gera o `.tar.gz`; `gandr pacote
publicar` coloca-o num registro (uma pasta ou um repositório Git com um
índice). Num registro Git, o comando só prepara os arquivos do pedido de
inclusão: enviar é sempre um passo manual de quem mantém o pacote. O
documento `docs/pacotes.md` do repositório descreve o formato do registro.

## Resumo

- `importar` traz módulos da biblioteca ou arquivos do projeto; só os nomes
  exportados ficam visíveis.
- Um pacote é uma pasta com `pacote.toml`; o projeto o declara nas
  dependências e `gandr pacote instalar` grava a trava.
- `pacotes/web` é um exemplo completo de pacote escrito em Gandr.
