# Testes, cobertura e corretor automático

Este guia descreve o módulo `testes`, o comando `gandr testar` e o corretor
de exercícios (`gandr exercicio` e `gandr corrigir`), das seções 12.5 e 13 da
especificação.

## O módulo `testes`

```gandr
importar { teste, grupo, afirmar, antesDeCada } de testes;
importar { fatorial } de "calculadora";

grupo("fatorial", função() {
    teste("de 0", função() { afirmar.igual(fatorial(0), 1); });
    teste.parametrizado("conhecidos", [(3, 6), (5, 120)], função(n, esperado) {
        afirmar.igual(fatorial(n), esperado);
    });
});

@teste
função testeRaiz() {
    afirmar.aproximado(raiz(2), 1.41421, tolerância: 1e-5);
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
  rodam. Os testes rodam isolados: `arquivos` grava e lê só na memória (nada
  chega ao disco), `sistema.variável` dá `nulo`, `tempo.dormir` só adianta o
  relógio, sem esperar, e o sorteio começa sempre da mesma semente.

## `gandr testar`

```
gandr testar                               # procura *.teste.gandr na pasta atual
gandr testar exemplos/testes               # arquivos ou pastas
gandr testar --filtro fatorial             # só testes cujo nome contém o texto
gandr testar --filtro "=fatorial > de 0 e de 1" --filtro "=média > de três notas"
                                           # = exige o nome completo; repetir soma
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

No formato `json`, cada teste traz `local_arquivo` e `local_linha`, a linha
onde ele está escrito; `arquivo` e `linha` dizem onde falhou. É o que o
editor e o VS Code usam para ir até o teste e para repetir só os que falharam
(um `--filtro =nome` por teste).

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
limite_tempo_ms = 2000                   # opcional; tempo de cada teste (padrão 2000 ms)
limite_memoria_mb = 256                  # opcional; memória de cada teste (padrão 256 MiB)
testes_gandr = "testes_resposta.gandr"   # opcional
peso_testes_gandr = 1                    # opcional; peso de cada teste em Gandr
modo_prova = false                       # opcional; veja "Modo prova"
modulos_permitidos = ["matemática"]      # opcional; só estes módulos podem ser importados
pacotes_permitidos = ["cores"]           # opcional; pacotes do pacote.toml da pasta (docs/pacotes.md)
# [[criterio]] (opcional): rubrica, veja "Rubrica"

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

Campos opcionais ausentes viram `null` (ou lista vazia). O campo `modo_prova`
só aparece, como `true`, quando o exercício está em modo prova.

## `gandr corrigir`

```
gandr corrigir exercicio.toml respostas/
gandr corrigir exercicio.toml respostas/ --saida notas-turma-a --formato junit
gandr corrigir exercicio.toml respostas/ --similaridade=0.85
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
- cada execução tem os limites de passos, de tempo e de memória do exercício:
  um laço infinito, uma espera longa (`tempo.dormir(100000)`) ou uma estrutura
  que só cresce vira um teste falho por limite, e a turma não trava. Os testes
  em Gandr rodam juntos, com dez vezes o limite de um teste;
- a resposta roda num ambiente isolado: nada de disco (E3064), rede ou
  variáveis do sistema; `tempo.dormir` só adianta o relógio, sem esperar, e o
  sorteio começa sempre da mesma semente (a mesma resposta tem sempre a mesma
  nota). Módulos de rede, como qualquer módulo que não é da biblioteca padrão,
  são recusados (E2131);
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

### Rubrica

Com uma ou mais tabelas `[[criterio]]`, a nota vem da rubrica: cada critério
tem um `nome`, um `peso` (padrão 1) e uma forma de avaliar:

```toml
[[criterio]]
nome = "Casos comuns"
peso = 4
testes = ["três positivos", "um número só"]   # fração (pelo peso) destes testes; [] = todos

[[criterio]]
nome = "Sem a função máximo"
peso = 2
sem_funcoes_proibidas = true                   # tudo ou nada

[[criterio]]
nome = "Compila"
compila = true                                 # tudo ou nada

[[criterio]]
nome = "Legibilidade e nomes"
peso = 2
manual = true                                  # o professor avalia
```

A nota é 10 vezes a soma de peso vezes resultado, dividida pela soma dos
pesos. Um critério manual entra na soma dos pesos e vale zero até o professor
avaliar: o relatório mostra quantos pontos ele vale ("a avaliar (até 2,0)") e
a planilha avisa "falta avaliar à mão". O relatório de cada aluno ganha a
tabela da rubrica (critério, peso, resultado e pontos). Com o critério
`sem_funcoes_proibidas`, usar uma função proibida tira só os pontos dele (sem
o zero nem o desconto de `desconto_funcao_proibida`). Uma resposta recusada
continua com zero.

### Modo prova

Com `modo_prova = true` (e o `nivel`, que passa a ser obrigatório):

- o nível é travado: uma resposta que declara qualquer outro `#nível`, acima
  ou abaixo, é recusada (E2132);
- `modulos_permitidos` (também fora da prova) limita os módulos que a resposta
  pode importar; um módulo fora da lista é recusado (E2131). Lista vazia: nenhum
  módulo;
- cada correção acrescenta uma linha por resposta a `prova.log`, na pasta de
  saída: horário (UTC), aluno, arquivo, SHA-256 do arquivo entregue, nota e
  testes que passaram, separados por tabulação. O relatório de cada aluno
  mostra o mesmo SHA-256, para conferir depois que a resposta corrigida é a que
  foi entregue (`sha256sum resposta.gandr`);
- a ajuda da IA some da IDE e do editor web: os botões não são montados e o
  app recusa qualquer envio antes de abrir conexão, até fechar. O JSON
  empacotado leva `"modo_prova": true`, a IDE anota em `prova.log` (na pasta de
  dados do app) o horário e o exercício com a IA desligada, e a resposta baixada
  traz a linha `// ia: desligada (modo prova)`. O app também entra em modo prova
  com `--prova` ou `GANDR_PROVA=1`, para o laboratório abrir assim.

`exemplos/exercicios/prova_maior/` é uma prova de exemplo com oito respostas
e rubrica.

### Similaridade

`gandr similaridade respostas/` compara todas as respostas de um exercício duas
a duas, e `gandr corrigir ... --similaridade` faz o mesmo junto com a correção.

```
gandr similaridade respostas/
gandr similaridade respostas/ --limite 0.7 --base modelo.gandr --saida relatorio.html
gandr similaridade respostas/ --saida json > pares.json
gandr corrigir exercicio.toml respostas/ --similaridade=0.85
```

Três medidas, todas resistentes aos disfarces mais comuns:

- **tokens**: o código vira uma sequência de tokens normalizados (todo nome
  vira o mesmo símbolo, números e textos viram literais genéricos, comentários,
  espaços, `;` e a diretiva `#nível` somem, `var` e `const` se igualam, e
  `para`, `enquanto` e `repita` viram um mesmo "laço"). Os trechos em comum são
  achados por ladrilhos (Greedy String Tiling, como no JPlag), com no mínimo 8
  tokens; a medida é a fração dos tokens das duas respostas coberta por eles.
  Trocar nomes ou reescrever comentários não muda nada;
- **winnowing**: impressões digitais de sequências de 5 tokens, escolhidas por
  janelas, como no MOSS. Pega cópias em pedaços espalhados;
- **estrutura**: a árvore sintática de cada função vira uma sequência de nós
  (sem nomes nem valores), com `para i de 1 até n` reescrito como o `enquanto`
  equivalente, `x = x + 1`, `x += 1` e `x++` igualados e `<`, `>`, `<=` e `>=`
  vistos como uma comparação de ordem. As funções são comparadas como um
  conjunto, então mudar a ordem delas no arquivo não esconde nada.

A semelhança do par é a média das duas medidas mais altas (uma resposta que não
compila só tem as duas primeiras). Com as respostas de
`exemplos/exercicios/notas/respostas/`, a cópia com nomes trocados e a cópia
com as funções em outra ordem dão 100%, a que trocou o `para` por `enquanto`
fica perto de 90%, e as respostas escritas separadamente ficam abaixo de 25%.

O código dado pelo professor não conta: `--base modelo.gandr` (no `corrigir`,
o `arquivo_inicial` do exercício, a menos que `--base` diga outro) é
descontado de todas as respostas, nas três medidas.

Relatórios:

- texto na tela (padrão), JSON (`--saida pares.json`, formato
  `gandr-similaridade-1`, com as três medidas e as linhas de cada trecho) ou
  HTML autocontido (`--saida relatorio.html`): a tabela dos pares, do mais
  parecido ao menos, e, para cada par, os dois códigos lado a lado com os
  trechos coincidentes realçados na mesma cor dos dois lados;
- no `corrigir`: `similaridade.html`, `similaridade.md` e `similaridade.csv`
  (`similaridade,aluno_a,arquivo_a,aluno_b,arquivo_b,revisao,tokens,winnowing,estrutura`).
  A coluna `revisao` é do professor: o que ele escreve nela é mantido quando a
  correção roda de novo na mesma pasta.

Semelhança não é prova de cópia: em exercícios curtos, soluções escritas
separadamente costumam ficar parecidas, e todos os relatórios dizem isso. A
lista é um indício para o professor olhar, nunca uma conclusão.

### Nas turmas do Gandr

`gandr turmas servir` leva o editor e o corretor para as turmas do próprio
Gandr: o aluno abre a atividade na página da turma, resolve, clica em
Entregar e a nota sai na hora, com prazo, tentativas e desconto do atraso. O
guia passo a passo está em [`turmas.md`](turmas.md). Com `entregas` no
`turmas.toml`, as entregas ficam guardadas em `entregas/<exercício>/`, prontas para o
`gandr corrigir` e o `gandr similaridade`.

As respostas são corrigidas em paralelo. As 40 respostas de
`exemplos/exercicios/soma/` (240 execuções) levam entre 30 e 70 ms numa máquina de 4 núcleos.
