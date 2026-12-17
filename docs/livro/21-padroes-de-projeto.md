# Capítulo 21. Padrões de projeto

> **Objetivos.** Conhecer soluções clássicas para problemas que se repetem
> no projeto orientado a objetos: Estratégia, Observador, Fábrica, Singleton,
> Decorador, Método Modelo e Adaptador; e saber reconhecer quando cada uma
> ajuda e quando atrapalha.

Um **padrão de projeto** é uma solução conhecida, com nome, para um problema
de projeto que aparece em muitos programas. O catálogo mais famoso é o do
livro *Design Patterns* (1994), de Gamma, Helm, Johnson e Vlissides, o
"Gang of Four". Conhecer os nomes ajuda a conversar sobre código ("aqui cabe
um observador") e a reconhecer as soluções em bibliotecas. Mas padrão não é
meta: use quando resolver um problema que você tem.

## 21.1 Estratégia

**Problema:** um algoritmo tem variações que devem poder ser trocadas, por
exemplo, formas de calcular o frete.
**Solução:** cada variação vira uma classe com a mesma interface, e o objeto
que usa o algoritmo recebe a estratégia de fora.

```gandr
interface CalculoDeFrete {
    calcular(pesoKg: real): real;
}

classe FretePadrao implementa CalculoDeFrete {
    calcular(pesoKg: real): real {
        retorna 10 + pesoKg * 2;
    }
}

classe FreteExpresso implementa CalculoDeFrete {
    calcular(pesoKg: real): real {
        retorna 25 + pesoKg * 3.5;
    }
}

classe FreteGratis implementa CalculoDeFrete {
    calcular(pesoKg: real): real {
        retorna 0;
    }
}

classe Pedido {
    peso: real;
    frete: CalculoDeFrete;

    construtor(peso: real, frete: CalculoDeFrete) {
        isto.peso = peso;
        isto.frete = frete;
    }

    custoDoFrete(): real {
        retorna isto.frete.calcular(isto.peso);
    }
}

para cada estrategia em [novo FretePadrao(), novo FreteExpresso(), novo FreteGratis()] {
    var p = novo Pedido(4, estrategia);
    escreva(tipo de estrategia, p.custoDoFrete());
}
```

```saida
FretePadrao 18.0
FreteExpresso 39.0
FreteGratis 0.0
```

Em Gandr, quando a estratégia é uma função só, uma função como valor
(capítulo 17) faz o mesmo papel com menos código.

## 21.2 Observador

**Problema:** vários objetos precisam ser avisados quando outro muda, sem
que este conheça cada um deles.
**Solução:** o objeto observado guarda uma lista de observadores e avisa
todos a cada mudança.

```gandr
interface Observador {
    atualizar(evento: texto);
}

classe CanalDeNoticias {
    privado inscritos: Observador[] = [];

    inscrever(o: Observador) {
        isto.inscritos.adicionar(o);
    }

    publicar(noticia: texto) {
        para cada o em isto.inscritos {
            o.atualizar(noticia);
        }
    }
}

classe Leitor implementa Observador {
    nome: texto;

    construtor(nome: texto) {
        isto.nome = nome;
    }

    atualizar(evento: texto) {
        escreva(isto.nome, "leu:", evento);
    }
}

classe Contador implementa Observador {
    total: inteiro = 0;

    atualizar(evento: texto) {
        isto.total += 1;
    }
}

var canal = novo CanalDeNoticias();
var contador = novo Contador();
canal.inscrever(novo Leitor("Ana"));
canal.inscrever(novo Leitor("Bia"));
canal.inscrever(contador);
canal.publicar("Gandr chega à versão 1.0");
canal.publicar("Prova adiada");
escreva("notícias publicadas:", contador.total);
```

```saida
Ana leu: Gandr chega à versão 1.0
Bia leu: Gandr chega à versão 1.0
Ana leu: Prova adiada
Bia leu: Prova adiada
notícias publicadas: 2
```

## 21.3 Fábrica

**Problema:** o código precisa criar objetos de várias classes conforme um
dado (um texto lido, uma configuração), e não quer espalhar essa decisão.
**Solução:** uma função ou método **fábrica** concentra a criação.

```gandr
classe abstrata Forma {
    abstrato area(): real;
}

classe Quadrado herda Forma {
    lado: real;

    construtor(lado: real) {
        isto.lado = lado;
    }

    @sobrescreve
    area(): real {
        retorna isto.lado * isto.lado;
    }
}

classe Circulo herda Forma {
    raio: real;

    construtor(raio: real) {
        isto.raio = raio;
    }

    @sobrescreve
    area(): real {
        retorna 3.14159 * isto.raio * isto.raio;
    }
}

funcao criarForma(descricao: texto): Forma {
    var partes = descricao.dividir(" ");
    var medida = real(partes[1]);
    escolha partes[0] {
        caso "quadrado": retorna novo Quadrado(medida);
        caso "círculo": retorna novo Circulo(medida);
        padrao: falhar ErroDeValor("forma desconhecida: " + partes[0]);
    }
}

para cada linha em ["quadrado 3", "círculo 1", "triângulo 2"] {
    tente {
        var f = criarForma(linha);
        escreva(linha, "->", formatar(f.area(), casas: 2));
    } pegue (erro: ErroDeValor) {
        escreva(erro.mensagem);
    }
}
```

```saida
quadrado 3 -> 9,00
círculo 1 -> 3,14
forma desconhecida: triângulo
```

## 21.4 Singleton

**Problema:** deve existir um único objeto de uma classe (uma configuração,
um registro de log), acessível de qualquer lugar.
**Solução:** um campo estático guarda a instância, e um método estático a
cria na primeira vez.

```gandr
classe Configuracao {
    privado estatico instancia: Configuracao? = nulo;
    idioma: texto = "pt-BR";

    estatico obter(): Configuracao {
        se Configuracao.instancia == nulo {
            Configuracao.instancia = novo Configuracao();
        }
        retorna Configuracao.instancia!;
    }
}

var a = Configuracao.obter();
var b = Configuracao.obter();
a.idioma = "pt-PT";
escreva(b.idioma, a == b);
```

```saida
pt-PT verdadeiro
```

`T?` é um tipo que aceita `nulo`, e `x!` afirma que o valor não é nulo
naquele ponto. O Singleton é o padrão mais criticado do catálogo: na prática é
uma variável global disfarçada, que dificulta os testes. Prefira passar o
objeto como parâmetro.

## 21.5 Decorador

**Problema:** acrescentar responsabilidades a um objeto sem mexer na classe
dele e sem criar uma subclasse para cada combinação.
**Solução:** um objeto que tem a mesma interface do original, guarda o
original e acrescenta o comportamento antes ou depois de repassar a chamada.

```gandr
interface Bebida {
    descricao(): texto;
    preco(): real;
}

classe Cafe implementa Bebida {
    descricao(): texto {
        retorna "café";
    }

    preco(): real {
        retorna 5;
    }
}

classe ComLeite implementa Bebida {
    base: Bebida;

    construtor(base: Bebida) {
        isto.base = base;
    }

    descricao(): texto {
        retorna isto.base.descricao() + " com leite";
    }

    preco(): real {
        retorna isto.base.preco() + 1.5;
    }
}

classe ComChantilly implementa Bebida {
    base: Bebida;

    construtor(base: Bebida) {
        isto.base = base;
    }

    descricao(): texto {
        retorna isto.base.descricao() + " com chantilly";
    }

    preco(): real {
        retorna isto.base.preco() + 2.5;
    }
}

var pedido: Bebida = novo ComChantilly(novo ComLeite(novo Cafe()));
escreva(pedido.descricao(), "custa", formatar(pedido.preco(), casas: 2));
```

```saida
café com leite com chantilly custa 9,00
```

## 21.6 Método Modelo

**Problema:** vários algoritmos têm a mesma sequência de passos e diferem
em alguns deles.
**Solução:** a classe mãe escreve a sequência num método (o modelo) e deixa
os passos variáveis abstratos.

```gandr
classe abstrata Relatorio {
    gerar(): texto {
        retorna isto.cabecalho() + "\n" + isto.corpo() + "\n" + isto.rodape();
    }

    cabecalho(): texto {
        retorna "=== RELATÓRIO ===";
    }

    abstrato corpo(): texto;

    rodape(): texto {
        retorna "=== fim ===";
    }
}

classe RelatorioDeVendas herda Relatorio {
    @sobrescreve
    corpo(): texto {
        retorna "vendas do mês: 42";
    }
}

classe RelatorioDeEstoque herda Relatorio {
    @sobrescreve
    corpo(): texto {
        retorna "itens em falta: 3";
    }

    @sobrescreve
    rodape(): texto {
        retorna "=== confira os pedidos ===";
    }
}

escreva(novo RelatorioDeVendas().gerar());
escreva(novo RelatorioDeEstoque().gerar());
```

```saida
=== RELATÓRIO ===
vendas do mês: 42
=== fim ===
=== RELATÓRIO ===
itens em falta: 3
=== confira os pedidos ===
```

## 21.7 Adaptador

**Problema:** uma classe pronta tem a funcionalidade certa, mas a interface
errada.
**Solução:** uma classe intermediária implementa a interface esperada e
traduz as chamadas para a classe pronta.

```gandr
interface Termometro {
    celsius(): real;
}

// classe de uma biblioteca antiga, que não podemos mudar
classe SensorAmericano {
    lerFahrenheit(): real {
        retorna 98.6;
    }
}

classe AdaptadorDeSensor implementa Termometro {
    sensor: SensorAmericano;

    construtor(sensor: SensorAmericano) {
        isto.sensor = sensor;
    }

    celsius(): real {
        retorna (isto.sensor.lerFahrenheit() - 32) * 5 / 9;
    }
}

funcao mostrar(t: Termometro) {
    escreva("temperatura:", formatar(t.celsius(), casas: 1), "°C");
}

mostrar(novo AdaptadorDeSensor(novo SensorAmericano()));
```

```saida
temperatura: 37,0 °C
```

## 21.8 Resumo dos padrões

| Padrão | Família | Ideia |
|---|---|---|
| Fábrica | criação | concentrar a decisão de que classe criar |
| Singleton | criação | uma única instância (use com cuidado) |
| Adaptador | estrutura | traduzir uma interface em outra |
| Decorador | estrutura | embrulhar para acrescentar comportamento |
| Estratégia | comportamento | trocar o algoritmo por composição |
| Observador | comportamento | avisar interessados sobre mudanças |
| Método Modelo | comportamento | sequência fixa, passos variáveis |

A pasta `exemplos/poo/padroes/` do repositório tem um programa para cada um
desses padrões (e também o Comando), e o diagrama de classes
(capítulo 23) ajuda a ver a estrutura de cada padrão.

## Exercícios resolvidos

**R21.1** Um sistema de descontos com Estratégia, escolhida por uma
Fábrica a partir de um código de cupom.

```gandr
interface Desconto {
    aplicar(valor: real): real;
}

classe SemDesconto implementa Desconto {
    aplicar(valor: real): real {
        retorna valor;
    }
}

classe Percentual implementa Desconto {
    taxa: real;

    construtor(taxa: real) {
        isto.taxa = taxa;
    }

    aplicar(valor: real): real {
        retorna valor * (1 - isto.taxa / 100);
    }
}

classe ValorFixo implementa Desconto {
    abatimento: real;

    construtor(abatimento: real) {
        isto.abatimento = abatimento;
    }

    aplicar(valor: real): real {
        retorna maximo(0.0, valor - isto.abatimento);
    }
}

funcao descontoDoCupom(cupom: texto): Desconto {
    escolha cupom {
        caso "DEZ": retorna novo Percentual(10);
        caso "VINTE": retorna novo ValorFixo(20);
        padrao: retorna novo SemDesconto();
    }
}

para cada cupom em ["DEZ", "VINTE", "XYZ"] {
    escreva(cupom, formatar(descontoDoCupom(cupom).aplicar(150), casas: 2));
}
```

```saida
DEZ 135,00
VINTE 130,00
XYZ 150,00
```

## Exercícios propostos

1. Implemente um Observador para uma `Planilha` que avisa os gráficos quando
   uma célula muda.
2. Use Decorador para acrescentar "registro de chamadas" a uma classe
   `Calculadora` sem mudá-la.
3. Use Método Modelo para jogos de tabuleiro com `iniciar`, `jogarTurno` e
   `terminou`.
4. Crie um Adaptador que faça uma lista de textos funcionar como uma
   `Fila<texto>`.
5. Reescreva a Estratégia de frete com funções como valores e compare.

Exercícios com correção automática: `exercicios/poo/21_padroes`.

## Resumo

- Padrões de projeto são soluções nomeadas para problemas recorrentes.
- Estratégia, Observador e Decorador usam composição e interfaces; Método
  Modelo usa herança.
- Fábrica concentra a criação; Singleton garante uma instância, mas
  dificulta testes.
- Use um padrão quando ele resolver um problema que você tem.
