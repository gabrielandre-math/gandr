# Capítulo 10. Dicionários, conjuntos e tuplas

> **Objetivos.** Guardar pares chave e valor em dicionários; usar conjuntos
> para valores sem repetição; agrupar valores em tuplas e devolver vários
> resultados de uma função; e usar o `escolha` com padrões.

## 10.1 Dicionários

Um vetor associa posições (0, 1, 2...) a valores. Um **dicionário** associa
**chaves** de qualquer tipo comparável a valores: nomes a telefones, palavras
a contagens, códigos a produtos.

```gandr
var idades = {"Ana": 19, "Bia": 22};
idades["Caio"] = 20;
escreva(idades);
escreva(idades["Ana"], tamanho(idades));
idades["Ana"] = 20;
escreva(idades["Ana"]);
```

```saida
{"Ana": 19, "Bia": 22, "Caio": 20}
19 3
20
```

Atribuir a uma chave nova cria o par; a uma chave existente, troca o valor.
O dicionário guarda a ordem em que as chaves foram inseridas.

Ler uma chave que não existe é erro, e a mensagem sugere as duas maneiras de
se prevenir: testar antes com `contém` (ou `chave em d`) ou usar `obter` com
um valor padrão.

```gandr erro
var estoque = {"caneta": 10};
escreva(estoque["lápis"]);
```

```erro
erro[E3008]: a chave "lápis" não existe no dicionário
 --> programa.gandr:2:9
  |
2 | escreva(estoque["lápis"]);
  |         ^^^^^^^^^^^^^^^^ o erro aconteceu aqui
  |
  = sugestão: confira antes com `chave em d`, ou use `d.obter(chave, padrão)`
  = saiba mais: gandr explicar E3008
```

```gandr
var estoque = {"caneta": 10, "caderno": 4};
escreva(estoque.contém("lápis"), "caneta" em estoque);
escreva(estoque.obter("lápis", 0));
```

```saida
falso verdadeiro
0
```

### Percorrendo

`para cada (chave, valor) em d` percorre os pares; `chaves()` e `valores()`
dão vetores.

```gandr
var preços = {"arroz": 23.9, "feijão": 8.5, "café": 17.25};
para cada (produto, preço) em preços {
    escreva("{:<8}{:>7.2}".formatar(produto, preço));
}
escreva(preços.chaves());
escreva("total:", formatar(somar(preços.valores()), casas: 2));
preços.remover("café");
escreva(preços);
```

```saida
arroz     23,90
feijão     8,50
café      17,25
["arroz", "feijão", "café"]
total: 49,65
{"arroz": 23.9, "feijão": 8.5}
```

### Contando com dicionários

O uso mais comum de um dicionário é contar ocorrências:

```gandr
var texto1 = "o gato e o rato e o pato";
var contagem: dicionário<texto, inteiro> = {};
para cada palavra em texto1.dividir(" ") {
    contagem[palavra] = contagem.obter(palavra, 0) + 1;
}
escreva(contagem);
```

```saida
{"o": 3, "gato": 1, "e": 2, "rato": 1, "pato": 1}
```

Um dicionário vazio precisa do tipo, `dicionário<texto, inteiro>`, pelo mesmo
motivo que o vetor vazio. Escrito sem tipo, o dicionário vazio é `{:}`.

## 10.2 Conjuntos

Um **conjunto** guarda valores sem repetição, e responde muito rápido se um
valor está nele. As operações da matemática estão todas lá:

```gandr
var c = conjunto([3, 1, 3, 2, 1]);
escreva(c, tamanho(c), c.contém(2));
c.adicionar(10);
var a = conjunto([1, 2, 3]);
var b = conjunto([2, 3, 4]);
escreva(a.união(b), a.interseção(b), a.diferença(b));
```

```saida
#{3, 1, 2} 3 verdadeiro
#{1, 2, 3, 4} #{2, 3} #{1}
```

Para tirar as repetições de um vetor, passe-o por um conjunto:

```gandr
var visitas = ["Ana", "Bia", "Ana", "Caio", "Bia"];
var únicos = conjunto(visitas);
escreva(tamanho(únicos), "pessoas diferentes");
```

```saida
3 pessoas diferentes
```

## 10.3 Tuplas

Uma **tupla** agrupa um número fixo de valores, que podem ser de tipos
diferentes. Os elementos são acessados por posição com ponto (`t.0`, `t.1`)
ou por nomes ordinais (`t.primeiro`, `t.segundo`):

```gandr
var aluno = ("Ana", 19, 8.5);
escreva(aluno, aluno.0, aluno.segundo);
var (nome, idade, nota) = aluno;
escreva(nome, "tem", idade, "anos e nota", nota);
```

```saida
("Ana", 19, 8.5) Ana 19
Ana tem 19 anos e nota 8.5
```

A linha `var (nome, idade, nota) = aluno` é uma **desestruturação**: cria
três variáveis de uma vez. É o jeito natural de uma função devolver mais de um
valor:

```gandr
função divisão(a: inteiro, b: inteiro): (inteiro, inteiro) {
    retorna (a / b, a % b);
}

função mínimoEMáximo(v: inteiro[]): (inteiro, inteiro) {
    var menor, maior = v[0], v[0];
    para cada x em v {
        se x < menor {
            menor = x;
        }
        se x > maior {
            maior = x;
        }
    }
    retorna (menor, maior);
}

var (q, r) = divisão(17, 5);
escreva("17 = 5 *", q, "+", r);
var (menor, maior) = mínimoEMáximo([7, 3, 9, 1, 4]);
escreva(menor, maior);
```

```saida
17 = 5 * 3 + 2
1 9
```

## 10.4 `escolha` com padrões

A partir de Algoritmos 2, o `escolha` compara com **padrões**, não só com
valores fixos: intervalos, condições extras (a **guarda**, com `se`), tuplas e
vetores.

```gandr
função conceito(nota: inteiro): texto {
    escolha nota {
        caso 9..=10: retorna "A";
        caso 7..=8: retorna "B";
        caso 5..=6: retorna "C";
        caso n se n < 0 ou n > 10: retorna "inválida";
        padrão: retorna "D";
    }
}

escreva(conceito(10), conceito(7), conceito(3), conceito(12));
```

```saida
A B D inválida
```

```gandr
função descrever(ponto: (inteiro, inteiro)): texto {
    escolha ponto {
        caso (0, 0): retorna "origem";
        caso (0, y): retorna "no eixo y, altura " + texto(y);
        caso (x, 0): retorna "no eixo x, em " + texto(x);
        padrão: retorna "fora dos eixos";
    }
}

função resumir(v: inteiro[]): texto {
    escolha v {
        caso []: retorna "vazio";
        caso [x]: retorna "só o " + texto(x);
        caso [primeiro, ...resto]: retorna "começa com " + texto(primeiro) + " e tem mais " + texto(tamanho(resto));
    }
}

escreva(descrever((0, 0)), "|", descrever((0, 5)), "|", descrever((3, 4)));
escreva(resumir([]), "|", resumir([7]), "|", resumir([1, 2, 3]));
```

```saida
origem | no eixo y, altura 5 | fora dos eixos
vazio | só o 7 | começa com 1 e tem mais 2
```

## Exercícios resolvidos

**R10.1** Leia uma frase e mostre a letra mais frequente (ignorando
espaços).

```gandr
var frase = leia().minúsculo();
var contagem: dicionário<caractere, inteiro> = {};
para cada c em frase {
    se c != ` ` {
        contagem[c] = contagem.obter(c, 0) + 1;
    }
}
var melhor = ` `;
var vezes = 0;
para cada (letra, n) em contagem {
    se n > vezes {
        melhor, vezes = letra, n;
    }
}
escreva(melhor, vezes);
```

```entrada
Batatinha quando nasce
```

```saida
a 5
```

**R10.2** Uma agenda: leia comandos `add nome telefone`, `ver nome` e `fim`.

```gandr
var agenda: dicionário<texto, texto> = {};
var linha = leia();
enquanto linha != "fim" {
    var partes = linha.dividir(" ");
    escolha partes[0] {
        caso "add": agenda[partes[1]] = partes[2];
        caso "ver": escreva(partes[1], "->", agenda.obter(partes[1], "não cadastrado"));
        padrão: escreva("comando inválido");
    }
    linha = leia();
}
escreva(tamanho(agenda), "contatos");
```

```entrada
add Ana 9999-1111
add Bia 9888-2222
ver Ana
ver Caio
apagar Bia
fim
```

```saida
Ana -> 9999-1111
Caio -> não cadastrado
comando inválido
2 contatos
```

**R10.3** Diga quais alunos fizeram as duas provas e quais faltaram a
alguma, usando conjuntos.

```gandr
var prova1 = conjunto(["Ana", "Bia", "Caio", "Davi"]);
var prova2 = conjunto(["Bia", "Davi", "Eva"]);
var duas = [nome para cada nome em prova1.interseção(prova2)];
var umaSó = [nome para cada nome em prova1.diferençaSimétrica(prova2)];
escreva("as duas:", ordenado(duas));
escreva("só uma:", ordenado(umaSó));
```

```saida
as duas: ["Bia", "Davi"]
só uma: ["Ana", "Caio", "Eva"]
```

## Exercícios propostos

1. Leia nomes até "fim" e mostre quantas vezes cada um apareceu.
2. Inverta um dicionário: as chaves viram valores e os valores viram chaves.
3. Dado um vetor de inteiros e um alvo, ache dois elementos cuja soma é o alvo
   usando um conjunto dos já vistos.
4. Escreva uma função que devolva a média, o menor e o maior de um vetor numa
   tupla.
5. Agrupe palavras pela primeira letra num `dicionário<caractere, texto[]>`.

Exercícios com correção automática: `exercicios/algoritmos2/10_dicionarios`.

## Resumo

- `{"chave": valor}` cria um dicionário; `d[chave]` lê e escreve; `obter`
  e `contém` evitam o erro de chave ausente.
- `conjunto(v)` guarda valores sem repetição, com união, interseção e
  diferença.
- Tuplas agrupam valores fixos; `var (a, b) = f()` recebe vários retornos.
- O `escolha` aceita intervalos, guardas com `se`, tuplas e vetores.
