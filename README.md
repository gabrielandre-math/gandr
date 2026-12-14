# Gandr

**Uma linguagem de programação em português, feita para ensinar computação na universidade.**

![fase](https://img.shields.io/badge/fase-1%20de%206-2f6f4f)
![conformidade](https://img.shields.io/badge/conformidade-107%20programas-2f6f4f)
![escrito em](https://img.shields.io/badge/escrito%20em-Rust-8b4513)
![licença](https://img.shields.io/badge/licen%C3%A7a-a%20definir-lightgrey)

```gandr
#nível algoritmos1

var n = leia.inteiro("Quantos números? ")
var soma = 0
para i de 1 até n {
    var x = leia.inteiro("Número ${i}: ")
    soma += x
}
escreva("Média: ${formatar(soma / n, casas: 2)}")
```

O Gandr nasce para as disciplinas em que a linguagem não deveria ser o obstáculo: **Algoritmos**, **Programação Orientada a Objetos** e **Estruturas de Dados**. A sintaxe é em português, o compilador fala como um monitor paciente, e o professor escolhe o que a turma pode usar em cada momento do curso.

## Sumário

- [Por que o Gandr](#por-que-o-gandr)
- [Um passeio rápido](#um-passeio-rápido)
- [Erros que ensinam](#erros-que-ensinam)
- [Níveis por disciplina](#níveis-por-disciplina)
- [Como compilar e rodar](#como-compilar-e-rodar)
- [Linha de comando](#linha-de-comando)
- [Estado atual: fase 1](#estado-atual-fase-1)
- [Roteiro](#roteiro)
- [Como o projeto é organizado](#como-o-projeto-é-organizado)
- [Testes](#testes)
- [Relação com a outra linguagem](#relação-com-a-outra linguagem)
- [Licença](#licença)

## Por que o Gandr

Quem ensina programação em português hoje escolhe entre linguagens didáticas que param no primeiro semestre e linguagens profissionais que despejam mensagens em inglês num aluno que ainda está aprendendo o que é uma variável. O Gandr quer acompanhar o aluno do primeiro `escreva` até a lista ligada, sem trocar de linguagem no meio do caminho.

O que já funciona e o diferencia:

- **Mensagens de erro com código, trecho, explicação e sugestão.** Cada erro tem um código fixo (`E2001`, `E3007`...) e `gandr explicar E2001` mostra a explicação longa, com exemplo do erro e da correção. São 65 códigos catalogados.
- **Níveis por disciplina.** Um arquivo com `#nível algoritmos1` recusa recursão, dicionários e funções anônimas, explicando que o recurso existe e em que disciplina ele aparece.
- **Tipos com inferência local.** O aluno pode omitir os tipos no começo (`var x = 3`) e o compilador ainda pega `"Idade: " + idade` antes de rodar.
- **Erros de execução que apontam a linha e a pilha de chamadas**, com dicas como "a última posição é 2, porque a contagem começa em 0".
- **Inteiros que não estouram em silêncio.** Estouro, divisão por zero e recursão infinita viram mensagens claras, nunca um número errado ou uma falha da máquina.
- **Formato brasileiro onde importa.** `leia.real()` aceita `3,5` e `3.5`; `formatar(x, casas: 2)` escreve `8,00`.
- **Máquina virtual de bytecode própria**, sem dependências externas: um laço de 10 milhões de iterações roda em cerca de meio segundo.

Nas fases seguintes entram a orientação a objetos completa, o visualizador de memória com caixas e setas, os diagramas gerados a partir do código, o editor no navegador e o corretor automático de exercícios. A [especificação](docs/especificacao.md) descreve tudo; o [roteiro](#roteiro) diz em que ordem.

## Um passeio rápido

Variáveis, laços e interpolação:

```gandr
var nome = "Ana"
var notas = [8.5, 7.0, 9.0]
escreva("${nome} tirou média ${formatar(notas.média(), casas: 1)}")
// Ana tirou média 8,2

para i de 10 até 0 passo -2 {
    escreva(i, fim: " ")
}
// 10 8 6 4 2 0
```

Funções, recursão e tuplas:

```gandr
#nível algoritmos2

função fib(n: inteiro): inteiro {
    se n < 2 { retorna n }
    retorna fib(n - 1) + fib(n - 2)
}

função dividir(a: inteiro, b: inteiro): (inteiro, inteiro) {
    retorna (a \ b, a % b)
}

var (quociente, resto) = dividir(17, 5)
escreva(fib(20), quociente, resto)
// 6765 3 2
```

Vetores, funções de ordem superior e dicionários:

```gandr
#nível algoritmos2

var frase = "o tempo perguntou ao tempo quanto tempo o tempo tem"
var contagem: dicionário<texto, inteiro> = {:}
para cada palavra em frase.dividir() {
    contagem[palavra] = contagem.obter(palavra, 0) + 1
}
para cada (palavra, vezes) em contagem {
    escreva("${palavra}: ${"*".repetir(vezes)}")
}

escreva(mapear([1, 2, 3, 4], x => x * x))
// [1, 4, 9, 16]
```

Algoritmos clássicos ficam do jeito que aparecem no quadro:

```gandr
função buscaBinaria(v: inteiro[], alvo: inteiro): inteiro {
    var inicio = 0
    var fim = tamanho(v) - 1
    enquanto inicio <= fim {
        var meio = (inicio + fim) \ 2
        se v[meio] == alvo { retorna meio }
        senão se v[meio] < alvo { inicio = meio + 1 }
        senão { fim = meio - 1 }
    }
    retorna -1
}

função mdc(a: inteiro, b: inteiro): inteiro {
    enquanto b != 0 {
        a, b = b, a % b
    }
    retorna a
}
```

A pasta [`exemplos/`](exemplos) tem estes e outros programas completos, todos testados a cada mudança.

## Erros que ensinam

O compilador verifica o programa inteiro antes de executar e mostra todos os problemas de uma vez:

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
```

Nomes digitados errado ganham sugestão, e hábitos de outras linguagens também:

```
erro[E2101]: `totl` não foi definido
 --> erro_didatico.gandr:6:5
  |
6 |     totl += i
  |     ^^^^ nome desconhecido
  |
  = sugestão: você quis dizer `total`?
```

```
erro[E2101]: `média` não foi definido
  |
2 | escreva(média(notas))
  |         ^^^^^ nome desconhecido
  |
  = explicação: `média` existe, mas é um método de vetor: ele vem depois do valor e de um ponto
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
```

Também há avisos didáticos: variável declarada e nunca usada, nome que esconde outro, código que nunca será alcançado e um `para i de 5 até 1` que nunca executa (com a dica de usar `passo -1`). E um `se x = 5` vira erro com a sugestão de usar `==`.

## Níveis por disciplina

O professor declara o nível no topo do arquivo. O compilador recusa o que está acima dele, sem esconder que o recurso existe:

```
erro[E2050]: recursão não faz parte de Algoritmos 1
 --> fatorial.gandr:5:17
  |
5 |     retorna n * fatorial(n - 1)
  |                 ^^^^^^^^ recurso de Algoritmos 2
  |
  = explicação: o arquivo declara `#nível algoritmos1`; recursão existe no Gandr e faz parte de Algoritmos 2
```

| Nível | O que libera | Estado |
|---|---|---|
| `algoritmos1` | variáveis, tipos básicos, operadores, `se`, `escolha`, laços, `escreva`/`leia`, vetores, funções simples; tipos podem ser omitidos | pronto |
| `algoritmos2` | matrizes, dicionários, tuplas, recursão, funções anônimas e de ordem superior, texto avançado | pronto |
| `poo` | classes, herança, interfaces, exceções, registros, enumerações; tipos obrigatórios nos parâmetros | a regra dos tipos já vale; o resto chega na fase 2 |
| `estruturas` | genéricos, módulos `estruturas` e `algoritmos`, visualização | fase 4 |
| `completo` | tudo, sem restrições | aceito |

Sem diretiva, o arquivo não tem restrição de nível.

## Como compilar e rodar

Você precisa do [Rust](https://www.rust-lang.org/pt-BR/tools/install) estável (o projeto é testado com a versão 1.97). Não há outras dependências.

```sh
git clone https://github.com/gabrielandre-math/gandr.git
cd gandr
cargo build --release
./target/release/gandr exemplos/ola.gandr
```

Para instalar o comando `gandr` no seu sistema:

```sh
cargo install --path crates/gandr_cli
gandr exemplos/notas.gandr
```

## Linha de comando

| Comando | O que faz |
|---|---|
| `gandr programa.gandr` | executa o programa |
| `gandr executar programa.gandr --entrada dados.txt` | executa lendo a entrada de um arquivo |
| `gandr executar programa.gandr --passos 1000000` | para o programa depois de um número de instruções (útil para corrigir exercícios com laço infinito) |
| `gandr verificar programa.gandr` | só verifica sintaxe e tipos, sem executar |
| `gandr verificar programa.gandr --json` | diagnósticos em JSON, para editores e corretores |
| `gandr bytecode programa.gandr` | mostra o bytecode que a máquina virtual executa, em português |
| `gandr explicar E2001` | explica um código de erro, com exemplo e correção |
| `gandr explicar --todos` | lista todos os códigos |
| `gandr repl` ou só `gandr` | modo interativo |

O modo interativo aceita blocos de várias linhas e mostra o valor das expressões:

```
>> var x = 3
>> x * 14
42
>> [1, 2, 3].mapear(n => n * n)
[1, 4, 9]
```

Os códigos de saída seguem a convenção usual: `0` sucesso, `1` erro de compilação, `2` erro de execução.

## Estado atual: fase 1

A fase 1 é o núcleo de Algoritmos 1 e 2. O critério de pronto do plano é: os 100 primeiros programas de conformidade passam, inclusive os que testam mensagens, e um laço de 10^7 iterações roda em menos de 1 segundo.

- [x] Analisador léxico com textos interpolados (`"${x}"`), caracteres com crase, números com `_`, hexadecimal, binário e octal
- [x] Parser com recuperação de erros: vários erros de sintaxe numa só execução
- [x] Verificador de tipos com inferência local e mensagens com sugestão
- [x] Níveis `algoritmos1` e `algoritmos2`
- [x] Controle de fluxo completo: `se`/`senão`, `se` como valor, `escolha`, `enquanto`, `fazer ... enquanto`, `repita ... até`, `para de ... até ... passo`, `para cada`, `para` no estilo C, rótulos, `sustar` e `continua`
- [x] Funções com parâmetros padrão e nomeados, funções anônimas, fechamentos e recursão
- [x] Vetores, matrizes, dicionários, tuplas e intervalos, com desestruturação e atribuição múltipla
- [x] Compilador para bytecode e máquina virtual de pilha
- [x] `escreva` e `leia` (`leia.inteiro`, `leia.real`), com nova tentativa quando o aluno digita algo inválido
- [x] Biblioteca global e métodos de texto, vetor, dicionário e números
- [x] Erros com linha, coluna, trecho, explicação e sugestão; catálogo `gandr explicar`
- [x] CLI com `executar`, `verificar`, `repl`, `bytecode` e `explicar`
- [x] 107 programas de conformidade passando, comparando saída e mensagens de erro
- [x] Laço de 10^7 iterações em 0,53 s (build de release, Linux x86-64)
- [ ] Árvore sintática concreta (CST) para o formatador e o editor; hoje o parser gera só a árvore abstrata
- [ ] Binários prontos para Linux, macOS e Windows

### Onde a implementação ainda difere da especificação

- `tamanho()` e o acesso por posição em textos contam pontos de código Unicode. A especificação pede grafemas (para que um emoji composto conte como um), o que entra junto com o módulo de texto completo.
- Parâmetros sem tipo são aceitos como `qualquer` nos níveis de Algoritmos; a partir de `poo` o tipo passa a ser obrigatório, como a especificação manda.
- Recursos das fases seguintes (classes, módulos, exceções, decoradores) já são palavras reservadas: usá-los dá o erro `E1008`, que diz em que fase o recurso chega.

## Roteiro

| Fase | Conteúdo | Marco |
|---|---|---|
| 0. Fundação | repositório, workspace, CI, gramática inicial, suíte de conformidade, catálogo de diagnósticos | concluída, falta escolher a licença |
| **1. Algoritmos 1 e 2** | linguagem básica, tipos, funções, coleções, VM, CLI | **em andamento, critério de pronto atingido** |
| 2. POO e módulos | classes, herança, interfaces, registros, enumerações, casamento de padrões, exceções, módulos, nível `poo` | dá para usar numa turma de POO |
| 3. Ensino e editores | visualizador de memória com volta no tempo, medição de complexidade, diagramas, testes embutidos, corretor automático, LSP, VS Code, editor web em WebAssembly, dialetos VisuAlg e Portugol | lançamento 1.0 |
| 4. Estruturas de Dados | genéricos, módulos `estruturas` e `algoritmos` instrumentados e com desenhos, pacotes, tradução para Python e JavaScript | um curso de Estruturas de Dados roda com visualização |
| 5. Alcance | compilação nativa, integração com Moodle e Canvas, mais editores, livro-texto e banco de exercícios | contínuo |

## Como o projeto é organizado

```
gandr/
├─ crates/
│  ├─ gandr_diagnosticos/   códigos de erro, catálogo de explicações, renderização no terminal e em JSON
│  ├─ gandr_sintaxe/        analisador léxico, parser com recuperação e árvore sintática
│  ├─ gandr_semantica/      nomes, tipos, níveis por disciplina e assinaturas da biblioteca
│  ├─ gandr_bytecode/       instruções da máquina virtual e o desmontador
│  ├─ gandr_compilador/     árvore verificada para bytecode
│  ├─ gandr_vm/             máquina virtual de pilha
│  ├─ gandr_padrao/         funções e métodos embutidos
│  └─ gandr_cli/            o comando `gandr`
├─ conformidade/            programas com a saída e as mensagens esperadas
├─ exemplos/                programas de exemplo, testados
├─ gramatica/gandr.ebnf     gramática do que o parser aceita hoje
└─ docs/especificacao.md    especificação completa da linguagem
```

O caminho de um programa é: texto, tokens, árvore sintática, árvore verificada (com tipos e escopos resolvidos), bytecode e execução na máquina virtual. Cada etapa produz diagnósticos no mesmo formato, e a execução só começa quando não há erros.

O projeto não usa nenhuma biblioteca externa. Isso mantém a compilação rápida e deixa o caminho aberto para rodar no navegador via WebAssembly na fase 3.

## Testes

```sh
cargo test
```

Isso roda os testes de cada crate e a suíte de conformidade: cada programa em `conformidade/` tem um `.saida` com a saída esperada e, quando for o caso, um `.entrada` com o que o aluno digita e um `.erros` com as mensagens exatas que o Gandr deve mostrar. Uma mudança que piore uma mensagem de erro quebra o teste, do mesmo jeito que uma mudança que quebre um cálculo.

Para regenerar os arquivos esperados depois de uma mudança intencional nas mensagens:

```sh
GANDR_ATUALIZAR=1 cargo test -p gandr_cli --test conformidade
```

O CI roda `cargo fmt --check`, `cargo clippy` sem avisos e `cargo test` a cada envio.

## Relação com a outra linguagem

A [outra linguagem](https://github.com/gabrielandre-math/gandr) mostrou que existe espaço para uma linguagem de programação em português levada a sério, e o Gandr se propõe a cobrir tudo o que ela oferece. A análise detalhada que orientou a especificação comparou os dois recurso por recurso.

O Gandr é uma implementação nova, em Rust, com outra arquitetura (verificação de tipos antes da execução e máquina virtual de bytecode em vez de interpretação da árvore). Nenhum código da outra linguagem foi copiado para este repositório. Se algum trecho for aproveitado no futuro, por exemplo os testes dela como casos de conformidade do dialeto de compatibilidade, ele virá com o aviso de direitos autorais da licença MIT da outros autores.

## Licença

A definir. Até a licença ser escolhida, todos os direitos são reservados ao autor.

---

Feito por [Gabriel André](https://github.com/gabrielandre-math).
