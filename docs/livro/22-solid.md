# Capítulo 22. Princípios SOLID

> **Objetivos.** Conhecer os cinco princípios SOLID de projeto orientado a
> objetos; reconhecer, em código, as violações mais comuns de cada um; e
> refatorar para respeitá-los, sem exagero.

**SOLID** é um acrônimo, popularizado por Robert C. Martin, para cinco
princípios que deixam o código mais fácil de mudar: **S**ingle
responsibility (responsabilidade única), **O**pen/closed (aberto e fechado),
**L**iskov substitution (substituição de Liskov), **I**nterface segregation
(segregação de interfaces) e **D**ependency inversion (inversão de
dependência). A pasta `exemplos/poo/solid/` do repositório tem um programa
para cada um.

## 22.1 Responsabilidade única

> Uma classe deve ter um, e só um, motivo para mudar.

Uma classe `Boletim` que calcula a média, formata o texto e "envia" o
resultado muda quando a regra de aprovação muda, quando o formato muda e
quando a forma de envio muda. Separando, cada classe tem um só motivo:

```gandr
classe Boletim {
    notas: real[];

    construtor(notas: real[]) {
        isto.notas = notas;
    }

    média(): real {
        retorna somar(isto.notas) / tamanho(isto.notas);
    }
}

classe RegraDeAprovação {
    situação(b: Boletim): texto {
        retorna se b.média() >= 7 { "aprovado" } senão { "reprovado" };
    }
}

classe FormatadorDeBoletim {
    formatar(aluno: texto, b: Boletim, regra: RegraDeAprovação): texto {
        retorna "${aluno}: média ${b.média():.1} (${regra.situação(b)})";
    }
}

var b = novo Boletim([8.0, 6.5, 9.0]);
escreva(novo FormatadorDeBoletim().formatar("Ana", b, novo RegraDeAprovação()));
```

```saida
Ana: média 7,8 (aprovado)
```

## 22.2 Aberto e fechado

> Entidades devem estar abertas para extensão e fechadas para modificação.

Acrescentar um novo tipo não deveria exigir editar código que já funciona.
A violação típica é um `escolha` sobre o tipo:

```gandr
// violação: para cada forma nova, esta função precisa ser editada
função áreaRuim(tipo: texto, medida: real): real {
    escolha tipo {
        caso "quadrado": retorna medida * medida;
        caso "círculo": retorna 3.14159 * medida * medida;
        padrão: retorna 0;
    }
}

escreva(áreaRuim("quadrado", 2));
```

```saida
4.0
```

Com polimorfismo, uma forma nova é uma classe nova, e nada do que existe
muda:

```gandr
interface Forma {
    área(): real;
}

classe Quadrado implementa Forma {
    lado: real;

    construtor(lado: real) {
        isto.lado = lado;
    }

    área(): real {
        retorna isto.lado * isto.lado;
    }
}

classe Triângulo implementa Forma {
    base: real;
    altura: real;

    construtor(base: real, altura: real) {
        isto.base = base;
        isto.altura = altura;
    }

    área(): real {
        retorna isto.base * isto.altura / 2;
    }
}

função áreaTotal(formas: Forma[]): real {
    var total = 0.0;
    para cada f em formas {
        total += f.área();
    }
    retorna total;
}

escreva(áreaTotal([novo Quadrado(2), novo Triângulo(3, 4)]));
```

```saida
10.0
```

## 22.3 Substituição de Liskov

> Objetos de uma subclasse devem poder substituir objetos da classe mãe sem
> quebrar o programa.

Se uma função funciona com um `Retângulo`, ela deve funcionar com qualquer
filha de `Retângulo`. O exemplo clássico de violação é o `Quadrado` que
herda de `Retângulo` e muda os dois lados juntos:

```gandr
classe Retângulo {
    largura: real;
    altura: real;

    construtor(l: real, a: real) {
        isto.largura = l;
        isto.altura = a;
    }

    mudarLargura(l: real) {
        isto.largura = l;
    }

    área(): real {
        retorna isto.largura * isto.altura;
    }
}

classe Quadrado herda Retângulo {
    construtor(lado: real) {
        super.construtor(lado, lado);
    }

    @sobrescreve
    mudarLargura(l: real) {
        isto.largura = l;
        isto.altura = l;
    }
}

função dobrarLargura(r: Retângulo): real {
    var esperada = r.área() * 2;
    r.mudarLargura(r.largura * 2);
    retorna r.área() - esperada;
}

escreva("diferença no retângulo:", dobrarLargura(novo Retângulo(2, 3)));
escreva("diferença no quadrado:", dobrarLargura(novo Quadrado(2)));
```

```saida
diferença no retângulo: 0.0
diferença no quadrado: 8.0
```

Para o retângulo, dobrar a largura dobra a área, como `dobrarLargura`
espera. Para o quadrado, não. O problema não está no código de nenhuma das
classes, e sim na herança: um quadrado mutável não **se comporta** como um
retângulo. A saída é não usar herança aqui (as duas classes implementam uma
interface `Forma`) ou tornar as formas imutáveis.

## 22.4 Segregação de interfaces

> Nenhuma classe deve ser obrigada a depender de métodos que não usa.

Uma interface "faz-tudo" obriga as classes a implementar métodos sem
sentido:

```gandr
interface Trabalhador {
    trabalhar(): texto;
}

interface QueSeAlimenta {
    almoçar(): texto;
}

classe Pessoa implementa Trabalhador, QueSeAlimenta {
    trabalhar(): texto {
        retorna "pessoa trabalhando";
    }

    almoçar(): texto {
        retorna "pessoa almoçando";
    }
}

classe Robô implementa Trabalhador {
    trabalhar(): texto {
        retorna "robô trabalhando";
    }
}

var equipe: Trabalhador[] = [novo Pessoa(), novo Robô()];
para cada t em equipe {
    escreva(t.trabalhar());
}
```

```saida
pessoa trabalhando
robô trabalhando
```

Com uma interface única com os dois métodos, o `Robô` teria de implementar
um `almoçar` vazio ou que falha. Interfaces pequenas e específicas evitam
isso.

## 22.5 Inversão de dependência

> Módulos de alto nível não devem depender de módulos de baixo nível; os dois
> devem depender de abstrações.

Uma classe que cria por dentro as suas dependências fica presa a elas e não
pode ser testada sem elas. Recebendo-as de fora, por uma interface, qualquer
implementação serve, inclusive uma falsa para testes:

```gandr
interface Repositório {
    salvar(item: texto);
    todos(): texto[];
}

classe RepositórioEmMemória implementa Repositório {
    privado itens: texto[] = [];

    salvar(item: texto) {
        isto.itens.adicionar(item);
    }

    todos(): texto[] {
        retorna isto.itens;
    }
}

classe CadastroDeAlunos {
    repositório: Repositório;

    construtor(repositório: Repositório) {
        isto.repositório = repositório;
    }

    matricular(nome: texto) {
        se nome.aparar() == "" {
            falhar ErroDeValor("nome vazio");
        }
        isto.repositório.salvar(nome.aparar());
    }
}

var repo = novo RepositórioEmMemória();
var cadastro = novo CadastroDeAlunos(repo);
cadastro.matricular("  Ana ");
cadastro.matricular("Bia");
escreva(repo.todos());
```

```saida
["Ana", "Bia"]
```

Num sistema real, um `RepositórioEmArquivo` ou `RepositórioEmBanco`
implementaria a mesma interface, e o `CadastroDeAlunos` não mudaria uma
linha.

## 22.6 Sem exagero

Os princípios são guias, não leis. Aplicar todos a um programa de 50 linhas
cria mais classes do que problemas. O sinal de que um princípio está faltando
é a dor: uma mudança pequena que exige editar muitos lugares, uma classe que
ninguém consegue testar, um `escolha` sobre tipos que cresce a cada versão.

## Exercícios resolvidos

**R22.1** Refatore um gerador de relatórios que só sabe escrever em texto
para aceitar vários formatos, respeitando o aberto e fechado.

```gandr
interface Formato {
    linha(campo: texto, valor: texto): texto;
}

classe FormatoTexto implementa Formato {
    linha(campo: texto, valor: texto): texto {
        retorna campo + ": " + valor;
    }
}

classe FormatoCsv implementa Formato {
    linha(campo: texto, valor: texto): texto {
        retorna campo + ";" + valor;
    }
}

classe FormatoJson implementa Formato {
    linha(campo: texto, valor: texto): texto {
        retorna "{\"" + campo + "\": \"" + valor + "\"}";
    }
}

função relatório(dados: dicionário<texto, texto>, f: Formato) {
    para cada (campo, valor) em dados {
        escreva(f.linha(campo, valor));
    }
}

var dados = {"aluno": "Ana", "curso": "Computação"};
relatório(dados, novo FormatoTexto());
relatório(dados, novo FormatoCsv());
relatório(dados, novo FormatoJson());
```

```saida
aluno: Ana
curso: Computação
aluno;Ana
curso;Computação
{"aluno": "Ana"}
{"curso": "Computação"}
```

## Exercícios propostos

1. Identifique as responsabilidades de uma classe `Pedido` que calcula o
   total, aplica impostos, imprime a nota e envia e-mail, e divida-a.
2. Mostre, com um teste, que um `Pinguim` que herda de `Ave` com `voar()`
   viola Liskov, e proponha outro projeto.
3. Divida uma interface `Impressora` com `imprimir`, `digitalizar` e
   `enviarFax` em interfaces menores.
4. Faça a classe `Relógio` receber de fora a fonte da hora, para poder
   testá-la com uma hora fixa.
5. Escolha um programa seu de Algoritmos 2 e aponte qual princípio ajudaria
   a deixá-lo mais fácil de mudar.

Exercícios com correção automática: `exercicios/poo/22_solid`.

## Resumo

- **S**: uma classe, um motivo para mudar.
- **O**: estenda com classes novas em vez de editar as que funcionam.
- **L**: filhas devem se comportar como a mãe onde a mãe é esperada.
- **I**: interfaces pequenas e específicas.
- **D**: dependa de interfaces e receba as dependências de fora.
