# Apêndice G. Do Gandr para Python, JavaScript e Java

> **Objetivos.** Traduzir um programa Gandr para Python 3, JavaScript ou
> Java; comparar as construções das quatro linguagens; e saber o que muda na
> passagem.

## G.1 Por que traduzir

O Gandr foi feito para aprender: palavras em português, mensagens que
explicam, níveis por disciplina. Depois do curso, você vai trabalhar com
outras linguagens. O comando `gandr traduzir` mostra o **mesmo algoritmo**
escrito em Python, em JavaScript ou em Java, com a mesma saída, para que a passagem
seja uma questão de vocabulário, não de raciocínio.

```sh
gandr traduzir programa.gandr --para python                 # grava programa.py
gandr traduzir programa.gandr --para javascript --saida js  # grava na pasta js/
gandr traduzir programa.gandr --para java --saida java      # grava Programa.java e Gandr.java
```

No editor web, o botão **Ver em Python/JS** faz o mesmo com o arquivo aberto.

## G.2 Um programa, quatro linguagens

```gandr
funcao media(notas: real[]): real {
    var soma = 0.0;
    para cada n em notas {
        soma += n;
    }
    retorna soma / tamanho(notas);
}

var turma = {"Ana": [8.5, 9.0], "Bia": [6.0, 7.5]};
para cada (nome, notas) em turma {
    var m = media(notas);
    se m >= 7 {
        escreva("${nome}: ${m:.1} aprovada");
    } senao {
        escreva("${nome}: ${m:.1} em recuperação");
    }
}
```

```saida
Ana: 8,8 aprovada
Bia: 6,8 em recuperação
```

Em Python:

```python
# Traduzido do Gandr (notas.gandr) por `gandr traduzir --para python`.
# As funções da biblioteca do Gandr ficam em gandr_apoio.py, com os mesmos nomes.
# Diferença: os inteiros do Python não têm limite (no Gandr, passar de 64 bits é o erro E3001).
import gandr_apoio as gandr

def média(notas):
    soma = 0.0
    for n in notas:
        soma += n
    return soma / gandr.tamanho(notas)

turma = {"Ana": [8.5, 9.0], "Bia": [6.0, 7.5]}
for nome, notas in turma.items():
    m = média(notas)
    if m >= 7:
        gandr.escreva(f"{nome}: {gandr.casas(m, 1)} aprovada")
    else:
        gandr.escreva(f"{nome}: {gandr.casas(m, 1)} em recuperação")
```

Em JavaScript:

```javascript
// Traduzido do Gandr (notas.gandr) por `gandr traduzir --para javascript`.
// Os inteiros do Gandr viram BigInt (1n) e os reais viram Number (1.0), para que os
// dois tipos continuem diferentes. As funções da biblioteca ficam em gandr_apoio.js.
// Diferença: BigInt não tem limite (no Gandr, passar de 64 bits é o erro E3001).
import * as gandr from "./gandr_apoio.js";

function média(notas) {
    let soma = 0.0;
    for (const n of notas) {
        soma += n;
    }
    return gandr.div(soma, Number(gandr.tamanho(notas)));
}

let turma = gandr.dicionário([["Ana", [8.5, 9.0]], ["Bia", [6.0, 7.5]]]);
for (const [nome, notas] of turma) {
    let m = média(notas);
    if (m >= 7n) {
        gandr.escreva(`${nome}: ${gandr.casas(m, 1)} aprovada`);
    } else {
        gandr.escreva(`${nome}: ${gandr.casas(m, 1)} em recuperação`);
    }
}
```

Em Java:

```java
// Traduzido do Gandr. Para rodar: javac -encoding UTF-8 *.java && java Notas
// Diferença: o long do Java dá a volta ao passar de 64 bits (no Gandr, é o erro E3001).
import java.util.*;

public class Notas {
    public static void main(String[] args) {
        Map<String, List<Double>> turma = Gandr.mapa(Map.entry("Ana", new ArrayList<>(List.of(8.5, 9.0))), Map.entry("Bia", new ArrayList<>(List.of(6.0, 7.5))));
        for (Map.Entry<String, List<Double>> par_1 : turma.entrySet()) {
            String nome = par_1.getKey();
            List<Double> notas = par_1.getValue();
            double m = média(notas);
            if (m >= 7) {
                System.out.println(nome + ": " + Gandr.casas(m, 1) + " aprovada");
            } else {
                System.out.println(nome + ": " + Gandr.casas(m, 1) + " em recuperação");
            }
        }
    }

    static double média(List<Double> notas) {
        double soma = 0.0;
        for (double n : notas) {
            soma += n;
        }
        return soma / Gandr.tamanho(notas);
    }
}
```

As funções da biblioteca do Gandr (`escreva`, `tamanho`, a formatação com
vírgula decimal) ficam num módulo de apoio, `gandr_apoio.py`,
`gandr_apoio.js` ou `Gandr.java`, gravado junto com o programa. É ele que
garante a mesma saída. Repare nas diferenças de cada linguagem: o Python
marca blocos pelo recuo e não tem chaves; o JavaScript separa inteiros
(`BigInt`, `7n`) de reais (`Number`), como o Gandr; o Java mantém os tipos
que o Gandr verificou (`double`, `List<Double>`, `Map<String, List<Double>>`)
e põe o programa dentro de uma classe com `main`.

## G.3 Tabela de equivalências

| Gandr | Python | JavaScript | Java |
|---|---|---|---|
| `var x = 1` | `x = 1` | `let x = 1n` | `long x = 1;` |
| `const PI = 3.14` | `PI = 3.14` (por convenção) | `const PI = 3.14` | `final double PI = 3.14;` |
| `escreva(a, b)` | `print(a, b)` | `console.log(a, b)` | `System.out.println(a + " " + b)` |
| `leia()` | `input()` | `prompt()` no navegador | `new Scanner(System.in).nextLine()` |
| `se ... senao se ... senao` | `if ... elif ... else` | `if ... else if ... else` | `if ... else if ... else` |
| `e`, `ou`, `nao` | `and`, `or`, `not` | `&&`, `\|\|`, `!` | `&&`, `\|\|`, `!` |
| `enquanto c { }` | `while c:` | `while (c) { }` | `while (c) { }` |
| `para i de 1 ate n` | `for i in range(1, n + 1):` | `for (let i = 1; i <= n; i++)` | `for (long i = 1; i <= n; i++)` |
| `para cada x em v` | `for x in v:` | `for (const x of v)` | `for (T x : v)` |
| `funcao f(a: inteiro): inteiro` | `def f(a: int) -> int:` | `function f(a)` | `static long f(long a)` |
| `retorna x` | `return x` | `return x` | `return x;` |
| `[1, 2, 3]`, `v.adicionar(4)` | `[1, 2, 3]`, `v.append(4)` | `[1, 2, 3]`, `v.push(4)` | `new ArrayList<>(List.of(1L, 2L, 3L))`, `v.add(4L)` |
| `{"a": 1}` | `{"a": 1}` | `new Map([["a", 1]])` | `new LinkedHashMap<>(Map.of("a", 1L))` |
| `x => x * 2` | `lambda x: x * 2` | `x => x * 2` | `x -> x * 2` |
| `classe A herda B` | `class A(B):` | `class A extends B` | `class A extends B` |
| `novo A()` | `A()` | `new A()` | `new A()` |
| `nome: texto { obter; privado definir; }` | atributo `nome` | campo `nome` | `private String nome;` com `getNome()` e `private void setNome(...)` (no C#, `string Nome { get; private set; }`) |
| `privado classe No { }` dentro de `Fila` | `class No:` dentro de `class Fila:` | `static No = class { }` | `private static class No { }` |
| `estático classe Util { }` | `class Util:` só com métodos da classe | classe só com `static` | `static class Util` só com `static` (no C#, `static class Util`) |
| `isto` | `self` | `this` | `this` |
| `tente { } pegue (erro) { }` | `try: ... except Exception as erro:` | `try { } catch (erro) { }` | `try { } catch (RuntimeException erro) { }` |
| `f(...v)` | `f(*v)` | `f(...v)` | `f(new ArrayList<>(v))`, a cópia que vira o `List` do variádico |
| `pegue (erro: T) quando c { }` | `if isinstance(...) and c:` dentro do `except` | `if (... instanceof T && c)` dentro do `catch` | `catch (Throwable)` com `instanceof T` e `c` em ordem |
| `falhar ErroDeValor("...")` | `raise ValueError("...")` | `throw new Error("...")` | `throw new IllegalArgumentException("...")` |
| `nulo` | `None` | `null` | `null` |

## G.4 Classes e exceções

```gandr
classe Conta {
    privado saldo: real = 0.0;

    depositar(valor: real) {
        se valor <= 0 {
            falhar ErroDeValor("depósito precisa ser positivo");
        }
        isto.saldo += valor;
    }

    obterSaldo(): real {
        retorna isto.saldo;
    }
}

var c = novo Conta();
c.depositar(150.0);
tente {
    c.depositar(-5.0);
} pegue (erro) {
    escreva("recusado:", erro.mensagem);
}
escreva("saldo:", c.obterSaldo());
```

```saida
recusado: depósito precisa ser positivo
saldo: 150.0
```

```python
import gandr_apoio as gandr

class Conta(gandr.Objeto):
    def _campos(self):
        self.saldo = 0.0
    def depositar(self, valor):
        if valor <= 0:
            raise gandr.ErroDeValor("depósito precisa ser positivo")
        self.saldo += valor
    def obterSaldo(self):
        return self.saldo

c = Conta()
c.depositar(150.0)
try:
    c.depositar(-5.0)
except Exception as _erro:
    erro = gandr.erro_de(_erro)
    gandr.escreva("recusado:", erro.mensagem)
gandr.escreva("saldo:", c.obterSaldo())
```

Em Java, a mesma classe fica assim (o programa vira `ContaPrograma`, porque a
classe `Conta` já usa o nome do arquivo):

```java
public class ContaPrograma {
    public static void main(String[] args) {
        Conta c = new Conta();
        c.depositar(150.0);
        try {
            c.depositar(-5.0);
        } catch (RuntimeException erro) {
            System.out.println("recusado:" + " " + Gandr.mensagem(erro));
        }
        System.out.println("saldo:" + " " + Gandr.texto(c.obterSaldo()));
    }

    static class Conta {
        private double saldo = 0.0;

        public void depositar(double valor) {
            if (valor <= 0) {
                throw new ErroDeValor("depósito precisa ser positivo");
            }
            this.saldo += valor;
        }

        public double obterSaldo() {
            return this.saldo;
        }
    }
}
```

Note que `privado` não tem equivalente direto no Python e no JavaScript: o
Gandr confere a visibilidade antes da tradução, mas o código traduzido não a
impõe durante a execução. No Java, `privado` vira `private`, mas as classes
traduzidas ficam aninhadas na classe do programa, e o Java deixa a classe de
fora ler os campos privados das aninhadas; quem confere o acesso é o Gandr,
antes de traduzir.

## G.5 O que muda na passagem

- **Inteiros sem limite.** No Gandr, passar de 64 bits é o erro E3001; em
  Python e no `BigInt` do JavaScript, o número só cresce. No Java é o
  contrário: o `long` dá a volta em silêncio, e `9223372036854775807 + 1`
  vira `-9223372036854775808`.
- **Índices negativos.** `v[-1]` é erro no Gandr; em Python é o último
  elemento. As leituras traduzidas passam pelo apoio e dão o mesmo erro, mas
  quem escreve Python à mão precisa lembrar da diferença.
- **Tipos.** Python e JavaScript não verificam tipos antes de executar; um
  erro que o Gandr mostraria antes de rodar só aparece quando a linha
  executa (ou nunca). O Java verifica, como o Gandr: os tipos que você
  escreveu (e os que o Gandr deduziu) aparecem no código traduzido.
- **Geradores.** A função com `produzir` vira `yield` no Python e
  `function*` no JavaScript, os geradores das duas linguagens. O Java não
  tem gerador: o corpo vira uma função anônima dentro de um `Gerador<T>`,
  que roda numa linha de execução virtual e para a cada `_saida.produzir(x)`
  até o próximo pedido. A saída é a mesma; o custo de cada item é maior.
- **Caractere.** No Java, `caractere` vira `char`, que guarda uma unidade
  de 16 bits: um emoji não cabe num `char`.
- **Recursos do ambiente de ensino** (`medir`, `contar operações`,
  `desenhar`) não existem nas outras linguagens: a tradução recusa com
  E4001, explicando o motivo. O módulo `testes` vai junto para o Java, com
  a mesma saída; no Python e no JavaScript ele também dá E4001. `ajuda` e
  `refletir` também vão para o Java com a mesma saída e dão E4001 nos outros
  dois. Os módulos `estruturas` e
  `algoritmos` são traduzidos junto para Java (sem os desenhos) e dão E4002
  no Python e no JavaScript. Com `--forçar`, cada uso vira um comentário e o resto é
  traduzido.
- **Biblioteca no Java.** O `Gandr.java` leva junto os módulos `rede`,
  `arquivos`, `sistema`, `tempo`, `estatistica`, `cripto`, `brasil`, a
  `matematica.fracao`, o `formatos` inteiro (JSON, CSV, YAML e TOML) e o
  `dados` (tabela, série e agrupamento, com o mesmo desenho das tabelas), o
  `imagens` (PNG e Netpbm, cores, filtros e desenho) e o `grafico`
  (tartaruga, tela e gráficos de dados, com o mesmo SVG, PNG e texto), com as
  mesmas mensagens de erro. No Python e no JavaScript esses módulos ainda dão
  E4002.

O documento `docs/traducao.md` do repositório tem a lista completa.

## Exercícios propostos

1. Traduza o seu programa do capítulo 5 para Python e rode com `python3`.
   Compare as saídas.
2. Escreva à mão, em Python, a busca binária do capítulo 12, sem o módulo de
   apoio, e compare com a tradução automática.
3. Traduza uma classe do capítulo 16 para JavaScript e explique como a
   herança aparece.
4. Traduza para Java um programa do capítulo 25 que use a `Pilha` do módulo
   `estruturas`, compile com `javac -encoding UTF-8 *.java` e compare a
   classe `Pilha` traduzida com a `ArrayDeque` do Java.

## Resumo

- `gandr traduzir --para python|javascript|java` gera o mesmo programa com
  a mesma saída, com um módulo de apoio.
- As estruturas de controle, funções e classes têm equivalentes diretos; as
  diferenças estão nos tipos, nos inteiros e nos índices negativos. O Java
  é o destino mais próximo: mantém os tipos, as classes e os registros.
- Os recursos de ensino do Gandr não têm tradução.
