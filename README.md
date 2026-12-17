<br>
<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-escuro.png">
    <img src="assets/logo-claro.png" alt="Gandr" height="84">
  </picture>
</p>

<p align="center">
  Uma linguagem de programação em português, feita para ensinar Algoritmos, Orientação a Objetos e Estruturas de Dados na universidade.
</p>

<p align="center">
  <a href="https://github.com/gabrielandre-math/gandr/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/gabrielandre-math/gandr/ci.yml?branch=main&label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/vers%C3%A3o-1.0.0-1f5a43" alt="versão 1.0.0">
  <img src="https://img.shields.io/badge/roteiro-fases%200%20a%204%20conclu%C3%ADdas-1f5a43" alt="fases 0 a 4 do roteiro concluídas">
  <img src="https://img.shields.io/badge/conformidade-702%20programas-1f5a43" alt="702 programas de conformidade">
  <img src="https://img.shields.io/badge/Rust-est%C3%A1vel-1f5a43?logo=rust&logoColor=white" alt="Rust estável">
  <img src="https://img.shields.io/badge/licen%C3%A7a-a%20definir-lightgrey" alt="licença a definir">
</p>

<p align="center">
  <a href="#começar">Começar</a> ·
  <a href="#desempenho">Desempenho</a> ·
  <a href="#recursos">Recursos</a> ·
  <a href="docs/especificacao.md">Especificação</a> ·
  <a href="docs/livro/LEIA-ME.md">Livro</a> ·
  <a href="#roteiro">Roteiro</a>
</p>

## O que é

O Gandr é uma linguagem de programação com sintaxe em português, verificação de tipos antes da execução e mensagens de erro escritas para quem está aprendendo. É implementada do zero em Rust e roda os programas numa máquina virtual própria, que compila as partes quentes para código de máquina.

```gandr
#nível algoritmos1

var n = leia.inteiro("Quantos números? ");
var soma = 0;
para i de 1 até n {
    var x = leia.inteiro("Número ${i}: ");
    soma += x;
}
escreva("Média: ${formatar(real(soma) / n, casas: 2)}");
```

O programa acima roda como está na versão atual. Se o aluno digitar `8,5` onde se espera um inteiro, o Gandr diz que aquilo não é um número inteiro e pede de novo, em vez de encerrar com um erro.

Três ideias guiam o projeto:

- **A linguagem não é o obstáculo.** Palavras-chave, mensagens, documentação e formato de números seguem o português do Brasil, e o caminho até C# e Java fica curto: tipos, classes e tradução para Java.
- **O erro é a hora de ensinar.** Cada mensagem diz o que aconteceu, onde, por que e como corrigir, com um código que leva a uma explicação longa.
- **O professor decide o que a turma usa.** Um arquivo declara a disciplina (`#nível algoritmos1`), e o compilador recusa o que ainda não foi ensinado, dizendo em que momento do curso aquilo aparece.

| | |
|---|---|
| **702** programas de conformidade | cada um com a saída ou as mensagens de erro exatas |
| **189** códigos de diagnóstico | erros, avisos e dicas, com `gandr explicar` |
| **29** capítulos de livro-texto | Algoritmos 1 e 2, POO e Estruturas de Dados, com 319 exemplos testados |
| **120** exercícios | no formato do corretor, com gabarito e respostas erradas típicas |
| **14** diagramas da UML 2.5 | gerados do código ou de uma execução |
| **13** linguagens de entrada | Gandr, VisuAlg, Portugol Studio, outra linguagem e mais nove dialetos |

## Começar

Os executáveis para Linux, macOS e Windows saem na página de lançamentos de cada versão, com as notas de [`CHANGELOG.md`](CHANGELOG.md). Para usar a main, compile com o [Rust](https://www.rust-lang.org/pt-BR/tools/install) estável:

```sh
git clone https://github.com/gabrielandre-math/gandr.git
cd gandr
cargo build --release
./target/release/gandr exemplos/ola.gandr
```

Para ter o comando `gandr` no sistema:

```sh
cargo install --path crates/gandr_cli
gandr exemplos/notas.gandr
```

A linguagem não depende de bibliotecas externas. A única é o Cranelift, que gera o código de máquina e fica no crate opcional `gandr_nativo` (`cargo build --release -p gandr_cli --no-default-features` compila sem ele). O editor no navegador fica em [`web/`](web/LEIA-ME.md) e o app de computador em [`desktop/`](desktop/LEIA-ME.md).

## Desempenho

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/graficos/desempenho-escuro.svg">
    <img src="assets/graficos/desempenho-claro.svg" alt="Tempo dos 11 programas de benchmarks no Python 3.13, no Java 21 e no Gandr, em milissegundos" width="880">
  </picture>
</p>

Os 11 programas de [`benchmarks/`](benchmarks) têm o mesmo algoritmo e a mesma saída no Gandr, no Python e no Java, e o tempo conta abrir e compilar o programa (no Java, subir a JVM). Menor tempo de 5 rodadas, em 17/12/2026, Linux x64 com Intel Xeon 2,1 GHz.

| | Gandr | Python 3.13 | Java 21 |
|---|---:|---:|---:|
| laço `enquanto` de 10 milhões de voltas | **25 ms** | 895 ms | 58 ms |
| `fibonacci(30)` recursivo | **14 ms** | 130 ms | 44 ms |
| ordenação | 353 ms | 645 ms | **143 ms** |
| objetos com campos | 252 ms | 209 ms | **62 ms** |

O Gandr ganha do Python em 6 dos 11 programas e do Java em 4 (os dois laços, `fibonacci` e `textos`). Por dentro, a máquina usa registradores nos laços numéricos, valores de 16 bytes, caches de campos e métodos, e o Cranelift transforma as funções e os laços quentes em código de máquina com os mesmos resultados, erros e contadores do interpretador. Nos outros sete o Java ainda leva de 1,8 a 4,4 vezes menos: os laços que percorrem vetores de objetos e chamam métodos continuam no interpretador, e é por aí que segue o trabalho. `tarefa` e `paralelo para cada` usam todos os núcleos (2,6 a 2,8 vezes mais rápido com 4). Método, histórico e todas as tabelas em [`benchmarks/RESULTADOS.md`](benchmarks/RESULTADOS.md); para reproduzir, `python3 benchmarks/comparar.py --rodadas 5`.

## Comparação

| | Gandr | VisuAlg 3.0 | Portugol Studio | Python 3.13 |
|---|---|---|---|---|
| Palavras-chave e mensagens em português | sim | sim | sim | não |
| Depurador passo a passo com as variáveis | sim | sim | sim | com o pdb |
| Teste de mesa que o aluno preenche e o editor confere | sim | não | não | não |
| Classes e herança | sim | não | não | sim |
| Listas e dicionários que crescem | sim | vetores de 1 e 2 dimensões | vetores e matrizes | sim |
| Testes automáticos sem instalar nada | `gandr testar` | não | não | `unittest` |
| Diagramas UML gerados do código | os 14 da UML 2.5 | não | não | não |
| Gera um executável | sim | exporta para Pascal | não | com ferramenta de fora |
| Abre programas do VisuAlg e do Portugol Studio | sim | só os dele | só os dele | não |
| Corretor de exercícios para a turma | `gandr corrigir` | não | não | não |
| Sistemas | Windows, macOS, Linux e navegador | Windows (Linux pelo Wine) | Windows, macOS e Linux | Windows, macOS e Linux |

## Recursos

<details>
<summary><b>Linguagem</b></summary>

- **Mensagens de erro com código, trecho, explicação e sugestão.** Cada erro tem um código fixo (`E2001`, `E3007`...) e `gandr explicar E2001` mostra a explicação longa, com exemplo do erro e da correção. São 189 códigos catalogados, entre erros, avisos e dicas.
- **Níveis por disciplina.** Um arquivo com `#nível algoritmos1` recusa recursão, dicionários e funções anônimas, e diz em que disciplina cada um deles entra.
- **Tipos com inferência local.** O aluno pode omitir os tipos no começo (`var x = 3`), e o compilador ainda encontra `"Idade: " + idade` antes de rodar. Há apelidos de tipo (`tipo Matriz = real[][]`), o tipo `nunca` para funções que não voltam e o literal de regex `r/[0-9]+/i`.
- **Todos os erros de uma vez.** O parser se recupera de erros de sintaxe, e o verificador mostra todos os problemas do programa numa só execução.
- **Erros de execução com linha e pilha de chamadas**, com dicas como "a última posição é 2, porque a contagem começa em 0".
- **Inteiros que não estouram em silêncio.** Estouro, divisão por zero e recursão infinita viram mensagens claras, nunca um número errado ou uma falha da máquina.
- **Números exatos.** `inteiroGrande` (literal `10g`, sem limite de tamanho; `longo` é apelido) e `decimal` (28 dígitos, para dinheiro: `0.1 + 0.2` dá exatamente `0.3`), que aceitam inteiros mas não se misturam com `real` sem uma conversão à vista.
- **Tipos com tamanho de C#.** `int`, `long`, `short`, `byte`, `sbyte`, `ushort`, `uint`, `float` e `double` são apelidos de `inteiro` e `real` que conferem a faixa: `var cor: byte = 300;` não compila (E2105, como o CS0031 do C#), e um `byte` que passa de 255 ao rodar para o programa (E3026) mostrando o número que o C# guardaria em silêncio.
- **Formato brasileiro onde importa.** `leia.real()` aceita `3,5` e `3.5`, e `formatar(x, casas: 2)` escreve `8,00`.
- **Controle de fluxo completo.** `se` como valor, `escolha`, `enquanto`, `fazer ... enquanto`, `repita ... até`, `para de ... até ... passo`, `para cada`, `para` no estilo C, rótulos, `sustar` e `continua`, intervalos com passo (`10..1 passo -1`) e laços como valor (`sustar valor` com `senão`).
- **Coleções de verdade.** Vetores, matrizes, dicionários, tuplas e intervalos, com fatias (`v[i:j:k]`), compreensões (`[x * x para cada x em v se x > 0]`), desestruturação de tupla, vetor (`var [a, ...resto] = v`) e registro (`var {nome} = p`) e atribuição múltipla.
- **Funções** com parâmetros padrão, nomeados e variádicos (`...valores: real[]`), funções anônimas, fechamentos e recursão.
- **Máquina virtual de bytecode** sem dependências externas, com superinstruções e caches inline que não mudam a contagem de passos, e **compilação nativa** das partes quentes: no `gandr executar`, as funções numéricas chamadas muitas vezes e os laços que dão muitas voltas viram código de máquina (Cranelift) com os mesmos resultados, erros e contadores do interpretador. Um laço de 10 milhões de iterações roda em cerca de 25 ms, umas 35 vezes mais rápido que o Python 3.13 e o dobro da velocidade do Java 21, e o `fibonacci` recursivo dos benchmarks em 14 ms, contra 130 ms no Python e 44 ms no Java (build de release, Linux x86-64, o Java contando subir a JVM). Por dentro, a máquina usa registradores nos laços numéricos e valores de 16 bytes; nos 11 programas de [`benchmarks/`](benchmarks/RESULTADOS.md) o Gandr ganha do Python em 6 e do Java em 4 (`fibonacci`, os dois laços e `textos`); `--sem-nativo` roda tudo no interpretador e `gandr medir-desempenho` mede os programas de [`benchmarks/`](benchmarks/RESULTADOS.md).
- **Todos os núcleos do processador:** `var t = tarefa calcular(v)` roda a função em outro núcleo e `aguardar t` devolve o resultado; `paralelo para cada x em v { ... }` divide as voltas entre os núcleos. Cada núcleo trabalha com cópias, a saída sai na ordem do laço comum e o compilador recusa o corpo que grava fora dele. Num processador de 4 núcleos, os programas de [`benchmarks/_paralelo/`](benchmarks/RESULTADOS.md) rodam 2,6 a 2,8 vezes mais rápido que num só (especificação, seção 6.1).
- **Saída para ferramentas.** `gandr verificar --json` entrega os diagnósticos em JSON para editores e corretores automáticos.

</details>

<details>
<summary><b>Orientação a objetos, no nível <code>poo</code></b></summary>

- **Classes** com `novo`, construtores, `isto`, campos com valor inicial, membros `estático`, visibilidade `público`, `privado` e `protegido`, e propriedades com `obter` e `definir`.
- **Herança** simples com `herda`, `super.construtor(...)` e `super.método(...)`, classes e métodos `abstrato` e `final`, e `@sobrescreve` obrigatório ao redefinir um método.
- **Interfaces** com métodos padrão, várias por classe e herança entre elas; o conflito entre dois métodos padrão com o mesmo nome é apontado e a classe decide.
- **Mesclas** (`mescla`) para reaproveitar comportamento sem herança, e **extensões** (`extensão texto { ... }`) para acrescentar métodos a tipos que já existem.
- **Genéricos** em classes, interfaces e funções, com restrições (`<T: Comparável<T>>`) e inferência dos argumentos de tipo.
- **Polimorfismo** com teste de tipo (`x é Gato`) que estreita a variável, e uma dica quando o método só existe numa classe filha.
- **Operadores redefiníveis** (`+ - * / \ % ** == <`, `[]`, `[]=` e `chamar`), `paraTexto()` para a exibição e `Comparável<T>` para ordenar.
- **Iteradores**: uma classe que implementa `Iterável<T>` ou `Iterador<T>` funciona em `para x em objeto`.
- **Registros** imutáveis com `.com(...)`, **enumerações** com dados e métodos, e `escolha` com casamento de padrões (guardas, alternativas, intervalos, tipos, tuplas, vetores com `...resto`, campos por nome, padrões aninhados) que avisa quando falta um caso.
- **Opcionais** (`T?`) com `?.`, `??` e `!`, e estreitamento depois de `se x != nulo`.
- **Exceções** com `tente`, `pegue` por tipo, `senão`, `finalmente` e `falhar`, a hierarquia `Erro`, `ErroDeValor`, `ErroDeÍndice` e outras com `mensagem`, `causa` e `pilha`, erros próprios por herança, e `tendo objeto como x { }`, que sempre chama `finalizar()`.
- **Módulos**: `exportar`, `importar { a, b como c } de "arquivo"`, `importar tudo como m de "arquivo"`, reexportação com `exportar { x como y } de m`, declaração `módulo nome` e importação dinâmica `importar("nome")` no nível completo, com aviso de importação circular e de nome não exportado; biblioteca padrão com `matemática`, `aleatório`, `tempo`, `arquivos`, `sistema`, `formatos` (JSON, CSV, YAML e TOML), `estatística` (descritiva, correlação, regressão e distribuições), `rede` (cliente HTTP, TCP e servidor HTTP didático), `cripto` (hashes, HMAC, AES e cifras didáticas) e `brasil` (CPF, CNPJ alfanumérico, CEP, telefone, placas, boleto, extenso, estados, feriados e dias úteis), expressões regulares com motor próprio (`regex("padrão", "opções")` ou o literal `r/padrão/opções`) e textos medidos por grafemas.
- **Dados, imagens e gráficos**: `dados` (tabela no estilo pandas, com CSV e JSON, filtros, ordenação, agrupamentos, junções, ausentes, `descrever` e tabela dinâmica), `imagens` (pixels e cores, Netpbm e PNG lidos e gravados com deflate próprio, filtros, convolução e desenho) e `gráfico` (tartaruga, tela 2D e gráficos de barras, linhas, dispersão, pizza e histograma), em SVG, PNG ou texto no terminal; no editor web, `mostrar()` desenha a figura na saída.
- **Decoradores** `@obsoleto`, `@memorizar`, `@pura` (o verificador recusa efeitos colaterais), `@complexidade("O(n)")` (mostrada na `ajuda`), `@limiteTempo("2s")` (vale no `gandr testar`) e anotações próprias, e **reflexão** com `refletir(objeto)`, que mostra classe, mãe, campos, métodos e decoradores.

A pasta [`exemplos/poo`](exemplos/poo) tem projetos completos (biblioteca, banco, zoológico e uma escola dividida em módulos), oito padrões de projeto (estratégia, observador, fábrica, decorador, singleton, adaptador, comando e método template) e um exemplo para cada princípio SOLID.

</details>

<details>
<summary><b>Ensino: memória, complexidade, diagramas, editores</b></summary>

- **Memória visível e volta no tempo.** `gandr executar --passo-a-passo` mostra, a cada linha, a pilha com as variáveis, as globais e os objetos do montão com setas, e deixa voltar e avançar. `gandr rastrear` escreve a explicação de cada passo em texto ("linha 5: a variável `i` passou de 2 para 3"), ou o rastro inteiro em JSON para editores. Dentro do programa, `memória()` escreve o estado atual e `pausar()` é um ponto de parada.
- **Medição de complexidade.** `medir { ... }` devolve comparações, trocas, atribuições, acessos, chamadas, alocações, passos e tempo do bloco; `contar operações(n) para n em [100, 1000, 10000] { ... }` escreve a tabela, um gráfico em texto e a ordem de crescimento estimada; `complexidade(f)` devolve só a estimativa.
- **Diagramas a partir do código.** `gandr diagrama classes`, `fluxo` e `chamadas` geram diagrama de classes, fluxograma e árvore de recursão em Mermaid, SVG e, conforme o diagrama, PlantUML ou texto. Os 14 diagramas da UML 2.5 saem do código (classes, pacotes, componentes, estrutura composta, implantação, perfil, casos de uso, atividade, visão geral da interação) ou de uma execução (objetos, máquina de estados, sequência, comunicação, tempo), em SVG e JSON: `gandr diagrama sequencia banco.gandr sacar` desenha cada chamada de um saque, até a exceção. A aba Diagramas da IDE gera e edita os mesmos diagramas, com peças, ligações, inspetor e desfazer, e guarda cada um no projeto ([`docs/livro/23-diagramas.md`](docs/livro/23-diagramas.md)).
- **Testes embutidos.** O módulo `testes` traz `teste`, `grupo`, ganchos, testes parametrizados e afirmações com a diferença destacada ("na posição 2: esperava 5, veio 3"). `gandr testar` roda os arquivos `*.teste.gandr`, mede a cobertura de linhas, funções e ramos (LCOV) e gera TAP, JUnit e JSON.
- **Corretor automático.** O professor descreve o exercício num `exercicio.toml` (enunciado, nível, código inicial, testes públicos e ocultos, pesos, funções proibidas) e `gandr corrigir exercicio.toml respostas/` corrige a turma inteira numa caixa de areia, com limite de tempo e de memória por teste e sem acesso a arquivos ou rede: nota de 0 a 10, `notas.csv`, um relatório por aluno e saída JUnit ou TAP. O exercício pode ter rubrica com critérios e pesos e rodar em modo prova (nível travado, módulos permitidos, registro com horário e SHA-256 de cada entrega), e `gandr similaridade` (ou `--similaridade` no corretor) lista os pares de respostas parecidas por tokens normalizados, winnowing (como o MOSS) e estrutura da árvore sintática, resistentes a renomear variáveis, mudar a ordem das funções e trocar `para` por `enquanto`, com um relatório HTML que mostra os trechos coincidentes lado a lado, como indício para a revisão humana. As 40 respostas de demonstração em [`exemplos/exercicios/soma`](exemplos/exercicios/soma) são corrigidas em poucos milissegundos.
- **Editor no navegador.** O Gandr inteiro compila para WebAssembly e roda num site estático, sem servidor: editor (CodeMirror 6, com a interface em TypeScript e React em `web/ui`) com realce, dobra de blocos, completar e erros na linha enquanto se digita, paleta de comandos (Ctrl/Cmd+K), painéis redimensionáveis, execução num Web Worker (o botão Parar resolve o laço infinito), painel de memória com linha do tempo, diagramas (classes, fluxograma, árvore de chamadas e o editor dos 14 diagramas da UML 2.5), exercícios com testes públicos e entrega da resposta num arquivo pronto para o corretor. Projetos com vários arquivos em abas (guardados no navegador, exportáveis como `.zip` ou `.json`), compartilhamento por link com o código comprimido na URL, exemplos por nível, aba Testes para os `*.teste.gandr`, terminal interativo, `leia` que pergunta na própria saída e preferências guardadas. A ajuda da IA, opcional e desligada por padrão, explica o erro, o trecho selecionado ou dá uma dica sem a resposta, no nível que o aluno escolhe (pistas, médio ou completo), com o Ollama local ou a chave do próprio aluno (Anthropic e os serviços compatíveis com a API da OpenAI), e some no exercício em modo prova. Veja [`web/LEIA-ME.md`](web/LEIA-ME.md).
- **Servidor de linguagem e depurador.** `gandr lsp` e `gandr dap` atendem VS Code, Neovim, Helix, Zed, as IDEs da JetBrains, Sublime Text, Emacs e outros editores: diagnósticos, informações ao passar o mouse, ir para a definição, renomear, autocompletar, formatação, pontos de parada com condição, pilha e variáveis. Os pacotes de cada editor ficam em [`editores/`](editores/LEIA-ME.md) (extensão do VS Code, plugins do Neovim e da JetBrains, extensão do Zed, configuração do Helix, pacote do Sublime Text e `gandr-mode` do Emacs), com a gramática tree-sitter em [`editores/tree-sitter-gandr`](editores/tree-sitter-gandr); nenhum foi publicado ainda.
- **Máquina que não cai.** Estruturas com ciclo não derrubam `escreva`, `==`, `clonar` nem o visualizador; um coletor de ciclos sobre a contagem de referências libera objetos que apontam uns para os outros (`coletarCiclos()` força uma coleta); limites de memória e de tempo param o programa com erro codificado, recursão funda nunca estoura a pilha do Rust e um defeito interno aparece como E3099, em português.
- **Formatador.** `gandr formatar` deixa o código no estilo único da linguagem (`--verificar` para o CI).
- **Ajuda e dicas.** `ajuda("vetor.ordenar")` ou `gandr ajuda texto.dividir` explicam palavras-chave, tipos, funções, métodos, módulos e as classes do próprio programa. Dicas pedagógicas (`D0002` a `D0011`) apontam troca sem variável auxiliar, laço que não muda a condição, recursão sem caso base e outros vícios comuns, sem impedir a execução; `#dicas desligar D0003` desliga uma delas.
- **Dialetos.** Programas de VisuAlg (`.alg`), Portugol Studio (`.por`), outra linguagem (`.compat`, `.egua`), Pituguês (`.pitu`), Potigol (`.poti`), Calango (`.calango`), Mapler (`.mapler`), Portugol IPT (`.ipt`), BIRL (`.birl`), Prisma (`.prisma`), Tenda (`.tenda`) e Guarani (`.guarani`) rodam direto com `gandr programa.alg` e herdam as mensagens, o depurador, o visualizador e o corretor; `gandr traduzir` converte o arquivo para Gandr, e `--de <dialeto>` ou a diretiva `#dialeto nome` escolhem o dialeto de um arquivo com outra extensão. Veja [`docs/dialetos.md`](docs/dialetos.md).

</details>

<details>
<summary><b>Estruturas de Dados, pacotes e tradução</b></summary>

- **Módulos `estruturas` e `algoritmos`.** A partir de `#nível estruturas`, `importar { Pilha, Fila } de estruturas` traz pilhas, filas, listas ligadas, heaps, árvores (de busca, AVL, rubro-negra, B), trie, tabelas hash, grafos e união-busca, e `importar tudo como alg de algoritmos` traz ordenações, buscas, BFS, DFS, caminhos mínimos, árvores geradoras, programação dinâmica e backtracking. Os dois são escritos em Gandr legível (`gandr fonte estruturas.Pilha`), com `@complexidade` em cada operação; `medir` conta o trabalho deles como o do código do aluno, e `alg.mostrarPassos(verdadeiro)` desenha cada passo. O curso em [`exemplos/estruturas`](exemplos/estruturas) tem doze aulas.
- **Desenhos das estruturas.** Uma classe marcada com `@visualizar(como: "lista")` (ou pilha, fila, deque, lista dupla, árvore, heap, tabela hash, grafo, união-busca, matriz) aparece desenhada: `desenhar(valor)` escreve caixas e setas em texto, `desenhar(valor, formato: "svg")` devolve o SVG, `destacar(v, "atual", nó)` e o método `destaques()` pintam elementos, e os desenhos entram em `memória()`, no passo a passo, no rastro JSON, no depurador e no painel Memória do editor web. Vetores, matrizes e dicionários também se desenham, e listas circulares não travam o desenho.
- **Pacotes.** O `pacote.toml` declara as dependências (versões semânticas, pastas ou repositórios Git), `gandr pacote instalar` resolve as versões com retrocesso e grava a `pacote.trava` com a soma SHA-256 de cada pacote, e o programa usa `importar { x } de "pacote"`. O registro é uma pasta ou um repositório Git de índice; publicar num registro remoto só prepara os arquivos do pedido de junção. Veja [`docs/pacotes.md`](docs/pacotes.md).
- **Tradução para Python, JavaScript e Java.** `gandr traduzir programa.gandr --para python` (ou `javascript`, ou `java`) gera código equivalente, com um módulo de apoio que tem a biblioteca do Gandr com os mesmos nomes; 316 dos 317 programas de conformidade traduzidos dão a mesma saída em Python e em JavaScript. No Java o código sai com tipos, classes, `record` e `enum`, e leva junto os módulos `estruturas` e `algoritmos`; 320 dos 321 programas traduzidos dão a mesma saída com `javac` e `java`. O editor web mostra a tradução no botão Ver em Python/JS.

</details>

<details>
<summary><b>Para a turma: compilação, turmas, livro e mais editores</b></summary>

- **Executável, C e bibliotecas nativas.** `gandr compilar programa.gandr` gera um executável autocontido (o runtime com o bytecode anexado), também para outro sistema com `--runtime`; `--para c` traduz um subconjunto (tipos básicos, controle de fluxo, funções, vetores e textos) para C legível, com uma função de C por função do Gandr; e blocos `externo "m" { função cos(x: real): real }` chamam a libc, a libm ou uma biblioteca sua sem libffi, só com permissão (`--permitir-ffi`). Guia em [`docs/compilacao.md`](docs/compilacao.md).
- **Turmas do próprio Gandr.** `gandr turmas servir --config turmas.toml` abre a plataforma de turmas: professor e alunos entram com e-mail e senha (Argon2id, sessão em cookie `HttpOnly`, convites por link), com os dados num SQLite que não sai da faculdade. `gandr turmas professor` cria a primeira conta. O professor cria turmas, passa um código de 6 letras ou importa o CSV da secretaria e publica atividades: um exercício com prazo, nota máxima, limite de tentativas e desconto para entrega atrasada, ou uma prova com janela de horário. O aluno abre a atividade no editor web, clica em Entregar e o corretor dá a nota na hora, pelos testes ocultos. O painel da turma mostra as notas de cada aluno, onde a turma trava, dicas para quem travou, exercícios novos conferidos pelo corretor e provas com relatório de respostas parecidas ([`docs/painel-do-professor.md`](docs/painel-do-professor.md)). Guia em [`docs/turmas.md`](docs/turmas.md).
- **Gandr em qualquer página.** Com o [`gandr-script.js`](web/gandr-script.js), um `<script type="text/gandr">` numa página HTML roda no navegador e mostra a saída no lugar, com entrada, botão Executar e erros didáticos ([exemplo](web/exemplos/script.html)).
- **Livro-texto e banco de exercícios.** [`docs/livro`](docs/livro/LEIA-ME.md) é um livro em português para as quatro disciplinas (Algoritmos 1 e 2, POO e Estruturas de Dados), com 29 capítulos e 8 apêndices; cada exemplo do livro roda nos testes, e `gandr livro` mostra e busca os capítulos no terminal. [`exercicios/`](exercicios/LEIA-ME.md) tem 120 exercícios no formato do corretor, cada um com gabarito e respostas erradas típicas que os testes corrigem a cada mudança.
- **Framework web.** O pacote [`pacotes/web`](pacotes/web/LEIA-ME.md), escrito em Gandr sobre `rede.servirHttp`, tem rotas com parâmetros, respostas em texto, HTML e JSON, modelos de página, arquivos estáticos, intermediários, formulários e sessões; [`exemplos/web`](exemplos/web) é uma lista de tarefas completa.
- **Mais editores e dialetos.** Além do VS Code, há pacotes para Neovim, Helix, Zed, as IDEs da JetBrains, Sublime Text e Emacs, com a gramática tree-sitter completa ([`editores/`](editores/LEIA-ME.md)); e nove dialetos novos (Pituguês, Potigol, Calango, Mapler, Portugol IPT, BIRL, Prisma, Tenda e Guarani) rodam e se traduzem para Gandr.
- **Máquina mais rápida.** Superinstruções num código rápido derivado do bytecode e caches inline de campos e métodos deixam os programas de [`benchmarks/`](benchmarks/RESULTADOS.md) de 1,2 a 3,7 vezes mais rápidos, com a mesma saída e a mesma contagem de passos; o executável de `gandr compilar` usa o mesmo caminho. Depois vieram a máquina de registradores e os valores de 16 bytes ([Desempenho](#desempenho)).

</details>

## Exemplos

Todos os trechos desta seção foram executados com a versão 1.0.0, e a saída mostrada é a que o Gandr produz.

### Variáveis, laços e interpolação

```gandr
var nome = "Ana";
var notas = [8.5, 7.0, 9.0];
escreva("${nome} tirou média ${formatar(notas.média(), casas: 1)}");
// Ana tirou média 8,2

para i de 10 até 0 passo -2 {
    escreva(i, fim: " ");
}
// 10 8 6 4 2 0
```

### Funções, recursão e tuplas

```gandr
#nível algoritmos2

função fib(n: inteiro): inteiro {
    se n < 2 { retorna n; }
    retorna fib(n - 1) + fib(n - 2);
}

função dividir(a: inteiro, b: inteiro): (inteiro, inteiro) {
    retorna (a / b, a % b);
}

var (quociente, resto) = dividir(17, 5);
escreva(fib(20), quociente, resto);
// 6765 3 2
```

### Dicionários e funções de ordem superior

```gandr
#nível algoritmos2

var frase = "o tempo perguntou ao tempo quanto tempo o tempo tem";
var contagem: dicionário<texto, inteiro> = {:};
para cada palavra em frase.dividir() {
    contagem[palavra] = contagem.obter(palavra, 0) + 1;
}
para cada (palavra, vezes) em contagem {
    escreva("${palavra}: ${"*".repetir(vezes)}");
}
// o: **
// tempo: ****
// ...

escreva(mapear([1, 2, 3, 4], x => x * x));
// [1, 4, 9, 16]
```

### Algoritmos do jeito que aparecem no quadro

```gandr
função buscaBinaria(v: inteiro[], alvo: inteiro): inteiro {
    var inicio = 0;
    var fim = tamanho(v) - 1;
    enquanto inicio <= fim {
        var meio = (inicio + fim) / 2;
        se v[meio] == alvo { retorna meio; }
        senão se v[meio] < alvo { inicio = meio + 1; }
        senão { fim = meio - 1; }
    }
    retorna -1;
}

função mdc(a: inteiro, b: inteiro): inteiro {
    enquanto b != 0 {
        a, b = b, a % b;
    }
    retorna a;
}

escreva(buscaBinaria([2, 3, 5, 7, 11, 13], 11), mdc(84, 36));
// 4 12
```

A pasta [`exemplos/`](exemplos) tem programas completos como estes, e todos são executados pelos testes a cada mudança.

### Erros que ensinam

O compilador verifica o programa inteiro antes de executar:

```
erro[E2001]: o operador `+` não funciona entre texto e inteiro
 --> idade.gandr:2:9
  |
2 | escreva("Ano que vem: " + idade + 1)
  |         ^^^^^^^^^^^^^^^   ----- isto é inteiro
  |         |
  |         isto é texto
  |
  = sugestão: para juntar texto com outro valor, use interpolação: "total: ${x}", ou texto(x)
  = saiba mais: gandr explicar E2001

1 erro encontrado; o programa não foi executado.
```

Nomes digitados errado ganham sugestão, e hábitos de outras linguagens também:

```
erro[E2101]: `média` não foi definido
  |
2 | escreva(média(notas))
  |         ^^^^^ nome desconhecido
  |
  = explicação: `média` existe, mas é um método de vetor, série e agrupamento: ele vem depois do valor e de um ponto
  = sugestão: escreva o valor antes do ponto, por exemplo `notas.média()`
```

Erros de execução mostram onde aconteceram e o caminho até lá:

```
erro[E3007]: posição 3 fora dos limites: o vetor tem 3 elementos (posições 0 a 2)
 --> ultimo.gandr:2:13
  |
2 |     retorna v[tamanho(v)]
  |             ^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em ultimo (ultimo.gandr:2:13)
      em principal (ultimo.gandr:4:9)
  = sugestão: a última posição é 2, porque a contagem começa em 0
  = saiba mais: gandr explicar E3007
```

Há também avisos didáticos: variável declarada e nunca usada, nome que esconde outro, código que nunca será alcançado e um `para i de 5 até 1` que nunca executa, com a dica de usar `passo -1`. Um `se x = 5` vira erro com a sugestão de usar `==`.

### Níveis por disciplina

O professor declara o nível no topo do arquivo, e o compilador recusa o que está acima dele sem esconder que o recurso existe:

```
erro[E2050]: recursão não faz parte de Algoritmos 1
 --> fatorial.gandr:5:17
  |
5 |     retorna n * fatorial(n - 1)
  |                 ^^^^^^^^ recurso de Algoritmos 2
  |
  = explicação: o arquivo declara `#nível algoritmos1`; recursão existe no Gandr e faz parte de Algoritmos 2
  = saiba mais: gandr explicar E2050
```

| Nível | O que libera | Estado |
|---|---|---|
| `algoritmos1` | variáveis, tipos básicos, operadores, `se`, `escolha`, laços, `escreva` e `leia`, vetores, funções simples; tipos podem ser omitidos | pronto |
| `algoritmos2` | matrizes, dicionários, tuplas, recursão, funções anônimas e de ordem superior, texto avançado | pronto |
| `poo` | classes, herança, interfaces, mesclas, extensões, genéricos, operadores, exceções, registros, enumerações, decoradores, reflexão; tipos obrigatórios nos parâmetros | pronto |
| `estruturas` | módulos `estruturas` e `algoritmos` (escritos em Gandr, legíveis com `gandr fonte`), visualização | pronto, com desenhos |
| `completo` | tudo, sem restrições | aceito |

Sem a diretiva, o arquivo não tem restrição de nível.


## Linha de comando

| Comando | O que faz |
|---|---|
| `gandr programa.gandr` | executa o programa |
| `gandr executar programa.gandr --entrada dados.txt` | executa lendo a entrada de um arquivo |
| `gandr executar programa.gandr --passos 1000000` | para o programa depois de um número de instruções, útil para corrigir exercícios com laço infinito |
| `gandr -c 'escreva(2 + 2)'` e `gandr - < programa.gandr` | executa código escrito na linha de comando ou lido da entrada padrão |
| `gandr programa.gandr -- a b` | o que vem depois de `--` vai inteiro para `sistema.argumentos()` |
| `gandr executar programa.gandr --nível algoritmos1` | impõe um nível a todos os arquivos do programa |
| `gandr executar programa.gandr --medir` | no fim, escreve a medição do programa inteiro (comparações, trocas, passos, tempo) |
| `gandr executar programa.gandr --semente 42` | números aleatórios repetíveis |
| `gandr executar programa.gandr --grafico contagem.svg` | grava o gráfico de cada `contar operações` em SVG |
| `gandr verificar programa.gandr` | só verifica sintaxe e tipos, sem executar |
| `gandr verificar programa.gandr --json` | diagnósticos em JSON, para editores e corretores |
| `gandr bytecode programa.gandr` | mostra o bytecode que a máquina virtual executa, em português |
| `gandr medir-desempenho [pasta]` | mede o tempo da máquina virtual nos programas de `benchmarks/` (`--rodadas n`, `--só nome`) e confere as saídas |
| `gandr cst programa.gandr` | mostra a árvore sintática concreta, com espaços e comentários, para depuração |
| `gandr explicar E2001` | explica um código de erro, com exemplo e correção |
| `gandr explicar --todos` | lista todos os códigos |
| `gandr executar programa.gandr --passo-a-passo` | executa linha por linha, mostrando a memória, com volta no tempo |
| `gandr rastrear programa.gandr [--json]` | explica cada passo da execução em texto, ou entrega o rastro em JSON |
| `gandr desenhar programa.gandr [--formato svg\|texto] [--saida pasta]` | grava um desenho das estruturas marcadas com `@visualizar` por chamada de `desenhar` (ou por passo em que uma estrutura muda) |
| `gandr diagrama classes\|fluxo\|chamadas programa.gandr` | gera diagramas (`--formato mermaid\|plantuml\|svg`) |
| `gandr diagrama sequencia programa.gandr [método]` | gera um dos 14 diagramas da UML 2.5 (`objetos`, `pacotes`, `componentes`, `estrutura`, `implantacao`, `perfil`, `casos_de_uso`, `atividade`, `estados`, `sequencia`, `comunicacao`, `visao_geral`, `tempo`; `--formato svg\|json`, e `mermaid` para sequência e estados) |
| `gandr formatar arquivos ou pastas` | formata o código (`--verificar` só confere) |
| `gandr documentar [arquivos ou pastas]` | gera páginas de referência (HTML com busca, ou `--formato markdown`) a partir dos comentários `///` e `/** */`; `--saida pasta`, `--titulo`, `--privados` |
| `gandr traduzir programa.alg` | traduz um programa de dialeto (VisuAlg, Portugol Studio, outra linguagem, Potigol, BIRL...) para Gandr; `--de potigol` escolhe o dialeto de um arquivo com outra extensão |
| `gandr traduzir programa.gandr --para python\|javascript\|java` | traduz o programa e os módulos dele para Python 3, JavaScript ou Java (`--saida pasta`, `--forçar`) |
| `gandr compilar programa.gandr [-o saída]` | gera um executável que roda sem o Gandr instalado (`--runtime gandr-de-outro-sistema`, `--permitir-ffi`) |
| `gandr compilar programa.gandr --para c [--construir]` | traduz um subconjunto da linguagem para C legível; com `--construir`, compila com o `cc` |
| `gandr executar programa.gandr --permitir-ffi` | deixa os blocos `externo` chamarem bibliotecas nativas |
| `gandr testar [arquivos ou pastas]` | roda os testes `*.teste.gandr` e os blocos `@exemplo` da documentação (`--cobertura`, `--formato tap\|junit\|json`, `--limite-tempo ms`, `--observar`) |
| `gandr novo projeto pasta` | cria um projeto com `pacote.toml`, programa, módulo e teste |
| `gandr novo turma pasta` | cria a pasta da turma: `pacote.toml` com nível padrão e níveis próprios (recursos permitidos e proibidos, como proibir `ordenar`), exemplos e um exercício |
| `gandr pacote novo nome` | cria um pacote com `pacote.toml`, ponto de entrada e teste |
| `gandr pacote adicionar nome[@versão]` | declara e instala uma dependência (`--git url --etiqueta v1.0`, `--caminho pasta`, `--dev`); também `remover`, `instalar [--congelado]`, `atualizar`, `árvore` e `buscar` |
| `gandr pacote empacotar` / `publicar` | confere e gera o `.tar.gz` do pacote; publica num registro local ou prepara o pedido de junção do registro Git |
| `gandr exercicio novo pasta` | cria um exercício de exemplo para o professor |
| `gandr exercicio empacotar exercicio.toml` | gera o `exercicio.json` que o editor web abre |
| `gandr corrigir exercicio.toml respostas/` | corrige as respostas da turma: notas, CSV e relatórios |
| `gandr similaridade respostas/` | pares de respostas parecidas (`--limite 0.8`, `--base modelo.gandr`, `--saida relatório.html\|json\|txt`) |
| `gandr turmas servir --config turmas.toml`, `gandr turmas professor` e `gandr turmas senha` | plataforma de turmas do Gandr: contas, turmas, atividades e painel do professor |
| `gandr livro` / `gandr livro 16` / `gandr livro buscar herança` | lista os capítulos do livro-texto, mostra um capítulo ou busca um termo |
| `gandr ajuda texto.dividir` | explica uma palavra-chave, tipo, função, método ou módulo |
| `gandr ajuda E3007` | explica um código de erro (como `ajuda("E3007")`; `ajuda(erro)` num `pegue` explica aquele erro) |
| `gandr ajuda estruturas.Pilha` e `gandr fonte estruturas.Pilha` | documentação e código de uma classe ou função dos módulos `estruturas` e `algoritmos` |
| `gandr lsp` e `gandr dap` | servidor de linguagem e depurador para editores |
| `gandr depurar --texto programa.gandr [--porta 4711]` | depurador em texto com comandos em português (`passo`, `continuar`, `pilha`, `variáveis`, `parar em 5`, `voltar`), pelo teclado ou por TCP local |
| `gandr repl` ou só `gandr` | modo interativo |

O modo interativo aceita blocos de várias linhas e mostra o valor das expressões:

```
>> var x = 3
>> x * 14
42
>> [1, 2, 3].mapear(n => n * n)
[1, 4, 9]
```

Comandos do modo interativo: `:tipo expr` mostra o tipo sem executar, `:memória` mostra as variáveis e os objetos, `:erro` explica o último erro, `:ajuda nome`, `:limpar` e `:sair`. No terminal, os valores aparecem com uma cor por tipo (desligadas com `NO_COLOR` ou sem terminal), a linha se edita com as setas e o histórico fica em `~/.gandr_historico`.

Os códigos de saída seguem a convenção usual: `0` para sucesso, `1` para erro de compilação e `2` para erro de execução.


## Roteiro

| Fase | Conteúdo | Estado |
|---|---|---|
| 0. Fundação | repositório, workspace, CI, gramática inicial, suíte de conformidade, catálogo de diagnósticos | concluída |
| 1. Algoritmos 1 e 2 | linguagem básica, tipos, funções, coleções, máquina virtual, CLI | concluída |
| 2. POO e módulos | orientação a objetos completa (classes, herança, interfaces, mesclas, extensões, genéricos, operadores, iteradores, decoradores, reflexão), registros, enumerações, casamento de padrões, exceções, módulos e biblioteca padrão, nível `poo`, binários para Linux, macOS e Windows | concluída |
| 3. Ensino e editores | visualizador de memória com volta no tempo, medição de complexidade, diagramas, testes embutidos, corretor automático, LSP, depurador, VS Code, editor web em WebAssembly, formatador, ajuda, dicas pedagógicas, dialetos VisuAlg, Portugol Studio e outra linguagem | concluída na versão 1.0 |
| 4. Estruturas de Dados | módulos `estruturas` e `algoritmos` escritos em Gandr, desenhos das estruturas (`@visualizar`, `desenhar`, `destacar`, `gandr desenhar`) ligados ao passo a passo dos algoritmos, módulos `rede`, `estatística`, `cripto`, `brasil`, `dados`, `imagens` e `gráfico`, pacotes com `pacote.toml` e trava, tradução para Python e JavaScript | concluída |
| 5. Alcance | executável autocontido, back-end C e blocos `externo` (FFI), plataforma de turmas própria, similaridade de respostas, `gandr-script.js`, pacotes para mais seis editores, nove dialetos novos, máquina virtual mais rápida, livro-texto, banco de exercícios e framework web | em andamento: o que está na coluna ao lado já entrou; veja abaixo o que ficou de fora |

<details>
<summary><b>O que cada fase entregou</b></summary>

A fase 1 atingiu o critério de pronto do plano: os programas de conformidade passam, inclusive os que comparam as mensagens de erro, e o laço de 10^7 iterações roda em 0,53 s. A árvore sintática concreta, que tinha ficado pendente, já existe: guarda o texto inteiro, com espaços e comentários, e é dela que o formatador tira os comentários e o servidor de linguagem tira as dobras e a seleção por intervalo (`gandr cst programa.gandr` mostra a árvore).

A fase 2 trouxe a orientação a objetos inteira, que antes estava dividida com a fase 4: genéricos, mesclas, extensões, sobrecarga de operadores e reflexão já fazem parte do nível `poo`. São 348 programas de conformidade, cada um com a saída ou as mensagens de erro exatas. Os binários prontos são gerados pelo fluxo de lançamento quando uma versão recebe uma etiqueta `v*`.

A fase 3 trouxe as ferramentas de ensino e os editores; ao fim dela a suíte tinha 517 programas de conformidade e 373 testes em Rust. O critério de pronto do plano é um professor criar um exercício, distribuí-lo pelo editor web e corrigir 40 respostas com um comando: o exemplo em [`exemplos/exercicios/soma`](exemplos/exercicios/soma) faz exatamente isso, e o guia [`docs/testes-e-corretor.md`](docs/testes-e-corretor.md) mostra o caminho.

A fase 4 trouxe a disciplina de Estruturas de Dados: os módulos `estruturas` e `algoritmos`, escritos em Gandr e com um curso de doze aulas em [`exemplos/estruturas`](exemplos/estruturas); os desenhos das estruturas, que aparecem no terminal, no passo a passo e no editor web, e o passo a passo dos algoritmos (`algoritmos.mostrarPassos(verdadeiro)`) desenha cada troca ou visita; os módulos `rede`, `estatística`, `cripto`, `brasil`, `dados`, `imagens` e `gráfico`, cujas figuras saem no editor web pelo mesmo caminho dos desenhos; os pacotes; e a tradução para Python e JavaScript.

A fase 5 levou o Gandr para fora do terminal do aluno: `gandr compilar` gera um executável autocontido (o runtime com o bytecode serializado anexado) e, com `--para c`, C legível para um subconjunto da linguagem; blocos `externo` chamam bibliotecas em C sem libffi, só com permissão; `gandr turmas servir` é a plataforma de turmas do próprio Gandr, com contas, atividades, notas e o painel do professor; `gandr similaridade` aponta respostas parecidas; há pacotes para mais seis editores, nove dialetos novos, uma máquina virtual de 1,2 a 3,7 vezes mais rápida nos programas de [`benchmarks/`](benchmarks/RESULTADOS.md), o livro-texto em [`docs/livro`](docs/livro/LEIA-ME.md), 120 exercícios em [`exercicios/`](exercicios/LEIA-ME.md) e o pacote [`web`](pacotes/web/LEIA-ME.md). Hoje a suíte tem 702 programas de conformidade (639 em Gandr e 63 nos dialetos), `cargo test --workspace` roda 618 testes em Rust (a suíte de conformidade inteira conta como um deles, e o livro roda os seus 319 exemplos num só teste), o editor web passa nas suas 453 verificações e roda 609 programas de conformidade pelo `.wasm`, o `gandr-script.js` passa nas suas 26, e o catálogo tem 189 códigos.

</details>

<details>
<summary><b>Onde a implementação ainda difere da especificação</b></summary>

- Parâmetros sem tipo são aceitos como `qualquer` nos níveis de Algoritmos; a partir de `poo` o tipo passa a ser obrigatório, como a especificação manda.
- Métodos de classe não podem ser `@memorizar`, porque o resultado pode depender do estado do objeto; o decorador vale para funções.
- No editor web, `importar` funciona entre os arquivos do projeto aberto, mas o módulo `arquivos` não lê o disco no navegador.
- Os módulos `estruturas` e `algoritmos` já existem, com um curso de exemplo em [`exemplos/estruturas`](exemplos/estruturas), e as estruturas se desenham com `desenhar` (`@visualizar`). No rastro do passo a passo valem só os destaques de `destacar`, porque o rastro não roda o método `destaques()`.
- A compilação nativa do `gandr executar` cobre inteiros, reais, lógicos, variáveis locais e globais desses tipos, leitura e gravação por posição em vetores desses tipos dentro dos laços, aritmética, comparações, `se`, `enquanto`, `para`, chamadas entre funções do usuário sem capturas, métodos e leituras de campo de objetos (com a classe conferida a cada leitura) e as funções passadas a `mapear`, `filtrar` e `reduzir`. Textos, o resto dos vetores, dicionários, fechamentos com capturas, o resto da biblioteca e `escreva` ficam no interpretador: um laço que usa um deles sai do código nativo nesse ponto e volta ao interpretador. Com o observador ligado (rastreio, depurador, linha do tempo, teste de mesa), limite de passos ou de tempo, tudo roda no interpretador. `tarefa` e `paralelo para cada` usam todos os núcleos no `gandr` do terminal e no app de computador; no editor web, no depurador, no modo prova e com limites, rodam num núcleo só, com a mesma saída. O editor web (WASM) e o executável de `gandr compilar` ainda usam só o interpretador, e o back-end C cobre só um subconjunto (tipos básicos, controle de fluxo, funções, vetores e textos).
- A plataforma de turmas ainda não manda e-mail (os links de convite e de senha saem na tela ou no terminal do servidor) nem faz cópia de segurança sozinha; isso entra na fase 5 dela, em [`docs/turmas.md`](docs/turmas.md).
- O plugin da JetBrains não foi compilado aqui (precisa do Gradle e do SDK da plataforma), e nenhum pacote de editor foi publicado; os comandos de publicação estão em [`editores/LEIA-ME.md`](editores/LEIA-ME.md).
- O registro padrão de pacotes (um repositório GitHub de índice) ainda não foi criado: por enquanto valem registros locais (`GANDR_REGISTRO`), dependências de caminho e Git. Registros remotos são lidos com o `git` do sistema, e o editor web ainda não resolve pacotes.

</details>

## Documentação

- [Notas das versões](CHANGELOG.md): o que entrou em cada versão e o que muda para quem vem da anterior.
- [Especificação da linguagem](docs/especificacao.md): sintaxe, tipos, biblioteca, níveis, mensagens e o que cada fase entrega.
- [Gramática](gramatica/gandr.ebnf): a gramática formal completa, em EBNF (ISO 14977), gerada da gramática tree-sitter por `node editores/gerar-ebnf.js`.
- [Exemplos](exemplos): programas completos, executados pelos testes.
- [Testes e corretor](docs/testes-e-corretor.md): módulo `testes`, `gandr testar`, cobertura, formato de exercício e `gandr corrigir`.
- [Turmas](docs/turmas.md): a plataforma de turmas do Gandr, contas, atividades, notas e segurança.
- [Painel do professor](docs/painel-do-professor.md): a turma, onde ela trava, os exercícios e as provas.
- [Pacotes](docs/pacotes.md): `pacote.toml`, requisitos de versão, `pacote.trava`, comandos `gandr pacote` e o formato do registro.
- [Tradução para Python, JavaScript e Java](docs/traducao.md): o que é traduzido, diferenças de comportamento e exemplos lado a lado.
- [Compilação](docs/compilacao.md): executável autocontido, back-end C e blocos `externo`.
- [Dialetos](docs/dialetos.md): como o dialeto é escolhido e os nove dialetos da fase 5, cada um com a sua tabela de equivalência.
- [Desempenho](benchmarks/RESULTADOS.md): os programas de `benchmarks/`, antes e depois das otimizações da máquina virtual.
- [Livro-texto](docs/livro/LEIA-ME.md): Algoritmos 1 e 2, POO e Estruturas de Dados, com exercícios resolvidos e propostos.
- [Banco de exercícios](exercicios/LEIA-ME.md): 120 exercícios para o corretor, por disciplina e assunto.
- [Editor web](web/LEIA-ME.md): como montar o site, servir localmente e distribuir um exercício.
- [App de computador](desktop/LEIA-ME.md): o mesmo editor com o núcleo nativo, pastas do computador e os instaladores.
- [Editores](editores/LEIA-ME.md): VS Code, Neovim, Helix, Zed, JetBrains, Sublime Text e Emacs, com instalação e os comandos de publicação de cada pacote; [Linguist](docs/linguist.md): o que seria enviado para o GitHub reconhecer o Gandr.
- [Conformidade](conformidade): 702 programas com a saída e as mensagens esperadas, que funcionam como referência do comportamento da linguagem.
- `gandr explicar --todos`: o catálogo de erros, direto no terminal.

<details>
<summary><b>Como o projeto é organizado</b></summary>

```
gandr/
├─ crates/
│  ├─ gandr_diagnosticos/   códigos de erro, catálogo de explicações, saída no terminal e em JSON
│  ├─ gandr_sintaxe/        analisador léxico, parser com recuperação e árvore sintática
│  ├─ gandr_semantica/      nomes, tipos, níveis por disciplina e assinaturas da biblioteca
│  ├─ gandr_bytecode/       instruções da máquina virtual e o desmontador
│  ├─ gandr_compilador/     árvore verificada para bytecode
│  ├─ gandr_vm/             máquina virtual de pilha
│  ├─ gandr_padrao/         funções e métodos embutidos, módulos padrão e o módulo testes
│  ├─ gandr_dialetos/       tradução de VisuAlg, Portugol Studio, outra linguagem e mais nove dialetos
│  ├─ gandr_tradutores/     tradução do Gandr para Python, JavaScript e Java
│  ├─ gandr_formatador/     o formatador
│  ├─ gandr_diagramas/      diagramas de classes, fluxogramas e UML 2.5
│  ├─ gandr_pacotes/        manifesto, versões, resolução, trava, registro e tar.gz dos pacotes
│  ├─ gandr_cli/            o comando `gandr`: rastreio, testes, corretor, LSP e DAP
│  ├─ gandr_web/            o núcleo do editor: WebAssembly no navegador, nativo no app
│  └─ gandr_ponte/          o núcleo nativo por linhas JSON (testes de paridade com o WebAssembly)
├─ desktop/                 o app de computador (Tauri 2), com o próprio workspace
├─ web/                     o editor web (site estático; a interface fica em web/ui, montada com Vite)
├─ editores/                gramática tree-sitter e pacotes para VS Code, Neovim, Helix, Zed, JetBrains, Sublime Text e Emacs
├─ terceiros/compat/       testes da outra linguagem e dos seus dialetos, com a licença MIT original
├─ conformidade/            programas com a saída e as mensagens esperadas
├─ exemplos/                programas de exemplo, testados
├─ gramatica/gandr.ebnf     gramática formal completa (EBNF)
├─ docs/especificacao.md    especificação completa da linguagem
└─ assets/                  logo e o script que a gera
```

Um programa passa por texto, tokens, árvore sintática, árvore verificada (com tipos e escopos resolvidos), bytecode e execução na máquina virtual. Cada etapa produz diagnósticos no mesmo formato, e a execução só começa quando não há erros. Como o projeto não usa bibliotecas externas, a compilação é rápida e o mesmo código roda no navegador via WebAssembly. Só o app de computador usa bibliotecas de terceiros (o Tauri, e para a ajuda da IA o reqwest e o keyring), e por isso fica num workspace à parte.

</details>

## Como contribuir

Sugestões, relatos de erro e exemplos de exercícios de sala de aula são bem-vindos nas [issues](https://github.com/gabrielandre-math/gandr/issues). Como a licença ainda não foi escolhida, abra uma issue para conversar antes de enviar uma mudança grande.

Para trabalhar no código:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

O CI roda esses três passos a cada envio, e uma mudança só entra com todos passando.

`cargo test` inclui a suíte de conformidade: cada programa em `conformidade/` tem um `.saida` com a saída esperada e, quando for o caso, um `.entrada` com o que o aluno digita e um `.erros` com as mensagens exatas que o Gandr deve mostrar. Uma mudança que piore uma mensagem de erro quebra o teste do mesmo jeito que uma mudança que quebre um cálculo. Todo recurso novo vem com seus programas de conformidade, e todo erro novo vem com um código e uma explicação no catálogo.

Para regenerar os arquivos esperados depois de uma mudança intencional nas mensagens:

```sh
GANDR_ATUALIZAR=1 cargo test -p gandr_cli --test conformidade
```

Mensagens, comentários e documentação são escritos em português do Brasil.

## Relação com a outra linguagem

A [outra linguagem](https://github.com/gabrielandre-math/gandr) mostrou que existe espaço para uma linguagem de programação em português levada a sério, e o Gandr se propõe a cobrir tudo o que ela oferece. A análise que orientou a especificação comparou os dois recurso por recurso.

O Gandr é uma implementação nova, em Rust, com outra arquitetura: verificação de tipos antes da execução e máquina virtual de bytecode, em vez de interpretação da árvore. O código do Gandr foi escrito do zero. A única coisa aproveitada da outra linguagem são programas de teste (dos dialetos VisuAlg e Portugol Studio e uma amostra dos testes do interpretador da própria outra linguagem), usados para conferir os tradutores: eles ficam em [`terceiros/compat`](terceiros/compat) com a licença MIT original e o aviso de direitos autorais da outros autores, registrados em [`NOTICE`](NOTICE).

## Licença

A definir. Até a licença ser escolhida, todos os direitos são reservados ao autor.

A logo foi desenhada para o projeto e é gerada por [`assets/fonte/gerar_logo.py`](assets/fonte/gerar_logo.py). O nome usa a fonte Onest, distribuída sob a SIL Open Font License.

---

<p align="center">Feito por <a href="https://github.com/gabrielandre-math">Gabriel André</a>.</p>
