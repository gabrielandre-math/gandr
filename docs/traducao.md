# Tradução para Python, JavaScript e Java

`gandr traduzir` converte um programa Gandr em Python (3.8 ou mais novo), em JavaScript (ES2020, para Node e navegador) ou em Java (17 ou mais novo). A ideia é o aluno ver o mesmo algoritmo escrito na linguagem que vai encontrar depois da disciplina, com a mesma saída.

```
gandr traduzir programa.gandr --para python                 # grava em programa.py, ao lado
gandr traduzir programa.gandr --para javascript --saida js  # grava na pasta js/
gandr traduzir programa.gandr --para java --saida java      # grava Programa.java e Gandr.java na pasta java/
gandr traduzir programa.gandr --para python --forçar        # traduz até o que não tem tradução fiel
gandr traduzir programa.alg                                 # sem --para: dialeto para Gandr, como antes
```

No editor web, o botão **Ver em Python/JS** mostra o arquivo aberto traduzido, com a mesma tradução da linha de comando.

## Como funciona

A tradução fica na crate `gandr_tradutores`, com o trait `Tradutor` e três implementações (`Python`, `JavaScript` e `Java`). Ela trabalha sobre a árvore já verificada: o verificador diz o tipo de cada expressão, a que declaração cada nome se refere e qual função da biblioteca cada chamada usa. Por isso o tradutor sabe, por exemplo, que `a / b` com dois inteiros é uma divisão real, que `v == w` entre vetores compara o conteúdo e que `t.tamanho()` num texto conta grafemas.

Cada tradução gera, além dos arquivos do programa, um módulo de apoio (`gandr_apoio.py` ou `gandr_apoio.js`, mais um `package.json` com `"type": "module"` no JavaScript). Ele tem as funções da biblioteca do Gandr com os mesmos nomes e o mesmo comportamento: `escreva`, `leia`, `formatar` (com vírgula decimal), os métodos de texto, vetor, dicionário e conjunto, `matematica`, `formatos`, `tempo`, `sistema`, regex, as classes de erro e a exibição de valores (`[1, 2]`, `{"a": 1}`, `(1, 2)`, `1..=5`, `verdadeiro`, reais com vírgula quando o Gandr usa vírgula).

Um programa com módulos vira vários arquivos: cada `importar { x } de "util/listas.gandr"` vira um `import` do arquivo traduzido correspondente (`util/listas.py` ou `util/listas.js`). Os arquivos de um pacote (`importar { x } de "cores"`) vão para `pacotes/<nome do pacote>/`, mesmo quando o pacote está no cache ou em outra pasta.

Nomes com acento continuam iguais (`media`, `acao`), porque Python 3 e JavaScript aceitam. Nomes que são palavras reservadas no destino ganham um `_` no fim (`lambda` vira `lambda_` no Python, `typeof` vira `typeof_` no JavaScript).

## O que é traduzido

| Recurso | Python | JavaScript |
|---|---|---|
| `inteiro`, `real` | `int`, `float` | `BigInt` (`1n`), `Number` |
| `/` entre inteiros e `%` | `gandr.divint`, `gandr.resto` (truncam para zero, como o Gandr) | `/` e `%` de `BigInt` |
| `/` com tipo só conhecido ao rodar | `gandr.div` (inteira se os dois forem `int`) | `gandr.div` (inteira se os dois forem `BigInt`) |
| `texto`, `caractere` | `str` (caractere é uma subclasse de `str`) | `string`, `gandr.Caractere` |
| interpolação `"${x}"` | f-string com `gandr.texto` quando o valor não é texto | template literal com `gandr.texto` |
| `se`, `enquanto`, `faça ... enquanto`, `repita ... ate` | `while True` com `break` quando preciso | `do ... while` e laços nativos |
| `para i de 1 ate n passo k`, `para cada` | `for` sobre `gandr.Intervalo` ou sobre a coleção | `for` clássico ou `for ... of` |
| rótulos, `sustar`, `continua` | bandeiras (o Python não tem rótulos) | rótulos nativos |
| laço como expressão (`sustar valor`, `senao`) | função interna | função interna |
| `escolha` com valores, faixas, tuplas, registros, variantes e guardas | cadeia de `if` com `gandr.é_variante` e testes de tipo | cadeia de `if` |
| funções com parâmetros padrão, nomeados e variádicos | `def f(a, b=10, *resto)`; nomeados viram argumentos por nome | parâmetros na ordem certa; nomeados são reordenados na chamada |
| argumentos espalhados `f(...v)` | `f(*v)` | `f(...v)` |
| gerador com `produzir` | `yield`, com `@gandr.gerador` na função (dá `temProximo()`, `proximo()` e `iterador()`) | `return gandr.gerador(function* () { ... yield ... }.call(this))` |
| funções anônimas e closures | `lambda` ou função interna com `nonlocal` | funções de seta |
| `memorizar` | `gandr.memorizar` | `gandr.memorizar` |
| vetores, dicionários, conjuntos, tuplas | `list`, `gandr.Dicionario`, `gandr.Conjunto`, `tuple` | `Array`, `gandr.Dicionario`, `gandr.Conjunto`, `gandr.Tupla` |
| intervalos, fatias, compreensões | `gandr.Intervalo`, `gandr.fatia`, compreensões do Python | `gandr.Intervalo`, `gandr.fatia`, laço que monta o vetor |
| opcionais, `?.`, `??` | `None` e testes `is None` | `null`, `?.` e `??` |
| classes, herança, `super` | classes com `gandr.Objeto` na raiz | classes com `gandr.Objeto` na raiz |
| interfaces, mesclas | classes base (herança múltipla do Python) | `gandr.implementar` copia os métodos e registra o tipo para `é` |
| genéricos | apagados (só existem na verificação) | apagados |
| propriedades (`obter`/`definir`), estáticos | `property` e atributos da classe | `get`/`set` e `static` |
| propriedades automáticas (`saldo: real { obter; privado definir; }`) | atributo comum (o `definir` privado só é conferido no Gandr) | campo comum |
| classes, registros, enumerações e interfaces aninhados | `class` dentro da classe, usada como `Fora.Dentro` | `static Dentro = class ...` dentro da classe |
| classe estática | classe só com atributos e métodos da classe | classe só com membros `static` |
| sobrecarga de operadores | métodos especiais (`__add__`, `__eq__`, `__lt__`, `__getitem__`...) | métodos `$soma`, `$igual`, `$indice`... chamados pelo tradutor |
| registros | classe com `gandr.Registro` (igualdade por valor, exibição `P(x: 1)`) | idem |
| enumerações com dados | classe com `gandr.Enumeração` e uma instância por variante | idem |
| exceções, hierarquia, `finalmente` | classes de erro do apoio, com o mesmo nome (`ErroDeIndice`...) | idem |
| erros da própria máquina (índice, chave, divisão por zero, nulo) | convertidos para a classe de erro do Gandr no `pegue` | lançados com a mesma classe e mensagem |
| `tendo` | `try ... finally` que chama `finalizar()` | idem |
| módulos (`importar`, `exportar`, `como`) | `import` e `from ... import` | `import` e `export` |
| `escreva`, `leia` | `gandr.escreva`, `gandr.leia` (lê linhas da entrada) | idem (no Node, lê a entrada padrão sem esperar promessas) |

A tradução cobre também `fazer ... enquanto`, `falhar`, `importar`, interfaces, extensões e compreensões de lista.

## Java

O Java é o destino mais próximo do Gandr: os tipos continuam escritos, e as classes, registros, interfaces e enumerações viram as construções do próprio Java. O tradutor do Java (`crates/gandr_tradutores/src/tipado/`) gera um arquivo com uma classe pública por programa, com o nome do arquivo em PascalCase (`notas_finais.gandr` vira `NotasFinais.java`), mais o apoio `Gandr.java`, que tem a biblioteca do Gandr como métodos estáticos (`Gandr.texto`, `Gandr.formatar`, `Gandr.vetor_somar`...), as classes de erro, as tuplas, os intervalos e o regex.

```
gandr traduzir notas.gandr --para java --saida java
cd java
javac -encoding UTF-8 *.java && java Notas
```

Os nomes com acento continuam iguais nos arquivos traduzidos (`media`, `Termômetro`), e por isso o `-encoding UTF-8` no `javac` é obrigatório. Num sistema cujo idioma não é UTF-8, rode também com `LANG=C.UTF-8` (ou `LC_ALL=C.UTF-8`), porque o `javac` grava `Termômetro.class` com o nome que o sistema consegue escrever.

| Recurso | Java |
|---|---|
| `inteiro`, `real`, `logico`, `texto`, `caractere` | `long`, `double`, `boolean`, `String`, `char` (e `Long`, `Double`... dentro de coleções e genéricos) |
| tipos com tamanho (`int`, `byte`, `short`...), `inteiroGrande`, `decimal` | `long`, com a faixa conferida ao guardar e nas conversões (`Gandr.faixa("byte", x)`, mesmo erro do Gandr), `BigInteger`, `BigDecimal` |
| `/` e `%` entre inteiros | `/` e `%` do `long` (truncam para zero, como o Gandr) |
| interpolação `"${x}"` | concatenação com `Gandr.texto` quando o valor não é texto |
| `se`, `enquanto`, `faça ... enquanto`, `repita ... ate`, `para`, `para cada` | `if`, `while`, `do ... while`, `for` clássico e `for (T x : colecao)` |
| rótulos, `sustar`, `continua` | rótulos do Java, `break` e `continue` |
| `escolha` com valores, faixas, registros e variantes | cadeia de `if` com `instanceof` e os campos tirados do registro |
| funções, parâmetros padrão, nomeados e variádicos | métodos `static`; a chamada recebe os argumentos na ordem dos parâmetros, com o valor padrão no lugar do que faltou; o variádico vira `List` |
| argumentos espalhados `f(...v)` | uma cópia da lista vai no lugar do variádico (`new ArrayList<>(v)`); para as funções da biblioteca, um vetor (`v.toArray(...)`) |
| gerador com `produzir` | `return new Gerador<>(_saida -> { ... _saida.produzir(x); ... })`: o corpo roda numa linha de execução própria (virtual a partir do Java 21) que entrega um item por pedido; erros voltam para quem pediu; o parâmetro que o corpo muda ganha uma cópia (`nAqui`) |
| funções anônimas e closures | lambdas (`Function`, `BiFunction`, `Supplier`... e `Funcao3`, `Funcao4` do apoio) |
| `memorizar` | a função guarda os resultados num `HashMap` |
| vetores, dicionários, conjuntos, tuplas | `ArrayList`, `LinkedHashMap`, `LinkedHashSet` (a ordem de inserção continua), `Tupla2`... `Tupla6` |
| intervalos, compreensões | `LongStream.rangeClosed` e `Stream` com `filter`, `map` e `collect` |
| opcionais, `?.`, `??` | `null`, `Optional.ofNullable(...).map(...)` e `Objects.requireNonNullElse` |
| classes, herança, `super`, visibilidade | `static class` com `public`, `private` e `protected` |
| propriedades (`obter`/`definir`) | `getX()` e `setX(...)` |
| propriedades automáticas | campo `private` com `getSaldo()` público e `setSaldo(...)` com a visibilidade do `definir` (sem `set` quando só há `obter`) |
| classes, registros, enumerações e interfaces aninhados | `static class`, `record`, `enum` e `interface` dentro da classe de fora, com a mesma visibilidade (`private static class No`) |
| classe estática | `static class` sem construtor público e só com membros `static` |
| interfaces, genéricos | `interface` com métodos `default`; genéricos do Java |
| `comparar(outro): inteiro` | o método com o mesmo nome e um `compareTo` com o sinal dele, para a classe ser `Comparable` |
| sobrecarga de métodos e de operadores | sobrecarga do Java; operadores viram métodos (`somar`, `igual`, `comparar`, `noIndice`...) |
| registros | `record` |
| enumerações | `enum`; com dados, `sealed interface` com um `record` por variante |
| exceções, hierarquia, `finalmente` | `Erro extends RuntimeException` e as subclasses do Gandr; `try`, `catch` e `finally` |
| erros da própria máquina | `pegue (ErroDeIndice)` também pega `IndexOutOfBoundsException`, `ErroAritmetico` pega `ArithmeticException`, `ErroDeEstouroDePilha` pega `StackOverflowError` |
| módulos (`importar`, `exportar`, `como`) | um arquivo `.java` por módulo, com uma classe que guarda as funções e o estado do módulo |
| os módulos `estruturas` e `algoritmos` da biblioteca | traduzidos junto: `Estruturas.java` e `Algoritmos.java` vão para a pasta com o programa |

No Java, o desenho que os módulos `estruturas` e `algoritmos` fazem para o editor (`destacar`, `pausar` e `desenhar` dentro deles) vira um comentário, e as estruturas funcionam iguais. O passo a passo dos algoritmos (`algoritmos.mostrarPassos`) desenha cada troca, por isso dá E4001 como os outros desenhos.

O tradutor do C# usa o mesmo código e entra quando o apoio `Gandr.cs` estiver completo.

### Os módulos da biblioteca no Java

O `Gandr.java` traz os módulos da biblioteca escritos em Java, com as mesmas mensagens de erro da máquina do Gandr. O `rede` é o primeiro inteiro: `obter`, `enviar`, `atualizar`, `modificar`, `remover`, `requisicao`, `cliente`, `conectar`, `ouvir`, `servirHttp`, `analisarUrl`, `codificarUrl`, `decodificarUrl`, `codificarFormulario`, `mensagemDoEstado`, `disponivel` e `httpsDisponivel`, com a resposta (`estado`, `mensagem`, `ok`, `url`, `corpo`, `cabecalhos`, `texto()`, `json()`, `cabecalho(nome)`), a conexão TCP e o servidor. O HTTP/1.1 é o mesmo escrito à mão sobre sockets (corpo em pedaços, `Content-Length`, redirecionamentos, tempo limite); a única diferença é o `https`, que no Java usa o TLS da própria plataforma em vez do programa `curl`, por isso `rede.httpsDisponivel()` é verdadeiro sempre que a rede estiver.

O `arquivos` também está inteiro: `ler`, `linhas`, `escrever`, `acrescentar`, `existe`, `remover`, `apagar`, `listar`, `criarPasta`, `tamanho`, `copiar`, `mover`, `ePasta`, `eArquivo`, `pastaAtual`, os caminhos (`caminho`, `nome`, `extensao`, `semExtensao`, `pasta`, `absoluto`) e `abrir`, com o arquivo aberto (`lerTudo`, `lerLinha`, `linhas`, `terminou`, `escrever`, `escreverLinha`, `fechar`, `fechado`, `caminho`) e o `tendo`, que fecha o arquivo no fim do bloco. A leitura exige UTF-8 válido, a listagem sai em ordem e as falhas viram `ErroDeArquivo` com o motivo em português ("a pasta não está vazia", "o arquivo não existe"). O `sistema` ganhou `executar` (o mesmo dicionário com `codigo`, `saida` e `erro`), `argumento`, `argumentosNomeados`, `arquitetura` e `variaveis`.

Também estão inteiros no Java:

- `tempo`: `Data` com fuso (criar, ler, somar, comparar, formatar com os nomes em português), `Duracao`, `Cronometro`, `agora`, `hoje`, `dormir` e os fusos fixos;
- `matematica.fracao`, com as frações reduzidas, a aritmética e as conversões;
- `estatistica`: média, mediana, moda, variância, desvio, quartis, percentis, correlação, regressão, normal, binomial, Poisson, testes de hipótese e o resto do módulo, com os mesmos arredondamentos;
- `cripto`: SHA-1, SHA-256, SHA-512, MD5, HMAC, Base64, hexadecimal, UUID, sortear com segurança, César, Vigenère e o RSA de brinquedo;
- `brasil`: CPF, CNPJ, CNH, PIS, título de eleitor, RENAVAM, passaporte, processo, CEP (com a consulta ao ViaCEP), telefone e DDD, placa, boleto, e-mail, moeda e valor por extenso, estados e regiões (com os municípios do IBGE), Páscoa, feriados e dias úteis;
- `formatos`: além de `json` e `lerJson`, `csv`, `lerCsv` (com `cabecalho` e `numeros`), `yaml`, `lerYaml`, `toml` e `lerToml`, com as mesmas mensagens de erro ("YAML mal formatado na linha 3: recuo inesperado").
- `testes`, `teste` e `afirmar`: `teste`, `grupo`, os ganchos (`antesDeTodos`, `depoisDeTodos`, `antesDeCada`, `depoisDeCada`), `teste.parametrizado`, `teste.pular`, `teste.apenas`, `testes.resumo` e todas as afirmações, com a mesma saída do `gandr executar` ("✓ nome", "✗ nome" com o motivo, o recuo dos grupos e o resumo) e as mesmas diferenças campo a campo, posição a posição e linha a linha. Uma classe passada como valor (`afirmar.lanca(f, ErroDeSaldo)`) vira `ErroDeSaldo.class`. O `afirmar.saida`, que roda outro programa, só funciona no `gandr testar`, e a falha diz isso, como no `gandr executar`.

Com a variável de ambiente `GANDR_ISOLADO=1` (ou `java -Dgandr.isolado=true`), o programa traduzido roda como no corretor, nos testes e no editor web: a rede e os programas externos são recusados com a mesma mensagem ("este ambiente não deixa usar a rede"), os arquivos ficam na memória e somem no fim, as variáveis de ambiente aparecem vazias e o `sistema.escreverErro` sai junto com a saída. Os testes de conformidade rodam o Java assim, para dar a mesma saída do Gandr.

## O que não é traduzido

Algumas construções só fazem sentido dentro do Gandr, porque dependem do contador de operações, do depurador ou da própria máquina. Elas dão o erro **E4001** e o programa não é traduzido:

- `medir`, `contarOperacoes`, `complexidade`, `memoria()`, `coletarCiclos()`, `pausar()`;
- `ajuda()` e `refletir()`;
- os módulos `testes`, `teste` e `afirmar` (o corretor do Gandr), no Python e no JavaScript;
- os desenhos (`desenhar`, `destacar` e o decorador `@visualizar`);
- `importar(...)` calculado durante a execução.

Com `--forçar`, cada uso vira um comentário (como instrução) ou uma chamada que lança `ErroNaoImplementado` (como valor), e o resto do programa é traduzido. A diretiva `#nivel` dá só o aviso **W0401** e some da tradução.

Algumas partes da biblioteca ainda não têm versão no módulo de apoio e dão o erro **E4002**:

- no Python e no JavaScript, `formatos.csv`, `yaml`, `toml` e as leituras correspondentes, `matematica.fracao` e `tempo.criarData`, datas, fusos, `duracao` e `cronometro` (no Java estão inteiros);
- no Python e no JavaScript, `arquivos` e as funções de `sistema` que rodam programas ou leem argumentos (no Java os dois estão inteiros);
- `decimal`, no Python e no JavaScript (no Java ele vira `BigDecimal` com os 28 dígitos e o arredondamento do Gandr);
- no Python e no JavaScript, os módulos `estruturas` e `algoritmos`, escritos em Gandr (o programa que os importa não é traduzido; escreva as classes no próprio programa, ou traduza para Java, que leva os dois módulos junto);
- as funções de `rede` no Python e no JavaScript (no Java o módulo está inteiro, veja acima);
- as funções de `estatistica`, `cripto` e `brasil` no Python e no JavaScript (no Java estão inteiras), e as de `dados`, `imagens` e `grafico` no Python e no JavaScript (no Java estão inteiras: tabela, série e agrupamento; imagens com PNG e Netpbm próprios, cores e desenho; tartaruga, tela e os gráficos de barras, linhas, dispersão, pizza e histograma, com o mesmo SVG, PNG e texto em braille).

A lista exata do que tem tradução fica em `crates/gandr_tradutores/src/biblioteca.rs` (`IMPLEMENTADAS`), e um teste confere que cada nome da lista existe nos dois módulos de apoio. No Java, a lista é a das funções de `Gandr.java`; uma função da biblioteca que não está nele dá E4002 com o nome da função.

## Diferenças de comportamento

A tradução procura dar a mesma saída do Gandr, mas algumas diferenças são da própria linguagem de destino:

- **Inteiros sem limite.** No Gandr, passar de 64 bits é o erro E3001. Os inteiros do Python e o `BigInt` do JavaScript crescem sem limite, então o programa traduzido segue com o número grande. O cabeçalho do arquivo traduzido avisa isso. No Java é o contrário: o `long` dá a volta (`9223372036854775807 + 1` vira `-9223372036854775808`) sem erro, e o cabeçalho avisa também.
- **Nomes sem tipo.** Num programa com os tipos escritos, a conta errada já é recusada na verificação. Sem eles, o tipo só aparece na execução, e a tradução confere ali a divisão, o resto, a potência, os deslocamentos, as posições e as comparações, com os mesmos erros do Gandr. Ficam diferentes:
  - no Python, `verdadeiro` e `falso` contam como 1 e 0 numa conta e na busca num vetor, texto vezes inteiro repete o texto, e um caractere se junta a um texto com `+`;
  - uma condição sem tipo que não é `logico` (`se 0 { }` com o 0 num nome sem tipo) vale o que a linguagem de destino disser;
  - no JavaScript, ler um campo que o objeto não tem dá `undefined`, e o programa segue;
  - no Java, uma variável com tipo escrito não recebe um valor de outro tipo que venha de um nome sem tipo.
- **Objetos de classes diferentes.** Com `operador ==`, comparar objetos de duas classes dá `falso` no JavaScript e no Java. No Gandr, o operador roda e pode parar num campo que o outro objeto não tem.
- **Visibilidade.** `privado` e `protegido` são conferidos pelo verificador antes da tradução, mas não durante a execução. No Python e no JavaScript, um acesso que só aparece com um valor `qualquer` passa no código traduzido; no Java, esse acesso passa pelo apoio, que confere a visibilidade e dá o mesmo erro do Gandr.
- **Registros imutáveis.** O verificador do Gandr impede mudar um campo de registro; o código traduzido não impede.
- **Números aleatórios.** O gerador do apoio é próprio e reproduzível com a mesma semente, mas não dá a mesma sequência do Gandr.
- **Grafemas.** Os textos contam grafemas, como no Gandr. As regras do apoio cobrem acentos combinados, emoji com tom de pele, sequências com junção e bandeiras, mas não a tabela Unicode inteira. No Java, `caractere` vira `char`, que guarda uma unidade UTF-16: um emoji não cabe num `char`, então percorrer um texto com emoji caractere a caractere dá pedaços do emoji. `texto.tamanho()` continua contando grafemas, pelo apoio.
- **Regex.** As expressões passam para o motor da linguagem de destino, com `\w` e `\b` valendo para letras acentuadas e posições contadas em grafemas. Recursos que só um dos motores tem podem se comportar diferente.
- **Pilha.** A recursão muito profunda estoura antes no Python (limite de chamadas), no Node e no Java (pilha da JVM, que cresce com `java -Xss64m`) do que no Gandr; o erro vira `ErroDeEstouroDePilha` no `pegue`. No Python 3.10 e nos anteriores o limite é de mil chamadas no Windows e de três mil no macOS.
- **Entrada.** No JavaScript, `leia` lê a entrada padrão de forma síncrona no Node; no navegador, usa `prompt`.

## Lado a lado

Gandr:

```gandr
#nivel poo
classe Ponto {
    x: inteiro;
    y: inteiro;
    construtor(x: inteiro, y: inteiro) { isto.x = x; isto.y = y; }
    operador +(o: Ponto): Ponto { retorna novo Ponto(isto.x + o.x, isto.y + o.y); }
    paraTexto(): texto { retorna "(${isto.x}, ${isto.y})"; }
}

funcao media(...valores: inteiro[]): real {
    retorna real(valores.somar()) / tamanho(valores);
}

var p = novo Ponto(1, 2) + novo Ponto(3, 4);
escreva(p);
escreva(7 / 2, " ", formatar(media(1, 2, 4), 2));
escreva([n * n para cada n em 1..=5 se n % 2 == 1]);
```

Python (`gandr traduzir exemplo.gandr --para python`):

```python
import gandr_apoio as gandr

def média(*valores):
    valores = list(valores)
    return gandr.real(gandr.vetor_somar(valores)) / gandr.tamanho(valores)

class Ponto(gandr.Objeto):
    def _campos(self):
        self.x = 0
        self.y = 0
    def __init__(self, x, y):
        self.x = x
        self.y = y
    def __add__(self, o):
        return Ponto(self.x + o.x, self.y + o.y)
    def paraTexto(self):
        return f"({self.x}, {self.y})"

p = Ponto(1, 2) + Ponto(3, 4)
gandr.escreva(p)
gandr.escreva(gandr.divint(7, 2), " ", gandr.formatar(média(1, 2, 4), 2))
gandr.escreva([n * n for n in gandr.iterar(gandr.Intervalo(1, 5, True)) if gandr.resto(n, 2) == 1])
```

JavaScript (`gandr traduzir exemplo.gandr --para javascript`):

```javascript
import * as gandr from "./gandr_apoio.js";

function média(...valores) {
    return gandr.div(gandr.real(gandr.vetor_somar(valores)), Number(gandr.tamanho(valores)));
}

class Ponto extends gandr.Objeto {
    _campos() {
        this.x = 0n;
        this.y = 0n;
    }
    construtor(x, y) {
        this.x = x;
        this.y = y;
    }
    $soma(o) {
        return new Ponto(this.x + o.x, this.y + o.y);
    }
    paraTexto() {
        return `(${gandr.texto(this.x)}, ${gandr.texto(this.y)})`;
    }
}

let p = new Ponto(1n, 2n).$soma(new Ponto(3n, 4n));
gandr.escreva(p);
gandr.escreva(7n / 2n, " ", gandr.formatar(média(1n, 2n, 4n), 2n));
gandr.escreva((() => {
    const _r1 = [];
    for (const n of gandr.iterar(new gandr.Intervalo(1n, 5n, true))) {
        if (n % 2n === 1n) {
            _r1.push(n * n);
        }
    }
    return _r1;
})());
```

Java (`gandr traduzir exemplo.gandr --para java`):

```java
public class Exemplo {
    public static void main(String[] args) {
        Ponto p = new Ponto(1, 2).somar(new Ponto(3, 4));
        System.out.println(Gandr.texto(p));
        System.out.println(7L / 2 + " " + " " + " " + Gandr.formatar(média(new ArrayList<>(List.of(1L, 2L, 4L))), 2L));
        System.out.println(Gandr.texto(LongStream.rangeClosed(1, 5).boxed().filter(n -> n % 2 == 1).map(n -> n * n).collect(Collectors.toList())));
    }

    static double média(List<Long> valores) {
        return Gandr.real(Gandr.vetor_somar(valores)) / Gandr.tamanho(valores);
    }

    static class Ponto {
        public long x;
        public long y;

        public Ponto(long x, long y) {
            this.x = x;
            this.y = y;
        }

        public Ponto somar(Ponto o) {
            return new Ponto(this.x + o.x, this.y + o.y);
        }

        @Override
        public String toString() {
            return "(" + this.x + ", " + this.y + ")";
        }
    }
}
```

Os quatro imprimem:

```
(4, 6)
3   2,33
[1, 9, 25]
```

## Testes

O teste `crates/gandr_cli/tests/tradutores.rs` traduz os programas de `conformidade/` que não têm erro esperado, roda cada um com `python3` e com `node` (com a `.entrada` do programa, quando houver) e compara com a `.saida`. O teste `traducoes_para_java` faz o mesmo com `javac` e `java`: compila o `Gandr.java` uma vez, compila cada programa contra ele e roda com `LANG=C.UTF-8`, até oito programas ao mesmo tempo. Sem `python3`, `node` ou `javac` no sistema, aquela parte é pulada com um aviso. O teste falha se menos de 98% dos programas traduzidos (99% no Java) derem a mesma saída. `GANDR_TRADUCAO_FILTRO=parte_do_nome` roda só os programas cujo caminho contém o texto.

Resultado atual, dos 480 programas sem erro esperado:

| Destino | Traduzidos | Mesma saída | Percentual |
|---|---|---|---|
| Python (3.8 e 3.14) | 356 | 355 | 99,7% |
| JavaScript (Node) | 356 | 355 | 99,7% |
| Java (17) | 449 | 446 | 99,3% |

O programa que falha no Python e no JavaScript é `25_maquina/visibilidade.gandr`: ele acessa um campo privado por um valor `qualquer` e espera o erro de execução do Gandr, que o código traduzido não confere (veja "Visibilidade" acima). No Java ele dá a mesma saída do Gandr, porque o acesso por `qualquer` passa pelo apoio, que confere a visibilidade. Os três que falham no Java contam ou percorrem textos com emoji e letras compostas (`27_biblioteca/grafemas.gandr`, `27_biblioteca/regex_textos.gandr` e `45_ordem_das_contas/letras_como_se_leem.gandr`; veja "Grafemas" acima).

O Java traduz mais programas que os outros dois porque leva junto os módulos `estruturas` e `algoritmos`: os programas de `31_estruturas` e `32_algoritmos` que só usam as classes passam todos.

Programas recusados, por motivo:

- E4001 (sem tradução fiel): no Python e no JavaScript, `refletir` em `17_excecoes/hierarquia_embutida`, nos seis de `20_reflexao_decoradores` e em dois de `21_projetos_e_padroes`, o corretor (`testes`, `teste`, `afirmar`) nos nove de `23_testes` e em `26_padroes_modulos/decoradores_ensino`, e `ajuda` em `24_ensino/ajuda`, `24_ensino/ajuda_classe`, `27_biblioteca/ajuda_biblioteca`, nos dois de `30_ajuda_de_erros` e em `36_dados_imagens_grafico/ajuda_modulos`; nos três destinos, `complexidade`, `contarOperacoes`, `medir`, `memoria`/`pausar` nos programas de `24_ensino` com esses nomes, `coletarCiclos` em `25_maquina/coletor_ciclos`, `importar(...)` em `26_padroes_modulos/importar_dinamico` (no Java é E4002), `medir` e `contarOperacoes` em seis programas de `32_algoritmos`, `mostrarPassos` em dois de `32_algoritmos` (só no Java, que traduz o resto do módulo) e `desenhar` nos programas de `33_desenhos` que desenham. Esses nomes medem ou mostram a máquina do Gandr (contagem de operações, memória, coletor, passos e o motor de desenho da VM), e o programa traduzido roda noutra máquina, então o número ou o desenho não seria o mesmo.
- No Java, `ajuda` e `refletir` já são traduzidos. O texto de `ajuda(nome)` sai pronto na tradução, o mesmo que o Gandr mostra. `ajuda(erro)` dentro de um `pegue` explica pelo código nos erros das operações básicas (índice, chave, nulo, tipo, conversão, aritmética, arquivo, pilha e asserção) e pela classe nos outros: o `ErroDeValor` de uma função da biblioteca mostra a explicação da classe, não a do código. `refletir` devolve um registro `Reflexao` com os mesmos campos (nome, tipo, pai, campos, métodos, decoradores e decoradoresDe), montado a partir do que o verificador já sabe de cada classe.
- E4002 (biblioteca ainda sem apoio): no Python e no JavaScript, `formatos.csv`, `yaml` e `toml`, `matematica.fracao`, datas e cronômetro, `decimal`, `rede`, `arquivos`, `sistema.executar`, `estatistica`, `cripto`, `brasil` e os módulos `estruturas` e `algoritmos`, nos programas de `19_biblioteca_padrao`, `27_biblioteca`, `29_expressoes` e `34_modulos_rede_estatistica_cripto_brasil` que os usam; no Python e no JavaScript, `dados`, `imagens` e `grafico`, nos programas de `36_dados_imagens_grafico`.
- No Java, `tendo`, mesclas, extensões, o `senao` do `tente`, fatias com passo, compreensões com vários `para`, desestruturação ou dicionário, `operador chamar`, o literal `r/.../`, métodos da biblioteca num valor de tipo aberto (o apoio procura o método pelo tipo do valor na hora) e laços que devolvem valor já têm tradução. Ainda dão E4002 com o nome da construção: a tarefa assíncrona (`tarefa`, `aguardar`), o `importar` dinâmico, uma classe declarada dentro de uma função e o método de extensão de outro arquivo.
