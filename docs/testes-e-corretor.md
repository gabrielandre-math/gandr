# Testes, cobertura e corretor automático

Este guia descreve o módulo `testes`, o comando `gandr testar` e o corretor
de exercícios (`gandr exercicio` e `gandr corrigir`), das seções 12.5 e 13 da
especificação.

## O módulo `testes`

```gandr
importar { teste, grupo, afirmar, antesDeCada } de testes
importar { fatorial } de "calculadora"

grupo("fatorial", função() {
    teste("de 0", função() { afirmar.igual(fatorial(0), 1) })
    teste.parametrizado("conhecidos", [(3, 6), (5, 120)], função(n, esperado) {
        afirmar.igual(fatorial(n), esperado)
    })
})

@teste
função testeRaiz() {
    afirmar.aproximado(raiz(2), 1.41421, tolerância: 1e-5)
}
```

Funções que se importam de `testes`:

| Nome | O que faz |
|---|---|
| `teste(nome, corpo)` | declara um teste |
| `grupo(nome, corpo)` | agrupa testes (grupos podem ficar dentro de grupos) |
| `teste.pular(nome, corpo)` | teste que não roda (aparece como pulado) |
| `teste.apenas(nome, corpo)` | só os testes marcados com `apenas` rodam |
| `teste.parametrizado(nome, casos, corpo)` | um teste por caso; uma tupla vira os argumentos |
| `antesDeTodos`, `depoisDeTodos`, `antesDeCada`, `depoisDeCada` | ganchos do grupo (ou do arquivo) |
| `resumo()` | escreve "N testes, P passaram, F falharam" e devolve o número de falhas |

Os nomes `pularTeste`, `apenasTeste` e `testeParametrizado` são equivalentes a
`teste.pular`, `teste.apenas` e `teste.parametrizado`, para quem prefere
importar cada função pelo nome. Os ganchos e `resumo` também precisam ser
importados. O espaço `afirmar` está sempre disponível (importar `afirmar`
deixa isso explícito, mas não é obrigatório).

Afirmações (todas aceitam uma mensagem opcional no fim):

| Afirmação | Passa quando |
|---|---|
| `afirmar.igual(obtido, esperado)` | os valores são iguais (vetores, tuplas, dicionários, conjuntos e objetos são comparados pelo conteúdo) |
| `afirmar.diferente(a, b)` | os valores são diferentes |
| `afirmar.verdadeiro(x)`, `afirmar.falso(x)` | o valor lógico é o esperado |
| `afirmar.nulo(x)`, `afirmar.nãoNulo(x)` | o valor é (ou não é) `nulo` |
| `afirmar.aproximado(a, b, tolerância)` | `|a - b| <= tolerância` (padrão 0.000001) |
| `afirmar.contém(coleção, item)` | vetor, conjunto, texto ou chave de dicionário contém o item |
| `afirmar.tipo(x, "inteiro")` ou `afirmar.tipo(x, Classe)` | o tipo bate (o nome é o de `tipo de x`, ou a classe e suas mães) |
| `afirmar.maiorQue(a, b)`, `afirmar.menorQue(a, b)` | a comparação vale |
| `afirmar.lança(função, ClasseDoErro)` | a função lança um erro (da classe, se dada); devolve o objeto do erro |
| `afirmar.erro(mensagem)` | sempre falha (para lugares que não deviam ser alcançados) |
| `afirmar.saída(programa, entrada, esperado)` | outro programa, rodado com a entrada, escreve o esperado |

Quando `afirmar.igual` falha com coleções, a mensagem diz onde está a
diferença: `na posição 2: esperava 5, veio 3`, `na chave "bia": esperava 8,
veio 7`, `no campo `y``, `na linha 2 do texto`, seguida dos dois valores.

Fora de um teste, uma afirmação que falha para o programa com o erro E3040
(asserção falhou), como `assegure`.

Um erro inesperado dentro de um teste (índice fora do vetor, divisão por zero)
vira uma falha com o código do erro, e os outros testes continuam. Só o limite
de passos e `sistema.sair` param tudo quando o arquivo roda direto com `gandr`.

### Rodando direto ou com `gandr testar`

- `gandr arquivo.gandr`: cada `teste` de fora de grupo roda na hora; um `grupo`
  roda quando termina de ser declarado. As funções com `@teste` não rodam, e
  `afirmar.saída` falha avisando que só funciona em `gandr testar`.
- `gandr testar`: os testes são coletados e rodam depois do arquivo inteiro,
  cada um com o seu limite de passos; as funções com `@teste` do arquivo também
  rodam.

## `gandr testar`

```
gandr testar                               # procura *.teste.gandr na pasta atual
gandr testar exemplos/testes               # arquivos ou pastas
gandr testar --filtro fatorial             # só testes cujo nome contém o texto
gandr testar --formato junit --saida relatorio.xml
gandr testar --formato tap                 # também: json
gandr testar --cobertura                   # resumo por arquivo e cobertura.lcov
gandr testar --lcov cobertura/lcov.info    # caminho do LCOV (liga a cobertura)
gandr testar --passos 1000000              # limite de passos de cada teste
gandr testar --limite-tempo 2000           # tempo máximo de cada teste, em ms
gandr testar --observar                    # roda de novo a cada .gandr salvo
```

Sem arquivos na linha de comando, a seção `[testes]` do `pacote.toml` mais
próximo diz onde procurar, e dá os limites padrão (a linha de comando vence):

```toml
[testes]
pastas = ["testes"]
limite_tempo_ms = 2000
passos = 1000000
```

O teste que passa do tempo falha com "o teste passou do limite de tempo de
2000 ms" e os seguintes continuam. O modo observar confere a data dos
arquivos `.gandr` e do `pacote.toml` das pastas a cada 300 ms.

O código de saída é 1 quando algum teste falha, algum arquivo não compila ou
nenhum arquivo de teste é encontrado. A cobertura conta as linhas executadas
pelos testes nos arquivos importados (os próprios `*.teste.gandr` ficam de
fora do relatório quando há outros arquivos). O LCOV traz as linhas (`DA`),
as funções com o número de chamadas (`FN`/`FNDA`) e os ramos (`BRDA`) de
`se`/`senão`, `enquanto`, `para` e `escolha`, deduzidos das contagens das
linhas (o ramo de um bloco vazio sai como `-` quando não dá para deduzir).
`fazer`/`repita` ainda não entram nos ramos. `afirmar.saída` roda o programa
numa máquina virtual separada, e as linhas dele não entram na cobertura.

## Exercícios

`gandr exercicio novo maior` cria uma pasta de exemplo. O formato do
`exercicio.toml`:

```toml
titulo = "Soma de uma lista de números"
nivel = "algoritmos1"                    # opcional
enunciado = """..."""                    # ou enunciado_arquivo = "enunciado.md"
arquivo_inicial = """..."""              # ou arquivo_inicial_arquivo = "inicial.gandr" (opcional)
funcoes_proibidas = ["somar"]            # opcional
desconto_funcao_proibida = 3             # opcional; sem ele, a nota é zero
limite_passos = 100000                   # opcional; padrão 10 milhões
testes_gandr = "testes_resposta.gandr"   # opcional
peso_testes_gandr = 1                    # opcional; peso de cada teste em Gandr

[[teste]]
nome = "dois números"
entrada = "2\n3\n4\n"
saida = "7\n"
peso = 1                                 # opcional (padrão 1)
oculto = false                           # opcional (padrão false)
```

O leitor de TOML aceita textos básicos e literais (também os de várias linhas
com `"""` e `'''`), inteiros, reais, lógicos, listas, tabelas, tabelas em
linha, chaves pontuadas, `[[vetor de tabelas]]` e comentários. Erros dizem a
linha (código E2133).

O arquivo de `testes_gandr` importa a resposta do aluno como
`"resposta.gandr"`. Ao importar, o código de fora das funções da resposta roda
com a entrada do primeiro `[[teste]]`.

`gandr exercicio empacotar exercicio.toml [--saida exercicio.json]` gera o
JSON para o editor web, sem os testes ocultos:

```json
{"formato": "gandr-exercicio-1", "titulo": "...", "nivel": "algoritmos1",
 "enunciado": "...", "arquivo_inicial": "...", "funcoes_proibidas": [],
 "limite_passos": 100000,
 "testes": [{"nome": "...", "entrada": "...", "saida": "...", "peso": 1}]}
```

Campos opcionais ausentes viram `null` (ou lista vazia).

## `gandr corrigir`

```
gandr corrigir exercicio.toml respostas/
gandr corrigir exercicio.toml respostas/ --saida notas-turma-a --formato junit
```

Cada arquivo `.gandr` da pasta (e `.alg`, `.por`, `.delegua` e `.egua`,
traduzidos para Gandr) é uma resposta. O nome do aluno vem de um comentário `// aluno: Nome`
nas primeiras linhas, ou do nome do arquivo.

A resposta roda isolada:

- o nível do exercício é imposto: sem `#nível`, vale o do exercício; com um
  nível acima, a resposta é recusada (E2132). Respostas traduzidas de um
  dialeto usam sempre o nível do exercício;
- `importar ... de arquivos`, `de sistema` e importar outros arquivos são
  recusados (E2131): a entrada vem de `leia()` e a saída fica na memória;
- cada execução tem o limite de passos do exercício: um laço infinito vira um
  teste falho por limite;
- funções proibidas (E2130) são achadas na árvore sintática: chamadas e métodos
  com aquele nome. Uma função que a própria resposta declara com aquele nome não
  conta, e um nome dentro de comentário ou texto também não;
- erro de compilação dá nota zero, com o diagnóstico no relatório.

A nota vai de 0 a 10, proporcional ao peso dos testes que passaram. A saída é
comparada exatamente; se não bater, espaços e tabulações no fim das linhas e a
quebra de linha no fim do texto são tolerados (nada mais: espaço no começo da
linha ou linha em branco a mais contam como diferença).

Na pasta de saída (padrão: `correcao/`, ao lado da pasta de respostas):

- `notas.csv`: aluno, arquivo, nota, testes passados, total, observações
  (separado por vírgulas, nota com ponto decimal);
- `relatorios/<arquivo>.md`: testes que passaram, os que falharam com entrada,
  saída esperada e saída obtida (só o nome nos ocultos), e os diagnósticos;
- `correcao.xml` (JUnit) ou `correcao.tap` (TAP), com `--formato`.

As respostas são corrigidas em paralelo. As 40 respostas de
`exemplos/exercicios/soma/` (240 execuções) levam entre 30 e 70 ms numa máquina de 4 núcleos.
