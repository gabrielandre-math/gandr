# Material de terceiros: Delégua

Esta pasta guarda programas de teste copiados da Delégua e dos seus dialetos,
usados como suíte de conformidade dos tradutores de Delégua, VisuAlg e Portugol
Studio do Gandr (`crates/gandr_dialetos`). Nenhum código Rust do Gandr foi copiado ou
derivado da Delégua: daqui só vêm os programas de exemplo e as saídas que os
testes originais esperam.

## Origem

| Pasta | Repositório | Commit | Arquivos de teste |
|---|---|---|---|
| `conformidade/visualg` | https://github.com/DesignLiquido/visualg | `20a731a5ebc9b597d61fb91aba79091210e2f0d2` | `testes/*.test.ts` |
| `conformidade/portugol-studio` | https://github.com/DesignLiquido/portugol-studio | `f94a91982dc288a3b5f785c8111b896530a22cc2` | `testes/*.test.ts` |
| `conformidade/delegua` | https://github.com/DesignLiquido/delegua | `585649989048fdfdfedebaaa6ae35b8bd5d7fc0c` | `testes/interpretador/interpretador.test.ts` |

O núcleo da Delégua, no mesmo commit, também foi consultado para conferir o
comportamento esperado das saídas dos dialetos (por exemplo, `aleatorioEntre`
em `fontes/bibliotecas/biblioteca-global.ts`).

## Licença

Todo o material é da Design Líquido, sob a licença MIT:

- `LICENSE`: licença do repositório da Delégua;
- `LICENSE-visualg`: licença do repositório do dialeto VisuAlg;
- `LICENSE-portugol-studio`: licença do repositório do dialeto Portugol Studio;
- `NOTICE`: o aviso de origem e de copyright de cada parte.

## Formato

Cada programa `NNN_nome.alg`, `NNN_nome.por` ou `NNN_nome.delegua` tem, ao lado:

- `.entrada`: o que o programa lê (as respostas simuladas do teste original ou,
  quando o teste não tinha respostas, uma sequência de números gerada para o
  programa poder rodar);
- `.saida`: o que o programa traduzido escreve;
- `.falha`: no lugar da saída, quando o programa é inválido e a tradução ou a
  execução precisa falhar (o arquivo guarda o código de erro que o Gandr dá).

`pendentes.txt` lista os programas que ainda não passam, com o motivo. A suíte
(`crates/gandr_dialetos/tests/conformidade.rs`) pula esses arquivos. Programas
que sorteiam números rodam com a semente fixa.

## Números

| | VisuAlg | Portugol Studio | Delégua |
|---|---|---|---|
| Programas portados | 112 | 140 | 114 |
| Saída conferida com a expectativa da Delégua | 18 | 8 | 60 |
| Saída com diferença intencional (lista abaixo) | 2 | 5 | 2 |
| Saída gerada pelo tradutor e revisada por amostragem | 71 | 91 | 0 |
| Programas inválidos que precisam falhar | 16 | 31 | 8 |
| Pendentes | 5 | 5 | 44 |

A maioria dos testes originais verifica só o analisador sintático, o
formatador ou o lexador, sem saída esperada; nesses casos a `.saida` foi gerada
pela tradução. Dois testes do Portugol Studio que só analisam a sintaxe acessam
`numeros[5]` num vetor de 5 posições; no Gandr isso é erro de execução, então
eles passaram a esperar a falha.

Do núcleo da Delégua vieram os testes do interpretador cujo programa é um
texto fixo e cuja saída o teste diz por inteiro (ou que esperam um erro): 199
dos 292 testes desse arquivo. Entraram todos os que passam (70) e, entre os
que não passam, um programa por grupo de testes (44), para registrar o que o
tradutor ainda não cobre: formatação com `%`, membros estáticos, abstratos,
privados e acessores de classe, interfaces, herança múltipla, sobrecarga de
operadores, espalhamento, incremento como expressão (`x++` dentro de outra
expressão), índices negativos, `!` com números, lista compreensão, extensões de
tipo e várias funções e métodos novos da biblioteca. Nos pendentes, a `.saida`
já traz a expectativa original (ou a `.falha`, quando a Delégua acusa erro).
Programas que só passavam por um erro de sintaxe do tradutor, e não pelo erro
que o teste original espera, ficaram entre os pendentes.

## Diferenças intencionais

- VisuAlg, `018_para_aninhado`: a saída é a mesma; o teste original junta as
  linhas escritas de outro jeito.
- VisuAlg, `026_uma_casa_decimal_dez_espacos_a_frente`: `escreva(x:10:1)` alinha
  o número à direita na largura total, como o VisuAlg faz.
- Portugol Studio, `003`, `004`, `009`, `017` e `022`: o `escreva` do Portugol
  Studio junta os argumentos sem espaço e escreve reais com casa decimal
  (`10.0`); a Delégua acrescenta um espaço depois de cada argumento e escreve
  `10`.
- Delégua, `011_chamada_de_funcao_com_retorno_de_vetor`: o Gandr escreve os
  textos dentro de um vetor entre aspas duplas (`[1, 2, "3"]`); a Delégua usa
  aspas simples nesse teste e aspas duplas em outros.
- Delégua, `070_para_cada_em_texto_itera_sobre_caracteres`: no Gandr, percorrer
  um texto dá caracteres, que aparecem sem aspas num vetor (`[a, b, c]`); a
  Delégua dá textos de uma letra (`['a', 'b', 'c']`).
