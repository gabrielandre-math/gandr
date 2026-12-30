<p align="center">
  <a href="https://gabrielandre-math.github.io/gandr/"><picture><source media="(prefers-reduced-motion: reduce) and (max-width: 640px) and (prefers-color-scheme: dark)" srcset="assets/abertura/celular-escuro-parada.svg"><source media="(prefers-reduced-motion: reduce) and (max-width: 640px)" srcset="assets/abertura/celular-claro-parada.svg"><source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="assets/abertura/computador-escuro-parada.svg"><source media="(prefers-reduced-motion: reduce)" srcset="assets/abertura/computador-claro-parada.svg"><source media="(max-width: 640px) and (prefers-color-scheme: dark)" srcset="assets/abertura/celular-escuro.svg"><source media="(max-width: 640px)" srcset="assets/abertura/celular-claro.svg"><source media="(prefers-color-scheme: dark)" srcset="assets/abertura/computador-escuro.svg"><img src="assets/abertura/computador-claro.svg" alt="A logo do Gandr com os dez mascotes: Gomo, Astro, Degrau, Seta e Zero em cima das letras, o Broto no lugar do ponto, e Pasta, Pilha, Balão e Mais em volta. Cada um pula na sua vez, o Broto cai com força e as letras balançam" width="100%"></picture></a>
</p>

<p align="center">
  Uma linguagem de programação em português para aprender Algoritmos,<br>Orientação a Objetos e Estruturas de Dados.
</p>

<p align="center">
  <a href="https://gabrielandre-math.github.io/gandr/editor/"><b>Abrir o editor no navegador</b></a>
  &nbsp;&nbsp;&nbsp;<a href="https://gabrielandre-math.github.io/gandr/">Site</a>
  &nbsp;&nbsp;&nbsp;<a href="docs/livro/LEIA-ME.md">Livro</a>
  &nbsp;&nbsp;&nbsp;<a href="exercicios/LEIA-ME.md">Exercícios</a>
  &nbsp;&nbsp;&nbsp;<a href="#documentação">Documentação</a>
</p>

<br>

<p align="center">
  <a href="https://gabrielandre-math.github.io/gandr/editor/"><picture><source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="assets/telas/memoria-escuro.webp"><source media="(prefers-reduced-motion: reduce)" srcset="assets/telas/memoria-claro.webp"><source media="(prefers-color-scheme: dark)" srcset="assets/telas/editor-escuro.webp"><img src="assets/telas/editor-claro.webp" alt="Animação do editor do Gandr: um algoritmo é digitado e executado, a memória avança passo a passo, o diagrama de classes se monta a partir do código, uma ordenação acontece na tela inteira, a aba Big O mede essa ordenação e uma árvore binária é desenhada" width="100%"></picture></a>
</p>

O Gandr confere os tipos antes de rodar, explica cada erro e mostra a memória do programa linha por linha. A sintaxe é parecida com a de C# e Java, o que ajuda quem vai estudar essas linguagens depois. Foi escrito do zero em Rust, o código é aberto e usar é de graça.

## Começar

**No navegador.** Abra o [editor](https://gabrielandre-math.github.io/gandr/editor/) e aperte Executar. Não precisa instalar nem criar conta: o programa roda no próprio navegador, no computador ou no celular, e o projeto fica guardado nele. Depois da primeira visita, o editor abre também sem internet. O botão Exemplos tem programas prontos, o Exercícios corrige na hora, e o Aprender ensina a linguagem desde o começo.

<!-- Instalação: quando a 1.0 sair, troque o parágrafo abaixo e o bloco de comandos por este:
**No computador.** Baixe o instalador do seu sistema na [página de lançamentos](https://github.com/gabrielandre-math/gandr/releases). No Windows, avance até o fim e o editor abre pronto, sem senha de administrador. No Mac, siga o [passo a passo](docs/instalar-no-mac.md). O Gandr não coleta dados, e um programa que roda na 1.0 [roda em toda versão 1.x](docs/compatibilidade.md). Quem prefere compilar instala o Rust e roda `cargo install --path crates/gandr_cli` na pasta do repositório.
-->
**No computador.** Os instaladores da 1.0 para Windows, macOS e Linux ainda não saíram. Até lá, dá para instalar o [Rust](https://www.rust-lang.org/pt-BR/tools/install) e compilar o comando `gandr`:

```sh
git clone https://github.com/gabrielandre-math/gandr.git
cd gandr
cargo install --path crates/gandr_cli
gandr exemplos/ola.gandr
```

O mesmo editor também roda como [app de computador](desktop/LEIA-ME.md), e há extensões para [VS Code, Neovim, Helix, Zed, JetBrains, Sublime Text e Emacs](editores/LEIA-ME.md).

## Como é um programa

```gandr
#nivel algoritmos1

var n = leia.inteiro("Quantas notas? ");
var soma = 0.0;
para i de 1 ate n {
    var nota = leia.real("Nota ${i}: ");
    soma += nota;
}
escreva("Média: ${formatar(soma / n, casas: 1)}");
```

Se o aluno digitar um texto onde o programa pede um número, o Gandr avisa e pergunta de novo, sem encerrar o programa.

Os erros aparecem antes de o programa rodar, com o trecho marcado e a correção:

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

São 212 códigos de erro, aviso e dica, e `gandr explicar` mostra a explicação completa de cada um.

## O que dá para ver no editor

**Assistir.** O botão Assistir roda o seu programa devagar, em tela cheia: os valores entram na conta, as casas do vetor trocam de lugar e as chamadas de função esperam a resposta. Funciona com qualquer código que você escrever, e dá para pausar, voltar e mudar a velocidade.

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="assets/telas/assistir-escuro.webp"><img src="assets/telas/assistir-claro.webp" alt="O Assistir em tela cheia, no meio de uma ordenação: a conta 9 &gt; 4 dá Sim, a barra do 9 está em destaque e a frase embaixo diz que o laço continua" width="100%"></picture>
</p>

**Os mascotes.** São dez, e cada um saiu de um pedaço do código ou da tela: o Broto é uma vírgula, o Astro é um asterisco, o Zero é um zero, o Degrau é o recuo de um bloco. Você escolhe um e dá um nome a ele. Ele aparece quando o programa para com erro, quando você acerta um exercício e nas telas vazias, e dá para desligar nas Preferências.

No Assistir, o mascote também explica o programa e responde perguntas, em texto ou em voz alta. Para isso você conecta uma IA: uma chave de API, o Ollama no seu computador, ou a sua conta do ChatGPT ou do Claude, que precisa do app do Gandr aberto. Essa ajuda vem desligada e some durante a prova.

**Algoritmos.** O teste de mesa mostra o que mudou em cada linha, e no modo Conferir o aluno preenche a tabela. A aba Big O roda a função com entradas cada vez maiores, conta as operações e compara o resultado com a estimativa feita pelo código.

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="assets/telas/teste-de-mesa-escuro.webp"><img src="assets/telas/teste-de-mesa-claro.webp" alt="Teste de mesa do editor, com uma linha para cada mudança e a casa do vetor que mudou em destaque" width="410"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="assets/telas/big-o-escuro.webp"><img src="assets/telas/big-o-claro.webp" alt="Aba Big O do editor, com o gráfico de operações de uma ordenação: quadrática com a entrada aleatória ou invertida e linear com a entrada já ordenada" width="410"></picture>
</p>

**Orientação a Objetos e Estruturas de Dados.** O editor gera o diagrama de classes a partir do código, e também os outros 13 diagramas da UML 2.5. Pilhas, filas, listas, árvores e grafos são desenhados na tela com `desenhar(valor)`.

<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="assets/telas/diagrama-escuro.webp"><img src="assets/telas/diagrama-claro.webp" alt="Diagrama de classes gerado do código, com uma interface, uma classe abstrata, duas classes que herdam dela e uma agregação" width="410"></picture>
  <picture><source media="(prefers-color-scheme: dark)" srcset="assets/telas/arvore-escuro.webp"><img src="assets/telas/arvore-claro.webp" alt="Saída do editor com o desenho de uma árvore binária de busca de oito valores" width="410"></picture>
</p>

## Na sala de aula

O professor escreve o nível da disciplina no topo do arquivo. Se o aluno usar algo que ainda não foi ensinado, o compilador recusa e diz em que disciplina aquilo aparece:

| Nível | O que libera |
|---|---|
| `#nivel algoritmos1` | variáveis, operadores, `se`, `escolha`, laços, vetores e funções simples |
| `#nivel algoritmos2` | matrizes, dicionários, tuplas, recursão e funções anônimas |
| `#nivel poo` | classes, herança, interfaces, genéricos, exceções, registros e enumerações |
| `#nivel estruturas` | os módulos `estruturas` e `algoritmos`, escritos em Gandr, e os desenhos |

- **Livro-texto:** [29 capítulos](docs/livro/LEIA-ME.md), de Algoritmos 1 a Estruturas de Dados, com 355 exemplos testados.
- **Exercícios:** [123 exercícios](exercicios/LEIA-ME.md) por disciplina e assunto, prontos para o corretor.
- **Corretor:** [`gandr corrigir`](docs/testes-e-corretor.md) corrige as respostas da turma com um comando, e há modo prova e aviso de respostas parecidas.
- **Turmas:** na [plataforma de turmas](docs/turmas.md), o professor publica exercícios com prazo e provas, manda avisos e exporta as notas para Excel, CSV ou PDF. O aluno entrega pelo editor e recebe a nota na hora. O [painel do professor](docs/painel-do-professor.md) mostra em quais exercícios a turma tem mais dificuldade, e os dados ficam no computador que roda a plataforma, na escola ou na faculdade.

Quem já tem material em outra linguagem pode abrir programas de VisuAlg, Portugol Studio, outra linguagem e [mais nove](docs/dialetos.md). Quando a turma for para outra linguagem, o Gandr [traduz o programa](docs/traducao.md) para Python, JavaScript ou Java.

## Desempenho

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/graficos/desempenho-escuro.svg">
    <img src="assets/graficos/desempenho-claro.svg" alt="Tempo dos 11 programas de benchmarks no Python 3.13, no Java 21 e no Gandr, em milissegundos" width="880">
  </picture>
</p>

Os 11 programas de [`benchmarks/`](benchmarks) fazem a mesma coisa nas três linguagens, e o Gandr foi o mais rápido em todos. Medido em 22/12/2026 (dicionários em 23/12) num Linux x64 (Intel Xeon 2,1 GHz), menor tempo de 5 rodadas, contando abrir o programa (no Java, a JVM). Os números e como repetir a medição estão em [`benchmarks/RESULTADOS.md`](benchmarks/RESULTADOS.md).

## Documentação

- **Para aprender:** [livro-texto](docs/livro/LEIA-ME.md), [exemplos](exemplos) e [banco de exercícios](exercicios/LEIA-ME.md).
- **Para ensinar:** [testes e corretor](docs/testes-e-corretor.md), [turmas](docs/turmas.md) e [painel do professor](docs/painel-do-professor.md).
- **A linguagem:** [recursos](docs/recursos.md), [especificação](docs/especificacao.md), [gramática](gramatica/gandr.ebnf), [dialetos](docs/dialetos.md) e [tradução](docs/traducao.md).
- **As ferramentas:** [linha de comando](docs/linha-de-comando.md), [compilação](docs/compilacao.md), [pacotes](docs/pacotes.md), [editor web](web/LEIA-ME.md), [app de computador](desktop/LEIA-ME.md), [Assistir e mascotes em outra página](web/imersivo/LEIA-ME.md), [outros editores](editores/LEIA-ME.md) e [Linguist](docs/linguist.md).
- **O projeto:** [mudanças de cada versão](CHANGELOG.md), [compatibilidade entre versões](docs/compatibilidade.md), [o que cada fase entregou](docs/recursos.md#o-que-cada-fase-entregou) e [conformidade](conformidade), com 773 programas que fixam o comportamento da linguagem.

<details>
<summary><b>Comandos mais usados</b></summary>
<br>

| Comando | O que faz |
|---|---|
| `gandr programa.gandr` | roda o programa |
| `gandr verificar programa.gandr` | confere sem rodar |
| `gandr executar programa.gandr --passo-a-passo` | roda linha por linha, mostrando a memória |
| `gandr explicar E2001` | explica um código de erro |
| `gandr testar` | roda os testes `*.teste.gandr` |
| `gandr corrigir exercicio.toml respostas/` | corrige as respostas da turma |
| `gandr diagrama classes programa.gandr` | gera o diagrama de classes |
| `gandr traduzir programa.gandr --para java` | traduz para Java (ou Python, JavaScript) |
| `gandr compilar programa.gandr` | gera um executável |
| `gandr` | abre o modo interativo |

Todos os comandos estão em [`docs/linha-de-comando.md`](docs/linha-de-comando.md).

</details>

<details>
<summary><b>Comparação com VisuAlg, Portugol Studio e Python</b></summary>
<br>

| | Gandr | VisuAlg 3.0 | Portugol Studio | Python 3.13 |
|---|:---:|:---:|:---:|:---:|
| Palavras-chave e mensagens em português | sim | sim | sim | não |
| Depurador passo a passo | sim | sim | sim | sim (pdb) |
| Teste de mesa conferido pelo editor | sim | não | não | não |
| Classes e herança | sim | não | não | sim |
| Listas e dicionários | sim | só vetores e matrizes | só vetores e matrizes | sim |
| Testes automáticos | sim | não | não | sim |
| Diagramas UML do código | sim | não | não | não |
| Gera executável | sim | não | não | com ferramenta extra |
| Corretor de exercícios para a turma | sim | não | não | não |

</details>

<details>
<summary><b>Como o código é organizado</b></summary>
<br>

```
gandr/
├─ crates/
│  ├─ gandr_diagnosticos/   códigos de erro, catálogo de explicações, saída no terminal e em JSON
│  ├─ gandr_sintaxe/        analisador léxico, parser com recuperação e árvore sintática
│  ├─ gandr_semantica/      nomes, tipos, níveis por disciplina e assinaturas da biblioteca
│  ├─ gandr_bytecode/       instruções da máquina virtual e o desmontador
│  ├─ gandr_compilador/     árvore verificada para bytecode
│  ├─ gandr_vm/             máquina virtual
│  ├─ gandr_nativo/         código de máquina para as funções e os laços que rodam muitas vezes
│  ├─ gandr_padrao/         funções e métodos embutidos, módulos padrão e o módulo testes
│  ├─ gandr_padrao_gandr/   os módulos estruturas e algoritmos, escritos em Gandr
│  ├─ gandr_dialetos/       tradução de VisuAlg, Portugol Studio, outra linguagem e mais nove dialetos
│  ├─ gandr_tradutores/     tradução do Gandr para Python, JavaScript e Java
│  ├─ gandr_c/              tradução do Gandr para C, usada pelo gandr compilar --para c
│  ├─ gandr_formatador/     o formatador
│  ├─ gandr_diagramas/      diagramas de classes, fluxogramas e UML 2.5
│  ├─ gandr_pacotes/        manifesto, versões, resolução, trava, registro e tar.gz dos pacotes
│  ├─ gandr_turmas/         a plataforma de turmas: contas, atividades, notas e painel do professor
│  ├─ gandr_cli/            o comando `gandr`: rastreio, testes, corretor, LSP e DAP
│  ├─ gandr_web/            o núcleo do editor: WebAssembly no navegador, nativo no app
│  └─ gandr_ponte/          o núcleo nativo por linhas JSON (testes de paridade com o WebAssembly)
├─ desktop/                 o app de computador (Tauri 2), com o próprio workspace
├─ web/                     o editor web (site estático; a interface, o Assistir e os mascotes ficam em web/ui)
├─ site/proposta/           a página do Gandr na internet
├─ editores/                gramática tree-sitter e pacotes para VS Code, Neovim, Helix, Zed, JetBrains, Sublime Text e Emacs
├─ terceiros/compat/       testes da outra linguagem e dos seus dialetos, com a licença MIT original
├─ conformidade/            programas com a saída e as mensagens esperadas
├─ compatibilidade/         programas da 1.0 que precisam dar o mesmo resultado em toda versão 1.x
├─ exemplos/                programas de exemplo, testados
├─ gramatica/gandr.ebnf     gramática formal completa (EBNF)
├─ docs/especificacao.md    especificação completa da linguagem
└─ assets/                  logo, a abertura com os mascotes, as telas deste README e os scripts que geram tudo
```

Um programa passa por texto, tokens, árvore sintática, árvore verificada (com tipos e escopos resolvidos), bytecode e execução na máquina virtual. Cada etapa produz diagnósticos no mesmo formato, e a execução só começa quando não há erros. A linguagem inteira, do texto à máquina virtual, não usa bibliotecas externas, e o mesmo código roda no navegador via WebAssembly. Três partes usam: o código nativo (Cranelift), a plataforma de turmas (SQLite e Argon2) e o app de computador (Tauri e outras), que fica num workspace à parte.

</details>

## Como contribuir

Relatos de erro, sugestões e exercícios de sala de aula são bem-vindos nas [issues](https://github.com/gabrielandre-math/gandr/issues). Antes de uma mudança grande, abra uma issue para conversar. O que você envia entra pela mesma licença do projeto. Mensagens, comentários e documentação são escritos em português do Brasil.

Uma mudança no código só entra com estes três passos passando, e o CI roda os três a cada envio:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

<details>
<summary><b>Como funciona a suíte de conformidade</b></summary>
<br>

`cargo test` inclui a suíte de conformidade: cada programa em `conformidade/` tem um `.saida` com a saída esperada e, quando for o caso, um `.entrada` com o que o aluno digita e um `.erros` com as mensagens exatas que o Gandr deve mostrar. Se uma mudança alterar uma mensagem de erro ou o resultado de um cálculo, o teste falha. Todo recurso novo precisa de programas de conformidade, e todo erro novo precisa de um código e de uma explicação no catálogo.

Para regenerar os arquivos esperados depois de uma mudança intencional nas mensagens:

```sh
GANDR_ATUALIZAR=1 cargo test -p gandr_cli --test conformidade
```

</details>

## Relação com a outra linguagem

A [outra linguagem](https://github.com/gabrielandre-math/gandr) é outra linguagem de programação em português, e a especificação do Gandr foi escrita depois de comparar as duas recurso por recurso, para cobrir tudo o que ela tem.

O código do Gandr foi escrito do zero, em Rust, e funciona de outro jeito: confere os tipos antes de rodar e usa uma máquina virtual de bytecode, em vez de interpretar a árvore. Da outra linguagem só vieram programas de teste (dos dialetos VisuAlg e Portugol Studio e uma amostra dos testes do interpretador da própria outra linguagem), usados para conferir os tradutores: eles ficam em [`terceiros/compat`](terceiros/compat) com a licença MIT original e o aviso de direitos autorais da outros autores, registrados em [`NOTICE`](NOTICE).

## Licença

Copyright (c) 2026 Gabriel André de Lima Silva.

| O quê | Licença | Resumo |
|---|---|---|
| O código | [MPL 2.0](LICENSE) | pode usar, mudar e distribuir, até num produto pago; quem distribui um arquivo mudado do Gandr publica o código desse arquivo |
| O livro ([`docs/livro`](docs/livro)) e os exercícios ([`exercicios`](exercicios)) | [CC BY-SA 4.0](docs/livro/LICENSE) | pode copiar, adaptar e imprimir para a turma, com o crédito ao autor e a mesma licença na versão adaptada |

**O programa que você escreve em Gandr é seu.** O código que o Gandr gera dele, em Python, JavaScript, Java ou C, e o executável do `gandr compilar` também são. Você escolhe a licença, ou não escolhe nenhuma.

O nome Gandr e a logo não entram nessas licenças: uma versão modificada precisa usar outro nome.

Partes de outros autores continuam com a licença delas: os programas de teste da outra linguagem (MIT) e as fontes (OFL). Elas estão no [NOTICE](NOTICE).

A logo foi desenhada para o projeto e é gerada por [`assets/fonte/gerar_logo.py`](assets/fonte/gerar_logo.py). O nome usa a fonte Onest, distribuída sob a SIL Open Font License.

---

<p align="center">Feito por <a href="https://github.com/gabrielandre-math">Gabriel André</a>.</p>
