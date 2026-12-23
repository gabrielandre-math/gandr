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
  <img src="https://img.shields.io/badge/conformidade-773%20programas-1f5a43" alt="773 programas de conformidade">
  <img src="https://img.shields.io/badge/Rust-est%C3%A1vel-1f5a43?logo=rust&logoColor=white" alt="Rust estável">
  <img src="https://img.shields.io/badge/licen%C3%A7a-MPL--2.0-1f5a43" alt="licença MPL 2.0 no código">
</p>

<p align="center">
  <a href="#começar">Começar</a> &nbsp;|&nbsp;
  <a href="#desempenho">Desempenho</a> &nbsp;|&nbsp;
  <a href="docs/recursos.md">Recursos</a> &nbsp;|&nbsp;
  <a href="docs/livro/LEIA-ME.md">Livro</a> &nbsp;|&nbsp;
  <a href="docs/especificacao.md">Especificação</a>
</p>

<br>

O Gandr é uma linguagem de programação em português para as disciplinas de Algoritmos, Orientação a Objetos e Estruturas de Dados. O compilador confere os tipos antes de rodar, as mensagens de erro explicam o que fazer, e a sintaxe é próxima da de C# e Java, para a troca de linguagem depois ser fácil. Foi escrito do zero em Rust.

```gandr
#nivel algoritmos1

var n = leia.inteiro("Quantos números? ");
var soma = 0;
para i de 1 ate n {
    var x = leia.inteiro("Número ${i}: ");
    soma += x;
}
escreva("Média: ${formatar(real(soma) / n, casas: 2)}");
```

Se o aluno digitar `8,5` onde o programa pede um inteiro, o Gandr avisa e pergunta de novo, sem encerrar o programa.

## Para quem é

| | |
|---|---|
| **Aluno** | escreve em português, vê a memória linha por linha, confere o teste de mesa e recebe erros com a correção sugerida |
| **Professor** | escolhe o que a turma pode usar (`#nivel algoritmos1`), corrige a turma com um comando e acompanha as notas na plataforma de turmas |
| **Quem já programa** | tem classes, genéricos, exceções, módulos e testes, e pode traduzir o programa para Python, JavaScript ou Java |

## Em números

| | |
|---:|---|
| **773** | programas de conformidade, cada um com a saída ou a mensagem de erro exata |
| **206** | códigos de erro, aviso e dica, cada um com explicação (`gandr explicar E2001`) |
| **29** | capítulos no livro-texto, com 347 exemplos testados |
| **120** | exercícios prontos para o corretor |
| **14** | diagramas da UML 2.5 gerados do código ou da execução |
| **12** | outras linguagens que o Gandr abre, como VisuAlg e Portugol Studio |

## Começar

Baixe o executável do seu sistema (Linux, macOS ou Windows) na [página de lançamentos](https://github.com/gabrielandre-math/gandr/releases). Para compilar a partir do código, instale o [Rust](https://www.rust-lang.org/pt-BR/tools/install) e rode:

```sh
git clone https://github.com/gabrielandre-math/gandr.git
cd gandr
cargo build --release
./target/release/gandr exemplos/ola.gandr
```

Para ter o comando `gandr` no terminal, use `cargo install --path crates/gandr_cli`. Há também o [editor no navegador](web/LEIA-ME.md), que roda sem instalar nada, e o [app de computador](desktop/LEIA-ME.md).

## Como é escrever em Gandr

```gandr
var nome = "Ana";
var notas = [8.5, 7.0, 9.0];
escreva("${nome} tirou média ${formatar(notas.media(), casas: 1)}");
// Ana tirou média 8,2

para i de 10 ate 0 passo -2 {
    escreva(i, fim: " ");
}
// 10 8 6 4 2 0
```

Um algoritmo fica como no quadro da sala:

```gandr
funcao buscaBinaria(v: inteiro[], alvo: inteiro): inteiro {
    var inicio = 0;
    var fim = tamanho(v) - 1;
    enquanto inicio <= fim {
        var meio = (inicio + fim) / 2;
        se v[meio] == alvo { retorna meio; }
        senao se v[meio] < alvo { inicio = meio + 1; }
        senao { fim = meio - 1; }
    }
    retorna -1;
}

funcao mdc(a: inteiro, b: inteiro): inteiro {
    enquanto b != 0 {
        a, b = b, a % b;
    }
    retorna a;
}

escreva(buscaBinaria([2, 3, 5, 7, 11, 13], 11), mdc(84, 36));
// 4 12
```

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

O professor declara a disciplina no topo do arquivo, e o compilador recusa o que ainda não foi ensinado:

```
erro[E2050]: recursão não faz parte de Algoritmos 1
 --> fatorial.gandr:5:17
  |
5 |     retorna n * fatorial(n - 1);
  |                 ^^^^^^^^ recurso de Algoritmos 2
  |
  = explicação: o arquivo declara `#nivel algoritmos1`; recursão existe no Gandr e faz parte de Algoritmos 2
  = saiba mais: gandr explicar E2050
```

| Nível | O que libera | Estado |
|---|---|---|
| `algoritmos1` | variáveis, tipos básicos, operadores, `se`, `escolha`, laços, `escreva` e `leia`, vetores, funções simples; tipos podem ser omitidos | pronto |
| `algoritmos2` | matrizes, dicionários, tuplas, recursão, funções anônimas e de ordem superior, texto avançado | pronto |
| `poo` | classes, herança, interfaces, mesclas, extensões, genéricos, operadores, exceções, registros, enumerações, decoradores, reflexão; tipos obrigatórios nos parâmetros | pronto |
| `estruturas` | módulos `estruturas` e `algoritmos` (escritos em Gandr, legíveis com `gandr fonte`), visualização | pronto, com desenhos |
| `completo` | tudo, sem restrições | aceito |

Mais exemplos em [`docs/recursos.md`](docs/recursos.md) e na pasta [`exemplos/`](exemplos).

## O que vem junto

| | |
|---|---|
| **Linguagem** | tipos com inferência, vetores, dicionários, tuplas, funções anônimas, números exatos (`decimal`, `inteiroGrande`) e tipos com tamanho de C# (`int`, `byte`, `double`) |
| **Orientação a objetos** | classes, herança, interfaces, genéricos, registros, enumerações, exceções, sobrecarga e geradores |
| **Ensino** | memória passo a passo com volta no tempo, teste de mesa, medição de complexidade (Big O) e diagramas |
| **Estruturas de Dados** | pilhas, filas, listas, árvores, grafos e os algoritmos clássicos, escritos em Gandr e desenhados na tela |
| **Professor** | corretor automático, modo prova, detecção de respostas parecidas e plataforma de turmas |
| **Editores** | IDE própria (web e app), VS Code, Neovim, Helix, Zed, JetBrains, Sublime Text e Emacs |
| **Saída** | executável sem dependências, C, e tradução para Python, JavaScript e Java |

A lista completa, com o que ainda falta, está em [`docs/recursos.md`](docs/recursos.md).

## Desempenho

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/graficos/desempenho-escuro.svg">
    <img src="assets/graficos/desempenho-claro.svg" alt="Tempo dos 11 programas de benchmarks no Python 3.13, no Java 21 e no Gandr, em milissegundos" width="880">
  </picture>
</p>

Os 11 programas de [`benchmarks/`](benchmarks) fazem a mesma coisa nas três linguagens. O Gandr ganha do Python e do Java nos 11, inclusive no `coletor`, que cria e solta objetos sem parar, e nos dicionários.

| | Gandr | Python 3.13 | Java 21 |
|---|---:|---:|---:|
| laço `enquanto` de 10 milhões de voltas | **15 ms** | 722 ms | 40 ms |
| `fibonacci(30)` recursivo | **10 ms** | 86 ms | 37 ms |
| métodos de objeto | **33 ms** | 130 ms | 46 ms |
| campos de objeto | **25 ms** | 114 ms | 47 ms |
| dicionários | **74 ms** | 309 ms | 162 ms |
| biblioteca `estruturas` (pilha, fila, heap, AVL, tabela hash) | **93 ms** | 122 ms | 101 ms |
| textos | **68 ms** | 98 ms | 267 ms |
| `coletor` (cria e solta objetos) | **57 ms** | 191 ms | 70 ms |

Medido em 22/12/2026 (dicionários em 23/12) num Linux x64 (Intel Xeon 2,1 GHz), menor tempo de 5 rodadas, contando abrir o programa (no Java, a JVM). Detalhes e como repetir a medição em [`benchmarks/RESULTADOS.md`](benchmarks/RESULTADOS.md).

## Comparação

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

## Linha de comando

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

Todos os comandos em [`docs/linha-de-comando.md`](docs/linha-de-comando.md).

## Roteiro

| Fase | Estado |
|---|---|
| 0. Fundação: repositório, testes, gramática e catálogo de erros | concluída |
| 1. Algoritmos 1 e 2: linguagem básica, máquina virtual e terminal | concluída |
| 2. POO e módulos: orientação a objetos completa e biblioteca padrão | concluída |
| 3. Ensino e editores: passo a passo, corretor, IDE e editor web | concluída na versão 1.0 |
| 4. Estruturas de Dados: módulos `estruturas` e `algoritmos`, desenhos e pacotes | concluída |
| 5. Alcance: executável, C, turmas, livro, exercícios e mais editores | em andamento |

O que cada fase entregou e o que ainda difere da especificação está em [`docs/recursos.md`](docs/recursos.md). As mudanças de cada versão ficam em [`CHANGELOG.md`](CHANGELOG.md).

## Documentação

- [Notas das versões](CHANGELOG.md): o que entrou em cada versão e o que muda para quem vem da anterior.
- [Especificação da linguagem](docs/especificacao.md): sintaxe, tipos, biblioteca, níveis, mensagens e o que cada fase entrega.
- [Gramática](gramatica/gandr.ebnf): a gramática formal completa, em EBNF (ISO 14977), gerada da gramática tree-sitter por `node editores/gerar-ebnf.js`.
- [Recursos](docs/recursos.md): a lista completa do que a linguagem e as ferramentas fazem, com mais exemplos.
- [Linha de comando](docs/linha-de-comando.md): todos os comandos do `gandr`.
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
- [Conformidade](conformidade): 773 programas com a saída e as mensagens esperadas, que funcionam como referência do comportamento da linguagem.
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

Sugestões, relatos de erro e exemplos de exercícios de sala de aula são bem-vindos nas [issues](https://github.com/gabrielandre-math/gandr/issues). Para uma mudança grande, abra uma issue antes, para conversar. O que você envia entra pela mesma licença do projeto.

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

A [outra linguagem](https://github.com/gabrielandre-math/gandr) é outra linguagem de programação em português, e a especificação do Gandr foi escrita depois de comparar as duas recurso por recurso, para cobrir tudo o que ela tem.

O código do Gandr foi escrito do zero, em Rust, e funciona de outro jeito: confere os tipos antes de rodar e usa uma máquina virtual de bytecode, em vez de interpretar a árvore. Da outra linguagem só vieram programas de teste (dos dialetos VisuAlg e Portugol Studio e uma amostra dos testes do interpretador da própria outra linguagem), usados para conferir os tradutores: eles ficam em [`terceiros/compat`](terceiros/compat) com a licença MIT original e o aviso de direitos autorais da outros autores, registrados em [`NOTICE`](NOTICE).

## Licença

Copyright (c) 2026 Gabriel André de Lima Silva.

| O quê | Licença | Em poucas palavras |
|---|---|---|
| O código | [MPL 2.0](LICENSE) | pode usar, mudar e distribuir, até num produto pago; quem distribui um arquivo mudado do Gandr publica o código desse arquivo |
| O livro ([`docs/livro`](docs/livro)) e os exercícios ([`exercicios`](exercicios)) | [CC BY-SA 4.0](docs/livro/LICENSE) | pode copiar, adaptar e imprimir para a turma, com o crédito ao autor e a mesma licença na versão adaptada |

**O programa que você escreve em Gandr é seu.** O código que o Gandr gera dele, em Python, JavaScript, Java ou C, e o executável do `gandr compilar` também são. Você escolhe a licença, ou não escolhe nenhuma.

O nome Gandr e a logo não entram nessas licenças: uma versão modificada precisa usar outro nome.

Partes de outros autores continuam com a licença delas: os programas de teste da outra linguagem (MIT) e as fontes (OFL). Elas estão no [NOTICE](NOTICE).

A logo foi desenhada para o projeto e é gerada por [`assets/fonte/gerar_logo.py`](assets/fonte/gerar_logo.py). O nome usa a fonte Onest, distribuída sob a SIL Open Font License.

---

<p align="center">Feito por <a href="https://github.com/gabrielandre-math">Gabriel André</a>.</p>
