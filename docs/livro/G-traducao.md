# Apêndice G. Do Gandr para Python e JavaScript

> **Objetivos.** Traduzir um programa Gandr para Python 3 ou JavaScript;
> comparar as construções das três linguagens; e saber o que muda na
> passagem.

## G.1 Por que traduzir

O Gandr foi feito para aprender: palavras em português, mensagens que
explicam, níveis por disciplina. Depois do curso, você vai trabalhar com
outras linguagens. O comando `gandr traduzir` mostra o **mesmo algoritmo**
escrito em Python ou em JavaScript, com a mesma saída, para que a passagem
seja uma questão de vocabulário, não de raciocínio.

```sh
gandr traduzir programa.gandr --para python                 # grava programa.py
gandr traduzir programa.gandr --para javascript --saida js  # grava na pasta js/
```

No editor web, o botão **Ver em Python/JS** faz o mesmo com o arquivo aberto.

## G.2 Um programa, três linguagens

```gandr
função média(notas: real[]): real {
    var soma = 0.0;
    para cada n em notas {
        soma += n;
    }
    retorna soma / tamanho(notas);
}

var turma = {"Ana": [8.5, 9.0], "Bia": [6.0, 7.5]};
para cada (nome, notas) em turma {
    var m = média(notas);
    se m >= 7 {
        escreva("${nome}: ${m:.1} aprovada");
    } senão {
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

As funções da biblioteca do Gandr (`escreva`, `tamanho`, a formatação com
vírgula decimal) ficam num módulo de apoio, `gandr_apoio.py` ou
`gandr_apoio.js`, gravado junto com o programa. É ele que garante a mesma
saída. Repare nas diferenças de cada linguagem: o Python marca blocos pelo
recuo e não tem chaves; o JavaScript separa inteiros (`BigInt`, `7n`) de
reais (`Number`), como o Gandr.

## G.3 Tabela de equivalências

| Gandr | Python | JavaScript |
|---|---|---|
| `var x = 1` | `x = 1` | `let x = 1n` |
| `const PI = 3.14` | `PI = 3.14` (por convenção) | `const PI = 3.14` |
| `escreva(a, b)` | `print(a, b)` | `console.log(a, b)` |
| `leia()` | `input()` | `prompt()` no navegador |
| `se ... senão se ... senão` | `if ... elif ... else` | `if ... else if ... else` |
| `e`, `ou`, `não` | `and`, `or`, `not` | `&&`, `\|\|`, `!` |
| `enquanto c { }` | `while c:` | `while (c) { }` |
| `para i de 1 até n` | `for i in range(1, n + 1):` | `for (let i = 1; i <= n; i++)` |
| `para cada x em v` | `for x in v:` | `for (const x of v)` |
| `função f(a: inteiro): inteiro` | `def f(a: int) -> int:` | `function f(a)` |
| `retorna x` | `return x` | `return x` |
| `[1, 2, 3]`, `v.adicionar(4)` | `[1, 2, 3]`, `v.append(4)` | `[1, 2, 3]`, `v.push(4)` |
| `{"a": 1}` | `{"a": 1}` | `new Map([["a", 1]])` |
| `x => x * 2` | `lambda x: x * 2` | `x => x * 2` |
| `classe A herda B` | `class A(B):` | `class A extends B` |
| `novo A()` | `A()` | `new A()` |
| `isto` | `self` | `this` |
| `tente { } pegue (erro) { }` | `try: ... except Exception as erro:` | `try { } catch (erro) { }` |
| `falhar ErroDeValor("...")` | `raise ValueError("...")` | `throw new Error("...")` |
| `nulo` | `None` | `null` |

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

Note que `privado` não tem equivalente direto: o Gandr confere a
visibilidade antes da tradução, mas o Python e o JavaScript traduzidos não a
impõem durante a execução.

## G.5 O que muda na passagem

- **Inteiros sem limite.** No Gandr, passar de 64 bits é o erro E3001; em
  Python e no `BigInt` do JavaScript, o número só cresce.
- **Índices negativos.** `v[-1]` é erro no Gandr; em Python é o último
  elemento. As leituras traduzidas passam pelo apoio e dão o mesmo erro, mas
  quem escreve Python à mão precisa lembrar da diferença.
- **Tipos.** Python e JavaScript não verificam tipos antes de executar; um
  erro que o Gandr mostraria antes de rodar só aparece quando a linha
  executa (ou nunca).
- **Recursos do ambiente de ensino** (`medir`, `contar operações`,
  `desenhar`, o módulo `testes`, os módulos `estruturas` e `algoritmos`)
  não existem nas outras linguagens: a tradução recusa com E4001 ou E4002,
  explicando o motivo. Com `--forçar`, cada uso vira um comentário e o resto é
  traduzido.

O documento `docs/traducao.md` do repositório tem a lista completa.

## Exercícios propostos

1. Traduza o seu programa do capítulo 5 para Python e rode com `python3`.
   Compare as saídas.
2. Escreva à mão, em Python, a busca binária do capítulo 12, sem o módulo de
   apoio, e compare com a tradução automática.
3. Traduza uma classe do capítulo 16 para JavaScript e explique como a
   herança aparece.

## Resumo

- `gandr traduzir --para python|javascript` gera o mesmo programa com a
  mesma saída, com um módulo de apoio.
- As estruturas de controle, funções e classes têm equivalentes diretos; as
  diferenças estão nos tipos, nos inteiros e nos índices negativos.
- Os recursos de ensino do Gandr não têm tradução.
