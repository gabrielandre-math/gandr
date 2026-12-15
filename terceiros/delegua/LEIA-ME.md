# Material de terceiros: Delégua

Esta pasta guarda programas de teste copiados dos dialetos da Delégua, usados
como suíte de conformidade dos tradutores de VisuAlg e de Portugol Studio do
Gandr (`crates/gandr_dialetos`). Nenhum código Rust do Gandr foi copiado ou
derivado da Delégua: daqui só vêm os programas de exemplo e as saídas que os
testes originais esperam.

## Origem

| Pasta | Repositório | Commit | Arquivos de teste |
|---|---|---|---|
| `conformidade/visualg` | https://github.com/DesignLiquido/visualg | `20a731a5ebc9b597d61fb91aba79091210e2f0d2` | `testes/*.test.ts` |
| `conformidade/portugol-studio` | https://github.com/DesignLiquido/portugol-studio | `f94a91982dc288a3b5f785c8111b896530a22cc2` | `testes/*.test.ts` |

O núcleo da Delégua (https://github.com/DesignLiquido/delegua, commit
`585649989048fdfdfedebaaa6ae35b8bd5d7fc0c`) foi consultado para conferir o
comportamento esperado das saídas.

## Licença

Todo o material é da Design Líquido, sob a licença MIT:

- `LICENSE`: licença do repositório da Delégua;
- `LICENSE-visualg`: licença do repositório do dialeto VisuAlg;
- `LICENSE-portugol-studio`: licença do repositório do dialeto Portugol Studio.

## Formato

Cada programa `NNN_nome.alg` ou `NNN_nome.por` tem, ao lado:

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

| | VisuAlg | Portugol Studio |
|---|---|---|
| Programas portados | 112 | 140 |
| Saída conferida com a expectativa da Delégua | 18 | 8 |
| Saída com diferença intencional (lista abaixo) | 2 | 5 |
| Saída gerada pelo tradutor e revisada por amostragem | 71 | 91 |
| Programas inválidos que precisam falhar | 16 | 31 |
| Pendentes | 5 | 5 |

A maioria dos testes originais verifica só o analisador sintático, o
formatador ou o lexador, sem saída esperada; nesses casos a `.saida` foi gerada
pela tradução. Dois testes do Portugol Studio que só analisam a sintaxe acessam
`numeros[5]` num vetor de 5 posições; no Gandr isso é erro de execução, então
eles passaram a esperar a falha.

## Diferenças intencionais

- VisuAlg, `018_para_aninhado`: a saída é a mesma; o teste original junta as
  linhas escritas de outro jeito.
- VisuAlg, `026_uma_casa_decimal_dez_espacos_a_frente`: `escreva(x:10:1)` alinha
  o número à direita na largura total, como o VisuAlg faz.
- Portugol Studio, `003`, `004`, `009`, `017` e `022`: o `escreva` do Portugol
  Studio junta os argumentos sem espaço e escreve reais com casa decimal
  (`10.0`); a Delégua acrescenta um espaço depois de cada argumento e escreve
  `10`.
