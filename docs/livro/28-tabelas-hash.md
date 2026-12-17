# Capítulo 28. Tabelas hash

> **Objetivos.** Entender como uma tabela hash encontra uma chave em tempo
> constante; escrever uma função de espalhamento; tratar colisões por
> encadeamento e por endereçamento aberto; e saber o papel do fator de carga.

## 28.1 O problema

Guardar pares chave e valor (nome e telefone, palavra e contagem, placa e
dono) e achar o valor de uma chave depressa. As opções que já vimos:

| Estrutura | Buscar | Inserir |
|---|---|---|
| vetor desordenado | O(n) | O(1) |
| vetor ordenado | O(log n) | O(n) |
| árvore AVL | O(log n) | O(log n) |
| **tabela hash** | **O(1) em média** | **O(1) em média** |

A ideia da tabela hash é transformar a chave diretamente numa posição de um
vetor. Se a chave `"ana"` vira o número 4, o valor de `"ana"` fica na posição
4, e buscá-lo é um único acesso.

## 28.2 A função de espalhamento

A **função de espalhamento** (função hash) recebe a chave e devolve um
inteiro entre 0 e `m - 1`, onde `m` é o número de posições (os **baldes**).
Para textos, a escolha clássica trata a palavra como um número na base 31:

```gandr
funcao espalhar(s: texto, m: inteiro): inteiro {
    var h = 0;
    para cada c em s {
        h = (h * 31 + c.codigo()) % m;
    }
    retorna h;
}

para cada nome em ["ana", "bia", "caio", "davi", "eva", "nan"] {
    escreva(nome, "->", espalhar(nome, 7));
}
```

```saida
ana -> 5
bia -> 6
caio -> 3
davi -> 0
eva -> 2
nan -> 5
```

Uma boa função de espalhamento é rápida, sempre dá o mesmo resultado para a
mesma chave e **espalha** as chaves por todos os baldes. Repare que `"ana"` e
`"nan"` caíram no mesmo balde: é uma **colisão**, o assunto da próxima seção.
Aqui foi coincidência de `m = 7` (com `m = 11` elas vão para 1 e 4). Se a
função apenas somasse os códigos das letras, as duas colidiriam para qualquer
`m`, assim como todos os anagramas; o fator 31 faz a posição de cada letra
importar.

## 28.3 Colisões e encadeamento

Com mais chaves possíveis do que baldes, colisões são inevitáveis. Na solução por **encadeamento**, cada balde guarda um vetor
(ou uma lista ligada) com todos os pares que caíram ali. Buscar é calcular o
balde e procurar só dentro dele. `@visualizar(como: "tabela_hash")` desenha
os baldes:

```gandr
@visualizar(como: "tabela_hash")
classe Tabela {
    baldes: (texto, inteiro)[][] = [];

    construtor(m: inteiro) {
        isto.baldes = vetor(m, []);
    }

    balde(chave: texto): inteiro {
        var h = 0;
        para cada c em chave {
            h = (h * 31 + c.codigo()) % tamanho(isto.baldes);
        }
        retorna h;
    }

    inserir(chave: texto, valor: inteiro) {
        var b = isto.baldes[isto.balde(chave)];
        para i em 0..tamanho(b) {
            se b[i].0 == chave {
                b[i] = (chave, valor);
                retorna;
            }
        }
        b.adicionar((chave, valor));
    }

    obter(chave: texto): inteiro? {
        para cada par em isto.baldes[isto.balde(chave)] {
            se par.0 == chave {
                retorna par.1;
            }
        }
        retorna nulo;
    }
}

var t = novo Tabela(5);
t.inserir("ana", 31);
t.inserir("bia", 22);
t.inserir("caio", 45);
t.inserir("davi", 19);
t.inserir("ana", 32);
desenhar(t);
escreva(t.obter("caio"), t.obter("zeca"));
```

```saida
┌───┐
│ 0 │──▶ "bia": 22 ──▶ "davi": 19
├───┤
│ 1 │ ∅
├───┤
│ 2 │──▶ "caio": 45
├───┤
│ 3 │ ∅
├───┤
│ 4 │──▶ "ana": 32
└───┘
45 nulo
```

Se as `n` chaves se espalham bem por `m` baldes, cada balde tem em média
`n / m` pares. Essa razão é o **fator de carga** α. Buscar custa O(1 + α):
enquanto α for limitado por uma constante, é O(1).

## 28.4 Redimensionar

Para manter α pequeno, a tabela **cresce**: quando α passa de um limite
(0,75 é comum), cria um vetor com o dobro de baldes e reinsere todos os pares,
porque o balde de cada chave depende de `m`. Esse passo custa O(n), mas
acontece cada vez mais raramente; distribuído pelas inserções, o custo
**amortizado** continua O(1), como no `adicionar` de um vetor.

## 28.5 Endereçamento aberto

A outra solução para colisões é não usar listas: cada balde guarda no máximo
um par, e se o balde da chave está ocupado, tenta-se o seguinte (**sondagem
linear**), dando a volta no fim do vetor. A busca segue o mesmo caminho até
achar a chave ou um balde vazio. Remover exige deixar uma marca (uma
**lápide**) para não interromper o caminho de outras chaves. O endereçamento
aberto aproveita melhor a memória, mas piora rápido quando a tabela enche, por
isso ela dobra antes de ficar meio cheia.

O módulo `estruturas` traz as duas versões, `TabelaHash` e
`TabelaHashAberta`, com a mesma interface e com um contador de colisões:

```gandr
#nivel estruturas
importar { TabelaHash, TabelaHashAberta } de estruturas;

var enc = novo TabelaHash<texto, inteiro>(5);
var abe = novo TabelaHashAberta<texto, inteiro>(16);
para cada (i, nome) em ["ana", "bia", "caio", "davi", "eva", "fábio"].enumerar() {
    enc[nome] = i;
    abe[nome] = i;
}
desenhar(enc);
escreva("encadeamento:", enc.colisoes, "colisões");
escreva("aberto:", abe.colisoes, "colisões");
escreva(abe["eva"], abe.contem("gil"));
```

```saida
┌───┐
│ 0 │──▶ "bia": 1 ──▶ "davi": 3
├───┤
│ 1 │ ∅
├───┤
│ 2 │──▶ "caio": 2 ──▶ "fábio": 5
├───┤
│ 3 │ ∅
├───┤
│ 4 │──▶ "ana": 0
├───┤
│ 5 │ ∅
├───┤
│ 6 │──▶ "eva": 4
├───┤
│ 7 │ ∅
├───┤
│ 8 │ ∅
├───┤
│ 9 │ ∅
└───┘
encadeamento: 2 colisões
aberto: 4 colisões
4 falso
```

## 28.6 O dicionário da linguagem

O `dicionario` de Gandr já é uma tabela hash, com chaves de texto, números,
lógicos e tuplas. No dia a dia, use-o; escrever a sua tabela serve para
entender o que acontece por dentro e por que `d[chave]` não fica mais lento
quando o dicionário cresce:

```gandr
var vetores = {100: [0], 1000: [0], 10000: [0]};
var dicionarios: dicionario<inteiro, dicionario<inteiro, logico>> = {};
para cada n em [100, 1000, 10000] {
    vetores[n] = [i para cada i em 0..n];
    var d: dicionario<inteiro, logico> = {};
    para i em 0..n {
        d[i] = verdadeiro;
    }
    dicionarios[n] = d;
}

funcao buscaLinear(v: inteiro[], x: inteiro): logico {
    para cada y em v {
        se y == x {
            retorna verdadeiro;
        }
    }
    retorna falso;
}

contar operacoes(n) para n em [100, 1000, 10000] {
    buscaLinear(vetores[n], n - 1);
}
contar operacoes(n) para n em [100, 1000, 10000] {
    dicionarios[n].contem(n - 1);
}
```

```saida
contar operações (comparações + atribuições + acessos)
      n  operações
    100        201  █
   1000       2001  ████
  10000      20001  ████████████████████████████████████████
ordem de crescimento estimada: O(n), linear
contar operações (comparações + atribuições + acessos)
      n  operações
    100          1  ████████████████████████████████████████
   1000          1  ████████████████████████████████████████
  10000          1  ████████████████████████████████████████
ordem de crescimento estimada: O(1), constante
```

## Exercícios resolvidos

**R28.1** Conte a frequência das palavras de uma frase e mostre as três mais
frequentes.

```gandr
var frase = "o rato roeu a roupa do rei de roma e o rei riu do rato";
var freq: dicionario<texto, inteiro> = {};
para cada p em frase.dividir(" ") {
    freq[p] = freq.obter(p, 0) + 1;
}
var pares = [(p, n) para cada (p, n) em freq];
pares.ordenar((a, b) => b.1 - a.1);
para cada par em pares.fatiar(0, 3) {
    escreva(par.0, par.1);
}
```

```saida
o 2
rato 2
do 2
```

Há um empate (`rei` também aparece duas vezes): a ordenação é estável, então
entre empatados vale a ordem da primeira aparição.

**R28.2** Diga se há dois números num vetor cuja soma é `alvo`, em O(n), com
um conjunto dos números já vistos.

```gandr
funcao doisSomam(v: inteiro[], alvo: inteiro): logico {
    var vistos: conjunto<inteiro> = conjunto([]);
    para cada x em v {
        se vistos.contem(alvo - x) {
            retorna verdadeiro;
        }
        vistos.adicionar(x);
    }
    retorna falso;
}

escreva(doisSomam([8, 3, 11, 5, 2], 13));
escreva(doisSomam([8, 3, 11, 5, 2], 4));
```

```saida
verdadeiro
falso
```

## Exercícios propostos

1. Mostre duas chaves diferentes que colidem com a função de espalhamento
   deste capítulo para `m = 7`.
2. Acrescente à classe `Tabela` o método `remover(chave)`.
3. Acrescente o redimensionamento: quando o fator de carga passar de 0,75,
   dobre os baldes e reinsira tudo.
4. Implemente a sondagem linear à mão, com lápides na remoção.
5. Ache o primeiro caractere que não se repete num texto, em O(n).
6. Agrupe palavras que são anagramas umas das outras, usando como chave a
   palavra com as letras em ordem.

Exercícios com correção automática: `exercicios/estruturas/28_tabelas_hash`.

## Resumo

- Uma tabela hash transforma a chave numa posição com a função de
  espalhamento; buscar e inserir custam O(1) em média.
- Colisões são inevitáveis; resolva com encadeamento (um vetor por balde) ou
  endereçamento aberto (sondar o próximo balde).
- O fator de carga α = n / m precisa ficar limitado; a tabela dobra quando ele
  passa do limite, com custo amortizado O(1).
- O `dicionario` e o `conjunto` da linguagem já são tabelas hash.
