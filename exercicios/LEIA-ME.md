# Banco de exercícios

123 exercícios no formato do corretor (`gandr corrigir`), organizados por
disciplina e assunto, com os mesmos nomes de pasta citados no fim de cada
capítulo do livro-texto ([docs/livro](../docs/livro/LEIA-ME.md)).

## Como cada exercício está organizado

```texto
04_condicionais/02_triangulo/
├─ exercicio.toml        enunciado, nível, código inicial, testes públicos e ocultos
└─ professor/            NÃO distribua aos alunos
   ├─ gabarito.gandr     uma solução que tira 10
   └─ erradas/           respostas erradas típicas
      └─ nome.gandr      a primeira linha diz o que o corretor deve apontar
```

- A pasta de cada assunto tem o número do capítulo do livro. O gabarito só usa o
  que o livro mostrou até ali; quando a entrada pede algo de um capítulo
  posterior, a leitura já vem pronta no `arquivo_inicial`. Os testes conferem.
- `nivel` trava o nível da linguagem do exercício (`algoritmos1`, `algoritmos2`,
  `poo` ou `estruturas`): a resposta não pode usar recursos de um nível acima.
- Os testes chamados `exemplo N` são públicos (aparecem no editor web e no
  enunciado); os `oculto N` só contam na correção.
- Alguns exercícios limitam os passos (`limite_passos`) para recusar uma
  solução lenta demais, proíbem funções prontas (`funcoes_proibidas`) ou
  módulos (`modulos_permitidos`), como os de estruturas de dados escritas à mão.
- Cada resposta errada começa com `// espera: ...`, o trecho que o relatório do
  corretor precisa conter. O teste `crates/gandr_cli/tests/banco_exercicios.rs`
  corrige todos os gabaritos (todos tiram 10) e todas as respostas erradas
  (todas são recusadas por esse motivo) a cada `cargo test`.

## Como usar numa turma

1. Copie a pasta do exercício **sem** a subpasta `professor/`, ou gere o JSON
   para o editor web, que já sai sem os testes ocultos:

   ```texto
   gandr exercicio empacotar exercicios/poo/16_heranca/01_funcionarios/exercicio.toml
   ```

2. Junte as respostas dos alunos numa pasta (uma por arquivo `.gandr`; o nome
   do aluno vem de uma linha `// aluno: Nome` ou do nome do arquivo) e corrija:

   ```texto
   gandr corrigir exercicios/poo/16_heranca/01_funcionarios/exercicio.toml respostas/ --saida correcao/
   ```

   O corretor grava `notas.csv` e um relatório por aluno em `relatorios/`.
   Para conferir o próprio banco, corrija as respostas erradas de um exercício:

   ```texto
   gandr corrigir exercicios/poo/16_heranca/01_funcionarios/exercicio.toml exercicios/poo/16_heranca/01_funcionarios/professor/erradas
   ```

O apêndice F do livro ([F-corretor.md](../docs/livro/F-corretor.md)) explica
o formato do `exercicio.toml` em detalhe.

## Algoritmos 1 (42 exercícios)

**`algoritmos1/01_variaveis`** (capítulo 1: Primeiros programas e variáveis)

- `01_troca`: Troca de valores
- `02_retangulo`: Área e perímetro do retângulo
- `03_media_ponderada`: Média ponderada
- `04_conversao_temperatura`: Celsius para Fahrenheit

**`algoritmos1/02_tipos_e_operadores`** (capítulo 2: Tipos e operadores)

- `01_divisao_inteira`: Quociente e resto
- `02_digitos`: Soma dos dígitos de um número de três algarismos
- `03_segundos`: Horas, minutos e segundos
- `04_troco`: Notas do troco
- `05_imc`: Índice de massa corporal

**`algoritmos1/03_entrada_e_saida`** (capítulo 3: Entrada e saída)

- `01_saudacao`: Saudação
- `02_recibo`: Recibo
- `03_idade_em_dias`: Idade em dias
- `04_conta_dividida`: Conta dividida
- `05_cartao`: Cartão de visita

**`algoritmos1/04_condicionais`** (capítulo 4: Condicionais)

- `01_par_ou_impar`: Par ou ímpar
- `02_aprovacao`: Situação do aluno
- `03_maior_de_tres`: Maior de três
- `04_bissexto`: Ano bissexto
- `05_comparacao_reais`: Comparação de reais com tolerância
- `06_triangulo`: Tipo de triângulo
- `07_calculadora`: Calculadora
- `08_faixa_etaria`: Faixa etária
- `09_ordenar_tres`: Três números em ordem
- `10_dia_da_semana`: Dia da semana
- `11_tarifa`: Conta de luz

**`algoritmos1/05_lacos`** (capítulo 5: Laços de repetição)

- `01_soma_1_a_n`: Soma de 1 a n
- `02_tabuada`: Tabuada
- `03_soma_ate_zero`: Soma até o zero
- `04_fatorial`: Fatorial
- `05_alinhamento`: Tabela de preços
- `06_primo`: Número primo
- `07_fibonacci`: Sequência de Fibonacci
- `08_mdc`: MDC pelo algoritmo de Euclides
- `09_digitos_invertidos`: Número invertido
- `10_maior_e_menor`: Maior e menor de uma lista
- `11_quadrado`: Quadrado de asteriscos

**`algoritmos1/06_funcoes`** (capítulo 6: Funções)

- `01_area_circulo`: Função área do círculo
- `02_eh_par`: Função é par
- `03_potencia`: Potência com laço
- `04_conceito`: Função conceito
- `05_contar_divisores`: Quantidade de divisores
- `06_primos_ate_n`: Primos até n

## Algoritmos 2 (31 exercícios)

**`algoritmos2/07_vetores`** (capítulo 7: Vetores)

- `01_maior_valor`: Função maior de um vetor
- `02_inverter`: Vetor invertido
- `03_acima_da_media`: Acima da média
- `04_rotacionar`: Rotação à direita
- `05_remover_repetidos`: Remover repetidos
- `06_segundo_maior`: Segundo maior
- `07_soma_prefixos`: Somas acumuladas

**`algoritmos2/08_matrizes`** (capítulo 8: Matrizes)

- `01_transposta`: Matriz transposta
- `02_diagonais`: Somas das diagonais
- `03_multiplicacao`: Produto de matrizes
- `04_campo_minado`: Campo minado

**`algoritmos2/09_textos`** (capítulo 9: Textos)

- `01_palindromo`: Palíndromo
- `02_vogais`: Contar vogais
- `03_iniciais`: Iniciais do nome
- `04_cifra_de_cesar`: Cifra de César
- `05_contar_palavras`: Palavra mais longa

**`algoritmos2/10_dicionarios`** (capítulo 10: Dicionários, conjuntos e tuplas)

- `01_frequencia`: Frequência de palavras
- `02_agenda`: Agenda telefônica
- `03_anagramas`: Anagramas
- `04_notas_por_aluno`: Média por aluno

**`algoritmos2/11_recursao`** (capítulo 11: Recursão)

- `01_soma_digitos`: Soma dos dígitos (recursiva)
- `02_potencia_rapida`: Potência rápida
- `03_hanoi`: Torre de Hanói
- `04_permutacoes`: Permutações de um texto

**`algoritmos2/12_ordenacao_e_busca`** (capítulo 12: Ordenação e busca)

- `01_selecao`: Ordenação por seleção
- `02_insercao_decrescente`: Inserção em ordem decrescente
- `03_busca_binaria`: Busca binária
- `04_ordenar_por_nota`: Ordenar alunos por nota

**`algoritmos2/13_complexidade`** (capítulo 13: Complexidade de algoritmos)

- `01_dois_somam`: Dois números que somam o alvo
- `02_soma_de_intervalos`: Somas de intervalos
- `03_contar_operacoes`: Quantas comparações?

## Programação orientada a objetos (25 exercícios)

**`poo/14_classes`** (capítulo 14: Classes e objetos)

- `01_retangulo`: Classe Retângulo
- `02_conta_bancaria`: Conta bancária
- `03_ponto`: Ponto e distância
- `04_relogio`: Relógio

**`poo/15_encapsulamento`** (capítulo 15: Encapsulamento)

- `01_termometro`: Termômetro com validação
- `02_estoque`: Estoque com quantidade protegida
- `03_senha`: Senha com regras

**`poo/16_heranca`** (capítulo 16: Herança)

- `01_funcionarios`: Funcionários e gerentes
- `02_animais`: Animais
- `03_veiculos`: Veículos e pedágio

**`poo/17_polimorfismo`** (capítulo 17: Polimorfismo)

- `01_formas`: Área total de formas
- `02_pagamentos`: Formas de pagamento
- `03_expressoes`: Árvore de expressão

**`poo/18_interfaces`** (capítulo 18: Interfaces)

- `01_comparavel`: Produtos comparáveis
- `02_imprimivel`: Relatório de imprimíveis

**`poo/19_genericos`** (capítulo 19: Genéricos)

- `01_par`: Par genérico
- `02_pilha_generica`: Pilha genérica

**`poo/20_excecoes`** (capítulo 20: Exceções)

- `01_saque`: Saque com exceção própria
- `02_conversao`: Soma tolerante a erros
- `03_validacao`: Cadastro com validação

**`poo/21_padroes`** (capítulo 21: Padrões de projeto)

- `01_estrategia`: Estratégia de frete
- `02_observador`: Observador de temperatura

**`poo/22_solid`** (capítulo 22: Princípios SOLID)

- `01_aberto_fechado`: Aberto para extensão
- `02_responsabilidade_unica`: Uma responsabilidade por classe

**`poo/23_diagramas`** (capítulo 23: Diagramas: classes, fluxo e UML 2.5)

- `01_do_diagrama_ao_codigo`: Do diagrama ao código

## Estruturas de dados (25 exercícios)

**`estruturas/24_listas_ligadas`** (capítulo 24: Listas ligadas)

- `01_inverter`: Inverter uma lista ligada
- `02_remover_valor`: Remover todas as ocorrências
- `03_meio`: O meio da lista
- `04_intercalar`: Intercalar listas ordenadas
- `05_josefo`: Problema de Josefo

**`estruturas/25_pilhas_e_filas`** (capítulo 25: Pilhas e filas)

- `01_posfixa`: Calculadora pós-fixa
- `02_fila_com_duas_pilhas`: Fila com duas pilhas
- `03_fila_circular`: Fila circular de capacidade fixa
- `04_proximo_maior`: Próximo maior elemento
- `05_desfazer`: Desfazer e refazer

**`estruturas/26_arvores`** (capítulo 26: Árvores)

- `01_percursos`: Percursos de uma ABB
- `02_altura_e_folhas`: Altura e folhas
- `03_busca_com_profundidade`: Busca e profundidade
- `04_por_niveis`: Percurso por níveis
- `05_e_abb`: É uma árvore de busca?

**`estruturas/27_heaps`** (capítulo 27: Heaps e filas de prioridade)

- `01_heap_a_mao`: Heap mínimo à mão
- `02_k_menores`: Os k menores com a biblioteca
- `03_mediana_corrente`: Mediana corrente

**`estruturas/28_tabelas_hash`** (capítulo 28: Tabelas hash)

- `01_encadeamento`: Tabela hash com encadeamento
- `02_primeiro_unico`: Primeiro caractere sem repetição
- `03_anagramas`: Grupos de anagramas

**`estruturas/29_grafos`** (capítulo 29: Grafos)

- `01_bfs_distancias`: Distâncias por largura
- `02_componentes`: Componentes conexas
- `03_topologica`: Ordem das disciplinas
- `04_dijkstra`: Menor caminho com pesos

## Licença

Este banco de exercícios está sob a [CC BY-SA 4.0](LICENSE): você pode copiar, adaptar e imprimir para a sua turma, com o crédito a Gabriel André de Lima Silva e a mesma licença na versão adaptada.
