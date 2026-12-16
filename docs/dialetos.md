# Dialetos

O Gandr roda programas escritos em outras linguagens de ensino em
português. Cada dialeto é traduzido para Gandr antes de rodar, então o
programa herda tudo o que o Gandr oferece: verificação de tipos, mensagens
de erro com código e explicação (`gandr explicar`), depurador, visualizador
de memória, servidor de linguagem e corretor. Os erros, de tradução, de
tipos e de execução, apontam para a linha e o texto do arquivo original.

```
gandr programa.calango                      # roda direto
gandr traduzir programa.calango             # mostra a tradução para Gandr
gandr traduzir programa.calango --saida programa.gandr
gandr traduzir exercicio.txt --de potigol   # escolhe o dialeto à mão
```

## Como o dialeto é escolhido

1. Pela opção `--de <dialeto>` de `gandr traduzir` (aceita a chave, o nome
   ou a extensão: `--de pitugues`, `--de "Portugol IPT"`, `--de poti`).
2. Pela diretiva na primeira linha não vazia do arquivo, que vale mais do
   que a extensão. Ela serve para arquivos com extensão genérica e para o
   editor web:

   ```
   #dialeto calango
   ```

   Também são aceitas as formas `// dialeto: calango` e `# dialeto: calango`.
   Um nome desconhecido dá o erro E1512, com a lista dos dialetos.
3. Pela extensão do arquivo.

| Dialeto | Chave | Extensões | Origem |
|---|---|---|---|
| VisuAlg | `visualg` | `.alg` | Antonio Carlos Nicolodi |
| Portugol Studio | `portugol` | `.por` | Univali |
| outra linguagem e Égua clássico | `compat` | `.compat`, `.egua` | outros autores |
| Pituguês | `pitugues` | `.pitu`, `.pitugues` | outros autores |
| Potigol | `potigol` | `.poti`, `.potigol` | Leonardo Lucena (IFRN) |
| Calango | `calango` | `.calango` | IFSC |
| Mapler | `mapler` | `.mapler` | UFMA |
| Portugol IPT | `ipt` | `.ipt` | António Manso (Instituto Politécnico de Tomar) |
| BIRL | `birl` | `.birl` | comunidade, linguagem humorística |
| Prisma | `prisma` | `.prisma` | Adalberto Amorim Felipe |
| Tenda | `tenda` | `.tenda` | Gabriel Bruno |
| Guarani | `guarani` | `.guarani` | outros autores (inacabado) |

Apelidos aceitos por `--de` e pela diretiva: `portugol-studio`, `egua`,
`egua-classico`, `portugol-ipt`.

## Como a tradução é feita

Há dois caminhos dentro da crate `gandr_dialetos`:

- **Dialetos com tipos** (VisuAlg, Portugol Studio, Calango, Mapler,
  Portugol IPT e BIRL) montam uma árvore com os tipos declarados e saem
  com os tipos do Gandr (`inteiro`, `real`, `texto`, vetores). Cada um tem
  um sabor no emissor, que guarda as diferenças de comportamento: se as
  palavras diferenciam maiúsculas, como os reais aparecem na tela
  (`2.5` ou `2.50`) e se `/` entre inteiros é divisão inteira.
- **Dialetos dinâmicos** (outra linguagem, Pituguês, Potigol, Prisma, Tenda e
  Guarani) montam a árvore da outra linguagem. As variáveis sem tipo viram
  `qualquer` no Gandr (aviso W0156), menos as que só guardam inteiros, que
  viram `inteiro`. Nos dialetos sem declaração (Pituguês, Prisma e Tenda),
  a primeira atribuição de um nome vira `var`; se ela fica dentro de um
  bloco, a declaração sobe para antes dele, porque no Gandr a variável de
  um bloco não existe fora dele.

O que um dialeto tem e o Gandr ainda não traduz dá o erro E1506, que
aponta o trecho no arquivo original. O recuo errado do Pituguês dá E1511.

## Pituguês

A outra linguagem com a sintaxe do Python: os blocos são marcados pelo recuo.

```python
funcao fatorial(n):
    se n <= 1:
        retorna 1
    retorna n * fatorial(n - 1)

para i em intervalo(1, 4):
    imprima(f"{i}! = {fatorial(i)}")
```

| Pituguês | Gandr |
|---|---|
| `x = 1` (primeira vez) | `var x = 1` |
| `imprima(a, b)`, `escreva(...)` | `escreva(a, b)` |
| `se c:` / `senao se c:` / `senaose c:` / `senao:` | `se c { } senão se c { } senão { }` |
| `enquanto c:` | `enquanto c { }` |
| `para x em lista:` / `para cada x em lista:` | `para cada x em lista { }` |
| `para i de 1 ate 10 passo 2:` | `para i de 1 até 10 passo 2 { }` |
| `para i em intervalo(1, 10):` (o fim fica de fora) | `para i de 1 até 9 { }` |
| `fazer:` ... `enquanto c` | laço que roda ao menos uma vez |
| `escolha x:` / `caso 1:` / `padrao:` | `escolha x { caso 1: ... padrão: ... }` |
| `funcao f(a, b):` | `função f(a, b) { }` |
| `classe Gato(Animal):` com `construtor` | `classe Gato herda Animal { }` |
| `tente:` / `pegue erro:` / `finalmente:` | `tente { } pegue erro { }` |
| `a se c senao b` | valor condicional |
| `f"Olá, {nome}"` | `"Olá, ${nome}"` |
| `Verdadeiro`, `Falso`, `Nulo` | `verdadeiro`, `falso`, `nulo` |
| `sustar`, `quebrar`, `pausa`, `pare` / `continua` | `pare` / `continue` |
| `passe` | nada |

Fica de fora: `importar`, `de ... importar`, `interface`, `tendo`, tuplas,
fatias (`v[1:3]`), compreensões de lista, `lambda`, decoradores e herança
de mais de uma classe.

## Potigol

A linguagem de Leonardo Lucena, com jeito de Scala: valores imutáveis,
blocos que terminam em `fim` e o último valor de uma função como resultado.

```
media(a: Real, b: Real) = (a + b) / 2
notas = [7.5, 8.0, 9.5]
var soma := 0.0
para n em notas faça
  soma := soma + n
fim
escreva "Média: {soma / notas.tamanho}"
```

| Potigol | Gandr |
|---|---|
| `x = 10` | `const x = 10` |
| `var x := 5` / `x := 6` | `var x = 5` / `x = 6` |
| `a, b := b, a` | troca com variáveis temporárias |
| `escreva a, b` / `imprima a` | `escreva(a, b)` |
| `se c então ... senãose ... senão ... fim` | `se c { } senão se { } senão { }` |
| `escolha x caso 1 => ... caso _ => ... fim` | `escolha x { caso 1: ... padrão: ... }` |
| `para i de 1 até 10 passo 2 faça ... fim` | `para i de 1 até 10 passo 2 { }` |
| `para x em lista faça ... fim` | `para cada x em lista { }` |
| `enquanto c faça ... fim` | `enquanto c { }` |
| `dobro(x: Inteiro) = x * 2` | função que retorna `x * 2` |
| último valor do bloco de uma função | `retorna` |
| `tipo Ponto x: Real; y: Real fim` | classe com construtor nos campos |
| `lista[1]` (começa em 1) | `lista[0]` |
| `"{x}"` | `"${x}"` |
| `div`, `mod`, `^`, `<>` | `/` (entre inteiros), `%`, `**`, `!=` |
| `lista.tamanho`, `.cabeça`, `.cauda`, `.último`, `.inverta`, `.ordene` | funções e métodos do Gandr |
| `texto.maiúsculo`, `.minúsculo`, `.inteiro`, `.real` | idem |
| `contém`, `junte`, `divida`, `pegue`, `descarte`, `posição` | `inclui`, `juntar`, `dividir`, `fatiar`, `índice + 1` |
| `leia_inteiro`, `leia_real`, `leia_texto` | `leia` convertido |

Fica de fora: funções anônimas (`x => x * 2`), o operador `::`,
`para ... gere`, `caso` com condição, apelido de tipo (`tipo Nome = ...`) e
números de tamanho ilimitado.

## Calango

A linguagem de ensino do IFSC, com declarações no estilo do C.

```
algoritmo media;
funcao real media(real a, real b)
    retorna (a + b) / 2;
fimFuncao
principal
    real n1, n2;
    leia(n1, n2);
    escreval("média: ", media(n1, n2));
fimPrincipal
```

| Calango | Gandr |
|---|---|
| `principal ... fimPrincipal` | programa principal |
| `inteiro a, b <- 0, v[5];` | `var a: inteiro`, `var b: inteiro = 0`, vetor de 5 |
| `a <- 1;` ou `a = 1;` | `a = 1` |
| `escreva(...)` / `escreval(...)` | sem e com quebra de linha |
| `leia(a, b);` | `leia` para cada variável |
| `se c entao ... senao ... fimSe` | `se c { } senão { }` |
| `enquanto c faca ... fimEnquanto` | `enquanto c { }` |
| `para i de 1 ate 10 passo 1 faca ... fimPara` | `para i de 1 até 10 { }` |
| `repita ... ate c` | laço até `c` ficar verdadeiro |
| `escolha x caso 1: ... outroCaso: ... fimEscolha` | `escolha x { }` |
| `funcao tipo nome(tipo a) ... fimFuncao` | `função nome(a: tipo): tipo { }` |
| `procedimento nome(...) ... fimProcedimento` | função sem retorno |
| `==` ou `=`, `!=` ou `<>`, `&&`, `\|\|`, `!` | `==`, `!=`, `e`, `ou`, `não` |
| `interrompa`, `limpaTela` | `pare`, limpar a tela |

As palavras-chave não diferenciam maiúsculas (`fimPara` e `fimpara`); os
nomes de variáveis diferenciam, como no Calango. Os vetores começam em 0.

## Mapler

A linguagem de ensino da UFMA, com seção de variáveis e blocos fechados
por `fim se`, `fim para`.

```
variaveis
    n, i: inteiro;
    mostrar: modulo;
inicio
    ler n;
    mostrar;
fim

modulo mostrar;
inicio
    para i de 1 ate n faca
        escrever i;
    fim para;
fim;
```

| Mapler | Gandr |
|---|---|
| `variaveis a: inteiro; v: vetor[1..3] de real;` | variáveis globais (o vetor começa em 1) |
| `cadeia`, `caractere`, `logico` | `texto`, `texto`, `lógico` |
| `inicio ... fim` | programa principal |
| `escrever a, b;` / `ler a;` | `escreva` com quebra de linha / `leia` |
| `se c entao ... senao ... fim se;` | `se c { } senão { }` |
| `enquanto c faca ... fim enquanto;` | `enquanto c { }` |
| `para i de 1 ate 10 passo 1 faca ... fim para;` | `para i de 1 até 10 { }` |
| `repita ... ate c;` | laço até `c` ficar verdadeiro |
| `nome: modulo;` e `modulo nome; inicio ... fim;` | função sem parâmetros |
| `nome;` | chamada do módulo |
| `=`, `<>` | `==`, `!=` |

O Mapler não diferencia maiúsculas. A tradução supõe que `escrever` termina
a linha.

## Portugol IPT

O Portugol do Portugol IDE de António Manso.

```
inicio
    inteiro idade
    ler idade
    se idade >= 18 entao
        escrever "maior de idade"
    senao
        escrever "menor de idade"
    fimse
fim
```

| Portugol IPT | Gandr |
|---|---|
| `inicio ... fim` | programa principal |
| `[variavel] inteiro x <- 3, y` / `constante real PI <- 3.14` | `var` / `const` |
| `ler a` / `escrever a, b` | `leia` / `escreva` com quebra de linha |
| `se c entao ... senao ... fimse` | `se c { } senão { }` |
| `enquanto c faz ... fimenquanto` | `enquanto c { }` |
| `para i de 1 ate 10 passo 1 ... proximo` | `para i de 1 até 10 { }` |
| `repete ... ate c` | laço até `c` ficar verdadeiro |
| `escolhe x caso 1: ... defeito: ... fimescolhe` | `escolha x { }` |
| `=/=` ou `<>`, `xou` | `!=`, `xou` |

O Portugol IPT não tem funções; `funcao` dá E1506 com essa explicação.

## BIRL

A linguagem humorística feita com bordões de academia: um C em que as
palavras-chave são frases.

```
OH O HOME AI PO (MONSTRO DOBRO(MONSTRO N))
    BORA CUMPADE N * 2;
BIRL

HORA DO SHOW
    MONSTRO X = AJUDA O MALUCO TA DOENTE DOBRO(21);
    CE QUER VER ESSA PORRA? ("X = %d\n", X);
    BORA CUMPADE 0;
BIRL
```

| BIRL | C | Gandr |
|---|---|---|
| `HORA DO SHOW ... BIRL` | `int main()` | programa principal |
| `CE QUER VER ESSA PORRA? (...)` | `printf` | `escreva` |
| `QUE QUE CE QUER MONSTRAO? (...)` | `scanf` | `leia` |
| `ELE QUE A GENTE QUER? (c)` | `if` | `se` |
| `QUE NAO VAI DAR O QUE? (c)` | `else if` | `senão se` |
| `NAO VAI DAR NAO` | `else` | `senão` |
| `NEGATIVA BAMBAM (c)` | `while` | `enquanto` |
| `MAIS QUERO MAIS (i = 0; i < n; i++)` | `for` | `para` |
| `OH O HOME AI PO (TIPO f(TIPO a))` | função | `função` |
| `AJUDA O MALUCO TA DOENTE f(...)` | chamada | chamada |
| `BORA CUMPADE x` | `return` | `retorna` |
| `SAI FILHO` | `break` | `pare` |
| `MONSTRO`, `MONSTRINHO`, `MONSTRAO`, `BICEPS` | inteiros | `inteiro` |
| `TRAPEZIO`, `TRAPEZIO DESCENDENTE` | `float`, `double` | `real` |
| `FRANGO` | `char` | `texto` |

O formato do `printf` é lido na tradução: `%d`, `%i`, `%u`, `%f`, `%e`,
`%g`, `%c`, `%s`, com largura e casas (`%5.2f`) e `%%`. Os reais saem com
ponto, como no C. Fica de fora: `VAMO` (`continue`) e os formatos `%x`,
`%o` e `%p`.

## Prisma

O Lua em português.

```
-- fatorial em Prisma
funcao fatorial(n)
    se n <= 1 entao retorne 1 fim
    retorne n * fatorial(n - 1)
fim
para i = 1, 5 faca
    imprima(i .. "! = " .. fatorial(i))
fim
```

| Prisma | Gandr |
|---|---|
| `local x = 1` / `local a, b = 1, 2` | `var` |
| `x = 1` sem `local` (primeira vez) | `var x = 1`, visível nas funções |
| `imprima(a, b)` | `escreva(a, b)` |
| `se c entao ... senaose c entao ... senao ... fim` | `se c { } senão se c { } senão { }` |
| `enquanto c faca ... fim` (ou `inicio`) | `enquanto c { }` |
| `para i = 1, 10, 2 faca ... fim` | `para i de 1 até 10 passo 2 { }` |
| `para cada x em lista inicio ... fim` | `para cada x em lista { }` |
| `repita ... ate c` | laço até `c` ficar verdadeiro |
| `escolha x caso 1 entao ... padrao entao ... fim` | `escolha x { }` |
| `funcao f(a) ... fim`, `local funcao` | `função f(a) { }` |
| `retorne`, `quebre`, `continue` | `retorna`, `pare`, `continue` |
| `a .. b` | `texto(a) + texto(b)` |
| `#x` | `tamanho(x)` |
| `a /. b` | `a / b` |
| `c ? a ou b` | valor condicional |
| `~=` | `!=` |
| `-- ...`, `--[[ ... ]]` | comentários |

Os vetores começam em 0, como na outra linguagem, em que o Prisma roda. Fica de
fora: `classe`, funções anônimas e a atribuição múltipla sem `local`
(`a, b = b, a`).

## Tenda

A linguagem de Gabriel Bruno, que a outra linguagem oferece como dialeto.

```
seja fatorial(n) = faça
    se n é 0 então
        retorna 1
    fim
    retorna n * fatorial(n - 1)
fim
para cada i em 1 até 5 faça
    exiba(fatorial(i))
fim
```

| Tenda | Gandr |
|---|---|
| `seja x = 1` / `x = 2` | `var x = 1` / `x = 2` |
| `seja dobro(n) = n * 2` | função que retorna `n * 2` |
| `seja f(n) = faça ... fim` | função com bloco |
| `exiba(a, b)` | `escreva(a, b)` |
| `se c então faça ... fim senão faça ... fim` | `se c { } senão { }` |
| `se c então ... senão se c então ... senão ... fim` | idem, sem `faça` |
| `enquanto c faça ... fim` | `enquanto c { }` |
| `para cada i em 1 até 3 faça ... fim` | `para i de 1 até 3 { }` |
| `para cada x em lista faça ... fim` | `para cada x em lista { }` |
| `retorna x` | `retorna x` |
| `x é 2`, `x não é 2` | `x == 2`, `x != 2` |
| `lista tem x` | `x em lista` |
| `Matemática.raiz`, `.potência`, `.absoluto`, `.arredondar`, `.mínimo`, `.máximo` | funções do Gandr |
| `Lista.tamanho(l)`, `Texto.tamanho(t)` | `tamanho(...)` |

Fica de fora: as outras funções das bibliotecas (`Data`, `Saída` e o resto
de `Lista` e `Texto` dão E1506 com o nome da função) e o intervalo com
`até` fora do `para cada`.

## Guarani

O dialeto inacabado da outra linguagem só tem `hai(...)`, que escreve os valores.

```
hai("Mba'éichapa")
hai("total:", 2 + 3)
```

Qualquer outra instrução dá E1506 ("o Guarani só oferece `hai`").

## Rantiaquin

A outra linguagem registra o nome Rantiaquin, mas o dialeto não tem nenhum código
(nem léxico, nem sintaxe), então não há o que traduzir.

## Testes

- `conformidade/38_dialetos_restantes/<dialeto>/` tem os programas de cada
  dialeto, escritos para o Gandr (nenhum foi copiado de outro projeto),
  com a saída esperada, a entrada quando há leitura e os erros esperados
  quando o programa está errado de propósito. O teste
  `crates/gandr_dialetos/tests/dialetos_restantes.rs` traduz e roda cada um
  e exige pelo menos cinco programas por dialeto (três no Guarani).
- `crates/gandr_dialetos/tests/programas.rs` tem testes curtos de cada
  dialeto, e `crates/gandr_cli/tests/dialetos.rs` testa `--de`, a diretiva
  e o erro de execução que aponta para o arquivo original.
- Os programas de VisuAlg, Portugol Studio e outra linguagem que vêm da própria
  outra linguagem ficam em `terceiros/compat/`, com a licença MIT original.

`GANDR_ATUALIZAR=1 cargo test -p gandr_dialetos --test dialetos_restantes`
regrava as saídas esperadas.
