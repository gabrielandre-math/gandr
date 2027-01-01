# Editor web do Gandr

Editor do Gandr que roda inteiro no navegador. O compilador e a máquina virtual
são compilados para WebAssembly (`gandr.wasm`). A interface fica em `web/ui`:
TypeScript, React, Vite, CodeMirror 6, Radix e Motion. A regra de zero
dependências vale para a linguagem (o Rust), não para a interface web. Não há
servidor: qualquer hospedagem de arquivos estáticos serve.

O que o editor faz:

- projetos com vários arquivos em abas: criar, renomear e apagar arquivos,
  `importar { x } de "outro"` entre eles, vários projetos guardados no
  navegador, exportar e importar o projeto como `.zip` ou `.json`;
- compartilha o arquivo aberto ou o projeto inteiro por um link com o código
  comprimido dentro da URL;
- terminal interativo (REPL) na aba Terminal, como `gandr repl`;
- aba Testes: roda os arquivos `*.teste.gandr` do projeto com o módulo
  `testes` e mostra o que passou e o que falhou, com link para a linha;
- exemplos separados por nível (Algoritmos 1, Algoritmos 2, POO, padrões de
  projeto, SOLID, testes), alguns com vários arquivos;
- verifica o código enquanto você digita, sublinha os erros e lista os problemas
  (clique para ir à linha, "Explicar" mostra a explicação do código do erro);
- executa o programa com `leia` interativo: lê primeiro o campo de entrada e,
  quando ele acaba, pergunta na própria saída, como num terminal;
- Assistir (F7): o algoritmo acontecendo em tela cheia, com qualquer programa
  (veja `imersivo/LEIA-ME.md`, que também mostra como usar a cena em outra
  página);
- Explicar (E, dentro do Assistir): um painel ao lado da cena com o que o passo
  mudou e os marcos da execução, tirados da gravação, e a explicação da IA que o
  aluno conectou, só quando ele pede (some na prova). Quem explica é um dos dez
  mascotes de `ui/src/explicar/mascotes`, desenhados em canvas, com o nome que o
  aluno der, e a resposta pode ser lida com a voz em português do aparelho. Para
  usar os mascotes em outra página, carregue `mascotes.js`, que põe `Mascotes` nela;
- passo a passo com painel de memória: linha do tempo, voltar e avançar (setas do
  teclado), pilha de chamadas, variáveis globais, objetos, vetores e dicionários
  com setas para as referências e destaque do que mudou em cada passo;
- teste de mesa: uma linha para cada linha de código que mudou uma variável ou
  escreveu algo, com vetores e matrizes em grade e a casa que mudou destacada;
  no modo Conferir o aluno preenche a tabela antes e o editor aponta a primeira
  célula diferente e marca a linha de código que a mudou; Exportar CSV salva a
  tabela inteira;
- aba Big O: escolha uma função que recebe um vetor de inteiros ou um inteiro
  e clique em Medir. A IDE roda a função com n de 10 a 100.000 em três
  entradas (aleatória, já ordenada e invertida), conta comparações,
  atribuições e acessos, mostra o gráfico em escala logarítmica, a ordem
  ajustada de cada caso e as operações de cada função chamada, e põe ao lado o
  palpite pela leitura dos laços. Para outros tipos de parâmetro o aluno
  escreve `entradaNome(n, ordem)`, que devolve a entrada de tamanho n. Em
  Comparar funções, até seis funções são medidas com a mesma entrada e
  desenhadas no mesmo gráfico, com a análise: expoente k (inclinação na
  escala logarítmica), R² da ordem ajustada, quanto as operações crescem
  quando n cresce 10 vezes, onde as curvas se cruzam e a projeção para
  n = 1 milhão. As operações são `complexidadeFuncoes` e `complexidadeMedir`;
- desenha as estruturas de dados: `desenhar(valor)` vira uma figura na Saída e
  todo valor do programa aparece desenhado no painel Memória a cada passo,
  com ou sem `@visualizar` (veja Desenhos das estruturas);
- formata o código, desenha o diagrama de classes, o fluxograma de uma função
  e a árvore de chamadas (recursão) de uma execução;
- abre arquivos `.gandr` no projeto, baixa o arquivo aberto e traduz arquivos
  de VisuAlg (`.alg`) e Portugol Studio (`.por`);
- mostra o arquivo aberto traduzido para Python 3 ou JavaScript (botão
  **Ver em Python/JS**), com a mesma tradução de `gandr traduzir --para`;
- abre exercícios, roda os testes públicos e gera o arquivo de resposta do aluno;
- guarda as preferências no navegador: tamanho da letra, nível dos arquivos
  novos, painel aberto, campo de entrada visível, `leia` interativo e o último
  projeto aberto.

## Montar

Precisa do Rust estável com o alvo WebAssembly e do Node 20 ou mais novo:

```sh
rustup target add wasm32-unknown-unknown
sh web/montar.sh
```

O `montar.sh` instala as dependências da interface (`npm ci` em `web/ui`) na
primeira vez, monta a interface com o Vite (`index.html`, `app.js`,
`estilo.css` e `assets/`) e copia o resto.

### Mexer na interface

```sh
cd web/ui
npm run dev        # Vite em http://localhost:5173, recarrega a cada mudança
npm run tipos      # só confere os tipos
```

O `npm run dev` usa o `gandr.wasm` e os exemplos de `web/dist`, então monte o
site uma vez antes. O código fica em `web/ui/src`:

- `estado.ts`: o estado da página (zustand);
- `controle.ts`: tudo o que o editor faz (rodar, passo a passo, projetos,
  exercícios, terminal, testes, diagramas, compartilhar);
- `nucleo.ts`: os trabalhadores (Web Workers) que rodam o `.wasm`;
- `editor/`: o CodeMirror com o realce, a dobra de blocos, o completar e os
  diagnósticos do Gandr;
- `componentes/` e `paineis/`: a interface;
- `estilo.css`: identidade gandr. (Onest, tinta `#161614`, verde `#1f9e66`;
  no escuro `#f4f2ee` e `#34c27f`).

Os módulos sem interface (`projeto.js`, `compartilhar.js`, `exemplos.js`,
`markdown.js`, `desenhos.js`, `realce.js`, `nucleo.js`, `trabalhador.js`)
continuam como scripts comuns em `web/`, porque os testes em Node usam os
mesmos arquivos.

O site fica em `web/dist/` (essa pasta não vai para o repositório). O
`montar.sh` usa o perfil `web` do `Cargo.toml` (otimizado para tamanho). Para
compilar mais rápido enquanto mexe no editor, use `sh web/montar.sh --rapido`,
que usa o perfil `release` e gera um `.wasm` maior.

A crate que vira o `.wasm` é `crates/gandr_web`. O protocolo entre o JavaScript e
o WebAssembly está descrito no começo de `crates/gandr_web/src/abi.rs`, e
`web/nucleo.js` é a ponte que o usa.

## Servir localmente

O editor não abre direto do disco (`file://`), porque o navegador bloqueia o
carregamento do `.wasm` e dos exemplos nesse caso. Sirva a pasta com qualquer
servidor estático, por exemplo:

```sh
python3 -m http.server -d web/dist 8000
```

e abra `http://localhost:8000/`. Para o `leia` interativo esperar a resposta
sem rodar o programa de novo (veja abaixo), use o servidor que manda os
cabeçalhos de isolamento de origem:

```sh
python3 web/servir.py          # porta 8000, pasta web/dist
```

Numa hospedagem, os cabeçalhos são `Cross-Origin-Opener-Policy: same-origin`
e `Cross-Origin-Embedder-Policy: require-corp`. Sem eles tudo funciona, só o
`leia` interativo usa o modo de reexecução.

### GitHub Pages

O fluxo "Site e editor na web" (`.github/workflows/paginas.yml`) monta o editor,
roda os testes do `.wasm` e publica a landing (`site/proposta`) em
`https://gabrielandre-math.github.io/gandr/` e o editor em
`https://gabrielandre-math.github.io/gandr/editor/`. Ele só roda à mão, pela aba
Actions; nenhum envio para a main publica nada. Antes da primeira vez, em
Settings > Pages, escolha "GitHub Actions" em Source. Para ver antes a mesma
pasta que seria publicada:

```sh
sh web/montar.sh
sh web/pagina.sh
python3 web/servir.py 8000 web/pagina
```

Os campos `landing` e `editor` do fluxo aceitam um commit cada um. Para publicar
só a landing, escreva em `editor` o commit do editor que já está no ar.
Quando os dois são diferentes, o `web/motor.sh` põe na landing, em `motor/`, o
Assistir do commit dela, para as cenas não mudarem junto com o editor.

## Testes

```sh
cargo test -p gandr_web
node web/testes/testar.mjs                         # usa web/dist/gandr.wasm
node web/testes/testar.mjs --url http://localhost:8000/   # baixa do site servido
node web/testes/script.mjs                         # o gandr-script.js numa página falsa
node web/testes/offline.mjs                        # sem internet e troca de versão, também num navegador de verdade
node web/testes/turmas-na-rede.mjs <pacote.tar.gz>    # uma aula inteira pelo pacote de turmas, professor e aluno no navegador
node web/testes/turmas.mjs                         # os links de senha e a entrada das turmas
node web/testes/painel.mjs                         # o painel do professor com a aula em andamento
node web/testes/navegador.mjs                      # o editor num navegador de verdade (precisa do webkit2gtk-driver)
node web/testes/disposicao.mjs                     # a página montada num DOM simulado: alturas do editor e dos painéis
node web/testes/diagramas.mjs                      # cores dos diagramas no tema escuro e claro, zoom e arrastar da lousa
node web/testes/avisos.mjs                         # balão de aviso, erro e dica: ponto de cor, sem faixa lateral
node web/testes/telefone.mjs                       # o editor no tamanho de um telefone, da primeira visita ao exercício, também num navegador de verdade
node web/testes/cenas.mjs                          # o modo de assistir em programas que ele nunca viu e nos de exemplos/
node web/testes/assistir.mjs                       # o botão Assistir, o teclado, o telefone e a cena em outra página, num navegador de verdade
node web/testes/marcos.mjs                         # os marcos da execução e a conferência da explicação, sem navegador
node web/testes/explicar.mjs                       # o painel Explicar do Assistir com um provedor de mentira, num navegador de verdade
node web/testes/estruturas.mjs                     # matriz e vetor desenhados no passo a passo, no computador e no telefone, num navegador de verdade
node web/testes/contraste.mjs                      # contraste de 4,5 para 1 em todas as famílias de cores
node web/testes/tema.mjs                           # troca de tema com o círculo que cresce do botão
node web/testes/aparencia.mjs                      # famílias de cores, fontes, modo compacto, logo e guia
node web/testes/terminal.mjs                       # saída grande em fluxo, buffer e terminal virtualizado
```

O teste em Node (versão 22 ou mais nova) carrega o `.wasm`, chama as funções
exportadas, roda o trabalhador do editor numa simulação, confere realce e
Markdown, confere que os componentes da interface e o `app.js` montado
concordam nos campos das preferências e passa os programas de `conformidade/` pelo WebAssembly (ficam de
fora os que dependem do disco, do sistema operacional ou do relógio de
verdade e os das pastas com `pacote.toml`). Também
confere projetos (nomes, `.zip`, `.json`, guardar), o link de compartilhar (ida
e volta, com e sem `CompressionStream`), os exemplos de cada nível (compilam e
rodam no nível do grupo), a aba Testes, o terminal, a árvore de chamadas, o
`leia` interativo nos dois modos (o de espera roda num `worker_threads` de
verdade, com `Atomics`) e os campos das preferências.

Hoje são 479 verificações no `testar.mjs`, com 614 programas de conformidade
iguais pelo `.wasm` (30 pulados pelos motivos acima), e 26 no `script.mjs`.

O CI monta o site e guarda `web/dist` como o artefato `editor-web` de cada
execução. Nada é publicado automaticamente.

## Projetos com vários arquivos

Tudo o que se escreve no editor fica num projeto, guardado no `localStorage`
do navegador (cada projeto numa chave `gandr.projeto.<id>` e a lista em
`gandr.projetos`). O código de versões antigas do editor, que guardavam um
arquivo só em `gandr.codigo`, vira o primeiro projeto na primeira visita.

- **Abas.** Cada arquivo do projeto é uma aba acima do editor. "+ Arquivo" cria
  um arquivo (o nome pode ter pastas, como `modelos/pessoa.gandr`); o botão `⋯`
  de cada aba renomeia, apaga ou marca o arquivo como principal. Clique duplo
  no nome também renomeia. Renomear não muda os `importar` que usam o nome
  antigo.
- **Arquivo principal.** Executar e Passo a passo rodam o arquivo principal
  (marcado com ★ quando há mais de um arquivo). Um programa aberto do computador
  vira o principal quando o projeto só tem o exemplo de boas-vindas ou um arquivo
  em branco; nos outros casos o principal fica, e o aviso diz qual é. A
  verificação enquanto se digita olha o arquivo aberto e os que ele importa;
  erros de outros arquivos aparecem na lista de problemas com o nome do arquivo,
  e clicar neles abre a aba certa. O passo a passo troca de aba quando a execução
  entra em outro arquivo.
- **Importar.** `importar { dobro } de "util/contas"` procura `util/contas.gandr`
  a partir da pasta do arquivo que importa, como na linha de comando. O
  WebAssembly recebe o projeto inteiro em JSON
  (`{"principal": "programa.gandr", "arquivos": {"util/contas.gandr": "..."}}`)
  e o carregador de módulos lê os arquivos desse mapa em vez do disco: a
  função que o carregador de `gandr_cli` já recebia para ler arquivos é a fonte
  abstraída, então nada mudou fora de `crates/gandr_web` (veja
  `crates/gandr_web/src/projeto.rs`).
- **Menu Projeto.** Novo projeto, abrir um projeto guardado, renomear, apagar,
  exportar como `.zip` (os arquivos e um `projeto.json` com o nome e o arquivo
  principal) ou `.json` (formato `gandr-projeto-1`), importar `.zip` ou `.json`,
  abrir um arquivo do computador dentro do projeto e baixar o arquivo aberto.
  O `.zip` exportado não é comprimido; ao importar, o editor lê `.zip`
  comprimidos (deflate) com o `DecompressionStream` do navegador e, se o zip
  for de uma pasta, tira a pasta do começo dos nomes.
- **Entrada.** O campo de entrada é guardado junto com cada projeto.

O formato `.json` de um projeto:

```json
{
  "formato": "gandr-projeto-1",
  "nome": "Escola",
  "principal": "principal.gandr",
  "arquivos": {
    "principal.gandr": "importar { Turma } de \"turma\"\n...",
    "turma.gandr": "exportar classe Turma { ... }\n"
  }
}
```

## Diagramas

O painel **Diagramas** desenha em SVG o diagrama de classes e o fluxograma do
programa principal ou de cada função do arquivo aberto, e a **árvore de
chamadas** de uma execução: cada nó é uma chamada de função com os argumentos e
o valor devolvido, ótima para ver a recursão de Fibonacci ou do merge sort. A
árvore vem de `gandr_cli::chamadas`, a mesma de `gandr diagrama chamadas`, e
roda o arquivo principal do projeto no trabalhador de execução (o botão Parar
funciona), lendo só o campo de entrada. Até 400 chamadas são desenhadas; as
outras são contadas na nota acima do desenho.

## Desenhos das estruturas e figuras na saída

As classes marcadas com `@visualizar(como: "...")` (pilha, fila, lista,
árvore, heap, tabela hash, grafo e as outras formas da especificação, seção
12.2) e os vetores, matrizes e dicionários passados a `desenhar` são
desenhados pelo próprio Gandr (`gandr_vm::desenho`); o JavaScript só põe o
desenho na página (`desenhos.js`).

**Figura na saída.** A Saída aceita um tipo de saída genérico, a *figura*:
um trecho da saída que também existe como imagem. O texto continua na saída
(para copiar, para leitores de tela e para os testes de exercício, que
comparam só o texto), e a página mostra a imagem no lugar dele. Produzem
figuras o `desenhar` e o `mostrar()` dos módulos `grafico` (tartaruga, tela e
gráficos de dados) e `imagens`; qualquer saída gráfica nova usa o mesmo
formato:

- `executar` e `executarProjeto` devolvem `figuras: [{inicio, fim, formato,
  conteudo}]`, com `inicio` e `fim` em unidades UTF-16 de `saida` (os índices
  de texto do JavaScript): o trecho `saida.slice(inicio, fim)` é a figura em
  texto;
- `executarInterativo` põe a figura na transcrição: `{tipo: "figura", texto,
  formato, conteudo}` entre os trechos de saída e entrada.

`formato` diz como ler `conteudo`; só `"svg"` (um documento SVG) é desenhado,
e um formato desconhecido aparece como o texto. No Rust, quem produz a figura
chama `Ambiente::figura(tipo, conteudo, texto)` antes de escrever o texto
(nos módulos, `imagens::mostrar_figura` faz as duas coisas); `Captura` guarda
as figuras quando o campo `figuras` existe. O SVG leva textos e imagens do
programa do aluno, e links de compartilhar carregam programas de outras
pessoas, então `desenhos.js` não o põe direto no `innerHTML`: ele passa por
`DOMParser` e só ficam os elementos e atributos de desenho de uma lista
(sem `script`, sem `on*`, sem `foreignObject`, `href` só para imagens
`data:image/png;base64`, `marker-end` só apontando para um `#id`).

**Painel Memória.** Cada passo do rastro pode trazer `desenhos`: `[{id,
titulo, forma, texto, cena}]`, com a `cena` já disposta em pixels (`largura`,
`altura`, `pecas` de tipo `caixa`, `circulo`, `linha` ou `texto`, e
`legenda`). O painel mostra as estruturas acima do montão, em cores do tema,
destaca a que mudou desde o passo anterior e troca para o desenho em texto
com um clique. Sem `@visualizar`, a forma sai das ligações entre os objetos
(`gandr_vm::desenho::reconhecer`), e `inferida` avisa que foi dedução. Cada
peça pode trazer `uso` (`lida`, `escrita` ou `passada`), e as frases do passo
ficam em `frasesDaCena.ts`, `frasesDeRede.ts` e `frasesDosCartoes.ts`. Os destaques de `destacar` aparecem no rastro; os do método
`destaques()` só nos desenhos de `desenhar` e de `memoria()`, porque o rastro
não roda código do aluno.

Vetor, matriz, tupla, conjunto e dicionário vêm sem `cena`: o desenho traz
`grade` (numa matriz, o número do vetor de cada linha), `nomes`, `marcas`
(`lidas`, `escritas` e `passadas`, em faixas `[de, ate]` ou
`[linha, de, ate]`) e `apontados` (as variáveis que servem de índice, com o
eixo e o valor), e a página desenha as casas a partir do `montao`
(`Grade.tsx`). Uma faixa de 200 casas por vez fica na tela. `cobertas` diz
que caixas do montão a grade já mostra: elas e as setas só aparecem com
"Mostrar referências". Um vetor com 64 posições ou mais viaja como a
diferença para o passo anterior (`completarVetores`, em `controle.ts`).

Outros três jeitos também vêm sem `cena`: `tabela` (vetor, tupla, conjunto ou
dicionário de objetos da mesma classe, de registros ou de tuplas; com `rede`,
o grafo que as linhas formam vai ao lado), `letras` (um texto percorrido
letra por letra) e `nativo` (valor da biblioteca: tabela de dados, imagem,
tela, arquivo e outros). A página os desenha em `Colecoes.tsx`. O teste
`crates/gandr_cli/tests/desenho_de_tudo.rs` falha quando a linguagem ganha um
tipo de valor, um valor da biblioteca ou uma classe de `estruturas` sem
desenho.

## Exemplos

O menu **Exemplos** mostra os programas da pasta `exemplos/` do repositório
agrupados por nível. O catálogo, com títulos, entrada pronta e exemplos de
vários arquivos (que abrem como projeto), fica em `web/exemplos.js`. O
`montar.sh` copia todos os `.gandr` de `exemplos/` (menos os exercícios e os
que usam pacotes, em `exemplos/pacotes` e `exemplos/web`, que o editor ainda
não resolve) com as subpastas e gera `dist/exemplos/indice.txt`, uma linha `caminho<TAB>nivel` por
programa, lida da diretiva `#nivel`. Um programa novo que o catálogo não cita
entra no grupo do seu nível com o nome do arquivo como título (é assim que
as doze aulas de `exemplos/estruturas` formam o grupo Estruturas de dados);
sem diretiva, vai para Outros. Os testes em `web/testes`
conferem que cada exemplo do catálogo compila, cabe no nível do grupo e roda
sem erro com a sua entrada.

Um exemplo aberto é um projeto temporário: só é guardado no navegador quando
você muda alguma coisa nele.

## Entrada interativa (`leia`)

Ao executar, o programa lê primeiro as linhas do campo **Entrada** (a entrada
prévia, como antes). Quando elas acabam e o programa pede mais uma linha, a
Saída mostra o que ele escreveu até ali e um campo para responder. A resposta
aparece destacada no meio da saída, como num terminal. **Encerrar entrada**
(ou Ctrl+D no campo) faz o próximo `leia` avisar que a entrada acabou (E3030),
como no terminal. O botão Parar interrompe a espera. Quem preferir o
comportamento antigo (a entrada acaba e o `leia` dá erro) desliga a pergunta
em **Preferências**.

Há dois modos, escolhidos sozinhos:

- **Esperar no trabalhador** (quando o navegador libera `SharedArrayBuffer`,
  o que exige isolamento de origem; veja `servir.py`). O `.wasm` chama a função
  importada `gandr.pedir_linha`; o trabalhador manda à página o que o programa
  escreveu e fica parado em `Atomics.wait` até a página escrever a resposta num
  `SharedArrayBuffer` e acordá-lo. O programa roda uma vez só.
- **Reexecução** (sem `SharedArrayBuffer`). No primeiro pedido sem resposta o
  programa para ali (o que um `tente` fizesse depois disso é descartado) e a
  página mostra a saída e o campo. Com a resposta, o programa roda de novo desde
  o começo com as respostas acumuladas, a mesma semente do aleatório e o mesmo
  relógio, então a saída até o pedido sai igual; e assim por diante até o fim.
  O custo é rodar o começo do programa uma vez por resposta; para programas de
  aula isso não se nota. Um programa que leia arquivos ou dependa de algo de
  fora do Gandr poderia, em tese, se comportar diferente numa reexecução, mas
  no navegador não há nada assim.

O passo a passo (painel Memória) e os testes de exercício continuam usando só
o campo de entrada. A função no Rust é `gandr_web::executar_interativo`
(módulo `entrada_web`); é a única exportação que usa uma função importada.

## Terminal

A aba **Terminal** é o `gandr repl` no navegador: cada trecho digitado é
compilado no mesmo contexto e roda na mesma máquina virtual, então variáveis,
funções e classes declaradas continuam valendo; o valor de uma expressão
aparece logo abaixo (textos entre aspas). Enter avalia, Shift+Enter quebra a
linha e um bloco com `{`, `(` ou `[` aberto continua na linha seguinte. As
setas trazem os comandos anteriores. Comandos: `:ajuda`, `:limpar` (esquece as
declarações) e `:tela` (limpa a tela).

- O terminal tem um trabalhador só dele, criado quando a aba abre pela primeira
  vez. A sessão fica guardada na instância do `.wasm` desse trabalhador
  (`gandr_web::terminal`, exportações `repl_avaliar` e `repl_reiniciar`).
- Cada trecho tem o mesmo limite de instruções do Executar. O botão Parar
  encerra o trabalhador, e com ele a sessão.
- O terminal não usa o campo de entrada: `leia()` avisa que a entrada acabou.
- Não há `importar` de arquivos do projeto no terminal (só módulos da
  biblioteca padrão).

## Aba Testes

A aba **Testes** roda os arquivos do projeto com nome terminado em
`.teste.gandr`, como `gandr testar` faz na linha de comando: cada arquivo
roda como programa principal, com o módulo `testes` no modo coleta, e as
funções marcadas com `@teste` também entram. O resultado aparece por
arquivo, com o nome completo de cada teste (grupos incluídos), a mensagem de
quem falhou, um link para a linha e o que o teste escreveu. Dá para rodar
todos, só o arquivo de testes aberto e filtrar pelo nome do teste.

- `afirmar.saida("outro.gandr", entrada, esperado)` roda outro arquivo do
  projeto; o caminho é relativo à pasta do arquivo de testes, como no disco.
- Cada teste tem limite de 10 milhões de instruções; o botão Parar interrompe
  tudo (os testes rodam no mesmo trabalhador da execução).
- Sem arquivos de testes, a aba explica o formato e tem um botão que cria
  `<principal>.teste.gandr` com um exemplo.
- A função no Rust é `gandr_web::testar_projeto` (exportada como
  `testar_projeto`). Ela refaz no navegador o que `gandr_cli::testes` faz com o
  disco e o relógio do sistema, sem mudar nada fora de `gandr_web`.

## Compartilhar por link

O botão **Compartilhar** gera um link com o código dentro da própria URL.
Dá para escolher entre só o arquivo aberto ou o projeto inteiro, com ou sem o
campo de entrada. Quem abre o link recebe uma cópia como projeto temporário:
ele só é guardado no navegador quando a pessoa muda alguma coisa, e o
fragmento sai da barra de endereço logo depois de aberto.

- O código vai no fragmento (`#p=...`), que o navegador não envia ao servidor.
- Formato: `#p=` seguido de uma letra e do conteúdo em base64url (sem `=`).
  `d` quer dizer deflate (`CompressionStream('deflate-raw')`, quando o
  navegador tem) e `l` quer dizer uma compressão LZ77 simples feita em
  `compartilhar.js`, usada quando não há `CompressionStream`. Os dois lados
  sabem ler os dois formatos.
- Por dentro há um JSON curto: `{"v":1,"n":nome,"p":principal,"a":{caminho:texto},"e":entrada}` (`e` só aparece quando há entrada).
- Links com mais de 8000 caracteres ganham um aviso: alguns aplicativos cortam
  links longos. Para projetos grandes, exporte como `.zip`.
- Ao ler, o editor limita o tamanho descomprimido (8 MB) e valida os nomes dos
  arquivos como na criação de arquivos.

## Preferências

**Preferências**, no menu Mais (ou Ctrl+,), abre uma janela larga (até 960 px) com as seções
Aparência, Editor, Trechos de código, Digitação e Ajuda da IA numa coluna à esquerda: clicar numa
seção rola até ela e a deixa marcada; rolando com a mão, a marca segue a seção
visível. "Voltar
ao padrão" e "Pronto" ficam num rodapé fixo. Abaixo de 720 px as seções viram
uma linha em cima do conteúdo. A janela traz o tamanho da letra (do código, da
saída e do terminal, de 11 a 24 px), o nível dos arquivos e projetos novos (a
diretiva `#nivel` que eles já trazem), se o programa pergunta na Saída quando o
campo de entrada acaba, se o campo de entrada aparece embaixo do editor e se o
editor abre no último painel usado. As mudanças valem na hora e ficam em
`localStorage` na chave `gandr.preferencias`, junto com o último painel usado e
o id do último projeto aberto, que é o que o editor reabre ao começar.
"Voltar ao padrão" desfaz tudo menos o último projeto, os trechos e o mascote, e
o próprio botão vira "Desfazer".

Em **Digitação** ficam duas chaves. "Animar as letras e o cursor enquanto você digita" (ligada por
padrão): cada letra nova surge com um fade de 240 ms e sobe 1,5 px, os símbolos
só aparecem (para não desfazer as ligaduras como `=>`), e o cursor desliza até
a posição nova e pisca suave. Colar, desfazer e trocar de arquivo não animam, e
a animação para com "Reduzir animações" ou quando o sistema pede menos
movimento. "Som de teclado" (desligado por padrão): um estalo bem baixo a cada
tecla, gerado na hora pelo Web Audio, sem arquivo de áudio, com volume de 0 a
100; no modo prova ele fica mudo. Com o som ligado dá para escolher entre cinco
sons: Suave (o padrão, estalo abafado), Mecânico (clique e a tecla batendo no
fundo), Madeira (toque oco, cada tecla numa nota), Máquina de escrever (batida
seca; o Enter toca a campainha) e Gota (um plim curto, sem estalo). Clicar num
som toca uma frase curta com ele. As duas chaves e a troca de som também estão
na paleta de comandos (Ctrl+K). O código está em `web/ui/src/editor/digitacao.ts`, e o
teste em `web/testes/digitacao.mjs`.

### As teclas

O editor segue o VS Code e o Rider; onde os dois diferem, vale o que está aqui.

- **Enter** aceita a sugestão escolhida se ela muda o texto; com a palavra já
  inteira (`faca`, `entao`, uma variável), só quebra a linha. No meio de um
  comentário continua o comentário, no meio de um texto divide em dois com `+`,
  e `/**` abre o bloco de documentação.
- **Tab** aceita a sugestão, anda pelos campos de um trecho e sai de `)`, `]` e
  das aspas. No começo da linha leva ao recuo certo, para a frente ou para trás;
  se já está nele, não sai do lugar, e apertado de novo passa um nível. No meio
  da linha põe um espaço, e de novo anda até a próxima coluna. Com seleção, recua
  as linhas. **Shift+Tab** e **Backspace** voltam um nível. **Esc e depois Tab**
  sai do editor, para quem usa só o teclado.
- **Recuo**: o de cada linha sai do que está aberto acima dela, como no
  formatador, e parte do recuo da linha que abriu. `}`, `)`, `]`, `fimse`,
  `senao`, `caso` e `.metodo()` vão para o lugar assim que são digitados. Um `(`
  esquecido não empurra as linhas de baixo.
- **Fechos**: digitar `)`, `]`, `}` ou a aspa que já está ali passa por cima,
  mesmo na linha de baixo, como no Visual Studio. O editor conta os pares: quando
  falta um, ele entra. Num texto ou comentário o parêntese não ganha par.
- **`;`** dentro dos parênteses de uma chamada vai para o fim da linha; Ctrl+Z
  devolve para onde foi digitado.
- **Ctrl+.** (Cmd+. no Mac) ou Alt+Enter abre as correções da linha.
- **Ctrl+Z** volta palavra por palavra, e uma formatação inteira de uma vez.
- **Erros**: a linha pela metade só fica vermelha depois de um segundo e meio
  parada, com o `;` no fim ou quando o cursor sai dela.

O código está em `web/ui/src/editor/`: `teclas.ts`, `lexico.ts`, o recuo em
`gandr.ts` e os traços dos blocos em `guias.ts`. As correções ficam em
`crates/gandr_cli/src/lsp/consertos.rs`. Os testes:

- `web/testes/teclas.mjs`: cada tecla num caso pequeno.
- `web/testes/programas.mjs`: escreve os programas de `exemplos/`, `exercicios/` e
  `web/testes/digitar/` tecla por tecla e exige o texto do formatador, sem nenhuma
  tecla gasta com espaço.
- `web/testes/colar.mjs`: cola programas e pedaços deles vindos de oito jeitos (sem
  recuo, com tabulação, de uma página) e formata código bagunçado, com o cursor e o
  Ctrl+Z conferidos.
- `web/testes/acaso.mjs`: teclas ao acaso, com as regras que nunca podem falhar.
- `web/testes/sugestoes.mjs`: em que posição a palavra certa aparece, com os nomes do
  programa e as palavras da linguagem à parte. A ordem sai de `ordem.ts`.

## Exercícios

Um exercício é um arquivo JSON neste formato:

```json
{
  "formato": "gandr-exercicio-1",
  "titulo": "Soma de dois números",
  "nivel": "algoritmos1",
  "enunciado": "Texto em **Markdown** explicando o que fazer.",
  "arquivo_inicial": "#nível algoritmos1\n\nvar a = inteiro(leia())\n",
  "funcoes_proibidas": ["somar"],
  "limite_passos": 1000000,
  "testes": [
    { "nome": "dois positivos", "entrada": "2\n3\n", "saida": "5\n", "peso": 1 }
  ]
}
```

- `enunciado` aceita um Markdown simples: títulos com `#`, parágrafos, listas,
  blocos de código, citações, `codigo`, **negrito** e *itálico*. HTML escrito no
  enunciado aparece como texto, nunca é interpretado.
- `arquivo_inicial` é o código que o aluno recebe no editor.
- `funcoes_proibidas` lista nomes de funções que o aluno não deve chamar. O
  editor avisa e sublinha cada uso.
- `limite_passos` é o limite de instruções da máquina virtual em cada teste (um
  laço infinito para nesse limite em vez de travar a página).
- Em cada teste, `entrada` é o que o programa lê (uma linha por `leia()`),
  `saida` é o que ele deve escrever, comparado de forma exata, e `peso` conta no
  placar.

Há um exemplo completo em `web/exemplos/soma.json`.

### Como o professor distribui

Um dos 123 exercícios do editor: abra-o e use "Copiar link". O endereço traz o
id dele, como em `?exercicio=algoritmos1/01_variaveis/01_troca`.

Um exercício próprio:

1. Escreva o JSON do exercício (pode partir de `web/exemplos/soma.json`).
2. Coloque o arquivo junto com o site, por exemplo em `dist/exercicios/soma.json`,
   e hospede a pasta `dist` onde preferir (servidor da escola ou qualquer
   hospedagem de arquivos estáticos).
3. Mande para a turma o link com o parâmetro `exercicio`:

   ```
   https://endereco-do-site/?exercicio=exercicios/soma.json
   ```

   O caminho pode ser relativo ao site ou um endereço completo, desde que esteja
   no mesmo domínio do editor (o editor recusa exercícios de outros domínios).

Também dá para mandar só o arquivo `.json`: o aluno abre o editor e usa o botão
"Abrir exercício" para carregá-lo do próprio computador.

Os testes do JSON são públicos: o aluno consegue vê-los. Para avaliar com testes
que o aluno não conhece, rode a resposta recebida com os seus próprios testes.

### Como o aluno entrega

1. Abra o link do exercício (ou "Abrir exercício" com o arquivo recebido).
2. Leia o enunciado na aba "Exercício" e escreva a solução no editor. O código
   fica guardado no navegador, então dá para fechar a página e voltar depois.
3. Clique em "Testar" para rodar os testes públicos. Quando um teste falha, o
   editor mostra a saída esperada ao lado da obtida e marca a primeira diferença.
4. Clique em "Baixar resposta", digite seu nome e salve o arquivo. Ele se chama
   `nome-do-aluno.gandr` e começa com duas linhas de identificação:

   ```
   // exercício: Soma de dois números
   // aluno: Ana Júlia Sousa
   ```

5. Entregue esse arquivo ao professor pelo canal combinado (e-mail, ambiente da
   turma etc.).

Quando o editor é aberto por uma atividade das turmas do Gandr (`gandr turmas
servir`, guia em [`docs/turmas.md`](../docs/turmas.md)), o endereço traz
`?atividade=<numero>` e o botão "Baixar resposta" vira **Entregar**: a
resposta vai direto para o servidor, que corrige e mostra na aba Exercício a
nota, os testes ocultos que passaram, a melhor nota e as tentativas que
restam. A aba também mostra a turma, o prazo e a nota máxima.

## Gandr numa página HTML qualquer (`<script type="text/gandr">`)

`gandr-script.js` leva o Gandr para qualquer página, sem o editor: inclua o
arquivo e escreva os programas em `<script type="text/gandr">`. Cada um roda
no `gandr.wasm`, no navegador, e a saída aparece logo depois dele.

```html
<script src="gandr-script.js"></script>

<script type="text/gandr" data-entrada="Ana">
  var nome = leia();
  escreva("Olá, " + nome + "!");
</script>
```

| Atributo do script Gandr | O que faz |
|---|---|
| `data-entrada="2\n3"` | entrada do programa, uma linha por `leia` (`\n` separa as linhas) |
| `data-saida="#id"` | escreve a saída nesse elemento em vez de criar um `<pre>` |
| `data-botao="Executar"` | só executa no clique do botão (o valor é o texto do botão) |
| `data-mostrar-codigo` | mostra o código antes da saída |
| `data-limite="100000"` | limite de instruções |

O recuo comum do HTML em volta é tirado do código. Erros aparecem como no
terminal: `erro[E2101]`, a linha e a coluna, o trecho com `^^^`, a sugestão e
o `gandr explicar` do código. Figuras (`desenhar`, gráficos) viram imagens SVG.

O `gandr.wasm` é procurado ao lado do `gandr-script.js`; `data-wasm="caminho"`
no `<script src>` aponta outro lugar, e `data-manual` desliga a busca
automática (chame `Gandr.rodarScripts()` quando quiser). `Gandr.executar(codigo,
entrada)` devolve uma promessa com `{saida, erro, compilou, diagnosticos}` para
quem quiser usar no próprio JavaScript. A página
[`exemplos/script.html`](exemplos/script.html) mostra os quatro jeitos; depois
de `sh web/montar.sh`, ela fica em `dist/exemplos/script.html`. Para usar em
outro site, copie `dist/gandr-script.js` e `dist/gandr.wasm` para a mesma
pasta (o servidor precisa entregar o `.wasm` como `application/wasm`, o que
os servidores comuns já fazem).

## O editor de código

O plano sugeria o Monaco (o editor do VS Code). A decisão foi manter o editor
próprio: uma `textarea` com uma camada de realce por baixo (`realce.js`),
números de linha, sublinhado dos erros, recuo automático e atalhos. O Monaco
pesa vários megabytes, traria a primeira dependência de terceiros para um
projeto que não tem nenhuma e precisaria de uma gramática e de um servidor de
linguagem só para ele. O editor próprio cabe em poucos arquivos, carrega na hora,
funciona sem rede depois de baixado e já mostra o que importa para a aula
(erros enquanto digita, explicação, memória). O que se perde é o que o Monaco dá
de graça: autocompletar, várias seleções, minimapa e busca com substituição.

## Sem internet

`offline.js` é o service worker. A montagem (`offline.mjs`) escreve nele a
versão (a soma de todos os arquivos) e a lista do que guardar, e põe a mesma
versão em `versao.json`. As regras da troca estão no começo de `offline.js`;
o lado da página é `ui/src/offline.ts`. Cada versão tem uma cópia inteira só
dela, e um arquivo com a mesma soma que já está no navegador não é baixado de
novo. Na primeira visita a cópia só começa depois que o Gandr carregou. A página
nunca mistura arquivos de duas versões, e `versao.json` vem
sempre da rede: com o `offline.js` quebrado, a página larga a cópia e baixa o
editor de novo. Em `localhost` ele só liga com `?offline` no endereço, para
quem mexe no editor ver o que acabou de montar.

## Limitações

- O projeto mora no navegador: limpar os dados do site apaga os projetos.
  Exporte como `.zip` ou `.json` para guardar uma cópia.
- O módulo `arquivos` lê e grava os arquivos do projeto, não o disco: o que o
  programa grava vira uma aba quando a execução acaba ou é parada. Ele não
  troca nem apaga um `.gandr` que já existe, e só guarda texto; `salvar` de
  `imagens` e `grafico` em formato binário falha (use `mostrar()` ou
  `paraSvg()`). O passo a passo lê os mesmos arquivos, mas não guarda o que
  o programa gravou.
- `sistema` informa a plataforma do WebAssembly.
- O módulo `rede` é recusado com E3064, como no ambiente isolado do corretor, e
  `importar` de um pacote (`importar { x } de "pacote"`) ainda não funciona no
  navegador; por isso o framework `web` e o exemplo `exemplos/web` não rodam
  no editor.
- Blocos `externo` (bibliotecas nativas) são recusados com E3120, como no
  corretor: o navegador não carrega bibliotecas em C.
- O relógio vem do navegador no momento em que o programa começa e `tempo.dormir`
  não espera de verdade: só avança o relógio do programa.
- O passo a passo grava até 2 milhões de passos (`gandr_web::viagem_web`). A
  gravação guarda só onde está cada passo e quanto já foi escrito; a memória de
  um passo sai de uma reexecução determinística quando a página pede, em
  janelas de 64 passos, e só o último passo pedido é carregado. Num programa de
  um milhão de passos, cada pedido leva menos de 0,1 s no app de computador.
  A gravação fica no trabalhador de execução: Parar descarta a gravação, e o
  painel pede para gravar de novo.
- A aba Fluxo desenha o fluxograma da função do passo atual, com quantas vezes
  cada caixa e cada ramo de decisão rodaram até ali (`viagemFluxo`); o alfinete
  fixa uma função. F8 avança até o próximo `pausar()` ou linha marcada com F9,
  Shift+F8 volta (`viagemProcurar`). Com "Reduzir animações" ligado, a memória
  troca de estado sem movimento nenhum.
- O botão "Parar" encerra o trabalhador que roda o programa e cria outro, então o
  que já foi escrito na saída até ali se perde.
