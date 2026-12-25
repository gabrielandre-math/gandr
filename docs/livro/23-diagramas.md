# Capítulo 23. Diagramas: classes, fluxo e UML 2.5

> **Objetivos.** Ler e desenhar diagramas de classes da UML (classes,
> visibilidade, herança, interfaces, associação, agregação e composição);
> gerar diagramas a partir do código com `gandr diagrama`; usar fluxogramas
> e árvores de chamadas para explicar algoritmos; e conhecer os 14 diagramas
> da UML 2.5, gerados do código ou de uma execução e editados na IDE.

## 23.1 Para que servem

Um diagrama mostra a estrutura de um programa sem os detalhes do código:
que classes existem, o que cada uma guarda e oferece, e como elas se
relacionam. A **UML** (Linguagem de Modelagem Unificada) padroniza essa
notação. Diagramas servem para pensar antes de escrever e para explicar
depois; o Gandr gera os dois sentidos mais úteis a partir do próprio código,
para que o desenho nunca fique desatualizado.

## 23.2 A notação de classe

Uma classe é uma caixa com três partes: o nome, os campos e os métodos. Antes
de cada membro vem a visibilidade:

| Símbolo | Visibilidade |
|---|---|
| `+` | público |
| `-` | privado |
| `#` | protegido |

Métodos abstratos aparecem em itálico (ou com `*`), e interfaces e classes
abstratas levam um estereótipo (`<<interface>>`, `<<abstrata>>`).

## 23.3 Relações

| Relação | Desenho | Em Gandr |
|---|---|---|
| herança | seta cheia com triângulo vazado | `herda` |
| realização | seta tracejada com triângulo vazado | `implementa` |
| associação | linha simples | um campo com outro objeto |
| agregação | losango vazado | um campo com objetos que existem por conta própria |
| composição | losango cheio | partes que só existem dentro do todo |
| dependência | seta tracejada | usa o outro tipo num parâmetro ou variável |

A **multiplicidade** fica na ponta da linha: `1`, `0..1` (um campo opcional,
`T?`), `*` (um vetor).

## 23.4 Do código ao diagrama

Este programa tem uma interface, uma classe abstrata e uma classe concreta:

```gandr
interface Pagavel {
    valor(): real;
}

classe abstrata Pessoa {
    protegido nome: texto;

    construtor(nome: texto) {
        isto.nome = nome;
    }

    abstrato descricao(): texto;
}

classe Funcionario herda Pessoa implementa Pagavel {
    privado salario: real;
    dependentes: Pessoa[] = [];

    construtor(nome: texto, salario: real) {
        super.construtor(nome);
        isto.salario = salario;
    }

    @sobrescreve
    descricao(): texto {
        retorna isto.nome + " (funcionário)";
    }

    valor(): real {
        retorna isto.salario;
    }
}

var f = novo Funcionario("Ana", 5000);
escreva(f.descricao(), f.valor());
```

```saida
Ana (funcionário) 5000.0
```

Com o programa salvo em `pessoal.gandr`, o comando

```
gandr diagrama classes pessoal.gandr
```

escreve o diagrama no formato Mermaid, que o GitHub, o GitLab e muitos
editores de Markdown desenham automaticamente:

```mermaid
classDiagram
    class Pagavel["Pagável"] {
        <<interface>>
        +valor() real*
    }
    class Pessoa["Pessoa"] {
        <<abstrata>>
        #nome: texto
        +construtor(nome: texto)
        +descrição() texto*
    }
    class Funcionario["Funcionário"] {
        -salário: real
        +dependentes: Pessoa[]
        +construtor(nome: texto, salário: real)
        +descrição() texto
        +valor() real
    }
    Pessoa <|-- Funcionario
    Pagavel <|.. Funcionario
    Funcionario o-- "*" Pessoa : dependentes
```

Repare no que o Gandr deduziu do código: `nome` é protegido (`#`), `salario` é
privado (`-`), `descricao` é abstrato na mãe, `Funcionario` herda de `Pessoa`
e implementa `Pagavel`, e o campo `dependentes: Pessoa[]` virou uma agregação
com multiplicidade `*`. Outros formatos:

```
gandr diagrama classes pessoal.gandr --formato plantuml
gandr diagrama classes pessoal.gandr --formato svg --saida classes.svg
```

O editor web (apêndice B) desenha o mesmo diagrama num painel ao lado do
código.

## 23.5 Do diagrama ao código

O caminho inverso é um bom exercício de projeto: desenhe as classes no papel,
com as relações, e só depois escreva o código. Algumas traduções diretas:

- uma linha com `*` na ponta vira um campo vetor (`itens: Item[] = []`);
- `0..1` vira um campo opcional (`gerente: Funcionario? = nulo`);
- composição costuma significar que o todo cria as partes no construtor e
  não as entrega para fora;
- um estereótipo `<<interface>>` vira `interface`, e o triângulo tracejado,
  `implementa`.

## 23.6 Fluxogramas

`gandr diagrama fluxo programa.gandr funcao` desenha o fluxograma de uma
função, com decisões em losangos e caminhos rotulados:

```gandr
funcao classificar(nota: real): texto {
    se nota >= 7 {
        retorna "aprovado";
    } senao se nota >= 5 {
        retorna "final";
    }
    retorna "reprovado";
}

escreva(classificar(6));
```

```saida
final
```

```mermaid
flowchart TD
    n0(["Início: classificar(nota)"])
    n1{"nota #gt;= 7?"}
    n2["retorna #quot;aprovado#quot;"]
    n3{"nota #gt;= 5?"}
    n4["retorna #quot;final#quot;"]
    n5["retorna #quot;reprovado#quot;"]
    n6(["Fim"])
    n0 --> n1
    n1 -->|"sim"| n2
    n1 -->|"não"| n3
    n3 -->|"sim"| n4
    n3 -->|"não"| n5
    n2 --> n6
    n4 --> n6
    n5 --> n6
    classDef terminal fill:#1f9e66,stroke:#161614,color:#ffffff
    class n0,n6 terminal
    classDef decisao fill:#f4f2ee,stroke:#1f9e66,color:#161614
    class n1,n3 decisao
```

## 23.7 Árvores de chamadas

`gandr diagrama chamadas programa.gandr` roda o programa e desenha cada
chamada de função como um nó, com os filhos embaixo. Para recursão é o
diagrama mais esclarecedor (o capítulo 11 mostrou o do Fibonacci), e com
`--formato svg` ele vira uma figura.

## 23.8 Os 14 diagramas da UML 2.5

A UML 2.5 tem sete diagramas de estrutura e sete de comportamento. O Gandr
gera todos. Nove saem só da leitura do código; cinco precisam de uma
execução, porque mostram o que aconteceu com os objetos enquanto o programa
rodava.

| Diagrama | De onde sai | Foco (opcional) |
|---|---|---|
| classes | código: classes, interfaces, enumerações e relações | |
| objetos | execução: os objetos vivos e as referências entre eles | |
| pacotes | código: um pacote por arquivo, importações como «importa» | |
| componentes | código: um componente por arquivo, interfaces fornecidas e requeridas | |
| estrutura | código: as partes de uma classe (campos cujo tipo é outra classe) | classe |
| implantacao | código: a máquina virtual do Gandr e um artefato por arquivo | |
| perfil | código: os decoradores como estereótipos do perfil Gandr | |
| casos_de_uso | código: um rascunho com um caso por método público | |
| atividade | código: o programa principal ou uma função | função |
| estados | execução: as trocas de valor de um campo de enumeração | `Classe.campo` |
| sequencia | execução: cada chamada de método vira uma mensagem | método |
| comunicacao | execução: as mesmas mensagens, numeradas, sobre os objetos | método |
| visao_geral | código: cada passo do programa principal como interação ou `ref` | |
| tempo | execução: o estado de cada objeto ao longo das mensagens | |

Na linha de comando, o tipo vem antes do arquivo e o foco depois:

```
gandr diagrama sequencia exemplos/poo/banco.gandr sacar --formato svg
gandr diagrama estados exemplos/poo/biblioteca.gandr --formato mermaid
gandr diagrama pacotes projeto/principal.gandr --formato json
```

Todos saem em SVG e em JSON (o formato `gandr-uml`, o mesmo que a IDE abre
e salva); sequência e estados saem também em Mermaid. O diagrama de sequência
de um saque no exemplo do banco fica assim (arquivo
`docs/diagramas/banco_saque_sequencia.svg`):

![Sequência do saque no exemplo do banco](../diagramas/banco_saque_sequencia.svg)

Ele mostra o que o código esconde: `sacar` chama `limiteDeSaque`, que chama
`saldo` e soma com o operador `+` de `Dinheiro`; como o pedido passa do
limite, `sacar` cria um `SaldoInsuficiente` e a chamada termina em falha,
na seta tracejada de volta ao programa. Os diagramas de execução usam a
entrada do programa (`--entrada arquivo`) e avisam o que a execução não
visitou, como um estado que nenhuma troca alcançou.

## 23.9 O editor UML da IDE

Na IDE, a aba **Diagramas** é também um editor. O seletor lista os 14
diagramas e os fluxogramas; **Gerar do código** (ou **Gerar da execução**)
desenha a partir do programa, e o desenho fica guardado no projeto em
`diagramas/<tipo>.uml.json`, junto do código. O diagrama de classes não
precisa do botão: ele é refeito automaticamente cada vez que você executa
ou salva, e ao abrir a aba se o código mudou.

- **Peças.** A barra à esquerda tem as peças do diagrama aberto: classe,
  interface e enumeração no de classes; ator, caso de uso e fronteira no de
  casos de uso; linha de vida e ativação no de sequência; estado, escolha e
  histórico no de estados, e assim por diante. Clique na peça e depois na
  lousa.
- **Ligações.** Passe o mouse sobre uma peça e arraste de um dos círculos
  das bordas até outra peça. O inspetor troca o tipo da ligação (herança,
  realização, associação, agregação, composição, dependência, «inclui»,
  «estende», mensagem, transição) e os rótulos das pontas.
- **Inspetor.** À direita: nome, estereótipo, abstrata e as linhas de cada
  compartimento. Os botões de cada linha marcam membro estático (sublinhado)
  e abstrato (itálico), como pede a UML.
- **Gestos.** Arrastar move com encaixe na grade; a alça do canto muda o
  tamanho; arrastar no vazio seleciona uma área; as setas movem a seleção;
  Ctrl+C, Ctrl+V e Delete copiam, colam e apagam; Ctrl+Z e Ctrl+Shift+Z
  desfazem e refazem; Esc solta a ferramenta; a roda do mouse aproxima.
- **Gerar de novo.** Depois de mexer no código, gerar outra vez mantém as
  posições do que você arrumou à mão. O que foi desenhado e não existe no
  código sai, e o aviso diz quantos elementos saíram; Ctrl+Z traz de volta.
- **Classes atualizadas pelo editor.** A atualização automática do diagrama de classes
  também mantém as posições. Uma classe que saiu do código sai do desenho;
  o que você desenhou à mão e nunca veio do código fica, com as ligações.
  Se o programa tem erro, nada muda e nenhum aviso aparece: o último
  diagrama válido continua na tela até o erro ser corrigido. Ctrl+Z desfaz
  a atualização como qualquer outra mudança.
- **Arquivo.** Baixa o SVG claro (para trabalhos impressos) ou com as cores
  da tela, baixa e abre o `.uml.json`, e apaga o diagrama.

O desenho da IDE e o da linha de comando são o mesmo: os testes comparam o
SVG das duas pontas para todos os exemplos e todos os tipos.

## Exercícios resolvidos

**R23.1** Desenhe o diagrama de uma biblioteca: um `Livro` tem título e
autor; um `Exemplar` é de um livro e pode estar emprestado a um `Leitor`; a
`Biblioteca` guarda os exemplares. Depois escreva o código e confira com
`gandr diagrama classes`.

```gandr
classe Livro {
    titulo: texto;
    autor: texto;

    construtor(titulo: texto, autor: texto) {
        isto.titulo = titulo;
        isto.autor = autor;
    }
}

classe Leitor {
    nome: texto;

    construtor(nome: texto) {
        isto.nome = nome;
    }
}

classe Exemplar {
    livro: Livro;
    emprestadoA: Leitor? = nulo;

    construtor(livro: Livro) {
        isto.livro = livro;
    }

    disponivel(): logico {
        retorna isto.emprestadoA == nulo;
    }
}

classe Biblioteca {
    exemplares: Exemplar[] = [];

    adicionar(livro: Livro, copias: inteiro) {
        para i em 0..copias {
            isto.exemplares.adicionar(novo Exemplar(livro));
        }
    }

    disponiveis(titulo: texto): inteiro {
        var n = 0;
        para cada ex em isto.exemplares {
            se ex.livro.titulo == titulo e ex.disponivel() {
                n += 1;
            }
        }
        retorna n;
    }
}

var b = novo Biblioteca();
b.adicionar(novo Livro("Dom Casmurro", "Machado de Assis"), 2);
b.exemplares[0].emprestadoA = novo Leitor("Ana");
escreva(b.disponiveis("Dom Casmurro"));
```

```saida
1
```

O diagrama gerado liga `Exemplar` a `Livro` com multiplicidade 1 e a
`Leitor` com 0..1 (porque o campo é opcional), e `Biblioteca` a `*`
exemplares:

```
Exemplar o-- "1" Livro : livro
Exemplar --> "0..1" Leitor : emprestadoA
Biblioteca o-- "*" Exemplar : exemplares
```

O Gandr marca como agregação (losango vazado) os campos obrigatórios e os
vetores de objetos, e como associação simples os opcionais; decidir se uma
agregação é, na verdade, composição depende do significado, e fica com quem
projeta.

## Exercícios propostos

1. Gere o diagrama de classes de um exercício seu do capítulo 16 e confira
   se as setas de herança estão onde você esperava.
2. Desenhe no papel o diagrama de um sistema de matrículas (aluno, turma,
   disciplina, professor) e depois escreva as classes.
3. Gere o fluxograma da sua função de busca binária.
4. Compare a árvore de chamadas do Fibonacci ingênuo com a do memorizado.

Exercícios com correção automática: `exercicios/poo/23_diagramas`.

## Resumo

- A UML desenha classes em caixas (nome, campos, métodos) com `+`, `-` e `#`
  para a visibilidade.
- Herança e realização usam triângulos; associação, agregação e composição,
  linhas e losangos; a multiplicidade fica nas pontas.
- `gandr diagrama classes`, `fluxo` e `chamadas` geram os diagramas a partir
  do código, em Mermaid, PlantUML ou SVG.
- Os 14 diagramas da UML 2.5 saem do código ou de uma execução
  (`gandr diagrama sequencia banco.gandr sacar`), em SVG, JSON e, para
  sequência e estados, Mermaid.
- A aba Diagramas da IDE gera e edita os mesmos diagramas e guarda cada um
  em `diagramas/<tipo>.uml.json`, no projeto.
