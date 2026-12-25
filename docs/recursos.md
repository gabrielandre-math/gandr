# Recursos do Gandr

A lista completa do que a versão atual faz. O [README](../README.md) tem o resumo.

## Linguagem

- **Mensagens de erro com código, trecho, explicação e sugestão.** Cada erro tem um código fixo (`E2001`, `E3007`...) e `gandr explicar E2001` mostra a explicação longa, com exemplo do erro e da correção. São 212 códigos catalogados, entre erros, avisos e dicas.
- **Níveis por disciplina.** Um arquivo com `#nivel algoritmos1` não aceita recursão, dicionários nem funções anônimas, e a mensagem diz em que disciplina cada um aparece.
- **Tipos com inferência local.** O aluno pode omitir os tipos no começo (`var x = 3`), e o compilador ainda encontra `"Idade: " + idade` antes de rodar. Há apelidos de tipo (`tipo Matriz = real[][]`), o tipo `nunca` para funções que não voltam e o literal de regex `r/[0-9]+/i`.
- **Todos os erros de uma vez.** O parser se recupera de erros de sintaxe, e o verificador mostra todos os problemas do programa numa só execução.
- **Erros de execução com linha e pilha de chamadas**, com dicas como "a última posição é 2, porque a contagem começa em 0".
- **Aviso de estouro de inteiros.** Estouro, divisão por zero e recursão infinita param o programa com uma mensagem que explica o erro.
- **Números exatos.** `inteiroGrande` (literal `10g`, sem limite de tamanho; `longo` é apelido) e `decimal` (28 dígitos, para dinheiro: `0.1 + 0.2` dá exatamente `0.3`), que aceitam inteiros mas precisam de conversão para serem usados com `real`.
- **Tipos com tamanho de C#.** `int`, `long`, `short`, `byte`, `sbyte`, `ushort`, `uint`, `float` e `double` são apelidos de `inteiro` e `real` que conferem a faixa: `var cor: byte = 300;` não compila (E2105, como o CS0031 do C#), e um `byte` que passa de 255 ao rodar para o programa (E3026) mostrando o número que o C# guardaria.
- **Números no formato brasileiro.** `leia.real()` aceita `3,5` e `3.5`, e `formatar(x, casas: 2)` escreve `8,00`.
- **Controle de fluxo.** `se` como valor, `escolha`, `enquanto`, `fazer ... enquanto`, `repita ... ate`, `para de ... ate ... passo`, `para cada`, `para` no estilo C, rótulos, `sustar` e `continua`, intervalos com passo (`10..1 passo -1`) e laços como valor (`sustar valor` com `senao`).
- **Coleções.** Vetores, matrizes, dicionários, tuplas e intervalos, com fatias (`v[i:j:k]`), compreensões (`[x * x para cada x em v se x > 0]`), desestruturação de tupla, vetor (`var [a, ...resto] = v`) e registro (`var {nome} = p`) e atribuição múltipla.
- **Funções** com parâmetros padrão, nomeados e variádicos (`...valores: real[]`), funções anônimas, fechamentos e recursão.
- **Máquina virtual de bytecode** sem dependências externas, com superinstruções e caches inline que não mudam a contagem de passos, e **compilação nativa** das partes que mais rodam: no `gandr executar`, as funções numéricas chamadas muitas vezes e os laços que dão muitas voltas viram código de máquina (Cranelift) com os mesmos resultados, erros e contadores do interpretador. Um laço de 10 milhões de iterações roda em cerca de 25 ms, umas 35 vezes mais rápido que o Python 3.13 e o dobro da velocidade do Java 21, e o `fibonacci` recursivo dos benchmarks em 14 ms, contra 130 ms no Python e 44 ms no Java (build de release, Linux x86-64, o Java contando subir a JVM). Por dentro, a máquina usa registradores nos laços numéricos e valores de 16 bytes; nos 11 programas de [`benchmarks/`](../benchmarks/RESULTADOS.md) o Gandr termina antes do Python e do Java; `--sem-nativo` roda tudo no interpretador e `gandr medir-desempenho` mede os programas de [`benchmarks/`](../benchmarks/RESULTADOS.md).
- **Todos os núcleos do processador:** `var t = tarefa calcular(v)` roda a função em outro núcleo e `aguardar t` devolve o resultado; `paralelo para cada x em v { ... }` divide as voltas entre os núcleos. Cada núcleo trabalha com cópias, a saída sai na ordem do laço comum e o compilador recusa o corpo que grava fora dele. Num processador de 4 núcleos, os programas de [`benchmarks/_paralelo/`](../benchmarks/RESULTADOS.md) rodam 2,6 a 2,8 vezes mais rápido que num só (especificação, seção 6.1).
- **Saída em JSON.** `gandr verificar --json` escreve os diagnósticos em JSON para editores e corretores automáticos.

## Orientação a objetos, no nível `poo`

- **Classes** com `novo`, construtores, `isto`, campos com valor inicial, membros `estático`, visibilidade `público`, `privado` e `protegido`, e propriedades com `obter` e `definir`.
- **Herança** simples com `herda`, `super.construtor(...)` e `super.metodo(...)`, classes e métodos `abstrato` e `final`, e `@sobrescreve` obrigatório ao redefinir um método.
- **Interfaces** com métodos padrão, várias por classe e herança entre elas; o conflito entre dois métodos padrão com o mesmo nome é apontado e a classe decide.
- **Mesclas** (`mescla`) para reaproveitar comportamento sem herança, e **extensões** (`extensao texto { ... }`) para acrescentar métodos a tipos que já existem.
- **Genéricos** em classes, interfaces e funções, com restrições (`<T: Comparavel<T>>`) e inferência dos argumentos de tipo.
- **Polimorfismo** com teste de tipo (`x é Gato`) que estreita a variável, e uma dica quando o método só existe numa classe filha.
- **Operadores redefiníveis** (`+ - * / \ % ** == <`, `[]`, `[]=` e `chamar`), `paraTexto()` para a exibição e `Comparavel<T>` para ordenar.
- **Iteradores**: uma classe que implementa `Iteravel<T>` ou `Iterador<T>` funciona em `para x em objeto`.
- **Registros** imutáveis com `.com(...)`, **enumerações** com dados e métodos, e `escolha` com casamento de padrões (guardas, alternativas, intervalos, tipos, tuplas, vetores com `...resto`, campos por nome, padrões aninhados) que avisa quando falta um caso.
- **Opcionais** (`T?`) com `?.`, `??` e `!`, e estreitamento depois de `se x != nulo`.
- **Exceções** com `tente`, `pegue` por tipo, `senao`, `finalmente` e `falhar`, a hierarquia `Erro`, `ErroDeValor`, `ErroDeIndice` e outras com `mensagem`, `causa` e `pilha`, erros próprios por herança, e `tendo objeto como x { }`, que sempre chama `finalizar()`.
- **Módulos**: `exportar`, `importar { a, b como c } de "arquivo"`, `importar tudo como m de "arquivo"`, reexportação com `exportar { x como y } de m`, declaração `módulo nome` e importação dinâmica `importar("nome")` no nível completo, com aviso de importação circular e de nome não exportado; biblioteca padrão com `matematica`, `aleatorio`, `tempo`, `arquivos`, `sistema`, `formatos` (JSON, CSV, YAML e TOML), `estatistica` (descritiva, correlação, regressão e distribuições), `rede` (cliente HTTP, TCP e servidor HTTP didático), `cripto` (hashes, HMAC, AES e cifras didáticas) e `brasil` (CPF, CNPJ alfanumérico, CEP, telefone, placas, boleto, extenso, estados, feriados e dias úteis), expressões regulares com motor próprio (`regex("padrão", "opções")` ou o literal `r/padrao/opcoes`) e textos medidos por grafemas.
- **Dados, imagens e gráficos**: `dados` (tabela no estilo pandas, com CSV e JSON, filtros, ordenação, agrupamentos, junções, ausentes, `descrever` e tabela dinâmica), `imagens` (pixels e cores, Netpbm e PNG lidos e gravados com deflate próprio, filtros, convolução e desenho) e `grafico` (tartaruga, tela 2D e gráficos de barras, linhas, dispersão, pizza e histograma), em SVG, PNG ou texto no terminal; no editor web, `mostrar()` desenha a figura na saída.
- **Decoradores** `@obsoleto`, `@memorizar`, `@pura` (o verificador recusa efeitos colaterais), `@complexidade("O(n)")` (mostrada na `ajuda`), `@limiteTempo("2s")` (vale no `gandr testar`) e anotações próprias, e **reflexão** com `refletir(objeto)`, que mostra classe, mãe, campos, métodos e decoradores.

A pasta [`exemplos/poo`](../exemplos/poo) tem projetos completos (biblioteca, banco, zoológico e uma escola dividida em módulos), oito padrões de projeto (estratégia, observador, fábrica, decorador, singleton, adaptador, comando e método template) e um exemplo para cada princípio SOLID.

## Ensino: memória, complexidade, diagramas, editores

- **Execução passo a passo com a memória.** `gandr executar --passo-a-passo` mostra, a cada linha, a pilha com as variáveis, as globais e os objetos do montão com setas, e permite avançar e voltar. `gandr rastrear` escreve a explicação de cada passo em texto ("linha 5: a variável `i` passou de 2 para 3"), ou o rastro inteiro em JSON para editores. Dentro do programa, `memoria()` escreve o estado atual e `pausar()` é um ponto de parada.
- **Medição de complexidade.** `medir { ... }` devolve comparações, trocas, atribuições, acessos, chamadas, alocações, passos e tempo do bloco; `contar operações(n) para n em [100, 1000, 10000] { ... }` escreve a tabela, um gráfico em texto e a ordem de crescimento estimada; `complexidade(f)` devolve só a estimativa.
- **Diagramas a partir do código.** `gandr diagrama classes`, `fluxo` e `chamadas` geram diagrama de classes, fluxograma e árvore de recursão em Mermaid, SVG e, conforme o diagrama, PlantUML ou texto. Os 14 diagramas da UML 2.5 saem do código (classes, pacotes, componentes, estrutura composta, implantação, perfil, casos de uso, atividade, visão geral da interação) ou de uma execução (objetos, máquina de estados, sequência, comunicação, tempo), em SVG e JSON: `gandr diagrama sequencia banco.gandr sacar` desenha cada chamada de um saque, até a exceção. A aba Diagramas da IDE gera e edita os mesmos diagramas, com peças, ligações, inspetor e desfazer, e guarda cada um no projeto ([`docs/livro/23-diagramas.md`](livro/23-diagramas.md)).
- **Testes.** O módulo `testes` tem `teste`, `grupo`, ganchos, testes parametrizados e afirmações com a diferença destacada ("na posição 2: esperava 5, veio 3"). `gandr testar` roda os arquivos `*.teste.gandr`, mede a cobertura de linhas, funções e ramos (LCOV) e gera TAP, JUnit e JSON.
- **Corretor automático.** O professor descreve o exercício num `exercicio.toml` (enunciado, nível, código inicial, testes públicos e ocultos, pesos, funções proibidas) e `gandr corrigir exercicio.toml respostas/` corrige a turma inteira numa caixa de areia, com limite de tempo e de memória por teste e sem acesso a arquivos ou rede: nota de 0 a 10, `notas.csv`, um relatório por aluno e saída JUnit ou TAP. O exercício pode ter rubrica com critérios e pesos e rodar em modo prova (nível travado, módulos permitidos, registro com horário e SHA-256 de cada entrega), e `gandr similaridade` (ou `--similaridade` no corretor) lista os pares de respostas parecidas por tokens normalizados, winnowing (como o MOSS) e estrutura da árvore sintática, resistentes a renomear variáveis, mudar a ordem das funções e trocar `para` por `enquanto`, com um relatório HTML que mostra os trechos coincidentes lado a lado, como indício para a revisão humana. As 40 respostas de demonstração em [`exemplos/exercicios/soma`](../exemplos/exercicios/soma) são corrigidas em poucos milissegundos.
- **Editor no navegador.** O Gandr inteiro compila para WebAssembly e roda num site estático, sem servidor: editor (CodeMirror 6, com a interface em TypeScript e React em `web/ui`) com realce, dobra de blocos, completar e erros na linha enquanto se digita, paleta de comandos (Ctrl/Cmd+K), painéis redimensionáveis, execução num Web Worker (o botão Parar interrompe um laço infinito), painel de memória com linha do tempo, diagramas (classes, fluxograma, árvore de chamadas e o editor dos 14 diagramas da UML 2.5), exercícios com testes públicos e entrega da resposta num arquivo pronto para o corretor. Projetos com vários arquivos em abas (guardados no navegador, exportáveis como `.zip` ou `.json`), compartilhamento por link com o código comprimido na URL, exemplos por nível, aba Testes para os `*.teste.gandr`, terminal interativo, `leia` que pergunta na própria saída e preferências guardadas. A ajuda da IA, opcional e desligada por padrão, explica o erro, o trecho selecionado ou dá uma dica sem a resposta, no nível que o aluno escolhe (pistas, médio ou completo), com o Ollama local ou a chave do próprio aluno (Anthropic e os serviços compatíveis com a API da OpenAI), e não aparece no modo prova. Veja [`web/LEIA-ME.md`](../web/LEIA-ME.md).
- **Servidor de linguagem e depurador.** `gandr lsp` e `gandr dap` atendem VS Code, Neovim, Helix, Zed, as IDEs da JetBrains, Sublime Text, Emacs e outros editores: diagnósticos, informações ao passar o mouse, ir para a definição, renomear, autocompletar, formatação, pontos de parada com condição, pilha e variáveis. Os pacotes de cada editor ficam em [`editores/`](../editores/LEIA-ME.md) (extensão do VS Code, plugins do Neovim e da JetBrains, extensão do Zed, configuração do Helix, pacote do Sublime Text e `gandr-mode` do Emacs), com a gramática tree-sitter em [`editores/tree-sitter-gandr`](../editores/tree-sitter-gandr); nenhum foi publicado ainda.
- **Proteção contra travamentos.** Estruturas com ciclo não derrubam `escreva`, `==`, `clonar` nem o visualizador; os objetos ficam num montão, com um coletor de lixo que remove o que o programa não usa mais, inclusive ciclos (`coletarCiclos()` força uma coleta); limites de memória e de tempo param o programa com um código de erro, a recursão muito funda não derruba o Gandr e um defeito interno aparece como E3099, em português.
- **Formatador.** `gandr formatar` deixa o código no estilo único da linguagem (`--verificar` para o CI).
- **Ajuda e dicas.** `ajuda("vetor.ordenar")` ou `gandr ajuda texto.dividir` explicam palavras-chave, tipos, funções, métodos, módulos e as classes do próprio programa. Dicas pedagógicas (`D0002` a `D0011`) apontam troca sem variável auxiliar, laço que não muda a condição, recursão sem caso base e outros vícios comuns, sem impedir a execução; `#dicas desligar D0003` desliga uma delas.
- **Dialetos.** Programas de VisuAlg (`.alg`), Portugol Studio (`.por`), outra linguagem (`.compat`, `.egua`), Pituguês (`.pitu`), Potigol (`.poti`), Calango (`.calango`), Mapler (`.mapler`), Portugol IPT (`.ipt`), BIRL (`.birl`), Prisma (`.prisma`), Tenda (`.tenda`) e Guarani (`.guarani`) rodam direto com `gandr programa.alg` e herdam as mensagens, o depurador, o visualizador e o corretor; `gandr traduzir` converte o arquivo para Gandr, e `--de <dialeto>` ou a diretiva `#dialeto nome` escolhem o dialeto de um arquivo com outra extensão. Veja [`docs/dialetos.md`](dialetos.md).

## Estruturas de Dados, pacotes e tradução

- **Módulos `estruturas` e `algoritmos`.** A partir de `#nivel estruturas`, `importar { Pilha, Fila } de estruturas` traz pilhas, filas, listas ligadas, heaps, árvores (de busca, AVL, rubro-negra, B), trie, tabelas hash, grafos e união-busca, e `importar tudo como alg de algoritmos` traz ordenações, buscas, BFS, DFS, caminhos mínimos, árvores geradoras, programação dinâmica e backtracking. Os dois são escritos em Gandr legível (`gandr fonte estruturas.Pilha`), com `@complexidade` em cada operação; `medir` conta o trabalho deles como o do código do aluno, e `alg.mostrarPassos(verdadeiro)` desenha cada passo. O curso em [`exemplos/estruturas`](../exemplos/estruturas) tem doze aulas.
- **Desenhos das estruturas.** Uma classe marcada com `@visualizar(como: "lista")` (ou pilha, fila, deque, lista dupla, árvore, heap, tabela hash, grafo, união-busca, matriz) aparece desenhada: `desenhar(valor)` escreve caixas e setas em texto, `desenhar(valor, formato: "svg")` devolve o SVG, `destacar(v, "atual", no)` e o método `destaques()` pintam elementos, e os desenhos entram em `memoria()`, no passo a passo, no rastro JSON, no depurador e no painel Memória do editor web. Vetores, matrizes e dicionários também se desenham, e listas circulares não travam o desenho.
- **Pacotes.** O `pacote.toml` declara as dependências (versões semânticas, pastas ou repositórios Git), `gandr pacote instalar` resolve as versões com retrocesso e grava a `pacote.trava` com a soma SHA-256 de cada pacote, e o programa usa `importar { x } de "pacote"`. O registro é uma pasta ou um repositório Git de índice; publicar num registro remoto só prepara os arquivos do pedido de junção. Veja [`docs/pacotes.md`](pacotes.md).
- **Tradução para Python, JavaScript e Java.** `gandr traduzir programa.gandr --para python` (ou `javascript`, ou `java`) gera código equivalente, com um módulo de apoio que tem a biblioteca do Gandr com os mesmos nomes; 341 dos 342 programas de conformidade traduzidos dão a mesma saída em Python e em JavaScript. No Java o código sai com tipos, classes, `record` e `enum`, e leva junto os módulos `estruturas` e `algoritmos`; 433 dos 434 programas traduzidos dão a mesma saída com `javac` e `java`. O editor web mostra a tradução em Ver em Python, JavaScript ou Java.

## Para a turma: compilação, turmas, livro e mais editores

- **Executável, C e bibliotecas nativas.** `gandr compilar programa.gandr` gera um executável autocontido (o runtime com o bytecode anexado), também para outro sistema com `--runtime`; `--para c` traduz um subconjunto (tipos básicos, controle de fluxo, funções, vetores, textos, classes com herança e interfaces) para C legível, com uma função de C por função ou método do Gandr e uma `struct` por classe; e blocos `externo "m" { funcao cos(x: real): real }` chamam a libc, a libm ou uma biblioteca sua sem libffi, só com permissão (`--permitir-ffi`). Guia em [`docs/compilacao.md`](compilacao.md).
- **Turmas do próprio Gandr.** O professor pega um pacote pronto, abre com dois cliques e passa aos alunos o endereço que aparece na janela, sem instalar Rust nem Node (`gandr turmas iniciar`). `gandr turmas servir --config turmas.toml` abre a plataforma de turmas: professor e alunos entram com e-mail e senha (Argon2id, sessão em cookie `HttpOnly`, convites por link), com os dados num SQLite no servidor da faculdade. `gandr turmas professor` cria a primeira conta. O professor cria turmas, passa um código de 6 letras ou importa o CSV da secretaria e publica atividades: um exercício com prazo, nota máxima, limite de tentativas e desconto para entrega atrasada, ou uma prova com janela de horário. O aluno abre a atividade no editor web, clica em Entregar e o corretor dá a nota na hora, pelos testes ocultos. O painel da turma mostra as notas de cada aluno, os exercícios em que a turma tem mais dificuldade, dicas para esses alunos, exercícios novos conferidos pelo corretor e provas com relatório de respostas parecidas ([`docs/painel-do-professor.md`](painel-do-professor.md)). Guia em [`docs/turmas.md`](turmas.md).
- **Gandr em páginas HTML.** Com o [`gandr-script.js`](../web/gandr-script.js), um `<script type="text/gandr">` numa página HTML roda no navegador e mostra a saída no lugar, com entrada, botão Executar e erros didáticos ([exemplo](../web/exemplos/script.html)).
- **Livro-texto e banco de exercícios.** [`docs/livro`](livro/LEIA-ME.md) é um livro em português para as quatro disciplinas (Algoritmos 1 e 2, POO e Estruturas de Dados), com 29 capítulos e 8 apêndices; cada exemplo do livro roda nos testes, e `gandr livro` mostra e busca os capítulos no terminal. [`exercicios/`](../exercicios/LEIA-ME.md) tem 120 exercícios no formato do corretor, cada um com gabarito e respostas erradas típicas, conferidos pelos testes a cada mudança.
- **Framework web.** O pacote [`pacotes/web`](../pacotes/web/LEIA-ME.md), escrito em Gandr sobre `rede.servirHttp`, tem rotas com parâmetros, respostas em texto, HTML e JSON, modelos de página, arquivos estáticos, intermediários, formulários e sessões; [`exemplos/web`](../exemplos/web) é uma lista de tarefas completa.
- **Mais editores e dialetos.** Além do VS Code, há pacotes para Neovim, Helix, Zed, as IDEs da JetBrains, Sublime Text e Emacs, com a gramática tree-sitter completa ([`editores/`](../editores/LEIA-ME.md)); e nove dialetos novos (Pituguês, Potigol, Calango, Mapler, Portugol IPT, BIRL, Prisma, Tenda e Guarani) rodam e se traduzem para Gandr.
- **Desempenho da máquina virtual.** Superinstruções num código rápido derivado do bytecode e caches inline de campos e métodos deixam os programas de [`benchmarks/`](../benchmarks/RESULTADOS.md) de 1,2 a 3,7 vezes mais rápidos, com a mesma saída e a mesma contagem de passos; o executável de `gandr compilar` usa o mesmo caminho. Depois vieram a máquina de registradores e os valores de 16 bytes ([Desempenho](../README.md#desempenho)).

## Mais exemplos

### Funções, recursão e tuplas

```gandr
#nivel algoritmos2

funcao fib(n: inteiro): inteiro {
    se n < 2 { retorna n; }
    retorna fib(n - 1) + fib(n - 2);
}

funcao dividir(a: inteiro, b: inteiro): (inteiro, inteiro) {
    retorna (a / b, a % b);
}

var (quociente, resto) = dividir(17, 5);
escreva(fib(20), quociente, resto);
// 6765 3 2
```

### Dicionários e funções de ordem superior

```gandr
#nivel algoritmos2

var frase = "o tempo perguntou ao tempo quanto tempo o tempo tem";
var contagem: dicionario<texto, inteiro> = {:};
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

### Mensagens de erro

O compilador verifica o programa inteiro antes de executar:

```
erro[E2001]: o operador `+` não funciona entre texto e inteiro
 --> idade.gandr:2:9
  |
2 | escreva("Ano que vem: " + idade + 1);
  |         ^^^^^^^^^^^^^^^   ----- isto é inteiro
  |         |
  |         isto é texto
  |
  = sugestão: para juntar texto com outro valor, use interpolação: "total: ${x}", ou texto(x)
  = saiba mais: gandr explicar E2001

1 erro encontrado; o programa não foi executado.
```

O Gandr sugere o nome certo quando você digita errado, e também reconhece palavras de outras linguagens:

```
erro[E2101]: `média` não foi definido
  |
2 | escreva(média(notas));
  |         ^^^^^ nome desconhecido
  |
  = explicação: `média` existe, mas é um método de vetor, série e agrupamento: ele vem depois do valor e de um ponto
  = sugestão: escreva o valor antes do ponto, por exemplo `notas.média()`
```

Erros de execução mostram a linha e as funções que foram chamadas até ali:

```
erro[E3007]: posição 3 fora dos limites: o vetor tem 3 elementos (posições 0 a 2)
 --> ultimo.gandr:2:13
  |
2 |     retorna v[tamanho(v)];
  |             ^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = pilha de chamadas (a mais recente primeiro):
      em ultimo (ultimo.gandr:2:13)
      em principal (ultimo.gandr:4:9)
  = sugestão: a última posição é 2, porque a contagem começa em 0
  = saiba mais: gandr explicar E3007
```

Há também avisos didáticos: variável declarada e nunca usada, nome que esconde outro, código que nunca será alcançado e um `para i de 5 ate 1` que nunca executa, com a dica de usar `passo -1`. Um `se x = 5` vira erro com a sugestão de usar `==`.

## O que cada fase entregou

A fase 1 atingiu o critério de pronto do plano: os programas de conformidade passam, inclusive os que comparam as mensagens de erro, e o laço de 10^7 iterações roda em 0,53 s. A árvore sintática concreta, que tinha ficado pendente, já existe: guarda o texto inteiro, com espaços e comentários, e é dela que o formatador tira os comentários e o servidor de linguagem tira as dobras e a seleção por intervalo (`gandr cst programa.gandr` mostra a árvore).

A fase 2 trouxe a orientação a objetos inteira, que antes estava dividida com a fase 4: genéricos, mesclas, extensões, sobrecarga de operadores e reflexão já fazem parte do nível `poo`. São 348 programas de conformidade, cada um com a saída ou as mensagens de erro exatas. Os binários prontos são gerados pelo fluxo de lançamento quando uma versão recebe uma etiqueta `v*`.

A fase 3 trouxe as ferramentas de ensino e os editores; ao fim dela a suíte tinha 517 programas de conformidade e 373 testes em Rust. O critério de pronto do plano é um professor criar um exercício, distribuí-lo pelo editor web e corrigir 40 respostas com um comando: o exemplo em [`exemplos/exercicios/soma`](../exemplos/exercicios/soma) faz exatamente isso, e o guia [`docs/testes-e-corretor.md`](testes-e-corretor.md) mostra o caminho.

A fase 4 trouxe a disciplina de Estruturas de Dados: os módulos `estruturas` e `algoritmos`, escritos em Gandr e com um curso de doze aulas em [`exemplos/estruturas`](../exemplos/estruturas); os desenhos das estruturas, que aparecem no terminal, no passo a passo e no editor web, e o passo a passo dos algoritmos (`algoritmos.mostrarPassos(verdadeiro)`) desenha cada troca ou visita; os módulos `rede`, `estatistica`, `cripto`, `brasil`, `dados`, `imagens` e `grafico`, cujas figuras saem no editor web pelo mesmo caminho dos desenhos; os pacotes; e a tradução para Python e JavaScript.

A fase 5 trouxe a compilação, as turmas e o livro: `gandr compilar` gera um executável autocontido (o runtime com o bytecode serializado anexado) e, com `--para c`, C legível para um subconjunto da linguagem; blocos `externo` chamam bibliotecas em C sem libffi, só com permissão; `gandr turmas servir` é a plataforma de turmas do próprio Gandr, com contas, atividades, notas e o painel do professor; `gandr similaridade` aponta respostas parecidas; há pacotes para mais seis editores, nove dialetos novos, uma máquina virtual de 1,2 a 3,7 vezes mais rápida nos programas de [`benchmarks/`](../benchmarks/RESULTADOS.md), o livro-texto em [`docs/livro`](livro/LEIA-ME.md), 120 exercícios em [`exercicios/`](../exercicios/LEIA-ME.md) e o pacote [`web`](../pacotes/web/LEIA-ME.md). Hoje a suíte tem 773 programas de conformidade, em Gandr e nos dialetos; o livro roda os seus 355 exemplos a cada mudança, e o editor web roda a mesma conformidade pelo `.wasm`. Os números desta página, do README e do site são contados por um teste (`crates/gandr_cli/tests/numeros.rs`), que falha quando um deles fica desatualizado.

## Onde a implementação ainda difere da especificação

- Parâmetros sem tipo são aceitos como `qualquer` nos níveis de Algoritmos; a partir de `poo` o tipo passa a ser obrigatório, como a especificação manda.
- Métodos de classe não podem ser `@memorizar`, porque o resultado pode depender do estado do objeto; o decorador vale para funções.
- No editor web, `importar` funciona entre os arquivos do projeto aberto, e o módulo `arquivos` lê e grava os arquivos do projeto (não o disco do computador).
- Os módulos `estruturas` e `algoritmos` já existem, com um curso de exemplo em [`exemplos/estruturas`](../exemplos/estruturas), e as estruturas se desenham com `desenhar` (`@visualizar`). No rastro do passo a passo valem só os destaques de `destacar`, porque o rastro não roda o método `destaques()`.
- A compilação nativa do `gandr executar` cobre inteiros, reais, lógicos, variáveis locais e globais desses tipos, leitura e gravação por posição em vetores desses tipos dentro dos laços, aritmética, comparações, `se`, `enquanto`, `para`, chamadas entre funções do usuário sem capturas, métodos, leitura e gravação de campos de objetos (com a classe conferida a cada acesso), `para cada` sobre vetores e as funções passadas a `mapear`, `filtrar` e `reduzir`. Textos, o resto dos vetores, dicionários, fechamentos com capturas, o resto da biblioteca e `escreva` ficam no interpretador: um laço que usa um deles sai do código nativo nesse ponto e volta ao interpretador. Com o observador ligado (rastreio, depurador, linha do tempo, teste de mesa), limite de passos ou de tempo, tudo roda no interpretador. `tarefa` e `paralelo para cada` usam todos os núcleos no `gandr` do terminal e no app de computador; no editor web, no depurador, no modo prova e com limites, rodam num núcleo só, com a mesma saída. O editor web (WASM) e o executável de `gandr compilar` ainda usam só o interpretador, e o back-end C cobre só um subconjunto (tipos básicos, controle de fluxo, funções, vetores e textos).
- O pacote de turmas serve para a rede da sala e não cifra a conversa; na internet, o servidor precisa de HTTPS na frente ([`docs/turmas.md`](turmas.md)).
- O plugin da JetBrains não foi compilado aqui (precisa do Gradle e do SDK da plataforma), e nenhum pacote de editor foi publicado; os comandos de publicação estão em [`editores/LEIA-ME.md`](../editores/LEIA-ME.md).
- O registro padrão de pacotes (um repositório GitHub de índice) ainda não foi criado: por enquanto valem registros locais (`GANDR_REGISTRO`), dependências de caminho e Git. Registros remotos são lidos com o `git` do sistema, e o editor web ainda não resolve pacotes.
