# Desempenho da máquina virtual

## Comparação com Python e Lua

`benchmarks/comparar.py` roda cada programa de `benchmarks/` no Gandr e o
mesmo algoritmo em Python 3 (`comparacao/python/`) e em Lua
(`comparacao/lua/`), como processos novos, e confere as três saídas com o
arquivo `.saida`. O tempo inclui abrir e compilar o programa nas três
linguagens (no Gandr isso leva uns 7 ms). Vale o menor tempo das rodadas.

```sh
cargo build --release -p gandr_cli
python3 benchmarks/comparar.py --rodadas 5
```

A coluna "Gandr / Python" é o tempo do Gandr dividido pelo do Python:
abaixo de 1, o Gandr é mais rápido.

O `cargo bench -p gandr_cli` mede os mesmos programas com o criterion
(intervalo de confiança e comparação com a medição anterior);
`GANDR_BENCH=fib cargo bench -p gandr_cli` mede só os que têm `fib` no nome.

### Linha de base (16/12/2026)

Intel Xeon 2,10 GHz (4 núcleos virtuais), Linux 6.18, rustc 1.97.0,
Python 3.13.18. O Lua não estava instalado na máquina da medição; os
programas em Lua estão prontos e entram na tabela onde houver `lua5.4`,
`lua` ou `luajit` no caminho.

| programa | Gandr (ms) | Python (ms) | Gandr / Python |
|---|---:|---:|---:|
| coletor | 660 | 235 | 2,81 |
| dicionarios | 677 | 369 | 1,83 |
| estruturas | 530 | 138 | 3,85 |
| fibonacci | 220 | 99 | 2,22 |
| funcoes | 340 | 164 | 2,07 |
| laco_enquanto | 476 | 687 | 0,69 |
| laco_numerico | 346 | 683 | 0,51 |
| ordenacao | 598 | 492 | 1,21 |
| poo_campos | 373 | 130 | 2,87 |
| poo_metodos | 300 | 150 | 2,00 |
| textos | 234 | 112 | 2,10 |

O Gandr só passa o Python nos dois laços simples, onde as superinstruções
já existentes juntam várias instruções numa só. Nas chamadas de função
(`fibonacci`, `funcoes`), nos objetos (`poo_*`, `coletor`, `estruturas`) e
nos textos, o Gandr leva de 2 a 4 vezes o tempo do Python 3.13. É aí que a
próxima etapa mira.

### Etapa 2: ajustes na máquina sem mudar o comportamento (16/12/2026)

Nada mudou na saída, nas mensagens de erro, na contagem de passos, no
depurador, no rastreio, na linha do tempo nem no WASM; os testes e a
conformidade passam inteiros.

- **Coletor:** objeto sem referências nos campos não entra na lista de
  candidatos (não pode estar num ciclo) e cada objeto entra uma vez só,
  marcado por um bit. Como os objetos mortos não ficam mais presos na lista,
  um endereço pode ser reaproveitado: a numeração de objetos da linha do
  tempo agora segura o endereço de cada objeto que numerou.
- **Partida:** os módulos embutidos (`estruturas`, `algoritmos`) não passam
  pela busca de dicas pedagógicas, o analisador avança sem copiar o token e
  as palavras reservadas em ASCII não são copiadas. Um programa que importa
  `estruturas` começa com 20% menos instruções (165 para 132 milhões).
- **Malloc:** no Linux com glibc, o `gandr` pede ao malloc que guarde a
  memória liberada (limites de 64 MiB para devolver e 32 MiB para `mmap`).
  Sem isso, criar e soltar objetos em massa devolvia e pedia páginas ao
  sistema sem parar: no `coletor`, 38 mil faltas de página e 60 ms de tempo
  de sistema, contra 3 mil e menos de 10 ms com o ajuste.

Instruções executadas (callgrind, versões curtas dos programas), antes e
depois:

| programa | antes (milhões) | depois (milhões) | depois / antes |
|---|---:|---:|---:|
| coletor | 699 | 665 | 0,95 |
| estruturas | 505 | 450 | 0,89 |
| fibonacci | 70 | 66 | 0,94 |
| poo_campos | 361 | 339 | 0,94 |
| poo_metodos | 363 | 331 | 0,91 |
| textos | 119 | 115 | 0,96 |
| demais | | | 0,99 a 1,00 |

Em tempo de relógio, medindo as duas versões alternadas na mesma máquina,
`poo_metodos` caiu uns 20% e `estruturas` de 15% a 30%; nos outros a
diferença ficou dentro do ruído da máquina virtual da medição (até 10%
entre rodadas iguais).

Testado e deixado de fora:

- **LTO completo** (`lto = "fat"`): nenhum ganho acima do ruído; fica o
  `thin`.
- **`panic = "abort"`:** quebraria a recuperação do erro E3099 (a máquina
  transforma um pânico interno num erro do programa); fica `unwind`.
- **mimalloc e hash mais rápido:** exigiriam dependências externas, que a
  linguagem não usa; um teste anterior com FxHash cortou 13% de instruções
  sem mudar o tempo de relógio.
- **Estruturas de `estruturas` em Rust:** continuam escritas em Gandr; o
  custo delas está na máquina (chamadas e campos), não no algoritmo, e a
  etapa 3 (compilação nativa) ataca isso.

Correção feita na etapa 3: o primeiro item do coletor (objeto sem
referências fora da lista) mudava a hora em que a coleta automática roda,
o que muda o número que `coletarCiclos()` devolve e os pontos do rastro em
que aparece "o coletor de ciclos liberou ..." (no `coletor`, a última
coleta passou a liberar 20888 valores em vez de 1300). A etapa 3 desfez
esse item: a hora da coleta volta a contar toda entrada, repetida ou não,
e o rastro de todos os programas de conformidade é igual ao de antes da
etapa 2. O ganho de `poo_campos` e `poo_metodos` vinha quase todo daí e
deixou de existir. Ficou a regra de cada objeto entrar uma vez só na lista
(a coleta já percorria cada valor uma vez) e a numeração do rastro que
segura o endereço: um objeto novo não herda mais o número de um objeto já
liberado no mesmo endereço, como acontecia antes.

### Etapa 3: compilação nativa das partes quentes (16/12/2026)

O `gandr executar` agora compila para código de máquina, com o Cranelift,
as funções numéricas chamadas muitas vezes e os laços que dão muitas
voltas. O interpretador conta as chamadas de cada função e as voltas de
cada laço; passadas 64, pergunta ao compilador nativo (crate
`gandr_nativo`) se ele roda aquele trecho.

- **Função:** é compilada inteira para os tipos dos argumentos daquela
  chamada (inteiro, real, lógico), com chamadas diretas entre funções já
  compiladas e recursão.
- **Laço:** é compilado a partir do começo, com os tipos que as variáveis
  têm na hora. Ler e gravar `v[i]` num vetor de inteiros, de reais ou de
  lógicos guardado numa variável que o laço não troca roda no código nativo;
  cada leitura confere o tipo do elemento e a posição, e qualquer surpresa
  (posição fora, outro tipo no meio) devolve o laço ao interpretador naquela
  instrução. Uma instrução sem tradução (texto, objeto, função da
  biblioteca, `escreva`) vira uma saída: o código nativo grava as variáveis
  e a pilha de volta e o interpretador continua dali. Um laço que sai antes
  de dar a primeira volta não é compilado, e um que sai cedo demais (menos
  de 48 passos por entrada, em média, nas 64 primeiras) é desligado.
- **Mesmo comportamento:** os erros (estouro de inteiro, divisão e resto
  por zero, E3006, E3020 de pilha cheia), as mensagens, a pilha de chamadas
  do erro e os contadores de `--medir` e `medir()` (passos, comparações,
  atribuições, chamadas) saem iguais aos do interpretador. Quando o código
  nativo encontra um erro, ele desiste do trecho sem tocar em nada e o
  interpretador refaz aquele trecho do começo, então a mensagem e o lugar
  do erro são sempre os do interpretador. Uma função trocada numa variável
  global invalida o código que dependia dela. Interromper o programa
  (Ctrl+C, botão parar do editor) também vale dentro do código nativo.
- **Fica no interpretador:** tudo com o observador ligado (rastreio,
  depurador, linha do tempo, teste de mesa), com limite de passos ou de
  tempo e no modo referência; o editor web (WASM), o app de desktop e o
  executável de `gandr compilar`. `--sem-nativo` (ou a variável
  `GANDR_SEM_NATIVO`) desliga a compilação; `GANDR_NATIVO_RELATO` mostra no
  fim o que foi compilado e `GANDR_NATIVO_DEPURAR` mostra, a cada laço
  analisado, se ele compila e em que posições volta ao interpretador.
- **Testes:** `crates/gandr_cli/tests/nativo.rs` roda programas de
  recursão, laços com saídas no meio, erros, reais estranhos (NaN,
  infinito, -0,0), tipos que mudam no meio e função trocada na global, e
  todos os programas de conformidade e de `benchmarks/`, com e sem o
  nativo e com limiares 0, 1, 3, 16 e 64, e exige saída, erro e contadores
  iguais.
- **Partida:** a tabela dos nomes sem acento lia todos os módulos
  embutidos a cada execução; agora cada módulo só é lido quando o arquivo o
  importa. Um programa que não importa nada começa com 24 milhões de
  instruções em vez de 49 (de 9 para 7 ms).
- **Dependência:** o Cranelift fica só no crate opcional `gandr_nativo`; a
  linguagem continua sem dependências externas e
  `cargo build -p gandr_cli --no-default-features` compila sem ele.

Mesma máquina da linha de base, `comparar.py --rodadas 7 --interpretado`:

| programa | Gandr (ms) | só interpretador (ms) | Python (ms) | Gandr / Python |
|---|---:|---:|---:|---:|
| coletor | 573 | 581 | 211 | 2,72 |
| dicionarios | 631 | 633 | 294 | 2,14 |
| estruturas | 483 | 451 | 121 | 3,98 |
| fibonacci | 14 | 179 | 87 | 0,16 |
| funcoes | 281 | 277 | 126 | 2,23 |
| laco_enquanto | 18 | 459 | 711 | 0,03 |
| laco_numerico | 19 | 295 | 639 | 0,03 |
| ordenacao | 591 | 576 | 443 | 1,33 |
| poo_campos | 273 | 270 | 134 | 2,04 |
| poo_metodos | 279 | 260 | 145 | 1,92 |
| textos | 205 | 201 | 111 | 1,85 |

Onde o trecho quente é numérico, o Gandr passou a ser de 6 a 30 vezes
mais rápido que o Python: `fibonacci` caiu de 220 para 14 ms e os dois
laços de uns 400 para menos de 20 ms. Nos outros programas o trabalho está
em objetos, vetores, dicionários e textos, que o código nativo não cobre, e
o tempo ficou igual ao do interpretador (as diferenças da tabela estão
dentro do ruído de 10% da máquina da medição). Em instruções executadas, o
custo de contar chamadas e voltas nesses programas fica em cerca de 1%.
Para eles, o próximo passo é a máquina de registradores com valores
compactos.

## Vetores no código nativo e `ordenar()` mais rápido

Dois passos depois da tabela de cima, com saída e contadores de `--medir`
iguais aos de antes nos 11 programas, com e sem o código nativo:

- **Campos de objeto sem cópia:** ler `p.pos` ou `p.pos.x` de um objeto
  guardado numa variável não copia mais o objeto para a pilha.
  `poo_campos` foi de 273 para 149 ms (Python 134).
- **Vetores nos laços:** `v[i]` e `v[i] = x` em vetores de inteiros, reais
  ou lógicos rodam no código nativo (ver acima). O laço de intercalação de
  `ordenacao` deixou de voltar ao interpretador a cada volta.
- **`ordenar()` e `ordenado()` da biblioteca** (já em Rust, nada saiu do
  Gandr): vetores só de inteiros, só de reais ou só de textos vão pela
  ordenação do Rust; o resto (objetos com `comparar`, misturas) segue pela
  intercalação estável, agora sobre posições num só vetor auxiliar, com as
  mesmas comparações na mesma ordem de antes. Antes, um erro no meio da
  comparação deixava o vetor vazio; agora ele fica como estava.

- **Variável escrita só num caminho:** um laço em que uma variável ganha
  valor só dentro de um `se` (o `t` de uma troca) ou só quando um `para`
  dá volta não virava código nativo, porque na saída não se sabia o tipo
  dela. Agora o código guarda o tipo da última escrita junto com o valor e
  a saída devolve o que de fato aconteceu. Os laços de `rapida` e de
  `intercalar` passaram a rodar nativos.
- **Funções passadas à biblioteca:** `mapear`, `filtrar`, `reduzir`,
  `ordenar` com comparador e as outras funções da biblioteca que chamam
  uma função do programa passam a usar o código nativo dela, como uma
  chamada comum, sem pôr a função e os argumentos na pilha. Closures que
  capturam variáveis seguem no interpretador. `funcoes` foi de 330 para
  210 ms e de 2,96 para 1,73 bilhão de instruções.
- **Textos:** `a + b` copia cada texto uma vez só, direto para o texto
  novo; números, lógicos e textos dentro de `"${...}"` e em `juntar()` são
  escritos sem textos intermediários; e `para cada c em texto` separa um
  texto só de ASCII sem passar pelas regras de grafemas. `textos` foi de
  207 para 191 ms e de 2,70 para 2,23 bilhões de instruções. O que resta é
  sobretudo a cópia de `s = s + ...` num laço, que cresce com o quadrado do
  tamanho, como em toda linguagem de textos imutáveis.
- **Partida:** a verificação lia, a cada execução, as cerca de 840
  assinaturas da biblioteca com o analisador completo, antes da primeira
  linha do programa. Agora cada assinatura é lida na primeira vez que o
  programa a usa. Um programa vazio foi de 24,5 para 2,0 milhões de
  instruções (uns 3 ms a menos por execução, no editor e nos testes também);
  `fibonacci` foi de 16 para 14 ms e `laco_numerico` de 24 para 19 ms.
- **Objetos no código nativo:** métodos e leituras de campo de objetos
  (classes sem `obter`/`definir` no campo lido) passam a rodar nativos,
  com o objeto recebido como argumento ou como `este`. O código confere a
  classe e o tipo do campo a cada leitura e volta ao interpretador quando
  algo muda; o coletor de ciclos recebe os mesmos avisos de antes, então
  `coletarCiclos()` e o rastro não mudam. `poo_metodos` foi de 256 para
  cerca de 150 ms (Python 118).
- **Correção no nativo:** a conversão entre real e inteiro usava um
  marcador de memória que o verificador do Cranelift recusa, e com isso
  vetores de reais e variáveis reais escritas só num caminho nunca chegavam
  a virar código nativo (rodavam certas, no interpretador).

`ordenacao` foi de 591 para 330 ms (Python 402) e de 7,3 para 3,0 bilhões
de instruções (callgrind); nenhum outro programa executa mais instruções.

## Todos os núcleos: `tarefa` e `paralelo para cada` (16/12/2026)

Os programas de `benchmarks/_paralelo/` dividem contas pesadas entre os
núcleos. A pasta começa com `_` para ficar fora dos testes de conformidade,
que rodam tudo em modo de depuração. A saída é a mesma com 1 núcleo e com
4 (conferida com `cmp` contra o `.saida`).

```sh
cargo build --release -p gandr_cli
GANDR_NUCLEOS=1 ./target/release/gandr benchmarks/_paralelo/laco.gandr
./target/release/gandr benchmarks/_paralelo/laco.gandr
```

Mesma máquina (Intel Xeon 2,10 GHz, 4 núcleos virtuais), tempo total do
processo:

| Programa | O que faz | 1 núcleo | 4 núcleos | Ganho |
|---|---|---|---|---|
| `tarefas` | 8 tarefas contam primos abaixo de 4 milhões | 0,80 s | 0,30 s | 2,7x |
| `laco` | `paralelo para cada` em 16 blocos de 250 mil números | 0,76 s | 0,29 s | 2,6x |
| `busca` | primeira quádrupla de primos acima de um trilhão, com `sustar` | 8,5 s | 3,0 s | 2,8x |

O ganho fica abaixo de 4x porque os 4 núcleos são virtuais, de uma máquina
de nuvem que divide o processador físico com outras, e porque o núcleo
principal copia os valores para os outros e junta a saída na ordem. Cada núcleo usa o código
nativo como o principal.

Como funciona, em poucas linhas:

- **Fila de trabalho:** um grupo fixo de fios (um por núcleo, menos o
  principal) é criado na primeira tarefa e reaproveitado. Cada fio tem a sua
  máquina virtual, criada uma vez.
- **Cópias:** os valores vão num pacote sem `Rc` (textos em `Arc<str>`,
  funções levam o bytecode serializado). O pacote guarda quem aponta para
  quem, então ciclos e valores repetidos chegam iguais. Classes e funções já
  enviadas ficam em cache no fio.
- **Pedaços que crescem:** `paralelo para cada` manda primeiro pedaços de até
  64 voltas e dobra o tamanho a cada rodada, até um oitavo da parte de cada
  núcleo. Um laço curto termina cedo, e um longo não gasta tempo na fila.
- **`sustar`:** a menor volta que parou fica num contador atômico; os
  núcleos olham esse contador a cada 64 voltas e param se já passaram dele.
- **Sem `unsafe`:** a troca entre os fios usa `Mutex`, `Condvar` e `Arc` da
  biblioteca padrão.

Nada da biblioteca escrita em Gandr mudou de lugar nesta etapa.

## Máquina de registradores, valores compactos e Java (17/12/2026)

Duas mudanças na máquina, com saída, rastro e contadores iguais aos de
antes (os testes de conformidade e de rastro passam sem alteração):

- **Registradores:** os laços que só escrevem números em variáveis locais
  viram um bloco de instruções que lê e escreve direto nos registradores,
  sem passar pela pilha. O caminho rápido só corre enquanto não chega o
  próximo evento (limite, observador, ponto de parada), então os contadores
  de passos continuam exatos.
- **Valores compactos:** o valor da máquina caiu de 24 para 16 bytes. Texto
  e tupla guardam o tamanho junto com a contagem, num ponteiro só (`Txt` em
  `gandr_bytecode/src/txt.rs` e `Fina` em `gandr_vm/src/fina.rs`); intervalo
  e valor nativo ficam numa caixa. Pilha, vetores e tuplas copiam um terço a
  menos de memória.

`benchmarks/comparacao/java/` tem os 11 programas em Java, e o
`comparar.py` mostra a coluna do Java quando acha `java` e `javac`. O tempo
do Java inclui subir a JVM (o `javac` roda uma vez antes). Mesma máquina
das outras medições, OpenJDK 21, Python 3.13, menor tempo de 5 rodadas, em
ms:

| programa | Gandr antes | Gandr agora | Python | Java |
|---|---:|---:|---:|---:|
| coletor | 744 | 678 | 315 | 125 |
| dicionarios | 853 | 828 | 513 | 230 |
| estruturas | 2059 | 1474 | 641 | 150 |
| fibonacci | 18 | 14 | 134 | 48 |
| funcoes | 327 | 258 | 220 | 153 |
| laco_enquanto | 24 | 27 | 890 | 57 |
| laco_numerico | 26 | 38 | 1032 | 56 |
| ordenacao | 368 | 350 | 608 | 137 |
| poo_campos | 255 | 237 | 202 | 50 |
| poo_metodos | 181 | 165 | 204 | 64 |
| textos | 252 | 229 | 147 | 340 |

"Antes" é a main de 16/12, depois dos núcleos. Os laços curtos (25 a 40 ms)
variam alguns ms entre rodadas; o tempo deles é quase todo abrir e
compilar o programa.

O Gandr ganha do Java em `fibonacci`, nos dois laços e em `textos`, e do
Python em 5 dos 11. Onde perde, o tempo vai para as coleções e os objetos
fora do código nativo:

- `estruturas` usa `removerPrimeiro` num vetor, que copia o vetor inteiro a
  cada chamada (custo O(n), mantido de propósito porque é o que o livro
  ensina). Os valores compactos tiraram 28% do tempo, mas a cópia continua.
- `coletor`, `dicionarios`, `poo_campos` e `poo_metodos` alocam objetos e
  dicionários com `Rc` e contagem a cada acesso; o Java tem coletor por
  geração e compilação de métodos em tempo de execução.

O C# não foi medido: não há `dotnet` na máquina da medição.

### No app

O app de computador manda o limite de passos como `SEM_LIMITE`
(`web/ui/src/controle.ts`). Agora `gandr_web::preparar_execucao` trata
qualquer limite a partir de 2^52 como sem limite e liga o código nativo, e o
app usa todos os núcleos, com a mesma caixa fechada de arquivos e
processos (teste `no_app_os_nucleos_tambem_ficam_com_a_caixa_fechada`).
Tempo de `executar_interativo`, em ms:

| programa | antes | agora |
|---|---:|---:|
| fibonacci | 280 | 10 |
| laco_enquanto | 716 | 21 |
| laco_numerico | 548 | 29 |
| ordenacao | 768 | 552 |
| poo_metodos | 307 | 170 |
| dicionarios | 939 | 773 |

Os programas de `benchmarks/_paralelo/` no app, com saída igual:

| programa | 1 núcleo | 4 núcleos |
|---|---:|---:|
| `laco` | 800 | 309 |
| `tarefas` | 775 | 331 |
| `busca` | 8623 | 3006 |

No editor web os núcleos ainda não entram: o WebAssembly precisa de Web
Workers e de uma página isolada para dividir a memória entre eles.

## Coleções e objetos mais baratos (17/12/2026)

Quatro mudanças, com saída, rastro e contadores iguais (os 11 programas
conferidos com `--medir` antes e depois, e o teste
`molde_dos_campos_iniciais_igual_aos_iniciares` em `maquina_rapida.rs`):

- **Vetor com folga na frente** (`gandr_vm/src/lista.rs`): tirar o primeiro
  elemento anda um índice em vez de copiar o vetor; a memória é reaproveitada
  quando a folga passa da metade. A contagem de operações que o aluno vê
  continua a do livro.
- **Dispersão rápida** (`gandr_vm/src/rapida.rs`) no índice dos
  dicionários, das memorizações e dos membros de cada classe.
- **Molde dos campos iniciais:** a primeira vez que uma classe cria um
  objeto, a máquina guarda os valores que os `iniciar` deram, quando eles são
  só constantes. Os objetos seguintes copiam o molde e somam os mesmos
  contadores e eventos do coletor; se a cópia cruzasse a conferência do
  coletor (a cada 1024 passos), roda o `iniciar` de verdade.
- **Coletor:** os filhos de cada objeto são lidos uma vez só, num vetor
  plano.

Mesma máquina, menor tempo de 5 rodadas, em ms:

| programa | Gandr antes | Gandr agora | Python | Java |
|---|---:|---:|---:|---:|
| coletor | 678 | 461 | 301 | 104 |
| dicionarios | 828 | 757 | 559 | 245 |
| estruturas | 1474 | 452 | 643 | 146 |
| fibonacci | 14 | 14 | 130 | 44 |
| funcoes | 258 | 239 | 192 | 136 |
| laco_enquanto | 27 | 25 | 895 | 58 |
| laco_numerico | 38 | 26 | 956 | 51 |
| ordenacao | 350 | 353 | 645 | 143 |
| poo_campos | 237 | 252 | 209 | 62 |
| poo_metodos | 165 | 174 | 202 | 56 |
| textos | 229 | 224 | 155 | 384 |

A máquina estava com carga de outros processos nesta medição: `poo_campos`,
`poo_metodos` e `ordenacao` variaram até 10% entre rodadas, então "antes" e
"agora" ficam no ruído nesses três.

O Gandr ganha do Python em 6 dos 11 e do Java em 4 (`fibonacci`, os dois
laços e `textos`). Nos outros sete o Java leva de 1,8 a 4,5 vezes menos.
Ali o tempo do Gandr fica no interpretador: os laços que percorrem vetores
de objetos (`para cada p em ps`), leem e escrevem campos e chamam métodos
sobrescritos ainda não viram código nativo, porque a compilação nativa de
laços só conhece números, lógicos e vetores de números. Esse é o próximo
passo para passar o Java nesses programas: compilar o iterador de vetor, as
variáveis com objetos e os campos dentro do laço, contando os mesmos eventos
do coletor que o interpretador conta.

## Laços com objetos em código nativo (17/12/2026)

O laço que percorre um vetor de objetos agora vira código nativo inteiro:

- **Iterador de vetor:** `para cada p em ps` cria o iterador e anda nele
  sem voltar ao interpretador, também quando o laço de dentro recomeça.
- **Variáveis com objetos:** a variável do laço guarda o objeto; o objeto
  que sai dela conta para o coletor como no interpretador.
- **Escrita de campos:** `p.x = p.x + 1` escreve no campo quando ele tem o
  mesmo tipo de antes; se não tiver, o laço volta ao interpretador antes da
  instrução.
- **Métodos de várias classes:** num vetor que mistura classes (até 4), cada
  classe tem a sua versão compilada do método, e o código escolhe pela classe
  do objeto.

Saída, rastro e contadores (`--medir`) ficaram iguais nos 11 programas.
Mesma máquina, menor tempo de 5 rodadas, em ms:

| programa | Gandr antes | Gandr agora | Python | Java |
|---|---:|---:|---:|---:|
| coletor | 329 | 329 | 189 | 58 |
| dicionarios | 588 | 576 | 301 | 151 |
| estruturas | 300 | 311 | 121 | 94 |
| fibonacci | 10 | 10 | 84 | 37 |
| funcoes | 183 | 180 | 130 | 106 |
| laco_enquanto | 15 | 16 | 635 | 40 |
| laco_numerico | 17 | 16 | 552 | 42 |
| ordenacao | 256 | 260 | 416 | 97 |
| poo_campos | 149 | 59 | 114 | 40 |
| poo_metodos | 124 | 31 | 120 | 39 |
| textos | 170 | 163 | 100 | 223 |

`poo_campos` ficou 2,5 vezes mais rápido e `poo_metodos` 4 vezes. O Gandr
agora passa o Java em `poo_metodos` (31 contra 39 ms) e em 5 dos 11
programas; em `poo_campos` o Java ainda leva 1,5 vez menos. Contra o Python,
o Gandr ganha em 6 dos 11.

Nos outros cinco (`coletor`, `dicionarios`, `estruturas`, `funcoes`,
`ordenacao`) o tempo não está num laço de objetos: está em criar e soltar
objetos (o coletor conta cada um), nos dicionários e nas funções da
biblioteca `estruturas`, e em `mapear`, `filtrar` e `reduzir`, que chamam a
função passada uma vez por elemento a partir do interpretador. Passar o Java
ali pede outra frente: criar objetos e chamar essas funções da biblioteca
dentro do código nativo.

## Dicionários com índice próprio para chaves inteiras e de texto (23/12/2026)

O dicionário guarda as entradas num vetor, na ordem de inserção, e um
índice aponta a posição de cada chave. O índice era um só, com a chave
geral (que pode ser tupla, registro ou objeto) em cada vaga. Agora as
chaves inteiras e as de texto, as mais comuns, têm índices próprios: a
vaga cai de uns 48 para 16 bytes, a dispersão de um inteiro é uma
multiplicação e guardar uma chave nova faz uma busca só, não três. No fim
do programa, os números e textos de um dicionário grande saem direto, sem
passar pela fila de liberação.

Saída e contadores de `--medir` iguais nos 11 programas. "Antes" é a main
anterior rodada alternada com a nova, menor tempo de 21 execuções; Python e
Java de `comparar.py --rodadas 15` na mesma máquina:

| programa | antes (ms) | agora (ms) | Python (ms) | Java (ms) | agora / Python | agora / Java |
|---|---:|---:|---:|---:|---:|---:|
| dicionarios | 158 | 74 | 309 | 162 | 0,24 | 0,46 |

Os outros 10 ficaram iguais. Com isso o Gandr passa o Python e o Java nos
11 programas.

## Objetos num monte com coletor que marca e varre (22/12/2026)

Os objetos do programa deixaram a contagem de referências. Cada máquina
guarda os seus num monte; quando ela já criou objetos novos demais desde a
última coleta, num ponto seguro (entre instruções, sem função da
biblioteca chamando de volta o programa) ela marca o que a pilha, as
globais, as classes, as coleções e os testes registrados alcançam e varre
o resto, ciclos inclusive. Os lugares varridos voltam para os próximos
objetos, sem ir ao alocador. As coleções continuam com contagem de
referências, e o coletor de ciclos delas fica só com elas. No código
nativo, um objeto é o endereço dele: criar, guardar num campo e soltar não
mexem em contagem nenhuma, e o laço sai a cada 16 mil objetos novos para a
coleta rodar.

Para achar raízes esquecidas, `GANDR_MONTE_SEMPRE=1` coleta em todo ponto
seguro; a bateria inteira de testes passou assim também.

Saída e contadores de `--medir` iguais nos 11 programas, menos o número de
liberados que o `coletor` escreve, que passa a 12006 com o código nativo
(4000 com `--sem-nativo`). "Antes" é a main anterior rodada alternada com a
nova, menor tempo de 21 execuções; Python e Java de `comparar.py
--rodadas 15` na mesma máquina:

| programa | antes (ms) | agora (ms) | Python (ms) | Java (ms) | agora / Python | agora / Java |
|---|---:|---:|---:|---:|---:|---:|
| coletor | 163 | 57 | 191 | 70 | 0,30 | 0,81 |

Os outros 10 ficaram iguais ou mais rápidos (`poo_metodos` 31 para 28 ms,
`estruturas` 98 para 88). Com isso o Gandr passa o Python nos 11 e o Java
também no `coletor`. Nesta máquina, que ficou mais instável depois de
reiniciar, `dicionarios` empata com o Java tanto na main anterior quanto na
nova (entre 169 e 201 ms contra 172 a 181); na medição de referência de
22/12, antes do reinício, o Gandr fazia 154 contra 194.

## Memória dos objetos pequenos (22/12/2026)

Rodada sobre o `coletor`, o único programa em que o Java ainda vence:

- **Blocos pequenos guardados por linha de execução**: o alocador da
  máquina guarda os blocos de até 520 bytes que saem (objetos, campos,
  vetores curtos) numa lista por linha e entrega o próximo pedido do mesmo
  tamanho dali, sem ir ao alocador do sistema. Os tamanhos seguem os do
  sistema (24, 40, 56... bytes), então nada é desperdiçado, e cada lista
  guarda no máximo 2 MB.
- **Coleta de ciclos mais curta**: o lixo é esvaziado sem passar pela
  sacola os campos que apontam para outro lixo, e o código nativo guarda
  o construtor da última classe criada e a lista de objetos novos entre as
  entradas do laço.

Saída e contadores de `--medir` iguais nos 11 programas (o `coletor`
continua escrevendo 4000 liberados). A máquina da medição mudou desde a
seção seguinte e ficou mais instável, então "antes" e "agora" são a main
anterior e a nova rodadas alternadas, menor tempo de 21 execuções; Python e
Java de `comparar.py --rodadas 15` na mesma máquina:

| programa | antes (ms) | agora (ms) | Python (ms) | Java (ms) | agora / Python | agora / Java |
|---|---:|---:|---:|---:|---:|---:|
| coletor | 169 | 123 | 194 | 71 | 0,63 | 1,73 |

Nos outros 10 a diferença ficou dentro do ruído da máquina (textos e
dicionários 3% a 6% mais rápidos, os demais iguais).

O Java continua na frente no `coletor`. O que falta é o modelo de memória:
no Gandr cada objeto é contado por referência e o lixo em ciclo passa pelo
coletor de ciclos, que percorre os candidatos e solta um por um. O Java
aloca em blocos contíguos e o coletor dele só olha os objetos vivos; o
lixo sai de graça. Trocar a contagem de referências por um coletor que
percorre a memória mexe em todos os valores da máquina, no código nativo e
no painel de memória, e não entrou nesta rodada.

## Biblioteca `estruturas` e `novo` no código nativo (22/12/2026)

Rodada para passar o Python e o Java nos dois que ainda perdiam:

- **Métodos da biblioteca `estruturas` no nativo**: o compilador nativo
  passou a ler vetores guardados em campos, a lidar com valores que podem
  ser nulos (nós da árvore AVL), a guardar em campos de objetos e a chamar
  `tamanho`, `vazio`, `adicionar`, `removerUltimo`, `removerPrimeiro` e
  `trocar` direto. Cada escrita entra num diário e é desfeita se a função
  precisar voltar ao interpretador, então contadores e saída continuam
  iguais.
- **`novo` dentro de laços nativos**: objetos com construtor simples são
  criados no código nativo, com os mesmos números e contadores. O laço
  pausa a cada 4096 objetos novos para o coletor de ciclos rodar.
- **Marcos de escrita só onde há efeito**: chamadas feitas de um laço
  nativo só abrem o diário quando a função chamada mexe em algo fora dela.

| programa | antes (ms) | agora (ms) | Python (ms) | Java (ms) | agora / Python | agora / Java |
|---|---:|---:|---:|---:|---:|---:|
| coletor | 238 | 163 | 202 | 69 | 0,81 | 2,37 |
| estruturas | 302 | 93 | 122 | 101 | 0,76 | 0,92 |

Todos os 11 (`comparar.py --rodadas 5`, carga média perto de 1):

| programa | Gandr (ms) | Python (ms) | Java (ms) | Gandr / Python | Gandr / Java |
|---|---:|---:|---:|---:|---:|
| coletor | 163 | 202 | 69 | 0,81 | 2,37 |
| dicionarios | 154 | 309 | 194 | 0,50 | 0,79 |
| estruturas | 93 | 122 | 101 | 0,76 | 0,92 |
| fibonacci | 10 | 86 | 37 | 0,12 | 0,28 |
| funcoes | 57 | 136 | 142 | 0,42 | 0,40 |
| laco_enquanto | 15 | 722 | 40 | 0,02 | 0,38 |
| laco_numerico | 16 | 584 | 46 | 0,03 | 0,36 |
| ordenacao | 83 | 413 | 94 | 0,20 | 0,88 |
| poo_campos | 25 | 114 | 47 | 0,22 | 0,52 |
| poo_metodos | 33 | 130 | 46 | 0,26 | 0,72 |
| textos | 68 | 98 | 267 | 0,69 | 0,25 |

O Gandr fica na frente do Python nos 11 e na frente do Java em 10. O que
falta é o `coletor` contra o Java:

- O Java leva 69 ms, dos quais uns 35 ms são subir a JVM. O resto é um
  coletor que percorre a memória e aloca em blocos contíguos. No Gandr
  cada objeto é contado por referência e o coletor de ciclos percorre os
  candidatos; trocar isso por um coletor que percorre a memória mexe no
  modelo de valores da máquina inteira e não entrou nesta rodada.
- O número de liberados que o `coletor` escreve mudou de 1300 para 4000,
  porque o laço nativo agora pausa para coletar em outro momento. Com
  `--sem-nativo` ele continua 1300. O resto da saída e os contadores de
  `--medir` são iguais nos 11 programas.

## Objetos criados e soltos mais rápido (18/12/2026)

Rodada sobre os dois programas que ainda perdiam, `coletor` e `estruturas`:

- **Coletor de ciclos**: cada objeto guarda o próprio número durante a
  coleta, sem tabela de endereços; os filhos de cada nó são olhados uma vez
  só, e o nome de cada objeto liberado só é anotado quando o painel de
  memória está olhando.
- **`novo` sem quadro de chamada**: quando o construtor só guarda argumentos
  e constantes nos campos (`isto.valor = v`), a máquina faz as mesmas
  guardas direto, com os mesmos contadores e as mesmas solturas que a volta
  do construtor faria. Os campos iniciais saem do molde sem cópia extra.
- **Volta de função**: só os valores que podem estar num ciclo passam pela
  soltura que avisa o coletor; números e textos saem direto.

Saída e contadores de `--medir` iguais aos de antes nos 11 programas.
Medição com `comparar.py --rodadas 5`, com a máquina mais carregada que na
seção seguinte (carga média perto de 6 em 4 núcleos); "antes" é a coluna
"agora" da seção seguinte:

| programa | antes (ms) | agora (ms) | Python (ms) | Java (ms) | agora / Python | agora / Java |
|---|---:|---:|---:|---:|---:|---:|
| coletor | 338 | 238 | 220 | 68 | 1,08 | 3,48 |
| dicionarios | 182 | 154 | 334 | 174 | 0,46 | 0,89 |
| estruturas | 356 | 302 | 118 | 131 | 2,57 | 2,30 |
| fibonacci | 13 | 13 | 97 | 39 | 0,13 | 0,32 |
| funcoes | 71 | 74 | 128 | 120 | 0,57 | 0,61 |
| laco_enquanto | 18 | 17 | 742 | 45 | 0,02 | 0,38 |
| laco_numerico | 19 | 16 | 628 | 47 | 0,03 | 0,35 |
| ordenacao | 90 | 86 | 428 | 107 | 0,20 | 0,80 |
| poo_campos | 29 | 27 | 107 | 41 | 0,25 | 0,65 |
| poo_metodos | 31 | 32 | 114 | 40 | 0,28 | 0,81 |
| textos | 77 | 71 | 113 | 251 | 0,63 | 0,28 |

No Callgrind, o `coletor` com 200 rodadas caiu de 792 para 583 milhões de
instruções (26% a menos). O Gandr continua na frente do Python e do Java
em 9 dos 11. Os dois que faltam:

- **coletor** ficou 30% mais rápido e está a cerca de 8% do Python (em
  algumas rodadas passa, em outras não). O Java não dá para alcançar com o
  modelo atual: cada objeto é contado por referência e o coletor de ciclos
  percorre os candidatos, e o número de liberados que o programa escreve
  depende de quando cada coleta roda. Um coletor que percorre a memória,
  como o do Java, mudaria essa saída.
- **estruturas** quase não mudou: o tempo está nos métodos da biblioteca
  `estruturas` (pilha, heap, árvore AVL), que ainda rodam no interpretador
  porque leem campos que guardam vetores, usam valores que podem ser nulos
  e chamam funções genéricas. Levar esses métodos ao código nativo pede um
  tipo novo no compilador nativo (vetor lido de um campo) e escrita em
  objetos com contagem de referência dentro dele.

## Campos de objeto no código nativo (18/12/2026)

Ler um campo que guarda outro objeto (`p.pos.x`) virou leitura direta da
memória, com a classe conferida pelo número de série, e o objeto que sai da
variável de um `para cada` só soma na conta do coletor quando já está na
lista dele, sem chamar função. Saída e contadores de `--medir` iguais nos 11
programas.

| programa | antes (ms) | agora (ms) | Python (ms) | Java (ms) |
|---|---:|---:|---:|---:|
| poo_campos | 50 | 29 | 139 | 48 |

Com isso o Gandr passa o Python e o Java em 9 dos 11. Os dois que faltam,
`coletor` e `estruturas`, não passam com ajustes pequenos:

- **coletor** cria 900 mil objetos ligados em ciclo. Cada `novo` volta ao
  interpretador, e o tempo restante fica no coletor de ciclos e em soltar a
  memória objeto por objeto, porque os valores do Gandr são contados por
  referência. A JVM cria e descarta esses objetos de uma vez só, com o
  coletor por gerações. Passar o Java pede outro jeito de guardar objetos
  (um coletor que percorre a memória em vez de contar referências) e
  `novo` compilado para código nativo.
- **estruturas** passa quase todo o tempo nos métodos genéricos da
  biblioteca (`Pilha`, `Fila`, `Heap`, `ArvoreAVL`, `TabelaHash`), que
  rodam no interpretador: o código nativo ainda não lê campos que guardam
  vetores nem escreve em vetores dentro de métodos.

## Ordenação, funções, dicionários, textos e objetos (18/12/2026)

Cinco frentes, um commit cada, na main:

- **Ordenação** (9ff19b8): `ordenar` com função de comparação chama a
  função compilada direto, sem voltar ao interpretador a cada comparação.
- **Funções** (b6008d0): closures que capturam variáveis vão para o
  código nativo.
- **Dicionários** (f8f2610): ler, escrever e `obter` com chaves inteiras
  ou de texto viram código nativo nos laços; a chave de texto é procurada
  uma vez e guardada.
- **Textos** (070e87e): o texto cresce no lugar em `s = s + x`;
  interpolação, `juntar`, `maiusculo` e `minusculo` montam o texto direto;
  no código nativo, caracteres, interpolação, `maiusculo`, `comecaCom`,
  `terminaCom`, `contem` e `adicionar` em vetor de textos.
- **Objetos** (835b94a): `x == nulo` não procura mais o `operador ==` da
  classe; a memória dos campos de um objeto que sai serve ao próximo; `novo`
  num laço reaproveita o construtor achado.

Saída e contadores de `--medir` iguais aos de antes nos 11 programas.
Medição com `comparar.py --rodadas 5`, mesma máquina; "antes" é a coluna
"agora" da seção seguinte:

| programa | antes (ms) | agora (ms) | Python (ms) | Java (ms) | agora / Python | agora / Java |
|---|---:|---:|---:|---:|---:|---:|
| coletor | 401 | 338 | 195 | 77 | 1,73 | 4,41 |
| dicionarios | 671 | 182 | 362 | 186 | 0,50 | 0,98 |
| estruturas | 395 | 356 | 145 | 118 | 2,45 | 3,00 |
| fibonacci | 11 | 13 | 101 | 42 | 0,13 | 0,30 |
| funcoes | 171 | 71 | 149 | 120 | 0,48 | 0,59 |
| laco_enquanto | 22 | 18 | 702 | 49 | 0,03 | 0,36 |
| laco_numerico | 21 | 19 | 578 | 49 | 0,03 | 0,38 |
| ordenacao | 284 | 90 | 442 | 107 | 0,20 | 0,84 |
| poo_campos | 54 | 50 | 139 | 48 | 0,36 | 1,04 |
| poo_metodos | 37 | 31 | 145 | 44 | 0,21 | 0,70 |
| textos | 190 | 77 | 115 | 266 | 0,67 | 0,29 |

O Gandr passa o Python em 9 dos 11 e o Java em 8 (em `dicionarios` por
2%). Em `poo_campos` fica 4% atrás do Java, dentro da variação entre
rodadas. Java e Python seguem na frente em `coletor` e `estruturas`: o
primeiro gasta o tempo criando objetos ligados em ciclo e no coletor de
ciclos, e o segundo nas funções genéricas da biblioteca `estruturas`
(campos que guardam vetores e objetos que podem ser nulos), que ainda
rodam no interpretador.

## Campos, vetores e `mapear` sem passar pela máquina (18/12/2026)

Três mudanças no código nativo:

- Ler e escrever um campo de objeto ou um elemento de vetor de inteiro,
  real ou lógico virou uma leitura direta da memória, sem chamar a máquina.
  Quando o tipo ou a posição não batem, o código volta ao caminho antigo.
- `mapear`, `filtrar` e `reduzir` usam `Vm::chamar_seguidas`: com a função
  já em código nativo, as chamadas seguem uma atrás da outra sem consultar
  a máquina a cada uma.
- O estado de cada chamada nativa deixou de ser copiado na volta.

Saída e contadores de `--medir` iguais aos de antes nos 11 programas.
Medição na mesma máquina e na mesma hora, antes (main em 85e2104) e
depois, 5 rodadas (a máquina estava mais lenta que na seção anterior, por
isso os números absolutos subiram para todos, Python e Java inclusive):

| programa | antes (ms) | agora (ms) | Python (ms) | Java (ms) | agora / Python | agora / Java |
|---|---:|---:|---:|---:|---:|---:|
| coletor | 405 | 401 | 246 | 65 | 1,63 | 6,14 |
| dicionarios | 703 | 671 | 368 | 154 | 1,83 | 4,37 |
| estruturas | 369 | 395 | 141 | 108 | 2,79 | 3,67 |
| fibonacci | 13 | 11 | 103 | 38 | 0,11 | 0,30 |
| funcoes | 209 | 171 | 146 | 111 | 1,17 | 1,54 |
| laco_enquanto | 20 | 22 | 770 | 42 | 0,03 | 0,54 |
| laco_numerico | 21 | 21 | 677 | 40 | 0,03 | 0,51 |
| ordenacao | 312 | 284 | 495 | 115 | 0,57 | 2,47 |
| poo_campos | 77 | 54 | 139 | 41 | 0,38 | 1,29 |
| poo_metodos | 45 | 37 | 143 | 40 | 0,26 | 0,93 |
| textos | 199 | 190 | 111 | 254 | 1,71 | 0,75 |

`poo_campos` ficou 30% mais rápido, `funcoes` 18%, `ordenacao` 9% e
`poo_metodos` 18%. Java segue na frente nos mesmos 6: `coletor`,
`dicionarios` e `estruturas` passam quase todo o tempo no interpretador
criando e soltando objetos e chaves, num custo espalhado por ele, e
`funcoes` ainda paga a closure com captura, que não vai para o código
nativo.

## Comparação com o VisuAlg 3.0.7 (17/12/2026)

Os três programas de `benchmarks/visualg/` (`laco.alg`, `fibonacci.alg` e
`ordenacao.alg`) rodam no VisuAlg 3.0.7.0 e no Gandr sem mudar nada: o
Gandr executa o arquivo `.alg` direto, com `gandr arquivo.alg`.

Windows 11 Pro 10.0.26300, Intel Core i5-14600KF (6 núcleos P e 8 E, 20
threads), Gandr 1.0.0 em b558587 compilado com `cargo build --release`
(Rust 1.100.1, toolchain `stable-x86_64-pc-windows-gnu`). Os dois presos
nos núcleos P (processadores lógicos 0 a 11, máscara `0xFFF`) e com
prioridade alta. Mediana de 5 rodadas válidas no VisuAlg e de 21 no Gandr:

| programa | saída | VisuAlg (s) | Gandr (ms) | Gandr `--sem-nativo` (ms) | VisuAlg / Gandr |
|---|---|---:|---:|---:|---:|
| laço `para` de 1 milhão de voltas | `0` | 39,6 | 11,6 | 65,2 | 3.410 |
| Fibonacci recursivo de 25 | `75025` | 24,2 | 9,1 | 19,9 | 2.660 |
| ordenação rápida de 10 mil inteiros | `verdadeiro 0 492 999` | 30,4 | 20,3 | 24,2 | 1.500 |
| programa vazio | | | 7,6 | 7,6 | |

Contra o Gandr só no interpretador (`--sem-nativo`), a razão fica entre
610 e 1.260. Faixa das rodadas do VisuAlg: laço de 38,3 a 44,5 s,
Fibonacci de 23,2 a 42,3 s e ordenação de 28,1 a 36,5 s.

Como foi medido:

- **VisuAlg:** `benchmarks/visualg/medir-visualg.ps1` abre o arquivo no
  VisuAlg, envia F9 e conta do F9 que fez a CPU do processo reagir até o
  último instante de atividade antes de 1,5 s de CPU parada. Não conta abrir
  o VisuAlg. Se a CPU não reage em 5 s, o F9 é reenviado; rodadas com menos
  de 0,3 s de CPU são descartadas, porque o programa não chegou a rodar (1
  de 16 tentativas). O tempo de CPU ficou de 2% a 10% abaixo do tempo de
  parede.
- **Gandr:** tempo do processo inteiro, medido de fora, contando os 7,6 ms
  de abrir o processo. Por isso as razões da tabela ficam abaixo da
  diferença real no trabalho de cada programa.
- **Núcleos P:** sem fixar núcleos, o VisuAlg variou até o dobro entre
  rodadas do mesmo programa (Fibonacci com mediana de 67,6 s e faixa de 57,1
  a 84,6 s), por cair nos núcleos E. O Gandr deu os mesmos tempos com e sem
  fixar.
- **Tamanhos:** Fibonacci de 25 e 10 mil elementos, menores que os de
  `benchmarks/`, para o VisuAlg terminar em segundos. O gerador da ordenação
  é `x <- (x * 75 + 74) mod 65537`, porque o inteiro do VisuAlg tem 32
  bits. O `escreval` do laço fica depois do `fimpara`.
- **Saídas:** as do Gandr conferem com a tabela; no VisuAlg foi conferida a
  do Fibonacci (75025).

Para reproduzir no Windows (o PowerShell bloqueia scripts por padrão, e o
`-ExecutionPolicy Bypass` vale só para esse processo):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File benchmarks\visualg\medir-visualg.ps1 -VisuAlg C:\caminho\visualg30.exe
```

O script grava `resultados-visualg-nucleosP.csv` na pasta dele. A máscara
`0xFFF` vale para o i5-14600KF; em outro processador, passe `-Afinidade`
com os núcleos P dele, ou `-Afinidade 0` para deixar o Windows escolher.

## Histórico da máquina virtual

Medido com `gandr medir-desempenho --rodadas 5` (compilação em modo
`release`: `cargo build --release -p gandr_cli`). Cada programa de
`benchmarks/` é compilado uma vez e executado 5 vezes, cada vez numa
máquina nova com a saída em memória; vale o menor tempo. A coluna de passos
é a contagem de instruções da máquina (a mesma de `--medir` e de
`contar operações`): as otimizações não podem mudá-la, nem a saída.

Máquina: Intel Xeon 2,30 GHz (4 núcleos virtuais), Linux 6.18.44,
rustc 1.100.1. Os tempos variam alguns por cento de uma
medição para outra, porque a máquina é compartilhada com outros processos.

## Linha de base (15/12/2026, antes das otimizações)

| programa | mínimo (ms) | mediana (ms) | passos da máquina | saída |
|---|---:|---:|---:|---|
| coletor | 707.0 | 718.5 | 22322052 | confere |
| dicionarios | 704.4 | 711.0 | 46000059 | confere |
| estruturas | 605.8 | 625.7 | 29226618 | confere |
| fibonacci | 313.8 | 317.1 | 29617913 | confere |
| funcoes | 356.3 | 363.2 | 15200145 | confere |
| laco_enquanto | 1523.0 | 1544.3 | 193333355 | confere |
| laco_numerico | 710.8 | 724.8 | 110000017 | confere |
| ordenacao | 1148.0 | 1175.9 | 124211362 | confere |
| poo_campos | 620.1 | 625.7 | 29090738 | confere |
| poo_metodos | 467.3 | 473.4 | 22000151 | confere |
| textos | 203.3 | 208.6 | 10524501 | confere |

## Depois das otimizações (15/12/2026)

Antes e depois medidos na mesma sessão, um programa por vez, alternando o
binário da linha de base e o atual, com 7 rodadas cada (`--rodadas 7`).
Passos e saídas são os mesmos nas duas colunas.

| programa | antes, mínimo (ms) | depois, mínimo (ms) | depois, mediana (ms) | ganho |
|---|---:|---:|---:|---:|
| coletor | 705.6 | 592.3 | 599.2 | 1,19x |
| dicionarios | 689.3 | 521.2 | 533.3 | 1,32x |
| estruturas | 594.8 | 483.0 | 502.1 | 1,23x |
| fibonacci | 309.3 | 173.1 | 177.4 | 1,79x |
| funcoes | 331.1 | 273.8 | 278.0 | 1,21x |
| laco_enquanto | 1513.0 | 408.4 | 417.4 | 3,70x |
| laco_numerico | 700.8 | 295.0 | 297.4 | 2,38x |
| ordenacao | 1116.3 | 561.3 | 572.9 | 1,99x |
| poo_campos | 603.3 | 315.0 | 317.3 | 1,92x |
| poo_metodos | 443.8 | 300.8 | 307.8 | 1,48x |
| textos | 198.3 | 170.9 | 174.6 | 1,16x |

O laço de 10^7 iterações (`laco_numerico`, critério da primeira fase: menos
de 1 segundo) roda em 0,3 s.

### O que foi feito, passo a passo

Cada passo é um commit; o ganho de cada um foi medido logo depois dele
(mínimo de 5 rodadas, em ms; 3 rodadas no primeiro).

1. **Caminhos rápidos para valores simples.** Carregar, guardar e
   descartar inteiros, reais, lógicos e nulo sem passar pelo `clone` e pelo
   destrutor gerais; contas e comparações de inteiros e reais direto.
   laco_enquanto 1523 -> 1383, laco_numerico 711 -> 653,
   fibonacci 314 -> 293, poo_metodos 467 -> 434.
2. **Superinstruções.** Cada função ganha, na primeira execução, um
   "código rápido" paralelo ao bytecode (`gandr_bytecode::rapido`), com
   padrões comuns do compilador numa instrução só: local/constante + conta
   (+ guarda), comparação + salto, índice de vetor por locais, teste e
   incremento do laço `para`. laco_enquanto 1383 -> 400,
   laco_numerico 653 -> 300, fibonacci 293 -> 184, ordenacao 1131 -> 605,
   dicionarios 699 -> 550.
3. **Caches inline de membros.** Leitura e escrita de campo e chamada de
   método por nome guardam, em cada ponto do código, a posição do campo ou
   do método para as duas últimas classes vistas. poo_campos 593 -> 373,
   poo_metodos 426 -> 338, coletor 705 -> 607, estruturas 585 -> 523.
4. **Chamadas.** A chamada de uma função Gandr não clona o valor chamado e
   prepara os locais sem `Vec::resize`. fibonacci 184 -> 170,
   poo_metodos 338 -> 311.
5. **Vetores por posição.** Ler e guardar `v[i]` com vetor e posição válida
   sem a busca de operador de objeto. ordenacao 600 -> 575,
   estruturas 523 -> 495.
6. **Coletor de ciclos.** O índice por endereço usa uma dispersão barata
   e os filhos de cada nó passam por um vetor reaproveitado.
   coletor 590 -> 565.
7. **Grafemas.** Escalares abaixo de U+00A9 não passam pelas tabelas de
   categorias. textos 185 -> 170.

### Como o comportamento fica igual

- A superinstrução só toma o caminho rápido quando nenhuma instrução do
  grupo cruzaria um evento: o limite de passos, a coleta de ciclos e a
  conferência de memória e tempo (a cada 1024 instruções) ou um observador
  (rastreio, depurador, `medir`). A máquina calcula até onde dá para
  pular sem conferir nada (`proximo_evento`); fora disso, ou quando o caso
  não é o simples (outro tipo, estouro, divisão por zero), executa só a
  primeira instrução original do grupo, pelo caminho de sempre.
- Os contadores de `--medir` e `contar operações` andam exatamente como
  andariam instrução por instrução, e os passos continuam sendo os do
  bytecode original.
- `Vm::modo_referencia` desliga o código rápido. O teste
  `crates/gandr_cli/tests/maquina_rapida.rs` roda programas que exercitam
  cada superinstrução e cada cache (inclusive estouro, divisão por zero,
  erros dentro do grupo, `tente`, posições fora do vetor, mais classes que
  entradas no cache, herança, mesclas com campos em posições diferentes,
  filha que troca o campo por acessores, variantes e classes criadas de
  novo) e toda a suíte de conformidade nos dois modos, e compara saída,
  erro (código, mensagem, trecho e pilha), contadores e passos, também com
  o limite de passos em cada ponto (ou numa amostra, nos programas longos).
- Os caches usam como chave o número de série da classe, que nunca se
  repete; variantes, acessores `obter`/`definir`, métodos que não são
  funções Gandr e pontos de tipo `qualquer` (que conferem a visibilidade)
  seguem pelo caminho geral.

### O que foi medido e ficou de fora

- **Dobra de constantes no compilador.** `2 * 3` virar `6` antes da
  execução muda a contagem de passos que `--medir`, `contar operações`, o
  rastreio e o limite de passos mostram ao aluno. As superinstruções dão o
  ganho sem mudar a contagem.
- **Valor menor (16 bytes) ou NaN-boxing.** `Valor` tem 24 bytes porque
  `Texto(Rc<str>)`, `Tupla(Rc<[Valor]>)` e `Nativo(Rc<dyn ...>)` são
  ponteiros largos (16 bytes) e `Intervalo` guarda dois inteiros. Chegar a
  16 bytes pede uma indireção a mais em todo texto e tupla (uma alocação a
  mais por texto criado); NaN-boxing pede `unsafe` espalhado pela máquina e
  pela biblioteca, que casa `Valor` diretamente em cerca de 1600 lugares.
  Nos perfis (callgrind) dos programas acima, copiar valores (`memcpy`)
  fica entre 1 e 2% das instruções, fora `textos` e `estruturas`, onde o
  `memcpy` vem de concatenar textos e de `removerPrimeiro` (O(n), como a
  documentação da `Fila` diz). O ganho esperado não paga o risco.
- **Dispersão barata nos dicionários.** Trocar a SipHash do índice dos
  dicionários por uma dispersão do tipo FxHash cortou 13% das instruções de
  `dicionarios`, mas o tempo não mudou além do ruído (o custo ali é a
  memória de 400 mil entradas); ficou a SipHash, que resiste a chaves
  escolhidas de propósito.
- **Código rápido num `Rc<[Ins]>` local**, para buscar a instrução sem
  passar pelo `OnceCell`: sem ganho medível (fibonacci ficou igual ou pior).
- **Quadros de chamada** já ficam num vetor reaproveitado (`Vec<Quadro>`),
  sem alocação por chamada; o custo restante de `funcoes` é o de cada
  função da biblioteca (`mapear`, `filtrar`, `reduzir`) chamar de volta o
  programa, que entra num laço novo da máquina a cada elemento.
