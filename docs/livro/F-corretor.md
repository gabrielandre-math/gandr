# Apêndice F. O corretor automático (para professores)

> **Objetivos.** Escrever um exercício com testes públicos e ocultos;
> distribuí-lo pelo editor web; corrigir as respostas da turma com um comando;
> e usar o banco de exercícios que acompanha este livro.

## F.1 O formato do exercício

Um exercício é uma pasta com um arquivo `exercicio.toml`:

```toml
titulo = "Soma de uma lista de números"
nivel = "algoritmos1"

enunciado = """
Leia um inteiro `n` e, em seguida, `n` números inteiros, um por linha.
Escreva a soma deles. Não use a função `somar`: faça a conta com um laço.
"""

arquivo_inicial = """
var n = leia.inteiro()
var soma = 0
// leia os n números e acumule em soma
escreva(soma)
"""

funcoes_proibidas = ["somar"]
limite_passos = 100000

[[teste]]
nome = "dois números"
entrada = "2\n3\n4\n"
saida = "7\n"

[[teste]]
nome = "com negativos"
entrada = "3\n-1\n-2\n5\n"
saida = "2\n"
peso = 2

[[teste]]
nome = "números grandes"
entrada = "2\n1000000000\n2000000000\n"
saida = "3000000000\n"
oculto = true
```

| Campo | Para quê |
|---|---|
| `titulo`, `enunciado` | o que o aluno vê; o enunciado aceita Markdown simples |
| `nivel` | o nível imposto à resposta (apêndice E) |
| `arquivo_inicial` | o código que o aluno recebe no editor |
| `funcoes_proibidas` | funções e métodos que zeram a nota (ou descontam, com `desconto_funcao_proibida`) |
| `limite_passos` | instruções por teste: um laço infinito vira teste falho, sem travar a correção |
| `[[teste]]` | `nome`, `entrada` (o que `leia` lê), `saida` esperada, `peso` e `oculto` |
| `testes_gandr` | um arquivo com testes em Gandr que importam a resposta e chamam as funções dela |
| `[[criterio]]` | rubrica com critérios automáticos e manuais |
| `modo_prova` | trava o nível, grava o SHA-256 de cada resposta e desliga a ajuda da IA no editor |

A saída é comparada exatamente, tolerando só espaços no fim das linhas e a
quebra de linha final. O documento `docs/testes-e-corretor.md` do repositório
descreve todos os campos.

## F.2 Distribuir

```sh
gandr exercicio empacotar exercicio.toml --saida soma.json
```

gera o JSON que o editor web abre (apêndice B), **sem** os testes ocultos.
Hospede o arquivo junto com o site e mande à turma o link com
`?exercicio=soma.json`. O aluno vê o enunciado, roda os testes públicos e baixa
o arquivo de resposta para entregar.

## F.3 Corrigir

Com as respostas numa pasta (um arquivo `.gandr` por aluno; o nome vem de um
comentário `// aluno: Nome` ou do nome do arquivo):

```sh
gandr corrigir exercicio.toml respostas/
```

```texto
Aluno                Nota   Testes  Observações
Ana Souza            10,0      6/6
Diego Alves           8,6      5/6  leu mais entradas do que o teste fornece em 1 teste
Elisa Rocha           0,0      0/6  não compilou (E2050 na linha 7: recursão não faz parte de Algoritmos …
Isabela Costa         1,4      1/6  laço infinito ou lento demais em 5 testes
João Pedro            0,0      6/6  usa função proibida: `somar` (linha 7)
Pedro Henrique        0,0      0/6  recusada: o corretor não deixa usar o módulo `arquivos`
```

A pasta `correcao/` recebe o `notas.csv` (para a planilha da turma) e um
relatório em Markdown por aluno, com cada teste que falhou, a entrada, a saída
esperada e a obtida (dos testes ocultos, só o nome). Com `--similaridade`, o
corretor também lista os pares de respostas parecidas, comparando a estrutura
do código (renomear variáveis não esconde nada); semelhança é um ponto de
partida para conversar, não prova de cópia.

Cada resposta roda isolada: sem disco, sem rede, com limite de passos, de
tempo e de memória, e com a mesma semente do sorteio, de modo que a mesma
resposta tem sempre a mesma nota.

## F.4 Testes em Gandr

Para exercícios de funções e classes, comparar a saída é pouco: o professor
quer chamar a função com vários argumentos. Os testes em Gandr importam a
resposta como `"resposta.gandr"` e usam o módulo `testes`:

```texto
importar { teste, afirmar } de testes;
importar { maior } de "resposta.gandr";

teste("positivos", funcao() { afirmar.igual(maior(4, 9), 9); });
teste("negativos", funcao() { afirmar.igual(maior(-3, -8), -3); });
```

A função precisa ser exportada na resposta (`exportar funcao maior(...)`);
o `arquivo_inicial` do exercício já pode trazê-la assim. O `exercicio.toml`
aponta para o arquivo de testes com `testes_gandr`, e cada teste passado soma
pontos como um `[[teste]]`.

## F.5 O banco de exercícios deste livro

A pasta `exercicios/` do repositório tem mais de 120 exercícios no formato do
corretor, organizados por disciplina e assunto, com os mesmos nomes de pasta
citados no fim de cada capítulo:

```texto
exercicios/
├─ algoritmos1/     01_variaveis ... 06_funcoes
├─ algoritmos2/     07_vetores ... 13_complexidade
├─ poo/             14_classes ... 23_diagramas
└─ estruturas/      24_listas_ligadas ... 29_grafos
```

Cada exercício tem o `exercicio.toml` com testes públicos e ocultos e uma
subpasta `professor/` que **não deve ser distribuída**: o `gabarito.gandr` e
algumas respostas erradas típicas em `erradas/`, cada uma com a observação que
o corretor deve dar. Um teste automático do projeto corrige todos os gabaritos
(todos precisam tirar 10) e todas as respostas erradas (todas precisam ser
recusadas pelo motivo esperado), então o banco nunca fica inconsistente com a
linguagem.

Para usar um exercício numa turma, copie a pasta sem a subpasta `professor/`,
ou distribua só o JSON gerado por `gandr exercicio empacotar`.

## Resumo

- Um exercício é um `exercicio.toml` com enunciado, nível, código inicial e
  testes públicos e ocultos.
- `gandr exercicio empacotar` gera o JSON para o editor web; `gandr corrigir`
  dá as notas, a planilha e os relatórios.
- O banco `exercicios/` traz mais de 120 exercícios prontos, com gabarito e
  respostas erradas conferidos pelos testes do projeto.
