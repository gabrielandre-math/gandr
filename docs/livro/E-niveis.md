# Apêndice E. Níveis por disciplina

> **Objetivos.** Entender a diretiva `#nivel`; saber o que cada nível libera;
> e, para o professor, criar níveis próprios para uma turma.

## E.1 Para que servem

Uma linguagem completa tem recursos que o estudante de primeiro período ainda
não viu e que, usados sem entender, atrapalham mais do que ajudam: uma
função anônima copiada da internet, uma classe numa lista de laços. A
diretiva `#nivel`, na primeira linha do arquivo, diz até onde o programa pode
ir. O compilador **não esconde** o recurso: diz que ele existe e em que
disciplina será visto.

```gandr erro
#nivel algoritmos1
var v = [3, 1, 2];
escreva(v.mapear(x => x * 2));
```

```erro
erro[E2050]: função anônima não faz parte de Algoritmos 1
 --> programa.gandr:3:18
  |
3 | escreva(v.mapear(x => x * 2));
  |                  ^^^^^^^^^^ recurso de Algoritmos 2
  |
  = explicação: o arquivo declara `#nivel algoritmos1`; função anônima existe no Gandr e faz parte de Algoritmos 2
  = saiba mais: gandr explicar E2050

1 erro encontrado; o programa não foi executado.
```

Sem a diretiva, o arquivo não tem restrição de nível. Os níveis são
cumulativos: cada um libera tudo o que os anteriores liberam.

## E.2 Os níveis

| Nível | Disciplina | O que libera |
|---|---|---|
| `algoritmos1` | Algoritmos 1 | variáveis, tipos básicos, operadores, `se`, `escolha`, laços, `escreva` e `leia`, vetores, funções; tipos podem ser omitidos; métodos básicos de texto |
| `algoritmos2` | Algoritmos 2 | matrizes, dicionários, conjuntos, tuplas, recursão, funções anônimas e de ordem superior, texto avançado (`dividir`, `substituir`, `fatiar`...) |
| `poo` | Programação Orientada a Objetos | classes, `novo`, visibilidade, herança, interfaces, genéricos, operadores, exceções, registros, enumerações, módulos; tipos obrigatórios em parâmetros e campos |
| `estruturas` | Estruturas de Dados | os módulos `estruturas` e `algoritmos` e a visualização |
| `completo` | | tudo, sem restrição |

As quatro partes deste livro seguem a mesma divisão: Algoritmos 1 (capítulos
1 a 6), Algoritmos 2 (7 a 13), POO (14 a 23) e Estruturas de Dados (24 a 29).

## E.3 Exemplos de recusa

Recursão é de Algoritmos 2:

```gandr erro
#nivel algoritmos1
funcao soma(n: inteiro): inteiro {
    se n == 0 {
        retorna 0;
    }
    retorna n + soma(n - 1);
}

escreva(soma(4));
```

```erro
erro[E2050]: recursão não faz parte de Algoritmos 1
 --> programa.gandr:6:17
  |
6 |     retorna n + soma(n - 1);
  |                 ^^^^ recurso de Algoritmos 2
  |
  = explicação: o arquivo declara `#nivel algoritmos1`; recursão existe no Gandr e faz parte de Algoritmos 2
  = saiba mais: gandr explicar E2050

1 erro encontrado; o programa não foi executado.
```

Texto avançado também:

```gandr erro
#nivel algoritmos1
var s = "maçã,banana,uva";
escreva(s.dividir(","));
```

```erro
erro[E2050]: o método de texto `dividir` não faz parte de Algoritmos 1
 --> programa.gandr:3:11
  |
3 | escreva(s.dividir(","));
  |           ^^^^^^^ recurso de Algoritmos 2
  |
  = explicação: o arquivo declara `#nivel algoritmos1`; o método de texto `dividir` existe no Gandr e faz parte de Algoritmos 2
  = saiba mais: gandr explicar E2050

1 erro encontrado; o programa não foi executado.
```

Classes são de POO:

```gandr erro
#nivel algoritmos2
classe Ponto {
    x: inteiro = 0;
    y: inteiro = 0;
}

var p = novo Ponto();
escreva(p.x, p.y);
```

```erro
erro[E2050]: classe não faz parte de Algoritmos 2
 --> programa.gandr:2:8
  |
2 | classe Ponto {
  |        ^^^^^ recurso de Programação Orientada a Objetos
  |
  = explicação: o arquivo declara `#nivel algoritmos2`; classe existe no Gandr e faz parte de Programação Orientada a Objetos
  = saiba mais: gandr explicar E2050

erro[E2050]: `novo` não faz parte de Algoritmos 2
 --> programa.gandr:7:14
  |
7 | var p = novo Ponto();
  |              ^^^^^ recurso de Programação Orientada a Objetos
  |
  = explicação: o arquivo declara `#nivel algoritmos2`; `novo` existe no Gandr e faz parte de Programação Orientada a Objetos
  = saiba mais: gandr explicar E2050

2 erros encontrados; o programa não foi executado.
```

A partir de `poo`, parâmetros precisam do tipo escrito, como a disciplina
cobra:

```gandr erro
#nivel poo
funcao dobro(n) {
    retorna n * 2;
}

escreva(dobro(4));
```

```erro
erro[E2013]: o parâmetro `n` precisa de tipo
 --> programa.gandr:2:14
  |
2 | funcao dobro(n) {
  |              ^ sem tipo
  |
  = explicação: a partir do nível poo, parâmetros sempre têm o tipo escrito
  = sugestão: escreva `n: inteiro` (ou o tipo certo)
  = saiba mais: gandr explicar E2013

1 erro encontrado; o programa não foi executado.
```

E os módulos de estruturas prontas só entram em Estruturas de Dados, para que
o aluno escreva a sua própria pilha antes de usar a da biblioteca:

```gandr erro
#nivel poo
importar { Pilha } de estruturas;

var p = novo Pilha<inteiro>();
p.empilhar(1);
escreva(p.tamanho());
```

```erro
erro[E2050]: o módulo `estruturas` não faz parte de Programação Orientada a Objetos
 --> programa.gandr:2:23
  |
2 | importar { Pilha } de estruturas;
  |                       ^^^^^^^^^^ recurso de Estruturas de Dados
  |
  = explicação: o arquivo declara `#nivel poo`; o módulo `estruturas` existe no Gandr e entra na disciplina de Estruturas de Dados, depois que a turma já implementou essas estruturas à mão
  = sugestão: escreva a sua própria classe (é o exercício deste nível) ou declare `#nivel estruturas` no topo do arquivo
  = saiba mais: gandr explicar E2050

1 erro encontrado; o programa não foi executado.
```

O mesmo programa, no nível certo:

```gandr
#nivel estruturas
importar { Pilha } de estruturas;

var p = novo Pilha<inteiro>();
p.empilhar(1);
escreva(p.tamanho());
```

```saida
1
```

## E.4 Níveis próprios da turma (para o professor)

O `pacote.toml` mais próximo do programa (na mesma pasta ou numa pasta acima)
pode definir o nível padrão da turma e níveis próprios. `gandr novo turma
pasta` cria um modelo:

```toml
[turma]
nome = "turma"
nivel = "algoritmos1"

[niveis.sem-ordenar]
base = "algoritmos1"
descricao = "Lista de ordenação: implemente a ordenação com laços e comparações."
proibidos = ["ordenar", "ordenarPor"]

[niveis.recursao]
base = "algoritmos1"
descricao = "Algoritmos 1 com recursão liberada."
permitidos = ["recursão"]
```

- `nivel` vale para os programas que não declaram `#nivel`.
- Cada nível próprio parte de uma `base`, libera recursos em `permitidos`
  (com os nomes das mensagens E2050, como `"recursão"`) e recusa funções e
  métodos em `proibidos` (erro E2150).
- O programa escolhe com `#nivel sem-ordenar`, e `gandr executar --nível
  sem-ordenar programa.gandr` impõe o nível a todos os arquivos.

O verificador, o servidor de linguagem do editor, o depurador e o corretor
aplicam os mesmos níveis. No corretor, o nível do exercício é imposto a todas
as respostas (apêndice F).

## Resumo

- `#nivel` limita a linguagem ao que a disciplina já viu, sem esconder o que
  existe.
- `algoritmos1`, `algoritmos2`, `poo`, `estruturas` e `completo` são
  cumulativos.
- O professor cria níveis próprios no `pacote.toml` da turma.
